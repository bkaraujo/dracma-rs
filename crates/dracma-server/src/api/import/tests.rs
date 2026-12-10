//! `ImportApiTest.java` e `RuleApiTest.java`: o arquivo lido num lote (multipart), a sua revisão (para outra conta
//! também), a confirmação, recusada ao lado das linhas ou gravada toda; e as regras de categoria.

use crate::context::{Dracma, upload_limits};
use crate::testing::{database_or_skip, dracma};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use br_commons::protocol::http::{Method, Request, multipart};
use br_commons::serializer::Node;
use br_commons::web::{Browser, Page, WebServer};
use dracma_accounting::app::{InstallmentPlan, TransactionCreateSpec};
use dracma_accounting::domain::{Account, Transaction, TransactionNature, TransactionSplit};
use dracma_project::domain::{Project, ProjectItem};
use std::collections::HashMap;

/// Flash, a mais recente primeiro: 0, um crédito de uma compra; 1, um nome de regra; 2, um nome do histórico; 3, já no
/// livro.
const CSV: &str = "Data,Hora,Movimentação,Valor,Meio de Pagamento,Saldo
20/10/2026,10:00,ESTORNO LOJA,\"R$ 50,00\",Cartão,\"R$ 963,00\"
19/10/2026,10:00,MERCADO EXEMPLO,\"-R$ 20,00\",Cartão,\"R$ 913,00\"
18/10/2026,10:00,LOJA NOVA,\"-R$ 60,00\",Cartão,\"R$ 933,00\"
17/10/2026,10:00,JA LANCADO,\"-R$ 7,00\",Cartão,\"R$ 993,00\"
";

struct Book {
    app: Dracma,
    server: WebServer,
    flash: Account,
    btg: Account,
    market: Account,
    games: Account,
    purchase: Transaction,
    kitchen: Project,
    painting: ProjectItem,
}

fn root(app: &Dracma, code: &str) -> Account {
    app.accounts
        .roots()
        .unwrap()
        .into_iter()
        .find(|root| root.kind.code == code)
        .unwrap()
}

fn create(app: &Dracma, code: &str, parent: &Account, name: &str) -> Account {
    let kind = app.accounts.kind(code).unwrap().clone();
    app.accounts.create(name, &kind, Some(parent)).unwrap()
}

fn october(day: u8) -> Date {
    Date::new(2026, 10, day).unwrap()
}

fn splits(from: &Account, to: &Account, whole: i64) -> Vec<TransactionSplit> {
    let amount = MonetaryAmount::of_whole(whole);
    vec![
        TransactionSplit::new(from.clone(), TransactionNature::Outgoing, amount),
        TransactionSplit::new(to.clone(), TransactionNature::Incoming, amount),
    ]
}

impl Book {
    fn new(database: br_commons::persistence::sql::DataSource) -> Self {
        let app = dracma(database);
        let banks = create(&app, "ASSET", &root(&app, "ASSET"), "Contas Bancárias");
        let btg = create(&app, "BANK", &banks, "BTG");
        let flash = create(&app, "BANK", &banks, "Flash");
        let expense = root(&app, "EXPENSE");
        let housing = create(&app, "EXPENSE", &expense, "Moradia");
        let market = create(&app, "EXPENSE", &housing, "Supermercado");
        let leisure = create(&app, "EXPENSE", &expense, "Lazer");
        let games = create(&app, "EXPENSE", &leisure, "Games");
        app.rules.create("MERCADO", &market).unwrap();
        let book = |app: &Dracma, name: &str, description: &str, day: u8, whole: i64| {
            let mut spec = TransactionCreateSpec::new(
                description,
                october(day),
                splits(&flash, &games, whole),
            );
            spec.name = Some(name.to_owned());
            app.entries.create(spec, &HashMap::new()).unwrap()
        };
        book(&app, "LOJA NOVA", "Roupa", 1, 15);
        book(&app, "JA LANCADO", "Já", 17, 7);
        let purchase = book(&app, "LOJA", "Loja", 10, 50);
        let kitchen = app.projects.create("Reforma da cozinha").unwrap();
        let painting = app
            .projects
            .create_item(&kitchen, &market, "Pintura", MonetaryAmount::of_whole(100))
            .unwrap();
        let server = app.server(0);
        Self {
            app,
            server,
            flash,
            btg,
            market,
            games,
            purchase,
            kitchen,
            painting,
        }
    }

