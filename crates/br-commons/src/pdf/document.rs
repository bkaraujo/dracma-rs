//! Estrutura do arquivo PDF: tabela de referências cruzadas (clássica e em fluxo), objetos, fluxos de objetos,
//! criptografia padrão (revisões 2 a 4) e árvore de páginas. Se a estrutura estiver quebrada, o arquivo é reconstruído varrendo os objetos.

use super::crypt::{PADDING, aes_pdf_decrypt, md5, rc4};
use super::filter;
use super::object::{Dict, Obj, Parser, Stream, is_space};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Por que um documento não abriu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OpenError {
    Password,
    Unreadable,
}

#[derive(Debug, Clone, Copy)]
enum Entry {
    Offset(usize),
    InStream(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Method {
    Identity,
    Rc4,
    Aes,
}

#[derive(Debug)]
struct Crypt {
    key: Vec<u8>,
    streams: Method,
    strings: Method,
}

impl Crypt {
    fn object_key(&self, number: u32, generation: u16, method: Method) -> Vec<u8> {
        let mut seed = self.key.clone();
        seed.extend_from_slice(&number.to_le_bytes()[..3]);
        seed.extend_from_slice(&generation.to_le_bytes());
        if method == Method::Aes {
            seed.extend_from_slice(b"sAlT");
        }
        let digest = md5(&seed);
        digest[..(self.key.len() + 5).min(16)].to_vec()
    }

    fn decrypt(&self, method: Method, number: u32, generation: u16, data: &[u8]) -> Vec<u8> {
        match method {
            Method::Identity => data.to_vec(),
            Method::Rc4 => rc4(&self.object_key(number, generation, method), data),
            Method::Aes => aes_pdf_decrypt(&self.object_key(number, generation, method), data)
                .unwrap_or_default(),
        }
    }
}

/// Uma página: o dicionário dela com o que herda da árvore.
pub(super) struct Page {
    pub resources: Dict,
    /// Canto inferior esquerdo da caixa de corte (x, y), a origem das coordenadas do texto.
    pub origin: (f64, f64),
    pub contents: Vec<Obj>,
}

pub(super) struct Document<'a> {
    data: &'a [u8],
    xref: HashMap<u32, Entry>,
    trailer: Dict,
    cache: RefCell<HashMap<u32, Obj>>,
    object_streams: RefCell<HashMap<u32, Rc<HashMap<u32, Obj>>>>,
    crypt: Option<Crypt>,
    encrypt_object: Option<u32>,
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|at| at + from)
}

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .rposition(|window| window == needle)
}

impl<'a> Document<'a> {
    pub(super) fn open(data: &'a [u8], password: &[u8]) -> Result<Self, OpenError> {
        if find(&data[..data.len().min(1024)], b"%PDF-", 0).is_none() {
            return Err(OpenError::Unreadable);
        }
        let mut document = Self {
            data,
            xref: HashMap::new(),
            trailer: Dict::new(),
            cache: RefCell::default(),
            object_streams: RefCell::default(),
            crypt: None,
            encrypt_object: None,
        };
        let mut rebuilt = false;
        if document.read_xref().is_none() {
            document.reconstruct();
            rebuilt = true;
        }
        document.setup_crypt(password)?;
        if !document.has_catalog() {
            if rebuilt {
                return Err(OpenError::Unreadable);
            }
            document.crypt = None;
            document.xref.clear();
            document.trailer.clear();
            document.cache.borrow_mut().clear();
            document.object_streams.borrow_mut().clear();
            document.reconstruct();
            document.setup_crypt(password)?;
            rebuilt = true;
            if !document.has_catalog() {
                return Err(OpenError::Unreadable);
            }
        }
        if rebuilt {
            document.register_object_streams();
        }
        Ok(document)
    }

    fn has_catalog(&self) -> bool {
        self.catalog()
            .is_some_and(|catalog| catalog.contains_key("Pages"))
    }

    fn catalog(&self) -> Option<Dict> {
        self.resolve(self.trailer.get("Root")?).as_dict().cloned()
    }

