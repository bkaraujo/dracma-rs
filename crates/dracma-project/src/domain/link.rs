//! Onde a perna de um lançamento vai num projeto (`ItemLink`) e o item novo que uma linha vira (`EntryItems`).

use super::{Project, ProjectItem, ProjectResult};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::{Account, TransactionNature, TransactionSplit};

/// A recusa de uma linha posta num item novo que não moveu despesa.
pub const NO_EXPENSE_KEY: &str = "project.item.no_expense";

/// Onde uma perna vai em `project` (pelo id): no `item` (pelo id), que uma perna num projeto deve ter, ou, `fresh`, num
/// item novo do projeto feito da sua linha ([`entry_item`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemLink {
    /// O id do projeto.
    pub project: String,
    /// O id do item.
    pub item: Option<String>,
    /// Se vai num item novo.
    pub fresh: bool,
}

impl ItemLink {
    /// No item `item` do projeto `project`.
    pub fn on(project: impl Into<String>, item: impl Into<String>) -> Self {
        Self {
            project: project.into(),
            item: Some(item.into()),
            fresh: false,
        }
    }

    /// Num item novo de `project`.
    pub fn fresh(project: impl Into<String>) -> Self {
        Self {
            project: project.into(),
            item: None,
            fresh: true,
        }
    }
}

/// O item novo de `project` feito de `legs`, uma linha de um lançamento, chamado `text`: na conta de despesas em que
/// mais gastaram (a primeira, no empate), esperando o que gastaram; ainda não gravado.
///
/// # Errors
/// `BusinessRule` [`NO_EXPENSE_KEY`] quando não moveram despesa.
pub fn entry_item(
    categories: &[Account],
    project: &Project,
    legs: &[&TransactionSplit],
    text: &str,
) -> ProjectResult<ProjectItem> {
    let mut spent: Vec<(&Account, MonetaryAmount)> = Vec::new();
    for split in legs {
        if !categories.contains(&split.account) {
            continue;
        }
        let amount = match split.nature {
            TransactionNature::Incoming => split.amount,
            TransactionNature::Outgoing => split.amount.negate(),
        };
        match spent
            .iter_mut()
            .find(|(account, _)| *account == &split.account)
        {
            Some((_, sum)) => *sum = sum.plus(amount).unwrap_or(*sum),
            None => spent.push((&split.account, amount)),
        }
    }
    let expected = MonetaryAmount::sum(spent.iter().map(|(_, amount)| *amount))
        .unwrap_or(MonetaryAmount::ZERO);
    let mut most: Option<(&Account, MonetaryAmount)> = None;
    for (account, amount) in &spent {
        if most.is_none_or(|(_, best)| *amount > best) {
            most = Some((account, *amount));
        }
    }
    let Some((account, _)) = most.filter(|_| expected.is_positive()) else {
        return Err(BusinessError::business_rule(NO_EXPENSE_KEY, args![]));
    };
    let description: String = text
        .trim()
        .chars()
        .take(ProjectItem::DESCRIPTION_MAX)
        .collect();
    Ok(ProjectItem {
        id: br_commons::strings::uuid(),
        project: project.clone(),
        account: account.clone(),
        description,
        expected,
    })
}
