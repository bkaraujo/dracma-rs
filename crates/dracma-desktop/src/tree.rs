//! A árvore do plano de contas: quais linhas aparecem, dados os grupos abertos e o filtro (regras do `tree.js` da web).

use crate::api::Account;
use crate::shell::{Shell, action};
use br_commons::gui::gtk::Widget;
use br_commons::text;
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

/// A largura da seta de abrir/fechar (e do espaço que a substitui numa folha, para alinhar os nomes).
const TOGGLE_WIDTH: i32 = 26;

/// O abre/fecha de uma linha de árvore (Plano de Contas, relatórios, orçamento): põe em `into` a seta (ou, numa folha, o
/// espaço dela) e, num grupo, faz a linha toda (`row`) abrir e fechar, como a seta. Botões e campos da linha tratam o
/// próprio clique. Devolve a seta, cujo texto (▸/▾) a tela ajusta ao abrir e fechar.
pub(crate) fn expander(
    me: &Weak<Shell>,
    row: Widget,
    into: Widget,
    branch: bool,
    label: &str,
    toggle: impl Fn(&Shell) + 'static,
) -> Option<Widget> {
    if !branch {
        into.append(Widget::label("").min_width(TOGGLE_WIDTH));
        return None;
    }
    let toggle: Rc<dyn Fn(&Shell)> = Rc::new(toggle);
    let arrow = {
        let toggle = Rc::clone(&toggle);
        action(me, "▸", move |shell| toggle(shell))
            .flat()
            .class("dr-toggle")
            .tooltip(&format!("Abrir ou fechar {label}"))
    };
    into.append(arrow);
    let me = me.clone();
    row.on_press(move || {
        if let Some(shell) = me.upgrade() {
            toggle(&shell);
        }
    });
    let _ = row.class("dr-clickable");
    Some(arrow)
}

/// A seta de [`expander`] mostrando se o grupo está aberto (▾) ou fechado (▸).
pub(crate) fn show_open(arrow: Widget, open: bool) {
    arrow.set_label(if open { "▾" } else { "▸" });
}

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
    use crate::api::Freeze;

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
