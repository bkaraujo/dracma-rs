//! Planilhas (XLS e XLSX, `SheetStatement`): um leitor genérico, sem banco certo. Acha na aba a linha de cabeçalho que tem
//! uma coluna de data, uma de descrição e o valor (uma coluna `Valor`, ou as duas `Crédito`/`Débito`), e lê os movimentos
//! que vêm depois. As colunas se reconhecem pelo texto do cabeçalho (`Columns::of`), sem acento nem caixa. Linhas sem data
//! (saldos, totais, notas) são puladas; uma linha com data e um valor ilegível recusa a planilha toda, nunca é lida por
//! palpite.

use super::{day, join, money};
use crate::domain::{DocumentKind, Issuer, ParsedDocument, ParsedLine};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use br_commons::sheet::{Cell, Sheet, Workbook};

/// Quantas linhas do começo da aba se olham atrás do cabeçalho.
const HEADER_ROWS: usize = 50;

/// O layout.
pub(crate) struct SheetStatement;

/// Onde ficam as colunas, pelo cabeçalho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Columns {
    date: usize,
    description: usize,
    amount: Amount,
}

/// De onde vem o valor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Amount {
    /// Uma coluna, com o sinal.
    Signed(usize),
    /// Crédito e débito, cada um em sua coluna.
    Split { credit: usize, debit: usize },
}

impl Columns {
    /// As colunas de uma linha de cabeçalho; nenhuma se falta a data, a descrição ou o valor.
    fn of(row: &[Cell]) -> Option<Self> {
        let heads: Vec<String> = row.iter().map(|cell| normal(&cell.text())).collect();
        let find = |wanted: &dyn Fn(&str) -> bool, skip: &[usize]| {
            heads
                .iter()
                .enumerate()
                .find(|(at, head)| !skip.contains(at) && wanted(head))
                .map(|(at, _)| at)
        };
        let date = find(&|head| head.starts_with("data") || head == "dt", &[])?;
        let description = find(
            &|head| {
                [
                    "descricao",
                    "historico",
                    "lancamento",
                    "movimentacao",
                    "estabelecimento",
                    "detalhe",
                    "favorecido",
                    "memo",
                ]
                .iter()
                .any(|word| head.contains(word))
            },
            &[date],
        )?;
        let skip = [date, description];
        let signed = find(
            &|head| head.starts_with("valor") && !head.contains("saldo"),
            &skip,
        );
        let amount = match signed {
            Some(at) => Amount::Signed(at),
            None => Amount::Split {
                credit: find(
                    &|head| head.contains("credito") || head.contains("entrada"),
                    &skip,
                )?,
                debit: find(
                    &|head| head.contains("debito") || head.contains("saida"),
                    &skip,
                )?,
            },
        };
        Some(Self {
            date,
            description,
            amount,
        })
    }
}

impl SheetStatement {
    /// O documento do primeiro movimento de uma aba visível que o tem; nenhum quando nenhuma aba tem cabeçalho conhecido, não
    /// há movimento ou um valor está ilegível.
    pub(crate) fn parse(book: &Workbook) -> Option<ParsedDocument> {
        let sheet = book
            .sheets()
            .iter()
            .find(|sheet| !sheet.is_hidden() && has_header(sheet))?;
        let (head, columns) = sheet
            .rows()
            .iter()
            .take(HEADER_ROWS)
            .enumerate()
            .find_map(|(at, row)| Columns::of(row).map(|columns| (at, columns)))?;
        let mut lines = Vec::new();
        for at in head + 1..sheet.rows().len() {
            let Some(date) = date(sheet.cell(at, columns.date)) else {
                continue;
            };
            let Some(amount) = value(sheet, at, columns.amount)? else {
                continue;
            };
            let name = join([sheet.cell(at, columns.description).text().as_str()]);
            lines.push(ParsedLine::new(date, name, amount));
        }
        let from = lines.iter().map(|line| line.date).min()?;
        let to = lines.iter().map(|line| line.date).max()?;
        Some(ParsedDocument {
            issuer: Issuer::Sheet,
            kind: DocumentKind::Statement,
            account: None,
            from,
            to,
            declared: None,
            lines,
        })
    }
}

fn has_header(sheet: &Sheet) -> bool {
    sheet
        .rows()
        .iter()
        .take(HEADER_ROWS)
        .any(|row| Columns::of(row).is_some())
}

