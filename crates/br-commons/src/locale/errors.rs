//! Mensagens de erro da biblioteca (`br.commons.locale.i18n.Errors` e `ErrorMessages`): uma [`ErrorKey`] por chave de
//! `l10n/errors_<idioma>.properties` (pt-BR e en-US), com os parâmetros nomeados. Os números que não levam
//! separador de milhar (porta, ano, posição) entram como `Value::Str`. As descrições de status HTTP vêm de
//! `l10n/http_status_<idioma>.properties`.

use super::bundle::{Bundle, Message, parse_properties};
use super::formats::Value;
use super::l10n::Locale;
use super::text::Text;
use std::collections::HashMap;
use std::sync::{LazyLock, PoisonError, RwLock};

macro_rules! errors {
    ($($(#[$meta:meta])* $variant:ident = $key:literal [$($param:literal),*];)*) => {
        /// Uma mensagem de erro da biblioteca.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ErrorKey {
            $(#[doc = $key] $variant,)*
        }

        impl ErrorKey {
            /// Todas as chaves.
            pub const ALL: &'static [ErrorKey] = &[$(ErrorKey::$variant,)*];

            /// A chave no `.properties`.
            pub fn name(self) -> &'static str {
                match self { $(ErrorKey::$variant => $key,)* }
            }

            /// Os parâmetros, na ordem em que `Errors::message` os recebe.
            pub fn params(self) -> &'static [&'static str] {
                match self { $(ErrorKey::$variant => &[$($param),*],)* }
            }
        }

        /// As mensagens, no formato que o [`Bundle`] confere.
        pub static SPEC: &[Message] = &[$(Message::new($key, &[$($param),*]),)*];
    };
}

