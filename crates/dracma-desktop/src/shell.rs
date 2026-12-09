//! O shell: barra lateral com as telas, cabeçalho com o período, corpo da tela e rodapé.
//!
//! O estado vive numa [`Shell`] compartilhada (`Rc`) pelos callbacks, todos na thread principal. A API é chamada numa thread de
//! trabalho; o resultado volta por um canal que um temporizador do laço principal recolhe. Cada carga leva um número de geração:
//! resposta de uma geração antiga (o usuário já trocou de tela) é descartada.

use crate::api::{Account, Api, ApiError};
use crate::config::Config;
use crate::screen::Screen;
use crate::theme::{self, Theme};
use br_commons::chrono::{self, YearMonth};
use br_commons::gui::gtk::{self, Align, Application, Modifiers, Stylesheet, Widget, key};
use br_commons::locale::Locale;
use br_commons::locale::formats::Formats;
use br_commons::{info, threads, warn};
use std::cell::Cell;
use std::rc::{Rc, Weak};
use std::sync::mpsc::{self, Receiver, Sender};

const STYLE: &str = include_str!("style.css");
/// O ícone da aplicação: a moeda do DRACMA web.
const ICON: &[u8] = include_bytes!("../assets/coin.png");

/// O que a thread de trabalho devolve.
struct Loaded {
    generation: u64,
    result: Result<Vec<Account>, ApiError>,
}

/// O estado e os widgets do shell.
pub struct Shell {
    me: Weak<Shell>,
    config: Config,
    api: Api,
    screen: Cell<Screen>,
    period: Cell<YearMonth>,
    generation: Cell<u64>,
    theme: Cell<Theme>,
    dark: Cell<bool>,
    system_at_start: bool,
    sheet: Stylesheet,
    theme_buttons: Vec<(Theme, Widget)>,
    sender: Sender<Loaded>,
    menu: Vec<(Screen, Widget)>,
    settings: Widget,
    title: Widget,
    period_label: Widget,
    body: Widget,
    picker: Picker,
}

/// O modal de escolha de ano/mês: uma camada sobre a janela, sem fechar por clique fora.
struct Picker {
    layer: Widget,
    year: Widget,
    months: Vec<Widget>,
    pending: Cell<YearMonth>,
    open: Cell<bool>,
}

fn formats() -> Formats {
    Formats::new(Locale::PtBr)
}

/// Um botão cujo clique chama `action` no shell, se ele ainda existir.
fn action(weak: &Weak<Shell>, text: &str, run: impl Fn(&Shell) + 'static) -> Widget {
    let weak = weak.clone();
    Widget::button(text, move || {
        if let Some(shell) = weak.upgrade() {
            run(&shell);
        }
    })
}

/// O CSS completo: a paleta do tema e as regras.
fn css(dark: bool) -> String {
    format!("{}{STYLE}", theme::palette(dark))
}

