//! O plano de contas (`AccountApi.java`): `GET /api/contas` é a árvore; os formulários de conta nova, de subconta de
//! um grupo e de edição; a inativação de uma conta e a sua exclusão, que pergunta para onde vão os lançamentos. Uma
//! escrita devolve o aviso e o id da conta gravada, que a árvore marca.

use super::tree::{self, AccountBranch, kind_label, label};
use super::{Choice, JsonBody, Notice};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::json_record;
use br_commons::protocol::http::Response;
use br_commons::serializer::{Map, Node, ToJson};
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::{AccountUseCase, LedgerUseCase};
use dracma_accounting::domain::Account;
use std::collections::BTreeMap;

/// A tela das contas.
const BASE: &str = "/contas";
/// O campo do nome.
const NAME: &str = "name";
/// O campo do tipo.
const TYPE: &str = "type";
/// O campo do pai.
const PARENT: &str = "parent";
/// O campo da conta que recebe os lançamentos de uma excluída.
const REBASE: &str = "rebase";

/// O campo de cada recusa do caso de uso; outra, do formulário todo.
const FIELD_OF_RULE: &[(&str, &str)] = &[
    ("account.name.min_length", NAME),
    ("account.name.duplicate", NAME),
    ("account.parent.required", PARENT),
    ("account.parent.not_accounting", PARENT),
    ("account.parent.cycle", PARENT),
];

/// As recusas da exclusão que são da escolha da conta; outra, do formulário todo.
const REBASE_RULES: &[(&str, &str)] = &[
    ("account.rebase.required", REBASE),
    ("account.rebase.within", REBASE),
    ("account.rebase.not_ledger", REBASE),
    ("account.rebase.inactive", REBASE),
    ("account.not_found", REBASE),
];

/// As rotas do plano de contas.
pub struct AccountApi {
    accounts: AccountUseCase,
    ledger: LedgerUseCase,
}

impl AccountApi {
    /// Sobre o plano e o livro.
    pub fn new(accounts: AccountUseCase, ledger: LedgerUseCase) -> Self {
        Self { accounts, ledger }
    }
}

/// Uma rota sobre o plano e o livro.
fn route(
    api: &AccountApi,
    handler: fn(&AccountUseCase, &LedgerUseCase, &WebRequest<'_>) -> Response,
) -> impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static {
    let accounts = api.accounts.clone();
    let ledger = api.ledger.clone();
    move |request| handler(&accounts, &ledger, request)
}

impl WebResource for AccountApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        vec![
            super::get(BASE, route(self, |accounts, _, _| chart(accounts))),
            super::get(
                &format!("{BASE}/novo"),
                route(self, |accounts, _, _| new(accounts)),
            ),
            super::post(
                BASE,
                route(self, |accounts, _, request| create(accounts, request)),
            ),
            super::get(
                &format!("{BASE}/{{id}}/novo"),
                route(self, |accounts, _, request| child(accounts, request)),
            ),
            super::get(
                &format!("{BASE}/{{id}}/editar"),
                route(self, |accounts, _, request| edition(accounts, request)),
            ),
            super::post(
                &format!("{BASE}/{{id}}/editar"),
                route(self, |accounts, _, request| update(accounts, request)),
            ),
            super::post(
                &format!("{BASE}/{{id}}/inativar"),
                route(self, |accounts, ledger, request| {
                    freeze(accounts, ledger, request, true)
                }),
            ),
            super::post(
                &format!("{BASE}/{{id}}/ativar"),
                route(self, |accounts, ledger, request| {
                    freeze(accounts, ledger, request, false)
                }),
            ),
            super::get(&format!("{BASE}/{{id}}/excluir"), route(self, deletion)),
            super::post(
                &format!("{BASE}/{{id}}/excluir"),
                route(self, |accounts, _, request| delete(accounts, request)),
            ),
        ]
    }
}

/// A árvore, uma linha por conta, em profundidade.
struct Chart {
    rows: Vec<Row>,
}

