//! A montagem da aplicação: o banco aberto e verificado, os repositórios e casos de uso de cada contexto, e o servidor
//! web com as rotas da API.

use crate::api::entry::projects::{Entries, ProjectEntries};
use crate::api::{
    AccountApi, BudgetApi, EntryApi, EntryImportConfirmation, ImportApi, InstallmentsApi,
    LayoutApi, ProjectApi, ReportApi, RuleApi, SameOrigin, SettingsApi, StatementApi,
};
use crate::config::Database;
use br_commons::persistence::sql::DataSource;
use br_commons::protocol::http::Limits;
use br_commons::web::filter::RequestLoggingFilter;
use br_commons::web::{WebResource, WebServer};
use dracma_accounting::app::{
    AccountUseCase, LedgerAccountRules, LedgerTransactionRules, LedgerUseCase, NetWorthUseCase,
    ReportUseCase, SettingsUseCase, StatementUseCase, TransactionUseCase, Transactions,
};
use dracma_accounting::domain::{
    AccountRepository, AccountTypeRepository, LedgerRepository, TransactionRepository,
};
use dracma_accounting::infra::{
    SqlAccountRepository, SqlAccountTypeRepository, SqlLedgerRepository, SqlReportRepository,
    SqlSettingsRepository, SqlTransactionRepository, SqlTransactions,
};
use dracma_budget::app::{BudgetAccountRebased, BudgetUseCase};
use dracma_budget::domain::BudgetRepository;
use dracma_budget::infra::{SqlBudgetRepository, SqlRealizedRepository};
use dracma_ingest::app::{CategoryRuleUseCase, ImportUseCase};
use dracma_ingest::infra::{
    FileDocumentReader, MemoryImportBatchRepository, SqlCategoryRuleRepository,
    SqlImportLedgerRepository,
};
use dracma_project::app::{ProjectGroupUseCase, ProjectReportUseCase, ProjectUseCase};
use dracma_project::infra::{
    SqlProjectGroupRepository, SqlProjectItemRepository, SqlProjectRepository,
    SqlProjectUsageRepository,
};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

/// Os casos de uso e repositórios sobre um banco.
pub struct Dracma {
    /// As transações de banco, que os casos de uso de escrita dos próximos contextos recebem.
    #[expect(
        dead_code,
        reason = "lido pelos casos de uso de contas (DRC-22) em diante"
    )]
    pub transactions: Arc<dyn Transactions>,
    /// Os tipos de conta, lidos uma vez.
    #[expect(
        dead_code,
        reason = "lido pelos casos de uso de contas (DRC-22) em diante"
    )]
    pub account_types: Arc<dyn AccountTypeRepository>,
    /// O fechamento do livro e a inativação das contas.
    pub ledger: LedgerUseCase,
    /// As configurações da interface.
    pub settings: SettingsUseCase,
    /// O plano de contas; o seu repositório ([`AccountUseCase::repository`]) serve aos outros contextos.
    pub accounts: AccountUseCase,
    /// O orçamento do ano.
    pub budgets: BudgetUseCase,
    /// Os projetos e os seus itens.
    pub projects: ProjectUseCase,
    /// Os grupos de projetos.
    pub project_groups: ProjectGroupUseCase,
    /// O que os projetos usaram.
    pub project_reports: ProjectReportUseCase,
    /// Os lançamentos e o seu vínculo com os projetos.
    pub entries: Entries,
    /// O extrato das contas.
    pub statements: StatementUseCase,
    /// O relatório de evolução de receitas e despesas.
    pub reports: ReportUseCase,
    /// O relatório de patrimônio.
    pub net_worths: NetWorthUseCase,
    /// As regras de categoria da importação.
    pub rules: CategoryRuleUseCase,
    /// A importação de extratos.
    pub imports: ImportUseCase,
    /// A confirmação de um lote, sobre os lançamentos.
    pub import_confirmation: EntryImportConfirmation,
}

impl Dracma {
    /// Abre o banco de `database`, confere o esquema e monta os contextos.
    ///
    /// # Errors
    /// Banco inacessível, esquema recusado ou falha ao ler os tipos de conta.
    pub fn open(database: &Database) -> Result<Self, String> {
        let opened = DataSource::new(database.connection.clone(), database.pool.clone())
            .map_err(|error| error.to_string())?;
        let built = crate::schema::verify(&opened).and_then(|()| Self::over(opened.clone()));
        if built.is_err() {
            opened.close();
        }
        built
    }

