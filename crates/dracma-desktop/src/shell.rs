//! O shell: barra lateral com as telas, cabeçalho com o período, corpo da tela e rodapé.
//!
//! O estado vive numa [`Shell`] compartilhada (`Rc`) pelos callbacks, todos na thread principal. A API é chamada numa thread de
//! trabalho; o resultado volta por um canal que um temporizador do laço principal recolhe. Cada carga leva um número de geração:
//! resposta de uma geração antiga (o usuário já trocou de tela) é descartada.

use crate::accounts::AccountsView;
use crate::api::{Api, ApiError, Level};
use crate::budget::BudgetView;
use crate::config::Config;
use crate::entry::EntryEdit;
use crate::reports::ReportsView;
use crate::screen::Screen;
use crate::settings;
use crate::statement::StatementUi;
use crate::theme::{self, Theme};
use crate::ui::{
    FONT_DEFAULT, FONT_RANGE, HEAD_SIDE, HIGHLIGHT_SECONDS, TOAST_LIMIT, TOAST_SECONDS, TOAST_WIDTH,
};
use br_commons::chrono::{self, YearMonth};
use br_commons::gui::gtk::{self, Align, Application, Modifiers, Stylesheet, Widget, key};
use br_commons::locale::Locale;
use br_commons::locale::formats::Formats;
use br_commons::{info, threads};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::mpsc::{self, Receiver, Sender};

const STYLE: &str = include_str!("style.css");
/// O ícone da aplicação: a moeda do DRACMA web.
const ICON: &[u8] = include_bytes!("../assets/coin.png");

/// O que a thread de trabalho entrega à thread principal: roda lá, com acesso ao shell.
type Job = Box<dyn FnOnce(&Shell) + Send>;

/// O estado e os widgets do shell.
pub struct Shell {
    pub(crate) me: Weak<Shell>,
    pub(crate) config: Config,
    api: Api,
    pub(crate) screen: Cell<Screen>,
    period: Cell<YearMonth>,
    /// Número da carga atual da tela: resposta de uma carga antiga (o usuário já trocou de tela) é descartada.
    pub(crate) generation: Cell<u64>,
    /// Uma gravação em andamento: impede enviar duas vezes.
    pub(crate) busy: Cell<bool>,
    /// Tempos da interface, vindos da configuração (como `--toast-lifetime` e `--highlight-lifetime` da web).
    pub(crate) settings_tab: Cell<settings::SettingsTab>,
    pub(crate) toast_seconds: Cell<u32>,
    pub(crate) highlight_seconds: Cell<u32>,
    pub(crate) accounts: RefCell<AccountsView>,
    pub(crate) reports: RefCell<ReportsView>,
    pub(crate) budget: RefCell<BudgetView>,
    /// O endereço do projeto mostrado (vazio: o primeiro) e se a conferência visual já abriu a janela pedida.
    pub(crate) projects_address: RefCell<String>,
    pub(crate) projects_snapshot: Cell<bool>,
    /// Os grupos abertos da lista de projetos e a última página lida (a lista se redesenha sem ir ao servidor).
    pub(crate) projects_open: RefCell<std::collections::HashSet<String>>,
    pub(crate) projects_page: RefCell<Option<crate::projects::Page>>,
    pub(crate) statement: RefCell<StatementUi>,
    pub(crate) entry_edit: RefCell<EntryEdit>,
    theme: Cell<Theme>,
    font: Cell<u32>,
    font_sidebar: Cell<u32>,
    dark: Cell<bool>,
    system_at_start: bool,
    sheet: Stylesheet,
    theme_buttons: Vec<(Theme, Widget)>,
    sender: Sender<Job>,
    menu: Vec<(Screen, Widget)>,
    settings: Widget,
    pub(crate) title: Widget,
    pub(crate) lead: Widget,
    /// Os botões da tela, ao lado do título ("Nova conta").
    pub(crate) actions: Widget,
    period_label: Widget,
    pub(crate) period_box: Widget,
    right: Widget,
    pub(crate) body: Widget,
    pub(crate) scroller: Widget,
    /// O cadeado do fechamento de posição, ao lado da marca.
    pub(crate) lock: crate::closing::Lock,
    picker: Picker,
    dialog: Dialog,
    toast: Toast,
}

