//! Um grupo de projetos (`ProjectGroup`), criado pelo usuário: só um nome. Um projeto está em um grupo no máximo; nem o
//! projeto nem o grupo sabem disso.

use super::{Project, ProjectResult};
use std::collections::HashMap;

/// Um grupo de projetos.
#[derive(Debug, Clone)]
pub struct ProjectGroup {
    /// O id.
    pub id: String,
    /// O nome, único no livro sem diferença de caixa.
    pub name: String,
}

impl ProjectGroup {
    /// Os caracteres que o nome pode ter: o tamanho de `txt_name`.
    pub const NAME_MAX: usize = 60;

    /// O grupo `id` de nome `name`.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
        }
    }
}

impl PartialEq for ProjectGroup {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for ProjectGroup {}

/// Os grupos e os projetos de cada um, guardados à parte dos projetos.
pub trait ProjectGroupRepository: Send + Sync {
    /// Todos, pelo nome.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn list(&self) -> ProjectResult<Vec<ProjectGroup>>;

    /// O grupo `id`, se existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find(&self, id: &str) -> ProjectResult<Option<ProjectGroup>>;

    /// Grava o grupo novo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn insert(&self, group: &ProjectGroup) -> ProjectResult<ProjectGroup>;

    /// Renomeia o grupo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn update(&self, group: &ProjectGroup) -> ProjectResult<ProjectGroup>;

    /// Remove o grupo; os seus projetos ficam, sem grupo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn delete(&self, group: &ProjectGroup) -> ProjectResult<()>;

    /// Põe `project` em `group`, no lugar do grupo em que estava; `None`, em nenhum.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn assign(&self, project: &Project, group: Option<&ProjectGroup>) -> ProjectResult<()>;

    /// O grupo de cada projeto que está em um, pelo id do projeto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn memberships(&self) -> ProjectResult<HashMap<String, ProjectGroup>>;
}
