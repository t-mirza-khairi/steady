//! The database, data/steady.db. The first time it is opened, the old CSV files are imported.
use crate::files::{self, AppResult};
use crate::migrate;
use rusqlite::{Connection, Params, Row, TransactionBehavior::Immediate};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const FILE: &str = "steady.db";
const BACKUPS_KEPT: usize = 30;

// AUTOINCREMENT: the id of a deleted row is never reused, so an outdated page cannot change another row.
const SCHEMA: &str = "
    CREATE TABLE categories (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
    CREATE TABLE sessions (id INTEGER PRIMARY KEY AUTOINCREMENT, started TEXT NOT NULL, ended TEXT NOT NULL, category TEXT NOT NULL, minutes INTEGER NOT NULL);
    CREATE TABLE active_session (id INTEGER PRIMARY KEY CHECK (id = 1), started TEXT NOT NULL, category TEXT NOT NULL);
    CREATE TABLE scores (id INTEGER PRIMARY KEY AUTOINCREMENT, date TEXT NOT NULL, kind TEXT NOT NULL, topic TEXT NOT NULL, correct INTEGER NOT NULL, total INTEGER NOT NULL);
    CREATE TABLE presentations (id INTEGER PRIMARY KEY AUTOINCREMENT, date TEXT NOT NULL, topic TEXT NOT NULL, focus TEXT NOT NULL, target_minutes INTEGER NOT NULL, seconds INTEGER NOT NULL, fix TEXT NOT NULL);
    CREATE TABLE lab_days (folder TEXT PRIMARY KEY, day TEXT NOT NULL, since TEXT NOT NULL);
    CREATE TABLE lab_log (folder TEXT NOT NULL, date TEXT NOT NULL, processed INTEGER NOT NULL, PRIMARY KEY (folder, date));
    CREATE TABLE english_log (date TEXT NOT NULL, app TEXT NOT NULL, PRIMARY KEY (date, app));
    CREATE TABLE exercises (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
    CREATE TABLE gym_sets (id INTEGER PRIMARY KEY AUTOINCREMENT, date TEXT NOT NULL, exercise_id INTEGER NOT NULL REFERENCES exercises, weight_kg REAL NOT NULL, reps INTEGER NOT NULL);
    CREATE TABLE programs (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
    CREATE TABLE program_exercises (program_id INTEGER NOT NULL REFERENCES programs ON DELETE CASCADE, position INTEGER NOT NULL, exercise_id INTEGER NOT NULL REFERENCES exercises,
        sets INTEGER NOT NULL, reps INTEGER NOT NULL, step_kg REAL NOT NULL, PRIMARY KEY (program_id, position), UNIQUE (program_id, exercise_id));
    CREATE TABLE gym_target (id INTEGER PRIMARY KEY CHECK (id = 1), days_per_week INTEGER NOT NULL);
    CREATE TABLE body_weights (date TEXT PRIMARY KEY, weight_kg REAL NOT NULL);
";

/// Added after databases were already in use. `chats` needs no AUTOINCREMENT, because the page uses the current time as id.
/// The version stays the same, so an older Steady can still open the file.
const ADDED: &str = "
    CREATE TABLE IF NOT EXISTS reminders (id INTEGER PRIMARY KEY AUTOINCREMENT, at TEXT NOT NULL, text TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS chat (id INTEGER PRIMARY KEY CHECK (id = 1), items TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS chats (id INTEGER PRIMARY KEY, updated TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')), items TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS schedule (id INTEGER PRIMARY KEY CHECK (id = 1), revision INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS schedule_days (day TEXT PRIMARY KEY);
    CREATE TABLE IF NOT EXISTS schedule_blocks (day TEXT NOT NULL REFERENCES schedule_days ON DELETE CASCADE, start TEXT NOT NULL, minutes INTEGER NOT NULL,
        name TEXT NOT NULL, category TEXT, first_step TEXT, done_when TEXT, PRIMARY KEY (day, start));
";

/// `chat` holds the only chat of an older Steady. When it was written is unknown, so it gets the current time.
const MOVE_CHAT: &str = "
    INSERT INTO chats (items) SELECT items FROM chat;
    DELETE FROM chat;
";

/// `user_version` of the database: empty, imported while the old files are still in place, and ready.
const EMPTY: i64 = 0;
const IMPORTED: i64 = 1;
const READY: i64 = 2;

fn failed(e: rusqlite::Error) -> String {
    format!("{FILE}: {e}")
}

fn version(db: &Connection) -> AppResult<i64> {
    db.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(failed)
}

fn set_version(db: &Connection, version: i64) -> AppResult<()> {
    db.pragma_update(None, "user_version", version).map_err(failed)
}

/// Two steps, so a crash in between never leaves files that are moved but not imported.
fn prepare(db: &mut Connection, root: &Path) -> AppResult<()> {
    let tx = db.transaction_with_behavior(Immediate).map_err(failed)?;
    if version(&tx)? == EMPTY {
        tx.execute_batch(SCHEMA).map_err(failed)?;
        migrate::import(&tx, root).map_err(|e| format!("Data lama belum dipindah ke {FILE}. {e}"))?;
        set_version(&tx, IMPORTED)?;
    }
    tx.commit().map_err(failed)?;
    let tx = db.transaction_with_behavior(Immediate).map_err(failed)?;
    if version(&tx)? == IMPORTED {
        migrate::move_old_files(root)?;
        set_version(&tx, READY)?;
    }
    tx.commit().map_err(failed)
}

/// For reading. Changes go through `change`.
pub fn open(root: &Path) -> AppResult<Connection> {
    let dir = root.join("data");
    match fs::create_dir(&dir) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(format!("Tidak bisa membuat {}: {e}", dir.display())),
        _ => {}
    }
    let mut db = Connection::open(dir.join(FILE)).map_err(failed)?;
    db.busy_timeout(std::time::Duration::from_secs(5)).map_err(failed)?;
    db.pragma_update(None, "foreign_keys", true).map_err(failed)?;
    if version(&db)? < READY {
        prepare(&mut db, root)?;
    }
    if version(&db)? > READY {
        return Err(format!("{FILE} dibuat oleh Steady yang lebih baru. Pasang versi terbarunya dulu."));
    }
    db.execute_batch(ADDED).map_err(failed)?;
    if !rows(&db, "SELECT id FROM chat", (), |_| Ok(()))?.is_empty() {
        let tx = db.transaction_with_behavior(Immediate).map_err(failed)?;
        tx.execute_batch(MOVE_CHAT).map_err(failed)?;
        tx.commit().map_err(failed)?;
    }
    if let Some(f) = migrate::old_file(root) {
        return Err(format!(
            "data/{f} muncul lagi, mungkin ditulis Steady versi lama yang masih berjalan. Tutup versi lama itu, pindahkan filenya dari data/, lalu catat ulang isinya yang belum ada."
        ));
    }
    Ok(db)
}

/// One copy per day, made before that day's first change.
fn back_up(root: &Path, db: &Connection) -> AppResult<()> {
    let dir = root.join("data/backups");
    let target = dir.join(format!("{FILE}.{}", chrono::Local::now().format("%Y%m%d")));
    if target.exists() {
        return Ok(());
    }
    let fail = |e: String| format!("Gagal membuat cadangan {FILE}, jadi data tidak diubah: {e}");
    fs::create_dir_all(&dir).map_err(|e| fail(e.to_string()))?;
    let _lock = files::lock(root)?;
    if target.exists() {
        return Ok(()); // made by another process while this one waited
    }
    // Left behind by a crash. SQLite refuses to write into a file that already has content.
    let tmp = dir.join(format!(".{FILE}.tmp"));
    let _ = fs::remove_file(&tmp);
    db.execute("VACUUM INTO ?1", [tmp.to_string_lossy()]).map_err(|e| fail(e.to_string()))?;
    fs::rename(&tmp, &target).map_err(|e| fail(e.to_string()))?;

    let mut copies: Vec<_> = files::folder_entries(&dir)?
        .into_iter()
        .filter(|p| files::file_name(p).strip_prefix("steady.db.").is_some_and(|d| d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit())))
        .collect();
    copies.sort();
    for old in &copies[..copies.len().saturating_sub(BACKUPS_KEPT)] {
        fs::remove_file(old).map_err(|e| fail(e.to_string()))?;
    }
    Ok(())
}

/// Runs `f` in one transaction. If it fails, nothing is changed.
pub fn change<T>(root: &Path, f: impl FnOnce(&Connection) -> AppResult<T>) -> AppResult<T> {
    let mut db = open(root)?;
    back_up(root, &db)?;
    let tx = db.transaction_with_behavior(Immediate).map_err(failed)?;
    let result = f(&tx)?;
    tx.commit().map_err(failed)?;
    Ok(result)
}

pub fn rows<T>(db: &Connection, sql: &str, params: impl Params, f: impl FnMut(&Row) -> rusqlite::Result<T>) -> AppResult<Vec<T>> {
    let mut query = db.prepare(sql).map_err(failed)?;
    let rows = query.query_map(params, f).and_then(|rows| rows.collect());
    rows.map_err(failed)
}

/// Returns the number of changed rows.
pub fn execute(db: &Connection, sql: &str, params: impl Params) -> AppResult<usize> {
    db.execute(sql, params).map_err(failed)
}

/// For changing one row by its id.
pub fn execute_one(db: &Connection, sql: &str, params: impl Params) -> AppResult<()> {
    match execute(db, sql, params)? {
        0 => Err("Catatan itu sudah tidak ada. Muat ulang daftarnya dulu.".into()),
        _ => Ok(()),
    }
}
