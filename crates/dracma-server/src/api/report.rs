//! Os relatórios (`ReportApi.java`): `GET /api/evolucao` e `GET /api/patrimonio`, cada um com os seus filtros, e as
//! janelas do que compõe cada valor, nos endereços que os valores carregam (`/api/evolucao/transacoes`,
//! `/api/patrimonio/movimentos`); um valor que não se lê mais é `gone`.

use super::budget::abbreviated;
use super::entry::projects::EntryProjects;
use super::lines::{Line, Lines};
use super::money::{self, Amount};
use super::tree::{self, AccountBranch};
use crate::l10n::string;
use br_commons::chrono::YearMonth;
use br_commons::json_record;
use br_commons::locale::{Formats, Locale};
use br_commons::money::MonetaryAmount;
use br_commons::protocol::http::Response;
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::{AccountUseCase, LedgerUseCase, NetWorthUseCase, ReportUseCase};
use dracma_accounting::domain::{
    Account, AccountingResult, EvolutionEntry, EvolutionReport, EvolutionRow, NetWorthReport,
    NetWorthRow, Transaction,
};
use std::collections::HashMap;
use std::sync::Arc;

/// As telas dos relatórios.
const EVOLUTION: &str = "/evolucao";
const NET_WORTH: &str = "/patrimonio";
/// Quantos meses um relatório mostra.
const SPANS: [i64; 4] = [6, 8, 12, 18];
const DEFAULT_SPAN: i64 = 12;
const YEAR: &str = "ano";
const MONTH: &str = "mes";
const SPAN: &str = "meses";
const PLANNED: &str = "planejados";
const CHECKED: &str = "1";
const ACCOUNT: &str = "conta";
const FROM: &str = "de";
const TO: &str = "ate";
const START: &str = "inicio";
/// O relatório mais longo: nenhum mês fica mais longe que isto do começo.
const LONGEST: i64 = 18;

/// As rotas dos relatórios.
#[derive(Clone)]
pub struct ReportApi {
    accounts: AccountUseCase,
    reports: ReportUseCase,
    net_worths: NetWorthUseCase,
    ledger: LedgerUseCase,
    projects: Arc<dyn EntryProjects>,
}

impl ReportApi {
    /// Sobre o plano, os relatórios, o livro e os projetos.
    pub fn new(
        accounts: AccountUseCase,
        reports: ReportUseCase,
        net_worths: NetWorthUseCase,
        ledger: LedgerUseCase,
        projects: Arc<dyn EntryProjects>,
    ) -> Self {
        Self {
            accounts,
            reports,
            net_worths,
            ledger,
            projects,
        }
    }
}

type Handler = fn(&ReportApi, &WebRequest<'_>) -> AccountingResult<Response>;

impl WebResource for ReportApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        let route = |path: String, handler: Handler| {
            let this = self.clone();
            super::get(&path, move |request| {
                handler(&this, request).unwrap_or_else(|error| super::failure(&error))
            })
        };
        vec![
            route(EVOLUTION.to_owned(), Self::evolution),
            route(format!("{EVOLUTION}/transacoes"), Self::entries),
            route(NET_WORTH.to_owned(), Self::net_worth),
            route(format!("{NET_WORTH}/movimentos"), Self::movements),
        ]
    }
}

/// Os filtros de um relatório: o primeiro mês, o número de meses, e o que cada campo oferece.
struct Filters {
    year: i64,
    month: i64,
    span: i64,
    years: Vec<i64>,
    spans: Vec<i64>,
    #[expect(non_snake_case, reason = "o nome do campo no JSON")]
    monthNames: Vec<String>,
}

impl Filters {
    fn of(months: &[YearMonth], years: &[i32]) -> Self {
        let first = months[0];
        let formats = Formats::new(Locale::current());
        Self {
            year: i64::from(first.year()),
            month: i64::from(first.month()),
            span: i64::try_from(months.len()).unwrap_or_default(),
            years: years.iter().map(|year| i64::from(*year)).collect(),
            spans: SPANS.to_vec(),
            monthNames: (1..=12)
                .map(|month| format!("{month:02} - {}", formats.month_name(month)))
                .collect(),
        }
    }
}

json_record!(Filters {
    year,
    month,
    span,
    years,
    spans,
    monthNames
});

/// Um valor de um relatório: o valor (nenhum, um traço); a parte da receita do mês (`12,5%`) ou vazio; `mark`, as classes
/// da célula; `href`, o endereço do que o compõe, ou vazio.
struct Figure {
    amount: Option<Amount>,
    share: String,
    mark: String,
    href: String,
}
json_record!(Figure {
    amount,
    share,
    mark,
    href
});

