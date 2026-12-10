//! O extrato pela API (`StatementApiTest`) e pelo caso de uso (`StatementUseCaseTest`) do Java: as contas por tipo, a
//! seleção no endereço, os resumos e as linhas. O projeto de uma linha fica para a DRC-27.

use super::{decode, statement_path};
use crate::context::Dracma;
use crate::testing::dracma;
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use br_commons::serializer::Node;
use br_commons::web::{Browser, Page, WebServer};
use dracma_accounting::app::TransactionCreateSpec;
use dracma_accounting::domain::{Account, Transaction, TransactionNature, TransactionSplit};
use std::collections::HashSet;

struct Book {
    app: Dracma,
    server: WebServer,
    banks: Account,
    market: Account,
}

fn day() -> Date {
    Date::new(2026, 10, 15).unwrap()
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
        let home = create("EXPENSE", &root("EXPENSE"), "Moradia");
        let market = create("EXPENSE", &home, "Supermercado");
        let server = app.server(0);
        Some(Self {
            app,
            server,
            banks,
            market,
        })
    }

    fn bank(&self, name: &str) -> Account {
        let kind = self.app.accounts.kind("BANK").unwrap().clone();
        self.app
            .accounts
            .create(name, &kind, Some(&self.banks))
            .unwrap()
    }

    fn account(&self, code: &str, parent: &Account, name: &str) -> Account {
        let kind = self.app.accounts.kind(code).unwrap().clone();
        self.app.accounts.create(name, &kind, Some(parent)).unwrap()
    }

    fn get(&self, path: &str) -> Node {
        json(
            &Browser::new(&self.server)
                .header("Host", "localhost")
                .header("Periodo", "202610")
                .get(&format!("/api{path}")),
        )
    }

    fn address(&self, shown: &[&Account]) -> String {
        let full = super::tree::of(&self.app.accounts).unwrap();
        let ids: Vec<&str> = shown.iter().map(|account| account.id.as_str()).collect();
        statement_path(&full, &ids)
    }

    fn moved(
        &self,
        description: &str,
        on: Date,
        from: &Account,
        to: &Account,
        cents: i64,
        realized: bool,
    ) -> Transaction {
        let mut spec = TransactionCreateSpec::new(description, on, pair(from, to, cents));
        spec.realized = realized;
        self.app.entries.transactions.create(spec).unwrap()
    }
}

fn pair(from: &Account, to: &Account, cents: i64) -> Vec<TransactionSplit> {
    vec![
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
    ]
}

fn json(page: &Page) -> Node {
    assert_eq!(page.code(), 200, "{}", page.text());
    br_commons::lang::json::tree(&page.text()).unwrap().unwrap()
}

fn at<'a>(node: &'a Node, path: &[&str]) -> &'a Node {
    path.iter().fold(node, |node, key| {
        node.get(key).unwrap_or_else(|| panic!("{key}: {node:?}"))
    })
}

fn text<'a>(node: &'a Node, path: &[&str]) -> &'a str {
    match at(node, path) {
        Node::Text(text) => text,
        other => panic!("{path:?}: {other:?}"),
    }
}

fn list<'a>(node: &'a Node, path: &[&str]) -> &'a [Node] {
    match at(node, path) {
        Node::List(items) => items,
        other => panic!("{path:?}: {other:?}"),
    }
}

fn line<'a>(view: &'a Node, transaction: &Transaction) -> &'a Node {
    list(view, &["ledger", "lines"])
        .iter()
        .find(|line| text(line, &["id"]) == transaction.id)
        .unwrap()
}

#[test]
fn without_an_account_of_a_type_with_statement_there_is_no_group() {
    let Some(book) = Book::new() else { return };
    let view = book.get("/extrato");
    assert_eq!(list(&view, &["groups"]).len(), 0);
    assert_eq!(view.get("ledger"), Some(&Node::Null));
    assert_eq!(text(&view, &["address"]), "/extrato");
}

