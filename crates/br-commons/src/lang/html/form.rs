//! Formulários declarados uma vez: o [`FieldSpec`] vira um [`Field`] que serve para renderizar o controle e para
//! validar no servidor ([`check`]; obrigatório: HTML 4 não valida e HTML 5 é burlável).
//!
//! Números usam um decimal exato ([`Decimal`]) no lugar do `BigDecimal`; o `pattern` usa o [`Regex`] mínimo do
//! pacote.

use super::dialect::Dialect;
use super::node::{Attribute, IntoContent, Node, build, escape_into};
use super::regex::Regex;
use crate::locale::{ErrorKey, Errors, Text, Value};
use std::cmp::Ordering;

/// A família de um tipo de `input`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    /// Texto livre: tem `minlength`, `maxlength` e `pattern`.
    Textual,
    /// Tem ordem: aceita `min`, `max` e `step`.
    Ordered,
    /// O resto.
    Other,
}

/// O `type` de um `input`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputType {
    /// `text`.
    Text,
    /// `search`.
    Search,
    /// `tel`.
    Tel,
    /// `password`.
    Password,
    /// `email`.
    Email,
    /// `url`.
    Url,
    /// `number`.
    Number,
    /// `range`.
    Range,
    /// `date`.
    Date,
    /// `time`.
    Time,
    /// `datetime-local`.
    DatetimeLocal,
    /// `month`.
    Month,
    /// `week`.
    Week,
    /// `color`.
    Color,
    /// `hidden`.
    Hidden,
    /// `checkbox`.
    Checkbox,
    /// `radio`.
    Radio,
    /// `file`.
    File,
    /// `submit`.
    Submit,
    /// `reset`.
    Reset,
    /// `button`.
    Button,
    /// `image`.
    Image,
}

/// Um valor lido: número exato ou texto normalizado (que ordena como texto, p.ex. datas ISO).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    /// Um decimal.
    Number(Decimal),
    /// Um texto.
    Text(String),
}

impl Parsed {
    fn compare(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Number(left), Self::Number(right)) => Some(left.cmp(right)),
            (Self::Text(left), Self::Text(right)) => Some(left.cmp(right)),
            _ => None,
        }
    }
}

/// Um decimal exato: `unscaled / 10^scale`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    unscaled: i128,
    scale: u32,
}

impl Decimal {
    /// Lê `[-]dígitos[.dígitos][e[+-]n]`.
    ///
    /// # Errors
    /// Texto que não é número, ou grande demais.
    pub fn parse(text: &str) -> Result<Self, String> {
        let fail = || invalid(text, "not a number");
        let (mantissa, exponent) = match text.split_once(['e', 'E']) {
            Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().map_err(|_| fail())?),
            None => (text, 0),
        };
        let (negative, digits) = match mantissa.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, mantissa.strip_prefix('+').unwrap_or(mantissa)),
        };
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        if (whole.is_empty() && fraction.is_empty())
            || !whole
                .chars()
                .chain(fraction.chars())
                .all(|c| c.is_ascii_digit())
        {
            return Err(fail());
        }
        let mut unscaled: i128 = format!("{whole}{fraction}").parse().map_err(|_| fail())?;
        let mut scale = i64::try_from(fraction.len()).map_err(|_| fail())? - i64::from(exponent);
        while scale < 0 {
            unscaled = unscaled.checked_mul(10).ok_or_else(fail)?;
            scale += 1;
        }
        let scale = u32::try_from(scale).map_err(|_| fail())?;
        if scale > 30 {
            return Err(fail());
        }
        Ok(Self {
            unscaled: if negative { -unscaled } else { unscaled },
            scale,
        })
    }

    fn aligned(self, other: Self) -> Option<(i128, i128, u32)> {
        let scale = self.scale.max(other.scale);
        let lift = |value: Self| {
            value
                .unscaled
                .checked_mul(10_i128.checked_pow(scale - value.scale)?)
        };
        Some((lift(self)?, lift(other)?, scale))
    }

    fn cmp(&self, other: &Self) -> Ordering {
        self.aligned(*other)
            .map_or(Ordering::Equal, |(left, right, _)| left.cmp(&right))
    }

    /// Se `self - base` não é múltiplo de `step`.
    fn off_step(self, base: Self, step: Self) -> bool {
        let Some((value, base, scale)) = self.aligned(base) else {
            return false;
        };
        let Some((_, step_value, _)) = Self { unscaled: 0, scale }.aligned(step) else {
            return false;
        };
        let Some((value, step_value)) = rescale(value, step_value, scale, step.scale) else {
            return false;
        };
        (value - base) % step_value != 0
    }
}

