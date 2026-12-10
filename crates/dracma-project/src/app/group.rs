//! Um grupo tem um nome, que cabe na coluna e nenhum outro grupo tem, sem diferença de caixa. Removê-lo deixa os seus
//! projetos sem grupo.

use crate::domain::{
    Project, ProjectGroup, ProjectGroupRepository, ProjectRepository, ProjectResult, uuid,
};
use br_commons::args;
use br_commons::business::BusinessError;
use dracma_accounting::app::{Transactions, in_transaction};
use std::sync::Arc;

const NAME_REQUIRED_KEY: &str = "project.group.name.required";
const NAME_LONG_KEY: &str = "project.group.name.too_long";
const NAME_REPEATED_KEY: &str = "project.group.name.repeated";
/// A recusa de um grupo que não existe mais, com o seu id.
pub const GROUP_NOT_FOUND_KEY: &str = "project.group.not_found";

/// Os grupos de projetos (`ProjectGroupUseCase`).
#[derive(Clone)]
pub struct ProjectGroupUseCase {
    groups: Arc<dyn ProjectGroupRepository>,
    projects: Arc<dyn ProjectRepository>,
    transactions: Arc<dyn Transactions>,
}

impl ProjectGroupUseCase {
    /// Sobre os repositórios e a porta de transação.
    pub fn new(
        groups: Arc<dyn ProjectGroupRepository>,
        projects: Arc<dyn ProjectRepository>,
        transactions: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            groups,
            projects,
            transactions,
        }
    }

    /// Todos, pelo nome.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn groups(&self) -> ProjectResult<Vec<ProjectGroup>> {
        self.groups.list()
    }

    /// O grupo do id escrito em `id`; nenhum quando não é um id ou o grupo não existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn find(&self, id: &str) -> ProjectResult<Option<ProjectGroup>> {
        uuid(id).map_or(Ok(None), |id| self.groups.find(&id))
    }

    /// Um grupo novo de nome `name`.
    ///
    /// # Errors
    /// `Validation` para um nome vazio ou longo; `BusinessRule` para um repetido; falha de infraestrutura.
    pub fn create(&self, name: &str) -> ProjectResult<ProjectGroup> {
        let name = name.trim();
        in_transaction(self.transactions.as_ref(), || {
            self.check(name, None)?;
            self.groups
                .insert(&ProjectGroup::new(br_commons::strings::uuid(), name))
        })
    }

    /// `original` renomeado para `name`.
    ///
    /// # Errors
    /// `NotFound` se o grupo não existe mais; as recusas de [`Self::create`]; falha de infraestrutura.
    pub fn update(&self, original: &ProjectGroup, name: &str) -> ProjectResult<ProjectGroup> {
        let name = name.trim();
        in_transaction(self.transactions.as_ref(), || {
            let group = self.stored(original)?;
            self.check(name, Some(&group))?;
            self.groups.update(&ProjectGroup::new(group.id, name))
        })
    }

    /// Remove `original`; os seus projetos ficam sem grupo.
    ///
    /// # Errors
    /// `NotFound` se o grupo não existe mais; falha de infraestrutura.
    pub fn delete(&self, original: &ProjectGroup) -> ProjectResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            self.groups.delete(&self.stored(original)?)
        })
    }

    /// Põe `project` em `group`; `None`, em nenhum.
    ///
    /// # Errors
    /// `NotFound` se o projeto ou o grupo não existe mais; falha de infraestrutura.
    pub fn assign(&self, project: &Project, group: Option<&ProjectGroup>) -> ProjectResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            let project = super::project::stored(self.projects.as_ref(), project)?;
            match group {
                None => self.groups.assign(&project, None),
                Some(group) => self.groups.assign(&project, Some(&self.stored(group)?)),
            }
        })
    }

    /// O grupo como gravado; um que não existe mais não é encontrado.
    fn stored(&self, group: &ProjectGroup) -> ProjectResult<ProjectGroup> {
        self.groups
            .find(&group.id)?
            .ok_or_else(|| BusinessError::not_found(GROUP_NOT_FOUND_KEY, args![group.id.as_str()]))
    }

    /// A recusa de `name` para um grupo; `myself`, o grupo renomeado, que mantém o próprio nome.
    fn check(&self, name: &str, myself: Option<&ProjectGroup>) -> ProjectResult<()> {
        if name.is_empty() {
            return Err(BusinessError::validation(NAME_REQUIRED_KEY, args![]));
        }
        if name.chars().count() > ProjectGroup::NAME_MAX {
            return Err(BusinessError::validation(
                NAME_LONG_KEY,
                args![super::project::count(ProjectGroup::NAME_MAX)],
            ));
        }
        let repeated = self
            .groups
            .list()?
            .iter()
            .any(|other| Some(other) != myself && super::project::same_name(&other.name, name));
        if repeated {
            return Err(BusinessError::business_rule(NAME_REPEATED_KEY, args![name]));
        }
        Ok(())
    }
}
