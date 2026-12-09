//! A tela Extrato (`/extrato`): à esquerda as contas que geram extrato, por tipo, com caixa de seleção; à direita, no mês do
//! período, o resumo (realizado e realizado + planejado) e os lançamentos das contas marcadas (`statement.js` da web).
//!
//! O endereço da seleção é o que a API usa: os ids das contas marcadas, 16 bytes cada, em base64 URL-safe sem preenchimento; nenhuma, `0`.
//! Marcar ou desmarcar lê só o extrato (a lista de contas fica como está), com espera de 300 ms para juntar cliques seguidos.

use crate::api::{Badge, Ledger, Line, Mark, Money, StatementView, Summary};
use crate::shell::Shell;
use br_commons::crypto::base64_encode;
use br_commons::gui::gtk::{self, Align, Widget};
use br_commons::warn;
use std::rc::Weak;

/// Endereço da API sem seleção: as contas padrão.
pub const DEFAULT_ADDRESS: &str = "/extrato";

/// O estado da tela: o endereço da seleção, as caixas e o painel do extrato.
#[derive(Default)]
pub struct StatementUi {
    pub(crate) address: String,
    picks: Vec<(String, Widget)>,
    pane: Option<Widget>,
    /// Muda a cada pedido de leitura: a espera de um pedido antigo não vale.
    version: u64,
    /// Uma marcação feita pelo programa (clique no nome) não pede leitura por si.
    silent: bool,
}

impl StatementUi {
    /// O id da primeira conta da lista (ajuda de conferência visual).
    pub(crate) fn first_id(&self) -> Option<String> {
        self.picks.first().map(|(id, _)| id.clone())
    }
}

/// O endereço (`/extrato/{código}`) das contas `ids`, na ordem dada.
pub fn address_of(ids: &[&str]) -> String {
    if ids.is_empty() {
        return "/extrato/0".to_owned();
    }
    let mut bytes = Vec::with_capacity(ids.len() * 16);
    for id in ids {
        let hex: Vec<u8> = id.bytes().filter(|b| *b != b'-').collect();
        for pair in hex.chunks(2) {
            let text = std::str::from_utf8(pair).unwrap_or("0");
            bytes.push(u8::from_str_radix(text, 16).unwrap_or(0));
        }
    }
    let code = base64_encode(&bytes)
        .trim_end_matches('=')
        .replace('+', "-")
        .replace('/', "_");
    format!("/extrato/{code}")
}

/// Uma célula de largura fixa; `end` alinha o texto à direita.
fn cell(content: Widget, width: i32) -> Widget {
    let cell = Widget::hbox(0)
        .min_width(crate::shell::scale(width))
        .expand(false, false);
    cell.append(content);
    cell
}

/// O valor, com a cor do sinal: saída em vermelho, entrada em verde, zero apagado.
pub(crate) fn amount(money: &Money) -> Widget {
    let label = Widget::label(&money.text)
        .class("dr-amount")
        .halign(Align::End)
        .expand(true, false);
    if money.zero {
        label.class("dr-muted")
    } else if money.negative {
        label.class("dr-neg")
    } else {
        label.class("dr-pos")
    }
}

/// Um resumo: título e os quatro valores lado a lado.
fn summary(title: &str, part: &Summary) -> Widget {
    let card = Widget::vbox(6).class("dr-card").expand(true, false);
    card.append(Widget::label(title).class("dr-field-label"));
    let row = Widget::hbox(16);
    for (name, money) in [
        ("Saldo inicial", &part.opening),
        ("Entradas", &part.increases),
        ("Saídas", &part.decreases),
        ("Saldo final", &part.closing),
    ] {
        let term = Widget::vbox(2).expand(true, false);
        term.append(
            Widget::label(name)
                .class("dr-muted")
                .class("dr-small")
                .left(),
        );
        term.append(amount(money).halign(Align::Start));
        row.append(term);
    }
    card.append(row);
    card
}