/// Monta a janela e liga o laço.
pub fn build(app: Application, config: &Config) {
    let system_at_start = gtk::system_prefers_dark();
    let theme = Theme::load();
    let dark = theme.is_dark(system_at_start);
    gtk::set_dark_widgets(if theme == Theme::System {
        system_at_start
    } else {
        dark
    });
    let sheet = Stylesheet::install(&css(dark));
    let window = app.window("DRACMA", 1180, 760);
    let (sender, receiver) = mpsc::channel();

    let sidebar = Widget::vbox(2)
        .class("dr-sidebar")
        .min_width(240)
        .expand(false, true);
    let page = Widget::vbox(0).class("dr-page").expand(true, true);

    let shell = Rc::new_cyclic(|weak: &Weak<Shell>| {
        let brand = Widget::hbox(8).class("dr-brand");
        if let Some(icon) = Widget::image(ICON, 22) {
            brand.append(icon.valign(Align::Center));
        }
        brand.append(Widget::label("DRACMA").class("dr-brand-name"));
        sidebar.append(brand);
        let period_label = action(weak, "", |shell| shell.open_picker())
            .flat()
            .class("dr-period-label")
            .tooltip("Escolher mês e ano")
            .expand(true, false);
        let period_box = Widget::hbox(0).class("dr-period").halign(Align::Fill);
        period_box.append(
            action(weak, "‹", |shell| shell.move_period(-1)).tooltip("Mês anterior (Ctrl ←)"),
        );
        period_box.append(period_label);
        period_box.append(
            action(weak, "›", |shell| shell.move_period(1)).tooltip("Próximo mês (Ctrl →)"),
        );
        sidebar.append(period_box);
        let menu = Screen::MENU
            .iter()
            .map(|&screen| {
                let button = action(weak, screen.label(), move |shell| shell.show(screen))
                    .flat()
                    .left()
                    .class("dr-row");
                sidebar.append(button);
                (screen, button)
            })
            .collect();
        sidebar.append(Widget::label("").expand(false, true).valign(Align::Fill));
        let settings = action(weak, Screen::Settings.label(), |shell| {
            shell.show(Screen::Settings)
        })
        .flat()
        .left()
        .class("dr-row")
        .expand(true, false);
        let switch = Widget::hbox(0).class("dr-theme").valign(Align::Center);
        let theme_buttons: Vec<(Theme, Widget)> = Theme::ALL
            .iter()
            .map(|&choice| {
                let button = action(weak, choice.symbol(), move |shell| shell.set_theme(choice))
                    .tooltip(choice.tooltip());
                switch.append(button);
                (choice, button)
            })
            .collect();
        let bottom = Widget::hbox(4);
        bottom.append(settings);
        bottom.append(switch);
        sidebar.append(bottom);

        let title = Widget::label("").class("dr-title").expand(true, false);
        let head = Widget::hbox(12).class("dr-page-head");
        head.append(title);
        let body = Widget::vbox(10).class("dr-content");
        page.append(head);
        page.append(Widget::scrolled(body).expand(true, true));
        page.append(
            Widget::label("F5 recarrega · Alt+1…8 telas · Ctrl+←/→ mês").class("dr-footer"),
        );

        let picker = build_picker(weak);
        Shell {
            me: weak.clone(),
            config: config.clone(),
            api: Api::new(&config.server),
            screen: Cell::new(Screen::Accounts),
            period: Cell::new(chrono::time::today().year_month()),
            generation: Cell::new(0),
            theme: Cell::new(theme),
            dark: Cell::new(dark),
            system_at_start,
            sheet,
            theme_buttons,
            sender,
            menu,
            settings,
            title,
            period_label,
            body,
            picker,
        }
    });

    let root = Widget::hbox(0).class("dr-app");
    root.append(sidebar);
    root.append(page);
    let overlay = Widget::overlay(root);
    overlay.add_overlay(shell.picker.layer);
    window.set_child(overlay);

    let weak = Rc::downgrade(&shell);
    window.on_key_press(move |keyval, modifiers| {
        weak.upgrade()
            .is_some_and(|shell| shell.on_key(keyval, modifiers))
    });
    shell.mark_theme();
    poll(&shell, receiver);
    shell.show(Screen::Accounts);
    window.present();
    // Ajuda de conferência visual: com a captura pedida, `DRACMA_SNAPSHOT_PICKER=1` já abre o modal de mês.
    if std::env::var_os("DRACMA_SNAPSHOT").is_some()
        && std::env::var_os("DRACMA_SNAPSHOT_PICKER").is_some()
    {
        shell.open_picker();
    }
    snapshot_if_asked(window);
    info!("desktop aberto; servidor {}", config.server);
}

/// O modal: título, ano com setas, os doze meses em grade, e Cancelar/Selecionar. Começa escondido.
fn build_picker(weak: &Weak<Shell>) -> Picker {
    let card = Widget::vbox(14)
        .class("dr-dialog")
        .halign(Align::Center)
        .valign(Align::Center);
    card.append(Widget::label("Selecionar mês").class("dr-dialog-title"));

    let year = Widget::label("")
        .class("dr-year")
        .centered()
        .expand(true, false);
    let years = Widget::hbox(0).class("dr-year-nav");
    years.append(action(weak, "‹", |shell| shell.pick_year(-1)).tooltip("Ano anterior"));
    years.append(year);
    years.append(action(weak, "›", |shell| shell.pick_year(1)).tooltip("Próximo ano"));
    card.append(years);

    let grid = Widget::grid(6);
    let months: Vec<Widget> = (1..=12_u8)
        .map(|month| {
            let name: String = formats().month_name(month).chars().take(3).collect();
            let button =
                action(weak, &name, move |shell| shell.pick_month(month)).class("dr-month");
            grid.attach(
                button,
                i32::from((month - 1) % 3),
                i32::from((month - 1) / 3),
            );
            button
        })
        .collect();
    card.append(grid);

    let buttons = Widget::hbox(8).halign(Align::End);
    buttons.append(action(weak, "Cancelar", |shell| shell.close_picker()).class("dr-secondary"));
    buttons.append(action(weak, "Selecionar", |shell| shell.confirm_picker()).class("dr-primary"));
    card.append(buttons);

    // A camada cobre a janela inteira e escurece o fundo; como recebe os cliques dessa área, o clique fora do cartão não faz nada.
    let layer = Widget::vbox(0).class("dr-scrim").expand(true, true);
    layer.append(card.expand(true, true));
    layer.set_visible(false);
    Picker {
        layer,
        year,
        months,
        pending: Cell::new(chrono::time::today().year_month()),
        open: Cell::new(false),
    }
}

