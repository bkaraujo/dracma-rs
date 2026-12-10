//! A configuração (`application.yaml`): banco e porta web em `dracma.server`, níveis de log em `dracma.logger`.
//!
//! O arquivo vem de `--config <arquivo>`, senão de [`ENVIRONMENT`], senão [`DEFAULT_FILE`]. A senha do banco vem de
//! [`PASSWORD`] do ambiente, senão do [`DOTENV`], senão de `dracma.server.database.password`. A URL do banco é a do JDBC
//! (`jdbc:postgresql://host:porta/banco?currentSchema=esquema`), para o mesmo arquivo servir às duas aplicações.

use br_commons::locale::i18n;
use br_commons::logger::LogLevel;
use br_commons::persistence::sql::{Config, PoolConfig};
use br_commons::serializer::{Node, Serializer};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// A variável de ambiente com o caminho do arquivo.
pub const ENVIRONMENT: &str = "DRACMA_CONFIG";
/// O arquivo quando nada o indica.
pub const DEFAULT_FILE: &str = "application.yaml";
/// A variável, do ambiente ou do [`DOTENV`], com a senha do banco.
pub const PASSWORD: &str = "DRACMA_DB_PASSWORD";
/// O arquivo de variáveis lido quando o ambiente não traz a senha.
pub const DOTENV: &str = ".env";
/// A chave de [`Configuration::log_levels`] do nível global.
pub const GLOBAL_LEVEL: &str = "";

const LOGGER: &str = "dracma.logger";

/// O arquivo de configuração lido.
pub struct Configuration {
    document: Arc<dyn Serializer>,
    path: PathBuf,
}

/// Onde e como abrir o banco.
#[derive(Debug, Clone)]
pub struct Database {
    /// A conexão (com o `search_path` do `currentSchema`, quando há).
    pub connection: Config,
    /// O pool.
    pub pool: PoolConfig,
    /// O esquema de `currentSchema`; `None`, o padrão do usuário.
    pub schema: Option<String>,
}

