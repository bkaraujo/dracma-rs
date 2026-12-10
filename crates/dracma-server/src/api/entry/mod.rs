//! O lançamento até onde vai o `TransactionUseCase` (`EntryApi.java`): `GET /api/lancamento/novo` é o formulário de um
//! novo, gravado por `POST /api/lancamento`; `GET /api/lancamento/{id}` os seus detalhes, cuja alteração e estorno se
//! gravam por `POST .../detalhes` e `.../detalhes/estorno`; e a sua exclusão. As regras são as das telas
//! ([`rules`], [`details`]).

pub mod details;
pub mod line;
pub mod projects;
pub mod rules;
#[cfg(test)]
mod tests;

use super::money::{self, Amount};
use super::tree::{self, AccountBranch};
use super::{Choice, GENERAL, JsonBody, Notice};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::json_record;
use br_commons::protocol::http::{Response, Status};
use br_commons::web::{Route, WebRequest, WebResource, WebResponse};
use details::{EntryRefusal, EntrySent, Outcome};
use dracma_accounting::app::{AccountUseCase, LedgerUseCase};
use dracma_accounting::domain::{AccountingResult, Transaction, TransactionNature};
use line::EntryLine;
use projects::Entries;
use rules::EntryRules;
use std::collections::BTreeMap;

const BASE: &str = "/lancamento";
const ENTRY: &str = "/lancamento/{id}";
const PROJECT: &str = "project";
/// O parâmetro da conta da tela de trás.
const ACCOUNT: &str = "conta";

/// As rotas do lançamento.
pub struct EntryApi {
    rules: EntryRules,
}

impl EntryApi {
    /// Sobre o plano, os lançamentos (com os projetos) e o livro.
    pub fn new(accounts: AccountUseCase, entries: Entries, ledger: LedgerUseCase) -> Self {
        Self {
            rules: EntryRules {
                accounts,
                entries,
                ledger,
            },
        }
    }
}

/// O formulário de um lançamento novo.
struct Form {
    values: BTreeMap<String, String>,
    accounts: Vec<Choice>,
    projects: Vec<Choice>,
    max: i64,
}
json_record!(Form {
    values,
    accounts,
    projects,
    max
});

/// Os detalhes de um lançamento.
struct Details {
    id: String,
    description: String,
    date: String,
    amount: Amount,
    #[allow(non_snake_case)]
    perLine: bool,
    realized: bool,
    installments: i64,
    years: Vec<Choice>,
    year: String,
    legs: Vec<Leg>,
    reversals: Vec<Reversal>,
    annotation: String,
    accounts: Vec<Choice>,
    projects: Vec<Choice>,
}
json_record!(Details {
    id,
    description,
    date,
    amount,
    perLine,
    realized,
    installments,
    years,
    year,
    legs,
    reversals,
    annotation,
    accounts,
    projects
});

/// Uma linha dos detalhes: `mirrored`, uma linha de compra no cartão, que mostra as contas da primeira.
#[allow(non_snake_case)]
struct Leg {
    index: i64,
    year: i64,
    locked: bool,
    mirrored: bool,
    due: String,
    installment: String,
    from: Choice,
    to: Choice,
    memo: String,
    project: String,
    item: String,
    projectLabel: Option<String>,
    amount: String,
    paid: bool,
    reversalDay: String,
    refund: String,
}
json_record!(Leg {
    index,
    year,
    locked,
    mirrored,
    due,
    installment,
    from,
    to,
    memo,
    project,
    item,
    projectLabel,
    amount,
    paid,
    reversalDay,
    refund
});

/// Um estorno: o que é, as contas, dia e valor, e o que o tira (`drop` pelo `number`).
struct Reversal {
    kind: String,
    from: String,
    to: String,
    day: String,
    amount: Amount,
    drop: String,
    number: i64,
}
json_record!(Reversal {
    kind,
    from,
    to,
    day,
    amount,
    drop,
    number
});

/// As razões de uma recusa dos detalhes.
struct Reasons {
    reasons: Vec<EntryRefusal>,
}
json_record!(Reasons { reasons });

/// A confirmação de uma exclusão.
struct Deletion {
    text: String,
}
json_record!(Deletion { text });

fn route(
    api: &EntryApi,
    handler: fn(&EntryRules, &WebRequest<'_>) -> AccountingResult<Response>,
) -> impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static {
    let rules = api.rules.clone();
    move |request| handler(&rules, request).unwrap_or_else(|error| super::failure(&error))
}

impl WebResource for EntryApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        vec![
            super::get(&format!("{BASE}/novo"), route(self, form)),
            super::post(BASE, route(self, create)),
            super::get(
                &format!("{BASE}/itens"),
                route(self, |rules, request| {
                    Ok(super::ok(
                        &rules.project_items(&parameter(request, PROJECT)),
                    ))
                }),
            ),
            super::get(ENTRY, route(self, show)),
            super::post(
                &format!("{ENTRY}/detalhes"),
                route(self, |rules, request| write(rules, request, details::save)),
            ),
            super::post(
                &format!("{ENTRY}/detalhes/estorno"),
                route(self, |rules, request| {
                    write(rules, request, details::reverse)
                }),
            ),
            super::get(&format!("{ENTRY}/excluir"), route(self, deletion)),
            super::post(&format!("{ENTRY}/excluir"), route(self, delete)),
        ]
    }
}

