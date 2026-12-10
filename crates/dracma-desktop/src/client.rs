//! Cliente da API JSON do servidor: leituras, escritas e a tradução dos erros (`ProblemDetail`, recusas 422, "não existe mais")
//! para algo que a tela mostra. Só interpreta o JSON atual do servidor; não o altera.

pub(crate) mod budget;
pub(crate) mod importing;
pub(crate) mod new_entry;
pub(crate) mod projects;
pub(crate) mod rules;

use br_commons::lang::json;
use br_commons::protocol::http::{HttpClient, MediaType};
use br_commons::serializer::{Map, Node};
use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

/// Falha de uma chamada à API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    /// Sem conexão com o servidor (recusada, tempo esgotado, URL inválida).
    Offline(String),
    /// O servidor recusou: status e o `ProblemDetail` (`title`, `detail`).
    Refused {
        /// Código HTTP.
        status: u16,
        /// Nome do status.
        title: String,
        /// Detalhe legível.
        detail: String,
    },
    /// O que se pediu não existe mais (404 com aviso): o texto do aviso.
    Gone(String),
    /// Resposta que não é o JSON esperado.
    Malformed(String),
}

impl ApiError {
    /// Título curto para o aviso da tela.
    pub fn title(&self) -> String {
        match self {
            Self::Offline(_) => "Servidor indisponível".to_owned(),
            Self::Refused { status, title, .. } => format!("{status} {title}"),
            Self::Gone(_) => "Não existe mais".to_owned(),
            Self::Malformed(_) => "Resposta inesperada".to_owned(),
        }
    }

    /// Explicação para o aviso da tela.
    pub fn detail(&self) -> &str {
        match self {
            Self::Offline(cause) | Self::Malformed(cause) | Self::Gone(cause) => cause,
            Self::Refused { detail, .. } => detail,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.title(), self.detail())
    }
}

/// O congelamento (inativação) de uma conta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freeze {
    /// Ativa.
    None,
    /// Inativada por si mesma: pode ser reativada.
    Own,
    /// Inativa porque uma conta acima dela está inativa.
    Inherited,
}

/// Uma conta do plano de contas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// Identificador.
    pub id: String,
    /// Identificador da conta pai (vazio na raiz).
    pub parent: String,
    /// Nível na árvore (0 = raiz).
    pub depth: usize,
    /// Nome.
    pub name: String,
    /// Nome mostrado na árvore.
    pub label: String,
    /// Tem contas abaixo (mostra o recolher/expandir)?
    pub branch: bool,
    /// Nome do tipo (`Ativo`, `Despesa`...).
    pub kind: String,
    /// Inativa (ela mesma ou herdado)?
    pub inactive: bool,
    /// É um grupo (aceita subcontas)?
    pub group: bool,
    /// Pode ser editada, inativada e excluída?
    pub editable: bool,
    /// Congelamento.
    pub freeze: Freeze,
}

/// Uma opção de lista: o valor enviado e o texto mostrado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opt {
    /// Valor enviado.
    pub value: String,
    /// Texto mostrado.
    pub label: String,
}

/// O formulário de uma conta: valores iniciais e as listas de tipo e de conta pai.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Form {
    /// Valores iniciais por campo (`name`, `type`, `parent`).
    pub values: HashMap<String, String>,
    /// Tipos de conta.
    pub types: Vec<Opt>,
    /// Contas que podem ser a pai.
    pub parents: Vec<Opt>,
}

/// A confirmação de uma exclusão: o que vai junto e para onde os lançamentos podem ir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deletion {
    /// Caminho da conta.
    pub path: String,
    /// Caminhos das subcontas que também saem.
    pub below: Vec<String>,
    /// Quantos lançamentos a conta tem.
    pub transactions: u64,
    /// Contas para onde os lançamentos podem ir.
    pub targets: Vec<Opt>,
}

/// Gravidade de um aviso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Informação (gravou).
    Info,
    /// Atenção (o item não existe mais...).
    Warning,
    /// Falha da chamada (o servidor não respondeu, resposta inesperada).
    Error,
}

/// O aviso que a API devolve a cada escrita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Gravidade.
    pub level: Level,
    /// Texto.
    pub text: String,
}

/// O resultado de uma escrita aceita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// O aviso a mostrar.
    pub notice: Notice,
    /// O que mudou (a tela destaca), se houver.
    pub changed: Option<String>,
    /// A tela atrás deve ler de novo?
    pub reload: bool,
}

/// Uma escrita que não foi aceita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// Formulário recusado: a mensagem de cada campo (`""` para o formulário todo).
    Refused(HashMap<String, String>),
    /// Falha da chamada.
    Failed(ApiError),
}

/// A configuração da interface: tempos em segundos e os limites aceitos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Valores por campo (`aviso`, `destaque`).
    pub values: HashMap<String, String>,
    /// Menor valor aceito.
    pub min: u32,
    /// Maior valor aceito.
    pub max: u32,
}

impl Settings {
    /// Os segundos do campo `name`, ou `fallback` se faltar ou não for número.
    pub fn seconds(&self, name: &str, fallback: u32) -> u32 {
        self.values
            .get(name)
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(fallback)
    }
}

/// O cliente da API.
#[derive(Debug, Clone)]
pub struct Api {
    base: String,
    client: HttpClient,
}

/// A lista em `key` (vazia se não houver).
pub(crate) fn list<'a>(node: &'a Node, key: &str) -> &'a [Node] {
    node.get(key).and_then(Node::as_list).unwrap_or_default()
}

pub(crate) fn text_of(node: Option<&Node>, key: &str) -> String {
    node.and_then(|node| node.get(key))
        .and_then(Node::scalar_text)
        .unwrap_or_default()
}

pub(crate) fn options_of(node: Option<&Node>, key: &str) -> Vec<Opt> {
    node.and_then(|node| node.get(key))
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .map(|option| Opt {
            value: text_of(Some(option), "value"),
            label: text_of(Some(option), "label"),
        })
        .collect()
}

