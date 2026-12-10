//! `ProjectApiTest.java`: a lista e o projeto mostrado, os seus totais e itens, e cada escrita da tela.

use crate::context::Dracma;
use crate::testing::{database_or_skip, dracma};
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::{DataSource, Value};
use br_commons::serializer::Node;
use br_commons::web::{Browser, Page, WebServer};
use dracma_accounting::domain::Account;
use dracma_project::domain::{Project, ProjectGroup, ProjectItem};

const BASE: &str = "/projetos";

struct Book {
    app: Dracma,
    server: WebServer,
    database: DataSource,
    bank: Account,
    rent: Account,
    market: Account,
    restaurant: Account,
}

impl Book {
    fn new(database: DataSource) -> Self {
        let app = dracma(database.clone());
        let asset = root(&app, "ASSET");
        let banks = create(&app, "ASSET", &asset, "Contas Bancárias");
        let bank = create(&app, "BANK", &banks, "Banco");
        let expense = root(&app, "EXPENSE");
        let housing = create(&app, "EXPENSE", &expense, "Moradia");
        let rent = create(&app, "EXPENSE", &housing, "aluguél");
        let market = create(&app, "EXPENSE", &housing, "Supermercado");
        let food = create(&app, "EXPENSE", &expense, "Alimentação");
        let restaurant = create(&app, "EXPENSE", &food, "Restaurante");
        let server = app.server(0);
        Self {
            app,
            server,
            database,
            bank,
            rent,
            market,
            restaurant,
        }
    }

    fn browser(&self) -> Browser<'_> {
        Browser::new(&self.server).header("Host", "localhost")
    }

    fn get(&self, path: &str) -> Node {
        json(&self.browser().get(&format!("/api{path}")), 200)
    }

    fn status(&self, path: &str) -> u16 {
        self.browser().get(&format!("/api{path}")).code()
    }

    fn post(&self, path: &str, body: &str, status: u16) -> Node {
        json(
            &self.browser().post_json(&format!("/api{path}"), body),
            status,
        )
    }

    fn project(&self, name: &str) -> Project {
        self.app.projects.create(name).unwrap()
    }

    fn group(&self, name: &str) -> ProjectGroup {
        self.app.project_groups.create(name).unwrap()
    }

    fn item(
        &self,
        project: &Project,
        account: &Account,
        description: &str,
        whole: i64,
    ) -> ProjectItem {
        self.app
            .projects
            .create_item(
                project,
                account,
                description,
                MonetaryAmount::of_whole(whole),
            )
            .unwrap()
    }

    /// Um lançamento "Compra" de `whole` do banco para `account` em 05/02/2027, com as pernas em `item` (gravado
    /// direto: a ligação ao gravar o lançamento é da DRC-27).
    fn spend(&self, item: &ProjectItem, account: &Account, whole: i64) {
        let id = br_commons::strings::uuid();
        let now = Value::Timestamp(br_commons::chrono::DateTime::from_epoch_seconds(
            1_790_000_000,
            0,
        ));
        let day = Value::Date(br_commons::chrono::Date::new(2027, 2, 5).unwrap());
        self.database
            .execute(
                "insert into transaction (id_transaction, num_installment_total, dat_posted_on, txt_description, \
                 tms_created_at, tms_updated_at) values ($1, 1, $2, 'Compra', $3, $3)",
                &[id.as_str().into(), day, now.clone()],
            )
            .unwrap();
        for (position, leg, amount) in [(1, &self.bank, -whole), (2, account, whole)] {
            self.database
                .execute(
                    "insert into transaction_split (id_split, cod_transaction, cod_account, num_split, dec_amount, \
                     cod_item, tms_created_at, tms_updated_at) values ($1, $2, $3, $4, cast($5 as numeric), $6, $7, $7)",
                    &[
                        br_commons::strings::uuid().into(),
                        id.as_str().into(),
                        leg.id.as_str().into(),
                        Value::Int(position),
                        amount.to_string().into(),
                        item.id.as_str().into(),
                        now.clone(),
                    ],
                )
                .unwrap();
        }
    }

    fn panel(&self, project: &Project) -> Node {
        self.get(&items(project)).get("panel").unwrap().clone()
    }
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

fn items(project: &Project) -> String {
    format!("{BASE}/{}/itens", project.id)
}

fn item(project: &Project, item: &ProjectItem) -> String {
    format!("{}/{}", items(project), item.id)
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

fn flag(node: &Node, key: &str) -> bool {
    match node.get(key) {
        Some(Node::Bool(flag)) => *flag,
        other => panic!("{key}: {other:?}"),
    }
}

fn list<'a>(node: &'a Node, key: &str) -> &'a [Node] {
    match node.get(key) {
        Some(Node::List(items)) => items,
        other => panic!("{key}: {other:?}"),
    }
}

