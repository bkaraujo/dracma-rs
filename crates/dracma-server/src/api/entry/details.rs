//! As regras da alteração e do estorno de um lançamento gravado (`EntryDetailsRules` do Java). A alteração envia só o que
//! mudou, com os nomes do formulário (`due3`, `amount3`...) e as linhas tiradas (`removed`); o resto vem do lançamento
//! como gravado, e o todo é regravado pelas regras de um lançamento novo ([`EntryRules::attempt`]). O estorno lê só as
//! linhas alteradas: um valor igual ao da linha estorna a sua parcela; um menor devolve parte do item da linha; em branco
//! tira o estorno da parcela.

use super::line::EntryLine;
use super::rules::{self, ANNOTATION, DESCRIPTION, EntryRules, LINES, REALIZED};
use crate::api::Choice;
use crate::api::money;
use crate::api::tree::AccountBranch;
use crate::l10n::string;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::app::{ItemRefund, TransactionReverseSpec};
use dracma_accounting::domain::{
    AccountingResult, Transaction, TransactionNature, TransactionSplit,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// O dia do estorno de uma linha.
const REVERSAL_DAY: &str = "reversalDay";
/// O valor do estorno de uma linha.
const REFUND: &str = "refund";
/// Uma devolução de item tirada, pelo seu número.
const DROP: &str = "dropRefund";
/// Uma parcela estornada tirada, pelo seu número.
const DROP_INSTALLMENT: &str = "dropInstallment";
/// As linhas tiradas da alteração.
const REMOVED: &str = "removed";

/// Uma razão de não gravar: `field`, o controle da tela ao lado do qual aparece; `None`, da gravação toda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryRefusal {
    /// O controle.
    pub field: Option<String>,
    /// A mensagem.
    pub message: String,
}
br_commons::json_record!(EntryRefusal { field, message });

impl EntryRefusal {
    /// Uma razão da gravação toda.
    pub fn of(message: String) -> Self {
        Self {
            field: None,
            message,
        }
    }

    fn at(field: String, message: String) -> Self {
        Self {
            field: Some(field),
            message,
        }
    }
}

/// O que veio de uma escrita dos detalhes: o aviso da escrita feita, ou as razões da recusa.
pub type Outcome = Result<String, Vec<EntryRefusal>>;

/// O que os detalhes enviaram: o primeiro valor de cada campo enviado, e todos os de um que se repete.
pub struct EntrySent<'a> {
    /// O primeiro valor de `name`, se enviado.
    pub first: &'a dyn Fn(&str) -> Option<String>,
    /// Todos os valores de `name`, na ordem enviada.
    pub all: &'a dyn Fn(&str) -> Vec<String>,
}

/// Grava o que mudou em `original`: as linhas tiradas, depois os campos enviados sobre o lançamento como gravado.
///
/// # Errors
/// Falha de infraestrutura.
pub fn save(
    entry: &EntryRules,
    original: &Transaction,
    sent: &EntrySent<'_>,
) -> AccountingResult<Outcome> {
    let stored = entry.shown(original)?;
    let count: usize = stored
        .get(LINES)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0);
    let removed = removed(sent, count);
    let refused = match &removed {
        None => true,
        Some(removed) => {
            removed.len() >= count || (removed.contains(&0) && rules::shared(original))
        }
    };
    let Some(removed) = removed.filter(|_| !refused) else {
        return Ok(Err(vec![EntryRefusal::of(string(
            "forms.details.removal_refused",
            &[],
        ))]));
    };
    let kept: Vec<usize> = (0..count).filter(|line| !removed.contains(line)).collect();
    let values = closed_up(&stored, sent, count, &kept);
    let realized = (sent.first)(REALIZED).map_or(original.realized, |text| text == rules::CHECKED);
    let value = |name: &str| values.get(name).cloned().unwrap_or_default();
    Ok(match entry.attempt(original, realized, &value)? {
        Ok(updated) => Ok(string("forms.entry.updated", &[updated.label().into()])),
        Err(errors) => Err(reasons(&errors, &kept)),
    })
}

