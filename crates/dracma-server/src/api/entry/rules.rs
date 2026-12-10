//! As regras do formulário de um lançamento (`EntryRules` do Java): data, descrição e linhas, cada uma um movimento: o
//! dia e a parcela, a conta de que sai, um valor positivo e a conta em que entra. Cada linha é um par de pernas que soma
//! zero, e o lançamento sempre fecha; as pernas da mesma conta, sentido, parcela, dia, item e vínculo somam-se numa.
//! Um lançamento gravado muda nos seus detalhes ([`super::details`]), que o regrava aqui ([`EntryRules::attempt`]).

use super::line::EntryLine;
use super::projects::{Entries, ItemLink, LegItem};
use crate::api::money;
use crate::api::tree::{self, AccountBranch};
use crate::api::{Choice, GENERAL};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::app::{
    AccountUseCase, LedgerUseCase, TransactionCreateSpec, TransactionUpdateSpec,
};
use dracma_accounting::domain::installments::{self, MAX as INSTALLMENTS_MAX};
use dracma_accounting::domain::{
    Account, AccountingResult, DESCRIPTION_MAX, Transaction, TransactionNature, TransactionSplit,
};
use std::collections::{BTreeMap, HashMap, HashSet};

/// A escolha da lista de itens que faz do lançamento um item próprio.
pub const NEW_ITEM: &str = "novo";
/// Até tantas parcelas, a compra toda é marcada realizada de uma vez.
const SHORT: usize = 12;
/// O máximo de linhas.
pub const MAX_LINES: i32 = INSTALLMENTS_MAX;
/// O valor da caixa `realized` marcada.
pub const CHECKED: &str = "1";
/// O campo do número de linhas.
pub const LINES: &str = "lines";
/// O campo da data.
pub const DATE: &str = "date";
/// O campo da descrição.
pub const DESCRIPTION: &str = "description";
/// O campo da observação.
pub const ANNOTATION: &str = "annotation";
/// O campo da marca de realizado.
pub const REALIZED: &str = "realized";

/// As recusas do vínculo de uma perna: o caso de uso nomeia a perna, e o erro vai para o item da sua linha.
const LINK_RULES: [&str; 3] = [
    "transaction.item.required",
    "transaction.item.project",
    "project.item.no_expense",
];
/// O nome de item curto: o erro vai para o memo da linha da perna.
const MEMO_SHORT: &str = "transaction.split.memo_too_short";
/// As recusas do caso de uso que são de um campo; outra é do formulário todo.
const FIELD_OF_RULE: [(&str, &str); 6] = [
    ("transaction.description.too_long", DESCRIPTION),
    ("transaction.annotation.too_long", ANNOTATION),
    ("ledger.closed", DATE),
    ("transaction.item.required", "projectItem"),
    ("transaction.item.project", "projectItem"),
    ("project.item.no_expense", "projectItem"),
];

/// A conta de que o dinheiro da linha sai.
pub fn from(line: usize) -> String {
    format!("from{line}")
}
/// A conta em que o dinheiro da linha entra.
pub fn to(line: usize) -> String {
    format!("to{line}")
}
/// O valor da linha.
pub fn amount(line: usize) -> String {
    format!("amount{line}")
}
/// A parcela da linha; em branco, paga de uma vez.
pub fn installment(line: usize) -> String {
    format!("installment{line}")
}
/// O dia da parcela da linha; em branco, o da regra.
pub fn due(line: usize) -> String {
    format!("due{line}")
}
/// A marca de realizado da linha.
pub fn paid(line: usize) -> String {
    format!("paid{line}")
}
/// O projeto da linha.
pub fn line_project(line: usize) -> String {
    format!("lineProject{line}")
}
/// O item do projeto da linha.
pub fn line_item(line: usize) -> String {
    format!("lineItem{line}")
}
/// O item que a linha é.
pub fn memo(line: usize) -> String {
    format!("memo{line}")
}

/// Os campos de uma linha, na ordem em que aparecem.
pub fn row(line: usize) -> [String; 9] {
    [
        due(line),
        installment(line),
        from(line),
        amount(line),
        to(line),
        memo(line),
        line_project(line),
        line_item(line),
        paid(line),
    ]
}

/// O lançamento gravado, ou as recusas, cada uma pelo nome do seu campo.
pub type Attempt = Result<Transaction, BTreeMap<String, String>>;

