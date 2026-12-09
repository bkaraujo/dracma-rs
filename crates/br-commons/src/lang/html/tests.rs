use super::form::{
    FieldSpec, InputType, SelectOption, ValidationRule, check, check_all, choice_field,
    input_field, select_field, textarea_field,
};
use super::html4::{self, Html4Dialect};
use super::html5::*;
use super::node::{self, Attribute};
use crate::locale::Text;

fn data(value: &str) -> Text {
    Text::data(value)
}

#[test]
fn page_renders_with_escaped_text_and_attributes() {
    let items = ["a & b", "<c>"];
    let page = document(&html((
        lang("pt-BR"),
        head((Html5Dialect.meta_charset("UTF-8"), title(text(&data("T"))))),
        body((
            cls("app \"x\""),
            h1(text(&data("Olá"))),
            ul(each(items, |item| li(text(&data(item))))),
            when(true, || a((href("/admin?a=1&b=2"), text(&data("adm"))))),
            when(false, || p(())),
        )),
    )));
    assert_eq!(
        page,
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><meta charset=\"UTF-8\"><title>T</title></head>\
         <body class=\"app &quot;x&quot;\"><h1>Olá</h1><ul><li>a &amp; b</li><li>&lt;c&gt;</li></ul>\
         <a href=\"/admin?a=1&amp;b=2\">adm</a></body></html>"
    );
}

#[test]
fn void_elements_drop_children_and_flags_have_no_value() {
    assert_eq!(br(text(&data("descartado"))).render(), "<br>");
    assert_eq!(
        input((type_("checkbox"), checked(), disabled(), name("x"))).render(),
        "<input type=\"checkbox\" checked disabled name=\"x\">"
    );
    assert_eq!(fragment([p(()), p(())]).render(), "<p></p><p></p>");
    assert_eq!(p(Some(id("a"))).render(), "<p id=\"a\"></p>");
}

#[test]
fn names_are_validated_and_raw_is_the_only_unescaped_node() {
    assert!(Attribute::new("data-x", Some("1")).is_ok());
    assert!(Attribute::new("a b", None).is_err());
    assert!(Attribute::new("", None).is_err());
    assert!(Attribute::new("onclick=\"x\"", None).is_err());
    assert!(node::element("my-widget", ()).is_ok());
    assert!(node::element("1x", ()).is_err());
    assert!(node::element("a b", ()).is_err());
    assert_eq!(raw("<b>x</b>").render(), "<b>x</b>");
    assert_eq!(
        script_text("if (a < b) f();").unwrap().render(),
        "if (a < b) f();"
    );
    assert!(script_text("x</SCRIPT>").is_err());
    assert!(style_text("a{}</style>").is_err());
    assert_eq!(data_attr("x", "1").unwrap().name(), "data-x");
}

#[test]
fn human_readable_attributes_take_text_and_keywords_take_enums() {
    let node = form((
        method(FormMethod::Post),
        enctype(FormEnctype::Multipart),
        button((
            button_type(ButtonType::Submit),
            title_attr(&data("t")),
            text(&data("ok")),
        )),
        input((placeholder(&data("nome")), aria_label(&data("n")))),
    ));
    assert_eq!(
        node.render(),
        "<form method=\"post\" enctype=\"multipart/form-data\"><button type=\"submit\" title=\"t\">ok</button>\
         <input placeholder=\"nome\" aria-label=\"n\"></form>"
    );
}

#[test]
fn dialects_differ_in_doctype_charset_and_input_types() {
    assert_eq!(Html5Dialect.doctype(), "<!DOCTYPE html>");
    assert!(Html4Dialect.doctype().contains("HTML 4.01"));
    assert_eq!(
        Html4Dialect.meta_charset("UTF-8").render(),
        "<meta http-equiv=\"Content-Type\" content=\"text/html; charset=UTF-8\">"
    );
    assert_eq!(Html4Dialect.input_type(InputType::Email), "text");
    assert_eq!(Html5Dialect.input_type(InputType::Email), "email");
    let page = html4::document(&html4::html(html4::body(html4::tt(html4::text(&data(
        "x",
    ))))));
    assert!(
        page.starts_with("<!DOCTYPE HTML PUBLIC") && page.ends_with("<tt>x</tt></body></html>")
    );
}

#[test]
fn field_spec_rejects_inconsistent_declarations() {
    assert!(FieldSpec::of(" ", InputType::Text).build().is_err());
    assert!(
        FieldSpec::of("a", InputType::Text)
            .with_min_length(-1)
            .build()
            .is_err()
    );
    assert!(
        FieldSpec::of("a", InputType::Text)
            .with_min_length(5)
            .with_max_length(2)
            .build()
            .is_err()
    );
    assert!(
        FieldSpec::of("a", InputType::Text)
            .with_pattern("(")
            .build()
            .is_err()
    );
    assert!(
        FieldSpec::of("a", InputType::Text)
            .with_min("1")
            .build()
            .is_err()
    );
    assert!(
        FieldSpec::of("a", InputType::Date)
            .with_step("1")
            .build()
            .is_err()
    );
    assert!(
        FieldSpec::of("a", InputType::Number)
            .with_step("0")
            .build()
            .is_err()
    );
    assert!(
        FieldSpec::of("a", InputType::Number)
            .with_step("any")
            .build()
            .is_ok()
    );
    assert!(
        FieldSpec::of("a", InputType::Number)
            .with_min("abc")
            .build()
            .is_err()
    );
}

