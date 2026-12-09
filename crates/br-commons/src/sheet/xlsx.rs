//! `XLSX` (Office Open XML): ZIP com `workbook.xml`, `sharedStrings.xml`, `styles.xml` e uma parte por aba.
//!
//! As partes são lidas por [`lang::xml`](crate::lang::xml): atributos e filhos são chaves, irmãos repetidos uma lista (um só
//! irmão é o próprio valor, não uma lista), o prefixo de namespace some e um elemento vazio é `null`.

use super::zip::{Archive, ZipError};
use super::{
    Cell, Sheet, SheetError, Workbook, builtin_is_date, code_is_date, serial_to_date_time,
};
use crate::lang::xml;
use crate::serializer::{Node, Pipeline, Repeated};
use std::collections::HashMap;

/// Limites do Excel; o que passar disso é arquivo quebrado.
const MAX_ROWS: usize = 1_048_576;
const MAX_COLUMNS: usize = 16_384;

/// Os valores de uma chave: a lista, ou o valor único como lista de um; nenhum se faltar.
fn items<'a>(node: &'a Node, key: &str) -> Vec<&'a Node> {
    match node.get(key) {
        None => Vec::new(),
        Some(Node::List(list)) => list.iter().collect(),
        Some(one) => vec![one],
    }
}

/// O atributo `key` do elemento.
fn attr<'a>(node: &'a Node, key: &str) -> Option<&'a str> {
    match node.get(key) {
        Some(Node::Text(text)) => Some(text),
        _ => None,
    }
}

/// O texto de um elemento folha, com ou sem atributos (`<t xml:space="preserve">`); vazio se não houver.
fn leaf_text(node: Option<&Node>) -> &str {
    match node {
        Some(Node::Text(text)) => text,
        Some(map @ Node::Map(_)) => attr(map, xml::TEXT).unwrap_or_default(),
        _ => "",
    }
}

/// O texto de um `<si>` ou `<is>`: os `<t>` e os de cada `<r>`, sem o fonético (`<rPh>`).
fn rich_text(node: &Node) -> String {
    let mut text = String::new();
    for part in items(node, "t") {
        text.push_str(leaf_text(Some(part)));
    }
    for run in items(node, "r") {
        text.push_str(&rich_text(run));
    }
    text
}

pub(super) fn read(bytes: &[u8]) -> Result<Workbook, SheetError> {
    let archive = Archive::open(bytes).map_err(|error| match error {
        ZipError::NotZip => SheetError::Format,
        other => SheetError::corrupt(other.to_string()),
    })?;
    if !archive.contains("xl/workbook.xml") {
        return Err(SheetError::Format);
    }
    let part = |name: &str| -> Result<Option<Node>, SheetError> {
        if !archive.contains(name) {
            return Ok(None);
        }
        let data = archive
            .read(name)
            .map_err(|error| SheetError::corrupt(format!("{name}: {error}")))?;
        let text = String::from_utf8_lossy(&data);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        Pipeline::tree_with(&*xml::emitter(text), Repeated::Collect)
            .map(|tree| Some(tree.unwrap_or_default()))
            .map_err(|error| SheetError::corrupt(format!("{name}: {error}")))
    };
    let workbook = part("xl/workbook.xml")?.ok_or(SheetError::Format)?;
    let rels = part("xl/_rels/workbook.xml.rels")?
        .map(|tree| relationships(&tree))
        .unwrap_or_default();
    let strings = part("xl/sharedStrings.xml")?
        .map(|tree| shared_strings(&tree))
        .unwrap_or_default();
    let date_styles = part("xl/styles.xml")?
        .map(|tree| date_styles(&tree))
        .unwrap_or_default();
    let date1904 = items(&workbook, "workbookPr")
        .iter()
        .any(|pr| matches!(attr(pr, "date1904"), Some("1" | "true")));

    let mut sheets = Vec::new();
    let listed = workbook
        .get("sheets")
        .map(|node| items(node, "sheet"))
        .unwrap_or_default();
    for entry in listed {
        let name = attr(entry, "name").unwrap_or_default().to_owned();
        let hidden = matches!(attr(entry, "state"), Some("hidden" | "veryHidden"));
        let target = attr(entry, "id")
            .and_then(|id| rels.get(id))
            .ok_or_else(|| SheetError::corrupt(format!("sheet {name}: no relationship")))?;
        let tree = part(target)?
            .ok_or_else(|| SheetError::corrupt(format!("sheet {name}: part {target} missing")))?;
        let mut sheet = Sheet::new(name, hidden);
        read_sheet(&tree, &strings, &date_styles, date1904, &mut sheet)?;
        sheets.push(sheet);
    }
    Ok(Workbook { sheets })
}