impl ToJson for Chart {
    fn to_json(&self) -> Node {
        let mut map = Map::new();
        map.insert("rows", self.rows.to_json());
        Node::Map(map)
    }
}

/// Uma linha da árvore: o que o recolher e o filtro leem, e quais ações a linha tem. `group`: pode ter subcontas;
/// `editable`: não é raiz; `freeze`: `own`, `inherited` de uma conta acima, ou `none`.
struct Row {
    id: String,
    parent: String,
    depth: usize,
    name: String,
    label: String,
    branch: bool,
    kind: String,
    inactive: bool,
    group: bool,
    editable: bool,
    freeze: &'static str,
}

impl ToJson for Row {
    fn to_json(&self) -> Node {
        let mut map = Map::new();
        map.insert("id", self.id.to_json());
        map.insert("parent", self.parent.to_json());
        map.insert(
            "depth",
            Node::Int(i64::try_from(self.depth).unwrap_or(i64::MAX)),
        );
        map.insert("name", self.name.to_json());
        map.insert("label", self.label.to_json());
        map.insert("branch", Node::Bool(self.branch));
        map.insert("type", self.kind.to_json());
        map.insert("inactive", Node::Bool(self.inactive));
        map.insert("group", Node::Bool(self.group));
        map.insert("editable", Node::Bool(self.editable));
        map.insert("freeze", self.freeze.to_json());
        Node::Map(map)
    }
}

/// O formulário de uma conta: os valores de partida, os tipos e os pais a escolher.
struct Form {
    values: BTreeMap<String, String>,
    types: Vec<Choice>,
    parents: Vec<Choice>,
}
json_record!(Form {
    values,
    types,
    parents
});

/// A confirmação de uma exclusão.
struct Deletion {
    path: String,
    below: Vec<String>,
    transactions: i64,
    targets: Vec<Choice>,
}
json_record!(Deletion {
    path,
    below,
    transactions,
    targets
});

fn row(branch: &AccountBranch) -> Row {
    let account = &branch.account;
    let freeze = if account.inactive {
        "own"
    } else if account.frozen() {
        "inherited"
    } else {
        "none"
    };
    Row {
        id: account.id.clone(),
        parent: account
            .parent()
            .map(|parent| parent.id.clone())
            .unwrap_or_default(),
        depth: branch.depth,
        name: account.name.clone(),
        label: label(account),
        branch: branch.parent,
        kind: kind_label(&account.kind.code),
        inactive: account.frozen(),
        group: account.is_group(),
        editable: !account.is_root(),
        freeze,
    }
}

fn chart(accounts: &AccountUseCase) -> Response {
    match tree::of(accounts) {
        Ok(tree) => super::ok(&Chart {
            rows: tree.iter().map(row).collect(),
        }),
        Err(error) => super::failure(&error),
    }
}

/// O formulário de uma conta: os valores de partida, os tipos, e os grupos de `tree` que passam em `parent`.
fn form(
    accounts: &AccountUseCase,
    values: BTreeMap<String, String>,
    tree: &[AccountBranch],
    parent: impl Fn(&AccountBranch) -> bool,
) -> Response {
    let types = accounts
        .types()
        .iter()
        .map(|kind| Choice {
            value: kind.code.clone(),
            label: kind_label(&kind.code),
        })
        .collect();
    let parents = tree
        .iter()
        .filter(|branch| parent(branch) && branch.account.is_group())
        .map(AccountBranch::choice)
        .collect();
    super::ok(&Form {
        values,
        types,
        parents,
    })
}

fn new(accounts: &AccountUseCase) -> Response {
    match tree::of(accounts) {
        Ok(tree) => form(accounts, BTreeMap::new(), &tree, |_| true),
        Err(error) => super::failure(&error),
    }
}

/// O formulário de uma subconta do grupo `id`, que vem como pai e lhe empresta o tipo.
fn child(accounts: &AccountUseCase, request: &WebRequest<'_>) -> Response {
    let tree = match tree::of(accounts) {
        Ok(tree) => tree,
        Err(error) => return super::failure(&error),
    };
    let Some(group) = tree::branch(request, &tree).filter(|branch| branch.account.is_group())
    else {
        return super::gone();
    };
    let values = BTreeMap::from([
        (TYPE.to_owned(), group.account.kind.code.clone()),
        (PARENT.to_owned(), group.account.id.clone()),
    ]);
    form(accounts, values, &tree, |_| true)
}