fn written_of(tree: &Node) -> Option<Written> {
    let notice = tree.get("notice")?;
    let level = if text_of(Some(notice), "level") == "warning" {
        Level::Warning
    } else {
        Level::Info
    };
    let changed = text_of(Some(tree), "changed");
    Some(Written {
        notice: Notice {
            level,
            text: text_of(Some(notice), "text"),
        },
        changed: (!changed.is_empty()).then_some(changed),
        reload: text_of(Some(tree), "reload") != "false",
    })
}

impl Api {
    /// Cliente de `base` (URL sem barra final) com tempo limite de 5 s.
    pub fn new(base: &str) -> Self {
        Self {
            base: base.to_owned(),
            client: HttpClient::new().timeout(Duration::from_secs(5)),
        }
    }

    /// `GET /api{path}` como árvore JSON.
    ///
    /// # Errors
    /// [`ApiError`] por falha de rede, recusa do servidor, item que não existe mais ou corpo que não é JSON.
    pub fn get(&self, path: &str) -> Result<Node, ApiError> {
        self.get_with(path, &[])
    }

    /// Como [`Api::get`], com cabeçalhos extras (o `Periodo` das telas periódicas).
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn get_with(&self, path: &str, headers: &[(&str, &str)]) -> Result<Node, ApiError> {
        let response = self
            .client
            .send("GET", &format!("{}/api{path}", self.base), headers, &[])
            .map_err(ApiError::Offline)?;
        let status = response.status();
        let tree = json::tree(&response.text());
        if !(200..300).contains(&status) {
            let problem = tree.ok().flatten();
            if status == 404
                && let Some(written) = problem.as_ref().and_then(written_of)
            {
                return Err(ApiError::Gone(written.notice.text));
            }
            let field = |key: &str| {
                let value = text_of(problem.as_ref(), key);
                (!value.is_empty()).then_some(value)
            };
            return Err(ApiError::Refused {
                status,
                title: field("title").unwrap_or_else(|| response.reason().to_owned()),
                detail: field("detail").unwrap_or_default(),
            });
        }
        tree.map_err(|e| ApiError::Malformed(e.to_string()))?
            .ok_or_else(|| ApiError::Malformed("corpo vazio".to_owned()))
    }

    /// `POST /api{path}` com `fields` como objeto JSON. "Não existe mais" (404 com aviso) é uma escrita aceita, de aviso de atenção.
    ///
    /// # Errors
    /// [`WriteError::Refused`] se o formulário foi recusado (422); [`WriteError::Failed`] nos demais casos.
    pub fn post(&self, path: &str, fields: &[(&str, &str)]) -> Result<Written, WriteError> {
        let mut object = Map::new();
        for (name, value) in fields {
            let text = Node::Text((*value).to_owned());
            // Nome repetido (várias linhas retiradas, vários estornos) vira lista, como a web envia.
            let merged = match object.get(name).cloned() {
                Some(Node::List(mut list)) => {
                    list.push(text);
                    Node::List(list)
                }
                Some(first) => Node::List(vec![first, text]),
                None => text,
            };
            object.insert(*name, merged);
        }
        let body = json::write(&Node::Map(object))
            .map_err(|e| WriteError::Failed(ApiError::Malformed(e.to_string())))?;
        let response = self
            .client
            .post(
                &format!("{}/api{path}", self.base),
                MediaType::ApplicationJson,
                body.as_bytes(),
            )
            .map_err(|e| WriteError::Failed(ApiError::Offline(e)))?;
        let status = response.status();
        let tree = json::tree(&response.text()).ok().flatten();
        if status == 422 {
            let mut errors: HashMap<String, String> = tree
                .as_ref()
                .and_then(|tree| tree.get("errors"))
                .and_then(Node::as_map)
                .map(|map| {
                    map.iter()
                        .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                        .collect()
                })
                .unwrap_or_default();
            // Os lançamentos recusam com `reasons`: [{field, message}]; o que não é de um campo vai junto, no formulário todo.
            for reason in tree
                .as_ref()
                .and_then(|tree| tree.get("reasons"))
                .and_then(Node::as_list)
                .unwrap_or_default()
            {
                let (field, message) = (
                    text_of(Some(reason), "field"),
                    text_of(Some(reason), "message"),
                );
                errors
                    .entry(field)
                    .and_modify(|text| {
                        text.push(' ');
                        text.push_str(&message);
                    })
                    .or_insert(message);
            }
            return Err(WriteError::Refused(errors));
        }
        let accepted = (200..300).contains(&status) || status == 404;
        if accepted && let Some(written) = tree.as_ref().and_then(written_of) {
            return Ok(written);
        }
        Err(WriteError::Failed(ApiError::Refused {
            status,
            title: response.reason().to_owned(),
            detail: text_of(tree.as_ref(), "detail"),
        }))
    }

    /// `POST /api{path}` cuja resposta é um dado, não um aviso (desvincular um lançamento de um item): devolve o corpo lido.
    ///
    /// # Errors
    /// Como [`Api::get`] (o servidor recusou, ou a chamada falhou).
    pub fn post_data(&self, path: &str) -> Result<Node, ApiError> {
        let response = self
            .client
            .post(
                &format!("{}/api{path}", self.base),
                MediaType::ApplicationJson,
                b"{}",
            )
            .map_err(ApiError::Offline)?;
        let status = response.status();
        let tree = json::tree(&response.text()).ok().flatten();
        if status == 404 {
            return Err(ApiError::Gone(text_of(
                tree.as_ref().and_then(|tree| tree.get("notice")),
                "text",
            )));
        }
        if !(200..300).contains(&status) {
            return Err(ApiError::Refused {
                status,
                title: response.reason().to_owned(),
                detail: text_of(tree.as_ref(), "detail"),
            });
        }
        tree.ok_or_else(|| ApiError::Malformed("corpo vazio".to_owned()))
    }

