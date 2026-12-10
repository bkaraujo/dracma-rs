//! O lançamento e os parcelamentos pela API (`EntryApiTest`, `EntryRulesApiTest`, `EntryDetailsApiTest`,
//! `EntryProjectItemApiTest` e `InstallmentsApiTest` do Java).

use crate::context::Dracma;
use crate::testing::dracma;
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use br_commons::serializer::Node;
use br_commons::web::{Browser, Page, WebServer};
use dracma_accounting::app::{InstallmentPlan, TransactionCreateSpec};
use dracma_accounting::domain::{
    Account, Reversal, Transaction, TransactionNature, TransactionSplit,
};
use dracma_project::domain::Project;

const GONE: &str = "O item não existe mais.";

struct Book {
    app: Dracma,
    server: WebServer,
    bank: Account,
    card: Account,
    market: Account,
    loan: Account,
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

/// O dia das compras dos testes.
fn bought_on() -> Date {
    day(2027, 2, 5)
}

impl Book {
    fn new() -> Option<Self> {
        let database = crate::testing::database()?;
        let app = dracma(database);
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
        let cards = create("LIABILITY", &root("LIABILITY"), "Cartões de Crédito");
        let loan = create("LIABILITY", &root("LIABILITY"), "Empréstimos");
        let home = create("EXPENSE", &root("EXPENSE"), "Moradia");
        let market = create("EXPENSE", &home, "Supermercado");
        let bank = create("BANK", &banks, "Banco");
        let card = create("CREDIT", &cards, "Cartão");
        let server = app.server(0);
        Some(Self {
            app,
            server,
            bank,
            card,
            market,
            loan,
        })
    }

    fn browser(&self) -> Browser<'_> {
        Browser::new(&self.server).header("Host", "localhost")
    }

    fn get(&self, path: &str) -> Node {
        json(&self.browser().get(&format!("/api{path}")), 200)
    }

    fn post(&self, path: &str, fields: &[(&str, &str)], status: u16) -> Node {
        json(
            &self
                .browser()
                .post_json(&format!("/api{path}"), &body(fields)),
            status,
        )
    }

    /// A escrita aceita: o aviso.
    fn written(&self, path: &str, fields: &[(&str, &str)]) -> String {
        notice(&self.post(path, fields, 200))
    }

    /// A escrita dos detalhes recusada: cada razão pelo controle.
    fn reasons(&self, path: &str, fields: &[(&str, &str)]) -> Vec<(String, String)> {
        let refused = self.post(path, fields, 422);
        list(&refused, "reasons")
            .iter()
            .map(|reason| {
                let field = match reason.get("field") {
                    Some(Node::Text(field)) => field.clone(),
                    _ => String::new(),
                };
                (field, text(reason, "message"))
            })
            .collect()
    }

    fn reload(&self, transaction: &Transaction) -> Transaction {
        self.app
            .entries
            .transactions
            .find(&transaction.id)
            .unwrap()
            .unwrap()
    }

    fn create(&self, spec: TransactionCreateSpec) -> Transaction {
        self.app.entries.transactions.create(spec).unwrap()
    }

    /// Uma compra paga de uma vez com dois itens do mercado, do banco: R$ 6,00 de arroz e R$ 4,00 de feijão.
    fn shopping(&self) -> Transaction {
        self.create(TransactionCreateSpec::new(
            "Compras",
            bought_on(),
            vec![
                item(&self.bank, TransactionNature::Outgoing, 600, "Arroz"),
                item(&self.market, TransactionNature::Incoming, 600, "Arroz"),
                item(&self.bank, TransactionNature::Outgoing, 400, "Feijão"),
                item(&self.market, TransactionNature::Incoming, 400, "Feijão"),
            ],
        ))
    }

    fn installed(&self, posted: Date, count: i32, from: &Account, to: &Account) -> Transaction {
        let mut spec = TransactionCreateSpec::new(
            "Assinatura",
            posted,
            pair(from, to, 10_000 * i64::from(count)),
        );
        spec.installments = Some(InstallmentPlan::of(count));
        self.create(spec)
    }

    fn bought(&self, count: i32) -> Transaction {
        let (card, market) = (self.card.clone(), self.market.clone());
        self.installed(bought_on(), count, &card, &market)
    }

    fn legs(&self, transaction: &Transaction) -> Vec<Node> {
        list(&self.get(&path(transaction)), "legs").to_vec()
    }

    fn locks(&self, transaction: &Transaction) -> Vec<bool> {
        self.legs(transaction)
            .iter()
            .map(|leg| leg.get("locked") == Some(&Node::Bool(true)))
            .collect()
    }

    fn close(&self, year: i32, month: u8) {
        self.app.ledger.close(YearMonth::new(year, month)).unwrap();
    }

    fn month(&self, period: &str) -> Node {
        json(
            &self
                .browser()
                .header("Periodo", period)
                .get("/api/parcelamentos"),
            200,
        )
    }
}

fn item(account: &Account, nature: TransactionNature, cents: i64, memo: &str) -> TransactionSplit {
    TransactionSplit::new(account.clone(), nature, MonetaryAmount::cents(cents))
        .with_memo(Some(memo.to_owned()))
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

/// Os campos em JSON; `removed` repetido vira lista.
fn body(fields: &[(&str, &str)]) -> String {
    let quote = |text: &str| br_commons::lang::json::write(&text.to_owned()).unwrap();
    let mut entries: Vec<String> = Vec::new();
    let mut removed: Vec<String> = Vec::new();
    for (name, value) in fields {
        if *name == "removed" {
            removed.push(quote(value));
        } else {
            entries.push(format!("{}:{}", quote(name), quote(value)));
        }
    }
    if !removed.is_empty() {
        entries.push(format!("\"removed\":[{}]", removed.join(",")));
    }
    format!("{{{}}}", entries.join(","))
}

fn entry<'a>(
    description: &'a str,
    from: &'a str,
    to: &'a str,
    amount: &'a str,
) -> Vec<(&'a str, &'a str)> {
    vec![
        ("date", "2027-02-05"),
        ("description", description),
        ("from0", from),
        ("to0", to),
        ("amount0", amount),
        ("lines", "1"),
        ("realized", "1"),
    ]
}