impl Configuration {
    /// O arquivo de `property` (`--config`), senão de `environment`, senão [`DEFAULT_FILE`]; em branco conta como
    /// ausente.
    pub fn path(property: Option<&str>, environment: Option<&str>) -> PathBuf {
        [property, environment]
            .into_iter()
            .flatten()
            .map(str::trim)
            .find(|value| !value.is_empty())
            .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from)
    }

    /// Lê `path`.
    ///
    /// # Errors
    /// Arquivo ausente ou ilegível, YAML inválido ou sem `dracma.server.database.url`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let shown = absolute(path);
        if !path.is_file() {
            return Err(i18n::of("config.not_found", &[shown.as_str().into()]));
        }
        let text = std::fs::read_to_string(path).map_err(|error| format!("{shown}: {error}"))?;
        let document: Arc<dyn Serializer> = br_commons::lang::yaml::from_text(&text)
            .map_err(|error| format!("{shown}: {error}"))?;
        let configuration = Self {
            document,
            path: path.to_path_buf(),
        };
        if configuration.text("dracma.server.database.url").is_none() {
            return Err(i18n::of(
                "config.missing_key",
                &["dracma.server.database.url".into(), shown.as_str().into()],
            ));
        }
        Ok(configuration)
    }

    /// O arquivo lido.
    pub fn file(&self) -> &Path {
        &self.path
    }

    /// O banco, com a senha de [`Configuration::password`].
    ///
    /// # Errors
    /// URL que não é de PostgreSQL ou número inválido no pool.
    pub fn database(&self) -> Result<Database, String> {
        let password = self.password(std::env::var(PASSWORD).ok().as_deref(), Path::new(DOTENV));
        self.database_with(&password)
    }

    fn database_with(&self, password: &str) -> Result<Database, String> {
        let url = self.text("dracma.server.database.url").unwrap_or_default();
        let parsed = JdbcUrl::parse(&url)?;
        let user = self
            .text("dracma.server.database.username")
            .unwrap_or_default();
        let mut connection =
            Config::new(&parsed.host, parsed.port, &user, password, &parsed.database);
        if let Some(schema) = &parsed.schema {
            connection = connection.with_parameter("search_path", &quote(schema));
        }
        let name = self
            .text("dracma.server.database.name")
            .unwrap_or_else(|| "dracma".to_owned());
        let mut pool = PoolConfig::new(
            &name,
            self.number("dracma.server.database.pool.min")?.unwrap_or(1),
            self.number("dracma.server.database.pool.max")?
                .unwrap_or(10),
        );
        if let Some(millis) = self.number("dracma.server.database.pool.connection-timeout")? {
            pool.connection_timeout = Duration::from_millis(millis as u64);
        }
        pool.idle_timeout = self
            .number("dracma.server.database.pool.idle-timeout")?
            .map(|millis| Duration::from_millis(millis as u64));
        pool.max_lifetime = self
            .number("dracma.server.database.pool.max-lifetime")?
            .map(|millis| Duration::from_millis(millis as u64));
        pool.validate = self
            .text("dracma.server.database.pool.validation-query")
            .is_some();
        Ok(Database {
            connection,
            pool,
            schema: parsed.schema,
        })
    }

    /// A porta web; `None` quando o arquivo não declara, e nenhum servidor sobe.
    ///
    /// # Errors
    /// Valor que não é uma porta.
    pub fn web_port(&self) -> Result<Option<u16>, String> {
        match self.text("dracma.server.web.port") {
            None => Ok(None),
            Some(text) => text
                .parse()
                .map(Some)
                .map_err(|_| invalid_value("dracma.server.web.port", &text)),
        }
    }

    /// Os níveis de `logger`: `level` é o global (chave [`GLOBAL_LEVEL`]); toda outra chave é um pacote
    /// (`br_commons::persistence: debug`).
    ///
    /// # Errors
    /// Nível que não é um [`LogLevel`], nomeando a chave.
    pub fn log_levels(&self) -> Result<Vec<(String, LogLevel)>, String> {
        let Some(Node::Map(logging)) = self.document.raw(LOGGER).map(|node| node.into_owned())
        else {
            return Ok(Vec::new());
        };
        logging
            .iter()
            .map(|(key, value)| {
                let name = value.scalar_text().unwrap_or_default();
                let level = LogLevel::parse(name.trim()).ok_or_else(|| {
                    i18n::of(
                        "config.invalid_log_level",
                        &[
                            name.as_str().into(),
                            format!("{LOGGER}.{key}").as_str().into(),
                        ],
                    )
                })?;
                let key = if key == "level" { GLOBAL_LEVEL } else { key };
                Ok((key.to_owned(), level))
            })
            .collect()
    }

    /// `environment`, senão [`PASSWORD`] de `dotenv`, senão `dracma.server.database.password`; em branco conta como ausente.
    pub fn password(&self, environment: Option<&str>, dotenv: &Path) -> String {
        environment
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| self::dotenv(dotenv, PASSWORD))
            .or_else(|| self.text("dracma.server.database.password"))
            .unwrap_or_default()
    }

    /// O texto em `key`; `None` se ausente ou nulo.
    fn text(&self, key: &str) -> Option<String> {
        self.document
            .raw(key)
            .and_then(|node| node.scalar_text())
            .map(|text| text.trim().to_owned())
    }

    /// O inteiro não negativo em `key`.
    fn number(&self, key: &str) -> Result<Option<usize>, String> {
        self.text(key)
            .map(|text| text.parse().map_err(|_| invalid_value(key, &text)))
            .transpose()
    }
}

/// O valor não vazio de `key=valor` no arquivo; `None` se o arquivo ou a chave faltam.
pub fn dotenv(file: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let prefix = format!("{key}=");
    text.lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix(&prefix))
        .map(str::trim)
        .find(|value| !value.is_empty())
        .map(str::to_owned)
}

fn invalid_value(key: &str, value: &str) -> String {
    format!("Valor inválido `{value}` em `{key}`")
}

