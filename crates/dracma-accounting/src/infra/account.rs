//! Tabela `account`: toda conta gravada é do livro [`LEDGER_ID`], e as raízes lidas também; as outras leituras partem de
//! contas já lidas, e assim ficam nele. Os pais vêm na mesma leitura (um `with recursive`), e cada linha pende do seu pai
//! entre as lidas: nenhum pai é lido de novo.

use super::{flag, ids, infrastructure, marks, now_utc};
use crate::domain::{
    Account, AccountRepository, AccountTypeRepository, AccountingResult, LEDGER_ID,
};
use br_commons::business::BusinessError;
use br_commons::persistence::sql::{DataSource, Row, SqlError, SqlResult, Value};
use br_commons::text::normalize;
use std::collections::HashMap;
use std::sync::Arc;

const COLUMNS: &str = "id_account, cod_parent, txt_name, txt_type, flg_inactive";

/// As contas no PostgreSQL.
#[derive(Clone)]
pub struct SqlAccountRepository {
    database: DataSource,
    types: Arc<dyn AccountTypeRepository>,
}

impl SqlAccountRepository {
    /// Sobre `database`, com os tipos já lidos.
    pub fn new(database: DataSource, types: Arc<dyn AccountTypeRepository>) -> Self {
        Self { database, types }
    }

    fn select(&self, filter: &str, params: &[Value]) -> AccountingResult<Vec<Loose>> {
        let sql = format!("select {COLUMNS} from account where {filter} order by num_sequence");
        let rows = self.database.query(&sql, params).map_err(infrastructure)?;
        rows.iter()
            .map(|row| self.map(row))
            .collect::<SqlResult<Vec<_>>>()
            .map_err(infrastructure)
    }

    /// O tipo vem de `account_type`: a chave estrangeira mantém ali todo código.
    fn map(&self, row: &Row) -> SqlResult<Loose> {
        let code: String = row.get("txt_type")?;
        let kind = self
            .types
            .find(&code)
            .ok_or_else(|| SqlError::new(format!("unknown account type {code}")))?
            .clone();
        let mut account = Account::new(
            row.get::<String>("id_account")?,
            row.get::<String>("txt_name")?,
            kind,
            None,
        );
        account.inactive = flag(row, "flg_inactive")?;
        Ok(Loose {
            account,
            parent: row.get("cod_parent")?,
        })
    }

    /// A próxima na ordem de primeira gravação do livro (`insert` manda toda coluna; um só usuário).
    fn next_sequence(&self) -> AccountingResult<i64> {
        let rows = self
            .database
            .query(
                "select coalesce(max(num_sequence), 0) + 1 from account where cod_ledger = $1",
                &[LEDGER_ID.into()],
            )
            .map_err(infrastructure)?;
        rows[0].get_at(0).map_err(infrastructure)
    }
}

/// Uma conta lida, com o id do pai ainda por ligar (`None`, uma raiz).
struct Loose {
    account: Account,
    parent: Option<String>,
}

/// Liga cada linha ao seu pai entre `rows` ou entre `linked`, que já traz as contas ligadas.
fn link(rows: Vec<Loose>, linked: &mut HashMap<String, Arc<Account>>) -> Vec<String> {
    let order: Vec<String> = rows.iter().map(|row| row.account.id.clone()).collect();
    let mut loose: HashMap<String, Loose> = rows
        .into_iter()
        .map(|row| (row.account.id.clone(), row))
        .collect();
    for id in &order {
        build(id, &mut loose, linked);
    }
    order
}

fn build(
    id: &str,
    loose: &mut HashMap<String, Loose>,
    linked: &mut HashMap<String, Arc<Account>>,
) -> Option<Arc<Account>> {
    if let Some(account) = linked.get(id) {
        return Some(Arc::clone(account));
    }
    let Loose {
        mut account,
        parent,
    } = loose.remove(id)?;
    account.parent = parent.and_then(|parent| build(&parent, loose, linked));
    let account = Arc::new(account);
    linked.insert(id.to_owned(), Arc::clone(&account));
    Some(account)
}

