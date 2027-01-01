//! Moves the CSV files and the Markdown schedule of older versions into the database, once.
use crate::db::execute;
use crate::files::{read, read_optional, AppResult};
use crate::{english, gym, plan, presentations, records};
use crate::plan::{minute, table_rows, Block};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime};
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

/// The old schedule had no categories, so they come from the words in the name.
fn category(name: &str) -> Option<&'static str> {
    let n = name.to_lowercase();
    let words: Vec<_> = n.split(|c: char| !c.is_alphanumeric()).collect();
    let has = |list: &[&str]| list.iter().any(|d| words.contains(d));
    if has(&["cadangan", "evaluasi"]) {
        None
    } else if has(&["rust"]) {
        Some("Rust")
    } else if has(&["laporan"]) {
        Some("Laporan")
    } else if has(&["video"]) {
        Some("Video")
    } else if has(&[
        "matematika", "tes", "diagnostik", "aljabar", "trigonometri", "turunan", "integral", "kompleks", "vektor",
        "matriks", "numerik", "sinyal",
    ]) {
        Some("Matematika")
    } else {
        Some("Teori lain")
    }
}

fn clock_time(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s, "%H.%M").ok()
}

/// "Matematika 90 menit", which starts at `next`, or "09.00-13.00 Rust". Moves `next` to the block's end.
fn parse_block(text: &str, next: &mut Option<NaiveTime>) -> Option<Block> {
    let words: Vec<_> = text.split_whitespace().collect();
    let (name, start, minutes) = match words.as_slice() {
        [name @ .., n, "menit"] => (name, (*next)?, n.parse().ok()?),
        [range, name @ ..] => {
            let (a, b) = range.split_once('-')?;
            let start = clock_time(a)?;
            let end = if b == "24.00" { 24 * 60 } else { minute(clock_time(b)?) };
            (name, start, end.checked_sub(minute(start))?)
        }
        _ => return None,
    };
    *next = Some(start + chrono::Duration::minutes(minutes.into()));
    let name = name.join(" ");
    let category = category(&name).map(String::from);
    let mut chars = name.chars();
    let name = chars.next()?.to_uppercase().chain(chars).collect();
    Some(Block { name, category, start, minutes, first_step: None, done_when: None })
}

/// The weekly table in README.md, and the prep plan in rencana-persiapan.md as single dates: 4 hours on Sunday, 90 minutes on other days.
/// Fails on the first part it cannot read, so the schedule is never half filled.
pub fn markdown_schedule(root: &Path) -> AppResult<Vec<(String, Vec<Block>)>> {
    let readme = read(&root.join("README.md"))?;
    let weekdays_start = readme
        .lines()
        .find_map(|l| l.strip_prefix("Senin-Sabtu "))
        .and_then(|r| clock_time(r.split_once('-')?.0))
        .ok_or("README.md: jam mulai di baris \"Senin-Sabtu\" tidak terbaca.")?;
    let mut days = vec![];
    for day in plan::DAYS {
        let content = table_rows(&readme).find(|b| b.len() == 2 && b[0] == day).ok_or(format!("README.md: jadwal hari {day} tidak ditemukan."))?.remove(1);
        let mut next = (day != "Minggu").then_some(weekdays_start);
        let mut blocks = vec![];
        for part in content.split(',') {
            match parse_block(part, &mut next) {
                Some(b) => blocks.push(b),
                // "Libur" or "setelah itu libur"
                None if part.split_whitespace().last().is_some_and(|w| w.eq_ignore_ascii_case("libur")) => {}
                None => return Err(format!("README.md: jadwal {day} \"{}\" tidak terbaca.", part.trim())),
            }
        }
        days.push((day.to_string(), blocks));
    }
    let sunday_start = days[6].1.first().map(|b| b.start);

    let prep = read(&root.join("rencana-persiapan.md"))?;
    for t in plan::prep_start().iter_days().take_while(|t| *t <= plan::prep_end()) {
        let row = table_rows(&prep).find(|b| b[0] == t.to_string()).ok_or(format!("rencana-persiapan.md: tidak ada baris untuk {t}."))?;
        let [_, _, focus, first_step, done_when] =
            <[String; 5]>::try_from(row).map_err(|b| format!("rencana-persiapan.md {t}: jumlah kolom {} seharusnya 5.", b.len()))?;
        if focus.eq_ignore_ascii_case("libur") {
            days.push((t.to_string(), vec![]));
            continue;
        }
        let sunday = plan::weekday(t) == "Minggu";
        let start = if sunday { sunday_start.ok_or("README.md: jam mulai hari Minggu tidak terbaca.")? } else { weekdays_start };
        let filled = |s: String| (s != "-" && !s.is_empty()).then_some(s);
        // Only the first focus counted for the target.
        let category = category(focus.split(',').next().unwrap_or(&focus)).map(String::from);
        let minutes = if sunday { 240 } else { 90 };
        days.push((t.to_string(), vec![Block { name: focus, category, start, minutes, first_step: filled(first_step), done_when: filled(done_when) }]));
    }
    Ok(days)
}
