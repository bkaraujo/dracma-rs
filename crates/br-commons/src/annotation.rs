//! Entidade com identidade (`br.commons.annotation.Entity`): igualdade, ordem e hash vêm só da identidade.

use std::cmp::Ordering;

/// Nome e descrição, os campos comuns de uma entidade.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    /// Nome.
    pub name: String,
    /// Descrição.
    pub description: String,
}

/// Algo identificado por [`Entity::identity`] (UUID em texto, ver [`crate::strings::uuid`]).
pub trait Entity {
    /// A identidade.
    fn identity(&self) -> &str;

    /// Nome e descrição.
    fn details(&self) -> &Details;

    /// Nome.
    fn name(&self) -> &str {
        &self.details().name
    }

    /// Descrição.
    fn description(&self) -> &str {
        &self.details().description
    }
}

/// Ordem por identidade (`compareTo`).
pub fn compare(a: &impl Entity, b: &impl Entity) -> Ordering {
    a.identity().cmp(b.identity())
}

/// Igualdade por identidade (`equals`).
pub fn same(a: &impl Entity, b: &impl Entity) -> bool {
    a.identity() == b.identity()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Thing(String, Details);

    impl Entity for Thing {
        fn identity(&self) -> &str {
            &self.0
        }
        fn details(&self) -> &Details {
            &self.1
        }
    }

    #[test]
    fn identity_decides_equality_and_order() {
        let a = Thing("a".into(), Details::default());
        let b = Thing(
            "b".into(),
            Details {
                name: "n".into(),
                description: "d".into(),
            },
        );
        let a2 = Thing(
            "a".into(),
            Details {
                name: "other".into(),
                ..Details::default()
            },
        );
        assert!(same(&a, &a2) && !same(&a, &b));
        assert_eq!(compare(&a, &b), Ordering::Less);
        assert_eq!((b.name(), b.description()), ("n", "d"));
        assert_eq!(a.name(), "");
    }
}
