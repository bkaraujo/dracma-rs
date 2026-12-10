//! Os lançamentos no banco, pelo caso de uso (os testes `TransactionUseCaseTest`, `InstallmentTransactionsTest`,
//! `InstallmentRulesTest`, `ReversalTransactionsTest`, `PlannedTransactionsTest` e os do repositório do Java).

use super::testing::database_or_skip;
use super::{
    SqlAccountRepository, SqlAccountTypeRepository, SqlLedgerRepository, SqlTransactionRepository,
    SqlTransactions,
};
use crate::app::{
    AccountUseCase, InstallmentPlan, InstallmentUpdateSpec, LedgerAccountRules,
    LedgerTransactionRules, LedgerUseCase, TransactionCreateSpec, TransactionReverseSpec,
    TransactionUpdateSpec, TransactionUseCase,
};
use crate::domain::installments;
use crate::domain::{
    Account, AccountRepository, AccountTypeRepository, AccountingResult, LedgerRepository,
    NobodyListens, Reversal, Transaction, TransactionNature, TransactionRepository,
    TransactionSplit, amount_max,
};
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::DataSource;
use std::collections::BTreeMap;
use std::sync::Arc;

const BOUGHT: (i32, u8, u8) = (2026, 11, 10);
const SPLITS: &str = "transaction.installments.splits";
const CLOSED: &str = "ledger.closed";

struct Book {
    database: DataSource,
    repository: Arc<dyn TransactionRepository>,
    types: Arc<dyn AccountTypeRepository>,
    accounts: AccountUseCase,
    ledger: LedgerUseCase,
    entries: TransactionUseCase,
    bank: Account,
    card: Account,
    market: Account,
    feira: Account,
}

impl Book {
    fn over(database: DataSource) -> Self {
        let types: Arc<dyn AccountTypeRepository> =
            Arc::new(SqlAccountTypeRepository::load(&database).unwrap());
        let accounts_repository: Arc<dyn AccountRepository> = Arc::new(SqlAccountRepository::new(
            database.clone(),
            Arc::clone(&types),
        ));
        let repository: Arc<dyn TransactionRepository> = Arc::new(SqlTransactionRepository::new(
            database.clone(),
            Arc::clone(&accounts_repository),
        ));
        let ledger_repository: Arc<dyn LedgerRepository> =
            Arc::new(SqlLedgerRepository::new(database.clone()));
        let transactions = Arc::new(SqlTransactions::new(database.clone()));
        let ledger = LedgerUseCase::new(
            Arc::clone(&ledger_repository),
            Arc::clone(&accounts_repository),
            Arc::clone(&repository),
            transactions.clone(),
        );
        let accounts = AccountUseCase::new(
            Arc::clone(&accounts_repository),
            Arc::clone(&types),
            Arc::clone(&repository),
            Arc::new(NobodyListens),
            transactions.clone(),
            Arc::new(LedgerAccountRules::new(
                Arc::clone(&ledger_repository),
                Arc::clone(&repository),
            )),
        );
        let entries = TransactionUseCase::new(
            Arc::clone(&repository),
            Arc::clone(&accounts_repository),
            transactions,
            Arc::new(LedgerTransactionRules::new(
                ledger_repository,
                accounts_repository,
            )),
        );
        let root = |code: &str| {
            accounts
                .roots()
                .unwrap()
                .into_iter()
                .find(|root| root.kind.code == code)
                .unwrap()
        };
        let create = |code: &str, parent: &Account, name: &str| {
            accounts
                .create(name, types.find(code).unwrap(), Some(parent))
                .unwrap()
        };
        let banks = create("ASSET", &root("ASSET"), "Contas Bancárias");
        let cards = create("LIABILITY", &root("LIABILITY"), "Cartões de Crédito");
        let home = create("EXPENSE", &root("EXPENSE"), "Moradia");
        let bank = create("BANK", &banks, "BTG");
        let card = create("CREDIT", &cards, "Cartão");
        let market = create("EXPENSE", &home, "Supermercado");
        let feira = create("EXPENSE", &home, "Feira");
        Self {
            database,
            repository,
            types,
            accounts,
            ledger,
            entries,
            bank,
            card,
            market,
            feira,
        }
    }

    fn create(&self, code: &str, parent: &Account, name: &str) -> Account {
        self.accounts
            .create(name, self.types.find(code).unwrap(), Some(parent))
            .unwrap()
    }

    fn bought(
        &self,
        description: &str,
        day: Date,
        cents: i64,
        plan: Option<InstallmentPlan>,
    ) -> Transaction {
        self.entries
            .create(self.spec(description, day, cents, plan))
            .unwrap()
    }

    fn spec(
        &self,
        description: &str,
        day: Date,
        cents: i64,
        plan: Option<InstallmentPlan>,
    ) -> TransactionCreateSpec {
        let mut spec =
            TransactionCreateSpec::new(description, day, pair(&self.card, &self.market, cents));
        spec.installments = plan;
        spec
    }

    fn reload(&self, transaction: &Transaction) -> Transaction {
        self.entries.find(&transaction.id).unwrap().unwrap()
    }

