//! Notifications: once a day about what is still open, when studying starts, when the timer runs too long, and at the times the user chose.
use crate::files::{read_optional, AppResult};
use crate::{assignments, db, english, gym, labs, plan, records, review};
use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use serde::Serialize;
use std::fs;
use std::path::Path;

/// Shortly before studying starts.
// shortcut: these times are fixed here, count back from `plan::study_start` if the study times move much.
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
    let gym = gym::week(root, today).map(|w| {
        let target = w.target.filter(|t| w.days.len() < *t as usize && !w.days.contains(&today));
        target.map(|t| format!("Gym baru {} dari {t} hari minggu ini.", w.days.len()))
    });
    let weight = gym::body_weights(root).map(|all| {
        let recent = all.first().is_some_and(|w| (today - w.date).num_days() < 7);
        (!recent).then(|| "Berat badan belum dicatat seminggu ini.".into())
    });
    // The schedule has the review on Saturday, and it still counts for the next week on Sunday.
    let review = match today.weekday() {
        Weekday::Sat => review::read_date(root, today).map(|r| r.is_none()),
        Weekday::Sun => review::read_date(root, today)
            .and_then(|r| Ok(r.is_none() && review::read_date(root, today.pred_opt().unwrap())?.is_none())),
        _ => Ok(false),
    }
    .map(|open| open.then(|| "Evaluasi mingguan belum diisi.".into()));
    let mut lines: Vec<_> = [unused, labs, urgent, gym, weight, review].into_iter().filter_map(|l| l.unwrap_or_else(Some)).collect();
    // Several checks read the same database, so they can fail with the same error.
    let mut seen = std::collections::HashSet::new();
    lines.retain(|l| seen.insert(l.clone()));
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// True the first time it is called with this key. Not backed up: it only remembers the last notification.
fn is_new(root: &Path, file: &str, key: &str) -> AppResult<bool> {
    let last = root.join("data").join(file);
    if read_optional(&last)?.is_some_and(|k| k == key) {
        return Ok(false);
    }
    fs::create_dir_all(root.join("data"))
        .and_then(|()| fs::write(&last, key))
        .map_err(|e| format!("Gagal menulis {}: {e}", last.display()))?;
    Ok(true)
}

/// The open items at the first check after the day's time, and `None` for the rest of that day.
// shortcut: work that turns up after that check waits until tomorrow, check again later if that is ever missed.
pub fn take(root: &Path, now: NaiveDateTime) -> AppResult<Option<String>> {
    let today = now.date();
    if now.time() < time(today.weekday()) || !is_new(root, "last-reminder.txt", &today.to_string())? {
        return Ok(None);
    }
    Ok(open_items(root, today))
}

/// Today's blocks at the first check after studying starts, unless the timer runs or the planned minutes are done.
pub fn take_start(root: &Path, now: NaiveDateTime) -> AppResult<Option<String>> {
    let today = now.date();
    let Some(start) = plan::blocks_start(root, today)? else { return Ok(None) };
    if now.time() < start || !is_new(root, "last-start-reminder.txt", &today.to_string())? {
        return Ok(None);
    }
    let blocks = plan::day_blocks(root, today)?;
    let planned: u32 = blocks.iter().map(|b| b.minutes).sum();
    let done: u32 = records::minutes_by_category(&records::all_sessions(root)?, today, 1).values().sum();
    if done >= planned || records::active_session(root)?.is_some() {
        return Ok(None);
    }
    let names: Vec<_> = blocks.iter().map(|b| format!("{} {} menit", b.name, b.minutes)).collect();
    Ok(Some(names.join(", ") + "."))
}

/// The running timer once it passes that day's planned minutes (90 on a day without a plan), then every hour.
pub fn take_timer(root: &Path, now: NaiveDateTime) -> AppResult<Option<String>> {
    let Some(session) = records::active_session(root)? else { return Ok(None) };
    let start = session.start.with_timezone(&Local).naive_local();
    let elapsed = (now - start).num_minutes();
    let planned: u32 = plan::day_blocks(root, start.date())?.iter().map(|b| b.minutes).sum();
    let over = elapsed - if planned == 0 { 90 } else { planned as i64 };
    if over < 0 || !is_new(root, "last-timer-reminder.txt", &format!("{} {}", session.start, over / 60))? {
        return Ok(None);
    }
    Ok(Some(format!("{} sudah {} jam {} menit. Simpan sesinya kalau sudah selesai.", session.category, elapsed / 60, elapsed % 60)))
}

/// Set by the user for one moment. Deleted once it is shown.
#[derive(Serialize, Debug, PartialEq)]
pub struct Reminder {
    pub id: i64,
    pub at: NaiveDateTime,
    pub text: String,
}

/// `now` is included because the assistant has no clock.
#[derive(Serialize)]
pub struct Reminders {
    pub now: NaiveDateTime,
    pub reminders: Vec<Reminder>,
}

/// Earliest first.
pub fn list(root: &Path) -> AppResult<Vec<Reminder>> {
    db::rows(&db::open(root)?, "SELECT id, at, text FROM reminders ORDER BY at, id", (), |r| Ok(Reminder { id: r.get(0)?, at: r.get(1)?, text: r.get(2)? }))
}

pub fn add(root: &Path, at: NaiveDateTime, text: &str, now: NaiveDateTime) -> AppResult<()> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return Err("Isi teks pengingat.".into());
    }
    if at <= now {
        return Err(format!("Waktu pengingat sudah lewat. Sekarang {}.", now.format("%Y-%m-%d %H.%M")));
    }
    db::change(root, |tx| db::execute(tx, "INSERT INTO reminders (at, text) VALUES (?1, ?2)", (at, text)).map(drop))
}

pub fn delete(root: &Path, id: i64) -> AppResult<()> {
    db::change(root, |tx| db::execute_one(tx, "DELETE FROM reminders WHERE id = ?1", [id]))
}

/// The reminders whose time has come, which are deleted. One that is late also says when it was meant for.
pub fn take_due(root: &Path, now: NaiveDateTime) -> AppResult<Option<String>> {
    let due: Vec<_> = list(root)?.into_iter().filter(|r| r.at <= now).collect();
    if due.is_empty() {
        return Ok(None);
    }
    db::change(root, |tx| due.iter().try_for_each(|r| db::execute(tx, "DELETE FROM reminders WHERE id = ?1", [r.id]).map(drop)))?;
    let lines: Vec<_> = due
        .into_iter()
        .map(|r| if (now - r.at).num_minutes() < 5 { r.text } else { format!("{} (untuk {})", r.text, r.at.format("%Y-%m-%d %H.%M")) })
        .collect();
    Ok(Some(lines.join("\n")))
}