errors! {
    // core
    ResultIsFailure = "resultIsFailure"["error"];
    NoPublicConstructor = "noPublicConstructor"["type", "args"];
    AmbiguousConstructors = "ambiguousConstructors"["type", "args"];
    ConstructorFailed = "constructorFailed"["type", "cause"];
    CannotCreate = "cannotCreate"["type", "cause"];
    PlatformUnsupported = "platformUnsupported"["service", "platform", "osName"];
    UnsupportedPlatform = "unsupportedPlatform"[];
    UnexpectedLogLevel = "unexpectedLogLevel"["level"];
    NoInstanceRegistered = "noInstanceRegistered"["type"];
    MessageProcessingFailed = "messageProcessingFailed"["message", "cause"];
    HexColorWithoutHash = "hexColorWithoutHash"[];
    Sha256Unavailable = "sha256Unavailable"[];
    // money
    MoneyInvalid = "moneyInvalid"["text"];
    MoneyTooManyDecimals = "moneyTooManyDecimals"["digits"];
    // persistence.json
    FieldReadFailed = "fieldReadFailed"["field", "file", "cause"];
    FieldWriteFailed = "fieldWriteFailed"["field", "file", "cause"];
    FieldDeleteFailed = "fieldDeleteFailed"["field", "file", "cause"];
    FileReadFailed = "fileReadFailed"["file", "cause"];
    ListFilesFailed = "listFilesFailed"["directory"];
    FileOutsideStorage = "fileOutsideStorage"["file"];
    InvalidFileName = "invalidFileName"["file"];
    // persistence.jdbc.migration
    UnsupportedDatabase = "unsupportedDatabase"["product"];
    MigrationFailed = "migrationFailed"["version", "cause"];
    AppliedMigrationMissing = "appliedMigrationMissing"["version"];
    AppliedMigrationChanged = "appliedMigrationChanged"["version"];
    MigrationRunFailed = "migrationRunFailed"["cause"];
    ListMigrationsFailed = "listMigrationsFailed"["location", "cause"];
    DuplicateMigrationVersion = "duplicateMigrationVersion"["version"];
    MigrationNotReadable = "migrationNotReadable"["resource"];
    // persistence.jdbc
    TransactionInitializerFailed = "transactionInitializerFailed"["error"];
    NullTransaction = "nullTransaction"["name"];
    CommitFailed = "commitFailed"["error"];
    SaveFailed = "saveFailed"["table", "error"];
    DataSourceNotFound = "dataSourceNotFound"["name"];
    ResourceClosed = "resourceClosed"["name"];
    NoDefaultDataSource = "noDefaultDataSource"[];
    PoolTimeout = "poolTimeout"["timeout", "pool"];
    PoolInitFailed = "poolInitFailed"["cause"];
    PoolClosed = "poolClosed"[];
    JdbcDriverNotFound = "jdbcDriverNotFound"["driver"];
    ConnectionAlreadyReturned = "connectionAlreadyReturned"[];
    // web
    RouteNotFound = "routeNotFound"[];
    RouterFrozen = "routerFrozen"["method", "template"];
    OptionsNotRegistrable = "optionsNotRegistrable"["template"];
    InvalidPathParameter = "invalidPathParameter"["name", "template"];
    RepeatedPathParameter = "repeatedPathParameter"["name", "template"];
    NoPathParam = "noPathParam"["name"];
    NoRequestBody = "noRequestBody"["method", "template"];
    MultipartOnlyAsMultipart = "multipartOnlyAsMultipart"["type"];
    NoBodyReader = "noBodyReader"["consumes", "method", "template"];
    InvalidBody = "invalidBody"["type", "cause"];
    UrlEncodedOnlyAsForm = "urlEncodedOnlyAsForm"["type"];
    MalformedForm = "malformedForm"["cause"];
    TextPlainOnlyAsString = "textPlainOnlyAsString"["type"];
    ErrorPagesFrozen = "errorPagesFrozen"[];
    ErrorPageNotFound = "errorPageNotFound"["resource"];
    ErrorPageReadFailed = "errorPageReadFailed"["resource", "cause"];
    ErrorPageBackHome = "errorPageBackHome"[];
    // http
    InvalidCookie = "invalidCookie"["name"];
    InvalidHeader = "invalidHeader"["name"];
    NotStreaming = "notStreaming"[];
    NoHttpRequest = "noHttpRequest"[];
    NoHttpSession = "noHttpSession"["requestId"];
    NoSessionAttribute = "noSessionAttribute"["key"];
    SessionAttributeType = "sessionAttributeType"["key", "actual", "expected"];
    MultipartNoBoundary = "multipartNoBoundary"[];
    MultipartMalformedDelimiter = "multipartMalformedDelimiter"[];
    MultipartTruncated = "multipartTruncated"[];
    MultipartPartTooLarge = "multipartPartTooLarge"["cap"];
    HttpStatusOutOfRange = "httpStatusOutOfRange"["code"];
    HttpServerStartFailed = "httpServerStartFailed"["port", "cause"];
    MalformedQuery = "malformedQuery"["cause"];
    HtmxScriptNotFound = "htmxScriptNotFound"["resource"];
    HtmxScriptReadFailed = "htmxScriptReadFailed"["resource", "cause"];
    // cache
    CachePopulateIncomplete = "cachePopulateIncomplete"["partition", "errors"];
    CacheNotFound = "cacheNotFound"["key"];
    CachePopulateTimeout = "cachePopulateTimeout"["partition"];
    CacheReadInterrupted = "cacheReadInterrupted"["partition"];
    CacheWorkerNotTerminated = "cacheWorkerNotTerminated"["seconds"];
    CacheWorkerBusy = "cacheWorkerBusy"["cause"];
    CacheWorkerNotRunning = "cacheWorkerNotRunning"[];
    CacheRegionClosed = "cacheRegionClosed"["region"];
    NativeCacheClosed = "nativeCacheClosed"[];
    NativeCacheMiss = "nativeCacheMiss"[];
    // html
    NotAbsoluteUrl = "notAbsoluteUrl"["value"];
    LeadingPlus = "leadingPlus"["value"];
    NotAWeek = "notAWeek"["value"];
    WeekOutOfYear = "weekOutOfYear"["year", "value"];
    NotAnEmail = "notAnEmail"["value"];
    NotAColor = "notAColor"["value"];
    InvalidValue = "invalidValue"["value", "cause"];
    RawContentClosingTag = "rawContentClosingTag"["tag"];
    InvalidAttributeName = "invalidAttributeName"["name"];
    InvalidTagName = "invalidTagName"["tag"];
    FieldWithoutName = "fieldWithoutName"[];
    NegativeLength = "negativeLength"["name"];
    MinLengthAboveMax = "minLengthAboveMax"["min", "max", "name"];
    BoundOnUnordered = "boundOnUnordered"["value", "type", "name"];
    StepNotApplicable = "stepNotApplicable"["type", "name"];
    StepNotPositive = "stepNotPositive"["step"];
    // serializer
    YamlRootNotMap = "yamlRootNotMap"["source", "actual"];
    YamlResource = "yamlResource"[];
    ProcessorOutOfOrder = "processorOutOfOrder"["event"];
    YamlTab = "yamlTab"["line"];
    YamlIndentation = "yamlIndentation"["line"];
    YamlUnexpected = "yamlUnexpected"["line", "content"];
    YamlUnclosed = "yamlUnclosed"["line"];
    YamlUnsupported = "yamlUnsupported"["line", "feature"];
    YamlDuplicateKey = "yamlDuplicateKey"["line", "key"];
    UnsupportedSerializer = "unsupportedSerializer"["type"];
    KeyMustBeText = "keyMustBeText"["key"];
    CannotBindNull = "cannotBindNull"["type"];
    UnsupportedTargetType = "unsupportedTargetType"["type"];
    BuildFailed = "buildFailed"["type"];
    SerializeFailed = "serializeFailed"["type"];
    JsonUnexpectedContent = "jsonUnexpectedContent"["pos"];
    JsonExpectedCommaOrBrace = "jsonExpectedCommaOrBrace"["pos"];
    JsonExpectedCommaOrBracket = "jsonExpectedCommaOrBracket"["pos"];
    JsonInvalidEscape = "jsonInvalidEscape"["escape"];
    JsonInvalidLiteral = "jsonInvalidLiteral"["pos"];
    JsonExpectedChar = "jsonExpectedChar"["expected", "pos"];
    XmlMalformed = "xmlMalformed"["line", "column", "detail"];
    XmlInvalidName = "xmlInvalidName"["name"];
    XmlInvalidChar = "xmlInvalidChar"["code"];
}

