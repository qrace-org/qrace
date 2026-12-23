// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! tests/test_migrations.py, and that each backend can run on the other's database

mod common;

use bcc_db::{DbError, HEAD, current_revision, migrate, upgrade_to};
use common::{connect, python, run_python, schema, url};

const REVISIONS: [&str; 11] = [
    "0001", "0002", "0003", "0004", "0005", "0006", "0007", "0008", "0009", "0010", "0011",
];

#[tokio::test]
async fn the_migrations_match_the_models() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    let (db, _) = connect(&url).await;

    migrate(&db, Some("alpha")).await.unwrap();
    db.close().await;

    python(&["check", &url]);
}

#[tokio::test]
async fn each_revision_makes_the_schema_alembic_makes() {
    let folder = tempfile::tempdir().unwrap();
    for revision in REVISIONS {
        let ours = url(folder.path(), &format!("rust-{revision}.db"));
        let theirs = url(folder.path(), &format!("python-{revision}.db"));
        let (db, pool) = connect(&ours).await;

        upgrade_to(&db, revision, Some("alpha")).await.unwrap();
        python(&["upgrade", &theirs, revision]);

        let (their_db, their_pool) = connect(&theirs).await;
        assert_eq!(schema(&pool).await, schema(&their_pool).await, "{revision}");
        assert_eq!(
            current_revision(&db).await.unwrap().as_deref(),
            Some(revision)
        );
        assert_eq!(
            current_revision(&their_db).await.unwrap().as_deref(),
            Some(revision)
        );
    }
}

#[tokio::test]
async fn a_database_from_before_alembic_is_upgraded_with_its_rows() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    let (db, pool) = connect(&url).await;
    upgrade_to(&db, "0001", None).await.unwrap();
    sqlx::query(
        "INSERT INTO user (id, name, email, is_admin, password) \
         VALUES ('u1', 'Ada', 'ada@example.com', 0, '')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("DROP TABLE alembic_version")
        .execute(&pool)
        .await
        .unwrap();

    migrate(&db, None).await.unwrap();

    let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info('user')")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(!columns.contains(&"password".to_owned()));
    let email: String = sqlx::query_scalar("SELECT email FROM user WHERE id = 'u1'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(email, "ada@example.com");
    assert_eq!(current_revision(&db).await.unwrap().as_deref(), Some(HEAD));
}

#[tokio::test]
async fn bookings_from_before_they_were_keyed_by_device_go_to_the_migrating_one() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    let (db, pool) = connect(&url).await;
    upgrade_to(&db, "0009", None).await.unwrap();
    sqlx::query(
        "INSERT INTO booking (id, user_id, start_utc, end_utc, total_duration) \
         VALUES ('b1', NULL, '2026-11-10 10:00:00', '2026-11-10 11:00:00', 3600)",
    )
    .execute(&pool)
    .await
    .unwrap();

    // with no device to give them to, nothing is changed
    let error = migrate(&db, None).await.unwrap_err();
    assert!(matches!(error, DbError::NoMigratingDevice), "{error}");
    assert_eq!(
        current_revision(&db).await.unwrap().as_deref(),
        Some("0009")
    );

    migrate(&db, Some("alpha")).await.unwrap();

    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM booking WHERE device_name = ?")
        .bind("alpha")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(ids, ["b1"]);
}

#[test]
#[ignore = "phase 4"]
fn a_worker_migrates_the_database_it_starts_on() {}

#[tokio::test]
async fn an_unknown_revision_is_refused_as_alembic_refuses_it() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    let (db, pool) = connect(&url).await;
    migrate(&db, None).await.unwrap();
    sqlx::query("UPDATE alembic_version SET version_num = '9999'")
        .execute(&pool)
        .await
        .unwrap();

    let error = migrate(&db, None).await.unwrap_err();

    assert_eq!(
        error.to_string(),
        "Can't locate revision identified by '9999'"
    );
}

#[tokio::test]
async fn migrations_of_one_database_from_several_connections_all_succeed() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    let (first, _) = connect(&url).await;
    let (second, _) = connect(&url).await;

    let outcomes = tokio::join!(migrate(&first, None), migrate(&second, None));

    outcomes.0.unwrap();
    outcomes.1.unwrap();
}

#[tokio::test]
async fn python_reads_and_writes_a_database_rust_migrated() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    let (db, _) = connect(&url).await;
    migrate(&db, None).await.unwrap();

    // Python's own start-up has nothing left to do
    python(&["migrate", &url, "alpha"]);
    python(&["write", &url]);

    let read: serde_json::Value = serde_json::from_str(&python(&["read", &url])).unwrap();
    assert_eq!(read["bookings"], serde_json::json!([["b1", "alpha", "u1"]]));
    assert_eq!(read["email"], "ada@example.com");
    assert_eq!(read["jobs"][0][1], "EXEC_Q");
    db.close().await;
}

#[tokio::test]
async fn rust_reads_a_database_python_migrated_and_wrote() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    python(&["migrate", &url, "alpha"]);
    python(&["write", &url]);
    let (db, pool) = connect(&url).await;
    let before = schema(&pool).await;

    migrate(&db, Some("alpha")).await.unwrap();

    assert_eq!(schema(&pool).await, before);
    let (start, duration): (String, f64) =
        sqlx::query_as("SELECT start_utc, total_duration FROM booking WHERE id = 'b1'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let time = bcc_db::time::from_sqlite(&start).unwrap();
    assert_eq!(bcc_db::time::to_sqlite(time), start);
    assert_eq!(start, "2030-01-02 03:04:05.123000");
    assert_eq!(duration, 3600.0);
}

#[tokio::test]
async fn python_upgrades_a_database_rust_left_at_an_older_revision() {
    let folder = tempfile::tempdir().unwrap();
    for revision in ["0001", "0004", "0009"] {
        let url = url(folder.path(), &format!("{revision}.db"));
        let (db, _) = connect(&url).await;
        upgrade_to(&db, revision, None).await.unwrap();
        db.close().await;

        python(&["migrate", &url, "alpha"]);
        python(&["check", &url]);
    }
}

#[tokio::test]
async fn python_refuses_nothing_rust_would_take() {
    let folder = tempfile::tempdir().unwrap();
    let url = url(folder.path(), "bcc.db");
    let (db, pool) = connect(&url).await;
    migrate(&db, None).await.unwrap();
    sqlx::query("UPDATE alembic_version SET version_num = '9999'")
        .execute(&pool)
        .await
        .unwrap();

    let output = run_python(&["migrate", &url, "alpha"]);

    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Can't locate revision identified by '9999'")
    );
}
