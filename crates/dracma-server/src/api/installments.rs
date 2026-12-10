//! `GET /api/parcelamentos` (`InstallmentsApi.java`): as compras parceladas com uma parcela no mês do período, cada linha
//! com a sua parcela ([`Badge`]), e quantas são, o total do mês e o que falta pagar.

use super::entry::projects::EntryProjects;
use super::lines::{Badge, Line, Lines};
use super::money::Amount;
use super::tree;
use crate::l10n::string;
use br_commons::chrono::YearMonth;
use br_commons::json_record;
use br_commons::locale::{Formats, Locale};
use br_commons::money::MonetaryAmount;
use br_commons::protocol::http::Response;
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::{AccountUseCase, LedgerUseCase, TransactionUseCase};
use dracma_accounting::domain::{
    Account, AccountingResult, Transaction, TransactionNature, TransactionSplit,
};
use std::collections::HashSet;
use std::sync::Arc;

/// As rotas dos parcelamentos.
pub struct InstallmentsApi {
    transactions: TransactionUseCase,
    accounts: AccountUseCase,
    ledger: LedgerUseCase,
    projects: Arc<dyn EntryProjects>,
}

impl InstallmentsApi {
    /// Sobre os lançamentos, o plano, o livro e os projetos.
    pub fn new(
        transactions: TransactionUseCase,
        accounts: AccountUseCase,
        ledger: LedgerUseCase,
        projects: Arc<dyn EntryProjects>,
    ) -> Self {
        Self {
            transactions,
            accounts,
            ledger,
            projects,
        }
    }
}

/// As parcelas do mês.
#[allow(non_snake_case)]
struct Installments {
    caption: String,
    count: i64,
    monthTotal: Amount,
    toPay: Amount,
    lines: Vec<Line>,
    empty: String,
}
json_record!(Installments {
    caption,
    count,
    monthTotal,
    toPay,
    lines,
    empty
});

/// Uma compra parcelada vista de um mês: a parcela que conta nele (`number`, valendo `amount`) e o que resta depois.
struct Plan<'a> {
    transaction: &'a Transaction,
    number: i32,
    amount: MonetaryAmount,
    after: MonetaryAmount,
}

impl<'a> Plan<'a> {
    /// O plano de `transaction` em `month`; `None` quando nenhuma parcela conta no mês.
    fn of(transaction: &'a Transaction, month: YearMonth) -> Option<Self> {
        let reversed: HashSet<i32> = transaction
            .reversed_installments()
            .iter()
            .map(|split| split.number())
            .collect();
        let mut after = MonetaryAmount::ZERO;
        let mut current: Option<&TransactionSplit> = None;
        for split in transaction.purchased().into_iter().filter(|split| {
            split.nature == TransactionNature::Incoming && split.installment.is_some()
        }) {
            let day = transaction.effective(split).year_month();
            if day == month {
                current = Some(split);
            } else if day > month && !reversed.contains(&split.number()) {
                after = after.plus(split.amount).unwrap_or(after);
            }
        }
        let current = current?;
        Some(Self {
            transaction,
            number: current.installment.unwrap_or(0),
            amount: if reversed.contains(&current.number()) {
                MonetaryAmount::ZERO
            } else {
                current.amount
            },
            after,
        })
    }

    fn label(&self) -> String {
        format!("{}/{}", self.number, self.transaction.installments)
    }

    fn badge(&self) -> Badge {
        let first = self.number == 1;
        let last = self.number == self.transaction.installments;
        Badge {
            label: self.label(),
            mark: if first {
                "first"
            } else if last {
                "last"
            } else {
                ""
            }
            .to_owned(),
            hint: if first {
                Some(string("forms.installments.first", &[]))
            } else if last {
                Some(string("forms.installments.last", &[]))
            } else {
                None
            },
        }
    }

    /// As contas em que a parcela entra.
    fn counterparts(&self) -> Vec<Account> {
        let mut accounts: Vec<Account> = Vec::new();
        for split in self.transaction.purchased() {
            if split.nature == TransactionNature::Incoming
                && split.installment == Some(self.number)
                && !accounts.contains(&split.account)
            {
                accounts.push(split.account.clone());
            }
        }
        accounts
    }

    /// Se a parcela está realizada, cada perna pela sua marca.
    fn realized(&self) -> bool {
        self.transaction
            .splits
            .iter()
            .filter(|split| split.installment == Some(self.number))
            .all(|split| split.realized.unwrap_or(self.transaction.realized))
    }
}

impl WebResource for InstallmentsApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        let transactions = self.transactions.clone();
        let accounts = self.accounts.clone();
        let ledger = self.ledger.clone();
        let projects = Arc::clone(&self.projects);
        vec![super::get("/parcelamentos", move |request| {
            open(
                &transactions,
                &accounts,
                &ledger,
                projects.as_ref(),
                request,
            )
            .unwrap_or_else(|error| super::failure(&error))
        })]
    }
}

fn open(
    transactions: &TransactionUseCase,
    accounts: &AccountUseCase,
    ledger: &LedgerUseCase,
    projects: &dyn EntryProjects,
    request: &WebRequest<'_>,
) -> AccountingResult<Response> {
    let month = super::period(request);
    let installed = transactions.installments()?;
    let mut plans: Vec<Plan<'_>> = Vec::new();
    for transaction in &installed {
        if plans
            .iter()
            .any(|plan| plan.transaction.id == transaction.id)
        {
            continue;
        }
        if let Some(plan) = Plan::of(transaction, month) {
            plans.push(plan);
        }
    }
    let closed = ledger.closed_period()?;
    let shown: Vec<&Transaction> = plans.iter().map(|plan| plan.transaction).collect();
    let owners = projects.owners(&shown)?;
    let plan = |transaction: &Transaction| {
        plans
            .iter()
            .find(|plan| plan.transaction.id == transaction.id)
    };
    let tree = tree::of(accounts)?;
    let value = |transaction: &Transaction| {
        plan(transaction).map_or(MonetaryAmount::ZERO, |plan| plan.amount.negate())
    };
    let counterparts = |transaction: &Transaction| {
        plan(transaction)
            .map(Plan::counterparts)
            .unwrap_or_default()
    };
    let badge = |transaction: &Transaction| plan(transaction).map(Plan::badge);
    let realized = |transaction: &Transaction| plan(transaction).is_some_and(Plan::realized);
    // só perguntado de uma linha trancada, então há mês fechado; a parcela mostrada é do mês do período
    let open = |_: &Transaction| closed.is_some_and(|closed| month > closed);
    let lines = Lines {
        tree: &tree,
        closed,
        owners: &owners,
        value: &value,
        counterparts: &counterparts,
        badge: &badge,
        realized: &realized,
        open: &open,
    };
    let label = Formats::new(Locale::current()).month_long(month);
    let total = plans.iter().fold(MonetaryAmount::ZERO, |sum, plan| {
        sum.plus(plan.amount).unwrap_or(sum)
    });
    let remaining = plans.iter().fold(MonetaryAmount::ZERO, |sum, plan| {
        sum.plus(plan.after).unwrap_or(sum)
    });
    Ok(super::ok(&Installments {
        caption: string("forms.installments.caption", &[label.as_str().into()]),
        count: i64::try_from(plans.len()).unwrap_or(0),
        monthTotal: Amount::of(total),
        toPay: Amount::of(remaining),
        lines: lines.of(&shown),
        empty: string("forms.installments.empty", &[label.as_str().into()]),
    }))
}
