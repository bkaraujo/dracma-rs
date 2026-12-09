//! Status HTTP (`br.commons.protocol.http.HTTPStatus`).

use crate::locale::{ErrorKey, Errors};
use std::borrow::Cow;
use std::fmt;

/// Um status: código, nome e descrição (a do bundle `http_status`, salvo nos status [`Status::custom`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Status {
    code: u16,
    name: Cow<'static, str>,
    description: Option<Cow<'static, str>>,
}

macro_rules! statuses {
    ($($(#[$meta:meta])* $constant:ident = $code:literal $name:literal;)*) => {
        impl Status {
            $(
                $(#[$meta])*
                pub const $constant: Status = Status {
                    code: $code,
                    name: Cow::Borrowed($name),
                    description: None,
                };
            )*
        }
    };
}

statuses! {
    /// 100.
    CONTINUE = 100 "Continue";
    /// 101.
    SWITCHING_PROTOCOLS = 101 "Switching Protocols";
    /// 102.
    PROCESSING = 102 "Processing";
    /// 103.
    EARLY_HINTS = 103 "Early Hints";
    /// 200.
    OK = 200 "OK";
    /// 201.
    CREATED = 201 "Created";
    /// 202.
    ACCEPTED = 202 "Accepted";
    /// 203.
    NON_AUTHORITATIVE_INFORMATION = 203 "Non-Authoritative Information";
    /// 204.
    NO_CONTENT = 204 "No Content";
    /// 205.
    RESET_CONTENT = 205 "Reset Content";
    /// 206.
    PARTIAL_CONTENT = 206 "Partial Content";
    /// 207.
    MULTI_STATUS = 207 "Multi-Status";
    /// 208.
    ALREADY_REPORTED = 208 "Already Reported";
    /// 226.
    IM_USED = 226 "IM Used";
    /// 300.
    MULTIPLE_CHOICES = 300 "Multiple Choices";
    /// 301.
    MOVED_PERMANENTLY = 301 "Moved Permanently";
    /// 302.
    FOUND = 302 "Found";
    /// 303.
    SEE_OTHER = 303 "See Other";
    /// 304.
    NOT_MODIFIED = 304 "Not Modified";
    /// 305.
    USE_PROXY = 305 "Use Proxy";
    /// 307.
    TEMPORARY_REDIRECT = 307 "Temporary Redirect";
    /// 308.
    PERMANENT_REDIRECT = 308 "Permanent Redirect";
    /// 400.
    BAD_REQUEST = 400 "Bad Request";
    /// 401.
    UNAUTHORIZED = 401 "Unauthorized";
    /// 402.
    PAYMENT_REQUIRED = 402 "Payment Required";
    /// 403.
    FORBIDDEN = 403 "Forbidden";
    /// 404.
    NOT_FOUND = 404 "Not Found";
    /// 405.
    METHOD_NOT_ALLOWED = 405 "Method Not Allowed";
    /// 406.
    NOT_ACCEPTABLE = 406 "Not Acceptable";
    /// 407.
    PROXY_AUTHENTICATION_REQUIRED = 407 "Proxy Authentication Required";
    /// 408.
    REQUEST_TIMEOUT = 408 "Request Timeout";
    /// 409.
    CONFLICT = 409 "Conflict";
    /// 410.
    GONE = 410 "Gone";
    /// 411.
    LENGTH_REQUIRED = 411 "Length Required";
    /// 412.
    PRECONDITION_FAILED = 412 "Precondition Failed";
    /// 413.
    CONTENT_TOO_LARGE = 413 "Content Too Large";
    /// 414.
    URI_TOO_LONG = 414 "URI Too Long";
    /// 415.
    UNSUPPORTED_MEDIA_TYPE = 415 "Unsupported Media Type";
    /// 416.
    RANGE_NOT_SATISFIABLE = 416 "Range Not Satisfiable";
    /// 417.
    EXPECTATION_FAILED = 417 "Expectation Failed";
    /// 418.
    IM_A_TEAPOT = 418 "I'm a teapot";
    /// 421.
    MISDIRECTED_REQUEST = 421 "Misdirected Request";
    /// 422.
    UNPROCESSABLE_CONTENT = 422 "Unprocessable Content";
    /// 423.
    LOCKED = 423 "Locked";
    /// 424.
    FAILED_DEPENDENCY = 424 "Failed Dependency";
    /// 425.
    TOO_EARLY = 425 "Too Early";
    /// 426.
    UPGRADE_REQUIRED = 426 "Upgrade Required";
    /// 428.
    PRECONDITION_REQUIRED = 428 "Precondition Required";
    /// 429.
    TOO_MANY_REQUESTS = 429 "Too Many Requests";
    /// 431.
    REQUEST_HEADER_FIELDS_TOO_LARGE = 431 "Request Header Fields Too Large";
    /// 451.
    UNAVAILABLE_FOR_LEGAL_REASONS = 451 "Unavailable For Legal Reasons";
    /// 500.
    INTERNAL_SERVER_ERROR = 500 "Internal Server Error";
    /// 501.
    NOT_IMPLEMENTED = 501 "Not Implemented";
    /// 502.
    BAD_GATEWAY = 502 "Bad Gateway";
    /// 503.
    SERVICE_UNAVAILABLE = 503 "Service Unavailable";
    /// 504.
    GATEWAY_TIMEOUT = 504 "Gateway Timeout";
    /// 505.
    HTTP_VERSION_NOT_SUPPORTED = 505 "HTTP Version Not Supported";
    /// 506.
    VARIANT_ALSO_NEGOTIATES = 506 "Variant Also Negotiates";
    /// 507.
    INSUFFICIENT_STORAGE = 507 "Insufficient Storage";
    /// 508.
    LOOP_DETECTED = 508 "Loop Detected";
    /// 510.
    NOT_EXTENDED = 510 "Not Extended";
    /// 511.
    NETWORK_AUTHENTICATION_REQUIRED = 511 "Network Authentication Required";
}

impl Status {
    /// Um status fora do registro; o código precisa estar em 100–599.
    ///
    /// # Errors
    /// Código fora do intervalo do protocolo.
    pub fn custom(
        code: u16,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Result<Self, String> {
        if !(100..=599).contains(&code) {
            return Err(Errors::message(
                ErrorKey::HttpStatusOutOfRange,
                &[code.to_string().into()],
            )
            .value()
            .to_owned());
        }
        Ok(Self {
            code,
            name: Cow::Owned(name.into()),
            description: Some(Cow::Owned(description.into())),
        })
    }

    /// O status de um código lido da rede: o do registro, ou um genérico com o próprio número como nome.
    pub fn from_code(code: u16) -> Self {
        Self::registered(code).unwrap_or_else(|| Self {
            code,
            name: Cow::Owned(code.to_string()),
            description: None,
        })
    }

    fn registered(code: u16) -> Option<Self> {
        ALL.iter().find(|status| status.code == code).cloned()
    }

    /// O código numérico.
    pub fn code(&self) -> u16 {
        self.code
    }

    /// O nome (`Not Found`).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// A descrição, no idioma do processo.
    pub fn description(&self) -> String {
        match &self.description {
            Some(description) => description.to_string(),
            None => Errors::http_status(self.code),
        }
    }

    /// Se o código está em 200–299.
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.code)
    }
}

impl fmt::Display for Status {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.code, self.name)
    }
}