/// O formulário de edição de `id`: os pais oferecidos são todo grupo menos ele e os abaixo dele. Uma raiz não é editada.
fn edition(accounts: &AccountUseCase, request: &WebRequest<'_>) -> Response {
    let tree = match tree::of(accounts) {
        Ok(tree) => tree,
        Err(error) => return super::failure(&error),
    };
    let Some(branch) = tree::branch(request, &tree) else {
        return super::gone();
    };
    let account = &branch.account;
    let Some(parent) = account.parent() else {
        return super::gone();
    };
    let values = BTreeMap::from([
        (NAME.to_owned(), account.name.clone()),
        (TYPE.to_owned(), account.kind.code.clone()),
        (PARENT.to_owned(), parent.id.clone()),
    ]);
    form(accounts, values, &tree, |candidate| {
        !candidate.account.within(account)
    })
}

/// Os campos do formulário: os três obrigatórios, o tipo um dos conhecidos, o pai uma conta de `tree`. A mensagem de
/// cada campo em erro, e o pai escolhido.
fn check<'a>(
    accounts: &AccountUseCase,
    body: &JsonBody,
    tree: &'a [AccountBranch],
) -> (BTreeMap<String, String>, Option<&'a Account>) {
    let mut errors = BTreeMap::new();
    for field in [NAME, TYPE, PARENT] {
        if body.value(field).is_empty() {
            errors.insert(field.to_owned(), string("forms.common.required", &[]));
        }
    }
    if accounts.kind(&body.value(TYPE)).is_none() {
        errors
            .entry(TYPE.to_owned())
            .or_insert_with(|| string("forms.common.invalid", &[]));
    }
    let id = body.value(PARENT);
    let parent = tree::find(tree, &id).map(|branch| &branch.account);
    if !id.is_empty() && parent.is_none() {
        errors
            .entry(PARENT.to_owned())
            .or_insert_with(|| string("forms.common.invalid", &[]));
    }
    (errors, parent)
}

/// Confere os campos e cria a conta; cada recusa volta ao lado do seu campo.
fn create(accounts: &AccountUseCase, request: &WebRequest<'_>) -> Response {
    let body = JsonBody::of(request);
    let tree = match tree::of(accounts) {
        Ok(tree) => tree,
        Err(error) => return super::failure(&error),
    };
    let (errors, parent) = check(accounts, &body, &tree);
    let Some(kind) = accounts
        .kind(&body.value(TYPE))
        .filter(|_| errors.is_empty())
    else {
        return super::invalid(errors);
    };
    match accounts.create(&body.value(NAME), kind, parent) {
        Ok(account) => super::written(
            Notice::info(string(
                "forms.account.created",
                &[account.name.as_str().into()],
            )),
            Some(account.id),
        ),
        Err(error) => super::refused(&error, FIELD_OF_RULE),
    }
}

/// Confere os campos e renomeia, muda o tipo ou o pai da conta.
fn update(accounts: &AccountUseCase, request: &WebRequest<'_>) -> Response {
    let tree = match tree::of(accounts) {
        Ok(tree) => tree,
        Err(error) => return super::failure(&error),
    };
    let Some(branch) = tree::branch(request, &tree).filter(|branch| !branch.account.is_root())
    else {
        return super::gone();
    };
    let body = JsonBody::of(request);
    let (errors, parent) = check(accounts, &body, &tree);
    let (Some(kind), Some(parent), true) =
        (accounts.kind(&body.value(TYPE)), parent, errors.is_empty())
    else {
        return super::invalid(errors);
    };
    let name = body.value(NAME);
    let name = name.trim();
    match accounts.update(&branch.account, Some(parent), name, kind) {
        Ok(account) => super::written(
            Notice::info(string("forms.account.updated", &[name.into()])),
            Some(account.id),
        ),
        Err(error) => super::refused(&error, FIELD_OF_RULE),
    }
}

