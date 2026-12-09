//! Os formatos do serializador (`br.commons.lang`): JSON, YAML e XML, cada um um [`Format`](crate::serializer::Format)
//! com seu emissor e seu impressor. Nenhum vê o outro; converter é ligar o emissor de um ao impressor de outro.

pub mod html;
pub mod htmx;
pub mod json;
pub mod xml;
pub mod yaml;

#[cfg(test)]
mod tests;