impl Figure {
    /// O valor sem sinal, ou um traço quando zero.
    fn shown(value: MonetaryAmount, mark: &str, href: &str) -> Self {
        Self {
            amount: (!value.is_zero()).then(|| Amount::of(value)),
            share: String::new(),
            mark: mark.to_owned(),
            href: href.to_owned(),
        }
    }
}

/// Uma linha de um relatório, como a árvore a lê; `kind`, a sua classe (`income` ou `expense`).
struct ReportRow {
    id: String,
    parent: String,
    depth: i64,
    name: String,
    label: String,
    branch: bool,
    kind: String,
    cells: Vec<Figure>,
    total: Figure,
    average: Option<Figure>,
}
json_record!(ReportRow {
    id,
    parent,
    depth,
    name,
    label,
    branch,
    kind,
    cells,
    total,
    average
});

impl ReportRow {
    fn of(
        branch: &AccountBranch,
        kind: &str,
        cells: Vec<Figure>,
        total: Figure,
        average: Option<Figure>,
    ) -> Self {
        let account = &branch.account;
        Self {
            id: account.id.clone(),
            parent: account
                .parent()
                .map(|parent| parent.id.clone())
                .unwrap_or_default(),
            depth: i64::try_from(branch.depth).unwrap_or_default(),
            name: account.name.clone(),
            label: tree::label(account),
            branch: branch.parent,
            kind: kind.to_owned(),
            cells,
            total,
            average,
        }
    }
}

fn this_month() -> YearMonth {
    br_commons::chrono::time::today().year_month()
}

fn caption(key: &str, months: &[YearMonth]) -> String {
    let formats = Formats::new(Locale::current());
    let first = formats.month_long(months[0]);
    let last = formats.month_long(months[months.len() - 1]);
    string(key, &[first.as_str().into(), last.as_str().into()])
}

fn abbreviations(months: &[YearMonth]) -> Vec<String> {
    months
        .iter()
        .map(|month| abbreviated(month.year(), month.month()))
        .collect()
}

fn parameter<'a>(request: &'a WebRequest<'_>, name: &str) -> &'a str {
    request.parameters().get(name).map_or("", String::as_str)
}

/// O inteiro de `name` entre `min` e `max`; senão `fallback`.
fn number(request: &WebRequest<'_>, name: &str, min: i64, max: i64, fallback: i64) -> i64 {
    parameter(request, name)
        .parse::<i64>()
        .ok()
        .filter(|value| (min..=max).contains(value))
        .unwrap_or(fallback)
}

/// O valor de `name` quando é uma das `offered`; senão `fallback`.
fn chosen(request: &WebRequest<'_>, name: &str, offered: &[i64], fallback: i64) -> i64 {
    let asked = parameter(request, name);
    offered
        .iter()
        .copied()
        .find(|option| option.to_string() == asked)
        .unwrap_or(fallback)
}

fn span(request: &WebRequest<'_>) -> usize {
    usize::try_from(chosen(request, SPAN, &SPANS, DEFAULT_SPAN)).unwrap_or(12)
}

/// Os anos oferecidos: os com dados, mais `current`.
fn years(existing: &[i32], current: i32) -> Vec<i32> {
    let mut years = existing.to_vec();
    years.push(current);
    years.sort_unstable();
    years.dedup();
    years
}

fn year_month(year: i64, month: i64) -> YearMonth {
    YearMonth::new(
        i32::try_from(year).unwrap_or_default(),
        u8::try_from(month).unwrap_or(1),
    )
    .unwrap_or_else(this_month)
}

fn verdict(gain: MonetaryAmount) -> &'static str {
    if gain.is_zero() {
        ""
    } else if gain.is_negative() {
        "worse"
    } else {
        "better"
    }
}

// --------------------------------------------------------------------------------------------------------- evolution

/// A evolução de receitas e despesas: o endereço dos filtros, que o cliente põe no histórico, e a grade.
struct Evolution {
    address: String,
    planned: bool,
    filters: Filters,
    caption: String,
    months: Vec<String>,
    rows: Vec<ReportRow>,
}
json_record!(Evolution {
    address,
    planned,
    filters,
    caption,
    months,
    rows
});

/// Um lançamento que compõe um valor da evolução.
struct EntryRow {
    id: String,
    day: String,
    description: String,
    realized: bool,
    amount: Amount,
}
json_record!(EntryRow {
    id,
    day,
    description,
    realized,
    amount
});

