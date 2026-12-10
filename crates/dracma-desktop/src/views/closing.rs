//! O fechamento de posição (de mês): o cadeado ao lado da marca, na barra lateral, e a janela que fecha ou reabre.
//!
//! Como o cabeçalho da web (`layout.js`, `LayoutApi.java`): `GET /api/fechamento` diz se a posição está fechada, até que mês
//! e o que isso significa; `POST /api/fechamento` fecha até o mês `mes` (`2026-10`) ou, com `reabrir`, reabre. Até o fim do
//! mês fechado nenhum lançamento pode ser incluído, alterado ou excluído: as telas leem de novo e mostram as ações bloqueadas
//! com o motivo (o servidor manda o `locked` de cada linha).

use crate::client::{Api, ApiError, Level, WriteError, text_of};
use crate::shell::{Shell, action};
use crate::views::accounts::{field, general_error};
use br_commons::chrono::{self, YearMonth};
use br_commons::font_awesome::solid;
use br_commons::gui::gtk::{Align, Widget};
use br_commons::locale::Locale;
use br_commons::locale::formats::Formats;
use br_commons::warn;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// O campo do mês, como a web envia.
const MONTH: &str = "mes";
/// O campo que pede a reabertura.
const REOPEN: &str = "reabrir";
/// Anos antes e depois do mês escolhido na lista de anos da janela.
const YEARS_BEFORE: i32 = 10;
const YEARS_AFTER: i32 = 5;

/// O cadeado da barra lateral: aberto e discreto; fechado, destacado e com o mês (`2026/10`).
#[derive(Clone, Copy)]
pub(crate) struct Lock {
    /// O botão, posto ao lado da marca.
    pub(crate) button: Widget,
    icon: Widget,
    month: Widget,
}

/// O que a janela mostra: se está fechada, o mês do campo e a explicação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Closing {
    closed: bool,
    month: Option<YearMonth>,
    explanation: String,
}

/// `2026-10` (ou `2026/10`) como mês.
fn parse_month(text: &str) -> Option<YearMonth> {
    let (year, month) = text.trim().split_once(['-', '/'])?;
    YearMonth::new(year.parse().ok()?, month.parse().ok()?)
}

/// O mês como o cadeado mostra: `2026/10`.
fn label(month: YearMonth) -> String {
    format!("{:04}/{:02}", month.year(), month.month())
}

/// O mês como o servidor recebe: `2026-10`.
fn wire(month: YearMonth) -> String {
    format!("{:04}-{:02}", month.year(), month.month())
}

/// A dica do cadeado (`forms.ledger.open_hint` / `closed_hint`).
fn hint(closed: Option<YearMonth>) -> String {
    closed.map_or_else(
        || "Posição aberta. Fechar posição".to_owned(),
        |month| format!("Posição fechada até {}. Mudar ou reabrir", label(month)),
    )
}

/// `GET /api/fechamento` no mês do período (o mês sugerido quando a posição está aberta).
fn read(api: &Api, period: &str) -> Result<Closing, ApiError> {
    let tree = api.get_with("/fechamento", &[("Periodo", period)])?;
    Ok(Closing {
        closed: text_of(Some(&tree), "closed") == "true",
        month: parse_month(&text_of(Some(&tree), "month")),
        explanation: text_of(Some(&tree), "explanation"),
    })
}

/// O cadeado, ainda aberto; [`Shell::load_lock`] o acerta com o servidor.
pub(crate) fn lock_button(weak: &Weak<Shell>) -> Lock {
    let icon = Widget::label(solid::UNLOCK.text()).class("dr-fa");
    let month = Widget::label("");
    month.set_visible(false);
    let row = Widget::hbox(6).halign(Align::Center);
    row.append(icon);
    row.append(month);
    let me = weak.clone();
    let button = Widget::button_with(row, move || {
        if let Some(shell) = me.upgrade() {
            shell.open_closing();
        }
    })
    .flat()
    .class("dr-lock")
    .valign(Align::Center)
    .tooltip(&hint(None));
    Lock {
        button,
        icon,
        month,
    }
}

impl Lock {
    /// Mostra a posição fechada até `closed`, ou aberta.
    fn show(self, closed: Option<YearMonth>) {
        let glyph = if closed.is_some() {
            solid::LOCK
        } else {
            solid::UNLOCK
        };
        self.icon.set_text(glyph.text());
        self.month.set_text(&closed.map(label).unwrap_or_default());
        self.month.set_visible(closed.is_some());
        if closed.is_some() {
            let _ = self.button.class("dr-on");
        } else {
            self.button.remove_class("dr-on");
        }
        let _ = self.button.tooltip(&hint(closed));
    }
}

impl Shell {
    /// Lê a posição no servidor e acerta o cadeado (falhando, ele fica como está).
    pub(crate) fn load_lock(&self) {
        let period = self.period_token();
        self.background(
            move |api| read(&api, &period),
            |shell, result| match result {
                Ok(closing) => shell.lock.show(closing.month.filter(|_| closing.closed)),
                Err(error) => warn!("falha ao ler o fechamento: {error}"),
            },
        );
    }

