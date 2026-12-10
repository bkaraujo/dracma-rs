//! O orçamento na API (`/api/orcamento`): a grade lida do servidor.

use super::*;
use br_commons::money::MonetaryAmount;
use br_commons::serializer::Node;

/// Um campo da grade, como a API o manda: o nome (`<conta>.<mês>`), o valor planejado e o realizado no ano anterior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetCell {
    pub name: String,
    pub value: String,
    /// O realizado no mesmo mês do ano anterior, em centavos.
    pub reference: i128,
}

/// Uma linha da grade (`GridRow`): os campos só nas folhas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetRow {
    pub id: String,
    pub parent: String,
    pub depth: usize,
    pub label: String,
    pub branch: bool,
    pub cells: Vec<BudgetCell>,
}

/// O orçamento de um ano (`BudgetPage`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetPage {
    pub year: i32,
    pub years: Vec<i32>,
    /// O ano de referência (o anterior).
    pub previous: String,
    pub months: Vec<String>,
    pub rows: Vec<BudgetRow>,
}

/// Lê `GET /api/orcamento?ano=`.
pub(crate) fn page_of(tree: &Node) -> Result<BudgetPage, ApiError> {
    let grid = tree
        .get("grid")
        .ok_or_else(|| ApiError::Malformed("sem grid".to_owned()))?;
    let rows = list(grid, "rows")
        .iter()
        .map(|row| BudgetRow {
            id: text_of(Some(row), "id"),
            parent: text_of(Some(row), "parent"),
            depth: text_of(Some(row), "depth").parse().unwrap_or(0),
            label: text_of(Some(row), "label"),
            branch: text_of(Some(row), "branch") == "true",
            cells: list(row, "cells")
                .iter()
                .map(|cell| BudgetCell {
                    name: text_of(Some(cell), "name"),
                    value: text_of(Some(cell), "value"),
                    reference: MonetaryAmount::of(&text_of(Some(cell), "reference"))
                        .map_or(0, MonetaryAmount::minor),
                })
                .collect(),
        })
        .collect();
    Ok(BudgetPage {
        year: text_of(Some(tree), "year").parse().unwrap_or(0),
        years: list(tree, "years")
            .iter()
            .filter_map(Node::scalar_text)
            .filter_map(|year| year.parse().ok())
            .collect(),
        previous: text_of(Some(tree), "previous"),
        months: list(grid, "months")
            .iter()
            .filter_map(Node::scalar_text)
            .collect(),
        rows,
    })
}
