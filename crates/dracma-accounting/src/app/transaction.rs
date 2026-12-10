//! Os lançamentos (`TransactionUseCaseImpl`). Cada perna move um valor positivo para dentro ou para fora da sua conta, e o
//! que entra é igual ao que sai; uma conta não é origem e destino do mesmo lançamento; todo lançamento toca uma conta de
//! balanço (ativo ou passivo). Textos e valores cabem nas colunas que os guardam.
//!
//! Uma compra parcelada ([`InstallmentPlan`]) chega com duas pernas, da origem ao destino, e o caso de uso faz o par de
//! cada parcela ([`installments`]); cada parcela soma zero sozinha. Uma alteração mantém o plano e recebe ou as duas
//! pernas da compra, cujo valor, igual ao gravado, mantém o de cada parcela, e senão reparte de novo; ou as suas pernas,
//! parcela a parcela, cada uma com as suas contas (menos num cartão, [`installments::on_credit`]), podendo trazer parcelas
//! novas depois da última, uma a uma. Uma parcela enviada de novo com outro valor muda só as suas duas pernas.
//!
//! As regras do livro que recusam uma mudança (o mês fechado, uma conta inativa) não ficam aqui: as
//! [`TransactionRules`] ([`LedgerTransactionRules`]) são perguntadas quando a escrita é conhecida e antes de gravá-la.

use super::account::CLOSED_KEY;
use super::transactions::{Transactions, in_transaction};
use crate::domain::installments::{self, MAX as INSTALLMENTS_MAX};
use crate::domain::{
    ANNOTATION_MAX, Account, AccountRepository, AccountingResult, DESCRIPTION_MAX, ITEM_MIN,
    LedgerRepository, Transaction, TransactionNature, TransactionRepository, TransactionSplit,
    amount_max,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// O mínimo de pernas.
pub const SPLITS_MIN: usize = 2;
/// O nome de um item curto demais (argumentos: a perna, o mínimo).
pub const MEMO_SHORT_KEY: &str = "transaction.split.memo_too_short";
/// Menos de duas pernas.
pub const SPLITS_MIN_KEY: &str = "transaction.splits.min";
/// Uma conta de origem e destino ao mesmo tempo.
pub const ACCOUNT_REPEATED_KEY: &str = "transaction.account.repeated";
/// O que entra não é o que sai.
pub const BALANCE_KEY: &str = "transaction.balance.sum";
/// Nenhuma conta de balanço.
pub const INVOLVE_KEY: &str = "transaction.balance.involve";
/// Uma perna de zero ou menos.
pub const NOT_POSITIVE_KEY: &str = "transaction.split.not_positive";
/// Sem descrição.
pub const DESCRIPTION_KEY: &str = "transaction.description.required";
/// O nome dado em branco.
pub const NAME_BLANK_KEY: &str = "transaction.name.blank";
/// Sem nome nem descrição.
pub const NAME_OR_DESCRIPTION_KEY: &str = "transaction.name_or_description";
/// A descrição longa demais.
pub const DESCRIPTION_LONG_KEY: &str = "transaction.description.too_long";
/// O nome longo demais.
pub const NAME_LONG_KEY: &str = "transaction.name.too_long";
/// A observação longa demais.
pub const ANNOTATION_LONG_KEY: &str = "transaction.annotation.too_long";
/// Uma perna acima de [`amount_max`].
pub const TOO_LARGE_KEY: &str = "transaction.split.too_large";
/// O lançamento não existe (mais).
pub const NOT_FOUND_KEY: &str = "transaction.not_found";
/// Parcelas fora de 2 a [`INSTALLMENTS_MAX`].
pub const INSTALLMENTS_RANGE_KEY: &str = "transaction.installments.range";
/// A primeira parcela guardada fora do plano.
pub const INSTALLMENTS_FIRST_KEY: &str = "transaction.installments.first";
/// As pernas não são as de uma compra parcelada.
pub const INSTALLMENTS_SPLITS_KEY: &str = "transaction.installments.splits";
/// Parcelas de um cartão com outras contas.
pub const INSTALLMENTS_ACCOUNTS_KEY: &str = "transaction.installments.accounts";
/// Menos de um centavo por parcela.
pub const INSTALLMENTS_TOO_SMALL_KEY: &str = "transaction.installments.too_small";
/// A parcela não existe.
pub const INSTALLMENT_NOT_FOUND_KEY: &str = "transaction.installment.not_found";
/// O item reembolsado não é da compra.
pub const REFUND_ITEM_KEY: &str = "transaction.refund.item";
/// Os reembolsos passam da compra.
pub const REFUND_OVER_KEY: &str = "transaction.refund.over";
/// Uma parcela estornada mudaria.
pub const REVERSAL_CHANGED_KEY: &str = "transaction.reversal.changed";
/// Uma conta inativa entraria no lançamento.
pub const ACCOUNT_INACTIVE_KEY: &str = "transaction.account.inactive";

/// Uma compra em `total` parcelas, guardada da parcela `first` em diante: 1 quando lançada ao ser feita; k > 1 quando
/// vista primeiro na parcela k, a data dada sendo a provável ([`installments::posted_on`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallmentPlan {
    /// Em quantas parcelas.
    pub total: i32,
    /// A primeira guardada.
    pub first: i32,
}

impl InstallmentPlan {
    /// Uma compra em `total` parcelas lançada ao ser feita.
    pub fn of(total: i32) -> Self {
        Self { total, first: 1 }
    }
}