/// Inativa a conta com as abaixo dela, ou tira a sua própria inativação; recusada, como uma raiz, ela some.
fn freeze(
    accounts: &AccountUseCase,
    ledger: &LedgerUseCase,
    request: &WebRequest<'_>,
    inactive: bool,
) -> Response {
    let tree = match tree::of(accounts) {
        Ok(tree) => tree,
        Err(error) => return super::failure(&error),
    };
    let Some(branch) = tree::branch(request, &tree) else {
        return super::gone();
    };
    match ledger.inactivate(&branch.account, inactive) {
        Ok(account) => {
            let key = if inactive {
                "forms.account.deactivated"
            } else {
                "forms.account.activated"
            };
            super::written(
                Notice::info(string(key, &[account.name.as_str().into()])),
                Some(account.id),
            )
        }
        Err(error @ BusinessError::Infrastructure(_)) => super::failure(&error),
        Err(_) => super::gone(),
    }
}

/// A confirmação da exclusão: o caminho da conta, as subcontas que vão com ela e, quando tem lançamentos, quantos e as
/// contas para onde podem ir: qualquer uma ativa fora dela que agrupe e não seja grupo.
fn deletion(
    accounts: &AccountUseCase,
    ledger: &LedgerUseCase,
    request: &WebRequest<'_>,
) -> Response {
    let tree = match tree::of(accounts) {
        Ok(tree) => tree,
        Err(error) => return super::failure(&error),
    };
    let Some(branch) = tree::branch(request, &tree) else {
        return super::gone();
    };
    let account = &branch.account;
    let below = tree::below(&tree, branch)
        .iter()
        .map(|branch| branch.path.clone())
        .collect();
    let count = match ledger.transactions(account) {
        Ok(count) => count,
        Err(error) => return super::failure(&error),
    };
    let targets = if count == 0 {
        Vec::new()
    } else {
        tree.iter()
            .filter(|candidate| !candidate.parent && candidate.account.is_group())
            .filter(|candidate| !candidate.account.within(account) && !candidate.account.frozen())
            .map(AccountBranch::choice)
            .collect()
    };
    super::ok(&Deletion {
        path: branch.path.clone(),
        below,
        transactions: count,
        targets,
    })
}

/// Move os lançamentos, então exclui a conta e as subcontas.
fn delete(accounts: &AccountUseCase, request: &WebRequest<'_>) -> Response {
    let tree = match tree::of(accounts) {
        Ok(tree) => tree,
        Err(error) => return super::failure(&error),
    };
    let Some(branch) = tree::branch(request, &tree) else {
        return super::gone();
    };
    let chosen = JsonBody::of(request).value(REBASE);
    let rebase = tree::find(&tree, &chosen).map(|branch| &branch.account);
    if !chosen.is_empty() && rebase.is_none() {
        return super::invalid_field(REBASE, string("forms.common.invalid", &[]));
    }
    match accounts.delete(&branch.account, rebase) {
        Ok(()) => super::written(
            Notice::info(string(
                "forms.account.deleted",
                &[branch.account.name.as_str().into()],
            )),
            None,
        ),
        Err(error) => super::refused(&error, REBASE_RULES),
    }
}

/// `AccountApiTest.java`: a árvore, os formulários de conta nova, de subconta e de edição, a inativação e a exclusão,
/// que pergunta para onde vão os lançamentos.
#[cfg(test)]
mod tests {
    use crate::context::Dracma;
    use crate::testing::{database_or_skip, dracma};
    use br_commons::persistence::sql::{DataSource, Value};
    use br_commons::protocol::http::Method;
    use br_commons::serializer::Node;
    use br_commons::web::{Browser, Page, WebServer};
    use dracma_accounting::domain::Account;

    const GONE: &str = "O item não existe mais.";

    struct Book {
        app: Dracma,
        server: WebServer,
        database: DataSource,
        asset: Account,
        group: Account,
        bank: Account,
    }

