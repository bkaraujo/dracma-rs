//! O lançamento: a tela de detalhes (aberta pelo lápis da linha do extrato) e a exclusão em janela modal (`entry-details.js`,
//! `entry.js` da web). A tela de detalhes é uma sub-tela do Extrato: "Voltar ao extrato" retorna com a seleção de contas.

use crate::api::{ApiError, Entry, Leg, Level, Opt, Reversal, WriteError, Written};
use crate::shell::{Shell, action};
use crate::ui::{GAP_ACT, W_ACC, W_ACT, W_AMT, W_DAY, W_INST, W_MEMO, W_PAID, W_PROJ};
use br_commons::font_awesome::solid;
use br_commons::gui::gtk::{Align, Widget};
use br_commons::warn;
use std::collections::{HashMap, HashSet};

/// `yyyy-mm-dd` como `dd/mm/aaaa`; texto que não tem esse formato fica como veio.
fn day_of(iso: &str) -> String {
    match iso.split('-').collect::<Vec<_>>().as_slice() {
        [year, month, day] => format!("{day}/{month}/{year}"),
        _ => iso.to_owned(),
    }
}

/// O cartão de um dado do cabeçalho (Data, Valor…): fundo mais claro, sem moldura, dividindo a largura com os outros.
fn fact_card() -> Widget {
    Widget::vbox(2)
        .class("dr-card")
        .class("dr-plain")
        .class("dr-fact")
        .expand(true, false)
}

/// Um campo de leitura: rótulo pequeno e o valor.
fn term(label: &str, value: &str) -> Widget {
    let column = fact_card();
    column.append(
        Widget::label(label)
            .class("dr-muted")
            .class("dr-small")
            .left(),
    );
    column.append(Widget::label(value).left());
    column
}

/// O modo da tela de detalhes (como na web): leitura, edição ou estorno de uma linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Só leitura: Editar e Excluir.
    #[default]
    View,
    /// Campos liberados: Salvar e Cancelar.
    Edit,
    /// Data e valor do estorno por linha: Salvar e Cancelar.
    Reverse,
}

/// Os controles de uma linha (perna) do lançamento.
#[derive(Clone)]
struct LegW {
    leg: Leg,
    row: Widget,
    due: Widget,
    installment: Widget,
    from: Widget,
    to: Widget,
    memo: Widget,
    amount: Widget,
    paid: Option<Widget>,
    rev_day: Widget,
    rev_amount: Widget,
    error: Widget,
}

/// O estado da tela de detalhes: o lançamento lido, o modo, os controles e o que foi marcado para sair.
#[derive(Default)]
pub struct EntryEdit {
    mode: Mode,
    entry: Option<Entry>,
    description: Option<Widget>,
    realized: Option<Widget>,
    annotation: Option<Widget>,
    year: Option<Widget>,
    top_error: Option<Widget>,
    legs: Vec<LegW>,
    removed: HashSet<u32>,
    dropped: HashSet<usize>,
}

impl EntryEdit {
    /// Esquece o lançamento aberto (a tela voltou ao extrato).
    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }
}

/// A posição da conta `id` na lista `options`, ou 0.
fn index_of(options: &[Opt], id: &str) -> usize {
    options.iter().position(|o| o.value == id).unwrap_or(0)
}

/// O id da conta escolhida na lista suspensa.
fn picked(dropdown: Widget, options: &[Opt]) -> String {
    dropdown
        .selected()
        .and_then(|position| options.get(position))
        .map(|option| option.value.clone())
        .unwrap_or_default()
}

/// Um campo de texto com largura fixa; só de leitura fora da edição.
fn field(value: &str, editable: bool) -> Widget {
    let entry = Widget::entry("").chars(4).expand(true, false);
    entry.set_entry_text(value);
    entry.set_editable(editable);
    entry
}

/// Um valor de campo: `Some((nome, valor))` se mudou.
fn changed(name: String, now: String, was: &str) -> Option<(String, String)> {
    (now != was).then_some((name, now))
}

/// O número no fim do nome de um campo de linha (`amount3` → 3).
fn row_of(field: &str) -> Option<u32> {
    let digits: String = field
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.chars().rev().collect::<String>().parse().ok()
}

fn labels(options: &[Opt]) -> Vec<String> {
    options.iter().map(|o| o.label.clone()).collect()
}

/// Uma célula de largura fixa.
fn cell(content: Widget, width: i32) -> Widget {
    let cell = Widget::hbox(0)
        .min_width(crate::shell::scale(width))
        .expand(false, false);
    cell.append(content);
    cell
}