    fn installment(
        &self,
        purchase: &Transaction,
        installment: i32,
        cents: i64,
    ) -> AccountingResult<Transaction> {
        self.entries.update_installment(InstallmentUpdateSpec {
            original: purchase.clone(),
            installment,
            amount: MonetaryAmount::cents(cents),
        })
    }

    fn reverse(&self, transaction: &Transaction, days: &[(i32, Date)]) -> Transaction {
        self.entries
            .reverse(TransactionReverseSpec {
                original: transaction.clone(),
                days: days.iter().copied().collect::<BTreeMap<_, _>>(),
                refunds: Vec::new(),
            })
            .unwrap()
    }
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn bought_on() -> Date {
    day(BOUGHT.0, BOUGHT.1, BOUGHT.2)
}

fn month(year: i32, month: u8) -> Option<YearMonth> {
    YearMonth::new(year, month)
}

/// `cents` saindo de `from` e entrando em `to`.
fn pair(from: &Account, to: &Account, cents: i64) -> Vec<TransactionSplit> {
    vec![
        TransactionSplit::new(
            from.clone(),
            TransactionNature::Outgoing,
            MonetaryAmount::cents(cents),
        ),
        TransactionSplit::new(
            to.clone(),
            TransactionNature::Incoming,
            MonetaryAmount::cents(cents),
        ),
    ]
}

/// Recusado com a chave `key` e os argumentos `args`, como texto.
fn refused<T: std::fmt::Debug>(result: AccountingResult<T>, key: &str, args: &[&str]) {
    let error = result.expect_err("refused");
    assert_eq!(error.key(), key, "{error:?}");
    let given: Vec<String> = error.args().iter().map(ToString::to_string).collect();
    assert_eq!(given, args, "{error:?}");
}

/// Cada perna: a parcela, o valor com sinal e o dia em que conta, por parcela, a que sai primeiro.
fn legs(transaction: &Transaction) -> Vec<String> {
    let mut splits: Vec<&TransactionSplit> = transaction.splits.iter().collect();
    splits.sort_by_key(|split| (split.number(), split.nature == TransactionNature::Incoming));
    splits
        .iter()
        .map(|split| {
            format!(
                "{} {} {}",
                split.number(),
                split.signed().plain(),
                transaction.effective(split)
            )
        })
        .collect()
}

/// As pernas de `purchase`, as da parcela `installment` movendo `cents`.
fn amounts(purchase: &Transaction, installment: i32, cents: i64) -> Vec<TransactionSplit> {
    purchase
        .splits
        .iter()
        .map(|split| {
            if split.installment == Some(installment) {
                split.with_amount(MonetaryAmount::cents(cents))
            } else {
                split.clone()
            }
        })
        .collect()
}

/// As pernas de `purchase`, as da parcela `installment` cobradas em `due`.
fn due(purchase: &Transaction, installment: i32, due: Date) -> Vec<TransactionSplit> {
    purchase
        .splits
        .iter()
        .map(|split| {
            if split.installment == Some(installment) {
                split.with_due(Some(due))
            } else {
                split.clone()
            }
        })
        .collect()
}

/// As pernas de `purchase` e, para cada uma de `numbers`, cópias das da primeira parcela.
fn added(purchase: &Transaction, numbers: &[i32]) -> Vec<TransactionSplit> {
    let mut legs = purchase.splits.clone();
    for &number in numbers {
        for split in purchase
            .splits
            .iter()
            .filter(|split| split.installment == Some(1))
        {
            legs.push(TransactionSplit::with(
                br_commons::strings::uuid(),
                split.account.clone(),
                split.nature,
                split.amount,
                Some(number),
                None,
            ));
        }
    }
    legs
}

fn update(
    original: &Transaction,
    description: &str,
    splits: Vec<TransactionSplit>,
) -> TransactionUpdateSpec {
    TransactionUpdateSpec::new(original, description, splits)
}

// ------------------------------------------------------------------------------------------------ TransactionUseCaseTest

#[test]
fn a_transaction_that_is_gone_is_not_found() {
    let book = Book::over(database_or_skip!());
    let transaction = book
        .entries
        .create(TransactionCreateSpec::new(
            "Mercado",
            bought_on(),
            pair(&book.bank, &book.market, 1000),
        ))
        .unwrap();
    book.entries.delete(&transaction).unwrap();
    refused(
        book.entries.delete(&transaction),
        "transaction.not_found",
        &[&transaction.id],
    );
}

#[test]
fn the_rules_of_a_transaction_refuse_what_does_not_fit() {
    let book = Book::over(database_or_skip!());
    let fuel = book.create(
        "EXPENSE",
        &book.market.parent().unwrap().clone(),
        "Combustível",
    );
    refused(
        book.entries.create(TransactionCreateSpec::new(
            "Mercado",
            bought_on(),
            pair(&fuel, &book.market, 10),
        )),
        "transaction.balance.involve",
        &[],
    );
    refused(
        book.entries.create(TransactionCreateSpec::new(
            "Zero",
            bought_on(),
            pair(&book.bank, &book.market, 0),
        )),
        "transaction.split.not_positive",
        &[],
    );
    let mut named =
        TransactionCreateSpec::new("T", bought_on(), pair(&book.bank, &book.market, 10));
    named.name = Some("n".repeat(81));
    refused(
        book.entries.create(named.clone()),
        "transaction.name.too_long",
        &["80"],
    );
    named.name = Some("   ".to_owned());
    refused(book.entries.create(named), "transaction.name.blank", &[]);
    refused(
        book.entries.create(TransactionCreateSpec::new(
            "  ",
            bought_on(),
            pair(&book.bank, &book.market, 10),
        )),
        "transaction.description.required",
        &[],
    );
    refused(
        book.entries.create(TransactionCreateSpec::new(
            "Mesma",
            bought_on(),
            pair(&book.bank, &book.bank, 10),
        )),
        "transaction.account.repeated",
        &[],
    );
    let large = amount_max().plus(MonetaryAmount::cents(1)).unwrap();
    let too_large = vec![
        TransactionSplit::new(book.bank.clone(), TransactionNature::Outgoing, large),
        TransactionSplit::new(book.market.clone(), TransactionNature::Incoming, large),
    ];
    refused(
        book.entries
            .create(TransactionCreateSpec::new("Grande", bought_on(), too_large)),
        "transaction.split.too_large",
        &["9999999999.99"],
    );
}

#[test]
fn a_transaction_must_have_either_a_name_or_a_description() {
    let book = Book::over(database_or_skip!());
    let plain = book
        .entries
        .create(TransactionCreateSpec::new(
            "Transação 01",
            bought_on(),
            pair(&book.bank, &book.market, 1000),
        ))
        .unwrap();
    assert_eq!(plain.name, "");
    let mut cleared = update(&plain, "", pair(&book.bank, &book.market, 2000));
    cleared.description = None;
    refused(
        book.entries.update(cleared),
        "transaction.name_or_description",
        &[],
    );

    let mut spec = TransactionCreateSpec::new(
        "Transação 01",
        bought_on(),
        pair(&book.bank, &book.market, 1000),
    );
    spec.name = Some("T1".to_owned());
    let named = book.entries.create(spec).unwrap();
    let mut cleared = update(&named, "", pair(&book.bank, &book.market, 2000));
    cleared.description = None;
    let updated = book.entries.update(cleared).unwrap();
    assert_eq!(updated.name, "T1");
    assert_eq!(updated.description, None);
    assert_eq!(book.reload(&updated).amount(), MonetaryAmount::cents(2000));
}

#[test]
fn realizing_keeps_the_rest_and_an_update_without_the_flag_keeps_it() {
    let book = Book::over(database_or_skip!());
    let mut spec = TransactionCreateSpec::new(
        "Mercado",
        day(2026, 3, 10),
        pair(&book.bank, &book.market, 1000),
    );
    spec.realized = false;
    let planned = book.entries.create(spec).unwrap();

    let kept = book
        .entries
        .update(update(
            &planned,
            "Outra",
            pair(&book.bank, &book.market, 2000),
        ))
        .unwrap();
    assert!(!book.reload(&kept).realized);

    let mut realize = update(&kept, "Outra", pair(&book.bank, &book.market, 2000));
    realize.realized = true;
    book.entries.update(realize).unwrap();
    assert!(book.reload(&kept).realized);
}

// --------------------------------------------------------------------------------------------- InstallmentTransactionsTest

#[test]
fn each_installment_is_a_pair_of_legs_that_counts_in_its_own_month() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3)));
    assert_eq!(purchase.installments, 3);
    let expected = [
        "1 -100.00 2026-11-10",
        "1 100.00 2026-11-10",
        "2 -100.00 2026-12-10",
        "2 100.00 2026-12-10",
        "3 -100.00 2027-01-10",
        "3 100.00 2027-01-10",
    ];
    assert_eq!(legs(&purchase), expected);
    let read = book.reload(&purchase);
    assert_eq!(legs(&read), expected);
    assert_eq!(read.date(), bought_on());
    assert_eq!(book.entries.installments().unwrap(), [purchase]);
}