    /// `POST /api{path}` em `multipart/form-data`: o arquivo `file` (nome e conteúdo) no campo `field` e os campos de texto
    /// `fields`. Devolve o corpo da resposta aceita (a importação devolve o lote lido).
    ///
    /// # Errors
    /// [`WriteError::Refused`] se o servidor recusou (422, com o erro de cada campo); [`WriteError::Failed`] nos demais casos.
    pub fn upload(
        &self,
        path: &str,
        field: &str,
        file: (&str, &[u8]),
        fields: &[(&str, &str)],
    ) -> Result<Node, WriteError> {
        let (body, boundary) = multipart(field, file, fields);
        let response = self
            .client
            .clone()
            .timeout(Duration::from_secs(60))
            .send(
                "POST",
                &format!("{}/api{path}", self.base),
                &[(
                    "Content-Type",
                    &format!("multipart/form-data; boundary={boundary}"),
                )],
                &body,
            )
            .map_err(|e| WriteError::Failed(ApiError::Offline(e)))?;
        let status = response.status();
        let tree = json::tree(&response.text()).ok().flatten();
        if status == 422 {
            let errors = tree
                .as_ref()
                .and_then(|tree| tree.get("errors"))
                .and_then(Node::as_map)
                .map(|map| {
                    map.iter()
                        .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                        .collect()
                })
                .unwrap_or_default();
            return Err(WriteError::Refused(errors));
        }
        match tree {
            Some(tree) if (200..300).contains(&status) => Ok(tree),
            tree => Err(WriteError::Failed(ApiError::Refused {
                status,
                title: response.reason().to_owned(),
                detail: text_of(tree.as_ref(), "detail"),
            })),
        }
    }

    /// `GET /api/contas`: o plano de contas em ordem de árvore.
    ///
    /// # Errors
    /// Como [`Api::get`], mais [`ApiError::Malformed`] se faltar `rows`.
    pub fn accounts(&self) -> Result<Vec<Account>, ApiError> {
        accounts_of(&self.get("/contas")?)
    }

    /// Um formulário de conta: `/contas/novo`, `/contas/{id}/novo` (subconta) ou `/contas/{id}/editar`.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn account_form(&self, path: &str) -> Result<Form, ApiError> {
        let tree = self.get(path)?;
        let values = tree
            .get("values")
            .and_then(Node::as_map)
            .map(|map| {
                map.iter()
                    .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Form {
            values,
            types: options_of(Some(&tree), "types"),
            parents: options_of(Some(&tree), "parents"),
        })
    }

    /// `GET /api{address}` do extrato (`/extrato` ou `/extrato/{seleção}`) no mês `month` (cabeçalho `Periodo`, `yyyyMM`).
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn statement(&self, address: &str, month: &str) -> Result<StatementView, ApiError> {
        statement_of(&self.get_with(address, &[("Periodo", month)])?)
    }

    /// `GET /api/parcelamentos` no mês `month` (cabeçalho `Periodo`, `yyyyMM`): as compras parceladas com parcela no mês.
    ///
    /// # Errors
    /// Como [`Api::get`].
    /// Lê `GET /api{path}` de um relatório (`/evolucao?ano=…` ou `/patrimonio?ano=…`).
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn report(&self, path: &str) -> Result<Report, ApiError> {
        Ok(report_of(&self.get(path)?))
    }

    /// Lê a janela de um valor, no endereço (`href`) que o relatório deu.
    ///
    /// # Errors
    /// Como [`Api::get`]; `Gone` se o valor não existe mais.
    pub fn drill(&self, href: &str) -> Result<Drill, ApiError> {
        Ok(drill_of(&self.get(href)?))
    }

    pub fn installments(&self, month: &str) -> Result<Installments, ApiError> {
        Ok(installments_of(
            &self.get_with("/parcelamentos", &[("Periodo", month)])?,
        ))
    }

    /// `GET /api/lancamento/itens?project=`: os itens que um projeto oferece a uma linha ("Nenhum item" e "Novo item" primeiro).
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn project_items(&self, project: &str) -> Result<Vec<Opt>, ApiError> {
        let tree = self.get(&format!("/lancamento/itens?project={project}"))?;
        Ok(tree
            .as_list()
            .unwrap_or_default()
            .iter()
            .map(|option| Opt {
                value: text_of(Some(option), "value"),
                label: text_of(Some(option), "label"),
            })
            .collect())
    }

    /// `GET /api/lancamento/{id}`: os detalhes de um lançamento.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn entry(&self, id: &str) -> Result<Entry, ApiError> {
        Ok(entry_of(&self.get(&format!("/lancamento/{id}"))?))
    }

    /// `GET /api/lancamento/{id}/excluir`: o texto da confirmação da exclusão.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn entry_deletion(&self, id: &str) -> Result<String, ApiError> {
        Ok(text_of(
            Some(&self.get(&format!("/lancamento/{id}/excluir"))?),
            "text",
        ))
    }

    /// `GET /api/configuracao`: os tempos da interface.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn settings(&self) -> Result<Settings, ApiError> {
        let tree = self.get("/configuracao")?;
        let values = tree
            .get("values")
            .and_then(Node::as_map)
            .map(|map| {
                map.iter()
                    .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Settings {
            values,
            min: text_of(Some(&tree), "min").parse().unwrap_or(1),
            max: text_of(Some(&tree), "max").parse().unwrap_or(60),
        })
    }

    /// `GET /api/contas/{id}/excluir`: o que a exclusão leva junto.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn deletion(&self, id: &str) -> Result<Deletion, ApiError> {
        let tree = self.get(&format!("/contas/{id}/excluir"))?;
        Ok(Deletion {
            path: text_of(Some(&tree), "path"),
            below: tree
                .get("below")
                .and_then(Node::as_list)
                .unwrap_or_default()
                .iter()
                .filter_map(Node::scalar_text)
                .collect(),
            transactions: text_of(Some(&tree), "transactions").parse().unwrap_or(0),
            targets: options_of(Some(&tree), "targets"),
        })
    }
}

/// Onde a parcela está na compra: a primeira, a última ou uma do meio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Primeira parcela (começando).
    First,
    /// Última parcela (acabando).
    Last,
    /// Qualquer outra.
    Middle,
}

/// O selo de parcela de uma linha (`3/12`), com a dica e a posição na compra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    /// Texto (`3/12`).
    pub label: String,
    /// Dica (`Primeira parcela`, `Última parcela` ou vazia).
    pub hint: String,
    /// Posição na compra.
    pub mark: Mark,
}

