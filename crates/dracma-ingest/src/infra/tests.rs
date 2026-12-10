//! Os testes do Java da importação sobre o PostgreSQL: `CategoryRuleUseCaseTest`, `ImportUseCaseTest` e
//! `FileDocumentReaderTest`, mais a revisão das linhas repetidas, de mês fechado e dos estornos.

use super::testing::{Book, Leg, database_or_skip};
use crate::app::{
    ACCOUNT_KEY, BATCH_GONE_KEY, CATEGORY_KEY, PREFIX_LONG_KEY, PREFIX_REPEATED_KEY,
    PREFIX_REQUIRED_KEY, PREFIX_SHORT_KEY,
};
use crate::domain::{
    CategoryRule, DocumentReader, Issuer, LAYOUT_KEY, LineStatus, PASSWORD_KEY, ProposalSource,
    UNREADABLE_KEY,
};
use crate::infra::FileDocumentReader;
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use br_commons::pdf::PdfPage;
use dracma_accounting::domain::LedgerRepository;
use dracma_accounting::infra::SqlLedgerRepository;

fn key<T: std::fmt::Debug>(result: Result<T, BusinessError>) -> String {
    result.unwrap_err().key().to_owned()
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

#[test]
fn the_prefix_must_have_its_size_and_be_the_only_one() {
    let book = Book::new(database_or_skip!());
    let rules = &book.rules;
    assert_eq!(key(rules.create("  ", &book.games)), PREFIX_REQUIRED_KEY);
    assert_eq!(key(rules.create("ab", &book.games)), PREFIX_SHORT_KEY);
    assert_eq!(
        key(rules.create(&"x".repeat(CategoryRule::PREFIX_MAX + 1), &book.games)),
        PREFIX_LONG_KEY
    );
    rules.create("STEAM", &book.games).unwrap();
    let repeated = rules.create("steam", &book.delivery).unwrap_err();
    assert_eq!(repeated.key(), PREFIX_REPEATED_KEY);
    assert_eq!(repeated.args()[0].to_string(), "STEAM");
    assert_eq!(rules.rules().unwrap().len(), 1);
}

#[test]
fn the_category_takes_new_transactions_below_a_root() {
    let book = Book::new(database_or_skip!());
    assert_eq!(
        key(book.rules.create("STEAM", &book.expenses)),
        CATEGORY_KEY
    );
    let games = book.inactivate(&book.games);
    assert_eq!(key(book.rules.create("STEAM", &games)), CATEGORY_KEY);
    let categories = book.rules.categories().unwrap();
    assert!(!categories.contains(&book.expenses));
    assert!(categories.contains(&book.delivery));
}

#[test]
fn a_change_keeps_its_own_prefix_but_not_another() {
    let book = Book::new(database_or_skip!());
    let rules = &book.rules;
    let steam = rules.create("STEAM", &book.games).unwrap();
    rules.create("PAG*IFOOD", &book.delivery).unwrap();
    let changed = rules.update(&steam, "steam", &book.delivery).unwrap();
    assert_eq!(changed.prefix, "STEAM");
    assert_eq!(changed.category, book.delivery);
    assert_eq!(changed.id, steam.id);
    assert_eq!(
        key(rules.update(&steam, "pag*ifood", &book.games)),
        PREFIX_REPEATED_KEY
    );
}

#[test]
fn the_prefix_is_kept_in_capitals_however_typed() {
    let book = Book::new(database_or_skip!());
    let made = book.rules.create("  pão de açúcar ", &book.games).unwrap();
    assert_eq!(made.prefix, "PÃO DE AÇÚCAR");
    assert_eq!(
        book.rules.find(&made.id).unwrap().unwrap().prefix,
        "PÃO DE AÇÚCAR"
    );
    assert_eq!(
        book.rules.of("Pão de Açúcar Loja 12").unwrap().unwrap().id,
        made.id
    );
}

#[test]
fn a_rule_gone_is_not_found() {
    let book = Book::new(database_or_skip!());
    let gone = CategoryRule::new(br_commons::strings::uuid(), "SUMIDA", book.games.clone(), 0);
    let refused = book.rules.update(&gone, "OUTRA", &book.games).unwrap_err();
    assert_eq!(refused.key(), CategoryRule::NOT_FOUND_KEY);
    assert_eq!(refused.args()[0].to_string(), gone.id);
    assert_eq!(key(book.rules.delete(&gone)), CategoryRule::NOT_FOUND_KEY);
    assert!(book.rules.find(&gone.id).unwrap().is_none());
    assert!(book.rules.find("not an id").unwrap().is_none());
}

#[test]
fn a_name_takes_the_rule_of_the_longest_prefix_that_serves_it() {
    let book = Book::new(database_or_skip!());
    let rules = &book.rules;
    rules.create("PAG*", &book.games).unwrap();
    let ifood = rules.create("PAG*IFOOD", &book.delivery).unwrap();
    assert_eq!(
        rules.of("  pag*ifood restaurante xyz").unwrap().unwrap(),
        ifood
    );
    assert_eq!(rules.of("PAG*STEAM").unwrap().unwrap().category, book.games);
    assert!(rules.of("NETFLIX.COM").unwrap().is_none());
    let prefixes: Vec<String> = rules
        .rules()
        .unwrap()
        .into_iter()
        .map(|rule| rule.prefix)
        .collect();
    assert_eq!(prefixes, ["PAG*", "PAG*IFOOD"]);
    rules.used("pag*ifood x", &book.delivery).unwrap();
    rules.used("pag*ifood x", &book.games).unwrap();
    assert_eq!(
        rules.find(&ifood.id).unwrap().unwrap().uses,
        1,
        "only with its category"
    );
    rules.delete(&ifood).unwrap();
    assert_eq!(rules.of("PAG*IFOOD").unwrap().unwrap().category, book.games);
}

const CSV: &str = "Data,Hora,Movimentação,Valor,Meio de Pagamento,Saldo
20/10/2026,10:00,LOJA SEM DESCRICAO,\"-R$ 10,00\",Cartão,\"R$ 940,00\"
19/10/2026,10:00,Supermercado do mês,\"-R$ 20,00\",Cartão,\"R$ 950,00\"
18/10/2026,10:00,TRANSF CONTA X,\"-R$ 10,00\",Cartão,\"R$ 970,00\"
17/10/2026,10:00,MERCADO EXEMPLO,\"-R$ 20,00\",Cartão,\"R$ 980,00\"
";

#[test]
fn without_an_account_with_a_statement_the_document_has_nowhere_to_go() {
    let book = Book::new(database_or_skip!());
    assert_eq!(key(book.imports.read(CSV.as_bytes(), None)), ACCOUNT_KEY);
}

#[test]
fn the_history_knows_a_transaction_by_its_name_or_by_its_description_and_the_longest_rule_wins() {
    let book = Book::new(database_or_skip!());
    let flash = book.create("BANK", &book.banks, "Flash");
    let other = book.create("BANK", &book.banks, "Conta X");
    let old = book.create("BANK", &book.banks, "Velha");
    let old = book.inactivate(&old);
    book.rules.create("MERCADO", &book.market).unwrap();
    book.rules.create("MERCADO EX", &book.games).unwrap();
    let september = |day_of: u8| day(2026, 9, day_of);
    for description in [None, Some("  ")] {
        book.insert(
            Some("LOJA SEM DESCRICAO"),
            description,
            september(3),
            1,
            &[Leg::of(&flash, -1000), Leg::of(&book.market, 1000)],
        );
    }
    book.insert(
        None,
        Some("Supermercado do mês"),
        september(1),
        1,
        &[Leg::of(&other, -2000), Leg::of(&book.market, 2000)],
    );
    book.insert(
        Some("TRANSF CONTA X"),
        Some("Transferência"),
        september(2),
        1,
        &[Leg::of(&flash, -1000), Leg::of(&other, 1000)],
    );
    let offered: Vec<_> = book
        .imports
        .accounts()
        .unwrap()
        .into_iter()
        .filter(|account| account.parent() == Some(&book.banks))
        .collect();
    assert_eq!(
        offered,
        [other.clone(), flash.clone()],
        "the frozen account takes no document"
    );
    let review = book.imports.read(CSV.as_bytes(), None).unwrap();
    assert_eq!(review.account, flash);
    let nameless = &review.lines[0];
    assert_eq!(nameless.category.as_ref(), Some(&book.market));
    assert_eq!(nameless.source, ProposalSource::History);
    assert!(
        nameless.descriptions.is_empty(),
        "no description given before"
    );
    assert_eq!(nameless.history[0].uses, 2);
    let described = &review.lines[1];
    assert_eq!(described.history[0].name, "Supermercado do mês");
    assert_eq!(described.category.as_ref(), Some(&book.market));
    assert_eq!(
        review.lines[2].category.as_ref(),
        Some(&other),
        "a transfer: the other bank"
    );
    assert_eq!(
        review.lines[3].category.as_ref(),
        Some(&book.games),
        "the longest rule"
    );
    assert_eq!(review.lines[3].source, ProposalSource::Rule);
    assert_eq!(
        key(book.imports.review_for(&review.batch, &old)),
        ACCOUNT_KEY
    );
    assert_eq!(
        book.imports.review(&review.batch).unwrap().batch,
        review.batch
    );
    assert_eq!(key(book.imports.review("nope")), BATCH_GONE_KEY);
}

#[test]
fn a_line_already_in_the_ledger_or_of_a_closed_month_is_not_new_and_a_credit_may_reverse() {
    let database = database_or_skip!();
    let book = Book::new(database.clone());
    let flash = book.create("BANK", &book.banks, "Flash");
    // a mesma linha duas vezes no extrato e uma no livro: só a primeira é repetida
    book.insert(
        Some("MERCADO EXEMPLO"),
        None,
        day(2026, 10, 17),
        1,
        &[Leg::of(&flash, -2000), Leg::of(&book.market, 2000)],
    );
    // uma compra de 30,00 em 3 parcelas, a primeira em outubro, com um item de memo
    let purchase = book.insert(
        Some("LOJA PARCELADA"),
        None,
        day(2026, 10, 1),
        3,
        &[
            Leg {
                installment: Some(1),
                due: Some(day(2026, 10, 1)),
                ..Leg::of(&flash, -1000)
            },
            Leg {
                installment: Some(1),
                due: Some(day(2026, 10, 1)),
                memo: Some("Camisa"),
                ..Leg::of(&book.games, 1000)
            },
        ],
    );
    let csv = "Data,Hora,Movimentação,Valor,Meio de Pagamento,Saldo
20/10/2026,10:00,ESTORNO LOJA,\"R$ 10,00\",Cartão,\"R$ 960,00\"
17/10/2026,10:00,MERCADO EXEMPLO,\"-R$ 20,00\",Cartão,\"R$ 950,00\"
17/10/2026,10:00,MERCADO EXEMPLO,\"-R$ 20,00\",Cartão,\"R$ 970,00\"
30/09/2026,10:00,ANTIGA,\"-R$ 5,00\",Cartão,\"R$ 990,00\"
";
    SqlLedgerRepository::new(database)
        .close(Some(br_commons::chrono::YearMonth::new(2026, 9).unwrap()))
        .unwrap();
    let review = book.imports.read(csv.as_bytes(), None).unwrap();
    let status: Vec<_> = review.lines.iter().map(|line| line.status).collect();
    assert_eq!(
        status,
        [
            LineStatus::New,
            LineStatus::Duplicate,
            LineStatus::New,
            LineStatus::Closed
        ]
    );
    let targets = &review.lines[0].targets;
    assert_eq!(targets.len(), 1);
    assert!(targets[0].whole());
    assert_eq!(targets[0].key(), format!("{purchase}:1"));
    assert_eq!(targets[0].category, book.games);
    assert!(
        review.lines[2].targets.is_empty(),
        "a debit reverses nothing"
    );
}

/// Um PDF de `page` (o texto de `PdfPage::parse`): cada célula na sua posição, uma linha sob a outra, Helvetica 9.
fn pdf(page: &str) -> Vec<u8> {
    let mut content = b"BT /F1 9 Tf\n".to_vec();
    let mut y = 800;
    for line in PdfPage::parse(page).lines {
        for cell in line.cells {
            content.extend_from_slice(format!("1 0 0 1 {} {y} Tm (", cell.left).as_bytes());
            for c in cell.text.chars() {
                let byte = u8::try_from(u32::from(c)).unwrap_or(b'?');
                if matches!(byte, b'(' | b')' | b'\\') {
                    content.push(b'\\');
                }
                content.push(byte);
            }
            content.extend_from_slice(b") Tj\n");
        }
        y -= 14;
    }
    content.extend_from_slice(b"ET\n");
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(&content);
    stream.extend_from_slice(b"\nendstream");
    let objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents 5 0 R >>"
            .to_vec(),
        stream,
    ];
    let mut file = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(file.len());
        file.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        file.extend_from_slice(object);
        file.extend_from_slice(b"\nendobj\n");
    }
    let xref = file.len();
    file.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        file.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    file.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    file
}

