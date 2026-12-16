use std::collections::HashSet;

use rusqlite::{params, Connection};

use crate::error::AppError;

include!(concat!(env!("OUT_DIR"), "/migration_sources.rs"));

/// Records migrations applied by this public database lineage.
const CREATE_MIGRATIONS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS _migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

/// Number of migrations in the private/pre-alpha lineage that was consolidated
/// into the public canonical baseline.
const LEGACY_LINEAGE_MIGRATION_COUNT: usize = 42;

/// Return the latest ordered migration version supported by this application.
pub fn migration_head() -> Result<i64, AppError> {
    Ok(migration_files()?
        .last()
        .map(|(version, _, _)| *version)
        .unwrap_or(0))
}

/// Parse the leading integer version from a migration file name.
fn version_from_file_name(file_name: &str) -> Option<i64> {
    file_name.split('_').next()?.parse().ok()
}

/// Return the strictly ordered, contiguous runtime migration sequence.
fn migration_files() -> Result<Vec<(i64, &'static str, &'static str)>, AppError> {
    let mut files = MIGRATIONS
        .iter()
        .map(|(file_name, sql)| {
            let version = version_from_file_name(file_name)
                .ok_or_else(|| AppError::io("A migration file has an invalid version prefix."))?;
            Ok((version, *file_name, *sql))
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    files.sort_by_key(|(version, _, _)| *version);

    let mut seen = HashSet::new();
    for (index, (version, _, _)) in files.iter().enumerate() {
        if !seen.insert(*version) {
            return Err(AppError::io("Migration version numbers must be unique."));
        }
        if *version != index as i64 + 1 {
            return Err(AppError::io(
                "Runtime migration versions must be contiguous and start at 001.",
            ));
        }
    }
    Ok(files)
}

/// Return the recorded migration history without reading application data.
fn recorded_migrations(conn: &Connection) -> Result<Vec<(i64, String)>, AppError> {
    if !table_exists(conn, "_migrations")? {
        return Ok(Vec::new());
    }

    let mut stmt = conn.prepare("SELECT version, name FROM _migrations ORDER BY version")?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Snapshot schema objects while excluding SQLite's internal bookkeeping and
/// Albada's migration metadata.
fn schema_objects(conn: &Connection) -> Result<Vec<(String, String, String)>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT type, name, sql FROM sqlite_master
         WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%'
           AND name <> '_migrations'
         ORDER BY type, name",
    )?;
    let rows = stmt.query_map([], |row| {
        let sql: String = row.get(2)?;
        Ok((row.get(0)?, row.get(1)?, sql.replace("\r\n", "\n")))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Return whether a table contains a named column.
fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool, AppError> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
    for name in rows {
        if name? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Return whether a column is declared NOT NULL.
fn column_is_not_null(conn: &Connection, table: &str, column: &str) -> Result<bool, AppError> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(1)?, row.get::<_, i64>(3)?))
    })?;
    for row in rows {
        let (name, not_null) = row?;
        if name == column {
            return Ok(not_null != 0);
        }
    }
    Ok(false)
}

/// Check whether a database is the known pre-alpha database whose final
/// schema was deliberately consolidated into the public baseline.
///
/// This checks metadata and schema only. It does not inspect or rewrite user
/// records. The schema comparison prevents an unrelated future database from
/// being accepted merely because it has a high migration number.
fn is_compatible_legacy_database(conn: &Connection) -> Result<bool, AppError> {
    let history = recorded_migrations(conn)?;
    if history.len() != LEGACY_LINEAGE_MIGRATION_COUNT
        || !history.iter().enumerate().all(|(index, (version, name))| {
            *version == index as i64 + 1 && name.starts_with(&format!("{:03}_", index + 1))
        })
    {
        return Ok(false);
    }

    let baseline = Connection::open_in_memory()?;
    baseline.execute_batch(MIGRATIONS[0].1)?;
    let actual_schema = schema_objects(conn)?;
    let baseline_schema = schema_objects(&baseline)?;
    if actual_schema == baseline_schema {
        return Ok(true);
    }

    let object_names = |schema: &[(String, String, String)]| {
        schema
            .iter()
            .map(|(object_type, name, _)| (object_type.clone(), name.clone()))
            .collect::<HashSet<_>>()
    };
    if object_names(&actual_schema) != object_names(&baseline_schema) {
        return Ok(false);
    }

    // A pre-release revision used the recurrence-level task column and had a
    // stricter therapy-reference foreign key. This is the known schema variant
    // used by the consolidated JOI-ProjectLife databases.
    Ok(has_column(conn, "block_recurrences", "task_id")?
        && column_is_not_null(conn, "therapy_task_references", "task_id")?)
}