/// A linha de um lançamento: data, conta, descrição (contrapartes, selos e a descrição pequena) e valor.
fn line_row(me: &Weak<Shell>, line: &Line, edit: bool) -> Widget {
    let row = Widget::hbox(8).class("dr-line");
    if line.planned {
        let _ = row.class("dr-planned");
    }
    row.append(cell(Widget::label(&line.day).left(), 96));
    row.append(cell(Widget::label(&line.own).left(), 190));
    let text = Widget::vbox(2).expand(true, false);
    let head = Widget::hbox(6);
    // Várias contrapartes (o servidor as junta com vírgula): uma por linha, uma abaixo da outra.
    let names = Widget::vbox(0).expand(false, false);
    for part in line
        .counterparts
        .as_deref()
        .unwrap_or("Interno")
        .split(", ")
    {
        names.append(Widget::label(part).left().wrap());
    }
    head.append(names);
    if let Some(badge) = &line.badge {
        head.append(badge_chip(badge));
    }
    match line.reversal.as_deref() {
        Some("whole") => head.append(
            Widget::label("Estornada")
                .class("dr-chip")
                .valign(Align::Center),
        ),
        Some(_) => head.append(
            Widget::label("Estorno parcial")
                .class("dr-chip")
                .valign(Align::Center),
        ),
        None => {}
    }
    if line.planned {
        head.append(
            Widget::label("Planejado")
                .class("dr-chip")
                .valign(Align::Center),
        );
    }
    if let Some(project) = &line.project {
        head.append(
            Widget::label(&format!("◆ {project}"))
                .class("dr-chip")
                .tooltip(&format!("Projeto {project}"))
                .valign(Align::Center),
        );
    }
    text.append(head);
    text.append(
        Widget::label(&line.description)
            .class("dr-muted")
            .class("dr-small")
            .left()
            .wrap(),
    );
    row.append(text);
    row.append(cell(amount(&line.value), 130));
    row.append(line_actions(me, line, edit));
    // A linha toda abre o lançamento (os ícones têm o próprio clique).
    let (weak, id) = (me.clone(), line.id.clone());
    row.on_press(move || {
        if let Some(shell) = weak.upgrade() {
            shell.open_entry(&id);
        }
    });
    let _ = row.class("dr-clickable");
    row
}

/// O selo da parcela, como na web: a primeira (compra começando) em verde com ▶, a última (acabando) em vermelho com ■,
/// as do meio com borda tracejada.
fn badge_chip(badge: &Badge) -> Widget {
    let (text, class) = match badge.mark {
        Mark::First => (format!("▶ {}", badge.label), "dr-chip-first"),
        Mark::Last => (format!("■ {}", badge.label), "dr-chip-last"),
        Mark::Middle => (badge.label.clone(), "dr-chip-mid"),
    };
    let chip = Widget::label(&text)
        .class("dr-chip")
        .class(class)
        .valign(Align::Center);
    if badge.hint.is_empty() {
        chip
    } else {
        chip.tooltip(&badge.hint)
    }
}

/// Os ícones de uma linha: editar (só se `edit`; o extrato não o mostra) e excluir; bloqueados (e com o motivo na dica) quando a posição está fechada.
fn line_actions(me: &Weak<Shell>, line: &Line, edit: bool) -> Widget {
    let box_ = Widget::hbox(2)
        .min_width(if edit { 64 } else { 32 })
        .expand(false, false);
    let reason = line.locked.clone().unwrap_or_default();
    let edit_tip = format!("Editar lançamento \"{}\"", line.description);
    let delete_tip = format!("Excluir lançamento \"{}\"", line.description);
    let open = |glyph: &str, tip: &str, enabled: bool, run: Box<dyn Fn(&Shell)>| {
        let weak = me.clone();
        let button = Widget::button(glyph, move || {
            if let Some(shell) = weak.upgrade() {
                run(&shell);
            }
        })
        .class("dr-icon")
        .tooltip(if enabled { tip } else { &reason });
        button.set_sensitive(enabled);
        button
    };
    let editable = line.actions == "all" || line.actions == "edit";
    let id = line.id.clone();
    if edit {
        box_.append(
            open(
                crate::ui::EDIT,
                &edit_tip,
                editable,
                Box::new(move |shell| shell.open_entry(&id)),
            )
            .class("dr-edit"),
        );
    }
    let deletable = line.actions == "all";
    let id = line.id.clone();
    let delete = open(
        crate::ui::TRASH,
        &delete_tip,
        deletable,
        Box::new(move |shell| shell.open_entry_deletion(&id)),
    )
    .class("dr-danger-icon")
    .class("dr-trash");
    box_.append(delete);
    box_
}

