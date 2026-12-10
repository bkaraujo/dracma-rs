//! Os projetos (`ProjectApi.java`): `GET /api/projetos[/{id}[/itens]]` é a lista e o projeto do caminho, ou o primeiro;
//! os formulários de projeto, de grupo e de item, as suas exclusões, a mudança de um projeto de grupo e o
//! desligamento de um lançamento de um item. Uma escrita devolve o aviso e a tela lê de novo; o que sumiu, o seu aviso.

use super::budget::{plain as money, separators};
use super::tree::label as account_label;
use super::{Choice, GENERAL, JsonBody, Notice};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::json_record;
use br_commons::money::MonetaryAmount;
use br_commons::protocol::http::Response;
use br_commons::serializer::{Map, Node, ToJson};
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::domain::Account;
use dracma_project::app::{
    ProjectGroupUseCase, ProjectItemLine, ProjectItemsReport, ProjectReportUseCase, ProjectUseCase,
};
use dracma_project::domain::{Project, ProjectGroup, ProjectItem, ProjectResult};
use std::collections::{BTreeMap, HashMap};

/// A tela dos projetos.
const BASE: &str = "/projetos";
/// Os grupos de projetos.
const GROUPS: &str = "/projetos/grupos";
/// O projeto do caminho.
const OF: &str = "/projetos/{id}";
/// Os itens do projeto do caminho.
const ITEMS: &str = "/projetos/{id}/itens";
/// O item do caminho.
const ITEM: &str = "/projetos/{id}/itens/{item}";
/// O grupo do caminho.
const GROUP: &str = "/projetos/grupos/{group}";
/// O campo do nome.
const NAME: &str = "name";
/// O campo do grupo de um projeto.
const GROUP_FIELD: &str = "group";
/// O campo da descrição de um item.
const DESCRIPTION: &str = "description";
/// O campo da conta de um item.
const ACCOUNT: &str = "account";
/// O campo do valor esperado de um item.
const EXPECTED: &str = "expected";
/// O nome mais longo que a lista mostra inteiro; um maior é cortado e mostrado inteiro ao passar o mouse.
const LIST_NAME_MAX: usize = 40;

/// O campo de cada recusa do caso de uso de projetos.
const PROJECT_RULES: &[(&str, &str)] = &[
    ("project.name.required", NAME),
    ("project.name.too_long", NAME),
    ("project.name.repeated", NAME),
];

/// O campo de cada recusa do caso de uso de grupos.
const GROUP_RULES: &[(&str, &str)] = &[
    ("project.group.name.required", NAME),
    ("project.group.name.too_long", NAME),
    ("project.group.name.repeated", NAME),
];

/// O campo de cada recusa das regras de um item.
const ITEM_RULES: &[(&str, &str)] = &[
    ("project.item.description.required", DESCRIPTION),
    ("transaction.description.too_long", DESCRIPTION),
    ("project.item.description.too_short", DESCRIPTION),
    ("project.item.account.invalid", ACCOUNT),
    ("project.item.expected.invalid", EXPECTED),
];

/// As rotas dos projetos.
#[derive(Clone)]
pub struct ProjectApi {
    projects: ProjectUseCase,
    groups: ProjectGroupUseCase,
    reports: ProjectReportUseCase,
}

impl ProjectApi {
    /// Sobre os projetos, os grupos e as leituras.
    pub fn new(
        projects: ProjectUseCase,
        groups: ProjectGroupUseCase,
        reports: ProjectReportUseCase,
    ) -> Self {
        Self {
            projects,
            groups,
            reports,
        }
    }
}

