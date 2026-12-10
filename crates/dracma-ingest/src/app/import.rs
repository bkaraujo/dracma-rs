//! A importação de um extrato ou fatura (`ImportUseCase`): o arquivo lido num lote, cada linha revista, nada gravado.
//! Uma linha é repetida quando a conta já tem tantas linhas do seu dia, valor e nome, ou, um crédito, tantas pernas que
//! estornaram uma compra no seu dia, do seu valor; de um mês fechado; ou nova. A categoria vem da regra do nome, senão do
//! histórico do nome, senão de ninguém. Um crédito novo traz também o que pode estornar das compras pagas pela conta.

use super::history::{ImportHistory, effect, value};
use super::rule::rule_of;
use super::targets::{ImportTargets, MONTHS, months_before};
use crate::domain::{
    CategoryRuleRepository, DocumentReader, ImportBatchRepository, ImportLedgerRepository,
    ImportReview, IngestResult, LineStatus, ParsedDocument, PastLeg, ProposalSource, ReviewLine,
    name_key, uuid,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::{Account, AccountRepository, LedgerRepository};
use std::collections::HashMap;
use std::sync::Arc;

/// A recusa de um lote nunca lido ou já esquecido.
pub const BATCH_GONE_KEY: &str = "import.batch.gone";
/// A recusa de uma conta para onde um documento não pode ir.
pub const ACCOUNT_KEY: &str = "import.account.invalid";

/// Uma linha como os repetidos são contados: o dia, o valor na conta e o nome.
type Seen = (Date, MonetaryAmount, String);

/// A importação.
#[derive(Clone)]
pub struct ImportUseCase {
    reader: Arc<dyn DocumentReader>,
    batches: Arc<dyn ImportBatchRepository>,
    rules: Arc<dyn CategoryRuleRepository>,
    accounts: Arc<dyn AccountRepository>,
    transactions: Arc<dyn ImportLedgerRepository>,
    ledger: Arc<dyn LedgerRepository>,
}

impl ImportUseCase {
    /// Sobre o leitor, os lotes e os repositórios.
    pub fn new(
        reader: Arc<dyn DocumentReader>,
        batches: Arc<dyn ImportBatchRepository>,
        rules: Arc<dyn CategoryRuleRepository>,
        accounts: Arc<dyn AccountRepository>,
        transactions: Arc<dyn ImportLedgerRepository>,
        ledger: Arc<dyn LedgerRepository>,
    ) -> Self {
        Self {
            reader,
            batches,
            rules,
            accounts,
            transactions,
            ledger,
        }
    }

    /// Lê o arquivo num lote novo, revisto para a conta de que o documento mais provavelmente é. A senha é apagada.
    ///
    /// # Errors
    /// As recusas do leitor; `Validation` ([`ACCOUNT_KEY`]) sem conta para onde ir; falha de infraestrutura.
    pub fn read(
        &self,
        content: &[u8],
        password: Option<&mut [char]>,
    ) -> IngestResult<ImportReview> {
        let document = self.reader.read(content, password)?;
        let offered = self.accounts()?;
        let issuer = document.issuer.name();
        let likely = offered
            .iter()
            .find(|account| name_key(&account.name).contains(issuer))
            .or_else(|| offered.first())
            .cloned()
            .ok_or_else(|| BusinessError::validation(ACCOUNT_KEY, args![]))?;
        self.keep(br_commons::strings::uuid(), document, likely)
    }

    /// O lote `batch` (um id), como revisto por último.
    ///
    /// # Errors
    /// `NotFound` ([`BATCH_GONE_KEY`]) para um lote que não existe ou não é id.
    pub fn review(&self, batch: &str) -> IngestResult<ImportReview> {
        uuid(batch)
            .and_then(|batch| self.batches.find(&batch))
            .ok_or_else(|| BusinessError::not_found(BATCH_GONE_KEY, args![]))
    }

    /// O lote revisto de novo para outra conta.
    ///
    /// # Errors
    /// `Validation` ([`ACCOUNT_KEY`]) para uma conta que não pode; as recusas de [`Self::review`].
    pub fn review_for(&self, batch: &str, account: &Account) -> IngestResult<ImportReview> {
        if !self.accounts()?.contains(account) {
            return Err(BusinessError::validation(ACCOUNT_KEY, args![]));
        }
        let kept = self.review(batch)?;
        self.keep(kept.batch, kept.document, account.clone())
    }

    /// As contas para onde um documento pode ir: as de um tipo com extrato, não congeladas, na ordem do plano.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn accounts(&self) -> IngestResult<Vec<Account>> {
        Ok(self
            .accounts
            .chart()?
            .into_iter()
            .filter(|account| account.kind.allow_statement && !account.frozen())
            .collect())
    }

    fn keep(
        &self,
        batch: String,
        document: ParsedDocument,
        account: Account,
    ) -> IngestResult<ImportReview> {
        let history = ImportHistory::new(&account, &self.transactions.all()?);
        let mut existing: HashMap<Seen, i64> = HashMap::new();
        for transaction in self
            .transactions
            .touching(&account, document.from, document.to)?
        {
            *existing
                .entry((
                    transaction.date,
                    value(&account, &transaction),
                    transaction.name.clone(),
                ))
                .or_default() += 1;
        }
        let purchases = self.transactions.touching(
            &account,
            months_before(document.from, MONTHS),
            document.to,
        )?;
        let targets = ImportTargets::new(&account, &purchases);
        let mut given: HashMap<Seen, i64> = HashMap::new();
        for leg in purchases
            .iter()
            .flat_map(|purchase| &purchase.legs)
            .filter(|leg| leg.reversal && leg.account.within(&account))
        {
            *given.entry(given_seen(&account, leg)).or_default() += 1;
        }
        let closed = self.ledger.closed_period()?;
        let rules = self.rules.list()?;
        let taken = |counts: &mut HashMap<Seen, i64>, key: Seen| {
            let count = counts.entry(key).or_default();
            *count -= 1;
            *count >= 0
        };
        let lines = document
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let status = if closed.is_some_and(|closed| line.date.year_month() <= closed) {
                    LineStatus::Closed
                } else if taken(&mut existing, (line.date, line.amount, line.name.clone()))
                    // um crédito importado como estorno é uma perna da compra, do seu dia e valor
                    || taken(&mut given, (line.date, line.amount, String::new()))
                {
                    LineStatus::Duplicate
                } else {
                    LineStatus::New
                };
                let key = name_key(&line.name);
                let rule = rule_of(&rules, &line.name);
                let from_history = history.category(&key);
                let source = if rule.is_some() {
                    ProposalSource::Rule
                } else if from_history.is_some() {
                    ProposalSource::History
                } else {
                    ProposalSource::None
                };
                ReviewLine {
                    index,
                    line: line.clone(),
                    status,
                    category: rule.map(|rule| rule.category.clone()).or(from_history),
                    source,
                    descriptions: history.descriptions(&key),
                    history: history.names(&key),
                    targets: if status == LineStatus::New {
                        targets.of(line)
                    } else {
                        Vec::new()
                    },
                }
            })
            .collect();
        let review = ImportReview {
            batch,
            document,
            account,
            lines,
        };
        self.batches.keep(&review);
        Ok(review)
    }
}

/// O que uma perna que estorna uma compra moveu na conta, no dia em que foi creditada, sem nome.
fn given_seen(account: &Account, leg: &PastLeg) -> Seen {
    (leg.effective, effect(account, leg.net()), String::new())
}
