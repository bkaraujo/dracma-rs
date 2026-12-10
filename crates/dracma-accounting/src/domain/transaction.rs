//! Os lançamentos (`Transaction`, `TransactionSplit`): partidas dobradas, cada perna o valor positivo que entra
//! ([`TransactionNature::Incoming`]) ou sai ([`TransactionNature::Outgoing`]) da sua conta. Comprado em parcelas, cada
//! perna tem o número da sua parcela e cada parcela conta no seu dia ([`Transaction::effective`]); o extrato mostra sempre
//! a data da compra. Um estorno espelha as pernas de uma parcela no dia em que o banco o creditou; o reembolso de um
//! item devolve parte dele, em nenhuma parcela.

use super::installments;
use super::{Account, AccountingResult};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use std::collections::HashSet;

/// Os caracteres de `description` e `name`: o tamanho de `txt_description` e `txt_name`.
pub const DESCRIPTION_MAX: usize = 80;
/// Os caracteres de `annotation`: o tamanho de `txt_note`.
pub const ANNOTATION_MAX: usize = 500;
/// Os caracteres que o nome de um item (o memo de uma perna) tem ao menos, quando há um.
pub const ITEM_MIN: usize = 2;

/// O maior valor de uma perna: o que `dec_amount`, `numeric(12, 2)`, guarda.
pub fn amount_max() -> MonetaryAmount {
    MonetaryAmount::cents(999_999_999_999)
}

/// O sentido de uma perna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TransactionNature {
    /// O dinheiro entra na conta.
    Incoming,
    /// O dinheiro sai da conta.
    Outgoing,
}

impl TransactionNature {
    /// O outro sentido.
    pub fn opposite(self) -> Self {
        match self {
            Self::Incoming => Self::Outgoing,
            Self::Outgoing => Self::Incoming,
        }
    }

    /// O nome do Java (`INCOMING`, `OUTGOING`).
    pub fn code(self) -> &'static str {
        match self {
            Self::Incoming => "INCOMING",
            Self::Outgoing => "OUTGOING",
        }
    }
}

/// Quanto de um lançamento está estornado: nada, parte das parcelas (ou um reembolso de item), ou todas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reversal {
    /// Nada.
    None,
    /// Parte.
    Partial,
    /// Todas as parcelas.
    Whole,
}

/// Uma perna: o valor que move na sua conta. Igual a outra pelo `id`.
///
/// `installment`: a parcela (1 a [`Transaction::installments`]) de uma compra parcelada; `None`, paga de uma vez.
/// `due`: o dia em que o banco cobrou a parcela quando não é o da regra ([`installments::due`]), ou o dia de um estorno;
/// `None`, o da regra. `realized`: a marca só desta perna; `None`, segue a do lançamento. `memo`: o item que a perna é.
#[derive(Debug, Clone)]
pub struct TransactionSplit {
    /// O id (UUID).
    pub id: String,
    /// A conta.
    pub account: Account,
    /// O sentido.
    pub nature: TransactionNature,
    /// O valor, positivo.
    pub amount: MonetaryAmount,
    /// O número da parcela.
    pub installment: Option<i32>,
    /// O dia da parcela, quando não é o da regra, ou o de um estorno.
    pub due: Option<Date>,
    /// A marca própria de realizado.
    pub realized: Option<bool>,
    /// Se estorna a compra: espelha uma perna da mesma parcela, conta e valor, ao contrário, no seu dia.
    pub reversal: bool,
    /// Se é o reembolso de parte de um item: qualquer valor, no seu dia, em nenhuma parcela.
    pub refund: bool,
    /// O item; `None`, nenhum.
    pub memo: Option<String>,
}

impl PartialEq for TransactionSplit {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for TransactionSplit {}

impl TransactionSplit {
    /// Uma perna paga de uma vez, de id novo.
    pub fn new(account: Account, nature: TransactionNature, amount: MonetaryAmount) -> Self {
        Self::with(
            br_commons::strings::uuid(),
            account,
            nature,
            amount,
            None,
            None,
        )
    }

    /// Uma perna da compra, sem marca própria.
    pub fn with(
        id: impl Into<String>,
        account: Account,
        nature: TransactionNature,
        amount: MonetaryAmount,
        installment: Option<i32>,
        due: Option<Date>,
    ) -> Self {
        Self::full(
            id,
            account,
            nature,
            amount,
            installment,
            due,
            None,
            false,
            None,
            false,
        )
    }

