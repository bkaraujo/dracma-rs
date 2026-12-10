//! Um item de um projeto (`ProjectItem`): algo em que ele planeja gastar, descrito pelo nome, numa conta de despesas. O
//! que se espera que custe é o seu plano; o que usou é o que os lançamentos ligados a ele moveram, que o item não sabe.

use super::{Project, ProjectResult};
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::Account;
use std::collections::HashMap;

/// Um item de um projeto.
#[derive(Debug, Clone)]
pub struct ProjectItem {
    /// O id.
    pub id: String,
    /// O projeto, que nunca muda.
    pub project: Project,
    /// A conta de despesas: um grupo ou uma conta abaixo de um.
    pub account: Account,
    /// O que o item é, em poucas palavras.
    pub description: String,
    /// O que se espera que custe, acima de zero.
    pub expected: MonetaryAmount,
}

impl ProjectItem {
    /// Os caracteres que a descrição pode ter: os da descrição de um lançamento.
    pub const DESCRIPTION_MAX: usize = 80;
    /// Os caracteres que a descrição deve ter ao menos.
    pub const DESCRIPTION_MIN: usize = 2;

    /// O grupo de despesas do item: a sua conta, quando é um, ou aquele de que ela pende.
    pub fn group(&self) -> &Account {
        self.account.group().unwrap_or(&self.account)
    }
}

impl PartialEq for ProjectItem {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for ProjectItem {}

/// Os itens dos projetos e as pernas de lançamentos em cada um: o projeto guarda em que item está a perna.
pub trait ProjectItemRepository: Send + Sync {
    /// Os itens de `project`, na ordem em que foram criados.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn list(&self, project: &Project) -> ProjectResult<Vec<ProjectItem>>;

    /// O que os itens de cada projeto com itens esperam custar, somado, pelo id do projeto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn expected(&self) -> ProjectResult<HashMap<String, MonetaryAmount>>;

    /// O item `id`, se existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find(&self, id: &str) -> ProjectResult<Option<ProjectItem>>;

    /// Grava o item novo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn insert(&self, item: &ProjectItem) -> ProjectResult<ProjectItem>;

    /// Regrava a conta, a descrição e o valor esperado; o projeto de um item nunca muda.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn update(&self, item: &ProjectItem) -> ProjectResult<ProjectItem>;

    /// Remove o item; as pernas que estavam nele saem do projeto e ficam no extrato.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn delete(&self, item: &ProjectItem) -> ProjectResult<()>;

    /// Tira as pernas do lançamento `transaction` que estão em `item` dele e do projeto; nada muda se nenhuma está.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn unlink(&self, item: &ProjectItem, transaction: &str) -> ProjectResult<()>;

    /// Os itens de `ids` que ainda existem, pelo id.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find_all(&self, ids: &[&str]) -> ProjectResult<HashMap<String, ProjectItem>>;

    /// O item em que cada perna do lançamento `transaction` num está, pelo id da perna.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn on(&self, transaction: &str) -> ProjectResult<HashMap<String, ProjectItem>>;

    /// As pernas do lançamento `transaction` nos itens de `legs`, pelo id da perna; as outras, em nenhum.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn link(&self, transaction: &str, legs: &HashMap<String, ProjectItem>) -> ProjectResult<()>;
}
