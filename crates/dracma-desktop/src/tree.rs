//! A árvore do plano de contas: quais linhas aparecem, dados os grupos abertos e o filtro (regras do `tree.js` da web).

use crate::client::Account;
use br_commons::text;
use std::collections::{HashMap, HashSet};

/// Quais contas aparecem, na ordem de `accounts`.
///
/// - Sem filtro: a conta aparece se todas as contas acima dela estão abertas.
/// - Com filtro (termos separados por espaço, sem distinguir acento nem caixa, todos precisam estar no nome): aparecem as contas
///   que casam, tudo o que está abaixo delas e as contas acima, para dar contexto.
pub fn visibility(accounts: &[Account], open: &HashSet<String>, filter: &str) -> Vec<bool> {
    let index: HashMap<&str, usize> = accounts
        .iter()
        .enumerate()
        .map(|(position, account)| (account.id.as_str(), position))
        .collect();
    let parent = |position: usize| index.get(accounts[position].parent.as_str()).copied();
    let normalized = text::normalize(filter);
    let terms: Vec<&str> = normalized.split_whitespace().collect();

    if terms.is_empty() {
        return (0..accounts.len())
            .map(|position| {
                let mut up = parent(position);
                while let Some(ancestor) = up {
                    if !open.contains(&accounts[ancestor].id) {
                        return false;
                    }
                    up = parent(ancestor);
                }
                true
            })
            .collect();
    }

    let matches: Vec<bool> = accounts
        .iter()
        .map(|account| {
            let name = text::normalize(&account.label);
            terms.iter().all(|term| name.contains(term))
        })
        .collect();
    let mut shown = vec![false; accounts.len()];
    for position in 0..accounts.len() {
        let mut current = Some(position);
        while let Some(at) = current {
            if matches[at] {
                shown[position] = true;
                break;
            }
            current = parent(at);
        }
        if matches[position] {
            let mut up = parent(position);
            while let Some(ancestor) = up {
                shown[ancestor] = true;
                up = parent(ancestor);
            }
        }
    }
    shown
}

/// Os identificadores das contas acima de `id`, da mais próxima à raiz.
pub fn ancestors(accounts: &[Account], id: &str) -> Vec<String> {
    let by_id: HashMap<&str, &Account> = accounts.iter().map(|a| (a.id.as_str(), a)).collect();
    let mut found = Vec::new();
    let mut current = by_id.get(id).copied();
    while let Some(account) = current {
        match by_id.get(account.parent.as_str()) {
            Some(parent) => {
                found.push(parent.id.clone());
                current = Some(*parent);
            }
            None => break,
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Freeze;

    fn account(id: &str, parent: &str, depth: usize, label: &str) -> Account {
        Account {
            id: id.into(),
            parent: parent.into(),
            depth,
            name: label.into(),
            label: label.into(),
            branch: false,
            kind: String::new(),
            inactive: false,
            group: false,
            editable: true,
            freeze: Freeze::None,
        }
    }

    /// Ativo > (Bancos > (Itaú, Nubank), Caixa); Passivo > Cartão.
    fn sample() -> Vec<Account> {
        vec![
            account("a", "", 0, "Ativo"),
            account("b", "a", 1, "Bancos"),
            account("i", "b", 2, "Itaú"),
            account("n", "b", 2, "Nubank"),
            account("c", "a", 1, "Caixa"),
            account("p", "", 0, "Passivo"),
            account("t", "p", 1, "Cartão"),
        ]
    }

    #[test]
    fn closed_tree_shows_only_the_roots() {
        let shown = visibility(&sample(), &HashSet::new(), "");
        assert_eq!(shown, [true, false, false, false, false, true, false]);
    }

    #[test]
    fn a_child_shows_only_if_every_ancestor_is_open() {
        let open: HashSet<String> = ["a".to_owned()].into();
        assert_eq!(
            visibility(&sample(), &open, ""),
            [true, true, false, false, true, true, false]
        );
        let open: HashSet<String> = ["b".to_owned()].into();
        assert_eq!(
            visibility(&sample(), &open, ""),
            [true, false, false, false, false, true, false]
        );
    }

    #[test]
    fn filter_ignores_accent_and_case_and_keeps_context() {
        // "itau" casa com Itaú: aparecem ele e as contas acima (Ativo, Bancos), nada mais.
        let shown = visibility(&sample(), &HashSet::new(), "ITAU");
        assert_eq!(shown, [true, true, true, false, false, false, false]);
    }

    #[test]
    fn filter_keeps_everything_below_a_match() {
        let shown = visibility(&sample(), &HashSet::new(), "bancos");
        assert_eq!(shown, [true, true, true, true, false, false, false]);
    }

    #[test]
    fn filter_needs_every_term_and_can_find_nothing() {
        assert!(
            visibility(&sample(), &HashSet::new(), "bancos caixa")
                .iter()
                .all(|shown| !shown)
        );
        assert!(
            visibility(&sample(), &HashSet::new(), "xyz")
                .iter()
                .all(|shown| !shown)
        );
    }

    #[test]
    fn ancestors_go_up_to_the_root() {
        assert_eq!(ancestors(&sample(), "i"), ["b", "a"]);
        assert!(ancestors(&sample(), "a").is_empty());
    }
}
