//! A interface comum do desktop: as constantes (tamanhos, limites e textos) e os componentes reutilizáveis — botões de ícone
//! (editar, excluir), listas suspensas e o abre/fecha das árvores.
//!
//! Constante ou componente que mais de uma tela usa entra aqui, não repetido num módulo de tela (ver `docs/UI-DESKTOP.md`).

use crate::client::Opt;
use crate::shell::Shell;
use br_commons::font_awesome::solid;
use br_commons::gui::gtk::Widget;
use std::rc::{Rc, Weak};

// Janela e página
/// Largura de cada lado do cabeçalho da página, para o título ficar no centro.
pub const HEAD_SIDE: i32 = 440;
/// Tamanho padrão da fonte, em px (o que `style.css` usa como base).
pub const FONT_DEFAULT: u32 = 15;
/// Limites do ajuste de fonte, em px.
pub const FONT_RANGE: (u32, u32) = (11, 22);

// Avisos (toasts)
/// Segundos do aviso, se o servidor não disser.
pub const TOAST_SECONDS: u32 = 3;
/// Segundos do destaque da linha, se o servidor não disser.
pub const HIGHLIGHT_SECONDS: u32 = 5;
/// Quantos avisos cabem na pilha (o servidor da web declara 5): ao passar, o mais antigo sai.
pub const TOAST_LIMIT: usize = 5;
/// Largura do aviso (24rem da web) menos o recuo: o comprimento total da linha do tempo.
pub const TOAST_WIDTH: i32 = 384;

// Plano de contas e formulários
/// Largura de um botão de ação (e do espaço no lugar dele).
pub const SLOT: i32 = 28;
/// Altura reservada à linha do erro de um campo, em px (a janela não muda de tamanho quando o erro aparece).
pub const ERROR_LINE: i32 = 20;
/// O texto do "escolha" que abre as listas dos formulários.
pub const CHOOSE: &str = "Escolha…";
/// Largura de cada campo de tempo da Configuração, em px (como na web).
pub const W_SETTING: i32 = 246;

// Colunas do lançamento (larguras em px)
pub const W_DAY: i32 = 110;
/// Respiro entre o valor e os ícones de ação.
pub const GAP_ACT: i32 = 24;
pub const W_INST: i32 = 80;
pub const W_ACC: i32 = 250;
pub const W_MEMO: i32 = 120;
pub const W_PROJ: i32 = 120;
pub const W_AMT: i32 = 120;
pub const W_PAID: i32 = 90;
pub const W_ACT: i32 = 100;

// Relatórios (Evolução e Patrimônio): larguras das colunas, em px

/// A coluna do nome da conta.
pub const R_LABEL: i32 = 190;
/// Cada coluna de mês.
pub const R_MONTH: i32 = 98;
/// A coluna do total (ou da variação).
pub const R_TOTAL: i32 = 108;
/// A coluna da média.
pub const R_AVERAGE: i32 = 100;

// Orçamento: larguras das colunas, em px

/// Cada coluna de mês da grade do orçamento (o campo cabe `1.234,56`).
pub const B_MONTH: i32 = 84;

// Componentes