/// Uma célula que também divide a folga da linha com as outras do mesmo tipo (as colunas de conta ocupam o espaço que sobra).
/// Onde o conteúdo de uma coluna se alinha na leitura.
#[derive(Clone, Copy)]
enum Place {
    Start,
    Center,
    End,
}

/// Valor de coluna curta: na leitura vira texto fixo (não selecionável) no alinhamento da coluna; senão, um campo.
fn short_value(value: &str, editable: bool, view: bool, at: Place) -> Widget {
    if !view {
        return field(value, editable);
    }
    let label = Widget::label(value);
    match at {
        Place::Start => label.left(),
        Place::Center => label.centered().expand(true, false),
        Place::End => label.halign(Align::End).expand(true, false),
    }
}

fn wide_cell(content: Widget, width: i32) -> Widget {
    cell(content, width).expand(true, false)
}

impl Shell {
    /// Abre os detalhes do lançamento `id` no corpo da tela, em modo leitura.
    pub(crate) fn open_entry(&self, id: &str) {
        // Vindo de uma janela (o detalhamento de um relatório): ela fecha, o lançamento ocupa a tela e "Voltar" a reabre.
        let back = self.reports.borrow_mut().drill.take();
        self.close_dialog();
        self.reports.borrow_mut().return_drill = back;
        self.show_entry(id, Mode::View, None);
    }

    /// Sai da tela do lançamento: recarrega a tela de origem e, se ele veio de uma janela de detalhamento, a reabre.
    fn leave_entry(&self) {
        let back = self.reports.borrow_mut().return_drill.take();
        self.reload();
        if let Some(href) = back {
            self.open_drill(&href);
        }
    }

