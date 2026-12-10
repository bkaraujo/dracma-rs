//! Os projetos na API (`/api/projetos`): a página, o formulário e a confirmação de exclusão.

use super::*;
use br_commons::serializer::Node;

/// Um projeto da lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Endereço da tela do projeto (`/projetos/{id}/itens`).
    pub href: String,
    /// O nome inteiro, quando a lista o corta.
    pub title: String,
    /// O previsto dos itens.
    pub expected: String,
    /// É o mostrado?
    pub current: bool,
}

/// Um grupo de projetos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Tem o projeto mostrado?
    pub open: bool,
    /// Os projetos do grupo.
    pub members: Vec<Member>,
}

/// Um item do projeto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Identificador.
    pub id: String,
    /// A categoria (conta de despesa).
    pub category: String,
    /// O texto, com a contagem de lançamentos quando há mais de um.
    pub description: String,
    /// O previsto.
    pub expected: String,
    /// O usado.
    pub used: String,
    /// Nada usado?
    pub none: bool,
}

/// Uma linha dos totais: previsto, usado e o que sobra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Total {
    /// O grupo de despesa (ou "Total").
    pub label: String,
    /// Previsto.
    pub expected: String,
    /// Usado.
    pub used: String,
    /// Saldo.
    pub balance: String,
    /// `neg`, `pos` ou vazio.
    pub sign: String,
    /// Usou mais do que o previsto?
    pub over: bool,
    /// Quanto do previsto foi usado, em % (até 100).
    pub width: String,
}

/// O projeto mostrado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Os totais por grupo de despesa e o geral, se algum grupo tem algo.
    pub totals: Option<(Vec<Total>, Total)>,
    /// O título da lista de itens ("Itens (3, 2 com lançamentos)").
    pub count: String,
    /// Os itens.
    pub items: Vec<Item>,
    /// O previsto de todos.
    pub expected: String,
    /// O usado de todos.
    pub used: String,
}

/// A página: a lista e o painel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// O endereço do projeto mostrado.
    pub address: String,
    /// Os projetos fora de grupo.
    pub ungrouped: Vec<Member>,
    /// Os grupos.
    pub groups: Vec<Group>,
    /// O projeto mostrado, se há.
    pub panel: Option<Panel>,
}

/// Um lançamento ligado a um item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked {
    /// Identificador.
    pub id: String,
    /// Dia.
    pub day: String,
    /// Descrição.
    pub description: String,
    /// Valor.
    pub amount: String,
}

/// O que as janelas de formulário leem: valores iniciais, a lista de escolha (grupos ou categorias) e os lançamentos do item.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectForm {
    /// Valores iniciais por campo.
    pub values: HashMap<String, String>,
    /// Grupos (projeto) ou categorias (item).
    pub options: Vec<Opt>,
    /// Os lançamentos do item, só na edição.
    pub entries: Vec<Linked>,
}

pub(crate) fn members_of(node: Option<&Node>, key: &str) -> Vec<Member> {
    node.and_then(|node| node.get(key))
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .map(|entry| Member {
            id: text_of(Some(entry), "id"),
            name: text_of(Some(entry), "name"),
            href: text_of(Some(entry), "href"),
            title: text_of(Some(entry), "title"),
            expected: text_of(Some(entry), "expected"),
            current: text_of(Some(entry), "current") == "true",
        })
        .collect()
}

pub(crate) fn total_of(node: &Node) -> Total {
    Total {
        label: text_of(Some(node), "label"),
        expected: text_of(Some(node), "expected"),
        used: text_of(Some(node), "used"),
        balance: text_of(Some(node), "balance"),
        sign: text_of(Some(node), "sign"),
        over: text_of(Some(node), "over") == "true",
        width: text_of(Some(node), "width"),
    }
}

pub(crate) fn panel_of(node: &Node) -> Panel {
    let totals = node
        .get("totals")
        .filter(|totals| totals.as_map().is_some());
    Panel {
        id: text_of(Some(node), "id"),
        name: text_of(Some(node), "name"),
        totals: totals.and_then(|totals| {
            let rows = totals
                .get("groups")?
                .as_list()?
                .iter()
                .map(total_of)
                .collect();
            Some((rows, total_of(totals.get("total")?)))
        }),
        count: text_of(Some(node), "count"),
        items: node
            .get("items")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(|item| Item {
                id: text_of(Some(item), "id"),
                category: text_of(Some(item), "category"),
                description: text_of(Some(item), "description"),
                expected: text_of(Some(item), "expected"),
                used: text_of(Some(item), "used"),
                none: text_of(Some(item), "none") == "true",
            })
            .collect(),
        expected: text_of(Some(node), "expected"),
        used: text_of(Some(node), "used"),
    }
}