fn rescale(value: i128, step: i128, scale: u32, step_scale: u32) -> Option<(i128, i128)> {
    if step_scale > scale {
        let lift = 10_i128.checked_pow(step_scale - scale)?;
        Some((value.checked_mul(lift)?, step))
    } else {
        Some((value, step))
    }
}

fn invalid(value: &str, cause: &str) -> String {
    Errors::message(ErrorKey::InvalidValue, &[value.into(), cause.into()])
        .value()
        .to_owned()
}

fn failure(key: ErrorKey, args: &[Value]) -> String {
    Errors::message(key, args).value().to_owned()
}

fn leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn digits(text: &str, length: usize) -> Option<u32> {
    (text.len() == length && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

fn date(value: &str) -> Result<String, String> {
    let mut parts = value.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(invalid(value, "expected yyyy-mm-dd"));
    };
    let (Some(year), Some(month), Some(day)) = (digits(y, 4), digits(m, 2), digits(d, 2)) else {
        return Err(invalid(value, "expected yyyy-mm-dd"));
    };
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap(i32::try_from(year).unwrap_or(0)) => 29,
        2 => 28,
        _ => return Err(invalid(value, "month out of range")),
    };
    if day == 0 || day > last {
        return Err(invalid(value, "day out of range"));
    }
    Ok(format!("{year:04}-{month:02}-{day:02}"))
}

fn time(value: &str) -> Result<String, String> {
    let (clock, fraction) = match value.split_once('.') {
        Some((clock, fraction)) => (clock, Some(fraction)),
        None => (value, None),
    };
    let mut parts = clock.split(':');
    let (Some(h), Some(m)) = (parts.next(), parts.next()) else {
        return Err(invalid(value, "expected hh:mm"));
    };
    let seconds = parts.next();
    if parts.next().is_some() || (seconds.is_none() && fraction.is_some()) {
        return Err(invalid(value, "expected hh:mm[:ss]"));
    }
    let (Some(hour), Some(minute)) = (digits(h, 2), digits(m, 2)) else {
        return Err(invalid(value, "expected hh:mm"));
    };
    let second = match seconds {
        Some(s) => digits(s, 2).ok_or_else(|| invalid(value, "invalid seconds"))?,
        None => 0,
    };
    if hour > 23 || minute > 59 || second > 59 {
        return Err(invalid(value, "time out of range"));
    }
    let fraction = match fraction {
        Some(f) if !f.is_empty() && f.len() <= 9 && f.bytes().all(|b| b.is_ascii_digit()) => f,
        Some(_) => return Err(invalid(value, "invalid fraction")),
        None => "0",
    };
    Ok(format!("{hour:02}:{minute:02}:{second:02}.{fraction:0<9}"))
}

fn week(value: &str) -> Result<String, String> {
    let bad = || failure(ErrorKey::NotAWeek, &[value.into()]);
    let (year, week) = value.split_once("-W").ok_or_else(bad)?;
    if !(4..=6).contains(&year.len()) || !year.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let year_number: i64 = year.parse().map_err(|_| bad())?;
    let week_number = digits(week, 2).ok_or_else(bad)?;
    let p = |y: i64| (y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400)).rem_euclid(7);
    let weeks = if p(year_number) == 4 || p(year_number - 1) == 3 {
        53
    } else {
        52
    };
    if week_number < 1 || week_number > weeks {
        return Err(failure(
            ErrorKey::WeekOutOfYear,
            &[year.into(), value.into()],
        ));
    }
    Ok(format!("{year_number:06}-W{week_number:02}"))
}