/// Um lançamento novo. `realized` falso o planeja; `installments`, comprado em parcelas, com duas pernas, da origem ao
/// destino, cujo valor é o que as parcelas guardadas somam.
#[derive(Debug, Clone)]
pub struct TransactionCreateSpec {
    /// O texto original.
    pub name: Option<String>,
    /// A descrição.
    pub description: String,
    /// A data da compra.
    pub posted_on: Date,
    /// A observação.
    pub annotation: Option<String>,
    /// Se realizado.
    pub realized: bool,
    /// O plano de parcelas.
    pub installments: Option<InstallmentPlan>,
    /// As pernas.
    pub splits: Vec<TransactionSplit>,
}

impl TransactionCreateSpec {
    /// Realizado, pago de uma vez, sem nome nem observação.
    pub fn new(description: &str, posted_on: Date, splits: Vec<TransactionSplit>) -> Self {
        Self {
            name: None,
            description: description.to_owned(),
            posted_on,
            annotation: None,
            realized: true,
            installments: None,
            splits,
        }
    }
}

/// A alteração de `original`: descrição, observação, marca de realizado e pernas.
#[derive(Debug, Clone)]
pub struct TransactionUpdateSpec {
    /// O lançamento.
    pub original: Transaction,
    /// A descrição; em branco, nenhuma.
    pub description: Option<String>,
    /// A observação; em branco, nenhuma.
    pub annotation: Option<String>,
    /// Se realizado.
    pub realized: bool,
    /// As pernas.
    pub splits: Vec<TransactionSplit>,
}

impl TransactionUpdateSpec {
    /// Com `description` e `splits`, a observação e a marca de `original`.
    pub fn new(original: &Transaction, description: &str, splits: Vec<TransactionSplit>) -> Self {
        Self {
            original: original.clone(),
            description: Some(description.to_owned()),
            annotation: original.annotation.clone(),
            realized: original.realized,
            splits,
        }
    }
}

/// O reembolso de parte de um item da compra, como o banco o creditou: o item (o memo da linha), o valor e o dia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRefund {
    /// O item.
    pub item: String,
    /// O valor.
    pub amount: MonetaryAmount,
    /// O dia.
    pub day: Date,
}

/// Os estornos que `original` tem depois da mudança, e nenhum outro: pelo número de cada parcela estornada (0, o todo de
/// um lançamento pago de uma vez), o dia do crédito; e os reembolsos de itens.
#[derive(Debug, Clone)]
pub struct TransactionReverseSpec {
    /// O lançamento.
    pub original: Transaction,
    /// Os dias, por parcela.
    pub days: BTreeMap<i32, Date>,
    /// Os reembolsos.
    pub refunds: Vec<ItemRefund>,
}

/// A parcela `installment` de `original` enviada de novo com outro `amount`: só as suas duas pernas mudam.
#[derive(Debug, Clone)]
pub struct InstallmentUpdateSpec {
    /// A compra.
    pub original: Transaction,
    /// A parcela.
    pub installment: i32,
    /// O valor novo.
    pub amount: MonetaryAmount,
}

/// As regras que podem recusar uma escrita do [`TransactionUseCase`] além das suas, perguntadas quando ele sabe o que
/// gravaria e antes de gravar: uma recusa deixa o banco como estava.
pub trait TransactionRules: Send + Sync {
    /// Se `created`, com as pernas como seriam gravadas, pode ser criado.
    ///
    /// # Errors
    /// A recusa, ou falha de infraestrutura.
    fn create(&self, created: &Transaction) -> AccountingResult<()>;

    /// Se `stored` pode ser regravado como `updated`.
    ///
    /// # Errors
    /// A recusa, ou falha de infraestrutura.
    fn update(&self, stored: &Transaction, updated: &Transaction) -> AccountingResult<()>;

    /// Se a parcela `installment` de `updated` pode ser enviada de novo.
    ///
    /// # Errors
    /// A recusa, ou falha de infraestrutura.
    fn update_installment(&self, updated: &Transaction, installment: i32) -> AccountingResult<()>;

    /// Se os estornos e reembolsos de `stored` podem virar os de `reversed`.
    ///
    /// # Errors
    /// A recusa, ou falha de infraestrutura.
    fn reverse(&self, stored: &Transaction, reversed: &Transaction) -> AccountingResult<()>;

    /// Se `stored` pode sair.
    ///
    /// # Errors
    /// A recusa, ou falha de infraestrutura.
    fn delete(&self, stored: &Transaction) -> AccountingResult<()>;
}

/// Os lançamentos sob as regras do livro (`LedgerTransactionRules`). Com o livro fechado, nenhum lançamento com uma perna
/// que conta até o fim do mês fechado é gravado ou removido; uma compra parcelada pode ser regravada quando só mudam as
/// parcelas depois do mês fechado, e uma parcela ainda aberta pode ser enviada de novo. Uma conta inativa não recebe uso
/// novo: nenhum lançamento é criado nela, nem alterado para trazê-la; um que já a move ainda é alterado, estornado e
/// removido.
pub struct LedgerTransactionRules {
    ledger: Arc<dyn LedgerRepository>,
    accounts: Arc<dyn AccountRepository>,
}

impl LedgerTransactionRules {
    /// Sobre o livro e as contas.
    pub fn new(ledger: Arc<dyn LedgerRepository>, accounts: Arc<dyn AccountRepository>) -> Self {
        Self { ledger, accounts }
    }

