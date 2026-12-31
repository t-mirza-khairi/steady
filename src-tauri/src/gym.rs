//! Gym sets (data/gym.csv, one row per set), programs with a target per exercise (data/gym-programs.csv),
//! the weekly target (data/gym-target.csv), and body weight (data/body-weight.csv).
use crate::files::{write, AppResult};
use crate::records::{monday, read_csv, write_csv};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::Path;

const FILE: &str = "data/gym.csv";
const HEADER: [&str; 4] = ["date", "exercise", "weight_kg", "reps"];
const PROGRAMS_FILE: &str = "data/gym-programs.csv";
const PROGRAMS_HEADER: [&str; 5] = ["program", "exercise", "sets", "reps", "step_kg"];
const TARGET_FILE: &str = "data/gym-target.csv";
const TARGET_HEADER: [&str; 1] = ["days_per_week"];
const BODY_FILE: &str = "data/body-weight.csv";
const BODY_HEADER: [&str; 2] = ["date", "weight_kg"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Set {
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

/// Most recently trained first.
pub fn list(root: &Path) -> AppResult<Vec<Exercise>> {
    let mut sets: Vec<Set> = read_csv(&root.join(FILE), &HEADER)?;
    sets.sort_by_key(|s| s.date);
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

pub fn add(root: &Path, form: SetsForm, today: NaiveDate) -> AppResult<()> {
    let mut exercise = one_line(&form.exercise);
    if exercise.is_empty() {
        return Err("Isi nama gerakan.".into());
    }
    if form.date > today {
        return Err("Tanggal latihan tidak boleh setelah hari ini.".into());
    }
    if !(0.0..=1000.0).contains(&form.weight_kg) || !(1..=1000).contains(&form.reps) || !(1..=20).contains(&form.sets) {
        return Err("Beban harus 0 sampai 1000 kg, repetisi 1 sampai 1000, dan jumlah set 1 sampai 20.".into());
    }
    let mut all: Vec<Set> = read_csv(&root.join(FILE), &HEADER)?;
    if let Some(s) = all.iter().find(|s| same_name(&s.exercise, &exercise)) {
        exercise = s.exercise.clone();
    }
    let set = Set { date: form.date, exercise, weight_kg: form.weight_kg, reps: form.reps };
    all.extend(std::iter::repeat_n(set, form.sets as usize));
    write_csv(root, &root.join(FILE), &all)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct ProgramRow {
    program: String,
    exercise: String,
    sets: u32,
    reps: u32,
    step_kg: f64,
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

fn program_rows(root: &Path) -> AppResult<Vec<ProgramRow>> {
    read_csv(&root.join(PROGRAMS_FILE), &PROGRAMS_HEADER)
}

/// In file order.
pub fn programs(root: &Path) -> AppResult<Vec<Program>> {
    let done = list(root)?;
    let mut programs: Vec<Program> = vec![];
    for r in program_rows(root)? {
        let target = Target { exercise: r.exercise, sets: r.sets, reps: r.reps, step_kg: r.step_kg };
        let next = done.iter().find(|e| same_name(&e.name, &target.exercise)).and_then(|e| next_weight(&e.last, &target));
        let planned = PlannedExercise { target, next };
        match programs.iter_mut().find(|p| same_name(&p.name, &r.program)) {
            Some(p) => p.exercises.push(planned),
            None => programs.push(Program { name: r.program, exercises: vec![planned] }),
        }
    }
    Ok(programs)
}

pub fn save_program(root: &Path, form: ProgramForm) -> AppResult<()> {
    let name = one_line(&form.name);
    if name.is_empty() || form.exercises.is_empty() {
        return Err("Isi nama program dan paling sedikit satu gerakan.".into());
    }
    let mut new: Vec<ProgramRow> = vec![];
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
        new.push(ProgramRow { program: name.clone(), exercise, sets: t.sets, reps: t.reps, step_kg: t.step_kg });
    }
    let mut rows = program_rows(root)?;
    let mut position = rows.len();
    if let Some(old) = &form.old_name {
        position = rows.iter().position(|r| same_name(&r.program, old)).ok_or(format!("Program \"{old}\" tidak ditemukan."))?;
        rows.retain(|r| !same_name(&r.program, old));
    }
    if rows.iter().any(|r| same_name(&r.program, &name)) {
        return Err(format!("Program \"{name}\" sudah ada."));
    }
    rows.splice(position..position, new);
    write_csv(root, &root.join(PROGRAMS_FILE), &rows)
}

pub fn delete_program(root: &Path, name: &str) -> AppResult<()> {
    let mut rows = program_rows(root)?;
    let before = rows.len();
    rows.retain(|r| !same_name(&r.program, name));
    if rows.len() == before {
        return Err(format!("Program \"{name}\" tidak ditemukan."));
    }
    let path = root.join(PROGRAMS_FILE);
    if rows.is_empty() {
        // Without rows the CSV writer would leave out the header.
        return write(root, &path, &(PROGRAMS_HEADER.join(",") + "\n"));
    }
    write_csv(root, &path, &rows)
}

/// Renames an exercise in every logged set and program. If the new name is already used, their histories merge.
pub fn rename_exercise(root: &Path, old: &str, new: &str) -> AppResult<()> {
    let (old, new) = (one_line(old), one_line(new));
    if new.is_empty() {
        return Err("Isi nama gerakan.".into());
    }
    let mut sets: Vec<Set> = read_csv(&root.join(FILE), &HEADER)?;
    let mut rows = program_rows(root)?;
    let in_sets = sets.iter().any(|s| same_name(&s.exercise, &old));
    let in_programs = rows.iter().any(|r| same_name(&r.exercise, &old));
    if !in_sets && !in_programs {
        return Err(format!("Gerakan \"{old}\" tidak ditemukan."));
    }
    if !same_name(&old, &new) {
        let has = |program: &str, name: &str| rows.iter().any(|r| same_name(&r.program, program) && same_name(&r.exercise, name));
        if let Some(r) = rows.iter().find(|r| has(&r.program, &old) && has(&r.program, &new)) {
            return Err(format!("Program \"{}\" sudah berisi \"{old}\" dan \"{new}\". Hapus salah satunya dari program dulu.", r.program));
        }
    }
    if in_sets {
        sets.iter_mut().filter(|s| same_name(&s.exercise, &old)).for_each(|s| s.exercise = new.clone());
        write_csv(root, &root.join(FILE), &sets)?;
    }
    if in_programs {
        rows.iter_mut().filter(|r| same_name(&r.exercise, &old)).for_each(|r| r.exercise = new.clone());
        write_csv(root, &root.join(PROGRAMS_FILE), &rows)?;
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct DaysTarget {
    days_per_week: u32,
}

#[derive(Serialize)]
pub struct TrainingWeek {
    /// Days since Monday with at least one set, oldest first.
    pub days: Vec<NaiveDate>,
    pub target: Option<u32>,
}

pub fn week(root: &Path, today: NaiveDate) -> AppResult<TrainingWeek> {
    let sets: Vec<Set> = read_csv(&root.join(FILE), &HEADER)?;
    let mut days: Vec<NaiveDate> = sets.iter().map(|s| s.date).filter(|d| (monday(today)..=today).contains(d)).collect();
    days.sort();
    days.dedup();
    let target: Vec<DaysTarget> = read_csv(&root.join(TARGET_FILE), &TARGET_HEADER)?;
    Ok(TrainingWeek { days, target: target.first().map(|t| t.days_per_week) })
}

pub fn set_days_target(root: &Path, days_per_week: u32) -> AppResult<()> {
    if !(1..=7).contains(&days_per_week) {
        return Err("Target harus 1 sampai 7 hari per minggu.".into());
    }
    write_csv(root, &root.join(TARGET_FILE), &[DaysTarget { days_per_week }])
}

#[derive(Serialize, Deserialize)]
pub struct BodyWeight {
    pub date: NaiveDate,
    pub weight_kg: f64,
}

/// Newest first.
pub fn body_weights(root: &Path) -> AppResult<Vec<BodyWeight>> {
    let mut all: Vec<BodyWeight> = read_csv(&root.join(BODY_FILE), &BODY_HEADER)?;
    all.sort_by_key(|w| std::cmp::Reverse(w.date));
    Ok(all)
}

/// A second value for the same day replaces the first.
pub fn add_body_weight(root: &Path, date: NaiveDate, weight_kg: f64, today: NaiveDate) -> AppResult<()> {
    if date > today {
        return Err("Tanggal timbang tidak boleh setelah hari ini.".into());
    }
    if !(20.0..=400.0).contains(&weight_kg) {
        return Err("Berat badan harus 20 sampai 400 kg.".into());
    }
    let mut all = body_weights(root)?;
    all.retain(|w| w.date != date);
    all.push(BodyWeight { date, weight_kg });
    all.sort_by_key(|w| w.date);
    write_csv(root, &root.join(BODY_FILE), &all)
}
