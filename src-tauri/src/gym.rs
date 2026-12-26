//! Gym sets (data/gym.csv), one row per set, with the latest and best result per exercise.
use crate::files::AppResult;
use crate::records::{read_csv, write_csv};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::Path;

const FILE: &str = "data/gym.csv";
const HEADER: [&str; 4] = ["date", "exercise", "weight_kg", "reps"];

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
        let all = || sets.iter().filter(|x| same_name(&x.exercise, &s.exercise));
        let best = all().max_by(|a, b| a.weight_kg.total_cmp(&b.weight_kg).then(a.reps.cmp(&b.reps))).unwrap();
        exercises.push(Exercise {
            name: s.exercise.clone(),
            last: all().filter(|x| x.date == s.date).cloned().collect(),
            best: best.clone(),
        });
    }
    Ok(exercises)
}

pub fn add(root: &Path, form: SetsForm, today: NaiveDate) -> AppResult<()> {
    let mut exercise = form.exercise.split_whitespace().collect::<Vec<_>>().join(" ");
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
