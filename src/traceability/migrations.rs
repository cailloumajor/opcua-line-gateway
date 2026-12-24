use anyhow::{Context as _, anyhow};
use clickhouse::{Client, Row};
use serde::Deserialize;
use tracing::warn;

const EXPECTED_MIGRATION: i64 = 7;

/// A row of the migrations table.
#[derive(Row, Deserialize)]
struct MigrationState {
    version: i64,
    dirty: u8,
}

/// Ensure the database schema is at the migration version the gateway expects.
///
/// Fails if no migration is recorded, if the latest one is dirty, or if the
/// schema is behind [`EXPECTED_MIGRATION`]. Only warns if it is ahead, which
/// happens when an older gateway runs after the migrations of a newer one.
pub(crate) async fn check_migrations(client: &Client) -> anyhow::Result<()> {
    let fetched = client
        .query("SELECT ?fields FROM schema_migrations ORDER BY sequence DESC LIMIT 1")
        .fetch_optional::<MigrationState>()
        .await
        .context("Failed to read the migration state from `schema_migrations`")?;

    validate_migration(fetched)
}

fn validate_migration(state: Option<MigrationState>) -> anyhow::Result<()> {
    let Some(MigrationState { version, dirty }) = state else {
        return Err(anyhow!(
            "No migration recorded in `schema_migrations`, apply the migrations"
        ));
    };
    if dirty != 0 {
        return Err(anyhow!(
            "Migration {version} is dirty: it failed or is still being applied; \
            once the database is fixed, mark it with `migrate force`"
        ));
    }
    if version < EXPECTED_MIGRATION {
        return Err(anyhow!(
            "Database schema is behind: at migration {version}, expected \
            {EXPECTED_MIGRATION}; apply the pending migrations"
        ));
    }
    if version > EXPECTED_MIGRATION {
        warn!(
            msg = "database schema is ahead of the gateway",
            applied = version,
            expected = EXPECTED_MIGRATION,
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    #[test]
    fn startup_requires_a_clean_current_or_newer_schema() {
        let state = |version, dirty| Some(MigrationState { version, dirty });
        assert!(validate_migration(None).is_err());
        assert!(validate_migration(state(EXPECTED_MIGRATION - 1, 0)).is_err());
        assert!(validate_migration(state(EXPECTED_MIGRATION, 1)).is_err());
        assert!(validate_migration(state(EXPECTED_MIGRATION + 1, 1)).is_err());
        assert!(validate_migration(state(EXPECTED_MIGRATION, 0)).is_ok());
        assert!(validate_migration(state(EXPECTED_MIGRATION + 1, 0)).is_ok());
    }

    #[test]
    fn migration_index() {
        let migrations_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
        let mut versions = fs::read_dir(migrations_dir)
            .expect("reading migrations directory should not fail")
            .filter_map(|entry| {
                let entry = entry.expect("reading directory entry should not fail");
                let name = entry
                    .file_name()
                    .into_string()
                    .expect("migration file name should be valid UTF-8");
                let stem = name.strip_suffix(".up.sql")?;
                let (version, _) = stem.split_once('_').unwrap_or_else(|| {
                    panic!("migration `{name}` should be named `<version>_<title>.up.sql`")
                });
                let version = version.parse::<i64>().unwrap_or_else(|err| {
                    panic!("migration `{name}` should have a numeric version: {err}")
                });
                Some(version)
            })
            .collect::<Vec<_>>();
        versions.sort_unstable();

        let contiguous = (1..).take(versions.len()).collect::<Vec<i64>>();
        assert_eq!(
            versions, contiguous,
            "migration versions should be contiguous from 1, without duplicates"
        );
        assert_eq!(
            versions.last(),
            Some(&EXPECTED_MIGRATION),
            "`EXPECTED_MIGRATION` should match the latest migration version"
        );
    }
}