/// Return whether a database records a migration newer than this binary.
fn has_future_migration(conn: &Connection) -> Result<bool, AppError> {
    let head = migration_head()?;
    Ok(recorded_migrations(conn)?
        .iter()
        .any(|(version, _)| *version > head))
}

/// Adopt the known consolidated pre-alpha history into the public lineage.
///
/// Only the bounded legacy schema repair and `_migrations` metadata rewrite are
/// performed. The operation is transactional and runs after compatibility has
/// been verified.
fn adopt_compatible_legacy_database(conn: &Connection) -> Result<bool, AppError> {
    if !is_compatible_legacy_database(conn)? {
        return Ok(false);
    }

    let tx = conn.unchecked_transaction()?;

    if !has_column(&tx, "block_recurrence_versions", "task_id")? {
        tx.execute(
            "ALTER TABLE block_recurrence_versions
             ADD COLUMN task_id TEXT REFERENCES tasks(id) ON DELETE RESTRICT",
            [],
        )?;
    }

    if has_column(&tx, "block_recurrences", "task_id")? {
        // The historical task association must be copied into immutable
        // version rows exactly once. Temporarily removing only this trigger
        // keeps the repair transactional; the trigger is recreated before the
        // transaction can commit.
        tx.execute(
            "DROP TRIGGER IF EXISTS block_recurrence_versions_immutable_update",
            [],
        )?;
        tx.execute(
            "UPDATE block_recurrence_versions
             SET task_id = (
                 SELECT task_id FROM block_recurrences
                 WHERE block_recurrences.id = block_recurrence_versions.recurrence_id
             )
             WHERE task_id IS NULL",
            [],
        )?;
        tx.execute_batch(
            "CREATE TRIGGER block_recurrence_versions_immutable_update
             BEFORE UPDATE ON block_recurrence_versions
             BEGIN
                 SELECT RAISE(ABORT, 'block recurrence versions are immutable');
             END;",
        )?;
    }

    if column_is_not_null(&tx, "therapy_task_references", "task_id")? {
        tx.execute_batch(
            "CREATE TABLE therapy_task_references_new (
                 id TEXT PRIMARY KEY,
                 therapy_record_id TEXT NOT NULL REFERENCES therapy_records(id) ON DELETE CASCADE,
                 task_id TEXT REFERENCES tasks(id) ON DELETE SET NULL,
                 relation TEXT NOT NULL DEFAULT 'related_to',
                 note_markdown TEXT,
                 created_by TEXT NOT NULL DEFAULT 'user',
                 created_at TEXT NOT NULL,
                 removed_at TEXT
             );
             INSERT INTO therapy_task_references_new (
                 id, therapy_record_id, task_id, relation, note_markdown,
                 created_by, created_at, removed_at
             )
             SELECT id, therapy_record_id, task_id, relation, note_markdown,
                    created_by, created_at, removed_at
             FROM therapy_task_references;
             DROP TABLE therapy_task_references;
             ALTER TABLE therapy_task_references_new RENAME TO therapy_task_references;",
        )?;
    }

    tx.execute("DELETE FROM _migrations", [])?;
    tx.execute(
        "INSERT INTO _migrations (version, name) VALUES (?1, ?2)",
        params![1_i64, "001_initial_schema.sql"],
    )?;
    tx.commit()?;
    log::info!("Adopted the compatible consolidated pre-alpha database lineage");
    Ok(true)
}

/// Reject databases created by a newer application before changing the schema
/// or connection settings.
pub fn ensure_supported_version(conn: &Connection) -> Result<(), AppError> {
    if has_future_migration(conn)? && !is_compatible_legacy_database(conn)? {
        return Err(AppError::validation(
            "This database was created by a newer application version and cannot be opened safely.",
        ));
    }
    Ok(())
}

/// Apply pending public migrations in version order, each inside its own
/// transaction, and record them in `_migrations`.
pub fn run_migrations(conn: &Connection) -> Result<(), AppError> {
    let files = migration_files()?;
    ensure_supported_version(conn)?;

    if has_future_migration(conn)? {
        adopt_compatible_legacy_database(conn)?;
    }

    let mut applied = HashSet::new();
    if table_exists(conn, "_migrations")? {
        let mut stmt = conn.prepare("SELECT version FROM _migrations")?;
        let rows = stmt.query_map([], |row| row.get::<_, i64>(0))?;
        for version in rows {
            applied.insert(version?);
        }
    }

    conn.execute_batch(CREATE_MIGRATIONS_TABLE)?;
    for (version, file_name, sql) in files {
        if applied.contains(&version) {
            continue;
        }
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(sql)?;
        tx.execute(
            "INSERT INTO _migrations (version, name) VALUES (?1, ?2)",
            params![version, file_name],
        )?;
        tx.commit()?;
        log::info!("Applied migration {version} ({file_name})");
    }
    Ok(())
}