    /// Nada, quando toda perna conta depois do mês fechado; senão, a recusa.
    fn open(&self, transaction: &Transaction) -> AccountingResult<()> {
        let earliest = transaction
            .splits
            .iter()
            .map(|split| transaction.effective(split))
            .min()
            .unwrap_or(transaction.date());
        self.open_day(earliest)
    }

    /// Nada, quando `day` é depois do mês fechado, se há um; senão, a recusa.
    fn open_day(&self, day: Date) -> AccountingResult<()> {
        match self.ledger.closed_period()? {
            Some(period) if closed(period, day) => Err(refusal(period)),
            _ => Ok(()),
        }
    }

    /// Nada, quando nenhuma conta que `legs` trazem (que nenhuma de `stored` move) está inativa; senão a recusa, que a
    /// nomeia.
    fn active(
        &self,
        legs: &[TransactionSplit],
        stored: &[TransactionSplit],
    ) -> AccountingResult<()> {
        let moved: HashSet<&str> = stored.iter().map(|leg| leg.account.id.as_str()).collect();
        let mut brought: Vec<&str> = Vec::new();
        for leg in legs {
            let id = leg.account.id.as_str();
            if !moved.contains(id) && !brought.contains(&id) {
                brought.push(id);
            }
        }
        if brought.is_empty() {
            return Ok(());
        }
        let mut frozen: Vec<String> = self
            .accounts
            .find_all(&brought)?
            .into_values()
            .filter(Account::frozen)
            .map(|account| account.name)
            .collect();
        frozen.sort();
        match frozen.into_iter().next() {
            Some(name) => Err(BusinessError::business_rule(
                ACCOUNT_INACTIVE_KEY,
                args![name],
            )),
            None => Ok(()),
        }
    }

    /// Nada, quando `updated` não toca nada até o fim do mês fechado, antes ou depois. Senão, só uma compra parcelada,
    /// com o cabeçalho como gravado e cada parcela até o fim desse mês movendo o que movia.
    fn unclosed(&self, stored: &Transaction, updated: &Transaction) -> AccountingResult<()> {
        let Some(period) = self.ledger.closed_period()? else {
            return Ok(());
        };
        let before: Vec<&TransactionSplit> = stored
            .splits
            .iter()
            .filter(|split| closed(period, stored.effective(split)))
            .collect();
        let after: Vec<&TransactionSplit> = updated
            .splits
            .iter()
            .filter(|split| closed(period, stored.effective(split)))
            .collect();
        if before.is_empty() && after.is_empty() {
            return Ok(());
        }
        if !stored.installed()
            || !same_header(stored, updated)
            || !unchanged(stored, &before, &after)
        {
            return Err(refusal(period));
        }
        Ok(())
    }
}

impl TransactionRules for LedgerTransactionRules {
    fn create(&self, created: &Transaction) -> AccountingResult<()> {
        self.open(created)?;
        self.active(&created.splits, &[])
    }

    fn update(&self, stored: &Transaction, updated: &Transaction) -> AccountingResult<()> {
        self.active(&updated.splits, &stored.splits)?;
        self.unclosed(stored, updated)
    }

    fn update_installment(&self, updated: &Transaction, installment: i32) -> AccountingResult<()> {
        match updated
            .purchased()
            .into_iter()
            .find(|split| split.installment == Some(installment))
        {
            Some(leg) => self.open_day(updated.effective(leg)),
            None => Ok(()),
        }
    }

    fn reverse(&self, stored: &Transaction, reversed: &Transaction) -> AccountingResult<()> {
        let mut removed: Vec<&TransactionSplit> = stored.reversals();
        let mut added: Vec<&TransactionSplit> = Vec::new();
        for leg in reversed.reversals() {
            match removed
                .iter()
                .position(|old| reversal_key(old) == reversal_key(leg))
            {
                Some(index) => {
                    removed.remove(index);
                }
                None => added.push(leg),
            }
        }
        // um estorno guarda a data da compra: cada perna conta no mesmo dia nos dois
        if let Some(period) = self.ledger.closed_period()?
            && removed
                .iter()
                .chain(&added)
                .any(|leg| closed(period, stored.effective(leg)))
        {
            return Err(refusal(period));
        }
        Ok(())
    }

    fn delete(&self, stored: &Transaction) -> AccountingResult<()> {
        self.open(stored)
    }
}

/// A recusa de uma mudança até o fim de `period`, o mês fechado.
pub fn refusal(period: YearMonth) -> BusinessError {
    BusinessError::business_rule(CLOSED_KEY, args![period.year(), period.month()])
}

fn closed(period: YearMonth, day: Date) -> bool {
    day <= period.last_day()
}

/// Se `updated` mantém os textos e a marca de realizado de `stored`.
fn same_header(stored: &Transaction, updated: &Transaction) -> bool {
    updated.label() == stored.label()
        && updated.annotation == stored.annotation
        && updated.realized == stored.realized
}

/// Se `after` move o que `before` move, parcela a parcela, conta a conta e dia a dia, e nenhuma marca que traz muda se
/// uma parcela está realizada.
fn unchanged(
    stored: &Transaction,
    before: &[&TransactionSplit],
    after: &[&TransactionSplit],
) -> bool {
    if moved(stored, before) != moved(stored, after) {
        return false;
    }
    let mut realized: HashMap<Option<i32>, bool> = HashMap::new();
    for split in before {
        let mark = split.realized.unwrap_or(stored.realized);
        realized
            .entry(split.installment)
            .and_modify(|all| *all &= mark)
            .or_insert(mark);
    }
    let mut marks: HashMap<Option<i32>, bool> = HashMap::new();
    for split in after {
        if let Some(mark) = split.realized {
            marks
                .entry(split.installment)
                .and_modify(|all| *all &= mark)
                .or_insert(mark);
        }
    }
    marks
        .iter()
        .all(|(installment, mark)| realized.get(installment) == Some(mark))
}