/// Uma rota sobre a API.
fn route(
    api: &ProjectApi,
    handler: fn(&ProjectApi, &WebRequest<'_>) -> ProjectResult<Response>,
) -> impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static {
    let api = api.clone();
    move |request| handler(&api, request).unwrap_or_else(|error| super::failure(&error))
}

impl WebResource for ProjectApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        vec![
            super::get(
                &format!("{BASE}/novo"),
                route(self, ProjectApi::new_project),
            ),
            super::get(BASE, route(self, ProjectApi::open)),
            super::get(OF, route(self, ProjectApi::open)),
            super::get(ITEMS, route(self, ProjectApi::open)),
            super::post(BASE, route(self, |api, request| api.project(request, None))),
            super::get(
                &format!("{OF}/editar"),
                route(self, ProjectApi::project_edition),
            ),
            super::post(
                &format!("{OF}/editar"),
                route(self, |api, request| {
                    api.with_project(request, |project| api.project(request, Some(project)))
                }),
            ),
            super::get(
                &format!("{OF}/excluir"),
                route(self, |api, request| {
                    api.with_project(request, |project| api.project_deletion(project))
                }),
            ),
            super::post(
                &format!("{OF}/excluir"),
                route(self, |api, request| {
                    api.with_project(request, |project| api.delete_project(project))
                }),
            ),
            super::post(
                &format!("{OF}/grupo"),
                route(self, ProjectApi::move_project),
            ),
            super::get(
                &format!("{GROUPS}/novo"),
                route(self, |_, _| Ok(super::ok(&values([(NAME, String::new())])))),
            ),
            super::post(GROUPS, route(self, |api, request| api.group(request, None))),
            super::get(
                &format!("{GROUP}/editar"),
                route(self, |api, request| {
                    api.with_group(request, |group| {
                        Ok(super::ok(&values([(NAME, group.name.clone())])))
                    })
                }),
            ),
            super::post(
                &format!("{GROUP}/editar"),
                route(self, |api, request| {
                    api.with_group(request, |group| api.group(request, Some(group)))
                }),
            ),
            super::get(
                &format!("{GROUP}/excluir"),
                route(self, |api, request| {
                    api.with_group(request, |group| {
                        Ok(super::ok(&Confirmation {
                            texts: vec![string(
                                "forms.project.group.delete_confirm",
                                &[group.name.as_str().into()],
                            )],
                        }))
                    })
                }),
            ),
            super::post(
                &format!("{GROUP}/excluir"),
                route(self, |api, request| {
                    api.with_group(request, |group| api.delete_group(group))
                }),
            ),
            super::get(
                &format!("{ITEMS}/novo"),
                route(self, |api, request| {
                    api.with_project(request, |_| {
                        Ok(super::ok(&api.item_form(BTreeMap::new(), None)?))
                    })
                }),
            ),
            super::post(
                ITEMS,
                route(self, |api, request| {
                    api.with_project(request, |project| api.item(request, project, None))
                }),
            ),
            super::get(
                &format!("{ITEM}/editar"),
                route(self, |api, request| {
                    api.with_item(request, |_, item| {
                        Ok(super::ok(&api.item_form(item_values(item), Some(item))?))
                    })
                }),
            ),
            super::post(
                &format!("{ITEM}/editar"),
                route(self, |api, request| {
                    api.with_item(request, |project, item| {
                        api.item(request, project, Some(item))
                    })
                }),
            ),
            super::post(
                &format!("{ITEM}/desvincular/{{entry}}"),
                route(self, ProjectApi::unlink),
            ),
            super::get(
                &format!("{ITEM}/excluir"),
                route(self, |api, request| {
                    api.with_item(request, |_, item| api.item_deletion(item))
                }),
            ),
            super::post(
                &format!("{ITEM}/excluir"),
                route(self, |api, request| {
                    api.with_item(request, |_, item| api.delete_item(item))
                }),
            ),
        ]
    }
}

// ------------------------------------------------------------------------------------------------------------- o JSON

/// A tela dos projetos: o endereço do projeto mostrado, que o cliente põe no lugar do pedido; a lista, os sem grupo
/// primeiro, então os grupos; e o painel do projeto mostrado, nenhum sem projeto.
struct ProjectsPage {
    address: String,
    ungrouped: Vec<ListEntry>,
    groups: Vec<GroupEntry>,
    panel: Option<Panel>,
}

impl ToJson for ProjectsPage {
    fn to_json(&self) -> Node {
        let mut map = Map::new();
        map.insert("address", self.address.to_json());
        map.insert("ungrouped", self.ungrouped.to_json());
        map.insert("groups", self.groups.to_json());
        map.insert("panel", self.panel.to_json());
        Node::Map(map)
    }
}

/// Um projeto da lista: o endereço da sua tela, para onde um arrasto o manda (`move`), se é o mostrado, o nome inteiro
/// ao passar o mouse quando a lista o corta (`title`, senão vazio), e o que os seus itens esperam custar.
struct ListEntry {
    id: String,
    name: String,
    href: String,
    target: String,
    current: bool,
    title: String,
    expected: String,
}

