//! Modelo, regras e portas de repositório.
//!
//! O orçamento do ano ([`Budget`]) planeja, mês a mês, as contas de receita e despesa: um [`BudgetItem`] por conta e mês
//! com algo planejado; um mês sem item não planeja nada. Um orçamento por ano.

use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::{Account, AccountingResult};

/// O primeiro ano que um orçamento planeja.
pub const YEAR_MIN: i32 = 1900;
/// O último ano que um orçamento planeja: o que `num_year`, `numeric(4)`, guarda.
pub const YEAR_MAX: i32 = 9999;
/// Os meses de um ano.
pub const MONTHS: u8 = 12;

/// O maior valor de um item: o que `dec_amount`, `numeric(12, 2)`, guarda.
pub fn amount_max() -> MonetaryAmount {
    MonetaryAmount::cents(999_999_999_999)
}

/// O valor planejado para uma conta (pelo id) num mês (1 a 12) do ano de um [`Budget`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BudgetItem {
    /// O id da conta.
    pub account: String,
    /// O mês, de 1 a 12.
    pub month: u8,
    /// O valor planejado.
    pub amount: MonetaryAmount,
}

impl BudgetItem {
    /// O valor de `account` em `month`.
    pub fn new(account: impl Into<String>, month: u8, amount: MonetaryAmount) -> Self {
        Self {
            account: account.into(),
            month,
            amount,
        }
    }
}

/// O que se planeja para `year`, mês a mês.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Budget {
    /// O ano.
    pub year: i32,
    /// Os itens.
    pub items: Vec<BudgetItem>,
}

impl Budget {
    /// O orçamento de `year` sem nada planejado.
    pub fn empty(year: i32) -> Self {
        Self {
            year,
            items: Vec::new(),
        }
    }
}

/// Se um orçamento planeja `account`: de receita ou despesa, cuja raiz é linha do relatório de evolução
/// (`AccountType::evolution`). Que ela não tenha subcontas, diz o repositório de contas.
pub fn plans(account: &Account) -> bool {
    account.root().kind.evolution
}

/// Os orçamentos: o de cada ano.
pub trait BudgetRepository: Send + Sync {
    /// O orçamento de `year`, se gravado.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn annual(&self, year: i32) -> AccountingResult<Option<Budget>>;

    /// Grava `budget` no lugar do do seu ano: os itens no lugar dos gravados antes.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn store(&self, budget: &Budget) -> AccountingResult<()>;

    /// Leva o que todo orçamento planeja para `accounts` a `into`, somado ao que planeja para `into` no mesmo mês, antes
    /// que as contas saiam.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn rebase(&self, accounts: &[Account], into: &Account) -> AccountingResult<()>;
}

/// O que entrou numa conta menos o que saiu dela num mês, dos lançamentos realizados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthlyNet {
    /// O id da conta.
    pub account: String,
    /// O mês, de 1 a 12.
    pub month: u8,
    /// A soma das pernas, com o sinal gravado.
    pub net: MonetaryAmount,
}

/// O realizado, lido dos lançamentos: somas feitas pelo banco, nunca os lançamentos.
pub trait RealizedRepository: Send + Sync {
    /// Para cada conta de natureza que não é financeira e cada mês de `year` em que ela tem pernas realizadas: o que
    /// entrou nela menos o que saiu. Um mês sem pernas da conta fica de fora.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn monthly(&self, year: i32) -> AccountingResult<Vec<MonthlyNet>>;
}