type MovedKey = (Option<i32>, TransactionNature, String, Date);

/// O que `legs` movem, as da mesma parcela, sentido, conta e dia somadas.
fn moved(stored: &Transaction, legs: &[&TransactionSplit]) -> HashMap<MovedKey, i128> {
    let mut sums = HashMap::new();
    for leg in legs {
        *sums
            .entry((
                leg.installment,
                leg.nature,
                leg.account.id.clone(),
                stored.effective(leg),
            ))
            .or_insert(0) += leg.amount.minor();
    }
    sums
}

type Movement = (i32, TransactionNature, String, i128, Option<Date>);
type RefundKey = (
    TransactionNature,
    String,
    i128,
    Option<Date>,
    Option<String>,
);

/// O que distingue uma perna de estorno de outra: parcela, sentido, conta, valor e dia.
fn movement(leg: &TransactionSplit) -> Movement {
    (
        leg.number(),
        leg.nature,
        leg.account.id.clone(),
        leg.amount.minor(),
        leg.due,
    )
}

/// O que distingue uma perna de reembolso de outra: sentido, conta, valor, dia e item.
fn refund_key(leg: &TransactionSplit) -> RefundKey {
    (
        leg.nature,
        leg.account.id.clone(),
        leg.amount.minor(),
        leg.due,
        leg.memo.clone(),
    )
}

/// O que distingue um estorno ou um reembolso de outro, como qualquer um dos dois.
fn reversal_key(leg: &TransactionSplit) -> (bool, Movement, RefundKey) {
    (leg.refund, movement(leg), refund_key(leg))
}

/// Os lançamentos (`TransactionUseCase`).
#[derive(Clone)]
pub struct TransactionUseCase {
    repository: Arc<dyn TransactionRepository>,
    accounts: Arc<dyn AccountRepository>,
    transactions: Arc<dyn Transactions>,
    rules: Arc<dyn TransactionRules>,
}

impl TransactionUseCase {
    /// Sobre os repositórios, a porta de transação e as regras do livro.
    pub fn new(
        repository: Arc<dyn TransactionRepository>,
        accounts: Arc<dyn AccountRepository>,
        transactions: Arc<dyn Transactions>,
        rules: Arc<dyn TransactionRules>,
    ) -> Self {
        Self {
            repository,
            accounts,
            transactions,
            rules,
        }
    }

