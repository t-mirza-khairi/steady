//! The table in tugas.md. Rows that are not changed are kept exactly as they are.
use crate::files::{lock, read, write, AppResult};
use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::Path;

const COLUMNS: [&str; 6] =
    ["Mata kuliah", "Tugas", "Deadline asli", "Deadline pribadi", "Langkah pertama (5 menit)", "Status"];
const DONE_COLUMN: &str = "Tanggal selesai";

#[derive(Serialize, Clone, Debug)]
pub struct Assignment {
    /// The original line, used to check that the file has not changed since it was read.
    pub line: String,
    pub index: usize,
    pub course: String,
    pub name: String,
    pub real_deadline: NaiveDate,
    pub personal_deadline: NaiveDate,
    pub first_step: String,
    pub status: String,
    pub done: bool,
    pub done_date: Option<NaiveDate>,
}

#[derive(Deserialize)]
pub struct AssignmentForm {
    pub course: String,
    pub name: String,
    pub real_deadline: NaiveDate,
    pub first_step: String,
}

pub fn personal_deadline(real: NaiveDate) -> NaiveDate {
    real - Days::new(2)
}

/// Splits one Markdown table row; `\|` is read as a plain `|` character.
pub fn cells(line: &str) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut chars = line.trim().strip_prefix('|').unwrap_or(line.trim()).chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => cells.last_mut().unwrap().push(chars.next().unwrap()),
            '|' => cells.push(String::new()),
            _ => cells.last_mut().unwrap().push(c),
        }
    }
    if cells.last().is_some_and(|s| s.trim().is_empty()) {
        cells.pop();
    }
    cells.into_iter().map(|s| s.trim().to_string()).collect()
}

fn table_line(cells: &[&str]) -> String {
    let content: Vec<_> = cells
        .iter()
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ").replace('|', "\\|"))
        .collect();
    format!("| {} |", content.join(" | "))
}

struct Document {
    lines: Vec<String>,
    /// Index of the table's header row; the separator is at +1 and data starts at +2.
    header_row: usize,
    end: usize,
    has_done_column: bool,
}

fn parse(text: &str) -> AppResult<(Document, Vec<Assignment>)> {
    let lines: Vec<String> = text.split('\n').map(String::from).collect();
    let is_table = |b: &String| b.trim_start().starts_with('|');
    let header_row = lines.iter().position(is_table).ok_or("tugas.md: tabel tugas tidak ditemukan.")?;
    let header = cells(&lines[header_row]);
    let has_done_column = header.len() == 7 && header[6] == DONE_COLUMN;
    if header.len() < 6 || header[..6] != COLUMNS || (header.len() > 6 && !has_done_column) {
        return Err(format!("tugas.md baris {}: judul kolom tidak dikenali.", header_row + 1));
    }
    let separator = lines.get(header_row + 1).map(|b| cells(b)).unwrap_or_default();
    if separator.len() != header.len()
        || !separator.iter().all(|s| s.contains('-') && s.chars().all(|c| "-: ".contains(c)))
    {
        return Err(format!("tugas.md baris {}: garis pemisah tabel rusak.", header_row + 2));
    }
    let end = (header_row + 2..lines.len()).find(|&i| !is_table(&lines[i])).unwrap_or(lines.len());
    if let Some(i) = (end..lines.len()).find(|&i| is_table(&lines[i])) {
        return Err(format!("tugas.md baris {}: ada baris tabel yang terpisah dari tabel tugas.", i + 1));
    }

    let mut assignments = vec![];
    for (index, b) in lines[header_row + 2..end].iter().enumerate() {
        let line_no = header_row + 3 + index;
        let mut s = cells(b);
        // `cells` drops an empty last cell, so a row may be one short.
        if s.len() + 1 == header.len() {
            s.push(String::new());
        }
        if s.len() != header.len() && !(has_done_column && s.len() == 6) {
            return Err(format!("tugas.md baris {line_no}: jumlah kolom {} tidak cocok, seharusnya {}.", s.len(), header.len()));
        }
        let parse_date = |t: &str, column: &str| {
            NaiveDate::parse_from_str(t, "%Y-%m-%d")
                .map_err(|_| format!("tugas.md baris {line_no}: {column} \"{t}\" bukan tanggal YYYY-MM-DD."))
        };
        let real = parse_date(&s[2], "deadline asli")?;
        let done_date = match s.get(6).map(String::as_str) {
            None | Some("") | Some("-") => None,
            Some(t) => Some(parse_date(t, "tanggal selesai")?),
        };
        assignments.push(Assignment {
            line: b.clone(),
            index,
            course: s[0].clone(),
            name: s[1].clone(),
            real_deadline: real,
            personal_deadline: personal_deadline(real),
            first_step: s[4].clone(),
            done: s[5].eq_ignore_ascii_case("selesai"),
            status: s[5].clone(),
            done_date,
        });
    }
    Ok((Document { lines, header_row, end, has_done_column }, assignments))
}