#[test]
fn a_pdf_is_read_by_its_layout() {
    let document = FileDocumentReader
        .read(&pdf(include_str!("fixtures/sicoob-statement.txt")), None)
        .unwrap();
    assert_eq!(document.issuer, Issuer::Sicoob);
    assert_eq!(document.lines.len(), 3);
    assert!(document.matches());
}

#[test]
fn a_pdf_refused_says_why() {
    let locked = include_bytes!("../../../br-commons/src/pdf/fixtures/locked_r3.pdf");
    let reader = FileDocumentReader;
    assert_eq!(key(reader.read(locked, None)), PASSWORD_KEY);
    let mut password = ['s', 'e', 'g', 'r', 'e', 'd', 'o'];
    assert_eq!(
        key(reader.read(locked, Some(&mut password))),
        LAYOUT_KEY,
        "opened, of no bank"
    );
    assert_eq!(password, ['\0'; 7], "wiped");
    assert_eq!(key(reader.read(b"%PDF-1.7 quebrado", None)), UNREADABLE_KEY);
    assert_eq!(
        key(reader.read(&pdf("[40,90] Extrato de outro banco"), None)),
        LAYOUT_KEY
    );
    assert_eq!(
        key(reader.read(&pdf("[40,90] EXTRATO CONSOLIDADO INTELIGENTE"), None)),
        LAYOUT_KEY
    );
}

