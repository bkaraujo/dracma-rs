//! Migrações versionadas (`jdbc.migration.Migrator`): arquivos `V<n>__<descrição>.sql` aplicados em ordem crescente,
//! cada um na sua transação; tabela de controle `schema_migration`; `pg_advisory_lock` para que duas partidas não
//! apliquem a mesma migração; SHA-256 de cada arquivo conferido a cada partida (migração aplicada e depois alterada
//! ou removida impede a partida). Só avança: erro se corrige com outra migração.

use super::connection::Connection;
use super::error::{SqlError, SqlResult};
use crate::locale::{ErrorKey, Value as Arg};
use crate::strings;
use std::collections::HashMap;
use std::path::Path;

const CONTROL_TABLE: &str = "create table if not exists schema_migration (\
    version int primary key, \
    description varchar(200) not null, \
    checksum char(64) not null, \
    applied_at timestamp with time zone default current_timestamp not null)";

/// Chave do lock de sessão que serializa as partidas.
const LOCK_KEY: i64 = 0x4252_4d49_4752_4154;

/// Uma migração: versão, descrição, SQL e SHA-256 do SQL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migration {
    /// Número da versão.
    pub version: i32,
    /// Descrição (o nome do arquivo com `_` trocado por espaço).
    pub description: String,
    /// O script (pode ter vários comandos).
    pub sql: String,
    /// SHA-256 hexadecimal do script.
    pub checksum: String,
}

impl Migration {
    /// A migração, com o checksum calculado.
    pub fn new(version: i32, description: &str, sql: &str) -> Self {
        Self {
            version,
            description: description.to_owned(),
            sql: sql.to_owned(),
            checksum: strings::sha256(sql),
        }
    }
}

/// Lê os `V<n>__<descrição>.sql` de `directory` (só ele, sem recursão), em ordem de versão.
///
/// # Errors
/// Diretório ilegível, arquivo ilegível ou versão repetida.
pub fn scan(directory: &Path) -> SqlResult<Vec<Migration>> {
    let location = directory.display().to_string();
    let failed = |error: std::io::Error| {
        SqlError::localized(
            ErrorKey::ListMigrationsFailed,
            &[Arg::Str(location.clone()), Arg::Str(error.to_string())],
        )
    };
    let mut migrations: Vec<Migration> = Vec::new();
    for entry in std::fs::read_dir(directory).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        let Some((version, description)) = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(parse_name)
        else {
            continue;
        };
        if migrations.iter().any(|found| found.version == version) {
            return Err(SqlError::localized(
                ErrorKey::DuplicateMigrationVersion,
                &[Arg::Str(version.to_string())],
            ));
        }
        let sql = std::fs::read_to_string(&path).map_err(|_| {
            SqlError::localized(
                ErrorKey::MigrationNotReadable,
                &[Arg::Str(path.display().to_string())],
            )
        })?;
        migrations.push(Migration::new(version, &description, &sql));
    }
    migrations.sort_by_key(|migration| migration.version);
    Ok(migrations)
}

fn parse_name(name: &str) -> Option<(i32, String)> {
    let rest = name.strip_prefix('V')?.strip_suffix(".sql")?;
    let (number, description) = rest.split_once("__")?;
    if number.is_empty()
        || !number.bytes().all(|byte| byte.is_ascii_digit())
        || description.is_empty()
    {
        return None;
    }
    Some((number.parse().ok()?, description.replace('_', " ")))
}

/// Aplica migrações num banco, com uma conexão própria (credencial de dono do esquema, fora do pool da aplicação).
pub struct Migrator<F: Fn() -> SqlResult<Connection>> {
    connect: F,
    migrations: Vec<Migration>,
}

impl<F: Fn() -> SqlResult<Connection>> Migrator<F> {
    /// Migrador com as `migrations` dadas (veja [`scan`] para ler de um diretório).
    pub fn new(connect: F, migrations: Vec<Migration>) -> Self {
        Self {
            connect,
            migrations,
        }
    }

    /// Aplica as pendentes e devolve quais foram.
    ///
    /// # Errors
    /// Conexão, migração que falha (revertida; as seguintes não rodam), aplicada alterada ou ausente.
    pub fn migrate(&self) -> SqlResult<Vec<Migration>> {
        self.with_connection(|connection| {
            connection.simple(&format!("select pg_advisory_lock({LOCK_KEY})"))?;
            let outcome = self.apply_all(connection);
            let _ = connection.simple(&format!("select pg_advisory_unlock({LOCK_KEY})"));
            outcome
        })
    }

