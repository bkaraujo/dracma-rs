//! A montagem da aplicação: o banco aberto e verificado, os repositórios e casos de uso de cada contexto, e o servidor
//! web com as rotas da API.

use crate::api::{LayoutApi, SameOrigin, SettingsApi};
use crate::config::Database;
use br_commons::persistence::sql::DataSource;
use br_commons::web::filter::RequestLoggingFilter;
use br_commons::web::{WebResource, WebServer};
use dracma_accounting::app::{LedgerUseCase, SettingsUseCase, Transactions};
use dracma_accounting::domain::AccountTypeRepository;
use dracma_accounting::infra::{
    SqlAccountTypeRepository, SqlLedgerRepository, SqlSettingsRepository, SqlTransactions,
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
    /// O fechamento do livro.
    pub ledger: LedgerUseCase,
    /// As configurações da interface.
    pub settings: SettingsUseCase,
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
        let account_types =
            SqlAccountTypeRepository::load(&database).map_err(|error| error.render_default())?;
        let ledger = LedgerUseCase::new(
            Arc::new(SqlLedgerRepository::new(database.clone())),
            Arc::clone(&transactions),
        );
        let settings = SettingsUseCase::new(
            Arc::new(SqlSettingsRepository::new(database.clone())),
            Arc::clone(&transactions),
        );
        Ok(Self {
            transactions,
            account_types: Arc::new(account_types),
            ledger,
            settings,
        })
    }

    /// Os recursos web, na ordem de registro.
    pub fn resources(&self) -> Vec<Box<dyn WebResource>> {
        vec![
            Box::new(LayoutApi::new(self.ledger.clone())),
            Box::new(SettingsApi::new(self.settings.clone())),
        ]
    }

    /// O servidor na `port`, só do loopback e guardado por [`SameOrigin`] (o site não tem login), com as rotas
    /// registradas e ainda parado.
    pub fn server(&self, port: u16) -> WebServer {
        let server = WebServer::builder(port)
            .address(IpAddr::V4(Ipv4Addr::LOCALHOST))
            .filter(RequestLoggingFilter::default())
            .filter(SameOrigin)
            .build();
        let resources = self.resources();
        let borrowed: Vec<&dyn WebResource> = resources.iter().map(AsRef::as_ref).collect();
        server.register(&borrowed);
        server
    }
}