    // ---- referências cruzadas ----

    fn read_xref(&mut self) -> Option<()> {
        let tail_from = self.data.len().saturating_sub(2048);
        let at = tail_from + rfind(&self.data[tail_from..], b"startxref")?;
        let mut parser = Parser::new(self.data, at + 9, false);
        let mut next = Some(usize::try_from(parser.parse()?.as_i64()?).ok()?);
        let mut seen = HashSet::new();
        let mut first = true;
        while let Some(offset) = next {
            if !seen.insert(offset) || offset >= self.data.len() {
                return if first { None } else { Some(()) };
            }
            let (trailer, hybrid) = self.read_xref_section(offset)?;
            if let Some(stream_offset) = hybrid.and_then(|o| usize::try_from(o).ok()) {
                let _ = self.read_xref_section(stream_offset);
            }
            next = trailer
                .get("Prev")
                .and_then(Obj::as_i64)
                .and_then(|p| usize::try_from(p).ok());
            for (key, value) in trailer {
                self.trailer.entry(key).or_insert(value);
            }
            first = false;
        }
        (self.trailer.contains_key("Root") && !self.xref.is_empty()).then_some(())
    }

    /// Lê uma seção (tabela ou fluxo) em `offset`: o trailer e o `XRefStm` do híbrido.
    fn read_xref_section(&mut self, offset: usize) -> Option<(Dict, Option<i64>)> {
        let mut parser = Parser::new(self.data, offset, false);
        parser.skip_space();
        if self.data[parser.pos..].starts_with(b"xref") {
            parser.pos += 4;
            loop {
                parser.skip_space();
                if self.data[parser.pos.min(self.data.len())..].starts_with(b"trailer") {
                    parser.pos += 7;
                    break;
                }
                let start = parser.parse()?.as_i64()?;
                let count = parser.parse()?.as_i64()?;
                for i in 0..count {
                    let position = parser.parse()?.as_i64()?;
                    let _generation = parser.parse()?.as_i64()?;
                    let Obj::Op(kind) = parser.parse()? else {
                        return None;
                    };
                    let number = u32::try_from(start + i).ok()?;
                    if kind == "n" && position > 0 {
                        self.xref
                            .entry(number)
                            .or_insert(Entry::Offset(usize::try_from(position).ok()?));
                    } else if kind == "f" {
                        // livre: marca para que uma seção mais antiga não ressuscite o objeto
                        self.xref.entry(number).or_insert(Entry::Offset(usize::MAX));
                    }
                }
            }
            let Obj::Dict(trailer) = parser.parse()? else {
                return None;
            };
            let hybrid = trailer.get("XRefStm").and_then(Obj::as_i64);
            Some((trailer, hybrid))
        } else {
            let (_, _, object) = self.parse_indirect(offset)?;
            let Obj::Stream(stream) = object else {
                return None;
            };
            let dict = stream.dict.clone();
            let data = self.stream_bytes(&stream);
            let widths: Vec<usize> = dict
                .get("W")?
                .as_array()?
                .iter()
                .filter_map(|w| w.as_i64())
                .map(|w| w.clamp(0, 8) as usize)
                .collect();
            let [w0, w1, w2] = widths[..] else {
                return None;
            };
            let size = dict.get("Size").and_then(Obj::as_i64)?;
            let index: Vec<i64> = match dict.get("Index").and_then(Obj::as_array) {
                Some(items) => items.iter().filter_map(Obj::as_i64).collect(),
                None => vec![0, size],
            };
            let row = w0 + w1 + w2;
            if row == 0 {
                return None;
            }
            let field = |bytes: &[u8]| bytes.iter().fold(0u64, |acc, &b| acc << 8 | u64::from(b));
            let mut at = 0;
            for pair in index.chunks(2) {
                let [start, count] = pair[..] else { break };
                for i in 0..count {
                    let Some(entry) = data.get(at..at + row) else {
                        return Some((dict, None));
                    };
                    at += row;
                    let kind = if w0 == 0 { 1 } else { field(&entry[..w0]) };
                    let second = field(&entry[w0..w0 + w1]);
                    let number = u32::try_from(start + i).ok()?;
                    match kind {
                        1 => {
                            self.xref
                                .entry(number)
                                .or_insert(Entry::Offset(usize::try_from(second).ok()?));
                        }
                        2 => {
                            self.xref
                                .entry(number)
                                .or_insert(Entry::InStream(u32::try_from(second).ok()?));
                        }
                        _ => {
                            self.xref.entry(number).or_insert(Entry::Offset(usize::MAX));
                        }
                    }
                }
            }
            Some((dict, None))
        }
    }

