//! Daily focus and weekly targets, read from rencana-persiapan.md and README.md.
use crate::files::{read, AppResult};
use crate::assignments::cells;
use chrono::{Datelike, Days, NaiveDate, NaiveTime};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

pub const DAYS: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"];

pub fn prep_end() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 17).unwrap()
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Block {
    pub name: String,
    pub minutes: u32,
    /// `None` = not part of the target (weekly review and spare report time).
    pub category: Option<&'static str>,
}

#[derive(Serialize, Debug)]
pub struct Today {
    pub date: NaiveDate,
    pub day: &'static str,
    pub focus: String,
    pub day_off: bool,
    pub first_step: Option<String>,
    pub done_when: Option<String>,
    pub blocks: Vec<Block>,
    pub start: Option<NaiveTime>,
    /// The README's minimum version, when this week is marked as minimum.
    pub minimum: Option<Vec<String>>,
}

pub fn category(name: &str) -> Option<&'static str> {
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

fn table_rows(text: &str) -> impl Iterator<Item = Vec<String>> + '_ {
    text.lines().filter(|b| b.trim_start().starts_with('|')).map(cells)
}

struct PrepDay {
    focus: String,
    first_step: String,
    done_when: String,
}

fn prep_day(root: &Path, t: NaiveDate) -> AppResult<PrepDay> {
    let text = read(&root.join("rencana-persiapan.md"))?;
    let iso = t.to_string();
    let b = table_rows(&text)
        .find(|b| b[0] == iso)
        .ok_or(format!("rencana-persiapan.md: tidak ada baris untuk {iso}."))?;
    match <[String; 5]>::try_from(b) {
        Ok([_, _, focus, first_step, done_when]) => Ok(PrepDay { focus, first_step, done_when }),
        Err(b) => Err(format!("rencana-persiapan.md {iso}: jumlah kolom {} seharusnya 5.", b.len())),
    }
}

fn clock_minutes(t: &str) -> Option<u32> {
    let (h, m) = t.split_once('.')?;
    let m = m.parse::<u32>().ok().filter(|m| *m < 60)?;
    Some(h.parse::<u32>().ok()? * 60 + m)
}

/// "Matematika 90 menit" or "09.00-13.00 Rust".
fn parse_block(text: &str) -> Option<Block> {
    let words: Vec<_> = text.split_whitespace().collect();
    let (name, minutes) = match words.as_slice() {
        [name @ .., n, "menit"] => (name, n.parse().ok()?),
        [range, name @ ..] => {
            let (a, b) = range.split_once('-')?;
            (name, clock_minutes(b)?.checked_sub(clock_minutes(a)?)?)
        }
        _ => return None,
    };
    let name = name.join(" ");
    let category = category(&name);
    let mut chars = name.chars();
    let name = chars.next()?.to_uppercase().chain(chars).collect();
    Some(Block { name, minutes, category })
}

fn schedule(root: &Path, t: NaiveDate) -> AppResult<(String, Vec<Block>)> {
    let text = read(&root.join("README.md"))?;
    let day = DAYS[t.weekday().num_days_from_monday() as usize];
    let content = table_rows(&text)
        .find(|b| b.len() == 2 && b[0] == day)
        .ok_or(format!("README.md: jadwal hari {day} tidak ditemukan."))?
        .remove(1);
    let blocks: Vec<_> = content.split(',').filter_map(parse_block).collect();
    if blocks.is_empty() && !content.to_lowercase().contains("libur") {
        return Err(format!("README.md: jadwal {day} \"{content}\" tidak terbaca."));
    }
    Ok((content, blocks))
}

fn minimum_version(root: &Path) -> AppResult<Vec<String>> {
    let text = read(&root.join("README.md"))?;
    let content: Vec<_> = text
        .lines()
        .skip_while(|b| !b.starts_with("## Versi minimum"))
        .skip(1)
        .take_while(|b| !b.starts_with("## "))
        .filter_map(|b| b.strip_prefix("- ").map(String::from))
        .collect();
    if content.is_empty() {
        return Err("README.md: bagian \"Versi minimum\" tidak ditemukan.".into());
    }
    Ok(content)
}

