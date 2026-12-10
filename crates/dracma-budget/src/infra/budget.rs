//! Tabelas `budget` e `budget_item`: uma linha por orçamento, o de um ano, e uma por conta e mês planejados. O domínio
//! não guarda id de orçamento: o repositório acha a linha pelo ano e junta os itens no orçamento. Gravar acha a linha,
//! ou a grava, e então apaga os itens e os grava de novo num comando, na transação de quem chama. Todo orçamento é do
//! livro [`LEDGER_ID`].

use super::{amount, infrastructure, marks};
use crate::domain::{Budget, BudgetItem, BudgetRepository, amount_max};
use br_commons::chrono::DateTime;
use br_commons::persistence::sql::{DataSource, Value};
use dracma_accounting::domain::{Account, AccountingResult, LEDGER_ID};
use std::time::{SystemTime, UNIX_EPOCH};

/// Os orçamentos no PostgreSQL.
#[derive(Clone)]
pub struct SqlBudgetRepository {
    database: DataSource,
}

impl SqlBudgetRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }

    /// O id da linha do orçamento de `year`, se há.
    fn row(&self, year: i32) -> AccountingResult<Option<String>> {
        let rows = self
            .database
            .query(
                "select id_budget from budget where cod_ledger = $1 and num_year = $2",
                &[LEDGER_ID.into(), Value::Int(i64::from(year))],
            )
            .map_err(infrastructure)?;
        rows.first()
            .map(|row| row.get_at(0))
            .transpose()
            .map_err(infrastructure)
    }

    /// Os itens do orçamento `id` no lugar dos gravados antes, num comando.
    fn write(&self, id: &str, items: &[BudgetItem]) -> AccountingResult<()> {
        self.database
            .execute(
                "delete from budget_item where cod_budget = $1",
                &[id.into()],
            )
            .map_err(infrastructure)?;
        if items.is_empty() {
            return Ok(());
        }
        let rows: Vec<String> = (0..items.len())
            .map(|index| {
                let first = index * 4 + 1;
                format!(
                    "(${first}, ${}, ${}, cast(${} as numeric))",
                    first + 1,
                    first + 2,
                    first + 3
                )
            })
            .collect();
        let values: Vec<Value> = items
            .iter()
            .flat_map(|item| {
                [
                    id.into(),
                    item.account.as_str().into(),
                    Value::Int(i64::from(item.month)),
                    item.amount.plain().into(),
                ]
            })
            .collect();
        self.database
            .execute(
                &format!(
                    "insert into budget_item (cod_budget, cod_account, num_month, dec_amount) values {}",
                    rows.join(", ")
                ),
                &values,
            )
            .map_err(infrastructure)
            .map(drop)
    }
}

/// O instante atual em UTC, como o Java grava `tms_*`.
fn now_utc() -> DateTime {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    DateTime::from_epoch_seconds(
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX),
        since.subsec_nanos(),
    )
}

impl BudgetRepository for SqlBudgetRepository {
    /// O orçamento com os itens numa leitura: um `left join`, para que um orçamento sem itens ainda venha.
    fn annual(&self, year: i32) -> AccountingResult<Option<Budget>> {
        let rows = self
            .database
            .query(
                "select i.cod_account, cast(i.num_month as integer) as num_month, \
                 cast(i.dec_amount as text) as dec_amount \
                 from budget b left join budget_item i on i.cod_budget = b.id_budget \
                 where b.cod_ledger = $1 and b.num_year = $2 \
                 order by i.cod_account, i.num_month",
                &[LEDGER_ID.into(), Value::Int(i64::from(year))],
            )
            .map_err(infrastructure)?;
        if rows.is_empty() {
            return Ok(None);
        }
        let mut items = Vec::new();
        for row in &rows {
            let account: Option<String> = row.get("cod_account").map_err(infrastructure)?;
            let Some(account) = account else {
                continue;
            };
            let month: i32 = row.get("num_month").map_err(infrastructure)?;
            let value: String = row.get("dec_amount").map_err(infrastructure)?;
            items.push(BudgetItem::new(
                account,
                u8::try_from(month).unwrap_or_default(),
                amount(&value)?,
            ));
        }
        Ok(Some(Budget { year, items }))
    }

    fn store(&self, budget: &Budget) -> AccountingResult<()> {
        let id = match self.row(budget.year)? {
            Some(id) => id,
            None => {
                let id = br_commons::strings::uuid();
                let now = Value::Timestamp(now_utc());
                self.database
                    .execute(
                        "insert into budget (cod_ledger, id_budget, num_year, tms_created_at, tms_updated_at) \
                         values ($1, $2, $3, $4, $4)",
                        &[
                            LEDGER_ID.into(),
                            id.as_str().into(),
                            Value::Int(i64::from(budget.year)),
                            now,
                        ],
                    )
                    .map_err(infrastructure)?;
                id
            }
        };
        self.write(&id, &budget.items)
    }

