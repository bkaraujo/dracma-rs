//! As regras de categoria (`RuleApi.java`), uma aba da tela da importação. `GET /api/importacao/regras` são as regras e as
//! categorias; `POST /api/importacao/regras` cria uma, `POST /api/importacao/regras/{id}` a muda,
//! `POST /api/importacao/regras/{id}/excluir` a exclui e `POST /api/importacao/regras/categoria/{categoria}/excluir`
//! exclui todas as regras da categoria. Um campo fora da forma volta ao lado dele; uma regra que sumiu, o seu aviso.

use super::tree::{self, AccountBranch};
use super::{Choice, JsonBody, Notice};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::json_record;
use br_commons::protocol::http::Response;
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::AccountUseCase;
use dracma_accounting::domain::Account;
use dracma_ingest::app::{
    CATEGORY_KEY, CategoryRuleUseCase, PREFIX_LONG_KEY, PREFIX_REPEATED_KEY, PREFIX_REQUIRED_KEY,
    PREFIX_SHORT_KEY,
};
use dracma_ingest::domain::{CategoryRule, IngestResult};
use std::collections::BTreeMap;

const BASE: &str = "/importacao/regras";
const ONE: &str = "/importacao/regras/{id}";
/// O início do nome.
const PREFIX: &str = "prefixo";
/// O id da conta da categoria.
const CATEGORY: &str = "categoria";

/// O campo de cada recusa do caso de uso.
const FIELD_OF_RULE: &[(&str, &str)] = &[
    (PREFIX_REQUIRED_KEY, PREFIX),
    (PREFIX_SHORT_KEY, PREFIX),
    (PREFIX_LONG_KEY, PREFIX),
    (PREFIX_REPEATED_KEY, PREFIX),
    (CATEGORY_KEY, CATEGORY),
];

/// As rotas das regras.
#[derive(Clone)]
pub struct RuleApi {
    rules: CategoryRuleUseCase,
    accounts: AccountUseCase,
}

impl RuleApi {
    /// Sobre as regras e o plano.
    pub fn new(rules: CategoryRuleUseCase, accounts: AccountUseCase) -> Self {
        Self { rules, accounts }
    }
}

/// Uma regra como o cliente a mostra: o prefixo, o id da categoria e como ela é mostrada, e os usos.
struct RuleRow {
    id: String,
    prefix: String,
    category: String,
    path: String,
    uses: i64,
}
json_record!(RuleRow {
    id,
    prefix,
    category,
    path,
    uses
});

/// A tela das regras: as regras, pelo prefixo, e as categorias que uma regra pode dar, pelo caminho.
struct RulesPage {
    rules: Vec<RuleRow>,
    categories: Vec<Choice>,
}
json_record!(RulesPage { rules, categories });

fn route(
    api: &RuleApi,
    handler: fn(&RuleApi, &WebRequest<'_>) -> IngestResult<Response>,
) -> impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static {
    let api = api.clone();
    move |request| handler(&api, request).unwrap_or_else(|error| super::failure(&error))
}

impl WebResource for RuleApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        vec![
            super::get(BASE, route(self, |api, _| Ok(super::ok(&api.page()?)))),
            super::post(BASE, route(self, |api, request| api.write(request, None))),
            super::post(
                ONE,
                route(self, |api, request| {
                    api.with_rule(request, |rule| api.write(request, Some(rule)))
                }),
            ),
            super::post(
                &format!("{ONE}/excluir"),
                route(self, |api, request| {
                    api.with_rule(request, |rule| api.delete(&rule))
                }),
            ),
            super::post(
                &format!("{BASE}/categoria/{{categoria}}/excluir"),
                route(self, RuleApi::delete_all),
            ),
        ]
    }
}

impl RuleApi {
    /// As categorias que uma regra pode dar, como ramos da árvore.
    fn offered(&self) -> IngestResult<Vec<AccountBranch>> {
        let offered = self.rules.categories()?;
        Ok(tree::of(&self.accounts)?
            .into_iter()
            .filter(|branch| offered.contains(&branch.account))
            .collect())
    }

