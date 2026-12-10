//! Modelo, regras e portas de repositório.

mod document;
mod ledger;
mod name;
mod review;
mod rule;

pub use document::{
    DocumentKind, DocumentReader, Issuer, LAYOUT_KEY, PASSWORD_KEY, ParsedDocument, ParsedLine,
    UNREADABLE_KEY,
};
pub use ledger::{ImportLedgerRepository, PastLeg, PastTransaction};
pub use name::name_key;
pub use review::{
    BATCH_KEPT_MINUTES, DescriptionUse, ImportBatchRepository, ImportReview, ImportTarget,
    LineStatus, NameUse, ProposalSource, ReviewLine,
};
pub use rule::{CategoryRule, CategoryRuleRepository};

use br_commons::business::BusinessError;

/// O resultado de toda operação do contexto: erro de domínio ou de infraestrutura como valor.
pub type IngestResult<T> = Result<T, BusinessError>;

/// O id escrito em `text`, em minúsculas (como o Java o lê com `UUID.fromString`); `None` quando não é um id.
pub fn uuid(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let dashes = [8, 13, 18, 23];
    let valid = bytes.len() == 36
        && bytes.iter().enumerate().all(|(index, byte)| {
            if dashes.contains(&index) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        });
    valid.then(|| text.to_ascii_lowercase())
}