/// A janela de um valor da evolução: os lançamentos e o total, o próprio valor.
struct Entries {
    heading: String,
    entries: Vec<EntryRow>,
    total: Amount,
}
json_record!(Entries {
    heading,
    entries,
    total
});

/// O endereço da janela de `account` de `first` a `last`.
fn entries_path(account: &Account, first: YearMonth, last: YearMonth, planned: bool) -> String {
    let flag = if planned {
        format!("&{PLANNED}={CHECKED}")
    } else {
        String::new()
    };
    format!(
        "{EVOLUTION}/transacoes?{ACCOUNT}={}&{FROM}={first}&{TO}={last}{flag}",
        account.id
    )
}

/// `12,5%`; um traço sem base.
fn share(value: MonetaryAmount, base: MonetaryAmount) -> String {
    if !base.is_positive() {
        return "—".to_owned();
    }
    // décimos de ponto percentual, meio para longe do zero
    let numerator = value.minor() * 1000;
    let denominator = base.minor();
    let mut tenths = numerator / denominator;
    if (numerator % denominator).abs() * 2 >= denominator {
        tenths += numerator.signum();
    }
    let sign = if tenths < 0 { "-" } else { "" };
    format!("{sign}{},{}%", tenths.abs() / 10, tenths.abs() % 10)
}

impl ReportApi {
    fn evolution(&self, request: &WebRequest<'_>) -> AccountingResult<Response> {
        let today = this_month();
        let planned = parameter(request, PLANNED) == CHECKED;
        let asked = year_month(
            number(request, YEAR, 1, 9999, i64::from(today.year())),
            number(request, MONTH, 1, 12, 1),
        );
        let offered = years(&self.reports.years(planned)?, today.year());
        let first = if offered.contains(&asked.year()) {
            asked
        } else {
            year_month(i64::from(today.year()), i64::from(asked.month()))
        };
        let report = self.reports.evolution(first, span(request), planned)?;
        let tree = tree::of(&self.accounts)?;
        let rows = report
            .rows
            .iter()
            .filter_map(|row| {
                tree::find(&tree, &row.account.id)
                    .map(|branch| evolution_row(row, branch, &report, planned))
            })
            .collect();
        let address = format!(
            "{EVOLUTION}?{YEAR}={}&{MONTH}={}&{SPAN}={}{}",
            first.year(),
            first.month(),
            report.months.len(),
            if planned {
                format!("&{PLANNED}={CHECKED}")
            } else {
                String::new()
            }
        );
        Ok(super::ok(&Evolution {
            address,
            planned,
            filters: Filters::of(&report.months, &offered),
            caption: caption("forms.evolution.caption", &report.months),
            months: abbreviations(&report.months),
            rows,
        }))
    }

    fn entries(&self, request: &WebRequest<'_>) -> AccountingResult<Response> {
        let tree = tree::of(&self.accounts)?;
        let first = YearMonth::parse(parameter(request, FROM));
        let last = YearMonth::parse(parameter(request, TO));
        let branch = tree::find(&tree, parameter(request, ACCOUNT));
        let (Some(branch), Some(first), Some(last)) = (branch, first, last) else {
            return Ok(super::gone());
        };
        if last < first {
            return Ok(super::gone());
        }
        let planned = parameter(request, PLANNED) == CHECKED;
        let entries = self
            .reports
            .entries(&branch.account, first, last, planned)?;
        let total = entries
            .iter()
            .fold(MonetaryAmount::ZERO, |total, entry| total + entry.amount);
        Ok(super::ok(&Entries {
            heading: heading(&tree::label(&branch.account), first, last),
            entries: entries.iter().map(entry_row).collect(),
            total: Amount::of(total),
        }))
    }
}

fn entry_row(entry: &EvolutionEntry) -> EntryRow {
    EntryRow {
        id: entry.transaction.clone(),
        day: money::day(entry.date),
        description: entry.description.clone(),
        realized: entry.realized,
        amount: Amount::of(entry.amount),
    }
}

/// `name` e os meses de `first` a `last`, um quando são o mesmo.
fn heading(name: &str, first: YearMonth, last: YearMonth) -> String {
    let formats = Formats::new(Locale::current());
    if first == last {
        format!("{name} · {}", formats.month_long(first))
    } else {
        format!(
            "{name} · {} – {}",
            formats.month_long(first),
            formats.month_long(last)
        )
    }
}

