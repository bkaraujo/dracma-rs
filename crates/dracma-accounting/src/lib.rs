//! Finanças: contas, lançamentos (partidas dobradas, parcelas, estorno), extrato, fechamento e patrimônio.
//!
//! Fatia vertical `domain` ← `app` ← `infra`. Não depende de nenhum outro contexto.
//! Sem HTTP: a API fica no `dracma-server`.

pub mod app;
pub mod domain;
pub mod infra;
