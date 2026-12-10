//! A tela Projetos (`/projetos`): a lista de projetos (soltos e em grupos) e, do projeto escolhido, os totais por grupo de despesa
//! e os itens, com as janelas de novo/edição/exclusão de projeto, grupo e item (`projects.js` da web).
//!
//! O servidor decide o projeto mostrado: pedir `/projetos` (ou o de um que saiu) devolve o primeiro, e o endereço devolvido
//! substitui o pedido. Valores em dinheiro já vêm formatados (`1.234,56`).

use crate::client::projects::*;
use crate::client::{ApiError, Level, WriteError};
use crate::shell::{Shell, action};
use crate::ui;
use crate::ui::SLOT;
use crate::views::accounts::{buttons, field, general_error, value};
use br_commons::gui::gtk::{Align, Widget};
use br_commons::{debug, warn};
use std::collections::HashMap;
use std::rc::Rc;

/// Largura da lista de projetos, em px.
const LIST_WIDTH: i32 = 300;
/// Larguras das colunas de valor e da categoria dos itens, em px.
const W_VALUE: i32 = 120;
const W_CATEGORY: i32 = 220;
/// Largura da barra de andamento, em px.
const W_BAR: i32 = 200;

/// Qual formulário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Project,
    Group,
    Item,
}

/// Um valor alinhado à direita numa coluna de largura fixa.
fn end_cell(text: &str, width: i32) -> Widget {
    Widget::label(text)
        .halign(Align::End)
        .min_width(crate::shell::scale(width))
        .expand(false, false)
}

/// A barra de andamento: o quanto do previsto foi usado, vermelha quando passou.
fn progress(width: &str, over: bool) -> Widget {
    let percent: i32 = width.parse().unwrap_or(0).clamp(0, 100);
    let track = Widget::hbox(0)
        .class("dr-bar-track")
        .min_width(crate::shell::scale(W_BAR))
        .valign(Align::Center)
        .halign(Align::Start);
    let fill = Widget::label("")
        .class("dr-bar-fill")
        .min_width(crate::shell::scale(W_BAR) * percent / 100);
    track.append(if over {
        fill.class("dr-bar-over")
    } else {
        fill
    });
    track
}

/// A cor do sinal do saldo (`neg`, `pos`, ou nenhuma).
fn tone(sign: &str) -> &'static str {
    match sign {
        "neg" => "dr-neg",
        "pos" => "dr-pos",
        _ => "dr-plain-amount",
    }
}

impl Shell {
    /// Entrada na tela e F5: lê o projeto que estava aberto (ou o primeiro).
    pub(crate) fn load_projects(&self) {
        let address = self.projects_address.borrow().clone();
        self.fetch_projects(&address, true);
    }

