//! O novo lançamento (`entry.js` da web, UI-53): a janela aberta pelo "Lançar" da barra lateral, de qualquer tela.
//!
//! Lê o formulário em `GET /lancamento/novo` (hoje, realizado, as contas e os projetos oferecidos) e grava em `POST /lancamento`.
//! Cada linha é um movimento, da conta de saída para a de entrada, de modo que o lançamento sempre fecha. "Mais uma linha"
//! acrescenta uma linha; a lixeira a tira (o servidor lê os índices até `lines` e pula os que não vieram); o 🔗 vincula a linha a
//! um projeto numa janela própria. Recusado, o formulário volta com o digitado e cada erro ao lado do campo (UI-70, UI-71).

use crate::accounts::{chosen, dropdown_of, field};
use crate::api::{ApiError, Level, Opt, WriteError, options_of, text_of};
use crate::screen::Screen;
use crate::shell::{Shell, action, scale};
use br_commons::font_awesome::solid;
use br_commons::gui::gtk::{Align, Widget};
use br_commons::serializer::Node;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// O valor da caixa "Realizado" marcada (desmarcada, vai vazio).
const CHECKED: &str = "1";
/// Prefixo dos valores só da janela (o texto do vínculo de cada linha): não vão ao servidor.
const LOCAL: &str = "_";
/// Os campos de uma linha, pelo nome que o servidor lê seguido do índice.
const ROW: [&str; 8] = [
    "due",
    "installment",
    "from",
    "amount",
    "to",
    "memo",
    "lineProject",
    "lineItem",
];
/// Larguras das colunas curtas da linha.
const W_DUE: i32 = 140;
const W_INSTALLMENT: i32 = 80;
const W_AMOUNT: i32 = 130;
const W_MEMO: i32 = 190;
/// Largura da janela (o lançamento é o formulário largo, CRUD.md).
const W_FORM: i32 = 1040;

/// O que o servidor oferece ao formulário: as contas, os projetos e quantas linhas cabem.
struct Offer {
    accounts: Vec<Opt>,
    projects: Vec<Opt>,
    max: u32,
}

/// O formulário como dados: valores por nome de campo, as linhas mostradas (índices) e o próximo índice livre.
#[derive(Clone)]
struct Draft {
    offer: Arc<Offer>,
    values: HashMap<String, String>,
    rows: Vec<u32>,
    next: u32,
}

impl Draft {
    fn value(&self, name: &str) -> &str {
        self.values.get(name).map_or("", String::as_str)
    }
}

thread_local! {
    /// A janela aberta (só para a conferência visual chegar aos controles sem o mouse).
    static SHOWN: RefCell<std::rc::Weak<RefCell<Option<FormW>>>> = const { RefCell::new(std::rc::Weak::new()) };
}

/// Os controles de uma linha.
struct LineW {
    index: u32,
    row: Widget,
    due: Widget,
    installment: Widget,
    from: Widget,
    amount: Widget,
    to: Widget,
    memo: Widget,
}

/// Os controles da janela; `draft` guarda o que não está em controle (vínculos, linhas retiradas).
struct FormW {
    draft: Draft,
    date: Widget,
    description: Widget,
    annotation: Widget,
    realized: Widget,
    lines_box: Widget,
    more: Widget,
    lines: Vec<LineW>,
}

/// `dd/mm/aaaa` como `aaaa-mm-dd` (o que o servidor lê); o que não tem esse formato vai como veio (o servidor recusa).
fn to_iso(text: &str) -> String {
    let text = text.trim();
    match text.split('/').collect::<Vec<_>>().as_slice() {
        [day, month, year]
            if [day, month, year]
                .iter()
                .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())) =>
        {
            format!("{year:0>4}-{month:0>2}-{day:0>2}")
        }
        _ => text.to_owned(),
    }
}

/// `aaaa-mm-dd` como `dd/mm/aaaa`; o resto fica como veio.
fn from_iso(text: &str) -> String {
    match text.split('-').collect::<Vec<_>>().as_slice() {
        [year, month, day] if year.len() == 4 => format!("{day}/{month}/{year}"),
        _ => text.to_owned(),
    }
}

/// O índice de linha no fim de um nome de campo de linha (`amount3` → 3); `None` se não for de linha.
fn line_of(name: &str) -> Option<u32> {
    ROW.iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .and_then(|rest| rest.parse().ok())
}

