//! Um documento lido (`ParsedDocument`): quem o emitiu, o que é, o final da conta, os dias que cobre, o total que declara e
//! os seus movimentos; e a porta que lê o arquivo de um banco ([`DocumentReader`]).

use super::IngestResult;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;

/// A recusa de um PDF cuja senha não o abre.
pub const PASSWORD_KEY: &str = "import.password";
/// A recusa de um documento de layout nenhum conhecido.
pub const LAYOUT_KEY: &str = "import.layout";
/// A recusa do que não é documento.
pub const UNREADABLE_KEY: &str = "import.unreadable";

/// Quem emitiu um documento que a importação lê.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issuer {
    /// BTG Pactual.
    Btg,
    /// Sicoob.
    Sicoob,
    /// Santander.
    Santander,
    /// Flash (cartão de benefícios).
    Flash,
    /// Uma planilha (XLS, XLSX) de banco nenhum em particular.
    Sheet,
}

impl Issuer {
    /// O nome do Java (`BTG`, `SICOOB`...): a chave do rótulo e o que se procura no nome da conta.
    pub fn name(self) -> &'static str {
        match self {
            Self::Btg => "BTG",
            Self::Sicoob => "SICOOB",
            Self::Santander => "SANTANDER",
            Self::Flash => "FLASH",
            Self::Sheet => "PLANILHA",
        }
    }
}

/// O que um documento é: o extrato de uma conta ou a fatura de um cartão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    /// Extrato.
    Statement,
    /// Fatura.
    Invoice,
}

impl DocumentKind {
    /// O nome do Java (`STATEMENT`, `INVOICE`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Statement => "STATEMENT",
            Self::Invoice => "INVOICE",
        }
    }
}

/// Um movimento lido: o dia, o nome como o banco o escreveu e o valor, negativo quando sai da conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedLine {
    /// O dia.
    pub date: Date,
    /// O nome do banco.
    pub name: String,
    /// O valor.
    pub amount: MonetaryAmount,
}

impl ParsedLine {
    /// O movimento.
    pub fn new(date: Date, name: impl Into<String>, amount: MonetaryAmount) -> Self {
        Self {
            date,
            name: name.into(),
            amount,
        }
    }
}

/// Um documento lido. `account`: os quatro últimos dígitos da conta, quando tem número; `declared`: o total que declara
/// (num extrato, o saldo final menos o inicial), quando os movimentos devem somá-lo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDocument {
    /// Quem emitiu.
    pub issuer: Issuer,
    /// O que é.
    pub kind: DocumentKind,
    /// O final da conta.
    pub account: Option<String>,
    /// O primeiro dia.
    pub from: Date,
    /// O último dia.
    pub to: Date,
    /// O total declarado.
    pub declared: Option<MonetaryAmount>,
    /// Os movimentos, na ordem do documento.
    pub lines: Vec<ParsedLine>,
}

impl ParsedDocument {
    /// A soma dos movimentos.
    pub fn sum(&self) -> MonetaryAmount {
        self.lines
            .iter()
            .fold(MonetaryAmount::ZERO, |sum, line| sum + line.amount)
    }

    /// Se os movimentos somam o total declarado, quando há um: nenhum se perdeu nem foi lido duas vezes.
    pub fn matches(&self) -> bool {
        self.declared.is_none_or(|declared| declared == self.sum())
    }
}

/// Lê o documento de um banco: um PDF (com a senha, se pedir) ou um arquivo de valores (CSV) ou uma planilha (XLS, XLSX).
pub trait DocumentReader: Send + Sync {
    /// Os movimentos de `content`; recusado quando a senha não o abre ([`PASSWORD_KEY`]), quando o layout não é um conhecido
    /// ([`LAYOUT_KEY`]) ou quando não é documento ([`UNREADABLE_KEY`]). A senha é apagada.
    ///
    /// # Errors
    /// As recusas acima, como `Validation`.
    fn read(&self, content: &[u8], password: Option<&mut [char]>) -> IngestResult<ParsedDocument>;
}
