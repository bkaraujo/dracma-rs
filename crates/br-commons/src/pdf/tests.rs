//! Testes do leitor de PDF: PDFs escritos aqui (Helvetica padrão, uma linha sob a outra) e arquivos de `fixtures/`.

use super::crypt::{PADDING, md5, rc4};
use super::*;
use crate::inflate::adler32;

const TOP: f64 = 800.0;
const LEADING: f64 = 14.0;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn escape(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for ch in text.chars() {
        let byte = u8::try_from(u32::from(ch)).unwrap_or(b'?');
        if matches!(byte, b'(' | b')' | b'\\') {
            out.push(b'\\');
        }
        out.push(byte);
    }
    out
}

/// O conteúdo de uma página: cada célula na sua posição, uma linha sob a outra, Helvetica 9.
fn content(page: &str) -> Vec<u8> {
    let mut out = b"BT /F1 9 Tf\n".to_vec();
    let mut y = TOP;
    for line in PdfPage::parse(page).lines {
        for cell in line.cells {
            out.extend_from_slice(format!("1 0 0 1 {} {} Tm (", cell.left, y).as_bytes());
            out.extend_from_slice(&escape(&cell.text));
            out.extend_from_slice(b") Tj\n");
        }
        y -= LEADING;
    }
    out.extend_from_slice(b"ET\n");
    out
}

/// zlib com blocos `stored` (sem compressão, mas um fluxo zlib válido).
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut chunks = data.chunks(60_000).peekable();
    if chunks.peek().is_none() {
        out.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
    }
    while let Some(chunk) = chunks.next() {
        out.push(u8::from(chunks.peek().is_none()));
        out.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
        out.extend_from_slice(&(!(chunk.len() as u16)).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

struct Lock {
    key: Vec<u8>,
    owner: Vec<u8>,
    user: Vec<u8>,
    id: Vec<u8>,
}

/// Criptografia RC4 de 128 bits, revisão 3, com `password` de usuário.
fn lock(password: &str) -> Lock {
    let owner: Vec<u8> = [md5(b"dono"), md5(b"dono2")].concat();
    let id = md5(b"id").to_vec();
    let mut padded: Vec<u8> = password.bytes().collect();
    padded.extend_from_slice(&PADDING[..32 - padded.len()]);
    let mut input = padded;
    input.extend_from_slice(&owner);
    input.extend_from_slice(&(-4i32).to_le_bytes());
    input.extend_from_slice(&id);
    let mut key = md5(&input).to_vec();
    for _ in 0..50 {
        key = md5(&key).to_vec();
    }
    let mut seed = PADDING.to_vec();
    seed.extend_from_slice(&id);
    let mut user = rc4(&key, &md5(&seed));
    for round in 1..=19u8 {
        let round_key: Vec<u8> = key.iter().map(|b| b ^ round).collect();
        user = rc4(&round_key, &user);
    }
    user.resize(32, 0);
    Lock {
        key,
        owner,
        user,
        id,
    }
}

fn object_key(lock: &Lock, number: u32) -> Vec<u8> {
    let mut seed = lock.key.clone();
    seed.extend_from_slice(&number.to_le_bytes()[..3]);
    seed.extend_from_slice(&[0, 0]);
    md5(&seed)[..16].to_vec()
}

/// PDF de `pages` (texto de `PdfPage::parse`), com xref clássica; `flate` comprime (blocos stored), `password` cifra.
fn pdf(pages: &[&str], flate: bool, password: Option<&str>) -> Vec<u8> {
    let lock = password.map(lock);
    let mut objects: Vec<Vec<u8>> = vec![Vec::new(); 3];
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 4 + 2 * i))
        .collect();
    objects[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    objects[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        pages.len()
    )
    .into_bytes();
    objects[2] =
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec();
    for (i, page) in pages.iter().enumerate() {
        let number = 5 + 2 * i as u32;
        objects.push(
            format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {number} 0 R >>").into_bytes(),
        );
        let mut data = content(page);
        let filter = if flate {
            data = zlib_stored(&data);
            "/Filter /FlateDecode "
        } else {
            ""
        };
        if let Some(lock) = &lock {
            data = rc4(&object_key(lock, number), &data);
        }
        let mut object = format!("<< {filter}/Length {} >>\nstream\n", data.len()).into_bytes();
        object.extend_from_slice(&data);
        object.extend_from_slice(b"\nendstream");
        objects.push(object);
    }
    let encrypt_number = objects.len() as u32 + 1;
    if let Some(lock) = &lock {
        objects.push(
            format!(
                "<< /Filter /Standard /V 2 /R 3 /Length 128 /P -4 /O <{}> /U <{}> >>",
                hex(&lock.owner),
                hex(&lock.user)
            )
            .into_bytes(),
        );
    }
    let mut file = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(file.len());
        file.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        file.extend_from_slice(object);
        file.extend_from_slice(b"\nendobj\n");
    }
    let xref_at = file.len();
    file.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        file.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    let encrypt = lock.as_ref().map_or(String::new(), |lock| {
        format!(
            " /Encrypt {encrypt_number} 0 R /ID [<{0}> <{0}>]",
            hex(&lock.id)
        )
    });
    file.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R{encrypt} >>\nstartxref\n{xref_at}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    file
}

