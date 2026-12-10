//! A tela Configuração: onde o app lê (Info), o arquivo carregado (Settings) e os tempos da interface (Toast).

use crate::client::{Level, Settings, WriteError};
use crate::shell::{FontArea, Shell, action, scale};
use crate::ui::{HIGHLIGHT_SECONDS, TOAST_SECONDS, W_SETTING};
use crate::views::accounts::{field, general_error};
use br_commons::gui::gtk::{Align, Widget};
use br_commons::warn;
use std::collections::HashMap;
use std::rc::Rc;

/// As abas da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    /// Endereço do servidor.
    Info,
    /// O arquivo de configuração carregado e o conteúdo dele.
    File,
    /// Tempos do aviso e do destaque.
    Toast,
}

impl SettingsTab {
    /// Na ordem em que aparecem.
    const ALL: [Self; 3] = [Self::Info, Self::File, Self::Toast];

    fn label(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::File => "Settings",
            Self::Toast => "Toast",
        }
    }
}

impl Shell {
    /// Guarda os tempos que o servidor declara.
    fn take_times(&self, settings: &Settings) {
        self.toast_seconds
            .set(settings.seconds("aviso", TOAST_SECONDS));
        self.highlight_seconds
            .set(settings.seconds("destaque", HIGHLIGHT_SECONDS));
    }

    /// Lê os tempos ao abrir o aplicativo (sem tela): falha não incomoda, valem os padrões.
    pub(crate) fn load_times(&self) {
        self.background(
            |api| api.settings(),
            |shell, result| {
                if let Ok(settings) = result {
                    shell.take_times(&settings);
                }
            },
        );
    }

    /// A página: abas no alto; Info e Settings não dependem do servidor, Toast carrega a configuração.
    pub(crate) fn settings_page(&self) {
        self.draw_tabs();
        match self.settings_tab.get() {
            SettingsTab::Info => return self.info_tab(),
            SettingsTab::File => return self.file_tab(),
            SettingsTab::Toast => {}
        }
        self.body
            .append(Widget::label("Carregando…").class("dr-muted"));
        let generation = self.generation.get();
        self.background(
            |api| api.settings(),
            move |shell, result| {
                if shell.generation.get() != generation {
                    return;
                }
                shell.draw_tabs();
                match result {
                    Ok(settings) => {
                        shell.take_times(&settings);
                        let values = settings.values.clone();
                        shell.settings_form(&settings, &values, &HashMap::new());
                    }
                    Err(error) => {
                        warn!("falha na API: {error}");
                        shell.error_banner(&error);
                    }
                }
            },
        );
    }

    /// Limpa o corpo e desenha a barra de abas, com a atual em destaque.
    fn draw_tabs(&self) {
        self.body.clear();
        let bar = Widget::hbox(4).class("dr-tabs").halign(Align::Start);
        for tab in SettingsTab::ALL {
            let button = action(&self.me, tab.label(), move |shell| {
                if shell.settings_tab.get() != tab {
                    shell.settings_tab.set(tab);
                    shell.settings_page();
                }
            })
            .class("dr-tab");
            if tab == self.settings_tab.get() {
                let _ = button.class("dr-on");
            }
            bar.append(button);
        }
        self.body.append(bar);
    }

    /// Aba Settings: o arquivo carregado e o texto dele, com os segredos mascarados.
    fn file_tab(&self) {
        let card = Widget::vbox(10).class("dr-settings");
        card.append(
            Widget::label(&crate::prefs::file_text())
                .class("dr-field-label")
                .selectable()
                .left(),
        );
        let content = crate::prefs::file_content()
            .unwrap_or_else(|error| format!("Não foi possível ler o arquivo: {error}"));
        card.append(Widget::label(&content).class("dr-file").selectable().left());
        self.body.append(card);
    }

    /// Aba Info: onde o aplicativo lê e grava.
    fn info_tab(&self) {
        let card = Widget::vbox(10).class("dr-settings");
        for (name, value) in [
            ("Arquivo de configuração", crate::prefs::file_text()),
            ("Servidor", self.config.server.clone()),
            ("Origem do endereço", self.config.origin_text()),
        ] {
            let row = Widget::hbox(12);
            row.append(Widget::label(name).class("dr-field-label").min_width(160));
            row.append(Widget::label(&value).selectable());
            card.append(row);
        }
        self.body.append(card);

        // Aparência: tamanho da fonte, valendo para a interface toda.
        let look = Widget::vbox(10).class("dr-settings").class("dr-section");
        look.append(Widget::label("Aparência").class("dr-field-label").left());
        for area in FontArea::ALL {
            look.append(self.font_row(area));
        }
        self.body.append(look);
    }