    fn browser(&self) -> Browser<'_> {
        Browser::new(&self.server).header("Host", "localhost")
    }

    fn get(&self, path: &str) -> Node {
        json(&self.browser().get(&format!("/api{path}")), 200)
    }

    fn post(&self, path: &str, fields: &HashMap<String, String>, status: u16) -> Node {
        let sorted: std::collections::BTreeMap<String, String> =
            fields.clone().into_iter().collect();
        let body = br_commons::lang::json::write(&sorted).unwrap();
        self.post_raw(path, &body, status)
    }

    fn post_raw(&self, path: &str, body: &str, status: u16) -> Node {
        json(
            &self.browser().post_json(&format!("/api{path}"), body),
            status,
        )
    }

    /// O arquivo `content` (de nome `name`) enviado em multipart, com os campos `fields`: o status e o JSON.
    fn upload(&self, fields: &[(&str, &str)], name: &str, content: &[u8]) -> (u16, Node) {
        let boundary = "----dracma-test";
        let mut body = Vec::new();
        for (field, value) in fields {
            body.extend_from_slice(
                format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"\r\n\r\n{value}\r\n").as_bytes(),
            );
        }
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"arquivo\"; filename=\"{name}\"\r\n\
                 Content-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(content);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let content_type = format!("multipart/form-data; boundary={boundary}");
        let upload = multipart::parse(&content_type, &body, &upload_limits()).unwrap();
        let request = Request::new(
            "test",
            Method::Post,
            "/api/importacao",
            vec![
                ("Host".to_owned(), "localhost".to_owned()),
                ("Content-Type".to_owned(), content_type),
            ],
            Vec::new(),
            upload,
        )
        .unwrap();
        let response = self.server.dispatch(&request);
        let _ = request.multipart().delete();
        let text = String::from_utf8_lossy(response.body()).into_owned();
        (
            response.get_status().code(),
            br_commons::lang::json::tree(&text).unwrap().unwrap(),
        )
    }

    /// O lote do arquivo lido.
    fn read(&self, csv: &str) -> String {
        let (status, read) = self.upload(&[], "flash.csv", csv.as_bytes());
        assert_eq!(status, 200, "{read:?}");
        text(&read, "batch")
    }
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

fn list<'a>(node: &'a Node, key: &str) -> &'a [Node] {
    node.get(key).and_then(Node::as_list).unwrap_or_default()
}

fn error(node: &Node, key: &str) -> Option<String> {
    node.get("errors")
        .and_then(|errors| errors.get(key))
        .and_then(Node::scalar_text)
}

fn notice(node: &Node) -> String {
    text(node.get("notice").unwrap(), "text")
}

fn line(fields: &mut HashMap<String, String>, index: usize, values: &[(&str, &str)]) {
    fields.insert(format!("linha.{index}.enviada"), "1".to_owned());
    fields.insert(format!("linha.{index}.importar"), "1".to_owned());
    for (name, value) in values {
        fields.insert(format!("linha.{index}.{name}"), (*value).to_owned());
    }
}

#[test]
fn the_tab_of_the_file_has_nothing_to_read() {
    let book = Book::new(database_or_skip!());
    assert_eq!(book.get("/importacao").as_map().unwrap().len(), 0);
}