#[test]
fn the_cents_left_over_go_in_the_first_installment() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought("Mercado", bought_on(), 10_000, Some(InstallmentPlan::of(3)));
    assert_eq!(
        legs(&purchase),
        [
            "1 -33.34 2026-11-10",
            "1 33.34 2026-11-10",
            "2 -33.33 2026-12-10",
            "2 33.33 2026-12-10",
            "3 -33.33 2027-01-10",
            "3 33.33 2027-01-10"
        ]
    );
}

#[test]
fn seen_first_at_installment_k_only_the_installments_from_k_on_are_kept() {
    let book = Book::over(database_or_skip!());
    let posted = installments::posted_on(day(2026, 11, 8), 3);
    let purchase = book.bought(
        "AMAZON MARKETPLACE 03/10",
        posted,
        96_000,
        Some(InstallmentPlan {
            total: 10,
            first: 3,
        }),
    );
    let read = book.reload(&purchase);
    assert_eq!(read.date(), day(2026, 9, 8));
    assert_eq!(read.splits.len(), 16);
    assert_eq!(legs(&read).first().unwrap(), "3 -120.00 2026-11-08");
    assert_eq!(legs(&read).last().unwrap(), "10 120.00 2027-06-08");
}

#[test]
fn a_month_closed_locks_the_whole_purchase_but_an_installment_still_open_may_be_sent_again() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3)));
    book.ledger.close(month(2026, 11)).unwrap();
    let closed = ["2026", "11"];

    refused(
        book.entries
            .update(update(&purchase, "Outra", purchase.splits.clone())),
        CLOSED,
        &closed,
    );
    refused(book.entries.delete(&purchase), CLOSED, &closed);
    refused(book.installment(&purchase, 1, 9_000), CLOSED, &closed);
    refused(
        book.entries
            .create(book.spec("Nova", bought_on(), 30_000, Some(InstallmentPlan::of(3)))),
        CLOSED,
        &closed,
    );

    let sent = book.installment(&purchase, 2, 9_000).unwrap();
    let expected = [
        "1 -100.00 2026-11-10",
        "1 100.00 2026-11-10",
        "2 -90.00 2026-12-10",
        "2 90.00 2026-12-10",
        "3 -100.00 2027-01-10",
        "3 100.00 2027-01-10",
    ];
    assert_eq!(legs(&sent), expected);
    assert_eq!(legs(&book.reload(&purchase)), expected);
}

