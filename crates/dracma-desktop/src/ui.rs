//! As constantes da interface: ícones, tamanhos, limites e textos que mais de um ponto do desktop usa.
//!
//! Constante nova de interface entra aqui, não solta num módulo de tela (ver `docs/UI-DESKTOP.md`).

// Ícones (Font Awesome Free, sólido): o glifo vai como texto de um botão ou rótulo (classes `dr-fa` / `dr-trash`).

/// Excluir (lixeira): o padrão de toda ação de exclusão. Leva a classe `dr-trash`.
pub const TRASH: &str = "\u{f2ed}";
/// Editar (lápis): o padrão de toda ação de edição. Leva a classe `dr-edit`.
pub const EDIT: &str = "\u{f303}";
/// Plano de Contas (`sitemap`).
pub const ACCOUNTS: &str = "\u{f0e8}";
/// Extrato (`file-invoice`).
pub const STATEMENT: &str = "\u{f570}";
/// Parcelamentos (`credit-card`).
pub const INSTALLMENTS: &str = "\u{f09d}";
/// Orçamento (`piggy-bank`).
pub const BUDGET: &str = "\u{f4d3}";
/// Projetos (`diagram-project`).
pub const PROJECTS: &str = "\u{f542}";
/// Evolução (`chart-line`).
pub const EVOLUTION: &str = "\u{f201}";
/// Patrimônio (`scale-balanced`).
pub const NET_WORTH: &str = "\u{f24e}";
/// Importação (`file-import`).
pub const IMPORT: &str = "\u{f56f}";
/// Configuração (`gear`).
pub const SETTINGS: &str = "\u{f013}";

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
/// O texto do "escolha" que abre as listas dos formulários.
pub const CHOOSE: &str = "Escolha…";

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
