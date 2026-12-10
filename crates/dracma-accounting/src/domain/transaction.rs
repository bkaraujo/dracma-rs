//! Os lançamentos, por enquanto só o que o plano de contas lhes pergunta.

use super::{Account, AccountingResult};
use br_commons::chrono::Date;

/// O que dos lançamentos o plano de contas pergunta (`TransactionRepository` do Java, a parte das contas).
pub trait TransactionRepository: Send + Sync {
    /// Quantos lançamentos têm uma perna em uma de `accounts`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn count(&self, accounts: &[Account]) -> AccountingResult<i64>;

    /// O último dia em que conta, até `last`, uma perna em uma de `accounts`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn latest(&self, accounts: &[Account], last: Date) -> AccountingResult<Option<Date>>;

    /// Move cada perna de `accounts` para `into`, no lugar: o resto de cada lançamento fica como estava.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn rebase(&self, accounts: &[Account], into: &Account) -> AccountingResult<()>;
}
