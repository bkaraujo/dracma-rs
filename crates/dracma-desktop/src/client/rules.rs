//! As regras de categoria na API (`/api/importacao/regras`).

use super::*;
use br_commons::serializer::Node;

/// Uma regra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Identificador.
    pub id: String,
    /// O início do nome.
    pub prefix: String,
    /// O id da categoria.
    pub category: String,
    /// O caminho da categoria.
    pub path: String,
    /// Quantas vezes foi usada.
    pub uses: String,
}

/// As regras, por prefixo, e as categorias que uma regra pode dar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RulesPage {
    /// As regras.
    pub rules: Vec<Rule>,
    /// As categorias (id e caminho).
    pub categories: Vec<Opt>,
}

impl RulesPage {
    /// Quantas regras a categoria `id` tem.
    pub(crate) fn count(&self, id: &str) -> usize {
        self.rules.iter().filter(|rule| rule.category == id).count()
    }
}

/// Lê a resposta de `GET /api/importacao/regras`.
#[must_use]
pub fn rules_of(tree: &Node) -> RulesPage {
    RulesPage {
        rules: tree
            .get("rules")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(|rule| Rule {
                id: text_of(Some(rule), "id"),
                prefix: text_of(Some(rule), "prefix"),
                category: text_of(Some(rule), "category"),
                path: text_of(Some(rule), "path"),
                uses: text_of(Some(rule), "uses"),
            })
            .collect(),
        categories: options_of(Some(tree), "categories"),
    }
}

/// As regras de uma categoria, por prefixo, sem distinguir caixa.
pub(crate) fn rules_in<'a>(page: &'a RulesPage, category: &str) -> Vec<&'a Rule> {
    let mut rules: Vec<&Rule> = page
        .rules
        .iter()
        .filter(|rule| rule.category == category)
        .collect();
    rules.sort_by_key(|rule| rule.prefix.to_lowercase());
    rules
}

#[cfg(test)]
mod tests {
    use super::*;
    use br_commons::lang::json;

    #[test]
    fn reads_the_rules_and_groups_them_by_category() {
        let tree = json::tree(
            r#"{"rules":[{"id":"r2","prefix":"uber","category":"c1","path":"Despesa › Transporte","uses":2},
                          {"id":"r1","prefix":"99POP","category":"c1","path":"Despesa › Transporte","uses":0},
                          {"id":"r3","prefix":"PADARIA","category":"c2","path":"Despesa › Padaria","uses":5}],
                "categories":[{"value":"c1","label":"Despesa › Transporte"},{"value":"c2","label":"Despesa › Padaria"},
                              {"value":"c3","label":"Despesa › Outros"}]}"#,
        )
        .ok()
        .flatten()
        .unwrap_or_default();
        let page = rules_of(&tree);
        assert_eq!(page.rules.len(), 3);
        assert_eq!(page.rules[2].uses, "5");
        assert_eq!(page.count("c1"), 2);
        assert_eq!(page.count("c3"), 0);
        let prefixes: Vec<&str> = rules_in(&page, "c1")
            .iter()
            .map(|rule| rule.prefix.as_str())
            .collect();
        assert_eq!(prefixes, ["99POP", "uber"]);
    }
}
