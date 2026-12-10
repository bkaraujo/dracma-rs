//! `GET /api/extrato/{selecao}` (`StatementApi.java`): o extrato de uma seleção de contas no mês do período, o segmento
//! sendo o código de [`statement_path`]; sem ele, ou com um que não é código, as contas que o extrato mostra por padrão.
//! A resposta tem o endereço da seleção, que o cliente põe no histórico, as contas que geram extrato, agrupadas por tipo,
//! e o resumo e as linhas das escolhidas, lidas como uma só ([`Combined`]).

use super::entry::projects::EntryProjects;
use super::entry::rules::statement_path;
use super::lines::{Line, Lines};
use super::money::Amount;
use super::tree::{self, AccountBranch};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::chrono::YearMonth;
use br_commons::json_record;
use br_commons::locale::{Formats, Locale};
use br_commons::money::MonetaryAmount;
use br_commons::protocol::http::Response;
use br_commons::serializer::{Map, Node, ToJson};
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::{AccountUseCase, LedgerUseCase, StatementUseCase};
use dracma_accounting::domain::{Account, AccountingResult, Statement, Transaction};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// Onde fica o extrato.
const BASE: &str = "/extrato";
/// O segmento com a seleção.
const SELECTION: &str = "selecao";
/// O código de nenhuma conta: um caractere, nunca um texto Base64.
const NONE: &str = "0";
/// Os bytes de um id.
const ID_BYTES: usize = 16;

/// As rotas do extrato.
pub struct StatementApi {
    accounts: AccountUseCase,
    statements: StatementUseCase,
    ledger: LedgerUseCase,
    projects: Arc<dyn EntryProjects>,
}

impl StatementApi {
    /// Sobre o plano, o extrato, o livro e os projetos.
    pub fn new(
        accounts: AccountUseCase,
        statements: StatementUseCase,
        ledger: LedgerUseCase,
        projects: Arc<dyn EntryProjects>,
    ) -> Self {
        Self {
            accounts,
            statements,
            ledger,
            projects,
        }
    }
}

impl WebResource for StatementApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        let route = |path: &str| {
            let accounts = self.accounts.clone();
            let statements = self.statements.clone();
            let ledger = self.ledger.clone();
            let projects = Arc::clone(&self.projects);
            super::get(path, move |request| {
                open(&accounts, &statements, &ledger, projects.as_ref(), request)
                    .unwrap_or_else(|error| super::failure(&error))
            })
        };
        vec![route(BASE), route(&format!("{BASE}/{{{SELECTION}}}"))]
    }
}

/// Uma conta da lista: o seu extrato em `href`; `current`, a única mostrada.
struct Pick {
    id: String,
    name: String,
    href: String,
    checked: bool,
    current: bool,
}
json_record!(Pick {
    id,
    name,
    href,
    checked,
    current
});

/// As contas de um tipo.
struct Group {
    kind: String,
    accounts: Vec<Pick>,
}

impl ToJson for Group {
    fn to_json(&self) -> Node {
        let mut map = Map::new();
        map.insert("type", self.kind.to_json());
        map.insert("accounts", self.accounts.to_json());
        Node::Map(map)
    }
}

/// Um resumo do mês.
struct Summary {
    opening: Amount,
    increases: Amount,
    decreases: Amount,
    closing: Amount,
}
json_record!(Summary {
    opening,
    increases,
    decreases,
    closing
});

/// Os resumos realizado e projetado, as linhas, e o que dizer quando não há nenhuma.
struct Ledger {
    realized: Summary,
    projected: Summary,
    lines: Vec<Line>,
    empty: String,
}
json_record!(Ledger {
    realized,
    projected,
    lines,
    empty
});

/// A tela: o endereço da seleção, as contas por tipo e o extrato das escolhidas (nenhuma escolhida, nulo).
struct View {
    address: String,
    groups: Vec<Group>,
    ledger: Option<Ledger>,
}

impl ToJson for View {
    fn to_json(&self) -> Node {
        let mut map = Map::new();
        map.insert("address", self.address.to_json());
        map.insert("groups", self.groups.to_json());
        map.insert("ledger", self.ledger.to_json());
        Node::Map(map)
    }
}