fn absolute(path: &Path) -> String {
    std::path::absolute(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

/// O identificador entre aspas (`"drc-21"`), para o `search_path`.
fn quote(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

/// `jdbc:postgresql://host[:porta]/banco[?currentSchema=esquema&...]`.
#[derive(Debug, PartialEq, Eq)]
struct JdbcUrl {
    host: String,
    port: u16,
    database: String,
    schema: Option<String>,
}

impl JdbcUrl {
    fn parse(url: &str) -> Result<Self, String> {
        let unsupported = || format!("URL de banco não suportada (só PostgreSQL): {url}");
        let rest = url
            .trim()
            .strip_prefix("jdbc:postgresql://")
            .ok_or_else(unsupported)?;
        let (address, query) = rest.split_once('?').unwrap_or((rest, ""));
        let (authority, database) = address.split_once('/').ok_or_else(unsupported)?;
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) if !host.ends_with(']') || authority.starts_with('[') => {
                (host, port.parse().map_err(|_| unsupported())?)
            }
            _ => (authority, 5432),
        };
        let host = host.trim_start_matches('[').trim_end_matches(']');
        if host.is_empty() || database.is_empty() {
            return Err(unsupported());
        }
        let schema = query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .find(|(name, _)| *name == "currentSchema")
            .map(|(_, value)| value.to_owned())
            .filter(|value| !value.is_empty());
        Ok(Self {
            host: host.to_owned(),
            port,
            database: database.to_owned(),
            schema,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            crate::l10n::register();
            let path =
                std::env::temp_dir().join(format!("dracma-config-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, text).unwrap();
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const URL: &str =
        "dracma:\n  server:\n    database:\n      url: jdbc:postgresql://localhost:5432/dracma\n";

    fn load(folder: &Folder, logging: &str) -> Configuration {
        Configuration::load(&folder.write("app.yaml", &format!("{URL}{logging}"))).unwrap()
    }

    #[test]
    fn when_logging_names_levels_then_the_global_one_and_each_package_are_read() {
        let folder = Folder::new("levels");
        let configuration = load(
            &folder,
            "  logger:\n    level: info\n    br.commons: DEBUG\n",
        );
        assert_eq!(
            configuration.log_levels().unwrap(),
            vec![
                (GLOBAL_LEVEL.to_owned(), LogLevel::Info),
                ("br.commons".to_owned(), LogLevel::Debug)
            ]
        );
    }

    #[test]
    fn when_there_is_no_logging_then_there_are_no_levels() {
        let folder = Folder::new("nolevels");
        assert!(load(&folder, "").log_levels().unwrap().is_empty());
    }

    #[test]
    fn when_a_level_is_unknown_then_it_fails() {
        let folder = Folder::new("unknown");
        let error = load(&folder, "  logger:\n    br.commons: loud\n")
            .log_levels()
            .unwrap_err();
        assert_eq!(
            error,
            "Nível de log inválido `loud` em `dracma.logger.br.commons`"
        );
    }

    #[test]
    fn the_file_comes_from_the_property_then_the_environment_then_the_default() {
        assert_eq!(
            Configuration::path(Some(" a.yaml "), Some("b.yaml")),
            PathBuf::from("a.yaml")
        );
        assert_eq!(
            Configuration::path(Some(" "), Some(" b.yaml")),
            PathBuf::from("b.yaml")
        );
        assert_eq!(
            Configuration::path(None, Some("b.yaml")),
            PathBuf::from("b.yaml")
        );
        assert_eq!(
            Configuration::path(None, Some(" ")),
            PathBuf::from(DEFAULT_FILE)
        );
        assert_eq!(Configuration::path(None, None), PathBuf::from(DEFAULT_FILE));
    }

    #[test]
    fn a_missing_file_or_one_without_the_url_of_the_database_fails() {
        let folder = Folder::new("missing");
        let none = Configuration::load(&folder.0.join("none.yaml"))
            .err()
            .unwrap();
        assert!(
            none.starts_with("Arquivo de configuração não encontrado: "),
            "{none}"
        );
        let without = Configuration::load(
            &folder.write("app.yaml", "dracma:\n  server:\n    web:\n      port: 1\n"),
        )
        .err()
        .unwrap();
        assert!(
            without.starts_with("Chave obrigatória `dracma.server.database.url` ausente em "),
            "{without}"
        );
    }

    #[test]
    fn the_database_and_the_port_are_read() {
        let folder = Folder::new("database");
        let plain = load(&folder, "");
        assert_eq!(plain.web_port(), Ok(None));
        let database = plain.database_with("").unwrap();
        assert_eq!(database.connection.host, "localhost");
        assert_eq!(database.connection.database, "dracma");
        assert_eq!(database.schema, None);
        assert!(database.connection.parameters.is_empty());

        let full = Configuration::load(&folder.write(
            "full.yaml",
            "dracma:\n  server:\n    database:\n      name: dracma\n      \
             url: jdbc:postgresql://db.local:5433/livro?currentSchema=drc-21\n      username: dracma\n      \
             pool:\n        min: 3\n        max: 10\n        connection-timeout: 30000\n        \
             validation-query: select 1\n    web:\n      port: 9100\n",
        ))
        .unwrap();
        assert_eq!(full.web_port(), Ok(Some(9100)));
        let database = full.database_with("segredo").unwrap();
        assert_eq!(database.connection.host, "db.local");
        assert_eq!(database.connection.port, 5433);
        assert_eq!(database.connection.database, "livro");
        assert_eq!(database.connection.user, "dracma");
        assert_eq!(database.connection.password, "segredo");
        assert_eq!(database.schema.as_deref(), Some("drc-21"));
        assert_eq!(
            database.connection.parameters,
            vec![("search_path".to_owned(), "\"drc-21\"".to_owned())]
        );
        assert_eq!((database.pool.min_size, database.pool.max_size), (3, 10));
        assert_eq!(database.pool.connection_timeout, Duration::from_secs(30));
        assert!(database.pool.validate);
    }

    #[test]
    fn a_url_that_is_not_of_postgresql_or_a_bad_number_fails() {
        let folder = Folder::new("bad");
        let other = Configuration::load(&folder.write(
            "other.yaml",
            "dracma:\n  server:\n    database:\n      url: jdbc:nothing:here\n",
        ))
        .unwrap();
        assert!(other.database_with("").is_err());
        let port = Configuration::load(
            &folder.write("port.yaml", &format!("{URL}    web:\n      port: muitas\n")),
        )
        .unwrap();
        assert!(port.web_port().is_err());
        let pool = Configuration::load(
            &folder.write("pool.yaml", &format!("{URL}      pool:\n        max: -1\n")),
        )
        .unwrap();
        assert!(pool.database_with("").is_err());
    }

    #[test]
    fn the_jdbc_url_gives_host_port_database_and_schema() {
        assert_eq!(
            JdbcUrl::parse("jdbc:postgresql://localhost/dracma").unwrap(),
            JdbcUrl {
                host: "localhost".to_owned(),
                port: 5432,
                database: "dracma".to_owned(),
                schema: None
            }
        );
        assert_eq!(
            JdbcUrl::parse("jdbc:postgresql://[::1]:6000/x?ssl=false&currentSchema=s").unwrap(),
            JdbcUrl {
                host: "::1".to_owned(),
                port: 6000,
                database: "x".to_owned(),
                schema: Some("s".to_owned())
            }
        );
        assert!(JdbcUrl::parse("jdbc:postgresql://localhost").is_err());
        assert!(JdbcUrl::parse("jdbc:h2:mem:x").is_err());
        assert_eq!(quote("a\"b"), "\"a\"\"b\"");
    }

    #[test]
    fn the_password_comes_from_the_environment_then_the_dotenv_then_the_file() {
        let folder = Folder::new("password");
        let configuration = Configuration::load(
            &folder.write("pw.yaml", &format!("{URL}      password: do-arquivo\n")),
        )
        .unwrap();
        let dotenv = folder.write(
            ".env",
            &format!("OUTRA=1\n{PASSWORD}=\n {PASSWORD}= do-env \n"),
        );
        let none = folder.0.join("nenhum.env");

        assert_eq!(
            configuration.password(Some(" do-ambiente "), &none),
            "do-ambiente"
        );
        assert_eq!(configuration.password(Some(" "), &dotenv), "do-env");
        assert_eq!(configuration.password(None, &dotenv), "do-env");
        assert_eq!(configuration.password(None, &none), "do-arquivo");
        let empty = folder.write("vazio.env", "OUTRA=1\n");
        assert_eq!(configuration.password(None, &empty), "do-arquivo");
        assert_eq!(
            super::dotenv(&folder.0, PASSWORD),
            None,
            "a folder is not a file"
        );
    }
}
