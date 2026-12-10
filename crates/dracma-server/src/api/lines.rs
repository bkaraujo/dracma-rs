//! As linhas de lançamentos como toda tela que os lista as lê (`Lines`, `Line` do Java): o dia, as contas que a linha
//! moveu, o caminho das contrapartidas, o valor e quais ações a linha tem. `badge` é o que uma tela põe ao lado das
//! contrapartidas. O extrato (DRC-24) as reaproveita.

use super::money::{self, Amount};
use super::tree::{self, AccountBranch};
use crate::l10n::string;
use br_commons::chrono::YearMonth;
use br_commons::json_record;
use dracma_accounting::domain::{Account, Reversal, Transaction};
use std::collections::HashMap;

/// O que uma tela põe ao lado das contrapartidas: `mark`, uma classe; `hint`, dito ao passar o mouse.
pub struct Badge {
    /// O texto.
    pub label: String,
    /// A classe.
    pub mark: String,
    /// A dica.
    pub hint: Option<String>,
}
json_record!(Badge { label, mark, hint });

/// O projeto de que uma linha é.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    /// O id.
    pub id: String,
    /// O nome.
    pub name: String,
}
json_record!(Owner { id, name });

/// Uma linha: `counterparts` nulo, um movimento dentro das contas mostradas; `reversal`, `whole` ou `partial`;
/// `actions`, `all`, `edit` (até o mês fechado, mas ainda aberta) ou `none`, com o motivo em `locked`.
pub struct Line {
    /// O id do lançamento.
    pub id: String,
    /// A data da compra (`2026-10-15`).
    pub date: String,
    /// A data como a lista a mostra.
    pub day: String,
    /// As contas que a linha moveu.
    pub own: String,
    /// Os caminhos das contrapartidas.
    pub counterparts: Option<String>,
    /// O que a tela acrescenta.
    pub badge: Option<Badge>,
    /// O estorno.
    pub reversal: Option<String>,
    /// Se só planejado.
    pub planned: bool,
    /// O projeto.
    pub project: Option<Owner>,
    /// A descrição.
    pub description: String,
    /// O valor.
    pub value: Amount,
    /// As ações.
    pub actions: String,
    /// Por que está trancada.
    pub locked: Option<String>,
}
json_record!(Line {
    id,
    date,
    day,
    own,
    counterparts,
    badge,
    reversal,
    planned,
    project,
    description,
    value,
    actions,
    locked
});

/// O que cada tela diz de um lançamento para fazer a sua linha.
pub struct Lines<'a> {
    /// A árvore de contas.
    pub tree: &'a [AccountBranch],
    /// O mês fechado.
    pub closed: Option<YearMonth>,
    /// O projeto de cada lançamento, pelo id.
    pub owners: &'a HashMap<String, Owner>,
    /// O valor da linha.
    pub value: &'a dyn Fn(&Transaction) -> br_commons::money::MonetaryAmount,
    /// As contrapartidas.
    pub counterparts: &'a dyn Fn(&Transaction) -> Vec<Account>,
    /// O que a tela acrescenta.
    pub badge: &'a dyn Fn(&Transaction) -> Option<Badge>,
    /// Se realizada.
    pub realized: &'a dyn Fn(&Transaction) -> bool,
    /// Se, trancada, ainda se edita.
    pub open: &'a dyn Fn(&Transaction) -> bool,
}

impl Lines<'_> {
    /// Uma linha por lançamento.
    pub fn of(&self, transactions: &[&Transaction]) -> Vec<Line> {
        transactions
            .iter()
            .map(|transaction| self.line(transaction))
            .collect()
    }

    fn line(&self, transaction: &Transaction) -> Line {
        let day = transaction.date();
        let outside = (self.counterparts)(transaction);
        let names = (!outside.is_empty()).then(|| {
            outside
                .iter()
                .map(|account| self.path(account))
                .collect::<Vec<_>>()
                .join(", ")
        });
        let mut own: Vec<&Account> = Vec::new();
        for split in &transaction.splits {
            if !outside.contains(&split.account) && !own.contains(&&split.account) {
                own.push(&split.account);
            }
        }
        let own = own
            .iter()
            .map(|account| tree::label(account))
            .collect::<Vec<_>>()
            .join(", ");
        let locked = self
            .closed
            .filter(|month| day <= month.last_day())
            .map(|month| {
                string(
                    "forms.statement.locked",
                    &[format!("{}/{:02}", month.year(), month.month()).into()],
                )
            });
        let actions = match &locked {
            None => "all",
            Some(_) if (self.open)(transaction) => "edit",
            Some(_) => "none",
        };
        Line {
            id: transaction.id.clone(),
            date: day.to_string(),
            day: money::day(day),
            own,
            counterparts: names,
            badge: (self.badge)(transaction),
            reversal: match transaction.reversal() {
                Reversal::None => None,
                Reversal::Whole => Some("whole".to_owned()),
                Reversal::Partial => Some("partial".to_owned()),
            },
            planned: !(self.realized)(transaction),
            project: self.owners.get(&transaction.id).cloned(),
            description: transaction.label(),
            value: Amount::of((self.value)(transaction)),
            actions: actions.to_owned(),
            locked,
        }
    }

    /// O caminho da conta, que distingue contas de mesmo nome em grupos diferentes.
    fn path(&self, account: &Account) -> String {
        tree::find(self.tree, &account.id)
            .map_or_else(|| account.name.clone(), |branch| branch.path.clone())
    }
}
