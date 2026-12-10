//! As telas de relatório: Evolução (receitas e despesas por mês) e Patrimônio (saldos por mês), com a mesma grade em árvore.
//!
//! Cada valor com endereço abre uma janela, só de leitura, com o que o compõe: as transações (evolução) ou os movimentos
//! (patrimônio). Os filtros (ano, mês inicial e quantos meses) valem por tela e recarregam o relatório.

use crate::client::{Account, Cell, Drill, Freeze, Level, Report, ReportRow};
use crate::prefs;
use crate::screen::Screen;
use crate::shell::{Shell, action, scale};
use crate::tree;
use crate::ui;
use crate::ui::{R_AVERAGE, R_LABEL, R_MONTH, R_TOTAL};
use br_commons::gui::gtk::{Align, Widget};
use br_commons::warn;
use std::collections::HashSet;
use std::rc::Rc;

/// Onde a lista de grupos abertos dos relatórios é guardada.
/// Cada relatório guarda os seus grupos abertos (as contas de um não são as do outro).
fn open_key(screen: Screen) -> &'static str {
    if screen == Screen::Evolution {
        "screen.evolution.open"
    } else {
        "screen.net-worth.open"
    }
}

/// A chave de `field` (`period`, `length`) nas preferências do relatório de `screen`.
fn query_key(screen: Screen, field: &str) -> String {
    let group = if screen == Screen::Evolution {
        "evolution"
    } else {
        "net-worth"
    };
    format!("screen.{group}.{field}")
}

/// O período (`aaaa-mm`) e a quantidade de meses guardados do relatório, se houver.
fn saved_query(screen: Screen) -> Option<Query> {
    let period = prefs::read(&query_key(screen, "period"))?;
    let (year, month) = period.split_once('-')?;
    let (year, month) = (year.parse::<i32>().ok()?, month.parse::<i32>().ok()?);
    let span = prefs::read(&query_key(screen, "length"))?
        .parse::<i32>()
        .ok()?;
    ((1..=12).contains(&month) && span > 0).then_some(Query {
        set: true,
        year,
        month,
        span,
        planned: false,
    })
}

/// Guarda o período e a quantidade de meses escolhidos.
fn save_query(screen: Screen, query: &Query) {
    prefs::write(
        &query_key(screen, "period"),
        &format!("{}-{:02}", query.year, query.month),
    );
    prefs::write(&query_key(screen, "length"), &query.span.to_string());
}

/// O recorte escolhido de um relatório; `set` é falso até o servidor dizer o padrão dele.
#[derive(Clone, Copy, Default)]
struct Query {
    set: bool,
    year: i32,
    month: i32,
    span: i32,
    planned: bool,
}

struct RowView {
    account: Account,
    row: Widget,
    toggle: Option<Widget>,
}

/// O estado das telas de relatório: o recorte de cada uma, os grupos abertos e as linhas desenhadas.
#[derive(Default)]
pub struct ReportsView {
    evolution: Query,
    net_worth: Query,
    open: HashSet<String>,
    /// De qual tela são os grupos abertos de `open`.
    open_for: Option<Screen>,
    rows: Vec<RowView>,
    /// O primeiro endereço de janela da grade (usado pelas capturas de tela).
    first_href: Option<String>,
    /// O endereço da janela de detalhamento aberta agora (some quando ela fecha ou é trocada).
    pub(crate) drill: Option<String>,
    /// A janela de onde o lançamento aberto veio: "Voltar" recarrega o relatório e a reabre.
    pub(crate) return_drill: Option<String>,
}

fn load_open(screen: Screen) -> HashSet<String> {
    prefs::read(open_key(screen))
        .unwrap_or_default()
        .split(',')
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

fn save_open(screen: Screen, open: &HashSet<String>) {
    let mut ids: Vec<&str> = open.iter().map(String::as_str).collect();
    ids.sort_unstable();
    prefs::write(open_key(screen), &ids.join(","));
}

fn as_account(row: &ReportRow) -> Account {
    Account {
        id: row.id.clone(),
        parent: row.parent.clone(),
        depth: row.depth,
        name: row.label.clone(),
        label: row.label.clone(),
        branch: row.branch,
        kind: row.kind.clone(),
        inactive: false,
        group: false,
        editable: false,
        freeze: Freeze::None,
    }
}

/// A cor de um valor: a marca `better`/`worse` do servidor (patrimônio); sem marca, a cor do texto.
fn tone(cell: &Cell) -> &'static str {
    if cell.mark.contains("worse") {
        "dr-neg"
    } else if cell.mark.contains("better") {
        "dr-pos"
    } else {
        "dr-plain-amount"
    }
}