    /// Cada orçamento com item de `accounts` os junta, com o item de `into` no mesmo mês, num item de `into` por mês: a
    /// soma, até [`amount_max`]. Três comandos, qualquer que seja o número de orçamentos: os itens de `into` que já
    /// existem somam o que vem, os meses em que ele não tem item ganham um, e os itens de `accounts` saem.
    fn rebase(&self, accounts: &[Account], into: &Account) -> AccountingResult<()> {
        let mut moved: Vec<&str> = Vec::new();
        for account in accounts {
            if !moved.contains(&account.id.as_str()) {
                moved.push(&account.id);
            }
        }
        if moved.is_empty() {
            return Ok(());
        }
        // $1 o teto, $2 o destino, $3.. as contas que saem
        let within = format!("in ({})", marks(3, moved.len()));
        let mut values: Vec<Value> = vec![amount_max().plain().into(), into.id.as_str().into()];
        values.extend(moved.iter().map(|id| Value::from(*id)));
        let same_month = "m.cod_budget = t.cod_budget and m.num_month = t.num_month";
        self.database
            .execute(
                &format!(
                    "update budget_item t set dec_amount = least(cast($1 as numeric), t.dec_amount + \
                     (select sum(m.dec_amount) from budget_item m where {same_month} and m.cod_account {within})) \
                     where t.cod_account = $2 \
                     and exists (select 1 from budget_item m where {same_month} and m.cod_account {within})"
                ),
                &values,
            )
            .map_err(infrastructure)?;
        self.database
            .execute(
                &format!(
                    "insert into budget_item (cod_budget, cod_account, num_month, dec_amount) \
                     select m.cod_budget, $2, m.num_month, least(cast($1 as numeric), sum(m.dec_amount)) \
                     from budget_item m where m.cod_account {within} \
                     and not exists (select 1 from budget_item t where {same_month} and t.cod_account = $2) \
                     group by m.cod_budget, m.num_month"
                ),
                &values,
            )
            .map_err(infrastructure)?;
        self.database
            .execute(
                &format!(
                    "delete from budget_item where cod_account in ({})",
                    marks(1, moved.len())
                ),
                &values[2..],
            )
            .map_err(infrastructure)
            .map(drop)
    }
}

