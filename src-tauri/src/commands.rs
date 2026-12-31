//! Commands called by the frontend and the MCP server.
use crate::files::{file_name, AppResult};
use crate::{chat, records, review, plan, assignments};
use chrono::{DateTime, Days, Local, NaiveDate, TimeZone};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// STUDY_DIR lets the app run against a copy of the data.
pub fn root() -> PathBuf {
    std::env::var_os("STUDY_DIR").map_or_else(|| "/Users/me/Kuliah".into(), PathBuf::from)
}

fn local_today() -> NaiveDate {
    Local::now().date_naive()
}

#[tauri::command]
pub fn today() -> AppResult<plan::Today> {
    plan::today(&root(), local_today())
}

#[tauri::command]
pub fn list_assignments() -> AppResult<Vec<assignments::Assignment>> {
    assignments::list(&root())
}

#[tauri::command]
pub fn add_assignment(form: assignments::AssignmentForm) -> AppResult<()> {
    assignments::add(&root(), form)
}

#[tauri::command]
pub fn update_assignment(index: usize, line: String, form: assignments::AssignmentForm) -> AppResult<()> {
    assignments::update(&root(), index, &line, form)
}

#[tauri::command]
pub fn mark_assignment(index: usize, line: String, done: bool) -> AppResult<()> {
    assignments::mark(&root(), index, &line, done, local_today())
}

#[tauri::command]
pub fn active_session() -> AppResult<Option<records::ActiveSession>> {
    records::active_session(&root())
}

#[tauri::command]
pub fn start_session(category: String) -> AppResult<records::ActiveSession> {
    records::start(&root(), category, Local::now())
}

#[tauri::command]
pub fn save_session(end: DateTime<Local>, minutes: u32) -> AppResult<()> {
    records::save_session(&root(), end, minutes)
}

#[tauri::command]
pub fn discard_session() -> AppResult<()> {
    records::discard(&root())
}

#[derive(Serialize)]
pub struct Week {
    monday: NaiveDate,
    minutes: BTreeMap<String, u32>,
    target: BTreeMap<String, u32>,
}

/// The last eight weeks, no earlier than the week the prep plan starts.
#[tauri::command]
pub fn hours_progress() -> AppResult<Vec<Week>> {
    let root = root();
    let sessions = records::all_sessions(&root)?;
    let this_week = records::monday(local_today());
    let first_week = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
    (0..8)
        .rev()
        .map(|i| this_week - Days::new(7 * i))
        .filter(|s| *s >= first_week)
        .map(|monday| {
            Ok(Week {
                monday,
                minutes: records::weekly_minutes(&sessions, monday),
                target: plan::weekly_target(&root, monday)?,
            })
        })
        .collect()
}

#[tauri::command]
pub fn on_time_progress() -> AppResult<assignments::OnTime> {
    Ok(assignments::on_time_stats(&assignments::list(&root())?, local_today()))
}

#[derive(Serialize)]
pub struct WeeklyOutput {
    video: usize,
    commit: usize,
}

fn folder_entries(p: &Path) -> AppResult<Vec<PathBuf>> {
    std::fs::read_dir(p)
        .and_then(|d| d.map(|e| e.map(|e| e.path())).collect())
        .map_err(|e| format!("Tidak bisa membuka {}: {e}", p.display()))
}

fn count_videos(p: &Path, since: DateTime<Local>) -> AppResult<usize> {
    let mut n = 0;
    for f in folder_entries(p)? {
        if file_name(&f).starts_with('.') {
            continue;
        }
        if f.is_dir() {
            n += count_videos(&f, since)?;
            continue;
        }
        let ext = f.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let modified = f.metadata().and_then(|m| m.modified()).map_err(|e| format!("{}: {e}", f.display()))?;
        n += (["mov", "mp4", "m4v", "mkv", "webm", "avi"].contains(&ext.as_str())
            && DateTime::<Local>::from(modified) >= since) as usize;
    }
    Ok(n)
}

pub fn count_commits(p: &Path, since: DateTime<Local>) -> AppResult<usize> {
    if p.join(".git").exists() {
        let o = Command::new("/usr/bin/git")
            .arg("-C")
            .arg(p)
            .args(["log", "--all", "--format=%H", "--since"])
            .arg(since.to_rfc3339())
            .output()
            .map_err(|e| format!("Git tidak bisa dijalankan: {e}"))?;
        if !o.status.success() {
            return Err(format!("Git di {}: {}", p.display(), String::from_utf8_lossy(&o.stderr).trim()));
        }
        return Ok(String::from_utf8_lossy(&o.stdout).lines().count());
    }
    let mut n = 0;
    for f in folder_entries(p)? {
        if f.is_dir() && !f.is_symlink() && !["target", "node_modules"].contains(&file_name(&f).as_str()) {
            n += count_commits(&f, since)?;
        }
    }
    Ok(n)
}

#[tauri::command]
pub fn output_progress() -> AppResult<WeeklyOutput> {
    let monday = records::monday(local_today()).and_hms_opt(0, 0, 0).unwrap();
    let since = Local.from_local_datetime(&monday).earliest().ok_or("Awal minggu tidak valid.")?;
    Ok(WeeklyOutput { video: count_videos(&root().join("video"), since)?, commit: count_commits(&root().join("rust"), since)? })
}

#[tauri::command]
pub fn list_scores() -> AppResult<Vec<records::Score>> {
    records::all_scores(&root())
}

#[tauri::command]
pub fn diagnostic_topics() -> AppResult<Vec<plan::Topic>> {
    plan::diagnostic_topics(&root())
}

#[tauri::command]
pub fn add_scores(scores: Vec<records::Score>) -> AppResult<()> {
    records::add_scores(&root(), scores)
}

#[tauri::command]
pub fn todays_review() -> AppResult<Option<String>> {
    review::read_date(&root(), local_today())
}

#[tauri::command]
pub fn save_review(form: review::ReviewForm) -> AppResult<()> {
    review::save(&root(), local_today(), &form)
}

pub fn run() {
    tauri::Builder::default()
        .manage(chat::Chat::default())
        .invoke_handler(tauri::generate_handler![
            today, list_assignments, add_assignment, update_assignment, mark_assignment, active_session, start_session, save_session,
            discard_session, hours_progress, on_time_progress, output_progress, list_scores, diagnostic_topics, add_scores,
            todays_review, save_review, chat::chat_send, chat::chat_answer, chat::chat_reset
        ])
        .run(tauri::generate_context!())
        .expect("aplikasi gagal dibuka");
}