#[test]
fn the_file_is_read_into_a_batch_whose_review_has_every_line() {
    let book = Book::new(database_or_skip!());
    let missing = json(
        &book.browser().send(
            Method::Post,
            "/api/importacao",
            &[("Content-Type", "multipart/form-data; boundary=x")],
            b"--x--\r\n".to_vec(),
        ),
        422,
    );
    assert_eq!(error(&missing, "").as_deref(), Some("Escolha o arquivo."));
    let page = book.get(&format!("/importacao/lote/{}", book.read(CSV)));
    assert_eq!(
        text(&page, "account"),
        book.flash.id,
        "the account of the document"
    );
    assert!(
        list(&page, "accounts")
            .iter()
            .any(|option| text(option, "value") == book.btg.id)
    );
    assert!(
        list(&page, "categories")
            .iter()
            .any(|option| text(option, "value") == book.games.id)
    );
    let projects = list(&page, "projects");
    assert_eq!(projects.len(), 1);
    assert_eq!(text(&projects[0], "id"), book.kitchen.id);
    assert_eq!(text(&projects[0], "name"), "Reforma da cozinha");
    let items = list(&projects[0], "items");
    assert_eq!(
        (text(&items[0], "value"), text(&items[0], "label")),
        (book.painting.id.clone(), "Pintura".to_owned())
    );
    assert_eq!(text(page.get("total").unwrap(), "level"), "ok");
    assert_eq!(page.get("done"), Some(&Node::Bool(false)));
    let lines = list(&page, "lines");
    let status: Vec<String> = lines.iter().map(|line| text(line, "status")).collect();
    assert_eq!(status, ["NEW", "NEW", "NEW", "DUPLICATE"]);
    let credit = &lines[0];
    let candidates: Vec<String> = list(credit, "candidates")
        .iter()
        .map(|one| text(one, "id"))
        .collect();
    assert_eq!(
        candidates,
        [format!("{}:0", book.purchase.id)],
        "the purchase of the same value, whole"
    );
    assert_eq!(text(credit.get("amount").unwrap(), "value"), "50.00");
    assert_eq!(
        (text(&lines[1], "source"), text(&lines[1], "category")),
        ("RULE".to_owned(), book.market.id.clone())
    );
    let known = &lines[2];
    assert_eq!(
        (
            text(known, "source"),
            text(known, "category"),
            text(known, "description")
        ),
        (
            "HISTORY".to_owned(),
            book.games.id.clone(),
            "Roupa".to_owned()
        )
    );
    assert_eq!(text(&list(known, "descriptions")[0], "value"), "Roupa");
    assert_eq!(text(&list(known, "history")[0], "name"), "LOJA NOVA");
}

#[test]
fn another_account_reviews_the_batch_again_and_a_batch_gone_is_gone() {
    let book = Book::new(database_or_skip!());
    let batch = book.read(CSV);
    let page = book.get(&format!("/importacao/lote/{batch}?conta={}", book.btg.id));
    assert_eq!(text(&page, "account"), book.btg.id);
    for gone in ["nao-e-um-lote", "00000000-0000-0000-0000-000000000000"] {
        let page = book.get(&format!("/importacao/lote/{gone}"));
        assert!(text(&page, "gone").starts_with("A leitura do arquivo expirou"));
        let confirmed = book.post(&format!("/importacao/lote/{gone}"), &HashMap::new(), 404);
        assert!(notice(&confirmed).starts_with("A leitura do arquivo expirou"));
        assert_eq!(confirmed.get("reload"), Some(&Node::Bool(true)));
    }
}