const ALL: &[Status] = &[
    Status::CONTINUE,
    Status::SWITCHING_PROTOCOLS,
    Status::PROCESSING,
    Status::EARLY_HINTS,
    Status::OK,
    Status::CREATED,
    Status::ACCEPTED,
    Status::NON_AUTHORITATIVE_INFORMATION,
    Status::NO_CONTENT,
    Status::RESET_CONTENT,
    Status::PARTIAL_CONTENT,
    Status::MULTI_STATUS,
    Status::ALREADY_REPORTED,
    Status::IM_USED,
    Status::MULTIPLE_CHOICES,
    Status::MOVED_PERMANENTLY,
    Status::FOUND,
    Status::SEE_OTHER,
    Status::NOT_MODIFIED,
    Status::USE_PROXY,
    Status::TEMPORARY_REDIRECT,
    Status::PERMANENT_REDIRECT,
    Status::BAD_REQUEST,
    Status::UNAUTHORIZED,
    Status::PAYMENT_REQUIRED,
    Status::FORBIDDEN,
    Status::NOT_FOUND,
    Status::METHOD_NOT_ALLOWED,
    Status::NOT_ACCEPTABLE,
    Status::PROXY_AUTHENTICATION_REQUIRED,
    Status::REQUEST_TIMEOUT,
    Status::CONFLICT,
    Status::GONE,
    Status::LENGTH_REQUIRED,
    Status::PRECONDITION_FAILED,
    Status::CONTENT_TOO_LARGE,
    Status::URI_TOO_LONG,
    Status::UNSUPPORTED_MEDIA_TYPE,
    Status::RANGE_NOT_SATISFIABLE,
    Status::EXPECTATION_FAILED,
    Status::IM_A_TEAPOT,
    Status::MISDIRECTED_REQUEST,
    Status::UNPROCESSABLE_CONTENT,
    Status::LOCKED,
    Status::FAILED_DEPENDENCY,
    Status::TOO_EARLY,
    Status::UPGRADE_REQUIRED,
    Status::PRECONDITION_REQUIRED,
    Status::TOO_MANY_REQUESTS,
    Status::REQUEST_HEADER_FIELDS_TOO_LARGE,
    Status::UNAVAILABLE_FOR_LEGAL_REASONS,
    Status::INTERNAL_SERVER_ERROR,
    Status::NOT_IMPLEMENTED,
    Status::BAD_GATEWAY,
    Status::SERVICE_UNAVAILABLE,
    Status::GATEWAY_TIMEOUT,
    Status::HTTP_VERSION_NOT_SUPPORTED,
    Status::VARIANT_ALSO_NEGOTIATES,
    Status::INSUFFICIENT_STORAGE,
    Status::LOOP_DETECTED,
    Status::NOT_EXTENDED,
    Status::NETWORK_AUTHENTICATION_REQUIRED,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_accepts_only_the_protocol_range() {
        let custom = Status::custom(299, "Custom Success", "Fora do registro").unwrap();
        assert_eq!(custom.code(), 299);
        assert_eq!(custom.description(), "Fora do registro");
        assert!(Status::custom(99, "Too Low", "").is_err());
        assert!(Status::custom(600, "Too High", "").is_err());
    }

    #[test]
    fn registered_statuses_describe_themselves_from_the_bundle() {
        assert_eq!(Status::NOT_FOUND.to_string(), "404 Not Found");
        assert!(!Status::NOT_FOUND.description().is_empty());
        assert_eq!(Status::from_code(404), Status::NOT_FOUND);
        assert_eq!(Status::from_code(299).code(), 299);
    }
}
