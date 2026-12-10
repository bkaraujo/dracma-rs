//! Os testes dos layouts do Java (`*StatementTest`, `FlashCsvTest`, `ImportingTextsTest`), sobre os textos de `fixtures/`:
//! feitos como o texto de um documento real, cada célula onde fica, mas todo nome e valor inventado.

use super::*;
use crate::domain::{DocumentKind, Issuer, ParsedLine};
use br_commons::pdf::PdfPage;

fn fixture(name: &str) -> Vec<PdfLine> {
    let text = match name {
        "btg" => include_str!("../fixtures/btg-statement.txt"),
        "sicoob" => include_str!("../fixtures/sicoob-statement.txt"),
        "santander" => include_str!("../fixtures/santander-statement.txt"),
        _ => include_str!("../fixtures/santander-consolidated.txt"),
    };
    PdfPage::parse(text).lines
}

fn lines(lines: &[&str]) -> Vec<PdfLine> {
    lines.iter().map(|line| PdfLine::parse(line)).collect()
}

fn date(text: &str) -> Date {
    Date::parse_iso(text).unwrap()
}

fn line(day: &str, name: &str, cents: i64) -> ParsedLine {
    ParsedLine::new(date(day), name, MonetaryAmount::cents(cents))
}

fn cents(cents: i64) -> Option<MonetaryAmount> {
    Some(MonetaryAmount::cents(cents))
}

#[test]
fn btg_the_movements_are_read_with_the_cells_moved_above() {
    let lines = fixture("btg");
    assert!(BtgStatement.accepts(&lines));
    let document = BtgStatement.parse(&lines).unwrap();
    assert_eq!(document.issuer, Issuer::Btg);
    assert_eq!(document.kind, DocumentKind::Statement);
    assert_eq!(document.account.as_deref(), Some("4567"));
    assert_eq!(document.from, date("2026-01-01"));
    assert_eq!(document.to, date("2026-03-31"));
    assert_eq!(
        document.lines,
        vec![
            line("2026-01-02", "Pix enviado Livraria Alfa", -1000),
            line(
                "2026-01-12",
                "Pagamento de fatura do cartão Fatura do cartão BTG Pactual",
                -123456
            ),
            line("2026-02-02", "Juros - limite da conta BTG Pactual", -2268),
            line(
                "2026-03-30",
                "Pix recebido Secr. Da Receita Federal - Lote 2026/02",
                227390
            ),
            line("2026-03-30", btg::YIELD, 7),
            line("2026-03-31", btg::YIELD, 7),
        ]
    );
    assert_eq!(document.declared, cents(100680));
    assert!(document.matches());
}

#[test]
fn btg_another_document_is_not_of_btg() {
    assert!(!BtgStatement.accepts(&lines(&["[25,137] Extrato de conta corrente"])));
    assert!(!BtgStatement.accepts(&lines(&["[25,137] BTG Pactual"])));
}

#[test]
fn btg_without_the_period_it_is_not_read() {
    assert!(
        BtgStatement
            .parse(&lines(&["[25,137] Extrato de conta corrente BTG Pactual"]))
            .is_none()
    );
}

#[test]
fn btg_without_the_account_it_has_no_end_and_without_a_balance_of_a_day_no_total() {
    let document = BtgStatement
        .parse(&lines(&[
            "[43,82] Período do\t[142,231] 01/01/2026 a 31/03/2026",
            "[25,88] Lançamentos:\t[395,442] Saldo final\t[509,555] R$ 10,00",
            "[30,94] 02/01/2026 11h54\t[175,216] Pix enviado\t[300,328] Livraria Alfa\t[520,555] -R$ 10,00",
        ]))
        .unwrap();
    assert_eq!(document.account, None);
    assert_eq!(
        document.lines,
        vec![line("2026-01-02", "Pix enviado Livraria Alfa", -1000)]
    );
    assert_eq!(document.declared, None);
}

#[test]
fn consolidated_the_movement_of_the_checking_account_is_read() {
    let lines = fixture("consolidated");
    assert!(SantanderConsolidated.accepts(&lines));
    let document = SantanderConsolidated.parse(&lines).unwrap();
    assert_eq!(document.issuer, Issuer::Santander);
    assert_eq!(document.account.as_deref(), Some("5678"));
    assert_eq!(document.from, date("2026-01-01"));
    assert_eq!(document.to, date("2026-01-31"));
    assert_eq!(
        document.lines,
        vec![
            line(
                "2026-01-02",
                "IOF IMPOSTO OPERACOES FINANCEIRAS PERIODO: 01/12 A 31/12/25",
                -259
            ),
            line("2026-01-02", "JUROS SALDO UTILIZ ATE LIMITE", -8256),
            line("2026-01-03", "TED RECEBIDA EMPRESA EXEMPLO", 300000),
            line("2026-01-03", "REMUNERACAO APLICACAO AUTOMATICA", 2),
            line("2026-01-05", "PIX ENVIADO Fulano de Tal", -61900),
        ]
    );
    assert_eq!(document.declared, cents(229587));
    assert!(document.matches());
}