/// `rId` para o caminho da parte dentro do ZIP.
fn relationships(tree: &Node) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for relationship in items(tree, "Relationship") {
        if let (Some(id), Some(target)) = (attr(relationship, "Id"), attr(relationship, "Target")) {
            let path = match target.strip_prefix('/') {
                Some(absolute) => absolute.to_owned(),
                None => format!("xl/{target}"),
            };
            map.insert(id.to_owned(), path);
        }
    }
    map
}

/// O texto de cada `<si>`.
fn shared_strings(tree: &Node) -> Vec<String> {
    items(tree, "si")
        .into_iter()
        .map(|si| unescape_ooxml(&rich_text(si)))
        .collect()
}

/// Para cada `xf` de `cellXfs`: se o formato dele é de data/hora.
fn date_styles(tree: &Node) -> Vec<bool> {
    let mut codes: HashMap<u32, String> = HashMap::new();
    for format in tree
        .get("numFmts")
        .map(|node| items(node, "numFmt"))
        .unwrap_or_default()
    {
        if let (Some(id), Some(code)) = (
            attr(format, "numFmtId").and_then(|id| id.parse().ok()),
            attr(format, "formatCode"),
        ) {
            codes.insert(id, code.to_owned());
        }
    }
    let xfs = tree
        .get("cellXfs")
        .map(|node| items(node, "xf"))
        .unwrap_or_default();
    xfs.into_iter()
        .map(|xf| {
            let id: u32 = attr(xf, "numFmtId")
                .and_then(|id| id.parse().ok())
                .unwrap_or(0);
            codes
                .get(&id)
                .map_or_else(|| builtin_is_date(id), |code| code_is_date(code))
        })
        .collect()
}

