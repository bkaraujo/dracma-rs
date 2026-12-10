//! A árvore de contas como as telas a mostram (`AccountTree`, `AccountBranch`, `AccountName` do Java): cada conta com o
//! caminho desde a raiz (`Ativo › Bancos › Banco A`) e a profundidade. Serve às telas que escolhem contas.

use super::Choice;
use crate::l10n::string;
use br_commons::web::WebRequest;
use dracma_accounting::app::AccountUseCase;
use dracma_accounting::domain::{Account, AccountingResult};
use std::collections::HashMap;

/// O separador do caminho.
const SEPARATOR: &str = " › ";

/// Uma conta da árvore, com o caminho desde a raiz e a profundidade (raiz em 0); `parent`: a próxima conta pende dela.
#[derive(Debug, Clone)]
pub struct AccountBranch {
    /// A conta.
    pub account: Account,
    /// O caminho desde a raiz.
    pub path: String,
    /// A profundidade.
    pub depth: usize,
    /// Se tem subcontas.
    pub parent: bool,
}

impl AccountBranch {
    /// A conta como opção de uma lista: o id, mostrado pelo caminho.
    pub fn choice(&self) -> Choice {
        Choice {
            value: self.account.id.clone(),
            label: self.path.clone(),
        }
    }
}

/// O nome da conta nas telas: uma raiz nasce com o código do tipo, mostrado como o tipo no idioma da interface;
/// outro nome, como foi escrito.
pub fn label(account: &Account) -> String {
    if account.is_root() && account.name == account.kind.code {
        kind_label(&account.kind.code)
    } else {
        account.name.clone()
    }
}

/// O rótulo do tipo de `code`.
pub fn kind_label(code: &str) -> String {
    string(&format!("forms.account_type.{code}"), &[])
}

/// O plano numa leitura: o caminho e a profundidade de uma conta vêm do pai, já visto.
///
/// # Errors
/// Falha de infraestrutura.
pub fn of(accounts: &AccountUseCase) -> AccountingResult<Vec<AccountBranch>> {
    Ok(branches(accounts.chart()?))
}

/// As contas de `chart`, na ordem do plano, como ramos.
pub fn branches(chart: Vec<Account>) -> Vec<AccountBranch> {
    let mut above: HashMap<String, (String, usize)> = HashMap::new();
    let next_parents: Vec<Option<String>> = chart
        .iter()
        .skip(1)
        .map(|account| account.parent().map(|parent| parent.id.clone()))
        .chain(std::iter::once(None))
        .collect();
    chart
        .into_iter()
        .zip(next_parents)
        .map(|(account, next)| {
            let up = account.parent().and_then(|parent| above.get(&parent.id));
            let (path, depth) = match up {
                None => (label(&account), 0),
                Some((path, depth)) => (format!("{path}{SEPARATOR}{}", label(&account)), depth + 1),
            };
            above.insert(account.id.clone(), (path.clone(), depth));
            let parent = next.as_deref() == Some(account.id.as_str());
            AccountBranch {
                account,
                path,
                depth,
                parent,
            }
        })
        .collect()
}

/// O ramo da conta de id `id`, se está em `tree`.
pub fn find<'a>(tree: &'a [AccountBranch], id: &str) -> Option<&'a AccountBranch> {
    tree.iter().find(|branch| branch.account.id == id)
}

/// O ramo da conta cujo id está no caminho de `request` (`{id}`), se está em `tree`.
pub fn branch<'a>(
    request: &WebRequest<'_>,
    tree: &'a [AccountBranch],
) -> Option<&'a AccountBranch> {
    request.path_param("id").ok().and_then(|id| find(tree, id))
}

/// As descendentes de `branch`: os ramos depois dele enquanto mais fundos.
pub fn below<'a>(tree: &'a [AccountBranch], branch: &AccountBranch) -> &'a [AccountBranch] {
    let Some(start) = tree
        .iter()
        .position(|other| other.account == branch.account)
    else {
        return &[];
    };
    let rest = &tree[start + 1..];
    let end = rest
        .iter()
        .position(|other| other.depth <= branch.depth)
        .unwrap_or(rest.len());
    &rest[..end]
}
