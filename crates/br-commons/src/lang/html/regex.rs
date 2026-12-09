//! Um motor de expressão regular mínimo para o `pattern` dos campos (`java.util.regex` não existe aqui, nem
//! crates de terceiros). Casa o texto **inteiro**, como `Matcher.matches`.
//!
//! Suporta: literais, `.`, classes `[a-z]`/`[^..]`, `\d \D \w \W \s \S` e escapes, grupos `( )` e `(?: )`,
//! alternância `|`, quantificadores `* + ? {n} {n,} {n,m}` (gulosos) e as âncoras `^ $` (ignoradas). Não há
//! referência retroativa, olhar-adiante, nem modificadores.

#[derive(Debug, Clone)]
enum Node {
    Char(char),
    Any,
    Class { negated: bool, items: Vec<Item> },
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Repeat(Box<Node>, usize, Option<usize>),
}

#[derive(Debug, Clone)]
enum Item {
    Range(char, char),
    Digit(bool),
    Word(bool),
    Space(bool),
}

impl Item {
    fn matches(&self, c: char) -> bool {
        match self {
            Self::Range(low, high) => (*low..=*high).contains(&c),
            Self::Digit(positive) => c.is_ascii_digit() == *positive,
            Self::Word(positive) => (c.is_ascii_alphanumeric() || c == '_') == *positive,
            Self::Space(positive) => c.is_whitespace() == *positive,
        }
    }
}

/// Uma expressão compilada.
#[derive(Debug, Clone)]
pub struct Regex {
    root: Node,
}

struct Parser {
    chars: Vec<char>,
    position: usize,
}

type Parsed<T> = Result<T, String>;

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.position += 1;
        Some(c)
    }

    fn alternation(&mut self) -> Parsed<Node> {
        let mut branches = vec![self.sequence()?];
        while self.peek() == Some('|') {
            self.position += 1;
            branches.push(self.sequence()?);
        }
        Ok(if branches.len() == 1 {
            branches.remove(0)
        } else {
            Node::Alt(branches)
        })
    }

    fn sequence(&mut self) -> Parsed<Node> {
        let mut items = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let atom = self.atom()?;
            if let Some(atom) = atom {
                items.push(self.quantified(atom)?);
            }
        }
        Ok(Node::Seq(items))
    }

    fn quantified(&mut self, atom: Node) -> Parsed<Node> {
        let (min, max) = match self.peek() {
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('?') => (0, Some(1)),
            Some('{') => return self.counted(atom),
            _ => return Ok(atom),
        };
        self.position += 1;
        Ok(Node::Repeat(Box::new(atom), min, max))
    }

    fn counted(&mut self, atom: Node) -> Parsed<Node> {
        self.position += 1;
        let number = |parser: &mut Self| {
            let start = parser.position;
            while parser.peek().is_some_and(|c| c.is_ascii_digit()) {
                parser.position += 1;
            }
            parser.chars[start..parser.position]
                .iter()
                .collect::<String>()
                .parse::<usize>()
                .ok()
        };
        let min = number(self).ok_or("quantificador inválido")?;
        let max = if self.peek() == Some(',') {
            self.position += 1;
            number(self)
        } else {
            Some(min)
        };
        if self.next() != Some('}') || max.is_some_and(|max| max < min) {
            return Err("quantificador inválido".to_owned());
        }
        Ok(Node::Repeat(Box::new(atom), min, max))
    }

    fn atom(&mut self) -> Parsed<Option<Node>> {
        let Some(c) = self.next() else {
            return Ok(None);
        };
        Ok(Some(match c {
            '.' => Node::Any,
            '^' | '$' => return Ok(None),
            '(' => {
                if self.peek() == Some('?') {
                    self.position += 1;
                    if self.next() != Some(':') {
                        return Err("grupo não suportado".to_owned());
                    }
                }
                let inner = self.alternation()?;
                if self.next() != Some(')') {
                    return Err("grupo sem fechamento".to_owned());
                }
                inner
            }
            '[' => self.class()?,
            '\\' => match self.escape()? {
                Ok(item) => Node::Class {
                    negated: false,
                    items: vec![item],
                },
                Err(literal) => Node::Char(literal),
            },
            '*' | '+' | '?' => return Err("nada a repetir".to_owned()),
            other => Node::Char(other),
        }))
    }

    /// `Ok(item)` para classes (`\d`), `Err(c)` para o literal escapado.
    fn escape(&mut self) -> Parsed<Result<Item, char>> {
        let c = self.next().ok_or("escape incompleto")?;
        Ok(match c {
            'd' => Ok(Item::Digit(true)),
            'D' => Ok(Item::Digit(false)),
            'w' => Ok(Item::Word(true)),
            'W' => Ok(Item::Word(false)),
            's' => Ok(Item::Space(true)),
            'S' => Ok(Item::Space(false)),
            'n' => Err('\n'),
            't' => Err('\t'),
            'r' => Err('\r'),
            other => Err(other),
        })
    }

    fn class(&mut self) -> Parsed<Node> {
        let negated = self.peek() == Some('^');
        if negated {
            self.position += 1;
        }
        let mut items = Vec::new();
        let mut first = true;
        loop {
            let c = self.next().ok_or("classe sem fechamento")?;
            if c == ']' && !first {
                break;
            }
            first = false;
            let low = if c == '\\' {
                match self.escape()? {
                    Ok(item) => {
                        items.push(item);
                        continue;
                    }
                    Err(literal) => literal,
                }
            } else {
                c
            };
            if self.peek() == Some('-')
                && self.chars.get(self.position + 1).is_some_and(|n| *n != ']')
            {
                self.position += 1;
                let high = self.next().ok_or("classe sem fechamento")?;
                let high = if high == '\\' {
                    self.escape()?.err().ok_or("intervalo inválido")?
                } else {
                    high
                };
                if high < low {
                    return Err("intervalo inválido".to_owned());
                }
                items.push(Item::Range(low, high));
            } else {
                items.push(Item::Range(low, low));
            }
        }
        Ok(Node::Class { negated, items })
    }
}