/// Pelo nome sem acentos nem caixa; a ordenação estável mantém a de primeira gravação entre nomes iguais. Feita aqui,
/// pois a collation dos bancos difere nos acentos.
fn by_name(accounts: &mut [Account]) {
    accounts.sort_by_cached_key(|account| normalize(&account.name));
}

impl AccountRepository for SqlAccountRepository {
    fn insert(&self, account: &Account) -> AccountingResult<Account> {
        let now = Value::Timestamp(now_utc());
        let sequence = self.next_sequence()?;
        self.database
            .execute(
                "insert into account (cod_ledger, id_account, num_sequence, cod_parent, txt_name, txt_type, \
                 flg_opening_equity, num_closing_day, num_due_day, flg_inactive, tms_created_at, tms_updated_at) \
                 values ($1, $2, $3, $4, $5, $6, 0, null, null, $7, $8, $8)",
                &[
                    LEDGER_ID.into(),
                    account.id.as_str().into(),
                    Value::Int(sequence),
                    account.parent().map(|parent| parent.id.clone()).into(),
                    account.name.as_str().into(),
                    account.kind.code.as_str().into(),
                    Value::Int(i64::from(account.inactive)),
                    now,
                ],
            )
            .map_err(infrastructure)?;
        Ok(account.clone())
    }

    fn update(&self, account: &Account) -> AccountingResult<Account> {
        let updated = self
            .database
            .execute(
                "update account set cod_parent = $2, txt_name = $3, txt_type = $4, flg_opening_equity = 0, \
                 num_closing_day = null, num_due_day = null, flg_inactive = $5, tms_updated_at = $6 \
                 where id_account = $1",
                &[
                    account.id.as_str().into(),
                    account.parent().map(|parent| parent.id.clone()).into(),
                    account.name.as_str().into(),
                    account.kind.code.as_str().into(),
                    Value::Int(i64::from(account.inactive)),
                    Value::Timestamp(now_utc()),
                ],
            )
            .map_err(infrastructure)?;
        if updated == 0 {
            return Err(BusinessError::Infrastructure(format!(
                "account {} not updated",
                account.id
            )));
        }
        Ok(account.clone())
    }

    /// O banco sobe de cada uma de `ids` até a raiz.
    fn find_all(&self, wanted: &[&str]) -> AccountingResult<HashMap<String, Account>> {
        if wanted.is_empty() {
            return Ok(HashMap::new());
        }
        let filter = format!(
            "id_account in (with recursive above (id_account) as (\
             select id_account from account where id_account in ({}) \
             union select up.cod_parent from account up join above on up.id_account = above.id_account \
             where up.cod_parent is not null) select id_account from above)",
            marks(1, wanted.len())
        );
        let rows = self.select(&filter, &ids(wanted.iter().copied()))?;
        let mut linked = HashMap::new();
        link(rows, &mut linked);
        Ok(wanted
            .iter()
            .filter_map(|id| {
                linked
                    .get(*id)
                    .map(|account| ((*id).to_owned(), Account::clone(account)))
            })
            .collect())
    }

    fn roots(&self) -> AccountingResult<Vec<Account>> {
        Ok(self
            .select(
                "cod_ledger = $1 and cod_parent is null",
                &[LEDGER_ID.into()],
            )?
            .into_iter()
            .map(|row| row.account)
            .collect())
    }

    /// As linhas já conhecem o pai: ele não é lido de novo para cada uma.
    fn children(&self, parent: &Account) -> AccountingResult<Vec<Account>> {
        let above = Arc::new(parent.clone());
        let mut children: Vec<Account> = self
            .select("cod_parent = $1", &[parent.id.as_str().into()])?
            .into_iter()
            .map(|row| {
                let mut account = row.account;
                account.parent = Some(Arc::clone(&above));
                account
            })
            .collect();
        by_name(&mut children);
        Ok(children)
    }