/// O que se lê de um formulário: o texto de cada campo, vazio quando não veio.
pub type Values<'a> = &'a dyn Fn(&str) -> String;

/// As regras, sobre o plano, o lançamento e o livro.
#[derive(Clone)]
pub struct EntryRules {
    /// O plano de contas.
    pub accounts: AccountUseCase,
    /// O lançamento e os projetos.
    pub entries: Entries,
    /// O livro.
    pub ledger: LedgerUseCase,
}

/// A chave que soma pernas: conta, sentido, parcela, dia, item e vínculo.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EntryLeg {
    account: String,
    nature: TransactionNature,
    installment: Option<i32>,
    due: Option<Date>,
    memo: Option<String>,
    link: String,
}

/// O vínculo de uma linha a um projeto.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EntryLink {
    project: Option<String>,
    item: Option<String>,
    fresh: bool,
}

impl EntryLink {
    const NONE: Self = Self {
        project: None,
        item: None,
        fresh: false,
    };

    fn key(&self) -> String {
        format!(
            "{}/{}{}",
            self.project.as_deref().unwrap_or_default(),
            self.item.as_deref().unwrap_or_default(),
            if self.fresh { "/novo" } else { "" }
        )
    }
}

/// Uma parte da linha lida: o valor, ou recusada (com o erro já no seu campo).
type Part<T> = Result<T, ()>;

