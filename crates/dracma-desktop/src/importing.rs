//! A tela Importação (`/importacao`), com duas abas, como na web (`importing.js`): o arquivo e as regras de categoria
//! (`rules.rs`).
//!
//! O arquivo (e a senha do PDF) vai ao servidor em `multipart/form-data` e vira um lote; a revisão do lote mostra cada linha
//! com a categoria proposta, os nomes usados antes, a descrição, o vínculo a projeto, o estorno de uma compra e a regra criada
//! a partir da linha. As escolhas ficam guardadas enquanto a revisão se redesenha, e a confirmação as envia pelos nomes que a
//! API lê (`linha.N.*`): gravadas todas, a revisão é lida de novo; recusadas, o erro aparece ao lado de cada linha.
//!
//! A aba, o lote e a conta escolhida ficam guardados enquanto o aplicativo está aberto (na web, na sessão do navegador).

use crate::accounts::{chosen, dropdown_of};
use crate::api::{ApiError, Level, Money, Opt, WriteError, money_of, options_of, text_of};
use crate::screen::Screen;
use crate::shell::{Shell, action, scale};
use crate::statement::amount;
use crate::ui::{SLOT, W_AMT};
use br_commons::font_awesome::solid;
use br_commons::gui::gtk::{self, Align, Widget};
use br_commons::serializer::Node;
use br_commons::warn;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

/// Larguras das colunas da revisão, em px (proporcionais à fonte dos painéis).
const W_MARK: i32 = 32;
const W_DAY: i32 = 64;
const W_DESCRIPTION: i32 = 220;
const W_CATEGORY: i32 = 280;
const W_STATUS: i32 = 110;
/// Os três ícones da linha (projeto, estorno, regra).
const W_ACTIONS: i32 = SLOT * 3 + 8;
/// A largura da barra de rolagem das linhas (sempre visível), em px.
const SCROLLBAR: i32 = 14;
/// Largura do cartão do arquivo.
const W_UPLOAD: i32 = 560;
/// As extensões que o diálogo de arquivo mostra.
const SUFFIXES: [&str; 4] = ["pdf", "PDF", "csv", "CSV"];

/// As abas da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImportTab {
    /// O arquivo e a revisão do lote.
    #[default]
    File,
    /// As regras de categoria.
    Rules,
}

impl ImportTab {
    const ALL: [Self; 2] = [Self::File, Self::Rules];

    fn label(self) -> &'static str {
        match self {
            Self::File => "Importar arquivo",
            Self::Rules => "Regras de categoria",
        }
    }
}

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
    fn proposed(line: &ImportLine) -> Self {
        Self {
            marked: line.importable(),
            category: line.category.clone(),
            description: line.description.clone(),
            ..Self::default()
        }
    }
}

/// O painel aberto abaixo de uma linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Panel {
    History,
    Project,
    Reversal,
}

/// O estado da tela.
#[derive(Default)]
pub struct ImportUi {
    /// A aba mostrada.
    pub(crate) tab: ImportTab,
    /// O lote em revisão.
    batch: Option<String>,
    /// A conta escolhida para o lote (vazia: a que o servidor propôs).
    account: String,
    review: Option<Rc<Review>>,
    choices: HashMap<u32, Choice>,
    /// O painel aberto, e o projeto escolhido nele, ainda não aplicado.
    open: Option<(u32, Panel)>,
    pending_project: String,
    /// A caixa de cada linha (o que se redesenha a cada mudança) e o quadro das pendências.
    holders: HashMap<u32, Widget>,
    checks: Option<Widget>,
    /// As recusas da confirmação (`""` e `linha.N`).
    errors: HashMap<String, String>,
    /// O arquivo escolhido, a senha digitada e a recusa da leitura.
    file: Option<PathBuf>,
    password: String,
    upload_error: Option<String>,
    /// A aba das regras.
    pub(crate) rules: crate::rules::RulesUi,
    /// A conferência visual já aplicou o passo pedido?
    snapshot: bool,
}

fn list<'a>(node: &'a Node, key: &str) -> &'a [Node] {
    node.get(key).and_then(Node::as_list).unwrap_or_default()
}

fn lines_of(tree: &Node) -> Vec<ImportLine> {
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

/// O prefixo que um nome propõe para uma regra: o nome, sem a parcela no fim (`03/10`).
#[must_use]
pub fn prefix_of(name: &str) -> String {
    let name = name.trim();
    if let Some((head, tail)) = name.rsplit_once(char::is_whitespace) {
        let bytes = tail.as_bytes();
        if bytes.len() == 5
            && bytes[2] == b'/'
            && bytes[..2].iter().chain(&bytes[3..]).all(u8::is_ascii_digit)
        {
            return head.trim().to_owned();
        }
    }
    name.to_owned()
}

/// Quem propôs a categoria da linha, agora: a regra criada nela, a escolha do usuário, ou o que o servidor disse.
fn source_of(line: &ImportLine, choice: &Choice) -> &'static str {
    if !choice.rule.is_empty() {
        return "RULE";
    }
    if choice.category != line.category {
        return if choice.category.is_empty() {
            "NONE"
        } else {
            "CHOSEN"
        };
    }
    match line.source.as_str() {
        "RULE" => "RULE",
        "HISTORY" => "HISTORY",
        _ => "NONE",
    }
}

/// O selo de quem propôs: texto e cor.
fn source_chip(source: &str) -> Widget {
    let (text, class) = match source {
        "RULE" => ("Regra", "dr-chip-info"),
        "HISTORY" => ("Histórico", "dr-chip-first"),
        "CHOSEN" => ("Sua escolha", "dr-chip-mid"),
        _ => ("Sem sugestão", ""),
    };
    let chip = Widget::label(text).class("dr-chip").valign(Align::Center);
    if class.is_empty() {
        chip
    } else {
        chip.class(class)
    }
}

/// Uma célula de largura fixa.
fn cell(content: Widget, width: i32) -> Widget {
    let cell = Widget::hbox(0).min_width(scale(width)).expand(false, false);
    cell.append(content);
    cell
}