    /// Varre o arquivo atrás de `n g obj`: o último de cada número vale.
    fn reconstruct(&mut self) {
        let data = self.data;
        let mut from = 0;
        while let Some(at) = find(data, b"obj", from) {
            from = at + 3;
            if at >= 3 && &data[at - 3..at] == b"end" {
                continue;
            }
            // anda para trás: espaço, geração, espaço, número
            let mut i = at;
            let skip_space = |i: &mut usize| {
                let end = *i;
                while *i > 0 && is_space(data[*i - 1]) {
                    *i -= 1;
                }
                *i < end
            };
            let skip_digits = |i: &mut usize| {
                let end = *i;
                while *i > 0 && data[*i - 1].is_ascii_digit() {
                    *i -= 1;
                }
                *i < end
            };
            // `1 0obj` (sem espaço) é raro, mas existe
            skip_space(&mut i);
            if !skip_digits(&mut i) || !skip_space(&mut i) {
                continue;
            }
            let num_end = i;
            if !skip_digits(&mut i) {
                continue;
            }
            let number = String::from_utf8_lossy(&data[i..num_end]).parse::<u32>();
            if let Ok(number) = number
                && (i == 0 || !data[i - 1].is_ascii_alphanumeric())
            {
                self.xref.insert(number, Entry::Offset(i));
            }
        }
        // trailers clássicos: o último com Root vale
        let mut from = 0;
        while let Some(at) = find(data, b"trailer", from) {
            from = at + 7;
            if let Some(Obj::Dict(dict)) = Parser::new(data, at + 7, true).parse() {
                for (key, value) in dict {
                    self.trailer.insert(key, value);
                }
            }
        }
        if !self.trailer.contains_key("Root") {
            // fluxos de referência cruzada e catálogo solto
            let numbers: Vec<u32> = self.xref.keys().copied().collect();
            for number in numbers {
                let object = self.object(number);
                let Some(dict) = object.as_dict() else {
                    continue;
                };
                let kind = dict.get("Type").and_then(Obj::as_name);
                if kind == Some("XRef") {
                    for key in ["Root", "Encrypt", "ID", "Info"] {
                        if let Some(value) = dict.get(key) {
                            self.trailer.insert(key.to_owned(), value.clone());
                        }
                    }
                } else if kind == Some("Catalog") && !self.trailer.contains_key("Root") {
                    self.trailer.insert("Root".into(), Obj::Ref(number, 0));
                }
            }
        }
    }

    /// Depois de reconstruir: os objetos dentro de fluxos de objetos (`ObjStm`) que a varredura não viu.
    fn register_object_streams(&mut self) {
        let numbers: Vec<u32> = self.xref.keys().copied().collect();
        for number in numbers {
            let is_objstm = matches!(self.object(number), Obj::Stream(ref s) if s.dict.get("Type").and_then(Obj::as_name) == Some("ObjStm"));
            if is_objstm {
                for inner in self.object_stream(number).keys() {
                    self.xref.entry(*inner).or_insert(Entry::InStream(number));
                }
            }
        }
        self.cache.borrow_mut().clear();
    }

    // ---- objetos ----