#[test]
fn without_a_selection_the_default_accounts_are_shown_and_the_address_says_which() {
    let Some(book) = Book::new() else { return };
    let first = book.bank("Banco 1");
    let second = book.bank("Banco 2");
    let view = book.get("/extrato");

    assert_eq!(text(&view, &["address"]), book.address(&[&first, &second]));
    let bank = &list(&view, &["groups"])[0];
    assert_eq!(text(bank, &["type"]), "Banco");
    let choices = list(bank, &["accounts"]);
    let names: Vec<&str> = choices
        .iter()
        .map(|choice| text(choice, &["name"]))
        .collect();
    assert_eq!(names, ["Banco 1", "Banco 2"]);
    assert_eq!(choices[0].get("checked"), Some(&Node::Bool(true)));
    assert_eq!(choices[0].get("current"), Some(&Node::Bool(false)));
    assert_eq!(text(&choices[0], &["href"]), book.address(&[&first]));

    assert_eq!(
        text(&book.get("/extrato/nada!"), &["address"]),
        book.address(&[&first, &second])
    );
}

#[test]
fn a_selection_of_one_marks_it_and_none_has_no_ledger() {
    let Some(book) = Book::new() else { return };
    let first = book.bank("Banco 1");
    let view = book.get(&book.address(&[&first]));
    let choice = &list(&list(&view, &["groups"])[0], &["accounts"])[0];
    assert_eq!(choice.get("current"), Some(&Node::Bool(true)));
    assert_eq!(
        text(&view, &["ledger", "empty"]),
        "Nenhum lançamento em outubro de 2026."
    );

    let none = book.get("/extrato/0");
    assert_eq!(none.get("ledger"), Some(&Node::Null));
    assert_eq!(text(&none, &["address"]), "/extrato/0");
}

#[test]
fn the_lines_have_their_accounts_values_and_actions() {
    let Some(book) = Book::new() else { return };
    let first = book.bank("Banco 1");
    let bread = book.moved("Padaria", day(), &first, &book.market, 1_000, true);
    let planned = book.moved("Feira", day(), &first, &book.market, 2_000, false);
    let view = book.get(&book.address(&[&first]));

    let row = line(&view, &bread);
    assert_eq!(text(row, &["date"]), "2026-10-15");
    assert_eq!(text(row, &["day"]), "15/10/2026");
    assert_eq!(text(row, &["own"]), "Banco 1");
    assert_eq!(
        text(row, &["counterparts"]),
        "Despesa › Moradia › Supermercado"
    );
    assert_eq!(text(row, &["value", "value"]), "-10.00");
    assert_eq!(text(row, &["actions"]), "all");
    assert_eq!(row.get("planned"), Some(&Node::Bool(false)));
    assert_eq!(
        line(&view, &planned).get("planned"),
        Some(&Node::Bool(true))
    );

    assert_eq!(
        text(&view, &["ledger", "realized", "decreases", "value"]),
        "-10.00"
    );
    assert_eq!(
        text(&view, &["ledger", "projected", "decreases", "value"]),
        "-30.00"
    );
}

#[test]
fn a_move_between_the_accounts_shown_is_internal() {
    let Some(book) = Book::new() else { return };
    let first = book.bank("Banco 1");
    let second = book.bank("Banco 2");
    let transfer = book.moved("Transferência", day(), &first, &second, 5_000, true);
    let view = book.get(&book.address(&[&first, &second]));

    assert_eq!(
        line(&view, &transfer).get("counterparts"),
        Some(&Node::Null)
    );
    assert_eq!(text(line(&view, &transfer), &["value", "value"]), "0.00");
    assert_eq!(
        text(&view, &["ledger", "realized", "closing", "value"]),
        "0.00"
    );
}

#[test]
fn a_line_up_to_the_month_closed_has_no_action() {
    let Some(book) = Book::new() else { return };
    let first = book.bank("Banco 1");
    let bread = book.moved("Padaria", day(), &first, &book.market, 1_000, true);
    book.app.ledger.close(YearMonth::new(2026, 10)).unwrap();

    let view = book.get(&book.address(&[&first]));
    let row = line(&view, &bread);
    assert_eq!(text(row, &["actions"]), "none");
    assert_eq!(
        text(row, &["locked"]),
        "Posição fechada até 2026/10: reabra o período para editar ou excluir"
    );
}

