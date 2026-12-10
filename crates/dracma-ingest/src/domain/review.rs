//! A revisão de um documento lido (`ImportReview`): cada linha com o que ela é para o livro, a categoria proposta e quem a
//! propôs, as descrições e os nomes usados antes com ela e, um crédito, o que ele pode estornar. Guardada como lote até ser
//! confirmada ([`ImportBatchRepository`]).

use super::{ParsedDocument, ParsedLine, PastLeg, PastTransaction};
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::Account;

/// O que uma linha é para o livro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineStatus {
    /// A importar.
    New,
    /// O livro já a tem (o mesmo dia, valor e nome na conta, contados: a k-ésima linha igual só se há k delas).
    Duplicate,
    /// De um mês já fechado.
    Closed,
}

impl LineStatus {
    /// O nome do Java (`NEW`, `DUPLICATE`, `CLOSED`).
    pub fn name(self) -> &'static str {
        match self {
            Self::New => "NEW",
            Self::Duplicate => "DUPLICATE",
            Self::Closed => "CLOSED",
        }
    }
}

/// Quem propôs a categoria de uma linha, nesta ordem: uma regra do nome, o histórico do nome, ou ninguém.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalSource {
    /// Uma regra de categoria.
    Rule,
    /// O histórico do nome.
    History,
    /// Ninguém.
    None,
}

impl ProposalSource {
    /// O nome do Java (`RULE`, `HISTORY`, `NONE`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Rule => "RULE",
            Self::History => "HISTORY",
            Self::None => "NONE",
        }
    }
}

/// Uma descrição dada antes ao nome de uma linha, com quantas vezes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescriptionUse {
    /// A descrição.
    pub description: String,
    /// Quantas vezes.
    pub uses: i64,
}

/// Um nome usado antes com o de uma linha, com uma categoria: quantas vezes, e o mês da última.
#[derive(Debug, Clone)]
pub struct NameUse {
    /// O nome.
    pub name: String,
    /// A categoria.
    pub category: Account,
    /// Quantas vezes.
    pub uses: i64,
    /// O mês da última.
    pub last: YearMonth,
}

/// O que um crédito pode estornar de uma compra paga pela conta: a parcela `installment` inteira (0, de uma vez), sem
/// `item`; senão parte de `item`, uma perna de um item da compra (com o seu memo), como devolução. `day`: quando a parcela
/// foi cobrada; `amount`: o que ela devolve no máximo; `category`: para onde foi.
#[derive(Debug, Clone)]
pub struct ImportTarget {
    /// A compra.
    pub purchase: PastTransaction,
    /// A parcela.
    pub installment: i64,
    /// A perna do item devolvido em parte.
    pub item: Option<PastLeg>,
    /// O dia da parcela.
    pub day: Date,
    /// O valor.
    pub amount: MonetaryAmount,
    /// A categoria.
    pub category: Account,
}

impl ImportTarget {
    /// O que o distingue de outro: a compra, a parcela e o item.
    pub fn key(&self) -> String {
        match &self.item {
            None => format!("{}:{}", self.purchase.id, self.installment),
            Some(item) => format!("{}:{}:{}", self.purchase.id, self.installment, item.id),
        }
    }

    /// Se estorna a parcela inteira, não parte de um item.
    pub fn whole(&self) -> bool {
        self.item.is_none()
    }
}

/// Uma linha do documento como a revisão a mostra.
#[derive(Debug, Clone)]
pub struct ReviewLine {
    /// A posição no documento.
    pub index: usize,
    /// O movimento.
    pub line: ParsedLine,
    /// O que é para o livro.
    pub status: LineStatus,
    /// A categoria proposta.
    pub category: Option<Account>,
    /// Quem a propôs.
    pub source: ProposalSource,
    /// As descrições dadas antes ao nome, a mais usada primeiro (a proposta).
    pub descriptions: Vec<DescriptionUse>,
    /// Os nomes usados antes com ele.
    pub history: Vec<NameUse>,
    /// Um crédito novo: o que pode estornar, o mais provável primeiro.
    pub targets: Vec<ImportTarget>,
}

/// O documento lido, guardado como o lote `batch` até ser confirmado, e cada linha revista para `account`.
#[derive(Debug, Clone)]
pub struct ImportReview {
    /// O lote.
    pub batch: String,
    /// O documento.
    pub document: ParsedDocument,
    /// A conta para onde vai.
    pub account: Account,
    /// As linhas revistas.
    pub lines: Vec<ReviewLine>,
}

/// Quantos minutos um lote fica depois da última escrita.
pub const BATCH_KEPT_MINUTES: u64 = 30;

/// Os lotes lidos e ainda não confirmados, guardados por um tempo ([`BATCH_KEPT_MINUTES`]) e depois esquecidos; o arquivo
/// em si nunca é guardado.
pub trait ImportBatchRepository: Send + Sync {
    /// Guarda `review` como o seu lote, no lugar do anterior.
    fn keep(&self, review: &ImportReview);

    /// O lote `batch`; nenhum quando nunca foi lido ou foi esquecido.
    fn find(&self, batch: &str) -> Option<ImportReview>;
}
