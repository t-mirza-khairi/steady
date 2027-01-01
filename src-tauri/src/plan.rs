//! The schedule in the database: one list of blocks per weekday, and one per date that has its own.
//! Also what is still read from Markdown: the README's minimum version and the diagnostic test's topics.
use crate::assignments::cells;
use crate::files::{read, AppResult};
use crate::{db, migrate, records};
use chrono::{Datelike, Days, NaiveDate, NaiveTime, Timelike};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

pub const DAYS: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"];

/// The weekly schedule does not apply before this date.
pub fn prep_start() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()
}

pub fn prep_end() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 17).unwrap()
}

pub fn weekday(t: NaiveDate) -> &'static str {
    DAYS[t.weekday().num_days_from_monday() as usize]
}

/// One planned activity. Unknown fields are refused, so the permission card never leaves one out.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub name: String,
    /// `None` = not part of the target (weekly review and spare report time).
    pub category: Option<String>,
    pub start: NaiveTime,
    pub minutes: u32,
    pub first_step: Option<String>,
    pub done_when: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct Today {
    pub date: NaiveDate,
    pub day: &'static str,
    pub focus: String,
    pub day_off: bool,
    pub first_step: Option<String>,
    pub blocks: Vec<Block>,
    pub start: Option<NaiveTime>,
    /// The README's minimum version, when this week is marked as minimum.
    pub minimum: Option<Vec<String>>,
}

/// Blocks per day, in order of time. The key is a weekday or a date, and a date replaces its weekday. No blocks = a day off.
#[derive(Serialize, Debug)]
pub struct Schedule {
    /// Goes up with every change. Sent back when saving, so an outdated page cannot undo another change.
    pub revision: i64,
    pub days: BTreeMap<String, Vec<Block>>,
}

impl Schedule {
    pub fn blocks(&self, t: NaiveDate) -> &[Block] {
        let weekly = || self.days.get(weekday(t)).filter(|_| t >= prep_start());
        self.days.get(&t.to_string()).or_else(weekly).map_or(&[], Vec::as_slice)
    }
}

/// `None` until the Markdown files are imported.
fn revision(db: &Connection) -> AppResult<Option<i64>> {
    Ok(db::rows(db, "SELECT revision FROM schedule", (), |r| r.get(0))?.pop())
}

/// Replaces a whole day. `blocks` is `null` to let a date follow the weekly schedule again.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct DayChange {
    pub day: String,
    pub blocks: Option<Vec<Block>>,
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn minute(t: NaiveTime) -> u32 {
    t.hour() * 60 + t.minute()
}

/// "09.00-10.30"
fn hours(b: &Block) -> String {
    let end = minute(b.start) + b.minutes;
    format!("{}-{:02}.{:02}", b.start.format("%H.%M"), end / 60, end % 60)
}

/// The blocks in order of time and without stray spaces, or why they cannot be a day's schedule.
fn check_blocks(tx: &Connection, day: &str, blocks: &[Block]) -> AppResult<Vec<Block>> {
    let mut blocks = blocks.to_vec();
    for b in &mut blocks {
        b.name = one_line(&b.name);
        b.start = b.start.with_second(0).unwrap();
        for text in [&mut b.first_step, &mut b.done_when] {
            *text = text.as_deref().map(one_line).filter(|t| !t.is_empty());
        }
        if b.name.is_empty() {
            return Err(format!("Jadwal {day}: isi nama kegiatannya."));
        }
        if !(5..=720).contains(&b.minutes) {
            return Err(format!("Jadwal {day}: durasi {} harus 5 sampai 720 menit, bukan {}.", b.name, b.minutes));
        }
        if minute(b.start) + b.minutes > 24 * 60 {
            return Err(format!("Jadwal {day}: {} {} melewati tengah malam.", b.name, hours(b)));
        }
        if let Some(category) = &b.category {
            records::check_category(tx, category)?;
        }
    }
    blocks.sort_by_key(|b| b.start);
    for pair in blocks.windows(2) {
        if minute(pair[0].start) + pair[0].minutes > minute(pair[1].start) {
            return Err(format!("Jadwal {day} bertabrakan: {} {} dan {} {}.", pair[0].name, hours(&pair[0]), pair[1].name, hours(&pair[1])));
        }
    }
    Ok(blocks)
}

fn write_day(tx: &Connection, day: &str, blocks: Option<&[Block]>) -> AppResult<()> {
    db::execute(tx, "DELETE FROM schedule_days WHERE day = ?1", [day])?;
    let Some(blocks) = blocks else { return Ok(()) };
    db::execute(tx, "INSERT INTO schedule_days (day) VALUES (?1)", [day])?;
    let sql = "INSERT INTO schedule_blocks (day, start, minutes, name, category, first_step, done_when) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
    for b in check_blocks(tx, day, blocks)? {
        db::execute(tx, sql, (day, b.start, b.minutes, b.name, b.category, b.first_step, b.done_when))?;
    }
    Ok(())
}

/// Saves every change or none. `revision` is the one the changes are based on.
pub fn save(root: &Path, revision: i64, changes: Vec<DayChange>) -> AppResult<()> {
    if changes.is_empty() {
        return Err("Belum ada hari yang diubah.".into());
    }
    schedule(root)?; // imports the Markdown files first
    db::change(root, |tx| {
        if self::revision(tx)? != Some(revision) {
            return Err("Jadwal sudah berubah sejak dibuka. Buka lagi jadwalnya, lalu ulangi perubahannya.".into());
        }
        let mut seen = HashSet::new();
        for c in &changes {
            let date = c.day.parse::<NaiveDate>().ok();
            if date.is_none() && !DAYS.contains(&c.day.as_str()) {
                return Err(format!("Hari \"{}\" tidak dikenal.", c.day));
            }
            if date.is_none() && c.blocks.is_none() {
                return Err(format!("Jadwal {} tidak bisa dikosongkan begitu saja. Tandai libur kalau tidak ada kegiatan.", c.day));
            }
            let day = date.map_or(c.day.clone(), |t| t.to_string());
            write_day(tx, &day, c.blocks.as_deref())?;
            if !seen.insert(day) {
                return Err(format!("{} disebut dua kali.", c.day));
            }
        }
        db::execute(tx, "UPDATE schedule SET revision = revision + 1", ()).map(drop)
    })
}

