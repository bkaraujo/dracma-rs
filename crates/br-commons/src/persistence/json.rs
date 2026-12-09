//! `Storage` em arquivos JSON (`persistence.json.LocalFileStorage`): um objeto por arquivo, um campo por chave, lidos e
//! escritos pelo codec próprio de [`crate::lang::json`].
//!
//! `write` e `delete` leem o arquivo todo, alteram o campo e regravam: serializados por um lock por arquivo
//! (compartilhado por todas as instâncias do processo) e publicados por `*.tmp` + `rename`, de modo que escritores
//! concorrentes não perdem campos e uma queda nunca deixa meio arquivo. Outro processo escrevendo o mesmo arquivo
//! ainda corre.

use super::Storage;
use crate::lang::json;
use crate::locale::{ErrorKey, Errors, Value};
use crate::platform;
use crate::serializer::node::{Map, Node};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// Um lock por arquivo, compartilhado por todas as instâncias: dois armazenamentos sobre a mesma raiz não se intercalam.
static LOCKS: Mutex<Option<HashMap<PathBuf, Arc<Mutex<()>>>>> = Mutex::new(None);

fn lock_for(path: &Path) -> Arc<Mutex<()>> {
    let mut locks = LOCKS.lock().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(
        locks
            .get_or_insert_with(HashMap::new)
            .entry(path.to_path_buf())
            .or_default(),
    )
}

fn message(key: ErrorKey, args: &[&str]) -> String {
    let args: Vec<Value> = args
        .iter()
        .map(|arg| Value::Str((*arg).to_owned()))
        .collect();
    Errors::message(key, &args).value().to_owned()
}

/// Remove `.` e resolve `..` sem tocar o disco.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Arquivos JSON sob uma raiz.
pub struct LocalFileStorage {
    root: PathBuf,
}

impl LocalFileStorage {
    /// A raiz é `path` (relativo ao diretório onde o processo iniciou, ou absoluto).
    pub fn new(path: impl AsRef<Path>) -> Self {
        let base = platform::file_system()
            .map(|fs| fs.start_dir())
            .unwrap_or_default();
        let root = normalize(&base.join(path));
        crate::info!("datafiles: {}", root.display());
        Self { root }
    }

    /// O arquivo sob a raiz, ou erro se o nome sai dela (`..`, caminho absoluto): `file` pode vir de uma requisição.
    fn resolve(&self, file: &str) -> Result<PathBuf, String> {
        if file.contains('\0') {
            return Err(message(ErrorKey::InvalidFileName, &[file]));
        }
        let path = normalize(&self.root.join(file));
        if path.starts_with(&self.root) && path != self.root {
            Ok(path)
        } else {
            Err(message(ErrorKey::FileOutsideStorage, &[file]))
        }
    }

    /// O objeto do arquivo; vazio se não existe.
    fn load(path: &Path) -> Result<Map, String> {
        if !path.exists() {
            return Ok(Map::new());
        }
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        match json::tree(&text).map_err(|error| error.to_string())? {
            Some(Node::Map(map)) => Ok(map),
            _ => Err("not a JSON object".to_owned()),
        }
    }

    fn publish(path: &Path, map: Map) -> Result<(), String> {
        let text = json::pretty(&Node::Map(map)).map_err(|error| error.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut temporary = path.as_os_str().to_owned();
        temporary.push(".tmp");
        let temporary = PathBuf::from(temporary);
        std::fs::write(&temporary, text).map_err(|error| error.to_string())?;
        std::fs::rename(&temporary, path).map_err(|error| {
            let _ = std::fs::remove_file(&temporary);
            error.to_string()
        })
    }
}

impl Storage for LocalFileStorage {
    fn read(&self, file: &str, key: &str) -> Result<Option<Vec<u8>>, String> {
        let path = self.resolve(file)?;
        let failed = |cause: String| message(ErrorKey::FieldReadFailed, &[key, file, &cause]);
        let map = Self::load(&path).map_err(failed)?;
        match map.get(key) {
            None | Some(Node::Null) => Ok(None),
            Some(node) => json::write(node)
                .map(|text| Some(text.into_bytes()))
                .map_err(|error| failed(error.to_string())),
        }
    }

    fn write(&self, file: &str, key: &str, content: &[u8]) -> Result<(), String> {
        let path = self.resolve(file)?;
        let failed = |cause: String| message(ErrorKey::FieldWriteFailed, &[key, file, &cause]);
        let value = std::str::from_utf8(content)
            .map_err(|error| failed(error.to_string()))
            .and_then(|text| json::tree(text).map_err(|error| failed(error.to_string())))?
            .unwrap_or(Node::Null);
        let lock = lock_for(&path);
        let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut map = Self::load(&path).map_err(failed)?;
        map.insert(key, value);
        Self::publish(&path, map).map_err(failed)
    }

