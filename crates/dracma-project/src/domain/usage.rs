//! O que os lançamentos de um projeto usaram (`ProjectUsageRepository`, e a leitura de `ReportRepository.project` do
//! Java): somas feitas pelo banco sobre as pernas ligadas aos itens. Só lê; quem grava as pernas são os lançamentos.

use super::ProjectResult;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;

/// O uso de um item: quantos lançamentos estão nele, e o que os realizados moveram em contas de despesa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemUse {
    /// O id do item.
    pub item: String,
    /// Quantos lançamentos.
    pub entries: i64,
    /// O que os realizados moveram em contas de despesa.
    pub used: MonetaryAmount,
}

/// Um lançamento num item, como a janela do item o lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectItemEntry {
    /// O id do lançamento.
    pub transaction: String,
    /// O dia da compra.
    pub date: Date,
    /// O que diz: a descrição, ou o nome original sem ela.
    pub description: String,
    /// O que moveu em contas de despesa.
    pub amount: MonetaryAmount,
}

/// O que as pernas realizadas de um projeto moveram numa conta, somado (a coluna já guarda a saída negativa).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountNet {
    /// O id da conta.
    pub account: String,
    /// A soma.
    pub net: MonetaryAmount,
}

/// As leituras do uso dos projetos.
pub trait ProjectUsageRepository: Send + Sync {
    /// Para cada item de `project` com lançamento: quantos, e o que os realizados moveram.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn items(&self, project: &str) -> ProjectResult<Vec<ItemUse>>;

    /// Os lançamentos em `item`, pelo dia da compra, então pelo que dizem.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn entries(&self, item: &str) -> ProjectResult<Vec<ProjectItemEntry>>;

    /// O que as pernas realizadas nos itens de `project` moveram, por conta, de todos os meses.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn spending(&self, project: &str) -> ProjectResult<Vec<AccountNet>>;
}