/// O lançamento como gravado, com o enviado sobre ele, e as linhas tiradas fechadas (`kept`: as linhas que ficam).
fn closed_up(
    stored: &HashMap<String, String>,
    sent: &EntrySent<'_>,
    count: usize,
    kept: &[usize],
) -> HashMap<String, String> {
    let mut page = stored.clone();
    for line in 0..count {
        for field in rules::row(line) {
            if let Some(text) = (sent.first)(&field) {
                page.insert(field, text);
            }
        }
    }
    let mut values = stored.clone();
    for field in [DESCRIPTION, ANNOTATION] {
        if let Some(text) = (sent.first)(field) {
            values.insert(field.to_owned(), text);
        }
    }
    for line in 0..count {
        let fields = rules::row(line);
        for (column, field) in fields.into_iter().enumerate() {
            let shown = kept
                .get(line)
                .and_then(|&kept| page.get(&rules::row(kept)[column]).cloned())
                .unwrap_or_default();
            values.insert(field, shown);
        }
    }
    values.insert(LINES.to_owned(), kept.len().to_string());
    values
}

/// As linhas tiradas, pelo índice; `None` quando uma não é linha do lançamento.
fn removed(sent: &EntrySent<'_>, count: usize) -> Option<BTreeSet<usize>> {
    let mut lines = BTreeSet::new();
    for text in (sent.all)(REMOVED) {
        let line: i64 = text.trim().parse().ok()?;
        let line = usize::try_from(line).ok().filter(|&line| line < count)?;
        lines.insert(line);
    }
    Some(lines)
}

/// As recusas das regras, cada uma pelo nome do seu controle na tela (`kept`: a linha da tela de cada linha gravada).
fn reasons(errors: &BTreeMap<String, String>, kept: &[usize]) -> Vec<EntryRefusal> {
    errors
        .iter()
        .map(|(field, message)| {
            let digits = field.len() - field.trim_end_matches(|c: char| c.is_ascii_digit()).len();
            if digits == 0 {
                return EntryRefusal::at(field.clone(), message.clone());
            }
            let (name, line) = field.split_at(field.len() - digits);
            let shown = line
                .parse::<usize>()
                .ok()
                .and_then(|line| kept.get(line).copied())
                .unwrap_or(0);
            EntryRefusal::at(format!("{name}{shown}"), message.clone())
        })
        .collect()
}

/// Grava os estornos das linhas alteradas e tira os removidos; o que não está numa linha alterada fica como gravado.
///
/// # Errors
/// Falha de infraestrutura.
pub fn reverse(
    entry: &EntryRules,
    original: &Transaction,
    sent: &EntrySent<'_>,
) -> AccountingResult<Outcome> {
    let lines = EntryLine::of(original, &HashMap::new());
    let mut days = stored_days(original);
    let mut refunds = stored_refunds(original);

    // as devoluções tiradas, pelo número na lista gravada: da última, para que os números valham
    let mut dropped = numbers(&(sent.all)(DROP));
    dropped.sort_unstable_by(|a, b| b.cmp(a));
    for number in dropped {
        if let Ok(index) = usize::try_from(number)
            && index < refunds.len()
        {
            refunds.remove(index);
        }
    }
    for number in numbers(&(sent.all)(DROP_INSTALLMENT)) {
        days.remove(&number);
    }

    let reasons: Vec<EntryRefusal> = lines
        .iter()
        .enumerate()
        .filter(|(line, _)| {
            (sent.first)(&format!("{REFUND}{line}")).is_some()
                || (sent.first)(&format!("{REVERSAL_DAY}{line}")).is_some()
        })
        .filter_map(|(line, shown)| {
            reverse_line(original, line, shown, sent, &mut days, &mut refunds)
        })
        .collect();
    if !reasons.is_empty() {
        return Ok(Err(reasons));
    }
    let spec = TransactionReverseSpec {
        original: original.clone(),
        days,
        refunds,
    };
    Ok(match entry.entries.reverse(spec) {
        Ok(changed) => Ok(string("forms.reversal.saved", &[changed.label().into()])),
        Err(error @ br_commons::business::BusinessError::Infrastructure(_)) => return Err(error),
        Err(error) => Err(vec![EntryRefusal::of(error.render_default())]),
    })
}

