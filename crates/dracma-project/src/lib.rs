//! Projetos, itens, grupos e relatório de projeto.
//!
//! Fatia vertical `domain` ← `app` ← `infra`. Depende só de `dracma-accounting`.
//! Sem HTTP: a API fica no `dracma-server`.

pub mod app;
pub mod domain;
pub mod infra;