    /// Lê o lançamento e o desenha em `mode`; `prefill`: a linha cujo estorno começa com o valor dela.
    pub(crate) fn show_entry(&self, id: &str, mode: Mode, prefill: Option<u32>) {
        self.body.clear();
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let generation = self.generation.get();
        let id = id.to_owned();
        self.background(
            move |api| api.entry(&id),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                shell.body.clear();
                match result {
                    Ok(entry) => shell.draw_entry(entry, mode, prefill),
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.actions.clear();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    /// Os botões do cabeçalho da tela, conforme o modo (os mesmos lugares da web).
    fn entry_buttons(&self, id: &str, mode: Mode) {
        self.actions.clear();
        let id = id.to_owned();
        match mode {
            Mode::View => {
                let for_edit = id.clone();
                self.actions.append(
                    action(&self.me, "Editar", move |shell| {
                        shell.show_entry(&for_edit, Mode::Edit, None);
                    })
                    .class("dr-primary"),
                );
                self.actions.append(
                    action(&self.me, "Excluir", move |shell| {
                        shell.open_entry_deletion(&id)
                    })
                    .class("dr-secondary"),
                );
            }
            Mode::Edit | Mode::Reverse => {
                let for_cancel = id.clone();
                self.actions.append(
                    action(&self.me, "Salvar", move |shell| shell.save_entry(&id))
                        .class("dr-primary"),
                );
                self.actions.append(
                    action(&self.me, "Cancelar", move |shell| {
                        shell.show_entry(&for_cancel, Mode::View, None);
                    })
                    .class("dr-secondary"),
                );
            }
        }
    }

    /// A tela de detalhes: cabeçalho, linhas (pernas), estornos e anotação, com os campos livres só na edição.
    fn draw_entry(&self, entry: Entry, mode: Mode, prefill: Option<u32>) {
        // Conferência visual (`DRACMA_SNAPSHOT_STEP=link`): abre a janela do vínculo da primeira linha aberta.
        if mode == Mode::View
            && std::env::var("DRACMA_SNAPSHOT_STEP").is_ok_and(|step| step.starts_with("link"))
            && let Some(leg) = entry.legs.iter().find(|leg| !leg.locked)
        {
            self.open_link(&entry.id, leg, &entry.projects);
        }
        self.entry_buttons(&entry.id, mode);
        // O título da tela passa a ser o nome do lançamento (em vez de "Extrato", de onde a navegação veio).
        self.title.set_text(&entry.description);
        self.scroller.set_vertical_scroll(true);
        // O detalhe não depende do mês: sem o seletor.
        self.period_box.set_visible(false);
        let editing = mode == Mode::Edit;
        let reversing = mode == Mode::Reverse;
        // Cabeçalho: "← Extrato" à esquerda, o nome centralizado, as ações à direita (lados de mesma largura).
        self.lead.clear();
        let tip = if self.reports.borrow().return_drill.is_some() {
            "Voltar ao detalhamento (Esc)"
        } else {
            "Voltar ao extrato (Esc)"
        };
        self.lead.append(
            action(&self.me, "← Voltar", |shell| shell.leave_entry())
                .class("dr-secondary")
                .tooltip(tip),
        );
        let top_error = Widget::label("").class("dr-error").wrap().left();
        top_error.set_visible(false);
        self.body.append(top_error);

        // Cabeçalho: descrição, data, valor, situação, parcelas.
        let head = Widget::vbox(10);
        let description = field(&entry.description, editing);
        let description_cell = cell(description, 600);
        // Em leitura o nome já é o título da tela; o campo só aparece para editar.
        if editing {
            let _ = head.class("dr-card").class("dr-plain");
            head.append(Widget::label("Descrição").class("dr-field-label").left());
            head.append(description_cell);
        }
        let facts = Widget::hbox(12);
        facts.append(term("Data", &day_of(&entry.date)));
        facts.append(term("Valor", &entry.amount.text));
        let realized = if entry.per_line {
            facts.append(term("Situação", "Por parcela"));
            None
        } else {
            let column = fact_card();
            column.append(
                Widget::label("Situação")
                    .class("dr-muted")
                    .class("dr-small")
                    .left(),
            );
            if editing {
                let check = Widget::check("Realizado", entry.realized, || {});
                column.append(check);
                facts.append(column);
                Some(check)
            } else {
                // Leitura: só o texto, sem caixa de seleção.
                column.append(
                    Widget::label(if entry.realized {
                        "Realizado"
                    } else {
                        "Pendente"
                    })
                    .left(),
                );
                facts.append(column);
                None
            }
        };
        facts.append(term("Parcelas", &entry.installments.to_string()));
        // Parcelado longo: só as linhas do ano escolhido aparecem (como na web).
        let year = (entry.years.len() > 1).then(|| {
            let column = fact_card();
            column.append(
                Widget::label("Ano")
                    .class("dr-muted")
                    .class("dr-small")
                    .left(),
            );
            let dropdown = Widget::dropdown(&labels(&entry.years)).min_width(300);
            dropdown.set_selected(
                entry
                    .years
                    .iter()
                    .position(|y| y.value == entry.year)
                    .unwrap_or(0),
            );
            let weak = self.me.clone();
            dropdown.on_selected(move || {
                if let Some(shell) = weak.upgrade() {
                    shell.apply_year();
                }
            });
            column.append(dropdown);
            facts.append(column);
            dropdown
        });
        head.append(facts);
        self.body.append(head);

        // Linhas.
        let table = Widget::vbox(0)
            .class("dr-card")
            .class("dr-plain")
            .class("dr-lines");
        if mode == Mode::View {
            // Leitura: texto corrido, sem a aparência de campo de formulário.
            let _ = table.class("dr-readonly");
        }
        table.append(Widget::label("Pernas").class("dr-field-label").left());
        // Os controles de conta (listas suspensas) pedem mais largura que o texto da leitura.
        let w_acc = if mode == Mode::View { W_ACC } else { 290 };
        let header = Widget::hbox(8).class("dr-line-head");
        // Leitura, como na web: Parcela, Item e Projeto no centro, Valor à direita; nos outros modos, tudo à esquerda
        // (acima de campos de digitação).
        let view = mode == Mode::View;
        let head_at = |name: &str, width: i32, at: Place| {
            let label = Widget::label(&name.to_uppercase());
            let label = match (view, at) {
                (true, Place::Center) => label.centered().expand(true, false),
                (true, Place::End) => label.halign(Align::End).expand(true, false),
                _ => label.left(),
            };
            header.append(cell(label, width))
        };
        let head_cell = |name: &str, width: i32| head_at(name, width, Place::Start);
        let wide_head = |name: &str, width: i32| {
            header.append(wide_cell(Widget::label(&name.to_uppercase()).left(), width))
        };
        head_cell("Dia", W_DAY);
        head_at("Parcela", W_INST, Place::Center);
        wide_head("Saída", w_acc);
        wide_head("Entrada", w_acc);
        // No estorno as colunas de data e valor do estorno ocupam o lugar de Item e Projeto (a tela não alarga).
        if !reversing {
            head_at("Item", W_MEMO, Place::Center);
            head_at("Projeto", W_PROJ, Place::Center);
        }
        head_at("Valor", W_AMT, Place::End);
        if entry.per_line {
            head_at("Realizado", W_PAID, Place::Center);
        }
        if reversing {
            head_cell("Data do estorno", W_DAY);
            head_cell("Valor do estorno", W_AMT);
        } else {
            header.append(
                Widget::hbox(0)
                    .min_width(crate::shell::scale(GAP_ACT))
                    .expand(false, false),
            );
            head_cell("Ações", W_ACT);
        }
        table.append(header);
        let mut legs = Vec::new();
        for leg in &entry.legs {
            let fixed = leg.locked || !editing;
            let row = Widget::vbox(2).class("dr-line");
            let line = Widget::hbox(8);
            let view = mode == Mode::View;
            let due = field(
                &if view {
                    day_of(&leg.due)
                } else {
                    leg.due.clone()
                },
                editing && !leg.locked,
            );
            let installment = short_value(
                &leg.installment,
                editing && !leg.locked,
                view,
                Place::Center,
            );
            let from = Widget::dropdown(&labels(&entry.accounts)).expand(true, false);
            from.set_selected(index_of(&entry.accounts, &leg.from_id));
            from.set_sensitive(editing && !leg.locked && !leg.mirrored);
            let to = Widget::dropdown(&labels(&entry.accounts)).expand(true, false);
            to.set_selected(index_of(&entry.accounts, &leg.to_id));
            to.set_sensitive(editing && !leg.locked && !leg.mirrored);
            let memo = short_value(
                if view && leg.memo.is_empty() {
                    "—"
                } else {
                    &leg.memo
                },
                !fixed,
                view,
                Place::Center,
            );
            let amount = short_value(&leg.amount, !fixed, view, Place::End);
            let project = Widget::label(leg.project.as_deref().unwrap_or("—")).class("dr-muted");
            let project = if view {
                project.centered().expand(true, false)
            } else {
                project.left()
            };
            line.append(cell(due, W_DAY));
            line.append(cell(installment, W_INST));
            // Sem edição: o nome da conta como texto, alinhado ao título (o seletor fica só no estado).
            let account = |dropdown: Widget, id: &str| {
                if editing {
                    return dropdown;
                }
                let name = entry
                    .accounts
                    .iter()
                    .find(|o| o.value == id)
                    .map_or("—", |o| o.label.as_str());
                Widget::label(name).left().expand(true, false)
            };
            line.append(wide_cell(account(from, &leg.from_id), w_acc));
            line.append(wide_cell(account(to, &leg.to_id), w_acc));
            if !reversing {
                line.append(cell(memo, W_MEMO));
                line.append(cell(project, W_PROJ));
            }
            line.append(cell(amount, W_AMT));
            let paid = if !entry.per_line {
                None
            } else if editing {
                let check = Widget::check("", leg.paid, || {});
                line.append(cell(check, W_PAID));
                Some(check)
            } else {
                // Leitura: só o texto, sem caixa de seleção.
                let text = if leg.paid { "Realizado" } else { "Pendente" };
                line.append(cell(
                    Widget::label(text).centered().expand(true, false),
                    W_PAID,
                ));
                None
            };
            let rev_day = field(
                if reversing && !leg.reversal_day.is_empty() {
                    &leg.reversal_day
                } else {
                    ""
                },
                reversing,
            );
            let initial = if reversing && prefill == Some(leg.index) && leg.refund.is_empty() {
                leg.amount.as_str()
            } else {
                leg.refund.as_str()
            };
            let rev_amount = field(initial, reversing);
            if reversing {
                line.append(cell(rev_day, W_DAY));
                line.append(cell(rev_amount, W_AMT));
            } else {
                line.append(
                    Widget::hbox(0)
                        .min_width(crate::shell::scale(GAP_ACT))
                        .expand(false, false),
                );
                line.append(self.leg_actions(&entry, leg, mode));
            }
            row.append(line);
            let error = Widget::label("").class("dr-error").wrap().left();
            error.set_visible(false);
            row.append(error);
            table.append(row);
            legs.push(LegW {
                leg: leg.clone(),
                row,
                due,
                installment,
                from,
                to,
                memo,
                amount,
                paid,
                rev_day,
                rev_amount,
                error,
            });
        }
        self.body.append(table);

        // Estornos.
        let list = Widget::vbox(0)
            .class("dr-card")
            .class("dr-plain")
            .class("dr-lines");
        list.append(Widget::label("Estornos").class("dr-field-label").left());
        if entry.reversals.is_empty() {
            list.append(Widget::label("Nenhum estorno.").class("dr-muted").left());
        }
        for (position, reversal) in entry.reversals.iter().enumerate() {
            list.append(self.reversal_row(position, reversal, mode));
        }
        self.body.append(list);

        // Anotação.
        let note = Widget::vbox(6)
            .class("dr-card")
            .class("dr-plain")
            .class("dr-note");
        note.append(Widget::label("Anotação").class("dr-field-label").left());
        let annotation = Widget::textarea();
        annotation.set_area_text(&entry.annotation);
        annotation.set_area_editable(editing);
        if editing {
            note.append(Widget::scrolled(annotation).min_width(400));
        } else {
            // Leitura: texto fixo, não selecionável (só a data é).
            let text = if entry.annotation.is_empty() {
                "—"
            } else {
                &entry.annotation
            };
            note.append(Widget::label(text).wrap().left().class("dr-muted"));
        }
        self.body.append(note);

        let mut state = self.entry_edit.borrow_mut();
        *state = EntryEdit {
            mode,
            description: Some(description),
            realized,
            annotation: Some(annotation),
            year,
            top_error: Some(top_error),
            legs,
            removed: HashSet::new(),
            dropped: HashSet::new(),
            entry: Some(entry),
        };
        drop(state);
        self.apply_year();
        if editing {
            // A descrição é o primeiro campo da edição: já vem com o cursor nela.
            // Só se a tela ainda for a mesma (senão o campo já foi destruído).
            let weak = self.me.clone();
            br_commons::gui::gtk::after(60, move || {
                if let Some(shell) = weak.upgrade()
                    && shell.entry_edit.borrow().description == Some(description)
                {
                    description.grab_focus();
                }
            });
        }
    }

    /// Mostra só as linhas do ano escolhido; sem seletor de ano, todas.
    fn apply_year(&self) {
        let state = self.entry_edit.borrow();
        let Some(entry) = &state.entry else { return };
        let wanted = state
            .year
            .and_then(|dropdown| dropdown.selected())
            .and_then(|position| entry.years.get(position))
            .map(|year| year.value.clone());
        for w in &state.legs {
            w.row
                .set_visible(wanted.as_ref().is_none_or(|year| *year == w.leg.year));
        }
    }

    /// Volta um passo na tela do lançamento (edição → leitura → extrato). `false`: não há lançamento aberto.
    pub(crate) fn entry_back(&self) -> bool {
        let (mode, id) = {
            let state = self.entry_edit.borrow();
            let Some(entry) = &state.entry else {
                return false;
            };
            (state.mode, entry.id.clone())
        };
        if mode == Mode::View {
            self.leave_entry();
        } else {
            self.show_entry(&id, Mode::View, None);
        }
        true
    }

    /// Os ícones de uma linha: associar a projeto, estornar e excluir.
    fn leg_actions(&self, entry: &Entry, leg: &Leg, mode: Mode) -> Widget {
        let box_ = Widget::hbox(2)
            .min_width(crate::shell::scale(W_ACT))
            .expand(false, false);
        let id = entry.id.clone();
        let index = leg.index;
        // Associar a projeto: só na leitura (na edição o vínculo seria gravado antes do resto) e com a linha aberta.
        let (link_leg, link_id) = (leg.clone(), entry.id.clone());
        let projects = entry.projects.clone();
        let link = action(&self.me, solid::LINK.text(), move |shell| {
            shell.open_link(&link_id, &link_leg, &projects);
        })
        .class("dr-icon")
        .class("dr-link")
        .tooltip(if leg.locked {
            "Mês fechado: a linha não pode mudar"
        } else {
            "Associar a projeto"
        });
        link.set_sensitive(!leg.locked && mode == Mode::View);
        box_.append(link);
        let reverse = action(&self.me, "↩", move |shell| {
            shell.start_reversal(&id, index)
        })
        .class("dr-icon")
        .tooltip("Estornar perna");
        box_.append(reverse);
        let remove = action(&self.me, solid::TRASH_CAN.text(), move |shell| {
            shell.toggle_leg(index)
        })
        .class("dr-icon")
        .class("dr-danger-icon")
        .class("dr-trash")
        .tooltip("Excluir linha");
        remove.set_sensitive(!leg.locked && mode == Mode::Edit);
        box_.append(remove);
        box_
    }

    /// O estorno de uma linha: só vale sem edições pendentes.
    fn start_reversal(&self, id: &str, index: u32) {
        if self.entry_edit.borrow().mode == Mode::Edit && !self.edit_fields().is_empty() {
            self.toast(
                Level::Warning,
                "Salve ou cancele a edição antes de estornar.",
            );
            return;
        }
        self.show_entry(id, Mode::Reverse, Some(index));
    }

    /// Desmarca uma linha marcada para sair; marcar pede confirmação numa janela (como a web), e vale ao salvar.
    fn toggle_leg(&self, index: u32) {
        let text = {
            let mut state = self.entry_edit.borrow_mut();
            if state.removed.remove(&index) {
                if let Some(leg) = state.legs.iter().find(|w| w.leg.index == index) {
                    leg.row.remove_class("dr-planned");
                }
                return;
            }
            let Some(entry) = &state.entry else { return };
            let Some(leg) = entry.legs.iter().find(|leg| leg.index == index) else {
                return;
            };
            let name = |id: &str| {
                entry
                    .accounts
                    .iter()
                    .find(|o| o.value == id)
                    .map_or_else(String::new, |o| o.label.clone())
            };
            format!(
                "A linha de \"{}\" para \"{}\", no valor de R$ {}, será excluída quando você salvar.",
                name(&leg.from_id),
                name(&leg.to_id),
                leg.amount
            )
        };
        self.confirm_mark("Excluir linha", &text, move |shell| {
            let mut state = shell.entry_edit.borrow_mut();
            state.removed.insert(index);
            if let Some(leg) = state.legs.iter().find(|w| w.leg.index == index) {
                let _ = leg.row.class("dr-planned");
            }
        });
    }

    /// A janela que confirma marcar uma linha ou um estorno para sair ao salvar; Esc e "Cancelar" não marcam.
    fn confirm_mark(&self, title: &str, text: &str, mark: impl Fn(&Shell) + 'static) {
        let card = Widget::vbox(12).min_width(460);
        card.append(Widget::label(title).class("dr-dialog-title"));
        card.append(Widget::label(text).wrap().left());
        let buttons = Widget::hbox(8).halign(Align::End);
        buttons.append(
            action(&self.me, "Cancelar", |shell| shell.close_dialog()).class("dr-secondary"),
        );
        buttons.append(
            action(&self.me, "Excluir", move |shell| {
                shell.close_dialog();
                // A tela pode ter mudado por baixo (F5): só marca se o lançamento ainda está aberto.
                if shell.entry_open() {
                    mark(shell);
                }
            })
            .class("dr-primary")
            .class("dr-danger"),
        );
        card.append(buttons);
        self.replace_dialog(card, None);
        self.cancel_on_escape();
    }

    /// Os detalhes de um lançamento estão na tela?
    pub(crate) fn entry_open(&self) -> bool {
        self.entry_edit.borrow().entry.is_some()
    }

    /// Uma linha de estorno, com o ícone de tirar (marca para sair ao salvar) nos modos de edição.
    fn reversal_row(&self, position: usize, reversal: &Reversal, mode: Mode) -> Widget {
        let row = Widget::hbox(12).class("dr-line");
        row.append(
            Widget::label(&reversal.kind)
                .class("dr-chip")
                .valign(Align::Center),
        );
        row.append(Widget::label(&day_of(&reversal.day)).left());
        row.append(
            Widget::label(&format!("{} → {}", reversal.from, reversal.to))
                .left()
                .expand(true, false),
        );
        row.append(Widget::label(&reversal.amount.text).class("dr-amount"));
        if mode != Mode::View {
            let weak = self.me.clone();
            row.append(
                Widget::button(solid::TRASH_CAN.text(), move || {
                    if let Some(shell) = weak.upgrade() {
                        shell.toggle_reversal(position, row);
                    }
                })
                .class("dr-icon")
                .class("dr-danger-icon")
                .class("dr-trash")
                .tooltip("Excluir estorno"),
            );
        }
        row
    }

    /// Desmarca um estorno marcado para sair; marcar pede confirmação numa janela (como a web), e vale ao salvar.
    fn toggle_reversal(&self, position: usize, row: Widget) {
        let text = {
            let mut state = self.entry_edit.borrow_mut();
            if state.dropped.remove(&position) {
                row.remove_class("dr-planned");
                return;
            }
            let Some(reversal) = state.entry.as_ref().and_then(|e| e.reversals.get(position))
            else {
                return;
            };
            format!(
                "O estorno \"{}\", no valor de {}, será excluído quando você salvar.",
                reversal.kind, reversal.amount.text
            )
        };
        self.confirm_mark("Excluir estorno", &text, move |shell| {
            shell.entry_edit.borrow_mut().dropped.insert(position);
            let _ = row.class("dr-planned");
        });
    }

    /// Os campos que a edição mudou (só eles são enviados), mais as linhas retiradas.
    fn edit_fields(&self) -> Vec<(String, String)> {
        let state = self.entry_edit.borrow();
        let Some(entry) = &state.entry else {
            return Vec::new();
        };
        let mut fields = Vec::new();
        if let Some(widget) = state.description {
            fields.extend(changed(
                "description".to_owned(),
                widget.entry_text(),
                &entry.description,
            ));
        }
        if let Some(widget) = state.realized {
            let now = widget.checked();
            if now != entry.realized {
                fields.push(("realized".to_owned(), if now { "1" } else { "" }.to_owned()));
            }
        }
        if let Some(widget) = state.annotation {
            fields.extend(changed(
                "annotation".to_owned(),
                widget.area_text(),
                &entry.annotation,
            ));
        }
        for w in &state.legs {
            let i = w.leg.index;
            fields.extend(changed(format!("due{i}"), w.due.entry_text(), &w.leg.due));
            fields.extend(changed(
                format!("installment{i}"),
                w.installment.entry_text(),
                &w.leg.installment,
            ));
            fields.extend(changed(
                format!("from{i}"),
                picked(w.from, &entry.accounts),
                &w.leg.from_id,
            ));
            fields.extend(changed(
                format!("to{i}"),
                picked(w.to, &entry.accounts),
                &w.leg.to_id,
            ));
            fields.extend(changed(
                format!("memo{i}"),
                w.memo.entry_text(),
                &w.leg.memo,
            ));
            fields.extend(changed(
                format!("amount{i}"),
                w.amount.entry_text(),
                &w.leg.amount,
            ));
            if let Some(paid) = w.paid {
                let now = paid.checked();
                if now != w.leg.paid {
                    fields.push((format!("paid{i}"), if now { "1" } else { "" }.to_owned()));
                }
            }
        }
        let mut removed: Vec<u32> = state.removed.iter().copied().collect();
        removed.sort_unstable();
        fields.extend(
            removed
                .into_iter()
                .map(|i| ("removed".to_owned(), i.to_string())),
        );
        fields
    }

    /// Os campos do estorno que mudaram.
    fn reversal_fields(&self) -> Vec<(String, String)> {
        let state = self.entry_edit.borrow();
        let mut fields = Vec::new();
        for w in &state.legs {
            let i = w.leg.index;
            fields.extend(changed(
                format!("reversalDay{i}"),
                w.rev_day.entry_text(),
                &w.leg.reversal_day,
            ));
            fields.extend(changed(
                format!("refund{i}"),
                w.rev_amount.entry_text(),
                &w.leg.refund,
            ));
        }
        fields
    }

    /// Os estornos marcados para sair: `(nome, número)`.
    fn dropped_fields(&self) -> Vec<(String, String)> {
        let state = self.entry_edit.borrow();
        let Some(entry) = &state.entry else {
            return Vec::new();
        };
        let mut positions: Vec<usize> = state.dropped.iter().copied().collect();
        positions.sort_unstable();
        positions
            .into_iter()
            .filter_map(|p| entry.reversals.get(p))
            .map(|r| (r.drop.clone(), r.number.clone()))
            .collect()
    }

    /// Salvar: estornos tirados primeiro (a web faz o mesmo), depois a edição; recusado, os motivos aparecem ao lado dos campos.
    fn save_entry(&self, id: &str) {
        if self.busy.replace(true) {
            return;
        }
        self.clear_entry_errors();
        let mode = self.entry_edit.borrow().mode;
        let dropped = self.dropped_fields();
        let (edition, reversal) = if mode == Mode::Edit {
            (self.edit_fields(), dropped)
        } else {
            let mut fields = self.reversal_fields();
            fields.extend(dropped);
            (Vec::new(), fields)
        };
        if edition.is_empty() && reversal.is_empty() {
            self.busy.set(false);
            self.toast(Level::Warning, "Nenhuma alteração para salvar.");
            return;
        }
        let id = id.to_owned();
        let for_reload = id.clone();
        self.background(
            move |api| {
                let send = |path: String, fields: &[(String, String)]| {
                    let pairs: Vec<(&str, &str)> = fields
                        .iter()
                        .map(|(k, v)| (k.as_str(), v.as_str()))
                        .collect();
                    api.post(&path, &pairs)
                };
                let mut last = None;
                if !reversal.is_empty() {
                    last = Some(send(
                        format!("/lancamento/{id}/detalhes/estorno"),
                        &reversal,
                    )?);
                }
                if !edition.is_empty() {
                    last = Some(send(format!("/lancamento/{id}/detalhes"), &edition)?);
                }
                last.ok_or_else(|| {
                    WriteError::Failed(ApiError::Malformed("nada enviado".to_owned()))
                })
            },
            move |shell, result: Result<Written, WriteError>| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.toast(written.notice.level, &written.notice.text);
                        shell.show_entry(&for_reload, Mode::View, None);
                    }
                    Err(WriteError::Refused(errors)) => shell.show_entry_errors(&errors),
                    Err(WriteError::Failed(error)) => shell.toast(Level::Error, &error.to_string()),
                }
            },
        );
    }