    /// O banco percorre as árvores de todas de `accounts` de uma vez (`with recursive`, semeado por `in`); `union`
    /// descarta as linhas já alcançadas. Subir pelos pais diz abaixo de qual delas cada linha está.
    fn descendants_of(
        &self,
        accounts: &[Account],
    ) -> AccountingResult<HashMap<String, Vec<Account>>> {
        if accounts.is_empty() {
            return Ok(HashMap::new());
        }
        let filter = format!(
            "id_account in (with recursive below (id_account) as (\
             select id_account from account where cod_parent in ({}) \
             union select child.id_account from account child join below on child.cod_parent = below.id_account) \
             select id_account from below)",
            marks(1, accounts.len())
        );
        let rows = self.select(
            &filter,
            &ids(accounts.iter().map(|account| account.id.as_str())),
        )?;
        let mut linked: HashMap<String, Arc<Account>> = accounts
            .iter()
            .map(|account| (account.id.clone(), Arc::new(account.clone())))
            .collect();
        let order = link(rows, &mut linked);

        let mut below: HashMap<String, Vec<Account>> = accounts
            .iter()
            .map(|account| (account.id.clone(), Vec::new()))
            .collect();
        for id in order {
            let Some(account) = linked.get(&id) else {
                continue;
            };
            let top = account
                .ancestors()
                .find(|above| below.contains_key(&above.id))
                .map(|above| above.id.clone());
            if let Some(top) = top {
                below.entry(top).or_default().push(Account::clone(account));
            }
        }
        for list in below.values_mut() {
            by_name(list);
        }
        Ok(below)
    }

    fn delete(&self, account: &Account) -> AccountingResult<()> {
        self.database
            .execute(
                "delete from account where id_account = $1",
                &[account.id.as_str().into()],
            )
            .map_err(infrastructure)
            .map(drop)
    }
}