#[test]
fn a_month_closed_still_lets_the_installments_after_it_be_rewritten() {
    let book = Book::over(database_or_skip!());
    let purchase =
        book.reload(&book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3))));
    book.ledger.close(month(2026, 11)).unwrap();
    let closed = ["2026", "11"];

    refused(
        book.entries
            .update(update(&purchase, "Amazon", amounts(&purchase, 1, 9_000))),
        CLOSED,
        &closed,
    );
    refused(
        book.entries.update(update(
            &purchase,
            "Amazon",
            due(&purchase, 1, day(2026, 12, 1)),
        )),
        CLOSED,
        &closed,
    );
    refused(
        book.entries.update(update(
            &purchase,
            "Amazon",
            due(&purchase, 2, day(2026, 11, 25)),
        )),
        CLOSED,
        &closed,
    );
    refused(
        book.entries.update(update(
            &purchase,
            "Amazon",
            pair(&book.card, &book.market, 60_000),
        )),
        CLOSED,
        &closed,
    );
    let mut planned = update(&purchase, "Amazon", amounts(&purchase, 2, 9_000));
    planned.realized = false;
    refused(book.entries.update(planned), CLOSED, &closed);

    let updated = book
        .entries
        .update(update(&purchase, "Amazon", amounts(&purchase, 2, 9_000)))
        .unwrap();
    let expected = [
        "1 -100.00 2026-11-10",
        "1 100.00 2026-11-10",
        "2 -90.00 2026-12-10",
        "2 90.00 2026-12-10",
        "3 -100.00 2027-01-10",
        "3 100.00 2027-01-10",
    ];
    assert_eq!(legs(&updated), expected);
    assert_eq!(legs(&book.reload(&purchase)), expected);
}

#[test]
fn an_update_with_the_same_amount_keeps_each_installment_and_another_amount_spreads_again() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3)));
    let sent = book.installment(&purchase, 2, 9_000).unwrap();

    let renamed = book
        .entries
        .update(update(
            &sent,
            "Amazon Prime",
            pair(&book.card, &book.market, sent.amount().minor() as i64),
        ))
        .unwrap();
    assert_eq!(renamed.description.as_deref(), Some("Amazon Prime"));
    assert_eq!(legs(&sent), legs(&renamed));

    let spread = book
        .entries
        .update(update(
            &renamed,
            "Amazon Prime",
            pair(&book.card, &book.market, 10_000),
        ))
        .unwrap();
    assert_eq!(
        legs(&spread),
        [
            "1 -33.34 2026-11-10",
            "1 33.34 2026-11-10",
            "2 -33.33 2026-12-10",
            "2 33.33 2026-12-10",
            "3 -33.33 2027-01-10",
            "3 33.33 2027-01-10"
        ]
    );
    let kept = book
        .entries
        .update(update(&spread, "Amazon Prime", spread.splits.clone()))
        .unwrap();
    assert_eq!(legs(&spread), legs(&kept));
}

#[test]
fn the_due_day_of_an_installment_may_be_changed_and_an_update_keeps_it() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3)));
    let moved = book
        .entries
        .update(update(
            &purchase,
            "Amazon",
            due(&purchase, 2, day(2026, 11, 25)),
        ))
        .unwrap();
    let expected = [
        "1 -100.00 2026-11-10",
        "1 100.00 2026-11-10",
        "2 -100.00 2026-11-25",
        "2 100.00 2026-11-25",
        "3 -100.00 2027-01-10",
        "3 100.00 2027-01-10",
    ];
    assert_eq!(legs(&moved), expected);
    assert_eq!(legs(&book.reload(&purchase)), expected);

    let renamed = book
        .entries
        .update(update(
            &moved,
            "Amazon Prime",
            pair(&book.card, &book.market, 30_000),
        ))
        .unwrap();
    assert_eq!(legs(&renamed), expected);
    let respread = book
        .entries
        .update(update(
            &renamed,
            "Amazon Prime",
            pair(&book.card, &book.market, 30_300),
        ))
        .unwrap();
    assert_eq!(legs(&respread)[2], "2 -101.00 2026-11-25");

    let again = book
        .entries
        .update(update(
            &respread,
            "Amazon",
            due(&respread, 2, day(2026, 11, 28)),
        ))
        .unwrap();
    assert_eq!(legs(&again)[2], "2 -101.00 2026-11-28");
}

