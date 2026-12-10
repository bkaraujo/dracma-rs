//! Banco de teste: um banco novo no PostgreSQL em contêiner de `br_commons`, com a V1 e a V2 da aplicação, e um livro com
//! as contas dos testes do Java (`AbstractUseCaseTest`) e os casos de uso da importação. Sem contêiner, `None`: o teste é
//! pulado.

use crate::app::{CategoryRuleUseCase, ImportUseCase};
use crate::infra::{
    FileDocumentReader, MemoryImportBatchRepository, SqlCategoryRuleRepository,
    SqlImportLedgerRepository,
};
use br_commons::chrono::{Date, DateTime};
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::{
    Connection, DataSource, Migration, Migrator, PoolConfig, Value, testing::new_database,
};
use dracma_accounting::app::Transactions;
use dracma_accounting::domain::{Account, AccountRepository, AccountTypeRepository};
use dracma_accounting::infra::{
    SqlAccountRepository, SqlAccountTypeRepository, SqlLedgerRepository, SqlTransactions,
};
use std::sync::Arc;

const V1: &str = include_str!("../../../../db/migration/V1__account.sql");
const V2: &str = include_str!("../../../../db/migration/V2__category_rule.sql");

/// Um banco migrado e vazio, ou `None` sem contêiner.
pub(crate) fn database() -> Option<DataSource> {
    let config = new_database()?;
    let connect = {
        let config = config.clone();
        move || Connection::connect(&config)
    };
    let migrations = vec![
        Migration::new(1, "account", V1),
        Migration::new(2, "category rule", V2),
    ];
    Migrator::new(connect, migrations)
        .migrate()
        .expect("migrations");
    Some(DataSource::new(config, PoolConfig::new("test", 1, 4)).expect("datasource"))
}

/// O livro dos testes: bancos sob "Contas Bancárias", despesas em grupos, e os casos de uso.
pub(crate) struct Book {
    pub database: DataSource,
    pub accounts: Arc<dyn AccountRepository>,
    pub types: Arc<dyn AccountTypeRepository>,
    pub rules: CategoryRuleUseCase,
    pub imports: ImportUseCase,
    pub banks: Account,
    pub expenses: Account,
    pub games: Account,
    pub delivery: Account,
    pub market: Account,
}

