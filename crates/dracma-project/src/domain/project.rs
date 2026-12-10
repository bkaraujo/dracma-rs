//! Um projeto (`Project`): só um nome. O que ele planeja são os seus itens, removidos com ele; um lançamento pertence a
//! um projeto no máximo, por um item dele, e o lançamento não sabe disso.

use super::ProjectResult;
use std::collections::HashMap;

/// Um projeto.
#[derive(Debug, Clone)]
pub struct Project {
    /// O id.
    pub id: String,
    /// O nome, único no livro sem diferença de caixa.
    pub name: String,
}

impl Project {
    /// Os caracteres que o nome pode ter: o tamanho de `txt_name`.
    pub const NAME_MAX: usize = 60;
    /// A recusa de um projeto que não existe mais, com o seu id.
    pub const NOT_FOUND_KEY: &'static str = "project.not_found";

    /// O projeto `id` de nome `name`.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
        }
    }
}

impl PartialEq for Project {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Project {}

/// Os projetos e quantos lançamentos pertencem a cada um, guardados à parte dos lançamentos.
pub trait ProjectRepository: Send + Sync {
    /// Todos, pelo nome.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn list(&self) -> ProjectResult<Vec<Project>>;

    /// O projeto `id`, se existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find(&self, id: &str) -> ProjectResult<Option<Project>>;

    /// Grava o projeto novo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn insert(&self, project: &Project) -> ProjectResult<Project>;

    /// Renomeia o projeto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn update(&self, project: &Project) -> ProjectResult<Project>;

    /// Remove o projeto com os seus itens; os lançamentos ligados a eles ficam, fora do projeto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn delete(&self, project: &Project) -> ProjectResult<()>;

    /// Quantos lançamentos têm uma perna num item de `project`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn transactions(&self, project: &Project) -> ProjectResult<i64>;

    /// O projeto da primeira perna (pela posição) num item de um, de cada um dos lançamentos `transactions`, pelo id
    /// do lançamento; numa leitura só.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn of(&self, transactions: &[&str]) -> ProjectResult<HashMap<String, Project>>;
}