#[test]
fn the_two_legs_of_an_installment_must_share_the_due_day_and_a_card_its_accounts() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3)));
    let split_days: Vec<TransactionSplit> = purchase
        .splits
        .iter()
        .map(|split| {
            if split.installment == Some(2) && split.nature == TransactionNature::Outgoing {
                split.with_due(Some(day(2026, 11, 25)))
            } else {
                split.clone()
            }
        })
        .collect();
    refused(
        book.entries.update(update(&purchase, "Amazon", split_days)),
        SPLITS,
        &[],
    );

    let into_feira = |only: Option<i32>| -> Vec<TransactionSplit> {
        purchase
            .splits
            .iter()
            .map(|split| {
                if split.nature == TransactionNature::Incoming
                    && only.is_none_or(|n| split.installment == Some(n))
                {
                    TransactionSplit::with(
                        split.id.clone(),
                        book.feira.clone(),
                        split.nature,
                        split.amount,
                        split.installment,
                        split.due,
                    )
                } else {
                    split.clone()
                }
            })
            .collect()
    };
    refused(
        book.entries
            .update(update(&purchase, "Amazon", into_feira(Some(2)))),
        "transaction.installments.accounts",
        &[],
    );
    let moved = book
        .entries
        .update(update(&purchase, "Amazon", into_feira(None)))
        .unwrap();
    assert!(
        moved
            .splits
            .iter()
            .filter(|split| split.nature == TransactionNature::Incoming)
            .all(|split| split.account == book.feira)
    );
}

#[test]
fn new_installments_come_after_the_last_one_by_one_and_not_on_a_card() {
    let book = Book::over(database_or_skip!());
    let mut spec = TransactionCreateSpec::new(
        "Financiamento",
        bought_on(),
        pair(&book.bank, &book.market, 30_000),
    );
    spec.installments = Some(InstallmentPlan::of(3));
    let purchase = book.entries.create(spec).unwrap();

    refused(
        book.entries
            .update(update(&purchase, "Financiamento", added(&purchase, &[5]))),
        SPLITS,
        &[],
    );
    refused(
        book.entries.update(update(
            &purchase,
            "Financiamento",
            added(&purchase, &[1000]),
        )),
        SPLITS,
        &[],
    );
    let grown = book
        .entries
        .update(update(
            &purchase,
            "Financiamento",
            added(&purchase, &[4, 5]),
        ))
        .unwrap();
    assert_eq!(grown.installments, 5);
    assert_eq!(book.reload(&grown).splits.len(), 10);

    let on_card = book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3)));
    refused(
        book.entries
            .update(update(&on_card, "Amazon", added(&on_card, &[4]))),
        SPLITS,
        &[],
    );
}

#[test]
fn a_change_of_the_whole_transaction_prevails_over_the_marks_of_the_legs() {
    let book = Book::over(database_or_skip!());
    let read =
        book.reload(&book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3))));
    let mut planned = update(&read, "Amazon", read.splits.clone());
    planned.realized = false;
    book.entries.update(planned).unwrap();
    assert!(!book.reload(&read).realized);
}

#[test]
fn a_plan_that_does_not_fit_is_refused() {
    let book = Book::over(database_or_skip!());
    let plan = |total, first| Some(InstallmentPlan { total, first });
    refused(
        book.entries
            .create(book.spec("A", bought_on(), 300, plan(1, 1))),
        "transaction.installments.range",
        &["999"],
    );
    refused(
        book.entries
            .create(book.spec("A", bought_on(), 300, plan(1000, 1))),
        "transaction.installments.range",
        &["999"],
    );
    refused(
        book.entries
            .create(book.spec("A", bought_on(), 300, plan(3, 4))),
        "transaction.installments.first",
        &["3"],
    );
    refused(
        book.entries
            .create(book.spec("A", bought_on(), 300, plan(3, 0))),
        "transaction.installments.first",
        &["3"],
    );
    refused(
        book.entries
            .create(book.spec("A", bought_on(), 2, plan(3, 1))),
        "transaction.installments.too_small",
        &["3"],
    );
    let mut three = book.spec("A", bought_on(), 3, plan(3, 1));
    three.splits = vec![
        TransactionSplit::new(
            book.card.clone(),
            TransactionNature::Outgoing,
            MonetaryAmount::cents(3),
        ),
        TransactionSplit::new(
            book.market.clone(),
            TransactionNature::Incoming,
            MonetaryAmount::cents(1),
        ),
        TransactionSplit::new(
            book.feira.clone(),
            TransactionNature::Incoming,
            MonetaryAmount::cents(2),
        ),
    ];
    refused(book.entries.create(three), SPLITS, &[]);
    let purchase = book.bought("Amazon", bought_on(), 30_000, plan(3, 1));
    refused(
        book.installment(&purchase, 4, 100),
        "transaction.installment.not_found",
        &["4"],
    );
    assert!(book.installment(&purchase, 1, 0).is_err());
    assert!(book.installment(&purchase, 1, 1_000_000_000_000).is_err());
}