impl Book {
    pub fn new(database: DataSource) -> Self {
        let types: Arc<dyn AccountTypeRepository> =
            Arc::new(SqlAccountTypeRepository::load(&database).unwrap());
        let accounts: Arc<dyn AccountRepository> = Arc::new(SqlAccountRepository::new(
            database.clone(),
            Arc::clone(&types),
        ));
        let root = |code: &str| {
            accounts
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.kind.code == code)
                .unwrap()
        };
        let create = |code: &str, parent: &Account, name: &str| {
            let kind = types.find(code).unwrap().clone();
            accounts
                .insert(&Account::new(
                    br_commons::strings::uuid(),
                    name,
                    kind,
                    Some(parent.clone()),
                ))
                .unwrap()
        };
        let banks = create("ASSET", &root("ASSET"), "Contas Bancárias");
        let expenses = root("EXPENSE");
        let leisure = create("EXPENSE", &expenses, "Lazer");
        let games = create("EXPENSE", &leisure, "Games");
        let food = create("EXPENSE", &expenses, "Alimentação");
        let delivery = create("EXPENSE", &food, "Entrega");
        let housing = create("EXPENSE", &expenses, "Moradia");
        let market = create("EXPENSE", &housing, "Supermercado");
        let transactions: Arc<dyn Transactions> = Arc::new(SqlTransactions::new(database.clone()));
        let rule_repository = Arc::new(SqlCategoryRuleRepository::new(
            database.clone(),
            Arc::clone(&accounts),
        ));
        Self {
            rules: CategoryRuleUseCase::new(
                rule_repository.clone(),
                Arc::clone(&accounts),
                transactions,
            ),
            imports: ImportUseCase::new(
                Arc::new(FileDocumentReader),
                Arc::new(MemoryImportBatchRepository::default()),
                rule_repository,
                Arc::clone(&accounts),
                Arc::new(SqlImportLedgerRepository::new(
                    database.clone(),
                    Arc::clone(&accounts),
                )),
                Arc::new(SqlLedgerRepository::new(database.clone())),
            ),
            database,
            accounts,
            types,
            banks,
            expenses,
            games,
            delivery,
            market,
        }
    }

    /// Uma conta nova de `code` sob `parent`.
    pub fn create(&self, code: &str, parent: &Account, name: &str) -> Account {
        let kind = self.types.find(code).unwrap().clone();
        self.accounts
            .insert(&Account::new(
                br_commons::strings::uuid(),
                name,
                kind,
                Some(parent.clone()),
            ))
            .unwrap()
    }

    /// `account`, inativa.
    pub fn inactivate(&self, account: &Account) -> Account {
        let mut account = account.clone();
        account.inactive = true;
        self.accounts.update(&account).unwrap()
    }

    /// Um lançamento gravado direto (a gravação é dos lançamentos), no dia `day`, de nome `name` e descrição
    /// `description`, com as pernas `legs`: a conta, o valor com sinal (positivo, entrando), a parcela e o seu dia, se o
    /// estorno (`flg_reversal`) e o memo. O id do lançamento.
    pub fn insert(
        &self,
        name: Option<&str>,
        description: Option<&str>,
        day: Date,
        installments: i64,
        legs: &[Leg<'_>],
    ) -> String {
        let id = br_commons::strings::uuid();
        let now = Value::Timestamp(DateTime::from_epoch_seconds(1_790_000_000, 0));
        self.database
            .execute(
                "insert into transaction (id_transaction, num_installment_total, dat_posted_on, txt_name, \
                 txt_description, tms_created_at, tms_updated_at) values ($1, $2, $3, $4, $5, $6, $6)",
                &[
                    id.as_str().into(),
                    Value::Int(installments),
                    Value::Date(day),
                    name.into(),
                    description.into(),
                    now.clone(),
                ],
            )
            .unwrap();
        for (position, leg) in legs.iter().enumerate() {
            self.database
                .execute(
                    "insert into transaction_split (id_split, cod_transaction, cod_account, num_split, dec_amount, \
                     num_installment, dat_installment_due, flg_reversal, txt_memo, tms_created_at, tms_updated_at) \
                     values ($1, $2, $3, $4, cast($5 as numeric), $6, $7, $8, $9, $10, $10)",
                    &[
                        br_commons::strings::uuid().into(),
                        id.as_str().into(),
                        leg.account.id.as_str().into(),
                        Value::Int(i64::try_from(position).unwrap() + 1),
                        MonetaryAmount::cents(leg.cents).plain().into(),
                        leg.installment.into(),
                        leg.due.into(),
                        Value::Int(leg.reversal),
                        leg.memo.into(),
                        now.clone(),
                    ],
                )
                .unwrap();
        }
        id
    }
}

/// Uma perna para [`Book::insert`].
pub(crate) struct Leg<'a> {
    pub account: &'a Account,
    pub cents: i64,
    pub installment: Option<i64>,
    pub due: Option<Date>,
    pub reversal: i64,
    pub memo: Option<&'a str>,
}

impl<'a> Leg<'a> {
    /// Uma perna paga de uma vez.
    pub fn of(account: &'a Account, cents: i64) -> Self {
        Self {
            account,
            cents,
            installment: None,
            due: None,
            reversal: 0,
            memo: None,
        }
    }
}

/// Devolve o banco de teste, ou sai do teste (pulado) quando não há contêiner.
macro_rules! database_or_skip {
    () => {
        match $crate::infra::testing::database() {
            Some(database) => database,
            None => return,
        }
    };
}
pub(crate) use database_or_skip;