    fn clear_entry_errors(&self) {
        let state = self.entry_edit.borrow();
        if let Some(top) = state.top_error {
            top.set_visible(false);
        }
        for w in &state.legs {
            w.error.set_visible(false);
        }
    }

    /// Mostra cada recusa junto da linha do campo; o que não é de uma linha vai no alto da tela.
    fn show_entry_errors(&self, errors: &HashMap<String, String>) {
        let reveal = {
            let state = self.entry_edit.borrow();
            let year = errors
                .keys()
                .filter_map(|field| row_of(field))
                .find_map(|i| {
                    state
                        .legs
                        .iter()
                        .find(|w| w.leg.index == i)
                        .map(|w| w.leg.year.clone())
                });
            match (state.year, &state.entry, year) {
                (Some(dropdown), Some(entry), Some(year)) => entry
                    .years
                    .iter()
                    .position(|y| y.value == year)
                    .map(|position| (dropdown, position)),
                _ => None,
            }
        };
        // O ano da linha com o erro vem à vista primeiro, para o motivo poder ser lido.
        if let Some((dropdown, position)) = reveal {
            dropdown.set_selected(position);
        }
        let state = self.entry_edit.borrow();
        let mut general: Vec<String> = Vec::new();
        let mut by_row: HashMap<u32, Vec<String>> = HashMap::new();
        for (field, message) in errors {
            match row_of(field).filter(|i| state.legs.iter().any(|w| w.leg.index == *i)) {
                Some(i) => by_row.entry(i).or_default().push(message.clone()),
                None => general.push(message.clone()),
            }
        }
        for w in &state.legs {
            if let Some(messages) = by_row.get(&w.leg.index) {
                w.error.set_text(&messages.join(" "));
                w.error.set_visible(true);
            }
        }
        if let (Some(top), false) = (state.top_error, general.is_empty()) {
            top.set_text(&general.join(" "));
            top.set_visible(true);
        }
    }

