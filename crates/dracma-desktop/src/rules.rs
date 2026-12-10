//! As regras de categoria (`/importacao/regras`), a segunda aba da Importação (`rules.js` da web): uma regra é sempre "o nome
//! começa com", e a linha importada cujo nome começa com o prefixo dela recebe a sua categoria.
//!
//! Acima, a categoria e o prefixo a incluir (ou da regra em alteração); abaixo, à esquerda, as categorias que têm regras e, à
//! direita, os prefixos da escolhida, cada um com editar e excluir; excluir um, ou todos da categoria, pede confirmação em
//! janela. A mesma lista abre em janela sobre a revisão (o ícone de regra da linha): a regra nova, criada ali, vale para a linha.

use crate::accounts::{chosen, dropdown_of, field, general_error};
use crate::api::{ApiError, Level, Opt, WriteError, options_of, text_of};
use crate::importing::prefix_of;
use crate::shell::{Shell, action, scale};
use crate::ui::SLOT;
use br_commons::font_awesome::solid;
use br_commons::gui::gtk::{Align, Widget};
use br_commons::serializer::Node;
use br_commons::warn;
use std::collections::HashMap;
use std::rc::Rc;

/// Altura das duas listas da aba (cerca de 15 linhas) e da lista da janela, em px.
const LIST_HEIGHT: i32 = 420;
const WINDOW_LIST_HEIGHT: i32 = 300;
/// Largura da coluna das categorias e da janela de regras, em px.
const W_LEFT: i32 = 380;
const W_WINDOW: i32 = 760;

/// Uma regra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Identificador.
    pub id: String,
    /// O início do nome.
    pub prefix: String,
    /// O id da categoria.
    pub category: String,
    /// O caminho da categoria.
    pub path: String,
    /// Quantas vezes foi usada.
    pub uses: String,
}

/// As regras, por prefixo, e as categorias que uma regra pode dar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RulesPage {
    /// As regras.
    pub rules: Vec<Rule>,
    /// As categorias (id e caminho).
    pub categories: Vec<Opt>,
}

impl RulesPage {
    /// Quantas regras a categoria `id` tem.
    fn count(&self, id: &str) -> usize {
        self.rules.iter().filter(|rule| rule.category == id).count()
    }
}

/// O estado da aba: a categoria escolhida e a regra em alteração.
#[derive(Debug, Default)]
pub struct RulesUi {
    chosen: String,
    editing: Option<Rule>,
}

/// O que a janela de regras sobre a revisão mostra no lugar do formulário.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Mode {
    /// A regra nova, a partir da linha.
    New,
    /// A alteração de uma regra.
    Edit(Rule),
    /// A exclusão de uma regra.
    Delete(Rule),
}

/// Lê a resposta de `GET /api/importacao/regras`.
#[must_use]
pub fn rules_of(tree: &Node) -> RulesPage {
    RulesPage {
        rules: tree
            .get("rules")
            .and_then(Node::as_list)
            .unwrap_or_default()
            .iter()
            .map(|rule| Rule {
                id: text_of(Some(rule), "id"),
                prefix: text_of(Some(rule), "prefix"),
                category: text_of(Some(rule), "category"),
                path: text_of(Some(rule), "path"),
                uses: text_of(Some(rule), "uses"),
            })
            .collect(),
        categories: options_of(Some(tree), "categories"),
    }
}

/// As regras de uma categoria, por prefixo, sem distinguir caixa.
fn rules_in<'a>(page: &'a RulesPage, category: &str) -> Vec<&'a Rule> {
    let mut rules: Vec<&Rule> = page
        .rules
        .iter()
        .filter(|rule| rule.category == category)
        .collect();
    rules.sort_by_key(|rule| rule.prefix.to_lowercase());
    rules
}

