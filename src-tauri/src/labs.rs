//! Lab days and which labs had their data processed.
use crate::db;
use crate::files::AppResult;
use crate::materials;
use crate::plan::{prep_end, DAYS};
use chrono::{Datelike, Days, NaiveDate};
use serde::Serialize;
use std::path::Path;

struct LabDay {
    folder: String,
    day: String,
    /// Labs before this date are never asked about.
    since: NaiveDate,
}

#[derive(Serialize, Debug)]
pub struct Lab {
    pub folder: String,
    pub name: String,
    pub day: Option<String>,
    pub since: Option<NaiveDate>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct DueLab {
    pub folder: String,
    pub name: String,
    pub date: NaiveDate,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct MarkedLab {
    pub folder: String,
    pub name: String,
    pub date: NaiveDate,
    /// false = there was no lab that day.
    pub processed: bool,
}

fn lab_days(root: &Path) -> AppResult<Vec<LabDay>> {
    db::rows(&db::open(root)?, "SELECT folder, day, since FROM lab_days", (), |r| Ok(LabDay { folder: r.get(0)?, day: r.get(1)?, since: r.get(2)? }))
}

/// Every praktikum folder in semester_4/, with its lab day if one is set.
pub fn list(root: &Path) -> AppResult<Vec<Lab>> {
    let days = lab_days(root)?;
    Ok(materials::list(root)?
        .into_iter()
        .filter(|c| c.folder.starts_with("praktikum"))
        .map(|c| {
            let set = days.iter().find(|l| l.folder == c.folder);
            Lab { day: set.map(|l| l.day.clone()), since: set.map(|l| l.since), folder: c.folder, name: c.name }
        })
        .collect())
}

/// `None` removes the lab day. Reminders start today, or when classes start if that is later.
pub fn set_day(root: &Path, folder: &str, day: Option<String>, today: NaiveDate) -> AppResult<()> {
    if !list(root)?.iter().any(|l| l.folder == folder) {
        return Err(format!("Praktikum \"{folder}\" tidak ditemukan di semester_4/."));
    }
    let Some(day) = day else {
        return db::change(root, |tx| db::execute(tx, "DELETE FROM lab_days WHERE folder = ?1", [folder]).map(drop));
    };
    if !DAYS.contains(&day.as_str()) {
        return Err(format!("Hari \"{day}\" tidak dikenal."));
    }
    let since = today.max(prep_end() + Days::new(1));
    // Choosing the same day again keeps its start date.
    let sql = "INSERT INTO lab_days (folder, day, since) VALUES (?1, ?2, ?3)
        ON CONFLICT (folder) DO UPDATE SET day = excluded.day, since = excluded.since WHERE day <> excluded.day";
    db::change(root, |tx| db::execute(tx, sql, (folder, day, since)).map(drop))
}

/// Labs from today or the past six days whose data still has to be processed. Oldest first.
pub fn due(root: &Path, today: NaiveDate) -> AppResult<Vec<DueLab>> {
    let log: Vec<(String, NaiveDate)> = db::rows(&db::open(root)?, "SELECT folder, date FROM lab_log", (), |r| Ok((r.get(0)?, r.get(1)?)))?;
    let mut due: Vec<_> = lab_days(root)?
        .into_iter()
        .filter_map(|l| {
            let day = DAYS.iter().position(|d| *d == l.day)? as u64;
            let date = today - Days::new((today.weekday().num_days_from_monday() as u64 + 7 - day) % 7);
            let open = date >= l.since && !log.iter().any(|(folder, day)| *folder == l.folder && *day == date);
            open.then(|| DueLab { name: materials::course_name(&l.folder), folder: l.folder, date })
        })
        .collect();
    due.sort_by_key(|d| d.date);
    Ok(due)
}

pub fn mark(root: &Path, folder: String, date: NaiveDate, processed: bool, today: NaiveDate) -> AppResult<()> {
    if !due(root, today)?.iter().any(|d| d.folder == folder && d.date == date) {
        return Err("Praktikum itu tidak sedang menunggu diolah.".into());
    }
    db::change(root, |tx| db::execute(tx, "INSERT INTO lab_log (folder, date, processed) VALUES (?1, ?2, ?3)", (folder, date, processed)).map(drop))
}

/// Marks from today or the past six days. Older ones would not come back as due, so there is nothing to undo.
pub fn marked(root: &Path, today: NaiveDate) -> AppResult<Vec<MarkedLab>> {
    let sql = "SELECT folder, date, processed FROM lab_log WHERE date BETWEEN ?1 AND ?2 ORDER BY date";
    db::rows(&db::open(root)?, sql, (today - Days::new(6), today), |r| {
        let folder: String = r.get(0)?;
        Ok(MarkedLab { name: materials::course_name(&folder), folder, date: r.get(1)?, processed: r.get(2)? })
    })
}

pub fn unmark(root: &Path, folder: &str, date: NaiveDate) -> AppResult<()> {
    db::change(root, |tx| db::execute_one(tx, "DELETE FROM lab_log WHERE folder = ?1 AND date = ?2", (folder, date)))
}