/// Lê a resposta de `GET /api/projetos[/{id}/itens]`.
#[must_use]
pub fn page_of(tree: &Node) -> Page {
    Page {
        address: text_of(Some(tree), "address"),
        ungrouped: members_of(Some(tree), "ungrouped"),
        groups: tree
            .get("groups")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(|group| Group {
                id: text_of(Some(group), "id"),
                name: text_of(Some(group), "name"),
                open: text_of(Some(group), "open") == "true",
                members: members_of(Some(group), "members"),
            })
            .collect(),
        panel: tree
            .get("panel")
            .filter(|panel| panel.as_map().is_some())
            .map(panel_of),
    }
}

pub(crate) fn linked_of(node: Option<&Node>, key: &str) -> Vec<Linked> {
    node.and_then(|node| node.get(key))
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .map(|entry| Linked {
            id: text_of(Some(entry), "id"),
            day: text_of(Some(entry), "day"),
            description: text_of(Some(entry), "description"),
            amount: text_of(Some(entry), "amount"),
        })
        .collect()
}

/// Lê um formulário de projeto, de grupo ou de item.
#[must_use]
pub fn form_of(tree: &Node) -> ProjectForm {
    let options = if tree.get("accounts").is_some() {
        "accounts"
    } else {
        "groups"
    };
    ProjectForm {
        values: tree
            .get("values")
            .and_then(Node::as_map)
            .map(|map| {
                map.iter()
                    .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                    .collect()
            })
            .unwrap_or_default(),
        options: crate::client::options_of(Some(tree), options),
        entries: linked_of(Some(tree), "entries"),
    }
}

/// As linhas de uma confirmação de exclusão.
#[must_use]
pub fn confirmation_of(tree: &Node) -> Vec<String> {
    tree.get("texts")
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .filter_map(Node::scalar_text)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use br_commons::lang::json;

    #[test]
    fn reads_the_projects_page() {
        let text = r#"{"address":"/projetos/p1/itens",
            "ungrouped":[{"id":"p1","name":"Reforma","href":"/projetos/p1/itens","move":"/projetos/p1/grupo","current":true,"title":"","expected":"1.000,00"}],
            "groups":[{"id":"g","name":"Casa","open":false,"members":[{"id":"p2","name":"Pintura","href":"/projetos/p2/itens","move":"","current":false,"title":"","expected":"0,00"}]}],
            "panel":{"id":"p1","name":"Reforma","href":"/projetos/p1/itens",
              "totals":{"groups":[{"label":"Moradia","expected":"1.000,00","used":"1.200,00","balance":"-200,00","sign":"neg","width":"100","over":true}],
                        "total":{"label":"Total","expected":"1.000,00","used":"1.200,00","balance":"-200,00","sign":"neg","width":"100","over":true}},
              "count":"Itens (1, 1 com lançamentos)",
              "items":[{"id":"i","category":"Moradia > Reforma","name":"Caçamba","description":"Caçamba (2 lançamentos)","expected":"1.000,00","used":"1.200,00","none":false}],
              "expected":"1.000,00","used":"1.200,00"}}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let page = page_of(&tree);
        assert_eq!(page.address, "/projetos/p1/itens");
        assert!(page.ungrouped[0].current);
        assert_eq!(page.groups[0].members[0].name, "Pintura");
        let panel = page.panel.unwrap_or_else(|| panic!("sem painel"));
        let (rows, total) = panel.totals.unwrap_or_else(|| panic!("sem totais"));
        assert_eq!((rows[0].sign.as_str(), rows[0].over), ("neg", true));
        assert_eq!(total.label, "Total");
        assert_eq!(panel.items[0].description, "Caçamba (2 lançamentos)");
        assert!(!panel.items[0].none);
    }

    #[test]
    fn reads_a_page_without_panel_and_the_forms() {
        let tree = json::tree(r#"{"address":"/projetos","ungrouped":[],"groups":[],"panel":null}"#)
            .ok()
            .flatten()
            .unwrap_or_default();
        assert!(page_of(&tree).panel.is_none());

        let tree = json::tree(
            r#"{"values":{"description":"Bolo","account":"a","expected":"10,00"},"accounts":[{"value":"a","label":"Alimentação"}],
                "entries":[{"id":"e","day":"01/02/2027","description":"Padaria","amount":"10,00"}]}"#,
        )
        .ok()
        .flatten()
        .unwrap_or_default();
        let form = form_of(&tree);
        assert_eq!(form.values["expected"], "10,00");
        assert_eq!(form.options[0].label, "Alimentação");
        assert_eq!(form.entries[0].description, "Padaria");

        let tree = json::tree(r#"{"texts":["Excluir?","Com 2 lançamentos."]}"#)
            .ok()
            .flatten()
            .unwrap_or_default();
        assert_eq!(confirmation_of(&tree).len(), 2);
    }
}
