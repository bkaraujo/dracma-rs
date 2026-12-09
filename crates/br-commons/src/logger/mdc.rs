//! Contexto de diagnóstico por thread (`br.commons.logger.MDC`).

use std::cell::RefCell;

thread_local! {
    static CONTEXT: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

/// Define `key`; uma chave repetida troca o valor e mantém a posição.
pub fn push(key: &str, value: &str) {
    CONTEXT.with_borrow_mut(|entries| {
        match entries.iter_mut().find(|(existing, _)| existing == key) {
            Some(entry) => entry.1 = value.to_owned(),
            None => entries.push((key.to_owned(), value.to_owned())),
        }
    });
}

/// O valor de `key`.
pub fn get(key: &str) -> Option<String> {
    CONTEXT.with_borrow(|entries| {
        entries
            .iter()
            .find(|(existing, _)| existing == key)
            .map(|(_, value)| value.clone())
    })
}

/// Remove `key`; inexistente não é erro.
pub fn pop(key: &str) {
    CONTEXT.with_borrow_mut(|entries| entries.retain(|(existing, _)| existing != key));
}

/// `[a=1, b=2]`, na ordem de entrada; vazio sem entradas.
pub fn prefix() -> String {
    CONTEXT.with_borrow(|entries| {
        if entries.is_empty() {
            return String::new();
        }
        let body = entries
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("[{body}]")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Cada teste roda em sua própria thread, então o contexto não vaza entre eles.

    #[test]
    fn prefix_is_empty_by_default() {
        assert_eq!(prefix(), "");
    }

    #[test]
    fn single_entry() {
        push("requestId", "abc-123");
        assert_eq!(prefix(), "[requestId=abc-123]");
        assert_eq!(get("requestId").as_deref(), Some("abc-123"));
    }

    #[test]
    fn multiple_entries_keep_order() {
        push("a", "1");
        push("b", "2");
        assert_eq!(prefix(), "[a=1, b=2]");
    }

    #[test]
    fn pop_removes_and_ignores_missing() {
        push("key", "value");
        pop("key");
        assert_eq!(prefix(), "");
        pop("nonExistent");
    }

    #[test]
    fn push_overwrites_the_same_key() {
        push("key", "first");
        push("key", "second");
        assert_eq!(prefix(), "[key=second]");
    }
}