/// Um rótulo de cabeçalho de coluna, numa célula de largura fixa.
fn head_cell(text: &str, width: i32, end: bool) -> Widget {
    let label = Widget::label(text);
    cell(
        if end {
            label.halign(Align::End).expand(true, false)
        } else {
            label.left()
        },
        width,
    )
}

/// Uma lista suspensa sem o "escolha", na posição de `wanted` (a primeira, sem ele).
fn plain_dropdown(options: &[Opt], wanted: &str) -> Widget {
    let labels: Vec<String> = options.iter().map(|option| option.label.clone()).collect();
    let dropdown = Widget::dropdown(&labels).expand(true, false);
    dropdown.set_selected(
        options
            .iter()
            .position(|option| option.value == wanted)
            .unwrap_or(0),
    );
    dropdown
}

impl Shell {
    /// Entrada na tela e F5: a aba mostrada.
    pub(crate) fn load_import(&self) {
        self.actions.clear();
        self.plain_head();
        self.title.set_text(Screen::Import.label());
        self.snapshot_import_start();
        let tab = self.import.borrow().tab;
        match tab {
            ImportTab::Rules => self.load_rules(),
            ImportTab::File => {
                let batch = self.import.borrow().batch.clone();
                match batch {
                    Some(batch) => self.fetch_review(&batch),
                    None => self.draw_upload(),
                }
            }
        }
    }

    /// Limpa o corpo e desenha a barra das abas, com a atual em destaque.
    pub(crate) fn import_tabs(&self) {
        self.body.clear();
        self.scroller.set_vertical_scroll(true);
        let bar = Widget::hbox(4).class("dr-tabs").halign(Align::Start);
        let current = self.import.borrow().tab;
        for tab in ImportTab::ALL {
            let button = action(&self.me, tab.label(), move |shell| {
                if shell.import.borrow().tab != tab {
                    shell.import.borrow_mut().tab = tab;
                    shell.reload();
                }
            })
            .class("dr-tab");
            if tab == current {
                let _ = button.class("dr-on");
            }
            bar.append(button);
        }
        self.body.append(bar);
    }

    /// Roda `run` no shell no próximo giro do laço: para redesenhar a partir do sinal de um widget que o redesenho destrói.
    pub(crate) fn later(&self, run: impl FnOnce(&Shell) + 'static) {
        let me = self.me.clone();
        gtk::after(1, move || {
            if let Some(shell) = me.upgrade() {
                run(&shell);
            }
        });
    }

    // ------------------------------------------------------------------ o arquivo

    /// O cartão do arquivo: escolher, a senha do PDF e "Ler arquivo"; a recusa da leitura no topo.
    fn draw_upload(&self) {
        self.import_tabs();
        let (file, password, error) = {
            let ui = self.import.borrow();
            (
                ui.file.clone(),
                ui.password.clone(),
                ui.upload_error.clone(),
            )
        };
        let card = Widget::vbox(10)
            .class("dr-card")
            .halign(Align::Start)
            .min_width(scale(W_UPLOAD));
        card.append(
            Widget::label("Importar extrato ou fatura")
                .class("dr-field-label")
                .left(),
        );
        card.append(
            Widget::label(
                // Quebra fixa: o rótulo com quebra automática pediria a largura do texto inteiro e alargaria o cartão.
                "Envie o PDF do extrato ou da fatura (ou o CSV da Flash). O banco, a conta\n\
                 e o mês são reconhecidos pelo arquivo; nada é gravado antes da revisão.",
            )
            .class("dr-muted")
            .left(),
        );
        if let Some(error) = &error {
            card.append(Widget::label(error).class("dr-error").wrap().left());
        }

        card.append(Widget::label("Arquivo").class("dr-field-label").left());
        let row = Widget::hbox(10);
        let name = Widget::label(
            &file.as_ref().and_then(|path| path.file_name()).map_or_else(
                || "Nenhum arquivo escolhido".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            ),
        )
        .valign(Align::Center);
        let name = if file.is_some() {
            name
        } else {
            name.class("dr-muted")
        };
        let me = self.me.clone();
        let pick = Widget::button("Escolher arquivo…", move || {
            let Some(shell) = me.upgrade() else { return };
            let back = me.clone();
            shell.body.choose_file(
                "Escolher extrato ou fatura",
                ("PDF ou CSV", &SUFFIXES),
                move |path| {
                    if let (Some(shell), Some(path)) = (back.upgrade(), path) {
                        let mut ui = shell.import.borrow_mut();
                        ui.file = Some(path);
                        ui.upload_error = None;
                        drop(ui);
                        if shell.screen.get() == Screen::Import {
                            shell.draw_upload();
                        }
                    }
                },
            );
        })
        .class("dr-secondary");
        row.append(pick);
        row.append(name);
        card.append(row);

        card.append(Widget::label("Senha do PDF").class("dr-field-label").left());
        let secret = Widget::entry("").masked().halign(Align::Start).chars(24);
        secret.set_entry_text(&password);
        {
            let me = self.me.clone();
            secret.on_changed(move || {
                if let Some(shell) = me.upgrade() {
                    shell.import.borrow_mut().password = secret.entry_text();
                }
            });
        }
        card.append(secret);
        card.append(
            Widget::label("Só se o PDF pedir; não é guardada.")
                .class("dr-muted")
                .class("dr-small")
                .left(),
        );
        let read = action(&self.me, "Ler arquivo", |shell| shell.upload_file())
            .class("dr-primary")
            .halign(Align::Start);
        read.set_sensitive(file.is_some());
        {
            let me = self.me.clone();
            secret.on_activate(move || {
                if let Some(shell) = me.upgrade() {
                    shell.upload_file();
                }
            });
        }
        card.append(read);
        self.body.append(card);
    }