/// O digitado numa linha, aplicado a `days` (um valor igual ao da linha estorna a parcela) ou a `refunds` (um menor
/// devolve parte do item); a razão da recusa, ou `None`.
fn reverse_line(
    original: &Transaction,
    line: usize,
    shown: &EntryLine,
    sent: &EntrySent<'_>,
    days: &mut BTreeMap<i32, Date>,
    refunds: &mut Vec<ItemRefund>,
) -> Option<EntryRefusal> {
    let number = shown.installment.unwrap_or(0);
    let reversed = days.contains_key(&number);
    let text = (sent.first)(&format!("{REFUND}{line}"))
        .unwrap_or_else(|| {
            if reversed {
                money::plain(shown.amount)
            } else {
                String::new()
            }
        })
        .trim()
        .to_owned();
    let day_text = (sent.first)(&format!("{REVERSAL_DAY}{line}"))
        .unwrap_or_else(|| day(original, shown, days.get(&number).copied()).to_string())
        .trim()
        .to_owned();
    if text.is_empty() {
        days.remove(&number);
        return None;
    }
    let typed = match money::parse(&text) {
        Ok(typed) if typed.is_positive() => typed,
        _ => {
            return Some(EntryRefusal::at(
                format!("{REFUND}{line}"),
                string("forms.details.refund_invalid", &[]),
            ));
        }
    };
    let Some(day) = Date::parse_iso(&day_text) else {
        return Some(EntryRefusal::at(
            format!("{REVERSAL_DAY}{line}"),
            string("forms.details.refund_day_invalid", &[]),
        ));
    };
    if typed > shown.amount {
        return Some(EntryRefusal::at(
            format!("{REFUND}{line}"),
            string(
                "forms.details.refund_over",
                &[money::plain(shown.amount).into()],
            ),
        ));
    }
    if typed == shown.amount {
        days.insert(number, day);
    } else if let Some(memo) = &shown.memo {
        days.remove(&number);
        refunds.push(ItemRefund {
            item: memo.clone(),
            amount: typed,
            day,
        });
    } else {
        return Some(EntryRefusal::at(
            format!("{REFUND}{line}"),
            string("forms.details.refund_no_item", &[]),
        ));
    }
    None
}

fn numbers(texts: &[String]) -> Vec<i32> {
    texts
        .iter()
        .map(|text| text.trim())
        .filter(|text| {
            (1..=9).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit())
        })
        .filter_map(|text| text.parse().ok())
        .collect()
}

/// As parcelas estornadas como gravadas, pelo número, cada uma com o dia em que o banco a creditou.
pub fn stored_days(transaction: &Transaction) -> BTreeMap<i32, Date> {
    transaction
        .reversed_installments()
        .into_iter()
        .filter(|leg| leg.nature == TransactionNature::Outgoing)
        .map(|leg| (leg.number(), transaction.effective(leg)))
        .collect()
}

/// As devoluções de itens como gravadas, cada uma pela perna que sai da conta do item: a ordem em que a tela as numera.
fn stored_refunds(transaction: &Transaction) -> Vec<ItemRefund> {
    transaction
        .refunds()
        .into_iter()
        .filter(|leg| leg.nature == TransactionNature::Outgoing)
        .map(|leg| ItemRefund {
            item: leg.memo.clone().unwrap_or_default(),
            amount: leg.amount,
            day: transaction.effective(leg),
        })
        .collect()
}

