//! Commands called by the frontend and the MCP server.
use crate::files::{file_name, folder_entries, AppResult};
use crate::{chat, english, gym, labs, materials, office, presentations, records, reminder, review, plan, assignments, widget};
use chrono::{DateTime, Days, Local, NaiveDate, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::Manager;
use tauri_plugin_notification::NotificationExt;

/// ~/Kuliah. STUDY_DIR lets the app run against a copy of the data.
pub fn root() -> PathBuf {
    std::env::var_os("STUDY_DIR").map_or_else(|| std::env::home_dir().expect("no home folder").join("Kuliah"), PathBuf::from)
}

fn local_today() -> NaiveDate {
    Local::now().date_naive()
}

#[tauri::command]
pub fn today() -> AppResult<plan::Today> {
    plan::today(&root(), local_today())
}

#[tauri::command]
pub fn list_schedule() -> AppResult<plan::Schedule> {
    plan::schedule(&root())
}

#[tauri::command]
pub fn save_schedule(revision: i64, changes: Vec<plan::DayChange>) -> AppResult<()> {
    plan::save(&root(), revision, changes)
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
pub fn delete_assignment(index: usize, line: String) -> AppResult<()> {
    assignments::delete(&root(), index, &line)
}

#[tauri::command]
pub fn list_categories() -> AppResult<Vec<String>> {
    records::categories(&root())
}

#[tauri::command]
pub fn add_category(name: String) -> AppResult<()> {
    records::add_category(&root(), &name)
}

#[tauri::command]
pub fn delete_category(name: String) -> AppResult<()> {
    records::delete_category(&root(), &name)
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

/// Newest first, from `since` or from the start.
#[tauri::command]
pub fn list_sessions(since: Option<NaiveDate>) -> AppResult<Vec<records::Session>> {
    let mut all = records::all_sessions(&root())?;
    all.retain(|s| since.is_none_or(|d| s.start.date_naive() >= d));
    all.sort_by_key(|s| std::cmp::Reverse(s.start));
    Ok(all)
}

#[tauri::command]
pub fn update_session(id: i64, category: String, minutes: u32) -> AppResult<()> {
    records::update_session(&root(), id, &category, minutes)
}

#[tauri::command]
pub fn delete_session(id: i64) -> AppResult<()> {
    records::delete_session(&root(), id)
}

/// Saved minutes per category today. Separate from `today`, so an error in the sessions does not hide the plan.
#[tauri::command]
pub fn todays_minutes() -> AppResult<BTreeMap<String, u32>> {
    Ok(records::minutes_by_category(&records::all_sessions(&root())?, local_today(), 1))
}

#[derive(Serialize)]
pub struct Week {
    monday: NaiveDate,
    minutes: BTreeMap<String, u32>,
    target: BTreeMap<String, u32>,
}

#[derive(Serialize)]
pub struct Day {
    date: NaiveDate,
    minutes: u32,
    blocks: Vec<plan::Block>,
    start: Option<NaiveTime>,
}

/// Monday to Sunday of the current week: planned blocks and saved minutes per day.
#[tauri::command]
pub fn week_plan() -> AppResult<Vec<Day>> {
    let root = root();
    let sessions = records::all_sessions(&root)?;
    records::monday(local_today())
        .iter_days()
        .take(7)
        .map(|date| {
            let minutes = records::minutes_by_category(&sessions, date, 1).values().sum();
            let blocks = plan::day_blocks(&root, date)?;
            Ok(Day { date, minutes, start: blocks.first().map(|b| b.start), blocks })
        })
        .collect()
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
pub fn list_materials() -> AppResult<Vec<materials::Course>> {
    materials::list(&root())
}

#[tauri::command]
pub fn open_material(path: String) -> AppResult<()> {
    materials::open(&root(), &path)
}

#[tauri::command(async)]
pub fn read_material(path: String) -> AppResult<tauri::ipc::Response> {
    materials::read(&root(), &path).map(tauri::ipc::Response::new)
}

/// The body is a .docx or .pptx file. The page puts the file name before an error.
#[tauri::command(async)]
pub fn office_text(request: tauri::ipc::Request<'_>) -> AppResult<String> {
    let tauri::ipc::InvokeBody::Raw(content) = request.body() else { return Err("tidak terkirim.".into()) };
    office::text(content)
}

#[derive(Deserialize)]
struct NewMaterial {
    folder: String,
    name: String,
}

/// The body is the file itself; its course folder and name come as JSON in the "material" header.
#[tauri::command(async)]
pub fn add_material(request: tauri::ipc::Request<'_>) -> AppResult<()> {
    let tauri::ipc::InvokeBody::Raw(content) = request.body() else { return Err("Isi file tidak terkirim.".into()) };
    let header = request.headers().get("material").ok_or("Nama file tidak terkirim.")?;
    let m: NewMaterial = serde_json::from_slice(header.as_bytes()).map_err(|e| format!("Nama file tidak terbaca: {e}"))?;
    materials::add(&root(), &m.folder, &m.name, content)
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
pub fn update_score(id: i64, score: records::Score) -> AppResult<()> {
    records::update_score(&root(), id, score)
}

#[tauri::command]
pub fn delete_score(id: i64) -> AppResult<()> {
    records::delete_score(&root(), id)
}

#[tauri::command]
pub fn todays_review() -> AppResult<Option<String>> {
    review::read_date(&root(), local_today())
}

#[tauri::command]
pub fn review_due() -> AppResult<bool> {
    review::is_due(&root(), local_today())
}

#[tauri::command]
pub fn save_review(form: review::ReviewForm) -> AppResult<()> {
    review::save(&root(), local_today(), &form)
}

#[tauri::command]
pub fn list_presentations() -> AppResult<presentations::Presentations> {
    presentations::list(&root(), local_today())
}

#[tauri::command]
pub fn add_presentation(form: presentations::PracticeForm) -> AppResult<()> {
    presentations::add(&root(), form, local_today())
}

/// The body is the video itself; its topic comes as JSON in the "topic" header.
#[tauri::command(async)]
pub fn save_practice_video(request: tauri::ipc::Request<'_>) -> AppResult<()> {
    let tauri::ipc::InvokeBody::Raw(content) = request.body() else { return Err("Isi video tidak terkirim.".into()) };
    let header = request.headers().get("topic").ok_or("Topik video tidak terkirim.")?;
    let topic: String = serde_json::from_slice(header.as_bytes()).map_err(|e| format!("Topik video tidak terbaca: {e}"))?;
    presentations::save_video(&root(), &topic, content, Local::now().naive_local())
}

#[tauri::command(async)]
pub fn analyze_practice(recording: presentations::RecordedPractice) -> AppResult<presentations::Feedback> {
    presentations::analyze(recording)
}

#[tauri::command]
pub fn update_presentation(id: i64, form: presentations::PracticeForm) -> AppResult<()> {
    presentations::update(&root(), id, form)
}

#[tauri::command]
pub fn delete_presentation(id: i64) -> AppResult<()> {
    presentations::delete(&root(), id)
}

#[tauri::command]
pub fn list_labs() -> AppResult<Vec<labs::Lab>> {
    labs::list(&root())
}

#[tauri::command]
pub fn set_lab_day(folder: String, day: Option<String>) -> AppResult<()> {
    labs::set_day(&root(), &folder, day, local_today())
}

#[tauri::command]
pub fn due_labs() -> AppResult<Vec<labs::DueLab>> {
    labs::due(&root(), local_today())
}

#[tauri::command]
pub fn mark_lab(folder: String, date: NaiveDate, processed: bool) -> AppResult<()> {
    labs::mark(&root(), folder, date, processed, local_today())
}

#[tauri::command]
pub fn marked_labs() -> AppResult<Vec<labs::MarkedLab>> {
    labs::marked(&root(), local_today())
}

#[tauri::command]
pub fn unmark_lab(folder: String, date: NaiveDate) -> AppResult<()> {
    labs::unmark(&root(), &folder, date)
}

#[tauri::command]
pub fn english_days() -> AppResult<Vec<english::App>> {
    english::list(&root(), local_today())
}

#[tauri::command]
pub fn mark_english(app: String, date: NaiveDate, done: bool) -> AppResult<()> {
    english::mark(&root(), app, date, done, local_today())
}

#[tauri::command]
pub fn list_gym() -> AppResult<Vec<gym::Exercise>> {
    gym::list(&root())
}

#[tauri::command]
pub fn add_gym_sets(form: gym::SetsForm) -> AppResult<()> {
    gym::add(&root(), form, local_today())
}

#[tauri::command]
pub fn list_gym_sets(exercise: Option<String>) -> AppResult<Vec<gym::Set>> {
    gym::all_sets(&root(), exercise.as_deref())
}

#[tauri::command]
pub fn update_gym_set(id: i64, form: gym::SetForm) -> AppResult<()> {
    gym::update_set(&root(), id, form, local_today())
}

#[tauri::command]
pub fn delete_gym_set(id: i64) -> AppResult<()> {
    gym::delete_set(&root(), id)
}

#[tauri::command]
pub fn list_gym_programs() -> AppResult<Vec<gym::Program>> {
    gym::programs(&root())
}

#[tauri::command]
pub fn save_gym_program(form: gym::ProgramForm) -> AppResult<()> {
    gym::save_program(&root(), form)
}

#[tauri::command]
pub fn delete_gym_program(name: String) -> AppResult<()> {
    gym::delete_program(&root(), &name)
}

/// Only offered over MCP; the window has no page for it.
pub fn rename_exercise(old_name: String, new_name: String) -> AppResult<()> {
    gym::rename_exercise(&root(), &old_name, &new_name)
}

#[tauri::command]
pub fn gym_week() -> AppResult<gym::TrainingWeek> {
    gym::week(&root(), local_today())
}

#[tauri::command]
pub fn set_gym_target(days: u32) -> AppResult<()> {
    gym::set_days_target(&root(), days)
}

#[tauri::command]
pub fn list_body_weights() -> AppResult<Vec<gym::BodyWeight>> {
    gym::body_weights(&root())
}

#[tauri::command]
pub fn add_body_weight(date: NaiveDate, weight: f64) -> AppResult<()> {
    gym::add_body_weight(&root(), date, weight, local_today())
}

#[tauri::command]
pub fn delete_body_weight(date: NaiveDate) -> AppResult<()> {
    gym::delete_body_weight(&root(), date)
}

/// Reminders are only offered over MCP; the window has no page for them.
pub fn list_reminders() -> AppResult<reminder::Reminders> {
    Ok(reminder::Reminders { now: Local::now().naive_local(), reminders: reminder::list(&root())? })
}

pub fn add_reminder(date: NaiveDate, time: NaiveTime, text: String) -> AppResult<()> {
    reminder::add(&root(), date.and_time(time), &text, Local::now().naive_local())
}

pub fn delete_reminder(id: i64) -> AppResult<()> {
    reminder::delete(&root(), id)
}

/// The saved record that `tool` is about to change, for the permission card. `None` if the tool does not take an id.
pub fn describe(tool: &str, id: i64) -> AppResult<Option<String>> {
    let root = root();
    let found = match tool {
        "update_session" | "delete_session" => records::all_sessions(&root)?
            .into_iter()
            .find(|s| s.id == id)
            .map(|s| format!("{}, {}, {} menit", s.start.format("%Y-%m-%d %H.%M"), s.category, s.minutes)),
        "update_score" | "delete_score" => records::all_scores(&root)?
            .into_iter()
            .find(|s| s.id == id)
            .map(|s| format!("{}, {}, {}: {} dari {}", s.date, s.kind, s.topic, s.correct, s.total)),
        "update_presentation" | "delete_presentation" => presentations::list(&root, local_today())?
            .practices
            .into_iter()
            .find(|p| p.id == id)
            .map(|p| format!("{}, {}, fokus {}, {} detik dari {} menit. Perbaiki: {}", p.date, p.topic, p.focus, p.seconds, p.target_minutes, p.fix)),
        "update_gym_set" | "delete_gym_set" => gym::all_sets(&root, None)?
            .into_iter()
            .find(|s| s.id == id)
            .map(|s| format!("{}, {}, {} kg x {}", s.date, s.exercise, s.weight_kg.to_string().replace('.', ","), s.reps)),
        "delete_reminder" => reminder::list(&root)?
            .into_iter()
            .find(|r| r.id == id)
            .map(|r| format!("{}, {}", r.at.format("%Y-%m-%d %H.%M"), r.text)),
        _ => return Ok(None),
    };
    Ok(Some(found.unwrap_or("tidak ditemukan".into())))
}

/// The days that `save_schedule` is about to change, before and after.
pub fn describe_schedule(changes: &[plan::DayChange]) -> AppResult<[Vec<String>; 2]> {
    plan::describe(&root(), changes)
}

/// Shows notifications and keeps the widget current. Checks every half minute, because a single long sleep would drift while the Mac sleeps.
fn remind(app: tauri::AppHandle) {
    let mut last_errors: [String; 4] = Default::default();
    loop {
        match widget::update(&root(), Local::now()) {
            Ok(true) => widget::reload(),
            Ok(false) => {}
            Err(e) => eprintln!("{e}"),
        }
        std::thread::sleep(std::time::Duration::from_secs(30));
        // macOS shows no banner for the app in front, so wait until another app is.
        if app.webview_windows().values().any(|w| w.is_focused().unwrap_or(false)) {
            continue;
        }
        let (root, now) = (root(), Local::now().naive_local());
        let checks = [
            ("Cek Steady hari ini", reminder::take(&root, now)),
            ("Waktunya belajar", reminder::take_start(&root, now)),
            ("Timer masih berjalan", reminder::take_timer(&root, now)),
            ("Pengingat", reminder::take_due(&root, now)),
        ];
        for ((title, result), last_error) in checks.into_iter().zip(&mut last_errors) {
            let body = match result {
                Err(e) if e == *last_error => None,
                Err(e) => {
                    *last_error = e.clone();
                    Some(e)
                }
                Ok(body) => {
                    last_error.clear();
                    body
                }
            };
            if let Some(body) = body {
                // The plugin does not report it when macOS refuses to show a notification.
                if let Err(e) = app.notification().builder().title(title).body(body).show() {
                    eprintln!("Notifikasi gagal: {e}");
                }
            }
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .manage(chat::Chat::default())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app = app.handle().clone();
            std::thread::spawn(move || remind(app));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            today, list_schedule, save_schedule, list_assignments, add_assignment, update_assignment, mark_assignment, delete_assignment, active_session, start_session, save_session,
            discard_session, todays_minutes, week_plan, hours_progress, on_time_progress, output_progress, list_scores, diagnostic_topics, add_scores,
            todays_review, review_due, save_review, list_materials, open_material, read_material, office_text, add_material,
            list_presentations, add_presentation, save_practice_video, analyze_practice, list_labs, set_lab_day, due_labs, mark_lab, list_categories, add_category,
            english_days, mark_english, list_gym, add_gym_sets, list_gym_programs, save_gym_program, delete_gym_program,
            gym_week, set_gym_target, list_body_weights, add_body_weight,
            list_sessions, update_session, delete_session, delete_category, update_score, delete_score, update_presentation, delete_presentation,
            marked_labs, unmark_lab, list_gym_sets, update_gym_set, delete_gym_set, delete_body_weight,
            chat::chat_send, chat::chat_models, chat::chat_answer, chat::chat_stop, chat::chat_reset, chat::chat_list, chat::chat_load, chat::chat_save
        ])
        .run(tauri::generate_context!())
        .expect("aplikasi gagal dibuka");
}