impl ToJson for ListEntry {
    fn to_json(&self) -> Node {
        let mut map = Map::new();
        map.insert("id", self.id.to_json());
        map.insert("name", self.name.to_json());
        map.insert("href", self.href.to_json());
        map.insert("move", self.target.to_json());
        map.insert("current", Node::Bool(self.current));
        map.insert("title", self.title.to_json());
        map.insert("expected", self.expected.to_json());
        Node::Map(map)
    }
}

/// Um grupo da lista, aberto quando tem o projeto mostrado, com os seus projetos.
struct GroupEntry {
    id: String,
    name: String,
    open: bool,
    members: Vec<ListEntry>,
}

impl ToJson for GroupEntry {
    fn to_json(&self) -> Node {
        let mut map = Map::new();
        map.insert("id", self.id.to_json());
        map.insert("name", self.name.to_json());
        map.insert("open", Node::Bool(self.open));
        map.insert("members", self.members.to_json());
        Node::Map(map)
    }
}

/// O projeto mostrado: nome e endereço; os totais por grupo de despesa, nenhum quando nenhum grupo tem algo; o título
/// da lista de itens, os itens e os seus totais, esperado e usado.
struct Panel {
    id: String,
    name: String,
    href: String,
    totals: Option<Totals>,
    count: String,
    items: Vec<ItemRow>,
    expected: String,
    used: String,
}
json_record!(Panel {
    id,
    name,
    href,
    totals,
    count,
    items,
    expected,
    used
});

/// Os totais de um projeto por grupo de despesa, e de todos.
struct Totals {
    groups: Vec<TotalRow>,
    total: TotalRow,
}
json_record!(Totals { groups, total });

/// Uma linha dos totais: esperado, usado e o que sobra, `sign` a sua classe (`neg`, `pos` ou vazio); `width`, quanto
/// foi usado em porcentagem, até 100; `over`, usado além do esperado.
struct TotalRow {
    label: String,
    expected: String,
    used: String,
    balance: String,
    sign: String,
    width: String,
    over: bool,
}
json_record!(TotalRow {
    label,
    expected,
    used,
    balance,
    sign,
    width,
    over
});

/// Um item do projeto: a categoria, a descrição, o esperado e o usado, `none` quando nada.
struct ItemRow {
    id: String,
    category: String,
    name: String,
    description: String,
    expected: String,
    used: String,
    none: bool,
}
json_record!(ItemRow {
    id,
    category,
    name,
    description,
    expected,
    used,
    none
});

/// O formulário de um projeto: os valores de partida e os grupos, "sem grupo" primeiro.
struct ProjectForm {
    values: BTreeMap<String, String>,
    groups: Vec<Choice>,
}
json_record!(ProjectForm { values, groups });

/// Só os valores de partida de um formulário.
struct Values {
    values: BTreeMap<String, String>,
}
json_record!(Values { values });

/// O formulário de um item: os valores de partida, as categorias oferecidas e, na edição, os lançamentos no item.
struct ItemForm {
    values: BTreeMap<String, String>,
    accounts: Vec<Choice>,
    entries: Option<Vec<ItemEntry>>,
}
json_record!(ItemForm {
    values,
    accounts,
    entries
});

/// Um lançamento num item: o dia, a descrição e o valor.
struct ItemEntry {
    id: String,
    day: String,
    description: String,
    amount: String,
}
json_record!(ItemEntry {
    id,
    day,
    description,
    amount
});

/// Os lançamentos que ficaram num item depois de desligar um.
struct ItemEntries {
    entries: Vec<ItemEntry>,
}
json_record!(ItemEntries { entries });

/// A confirmação de uma exclusão: o que vai com ela, um parágrafo cada.
struct Confirmation {
    texts: Vec<String>,
}
json_record!(Confirmation { texts });

fn values<const N: usize>(pairs: [(&str, String); N]) -> Values {
    Values {
        values: pairs
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    }
}

// --------------------------------------------------------------------------------------------------------- os caminhos

/// O endereço de `project`, base das da sua janela (`/editar`, `/excluir`).
fn path(project: &Project) -> String {
    format!("{BASE}/{}", project.id)
}

/// O endereço da tela de `project`: os seus itens.
fn items_path(project: &Project) -> String {
    format!("{}/itens", path(project))
}

fn param<'a>(request: &'a WebRequest<'_>, name: &str) -> &'a str {
    request.path_param(name).unwrap_or_default()
}

