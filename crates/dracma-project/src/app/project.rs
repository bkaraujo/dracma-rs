//! Um projeto tem um nome, que cabe na coluna e nenhum outro projeto tem, sem diferença de caixa. Removê-lo remove os
//! seus itens e desliga os seus lançamentos. O que ele planeja são os itens: cada um com uma descrição que cabe na de um
//! lançamento, uma conta de despesas abaixo da raiz (um grupo ou uma conta abaixo de um,
//! [`AccountRepository::expenses`]) e um valor esperado positivo. Ligar um lançamento a um item, ao gravá-lo, é dos
//! lançamentos; aqui só se desliga.

use crate::domain::{
    ItemLink, Project, ProjectItem, ProjectItemRepository, ProjectRepository, ProjectResult,
    entry_item, uuid,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::app::{Transactions, in_transaction};
use dracma_accounting::domain::{
    Account, AccountRepository, LedgerRepository, Transaction, TransactionSplit,
};
use std::collections::HashMap;
use std::sync::Arc;

const NAME_REQUIRED_KEY: &str = "project.name.required";
const NAME_LONG_KEY: &str = "project.name.too_long";
const NAME_REPEATED_KEY: &str = "project.name.repeated";
const ITEM_DESCRIPTION_REQUIRED_KEY: &str = "project.item.description.required";
const ITEM_DESCRIPTION_LONG_KEY: &str = "transaction.description.too_long";
const ITEM_DESCRIPTION_SHORT_KEY: &str = "project.item.description.too_short";
const ITEM_ACCOUNT_KEY: &str = "project.item.account.invalid";
const ITEM_EXPECTED_KEY: &str = "project.item.expected.invalid";
/// A recusa de um item que não existe mais, com o seu id.
pub const ITEM_NOT_FOUND_KEY: &str = "project.item.not_found";
/// A recusa de uma perna num projeto sem item, com a posição da perna.
pub const ITEM_REQUIRED_KEY: &str = "transaction.item.required";
/// A recusa de uma perna num item que não é do projeto, com a posição da perna.
pub const ITEM_PROJECT_KEY: &str = "transaction.item.project";
const CLOSED_KEY: &str = "ledger.closed";

/// Uma linha de pernas que vai num item novo: o projeto e o memo.
type Line = (String, Option<String>);

/// Os projetos e os seus itens (`ProjectUseCase`).
#[derive(Clone)]
pub struct ProjectUseCase {
    projects: Arc<dyn ProjectRepository>,
    items: Arc<dyn ProjectItemRepository>,
    accounts: Arc<dyn AccountRepository>,
    ledger: Arc<dyn LedgerRepository>,
    transactions: Arc<dyn Transactions>,
}

impl ProjectUseCase {
    /// Sobre os repositórios (o livro dá o mês fechado) e a porta de transação.
    pub fn new(
        projects: Arc<dyn ProjectRepository>,
        items: Arc<dyn ProjectItemRepository>,
        accounts: Arc<dyn AccountRepository>,
        ledger: Arc<dyn LedgerRepository>,
        transactions: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            projects,
            items,
            accounts,
            ledger,
            transactions,
        }
    }

    /// O projeto do id escrito em `id`; nenhum quando não é um id ou o projeto não existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn find(&self, id: &str) -> ProjectResult<Option<Project>> {
        uuid(id).map_or(Ok(None), |id| self.projects.find(&id))
    }

    /// Todos, pelo nome.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn projects(&self) -> ProjectResult<Vec<Project>> {
        self.projects.list()
    }

    /// Um projeto novo, sem itens.
    ///
    /// # Errors
    /// `Validation` para um nome vazio ou longo; `BusinessRule` para um repetido; falha de infraestrutura.
    pub fn create(&self, name: &str) -> ProjectResult<Project> {
        let name = name.trim();
        in_transaction(self.transactions.as_ref(), || {
            self.check(name, None)?;
            self.projects
                .insert(&Project::new(br_commons::strings::uuid(), name))
        })
    }

    /// `original` renomeado para `name`.
    ///
    /// # Errors
    /// `NotFound` se o projeto não existe mais; as recusas de [`Self::create`]; falha de infraestrutura.
    pub fn update(&self, original: &Project, name: &str) -> ProjectResult<Project> {
        let name = name.trim();
        in_transaction(self.transactions.as_ref(), || {
            let project = stored(self.projects.as_ref(), original)?;
            self.check(name, Some(&project))?;
            self.projects.update(&Project::new(project.id, name))
        })
    }

    /// Remove o projeto com os seus itens; os lançamentos ficam, sem projeto.
    ///
    /// # Errors
    /// `NotFound` se o projeto não existe mais; falha de infraestrutura.
    pub fn delete(&self, original: &Project) -> ProjectResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            self.projects
                .delete(&stored(self.projects.as_ref(), original)?)
        })
    }

    /// Os itens de `project`, na ordem em que foram criados.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn items(&self, project: &Project) -> ProjectResult<Vec<ProjectItem>> {
        self.items.list(project)
    }

    /// O item do id escrito em `id`; nenhum quando não é um id ou o item não existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn item(&self, id: &str) -> ProjectResult<Option<ProjectItem>> {
        uuid(id).map_or(Ok(None), |id| self.items.find(&id))
    }

    /// Um item novo de `project`; a descrição, a conta e o valor devem ser válidos, e o projeto existir.
    ///
    /// # Errors
    /// `Validation`/`BusinessRule` das regras do item; `NotFound` se o projeto não existe mais; falha de
    /// infraestrutura.
    pub fn create_item(
        &self,
        project: &Project,
        account: &Account,
        description: &str,
        expected: MonetaryAmount,
    ) -> ProjectResult<ProjectItem> {
        let description = description.trim();
        self.check_item(description, account, expected)?;
        in_transaction(self.transactions.as_ref(), || {
            let project = stored(self.projects.as_ref(), project)?;
            self.items.insert(&ProjectItem {
                id: br_commons::strings::uuid(),
                project,
                account: account.clone(),
                description: description.to_owned(),
                expected,
            })
        })
    }

    /// Regrava o item; os lançamentos nele ficam nele.
    ///
    /// # Errors
    /// As recusas de [`Self::create_item`]; `NotFound` se o item não existe mais.
    pub fn update_item(
        &self,
        original: &ProjectItem,
        account: &Account,
        description: &str,
        expected: MonetaryAmount,
    ) -> ProjectResult<ProjectItem> {
        let description = description.trim();
        self.check_item(description, account, expected)?;
        in_transaction(self.transactions.as_ref(), || {
            let item = self.stored_item(original)?;
            self.items.update(&ProjectItem {
                account: account.clone(),
                description: description.to_owned(),
                expected,
                ..item
            })
        })
    }

    /// Remove o item; os lançamentos nele saem do projeto e ficam no extrato.
    ///
    /// # Errors
    /// `NotFound` se o item não existe mais; falha de infraestrutura.
    pub fn delete_item(&self, original: &ProjectItem) -> ProjectResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            self.items.delete(&self.stored_item(original)?)
        })
    }

    /// Tira o lançamento do id `transaction` do item e do projeto; um que não está nele (ou não é um id) fica.
    ///
    /// # Errors
    /// `NotFound` se o item não existe mais; falha de infraestrutura.
    pub fn unlink(&self, item: &ProjectItem, transaction: &str) -> ProjectResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            let stored = self.stored_item(item)?;
            match uuid(transaction) {
                Some(transaction) => self.items.unlink(&stored, &transaction),
                None => Ok(()),
            }
        })
    }

    /// As contas em que um item pode estar, na ordem do plano: os grupos de despesa e as contas abaixo deles.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn categories(&self) -> ProjectResult<Vec<Account>> {
        self.accounts.expenses()
    }

    /// O projeto de cada um de `transactions` que pertence a um, pelo id do lançamento.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn of(&self, transactions: &[&Transaction]) -> ProjectResult<HashMap<String, Project>> {
        let ids: Vec<&str> = transactions.iter().map(|each| each.id.as_str()).collect();
        self.projects.of(&ids)
    }

    /// O item em que cada perna de `transaction` num está, pelo id da perna.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn items_on(
        &self,
        transaction: &Transaction,
    ) -> ProjectResult<HashMap<String, ProjectItem>> {
        self.items.on(&transaction.id)
    }

    /// As pernas de `transaction` nos projetos de `links` (pelo id da perna; as outras, em nenhum). Cada perna ligada
    /// deve estar num projeto ainda gravado, num item dele ou num novo; senão o projeto não é encontrado, ou o item é
    /// recusado, com a posição da perna. As que vão num item novo fazem um por linha, as do mesmo projeto e memo,
    /// chamado pelo memo (ou pela descrição, ou pelo nome) e gravado; recusado quando a linha não moveu despesa, com a
    /// posição da sua primeira perna. Os estornos e devoluções seguem o item da perna que devolvem.
    ///
    /// # Errors
    /// `NotFound` do projeto; `BusinessRule` [`ITEM_REQUIRED_KEY`], [`ITEM_PROJECT_KEY`] ou
    /// [`crate::domain::NO_EXPENSE_KEY`] com a posição da perna; falha de infraestrutura.
    pub fn link(
        &self,
        transaction: &Transaction,
        links: &HashMap<String, ItemLink>,
    ) -> ProjectResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            let legs = &transaction.splits;
            let mut on: HashMap<String, ProjectItem> = HashMap::new();
            let mut lines: Vec<(Line, Vec<usize>)> = Vec::new();
            for (index, leg) in legs.iter().enumerate() {
                let Some(link) = links.get(&leg.id) else {
                    continue;
                };
                let Some(project) = self.projects.find(&link.project)? else {
                    return Err(BusinessError::not_found(
                        Project::NOT_FOUND_KEY,
                        args![link.project.as_str()],
                    ));
                };
                if link.fresh {
                    let key = (project.id.clone(), leg.memo.clone());
                    match lines.iter_mut().find(|(existing, _)| *existing == key) {
                        Some((_, line)) => line.push(index),
                        None => lines.push((key, vec![index])),
                    }
                    continue;
                }
                let position = count(index);
                let Some(item) = &link.item else {
                    return Err(BusinessError::business_rule(
                        ITEM_REQUIRED_KEY,
                        args![position],
                    ));
                };
                let stored = self
                    .items
                    .find(item)?
                    .filter(|found| found.project == project);
                let Some(stored) = stored else {
                    return Err(BusinessError::business_rule(
                        ITEM_PROJECT_KEY,
                        args![position],
                    ));
                };
                on.insert(leg.id.clone(), stored);
            }
            if !lines.is_empty() {
                let categories = self.accounts.expenses()?;
                for ((project, _), line) in &lines {
                    let first = &legs[line[0]];
                    let project = Project::new(project.clone(), String::new());
                    let project = stored(self.projects.as_ref(), &project)?;
                    let text = first
                        .memo
                        .clone()
                        .or_else(|| transaction.description.clone())
                        .unwrap_or_else(|| transaction.name.clone());
                    let of_line: Vec<&TransactionSplit> =
                        line.iter().map(|index| &legs[*index]).collect();
                    let built =
                        entry_item(&categories, &project, &of_line, &text).map_err(|refusal| {
                            BusinessError::business_rule(refusal.key(), args![count(line[0])])
                        })?;
                    let stored = self.items.insert(&built)?;
                    for index in line {
                        on.insert(legs[*index].id.clone(), stored.clone());
                    }
                }
            }
            self.items
                .link(&transaction.id, &followed(transaction, &on))
        })
    }

    /// [`Self::link`] numa alteração: `stored`, o lançamento como estava, nos itens `before` (o id do item de cada
    /// perna). Com um mês fechado, o que as pernas até o fim dele movem em cada item não pode mudar.
    ///
    /// # Errors
    /// As recusas de [`Self::link`]; `BusinessRule` `ledger.closed` com o ano e o mês; falha de infraestrutura.
    pub fn relink(
        &self,
        transaction: &Transaction,
        links: &HashMap<String, ItemLink>,
        stored: &Transaction,
        before: &HashMap<String, String>,
    ) -> ProjectResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            self.link(transaction, links)?;
            let Some(closed) = self.ledger.closed_period()? else {
                return Ok(());
            };
            let end = closed.last_day();
            let after: HashMap<String, String> = self
                .items
                .on(&transaction.id)?
                .into_iter()
                .map(|(leg, item)| (leg, item.id))
                .collect();
            if on_items(stored, before, end) == on_items(transaction, &after, end) {
                return Ok(());
            }
            Err(BusinessError::business_rule(
                CLOSED_KEY,
                args![closed.year(), closed.month()],
            ))
        })
    }

    /// Os itens das pernas da compra de `transaction` ficam, e cada estorno e devolução vai no item da perna que devolve.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn follow(&self, transaction: &Transaction) -> ProjectResult<()> {
        let purchased: Vec<&str> = transaction
            .purchased()
            .iter()
            .map(|leg| leg.id.as_str())
            .collect();
        let mut on = self.items.on(&transaction.id)?;
        on.retain(|leg, _| purchased.contains(&leg.as_str()));
        self.items
            .link(&transaction.id, &followed(transaction, &on))
    }

    fn stored_item(&self, item: &ProjectItem) -> ProjectResult<ProjectItem> {
        self.items
            .find(&item.id)?
            .ok_or_else(|| BusinessError::not_found(ITEM_NOT_FOUND_KEY, args![item.id.as_str()]))
    }

    /// A recusa de `name` para um projeto; `myself`, o projeto renomeado, que mantém o próprio nome.
    fn check(&self, name: &str, myself: Option<&Project>) -> ProjectResult<()> {
        if name.is_empty() {
            return Err(BusinessError::validation(NAME_REQUIRED_KEY, args![]));
        }
        if name.chars().count() > Project::NAME_MAX {
            return Err(BusinessError::validation(
                NAME_LONG_KEY,
                args![count(Project::NAME_MAX)],
            ));
        }
        let repeated = self
            .projects
            .list()?
            .iter()
            .any(|other| Some(other) != myself && same_name(&other.name, name));
        if repeated {
            return Err(BusinessError::business_rule(NAME_REPEATED_KEY, args![name]));
        }
        Ok(())
    }

    /// A recusa do que um item é feito.
    fn check_item(
        &self,
        description: &str,
        account: &Account,
        expected: MonetaryAmount,
    ) -> ProjectResult<()> {
        let length = description.chars().count();
        if description.is_empty() {
            return Err(BusinessError::validation(
                ITEM_DESCRIPTION_REQUIRED_KEY,
                args![],
            ));
        }
        if length < ProjectItem::DESCRIPTION_MIN {
            return Err(BusinessError::validation(
                ITEM_DESCRIPTION_SHORT_KEY,
                args![count(ProjectItem::DESCRIPTION_MIN)],
            ));
        }
        if length > ProjectItem::DESCRIPTION_MAX {
            return Err(BusinessError::validation(
                ITEM_DESCRIPTION_LONG_KEY,
                args![count(ProjectItem::DESCRIPTION_MAX)],
            ));
        }
        if !expected.is_positive() {
            return Err(BusinessError::validation(ITEM_EXPECTED_KEY, args![]));
        }
        if !self.accounts.expenses()?.contains(account) {
            return Err(BusinessError::business_rule(ITEM_ACCOUNT_KEY, args![]));
        }
        Ok(())
    }
}

