//! One notification a day about what is still open.
use crate::files::{read_optional, AppResult};
use crate::{assignments, english, labs};
use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use std::fs;
use std::path::Path;

/// Shortly before studying starts.
// shortcut: these times are fixed here, like `startMinute` in the frontend. Change both if the study times change.
fn time(day: Weekday) -> NaiveTime {
    let (h, m) = if day == Weekday::Sun { (8, 30) } else { (18, 30) };
    NaiveTime::from_hms_opt(h, m, 0).unwrap()
}

/// What is still open today, or `None`. A file that cannot be read adds its error and does not hide the rest.
pub fn open_items(root: &Path, today: NaiveDate) -> Option<String> {
    let unused = english::list(root, today).map(|apps| {
        let names: Vec<_> = apps.into_iter().filter(|a| !a.days.contains(&today)).map(|a| a.name).collect();
        (!names.is_empty()).then(|| format!("{} belum hari ini.", names.join(" dan ")))
    });
    let labs = labs::due(root, today).map(|labs| {
        let names: Vec<_> = labs.into_iter().map(|l| l.name).collect();
        (!names.is_empty()).then(|| format!("Olah data: {}.", names.join(", ")))
    });
    let urgent = assignments::list(root).map(|all| {
        // The same limit as `isUrgent` in the frontend.
        let urgent = |a: &assignments::Assignment| !a.done && (a.personal_deadline - today).num_days() <= 3;
        let names: Vec<_> = all.into_iter().filter(urgent).map(|a| a.name).collect();
        (!names.is_empty()).then(|| format!("Tugas mendesak: {}.", names.join(", ")))
    });
    let lines: Vec<_> = [unused, labs, urgent].into_iter().filter_map(|l| l.unwrap_or_else(Some)).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// The open items at the first check after the day's time, and `None` for the rest of that day.
// shortcut: work that turns up after that check waits until tomorrow, check again later if that is ever missed.
pub fn take(root: &Path, now: NaiveDateTime) -> AppResult<Option<String>> {
    let today = now.date();
    let last = root.join("data/last-reminder.txt");
    if now.time() < time(today.weekday()) || read_optional(&last)?.is_some_and(|d| d == today.to_string()) {
        return Ok(None);
    }
    // Not backed up: it is only a date.
    fs::create_dir_all(root.join("data"))
        .and_then(|()| fs::write(&last, today.to_string()))
        .map_err(|e| format!("Gagal menulis {}: {e}", last.display()))?;
    Ok(open_items(root, today))
}