    /// Uma perna com tudo: o dia só fica numa parcela ou num estorno; um memo em branco é nenhum.
    #[expect(clippy::too_many_arguments, reason = "o construtor completo da perna")]
    pub fn full(
        id: impl Into<String>,
        account: Account,
        nature: TransactionNature,
        amount: MonetaryAmount,
        installment: Option<i32>,
        due: Option<Date>,
        realized: Option<bool>,
        reversal: bool,
        memo: Option<String>,
        refund: bool,
    ) -> Self {
        Self {
            id: id.into(),
            account,
            nature,
            amount,
            installment,
            due: if installment.is_none() && !reversal {
                None
            } else {
                due
            },
            realized,
            reversal,
            refund,
            memo: memo
                .map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty()),
        }
    }

    fn rebuilt(&self) -> Self {
        Self::full(
            self.id.clone(),
            self.account.clone(),
            self.nature,
            self.amount,
            self.installment,
            self.due,
            self.realized,
            self.reversal,
            self.memo.clone(),
            self.refund,
        )
    }

    /// Esta perna, igual em tudo, movendo `amount`.
    pub fn with_amount(&self, amount: MonetaryAmount) -> Self {
        let mut leg = self.rebuilt();
        leg.amount = amount;
        leg
    }

    /// Esta perna, igual em tudo, cobrada em `day` (`None`: no dia da regra).
    pub fn with_due(&self, day: Option<Date>) -> Self {
        let mut leg = self.clone();
        leg.due = day;
        leg.rebuilt()
    }

    /// Esta perna, igual em tudo, com `text` de memo (em branco: nenhum).
    pub fn with_memo(&self, text: Option<String>) -> Self {
        let mut leg = self.clone();
        leg.memo = text;
        leg.rebuilt()
    }

    /// Esta perna com outra marca própria de realizado.
    pub fn with_realized(&self, realized: Option<bool>) -> Self {
        let mut leg = self.clone();
        leg.realized = realized;
        leg
    }

    /// Uma perna nova que devolve `part` desta, ao contrário, em `day`: o reembolso do item que ela é.
    pub fn refund_of(&self, part: MonetaryAmount, day: Date) -> Self {
        Self::full(
            br_commons::strings::uuid(),
            self.account.clone(),
            self.nature.opposite(),
            part,
            None,
            Some(day),
            self.realized,
            true,
            self.memo.clone(),
            true,
        )
    }

    /// Uma perna nova que estorna esta em `day`: mesma conta, valor, parcela, marca e memo, ao contrário.
    pub fn reversed_on(&self, day: Date) -> Self {
        Self::full(
            br_commons::strings::uuid(),
            self.account.clone(),
            self.nature.opposite(),
            self.amount,
            self.installment,
            Some(day),
            self.realized,
            true,
            self.memo.clone(),
            false,
        )
    }

    /// O número da parcela; 0, paga de uma vez.
    pub fn number(&self) -> i32 {
        self.installment.unwrap_or(0)
    }

    /// O valor com o sentido no sinal: positivo entra, negativo sai.
    pub fn signed(&self) -> MonetaryAmount {
        match self.nature {
            TransactionNature::Incoming => self.amount,
            TransactionNature::Outgoing => self.amount.negate(),
        }
    }
}

/// Um lançamento. `name` é o texto original (vazio, nenhum) e nunca muda; `description` o sobrepõe quando há. Um não
/// `realized` é planejado. Igual a outro pelo `id`.
#[derive(Debug, Clone)]
pub struct Transaction {
    /// O id (UUID).
    pub id: String,
    /// O texto original; vazio, nenhum.
    pub name: String,
    /// A descrição.
    pub description: Option<String>,
    /// A observação.
    pub annotation: Option<String>,
    /// A data da compra.
    pub posted_on: Date,
    /// Em quantas parcelas foi comprado; 1, de uma vez.
    pub installments: i32,
    /// Se o dinheiro já se moveu.
    pub realized: bool,
    /// As pernas.
    pub splits: Vec<TransactionSplit>,
    /// O estorno como gravado, que conhece todas as pernas mesmo quando `splits` tem só as de um período.
    pub stored_reversal: Option<Reversal>,
}

impl PartialEq for Transaction {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Transaction {}

impl Transaction {
    /// Um lançamento realizado, pago de uma vez, sem pernas.
    pub fn new(
        id: impl Into<String>,
        description: Option<String>,
        annotation: Option<String>,
        posted_on: Date,
    ) -> Self {
        Self {
            id: id.into(),
            name: String::new(),
            description,
            annotation,
            posted_on,
            installments: 1,
            realized: true,
            splits: Vec::new(),
            stored_reversal: None,
        }
    }