/// O projeto como gravado; um que não existe mais não é encontrado.
pub(super) fn stored(
    projects: &dyn ProjectRepository,
    project: &Project,
) -> ProjectResult<Project> {
    projects
        .find(&project.id)?
        .ok_or_else(|| BusinessError::not_found(Project::NOT_FOUND_KEY, args![project.id.as_str()]))
}

/// `on`, os itens das pernas da compra, com cada estorno e devolução no item da perna que devolve: a de mesma conta e
/// memo, e da mesma parcela quando tem uma.
fn followed(
    transaction: &Transaction,
    on: &HashMap<String, ProjectItem>,
) -> HashMap<String, ProjectItem> {
    let mut all = on.clone();
    let purchased = transaction.purchased();
    for reversal in transaction.reversals() {
        let item = purchased
            .iter()
            .filter(|leg| {
                leg.account == reversal.account
                    && leg.memo == reversal.memo
                    && (reversal.installment.is_none() || leg.installment == reversal.installment)
            })
            .find_map(|leg| on.get(&leg.id));
        if let Some(item) = item {
            all.insert(reversal.id.clone(), item.clone());
        }
    }
    all
}

/// O que as pernas de `transaction` que contam até `end` movem em cada item (`on`, o id do item pelo id da perna), as
/// da mesma parcela, direção, conta e dia somadas numa.
fn on_items(
    transaction: &Transaction,
    on: &HashMap<String, String>,
    end: Date,
) -> HashMap<String, i128> {
    let mut moved: HashMap<String, i128> = HashMap::new();
    for leg in &transaction.splits {
        let day = transaction.effective(leg);
        if day > end {
            continue;
        }
        let key = format!(
            "{:?} {} {} {} {}",
            leg.installment,
            leg.nature.code(),
            leg.account.id,
            day,
            on.get(&leg.id).map(String::as_str).unwrap_or_default()
        );
        *moved.entry(key).or_default() += leg.amount.minor();
    }
    moved
}

/// Se dois nomes são o mesmo sem diferença de caixa (`equalsIgnoreCase`).
pub(super) fn same_name(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

/// Um tamanho como argumento de mensagem.
pub(super) fn count(size: usize) -> i64 {
    i64::try_from(size).unwrap_or(i64::MAX)
}