/// A janela modal das telas (formulários, confirmações): camada sobre a janela, sem fechar por clique fora; Esc só nas exclusões ([`Shell::cancel_on_escape`]).
struct Dialog {
    layer: Widget,
    card: Widget,
    open: Cell<bool>,
    /// Esc cancela (as confirmações de exclusão); nos formulários não, para não perder o que foi digitado.
    escapes: Cell<bool>,
    /// Muda a cada conteúdo novo: o foco agendado de um conteúdo antigo não vale.
    version: Cell<u64>,
}

/// Os avisos flutuantes (como o `toast.css` da web): empilhados no canto inferior direito, o mais novo embaixo.
struct Toast {
    /// A pilha: só ocupa a área dos próprios avisos, para não tapar cliques do resto da janela.
    layer: Widget,
    /// Os avisos na tela, do mais antigo ao mais novo; o marcador diz se já foi dispensado.
    shown: RefCell<Vec<(Widget, Rc<Cell<bool>>)>>,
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
pub(crate) fn action(weak: &Weak<Shell>, text: &str, run: impl Fn(&Shell) + 'static) -> Widget {
    let weak = weak.clone();
    Widget::button(text, move || {
        if let Some(shell) = weak.upgrade() {
            run(&shell);
        }
    })
}

/// Como [`action`], com o ícone e o nome de `screen` (a barra lateral).
fn icon_action(weak: &Weak<Shell>, screen: Screen, run: impl Fn(&Shell) + 'static) -> Widget {
    let weak = weak.clone();
    Widget::icon_button(screen.icon(), screen.label(), move || {
        if let Some(shell) = weak.upgrade() {
            run(&shell);
        }
    })
}

/// Tamanho inicial da janela: o último usado (da configuração); senão, em monitor 2K ou 4K (largura lógica de 2560 px
/// ou mais) 2400 × 1400; nos menores, 1960 × 1090. Nas capturas de tela (que precisam de tamanho fixo) é sempre o padrão.
fn start_size() -> (i32, i32) {
    const DEFAULT: (i32, i32) = (1960, 1090);
    if snapshot_mode() {
        return DEFAULT;
    }
    let saved = |name: &str| {
        crate::prefs::read(name)
            .and_then(|text| text.parse::<i32>().ok())
            .filter(|size| (600..=10_000).contains(size))
    };
    if let (Some(width), Some(height)) = (saved("window.width"), saved("window.height")) {
        return (width, height);
    }
    match gtk::monitor_size() {
        Some((w, _)) if w >= 2560 => (2400, 1400),
        _ => DEFAULT,
    }
}

/// Em captura de tela: nada do estado guardado é lido nem gravado (as imagens precisam ser reproduzíveis).
/// `DRACMA_SNAPSHOT_STATE=1` religa o estado, para conferir a restauração (com `XDG_CONFIG_HOME` de teste).
fn snapshot_mode() -> bool {
    std::env::var_os("DRACMA_SNAPSHOT").is_some()
        && std::env::var_os("DRACMA_SNAPSHOT_STATE").is_none()
}

/// O worktree de onde o executável veio (`.excluded/worktree/<nome>/…`), ou `None` no checkout principal.
fn worktree_of(path: &std::path::Path) -> Option<String> {
    let mut parts = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy());
    while let Some(part) = parts.next() {
        if part == ".excluded" && parts.next().is_some_and(|next| next == "worktree") {
            return parts.next().map(|name| name.into_owned());
        }
    }
    None
}

/// O worktree do executável em execução.
fn current_worktree() -> Option<String> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| worktree_of(&exe))
}

