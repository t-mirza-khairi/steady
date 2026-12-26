//! Study sessions (data/sessions.csv), the running timer, and scores (data/scores.csv).
use crate::files::{read_optional, file_name, write, AppResult};
use chrono::{DateTime, Datelike, Days, FixedOffset, Local, NaiveDate, SubsecRound};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Always available. The schedule in README.md is matched to these.
pub const CATEGORIES: [&str; 5] = ["Matematika", "Laporan", "Teori lain", "Rust", "Video"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Session {
    pub start: DateTime<FixedOffset>,
    pub end: DateTime<FixedOffset>,
    pub category: String,
    pub minutes: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Score {
    pub date: NaiveDate,
    /// One of SCORE_KINDS.
    pub kind: String,
    pub topic: String,
    pub correct: u32,
    pub total: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ActiveSession {
    pub start: DateTime<FixedOffset>,
    pub category: String,
}

pub fn read_csv<T: DeserializeOwned>(p: &Path, header: &[&str]) -> AppResult<Vec<T>> {
    let Some(text) = read_optional(p)? else { return Ok(vec![]) };
    let mut r = csv::Reader::from_reader(text.as_bytes());
    if r.headers().map_err(|e| format!("{}: {e}", file_name(p)))? != header {
        return Err(format!("{}: judul kolom harus \"{}\".", file_name(p), header.join(",")));
    }
    r.deserialize()
        .enumerate()
        .map(|(i, b)| b.map_err(|e| format!("{} baris {}: tidak terbaca ({e})", file_name(p), i + 2)))
        .collect()
}

pub fn write_csv<T: Serialize>(root: &Path, p: &Path, rows: &[T]) -> AppResult<()> {
    let mut w = csv::Writer::from_writer(vec![]);
    for b in rows {
        w.serialize(b).map_err(|e| e.to_string())?;
    }
    let text = String::from_utf8(w.into_inner().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    write(root, p, &text)
}

#[derive(Serialize, Deserialize)]
struct NewCategory {
    name: String,
}

fn added_categories(root: &Path) -> AppResult<Vec<NewCategory>> {
    read_csv(&root.join("data/categories.csv"), &["name"])
}

/// The fixed categories, then the ones the user added.
pub fn categories(root: &Path) -> AppResult<Vec<String>> {
    let added = added_categories(root)?.into_iter().map(|c| c.name);
    Ok(CATEGORIES.map(String::from).into_iter().chain(added).collect())
}

pub fn add_category(root: &Path, name: &str) -> AppResult<()> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > 24 {
        return Err("Nama kategori harus 1 sampai 24 huruf.".into());
    }
    if categories(root)?.iter().any(|c| c.to_lowercase() == name.to_lowercase()) {
        return Err(format!("Kategori \"{name}\" sudah ada."));
    }
    let mut added = added_categories(root)?;
    added.push(NewCategory { name });
    write_csv(root, &root.join("data/categories.csv"), &added)
}

pub fn all_sessions(root: &Path) -> AppResult<Vec<Session>> {
    let s: Vec<Session> = read_csv(&root.join("data/sessions.csv"), &["start", "end", "category", "minutes"])?;
    let known = categories(root)?;
    match s.iter().position(|s| !known.contains(&s.category)) {
        Some(i) => Err(format!("sessions.csv baris {}: kategori \"{}\" tidak dikenal.", i + 2, s[i].category)),
        None => Ok(s),
    }
}

fn timer_path(root: &Path) -> PathBuf {
    root.join("data/active-session.json")
}

pub fn active_session(root: &Path) -> AppResult<Option<ActiveSession>> {
    read_optional(&timer_path(root))?
        .map(|t| serde_json::from_str(&t).map_err(|e| format!("active-session.json tidak terbaca: {e}")))
        .transpose()
}

pub fn start(root: &Path, category: String, now: DateTime<Local>) -> AppResult<ActiveSession> {
    if !categories(root)?.contains(&category) {
        return Err(format!("Kategori \"{category}\" tidak dikenal."));
    }
    if active_session(root)?.is_some() {
        return Err("Masih ada sesi yang berjalan.".into());
    }
    all_sessions(root)?; // find a broken file now, not after 90 minutes of studying
    let b = ActiveSession { start: now.fixed_offset().trunc_subsecs(3), category };
    crate::files::create_new(&timer_path(root), &serde_json::to_vec(&b).unwrap())?;
    Ok(b)
}

pub fn discard(root: &Path) -> AppResult<()> {
    std::fs::remove_file(timer_path(root)).map_err(|e| format!("Gagal menghapus sesi berjalan: {e}"))
}

pub fn save_session(root: &Path, end: DateTime<Local>, minutes: u32) -> AppResult<()> {
    let b = active_session(root)?.ok_or("Tidak ada sesi yang berjalan.")?;
    let end = end.fixed_offset();
    let elapsed = (end - b.start).num_seconds();
    let max = (elapsed.max(0) as u32).div_ceil(60);
    if minutes < 1 || minutes > max {
        return Err(format!("Durasi harus antara 1 dan {max} menit."));
    }
    let mut s = all_sessions(root)?;
    // Already recorded if the app died right between the two steps below.
    if !s.iter().any(|s| s.start == b.start) {
        s.push(Session { start: b.start, end, category: b.category, minutes });
        write_csv(root, &root.join("data/sessions.csv"), &s)?;
    }
    discard(root)
}

pub fn monday(t: NaiveDate) -> NaiveDate {
    t - Days::new(t.weekday().num_days_from_monday() as u64)
}

/// Minutes per category for a Monday-Sunday week.
pub fn weekly_minutes(sessions: &[Session], monday: NaiveDate) -> BTreeMap<String, u32> {
    minutes_by_category(sessions, monday, 7)
}

/// Minutes per category for `days` days from `first`. A session counts on its start date.
pub fn minutes_by_category(sessions: &[Session], first: NaiveDate, days: u64) -> BTreeMap<String, u32> {
    let mut h = BTreeMap::new();
    for s in sessions {
        let t = s.start.date_naive();
        if t >= first && t < first + Days::new(days) {
            *h.entry(s.category.clone()).or_default() += s.minutes;
        }
    }
    h
}

pub const SCORE_KINDS: [&str; 3] = ["diagnostic 1", "diagnostic 2", "quiz"];
const SCORE_HEADER: [&str; 5] = ["date", "kind", "topic", "correct", "total"];

pub fn all_scores(root: &Path) -> AppResult<Vec<Score>> {
    read_csv(&root.join("data/scores.csv"), &SCORE_HEADER)
}

pub fn add_scores(root: &Path, new: Vec<Score>) -> AppResult<()> {
    if new.is_empty() {
        return Err("Belum ada skor yang diisi.".into());
    }
    for s in &new {
        if !SCORE_KINDS.contains(&s.kind.as_str()) {
            return Err(format!("Jenis skor \"{}\" tidak dikenal.", s.kind));
        }
        if s.topic.trim().is_empty() || s.total == 0 || s.correct > s.total {
            return Err(format!("Skor \"{}\" tidak valid: {}/{}.", s.topic, s.correct, s.total));
        }
    }
    let mut all = all_scores(root)?;
    all.extend(new);
    write_csv(root, &root.join("data/scores.csv"), &all)
}
