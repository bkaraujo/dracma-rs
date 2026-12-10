//! Os relatórios (`ReportUseCase`, `NetWorthUseCase` do Java). Cada um lê as raízes uma vez, as contas abaixo das raízes que
//! cobre numa leitura, e pede ao banco as somas, nunca os lançamentos: o valor de uma conta é o seu próprio líquido, lido
//! como o extrato o lê, mais o das contas abaixo dela. Não dependem da marca da tela do extrato.

use crate::domain::{
    Account, AccountRepository, AccountingResult, EvolutionEntry, EvolutionReport, EvolutionRow,
    MonthlyFlow, NetWorthLine, NetWorthMonth, NetWorthReport, NetWorthRow, ReportRepository,
    Transaction, TransactionRepository, statement_effect, statement_value,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::chrono::YearMonth;
use br_commons::money::MonetaryAmount;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// O número de meses que não é positivo.
pub const SPAN_KEY: &str = "report.span.positive";

/// O tipo da raiz de passivos, cujos saldos se leem como o que se deve.
const LIABILITY: &str = "LIABILITY";

fn months_of(first: YearMonth, span: usize) -> Vec<YearMonth> {
    (0..span)
        .map(|month| first.plus_months(i32::try_from(month).unwrap_or(i32::MAX)))
        .collect()
}

/// A posição de `month` a partir de `first`.
fn offset(first: YearMonth, month: YearMonth) -> i64 {
    (i64::from(month.year()) - i64::from(first.year())) * 12 + i64::from(month.month())
        - i64::from(first.month())
}

/// O relatório de evolução de receitas e despesas.
#[derive(Clone)]
pub struct ReportUseCase {
    accounts: Arc<dyn AccountRepository>,
    reports: Arc<dyn ReportRepository>,
    transactions: Arc<dyn TransactionRepository>,
}

impl ReportUseCase {
    /// Sobre as contas, as somas e os lançamentos.
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        reports: Arc<dyn ReportRepository>,
        transactions: Arc<dyn TransactionRepository>,
    ) -> Self {
        Self {
            accounts,
            reports,
            transactions,
        }
    }

    /// Receitas e despesas de cada conta nos `span` meses de `first`; com `planned`, os planejados contam.
    ///
    /// # Errors
    /// [`SPAN_KEY`] quando `span` é zero; falha de infraestrutura.
    pub fn evolution(
        &self,
        first: YearMonth,
        span: usize,
        planned: bool,
    ) -> AccountingResult<EvolutionReport> {
        if span < 1 {
            return Err(BusinessError::validation(SPAN_KEY, args![]));
        }
        let months = months_of(first, span);
        let roots = self.accounts.roots()?;
        let groups: Vec<Account> = roots
            .iter()
            .filter(|root| root.kind.evolution)
            .cloned()
            .collect();
        let ordered = self.accounts.chart_of(&groups)?;
        let values = self.values(&ordered, first, span, planned)?;
        let rows = ordered
            .iter()
            .map(|account| EvolutionRow {
                account: account.clone(),
                values: values[&account.id].clone(),
            })
            .collect();
        let revenue = roots
            .iter()
            .find(|root| root.kind.revenue)
            .and_then(|root| values.get(&root.id))
            .cloned()
            .unwrap_or_else(|| vec![MonetaryAmount::ZERO; span]);
        let today = br_commons::chrono::time::today().year_month();
        let elapsed = months.iter().filter(|month| **month <= today).count();
        Ok(EvolutionReport {
            months,
            rows,
            revenue,
            elapsed,
        })
    }

    /// Os lançamentos que compõem o valor de `account` (e das abaixo dela) de `first` a `last`: os realizados e, com
    /// `planned`, os planejados também; o mais recente primeiro.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn entries(
        &self,
        account: &Account,
        first: YearMonth,
        last: YearMonth,
        planned: bool,
    ) -> AccountingResult<Vec<EvolutionEntry>> {
        let scope = self.accounts.subtree(account)?;
        Ok(self
            .transactions
            .touching(&scope, first.first_day(), last.last_day())?
            .into_iter()
            .filter(|transaction| planned || transaction.realized)
            .map(|transaction| EvolutionEntry {
                amount: statement_value(account, &transaction),
                date: transaction.date(),
                description: transaction.label(),
                realized: transaction.realized,
                transaction: transaction.id,
            })
            .collect())
    }

    /// Os anos com lançamentos que o relatório mostra.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn years(&self, planned: bool) -> AccountingResult<Vec<i32>> {
        self.reports.years(planned)
    }

    /// O valor de cada conta de `ordered` em cada um dos `span` meses de `first`. `ordered` é em profundidade: lida de
    /// trás para a frente, toda conta vem antes do pai, que soma o que ela já tem.
    fn values(
        &self,
        ordered: &[Account],
        first: YearMonth,
        span: usize,
        planned: bool,
    ) -> AccountingResult<HashMap<String, Vec<MonetaryAmount>>> {
        let mut values: HashMap<String, Vec<MonetaryAmount>> = ordered
            .iter()
            .map(|account| (account.id.clone(), vec![MonetaryAmount::ZERO; span]))
            .collect();
        let by_id: HashMap<&str, &Account> = ordered
            .iter()
            .map(|account| (account.id.as_str(), account))
            .collect();
        let last = first.plus_months(i32::try_from(span).unwrap_or(i32::MAX) - 1);
        for net in self.reports.monthly(first, last, planned)? {
            // uma conta fora do relatório (de ativo, por exemplo) não conta
            let Some(account) = by_id.get(net.account.as_str()) else {
                continue;
            };
            let slot = usize::try_from(offset(first, net.month)).ok();
            if let Some(cell) = slot.and_then(|slot| {
                values
                    .get_mut(&account.id)
                    .and_then(|own| own.get_mut(slot))
            }) {
                *cell = *cell + statement_effect(account, net.net);
            }
        }
        for account in ordered.iter().rev() {
            let Some(parent) = account.parent() else {
                continue;
            };
            let own = values[&account.id].clone();
            if let Some(above) = values.get_mut(&parent.id) {
                for (sum, value) in above.iter_mut().zip(own) {
                    *sum = *sum + value;
                }
            }
        }
        Ok(values)
    }
}