#[test]
fn the_opening_and_the_projected_balance_come_from_the_months_before() {
    let Some(book) = Book::new() else { return };
    let first = book.bank("Banco 1");
    let salary = book.account(
        "INCOME",
        &book
            .app
            .accounts
            .roots()
            .unwrap()
            .into_iter()
            .find(|root| root.kind.code == "INCOME")
            .unwrap(),
        "Salário",
    );
    book.moved(
        "Salário",
        Date::new(2026, 9, 5).unwrap(),
        &salary,
        &first,
        100_000,
        true,
    );
    book.moved(
        "Aluguel",
        Date::new(2026, 9, 10).unwrap(),
        &first,
        &book.market,
        30_000,
        false,
    );
    book.moved("Mercado", day(), &first, &book.market, 5_000, true);
    let view = book.get(&book.address(&[&first]));

    assert_eq!(
        text(&view, &["ledger", "realized", "opening", "value"]),
        "1000.00"
    );
    assert_eq!(
        text(&view, &["ledger", "realized", "closing", "value"]),
        "950.00"
    );
    assert_eq!(
        text(&view, &["ledger", "projected", "opening", "value"]),
        "700.00"
    );
    assert_eq!(
        text(&view, &["ledger", "projected", "closing", "value"]),
        "650.00"
    );
}

/// `StatementUseCaseTest`: só uma conta cujo tipo gera extrato o tem.
#[test]
fn only_an_account_whose_type_allows_it_has_a_statement() {
    let Some(book) = Book::new() else { return };
    let bank = book.bank("BTG Pactual");
    let october = YearMonth::new(2026, 10).unwrap();
    assert!(book.app.statements.month(&bank, october).is_ok());
    for refused in [&book.market, &book.banks] {
        let error = book.app.statements.month(refused, october).unwrap_err();
        assert_eq!(error.render_default(), "A conta não gera extrato");
        assert!(book.app.statements.year(refused, 2026).is_err());
    }
}

#[test]
fn the_year_runs_from_january_to_december_with_the_opening_of_the_years_before() {
    let Some(book) = Book::new() else { return };
    let bank = book.bank("BTG Banking");
    let on = |year, month, day| Date::new(year, month, day).unwrap();
    book.moved(
        "Dezembro",
        on(2025, 12, 31),
        &book.market,
        &bank,
        10_000,
        true,
    );
    let january = book.moved("Janeiro", on(2026, 1, 1), &bank, &book.market, 1_000, true);
    let december = book.moved(
        "Dezembro",
        on(2026, 12, 31),
        &bank,
        &book.market,
        2_000,
        true,
    );
    book.moved("Seguinte", on(2027, 1, 1), &bank, &book.market, 4_000, true);

    let year = book.app.statements.year(&bank, 2026).unwrap();

    assert_eq!(year.first, on(2026, 1, 1));
    assert_eq!(year.last, on(2026, 12, 31));
    assert_eq!(year.opening, MonetaryAmount::cents(10_000));
    let lines: Vec<&str> = year.lines.iter().map(|line| line.id.as_str()).collect();
    assert_eq!(
        lines,
        [december.id.as_str(), january.id.as_str()],
        "the latest purchase first"
    );
    assert_eq!(year.closing(), MonetaryAmount::cents(7_000));
}

#[test]
fn a_selection_is_decoded_back_and_a_code_that_is_not_one_is_none() {
    let Some(book) = Book::new() else { return };
    let first = book.bank("Banco 1");
    let second = book.bank("Banco 2");
    let full = super::tree::of(&book.app.accounts).unwrap();
    let code = book.address(&[&first, &second]);
    let code = code.trim_start_matches("/extrato/");
    let expected: HashSet<String> = [first.id.clone(), second.id.clone()].into();
    assert_eq!(decode(&full, code), Some(expected));
    assert_eq!(decode(&full, "0"), Some(HashSet::new()));
    assert_eq!(decode(&full, "nada!"), None);
    assert_eq!(decode(&full, "AAAA"), None);
    assert_eq!(
        decode(&full, &"A".repeat(22)),
        Some(HashSet::new()),
        "an id no longer in the chart is left out"
    );
}