/// Os campos enviados: os valores (sem os locais), as datas como o servidor lê e a contagem de linhas.
fn fields_of(draft: &Draft) -> Vec<(String, String)> {
    let mut fields: Vec<(String, String)> = draft
        .values
        .iter()
        .filter(|(name, _)| !name.starts_with(LOCAL))
        .filter(|(name, _)| line_of(name).is_none_or(|i| draft.rows.contains(&i)))
        .map(|(name, value)| {
            let dated = name == "date"
                || name
                    .strip_prefix("due")
                    .is_some_and(|i| i.parse::<u32>().is_ok());
            (
                name.clone(),
                if dated { to_iso(value) } else { value.clone() },
            )
        })
        .collect();
    fields.retain(|(name, _)| name != "lines");
    fields.push(("lines".to_owned(), draft.next.to_string()));
    fields.sort();
    fields
}

/// Um campo de texto com o valor.
fn text_field(value: &str, placeholder: &str) -> Widget {
    // Largura natural pequena: a coluna decide a largura (as de conta ficam com a folga).
    let entry = Widget::entry(placeholder).chars(4).expand(true, false);
    entry.set_entry_text(value);
    entry
}

/// Uma coluna de largura fixa da linha.
fn fixed(column: Widget, width: i32) -> Widget {
    column.min_width(scale(width)).expand(false, false)
}

/// Lê o formulário (`GET /lancamento/novo`): as ofertas e os valores iniciais.
fn read_offer(api: crate::api::Api) -> Result<(Offer, HashMap<String, String>), ApiError> {
    let tree = api.get("/lancamento/novo")?;
    let values = tree
        .get("values")
        .and_then(Node::as_map)
        .map(|map| {
            map.iter()
                .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                .collect()
        })
        .unwrap_or_default();
    let offer = Offer {
        accounts: options_of(Some(&tree), "accounts"),
        projects: options_of(Some(&tree), "projects"),
        max: text_of(Some(&tree), "max").parse().unwrap_or(1),
    };
    Ok((offer, values))
}

impl Shell {
    /// O botão "Lançar" da barra lateral: abre a janela do novo lançamento, de qualquer tela.
    pub(crate) fn open_new_entry(&self) {
        self.background(read_offer, |shell, result| match result {
            Ok((offer, values)) => {
                let draft = Draft {
                    offer: Arc::new(offer),
                    values,
                    rows: vec![0],
                    next: 1,
                };
                shell.draw_new_entry(draft, &HashMap::new());
            }
            Err(error) => {
                br_commons::warn!("falha ao abrir a janela: {error}");
                shell.toast(Level::Error, &error.to_string());
            }
        });
    }

