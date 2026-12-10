//! Os relatórios de evolução (receitas e despesas) e de patrimônio (ativos e passivos): somas feitas pelo banco, nunca os
//! lançamentos (`ReportRepository`, `NetWorthRepository`, `EvolutionReport`, `NetWorthReport` do Java).

use super::{Account, AccountingResult, Transaction};
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;

/// O que entrou numa conta menos o que saiu dela num mês.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthlyNet {
    /// O id da conta.
    pub account: String,
    /// O mês em que as pernas contam.
    pub month: YearMonth,
    /// Positivo quando entrou mais do que saiu.
    pub net: MonetaryAmount,
}

/// O que entrou numa conta e o que saiu dela num mês, cada um somado à parte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthlyFlow {
    /// O id da conta.
    pub account: String,
    /// O mês em que as pernas contam.
    pub month: YearMonth,
    /// O que entrou, não negativo.
    pub incoming: MonetaryAmount,
    /// O que saiu, não negativo.
    pub outgoing: MonetaryAmount,
}

/// As leituras dos relatórios.
pub trait ReportRepository: Send + Sync {
    /// Para cada conta de natureza que não é financeira e cada mês de `first` a `last` em que ela tem pernas: o que
    /// entrou menos o que saiu, dos realizados e, com `planned`, dos planejados também.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn monthly(
        &self,
        first: YearMonth,
        last: YearMonth,
        planned: bool,
    ) -> AccountingResult<Vec<MonthlyNet>>;

    /// Os anos, em ordem crescente, com pernas das contas do relatório de evolução (realizadas e, com `planned`, as
    /// planejadas).
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn years(&self, planned: bool) -> AccountingResult<Vec<i32>>;

    /// Para cada conta e mês em que tem pernas realizadas: o que entrou e o que saiu, de todos os meses que há.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn flows(&self) -> AccountingResult<Vec<MonthlyFlow>>;
}

/// Uma conta do relatório de evolução, com o seu valor em cada mês.
#[derive(Debug, Clone)]
pub struct EvolutionRow {
    /// A conta.
    pub account: Account,
    /// O valor de cada mês do relatório.
    pub values: Vec<MonetaryAmount>,
}

impl EvolutionRow {
    /// O valor de todos os meses.
    pub fn total(&self) -> MonetaryAmount {
        sum(&self.values)
    }

    /// A média dos primeiros `elapsed` meses, arredondada ao centavo (meio centavo para longe do zero, o `HALF_UP` do
    /// Java); zero se nenhum passou.
    pub fn average(&self, elapsed: usize) -> MonetaryAmount {
        if elapsed == 0 {
            return MonetaryAmount::ZERO;
        }
        let total = sum(&self.values[..elapsed.min(self.values.len())]);
        let count = i128::try_from(elapsed).unwrap_or(i128::MAX);
        let cents = total.minor();
        let half = count / 2 * cents.signum();
        MonetaryAmount::cents(i64::try_from((cents + half) / count).unwrap_or_default())
    }
}

/// Receitas e despesas de cada conta ao longo de alguns meses.
#[derive(Debug, Clone)]
pub struct EvolutionReport {
    /// Os meses, do primeiro pedido.
    pub months: Vec<YearMonth>,
    /// As raízes de receita e de despesa, cada uma seguida das suas descendentes, em profundidade.
    pub rows: Vec<EvolutionRow>,
    /// A receita de cada mês, base dos percentuais.
    pub revenue: Vec<MonetaryAmount>,
    /// Quantos dos primeiros meses não são posteriores ao atual: só eles contam na média.
    pub elapsed: usize,
}

impl EvolutionReport {
    /// A receita de todos os meses.
    pub fn total_revenue(&self) -> MonetaryAmount {
        sum(&self.revenue)
    }
}

/// A soma de `values`.
pub fn sum(values: &[MonetaryAmount]) -> MonetaryAmount {
    values
        .iter()
        .fold(MonetaryAmount::ZERO, |total, value| total + *value)
}

/// Um lançamento que compõe um valor do relatório de evolução.
#[derive(Debug, Clone)]
pub struct EvolutionEntry {
    /// O id do lançamento.
    pub transaction: String,
    /// O dia da compra.
    pub date: Date,
    /// O que diz, ou o nome original sem descrição.
    pub description: String,
    /// O que moveu na conta e abaixo dela, como o extrato a lê.
    pub amount: MonetaryAmount,
    /// Se o dinheiro já se moveu.
    pub realized: bool,
}

/// Um mês de uma conta no relatório de patrimônio; de um passivo, os saldos são o que se deve.
#[derive(Debug, Clone, Copy)]
pub struct NetWorthMonth {
    /// O saldo ao fim do mês anterior.
    pub previous: MonetaryAmount,
    /// De um passivo, o que se tomou; de um ativo, o que entrou.
    pub captured: MonetaryAmount,
    /// De um passivo, o que se pagou; de um ativo, o que saiu.
    pub amortized: MonetaryAmount,
    /// O saldo ao fim do mês.
    pub balance: MonetaryAmount,
}

/// Uma conta do relatório de patrimônio, com cada mês.
#[derive(Debug, Clone)]
pub struct NetWorthRow {
    /// A conta.
    pub account: Account,
    /// Se é a raiz de passivos ou está abaixo dela.
    pub liability: bool,
    /// Os meses do relatório.
    pub months: Vec<NetWorthMonth>,
}

impl NetWorthRow {
    /// Quanto o saldo mudou do fim do primeiro mês ao do último.
    pub fn change(&self) -> MonetaryAmount {
        match (self.months.first(), self.months.last()) {
            (Some(first), Some(last)) => last.balance - first.balance,
            _ => MonetaryAmount::ZERO,
        }
    }
}

/// Ativos e passivos ao fim de cada mês, só dos realizados.
#[derive(Debug, Clone)]
pub struct NetWorthReport {
    /// Os meses, do primeiro pedido.
    pub months: Vec<YearMonth>,
    /// As raízes de ativo e de passivo, cada uma seguida das suas descendentes, em profundidade.
    pub rows: Vec<NetWorthRow>,
    /// Ativos menos passivos ao fim de cada mês.
    pub net_worth: Vec<MonetaryAmount>,
    /// Os anos com pernas de contas do relatório, em ordem crescente.
    pub years: Vec<i32>,
}

impl NetWorthReport {
    /// Ativos menos passivos ao fim do mês anterior ao relatório.
    pub fn previous_net_worth(&self) -> MonetaryAmount {
        self.rows
            .iter()
            .filter(|row| row.account.parent().is_none())
            .filter_map(|row| {
                row.months
                    .first()
                    .map(|month| (row.liability, month.previous))
            })
            .fold(MonetaryAmount::ZERO, |total, (liability, previous)| {
                total
                    + if liability {
                        previous.negate()
                    } else {
                        previous
                    }
            })
    }
}

/// Um lançamento de uma conta num período do relatório de patrimônio, como a janela dos valores o lista.
#[derive(Debug, Clone)]
pub struct NetWorthLine {
    /// O lançamento.
    pub transaction: Transaction,
    /// O que as pernas realizadas moveram na conta e abaixo dela, como o extrato a lê.
    pub value: MonetaryAmount,
    /// As contas do lançamento fora dela: de onde veio o dinheiro, ou para onde foi.
    pub counterparts: Vec<Account>,
}