#[test]
fn another_file_is_the_csv_of_flash_or_nothing() {
    let reader = FileDocumentReader;
    let mut password = ['n', 'a', 'd', 'a'];
    let csv = "\u{feff}Data,Hora,Movimentação,Valor,Meio de Pagamento,Saldo\n28/10/2026,18:41,MERCADO,\"-R$ 1,00\",Cartão,\"R$ 0,00\"\n";
    assert_eq!(
        reader
            .read(csv.as_bytes(), Some(&mut password))
            .unwrap()
            .issuer,
        Issuer::Flash
    );
    assert_eq!(password, ['\0'; 4], "wiped, though no PDF asked for it");
    assert_eq!(key(reader.read(b"Data;Valor", None)), LAYOUT_KEY);
    assert_eq!(key(reader.read(b"%P", None)), LAYOUT_KEY);
}

#[test]
fn a_spreadsheet_is_read_by_the_reader_and_what_is_not_one_is_refused() {
    use super::layout::sheet_tests::{C, xlsx};
    let book = xlsx(&[
        vec![C::T("Data"), C::T("Descrição"), C::T("Valor")],
        vec![C::T("05/12/2026"), C::T("Padaria"), C::N(-12.34)],
    ]);
    let mut password = ['x'];
    let document = FileDocumentReader.read(&book, Some(&mut password)).unwrap();
    assert_eq!(password, ['\0']);
    assert_eq!(document.issuer, Issuer::Sheet);
    assert_eq!(document.sum(), MonetaryAmount::cents(-1234));
    let key = |bytes: &[u8]| key(FileDocumentReader.read(bytes, None));
    assert_eq!(key(&book[..book.len() / 2]), UNREADABLE_KEY);
    let other = xlsx(&[vec![C::T("A")]]);
    assert_eq!(key(&other), LAYOUT_KEY);
    assert_eq!(key(b"PK\x03\x04 nao e zip"), UNREADABLE_KEY);
}
