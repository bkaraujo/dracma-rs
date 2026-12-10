//! A tela da importação (`ImportApi.java`, `ImportDesk`, `ImportSheet`, `ImportChoices`). `GET /api/importacao` é a aba do
//! arquivo (nada a ler antes dele); `POST /api/importacao` (multipart: `arquivo` e `senha`) lê o arquivo num lote;
//! `GET /api/importacao/lote/{lote}` é a revisão dele (`?conta=`, para outra conta); `POST /api/importacao/lote/{lote}`
//! confirma as linhas enviadas pelos nomes dos campos da revisão (`linha.N.*`): gravadas todas, o aviso e a revisão lida
//! de novo; recusadas, o erro de cada linha (`linha.N`) e do todo. A revisão de um lote que não existe mais é o seu aviso
//! (`gone`), e o cliente volta ao arquivo.

pub mod confirm;
#[cfg(test)]
mod tests;

use super::money::{Amount, formatted};
use super::tree::{self, AccountBranch};
use super::{Choice, GENERAL, JsonBody, Notice, Written};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::json_record;
use br_commons::money::MonetaryAmount;
use br_commons::protocol::http::{MediaType, Response, Status};
use br_commons::web::{Route, WebRequest, WebResource, WebResponse};
use dracma_accounting::app::AccountUseCase;
use dracma_accounting::domain::Account;
use dracma_ingest::app::{CategoryRuleUseCase, ImportConfirmation, ImportEntry, ImportUseCase};
use dracma_ingest::domain::{ImportReview, IngestResult, LineStatus, ReviewLine};
use dracma_project::app::ProjectUseCase;
use dracma_project::domain::ProjectItem;
use std::collections::BTreeMap;
use std::sync::Arc;

const BASE: &str = "/importacao";
const BATCH: &str = "/importacao/lote/{lote}";
/// O campo do arquivo.
const FILE: &str = "arquivo";
/// O campo da senha.
const PASSWORD: &str = "senha";
/// O parâmetro da conta.
const ACCOUNT: &str = "conta";

/// Os campos de uma linha, como enviados (`linha.N.nome`); a regra que a linha tomou (`regra`) não é lida.
const SENT: &str = "enviada";
const MARK: &str = "importar";
const CATEGORY: &str = "categoria";
const PROJECT: &str = "projeto";
const ITEM: &str = "item";
const REVERSAL: &str = "estorno";
const DESCRIPTION: &str = "descricao";

/// As rotas da importação.
#[derive(Clone)]
pub struct ImportApi {
    imports: ImportUseCase,
    rules: CategoryRuleUseCase,
    accounts: AccountUseCase,
    projects: ProjectUseCase,
    confirmation: Arc<dyn ImportConfirmation>,
}

impl ImportApi {
    /// Sobre a importação, as regras, o plano, os projetos e a confirmação.
    pub fn new(
        imports: ImportUseCase,
        rules: CategoryRuleUseCase,
        accounts: AccountUseCase,
        projects: ProjectUseCase,
        confirmation: Arc<dyn ImportConfirmation>,
    ) -> Self {
        Self {
            imports,
            rules,
            accounts,
            projects,
            confirmation,
        }
    }
}

/// O arquivo lido: o lote cuja revisão o cliente mostra em seguida.
struct ImportRead {
    batch: String,
}
json_record!(ImportRead { batch });

/// A revisão de um lote que não existe mais (ou nunca foi lido): o aviso mostrado sobre o arquivo, pedido de novo.
struct ImportGone {
    gone: String,
}
json_record!(ImportGone { gone });

/// O total que o documento declara contra a soma das linhas: `ok`, `bad` ou `none`, e o seu texto.
struct ImportTotal {
    level: String,
    text: String,
}
json_record!(ImportTotal { level, text });

/// Um projeto para onde uma linha pode ir: o id, o nome e os itens, pela descrição.
struct ImportProjectRow {
    id: String,
    name: String,
    items: Vec<Choice>,
}
json_record!(ImportProjectRow { id, name, items });

/// Um nome usado antes com uma linha, com uma categoria (o id e o caminho): quantas vezes, e o mês da última (`MM/yyyy`).
struct ImportUse {
    name: String,
    category: String,
    path: String,
    uses: i64,
    last: String,
}
json_record!(ImportUse {
    name,
    category,
    path,
    uses,
    last
});

