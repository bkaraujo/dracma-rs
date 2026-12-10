//! O ponto de extensão do lançamento para os projetos (o vínculo `lineProject`/`lineItem` de uma linha) e o caso de uso
//! do lançamento (`EntryUseCase` do Java): o lançamento primeiro, depois as suas pernas nos projetos, numa transação de
//! banco: a recusa de qualquer um desfaz os dois. [`ProjectEntries`] liga o contexto dos projetos.

use super::super::Choice;
use super::super::lines::Owner;
use super::super::tree;
use dracma_accounting::app::{
    TransactionCreateSpec, TransactionReverseSpec, TransactionUpdateSpec, TransactionUseCase,
    Transactions, in_transaction,
};
use dracma_accounting::domain::{AccountingResult, Transaction};
use dracma_project::app::ProjectUseCase;
use dracma_project::domain::{self as project, Project};
use std::collections::HashMap;
use std::sync::Arc;

/// O item de projeto em que uma perna está.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegItem {
    /// O id do projeto.
    pub project: String,
    /// O id do item.
    pub item: String,
}

/// O vínculo de uma perna a um projeto: o projeto, um item dele, ou um item novo feito da linha (`fresh`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemLink {
    /// O id do projeto.
    pub project: String,
    /// O id do item.
    pub item: Option<String>,
    /// Se um item novo é feito da linha.
    pub fresh: bool,
}

/// O que o lançamento pergunta aos projetos e pede a eles.
pub trait EntryProjects: Send + Sync {
    /// Os projetos a escolher (sem a opção "nenhum"), pelo id e nome.
    fn choices(&self) -> Vec<Choice>;

    /// Os itens do projeto `project` (sem as opções "nenhum" e "novo"); `None`, o projeto não existe.
    fn items(&self, project: &str) -> Option<Vec<Choice>>;

    /// O texto do vínculo a `project` e `item` (`Reforma · Cimento`).
    fn label(&self, project: &str, item: &str) -> String;

    /// O projeto do item `item`, se ele existe.
    fn project_of(&self, item: &str) -> Option<String>;

    /// O item em que cada perna de `transaction` num projeto está, pelo id da perna.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn items_of(&self, transaction: &Transaction) -> AccountingResult<HashMap<String, LegItem>>;

    /// O projeto de cada um de `transactions` que está num, pelo id do lançamento.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn owners(&self, transactions: &[&Transaction]) -> AccountingResult<HashMap<String, Owner>>;

    /// As pernas de `written` nos projetos de `links` (pelo id da perna); `before`, numa alteração, o lançamento como
    /// estava antes e os itens das suas pernas, lidos antes da regravação.
    ///
    /// # Errors
    /// A recusa (as chaves de `EntryRules::LINK_RULES`, com a perna no primeiro argumento; o mês fechado), ou falha de
    /// infraestrutura.
    fn link(
        &self,
        written: &Transaction,
        links: &HashMap<String, ItemLink>,
        before: Option<(&Transaction, &HashMap<String, LegItem>)>,
    ) -> AccountingResult<()>;

    /// Os projetos seguem os estornos de `written`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn follow(&self, written: &Transaction) -> AccountingResult<()>;
}

/// Os projetos do contexto dos projetos (`EntryRules.lineProjects` e `ProjectUseCase` do Java). Uma falha de leitura
/// nas perguntas sem `Result` é tomada como nenhum projeto ou item.
#[derive(Clone)]
pub struct ProjectEntries {
    projects: ProjectUseCase,
}

impl ProjectEntries {
    /// Sobre os projetos.
    pub fn new(projects: ProjectUseCase) -> Self {
        Self { projects }
    }

    fn found(&self, project: &str) -> Option<Project> {
        self.projects.find(project).ok().flatten()
    }
}

/// Os vínculos da tela como os do contexto dos projetos.
fn domain(links: &HashMap<String, ItemLink>) -> HashMap<String, project::ItemLink> {
    links
        .iter()
        .map(|(leg, link)| {
            (
                leg.clone(),
                project::ItemLink {
                    project: link.project.clone(),
                    item: link.item.clone(),
                    fresh: link.fresh,
                },
            )
        })
        .collect()
}

impl EntryProjects for ProjectEntries {
    fn choices(&self) -> Vec<Choice> {
        self.projects
            .projects()
            .unwrap_or_default()
            .into_iter()
            .map(|project| Choice {
                value: project.id,
                label: project.name,
            })
            .collect()
    }