/// Um valor em dinheiro: o texto da API (`-R$ 1.594,53`) e se é negativo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Money {
    /// Texto pronto para mostrar.
    pub text: String,
    /// Valor negativo (cor de saída)?
    pub negative: bool,
    /// Valor zero?
    pub zero: bool,
}

/// Um resumo do extrato: saldo inicial, entradas, saídas e saldo final.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Summary {
    /// Saldo inicial.
    pub opening: Money,
    /// Entradas.
    pub increases: Money,
    /// Saídas.
    pub decreases: Money,
    /// Saldo final.
    pub closing: Money,
}

/// Uma conta que se pode marcar no extrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Marcada?
    pub checked: bool,
    /// Única mostrada (vinda de um clique no nome)?
    pub current: bool,
}

/// As contas de um tipo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickGroup {
    /// Nome do tipo.
    pub kind: String,
    /// Contas do tipo.
    pub accounts: Vec<Pick>,
}

/// Um lançamento do extrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Identificador.
    pub id: String,
    /// Data (`dd/mm/aaaa`).
    pub day: String,
    /// Conta da linha.
    pub own: String,
    /// Caminho das contrapartes; vazio é movimento interno.
    pub counterparts: Option<String>,
    /// Selo de parcela: texto e dica.
    pub badge: Option<Badge>,
    /// Estorno: `whole` ou `partial`.
    pub reversal: Option<String>,
    /// Planejado (ainda não realizado)?
    pub planned: bool,
    /// Projeto dono.
    pub project: Option<String>,
    /// Descrição.
    pub description: String,
    /// Valor.
    pub value: Money,
    /// Ações liberadas: `all`, `edit` ou `none`.
    pub actions: String,
    /// Por que as ações estão bloqueadas.
    pub locked: Option<String>,
}

/// Um valor de relatório: o texto (vazio = traço), o sinal, a participação na receita, a marca (`better`, `worse`…) e o endereço
/// da janela que mostra do que ele é feito (vazio se não abre).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cell {
    pub text: String,
    pub negative: bool,
    pub share: String,
    pub mark: String,
    pub href: String,
}

/// Uma linha de relatório (uma conta): os valores de cada mês, o total (ou a variação) e a média.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportRow {
    pub id: String,
    pub parent: String,
    pub depth: usize,
    pub label: String,
    pub branch: bool,
    /// `income` ou `expense`.
    pub kind: String,
    pub cells: Vec<Cell>,
    pub total: Cell,
    pub average: Option<Cell>,
}

/// O que os filtros de um relatório oferecem e o que está escolhido.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filters {
    pub year: i32,
    pub month: i32,
    pub span: i32,
    pub years: Vec<i32>,
    pub spans: Vec<i32>,
    pub month_names: Vec<String>,
}

/// Um relatório (evolução ou patrimônio): filtros, meses, a linha de total (só o patrimônio) e as contas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub caption: String,
    pub planned: bool,
    pub filters: Filters,
    pub months: Vec<String>,
    /// O patrimônio no fim de cada mês (vazio na evolução).
    pub total: Vec<Cell>,
    /// A variação do patrimônio no período.
    pub change: Option<Cell>,
    pub rows: Vec<ReportRow>,
}

/// Uma transação que compõe um valor da evolução.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryItem {
    pub id: String,
    pub day: String,
    pub description: String,
    pub realized: bool,
    pub amount: Cell,
}

/// A janela de um valor de relatório: o que o compõe.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // um só valor por vez, aberto numa janela
pub enum Drill {
    /// Evolução: as transações e o total.
    Entries {
        heading: String,
        items: Vec<EntryItem>,
        total: Cell,
    },
    /// Patrimônio: saldo anterior, entradas, saídas, saldo final e as linhas do período.
    Movements {
        heading: String,
        liability: bool,
        previous: Cell,
        captured: Cell,
        amortized: Cell,
        balance: Cell,
        lines: Vec<Line>,
    },
}

/// Os parcelamentos do mês: o que a tela diz, os totais e as linhas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installments {
    /// O que a tela diz do mês (`Parcelas vigentes em …`).
    pub caption: String,
    /// Quantas transações parceladas (texto da API).
    pub count: String,
    /// Total do mês.
    /// O que entrou no mês (soma das parcelas que começam nele).
    pub entered: Money,
    /// O que saiu no mês (soma das parcelas que terminam nele).
    pub left: Money,
    pub month_total: Money,
    /// Total a pagar (o que falta).
    pub to_pay: Money,
    /// Linhas, cada uma com o selo da parcela.
    pub lines: Vec<Line>,
    /// Mensagem de mês sem parcelas.
    pub empty: String,
}

/// O extrato das contas marcadas no mês.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    /// Resumo do realizado.
    pub realized: Summary,
    /// Resumo do realizado mais o planejado.
    pub projected: Summary,
    /// Lançamentos.
    pub lines: Vec<Line>,
    /// Mensagem de mês sem lançamentos.
    pub empty: String,
}

/// A resposta de `/api/extrato`: contas por tipo e, havendo marcadas, o extrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementView {
    /// Endereço da seleção.
    pub address: String,
    /// Contas que geram extrato, por tipo.
    pub groups: Vec<PickGroup>,
    /// O extrato; `None` sem nenhuma conta marcada.
    pub ledger: Option<Ledger>,
}

/// Uma perna (parcela) de um lançamento, para leitura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leg {
    /// Posição da linha (nomes dos campos: `due{index}`...).
    pub index: u32,
    /// Ano da parcela.
    pub year: String,
    /// Trancada (mês fechado)?
    pub locked: bool,
    /// Espelhada (as contas não mudam)?
    pub mirrored: bool,
    /// Id da conta de onde sai.
    pub from_id: String,
    /// Id da conta para onde vai.
    pub to_id: String,
    /// Dia do estorno, vindo preenchido.
    pub reversal_day: String,
    /// Valor do estorno, se já houver.
    pub refund: String,
    /// Vencimento (`yyyy-mm-dd`).
    pub due: String,
    /// Parcela (`1/3`), vazio se à vista.
    pub installment: String,
    /// Conta de onde sai.
    pub from: String,
    /// Conta para onde vai.
    pub to: String,
    /// Observação da linha.
    pub memo: String,
    /// Texto do vínculo ("Projeto · Item"), se houver.
    pub project: Option<String>,
    /// Id do projeto do item da linha (vazio sem vínculo).
    pub project_id: String,
    /// Id do item de projeto da linha (vazio sem vínculo).
    pub item_id: String,
    /// Valor, como o servidor mostra.
    pub amount: String,
    /// Já realizada?
    pub paid: bool,
}

