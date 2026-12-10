//! O livro (`ledger`): raiz dos dados. Fechado até o fim de um mês, nenhuma transação até ali é gravada, regravada ou
//! removida.

use super::AccountingResult;
use br_commons::chrono::YearMonth;

/// O livro da aplicação, a linha que a V1 grava.
pub const LEDGER_ID: &str = "00000000-0000-0000-0000-000000000000";

/// O fechamento do livro.
pub trait LedgerRepository: Send + Sync {
    /// O último mês fechado; `None`, o livro está aberto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn closed_period(&self) -> AccountingResult<Option<YearMonth>>;

    /// Fecha o livro até o fim de `period`, no lugar do mês fechado antes; `None` o reabre.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn close(&self, period: Option<YearMonth>) -> AccountingResult<()>;
}