/// Assert that a table exists. Used by schema verification tests.
pub fn table_exists(conn: &Connection, table: &str) -> Result<bool, AppError> {
    let mut stmt =
        conn.prepare("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1")?;
    let count: i64 = stmt.query_row(params![table], |row| row.get(0))?;
    Ok(count > 0)
}

/// Assert that a column exists on a table. Used by schema verification tests.
pub fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool, AppError> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
    for name in rows {
        if name? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn runtime_head_is_two_canonical_migrations() {
        assert_eq!(migration_head().expect("read migration head"), 2);
        assert_eq!(
            MIGRATIONS.len(),
            2,
            "archive is not a runtime migration set"
        );
        assert_eq!(MIGRATIONS[0].0, "001_initial_schema.sql");
        assert_eq!(MIGRATIONS[1].0, "002_notification_relevance_and_review.sql");
        assert_eq!(
            migration_files()
                .expect("discover runtime migrations")
                .iter()
                .map(|(version, _, _)| *version)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
    }

    #[test]
    fn canonical_baseline_matches_archived_001_through_042_schema() {
        let baseline = Connection::open_in_memory().expect("open baseline database");
        crate::db::connection::configure(&baseline).expect("configure baseline database");
        run_migrations(&baseline).expect("apply canonical baseline");
        let table_count: i64 = baseline
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                [],
                |row| row.get(0),
            )
            .expect("count baseline tables");
        assert_eq!(table_count, 34, "33 domain tables plus migration history");

        // The archive is read only by this explicit in-memory equivalence test;
        // build.rs discovers only direct .sql children of migrations/.
        let archive = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("migrations")
            .join("archive");
        let mut archived_files = std::fs::read_dir(archive)
            .expect("read archived SQL migrations")
            .map(|entry| entry.expect("read archived migration entry").path())
            .filter(|path| path.extension().and_then(|extension| extension.to_str()) == Some("sql"))
            .collect::<Vec<_>>();
        archived_files.sort();
        assert_eq!(
            archived_files.len(),
            42,
            "archive retains migrations 001-042"
        );
        for (index, path) in archived_files.iter().enumerate() {
            let expected = format!("{:03}_", index + 1);
            assert!(
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&expected)),
                "archived migration {index} should have prefix {expected}"
            );
        }

        let historical = Connection::open_in_memory().expect("open historical schema database");
        historical
            .pragma_update(None, "foreign_keys", "ON")
            .expect("enable historical foreign keys");
        for path in archived_files {
            let sql = std::fs::read_to_string(path).expect("read archived migration SQL");
            historical
                .execute_batch(&sql)
                .expect("apply archived migration to empty in-memory database");
        }
        let baseline_001 = Connection::open_in_memory().expect("open baseline 001 database");
        baseline_001
            .execute_batch(MIGRATIONS[0].1)
            .expect("apply canonical 001 schema");
        assert_eq!(
            schema_objects(&baseline_001).expect("snapshot baseline 001 schema"),
            schema_objects(&historical).expect("snapshot historical schema"),
            "baseline tables, columns, defaults, constraints, indexes, and triggers match archived history"
        );

        let recorded: Vec<(i64, String)> = {
            let mut stmt = baseline
                .prepare("SELECT version, name FROM _migrations ORDER BY version")
                .expect("prepare applied migration query");
            let rows = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .expect("query applied migration");
            rows.collect::<Result<_, _>>()
                .expect("collect applied migrations")
        };
        assert_eq!(
            recorded,
            vec![
                (1, "001_initial_schema.sql".to_owned()),
                (2, "002_notification_relevance_and_review.sql".to_owned())
            ]
        );
    }

    #[test]
    fn canonical_baseline_is_idempotent() {
        let conn = Connection::open_in_memory().expect("open in-memory database");
        crate::db::connection::configure(&conn).expect("configure in-memory database");
        run_migrations(&conn).expect("apply baseline first time");
        let before = schema_objects(&conn).expect("snapshot schema before rerun");
        run_migrations(&conn).expect("apply baseline second time");
        assert_eq!(
            schema_objects(&conn).expect("snapshot schema after rerun"),
            before
        );
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM _migrations", [], |row| row.get(0))
            .expect("count migration markers");
        assert_eq!(count, 2);
    }

    #[test]
    fn migration_002_preserves_001_delivery_rows_and_is_idempotent_after_reopen() {
        let path = std::env::temp_dir().join(format!(
            "albada-notification-migration-{}.sqlite",
            crate::id::new_uuid()
        ));
        {
            let legacy = Connection::open(&path).expect("open 001 fixture database");
            legacy
                .pragma_update(None, "foreign_keys", "ON")
                .expect("enable foreign keys");
            legacy
                .execute_batch(MIGRATIONS[0].1)
                .expect("apply 001 fixture schema");
            legacy
                .execute_batch(
                    "CREATE TABLE _migrations (
                         version INTEGER PRIMARY KEY,
                         name TEXT NOT NULL,
                         applied_at TEXT NOT NULL DEFAULT (datetime('now'))
                     );
                     INSERT INTO _migrations (version, name)
                     VALUES (1, '001_initial_schema.sql');
                     INSERT INTO workspaces (id, name, created_at, updated_at)
                     VALUES ('w1', 'Synthetic', '2026-01-01', '2026-01-01');
                     INSERT INTO notification_deliveries (
                         id, workspace_id, delivery_kind, scheduled_at, status,
                         channel, safe_message, created_at
                     ) VALUES
                         ('old-terminal', 'w1', 'backup', '2026-01-01T09:00:00Z',
                          'failed', 'desktop', 'Safe', '2026-01-01T09:00:00Z'),
                         ('future-pending', 'w1', 'backup', '2099-01-01T09:00:00Z',
                          'scheduled', 'desktop', 'Safe', '2026-01-01T09:00:00Z');",
                )
                .expect("seed synthetic legacy deliveries");
            run_migrations(&legacy).expect("apply migration 002");
            let columns = [
                "reviewed_at",
                "desktop_claimed_at",
                "relevance_until",
                "event_kind",
            ];
            for column in columns {
                assert!(column_exists(&legacy, "notification_deliveries", column)
                    .expect("check added notification column"));
            }
        }

        let reopened = Connection::open(&path).expect("reopen migrated database");
        crate::db::connection::configure(&reopened).expect("configure reopened database");
        run_migrations(&reopened).expect("rerun migrations after reopen");
        let preserved: Vec<(String, String)> = {
            let mut statement = reopened
                .prepare("SELECT id, status FROM notification_deliveries ORDER BY id")
                .expect("prepare preserved notification query");
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .expect("query preserved notifications");
            rows.collect::<Result<_, _>>()
                .expect("collect preserved notifications")
        };
        assert_eq!(
            preserved,
            vec![
                ("future-pending".to_owned(), "scheduled".to_owned()),
                ("old-terminal".to_owned(), "failed".to_owned())
            ]
        );
        let migration_count: i64 = reopened
            .query_row("SELECT COUNT(*) FROM _migrations", [], |row| row.get(0))
            .expect("count applied migrations");
        assert_eq!(migration_count, 2);
        drop(reopened);
        std::fs::remove_file(path).expect("remove synthetic migration database");
    }

    #[test]
    fn future_database_version_is_rejected_without_mutating_existing_schema() {
        let conn = Connection::open_in_memory().expect("open in-memory connection");
        conn.execute_batch(
            "CREATE TABLE _migrations (
                 version INTEGER PRIMARY KEY,
                 name TEXT NOT NULL,
                 applied_at TEXT NOT NULL DEFAULT (datetime('now'))
             );
             CREATE TABLE preserved_data (value TEXT NOT NULL);
             INSERT INTO preserved_data VALUES ('synthetic sentinel');
             INSERT INTO _migrations (version, name) VALUES (999, '999_future.sql');",
        )
        .expect("create synthetic future database");
        let table_count_before: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |row| row.get(0),
            )
            .expect("count tables before");

        assert!(
            run_migrations(&conn).is_err(),
            "future version must be rejected"
        );
        let table_count_after: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |row| row.get(0),
            )
            .expect("count tables after");
        let sentinel: String = conn
            .query_row("SELECT value FROM preserved_data", [], |row| row.get(0))
            .expect("read preserved sentinel");
        assert_eq!(table_count_after, table_count_before);
        assert_eq!(sentinel, "synthetic sentinel");
        assert!(!table_exists(&conn, "workspaces").expect("check no app schema"));
    }

    #[test]
    fn compatible_consolidated_legacy_database_is_adopted_without_touching_records() {
        let conn = Connection::open_in_memory().expect("open in-memory connection");
        crate::db::connection::configure(&conn).expect("configure in-memory connection");
        conn.execute_batch(MIGRATIONS[0].1)
            .expect("apply original 001 schema");
        conn.execute_batch(
            "CREATE TABLE _migrations (
                 version INTEGER PRIMARY KEY,
                 name TEXT NOT NULL,
                 applied_at TEXT NOT NULL DEFAULT (datetime('now'))
             );
             INSERT INTO _migrations (version, name)
             VALUES (1, '001_initial_schema.sql');",
        )
        .expect("record original 001 schema");
        conn.execute(
            "INSERT INTO workspaces (id, name, created_at, updated_at)
             VALUES ('w1', 'Synthetic workspace', '2026-01-01', '2026-01-01')",
            [],
        )
        .expect("insert synthetic record");

        for version in 2..=LEGACY_LINEAGE_MIGRATION_COUNT as i64 {
            conn.execute(
                "INSERT INTO _migrations (version, name) VALUES (?1, ?2)",
                params![version, format!("{version:03}_legacy.sql")],
            )
            .expect("insert synthetic legacy marker");
        }

        run_migrations(&conn).expect("adopt compatible legacy database");

        let migration_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM _migrations", [], |row| row.get(0))
            .expect("count adopted migrations");
        let workspace_name: String = conn
            .query_row("SELECT name FROM workspaces WHERE id = 'w1'", [], |row| {
                row.get(0)
            })
            .expect("read preserved record");
        assert_eq!(migration_count, 2);
        assert_eq!(workspace_name, "Synthetic workspace");
    }

    #[test]
    fn lifecycle_intervals_reject_overlap_and_preserve_ordering_constraints() {
        let conn = Connection::open_in_memory().expect("open in-memory connection");
        crate::db::connection::configure(&conn).expect("configure in-memory database");
        run_migrations(&conn).expect("run canonical baseline");
        for workspace_id in ["w1", "w2"] {
            conn.execute(
                "INSERT INTO workspaces (id, name, created_at, updated_at)
                 VALUES (?1, 'Synthetic', '2026-01-01', '2026-01-01')",
                [workspace_id],
            )
            .expect("insert synthetic workspace");
        }
        for (recurrence_id, workspace_id) in [("r1", "w1"), ("r2", "w1"), ("r3", "w2")] {
            conn.execute(
                "INSERT INTO block_recurrences (id, workspace_id, created_at, updated_at)
                 VALUES (?1, ?2, '2026-01-01', '2026-01-01')",
                params![recurrence_id, workspace_id],
            )
            .expect("insert synthetic recurrence");
        }
        let insert_interval = |id: &str,
                               workspace_id: &str,
                               recurrence_id: &str,
                               from: &str,
                               until: Option<&str>,
                               source: &str| {
            conn.execute(
                "INSERT INTO block_recurrence_lifecycle_intervals (
                    id, workspace_id, recurrence_id, active_from_local_date,
                    active_until_local_date, source, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, '2026-05-01')",
                params![id, workspace_id, recurrence_id, from, until, source],
            )
        };

        assert!(insert_interval("i1", "w1", "r1", "2026-03-01", None, "explicit").is_ok());
        assert!(insert_interval("i2", "w1", "r1", "2026-04-01", None, "explicit").is_err());
        assert!(insert_interval(
            "i3",
            "w1",
            "r1",
            "2026-03-15",
            Some("2026-04-15"),
            "explicit"
        )
        .is_err());
        assert!(insert_interval(
            "i4",
            "w1",
            "r1",
            "2026-02-01",
            Some("2026-02-10"),
            "explicit"
        )
        .is_err());
        conn.execute(
            "UPDATE block_recurrence_lifecycle_intervals
             SET active_until_local_date = '2026-05-01' WHERE id = 'i1'",
            [],
        )
        .expect("close open interval");
        assert!(insert_interval("i5", "w1", "r1", "2026-05-01", None, "explicit").is_ok());
        assert!(conn
            .execute(
                "UPDATE block_recurrence_lifecycle_intervals
                 SET active_from_local_date = '2026-04-01' WHERE id = 'i5'",
                [],
            )
            .is_err());
        assert!(insert_interval(
            "i6",
            "w1",
            "r2",
            "2026-06-01",
            Some("2026-05-31"),
            "explicit"
        )
        .is_err());
        assert!(insert_interval(
            "i7",
            "w1",
            "r2",
            "2026-06-01",
            Some("2026-06-30"),
            "guessed"
        )
        .is_err());
        assert!(insert_interval("i8", "w2", "r3", "2026-03-01", None, "explicit").is_ok());
        assert!(insert_interval("i9", "w1", "r2", "2026-06-01", None, "explicit").is_ok());
    }
}