    impl Book {
        /// O plano da `AbstractBookTest` que estes testes leem.
        fn new(database: DataSource) -> Self {
            let app = dracma(database.clone());
            let asset = root(&app, "ASSET");
            let group = create(&app, "ASSET", &asset, "Contas Bancárias");
            let bank = create(&app, "BANK", &group, "Banco A");
            let expense = root(&app, "EXPENSE");
            let leisure = create(&app, "EXPENSE", &expense, "Lazer");
            create(&app, "EXPENSE", &leisure, "Games");
            create(&app, "EXPENSE", &leisure, "Passeios");
            let home = create(&app, "EXPENSE", &expense, "Moradia");
            create(&app, "EXPENSE", &home, "Supermercado");
            let server = app.server(0);
            Self {
                app,
                server,
                database,
                asset,
                group,
                bank,
            }
        }

        fn browser(&self) -> Browser<'_> {
            Browser::new(&self.server).header("Host", "localhost")
        }

        fn find(&self, path: &[&str]) -> Option<Account> {
            let mut found = self
                .app
                .accounts
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.name == path[0]);
            for name in &path[1..] {
                found = found.and_then(|account| {
                    self.app
                        .accounts
                        .children(&account)
                        .unwrap()
                        .into_iter()
                        .find(|child| child.name == *name)
                });
            }
            found
        }

        fn get(&self, path: &str) -> Node {
            json(&self.browser().get(&format!("/api{path}")), 200)
        }

        fn post(&self, path: &str, body: &str, status: u16) -> Node {
            json(
                &self.browser().post_json(&format!("/api{path}"), body),
                status,
            )
        }

        fn row(&self, account: &Account) -> Node {
            match self.get("/contas").get("rows") {
                Some(Node::List(rows)) => rows
                    .iter()
                    .find(|row| text(row, "id") == account.id)
                    .cloned()
                    .unwrap(),
                other => panic!("{other:?}"),
            }
        }

        /// Um lançamento de 50 de `from` para `to`, gravado direto (o caso de uso de lançamentos vem na DRC-23).
        fn entry(&self, from: &Account, to: &Account) {
            let id = br_commons::strings::uuid();
            let now = Value::Timestamp(br_commons::chrono::DateTime::from_epoch_seconds(
                1_790_000_000,
                0,
            ));
            let day = Value::Date(br_commons::chrono::Date::new(2026, 10, 15).unwrap());
            self.database
                .execute(
                    "insert into transaction (id_transaction, num_installment_total, dat_posted_on, txt_description, \
                     tms_created_at, tms_updated_at) values ($1, 1, $2, 'Jogo', $3, $3)",
                    &[id.as_str().into(), day, now.clone()],
                )
                .unwrap();
            for (position, account, amount) in [(1, from, "-50"), (2, to, "50")] {
                self.database
                    .execute(
                        "insert into transaction_split (id_split, cod_transaction, cod_account, num_split, dec_amount, \
                         tms_created_at, tms_updated_at) values ($1, $2, $3, $4, cast($5 as numeric), $6, $6)",
                        &[
                            br_commons::strings::uuid().into(),
                            id.as_str().into(),
                            account.id.as_str().into(),
                            Value::Int(position),
                            amount.into(),
                            now.clone(),
                        ],
                    )
                    .unwrap();
            }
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

    fn values(node: &Node, key: &str, field: &str) -> Vec<String> {
        list(node, key)
            .iter()
            .map(|item| text(item, field))
            .collect()
    }

    fn account(name: &str, kind: &str, parent: &Account) -> String {
        format!(
            r#"{{"name":"{name}","type":"{kind}","parent":"{}"}}"#,
            parent.id
        )
    }

    #[test]
    fn the_tree_has_every_account_with_its_place_and_actions() {
        let book = Book::new(database_or_skip!());
        let page = book.browser().get("/api/contas");
        assert_eq!(page.header("Cache-Control"), Some("no-store"));

        let root = book.row(&book.asset);
        assert_eq!(text(&root, "parent"), "");
        assert_eq!(root.get("depth"), Some(&Node::Int(0)));
        assert_eq!(text(&root, "label"), "Ativo");
        assert_eq!(root.get("editable"), Some(&Node::Bool(false)));
        assert_eq!(root.get("branch"), Some(&Node::Bool(true)));

        let leaf = book.row(&book.bank);
        assert_eq!(text(&leaf, "parent"), book.group.id);
        assert_eq!(leaf.get("depth"), Some(&Node::Int(2)));
        assert_eq!(text(&leaf, "type"), "Banco");
        assert_eq!(leaf.get("group"), Some(&Node::Bool(false)));
        assert_eq!(leaf.get("editable"), Some(&Node::Bool(true)));
        assert_eq!(text(&leaf, "freeze"), "none");
    }

    #[test]
    fn a_freeze_is_own_or_comes_from_above() {
        let book = Book::new(database_or_skip!());
        book.app.ledger.inactivate(&book.group, true).unwrap();
        assert_eq!(text(&book.row(&book.group), "freeze"), "own");
        assert_eq!(text(&book.row(&book.bank), "freeze"), "inherited");
        assert_eq!(
            book.row(&book.bank).get("inactive"),
            Some(&Node::Bool(true))
        );
    }

    #[test]
    fn the_new_form_offers_the_types_and_only_groups_as_parent() {
        let book = Book::new(database_or_skip!());
        let form = book.get("/contas/novo");
        let types = list(&form, "types");
        assert!(
            types
                .iter()
                .any(|kind| text(kind, "value") == "BANK" && text(kind, "label") == "Banco")
        );
        let parents = values(&form, "parents", "label");
        assert!(
            parents.contains(&"Ativo › Contas Bancárias".to_owned()),
            "{parents:?}"
        );
        assert!(!parents.contains(&"Ativo › Contas Bancárias › Banco A".to_owned()));
        assert_eq!(
            form.get("values"),
            Some(&Node::Map(br_commons::serializer::Map::new()))
        );
    }

    #[test]
    fn a_subaccount_starts_from_its_group() {
        let book = Book::new(database_or_skip!());
        let form = book.get(&format!("/contas/{}/novo", book.group.id));
        let values = form.get("values").unwrap();
        assert_eq!(text(values, "parent"), book.group.id);
        assert_eq!(text(values, "type"), "ASSET");

        let mut browser = book.browser();
        let leaf = json(
            &browser.get(&format!("/api/contas/{}/novo", book.bank.id)),
            404,
        );
        assert_eq!(notice(&leaf), GONE);
        assert_eq!(text(leaf.get("notice").unwrap(), "level"), "warning");
        assert_eq!(leaf.get("reload"), Some(&Node::Bool(true)));
        assert_eq!(
            notice(&json(&browser.get("/api/contas/nada/novo"), 404)),
            GONE
        );
    }

    #[test]
    fn the_edition_offers_neither_the_account_nor_what_is_below_it_as_parent() {
        let book = Book::new(database_or_skip!());
        let form = book.get(&format!("/contas/{}/editar", book.group.id));
        assert_eq!(
            text(form.get("values").unwrap(), "name"),
            "Contas Bancárias"
        );
        let parents = values(&form, "parents", "value");
        assert!(parents.contains(&book.asset.id));
        assert!(!parents.contains(&book.group.id));

        let mut browser = book.browser();
        assert_eq!(
            notice(&json(
                &browser.get(&format!("/api/contas/{}/editar", book.asset.id)),
                404
            )),
            GONE
        );
        assert_eq!(
            notice(&json(&browser.get("/api/contas/nada/editar"), 404)),
            GONE
        );
    }

    #[test]
    fn a_new_account_is_created_and_marked() {
        let book = Book::new(database_or_skip!());
        let written = book.post("/contas", &account("Banco B", "BANK", &book.group), 200);
        let created = book
            .find(&["ASSET", "Contas Bancárias", "Banco B"])
            .unwrap();

        assert_eq!(notice(&written), "Conta \"Banco B\" criada.");
        assert_eq!(text(&written, "changed"), created.id);
        assert_eq!(written.get("reload"), Some(&Node::Bool(true)));
    }

    #[test]
    fn a_new_account_refused_comes_back_beside_its_field() {
        let book = Book::new(database_or_skip!());
        assert_eq!(
            error(&book.post("/contas", r#"{"type":"BANK"}"#, 422), "name"),
            "Obrigatório."
        );
        assert_eq!(
            error(
                &book.post("/contas", &account("Banco B", "NADA", &book.group), 422),
                "type"
            ),
            "Valor inválido."
        );
        let unknown = r#"{"name":"Banco B","type":"BANK","parent":"nada"}"#;
        assert_eq!(
            error(&book.post("/contas", unknown, 422), "parent"),
            "Valor inválido."
        );
        assert_eq!(
            error(
                &book.post("/contas", &account("Banco A", "BANK", &book.group), 422),
                "name"
            ),
            "A categoria \"Banco A\" já existe neste grupo"
        );
        assert_eq!(
            error(
                &book.post("/contas", &account("B", "BANK", &book.group), 422),
                "name"
            ),
            "Nome deve ter no mínimo 2 caracteres"
        );
        assert_eq!(
            error(
                &book.post("/contas", &account("Outro", "BANK", &book.bank), 422),
                "parent"
            ),
            "A conta [parent] deve ser de uma natureza que agrupa contas"
        );
    }

    #[test]
    fn an_edition_renames_and_moves_the_account() {
        let book = Book::new(database_or_skip!());
        let other = create(&book.app, "ASSET", &book.asset, "Outro");
        let path = format!("/contas/{}/editar", book.bank.id);
        let written = book.post(&path, &account(" Banco C ", "BANK", &other), 200);

        assert_eq!(notice(&written), "Conta \"Banco C\" atualizada.");
        assert_eq!(text(&written, "changed"), book.bank.id);
        assert!(book.find(&["ASSET", "Outro", "Banco C"]).is_some());
    }

    #[test]
    fn an_edition_refused_comes_back_beside_its_field() {
        let book = Book::new(database_or_skip!());
        let path = format!("/contas/{}/editar", book.bank.id);
        assert_eq!(
            error(&book.post(&path, r#"{"type":"BANK"}"#, 422), "name"),
            "Obrigatório."
        );
        create(&book.app, "BANK", &book.group, "Banco B");
        assert_eq!(
            error(
                &book.post(&path, &account("Banco B", "BANK", &book.group), 422),
                "name"
            ),
            "A categoria \"Banco B\" já existe neste grupo"
        );
        let cycle = format!("/contas/{}/editar", book.group.id);
        assert_eq!(
            error(
                &book.post(
                    &cycle,
                    &account("Contas Bancárias", "ASSET", &book.group),
                    422
                ),
                "parent"
            ),
            "Conta não pode ser filha de si mesma"
        );

        assert_eq!(
            notice(&book.post(&format!("/contas/{}/editar", book.asset.id), "{}", 404)),
            GONE
        );
        assert_eq!(notice(&book.post("/contas/nada/editar", "{}", 404)), GONE);
    }

    #[test]
    fn an_account_is_frozen_and_reactivated() {
        let book = Book::new(database_or_skip!());
        let frozen = book.post(&format!("/contas/{}/inativar", book.bank.id), "{}", 200);
        assert_eq!(notice(&frozen), "Conta \"Banco A\" inativada.");
        assert_eq!(text(&frozen, "changed"), book.bank.id);
        assert_eq!(text(&book.row(&book.bank), "freeze"), "own");

        let active = book.post(&format!("/contas/{}/ativar", book.bank.id), "{}", 200);
        assert_eq!(notice(&active), "Conta \"Banco A\" reativada.");
        assert_eq!(text(&book.row(&book.bank), "freeze"), "none");

        assert_eq!(
            notice(&book.post(&format!("/contas/{}/inativar", book.asset.id), "{}", 404)),
            GONE
        );
        assert_eq!(notice(&book.post("/contas/nada/inativar", "{}", 404)), GONE);
    }

    #[test]
    fn the_deletion_says_what_goes_with_the_account() {
        let book = Book::new(database_or_skip!());
        let path = format!("/contas/{}/excluir", book.group.id);
        let deletion = book.get(&path);

        assert_eq!(text(&deletion, "path"), "Ativo › Contas Bancárias");
        assert_eq!(
            deletion.get("below"),
            Some(&Node::List(vec![Node::Text(
                "Ativo › Contas Bancárias › Banco A".to_owned()
            )]))
        );
        assert_eq!(deletion.get("transactions"), Some(&Node::Int(0)));
        assert!(list(&deletion, "targets").is_empty());

        let written = book.post(&path, "{}", 200);
        assert_eq!(notice(&written), "Conta \"Contas Bancárias\" excluída.");
        assert_eq!(written.get("changed"), Some(&Node::Null));
        assert!(
            book.find(&["ASSET", "Contas Bancárias", "Banco A"])
                .is_none()
        );
    }

    #[test]
    fn an_account_with_transactions_moves_them_first() {
        let book = Book::new(database_or_skip!());
        let games = book.find(&["EXPENSE", "Lazer", "Games"]).unwrap();
        book.entry(&book.bank, &games);
        let other = book.find(&["EXPENSE", "Lazer", "Passeios"]).unwrap();
        let path = format!("/contas/{}/excluir", book.bank.id);

        let deletion = book.get(&path);
        assert_eq!(deletion.get("transactions"), Some(&Node::Int(1)));
        let targets = values(&deletion, "targets", "value");
        assert!(targets.contains(&other.id), "{targets:?}");
        assert!(!targets.contains(&book.bank.id));

        assert_eq!(
            error(&book.post(&path, "{}", 422), "rebase"),
            "A conta tem 1 lançamentos: escolha para qual conta movê-los"
        );
        assert_eq!(
            error(&book.post(&path, r#"{"rebase":"nada"}"#, 422), "rebase"),
            "Valor inválido."
        );
        let rebase = format!(r#"{{"rebase":"{}"}}"#, other.id);
        assert_eq!(
            notice(&book.post(&path, &rebase, 200)),
            "Conta \"Banco A\" excluída."
        );
        assert_eq!(book.app.ledger.transactions(&other), Ok(1));

        assert_eq!(
            notice(&json(&book.browser().get(&format!("/api{path}")), 404)),
            GONE
        );
        assert_eq!(notice(&book.post(&path, "{}", 404)), GONE);
    }

    #[test]
    fn the_transactions_of_a_group_move_neither_inside_it_nor_to_an_account_frozen() {
        let book = Book::new(database_or_skip!());
        let leisure = book.find(&["EXPENSE", "Lazer"]).unwrap();
        let games = book.find(&["EXPENSE", "Lazer", "Games"]).unwrap();
        book.entry(&book.bank, &games);
        let frozen = book.find(&["EXPENSE", "Moradia", "Supermercado"]).unwrap();
        book.app.ledger.inactivate(&frozen, true).unwrap();

        let targets = values(
            &book.get(&format!("/contas/{}/excluir", leisure.id)),
            "targets",
            "value",
        );
        let walks = book.find(&["EXPENSE", "Lazer", "Passeios"]).unwrap();
        assert!(!targets.contains(&walks.id), "{targets:?}");
        assert!(!targets.contains(&frozen.id), "{targets:?}");
        assert!(!targets.is_empty());
    }

    #[test]
    fn a_write_from_another_site_is_forbidden() {
        let book = Book::new(database_or_skip!());
        let mut browser = book.browser();
        let page = browser.send(
            Method::Post,
            &format!("/api/contas/{}/inativar", book.bank.id),
            &[("Origin", "http://evil.example")],
            b"{}".to_vec(),
        );
        assert_eq!(page.code(), 403);
        assert!(
            !book
                .find(&["ASSET", "Contas Bancárias", "Banco A"])
                .unwrap()
                .inactive
        );
    }
}
