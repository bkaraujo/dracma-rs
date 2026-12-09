//! Filtro hierárquico de nível por pacote (`br.commons.logger.LogFilter`).
//!
//! `a.b` vale para `a.b.C` e `a.b.c.D`; o mais específico vence; sem correspondência vale o nível global.
//! O separador é `.`; `::` de caminhos de módulo Rust também é aceito. Seguro entre threads.

use super::level::LogLevel;
use std::collections::{BTreeMap, HashMap};
use std::sync::{PoisonError, RwLock};

/// Nível efetivo por pacote ou classe.
#[derive(Debug)]
pub struct LogFilter {
    packages: RwLock<BTreeMap<String, LogLevel>>,
    cache: RwLock<HashMap<String, LogLevel>>,
    global: RwLock<LogLevel>,
}

fn normalize(name: &str) -> String {
    name.replace("::", ".")
}

impl LogFilter {
    /// Filtro sem pacotes, com `default` como nível global.
    pub fn new(default: LogLevel) -> Self {
        Self {
            packages: RwLock::new(BTreeMap::new()),
            cache: RwLock::new(HashMap::new()),
            global: RwLock::new(default),
        }
    }

    fn invalidate(&self) {
        self.cache
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// Define o nível global.
    pub fn set_level(&self, level: LogLevel) {
        *self.global.write().unwrap_or_else(PoisonError::into_inner) = level;
        self.invalidate();
    }

    /// O nível global.
    pub fn level(&self) -> LogLevel {
        *self.global.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Define o nível de um pacote (ou classe).
    pub fn set_package_level(&self, package: &str, level: LogLevel) {
        self.packages
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(normalize(package), level);
        self.invalidate();
    }

    /// Remove o nível de um pacote.
    pub fn remove_package_level(&self, package: &str) {
        self.packages
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&normalize(package));
        self.invalidate();
    }

    /// Remove todos os pacotes.
    pub fn clear_package_filters(&self) {
        self.packages
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        self.invalidate();
    }

    /// Se há algum pacote configurado.
    pub fn has_package_filters(&self) -> bool {
        !self
            .packages
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    }

    /// O nível configurado exatamente para `package`, se houver.
    pub fn package_level(&self, package: &str) -> Option<LogLevel> {
        self.packages
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&normalize(package))
            .copied()
    }

    /// Se alguma mensagem de `level` passaria em algum pacote configurado.
    pub fn any_package_reaches(&self, level: LogLevel) -> bool {
        self.packages
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .any(|&threshold| level.reaches(threshold))
    }

    /// O nível efetivo de `class`, do pacote mais específico ao global; memoizado por nome.
    pub fn effective_level(&self, class: &str) -> LogLevel {
        let name = normalize(class);
        if let Some(&cached) = self
            .cache
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&name)
        {
            return cached;
        }
        let effective = self.compute(&name);
        self.cache
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(name, effective);
        effective
    }

    fn compute(&self, name: &str) -> LogLevel {
        let packages = self.packages.read().unwrap_or_else(PoisonError::into_inner);
        let mut current = name;
        loop {
            if let Some(&level) = packages.get(current) {
                return level;
            }
            match current.rfind('.') {
                Some(dot) => current = &current[..dot],
                None => return self.level(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LogLevel::*;
    use super::*;

    fn filter() -> LogFilter {
        LogFilter::new(Info)
    }

    #[test]
    fn global_level() {
        let filter = filter();
        assert_eq!(filter.level(), Info);
        filter.set_level(Debug);
        assert_eq!(filter.level(), Debug);
    }

    #[test]
    fn has_package_filters_follows_set_and_clear() {
        let filter = filter();
        assert!(!filter.has_package_filters());
        filter.set_package_level("br.example", Debug);
        assert!(filter.has_package_filters());
        filter.clear_package_filters();
        assert!(!filter.has_package_filters());
    }

    #[test]
    fn package_level_configured_and_removed() {
        let filter = filter();
        assert_eq!(filter.package_level("br.missing"), None);
        filter.set_package_level("br.example", Warn);
        assert_eq!(filter.package_level("br.example"), Some(Warn));
        filter.remove_package_level("br.example");
        assert_eq!(filter.package_level("br.example"), None);
    }

    #[test]
    fn effective_level_hierarchy() {
        let filter = filter();
        filter.set_package_level("br.example", Debug);
        assert_eq!(filter.effective_level("br.example"), Debug);
        assert_eq!(filter.effective_level("br.example.sub.MyClass"), Debug);
        filter.set_package_level("br.example.sub", Error);
        assert_eq!(filter.effective_level("br.example.sub.MyClass"), Error);
        assert_eq!(filter.effective_level("br.example.other.MyClass"), Debug);
        assert_eq!(filter.effective_level("com.unrelated.Class"), Info);
    }

    #[test]
    fn exact_class_match() {
        let filter = filter();
        filter.set_package_level("br.example.MyClass", Fatal);
        assert_eq!(filter.effective_level("br.example.MyClass"), Fatal);
    }

    #[test]
    fn rust_module_paths_work_as_packages() {
        let filter = filter();
        filter.set_package_level("br_commons::cache", Debug);
        assert_eq!(filter.effective_level("br_commons.cache.store"), Debug);
        assert_eq!(filter.effective_level("br_commons::cache::store"), Debug);
    }

    #[test]
    fn cache_is_invalidated_on_every_change() {
        let filter = filter();
        filter.set_package_level("br.example", Debug);
        assert_eq!(filter.effective_level("br.example.Cls"), Debug);
        filter.set_level(Warn);
        assert_eq!(filter.effective_level("br.example.Cls"), Debug);
        filter.remove_package_level("br.example");
        assert_eq!(filter.effective_level("br.example.Cls"), Warn);
        filter.set_package_level("br.example", Trace);
        assert_eq!(filter.effective_level("br.example.Cls"), Trace);
    }

    #[test]
    fn any_package_reaches() {
        let filter = filter();
        assert!(!filter.any_package_reaches(Debug));
        filter.set_package_level("a", Debug);
        assert!(filter.any_package_reaches(Debug));
        filter.set_package_level("a", Warn);
        assert!(!filter.any_package_reaches(Debug));
    }
}