#[test]
fn consolidated_another_document_is_not_consolidated() {
    assert!(!SantanderConsolidated.accepts(&lines(&["[388,555] EXTRATO DE CONTA"])));
}

#[test]
fn consolidated_without_the_month_or_the_two_balances_it_is_not_read() {
    let header = "[34,48] Data\t[65,97] Descrição\t[298,343] Nº Documento";
    let month = "[497,548] dezembro/2025";
    let first = "[65,118] SALDO EM 30/11\t[513,541] 1,00";
    let second = "[65,118] SALDO EM 31/12\t[513,541] 1,00";
    assert!(
        SantanderConsolidated
            .parse(&lines(&[header, first, second]))
            .is_none()
    );
    assert!(
        SantanderConsolidated
            .parse(&lines(&[month, header]))
            .is_none()
    );
    assert!(
        SantanderConsolidated
            .parse(&lines(&[month, header, first]))
            .is_none()
    );
}

#[test]
fn consolidated_a_month_without_movements_totals_nothing() {
    let document = SantanderConsolidated
        .parse(&lines(&[
            "[497,548] dezembro/2025",
            "[34,48] Data\t[65,97] Descrição\t[298,343] Nº Documento",
            "[65,118] SALDO EM 30/11\t[513,541] 1,00",
            "[65,118] SALDO EM 31/12\t[513,541] 1,00",
        ]))
        .unwrap();
    assert_eq!(document.account, None);
    assert_eq!(document.declared, cents(0));
    assert_eq!(document.to, date("2025-12-31"));
}

#[test]
fn santander_a_movement_takes_the_line_above_and_the_line_under_it() {
    let lines = fixture("santander");
    assert!(SantanderStatement.accepts(&lines));
    let document = SantanderStatement.parse(&lines).unwrap();
    assert_eq!(document.issuer, Issuer::Santander);
    assert_eq!(document.account.as_deref(), Some("5678"));
    assert_eq!(document.from, date("2026-10-27"));
    assert_eq!(document.to, date("2026-11-25"));
    assert_eq!(
        document.lines,
        vec![
            line("2026-11-23", "Remuneracao aplicacao automatica", 1),
            line("2026-11-23", "Pix enviado Fulano De Tal", -25000),
            line("2026-11-16", "Pix recebido Beltrano Silva", 37000),
            line(
                "2026-11-12",
                "Pagamento de boleto outros bancos Loja Exemplo",
                -13434
            ),
        ]
    );
    assert_eq!(document.declared, cents(-1433));
    assert!(document.matches());
}

#[test]
fn santander_another_document_is_not_of_santander() {
    assert!(!SantanderStatement.accepts(&lines(&["[388,555] EXTRATO DE CONTA"])));
    assert!(!SantanderStatement.accepts(&lines(&["[40,188] DETALHE DOS MOVIMENTOS"])));
}

#[test]
fn santander_without_the_period_or_the_balances_it_is_not_read() {
    let period = "[40,206] Período: 27/10/2026 a 25/11/2026";
    let head = "[48,95] Saldo inicial\t[434,475] Saldo final";
    assert!(
        SantanderStatement
            .parse(&lines(&[head, "[48,94] R$ 500,00\t[434,480] R$ 485,67"]))
            .is_none()
    );
    assert!(SantanderStatement.parse(&lines(&[period])).is_none());
    assert!(
        SantanderStatement
            .parse(&lines(&[
                period,
                head,
                "[48,94] R$ 500,00\t[434,480] a apurar"
            ]))
            .is_none()
    );
}

#[test]
fn santander_the_spaces_of_any_kind_are_spaces() {
    let document = SantanderStatement
        .parse(&lines(&[
            "[40,206] Período:\u{a0}27/10/2026 a\u{2009}25/11/2026",
            "[48,95] Saldo inicial",
            "[48,94] R$\u{a0}500,00",
        ]))
        .unwrap();
    assert_eq!(document.account, None);
    assert_eq!(document.declared, cents(0));
}

#[test]
fn sicoob_the_values_and_the_signs_find_their_movement() {
    let lines = fixture("sicoob");
    assert!(SicoobStatement.accepts(&lines));
    let document = SicoobStatement.parse(&lines).unwrap();
    assert_eq!(document.issuer, Issuer::Sicoob);
    assert_eq!(document.account.as_deref(), Some("6789"));
    assert_eq!(document.from, date("2026-02-01"));
    assert_eq!(document.to, date("2026-02-28"));
    assert_eq!(
        document.lines,
        vec![
            line(
                "2026-02-06",
                "PIX REC.OUTRA IF MT Recebimento Pix FULANO DE TAL",
                500_000
            ),
            line("2026-02-19", "PIX EMIT.OUTRA IF", -300_000),
            line("2026-02-21", "TARIFA PACOTE", -1000),
        ]
    );
    assert_eq!(document.declared, cents(199_000));
    assert!(document.matches());
}

#[test]
fn sicoob_another_document_is_not_of_sicoob() {
    assert!(!SicoobStatement.accepts(&lines(&["[262,333] SICOOB"])));
    assert!(!SicoobStatement.accepts(&lines(&["[115,480] EXTRATO CONTA CORRENTE"])));
}