/// Um estorno de um lançamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reversal {
    /// Nome do campo que tira o estorno (`drop`).
    pub drop: String,
    /// Número que acompanha o nome ao tirar.
    pub number: String,
    /// Tipo (`whole`, `partial`...).
    pub kind: String,
    /// Conta de origem.
    pub from: String,
    /// Conta de destino.
    pub to: String,
    /// Dia.
    pub day: String,
    /// Valor.
    pub amount: Money,
}

/// Os detalhes de um lançamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Identificador.
    pub id: String,
    /// A situação vale por parcela (o campo `realized` não existe)?
    pub per_line: bool,
    /// Anos das parcelas e o ano mostrado.
    pub years: Vec<Opt>,
    /// Ano mostrado.
    pub year: String,
    /// Contas que uma linha oferece.
    pub accounts: Vec<Opt>,
    /// Projetos que uma linha oferece ("Nenhum projeto" primeiro).
    pub projects: Vec<Opt>,
    /// Descrição.
    pub description: String,
    /// Data (`yyyy-mm-dd`).
    pub date: String,
    /// Valor total.
    pub amount: Money,
    /// Realizado (todas as pernas)?
    pub realized: bool,
    /// Número de parcelas.
    pub installments: u32,
    /// Pernas.
    pub legs: Vec<Leg>,
    /// Estornos.
    pub reversals: Vec<Reversal>,
    /// Anotação (origem do lançamento).
    pub annotation: String,
}

fn label_of(node: Option<&Node>, key: &str) -> String {
    text_of(node.and_then(|node| node.get(key)), "label")
}

/// Lê `/api/lancamento/{id}`.
fn entry_of(tree: &Node) -> Entry {
    let legs = tree
        .get("legs")
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .map(|leg| Leg {
            index: text_of(Some(leg), "index").parse().unwrap_or(0),
            year: text_of(Some(leg), "year"),
            locked: text_of(Some(leg), "locked") == "true",
            mirrored: text_of(Some(leg), "mirrored") == "true",
            from_id: text_of(leg.get("from"), "value"),
            to_id: text_of(leg.get("to"), "value"),
            reversal_day: text_of(Some(leg), "reversalDay"),
            refund: text_of(Some(leg), "refund"),
            due: text_of(Some(leg), "due"),
            installment: text_of(Some(leg), "installment"),
            from: label_of(Some(leg), "from"),
            to: label_of(Some(leg), "to"),
            memo: text_of(Some(leg), "memo"),
            project: optional(Some(leg), "projectLabel"),
            project_id: text_of(Some(leg), "project"),
            item_id: text_of(Some(leg), "item"),
            amount: text_of(Some(leg), "amount"),
            paid: text_of(Some(leg), "paid") == "true",
        })
        .collect();
    let reversals = tree
        .get("reversals")
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .map(|r| Reversal {
            drop: text_of(Some(r), "drop"),
            number: text_of(Some(r), "number"),
            kind: text_of(Some(r), "kind"),
            from: text_of(Some(r), "from"),
            to: text_of(Some(r), "to"),
            day: text_of(Some(r), "day"),
            amount: money_of(r.get("amount")),
        })
        .collect();
    Entry {
        id: text_of(Some(tree), "id"),
        per_line: text_of(Some(tree), "perLine") == "true",
        years: options_of(Some(tree), "years"),
        year: text_of(Some(tree), "year"),
        accounts: options_of(Some(tree), "accounts"),
        projects: options_of(Some(tree), "projects"),
        description: text_of(Some(tree), "description"),
        date: text_of(Some(tree), "date"),
        amount: money_of(tree.get("amount")),
        realized: text_of(Some(tree), "realized") == "true",
        installments: text_of(Some(tree), "installments").parse().unwrap_or(1),
        legs,
        reversals,
        annotation: text_of(Some(tree), "annotation"),
    }
}

/// O corpo `multipart/form-data` (RFC 7578) com o arquivo e os campos, e a fronteira usada.
fn multipart(field: &str, file: (&str, &[u8]), fields: &[(&str, &str)]) -> (Vec<u8>, String) {
    // A fronteira não pode aparecer no conteúdo: tenta outra até não aparecer.
    let mut seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos());
    let boundary = loop {
        let candidate = format!("----dracma{seed:x}");
        if !file
            .1
            .windows(candidate.len())
            .any(|window| window == candidate.as_bytes())
        {
            break candidate;
        }
        seed = seed.wrapping_mul(31).wrapping_add(7);
    };
    // Aspas e quebras de linha num nome quebrariam o cabeçalho da parte.
    let quoted = |text: &str| text.replace(['"', '\r', '\n'], "_");
    let mut body = Vec::with_capacity(file.1.len() + 512);
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n{value}\r\n",
                quoted(name)
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\nContent-Type: application/octet-stream\r\n\r\n",
            quoted(field),
            quoted(file.0)
        )
        .as_bytes(),
    );
    body.extend_from_slice(file.1);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (body, boundary)
}

pub(crate) fn money_of(node: Option<&Node>) -> Money {
    let value = text_of(node, "value");
    Money {
        text: text_of(node, "text"),
        negative: value.starts_with('-'),
        zero: value
            .trim_start_matches('-')
            .parse::<f64>()
            .is_ok_and(|v| v == 0.0),
    }
}

fn summary_of(node: Option<&Node>) -> Summary {
    let part = |key: &str| money_of(node.and_then(|node| node.get(key)));
    Summary {
        opening: part("opening"),
        increases: part("increases"),
        decreases: part("decreases"),
        closing: part("closing"),
    }
}

fn optional(node: Option<&Node>, key: &str) -> Option<String> {
    let value = text_of(node, key);
    (!value.is_empty()).then_some(value)
}

