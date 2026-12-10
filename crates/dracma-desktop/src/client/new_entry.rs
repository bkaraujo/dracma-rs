//! O lançamento novo na API (`/api/lancamento/novo` e `POST /api/lancamento`): o que o servidor oferece e o que se envia.

use super::*;
use br_commons::serializer::Node;

/// O que o servidor oferece ao formulário: as contas, os projetos e quantas linhas cabem.
pub(crate) struct Offer {
    pub(crate) accounts: Vec<Opt>,
    pub(crate) projects: Vec<Opt>,
    pub(crate) max: u32,
}

/// Lê o formulário (`GET /lancamento/novo`): as ofertas e os valores iniciais.
pub(crate) fn read_offer(
    api: crate::client::Api,
) -> Result<(Offer, HashMap<String, String>), ApiError> {
    let tree = api.get("/lancamento/novo")?;
    let values = tree
        .get("values")
        .and_then(Node::as_map)
        .map(|map| {
            map.iter()
                .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                .collect()
        })
        .unwrap_or_default();
    let offer = Offer {
        accounts: options_of(Some(&tree), "accounts"),
        projects: options_of(Some(&tree), "projects"),
        max: text_of(Some(&tree), "max").parse().unwrap_or(1),
    };
    Ok((offer, values))
}