/// O conteúdo de uma célula: o valor (traço se zero) e, embaixo, a participação na receita.
fn cell_content(cell: &Cell) -> Widget {
    let column = Widget::vbox(0).halign(Align::End);
    if cell.text.is_empty() {
        column.append(Widget::label("—").class("dr-muted").halign(Align::End));
    } else {
        column.append(
            Widget::label(&cell.text)
                .class("dr-amount")
                .class("dr-rtext")
                .class(tone(cell))
                .halign(Align::End),
        );
    }
    if !cell.share.is_empty() {
        column.append(
            Widget::label(&cell.share)
                .class("dr-muted")
                .class("dr-small")
                .class("dr-rshare")
                .halign(Align::End),
        );
    }
    column
}

/// Um cabeçalho de coluna de números: largura fixa, texto à direita.
fn end_cell(text: &str, width: i32) -> Widget {
    let cell = Widget::hbox(0)
        .min_width(scale(width))
        .expand(width == R_MONTH, false);
    cell.append(Widget::label(text).halign(Align::End).expand(true, false));
    cell
}

impl Shell {
    fn query(&self, screen: Screen) -> Query {
        let view = self.reports.borrow();
        if screen == Screen::Evolution {
            view.evolution
        } else {
            view.net_worth
        }
    }

    fn set_query(&self, screen: Screen, query: Query) {
        let mut view = self.reports.borrow_mut();
        if screen == Screen::Evolution {
            view.evolution = query;
        } else {
            view.net_worth = query;
        }
    }