fn email(value: &str) -> Result<String, String> {
    let bad = || failure(ErrorKey::NotAnEmail, &[value.into()]);
    let (local, domain) = value.split_once('@').ok_or_else(bad)?;
    let local_ok = !local.is_empty()
        && local
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(c));
    let label_ok = |label: &str| {
        let bytes = label.as_bytes();
        !bytes.is_empty()
            && bytes.len() <= 63
            && bytes[0].is_ascii_alphanumeric()
            && bytes[bytes.len() - 1].is_ascii_alphanumeric()
            && bytes
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
    };
    if local_ok && !domain.is_empty() && domain.split('.').all(label_ok) {
        Ok(value.to_owned())
    } else {
        Err(bad())
    }
}

fn url(value: &str) -> Result<String, String> {
    let illegal = value
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || "<>\"{}|\\^`".contains(c));
    if illegal {
        return Err(invalid(value, "illegal character in URL"));
    }
    let absolute = value.split_once(':').is_some_and(|(scheme, _)| {
        scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    if absolute {
        Ok(value.to_owned())
    } else {
        Err(failure(ErrorKey::NotAbsoluteUrl, &[value.into()]))
    }
}

fn color(value: &str) -> Result<String, String> {
    let ok = value.len() == 7
        && value.starts_with('#')
        && value[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if ok {
        Ok(value.to_owned())
    } else {
        Err(failure(ErrorKey::NotAColor, &[value.into()]))
    }
}

fn number(value: &str) -> Result<Decimal, String> {
    if value.starts_with('+') {
        return Err(failure(ErrorKey::LeadingPlus, &[value.into()]));
    }
    Decimal::parse(value)
}

impl InputType {
    /// O texto do atributo `type`.
    pub fn token(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Search => "search",
            Self::Tel => "tel",
            Self::Password => "password",
            Self::Email => "email",
            Self::Url => "url",
            Self::Number => "number",
            Self::Range => "range",
            Self::Date => "date",
            Self::Time => "time",
            Self::DatetimeLocal => "datetime-local",
            Self::Month => "month",
            Self::Week => "week",
            Self::Color => "color",
            Self::Hidden => "hidden",
            Self::Checkbox => "checkbox",
            Self::Radio => "radio",
            Self::File => "file",
            Self::Submit => "submit",
            Self::Reset => "reset",
            Self::Button => "button",
            Self::Image => "image",
        }
    }

    /// A família do tipo.
    pub fn category(self) -> InputKind {
        match self {
            Self::Text | Self::Search | Self::Tel | Self::Password | Self::Email | Self::Url => {
                InputKind::Textual
            }
            Self::Number
            | Self::Range
            | Self::Date
            | Self::Time
            | Self::DatetimeLocal
            | Self::Month
            | Self::Week => InputKind::Ordered,
            _ => InputKind::Other,
        }
    }

    /// Se é texto livre.
    pub fn textual(self) -> bool {
        self.category() == InputKind::Textual
    }

    /// Se tem ordem (aceita `min`/`max`).
    pub fn ordered(self) -> bool {
        self.category() == InputKind::Ordered
    }

    /// Lê `value` pelas regras do tipo.
    ///
    /// # Errors
    /// O valor não é válido para o tipo.
    pub fn read(self, value: &str) -> Result<Parsed, String> {
        Ok(match self {
            Self::Email => Parsed::Text(email(value)?),
            Self::Url => Parsed::Text(url(value)?),
            Self::Number | Self::Range => Parsed::Number(number(value)?),
            Self::Date => Parsed::Text(date(value)?),
            Self::Time => Parsed::Text(time(value)?),
            Self::DatetimeLocal => {
                let (day, clock) = value
                    .split_once('T')
                    .ok_or_else(|| invalid(value, "expected yyyy-mm-ddThh:mm"))?;
                Parsed::Text(format!("{}T{}", date(day)?, time(clock)?))
            }
            Self::Month => {
                let (year, month) = value
                    .split_once('-')
                    .ok_or_else(|| invalid(value, "expected yyyy-mm"))?;
                match (digits(year, 4), digits(month, 2)) {
                    (Some(year), Some(month @ 1..=12)) => {
                        Parsed::Text(format!("{year:04}-{month:02}"))
                    }
                    _ => return Err(invalid(value, "expected yyyy-mm")),
                }
            }
            Self::Week => Parsed::Text(week(value)?),
            Self::Color => Parsed::Text(color(value)?),
            _ => Parsed::Text(value.to_owned()),
        })
    }

    /// Se o valor é válido para o tipo.
    pub fn accepts(self, value: &str) -> bool {
        self.read(value).is_ok()
    }
}

/// A declaração de um campo; vira [`Field`] por [`FieldSpec::build`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    name: String,
    kind: InputType,
    required: bool,
    min_length: Option<i32>,
    max_length: Option<i32>,
    pattern: Option<String>,
    min: Option<String>,
    max: Option<String>,
    step: Option<String>,
    multiple: bool,
}

