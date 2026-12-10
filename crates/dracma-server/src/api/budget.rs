//! O orçamento do ano (`BudgetApi.java`, `BudgetGrid.java`, `Grid.java`): `GET /api/orcamento?ano=` é a grade do ano,
//! cada folha com o que realizou no ano anterior; `POST /api/orcamento` grava a grade enviada. Um campo fora de forma,
//! ou uma recusa, volta como erros por campo, que a tela marca na grade como digitada.

use super::{GENERAL, JsonBody, Notice, Written};
use crate::api::tree::{self, AccountBranch, label};
use crate::l10n::string;
use br_commons::json_record;
use br_commons::locale::formats::{Formats, Value};
use br_commons::locale::l10n::Locale;
use br_commons::money::MonetaryAmount;
use br_commons::money::{self, Separators};
use br_commons::protocol::http::Response;
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::AccountUseCase;
use dracma_budget::app::BudgetUseCase;
use dracma_budget::domain::{Budget, BudgetItem, MONTHS, YEAR_MAX, YEAR_MIN};
use std::collections::{BTreeMap, HashMap};

/// A tela do orçamento.
const PATH: &str = "/orcamento";
/// O campo do ano: no formulário da grade e no filtro da tela.
const YEAR: &str = "ano";

/// As rotas do orçamento.
pub struct BudgetApi {
    accounts: AccountUseCase,
    budgets: BudgetUseCase,
}

impl BudgetApi {
    /// Sobre o plano de contas e o orçamento.
    pub fn new(accounts: AccountUseCase, budgets: BudgetUseCase) -> Self {
        Self { accounts, budgets }
    }
}

impl WebResource for BudgetApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        let (accounts, budgets) = (self.accounts.clone(), self.budgets.clone());
        let reading = move |request: &WebRequest<'_>| open(&accounts, &budgets, request);
        let (accounts, budgets) = (self.accounts.clone(), self.budgets.clone());
        let writing = move |request: &WebRequest<'_>| save(&accounts, &budgets, request);
        vec![super::get(PATH, reading), super::post(PATH, writing)]
    }
}

/// O orçamento de `year`: os anos que o filtro oferece, o ano da referência e a grade.
struct BudgetPage {
    year: i32,
    years: Vec<i32>,
    previous: String,
    grid: Grid,
}
json_record!(BudgetPage {
    year,
    years,
    previous,
    grid
});

/// A grade: os meses do ano e as linhas da árvore de receitas e despesas, cada folha com um campo por mês; a tela soma
/// os pais.
struct Grid {
    year: String,
    months: Vec<String>,
    rows: Vec<GridRow>,
}
json_record!(Grid { year, months, rows });

/// Uma linha da grade, como a árvore a lê; uma folha (`branch` falso) tem os seus campos.
struct GridRow {
    id: String,
    parent: String,
    depth: i64,
    name: String,
    label: String,
    branch: bool,
    cells: Vec<Cell>,
}
json_record!(GridRow {
    id,
    parent,
    depth,
    name,
    label,
    branch,
    cells
});

/// Um campo da grade: o nome, o que planeja e o que a conta realizou no mês da referência, sem formatação.
struct Cell {
    name: String,
    value: String,
    reference: String,
}
json_record!(Cell {
    name,
    value,
    reference
});

/// O ano atual.
fn this_year() -> i32 {
    br_commons::chrono::time::today().year()
}

/// O ano de um orçamento, do texto do campo `ano`; sem um ano que um orçamento planeja, o atual.
fn year(text: &str) -> i32 {
    text.parse::<i32>()
        .ok()
        .filter(|year| (YEAR_MIN..=YEAR_MAX).contains(year))
        .unwrap_or_else(this_year)
}

/// Os anos do filtro: do anterior ao atual até dois depois dele.
fn years() -> Vec<i32> {
    let current = this_year();
    (current - 1..=current + 2).collect()
}

/// As linhas da grade: as raízes de receita e de despesa, cada uma seguida do que pende dela.
fn rows(tree: Vec<AccountBranch>) -> Vec<AccountBranch> {
    tree.into_iter()
        .filter(|branch| branch.account.root().kind.evolution)
        .collect()
}

/// As contas que levam campos: as sem contas abaixo.
fn leaves(rows: &[AccountBranch]) -> impl Iterator<Item = &AccountBranch> {
    rows.iter().filter(|branch| !branch.parent)
}

/// O nome do campo da conta `account` no mês `month` (1 a 12).
fn field(account: &str, month: u8) -> String {
    format!("{account}.{month}")
}

/// O valor como a tela o digita, sem moeda (`1.234,56`).
pub(crate) fn plain(amount: MonetaryAmount) -> String {
    Formats::new(Locale::current()).fixed(&Value::Str(amount.plain()), 2, true)
}

/// O mês curto sem ponto e o ano em dois dígitos (`jan/27`), o `MMM/yy` do Java.
pub(crate) fn abbreviated(year: i32, month: u8) -> String {
    let short = br_commons::chrono::YearMonth::new(year, month)
        .map(|month| Formats::new(Locale::current()).month_short(month))
        .unwrap_or_default();
    let name = short.split(' ').next().unwrap_or_default().replace('.', "");
    format!("{name}/{:02}", year.rem_euclid(100))
}