impl EntryRules {
    /// O plano sem as raízes, como as linhas o oferecem.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn tree(&self) -> AccountingResult<Vec<AccountBranch>> {
        Ok(tree::of(&self.accounts)?
            .into_iter()
            .filter(|branch| branch.depth > 0)
            .collect())
    }

    /// As contas do formulário: as não inativas, e as que `original` move.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn offered(&self, original: Option<&Transaction>) -> AccountingResult<Vec<AccountBranch>> {
        let moved: HashSet<&str> = original
            .map(|transaction| {
                transaction
                    .splits
                    .iter()
                    .map(|split| split.account.id.as_str())
                    .collect()
            })
            .unwrap_or_default();
        Ok(self
            .tree()?
            .into_iter()
            .filter(|branch| !branch.account.frozen() || moved.contains(branch.account.id.as_str()))
            .collect())
    }

    /// Se a linha `line` dos detalhes está trancada: a de uma parcela de `original` que conta até o fim do mês fechado.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn locked_lines(&self, original: &Transaction) -> AccountingResult<Vec<bool>> {
        let stored = EntryLine::of(original, &self.items(original)?);
        let closed = match self.ledger.closed_period()? {
            Some(closed) if original.installed() => closed,
            _ => return Ok(vec![false; stored.len()]),
        };
        Ok(stored
            .iter()
            .map(|line| line.due.is_some_and(|due| due <= closed.last_day()))
            .collect())
    }

    /// O item de projeto de cada perna de `transaction` num, pelo id da perna.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn items(&self, transaction: &Transaction) -> AccountingResult<HashMap<String, LegItem>> {
        self.entries.projects.items_of(transaction)
    }

    /// Os campos de `transaction` como gravado, com o projeto e o item de cada linha.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn shown(&self, transaction: &Transaction) -> AccountingResult<HashMap<String, String>> {
        Ok(values(transaction, &self.items(transaction)?))
    }

    /// Os projetos que uma linha oferece: nenhum, depois cada projeto.
    pub fn project_choices(&self) -> Vec<Choice> {
        let mut choices = vec![Choice {
            value: String::new(),
            label: string("forms.entry.project_none", &[]),
        }];
        choices.extend(self.entries.projects.choices());
        choices
    }

    /// Os itens que a linha oferece no projeto `project`: nenhum, então, com o projeto, "novo item" e os seus itens.
    pub fn project_items(&self, project: &str) -> Vec<Choice> {
        let mut choices = vec![Choice {
            value: String::new(),
            label: string("forms.entry.project_item_none", &[]),
        }];
        if let Some(items) = self.entries.projects.items(project) {
            choices.push(Choice {
                value: NEW_ITEM.to_owned(),
                label: string("forms.entry.project_item_new", &[]),
            });
            choices.extend(items);
        }
        choices
    }

    /// Confere os campos de um lançamento novo e o grava: o gravado, ou as recusas, cada uma pelo seu campo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn create(&self, value: Values<'_>) -> AccountingResult<Attempt> {
        let tree = self.tree()?;
        let mut errors = BTreeMap::new();
        let date = date(value, &mut errors);
        let mut line_of = Vec::new();
        let mut links = HashMap::new();
        let splits = self.splits(
            value,
            &tree,
            &mut errors,
            false,
            false,
            &mut line_of,
            &mut links,
        );
        let Some(date) = date.filter(|_| errors.is_empty()) else {
            return Ok(Err(errors));
        };
        let annotation = value(ANNOTATION);
        let spec = TransactionCreateSpec {
            name: None,
            description: value(DESCRIPTION),
            posted_on: date,
            annotation: (!annotation.trim().is_empty()).then_some(annotation),
            realized: value(REALIZED) == CHECKED,
            installments: None,
            splits,
        };
        outcome(self.entries.create(spec, &links), &line_of)
    }

    /// Confere os campos de `value` e regrava `original`: o regravado, ou as recusas, cada uma pelo seu campo.
    /// `realized`: o do lançamento todo, que uma compra parcelada longa mantém como gravado.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn attempt(
        &self,
        original: &Transaction,
        realized: bool,
        value: Values<'_>,
    ) -> AccountingResult<Attempt> {
        let tree = self.tree()?;
        let mut errors = BTreeMap::new();
        let mut line_of = Vec::new();
        let mut links = HashMap::new();
        let splits = self.splits(
            value,
            &tree,
            &mut errors,
            shared(original),
            yearly(original),
            &mut line_of,
            &mut links,
        );
        if !errors.is_empty() {
            return Ok(Err(errors));
        }
        let spec = TransactionUpdateSpec {
            original: original.clone(),
            description: Some(value(DESCRIPTION)),
            annotation: Some(value(ANNOTATION)),
            realized,
            splits,
        };
        outcome(self.entries.update(spec, &links), &line_of)
    }

    /// A descrição, obrigatória, e as pernas das linhas preenchidas, duas por linha, as de mesma chave somadas numa; o
    /// que está errado vai para `errors`. `shared`: toda linha move entre as contas da primeira. `marked`: cada perna
    /// recebe a marca de realizado das suas linhas, realizada quando todas estão. `line_of` recebe a linha de cada
    /// perna, a primeira que a fez; `links`, o vínculo de cada perna num projeto, pelo id.
    #[expect(clippy::too_many_arguments, reason = "o que o formulário lê e devolve")]
    fn splits(
        &self,
        value: Values<'_>,
        tree: &[AccountBranch],
        errors: &mut BTreeMap<String, String>,
        shared: bool,
        marked: bool,
        line_of: &mut Vec<usize>,
        links: &mut HashMap<String, ItemLink>,
    ) -> Vec<TransactionSplit> {
        if value(DESCRIPTION).trim().is_empty() {
            errors.insert(DESCRIPTION.to_owned(), string("forms.common.required", &[]));
        }
        struct Gathered {
            key: EntryLeg,
            account: Account,
            amount: MonetaryAmount,
            mark: Option<bool>,
            line: usize,
            link: EntryLink,
        }
        let mut legs: Vec<Gathered> = Vec::new();
        for line in 0..lines(value) {
            let mark = value(&paid(line)) == CHECKED;
            let of_line = read_line(line, value, tree, errors, shared);
            let link = if of_line.is_empty() {
                EntryLink::NONE
            } else {
                self.link(line, value, errors)
            };
            for split in of_line {
                let key = EntryLeg {
                    account: split.account.id.clone(),
                    nature: split.nature,
                    installment: split.installment,
                    due: split.due,
                    memo: split.memo.clone(),
                    link: link.key(),
                };
                match legs.iter_mut().find(|leg| leg.key == key) {
                    Some(leg) => {
                        leg.amount = leg.amount.plus(split.amount).unwrap_or(leg.amount);
                        if marked {
                            leg.mark = Some(leg.mark.unwrap_or(true) && mark);
                        }
                    }
                    None => legs.push(Gathered {
                        key,
                        account: split.account.clone(),
                        amount: split.amount,
                        mark: marked.then_some(mark),
                        line,
                        link: link.clone(),
                    }),
                }
            }
        }
        legs.into_iter()
            .map(|leg| {
                line_of.push(leg.line);
                let split = TransactionSplit::full(
                    br_commons::strings::uuid(),
                    leg.account,
                    leg.key.nature,
                    leg.amount,
                    leg.key.installment,
                    leg.key.due,
                    leg.mark,
                    false,
                    leg.key.memo,
                    false,
                );
                if let Some(project) = leg.link.project {
                    links.insert(
                        split.id.clone(),
                        ItemLink {
                            project,
                            item: leg.link.item,
                            fresh: leg.link.fresh,
                        },
                    );
                }
                split
            })
            .collect()
    }

    /// O vínculo da linha: nenhum sem projeto; com um, um item dele ou "novo item". Um id que não é projeto é erro do
    /// projeto da linha; um item que não é do projeto, ou um item sem projeto, erro do item.
    fn link(
        &self,
        line: usize,
        value: Values<'_>,
        errors: &mut BTreeMap<String, String>,
    ) -> EntryLink {
        let project_id = value(&line_project(line)).trim().to_owned();
        let item_id = value(&line_item(line)).trim().to_owned();
        let projects = &self.entries.projects;
        let mut project = None;
        if !project_id.is_empty() {
            if projects.items(&project_id).is_none() {
                errors.insert(line_project(line), string("forms.common.invalid", &[]));
                return EntryLink::NONE;
            }
            project = Some(project_id);
        }
        if item_id.is_empty() {
            return EntryLink {
                project,
                item: None,
                fresh: false,
            };
        }
        if item_id == NEW_ITEM && project.is_some() {
            return EntryLink {
                project,
                item: None,
                fresh: true,
            };
        }
        if project.is_some() && projects.project_of(&item_id) == project {
            return EntryLink {
                project,
                item: Some(item_id),
                fresh: false,
            };
        }
        errors.insert(line_item(line), string("forms.common.invalid", &[]));
        EntryLink::NONE
    }
}