fn evolution_row(
    row: &EvolutionRow,
    branch: &AccountBranch,
    report: &EvolutionReport,
    planned: bool,
) -> ReportRow {
    let account = &row.account;
    let figure = |value: MonetaryAmount, base: MonetaryAmount, href: String| {
        if value.is_zero() {
            Figure::shown(MonetaryAmount::ZERO, "", "")
        } else {
            Figure {
                amount: Some(Amount::of(value)),
                share: share(value, base),
                mark: String::new(),
                href,
            }
        }
    };
    let cells = report
        .months
        .iter()
        .enumerate()
        .map(|(index, month)| {
            figure(
                row.values[index],
                report.revenue[index],
                entries_path(account, *month, *month, planned),
            )
        })
        .collect();
    let total = figure(
        row.total(),
        report.total_revenue(),
        entries_path(
            account,
            report.months[0],
            report.months[report.months.len() - 1],
            planned,
        ),
    );
    let average = Figure::shown(row.average(report.elapsed), "", "");
    ReportRow::of(
        branch,
        if account.kind.revenue {
            "income"
        } else {
            "expense"
        },
        cells,
        total,
        Some(average),
    )
}

// ---------------------------------------------------------------------------------------------------------- net worth

/// O patrimônio: o total por mês e a variação, acima das linhas das contas.
struct NetWorth {
    filters: Filters,
    caption: String,
    months: Vec<String>,
    total: Vec<Figure>,
    change: Figure,
    rows: Vec<ReportRow>,
}
json_record!(NetWorth {
    filters,
    caption,
    months,
    total,
    change,
    rows
});

/// A janela de um valor do patrimônio: o saldo antes, o que entrou e saiu, o saldo ao fim e os lançamentos da conta.
struct Movements {
    heading: String,
    liability: bool,
    previous: Figure,
    captured: Figure,
    amortized: Figure,
    balance: Figure,
    lines: Vec<Line>,
}
json_record!(Movements {
    heading,
    liability,
    previous,
    captured,
    amortized,
    balance,
    lines
});

/// O que `row` ganhou de `before` a `after`: um ativo subindo, o que se deve baixando.
fn gain(row: &NetWorthRow, before: MonetaryAmount, after: MonetaryAmount) -> MonetaryAmount {
    if row.liability {
        before - after
    } else {
        after - before
    }
}

fn movements_path(account: &Account, start: YearMonth, from: usize, to: usize) -> String {
    format!(
        "{NET_WORTH}/movimentos?{ACCOUNT}={}&{START}={start}&{FROM}={from}&{TO}={to}",
        account.id
    )
}