    /// A data da compra.
    pub fn date(&self) -> Date {
        self.posted_on
    }

    /// Se foi comprado em mais de uma parcela.
    pub fn installed(&self) -> bool {
        self.installments > 1
    }

    /// O dia em que `split` conta: o da compra, paga de uma vez; o da parcela, o cobrado ou o da regra.
    pub fn effective(&self, split: &TransactionSplit) -> Date {
        if let Some(due) = split.due {
            return due;
        }
        split
            .installment
            .map_or(self.date(), |number| installments::due(self.date(), number))
    }

    /// As pernas da compra, sem as que a estornam.
    pub fn purchased(&self) -> Vec<&TransactionSplit> {
        self.splits.iter().filter(|split| !split.reversal).collect()
    }

    /// As pernas que estornam a compra.
    pub fn reversals(&self) -> Vec<&TransactionSplit> {
        self.splits.iter().filter(|split| split.reversal).collect()
    }

    /// As pernas que devolvem parte de um item.
    pub fn refunds(&self) -> Vec<&TransactionSplit> {
        self.splits.iter().filter(|split| split.refund).collect()
    }

    /// As pernas que estornam parcelas inteiras: os estornos menos os reembolsos.
    pub fn reversed_installments(&self) -> Vec<&TransactionSplit> {
        self.splits
            .iter()
            .filter(|split| split.reversal && !split.refund)
            .collect()
    }

    /// Quanto está estornado: todas as parcelas, parte delas, ou um reembolso (parcial).
    pub fn reversal(&self) -> Reversal {
        if let Some(stored) = self.stored_reversal {
            return stored;
        }
        let reversed: HashSet<i32> = self
            .reversed_installments()
            .iter()
            .map(|split| split.number())
            .collect();
        if reversed.is_empty() {
            return if self.refunds().is_empty() {
                Reversal::None
            } else {
                Reversal::Partial
            };
        }
        if self
            .purchased()
            .iter()
            .all(|split| reversed.contains(&split.number()))
        {
            Reversal::Whole
        } else {
            Reversal::Partial
        }
    }

    /// O que foi comprado: o que entra nas pernas da compra; os estornos não o baixam.
    pub fn amount(&self) -> MonetaryAmount {
        self.purchased()
            .iter()
            .filter(|split| split.nature == TransactionNature::Incoming)
            .fold(MonetaryAmount::ZERO, |sum, split| sum + split.amount)
    }

    /// O texto que o nomeia: a descrição, ou o nome quando não há.
    pub fn label(&self) -> String {
        self.description
            .clone()
            .unwrap_or_else(|| self.name.clone())
    }
}

/// Os lançamentos no banco (`TransactionRepository` do Java). Toda escrita roda na transação de quem chama.
pub trait TransactionRepository: Send + Sync {
    /// Grava o lançamento inteiro: cabeçalho e pernas.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn insert(&self, transaction: &Transaction) -> AccountingResult<()>;

    /// Regrava o lançamento inteiro, guardando quando foi gravado a primeira vez; um nunca gravado é gravado agora.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn update(&self, transaction: &Transaction) -> AccountingResult<()>;

    /// Remove o lançamento com as suas pernas.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn delete(&self, transaction: &Transaction) -> AccountingResult<()>;

    /// O lançamento inteiro.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find(&self, id: &str) -> AccountingResult<Option<Transaction>>;

    /// Os lançamentos com uma perna em uma de `accounts`, com as pernas que contam de `first` a `last` (ambos
    /// inclusos): pela data da compra, a mais recente primeiro, depois o gravado por último primeiro. Uma compra
    /// parcelada vem só com as pernas das parcelas do período.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn touching(
        &self,
        accounts: &[Account],
        first: Date,
        last: Date,
    ) -> AccountingResult<Vec<Transaction>>;

    /// Somados pelo banco, para cada uma de `accounts` com pernas que contam antes de `day`: o que entrou menos o que
    /// saiu, dos realizados e dos planejados à parte, numa leitura.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn opening(&self, accounts: &[Account], day: Date) -> AccountingResult<super::Opening>;

    /// Toda compra parcelada (mais de uma), inteira, pela data da compra e ordem de gravação, a mais recente primeiro.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn installed(&self) -> AccountingResult<Vec<Transaction>>;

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
