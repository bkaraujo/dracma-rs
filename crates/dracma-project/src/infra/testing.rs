//! Banco de teste: um banco novo no PostgreSQL em contêiner de `br_commons`, com a V1 e a V2 da aplicação, e o livro dos
//! testes do Java (`AbstractBookTest`) com os casos de uso dos projetos. Sem contêiner, `None`: o teste é pulado.

use crate::app::{ProjectGroupUseCase, ProjectReportUseCase, ProjectUseCase};
use crate::domain::{ProjectItem, ProjectRepository};
use crate::infra::{
    SqlProjectGroupRepository, SqlProjectItemRepository, SqlProjectRepository,
    SqlProjectUsageRepository,
};
use br_commons::chrono::{Date, DateTime};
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

/// O livro dos testes: o plano com despesas em grupos, um banco, e os casos de uso dos projetos.
pub(crate) struct Book {
    pub database: DataSource,
    pub projects: ProjectUseCase,
    pub groups: ProjectGroupUseCase,
    pub reports: ProjectReportUseCase,
    pub project_repository: Arc<dyn ProjectRepository>,
    pub bank: Account,
    pub rent: Account,
    pub market: Account,
    pub restaurant: Account,
    pub housing: Account,
    pub expenses: Account,
}

impl Book {
    pub fn new(database: DataSource) -> Self {
        let types: Arc<dyn AccountTypeRepository> =
            Arc::new(SqlAccountTypeRepository::load(&database).unwrap());
        let accounts: Arc<dyn AccountRepository> = Arc::new(SqlAccountRepository::new(
            database.clone(),
            Arc::clone(&types),
        ));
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
        let root = |code: &str| {
            accounts
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.kind.code == code)
                .unwrap()
        };
        let asset = root("ASSET");
        let banks = create("ASSET", &asset, "Contas Bancárias");
        let bank = create("BANK", &banks, "Banco");
        let expenses = root("EXPENSE");
        let housing = create("EXPENSE", &expenses, "Moradia");
        let rent = create("EXPENSE", &housing, "aluguél");
        let market = create("EXPENSE", &housing, "Supermercado");
        let food = create("EXPENSE", &expenses, "Alimentação");
        let restaurant = create("EXPENSE", &food, "Restaurante");
        let transactions: Arc<dyn Transactions> = Arc::new(SqlTransactions::new(database.clone()));
        let project_repository: Arc<dyn ProjectRepository> =
            Arc::new(SqlProjectRepository::new(database.clone()));
        let items = Arc::new(SqlProjectItemRepository::new(
            database.clone(),
            Arc::clone(&accounts),
        ));
        let groups = Arc::new(SqlProjectGroupRepository::new(database.clone()));
        Self {
            projects: ProjectUseCase::new(
                Arc::clone(&project_repository),
                items.clone(),
                Arc::clone(&accounts),
                Arc::new(SqlLedgerRepository::new(database.clone())),
                Arc::clone(&transactions),
            ),
            groups: ProjectGroupUseCase::new(
                groups.clone(),
                Arc::clone(&project_repository),
                transactions,
            ),
            reports: ProjectReportUseCase::new(
                items,
                Arc::new(SqlProjectUsageRepository::new(database.clone())),
                Arc::clone(&project_repository),
                groups,
                Arc::clone(&accounts),
            ),
            project_repository,
            database,
            bank,
            rent,
            market,
            restaurant,
            housing,
            expenses,
        }
    }

    /// Um lançamento "Compra" de `cents` do banco para `account` no dia `day`, com as duas pernas em `item`
    /// (gravado direto: a ligação ao gravar o lançamento é da DRC-27). O id do lançamento.
    pub fn spend(
        &self,
        item: &ProjectItem,
        account: &Account,
        cents: i64,
        day: Date,
        realized: bool,
    ) -> String {
        let id = br_commons::strings::uuid();
        let now = Value::Timestamp(DateTime::from_epoch_seconds(1_790_000_000, 0));
        self.database
            .execute(
                "insert into transaction (id_transaction, num_installment_total, dat_posted_on, txt_description, \
                 tms_created_at, tms_updated_at) values ($1, 1, $2, 'Compra', $3, $3)",
                &[id.as_str().into(), Value::Date(day), now.clone()],
            )
            .unwrap();
        for (position, leg, value) in [(1, &self.bank, -cents), (2, account, cents)] {
            self.database
                .execute(
                    "insert into transaction_split (id_split, cod_transaction, cod_account, num_split, dec_amount, \
                     flg_realized, cod_item, tms_created_at, tms_updated_at) \
                     values ($1, $2, $3, $4, cast($5 as numeric), $6, $7, $8, $8)",
                    &[
                        br_commons::strings::uuid().into(),
                        id.as_str().into(),
                        leg.id.as_str().into(),
                        Value::Int(position),
                        br_commons::money::MonetaryAmount::cents(value).plain().into(),
                        Value::Int(i64::from(realized)),
                        item.id.as_str().into(),
                        now.clone(),
                    ],
                )
                .unwrap();
        }
        id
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