    /// As compras parceladas, inteiras, a mais recente primeiro.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn installments(&self) -> AccountingResult<Vec<Transaction>> {
        self.repository.installed()
    }

    /// O lançamento de `id`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn find(&self, id: &str) -> AccountingResult<Option<Transaction>> {
        self.repository.find(id)
    }

    /// O mês do último lançamento até hoje que toca `account` ou uma conta abaixo dela; sem nenhum, este mês.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn default_month(&self, account: &Account) -> AccountingResult<YearMonth> {
        let today = br_commons::chrono::time::today().year_month();
        Ok(self
            .repository
            .latest(&self.accounts.subtree(account)?, today.last_day())?
            .map_or(today, Date::year_month))
    }

    /// Um lançamento novo.
    ///
    /// # Errors
    /// A regra recusada, ou falha de infraestrutura.
    pub fn create(&self, spec: TransactionCreateSpec) -> AccountingResult<Transaction> {
        let splits = spec.splits;
        let description = spec.description.trim().to_owned();
        let name = spec.name.map(|name| name.trim().to_owned());
        let annotation = blank_to_none(spec.annotation.as_deref());
        if description.is_empty() {
            return Err(BusinessError::validation(DESCRIPTION_KEY, args![]));
        }
        if name.as_deref() == Some("") {
            return Err(BusinessError::validation(NAME_BLANK_KEY, args![]));
        }
        text(Some(&description), name.as_deref(), annotation.as_deref())?;
        match spec.installments {
            Some(plan) => planned(plan, &splits)?,
            None => check_splits(&splits)?,
        }

        let mut transaction = Transaction::new(
            br_commons::strings::uuid(),
            Some(description),
            annotation,
            spec.posted_on,
        );
        if let Some(name) = name {
            transaction.name = name;
        }
        transaction.realized = spec.realized;
        transaction.splits = match spec.installments {
            None => splits,
            Some(plan) => {
                transaction.installments = plan.total;
                let (source, destination) = ends(&splits);
                installments::legs(
                    &source.account,
                    &destination.account,
                    source.amount,
                    plan.total,
                    plan.first,
                )
            }
        };
        numbered(&mut transaction)?;
        in_transaction(self.transactions.as_ref(), || {
            self.rules.create(&transaction)?;
            self.repository.insert(&transaction)?;
            Ok(transaction.clone())
        })
    }

    /// Descrição, observação e pernas, sob as regras de [`Self::create`]; o nome, a data da compra e as parcelas ficam
    /// como gravados. Uma descrição ou observação deixada de fora é apagada; sem descrição, o nome gravado deve existir.
    ///
    /// # Errors
    /// A regra recusada, não achado, ou falha de infraestrutura.
    pub fn update(&self, spec: TransactionUpdateSpec) -> AccountingResult<Transaction> {
        let original = spec.original;
        let splits: Vec<TransactionSplit> = spec
            .splits
            .into_iter()
            .filter(|split| !split.reversal)
            .collect();
        let description = blank_to_none(spec.description.as_deref());
        let annotation = blank_to_none(spec.annotation.as_deref());
        if description.is_none() && original.name.is_empty() {
            return Err(BusinessError::business_rule(
                NAME_OR_DESCRIPTION_KEY,
                args![],
            ));
        }
        text(description.as_deref(), None, annotation.as_deref())?;
        check_splits(&splits)?;

        in_transaction(self.transactions.as_ref(), || {
            let stored = self.stored(&original.id)?;
            let legs = rewritten(&stored, &splits)?;
            let mut transaction = copy(
                &stored,
                description.clone(),
                annotation.clone(),
                spec.realized,
            );
            transaction.installments = total(&stored, &legs);
            transaction.splits = legs;
            self.rules.update(&stored, &transaction)?;
            self.repository.update(&transaction)?;
            Ok(transaction)
        })
    }

    /// Os estornos e reembolsos de `spec`, e nenhum outro: um enviado de novo como gravado fica com as suas pernas.
    ///
    /// # Errors
    /// Parcela ou item que não é da compra, reembolsos acima dela, a regra do livro, ou falha de infraestrutura.
    pub fn reverse(&self, spec: TransactionReverseSpec) -> AccountingResult<Transaction> {
        in_transaction(self.transactions.as_ref(), || {
            let stored = self.stored(&spec.original.id)?;
            let mut purchase: BTreeMap<i32, Vec<&TransactionSplit>> = BTreeMap::new();
            for leg in stored.purchased() {
                purchase.entry(leg.number()).or_default().push(leg);
            }
            if let Some(unknown) = spec
                .days
                .keys()
                .find(|number| !purchase.contains_key(number))
            {
                return Err(BusinessError::not_found(
                    INSTALLMENT_NOT_FOUND_KEY,
                    args![*unknown],
                ));
            }

            let mut before: Vec<TransactionSplit> = stored
                .reversed_installments()
                .into_iter()
                .cloned()
                .collect();
            let mut after: Vec<TransactionSplit> = Vec::new();
            for (number, day) in &spec.days {
                for leg in purchase.get(number).into_iter().flatten() {
                    let reversal = leg.reversed_on(*day);
                    match before
                        .iter()
                        .position(|old| movement(old) == movement(&reversal))
                    {
                        Some(index) => after.push(before.remove(index)),
                        None => after.push(reversal),
                    }
                }
            }
            refunded(&stored, &spec.refunds, &mut after)?;

            // o que sobrou em `before` sai
            let mut transaction = copy(
                &stored,
                stored.description.clone(),
                stored.annotation.clone(),
                stored.realized,
            );
            transaction.splits = stored.purchased().into_iter().cloned().collect();
            transaction.splits.extend(after);
            self.rules.reverse(&stored, &transaction)?;
            self.repository.update(&transaction)?;
            Ok(transaction)
        })
    }

    /// As pernas da parcela `spec.installment` movem `spec.amount`, o resto como gravado; recusado quando a compra não
    /// tem a parcela, ou quando ela está estornada.
    ///
    /// # Errors
    /// Valor fora da coluna, parcela não achada ou estornada, a regra do livro, ou falha de infraestrutura.
    pub fn update_installment(&self, spec: InstallmentUpdateSpec) -> AccountingResult<Transaction> {
        let amount = spec.amount;
        if !amount.is_positive() {
            return Err(BusinessError::business_rule(NOT_POSITIVE_KEY, args![]));
        }
        if amount > amount_max() {
            return Err(too_large());
        }
        in_transaction(self.transactions.as_ref(), || {
            let stored = self.stored(&spec.original.id)?;
            let legs: Vec<&TransactionSplit> = stored
                .purchased()
                .into_iter()
                .filter(|split| split.installment == Some(spec.installment))
                .collect();
            if legs.is_empty() {
                return Err(BusinessError::not_found(
                    INSTALLMENT_NOT_FOUND_KEY,
                    args![spec.installment],
                ));
            }
            if stored
                .reversed_installments()
                .iter()
                .any(|split| split.installment == Some(spec.installment))
            {
                return Err(BusinessError::business_rule(REVERSAL_CHANGED_KEY, args![]));
            }
            let mut transaction = copy(
                &stored,
                stored.description.clone(),
                stored.annotation.clone(),
                stored.realized,
            );
            transaction.splits = stored
                .splits
                .iter()
                .map(|split| {
                    if legs.contains(&split) {
                        split.with_amount(amount)
                    } else {
                        split.clone()
                    }
                })
                .collect();
            self.rules
                .update_installment(&transaction, spec.installment)?;
            self.repository.update(&transaction)?;
            Ok(transaction)
        })
    }

    /// O lançamento com todas as pernas; um que já saiu não é achado.
    ///
    /// # Errors
    /// Não achado, a regra do livro, ou falha de infraestrutura.
    pub fn delete(&self, original: &Transaction) -> AccountingResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            let stored = self.stored(&original.id)?;
            self.rules.delete(&stored)?;
            self.repository.delete(&stored)
        })
    }

    fn stored(&self, id: &str) -> AccountingResult<Transaction> {
        self.repository
            .find(id)?
            .ok_or_else(|| BusinessError::not_found(NOT_FOUND_KEY, args![id]))
    }
}