impl ProjectApi {
    fn with_project(
        &self,
        request: &WebRequest<'_>,
        then: impl FnOnce(&Project) -> ProjectResult<Response>,
    ) -> ProjectResult<Response> {
        match self.projects.find(param(request, "id"))? {
            Some(project) => then(&project),
            None => Ok(super::gone()),
        }
    }

    fn with_group(
        &self,
        request: &WebRequest<'_>,
        then: impl FnOnce(&ProjectGroup) -> ProjectResult<Response>,
    ) -> ProjectResult<Response> {
        match self.groups.find(param(request, "group"))? {
            Some(group) => then(&group),
            None => Ok(super::gone()),
        }
    }

    /// O item do caminho, se ainda existe e é de `project`.
    fn with_item(
        &self,
        request: &WebRequest<'_>,
        then: impl FnOnce(&Project, &ProjectItem) -> ProjectResult<Response>,
    ) -> ProjectResult<Response> {
        self.with_project(request, |project| {
            match self
                .projects
                .item(param(request, "item"))?
                .filter(|item| item.project == *project)
            {
                Some(item) => then(project, &item),
                None => Ok(super::gone()),
            }
        })
    }

    // ------------------------------------------------------------------------------------------------------- a tela

    /// Os projetos na ordem da lista: os sem grupo primeiro, então os de cada grupo.
    fn ordered(
        &self,
        groups: &[ProjectGroup],
        memberships: &HashMap<String, ProjectGroup>,
    ) -> ProjectResult<Vec<Project>> {
        let mut list = self.projects.projects()?;
        list.sort_by_key(|project| {
            memberships.get(&project.id).map_or(-1, |group| {
                groups
                    .iter()
                    .position(|other| other == group)
                    .map_or(-1, |index| i64::try_from(index).unwrap_or(i64::MAX))
            })
        });
        Ok(list)
    }

    /// A lista, e o projeto do caminho, ou o primeiro; o seu endereço substitui o pedido.
    fn open(&self, request: &WebRequest<'_>) -> ProjectResult<Response> {
        let groups = self.groups.groups()?;
        let memberships = self.reports.memberships()?;
        let list = self.ordered(&groups, &memberships)?;
        let id = param(request, "id");
        let shown = list
            .iter()
            .find(|project| project.id == id)
            .or_else(|| list.first());
        let expected = self.reports.expected()?;
        let entry = |project: &Project| entry(project, shown, &expected);
        let ungrouped = list
            .iter()
            .filter(|project| !memberships.contains_key(&project.id))
            .map(entry)
            .collect();
        let grouped = groups
            .iter()
            .map(|group| {
                let members: Vec<&Project> = list
                    .iter()
                    .filter(|project| memberships.get(&project.id) == Some(group))
                    .collect();
                GroupEntry {
                    id: group.id.clone(),
                    name: group.name.clone(),
                    open: shown.is_some_and(|shown| members.contains(&shown)),
                    members: members.into_iter().map(entry).collect(),
                }
            })
            .collect();
        let panel = shown.map(|project| self.panel(project)).transpose()?;
        Ok(super::ok(&ProjectsPage {
            address: shown.map_or_else(|| BASE.to_owned(), items_path),
            ungrouped,
            groups: grouped,
            panel,
        }))
    }

    fn panel(&self, project: &Project) -> ProjectResult<Panel> {
        let report = self.reports.report(project)?;
        let items = &report.items;
        let linked = items.iter().filter(|line| line.entries > 0).count();
        let count = if items.is_empty() {
            string("forms.item.list_title", &[])
        } else {
            string(
                "forms.item.list_count",
                &[items.len().to_string().into(), linked.to_string().into()],
            )
        };
        Ok(Panel {
            id: project.id.clone(),
            name: project.name.clone(),
            href: items_path(project),
            totals: totals(&report),
            count,
            items: items.iter().map(item_row).collect(),
            expected: money(sum(items.iter().map(|line| line.item.expected))),
            used: money(sum(items.iter().map(|line| line.used))),
        })
    }

    // ------------------------------------------------------------------------------------------------------ projeto

    fn group_options(&self) -> ProjectResult<Vec<Choice>> {
        let none = Choice {
            value: String::new(),
            label: string("forms.project.group.none", &[]),
        };
        Ok(std::iter::once(none)
            .chain(self.groups.groups()?.into_iter().map(|group| Choice {
                value: group.id,
                label: group.name,
            }))
            .collect())
    }