/// A tabela de lançamentos (cabeçalho, linhas ou a mensagem de vazio); serve ao extrato e aos parcelamentos. `edit`: mostra
/// o ícone de editar (os parcelamentos sim; o extrato não, pois clicar na linha já abre o lançamento).
pub(crate) fn lines_table(me: &Weak<Shell>, lines: &[Line], empty: &str, edit: bool) -> Widget {
    let table = Widget::vbox(0).class("dr-card").class("dr-lines");
    let head = Widget::hbox(8).class("dr-line-head");
    head.append(cell(Widget::label("DATA").left(), 96));
    head.append(cell(Widget::label("CONTA").left(), 190));
    head.append(Widget::label("DESCRIÇÃO").left().expand(true, false));
    head.append(cell(
        Widget::label("VALOR")
            .halign(Align::End)
            .expand(true, false),
        130,
    ));
    table.append(head);
    if lines.is_empty() {
        table.append(Widget::label(empty).class("dr-muted").left());
    }
    for line in lines {
        table.append(line_row(me, line, edit));
    }
    table
}

/// O painel do extrato: os dois resumos e a tabela, ou o aviso de nenhuma conta marcada.
fn fill_pane(me: &Weak<Shell>, pane: Widget, ledger: Option<&Ledger>) {
    pane.clear();
    let Some(ledger) = ledger else {
        pane.append(Widget::label("Nenhuma conta selecionada.").class("dr-muted"));
        return;
    };
    let summaries = Widget::hbox(12);
    summaries.append(summary("Realizado", &ledger.realized));
    summaries.append(summary("Realizado + planejado", &ledger.projected));
    pane.append(summaries);

    let table = lines_table(me, &ledger.lines, &ledger.empty, false);
    // A tabela rola sozinha, com a própria barra (a página do extrato não rola).
    pane.append(Widget::scrolled_bar(table).expand(true, true));
}

impl Shell {
    /// Entrada na tela, F5 e troca de mês: lê de novo o extrato, mantendo a seleção.
    pub(crate) fn load_statement(&self) {
        self.actions.clear();
        self.entry_edit.borrow_mut().close();
        self.plain_head();
        self.title
            .set_text(crate::screen::Screen::Statement.label());
        self.body.clear();
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let address = {
            let state = self.statement.borrow();
            if state.address.is_empty() {
                DEFAULT_ADDRESS.to_owned()
            } else {
                state.address.clone()
            }
        };
        self.fetch_statement(address, true);
    }

