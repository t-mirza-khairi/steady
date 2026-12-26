//! Lab days (data/lab-days.csv) and which labs had their data processed (data/lab-log.csv).
use crate::files::{write, AppResult};
use crate::materials;
use crate::plan::{prep_end, DAYS};
use crate::records::{read_csv, write_csv};
use chrono::{Datelike, Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::Path;

const DAYS_FILE: &str = "data/lab-days.csv";
const DAYS_HEADER: [&str; 3] = ["folder", "day", "since"];
const LOG_FILE: &str = "data/lab-log.csv";
const LOG_HEADER: [&str; 3] = ["folder", "date", "processed"];

#[derive(Serialize, Deserialize)]
struct LabDay {
    folder: String,
    day: String,
    /// Labs before this date are never asked about.
    since: NaiveDate,
}

#[derive(Serialize, Deserialize)]
struct LogEntry {
    folder: String,
    date: NaiveDate,
    /// false = there was no lab that day.
    processed: bool,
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

fn lab_days(root: &Path) -> AppResult<Vec<LabDay>> {
    let l: Vec<LabDay> = read_csv(&root.join(DAYS_FILE), &DAYS_HEADER)?;
    match l.iter().position(|l| !DAYS.contains(&l.day.as_str())) {
        Some(i) => Err(format!("lab-days.csv baris {}: hari \"{}\" tidak dikenal.", i + 2, l[i].day)),
        None => Ok(l),
    }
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
    let mut days = lab_days(root)?;
    if days.iter().any(|l| l.folder == folder && Some(&l.day) == day.as_ref()) {
        return Ok(());
    }
    days.retain(|l| l.folder != folder);
    if let Some(day) = day {
        if !DAYS.contains(&day.as_str()) {
            return Err(format!("Hari \"{day}\" tidak dikenal."));
        }
        days.push(LabDay { folder: folder.into(), day, since: today.max(prep_end() + Days::new(1)) });
    }
    let path = root.join(DAYS_FILE);
    if days.is_empty() {
        // Without rows the CSV writer would leave out the header.
        return write(root, &path, &(DAYS_HEADER.join(",") + "\n"));
    }
    write_csv(root, &path, &days)
}

/// Labs from today or the past six days whose data still has to be processed. Oldest first.
pub fn due(root: &Path, today: NaiveDate) -> AppResult<Vec<DueLab>> {
    let log: Vec<LogEntry> = read_csv(&root.join(LOG_FILE), &LOG_HEADER)?;
    let mut due: Vec<_> = lab_days(root)?
        .into_iter()
        .filter_map(|l| {
            let day = DAYS.iter().position(|d| *d == l.day)? as u64;
            let date = today - Days::new((today.weekday().num_days_from_monday() as u64 + 7 - day) % 7);
            let open = date >= l.since && !log.iter().any(|e| e.folder == l.folder && e.date == date);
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
    let mut log: Vec<LogEntry> = read_csv(&root.join(LOG_FILE), &LOG_HEADER)?;
    log.push(LogEntry { folder, date, processed });
    write_csv(root, &root.join(LOG_FILE), &log)
}