// ------------------------------------------------------------------------------------------------- InstallmentRulesTest

#[test]
fn the_legs_of_a_purchase_must_cover_its_installments() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought("Amazon", bought_on(), 30_000, Some(InstallmentPlan::of(3)));
    let numbered = |pairs: &[(i64, i64, i32)]| -> Vec<TransactionSplit> {
        pairs
            .iter()
            .flat_map(|&(out, into, number)| {
                [
                    TransactionSplit::with(
                        br_commons::strings::uuid(),
                        book.card.clone(),
                        TransactionNature::Outgoing,
                        MonetaryAmount::cents(out),
                        Some(number),
                        None,
                    ),
                    TransactionSplit::with(
                        br_commons::strings::uuid(),
                        book.market.clone(),
                        TransactionNature::Incoming,
                        MonetaryAmount::cents(into),
                        Some(number),
                        None,
                    ),
                ]
            })
            .collect()
    };
    assert!(
        book.entries
            .update(update(
                &purchase,
                "Amazon",
                pair(&book.card, &book.market, 2)
            ))
            .is_err()
    );
    let mut four = pair(&book.card, &book.market, 100);
    four.extend(pair(&book.card, &book.market, 50));
    assert!(
        book.entries
            .update(update(&purchase, "Amazon", four))
            .is_err()
    );
    assert!(
        book.entries
            .update(update(&purchase, "Amazon", numbered(&[(100, 100, 1)])))
            .is_err()
    );
    assert!(
        book.entries
            .update(update(
                &purchase,
                "Amazon",
                numbered(&[(100, 200, 1), (200, 100, 2), (100, 100, 3)])
            ))
            .is_err()
    );
}

#[test]
fn a_stored_purchase_with_a_leg_paid_at_once_keeps_each_installment() {
    let book = Book::over(database_or_skip!());
    let leg = |account: &Account, nature, cents, number| {
        TransactionSplit::with(
            br_commons::strings::uuid(),
            account.clone(),
            nature,
            MonetaryAmount::cents(cents),
            number,
            None,
        )
    };
    let (out, into) = (TransactionNature::Outgoing, TransactionNature::Incoming);
    let mut old = Transaction::new(
        br_commons::strings::uuid(),
        Some("Antiga".to_owned()),
        None,
        bought_on(),
    );
    old.installments = 2;
    old.splits = vec![
        leg(&book.card, out, 100, Some(1)),
        leg(&book.market, into, 60, Some(1)),
        leg(&book.feira, into, 40, Some(1)),
        leg(&book.card, out, 100, Some(2)),
        leg(&book.market, into, 100, Some(2)),
        leg(&book.card, out, 10, None),
        leg(&book.market, into, 10, None),
    ];
    book.repository.insert(&old).unwrap();
    let stored = book.reload(&old);

    let amount = stored.amount().minor() as i64;
    let rewritten = book
        .entries
        .update(update(
            &stored,
            "Amazon",
            pair(&book.card, &book.market, amount),
        ))
        .unwrap();
    assert_eq!(rewritten.splits.len(), 4);
}

// --------------------------------------------------------------------------------------------- ReversalTransactionsTest

#[test]
fn a_reversal_mirrors_the_legs_of_its_installment_and_keeps_the_ones_sent_again() {
    let book = Book::over(database_or_skip!());
    let paid_on = day(2027, 2, 5);
    let credited = day(2027, 3, 10);
    let bought = book.bought("Assinatura", paid_on, 20_000, Some(InstallmentPlan::of(2)));
    assert_eq!(bought.reversal(), Reversal::None);

    let first = book.reverse(&bought, &[(1, credited)]);
    assert_eq!(first.reversal(), Reversal::Partial);
    assert_eq!(first.reversals().len(), 2);
    assert!(
        first
            .reversals()
            .iter()
            .all(|leg| first.effective(leg) == credited)
    );

    let both = book.reverse(&first, &[(1, credited), (2, credited)]);
    assert_eq!(both.reversal(), Reversal::Whole);
    let ids: Vec<&String> = both.reversals().iter().map(|leg| &leg.id).collect();
    assert!(first.reversals().iter().all(|leg| ids.contains(&&leg.id)));
    assert_eq!(book.reload(&bought).reversal(), Reversal::Whole);

    let moved = book.reverse(&both, &[(1, paid_on), (2, credited)]);
    assert!(
        moved
            .reversals()
            .iter()
            .any(|leg| moved.effective(leg) == paid_on)
    );
    assert_eq!(book.reverse(&moved, &[]).reversal(), Reversal::None);
    assert_eq!(book.reload(&bought).reversal(), Reversal::None);
}

