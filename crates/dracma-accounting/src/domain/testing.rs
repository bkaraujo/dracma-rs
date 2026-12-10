//! Contas em memória para os testes do domínio, com os tipos da V1.

use super::{Account, AccountNature, AccountType};

/// O tipo `code` como a V1 o grava.
pub(crate) fn kind(code: &str) -> AccountType {
    let financial = matches!(code, "BANK" | "CASH" | "CREDIT" | "BROKER");
    AccountType {
        code: code.to_owned(),
        nature: AccountNature {
            code: if financial { "FINANCE" } else { "ACCOUNTING" }.to_owned(),
            financial,
        },
        order: 0,
        allow_statement: financial,
        reversed: matches!(code, "EQUITY" | "INCOME"),
        balance_sheet: matches!(code, "ASSET" | "LIABILITY"),
        default_statement: code == "BANK",
        evolution: matches!(code, "EXPENSE" | "INCOME"),
        revenue: code == "INCOME",
    }
}

/// Uma conta nova do tipo `code`, sem pai.
pub(crate) fn account(code: &str) -> Account {
    Account::new(br_commons::strings::uuid(), code, kind(code), None)
}
