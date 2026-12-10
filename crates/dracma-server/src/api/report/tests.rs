//! Os relatórios pela API (`ReportApiTest`, `ReportRulesApiTest`): a evolução e o patrimônio com os seus filtros, e as
//! janelas dos seus valores.

use super::{share, years};
use crate::context::Dracma;
use crate::testing::dracma;
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use br_commons::serializer::Node;
use br_commons::web::{Browser, Page, WebServer};
use dracma_accounting::app::TransactionCreateSpec;
use dracma_accounting::domain::{Account, TransactionNature, TransactionSplit};

struct Book {
    app: Dracma,
    server: WebServer,
    bank: Account,
    loan: Account,
    salary: Account,
    market: Account,
}

fn this_month() -> YearMonth {
    br_commons::chrono::time::today().year_month()
}

impl Book {
    fn new() -> Option<Self> {
        let app = dracma(crate::testing::database()?);
        let root = |code: &str| {
            app.accounts
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.kind.code == code)
                .unwrap()
        };
        let create = |code: &str, parent: &Account, name: &str| {
            let kind = app.accounts.kind(code).unwrap().clone();
            app.accounts.create(name, &kind, Some(parent)).unwrap()
        };
        let banks = create("ASSET", &root("ASSET"), "Contas Bancárias");
        let bank = create("BANK", &banks, "Banco");
        let debts = create("LIABILITY", &root("LIABILITY"), "Empréstimos");
        let loan = create("LIABILITY", &debts, "Cooperação");
        let work = create("INCOME", &root("INCOME"), "CLT");
        let salary = create("INCOME", &work, "Salário");
        let home = create("EXPENSE", &root("EXPENSE"), "Moradia");
        let market = create("EXPENSE", &home, "Supermercado");
        let server = app.server(0);
        Some(Self {
            app,
            server,
            bank,
            loan,
            salary,
            market,
        })
    }

    fn record(&self, from: &Account, to: &Account, cents: i64, on: Date, realized: bool) {
        let splits = vec![
            TransactionSplit::new(
                from.clone(),
                TransactionNature::Outgoing,
                MonetaryAmount::cents(cents),
            ),
            TransactionSplit::new(
                to.clone(),
                TransactionNature::Incoming,
                MonetaryAmount::cents(cents),
            ),
        ];
        let mut spec = TransactionCreateSpec::new("Lançamento", on, splits);
        spec.realized = realized;
        self.app.entries.transactions.create(spec).unwrap();
    }

    fn page(&self, path: &str) -> Page {
        Browser::new(&self.server)
            .header("Host", "localhost")
            .get(&format!("/api{path}"))
    }

    fn get(&self, path: &str) -> Node {
        let page = self.page(path);
        assert_eq!(page.code(), 200, "{}", page.text());
        br_commons::lang::json::tree(&page.text()).unwrap().unwrap()
    }
}

fn text<'a>(node: &'a Node, key: &str) -> &'a str {
    match node.get(key).unwrap_or_else(|| panic!("{key}: {node:?}")) {
        Node::Text(text) => text,
        other => panic!("{key}: {other:?}"),
    }
}

fn list<'a>(node: &'a Node, key: &str) -> &'a [Node] {
    node.get(key)
        .and_then(Node::as_list)
        .unwrap_or_else(|| panic!("{key}: {node:?}"))
}

fn row<'a>(report: &'a Node, name: &str) -> &'a Node {
    list(report, "rows")
        .iter()
        .find(|row| text(row, "name") == name)
        .unwrap_or_else(|| panic!("{name}"))
}