/// O que um crédito pode estornar: a chave, o dia da parcela (`dd/MM`), o nome da compra (e o item, uma devolução), o
/// caminho da categoria, a parcela (`2/10`; vazia, de uma vez) e o valor (negativo).
struct ImportCandidateRow {
    id: String,
    day: String,
    name: String,
    category: String,
    installment: String,
    amount: Amount,
}
json_record!(ImportCandidateRow {
    id,
    day,
    name,
    category,
    installment,
    amount
});

/// Uma linha da revisão como o cliente a desenha.
struct ImportLineRow {
    index: i64,
    day: String,
    name: String,
    amount: Amount,
    status: String,
    source: String,
    category: String,
    description: String,
    descriptions: Vec<Choice>,
    history: Vec<ImportUse>,
    candidates: Vec<ImportCandidateRow>,
}
json_record!(ImportLineRow {
    index,
    day,
    name,
    amount,
    status,
    source,
    category,
    description,
    descriptions,
    history,
    candidates
});

/// A revisão de um lote como o cliente a desenha.
struct ImportPage {
    batch: String,
    file: String,
    account: String,
    accounts: Vec<Choice>,
    categories: Vec<Choice>,
    projects: Vec<ImportProjectRow>,
    total: ImportTotal,
    done: bool,
    lines: Vec<ImportLineRow>,
}
json_record!(ImportPage {
    batch,
    file,
    account,
    accounts,
    categories,
    projects,
    total,
    done,
    lines
});

/// Nada.
struct Empty {}
json_record!(Empty {});

/// Um projeto para onde uma linha pode ir, com os itens pela descrição.
struct SheetProject {
    id: String,
    name: String,
    items: Vec<ProjectItem>,
}

/// A revisão de um lote como a tela a mostra: as contas e as categorias oferecidas, os projetos, e cada linha.
struct Sheet {
    review: ImportReview,
    tree: Vec<AccountBranch>,
    accounts: Vec<AccountBranch>,
    categories: Vec<AccountBranch>,
    projects: Vec<SheetProject>,
}

impl Sheet {
    fn project(&self, id: &str) -> Option<&SheetProject> {
        self.projects.iter().find(|project| project.id == id)
    }

    fn offers(&self, id: &str) -> Option<&Account> {
        self.categories
            .iter()
            .find(|branch| branch.account.id == id)
            .map(|branch| &branch.account)
    }

    fn path(&self, account: &Account) -> String {
        tree::find(&self.tree, &account.id)
            .map_or_else(|| account.name.clone(), |branch| branch.path.clone())
    }

    /// Se toda linha já está no livro ou é de um mês fechado: nenhuma a importar.
    fn done(&self) -> bool {
        self.review
            .lines
            .iter()
            .all(|line| line.status != LineStatus::New)
    }
}

/// O que se escolheu para uma linha: se importar, a categoria, o projeto e o item, o que estorna, a regra e a descrição.
struct LineChoice {
    marked: bool,
    category: String,
    project: String,
    item: String,
    reversal: String,
}

/// A descrição proposta: a mais usada antes com o nome; vazia quando o nome é novo.
fn proposed(line: &ReviewLine) -> String {
    line.descriptions
        .first()
        .map(|use_| use_.description.clone())
        .unwrap_or_default()
}

fn field(line: &ReviewLine, name: &str) -> String {
    format!("linha.{}.{name}", line.index)
}

/// A escolha de `line`, e a sua descrição: como enviada, se a linha foi enviada; senão como proposta.
fn choice(line: &ReviewLine, body: &JsonBody) -> (LineChoice, String) {
    let category = line
        .category
        .as_ref()
        .map(|account| account.id.clone())
        .unwrap_or_default();
    let proposal = |marked| LineChoice {
        marked,
        category: category.clone(),
        project: String::new(),
        item: String::new(),
        reversal: String::new(),
    };
    if line.status != LineStatus::New {
        return (proposal(false), proposed(line));
    }
    let sent = |name: &str| body.value(&field(line, name)).trim().to_owned();
    if sent(SENT).is_empty() {
        return (proposal(true), proposed(line));
    }
    (
        LineChoice {
            marked: !sent(MARK).is_empty(),
            category: sent(CATEGORY),
            project: sent(PROJECT),
            item: sent(ITEM),
            reversal: sent(REVERSAL),
        },
        sent(DESCRIPTION),
    )
}

