//! Modelo, regras e portas de repositório.

mod group;
mod item;
mod link;
mod project;
mod usage;

pub use group::{ProjectGroup, ProjectGroupRepository};
pub use item::{ProjectItem, ProjectItemRepository};
pub use link::{ItemLink, NO_EXPENSE_KEY, entry_item};
pub use project::{Project, ProjectRepository};
pub use usage::{AccountNet, ItemUse, ProjectItemEntry, ProjectUsageRepository};

use br_commons::business::BusinessError;

/// O resultado de toda operação do contexto: erro de domínio ou de infraestrutura como valor.
pub type ProjectResult<T> = Result<T, BusinessError>;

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

#[cfg(test)]
mod tests {
    use super::uuid;

    #[test]
    fn an_id_is_its_canonical_text() {
        assert_eq!(
            uuid("661202AE-b3e3-40cd-b458-fd21b872cb81").as_deref(),
            Some("661202ae-b3e3-40cd-b458-fd21b872cb81")
        );
        assert_eq!(uuid("not-an-id"), None);
        assert_eq!(uuid(""), None);
        assert_eq!(uuid("661202aeb-3e3-40cd-b458-fd21b872cb81"), None);
    }
}