fn path(transaction: &Transaction) -> String {
    format!("/lancamento/{}", transaction.id)
}

fn save(transaction: &Transaction) -> String {
    format!("{}/detalhes", path(transaction))
}

fn reverse(transaction: &Transaction) -> String {
    format!("{}/detalhes/estorno", path(transaction))
}

fn json(page: &Page, status: u16) -> Node {
    assert_eq!(page.code(), status, "{}", page.text());
    br_commons::lang::json::tree(&page.text()).unwrap().unwrap()
}

fn text(node: &Node, key: &str) -> String {
    match node.get(key) {
        Some(Node::Text(text)) => text.clone(),
        other => panic!("{key}: {other:?}"),
    }
}

fn int(node: &Node, key: &str) -> i64 {
    match node.get(key) {
        Some(Node::Int(value)) => *value,
        other => panic!("{key}: {other:?}"),
    }
}

fn notice(node: &Node) -> String {
    text(node.get("notice").unwrap(), "text")
}

fn error(node: &Node, field: &str) -> String {
    text(node.get("errors").unwrap(), field)
}

fn list<'a>(node: &'a Node, key: &str) -> &'a [Node] {
    match node.get(key) {
        Some(Node::List(items)) => items,
        other => panic!("{key}: {other:?}"),
    }
}

fn memos(transaction: &Transaction) -> Vec<String> {
    let mut memos: Vec<String> = Vec::new();
    for split in transaction.purchased() {
        if let Some(memo) = &split.memo
            && !memos.contains(memo)
        {
            memos.push(memo.clone());
        }
    }
    memos
}

fn has(reasons: &[(String, String)], field: &str) -> bool {
    reasons.iter().any(|(name, _)| name == field)
}

macro_rules! book {
    () => {
        match Book::new() {
            Some(book) => book,
            None => return,
        }
    };
}

// ---------------------------------------------------------------------------------------------------------- EntryApiTest

#[test]
fn the_form_starts_today_realized_out_of_the_account_of_the_screen() {
    let book = book!();
    let form = book.get(&format!("/lancamento/novo?conta={}", book.bank.id));
    let values = form.get("values").unwrap();
    assert_eq!(
        text(values, "date"),
        br_commons::chrono::time::today().to_string()
    );
    assert_eq!(text(values, "realized"), "1");
    assert_eq!(text(values, "from0"), book.bank.id);
    assert!(
        list(&form, "accounts")
            .iter()
            .any(|option| text(option, "label") == "Ativo › Contas Bancárias › Banco")
    );
    assert_eq!(text(&list(&form, "projects")[0], "value"), "");
    assert!(int(&form, "max") > 1);
}

#[test]
fn the_items_without_a_project_are_only_none() {
    let book = book!();
    let page = json(
        &book.browser().get("/api/lancamento/itens?project=nada"),
        200,
    );
    let Node::List(items) = page else {
        panic!("{page:?}")
    };
    assert_eq!(items.len(), 1);
    assert_eq!(text(&items[0], "label"), "Nenhum item");
}