fn texts(node: &Node, key: &str, field: &str) -> Vec<String> {
    list(node, key)
        .iter()
        .map(|item| text(item, field))
        .collect()
}

fn notice(node: &Node) -> String {
    text(node.get("notice").unwrap(), "text")
}

fn error(node: &Node, field: &str) -> String {
    text(node.get("errors").unwrap(), field)
}

fn named<'a>(page: &'a Node, group: &str) -> &'a Node {
    list(page, "groups")
        .iter()
        .find(|one| text(one, "name") == group)
        .unwrap()
}

fn is_null(node: &Node, key: &str) -> bool {
    matches!(node.get(key), Some(Node::Null))
}

#[test]
fn without_a_project_there_is_no_panel() {
    let book = Book::new(database_or_skip!());
    book.group("Viagens");
    let page = book.get(BASE);
    assert!(is_null(&page, "panel"));
    assert_eq!(text(&page, "address"), BASE);
    assert!(!flag(named(&page, "Viagens"), "open"));
}

#[test]
fn the_list_has_the_ungrouped_first_then_the_groups_and_the_project_of_the_path_is_shown() {
    let book = Book::new(database_or_skip!());
    let reform = book.project("Reforma");
    let wedding = book.project("Casamento de nome comprido que a lista corta");
    let trips = book.group("Viagens");
    book.group("Vazio");
    book.app
        .project_groups
        .assign(&wedding, Some(&trips))
        .unwrap();

    let first = book.get(BASE);
    assert_eq!(text(&first, "address"), items(&reform));
    assert_eq!(texts(&first, "ungrouped", "name"), ["Reforma"]);
    assert!(!flag(named(&first, "Viagens"), "open"));
    assert!(list(named(&first, "Vazio"), "members").is_empty());

    let shown = book.get(&items(&wedding));
    let member = &list(named(&shown, "Viagens"), "members")[0];
    assert!(flag(member, "current"));
    assert_eq!(
        text(member, "title"),
        wedding.name,
        "a long name is whole on hover"
    );
    assert_eq!(text(member, "move"), format!("{BASE}/{}/grupo", wedding.id));
    assert!(flag(named(&shown, "Viagens"), "open"));
    assert_eq!(text(&list(&shown, "ungrouped")[0], "title"), "");
    let gone = book.get(&format!("{BASE}/{}", br_commons::strings::uuid()));
    assert_eq!(
        text(&gone, "address"),
        items(&reform),
        "a project gone gives way"
    );
}

#[test]
fn the_panel_has_the_totals_by_group_and_the_items() {
    let book = Book::new(database_or_skip!());
    let reform = book.project("Reforma");
    let empty = book.panel(&reform);
    assert!(is_null(&empty, "totals"));
    assert_eq!(text(&empty, "count"), "Itens do projeto");

    let paint = book.item(&reform, &book.rent, "Tinta", 100);
    let lunch = book.item(&reform, &book.restaurant, "Almoço", 10);
    book.item(&reform, &book.market, "Feira", 50);
    book.spend(&paint, &book.rent, 40);
    book.spend(&paint, &book.rent, 20);
    book.spend(&lunch, &book.restaurant, 30);

    let panel = book.panel(&reform);
    assert_eq!(
        text(&panel, "count"),
        "Itens do projeto · 3 itens, 2 com lançamentos"
    );
    let totals = panel.get("totals").unwrap();
    let signs = texts(totals, "groups", "sign");
    assert!(signs.contains(&"neg".to_owned()) && signs.contains(&"pos".to_owned()));
    let food = list(totals, "groups")
        .iter()
        .find(|row| text(row, "label") == "Alimentação")
        .unwrap();
    assert!(flag(food, "over"));
    assert_eq!(text(food, "width"), "100");
    let housing = list(totals, "groups")
        .iter()
        .find(|row| text(row, "label") == "Moradia")
        .unwrap();
    assert_eq!(text(housing, "width"), "40");
    assert_eq!(text(housing, "balance"), "90,00");
    let all = totals.get("total").unwrap();
    assert_eq!(text(all, "label"), "Total");
    assert_eq!(text(all, "expected"), "160,00");
    assert_eq!(text(all, "used"), "90,00");

    let rows = list(&panel, "items");
    assert_eq!(text(&rows[0], "category"), "Moradia › aluguél");
    assert_eq!(text(&rows[0], "description"), "Tinta (2 lanç.)");
    assert_eq!(text(&rows[0], "name"), "Tinta");
    assert!(flag(&rows[2], "none"));
    assert_eq!(text(&panel, "expected"), "160,00");
    assert_eq!(text(&panel, "used"), "90,00");

    book.item(&reform, &book.restaurant, "Jantar", 20);
    let panel = book.panel(&reform);
    let even = list(panel.get("totals").unwrap(), "groups")
        .iter()
        .find(|row| text(row, "label") == "Alimentação")
        .unwrap();
    assert_eq!(text(even, "sign"), "", "nothing left nor over");
    let page = book.get(BASE);
    assert_eq!(text(&list(&page, "ungrouped")[0], "expected"), "180,00");
}

