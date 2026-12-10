//! A confirmação de um lote (`ImportConfirmUseCase`): as linhas revistas gravadas no livro todas ou nenhuma, numa
//! transação de banco que o `dracma-server` abre e que os contextos compartilham: cada uma um lançamento entre a conta e a
//! sua categoria (a despesa, se for, no item de um projeto), ou o estorno do que ela devolve de uma compra. A regra que a
//! linha tomou conta mais um uso. Aqui só a porta: gravar é dos lançamentos.

use crate::domain::ImportReview;
use br_commons::business::BusinessError;
use dracma_accounting::domain::Account;

/// Nenhuma linha a gravar.
pub const NONE_KEY: &str = "import.lines.none";
/// Uma linha que não é do lote.
pub const LINE_GONE_KEY: &str = "import.line.gone";
/// Uma linha já no livro ou de um mês fechado.
pub const NOT_NEW_KEY: &str = "import.line.not_new";
/// Uma linha sem categoria.
pub const CATEGORY_KEY: &str = "import.category.required";
/// O estorno de uma compra que não está mais disponível.
pub const TARGET_GONE_KEY: &str = "import.reversal.gone";

/// Uma linha marcada, como a confirmação a grava: a categoria, a descrição (vazia: o nome do banco), o projeto e o seu
/// item (os ids) e, um estorno, a chave do que ele estorna ([`crate::domain::ImportTarget::key`]), sem categoria.
#[derive(Debug, Clone)]
pub struct ImportEntry {
    /// A posição da linha no lote.
    pub line: usize,
    /// A categoria.
    pub category: Option<Account>,
    /// A descrição.
    pub description: String,
    /// Os ids do projeto e do item em que a perna da categoria vai.
    pub item: Option<(String, String)>,
    /// O que estorna.
    pub reverses: Option<String>,
}

/// Por que nada de uma importação foi gravado: o erro da linha `line`, ou, `None`, do todo.
#[derive(Debug, Clone)]
pub struct ImportRefused {
    /// A linha.
    pub line: Option<usize>,
    /// O erro.
    pub error: BusinessError,
}

/// Uma importação gravada: quantas linhas, e o lote revisto de novo, onde elas agora são as já importadas.
#[derive(Debug, Clone)]
pub struct ImportConfirmed {
    /// Quantas linhas.
    pub written: usize,
    /// O lote revisto de novo.
    pub review: ImportReview,
}

/// A porta da confirmação, que o `dracma-server` implementa sobre os lançamentos.
pub trait ImportConfirmation: Send + Sync {
    /// Grava as linhas `entries` do lote `batch`, todas ou nenhuma.
    ///
    /// # Errors
    /// A recusa da primeira linha que não pôde ser gravada, ou do todo.
    fn confirm(
        &self,
        batch: &str,
        entries: &[ImportEntry],
    ) -> Result<ImportConfirmed, ImportRefused>;
}