/// O relatório de patrimônio.
#[derive(Clone)]
pub struct NetWorthUseCase {
    accounts: Arc<dyn AccountRepository>,
    reports: Arc<dyn ReportRepository>,
    transactions: Arc<dyn TransactionRepository>,
}

impl NetWorthUseCase {
    /// Sobre as contas, as somas e os lançamentos.
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        reports: Arc<dyn ReportRepository>,
        transactions: Arc<dyn TransactionRepository>,
    ) -> Self {
        Self {
            accounts,
            reports,
            transactions,
        }
    }

    /// Os lançamentos realizados de `account` (e das abaixo dela) de `first` a `last`, o mais recente primeiro.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn lines(
        &self,
        account: &Account,
        first: YearMonth,
        last: YearMonth,
    ) -> AccountingResult<Vec<NetWorthLine>> {
        let scope = self.accounts.subtree(account)?;
        Ok(self
            .transactions
            .touching(&scope, first.first_day(), last.last_day())?
            .into_iter()
            .filter_map(|transaction| line(account, transaction))
            .collect())
    }

    /// Ativos e passivos de cada conta nos `span` meses de `first`, só dos realizados.
    ///
    /// # Errors
    /// [`SPAN_KEY`] quando `span` é zero; falha de infraestrutura.
    pub fn net_worth(&self, first: YearMonth, span: usize) -> AccountingResult<NetWorthReport> {
        if span < 1 {
            return Err(BusinessError::validation(SPAN_KEY, args![]));
        }
        let months = months_of(first, span);
        let roots: Vec<Account> = self
            .accounts
            .roots()?
            .into_iter()
            .filter(|root| root.kind.balance_sheet)
            .collect();
        let ordered = self.accounts.chart_of(&roots)?;
        let owed: Vec<&Account> = roots
            .iter()
            .filter(|root| root.kind.code == LIABILITY)
            .collect();
        let liabilities: HashSet<&str> = ordered
            .iter()
            .filter(|account| owed.iter().any(|root| account.within(root)))
            .map(|account| account.id.as_str())
            .collect();
        let flows = self.reports.flows()?;
        let sums = sums(&ordered, &flows, first, span);
        let rows: Vec<NetWorthRow> = ordered
            .iter()
            .map(|account| {
                row(
                    account,
                    liabilities.contains(account.id.as_str()),
                    &sums[&account.id],
                )
            })
            .collect();
        let net_worth = (0..span)
            .map(|month| {
                rows.iter()
                    .filter(|row| row.account.parent().is_none())
                    .fold(MonetaryAmount::ZERO, |total, row| {
                        let balance = row.months[month].balance;
                        total
                            + if row.liability {
                                balance.negate()
                            } else {
                                balance
                            }
                    })
            })
            .collect();
        let mut years: Vec<i32> = flows
            .iter()
            .filter(|flow| sums.contains_key(&flow.account))
            .map(|flow| flow.month.year())
            .collect();
        years.sort_unstable();
        years.dedup();
        Ok(NetWorthReport {
            months,
            rows,
            net_worth,
            years,
        })
    }
}