/// Resolve os escapes `_xHHHH_` do OOXML (um caractere UTF-16), como `_x000D_`.
fn unescape_ooxml(text: &str) -> String {
    if !text.contains("_x") {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '_'
            && i + 6 < chars.len()
            && chars[i + 1] == 'x'
            && chars[i + 6] == '_'
            && chars[i + 2..i + 6].iter().all(char::is_ascii_hexdigit)
        {
            let hex: String = chars[i + 2..i + 6].iter().collect();
            if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                out.push(ch);
                i += 7;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// `B12` em (linha 11, coluna 1), de 0; `None` se não for uma referência dentro dos limites.
fn parse_ref(reference: &str) -> Option<(usize, usize)> {
    let letters = reference
        .bytes()
        .take_while(u8::is_ascii_alphabetic)
        .count();
    if letters == 0 {
        return None;
    }
    let column = reference.as_bytes()[..letters]
        .iter()
        .try_fold(0usize, |acc, letter| {
            acc.checked_mul(26)?
                .checked_add(usize::from(letter.to_ascii_uppercase() - b'A' + 1))
        })?;
    let row: usize = reference[letters..].parse().ok()?;
    ((1..=MAX_ROWS).contains(&row) && (1..=MAX_COLUMNS).contains(&column))
        .then_some((row - 1, column - 1))
}

/// Uma `<c>`: tipo (`t`), se o estilo é de data, `<v>` e texto de `<is>`.
struct Pending {
    kind: String,
    is_date: bool,
    value: String,
    inline: String,
}

fn read_sheet(
    tree: &Node,
    strings: &[String],
    date_styles: &[bool],
    date1904: bool,
    sheet: &mut Sheet,
) -> Result<(), SheetError> {
    let mut next_row = 0usize;
    let rows = tree
        .get("sheetData")
        .map(|node| items(node, "row"))
        .unwrap_or_default();
    for entry in rows {
        let mut row = attr(entry, "r")
            .and_then(|r| r.parse::<usize>().ok())
            .map_or(next_row, |r| r.saturating_sub(1));
        if row >= MAX_ROWS {
            return Err(SheetError::corrupt("row out of range"));
        }
        next_row = row + 1;
        let mut column = 0usize;
        for cell in items(entry, "c") {
            if let Some(at) = attr(cell, "r").and_then(parse_ref) {
                (row, column) = at;
            } else if column >= MAX_COLUMNS {
                return Err(SheetError::corrupt("column out of range"));
            }
            let style: usize = attr(cell, "s").and_then(|s| s.parse().ok()).unwrap_or(0);
            let pending = Pending {
                kind: attr(cell, "t").unwrap_or("n").to_owned(),
                is_date: date_styles.get(style).copied().unwrap_or(false),
                value: leaf_text(cell.get("v")).to_owned(),
                inline: cell.get("is").map(rich_text).unwrap_or_default(),
            };
            let parsed = finish(&pending, strings, date1904);
            if parsed != Cell::Empty {
                sheet.set(row, column, parsed);
            }
            column += 1;
        }
    }
    Ok(())
}

fn finish(pending: &Pending, strings: &[String], date1904: bool) -> Cell {
    let value = pending.value.trim();
    match pending.kind.as_str() {
        "s" => value
            .parse::<usize>()
            .ok()
            .and_then(|index| strings.get(index))
            .map_or(Cell::Empty, |text| Cell::Text(text.clone())),
        "str" => Cell::Text(unescape_ooxml(&pending.value)),
        "inlineStr" => Cell::Text(unescape_ooxml(&pending.inline)),
        "b" => Cell::Bool(value == "1" || value.eq_ignore_ascii_case("true")),
        "e" => Cell::Error(value.to_owned()),
        "d" => crate::chrono::Date::parse_iso(value.get(..10).unwrap_or(value))
            .and_then(|date| crate::chrono::DateTime::new(date, 0, 0, 0, 0))
            .map_or_else(|| Cell::Text(value.to_owned()), Cell::DateTime),
        _ => match value.parse::<f64>() {
            Ok(number) if pending.is_date => {
                serial_to_date_time(number, date1904).map_or(Cell::Number(number), Cell::DateTime)
            }
            Ok(number) => Cell::Number(number),
            Err(_) => Cell::Empty,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::expected_book;
    use super::super::zip::stored_zip;
    use super::super::{Cell, SheetError, read};
    use super::unescape_ooxml;

    #[test]
    fn ooxml_escapes() {
        assert_eq!(unescape_ooxml("a_x000D_b_x00zz_c"), "a\rb_x00zz_c");
    }

    #[test]
    fn entities_cdata_namespaces_and_preserved_space() {
        let sheet = "\u{feff}<?xml version=\"1.0\"?><x:worksheet xmlns:x=\"u\"><x:sheetData><x:row>\
            <x:c t=\"inlineStr\"><x:is><x:t xml:space=\"preserve\"> a &amp; b </x:t></x:is></x:c>\
            <x:c t=\"s\"><x:v>0</x:v></x:c><x:c t=\"str\"><x:v><![CDATA[<raw>]]></x:v></x:c>\
            <x:c/><x:c><x:v>2</x:v></x:c></x:row></x:sheetData></x:worksheet>";
        let shared = "<sst><si><t xml:space=\"preserve\">  x </t></si></sst>";
        let workbook = read(&book(sheet, shared, "<styleSheet/>", ""))
            .unwrap_or_else(|error| panic!("{error}"));
        let row: Vec<String> = workbook.sheets()[0].rows()[0]
            .iter()
            .map(Cell::text)
            .collect();
        assert_eq!(row, [" a & b ", "  x ", "<raw>", "", "2"]);
    }

    #[test]
    fn libreoffice_xlsx() {
        let workbook =
            read(include_bytes!("fixtures/book.xlsx")).unwrap_or_else(|error| panic!("{error}"));
        expected_book(&workbook);
    }

    fn book(sheet_xml: &str, shared: &str, styles: &str, workbook_pr: &str) -> Vec<u8> {
        let workbook = format!(
            "<workbook xmlns=\"x\" xmlns:r=\"r\">{workbook_pr}<sheets><sheet name=\"A\" sheetId=\"1\" r:id=\"rId1\"/>\
             <sheet name=\"H\" sheetId=\"2\" state=\"hidden\" r:id=\"rId2\"/></sheets></workbook>"
        );
        let rels = "<Relationships><Relationship Id=\"rId1\" Target=\"worksheets/s1.xml\"/>\
                    <Relationship Id=\"rId2\" Target=\"/xl/worksheets/s2.xml\"/></Relationships>";
        stored_zip(&[
            ("xl/workbook.xml", workbook.as_bytes()),
            ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
            ("xl/sharedStrings.xml", shared.as_bytes()),
            ("xl/styles.xml", styles.as_bytes()),
            ("xl/worksheets/s1.xml", sheet_xml.as_bytes()),
            (
                "xl/worksheets/s2.xml",
                b"<worksheet><sheetData/></worksheet>",
            ),
        ])
    }

    #[test]
    fn every_cell_type_by_hand() {
        let sheet = "<worksheet><sheetData><row r=\"2\">\
            <c r=\"B2\" t=\"inlineStr\"><is><t>em linha</t></is></c>\
            <c t=\"str\"><f>1+1</f><v>cru_x000D_</v></c>\
            <c t=\"b\"><v>1</v></c><c t=\"e\"><v>#DIV/0!</v></c>\
            <c s=\"1\"><v>44927.75</v></c><c s=\"0\"><v>1e3</v></c>\
            <c r=\"J2\" t=\"s\"><v>1</v></c><c t=\"d\"><v>2026-03-04T10:00:00Z</v></c></row>\
            <row><c><v>7</v></c></row></sheetData></worksheet>";
        let shared = "<sst><si><t>zero</t></si><si><r><t>com </t></r><r><t>ricos</t></r><rPh><t>x</t></rPh></si></sst>";
        let styles = "<styleSheet><numFmts><numFmt numFmtId=\"164\" formatCode=\"dd/mm/yy\"/></numFmts>\
                      <cellXfs><xf numFmtId=\"0\"/><xf numFmtId=\"164\"/></cellXfs></styleSheet>";
        let workbook =
            read(&book(sheet, shared, styles, "")).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(workbook.sheets().len(), 2);
        assert!(workbook.sheets()[1].is_hidden() && !workbook.sheets()[0].is_hidden());
        let a = &workbook.sheets()[0];
        let row: Vec<String> = a.rows()[1].iter().map(Cell::text).collect();
        assert_eq!(
            row,
            [
                "",
                "em linha",
                "cru\r",
                "TRUE",
                "#DIV/0!",
                "2023-01-01T18:00:00",
                "1000",
                "",
                "",
                "com ricos",
                "2026-03-04T00:00:00"
            ]
        );
        assert_eq!(a.cell(2, 0), &Cell::Number(7.0));
    }

    #[test]
    fn the_1904_epoch() {
        let sheet =
            "<worksheet><sheetData><row><c s=\"1\"><v>0</v></c></row></sheetData></worksheet>";
        let styles =
            "<styleSheet><cellXfs><xf numFmtId=\"0\"/><xf numFmtId=\"14\"/></cellXfs></styleSheet>";
        let workbook = read(&book(
            sheet,
            "<sst/>",
            styles,
            "<workbookPr date1904=\"1\"/>",
        ))
        .unwrap_or_default();
        assert_eq!(
            workbook.sheets()[0].cell(0, 0).text(),
            "1904-01-01T00:00:00"
        );
    }

    #[test]
    fn broken_packages() {
        let no_workbook = stored_zip(&[("a.txt", b"x")]);
        assert_eq!(read(&no_workbook).unwrap_err(), SheetError::Format);
        let mut cut = include_bytes!("fixtures/book.xlsx").to_vec();
        cut.truncate(cut.len() / 2);
        assert!(matches!(
            read(&cut),
            Err(SheetError::Format | SheetError::Corrupt(_))
        ));
        let bad_sheet = book(
            "<worksheet><sheetData><row r=\"2000000\"><c/></row></sheetData></worksheet>",
            "<sst/>",
            "<styleSheet/>",
            "",
        );
        assert!(matches!(read(&bad_sheet), Err(SheetError::Corrupt(_))));
    }
}