    /// As encontradas e ainda não aplicadas (verificação de prontidão).
    ///
    /// # Errors
    /// Conexão, aplicada alterada ou ausente.
    pub fn pending(&self) -> SqlResult<Vec<Migration>> {
        self.with_connection(|connection| {
            connection.simple(CONTROL_TABLE)?;
            self.verify(&applied(connection)?)
        })
    }

    fn apply_all(&self, connection: &mut Connection) -> SqlResult<Vec<Migration>> {
        connection.simple(CONTROL_TABLE)?;
        let pending = self.verify(&applied(connection)?)?;
        let mut done = Vec::new();
        for migration in pending {
            let outcome = connection
                .begin()
                .and_then(|()| connection.simple(&migration.sql).map(drop))
                .and_then(|()| {
                    connection
                        .execute(
                            "insert into schema_migration (version, description, checksum) values ($1, $2, $3)",
                            &[
                                migration.version.into(),
                                migration.description.as_str().into(),
                                migration.checksum.as_str().into(),
                            ],
                        )
                        .map(drop)
                })
                .and_then(|()| connection.commit());
            if let Err(error) = outcome {
                let _ = connection.rollback();
                return Err(SqlError::localized(
                    ErrorKey::MigrationFailed,
                    &[
                        Arg::Str(migration.version.to_string()),
                        Arg::Str(error.message().to_owned()),
                    ],
                ));
            }
            crate::info!(
                "Applied migration V{} ({})",
                migration.version,
                migration.description
            );
            done.push(migration);
        }
        Ok(done)
    }

    /// As pendentes, depois de conferir que toda aplicada ainda existe, intacta.
    fn verify(&self, applied: &HashMap<i32, String>) -> SqlResult<Vec<Migration>> {
        let mut versions: Vec<_> = applied.iter().collect();
        versions.sort();
        for (version, checksum) in versions {
            match self
                .migrations
                .iter()
                .find(|found| found.version == *version)
            {
                None => {
                    return Err(SqlError::localized(
                        ErrorKey::AppliedMigrationMissing,
                        &[Arg::Str(version.to_string())],
                    ));
                }
                Some(found) if found.checksum != *checksum => {
                    return Err(SqlError::localized(
                        ErrorKey::AppliedMigrationChanged,
                        &[Arg::Str(version.to_string())],
                    ));
                }
                Some(_) => {}
            }
        }
        let mut pending: Vec<_> = self
            .migrations
            .iter()
            .filter(|found| !applied.contains_key(&found.version))
            .cloned()
            .collect();
        pending.sort_by_key(|migration| migration.version);
        Ok(pending)
    }

    fn with_connection<R>(
        &self,
        work: impl FnOnce(&mut Connection) -> SqlResult<R>,
    ) -> SqlResult<R> {
        let run_failed = |error: SqlError| {
            SqlError::localized(
                ErrorKey::MigrationRunFailed,
                &[Arg::Str(error.message().to_owned())],
            )
        };
        let mut connection = (self.connect)().map_err(run_failed)?;
        let outcome = work(&mut connection);
        connection.close();
        outcome
    }
}

