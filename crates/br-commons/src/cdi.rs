//! Registro de singletons por tipo (`br.commons.cdi.Context`).
//!
//! Sem reflexão, `Meta.instance(type)` vira [`Default`]. Leitura e escrita passam por um `RwLock`; [`try_get_with`]
//! (obter ou criar) cria uma vez só, sob a trava de escrita.

use crate::business::BusinessError;
use crate::locale::{ErrorKey, Errors, Value};
use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

type Registry = HashMap<TypeId, Arc<dyn Any + Send + Sync>>;

static REGISTRY: LazyLock<RwLock<Registry>> = LazyLock::new(RwLock::default);

fn downcast<T: Any + Send + Sync>(instance: Arc<dyn Any + Send + Sync>) -> Option<Arc<T>> {
    instance.downcast::<T>().ok()
}

/// A instância registrada de `T`; falha se não houver.
pub fn get<T: Any + Send + Sync>() -> Result<Arc<T>, BusinessError> {
    let found = REGISTRY
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&TypeId::of::<T>())
        .cloned();
    found.and_then(downcast::<T>).ok_or_else(|| {
        let text = Errors::message(
            ErrorKey::NoInstanceRegistered,
            &[Value::Str(type_name::<T>().to_owned())],
        );
        BusinessError::Infrastructure(text.value().to_owned())
    })
}

/// Registra o que `supplier` cria; o `supplier` roda fora da trava (pode ser lento ou usar o contexto).
pub fn set_with<T: Any + Send + Sync>(supplier: impl FnOnce() -> T) {
    let created: Arc<dyn Any + Send + Sync> = Arc::new(supplier());
    crate::debug!("Registering {}", type_name::<T>());
    REGISTRY
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(TypeId::of::<T>(), created);
}

/// Registra `T::default()`.
pub fn set<T: Any + Send + Sync + Default>() {
    set_with(T::default);
}

/// Remove `T`.
pub fn remove<T: Any>() {
    crate::debug!("Removing {}", type_name::<T>());
    REGISTRY
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&TypeId::of::<T>());
}

/// Esvazia o registro.
pub fn clear() {
    crate::debug!("Clearing registry");
    REGISTRY
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
}

/// Obtém `T`, criando com `supplier` se faltar; cria uma única vez.
pub fn try_get_with<T: Any + Send + Sync>(supplier: impl FnOnce() -> T) -> Arc<T> {
    let mut registry = REGISTRY.write().unwrap_or_else(PoisonError::into_inner);
    if let Some(existing) = registry
        .get(&TypeId::of::<T>())
        .cloned()
        .and_then(downcast::<T>)
    {
        return existing;
    }
    crate::verbose!("Registering {}", type_name::<T>());
    let created = Arc::new(supplier());
    registry.insert(TypeId::of::<T>(), created.clone());
    created
}

/// Obtém `T`, criando `T::default()` se faltar.
pub fn try_get<T: Any + Send + Sync + Default>() -> Arc<T> {
    try_get_with(T::default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Service(u32);
    struct Other;
    struct Unregistered;

    #[test]
    fn registers_reads_and_removes_by_type() {
        assert!(get::<Unregistered>().is_err());
        set_with(|| Service(7));
        assert_eq!(get::<Service>().map(|s| s.0), Ok(7));
        remove::<Service>();
        assert!(get::<Service>().is_err());
    }

    #[test]
    fn try_get_creates_once() {
        let first = try_get_with(|| Other);
        let second = try_get_with(|| Other);
        assert!(Arc::ptr_eq(&first, &second));
        remove::<Other>();
    }
}