fn open(
    accounts: &AccountUseCase,
    statements: &StatementUseCase,
    ledger: &LedgerUseCase,
    projects: &dyn EntryProjects,
    request: &WebRequest<'_>,
) -> AccountingResult<Response> {
    let full = tree::of(accounts)?;
    let shown_tree: Vec<&AccountBranch> = full
        .iter()
        .filter(|branch| branch.account.kind.allow_statement)
        .collect();
    if shown_tree.is_empty() {
        return Ok(super::ok(&View {
            address: BASE.to_owned(),
            groups: Vec::new(),
            ledger: None,
        }));
    }
    let picked = selection(request, &full, &shown_tree);
    let month = super::period(request);
    let shown: Vec<&Account> = shown_tree
        .iter()
        .map(|branch| &branch.account)
        .filter(|account| picked.contains(account.id.as_str()))
        .collect();
    let single = picked.len() == 1;
    let mut by_order: BTreeMap<i32, (String, Vec<Pick>)> = BTreeMap::new();
    for branch in &shown_tree {
        let kind = &branch.account.kind;
        by_order
            .entry(kind.order)
            .or_insert_with(|| (tree::kind_label(&kind.code), Vec::new()))
            .1
            .push(pick(branch, &picked, single, &full));
    }
    let groups = by_order
        .into_values()
        .map(|(kind, accounts)| Group { kind, accounts })
        .collect();
    let mut read = Vec::new();
    for account in shown {
        match statements.month(account, month) {
            Ok(statement) => read.push(statement),
            Err(error @ BusinessError::Infrastructure(_)) => return Err(error),
            Err(_) => {}
        }
    }
    let selected: Vec<&str> = picked.iter().map(String::as_str).collect();
    Ok(super::ok(&View {
        address: statement_path(&full, &selected),
        groups,
        ledger: self::ledger(&read, month, &full, ledger, projects)?,
    }))
}

/// Os ids do segmento do endereço; sem ele, ou com um que não é código, as contas mostradas por padrão.
fn selection(
    request: &WebRequest<'_>,
    full: &[AccountBranch],
    shown: &[&AccountBranch],
) -> HashSet<String> {
    let code = request.path_param(SELECTION).unwrap_or_default();
    let decoded = if code.is_empty() {
        None
    } else {
        decode(full, code)
    };
    decoded.unwrap_or_else(|| {
        shown
            .iter()
            .filter(|branch| branch.account.kind.default_statement)
            .map(|branch| branch.account.id.clone())
            .collect()
    })
}

fn pick(
    branch: &AccountBranch,
    picked: &HashSet<String>,
    single: bool,
    full: &[AccountBranch],
) -> Pick {
    let id = branch.account.id.clone();
    let checked = picked.contains(&id);
    Pick {
        href: statement_path(full, &[id.as_str()]),
        name: branch.account.name.clone(),
        id,
        checked,
        current: checked && single,
    }
}

/// Os ids das contas em `code` que estão em `full`; `None` quando o código não é um (`StatementSelection.decode`). Um id
/// que não está mais no plano (uma conta excluída depois de o endereço ser guardado) fica de fora.
fn decode(full: &[AccountBranch], code: &str) -> Option<HashSet<String>> {
    if code == NONE {
        return Some(HashSet::new());
    }
    let bytes = base64_url(code)?;
    if !bytes.len().is_multiple_of(ID_BYTES) {
        return None;
    }
    let known: HashSet<&str> = full
        .iter()
        .map(|branch| branch.account.id.as_str())
        .collect();
    Some(
        bytes
            .chunks(ID_BYTES)
            .map(uuid)
            .filter(|id| known.contains(id.as_str()))
            .collect(),
    )
}

/// Base64 URL, com ou sem preenchimento; `None` quando não é.
fn base64_url(code: &str) -> Option<Vec<u8>> {
    if code.contains(['+', '/']) {
        return None;
    }
    let mut text: String = code
        .chars()
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            other => other,
        })
        .collect();
    if !text.ends_with('=') {
        match text.len() % 4 {
            0 => {}
            1 => return None,
            missing => text.push_str(&"=".repeat(4 - missing)),
        }
    }
    br_commons::crypto::base64_decode(&text)
}

/// 16 bytes como UUID (`8-4-4-4-12`, minúsculo).
fn uuid(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// O resumo e as linhas de `read` como um só; nenhum escolhido, nenhum extrato.
fn ledger(
    read: &[Statement],
    month: YearMonth,
    full: &[AccountBranch],
    ledger: &LedgerUseCase,
    projects: &dyn EntryProjects,
) -> AccountingResult<Option<Ledger>> {
    if read.is_empty() {
        return Ok(None);
    }
    let statement = Combined::of(read);
    let owners = projects.owners(&statement.lines)?;
    let value = |transaction: &Transaction| statement.value(transaction);
    let counterparts = |transaction: &Transaction| statement.counterparts(transaction);
    let badge = |_: &Transaction| None;
    let realized = |transaction: &Transaction| transaction.realized;
    let open = |_: &Transaction| false;
    let lines = Lines {
        tree: full,
        closed: ledger.closed_period()?,
        owners: &owners,
        value: &value,
        counterparts: &counterparts,
        badge: &badge,
        realized: &realized,
        open: &open,
    };
    let label = Formats::new(Locale::current()).month_long(month);
    Ok(Some(Ledger {
        realized: Summary {
            opening: Amount::of(statement.opening),
            increases: Amount::of(statement.increases()),
            decreases: Amount::of(statement.decreases()),
            closing: Amount::of(statement.closing()),
        },
        projected: Summary {
            opening: Amount::of(statement.projected_opening()),
            increases: Amount::of(statement.projected_increases()),
            decreases: Amount::of(statement.projected_decreases()),
            closing: Amount::of(statement.projected_closing()),
        },
        lines: lines.of(&statement.lines),
        empty: string("forms.statement.empty", &[label.as_str().into()]),
    }))
}

/// Os extratos de várias contas lidos como um (`Combined.java`): a abertura é a soma das deles; as linhas, os
/// lançamentos que tocam qualquer uma, cada um uma vez, pela data da compra, o mais recente primeiro; o efeito de uma
/// linha é a soma do efeito em cada. Uma transferência entre duas delas, então, não move nada. Uma conta abaixo de
/// outra da seleção fica de fora, pois o extrato da de cima já a tem. Os planejados movem só o saldo projetado.
struct Combined<'a> {
    parts: Vec<&'a Statement>,
    opening: MonetaryAmount,
    pending: MonetaryAmount,
    lines: Vec<&'a Transaction>,
}