    /// Envia o arquivo escolhido; lido, abre a revisão do lote; recusado, o motivo no cartão.
    fn upload_file(&self) {
        let (file, password) = {
            let ui = self.import.borrow();
            (ui.file.clone(), ui.password.clone())
        };
        let Some(path) = file else {
            self.import.borrow_mut().upload_error = Some("Escolha o arquivo.".to_owned());
            self.draw_upload();
            return;
        };
        if self.busy.replace(true) {
            return;
        }
        self.background(
            move |api| {
                let content = std::fs::read(&path).map_err(|e| {
                    WriteError::Failed(ApiError::Malformed(format!(
                        "Não foi possível ler {}: {e}",
                        path.display()
                    )))
                })?;
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                api.upload(
                    Screen::Import.path(),
                    "arquivo",
                    (&name, &content),
                    &[("senha", &password)],
                )
                .map(|tree| text_of(Some(&tree), "batch"))
            },
            |shell, result| {
                shell.busy.set(false);
                let mut ui = shell.import.borrow_mut();
                match result {
                    Ok(batch) if !batch.is_empty() => {
                        // A senha não é guardada depois da leitura.
                        ui.password.clear();
                        ui.upload_error = None;
                        ui.batch = Some(batch);
                        ui.account.clear();
                        ui.choices.clear();
                        ui.errors.clear();
                    }
                    Ok(_) => ui.upload_error = Some("Resposta inesperada do servidor.".to_owned()),
                    Err(WriteError::Refused(errors)) => {
                        ui.upload_error = Some(
                            errors
                                .get("")
                                .cloned()
                                .unwrap_or_else(|| "O arquivo não foi lido.".to_owned()),
                        );
                    }
                    Err(WriteError::Failed(error)) => {
                        warn!("falha ao enviar o arquivo: {error}");
                        ui.upload_error = Some(error.to_string());
                    }
                }
                drop(ui);
                if shell.screen.get() == Screen::Import {
                    shell.reload();
                }
            },
        );
    }

    // ------------------------------------------------------------------ a revisão