impl FieldSpec {
    /// Um campo `name` do tipo `kind`, sem restrições.
    pub fn of(name: &str, kind: InputType) -> Self {
        Self {
            name: name.to_owned(),
            kind,
            required: false,
            min_length: None,
            max_length: None,
            pattern: None,
            min: None,
            max: None,
            step: None,
            multiple: false,
        }
    }

    /// Obrigatório.
    #[must_use]
    pub fn as_required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Comprimento mínimo.
    #[must_use]
    pub fn with_min_length(mut self, length: i32) -> Self {
        self.min_length = Some(length);
        self
    }

    /// Comprimento máximo.
    #[must_use]
    pub fn with_max_length(mut self, length: i32) -> Self {
        self.max_length = Some(length);
        self
    }

    /// Expressão regular que o valor inteiro deve casar.
    #[must_use]
    pub fn with_pattern(mut self, regex: &str) -> Self {
        self.pattern = Some(regex.to_owned());
        self
    }

    /// Valor mínimo (só tipos ordenados).
    #[must_use]
    pub fn with_min(mut self, value: &str) -> Self {
        self.min = Some(value.to_owned());
        self
    }

    /// Valor máximo (só tipos ordenados).
    #[must_use]
    pub fn with_max(mut self, value: &str) -> Self {
        self.max = Some(value.to_owned());
        self
    }

    /// Passo (só `number` e `range`); `any` desliga.
    #[must_use]
    pub fn with_step(mut self, value: &str) -> Self {
        self.step = Some(value.to_owned());
        self
    }

    /// Aceita vários valores.
    #[must_use]
    pub fn as_multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Confere a declaração: nome não vazio, comprimentos >= 0 e `min <= max`, regex compilável, `min`/`max` só em
    /// tipo ordenado, `step` positivo.
    ///
    /// # Errors
    /// A declaração é inconsistente.
    pub fn build(self) -> Result<Field, String> {
        if self.name.trim().is_empty() {
            return Err(failure(ErrorKey::FieldWithoutName, &[]));
        }
        if self.min_length.is_some_and(|n| n < 0) || self.max_length.is_some_and(|n| n < 0) {
            return Err(failure(
                ErrorKey::NegativeLength,
                &[self.name.as_str().into()],
            ));
        }
        if let (Some(min), Some(max)) = (self.min_length, self.max_length)
            && min > max
        {
            return Err(failure(
                ErrorKey::MinLengthAboveMax,
                &[
                    min.to_string().into(),
                    max.to_string().into(),
                    self.name.as_str().into(),
                ],
            ));
        }
        let step_size = self.step_size()?;
        let regex = match &self.pattern {
            Some(pattern) => Some(Regex::new(pattern).map_err(|cause| invalid(pattern, &cause))?),
            None => None,
        };
        let lower = self.bound(self.min.as_deref())?;
        let upper = self.bound(self.max.as_deref())?;
        Ok(Field {
            spec: self,
            regex,
            lower,
            upper,
            step_size,
        })
    }

    fn bound(&self, value: Option<&str>) -> Result<Option<Parsed>, String> {
        let Some(value) = value else { return Ok(None) };
        if !self.kind.ordered() {
            return Err(failure(
                ErrorKey::BoundOnUnordered,
                &[
                    value.into(),
                    self.kind.token().into(),
                    self.name.as_str().into(),
                ],
            ));
        }
        self.kind.read(value).map(Some)
    }