    /// `n g obj <objeto>` em `offset`: número, geração e objeto (fluxo incluído).
    fn parse_indirect(&self, offset: usize) -> Option<(u32, u16, Obj)> {
        let mut parser = Parser::new(self.data, offset, true);
        let number = u32::try_from(parser.parse()?.as_i64()?).ok()?;
        let generation = u16::try_from(parser.parse()?.as_i64()?).ok()?;
        if parser.parse()? != Obj::Op("obj".into()) {
            return None;
        }
        let object = parser.parse()?;
        let Obj::Dict(dict) = object else {
            return Some((number, generation, object));
        };
        parser.skip_space();
        if !self.data[parser.pos.min(self.data.len())..].starts_with(b"stream") {
            return Some((number, generation, Obj::Dict(dict)));
        }
        let mut start = parser.pos + 6;
        if self.data.get(start) == Some(&b'\r') {
            start += 1;
        }
        if self.data.get(start) == Some(&b'\n') {
            start += 1;
        }
        let declared = dict
            .get("Length")
            .map(|length| self.resolve(length))
            .and_then(|l| l.as_i64())
            .and_then(|l| usize::try_from(l).ok());
        let ends_well = |end: usize| -> bool {
            let mut tail = Parser::new(self.data, end, false);
            tail.skip_space();
            self.data[tail.pos.min(self.data.len())..].starts_with(b"endstream")
        };
        let end = match declared {
            Some(length) if start + length <= self.data.len() && ends_well(start + length) => {
                start + length
            }
            _ => {
                let mut end = find(self.data, b"endstream", start)
                    .or_else(|| find(self.data, b"endobj", start))
                    .unwrap_or(self.data.len());
                if end > start && self.data[end - 1] == b'\n' {
                    end -= 1;
                }
                if end > start && self.data[end - 1] == b'\r' {
                    end -= 1;
                }
                end
            }
        };
        let stream = Stream {
            dict,
            raw: self.data[start..end].to_vec(),
            id: Some((number, generation)),
        };
        Some((number, generation, Obj::Stream(Rc::new(stream))))
    }

    /// O objeto de número `number` (com as cadeias decifradas); `Null` se não existir.
    pub(super) fn object(&self, number: u32) -> Obj {
        if let Some(object) = self.cache.borrow().get(&number) {
            return object.clone();
        }
        let object = match self.xref.get(&number) {
            Some(&Entry::Offset(offset)) if offset < self.data.len() => {
                match self.parse_indirect(offset) {
                    Some((found, generation, object)) if found == number => {
                        self.decrypt_strings(object, number, generation)
                    }
                    _ => Obj::Null,
                }
            }
            Some(&Entry::InStream(stream)) => self
                .object_stream(stream)
                .get(&number)
                .cloned()
                .unwrap_or(Obj::Null),
            _ => Obj::Null,
        };
        self.cache.borrow_mut().insert(number, object.clone());
        object
    }

    fn object_stream(&self, number: u32) -> Rc<HashMap<u32, Obj>> {
        if let Some(found) = self.object_streams.borrow().get(&number) {
            return Rc::clone(found);
        }
        // evita recursão se o fluxo de objetos disser que está dentro dele mesmo
        self.object_streams
            .borrow_mut()
            .insert(number, Rc::default());
        let mut objects = HashMap::new();
        if let Obj::Stream(stream) = self.object(number) {
            let data = self.stream_bytes(&stream);
            let count = stream
                .dict
                .get("N")
                .map(|n| self.resolve(n))
                .and_then(|n| n.as_i64())
                .unwrap_or(0)
                .clamp(0, 1_000_000) as usize;
            let first = stream
                .dict
                .get("First")
                .map(|n| self.resolve(n))
                .and_then(|n| n.as_i64())
                .unwrap_or(0)
                .max(0) as usize;
            let mut header = Parser::new(&data, 0, false);
            let pairs: Vec<(u32, usize)> = (0..count)
                .map_while(|_| {
                    let object = header.parse()?.as_i64()?;
                    let offset = header.parse()?.as_i64()?;
                    Some((u32::try_from(object).ok()?, usize::try_from(offset).ok()?))
                })
                .collect();
            for (object, offset) in pairs {
                if let Some(value) = Parser::new(&data, first + offset, true).parse() {
                    objects.entry(object).or_insert(value);
                }
            }
        }
        let objects = Rc::new(objects);
        self.object_streams
            .borrow_mut()
            .insert(number, Rc::clone(&objects));
        objects
    }