/// O título da janela: "DRACMA", com o nome do worktree quando o executável é de um (para distinguir as instâncias).
fn window_title() -> String {
    current_worktree().map_or_else(|| "DRACMA".to_owned(), |name| format!("DRACMA [{name}]"))
}

/// O id da aplicação GTK (instância única): cada worktree tem o seu, para abrir ao lado do checkout principal em vez de
/// entregar a janela à instância que já está aberta.
pub(crate) fn application_id() -> String {
    const BASE: &str = "br.comunidade.dracma.desktop";
    current_worktree().map_or_else(
        || BASE.to_owned(),
        |name| format!("{BASE}.wt_{}", name.replace('-', "_")),
    )
}

/// A tela e o mês da última sessão (a tela de contas e o mês de hoje, sem nada guardado).
fn restored() -> (Screen, Option<YearMonth>) {
    if snapshot_mode() {
        return (Screen::Accounts, None);
    }
    let screen = crate::prefs::read("screen")
        .and_then(|key| Screen::from_key(&key))
        .unwrap_or(Screen::Accounts);
    let period = crate::prefs::read("period").and_then(|text| {
        let (year, month) = text.split_once('-')?;
        YearMonth::new(year.parse().ok()?, month.parse().ok()?)
    });
    (screen, period)
}

/// O CSS completo: a paleta do tema e as regras.
fn css(dark: bool, panels: u32, sidebar: u32) -> String {
    PANEL_FONT.store(panels, std::sync::atomic::Ordering::Relaxed);
    // A barra lateral herda a fonte do painel; as regras abaixo a sobrepõem, com os tamanhos fixos dela escalados à parte.
    let side = |px: f64| (px * f64::from(sidebar) / f64::from(FONT_DEFAULT) * 10.0).round() / 10.0;
    format!(
        "{}{}.dr-sidebar {{ font-size: {sidebar}px; }}\n.dr-brand-name {{ font-size: {}px; }}\n.dr-server {{ font-size: {}px; }}\n",
        theme::palette(dark),
        scaled(STYLE, panels),
        side(14.0),
        side(12.0),
    )
}

/// As duas áreas com tamanho de fonte próprio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontArea {
    /// A barra lateral.
    Sidebar,
    /// Os painéis (o conteúdo das telas).
    Panels,
}

impl FontArea {
    /// Na ordem em que aparecem em Configuração.
    pub const ALL: [Self; 2] = [Self::Sidebar, Self::Panels];

    /// O rótulo em Configuração.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sidebar => "Fonte da barra lateral",
            Self::Panels => "Fonte dos painéis",
        }
    }

    /// O nome da preferência gravada.
    fn pref(self) -> &'static str {
        match self {
            Self::Sidebar => "ui.font.sidebar",
            Self::Panels => "ui.font.panels",
        }
    }
}

/// A fonte dos painéis em uso, para dimensionar colunas de largura fixa junto com o texto.
static PANEL_FONT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(FONT_DEFAULT);

/// `px` (pensado para a fonte padrão) proporcional à fonte dos painéis.
pub(crate) fn scale(px: i32) -> i32 {
    let font = PANEL_FONT.load(std::sync::atomic::Ordering::Relaxed);
    i32::try_from(i64::from(px) * i64::from(font) / i64::from(FONT_DEFAULT)).unwrap_or(px)
}

/// O tamanho de fonte guardado, dentro dos limites.
fn font_saved(area: FontArea) -> u32 {
    crate::prefs::read(area.pref())
        .and_then(|text| text.trim().parse::<u32>().ok())
        .map_or(FONT_DEFAULT, |size| size.clamp(FONT_RANGE.0, FONT_RANGE.1))
}