    /// Abre a confirmação de exclusão do lançamento `id`.
    pub(crate) fn open_entry_deletion(&self, id: &str) {
        let id = id.to_owned();
        let for_dialog = id.clone();
        self.background(
            move |api| api.entry_deletion(&id),
            move |shell, result| match result {
                Ok(text) => shell.entry_deletion_content(&for_dialog, &text, ""),
                Err(error) => {
                    warn!("falha ao abrir a janela: {error}");
                    shell.toast(Level::Error, &error.to_string());
                }
            },
        );
    }

    /// A janela: diz o que será excluído; `error` é a recusa do servidor, se houver.
    fn entry_deletion_content(&self, id: &str, text: &str, error: &str) {
        let card = Widget::vbox(12).min_width(460);
        card.append(Widget::label("Excluir lançamento").class("dr-dialog-title"));
        if !error.is_empty() {
            card.append(Widget::label(error).class("dr-error").wrap());
        }
        card.append(Widget::label(text).wrap().left());
        let buttons = Widget::hbox(8).halign(Align::End);
        buttons.append(
            action(&self.me, "Cancelar", |shell| shell.close_dialog()).class("dr-secondary"),
        );
        let (me, id) = (self.me.clone(), id.to_owned());
        buttons.append(
            Widget::button("Excluir", move || {
                if let Some(shell) = me.upgrade() {
                    shell.delete_entry(&id);
                }
            })
            .class("dr-primary")
            .class("dr-danger"),
        );
        card.append(buttons);
        self.replace_dialog(card, None);
        self.cancel_on_escape();
    }

