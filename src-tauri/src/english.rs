//! Days on which the English apps were used.
use crate::db;
use crate::files::AppResult;
use crate::records::monday;
use chrono::{Days, NaiveDate};
use serde::Serialize;
use std::path::Path;

pub const APPS: [&str; 2] = ["Duolingo", "Stimuler"];

#[derive(Serialize, Debug)]
pub struct App {
    pub name: &'static str,
    /// The past four weeks, oldest first.
    pub days: Vec<NaiveDate>,
}

pub fn list(root: &Path, today: NaiveDate) -> AppResult<Vec<App>> {
    let db = db::open(root)?;
    let since = today - Days::new(27);
    APPS.into_iter()
        .map(|name| {
            let days = db::rows(&db, "SELECT date FROM english_log WHERE app = ?1 AND date >= ?2 ORDER BY date", (name, since), |r| r.get(0))?;
            Ok(App { name, days })
        })
        .collect()
}

/// Only this week can be changed, up to and including today.
pub fn mark(root: &Path, app: String, date: NaiveDate, done: bool, today: NaiveDate) -> AppResult<()> {
    if !APPS.contains(&app.as_str()) {
        return Err(format!("Aplikasi \"{app}\" tidak dikenal."));
    }
    if date > today || date < monday(today) {
        return Err("Hanya hari di minggu ini, sampai hari ini, yang bisa ditandai.".into());
    }
    let sql = if done { "INSERT OR IGNORE INTO english_log (date, app) VALUES (?1, ?2)" } else { "DELETE FROM english_log WHERE date = ?1 AND app = ?2" };
    db::change(root, |tx| db::execute(tx, sql, (date, app)).map(drop))
}
