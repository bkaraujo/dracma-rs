//! A tela Orçamento (`/orcamento`): o orçamento do ano, por conta de receita e despesa e por mês (`budget.js` e
//! `budget-grid.js` da web).
//!
//! A grade é a árvore de receitas e despesas da Evolução, com um campo por mês nas contas sem subcontas; as contas-pai, o
//! resultado (receita menos despesa) e os totais do topo são somados aqui, a cada tecla. "Copiar realizado" põe em cada campo o
//! realizado do mesmo mês do ano anterior; "Limpar" esvazia; "Salvar" grava a grade inteira (`POST /api/orcamento`). Recusado,
//! os campos recusados ficam marcados, com o motivo na dica, e o motivo geral aparece acima da grade; nada do digitado se perde.

use crate::api::{Account, Api, ApiError, Freeze, Level, WriteError, text_of};
use crate::prefs;
use crate::screen::Screen;
use crate::shell::{Shell, action, scale};
use crate::tree;
use crate::ui::{B_MONTH, R_LABEL};
use br_commons::gui::gtk::{Align, Widget};
use br_commons::locale::Locale;
use br_commons::locale::formats::Formats;
use br_commons::money::{self, MonetaryAmount, Separators};
use br_commons::serializer::Node;
use br_commons::warn;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

/// Onde os grupos abertos da grade ficam guardados.
const OPEN_KEY: &str = "budget-open";
/// Meses do ano: as colunas da grade.
const MONTHS: usize = 12;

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

/// A lista `key` de `node` (vazia se faltar).
fn list<'a>(node: &'a Node, key: &str) -> &'a [Node] {
    node.get(key).and_then(Node::as_list).unwrap_or_default()
}