/// Por que uma linha marcada não pode ser gravada, se não pode.
fn refusal(sheet: &Sheet, line: &ReviewLine, choice: &LineChoice) -> Option<String> {
    if !choice.reversal.is_empty() {
        let known = line
            .targets
            .iter()
            .any(|target| target.key() == choice.reversal);
        return (!known).then(|| string("forms.import.error_reversal", &[]));
    }
    if sheet.offers(&choice.category).is_none() {
        return Some(string("forms.import.error_category", &[]));
    }
    if choice.project.is_empty() {
        return None;
    }
    let Some(project) = sheet.project(&choice.project) else {
        return Some(string("forms.import.error_project", &[]));
    };
    (!project.items.iter().any(|item| item.id == choice.item))
        .then(|| string("forms.import.error_item", &[]))
}

/// As linhas enviadas, conferidas: quantas marcadas, o erro de cada linha recusada e o erro do todo, nenhum quando
/// podem ser gravadas.
struct Check {
    errors: BTreeMap<String, String>,
    general: Option<String>,
}

fn check(sheet: &Sheet, body: &JsonBody) -> Check {
    let mut errors = BTreeMap::new();
    let mut marked = 0;
    for line in &sheet.review.lines {
        let (choice, _) = choice(line, body);
        if !choice.marked {
            continue;
        }
        marked += 1;
        if let Some(error) = refusal(sheet, line, &choice) {
            errors.insert(format!("linha.{}", line.index), error);
        }
    }
    let general = if !sheet.review.document.matches() {
        Some(string("forms.import.error_total", &[]))
    } else if marked == 0 {
        Some(string("forms.import.error_none", &[]))
    } else if !errors.is_empty() {
        Some(string(
            "forms.import.error_lines",
            &[errors.len().to_string().into()],
        ))
    } else {
        None
    };
    Check { errors, general }
}

/// As linhas marcadas, como a confirmação as grava.
fn entries(sheet: &Sheet, body: &JsonBody) -> Vec<ImportEntry> {
    let mut entries = Vec::new();
    for line in &sheet.review.lines {
        let (choice, description) = choice(line, body);
        if !choice.marked {
            continue;
        }
        if !choice.reversal.is_empty() {
            entries.push(ImportEntry {
                line: line.index,
                category: None,
                description,
                item: None,
                reverses: Some(choice.reversal),
            });
            continue;
        }
        let item = sheet.project(&choice.project).and_then(|project| {
            project
                .items
                .iter()
                .find(|item| item.id == choice.item)
                .map(|item| (project.id.clone(), item.id.clone()))
        });
        entries.push(ImportEntry {
            line: line.index,
            category: sheet.offers(&choice.category).cloned(),
            description,
            item,
            reverses: None,
        });
    }
    entries
}

fn day_month(date: Date) -> String {
    format!("{:02}/{:02}", date.day(), date.month())
}

fn route(
    api: &ImportApi,
    handler: fn(&ImportApi, &WebRequest<'_>) -> IngestResult<Response>,
) -> impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static {
    let api = api.clone();
    move |request| handler(&api, request).unwrap_or_else(|error| super::failure(&error))
}

impl WebResource for ImportApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        vec![
            super::get(BASE, |_| super::ok(&Empty {})),
            Route::post(
                &format!("{}{BASE}", super::PREFIX),
                MediaType::MultipartFormData,
                MediaType::ApplicationJson,
                "Multipart",
                "Object",
                false,
                route(self, ImportApi::read),
            ),
            super::get(BATCH, route(self, ImportApi::batch)),
            super::post(BATCH, route(self, ImportApi::confirm)),
        ]
    }
}