#[test]
fn sicoob_without_the_period_or_the_balance_before_it_it_is_not_read() {
    assert!(
        SicoobStatement
            .parse(&lines(&["[262,333] SICOOB EXTRATO CONTA CORRENTE"]))
            .is_none()
    );
    assert!(
        SicoobStatement
            .parse(&lines(&[
                "[115,260] PERÍODO: 01/02/2026 - 28/02/2026",
                "[226,369] HISTÓRICO DE MOVIMENTAÇÃO"
            ]))
            .is_none()
    );
}

#[test]
fn sicoob_a_month_without_movements_totals_nothing() {
    let document = SicoobStatement
        .parse(&lines(&[
            "[115,260] PERÍODO: 01/12/2025 - 31/12/2025",
            "[226,369] HISTÓRICO DE MOVIMENTAÇÃO",
            "[115,138] 20/11\t[154,234] SALDO ANTERIOR\t[446,480] 100,00C",
        ]))
        .unwrap();
    assert_eq!(document.account, None);
    assert_eq!(document.declared, cents(0));
    assert_eq!(document.to, date("2025-12-31"));
}

#[test]
fn flash_the_lines_and_the_balances_are_read() {
    let text = format!(
        "{}\n28/10/2026,18:41,\"MERCADO, EXEMPLO\",\"-R$ 488,80\",Cartão,\"R$ 196,15\"\n\n\
         15/10/2026,00:31,Depósito transferido,\"R$ 684,95\",Depósito,\"R$ 684,95\"\n",
        flash::HEADER
    );
    let document = FlashCsv::parse(&text).unwrap();
    assert_eq!(document.issuer, Issuer::Flash);
    assert_eq!(document.account, None);
    assert_eq!(document.from, date("2026-10-15"));
    assert_eq!(document.to, date("2026-10-28"));
    assert_eq!(
        document.lines,
        vec![
            line("2026-10-28", "MERCADO, EXEMPLO", -48880),
            line("2026-10-15", "Depósito transferido", 68495),
        ]
    );
    assert_eq!(document.declared, cents(19615));
    assert!(document.matches());
}

#[test]
fn flash_only_its_header_is_of_flash() {
    assert!(FlashCsv::accepts(&format!("  {}\n", flash::HEADER)));
    assert!(!FlashCsv::accepts("Data;Valor"));
}

#[test]
fn flash_a_line_out_of_shape_or_no_line_is_not_read() {
    let header = format!("{}\n", flash::HEADER);
    assert!(FlashCsv::parse(&header).is_none());
    assert!(FlashCsv::parse(&format!("{header}28/10/2026,18:41,MERCADO\n")).is_none());
    assert!(
        FlashCsv::parse(&format!(
            "{header}28/10/2026,18:41,MERCADO,dez reais,Cartão,\"R$ 1,00\"\n"
        ))
        .is_none()
    );
    assert!(
        FlashCsv::parse(&format!(
            "{header}28/10/2026,18:41,MERCADO,\"R$ 1,00\",Cartão,sem saldo\n"
        ))
        .is_none()
    );
}

#[test]
fn an_amount_is_negative_by_its_minus_or_its_debit() {
    assert_eq!(money("R$ 1.234,56"), cents(123_456));
    assert_eq!(money("-R$ 10,00"), cents(-1000));
    assert_eq!(money("2,59-"), cents(-259));
    assert_eq!(money("100,00D"), cents(-10000));
    assert_eq!(money("100,00C"), cents(10000));
    assert_eq!(money("0,00*"), cents(0));
    assert_eq!(money("10.00"), None);
    assert_eq!(money("dez"), None);
    assert_eq!(money("1234,56"), None);
}

#[test]
fn a_day_after_the_last_is_of_the_year_before() {
    assert_eq!(
        day_of_month("26/12", date("2026-01-31")),
        Some(date("2025-12-26"))
    );
    assert_eq!(
        day_of_month("02/01", date("2026-01-31")),
        Some(date("2026-01-02"))
    );
    assert_eq!(day("02/01/2026"), Some(date("2026-01-02")));
}

#[test]
fn a_document_whose_lines_miss_its_total_does_not_match() {
    let day = date("2026-01-01");
    let document = |declared| ParsedDocument {
        issuer: Issuer::Flash,
        kind: DocumentKind::Statement,
        account: None,
        from: day,
        to: day,
        declared,
        lines: Vec::new(),
    };
    assert!(!document(cents(1)).matches());
    assert!(document(cents(0)).matches());
}

#[test]
fn the_texts_are_joined_plain() {
    assert_eq!(join([" a ", " ", "  b "]), "a b");
    assert_eq!(column(None, 0, 10), "");
    let row = PdfLine::parse("[10,20] Dia\t[175,200] Pix\t[300,320] Fulano");
    assert_eq!(column(Some(&row), 170, 295), "Pix");
    assert_eq!(end("1-2"), "12");
    assert_eq!(end("01.2345678"), "5678");
}
