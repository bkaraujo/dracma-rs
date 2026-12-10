//! As telas do desktop: cada módulo desenha uma tela (ou janela) e trata a interação dela; o servidor fica em `client`,
//! os componentes comuns em `ui` e a moldura (barra lateral, avisos, janelas) em `shell`.

pub(crate) mod accounts;
pub(crate) mod budget;
pub(crate) mod closing;
pub(crate) mod entry;
pub(crate) mod importing;
pub(crate) mod installments;
pub(crate) mod link;
pub(crate) mod new_entry;
pub(crate) mod projects;
pub(crate) mod reports;
pub(crate) mod rules;
pub(crate) mod settings;
pub(crate) mod statement;