/// O valor da linha `at`: nenhum (de fora) quando a linha não tem valor; `None` dentro do `Some` quando está ilegível.
fn value(sheet: &Sheet, at: usize, amount: Amount) -> Option<Option<MonetaryAmount>> {
    match amount {
        Amount::Signed(column) => {
            let cell = sheet.cell(at, column);
            if cell.is_empty() {
                return Some(None);
            }
            cents(cell).map(Some)
        }
        Amount::Split { credit, debit } => {
            let (credit, debit) = (sheet.cell(at, credit), sheet.cell(at, debit));
            if credit.is_empty() && debit.is_empty() {
                return Some(None);
            }
            let side = |cell: &Cell| {
                if cell.is_empty() {
                    Some(MonetaryAmount::ZERO)
                } else {
                    cents(cell)
                }
            };
            let (credit, debit) = (side(credit)?, side(debit)?);
            let magnitude = |value: MonetaryAmount| {
                if value < MonetaryAmount::ZERO {
                    MonetaryAmount::ZERO - value
                } else {
                    value
                }
            };
            Some(Some(magnitude(credit) - magnitude(debit)))
        }
    }
}

/// O valor de uma célula: um número, ou um texto como os bancos escrevem (`R$ 1.234,56`) ou com ponto (`1234.56`).
fn cents(cell: &Cell) -> Option<MonetaryAmount> {
    match cell {
        Cell::Number(number) if number.is_finite() && number.abs() < 1e13 =>
        {
            #[allow(clippy::cast_possible_truncation)]
            Some(MonetaryAmount::cents((number * 100.0).round() as i64))
        }
        Cell::Text(text) => money(text).or_else(|| {
            let number: f64 = text.trim().parse().ok()?;
            cents(&Cell::Number(number))
        }),
        _ => None,
    }
}

/// O dia de uma célula: uma data da planilha, ou um texto `31/12/2026` ou `2026-12-31` (com hora depois, ou não).
fn date(cell: &Cell) -> Option<Date> {
    match cell {
        Cell::DateTime(date_time) => Some(date_time.date()),
        Cell::Text(text) => {
            let text = text.trim();
            let head = text.get(..10)?;
            day(head).or_else(|| Date::parse_iso(head))
        }
        _ => None,
    }
}