/// `AccountJDBCRepositoryTest`, `AccountUseCaseTest`, `AccountInactiveTest` e `AccountDeleteRebaseTest` (as partes sem
/// o caso de uso de lançamentos, gravados aqui direto nas tabelas).
#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{AccountUseCase, LedgerAccountRules, LedgerUseCase};
    use crate::domain::{AccountType, LedgerRepository, NobodyListens, TransactionRepository};
    use crate::infra::testing::database_or_skip;
    use crate::infra::{
        SqlAccountTypeRepository, SqlLedgerRepository, SqlTransactionRepository, SqlTransactions,
    };
    use br_commons::chrono::{Date, YearMonth};

    struct Book {
        database: DataSource,
        repository: Arc<dyn AccountRepository>,
        types: Arc<dyn AccountTypeRepository>,
        accounts: AccountUseCase,
        ledger: LedgerUseCase,
    }

    impl Book {
        fn over(database: DataSource) -> Self {
            let types: Arc<dyn AccountTypeRepository> =
                Arc::new(SqlAccountTypeRepository::load(&database).unwrap());
            let repository: Arc<dyn AccountRepository> = Arc::new(SqlAccountRepository::new(
                database.clone(),
                Arc::clone(&types),
            ));
            let entries: Arc<dyn TransactionRepository> = Arc::new(SqlTransactionRepository::new(
                database.clone(),
                Arc::clone(&repository),
            ));
            let ledger_repository: Arc<dyn LedgerRepository> =
                Arc::new(SqlLedgerRepository::new(database.clone()));
            let transactions = Arc::new(SqlTransactions::new(database.clone()));
            let ledger = LedgerUseCase::new(
                Arc::clone(&ledger_repository),
                Arc::clone(&repository),
                Arc::clone(&entries),
                transactions.clone(),
            );
            let accounts = AccountUseCase::new(
                Arc::clone(&repository),
                Arc::clone(&types),
                Arc::clone(&entries),
                Arc::new(NobodyListens),
                transactions,
                Arc::new(LedgerAccountRules::new(ledger_repository, entries)),
            );
            Self {
                database,
                repository,
                types,
                accounts,
                ledger,
            }
        }

        fn kind(&self, code: &str) -> AccountType {
            self.types.find(code).unwrap().clone()
        }

        fn root(&self, code: &str) -> Account {
            self.repository
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.kind.code == code)
                .unwrap()
        }

        fn create(&self, code: &str, parent: &Account, name: &str) -> Account {
            self.accounts
                .create(name, &self.kind(code), Some(parent))
                .unwrap()
        }

        fn stored(&self, account: &Account) -> Account {
            self.repository.find(&account.id).unwrap().unwrap()
        }

        /// Um lançamento de `amount` de `from` para `to`, no dia `day`, gravado direto.
        fn entry(&self, from: &Account, to: &Account, day: Date) {
            let id = br_commons::strings::uuid();
            let now = Value::Timestamp(now_utc());
            self.database
                .execute(
                    "insert into transaction (id_transaction, num_installment_total, dat_posted_on, txt_description, \
                     tms_created_at, tms_updated_at) values ($1, 1, $2, 'Jantar', $3, $3)",
                    &[id.as_str().into(), Value::Date(day), now.clone()],
                )
                .unwrap();
            for (position, account, amount) in [(1, from, "-50"), (2, to, "50")] {
                self.database
                    .execute(
                        "insert into transaction_split (id_split, cod_transaction, cod_account, num_split, dec_amount, \
                         tms_created_at, tms_updated_at) values ($1, $2, $3, $4, cast($5 as numeric), $6, $6)",
                        &[
                            br_commons::strings::uuid().into(),
                            id.as_str().into(),
                            account.id.as_str().into(),
                            Value::Int(position),
                            amount.into(),
                            now.clone(),
                        ],
                    )
                    .unwrap();
            }
        }
    }

    fn day(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    /// Recusado com a chave `key` e os argumentos `args`, como texto.
    fn refused<T: std::fmt::Debug>(result: AccountingResult<T>, key: &str, args: &[&str]) {
        let error = result.expect_err("refused");
        assert_eq!(error.key(), key, "{error}");
        let given: Vec<String> = error.args().iter().map(ToString::to_string).collect();
        assert_eq!(given, args, "{error}");
    }

    fn names(accounts: &[Account]) -> Vec<&str> {
        accounts
            .iter()
            .map(|account| account.name.as_str())
            .collect()
    }

    #[test]
    fn an_account_comes_back_with_its_parents_up_to_the_root() {
        let book = Book::over(database_or_skip!());
        let assets = book.root("ASSET");
        let banks = book.create("ASSET", &assets, "Contas Bancárias");
        let bank = book.create("BANK", &banks, "BB");

        let found = book.stored(&bank);
        assert_eq!(found.name, "BB");
        assert_eq!(found.kind.code, "BANK");
        let parent = found.parent().unwrap();
        assert_eq!(parent, &banks);
        assert_eq!(parent.name, "Contas Bancárias");
        assert_eq!(parent.parent().unwrap(), &assets);
        assert!(book.stored(&assets).is_root());
        assert_eq!(found.accounting().code, "ASSET");
        assert_eq!(found.group(), Some(&banks));
        assert_eq!(found.root(), &assets);
        assert!(book.repository.find("nada").unwrap().is_none());
        assert!(book.repository.find_all(&[]).unwrap().is_empty());
    }

    #[test]
    fn the_sequence_follows_the_order_of_first_write() {
        let book = Book::over(database_or_skip!());
        let assets = book.root("ASSET");
        let first = book.create("ASSET", &assets, "Primeira");
        let second = book.create("ASSET", &assets, "Segunda");
        let sequence = |account: &Account| -> i64 {
            book.database
                .query(
                    "select num_sequence from account where id_account = $1",
                    &[account.id.as_str().into()],
                )
                .unwrap()[0]
                .get_at(0)
                .unwrap()
        };
        assert!(sequence(&second) > sequence(&first));
    }

    #[test]
    fn children_and_descendants_come_by_name_regardless_of_accents() {
        let book = Book::over(database_or_skip!());
        let income = book.root("INCOME");
        let expenses = book.root("EXPENSE");
        let empty = book.root("EQUITY");
        let salary = book.create("INCOME", &income, "Salário");
        let home = book.create("EXPENSE", &expenses, "Moradia");
        let rent = book.create("EXPENSE", &home, "Aluguel");
        let food = book.create("EXPENSE", &expenses, "Água");

        assert_eq!(
            names(&book.repository.children(&expenses).unwrap()),
            ["Água", "Moradia"]
        );
        let below = book
            .repository
            .descendants_of(&[income.clone(), expenses.clone(), empty.clone()])
            .unwrap();
        assert_eq!(below[&income.id], [salary]);
        assert_eq!(
            below[&expenses.id],
            [food.clone(), rent.clone(), home.clone()]
        );
        assert!(below[&empty.id].is_empty());
        let read_rent = below[&expenses.id]
            .iter()
            .find(|account| **account == rent)
            .unwrap();
        assert_eq!(read_rent.parent().unwrap(), &home);
        assert_eq!(read_rent.parent().unwrap().parent().unwrap(), &expenses);
        assert!(book.repository.descendants_of(&[]).unwrap().is_empty());

        let chart = book.repository.chart().unwrap();
        let at = chart
            .iter()
            .position(|account| *account == expenses)
            .unwrap();
        assert_eq!(
            names(&chart[at..at + 4]),
            ["EXPENSE", "Água", "Moradia", "Aluguel"]
        );
        assert_eq!(
            names(&book.repository.expenses().unwrap()),
            ["Água", "Moradia", "Aluguel"]
        );
    }

    #[test]
    fn an_account_renamed_and_moved_keeps_the_rest() {
        let book = Book::over(database_or_skip!());
        let assets = book.root("ASSET");
        let group = book.create("ASSET", &assets, "Grupo 1");
        let other = book.create("ASSET", &assets, "Grupo 2");
        let bank = book.create("BANK", &group, "Banco A");
        book.create("BANK", &group, "Banco B");

        let renamed = book
            .accounts
            .update(&bank, Some(&group), "Banco Z", &bank.kind)
            .unwrap();
        assert_eq!(renamed.name, "Banco Z");
        let moved = book
            .accounts
            .update(&bank, Some(&other), " Conta Modificada ", &bank.kind)
            .unwrap();
        let found = book.stored(&moved);
        assert_eq!(found.name, "Conta Modificada");
        assert_eq!(found.parent(), Some(&other));
    }

    #[test]
    fn the_rules_of_the_chart_refuse_a_write() {
        let book = Book::over(database_or_skip!());
        let assets = book.root("ASSET");
        let group = book.create("ASSET", &assets, "Contas Bancárias");
        let bank = book.create("BANK", &group, "Banco A");
        let liability = book.kind("LIABILITY");

        refused(
            book.accounts.create("XXX", &liability, None),
            "account.parent.required",
            &[],
        );
        refused(
            book.accounts.create(" X ", &liability, Some(&group)),
            "account.name.min_length",
            &["2"],
        );
        refused(
            book.accounts.create("Outro", &liability, Some(&bank)),
            "account.parent.not_accounting",
            &[],
        );
        refused(
            book.accounts.create("banco á", &bank.kind, Some(&group)),
            "account.name.duplicate",
            &["banco á"],
        );
        refused(
            book.accounts.update(&group, Some(&bank), "X1", &group.kind),
            "account.parent.not_accounting",
            &[],
        );
        refused(
            book.accounts
                .update(&group, Some(&group), "X1", &group.kind),
            "account.parent.cycle",
            &[],
        );
        refused(
            book.accounts
                .update(&group, Some(&assets), "X1", &bank.kind),
            "account.group.not_accounting",
            &[],
        );
        refused(
            book.accounts.update(&group, None, "X1", &group.kind),
            "account.parent.required",
            &[],
        );

        let kept = book
            .accounts
            .update(&assets, None, &assets.name, &assets.kind)
            .unwrap();
        assert!(kept.is_root());
        assert_eq!(kept.name, "ASSET");
    }

    #[test]
    fn the_natures_come_once_each_in_the_order_of_the_types() {
        let book = Book::over(database_or_skip!());
        let natures: Vec<(String, bool)> = book
            .accounts
            .natures()
            .into_iter()
            .map(|nature| (nature.code, nature.financial))
            .collect();
        assert_eq!(
            natures,
            [
                ("FINANCE".to_owned(), true),
                ("ACCOUNTING".to_owned(), false)
            ]
        );
    }

    #[test]
    fn a_freeze_reaches_below_and_is_kept_by_an_edition() {
        let book = Book::over(database_or_skip!());
        let banks = book.create("ASSET", &book.root("ASSET"), "Bancos");
        let bank = book.create("BANK", &banks, "Banco A");
        book.ledger.inactivate(&banks, true).unwrap();

        let stored = book.stored(&bank);
        assert!(!stored.inactive && stored.frozen());
        let renamed = book
            .accounts
            .update(&banks, Some(&book.root("ASSET")), "Bancos 2", &banks.kind)
            .unwrap();
        assert!(book.stored(&renamed).inactive);

        book.ledger.inactivate(&banks, false).unwrap();
        assert!(!book.stored(&bank).frozen());
    }

    #[test]
    fn a_root_or_an_account_that_is_gone_is_not_frozen() {
        let book = Book::over(database_or_skip!());
        let root = book.root("EXPENSE");
        refused(
            book.ledger.inactivate(&root, true),
            "account.root.not_inactivable",
            &[],
        );
        let gone = Account::new(
            "00000000-0000-0000-0000-00000000000f",
            "X",
            root.kind.clone(),
            Some(root),
        );
        refused(
            book.ledger.inactivate(&gone, true),
            "account.not_found",
            &["00000000-0000-0000-0000-00000000000f"],
        );
    }

    #[test]
    fn an_account_without_transactions_goes_with_its_subaccounts() {
        let book = Book::over(database_or_skip!());
        let assets = book.root("ASSET");
        let group = book.create("ASSET", &assets, "Contas Bancárias");
        let bank = book.create("BANK", &group, "Banco A");
        refused(
            book.accounts.delete(&assets, None),
            "account.root.not_deletable",
            &[],
        );

        book.accounts.delete(&group, None).unwrap();
        assert!(book.repository.find(&group.id).unwrap().is_none());
        assert!(book.repository.find(&bank.id).unwrap().is_none());
        refused(
            book.accounts.delete(&group, None),
            "account.not_found",
            &[group.id.as_str()],
        );
    }

    #[test]
    fn the_transactions_move_before_the_account_goes() {
        let book = Book::over(database_or_skip!());
        let bank = book.create("ASSET", &book.root("ASSET"), "Cofre");
        let expenses = book.root("EXPENSE");
        let leisure = book.create("EXPENSE", &expenses, "Lazer");
        let games = book.create("EXPENSE", &leisure, "Games");
        let market = book.create("EXPENSE", &expenses, "Mercado");
        let frozen = book.create("EXPENSE", &expenses, "Jogos");
        book.entry(&bank, &games, day(2026, 10, 15));
        assert_eq!(book.ledger.transactions(&leisure), Ok(1));

        refused(
            book.accounts.delete(&leisure, None),
            "account.rebase.required",
            &["1"],
        );
        refused(
            book.accounts.delete(&leisure, Some(&games)),
            "account.rebase.within",
            &[],
        );
        refused(
            book.accounts.delete(&leisure, Some(&expenses)),
            "account.rebase.not_ledger",
            &[],
        );
        book.ledger.inactivate(&frozen, true).unwrap();
        refused(
            book.accounts.delete(&leisure, Some(&frozen)),
            "account.rebase.inactive",
            &[],
        );
        let gone = Account::new(
            "00000000-0000-0000-0000-00000000000f",
            "X",
            market.kind.clone(),
            None,
        );
        refused(
            book.accounts.delete(&leisure, Some(&gone)),
            "account.not_found",
            &["00000000-0000-0000-0000-00000000000f"],
        );
        book.ledger.close(YearMonth::new(2026, 10)).unwrap();
        refused(
            book.accounts.delete(&leisure, Some(&market)),
            "ledger.closed",
            &["2026", "10"],
        );
        assert_eq!(book.ledger.transactions(&leisure), Ok(1));

        book.ledger.close(None).unwrap();
        book.accounts.delete(&leisure, Some(&market)).unwrap();
        assert_eq!(book.ledger.transactions(&market), Ok(1));
        assert!(book.repository.find(&games.id).unwrap().is_none());
    }
}
