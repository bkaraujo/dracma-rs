//! Os textos do servidor, cópias dos `.properties` do Java: `forms_*` (as mensagens da interface que a API devolve,
//! prefixo `forms.`) e `messages_*` (erros de domínio e de configuração, o pacote padrão).

use br_commons::locale::i18n::{self, Source};

/// Registra os pacotes; chamar mais de uma vez não muda nada.
pub fn register() {
    i18n::register(
        "",
        Source {
            pt_br: include_str!("l10n/messages_pt_BR.properties"),
            en_us: include_str!("l10n/messages_en_US.properties"),
        },
    );
    i18n::register(
        "forms.",
        Source {
            pt_br: include_str!("l10n/forms_pt_BR.properties"),
            en_us: include_str!("l10n/forms_en_US.properties"),
        },
    );
}

/// O texto de interface de `key` no idioma do processo.
pub fn string(key: &str, args: &[br_commons::locale::formats::Value]) -> String {
    i18n::of(key, args)
}