    /// Uma linha de ajuste de fonte: rótulo, `−`, valor, `+` e Padrão.
    fn font_row(&self, area: FontArea) -> Widget {
        let row = Widget::hbox(8);
        row.append(
            Widget::label(area.label())
                .class("dr-field-label")
                .min_width(200),
        );
        let step = |glyph: &str, tip: &str, delta: i32| {
            action(&self.me, glyph, move |shell| {
                shell.set_font(
                    area,
                    Some(shell.font_size(area).saturating_add_signed(delta)),
                );
                shell.settings_page();
            })
            .class("dr-secondary")
            .tooltip(tip)
        };
        row.append(step("−", "Diminuir a fonte", -1));
        row.append(Widget::label(&format!("{} px", self.font_size(area))).min_width(56));
        row.append(step("+", "Aumentar a fonte", 1));
        row.append(
            action(&self.me, "Padrão", move |shell| {
                shell.set_font(area, None);
                shell.settings_page();
            })
            .class("dr-secondary"),
        );
        row
    }

    /// O formulário, como na web: explicação, os dois tempos lado a lado (cada erro logo abaixo do seu campo, o geral no
    /// topo) e Salvar. Enter em qualquer campo também salva.
    fn settings_form(
        &self,
        settings: &Settings,
        values: &HashMap<String, String>,
        errors: &HashMap<String, String>,
    ) {
        let card = Widget::vbox(12).class("dr-settings").halign(Align::Start);
        card.append(
            Widget::label("Tempos da interface, em segundos.")
                .class("dr-muted")
                .left(),
        );
        general_error(card, errors);
        let range = format!("de {} a {}", settings.min, settings.max);
        let pair = Widget::hbox(12);
        let mut entries = Vec::new();
        for (name, label) in [
            ("aviso", "Tempo de exibição do aviso"),
            ("destaque", "Tempo de destaque da linha editada"),
        ] {
            let entry = Widget::entry(&range)
                .min_width(scale(W_SETTING))
                .tooltip(&format!("Segundos, {range}"));
            entry.set_entry_text(values.get(name).map_or("", String::as_str));
            pair.append(field(label, entry, errors.get(name)));
            entries.push((name, entry));
        }
        card.append(pair);
        let (me, saved) = (self.me.clone(), settings.clone());
        let fields = entries.clone();
        let send: Rc<dyn Fn()> = Rc::new(move || {
            let Some(shell) = me.upgrade() else { return };
            let sent: HashMap<String, String> = fields
                .iter()
                .map(|(name, entry)| ((*name).to_owned(), entry.entry_text()))
                .collect();
            shell.save_settings(saved.clone(), sent);
        });
        for (_, entry) in &entries {
            let on_enter = Rc::clone(&send);
            entry.on_activate(move || on_enter());
        }
        card.append(
            Widget::button("Salvar", move || send())
                .class("dr-primary")
                .halign(Align::Start),
        );
        self.body.append(card);
    }

    /// Envia; recusado, o formulário volta com os erros ao lado dos campos e o digitado. Aceito, avisa e lê de novo: os tempos
    /// gravados passam a valer na hora.
    fn save_settings(&self, settings: Settings, sent: HashMap<String, String>) {
        if self.busy.replace(true) {
            return;
        }
        let fields: Vec<(String, String)> =
            sent.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        self.background(
            move |api| {
                let fields: Vec<(&str, &str)> = fields
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                api.post("/configuracao", &fields)
            },
            move |shell, result| {
                shell.busy.set(false);
                match result {
                    Ok(written) => {
                        // Como na web: lê de novo, e a tela mostra (e passa a usar) os tempos como ficaram gravados.
                        shell.toast(written.notice.level, &written.notice.text);
                        shell.settings_page();
                    }
                    Err(WriteError::Refused(errors)) => {
                        shell.draw_tabs();
                        shell.settings_form(&settings, &sent, &errors);
                    }
                    Err(WriteError::Failed(error)) => shell.toast(Level::Error, &error.to_string()),
                }
            },
        );
    }
}