/// Toda perna de `stored` depois de alterar a compra com `splits`: as da compra e os estornos como gravados. Recusado
/// quando uma parcela estornada não moveria mais o que o estorno devolve.
fn rewritten(
    stored: &Transaction,
    splits: &[TransactionSplit],
) -> AccountingResult<Vec<TransactionSplit>> {
    let mut purchase = copy(
        stored,
        stored.description.clone(),
        stored.annotation.clone(),
        stored.realized,
    );
    purchase.splits = stored.purchased().into_iter().cloned().collect();
    let sent = if stored.installed() {
        revised(&purchase, splits)?
    } else {
        splits.to_vec()
    };
    let legs = billed(&purchase, sent);
    // os reembolsos de itens não estornam parcela: ficam como gravados, sejam quais forem as parcelas
    let reversals = stored.reversed_installments();
    let reversed: HashSet<i32> = reversals.iter().map(|leg| leg.number()).collect();
    let after: Vec<&TransactionSplit> = legs
        .iter()
        .filter(|leg| reversed.contains(&leg.number()))
        .collect();
    let mirrors: Vec<TransactionSplit> = reversals
        .iter()
        .map(|leg| leg.reversed_on(stored.date()))
        .collect();
    if mirrored(after) != mirrored(mirrors.iter()) {
        return Err(BusinessError::business_rule(REVERSAL_CHANGED_KEY, args![]));
    }
    let mut all = legs;
    all.extend(stored.reversals().into_iter().cloned());
    Ok(all)
}

/// O que `legs` movem, as da mesma parcela, sentido e conta somadas.
fn mirrored<'a>(
    legs: impl IntoIterator<Item = &'a TransactionSplit>,
) -> HashMap<(i32, TransactionNature, String), i128> {
    let mut sums = HashMap::new();
    for leg in legs {
        *sums
            .entry((leg.number(), leg.nature, leg.account.id.clone()))
            .or_insert(0) += leg.amount.minor();
    }
    sums
}

/// As pernas dos reembolsos de itens de `stored` depois da mudança, em `after`: para cada reembolso, uma perna saindo
/// da conta do item e uma entrando na conta de que a linha foi paga (senão a primeira de que a compra foi paga). Um
/// reembolso guardado como vem mantém as pernas.
fn refunded(
    stored: &Transaction,
    refunds: &[ItemRefund],
    after: &mut Vec<TransactionSplit>,
) -> AccountingResult<()> {
    let total = refunds
        .iter()
        .fold(MonetaryAmount::ZERO, |sum, refund| sum + refund.amount);
    if total > stored.amount() {
        return Err(BusinessError::business_rule(REFUND_OVER_KEY, args![]));
    }
    let mut kept: Vec<TransactionSplit> = stored.refunds().into_iter().cloned().collect();
    let purchase = stored.purchased();
    let paid: Vec<&TransactionSplit> = purchase
        .iter()
        .copied()
        .filter(|leg| leg.nature == TransactionNature::Outgoing)
        .collect();
    for refund in refunds {
        let item = purchase.iter().find(|leg| {
            leg.nature == TransactionNature::Incoming && leg.memo.as_deref() == Some(&refund.item)
        });
        let Some(item) = item else {
            return Err(BusinessError::business_rule(
                REFUND_ITEM_KEY,
                args![refund.item.clone()],
            ));
        };
        let source = paid
            .iter()
            .find(|leg| leg.memo.as_deref() == Some(&refund.item))
            .or_else(|| paid.first());
        let mut legs = vec![item.refund_of(refund.amount, refund.day)];
        if let Some(source) = source {
            legs.push(source.refund_of(refund.amount, refund.day));
        }
        for leg in legs {
            match kept
                .iter()
                .position(|old| refund_key(old) == refund_key(&leg))
            {
                Some(index) => after.push(kept.remove(index)),
                None => after.push(leg),
            }
        }
    }
    Ok(())
}

/// Em quantas parcelas `stored` fica depois de `legs`: mais, quando uma parcela nova passa da última.
fn total(stored: &Transaction, legs: &[TransactionSplit]) -> i32 {
    if !stored.installed() {
        return stored.installments;
    }
    legs.iter()
        .filter_map(|leg| leg.installment)
        .fold(stored.installments, i32::max)
}

/// `legs`, cada parcela cobrada no dia em que o banco a cobrou em `stored`: uma alteração regrava as pernas, nunca o
/// dia de uma parcela antecipada.
fn billed(stored: &Transaction, legs: Vec<TransactionSplit>) -> Vec<TransactionSplit> {
    let mut days: HashMap<i32, Date> = HashMap::new();
    for split in &stored.splits {
        if let (Some(installment), Some(due)) = (split.installment, split.due) {
            days.entry(installment).or_insert(due);
        }
    }
    if days.is_empty() {
        return legs;
    }
    legs.into_iter()
        .map(|leg| {
            if leg.due.is_some() {
                leg
            } else {
                let day = leg
                    .installment
                    .and_then(|number| days.get(&number).copied());
                leg.with_due(day)
            }
        })
        .collect()
}

