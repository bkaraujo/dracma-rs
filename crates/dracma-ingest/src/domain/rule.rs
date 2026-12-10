//! Uma regra de categoria (`CategoryRule`): a linha de uma importação cujo nome (o texto do banco) começa com o prefixo,
//! sem diferença de caixa, vai para a categoria da regra, antes de qualquer outra proposta.

use super::IngestResult;
use dracma_accounting::domain::Account;

/// Uma regra de categoria. `uses`: quantas linhas importadas a tomaram.
#[derive(Debug, Clone)]
pub struct CategoryRule {
    /// O id.
    pub id: String,
    /// O início do nome, sempre em maiúsculas.
    pub prefix: String,
    /// A conta para onde a linha vai.
    pub category: Account,
    /// Quantas linhas importadas a tomaram.
    pub uses: i64,
}

impl PartialEq for CategoryRule {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl CategoryRule {
    /// Os caracteres que o prefixo deve ter ao menos.
    pub const PREFIX_MIN: usize = 3;
    /// Os caracteres que o prefixo pode ter: os do nome de um lançamento.
    pub const PREFIX_MAX: usize = 80;
    /// A recusa de uma regra que não existe mais, com o seu id.
    pub const NOT_FOUND_KEY: &'static str = "rule.not_found";

    /// A regra `id`, com o prefixo em maiúsculas como quer que tenha sido digitado.
    pub fn new(id: impl Into<String>, prefix: &str, category: Account, uses: i64) -> Self {
        Self {
            id: id.into(),
            prefix: prefix.to_uppercase(),
            category,
            uses,
        }
    }

    /// Se a linha de nome `name` toma esta regra.
    pub fn serves(&self, name: &str) -> bool {
        name.trim().to_uppercase().starts_with(&self.prefix)
    }
}

/// As regras de categoria do livro.
pub trait CategoryRuleRepository: Send + Sync {
    /// Todas, pelo prefixo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn list(&self) -> IngestResult<Vec<CategoryRule>>;

    /// A regra `id`, se existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find(&self, id: &str) -> IngestResult<Option<CategoryRule>>;

    /// Grava a regra nova.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn insert(&self, rule: &CategoryRule) -> IngestResult<CategoryRule>;

    /// Reescreve o prefixo e a categoria; os usos ficam.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn update(&self, rule: &CategoryRule) -> IngestResult<CategoryRule>;

    /// Remove a regra.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn delete(&self, rule: &CategoryRule) -> IngestResult<()>;

    /// Mais uma linha importada tomou `rule`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn used(&self, rule: &CategoryRule) -> IngestResult<()>;
}