impl ReportApi {
    fn net_worth(&self, request: &WebRequest<'_>) -> AccountingResult<Response> {
        let today = this_month();
        let span = span(request);
        let month = chosen(request, MONTH, &(1..=12).collect::<Vec<i64>>(), 1);
        let current = self
            .net_worths
            .net_worth(year_month(i64::from(today.year()), month), span)?;
        let offered = years(&current.years, today.year());
        let offered_numbers: Vec<i64> = offered.iter().map(|year| i64::from(*year)).collect();
        let year = chosen(request, YEAR, &offered_numbers, i64::from(today.year()));
        let report = if year == i64::from(today.year()) {
            current
        } else {
            self.net_worths.net_worth(year_month(year, month), span)?
        };
        let tree = tree::of(&self.accounts)?;
        let total = report
            .net_worth
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let before = if index == 0 {
                    report.previous_net_worth()
                } else {
                    report.net_worth[index - 1]
                };
                Figure::shown(*value, verdict(*value - before), "")
            })
            .collect();
        let change = report.net_worth[report.net_worth.len() - 1] - report.net_worth[0];
        let start = report.months[0];
        let rows = report
            .rows
            .iter()
            .filter_map(|row| {
                tree::find(&tree, &row.account.id).map(|branch| net_worth_row(row, branch, start))
            })
            .collect();
        Ok(super::ok(&NetWorth {
            filters: Filters::of(&report.months, &offered),
            caption: caption("forms.net_worth.caption", &report.months),
            months: abbreviations(&report.months),
            total,
            change: Figure {
                amount: Some(Amount::of(change)),
                share: String::new(),
                mark: format!("total {}", verdict(change)),
                href: String::new(),
            },
            rows,
        }))
    }

    fn movements(&self, request: &WebRequest<'_>) -> AccountingResult<Response> {
        let position = |name: &str| {
            let text = parameter(request, name);
            (0..LONGEST).find(|index| index.to_string() == text)
        };
        let (Some(from), Some(to)) = (position(FROM), position(TO)) else {
            return Ok(super::gone());
        };
        let Some(start) = YearMonth::parse(parameter(request, START)) else {
            return Ok(super::gone());
        };
        if to < from {
            return Ok(super::gone());
        }
        let report: NetWorthReport = self
            .net_worths
            .net_worth(start, usize::try_from(to + 1).unwrap_or(1))?;
        let id = parameter(request, ACCOUNT);
        let Some(row) = report.rows.iter().find(|row| row.account.id == id) else {
            return Ok(super::gone());
        };
        let (from, to) = (
            usize::try_from(from).unwrap_or_default(),
            usize::try_from(to).unwrap_or_default(),
        );
        let first = start.plus_months(i32::try_from(from).unwrap_or_default());
        let last = start.plus_months(i32::try_from(to).unwrap_or_default());
        let months = &row.months[from..=to];
        let previous = months[0].previous;
        let balance = months[months.len() - 1].balance;
        let sum = |pick: fn(&dracma_accounting::domain::NetWorthMonth) -> MonetaryAmount| {
            months
                .iter()
                .fold(MonetaryAmount::ZERO, |total, month| total + pick(month))
        };
        let mark = verdict(gain(row, previous, balance));

        let lines = self.net_worths.lines(&row.account, first, last)?;
        // uma transação é listada uma vez, pela sua primeira linha
        let mut by_transaction: HashMap<&str, &dracma_accounting::domain::NetWorthLine> =
            HashMap::new();
        let mut listed: Vec<&Transaction> = Vec::new();
        for line in &lines {
            if by_transaction.insert_if_absent(line.transaction.id.as_str(), line) {
                listed.push(&line.transaction);
            }
        }
        let tree = tree::of(&self.accounts)?;
        let owners = self.projects.owners(&listed)?;
        let value = |transaction: &Transaction| {
            by_transaction
                .get(transaction.id.as_str())
                .map_or(MonetaryAmount::ZERO, |line| line.value)
        };
        let counterparts = |transaction: &Transaction| {
            by_transaction
                .get(transaction.id.as_str())
                .map(|line| line.counterparts.clone())
                .unwrap_or_default()
        };
        let badge = |_: &Transaction| None;
        let realized = |_: &Transaction| true;
        let open = |_: &Transaction| false;
        let shown = Lines {
            tree: &tree,
            closed: self.ledger.closed_period()?,
            owners: &owners,
            value: &value,
            counterparts: &counterparts,
            badge: &badge,
            realized: &realized,
            open: &open,
        };
        Ok(super::ok(&Movements {
            heading: heading(&tree::label(&row.account), first, last),
            liability: row.liability,
            previous: Figure::shown(previous, "", ""),
            captured: Figure::shown(sum(|month| month.captured), "", ""),
            amortized: Figure::shown(sum(|month| month.amortized), "", ""),
            balance: Figure::shown(balance, mark, ""),
            lines: shown.of(&listed),
        }))
    }
}

/// Um mapa onde só a primeira chave fica.
trait InsertIfAbsent<'a, V> {
    fn insert_if_absent(&mut self, key: &'a str, value: V) -> bool;
}

impl<'a, V> InsertIfAbsent<'a, V> for HashMap<&'a str, V> {
    fn insert_if_absent(&mut self, key: &'a str, value: V) -> bool {
        match self.entry(key) {
            std::collections::hash_map::Entry::Occupied(_) => false,
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(value);
                true
            }
        }
    }
}

/// O saldo de cada mês, cada um abrindo os movimentos do mês; a variação abre os dos meses depois do primeiro.
fn net_worth_row(row: &NetWorthRow, branch: &AccountBranch, start: YearMonth) -> ReportRow {
    let account = &row.account;
    let cells = row
        .months
        .iter()
        .enumerate()
        .map(|(index, month)| {
            Figure::shown(
                month.balance,
                verdict(gain(row, month.previous, month.balance)),
                &movements_path(account, start, index, index),
            )
        })
        .collect();
    let first = row.months[0].balance;
    let last = row.months[row.months.len() - 1].balance;
    let mark = verdict(gain(row, first, last));
    let href = movements_path(account, start, 1, row.months.len() - 1);
    let change = row.change();
    let total = if row.liability {
        Figure {
            amount: Some(Amount::of(change)),
            share: String::new(),
            mark: format!("total owed-change {mark}"),
            href,
        }
    } else {
        Figure::shown(change, &format!("total {mark}"), &href)
    };
    ReportRow::of(
        branch,
        if row.liability { "expense" } else { "income" },
        cells,
        total,
        None,
    )
}

#[cfg(test)]
mod tests;
