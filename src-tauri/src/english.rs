//! Days on which the English apps were used (data/english-log.csv).
use crate::files::{write, AppResult};
use crate::records::{monday, read_csv, write_csv};
use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const APPS: [&str; 2] = ["Duolingo", "Stimuler"];
const FILE: &str = "data/english-log.csv";
const HEADER: [&str; 2] = ["date", "app"];

#[derive(Serialize, Deserialize)]
struct Entry {
    date: NaiveDate,
    app: String,
}

#[derive(Serialize, Debug)]
pub struct App {
    pub name: &'static str,
    /// The past four weeks, oldest first.
    pub days: Vec<NaiveDate>,
}

pub fn list(root: &Path, today: NaiveDate) -> AppResult<Vec<App>> {
    let log: Vec<Entry> = read_csv(&root.join(FILE), &HEADER)?;
    if let Some(i) = log.iter().position(|e| !APPS.contains(&e.app.as_str())) {
        return Err(format!("english-log.csv baris {}: aplikasi \"{}\" tidak dikenal.", i + 2, log[i].app));
    }
    let since = today - Days::new(27);
    Ok(APPS
        .into_iter()
        .map(|name| {
            let mut days: Vec<_> = log.iter().filter(|e| e.app == name && e.date >= since).map(|e| e.date).collect();
            days.sort();
            days.dedup();
            App { name, days }
        })
        .collect())
}

/// Only this week can be changed, up to and including today.
pub fn mark(root: &Path, app: String, date: NaiveDate, done: bool, today: NaiveDate) -> AppResult<()> {
    if !APPS.contains(&app.as_str()) {
        return Err(format!("Aplikasi \"{app}\" tidak dikenal."));
    }
    if date > today || date < monday(today) {
        return Err("Hanya hari di minggu ini, sampai hari ini, yang bisa ditandai.".into());
    }
    let path = root.join(FILE);
    let mut log: Vec<Entry> = read_csv(&path, &HEADER)?;
    let before = log.iter().any(|e| e.app == app && e.date == date);
    if before == done {
        return Ok(());
    }
    if done {
        log.push(Entry { date, app });
    } else {
        log.retain(|e| e.app != app || e.date != date);
    }
    if log.is_empty() {
        // Without rows the CSV writer would leave out the header.
        return write(root, &path, &(HEADER.join(",") + "\n"));
    }
    write_csv(root, &path, &log)
}
