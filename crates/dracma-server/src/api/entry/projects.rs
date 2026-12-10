//! O ponto de extensão do lançamento para os projetos (o vínculo `lineProject`/`lineItem` de uma linha, DRC-27) e o
//! caso de uso do lançamento (`EntryUseCase` do Java): o lançamento primeiro, depois as suas pernas nos projetos, numa
//! transação de banco: a recusa de qualquer um desfaz os dois. Enquanto nenhum contexto de projetos se liga,
//! [`NoProjects`]: nenhum projeto se oferece, nenhuma perna está num, e um vínculo enviado é recusado como inválido.

use super::super::Choice;
use super::super::lines::Owner;
use dracma_accounting::app::{
    TransactionCreateSpec, TransactionReverseSpec, TransactionUpdateSpec, TransactionUseCase,
    Transactions, in_transaction,
};
use dracma_accounting::domain::{AccountingResult, Transaction};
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

    /// As pernas de `written` nos projetos de `links` (pelo id da perna); `before`, os itens como gravados antes de
    /// uma alteração.
    ///
    /// # Errors
    /// A recusa (as chaves de `EntryRules::LINK_RULES`, com a perna no primeiro argumento), ou falha de infraestrutura.
    fn link(
        &self,
        written: &Transaction,
        links: &HashMap<String, ItemLink>,
        before: &HashMap<String, LegItem>,
    ) -> AccountingResult<()>;

    /// Os projetos seguem os estornos de `written`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn follow(&self, written: &Transaction) -> AccountingResult<()>;
}

/// Nenhum projeto.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProjects;

impl EntryProjects for NoProjects {
    fn choices(&self) -> Vec<Choice> {
        Vec::new()
    }

    fn items(&self, _: &str) -> Option<Vec<Choice>> {
        None
    }

    fn label(&self, _: &str, _: &str) -> String {
        String::new()
    }

    fn project_of(&self, _: &str) -> Option<String> {
        None
    }

    fn items_of(&self, _: &Transaction) -> AccountingResult<HashMap<String, LegItem>> {
        Ok(HashMap::new())
    }

    fn owners(&self, _: &[&Transaction]) -> AccountingResult<HashMap<String, Owner>> {
        Ok(HashMap::new())
    }

    fn link(
        &self,
        _: &Transaction,
        _: &HashMap<String, ItemLink>,
        _: &HashMap<String, LegItem>,
    ) -> AccountingResult<()> {
        Ok(())
    }

    fn follow(&self, _: &Transaction) -> AccountingResult<()> {
        Ok(())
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
            self.projects.link(&written, links, &HashMap::new())?;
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
            self.projects.link(&written, links, &before)?;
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
