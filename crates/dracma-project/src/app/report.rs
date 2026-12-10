//! O que os projetos usaram (`ProjectReportUseCase`): o que um item usou é o que os lançamentos realizados nele moveram
//! em contas de despesa; o que o projeto usou num grupo de despesas (o primeiro nível abaixo da raiz das despesas) é o
//! que as suas pernas realizadas moveram nele e abaixo dele, como o extrato do grupo as lê (`ReportUseCase.spending`).

use crate::domain::{
    Project, ProjectGroup, ProjectGroupRepository, ProjectItem, ProjectItemEntry,
    ProjectItemRepository, ProjectRepository, ProjectResult, ProjectUsageRepository,
};
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::{Account, AccountRepository};
use std::collections::HashMap;
use std::sync::Arc;

/// Um item com o seu uso: quantos lançamentos estão nele, e o que os realizados moveram.
#[derive(Debug, Clone)]
pub struct ProjectItemLine {
    /// O item.
    pub item: ProjectItem,
    /// Quantos lançamentos.
    pub entries: i64,
    /// O que usou.
    pub used: MonetaryAmount,
}

/// Um grupo de despesas num projeto: o que os itens dele esperam, e o que o projeto usou nele.
#[derive(Debug, Clone)]
pub struct ProjectGroupLine {
    /// A conta do grupo.
    pub group: Account,
    /// O esperado.
    pub expected: MonetaryAmount,
    /// O usado.
    pub used: MonetaryAmount,
}

/// O que a tela de um projeto mostra: os itens com o uso, na ordem de criação; e os grupos de despesa, na ordem do
/// plano, os que têm algo esperado ou usado.
#[derive(Debug, Clone)]
pub struct ProjectItemsReport {
    /// Os itens.
    pub items: Vec<ProjectItemLine>,
    /// Os grupos.
    pub groups: Vec<ProjectGroupLine>,
}

/// As leituras dos projetos.
#[derive(Clone)]
pub struct ProjectReportUseCase {
    items: Arc<dyn ProjectItemRepository>,
    usage: Arc<dyn ProjectUsageRepository>,
    projects: Arc<dyn ProjectRepository>,
    groups: Arc<dyn ProjectGroupRepository>,
    accounts: Arc<dyn AccountRepository>,
}

impl ProjectReportUseCase {
    /// Sobre os repositórios.
    pub fn new(
        items: Arc<dyn ProjectItemRepository>,
        usage: Arc<dyn ProjectUsageRepository>,
        projects: Arc<dyn ProjectRepository>,
        groups: Arc<dyn ProjectGroupRepository>,
        accounts: Arc<dyn AccountRepository>,
    ) -> Self {
        Self {
            items,
            usage,
            projects,
            groups,
            accounts,
        }
    }

    /// O que a tela de `project` mostra.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn report(&self, project: &Project) -> ProjectResult<ProjectItemsReport> {
        let listed = self.items.list(project)?;
        let used: HashMap<String, _> = self
            .usage
            .items(&project.id)?
            .into_iter()
            .map(|usage| (usage.item.clone(), usage))
            .collect();
        let mut expected: HashMap<String, MonetaryAmount> = HashMap::new();
        for item in &listed {
            let sum = expected
                .entry(item.group().id.clone())
                .or_insert(MonetaryAmount::ZERO);
            *sum = *sum + item.expected;
        }
        let groups = self
            .spending(project)?
            .into_iter()
            .map(|(group, used)| ProjectGroupLine {
                expected: expected
                    .get(&group.id)
                    .copied()
                    .unwrap_or(MonetaryAmount::ZERO),
                group,
                used,
            })
            .filter(|line| !line.expected.is_zero() || !line.used.is_zero())
            .collect();
        let items = listed
            .into_iter()
            .map(|item| {
                let (entries, used) = used
                    .get(&item.id)
                    .map_or((0, MonetaryAmount::ZERO), |usage| {
                        (usage.entries, usage.used)
                    });
                ProjectItemLine {
                    item,
                    entries,
                    used,
                }
            })
            .collect();
        Ok(ProjectItemsReport { items, groups })
    }

    /// Cada grupo de despesas, na ordem do plano, com o que o projeto gastou nele e abaixo dele: a soma de cada conta,
    /// com o sinal do extrato do grupo.
    fn spending(&self, project: &Project) -> ProjectResult<Vec<(Account, MonetaryAmount)>> {
        let expenses = self.accounts.expenses()?;
        let mut group_of: HashMap<&str, &Account> = HashMap::new();
        let mut groups = Vec::new();
        for account in &expenses {
            let Some(group) = account.group() else {
                continue;
            };
            if group == account {
                groups.push(account);
            }
            group_of.insert(account.id.as_str(), group);
        }
        let mut spent: HashMap<&str, MonetaryAmount> = HashMap::new();
        for net in self.usage.spending(&project.id)? {
            let Some(target) = group_of.get(net.account.as_str()) else {
                continue;
            };
            let effect = if target.accounting().reversed {
                -net.net
            } else {
                net.net
            };
            let sum = spent
                .entry(target.id.as_str())
                .or_insert(MonetaryAmount::ZERO);
            *sum = *sum + effect;
        }
        Ok(groups
            .into_iter()
            .map(|group| {
                let used = spent
                    .get(group.id.as_str())
                    .copied()
                    .unwrap_or(MonetaryAmount::ZERO);
                (group.clone(), used)
            })
            .collect())
    }

    /// Os lançamentos em `item`, pelo dia da compra.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn entries(&self, item: &ProjectItem) -> ProjectResult<Vec<ProjectItemEntry>> {
        self.usage.entries(&item.id)
    }

    /// O que os itens de cada projeto com itens esperam custar, pelo id do projeto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn expected(&self) -> ProjectResult<HashMap<String, MonetaryAmount>> {
        self.items.expected()
    }

    /// Quantos lançamentos pertencem a `project`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn transactions(&self, project: &Project) -> ProjectResult<i64> {
        self.projects.transactions(project)
    }

    /// O grupo de cada projeto que está em um, pelo id do projeto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn memberships(&self) -> ProjectResult<HashMap<String, ProjectGroup>> {
        self.groups.memberships()
    }
}
