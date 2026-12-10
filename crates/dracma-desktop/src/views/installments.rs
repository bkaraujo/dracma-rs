//! A tela Parcelamentos (`/parcelamentos`): as compras parceladas com parcela no mês do período, cada linha com o selo da
//! parcela (`3/12`), e acima os totais: quantas transações, o total do mês e o que falta pagar (`installments.js` da web).
//!
//! A tabela é a mesma do extrato; clicar numa linha abre o lançamento, e o Voltar dele traz de volta a esta tela.

use crate::client::{Installments, Money};
use crate::screen::Screen;
use crate::shell::Shell;
use br_commons::gui::gtk::{Align, Widget};
use br_commons::warn;

/// Um total: rótulo pequeno e o valor, com a cor do sinal.
fn total(label: &str, value: &Widget) -> Widget {
    let card = Widget::vbox(2)
        .class("dr-card")
        .class("dr-plain")
        .class("dr-fact")
        .expand(true, false);
    card.append(
        Widget::label(label)
            .class("dr-muted")
            .class("dr-small")
            .left(),
    );
    card.append(*value);
    card
}

/// O valor de um total, à esquerda do cartão, com a cor do total (`dr-t-*`).
fn money(money: &Money, tone: &str) -> Widget {
    Widget::label(&money.text)
        .class("dr-amount")
        .class(tone)
        .halign(Align::Start)
}

impl Shell {
    /// Entrada na tela, F5 e troca de mês: lê os parcelamentos do mês do período.
    pub(crate) fn load_installments(&self) {
        self.actions.clear();
        self.entry_edit.borrow_mut().close();
        self.plain_head();
        self.title.set_text(Screen::Installments.label());
        self.body.clear();
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let generation = self.generation.get();
        let month = self.period_token();
        self.background(
            move |api| api.installments(&month),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                match result {
                    Ok(view) => shell.draw_installments(&view),
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.body.clear();
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    /// Lê de novo a lista da tela atual depois de uma mudança (exclusão): o extrato, mantendo a seleção, ou os parcelamentos.
    pub(crate) fn refresh_lines(&self) {
        let screen = self.screen.get();
        if screen == Screen::Installments {
            self.load_installments();
        } else if matches!(screen, Screen::Evolution | Screen::NetWorth) {
            self.close_dialog();
            self.load_report();
        } else {
            let address = self.statement.borrow().address.clone();
            self.fetch_statement(address, false);
        }
    }

    /// Desenha a legenda do mês, os cinco totais e a tabela (que rola sozinha, com a própria barra).
    fn draw_installments(&self, view: &Installments) {
        self.body.clear();
        // Como no extrato: a página fica parada; só a tabela rola.
        self.scroller.set_vertical_scroll(false);
        self.body
            .append(Widget::label(&view.caption).class("dr-muted").left());
        let totals = Widget::hbox(12);
        totals.append(total(
            "Transações parceladas",
            &Widget::label(&view.count)
                .class("dr-amount")
                .class("dr-t-count")
                .left(),
        ));
        totals.append(total("Total que entrou", &money(&view.entered, "dr-t-in")));
        totals.append(total("Total que saiu", &money(&view.left, "dr-t-out")));
        totals.append(total(
            "Total do mês",
            &money(&view.month_total, "dr-t-month"),
        ));
        totals.append(total("Total a pagar", &money(&view.to_pay, "dr-t-rest")));
        self.body.append(totals);
        let table = crate::views::statement::lines_table(&self.me, &view.lines, &view.empty);
        self.body
            .append(Widget::scrolled_bar(table).expand(true, true));
    }
}
