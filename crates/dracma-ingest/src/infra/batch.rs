//! Os lotes em memória (`MemoryImportBatchRepository`), cada um esquecido [`BATCH_KEPT_MINUTES`] minutos depois da última
//! escrita; os vencidos saem a cada escrita.

use crate::domain::{BATCH_KEPT_MINUTES, ImportBatchRepository, ImportReview};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// O relógio dos lotes.
pub type Clock = Arc<dyn Fn() -> Instant + Send + Sync>;

/// Os lotes em memória.
pub struct MemoryImportBatchRepository {
    clock: Clock,
    kept: Mutex<HashMap<String, (ImportReview, Instant)>>,
}

impl Default for MemoryImportBatchRepository {
    fn default() -> Self {
        Self::new(Arc::new(Instant::now))
    }
}

impl MemoryImportBatchRepository {
    /// Sobre `clock`.
    pub fn new(clock: Clock) -> Self {
        Self {
            clock,
            kept: Mutex::new(HashMap::new()),
        }
    }

    fn expired(written: Instant, now: Instant) -> bool {
        now.saturating_duration_since(written) > Duration::from_secs(BATCH_KEPT_MINUTES * 60)
    }
}

impl ImportBatchRepository for MemoryImportBatchRepository {
    fn keep(&self, review: &ImportReview) {
        let now = (self.clock)();
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|_, (_, written)| !Self::expired(*written, now));
        kept.insert(review.batch.clone(), (review.clone(), now));
    }

    fn find(&self, batch: &str) -> Option<ImportReview> {
        let now = (self.clock)();
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.get(batch)
            .filter(|(_, written)| !Self::expired(*written, now))
            .map(|(review, _)| review.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DocumentKind, Issuer, ParsedDocument};
    use br_commons::chrono::Date;
    use dracma_accounting::domain::{Account, AccountNature, AccountType};

    fn review() -> ImportReview {
        let kind = AccountType {
            code: "BANK".to_owned(),
            nature: AccountNature {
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
        };
        let day = Date::new(2026, 10, 1).unwrap();
        ImportReview {
            batch: br_commons::strings::uuid(),
            document: ParsedDocument {
                issuer: Issuer::Flash,
                kind: DocumentKind::Statement,
                account: None,
                from: day,
                to: day,
                declared: Some(br_commons::money::MonetaryAmount::ZERO),
                lines: Vec::new(),
            },
            account: Account::new(br_commons::strings::uuid(), "Banco", kind, None),
            lines: Vec::new(),
        }
    }

    #[test]
    fn a_batch_is_kept_for_a_while_and_then_forgotten() {
        let start = Instant::now();
        let offset = Arc::new(Mutex::new(Duration::ZERO));
        let clock: Clock = {
            let offset = Arc::clone(&offset);
            Arc::new(move || start + *offset.lock().unwrap())
        };
        let batches = MemoryImportBatchRepository::new(clock);
        let first = review();
        batches.keep(&first);
        assert_eq!(batches.find(&first.batch).unwrap().batch, first.batch);
        assert!(
            batches.find(&br_commons::strings::uuid()).is_none(),
            "never read"
        );
        *offset.lock().unwrap() = Duration::from_secs((BATCH_KEPT_MINUTES + 1) * 60);
        assert!(batches.find(&first.batch).is_none(), "expired");
        let second = review();
        batches.keep(&second);
        assert!(batches.find(&second.batch).is_some());
        assert!(
            batches.find(&first.batch).is_none(),
            "gone for good on the next write"
        );
        assert!(batches.kept.lock().unwrap().len() == 1);
    }
}
