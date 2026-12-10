//! O plano de contas: cada conta pende de um grupo (uma conta de natureza que agrupa), até uma raiz por tipo, que a V1
//! grava. Uma conta inativa, e tudo abaixo dela, não recebe lançamento novo.

use super::{AccountType, AccountingResult};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// Uma conta, com a cadeia dos seus pais até a raiz. Igual a outra pelo `id`.
#[derive(Debug, Clone)]
pub struct Account {
    /// O id (UUID).
    pub id: String,
    /// O nome; uma raiz nasce com o código do seu tipo.
    pub name: String,
    /// O tipo.
    pub kind: AccountType,
    /// O grupo de que pende; `None`, uma raiz.
    pub parent: Option<Arc<Account>>,
    /// A inativação desta conta só; se ela aceita lançamentos novos diz [`Account::frozen`].
    pub inactive: bool,
}

impl PartialEq for Account {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Account {}

impl Hash for Account {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Account {
    /// Uma conta ativa.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        kind: AccountType,
        parent: Option<Account>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            parent: parent.map(Arc::new),
            inactive: false,
        }
    }

    /// O pai, sem o `Arc`.
    pub fn parent(&self) -> Option<&Account> {
        self.parent.as_deref()
    }

    /// Se é uma raiz do plano.
    pub fn is_root(&self) -> bool {
        self.parent.is_none()
    }

    /// Se agrupa contas: a sua natureza não guarda dinheiro.
    pub fn is_group(&self) -> bool {
        !self.kind.nature.financial
    }

    /// O tipo contábil: o próprio, ou o do grupo de que pende uma conta financeira.
    pub fn accounting(&self) -> &AccountType {
        if self.is_group() {
            return &self.kind;
        }
        self.parent().map_or(&self.kind, Account::accounting)
    }

    /// Os pais, do mais próximo à raiz.
    pub fn ancestors(&self) -> impl Iterator<Item = &Account> {
        std::iter::successors(self.parent(), |account| account.parent())
    }

    /// A raiz de que pende (ela mesma, se raiz).
    pub fn root(&self) -> &Account {
        self.ancestors().last().unwrap_or(self)
    }

    /// A conta do primeiro nível, logo abaixo da raiz, que esta é ou de que pende; `None` para uma raiz.
    pub fn group(&self) -> Option<&Account> {
        let mut current = self;
        loop {
            let above = current.parent()?;
            if above.is_root() {
                return Some(current);
            }
            current = above;
        }
    }

    /// Se é `scope` ou pende dele, a qualquer profundidade.
    pub fn within(&self, scope: &Account) -> bool {
        self == scope || self.hangs_below(|above| above == scope)
    }

    /// Se não aceita lançamento novo: ela, ou uma conta acima dela, está inativa.
    pub fn frozen(&self) -> bool {
        self.inactive || self.hangs_below(|above| above.inactive)
    }

    /// Se alguma conta acima desta, a qualquer profundidade, passa em `above`.
    pub fn hangs_below(&self, above: impl Fn(&Account) -> bool) -> bool {
        self.ancestors().any(above)
    }
}

/// As contas no PostgreSQL. Toda leitura traz cada conta com os pais até a raiz, lidos de uma vez.
pub trait AccountRepository: Send + Sync {
    /// Grava uma conta nova, a próxima na ordem de primeira gravação.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn insert(&self, account: &Account) -> AccountingResult<Account>;

    /// Regrava nome, tipo, pai e inativação.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn update(&self, account: &Account) -> AccountingResult<Account>;