/// As pernas da compra parcelada gravada `stored` depois de uma alteração com `splits`: ou as duas pernas da compra,
/// repartidas de novo sobre as parcelas guardadas, a menos que o valor seja o gravado, quando cada parcela mantém o
/// seu; ou pernas das parcelas gravadas, seguidas ou não de novas ([`follows`]), cada parcela somando zero.
fn revised(
    stored: &Transaction,
    splits: &[TransactionSplit],
) -> AccountingResult<Vec<TransactionSplit>> {
    let kept: Vec<i32> = stored
        .splits
        .iter()
        .filter_map(|split| split.installment)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let Some(&first) = kept.first() else {
        return Err(splits_refused());
    };
    if is_purchase(splits) {
        let (source, destination) = ends(splits);
        let count = i64::try_from(kept.len()).unwrap_or(i64::MAX);
        if source.amount < MonetaryAmount::cents(count) {
            return Err(BusinessError::business_rule(
                INSTALLMENTS_TOO_SMALL_KEY,
                args![count],
            ));
        }
        let legs = installments::legs(
            &source.account,
            &destination.account,
            source.amount,
            stored.installments,
            first,
        );
        if source.amount != stored.amount() {
            return Ok(legs);
        }
        let mut each: HashMap<i32, MonetaryAmount> = HashMap::new();
        for split in &stored.splits {
            if let (Some(installment), TransactionNature::Incoming) =
                (split.installment, split.nature)
            {
                each.entry(installment).or_insert(split.amount);
            }
        }
        return Ok(legs
            .into_iter()
            .map(
                |leg| match leg.installment.and_then(|number| each.get(&number)) {
                    Some(amount) => leg.with_amount(*amount),
                    None => leg,
                },
            )
            .collect());
    }
    if splits.iter().any(|split| split.installment.is_none()) {
        return Err(splits_refused());
    }
    let groups = by_installment(splits);
    let sent: BTreeSet<i32> = groups.keys().copied().collect();
    if !follows(stored, &kept, &sent) {
        return Err(splits_refused());
    }
    uneven(stored, &groups)?;
    Ok(splits.to_vec())
}

fn by_installment(splits: &[TransactionSplit]) -> BTreeMap<i32, Vec<&TransactionSplit>> {
    let mut groups: BTreeMap<i32, Vec<&TransactionSplit>> = BTreeMap::new();
    for split in splits {
        groups.entry(split.number()).or_default().push(split);
    }
    groups
}

/// Pernas numeradas, por um plano ou digitadas uma a uma: com uma parcela além da primeira, a compra foi em tantas
/// quanto a última, toda perna numa parcela e as parcelas seguidas, sob as regras de uma alteração ([`uneven`]).
fn numbered(transaction: &mut Transaction) -> AccountingResult<()> {
    let numbers: BTreeSet<i32> = transaction
        .splits
        .iter()
        .filter_map(|split| split.installment)
        .collect();
    let (Some(&first), Some(&last)) = (numbers.first(), numbers.last()) else {
        return Ok(());
    };
    if last == 1 {
        return Ok(());
    }
    if last > INSTALLMENTS_MAX {
        return Err(BusinessError::validation(
            INSTALLMENTS_RANGE_KEY,
            args![INSTALLMENTS_MAX],
        ));
    }
    if usize::try_from(last - first).unwrap_or(usize::MAX) >= numbers.len()
        || transaction
            .splits
            .iter()
            .any(|split| split.installment.is_none())
    {
        return Err(splits_refused());
    }
    transaction.installments = last;
    let groups = by_installment(&transaction.splits);
    uneven(transaction, &groups)
}

/// Cada parcela soma zero e conta num dia; num cartão, todas usam as mesmas contas.
fn uneven(
    purchase: &Transaction,
    groups: &BTreeMap<i32, Vec<&TransactionSplit>>,
) -> AccountingResult<()> {
    let unbalanced = groups
        .values()
        .any(|legs| balance(legs.iter().copied()).is_err());
    let many_days = groups
        .values()
        .any(|legs| legs.iter().map(|leg| leg.due).collect::<HashSet<_>>().len() > 1);
    if unbalanced || many_days {
        return Err(splits_refused());
    }
    if installments::on_credit(purchase)
        && groups
            .values()
            .map(|legs| {
                legs.iter()
                    .map(|leg| (leg.nature, leg.account.id.clone()))
                    .collect::<BTreeSet<_>>()
            })
            .collect::<HashSet<_>>()
            .len()
            > 1
    {
        return Err(BusinessError::business_rule(
            INSTALLMENTS_ACCOUNTS_KEY,
            args![],
        ));
    }
    Ok(())
}

/// Se `sent` são as parcelas `kept`, seguidas ou não de novas depois da última, uma a uma, até o máximo. Uma compra num
/// cartão não recebe parcela nova: as suas são as que o cartão cobra.
fn follows(stored: &Transaction, kept: &[i32], sent: &BTreeSet<i32>) -> bool {
    if !kept.iter().all(|number| sent.contains(number)) {
        return false;
    }
    let added: Vec<i32> = sent
        .iter()
        .copied()
        .filter(|number| !kept.contains(number))
        .collect();
    if added.is_empty() {
        return true;
    }
    let last = kept.last().copied().unwrap_or(0);
    !installments::on_credit(stored)
        && sent
            .last()
            .is_some_and(|&number| number <= INSTALLMENTS_MAX)
        && added
            .iter()
            .zip(1..)
            .all(|(&number, offset)| number == last + offset)
}