#[test]
fn the_confirmation_is_refused_beside_its_lines_then_writes_them_all() {
    let book = Book::new(database_or_skip!());
    let batch = format!("/importacao/lote/{}", book.read(CSV));
    assert_eq!(
        error(&book.post_raw(&batch, "[]", 422), "").as_deref(),
        Some("Valor inválido."),
        "not a form"
    );
    let mut fields = HashMap::new();
    for index in 0..3 {
        fields.insert(format!("linha.{index}.enviada"), "1".to_owned());
    }
    assert_eq!(
        error(&book.post(&batch, &fields, 422), "").as_deref(),
        Some("Marque ao menos uma linha para importar.")
    );
    let mut fields = HashMap::new();
    let reversal = format!("{}:0", book.purchase.id);
    line(&mut fields, 0, &[("estorno", &reversal)]);
    line(
        &mut fields,
        1,
        &[
            ("categoria", &book.market.id),
            ("projeto", &book.kitchen.id),
        ],
    );
    let long = "x".repeat(81);
    line(
        &mut fields,
        2,
        &[("categoria", &book.games.id), ("descricao", &long)],
    );
    let item = book.post(&batch, &fields, 422);
    assert_eq!(
        error(&item, "linha.1").as_deref(),
        Some("Escolha o item do projeto.")
    );
    assert_eq!(
        error(&item, "").as_deref(),
        Some("1 linha(s) com problema; nada foi gravado.")
    );
    fields.insert("linha.1.item".to_owned(), book.painting.id.clone());
    let ledger = book.post(&batch, &fields, 422);
    assert!(
        error(&ledger, "")
            .unwrap()
            .starts_with("Nada foi gravado: "),
        "{ledger:?}"
    );
    assert!(
        error(&ledger, "linha.2").unwrap().contains("80"),
        "{ledger:?}"
    );
    assert!(
        book.app
            .entries
            .transactions
            .find(&book.purchase.id)
            .unwrap()
            .unwrap()
            .reversals()
            .is_empty(),
        "rolled back"
    );
    fields.insert("linha.2.descricao".to_owned(), "Camisa".to_owned());
    let written = book.post(&batch, &fields, 200);
    assert_eq!(notice(&written), "3 lançamento(s) importado(s).");
    assert_eq!(written.get("reload"), Some(&Node::Bool(true)));
    let page = book.get(&batch);
    let status: Vec<String> = list(&page, "lines")
        .iter()
        .map(|line| text(line, "status"))
        .collect();
    assert_eq!(status, ["DUPLICATE"; 4]);
    assert_eq!(page.get("done"), Some(&Node::Bool(true)));
    let reversed = book
        .app
        .entries
        .transactions
        .find(&book.purchase.id)
        .unwrap()
        .unwrap();
    assert_eq!(reversed.reversals().len(), 2, "the purchase reversed whole");
    assert_eq!(
        book.app.rules.rules().unwrap()[0].uses,
        1,
        "the rule took one more use"
    );
}

#[test]
fn a_file_refused_says_why_and_a_statement_without_total_says_so() {
    let book = Book::new(database_or_skip!());
    let (status, refused) = book.upload(&[], "", b"x");
    assert_eq!(
        (status, error(&refused, "").as_deref()),
        (422, Some("Escolha o arquivo."))
    );
    let big = vec![b'x'; usize::try_from(crate::context::UPLOAD_MAX).unwrap() + 1];
    let (status, refused) = book.upload(&[], "big.pdf", &big);
    assert_eq!(
        (status, error(&refused, "").as_deref()),
        (422, Some("O arquivo passa do tamanho aceito."))
    );
    let locked = include_bytes!("../../../../br-commons/src/pdf/fixtures/locked_r3.pdf");
    let (status, refused) = book.upload(&[("senha", "errada")], "locked.pdf", locked);
    assert_eq!(
        (status, error(&refused, "").as_deref()),
        (422, Some("Senha do PDF inválida."))
    );
    let (status, refused) = book.upload(&[("senha", "segredo")], "locked.pdf", locked);
    assert_eq!(status, 422);
    assert!(
        error(&refused, "")
            .unwrap()
            .starts_with("Layout não reconhecido."),
        "opened with its password"
    );
    let (_, refused) = book.upload(&[], "x.pdf", b"%PDF-1.7 quebrado");
    assert_eq!(
        error(&refused, "").as_deref(),
        Some("O arquivo não é um PDF, uma planilha nem um CSV legível.")
    );
    let pdf = crate::testing::pdf(&[
        "[105,334] Este é o extrato da sua conta corrente BTG Pactual",
        "[25,137] Extrato de conta corrente",
        "[43,67] Conta:\t[142,176] 123456-7",
        "[43,82] Período do\t[142,231] 01/10/2026 a 31/10/2026",
        "[30,94] 02/10/2026 11h54\t[110,142] Compras\t[175,216] Pix enviado\t[300,328] Livraria Alfa\t[520,555] -R$ 10,00",
    ]
    .join("\n"));
    let (status, read) = book.upload(&[], "btg.pdf", &pdf);
    assert_eq!(status, 200, "{read:?}");
    let page = book.get(&format!("/importacao/lote/{}", text(&read, "batch")));
    assert!(
        text(&page, "file").starts_with("BTG · Extrato · 01/10/2026 a 31/10/2026 · final "),
        "{page:?}"
    );
    assert_eq!(text(&page, "account"), book.btg.id);
    assert_eq!(text(page.get("total").unwrap(), "level"), "none");
    assert!(text(page.get("total").unwrap(), "text").contains("sem total declarado"));
}

