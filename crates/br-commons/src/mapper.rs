//! Conversão entre representações (`br.commons.Mapper`).

use crate::business::BusinessError;

/// Converte um `From` em um `To`, ou em vários.
pub trait Mapper<From, To> {
    /// O `To` de `from`.
    fn map(&self, from: From) -> Result<To, BusinessError>;

    /// Todos os `To` de `from`.
    fn map_all(&self, from: From) -> Result<Vec<To>, BusinessError>;
}