/// O texto de cada campo que `budget` preenche, pelo nome.
fn values(budget: &Budget) -> HashMap<String, String> {
    budget
        .items
        .iter()
        .map(|item| (field(&item.account, item.month), plain(item.amount)))
        .collect()
}

fn grid(
    year: i32,
    rows: &[AccountBranch],
    reference: &HashMap<String, Vec<MonetaryAmount>>,
    values: &HashMap<String, String>,
) -> Grid {
    let none = vec![MonetaryAmount::ZERO; usize::from(MONTHS)];
    Grid {
        year: year.to_string(),
        months: (1..=MONTHS).map(|month| abbreviated(year, month)).collect(),
        rows: rows
            .iter()
            .map(|branch| {
                let account = &branch.account;
                let realized = reference.get(&account.id).unwrap_or(&none);
                let cells = if branch.parent {
                    Vec::new()
                } else {
                    (1..=MONTHS)
                        .zip(realized)
                        .map(|(month, realized)| {
                            let name = field(&account.id, month);
                            Cell {
                                value: values.get(&name).cloned().unwrap_or_default(),
                                name,
                                reference: realized.plain(),
                            }
                        })
                        .collect()
                };
                GridRow {
                    id: account.id.clone(),
                    parent: account
                        .parent()
                        .map(|parent| parent.id.clone())
                        .unwrap_or_default(),
                    depth: i64::try_from(branch.depth).unwrap_or_default(),
                    name: account.name.clone(),
                    label: label(account),
                    branch: branch.parent,
                    cells,
                }
            })
            .collect(),
    }
}

fn open(accounts: &AccountUseCase, budgets: &BudgetUseCase, request: &WebRequest<'_>) -> Response {
    let year = year(request.parameters().get(YEAR).map_or("", String::as_str));
    let previous = year - 1;
    let read = tree::of(accounts).and_then(|tree| {
        Ok((
            rows(tree),
            budgets.realized(previous)?,
            budgets.budget(year)?,
        ))
    });
    match read {
        Ok((rows, reference, budget)) => super::ok(&BudgetPage {
            year,
            years: years(),
            previous: previous.to_string(),
            grid: grid(year, &rows, &reference, &values(&budget)),
        }),
        Err(error) => super::failure(&error),
    }
}

/// Os separadores do idioma da interface.
pub(crate) fn separators() -> Separators {
    match Locale::current() {
        Locale::PtBr => Separators::PT_BR,
        Locale::EnUs => Separators::EN_US,
    }
}

/// O que os campos enviados planejam para as folhas de `rows`: um campo vazio ou zero não planeja nada, e um que não é
/// valor sem sinal vai para `errors`, pelo nome, com um aviso para a grade toda.
fn items(
    rows: &[AccountBranch],
    body: &JsonBody,
    errors: &mut BTreeMap<String, String>,
) -> Vec<BudgetItem> {
    let separators = separators();
    let mut items = Vec::new();
    for branch in leaves(rows) {
        for month in 1..=MONTHS {
            let name = field(&branch.account.id, month);
            let text = body.value(&name);
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            match money::parse(text, &separators) {
                Ok(amount) if !amount.is_negative() => {
                    if amount.is_positive() {
                        items.push(BudgetItem::new(&branch.account.id, month, amount));
                    }
                }
                _ => {
                    errors.insert(name, string("forms.common.invalid", &[]));
                }
            }
        }
    }
    if !errors.is_empty() {
        errors.insert(GENERAL.to_owned(), string("forms.budget.invalid", &[]));
    }
    items
}

/// Grava a grade enviada como o orçamento do seu ano; a grade fica como digitada, e só o aviso aparece.
fn save(accounts: &AccountUseCase, budgets: &BudgetUseCase, request: &WebRequest<'_>) -> Response {
    let body = JsonBody::of(request);
    let text = body.value(YEAR);
    let year = year(&text);
    if !body.valid() || year.to_string() != text {
        return super::invalid_field(GENERAL, string("forms.common.invalid", &[]));
    }
    let rows = match tree::of(accounts) {
        Ok(tree) => rows(tree),
        Err(error) => return super::failure(&error),
    };
    let mut errors = BTreeMap::new();
    let items = items(&rows, &body, &mut errors);
    if !errors.is_empty() {
        return super::invalid(errors);
    }
    match budgets.save(year, items) {
        Ok(_) => super::ok(&Written {
            notice: Notice::info(string(
                "forms.budget.saved",
                &[year.to_string().as_str().into()],
            )),
            changed: None,
            reload: false,
        }),
        Err(error) => super::refused(&error, &[]),
    }
}

/// `BudgetApiTest.java`: a grade de um ano, gravada, e recusada por campo.
#[cfg(test)]
mod tests {
    use super::{abbreviated, this_year};
    use crate::context::Dracma;
    use crate::testing::{database_or_skip, dracma};
    use br_commons::persistence::sql::DataSource;
    use br_commons::serializer::Node;
    use br_commons::web::{Browser, Page};
    use dracma_accounting::domain::Account;

