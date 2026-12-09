//! As telas do DRACMA, na ordem do menu da web (`Screen.java`), e a configuração, aberta pela engrenagem.

use br_commons::font_awesome::solid;

/// Uma tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Plano de contas.
    Accounts,
    /// Extrato.
    Statement,
    /// Parcelamentos.
    Installments,
    /// Orçamento.
    Budget,
    /// Projetos.
    Projects,
    /// Evolução.
    Evolution,
    /// Patrimônio.
    NetWorth,
    /// Importação.
    Import,
    /// Configuração (fora do menu principal).
    Settings,
}

impl Screen {
    /// As telas do menu, na ordem.
    pub const MENU: [Self; 8] = [
        Self::Accounts,
        Self::Statement,
        Self::Installments,
        Self::Budget,
        Self::Projects,
        Self::Evolution,
        Self::NetWorth,
        Self::Import,
    ];

    /// O ícone da tela (Font Awesome Free, sólido), o mesmo da web.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Accounts => solid::SITEMAP.text(),
            Self::Statement => solid::FILE_INVOICE.text(),
            Self::Installments => solid::CREDIT_CARD.text(),
            Self::Budget => solid::PIGGY_BANK.text(),
            Self::Projects => solid::DIAGRAM_PROJECT.text(),
            Self::Evolution => solid::CHART_LINE.text(),
            Self::NetWorth => solid::SCALE_BALANCED.text(),
            Self::Import => solid::FILE_IMPORT.text(),
            Self::Settings => solid::GEAR.text(),
        }
    }

    /// Nome estável da tela no arquivo de configuração.
    pub fn key(self) -> &'static str {
        match self {
            Self::Accounts => "accounts",
            Self::Statement => "statement",
            Self::Installments => "installments",
            Self::Budget => "budget",
            Self::Projects => "projects",
            Self::Evolution => "evolution",
            Self::NetWorth => "networth",
            Self::Import => "import",
            Self::Settings => "settings",
        }
    }

    /// A tela de um nome guardado por [`key`](Self::key).
    pub fn from_key(key: &str) -> Option<Self> {
        Self::MENU
            .into_iter()
            .chain([Self::Settings])
            .find(|screen| screen.key() == key)
    }

    /// Nome no menu e no título (`forms.screen.*`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Accounts => "Plano de Contas",
            Self::Statement => "Extrato",
            Self::Installments => "Parcelamentos",
            Self::Budget => "Orçamento",
            Self::Projects => "Projetos",
            Self::Evolution => "Evolução",
            Self::NetWorth => "Patrimônio",
            Self::Import => "Importação",
            Self::Settings => "Configuração",
        }
    }

    /// O caminho da tela na web (e o endpoint da API, sob `/api`).
    pub fn path(self) -> &'static str {
        match self {
            Self::Accounts => "/contas",
            Self::Statement => "/extrato",
            Self::Installments => "/parcelamentos",
            Self::Budget => "/orcamento",
            Self::Projects => "/projetos",
            Self::Evolution => "/evolucao",
            Self::NetWorth => "/patrimonio",
            Self::Import => "/importacao",
            Self::Settings => "/configuracao",
        }
    }

    /// A tela mostra o mês do período?
    pub fn periodic(self) -> bool {
        matches!(self, Self::Statement | Self::Installments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_has_no_settings_and_keeps_web_order() {
        assert!(!Screen::MENU.contains(&Screen::Settings));
        assert_eq!(Screen::MENU[0].path(), "/contas");
        assert_eq!(Screen::MENU[7].path(), "/importacao");
    }
}