impl ImportApi {
    /// O arquivo do multipart (e a sua senha) lido num lote; senão por que não.
    fn read(&self, request: &WebRequest<'_>) -> IngestResult<Response> {
        let refused = |key: &str| super::invalid_field(GENERAL, string(key, &[]));
        let Ok(sent) = request.body_multipart() else {
            return Ok(refused("import.file.required"));
        };
        let Some(file) = sent
            .files(FILE)
            .into_iter()
            .next()
            .filter(|file| !file.filename.trim().is_empty())
        else {
            return Ok(refused("import.file.required"));
        };
        if file.too_large {
            return Ok(refused("import.file.too_large"));
        }
        let Ok(content) = std::fs::read(&file.path) else {
            return Ok(refused("import.unreadable"));
        };
        let mut password: Vec<char> = sent.field(PASSWORD).unwrap_or_default().chars().collect();
        let read = self.imports.read(
            &content,
            (!password.is_empty()).then_some(password.as_mut_slice()),
        );
        password.fill('\0');
        match read {
            Ok(review) => Ok(super::ok(&ImportRead {
                batch: review.batch,
            })),
            Err(BusinessError::Infrastructure(message)) => {
                Err(BusinessError::Infrastructure(message))
            }
            Err(error) => Ok(super::invalid_field(GENERAL, error.render_default())),
        }
    }

    /// O lote do caminho revisto de novo para a conta de `?conta=`; sem ela (ou outra que não está no plano), como está.
    fn review(&self, request: &WebRequest<'_>) -> IngestResult<ImportReview> {
        let batch = request.path_param("lote").unwrap_or_default();
        let chosen = request
            .parameters()
            .get(ACCOUNT)
            .and_then(|id| self.accounts.find(id).ok().flatten());
        match chosen {
            None => self.imports.review(batch),
            Some(account) => self.imports.review_for(batch, &account),
        }
    }

    fn batch(&self, request: &WebRequest<'_>) -> IngestResult<Response> {
        match self.review(request) {
            Ok(review) => Ok(super::ok(&page(&self.sheet(review)?))),
            Err(BusinessError::Infrastructure(message)) => {
                Err(BusinessError::Infrastructure(message))
            }
            // a tela do lote volta ao arquivo, com o aviso
            Err(error) => Ok(super::ok(&ImportGone {
                gone: error.render_default(),
            })),
        }
    }

    /// A revisão com os caminhos das contas, as categorias oferecidas e os projetos, pelo nome, com os seus itens.
    fn sheet(&self, review: ImportReview) -> IngestResult<Sheet> {
        let tree = tree::of(&self.accounts)?;
        let only = |accounts: Vec<Account>| -> Vec<AccountBranch> {
            tree.iter()
                .filter(|branch| accounts.contains(&branch.account))
                .cloned()
                .collect()
        };
        let accounts = only(self.imports.accounts()?);
        let categories = only(self.rules.categories()?);
        let mut projects = Vec::new();
        for project in self.projects.projects()? {
            let mut items = self.projects.items(&project)?;
            items.sort_by_key(|item| item.description.to_lowercase());
            projects.push(SheetProject {
                id: project.id,
                name: project.name,
                items,
            });
        }
        projects.sort_by_key(|project| project.name.to_lowercase());
        Ok(Sheet {
            review,
            tree,
            accounts,
            categories,
            projects,
        })
    }

    /// As linhas enviadas, conferidas, depois gravadas todas ou nenhuma.
    fn confirm(&self, request: &WebRequest<'_>) -> IngestResult<Response> {
        let batch = request.path_param("lote").unwrap_or_default();
        let review = match self.imports.review(batch) {
            Ok(review) => review,
            Err(BusinessError::Infrastructure(message)) => {
                return Err(BusinessError::Infrastructure(message));
            }
            Err(error) => return Ok(gone(&error)),
        };
        let sheet = self.sheet(review)?;
        let body = JsonBody::of(request);
        if !body.valid() {
            return Ok(super::invalid_field(
                GENERAL,
                string("forms.common.invalid", &[]),
            ));
        }
        let checked = check(&sheet, &body);
        if let Some(general) = checked.general {
            let mut errors = checked.errors;
            errors.insert(GENERAL.to_owned(), general);
            return Ok(super::invalid(errors));
        }
        match self
            .confirmation
            .confirm(&sheet.review.batch, &entries(&sheet, &body))
        {
            Ok(confirmed) => Ok(super::written(
                Notice::info(string(
                    "forms.import.written",
                    &[confirmed.written.to_string().into()],
                )),
                None,
            )),
            Err(refused) => {
                if let BusinessError::Infrastructure(message) = refused.error {
                    return Err(BusinessError::Infrastructure(message));
                }
                // o motivo no alto e ao lado da sua linha; o erro do todo não é de linha mostrada
                let reason = refused.error.render_default();
                let line = refused
                    .line
                    .map_or_else(|| "-1".to_owned(), |line| line.to_string());
                Ok(super::invalid(BTreeMap::from([
                    (format!("linha.{line}"), reason.clone()),
                    (
                        GENERAL.to_owned(),
                        string("forms.import.refused", &[reason.into()]),
                    ),
                ])))
            }
        }
    }
}

