//! Weekly review in minggu/YYYY-MM-DD.md, following minggu/template.md.
use crate::files::{read, read_optional, create_new, AppResult};
use crate::records::monday;
use chrono::{Datelike, Days, NaiveDate, Weekday};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Default)]
pub struct ReviewForm {
    pub video: Option<bool>,
    pub video_fix: String,
    pub commit: Option<bool>,
    pub commit_summary: String,
    pub reports_on_time: Option<u32>,
    pub reports_total: Option<u32>,
    pub hours: Option<f64>,
    pub block_overrides: Option<u32>,
    pub procrastination: String,
    pub unclear_topics: String,
    pub next_change: String,
    pub minimum: bool,
}

/// Fills in the template. Empty answers stay as they are in the template.
pub fn fill_template(template: &str, t: NaiveDate, i: &ReviewForm) -> AppResult<String> {
    let yes_no = |v: Option<bool>| match v {
        Some(true) => "ada",
        Some(false) => "tidak",
        None => "ada / tidak",
    };
    let number = |v: Option<u32>| v.map_or("_".into(), |n| n.to_string());
    let one_line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let hours = i.hours.map_or(String::new(), |h| format!("{h} jam").replace('.', ","));
    if let (Some(a), Some(b)) = (i.reports_on_time, i.reports_total) {
        if a > b {
            return Err("Laporan selesai H-2 tidak boleh lebih banyak dari jumlah laporan.".into());
        }
    }
    let replacements = [
        ("# Evaluasi minggu YYYY-MM-DD", format!("# Evaluasi minggu {t}")),
        (
            "- Video latihan: ada / tidak. Satu hal yang diperbaiki:",
            format!("- Video latihan: {}. Satu hal yang diperbaiki: {}", yes_no(i.video), one_line(&i.video_fix)),
        ),
        (
            "- Commit kode: ada / tidak. Yang dibuat:",
            format!("- Commit kode: {}. Yang dibuat: {}", yes_no(i.commit), one_line(&i.commit_summary)),
        ),
        (
            "- Laporan selesai H-2: _ dari _",
            format!("- Laporan selesai H-2: {} dari {}", number(i.reports_on_time), number(i.reports_total)),
        ),
        ("- Jam belajar kira-kira:", format!("- Jam belajar kira-kira: {hours}")),
        ("- Blokir aplikasi dibuka: _ kali", format!("- Blokir aplikasi dibuka: {} kali", number(i.block_overrides))),
        ("- Yang paling membuat menunda:", format!("- Yang paling membuat menunda: {}", one_line(&i.procrastination))),
        ("- Materi yang belum paham:", format!("- Materi yang belum paham: {}", one_line(&i.unclear_topics))),
        (
            "- Satu perubahan untuk minggu depan:",
            format!("- Satu perubahan untuk minggu depan: {}", one_line(&i.next_change)),
        ),
        (
            "- Minggu depan: normal / minimum",
            format!("- Minggu depan: {}", if i.minimum { "minimum" } else { "normal" }),
        ),
    ];
    let mut lines: Vec<String> = template.lines().map(String::from).collect();
    for (old, new) in replacements {
        let b = lines
            .iter_mut()
            .find(|b| b.trim_end() == old)
            .ok_or(format!("minggu/template.md berubah: baris \"{old}\" tidak ditemukan."))?;
        *b = new.trim_end().into();
    }
    Ok(lines.join("\n") + "\n")
}

pub fn read_date(root: &Path, t: NaiveDate) -> AppResult<Option<String>> {
    read_optional(&root.join(format!("minggu/{t}.md")))
}

pub fn save(root: &Path, t: NaiveDate, i: &ReviewForm) -> AppResult<()> {
    let text = fill_template(&read(&root.join("minggu/template.md"))?, t, i)?;
    create_new(&root.join(format!("minggu/{t}.md")), text.as_bytes())
}

/// The schedule has the review on Saturday, and it still counts for the next week on Sunday.
pub fn is_due(root: &Path, t: NaiveDate) -> AppResult<bool> {
    Ok(match t.weekday() {
        Weekday::Sat => read_date(root, t)?.is_none(),
        Weekday::Sun => read_date(root, t)?.is_none() && read_date(root, t - Days::new(1))?.is_none(),
        _ => false,
    })
}

/// Did the last review of the previous week choose "minimum"?
pub fn is_minimum_week(root: &Path, t: NaiveDate) -> AppResult<bool> {
    let week_start = monday(t);
    for i in 1..=7 {
        if let Some(text) = read_date(root, week_start - Days::new(i))? {
            return Ok(text
                .lines()
                .filter_map(|b| b.strip_prefix("- Minggu depan:"))
                .any(|v| v.trim().to_lowercase().starts_with("minimum")));
        }
    }
    Ok(false)
}