/// Lê `GET /api/orcamento?ano=`.
fn page_of(tree: &Node) -> Result<BudgetPage, ApiError> {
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

fn formats() -> Formats {
    Formats::new(Locale::PtBr)
}

/// O valor digitado num campo, em centavos; vazio ou fora de forma conta zero (o servidor é quem recusa).
fn read(text: &str) -> i128 {
    let text = text.trim();
    if text.is_empty() {
        return 0;
    }
    money::parse(text, &Separators::PT_BR).map_or(0, MonetaryAmount::minor)
}

/// Um valor da grade: traço quando zero, senão em reais (`R$ 1.234,56`).
fn shown(cents: i128) -> String {
    if cents == 0 {
        "—".to_owned()
    } else {
        formats().money(MonetaryAmount::cents(
            i64::try_from(cents).unwrap_or(i64::MAX),
        ))
    }
}

/// O valor que "Copiar realizado" põe num campo: sem moeda (`1.234,56`); zero deixa o campo vazio.
fn plain(cents: i128) -> String {
    if cents == 0 {
        return String::new();
    }
    let text = formats().money(MonetaryAmount::cents(
        i64::try_from(cents).unwrap_or(i64::MAX),
    ));
    text.trim_start_matches(|c: char| !c.is_ascii_digit() && c != '-')
        .to_owned()
}

/// Os totais de cada mês de cada linha: o dos campos nas folhas e a soma das filhas nas contas-pai (`budget.js`).
fn sums(rows: &[BudgetRow], value: impl Fn(usize, usize) -> i128) -> Vec<[i128; MONTHS]> {
    let index: HashMap<&str, usize> = rows
        .iter()
        .enumerate()
        .map(|(at, row)| (row.id.as_str(), at))
        .collect();
    let mut totals = vec![[0_i128; MONTHS]; rows.len()];
    // As filhas vêm depois da mãe: de baixo para cima, cada linha já tem o total quando chega à mãe.
    for at in (0..rows.len()).rev() {
        if !rows[at].branch {
            let cells = rows[at].cells.len();
            for (month, total) in totals[at].iter_mut().enumerate().take(cells) {
                *total = value(at, month);
            }
        }
        if let Some(&parent) = index.get(rows[at].parent.as_str()) {
            let child = totals[at];
            for (sum, add) in totals[parent].iter_mut().zip(child) {
                *sum += add;
            }
        }
    }
    totals
}

/// As raízes da grade: a primeira é a receita, a segunda a despesa.
fn roots(rows: &[BudgetRow]) -> Vec<usize> {
    rows.iter()
        .enumerate()
        .filter(|(_, row)| row.parent.is_empty())
        .map(|(at, _)| at)
        .collect()
}

/// A raiz de cada linha (para a cor: receita ou despesa).
fn root_of(rows: &[BudgetRow]) -> Vec<usize> {
    let index: HashMap<&str, usize> = rows
        .iter()
        .enumerate()
        .map(|(at, row)| (row.id.as_str(), at))
        .collect();
    let mut root = (0..rows.len()).collect::<Vec<_>>();
    for at in 0..rows.len() {
        if let Some(&parent) = index.get(rows[at].parent.as_str()) {
            root[at] = root[parent];
        }
    }
    root
}

fn as_account(row: &BudgetRow) -> Account {
    Account {
        id: row.id.clone(),
        parent: row.parent.clone(),
        depth: row.depth,
        name: row.label.clone(),
        label: row.label.clone(),
        branch: row.branch,
        kind: String::new(),
        inactive: false,
        group: false,
        editable: false,
        freeze: Freeze::None,
    }
}

/// Os widgets de uma linha desenhada.
struct RowView {
    row: Widget,
    toggle: Option<Widget>,
    /// Os campos (folha) ou os totais (conta-pai), um por mês.
    months: Vec<Widget>,
}

/// O estado da tela: o ano pedido, os grupos abertos e a grade desenhada.
#[derive(Default)]
pub struct BudgetView {
    /// O ano escolhido no filtro (`None`: o padrão do servidor).
    year: Option<i32>,
    open: Option<HashSet<String>>,
    page: Option<BudgetPage>,
    rows: Vec<RowView>,
    /// O resultado de cada mês, no rodapé.
    result: Vec<Widget>,
    /// Receitas, despesas, resultado orçados e o resultado realizado no ano anterior.
    summary: Vec<Widget>,
    /// O motivo geral de uma recusa, acima da grade.
    error: Option<Widget>,
    /// Preenchimento em massa (copiar, limpar): as somas esperam o fim.
    quiet: Cell<bool>,
}

/// Um total do topo: rótulo pequeno e o valor.
fn fact(label: &str, value: Widget) -> Widget {
    let card = Widget::vbox(2)
        .class("dr-card")
        .class("dr-plain")
        .class("dr-fact")
        .expand(true, false);
    card.append(
        Widget::label(label)
            .class("dr-muted")
            .class("dr-small")
            .left(),
    );
    card.append(value);
    card
}

/// Mostra `cents` num rótulo de soma, vermelho quando negativo (o sinal vem junto).
fn show(label: Widget, cents: i128) {
    label.set_text(&shown(cents));
    if cents < 0 {
        let _ = label.class("dr-neg");
    } else {
        label.remove_class("dr-neg");
    }
}

/// Uma célula de largura de mês, com o conteúdo à direita.
fn month_cell(child: Widget) -> Widget {
    let cell = Widget::hbox(0)
        .min_width(scale(B_MONTH))
        .expand(true, false);
    cell.append(child.halign(Align::End).expand(true, false));
    cell
}

impl Shell {
    /// Entrada na tela, F5 e troca de ano: lê o orçamento do ano escolhido.
    pub(crate) fn load_budget(&self) {
        self.actions.clear();
        self.entry_edit.borrow_mut().close();
        self.plain_head();
        self.title.set_text(Screen::Budget.label());
        self.body.clear();
        {
            let mut view = self.budget.borrow_mut();
            view.page = None;
            view.rows.clear();
            view.result.clear();
            view.summary.clear();
            view.error = None;
        }
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let path = match self.budget.borrow().year {
            Some(year) => format!("{}?ano={year}", Screen::Budget.path()),
            None => Screen::Budget.path().to_owned(),
        };
        let generation = self.generation.get();
        self.background(
            move |api: Api| api.get(&path).and_then(|tree| page_of(&tree)),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(page) => shell.draw_budget(page),
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.body.clear();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    fn draw_budget(&self, page: BudgetPage) {
        self.body.clear();
        // Como no extrato: a página fica parada; só a grade rola, entre o cabeçalho e o resultado.
        self.scroller.set_vertical_scroll(false);
        self.actions.clear();
        self.actions.append(self.budget_filters(&page));

        if self.budget.borrow().open.is_none() {
            let open = match prefs::read(OPEN_KEY) {
                Some(text) => text
                    .split(',')
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned)
                    .collect(),
                // Primeira vez: receita e despesa já abertas.
                None => page
                    .rows
                    .iter()
                    .filter(|row| row.parent.is_empty())
                    .map(|row| row.id.clone())
                    .collect(),
            };
            self.budget.borrow_mut().open = Some(open);
        }

        self.body.append(
            Widget::label(&format!(
                "Orçamento de {} por mês; nas contas-pai, a soma das filhas. Referência: realizado em {}.",
                page.year, page.previous
            ))
            .class("dr-muted")
            .left()
            .wrap(),
        );
        let error = Widget::label("").class("dr-error").left().wrap();
        error.set_visible(false);
        self.body.append(error);

        let facts = Widget::hbox(12);
        let summary: Vec<Widget> = (0..4)
            .map(|_| Widget::label("—").class("dr-amount").halign(Align::Start))
            .collect();
        facts.append(fact("Receitas orçadas", summary[0]));
        facts.append(fact("Despesas orçadas", summary[1]));
        facts.append(fact("Resultado", summary[2]));
        facts.append(
            fact(
                &format!("Resultado realizado {}", page.previous),
                summary[3],
            )
            .class("dr-budget-ref"),
        );
        self.body.append(facts);

        let card = Widget::vbox(0)
            .class("dr-card")
            .class("dr-tree")
            .expand(true, true);
        let head = Widget::hbox(8).class("dr-line-head");
        head.append(
            Widget::label("CONTA")
                .left()
                .min_width(scale(R_LABEL))
                .expand(true, false),
        );
        for month in &page.months {
            head.append(month_cell(Widget::label(&month.to_uppercase())));
        }
        card.append(head);

        let grid = Widget::vbox(0);
        let root = root_of(&page.rows);
        let income = roots(&page.rows).first().copied();
        let rows: Vec<RowView> = page
            .rows
            .iter()
            .enumerate()
            .map(|(at, data)| {
                let view = self.budget_row(data, Some(root[at]) == income);
                grid.append(view.row);
                view
            })
            .collect();
        card.append(Widget::scrolled(grid).expand(true, true));

        let foot = Widget::hbox(8)
            .class("dr-rrow")
            .class("dr-budget-row")
            .class("dr-report-total");
        foot.append(
            Widget::label("RESULTADO")
                .class("dr-group")
                .left()
                .min_width(scale(R_LABEL))
                .expand(true, false),
        );
        let result: Vec<Widget> = (0..MONTHS)
            .map(|_| {
                let label = Widget::label("—").class("dr-amount");
                foot.append(month_cell(label));
                label
            })
            .collect();
        card.append(foot);
        self.body.append(card);

        {
            let mut view = self.budget.borrow_mut();
            view.year = Some(page.year);
            view.page = Some(page);
            view.rows = rows;
            view.result = result;
            view.summary = summary;
            view.error = Some(error);
        }
        self.apply_budget_tree();
        self.recalculate_budget();
    }

    /// O ano e os botões, à direita do título: mudar o ano lê o orçamento dele (o que não foi salvo se perde, como na web).
    fn budget_filters(&self, page: &BudgetPage) -> Widget {
        let bar = Widget::hbox(8).valign(Align::End);
        let years: Vec<String> = page.years.iter().map(i32::to_string).collect();
        let year = Widget::dropdown(&years);
        year.set_selected(page.years.iter().position(|y| *y == page.year).unwrap_or(0));
        let list = page.years.clone();
        let me = self.me.clone();
        year.on_selected(move || {
            let Some(shell) = me.upgrade() else { return };
            let chosen = year.selected().and_then(|at| list.get(at)).copied();
            if chosen.is_some() && chosen != shell.budget.borrow().year {
                shell.budget.borrow_mut().year = chosen;
                shell.load_budget();
            }
        });
        let column = Widget::vbox(4);
        column.append(
            Widget::label("ANO")
                .class("dr-field-label")
                .class("dr-small"),
        );
        column.append(year);
        bar.append(column);
        bar.append(
            action(
                &self.me,
                &format!("Copiar realizado de {}", page.previous),
                |shell| shell.fill_budget(true),
            )
            .class("dr-secondary")
            .tooltip("Põe em cada campo o realizado no mesmo mês do ano anterior"),
        );
        bar.append(
            action(&self.me, "Limpar", |shell| shell.fill_budget(false))
                .class("dr-secondary")
                .tooltip("Esvazia todos os campos (só grava ao salvar)"),
        );
        bar.append(action(&self.me, "Salvar", |shell| shell.save_budget()).class("dr-primary"));
        bar
    }

    /// Uma linha: o nome na árvore e, por mês, o campo (folha) ou a soma das filhas (conta-pai).
    fn budget_row(&self, data: &BudgetRow, income: bool) -> RowView {
        let row = Widget::hbox(8)
            .class("dr-account")
            .class("dr-rrow")
            .class("dr-budget-row")
            .class(if income {
                "dr-r-income"
            } else {
                "dr-r-expense"
            });
        let name = Widget::hbox(0)
            .min_width(scale(R_LABEL))
            .expand(true, false);
        name.append(Widget::label("").min_width(i32::try_from(data.depth * 18).unwrap_or(0)));
        let toggle = data.branch.then(|| {
            let id = data.id.clone();
            action(&self.me, "▸", move |shell| shell.toggle_budget_row(&id))
                .flat()
                .class("dr-toggle")
                .tooltip(&format!("Abrir ou fechar {}", data.label))
        });
        match toggle {
            Some(toggle) => name.append(toggle),
            None => name.append(Widget::label("").min_width(26)),
        }
        let label = Widget::label(&data.label).left().expand(true, false);
        name.append(if data.branch {
            label.class("dr-group")
        } else {
            label
        });
        row.append(name);
        let months = if data.branch {
            (0..MONTHS)
                .map(|_| {
                    let sum = Widget::label("—").class("dr-amount");
                    row.append(month_cell(sum));
                    sum
                })
                .collect()
        } else {
            data.cells
                .iter()
                .map(|cell| {
                    let entry = Widget::entry("0,00")
                        .class("dr-budget-cell")
                        .align_text(1.0)
                        .chars(5);
                    entry.set_entry_text(&cell.value);
                    let me = self.me.clone();
                    entry.on_changed(move || {
                        if let Some(shell) = me.upgrade()
                            && !shell.budget.borrow().quiet.get()
                        {
                            shell.recalculate_budget();
                        }
                    });
                    let cell = Widget::hbox(0)
                        .min_width(scale(B_MONTH))
                        .expand(true, false);
                    cell.append(entry.expand(true, false));
                    row.append(cell);
                    entry
                })
                .collect()
        };
        RowView {
            row,
            toggle,
            months,
        }
    }

    /// Mostra só as linhas cujos grupos acima estão abertos.
    fn apply_budget_tree(&self) {
        let view = self.budget.borrow();
        let Some(page) = &view.page else { return };
        let accounts: Vec<Account> = page.rows.iter().map(as_account).collect();
        let open = view.open.clone().unwrap_or_default();
        let shown = tree::visibility(&accounts, &open, "");
        for ((row, data), visible) in view.rows.iter().zip(&page.rows).zip(&shown) {
            row.row.set_visible(*visible);
            if let Some(toggle) = row.toggle {
                toggle.set_label(if open.contains(&data.id) {
                    "▾"
                } else {
                    "▸"
                });
            }
        }
    }

    fn toggle_budget_row(&self, id: &str) {
        {
            let mut view = self.budget.borrow_mut();
            let open = view.open.get_or_insert_with(HashSet::new);
            if !open.remove(id) {
                open.insert(id.to_owned());
            }
            let mut ids: Vec<&str> = open.iter().map(String::as_str).collect();
            ids.sort_unstable();
            prefs::write(OPEN_KEY, &ids.join(","));
        }
        self.apply_budget_tree();
    }

    /// As somas das contas-pai, o resultado de cada mês e os totais do topo, a partir do que está digitado.
    fn recalculate_budget(&self) {
        let view = self.budget.borrow();
        let Some(page) = &view.page else { return };
        let budgeted = sums(&page.rows, |at, month| {
            view.rows[at]
                .months
                .get(month)
                .map_or(0, |entry| read(&entry.entry_text()))
        });
        let realized = sums(&page.rows, |at, month| {
            page.rows[at]
                .cells
                .get(month)
                .map_or(0, |cell| cell.reference)
        });
        for (row, totals) in view.rows.iter().zip(&budgeted) {
            for (label, cents) in row.months.iter().zip(totals) {
                if row.toggle.is_some() {
                    show(*label, *cents);
                }
            }
        }
        let roots = roots(&page.rows);
        let zero = [0_i128; MONTHS];
        let pick =
            |totals: &[[i128; MONTHS]], at: Option<&usize>| at.map_or(zero, |&at| totals[at]);
        let (income, expense) = (
            pick(&budgeted, roots.first()),
            pick(&budgeted, roots.get(1)),
        );
        let mut result_total = 0;
        for (month, label) in view.result.iter().enumerate() {
            let result = income[month] - expense[month];
            result_total += result;
            show(*label, result);
        }
        let realized_result = pick(&realized, roots.first()).iter().sum::<i128>()
            - pick(&realized, roots.get(1)).iter().sum::<i128>();
        if let [income_label, expense_label, result_label, reference_label] = view.summary[..] {
            show(income_label, income.iter().sum());
            show(expense_label, expense.iter().sum());
            show(result_label, result_total);
            show(reference_label, realized_result);
        }
    }

    /// "Copiar realizado" (`copy`) ou "Limpar": preenche todos os campos e soma uma vez só, no fim.
    fn fill_budget(&self, copy: bool) {
        let fields: Vec<(Widget, String)> = {
            let view = self.budget.borrow();
            let Some(page) = &view.page else { return };
            view.rows
                .iter()
                .zip(&page.rows)
                .filter(|(_, data)| !data.branch)
                .flat_map(|(row, data)| {
                    row.months.iter().zip(&data.cells).map(|(entry, cell)| {
                        (
                            *entry,
                            if copy {
                                plain(cell.reference)
                            } else {
                                String::new()
                            },
                        )
                    })
                })
                .collect()
        };
        self.budget.borrow().quiet.set(true);
        for (entry, text) in fields {
            entry.set_entry_text(&text);
        }
        self.budget.borrow().quiet.set(false);
        self.recalculate_budget();
    }

    /// Grava a grade inteira; recusada, marca os campos e mostra o motivo geral acima da grade.
    fn save_budget(&self) {
        if self.busy.get() {
            return;
        }
        let fields: Vec<(String, String)> = {
            let view = self.budget.borrow();
            let Some(page) = &view.page else { return };
            let mut fields = vec![("ano".to_owned(), page.year.to_string())];
            for (row, data) in view.rows.iter().zip(&page.rows) {
                for (entry, cell) in row.months.iter().zip(&data.cells) {
                    fields.push((cell.name.clone(), entry.entry_text()));
                }
            }
            fields
        };
        self.busy.set(true);
        let generation = self.generation.get();
        self.background(
            move |api: Api| {
                let pairs: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect();
                api.post(Screen::Budget.path(), &pairs)
            },
            move |shell, result| {
                shell.busy.set(false);
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(written) => {
                        shell.mark_budget(&HashMap::new());
                        shell.toast(written.notice.level, &written.notice.text);
                    }
                    Err(WriteError::Refused(errors)) => shell.mark_budget(&errors),
                    Err(WriteError::Failed(error)) => {
                        warn!("falha na API: {error}");
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
    }

    /// Marca os campos recusados (o motivo na dica) e mostra o motivo geral; sem erros, limpa as marcas.
    fn mark_budget(&self, errors: &HashMap<String, String>) {
        let view = self.budget.borrow();
        let Some(page) = &view.page else { return };
        for (row, data) in view.rows.iter().zip(&page.rows) {
            for (entry, cell) in row.months.iter().zip(&data.cells) {
                match errors.get(&cell.name) {
                    Some(reason) => {
                        let _ = entry.class("dr-invalid").tooltip(reason);
                    }
                    None => {
                        entry.remove_class("dr-invalid");
                        let _ = entry.tooltip("");
                    }
                }
            }
        }
        if let Some(error) = view.error {
            let general = errors.get("").cloned().unwrap_or_default();
            error.set_text(&general);
            error.set_visible(!general.is_empty());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, parent: &str, branch: bool, values: &[&str]) -> BudgetRow {
        BudgetRow {
            id: id.to_owned(),
            parent: parent.to_owned(),
            depth: 0,
            label: id.to_owned(),
            branch,
            cells: values
                .iter()
                .map(|value| BudgetCell {
                    name: String::new(),
                    value: (*value).to_owned(),
                    reference: 0,
                })
                .collect(),
        }
    }

    #[test]
    fn reads_what_the_user_types() {
        assert_eq!(read(""), 0);
        assert_eq!(read("1.234,56"), 123_456);
        assert_eq!(read("10"), 1000);
        assert_eq!(read("abc"), 0);
    }

    #[test]
    fn copies_without_the_currency() {
        assert_eq!(plain(123_456), "1.234,56");
        assert_eq!(plain(0), "");
        assert_eq!(shown(0), "—");
    }

    #[test]
    fn parents_sum_their_children() {
        let twelve = ["1,00"; MONTHS];
        let rows = vec![
            row("income", "", true, &[]),
            row("group", "income", true, &[]),
            row("a", "group", false, &twelve),
            row("b", "group", false, &twelve),
            row("expense", "", true, &[]),
            row("c", "expense", false, &twelve),
        ];
        let totals = sums(&rows, |at, month| read(&rows[at].cells[month].value));
        assert_eq!(totals[0], [200; MONTHS]);
        assert_eq!(totals[1], [200; MONTHS]);
        assert_eq!(totals[4], [100; MONTHS]);
        assert_eq!(roots(&rows), vec![0, 4]);
        assert_eq!(root_of(&rows)[3], 0);
        assert_eq!(root_of(&rows)[5], 4);
    }
}