/// `BudgetJDBCRepositoryTest.java`, `BudgetRebaseTest.java` e a parte de orçamento de `AccountDeleteRebaseTest.java`.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{BudgetAccountRebased, BudgetUseCase};
    use crate::infra::SqlRealizedRepository;
    use crate::infra::testing::database_or_skip;
    use br_commons::money::MonetaryAmount;
    use dracma_accounting::app::{AccountUseCase, LedgerAccountRules, Transactions};
    use dracma_accounting::domain::{AccountRepository, AccountTypeRepository};
    use dracma_accounting::infra::{
        SqlAccountRepository, SqlAccountTypeRepository, SqlLedgerRepository,
        SqlTransactionRepository, SqlTransactions,
    };
    use std::collections::HashSet;
    use std::sync::Arc;

    /// A raiz de despesas, gravada pela V1.
    const EXPENSES: &str = "00000000-0000-0000-0000-000000000005";

    fn money(whole: i64) -> MonetaryAmount {
        MonetaryAmount::of_whole(whole)
    }

    #[test]
    fn the_budget_of_a_year_is_stored_with_its_year_and_storing_it_again_rewrites_it() {
        let database = database_or_skip!();
        let repository = SqlBudgetRepository::new(database.clone());
        repository.store(&Budget::empty(2091)).unwrap();
        let rows = database
            .query(
                "select cast(num_year as integer) from budget where num_year = 2091",
                &[],
            )
            .unwrap();
        assert_eq!(rows[0].get_at::<i32>(0).unwrap(), 2091);
        repository.store(&Budget::empty(2091)).unwrap();
        assert!(repository.annual(2091).unwrap().is_some());
    }

    #[test]
    fn a_budget_comes_with_its_items_in_one_read_and_one_without_items_still_comes() {
        let database = database_or_skip!();
        let repository = SqlBudgetRepository::new(database);
        let items = vec![
            BudgetItem::new(EXPENSES, 1, money(10)),
            BudgetItem::new(EXPENSES, 3, MonetaryAmount::cents(3_050)),
        ];
        repository.store(&Budget::empty(2092)).unwrap();
        repository
            .store(&Budget {
                year: 2093,
                items: items.clone(),
            })
            .unwrap();

        assert!(repository.annual(2092).unwrap().unwrap().items.is_empty());
        let full = repository.annual(2093).unwrap().unwrap();
        assert_eq!(full.year, 2093);
        assert_eq!(full.items, items);
        assert_eq!(repository.annual(2094).unwrap(), None);

        repository
            .store(&Budget {
                year: 2093,
                items: items[1..].to_vec(),
            })
            .unwrap();
        assert_eq!(repository.annual(2093).unwrap().unwrap().items, items[1..]);
    }

    struct Fixture {
        database: DataSource,
        accounts: AccountUseCase,
        repository: Arc<dyn AccountRepository>,
        budgets: BudgetUseCase,
    }

    impl Fixture {
        fn new(database: DataSource) -> Self {
            let transactions: Arc<dyn Transactions> =
                Arc::new(SqlTransactions::new(database.clone()));
            let types: Arc<dyn AccountTypeRepository> =
                Arc::new(SqlAccountTypeRepository::load(&database).unwrap());
            let repository: Arc<dyn AccountRepository> = Arc::new(SqlAccountRepository::new(
                database.clone(),
                Arc::clone(&types),
            ));
            let entries = Arc::new(SqlTransactionRepository::new(
                database.clone(),
                Arc::clone(&repository),
            ));
            let stored: Arc<dyn BudgetRepository> =
                Arc::new(SqlBudgetRepository::new(database.clone()));
            let accounts = AccountUseCase::new(
                Arc::clone(&repository),
                types,
                entries.clone(),
                Arc::new(BudgetAccountRebased::new(Arc::clone(&stored))),
                Arc::clone(&transactions),
                Arc::new(LedgerAccountRules::new(
                    Arc::new(SqlLedgerRepository::new(database.clone())),
                    entries,
                )),
            );
            let budgets = BudgetUseCase::new(
                stored,
                Arc::clone(&repository),
                Arc::new(SqlRealizedRepository::new(database.clone())),
                transactions,
            );
            Self {
                database,
                accounts,
                repository,
                budgets,
            }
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
            let kind = self.accounts.kind(code).unwrap().clone();
            self.accounts.create(name, &kind, Some(parent)).unwrap()
        }
    }

    #[test]
    fn rebasing_no_accounts_changes_nothing() {
        let fixture = Fixture::new(database_or_skip!());
        let into = fixture.root("EXPENSE");
        SqlBudgetRepository::new(fixture.database.clone())
            .rebase(&[], &into)
            .unwrap();
    }

    #[test]
    fn what_the_budgets_plan_for_the_account_moves_with_its_transactions() {
        let fixture = Fixture::new(database_or_skip!());
        let bank = fixture.create("BANK", &fixture.root("ASSET"), "BTG Banking");
        let expenses = fixture.root("EXPENSE");
        let market = fixture.create("EXPENSE", &expenses, "Mercado");
        let food = fixture.create("EXPENSE", &expenses, "Alimentação");
        let restaurants = fixture.create("EXPENSE", &expenses, "Restaurantes");
        crate::infra::realized::tests::entry(&fixture.database, &bank, &market, "2026-10-15");
        fixture
            .budgets
            .save(
                2027,
                vec![
                    BudgetItem::new(&market.id, 5, money(100)),
                    BudgetItem::new(&food.id, 5, money(50)),
                    BudgetItem::new(&market.id, 6, amount_max()),
                    BudgetItem::new(&food.id, 6, amount_max()),
                    BudgetItem::new(&restaurants.id, 5, money(10)),
                ],
            )
            .unwrap();

        fixture.accounts.delete(&market, Some(&food)).unwrap();
        let items: HashSet<BudgetItem> = fixture
            .budgets
            .budget(2027)
            .unwrap()
            .items
            .into_iter()
            .collect();
        assert_eq!(
            items,
            HashSet::from([
                BudgetItem::new(&food.id, 5, money(150)),
                BudgetItem::new(&food.id, 6, amount_max()),
                BudgetItem::new(&restaurants.id, 5, money(10)),
            ])
        );
    }

    #[test]
    fn a_month_without_an_item_of_the_target_gets_one() {
        let fixture = Fixture::new(database_or_skip!());
        let bank = fixture.create("BANK", &fixture.root("ASSET"), "Banco");
        let expenses = fixture.root("EXPENSE");
        let home = fixture.create("EXPENSE", &expenses, "Moradia");
        let rent = fixture.create("EXPENSE", &home, "Aluguel");
        let water = fixture.create("EXPENSE", &home, "Água");
        let other = fixture.create("EXPENSE", &expenses, "Outros");
        crate::infra::realized::tests::entry(&fixture.database, &bank, &rent, "2026-10-15");
        fixture
            .budgets
            .save(
                2027,
                vec![
                    BudgetItem::new(&rent.id, 2, money(7)),
                    BudgetItem::new(&water.id, 2, money(3)),
                    BudgetItem::new(&water.id, 4, money(1)),
                ],
            )
            .unwrap();
        fixture.accounts.delete(&home, Some(&other)).unwrap();
        let items: HashSet<BudgetItem> = fixture
            .budgets
            .budget(2027)
            .unwrap()
            .items
            .into_iter()
            .collect();
        assert_eq!(
            items,
            HashSet::from([
                BudgetItem::new(&other.id, 2, money(10)),
                BudgetItem::new(&other.id, 4, money(1)),
            ])
        );
    }
}
