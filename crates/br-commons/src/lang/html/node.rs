//! O núcleo da DSL: [`Node`], [`Attribute`] e a mistura de ambos que um elemento aceita ([`IntoContent`]).

use crate::locale::{ErrorKey, Errors, Text};

/// Um atributo; `value` ausente é atributo booleano (`disabled`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    name: String,
    value: Option<String>,
}

fn letter(c: char) -> bool {
    c.is_ascii_alphabetic()
}

fn is_tag(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(letter) && chars.all(|c| letter(c) || c.is_ascii_digit() || c == '-')
}

fn is_attribute(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| letter(c) || "_:@".contains(c))
        && chars.all(|c| letter(c) || c.is_ascii_digit() || "_:.@-".contains(c))
}

impl Attribute {
    /// Um atributo com nome livre (não é escapado, então é validado: `[A-Za-z_:@][A-Za-z0-9_:.@-]*`).
    ///
    /// # Errors
    /// Nome inválido.
    pub fn new(name: &str, value: Option<&str>) -> Result<Self, String> {
        if !is_attribute(name) {
            return Err(
                Errors::message(ErrorKey::InvalidAttributeName, &[name.into()])
                    .value()
                    .to_owned(),
            );
        }
        Ok(Self::trusted(name, value.map(str::to_owned)))
    }

    /// Para nomes fixos do código (já sabidamente válidos).
    pub(crate) fn trusted(name: &str, value: Option<String>) -> Self {
        Self {
            name: name.to_owned(),
            value,
        }
    }

    /// O nome.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// O valor; `None` em atributo booleano.
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    fn render(&self, out: &mut String) {
        out.push(' ');
        out.push_str(&self.name);
        if let Some(value) = &self.value {
            out.push_str("=\"");
            escape_into(out, value);
            out.push('"');
        }
    }
}

/// Troca `& < > " '` por entidades; igual para texto e atributo (que vai sempre entre aspas duplas).
pub fn escape_into(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
}

const VOID: [&str; 17] = [
    "area", "base", "basefont", "br", "col", "embed", "frame", "hr", "img", "input", "isindex",
    "link", "meta", "param", "source", "track", "wbr",
];

/// Um elemento: tag, atributos e filhos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    tag: String,
    attributes: Vec<Attribute>,
    children: Vec<Node>,
}

impl Element {
    /// O nome da tag.
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// Os atributos, na ordem.
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }

    /// Os filhos.
    pub fn children(&self) -> &[Node] {
        &self.children
    }
}

/// Um nó: elemento, texto (escapado), fragmento (vários nós sem invólucro) ou marcação crua.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// `<tag attrs>filhos</tag>`; os void (`br`, `input`...) não têm filhos nem fechamento.
    Element(Element),
    /// Texto, escapado ao renderizar.
    Text(String),
    /// Vários nós sem invólucro.
    Fragment(Vec<Node>),
    /// Marcação **sem escape**: só markup revisado, nunca dado externo.
    Raw(String),
}

impl Node {
    /// Escreve o HTML em `out`.
    pub fn render_into(&self, out: &mut String) {
        match self {
            Self::Element(element) => {
                out.push('<');
                out.push_str(&element.tag);
                for attribute in &element.attributes {
                    attribute.render(out);
                }
                out.push('>');
                if VOID.contains(&element.tag.as_str()) {
                    return;
                }
                for child in &element.children {
                    child.render_into(out);
                }
                out.push_str("</");
                out.push_str(&element.tag);
                out.push('>');
            }
            Self::Text(text) => escape_into(out, text),
            Self::Fragment(nodes) => nodes.iter().for_each(|node| node.render_into(out)),
            Self::Raw(markup) => out.push_str(markup),
        }
    }

    /// O HTML.
    pub fn render(&self) -> String {
        let mut out = String::with_capacity(256);
        self.render_into(&mut out);
        out
    }
}

/// O que um elemento aceita: atributos e nós, em qualquer ordem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// Um atributo.
    Attribute(Attribute),
    /// Um nó filho.
    Node(Node),
}

/// Algo que vira conteúdo de elemento. Vários itens entram como tupla: `div((cls("x"), p(text(t))))`.
pub trait IntoContent {
    /// Acrescenta o conteúdo a `out`.
    fn collect(self, out: &mut Vec<Content>);
}