fn applied(connection: &mut Connection) -> SqlResult<HashMap<i32, String>> {
    connection
        .simple("select version, checksum from schema_migration")?
        .iter()
        .map(|row| Ok((row.get_at::<i32>(0)?, row.get_at::<String>(1)?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::sql::Config;
    use crate::persistence::sql::testing::database_or_skip;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Diretório temporário, removido ao sair de escopo.
    struct TempDir(PathBuf);

    impl std::ops::Deref for TempDir {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn directory(files: &[(&str, &str)]) -> TempDir {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "br-migrations-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, sql) in files {
            std::fs::write(dir.join(name), sql).unwrap();
        }
        TempDir(dir)
    }

    const OK: [(&str, &str); 4] = [
        (
            "V1__create_item.sql",
            "create table item (id int primary key);",
        ),
        ("V2__first_item.sql", "insert into item values (1);"),
        (
            "V10__tenth_item.sql",
            "insert into item values (10);\ninsert into item values (11);",
        ),
        ("README.txt", "not a migration"),
    ];

    fn migrator(
        config: &Config,
        dir: &Path,
    ) -> Migrator<impl Fn() -> SqlResult<Connection> + use<>> {
        let config = config.clone();
        Migrator::new(move || Connection::connect(&config), scan(dir).unwrap())
    }

    fn versions(migrations: SqlResult<Vec<Migration>>) -> Vec<i32> {
        migrations.unwrap().iter().map(|m| m.version).collect()
    }

    fn count(config: &Config, sql: &str) -> i64 {
        let mut connection = Connection::connect(config).unwrap();
        connection.simple(sql).unwrap()[0].get_at(0).unwrap()
    }

    #[test]
    fn applies_pending_migrations_in_order_only_once() {
        let config = database_or_skip!();
        let migrator = migrator(&config, &directory(&OK));
        assert_eq!(versions(migrator.pending()), [1, 2, 10]);
        assert_eq!(versions(migrator.migrate()), [1, 2, 10]);
        assert_eq!(versions(migrator.migrate()), Vec::<i32>::new());
        assert_eq!(versions(migrator.pending()), Vec::<i32>::new());
        assert_eq!(count(&config, "select count(*) from item"), 3);
        assert_eq!(count(&config, "select count(*) from schema_migration"), 3);
    }

    #[test]
    fn failed_migration_is_rolled_back_and_stops_the_rest() {
        let config = database_or_skip!();
        let dir = directory(&[
            (
                "V1__create_item.sql",
                "create table item (id int primary key);",
            ),
            (
                "V2__broken.sql",
                "insert into item values (2); create tabel oops;",
            ),
            ("V3__never.sql", "insert into item values (3);"),
        ]);
        let error = migrator(&config, &dir).migrate().unwrap_err();
        assert!(error.message().contains('2'), "{error}");
        assert_eq!(count(&config, "select count(*) from item"), 0);
        assert_eq!(count(&config, "select count(*) from schema_migration"), 1);
    }

    #[test]
    fn applied_migration_edited_afterwards_stops_the_start() {
        let config = database_or_skip!();
        let dir = directory(&OK);
        migrator(&config, &dir).migrate().unwrap();
        std::fs::write(
            dir.join("V2__first_item.sql"),
            "insert into item values (2);",
        )
        .unwrap();
        let error = migrator(&config, &dir).migrate().unwrap_err();
        assert_eq!(
            error.message(),
            SqlError::localized(ErrorKey::AppliedMigrationChanged, &[Arg::Str("2".into())])
                .message()
        );
    }

    #[test]
    fn applied_migration_that_disappeared_stops_the_start() {
        let config = database_or_skip!();
        let dir = directory(&OK);
        migrator(&config, &dir).migrate().unwrap();
        std::fs::remove_file(dir.join("V10__tenth_item.sql")).unwrap();
        let error = migrator(&config, &dir).pending().unwrap_err();
        assert_eq!(
            error.message(),
            SqlError::localized(ErrorKey::AppliedMigrationMissing, &[Arg::Str("10".into())])
                .message()
        );
    }

    #[test]
    fn duplicate_versions_are_rejected() {
        let dir = directory(&[("V1__a.sql", "select 1;"), ("V01__b.sql", "select 2;")]);
        assert_eq!(
            scan(&dir).unwrap_err().message(),
            SqlError::localized(ErrorKey::DuplicateMigrationVersion, &[Arg::Str("1".into())])
                .message()
        );
    }

    #[test]
    fn concurrent_starts_apply_each_migration_once() {
        let config = database_or_skip!();
        let dir = directory(&OK);
        let applied: usize = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..2)
                .map(|_| scope.spawn(|| migrator(&config, &dir).migrate().unwrap().len()))
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .sum()
        });
        assert_eq!(applied, 3);
        assert_eq!(count(&config, "select count(*) from schema_migration"), 3);
    }

    #[test]
    fn connection_failure_is_an_error() {
        let migrator = Migrator::new(|| Err(SqlError::new("refused")), Vec::new());
        assert_eq!(
            migrator.migrate().unwrap_err().message(),
            SqlError::localized(ErrorKey::MigrationRunFailed, &[Arg::Str("refused".into())])
                .message()
        );
    }
}