impl<'a> Combined<'a> {
    /// A combinação de `statements`, todos do mesmo mês.
    fn of(statements: &'a [Statement]) -> Self {
        let parts: Vec<&Statement> = statements
            .iter()
            .filter(|part| {
                !statements
                    .iter()
                    .any(|other| part.account.hangs_below(|above| above == &other.account))
            })
            .collect();
        let mut lines: Vec<&Transaction> = Vec::new();
        for part in &parts {
            for line in &part.lines {
                if !lines.iter().any(|seen| seen.id == line.id) {
                    lines.push(line);
                }
            }
        }
        lines.sort_by_key(|line| std::cmp::Reverse(line.date()));
        let sum = |pick: fn(&Statement) -> MonetaryAmount| {
            parts
                .iter()
                .fold(MonetaryAmount::ZERO, |total, part| total + pick(part))
        };
        Self {
            opening: sum(|part| part.opening),
            pending: sum(|part| part.pending),
            parts,
            lines,
        }
    }

    /// O que as linhas realizadas subiram o saldo no mês.
    fn increases(&self) -> MonetaryAmount {
        self.sum(true, MonetaryAmount::is_positive)
    }

    /// O que as linhas realizadas baixaram o saldo no mês.
    fn decreases(&self) -> MonetaryAmount {
        self.sum(true, MonetaryAmount::is_negative)
    }

    fn closing(&self) -> MonetaryAmount {
        self.opening + self.increases() + self.decreases()
    }

    /// A abertura mais os planejados antes do mês.
    fn projected_opening(&self) -> MonetaryAmount {
        self.opening + self.pending
    }

    fn projected_increases(&self) -> MonetaryAmount {
        self.sum(false, MonetaryAmount::is_positive)
    }

    fn projected_decreases(&self) -> MonetaryAmount {
        self.sum(false, MonetaryAmount::is_negative)
    }

    fn projected_closing(&self) -> MonetaryAmount {
        self.projected_opening() + self.projected_increases() + self.projected_decreases()
    }

    /// O efeito de `transaction` nas contas juntas.
    fn value(&self, transaction: &Transaction) -> MonetaryAmount {
        self.parts.iter().fold(MonetaryAmount::ZERO, |total, part| {
            total + part.value(transaction)
        })
    }

    /// A parte de [`Combined::value`] movida pelos estornos (`reversal`) ou pela compra.
    fn value_of(&self, transaction: &Transaction, reversal: bool) -> MonetaryAmount {
        self.parts.iter().fold(MonetaryAmount::ZERO, |total, part| {
            total + part.value_of(transaction, reversal)
        })
    }

    /// As contas de `transaction` fora de toda conta da seleção.
    fn counterparts(&self, transaction: &Transaction) -> Vec<Account> {
        let each: Vec<Vec<Account>> = self
            .parts
            .iter()
            .map(|part| part.counterparts(transaction))
            .collect();
        each.first().map_or_else(Vec::new, |first| {
            first
                .iter()
                .filter(|other| each.iter().all(|part| part.contains(other)))
                .cloned()
                .collect()
        })
    }

    /// Os valores das linhas que `kept` guarda; `realized`, só das realizadas.
    fn sum(&self, realized: bool, kept: fn(MonetaryAmount) -> bool) -> MonetaryAmount {
        self.lines
            .iter()
            .filter(|line| !realized || line.realized)
            .flat_map(|line| [self.value_of(line, false), self.value_of(line, true)])
            .filter(|amount| kept(*amount))
            .fold(MonetaryAmount::ZERO, |total, amount| total + amount)
    }
}

#[cfg(test)]
mod tests;