/// Lê a resposta de `/api/extrato`.
fn statement_of(tree: &Node) -> Result<StatementView, ApiError> {
    let groups = tree
        .get("groups")
        .and_then(Node::as_list)
        .ok_or_else(|| ApiError::Malformed("faltou `groups` em /api/extrato".to_owned()))?
        .iter()
        .map(|group| PickGroup {
            kind: text_of(Some(group), "type"),
            accounts: group
                .get("accounts")
                .and_then(Node::as_list)
                .unwrap_or_default()
                .iter()
                .map(|account| Pick {
                    id: text_of(Some(account), "id"),
                    name: text_of(Some(account), "name"),
                    checked: text_of(Some(account), "checked") == "true",
                    current: text_of(Some(account), "current") == "true",
                })
                .collect(),
        })
        .collect();
    let ledger = tree
        .get("ledger")
        .filter(|ledger| ledger.as_map().is_some())
        .map(|ledger| Ledger {
            realized: summary_of(ledger.get("realized")),
            projected: summary_of(ledger.get("projected")),
            empty: text_of(Some(ledger), "empty"),
            lines: ledger
                .get("lines")
                .and_then(Node::as_list)
                .unwrap_or_default()
                .iter()
                .map(line_of)
                .collect(),
        });
    Ok(StatementView {
        address: text_of(Some(tree), "address"),
        groups,
        ledger,
    })
}

/// Lê uma linha de lançamento (do extrato e dos parcelamentos).
fn line_of(line: &Node) -> Line {
    let badge = line.get("badge").filter(|b| b.as_map().is_some());
    Line {
        id: text_of(Some(line), "id"),
        day: text_of(Some(line), "day"),
        own: text_of(Some(line), "own"),
        counterparts: optional(Some(line), "counterparts"),
        badge: badge.map(|b| Badge {
            label: text_of(Some(b), "label"),
            hint: text_of(Some(b), "hint"),
            mark: match text_of(Some(b), "mark").as_str() {
                "first" => Mark::First,
                "last" => Mark::Last,
                _ => Mark::Middle,
            },
        }),
        reversal: optional(Some(line), "reversal"),
        planned: text_of(Some(line), "planned") == "true",
        project: line
            .get("project")
            .filter(|p| p.as_map().is_some())
            .map(|p| text_of(Some(p), "name")),
        description: text_of(Some(line), "description"),
        value: money_of(line.get("value")),
        actions: text_of(Some(line), "actions"),
        locked: optional(Some(line), "locked"),
    }
}

/// `R$ 1.234,56` de um valor em centavos, sem cor de sinal.
fn plain_money(cents: i64) -> Money {
    let digits = (cents.abs() / 100).to_string();
    let mut whole = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            whole.push('.');
        }
        whole.push(c);
    }
    Money {
        text: format!("R$\u{a0}{whole},{:02}", cents.abs() % 100),
        negative: false,
        zero: cents == 0,
    }
}

/// Um valor `{value, text, …}` (ou nulo, que é traço) como [`Cell`] sem marca.
fn amount_cell(amount: Option<&Node>) -> Cell {
    let amount = amount.filter(|a| a.as_map().is_some());
    Cell {
        text: amount.map(|a| text_of(Some(a), "text")).unwrap_or_default(),
        negative: amount.is_some_and(|a| text_of(Some(a), "value").starts_with('-')),
        ..Cell::default()
    }
}

fn cell_of(node: Option<&Node>) -> Cell {
    Cell {
        share: text_of(node, "share"),
        mark: text_of(node, "mark"),
        href: text_of(node, "href"),
        ..amount_cell(node.and_then(|node| node.get("amount")))
    }
}

fn numbers(node: Option<&Node>, key: &str) -> Vec<i32> {
    node.and_then(|node| node.get(key))
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .filter_map(|n| n.scalar_text().and_then(|t| t.parse().ok()))
        .collect()
}

fn texts(node: Option<&Node>, key: &str) -> Vec<String> {
    node.and_then(|node| node.get(key))
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .filter_map(Node::scalar_text)
        .collect()
}

fn cells(node: Option<&Node>, key: &str) -> Vec<Cell> {
    node.and_then(|node| node.get(key))
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .map(|cell| cell_of(Some(cell)))
        .collect()
}

/// Lê `GET /api/evolucao` e `GET /api/patrimonio`.
fn report_of(tree: &Node) -> Report {
    let filters = tree.get("filters");
    let number = |key: &str| text_of(filters, key).parse().unwrap_or_default();
    Report {
        caption: text_of(Some(tree), "caption"),
        planned: text_of(Some(tree), "planned") == "true",
        filters: Filters {
            year: number("year"),
            month: number("month"),
            span: number("span"),
            years: numbers(filters, "years"),
            spans: numbers(filters, "spans"),
            month_names: texts(filters, "monthNames"),
        },
        months: texts(Some(tree), "months"),
        total: cells(Some(tree), "total"),
        change: tree.get("change").map(|c| cell_of(Some(c))),
        rows: tree
            .get("rows")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(|row| ReportRow {
                id: text_of(Some(row), "id"),
                parent: text_of(Some(row), "parent"),
                depth: text_of(Some(row), "depth").parse().unwrap_or_default(),
                label: text_of(Some(row), "label"),
                branch: text_of(Some(row), "branch") == "true",
                kind: text_of(Some(row), "kind"),
                cells: cells(Some(row), "cells"),
                total: cell_of(row.get("total")),
                average: row
                    .get("average")
                    .filter(|a| a.as_map().is_some())
                    .map(|a| cell_of(Some(a))),
            })
            .collect(),
    }
}

/// Lê a janela de um valor: `/evolucao/transacoes` (tem `entries`) ou `/patrimonio/movimentos` (tem `lines`).
fn drill_of(tree: &Node) -> Drill {
    let heading = text_of(Some(tree), "heading");
    if let Some(entries) = tree.get("entries").and_then(Node::as_list) {
        return Drill::Entries {
            heading,
            items: entries
                .iter()
                .map(|entry| EntryItem {
                    id: text_of(Some(entry), "id"),
                    day: text_of(Some(entry), "day"),
                    description: text_of(Some(entry), "description"),
                    realized: text_of(Some(entry), "realized") != "false",
                    amount: amount_cell(entry.get("amount")),
                })
                .collect(),
            total: amount_cell(tree.get("total")),
        };
    }
    Drill::Movements {
        heading,
        liability: text_of(Some(tree), "liability") == "true",
        previous: cell_of(tree.get("previous")),
        captured: cell_of(tree.get("captured")),
        amortized: cell_of(tree.get("amortized")),
        balance: cell_of(tree.get("balance")),
        lines: tree
            .get("lines")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(line_of)
            .collect(),
    }
}