    fn delete(&self, file: &str, key: &str) -> Result<(), String> {
        let path = self.resolve(file)?;
        let failed = |cause: String| message(ErrorKey::FieldDeleteFailed, &[key, file, &cause]);
        let lock = lock_for(&path);
        let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
        if !path.exists() {
            return Ok(());
        }
        let map = Self::load(&path).map_err(failed)?;
        if !map.contains_key(key) {
            return Ok(());
        }
        let kept: Map = map
            .iter()
            .filter(|(name, _)| *name != key)
            .map(|(name, node)| (name, node.clone()))
            .collect();
        Self::publish(&path, kept).map_err(failed)
    }

    fn keys(&self, file: &str) -> Result<Vec<String>, String> {
        let path = self.resolve(file)?;
        let map = Self::load(&path)
            .map_err(|cause| message(ErrorKey::FileReadFailed, &[file, &cause]))?;
        Ok(map.keys().map(str::to_owned).collect())
    }

    fn exists(&self, file: &str) -> bool {
        self.resolve(file).is_ok_and(|path| path.exists())
    }

    fn list_files(
        &self,
        prefix: Option<&str>,
        suffix: Option<&str>,
    ) -> Result<Vec<String>, String> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        let failed = |_| {
            message(
                ErrorKey::ListFilesFailed,
                &[&self.root.display().to_string()],
            )
        };
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&self.root).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if prefix.is_none_or(|prefix| name.starts_with(prefix))
                && suffix.is_none_or(|suffix| name.ends_with(suffix))
            {
                names.push(name);
            }
        }
        Ok(names)
    }
}

/// Contrato de repositório de entidades por identificador (`persistence.json.Repository`); a biblioteca não o implementa.
pub trait Repository<T, Id> {
    /// Todas as entidades.
    fn find_all(&self) -> Vec<T>;

    /// A entidade de `id`.
    fn find_by_id(&self, id: &Id) -> Option<T>;

    /// Insere ou atualiza.
    fn save(&self, entity: T) -> T;

    /// Remove `id`.
    fn delete_by_id(&self, id: &Id);

    /// Esquece o que estiver em cache.
    fn clear_cache(&self);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::temp::TempDir;
    use std::sync::Barrier;

    fn text(bytes: Option<Vec<u8>>) -> String {
        String::from_utf8(bytes.unwrap()).unwrap()
    }

    /// Escritas concorrentes no mesmo arquivo perdiam campos.
    #[test]
    fn concurrent_writes_to_the_same_file_keep_every_key() {
        let dir = TempDir::new();
        let first = LocalFileStorage::new(&*dir);
        let second = LocalFileStorage::new(&*dir); // os locks são compartilhados entre instâncias
        let start = Barrier::new(16);
        std::thread::scope(|scope| {
            for i in 0..16 {
                let storage = if i % 2 == 0 { &first } else { &second };
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    storage
                        .write(
                            "data.json",
                            &format!("k{i}"),
                            format!("\"k{i}\"").as_bytes(),
                        )
                        .unwrap();
                });
            }
        });
        for i in 0..16 {
            assert_eq!(
                text(first.read("data.json", &format!("k{i}")).unwrap()),
                format!("\"k{i}\"")
            );
        }
        assert!(
            !dir.join("data.json.tmp").exists(),
            "o temporário foi movido"
        );
    }

    /// `..` ou caminho absoluto saíam da raiz.
    #[test]
    fn names_outside_the_root_are_refused() {
        let dir = TempDir::new();
        let root = dir.join("root");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(dir.join("secret.json"), "{\"k\":\"secret\"}").unwrap();
        let storage = LocalFileStorage::new(&root);

        assert!(storage.read("../secret.json", "k").is_err());
        assert!(
            storage
                .read(&dir.join("secret.json").display().to_string(), "k")
                .is_err()
        );
        assert!(storage.write("../evil.json", "k", b"1").is_err());
        assert!(!dir.join("evil.json").exists());
        assert!(!storage.exists("../secret.json"));

        storage.write("sub/../ok.json", "k", b"1").unwrap();
        assert_eq!(text(storage.read("ok.json", "k").unwrap()), "1");
    }

    #[test]
    fn delete_removes_the_field_and_keys_list_the_rest() {
        let dir = TempDir::new();
        let storage = LocalFileStorage::new(&*dir);
        storage.write("data.json", "a", b"1").unwrap();
        storage.write("data.json", "b", b"{\"x\":[1,2]}").unwrap();

        storage.delete("data.json", "a").unwrap();
        assert_eq!(storage.read("data.json", "a"), Ok(None));
        assert_eq!(storage.keys("data.json"), Ok(vec!["b".to_owned()]));
        assert_eq!(
            text(storage.read("data.json", "b").unwrap()),
            "{\"x\":[1,2]}"
        );
        assert_eq!(storage.delete("data.json", "missing"), Ok(()));
        assert_eq!(storage.delete("other.json", "a"), Ok(()));
        assert!(
            !dir.join("other.json").exists(),
            "nada a remover não grava nada"
        );
        assert_eq!(storage.keys("other.json"), Ok(Vec::new()));
        assert!(storage.delete("../evil.json", "a").is_err());
        assert!(storage.keys("../evil.json").is_err());
        assert!(storage.write("data.json", "bad", b"{not json").is_err());
        assert_eq!(
            storage.list_files(Some("data"), Some(".json")),
            Ok(vec!["data.json".to_owned()])
        );
    }
}