const ERRORS: &str = "br/commons/locale/l10n/errors";

fn errors_source(locale: Locale) -> &'static str {
    match locale {
        Locale::PtBr => include_str!("l10n/errors_pt_BR.properties"),
        Locale::EnUs => include_str!("l10n/errors_en_US.properties"),
    }
}

fn http_status_source(locale: Locale) -> &'static str {
    match locale {
        Locale::PtBr => include_str!("l10n/http_status_pt_BR.properties"),
        Locale::EnUs => include_str!("l10n/http_status_en_US.properties"),
    }
}

static BUNDLES: LazyLock<RwLock<HashMap<Locale, &'static Bundle>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Acesso às mensagens de erro, no idioma do processo ou em um dado.
pub struct Errors;

impl Errors {
    /// O pacote de `locale`: um só por idioma, conferido na primeira vez; incompleto para a aplicação.
    #[allow(clippy::panic)]
    pub fn get(locale: Locale) -> &'static Bundle {
        if let Some(bundle) = BUNDLES
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&locale)
        {
            return bundle;
        }
        let bundle: &'static Bundle = Box::leak(Box::new(
            Bundle::of(ERRORS, SPEC, errors_source(locale), locale)
                .unwrap_or_else(|incomplete| panic!("{incomplete}")),
        ));
        BUNDLES
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(locale, bundle);
        bundle
    }

    /// A mensagem `key` no idioma do processo (`BR_COMMONS_LOCALE`, padrão pt-BR).
    pub fn message(key: ErrorKey, args: &[Value]) -> Text {
        Self::message_in(Locale::current(), key, args)
    }

    /// A mensagem `key` em `locale`.
    pub fn message_in(locale: Locale, key: ErrorKey, args: &[Value]) -> Text {
        Self::get(locale).message(key.name(), args)
    }

    /// Problemas do pacote de erros de `locale` (vazio se completo).
    pub fn check(locale: Locale) -> Vec<String> {
        Bundle::check(SPEC, errors_source(locale))
    }

    /// A descrição do status HTTP `code` no idioma do processo; sem descrição, o próprio número.
    pub fn http_status(code: u16) -> String {
        Self::http_status_in(Locale::current(), code)
    }

    /// A descrição do status HTTP `code` em `locale`.
    pub fn http_status_in(locale: Locale, code: u16) -> String {
        parse_properties(http_status_source(locale))
            .remove(&code.to_string())
            .unwrap_or_else(|| code.to_string())
    }

    /// Os códigos com descrição em `locale`.
    pub fn http_status_codes(locale: Locale) -> Vec<u16> {
        let mut codes: Vec<u16> = parse_properties(http_status_source(locale))
            .keys()
            .filter_map(|key| key.parse().ok())
            .collect();
        codes.sort_unstable();
        codes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::l10n::SUPPORTED;

    #[test]
    fn error_bundle_is_complete_in_every_supported_locale() {
        for locale in SUPPORTED {
            assert_eq!(Errors::check(locale), Vec::<String>::new(), "{locale}");
            assert_eq!(Errors::get(locale).locale(), locale);
        }
        assert_eq!(ErrorKey::ALL.len(), SPEC.len());
    }

    #[test]
    fn every_http_status_exists_in_every_supported_locale() {
        assert_eq!(
            Errors::http_status_codes(Locale::PtBr),
            Errors::http_status_codes(Locale::EnUs)
        );
        assert!(Errors::http_status_codes(Locale::PtBr).contains(&404));
    }

    #[test]
    fn the_default_locale_is_portuguese() {
        assert_eq!(
            Errors::message_in(Locale::PtBr, ErrorKey::RouteNotFound, &[]).value(),
            "Rota não encontrada"
        );
        assert_eq!(
            Errors::http_status_in(Locale::PtBr, 404),
            "Recurso não encontrado"
        );
    }

    #[test]
    fn english_and_fallback() {
        assert_eq!(
            Errors::message_in(Locale::EnUs, ErrorKey::RouteNotFound, &[]).value(),
            "Route not found"
        );
        assert_eq!(
            Errors::http_status_in(Locale::EnUs, 404),
            "Resource not found"
        );
        assert_eq!(Errors::http_status_in(Locale::EnUs, 999), "999");
        assert_eq!(Locale::from_tag("fr-FR"), Locale::EnUs);
    }

    #[test]
    fn numbers_as_text_get_no_thousands_separator() {
        assert_eq!(
            Errors::message_in(
                Locale::PtBr,
                ErrorKey::HttpServerStartFailed,
                &["8080".into(), "x".into()]
            )
            .value(),
            "Falha ao iniciar servidor HTTP na porta 8080: x"
        );
    }

    #[test]
    fn parameters_are_declared_in_order() {
        assert_eq!(ErrorKey::HttpServerStartFailed.params(), ["port", "cause"]);
        assert_eq!(ErrorKey::RouteNotFound.params(), [] as [&str; 0]);
    }
}