#[test]
fn a_credit_lists_what_it_may_give_back() {
    let book = Book::new(database_or_skip!());
    let app = &book.app;
    let mut console =
        TransactionCreateSpec::new("Console", october(12), splits(&book.flash, &book.games, 50));
    console.name = None;
    app.entries.create(console, &HashMap::new()).unwrap();
    let mut magazine = TransactionCreateSpec::new(
        "Compras",
        october(5),
        vec![
            TransactionSplit::new(
                book.flash.clone(),
                TransactionNature::Outgoing,
                MonetaryAmount::of_whole(80),
            ),
            TransactionSplit::full(
                br_commons::strings::uuid(),
                book.games.clone(),
                TransactionNature::Incoming,
                MonetaryAmount::of_whole(60),
                None,
                None,
                None,
                false,
                Some("Fone".to_owned()),
                false,
            ),
            TransactionSplit::full(
                br_commons::strings::uuid(),
                book.market.clone(),
                TransactionNature::Incoming,
                MonetaryAmount::of_whole(20),
                None,
                None,
                None,
                false,
                Some("Cabo".to_owned()),
                false,
            ),
        ],
    );
    magazine.name = Some("MAGAZINE".to_owned());
    app.entries.create(magazine, &HashMap::new()).unwrap();
    let mut installed = TransactionCreateSpec::new(
        "Em 3",
        Date::new(2026, 8, 20).unwrap(),
        splits(&book.flash, &book.games, 150),
    );
    installed.name = Some("PARCELADA".to_owned());
    installed.installments = Some(InstallmentPlan::of(3));
    app.entries.create(installed, &HashMap::new()).unwrap();
    let page = book.get(&format!("/importacao/lote/{}", book.read(CSV)));
    let candidates = list(&list(&page, "lines")[0], "candidates");
    let names: Vec<String> = candidates.iter().map(|one| text(one, "name")).collect();
    assert_eq!(
        names,
        [
            "PARCELADA",
            "Console",
            "LOJA",
            "PARCELADA",
            "PARCELADA",
            "MAGAZINE · Fone"
        ]
    );
    let installments: Vec<String> = candidates
        .iter()
        .map(|one| text(one, "installment"))
        .collect();
    assert_eq!(installments, ["3/3", "", "", "2/3", "1/3", ""]);
    assert_eq!(
        text(candidates.last().unwrap().get("amount").unwrap(), "value"),
        "-60.00"
    );
}

#[test]
fn the_confirmation_refuses_what_the_review_does_not_offer() {
    let book = Book::new(database_or_skip!());
    let batch = format!("/importacao/lote/{}", book.read(CSV));
    let mut fields = HashMap::new();
    // a linha 1, não enviada: como proposta, marcada, com a categoria da sua regra
    line(&mut fields, 0, &[("estorno", "nao-existe")]);
    line(
        &mut fields,
        2,
        &[("categoria", "nao-existe"), ("projeto", "sumiu")],
    );
    let refused = book.post(&batch, &fields, 422);
    assert_eq!(
        error(&refused, "linha.0").as_deref(),
        Some("Escolha de novo a compra estornada.")
    );
    assert_eq!(
        error(&refused, "linha.2").as_deref(),
        Some("Escolha a categoria."),
        "not a category offered"
    );
    assert_eq!(error(&refused, "linha.1"), None);
    fields.insert("linha.2.categoria".to_owned(), book.games.id.clone());
    assert_eq!(
        error(&book.post(&batch, &fields, 422), "linha.2").as_deref(),
        Some("O projeto não está mais disponível.")
    );
    fields.insert("linha.0.importar".to_owned(), String::new());
    fields.insert("linha.2.projeto".to_owned(), String::new());
    assert_eq!(
        notice(&book.post(&batch, &fields, 200)),
        "2 lançamento(s) importado(s).",
        "the line not marked is left out"
    );
}