    fn new_project(&self, _: &WebRequest<'_>) -> ProjectResult<Response> {
        Ok(super::ok(&ProjectForm {
            values: values([(NAME, String::new()), (GROUP_FIELD, String::new())]).values,
            groups: self.group_options()?,
        }))
    }

    fn project_edition(&self, request: &WebRequest<'_>) -> ProjectResult<Response> {
        self.with_project(request, |project| {
            let owner = self
                .reports
                .memberships()?
                .remove(&project.id)
                .map(|group| group.id)
                .unwrap_or_default();
            Ok(super::ok(&ProjectForm {
                values: values([(NAME, project.name.clone()), (GROUP_FIELD, owner)]).values,
                groups: self.group_options()?,
            }))
        })
    }

    /// Cria um projeto, ou regrava `original`, e o põe no grupo enviado.
    fn project(
        &self,
        request: &WebRequest<'_>,
        original: Option<&Project>,
    ) -> ProjectResult<Response> {
        let body = JsonBody::of(request);
        if !body.valid() {
            return Ok(super::invalid_field(
                GENERAL,
                string("forms.common.invalid", &[]),
            ));
        }
        let name = body.value(NAME);
        if name.trim().is_empty() {
            return Ok(super::invalid_field(
                NAME,
                string("forms.common.required", &[]),
            ));
        }
        let written = match original {
            None => self.projects.create(&name),
            Some(original) => self.projects.update(original, &name),
        };
        let project = match written {
            Ok(project) => project,
            Err(error) => return Ok(super::refused(&error, PROJECT_RULES)),
        };
        let group = self.groups.find(&body.value(GROUP_FIELD))?;
        self.groups.assign(&project, group.as_ref())?;
        let key = if original.is_none() {
            "forms.project.created"
        } else {
            "forms.project.updated"
        };
        Ok(super::written(
            Notice {
                href: Some(items_path(&project)),
                link: Some(string("forms.project.see", &[])),
                ..Notice::info(string(key, &[project.name.as_str().into()]))
            },
            None,
        ))
    }

    fn project_deletion(&self, project: &Project) -> ProjectResult<Response> {
        let count = self.reports.transactions(project)?;
        let confirm = if self.projects.items(project)?.is_empty() {
            "forms.project.delete_confirm"
        } else {
            "forms.project.delete_confirm_items"
        };
        let mut texts = vec![string(confirm, &[project.name.as_str().into()])];
        if count != 0 {
            texts.push(string(
                "forms.project.delete_transactions",
                &[count.to_string().into()],
            ));
        }
        Ok(super::ok(&Confirmation { texts }))
    }

    fn delete_project(&self, project: &Project) -> ProjectResult<Response> {
        written_or_gone(
            self.projects.delete(project),
            string("forms.project.deleted", &[project.name.as_str().into()]),
        )
    }

    /// Põe o projeto do caminho no grupo enviado, ou em nenhum, como um arrasto na lista.
    fn move_project(&self, request: &WebRequest<'_>) -> ProjectResult<Response> {
        let body = JsonBody::of(request);
        self.with_project(request, |project| {
            let id = body.value(GROUP_FIELD);
            let group = self.groups.find(&id)?;
            if !body.valid() || group.is_none() && !id.is_empty() {
                return Ok(super::gone());
            }
            let notice = match &group {
                None => string("forms.project.group.left", &[project.name.as_str().into()]),
                Some(group) => string(
                    "forms.project.group.moved",
                    &[project.name.as_str().into(), group.name.as_str().into()],
                ),
            };
            written_or_gone(self.groups.assign(project, group.as_ref()), notice)
        })
    }

    // -------------------------------------------------------------------------------------------------------- grupo

    fn group(
        &self,
        request: &WebRequest<'_>,
        original: Option<&ProjectGroup>,
    ) -> ProjectResult<Response> {
        let body = JsonBody::of(request);
        if !body.valid() {
            return Ok(super::invalid_field(
                GENERAL,
                string("forms.common.invalid", &[]),
            ));
        }
        let name = body.value(NAME);
        if name.trim().is_empty() {
            return Ok(super::invalid_field(
                NAME,
                string("forms.common.required", &[]),
            ));
        }
        let (written, key) = match original {
            None => (self.groups.create(&name), "forms.project.group.created"),
            Some(original) => (
                self.groups.update(original, &name),
                "forms.project.group.updated",
            ),
        };
        Ok(match written {
            Ok(group) => super::written(
                Notice::info(string(key, &[group.name.as_str().into()])),
                None,
            ),
            Err(error) => super::refused(&error, GROUP_RULES),
        })
    }