    /// A janela com `draft` e os erros de cada campo (`""`: do formulário todo).
    fn draw_new_entry(&self, draft: Draft, errors: &HashMap<String, String>) {
        let card = Widget::vbox(10).min_width(scale(W_FORM));
        card.append(
            Widget::label("Novo lançamento")
                .class("dr-dialog-title")
                .left(),
        );
        // Recusas que não são de um campo da janela vão no topo.
        let shown = |name: &str| {
            matches!(name, "date" | "description" | "annotation" | "realized")
                || line_of(name).is_some_and(|i| draft.rows.contains(&i))
        };
        let general: Vec<&str> = errors
            .iter()
            .filter(|(name, _)| !shown(name))
            .map(|(_, message)| message.as_str())
            .collect();
        if !general.is_empty() {
            card.append(
                Widget::label(&general.join(" "))
                    .class("dr-error")
                    .wrap()
                    .left(),
            );
        }

        let date = text_field(&from_iso(draft.value("date")), "dd/mm/aaaa");
        let top = Widget::hbox(12);
        top.append(field("Data", date, errors.get("date")));
        top.append(Widget::label("").expand(true, false));
        card.append(top);
        let description = text_field(draft.value("description"), "");
        card.append(field("Descrição", description, errors.get("description")));

        let lines_box = Widget::vbox(2);
        card.append(lines_box);
        let annotation = text_field(draft.value("annotation"), "");
        card.append(field("Observação", annotation, errors.get("annotation")));
        let realized = Widget::check(
            "Realizado (desmarque para só planejar)",
            draft.value("realized") == CHECKED,
            || {},
        );
        card.append(realized.halign(Align::Start));

        let state: Rc<RefCell<Option<FormW>>> = Rc::new(RefCell::new(None));
        SHOWN.with(|shown| *shown.borrow_mut() = Rc::downgrade(&state));
        let save = |again: bool| {
            let (me, state) = (self.me.clone(), Rc::clone(&state));
            move || {
                if let Some(shell) = me.upgrade()
                    && let Some(draft) = state.borrow().as_ref().map(collect)
                {
                    shell.save_new_entry(draft, again);
                }
            }
        };
        let more = {
            let state = Rc::clone(&state);
            action(&self.me, "Mais uma linha", move |shell| {
                shell.add_new_line(&state)
            })
            .class("dr-secondary")
        };
        more.set_sensitive(draft.next < draft.offer.max);
        let buttons = Widget::hbox(8);
        buttons.append(more);
        buttons.append(Widget::label("").expand(true, false));
        buttons.append(
            action(&self.me, "Cancelar", |shell| shell.close_dialog()).class("dr-secondary"),
        );
        let again = save(true);
        buttons.append(Widget::button("Salvar e novo", again).class("dr-secondary"));
        let once = save(false);
        buttons.append(Widget::button("Salvar", once).class("dr-primary"));
        card.append(buttons);

        // Enter num campo de texto salva, como o Enter do formulário da web.
        for entry in [date, description, annotation] {
            let enter = save(false);
            entry.on_activate(enter);
        }
        let rows = draft.rows.clone();
        *state.borrow_mut() = Some(FormW {
            draft,
            date,
            description,
            annotation,
            realized,
            lines_box,
            more,
            lines: Vec::new(),
        });
        for index in rows {
            self.append_new_line(&state, index, errors);
        }
        self.replace_dialog(card, Some(description));
    }

    /// Acrescenta a linha `index` à janela, com os valores do rascunho e os erros dela.
    fn append_new_line(
        &self,
        state: &Rc<RefCell<Option<FormW>>>,
        index: u32,
        errors: &HashMap<String, String>,
    ) {
        let mut guard = state.borrow_mut();
        let Some(form) = guard.as_mut() else { return };
        let draft = &form.draft;
        let name = |prefix: &str| format!("{prefix}{index}");
        let error = |prefix: &str| errors.get(&name(prefix));
        let row = Widget::vbox(0);
        let line = Widget::hbox(8);
        let due = text_field(&from_iso(draft.value(&name("due"))), "dd/mm/aaaa");
        let installment = text_field(draft.value(&name("installment")), "");
        let from = dropdown_of(&draft.offer.accounts, draft.value(&name("from")));
        let amount = text_field(draft.value(&name("amount")), "0,00").align_text(1.0);
        let to = dropdown_of(&draft.offer.accounts, draft.value(&name("to")));
        let memo = text_field(draft.value(&name("memo")), "");
        line.append(fixed(field("Vencimento", due, error("due")), W_DUE));
        line.append(fixed(
            field("Parcela", installment, error("installment")),
            W_INSTALLMENT,
        ));
        line.append(field("Saída", from, error("from")));
        line.append(fixed(field("Valor", amount, error("amount")), W_AMOUNT));
        line.append(field("Entrada", to, error("to")));
        line.append(fixed(field("Item", memo, error("memo")), W_MEMO));

        // O vínculo a projeto: o ícone fica na cor de destaque quando há um, e a dica diz qual.
        let linked = draft.value(&name("lineProject"));
        let tip = if linked.is_empty() {
            "Vincular a projeto".to_owned()
        } else {
            format!("Vinculado: {}", draft.value(&format!("{LOCAL}link{index}")))
        };
        let link = {
            let (me, state) = (self.me.clone(), Rc::clone(state));
            Widget::button(solid::LINK.text(), move || {
                if let Some(shell) = me.upgrade() {
                    let Some(draft) = state.borrow().as_ref().map(collect) else {
                        return;
                    };
                    shell.open_new_link(draft, index);
                }
            })
            .class("dr-icon")
            .class("dr-link")
            .tooltip(&tip)
        };
        if !linked.is_empty() {
            let _ = link.class("dr-linked");
        }
        let remove = {
            let state = Rc::clone(state);
            Widget::button(solid::TRASH_CAN.text(), move || remove_line(&state, index))
                .class("dr-icon")
                .class("dr-danger-icon")
                .class("dr-trash")
                .tooltip("Excluir a linha")
        };
        let icons = Widget::hbox(2);
        icons.append(link);
        icons.append(remove);
        // Sem rótulo, com o mesmo lugar de rótulo e de erro: os ícones ficam na altura dos campos.
        line.append(field("\u{a0}", icons, None).expand(false, false));
        row.append(line);
        // O erro do vínculo (projeto ou item), que não tem campo na linha.
        if let Some(message) = error("lineProject").or_else(|| error("lineItem")) {
            row.append(Widget::label(message).class("dr-error").wrap().left());
        }
        form.lines_box.append(row);
        form.lines.push(LineW {
            index,
            row,
            due,
            installment,
            from,
            amount,
            to,
            memo,
        });
    }