/// Recolhe, a cada 80 ms, o que as threads de trabalho entregaram.
fn poll(shell: &Rc<Shell>, receiver: Receiver<Loaded>) {
    // Referência forte: é ela que mantém o `Shell` vivo (os demais callbacks só têm `Weak`) até o fim do processo.
    let shell = Rc::clone(shell);
    let mut ticks = 0_u32;
    gtk::every(80, move || {
        ticks = ticks.wrapping_add(1);
        if ticks.is_multiple_of(12) {
            shell.follow_system();
        }
        while let Ok(loaded) = receiver.try_recv() {
            shell.loaded(loaded);
        }
        true
    });
}

impl Shell {
    /// Escolhe o tema, guarda a escolha e reestiliza.
    fn set_theme(&self, theme: Theme) {
        self.theme.set(theme);
        theme.save();
        self.mark_theme();
        self.apply();
    }

    /// Em modo automático, acompanha o sistema quando ele muda de tema.
    fn follow_system(&self) {
        if self.theme.get() == Theme::System && gtk::system_prefers_dark() != self.dark.get() {
            self.apply();
        }
    }

    /// Aplica o tema atual à interface.
    fn apply(&self) {
        let theme = self.theme.get();
        let system = if theme == Theme::System {
            gtk::system_prefers_dark()
        } else {
            self.system_at_start
        };
        let dark = theme.is_dark(system);
        self.dark.set(dark);
        gtk::set_dark_widgets(if theme == Theme::System { system } else { dark });
        self.sheet.load(&css(dark));
    }

    /// Destaca, no seletor, o botão do tema escolhido.
    fn mark_theme(&self) {
        for (theme, button) in &self.theme_buttons {
            if *theme == self.theme.get() {
                let _ = button.class("dr-on");
            } else {
                button.remove_class("dr-on");
            }
        }
    }

    /// Abre a tela e a carrega.
    fn show(&self, screen: Screen) {
        self.screen.set(screen);
        for (item, button) in &self.menu {
            if *item == screen {
                let _ = button.class("dr-selected");
            } else {
                button.remove_class("dr-selected");
            }
        }
        if screen == Screen::Settings {
            let _ = self.settings.class("dr-selected");
        } else {
            self.settings.remove_class("dr-selected");
        }
        self.title.set_text(screen.label());
        self.show_period();
        self.reload();
    }

    /// Recarrega a tela atual.
    fn reload(&self) {
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        self.body.clear();
        match self.screen.get() {
            Screen::Accounts => {
                self.body
                    .append(Widget::label("Carregando…").class("dr-muted"));
                let (api, sender) = (self.api.clone(), self.sender.clone());
                let _ = threads::spawn_named("api-contas", move || {
                    let _ = sender.send(Loaded {
                        generation,
                        result: api.accounts(),
                    });
                });
            }
            Screen::Settings => self.settings_page(),
            screen => self.placeholder(screen),
        }
    }

    /// Vai `months` meses para frente (ou para trás).
    fn move_period(&self, months: i32) {
        self.set_period(self.period.get().plus_months(months));
    }

    /// Muda o mês; a tela recarrega se for periódica.
    fn set_period(&self, month: YearMonth) {
        self.period.set(month);
        self.show_period();
        if self.screen.get().periodic() {
            self.reload();
        }
    }

    /// Abre o modal, começando pelo mês atual do período.
    fn open_picker(&self) {
        self.picker.pending.set(self.period.get());
        self.refresh_picker();
        self.picker.open.set(true);
        self.picker.layer.set_visible(true);
    }

    fn close_picker(&self) {
        self.picker.open.set(false);
        self.picker.layer.set_visible(false);
    }

    /// Mostra no modal o ano e o mês escolhidos até agora.
    fn refresh_picker(&self) {
        let pending = self.picker.pending.get();
        self.picker.year.set_text(&pending.year().to_string());
        for (index, button) in self.picker.months.iter().enumerate() {
            if index + 1 == usize::from(pending.month()) {
                let _ = button.class("dr-on");
            } else {
                button.remove_class("dr-on");
            }
        }
    }

    fn pick_year(&self, years: i32) {
        self.picker
            .pending
            .set(self.picker.pending.get().plus_months(years * 12));
        self.refresh_picker();
    }

    fn pick_month(&self, month: u8) {
        let year = self.picker.pending.get().year();
        if let Some(chosen) = YearMonth::new(year, month) {
            self.picker.pending.set(chosen);
            self.refresh_picker();
        }
    }