#[test]
fn input_types_read_and_validate_values() {
    use InputType::*;
    assert!(
        Email.accepts("a.b+c@site.com.br") && !Email.accepts("a@") && !Email.accepts("sem-arroba")
    );
    assert!(
        Url.accepts("https://x.com/a?b=1")
            && !Url.accepts("/relativa")
            && !Url.accepts("http://a b")
    );
    assert!(
        Number.accepts("-1.5e2")
            && !Number.accepts("+1")
            && !Number.accepts("abc")
            && !Number.accepts("")
    );
    assert!(
        Date.accepts("2024-02-29") && !Date.accepts("2023-02-29") && !Date.accepts("2024-13-01")
    );
    assert!(Time.accepts("23:59") && Time.accepts("10:00:30.5") && !Time.accepts("24:00"));
    assert!(DatetimeLocal.accepts("2024-01-05T10:30") && !DatetimeLocal.accepts("2024-01-05"));
    assert!(Month.accepts("2024-12") && !Month.accepts("2024-13"));
    assert!(Week.accepts("2020-W53") && !Week.accepts("2021-W53") && !Week.accepts("2021-W00"));
    assert!(Color.accepts("#a1B2c3") && !Color.accepts("#abc"));
    assert!(Text.accepts("qualquer coisa"));
}

#[test]
fn validation_reports_the_first_rule_violated_per_field() {
    let email = FieldSpec::of("email", InputType::Email)
        .as_required()
        .with_max_length(12)
        .build()
        .unwrap();
    let age = FieldSpec::of("age", InputType::Number)
        .with_min("18")
        .with_max("120")
        .with_step("2")
        .build()
        .unwrap();
    let code = FieldSpec::of("code", InputType::Text)
        .with_pattern("[A-Z]{3}-\\d+")
        .with_min_length(5)
        .build()
        .unwrap();
    let rule = |field, values: &[&str]| {
        check(
            field,
            &values.iter().map(|v| (*v).to_owned()).collect::<Vec<_>>(),
        )
        .map(|v| v.rule)
    };
    assert_eq!(rule(&email, &[]), Some(ValidationRule::Required));
    assert_eq!(rule(&email, &[""]), Some(ValidationRule::Required));
    assert_eq!(rule(&email, &["x"]), Some(ValidationRule::Invalid));
    assert_eq!(
        rule(&email, &["ana@muito-longo.com"]),
        Some(ValidationRule::TooLong)
    );
    assert_eq!(rule(&email, &["a@b.co"]), None);
    assert_eq!(rule(&age, &["17"]), Some(ValidationRule::BelowMin));
    assert_eq!(rule(&age, &["121"]), Some(ValidationRule::AboveMax));
    assert_eq!(rule(&age, &["19"]), Some(ValidationRule::Step));
    assert_eq!(rule(&age, &["20"]), None);
    assert_eq!(rule(&age, &[]), None);
    assert_eq!(rule(&code, &["AB-1"]), Some(ValidationRule::TooShort));
    assert_eq!(rule(&code, &["abc-123"]), Some(ValidationRule::Pattern));
    assert_eq!(rule(&code, &["ABC-123"]), None);

    let multiple = FieldSpec::of("to", InputType::Email)
        .as_multiple()
        .build()
        .unwrap();
    assert_eq!(rule(&multiple, &["a@b.co, c@d.com"]), None);
    assert_eq!(
        rule(&multiple, &["a@b.co, ruim"]),
        Some(ValidationRule::Invalid)
    );

    let violations = check_all(&[email, age], |name| {
        if name == "age" {
            vec!["10".to_owned()]
        } else {
            vec!["a@b.co".to_owned()]
        }
    });
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].field, "age");
}

#[test]
fn controls_render_per_dialect() {
    let email = FieldSpec::of("email", InputType::Email)
        .as_required()
        .with_max_length(120)
        .build()
        .unwrap();
    let age = FieldSpec::of("age", InputType::Number)
        .with_min("18")
        .with_step("1")
        .build()
        .unwrap();
    let pass = FieldSpec::of("pw", InputType::Password).build().unwrap();
    let terms = FieldSpec::of("terms", InputType::Checkbox).build().unwrap();
    let bio = FieldSpec::of("bio", InputType::Text)
        .with_max_length(10)
        .build()
        .unwrap();
    let plan = FieldSpec::of("plan", InputType::Text)
        .as_multiple()
        .build()
        .unwrap();

    assert_eq!(
        input_field(&Html5Dialect, &email, "a\"b", id("e")).render(),
        "<input type=\"email\" name=\"email\" required maxlength=\"120\" value=\"a&quot;b\" id=\"e\">"
    );
    assert_eq!(
        input_field(&Html4Dialect, &email, "", ()).render(),
        "<input type=\"text\" name=\"email\" maxlength=\"120\">"
    );
    assert_eq!(
        input_field(&Html5Dialect, &age, "20", ()).render(),
        "<input type=\"number\" name=\"age\" min=\"18\" step=\"1\" value=\"20\">"
    );
    assert_eq!(
        input_field(&Html5Dialect, &pass, "segredo", ()).render(),
        "<input type=\"password\" name=\"pw\">"
    );
    assert_eq!(
        choice_field(&Html5Dialect, &terms, "yes", true).render(),
        "<input type=\"checkbox\" name=\"terms\" value=\"yes\" checked>"
    );
    assert_eq!(
        textarea_field(&Html5Dialect, &bio, "<x>").render(),
        "<textarea name=\"bio\" maxlength=\"10\">\n&lt;x&gt;</textarea>"
    );
    let options = [
        SelectOption {
            value: "pro".into(),
            label: data("Pro"),
        },
        SelectOption {
            value: "free".into(),
            label: data("Grátis"),
        },
    ];
    assert_eq!(
        select_field(&Html5Dialect, &plan, &options, &["free"]).render(),
        "<select name=\"plan\" multiple><option value=\"pro\">Pro</option><option value=\"free\" selected>Grátis</option></select>"
    );
}