    /// "Mais uma linha": acrescenta uma linha vazia, até o máximo, e leva o foco a ela.
    fn add_new_line(&self, state: &Rc<RefCell<Option<FormW>>>) {
        let index = {
            let mut guard = state.borrow_mut();
            let Some(form) = guard.as_mut() else { return };
            if form.draft.next >= form.draft.offer.max {
                return;
            }
            let index = form.draft.next;
            form.draft.next += 1;
            form.draft.rows.push(index);
            form.more
                .set_sensitive(form.draft.next < form.draft.offer.max);
            index
        };
        self.append_new_line(state, index, &HashMap::new());
        if let Some(due) = state
            .borrow()
            .as_ref()
            .and_then(|form| form.lines.last())
            .map(|line| line.due)
        {
            due.grab_focus();
        }
    }

    /// A janela do vínculo da linha `index`: lê os itens do projeto escolhido e a mostra.
    fn open_new_link(&self, draft: Draft, index: u32) {
        let project = draft.value(&format!("lineProject{index}")).to_owned();
        let item = draft.value(&format!("lineItem{index}")).to_owned();
        self.load_new_link(draft, index, project, item);
    }

    fn load_new_link(&self, draft: Draft, index: u32, project: String, item: String) {
        if project.is_empty() {
            let none = vec![Opt {
                value: String::new(),
                label: "Nenhum item".to_owned(),
            }];
            self.show_new_link(draft, index, &project, &none, &item);
            return;
        }
        let wanted = project.clone();
        self.background(
            move |api| api.project_items(&wanted),
            move |shell, result| match result {
                Ok(items) => shell.show_new_link(draft, index, &project, &items, &item),
                Err(error) => shell.toast(Level::Error, &error.to_string()),
            },
        );
    }

    /// Projeto e item da linha; "Vincular" grava na linha, "Remover vínculo" limpa, "Cancelar" deixa como estava.
    fn show_new_link(&self, draft: Draft, index: u32, project: &str, items: &[Opt], item: &str) {
        let card = Widget::vbox(14).min_width(scale(480));
        card.append(
            Widget::label("Vincular a projeto")
                .class("dr-dialog-title")
                .left(),
        );
        let pick = |options: &[Opt], wanted: &str| {
            let labels: Vec<String> = options.iter().map(|o| o.label.clone()).collect();
            let widget = Widget::dropdown(&labels).expand(true, false);
            widget.set_selected(options.iter().position(|o| o.value == wanted).unwrap_or(0));
            widget
        };
        let projects = Rc::new(draft.offer.projects.clone());
        let items = Rc::new(items.to_vec());
        let project_list = pick(&projects, project);
        let item_list = pick(&items, item);
        item_list.set_sensitive(!project.is_empty());
        card.append(field("Projeto", project_list, None));
        card.append(field("Item do projeto", item_list, None));
        let value = |list: Widget, options: &[Opt]| {
            list.selected()
                .and_then(|position| options.get(position))
                .map(|o| (o.value.clone(), o.label.clone()))
                .unwrap_or_default()
        };
        {
            // Trocar o projeto lê os itens dele; o item escolhido deixa de valer.
            let (me, draft, projects, was) = (
                self.me.clone(),
                draft.clone(),
                Rc::clone(&projects),
                project.to_owned(),
            );
            project_list.on_selected(move || {
                let Some(shell) = me.upgrade() else { return };
                let (chosen, _) = value(project_list, &projects);
                if chosen != was {
                    shell.load_new_link(draft.clone(), index, chosen, String::new());
                }
            });
        }
        let finish = |link: Option<bool>| {
            let (me, draft, projects, items) = (
                self.me.clone(),
                draft.clone(),
                Rc::clone(&projects),
                Rc::clone(&items),
            );
            move || {
                let Some(shell) = me.upgrade() else { return };
                let mut next = draft.clone();
                if let Some(keep) = link {
                    let (project, project_label) = if keep {
                        value(project_list, &projects)
                    } else {
                        Default::default()
                    };
                    let (item, item_label) = if keep && !project.is_empty() {
                        value(item_list, &items)
                    } else {
                        Default::default()
                    };
                    // O texto do item vem com a conta ("Bolo · Despesa › Festa"): na dica, só o nome.
                    let item_name = item_label.split(" · ").next().unwrap_or_default();
                    let label = [
                        project_label.as_str(),
                        if item.is_empty() { "" } else { item_name },
                    ]
                    .into_iter()
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                    next.values.insert(format!("lineProject{index}"), project);
                    next.values.insert(format!("lineItem{index}"), item);
                    next.values.insert(format!("{LOCAL}link{index}"), label);
                }
                shell.draw_new_entry(next, &HashMap::new());
            }
        };
        let buttons = Widget::hbox(8).halign(Align::End);
        buttons.append(Widget::button("Cancelar", finish(None)).class("dr-secondary"));
        buttons
            .append(Widget::button("Remover vínculo", finish(Some(false))).class("dr-secondary"));
        buttons.append(Widget::button("Vincular", finish(Some(true))).class("dr-primary"));
        card.append(buttons);
        self.replace_dialog(card, Some(project_list));
    }

