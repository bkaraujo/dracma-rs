//! Os tipos de `account_type`, cada um com a natureza de `account_nature`, lidos uma vez ao criar o repositório: só uma
//! migração os muda, e toda leitura de conta pede o seu tipo.

use crate::domain::{AccountNature, AccountType, AccountTypeRepository, AccountingResult};
use br_commons::persistence::sql::{DataSource, Row, SqlError, SqlResult, Value};

/// Os tipos de conta, lidos do PostgreSQL.
#[derive(Debug, Clone)]
pub struct SqlAccountTypeRepository {
    types: Vec<AccountType>,
}

impl SqlAccountTypeRepository {
    /// Lê os tipos de `database`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn load(database: &DataSource) -> AccountingResult<Self> {
        // as duas tabelas têm txt_code: as colunas do tipo vão pelo apelido da tabela
        let rows = database
            .query(
                "select kind.txt_code, kind.txt_nature, kind.num_order, kind.flg_statement, kind.flg_reversed, \
                 kind.flg_balance_sheet, kind.flg_default_statement, kind.flg_evolution, kind.flg_revenue, \
                 nature.flg_financial \
                 from account_type kind \
                 join account_nature nature on nature.txt_code = kind.txt_nature \
                 order by kind.num_order",
                &[],
            )
            .map_err(super::infrastructure)?;
        let types = rows
            .iter()
            .map(map)
            .collect::<SqlResult<Vec<_>>>()
            .map_err(super::infrastructure)?;
        Ok(Self { types })
    }
}

impl AccountTypeRepository for SqlAccountTypeRepository {
    fn list(&self) -> &[AccountType] {
        &self.types
    }
}

fn map(row: &Row) -> SqlResult<AccountType> {
    Ok(AccountType {
        code: row.get("txt_code")?,
        nature: AccountNature {
            code: row.get("txt_nature")?,
            financial: flag(row, "flg_financial")?,
        },
        order: number(row, "num_order")?,
        allow_statement: flag(row, "flg_statement")?,
        reversed: flag(row, "flg_reversed")?,
        balance_sheet: flag(row, "flg_balance_sheet")?,
        default_statement: flag(row, "flg_default_statement")?,
        evolution: flag(row, "flg_evolution")?,
        revenue: flag(row, "flg_revenue")?,
    })
}

/// Uma coluna `numeric` inteira (o driver a entrega em dígitos).
fn number(row: &Row, column: &str) -> SqlResult<i32> {
    match row.value(column)? {
        Value::Int(number) => {
            i32::try_from(*number).map_err(|_| SqlError::new(format!("{column} out of range")))
        }
        Value::Numeric(digits) => digits
            .parse()
            .map_err(|_| SqlError::new(format!("{column} is not an integer: {digits}"))),
        other => Err(SqlError::new(format!(
            "{column} is not a number: {other:?}"
        ))),
    }
}

/// Uma coluna `numeric(1)` 0/1.
fn flag(row: &Row, column: &str) -> SqlResult<bool> {
    Ok(number(row, column)? != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::testing::database_or_skip;

    #[test]
    fn the_types_of_v1_come_in_their_order_with_their_nature_and_flags() {
        let database = database_or_skip!();
        let types = SqlAccountTypeRepository::load(&database).unwrap();
        let codes: Vec<&str> = types.list().iter().map(|kind| kind.code.as_str()).collect();
        assert_eq!(
            codes,
            [
                "BANK",
                "CASH",
                "CREDIT",
                "BROKER",
                "ASSET",
                "LIABILITY",
                "EQUITY",
                "EXPENSE",
                "INCOME"
            ]
        );
        let bank = types.find("BANK").unwrap();
        assert_eq!(bank.order, 1);
        assert_eq!(
            bank.nature,
            AccountNature {
                code: "FINANCE".to_owned(),
                financial: true
            }
        );
        assert!(bank.allow_statement && bank.default_statement);
        assert!(!bank.reversed && !bank.balance_sheet && !bank.evolution && !bank.revenue);

        let income = types.find("INCOME").unwrap();
        assert!(!income.nature.financial);
        assert!(income.reversed && income.evolution && income.revenue);
        assert!(!income.allow_statement);

        let asset = types.find("ASSET").unwrap();
        assert!(asset.balance_sheet && !asset.allow_statement);
        assert!(types.find("EQUITY").unwrap().reversed);
        assert!(types.find("NOTHING").is_none());
    }
}