fn matches_here(
    node: &Node,
    text: &[char],
    position: usize,
    next: &mut dyn FnMut(usize) -> bool,
) -> bool {
    match node {
        Node::Char(expected) => text.get(position) == Some(expected) && next(position + 1),
        Node::Any => position < text.len() && text[position] != '\n' && next(position + 1),
        Node::Class { negated, items } => match text.get(position) {
            Some(c) => items.iter().any(|item| item.matches(*c)) != *negated && next(position + 1),
            None => false,
        },
        Node::Seq(items) => sequence(items, text, position, next),
        Node::Alt(branches) => branches
            .iter()
            .any(|branch| matches_here(branch, text, position, next)),
        Node::Repeat(inner, min, max) => repeat(inner, *min, *max, 0, text, position, next),
    }
}

fn sequence(
    items: &[Node],
    text: &[char],
    position: usize,
    next: &mut dyn FnMut(usize) -> bool,
) -> bool {
    match items.split_first() {
        None => next(position),
        Some((head, rest)) => matches_here(head, text, position, &mut |after| {
            sequence(rest, text, after, next)
        }),
    }
}

fn repeat(
    inner: &Node,
    min: usize,
    max: Option<usize>,
    count: usize,
    text: &[char],
    position: usize,
    next: &mut dyn FnMut(usize) -> bool,
) -> bool {
    if max.is_none_or(|max| count < max) {
        let more = matches_here(inner, text, position, &mut |after| {
            // um passo vazio que já cumpriu o mínimo não progride: evita laço infinito
            (after != position || count < min)
                && repeat(inner, min, max, count + 1, text, after, next)
        });
        if more {
            return true;
        }
    }
    count >= min && next(position)
}

impl Regex {
    /// Compila `pattern`.
    ///
    /// # Errors
    /// Expressão malformada ou fora do subconjunto suportado.
    pub fn new(pattern: &str) -> Result<Self, String> {
        let mut parser = Parser {
            chars: pattern.chars().collect(),
            position: 0,
        };
        let root = parser.alternation()?;
        if parser.position != parser.chars.len() {
            return Err("parêntese sem abertura".to_owned());
        }
        Ok(Self { root })
    }

    /// Se a expressão casa o texto inteiro.
    pub fn matches(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let length = chars.len();
        matches_here(&self.root, &chars, 0, &mut |end| end == length)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(pattern: &str, text: &str) -> bool {
        Regex::new(pattern).unwrap().matches(text)
    }

    #[test]
    fn matches_the_whole_text() {
        assert!(ok("[A-Z]{3}-\\d{4}", "ABC-1234"));
        assert!(!ok("[A-Z]{3}-\\d{4}", "ABC-12345"));
        assert!(!ok("abc", "xabcx"));
        assert!(ok("a|bc", "bc"));
        assert!(ok("(?:ab)+c?", "ababc"));
        assert!(ok("\\w+@\\w+\\.com", "ana@site.com"));
        assert!(ok("[^0-9]*", "abc"));
        assert!(!ok("[^0-9]*", "ab1"));
        assert!(ok("(a*)*b", "aab"));
    }

    #[test]
    fn rejects_malformed_patterns() {
        for pattern in ["(", ")", "[a-", "*a", "a{2,1}", "a{x}", "[z-a]"] {
            assert!(Regex::new(pattern).is_err(), "{pattern}");
        }
    }
}