    /// Envia o formulário. Aceito: avisa, a tela atrás se atualiza e a janela fecha ("Salvar e novo": volta limpa, mantendo a
    /// data, a conta de saída, o vínculo da primeira linha e o realizado). Recusado: volta com o digitado e os erros.
    fn save_new_entry(&self, draft: Draft, again: bool) {
        if self.busy.replace(true) {
            return;
        }
        let fields = fields_of(&draft);
        self.background(
            move |api| {
                let pairs: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                api.post("/lancamento", &pairs)
            },
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.toast(written.notice.level, &written.notice.text);
                        if again {
                            let mut values = HashMap::new();
                            for name in ["date", "realized"] {
                                values.insert(name.to_owned(), draft.value(name).to_owned());
                            }
                            if let Some(index) = draft.rows.first() {
                                for prefix in
                                    ["from", "lineProject", "lineItem", &format!("{LOCAL}link")]
                                {
                                    let value = draft.value(&format!("{prefix}{index}")).to_owned();
                                    values.insert(format!("{prefix}0"), value);
                                }
                            }
                            let fresh = Draft {
                                offer: Arc::clone(&draft.offer),
                                values,
                                rows: vec![0],
                                next: 1,
                            };
                            shell.draw_new_entry(fresh, &HashMap::new());
                        } else {
                            shell.close_dialog();
                        }
                        shell.refresh_behind_new_entry();
                    }
                    Err(WriteError::Refused(errors)) => shell.draw_new_entry(draft, &errors),
                    Err(WriteError::Failed(error)) => shell.toast(Level::Error, &error.to_string()),
                }
            },
        );
    }

    /// Depois de gravar: a tela atrás lê de novo o que pode ter mudado (os detalhes de outro lançamento ficam como estão).
    fn refresh_behind_new_entry(&self) {
        if self.entry_open() {
            return;
        }
        match self.screen.get() {
            Screen::Statement | Screen::Installments | Screen::Evolution | Screen::NetWorth => {
                self.refresh_lines();
            }
            Screen::Accounts | Screen::Projects => self.reload(),
            _ => {}
        }
    }
}