#[test]
fn an_entry_written_tells_where_to_see_it() {
    let book = book!();
    let written = book.post(
        "/lancamento",
        &entry("Pão", &book.bank.id, &book.market.id, "12,34"),
        200,
    );
    assert_eq!(notice(&written), "Lançamento \"Pão\" registrado.");
    let shown = written.get("notice").unwrap();
    assert!(text(shown, "href").starts_with("/extrato/"), "{written:?}");
    assert_eq!(text(shown, "link"), "Ver em Extrato");
    assert_eq!(written.get("reload"), Some(&Node::Bool(true)));
    let stored = book
        .app
        .entries
        .transactions
        .find(&text(&written, "changed"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.amount(), MonetaryAmount::cents(1234));
}

#[test]
fn an_entry_refused_answers_each_error_by_its_field() {
    let book = book!();
    let refused = book.post(
        "/lancamento",
        &entry("Pão", &book.bank.id, &book.bank.id, "12,34"),
        422,
    );
    assert_eq!(
        error(&refused, ""),
        "A conta de origem e destino não podem ser a mesma"
    );
    let blank = book.post(
        "/lancamento",
        &entry("", &book.bank.id, &book.market.id, "abc"),
        422,
    );
    assert!(!error(&blank, "amount0").is_empty());
    assert!(!error(&blank, "description").is_empty());
    let unknown = book.post(
        "/lancamento",
        &entry("Pão", "nada", &book.market.id, "1,00"),
        422,
    );
    assert_eq!(error(&unknown, "from0"), "Valor inválido.");
}

#[test]
fn an_unknown_project_is_invalid() {
    let book = book!();
    let mut fields = entry("Pão", &book.bank.id, &book.market.id, "1,00");
    fields.push(("lineProject0", "00000000-0000-0000-0000-000000000001"));
    let refused = book.post("/lancamento", &fields, 422);
    assert_eq!(error(&refused, "lineProject0"), "Valor inválido.");
}

#[test]
fn the_lines_of_the_same_account_and_direction_are_added_into_one_leg() {
    let book = book!();
    let mut fields = entry("Feira", &book.bank.id, &book.market.id, "1,00");
    fields.retain(|(name, _)| *name != "lines");
    fields.extend([
        ("lines", "2"),
        ("from1", book.bank.id.as_str()),
        ("to1", book.market.id.as_str()),
        ("amount1", "2,00"),
    ]);
    let written = book.post("/lancamento", &fields, 200);
    let stored = book
        .app
        .entries
        .transactions
        .find(&text(&written, "changed"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.splits.len(), 2);
    assert_eq!(stored.amount(), MonetaryAmount::cents(300));
}

#[test]
fn an_entry_up_to_the_month_closed_is_refused_on_its_date() {
    let book = book!();
    book.close(2027, 2);
    let refused = book.post(
        "/lancamento",
        &entry("Pão", &book.bank.id, &book.market.id, "1,00"),
        422,
    );
    assert!(error(&refused, "date").contains("2027/02"), "{refused:?}");
}

#[test]
fn the_details_have_a_line_per_movement_under_the_names_of_the_edition() {
    let book = book!();
    let purchase = book.shopping();
    let details = book.get(&path(&purchase));
    assert_eq!(text(&details, "description"), "Compras");
    assert_eq!(text(&details, "date"), "2027-02-05");
    assert_eq!(details.get("perLine"), Some(&Node::Bool(false)));
    assert_eq!(list(&details, "years").len(), 1);
    assert!(list(&details, "reversals").is_empty());
    let first = &list(&details, "legs")[0];
    assert_eq!(text(first, "memo"), "Arroz");
    assert_eq!(text(first, "amount"), "6,00");
    assert_eq!(text(first, "installment"), "");
    assert_eq!(text(first, "due"), "2027-02-05");
    assert_eq!(first.get("mirrored"), Some(&Node::Bool(false)));
    assert_eq!(first.get("locked"), Some(&Node::Bool(false)));
    assert_eq!(first.get("projectLabel"), Some(&Node::Null));
    assert_eq!(text(first, "refund"), "");
    assert_eq!(
        text(first.get("from").unwrap(), "label"),
        "Ativo › Contas Bancárias › Banco"
    );
}

#[test]
fn a_card_purchase_mirrors_its_accounts_and_shows_its_reversals() {
    let book = book!();
    let bought = book.bought(3);
    book.written(&reverse(&bought), &[("refund1", "100,00")]);
    let details = book.get(&path(&bought));
    let legs = list(&details, "legs");
    assert_eq!(legs[0].get("mirrored"), Some(&Node::Bool(false)));
    assert_eq!(legs[1].get("mirrored"), Some(&Node::Bool(true)));
    assert_eq!(text(&legs[1], "installment"), "2");
    assert_eq!(text(&legs[1], "refund"), "100,00");
    let reversal = &list(&details, "reversals")[0];
    assert_eq!(text(reversal, "kind"), "Parcela 2 estornada");
    assert_eq!(text(reversal, "drop"), "dropInstallment");
    assert_eq!(int(reversal, "number"), 2);
}

#[test]
fn a_refund_of_an_item_shows_by_its_number() {
    let book = book!();
    let purchase = book.shopping();
    book.written(
        &reverse(&purchase),
        &[("refund1", "2,00"), ("reversalDay1", "2027-03-01")],
    );
    let details = book.get(&path(&purchase));
    let refund = &list(&details, "reversals")[0];
    assert_eq!(text(refund, "kind"), "Reembolso de \"Feijão\"");
    assert_eq!(text(refund, "drop"), "dropRefund");
    assert_eq!(int(refund, "number"), 0);
    assert_eq!(text(refund, "day"), "2027-03-01");
}

#[test]
fn a_write_of_the_details_answers_its_notice_or_its_reasons() {
    let book = book!();
    let purchase = book.shopping();
    let saved = book.post(
        &save(&purchase),
        &[("description", "Mercado"), ("removed", "1")],
        200,
    );
    assert_eq!(notice(&saved), "Lançamento \"Mercado\" atualizado.");
    assert_eq!(text(&saved, "changed"), purchase.id);

    assert_eq!(
        book.reasons(&save(&purchase), &[("amount0", "abc")])[0].0,
        "amount0"
    );
    let invalid = json(
        &book
            .browser()
            .post_json(&format!("/api{}", reverse(&purchase)), "[1]"),
        422,
    );
    assert_eq!(list(&invalid, "reasons")[0].get("field"), Some(&Node::Null));
    assert_eq!(
        book.written(&reverse(&purchase), &[("refund0", "6,00")]),
        "Estorno de \"Mercado\" salvo."
    );
}

#[test]
fn an_entry_gone_closes_with_a_notice() {
    let book = book!();
    let missing = format!("/api/lancamento/{}", br_commons::strings::uuid());
    let mut browser = book.browser();
    assert_eq!(notice(&json(&browser.get(&missing), 404)), GONE);
    assert_eq!(
        notice(&json(
            &browser.post_json(&format!("{missing}/detalhes"), "{}"),
            404
        )),
        GONE
    );
    assert_eq!(
        notice(&json(&browser.get(&format!("{missing}/excluir")), 404)),
        GONE
    );
    assert_eq!(
        notice(&json(
            &browser.post_json(&format!("{missing}/excluir"), "{}"),
            404
        )),
        GONE
    );
    assert_eq!(
        notice(&json(&browser.get("/api/lancamento/nada"), 404)),
        GONE
    );
}

#[test]
fn a_line_the_month_closed_holds_is_locked() {
    let book = book!();
    let (bank, market) = (book.bank.clone(), book.market.clone());
    let past = book.installed(day(2024, 11, 5), 3, &bank, &market);
    book.close(2024, 12);
    let locks = book.locks(&past);
    assert_eq!(locks.first(), Some(&true));
    assert_eq!(locks.last(), Some(&false));

    let long = book.installed(bought_on(), 14, &bank, &market);
    let details = book.get(&path(&long));
    assert_eq!(details.get("perLine"), Some(&Node::Bool(true)));
    assert_eq!(list(&details, "years").len(), 2);
    assert_eq!(
        text(&list(&details, "years")[0], "label"),
        "2027 · 11 parcelas · R$ 1.100,00"
    );
}

#[test]
fn the_deletion_asks_first_then_deletes() {
    let book = book!();
    let purchase = book.shopping();
    let deletion = book.get(&format!("{}/excluir", path(&purchase)));
    assert!(
        text(&deletion, "text").starts_with("O lançamento \"Compras\", de 05/02/2027"),
        "{deletion:?}"
    );
    let deleted = book.post(&format!("{}/excluir", path(&purchase)), &[], 200);
    assert_eq!(notice(&deleted), "Lançamento \"Compras\" excluído.");
    assert!(
        book.app
            .entries
            .transactions
            .find(&purchase.id)
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_deletion_the_ledger_refuses_answers_the_reason() {
    let book = book!();
    let purchase = book.shopping();
    book.close(2027, 2);
    let refused = book.post(&format!("{}/excluir", path(&purchase)), &[], 422);
    assert!(error(&refused, "").contains("2027/02"), "{refused:?}");
}

// --------------------------------------------------------------------------------------------------- EntryDetailsApiTest

#[test]
fn only_what_was_sent_changes_the_rest_stays_as_stored() {
    let book = book!();
    let purchase = book.shopping();
    book.written(
        &save(&purchase),
        &[("description", "Mercado"), ("annotation", "no cartão")],
    );
    let stored = book.reload(&purchase);
    assert_eq!(stored.description.as_deref(), Some("Mercado"));
    assert_eq!(stored.annotation.as_deref(), Some("no cartão"));
    assert_eq!(stored.splits.len(), 4);
    assert_eq!(memos(&stored), ["Arroz", "Feijão"]);
}

#[test]
fn a_line_changed_rewrites_its_two_legs_and_no_other() {
    let book = book!();
    let purchase = book.shopping();
    book.written(
        &save(&purchase),
        &[
            ("amount1", "5,00"),
            ("memo1", "Feijão preto"),
            ("from0", book.card.id.as_str()),
        ],
    );
    let stored = book.reload(&purchase);
    assert_eq!(stored.amount(), MonetaryAmount::cents(1100));
    assert_eq!(memos(&stored), ["Arroz", "Feijão preto"]);
    assert!(stored.splits.iter().any(|split| split.account == book.card
        && split.nature == TransactionNature::Outgoing
        && split.memo.as_deref() == Some("Arroz")));
}

#[test]
fn a_line_taken_out_leaves_the_others_and_one_line_is_always_kept() {
    let book = book!();
    let purchase = book.shopping();
    book.written(&save(&purchase), &[("removed", "0")]);
    assert_eq!(memos(&book.reload(&purchase)), ["Feijão"]);
    for line in ["0", "7", "x", "-1"] {
        book.reasons(&save(&purchase), &[("removed", line)]);
    }
    assert_eq!(book.reload(&purchase).splits.len(), 2);
    book.reasons(&save(&book.bought(3)), &[("removed", "0")]);
}

#[test]
fn a_refusal_names_the_line_it_belongs_to_and_writes_nothing() {
    let book = book!();
    let purchase = book.shopping();
    assert!(has(
        &book.reasons(&save(&purchase), &[("amount1", "abc")]),
        "amount1"
    ));
    assert!(has(
        &book.reasons(&save(&purchase), &[("memo0", "A")]),
        "memo0"
    ));
    assert!(has(
        &book.reasons(&save(&purchase), &[("description", " ")]),
        "description"
    ));
    book.reasons(&save(&purchase), &[("description", &"x".repeat(81))]);
    book.reasons(&save(&purchase), &[("from0", book.market.id.as_str())]);
    assert_eq!(
        book.reload(&purchase).description.as_deref(),
        Some("Compras")
    );
}

#[test]
fn the_mark_of_realized_is_the_one_of_the_whole_entry() {
    let book = book!();
    let purchase = book.shopping();
    book.written(&save(&purchase), &[("realized", "")]);
    assert!(!book.reload(&purchase).realized);
    book.written(&save(&purchase), &[("realized", "1")]);
    assert!(book.reload(&purchase).realized);
}

#[test]
fn a_long_purchase_not_on_the_card_is_marked_realized_line_by_line() {
    let book = book!();
    let (bank, loan) = (book.bank.clone(), book.loan.clone());
    let last_year = day(br_commons::chrono::time::today().year() - 1, 7, 5);
    let purchase = book.installed(last_year, 180, &bank, &loan);
    assert_eq!(
        book.get(&path(&purchase)).get("perLine"),
        Some(&Node::Bool(true))
    );
    let marks = |transaction: &Transaction, number: i32| -> Vec<bool> {
        transaction
            .splits
            .iter()
            .filter(|split| split.installment == Some(number))
            .map(|split| split.realized.unwrap_or(transaction.realized))
            .collect()
    };
    let cents = |transaction: &Transaction, number: i32| -> Vec<i128> {
        transaction
            .splits
            .iter()
            .filter(|split| split.installment == Some(number))
            .map(|split| split.amount.minor())
            .collect()
    };
    book.written(&save(&purchase), &[("paid0", "")]);
    let stored = book.reload(&purchase);
    assert_eq!(marks(&stored, 1), [false, false]);
    assert_eq!(marks(&stored, 2), [true, true]);
    book.written(&save(&purchase), &[("annotation", "em dia")]);
    assert_eq!(marks(&book.reload(&purchase), 1), [false, false]);

    book.written(&save(&purchase), &[("paid0", "1"), ("amount0", "150,00")]);
    let stored = book.reload(&purchase);
    assert_eq!(marks(&stored, 1), [true, true]);
    assert_eq!(stored.splits.len(), 360, "no installment is lost");
    assert_eq!(cents(&stored, 1), [15_000, 15_000]);
    assert_eq!(cents(&stored, 180), [10_000, 10_000]);
}

#[test]
fn a_short_purchase_and_a_card_one_are_marked_realized_as_a_whole() {
    let book = book!();
    let (bank, card, loan) = (book.bank.clone(), book.card.clone(), book.loan.clone());
    let last_year = day(br_commons::chrono::time::today().year() - 1, 7, 5);
    let short = book.installed(last_year, 12, &bank, &loan);
    assert_eq!(
        book.get(&path(&short)).get("perLine"),
        Some(&Node::Bool(false))
    );
    let on_card = book.installed(last_year, 18, &card, &loan);
    assert_eq!(
        book.get(&path(&on_card)).get("perLine"),
        Some(&Node::Bool(false))
    );
}

#[test]
fn a_purchase_of_the_past_opens_in_its_last_year() {
    let book = book!();
    let (bank, market) = (book.bank.clone(), book.market.clone());
    let past = book.installed(day(2024, 11, 5), 3, &bank, &market);
    assert_eq!(text(&book.get(&path(&past)), "year"), "2025");
}

#[test]
fn only_the_lines_of_the_installments_closed_are_locked() {
    let book = book!();
    let (card, market) = (book.card.clone(), book.market.clone());
    let purchase = book.installed(day(2026, 10, 5), 3, &card, &market);
    let at_once = book.create(TransactionCreateSpec::new(
        "Feira",
        day(2026, 10, 5),
        pair(&card, &market, 1000),
    ));
    assert_eq!(book.locks(&purchase), [false, false, false]);

    book.close(2026, 10);
    assert_eq!(book.locks(&purchase), [true, false, false]);
    assert_eq!(book.locks(&at_once), [false]);
    book.written(&save(&purchase), &[("amount1", "90,00")]);
    assert_eq!(
        book.reload(&purchase).amount(),
        MonetaryAmount::cents(29_000)
    );

    book.close(2026, 11);
    assert_eq!(book.locks(&purchase), [true, true, false]);
}

#[test]
fn an_amount_equal_to_the_line_reverses_its_installment_and_blank_undoes_it() {
    let book = book!();
    let bought = book.bought(3);
    book.written(
        &reverse(&bought),
        &[("refund0", "100,00"), ("refund1", "100,00")],
    );
    book.written(&reverse(&bought), &[("refund2", "100,00")]);
    assert_eq!(book.reload(&bought).reversal(), Reversal::Whole);

    book.written(&reverse(&bought), &[("dropInstallment", "2")]);
    assert_eq!(book.reload(&bought).reversal(), Reversal::Partial);
    for ignored in ["dropInstallment", "dropRefund"] {
        book.written(&reverse(&bought), &[(ignored, "x")]);
    }
    book.written(&reverse(&bought), &[("dropRefund", "9")]);
    assert_eq!(book.reload(&bought).reversal(), Reversal::Partial);

    book.written(&reverse(&bought), &[("refund0", ""), ("refund2", "")]);
    assert_eq!(book.reload(&bought).reversal(), Reversal::None);
    book.written(&reverse(&bought), &[("reversalDay1", "2027-03-20")]);
    assert_eq!(book.reload(&bought).reversal(), Reversal::None);
}

#[test]
fn the_day_of_the_reversal_is_the_one_typed_or_that_of_the_line() {
    let book = book!();
    let bought = book.bought(3);
    book.written(&reverse(&bought), &[("refund1", "100,00")]);
    assert_eq!(text(&book.legs(&bought)[1], "reversalDay"), "2027-03-05");
    book.written(
        &reverse(&bought),
        &[("refund1", "100,00"), ("reversalDay1", "2027-03-20")],
    );
    assert_eq!(text(&book.legs(&bought)[1], "reversalDay"), "2027-03-20");
}

#[test]
fn an_amount_below_the_line_is_a_refund_of_its_item() {
    let book = book!();
    let purchase = book.shopping();
    book.written(
        &reverse(&purchase),
        &[("refund0", "2,00"), ("reversalDay0", "2027-03-01")],
    );
    let stored = book.reload(&purchase);
    assert_eq!(stored.reversal(), Reversal::Partial);
    assert_eq!(stored.refunds().len(), 2);
    assert!(
        stored
            .refunds()
            .iter()
            .all(|leg| leg.memo.as_deref() == Some("Arroz"))
    );
    assert_eq!(stored.amount(), MonetaryAmount::cents(1000));
    book.written(&reverse(&purchase), &[]);
    let ids = |transaction: &Transaction| -> Vec<String> {
        transaction
            .refunds()
            .iter()
            .map(|leg| leg.id.clone())
            .collect()
    };
    assert_eq!(ids(&stored), ids(&book.reload(&purchase)));

    book.written(&reverse(&purchase), &[("dropRefund", "0")]);
    assert_eq!(book.reload(&purchase).reversal(), Reversal::None);
}

#[test]
fn a_reversal_is_refused_when_it_is_not_an_amount_the_purchase_holds() {
    let book = book!();
    let bought = book.bought(3);
    for amount in ["abc", "0", "100,01", "10,00"] {
        assert!(
            has(
                &book.reasons(&reverse(&bought), &[("refund0", amount)]),
                "refund0"
            ),
            "{amount}"
        );
    }
    assert!(has(
        &book.reasons(
            &reverse(&book.shopping()),
            &[("refund0", "2,00"), ("reversalDay0", "x")]
        ),
        "reversalDay0"
    ));
    assert_eq!(book.reload(&bought).reversal(), Reversal::None);
}

#[test]
fn refunds_that_add_up_to_more_than_the_purchase_are_refused() {
    let book = book!();
    let purchase = book.create(TransactionCreateSpec::new(
        "Loja",
        bought_on(),
        vec![
            item(&book.card, TransactionNature::Outgoing, 6000, "Shorts"),
            item(&book.market, TransactionNature::Incoming, 6000, "Shorts"),
            item(&book.card, TransactionNature::Outgoing, 4000, "Meias"),
            item(&book.market, TransactionNature::Incoming, 4000, "Meias"),
        ],
    ));
    book.written(&reverse(&purchase), &[("refund0", "50,00")]);
    book.written(&reverse(&purchase), &[("refund0", "50,00")]);
    let reasons = book.reasons(&reverse(&purchase), &[("refund0", "50,00")]);
    assert!(
        reasons
            .iter()
            .any(|(_, message)| message == "Os estornos de itens passam do valor da compra"),
        "{reasons:?}"
    );
    assert_eq!(book.reload(&purchase).refunds().len(), 4);
}

#[test]
fn a_reversal_up_to_the_month_closed_is_refused() {
    let book = book!();
    let bought = book.bought(3);
    book.close(2027, 2);
    book.reasons(&reverse(&bought), &[("refund0", "100,00")]);
    assert_eq!(book.reload(&bought).reversal(), Reversal::None);
    book.written(
        &reverse(&bought),
        &[("refund1", "100,00"), ("reversalDay1", "2027-03-10")],
    );
    book.reasons(
        &reverse(&bought),
        &[("refund1", "100,00"), ("reversalDay1", "x")],
    );
}

// --------------------------------------------------------------------------------------------------- InstallmentsApiTest

fn badge(view: &Node) -> Node {
    list(view, "lines")[0].get("badge").unwrap().clone()
}

fn fridge(book: &Book) {
    let (bank, market) = (book.bank.clone(), book.market.clone());
    let mut spec =
        TransactionCreateSpec::new("Geladeira", day(2026, 10, 15), pair(&bank, &market, 30_000));
    spec.installments = Some(InstallmentPlan::of(3));
    book.create(spec);
}

#[test]
fn each_month_has_its_installment_the_first_and_the_last_marked() {
    let book = book!();
    fridge(&book);
    let first = book.month("202610");
    assert_eq!(int(&first, "count"), 1);
    assert_eq!(
        text(&first, "caption"),
        "Parcelas vigentes em outubro de 2026."
    );
    assert_eq!(text(first.get("monthTotal").unwrap(), "value"), "100.00");
    assert_eq!(text(first.get("toPay").unwrap(), "value"), "200.00");
    assert_eq!(text(&badge(&first), "label"), "1/3");
    assert_eq!(text(&badge(&first), "mark"), "first");
    assert!(matches!(badge(&first).get("hint"), Some(Node::Text(_))));

    assert_eq!(text(&badge(&book.month("202611")), "mark"), "");
    assert_eq!(badge(&book.month("202611")).get("hint"), Some(&Node::Null));
    assert_eq!(text(&badge(&book.month("202612")), "mark"), "last");

    let none = book.month("202701");
    assert_eq!(int(&none, "count"), 0);
    assert_eq!(
        text(&none, "empty"),
        "Nenhuma parcela vigente em janeiro de 2027."
    );
}

#[test]
fn a_purchase_up_to_the_month_closed_still_changes_in_a_month_after_it() {
    let book = book!();
    fridge(&book);
    book.close(2026, 10);
    assert_eq!(
        text(&list(&book.month("202610"), "lines")[0], "actions"),
        "none"
    );
    assert_eq!(
        text(&list(&book.month("202611"), "lines")[0], "actions"),
        "edit"
    );
}

// ------------------------------------------------------------------------------------------------ EntryProjectItemApiTest

const CHOOSE: &str = "Escolha um item do projeto ou \"Novo item\"";
const NO_EXPENSE: &str = "O lançamento não tem despesa para virar item";

impl Book {
    fn project(&self, name: &str) -> Project {
        self.app.projects.create(name).unwrap()
    }

    /// Um item de `project` no mercado, de R$ 100,00; o id.
    fn project_item(&self, project: &Project, description: &str) -> String {
        self.app
            .projects
            .create_item(
                project,
                &self.market,
                description,
                MonetaryAmount::cents(10_000),
            )
            .unwrap()
            .id
    }

    fn labels(&self, project: &str) -> Vec<String> {
        let page = self
            .browser()
            .get(&format!("/api/lancamento/itens?project={project}"));
        match json(&page, 200) {
            Node::List(options) => options.iter().map(|option| text(option, "label")).collect(),
            other => panic!("{other:?}"),
        }
    }

    fn uses(&self, project: &Project) -> i64 {
        self.app.project_reports.transactions(project).unwrap()
    }

    /// O lançamento gravado de `fields`.
    fn recorded(&self, fields: &[(&str, &str)]) -> Transaction {
        let written = self.post("/lancamento", fields, 200);
        self.app
            .entries
            .transactions
            .find(&text(&written, "changed"))
            .unwrap()
            .unwrap()
    }

    fn reason(&self, path: &str, fields: &[(&str, &str)], field: &str) -> String {
        self.reasons(path, fields)
            .into_iter()
            .find(|(name, _)| name == field)
            .map(|(_, message)| message)
            .unwrap_or_else(|| panic!("{field}"))
    }
}

/// R$ 80,00 do banco para o mercado, no `item` de `project`.
fn linked<'a>(
    book: &'a Book,
    description: &'a str,
    project: &'a str,
    item: &'a str,
) -> Vec<(&'a str, &'a str)> {
    let mut fields = entry(description, &book.bank.id, &book.market.id, "80,00");
    fields.extend([("lineProject0", project), ("lineItem0", item)]);
    fields
}

#[test]
fn the_items_offered_are_those_of_the_project() {
    let book = book!();
    let reform = book.project("Reforma");
    let wedding = book.project("Casamento");
    book.project_item(&reform, "Aluguel de caçamba");
    book.project_item(&wedding, "Vestido");
    assert_eq!(
        book.labels(&reform.id),
        [
            "Nenhum item",
            "Novo item",
            "Aluguel de caçamba · Supermercado"
        ]
    );
    for unknown in ["", "00000000-0000-0000-0000-000000000001"] {
        assert_eq!(book.labels(unknown), ["Nenhum item"]);
    }
    let form = book.get("/lancamento/novo");
    let projects: Vec<String> = list(&form, "projects")
        .iter()
        .map(|option| text(option, "label"))
        .collect();
    assert_eq!(projects, ["Nenhum projeto", "Casamento", "Reforma"]);
}

#[test]
fn an_entry_is_linked_to_the_item_chosen_and_the_edition_changes_or_clears_it() {
    let book = book!();
    let reform = book.project("Reforma");
    let dumpster = book.project_item(&reform, "Aluguel de caçamba");
    let cake = book.project_item(&reform, "Bolo");
    let stored = book.recorded(&linked(&book, "Caçamba", &reform.id, &dumpster));
    assert_eq!(text(&book.legs(&stored)[0], "item"), dumpster);

    book.written(&save(&stored), &[("lineItem0", &cake)]);
    assert_eq!(text(&book.legs(&stored)[0], "item"), cake);

    assert_eq!(
        book.reason(&save(&stored), &[("lineItem0", "")], "lineItem0"),
        CHOOSE
    );
    assert_eq!(book.uses(&reform), 1);

    book.written(&save(&stored), &[("lineProject0", ""), ("lineItem0", "")]);
    assert_eq!(book.uses(&reform), 0);
    assert_eq!(text(&book.legs(&stored)[0], "item"), "");
}

#[test]
fn an_item_only_takes_the_entries_of_its_project() {
    let book = book!();
    let reform = book.project("Reforma");
    let wedding = book.project("Casamento");
    let dumpster = book.project_item(&reform, "Aluguel de caçamba");
    let wrong = [
        linked(&book, "Sem projeto", "", &dumpster),
        linked(&book, "Outro projeto", &wedding.id, &dumpster),
        linked(
            &book,
            "Nunca existiu",
            &reform.id,
            "00000000-0000-0000-0000-000000000001",
        ),
        linked(&book, "Lixo", &reform.id, "x"),
        linked(&book, "Novo sem projeto", "", "novo"),
    ];
    for fields in &wrong {
        let refused = book.post("/lancamento", fields, 422);
        assert_eq!(
            error(&refused, "lineItem0"),
            "Valor inválido.",
            "{fields:?}"
        );
    }
    assert_eq!(book.uses(&reform) + book.uses(&wedding), 0);

    let stored = book.recorded(&linked(&book, "Certo", &reform.id, &dumpster));
    assert_eq!(
        book.reason(
            &save(&stored),
            &[("lineProject0", &wedding.id)],
            "lineItem0"
        ),
        "Valor inválido."
    );
    book.written(
        &save(&stored),
        &[("lineProject0", &wedding.id), ("lineItem0", "novo")],
    );
    assert_eq!(book.uses(&reform), 0);
    assert_eq!(book.uses(&wedding), 1);
}

#[test]
fn a_new_item_takes_the_text_and_the_expense_of_its_entry() {
    let book = book!();
    let reform = book.project("Reforma");
    book.recorded(&linked(&book, "Caçamba", &reform.id, "novo"));
    assert_eq!(
        book.labels(&reform.id),
        ["Nenhum item", "Novo item", "Caçamba · Supermercado"]
    );
    assert_eq!(
        book.app.projects.items(&reform).unwrap()[0].expected,
        MonetaryAmount::cents(8_000)
    );
}

#[test]
fn an_entry_edited_into_a_new_item_becomes_it_with_its_description() {
    let book = book!();
    let reform = book.project("Reforma");
    let stored = book.recorded(&linked(&book, "Caçamba", "", ""));
    book.written(
        &save(&stored),
        &[
            ("description", "Caçamba da obra"),
            ("lineProject0", &reform.id),
            ("lineItem0", "novo"),
        ],
    );
    assert_eq!(
        book.app.projects.items(&reform).unwrap()[0].description,
        "Caçamba da obra"
    );
}

#[test]
fn a_new_item_needs_an_expense() {
    let book = book!();
    let reform = book.project("Reforma");
    let banks = book.bank.parent().unwrap().clone();
    let kind = book.app.accounts.kind("BANK").unwrap().clone();
    let savings = book
        .app
        .accounts
        .create("Poupança", &kind, Some(&banks))
        .unwrap();
    let mut transfer = linked(&book, "Reserva", &reform.id, "novo");
    transfer.retain(|(name, _)| *name != "to0");
    transfer.push(("to0", &savings.id));
    let refused = book.post("/lancamento", &transfer, 422);
    assert_eq!(error(&refused, "lineItem0"), NO_EXPENSE);

    let mut refund = entry("Estorno", &book.market.id, &book.bank.id, "80,00");
    refund.extend([("lineProject0", ""), ("lineItem0", "")]);
    let stored = book.recorded(&refund);
    assert_eq!(
        book.reason(
            &save(&stored),
            &[("lineProject0", &reform.id), ("lineItem0", "novo")],
            "lineItem0"
        ),
        NO_EXPENSE
    );
    assert_eq!(book.uses(&reform), 0);
    assert!(book.app.projects.items(&reform).unwrap().is_empty());
}

#[test]
fn the_lines_of_one_entry_go_to_the_items_of_two_projects() {
    let book = book!();
    let reform = book.project("Reforma");
    let wedding = book.project("Casamento");
    let dumpster = book.project_item(&reform, "Aluguel de caçamba");
    let home = book.market.parent().unwrap().clone();
    let kind = book.app.accounts.kind("EXPENSE").unwrap().clone();
    let feira = book
        .app
        .accounts
        .create("Feira", &kind, Some(&home))
        .unwrap();
    let mut fields = linked(&book, "Compras da semana", &reform.id, &dumpster);
    fields.retain(|(name, _)| *name != "lines");
    fields.extend([
        ("lines", "2"),
        ("from1", book.bank.id.as_str()),
        ("amount1", "30,00"),
        ("to1", feira.id.as_str()),
        ("memo1", "Bolo da festa"),
        ("lineProject1", wedding.id.as_str()),
        ("lineItem1", "novo"),
    ]);
    let stored = book.recorded(&fields);
    assert_eq!(book.uses(&reform), 1);
    assert_eq!(book.uses(&wedding), 1);
    assert_eq!(
        book.app.projects.items(&wedding).unwrap()[0].description,
        "Bolo da festa"
    );
    let labels: Vec<String> = book
        .legs(&stored)
        .iter()
        .map(|leg| text(leg, "projectLabel"))
        .collect();
    assert_eq!(
        labels,
        ["Reforma · Aluguel de caçamba", "Casamento · Bolo da festa"]
    );
}

#[test]
fn a_refusal_of_the_link_goes_to_the_item_of_its_line() {
    let book = book!();
    let reform = book.project("Reforma");
    let mut fields = entry("Duas linhas", &book.bank.id, &book.market.id, "80,00");
    fields.retain(|(name, _)| *name != "lines");
    fields.extend([
        ("lines", "2"),
        ("from1", book.bank.id.as_str()),
        ("amount1", "5,00"),
        ("to1", book.market.id.as_str()),
        ("lineProject1", reform.id.as_str()),
    ]);
    let refused = book.post("/lancamento", &fields, 422);
    assert_eq!(error(&refused, "lineItem1"), CHOOSE);
    assert_eq!(book.uses(&reform), 0);
}

#[test]
fn a_refund_of_an_item_and_a_link_to_a_project_show() {
    let book = book!();
    let purchase = book.shopping();
    let reform = book.project("Reforma");
    let item = book.project_item(&reform, "Cimento");
    book.written(
        &save(&purchase),
        &[("lineProject0", &reform.id), ("lineItem0", &item)],
    );
    book.written(
        &reverse(&purchase),
        &[("refund1", "2,00"), ("reversalDay1", "2027-03-01")],
    );
    let details = book.get(&path(&purchase));
    let first = &list(&details, "legs")[0];
    assert_eq!(text(first, "project"), reform.id);
    assert_eq!(text(first, "item"), item);
    assert_eq!(text(first, "projectLabel"), "Reforma · Cimento");
    let refund = &list(&details, "reversals")[0];
    assert_eq!(text(refund, "kind"), "Reembolso de \"Feijão\"");
}

#[test]
fn a_reversal_goes_on_the_item_of_the_leg_it_gives_back() {
    let book = book!();
    let reform = book.project("Reforma");
    let item = book.project_item(&reform, "Tinta");
    let bought = book.recorded(&linked(&book, "Tinta", &reform.id, &item));
    book.written(
        &reverse(&bought),
        &[("refund0", "80,00"), ("reversalDay0", "2027-02-08")],
    );
    let reversed = book.reload(&bought);
    assert_eq!(reversed.reversals().len(), 2);
    let on = book.app.projects.items_on(&reversed).unwrap();
    assert_eq!(on.len(), reversed.splits.len(), "a leg left the item");
    assert!(on.values().all(|found| found.id == item));
}

#[test]
fn deleting_an_entry_of_a_project_unlinks_it() {
    let book = book!();
    let reform = book.project("Reforma");
    let stored = book.recorded(&linked(&book, "Tinta", &reform.id, "novo"));
    assert_eq!(book.uses(&reform), 1);
    book.written(&format!("{}/excluir", path(&stored)), &[]);
    assert_eq!(book.uses(&reform), 0);
    assert_eq!(book.app.projects.projects().unwrap(), [reform]);
}

#[test]
fn with_the_month_closed_the_link_of_what_it_holds_stays() {
    let book = book!();
    let reform = book.project("Reforma");
    let item = book.project_item(&reform, "Piso");
    let other = book.project_item(&reform, "Rodapé");
    let bought = book.bought(3);
    book.written(
        &save(&bought),
        &[("lineProject0", &reform.id), ("lineItem0", &item)],
    );
    book.close(2027, 2);
    let link = |item: &str| {
        vec![
            ("lineProject0", reform.id.clone()),
            ("lineItem0", item.to_owned()),
        ]
    };
    for fields in [link(&other), link("novo"), link("")] {
        let fields: Vec<(&str, &str)> = fields.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let fields = if fields[1].1.is_empty() {
            vec![("lineProject0", ""), ("lineItem0", "")]
        } else {
            fields
        };
        let reasons = book.reasons(&save(&bought), &fields);
        assert!(
            reasons
                .iter()
                .any(|(_, message)| message.contains("2027/02")),
            "{reasons:?}"
        );
    }
    assert_eq!(text(&book.legs(&bought)[0], "item"), item);
    book.written(
        &save(&bought),
        &[("lineProject0", &reform.id), ("lineItem0", &item)],
    );
}

#[test]
fn an_installment_line_shows_the_project_of_its_entry() {
    let book = book!();
    let reform = book.project("Reforma");
    let item = book.project_item(&reform, "Geladeira");
    let bought = book.bought(3);
    book.written(
        &save(&bought),
        &[("lineProject0", &reform.id), ("lineItem0", &item)],
    );
    let month = book.month("202702");
    let line = &list(&month, "lines")[0];
    let project = line.get("project").unwrap();
    assert_eq!(text(project, "id"), reform.id);
    assert_eq!(text(project, "name"), "Reforma");
}