fn icon(
    shell: &Shell,
    glyph: &str,
    tip: &str,
    kind: &str,
    run: impl Fn(&Shell) + 'static,
) -> Widget {
    action(&shell.me, glyph, run)
        .class("dr-icon")
        .class(kind)
        .tooltip(tip)
}

impl Shell {
    /// A aba das regras: lê as regras e desenha.
    pub(crate) fn load_rules(&self) {
        self.import_tabs();
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let generation = self.generation.get();
        self.background(
            |api| api.get("/importacao/regras").map(|tree| rules_of(&tree)),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(page) => shell.draw_rules(&Rc::new(page), "", None, &HashMap::new()),
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.import_tabs();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    /// Desenha a aba: o formulário (com o prefixo `prefix` e a categoria `category`, se dados) e as duas listas.
    fn draw_rules(
        &self,
        page: &Rc<RulesPage>,
        prefix: &str,
        category: Option<&str>,
        errors: &HashMap<String, String>,
    ) {
        self.import_tabs();
        let (chosen_id, editing) = {
            let ui = self.import.borrow();
            (ui.rules.chosen.clone(), ui.rules.editing.clone())
        };
        let card = Widget::vbox(12).class("dr-card");
        card.append(
            Widget::label("Regras de categoria")
                .class("dr-field-label")
                .left(),
        );
        card.append(
            Widget::label(
                "Um lançamento cujo nome começa com o texto da regra recebe a categoria dela na importação, antes da sugestão da IA. Com duas \
                 regras que servem, vale a mais longa.",
            )
            .class("dr-muted")
            .left()
            .wrap(),
        );
        general_error(card, errors);

        // O formulário: a categoria à esquerda, o prefixo e os botões à direita.
        let top = Widget::hbox(16);
        let wanted = category.map_or_else(
            || {
                editing
                    .as_ref()
                    .map_or_else(|| chosen_id.clone(), |rule| rule.category.clone())
            },
            str::to_owned,
        );
        let categories = dropdown_of(&page.categories, &wanted);
        let entry = Widget::entry("").expand(true, false);
        entry.set_entry_text(if prefix.is_empty() {
            editing.as_ref().map_or("", |rule| rule.prefix.as_str())
        } else {
            prefix
        });
        if editing.is_none() {
            // Escolher a categoria mostra os prefixos dela abaixo (não durante a alteração de uma regra).
            let (me, page) = (self.me.clone(), Rc::clone(page));
            categories.on_selected(move || {
                if let Some(shell) = me.upgrade() {
                    let value = chosen(categories, &page.categories);
                    let typed = entry.entry_text();
                    shell.import.borrow_mut().rules.chosen.clone_from(&value);
                    let page = Rc::clone(&page);
                    shell.later(move |shell| {
                        shell.draw_rules(&page, &typed, Some(&value), &HashMap::new());
                    });
                }
            });
        }
        top.append(
            field("Categoria", categories, errors.get("categoria")).min_width(scale(W_LEFT)),
        );
        let line = Widget::hbox(8);
        line.append(entry);
        if editing.is_some() {
            line.append(
                action(&self.me, "Cancelar", |shell| {
                    shell.import.borrow_mut().rules.editing = None;
                    shell.reload();
                })
                .class("dr-secondary"),
            );
        }
        let save: Rc<dyn Fn()> = {
            let (me, page, options) = (self.me.clone(), Rc::clone(page), page.categories.clone());
            Rc::new(move || {
                if let Some(shell) = me.upgrade() {
                    let category = chosen(categories, &options);
                    shell.save_rule(&page, &entry.entry_text(), &category);
                }
            })
        };
        let on_enter = Rc::clone(&save);
        entry.on_activate(move || on_enter());
        line.append(
            Widget::button(
                if editing.is_some() {
                    "Salvar alterações"
                } else {
                    "Incluir"
                },
                move || save(),
            )
            .class("dr-primary"),
        );
        top.append(field("Nome começa com", line, errors.get("prefixo")));
        card.append(top);

        // As duas listas: as categorias com regras e os prefixos da escolhida.
        let board = Widget::hbox(16).expand(true, false);
        let left = Widget::vbox(4).min_width(scale(W_LEFT));
        left.append(
            Widget::label("Categorias com regras")
                .class("dr-field-label")
                .left(),
        );
        let list = Widget::vbox(2);
        let with_rules: Vec<&Opt> = page
            .categories
            .iter()
            .filter(|option| page.count(&option.value) > 0)
            .collect();
        if with_rules.is_empty() {
            list.append(
                Widget::label("Nenhuma regra cadastrada.")
                    .class("dr-muted")
                    .left(),
            );
        }
        for option in with_rules {
            let value = option.value.clone();
            let label = Widget::label(&format!("{} ({})", option.label, page.count(&value)))
                .left()
                .expand(true, false);
            let page = Rc::clone(page);
            let mut button = Widget::button_with(label, {
                let me = self.me.clone();
                move || {
                    if let Some(shell) = me.upgrade() {
                        let mut ui = shell.import.borrow_mut();
                        ui.rules.chosen.clone_from(&value);
                        ui.rules.editing = None;
                        drop(ui);
                        shell.draw_rules(&page, "", None, &HashMap::new());
                    }
                }
            })
            .flat()
            .class("dr-account-name");
            if option.value == chosen_id {
                button = button.class("dr-selected");
            }
            list.append(button);
        }
        left.append(
            Widget::scrolled_bar(list)
                .class("dr-panel")
                .min_height(scale(LIST_HEIGHT)),
        );
        board.append(left);

        let right = Widget::vbox(4).expand(true, false);
        let branch = page
            .categories
            .iter()
            .find(|option| option.value == chosen_id);
        right.append(
            Widget::label(&branch.map_or_else(
                || "Prefixos".to_owned(),
                |branch| format!("Prefixos de {}", branch.label),
            ))
            .class("dr-field-label")
            .left(),
        );
        let prefixes = Widget::vbox(2);
        let rules = rules_in(page, &chosen_id);
        if rules.is_empty() {
            prefixes.append(
                Widget::label(if branch.is_some() {
                    "Nenhuma regra cadastrada."
                } else {
                    "Escolha uma categoria para ver seus prefixos."
                })
                .class("dr-muted")
                .left(),
            );
        }
        for rule in &rules {
            let row = Widget::hbox(12).class("dr-account");
            if editing
                .as_ref()
                .is_some_and(|editing| editing.id == rule.id)
            {
                let _ = row.class("dr-flash");
            }
            row.append(Widget::label(&rule.prefix).left().expand(true, false));
            row.append(
                Widget::label(&format!("{} uso(s)", rule.uses))
                    .class("dr-muted")
                    .class("dr-small"),
            );
            let actions = Widget::hbox(2).min_width(scale(SLOT * 2 + 4));
            let (edited, page_edit) = ((*rule).clone(), Rc::clone(page));
            actions.append(icon(
                self,
                solid::PENCIL.text(),
                &format!("Alterar a regra \"{}\"", rule.prefix),
                "dr-edit",
                move |shell| {
                    shell.import.borrow_mut().rules.editing = Some(edited.clone());
                    shell.draw_rules(&page_edit, "", None, &HashMap::new());
                },
            ));
            let gone = (*rule).clone();
            actions.append(
                icon(
                    self,
                    solid::TRASH_CAN.text(),
                    &format!("Excluir a regra \"{}\"", rule.prefix),
                    "dr-trash",
                    move |shell| {
                        shell.confirm_rule_deletion(
                            "Excluir regra",
                            &format!(
                                "Excluir a regra \"{}\" → {}? As próximas importações deixam de usá-la; os lançamentos já \
                                 gravados não mudam.",
                                gone.prefix, gone.path
                            ),
                            "Excluir",
                            format!("/importacao/regras/{}/excluir", gone.id),
                            false,
                        );
                    },
                )
                .class("dr-danger-icon"),
            );
            row.append(actions);
            prefixes.append(row);
        }
        right.append(
            Widget::scrolled_bar(prefixes)
                .class("dr-panel")
                .min_height(scale(LIST_HEIGHT)),
        );
        if let (Some(branch), false) = (branch, rules.is_empty()) {
            let (label, how, id) = (branch.label.clone(), rules.len(), branch.value.clone());
            right.append(
                action(&self.me, "Excluir todos", move |shell| {
                    shell.confirm_rule_deletion(
                        "Excluir todos os prefixos",
                        &format!(
                            "Excluir as {how} regra(s) de {label}? As próximas importações deixam de usá-las; os \
                             lançamentos já gravados não mudam."
                        ),
                        "Excluir todos",
                        format!("/importacao/regras/categoria/{id}/excluir"),
                        true,
                    );
                })
                .class("dr-primary")
                .class("dr-danger")
                .halign(Align::End),
            );
        }
        board.append(right);
        card.append(board);
        self.body.append(card);
    }

    /// Inclui (ou altera) a regra; recusada, a aba volta com os erros e o digitado.
    fn save_rule(&self, page: &Rc<RulesPage>, prefix: &str, category: &str) {
        if self.busy.replace(true) {
            return;
        }
        let editing = self.import.borrow().rules.editing.clone();
        let path = editing.as_ref().map_or_else(
            || "/importacao/regras".to_owned(),
            |rule| format!("/importacao/regras/{}", rule.id),
        );
        let (prefix, category, page) = (
            prefix.to_owned(),
            category.to_owned(),
            page.as_ref().clone(),
        );
        let sent = (prefix.clone(), category.clone());
        self.background(
            move |api| api.post(&path, &[("prefixo", &sent.0), ("categoria", &sent.1)]),
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.toast(written.notice.level, &written.notice.text);
                        let mut ui = shell.import.borrow_mut();
                        ui.rules.editing = None;
                        if !category.is_empty() {
                            ui.rules.chosen = category;
                        }
                        drop(ui);
                        if shell.screen.get() == crate::screen::Screen::Import {
                            shell.reload();
                        }
                    }
                    Err(WriteError::Refused(errors)) => {
                        shell.draw_rules(&Rc::new(page), &prefix, Some(&category), &errors);
                    }
                    Err(WriteError::Failed(error)) => {
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
    }

    /// A confirmação de exclusão em janela: o que ela afeta e o botão destrutivo; Esc cancela.
    fn confirm_rule_deletion(
        &self,
        heading: &str,
        text: &str,
        button: &str,
        path: String,
        all: bool,
    ) {
        let card = Widget::vbox(12).min_width(scale(460));
        card.append(Widget::label(heading).class("dr-dialog-title").left());
        card.append(Widget::label(text).wrap().left());
        let main = action(&self.me, button, move |shell| {
            shell.delete_rules(&path, all);
        })
        .class("dr-primary")
        .class("dr-danger");
        card.append(crate::accounts::buttons(self, main));
        self.replace_dialog(card, None);
        self.cancel_on_escape();
    }

    /// Exclui (uma regra, ou todas da categoria); a aba é lida de novo.
    fn delete_rules(&self, path: &str, all: bool) {
        if self.busy.replace(true) {
            return;
        }
        let path = path.to_owned();
        self.background(
            move |api| api.post(&path, &[]),
            move |shell, result| {
                shell.busy.set(false);
                shell.close_dialog();
                match result {
                    Ok(written) => {
                        shell.toast(written.notice.level, &written.notice.text);
                        let mut ui = shell.import.borrow_mut();
                        ui.rules.editing = None;
                        if all {
                            ui.rules.chosen.clear();
                        }
                        drop(ui);
                        if shell.screen.get() == crate::screen::Screen::Import {
                            shell.reload();
                        }
                    }
                    Err(WriteError::Refused(errors)) => shell.toast(
                        Level::Error,
                        errors
                            .get("")
                            .map_or("A exclusão foi recusada.", String::as_str),
                    ),
                    Err(WriteError::Failed(error)) => shell.toast(Level::Error, &error.to_string()),
                }
            },
        );
    }

    // ------------------------------------------------------------------ a janela sobre a revisão

    /// Abre a janela de regras sobre a revisão, com a regra nova preenchida a partir da linha `index`.
    pub(crate) fn open_rule_window(&self, index: u32) {
        self.background(
            |api| api.get("/importacao/regras").map(|tree| rules_of(&tree)),
            move |shell, result| match result {
                Ok(page) => {
                    let Some((name, category)) = shell.line_for_rule(index) else {
                        return;
                    };
                    let values = HashMap::from([
                        ("prefixo".to_owned(), prefix_of(&name)),
                        ("categoria".to_owned(), category),
                    ]);
                    shell.rule_window(index, &Rc::new(page), &Mode::New, &values, &HashMap::new());
                }
                Err(error) => shell.rule_window_failed(&error),
            },
        );
    }

    fn rule_window_failed(&self, error: &ApiError) {
        warn!("falha ao abrir as regras: {error}");
        self.toast(Level::Error, &error.to_string());
    }

    /// Lê as regras de novo e volta a janela à regra nova da linha.
    fn refresh_rule_window(&self, index: u32) {
        self.open_rule_window(index);
    }

    /// A janela: o formulário (nova, alteração) ou a exclusão pedida, e as regras que há, cada uma com editar e excluir.
    fn rule_window(
        &self,
        index: u32,
        page: &Rc<RulesPage>,
        mode: &Mode,
        values: &HashMap<String, String>,
        errors: &HashMap<String, String>,
    ) {
        let card = Widget::vbox(12).min_width(scale(W_WINDOW));
        let head = Widget::hbox(8);
        head.append(
            Widget::label("Regras de categoria")
                .class("dr-dialog-title")
                .left()
                .expand(true, false),
        );
        head.append(action(&self.me, "Fechar", Shell::close_dialog).class("dr-secondary"));
        card.append(head);
        card.append(
            Widget::label(
                "Um lançamento cujo nome começa com o texto da regra recebe a categoria dela na importação, antes da sugestão da IA. Com duas \
                 regras que servem, vale a mais longa.",
            )
            .class("dr-muted")
            .left()
            .wrap(),
        );
        let mut focus = None;
        let form = Widget::vbox(8).class("dr-panel");
        if let Mode::Delete(rule) = mode {
            form.append(Widget::label("Excluir regra").class("dr-group").left());
            form.append(
                Widget::label(&format!(
                    "Excluir a regra \"{}\" → {}? As próximas importações deixam de usá-la; os lançamentos já gravados \
                     não mudam.",
                    rule.prefix, rule.path
                ))
                .wrap()
                .left(),
            );
            let row = Widget::hbox(8).halign(Align::End);
            let (page_back, back) = (Rc::clone(page), HashMap::new());
            row.append(
                action(&self.me, "Cancelar", move |shell| {
                    shell.rule_window(index, &page_back, &Mode::New, &back, &HashMap::new());
                })
                .class("dr-secondary"),
            );
            let path = format!("/importacao/regras/{}/excluir", rule.id);
            row.append(
                action(&self.me, "Excluir", move |shell| {
                    shell.window_write(index, &path, Vec::new(), None);
                })
                .class("dr-primary")
                .class("dr-danger"),
            );
            form.append(row);
        } else {
            let changing = matches!(mode, Mode::Edit(_));
            let form_head = Widget::hbox(8);
            form_head.append(
                Widget::label(if changing {
                    "Alterar regra"
                } else {
                    "Nova regra"
                })
                .class("dr-group")
                .left()
                .expand(true, false),
            );
            form.append(form_head);
            general_error(form, errors);
            let fields = Widget::hbox(16);
            let entry = Widget::entry("").expand(true, false);
            entry.set_entry_text(crate::accounts::value(values, "prefixo"));
            fields.append(field("Nome começa com", entry, errors.get("prefixo")));
            // As categorias da revisão (as mesmas que uma linha pode ter); sem elas, as da página de regras.
            let options = {
                let review = self.review_categories();
                if review.is_empty() {
                    page.categories.clone()
                } else {
                    review
                }
            };
            let category = dropdown_of(&options, crate::accounts::value(values, "categoria"));
            fields.append(field("Categoria", category, errors.get("categoria")));
            form.append(fields);
            let row = Widget::hbox(8).halign(Align::End);
            if changing {
                let page_back = Rc::clone(page);
                row.append(
                    action(&self.me, "Cancelar", move |shell| {
                        shell.rule_window(
                            index,
                            &page_back,
                            &Mode::New,
                            &HashMap::new(),
                            &HashMap::new(),
                        );
                    })
                    .class("dr-secondary"),
                );
            }
            let (path, edit) = match mode {
                Mode::Edit(rule) => (
                    format!("/importacao/regras/{}", rule.id),
                    Some(rule.clone()),
                ),
                _ => ("/importacao/regras".to_owned(), None),
            };
            let page_save = Rc::clone(page);
            let save: Rc<dyn Fn()> = {
                let me = self.me.clone();
                Rc::new(move || {
                    if let Some(shell) = me.upgrade() {
                        let fields = vec![
                            ("prefixo".to_owned(), entry.entry_text()),
                            ("categoria".to_owned(), chosen(category, &options)),
                        ];
                        let context = (page_save.as_ref().clone(), edit.clone());
                        shell.window_write(index, &path, fields, Some(context));
                    }
                })
            };
            let on_enter = Rc::clone(&save);
            entry.on_activate(move || on_enter());
            row.append(
                Widget::button(
                    if changing {
                        "Salvar alterações"
                    } else {
                        "Criar regra"
                    },
                    move || save(),
                )
                .class("dr-primary"),
            );
            form.append(row);
            focus = Some(entry);
        }
        card.append(form);

        // As regras que há.
        let list = Widget::vbox(0).class("dr-lines");
        let head = Widget::hbox(8).class("dr-line-head");
        head.append(
            Widget::label("NOME COMEÇA COM")
                .left()
                .min_width(scale(220)),
        );
        head.append(Widget::label("CATEGORIA").left().expand(true, false));
        head.append(
            Widget::label("USOS")
                .halign(Align::End)
                .min_width(scale(60)),
        );
        head.append(Widget::label("").min_width(scale(SLOT * 2 + 4)));
        list.append(head);
        if page.rules.is_empty() {
            list.append(
                Widget::label("Nenhuma regra cadastrada.")
                    .class("dr-muted")
                    .left(),
            );
        }
        let current = match mode {
            Mode::Edit(rule) | Mode::Delete(rule) => rule.id.as_str(),
            Mode::New => "",
        };
        for rule in &page.rules {
            let row = Widget::hbox(8).class("dr-account");
            if rule.id == current {
                let _ = row.class("dr-flash");
            }
            row.append(
                Widget::label(&rule.prefix)
                    .class("dr-group")
                    .left()
                    .min_width(scale(220)),
            );
            row.append(Widget::label(&rule.path).left().wrap().expand(true, false));
            row.append(
                Widget::label(&rule.uses)
                    .halign(Align::End)
                    .min_width(scale(60)),
            );
            let actions = Widget::hbox(2).min_width(scale(SLOT * 2 + 4));
            let (edited, page_edit) = (rule.clone(), Rc::clone(page));
            actions.append(icon(
                self,
                solid::PENCIL.text(),
                &format!("Alterar a regra \"{}\"", rule.prefix),
                "dr-edit",
                move |shell| {
                    let values = HashMap::from([
                        ("prefixo".to_owned(), edited.prefix.clone()),
                        ("categoria".to_owned(), edited.category.clone()),
                    ]);
                    shell.rule_window(
                        index,
                        &page_edit,
                        &Mode::Edit(edited.clone()),
                        &values,
                        &HashMap::new(),
                    );
                },
            ));
            let (gone, page_gone) = (rule.clone(), Rc::clone(page));
            actions.append(
                icon(
                    self,
                    solid::TRASH_CAN.text(),
                    &format!("Excluir a regra \"{}\"", rule.prefix),
                    "dr-trash",
                    move |shell| {
                        shell.rule_window(
                            index,
                            &page_gone,
                            &Mode::Delete(gone.clone()),
                            &HashMap::new(),
                            &HashMap::new(),
                        );
                    },
                )
                .class("dr-danger-icon"),
            );
            row.append(actions);
            list.append(row);
        }
        card.append(Widget::scrolled_bar(list).min_height(scale(WINDOW_LIST_HEIGHT)));
        self.replace_dialog(card, focus);
    }

    /// Grava pela janela: a regra nova fecha a janela e a linha passa a usá-la; alteração e exclusão leem as regras de novo.
    /// `context`: a página e a regra em alteração, para voltar com os erros.
    fn window_write(
        &self,
        index: u32,
        path: &str,
        fields: Vec<(String, String)>,
        context: Option<(RulesPage, Option<Rule>)>,
    ) {
        if self.busy.replace(true) {
            return;
        }
        let path = path.to_owned();
        let sent = fields.clone();
        let creating = path == "/importacao/regras";
        self.background(
            move |api| {
                let fields: Vec<(&str, &str)> = sent
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect();
                api.post(&path, &fields)
            },
            move |shell, result| {
                shell.busy.set(false);
                let values: HashMap<String, String> = fields.into_iter().collect();
                match result {
                    Ok(written) => {
                        shell.toast(written.notice.level, &written.notice.text);
                        if creating && written.notice.level == Level::Info {
                            shell.close_dialog();
                            shell.take_rule(
                                index,
                                crate::accounts::value(&values, "prefixo"),
                                crate::accounts::value(&values, "categoria"),
                            );
                        } else {
                            shell.refresh_rule_window(index);
                        }
                    }
                    Err(WriteError::Refused(errors)) => match context {
                        Some((page, edit)) => {
                            let mode = edit.map_or(Mode::New, Mode::Edit);
                            shell.rule_window(index, &Rc::new(page), &mode, &values, &errors);
                        }
                        None => shell.refresh_rule_window(index),
                    },
                    Err(WriteError::Failed(error)) => {
                        shell.close_dialog();
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use br_commons::lang::json;

    #[test]
    fn reads_the_rules_and_groups_them_by_category() {
        let tree = json::tree(
            r#"{"rules":[{"id":"r2","prefix":"uber","category":"c1","path":"Despesa › Transporte","uses":2},
                          {"id":"r1","prefix":"99POP","category":"c1","path":"Despesa › Transporte","uses":0},
                          {"id":"r3","prefix":"PADARIA","category":"c2","path":"Despesa › Padaria","uses":5}],
                "categories":[{"value":"c1","label":"Despesa › Transporte"},{"value":"c2","label":"Despesa › Padaria"},
                              {"value":"c3","label":"Despesa › Outros"}]}"#,
        )
        .ok()
        .flatten()
        .unwrap_or_default();
        let page = rules_of(&tree);
        assert_eq!(page.rules.len(), 3);
        assert_eq!(page.rules[2].uses, "5");
        assert_eq!(page.count("c1"), 2);
        assert_eq!(page.count("c3"), 0);
        let prefixes: Vec<&str> = rules_in(&page, "c1")
            .iter()
            .map(|rule| rule.prefix.as_str())
            .collect();
        assert_eq!(prefixes, ["99POP", "uber"]);
    }
}