/// The first call imports the Markdown files. If one cannot be read, nothing is imported and the next call tries again.
pub fn schedule(root: &Path) -> AppResult<Schedule> {
    let db = db::open(root)?;
    if revision(&db)?.is_none() {
        let failed = |e| format!("Jadwal belum dipindah ke Steady. {e} Perbaiki filenya dulu.");
        let days = migrate::markdown_schedule(root).map_err(failed)?;
        db::change(root, |tx| {
            if revision(tx)?.is_some() {
                return Ok(()); // imported by another process while this one waited
            }
            db::execute(tx, "INSERT INTO schedule (id, revision) VALUES (1, 1)", ())?;
            days.iter().try_for_each(|(day, blocks)| write_day(tx, day, Some(blocks))).map_err(failed)
        })?;
    }
    // Read first: if a change lands in between, saving with this revision is refused.
    let revision = revision(&db)?.unwrap_or_default();
    let mut days: BTreeMap<String, Vec<Block>> = db::rows(&db, "SELECT day FROM schedule_days", (), |r| Ok((r.get(0)?, vec![])))?.into_iter().collect();
    let sql = "SELECT day, name, category, start, minutes, first_step, done_when FROM schedule_blocks ORDER BY day, start";
    for (day, block) in db::rows(&db, sql, (), |r| {
        Ok((r.get::<_, String>(0)?, Block { name: r.get(1)?, category: r.get(2)?, start: r.get(3)?, minutes: r.get(4)?, first_step: r.get(5)?, done_when: r.get(6)? }))
    })? {
        days.entry(day).or_default().push(block);
    }
    Ok(Schedule { revision, days })
}

pub fn table_rows(text: &str) -> impl Iterator<Item = Vec<String>> + '_ {
    text.lines().filter(|b| b.trim_start().starts_with('|')).map(cells)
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
    let blocks = schedule(root)?.blocks(t).to_vec();
    let names: Vec<_> = blocks.iter().map(|b| b.name.as_str()).collect();
    Ok(Today {
        date: t,
        day: weekday(t),
        focus: if blocks.is_empty() { "Libur".into() } else { names.join(", ") },
        day_off: blocks.is_empty(),
        first_step: blocks.iter().find_map(|b| b.first_step.clone()),
        // A minimum week has no schedule, so nothing starts at a set time.
        start: blocks.first().filter(|_| minimum.is_none()).map(|b| b.start),
        blocks,
        minimum,
    })
}

/// One line per block for the permission card: what the changed days hold now, and what they would hold.
pub fn describe(root: &Path, changes: &[DayChange]) -> AppResult<[Vec<String>; 2]> {
    let lines = |label: &str, blocks: &[Block]| {
        if blocks.is_empty() {
            return vec![format!("{label}: libur")];
        }
        let line = |b: &Block| {
            let extra = |name: &str, text: &Option<String>| text.as_deref().filter(|t| !t.trim().is_empty()).map_or(String::new(), |t| format!(". {name}: {t}"));
            let category = b.category.as_deref().unwrap_or("tanpa kategori");
            format!("{label}, {} ({} menit): {}, {category}{}{}", hours(b), b.minutes, b.name, extra("Langkah pertama", &b.first_step), extra("Selesai kalau", &b.done_when))
        };
        blocks.iter().map(line).collect()
    };
    let schedule = schedule(root)?;
    let (mut now, mut then) = (vec![], vec![]);
    for c in changes {
        let date = c.day.parse::<NaiveDate>().ok();
        let label = date.map_or(format!("Setiap {}", c.day), |t| format!("Hanya {} {t}", weekday(t)));
        now.extend(match (date, schedule.days.get(&date.map_or(c.day.clone(), |t| t.to_string()))) {
            (_, Some(blocks)) => lines(&label, blocks),
            (Some(t), None) => lines(&format!("{} {t} dari jadwal mingguan", weekday(t)), schedule.blocks(t)),
            (None, None) => vec![format!("{}: tidak dikenal", c.day)],
        });
        then.extend(match (date, &c.blocks) {
            (_, Some(blocks)) => lines(&label, blocks),
            (Some(t), None) => {
                // The same call may change the weekday too.
                let changed = changes.iter().find(|c| c.day == weekday(t)).and_then(|c| c.blocks.as_ref());
                let weekly = changed.or(schedule.days.get(weekday(t))).map_or(&[][..], Vec::as_slice);
                lines(&format!("{} {t} kembali ke jadwal mingguan", weekday(t)), weekly)
            }
            (None, None) => vec![format!("{}: tidak dikenal", c.day)],
        });
    }
    Ok([now, then])
}

/// One day's planned blocks. Empty in a minimum week, which has no schedule.
pub fn day_blocks(root: &Path, t: NaiveDate) -> AppResult<Vec<Block>> {
    if crate::review::is_minimum_week(root, t)? {
        return Ok(vec![]);
    }
    Ok(schedule(root)?.blocks(t).to_vec())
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
    let schedule = schedule(root)?;
    for b in (0..7).flat_map(|i| schedule.blocks(monday + Days::new(i))) {
        if let Some(k) = &b.category {
            *h.entry(k.clone()).or_default() += b.minutes;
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