/// O valor de uma célula, ou nada para um traço.
fn amount(value: &Node) -> Option<String> {
    match value.get("amount") {
        Some(Node::Null) | None => None,
        Some(amount) => Some(text(amount, "value").to_owned()),
    }
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

#[test]
fn the_evolution_opens_at_january_with_the_share_of_the_income_and_a_dash_for_nothing() {
    let Some(book) = Book::new() else { return };
    let today = this_month().first_day();
    book.record(&book.salary, &book.bank, 10_000, today, true);
    book.record(&book.bank, &book.market, 2_500, today, true);
    book.record(&book.bank, &book.market, 1_000, today, false);

    let report = book.get("/evolucao");
    let filters = report.get("filters").unwrap();
    assert_eq!(
        filters.get("year").unwrap().scalar_text().unwrap(),
        this_month().year().to_string()
    );
    assert_eq!(filters.get("month").unwrap().scalar_text().unwrap(), "1");
    assert_eq!(filters.get("span").unwrap().scalar_text().unwrap(), "12");
    assert_eq!(
        list(filters, "monthNames")[0],
        Node::Text("01 - Janeiro".into())
    );
    assert_eq!(report.get("planned"), Some(&Node::Bool(false)));

    let index = usize::from(today.month()) - 1;
    let food = row(&report, "Supermercado");
    assert_eq!(text(food, "kind"), "expense");
    let cell = &list(food, "cells")[index];
    assert_eq!(amount(cell).as_deref(), Some("25.00"));
    assert_eq!(text(cell, "share"), "25,0%");
    assert!(
        text(cell, "href").starts_with(&format!("/evolucao/transacoes?conta={}", book.market.id))
    );
    assert!(amount(food.get("average").unwrap()).is_some());
    let rent = row(&report, "Moradia");
    assert_eq!(
        amount(&list(rent, "cells")[index]).as_deref(),
        Some("25.00")
    );

    let planned = book.get("/evolucao?planejados=1");
    assert_eq!(planned.get("planned"), Some(&Node::Bool(true)));
    assert_eq!(
        amount(&list(row(&planned, "Supermercado"), "cells")[index]).as_deref(),
        Some("35.00")
    );
    assert!(text(&planned, "address").ends_with("&planejados=1"));

    let wrong = book.get("/evolucao?ano=1900&mes=3&meses=6");
    assert_eq!(
        text(&wrong, "address"),
        format!("/evolucao?ano={}&mes=3&meses=6", this_month().year())
    );
}

#[test]
fn a_value_of_the_evolution_opens_its_transactions_and_one_that_cannot_be_read_is_gone() {
    let Some(book) = Book::new() else { return };
    let today = this_month().first_day();
    book.record(&book.bank, &book.market, 2_500, today, true);
    book.record(&book.bank, &book.market, 1_000, today, false);
    let report = book.get("/evolucao?planejados=1");
    let index = usize::from(today.month()) - 1;
    let href = text(&list(row(&report, "Supermercado"), "cells")[index], "href").to_owned();

    let window = book.get(&href);
    assert!(text(&window, "heading").starts_with("Supermercado · "));
    let entries = list(&window, "entries");
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry.get("realized") == Some(&Node::Bool(false)))
            .count(),
        1
    );
    assert_eq!(text(window.get("total").unwrap(), "value"), "35.00");

    let month = this_month();
    let path = format!("/evolucao/transacoes?conta={}", book.market.id);
    let only = format!("&de={month}&ate={month}");
    assert_eq!(
        list(&book.get(&format!("{path}{only}")), "entries").len(),
        1
    );
    for bad in [
        href.replace(&book.market.id, "nada"),
        format!("{path}&de=x&ate={month}"),
        format!("{path}&de={month}&ate=x"),
        format!("{path}&de={month}&ate=2000-01"),
    ] {
        assert_eq!(book.page(&bad).code(), 404, "{bad}");
    }
}

#[test]
fn the_net_worth_has_its_total_the_change_and_each_account_colored_by_how_it_went() {
    let Some(book) = Book::new() else { return };
    book.record(&book.loan, &book.bank, 110_000, day(2024, 12, 20), true);
    book.record(&book.bank, &book.loan, 110_000, day(2025, 1, 3), true);

    let report = book.get("/patrimonio?ano=2024&mes=12&meses=6");
    assert_eq!(
        report
            .get("filters")
            .unwrap()
            .get("year")
            .unwrap()
            .scalar_text()
            .unwrap(),
        "2024"
    );
    assert_eq!(list(&report, "total").len(), 6);
    assert_eq!(text(report.get("change").unwrap(), "mark"), "total ");

    let owed = row(&report, "Cooperação");
    assert_eq!(text(owed, "kind"), "expense");
    let cells = list(owed, "cells");
    assert_eq!(amount(&cells[0]).as_deref(), Some("1100.00"));
    assert_eq!(text(&cells[0], "mark"), "worse");
    assert_eq!(text(&cells[1], "mark"), "better");
    assert_eq!(amount(&cells[1]), None);
    assert_eq!(
        text(owed.get("total").unwrap(), "mark"),
        "total owed-change better"
    );
    assert!(amount(owed.get("total").unwrap()).is_some());
    assert_eq!(owed.get("average"), Some(&Node::Null));

    let own = row(&report, "Banco");
    assert_eq!(text(own, "kind"), "income");
    assert_eq!(text(own.get("total").unwrap(), "mark"), "total worse");
    assert_eq!(
        amount(own.get("total").unwrap()).as_deref(),
        Some("-1100.00")
    );
    assert_eq!(amount(&list(own, "cells")[1]), None);
}