fn texts(pages: &[PdfPage]) -> Vec<Vec<String>> {
    pages
        .iter()
        .flat_map(|page| page.lines.iter())
        .map(|line| line.cells.iter().map(|cell| cell.text.clone()).collect())
        .collect()
}

const TABLE: &str = "[40,90] 02/01/2026 11h54\t[175,216] Pix enviado\t[300,328] Livraria Alfa\t[515,555] -R$ 10,00\n[40,90] Saldo final da conta";

fn expected_table() -> Vec<Vec<String>> {
    vec![
        vec![
            "02/01/2026 11h54".into(),
            "Pix enviado".into(),
            "Livraria Alfa".into(),
            "-R$ 10,00".into(),
        ],
        vec!["Saldo final da conta".into()],
        vec!["Segunda página".into()],
    ]
}

#[test]
fn a_wide_gap_starts_a_cell_a_narrow_one_is_a_space() {
    for flate in [false, true] {
        let file = pdf(&[TABLE, "[40,90] Segunda página"], flate, None);
        let pages = read(&file, None).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(texts(&pages), expected_table(), "flate={flate}");
        let cells = &pages[0].lines[0].cells;
        assert_eq!(
            cells.iter().map(|c| c.left).collect::<Vec<_>>(),
            [40, 175, 300, 515]
        );
        assert!(cells[1].right > 200 && cells[1].right < 230, "{cells:?}");
    }
}

#[test]
fn the_password_opens_it_and_is_wiped() {
    let file = pdf(&[TABLE, "[40,90] Segunda página"], true, Some("segredo"));
    assert_eq!(read(&file, None).unwrap_err(), PdfFailure::Password);
    assert_eq!(
        read(&file, Some(&mut ['e', 'r', 'r', 'a', 'd', 'a'])).unwrap_err(),
        PdfFailure::Password
    );
    let mut password: Vec<char> = "segredo".chars().collect();
    let pages = read(&file, Some(&mut password)).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(texts(&pages), expected_table());
    assert_eq!(password, vec!['\0'; 7], "wiped");
}

#[test]
fn an_empty_password_is_the_default_of_locked_files() {
    let file = pdf(&["[40,90] Aberto"], false, Some(""));
    let pages = read(&file, None).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(texts(&pages), vec![vec!["Aberto".to_owned()]]);
}

#[test]
fn what_is_no_pdf_is_unreadable() {
    assert_eq!(
        read(b"%PDF-1.7 quebrado", None).unwrap_err(),
        PdfFailure::Unreadable
    );
    assert_eq!(read(b"", None).unwrap_err(), PdfFailure::Unreadable);
    assert_eq!(
        read(b"PK\x03\x04", None).unwrap_err(),
        PdfFailure::Unreadable
    );
}