    fn step_size(&self) -> Result<Option<Decimal>, String> {
        let Some(step) = &self.step else {
            return Ok(None);
        };
        if !matches!(self.kind, InputType::Number | InputType::Range) {
            return Err(failure(
                ErrorKey::StepNotApplicable,
                &[self.kind.token().into(), self.name.as_str().into()],
            ));
        }
        if step == "any" {
            return Ok(None);
        }
        let size = Decimal::parse(step)?;
        if size.unscaled <= 0 {
            return Err(failure(ErrorKey::StepNotPositive, &[step.as_str().into()]));
        }
        Ok(Some(size))
    }
}

/// Um campo validado: serve para renderizar e para [`check`].
#[derive(Debug, Clone)]
pub struct Field {
    spec: FieldSpec,
    regex: Option<Regex>,
    lower: Option<Parsed>,
    upper: Option<Parsed>,
    step_size: Option<Decimal>,
}

impl PartialEq for Field {
    fn eq(&self, other: &Self) -> bool {
        self.spec == other.spec
    }
}

impl Field {
    /// A declaração.
    pub fn spec(&self) -> &FieldSpec {
        &self.spec
    }

    /// O nome.
    pub fn name(&self) -> &str {
        &self.spec.name
    }

    /// O tipo.
    pub fn kind(&self) -> InputType {
        self.spec.kind
    }

    /// Se é obrigatório.
    pub fn required(&self) -> bool {
        self.spec.required
    }

    /// O comprimento mínimo.
    pub fn min_length(&self) -> Option<i32> {
        self.spec.min_length
    }

    /// O comprimento máximo.
    pub fn max_length(&self) -> Option<i32> {
        self.spec.max_length
    }

    /// O `pattern`.
    pub fn pattern(&self) -> Option<&str> {
        self.spec.pattern.as_deref()
    }

    /// O mínimo.
    pub fn min(&self) -> Option<&str> {
        self.spec.min.as_deref()
    }

    /// O máximo.
    pub fn max(&self) -> Option<&str> {
        self.spec.max.as_deref()
    }

    /// O passo.
    pub fn step(&self) -> Option<&str> {
        self.spec.step.as_deref()
    }

    /// Se aceita vários valores.
    pub fn multiple(&self) -> bool {
        self.spec.multiple
    }
}

/// A regra violada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValidationRule {
    /// Obrigatório e vazio.
    Required,
    /// Não é do tipo.
    Invalid,
    /// Menor que o comprimento mínimo.
    TooShort,
    /// Maior que o comprimento máximo.
    TooLong,
    /// Não casa o `pattern`.
    Pattern,
    /// Abaixo do mínimo.
    BelowMin,
    /// Acima do máximo.
    AboveMax,
    /// Fora do passo.
    Step,
}

/// Um campo e a regra que ele violou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// O nome do campo.
    pub field: String,
    /// A regra.
    pub rule: ValidationRule,
}

/// Confere todos os `fields`; `values` dá os valores enviados de cada nome. Uma violação por campo.
pub fn check_all(fields: &[Field], values: impl Fn(&str) -> Vec<String>) -> Vec<Violation> {
    fields
        .iter()
        .filter_map(|field| check(field, &values(field.name())))
        .collect()
}

/// Confere um campo: valor vazio só falha `Required` (como o navegador); a ordem é tipo, texto, significado, e
/// vale a primeira regra violada entre todos os valores.
pub fn check(field: &Field, values: &[String]) -> Option<Violation> {
    let filled: Vec<String> = values
        .iter()
        .flat_map(|value| {
            if field.kind() == InputType::Email && field.multiple() {
                value
                    .split(',')
                    .map(|part| part.trim().to_owned())
                    .collect::<Vec<_>>()
            } else {
                vec![value.clone()]
            }
        })
        .filter(|value| !value.is_empty())
        .collect();
    let violation = |rule| {
        Some(Violation {
            field: field.name().to_owned(),
            rule,
        })
    };
    if filled.is_empty() {
        return if field.required() {
            violation(ValidationRule::Required)
        } else {
            None
        };
    }
    filled
        .iter()
        .find_map(|value| match field.kind().read(value) {
            Err(_) => violation(ValidationRule::Invalid),
            Ok(read) => text_rule(field, value)
                .or_else(|| range_rule(field, &read))
                .and_then(violation),
        })
}

