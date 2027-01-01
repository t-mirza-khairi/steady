//! Study sessions, their categories, the running timer, and scores.
use crate::db;
use crate::files::AppResult;
use chrono::{DateTime, Datelike, Days, FixedOffset, Local, NaiveDate, SubsecRound};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Always available.
pub const CATEGORIES: [&str; 5] = ["Matematika", "Laporan", "Teori lain", "Rust", "Video"];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Session {
    pub id: i64,
    pub start: DateTime<FixedOffset>,
    pub end: DateTime<FixedOffset>,
    pub category: String,
    pub minutes: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Score {
    /// Not needed for a new score.
    #[serde(default)]
    pub id: i64,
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

/// The fixed categories, then the ones the user added.
pub fn categories_in(db: &Connection) -> AppResult<Vec<String>> {
    let added = db::rows(db, "SELECT name FROM categories ORDER BY id", (), |r| r.get(0))?;
    Ok(CATEGORIES.map(String::from).into_iter().chain(added).collect())
}

pub fn categories(root: &Path) -> AppResult<Vec<String>> {
    categories_in(&db::open(root)?)
}

pub fn check_category(db: &Connection, category: &str) -> AppResult<()> {
    if categories_in(db)?.iter().any(|c| c == category) { Ok(()) } else { Err(format!("Kategori \"{category}\" tidak dikenal.")) }
}

pub fn add_category(root: &Path, name: &str) -> AppResult<()> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > 24 {
        return Err("Nama kategori harus 1 sampai 24 huruf.".into());
    }
    db::change(root, |tx| {
        if categories_in(tx)?.iter().any(|c| c.to_lowercase() == name.to_lowercase()) {
            return Err(format!("Kategori \"{name}\" sudah ada."));
        }
        db::execute(tx, "INSERT INTO categories (name) VALUES (?1)", [&name]).map(drop)
    })
}

/// Only an added category that no session or schedule uses.
pub fn delete_category(root: &Path, name: &str) -> AppResult<()> {
    if CATEGORIES.contains(&name) {
        return Err(format!("Kategori \"{name}\" bawaan Steady dan tidak bisa dihapus."));
    }
    db::change(root, |tx| {
        let sql = "SELECT 1 FROM sessions WHERE category = ?1 UNION ALL SELECT 1 FROM active_session WHERE category = ?1
            UNION ALL SELECT 1 FROM schedule_blocks WHERE category = ?1";
        let used = db::rows(tx, sql, [name], |_| Ok(()))?;
        if !used.is_empty() {
            return Err(format!("Kategori \"{name}\" sudah dipakai sesi belajar atau jadwal, jadi tidak bisa dihapus."));
        }
        db::execute_one(tx, "DELETE FROM categories WHERE name = ?1", [name])
    })
}

/// In the order they were saved.
pub fn all_sessions(root: &Path) -> AppResult<Vec<Session>> {
    db::rows(&db::open(root)?, "SELECT id, started, ended, category, minutes FROM sessions ORDER BY id", (), |r| {
        Ok(Session { id: r.get(0)?, start: r.get(1)?, end: r.get(2)?, category: r.get(3)?, minutes: r.get(4)? })
    })
}

fn active_in(db: &Connection) -> AppResult<Option<ActiveSession>> {
    let found = db::rows(db, "SELECT started, category FROM active_session", (), |r| Ok(ActiveSession { start: r.get(0)?, category: r.get(1)? }))?;
    Ok(found.into_iter().next())
}

pub fn active_session(root: &Path) -> AppResult<Option<ActiveSession>> {
    active_in(&db::open(root)?)
}

pub fn start(root: &Path, category: String, now: DateTime<Local>) -> AppResult<ActiveSession> {
    db::change(root, |tx| {
        check_category(tx, &category)?;
        if active_in(tx)?.is_some() {
            return Err("Masih ada sesi yang berjalan.".into());
        }
        let b = ActiveSession { start: now.fixed_offset().trunc_subsecs(3), category };
        db::execute(tx, "INSERT INTO active_session (id, started, category) VALUES (1, ?1, ?2)", (b.start, &b.category))?;
        Ok(b)
    })
}

fn stop(db: &Connection) -> AppResult<()> {
    match db::execute(db, "DELETE FROM active_session", ())? {
        0 => Err("Tidak ada sesi yang berjalan.".into()),
        _ => Ok(()),
    }
}

pub fn discard(root: &Path) -> AppResult<()> {
    db::change(root, stop)
}

/// A session cannot be longer than its timer ran.
fn check_minutes(minutes: u32, start: DateTime<FixedOffset>, end: DateTime<FixedOffset>) -> AppResult<()> {
    let max = ((end - start).num_seconds().max(0) as u32).div_ceil(60);
    if minutes < 1 || minutes > max {
        return Err(format!("Durasi harus antara 1 dan {max} menit."));
    }
    Ok(())
}

pub fn save_session(root: &Path, end: DateTime<Local>, minutes: u32) -> AppResult<()> {
    let end = end.fixed_offset();
    db::change(root, |tx| {
        let b = active_in(tx)?.ok_or("Tidak ada sesi yang berjalan.")?;
        check_minutes(minutes, b.start, end)?;
        db::execute(tx, "INSERT INTO sessions (started, ended, category, minutes) VALUES (?1, ?2, ?3, ?4)", (b.start, end, b.category, minutes))?;
        stop(tx)
    })
}

pub fn update_session(root: &Path, id: i64, category: &str, minutes: u32) -> AppResult<()> {
    db::change(root, |tx| {
        check_category(tx, category)?;
        for (start, end) in db::rows(tx, "SELECT started, ended FROM sessions WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))? {
            check_minutes(minutes, start, end)?;
        }
        db::execute_one(tx, "UPDATE sessions SET category = ?2, minutes = ?3 WHERE id = ?1", (id, category, minutes))
    })
}

pub fn delete_session(root: &Path, id: i64) -> AppResult<()> {
    db::change(root, |tx| db::execute_one(tx, "DELETE FROM sessions WHERE id = ?1", [id]))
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

/// In the order they were added.
pub fn all_scores(root: &Path) -> AppResult<Vec<Score>> {
    db::rows(&db::open(root)?, "SELECT id, date, kind, topic, correct, total FROM scores ORDER BY id", (), |r| {
        Ok(Score { id: r.get(0)?, date: r.get(1)?, kind: r.get(2)?, topic: r.get(3)?, correct: r.get(4)?, total: r.get(5)? })
    })
}

fn check_score(s: &Score) -> AppResult<()> {
    if !SCORE_KINDS.contains(&s.kind.as_str()) {
        return Err(format!("Jenis skor \"{}\" tidak dikenal.", s.kind));
    }
    if s.topic.trim().is_empty() || s.total == 0 || s.correct > s.total {
        return Err(format!("Skor \"{}\" tidak valid: {}/{}.", s.topic, s.correct, s.total));
    }
    Ok(())
}

pub fn add_scores(root: &Path, new: Vec<Score>) -> AppResult<()> {
    if new.is_empty() {
        return Err("Belum ada skor yang diisi.".into());
    }
    new.iter().try_for_each(check_score)?;
    db::change(root, |tx| {
        for s in new {
            db::execute(tx, "INSERT INTO scores (date, kind, topic, correct, total) VALUES (?1, ?2, ?3, ?4, ?5)", (s.date, s.kind, s.topic, s.correct, s.total))?;
        }
        Ok(())
    })
}

pub fn update_score(root: &Path, id: i64, s: Score) -> AppResult<()> {
    check_score(&s)?;
    let sql = "UPDATE scores SET date = ?2, kind = ?3, topic = ?4, correct = ?5, total = ?6 WHERE id = ?1";
    db::change(root, |tx| db::execute_one(tx, sql, (id, s.date, s.kind, s.topic, s.correct, s.total)))
}

pub fn delete_score(root: &Path, id: i64) -> AppResult<()> {
    db::change(root, |tx| db::execute_one(tx, "DELETE FROM scores WHERE id = ?1", [id]))
}