/// Lê `GET /api/parcelamentos`.
fn installments_of(tree: &Node) -> Installments {
    // Entrou: parcelas que começam no mês (selo `first`); saiu: as que terminam nele (selo `last`). Valores absolutos.
    let (mut entered, mut left) = (0_i64, 0_i64);
    for line in tree
        .get("lines")
        .and_then(Node::as_list)
        .unwrap_or_default()
    {
        let cents = text_of(line.get("value"), "value")
            .parse::<f64>()
            .map_or(0, |value| (value.abs() * 100.0).round() as i64);
        match text_of(line.get("badge"), "mark").as_str() {
            "first" => entered += cents,
            "last" => left += cents,
            _ => {}
        }
    }
    Installments {
        entered: plain_money(entered),
        left: plain_money(left),
        caption: text_of(Some(tree), "caption"),
        count: text_of(Some(tree), "count"),
        month_total: money_of(tree.get("monthTotal")),
        to_pay: money_of(tree.get("toPay")),
        empty: text_of(Some(tree), "empty"),
        lines: tree
            .get("lines")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(line_of)
            .collect(),
    }
}

/// Lê `{"rows": [...]}` do plano de contas.
fn accounts_of(tree: &Node) -> Result<Vec<Account>, ApiError> {
    let rows = tree
        .get("rows")
        .and_then(Node::as_list)
        .ok_or_else(|| ApiError::Malformed("faltou `rows` em /api/contas".to_owned()))?;
    Ok(rows
        .iter()
        .map(|row| {
            let text = |key: &str| text_of(Some(row), key);
            let flag = |key: &str| text(key) == "true";
            Account {
                id: text("id"),
                parent: text("parent"),
                depth: text("depth").parse().unwrap_or(0),
                name: text("name"),
                label: text("label"),
                branch: flag("branch"),
                kind: text("type"),
                inactive: flag("inactive"),
                group: flag("group"),
                editable: flag("editable"),
                freeze: match text("freeze").as_str() {
                    "own" => Freeze::Own,
                    "inherited" => Freeze::Inherited,
                    _ => Freeze::None,
                },
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_chart() {
        let text = r#"{"rows":[{"id":"1","parent":"","depth":0,"name":"Ativo","label":"Ativo","branch":true,"type":"Ativo","inactive":false,"group":true,"editable":false,"freeze":"none"},
            {"id":"2","parent":"1","depth":1,"name":"Banco","label":"Ativo > Banco","branch":false,"type":"Ativo","inactive":true,"group":false,"editable":true,"freeze":"own"}]}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let accounts = accounts_of(&tree).unwrap_or_default();
        assert_eq!(accounts.len(), 2);
        assert_eq!(
            (
                accounts[1].depth,
                accounts[1].name.as_str(),
                accounts[1].freeze
            ),
            (1, "Banco", Freeze::Own)
        );
        assert!(accounts[0].group && accounts[0].branch && accounts[0].freeze == Freeze::None);
        assert!(accounts[1].editable && accounts[1].inactive);
    }

    #[test]
    fn reads_the_installments() {
        let text = r#"{"caption":"Parcelas vigentes em Novembro 2026.","count":2,"monthTotal":{"value":"-300.00","text":"-R$ 300,00"},"toPay":{"value":"-900.00","text":"-R$ 900,00"},
            "lines":[{"id":"l","day":"10/11/2026","own":"Santander","counterparts":"Despesa > Casa","badge":{"label":"1/3","hint":"Primeira parcela","mark":"first"},"reversal":null,"planned":false,"project":null,"description":"Sofá","value":{"value":"-300.00","text":"-R$ 300,00"},"actions":"all","locked":null}],
            "empty":"Nenhuma parcela vigente em Novembro 2026."}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let view = installments_of(&tree);
        assert_eq!((view.count.as_str(), view.lines.len()), ("2", 1));
        assert_eq!(view.month_total.text, "-R$ 300,00");
        assert_eq!(view.to_pay.text, "-R$ 900,00");
        assert_eq!(
            view.lines[0].badge,
            Some(Badge {
                label: "1/3".to_owned(),
                hint: "Primeira parcela".to_owned(),
                mark: Mark::First
            })
        );
        assert_eq!(view.caption, "Parcelas vigentes em Novembro 2026.");
    }

    #[test]
    fn reads_the_reports_and_their_windows() {
        let text = r#"{"address":"/evolucao?ano=2026","planned":true,"filters":{"year":2026,"month":1,"span":6,"years":[2025,2026],"spans":[6,12],"monthNames":["01 - Janeiro","02 - Fevereiro"]},
            "caption":"Receitas","months":["jan/26","fev/26"],
            "rows":[{"id":"r","parent":"","depth":0,"name":"INCOME","label":"Receita","branch":true,"kind":"income",
              "cells":[{"amount":{"value":"10.00","text":"R$ 10,00"},"share":"100,0%","mark":"better","href":"/evolucao/transacoes?x=1"},{"amount":null,"share":"","mark":"","href":""}],
              "total":{"amount":{"value":"-10.00","text":"-R$ 10,00"},"share":"","mark":"total worse","href":""},"average":null}]}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let report = report_of(&tree);
        assert!(report.planned);
        assert_eq!((report.filters.year, report.filters.span), (2026, 6));
        assert_eq!(report.filters.years, vec![2025, 2026]);
        assert_eq!(report.months, vec!["jan/26", "fev/26"]);
        let row = &report.rows[0];
        assert_eq!(
            (row.label.as_str(), row.depth, row.branch),
            ("Receita", 0, true)
        );
        assert_eq!(row.cells[0].text, "R$ 10,00");
        assert_eq!(row.cells[0].href, "/evolucao/transacoes?x=1");
        assert!(row.cells[1].text.is_empty(), "valor nulo é traço");
        assert!(row.total.negative);
        assert!(row.average.is_none());

        let text = r#"{"heading":"Receita · janeiro de 2026","entries":[{"id":"e","day":"24/01/2026","description":"Salário","realized":false,"amount":{"value":"27.00","text":"R$ 27,00"}}],"total":{"value":"27.00","text":"R$ 27,00"}}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let Drill::Entries { items, total, .. } = drill_of(&tree) else {
            panic!("esperava as transações");
        };
        assert_eq!((items[0].id.as_str(), items[0].realized), ("e", false));
        assert_eq!(total.text, "R$ 27,00");
    }

    #[test]
    fn reads_the_project_link_of_a_leg() {
        let text = r#"{"id":"e","description":"Caçamba","legs":[{"index":0,"locked":false,"project":"p1","item":"i1","projectLabel":"Reforma · Caçamba","from":{"value":"a","label":"A"},"to":{"value":"b","label":"B"}},
            {"index":1,"locked":true,"project":"","item":"","projectLabel":null,"from":{},"to":{}}],
            "projects":[{"value":"","label":"Nenhum projeto"},{"value":"p1","label":"Reforma"}]}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let entry = entry_of(&tree);
        assert_eq!(entry.projects.len(), 2);
        assert_eq!(entry.projects[1].label, "Reforma");
        let (linked, free) = (&entry.legs[0], &entry.legs[1]);
        assert_eq!(
            (linked.project_id.as_str(), linked.item_id.as_str()),
            ("p1", "i1")
        );
        assert_eq!(linked.project.as_deref(), Some("Reforma · Caçamba"));
        assert!(free.project_id.is_empty() && free.project.is_none() && free.locked);
    }

    #[test]
    fn reads_the_statement() {
        let text = r#"{"address":"/extrato/x","groups":[{"type":"Banco","accounts":[{"id":"1","name":"Sicoob","href":"/extrato/a","checked":true,"current":false}]}],
            "ledger":{"realized":{"opening":{"value":"1.00","text":"R$ 1,00"},"increases":{"value":"0.00","text":"R$ 0,00"},"decreases":{"value":"-2.50","text":"-R$ 2,50"},"closing":{"value":"-1.50","text":"-R$ 1,50"}},
            "projected":{},"empty":"Nenhum lançamento em Dezembro 2026.",
            "lines":[{"id":"l","date":"2026-11-23","day":"23/11/2026","own":"Sicoob","counterparts":null,"badge":{"label":"1/3","hint":"Parcela","mark":null},"reversal":"whole","planned":true,"project":{"id":"p","name":"Casa"},"description":"PIX","value":{"value":"-250.00","text":"-R$ 250,00"},"actions":"none","locked":"Fechado"}]}}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let view = statement_of(&tree).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(view.groups[0].accounts[0].name, "Sicoob");
        assert!(view.groups[0].accounts[0].checked);
        let ledger = view.ledger.unwrap_or_else(|| panic!("sem extrato"));
        assert!(ledger.realized.decreases.negative && !ledger.realized.opening.negative);
        assert!(ledger.realized.increases.zero);
        let line = &ledger.lines[0];
        assert_eq!(line.counterparts, None);
        assert_eq!(
            line.badge,
            Some(Badge {
                label: "1/3".to_owned(),
                hint: "Parcela".to_owned(),
                mark: Mark::Middle
            })
        );
        assert_eq!(line.project.as_deref(), Some("Casa"));
        assert!(line.planned && line.value.negative && line.actions == "none");
    }

    #[test]
    fn no_account_checked_means_no_ledger() {
        let tree = json::tree(r#"{"address":"/extrato/0","groups":[],"ledger":null}"#)
            .ok()
            .flatten()
            .unwrap_or_default();
        assert!(statement_of(&tree).is_ok_and(|v| v.ledger.is_none()));
    }

    #[test]
    fn missing_rows_is_malformed() {
        let tree = json::tree("{}").ok().flatten().unwrap_or_default();
        assert!(matches!(accounts_of(&tree), Err(ApiError::Malformed(_))));
    }

    #[test]
    fn reads_a_written_notice() {
        let text = r#"{"notice":{"level":"warning","text":"O item não existe mais.","href":null,"link":null},"changed":null,"reload":true}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let written = written_of(&tree).unwrap_or_else(|| Written {
            notice: Notice {
                level: Level::Info,
                text: String::new(),
            },
            changed: None,
            reload: false,
        });
        assert_eq!(written.notice.level, Level::Warning);
        assert_eq!(written.changed, None);
        assert!(written.reload);
    }

    #[test]
    fn reads_the_options_of_a_form() {
        let text = r#"{"types":[{"value":"BANK","label":"Banco"}],"parents":[]}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        assert_eq!(
            options_of(Some(&tree), "types"),
            vec![Opt {
                value: "BANK".into(),
                label: "Banco".into()
            }]
        );
        assert!(options_of(Some(&tree), "parents").is_empty());
    }

    #[test]
    fn offline_server_is_reported() {
        let error = Api::new("http://127.0.0.1:1").get("/contas").unwrap_err();
        assert!(matches!(error, ApiError::Offline(_)), "{error}");
        let write = Api::new("http://127.0.0.1:1").post("/contas", &[("name", "x")]);
        assert!(matches!(
            write,
            Err(WriteError::Failed(ApiError::Offline(_)))
        ));
    }
}

#[cfg(test)]
mod multipart_tests {
    use super::multipart;

    #[test]
    fn the_body_has_the_fields_and_the_file_between_boundaries() {
        let (body, boundary) = multipart("arquivo", ("a\"b.csv", b"x,y\r\n"), &[("senha", "")]);
        let text = String::from_utf8(body).unwrap_or_default();
        assert!(text.starts_with(&format!("--{boundary}\r\n")));
        assert!(text.contains("name=\"senha\"\r\n\r\n\r\n"));
        assert!(text.contains("name=\"arquivo\"; filename=\"a_b.csv\""));
        assert!(text.ends_with(&format!("x,y\r\n\r\n--{boundary}--\r\n")));
    }
}