    /// Monta os contextos sobre um banco já verificado.
    ///
    /// # Errors
    /// Falha ao ler os tipos de conta.
    pub fn over(database: DataSource) -> Result<Self, String> {
        let transactions: Arc<dyn Transactions> = Arc::new(SqlTransactions::new(database.clone()));
        let account_types: Arc<dyn AccountTypeRepository> = Arc::new(
            SqlAccountTypeRepository::load(&database).map_err(|error| error.render_default())?,
        );
        let ledger_repository: Arc<dyn LedgerRepository> =
            Arc::new(SqlLedgerRepository::new(database.clone()));
        let account_repository: Arc<dyn AccountRepository> = Arc::new(SqlAccountRepository::new(
            database.clone(),
            Arc::clone(&account_types),
        ));
        let entries: Arc<dyn TransactionRepository> = Arc::new(SqlTransactionRepository::new(
            database.clone(),
            Arc::clone(&account_repository),
        ));
        let ledger = LedgerUseCase::new(
            Arc::clone(&ledger_repository),
            Arc::clone(&account_repository),
            Arc::clone(&entries),
            Arc::clone(&transactions),
        );
        let (projects, project_groups, project_reports) = Self::projects(
            &database,
            &account_repository,
            &ledger_repository,
            &transactions,
        );
        let budget_repository: Arc<dyn BudgetRepository> =
            Arc::new(SqlBudgetRepository::new(database.clone()));
        let budgets = BudgetUseCase::new(
            Arc::clone(&budget_repository),
            Arc::clone(&account_repository),
            Arc::new(SqlRealizedRepository::new(database.clone())),
            Arc::clone(&transactions),
        );
        let linked = Entries::new(
            TransactionUseCase::new(
                Arc::clone(&entries),
                Arc::clone(&account_repository),
                Arc::clone(&transactions),
                Arc::new(LedgerTransactionRules::new(
                    Arc::clone(&ledger_repository),
                    Arc::clone(&account_repository),
                )),
            ),
            Arc::new(ProjectEntries::new(projects.clone())),
            Arc::clone(&transactions),
        );
        let statements =
            StatementUseCase::new(Arc::clone(&account_repository), Arc::clone(&entries));
        let report_sums = Arc::new(SqlReportRepository::new(database.clone()));
        let reports = ReportUseCase::new(
            Arc::clone(&account_repository),
            report_sums.clone(),
            Arc::clone(&entries),
        );
        let net_worths = NetWorthUseCase::new(
            Arc::clone(&account_repository),
            report_sums,
            Arc::clone(&entries),
        );
        let (rules, imports) = Self::ingest(
            &database,
            &account_repository,
            &ledger_repository,
            &transactions,
        );
        let import_confirmation = EntryImportConfirmation::new(
            imports.clone(),
            linked.clone(),
            rules.clone(),
            Arc::clone(&transactions),
        );
        // o orçamento segue a exclusão de contas
        let accounts = AccountUseCase::new(
            account_repository,
            Arc::clone(&account_types),
            Arc::clone(&entries),
            Arc::new(BudgetAccountRebased::new(budget_repository)),
            Arc::clone(&transactions),
            Arc::new(LedgerAccountRules::new(ledger_repository, entries)),
        );
        let settings = SettingsUseCase::new(
            Arc::new(SqlSettingsRepository::new(database.clone())),
            Arc::clone(&transactions),
        );
        Ok(Self {
            transactions,
            account_types,
            ledger,
            settings,
            accounts,
            budgets,
            projects,
            project_groups,
            project_reports,
            entries: linked,
            statements,
            reports,
            net_worths,
            rules,
            imports,
            import_confirmation,
        })
    }

    /// O contexto da importação: as regras e a leitura dos lotes, que ficam em memória.
    fn ingest(
        database: &DataSource,
        accounts: &Arc<dyn AccountRepository>,
        ledger: &Arc<dyn LedgerRepository>,
        transactions: &Arc<dyn Transactions>,
    ) -> (CategoryRuleUseCase, ImportUseCase) {
        let rules = Arc::new(SqlCategoryRuleRepository::new(
            database.clone(),
            Arc::clone(accounts),
        ));
        (
            CategoryRuleUseCase::new(
                rules.clone(),
                Arc::clone(accounts),
                Arc::clone(transactions),
            ),
            ImportUseCase::new(
                Arc::new(FileDocumentReader),
                Arc::new(MemoryImportBatchRepository::default()),
                rules,
                Arc::clone(accounts),
                Arc::new(SqlImportLedgerRepository::new(
                    database.clone(),
                    Arc::clone(accounts),
                )),
                Arc::clone(ledger),
            ),
        )
    }

