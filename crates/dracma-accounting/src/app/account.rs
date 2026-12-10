//! O plano de contas (`AccountUseCaseImpl`). As regras do livro que recusam uma mudança (o mês fechado, uma conta
//! inativa) não ficam aqui: as [`AccountRules`] ([`LedgerAccountRules`]) são perguntadas depois que este caso de uso
//! aceita uma escrita e antes que qualquer parte dela seja gravada.

use super::transactions::{Transactions, in_transaction};
use crate::domain::{
    Account, AccountNature, AccountRebased, AccountRepository, AccountType, AccountTypeRepository,
    AccountingResult, LedgerRepository, TransactionRepository,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::text::normalize;
use std::sync::Arc;

/// O menor nome de conta.
pub const NAME_MIN_LENGTH: i32 = 2;
/// Nome curto demais.
pub const NAME_MIN_LENGTH_KEY: &str = "account.name.min_length";
/// O grupo já tem uma subconta com o nome.
pub const NAME_DUPLICATE_KEY: &str = "account.name.duplicate";
/// Toda conta, menos a raiz, pende de um grupo.
pub const PARENT_REQUIRED_KEY: &str = "account.parent.required";
/// O pai não é um grupo.
pub const PARENT_NOT_ACCOUNTING_KEY: &str = "account.parent.not_accounting";
/// A conta não existe (mais).
pub const NOT_FOUND_KEY: &str = "account.not_found";
/// Uma raiz não sai.
pub const ROOT_NOT_DELETABLE_KEY: &str = "account.root.not_deletable";
/// O pai é a conta ou está abaixo dela.
pub const PARENT_CYCLE_KEY: &str = "account.parent.cycle";
/// Uma conta com subcontas é grupo e mantém um tipo que agrupa.
pub const GROUP_NOT_ACCOUNTING_KEY: &str = "account.group.not_accounting";
/// A conta tem lançamentos e não se disse para onde vão.
pub const REBASE_REQUIRED_KEY: &str = "account.rebase.required";
/// Os lançamentos iriam para a conta excluída ou para baixo dela.
pub const REBASE_WITHIN_KEY: &str = "account.rebase.within";
/// Os lançamentos iriam para uma conta que não guarda lançamento.
pub const REBASE_NOT_LEDGER_KEY: &str = "account.rebase.not_ledger";
/// Os lançamentos iriam para uma conta inativa.
pub const REBASE_INACTIVE_KEY: &str = "account.rebase.inactive";
/// O livro está fechado até o mês dos argumentos (ano, mês).
pub const CLOSED_KEY: &str = "ledger.closed";

/// As regras que podem recusar uma escrita do [`AccountUseCase`] além das suas, perguntadas antes que algo seja gravado.
pub trait AccountRules: Send + Sync {
    /// Se os lançamentos de `subtree`, uma conta e as abaixo dela, podem ir para `into` enquanto ela sai.
    ///
    /// # Errors
    /// A recusa, ou falha de infraestrutura.
    fn rebase(&self, subtree: &[Account], into: &Account) -> AccountingResult<()>;
}

/// O plano sob as regras do livro (`LedgerAccountRules`): os lançamentos movidos não vão para uma conta inativa, e
/// nenhum deles pode contar até o fim do mês fechado, pois movê-los os regrava.
pub struct LedgerAccountRules {
    ledger: Arc<dyn LedgerRepository>,
    entries: Arc<dyn TransactionRepository>,
}

impl LedgerAccountRules {
    /// Sobre o livro e os lançamentos.
    pub fn new(ledger: Arc<dyn LedgerRepository>, entries: Arc<dyn TransactionRepository>) -> Self {
        Self { ledger, entries }
    }
}

impl AccountRules for LedgerAccountRules {
    fn rebase(&self, subtree: &[Account], into: &Account) -> AccountingResult<()> {
        if into.frozen() {
            return Err(BusinessError::business_rule(REBASE_INACTIVE_KEY, args![]));
        }
        let Some(period) = self.ledger.closed_period()? else {
            return Ok(());
        };
        if self.entries.latest(subtree, period.last_day())?.is_some() {
            return Err(BusinessError::business_rule(
                CLOSED_KEY,
                args![period.year(), period.month()],
            ));
        }
        Ok(())
    }
}

/// A conta como está gravada agora, ou não achada.
///
/// # Errors
/// Não achada, ou falha de infraestrutura.
pub fn stored(accounts: &dyn AccountRepository, id: &str) -> AccountingResult<Account> {
    accounts
        .find(id)?
        .ok_or_else(|| BusinessError::not_found(NOT_FOUND_KEY, args![id]))
}

/// O plano de contas (`AccountUseCase`).
#[derive(Clone)]
pub struct AccountUseCase {
    accounts: Arc<dyn AccountRepository>,
    types: Arc<dyn AccountTypeRepository>,
    entries: Arc<dyn TransactionRepository>,
    rebased: Arc<dyn AccountRebased>,
    transactions: Arc<dyn Transactions>,
    rules: Arc<dyn AccountRules>,
}

impl AccountUseCase {
    /// O caso de uso sobre os repositórios, quem escuta a exclusão, a porta de transação e as regras do livro.
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        types: Arc<dyn AccountTypeRepository>,
        entries: Arc<dyn TransactionRepository>,
        rebased: Arc<dyn AccountRebased>,
        transactions: Arc<dyn Transactions>,
        rules: Arc<dyn AccountRules>,
    ) -> Self {
        Self {
            accounts,
            types,
            entries,
            rebased,
            transactions,
            rules,
        }
    }

    /// O repositório, para os casos de uso de outros contextos que leem contas.
    pub fn repository(&self) -> Arc<dyn AccountRepository> {
        Arc::clone(&self.accounts)
    }

    /// Uma conta nova `name` do tipo `kind` abaixo do grupo `parent`, que o grupo ainda não tenha.
    ///
    /// # Errors
    /// Nome curto ou repetido no grupo, sem pai, pai que não agrupa, ou falha de infraestrutura.
    pub fn create(
        &self,
        name: &str,
        kind: &AccountType,
        parent: Option<&Account>,
    ) -> AccountingResult<Account> {
        let name = name.trim();
        if too_short(name) {
            return Err(name_too_short());
        }
        let Some(parent) = parent else {
            return Err(BusinessError::business_rule(PARENT_REQUIRED_KEY, args![]));
        };
        if !parent.is_group() {
            return Err(BusinessError::business_rule(
                PARENT_NOT_ACCOUNTING_KEY,
                args![],
            ));
        }
        let account = Account::new(
            br_commons::strings::uuid(),
            name,
            kind.clone(),
            Some(parent.clone()),
        );
        in_transaction(self.transactions.as_ref(), || {
            if self.name_taken(parent, name, None)? {
                return Err(BusinessError::business_rule(
                    NAME_DUPLICATE_KEY,
                    args![name],
                ));
            }
            self.accounts.insert(&account)
        })
    }

    /// Nome, tipo e pai numa escrita, sobre a conta como está gravada agora. Uma raiz continua sem pai; qualquer outra
    /// pende de um grupo que não é ela nem está abaixo dela. Uma conta com subcontas mantém um tipo que agrupa. Nome ou
    /// pai novos não repetem o nome de outra subconta desse pai; manter os dois é aceito, mesmo se já repetido.
    ///
    /// # Errors
    /// Nome curto ou repetido, pai ausente, que não agrupa ou abaixo da conta, grupo de tipo que não agrupa, conta não
    /// achada, ou falha de infraestrutura.
    pub fn update(
        &self,
        original: &Account,
        parent: Option<&Account>,
        name: &str,
        kind: &AccountType,
    ) -> AccountingResult<Account> {
        let name = name.trim();
        if too_short(name) {
            return Err(name_too_short());
        }
        if parent.is_some_and(|parent| !parent.is_group()) {
            return Err(BusinessError::business_rule(
                PARENT_NOT_ACCOUNTING_KEY,
                args![],
            ));
        }
        in_transaction(self.transactions.as_ref(), || {
            let mut account = stored(self.accounts.as_ref(), &original.id)?;
            if kind.nature.financial && !self.accounts.children(&account)?.is_empty() {
                return Err(BusinessError::business_rule(
                    GROUP_NOT_ACCOUNTING_KEY,
                    args![],
                ));
            }
            let Some(parent) = parent else {
                if !account.is_root() {
                    return Err(BusinessError::business_rule(PARENT_REQUIRED_KEY, args![]));
                }
                return self.write(account, name, kind);
            };
            let new_parent = stored(self.accounts.as_ref(), &parent.id)?;
            if new_parent.within(&account) {
                return Err(BusinessError::business_rule(PARENT_CYCLE_KEY, args![]));
            }
            let moved = account.parent() != Some(&new_parent);
            if (moved || !same_name(&account.name, name))
                && self.name_taken(&new_parent, name, Some(&account))?
            {
                return Err(BusinessError::business_rule(
                    NAME_DUPLICATE_KEY,
                    args![name],
                ));
            }
            account.parent = Some(Arc::new(new_parent));
            self.write(account, name, kind)
        })
    }

    /// A conta e toda subconta abaixo dela, todas ou nenhuma; uma raiz fica, e uma já excluída não é achada. Os
    /// lançamentos vão antes para `rebase`, que deve vir, existir, ficar fora da conta e ser uma conta que agrupa sem
    /// subcontas; então [`AccountRebased`] é avisado, antes que as contas saiam.
    ///
    /// # Errors
    /// Raiz, conta não achada, destino ausente ou recusado, ou falha de infraestrutura.
    pub fn delete(&self, account: &Account, rebase: Option<&Account>) -> AccountingResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            let account = stored(self.accounts.as_ref(), &account.id)?;
            if account.is_root() {
                return Err(BusinessError::business_rule(
                    ROOT_NOT_DELETABLE_KEY,
                    args![],
                ));
            }
            let subtree = self.accounts.subtree(&account)?;
            let touching = self.entries.count(&subtree)?;
            if touching > 0 {
                self.rebase(rebase, &account, &subtree, touching)?;
            }
            self.remove(&account)
        })
    }

    /// As pernas de `subtree`, em `touching` lançamentos, para `target`, quando ele pode recebê-las.
    fn rebase(
        &self,
        target: Option<&Account>,
        account: &Account,
        subtree: &[Account],
        touching: i64,
    ) -> AccountingResult<()> {
        let Some(target) = target else {
            return Err(BusinessError::business_rule(
                REBASE_REQUIRED_KEY,
                args![touching],
            ));
        };
        let into = stored(self.accounts.as_ref(), &target.id)?;
        if into.within(account) {
            return Err(BusinessError::business_rule(REBASE_WITHIN_KEY, args![]));
        }
        if !into.is_group() || !self.accounts.children(&into)?.is_empty() {
            return Err(BusinessError::business_rule(REBASE_NOT_LEDGER_KEY, args![]));
        }
        self.rules.rebase(subtree, &into)?;
        self.entries.rebase(subtree, &into)?;
        self.rebased.rebased(subtree, &into)
    }

    /// As mais fundas primeiro: uma linha nunca sobrevive ao pai.
    fn remove(&self, account: &Account) -> AccountingResult<()> {
        for child in self.accounts.children(account)? {
            self.remove(&child)?;
        }
        self.accounts.delete(account)
    }

    fn write(
        &self,
        mut account: Account,
        name: &str,
        kind: &AccountType,
    ) -> AccountingResult<Account> {
        name.clone_into(&mut account.name);
        account.kind = kind.clone();
        self.accounts.update(&account)
    }

    /// Se `parent` já tem uma subconta, outra que não `except`, de nome `name`, sem acentos nem caixa.
    fn name_taken(
        &self,
        parent: &Account,
        name: &str,
        except: Option<&Account>,
    ) -> AccountingResult<bool> {
        Ok(self
            .accounts
            .children(parent)?
            .iter()
            .any(|child| Some(child) != except && same_name(&child.name, name)))
    }

    /// A conta de `id`, com os pais.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn find(&self, id: &str) -> AccountingResult<Option<Account>> {
        self.accounts.find(id)
    }

    /// As raízes, uma por tipo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn roots(&self) -> AccountingResult<Vec<Account>> {
        self.accounts.roots()
    }

    /// Toda conta, cada raiz seguida das que pendem dela, em profundidade.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn chart(&self) -> AccountingResult<Vec<Account>> {
        self.accounts.chart()
    }

    /// As subcontas de `account`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn children(&self, account: &Account) -> AccountingResult<Vec<Account>> {
        self.accounts.children(account)
    }

    /// As naturezas dos tipos, cada uma uma vez, na ordem dos tipos.
    pub fn natures(&self) -> Vec<AccountNature> {
        let mut natures: Vec<AccountNature> = Vec::new();
        for kind in self.types.list() {
            if !natures.contains(&kind.nature) {
                natures.push(kind.nature.clone());
            }
        }
        natures
    }

    /// Todo tipo de conta, na sua ordem.
    pub fn types(&self) -> &[AccountType] {
        self.types.list()
    }

    /// O tipo de `code`.
    pub fn kind(&self, code: &str) -> Option<&AccountType> {
        self.types.find(code)
    }
}

fn too_short(name: &str) -> bool {
    name.chars().count() < NAME_MIN_LENGTH as usize
}

fn name_too_short() -> BusinessError {
    BusinessError::validation(NAME_MIN_LENGTH_KEY, args![NAME_MIN_LENGTH])
}

/// Sem acentos nem caixa.
fn same_name(one: &str, other: &str) -> bool {
    normalize(one) == normalize(other)
}
