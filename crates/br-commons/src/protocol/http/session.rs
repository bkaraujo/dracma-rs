//! Atributos por requisição (`br.commons.protocol.http.HTTPSession`), com chave = id da requisição.

use super::message::REQUEST_ID;
use crate::locale::{ErrorKey, Errors};
use crate::logger::mdc;
use std::any::{Any, type_name};
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

static SESSIONS: LazyLock<Mutex<HashMap<String, Arc<SessionData>>>> = LazyLock::new(Mutex::default);

type Attribute = (Box<dyn Any + Send + Sync>, &'static str);

/// Os atributos de uma sessão.
#[derive(Default)]
pub struct SessionData {
    attributes: Mutex<HashMap<String, Attribute>>,
}

impl SessionData {
    /// Guarda `value` em `key`, trocando o anterior.
    pub fn set_attribute<T: Any + Send + Sync>(&self, key: &str, value: T) {
        self.attributes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), (Box::new(value), type_name::<T>()));
    }

    /// Uma cópia do atributo `key`.
    ///
    /// # Errors
    /// Atributo ausente ou de outro tipo.
    pub fn attribute<T: Any + Clone>(&self, key: &str) -> Result<T, String> {
        let attributes = self
            .attributes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some((value, actual)) = attributes.get(key) else {
            return Err(Errors::message(ErrorKey::NoSessionAttribute, &[key.into()])
                .value()
                .to_owned());
        };
        value.downcast_ref::<T>().cloned().ok_or_else(|| {
            Errors::message(
                ErrorKey::SessionAttributeType,
                &[key.into(), (*actual).into(), type_name::<T>().into()],
            )
            .value()
            .to_owned()
        })
    }
}

/// A sessão aberta de uma requisição; quem abre, fecha (ao sair de escopo).
pub struct HttpSession {
    request_id: String,
    data: Arc<SessionData>,
}

impl HttpSession {
    /// Abre a sessão de `request_id`, substituindo uma anterior com o mesmo id.
    pub fn open(request_id: &str) -> Self {
        let data = Arc::new(SessionData::default());
        SESSIONS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(request_id.to_owned(), Arc::clone(&data));
        Self {
            request_id: request_id.to_owned(),
            data,
        }
    }

    /// A sessão da requisição que a thread atende (id no MDC).
    ///
    /// # Errors
    /// Sem requisição em andamento ou sem sessão aberta para ela.
    pub fn current() -> Result<Arc<SessionData>, String> {
        let Some(request_id) = mdc::get(REQUEST_ID) else {
            return Err(Errors::message(ErrorKey::NoHttpRequest, &[])
                .value()
                .to_owned());
        };
        SESSIONS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&request_id)
            .cloned()
            .ok_or_else(|| {
                Errors::message(ErrorKey::NoHttpSession, &[request_id.as_str().into()])
                    .value()
                    .to_owned()
            })
    }

    /// Os dados, para comparar identidade com [`HttpSession::current`].
    pub fn data(&self) -> &Arc<SessionData> {
        &self.data
    }
}

impl Deref for HttpSession {
    type Target = SessionData;

    fn deref(&self) -> &SessionData {
        &self.data
    }
}

impl Drop for HttpSession {
    fn drop(&mut self) {
        let mut sessions = SESSIONS.lock().unwrap_or_else(PoisonError::into_inner);
        // Uma sessão velha não fecha a que reaproveitou o seu id.
        if sessions
            .get(&self.request_id)
            .is_some_and(|current| Arc::ptr_eq(current, &self.data))
        {
            sessions.remove(&self.request_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_finds_the_session_of_the_request_id_in_the_mdc_and_drop_removes_it() {
        mdc::push(REQUEST_ID, "req-1");
        {
            let session = HttpSession::open("req-1");
            assert!(Arc::ptr_eq(
                session.data(),
                &HttpSession::current().unwrap()
            ));
        }
        assert!(HttpSession::current().is_err());
        mdc::pop(REQUEST_ID);
        assert!(HttpSession::current().is_err());
    }

    #[test]
    fn attributes_are_typed_and_missing_ones_fail() {
        let session = HttpSession::open("req-2");
        session.set_attribute("count", 42_i32);
        assert_eq!(session.attribute::<i32>("count"), Ok(42));
        assert!(session.attribute::<String>("count").is_err());
        assert!(session.attribute::<i32>("absent").is_err());
    }

    #[test]
    fn closing_a_stale_session_keeps_the_one_that_reused_its_id() {
        let stale = HttpSession::open("req-3");
        let fresh = HttpSession::open("req-3");
        drop(stale);
        mdc::push(REQUEST_ID, "req-3");
        assert!(Arc::ptr_eq(fresh.data(), &HttpSession::current().unwrap()));
        mdc::pop(REQUEST_ID);
    }
}