#[test]
fn a_value_of_the_net_worth_opens_its_movements_and_one_that_cannot_be_read_is_gone() {
    let Some(book) = Book::new() else { return };
    book.record(&book.loan, &book.bank, 110_000, day(2024, 12, 20), true);
    book.record(&book.bank, &book.loan, 110_000, day(2025, 1, 3), true);
    let report = book.get("/patrimonio?ano=2024&mes=12&meses=6");
    let href = text(&list(row(&report, "Cooperação"), "cells")[1], "href").to_owned();

    let owed = book.get(&href);
    assert!(text(&owed, "heading").starts_with("Cooperação"));
    assert_eq!(owed.get("liability"), Some(&Node::Bool(true)));
    assert_eq!(
        amount(owed.get("previous").unwrap()).as_deref(),
        Some("1100.00")
    );
    assert_eq!(
        amount(owed.get("amortized").unwrap()).as_deref(),
        Some("1100.00")
    );
    assert_eq!(amount(owed.get("captured").unwrap()), None);
    assert_eq!(text(owed.get("balance").unwrap(), "mark"), "better");
    assert_eq!(list(&owed, "lines").len(), 1);
    assert_eq!(text(&list(&owed, "lines")[0], "actions"), "all");

    book.app
        .ledger
        .close(Some(YearMonth::new(2025, 1).unwrap()))
        .unwrap();
    let closed = book.get(&href);
    assert_eq!(text(&list(&closed, "lines")[0], "actions"), "none");
    book.app.ledger.close(None).unwrap();

    let own = book.get(text(&list(row(&report, "Banco"), "cells")[0], "href"));
    assert_eq!(own.get("liability"), Some(&Node::Bool(false)));
    assert_eq!(
        amount(own.get("captured").unwrap()).as_deref(),
        Some("1100.00")
    );

    let start = href.replace("inicio=2024-12", "inicio=nada");
    let part = href.replace("de=1", "de=nada");
    let account = href.replace(&book.loan.id, "nada");
    let backwards = href.replace("ate=1", "ate=0");
    for bad in [start, part, account, backwards] {
        assert_eq!(book.page(&bad).code(), 404, "{bad}");
    }
}

#[test]
fn a_filter_out_of_range_falls_to_the_default() {
    let Some(book) = Book::new() else { return };
    for report in ["/evolucao", "/patrimonio"] {
        let plain = book.get(report);
        for query in ["?mes=13", "?mes=0", "?meses=7", "?meses=x"] {
            assert_eq!(
                book.get(&format!("{report}{query}")).get("filters"),
                plain.get("filters"),
                "{report}{query}"
            );
        }
    }
}

#[test]
fn the_months_ahead_are_of_the_report_and_a_month_without_income_has_no_share() {
    let Some(book) = Book::new() else { return };
    let today = this_month();
    book.record(&book.bank, &book.market, 2_500, today.first_day(), true);
    let report = book.get(&format!("/evolucao?mes={}&meses=6", today.month()));
    let cells = list(row(&report, "Supermercado"), "cells");
    assert_eq!(cells.len(), 6);
    assert_eq!(text(&cells[0], "share"), "—");
}

#[test]
fn the_change_of_the_net_worth_opens_several_months() {
    let Some(book) = Book::new() else { return };
    book.record(
        &book.bank,
        &book.market,
        2_500,
        this_month().first_day(),
        true,
    );
    let report = book.get("/patrimonio");
    let href = text(row(&report, "Banco").get("total").unwrap(), "href").to_owned();
    assert!(text(&book.get(&href), "heading").starts_with("Banco · "));
}

#[test]
fn the_share_rounds_half_up_to_a_tenth_and_years_include_the_current_one() {
    let value = |cents| MonetaryAmount::cents(cents);
    assert_eq!(share(value(2_500), value(10_000)), "25,0%");
    assert_eq!(share(value(1), value(3)), "33,3%");
    assert_eq!(share(value(5), value(10_000)), "0,1%");
    assert_eq!(share(value(-5), value(10_000)), "-0,1%");
    assert_eq!(share(value(100), value(0)), "—");
    assert_eq!(years(&[2024, 2026], 2025), [2024, 2025, 2026]);
}