pub fn list(root: &Path) -> AppResult<Vec<Assignment>> {
    let (_, mut t) = parse(&read(&root.join("tugas.md"))?)?;
    t.sort_by_key(|t| (t.done, t.real_deadline));
    Ok(t)
}

impl Document {
    fn add_done_column(&mut self) {
        if self.has_done_column {
            return;
        }
        for i in self.header_row..self.end {
            let suffix = match i - self.header_row {
                0 => format!(" {DONE_COLUMN} |"),
                1 => "---|".into(),
                _ => "  |".into(),
            };
            let old = self.lines[i].trim_end();
            let closing = if old.ends_with('|') && !old.ends_with("\\|") { "" } else { " |" };
            self.lines[i] = format!("{old}{closing}{suffix}");
        }
        self.has_done_column = true;
    }
}

fn save(root: &Path, d: Document) -> AppResult<()> {
    let text = d.lines.join("\n");
    parse(&text).map_err(|e| format!("Perubahan dibatalkan, hasilnya tidak terbaca: {e}"))?;
    write(root, &root.join("tugas.md"), &text)
}

fn validate(i: &AssignmentForm) -> AppResult<()> {
    if i.name.trim().is_empty() || i.course.trim().is_empty() {
        return Err("Mata kuliah dan nama tugas harus diisi.".into());
    }
    Ok(())
}

fn format_line(i: &AssignmentForm, status: &str, done_date: Option<NaiveDate>) -> String {
    table_line(&[
        &i.course,
        &i.name,
        &i.real_deadline.to_string(),
        &personal_deadline(i.real_deadline).to_string(),
        &i.first_step,
        status,
        &done_date.map(|t| t.to_string()).unwrap_or_default(),
    ])
}

pub fn add(root: &Path, form: AssignmentForm) -> AppResult<()> {
    validate(&form)?;
    let _lock = lock(root)?;
    let (mut d, _) = parse(&read(&root.join("tugas.md"))?)?;
    d.add_done_column();
    d.lines.insert(d.end, format_line(&form, "belum", None));
    if d.end + 1 == d.lines.len() {
        d.lines.push(String::new());
    }
    save(root, d)
}

fn locate(root: &Path, index: usize, line: &str) -> AppResult<(Document, Assignment)> {
    let (d, t) = parse(&read(&root.join("tugas.md"))?)?;
    let t = t
        .into_iter()
        .nth(index)
        .filter(|t| t.line == line)
        .ok_or("tugas.md sudah berubah di luar aplikasi. Daftar perlu dimuat ulang, lalu coba lagi.")?;
    Ok((d, t))
}

pub fn update(root: &Path, index: usize, line: &str, form: AssignmentForm) -> AppResult<()> {
    validate(&form)?;
    let _lock = lock(root)?;
    let (mut d, t) = locate(root, index, line)?;
    d.add_done_column();
    let i = d.header_row + 2 + index;
    d.lines[i] = format_line(&form, &t.status, t.done_date);
    save(root, d)
}

pub fn mark(root: &Path, index: usize, line: &str, done: bool, today: NaiveDate) -> AppResult<()> {
    let _lock = lock(root)?;
    let (mut d, t) = locate(root, index, line)?;
    d.add_done_column();
    let form = AssignmentForm { course: t.course, name: t.name, real_deadline: t.real_deadline, first_step: t.first_step };
    let i = d.header_row + 2 + index;
    d.lines[i] = format_line(&form, if done { "selesai" } else { "belum" }, done.then_some(today));
    save(root, d)
}

pub fn delete(root: &Path, index: usize, line: &str) -> AppResult<()> {
    let _lock = lock(root)?;
    let (mut d, _) = locate(root, index, line)?;
    d.lines.remove(d.header_row + 2 + index);
    save(root, d)
}

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct OnTime {
    pub on_time: usize,
    pub total: usize,
    /// Done but without a date, so it cannot be judged.
    pub undated: usize,
}

/// Judged: done assignments with a date, and unfinished ones past their personal deadline.
pub fn on_time_stats(assignments: &[Assignment], today: NaiveDate) -> OnTime {
    let mut h = OnTime::default();
    for t in assignments {
        match (t.done, t.done_date) {
            (true, None) => h.undated += 1,
            (true, Some(date)) => {
                h.total += 1;
                h.on_time += (date <= t.personal_deadline) as usize;
            }
            (false, _) => h.total += (t.personal_deadline < today) as usize,
        }
    }
    h
}
