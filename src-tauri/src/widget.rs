//! What the desktop widget shows. The widget runs in a sandbox, so it only reads this one file.
use crate::files::{read_optional, AppResult};
use crate::{assignments, plan, records};
use chrono::{DateTime, Days, Local};
use serde::Serialize;
use std::fs;
use std::path::Path;

/// Times are Unix seconds. `src-tauri/widget/SteadyWidget.swift` reads the same fields.
#[derive(Serialize)]
struct Snapshot {
    day: &'static str,
    focus: String,
    first_step: Option<String>,
    minutes: u32,
    /// 0 without a plan: on a day off or in a minimum week.
    planned: u32,
    session: Option<Session>,
    /// Unfinished assignment with the earliest personal deadline, if it is urgent.
    urgent: Option<Urgent>,
    /// The next midnight. After it, the rest is about yesterday.
    until: i64,
}

#[derive(Serialize)]
struct Session {
    start: i64,
    category: String,
}

#[derive(Serialize)]
struct Urgent {
    name: String,
    days_left: i64,
}

fn snapshot(root: &Path, now: DateTime<Local>) -> AppResult<Snapshot> {
    let date = now.date_naive();
    let today = plan::today(root, date)?;
    let midnight = (date + Days::new(1)).and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local);
    Ok(Snapshot {
        day: today.day,
        focus: if today.minimum.is_some() { "Minggu minimum".into() } else { today.focus },
        first_step: today.first_step,
        minutes: records::minutes_by_category(&records::all_sessions(root)?, date, 1).values().sum(),
        planned: plan::day_blocks(root, date)?.iter().map(|b| b.minutes).sum(),
        session: records::active_session(root)?.map(|s| Session { start: s.start.timestamp(), category: s.category }),
        // The same limit as `isUrgent` in the frontend.
        urgent: assignments::list(root)?
            .into_iter()
            .filter(|a| !a.done)
            .map(|a| Urgent { days_left: (a.personal_deadline - date).num_days(), name: a.name })
            .filter(|a| a.days_left <= 3)
            .min_by_key(|a| a.days_left),
        until: midnight.earliest().ok_or("Tengah malam tidak valid.")?.timestamp(),
    })
}

/// Writes data/widget.json as `{"Ok": snapshot}` or `{"Err": message}`. Returns whether it changed.
pub fn update(root: &Path, now: DateTime<Local>) -> AppResult<bool> {
    let file = root.join("data/widget.json");
    let json = serde_json::to_string(&snapshot(root, now)).map_err(|e| e.to_string())?;
    if read_optional(&file)?.is_some_and(|old| old == json) {
        return Ok(false);
    }
    fs::create_dir_all(root.join("data"))
        .and_then(|()| fs::write(&file, json))
        .map_err(|e| format!("Gagal menulis {}: {e}", file.display()))?;
    Ok(true)
}

/// Asks macOS to redraw the widget.
pub fn reload() {
    extern "C" {
        fn reload_widget();
    }
    // SAFETY: defined in widget/reload.swift, takes nothing and returns nothing.
    unsafe { reload_widget() }
}