    /// Entrada na tela, F5 e troca de filtro: lê o relatório com o recorte escolhido (ou o padrão do servidor).
    pub(crate) fn load_report(&self) {
        let screen = self.screen.get();
        if !self.query(screen).set {
            // Primeira leitura da sessão: o recorte da sessão anterior, se foi guardado.
            if let Some(query) = saved_query(screen) {
                self.set_query(screen, query);
            }
        }
        self.actions.clear();
        self.entry_edit.borrow_mut().close();
        self.plain_head();
        self.title.set_text(screen.label());
        self.body.clear();
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let query = self.query(screen);
        let mut path = screen.path().to_owned();
        if query.set {
            path = format!(
                "{path}?ano={}&mes={}&meses={}",
                query.year, query.month, query.span
            );
            if query.planned {
                path.push_str("&planejados=1");
            }
        }
        let generation = self.generation.get();
        self.background(
            move |api| api.report(&path),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(report) => shell.draw_report(screen, &report),
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.body.clear();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    fn draw_report(&self, screen: Screen, report: &Report) {
        self.set_query(
            screen,
            Query {
                set: true,
                year: report.filters.year,
                month: report.filters.month,
                span: report.filters.span,
                planned: self.query(screen).planned,
            },
        );
        self.body.clear();
        self.scroller.set_vertical_scroll(false);
        if self.reports.borrow().open_for != Some(screen) {
            let mut open = load_open(screen);
            if prefs::read(open_key(screen)).is_none() {
                // Primeira vez: as raízes (Receita e Despesa, Ativo e Passivo) já abertas.
                open = report
                    .rows
                    .iter()
                    .filter(|row| row.depth == 0)
                    .map(|row| row.id.clone())
                    .collect();
                save_open(screen, &open);
            }
            let mut view = self.reports.borrow_mut();
            view.open = open;
            view.open_for = Some(screen);
        }
        self.body.append(
            Widget::label(&report.caption)
                .class("dr-muted")
                .left()
                .wrap(),
        );
        self.actions.clear();
        self.actions.append(self.report_filters(screen, report));

        let grid = Widget::vbox(0).class("dr-card").class("dr-tree");
        grid.append(self.report_head(screen, report));
        if !report.total.is_empty() {
            grid.append(self.net_worth_total(report));
        }
        let rows: Vec<RowView> = report
            .rows
            .iter()
            .map(|data| {
                let (row, toggle) = self.report_row(screen, data);
                grid.append(row);
                RowView {
                    account: as_account(data),
                    row,
                    toggle,
                }
            })
            .collect();
        {
            let mut view = self.reports.borrow_mut();
            view.rows = rows;
            view.first_href = report
                .rows
                .iter()
                .flat_map(|row| row.cells.iter())
                .find(|cell| !cell.href.is_empty() && !cell.text.is_empty())
                .map(|cell| cell.href.clone());
        }
        self.body
            .append(Widget::scrolled_grid(grid).expand(true, true));
        self.apply_report_tree();
        if std::env::var("DRACMA_SNAPSHOT_STEP").is_ok_and(|step| step.ends_with("-drill")) {
            self.snapshot_drill();
        }
    }

    /// Ano, mês inicial, quantos meses e (na evolução) os planejados: mudar qualquer um lê o relatório de novo.
    fn report_filters(&self, screen: Screen, report: &Report) -> Widget {
        let filters = &report.filters;
        let bar = Widget::hbox(12).valign(Align::Center);
        let years: Vec<String> = filters.years.iter().map(i32::to_string).collect();
        let spans: Vec<String> = filters.spans.iter().map(i32::to_string).collect();
        let year = Widget::dropdown(&years);
        year.set_selected(
            filters
                .years
                .iter()
                .position(|y| *y == filters.year)
                .unwrap_or(0),
        );
        let month = Widget::dropdown(&filters.month_names);
        month.set_selected(usize::try_from(filters.month - 1).unwrap_or(0));
        let span = Widget::dropdown(&spans);
        span.set_selected(
            filters
                .spans
                .iter()
                .position(|s| *s == filters.span)
                .unwrap_or(0),
        );
        let planned = (screen == Screen::Evolution).then(|| {
            let me = self.me.clone();
            Widget::check(
                "Considerar planejados",
                self.query(screen).planned,
                move || {
                    if let Some(shell) = me.upgrade() {
                        shell.refilter(screen);
                    }
                },
            )
        });

        let (years_list, spans_list) = (filters.years.clone(), filters.spans.clone());
        let me = self.me.clone();
        let apply: Rc<dyn Fn()> = Rc::new(move || {
            let Some(shell) = me.upgrade() else { return };
            let pick =
                |widget: Widget, list: &[i32]| widget.selected().and_then(|i| list.get(i)).copied();
            let mut query = shell.query(screen);
            query.year = pick(year, &years_list).unwrap_or(query.year);
            query.month = month
                .selected()
                .and_then(|i| i32::try_from(i + 1).ok())
                .unwrap_or(query.month);
            query.span = pick(span, &spans_list).unwrap_or(query.span);
            shell.set_query(screen, query);
            save_query(screen, &query);
            shell.load_report();
        });
        for (label, control) in [("ANO", year), ("MÊS", month), ("MESES", span)] {
            let column = Widget::vbox(4);
            column.append(
                Widget::label(label)
                    .class("dr-field-label")
                    .class("dr-small"),
            );
            column.append(control);
            let apply = Rc::clone(&apply);
            control.on_selected(move || apply());
            bar.append(column);
        }
        if let Some(check) = planned {
            bar.append(check.valign(Align::End));
        }
        bar
    }

    /// O "Considerar planejados" mudou: guarda e lê de novo.
    fn refilter(&self, screen: Screen) {
        // O servidor responde ao `planejados=1`; o estado do botão vem da resposta anterior, então inverte.
        let mut query = self.query(screen);
        query.planned = !query.planned;
        self.set_query(screen, query);
        self.load_report();
    }

    fn report_head(&self, screen: Screen, report: &Report) -> Widget {
        let head = Widget::hbox(8).class("dr-line-head");
        head.append(
            Widget::label("CONTA")
                .left()
                .min_width(scale(R_LABEL))
                .expand(true, false),
        );
        for month in &report.months {
            head.append(end_cell(&month.to_uppercase(), R_MONTH));
        }
        let total = if screen == Screen::Evolution {
            "TOTAL"
        } else {
            "VARIAÇÃO"
        };
        head.append(end_cell(total, R_TOTAL));
        if screen == Screen::Evolution {
            head.append(end_cell("MÉDIA", R_AVERAGE));
        }
        head
    }

    /// A linha do patrimônio: o saldo do conjunto em cada mês e a variação no período.
    fn net_worth_total(&self, report: &Report) -> Widget {
        let row = Widget::hbox(8)
            .class("dr-account")
            .class("dr-rrow")
            .class("dr-report-total");
        row.append(
            Widget::label("PATRIMÔNIO LÍQUIDO")
                .left()
                .class("dr-group")
                .min_width(scale(R_LABEL))
                .expand(true, false),
        );
        for cell in &report.total {
            row.append(
                cell_content(cell)
                    .min_width(scale(R_MONTH))
                    .expand(true, false),
            );
        }
        if let Some(change) = &report.change {
            row.append(cell_content(change).min_width(scale(R_TOTAL)));
        }
        row
    }

    /// Uma célula: se tem endereço, é um botão que abre a janela do que a compõe.
    fn report_cell(&self, cell: &Cell, width: i32) -> Widget {
        if cell.href.is_empty() || cell.text.is_empty() {
            return cell_content(cell)
                .min_width(width)
                .expand(width == scale(R_MONTH), false);
        }
        let (me, href) = (self.me.clone(), cell.href.clone());
        Widget::button_with(cell_content(cell), move || {
            if let Some(shell) = me.upgrade() {
                shell.open_drill(&href);
            }
        })
        .flat()
        .class("dr-rcell")
        .tooltip("Ver o que compõe este valor")
        .min_width(width)
        .expand(width == scale(R_MONTH), false)
    }

    fn report_row(&self, screen: Screen, data: &ReportRow) -> (Widget, Option<Widget>) {
        let row =
            Widget::hbox(8)
                .class("dr-account")
                .class("dr-rrow")
                .class(if data.kind == "expense" {
                    "dr-r-expense"
                } else {
                    "dr-r-income"
                });
        let name = Widget::hbox(0).min_width(scale(R_LABEL));
        name.append(Widget::label("").min_width(i32::try_from(data.depth * 18).unwrap_or(0)));
        let id = data.id.clone();
        let toggle = ui::expander(
            row,
            name,
            data.branch,
            &data.label,
            ui::on_shell(&self.me, move |shell| {
                shell.toggle_report_row(&id);
            }),
        );
        name.append(Widget::label(&data.label).left().expand(true, false));
        row.append(name);
        for cell in &data.cells {
            row.append(self.report_cell(cell, scale(R_MONTH)));
        }
        row.append(self.report_cell(&data.total, scale(R_TOTAL)));
        if screen == Screen::Evolution
            && let Some(average) = &data.average
        {
            row.append(cell_content(average).min_width(scale(R_AVERAGE)));
        }
        (row, toggle)
    }

    fn apply_report_tree(&self) {
        let view = self.reports.borrow();
        let accounts: Vec<Account> = view.rows.iter().map(|r| r.account.clone()).collect();
        let shown = tree::visibility(&accounts, &view.open, "");
        for (row, visible) in view.rows.iter().zip(&shown) {
            row.row.set_visible(*visible);
            if let Some(toggle) = row.toggle {
                ui::show_open(toggle, view.open.contains(&row.account.id));
            }
        }
    }

    fn toggle_report_row(&self, id: &str) {
        {
            let mut view = self.reports.borrow_mut();
            if !view.open.remove(id) {
                view.open.insert(id.to_owned());
            }
            save_open(self.screen.get(), &view.open);
        }
        self.apply_report_tree();
    }

    /// Para as capturas de tela: abre a janela do primeiro valor que tem uma.
    pub(crate) fn snapshot_drill(&self) {
        let href = self.reports.borrow().first_href.clone();
        if let Some(href) = href {
            self.open_drill(&href);
        }
    }

    /// Abre a janela do que compõe um valor.
    pub(crate) fn open_drill(&self, href: &str) {
        let href = href.to_owned();
        self.background(
            {
                let href = href.clone();
                move |api| api.drill(&href)
            },
            move |shell, result| match result {
                Ok(drill) => {
                    shell.show_drill(&drill);
                    shell.reports.borrow_mut().drill = Some(href);
                }
                Err(error) => {
                    warn!("falha na API: {error}");
                    shell.toast(Level::Error, &error.to_string());
                }
            },
        );
    }

    fn show_drill(&self, drill: &Drill) {
        // A janela cresce até 90% da janela do app, só se o conteúdo pedir.
        let (page_width, page_height) = self.scroller.size();
        let window = (
            if page_width > 0 {
                page_width + scale(250)
            } else {
                scale(1960)
            },
            if page_height > 0 {
                page_height + scale(140)
            } else {
                scale(1090)
            },
        );
        let (max_width, max_height) = (window.0 * 9 / 10, window.1 * 9 / 10);
        let wide = matches!(drill, Drill::Movements { .. });
        let card = Widget::vbox(12).min_width(scale(if wide { 1500 } else { 860 }).min(max_width));
        match drill {
            Drill::Entries {
                heading,
                items,
                total,
            } => {
                card.append(Widget::label(heading).class("dr-dialog-title"));
                let table = Widget::vbox(0).class("dr-card").class("dr-lines");
                let head = Widget::hbox(8).class("dr-line-head");
                head.append(Widget::label("DATA").left().min_width(scale(100)));
                head.append(Widget::label("DESCRIÇÃO").left().expand(true, false));
                head.append(end_cell("VALOR", 130));
                head.append(Widget::label("").min_width(scale(32)));
                table.append(head);
                for item in items {
                    let row = Widget::hbox(8).class("dr-line");
                    row.append(Widget::label(&item.day).left().min_width(scale(100)));
                    row.append(
                        Widget::label(&item.description)
                            .left()
                            .wrap()
                            .expand(true, false),
                    );
                    if !item.realized {
                        row.append(
                            Widget::label("Planejado")
                                .class("dr-chip")
                                .valign(Align::Center),
                        );
                    }
                    row.append(cell_content(&item.amount).min_width(scale(130)));
                    // A linha toda abre o lançamento (a lixeira tem o próprio clique); "Voltar" retorna a esta janela.
                    let (weak, open) = (self.me.clone(), item.id.clone());
                    row.on_press(move || {
                        if let Some(shell) = weak.upgrade() {
                            shell.open_entry(&open);
                        }
                    });
                    let _ = row.class("dr-clickable");
                    let id = item.id.clone();
                    row.append(
                        ui::trash_button(
                            &format!("Excluir lançamento \"{}\"", item.description),
                            ui::on_shell(&self.me, move |shell| shell.open_entry_deletion(&id)),
                        )
                        .valign(Align::Center),
                    );
                    table.append(row);
                }
                let foot = Widget::hbox(8).class("dr-line");
                foot.append(Widget::label("").min_width(scale(100)));
                foot.append(
                    Widget::label("TOTAL")
                        .class("dr-muted")
                        .class("dr-small")
                        .left()
                        .expand(true, false),
                );
                foot.append(cell_content(total).min_width(scale(130)));
                foot.append(Widget::label("").min_width(scale(32)));
                table.append(foot);
                let height = (130 + items.len() * 58).min(560);
                card.append(
                    Widget::scrolled_bar(table)
                        .min_height(scale(i32::try_from(height).unwrap_or(560))),
                );
            }
            Drill::Movements {
                heading,
                previous,
                captured,
                amortized,
                balance,
                lines,
                ..
            } => {
                card.append(Widget::label(heading).class("dr-dialog-title"));
                let facts = Widget::hbox(12);
                for (label, cell) in [
                    ("SALDO ANTERIOR", previous),
                    ("ENTRADAS", captured),
                    ("SAÍDAS", amortized),
                    ("SALDO FINAL", balance),
                ] {
                    let fact = Widget::vbox(2).expand(true, false);
                    fact.append(
                        Widget::label(label)
                            .class("dr-muted")
                            .class("dr-small")
                            .left(),
                    );
                    fact.append(cell_content(cell).halign(Align::Start));
                    facts.append(fact);
                }
                card.append(facts);
                let table = crate::views::statement::lines_table(
                    &self.me,
                    lines,
                    "Nenhum movimento no período.",
                );
                // Cabeçalho, saldos e botão ocupam ~230 px; cada linha, ~66.
                let wanted = scale(i32::try_from(80 + lines.len() * 66).unwrap_or(i32::MAX));
                card.append(
                    Widget::scrolled_bar(table).min_height(wanted.min(max_height - scale(230))),
                );
            }
        }
        let buttons = Widget::hbox(8).halign(Align::End);
        buttons
            .append(action(&self.me, "Fechar", |shell| shell.close_dialog()).class("dr-secondary"));
        card.append(buttons);
        self.replace_dialog(card, None);
        // Janela só de leitura: Esc fecha sem perder nada.
        self.cancel_on_escape();
    }
}