pub fn today(root: &Path, t: NaiveDate) -> AppResult<Today> {
    let minimum = crate::review::is_minimum_week(root, t)?.then(|| minimum_version(root)).transpose()?;
    let day = DAYS[t.weekday().num_days_from_monday() as usize];
    if t <= prep_end() {
        let p = prep_day(root, t)?;
        let day_off = p.focus.eq_ignore_ascii_case("libur");
        let non_empty = |s: String| (s != "-" && !s.is_empty()).then_some(s);
        let blocks: Vec<_> = prep_block(&p.focus, t).into_iter().collect();
        return Ok(Today {
            date: t,
            day,
            start: blocks_start(root, t, &blocks)?,
            blocks,
            focus: p.focus,
            day_off,
            first_step: non_empty(p.first_step),
            done_when: non_empty(p.done_when),
            minimum,
        });
    }
    let (focus, blocks) = schedule(root, t)?;
    let start = blocks_start(root, t, &blocks)?;
    Ok(Today { date: t, day, focus, day_off: blocks.is_empty(), first_step: None, done_when: None, blocks, start, minimum })
}

/// Prep plan: 4 hours on Sunday, 90 minutes on other days, all for that day's first focus.
fn prep_block(focus: &str, t: NaiveDate) -> Option<Block> {
    if focus.eq_ignore_ascii_case("libur") {
        return None;
    }
    let main = focus.split(',').next().unwrap_or(focus);
    let minutes = if t.weekday() == chrono::Weekday::Sun { 240 } else { 90 };
    Some(Block { name: main.into(), minutes, category: category(main) })
}

/// When studying starts: "Senin-Sabtu 20.00-22.30, ..." in README.md, or the Sunday row of its schedule.
pub fn study_start(root: &Path, t: NaiveDate) -> AppResult<NaiveTime> {
    let text = read(&root.join("README.md"))?;
    let range = if t.weekday() == chrono::Weekday::Sun {
        table_rows(&text).find(|b| b.len() == 2 && b[0] == "Minggu").map(|mut b| b.remove(1))
    } else {
        text.lines().find_map(|b| b.strip_prefix("Senin-Sabtu ")).map(String::from)
    };
    range
        .and_then(|r| clock_minutes(r.split_once('-')?.0))
        .and_then(|m| NaiveTime::from_hms_opt(m / 60, m % 60, 0))
        .ok_or("README.md: jam mulai belajar tidak terbaca.".into())
}

/// When a day's blocks start. `None` without blocks, so a day off never needs the time.
pub fn blocks_start(root: &Path, t: NaiveDate, blocks: &[Block]) -> AppResult<Option<NaiveTime>> {
    (!blocks.is_empty()).then(|| study_start(root, t)).transpose()
}

/// One day's planned blocks. Empty before the plan starts and in a minimum week, which has no schedule.
pub fn day_blocks(root: &Path, t: NaiveDate) -> AppResult<Vec<Block>> {
    if t < NaiveDate::from_ymd_opt(2026, 12, 26).unwrap() || crate::review::is_minimum_week(root, t)? {
        Ok(vec![])
    } else if t <= prep_end() {
        Ok(prep_block(&prep_day(root, t)?.focus, t).into_iter().collect())
    } else {
        Ok(schedule(root, t)?.1)
    }
}

/// Target minutes per category for the week starting on `monday`.
pub fn weekly_target(root: &Path, monday: NaiveDate) -> AppResult<BTreeMap<String, u32>> {
    let mut h = BTreeMap::new();
    if crate::review::is_minimum_week(root, monday)? {
        // "2 sesi matematika, masing-masing 25 menit"
        let content = minimum_version(root)?;
        let numbers = content.iter().find(|b| b.contains("sesi matematika")).map(|b| {
            b.split(|c: char| !c.is_ascii_digit()).filter_map(|a| a.parse::<u32>().ok()).collect::<Vec<_>>()
        });
        let Some([sessions, minutes]) = numbers.as_deref() else {
            return Err("README.md: target matematika di versi minimum tidak terbaca.".into());
        };
        h.insert("Matematika".into(), sessions * minutes);
        return Ok(h);
    }
    for i in 0..7 {
        let blocks = day_blocks(root, monday + Days::new(i))?;
        for b in blocks {
            if let Some(k) = b.category {
                *h.entry(k.to_string()).or_default() += b.minutes;
            }
        }
    }
    Ok(h)
}

#[derive(Serialize)]
pub struct Topic {
    pub name: String,
    pub total: u32,
}

/// Reads only the Skor table, so the answer key never appears in the app.
pub fn diagnostic_topics(root: &Path) -> AppResult<Vec<Topic>> {
    let text = read(&root.join("kunci-diagnostik.md"))?;
    let t: Vec<_> = table_rows(&text)
        .filter_map(|b| {
            let (a, z) = b.get(1)?.split_once('-')?;
            let (a, z): (u32, u32) = (a.trim().parse().ok()?, z.trim().parse().ok()?);
            Some(Topic { name: b[0].clone(), total: z.checked_sub(a)? + 1 })
        })
        .collect();
    if t.is_empty() {
        return Err("kunci-diagnostik.md: tabel Skor tidak terbaca.".into());
    }
    Ok(t)
}
