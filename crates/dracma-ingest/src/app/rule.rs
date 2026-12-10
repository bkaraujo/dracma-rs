//! As regras de categoria (`CategoryRuleUseCase`): uma regra tem um prefixo de [`CategoryRule::PREFIX_MIN`] a
//! [`CategoryRule::PREFIX_MAX`] caracteres que nenhuma outra tem, sem diferença de caixa, e uma categoria que aceita
//! lançamentos novos, abaixo de uma raiz do plano. Das regras que servem a um nome, vale a de prefixo mais longo:
//! "PAG*IFOOD" antes de "PAG*".

use crate::domain::{CategoryRule, CategoryRuleRepository, IngestResult, uuid};
use br_commons::args;
use br_commons::business::BusinessError;
use dracma_accounting::app::{Transactions, in_transaction};
use dracma_accounting::domain::{Account, AccountRepository};
use std::sync::Arc;

/// Um prefixo vazio.
pub const PREFIX_REQUIRED_KEY: &str = "rule.prefix.required";
/// Um prefixo curto demais.
pub const PREFIX_SHORT_KEY: &str = "rule.prefix.too_short";
/// Um prefixo longo demais.
pub const PREFIX_LONG_KEY: &str = "rule.prefix.too_long";
/// Um prefixo que outra regra tem.
pub const PREFIX_REPEATED_KEY: &str = "rule.prefix.repeated";
/// Uma categoria que uma regra não pode dar.
pub const CATEGORY_KEY: &str = "rule.category.invalid";

/// A regra de prefixo mais longo, das de `rules` que servem a `name` (a primeira, num empate).
pub fn rule_of<'a>(rules: &'a [CategoryRule], name: &str) -> Option<&'a CategoryRule> {
    rules
        .iter()
        .filter(|rule| rule.serves(name))
        .fold(None, |best: Option<&CategoryRule>, rule| match best {
            Some(best) if best.prefix.chars().count() >= rule.prefix.chars().count() => Some(best),
            _ => Some(rule),
        })
}

/// As regras de categoria.
#[derive(Clone)]
pub struct CategoryRuleUseCase {
    rules: Arc<dyn CategoryRuleRepository>,
    accounts: Arc<dyn AccountRepository>,
    transactions: Arc<dyn Transactions>,
}

impl CategoryRuleUseCase {
    /// Sobre os repositórios e a porta de transação.
    pub fn new(
        rules: Arc<dyn CategoryRuleRepository>,
        accounts: Arc<dyn AccountRepository>,
        transactions: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            rules,
            accounts,
            transactions,
        }
    }

    /// Todas, pelo prefixo.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn rules(&self) -> IngestResult<Vec<CategoryRule>> {
        self.rules.list()
    }

    /// A regra do id `id`; nenhuma quando não é um id ou a regra não existe.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn find(&self, id: &str) -> IngestResult<Option<CategoryRule>> {
        uuid(id).map_or(Ok(None), |id| self.rules.find(&id))
    }

    /// A regra que a linha de nome `name` toma.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn of(&self, name: &str) -> IngestResult<Option<CategoryRule>> {
        Ok(rule_of(&self.rules.list()?, name).cloned())
    }

    /// As contas que uma regra pode dar: toda conta abaixo de uma raiz que aceita lançamentos novos, na ordem do plano.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn categories(&self) -> IngestResult<Vec<Account>> {
        Ok(self
            .accounts
            .chart()?
            .into_iter()
            .filter(|account| account.parent.is_some() && !account.frozen())
            .collect())
    }

    /// Uma regra nova.
    ///
    /// # Errors
    /// `Validation` para um prefixo vazio, curto ou longo, ou uma categoria que não pode; `BusinessRule` para um prefixo
    /// repetido; falha de infraestrutura.
    pub fn create(&self, prefix: &str, category: &Account) -> IngestResult<CategoryRule> {
        let prefix = prefix.trim().to_uppercase();
        in_transaction(self.transactions.as_ref(), || {
            self.check(&prefix, category, None)?;
            self.rules.insert(&CategoryRule::new(
                br_commons::strings::uuid(),
                &prefix,
                category.clone(),
                0,
            ))
        })
    }

    /// `original` com o prefixo `prefix` e a categoria `category`.
    ///
    /// # Errors
    /// `NotFound` se a regra não existe mais; as recusas de [`Self::create`].
    pub fn update(
        &self,
        original: &CategoryRule,
        prefix: &str,
        category: &Account,
    ) -> IngestResult<CategoryRule> {
        let prefix = prefix.trim().to_uppercase();
        in_transaction(self.transactions.as_ref(), || {
            let rule = self.stored(original)?;
            self.check(&prefix, category, Some(&rule))?;
            self.rules.update(&CategoryRule::new(
                rule.id.clone(),
                &prefix,
                category.clone(),
                rule.uses,
            ))
        })
    }

    /// Remove a regra; os lançamentos importados com ela ficam com a sua categoria.
    ///
    /// # Errors
    /// `NotFound` se a regra não existe mais; falha de infraestrutura.
    pub fn delete(&self, original: &CategoryRule) -> IngestResult<()> {
        in_transaction(self.transactions.as_ref(), || {
            self.rules.delete(&self.stored(original)?)
        })
    }

    /// Uma linha de nome `name` foi importada em `category`: a regra que ela toma conta mais um uso, se dá essa categoria.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn used(&self, name: &str, category: &Account) -> IngestResult<()> {
        match self.of(name)? {
            Some(rule) if rule.category == *category => self.rules.used(&rule),
            _ => Ok(()),
        }
    }

    fn stored(&self, rule: &CategoryRule) -> IngestResult<CategoryRule> {
        self.rules.find(&rule.id)?.ok_or_else(|| {
            BusinessError::not_found(CategoryRule::NOT_FOUND_KEY, args![rule.id.as_str()])
        })
    }

    /// A recusa de `prefix` e `category`; `this`, a regra mudada, que mantém o próprio prefixo.
    fn check(
        &self,
        prefix: &str,
        category: &Account,
        this: Option<&CategoryRule>,
    ) -> IngestResult<()> {
        let length = prefix.chars().count();
        if length == 0 {
            return Err(BusinessError::validation(PREFIX_REQUIRED_KEY, args![]));
        }
        if length < CategoryRule::PREFIX_MIN {
            return Err(BusinessError::validation(
                PREFIX_SHORT_KEY,
                args![CategoryRule::PREFIX_MIN as i64],
            ));
        }
        if length > CategoryRule::PREFIX_MAX {
            return Err(BusinessError::validation(
                PREFIX_LONG_KEY,
                args![CategoryRule::PREFIX_MAX as i64],
            ));
        }
        let repeated = self
            .rules
            .list()?
            .iter()
            .any(|other| this.is_none_or(|this| other.id != this.id) && other.prefix == prefix);
        if repeated {
            return Err(BusinessError::business_rule(
                PREFIX_REPEATED_KEY,
                args![prefix],
            ));
        }
        if !self.categories()?.contains(category) {
            return Err(BusinessError::validation(CATEGORY_KEY, args![]));
        }
        Ok(())
    }
}