/// O clique de um componente que age sobre a tela: chama `run` com o [`Shell`], se ele ainda existir.
pub(crate) fn on_shell(me: &Weak<Shell>, run: impl Fn(&Shell) + 'static) -> impl Fn() + 'static {
    let me = me.clone();
    move || {
        if let Some(shell) = me.upgrade() {
            run(&shell);
        }
    }
}

/// Um botão de ícone (glifo da Font Awesome, classe `dr-icon`) com a dica `tip`.
pub(crate) fn icon_button(glyph: &str, tip: &str, run: impl Fn() + 'static) -> Widget {
    Widget::button(glyph, run).class("dr-icon").tooltip(tip)
}

/// O lápis de editar: amarelo; a dica nomeia o registro (`Editar lançamento "X"`).
pub(crate) fn edit_button(tip: &str, run: impl Fn() + 'static) -> Widget {
    icon_button(solid::PENCIL.text(), tip, run).class("dr-edit")
}

/// A lixeira de excluir: vermelha; a dica diz o que será excluído (`Excluir lançamento "X"`).
pub(crate) fn trash_button(tip: &str, run: impl Fn() + 'static) -> Widget {
    icon_button(solid::TRASH_CAN.text(), tip, run)
        .class("dr-danger-icon")
        .class("dr-trash")
}

/// Bloqueia `button` se há `reason` (posição fechada, conta que não permite…): fica visível, esmaecido, com o motivo na dica.
pub(crate) fn blocked(button: Widget, reason: Option<&str>) -> Widget {
    match reason {
        Some(reason) => {
            button.set_sensitive(false);
            button.tooltip(reason)
        }
        None => button,
    }
}

/// A lista suspensa de `options`, na posição de `wanted` (a primeira se não houver). Ler com [`picked`].
pub(crate) fn dropdown(options: &[Opt], wanted: &str) -> Widget {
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

/// O valor escolhido numa [`dropdown`] (vazio se nenhum).
pub(crate) fn picked(widget: Widget, options: &[Opt]) -> String {
    widget
        .selected()
        .and_then(|position| options.get(position))
        .map(|option| option.value.clone())
        .unwrap_or_default()
}

/// A posição de `wanted` numa [`choose_dropdown`]: 0 é o "Escolha…".
pub(crate) fn choose_position(options: &[Opt], wanted: &str) -> usize {
    options
        .iter()
        .position(|option| option.value == wanted)
        .map_or(0, |position| position + 1)
}

/// A lista suspensa de `options` com "Escolha…" na frente, na posição de `wanted`. Ler com [`chosen`].
pub(crate) fn choose_dropdown(options: &[Opt], wanted: &str) -> Widget {
    let mut items = vec![CHOOSE.to_owned()];
    items.extend(options.iter().map(|option| option.label.clone()));
    let widget = Widget::dropdown(&items).expand(true, false);
    widget.set_selected(choose_position(options, wanted));
    widget
}

/// O valor escolhido numa [`choose_dropdown`] (vazio se for o "Escolha…").
pub(crate) fn chosen(widget: Widget, options: &[Opt]) -> String {
    widget
        .selected()
        .and_then(|position| position.checked_sub(1))
        .and_then(|position| options.get(position))
        .map(|option| option.value.clone())
        .unwrap_or_default()
}

/// A largura da seta de abrir/fechar (e do espaço que a substitui numa folha, para alinhar os nomes).
const TOGGLE_WIDTH: i32 = 26;

/// O abre/fecha de uma linha de árvore (Plano de Contas, relatórios, orçamento): põe em `into` a seta (ou, numa folha, o
/// espaço dela) e, num grupo, faz a linha toda (`row`) abrir e fechar, como a seta. Botões e campos da linha tratam o
/// próprio clique. Devolve a seta, que [`show_open`] ajusta ao abrir e fechar.
pub(crate) fn expander(
    row: Widget,
    into: Widget,
    branch: bool,
    label: &str,
    toggle: impl Fn() + 'static,
) -> Option<Widget> {
    if !branch {
        into.append(Widget::label("").min_width(TOGGLE_WIDTH));
        return None;
    }
    let toggle: Rc<dyn Fn()> = Rc::new(toggle);
    let arrow = {
        let toggle = Rc::clone(&toggle);
        Widget::button("▸", move || toggle())
            .flat()
            .class("dr-toggle")
            .tooltip(&format!("Abrir ou fechar {label}"))
    };
    into.append(arrow);
    row.on_press(move || toggle());
    let _ = row.class("dr-clickable");
    Some(arrow)
}

/// A seta de [`expander`] mostrando se o grupo está aberto (▾) ou fechado (▸).
pub(crate) fn show_open(arrow: Widget, open: bool) {
    arrow.set_label(if open { "▾" } else { "▸" });
}