    /// Segue referências até um valor direto.
    pub(super) fn resolve(&self, object: &Obj) -> Obj {
        let mut current = object.clone();
        for _ in 0..32 {
            match current {
                Obj::Ref(number, _) => current = self.object(number),
                other => return other,
            }
        }
        Obj::Null
    }

    /// O valor de `key` em `dict`, já resolvido.
    pub(super) fn get(&self, dict: &Dict, key: &str) -> Obj {
        dict.get(key).map_or(Obj::Null, |value| self.resolve(value))
    }

    fn decrypt_strings(&self, object: Obj, number: u32, generation: u16) -> Obj {
        let Some(crypt) = &self.crypt else {
            return object;
        };
        if self.encrypt_object == Some(number) {
            return object;
        }
        fn walk(crypt: &Crypt, object: Obj, number: u32, generation: u16) -> Obj {
            match object {
                Obj::Str(bytes) => {
                    Obj::Str(crypt.decrypt(crypt.strings, number, generation, &bytes))
                }
                Obj::Array(items) => Obj::Array(
                    items
                        .into_iter()
                        .map(|item| walk(crypt, item, number, generation))
                        .collect(),
                ),
                Obj::Dict(dict) => Obj::Dict(
                    dict.into_iter()
                        .map(|(k, v)| (k, walk(crypt, v, number, generation)))
                        .collect(),
                ),
                Obj::Stream(stream) => {
                    let dict = stream
                        .dict
                        .iter()
                        .map(|(k, v)| (k.clone(), walk(crypt, v.clone(), number, generation)))
                        .collect();
                    Obj::Stream(Rc::new(Stream {
                        dict,
                        raw: stream.raw.clone(),
                        id: stream.id,
                    }))
                }
                other => other,
            }
        }
        walk(crypt, object, number, generation)
    }

    /// Os bytes de um fluxo, decifrados e decodificados.
    pub(super) fn stream_bytes(&self, stream: &Stream) -> Vec<u8> {
        let mut raw = stream.raw.clone();
        if let (Some(crypt), Some((number, generation))) = (&self.crypt, stream.id) {
            let kind = stream.dict.get("Type").and_then(Obj::as_name);
            let identity = self
                .resolve_filters(&stream.dict)
                .first()
                .is_some_and(|first| first.as_name() == Some("Crypt"));
            if kind != Some("XRef") && !identity && self.encrypt_object != Some(number) {
                raw = crypt.decrypt(crypt.streams, number, generation, &raw);
            }
        }
        filter::decode(&stream.dict, raw, &|object| self.resolve(object))
    }

    fn resolve_filters(&self, dict: &Dict) -> Vec<Obj> {
        match self.get(dict, "Filter") {
            Obj::Array(items) => items.iter().map(|item| self.resolve(item)).collect(),
            Obj::Null => Vec::new(),
            single => vec![single],
        }
    }

    // ---- criptografia ----

