//! `br.commons.persistence`: armazenamento de campos em arquivos ([`inmemory`], [`json`]) e acesso a bancos de dados
//! ([`sql`]).

pub mod inmemory;
pub mod json;
pub mod sql;
#[cfg(test)]
pub(crate) mod temp;

/// Campos chave/valor agrupados em arquivos nomeados. `file` pode vir de fora (uma requisição): a implementação que o
/// mapeia para um caminho recusa nomes que saem da sua raiz com erro, sem tocar o disco.
pub trait Storage: Send + Sync {
    /// Os bytes do campo; `None` se o arquivo ou o campo não existem.
    ///
    /// # Errors
    /// Nome recusado ou arquivo ilegível.
    fn read(&self, file: &str, key: &str) -> Result<Option<Vec<u8>>, String>;

    /// Grava (ou troca) o campo.
    ///
    /// # Errors
    /// Nome recusado, conteúdo inválido ou falha de gravação.
    fn write(&self, file: &str, key: &str, content: &[u8]) -> Result<(), String>;

    /// Remove o campo; campo ou arquivo que não existem já estão removidos (sucesso).
    ///
    /// # Errors
    /// Nome recusado ou falha de gravação.
    fn delete(&self, file: &str, key: &str) -> Result<(), String>;

    /// Os campos do arquivo, sem ordem definida; vazio se o arquivo não existe.
    ///
    /// # Errors
    /// Nome recusado ou arquivo ilegível.
    fn keys(&self, file: &str) -> Result<Vec<String>, String>;

    /// Se o arquivo existe; `false` também para nome recusado.
    fn exists(&self, file: &str) -> bool;

    /// Arquivos cujo nome começa com `prefix` e termina com `suffix` (`None` não filtra).
    ///
    /// # Errors
    /// Falha ao listar.
    fn list_files(&self, prefix: Option<&str>, suffix: Option<&str>)
    -> Result<Vec<String>, String>;
}
