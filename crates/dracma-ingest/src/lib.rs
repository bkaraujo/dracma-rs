//! Importação de extratos (PDF, XLS(X), CSV) e regras de categoria.
//!
//! Fatia vertical `domain` ← `app` ← `infra`. Depende só de `dracma-accounting`.
//! Leitura genérica de PDF/planilha vem de `br_commons::{pdf, sheet}`; aqui só os layouts de banco.
//! Sem HTTP: a API fica no `dracma-server`.

pub mod app;
pub mod domain;
pub mod infra;
