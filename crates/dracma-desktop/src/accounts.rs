//! A tela Plano de Contas (`/contas`): a árvore recolhível com filtro ao vivo e as janelas de nova conta, edição e exclusão.
//!
//! Copia o que a tela da web (`accounts.js`, `tree.js`) faz: grupos abertos lembrados entre execuções; filtro por nome sem
//! distinguir acento nem caixa, que mantém as contas acima e abaixo do que casa; ações por linha (subconta, inativar/reativar,
//! editar, excluir); janelas que não fecham por clique fora; erros ao lado do campo sem perder o digitado; exclusão que diz o
//! impacto e pede a conta de destino dos lançamentos; aviso após cada gravação e a linha gravada em destaque por um instante.

use crate::api::{Account, ApiError, Deletion, Form, Freeze, Level, Opt, WriteError, Written};
use crate::prefs;
use crate::shell::{Shell, action};
use crate::tree;
use crate::ui::{CHOOSE, ERROR_LINE, SLOT};
use br_commons::font_awesome::solid;
use br_commons::gui::gtk::{self, Align, Widget};
use br_commons::{debug, warn};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Onde a lista de grupos abertos é guardada.
const OPEN_FILE: &str = "tree-open";

/// Uma linha da árvore na tela.
struct RowView {
    account: Account,
    row: Widget,
    toggle: Option<Widget>,
}

/// O estado da tela: as linhas, os grupos abertos e o filtro.
#[derive(Default)]
pub struct AccountsView {
    rows: Vec<RowView>,
    open: HashSet<String>,
    filter: String,
    empty: Option<Widget>,
}

fn load_open() -> HashSet<String> {
    prefs::read(OPEN_FILE)
        .unwrap_or_default()
        .split(['\n', ','])
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

fn save_open(open: &HashSet<String>) {
    let mut ids: Vec<&str> = open.iter().map(String::as_str).collect();
    ids.sort_unstable();
    prefs::write(OPEN_FILE, &ids.join(","));
}

/// Texto de um valor, ou vazio.
pub(crate) fn value<'a>(values: &'a HashMap<String, String>, name: &str) -> &'a str {
    values.get(name).map_or("", String::as_str)
}

/// A posição de `wanted` em `options`, somada de 1 pelo "escolha" que vem antes; 0 se não houver.
pub(crate) fn position_of(options: &[Opt], wanted: &str) -> usize {
    options
        .iter()
        .position(|option| option.value == wanted)
        .map_or(0, |position| position + 1)
}

/// A lista suspensa de `options`, com "Escolha…" na frente, na posição de `wanted`.
pub(crate) fn dropdown_of(options: &[Opt], wanted: &str) -> Widget {
    let mut items = vec![CHOOSE.to_owned()];
    items.extend(options.iter().map(|option| option.label.clone()));
    let dropdown = Widget::dropdown(&items).expand(true, false);
    dropdown.set_selected(position_of(options, wanted));
    dropdown
}

/// O valor escolhido na lista suspensa (vazio se for o "escolha").
pub(crate) fn chosen(dropdown: Widget, options: &[Opt]) -> String {
    dropdown
        .selected()
        .and_then(|position| position.checked_sub(1))
        .and_then(|position| options.get(position))
        .map(|option| option.value.clone())
        .unwrap_or_default()
}

/// Um campo: rótulo, controle e o erro dele logo abaixo (com o lugar reservado, para a janela não mudar de tamanho).
pub(crate) fn field(label: &str, control: Widget, error: Option<&String>) -> Widget {
    let column = Widget::vbox(4).expand(true, false);
    column.append(Widget::label(label).class("dr-field-label"));
    column.append(control);
    // O lugar do erro é reservado mesmo sem erro: a janela não muda de tamanho quando a recusa aparece. Vazio e sem quebra de
    // linha: um texto só de espaço, quebrando, faz o GTK medir uma largura negativa e redesenhar sem parar.
    column.append(match error {
        Some(error) => Widget::label(error).class("dr-error").wrap().left(),
        None => Widget::label("")
            .class("dr-error")
            .min_height(crate::shell::scale(ERROR_LINE)),
    });
    column
}

