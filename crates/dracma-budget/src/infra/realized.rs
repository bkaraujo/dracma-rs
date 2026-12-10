//! O realizado, lido das pernas de `transaction_split` (`s`) junto ao seu `transaction` (`t`), como o
//! `ReportJDBCRepository.monthly` do Java: cada perna conta no seu dia efetivo, o da parcela ou senão o da compra, e
//! só as realizadas. Só lê: as escritas das duas tabelas são do contexto de lançamentos.

use super::{amount, infrastructure};
use crate::domain::{MonthlyNet, RealizedRepository};
use br_commons::chrono::Date;
use br_commons::persistence::sql::{DataSource, Value};
use dracma_accounting::domain::{AccountingResult, LEDGER_ID};

/// O dia em que uma perna conta: o da parcela, ou o da compra quando à vista.
const EFFECTIVE: &str = "coalesce(s.dat_installment_due, t.dat_posted_on)";

/// O realizado no PostgreSQL.
#[derive(Clone)]
pub struct SqlRealizedRepository {
    database: DataSource,
}

impl SqlRealizedRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }
}

impl RealizedRepository for SqlRealizedRepository {
    /// Uma `sum` por conta e mês: a coluna já guarda negativo o que sai. As contas vêm de uma subconsulta, as do livro
    /// de natureza que não é financeira, para que nenhuma lista delas viaje.
    fn monthly(&self, year: i32) -> AccountingResult<Vec<MonthlyNet>> {
        let (Some(first), Some(last)) = (Date::new(year, 1, 1), Date::new(year, 12, 31)) else {
            return Ok(Vec::new());
        };
        let rows = self
            .database
            .query(
                &format!(
                    "select s.cod_account, cast(extract(month from {EFFECTIVE}) as integer) as num_month, \
                     cast(sum(s.dec_amount) as text) as dec_net \
                     from transaction_split s join transaction t on t.id_transaction = s.cod_transaction \
                     where s.cod_account in (select a.id_account from account a \
                     join account_type k on k.txt_code = a.txt_type \
                     join account_nature n on n.txt_code = k.txt_nature \
                     where a.cod_ledger = $1 and n.flg_financial = 0) \
                     and {EFFECTIVE} between $2 and $3 and s.flg_realized = 1 \
                     group by s.cod_account, extract(month from {EFFECTIVE})"
                ),
                &[LEDGER_ID.into(), Value::Date(first), Value::Date(last)],
            )
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| {
                let account: String = row.get("cod_account").map_err(infrastructure)?;
                let month: i32 = row.get("num_month").map_err(infrastructure)?;
                let net: String = row.get("dec_net").map_err(infrastructure)?;
                Ok(MonthlyNet {
                    account,
                    month: u8::try_from(month).unwrap_or_default(),
                    net: amount(&net)?,
                })
            })
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::app::BudgetUseCase;
    use crate::infra::SqlBudgetRepository;
    use crate::infra::testing::database_or_skip;
    use br_commons::chrono::DateTime;
    use br_commons::money::MonetaryAmount;
    use dracma_accounting::app::{AccountUseCase, LedgerAccountRules};
    use dracma_accounting::domain::{
        Account, AccountRepository, AccountTypeRepository, NobodyListens,
    };
    use dracma_accounting::infra::{
        SqlAccountRepository, SqlAccountTypeRepository, SqlLedgerRepository,
        SqlTransactionRepository, SqlTransactions,
    };
    use std::sync::Arc;

    /// Um lançamento realizado de 50 de `from` para `to`, no dia `day` (`yyyy-MM-dd`), gravado direto (o caso de uso de
    /// lançamentos é da DRC-23).
    pub(crate) fn entry(database: &DataSource, from: &Account, to: &Account, day: &str) {
        let id = br_commons::strings::uuid();
        let now = Value::Timestamp(DateTime::from_epoch_seconds(1_790_000_000, 0));
        database
            .execute(
                "insert into transaction (id_transaction, num_installment_total, dat_posted_on, txt_description, \
                 tms_created_at, tms_updated_at) values ($1, 1, $2, 'Feira', $3, $3)",
                &[
                    id.as_str().into(),
                    Value::Date(Date::parse_iso(day).unwrap()),
                    now.clone(),
                ],
            )
            .unwrap();
        for (position, account, value) in [(1, from, "-50"), (2, to, "50")] {
            database
                .execute(
                    "insert into transaction_split (id_split, cod_transaction, cod_account, num_split, dec_amount, \
                     tms_created_at, tms_updated_at) values ($1, $2, $3, $4, cast($5 as numeric), $6, $6)",
                    &[
                        br_commons::strings::uuid().into(),
                        id.as_str().into(),
                        account.id.as_str().into(),
                        Value::Int(position),
                        value.into(),
                        now.clone(),
                    ],
                )
                .unwrap();
        }
    }

    #[test]
    fn each_account_realizes_its_own_net_plus_that_below_it_read_as_its_statement() {
        let database = database_or_skip!();
        let transactions = Arc::new(SqlTransactions::new(database.clone()));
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
        let accounts = AccountUseCase::new(
            Arc::clone(&repository),
            types,
            entries.clone(),
            Arc::new(NobodyListens),
            transactions.clone(),
            Arc::new(LedgerAccountRules::new(
                Arc::new(SqlLedgerRepository::new(database.clone())),
                entries,
            )),
        );
        let root = |code: &str| {
            repository
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.kind.code == code)
                .unwrap()
        };
        let create = |code: &str, parent: &Account, name: &str| {
            accounts
                .create(name, accounts.kind(code).unwrap(), Some(parent))
                .unwrap()
        };
        let bank = create("BANK", &root("ASSET"), "Banco");
        let home = create("EXPENSE", &root("EXPENSE"), "Moradia");
        let rent = create("EXPENSE", &home, "Aluguel");
        let salary = create("INCOME", &root("INCOME"), "Salário");
        entry(&database, &bank, &rent, "2026-03-10");
        entry(&database, &bank, &rent, "2026-03-20");
        entry(&database, &salary, &bank, "2026-12-05");
        entry(&database, &bank, &rent, "2025-03-10");

        let budgets = BudgetUseCase::new(
            Arc::new(SqlBudgetRepository::new(database.clone())),
            Arc::clone(&repository),
            Arc::new(SqlRealizedRepository::new(database)),
            transactions,
        );
        let realized = budgets.realized(2026).unwrap();
        let month = |account: &Account, month: usize| realized[&account.id][month - 1].plain();
        assert_eq!(month(&rent, 3), "100.00");
        assert_eq!(month(&home, 3), "100.00");
        assert_eq!(month(&root("EXPENSE"), 3), "100.00");
        assert_eq!(month(&rent, 4), "0.00");
        assert_eq!(month(&salary, 12), "50.00");
        assert_eq!(month(&root("INCOME"), 12), "50.00");
        assert!(!realized.contains_key(&bank.id));
        assert_eq!(realized[&rent.id].len(), 12);
        assert_eq!(
            budgets.realized(2025).unwrap()[&rent.id][2],
            MonetaryAmount::of_whole(50)
        );
    }
}