    fn setup_crypt(&mut self, password: &[u8]) -> Result<(), OpenError> {
        self.crypt = None;
        self.encrypt_object = None;
        let Some(entry) = self.trailer.get("Encrypt").cloned() else {
            return Ok(());
        };
        if let Obj::Ref(number, _) = entry {
            self.encrypt_object = Some(number);
        }
        self.cache.borrow_mut().clear();
        let Obj::Dict(dict) = self.resolve(&entry) else {
            return Err(OpenError::Unreadable);
        };
        let text = |key: &str| match self.get(&dict, key) {
            Obj::Str(bytes) => bytes,
            _ => Vec::new(),
        };
        let number = |key: &str, default: i64| self.get(&dict, key).as_i64().unwrap_or(default);
        if self.get(&dict, "Filter").as_name() != Some("Standard") {
            return Err(OpenError::Unreadable);
        }
        let version = number("V", 0);
        let revision = number("R", 2);
        if !(1..=4).contains(&version) || !(2..=4).contains(&revision) {
            // V5/R5/R6 (AES-256) ainda não é lido
            return Err(OpenError::Unreadable);
        }
        let (streams, strings, key_bytes) = if version == 4 {
            let method = |key: &str| {
                let name = self.get(&dict, key);
                let filter = name.as_name().unwrap_or("Identity").to_owned();
                if filter == "Identity" {
                    return Method::Identity;
                }
                let cf = self.get(&dict, "CF");
                let entry = cf
                    .as_dict()
                    .map(|cf| self.get(cf, &filter))
                    .unwrap_or(Obj::Null);
                match entry
                    .as_dict()
                    .map(|e| self.get(e, "CFM"))
                    .as_ref()
                    .and_then(Obj::as_name)
                {
                    Some("V2") => Method::Rc4,
                    Some("AESV2") => Method::Aes,
                    _ => Method::Identity,
                }
            };
            (method("StmF"), method("StrF"), 16)
        } else {
            let length = if version == 1 {
                40
            } else {
                number("Length", 40)
            };
            (Method::Rc4, Method::Rc4, (length / 8).clamp(5, 16) as usize)
        };
        let owner = text("O");
        let user = text("U");
        let permissions = number("P", 0) as i32 as u32;
        let encrypt_metadata = !matches!(self.get(&dict, "EncryptMetadata"), Obj::Bool(false));
        let id0 = match self.trailer.get("ID").map(|id| self.resolve(id)) {
            Some(Obj::Array(items)) => match items.first().map(|item| self.resolve(item)) {
                Some(Obj::Str(bytes)) => bytes,
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let params = Params {
            revision,
            key_bytes,
            owner,
            user,
            permissions,
            encrypt_metadata: encrypt_metadata || version < 4,
            id0,
        };
        let key = params.authenticate(password).ok_or(OpenError::Password)?;
        self.crypt = Some(Crypt {
            key,
            streams,
            strings,
        });
        self.cache.borrow_mut().clear();
        self.object_streams.borrow_mut().clear();
        Ok(())
    }

    // ---- páginas ----

    pub(super) fn pages(&self) -> Vec<Page> {
        let mut pages = Vec::new();
        let mut seen = HashSet::new();
        if let Some(root) = self
            .catalog()
            .and_then(|catalog| catalog.get("Pages").cloned())
        {
            self.walk_pages(&root, &Dict::new(), &mut seen, &mut pages, 0);
        }
        if pages.is_empty() {
            // árvore quebrada: toda página solta, na ordem dos números
            let mut numbers: Vec<u32> = self.xref.keys().copied().collect();
            numbers.sort_unstable();
            for number in numbers {
                if let Obj::Dict(dict) = self.object(number)
                    && self.get(&dict, "Type").as_name() == Some("Page")
                {
                    pages.push(self.page(&dict, &Dict::new()));
                }
            }
        }
        pages
    }

    fn walk_pages(
        &self,
        node: &Obj,
        inherited: &Dict,
        seen: &mut HashSet<u32>,
        pages: &mut Vec<Page>,
        depth: usize,
    ) {
        if depth > 64 {
            return;
        }
        if let Obj::Ref(number, _) = node
            && !seen.insert(*number)
        {
            return;
        }
        let Obj::Dict(dict) = self.resolve(node) else {
            return;
        };
        let mut inherit = inherited.clone();
        for key in ["Resources", "MediaBox", "CropBox", "Rotate"] {
            if let Some(value) = dict.get(key) {
                inherit.insert(key.to_owned(), value.clone());
            }
        }
        match self.get(&dict, "Kids") {
            Obj::Array(kids) if self.get(&dict, "Type").as_name() != Some("Page") => {
                for kid in &kids {
                    self.walk_pages(kid, &inherit, seen, pages, depth + 1);
                }
            }
            _ => pages.push(self.page(&dict, &inherit)),
        }
    }

    fn page(&self, dict: &Dict, inherited: &Dict) -> Page {
        let pick = |key: &str| {
            dict.get(key)
                .or_else(|| inherited.get(key))
                .map(|value| self.resolve(value))
        };
        let resources = pick("Resources")
            .and_then(|r| r.as_dict().cloned())
            .unwrap_or_default();
        let rectangle = |key: &str| -> Option<(f64, f64)> {
            let Obj::Array(items) = pick(key)? else {
                return None;
            };
            let numbers: Vec<f64> = items
                .iter()
                .filter_map(|n| self.resolve(n).as_f64())
                .collect();
            let [x0, y0, x1, y1] = numbers[..] else {
                return None;
            };
            Some((x0.min(x1), y0.min(y1)))
        };
        let origin = rectangle("CropBox")
            .or_else(|| rectangle("MediaBox"))
            .unwrap_or((0.0, 0.0));
        let contents = match self.get(dict, "Contents") {
            Obj::Array(items) => items,
            Obj::Null => Vec::new(),
            single => vec![single],
        };
        Page {
            resources,
            origin,
            contents,
        }
    }
}

/// Parâmetros do manipulador padrão e a derivação de chave.
struct Params {
    revision: i64,
    key_bytes: usize,
    owner: Vec<u8>,
    user: Vec<u8>,
    permissions: u32,
    encrypt_metadata: bool,
    id0: Vec<u8>,
}

impl Params {
    fn padded(password: &[u8]) -> Vec<u8> {
        let mut padded: Vec<u8> = password.iter().copied().take(32).collect();
        padded.extend_from_slice(&PADDING[..32 - padded.len()]);
        padded
    }

    fn key_for(&self, password: &[u8]) -> Vec<u8> {
        let mut input = Self::padded(password);
        input.extend_from_slice(&self.owner[..self.owner.len().min(32)]);
        input.extend_from_slice(&self.permissions.to_le_bytes());
        input.extend_from_slice(&self.id0);
        if self.revision >= 4 && !self.encrypt_metadata {
            input.extend_from_slice(&[0xff; 4]);
        }
        let mut digest = md5(&input).to_vec();
        if self.revision >= 3 {
            for _ in 0..50 {
                digest = md5(&digest[..self.key_bytes]).to_vec();
            }
        }
        digest.truncate(self.key_bytes);
        digest
    }

    fn user_matches(&self, key: &[u8]) -> bool {
        if self.revision == 2 {
            return rc4(key, &PADDING) == self.user[..self.user.len().min(32)];
        }
        let mut seed = PADDING.to_vec();
        seed.extend_from_slice(&self.id0);
        let mut value = rc4(key, &md5(&seed));
        for round in 1..=19u8 {
            let round_key: Vec<u8> = key.iter().map(|b| b ^ round).collect();
            value = rc4(&round_key, &value);
        }
        self.user.len() >= 16 && value[..16] == self.user[..16]
    }

    /// A chave do documento se `password` abre como senha de usuário ou de dono.
    fn authenticate(&self, password: &[u8]) -> Option<Vec<u8>> {
        let key = self.key_for(password);
        if self.user_matches(&key) {
            return Some(key);
        }
        // como senha de dono: ela decifra `O`, que guarda a senha de usuário
        let mut digest = md5(&Self::padded(password)).to_vec();
        if self.revision >= 3 {
            for _ in 0..50 {
                digest = md5(&digest).to_vec();
            }
        }
        let owner_key = &digest[..self.key_bytes];
        let mut user_password = self.owner[..self.owner.len().min(32)].to_vec();
        if self.revision == 2 {
            user_password = rc4(owner_key, &user_password);
        } else {
            for round in (0..=19u8).rev() {
                let round_key: Vec<u8> = owner_key.iter().map(|b| b ^ round).collect();
                user_password = rc4(&round_key, &user_password);
            }
        }
        let key = self.key_for(&user_password);
        self.user_matches(&key).then_some(key)
    }
}