    /// O contexto dos projetos: as contas de despesa vêm do plano.
    fn projects(
        database: &DataSource,
        accounts: &Arc<dyn AccountRepository>,
        ledger: &Arc<dyn LedgerRepository>,
        transactions: &Arc<dyn Transactions>,
    ) -> (ProjectUseCase, ProjectGroupUseCase, ProjectReportUseCase) {
        let projects = Arc::new(SqlProjectRepository::new(database.clone()));
        let items = Arc::new(SqlProjectItemRepository::new(
            database.clone(),
            Arc::clone(accounts),
        ));
        let groups = Arc::new(SqlProjectGroupRepository::new(database.clone()));
        (
            ProjectUseCase::new(
                projects.clone(),
                items.clone(),
                Arc::clone(accounts),
                Arc::clone(ledger),
                Arc::clone(transactions),
            ),
            ProjectGroupUseCase::new(groups.clone(), projects.clone(), Arc::clone(transactions)),
            ProjectReportUseCase::new(
                items,
                Arc::new(SqlProjectUsageRepository::new(database.clone())),
                projects,
                groups,
                Arc::clone(accounts),
            ),
        )
    }

    /// Os recursos web, na ordem de registro.
    pub fn resources(&self) -> Vec<Box<dyn WebResource>> {
        vec![
            Box::new(LayoutApi::new(self.ledger.clone())),
            Box::new(SettingsApi::new(self.settings.clone())),
            Box::new(AccountApi::new(self.accounts.clone(), self.ledger.clone())),
            Box::new(BudgetApi::new(self.accounts.clone(), self.budgets.clone())),
            Box::new(ProjectApi::new(
                self.projects.clone(),
                self.project_groups.clone(),
                self.project_reports.clone(),
            )),
            Box::new(EntryApi::new(
                self.accounts.clone(),
                self.entries.clone(),
                self.ledger.clone(),
            )),
            Box::new(InstallmentsApi::new(
                self.entries.transactions.clone(),
                self.accounts.clone(),
                self.ledger.clone(),
                std::sync::Arc::clone(&self.entries.projects),
            )),
            Box::new(StatementApi::new(
                self.accounts.clone(),
                self.statements.clone(),
                self.ledger.clone(),
                std::sync::Arc::clone(&self.entries.projects),
            )),
            Box::new(ReportApi::new(
                self.accounts.clone(),
                self.reports.clone(),
                self.net_worths.clone(),
                self.ledger.clone(),
                Arc::clone(&self.entries.projects),
            )),
            Box::new(RuleApi::new(self.rules.clone(), self.accounts.clone())),
            Box::new(ImportApi::new(
                self.imports.clone(),
                self.rules.clone(),
                self.accounts.clone(),
                self.projects.clone(),
                Arc::new(self.import_confirmation.clone()),
            )),
        ]
    }

    /// O servidor na `port`, só do loopback e guardado por [`SameOrigin`] (o site não tem login), com as rotas
    /// registradas e ainda parado.
    pub fn server(&self, port: u16) -> WebServer {
        let server = WebServer::builder(port)
            .address(IpAddr::V4(Ipv4Addr::LOCALHOST))
            .filter(RequestLoggingFilter::default())
            .filter(SameOrigin)
            .multipart(upload_limits())
            .build();
        let resources = self.resources();
        let borrowed: Vec<&dyn WebResource> = resources.iter().map(AsRef::as_ref).collect();
        server.register(&borrowed);
        server
    }
}

/// O tamanho que um arquivo enviado pode ter.
pub const UPLOAD_MAX: u64 = 16 * 1024 * 1024;

/// Os limites do multipart: os arquivos enviados vão para uma pasta temporária e saem no fim da requisição.
pub fn upload_limits() -> Limits {
    let upload_dir = std::env::temp_dir().join("dracma-upload");
    if let Err(cause) = std::fs::create_dir_all(&upload_dir) {
        br_commons::warn!(
            "Could not create the upload folder {}: {cause}",
            upload_dir.display()
        );
    }
    Limits {
        upload_dir,
        max_file_size: UPLOAD_MAX,
        max_request_size: UPLOAD_MAX + 1024 * 1024,
    }
}