/// A linha de `transaction` em `scope`; nenhuma quando nenhuma perna dela ali é realizada.
fn line(scope: &Account, transaction: Transaction) -> Option<NetWorthLine> {
    let legs: Vec<_> = transaction
        .splits
        .iter()
        .filter(|split| split.account.within(scope))
        .filter(|split| split.realized.unwrap_or(transaction.realized))
        .collect();
    if legs.is_empty() {
        return None;
    }
    let value = legs.iter().fold(MonetaryAmount::ZERO, |total, leg| {
        total + statement_effect(&leg.account, leg.signed())
    });
    let mut counterparts: Vec<Account> = Vec::new();
    for split in &transaction.splits {
        if !split.account.within(scope) && !counterparts.contains(&split.account) {
            counterparts.push(split.account.clone());
        }
    }
    Some(NetWorthLine {
        transaction,
        value,
        counterparts,
    })
}

/// Linhas das somas: o que cada conta tinha antes de `first`, o que entrou e o que saiu em cada mês.
type Sums = [Vec<MonetaryAmount>; 3];

/// O que cada conta de `ordered` tinha antes de `first` e o que entrou e saiu em cada um dos `span` meses. `ordered` é
/// em profundidade: lida de trás para a frente, toda conta vem antes do pai, que soma o que ela já tem.
fn sums(
    ordered: &[Account],
    flows: &[MonthlyFlow],
    first: YearMonth,
    span: usize,
) -> HashMap<String, Sums> {
    let mut sums: HashMap<String, Sums> = ordered
        .iter()
        .map(|account| {
            let empty = || vec![MonetaryAmount::ZERO; span];
            (account.id.clone(), [empty(), empty(), empty()])
        })
        .collect();
    let last = first.plus_months(i32::try_from(span).unwrap_or(i32::MAX) - 1);
    for flow in flows {
        // uma conta fora do balanço, ou um mês por vir
        let Some(own) = sums.get_mut(&flow.account) else {
            continue;
        };
        if flow.month > last {
            continue;
        }
        if flow.month < first {
            own[0][0] = own[0][0] + flow.incoming - flow.outgoing;
            continue;
        }
        if let Ok(month) = usize::try_from(offset(first, flow.month)) {
            own[1][month] = own[1][month] + flow.incoming;
            own[2][month] = own[2][month] + flow.outgoing;
        }
    }
    for account in ordered.iter().rev() {
        let Some(parent) = account.parent() else {
            continue;
        };
        let own = sums[&account.id].clone();
        if let Some(above) = sums.get_mut(&parent.id) {
            for (line, values) in own.iter().enumerate() {
                for (month, value) in values.iter().enumerate() {
                    above[line][month] = above[line][month] + *value;
                }
            }
        }
    }
    sums
}

/// Os meses de `account` das suas `sums`. O dinheiro que sai de um passivo é tomado e o que entra o paga: o que se deve é o
/// saldo ao contrário.
fn row(account: &Account, liability: bool, sums: &Sums) -> NetWorthRow {
    let mut held = sums[0][0];
    let months = (0..sums[1].len())
        .map(|month| {
            let incoming = sums[1][month];
            let outgoing = sums[2][month];
            let after = held + incoming - outgoing;
            let shown = if liability {
                NetWorthMonth {
                    previous: held.negate(),
                    captured: outgoing,
                    amortized: incoming,
                    balance: after.negate(),
                }
            } else {
                NetWorthMonth {
                    previous: held,
                    captured: incoming,
                    amortized: outgoing,
                    balance: after,
                }
            };
            held = after;
            shown
        })
        .collect();
    NetWorthRow {
        account: account.clone(),
        liability,
        months,
    }
}
