//! Tabelas `transaction` (`t`), com o que as pernas de um lançamento partilham, e `transaction_split` (`s`), uma linha por
//! perna, que saem com ele (`on delete cascade`). Uma perna paga de uma vez não tem parcela nem dia próprio; uma da
//! parcela n tem o número e o dia em que conta ([`Transaction::effective`]). Saldos, períodos e o último dia leem cada
//! perna nesse dia ([`EFFECTIVE`]). Uma alteração regrava o cabeçalho no lugar e as pernas de novo, guardando o que o
//! domínio não conhece (o item de projeto, os instantes); só [`TransactionRepository::rebase`] regrava pernas no lugar.
//! Toda escrita roda na transação de quem chama.

use super::{flag, ids, infrastructure, marks, now_utc, number};
use crate::domain::installments;
use crate::domain::{
    Account, AccountRepository, AccountingResult, Opening, Reversal, Transaction,
    TransactionNature, TransactionRepository, TransactionSplit,
};
use br_commons::business::BusinessError;
use br_commons::chrono::{Date, DateTime};
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::{DataSource, Row, SqlError, SqlResult, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// O dia em que uma perna conta.
const EFFECTIVE: &str = "coalesce(s.dat_installment_due, t.dat_posted_on)";

/// O `flg_reversal` de um reembolso de item.
const REFUND: i32 = 2;

/// Toda coluna de `transaction_split`, na ordem em que [`SqlTransactionRepository::write`] dá os valores.
const SPLIT_COLUMNS: [&str; 13] = [
    "id_split",
    "cod_transaction",
    "cod_account",
    "num_split",
    "dec_amount",
    "num_installment",
    "dat_installment_due",
    "flg_realized",
    "flg_reversal",
    "txt_memo",
    "cod_item",
    "tms_created_at",
    "tms_updated_at",
];

/// O que a leitura traz: o cabeçalho de `t`, a perna `s` e as contagens do estorno.
fn read_columns() -> String {
    format!(
        "t.id_transaction, t.dat_posted_on, t.num_installment_total, t.txt_name, t.txt_description, t.txt_note, \
         s.id_split, s.cod_account, s.dec_amount, s.num_installment, s.dat_installment_due, s.flg_realized, \
         s.flg_reversal, s.txt_memo, {} as num_purchased, {} as num_reversed, {} as num_refunded",
        counted(0),
        counted(1),
        counted(REFUND)
    )
}

/// Quantas parcelas (uma, paga de uma vez) as pernas de `t` com este `flg_reversal` cobrem.
fn counted(reversal: i32) -> String {
    format!(
        "(select count(distinct coalesce(x.num_installment, 0)) from transaction_split x \
         where x.cod_transaction = t.id_transaction and x.flg_reversal = {reversal})"
    )
}

/// Cada perna `s` junto ao seu lançamento `t`.
const LEGS: &str = "transaction t join transaction_split s on s.cod_transaction = t.id_transaction";

/// Os lançamentos no PostgreSQL; as contas das pernas vêm do repositório de contas, todas numa leitura.
#[derive(Clone)]
pub struct SqlTransactionRepository {
    database: DataSource,
    accounts: Arc<dyn AccountRepository>,
}

impl SqlTransactionRepository {
    /// Sobre `database`, lendo as contas de `accounts`.
    pub fn new(database: DataSource, accounts: Arc<dyn AccountRepository>) -> Self {
        Self { database, accounts }
    }

    /// As linhas de `sql` reunidas em lançamentos, na ordem em que vêm; uma perna só planejada o faz planejado.
    fn read(&self, sql: &str, params: &[Value]) -> AccountingResult<Vec<Transaction>> {
        let rows = self.database.query(sql, params).map_err(infrastructure)?;
        let mut order: Vec<String> = Vec::new();
        let mut headers: HashMap<String, Transaction> = HashMap::new();
        let mut legs: Vec<(String, SplitRow)> = Vec::new();
        for row in &rows {
            let id: String = row.get("id_transaction").map_err(infrastructure)?;
            if !headers.contains_key(&id) {
                headers.insert(id.clone(), header(row).map_err(infrastructure)?);
                order.push(id.clone());
            }
            let leg = SplitRow::of(row).map_err(infrastructure)?;
            if !leg.realized
                && let Some(transaction) = headers.get_mut(&id)
            {
                transaction.realized = false;
            }
            legs.push((id, leg));
        }
        let wanted: Vec<&str> = {
            let mut wanted: Vec<&str> = legs.iter().map(|(_, leg)| leg.account.as_str()).collect();
            wanted.sort_unstable();
            wanted.dedup();
            wanted
        };
        let known = if wanted.is_empty() {
            HashMap::new()
        } else {
            self.accounts.find_all(&wanted)?
        };
        for (id, leg) in legs {
            let account = known.get(&leg.account).cloned().ok_or_else(|| {
                BusinessError::Infrastructure(format!("account {} not found", leg.account))
            })?;
            if let Some(transaction) = headers.get_mut(&id) {
                let split = leg.split(transaction.date(), account);
                transaction.splits.push(split);
            }
        }
        Ok(order
            .into_iter()
            .filter_map(|id| headers.remove(&id))
            .collect())
    }

    /// O cabeçalho: parcelas, data da compra, textos e instantes.
    fn write_header(&self, transaction: &Transaction, insert: bool) -> AccountingResult<()> {
        let now = Value::Timestamp(now_utc());
        let name = (!transaction.name.is_empty()).then(|| transaction.name.clone());
        let params = [
            Value::from(transaction.id.as_str()),
            Value::Int(i64::from(transaction.installments)),
            Value::Date(transaction.date()),
            Value::from(name),
            Value::from(transaction.description.clone()),
            Value::from(transaction.annotation.clone()),
            now,
        ];
        let sql = if insert {
            "insert into transaction (id_transaction, num_installment_total, dat_posted_on, txt_name, txt_description, \
             txt_note, tms_created_at, tms_updated_at) values ($1, $2, $3, $4, $5, $6, $7, $7)"
        } else {
            "update transaction set num_installment_total = $2, dat_posted_on = $3, txt_name = $4, \
             txt_description = $5, txt_note = $6, tms_updated_at = $7 where id_transaction = $1"
        };
        self.database
            .execute(sql, &params)
            .map_err(infrastructure)
            .map(drop)
    }

    /// Toda perna de `transaction`, numa instrução, na sua ordem, com a parcela e o dia em que conta, ambos nulos quando
    /// paga de uma vez. Uma perna guarda, da que substitui (`before`, perna a perna), quando foi gravada a primeira vez,
    /// e quando mudou por último se não muda nada agora; e, a mesma perna (o mesmo id), o item de projeto. O seu
    /// `flg_realized`, com `keep_realized`, é a sua marca, senão a da que substitui, senão a do lançamento; sem
    /// `keep_realized`, toda perna fica como o lançamento.
    fn write(
        &self,
        transaction: &Transaction,
        before: &[Option<StoredSplit>],
        keep_realized: bool,
    ) -> AccountingResult<()> {
        let legs = &transaction.splits;
        if legs.is_empty() {
            return Ok(());
        }
        let now = now_utc();
        let mut values: Vec<Value> = Vec::with_capacity(legs.len() * SPLIT_COLUMNS.len());
        for (index, split) in legs.iter().enumerate() {
            let position = i32::try_from(index + 1).unwrap_or(i32::MAX);
            let amount = split.signed();
            let due = (split.installment.is_some() || split.reversal)
                .then(|| transaction.effective(split));
            let replaced = before.get(index).and_then(Option::as_ref);
            let realized = if keep_realized {
                split
                    .realized
                    .unwrap_or(replaced.map_or(transaction.realized, |row| row.realized))
            } else {
                transaction.realized
            };
            let (item, created, updated) = match replaced {
                None => (None, now, now),
                Some(row) => {
                    let item = if row.id == split.id {
                        row.item.clone()
                    } else {
                        None
                    };
                    let unchanged = row.position == position
                        && row.account == split.account.id
                        && row.amount == amount
                        && row.realized == realized
                        && row.installment == split.installment
                        && row.due == due
                        && row.memo == split.memo;
                    (item, row.created, if unchanged { row.updated } else { now })
                }
            };
            values.extend([
                Value::from(split.id.as_str()),
                Value::from(transaction.id.as_str()),
                Value::from(split.account.id.as_str()),
                Value::Int(i64::from(position)),
                Value::Numeric(amount.plain()),
                Value::from(split.installment.map(i64::from)),
                Value::from(due),
                Value::Int(i64::from(realized)),
                Value::Int(i64::from(reversal_flag(split))),
                Value::from(split.memo.clone()),
                Value::from(item),
                Value::Timestamp(created),
                Value::Timestamp(updated),
            ]);
        }
        let width = SPLIT_COLUMNS.len();
        let rows: Vec<String> = (0..legs.len())
            .map(|row| format!("({})", marks(row * width + 1, width)))
            .collect();
        let sql = format!(
            "insert into transaction_split ({}) values {}",
            SPLIT_COLUMNS.join(", "),
            rows.join(", ")
        );
        self.database
            .execute(&sql, &values)
            .map_err(infrastructure)
            .map(drop)
    }

    fn stored_splits(&self, id: &str) -> AccountingResult<Vec<StoredSplit>> {
        let sql = format!(
            "select {} from transaction_split where cod_transaction = $1",
            SPLIT_COLUMNS.join(", ")
        );
        let rows = self
            .database
            .query(&sql, &[id.into()])
            .map_err(infrastructure)?;
        rows.iter()
            .map(StoredSplit::of)
            .collect::<SqlResult<Vec<_>>>()
            .map_err(infrastructure)
    }
}

impl TransactionRepository for SqlTransactionRepository {
    /// O cabeçalho, depois toda perna numa instrução.
    fn insert(&self, transaction: &Transaction) -> AccountingResult<()> {
        self.write_header(transaction, true)?;
        self.write(transaction, &[], true)
    }

    /// O cabeçalho no lugar, para que guarde o vínculo e quando foi gravado; as pernas de novo, cada uma guardando o que
    /// o domínio não sabe da que substitui. O domínio tem um `realized` para o lançamento todo, lido realizado quando toda
    /// perna está: enquanto fica como lido, cada perna guarda o seu; mudado, toda perna o recebe.
    fn update(&self, transaction: &Transaction) -> AccountingResult<()> {
        let rows = self
            .database
            .query(
                "select num_installment_total from transaction where id_transaction = $1",
                &[transaction.id.as_str().into()],
            )
            .map_err(infrastructure)?;
        let Some(row) = rows.first() else {
            return self.insert(transaction);
        };
        let installments = number(row, "num_installment_total").map_err(infrastructure)?;
        let stored = self.stored_splits(&transaction.id)?;
        let keep_realized = stored.iter().all(|row| row.realized) == transaction.realized;
        self.write_header(transaction, false)?;
        self.database
            .execute(
                "delete from transaction_split where cod_transaction = $1",
                &[transaction.id.as_str().into()],
            )
            .map_err(infrastructure)?;
        let before = replaced(stored, &transaction.splits, installments > 1);
        self.write(transaction, &before, keep_realized)
    }

    /// As pernas e o vínculo a um projeto saem com o cabeçalho, em cascata.
    fn delete(&self, transaction: &Transaction) -> AccountingResult<()> {
        self.database
            .execute(
                "delete from transaction where id_transaction = $1",
                &[transaction.id.as_str().into()],
            )
            .map_err(infrastructure)
            .map(drop)
    }

    fn find(&self, id: &str) -> AccountingResult<Option<Transaction>> {
        let sql = format!(
            "select {} from {LEGS} where t.id_transaction = $1 order by s.num_split",
            read_columns()
        );
        Ok(self.read(&sql, &[id.into()])?.into_iter().next())
    }

    fn touching(
        &self,
        accounts: &[Account],
        first: Date,
        last: Date,
    ) -> AccountingResult<Vec<Transaction>> {
        if accounts.is_empty() {
            return Ok(Vec::new());
        }
        let count = accounts.len();
        let sql = format!(
            "select {} from {LEGS} where t.id_transaction in (select cod_transaction from transaction_split \
             where cod_account in ({})) and {EFFECTIVE} between ${} and ${} \
             order by t.dat_posted_on desc, t.tms_created_at desc, t.id_transaction, s.num_split",
            read_columns(),
            marks(1, count),
            count + 1,
            count + 2
        );
        let mut params = ids(accounts.iter().map(|account| account.id.as_str()));
        params.push(Value::Date(first));
        params.push(Value::Date(last));
        self.read(&sql, &params)
    }

    /// Uma soma por conta e por `flg_realized` da perna: a coluna já guarda o que sai como negativo. Cada perna conta
    /// no seu dia ([`EFFECTIVE`]).
    fn opening(&self, accounts: &[Account], day: Date) -> AccountingResult<Opening> {
        if accounts.is_empty() {
            return Ok(Opening::default());
        }
        let count = accounts.len();
        let sql = format!(
            "select s.cod_account, s.flg_realized, sum(s.dec_amount) as dec_amount from {LEGS} \
             where s.cod_account in ({}) and {EFFECTIVE} < ${} group by s.cod_account, s.flg_realized",
            marks(1, count),
            count + 1
        );
        let mut params = ids(accounts.iter().map(|account| account.id.as_str()));
        params.push(Value::Date(day));
        let rows = self.database.query(&sql, &params).map_err(infrastructure)?;
        let mut opening = Opening::default();
        for row in &rows {
            let id: String = row.get("cod_account").map_err(infrastructure)?;
            let Some(account) = accounts.iter().find(|account| account.id == id) else {
                continue;
            };
            let sum = amount(row, "dec_amount").map_err(infrastructure)?;
            let side = if flag(row, "flg_realized").map_err(infrastructure)? {
                &mut opening.realized
            } else {
                &mut opening.planned
            };
            side.insert(account.clone(), sum);
        }
        Ok(opening)
    }

    fn installed(&self) -> AccountingResult<Vec<Transaction>> {
        let sql = format!(
            "select {} from {LEGS} where t.num_installment_total > 1 \
             order by t.dat_posted_on desc, t.tms_created_at desc, t.id_transaction, s.num_split",
            read_columns()
        );
        self.read(&sql, &[])
    }

    fn count(&self, accounts: &[Account]) -> AccountingResult<i64> {
        if accounts.is_empty() {
            return Ok(0);
        }
        let sql = format!(
            "select count(distinct cod_transaction) from transaction_split where cod_account in ({})",
            marks(1, accounts.len())
        );
        let rows = self
            .database
            .query(
                &sql,
                &ids(accounts.iter().map(|account| account.id.as_str())),
            )
            .map_err(infrastructure)?;
        rows[0].get_at(0).map_err(infrastructure)
    }

    fn latest(&self, accounts: &[Account], last: Date) -> AccountingResult<Option<Date>> {
        if accounts.is_empty() {
            return Ok(None);
        }
        let sql = format!(
            "select max({EFFECTIVE}) from {LEGS} where s.cod_account in ({}) and {EFFECTIVE} <= ${}",
            marks(1, accounts.len()),
            accounts.len() + 1
        );
        let mut params = ids(accounts.iter().map(|account| account.id.as_str()));
        params.push(Value::Date(last));
        let rows = self.database.query(&sql, &params).map_err(infrastructure)?;
        rows[0].get_at(0).map_err(infrastructure)
    }

    /// No lugar, pois só a conta da perna muda: o resto da perna e do lançamento fica.
    fn rebase(&self, accounts: &[Account], into: &Account) -> AccountingResult<()> {
        if accounts.is_empty() {
            return Ok(());
        }
        let sql = format!(
            "update transaction_split set cod_account = $1, tms_updated_at = $2 where cod_account in ({})",
            marks(3, accounts.len())
        );
        let mut params = vec![Value::from(into.id.as_str()), Value::Timestamp(now_utc())];
        params.extend(ids(accounts.iter().map(|account| account.id.as_str())));
        self.database
            .execute(&sql, &params)
            .map_err(infrastructure)
            .map(drop)
    }
}

/// O cabeçalho da linha, ainda sem pernas, com o estorno contado sobre todas as pernas.
fn header(row: &Row) -> SqlResult<Transaction> {
    let mut transaction = Transaction::new(
        row.get::<String>("id_transaction")?,
        row.get("txt_description")?,
        row.get("txt_note")?,
        row.get("dat_posted_on")?,
    );
    if let Some(name) = row.get::<Option<String>>("txt_name")? {
        transaction.name = name;
    }
    transaction.installments = number(row, "num_installment_total")?;
    let reversed = row.get::<i64>("num_reversed")?;
    let refunded = row.get::<i64>("num_refunded")?;
    let purchased = row.get::<i64>("num_purchased")?;
    transaction.stored_reversal = Some(if reversed == 0 {
        if refunded == 0 {
            Reversal::None
        } else {
            Reversal::Partial
        }
    } else if reversed >= purchased {
        Reversal::Whole
    } else {
        Reversal::Partial
    });
    Ok(transaction)
}

/// Uma perna como lida, com a conta ainda por achar.
struct SplitRow {
    id: String,
    account: String,
    stored: MonetaryAmount,
    installment: Option<i32>,
    due: Option<Date>,
    realized: bool,
    reversal: i32,
    memo: Option<String>,
}

impl SplitRow {
    fn of(row: &Row) -> SqlResult<Self> {
        Ok(Self {
            id: row.get("id_split")?,
            account: row.get("cod_account")?,
            stored: amount(row, "dec_amount")?,
            installment: optional_number(row, "num_installment")?,
            due: row.get("dat_installment_due")?,
            realized: flag(row, "flg_realized")?,
            reversal: number(row, "flg_reversal")?,
            memo: row.get("txt_memo")?,
        })
    }

    /// A perna, da conta `account`: o dia da regra não é guardado no domínio.
    fn split(self, posted_on: Date, account: Account) -> TransactionSplit {
        let nature = if self.stored.is_negative() {
            TransactionNature::Outgoing
        } else {
            TransactionNature::Incoming
        };
        let ruled = match (self.installment, self.due) {
            (Some(installment), Some(due)) => due == installments::due(posted_on, installment),
            _ => true,
        };
        let billed = if ruled && self.reversal == 0 {
            None
        } else {
            self.due
        };
        TransactionSplit::full(
            self.id,
            account,
            nature,
            self.stored.abs(),
            self.installment,
            billed,
            Some(self.realized),
            self.reversal != 0,
            self.memo,
            self.reversal == REFUND,
        )
    }
}

/// Uma linha de `transaction_split` como gravada: o que uma alteração guarda da perna que substitui.
struct StoredSplit {
    id: String,
    account: String,
    position: i32,
    amount: MonetaryAmount,
    installment: Option<i32>,
    due: Option<Date>,
    realized: bool,
    memo: Option<String>,
    item: Option<String>,
    created: DateTime,
    updated: DateTime,
}

impl StoredSplit {
    fn of(row: &Row) -> SqlResult<Self> {
        Ok(Self {
            id: row.get("id_split")?,
            account: row.get("cod_account")?,
            position: number(row, "num_split")?,
            amount: amount(row, "dec_amount")?,
            installment: optional_number(row, "num_installment")?,
            due: row.get("dat_installment_due")?,
            realized: flag(row, "flg_realized")?,
            memo: row.get("txt_memo")?,
            item: row.get("cod_item")?,
            created: row.get("tms_created_at")?,
            updated: row.get("tms_updated_at")?,
        })
    }
}

/// A perna de `stored` que cada uma de `legs` substitui; `None`, nenhuma. Cada gravada substitui uma no máximo,
/// reclamada nesta ordem: pelo mesmo id; depois pela mesma posição e conta, pois as telas dão id novo a cada perna;
/// depois, `installments`, pela mesma posição só, para que uma perna de compra parcelada movida de conta guarde quando
/// foi gravada.
fn replaced(
    stored: Vec<StoredSplit>,
    legs: &[TransactionSplit],
    installments: bool,
) -> Vec<Option<StoredSplit>> {
    let mut free: Vec<StoredSplit> = stored;
    let mut found: Vec<Option<StoredSplit>> = legs
        .iter()
        .map(|leg| claim(&mut free, |row| row.id == leg.id))
        .collect();
    for (index, leg) in legs.iter().enumerate() {
        if found[index].is_some() {
            continue;
        }
        let position = i32::try_from(index + 1).unwrap_or(i32::MAX);
        found[index] = claim(&mut free, |row| {
            row.position == position && row.account == leg.account.id
        });
        if found[index].is_none() && installments {
            found[index] = claim(&mut free, |row| row.position == position);
        }
    }
    found
}

fn claim(free: &mut Vec<StoredSplit>, test: impl Fn(&StoredSplit) -> bool) -> Option<StoredSplit> {
    let index = free.iter().position(test)?;
    Some(free.remove(index))
}

/// O `flg_reversal`: 2, reembolso de item; 1, estorno de parcela; 0, a compra.
fn reversal_flag(split: &TransactionSplit) -> i32 {
    if split.refund {
        REFUND
    } else {
        i32::from(split.reversal)
    }
}

/// Uma coluna `numeric(12, 2)` como valor.
fn amount(row: &Row, column: &str) -> SqlResult<MonetaryAmount> {
    match row.value(column)? {
        Value::Numeric(digits) | Value::Text(digits) => {
            MonetaryAmount::of(digits).map_err(|error| SqlError::new(format!("{column}: {error}")))
        }
        Value::Int(value) => Ok(MonetaryAmount::of_whole(*value)),
        other => Err(SqlError::new(format!(
            "{column} is not an amount: {other:?}"
        ))),
    }
}

/// Uma coluna `numeric` inteira que pode ser nula.
fn optional_number(row: &Row, column: &str) -> SqlResult<Option<i32>> {
    if row.value(column)?.is_null() {
        Ok(None)
    } else {
        number(row, column).map(Some)
    }
}