    fn delete_group(&self, group: &ProjectGroup) -> ProjectResult<Response> {
        written_or_gone(
            self.groups.delete(group),
            string("forms.project.group.deleted", &[group.name.as_str().into()]),
        )
    }

    // --------------------------------------------------------------------------------------------------------- item

    fn item_form(
        &self,
        values: BTreeMap<String, String>,
        item: Option<&ProjectItem>,
    ) -> ProjectResult<ItemForm> {
        let accounts = self
            .projects
            .categories()?
            .iter()
            .map(|account| Choice {
                value: account.id.clone(),
                label: category(account),
            })
            .collect();
        let entries = item.map(|item| self.entries(item)).transpose()?;
        Ok(ItemForm {
            values,
            accounts,
            entries,
        })
    }

    fn entries(&self, item: &ProjectItem) -> ProjectResult<Vec<ItemEntry>> {
        Ok(self
            .reports
            .entries(item)?
            .into_iter()
            .map(|entry| ItemEntry {
                id: entry.transaction,
                day: format!(
                    "{:02}/{:02}/{:04}",
                    entry.date.day(),
                    entry.date.month(),
                    entry.date.year()
                ),
                description: entry.description,
                amount: money(entry.amount),
            })
            .collect())
    }

    /// Cria um item de `project`, ou regrava `original`; cada recusa ao lado do seu campo.
    fn item(
        &self,
        request: &WebRequest<'_>,
        project: &Project,
        original: Option<&ProjectItem>,
    ) -> ProjectResult<Response> {
        let body = JsonBody::of(request);
        if !body.valid() {
            return Ok(super::invalid_field(
                GENERAL,
                string("forms.common.invalid", &[]),
            ));
        }
        let description = body.value(DESCRIPTION).trim().to_owned();
        let mut errors = BTreeMap::new();
        if description.is_empty() {
            errors.insert(DESCRIPTION.to_owned(), string("forms.common.required", &[]));
        }
        let chosen = body.value(ACCOUNT).trim().to_owned();
        let account = self
            .projects
            .categories()?
            .into_iter()
            .find(|account| account.id == chosen);
        if account.is_none() {
            errors.insert(ACCOUNT.to_owned(), required_or_invalid(&chosen));
        }
        let typed = body.value(EXPECTED).trim().to_owned();
        let expected = br_commons::money::parse(&typed, &separators())
            .ok()
            .filter(|amount| amount.is_positive());
        if expected.is_none() {
            errors.insert(EXPECTED.to_owned(), required_or_invalid(&typed));
        }
        let (Some(account), Some(expected), true) = (account, expected, errors.is_empty()) else {
            return Ok(super::invalid(errors));
        };
        let (written, key) = match original {
            None => (
                self.projects
                    .create_item(project, &account, &description, expected),
                "forms.item.created",
            ),
            Some(original) => (
                self.projects
                    .update_item(original, &account, &description, expected),
                "forms.item.updated",
            ),
        };
        Ok(match written {
            Ok(item) => super::written(
                Notice::info(string(key, &[item.description.as_str().into()])),
                None,
            ),
            Err(error) => super::refused(&error, ITEM_RULES),
        })
    }

    /// Tira um lançamento do item e do projeto: os lançamentos que ficam no item.
    fn unlink(&self, request: &WebRequest<'_>) -> ProjectResult<Response> {
        self.with_item(request, |_, item| {
            match self.projects.unlink(item, param(request, "entry")) {
                Ok(()) => Ok(super::ok(&ItemEntries {
                    entries: self.entries(item)?,
                })),
                Err(error @ BusinessError::Infrastructure(_)) => Err(error),
                Err(_) => Ok(super::gone()),
            }
        })
    }

    fn item_deletion(&self, item: &ProjectItem) -> ProjectResult<Response> {
        let entries = self.reports.entries(item)?.len();
        let mut texts = vec![string(
            "forms.item.delete_confirm",
            &[item.description.as_str().into()],
        )];
        match entries {
            0 => {}
            1 => texts.push(string("forms.item.delete_entry", &[])),
            many => texts.push(string(
                "forms.item.delete_entries",
                &[many.to_string().into()],
            )),
        }
        Ok(super::ok(&Confirmation { texts }))
    }

