//! O que a importação lê dos lançamentos do livro (só leitura): o histórico dos nomes, as linhas já importadas e as compras
//! que um crédito pode estornar. Um modelo próprio e enxuto do lançamento ([`PastTransaction`]), lido direto das tabelas,
//! para a revisão não depender do contexto de lançamentos; gravar é da confirmação.

use super::IngestResult;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::Account;

/// Uma perna de um lançamento: o que ela move na sua conta.
#[derive(Debug, Clone)]
pub struct PastLeg {
    /// O id.
    pub id: String,
    /// A conta.
    pub account: Account,
    /// Se entra na conta (o valor gravado não é negativo).
    pub incoming: bool,
    /// O valor, sem sinal.
    pub amount: MonetaryAmount,
    /// O número da parcela; `None`, pago de uma vez.
    pub installment: Option<i64>,
    /// O dia em que conta: o da parcela ou do estorno, senão a data da compra.
    pub effective: Date,
    /// Se estorna a compra (uma parcela inteira ou parte de um item).
    pub reversal: bool,
    /// Se devolve parte de um item da compra (`flg_reversal` 2).
    pub refund: bool,
    /// O item da compra que a perna é; `None`, nenhum.
    pub memo: Option<String>,
}

impl PastLeg {
    /// O número da parcela, 0 quando pago de uma vez.
    pub fn number(&self) -> i64 {
        self.installment.unwrap_or(0)
    }

    /// O que a perna move na conta: positivo, entrando.
    pub fn net(&self) -> MonetaryAmount {
        if self.incoming {
            self.amount
        } else {
            self.amount.negate()
        }
    }
}

/// Um lançamento como a importação o conhece.
#[derive(Debug, Clone)]
pub struct PastTransaction {
    /// O id.
    pub id: String,
    /// A data da compra.
    pub date: Date,
    /// O texto original (do banco); vazio quando não há.
    pub name: String,
    /// A descrição, que sobrepõe o nome; `None`, nenhuma.
    pub description: Option<String>,
    /// Em quantas parcelas foi comprado; 1, de uma vez.
    pub installments: i64,
    /// As pernas, na ordem gravada.
    pub legs: Vec<PastLeg>,
}

impl PastTransaction {
    /// Se foi comprado em mais de uma parcela.
    pub fn installed(&self) -> bool {
        self.installments > 1
    }

    /// As pernas da compra, sem os estornos.
    pub fn purchased(&self) -> impl Iterator<Item = &PastLeg> {
        self.legs.iter().filter(|leg| !leg.reversal)
    }

    /// As pernas que estornam parcelas inteiras: os estornos menos as devoluções de itens.
    pub fn reversed_installments(&self) -> impl Iterator<Item = &PastLeg> {
        self.legs.iter().filter(|leg| leg.reversal && !leg.refund)
    }

    /// O nome mostrado: o do banco, senão a descrição.
    pub fn shown(&self) -> String {
        if self.name.trim().is_empty() {
            self.description.clone().unwrap_or_default()
        } else {
            self.name.clone()
        }
    }
}

/// A leitura dos lançamentos do livro para a importação.
pub trait ImportLedgerRepository: Send + Sync {
    /// Todos os lançamentos, pela data da compra, os mais recentes primeiro, com todas as pernas.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn all(&self) -> IngestResult<Vec<PastTransaction>>;

    /// Os lançamentos com uma perna em `account` (só ela, não as de baixo), só com as pernas que contam de `first` a
    /// `last`, inclusive, na mesma ordem.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn touching(
        &self,
        account: &Account,
        first: Date,
        last: Date,
    ) -> IngestResult<Vec<PastTransaction>>;
}
