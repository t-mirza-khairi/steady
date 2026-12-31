//! Gym sets, programs with a target per exercise, the weekly target, and body weight.
use crate::db;
use crate::files::AppResult;
use crate::records::monday;
use chrono::NaiveDate;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Set {
    pub id: i64,
    pub date: NaiveDate,
    pub exercise: String,
    /// 0 = no added weight.
    pub weight_kg: f64,
    pub reps: u32,
}

#[derive(Deserialize)]
pub struct SetsForm {
    pub date: NaiveDate,
    pub exercise: String,
    pub weight_kg: f64,
    pub reps: u32,
    /// How many identical sets to add.
    pub sets: u32,
}

/// A corrected set.
#[derive(Deserialize)]
pub struct SetForm {
    pub date: NaiveDate,
    pub exercise: String,
    pub weight_kg: f64,
    pub reps: u32,
}

#[derive(Serialize)]
pub struct Exercise {
    pub name: String,
    /// Every set on the last day this exercise was done.
    pub last: Vec<Set>,
    /// The heaviest set, or the one with more reps at the same weight.
    pub best: Set,
    /// The best set of each day, oldest first.
    pub history: Vec<Set>,
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn better(a: &&Set, b: &&Set) -> std::cmp::Ordering {
    a.weight_kg.total_cmp(&b.weight_kg).then(a.reps.cmp(&b.reps))
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Oldest first, and in the order they were added within a day.
fn sets(root: &Path) -> AppResult<Vec<Set>> {
    let sql = "SELECT s.id, s.date, e.name, s.weight_kg, s.reps FROM gym_sets s JOIN exercises e ON e.id = s.exercise_id ORDER BY s.date, s.id";
    db::rows(&db::open(root)?, sql, (), |r| Ok(Set { id: r.get(0)?, date: r.get(1)?, exercise: r.get(2)?, weight_kg: r.get(3)?, reps: r.get(4)? }))
}

/// Every set, or only those of one exercise. Newest day first.
pub fn all_sets(root: &Path, exercise: Option<&str>) -> AppResult<Vec<Set>> {
    let mut all = sets(root)?;
    all.retain(|s| exercise.is_none_or(|e| same_name(&s.exercise, &one_line(e))));
    all.sort_by_key(|s| std::cmp::Reverse(s.date));
    Ok(all)
}

/// Most recently trained first.
pub fn list(root: &Path) -> AppResult<Vec<Exercise>> {
    let sets = sets(root)?;
    let mut exercises: Vec<Exercise> = vec![];
    for s in sets.iter().rev() {
        if exercises.iter().any(|e| same_name(&e.name, &s.exercise)) {
            continue;
        }
        let all: Vec<&Set> = sets.iter().filter(|x| same_name(&x.exercise, &s.exercise)).collect();
        let history: Vec<Set> = all.chunk_by(|a, b| a.date == b.date).map(|day| (*day.iter().copied().max_by(better).unwrap()).clone()).collect();
        exercises.push(Exercise {
            name: s.exercise.clone(),
            last: all.iter().copied().filter(|x| x.date == s.date).cloned().collect(),
            best: history.iter().max_by(better).unwrap().clone(),
            history,
        });
    }
    Ok(exercises)
}

/// The exercise with this name in any capitals. SQLite only ignores capitals for A to Z, so names are compared here.
fn find_exercise(db: &Connection, name: &str) -> AppResult<Option<(i64, String)>> {
    let all: Vec<(i64, String)> = db::rows(db, "SELECT id, name FROM exercises", (), |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(all.into_iter().find(|(_, n)| same_name(n, name)))
}

fn exercise_id(db: &Connection, name: &str) -> AppResult<i64> {
    if let Some((id, _)) = find_exercise(db, name)? {
        return Ok(id);
    }
    db::execute(db, "INSERT INTO exercises (name) VALUES (?1)", [name])?;
    Ok(db.last_insert_rowid())
}

pub fn insert_sets(db: &Connection, date: NaiveDate, exercise: &str, weight_kg: f64, reps: u32, sets: u32) -> AppResult<()> {
    let id = exercise_id(db, exercise)?;
    for _ in 0..sets {
        db::execute(db, "INSERT INTO gym_sets (date, exercise_id, weight_kg, reps) VALUES (?1, ?2, ?3, ?4)", (date, id, weight_kg, reps))?;
    }
    Ok(())
}

/// Returns the exercise name on one line.
fn check_set(date: NaiveDate, exercise: &str, weight_kg: f64, reps: u32, today: NaiveDate) -> AppResult<String> {
    let exercise = one_line(exercise);
    if exercise.is_empty() {
        return Err("Isi nama gerakan.".into());
    }
    if date > today {
        return Err("Tanggal latihan tidak boleh setelah hari ini.".into());
    }
    if !(0.0..=1000.0).contains(&weight_kg) || !(1..=1000).contains(&reps) {
        return Err("Beban harus 0 sampai 1000 kg dan repetisi 1 sampai 1000.".into());
    }
    Ok(exercise)
}

pub fn add(root: &Path, form: SetsForm, today: NaiveDate) -> AppResult<()> {
    let exercise = check_set(form.date, &form.exercise, form.weight_kg, form.reps, today)?;
    if !(1..=20).contains(&form.sets) {
        return Err("Jumlah set harus 1 sampai 20.".into());
    }
    db::change(root, |tx| insert_sets(tx, form.date, &exercise, form.weight_kg, form.reps, form.sets))
}

pub fn update_set(root: &Path, id: i64, form: SetForm, today: NaiveDate) -> AppResult<()> {
    let exercise = check_set(form.date, &form.exercise, form.weight_kg, form.reps, today)?;
    let sql = "UPDATE gym_sets SET date = ?2, exercise_id = ?3, weight_kg = ?4, reps = ?5 WHERE id = ?1";
    db::change(root, |tx| db::execute_one(tx, sql, (id, form.date, exercise_id(tx, &exercise)?, form.weight_kg, form.reps)))
}

pub fn delete_set(root: &Path, id: i64) -> AppResult<()> {
    db::change(root, |tx| db::execute_one(tx, "DELETE FROM gym_sets WHERE id = ?1", [id]))
}

#[derive(Serialize, Deserialize)]
pub struct Target {
    pub exercise: String,
    pub sets: u32,
    /// Repetitions to reach in every set.
    pub reps: u32,
    /// Added to the weight once the target is reached. 0 = never.
    pub step_kg: f64,
}

#[derive(Deserialize)]
pub struct ProgramForm {
    /// The program to replace, or `None` for a new one.
    pub old_name: Option<String>,
    pub name: String,
    pub exercises: Vec<Target>,
}

#[derive(Serialize)]
pub struct NextWeight {
    pub weight_kg: f64,
    /// Whether the last workout reached the target.
    pub reached: bool,
}

#[derive(Serialize)]
pub struct PlannedExercise {
    #[serde(flatten)]
    pub target: Target,
    /// `None` when the exercise was never done.
    pub next: Option<NextWeight>,
}

#[derive(Serialize)]
pub struct Program {
    pub name: String,
    pub exercises: Vec<PlannedExercise>,
}

/// One step above the weight that reached the target, or else the heaviest weight again.
/// One extra heavier set is ignored, but failing two of them means the heavier weight was the real work.
fn next_weight(last: &[Set], target: &Target) -> Option<NextWeight> {
    let reached = |w: &f64| last.iter().filter(|s| s.weight_kg == *w && s.reps >= target.reps).count() >= target.sets as usize
        && last.iter().filter(|s| s.weight_kg > *w).count() < target.sets.min(2) as usize;
    let weights = || last.iter().map(|s| s.weight_kg);
    match weights().filter(reached).max_by(f64::total_cmp) {
        // Rounded, so 40.1 + 1.2 is not shown as 41.300000000000004.
        Some(w) => Some(NextWeight { weight_kg: ((w + target.step_kg) * 1000.0).round() / 1000.0, reached: true }),
        None => weights().max_by(f64::total_cmp).map(|weight_kg| NextWeight { weight_kg, reached: false }),
    }
}

/// Oldest program first.
pub fn programs(root: &Path) -> AppResult<Vec<Program>> {
    let done = list(root)?;
    let sql = "SELECT p.name, e.name, t.sets, t.reps, t.step_kg FROM program_exercises t
        JOIN programs p ON p.id = t.program_id JOIN exercises e ON e.id = t.exercise_id ORDER BY p.id, t.position";
    let rows = db::rows(&db::open(root)?, sql, (), |r| {
        Ok((r.get::<_, String>(0)?, Target { exercise: r.get(1)?, sets: r.get(2)?, reps: r.get(3)?, step_kg: r.get(4)? }))
    })?;
    let mut programs: Vec<Program> = vec![];
    for (name, target) in rows {
        let next = done.iter().find(|e| e.name == target.exercise).and_then(|e| next_weight(&e.last, &target));
        let planned = PlannedExercise { target, next };
        match programs.last_mut().filter(|p| p.name == name) {
            Some(p) => p.exercises.push(planned),
            None => programs.push(Program { name, exercises: vec![planned] }),
        }
    }
    Ok(programs)
}

fn find_program(db: &Connection, name: &str) -> AppResult<Option<i64>> {
    let all: Vec<(i64, String)> = db::rows(db, "SELECT id, name FROM programs", (), |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(all.into_iter().find(|(_, n)| same_name(n, name)).map(|(id, _)| id))
}

/// Adds one exercise at the end of a program. The program is created if it does not exist.
pub fn insert_target(db: &Connection, program: &str, t: &Target) -> AppResult<()> {
    let program = match find_program(db, program)? {
        Some(id) => id,
        None => {
            db::execute(db, "INSERT INTO programs (name) VALUES (?1)", [program])?;
            db.last_insert_rowid()
        }
    };
    let sql = "INSERT INTO program_exercises (program_id, position, exercise_id, sets, reps, step_kg)
        VALUES (?1, (SELECT count(*) FROM program_exercises WHERE program_id = ?1), ?2, ?3, ?4, ?5)";
    db::execute(db, sql, (program, exercise_id(db, &t.exercise)?, t.sets, t.reps, t.step_kg)).map(drop)
}

pub fn save_program(root: &Path, form: ProgramForm) -> AppResult<()> {
    let name = one_line(&form.name);
    if name.is_empty() || form.exercises.is_empty() {
        return Err("Isi nama program dan paling sedikit satu gerakan.".into());
    }
    let mut new: Vec<Target> = vec![];
    for t in form.exercises {
        let exercise = one_line(&t.exercise);
        if exercise.is_empty() {
            return Err("Isi nama gerakan.".into());
        }
        if new.iter().any(|r| same_name(&r.exercise, &exercise)) {
            return Err(format!("Gerakan \"{exercise}\" ada dua kali di program ini."));
        }
        if !(1..=20).contains(&t.sets) || !(1..=1000).contains(&t.reps) || !(0.0..=100.0).contains(&t.step_kg) {
            return Err(format!("{exercise}: set harus 1 sampai 20, repetisi 1 sampai 1000, dan kenaikan 0 sampai 100 kg."));
        }
        new.push(Target { exercise, ..t });
    }
    db::change(root, |tx| {
        let old = match &form.old_name {
            Some(old) => Some(find_program(tx, old)?.ok_or(format!("Program \"{old}\" tidak ditemukan."))?),
            None => None,
        };
        if find_program(tx, &name)?.is_some_and(|id| Some(id) != old) {
            return Err(format!("Program \"{name}\" sudah ada."));
        }
        if let Some(id) = old {
            db::execute(tx, "UPDATE programs SET name = ?2 WHERE id = ?1", (id, &name))?;
            db::execute(tx, "DELETE FROM program_exercises WHERE program_id = ?1", [id])?;
        }
        new.iter().try_for_each(|t| insert_target(tx, &name, t))
    })
}

pub fn delete_program(root: &Path, name: &str) -> AppResult<()> {
    db::change(root, |tx| {
        let id = find_program(tx, name)?.ok_or(format!("Program \"{name}\" tidak ditemukan."))?;
        db::execute_one(tx, "DELETE FROM programs WHERE id = ?1", [id])
    })
}

/// Renames an exercise in every logged set and program. If the new name is already used, their histories merge.
pub fn rename_exercise(root: &Path, old: &str, new: &str) -> AppResult<()> {
    let (old, new) = (one_line(old), one_line(new));
    if new.is_empty() {
        return Err("Isi nama gerakan.".into());
    }
    db::change(root, |tx| {
        let (id, _) = find_exercise(tx, &old)?.ok_or(format!("Gerakan \"{old}\" tidak ditemukan."))?;
        let kept = find_exercise(tx, &new)?.map_or(id, |(id, _)| id);
        if kept != id {
            let sql = "SELECT name FROM programs WHERE id IN (SELECT program_id FROM program_exercises WHERE exercise_id = ?1)
                AND id IN (SELECT program_id FROM program_exercises WHERE exercise_id = ?2)";
            if let Some(program) = db::rows(tx, sql, (id, kept), |r| r.get::<_, String>(0))?.first() {
                return Err(format!("Program \"{program}\" sudah berisi \"{old}\" dan \"{new}\". Hapus salah satunya dari program dulu."));
            }
            db::execute(tx, "UPDATE gym_sets SET exercise_id = ?2 WHERE exercise_id = ?1", (id, kept))?;
            db::execute(tx, "UPDATE program_exercises SET exercise_id = ?2 WHERE exercise_id = ?1", (id, kept))?;
            db::execute(tx, "DELETE FROM exercises WHERE id = ?1", [id])?;
        }
        db::execute_one(tx, "UPDATE exercises SET name = ?2 WHERE id = ?1", (kept, new))
    })
}

#[derive(Serialize)]
pub struct TrainingWeek {
    /// Days since Monday with at least one set, oldest first.
    pub days: Vec<NaiveDate>,
    pub target: Option<u32>,
}

pub fn week(root: &Path, today: NaiveDate) -> AppResult<TrainingWeek> {
    let db = db::open(root)?;
    let days = db::rows(&db, "SELECT DISTINCT date FROM gym_sets WHERE date BETWEEN ?1 AND ?2 ORDER BY date", (monday(today), today), |r| r.get(0))?;
    let target = db::rows(&db, "SELECT days_per_week FROM gym_target", (), |r| r.get(0))?.pop();
    Ok(TrainingWeek { days, target })
}

pub fn set_days_target(root: &Path, days_per_week: u32) -> AppResult<()> {
    if !(1..=7).contains(&days_per_week) {
        return Err("Target harus 1 sampai 7 hari per minggu.".into());
    }
    db::change(root, |tx| db::execute(tx, "INSERT OR REPLACE INTO gym_target (id, days_per_week) VALUES (1, ?1)", [days_per_week]).map(drop))
}

#[derive(Serialize)]
pub struct BodyWeight {
    pub date: NaiveDate,
    pub weight_kg: f64,
}

/// Newest first.
pub fn body_weights(root: &Path) -> AppResult<Vec<BodyWeight>> {
    db::rows(&db::open(root)?, "SELECT date, weight_kg FROM body_weights ORDER BY date DESC", (), |r| Ok(BodyWeight { date: r.get(0)?, weight_kg: r.get(1)? }))
}

/// A second value for the same day replaces the first.
pub fn add_body_weight(root: &Path, date: NaiveDate, weight_kg: f64, today: NaiveDate) -> AppResult<()> {
    if date > today {
        return Err("Tanggal timbang tidak boleh setelah hari ini.".into());
    }
    if !(20.0..=400.0).contains(&weight_kg) {
        return Err("Berat badan harus 20 sampai 400 kg.".into());
    }
    db::change(root, |tx| db::execute(tx, "INSERT OR REPLACE INTO body_weights (date, weight_kg) VALUES (?1, ?2)", (date, weight_kg)).map(drop))
}

pub fn delete_body_weight(root: &Path, date: NaiveDate) -> AppResult<()> {
    db::change(root, |tx| db::execute_one(tx, "DELETE FROM body_weights WHERE date = ?1", [date]))
}
