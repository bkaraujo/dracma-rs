//! Naturezas e tipos de conta, como as tabelas `account_nature` e `account_type` os guardam: o que uma regra pede de uma
//! conta vem daqui, não de uma lista fixa.

/// A natureza de um tipo de conta.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AccountNature {
    /// A chave da natureza (`FINANCE`, `ACCOUNTING`).
    pub code: String,
    /// Se uma conta dela guarda dinheiro; a que não guarda agrupa outras contas (só ela é pai).
    pub financial: bool,
}

/// Um tipo de conta. `code` é o valor gravado na conta e a chave do seu rótulo (`forms.account_type.<code>`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AccountType {
    /// A chave do tipo (`BANK`, `EXPENSE`...).
    pub code: String,
    /// Se agrupa contas ou guarda dinheiro.
    pub nature: AccountNature,
    /// Onde fica entre os tipos, em listas e faixas.
    pub order: i32,
    /// Se uma conta dele tem extrato.
    pub allow_statement: bool,
    /// Se o saldo se lê ao contrário: dinheiro que sai dela o aumenta.
    pub reversed: bool,
    /// Se toda transação deve tocar uma conta dele (ativo e passivo).
    pub balance_sheet: bool,
    /// Se as contas dele são as que o extrato mostra quando nada é escolhido.
    pub default_statement: bool,
    /// Se as contas dele são linhas do relatório de evolução.
    pub evolution: bool,
    /// Se as contas dele são a receita da qual saem as parcelas do relatório de evolução.
    pub revenue: bool,
}

/// Os tipos de conta (só uma migração os muda).
pub trait AccountTypeRepository: Send + Sync {
    /// Todos, na ordem de [`AccountType::order`].
    fn list(&self) -> &[AccountType];

    /// O tipo de `code`.
    fn find(&self, code: &str) -> Option<&AccountType> {
        self.list().iter().find(|kind| kind.code == code)
    }
}