#[test]
fn a_transaction_paid_at_once_is_reversed_on_a_day_of_its_own() {
    let book = Book::over(database_or_skip!());
    let paid_on = day(2027, 2, 5);
    let credited = day(2027, 3, 10);
    let paid = book.bought("Assinatura", paid_on, 20_000, None);
    book.reverse(&paid, &[(0, credited)]);

    let stored = book.reload(&paid);
    assert_eq!(stored.reversal(), Reversal::Whole);
    assert!(
        stored
            .reversals()
            .iter()
            .all(|leg| leg.installment.is_none() && stored.effective(leg) == credited)
    );
    assert!(
        stored
            .purchased()
            .iter()
            .all(|leg| stored.effective(leg) == paid_on)
    );
}

#[test]
fn an_installment_that_is_not_there_is_not_reversed_and_a_reversed_one_keeps_its_amount() {
    let book = Book::over(database_or_skip!());
    let bought = book.bought(
        "Assinatura",
        day(2027, 2, 5),
        20_000,
        Some(InstallmentPlan::of(2)),
    );
    let result = book.entries.reverse(TransactionReverseSpec {
        original: bought.clone(),
        days: BTreeMap::from([(3, day(2027, 3, 10))]),
        refunds: Vec::new(),
    });
    refused(result, "transaction.installment.not_found", &["3"]);
    assert_eq!(book.reload(&bought).reversal(), Reversal::None);

    let reversed = book.reverse(&bought, &[(1, day(2027, 3, 10))]);
    refused(
        book.installment(&reversed, 1, 5_000),
        "transaction.reversal.changed",
        &[],
    );
    refused(
        book.entries.update(update(
            &reversed,
            "Assinatura",
            amounts(&book.reload(&reversed), 1, 5_000),
        )),
        "transaction.reversal.changed",
        &[],
    );
}

#[test]
fn a_refund_of_an_item_reverses_the_purchase_in_part_and_no_installment() {
    let book = Book::over(database_or_skip!());
    let item = |account: &Account, nature, memo: &str| {
        TransactionSplit::new(account.clone(), nature, MonetaryAmount::cents(10_000))
            .with_memo(Some(memo.to_owned()))
    };
    let purchase = book
        .entries
        .create(TransactionCreateSpec::new(
            "Loja",
            day(2027, 2, 5),
            vec![
                item(&book.card, TransactionNature::Outgoing, "Shorts"),
                item(&book.market, TransactionNature::Incoming, "Shorts"),
            ],
        ))
        .unwrap();
    let refunded = book
        .entries
        .reverse(TransactionReverseSpec {
            original: purchase.clone(),
            days: BTreeMap::new(),
            refunds: vec![crate::app::ItemRefund {
                item: "Shorts".to_owned(),
                amount: MonetaryAmount::cents(2_500),
                day: day(2027, 2, 20),
            }],
        })
        .unwrap();
    let stored = book.reload(&refunded);
    assert_eq!(stored.reversal(), Reversal::Partial);
    assert_eq!(stored.refunds().len(), 2);
    assert!(stored.reversed_installments().is_empty());
    assert_eq!(stored.amount(), MonetaryAmount::cents(10_000));
    refused(
        book.entries.reverse(TransactionReverseSpec {
            original: purchase.clone(),
            days: BTreeMap::new(),
            refunds: vec![crate::app::ItemRefund {
                item: "Meias".to_owned(),
                amount: MonetaryAmount::cents(100),
                day: day(2027, 2, 20),
            }],
        }),
        "transaction.refund.item",
        &["Meias"],
    );

    let whole = book.reverse(&stored, &[(0, day(2027, 2, 20))]);
    assert_eq!(whole.reversal(), Reversal::Whole);
}

// ---------------------------------------------------------------------------------------------- repositório e conta inativa

#[test]
fn each_leg_keeps_its_own_realized_until_the_transaction_changes_it() {
    let book = Book::over(database_or_skip!());
    let mut planned = Transaction::new(
        br_commons::strings::uuid(),
        Some("Mercado".to_owned()),
        None,
        bought_on(),
    );
    planned.splits = pair(&book.bank, &book.market, 100);
    planned.splits[1] = planned.splits[1].with_realized(Some(false));
    book.repository.insert(&planned).unwrap();
    let read = book.reload(&planned);
    assert!(!read.realized, "a leg only planned makes it planned");

    let flags = |transaction: &Transaction| -> Vec<i64> {
        book.database
            .query(
                "select flg_realized from transaction_split where cod_transaction = $1 order by num_split",
                &[transaction.id.as_str().into()],
            )
            .unwrap()
            .iter()
            .map(|row| super::number(row, "flg_realized").map(i64::from).unwrap())
            .collect()
    };
    let mut same = read.clone();
    same.splits = read
        .splits
        .iter()
        .map(|split| split.with_realized(None))
        .collect();
    book.repository.update(&same).unwrap();
    assert_eq!(
        flags(&read),
        [1, 0],
        "planned as read: each leg keeps its own"
    );
    same.realized = true;
    book.repository.update(&same).unwrap();
    assert_eq!(flags(&read), [1, 1]);
}

