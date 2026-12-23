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

//! Running the Python backend's own database code on a database

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use bcc_db::Db;
use sqlx::sqlite::SqlitePool;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository's root")
}

/// Runs a function of tests/python/db.py with the arguments
pub fn run_python(arguments: &[&str]) -> Output {
    Command::new("uv")
        .args(["run", "--frozen", "-q", "python"])
        .arg(root().join("crates/bcc-db/tests/python/db.py"))
        .args(arguments)
        .current_dir(root())
        .env("PYTHONPATH", root())
        .env("BCC_ENV_FILE", "/nonexistent")
        .output()
        .expect("uv runs the Python backend's code")
}

/// Runs the function, which must succeed, returning what it printed
pub fn python(arguments: &[&str]) -> String {
    let output = run_python(arguments);
    assert!(
        output.status.success(),
        "{arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8")
}

pub fn url(folder: &Path, name: &str) -> String {
    format!("sqlite:///{}", folder.join(name).display())
}

pub async fn connect(url: &str) -> (Db, SqlitePool) {
    let db = Db::connect(url).await.expect("a database");
    let Db::Sqlite(pool) = db.clone() else {
        panic!("a SQLite database");
    };
    (db, pool)
}

/// Every table and index, with the SQL that made it
pub async fn schema(pool: &SqlitePool) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT name, sql FROM sqlite_master ORDER BY name")
        .fetch_all(pool)
        .await
        .expect("the schema")
}