    /// Lê `address` e desenha; `clear` limpa o corpo antes (entrada na tela), senão só troca ao chegar.
    fn fetch_projects(&self, address: &str, clear: bool) {
        self.actions.clear();
        self.plain_head();
        self.title.set_text(crate::screen::Screen::Projects.label());
        self.projects_header();
        if clear {
            self.body.clear();
            self.body
                .append(Widget::label("Carregando…").class("dr-muted"));
        }
        let generation = self.generation.get();
        let path = if address.is_empty() {
            "/projetos".to_owned()
        } else {
            address.to_owned()
        };
        self.background(
            move |api| api.get(&path).map(|tree| page_of(&tree)),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(page) => {
                        // O grupo do projeto mostrado abre sozinho e os outros se recolhem.
                        let mut open = shell.projects_open.borrow_mut();
                        open.clear();
                        open.extend(
                            page.groups
                                .iter()
                                .filter(|group| group.open)
                                .map(|group| group.id.clone()),
                        );
                        drop(open);
                        shell.draw_projects(&page);
                    }
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.body.clear();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    /// Os botões do cabeçalho: "Novo projeto" e "Novo grupo".
    fn projects_header(&self) {
        self.actions.append(
            action(&self.me, "Novo grupo", |shell| {
                shell.open_project_form(
                    Kind::Group,
                    "/projetos/grupos/novo".to_owned(),
                    "/projetos/grupos".to_owned(),
                    "Novo grupo".to_owned(),
                );
            })
            .class("dr-secondary")
            .valign(Align::Center),
        );
        self.actions.append(
            action(&self.me, "Novo projeto", |shell| {
                shell.open_project_form(
                    Kind::Project,
                    "/projetos/novo".to_owned(),
                    "/projetos".to_owned(),
                    "Novo projeto".to_owned(),
                );
            })
            .class("dr-primary")
            .valign(Align::Center),
        );
    }

    /// Lista à esquerda, projeto à direita.
    fn draw_projects(&self, page: &Page) {
        self.body.clear();
        self.scroller.set_vertical_scroll(false);
        *self.projects_address.borrow_mut() = page.address.clone();
        *self.projects_page.borrow_mut() = Some(page.clone());

        let root = Widget::hbox(16).expand(true, true);
        let list = Widget::vbox(4).class("dr-card").class("dr-plain");
        list.append(
            Widget::label("Projetos")
                .class("dr-muted")
                .class("dr-small")
                .left(),
        );
        if page.ungrouped.is_empty() && page.groups.is_empty() {
            list.append(Widget::label("Nenhum projeto.").class("dr-muted").left());
        }
        for member in &page.ungrouped {
            list.append(self.member_row(member));
        }
        for group in &page.groups {
            let open = self.projects_open.borrow().contains(&group.id);
            list.append(self.group_row(group, open));
            if open {
                for member in &group.members {
                    list.append(self.member_row(member));
                }
            }
        }
        root.append(
            Widget::scrolled_bar(list)
                .min_width(crate::shell::scale(LIST_WIDTH))
                .expand(false, true),
        );
        match &page.panel {
            Some(panel) => root.append(self.panel_view(panel)),
            None => root.append(
                Widget::label("Crie um projeto para começar.")
                    .class("dr-muted")
                    .expand(true, false),
            ),
        }
        self.body.append(root);
        self.snapshot_projects(page);
    }

    /// O cabeçalho de um grupo: nome, editar e excluir.
    fn group_row(&self, group: &Group, open: bool) -> Widget {
        let row = Widget::hbox(2).class("dr-account");
        let toggled = group.id.clone();
        let name_label =
            Widget::label(&format!("{}  {}", if open { "▾" } else { "▸" }, group.name))
                .class("dr-group")
                .left()
                .expand(true, false);
        row.append(
            Widget::button_with(name_label, {
                let me = self.me.clone();
                move || {
                    if let Some(shell) = me.upgrade() {
                        shell.toggle_project_group(&toggled);
                    }
                }
            })
            .flat()
            .class("dr-account-name")
            .expand(true, false)
            .tooltip("Abrir ou fechar o grupo"),
        );
        let id = group.id.clone();
        let name = group.name.clone();
        row.append(ui::edit_button(
            &format!("Editar {name}"),
            ui::on_shell(&self.me, {
                let id = id.clone();
                let name = name.clone();
                move |shell| {
                    shell.open_project_form(
                        Kind::Group,
                        format!("/projetos/grupos/{id}/editar"),
                        format!("/projetos/grupos/{id}/editar"),
                        format!("Editar {name}"),
                    );
                }
            }),
        ));
        row.append(ui::trash_button(
            &format!("Excluir {name}"),
            ui::on_shell(&self.me, {
                let name = name.clone();
                move |shell| {
                    shell.open_project_deletion(
                        format!("/projetos/grupos/{id}/excluir"),
                        "Excluir grupo".to_owned(),
                        name.clone(),
                    );
                }
            }),
        ));
        row
    }

    /// Abre (recolhendo os outros) ou fecha um grupo da lista e a desenha de novo, sem ir ao servidor.
    fn toggle_project_group(&self, id: &str) {
        {
            let mut open = self.projects_open.borrow_mut();
            // Sanfona: abrir um grupo recolhe os outros.
            if !open.remove(id) {
                open.clear();
                open.insert(id.to_owned());
            }
        }
        let page = self.projects_page.borrow().clone();
        if let Some(page) = page {
            self.draw_projects(&page);
        }
    }

    /// Um projeto da lista: o nome e o previsto; clicar o mostra.
    fn member_row(&self, member: &Member) -> Widget {
        let line = Widget::hbox(8);
        line.append(
            Widget::label(&member.name)
                .left()
                .expand(true, false)
                .tooltip(&member.title),
        );
        line.append(
            Widget::label(&member.expected)
                .class("dr-muted")
                .class("dr-small"),
        );
        let href = member.href.clone();
        let mut button = Widget::button_with(line, {
            let me = self.me.clone();
            move || {
                if let Some(shell) = me.upgrade() {
                    *shell.projects_address.borrow_mut() = href.clone();
                    shell.fetch_projects(&href, false);
                }
            }
        })
        .flat()
        .class("dr-account-name");
        if member.current {
            button = button.class("dr-selected");
        }
        button
    }

    /// O projeto: título com as ações, totais e itens.
    fn panel_view(&self, panel: &Panel) -> Widget {
        let column = Widget::vbox(12).expand(true, true);
        let head = Widget::hbox(6);
        head.append(
            Widget::label(&panel.name)
                .class("dr-dialog-title")
                .left()
                .expand(true, false),
        );
        let id = panel.id.clone();
        let name = panel.name.clone();
        head.append(ui::edit_button(
            &format!("Editar {name}"),
            ui::on_shell(&self.me, {
                let id = id.clone();
                let name = name.clone();
                move |shell| {
                    shell.open_project_form(
                        Kind::Project,
                        format!("/projetos/{id}/editar"),
                        format!("/projetos/{id}/editar"),
                        format!("Editar {name}"),
                    );
                }
            }),
        ));
        head.append(ui::trash_button(
            &format!("Excluir {name}"),
            ui::on_shell(&self.me, {
                let name = name.clone();
                move |shell| {
                    shell.open_project_deletion(
                        format!("/projetos/{id}/excluir"),
                        "Excluir projeto".to_owned(),
                        name.clone(),
                    );
                }
            }),
        ));
        column.append(head);

        let inner = Widget::vbox(12);
        if let Some((groups, total)) = &panel.totals {
            inner.append(Self::totals_view(groups, total));
        }
        inner.append(self.items_view(panel));
        column.append(Widget::scrolled_bar(inner).expand(true, true));
        column
    }

    /// Previsto, usado e saldo por grupo de despesa, e o total.
    fn totals_view(groups: &[Total], total: &Total) -> Widget {
        let card = Widget::vbox(0)
            .class("dr-card")
            .class("dr-plain")
            .class("dr-lines");
        card.append(
            Widget::label("Por grupo de despesa")
                .class("dr-field-label")
                .left(),
        );
        let head = Widget::hbox(8).class("dr-line-head");
        head.append(Widget::label("GRUPO").left().expand(true, false));
        for label in ["PREVISTO", "CONSUMIDO", "SALDO"] {
            head.append(end_cell(label, W_VALUE));
        }
        head.append(
            Widget::label("ANDAMENTO")
                .left()
                .min_width(crate::shell::scale(W_BAR)),
        );
        card.append(head);
        for row in groups.iter().chain(std::iter::once(total)) {
            let line = Widget::hbox(8).class("dr-rrow");
            line.append(Widget::label(&row.label).left().expand(true, false));
            line.append(end_cell(&row.expected, W_VALUE));
            let used = end_cell(&row.used, W_VALUE);
            line.append(if row.over { used.class("dr-neg") } else { used });
            line.append(end_cell(&row.balance, W_VALUE).class(tone(&row.sign)));
            line.append(progress(&row.width, row.over));
            card.append(line);
        }
        card
    }

    /// Os itens do projeto, com editar e excluir por linha, e o total.
    fn items_view(&self, panel: &Panel) -> Widget {
        let card = Widget::vbox(0)
            .class("dr-card")
            .class("dr-plain")
            .class("dr-lines");
        let title = Widget::hbox(8);
        title.append(
            Widget::label(&panel.count)
                .class("dr-field-label")
                .left()
                .expand(true, false),
        );
        let project = panel.id.clone();
        title.append(
            action(&self.me, "Novo item", move |shell| {
                shell.open_project_form(
                    Kind::Item,
                    format!("/projetos/{project}/itens/novo"),
                    format!("/projetos/{project}/itens"),
                    "Novo item".to_owned(),
                );
            })
            .class("dr-primary"),
        );
        card.append(title);
        if panel.items.is_empty() {
            card.append(Widget::label("Nenhum item.").class("dr-muted").left());
            return card;
        }
        let head = Widget::hbox(8).class("dr-line-head");
        head.append(
            Widget::label("CATEGORIA")
                .left()
                .min_width(crate::shell::scale(W_CATEGORY)),
        );
        head.append(Widget::label("DESCRIÇÃO").left().expand(true, false));
        head.append(end_cell("ESPERADO", W_VALUE));
        head.append(end_cell("UTILIZADO", W_VALUE));
        head.append(Widget::label("").min_width(crate::shell::scale(SLOT * 2 + 4)));
        card.append(head);
        for item in &panel.items {
            let line = Widget::hbox(8).class("dr-rrow");
            line.append(
                Widget::label(&item.category)
                    .left()
                    .class("dr-muted")
                    .min_width(crate::shell::scale(W_CATEGORY)),
            );
            line.append(
                Widget::label(&item.description)
                    .left()
                    .wrap()
                    .expand(true, false),
            );
            line.append(end_cell(&item.expected, W_VALUE));
            let used = end_cell(&item.used, W_VALUE);
            line.append(if item.none {
                used.class("dr-muted")
            } else {
                used
            });
            let actions = Widget::hbox(2).min_width(crate::shell::scale(SLOT * 2 + 4));
            let (project, id) = (panel.id.clone(), item.id.clone());
            let name = item.description.clone();
            actions.append(ui::edit_button(
                &format!("Editar {name}"),
                ui::on_shell(&self.me, {
                    let (project, id, name) = (project.clone(), id.clone(), name.clone());
                    move |shell| {
                        shell.open_project_form(
                            Kind::Item,
                            format!("/projetos/{project}/itens/{id}/editar"),
                            format!("/projetos/{project}/itens/{id}/editar"),
                            format!("Editar {name}"),
                        );
                    }
                }),
            ));
            actions.append(ui::trash_button(
                &format!("Excluir {name}"),
                ui::on_shell(&self.me, {
                    let name = name.clone();
                    move |shell| {
                        shell.open_project_deletion(
                            format!("/projetos/{project}/itens/{id}/excluir"),
                            "Excluir item".to_owned(),
                            name.clone(),
                        );
                    }
                }),
            ));
            line.append(actions);
            card.append(line);
        }
        let foot = Widget::hbox(8).class("dr-rrow").class("dr-report-total");
        foot.append(Widget::label("TOTAL").left().expand(true, false));
        foot.append(end_cell(&panel.expected, W_VALUE));
        foot.append(end_cell(&panel.used, W_VALUE));
        foot.append(Widget::label("").min_width(crate::shell::scale(SLOT * 2 + 4)));
        card.append(foot);
        card
    }

    /// Abre a janela de formulário com o que o servidor devolve em `get_path`.
    fn open_project_form(&self, kind: Kind, get_path: String, post_path: String, heading: String) {
        self.background(
            move |api| api.get(&get_path).map(|tree| form_of(&tree)),
            move |shell, result| match result {
                Ok(form) => {
                    let values = form.values.clone();
                    shell.show_project_form(
                        kind,
                        &heading,
                        &post_path,
                        &Rc::new(form),
                        &values,
                        &HashMap::new(),
                    );
                }
                Err(error) => shell.project_open_failed(&error),
            },
        );
    }

    /// Um formulário que não abriu: "não existe mais" avisa e lê de novo; o resto vira aviso de erro.
    fn project_open_failed(&self, error: &ApiError) {
        if let ApiError::Gone(text) = error {
            self.toast(Level::Warning, text);
            *self.projects_address.borrow_mut() = String::new();
            self.load_projects();
        } else {
            warn!("falha ao abrir a janela: {error}");
            self.toast(Level::Error, &error.to_string());
        }
    }

    /// Monta a janela do formulário (nome; grupo; ou descrição, categoria e previsto) com `values` e as recusas `errors`.
    fn show_project_form(
        &self,
        kind: Kind,
        heading: &str,
        post_path: &str,
        form: &Rc<ProjectForm>,
        values: &HashMap<String, String>,
        errors: &HashMap<String, String>,
    ) {
        let card = Widget::vbox(14).min_width(crate::shell::scale(480));
        card.append(Widget::label(heading).class("dr-dialog-title"));
        general_error(card, errors);

        let first_name = if kind == Kind::Item {
            "description"
        } else {
            "name"
        };
        let text = Widget::entry("").expand(true, false);
        text.set_entry_text(value(values, first_name));
        card.append(field(
            if kind == Kind::Item {
                "Descrição"
            } else {
                "Nome"
            },
            text,
            errors.get(first_name),
        ));

        let pick = match kind {
            Kind::Project => {
                let dropdown = ui::dropdown(&form.options, value(values, "group"));
                card.append(field("Grupo", dropdown, errors.get("group")));
                Some(dropdown)
            }
            Kind::Item => {
                let dropdown = ui::choose_dropdown(&form.options, value(values, "account"));
                card.append(field("Categoria", dropdown, errors.get("account")));
                Some(dropdown)
            }
            Kind::Group => None,
        };
        let expected = (kind == Kind::Item).then(|| {
            let entry = Widget::entry("0,00").expand(true, false);
            entry.set_entry_text(value(values, "expected"));
            card.append(field("Previsto", entry, errors.get("expected")));
            entry
        });

        let collect: Rc<dyn Fn() -> Vec<(String, String)>> = {
            let form = Rc::clone(form);
            Rc::new(move || {
                let mut fields = vec![(first_name.to_owned(), text.entry_text())];
                match (kind, pick) {
                    (Kind::Project, Some(dropdown)) => fields.push((
                        "group".to_owned(),
                        dropdown
                            .selected()
                            .and_then(|position| form.options.get(position))
                            .map(|option| option.value.clone())
                            .unwrap_or_default(),
                    )),
                    (Kind::Item, Some(dropdown)) => {
                        fields.push(("account".to_owned(), ui::chosen(dropdown, &form.options)));
                    }
                    _ => {}
                }
                if let Some(entry) = expected {
                    fields.push(("expected".to_owned(), entry.entry_text()));
                }
                fields
            })
        };

        if kind == Kind::Item && !form.entries.is_empty() {
            card.append(self.linked_view(form, post_path, &collect, heading));
        }

        let save: Rc<dyn Fn()> = {
            let (me, collect) = (self.me.clone(), Rc::clone(&collect));
            let (form, heading, post_path) =
                (Rc::clone(form), heading.to_owned(), post_path.to_owned());
            Rc::new(move || {
                if let Some(shell) = me.upgrade() {
                    shell.save_project_form(kind, &heading, &post_path, &form, collect());
                }
            })
        };
        let on_enter = Rc::clone(&save);
        text.on_activate(move || on_enter());
        card.append(buttons(
            self,
            Widget::button("Salvar", move || save()).class("dr-primary"),
        ));
        self.replace_dialog(card, Some(text));
    }

    /// Os lançamentos do item, cada um com "Desvincular" (tira o lançamento do item e do projeto).
    fn linked_view(
        &self,
        form: &Rc<ProjectForm>,
        post_path: &str,
        collect: &Rc<dyn Fn() -> Vec<(String, String)>>,
        heading: &str,
    ) -> Widget {
        let list = Widget::vbox(2);
        list.append(
            Widget::label("Lançamentos do item")
                .class("dr-field-label")
                .left(),
        );
        for entry in &form.entries {
            let line = Widget::hbox(8);
            line.append(
                Widget::label(&entry.day)
                    .class("dr-muted")
                    .min_width(crate::shell::scale(100)),
            );
            line.append(Widget::label(&entry.description).left().expand(true, false));
            line.append(Widget::label(&entry.amount));
            let (me, collect, form) = (self.me.clone(), Rc::clone(collect), Rc::clone(form));
            let (post_path, heading, id) =
                (post_path.to_owned(), heading.to_owned(), entry.id.clone());
            line.append(
                Widget::button("Desvincular", move || {
                    if let Some(shell) = me.upgrade() {
                        shell.unlink(&form, &post_path, &heading, &id, collect());
                    }
                })
                .class("dr-secondary"),
            );
            list.append(line);
        }
        list
    }

    /// Desvincula um lançamento do item; a janela volta com o que sobrou e o digitado, e a tela atrás se atualiza.
    fn unlink(
        &self,
        form: &Rc<ProjectForm>,
        post_path: &str,
        heading: &str,
        entry: &str,
        typed: Vec<(String, String)>,
    ) {
        let path = format!("{post_path}/desvincular/{entry}");
        let (form, post_path, heading) = (
            form.as_ref().clone(),
            post_path.to_owned(),
            heading.to_owned(),
        );
        self.background(
            move |api| {
                api.post_data(&path)
                    .map(|tree| linked_of(Some(&tree), "entries"))
            },
            move |shell, result| match result {
                Ok(entries) => {
                    let values: HashMap<String, String> = typed.into_iter().collect();
                    let form = Rc::new(ProjectForm { entries, ..form });
                    shell.show_project_form(
                        Kind::Item,
                        &heading,
                        &post_path,
                        &form,
                        &values,
                        &HashMap::new(),
                    );
                    shell.refresh_projects();
                }
                Err(error) => shell.project_open_failed(&error),
            },
        );
    }

    /// Lê de novo o projeto mostrado, sem limpar o corpo (a janela aberta fica).
    fn refresh_projects(&self) {
        let address = self.projects_address.borrow().clone();
        self.fetch_projects(&address, false);
    }

    /// Envia o formulário; recusado, a janela volta com os erros ao lado dos campos e o que foi digitado.
    fn save_project_form(
        &self,
        kind: Kind,
        heading: &str,
        post_path: &str,
        form: &Rc<ProjectForm>,
        fields: Vec<(String, String)>,
    ) {
        if self.busy.replace(true) {
            return;
        }
        let (sent, path) = (fields.clone(), post_path.to_owned());
        let (form, heading, post_path) =
            (Rc::clone(form), heading.to_owned(), post_path.to_owned());
        let form = form.as_ref().clone();
        self.background(
            move |api| {
                let fields: Vec<(&str, &str)> =
                    sent.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                api.post(&path, &fields)
            },
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.close_dialog();
                        shell.toast(written.notice.level, &written.notice.text);
                        shell.follow_notice(&written);
                    }
                    Err(WriteError::Refused(errors)) => {
                        let values: HashMap<String, String> = fields.into_iter().collect();
                        shell.show_project_form(
                            kind,
                            &heading,
                            &post_path,
                            &Rc::new(form),
                            &values,
                            &errors,
                        );
                    }
                    Err(WriteError::Failed(error)) => {
                        shell.close_dialog();
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
    }

    /// Depois de gravar: um projeto novo ou editado abre na tela dele (o aviso traz o endereço); o resto lê de novo.
    fn follow_notice(&self, written: &crate::client::Written) {
        if let Some(address) = written
            .changed
            .as_deref()
            .filter(|address| address.starts_with("/projetos/"))
        {
            *self.projects_address.borrow_mut() = address.to_owned();
        }
        self.load_projects();
    }

    /// Abre a confirmação de exclusão do que `get_path` descreve (projeto, grupo ou item).
    fn open_project_deletion(&self, path: String, heading: String, name: String) {
        let get = path.clone();
        self.background(
            move |api| api.get(&get).map(|tree| confirmation_of(&tree)),
            move |shell, result| match result {
                Ok(texts) => {
                    shell.show_project_deletion(&path, &heading, &name, &texts, &HashMap::new())
                }
                Err(error) => shell.project_open_failed(&error),
            },
        );
    }

    fn show_project_deletion(
        &self,
        path: &str,
        heading: &str,
        name: &str,
        texts: &[String],
        errors: &HashMap<String, String>,
    ) {
        let card = Widget::vbox(12).min_width(crate::shell::scale(460));
        card.append(Widget::label(heading).class("dr-dialog-title"));
        general_error(card, errors);
        if texts.is_empty() {
            card.append(Widget::label(&format!("\"{name}\" será excluído.")).wrap());
        }
        for text in texts {
            card.append(Widget::label(text).wrap().left());
        }
        let (me, path_owned) = (self.me.clone(), path.to_owned());
        let (heading_owned, name_owned, texts_owned) =
            (heading.to_owned(), name.to_owned(), texts.to_vec());
        let main = Widget::button("Excluir", move || {
            if let Some(shell) = me.upgrade() {
                shell.delete_project_thing(&path_owned, &heading_owned, &name_owned, &texts_owned);
            }
        })
        .class("dr-primary")
        .class("dr-danger");
        card.append(buttons(self, main));
        self.replace_dialog(card, None);
        self.cancel_on_escape();
    }

    fn delete_project_thing(&self, path: &str, heading: &str, name: &str, texts: &[String]) {
        if self.busy.replace(true) {
            return;
        }
        let sent = path.to_owned();
        let (path, heading, name, texts) = (
            path.to_owned(),
            heading.to_owned(),
            name.to_owned(),
            texts.to_vec(),
        );
        self.background(
            move |api| api.post(&sent, &[]),
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.close_dialog();
                        shell.toast(written.notice.level, &written.notice.text);
                        // O projeto excluído era o mostrado: o servidor devolve o primeiro que sobrou.
                        if !path.contains("/itens/") {
                            *shell.projects_address.borrow_mut() = String::new();
                        }
                        shell.load_projects();
                    }
                    Err(WriteError::Refused(errors)) => {
                        shell.show_project_deletion(&path, &heading, &name, &texts, &errors);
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

    /// Conferência visual (`DRACMA_SNAPSHOT_STEP`): `project-new`, `project-edit`, `group-new`, `item-new`, `item-edit`,
    /// `project-delete`, `item-delete`; abre a janela na primeira vez que a tela é desenhada.
    fn snapshot_projects(&self, page: &Page) {
        let Ok(step) = std::env::var("DRACMA_SNAPSHOT_STEP") else {
            return;
        };
        if self.projects_snapshot.replace(true)
            || !step.starts_with("project")
                && !step.starts_with("item")
                && !step.starts_with("group")
        {
            return;
        }
        let Some(panel) = &page.panel else { return };
        let id = panel.id.clone();
        let name = panel.name.clone();
        let item = panel
            .items
            .first()
            .map(|item| (item.id.clone(), item.description.clone()));
        match (step.as_str(), item) {
            ("project-new", _) => self.open_project_form(
                Kind::Project,
                "/projetos/novo".into(),
                "/projetos".into(),
                "Novo projeto".into(),
            ),
            ("project-edit", _) => self.open_project_form(
                Kind::Project,
                format!("/projetos/{id}/editar"),
                format!("/projetos/{id}/editar"),
                format!("Editar {name}"),
            ),
            ("group-new", _) => self.open_project_form(
                Kind::Group,
                "/projetos/grupos/novo".into(),
                "/projetos/grupos".into(),
                "Novo grupo".into(),
            ),
            ("item-new", _) => self.open_project_form(
                Kind::Item,
                format!("/projetos/{id}/itens/novo"),
                format!("/projetos/{id}/itens"),
                "Novo item".into(),
            ),
            ("item-edit", Some((item, description))) => self.open_project_form(
                Kind::Item,
                format!("/projetos/{id}/itens/{item}/editar"),
                format!("/projetos/{id}/itens/{item}/editar"),
                format!("Editar {description}"),
            ),
            ("project-delete", _) => self.open_project_deletion(
                format!("/projetos/{id}/excluir"),
                "Excluir projeto".into(),
                name,
            ),
            ("item-delete", Some((item, description))) => {
                self.open_project_deletion(
                    format!("/projetos/{id}/itens/{item}/excluir"),
                    "Excluir item".into(),
                    description,
                );
            }
            _ => {}
        }
    }
}
