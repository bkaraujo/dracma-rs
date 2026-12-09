//! A janela "Associar a projeto" de uma linha do lançamento (o 🔗 da linha): escolhe o projeto e o item dele, ou limpa o vínculo
//! (`entry-details.js` da web). Grava pelos campos `lineProject{n}` e `lineItem{n}` da edição, `POST /lancamento/{id}/detalhes`.
//!
//! Trocar o projeto lê os itens dele (`GET /lancamento/itens?project=`) e refaz a janela, mantendo o que já foi escolhido.

use crate::accounts::{buttons, field, general_error};
use crate::api::{Leg, Level, Opt, WriteError};
use crate::entry::Mode;
use crate::shell::{Shell, scale};
use br_commons::gui::gtk::Widget;
use std::collections::HashMap;
use std::rc::Rc;

/// O que a janela mostra: a linha, os projetos e os itens do projeto escolhido.
#[derive(Clone)]
struct Link {
    entry: String,
    index: u32,
    projects: Vec<Opt>,
    project: String,
    items: Vec<Opt>,
    item: String,
}

/// A lista suspensa de `options` (já com o "nenhum" na frente), na posição de `wanted`; a primeira se não houver.
fn dropdown(options: &[Opt], wanted: &str) -> Widget {
    let labels: Vec<String> = options.iter().map(|option| option.label.clone()).collect();
    let widget = Widget::dropdown(&labels).expand(true, false);
    widget.set_selected(
        options
            .iter()
            .position(|option| option.value == wanted)
            .unwrap_or(0),
    );
    widget
}

/// O valor da posição escolhida (vazio se nenhuma).
fn picked(widget: Widget, options: &[Opt]) -> String {
    widget
        .selected()
        .and_then(|position| options.get(position))
        .map(|option| option.value.clone())
        .unwrap_or_default()
}

impl Shell {
    /// Abre a janela da linha `leg` do lançamento `entry`; `projects`: os projetos que o servidor oferece.
    pub(crate) fn open_link(&self, entry: &str, leg: &Leg, projects: &[Opt]) {
        let link = Link {
            entry: entry.to_owned(),
            index: leg.index,
            projects: projects.to_vec(),
            project: leg.project_id.clone(),
            items: Vec::new(),
            item: leg.item_id.clone(),
        };
        self.load_link_items(link, HashMap::new());
    }

    /// Lê os itens do projeto escolhido (nenhum, sem projeto) e mostra a janela.
    fn load_link_items(&self, link: Link, errors: HashMap<String, String>) {
        if link.project.is_empty() {
            self.show_link(
                &Link {
                    items: Vec::new(),
                    ..link
                },
                &errors,
            );
            return;
        }
        let project = link.project.clone();
        self.background(
            move |api| api.project_items(&project),
            move |shell, result| match result {
                Ok(items) => shell.show_link(&Link { items, ..link }, &errors),
                Err(error) => shell.toast(Level::Error, &error.to_string()),
            },
        );
    }

    fn show_link(&self, link: &Link, errors: &HashMap<String, String>) {
        let card = Widget::vbox(14).min_width(scale(480));
        card.append(Widget::label("Associar a projeto").class("dr-dialog-title"));
        general_error(card, errors);

        let project = dropdown(&link.projects, &link.project);
        card.append(field(
            "Projeto",
            project,
            errors.get(&format!("lineProject{}", link.index)),
        ));
        let item = dropdown(&link.items, &link.item);
        item.set_sensitive(!link.project.is_empty());
        card.append(field(
            "Item",
            item,
            errors.get(&format!("lineItem{}", link.index)),
        ));

        // Trocar o projeto: o item escolhido deixa de valer e a lista de itens é a do novo projeto.
        let shared = Rc::new(link.clone());
        {
            let (me, link) = (self.me.clone(), Rc::clone(&shared));
            project.on_selected(move || {
                let Some(shell) = me.upgrade() else { return };
                let chosen = picked(project, &link.projects);
                if chosen != link.project {
                    let next = Link {
                        project: chosen,
                        item: String::new(),
                        ..(*link).clone()
                    };
                    shell.load_link_items(next, HashMap::new());
                }
            });
        }
        let save = {
            let (me, link) = (self.me.clone(), shared);
            Widget::button("Salvar", move || {
                if let Some(shell) = me.upgrade() {
                    shell.save_link(
                        &link,
                        &picked(project, &link.projects),
                        &picked(item, &link.items),
                    );
                }
            })
            .class("dr-primary")
        };
        card.append(buttons(self, save));
        self.replace_dialog(card, Some(project));
        // Conferência visual (`DRACMA_SNAPSHOT_STEP=link-none`): escolhe "Nenhum projeto" sozinho, como o clique faria.
        if !link.project.is_empty()
            && std::env::var("DRACMA_SNAPSHOT_STEP").is_ok_and(|step| step == "link-none")
        {
            br_commons::gui::gtk::after(100, move || project.set_selected(0));
        }
    }

    /// Grava o vínculo; recusado, a janela volta com o motivo ao lado do campo; aceito, o lançamento é lido de novo.
    fn save_link(&self, link: &Link, project: &str, item: &str) {
        if self.busy.replace(true) {
            return;
        }
        let (path, index) = (format!("/lancamento/{}/detalhes", link.entry), link.index);
        let fields = [
            (format!("lineProject{index}"), project.to_owned()),
            (format!("lineItem{index}"), item.to_owned()),
        ];
        let next = Link {
            project: project.to_owned(),
            item: item.to_owned(),
            ..link.clone()
        };
        self.background(
            move |api| {
                let pairs: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                api.post(&path, &pairs)
            },
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.close_dialog();
                        shell.toast(written.notice.level, &written.notice.text);
                        shell.show_entry(&next.entry, Mode::View, None);
                    }
                    Err(WriteError::Refused(errors)) => shell.load_link_items(next, errors),
                    Err(WriteError::Failed(error)) => {
                        shell.close_dialog();
                        shell.toast(Level::Error, &error.to_string());
                    }
                }
            },
        );
    }
}
