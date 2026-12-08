//! Par `nome`/`valor` de texto.

/// Par `nome`/`valor` (`br.commons.Tuple`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tuple {
    /// O nome.
    pub name: String,
    /// O valor.
    pub value: String,
}

impl Tuple {
    /// O par `name`/`value`.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tuple;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn hash(tuple: &Tuple) -> u64 {
        let mut hasher = DefaultHasher::new();
        tuple.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn stores_name_and_value() {
        let tuple = Tuple::new("key", "val");
        assert_eq!(tuple.name, "key");
        assert_eq!(tuple.value, "val");
    }

    #[test]
    fn equality_and_hash_follow_the_fields() {
        assert_eq!(Tuple::new("k", "v"), Tuple::new("k", "v"));
        assert_ne!(Tuple::new("k1", "v"), Tuple::new("k2", "v"));
        assert_ne!(Tuple::new("k", "v1"), Tuple::new("k", "v2"));
        assert_eq!(hash(&Tuple::new("k", "v")), hash(&Tuple::new("k", "v")));
    }

    #[test]
    fn debug_shows_the_fields_and_clone_is_equal() {
        let tuple = Tuple::new("myKey", "myVal");
        let text = format!("{tuple:?}");
        assert!(text.contains("myKey") && text.contains("myVal"));
        assert_eq!(tuple.clone(), tuple);
    }
}