/// `style.css` com todo `font-size: Npx` proporcional a `font` (o padrão é [`FONT_DEFAULT`]).
fn scaled(style: &str, font: u32) -> String {
    const KEY: &str = "font-size: ";
    let mut out = String::with_capacity(style.len());
    let mut rest = style;
    while let Some(at) = rest.find(KEY) {
        let (head, tail) = rest.split_at(at + KEY.len());
        out.push_str(head);
        let digits = tail.chars().take_while(char::is_ascii_digit).count();
        match tail[digits..].strip_prefix("px") {
            Some(after) if digits > 0 => {
                let size: f64 = tail[..digits].parse().unwrap_or(0.0);
                let scaled =
                    (size * f64::from(font) / f64::from(FONT_DEFAULT) * 10.0).round() / 10.0;
                out.push_str(&format!("{scaled}px"));
                rest = after;
            }
            _ => rest = tail,
        }
    }
    out.push_str(rest);
    out
}

/// Monta a janela e liga o laço.
pub fn build(app: Application, config: &Config) {
    let system_at_start = gtk::system_prefers_dark();
    if !snapshot_mode() {
        crate::prefs::migrate();
    }
    let theme = Theme::load();
    let dark = theme.is_dark(system_at_start);
    gtk::set_dark_widgets(if theme == Theme::System {
        system_at_start
    } else {
        dark
    });
    let (font, font_sidebar) = (font_saved(FontArea::Panels), font_saved(FontArea::Sidebar));
    let sheet = Stylesheet::install(&css(dark, font, font_sidebar));
    let (screen, period) = restored();
    let (width, height) = start_size();
    let window = app.window(&window_title(), width, height);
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
        let lock = crate::closing::lock_button(weak);
        brand.append(lock.button);
        sidebar.append(brand);
        // "Lançar" de qualquer tela (o botão do cabeçalho fixo da web, UI-10, UI-53).
        sidebar.append(
            action(weak, "Lançar", |shell| shell.open_new_entry())
                .class("dr-primary")
                .class("dr-launch")
                .tooltip("Novo lançamento"),
        );
        let period_label = action(weak, "", |shell| shell.open_picker())
            .flat()
            .class("dr-period-label")
            .tooltip("Escolher mês e ano")
            .min_width(170);
        let period_box = Widget::hbox(0)
            .class("dr-period")
            .halign(Align::Center)
            .expand(false, false);
        period_box.append(
            action(weak, "‹", |shell| shell.move_period(-1)).tooltip("Mês anterior (Alt ←)"),
        );
        period_box.append(period_label);
        period_box
            .append(action(weak, "›", |shell| shell.move_period(1)).tooltip("Próximo mês (Alt →)"));
        let menu = Screen::MENU
            .iter()
            .map(|&screen| {
                let button = icon_action(weak, screen, move |shell| shell.show(screen))
                    .flat()
                    .class("dr-row");
                sidebar.append(button);
                (screen, button)
            })
            .collect();
        sidebar.append(Widget::label("").expand(false, true).valign(Align::Fill));
        let settings = icon_action(weak, Screen::Settings, |shell| shell.show(Screen::Settings))
            .flat()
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
        let actions = Widget::hbox(8).valign(Align::Center);
        let lead = Widget::hbox(8).valign(Align::Center);
        let head = Widget::hbox(12).class("dr-page-head");
        // Direita: o seletor de mês (só nas telas por período) e as ações; esquerda e direita têm a mesma largura, para o
        // título ficar no centro.
        let right = Widget::hbox(12)
            .valign(Align::Center)
            .expand(false, false)
            .min_width(scale(HEAD_SIDE));
        right.append(Widget::label("").expand(true, false));
        right.append(period_box);
        right.append(actions);
        let _ = title.halign(Align::Center);
        let _ = lead.min_width(scale(HEAD_SIDE));
        head.append(lead);
        head.append(title);
        head.append(right);
        let body = Widget::vbox(10).class("dr-content").expand(true, true);
        let scroller = Widget::scrolled(body).expand(true, true);
        page.append(head);
        page.append(scroller);
        page.append(Widget::label("F5 recarrega · Alt+1…8 telas · Alt+←/→ mês").class("dr-footer"));

        let picker = build_picker(weak);
        let dialog = build_dialog();
        let toast = build_toast();
        Shell {
            me: weak.clone(),
            config: config.clone(),
            api: Api::new(&config.server),
            screen: Cell::new(Screen::Accounts),
            period: Cell::new(period.unwrap_or_else(|| chrono::time::today().year_month())),
            generation: Cell::new(0),
            busy: Cell::new(false),
            settings_tab: Cell::new(settings::SettingsTab::Info),
            toast_seconds: Cell::new(TOAST_SECONDS),
            highlight_seconds: Cell::new(HIGHLIGHT_SECONDS),
            accounts: RefCell::new(AccountsView::default()),
            reports: RefCell::new(ReportsView::default()),
            budget: RefCell::new(BudgetView::default()),
            projects_address: RefCell::new(String::new()),
            projects_snapshot: Cell::new(false),
            projects_open: RefCell::new(std::collections::HashSet::new()),
            projects_page: RefCell::new(None),
            statement: RefCell::new(StatementUi::default()),
            entry_edit: RefCell::new(EntryEdit::default()),
            theme: Cell::new(theme),
            font: Cell::new(font),
            font_sidebar: Cell::new(font_sidebar),
            dark: Cell::new(dark),
            system_at_start,
            sheet,
            theme_buttons,
            sender,
            menu,
            settings,
            title,
            lead,
            actions,
            period_label,
            period_box,
            right,
            body,
            scroller,
            lock,
            picker,
            dialog,
            toast,
        }
    });

    let root = Widget::hbox(0).class("dr-app");
    root.append(sidebar);
    root.append(page);
    let overlay = Widget::overlay(root);
    overlay.add_overlay(shell.picker.layer);
    overlay.add_overlay(shell.dialog.layer);
    overlay.add_overlay(shell.toast.layer);
    window.set_child(overlay);

    let weak = Rc::downgrade(&shell);
    window.on_key_press(move |keyval, modifiers| {
        weak.upgrade()
            .is_some_and(|shell| shell.on_key(keyval, modifiers))
    });
    shell.mark_theme();
    poll(&shell, receiver);
    shell.load_times();
    shell.show(screen);
    shell.load_lock();
    if !snapshot_mode() {
        if crate::prefs::read("window.maximized").as_deref() == Some("1") {
            window.maximize();
        }
        // Ao fechar: o tamanho (se não maximizada) e se estava maximizada.
        window.on_close(|width, height, maximized| {
            if !maximized && width > 0 && height > 0 {
                crate::prefs::write("window.width", &width.to_string());
                crate::prefs::write("window.height", &height.to_string());
            }
            crate::prefs::write("window.maximized", if maximized { "1" } else { "0" });
        });
    }
    window.present();
    // Ajuda de conferência visual: com a captura pedida, `DRACMA_SNAPSHOT_PICKER=1` já abre o modal de mês.
    if std::env::var_os("DRACMA_SNAPSHOT").is_some()
        && std::env::var_os("DRACMA_SNAPSHOT_PICKER").is_some()
    {
        shell.open_picker();
    }
    if let Some(step) = std::env::var_os("DRACMA_SNAPSHOT_STEP") {
        let me = Rc::downgrade(&shell);
        gtk::after(800, move || {
            if let Some(shell) = me.upgrade() {
                shell.snapshot_step(&step.to_string_lossy());
            }
        });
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

/// A janela modal das telas: a mesma camada escura do seletor de mês, com um cartão no centro que recebe o conteúdo.
fn build_dialog() -> Dialog {
    let card = Widget::vbox(0)
        .class("dr-dialog")
        .halign(Align::Center)
        .valign(Align::Center);
    // Recebe os cliques da área que cobre: clicar fora do cartão não faz nada.
    let layer = Widget::vbox(0).class("dr-scrim").expand(true, true);
    layer.append(card.expand(true, true));
    layer.set_visible(false);
    Dialog {
        layer,
        card,
        open: Cell::new(false),
        escapes: Cell::new(false),
        version: Cell::new(0),
    }
}

/// A pilha de avisos, vazia e escondida.
fn build_toast() -> Toast {
    let layer = Widget::vbox(8)
        .class("dr-toast-layer")
        .halign(Align::End)
        .valign(Align::End)
        .min_width(TOAST_WIDTH);
    layer.set_visible(false);
    Toast {
        layer,
        shown: RefCell::new(Vec::new()),
    }
}

/// Recolhe, a cada 80 ms, o que as threads de trabalho entregaram.
fn poll(shell: &Rc<Shell>, receiver: Receiver<Job>) {
    // Referência forte: é ela que mantém o `Shell` vivo (os demais callbacks só têm `Weak`) até o fim do processo.
    let shell = Rc::clone(shell);
    let mut ticks = 0_u32;
    gtk::every(80, move || {
        ticks = ticks.wrapping_add(1);
        if ticks.is_multiple_of(12) {
            shell.follow_system();
        }
        while let Ok(job) = receiver.try_recv() {
            job(&shell);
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

    fn font_cell(&self, area: FontArea) -> &Cell<u32> {
        match area {
            FontArea::Sidebar => &self.font_sidebar,
            FontArea::Panels => &self.font,
        }
    }

    /// Muda o tamanho da fonte de `area` (dentro dos limites), guarda e reestiliza. `None`: volta ao padrão.
    pub(crate) fn set_font(&self, area: FontArea, size: Option<u32>) {
        let size = size
            .unwrap_or(FONT_DEFAULT)
            .clamp(FONT_RANGE.0, FONT_RANGE.1);
        self.font_cell(area).set(size);
        crate::prefs::write(area.pref(), &size.to_string());
        self.apply();
    }

    /// O tamanho atual da fonte de `area`, em px.
    pub(crate) fn font_size(&self, area: FontArea) -> u32 {
        self.font_cell(area).get()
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
        self.sheet
            .load(&css(dark, self.font.get(), self.font_sidebar.get()));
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
    pub(crate) fn show(&self, screen: Screen) {
        self.screen.set(screen);
        if !snapshot_mode() {
            crate::prefs::write("screen", screen.key());
        }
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
        self.plain_head();
        self.title.set_text(screen.label());
        self.actions.clear();
        if screen == Screen::Accounts {
            self.accounts_header();
        }
        self.show_period();
        self.reload();
    }

    /// O cabeçalho comum: título à esquerda, nada antes dele.
    pub(crate) fn plain_head(&self) {
        self.lead.clear();
        let _ = self.lead.min_width(scale(HEAD_SIDE));
        let _ = self.right.min_width(scale(HEAD_SIDE));
        let _ = self.title.halign(Align::Center);
        self.scroller.set_vertical_scroll(true);
        self.period_box.set_visible(self.screen.get().periodic());
    }

    /// Recarrega a tela atual.
    pub(crate) fn reload(&self) {
        let generation = self.generation.get() + 1;
        self.generation.set(generation);
        self.body.clear();
        // Sair do lançamento por outro caminho (F5, menu) esquece a janela de onde ele veio.
        self.reports.borrow_mut().return_drill = None;
        match self.screen.get() {
            Screen::Accounts => self.load_accounts(),
            Screen::Statement => self.load_statement(),
            Screen::Installments => self.load_installments(),
            Screen::Evolution | Screen::NetWorth => self.load_report(),
            Screen::Budget => self.load_budget(),
            Screen::Projects => self.load_projects(),
            Screen::Settings => self.settings_page(),
            screen => self.placeholder(screen),
        }
    }

    /// Vai `months` meses para frente (ou para trás).
    pub(crate) fn move_period(&self, months: i32) {
        self.set_period(self.period.get().plus_months(months));
    }

    /// Muda o mês; a tela recarrega se for periódica.
    fn set_period(&self, month: YearMonth) {
        self.period.set(month);
        if !snapshot_mode() {
            crate::prefs::write("period", &format!("{}-{:02}", month.year(), month.month()));
        }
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

    /// O mês do período como o servidor lê no cabeçalho `Periodo`: `yyyyMM`.
    pub(crate) fn period_token(&self) -> String {
        let month = self.period.get();
        format!("{:04}{:02}", month.year(), month.month())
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
        // Com o modal aberto, os atalhos da tela ficam de fora; Esc só fecha a confirmação de exclusão (nos outros: Cancelar).
        if self.dialog.open.get() && self.dialog.escapes.get() && keyval == key::ESCAPE {
            self.close_dialog();
            return true;
        }
        if self.picker.open.get() || self.dialog.open.get() {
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
            key::ESCAPE => {
                if !self.entry_back() {
                    return false;
                }
            }
            // Alt+← volta dos detalhes da transação; fora deles (e nas outras telas) muda o mês.
            key::LEFT if modifiers.alt() => {
                if !self.entry_back() {
                    self.move_period(-1);
                }
            }
            key::F5 => self.reload(),
            key::RIGHT if modifiers.alt() => self.move_period(1),
            _ => return false,
        }
        true
    }

    /// Faz `work` numa thread de trabalho (com o cliente da API) e entrega o resultado a `done` na thread principal.
    ///
    /// `done` viaja entre threads: só pode levar dados (ids, textos, resultados), nunca widgets; os widgets ficam no shell.
    pub(crate) fn background<T: Send + 'static>(
        &self,
        work: impl FnOnce(Api) -> T + Send + 'static,
        done: impl FnOnce(&Shell, T) + Send + 'static,
    ) {
        let (api, sender) = (self.api.clone(), self.sender.clone());
        let _ = threads::spawn_named("api", move || {
            let result = work(api);
            let _ = sender.send(Box::new(move |shell: &Shell| done(shell, result)));
        });
    }

    /// Mostra `content` na janela modal (trocando o que houver nela). `focus`: o campo que recebe o foco.
    pub(crate) fn replace_dialog(&self, content: Widget, focus: Option<Widget>) {
        let version = self.dialog.version.get() + 1;
        self.dialog.version.set(version);
        self.dialog.card.clear();
        self.reports.borrow_mut().drill = None;
        self.dialog.card.append(content);
        self.dialog.escapes.set(false);
        self.dialog.open.set(true);
        self.dialog.layer.set_visible(true);
        if let Some(field) = focus {
            let me = self.me.clone();
            gtk::after(60, move || {
                // O foco só vale se a janela ainda mostra este conteúdo (o campo pode ter sido destruído).
                if me.upgrade().is_some_and(|shell| {
                    shell.dialog.open.get() && shell.dialog.version.get() == version
                }) {
                    field.grab_focus();
                }
            });
        }
    }

    /// Faz o Esc cancelar a janela modal aberta (as confirmações de exclusão).
    pub(crate) fn cancel_on_escape(&self) {
        self.dialog.escapes.set(true);
    }

    /// Fecha a janela modal (só por Cancelar ou ao concluir; clicar fora não fecha).
    pub(crate) fn close_dialog(&self) {
        self.dialog.version.set(self.dialog.version.get() + 1);
        self.dialog.open.set(false);
        self.dialog.layer.set_visible(false);
        self.dialog.card.clear();
        self.reports.borrow_mut().drill = None;
    }

    /// Um aviso flutuante: cartão com a cor do nível na borda esquerda, texto, botão de fechar e uma linha embaixo que cresce
    /// durante a vida do aviso (como o da web). O mais novo fica embaixo; passando de [`TOAST_LIMIT`], o mais antigo sai.
    pub(crate) fn toast(&self, level: Level, text: &str) {
        let card = Widget::vbox(0).class("dr-toast").class(match level {
            Level::Info => "dr-toast-info",
            Level::Warning => "dr-toast-warning",
            Level::Error => "dr-toast-error",
        });
        let done = Rc::new(Cell::new(false));
        let head = Widget::hbox(8).class("dr-toast-head");
        head.append(Widget::label(text).wrap().left().expand(true, false));
        let close = {
            let (done, me) = (Rc::clone(&done), self.me.clone());
            Widget::button("×", move || {
                if let Some(shell) = me.upgrade() {
                    shell.dismiss_toast(card, &done);
                }
            })
            .class("dr-toast-close")
            .flat()
            .valign(Align::Start)
            .tooltip("Fechar aviso")
        };
        head.append(close);
        card.append(head);
        let timer = Widget::label("")
            .class("dr-toast-timer")
            .halign(Align::Start);
        card.append(timer);
        self.toast.layer.append(card);
        self.toast.layer.set_visible(true);

        let excess = {
            let mut shown = self.toast.shown.borrow_mut();
            shown.push((card, Rc::clone(&done)));
            let live: Vec<usize> = (0..shown.len()).filter(|&i| !shown[i].1.get()).collect();
            live.len().saturating_sub(TOAST_LIMIT)
        };
        for _ in 0..excess {
            let oldest = self
                .toast
                .shown
                .borrow()
                .iter()
                .find(|(_, done)| !done.get())
                .map(|(card, done)| (*card, Rc::clone(done)));
            if let Some((card, done)) = oldest {
                self.dismiss_toast(card, &done);
            }
        }

        // A linha cresce até o fim da vida do aviso; ao chegar, o aviso sai.
        let (me, step, mut elapsed) = (self.me.clone(), 50_u32, 0_u32);
        let lifetime = self.toast_seconds.get().max(1) * 1000;
        gtk::every(step, move || {
            if done.get() {
                return false;
            }
            elapsed += step;
            if elapsed >= lifetime {
                if let Some(shell) = me.upgrade() {
                    shell.dismiss_toast(card, &done);
                }
                return false;
            }
            let width = i64::from(TOAST_WIDTH) * i64::from(elapsed) / i64::from(lifetime);
            let _ = timer.min_width(i32::try_from(width).unwrap_or(0));
            true
        });
    }

    /// Tira um aviso da tela; sem avisos, a pilha some (não cobre cliques da janela).
    fn dismiss_toast(&self, card: Widget, done: &Cell<bool>) {
        done.set(true);
        card.set_visible(false);
        let mut shown = self.toast.shown.borrow_mut();
        if shown.iter().all(|(_, done)| done.get()) {
            shown.clear();
            self.toast.layer.clear();
            self.toast.layer.set_visible(false);
        }
    }

    /// O aviso de erro da API, com o botão de tentar de novo.
    pub(crate) fn error_banner(&self, error: &ApiError) {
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

#[cfg(test)]
mod title_tests {
    use super::worktree_of;
    use std::path::Path;

    #[test]
    fn names_the_worktree_of_the_executable() {
        let exe = Path::new("/r/.excluded/worktree/drc-37/target/debug/dracma-desktop");
        assert_eq!(worktree_of(exe).as_deref(), Some("drc-37"));
        assert_eq!(
            worktree_of(Path::new("/r/target/debug/dracma-desktop")),
            None
        );
    }
}

#[cfg(test)]
mod font_tests {
    use super::*;

    #[test]
    fn scales_every_pixel_font_size() {
        let css = "a { font-size: 15px; } b { font-size: 22px; color: red; } c { font-size: 0; }";
        assert_eq!(scaled(css, 15), css);
        assert_eq!(
            scaled(css, 30),
            "a { font-size: 30px; } b { font-size: 44px; color: red; } c { font-size: 0; }"
        );
    }
}