/// O texto de um cabeçalho em minúsculas e sem acento.
fn normal(text: &str) -> String {
    super::plain(text)
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'ê' | 'è' => 'e',
            'í' | 'î' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' => 'o',
            'ú' | 'ü' | 'û' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use br_commons::sheet;

    /// Uma célula de uma planilha de teste.
    pub(crate) enum C<'a> {
        /// Texto.
        T(&'a str),
        /// Número.
        N(f64),
        /// Data (número de série, com estilo de data).
        D(u32),
    }

    /// Um ZIP só com entradas guardadas, escrito à mão.
    fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        use br_commons::inflate::crc32;
        let (mut out, mut central) = (Vec::new(), Vec::new());
        for (name, content) in entries {
            let offset = u32::try_from(out.len()).unwrap();
            let (crc, size) = (crc32(content), u32::try_from(content.len()).unwrap());
            let len = u16::try_from(name.len()).unwrap().to_le_bytes();
            out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
            out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            for part in [crc, size, size] {
                out.extend_from_slice(&part.to_le_bytes());
            }
            out.extend_from_slice(&len);
            out.extend_from_slice(&[0, 0]);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(content);
            central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            for part in [crc, size, size] {
                central.extend_from_slice(&part.to_le_bytes());
            }
            central.extend_from_slice(&len);
            central.extend_from_slice(&[0; 12]);
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let at = u32::try_from(out.len()).unwrap();
        let count = u16::try_from(entries.len()).unwrap().to_le_bytes();
        out.extend_from_slice(&central);
        out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&count);
        out.extend_from_slice(&count);
        out.extend_from_slice(&u32::try_from(central.len()).unwrap().to_le_bytes());
        out.extend_from_slice(&at.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out
    }

    /// Um XLSX de uma aba visível com `rows`, e uma oculta.
    pub(crate) fn xlsx(rows: &[Vec<C>]) -> Vec<u8> {
        let mut data = String::new();
        for (r, row) in rows.iter().enumerate() {
            data.push_str(&format!("<row r=\"{}\">", r + 1));
            for cell in row {
                data.push_str(&match cell {
                    C::T(text) => format!(
                        "<c t=\"inlineStr\"><is><t>{}</t></is></c>",
                        text.replace('&', "&amp;")
                    ),
                    C::N(number) => format!("<c><v>{number}</v></c>"),
                    C::D(serial) => format!("<c s=\"1\"><v>{serial}</v></c>"),
                });
            }
            data.push_str("</row>");
        }
        let sheet = format!("<worksheet><sheetData>{data}</sheetData></worksheet>");
        let workbook = "<workbook xmlns=\"x\" xmlns:r=\"r\"><sheets><sheet name=\"Extrato\" sheetId=\"1\" r:id=\"rId1\"/>\
            <sheet name=\"Oculta\" sheetId=\"2\" state=\"hidden\" r:id=\"rId2\"/></sheets></workbook>";
        let rels = "<Relationships><Relationship Id=\"rId1\" Target=\"worksheets/s1.xml\"/>\
            <Relationship Id=\"rId2\" Target=\"worksheets/s2.xml\"/></Relationships>";
        let styles =
            "<styleSheet><cellXfs><xf numFmtId=\"0\"/><xf numFmtId=\"14\"/></cellXfs></styleSheet>";
        zip(&[
            ("xl/workbook.xml", workbook.as_bytes()),
            ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
            ("xl/styles.xml", styles.as_bytes()),
            ("xl/worksheets/s1.xml", sheet.as_bytes()),
            (
                "xl/worksheets/s2.xml",
                b"<worksheet><sheetData/></worksheet>",
            ),
        ])
    }

    fn parse(rows: &[Vec<C>]) -> Option<ParsedDocument> {
        SheetStatement::parse(&sheet::read(&xlsx(rows)).unwrap())
    }

    fn line(date: &str, name: &str, cents: i64) -> ParsedLine {
        ParsedLine::new(
            Date::parse_iso(date).unwrap(),
            name,
            MonetaryAmount::cents(cents),
        )
    }

    // 46000 = 2025-12-09 (série do Excel, época de 1900).
    #[test]
    fn a_signed_value_column_is_read_below_a_header_after_some_notes() {
        let document = parse(&[
            vec![C::T("Extrato exportado - Fulano de Tal")],
            vec![],
            vec![
                C::T("Data"),
                C::T("Descrição"),
                C::T("Valor (R$)"),
                C::T("Saldo"),
            ],
            vec![
                C::D(46000),
                C::T("Pix  Livraria Alfa"),
                C::N(-10.5),
                C::N(100.0),
            ],
            vec![
                C::T("10/12/2025"),
                C::T("Salário"),
                C::T("1.234,56"),
                C::N(0.0),
            ],
            vec![
                C::T("2025-12-11 08:30"),
                C::T("Tarifa"),
                C::T("-7.1"),
                C::N(0.0),
            ],
            vec![C::T("Saldo final"), C::T(""), C::N(9.0)],
        ])
        .unwrap();
        assert_eq!(document.issuer, Issuer::Sheet);
        assert_eq!(document.kind, DocumentKind::Statement);
        assert_eq!(document.account, None);
        assert_eq!(document.from, Date::parse_iso("2025-12-09").unwrap());
        assert_eq!(document.to, Date::parse_iso("2025-12-11").unwrap());
        assert_eq!(document.declared, None);
        assert_eq!(
            document.lines,
            vec![
                line("2025-12-09", "Pix Livraria Alfa", -1050),
                line("2025-12-10", "Salário", 123_456),
                line("2025-12-11", "Tarifa", -710),
            ]
        );
    }

    #[test]
    fn credit_and_debit_columns_become_one_signed_value() {
        let document = parse(&[
            vec![
                C::T("DATA LANÇAMENTO"),
                C::T("Histórico"),
                C::T("Crédito"),
                C::T("Débito"),
            ],
            vec![C::D(46000), C::T("Depósito"), C::N(50.0), C::T("")],
            vec![C::D(46001), C::T("Compra"), C::T(""), C::N(20.25)],
            vec![C::D(46002), C::T("Estorno"), C::N(1.0), C::N(-3.0)],
        ])
        .unwrap();
        assert_eq!(
            document.lines,
            vec![
                line("2025-12-09", "Depósito", 5000),
                line("2025-12-10", "Compra", -2025),
                line("2025-12-11", "Estorno", -200),
            ]
        );
    }

    #[test]
    fn a_sheet_without_known_headers_or_movements_is_refused() {
        assert!(parse(&[vec![C::T("A"), C::T("B")], vec![C::N(1.0), C::N(2.0)]]).is_none());
        assert!(
            parse(&[vec![C::T("Data"), C::T("Descrição"), C::T("Valor")]]).is_none(),
            "no movement"
        );
        assert!(
            parse(&[
                vec![C::T("Data"), C::T("Descrição")],
                vec![C::D(46000), C::T("x")]
            ])
            .is_none(),
            "no value column"
        );
    }

    #[test]
    fn an_unreadable_value_refuses_the_whole_sheet() {
        assert!(
            parse(&[
                vec![C::T("Data"), C::T("Descrição"), C::T("Valor")],
                vec![C::D(46000), C::T("Ok"), C::N(1.0)],
                vec![C::D(46001), C::T("Estranho"), C::T("abc")],
            ])
            .is_none()
        );
    }
}
