//! Presentation practice (data/presentations.csv): time, weekly focus, and one thing to fix.
use crate::files::AppResult;
use crate::records::{monday, read_csv, write_csv};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// In the order of "Public speaking" in README.md.
pub const FOCUSES: [&str; 5] = ["alur", "gugup", "slide", "suara dan gestur", "tanya jawab"];
pub const TARGET_MINUTES: [u32; 3] = [3, 5, 10];
const FILE: &str = "data/presentations.csv";
const HEADER: [&str; 6] = ["date", "topic", "focus", "target_minutes", "seconds", "fix"];

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Practice {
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
    let mut practices: Vec<Practice> = read_csv(&root.join(FILE), &HEADER)?;
    if let Some(i) = practices.iter().position(|p| !FOCUSES.contains(&p.focus.as_str())) {
        return Err(format!("presentations.csv baris {}: fokus \"{}\" tidak dikenal.", i + 2, practices[i].focus));
    }
    practices.reverse();
    practices.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(Presentations { focus: weekly_focus(practices.first(), today), focuses: FOCUSES, practices })
}

pub fn add(root: &Path, form: PracticeForm, today: NaiveDate) -> AppResult<()> {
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
    let mut all: Vec<Practice> = read_csv(&root.join(FILE), &HEADER)?;
    all.push(Practice { date: today, topic, focus: form.focus, target_minutes: form.target_minutes, seconds: form.seconds, fix });
    write_csv(root, &root.join(FILE), &all)
}