#[test]
fn a_document_whose_lines_do_not_add_up_to_its_total_imports_nothing() {
    let book = Book::new(database_or_skip!());
    let off = CSV.replace("\"R$ 963,00\"", "\"R$ 964,00\"");
    let batch = format!("/importacao/lote/{}", book.read(&off));
    assert_eq!(text(book.get(&batch).get("total").unwrap(), "level"), "bad");
    assert_eq!(
        error(&book.post(&batch, &HashMap::new(), 422), "").as_deref(),
        Some("A soma das linhas não confere com o total do documento.")
    );
}

/// As regras (`RuleApiTest`).
mod rules {
    use super::*;

    const BASE: &str = "/importacao/regras";

    fn form(prefix: &str, category: &str) -> HashMap<String, String> {
        HashMap::from([
            ("prefixo".to_owned(), prefix.to_owned()),
            ("categoria".to_owned(), category.to_owned()),
        ])
    }

    #[test]
    fn a_rule_is_created_listed_changed_and_deleted() {
        let book = Book::new(database_or_skip!());
        let games = book.games.id.clone();
        let made = book.post(BASE, &form("STEAM", &games), 200);
        assert_eq!(notice(&made), "Regra \"STEAM\" criada.");
        let id = text(&made, "changed");
        let page = book.get(BASE);
        let row = list(&page, "rules")
            .iter()
            .find(|row| text(row, "prefix") == "STEAM")
            .unwrap();
        assert_eq!(
            (text(row, "id"), text(row, "category")),
            (id.clone(), games.clone())
        );
        assert_eq!(
            row.get("uses").and_then(Node::scalar_text).as_deref(),
            Some("0")
        );
        assert!(text(row, "path").ends_with("Lazer › Games"));
        assert!(
            list(&page, "categories")
                .iter()
                .any(|option| text(option, "value") == games)
        );
        assert_eq!(
            notice(&book.post(&format!("{BASE}/{id}"), &form("PAYPAL", &games), 200)),
            "Regra \"PAYPAL\" alterada."
        );
        assert_eq!(
            notice(&book.post(&format!("{BASE}/{id}/excluir"), &HashMap::new(), 200)),
            "Regra \"PAYPAL\" excluída."
        );
        assert_eq!(
            book.app.rules.rules().unwrap().len(),
            1,
            "only MERCADO is left"
        );
    }

    #[test]
    fn out_of_shape_or_refused_comes_beside_the_field() {
        let book = Book::new(database_or_skip!());
        let shape = book.post(BASE, &form("ab", ""), 422);
        assert_eq!(
            error(&shape, "prefixo").as_deref(),
            Some("Use ao menos 3 caracteres.")
        );
        assert_eq!(
            error(&shape, "categoria").as_deref(),
            Some("Escolha a categoria.")
        );
        let blank = book.post(BASE, &form("  ", &book.games.id), 422);
        assert_eq!(
            error(&blank, "prefixo").as_deref(),
            Some("Informe o início do nome.")
        );
        book.post(BASE, &form("STEAM", &book.games.id), 200);
        let repeated = book.post(BASE, &form("steam", &book.games.id), 422);
        assert_eq!(
            error(&repeated, "prefixo").as_deref(),
            Some("Já existe uma regra para \"STEAM\".")
        );
    }

    #[test]
    fn every_rule_of_a_category_is_deleted_at_once() {
        let book = Book::new(database_or_skip!());
        book.post(BASE, &form("STEAM", &book.games.id), 200);
        book.post(BASE, &form("PAYPAL", &book.games.id), 200);
        let deleted = notice(&book.post(
            &format!("{BASE}/categoria/{}/excluir", book.games.id),
            &HashMap::new(),
            200,
        ));
        assert!(
            deleted.starts_with("2 regra(s) de ")
                && deleted.ends_with("Lazer › Games excluída(s)."),
            "{deleted}"
        );
        assert_eq!(book.app.rules.rules().unwrap().len(), 1);
        book.post(
            &format!("{BASE}/categoria/nao-existe/excluir"),
            &HashMap::new(),
            404,
        );
    }

    #[test]
    fn a_rule_no_longer_there_is_gone() {
        let book = Book::new(database_or_skip!());
        book.post(
            &format!("{BASE}/nao-existe"),
            &form("STEAM", &book.games.id),
            404,
        );
        book.post(&format!("{BASE}/nao-existe/excluir"), &HashMap::new(), 404);
    }
}
