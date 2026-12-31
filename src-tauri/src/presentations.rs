//! Presentation practice: time, weekly focus, and one thing to fix.
use crate::db;
use crate::files::AppResult;
use crate::records::monday;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// In the order of "Public speaking" in README.md.
pub const FOCUSES: [&str; 5] = ["alur", "gugup", "slide", "suara dan gestur", "tanya jawab"];
pub const TARGET_MINUTES: [u32; 3] = [3, 5, 10];

#[derive(Serialize, Clone, Debug)]
pub struct Practice {
    pub id: i64,
    pub date: NaiveDate,
    pub topic: String,
    /// One of FOCUSES.
    pub focus: String,
    pub target_minutes: u32,
    pub seconds: u32,
    /// The one thing to fix next time.
    pub fix: String,
}

#[derive(Deserialize)]
pub struct PracticeForm {
    pub topic: String,
    pub focus: String,
    pub target_minutes: u32,
    pub seconds: u32,
    pub fix: String,
}

#[derive(Serialize)]
pub struct Presentations {
    pub focus: &'static str,
    pub focuses: [&'static str; 5],
    /// Newest first.
    pub practices: Vec<Practice>,
}

/// One focus per week. A week without practice does not skip a focus.
fn weekly_focus(newest: Option<&Practice>, today: NaiveDate) -> &'static str {
    let Some(p) = newest else { return FOCUSES[0] };
    let i = FOCUSES.iter().position(|f| *f == p.focus).unwrap_or(0);
    if monday(p.date) == monday(today) { FOCUSES[i] } else { FOCUSES[(i + 1) % FOCUSES.len()] }
}

pub fn list(root: &Path, today: NaiveDate) -> AppResult<Presentations> {
    let sql = "SELECT id, date, topic, focus, target_minutes, seconds, fix FROM presentations ORDER BY date DESC, id DESC";
    let practices = db::rows(&db::open(root)?, sql, (), |r| {
        Ok(Practice { id: r.get(0)?, date: r.get(1)?, topic: r.get(2)?, focus: r.get(3)?, target_minutes: r.get(4)?, seconds: r.get(5)?, fix: r.get(6)? })
    })?;
    Ok(Presentations { focus: weekly_focus(practices.first(), today), focuses: FOCUSES, practices })
}

/// Checks a form and puts its texts on one line.
fn clean(form: PracticeForm) -> AppResult<PracticeForm> {
    let one_line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let (topic, fix) = (one_line(&form.topic), one_line(&form.fix));
    if topic.is_empty() || fix.is_empty() {
        return Err("Isi topik dan satu hal yang diperbaiki.".into());
    }
    if !FOCUSES.contains(&form.focus.as_str()) {
        return Err(format!("Fokus \"{}\" tidak dikenal.", form.focus));
    }
    if !TARGET_MINUTES.contains(&form.target_minutes) || form.seconds == 0 {
        return Err("Durasi latihan harus 3, 5, atau 10 menit, dan waktunya lebih dari 0 detik.".into());
    }
    Ok(PracticeForm { topic, fix, ..form })
}

pub fn add(root: &Path, form: PracticeForm, today: NaiveDate) -> AppResult<()> {
    let f = clean(form)?;
    let sql = "INSERT INTO presentations (date, topic, focus, target_minutes, seconds, fix) VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
    db::change(root, |tx| db::execute(tx, sql, (today, f.topic, f.focus, f.target_minutes, f.seconds, f.fix)).map(drop))
}

/// The date stays the day it was practised.
pub fn update(root: &Path, id: i64, form: PracticeForm) -> AppResult<()> {
    let f = clean(form)?;
    let sql = "UPDATE presentations SET topic = ?2, focus = ?3, target_minutes = ?4, seconds = ?5, fix = ?6 WHERE id = ?1";
    db::change(root, |tx| db::execute_one(tx, sql, (id, f.topic, f.focus, f.target_minutes, f.seconds, f.fix)))
}

pub fn delete(root: &Path, id: i64) -> AppResult<()> {
    db::change(root, |tx| db::execute_one(tx, "DELETE FROM presentations WHERE id = ?1", [id]))
}