    /// Exclui; aceito, fecha, avisa e lê o extrato de novo (mantendo a rolagem); recusado, a janela volta com o motivo.
    fn delete_entry(&self, id: &str) {
        if self.busy.replace(true) {
            return;
        }
        let (path, id) = (format!("/lancamento/{id}/excluir"), id.to_owned());
        self.background(
            move |api| api.post(&path, &[]),
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.close_dialog();
                        shell.toast(written.notice.level, &written.notice.text);
                        // Excluído pelos detalhes: não há mais o que mostrar; volta à tela de origem (como a web vai ao extrato).
                        let here = shell
                            .entry_edit
                            .borrow()
                            .entry
                            .as_ref()
                            .is_some_and(|e| e.id == id);
                        if here {
                            shell.leave_entry();
                        } else {
                            shell.refresh_lines();
                        }
                    }
                    Err(WriteError::Refused(errors)) => {
                        let text = errors.values().cloned().collect::<Vec<_>>().join(" ");
                        shell.entry_deletion_content(&id, "", &text);
                    }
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
    use super::day_of;

    #[test]
    fn day_is_shown_as_the_web_does() {
        assert_eq!(day_of("2026-11-23"), "23/11/2026");
        assert_eq!(day_of("sem data"), "sem data");
    }
}