    fn delete_item(&self, item: &ProjectItem) -> ProjectResult<Response> {
        written_or_gone(
            self.projects.delete_item(item),
            string("forms.item.deleted", &[item.description.as_str().into()]),
        )
    }
}

/// A escrita feita, com `text`; o que sumiu no meio, o seu aviso.
fn written_or_gone(done: ProjectResult<()>, text: String) -> ProjectResult<Response> {
    match done {
        Ok(()) => Ok(super::written(Notice::info(text), None)),
        Err(error @ BusinessError::Infrastructure(_)) => Err(error),
        Err(_) => Ok(super::gone()),
    }
}

fn required_or_invalid(typed: &str) -> String {
    let key = if typed.is_empty() {
        "forms.common.required"
    } else {
        "forms.common.invalid"
    };
    string(key, &[])
}

fn entry(
    project: &Project,
    shown: Option<&Project>,
    expected: &HashMap<String, MonetaryAmount>,
) -> ListEntry {
    let name = &project.name;
    ListEntry {
        id: project.id.clone(),
        name: name.clone(),
        href: items_path(project),
        target: format!("{}/grupo", path(project)),
        current: shown == Some(project),
        title: if name.chars().count() > LIST_NAME_MAX {
            name.clone()
        } else {
            String::new()
        },
        expected: money(
            expected
                .get(&project.id)
                .copied()
                .unwrap_or(MonetaryAmount::ZERO),
        ),
    }
}

fn totals(report: &ProjectItemsReport) -> Option<Totals> {
    if report.groups.is_empty() {
        return None;
    }
    let expected = sum(report.groups.iter().map(|line| line.expected));
    let used = sum(report.groups.iter().map(|line| line.used));
    Some(Totals {
        groups: report
            .groups
            .iter()
            .map(|line| total(line.group.name.clone(), line.expected, line.used))
            .collect(),
        total: total(string("forms.item.total", &[]), expected, used),
    })
}

fn total(label: String, expected: MonetaryAmount, used: MonetaryAmount) -> TotalRow {
    let balance = expected - used;
    let sign = match balance.signum() {
        -1 => "neg",
        1 => "pos",
        _ => "",
    };
    TotalRow {
        label,
        expected: money(expected),
        used: money(used),
        balance: money(balance),
        sign: sign.to_owned(),
        width: width(expected, used),
        over: used > expected,
    }
}

/// Quanto de `expected` foi usado, em porcentagem inteira (meio para cima, longe do zero), até 100 (`ProjectUsage`).
fn width(expected: MonetaryAmount, used: MonetaryAmount) -> String {
    let divisor = expected.minor().max(100);
    let product = used.minor() * 100;
    let (quotient, remainder) = (product / divisor, product % divisor);
    let share = if remainder.abs() * 2 >= divisor {
        quotient + product.signum()
    } else {
        quotient
    };
    share.min(100).to_string()
}

fn item_row(line: &ProjectItemLine) -> ItemRow {
    let item = &line.item;
    let description = if line.entries > 1 {
        format!(
            "{} ({})",
            item.description,
            string(
                "forms.item.entries_short",
                &[line.entries.to_string().into()]
            )
        )
    } else {
        item.description.clone()
    };
    ItemRow {
        id: item.id.clone(),
        category: category(&item.account),
        name: item.description.clone(),
        description,
        expected: money(item.expected),
        used: money(line.used),
        none: line.used.is_zero(),
    }
}

/// Os valores do formulário de `item`.
fn item_values(item: &ProjectItem) -> BTreeMap<String, String> {
    BTreeMap::from([
        (DESCRIPTION.to_owned(), item.description.clone()),
        (ACCOUNT.to_owned(), item.account.id.clone()),
        (EXPECTED.to_owned(), money(item.expected)),
    ])
}

/// Como uma conta é oferecida: o nome, precedido do grupo quando pende de um (`Moradia › aluguél`).
fn category(account: &Account) -> String {
    match account.group() {
        Some(group) if group != account => format!("{} › {}", group.name, account.name),
        _ => account_label(account),
    }
}

fn sum(amounts: impl Iterator<Item = MonetaryAmount>) -> MonetaryAmount {
    amounts.fold(MonetaryAmount::ZERO, |sum, amount| sum + amount)
}

#[cfg(test)]
mod tests;
