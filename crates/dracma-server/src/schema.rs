//! A verificação do esquema: o servidor Rust não migra nem grava esquema (quem migra é a aplicação Java). Na partida lê
//! `schema_migration` e recusa iniciar se a V1 ou a V2 faltam, se há versão que ele não conhece ou se uma conhecida foi
//! alterada (checksum SHA-256 diferente do da cópia em `db/migration`).

use br_commons::persistence::sql::{DataSource, Migration};

/// As migrações que este servidor conhece, cópias das do Java.
pub fn known() -> Vec<Migration> {
    vec![
        Migration::new(
            1,
            "account",
            include_str!("../../../db/migration/V1__account.sql"),
        ),
        Migration::new(
            2,
            "category rule",
            include_str!("../../../db/migration/V2__category_rule.sql"),
        ),
    ]
}

/// Confere o esquema de `database` contra [`known`], só lendo.
///
/// # Errors
/// Tabela de controle ausente, migração conhecida ausente ou alterada, ou versão desconhecida.
pub fn verify(database: &DataSource) -> Result<(), String> {
    let rows = database
        .query(
            "select version, checksum from schema_migration order by version",
            &[],
        )
        .map_err(|error| {
            format!(
                "Esquema sem `schema_migration` (aplique as migrações pela aplicação Java): {error}"
            )
        })?;
    let mut applied = Vec::with_capacity(rows.len());
    for row in &rows {
        let version: i32 = row.get_at(0).map_err(|error| error.to_string())?;
        let checksum: String = row.get_at(1).map_err(|error| error.to_string())?;
        applied.push((version, checksum.trim().to_owned()));
    }
    let known = known();
    for (version, checksum) in &applied {
        match known.iter().find(|migration| migration.version == *version) {
            None => {
                return Err(format!(
                    "Esquema com a migração V{version}, desconhecida deste servidor"
                ));
            }
            Some(migration) if !migration.checksum.eq_ignore_ascii_case(checksum) => {
                return Err(format!(
                    "Esquema com a migração V{version} diferente da conhecida (checksum)"
                ));
            }
            Some(_) => {}
        }
    }
    let missing: Vec<String> = known
        .iter()
        .filter(|migration| {
            !applied
                .iter()
                .any(|(version, _)| *version == migration.version)
        })
        .map(|migration| format!("V{}", migration.version))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "Esquema sem a(s) migração(ões) {} (aplique pela aplicação Java)",
            missing.join(", ")
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{database_or_skip, empty_database_or_skip};

    #[test]
    fn a_database_with_v1_and_v2_is_accepted() {
        let database = database_or_skip!();
        assert_eq!(verify(&database), Ok(()));
    }

    #[test]
    fn a_database_without_the_control_table_is_refused_and_nothing_is_written() {
        let database = empty_database_or_skip!();
        assert!(verify(&database).is_err());
        let tables: i64 = database
            .query(
                "select count(*) from information_schema.tables where table_schema = 'public'",
                &[],
            )
            .unwrap()[0]
            .get_at(0)
            .unwrap();
        assert_eq!(tables, 0);
    }

    #[test]
    fn a_missing_v2_an_unknown_version_or_an_altered_one_is_refused() {
        let database = database_or_skip!();
        database
            .execute("delete from schema_migration where version = 2", &[])
            .unwrap();
        let missing = verify(&database).unwrap_err();
        assert!(missing.contains("V2"), "{missing}");

        let database = database_or_skip!();
        database
            .execute(
                "insert into schema_migration (version, description, checksum) values (3, 'nova', $1)",
                &["0".repeat(64).into()],
            )
            .unwrap();
        let unknown = verify(&database).unwrap_err();
        assert!(unknown.contains("V3"), "{unknown}");

        let database = database_or_skip!();
        database
            .execute(
                "update schema_migration set checksum = $1 where version = 1",
                &["f".repeat(64).into()],
            )
            .unwrap();
        let altered = verify(&database).unwrap_err();
        assert!(altered.contains("V1"), "{altered}");
    }

    #[test]
    fn the_copies_have_the_checksums_the_java_application_recorded() {
        let known = known();
        assert_eq!(
            known[0].checksum,
            "b0ead3b9e275185d9623fc8769541102ea55fe87cf66b5a3a64faf942a0fb269"
        );
        assert_eq!(
            known[1].checksum,
            "61cdf3a5d67a0e17581006fd42e4e670022072212177966e4c4848dab329f537"
        );
    }
}