fn parameter(request: &WebRequest<'_>, name: &str) -> String {
    request.parameters().get(name).cloned().unwrap_or_default()
}

/// O lançamento do caminho; `None`, nenhum.
fn stored(rules: &EntryRules, request: &WebRequest<'_>) -> AccountingResult<Option<Transaction>> {
    let id = request.path_param("id").unwrap_or_default();
    if !uuid(id) {
        return Ok(None);
    }
    rules.entries.transactions.find(&id.to_ascii_lowercase())
}

/// Se `text` é um UUID (`8-4-4-4-12` dígitos hexadecimais).
fn uuid(text: &str) -> bool {
    text.len() == 36
        && text.char_indices().all(|(index, c)| match index {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

fn option(branch: &AccountBranch) -> Choice {
    Choice {
        value: branch.account.id.clone(),
        label: branch.path.clone(),
    }
}

/// O formulário de um novo: hoje, realizado, a conta da tela de trás; as contas e os projetos oferecidos.
fn form(rules: &EntryRules, request: &WebRequest<'_>) -> AccountingResult<Response> {
    let values = BTreeMap::from([
        (
            rules::DATE.to_owned(),
            br_commons::chrono::time::today().to_string(),
        ),
        (rules::REALIZED.to_owned(), rules::CHECKED.to_owned()),
        (rules::from(0), parameter(request, ACCOUNT)),
    ]);
    Ok(super::ok(&Form {
        values,
        accounts: rules.offered(None)?.iter().map(option).collect(),
        projects: rules.project_choices(),
        max: i64::from(rules::MAX_LINES),
    }))
}

/// Confere os campos e grava; o aviso leva ao extrato onde o lançamento aparece.
fn create(rules: &EntryRules, request: &WebRequest<'_>) -> AccountingResult<Response> {
    let body = JsonBody::of(request);
    let value = |name: &str| body.value(name);
    let created = match rules.create(&value)? {
        Ok(created) => created,
        Err(errors) => return Ok(super::invalid(errors)),
    };
    let full = tree::of(&rules.accounts)?;
    let notice = Notice {
        level: "info".to_owned(),
        text: string(
            "forms.entry.created",
            &[created.description.clone().unwrap_or_default().into()],
        ),
        href: Some(rules::statement(&created, &full)),
        link: Some(string(
            "forms.entry.see",
            &[string("forms.screen.STATEMENT", &[]).into()],
        )),
    };
    Ok(super::written(notice, Some(created.id)))
}

fn show(rules: &EntryRules, request: &WebRequest<'_>) -> AccountingResult<Response> {
    let Some(transaction) = stored(rules, request)? else {
        return Ok(super::gone());
    };
    let tree = tree::of(&rules.accounts)?;
    let items = rules.items(&transaction)?;
    let lines = EntryLine::of(&transaction, &items);
    let years = details::by_year(&transaction, &lines);
    let locked = rules.locked_lines(&transaction)?;
    let shared = rules::shared(&transaction);
    let reversed = details::stored_days(&transaction);
    let projects = &rules.entries.projects;
    let legs = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let number = line.installment.unwrap_or(0);
            let (project, code) = line
                .item
                .as_ref()
                .map(|item| (item.project.clone(), item.item.clone()))
                .unwrap_or_default();
            Leg {
                index: i64::try_from(index).unwrap_or(0),
                year: i64::from(details::year_of(&transaction, line)),
                locked: locked.get(index).copied().unwrap_or(false),
                mirrored: shared && index > 0,
                due: line.due.unwrap_or_else(|| transaction.date()).to_string(),
                installment: line.installment.map(|n| n.to_string()).unwrap_or_default(),
                from: account(&tree, &line.from),
                to: account(&tree, &line.to),
                memo: line.memo.clone().unwrap_or_default(),
                projectLabel: line.item.as_ref().map(|_| projects.label(&project, &code)),
                project,
                item: code,
                amount: money::plain(line.amount),
                paid: line.realized,
                reversalDay: details::day(&transaction, line, reversed.get(&number).copied())
                    .to_string(),
                refund: if reversed.contains_key(&number) {
                    money::plain(line.amount)
                } else {
                    String::new()
                },
            }
        })
        .collect();
    Ok(super::ok(&Details {
        id: transaction.id.clone(),
        description: transaction.label(),
        date: transaction.date().to_string(),
        amount: Amount::of(transaction.amount()),
        perLine: rules::yearly(&transaction),
        realized: transaction.realized,
        installments: i64::from(transaction.installments),
        years: details::year_choices(&years),
        year: details::opening(&years).to_string(),
        legs,
        reversals: reversals(&transaction, &tree),
        annotation: transaction.annotation.clone().unwrap_or_default(),
        accounts: rules
            .offered(Some(&transaction))?
            .iter()
            .map(option)
            .collect(),
        projects: rules.project_choices(),
    }))
}

fn account(tree: &[AccountBranch], account: &dracma_accounting::domain::Account) -> Choice {
    Choice {
        value: account.id.clone(),
        label: tree::find(tree, &account.id)
            .map_or_else(|| account.name.clone(), |branch| branch.path.clone()),
    }
}

/// Os estornos, um por linha: uma parcela ou a devolução de um item, pelas suas duas pernas.
fn reversals(transaction: &Transaction, tree: &[AccountBranch]) -> Vec<Reversal> {
    let refunds: Vec<String> = transaction
        .refunds()
        .into_iter()
        .filter(|leg| leg.nature == TransactionNature::Outgoing)
        .map(|leg| leg.id.clone())
        .collect();
    details::paired(&transaction.reversals())
        .into_iter()
        .map(|pair| {
            let leg = pair[0];
            let kind = if leg.refund {
                string(
                    "forms.details.refund_of",
                    &[leg.memo.clone().unwrap_or_default().into()],
                )
            } else {
                string(
                    "forms.details.reversed_installment",
                    &[leg.number().to_string().into()],
                )
            };
            let number = if leg.refund {
                refunds
                    .iter()
                    .position(|id| *id == leg.id)
                    .map_or(-1, |index| i64::try_from(index).unwrap_or(-1))
            } else {
                i64::from(leg.number())
            };
            Reversal {
                kind,
                from: details::account_path(tree, leg),
                to: pair
                    .get(1)
                    .map(|into| details::account_path(tree, into))
                    .unwrap_or_default(),
                day: transaction.effective(leg).to_string(),
                amount: Amount::of(leg.amount),
                drop: if leg.refund {
                    "dropRefund"
                } else {
                    "dropInstallment"
                }
                .to_owned(),
                number,
            }
        })
        .collect()
}

/// Uma escrita dos detalhes: o aviso, e a tela lê de novo; recusada, 422 com as razões, cada uma pelo seu controle.
fn write(
    rules: &EntryRules,
    request: &WebRequest<'_>,
    writer: fn(&EntryRules, &Transaction, &EntrySent<'_>) -> AccountingResult<Outcome>,
) -> AccountingResult<Response> {
    let Some(transaction) = stored(rules, request)? else {
        return Ok(super::gone());
    };
    let body = JsonBody::of(request);
    if !body.valid() {
        return Ok(reasons(vec![EntryRefusal::of(string(
            "forms.common.invalid",
            &[],
        ))]));
    }
    let first = |name: &str| body.all(name).into_iter().next();
    let all = |name: &str| body.all(name);
    let sent = EntrySent {
        first: &first,
        all: &all,
    };
    Ok(match writer(rules, &transaction, &sent)? {
        Ok(notice) => super::written(Notice::info(notice), Some(transaction.id)),
        Err(refusals) => reasons(refusals),
    })
}

fn reasons(reasons: Vec<EntryRefusal>) -> Response {
    WebResponse::json(Status::UNPROCESSABLE_CONTENT, &Reasons { reasons })
}

/// A confirmação: o lançamento, a sua data e o seu valor.
fn deletion(rules: &EntryRules, request: &WebRequest<'_>) -> AccountingResult<Response> {
    let Some(transaction) = stored(rules, request)? else {
        return Ok(super::gone());
    };
    Ok(super::ok(&Deletion {
        text: string(
            "forms.entry.delete_confirm",
            &[
                transaction.label().into(),
                money::day(transaction.date()).into(),
                money::plain(transaction.amount()).into(),
            ],
        ),
    }))
}

/// Exclui o lançamento com as pernas; recusado (o mês fechado), a razão para o formulário todo.
fn delete(rules: &EntryRules, request: &WebRequest<'_>) -> AccountingResult<Response> {
    let Some(transaction) = stored(rules, request)? else {
        return Ok(super::gone());
    };
    let notice = string("forms.entry.deleted", &[transaction.label().into()]);
    Ok(match rules.entries.transactions.delete(&transaction) {
        Ok(()) => super::written(Notice::info(notice), None),
        Err(error @ BusinessError::Infrastructure(_)) => return Err(error),
        Err(error) => super::invalid_field(GENERAL, error.render_default()),
    })
}