impl IntoContent for Attribute {
    fn collect(self, out: &mut Vec<Content>) {
        out.push(Content::Attribute(self));
    }
}

impl IntoContent for Node {
    fn collect(self, out: &mut Vec<Content>) {
        out.push(Content::Node(self));
    }
}

impl IntoContent for Content {
    fn collect(self, out: &mut Vec<Content>) {
        out.push(self);
    }
}

impl IntoContent for () {
    fn collect(self, _out: &mut Vec<Content>) {}
}

impl<T: IntoContent> IntoContent for Option<T> {
    fn collect(self, out: &mut Vec<Content>) {
        if let Some(inner) = self {
            inner.collect(out);
        }
    }
}

impl<T: IntoContent> IntoContent for Vec<T> {
    fn collect(self, out: &mut Vec<Content>) {
        for item in self {
            item.collect(out);
        }
    }
}

macro_rules! tuples {
    ($(($($name:ident),+))+) => {
        $(
            #[allow(non_snake_case)]
            impl<$($name: IntoContent),+> IntoContent for ($($name,)+) {
                fn collect(self, out: &mut Vec<Content>) {
                    let ($($name,)+) = self;
                    $($name.collect(out);)+
                }
            }
        )+
    };
}

tuples! {
    (A)
    (A, B)
    (A, B, C)
    (A, B, C, D)
    (A, B, C, D, E)
    (A, B, C, D, E, F)
    (A, B, C, D, E, F, G)
    (A, B, C, D, E, F, G, H)
    (A, B, C, D, E, F, G, H, I)
    (A, B, C, D, E, F, G, H, I, J)
}

pub(crate) fn build(tag: &str, content: impl IntoContent) -> Node {
    let mut items = Vec::new();
    content.collect(&mut items);
    let mut attributes = Vec::new();
    let mut children = Vec::new();
    for item in items {
        match item {
            Content::Attribute(attribute) => attributes.push(attribute),
            Content::Node(node) => children.push(node),
        }
    }
    Node::Element(Element {
        tag: tag.to_owned(),
        attributes,
        children,
    })
}

/// Uma tag sem fábrica (`my-widget`); o nome é validado (`[A-Za-z][A-Za-z0-9-]*`).
///
/// # Errors
/// Nome de tag inválido.
pub fn element(tag: &str, content: impl IntoContent) -> Result<Node, String> {
    if !is_tag(tag) {
        return Err(Errors::message(ErrorKey::InvalidTagName, &[tag.into()])
            .value()
            .to_owned());
    }
    Ok(build(tag, content))
}

/// Um texto de interface ou dado; é escapado ao renderizar.
pub fn text(text: &Text) -> Node {
    Node::Text(text.value().to_owned())
}

/// Vários nós sem invólucro.
pub fn fragment(nodes: impl IntoIterator<Item = Node>) -> Node {
    Node::Fragment(nodes.into_iter().collect())
}

/// Um nó por item (o laço).
pub fn each<T>(items: impl IntoIterator<Item = T>, render: impl Fn(T) -> Node) -> Node {
    Node::Fragment(items.into_iter().map(render).collect())
}

/// O nó só se `condition`; senão, um fragmento vazio. O nó é calculado só se a condição vale.
pub fn when(condition: bool, node: impl FnOnce() -> Node) -> Node {
    if condition {
        node()
    } else {
        Node::Fragment(Vec::new())
    }
}

/// Marcação **sem escape**. Só markup revisado: nunca dado externo.
pub fn raw(markup: &str) -> Node {
    Node::Raw(markup.to_owned())
}

/// O conteúdo de um `<script>` inline, sem escape; recusa `</script`.
///
/// # Errors
/// O código contém o fechamento da tag.
pub fn script_text(js: &str) -> Result<Node, String> {
    raw_content("script", js)
}

/// O conteúdo de um `<style>` inline, sem escape; recusa `</style`.
///
/// # Errors
/// O código contém o fechamento da tag.
pub fn style_text(css: &str) -> Result<Node, String> {
    raw_content("style", css)
}

fn raw_content(tag: &str, code: &str) -> Result<Node, String> {
    let closing = format!("</{tag}");
    if crate::strings::lower(code).contains(&closing) {
        return Err(
            Errors::message(ErrorKey::RawContentClosingTag, &[tag.into()])
                .value()
                .to_owned(),
        );
    }
    Ok(Node::Raw(code.to_owned()))
}