    fn page(&self) -> IngestResult<RulesPage> {
        let tree = tree::of(&self.accounts)?;
        let rules = self
            .rules
            .rules()?
            .into_iter()
            .map(|rule| RuleRow {
                path: path(&tree, &rule.category),
                id: rule.id,
                prefix: rule.prefix,
                category: rule.category.id,
                uses: rule.uses,
            })
            .collect();
        Ok(RulesPage {
            rules,
            categories: self.offered()?.iter().map(AccountBranch::choice).collect(),
        })
    }

    fn with_rule(
        &self,
        request: &WebRequest<'_>,
        then: impl FnOnce(CategoryRule) -> IngestResult<Response>,
    ) -> IngestResult<Response> {
        let id = request.path_param("id").unwrap_or_default();
        match self.rules.find(id)? {
            Some(rule) => then(rule),
            None => Ok(super::gone()),
        }
    }

    /// A regra enviada: um prefixo de [`CategoryRule::PREFIX_MIN`] caracteres ao menos e uma categoria oferecida; o que
    /// está fora da forma volta ao lado do campo, tudo de uma vez.
    fn write(
        &self,
        request: &WebRequest<'_>,
        rule: Option<CategoryRule>,
    ) -> IngestResult<Response> {
        let body = JsonBody::of(request);
        let prefix = body.value(PREFIX).trim().to_owned();
        let mut errors = BTreeMap::new();
        if prefix.is_empty() {
            errors.insert(PREFIX.to_owned(), string("forms.rule.prefix_required", &[]));
        } else if prefix.chars().count() < CategoryRule::PREFIX_MIN {
            errors.insert(
                PREFIX.to_owned(),
                string(
                    "forms.rule.prefix_short",
                    &[CategoryRule::PREFIX_MIN.to_string().into()],
                ),
            );
        }
        let id = body.value(CATEGORY).trim().to_owned();
        let category: Option<Account> = self
            .rules
            .categories()?
            .into_iter()
            .find(|account| account.id == id);
        let Some(category) = category else {
            errors.insert(
                CATEGORY.to_owned(),
                string("forms.rule.category_required", &[]),
            );
            return Ok(super::invalid(errors));
        };
        if !errors.is_empty() {
            return Ok(super::invalid(errors));
        }
        let written = match &rule {
            None => self.rules.create(&prefix, &category),
            Some(rule) => self.rules.update(rule, &prefix, &category),
        };
        match written {
            Ok(saved) => {
                let key = if rule.is_none() {
                    "forms.rule.created"
                } else {
                    "forms.rule.updated"
                };
                Ok(super::written(
                    Notice::info(string(key, &[saved.prefix.as_str().into()])),
                    Some(saved.id),
                ))
            }
            Err(BusinessError::NotFound { .. }) => Ok(super::gone()),
            Err(error) => Ok(super::refused(&error, FIELD_OF_RULE)),
        }
    }

    fn delete(&self, rule: &CategoryRule) -> IngestResult<Response> {
        match self.rules.delete(rule) {
            Ok(()) => Ok(super::written(
                Notice::info(string("forms.rule.deleted", &[rule.prefix.as_str().into()])),
                None,
            )),
            Err(BusinessError::Infrastructure(message)) => {
                Err(BusinessError::Infrastructure(message))
            }
            Err(_) => Ok(super::gone()),
        }
    }

    /// Exclui todas as regras da categoria do caminho; uma categoria que regra nenhuma pode dar sumiu.
    fn delete_all(&self, request: &WebRequest<'_>) -> IngestResult<Response> {
        let id = request.path_param("categoria").unwrap_or_default();
        let offered = self.offered()?;
        let Some(branch) = offered.iter().find(|branch| branch.account.id == id) else {
            return Ok(super::gone());
        };
        let gone: Vec<CategoryRule> = self
            .rules
            .rules()?
            .into_iter()
            .filter(|rule| rule.category == branch.account)
            .collect();
        for rule in &gone {
            match self.rules.delete(rule) {
                Ok(()) | Err(BusinessError::NotFound { .. }) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(super::written(
            Notice::info(string(
                "forms.rule.deleted_all",
                &[gone.len().to_string().into(), branch.path.as_str().into()],
            )),
            None,
        ))
    }
}

/// O caminho da categoria na árvore, senão o seu nome.
fn path(tree: &[AccountBranch], category: &Account) -> String {
    tree::find(tree, &category.id)
        .map_or_else(|| category.name.clone(), |branch| branch.path.clone())
}
