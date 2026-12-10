//! A importação na API (`/api/importacao`): o lote lido do arquivo e o que se envia ao confirmar.

use super::*;
use br_commons::serializer::Node;

/// Um projeto a que uma linha pode ir, com os itens dele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRow {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Os itens (id e descrição).
    pub items: Vec<Opt>,
}

/// Um nome usado antes com uma categoria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameUse {
    /// O nome.
    pub name: String,
    /// O id da categoria.
    pub category: String,
    /// O caminho da categoria.
    pub path: String,
    /// Quantas vezes.
    pub uses: String,
    /// O mês da última (`MM/aaaa`).
    pub last: String,
}

/// O que um crédito pode estornar de uma compra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// A chave da perna.
    pub id: String,
    /// O dia da parcela (`dd/MM`).
    pub day: String,
    /// O nome da compra (e o item, num reembolso).
    pub name: String,
    /// O caminho da categoria.
    pub category: String,
    /// A parcela (`2/10`; vazia, à vista).
    pub installment: String,
    /// O valor da compra.
    pub amount: Money,
}

/// Uma linha da revisão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportLine {
    /// A posição no documento (o `N` de `linha.N.*`).
    pub index: u32,
    /// O dia (`dd/MM`).
    pub day: String,
    /// O nome dado pelo banco.
    pub name: String,
    /// O valor.
    pub amount: Money,
    /// `NEW`, `DUPLICATE` ou `CLOSED`.
    pub status: String,
    /// Quem propôs a categoria: `RULE`, `HISTORY` ou `NONE`.
    pub source: String,
    /// O id da categoria proposta (vazio: nenhuma).
    pub category: String,
    /// A descrição proposta.
    pub description: String,
    /// As descrições dadas antes (valor, e quantas vezes no rótulo).
    pub descriptions: Vec<Opt>,
    /// Os nomes usados antes.
    pub history: Vec<NameUse>,
    /// O que um crédito pode estornar.
    pub candidates: Vec<Candidate>,
}

impl ImportLine {
    /// A linha pode ser importada? Já no livro ou de mês fechado, não.
    #[must_use]
    pub fn importable(&self) -> bool {
        self.status == "NEW"
    }
}

/// A revisão de um lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// O lote.
    pub batch: String,
    /// De onde veio o documento (banco, tipo, período).
    pub file: String,
    /// A conta escolhida.
    pub account: String,
    /// As contas a que o lote pode ir.
    pub accounts: Vec<Opt>,
    /// As categorias que uma linha pode ter.
    pub categories: Vec<Opt>,
    /// Os projetos, com os itens.
    pub projects: Vec<ProjectRow>,
    /// A conferência do total: `ok`, `bad` ou `none`.
    pub total_level: String,
    /// O texto da conferência.
    pub total_text: String,
    /// Todas as linhas já estão no livro?
    pub done: bool,
    /// As linhas.
    pub lines: Vec<ImportLine>,
}

/// O que a leitura de um lote devolve: a revisão, ou o aviso de que o lote não existe mais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchRead {
    /// A revisão.
    Review(Box<Review>),
    /// O lote não existe mais: o aviso.
    Gone(String),
}

pub(crate) fn lines_of(tree: &Node) -> Vec<ImportLine> {
    list(tree, "lines")
        .iter()
        .map(|line| ImportLine {
            index: text_of(Some(line), "index").parse().unwrap_or(0),
            day: text_of(Some(line), "day"),
            name: text_of(Some(line), "name"),
            amount: money_of(line.get("amount")),
            status: text_of(Some(line), "status"),
            source: text_of(Some(line), "source"),
            category: text_of(Some(line), "category"),
            description: text_of(Some(line), "description"),
            descriptions: options_of(Some(line), "descriptions"),
            history: list(line, "history")
                .iter()
                .map(|used| NameUse {
                    name: text_of(Some(used), "name"),
                    category: text_of(Some(used), "category"),
                    path: text_of(Some(used), "path"),
                    uses: text_of(Some(used), "uses"),
                    last: text_of(Some(used), "last"),
                })
                .collect(),
            candidates: list(line, "candidates")
                .iter()
                .map(|candidate| Candidate {
                    id: text_of(Some(candidate), "id"),
                    day: text_of(Some(candidate), "day"),
                    name: text_of(Some(candidate), "name"),
                    category: text_of(Some(candidate), "category"),
                    installment: text_of(Some(candidate), "installment"),
                    amount: money_of(candidate.get("amount")),
                })
                .collect(),
        })
        .collect()
}

/// Lê a resposta de `GET /api/importacao/lote/{lote}`.
#[must_use]
pub fn batch_of(tree: &Node) -> BatchRead {
    let gone = text_of(Some(tree), "gone");
    if !gone.is_empty() {
        return BatchRead::Gone(gone);
    }
    let total = tree.get("total");
    BatchRead::Review(Box::new(Review {
        batch: text_of(Some(tree), "batch"),
        file: text_of(Some(tree), "file"),
        account: text_of(Some(tree), "account"),
        accounts: options_of(Some(tree), "accounts"),
        categories: options_of(Some(tree), "categories"),
        projects: tree
            .get("projects")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(|project| ProjectRow {
                id: text_of(Some(project), "id"),
                name: text_of(Some(project), "name"),
                items: options_of(Some(project), "items"),
            })
            .collect(),
        total_level: text_of(total, "level"),
        total_text: text_of(total, "text"),
        done: text_of(Some(tree), "done") == "true",
        lines: lines_of(tree),
    }))
}

/// Os campos que a confirmação envia, pelos nomes que a API lê (`linha.N.*`): só as linhas que podem ser importadas.
#[must_use]
pub fn sent(review: &Review, choices: &HashMap<u32, Choice>) -> Vec<(String, String)> {
    let mut fields = Vec::new();
    for line in review.lines.iter().filter(|line| line.importable()) {
        let choice = choices
            .get(&line.index)
            .cloned()
            .unwrap_or_else(|| Choice::proposed(line));
        let mut put = |name: &str, value: &str| {
            fields.push((format!("linha.{}.{name}", line.index), value.to_owned()));
        };
        put("enviada", "1");
        if choice.marked {
            put("importar", "1");
        }
        put("categoria", &choice.category);
        put("projeto", &choice.project);
        put("item", &choice.item);
        put("estorno", &choice.reversal);
        put("regra", &choice.rule);
        put("descricao", &choice.description);
    }
    fields
}

/// A escolha do usuário para uma linha.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Choice {
    /// Importar?
    pub marked: bool,
    /// O id da categoria.
    pub category: String,
    /// O projeto.
    pub project: String,
    /// O item do projeto.
    pub item: String,
    /// A perna estornada.
    pub reversal: String,
    /// A regra criada a partir da linha (o prefixo).
    pub rule: String,
    /// A descrição.
    pub description: String,
}

impl Choice {
    /// A proposta do servidor para `line`.
    pub(crate) fn proposed(line: &ImportLine) -> Self {
        Self {
            marked: line.importable(),
            category: line.category.clone(),
            description: line.description.clone(),
            ..Self::default()
        }
    }
}