    fn confirm_picker(&self) {
        self.close_picker();
        self.set_period(self.picker.pending.get());
    }

    /// O mês no seletor, por extenso (`Dezembro 2026`).
    fn show_period(&self) {
        let month = self.period.get();
        self.period_label.set_label(&format!(
            "{} {}",
            formats().month_name(month.month()),
            month.year()
        ));
    }

    fn on_key(&self, keyval: u32, modifiers: Modifiers) -> bool {
        // Com o modal aberto, os atalhos da tela ficam de fora (e Esc não fecha: só Cancelar/Selecionar).
        if self.picker.open.get() {
            return false;
        }
        if modifiers.alt() {
            let digit = keyval.wrapping_sub(u32::from(b'1')) as usize;
            if let Some(&screen) = Screen::MENU.get(digit) {
                self.show(screen);
                return true;
            }
        }
        match keyval {
            key::F5 => self.reload(),
            key::LEFT if modifiers.ctrl() => self.move_period(-1),
            key::RIGHT if modifiers.ctrl() => self.move_period(1),
            _ => return false,
        }
        true
    }

    /// Entrega da thread de trabalho: só vale se ainda for a carga atual.
    fn loaded(&self, loaded: Loaded) {
        if loaded.generation != self.generation.get() {
            return;
        }
        self.body.clear();
        match loaded.result {
            Ok(accounts) => self.accounts_page(&accounts),
            Err(error) => {
                warn!("falha na API: {error}");
                self.error_banner(&error);
            }
        }
    }

    fn accounts_page(&self, accounts: &[Account]) {
        if accounts.is_empty() {
            self.body
                .append(Widget::label("Nenhuma conta cadastrada.").class("dr-muted"));
            return;
        }
        self.body.append(
            Widget::label(&format!("{} contas", accounts.len()))
                .class("dr-muted")
                .class("dr-small"),
        );
        for account in accounts {
            let row = Widget::hbox(8).class("dr-account");
            let indent =
                Widget::label("").min_width(i32::try_from(account.depth * 22).unwrap_or(0));
            row.append(indent);
            let mut name = Widget::label(&account.name).expand(true, false);
            if account.group {
                name = name.class("dr-group");
            }
            if account.frozen {
                name = name.class("dr-frozen");
            }
            row.append(name);
            row.append(
                Widget::label(&account.kind)
                    .class("dr-chip")
                    .valign(Align::Center),
            );
            self.body.append(row);
        }
    }

    /// O aviso de erro da API, com o botão de tentar de novo.
    fn error_banner(&self, error: &ApiError) {
        let banner = Widget::vbox(6).class("dr-banner");
        banner.append(Widget::label(&error.title()).class("dr-banner-title"));
        if !error.detail().is_empty() {
            banner.append(Widget::label(error.detail()).wrap().selectable());
        }
        banner.append(
            Widget::label(&format!("Servidor: {}", self.config.server))
                .class("dr-muted")
                .class("dr-small"),
        );
        banner.append(
            action(&self.me, "Tentar novamente", |shell| shell.reload())
                .class("dr-primary")
                .halign(Align::Start),
        );
        self.body.append(banner);
    }

    fn placeholder(&self, screen: Screen) {
        let text = if screen.periodic() {
            format!(
                "{} de {}: em construção.",
                screen.label(),
                formats().month_long(self.period.get())
            )
        } else {
            format!("{}: em construção.", screen.label())
        };
        self.body.append(Widget::label(&text).class("dr-muted"));
        self.body.append(
            Widget::label(&format!("API: {}/api{}", self.config.server, screen.path()))
                .class("dr-small")
                .class("dr-muted"),
        );
    }

    fn settings_page(&self) {
        let line = |name: &str, value: &str| {
            let row = Widget::hbox(12);
            row.append(Widget::label(name).class("dr-muted").min_width(140));
            row.append(Widget::label(value).selectable());
            row
        };
        self.body.append(line("Servidor", &self.config.server));
        self.body.append(line("Origem", &self.config.origin_text()));
    }
}

/// Com `DRACMA_SNAPSHOT=<arquivo.png>`, grava a janela depois de desenhada e encerra: conferência visual sem tela.
fn snapshot_if_asked(window: gtk::Window) {
    let Some(path) = std::env::var_os("DRACMA_SNAPSHOT").map(std::path::PathBuf::from) else {
        return;
    };
    let mut waited = 0_u32;
    gtk::every(200, move || {
        waited += 1;
        if waited < 8 {
            return true;
        }
        let saved = window.save_png(&path);
        info!(
            "captura {}: {}",
            path.display(),
            if saved { "gravada" } else { "falhou" }
        );
        std::process::exit(i32::from(!saved));
    });
}