    struct Book {
        app: Dracma,
        rent: Account,
    }

    impl Book {
        fn new(database: DataSource) -> Self {
            let app = dracma(database);
            let expenses = app
                .accounts
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.kind.code == "EXPENSE")
                .unwrap();
            let kind = app.accounts.kind("EXPENSE").unwrap().clone();
            let home = app
                .accounts
                .create("Moradia", &kind, Some(&expenses))
                .unwrap();
            let rent = app.accounts.create("aluguél", &kind, Some(&home)).unwrap();
            Self { app, rent }
        }

        fn field(&self, month: u8) -> String {
            format!("{}.{month}", self.rent.id)
        }

        fn get(&self, query: &str) -> Node {
            let server = self.app.server(0);
            let mut browser = Browser::new(&server).header("Host", "localhost");
            json(&browser.get(&format!("/api/orcamento{query}")), 200)
        }

        fn post(&self, body: &str, status: u16) -> Node {
            let server = self.app.server(0);
            let mut browser = Browser::new(&server).header("Host", "localhost");
            json(&browser.post_json("/api/orcamento", body), status)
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
        match node.get(key) {
            Some(Node::List(items)) => items,
            other => panic!("{key}: {other:?}"),
        }
    }

    fn number(node: &Node, key: &str) -> String {
        node.get(key).and_then(Node::scalar_text).unwrap()
    }

    fn row<'a>(page: &'a Node, name: &str) -> &'a Node {
        list(page.get("grid").unwrap(), "rows")
            .iter()
            .find(|row| text(row, "name") == name)
            .unwrap()
    }

    #[test]
    fn the_months_are_short_without_a_dot() {
        assert_eq!(abbreviated(2027, 1), "jan/27");
        assert_eq!(abbreviated(2027, 9), "set/27");
    }

    #[test]
    fn the_grid_of_a_year_has_fields_in_the_leaves_with_what_they_realized_the_year_before() {
        let book = Book::new(database_or_skip!());
        let year = this_year() + 1;
        let page = book.get(&format!("?ano={year}"));
        assert_eq!(number(&page, "year"), year.to_string());
        assert_eq!(text(&page, "previous"), (year - 1).to_string());
        assert_eq!(list(&page, "years").len(), 4);
        assert_eq!(list(page.get("grid").unwrap(), "months").len(), 12);

        let home = row(&page, "Moradia");
        assert_eq!(home.get("branch"), Some(&Node::Bool(true)));
        assert!(list(home, "cells").is_empty());
        let cell = &list(row(&page, "aluguél"), "cells")[0];
        assert_eq!(text(cell, "name"), book.field(1));
        assert_eq!(text(cell, "value"), "");
        assert_eq!(text(cell, "reference"), "0.00");
        assert_eq!(text(row(&page, "EXPENSE"), "label"), "Despesa");

        assert_eq!(
            number(&book.get("?ano=1800"), "year"),
            this_year().to_string()
        );
    }

    #[test]
    fn saving_keeps_the_screen_and_the_grid_reads_it_back() {
        let book = Book::new(database_or_skip!());
        let year = this_year() + 1;
        let saved = book.post(
            &format!(r#"{{"ano":"{year}","{}":"1.234,56"}}"#, book.field(1)),
            200,
        );
        assert_eq!(
            text(saved.get("notice").unwrap(), "text"),
            format!("Orçamento de {year} salvo.")
        );
        assert_eq!(saved.get("reload"), Some(&Node::Bool(false)));

        let page = book.get(&format!("?ano={year}"));
        let cell = &list(row(&page, "aluguél"), "cells")[0];
        assert_eq!(text(cell, "value"), "1.234,56");
    }

    #[test]
    fn a_field_out_of_shape_or_a_refusal_is_answered_by_field() {
        let book = Book::new(database_or_skip!());
        let year = this_year();
        let field = book.field(1);
        let errors = |node: &Node| node.get("errors").unwrap().clone();

        let wrong = errors(&book.post(&format!(r#"{{"ano":"{year}","{field}":"abc"}}"#), 422));
        assert_eq!(text(&wrong, &field), "Valor inválido.");
        assert_eq!(
            text(&wrong, ""),
            "Há valores inválidos no orçamento: corrija os campos marcados."
        );

        let over = errors(&book.post(
            &format!(r#"{{"ano":"{year}","{field}":"10.000.000.000,00"}}"#),
            422,
        ));
        assert_eq!(
            text(&over, ""),
            "Nenhum valor do orçamento deve passar de R$ 9.999.999.999,99"
        );

        let negative = errors(&book.post(&format!(r#"{{"ano":"{year}","{field}":"-1"}}"#), 422));
        assert_eq!(text(&negative, &field), "Valor inválido.");

        let no_year = errors(&book.post(&format!(r#"{{"{field}":"1,00"}}"#), 422));
        assert_eq!(text(&no_year, ""), "Valor inválido.");
        assert_eq!(text(&errors(&book.post("[1]", 422)), ""), "Valor inválido.");
    }
}