    /// Lê `address` no mês do período. `whole`: redesenha a tela; senão, só o painel do extrato.
    pub(crate) fn fetch_statement(&self, address: String, whole: bool) {
        let generation = self.generation.get();
        let month = self.period_token();
        self.background(
            move |api| api.statement(&address, &month),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(view) if whole => shell.draw_statement(&view),
                    Ok(view) => shell.draw_ledger(&view),
                    Err(error) if whole => {
                        warn!("falha na API: {error}");
                        shell.body.clear();
                        shell.error_banner(&error);
                    }
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.toast(crate::api::Level::Error, &error.to_string());
                    }
                }
            },
        );
    }

    /// A tela inteira: lista de contas à esquerda, extrato à direita.
    fn draw_statement(&self, view: &StatementView) {
        self.body.clear();
        if view.groups.is_empty() {
            self.body.append(
                Widget::label("Nenhuma conta de um tipo que gera extrato.").class("dr-muted"),
            );
            return;
        }
        let side = Widget::vbox(10)
            .class("dr-card")
            .class("dr-picks")
            .min_width(250)
            .expand(false, false);
        let mut picks = Vec::new();
        for group in &view.groups {
            side.append(Widget::label(&group.kind).class("dr-statement-type").left());
            for pick in &group.accounts {
                let row = Widget::hbox(2);
                let me = self.me.clone();
                let check = Widget::check("", pick.checked, move || {
                    if let Some(shell) = me.upgrade() {
                        shell.statement_toggled();
                    }
                })
                .tooltip(&format!("Mostrar {} junto", pick.name));
                row.append(check);
                let (me, id) = (self.me.clone(), pick.id.clone());
                let name = Widget::button(&pick.name, move || {
                    if let Some(shell) = me.upgrade() {
                        shell.statement_only(&id);
                    }
                })
                .flat()
                .left()
                .class("dr-account-name")
                .expand(true, false)
                .tooltip(&format!("Mostrar só {}", pick.name));
                row.append(name);
                side.append(row);
                picks.push((pick.id.clone(), check));
            }
        }
        let pane = Widget::vbox(12).expand(true, true);
        fill_pane(&self.me, pane, view.ledger.as_ref());
        // Como na web: a página fica parada; a lista de contas e a tabela rolam cada uma na sua barra.
        let columns = Widget::hbox(16).expand(true, true);
        columns.append(Widget::scrolled_bar(side).expand(false, true));
        columns.append(pane);
        self.body.append(columns);
        self.scroller.set_vertical_scroll(false);
        let mut state = self.statement.borrow_mut();
        state.address = view.address.clone();
        state.picks = picks;
        state.pane = Some(pane);
    }

    /// Só o painel do extrato (a lista de contas fica como a pessoa deixou).
    fn draw_ledger(&self, view: &StatementView) {
        let pane = {
            let mut state = self.statement.borrow_mut();
            state.address = view.address.clone();
            state.pane
        };
        if let Some(pane) = pane {
            fill_pane(&self.me, pane, view.ledger.as_ref());
        }
    }

    /// O endereço das contas marcadas agora, na ordem da lista.
    fn selected_address(&self) -> String {
        let state = self.statement.borrow();
        let ids: Vec<&str> = state
            .picks
            .iter()
            .filter(|(_, check)| check.checked())
            .map(|(id, _)| id.as_str())
            .collect();
        address_of(&ids)
    }

    /// Uma caixa mudou: lê o extrato depois de 300 ms sem outra mudança.
    fn statement_toggled(&self) {
        let version = {
            let mut state = self.statement.borrow_mut();
            if state.silent {
                return;
            }
            state.version += 1;
            state.version
        };
        let me = self.me.clone();
        gtk::after(300, move || {
            if let Some(shell) = me.upgrade()
                && shell.statement.borrow().version == version
            {
                let address = shell.selected_address();
                shell.fetch_statement(address, false);
            }
        });
    }

    /// O nome de uma conta: mostra só ela (as outras caixas desmarcam).
    pub(crate) fn statement_only_pub(&self, id: &str) {
        self.statement_only(id);
    }

    fn statement_only(&self, id: &str) {
        let picks: Vec<(String, Widget)> = {
            let mut state = self.statement.borrow_mut();
            state.silent = true;
            state.version += 1;
            state.picks.clone()
        };
        for (pick, check) in picks {
            check.set_checked(pick == id);
        }
        self.statement.borrow_mut().silent = false;
        self.fetch_statement(address_of(&[id]), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_follows_the_web_encoding() {
        // Os valores vêm do `href` que o servidor devolve para cada conta.
        assert_eq!(
            address_of(&["edfcf562-4f03-4fc3-9c55-1018b799c8a6"]),
            "/extrato/7fz1Yk8DT8OcVRAYt5nIpg"
        );
        assert_eq!(
            address_of(&["d3349546-c51e-471b-aec1-6f5b1ebb2a15"]),
            "/extrato/0zSVRsUeRxuuwW9bHrsqFQ"
        );
        assert_eq!(address_of(&[]), "/extrato/0");
    }
}