    /// A conta de `id`, com os pais.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find(&self, id: &str) -> AccountingResult<Option<Account>> {
        Ok(self.find_all(&[id])?.remove(id))
    }

    /// Cada uma de `ids` achada, pelo id, com os pais até a raiz, todas numa leitura. A que não existe fica de fora.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn find_all(&self, ids: &[&str]) -> AccountingResult<HashMap<String, Account>>;

    /// Na ordem de primeira gravação: uma por tipo, na ordem em que as telas mostram os tipos.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn roots(&self) -> AccountingResult<Vec<Account>>;

    /// As subcontas de `parent`, pelo nome sem acentos nem caixa; nomes iguais na ordem de primeira gravação.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn children(&self, parent: &Account) -> AccountingResult<Vec<Account>>;

    /// As contas abaixo de cada uma de `accounts`, pelo id, numa leitura, cada lista na ordem de [`Self::children`]; a
    /// que não tem nenhuma leva a uma lista vazia. Nenhuma de `accounts` pode estar abaixo de outra delas.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn descendants_of(
        &self,
        accounts: &[Account],
    ) -> AccountingResult<HashMap<String, Vec<Account>>>;

    /// Remove só a conta: as subcontas já devem ter saído.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn delete(&self, account: &Account) -> AccountingResult<()>;

    /// Toda conta abaixo de `account`, a qualquer profundidade.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn descendants(&self, account: &Account) -> AccountingResult<Vec<Account>> {
        let mut below = self.descendants_of(std::slice::from_ref(account))?;
        Ok(below.remove(&account.id).unwrap_or_default())
    }

    /// `account` seguida das suas [`Self::descendants`].
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn subtree(&self, account: &Account) -> AccountingResult<Vec<Account>> {
        let mut subtree = vec![account.clone()];
        subtree.extend(self.descendants(account)?);
        Ok(subtree)
    }

    /// Toda conta: cada raiz seguida das que pendem dela, em profundidade.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn chart(&self) -> AccountingResult<Vec<Account>> {
        self.chart_of(&self.roots()?)
    }

    /// Cada uma de `roots` seguida das suas [`Self::descendants`], em profundidade, todas lidas de uma vez.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn chart_of(&self, roots: &[Account]) -> AccountingResult<Vec<Account>> {
        let mut below = self.descendants_of(roots)?;
        let mut chart = Vec::new();
        for root in roots {
            chart.extend(depth_first(
                root,
                below.remove(&root.id).unwrap_or_default(),
            ));
        }
        Ok(chart)
    }

    /// Os grupos de despesa e as contas abaixo deles, na ordem do plano.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn expenses(&self) -> AccountingResult<Vec<Account>> {
        let roots: Vec<Account> = self
            .roots()?
            .into_iter()
            .filter(|root| root.kind.evolution && !root.kind.revenue)
            .collect();
        Ok(self
            .chart_of(&roots)?
            .into_iter()
            .filter(|account| !account.is_root())
            .collect())
    }
}

/// `root` seguida de `descendants` em profundidade, cada conta antes do que pende dela; irmãs na ordem de `descendants`.
pub fn depth_first(root: &Account, descendants: Vec<Account>) -> Vec<Account> {
    let mut children: HashMap<String, Vec<Account>> = HashMap::new();
    for account in descendants {
        let parent = account.parent().map(|parent| parent.id.clone());
        if let Some(parent) = parent {
            children.entry(parent).or_default().push(account);
        }
    }
    let mut ordered = Vec::new();
    visit(root.clone(), &mut children, &mut ordered);
    ordered
}

fn visit(
    account: Account,
    children: &mut HashMap<String, Vec<Account>>,
    ordered: &mut Vec<Account>,
) {
    let below = children.remove(&account.id).unwrap_or_default();
    ordered.push(account);
    for child in below {
        visit(child, children, ordered);
    }
}

/// Avisado quando os lançamentos de `accounts`, uma conta e as abaixo dela prestes a sair, foram para `into`, na mesma
/// transação de banco: o que outro contexto guarda dessas contas pode segui-las. O plano não sabe quem escuta.
pub trait AccountRebased: Send + Sync {
    /// Os lançamentos de `accounts` foram para `into`.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn rebased(&self, accounts: &[Account], into: &Account) -> AccountingResult<()>;
}

/// Ninguém escuta: o que outro contexto guarda das contas excluídas sai com elas (as chaves estrangeiras em cascata).
#[derive(Debug, Clone, Copy, Default)]
pub struct NobodyListens;

impl AccountRebased for NobodyListens {
    fn rebased(&self, _: &[Account], _: &Account) -> AccountingResult<()> {
        Ok(())
    }
}
