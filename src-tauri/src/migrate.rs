//! Moves the CSV files of older versions into the database, once.
use crate::db::execute;
use crate::files::{read_optional, AppResult};
use crate::{english, gym, plan, presentations, records};
use chrono::{DateTime, FixedOffset, NaiveDate};
use rusqlite::Connection;
use serde::de::DeserializeOwned;
use std::fs;
use std::path::Path;

const FILES: [&str; 12] = [
    "categories.csv", "sessions.csv", "active-session.json", "scores.csv", "presentations.csv", "lab-days.csv", "lab-log.csv", "english-log.csv",
    "gym.csv", "gym-programs.csv", "gym-target.csv", "body-weight.csv",
];

/// An old file that is still in data/.
pub fn old_file(root: &Path) -> Option<&'static str> {
    FILES.into_iter().find(|f| root.join("data").join(f).exists())
}

pub fn move_old_files(root: &Path) -> AppResult<()> {
    let dir = root.join("data/csv-lama");
    while let Some(f) = old_file(root) {
        let mut target = dir.join(f);
        if target.exists() {
            target = dir.join(format!("{f}.{}", chrono::Local::now().format("%Y%m%d-%H%M%S%.6f")));
        }
        fs::create_dir_all(&dir)
            .and_then(|()| fs::rename(root.join("data").join(f), target))
            .map_err(|e| format!("Gagal memindahkan data/{f} ke data/csv-lama/: {e}"))?;
    }
    Ok(())
}

/// Gives every row to `add`. An error names the file and the line.
fn each<T: DeserializeOwned>(root: &Path, file: &str, header: &str, mut add: impl FnMut(T) -> AppResult<()>) -> AppResult<()> {
    let Some(text) = read_optional(&root.join("data").join(file))? else { return Ok(()) };
    let mut r = csv::Reader::from_reader(text.as_bytes());
    if r.headers().map_err(|e| format!("{file}: {e}"))?.iter().collect::<Vec<_>>().join(",") != header {
        return Err(format!("{file}: judul kolom harus \"{header}\"."));
    }
    for (i, row) in r.deserialize().enumerate() {
        row.map_err(|e| format!("tidak terbaca ({e})")).and_then(&mut add).map_err(|e| format!("{file} baris {}: {e}", i + 2))?;
    }
    Ok(())
}

fn known(value: &str, all: &[&str]) -> AppResult<()> {
    if all.contains(&value) { Ok(()) } else { Err(format!("\"{value}\" tidak dikenal.")) }
}

pub fn import(db: &Connection, root: &Path) -> AppResult<()> {
    each(root, "categories.csv", "name", |r: (String,)| execute(db, "INSERT INTO categories (name) VALUES (?1)", r).map(drop))?;
    let categories = records::categories_in(db)?;
    let categories: Vec<_> = categories.iter().map(String::as_str).collect();
    each(root, "sessions.csv", "start,end,category,minutes", |r: (DateTime<FixedOffset>, DateTime<FixedOffset>, String, u32)| {
        known(&r.2, &categories)?;
        execute(db, "INSERT INTO sessions (started, ended, category, minutes) VALUES (?1, ?2, ?3, ?4)", r).map(drop)
    })?;
    if let Some(text) = read_optional(&root.join("data/active-session.json"))? {
        let s: records::ActiveSession = serde_json::from_str(&text).map_err(|e| format!("active-session.json tidak terbaca: {e}"))?;
        execute(db, "INSERT INTO active_session (id, started, category) VALUES (1, ?1, ?2)", (s.start, s.category))?;
    }
    each(root, "scores.csv", "date,kind,topic,correct,total", |r: (NaiveDate, String, String, u32, u32)| {
        execute(db, "INSERT INTO scores (date, kind, topic, correct, total) VALUES (?1, ?2, ?3, ?4, ?5)", r).map(drop)
    })?;
    each(root, "presentations.csv", "date,topic,focus,target_minutes,seconds,fix", |r: (NaiveDate, String, String, u32, u32, String)| {
        known(&r.2, &presentations::FOCUSES)?;
        execute(db, "INSERT INTO presentations (date, topic, focus, target_minutes, seconds, fix) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", r).map(drop)
    })?;
    // The old files could hold the same day twice, which counted once.
    each(root, "lab-days.csv", "folder,day,since", |r: (String, String, NaiveDate)| {
        known(&r.1, &plan::DAYS)?;
        execute(db, "INSERT OR IGNORE INTO lab_days (folder, day, since) VALUES (?1, ?2, ?3)", r).map(drop)
    })?;
    each(root, "lab-log.csv", "folder,date,processed", |r: (String, NaiveDate, bool)| {
        execute(db, "INSERT OR IGNORE INTO lab_log (folder, date, processed) VALUES (?1, ?2, ?3)", r).map(drop)
    })?;
    each(root, "english-log.csv", "date,app", |r: (NaiveDate, String)| {
        known(&r.1, &english::APPS)?;
        execute(db, "INSERT OR IGNORE INTO english_log (date, app) VALUES (?1, ?2)", r).map(drop)
    })?;
    each(root, "gym.csv", "date,exercise,weight_kg,reps", |(date, exercise, weight_kg, reps): (NaiveDate, String, f64, u32)| {
        gym::insert_sets(db, date, &exercise, weight_kg, reps, 1)
    })?;
    each(root, "gym-programs.csv", "program,exercise,sets,reps,step_kg", |(program, exercise, sets, reps, step_kg): (String, String, u32, u32, f64)| {
        gym::insert_target(db, &program, &gym::Target { exercise, sets, reps, step_kg })
    })?;
    each(root, "gym-target.csv", "days_per_week", |r: (u32,)| {
        execute(db, "INSERT OR IGNORE INTO gym_target (id, days_per_week) VALUES (1, ?1)", r).map(drop)
    })?;
    each(root, "body-weight.csv", "date,weight_kg", |r: (NaiveDate, f64)| {
        execute(db, "INSERT OR REPLACE INTO body_weights (date, weight_kg) VALUES (?1, ?2)", r).map(drop)
    })
}