/// O lote não existe mais: o aviso, e a revisão lê de novo, o que volta ao arquivo (404).
fn gone(error: &BusinessError) -> Response {
    WebResponse::json(
        Status::NOT_FOUND,
        &Written {
            notice: Notice::warning(error.render_default()),
            changed: None,
            reload: true,
        },
    )
}

/// A página de `sheet`.
fn page(sheet: &Sheet) -> ImportPage {
    let document = &sheet.review.document;
    let date = |day: Date| day.format_ddmmyyyy();
    let mut parts = vec![
        string(
            &format!("forms.import.issuer_{}", document.issuer.name()),
            &[],
        ),
        string(&format!("forms.import.kind_{}", document.kind.name()), &[]),
        string(
            "forms.import.period",
            &[date(document.from).into(), date(document.to).into()],
        ),
    ];
    if let Some(account) = &document.account {
        parts.push(string("forms.import.end", &[account.as_str().into()]));
    }
    let sum = document.sum();
    let total = match document.declared {
        None => ImportTotal {
            level: "none".to_owned(),
            text: string("forms.import.total_none", &[formatted(sum).into()]),
        },
        Some(declared) => {
            let ok = declared == sum;
            ImportTotal {
                level: if ok { "ok" } else { "bad" }.to_owned(),
                text: string(
                    if ok {
                        "forms.import.total_ok"
                    } else {
                        "forms.import.total_bad"
                    },
                    &[formatted(declared).into(), formatted(sum).into()],
                ),
            }
        }
    };
    ImportPage {
        batch: sheet.review.batch.clone(),
        file: parts.join(" · "),
        account: sheet.review.account.id.clone(),
        accounts: sheet.accounts.iter().map(AccountBranch::choice).collect(),
        categories: sheet.categories.iter().map(AccountBranch::choice).collect(),
        projects: sheet
            .projects
            .iter()
            .map(|project| ImportProjectRow {
                id: project.id.clone(),
                name: project.name.clone(),
                items: project
                    .items
                    .iter()
                    .map(|item| Choice {
                        value: item.id.clone(),
                        label: item.description.clone(),
                    })
                    .collect(),
            })
            .collect(),
        total,
        done: sheet.done(),
        lines: sheet
            .review
            .lines
            .iter()
            .map(|line| line_row(sheet, line))
            .collect(),
    }
}

fn line_row(sheet: &Sheet, line: &ReviewLine) -> ImportLineRow {
    let parsed = &line.line;
    ImportLineRow {
        index: i64::try_from(line.index).unwrap_or_default(),
        day: day_month(parsed.date),
        name: parsed.name.clone(),
        amount: Amount::of(parsed.amount),
        status: line.status.name().to_owned(),
        source: line.source.name().to_owned(),
        category: line
            .category
            .as_ref()
            .map(|account| account.id.clone())
            .unwrap_or_default(),
        description: proposed(line),
        descriptions: line
            .descriptions
            .iter()
            .map(|use_| Choice {
                value: use_.description.clone(),
                label: string(
                    "forms.import.history_times",
                    &[use_.uses.to_string().into()],
                ),
            })
            .collect(),
        history: line
            .history
            .iter()
            .map(|use_| ImportUse {
                name: use_.name.clone(),
                category: use_.category.id.clone(),
                path: sheet.path(&use_.category),
                uses: use_.uses,
                last: format!("{:02}/{}", use_.last.month(), use_.last.year()),
            })
            .collect(),
        candidates: line
            .targets
            .iter()
            .map(|target| {
                let purchase = &target.purchase;
                let named = purchase.shown();
                let name = match &target.item {
                    None => named,
                    Some(item) => format!("{named} · {}", item.memo.clone().unwrap_or_default()),
                };
                ImportCandidateRow {
                    id: target.key(),
                    day: day_month(target.day),
                    name,
                    category: sheet.path(&target.category),
                    installment: if purchase.installed() {
                        format!("{}/{}", target.installment, purchase.installments)
                    } else {
                        String::new()
                    },
                    amount: Amount::of(MonetaryAmount::ZERO - target.amount),
                }
            })
            .collect(),
    }
}