    /// Lê a revisão do lote (para a conta escolhida); o lote que não existe mais volta ao arquivo, com o aviso.
    fn fetch_review(&self, batch: &str) {
        self.import_tabs();
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let generation = self.generation.get();
        let account = self.import.borrow().account.clone();
        let path = if account.is_empty() {
            format!("/importacao/lote/{batch}")
        } else {
            format!("/importacao/lote/{batch}?conta={account}")
        };
        self.background(
            move |api| api.get(&path).map(|tree| batch_of(&tree)),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(BatchRead::Review(review)) => shell.draw_review(Rc::new(*review)),
                    Ok(BatchRead::Gone(text)) | Err(ApiError::Gone(text)) => {
                        shell.drop_batch(Some(text));
                    }
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.import_tabs();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    /// Larga o lote e volta ao arquivo; `warning`, o aviso do lote que não existe mais.
    fn drop_batch(&self, warning: Option<String>) {
        {
            let mut ui = self.import.borrow_mut();
            ui.batch = None;
            ui.account.clear();
            ui.review = None;
            ui.choices.clear();
            ui.errors.clear();
            ui.open = None;
            ui.upload_error.clone_from(&warning);
        }
        if let Some(text) = &warning {
            self.toast(Level::Warning, text);
        }
        self.reload();
    }

    /// A escolha de `line` (a proposta, na primeira vez).
    fn choice_of(&self, line: &ImportLine) -> Choice {
        if !line.importable() {
            return Choice {
                marked: false,
                ..Choice::proposed(line)
            };
        }
        self.import
            .borrow_mut()
            .choices
            .entry(line.index)
            .or_insert_with(|| Choice::proposed(line))
            .clone()
    }

    /// Muda a escolha da linha `index` e a redesenha (no próximo giro: o widget que mudou pode ser destruído).
    fn change_choice(&self, index: u32, change: impl FnOnce(&mut Choice) + 'static) {
        if let Some(choice) = self.import.borrow_mut().choices.get_mut(&index) {
            change(choice);
        }
        self.later(move |shell| {
            shell.redraw_line(index);
            shell.redraw_checks();
        });
    }

    /// A revisão: cabeçalho com a conta, conferências, pendências, as linhas e os botões.
    fn draw_review(&self, review: Rc<Review>) {
        self.import_tabs();
        // Como no extrato: a página fica parada e só as linhas rolam.
        self.scroller.set_vertical_scroll(false);
        {
            let mut ui = self.import.borrow_mut();
            ui.review = Some(Rc::clone(&review));
            ui.holders.clear();
            ui.open = None;
        }
        let card = Widget::vbox(12)
            .class("dr-card")
            .class("dr-lines")
            .expand(true, true);

        let head = Widget::hbox(16);
        let about = Widget::vbox(2).expand(true, false);
        about.append(
            Widget::label("Revisar importação")
                .class("dr-field-label")
                .left(),
        );
        about.append(Widget::label(&review.file).class("dr-muted").left().wrap());
        head.append(about);
        let pick = Widget::vbox(4).valign(Align::End);
        pick.append(Widget::label("Conta").class("dr-field-label").left());
        let account = plain_dropdown(&review.accounts, &review.account)
            .expand(false, false)
            .min_width(scale(340));
        {
            let (me, accounts) = (self.me.clone(), review.accounts.clone());
            account.on_selected(move || {
                let Some(shell) = me.upgrade() else { return };
                let value = account
                    .selected()
                    .and_then(|position| accounts.get(position))
                    .map(|option| option.value.clone())
                    .unwrap_or_default();
                // Outra conta revisa o lote de novo: as linhas já importadas dependem dela.
                let mut ui = shell.import.borrow_mut();
                ui.account = value;
                ui.choices.clear();
                ui.errors.clear();
                drop(ui);
                shell.later(Shell::reload);
            });
        }
        pick.append(account);
        head.append(pick);
        card.append(head);

        let checks = Widget::hbox(8);
        let (total_class, mark) = match review.total_level.as_str() {
            "ok" => ("dr-chip-first", ""),
            "bad" => ("dr-chip-last", ""),
            _ => ("dr-chip-mid", ""),
        };
        checks.append(
            Widget::label(&format!("{}{mark}", review.total_text))
                .class("dr-chip")
                .class(total_class),
        );
        if review.done {
            checks.append(
                Widget::label("Todas as linhas deste arquivo já estão no Dracma.")
                    .class("dr-chip")
                    .class("dr-chip-first"),
            );
        }
        checks.append(
            Widget::label("Sugestões da IA indisponíveis; propostas por regras e histórico.")
                .class("dr-chip")
                .class("dr-chip-warn"),
        );
        card.append(checks);

        let pending = Widget::vbox(4);
        self.import.borrow_mut().checks = Some(pending);
        card.append(pending);

        let table = Widget::vbox(0);
        let header = Widget::hbox(8).class("dr-line-head");
        header.append(head_cell("✓", W_MARK, false).tooltip("Importar"));
        header.append(head_cell("DATA", W_DAY, false));
        header.append(Widget::label("LANÇAMENTO").left().expand(true, false));
        header.append(head_cell("DESCRIÇÃO", W_DESCRIPTION, false));
        header.append(head_cell("CATEGORIA", W_CATEGORY, false));
        header.append(head_cell("VALOR", W_AMT, true));
        header.append(head_cell("AÇÕES", W_ACTIONS, false));
        header.append(head_cell("SITUAÇÃO", W_STATUS, false));
        // O lugar da barra de rolagem das linhas: o cabeçalho fica fora dela e as colunas, alinhadas.
        header.append(Widget::label("").min_width(SCROLLBAR));
        card.append(header);
        if review.lines.is_empty() {
            table.append(
                Widget::label("O arquivo não tem lançamentos.")
                    .class("dr-muted")
                    .left(),
            );
        }
        for line in &review.lines {
            let holder = Widget::vbox(0);
            self.import.borrow_mut().holders.insert(line.index, holder);
            table.append(holder);
            self.fill_line(&review, line, holder);
        }
        card.append(Widget::scrolled_bar(table).expand(true, true));

        let buttons = Widget::hbox(8).halign(Align::End);
        buttons.append(
            action(&self.me, "Cancelar", |shell| shell.drop_batch(None))
                .class("dr-secondary")
                .tooltip("Voltar ao arquivo, sem gravar nada"),
        );
        let confirm =
            action(&self.me, "Importar", |shell| shell.confirm_import()).class("dr-primary");
        confirm.set_sensitive(!review.done);
        buttons.append(confirm);
        card.append(buttons);
        self.body.append(card);
        self.redraw_checks();
        self.snapshot_import_review(&review);
    }

    /// Conferência visual (`DRACMA_SNAPSHOT_STEP`, com `DRACMA_SNAPSHOT_STATE=1` e a tela Importação guardada):
    /// `import-rules` abre a aba das regras; `import-review`, `import-history`, `import-project`, `import-reversal` e
    /// `import-rule` abrem a revisão do lote `DRACMA_SNAPSHOT_BATCH` (e o painel, ou a janela de regras, da primeira linha
    /// que pode ser importada).
    fn snapshot_import_start(&self) {
        let Ok(step) = std::env::var("DRACMA_SNAPSHOT_STEP") else {
            return;
        };
        let mut ui = self.import.borrow_mut();
        if ui.snapshot || !step.starts_with("import") {
            return;
        }
        if step == "import-rules" {
            ui.snapshot = true;
            ui.tab = ImportTab::Rules;
        } else if let Ok(batch) = std::env::var("DRACMA_SNAPSHOT_BATCH") {
            ui.batch = Some(batch);
        }
    }

    fn snapshot_import_review(&self, review: &Review) {
        let Ok(step) = std::env::var("DRACMA_SNAPSHOT_STEP") else {
            return;
        };
        if self.import.borrow().snapshot || !step.starts_with("import") {
            return;
        }
        self.import.borrow_mut().snapshot = true;
        let panel = |wanted: &dyn Fn(&ImportLine) -> bool| {
            review
                .lines
                .iter()
                .find(|line| line.importable() && wanted(line))
                .map(|line| line.index)
        };
        match step.as_str() {
            "import-history" => {
                if let Some(index) = panel(&|line| !line.history.is_empty()) {
                    self.toggle_panel(index, Panel::History);
                }
            }
            "import-project" => {
                if let Some(index) = panel(&|_| true) {
                    self.toggle_panel(index, Panel::Project);
                }
            }
            "import-reversal" => {
                if let Some(index) = panel(&|line| !line.candidates.is_empty()) {
                    self.toggle_panel(index, Panel::Reversal);
                }
            }
            "import-rule" => {
                if let Some(index) = panel(&|_| true) {
                    self.open_rule_window(index);
                }
            }
            _ => {}
        }
    }

    /// Redesenha a linha `index` no lugar dela.
    fn redraw_line(&self, index: u32) {
        let (review, holder) = {
            let ui = self.import.borrow();
            (ui.review.clone(), ui.holders.get(&index).copied())
        };
        let (Some(review), Some(holder)) = (review, holder) else {
            return;
        };
        if let Some(line) = review.lines.iter().find(|line| line.index == index) {
            self.fill_line(&review, line, holder);
        }
    }

    /// O quadro do que falta antes de importar (total que não confere, linhas sem categoria) e a recusa do servidor.
    fn redraw_checks(&self) {
        let (review, holder, general, choices) = {
            let ui = self.import.borrow();
            (
                ui.review.clone(),
                ui.checks,
                ui.errors.get("").cloned(),
                ui.choices.clone(),
            )
        };
        let (Some(review), Some(holder)) = (review, holder) else {
            return;
        };
        holder.clear();
        holder.remove_class("dr-validations");
        holder.remove_class("dr-refused");
        let mut pending = Vec::new();
        if review.total_level == "bad" {
            pending.push(
                "A soma das linhas não confere com o total do documento: nada pode ser importado."
                    .to_owned(),
            );
        }
        let without = review
            .lines
            .iter()
            .filter(|line| line.importable())
            .filter_map(|line| choices.get(&line.index))
            .filter(|choice| {
                choice.marked
                    && choice.reversal.is_empty()
                    && !review
                        .categories
                        .iter()
                        .any(|option| option.value == choice.category)
            })
            .count();
        if without > 0 {
            pending.push(format!("{without} linha(s) marcada(s) sem categoria."));
        }
        if general.is_none() && pending.is_empty() {
            return;
        }
        let _ = holder.class("dr-validations");
        let title = match &general {
            Some(text) => {
                let _ = holder.class("dr-refused");
                Widget::label(text).class("dr-neg")
            }
            None => Widget::label("Antes de importar"),
        };
        holder.append(title.class("dr-group").left().wrap());
        for text in pending {
            holder.append(Widget::label(&format!("• {text}")).left().wrap());
        }
    }

    /// Desenha a linha (e o painel aberto nela) dentro de `holder`.
    fn fill_line(&self, review: &Rc<Review>, line: &ImportLine, holder: Widget) {
        holder.clear();
        if !line.importable() {
            holder.append(Self::locked_line(review, line));
            return;
        }
        let choice = self.choice_of(line);
        let (open, error) = {
            let ui = self.import.borrow();
            (
                ui.open
                    .filter(|(index, _)| *index == line.index)
                    .map(|(_, panel)| panel),
                ui.errors.get(&format!("linha.{}", line.index)).cloned(),
            )
        };
        let index = line.index;
        let reversal = line
            .candidates
            .iter()
            .find(|candidate| candidate.id == choice.reversal);

        let row = Widget::hbox(8).class("dr-line");
        if !choice.marked {
            let _ = row.class("dr-unmarked");
        }
        if error.is_some() {
            let _ = row.class("dr-invalid");
        }
        let mark = {
            let me = self.me.clone();
            Widget::check("", choice.marked, move || {
                if let Some(shell) = me.upgrade() {
                    shell.change_choice(index, |choice| choice.marked = !choice.marked);
                }
            })
            .tooltip(&format!("Importar \"{}\"", line.name))
            .valign(Align::Start)
        };
        row.append(cell(mark, W_MARK));
        row.append(cell(
            Widget::label(&line.day).left().valign(Align::Start),
            W_DAY,
        ));

        let name = Widget::vbox(4).expand(true, false);
        name.append(Widget::label(&line.name).left().wrap());
        let sub = Widget::hbox(6);
        sub.append(source_chip(source_of(line, &choice)));
        if let Some(text) = self.linked_text(review, &choice) {
            sub.append(
                Widget::label(&text)
                    .class("dr-chip")
                    .class("dr-chip-first")
                    .valign(Align::Center),
            );
        }
        if !line.history.is_empty() {
            let shown = open == Some(Panel::History);
            let text = if shown {
                "▾ ocultar nomes usados antes".to_owned()
            } else {
                format!("▸ {} nome(s) usado(s) antes", line.history.len())
            };
            // Numa linha própria, abaixo dos selos: na mesma, a coluna do nome ficaria larga demais.
            name.append(sub);
            name.append(
                action(&self.me, &text, move |shell| {
                    shell.toggle_panel(index, Panel::History);
                })
                .flat()
                .class("dr-textlink")
                .halign(Align::Start),
            );
        } else {
            name.append(sub);
        }
        row.append(name);

        let description = Widget::entry("Descrição (opcional)")
            .min_width(scale(W_DESCRIPTION))
            .expand(false, false)
            .valign(Align::Start)
            .tooltip(&format!("Descrição de \"{}\"", line.name));
        description.set_entry_text(&choice.description);
        {
            let me = self.me.clone();
            description.on_changed(move || {
                if let Some(shell) = me.upgrade()
                    && let Some(choice) = shell.import.borrow_mut().choices.get_mut(&index)
                {
                    choice.description = description.entry_text();
                }
            });
        }
        row.append(cell(description, W_DESCRIPTION));

        let category = if let Some(candidate) = reversal {
            let box_ = Widget::vbox(2);
            box_.append(
                Widget::label(&format!("↶ Estorna {} {}", candidate.day, candidate.name))
                    .class("dr-info")
                    .left()
                    .wrap(),
            );
            box_.append(
                Widget::label(&format!(
                    "{} · {}",
                    candidate.category, candidate.amount.text
                ))
                .class("dr-muted")
                .class("dr-small")
                .left()
                .wrap(),
            );
            box_
        } else {
            let dropdown = dropdown_of(&review.categories, &choice.category)
                .tooltip(&format!("Categoria de \"{}\"", line.name))
                .valign(Align::Start);
            let (me, categories) = (self.me.clone(), review.categories.clone());
            dropdown.on_selected(move || {
                if let Some(shell) = me.upgrade() {
                    let value = chosen(dropdown, &categories);
                    shell.change_choice(index, move |choice| choice.category = value);
                }
            });
            dropdown
        };
        row.append(cell(category.min_width(scale(W_CATEGORY)), W_CATEGORY));
        row.append(cell(amount(&line.amount).valign(Align::Start), W_AMT));

        let actions = Widget::hbox(4).valign(Align::Start);
        let icon = |glyph: &str, tip: &str, on: bool, run: Box<dyn Fn(&Shell)>| {
            let button = action(&self.me, glyph, run)
                .class("dr-icon")
                .class("dr-glyph")
                .tooltip(tip);
            if on {
                button.class("dr-on")
            } else {
                button
            }
        };
        let project_tip = self
            .linked_text(review, &choice)
            .unwrap_or_else(|| "Nenhum projeto".to_owned());
        actions.append(icon(
            solid::LINK.text(),
            &project_tip,
            !choice.project.is_empty(),
            Box::new(move |shell| shell.toggle_panel(index, Panel::Project)),
        ));
        actions.append(icon(
            solid::ROTATE_LEFT.text(),
            &format!("Marcar \"{}\" como estorno", line.name),
            !choice.reversal.is_empty(),
            Box::new(move |shell| shell.toggle_panel(index, Panel::Reversal)),
        ));
        let rule_tip = if choice.rule.is_empty() {
            format!("Criar regra para \"{}\"", line.name)
        } else {
            format!("Regra: nome começa com \"{}\"", choice.rule)
        };
        actions.append(icon(
            solid::FLAG.text(),
            &rule_tip,
            !choice.rule.is_empty(),
            Box::new(move |shell| shell.open_rule_window(index)),
        ));
        row.append(cell(actions, W_ACTIONS));

        let status = if reversal.is_some() {
            Widget::label("Estorno").class("dr-info")
        } else if choice.marked {
            Widget::label("Nova").class("dr-pos")
        } else {
            Widget::label("Não importar").class("dr-muted")
        };
        row.append(cell(status.left().valign(Align::Start), W_STATUS));
        holder.append(row);

        if let Some(error) = error {
            holder.append(
                Widget::label(&error)
                    .class("dr-error")
                    .left()
                    .wrap()
                    .class("dr-line-error"),
            );
        }
        match open {
            Some(Panel::History) => holder.append(self.history_panel(line, &choice)),
            Some(Panel::Project) => holder.append(self.project_panel(review, line, &choice)),
            Some(Panel::Reversal) => holder.append(self.reversal_panel(line, &choice)),
            None => {}
        }
    }

    /// Uma linha que não pode ser importada (já no livro, ou de mês fechado): só leitura, sem marca, ícones ou histórico.
    fn locked_line(review: &Review, line: &ImportLine) -> Widget {
        let (status, tip) = if line.status == "DUPLICATE" {
            (
                "Já importada",
                "Já existe no razão: a linha não pode ser importada.",
            )
        } else {
            (
                "Mês fechado",
                "A linha é de um mês fechado e não pode ser importada.",
            )
        };
        let row = Widget::hbox(8)
            .class("dr-line")
            .class("dr-locked")
            .tooltip(tip);
        let muted = |text: &str| Widget::label(text).class("dr-muted").left();
        row.append(cell(Widget::label(""), W_MARK));
        row.append(cell(muted(&line.day), W_DAY));
        row.append(muted(&line.name).wrap().expand(true, false));
        let category = review
            .categories
            .iter()
            .find(|option| option.value == line.category)
            .map_or("—", |option| option.label.as_str());
        row.append(cell(
            muted(if line.description.is_empty() {
                "—"
            } else {
                &line.description
            })
            .wrap(),
            W_DESCRIPTION,
        ));
        row.append(cell(muted(category).wrap(), W_CATEGORY));
        row.append(cell(
            Widget::label(&line.amount.text)
                .class("dr-amount")
                .class("dr-muted")
                .halign(Align::End)
                .expand(true, false),
            W_AMT,
        ));
        row.append(cell(Widget::label(""), W_ACTIONS));
        row.append(cell(muted(status), W_STATUS));
        row
    }

    /// O projeto e o item escolhidos, por nome (`Projeto › Item`); nenhum, `None`.
    fn linked_text(&self, review: &Review, choice: &Choice) -> Option<String> {
        let project = review
            .projects
            .iter()
            .find(|project| project.id == choice.project)?;
        let item = project.items.iter().find(|item| item.value == choice.item);
        Some(match item {
            Some(item) => format!("{} › {}", project.name, item.label),
            None => project.name.clone(),
        })
    }

    /// Abre o painel `panel` da linha `index`, fechando o que estiver aberto em outra; aberto, fecha.
    fn toggle_panel(&self, index: u32, panel: Panel) {
        let (before, project) = {
            let ui = self.import.borrow();
            (
                ui.open,
                ui.choices
                    .get(&index)
                    .map(|choice| choice.project.clone())
                    .unwrap_or_default(),
            )
        };
        let now = if before == Some((index, panel)) {
            None
        } else {
            Some((index, panel))
        };
        {
            let mut ui = self.import.borrow_mut();
            ui.open = now;
            ui.pending_project = project;
        }
        if let Some((other, _)) = before.filter(|(other, _)| *other != index) {
            self.redraw_line(other);
        }
        self.redraw_line(index);
    }

    /// Aplica `change` à escolha da linha, fecha o painel e redesenha.
    fn close_panel(&self, index: u32, change: impl FnOnce(&mut Choice) + 'static) {
        self.import.borrow_mut().open = None;
        self.change_choice(index, change);
    }

    /// O título de um painel e o botão de fechar.
    fn panel_head(&self, index: u32, title: &str) -> Widget {
        let head = Widget::hbox(8);
        head.append(
            Widget::label(title)
                .class("dr-group")
                .left()
                .expand(true, false),
        );
        head.append(
            action(&self.me, solid::XMARK.text(), move |shell| {
                shell.close_panel(index, |_| {});
            })
            .class("dr-icon")
            .class("dr-glyph")
            .tooltip("Fechar painel"),
        );
        head
    }

    /// Os nomes usados antes: clicar num escolhe a categoria dele; e as descrições dadas antes, que preenchem a descrição.
    fn history_panel(&self, line: &ImportLine, choice: &Choice) -> Widget {
        let index = line.index;
        let panel = Widget::vbox(4).class("dr-panel");
        panel.append(self.panel_head(index, &format!("Nomes usados antes · {}", line.name)));
        for used in &line.history {
            let row = Widget::hbox(12);
            row.append(
                Widget::label(&format!("{} · {}", used.name, used.last))
                    .class("dr-muted")
                    .left()
                    .expand(true, false),
            );
            row.append(
                Widget::label(&format!("{}×", used.uses))
                    .class("dr-pos")
                    .class("dr-group"),
            );
            row.append(
                Widget::label(&used.path)
                    .left()
                    .min_width(scale(W_CATEGORY)),
            );
            let category = used.category.clone();
            let mut button = Widget::button_with(row, {
                let me = self.me.clone();
                move || {
                    if let Some(shell) = me.upgrade() {
                        let category = category.clone();
                        shell.close_panel(index, move |choice| choice.category = category);
                    }
                }
            })
            .flat()
            .class("dr-account-name")
            .tooltip(&format!(
                "Usar a categoria \"{}\" (de \"{}\")",
                used.path, used.name
            ));
            if used.category == choice.category {
                button = button.class("dr-selected");
            }
            panel.append(button);
        }
        if !line.descriptions.is_empty() {
            panel.append(
                Widget::label("Descrições dadas antes")
                    .class("dr-field-label")
                    .left(),
            );
            let row = Widget::hbox(6);
            for used in &line.descriptions {
                let text = used.value.clone();
                row.append(
                    action(
                        &self.me,
                        &format!("{} ({})", used.value, used.label),
                        move |shell| {
                            let text = text.clone();
                            shell.change_choice(index, move |choice| choice.description = text);
                        },
                    )
                    .class("dr-secondary")
                    .tooltip("Usar esta descrição"),
                );
            }
            panel.append(row);
        }
        panel
    }

    /// O projeto e o item: o projeto mostra os itens ("Nenhum projeto" desvincula); o item vincula a linha e fecha.
    fn project_panel(&self, review: &Rc<Review>, line: &ImportLine, choice: &Choice) -> Widget {
        let index = line.index;
        let pending = self.import.borrow().pending_project.clone();
        let panel = Widget::vbox(8).class("dr-panel");
        panel.append(self.panel_head(index, &format!("Vincular a projeto · {}", line.name)));
        let mut projects = vec![Opt {
            value: String::new(),
            label: "Nenhum projeto".to_owned(),
        }];
        projects.extend(review.projects.iter().map(|project| Opt {
            value: project.id.clone(),
            label: project.name.clone(),
        }));
        let fields = Widget::hbox(16);
        let project = plain_dropdown(&projects, &pending);
        {
            let me = self.me.clone();
            project.on_selected(move || {
                let Some(shell) = me.upgrade() else { return };
                let value = project
                    .selected()
                    .and_then(|position| projects.get(position))
                    .map(|option| option.value.clone())
                    .unwrap_or_default();
                if value.is_empty() {
                    shell.close_panel(index, |choice| {
                        choice.project.clear();
                        choice.item.clear();
                    });
                } else {
                    shell.import.borrow_mut().pending_project = value;
                    shell.later(move |shell| shell.redraw_line(index));
                }
            });
        }
        fields.append(crate::accounts::field("Projeto", project, None));
        let items = review
            .projects
            .iter()
            .find(|project| project.id == pending)
            .map(|project| project.items.clone())
            .unwrap_or_default();
        let wanted = if pending == choice.project {
            choice.item.as_str()
        } else {
            ""
        };
        let item = dropdown_of(&items, wanted);
        item.set_sensitive(!items.is_empty());
        {
            let me = self.me.clone();
            item.on_selected(move || {
                let Some(shell) = me.upgrade() else { return };
                let value = chosen(item, &items);
                if value.is_empty() {
                    return;
                }
                let project = shell.import.borrow().pending_project.clone();
                shell.close_panel(index, move |choice| {
                    choice.project = project;
                    choice.item = value;
                });
            });
        }
        fields.append(crate::accounts::field("Item do projeto", item, None));
        panel.append(fields);
        panel
    }

    /// A compra que este crédito estorna, entre as da conta que podem ser: clicar escolhe (e a primeira linha desfaz).
    fn reversal_panel(&self, line: &ImportLine, choice: &Choice) -> Widget {
        let index = line.index;
        let panel = Widget::vbox(4).class("dr-panel");
        panel.append(self.panel_head(index, &format!("Estorno · {}", line.name)));
        panel.append(
            Widget::label(&format!(
                "Escolha a perna da compra que este crédito de {} estorna; a categoria e o projeto vêm dela.",
                line.amount.text
            ))
            .class("dr-muted")
            .left()
            .wrap(),
        );
        let head = Widget::hbox(8).class("dr-line-head");
        head.append(head_cell("DATA", W_DAY, false));
        head.append(Widget::label("LANÇAMENTO").left().expand(true, false));
        head.append(head_cell("CATEGORIA", W_CATEGORY, false));
        head.append(head_cell("PARCELA", 80, false));
        head.append(head_cell("VALOR", W_AMT, true));
        panel.append(head);
        let pick = |id: &str, content: Widget| {
            let id = id.to_owned();
            let me = self.me.clone();
            let selected = id == choice.reversal;
            let button = Widget::button_with(content, move || {
                if let Some(shell) = me.upgrade() {
                    let id = id.clone();
                    shell.close_panel(index, move |choice| choice.reversal = id);
                }
            })
            .flat()
            .class("dr-account-name");
            if selected {
                button.class("dr-selected")
            } else {
                button
            }
        };
        panel.append(pick("", Widget::label("Não é estorno").left()));
        if line.candidates.is_empty() {
            panel.append(
                Widget::label(
                    "Nenhuma compra desta conta, nos últimos 12 meses, pode ser estornada por este crédito.",
                )
                .class("dr-muted")
                .left()
                .wrap(),
            );
        }
        for candidate in &line.candidates {
            let row = Widget::hbox(8);
            row.append(cell(Widget::label(&candidate.day).left(), W_DAY));
            row.append(
                Widget::label(&candidate.name)
                    .left()
                    .wrap()
                    .expand(true, false),
            );
            row.append(cell(
                Widget::label(&candidate.category).left().wrap(),
                W_CATEGORY,
            ));
            row.append(cell(
                Widget::label(if candidate.installment.is_empty() {
                    "—"
                } else {
                    &candidate.installment
                })
                .left(),
                80,
            ));
            row.append(cell(amount(&candidate.amount), W_AMT));
            panel.append(pick(&candidate.id, row));
        }
        panel
    }

    /// Envia as escolhas: gravadas todas, o aviso e a revisão lida de novo; recusadas, os erros ao lado das linhas.
    fn confirm_import(&self) {
        let (review, choices) = {
            let ui = self.import.borrow();
            (ui.review.clone(), ui.choices.clone())
        };
        let Some(review) = review else { return };
        if self.busy.replace(true) {
            return;
        }
        let fields = sent(&review, &choices);
        let path = format!("/importacao/lote/{}", review.batch);
        self.background(
            move |api| {
                let fields: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect();
                api.post(&path, &fields)
            },
            |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.toast(written.notice.level, &written.notice.text);
                        {
                            let mut ui = shell.import.borrow_mut();
                            ui.choices.clear();
                            ui.errors.clear();
                        }
                        if shell.screen.get() == Screen::Import {
                            shell.reload();
                        }
                    }
                    Err(WriteError::Refused(errors)) => {
                        let indexes: Vec<u32> = {
                            let mut ui = shell.import.borrow_mut();
                            ui.errors = errors;
                            ui.holders.keys().copied().collect()
                        };
                        for index in indexes {
                            shell.redraw_line(index);
                        }
                        shell.redraw_checks();
                    }
                    Err(WriteError::Failed(error)) => {
                        warn!("falha ao importar: {error}");
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
    }

    /// A linha `index` passa a usar a regra criada nela (prefixo) e a categoria dela.
    pub(crate) fn take_rule(&self, index: u32, prefix: &str, category: &str) {
        let (prefix, category) = (prefix.trim().to_uppercase(), category.to_owned());
        self.change_choice(index, move |choice| {
            choice.rule = prefix;
            choice.category = category;
        });
    }

    /// O nome e a categoria escolhida da linha `index` (para a janela de regras).
    pub(crate) fn line_for_rule(&self, index: u32) -> Option<(String, String)> {
        let ui = self.import.borrow();
        let review = ui.review.as_ref()?;
        let line = review.lines.iter().find(|line| line.index == index)?;
        let category = ui
            .choices
            .get(&index)
            .map_or_else(|| line.category.clone(), |choice| choice.category.clone());
        Some((line.name.clone(), category))
    }

    /// As categorias que uma linha do lote pode ter (para a janela de regras).
    pub(crate) fn review_categories(&self) -> Vec<Opt> {
        self.import
            .borrow()
            .review
            .as_ref()
            .map(|review| review.categories.clone())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use br_commons::lang::json;

    fn tree(text: &str) -> Node {
        json::tree(text).ok().flatten().unwrap_or_default()
    }

    const REVIEW: &str = r#"{"batch":"b1","file":"Flash · Extrato · 01/12/2026 a 05/12/2026","account":"a1",
        "accounts":[{"value":"a1","label":"Ativo › Flash"}],"categories":[{"value":"c1","label":"Despesa › Padaria"}],
        "projects":[{"id":"p1","name":"Casa","items":[{"value":"i1","label":"Pintura"}]}],
        "total":{"level":"none","text":"Documento sem total declarado"},"done":false,
        "lines":[
          {"index":0,"day":"05/12","name":"PADARIA 01/03","amount":{"value":"-12.34","text":"-R$ 12,34"},"status":"NEW",
           "source":"HISTORY","category":"c1","description":"Pão","descriptions":[{"value":"Pão","label":"3×"}],
           "history":[{"name":"PADARIA","category":"c1","path":"Despesa › Padaria","uses":3,"last":"11/2026"}],"candidates":[]},
          {"index":1,"day":"03/12","name":"CREDITO","amount":{"value":"100.00","text":"R$ 100,00"},"status":"DUPLICATE",
           "source":"NONE","category":"","description":"","descriptions":[],"history":[],
           "candidates":[{"id":"k","day":"01/11","name":"Loja","category":"Despesa","installment":"","amount":{"value":"-100.00","text":"-R$ 100,00"}}]}]}"#;

    #[test]
    fn reads_the_review_of_a_batch() {
        let BatchRead::Review(review) = batch_of(&tree(REVIEW)) else {
            panic!("sem revisão")
        };
        assert_eq!(review.batch, "b1");
        assert_eq!(review.projects[0].items[0].label, "Pintura");
        assert_eq!(review.total_level, "none");
        let line = &review.lines[0];
        assert!(line.importable());
        assert!(line.amount.negative);
        assert_eq!(line.history[0].uses, "3");
        assert_eq!(line.descriptions[0].label, "3×");
        assert!(!review.lines[1].importable());
        assert_eq!(review.lines[1].candidates[0].id, "k");
    }

    #[test]
    fn a_batch_no_longer_there_is_its_warning() {
        assert_eq!(
            batch_of(&tree(r#"{"gone":"O lote não existe mais."}"#)),
            BatchRead::Gone("O lote não existe mais.".to_owned())
        );
    }

    #[test]
    fn sends_each_importable_line_by_the_names_the_api_reads() {
        let BatchRead::Review(review) = batch_of(&tree(REVIEW)) else {
            panic!("sem revisão")
        };
        let mut choices = HashMap::new();
        choices.insert(
            0,
            Choice {
                marked: true,
                category: "c1".into(),
                project: "p1".into(),
                item: "i1".into(),
                description: "Pão".into(),
                ..Choice::default()
            },
        );
        let fields = sent(&review, &choices);
        let get = |name: &str| {
            fields
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.as_str())
        };
        assert_eq!(get("linha.0.enviada"), Some("1"));
        assert_eq!(get("linha.0.importar"), Some("1"));
        assert_eq!(get("linha.0.item"), Some("i1"));
        // A linha já importada não vai.
        assert_eq!(get("linha.1.enviada"), None);
        // Desmarcada, vai sem o "importar".
        if let Some(choice) = choices.get_mut(&0) {
            choice.marked = false;
        }
        assert_eq!(
            sent(&review, &choices)
                .iter()
                .filter(|(key, _)| key == "linha.0.importar")
                .count(),
            0
        );
    }

    #[test]
    fn the_prefix_of_a_name_drops_the_installment() {
        assert_eq!(prefix_of("LOJA X 03/10"), "LOJA X");
        assert_eq!(prefix_of("  PADARIA  "), "PADARIA");
        assert_eq!(prefix_of("PIX 12/2026"), "PIX 12/2026");
    }

    #[test]
    fn the_source_follows_the_choice() {
        let BatchRead::Review(review) = batch_of(&tree(REVIEW)) else {
            panic!("sem revisão")
        };
        let line = &review.lines[0];
        let mut choice = Choice::proposed(line);
        assert_eq!(source_of(line, &choice), "HISTORY");
        choice.category = "outra".into();
        assert_eq!(source_of(line, &choice), "CHOSEN");
        choice.category.clear();
        assert_eq!(source_of(line, &choice), "NONE");
        choice.rule = "PADARIA".into();
        assert_eq!(source_of(line, &choice), "RULE");
    }
}