/// O gravado, ou a recusa ao lado do seu campo.
fn outcome(result: AccountingResult<Transaction>, line_of: &[usize]) -> AccountingResult<Attempt> {
    match result {
        Ok(written) => Ok(Ok(written)),
        Err(error @ BusinessError::Infrastructure(_)) => Err(error),
        Err(error) => Ok(Err(errors(&error, line_of))),
    }
}

/// A recusa do caso de uso ao lado do seu campo: uma do vínculo de uma perna, ao lado do item da linha da perna que ela
/// nomeia; um nome de item curto, ao lado do memo; outra, pelo campo da regra.
fn errors(error: &BusinessError, line_of: &[usize]) -> BTreeMap<String, String> {
    let leg_line = || {
        let leg = match error.args().first() {
            Some(br_commons::business::Arg::Int(leg)) => usize::try_from(*leg).unwrap_or(0),
            _ => 0,
        };
        // uma compra parcelada repartida de novo tem mais pernas que as enviadas: as além delas são da última linha
        line_of
            .get(leg.min(line_of.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0)
    };
    let field = if LINK_RULES.contains(&error.key()) {
        line_item(leg_line())
    } else if error.key() == MEMO_SHORT {
        memo(leg_line())
    } else {
        FIELD_OF_RULE
            .iter()
            .find(|(key, _)| *key == error.key())
            .map_or(GENERAL, |(_, field)| field)
            .to_owned()
    };
    BTreeMap::from([(field, error.render_default())])
}

/// Se `original` é uma compra parcelada no cartão, cujas contas são as da primeira linha.
pub fn shared(original: &Transaction) -> bool {
    original.installed() && installments::on_credit(original)
}

/// Se `original` é uma compra parcelada longa fora do cartão: cada linha é marcada realizada sozinha.
pub fn yearly(original: &Transaction) -> bool {
    original.installed()
        && !installments::on_credit(original)
        && original
            .splits
            .iter()
            .map(|split| split.installment)
            .collect::<HashSet<_>>()
            .len()
            > SHORT
}

/// As duas pernas de uma linha; nenhuma para uma linha em branco ou com uma parte recusada. `shared`: as contas são as
/// da primeira linha.
fn read_line(
    line: usize,
    value: Values<'_>,
    tree: &[AccountBranch],
    errors: &mut BTreeMap<String, String>,
    shared: bool,
) -> Vec<TransactionSplit> {
    let accounts = if shared { 0 } else { line };
    let source = value(&from(accounts));
    let destination = value(&to(accounts));
    let text = value(&amount(line)).trim().to_owned();
    let typed = value(&installment(line)).trim().to_owned();
    let blank = |texts: &[&str]| texts.iter().all(|text| text.trim().is_empty());
    let skip = if shared {
        line > 0 && blank(&[&text, &typed])
    } else {
        blank(&[&source, &destination, &text])
    };
    if skip {
        return Vec::new();
    }
    let out = account(&from(accounts), &source, tree, errors);
    let into = account(&to(accounts), &destination, tree, errors);
    let amount = read_amount(line, &text, errors);
    let number = read_installment(line, &typed, errors);
    let due = read_due(line, value(&due(line)).trim(), errors);
    let memo = read_memo(line, value(&memo(line)).trim(), errors);
    let (Some(out), Some(into), Some(amount), Ok(number), Ok(due), Ok(memo)) =
        (out, into, amount, number, due, memo)
    else {
        return Vec::new();
    };
    [
        (out, TransactionNature::Outgoing),
        (into, TransactionNature::Incoming),
    ]
    .into_iter()
    .map(|(account, nature)| {
        TransactionSplit::with(
            br_commons::strings::uuid(),
            account,
            nature,
            amount,
            number,
            due,
        )
        .with_memo(Some(memo.clone()))
    })
    .collect()
}

/// O item digitado; longo demais, o erro no campo.
fn read_memo(line: usize, text: &str, errors: &mut BTreeMap<String, String>) -> Part<String> {
    if text.chars().count() <= DESCRIPTION_MAX {
        return Ok(text.to_owned());
    }
    errors.insert(memo(line), string("forms.common.invalid", &[]));
    Err(())
}

/// O dia digitado, `None` em branco; um que não é data, o erro no campo.
fn read_due(line: usize, text: &str, errors: &mut BTreeMap<String, String>) -> Part<Option<Date>> {
    if text.is_empty() {
        return Ok(None);
    }
    match Date::parse_iso(text) {
        Some(day) => Ok(Some(day)),
        None => {
            errors.insert(due(line), string("forms.common.invalid", &[]));
            Err(())
        }
    }
}

/// A parcela digitada, `None` em branco; uma que não é número de 1 ao máximo, o erro no campo.
fn read_installment(
    line: usize,
    text: &str,
    errors: &mut BTreeMap<String, String>,
) -> Part<Option<i32>> {
    if text.is_empty() {
        return Ok(None);
    }
    match text.parse::<i32>() {
        Ok(number) if (1..=INSTALLMENTS_MAX).contains(&number) => Ok(Some(number)),
        _ => {
            errors.insert(installment(line), string("forms.common.invalid", &[]));
            Err(())
        }
    }
}

/// A conta de `id` no campo `field`, ou `None` com o erro no campo.
fn account(
    field: &str,
    id: &str,
    tree: &[AccountBranch],
    errors: &mut BTreeMap<String, String>,
) -> Option<Account> {
    if let Some(found) = tree::find(tree, id) {
        return Some(found.account.clone());
    }
    let key = if id.trim().is_empty() {
        "forms.common.required"
    } else {
        "forms.common.invalid"
    };
    errors.insert(field.to_owned(), string(key, &[]));
    None
}

/// O valor positivo digitado, ou `None` com o erro no campo da linha.
fn read_amount(
    line: usize,
    text: &str,
    errors: &mut BTreeMap<String, String>,
) -> Option<MonetaryAmount> {
    match money::parse(text) {
        Ok(amount) if amount.is_positive() => Some(amount),
        _ => {
            let key = if text.is_empty() {
                "forms.common.required"
            } else {
                "forms.common.invalid"
            };
            errors.insert(amount(line), string(key, &[]));
            None
        }
    }
}

fn date(value: Values<'_>, errors: &mut BTreeMap<String, String>) -> Option<Date> {
    let text = value(DATE);
    let parsed = Date::parse_iso(&text);
    if parsed.is_none() {
        let key = if text.trim().is_empty() {
            "forms.common.required"
        } else {
            "forms.common.invalid"
        };
        errors.insert(DATE.to_owned(), string(key, &[]));
    }
    parsed
}

fn lines(value: Values<'_>) -> usize {
    value(LINES)
        .parse::<i32>()
        .map_or(1, |count| count.clamp(1, MAX_LINES))
        .try_into()
        .unwrap_or(1)
}

/// Os campos de `transaction` como o formulário os mostra, as pernas emparelhadas em linhas ([`EntryLine::of`]), cada
/// uma com o item de projeto de `items` em que está.
pub fn values(
    transaction: &Transaction,
    items: &HashMap<String, LegItem>,
) -> HashMap<String, String> {
    let mut values = HashMap::new();
    values.insert(DATE.to_owned(), transaction.date().to_string());
    values.insert(DESCRIPTION.to_owned(), transaction.label());
    values.insert(
        ANNOTATION.to_owned(),
        transaction.annotation.clone().unwrap_or_default(),
    );
    values.insert(
        REALIZED.to_owned(),
        if transaction.realized { CHECKED } else { "" }.to_owned(),
    );
    let lines = EntryLine::of(transaction, items);
    values.insert(LINES.to_owned(), lines.len().to_string());
    for (line, shown) in lines.iter().enumerate() {
        values.insert(
            due(line),
            shown.due.map(|day| day.to_string()).unwrap_or_default(),
        );
        values.insert(
            installment(line),
            shown
                .installment
                .map(|number| number.to_string())
                .unwrap_or_default(),
        );
        values.insert(from(line), shown.from.id.clone());
        values.insert(amount(line), money::plain(shown.amount));
        values.insert(to(line), shown.to.id.clone());
        values.insert(
            paid(line),
            if shown.realized { CHECKED } else { "" }.to_owned(),
        );
        values.insert(memo(line), shown.memo.clone().unwrap_or_default());
        values.insert(
            line_project(line),
            shown
                .item
                .as_ref()
                .map(|item| item.project.clone())
                .unwrap_or_default(),
        );
        values.insert(
            line_item(line),
            shown
                .item
                .as_ref()
                .map(|item| item.item.clone())
                .unwrap_or_default(),
        );
    }
    values
}

/// O extrato onde o aviso de um lançamento novo leva: a sua primeira perna numa conta financeira, senão a primeira.
/// `full`: toda conta do plano, raízes também.
pub fn statement(transaction: &Transaction, full: &[AccountBranch]) -> String {
    let shown = transaction
        .splits
        .iter()
        .map(|split| &split.account)
        .find(|account| account.kind.nature.financial)
        .or_else(|| transaction.splits.first().map(|split| &split.account));
    let selected: Vec<&str> = shown
        .map(|account| account.id.as_str())
        .into_iter()
        .collect();
    statement_path(full, &selected)
}

/// O endereço do extrato das contas de ids `selected` (`StatementSelection.path`): os ids, 16 bytes cada, na ordem da
/// árvore, em Base64 URL sem preenchimento; nenhuma conta é `0`.
pub fn statement_path(full: &[AccountBranch], selected: &[&str]) -> String {
    let mut bytes = Vec::new();
    for branch in full {
        if selected.contains(&branch.account.id.as_str()) {
            let hex: String = branch
                .account
                .id
                .chars()
                .filter(char::is_ascii_hexdigit)
                .collect();
            for index in (0..hex.len().min(32)).step_by(2) {
                bytes.push(u8::from_str_radix(&hex[index..index + 2], 16).unwrap_or(0));
            }
        }
    }
    if bytes.is_empty() {
        return "/extrato/0".to_owned();
    }
    let code: String = br_commons::crypto::base64_encode(&bytes)
        .trim_end_matches('=')
        .chars()
        .map(|c| match c {
            '+' => '-',
            '/' => '_',
            other => other,
        })
        .collect();
    format!("/extrato/{code}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_statement_of_an_account_is_its_id_in_url_safe_base64() {
        let account = dracma_accounting::domain::Account::new(
            "fbff0000-0000-0000-0000-00000000003e",
            "X",
            dracma_accounting::domain::AccountType {
                code: "BANK".to_owned(),
                nature: dracma_accounting::domain::AccountNature {
                    code: "FINANCE".to_owned(),
                    financial: true,
                },
                order: 1,
                allow_statement: true,
                reversed: false,
                balance_sheet: false,
                default_statement: true,
                evolution: false,
                revenue: false,
            },
            None,
        );
        let full = tree::branches(vec![account.clone()]);
        assert_eq!(statement_path(&full, &[]), "/extrato/0");
        assert_eq!(
            statement_path(&full, &[&account.id]),
            "/extrato/-_8AAAAAAAAAAAAAAAAAPg"
        );
    }
}