    /// Cada item pela descrição e a conta (`Cimento · Material`).
    fn items(&self, project: &str) -> Option<Vec<Choice>> {
        let project = self.found(project)?;
        Some(
            self.projects
                .items(&project)
                .unwrap_or_default()
                .into_iter()
                .map(|item| Choice {
                    label: format!("{} · {}", item.description, tree::label(&item.account)),
                    value: item.id,
                })
                .collect(),
        )
    }

    fn label(&self, project: &str, item: &str) -> String {
        let Some(found) = self.found(project) else {
            return String::new();
        };
        let mut parts = vec![found.name.clone()];
        parts.extend(
            self.projects
                .items(&found)
                .unwrap_or_default()
                .into_iter()
                .filter(|each| each.id == item)
                .map(|each| each.description),
        );
        parts.join(" · ")
    }

    fn project_of(&self, item: &str) -> Option<String> {
        self.projects
            .item(item)
            .ok()
            .flatten()
            .map(|found| found.project.id)
    }

    fn items_of(&self, transaction: &Transaction) -> AccountingResult<HashMap<String, LegItem>> {
        Ok(self
            .projects
            .items_on(transaction)?
            .into_iter()
            .map(|(leg, item)| {
                (
                    leg,
                    LegItem {
                        project: item.project.id,
                        item: item.id,
                    },
                )
            })
            .collect())
    }

    fn owners(&self, transactions: &[&Transaction]) -> AccountingResult<HashMap<String, Owner>> {
        Ok(self
            .projects
            .of(transactions)?
            .into_iter()
            .map(|(transaction, project)| {
                (
                    transaction,
                    Owner {
                        id: project.id,
                        name: project.name,
                    },
                )
            })
            .collect())
    }

    fn link(
        &self,
        written: &Transaction,
        links: &HashMap<String, ItemLink>,
        before: Option<(&Transaction, &HashMap<String, LegItem>)>,
    ) -> AccountingResult<()> {
        let links = domain(links);
        match before {
            None => self.projects.link(written, &links),
            Some((stored, items)) => {
                let items = items
                    .iter()
                    .map(|(leg, item)| (leg.clone(), item.item.clone()))
                    .collect();
                self.projects.relink(written, &links, stored, &items)
            }
        }
    }

    fn follow(&self, written: &Transaction) -> AccountingResult<()> {
        self.projects.follow(written)
    }
}

/// O lançamento e onde as suas pernas vão nos projetos, gravados juntos (`EntryUseCase`).
#[derive(Clone)]
pub struct Entries {
    /// Os lançamentos.
    pub transactions: TransactionUseCase,
    /// Os projetos.
    pub projects: Arc<dyn EntryProjects>,
    database: Arc<dyn Transactions>,
}

impl Entries {
    /// Sobre os lançamentos, os projetos e a porta de transação.
    pub fn new(
        transactions: TransactionUseCase,
        projects: Arc<dyn EntryProjects>,
        database: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            transactions,
            projects,
            database,
        }
    }

    /// O lançamento, depois as suas pernas em `links`.
    ///
    /// # Errors
    /// A recusa de um dos dois, ou falha de infraestrutura.
    pub fn create(
        &self,
        spec: TransactionCreateSpec,
        links: &HashMap<String, ItemLink>,
    ) -> AccountingResult<Transaction> {
        in_transaction(self.database.as_ref(), || {
            let written = self.transactions.create(spec)?;
            self.projects.link(&written, links, None)?;
            Ok(written)
        })
    }

    /// A alteração, depois as pernas em `links`, com os itens lidos antes da regravação.
    ///
    /// # Errors
    /// A recusa de um dos dois, ou falha de infraestrutura.
    pub fn update(
        &self,
        spec: TransactionUpdateSpec,
        links: &HashMap<String, ItemLink>,
    ) -> AccountingResult<Transaction> {
        in_transaction(self.database.as_ref(), || {
            let stored = self
                .transactions
                .find(&spec.original.id)?
                .unwrap_or_else(|| spec.original.clone());
            let before = self.projects.items_of(&stored)?;
            let written = self.transactions.update(spec)?;
            self.projects
                .link(&written, links, Some((&stored, &before)))?;
            Ok(written)
        })
    }

    /// O estorno, que os projetos seguem.
    ///
    /// # Errors
    /// A recusa, ou falha de infraestrutura.
    pub fn reverse(&self, spec: TransactionReverseSpec) -> AccountingResult<Transaction> {
        in_transaction(self.database.as_ref(), || {
            let written = self.transactions.reverse(spec)?;
            self.projects.follow(&written)?;
            Ok(written)
        })
    }
}