/// O erro do formulário todo, no topo.
pub(crate) fn general_error(card: Widget, errors: &HashMap<String, String>) {
    if let Some(error) = errors.get("") {
        card.append(Widget::label(error).class("dr-error").wrap());
    }
}

/// Os botões de uma janela: Cancelar ao lado do principal.
pub(crate) fn buttons(shell: &Shell, main: Widget) -> Widget {
    let row = Widget::hbox(8).halign(Align::End);
    row.append(action(&shell.me, "Cancelar", |shell| shell.close_dialog()).class("dr-secondary"));
    row.append(main);
    row
}

impl Shell {
    /// O botão "Nova conta", ao lado do título (visível sem rolar).
    pub(crate) fn accounts_header(&self) {
        self.actions.append(
            action(&self.me, "Nova conta", |shell| {
                shell.open_form(
                    "/contas/novo".to_owned(),
                    "/contas".to_owned(),
                    "Nova conta".to_owned(),
                );
            })
            .class("dr-primary")
            .valign(Align::Center),
        );
    }

    /// Carrega o plano de contas limpando o corpo (entrada na tela, F5, "tentar novamente").
    pub(crate) fn load_accounts(&self) {
        self.body.clear();
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        self.fetch_accounts(None, None);
    }

    /// Lê o plano de contas e redesenha a tela quando chegar, sem limpar o corpo antes (uma gravação não pisca a tela).
    /// `highlight`: a conta gravada, que fica em destaque; `scroll`: a rolagem a manter.
    fn fetch_accounts(&self, highlight: Option<String>, scroll: Option<f64>) {
        let generation = self.generation.get();
        self.background(
            |api| api.accounts(),
            move |shell, result| {
                // A tela mudou (ou recarregou) no meio do caminho: esta resposta não vale mais.
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(accounts) => shell.draw_accounts(accounts, highlight, scroll),
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.body.clear();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    /// A árvore, o filtro e a mensagem de vazio, a partir das contas lidas.
    fn draw_accounts(
        &self,
        accounts: Vec<Account>,
        highlight: Option<String>,
        scroll: Option<f64>,
    ) {
        self.body.clear();
        if accounts.is_empty() {
            self.accounts.borrow_mut().rows.clear();
            self.body.append(
                Widget::label("Nenhuma conta cadastrada. Crie a primeira em \"Nova conta\".")
                    .class("dr-muted"),
            );
            return;
        }

        if let Some(id) = &highlight {
            // A conta gravada tem de estar à vista: abre os grupos acima dela.
            let mut view = self.accounts.borrow_mut();
            view.open.extend(tree::ancestors(&accounts, id));
            save_open(&view.open);
        } else if self.accounts.borrow().rows.is_empty() {
            self.accounts.borrow_mut().open = load_open();
        }

        let filter = self.accounts.borrow().filter.clone();
        let search = Widget::entry("Filtrar por nome").class("dr-filter");
        search.set_entry_text(&filter);
        let me = self.me.clone();
        search.on_changed(move || {
            if let Some(shell) = me.upgrade() {
                let text = search.entry_text();
                shell.accounts.borrow_mut().filter = text;
                shell.apply_tree();
            }
        });
        self.body.append(search);

        let list = Widget::vbox(0).class("dr-tree").class("dr-card");
        let rows: Vec<RowView> = accounts
            .into_iter()
            .map(|account| {
                let (row, toggle) = self.account_row(&account);
                list.append(row);
                RowView {
                    account,
                    row,
                    toggle,
                }
            })
            .collect();
        self.body.append(list);
        let empty = Widget::label("Nenhuma conta encontrada.").class("dr-muted");
        empty.set_visible(false);
        self.body.append(empty);
        {
            let mut view = self.accounts.borrow_mut();
            view.rows = rows;
            view.empty = Some(empty);
        }
        self.apply_tree();

        if let Some(position) = scroll {
            // O conteúdo novo ainda não tem altura: espera o GTK medir antes de devolver a rolagem.
            let scroller = self.scroller;
            gtk::after(60, move || scroller.set_scroll_position(position));
        }
        if let Some(id) = highlight {
            self.flash(&id);
        }
    }

    /// Deixa a linha de `id` em destaque por um instante.
    fn flash(&self, id: &str) {
        if let Some(view) = self
            .accounts
            .borrow()
            .rows
            .iter()
            .find(|r| r.account.id == id)
        {
            let _ = view.row.class("dr-flash");
        }
        let (me, id) = (self.me.clone(), id.to_owned());
        let millis = self.highlight_seconds.get().max(1) * 1000;
        gtk::after(millis, move || {
            // A tela pode ter sido redesenhada: procura a linha de novo em vez de guardar o widget antigo.
            if let Some(shell) = me.upgrade()
                && let Some(view) = shell
                    .accounts
                    .borrow()
                    .rows
                    .iter()
                    .find(|r| r.account.id == id)
            {
                view.row.remove_class("dr-flash");
            }
        });
    }

    /// Mostra as linhas que o filtro e os grupos abertos permitem, e acerta as setas.
    fn apply_tree(&self) {
        let view = self.accounts.borrow();
        let accounts: Vec<Account> = view.rows.iter().map(|r| r.account.clone()).collect();
        let shown = tree::visibility(&accounts, &view.open, &view.filter);
        let filtering = !view.filter.trim().is_empty();
        for (row, visible) in view.rows.iter().zip(&shown) {
            row.row.set_visible(*visible);
            if let Some(toggle) = row.toggle {
                // Filtrando, as setas somem: a árvore mostra o que casa, não o que está aberto.
                toggle.set_visible(!filtering);
                toggle.set_label(if view.open.contains(&row.account.id) {
                    "▾"
                } else {
                    "▸"
                });
            }
        }
        if let Some(empty) = view.empty {
            empty.set_visible(!shown.iter().any(|visible| *visible));
        }
    }

    /// Abre ou fecha um grupo (e lembra), exceto enquanto filtra.
    fn toggle_account(&self, id: &str) {
        {
            let mut view = self.accounts.borrow_mut();
            let is_branch = view
                .rows
                .iter()
                .any(|r| r.account.id == id && r.account.branch);
            if !is_branch || !view.filter.trim().is_empty() {
                return;
            }
            if !view.open.remove(id) {
                view.open.insert(id.to_owned());
            }
            save_open(&view.open);
        }
        self.apply_tree();
    }

    /// A linha de uma conta: recuo, seta, nome, tipo e as ações.
    fn account_row(&self, account: &Account) -> (Widget, Option<Widget>) {
        let row = Widget::hbox(6).class("dr-account");
        if account.inactive {
            let _ = row.class("dr-inactive");
        }
        row.append(Widget::label("").min_width(i32::try_from(account.depth * 22).unwrap_or(0)));

        let id = account.id.clone();
        let toggle = account.branch.then(|| {
            let id = id.clone();
            action(&self.me, "▸", move |shell| shell.toggle_account(&id))
                .flat()
                .class("dr-toggle")
                .tooltip(&format!("Abrir ou fechar {}", account.label))
        });
        match toggle {
            Some(toggle) => row.append(toggle),
            None => row.append(Widget::label("").min_width(26)),
        }
        let click = id.clone();
        let mut name = action(&self.me, &account.label, move |shell| {
            shell.toggle_account(&click)
        })
        .flat()
        .left()
        .class("dr-account-name")
        .expand(true, false);
        if account.group {
            name = name.class("dr-group");
        }
        row.append(name);
        row.append(
            Widget::label(&account.kind)
                .class("dr-chip")
                .centered()
                .min_width(120)
                .valign(Align::Center),
        );

        let actions = Widget::hbox(2).class("dr-actions");
        if account.group {
            let (id, title) = (id.clone(), account.label.clone());
            actions.append(
                action(&self.me, "+", move |shell| {
                    shell.open_form(
                        format!("/contas/{id}/novo"),
                        "/contas".to_owned(),
                        format!("Nova subconta em {title}"),
                    );
                })
                .class("dr-icon")
                .tooltip(&format!("Nova subconta em {}", account.label)),
            );
        } else {
            actions.append(Widget::label("").min_width(SLOT));
        }
        if account.editable {
            actions.append(self.freeze_button(account));
            let (edit_id, edit_name) = (id.clone(), account.label.clone());
            actions.append(
                action(&self.me, solid::PENCIL.text(), move |shell| {
                    shell.open_form(
                        format!("/contas/{edit_id}/editar"),
                        format!("/contas/{edit_id}/editar"),
                        format!("Editar {edit_name}"),
                    );
                })
                .class("dr-icon")
                .class("dr-edit")
                .tooltip(&format!("Editar {}", account.label)),
            );
            let delete_id = id.clone();
            actions.append(
                action(&self.me, solid::TRASH_CAN.text(), move |shell| {
                    shell.open_deletion(&delete_id)
                })
                .class("dr-icon")
                .class("dr-danger-icon")
                .class("dr-trash")
                .tooltip(&format!("Excluir {}", account.name)),
            );
        }
        if !account.editable {
            // Mantém as colunas alinhadas: um espaço no lugar de cada botão que a conta não tem.
            for _ in 0..3 {
                actions.append(Widget::label("").min_width(SLOT));
            }
        }
        row.append(actions);
        (row, toggle)
    }

    /// O cadeado: inativa ou reativa na hora (reversível, sem confirmação); inativa por herança, desabilitado e dizendo o porquê.
    fn freeze_button(&self, account: &Account) -> Widget {
        if account.freeze == Freeze::Inherited {
            let button = Widget::button("🔒", || {})
                .class("dr-icon")
                .tooltip(&format!(
                    "{} está inativa porque uma conta acima dela está inativa",
                    account.name
                ));
            button.set_sensitive(false);
            return button;
        }
        let own = account.freeze == Freeze::Own;
        let id = account.id.clone();
        let tip = if own {
            format!("Reativar {}", account.name)
        } else {
            format!("Inativar {}", account.name)
        };
        action(&self.me, if own { "🔒" } else { "🔓" }, move |shell| {
            let path = format!("/contas/{id}/{}", if own { "ativar" } else { "inativar" });
            shell.write(path, Vec::new(), |shell, written| {
                shell.finish_write(written)
            });
        })
        .class("dr-icon")
        .tooltip(&tip)
    }

    /// Faz uma escrita em segundo plano; `done` recebe o aceite. Recusa de formulário que não é do chamador vira aviso.
    fn write(
        &self,
        path: String,
        fields: Vec<(String, String)>,
        done: impl FnOnce(&Shell, Written) + Send + 'static,
    ) {
        self.background(
            move |api| {
                let fields: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                api.post(&path, &fields)
            },
            move |shell, result| match result {
                Ok(written) => done(shell, written),
                Err(WriteError::Refused(errors)) => {
                    shell.toast(
                        Level::Error,
                        &errors.values().cloned().collect::<Vec<_>>().join(" "),
                    );
                }
                Err(WriteError::Failed(error)) => shell.toast(Level::Error, &error.to_string()),
            },
        );
    }

    /// Depois de gravar: fecha a janela, avisa e lê a árvore de novo, mantendo a rolagem e destacando o que mudou.
    fn finish_write(&self, written: Written) {
        self.close_dialog();
        let level = written.notice.level;
        self.toast(level, &written.notice.text);
        if written.reload {
            let scroll = self.scroller.scroll_position();
            self.fetch_accounts(written.changed, Some(scroll));
        }
    }

    /// Abre a janela do formulário de conta (nova, subconta ou edição) com o que o servidor devolve em `get_path`.
    fn open_form(&self, get_path: String, post_path: String, heading: String) {
        self.background(
            move |api| api.account_form(&get_path),
            move |shell, result| match result {
                Ok(form) => {
                    let values = form.values.clone();
                    let (content, focus) =
                        shell.form_content(heading, post_path, form, &values, &HashMap::new());
                    shell.replace_dialog(content, Some(focus));
                }
                Err(error) => shell.open_failed(&error),
            },
        );
    }

    /// Um formulário que não abriu: "não existe mais" avisa e lê de novo; o resto vira aviso de erro.
    fn open_failed(&self, error: &ApiError) {
        if let ApiError::Gone(text) = error {
            self.toast(Level::Warning, text);
            let scroll = self.scroller.scroll_position();
            self.fetch_accounts(None, Some(scroll));
        } else {
            warn!("falha ao abrir a janela: {error}");
            self.toast(Level::Error, &error.to_string());
        }
    }

    /// O conteúdo da janela de conta: nome, tipo e conta pai (os dois últimos com busca ao digitar), e os botões.
    /// Devolve também o campo que recebe o foco. `values`/`errors`: o que mostrar (o digitado e as recusas).
    fn form_content(
        &self,
        heading: String,
        post_path: String,
        form: Form,
        values: &HashMap<String, String>,
        errors: &HashMap<String, String>,
    ) -> (Widget, Widget) {
        let form = Rc::new(form);
        let card = Widget::vbox(14).min_width(460);
        card.append(Widget::label(&heading).class("dr-dialog-title"));
        general_error(card, errors);

        let name = Widget::entry("").expand(true, false);
        name.set_entry_text(value(values, "name"));
        card.append(field("Nome", name, errors.get("name")));
        let kind = dropdown_of(&form.types, value(values, "type"));
        let parent = dropdown_of(&form.parents, value(values, "parent"));
        let pair = Widget::hbox(12);
        pair.append(field("Tipo", kind, errors.get("type")));
        pair.append(field("Conta pai", parent, errors.get("parent")));
        card.append(pair);

        let me = self.me.clone();
        let save: Rc<dyn Fn()> = {
            let form = Rc::clone(&form);
            Rc::new(move || {
                let Some(shell) = me.upgrade() else { return };
                let values = HashMap::from([
                    ("name".to_owned(), name.entry_text()),
                    ("type".to_owned(), chosen(kind, &form.types)),
                    ("parent".to_owned(), chosen(parent, &form.parents)),
                ]);
                shell.save_account(heading.clone(), post_path.clone(), (*form).clone(), values);
            })
        };
        let on_enter = Rc::clone(&save);
        name.on_activate(move || on_enter());
        let main = Widget::button("Salvar", move || save()).class("dr-primary");
        card.append(buttons(self, main));
        (card, name)
    }

    /// Envia o formulário; recusado, a janela volta com os erros ao lado dos campos e o que foi digitado.
    fn save_account(
        &self,
        heading: String,
        post_path: String,
        form: Form,
        values: HashMap<String, String>,
    ) {
        if self.busy.replace(true) {
            return;
        }
        let fields: Vec<(String, String)> =
            values.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        let path = post_path.clone();
        self.background(
            move |api| {
                let fields: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                api.post(&path, &fields)
            },
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => shell.finish_write(written),
                    Err(WriteError::Refused(errors)) => {
                        let (content, focus) =
                            shell.form_content(heading, post_path, form, &values, &errors);
                        shell.replace_dialog(content, Some(focus));
                    }
                    Err(WriteError::Failed(error)) => {
                        shell.close_dialog();
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
    }

    /// Abre a confirmação de exclusão da conta `id`.
    fn open_deletion(&self, id: &str) {
        let id = id.to_owned();
        let for_content = id.clone();
        self.background(
            move |api| api.deletion(&id),
            move |shell, result| match result {
                Ok(data) => {
                    let content = shell.deletion_content(&for_content, data, "", &HashMap::new());
                    shell.replace_dialog(content, None);
                    shell.cancel_on_escape();
                }
                Err(error) => shell.open_failed(&error),
            },
        );
    }

    /// A confirmação: nomeia a conta, conta o que vai junto e, havendo lançamentos, pede para onde eles vão.
    fn deletion_content(
        &self,
        id: &str,
        data: Deletion,
        rebase: &str,
        errors: &HashMap<String, String>,
    ) -> Widget {
        let card = Widget::vbox(12).min_width(460);
        card.append(Widget::label("Excluir conta").class("dr-dialog-title"));
        general_error(card, errors);
        card.append(Widget::label(&format!("A conta \"{}\" será excluída.", data.path)).wrap());
        if !data.below.is_empty() {
            card.append(
                Widget::label(&format!(
                    "Também serão excluídas as {} subcontas abaixo dela:",
                    data.below.len()
                ))
                .wrap(),
            );
            for path in &data.below {
                card.append(Widget::label(&format!("•  {path}")).class("dr-muted"));
            }
        }
        let target = (data.transactions > 0).then(|| {
            card.append(
                Widget::label(&format!(
                    "A conta tem {} lançamentos; eles vão para a conta escolhida abaixo.",
                    data.transactions
                ))
                .wrap(),
            );
            let dropdown = dropdown_of(&data.targets, rebase);
            card.append(field(
                "Mover lançamentos para",
                dropdown,
                errors.get("rebase"),
            ));
            dropdown
        });

        let id = id.to_owned();
        let me = self.me.clone();
        let moving = target.is_some();
        let targets = data.targets.clone();
        let main = Widget::button(
            if moving { "Mover e excluir" } else { "Excluir" },
            move || {
                let Some(shell) = me.upgrade() else { return };
                let choice = target
                    .map(|dropdown| chosen(dropdown, &targets))
                    .unwrap_or_default();
                shell.delete_account(&id, data.clone(), choice);
            },
        )
        .class("dr-primary")
        .class("dr-danger");
        card.append(buttons(self, main));
        card
    }

    /// Exclui (movendo os lançamentos antes); recusada, a janela volta com o erro.
    fn delete_account(&self, id: &str, data: Deletion, rebase: String) {
        if self.busy.replace(true) {
            return;
        }
        let (path, id) = (format!("/contas/{id}/excluir"), id.to_owned());
        let sent = rebase.clone();
        self.background(
            move |api| api.post(&path, &[("rebase", sent.as_str())]),
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => shell.finish_write(written),
                    Err(WriteError::Refused(errors)) => {
                        let content = shell.deletion_content(&id, data, &rebase, &errors);
                        shell.replace_dialog(content, None);
                        shell.cancel_on_escape();
                    }
                    Err(WriteError::Failed(error)) => {
                        shell.close_dialog();
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
        debug!("exclusão pedida");
    }

    /// Ajuda de conferência visual (`DRACMA_SNAPSHOT_STEP`): põe a tela num estado sem usar o mouse.
    ///
    /// `open` abre todos os grupos; `filter:<texto>` filtra; `new` e `edit` abrem a janela da primeira conta editável;
    /// `delete` abre a exclusão da primeira conta editável com lançamentos (ou da primeira editável).
    pub(crate) fn snapshot_step(&self, step: &str) {
        let first = |wanted: &dyn Fn(&Account) -> bool| {
            self.accounts
                .borrow()
                .rows
                .iter()
                .find(|r| wanted(&r.account))
                .map(|r| r.account.id.clone())
        };
        match step {
            "open" => {
                let mut view = self.accounts.borrow_mut();
                let ids: Vec<String> = view.rows.iter().map(|r| r.account.id.clone()).collect();
                view.open.extend(ids);
                drop(view);
                self.apply_tree();
            }
            "statement" => self.show(crate::screen::Screen::Statement),
            "installments" => self.show(crate::screen::Screen::Installments),
            "evolution" => self.show(crate::screen::Screen::Evolution),
            "net-worth" => self.show(crate::screen::Screen::NetWorth),
            "projects" | "project-new" | "project-edit" | "group-new" | "item-new"
            | "item-edit" | "project-delete" | "item-delete" => {
                self.show(crate::screen::Screen::Projects)
            }
            "evolution-drill" | "net-worth-drill" => {
                self.show(if step == "evolution-drill" {
                    crate::screen::Screen::Evolution
                } else {
                    crate::screen::Screen::NetWorth
                });
            }
            step if step.starts_with("entry-new") => self.new_entry_snapshot(step),
            "entry" | "entry-delete" | "entry-edit" | "entry-reverse" | "entry-long" | "link"
            | "link-none" => {
                let delete = step == "entry-delete";
                let mode = match step {
                    "entry-edit" => crate::entry::Mode::Edit,
                    "entry-reverse" => crate::entry::Mode::Reverse,
                    _ => crate::entry::Mode::View,
                };
                self.show(crate::screen::Screen::Statement);
                self.move_period(-1);
                let long = step == "entry-long";
                self.background(
                    move |api| {
                        if long {
                            return Ok(Some("54e8a3ae-3999-49ed-be6d-037bc89b9b67".to_owned()));
                        }
                        // `DRACMA_SNAPSHOT_ENTRY=<id>`: abre esse lançamento em vez do primeiro do extrato.
                        if let Ok(id) = std::env::var("DRACMA_SNAPSHOT_ENTRY") {
                            return Ok(Some(id));
                        }
                        api.statement("/extrato", "202611")
                            .map(|v| v.ledger.and_then(|l| l.lines.first().map(|x| x.id.clone())))
                    },
                    move |shell, result| {
                        if let Ok(Some(id)) = result {
                            if delete {
                                shell.open_entry_deletion(&id);
                            } else {
                                shell.show_entry(&id, mode, None);
                            }
                        }
                    },
                );
            }
            "statement-only" => {
                self.show(crate::screen::Screen::Statement);
                self.move_period(-1);
                let me = self.me.clone();
                gtk::after(700, move || {
                    if let Some(shell) = me.upgrade() {
                        let id = shell.statement.borrow().first_id();
                        if let Some(id) = id {
                            shell.statement_only_pub(&id);
                        }
                    }
                });
            }
            "statement-prev" => {
                self.show(crate::screen::Screen::Statement);
                self.move_period(-1);
            }
            "settings" => self.show(crate::screen::Screen::Settings),
            "settings-toast" => {
                self.settings_tab.set(crate::settings::SettingsTab::Toast);
                self.show(crate::screen::Screen::Settings);
            }
            "toast" => {
                self.toast(Level::Info, "Conta \"Itaú\" criada.");
                self.toast(Level::Warning, "O item não existe mais.");
                self.toast(Level::Error, "502 Bad Gateway");
            }
            "errors" => {
                let errors = HashMap::from([
                    ("name".to_owned(), "Obrigatório.".to_owned()),
                    ("parent".to_owned(), "Obrigatório.".to_owned()),
                ]);
                let (content, focus) = self.form_content(
                    "Nova conta".to_owned(),
                    "/contas".to_owned(),
                    Form::default(),
                    &HashMap::new(),
                    &errors,
                );
                self.replace_dialog(content, Some(focus));
            }
            "new" => self.open_form(
                "/contas/novo".to_owned(),
                "/contas".to_owned(),
                "Nova conta".to_owned(),
            ),
            "edit" => {
                if let Some(id) = first(&|a| a.editable) {
                    self.open_form(
                        format!("/contas/{id}/editar"),
                        format!("/contas/{id}/editar"),
                        "Editar conta".to_owned(),
                    );
                }
            }
            "delete" => {
                if let Some(id) = first(&|a| a.editable && a.group) {
                    self.open_deletion(&id);
                }
            }
            other => {
                if let Some(text) = other.strip_prefix("filter:") {
                    self.accounts.borrow_mut().filter = text.to_owned();
                    self.apply_tree();
                }
            }
        }
    }
}