#[test]
fn a_broken_xref_is_rebuilt() {
    let mut file = pdf(&[TABLE, "[40,90] Segunda página"], false, None);
    let at = file
        .windows(9)
        .rposition(|w| w == b"startxref")
        .unwrap_or(0);
    file.truncate(at);
    file.extend_from_slice(b"startxref\n1\n%%EOF\n");
    let pages = read(&file, None).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(texts(&pages), expected_table());
}

#[test]
fn a_page_is_written_and_read_as_text() {
    let page = PdfPage::parse("[40,90] Data\t[175,216] Valor\n\nsem posição");
    assert_eq!(
        page.to_string(),
        "[40,90] Data\t[175,216] Valor\n[0,0] sem posição"
    );
    assert_eq!(page.lines[0].text(), "Data Valor");
}

#[test]
fn damaged_files_never_panic() {
    let file = pdf(&[TABLE, "[40,90] Segunda página"], true, Some("segredo"));
    for cut in (0..file.len()).step_by(7) {
        let _ = read(&file[..cut], None);
    }
    for at in (0..file.len()).step_by(11) {
        let mut broken = file.clone();
        broken[at] ^= 0xff;
        let _ = read(&broken, Some(&mut ['s', 'e', 'g', 'r', 'e', 'd', 'o']));
    }
}

/// Esperado dos PDFs de `fixtures/` feitos pelo Ghostscript (de um PostScript com Helvetica 9 e Times 9; o `\341` do PostScript é `Æ` na codificação padrão, e o pdftotext lê igual).
fn expected_gs() -> Vec<Vec<String>> {
    vec![
        vec![
            "02/01/2026 11h54".into(),
            "Pix enviado".into(),
            "Livraria Alfa".into(),
            "-R$ 10,00".into(),
        ],
        vec!["Saldo final da conta".into()],
        vec!["Segunda pÆgina".into()],
    ]
}

#[test]
fn xref_and_object_streams_from_ghostscript() {
    let file = include_bytes!("fixtures/xref_stream.pdf");
    let pages = read(file, None).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(pages.len(), 2);
    assert_eq!(texts(&pages), expected_gs());
    assert_eq!(
        pages[0].lines[0]
            .cells
            .iter()
            .map(|c| c.left)
            .collect::<Vec<_>>(),
        [40, 175, 300, 515]
    );
}

#[test]
fn rc4_128_from_ghostscript_with_a_user_password() {
    let file = include_bytes!("fixtures/locked_r3.pdf");
    assert_eq!(read(file, None).unwrap_err(), PdfFailure::Password);
    let pages = read(file, Some(&mut ['s', 'e', 'g', 'r', 'e', 'd', 'o']))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(texts(&pages), expected_gs());
    // a senha de dono também abre
    let pages =
        read(file, Some(&mut ['d', 'o', 'n', 'o'])).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(texts(&pages), expected_gs());
}

#[test]
fn aes_128_is_opened() {
    // feito por script (AESV2, openssl) e conferido com o pdftotext
    let file = include_bytes!("fixtures/locked_aes.pdf");
    assert_eq!(
        read(file, Some(&mut ['x'])).unwrap_err(),
        PdfFailure::Password
    );
    let pages = read(file, Some(&mut ['s', 'e', 'g', 'r', 'e', 'd', 'o']))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        texts(&pages),
        vec![vec!["02/01/2026 11h54", "Pix enviado"], vec!["Saldo final"]]
    );
}

#[test]
fn composite_fonts_use_tounicode_and_cid_widths() {
    let pages =
        read(include_bytes!("fixtures/cid.pdf"), None).unwrap_or_else(|error| panic!("{error}"));
    let line = &pages[0].lines;
    assert_eq!(line[0].to_string(), "[50,66] A B\t[300,307] B");
    assert_eq!(line[1].to_string(), "[50,60] éé");
}
