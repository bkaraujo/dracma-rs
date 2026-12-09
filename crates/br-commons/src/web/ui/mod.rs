//! Componentes de interface (`br.commons.web.ui`): hoje, os ícones do Font Awesome.

#[rustfmt::skip]
pub mod font_awesome;

pub use font_awesome::{Brands, Icon, Regular, Solid};

#[cfg(test)]
mod tests;