/// O dia do estorno de uma linha: o gravado, senão o da linha.
pub fn day(transaction: &Transaction, line: &EntryLine, stored: Option<Date>) -> Date {
    stored.or(line.due).unwrap_or_else(|| transaction.date())
}

/// O ano de uma linha: o do seu dia; uma paga de uma vez, o do lançamento.
pub fn year_of(transaction: &Transaction, line: &EntryLine) -> i32 {
    line.due.unwrap_or_else(|| transaction.date()).year()
}

/// As linhas por ano, o mais cedo primeiro.
pub fn by_year<'a>(
    transaction: &Transaction,
    lines: &'a [EntryLine],
) -> BTreeMap<i32, Vec<&'a EntryLine>> {
    let mut years: BTreeMap<i32, Vec<&EntryLine>> = BTreeMap::new();
    for line in lines {
        years
            .entry(year_of(transaction, line))
            .or_default()
            .push(line);
    }
    years
}

/// O ano em que a tela abre: o atual, ou o próximo com linha; o último quando nenhum resta.
pub fn opening(years: &BTreeMap<i32, Vec<&EntryLine>>) -> i32 {
    let today = br_commons::chrono::time::today().year();
    years
        .keys()
        .copied()
        .find(|&year| year >= today)
        .or_else(|| years.keys().next_back().copied())
        .unwrap_or(today)
}

/// Os anos das linhas, cada um com quantas linhas tem e quanto somam.
pub fn year_choices(years: &BTreeMap<i32, Vec<&EntryLine>>) -> Vec<Choice> {
    years
        .iter()
        .map(|(year, lines)| {
            let total = lines.iter().fold(MonetaryAmount::ZERO, |sum, line| {
                sum.plus(line.amount).unwrap_or(sum)
            });
            Choice {
                value: year.to_string(),
                label: string(
                    "forms.reversal.year_summary",
                    &[
                        year.to_string().into(),
                        lines.len().to_string().into(),
                        money::plain(total).into(),
                    ],
                ),
            }
        })
        .collect()
}

/// O caminho da conta de `leg` na árvore, senão o seu nome.
pub fn account_path(tree: &[AccountBranch], leg: &TransactionSplit) -> String {
    crate::api::tree::find(tree, &leg.account.id)
        .map_or_else(|| leg.account.name.clone(), |branch| branch.path.clone())
}

/// O que faz de uma perna que sai e uma que entra as metades de um estorno: a parcela ou o item, e o valor.
fn half(leg: &TransactionSplit) -> (bool, i32, MonetaryAmount, Option<String>) {
    (
        leg.refund,
        leg.number(),
        leg.amount,
        if leg.refund { leg.memo.clone() } else { None },
    )
}

/// Cada estorno como `[sai, entra]`: a perna que sai com a que entra da mesma parcela ou item e valor.
pub fn paired<'a>(reversals: &[&'a TransactionSplit]) -> Vec<Vec<&'a TransactionSplit>> {
    let mut into: Vec<(_, std::collections::VecDeque<&TransactionSplit>)> = Vec::new();
    for leg in reversals
        .iter()
        .filter(|leg| leg.nature == TransactionNature::Incoming)
    {
        let key = half(leg);
        match into.iter_mut().find(|(existing, _)| *existing == key) {
            Some((_, queue)) => queue.push_back(leg),
            None => into.push((key, std::collections::VecDeque::from([*leg]))),
        }
    }
    reversals
        .iter()
        .filter(|leg| leg.nature == TransactionNature::Outgoing)
        .map(|out| {
            let key = half(out);
            let mut pair = vec![*out];
            if let Some(leg) = into
                .iter_mut()
                .find(|(existing, _)| *existing == key)
                .and_then(|(_, queue)| queue.pop_front())
            {
                pair.push(leg);
            }
            pair
        })
        .collect()
}