    /// O clique no cadeado: lê a posição e abre a janela.
    pub(crate) fn open_closing(&self) {
        let period = self.period_token();
        self.background(
            move |api| read(&api, &period),
            |shell, result| match result {
                Ok(closing) => {
                    shell.lock.show(closing.month.filter(|_| closing.closed));
                    let month = closing.month;
                    shell.show_closing(&Rc::new(closing), month, &HashMap::new());
                }
                Err(error) => shell.toast(Level::Error, &error.to_string()),
            },
        );
    }

    /// A janela: a explicação, o mês até onde fechar e os botões (fechada: mudar e reabrir). `month`: o escolhido;
    /// `errors`: as recusas do servidor, ao lado do campo.
    fn show_closing(
        &self,
        closing: &Rc<Closing>,
        month: Option<YearMonth>,
        errors: &HashMap<String, String>,
    ) {
        let card = Widget::vbox(14).min_width(crate::shell::scale(480));
        card.append(
            Widget::label(if closing.closed {
                "Posição fechada"
            } else {
                "Fechar posição"
            })
            .class("dr-dialog-title")
            .left(),
        );
        card.append(Widget::label(&closing.explanation).wrap().left());
        general_error(card, errors);

        let chosen = month.unwrap_or_else(|| chrono::time::today().year_month());
        let formats = Formats::new(Locale::PtBr);
        let months: Vec<String> = (1..=12_u8).map(|m| formats.month_name(m)).collect();
        let years: Vec<i32> =
            (chosen.year() - YEARS_BEFORE..=chosen.year() + YEARS_AFTER).collect();
        let month_pick = Widget::dropdown(&months).expand(true, false);
        month_pick.set_selected(usize::from(chosen.month() - 1));
        let year_pick = Widget::dropdown(&years.iter().map(i32::to_string).collect::<Vec<_>>())
            .min_width(crate::shell::scale(110));
        year_pick.set_selected(usize::try_from(YEARS_BEFORE).unwrap_or(0));
        let pair = Widget::hbox(8);
        pair.append(month_pick);
        pair.append(year_pick);
        card.append(field("Fechar até", pair, errors.get(MONTH)));

        let picked: Rc<dyn Fn() -> Option<YearMonth>> = Rc::new(move || {
            let year = year_pick.selected().and_then(|i| years.get(i).copied())?;
            let month = u8::try_from(month_pick.selected()? + 1).ok()?;
            YearMonth::new(year, month)
        });
        let row = Widget::hbox(8).halign(Align::End);
        row.append(
            action(&self.me, "Cancelar", |shell| shell.close_dialog()).class("dr-secondary"),
        );
        if closing.closed {
            let (me, closing, picked) = (self.me.clone(), Rc::clone(closing), Rc::clone(&picked));
            row.append(
                Widget::button("Reabrir posição", move || {
                    if let Some(shell) = me.upgrade() {
                        shell.send_closing(&closing, picked(), true);
                    }
                })
                .class("dr-secondary"),
            );
        }
        let (me, sent) = (self.me.clone(), Rc::clone(closing));
        let main = Widget::button(
            if closing.closed {
                "Mudar fechamento"
            } else {
                "Fechar posição"
            },
            move || {
                if let Some(shell) = me.upgrade() {
                    shell.send_closing(&sent, picked(), false);
                }
            },
        )
        .class("dr-primary");
        row.append(main);
        card.append(row);
        self.replace_dialog(card, Some(month_pick));
    }

    /// Fecha até `month` ou reabre; aceito, o cadeado muda e a tela lê de novo; recusado, a janela volta com o motivo.
    fn send_closing(&self, closing: &Rc<Closing>, month: Option<YearMonth>, reopen: bool) {
        if self.busy.replace(true) {
            return;
        }
        let fields: Vec<(&'static str, String)> = if reopen {
            vec![(REOPEN, "1".to_owned())]
        } else {
            vec![(MONTH, month.map(wire).unwrap_or_default())]
        };
        let kept = closing.as_ref().clone();
        self.background(
            move |api| {
                let fields: Vec<(&str, &str)> =
                    fields.iter().map(|(k, v)| (*k, v.as_str())).collect();
                api.post("/fechamento", &fields)
            },
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        shell.close_dialog();
                        shell.toast(written.notice.level, &written.notice.text);
                        shell.lock.show(if reopen { None } else { month });
                        if written.reload {
                            shell.reload();
                        }
                    }
                    Err(WriteError::Refused(errors)) => {
                        shell.show_closing(&Rc::new(kept), month, &errors);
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
    use super::*;

    #[test]
    fn reads_and_writes_the_month_as_the_server_does() {
        let month = parse_month("2026-10").expect("mês");
        assert_eq!(wire(month), "2026-10");
        assert_eq!(label(month), "2026/10");
        assert_eq!(parse_month("2026/03").map(wire).as_deref(), Some("2026-03"));
        assert_eq!(parse_month("outubro"), None);
    }

    #[test]
    fn the_hint_says_how_far_it_is_closed() {
        assert_eq!(hint(None), "Posição aberta. Fechar posição");
        assert_eq!(
            hint(YearMonth::new(2026, 10)),
            "Posição fechada até 2026/10. Mudar ou reabrir"
        );
    }
}
