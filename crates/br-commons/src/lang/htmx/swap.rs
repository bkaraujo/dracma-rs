//! Estilos de swap, sincronização e modificadores.

use crate::lang::html::keywords::Keyword;
use std::time::Duration;

macro_rules! tokens {
    ($($(#[$meta:meta])* $name:ident { $($variant:ident = $token:literal),+ $(,)? })+) => {
        $(
            $(#[$meta])*
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub enum $name { $(#[doc = $token] $variant),+ }

            impl Keyword for $name {
                fn token(&self) -> &'static str {
                    match self { $(Self::$variant => $token),+ }
                }
            }

            impl $name {
                /// O texto exato do htmx.
                pub fn token(self) -> &'static str { Keyword::token(&self) }
            }
        )+
    };
}

tokens! {
    /// O `hx-swap`.
    HxSwap {
        InnerHtml = "innerHTML", OuterHtml = "outerHTML", TextContent = "textContent",
        BeforeBegin = "beforebegin", AfterBegin = "afterbegin", BeforeEnd = "beforeend",
        AfterEnd = "afterend", Delete = "delete", None = "none",
    }
    /// A estratégia de `hx-sync`.
    HxSync {
        Drop = "drop", Abort = "abort", Replace = "replace", QueueFirst = "queue first",
        QueueLast = "queue last", QueueAll = "queue all",
    }
    /// A borda de `scroll` e `show`.
    ScrollEdge { Top = "top", Bottom = "bottom" }
}

/// Um estilo de swap e seus modificadores; imutável: cada modificador devolve uma nova instância.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapSpec {
    style: HxSwap,
    modifiers: Vec<String>,
}

impl SwapSpec {
    /// O estilo, sem modificadores.
    pub fn of(style: HxSwap) -> Self {
        Self {
            style,
            modifiers: Vec::new(),
        }
    }

    fn with(&self, modifier: String) -> Self {
        let mut modifiers = self.modifiers.clone();
        modifiers.push(modifier);
        Self {
            style: self.style,
            modifiers,
        }
    }

    /// `transition:true`.
    #[must_use]
    pub fn transition(&self) -> Self {
        self.with("transition:true".to_owned())
    }

    /// `swap:<ms>ms`.
    #[must_use]
    pub fn swap(&self, delay: Duration) -> Self {
        self.with(format!("swap:{}ms", delay.as_millis()))
    }

    /// `settle:<ms>ms`.
    #[must_use]
    pub fn settle(&self, delay: Duration) -> Self {
        self.with(format!("settle:{}ms", delay.as_millis()))
    }

    /// `ignoreTitle:true`.
    #[must_use]
    pub fn ignore_title(&self) -> Self {
        self.with("ignoreTitle:true".to_owned())
    }

    /// `scroll:<borda>`.
    #[must_use]
    pub fn scroll(&self, edge: ScrollEdge) -> Self {
        self.with(format!("scroll:{}", edge.token()))
    }

    /// `scroll:<seletor>:<borda>`.
    #[must_use]
    pub fn scroll_at(&self, selector: &str, edge: ScrollEdge) -> Self {
        self.with(format!("scroll:{selector}:{}", edge.token()))
    }

    /// `show:<borda>`.
    #[must_use]
    pub fn show(&self, edge: ScrollEdge) -> Self {
        self.with(format!("show:{}", edge.token()))
    }

    /// `show:<seletor>:<borda>`.
    #[must_use]
    pub fn show_at(&self, selector: &str, edge: ScrollEdge) -> Self {
        self.with(format!("show:{selector}:{}", edge.token()))
    }

    /// `show:none`.
    #[must_use]
    pub fn no_show(&self) -> Self {
        self.with("show:none".to_owned())
    }

    /// `focus-scroll:true|false`.
    #[must_use]
    pub fn focus_scroll(&self, scroll: bool) -> Self {
        self.with(format!("focus-scroll:{scroll}"))
    }

    /// O estilo e os modificadores, separados por espaço.
    pub fn token(&self) -> String {
        if self.modifiers.is_empty() {
            self.style.token().to_owned()
        } else {
            format!("{} {}", self.style.token(), self.modifiers.join(" "))
        }
    }
}
