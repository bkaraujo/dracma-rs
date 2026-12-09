//! Valores enumerados de atributos.

/// Um valor de atributo com texto fixo.
pub trait Keyword {
    /// O texto no HTML.
    fn token(&self) -> &'static str;
}

macro_rules! keywords {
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
        )+
    };
}

keywords! {
    /// `method` de `form`.
    FormMethod { Get = "get", Post = "post" }
    /// `type` de `button`.
    ButtonType { Submit = "submit", Reset = "reset", Button = "button" }
    /// `dir`.
    Direction { Ltr = "ltr", Rtl = "rtl" }
    /// `enctype` de `form`.
    FormEnctype {
        UrlEncoded = "application/x-www-form-urlencoded",
        Multipart = "multipart/form-data",
        Text = "text/plain",
    }
    /// `shape` de `area`.
    AreaShape { Rect = "rect", Circle = "circle", Poly = "poly", Default = "default" }
    /// `scope` de `th`.
    CellScope { Row = "row", Col = "col", RowGroup = "rowgroup", ColGroup = "colgroup" }
}