fn text_rule(field: &Field, value: &str) -> Option<ValidationRule> {
    let length = i64::try_from(value.chars().count()).unwrap_or(i64::MAX);
    if field
        .min_length()
        .is_some_and(|min| length < i64::from(min))
    {
        return Some(ValidationRule::TooShort);
    }
    if field
        .max_length()
        .is_some_and(|max| length > i64::from(max))
    {
        return Some(ValidationRule::TooLong);
    }
    if field
        .regex
        .as_ref()
        .is_some_and(|regex| !regex.matches(value))
    {
        return Some(ValidationRule::Pattern);
    }
    None
}

fn range_rule(field: &Field, value: &Parsed) -> Option<ValidationRule> {
    if let Some(lower) = &field.lower
        && value.compare(lower) == Some(Ordering::Less)
    {
        return Some(ValidationRule::BelowMin);
    }
    if let Some(upper) = &field.upper
        && value.compare(upper) == Some(Ordering::Greater)
    {
        return Some(ValidationRule::AboveMax);
    }
    if let (Some(step), Parsed::Number(number)) = (field.step_size, value) {
        let base = match &field.lower {
            Some(Parsed::Number(lower)) => *lower,
            _ => Decimal {
                unscaled: 0,
                scale: 0,
            },
        };
        if number.off_step(base, step) {
            return Some(ValidationRule::Step);
        }
    }
    None
}

/// Uma opção de `select`: o valor enviado e o rótulo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
    /// O valor enviado.
    pub value: String,
    /// O rótulo mostrado.
    pub label: Text,
}

fn control_attributes(dialect: &dyn Dialect, tag: &str, field: &Field) -> Vec<Attribute> {
    let mut attributes = Vec::new();
    if tag == "input" {
        attributes.push(Attribute::trusted(
            "type",
            Some(dialect.input_type(field.kind()).to_owned()),
        ));
    }
    attributes.push(Attribute::trusted("name", Some(field.name().to_owned())));
    attributes.extend(dialect.constraints(tag, field));
    attributes
}

/// Um `<input>` do `field`; `PASSWORD` e `FILE` não ecoam o valor.
pub fn input_field(
    dialect: &dyn Dialect,
    field: &Field,
    value: &str,
    extra: impl IntoContent,
) -> Node {
    let mut content = control_attributes(dialect, "input", field);
    if !value.is_empty() && !matches!(field.kind(), InputType::Password | InputType::File) {
        content.push(Attribute::trusted("value", Some(value.to_owned())));
    }
    build("input", (content, extra))
}

/// Um checkbox ou radio com `value` fixo e `checked` opcional.
pub fn choice_field(dialect: &dyn Dialect, field: &Field, value: &str, checked: bool) -> Node {
    let mut content = control_attributes(dialect, "input", field);
    content.push(Attribute::trusted("value", Some(value.to_owned())));
    if checked {
        content.push(Attribute::trusted("checked", None));
    }
    build("input", content)
}

/// Um `<textarea>`; escreve `\n` antes do valor (o parser HTML descarta um newline inicial).
pub fn textarea_field(dialect: &dyn Dialect, field: &Field, value: &str) -> Node {
    let content = control_attributes(dialect, "textarea", field);
    build("textarea", (content, Node::Text(format!("\n{value}"))))
}

/// Um `<select>` com `options`; `multiple` automático se o campo aceita vários.
pub fn select_field(
    dialect: &dyn Dialect,
    field: &Field,
    options: &[SelectOption],
    selected: &[&str],
) -> Node {
    let mut content = control_attributes(dialect, "select", field);
    if field.multiple() {
        content.push(Attribute::trusted("multiple", None));
    }
    let children: Vec<Node> = options
        .iter()
        .map(|option| {
            let mut attributes = vec![Attribute::trusted("value", Some(option.value.clone()))];
            if selected.contains(&option.value.as_str()) {
                attributes.push(Attribute::trusted("selected", None));
            }
            build(
                "option",
                (attributes, Node::Text(option.label.value().to_owned())),
            )
        })
        .collect();
    build("select", (content, children))
}

/// `&` e afins para um valor que vai a um texto simples (para testes e logs).
pub fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    escape_into(&mut out, text);
    out
}
