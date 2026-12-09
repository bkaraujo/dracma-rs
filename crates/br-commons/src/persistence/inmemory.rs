//! `Storage` em memória (`persistence.inmemory.InMemoryStorage`), para testes.

use super::Storage;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

type Files = HashMap<String, HashMap<String, Vec<u8>>>;

/// Campos em memória; o último campo removido leva o arquivo junto.
#[derive(Default)]
pub struct InMemoryStorage {
    data: Mutex<Files>,
}

impl InMemoryStorage {
    /// Armazenamento vazio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Esquece tudo.
    pub fn clear(&self) {
        self.lock().clear();
    }

    fn lock(&self) -> MutexGuard<'_, Files> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Storage for InMemoryStorage {
    fn read(&self, file: &str, key: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(self
            .lock()
            .get(file)
            .and_then(|fields| fields.get(key))
            .cloned())
    }

    fn write(&self, file: &str, key: &str, content: &[u8]) -> Result<(), String> {
        self.lock()
            .entry(file.to_owned())
            .or_default()
            .insert(key.to_owned(), content.to_vec());
        Ok(())
    }

    fn delete(&self, file: &str, key: &str) -> Result<(), String> {
        let mut data = self.lock();
        if let Some(fields) = data.get_mut(file) {
            fields.remove(key);
            if fields.is_empty() {
                data.remove(file);
            }
        }
        Ok(())
    }

    fn keys(&self, file: &str) -> Result<Vec<String>, String> {
        Ok(self
            .lock()
            .get(file)
            .map(|fields| fields.keys().cloned().collect())
            .unwrap_or_default())
    }

    fn exists(&self, file: &str) -> bool {
        self.lock().contains_key(file)
    }

    fn list_files(
        &self,
        prefix: Option<&str>,
        suffix: Option<&str>,
    ) -> Result<Vec<String>, String> {
        Ok(self
            .lock()
            .keys()
            .filter(|name| prefix.is_none_or(|prefix| name.starts_with(prefix)))
            .filter(|name| suffix.is_none_or(|suffix| name.ends_with(suffix)))
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut names: Vec<String>) -> Vec<String> {
        names.sort();
        names
    }

    #[test]
    fn writes_reads_and_overwrites() {
        let storage = InMemoryStorage::new();
        assert_eq!(storage.read("nonexistent", "key"), Ok(None));
        storage.write("file1", "key1", b"old").unwrap();
        storage.write("file1", "key1", b"new").unwrap();
        storage.write("file1", "key2", b"b").unwrap();
        assert_eq!(storage.read("file1", "key1"), Ok(Some(b"new".to_vec())));
        assert_eq!(storage.read("file1", "missing"), Ok(None));
        assert_eq!(sorted(storage.keys("file1").unwrap()), ["key1", "key2"]);
        assert!(storage.exists("file1"));
        assert!(!storage.exists("nonexistent"));
        assert_eq!(storage.keys("nonexistent"), Ok(Vec::new()));
    }

    #[test]
    fn delete_removes_the_field_and_the_last_one_removes_the_file() {
        let storage = InMemoryStorage::new();
        storage.write("file1", "a", b"1").unwrap();
        storage.write("file1", "b", b"2").unwrap();
        storage.delete("file1", "a").unwrap();
        assert_eq!(storage.read("file1", "a"), Ok(None));
        assert_eq!(storage.keys("file1"), Ok(vec!["b".to_owned()]));
        storage.delete("file1", "b").unwrap();
        assert!(!storage.exists("file1"));
        assert_eq!(storage.delete("nonexistent", "k"), Ok(()));
    }

    #[test]
    fn lists_files_by_prefix_and_suffix_and_clears() {
        let storage = InMemoryStorage::new();
        assert_eq!(storage.list_files(None, None), Ok(Vec::new()));
        for name in ["report.json", "report.csv", "data.json"] {
            storage.write(name, "k", b"").unwrap();
        }
        let list = |prefix, suffix| sorted(storage.list_files(prefix, suffix).unwrap());
        assert_eq!(list(None, None).len(), 3);
        assert_eq!(list(Some("report"), None), ["report.csv", "report.json"]);
        assert_eq!(list(None, Some(".json")), ["data.json", "report.json"]);
        assert_eq!(list(Some("report"), Some(".json")), ["report.json"]);
        storage.clear();
        assert!(!storage.exists("report.json"));
        assert!(list(None, None).is_empty());
    }
}