#[test]
fn a_frozen_account_takes_no_new_entry_but_one_that_moves_it_still_changes() {
    let book = Book::over(database_or_skip!());
    let stored = book.bought("Jogo", bought_on(), 5_000, None);
    book.ledger.inactivate(&book.market, true).unwrap();

    refused(
        book.entries.create(TransactionCreateSpec::new(
            "Outro",
            bought_on(),
            pair(&book.bank, &book.market, 10),
        )),
        "transaction.account.inactive",
        &["Supermercado"],
    );
    book.entries
        .update(update(
            &stored,
            "Jogo caro",
            pair(&book.card, &book.market, 6_000),
        ))
        .unwrap();
    book.entries.delete(&stored).unwrap();
}

#[test]
fn a_leg_moved_by_the_same_id_keeps_when_it_was_first_written() {
    let book = Book::over(database_or_skip!());
    let leg = |account: &Account, nature| {
        TransactionSplit::with(
            br_commons::strings::uuid(),
            account.clone(),
            nature,
            MonetaryAmount::cents(100),
            Some(1),
            None,
        )
    };
    let out = leg(&book.card, TransactionNature::Outgoing);
    let into = leg(&book.market, TransactionNature::Incoming);
    let mut purchase = Transaction::new(
        br_commons::strings::uuid(),
        Some("Loja".to_owned()),
        None,
        day(2026, 3, 5),
    );
    purchase.installments = 3;
    purchase.splits = vec![out.clone(), into.clone()];
    book.repository.insert(&purchase).unwrap();

    purchase.splits = vec![
        TransactionSplit::with(
            out.id.clone(),
            book.card.clone(),
            out.nature,
            out.amount,
            Some(2),
            None,
        ),
        TransactionSplit::with(
            into.id.clone(),
            book.market.clone(),
            into.nature,
            into.amount,
            Some(2),
            None,
        ),
    ];
    book.repository.update(&purchase).unwrap();
    let numbers: Vec<Option<i32>> = book
        .reload(&purchase)
        .splits
        .iter()
        .map(|split| split.installment)
        .collect();
    assert_eq!(numbers, [Some(2), Some(2)]);
}

// ------------------------------------------------------------------------------------------ JDBCLedgerReadsTest, opening

impl Book {
    fn moved(
        &self,
        on: Date,
        from: &Account,
        to: &Account,
        cents: i64,
        realized: bool,
    ) -> Transaction {
        let mut spec = TransactionCreateSpec::new("Movimento", on, pair(from, to, cents));
        spec.realized = realized;
        self.entries.create(spec).unwrap()
    }
}

#[test]
fn touching_in_a_period_keeps_only_the_transactions_posted_in_it_both_ends_included() {
    let book = Book::over(database_or_skip!());
    book.moved(day(2026, 2, 28), &book.bank, &book.market, 100, true);
    let first = book.moved(day(2026, 3, 1), &book.bank, &book.market, 200, true);
    let last = book.moved(day(2026, 3, 31), &book.bank, &book.market, 300, true);
    book.moved(day(2026, 4, 1), &book.bank, &book.market, 400, true);

    let march = book
        .repository
        .touching(
            std::slice::from_ref(&book.market),
            day(2026, 3, 1),
            day(2026, 3, 31),
        )
        .unwrap();

    let ids: Vec<&str> = march.iter().map(|found| found.id.as_str()).collect();
    assert_eq!(ids, [last.id.as_str(), first.id.as_str()]);
    assert_eq!(march[0].splits.len(), 2);
    assert!(
        book.repository
            .touching(&[], day(2026, 3, 1), day(2026, 3, 31))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_installment_comes_only_with_the_legs_of_the_period() {
    let book = Book::over(database_or_skip!());
    let purchase = book.bought(
        "Assinatura",
        bought_on(),
        30_000,
        Some(InstallmentPlan::of(3)),
    );
    let next = bought_on().year_month().plus_months(1);
    let found = book
        .repository
        .touching(
            std::slice::from_ref(&book.card),
            next.first_day(),
            next.last_day(),
        )
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, purchase.id);
    assert!(
        found[0]
            .splits
            .iter()
            .all(|split| split.installment == Some(2))
    );
}

#[test]
fn the_opening_sums_the_realized_and_the_planned_apart_in_one_read() {
    let book = Book::over(database_or_skip!());
    book.moved(day(2032, 1, 5), &book.bank, &book.market, 100, true);
    book.moved(day(2032, 1, 6), &book.bank, &book.market, 30, true);
    book.moved(day(2032, 1, 7), &book.bank, &book.market, 50, false);
    book.moved(day(2032, 2, 1), &book.bank, &book.market, 999, true);

    let accounts = [book.bank.clone(), book.market.clone(), book.feira.clone()];
    let opening = book.repository.opening(&accounts, day(2032, 2, 1)).unwrap();

    let cents = |pairs: &[(&Account, i64)]| {
        pairs
            .iter()
            .map(|(account, cents)| ((*account).clone(), MonetaryAmount::cents(*cents)))
            .collect::<std::collections::HashMap<_, _>>()
    };
    assert_eq!(
        opening.realized,
        cents(&[(&book.bank, -130), (&book.market, 130)])
    );
    assert_eq!(
        opening.planned,
        cents(&[(&book.bank, -50), (&book.market, 50)])
    );
    assert_eq!(
        book.repository.opening(&[], day(2032, 2, 1)).unwrap(),
        Default::default()
    );
}
