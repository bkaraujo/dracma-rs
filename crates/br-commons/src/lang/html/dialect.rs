//! Diferenças entre HTML 4.01 Strict e HTML 5: doctype, `meta charset`, tipos de `input` e restrições de campo.

use super::form::{Field, InputType};
use super::node::{Attribute, Node, build};

/// Uma versão do HTML.
pub trait Dialect {
    /// O doctype.
    fn doctype(&self) -> &'static str;
    /// O `meta` que declara a codificação.
    fn meta_charset(&self, encoding: &str) -> Node;
    /// O `type` de `input` que esta versão entende para `kind`.
    fn input_type(&self, kind: InputType) -> &'static str;
    /// Os atributos de restrição de `field` no elemento `tag` (`input`, `textarea`...).
    fn constraints(&self, tag: &str, field: &Field) -> Vec<Attribute>;
    /// O doctype mais o HTML de `root`.
    fn document(&self, root: &Node) -> String {
        let mut out = String::with_capacity(4096);
        out.push_str(self.doctype());
        root.render_into(&mut out);
        out
    }
}

fn attr(name: &str, value: Option<String>) -> Attribute {
    Attribute::trusted(name, value)
}

/// HTML 5.
#[derive(Debug, Clone, Copy, Default)]
pub struct Html5Dialect;

impl Dialect for Html5Dialect {
    fn doctype(&self) -> &'static str {
        "<!DOCTYPE html>"
    }

    fn meta_charset(&self, encoding: &str) -> Node {
        build("meta", attr("charset", Some(encoding.to_owned())))
    }

    fn input_type(&self, kind: InputType) -> &'static str {
        kind.token()
    }

    fn constraints(&self, tag: &str, field: &Field) -> Vec<Attribute> {
        let mut out = Vec::new();
        if field.required() {
            out.push(attr("required", None));
        }
        let text = |out: &mut Vec<Attribute>, with_pattern: bool| {
            if let Some(length) = field.min_length() {
                out.push(attr("minlength", Some(length.to_string())));
            }
            if let Some(length) = field.max_length() {
                out.push(attr("maxlength", Some(length.to_string())));
            }
            if let (true, Some(pattern)) = (with_pattern, field.pattern()) {
                out.push(attr("pattern", Some(pattern.to_owned())));
            }
        };
        match tag {
            "textarea" => text(&mut out, false),
            "input" => {
                let kind = field.kind();
                if kind.textual() {
                    text(&mut out, true);
                } else if kind.ordered() {
                    for (name, value) in [
                        ("min", field.min()),
                        ("max", field.max()),
                        ("step", field.step()),
                    ] {
                        if let Some(value) = value {
                            out.push(attr(name, Some(value.to_owned())));
                        }
                    }
                }
                if field.multiple() && matches!(kind, InputType::Email | InputType::File) {
                    out.push(attr("multiple", None));
                }
            }
            _ => {}
        }
        out
    }
}

/// HTML 4.01 Strict.
#[derive(Debug, Clone, Copy, Default)]
pub struct Html4Dialect;

impl Dialect for Html4Dialect {
    fn doctype(&self) -> &'static str {
        "<!DOCTYPE HTML PUBLIC \"-//W3C//DTD HTML 4.01//EN\" \"http://www.w3.org/TR/html4/strict.dtd\">"
    }

    fn meta_charset(&self, encoding: &str) -> Node {
        build(
            "meta",
            (
                attr("http-equiv", Some("Content-Type".to_owned())),
                attr("content", Some(format!("text/html; charset={encoding}"))),
            ),
        )
    }

    fn input_type(&self, kind: InputType) -> &'static str {
        use InputType::{
            Button, Checkbox, File, Hidden, Image, Password, Radio, Reset, Submit, Text,
        };
        if matches!(
            kind,
            Text | Password | Checkbox | Radio | Submit | Reset | File | Hidden | Image | Button
        ) {
            kind.token()
        } else {
            Text.token()
        }
    }

    fn constraints(&self, tag: &str, field: &Field) -> Vec<Attribute> {
        match (tag, field.max_length()) {
            ("input", Some(length)) if field.kind().textual() => {
                vec![attr("maxlength", Some(length.to_string()))]
            }
            _ => Vec::new(),
        }
    }
}
