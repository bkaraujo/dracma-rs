//! A confirmação de um lote (`ImportConfirmUseCaseImpl` do Java), sobre os lançamentos: cada linha na sua vez, numa
//! transação de banco que esta camada abre e que os contextos (lançamentos, projetos, regras) compartilham: a primeira
//! recusada desfaz todas as gravadas antes. Uma linha é um lançamento de duas pernas, a conta e a categoria, que move na
//! conta o que a linha diz, com o nome do banco, para ser achada de novo como já importada; um crédito que devolve uma
//! compra é o estorno dela ([`Entries::reverse`]): os estornos e reembolsos que ela tem, e este.

use super::super::entry::projects::{Entries, ItemLink};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::app::{
    ItemRefund, TransactionCreateSpec, TransactionReverseSpec, Transactions, in_transaction,
};
use dracma_accounting::domain::{Account, Transaction, TransactionNature, TransactionSplit};
use dracma_ingest::app::{
    BATCH_GONE_KEY, CONFIRM_CATEGORY_KEY, CategoryRuleUseCase, ImportConfirmation, ImportConfirmed,
    ImportEntry, ImportRefused, ImportUseCase, LINE_GONE_KEY, NONE_KEY, NOT_NEW_KEY,
    TARGET_GONE_KEY, effect,
};
use dracma_ingest::domain::{ImportReview, ImportTarget, LineStatus, ReviewLine};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// A confirmação sobre os lançamentos.
#[derive(Clone)]
pub struct EntryImportConfirmation {
    imports: ImportUseCase,
    entries: Entries,
    rules: CategoryRuleUseCase,
    transactions: Arc<dyn Transactions>,
}

impl EntryImportConfirmation {
    /// Sobre a importação, os lançamentos, as regras e a porta de transação.
    pub fn new(
        imports: ImportUseCase,
        entries: Entries,
        rules: CategoryRuleUseCase,
        transactions: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            imports,
            entries,
            rules,
            transactions,
        }
    }

    /// Grava a linha de `entry`.
    fn write(&self, review: &ImportReview, entry: &ImportEntry) -> Result<(), BusinessError> {
        let Some(line) = review.lines.get(entry.line) else {
            return Err(BusinessError::not_found(LINE_GONE_KEY, args![]));
        };
        if line.status != LineStatus::New {
            return Err(BusinessError::business_rule(NOT_NEW_KEY, args![]));
        }
        if let Some(reverses) = &entry.reverses {
            let gone = || BusinessError::not_found(TARGET_GONE_KEY, args![]);
            let target = line
                .targets
                .iter()
                .find(|target| target.key() == *reverses)
                .ok_or_else(gone)?;
            let credit = effect(&review.account, line.line.amount);
            // a compra como gravada agora: outra linha do lote pode já ter devolvido parte dela
            let purchase = self
                .entries
                .transactions
                .find(&target.purchase.id)?
                .ok_or_else(gone)?;
            return self
                .entries
                .reverse(reversal(purchase, target, credit, line.line.date))
                .map(drop);
        }
        let Some(category) = &entry.category else {
            return Err(BusinessError::validation(CONFIRM_CATEGORY_KEY, args![]));
        };
        self.created(&review.account, line, category, entry)
    }

    fn created(
        &self,
        account: &Account,
        line: &ReviewLine,
        category: &Account,
        entry: &ImportEntry,
    ) -> Result<(), BusinessError> {
        let parsed = &line.line;
        // a perna da conta move o que a linha diz; a da categoria, ao contrário
        let moved = effect(account, parsed.amount);
        let (own_nature, other_nature) = if moved.is_positive() {
            (TransactionNature::Incoming, TransactionNature::Outgoing)
        } else {
            (TransactionNature::Outgoing, TransactionNature::Incoming)
        };
        let own = TransactionSplit::new(account.clone(), own_nature, moved.abs());
        let other = TransactionSplit::new(category.clone(), other_nature, moved.abs());
        let description = if entry.description.trim().is_empty() {
            parsed.name.clone()
        } else {
            entry.description.trim().to_owned()
        };
        let links: HashMap<String, ItemLink> = entry
            .item
            .iter()
            .map(|(project, item)| {
                (
                    other.id.clone(),
                    ItemLink {
                        project: project.clone(),
                        item: Some(item.clone()),
                        fresh: false,
                    },
                )
            })
            .collect();
        let mut spec = TransactionCreateSpec::new(&description, parsed.date, vec![own, other]);
        spec.name = Some(parsed.name.clone());
        self.entries.create(spec, &links)?;
        self.rules.used(&parsed.name, category)
    }
}

impl ImportConfirmation for EntryImportConfirmation {
    fn confirm(
        &self,
        batch: &str,
        entries: &[ImportEntry],
    ) -> Result<ImportConfirmed, ImportRefused> {
        let whole = |error| ImportRefused { line: None, error };
        let review = self
            .imports
            .review(batch)
            .map_err(|_| whole(BusinessError::not_found(BATCH_GONE_KEY, args![])))?;
        if entries.is_empty() {
            return Err(whole(BusinessError::validation(NONE_KEY, args![])));
        }
        let failed: Cell<Option<usize>> = Cell::new(None);
        in_transaction(self.transactions.as_ref(), || {
            for entry in entries {
                self.write(&review, entry)
                    .inspect_err(|_| failed.set(Some(entry.line)))?;
            }
            Ok(())
        })
        .map_err(|error| ImportRefused {
            line: failed.get(),
            error,
        })?;
        // gravado: o lote de novo, as suas linhas agora já importadas; a conta sumida desde então, a revisão como estava
        let again = self
            .imports
            .review_for(&review.batch, &review.account)
            .unwrap_or_else(|_| review.clone());
        Ok(ImportConfirmed {
            written: entries.len(),
            review: again,
        })
    }
}

/// Os estornos que `purchase`, como gravada, tem depois deste: os que tem, e a parcela de `target`, inteira, creditada em
/// `day`; ou um reembolso de `credit` do seu item.
fn reversal(
    purchase: Transaction,
    target: &ImportTarget,
    credit: MonetaryAmount,
    day: Date,
) -> TransactionReverseSpec {
    let mut days: BTreeMap<i32, Date> = BTreeMap::new();
    for leg in purchase
        .reversed_installments()
        .into_iter()
        .filter(|leg| leg.nature == TransactionNature::Outgoing)
    {
        days.insert(leg.number(), purchase.effective(leg));
    }
    let mut refunds: Vec<ItemRefund> = purchase
        .refunds()
        .into_iter()
        .filter(|leg| leg.nature == TransactionNature::Outgoing)
        .map(|leg| ItemRefund {
            item: leg.memo.clone().unwrap_or_default(),
            amount: leg.amount,
            day: purchase.effective(leg),
        })
        .collect();
    match &target.item {
        None => {
            days.insert(i32::try_from(target.installment).unwrap_or_default(), day);
        }
        Some(item) => refunds.push(ItemRefund {
            item: item.memo.clone().unwrap_or_default(),
            amount: credit,
            day,
        }),
    }
    TransactionReverseSpec {
        original: purchase,
        days,
        refunds,
    }
}