impl Shell {
    /// Conferência visual (`DRACMA_SNAPSHOT_STEP`): `entry-new` abre a janela; `entry-new-lines`, com mais duas linhas;
    /// `entry-new-link`, a janela do vínculo da primeira linha;
    /// `entry-new-errors` envia o formulário vazio (recusado: nada é gravado) para mostrar os erros ao lado dos campos.
    pub(crate) fn new_entry_snapshot(&self, step: &str) {
        self.open_new_entry();
        let (me, step) = (self.me.clone(), step.to_owned());
        br_commons::gui::gtk::after(300, move || {
            let Some(shell) = me.upgrade() else { return };
            let dialog = SHOWN.with(|shown| shown.borrow().upgrade());
            match (step.as_str(), dialog) {
                ("entry-new-lines", Some(state)) => {
                    shell.add_new_line(&state);
                    shell.add_new_line(&state);
                }
                ("entry-new-link", Some(state)) => {
                    if let Some(draft) = state.borrow().as_ref().map(collect) {
                        shell.open_new_link(draft, 0);
                    }
                }
                ("entry-new-errors", Some(state)) => {
                    shell.add_new_line(&state);
                    if let Some(draft) = state.borrow().as_ref().map(collect) {
                        shell.save_new_entry(draft, false);
                    }
                }
                _ => {}
            }
        });
    }
}

/// O formulário como está na tela: os campos digitados por cima do rascunho.
fn collect(form: &FormW) -> Draft {
    let mut draft = form.draft.clone();
    let values = &mut draft.values;
    values.insert("date".to_owned(), form.date.entry_text());
    values.insert("description".to_owned(), form.description.entry_text());
    values.insert("annotation".to_owned(), form.annotation.entry_text());
    let realized = if form.realized.checked() { CHECKED } else { "" };
    values.insert("realized".to_owned(), realized.to_owned());
    for line in form
        .lines
        .iter()
        .filter(|line| draft.rows.contains(&line.index))
    {
        let i = line.index;
        values.insert(format!("due{i}"), line.due.entry_text());
        values.insert(format!("installment{i}"), line.installment.entry_text());
        values.insert(format!("from{i}"), chosen(line.from, &draft.offer.accounts));
        values.insert(format!("amount{i}"), line.amount.entry_text());
        values.insert(format!("to{i}"), chosen(line.to, &draft.offer.accounts));
        values.insert(format!("memo{i}"), line.memo.entry_text());
    }
    draft
}

/// Tira a linha `index` da janela: some da tela e deixa de ser enviada (o servidor pula o índice que não veio).
fn remove_line(state: &Rc<RefCell<Option<FormW>>>, index: u32) {
    let mut guard = state.borrow_mut();
    let Some(form) = guard.as_mut() else { return };
    form.draft.rows.retain(|i| *i != index);
    if let Some(line) = form.lines.iter().find(|line| line.index == index) {
        line.row.set_visible(false);
    }
}

#[cfg(test)]
mod tests {
    use super::{Draft, Offer, fields_of, from_iso, line_of, to_iso};
    use std::collections::HashMap;
    use std::sync::Arc;

    #[test]
    fn dates_go_as_the_server_reads() {
        assert_eq!(to_iso("9/12/2026"), "2026-12-09");
        assert_eq!(to_iso(" 2026-12-09 "), "2026-12-09");
        assert_eq!(to_iso("ontem"), "ontem");
        assert_eq!(from_iso("2026-12-09"), "09/12/2026");
        assert_eq!(from_iso(""), "");
    }

    #[test]
    fn only_the_fields_of_a_line_have_an_index() {
        assert_eq!(line_of("amount3"), Some(3));
        assert_eq!(line_of("lineItem12"), Some(12));
        assert_eq!(line_of("date"), None);
        assert_eq!(line_of("description"), None);
    }

    #[test]
    fn removed_lines_and_local_values_are_not_sent() {
        let draft = Draft {
            offer: Arc::new(Offer {
                accounts: Vec::new(),
                projects: Vec::new(),
                max: 9,
            }),
            values: HashMap::from([
                ("date".to_owned(), "09/12/2026".to_owned()),
                ("amount0".to_owned(), "1,00".to_owned()),
                ("amount1".to_owned(), "2,00".to_owned()),
                ("due2".to_owned(), "10/01/2027".to_owned()),
                ("_link0".to_owned(), "Festa".to_owned()),
            ]),
            rows: vec![0, 2],
            next: 3,
        };
        let fields = fields_of(&draft);
        let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["amount0", "date", "due2", "lines"]);
        assert!(fields.contains(&("date".to_owned(), "2026-12-09".to_owned())));
        assert!(fields.contains(&("due2".to_owned(), "2027-01-10".to_owned())));
        assert!(fields.contains(&("lines".to_owned(), "3".to_owned())));
    }
}