/// Um cabeçalho novo com o que `stored` guarda (id, nome, data da compra, parcelas), ainda sem pernas.
fn copy(
    stored: &Transaction,
    description: Option<String>,
    annotation: Option<String>,
    realized: bool,
) -> Transaction {
    let mut transaction =
        Transaction::new(stored.id.clone(), description, annotation, stored.posted_on);
    transaction.name.clone_from(&stored.name);
    transaction.installments = stored.installments;
    transaction.realized = realized;
    transaction
}

/// Os textos cabem nas colunas que os guardam.
fn text(
    description: Option<&str>,
    name: Option<&str>,
    annotation: Option<&str>,
) -> AccountingResult<()> {
    let long = |text: Option<&str>, max: usize| text.is_some_and(|text| text.chars().count() > max);
    if long(description, DESCRIPTION_MAX) {
        return Err(BusinessError::validation(
            DESCRIPTION_LONG_KEY,
            args![DESCRIPTION_MAX as i64],
        ));
    }
    if long(name, DESCRIPTION_MAX) {
        return Err(BusinessError::validation(
            NAME_LONG_KEY,
            args![DESCRIPTION_MAX as i64],
        ));
    }
    if long(annotation, ANNOTATION_MAX) {
        return Err(BusinessError::validation(
            ANNOTATION_LONG_KEY,
            args![ANNOTATION_MAX as i64],
        ));
    }
    Ok(())
}

/// O plano cabe nas colunas e guarda de uma parcela que tem; a compra, exatamente duas pernas, da origem e para o
/// destino, válidas como quaisquer [`check_splits`], com ao menos um centavo por parcela guardada.
fn planned(plan: InstallmentPlan, splits: &[TransactionSplit]) -> AccountingResult<()> {
    if plan.total < 2 || plan.total > INSTALLMENTS_MAX {
        return Err(BusinessError::validation(
            INSTALLMENTS_RANGE_KEY,
            args![INSTALLMENTS_MAX],
        ));
    }
    if plan.first < 1 || plan.first > plan.total {
        return Err(BusinessError::validation(
            INSTALLMENTS_FIRST_KEY,
            args![plan.total],
        ));
    }
    if !is_purchase(splits) {
        return Err(splits_refused());
    }
    check_splits(splits)?;
    let count = i64::from(plan.total - plan.first + 1);
    if ends(splits).0.amount < MonetaryAmount::cents(count) {
        return Err(BusinessError::business_rule(
            INSTALLMENTS_TOO_SMALL_KEY,
            args![count],
        ));
    }
    Ok(())
}

/// Se são as pernas de uma compra: duas, sem parcela, uma saindo e uma entrando.
fn is_purchase(splits: &[TransactionSplit]) -> bool {
    splits.len() == 2
        && splits.iter().all(|split| split.installment.is_none())
        && splits[0].nature != splits[1].nature
}

/// A perna de que o dinheiro sai e aquela em que entra, de uma compra ([`is_purchase`]).
fn ends(splits: &[TransactionSplit]) -> (&TransactionSplit, &TransactionSplit) {
    let find = |nature| {
        splits
            .iter()
            .find(|split| split.nature == nature)
            .unwrap_or(&splits[0])
    };
    (
        find(TransactionNature::Outgoing),
        find(TransactionNature::Incoming),
    )
}

fn check_splits(splits: &[TransactionSplit]) -> AccountingResult<()> {
    if splits.iter().any(|split| !split.amount.is_positive()) {
        return Err(BusinessError::business_rule(NOT_POSITIVE_KEY, args![]));
    }
    if splits.iter().any(|split| split.amount > amount_max()) {
        return Err(too_large());
    }
    for (leg, split) in splits.iter().enumerate() {
        if split
            .memo
            .as_ref()
            .is_some_and(|memo| memo.chars().count() < ITEM_MIN)
        {
            return Err(BusinessError::business_rule(
                MEMO_SHORT_KEY,
                args![i64::try_from(leg).unwrap_or(i64::MAX), ITEM_MIN as i64],
            ));
        }
    }
    if splits.len() < SPLITS_MIN {
        return Err(BusinessError::business_rule(SPLITS_MIN_KEY, args![]));
    }
    let opposed = splits.iter().any(|split| {
        splits
            .iter()
            .any(|other| other.account == split.account && other.nature != split.nature)
    });
    if opposed {
        return Err(BusinessError::business_rule(ACCOUNT_REPEATED_KEY, args![]));
    }
    balance(splits.iter())
}

/// Ao menos uma perna numa conta de balanço, e o que entra igual ao que sai.
fn balance<'a>(splits: impl Iterator<Item = &'a TransactionSplit>) -> AccountingResult<()> {
    let splits: Vec<&TransactionSplit> = splits.collect();
    if !splits
        .iter()
        .any(|split| split.account.accounting().balance_sheet)
    {
        return Err(BusinessError::business_rule(INVOLVE_KEY, args![]));
    }
    let sum = |nature| {
        splits
            .iter()
            .filter(|split| split.nature == nature)
            .fold(MonetaryAmount::ZERO, |sum, split| sum + split.amount)
    };
    if sum(TransactionNature::Incoming) == sum(TransactionNature::Outgoing) {
        Ok(())
    } else {
        Err(BusinessError::business_rule(BALANCE_KEY, args![]))
    }
}

fn too_large() -> BusinessError {
    BusinessError::business_rule(TOO_LARGE_KEY, args![amount_max().plain()])
}

fn splits_refused() -> BusinessError {
    BusinessError::business_rule(INSTALLMENTS_SPLITS_KEY, args![])
}

fn blank_to_none(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}