#[test]
fn a_project_is_created_in_a_group_edited_and_deleted() {
    let book = Book::new(database_or_skip!());
    let trips = book.group("Viagens");
    let form = book.get(&format!("{BASE}/novo"));
    assert_eq!(texts(&form, "groups", "label"), ["Sem grupo", "Viagens"]);

    let blank = book.post(BASE, r#"{"name":" "}"#, 422);
    assert_eq!(error(&blank, "name"), "Obrigatório.");
    assert!(!error(&book.post(BASE, "[1]", 422), "").is_empty());
    let written = book.post(
        BASE,
        &format!(r#"{{"name":"Reforma","group":"{}"}}"#, trips.id),
        200,
    );
    assert_eq!(notice(&written), "Projeto \"Reforma\" criado.");
    let reform = book.app.projects.projects().unwrap().remove(0);
    assert_eq!(text(written.get("notice").unwrap(), "href"), items(&reform));
    assert!(!error(&book.post(BASE, r#"{"name":"Reforma"}"#, 422), "name").is_empty());

    let path = format!("{BASE}/{}", reform.id);
    let edition = book.get(&format!("{path}/editar"));
    let values = edition.get("values").unwrap();
    assert_eq!(
        (text(values, "name"), text(values, "group")),
        ("Reforma".to_owned(), trips.id.clone())
    );
    let updated = book.post(
        &format!("{path}/editar"),
        r#"{"name":"Obra","group":""}"#,
        200,
    );
    assert_eq!(notice(&updated), "Projeto \"Obra\" atualizado.");
    assert_eq!(
        text(
            book.get(&format!("{path}/editar")).get("values").unwrap(),
            "group"
        ),
        ""
    );

    assert_eq!(
        list(&book.get(&format!("{path}/excluir")), "texts").len(),
        1
    );
    let paint = book.item(&reform, &book.rent, "Tinta", 100);
    book.spend(&paint, &book.rent, 40);
    let confirmation = book.get(&format!("{path}/excluir"));
    assert_eq!(list(&confirmation, "texts").len(), 2);
    assert_eq!(
        notice(&book.post(&format!("{path}/excluir"), "{}", 200)),
        "Projeto \"Obra\" excluído."
    );
    assert_eq!(book.status(&format!("{path}/editar")), 404);
}

#[test]
fn a_group_is_created_edited_and_deleted_and_a_project_moves_in_and_out() {
    let book = Book::new(database_or_skip!());
    let groups = format!("{BASE}/grupos");
    assert_eq!(
        text(
            book.get(&format!("{groups}/novo")).get("values").unwrap(),
            "name"
        ),
        ""
    );
    assert_eq!(
        error(&book.post(&groups, r#"{"name":""}"#, 422), "name"),
        "Obrigatório."
    );
    assert!(!error(&book.post(&groups, "[1]", 422), "").is_empty());
    assert_eq!(
        notice(&book.post(&groups, r#"{"name":"Viagens"}"#, 200)),
        "Grupo \"Viagens\" criado."
    );
    assert!(!error(&book.post(&groups, r#"{"name":"Viagens"}"#, 422), "name").is_empty());
    let trips = book.app.project_groups.groups().unwrap().remove(0);
    let path = format!("{groups}/{}", trips.id);

    assert_eq!(
        text(
            book.get(&format!("{path}/editar")).get("values").unwrap(),
            "name"
        ),
        "Viagens"
    );
    assert_eq!(
        notice(&book.post(&format!("{path}/editar"), r#"{"name":"Passeios"}"#, 200)),
        "Grupo \"Passeios\" atualizado."
    );

    let reform = book.project("Reforma");
    let target = format!("{BASE}/{}/grupo", reform.id);
    assert!(
        notice(&book.post(&target, &format!(r#"{{"group":"{}"}}"#, trips.id), 200))
            .contains("Passeios")
    );
    assert!(notice(&book.post(&target, r#"{"group":""}"#, 200)).contains("Reforma"));
    book.post(
        &target,
        &format!(r#"{{"group":"{}"}}"#, br_commons::strings::uuid()),
        404,
    );
    book.post(&target, "[1]", 404);

    assert_eq!(
        list(&book.get(&format!("{path}/excluir")), "texts"),
        [Node::Text(
            "O grupo \"Passeios\" será excluído; os projetos dele ficam sem grupo.".to_owned()
        )]
    );
    assert_eq!(
        notice(&book.post(&format!("{path}/excluir"), "{}", 200)),
        "Grupo \"Passeios\" excluído."
    );
    assert_eq!(book.status(&format!("{path}/editar")), 404);
}

#[test]
fn an_item_is_created_edited_unlinked_and_deleted() {
    let book = Book::new(database_or_skip!());
    let reform = book.project("Reforma");
    let other = book.project("Outro");
    let blank = book.get(&format!("{}/novo", items(&reform)));
    assert!(is_null(&blank, "entries"));
    assert!(!list(&blank, "accounts").is_empty());
    assert!(texts(&blank, "accounts", "label").contains(&"Moradia › aluguél".to_owned()));
    assert!(texts(&blank, "accounts", "label").contains(&"Moradia".to_owned()));

    let refused = book.post(
        &items(&reform),
        r#"{"description":"","account":"nada","expected":"-1"}"#,
        422,
    );
    assert_eq!(error(&refused, "description"), "Obrigatório.");
    assert_eq!(error(&refused, "account"), "Valor inválido.");
    assert_eq!(error(&refused, "expected"), "Valor inválido.");
    assert!(!error(&book.post(&items(&reform), "[1]", 422), "").is_empty());
    let ruled = book.post(
        &items(&reform),
        &format!(
            r#"{{"description":"T","account":"{}","expected":"10,00"}}"#,
            book.rent.id
        ),
        422,
    );
    assert_eq!(
        error(&ruled, "description"),
        "O nome do item deve ter ao menos 2 caracteres",
        "the rule of the use case beside its field"
    );

    let created = book.post(
        &items(&reform),
        &format!(
            r#"{{"description":"Tinta","account":"{}","expected":"1.100,00"}}"#,
            book.rent.id
        ),
        200,
    );
    assert_eq!(notice(&created), "Item \"Tinta\" criado.");
    let paint = book.app.projects.items(&reform).unwrap().remove(0);
    assert_eq!(paint.expected, MonetaryAmount::of_whole(1_100));
    assert_eq!(
        list(
            &book.get(&format!("{}/excluir", item(&reform, &paint))),
            "texts"
        ),
        [Node::Text(
            "O item \"Tinta\" será excluído do projeto.".to_owned()
        )]
    );

    book.spend(&paint, &book.rent, 40);
    let edition = book.get(&format!("{}/editar", item(&reform, &paint)));
    assert_eq!(text(edition.get("values").unwrap(), "expected"), "1.100,00");
    let entries = list(&edition, "entries");
    assert_eq!(text(&entries[0], "day"), "05/02/2027");
    assert_eq!(text(&entries[0], "description"), "Compra");
    assert_eq!(text(&entries[0], "amount"), "40,00");
    let first = text(&entries[0], "id");
    let deletion = book.get(&format!("{}/excluir", item(&reform, &paint)));
    assert_eq!(list(&deletion, "texts").len(), 2);
    book.spend(&paint, &book.rent, 20);
    let deletion = book.get(&format!("{}/excluir", item(&reform, &paint)));
    assert!(matches!(&list(&deletion, "texts")[1], Node::Text(text) if text.contains('2')));

    assert_eq!(
        notice(&book.post(
            &format!("{}/editar", item(&reform, &paint)),
            &format!(
                r#"{{"description":"Pintura","account":"{}","expected":"90,00"}}"#,
                book.rent.id
            ),
            200
        )),
        "Item \"Pintura\" atualizado."
    );
    let unlinked = book.post(
        &format!("{}/desvincular/{first}", item(&reform, &paint)),
        "{}",
        200,
    );
    assert_eq!(list(&unlinked, "entries").len(), 1);

    assert_eq!(
        book.status(&format!("{}/editar", item(&other, &paint))),
        404,
        "an item of another project"
    );
    assert_eq!(
        notice(&book.post(&format!("{}/excluir", item(&reform, &paint)), "{}", 200)),
        "Item \"Pintura\" excluído."
    );
    assert_eq!(
        book.status(&format!("{}/editar", item(&reform, &paint))),
        404
    );
}
