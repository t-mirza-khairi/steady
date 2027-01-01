//! Every test uses a copy of the data in a temporary folder, never ~/Kuliah.
use crate::{english, gym, labs, materials, office, presentations, records::*, reminder, review, chat, commands, mcp, plan, assignments, widget};
use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone};
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct DataCopy(PathBuf);
impl Drop for DataCopy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl std::ops::Deref for DataCopy {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

fn copy_data() -> DataCopy {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample-data");
    let p = std::env::temp_dir().join(format!("study-test-{}-{}", std::process::id(), NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(p.join("minggu")).unwrap();
    for f in ["README.md", "rencana-persiapan.md", "tugas.md", "kunci-diagnostik.md", "minggu/template.md"] {
        fs::copy(source.join(f), p.join(f)).unwrap();
    }
    DataCopy(p)
}

fn date(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn form(name: &str, deadline: &str) -> assignments::AssignmentForm {
    assignments::AssignmentForm {
        course: "Sinyal".into(),
        name: name.into(),
        real_deadline: date(deadline),
        first_step: "Buka modul".into(),
    }
}

fn content(p: &Path) -> String {
    fs::read_to_string(p.join("tugas.md")).unwrap()
}

#[test]
fn personal_deadline_is_two_days_early() {
    assert_eq!(assignments::personal_deadline(date("2027-01-01")), date("2026-12-30"));
    assert_eq!(assignments::personal_deadline(date("2027-03-01")), date("2027-02-27"));
    assert_eq!(assignments::personal_deadline(date("2028-03-01")), date("2028-02-28"));
}

#[test]
fn adds_updates_and_marks_assignments() {
    let d = copy_data();
    let real = content(&d);
    assignments::add(&d, form("Laporan a|b\nbaris dua", "2027-02-10")).unwrap();
    assignments::add(&d, form("Paling dekat", "2027-02-03")).unwrap();

    let t = assignments::list(&d).unwrap();
    assert_eq!(t[0].name, "Paling dekat");
    assert_eq!(t[1].name, "Laporan a|b baris dua");
    assert_eq!(t[1].personal_deadline, date("2027-02-08"));
    assert!(content(&d).starts_with(real.split("| Mata").next().unwrap()));
    assert!(content(&d).contains("| Status | Tanggal selesai |\n|---|---|---|---|---|---|---|\n"));

    assignments::update(&d, t[1].index, &t[1].line, form("Diganti", "2027-02-12")).unwrap();
    assignments::mark(&d, t[0].index, &t[0].line, true, date("2027-02-01")).unwrap();
    assert!(content(&d).ends_with(
        "| Sinyal | Diganti | 2027-02-12 | 2027-02-10 | Buka modul | belum |  |\n\
         | Sinyal | Paling dekat | 2027-02-03 | 2027-02-01 | Buka modul | selesai | 2027-02-01 |\n"
    ));
    let t = assignments::list(&d).unwrap();
    assert_eq!(t[0].name, "Diganti");
    assert!(t[1].done);
    assignments::mark(&d, t[1].index, &t[1].line, false, date("2027-02-02")).unwrap();
    assert!(assignments::list(&d).unwrap().iter().all(|t| !t.done && t.done_date.is_none()));
    assert_eq!(fs::read_dir(d.join("data/backups")).unwrap().count(), 5);
}

#[test]
fn keeps_existing_rows_and_surrounding_text() {
    let d = copy_data();
    let old_line = "|Numerik|Tugas 1|2027-02-01|2027-01-30|Baca soal|proses|";
    fs::write(d.join("tugas.md"), format!("{}{old_line}\n\nCatatan bawah.\n", content(&d))).unwrap();
    assignments::add(&d, form("Baru", "2027-02-10")).unwrap();
    assert!(content(&d).contains(&format!("{old_line}  |\n| Sinyal | Baru |")));
    assert!(content(&d).ends_with("|\n\nCatatan bawah.\n"));
    assert_eq!(assignments::list(&d).unwrap()[0].status, "proses");
}

#[test]
fn deletes_one_assignment_and_keeps_the_rest() {
    let d = copy_data();
    let table = content(&d);
    let first = "|Numerik|Tugas 1|2027-02-01|2027-01-30|Baca soal|proses|\n";
    let wrong = "| Sinyal | Salah | 2027-02-03 | 2027-02-01 | - | belum |\n";
    let last = "| Sinyal | Laporan a\\|b | 2027-02-02 | 2027-01-31 | - | belum |\n\nCatatan bawah.\n";
    let before = format!("{table}{first}{wrong}{last}");
    fs::write(d.join("tugas.md"), &before).unwrap();

    let t = assignments::list(&d).unwrap().into_iter().find(|t| t.name == "Salah").unwrap();
    assignments::delete(&d, t.index, &t.line).unwrap();
    assert_eq!(content(&d), format!("{table}{first}{last}"));
    let backups: Vec<_> = fs::read_dir(d.join("data/backups")).unwrap().map(|f| fs::read_to_string(f.unwrap().path()).unwrap()).collect();
    assert_eq!(backups, [before]);

    // The next assignment has taken over the index.
    assert!(assignments::delete(&d, t.index, &t.line).is_err());
    assert_eq!(content(&d), format!("{table}{first}{last}"));
}

#[test]
fn never_overwrites_a_broken_table() {
    let valid = content(&copy_data());
    for broken in [
        "kosong".to_string(),
        valid.replace("Deadline asli", "Tenggat"),
        format!("{valid}| A | B | besok | - | - | belum |\n"),
        format!("{valid}| A | B |\n"),
        format!("{valid}\n| A | B | 2027-02-01 | 2027-01-30 | - | belum |\n"),
    ] {
        let d = copy_data();
        fs::write(d.join("tugas.md"), &broken).unwrap();
        assert!(assignments::add(&d, form("X", "2027-02-10")).is_err(), "{broken}");
        assert_eq!(content(&d), broken);
    }
}

#[test]
fn never_overwrites_outside_edits() {
    let d = copy_data();
    assignments::add(&d, form("X", "2027-02-10")).unwrap();
    let t = assignments::list(&d).unwrap().remove(0);
    let changed = content(&d).replace("Buka modul", "Diubah di editor");
    fs::write(d.join("tugas.md"), &changed).unwrap();
    assert!(assignments::mark(&d, t.index, &t.line, true, date("2027-02-01")).is_err());
    assert!(assignments::delete(&d, t.index, &t.line).is_err());
    assert_eq!(content(&d), changed);
}

#[test]
fn changes_at_the_same_time_are_all_kept() {
    let d = copy_data();
    let root: &Path = &d;
    std::thread::scope(|s| {
        for i in 0..8 {
            s.spawn(move || {
                assignments::add(root, form(&format!("T{i}"), "2027-02-10")).unwrap();
                log_sets(root, "2027-01-20", &format!("G{i}"), 40.0, 8, 1);
            });
        }
    });
    assert_eq!(assignments::list(root).unwrap().len(), 8);
    assert_eq!(gym::list(root).unwrap().len(), 8);
}

#[test]
fn on_time_percentage() {
    let d = copy_data();
    let rows = "| A | tepat | 2027-02-10 | 2027-02-08 | - | selesai | 2027-02-08 |\n\
                 | A | telat | 2027-02-10 | 2027-02-08 | - | selesai | 2027-02-09 |\n\
                 | A | lewat | 2027-02-10 | 2027-02-08 | - | belum |  |\n\
                 | A | nanti | 2027-02-20 | 2027-02-18 | - | belum |  |\n\
                 | A | tanpa | 2027-02-10 | 2027-02-08 | - | selesai |  |\n";
    let header = content(&d).replace("Status |", "Status | Tanggal selesai |").replace("|---|\n", "|---|---|\n");
    fs::write(d.join("tugas.md"), header + rows).unwrap();
    let h = assignments::on_time_stats(&assignments::list(&d).unwrap(), date("2027-02-09"));
    assert_eq!(h, assignments::OnTime { on_time: 1, total: 3, undated: 1 });
}

fn time(s: &str) -> DateTime<Local> {
    Local.from_local_datetime(&format!("{s}:00").parse().unwrap()).unwrap()
}

#[test]
fn timer_persists_and_weekly_totals_add_up() {
    let d = copy_data();
    for (started, category, minutes) in [
        ("2027-01-17T23:30", "Rust", 60), // Sunday, past midnight: counts in the old week
        ("2027-01-18T00:00", "Matematika", 90),
        ("2027-01-20T19:00", "Matematika", 45),
        ("2027-01-24T23:59", "Rust", 10),
        ("2027-01-25T00:00", "Laporan", 30),
    ] {
        start(&d, category.into(), time(started)).unwrap();
        assert!(start(&d, "Rust".into(), time(started)).is_err());
        assert_eq!(active_session(&d).unwrap().unwrap().category, category);
        assert!(save_session(&d, time(started) + Duration::minutes(minutes), minutes as u32 + 1).is_err());
        save_session(&d, time(started) + Duration::minutes(minutes), minutes as u32).unwrap();
        assert!(active_session(&d).unwrap().is_none());
    }
    let s = all_sessions(&d).unwrap();
    let m = weekly_minutes(&s, date("2027-01-18"));
    assert_eq!((m["Matematika"], m["Rust"], m.len()), (135, 10, 2));
    assert_eq!(weekly_minutes(&s, date("2027-01-11"))["Rust"], 60);
    let m = minutes_by_category(&s, date("2027-01-18"), 1);
    assert_eq!((m["Matematika"], m.len()), (90, 1));
}

#[test]
fn added_categories_can_be_studied() {
    let d = copy_data();
    let started = time("2027-01-18T19:00");
    assert!(start(&d, "Bahasa Inggris".into(), started).is_err());
    add_category(&d, "  Bahasa   Inggris ").unwrap();
    for bad in ["bahasa inggris", "RUST", " ", "nama kategori yang terlalu panjang"] {
        assert!(add_category(&d, bad).is_err(), "{bad}");
    }
    assert_eq!(categories(&d).unwrap()[4..], ["Video", "Bahasa Inggris"]);
    start(&d, "Bahasa Inggris".into(), started).unwrap();
    save_session(&d, started + Duration::minutes(30), 30).unwrap();
    assert_eq!(weekly_minutes(&all_sessions(&d).unwrap(), date("2027-01-18"))["Bahasa Inggris"], 30);
}

fn write_data(d: &Path, file: &str, text: &str) {
    fs::create_dir_all(d.join("data")).unwrap();
    fs::write(d.join("data").join(file), text).unwrap();
}

#[test]
fn old_files_are_imported_once() {
    let d = copy_data();
    for (file, text) in [
        ("categories.csv", "name\nSQL\n"),
        ("sessions.csv", "start,end,category,minutes\n2027-01-18T19:00:00.123+07:00,2027-01-18T20:00:00+07:00,SQL,55\n"),
        ("active-session.json", r#"{"start":"2027-01-19T19:00:00.5+07:00","category":"Rust"}"#),
        ("scores.csv", "date,kind,topic,correct,total\n2027-01-18,quiz,\"Sinyal, bab 1\",7,10\n"),
        ("presentations.csv", "date,topic,focus,target_minutes,seconds,fix\n2027-01-18,Green,alur,3,200,Pelan\n"),
        ("lab-days.csv", "folder,day,since\npraktikum_sinyal,Rabu,2027-01-18\n"),
        ("lab-log.csv", "folder,date,processed\npraktikum_sinyal,2027-01-20,false\n"),
        ("english-log.csv", "date,app\n2027-01-18,Duolingo\n2027-01-18,Duolingo\n"),
        ("gym.csv", "date,exercise,weight_kg,reps\n2027-01-18,Bench press,42.5,5\n2027-01-18,bench PRESS,40,8\n"),
        ("gym-programs.csv", "program,exercise,sets,reps,step_kg\nPush,Bench press,3,8,2.5\nPush,Dip,3,10,0\nPull,Pull up,3,8,0\n"),
        ("gym-target.csv", "days_per_week\n3\n"),
        ("body-weight.csv", "date,weight_kg\n2027-01-18,65.5\n"),
    ] {
        write_data(&d, file, text);
    }
    let today = date("2027-01-20");
    let s = all_sessions(&d).unwrap();
    assert_eq!((s.len(), s[0].category.as_str(), s[0].minutes, s[0].start.to_rfc3339().as_str()), (1, "SQL", 55, "2027-01-18T19:00:00.123+07:00"));
    assert_eq!(active_session(&d).unwrap().unwrap().start.to_rfc3339(), "2027-01-19T19:00:00.500+07:00");
    assert_eq!(all_scores(&d).unwrap()[0].topic, "Sinyal, bab 1");
    assert_eq!(presentations::list(&d, today).unwrap().practices[0].fix, "Pelan");
    assert!(labs::due(&d, today).unwrap().is_empty());
    assert!(!labs::marked(&d, today).unwrap()[0].processed);
    assert_eq!(english::list(&d, today).unwrap()[0].days, [date("2027-01-18")]);
    let e = gym::list(&d).unwrap();
    assert_eq!((e.len(), e[0].last.len(), e[0].best.weight_kg), (1, 2, 42.5));
    let p = gym::programs(&d).unwrap();
    assert_eq!(p.iter().map(|p| (p.name.as_str(), p.exercises.len())).collect::<Vec<_>>(), [("Push", 2), ("Pull", 1)]);
    assert_eq!(gym::week(&d, today).unwrap().target, Some(3));
    assert_eq!(gym::body_weights(&d).unwrap()[0].weight_kg, 65.5);
    assert_eq!(fs::read_dir(d.join("data/csv-lama")).unwrap().count(), 12);

    // An older version that is still running writes a file again: say so instead of ignoring its data.
    write_data(&d, "gym.csv", "date,exercise,weight_kg,reps\n");
    assert!(gym::list(&d).err().unwrap().starts_with("data/gym.csv muncul lagi"));
    fs::remove_file(d.join("data/gym.csv")).unwrap();
    assert_eq!(gym::list(&d).unwrap().len(), 1);
}

#[test]
fn a_broken_old_file_stops_the_import() {
    let d = copy_data();
    write_data(&d, "gym-target.csv", "days_per_week\n3\n");
    for broken in ["start,end,category,minutes\nrusak,x,Rust,1\n", "start,end,category,minutes\n2027-01-18T19:00:00+07:00,2027-01-18T20:00:00+07:00,Lain,55\n", "a,b\n"] {
        write_data(&d, "sessions.csv", broken);
        let e = gym::week(&d, date("2027-01-20")).err().unwrap();
        assert!(e.contains("sessions.csv"), "{e}");
        assert!(gym::set_days_target(&d, 5).is_err());
        assert_eq!(fs::read_to_string(d.join("data/sessions.csv")).unwrap(), broken);
        assert!(d.join("data/gym-target.csv").exists() && !d.join("data/csv-lama").exists());
    }
    // Once repaired, everything comes along.
    write_data(&d, "sessions.csv", "start,end,category,minutes\n");
    assert_eq!(gym::week(&d, date("2027-01-20")).unwrap().target, Some(3));
}

#[test]
fn one_backup_a_day_and_thirty_in_total() {
    let d = copy_data();
    let backups = d.join("data/backups");
    fs::create_dir_all(&backups).unwrap();
    for i in 0..31 {
        fs::write(backups.join(format!("steady.db.202601{:02}", i + 1)), "").unwrap();
    }
    fs::write(backups.join("gym.csv.20261231-152344.060283"), "").unwrap();
    gym::set_days_target(&d, 2).unwrap();
    let count = || fs::read_dir(&backups).unwrap().count();
    assert_eq!(count(), 31); // 30 of the database, and the old file
    assert!(!backups.join("steady.db.20260102").exists() && backups.join("steady.db.20260103").exists());
    gym::set_days_target(&d, 5).unwrap();
    assert_eq!(count(), 31);

    // The backup is from before the first change, and can be put back.
    let newest = fs::read_dir(&backups).unwrap().map(|f| f.unwrap().path()).filter(|p| p.to_string_lossy().contains("steady.db.")).max().unwrap();
    fs::copy(newest, d.join("data/steady.db")).unwrap();
    assert_eq!(gym::week(&d, date("2027-01-20")).unwrap().target, None);
    gym::set_days_target(&d, 4).unwrap();
}

#[test]
fn saved_records_can_be_corrected_and_deleted() {
    let d = copy_data();
    let today = date("2027-01-20");
    let missing = |r: Result<(), String>| assert!(r.unwrap_err().contains("sudah tidak ada"));

    add_category(&d, "SQL").unwrap();
    add_category(&d, "Kosong").unwrap();
    start(&d, "SQL".into(), time("2027-01-20T19:00")).unwrap();
    assert!(delete_category(&d, "SQL").is_err()); // the timer uses it
    save_session(&d, time("2027-01-20T20:00"), 60).unwrap();
    assert!(delete_category(&d, "SQL").is_err());
    assert!(delete_category(&d, "Rust").is_err());
    delete_category(&d, "Kosong").unwrap();
    let id = all_sessions(&d).unwrap()[0].id;
    assert!(update_session(&d, id, "SQL", 61).is_err());
    assert!(update_session(&d, id, "Kosong", 30).is_err());
    update_session(&d, id, "Rust", 30).unwrap();
    let s = all_sessions(&d).unwrap().remove(0);
    assert_eq!((s.category.as_str(), s.minutes), ("Rust", 30));
    delete_session(&d, id).unwrap();
    missing(delete_session(&d, id));
    missing(update_session(&d, id, "Rust", 30));
    delete_category(&d, "SQL").unwrap();

    let score = |correct| Score { id: 0, date: today, kind: "quiz".into(), topic: "Sinyal".into(), correct, total: 10 };
    add_scores(&d, vec![score(7), score(8)]).unwrap();
    let id = all_scores(&d).unwrap()[1].id;
    assert!(update_score(&d, id, score(11)).is_err());
    update_score(&d, id, score(9)).unwrap();
    assert_eq!(all_scores(&d).unwrap().iter().map(|s| s.correct).collect::<Vec<_>>(), [7, 9]);
    delete_score(&d, id).unwrap();
    add_scores(&d, vec![score(5)]).unwrap();
    missing(delete_score(&d, id)); // a new score does not get the old id

    let practice = |fix: &str| presentations::PracticeForm { topic: "Green".into(), focus: "alur".into(), target_minutes: 3, seconds: 200, fix: fix.into() };
    presentations::add(&d, practice("Pelan"), today).unwrap();
    let id = presentations::list(&d, today).unwrap().practices[0].id;
    assert!(presentations::update(&d, id, practice(" ")).is_err());
    presentations::update(&d, id, practice("Lebih  keras")).unwrap();
    let p = presentations::list(&d, date("2027-01-27")).unwrap().practices.remove(0);
    assert_eq!((p.fix.as_str(), p.date), ("Lebih keras", today));
    presentations::delete(&d, id).unwrap();
    missing(presentations::delete(&d, id));

    log_sets(&d, "2027-01-20", "Bench press", 40.0, 8, 2);
    let id = gym::all_sets(&d, Some("bench PRESS")).unwrap()[0].id;
    let set = |weight_kg: f64| gym::SetForm { date: date("2027-01-19"), exercise: "dip".into(), weight_kg, reps: 6 };
    assert!(gym::update_set(&d, id, set(-1.0), today).is_err());
    gym::update_set(&d, id, set(0.0), today).unwrap();
    assert_eq!((gym::all_sets(&d, Some("Bench press")).unwrap().len(), gym::all_sets(&d, Some("Dip")).unwrap()[0].reps), (1, 6));
    assert_eq!(gym::all_sets(&d, None).unwrap()[1].id, id); // older day last
    gym::delete_set(&d, id).unwrap();
    missing(gym::delete_set(&d, id));
    assert_eq!(gym::list(&d).unwrap().len(), 1);

    gym::add_body_weight(&d, today, 65.0, today).unwrap();
    gym::delete_body_weight(&d, today).unwrap();
    missing(gym::delete_body_weight(&d, today));
}

#[test]
fn plan_and_targets() {
    let d = copy_data();
    let h = plan::today(&d, date("2026-12-26")).unwrap();
    assert_eq!(h.first_step.as_deref(), Some("Atur blokir aplikasi di HP"));
    assert_eq!(h.blocks[0].category.as_deref(), Some("Teori lain"));
    assert!(plan::today(&d, date("2026-12-31")).unwrap().day_off);
    assert_eq!(plan::today(&d, date("2027-01-17")).unwrap().blocks[0].category.as_deref(), Some("Rust"));
    let h = plan::today(&d, date("2027-01-18")).unwrap();
    assert_eq!((h.day, h.blocks[0].minutes, h.blocks[1].minutes), ("Senin", 90, 60));

    let t = plan::weekly_target(&d, date("2027-01-18")).unwrap();
    let numbers = CATEGORIES.map(|k| t[k]);
    assert_eq!(numbers, [240, 360, 120, 240, 60]);
    // Prep: 6 days without Thursday off = 5 x 90 + 240.
    let t = plan::weekly_target(&d, date("2026-12-28")).unwrap();
    assert_eq!(t.values().sum::<u32>(), 690);
    assert!(plan::day_blocks(&d, date("2026-12-25")).unwrap().is_empty());
    assert_eq!(plan::day_blocks(&d, date("2027-01-17")).unwrap()[0].minutes, 240);
    assert_eq!(plan::day_blocks(&d, date("2027-01-18")).unwrap().len(), 2);
    assert_eq!(plan::diagnostic_topics(&d).unwrap().iter().map(|t| t.total).sum::<u32>(), 20);
}

/// `name HH:MM minutes category` per block.
fn blocks_on(d: &Path, day: &str) -> Vec<String> {
    let line = |b: plan::Block| format!("{} {} {} {}", b.name, b.start.format("%H:%M"), b.minutes, b.category.as_deref().unwrap_or("-"));
    plan::day_blocks(d, date(day)).unwrap().into_iter().map(line).collect()
}

#[test]
fn the_markdown_schedule_is_imported_once() {
    let d = copy_data();
    let readme = fs::read_to_string(d.join("README.md")).unwrap();
    let prep = fs::read_to_string(d.join("rencana-persiapan.md")).unwrap();
    assert_eq!(blocks_on(&d, "2027-01-18"), ["Matematika 19:00 90 Matematika", "Laporan 20:30 60 Laporan"]);
    assert_eq!(blocks_on(&d, "2027-01-22")[2], "Susun alur video 21:00 30 Video");
    assert_eq!(blocks_on(&d, "2027-01-23"), ["Rekam video 19:00 30 Video", "Cadangan laporan 19:30 100 -", "Evaluasi 21:10 20 -"]);
    assert_eq!(blocks_on(&d, "2027-01-24"), ["Rust 09:00 240 Rust"]);
    // The prep plan is kept per date, with the whole focus as its name.
    assert_eq!(blocks_on(&d, "2027-01-02"), ["Bilangan kompleks, video 1 (alur) 19:00 90 Matematika"]);
    assert_eq!(blocks_on(&d, "2027-01-03"), ["Rust 2: struct, enum, match 09:00 240 Rust"]);
    assert!(blocks_on(&d, "2026-12-31").is_empty());
    let b = plan::day_blocks(&d, date("2027-01-02")).unwrap().remove(0);
    assert_eq!((b.first_step.as_deref(), b.done_when.as_deref()), (Some("Gambar 3+4i di bidang kompleks"), Some("8 soal, video 3 menit, evaluasi")));

    // The files are left as they were, and no longer matter.
    assert_eq!(fs::read_to_string(d.join("README.md")).unwrap(), readme);
    assert_eq!(fs::read_to_string(d.join("rencana-persiapan.md")).unwrap(), prep);
    fs::write(d.join("README.md"), readme.replace("Matematika 90 menit", "Rust 30 menit")).unwrap();
    fs::remove_file(d.join("rencana-persiapan.md")).unwrap();
    assert_eq!(blocks_on(&d, "2027-01-18"), ["Matematika 19:00 90 Matematika", "Laporan 20:30 60 Laporan"]);
    assert!(!blocks_on(&d, "2027-01-04").is_empty());
}

#[test]
fn the_import_keeps_every_activity() {
    let d = copy_data();
    let readme = fs::read_to_string(d.join("README.md")).unwrap();
    let text = readme.replace("Laporan 90 menit, teori lain 60 menit", "Laporan 90 menit, persiapan liburan 60 menit").replace("09.00-13.00 Rust", "20.00-24.00 Rust");
    fs::write(d.join("README.md"), text).unwrap();
    assert_eq!(blocks_on(&d, "2027-01-19"), ["Laporan 19:00 90 Laporan", "Persiapan liburan 20:30 60 Teori lain"]);
    assert_eq!(blocks_on(&d, "2027-01-24"), ["Rust 20:00 240 Rust"]);
}

#[test]
fn a_schedule_that_cannot_be_read_is_not_imported() {
    for (file, old, new, problem) in [
        ("README.md", "Senin-Sabtu 19.00-21.30", "Senin-Sabtu malam", "jam mulai"),
        ("README.md", "Senin-Sabtu 19.00-21.30", "Senin-Sabtu 20.75-22.30", "jam mulai"),
        ("README.md", "09.00-13.00 Rust", "08.75-12.30 Rust", "Minggu"),
        ("README.md", "| Selasa |", "| Slasa |", "Selasa"),
        ("README.md", "Laporan 90 menit, teori lain 60 menit", "Laporan 90 menit, teori lain 60 mnt", "teori lain 60 mnt"),
        ("README.md", "Laporan 90 menit, teori lain 60 menit", "Laporan 90 menit, liburan 60 mnt", "liburan 60 mnt"),
        ("rencana-persiapan.md", "| 2027-01-09 |", "| 9 Januari |", "2027-01-09"),
        ("rencana-persiapan.md", "| Turunan |", "| Turunan | lebih |", "2026-12-30"),
    ] {
        let d = copy_data();
        let text = fs::read_to_string(d.join(file)).unwrap();
        fs::write(d.join(file), text.replace(old, new)).unwrap();
        for day in ["2027-01-04", "2027-01-18"] {
            let e = plan::day_blocks(&d, date(day)).unwrap_err();
            assert!(e.contains(file) && e.contains(problem), "{new}: {e}");
        }
        assert!(plan::today(&d, date("2027-01-18")).is_err());
        // The other records still work.
        assert!(gym::set_days_target(&d, 3).is_ok());
        // Once repaired, everything comes along.
        fs::write(d.join(file), text).unwrap();
        assert_eq!(plan::weekly_target(&d, date("2027-01-18")).unwrap().values().sum::<u32>(), 1020);
    }
}

fn block(name: &str, start: &str, minutes: u32) -> Value {
    json!({ "name": name, "category": "Laporan", "start": start, "minutes": minutes, "first_step": null, "done_when": "" })
}

/// Saves on top of the newest revision, with the JSON that the page and the assistant send.
fn change_schedule(d: &Path, changes: Value) -> Result<(), String> {
    plan::save(d, plan::schedule(d)?.revision, serde_json::from_value(changes).unwrap())
}

#[test]
fn a_date_is_changed_without_the_weekly_schedule() {
    let d = copy_data();
    // Wednesday, with an added category and out of order.
    add_category(&d, "SQL").unwrap();
    let mut sql = block("  Query   JOIN ", "18:00", 45);
    sql["category"] = "SQL".into();
    sql["first_step"] = " Buka editor ".into();
    change_schedule(&d, json!([{ "day": "2027-01-20", "blocks": [block("Laporan 1", "20:00", 60), sql] }])).unwrap();
    assert_eq!(blocks_on(&d, "2027-01-20"), ["Query JOIN 18:00 45 SQL", "Laporan 1 20:00 60 Laporan"]);
    assert_eq!(blocks_on(&d, "2027-01-27"), ["Matematika 19:00 90 Matematika", "Laporan 20:30 60 Laporan"]);
    let h = plan::today(&d, date("2027-01-20")).unwrap();
    assert_eq!((h.focus.as_str(), h.first_step.as_deref(), h.start.unwrap().to_string().as_str()), ("Query JOIN, Laporan 1", Some("Buka editor"), "18:00:00"));
    assert_eq!(h.blocks[1].done_when, None);
    let t = plan::weekly_target(&d, date("2027-01-18")).unwrap();
    assert_eq!((t["SQL"], t["Matematika"]), (45, 150));
    // A category in the schedule has to stay.
    assert!(delete_category(&d, "SQL").unwrap_err().contains("jadwal"));

    // The weekly schedule changes every Wednesday but that one, and a date can be a day off.
    change_schedule(&d, json!([{ "day": "Rabu", "blocks": [block("Laporan", "19:00", 30)] }, { "day": "2027-01-21", "blocks": [] }])).unwrap();
    assert_eq!(blocks_on(&d, "2027-01-20").len(), 2);
    assert_eq!(blocks_on(&d, "2027-01-27"), ["Laporan 19:00 30 Laporan"]);
    assert!(plan::today(&d, date("2027-01-21")).unwrap().day_off);
    assert!(!plan::today(&d, date("2027-01-28")).unwrap().day_off);

    // Without blocks of its own, the date follows the week again.
    change_schedule(&d, json!([{ "day": "2027-01-20", "blocks": null }])).unwrap();
    assert_eq!(blocks_on(&d, "2027-01-20"), ["Laporan 19:00 30 Laporan"]);
    delete_category(&d, "SQL").unwrap();
}

#[test]
fn schedule_changes_are_checked_and_saved_together() {
    let d = copy_data();
    let good = json!({ "day": "Senin", "blocks": [block("Laporan", "19:00", 60)] });
    let day = |blocks: Value| json!({ "day": "2027-01-20", "blocks": blocks });
    let mut unknown = block("X", "19:00", 60);
    unknown["category"] = "Lain".into();
    for (bad, problem) in [
        (day(json!([block("A", "19:00", 90), block("B", "20:29", 30)])), "A 19.00-20.30 dan B 20.29-20.59"),
        (day(json!([block("A", "19:00", 0)])), "5 sampai 720 menit"),
        (day(json!([block("A", "06:00", 721)])), "5 sampai 720 menit"),
        (day(json!([block("A", "23:00", 61)])), "tengah malam"),
        (day(json!([block(" ", "19:00", 60)])), "nama"),
        (day(json!([unknown])), "Lain"),
        (json!({ "day": "Besok", "blocks": [] }), "Besok"),
        (json!({ "day": "Selasa", "blocks": null }), "Selasa"),
        (good.clone(), "dua kali"),
    ] {
        let e = change_schedule(&d, json!([good, bad])).unwrap_err();
        assert!(e.contains(problem), "{e}");
        assert_eq!(blocks_on(&d, "2027-01-18").len(), 2, "{problem}");
    }
    assert!(change_schedule(&d, json!([])).is_err());

    // Blocks may touch, and may end at midnight.
    change_schedule(&d, json!([day(json!([block("A", "21:00", 60), block("B", "22:00", 120)]))])).unwrap();
    // A page that was read before that change cannot undo it.
    let old = plan::schedule(&d).unwrap().revision - 1;
    let changes = serde_json::from_value(json!([good])).unwrap();
    assert!(plan::save(&d, old, changes).unwrap_err().contains("sudah berubah"));
    assert_eq!(blocks_on(&d, "2027-01-18").len(), 2);
}

#[test]
fn a_minimum_week_keeps_no_schedule() {
    let d = copy_data();
    review::save(&d, date("2027-01-23"), &review::ReviewForm { minimum: true, ..Default::default() }).unwrap();
    change_schedule(&d, json!([{ "day": "2027-01-25", "blocks": [block("Laporan", "19:00", 60)] }])).unwrap();
    assert!(plan::day_blocks(&d, date("2027-01-25")).unwrap().is_empty());
    assert_eq!(plan::today(&d, date("2027-01-25")).unwrap().start, None);
    assert_eq!(reminder::take_start(&d, "2027-01-25T20:00:00".parse().unwrap()), Ok(None));
    assert_eq!(plan::weekly_target(&d, date("2027-01-25")).unwrap().into_iter().collect::<Vec<_>>(), [("Matematika".to_string(), 50)]);
}

#[test]
fn review_and_minimum_week() {
    let d = copy_data();
    let i = review::ReviewForm { video: Some(true), hours: Some(7.5), minimum: true, ..Default::default() };
    review::save(&d, date("2027-01-23"), &i).unwrap();
    let text = fs::read_to_string(d.join("minggu/2027-01-23.md")).unwrap();
    assert!(text.starts_with("# Evaluasi minggu 2027-01-23\n\n- Video latihan: ada. Satu hal"));
    assert!(text.contains("- Commit kode: ada / tidak."));
    assert!(text.contains("kira-kira: 7,5 jam\n- Blokir aplikasi dibuka: _ kali\n"));
    assert!(review::save(&d, date("2027-01-23"), &i).is_err());
    assert_eq!(fs::read_to_string(d.join("minggu/2027-01-23.md")).unwrap(), text);

    assert!(!review::is_minimum_week(&d, date("2027-01-24")).unwrap());
    assert!(review::is_minimum_week(&d, date("2027-01-25")).unwrap());
    assert!(!review::is_minimum_week(&d, date("2027-02-01")).unwrap());
    assert_eq!(plan::weekly_target(&d, date("2027-01-25")).unwrap()["Matematika"], 50);
    assert!(plan::day_blocks(&d, date("2027-01-25")).unwrap().is_empty());
    assert_eq!(plan::today(&d, date("2027-01-25")).unwrap().minimum.unwrap().len(), 4);
}

#[test]
fn scores_are_validated_and_saved() {
    let d = copy_data();
    let s = |correct| Score { id: 0, date: date("2026-12-29"), kind: "quiz".into(), topic: "Sinyal, bab 1".into(), correct, total: 10 };
    assert!(add_scores(&d, vec![s(11)]).is_err());
    assert!(add_scores(&d, vec![Score { kind: "kuis".into(), ..s(7) }]).is_err());
    add_scores(&d, vec![s(7)]).unwrap();
    add_scores(&d, vec![s(8)]).unwrap();
    let all = all_scores(&d).unwrap();
    assert_eq!((all.len(), all[1].correct, all[0].topic.as_str()), (2, 8, "Sinyal, bab 1"));
}

#[test]
fn lists_materials_and_only_opens_files_inside() {
    let d = copy_data();
    let base = d.join("semester_4");
    fs::create_dir_all(base.join("analisis_vektor/bab 1")).unwrap();
    fs::create_dir_all(base.join("jaringan")).unwrap();
    let old = fs::File::create(base.join("analisis_vektor/lama.pdf")).unwrap();
    old.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(9999)).unwrap();
    for f in ["bab 1/slide.pptx", ".DS_Store", "~$slide.pptx"] {
        fs::write(base.join("analisis_vektor").join(f), "").unwrap();
    }
    std::os::unix::fs::symlink(d.join("tugas.md"), base.join("jaringan/tautan.md")).unwrap();

    let c = materials::list(&d).unwrap();
    assert_eq!((c[0].name.as_str(), c[1].name.as_str(), c[1].files.len()), ("Analisis vektor", "Jaringan", 0));
    assert_eq!(c[0].files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["bab 1/slide.pptx", "lama.pdf"]);

    assert!(materials::resolve(&d, &c[0].files[0].path).unwrap().ends_with("analisis_vektor/bab 1/slide.pptx"));
    let outside = d.join("tugas.md");
    for bad in ["../tugas.md", outside.to_str().unwrap(), "jaringan/tautan.md", "jaringan", "tidak-ada.pdf"] {
        assert!(materials::resolve(&d, bad).is_err(), "{bad}");
    }
}

#[test]
fn reads_only_materials_inside_for_the_assistant() {
    let d = copy_data();
    let course = d.join("semester_4/jaringan");
    fs::create_dir_all(course.join("bab 1")).unwrap();
    fs::write(course.join("bab 1/Slide é.pdf"), [0, 255, 10]).unwrap();
    assert_eq!(materials::read(&d, "jaringan/bab 1/Slide é.pdf").unwrap(), [0, 255, 10]);

    std::os::unix::fs::symlink(d.join("tugas.md"), course.join("tautan.md")).unwrap();
    let outside = d.join("tugas.md");
    for bad in ["../tugas.md", "jaringan/../../tugas.md", outside.to_str().unwrap(), "jaringan/tautan.md", "jaringan", "tidak-ada.pdf"] {
        assert!(materials::read(&d, bad).is_err(), "{bad}");
    }

    // One byte over the limit is enough for the page to refuse the file.
    fs::File::create(course.join("video.mp4")).unwrap().set_len(50_000_000).unwrap();
    assert_eq!(materials::read(&d, "jaringan/video.mp4").unwrap().len(), 20_000_001);
}

#[test]
fn adds_materials_without_overwriting() {
    let d = copy_data();
    let course = d.join("semester_4/jaringan");
    fs::create_dir_all(&course).unwrap();
    materials::add(&d, "jaringan", "Slide é 1.pdf", &[0, 255, 10]).unwrap();
    assert!(materials::add(&d, "jaringan", "Slide é 1.pdf", b"lain").is_err());
    assert_eq!(fs::read(course.join("Slide é 1.pdf")).unwrap(), [0, 255, 10]);
    for (folder, name) in [
        ("jaringan", "../a.pdf"), ("jaringan", "/tmp/a.pdf"), ("jaringan", "a/"), ("jaringan", ""), ("jaringan", ".."),
        ("jaringan", ".a"), ("..", "a.pdf"), ("", "a.pdf"), ("tidak_ada", "a.pdf"),
    ] {
        assert!(materials::add(&d, folder, name, b"x").is_err(), "{folder} {name}");
    }
    assert_eq!(fs::read_dir(&course).unwrap().count(), 1); // no temporary file left behind
}

#[test]
fn practice_video_gets_a_safe_name_and_is_never_overwritten() {
    let d = copy_data();
    let now = date("2027-01-20").and_hms_opt(19, 5, 9).unwrap();
    presentations::save_video(&d, "../Teorema: Green\n\"2\"", b"video", now).unwrap();
    let saved = d.join("video/2027-01-20 19.05.09 .. Teorema Green \"2\".mp4");
    assert_eq!(fs::read(&saved).unwrap(), b"video");
    assert!(presentations::save_video(&d, "../Teorema: Green\n\"2\"", b"lain", now).is_err());
    assert_eq!(fs::read(&saved).unwrap(), b"video");
    presentations::save_video(&d, &"é".repeat(300), b"video", now).unwrap();
}

#[test]
fn splits_the_suggested_fix_from_the_feedback() {
    let parse = |s: &str| presentations::parse_feedback(s).map(|f| (f.text, f.fix));
    assert_eq!(parse("Contohnya jelas.\n- Tanpa kesimpulan\n\n**Perbaiki:** Tutup dengan satu kalimat.\n"), Ok(("Contohnya jelas.\n- Tanpa kesimpulan".into(), "Tutup dengan satu kalimat.".into())));
    assert_eq!(parse("Contohnya jelas."), Ok(("Contohnya jelas.".into(), String::new())));
    assert!(parse("TIDAK TERDENGAR.").is_err());
    assert!(parse(" ").is_err());
}

#[test]
fn one_question_to_antigravity_returns_the_whole_answer() {
    let ask = |events: &str| {
        let mut sent = vec![];
        let agent = chat::Agent::Antigravity { session: "s1".into(), text: String::new() };
        let audio = json!([{ "type": "audio", "mimeType": "audio/mp4", "data": "QUJD" }]);
        let answer = chat::Link::new(&mut sent, agent).answer(audio, events.as_bytes()).map_err(|e| e.to_string());
        let sent: Value = serde_json::from_slice(&sent).unwrap();
        assert_eq!(sent["params"]["prompt"], json!([{ "type": "audio", "mimeType": "audio/mp4", "data": "QUJD" }]));
        answer
    };
    let chunk = |text: &str| json!({ "method": "session/update", "params": { "update": { "sessionUpdate": "agent_message_chunk", "content": { "text": text } } } });
    let end = |reason: &str| json!({ "id": 3, "result": { "stopReason": reason } });
    assert_eq!(ask(&format!("{}\n{}\n{}\n", chunk("Sudah "), chunk("jelas."), end("end_turn"))), Ok("Sudah jelas.".into()));
    assert!(ask(&format!("{}\n{}\n", chunk("Sudah"), end("refusal"))).unwrap_err().contains("refusal"));
    assert!(ask(&format!("{}\n", chunk("Sudah"))).is_err());
}

#[test]
fn presentation_focus_changes_every_practised_week() {
    let d = copy_data();
    let practice = |focus: &str, fix: &str| presentations::PracticeForm {
        topic: " Teorema  Green ".into(),
        focus: focus.into(),
        target_minutes: 3,
        seconds: 200,
        fix: fix.into(),
    };
    let focus = |t: &str| presentations::list(&d, date(t)).unwrap().focus;
    assert_eq!(focus("2027-01-20"), "alur");
    assert!(presentations::add(&d, practice("alur", " "), date("2027-01-20")).is_err());
    assert!(presentations::add(&d, practice("gaya", "Pelan"), date("2027-01-20")).is_err());
    presentations::add(&d, practice("alur", "Lebih pelan, jangan \"eh\""), date("2027-01-20")).unwrap();
    assert_eq!(focus("2027-01-24"), "alur"); // still the same week
    assert_eq!(focus("2027-01-25"), "gugup");
    assert_eq!(focus("2027-02-15"), "gugup"); // weeks without practice do not skip a focus
    presentations::add(&d, practice("tanya jawab", "Ulangi pertanyaan"), date("2027-02-15")).unwrap();
    assert_eq!(focus("2027-02-22"), "alur");
    let all = presentations::list(&d, date("2027-02-22")).unwrap().practices;
    assert_eq!((all.len(), all[0].fix.as_str()), (2, "Ulangi pertanyaan"));
    assert_eq!((all[1].topic.as_str(), all[1].fix.as_str()), ("Teorema Green", "Lebih pelan, jangan \"eh\""));
}

#[test]
fn lab_reminders() {
    let d = copy_data();
    fs::create_dir_all(d.join("semester_4/praktikum_sinyal")).unwrap();
    fs::create_dir_all(d.join("semester_4/sinyal")).unwrap();
    let lab = "praktikum_sinyal";
    let set = |day: Option<&str>, t: &str| labs::set_day(&d, lab, day.map(String::from), date(t));
    let due = |t: &str| labs::due(&d, date(t)).unwrap().into_iter().map(|l| l.date.to_string()).collect::<Vec<_>>();
    assert_eq!(labs::list(&d).unwrap().len(), 1); // only praktikum folders
    assert!(labs::set_day(&d, "sinyal", Some("Senin".into()), date("2027-01-20")).is_err());
    assert!(set(Some("Monday"), "2027-01-20").is_err());

    // Set during the holidays: nothing before classes start on 18 January.
    set(Some("Rabu"), "2026-12-26").unwrap();
    assert!(due("2027-01-13").is_empty() && due("2027-01-19").is_empty());
    assert_eq!(due("2027-01-20"), ["2027-01-20"]);
    assert_eq!(due("2027-01-26"), ["2027-01-20"]); // stays until the next lab
    assert_eq!(due("2027-01-27"), ["2027-01-27"]);

    assert!(labs::mark(&d, lab.into(), date("2027-01-19"), true, date("2027-01-20")).is_err());
    labs::mark(&d, lab.into(), date("2027-01-20"), true, date("2027-01-21")).unwrap();
    assert!(due("2027-01-21").is_empty());
    assert_eq!(due("2027-01-27"), ["2027-01-27"]);
    assert_eq!(labs::marked(&d, date("2027-01-26")).unwrap()[0].name, "Praktikum sinyal");
    assert!(labs::marked(&d, date("2027-01-27")).unwrap().is_empty());
    labs::unmark(&d, lab, date("2027-01-20")).unwrap();
    assert_eq!(due("2027-01-21"), ["2027-01-20"]);
    assert!(labs::unmark(&d, lab, date("2027-01-20")).is_err());
    labs::mark(&d, lab.into(), date("2027-01-20"), true, date("2027-01-21")).unwrap();

    // Changing the day does not ask about a lab from before the change.
    set(Some("Senin"), "2027-01-28").unwrap();
    assert!(due("2027-01-28").is_empty());
    assert_eq!(due("2027-02-01"), ["2027-02-01"]);
    set(None, "2027-02-01").unwrap();
    assert!(due("2027-02-01").is_empty() && labs::list(&d).unwrap()[0].day.is_none());
    set(Some("Senin"), "2027-02-01").unwrap();
    assert_eq!(due("2027-02-01").len(), 1);
}

#[test]
fn english_days_of_this_week() {
    let d = copy_data();
    let mark = |app: &str, day: &str, done| english::mark(&d, app.into(), date(day), done, date("2027-01-20"));
    let days = |t: &str| english::list(&d, date(t)).unwrap().into_iter().map(|a| a.days.len()).collect::<Vec<_>>();
    assert_eq!(days("2027-01-20"), [0, 0]);
    assert!(mark("Lainnya", "2027-01-20", true).is_err());
    assert!(mark("Duolingo", "2027-01-21", true).is_err()); // tomorrow
    assert!(mark("Duolingo", "2027-01-17", true).is_err()); // last week
    mark("Duolingo", "2027-01-20", true).unwrap();
    mark("Duolingo", "2027-01-20", true).unwrap(); // twice counts once
    mark("Duolingo", "2027-01-18", true).unwrap();
    mark("Stimuler", "2027-01-20", true).unwrap();
    assert_eq!(english::list(&d, date("2027-01-20")).unwrap()[0].days, [date("2027-01-18"), date("2027-01-20")]);
    mark("Duolingo", "2027-01-20", false).unwrap();
    assert_eq!(days("2027-01-20"), [1, 1]);
    assert_eq!(days("2027-02-15"), [0, 1]); // older than four weeks
    mark("Duolingo", "2027-01-18", false).unwrap();
    mark("Stimuler", "2027-01-20", false).unwrap();
    assert_eq!(days("2027-01-20"), [0, 0]);
    mark("Stimuler", "2027-01-19", true).unwrap();
    assert_eq!(days("2027-01-20"), [0, 1]);
}

#[test]
fn gym_keeps_last_and_best_sets() {
    let d = copy_data();
    let today = date("2027-01-20");
    let add = |day: &str, exercise: &str, weight_kg: f64, reps: u32, sets: u32| {
        gym::add(&d, gym::SetsForm { date: date(day), exercise: exercise.into(), weight_kg, reps, sets }, today)
    };
    assert!(gym::list(&d).unwrap().is_empty());
    add("2027-01-18", "Bench press", 42.5, 5, 1).unwrap();
    add("2027-01-20", " bench  PRESS ", 40.0, 8, 2).unwrap();
    add("2027-01-20", "Bench press", 40.0, 6, 1).unwrap();
    // Entered late, so it must not replace the newer workout.
    add("2027-01-17", "Bench press", 42.5, 4, 1).unwrap();
    add("2027-01-19", "Pull up", 0.0, 10, 1).unwrap();

    let e = gym::list(&d).unwrap();
    assert_eq!(e.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Bench press", "Pull up"]);
    assert_eq!(e[0].last.iter().map(|s| s.reps).collect::<Vec<_>>(), [8, 8, 6]);
    assert_eq!((e[0].best.weight_kg, e[0].best.reps), (42.5, 5));
    // One set per day, oldest first: the heaviest, then the most reps.
    assert_eq!(
        e[0].history.iter().map(|s| (s.date, s.weight_kg, s.reps)).collect::<Vec<_>>(),
        [(date("2027-01-17"), 42.5, 4), (date("2027-01-18"), 42.5, 5), (date("2027-01-20"), 40.0, 8)]
    );

    let before = gym::all_sets(&d, None).unwrap();
    for bad in [
        add("2027-01-21", "Squat", 40.0, 8, 1),
        add("2027-01-20", " ", 40.0, 8, 1),
        add("2027-01-20", "Squat", -1.0, 8, 1),
        add("2027-01-20", "Squat", f64::NAN, 8, 1),
        add("2027-01-20", "Squat", 40.0, 0, 1),
        add("2027-01-20", "Squat", 40.0, 8, 0),
    ] {
        assert!(bad.is_err());
    }
    assert_eq!(gym::all_sets(&d, None).unwrap(), before);
}

fn planned(exercise: &str, sets: u32, reps: u32, step_kg: f64) -> gym::Target {
    gym::Target { exercise: exercise.into(), sets, reps, step_kg }
}

fn save_program(d: &Path, old_name: Option<&str>, name: &str, exercises: Vec<gym::Target>) -> Result<(), String> {
    gym::save_program(d, gym::ProgramForm { old_name: old_name.map(String::from), name: name.into(), exercises })
}

fn log_sets(d: &Path, day: &str, exercise: &str, weight_kg: f64, reps: u32, sets: u32) {
    gym::add(d, gym::SetsForm { date: date(day), exercise: exercise.into(), weight_kg, reps, sets }, date("2027-01-31")).unwrap();
}

#[test]
fn gym_programs_suggest_the_next_weight() {
    let d = copy_data();
    let next = || {
        let p = gym::programs(&d).unwrap();
        p[0].exercises[0].next.as_ref().map(|n| (n.weight_kg, n.reached))
    };
    save_program(&d, None, "Push", vec![planned("Bench press", 3, 8, 2.5)]).unwrap();
    assert_eq!(next(), None);
    // One set short of the target: repeat the weight.
    log_sets(&d, "2027-01-18", "bench press", 40.0, 8, 2);
    log_sets(&d, "2027-01-18", "bench press", 40.0, 6, 1);
    assert_eq!(next(), Some((40.0, false)));
    // Every set reached, after a lighter warm-up.
    log_sets(&d, "2027-01-20", "Bench press", 20.0, 12, 1);
    log_sets(&d, "2027-01-20", "Bench press", 40.0, 8, 3);
    assert_eq!(next(), Some((42.5, true)));
    // A single heavy set does not hide the weight that was reached.
    log_sets(&d, "2027-01-20", "Bench press", 50.0, 3, 1);
    assert_eq!(next(), Some((42.5, true)));
    // Lighter sets after failed heavy sets do not lower the suggestion.
    log_sets(&d, "2027-01-22", "Bench press", 60.0, 8, 2);
    log_sets(&d, "2027-01-22", "Bench press", 60.0, 6, 1);
    log_sets(&d, "2027-01-22", "Bench press", 40.0, 8, 3);
    assert_eq!(next(), Some((60.0, false)));
    // With a target of one set, one failed heavier set already counts.
    save_program(&d, Some("Push"), "Push", vec![planned("Bench press", 1, 5, 2.5)]).unwrap();
    log_sets(&d, "2027-01-23", "Bench press", 65.0, 4, 1);
    log_sets(&d, "2027-01-23", "Bench press", 50.0, 8, 1);
    assert_eq!(next(), Some((65.0, false)));
}

#[test]
fn gym_programs_are_edited_in_place() {
    let d = copy_data();
    let names = || gym::programs(&d).unwrap().iter().map(|p| p.name.clone()).collect::<Vec<_>>();
    save_program(&d, None, "Push", vec![planned("Bench press", 3, 8, 2.5)]).unwrap();
    save_program(&d, None, "Pull", vec![planned("Pull up", 3, 10, 0.0)]).unwrap();
    save_program(&d, Some("Push"), " Push  A ", vec![planned("Dip", 3, 10, 0.0), planned("Bench press", 4, 6, 2.5)]).unwrap();
    assert_eq!(names(), ["Push A", "Pull"]);
    let p = gym::programs(&d).unwrap();
    assert_eq!(p[0].exercises.iter().map(|e| (e.target.exercise.as_str(), e.target.sets)).collect::<Vec<_>>(), [("Dip", 3), ("Bench press", 4)]);

    let one = || vec![planned("Squat", 3, 5, 5.0)];
    assert!(save_program(&d, None, "pull", one()).is_err());
    assert!(save_program(&d, Some("Push A"), "Pull", one()).is_err());
    assert!(save_program(&d, Some("Legs"), "Legs", one()).is_err());
    assert!(save_program(&d, None, " ", one()).is_err());
    assert!(save_program(&d, None, "Legs", vec![]).is_err());
    assert!(save_program(&d, None, "Legs", vec![planned("Squat", 3, 5, 5.0), planned("squat", 3, 5, 5.0)]).is_err());
    for bad in [planned(" ", 3, 5, 5.0), planned("Squat", 0, 5, 5.0), planned("Squat", 3, 0, 5.0), planned("Squat", 3, 5, -1.0)] {
        assert!(save_program(&d, None, "Legs", vec![bad]).is_err());
    }
    assert!(gym::delete_program(&d, "Legs").is_err());
    gym::delete_program(&d, "Push A").unwrap();
    assert_eq!(names(), ["Pull"]);
    gym::delete_program(&d, "Pull").unwrap();
    assert!(names().is_empty());
}

#[test]
fn renaming_an_exercise_merges_its_history() {
    let d = copy_data();
    log_sets(&d, "2027-01-04", "Lat Pull Down", 40.0, 8, 2);
    gym::rename_exercise(&d, "Lat Pull Down", "Lat Pull  Down").unwrap();
    log_sets(&d, "2027-01-06", "Lat Pulldown", 45.0, 8, 2);
    save_program(&d, None, "Upper", vec![planned("Lat Pull Down", 2, 8, 2.5), planned("Bicep Curl", 3, 10, 1.0)]).unwrap();
    save_program(&d, None, "Pull", vec![planned("Lat Pulldown", 2, 8, 2.5)]).unwrap();

    gym::rename_exercise(&d, "lat pull down", " Lat  Pulldown ").unwrap();
    let e = gym::list(&d).unwrap();
    assert_eq!((e.len(), e[0].name.as_str(), e[0].history.len()), (1, "Lat Pulldown", 2));
    let p = gym::programs(&d).unwrap();
    assert_eq!(p[0].exercises[0].target.exercise, "Lat Pulldown");
    assert_eq!(p[0].exercises[0].next.as_ref().unwrap().weight_kg, 47.5);

    // An exercise that is only in a program, and a change of capitals.
    gym::rename_exercise(&d, "Bicep Curl", "dumbbell curl").unwrap();
    gym::rename_exercise(&d, "dumbbell curl", "Dumbbell Curl").unwrap();
    assert_eq!(gym::programs(&d).unwrap()[0].exercises[1].target.exercise, "Dumbbell Curl");

    // Refused changes leave everything as it was.
    let all = || (gym::all_sets(&d, None).unwrap(), serde_json::to_value(gym::programs(&d).unwrap()).unwrap());
    let before = all();
    assert!(gym::rename_exercise(&d, "Lat Pulldown", "Dumbbell Curl").is_err());
    assert!(gym::rename_exercise(&d, "Squat", "Leg Press").is_err());
    assert!(gym::rename_exercise(&d, "Lat Pulldown", " ").is_err());
    assert_eq!(all(), before);
}

#[test]
fn gym_days_of_this_week() {
    let d = copy_data();
    let today = date("2027-01-20"); // Wednesday
    assert_eq!(gym::week(&d, today).unwrap().target, None);
    log_sets(&d, "2027-01-17", "Squat", 60.0, 5, 3); // last week's Sunday
    log_sets(&d, "2027-01-20", "Squat", 60.0, 5, 3);
    log_sets(&d, "2027-01-18", "Bench press", 40.0, 8, 3);
    log_sets(&d, "2027-01-18", "Dip", 0.0, 8, 3);
    gym::set_days_target(&d, 4).unwrap();
    gym::set_days_target(&d, 3).unwrap();
    let w = gym::week(&d, today).unwrap();
    assert_eq!(w.days, [date("2027-01-18"), date("2027-01-20")]);
    assert_eq!(w.target, Some(3));
    assert!(gym::set_days_target(&d, 0).is_err());
    assert!(gym::set_days_target(&d, 8).is_err());
}

#[test]
fn body_weight_has_one_value_per_day() {
    let d = copy_data();
    let today = date("2027-01-20");
    let add = |day: &str, kg: f64| gym::add_body_weight(&d, date(day), kg, today);
    add("2027-01-20", 65.5).unwrap();
    add("2027-01-13", 66.0).unwrap();
    add("2027-01-20", 65.2).unwrap(); // corrects the first entry
    let w = gym::body_weights(&d).unwrap();
    assert_eq!(w.iter().map(|w| (w.date, w.weight_kg)).collect::<Vec<_>>(), [(date("2027-01-20"), 65.2), (date("2027-01-13"), 66.0)]);
    assert!(add("2027-01-21", 65.0).is_err());
    assert!(add("2027-01-20", 6.5).is_err());
    assert!(add("2027-01-20", f64::NAN).is_err());
}

#[test]
fn daily_reminder_lists_what_is_open() {
    let d = copy_data();
    let today = date("2027-01-20");
    let open = || reminder::open_items(&d, today).unwrap_or_default();
    gym::add_body_weight(&d, today, 65.0, today).unwrap();
    assert_eq!(open(), "Duolingo dan Stimuler belum hari ini.");
    english::mark(&d, "Duolingo".into(), today, true, today).unwrap();
    assert_eq!(open(), "Stimuler belum hari ini.");
    english::mark(&d, "Stimuler".into(), today, true, today).unwrap();
    assert_eq!(open(), "");

    // Personal deadlines on 23 January (within 3 days) and 24 January (not yet).
    assignments::add(&d, form("Laporan 1", "2027-01-25")).unwrap();
    assignments::add(&d, form("Laporan 2", "2027-01-26")).unwrap();
    assert_eq!(open(), "Tugas mendesak: Laporan 1.");
    fs::create_dir_all(d.join("semester_4/praktikum_sinyal")).unwrap();
    labs::set_day(&d, "praktikum_sinyal", Some("Rabu".into()), today).unwrap();
    assert_eq!(open(), "Olah data: Praktikum sinyal.\nTugas mendesak: Laporan 1.");

    // A broken database is named once and does not hide the assignments.
    fs::write(d.join("data/steady.db"), "rusak\n".repeat(100)).unwrap();
    assert!(open().starts_with("steady.db: ") && open().ends_with("\nTugas mendesak: Laporan 1.") && open().lines().count() == 2, "{}", open());
}

#[test]
fn reminds_once_a_day() {
    let d = copy_data();
    let take = |s: &str| reminder::take(&d, s.parse().unwrap()).unwrap().is_some();
    // Wednesday from 18.30, Sunday from 08.30.
    assert!(!take("2027-01-20T18:29:00"));
    assert!(take("2027-01-20T18:30:00"));
    assert!(!take("2027-01-20T18:31:00"));
    assert!(take("2027-01-21T21:00:00")); // the Mac was asleep at 18.30
    assert!(!take("2027-01-24T08:29:00"));
    assert!(take("2027-01-24T08:30:00"));
    // Nothing open at the first check: a deadline that turns up later waits for the next day.
    let monday = date("2027-01-25");
    gym::add_body_weight(&d, monday, 65.0, monday).unwrap();
    for app in english::APPS {
        english::mark(&d, app.into(), monday, true, monday).unwrap();
    }
    assert!(!take("2027-01-25T18:30:00"));
    assignments::add(&d, form("Laporan 1", "2027-01-27")).unwrap();
    assert!(!take("2027-01-25T19:00:00"));
}

#[test]
fn daily_reminder_covers_gym_weight_and_review() {
    let d = copy_data();
    let has = |day: &str, line: &str| reminder::open_items(&d, date(day)).unwrap_or_default().contains(line);
    // Without a target there is nothing to fall behind on.
    assert!(!has("2027-01-20", "Gym"));
    gym::set_days_target(&d, 2).unwrap();
    assert!(has("2027-01-20", "Gym baru 0 dari 2 hari minggu ini."));
    let train = |day: &str| {
        let form = gym::SetsForm { date: date(day), exercise: "Squat".into(), weight_kg: 40.0, reps: 8, sets: 1 };
        gym::add(&d, form, date(day)).unwrap()
    };
    train("2027-01-20");
    assert!(!has("2027-01-20", "Gym"));
    assert!(has("2027-01-21", "Gym baru 1 dari 2 hari minggu ini."));
    train("2027-01-21");
    assert!(!has("2027-01-22", "Gym"));

    assert!(has("2027-01-20", "Berat badan"));
    gym::add_body_weight(&d, date("2027-01-13"), 65.0, date("2027-01-20")).unwrap();
    assert!(!has("2027-01-19", "Berat badan"));
    assert!(has("2027-01-20", "Berat badan"));

    assert!(!has("2027-01-22", "Evaluasi")); // Friday
    assert!(has("2027-01-23", "Evaluasi") && has("2027-01-24", "Evaluasi"));
    review::save(&d, date("2027-01-23"), &Default::default()).unwrap();
    assert!(!has("2027-01-23", "Evaluasi") && !has("2027-01-24", "Evaluasi"));
}

#[test]
fn reminds_when_studying_starts() {
    let d = copy_data();
    let take = |s: &str| reminder::take_start(&d, s.parse().unwrap()).unwrap();
    // The sample README starts at 19.00, and at 09.00 on Sunday.
    assert_eq!(take("2027-01-20T18:59:00"), None);
    assert_eq!(take("2027-01-20T19:00:00").unwrap(), "Matematika 90 menit, Laporan 60 menit.");
    assert_eq!(take("2027-01-20T19:01:00"), None);
    assert_eq!(take("2027-01-24T08:59:00"), None);
    assert_eq!(take("2027-01-24T09:00:00").unwrap(), "Rust 240 menit.");
    assert_eq!(take("2026-12-31T19:00:00"), None); // day off
    for day in ["Kamis", "Jumat"] {
        change_schedule(&d, json!([{ "day": day, "blocks": [block("Laporan", "20:00", 90)] }])).unwrap();
    }
    assert_eq!(take("2027-01-21T19:59:00"), None);
    assert!(take("2027-01-21T20:00:00").is_some());
    // Moved to later after its notification.
    change_schedule(&d, json!([{ "day": "2027-01-21", "blocks": [block("Laporan", "21:00", 90)] }])).unwrap();
    assert_eq!(take("2027-01-21T20:30:00"), None);
    assert!(take("2027-01-21T21:00:00").is_some());
    assert_eq!(take("2027-01-21T21:01:00"), None);
    // Already studying.
    start(&d, "Rust".into(), Local.with_ymd_and_hms(2027, 1, 22, 19, 50, 0).unwrap()).unwrap();
    assert_eq!(take("2027-01-22T20:00:00"), None);
}

#[test]
fn reminds_of_a_forgotten_timer() {
    let d = copy_data();
    let take = |s: &str| reminder::take_timer(&d, s.parse().unwrap()).unwrap();
    assert_eq!(take("2027-01-20T23:00:00"), None);
    // Wednesday has 150 planned minutes.
    start(&d, "Rust".into(), Local.with_ymd_and_hms(2027, 1, 20, 19, 0, 0).unwrap()).unwrap();
    assert_eq!(take("2027-01-20T21:29:00"), None);
    assert_eq!(take("2027-01-20T21:30:00").unwrap(), "Rust sudah 2 jam 30 menit. Simpan sesinya kalau sudah selesai.");
    assert_eq!(take("2027-01-20T22:29:00"), None);
    assert!(take("2027-01-20T22:30:00").is_some());
    assert!(take("2027-01-21T07:00:00").is_some()); // still counted from the day it started
}

#[test]
fn shows_each_reminder_once() {
    let d = copy_data();
    // A database from before reminders existed.
    reminder::list(&d).unwrap();
    rusqlite::Connection::open(d.join("data/steady.db")).unwrap().execute_batch("DROP TABLE reminders").unwrap();

    let at = |s: &str| s.parse::<chrono::NaiveDateTime>().unwrap();
    let now = at("2027-01-20T12:00:00");
    reminder::add(&d, at("2027-01-21T07:00:00"), "Kumpulkan\nlaporan", now).unwrap();
    reminder::add(&d, at("2027-01-20T13:00:00"), "Makan", now).unwrap();
    reminder::add(&d, at("2027-01-22T07:00:00"), "Batal", now).unwrap();
    assert!(reminder::add(&d, now, "x", now).unwrap_err().contains("Sekarang 2027-01-20 12.00"));
    assert!(reminder::add(&d, at("2027-01-21T07:00:00"), " ", now).is_err());

    let all = reminder::list(&d).unwrap();
    assert_eq!(all.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["Makan", "Kumpulkan laporan", "Batal"]);
    reminder::delete(&d, all[2].id).unwrap();
    assert!(reminder::delete(&d, all[2].id).is_err());

    let take = |s: &str| reminder::take_due(&d, at(s)).unwrap();
    assert_eq!(take("2027-01-20T12:59:59"), None);
    assert_eq!(take("2027-01-20T13:00:20").unwrap(), "Makan");
    assert_eq!(take("2027-01-20T13:00:50"), None);
    assert_eq!(take("2027-01-21T09:00:00").unwrap(), "Kumpulkan laporan (untuk 2027-01-21 07.00)");
    assert!(reminder::list(&d).unwrap().is_empty());
}

#[test]
fn counts_commits() {
    let d = copy_data();
    let repo = d.join("rust/latihan");
    fs::create_dir_all(&repo).unwrap();
    let git = |a: &[&str]| {
        let all = [&["-C", repo.to_str().unwrap(), "-c", "user.name=u", "-c", "user.email=u@localhost", "-c", "commit.gpgsign=false"], a].concat();
        assert!(Command::new("/usr/bin/git").args(all).output().unwrap().status.success());
    };
    git(&["init"]);
    let since = Local::now() - Duration::days(1);
    assert_eq!(commands::count_commits(&d.join("rust"), since).unwrap(), 0);
    git(&["commit", "--allow-empty", "-m", "a"]);
    assert_eq!(commands::count_commits(&d.join("rust"), since).unwrap(), 1);
}

#[test]
fn mcp_answers_and_reports_errors() {
    let d = copy_data();
    // Only this test goes through commands::root(), so no other test sees the variable.
    std::env::set_var("STUDY_DIR", &*d);
    let call = |name: &str, arguments: Value| {
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } });
        let r = mcp::handle(&message.to_string()).unwrap()["result"].take();
        (r["isError"].as_bool().unwrap(), r["content"][0]["text"].as_str().unwrap().to_string())
    };
    let new = json!({ "course": "Sinyal", "name": "Laporan 1", "real_deadline": "2027-02-10", "first_step": "Buka modul" });
    assert_eq!(call("add_assignment", new), (false, "Berhasil.".into()));
    assert!(call("add_assignment", json!({ "course": "Sinyal" })).0);
    assert!(call("discard_session", json!({})).0);
    assert!(call("unknown", Value::Null).0);

    let t: Value = serde_json::from_str(&call("list_assignments", json!({})).1).unwrap();
    assert_eq!(t[0]["personal_deadline"], "2027-02-08");
    assert!(call("mark_assignment", json!({ "index": 0, "line": "lama", "done": true })).0);
    assert!(!call("mark_assignment", json!({ "index": 0, "line": t[0]["line"], "done": true })).0);
    let t = assignments::list(&d).unwrap().remove(0);
    assert!(t.done);

    let card = permission_card("delete_assignment", json!({ "index": t.index, "line": t.line }));
    assert!(card.contains("Laporan 1") && card.contains("data/backups"), "{card}");
    assert!(call("delete_assignment", json!({ "index": 0, "line": "lama" })).0);
    assert_eq!(call("delete_assignment", json!({ "index": t.index, "line": t.line })), (false, "Berhasil.".into()));
    assert!(assignments::list(&d).unwrap().is_empty());

    let days: Value = serde_json::from_str(&call("week_plan", json!({})).1).unwrap();
    for day in days.as_array().unwrap() {
        assert_eq!(day["start"], day["blocks"][0]["start"]);
    }

    // "Pindahkan Integral ke Sabtu jam 9", as the assistant asks for it: both dates in one change.
    let schedule = || serde_json::from_str::<Value>(&call("list_schedule", json!({})).1).unwrap();
    let mut saturday = schedule()["days"]["2027-01-02"].clone();
    let mut integral = schedule()["days"]["2027-01-01"][0].clone();
    integral["start"] = "09:00".into();
    saturday.as_array_mut().unwrap().insert(0, integral);
    let change = json!({ "revision": schedule()["revision"], "changes": [{ "day": "2027-01-01", "blocks": [] }, { "day": "2027-01-02", "blocks": saturday }] });
    let card = permission_card("save_schedule", change.clone());
    for line in [
        "  Jadwal sekarang:\n    \"Hanya Jumat 2027-01-01, 19.00-20.30 (90 menit): Integral, Matematika. Langkah pertama: Kerjakan satu integral polinomial. Selesai kalau: 10 soal latihan\"\n",
        "  Menjadi:\n    \"Hanya Jumat 2027-01-01: libur\"\n    \"Hanya Sabtu 2027-01-02, 09.00-10.30 (90 menit): Integral, Matematika.",
        "    \"Hanya Sabtu 2027-01-02, 19.00-20.30 (90 menit): Bilangan kompleks, video 1 (alur), Matematika.",
    ] {
        assert!(card.contains(line), "{card}");
    }
    assert_eq!(blocks_on(&d, "2027-01-01").len(), 1, "the card alone changes nothing");
    assert_eq!(call("save_schedule", change.clone()), (false, "Berhasil.".into()));
    assert_eq!((blocks_on(&d, "2027-01-01").len(), blocks_on(&d, "2027-01-02").len()), (0, 2));
    assert!(call("save_schedule", change).0, "based on an older revision");

    // The card tells a weekday from a date, and where a date without its own schedule gets it.
    let card = |changes: Value| permission_card("save_schedule", json!({ "revision": 1, "changes": changes }));
    let weekly = card(json!([{ "day": "Kamis", "blocks": [block("Laporan", "19:00", 60)] }]));
    assert!(weekly.contains("\"Setiap Kamis, 19.00-20.00 (60 menit): Laporan, Laporan\""), "{weekly}");
    let single = card(json!([{ "day": "2027-01-21", "blocks": [] }]));
    assert!(single.contains("\"Kamis 2027-01-21 dari jadwal mingguan, 19.00-20.30 (90 menit): Laporan, Laporan\""), "{single}");
    let back = card(json!([{ "day": "2027-01-02", "blocks": null }]));
    assert!(back.contains("\"Sabtu 2027-01-02 kembali ke jadwal mingguan, 19.00-19.30 (30 menit): Rekam video, Video\""), "{back}");
    // The weekday may change in the same call.
    let back = card(json!([{ "day": "2027-01-02", "blocks": null }, { "day": "Sabtu", "blocks": [block("Laporan", "08:00", 60)] }]));
    assert!(back.contains("\"Sabtu 2027-01-02 kembali ke jadwal mingguan, 08.00-09.00 (60 menit): Laporan, Laporan\""), "{back}");
    // A value the lines have no place for must not be hidden.
    assert!(card(json!([{ "day": "Kamis", "blocks": [], "note": "susulan" }])).contains("susulan"));

    // The permission card shows the record behind an id.
    log_sets(&d, "2027-01-20", "Bench press", 42.5, 8, 1);
    let sets: Value = serde_json::from_str(&call("list_gym_sets", json!({ "exercise": "Bench press" })).1).unwrap();
    let card = permission_card("delete_gym_set", json!({ "id": sets[0]["id"] }));
    assert!(card.contains("Catatan sekarang: \"2027-01-20, Bench press, 42,5 kg x 8\""), "{card}");
    assert!(permission_card("delete_gym_set", json!({ "id": 999 })).contains("tidak ditemukan"));
    assert!(!call("delete_gym_set", json!({ "id": sets[0]["id"] })).0);

    // Every listed tool must be wired up in `call`.
    let list = mcp::handle(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
    for tool in list["result"]["tools"].as_array().unwrap() {
        let (_, text) = call(tool["name"].as_str().unwrap(), Value::Null);
        assert!(!text.contains("tidak dikenal"), "{text}");
    }

    assert!(mcp::handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
    assert_eq!(mcp::handle("rusak").unwrap()["error"]["code"], -32700);
    assert_eq!(mcp::handle(r#"{"jsonrpc":"2.0","id":3,"method":"server/discover"}"#).unwrap()["error"]["code"], -32601);
}

#[test]
fn chat_asks_before_changing_data() {
    let allowed = chat::read_only_tools();
    assert!(allowed.contains(&"mcp__pelacak-belajar__today".to_string()));
    assert!(!allowed.iter().any(|t| t.ends_with("add_assignment") || t.ends_with("discard_session")));

    let request = json!({ "type": "control_request", "request_id": "r1", "request": {
        "subtype": "can_use_tool", "tool_name": "mcp__pelacak-belajar__start_session", "input": { "category": "Rust" },
    } });
    let events = format!("{request}\n{}\n{}\n",
        json!({ "type": "assistant", "message": { "content": [{ "type": "text", "text": "Beres" }] } }),
        json!({ "type": "result", "is_error": true, "result": "Kuota habis" }));
    let chat = |typed: &str| {
        let (mut screen, mut sent) = (Vec::new(), Vec::new());
        chat::converse(typed.as_bytes(), &mut screen, chat::Link::new(&mut sent, chat::CLAUDE), events.as_bytes(), || unreachable!()).unwrap();
        let sent: Vec<Value> = String::from_utf8(sent).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        (String::from_utf8(screen).unwrap(), sent)
    };
    let (screen, sent) = chat("mulai Rust\ny\n/keluar\n");
    assert!(screen.contains("Memulai timer sesi belajar sekarang") && screen.contains("Kategori: \"Rust\"") && screen.contains("Beres") && screen.contains("Gagal: Kuota habis"));
    assert_eq!(sent[0]["message"]["content"], "mulai Rust");
    assert_eq!(sent[1]["response"]["request_id"], "r1");
    assert_eq!(sent[1]["response"]["response"], json!({ "behavior": "allow", "updatedInput": { "category": "Rust" } }));
    // Anything but a clear yes is a refusal, including the end of input.
    for typed in ["mulai\nt\n", "mulai\n\n", "mulai\n"] {
        assert_eq!(chat(typed).1[1]["response"]["response"]["behavior"], "deny");
    }
}

#[test]
fn chat_continues_with_antigravity_at_the_limit() {
    let lines = |events: &[Value]| events.iter().map(|e| format!("{e}\n")).collect::<String>();
    let claude = lines(&[
        json!({ "type": "assistant", "error": "rate_limit", "message": { "content": [{ "type": "text", "text": "You've hit your 5-hour limit" }] } }),
        json!({ "type": "result", "is_error": true, "result": "You've hit your 5-hour limit" }),
    ]);
    let chunk = |text: &str| json!({ "method": "session/update", "params": { "update": { "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": text } } } });
    let request = |id: &str, name: &str, input: Value| json!({ "method": "session/request_permission", "id": id, "params": { "toolCall": { "name": name, "rawInput": input } } });
    let antigravity = lines(&[
        chunk("Se"), chunk("bentar"),
        request("1", "mcp_pelacak-belajar_today", json!({ "toolSummary": "x" })),
        request("2", "run_command", json!({ "CommandLine": "rm -rf ~" })),
        request("3", "mcp_pelacak-belajar_start_session", json!({ "category": "Rust", "toolSummary": "x" })),
        request("4", "call_mcp_tool", json!({ "ServerName": "lain", "ToolName": "today", "Arguments": {} })),
        chunk("Beres"),
        json!({ "id": 3, "result": { "stopReason": "end_turn" } }),
    ]);
    let (mut screen, mut to_claude, mut to_antigravity) = (Vec::new(), Vec::new(), Vec::new());
    let agent = chat::Agent::Antigravity { session: "s1".into(), text: String::new() };
    let mut started = Some((chat::Link::new(&mut to_antigravity, agent), antigravity.as_bytes()));
    let link = chat::Link::new(&mut to_claude, chat::CLAUDE);
    chat::converse("mulai Rust\ny\n".as_bytes(), &mut screen, link, claude.as_bytes(), || Ok(started.take().unwrap())).unwrap();

    let screen = String::from_utf8(screen).unwrap();
    assert!(screen.contains("Limit Claude habis") && screen.contains("Steady: Sebentar") && screen.contains("Steady: Beres"), "{screen}");
    // Only the Steady tool that changes data reaches the user, without Antigravity's own arguments.
    assert!(screen.matches("minta izin").count() == 1 && screen.contains("Kategori: \"Rust\"") && !screen.contains("toolSummary"), "{screen}");
    let sent: Vec<Value> = String::from_utf8(to_antigravity).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(sent[0]["params"]["sessionId"], "s1");
    assert!(sent[0]["params"]["prompt"][0]["text"].as_str().unwrap().contains("Pengguna: mulai Rust"));
    assert_eq!(sent[0]["params"]["prompt"][1]["text"], "mulai Rust");
    let decisions: Vec<_> = sent[1..].iter().map(|m| (m["id"].as_str().unwrap(), m["result"]["outcome"]["optionId"].as_str().unwrap())).collect();
    assert_eq!(decisions, [("1", "allow"), ("2", "deny"), ("3", "allow"), ("4", "deny")]);

    // Without Antigravity, the limit is still reported.
    let mut screen = Vec::new();
    let link = chat::Link::new(Vec::new(), chat::CLAUDE);
    chat::converse("halo\n".as_bytes(), &mut screen, link, claude.as_bytes(), || Err(std::io::Error::other("agy tidak ada"))).unwrap();
    let screen = String::from_utf8(screen).unwrap();
    assert!(screen.contains("Gagal: You've hit your 5-hour limit") && screen.contains("agy tidak ada"), "{screen}");
}

#[test]
fn chat_streams_answers() {
    let stream = |event: Value| json!({ "type": "stream_event", "event": event }).to_string();
    let start = stream(json!({ "type": "content_block_start", "content_block": { "type": "text", "text": "" } }));
    let delta = |text: &str| stream(json!({ "type": "content_block_delta", "delta": { "type": "text_delta", "text": text } }));
    let mut link = chat::Link::new(Vec::new(), chat::CLAUDE);
    let mut read = |line: &str| serde_json::to_value(link.read(line).unwrap()).unwrap();
    assert_eq!(read(&start), json!([]));
    assert_eq!(read(&delta("Ha")), json!([{ "type": "partial", "blocks": [{ "text": "Ha" }] }]));
    assert_eq!(read(&delta("lo")), json!([{ "type": "partial", "blocks": [{ "text": "Halo" }] }]));
    // Each part of an answer starts empty.
    read(&start);
    assert_eq!(read(&delta("Lagi")), json!([{ "type": "partial", "blocks": [{ "text": "Lagi" }] }]));
}

#[test]
fn chats_are_kept_until_each_is_deleted() {
    let d = copy_data();
    gym::set_days_target(&d, 4).unwrap();
    assert!(chat::list(&d).unwrap().is_empty());
    let titles = || chat::list(&d).unwrap().into_iter().map(|c| (c.id, c.title)).collect::<Vec<_>>();
    let save = |id, items: Value| {
        // The list is sorted by the millisecond.
        std::thread::sleep(std::time::Duration::from_millis(2));
        chat::save(&d, id, Some(&items.to_string())).unwrap();
    };

    let question = json!({ "type": "user", "text": "Apa itu limit?", "files": [] });
    save(10, json!([{ "type": "note", "text": "Dilanjutkan" }, question, { "type": "user", "text": "lalu?", "files": [] }]));
    save(20, json!([{ "type": "user", "text": "", "files": [{ "name": "modul.pdf" }] }]));
    save(30, json!([{ "type": "note", "text": "Dilanjutkan" }]));
    assert_eq!(titles(), [(30, "Tanpa judul".into()), (20, "modul.pdf".into()), (10, "Apa itu limit?".into())]);

    // Continuing a chat moves it to the top and leaves the others alone.
    save(10, json!([question]));
    assert_eq!(titles().iter().map(|c| c.0).collect::<Vec<_>>(), [10, 30, 20]);
    assert_eq!(chat::load(&d, 10).unwrap(), json!([question]).to_string());

    chat::save(&d, 10, None).unwrap();
    assert!(chat::load(&d, 10).is_err());
    assert_eq!(titles().iter().map(|c| c.0).collect::<Vec<_>>(), [30, 20]);
    assert_eq!(gym::week(&d, date("2027-01-20")).unwrap().target, Some(4));
}

#[test]
fn the_single_chat_of_an_older_version_joins_the_list_once() {
    let d = copy_data();
    gym::set_days_target(&d, 4).unwrap();
    let old = r#"[{"type":"user","text":"halo","files":[]}]"#;
    let db = rusqlite::Connection::open(d.join("data/steady.db")).unwrap();
    db.execute_batch("DROP TABLE chats").unwrap();
    db.execute("INSERT INTO chat (id, items) VALUES (1, ?1)", [old]).unwrap();

    for _ in 0..2 {
        let chats = chat::list(&d).unwrap();
        assert_eq!(chats.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["halo"]);
        assert_eq!(chat::load(&d, chats[0].id).unwrap(), old);
    }
}

#[test]
fn chat_resumes_with_either_assistant() {
    let history = "Pengguna: halo\n\nAsisten: Hai\n\n";
    let resume = |agent| -> Value {
        let mut to = Vec::new();
        chat::Link::new(&mut to, agent).resume(history.into(), "lanjut".into()).unwrap();
        serde_json::from_slice(&to).unwrap()
    };
    let to_claude = resume(chat::CLAUDE);
    let to_antigravity = resume(chat::Agent::Antigravity { session: "s1".into(), text: String::new() });
    for content in [&to_claude["message"]["content"], &to_antigravity["params"]["prompt"]] {
        assert!(content[0]["text"].as_str().unwrap().contains("Pengguna: halo\n\nAsisten: Hai\n\nPengguna: lanjut"), "{content}");
        assert_eq!(content[1]["text"], "lanjut");
    }

    // Another assistant that takes over later still gets all of it.
    let mut old = chat::Link::new(Vec::new(), chat::CLAUDE);
    old.resume(history.into(), "lanjut".into()).unwrap();
    let mut to = Vec::new();
    chat::Link::new(&mut to, chat::CLAUDE).take_over(&mut old).unwrap();
    assert!(String::from_utf8(to).unwrap().contains("Pengguna: halo"));
}

#[test]
fn chat_moves_to_another_model() {
    let file = serde_json::from_value(json!({ "kind": "text", "name": "a.txt", "data": "isi" })).unwrap();
    let mut old = chat::Link::new(Vec::new(), chat::CLAUDE);
    old.record("halo".into());
    old.record(chat::content("baca", &[file]));
    let sent = |agent, old: &mut chat::Link<Vec<u8>>| -> Value {
        let mut to = Vec::new();
        chat::Link::new(&mut to, agent).take_over(old).unwrap();
        serde_json::from_slice(&to).unwrap()
    };
    let to_claude = sent(chat::CLAUDE, &mut old);
    let content = &to_claude["message"]["content"];
    assert!(content[0]["text"].as_str().unwrap().contains("Pengguna: halo"));
    assert_eq!((&content[1]["type"], &content[2]["text"]), (&json!("document"), &json!("baca")));

    old.record("lagi".into());
    let to_antigravity = sent(chat::Agent::Antigravity { session: "s1".into(), text: String::new() }, &mut old);
    assert_eq!(to_antigravity["params"]["prompt"][1], json!({ "type": "text", "text": "lagi" }));

    assert!(chat::claude_options("").is_empty());
    assert_eq!(chat::claude_options("opus"), ["--model", "opus"]);
    assert_eq!(chat::claude_options("opus:high"), ["--model", "opus", "--effort", "high"]);
    assert_eq!(chat::claude_options(":high"), ["--effort", "high"]);

    let models = chat::parse_models("Fetching available models...\ngemini-x-low\tGemini X (Low)\n");
    assert_eq!(models, [("antigravity:gemini-x-low".to_string(), "Gemini X (Low)".to_string())]);
}

/// What the terminal shows when Claude asks for `tool`, answered with no.
fn permission_card(tool: &str, input: Value) -> String {
    let request = json!({ "type": "control_request", "request_id": "r1", "request": {
        "subtype": "can_use_tool", "tool_name": format!("mcp__pelacak-belajar__{tool}"), "input": input,
    } });
    let events = format!("{request}\n{}\n", json!({ "type": "result", "is_error": false }));
    let mut screen = Vec::new();
    chat::converse("ubah\nt\n".as_bytes(), &mut screen, chat::Link::new(Vec::new(), chat::CLAUDE), events.as_bytes(), || unreachable!()).unwrap();
    String::from_utf8(screen).unwrap()
}

#[test]
fn chat_warns_before_destructive_tools() {
    let screen = permission_card("rename_exercise", json!({ "old_name": "Bench", "new_name": "Bench press" }));
    assert!(screen.find("Nama lama") < screen.find("Nama baru"), "{screen}");
    assert!(screen.contains("Akibatnya: ") && screen.contains("digabung dan tidak bisa dipisah lagi"), "{screen}");
    assert!(!screen.contains("Hanya kalau pengguna"), "{screen}");
    assert!(!permission_card("start_session", json!({ "category": "Rust" })).contains("Akibatnya"));
    for tool in mcp::tools() {
        let warned = permission_card(tool["name"].as_str().unwrap(), json!({})).contains("Akibatnya: ");
        // Saving the review deletes nothing, but it cannot be done again.
        assert_eq!(warned, tool["annotations"]["destructiveHint"] == true || tool["name"] == "save_review", "{}", tool["name"]);
    }
}

#[test]
fn chat_shows_every_review_answer_before_saving() {
    let screen = permission_card("save_review", json!({
        "video": true, "video_fix": "", "commit": false, "commit_summary": "", "reports_on_time": null, "hours": 7.5,
        "procrastination": "Main HP", "unclear_topics": "", "next_change": "Mulai jam 7", "minimum": false,
    }));
    assert!(screen.contains("Akibatnya: ") && screen.contains("hanya bisa disimpan sekali"), "{screen}");
    assert!(screen.contains("Yang paling membuat menunda: \"Main HP\""), "{screen}");
    assert!(screen.contains("Materi yang belum paham: \"kosong\""), "{screen}");
    // Left out of the call, so they would be saved as empty.
    assert!(screen.contains("Jumlah laporan: \"kosong\"") && screen.contains("Berapa kali blokir aplikasi dibuka: \"kosong\""), "{screen}");
}

#[test]
fn chat_shows_one_line_per_array_item() {
    let screen = permission_card("save_gym_program", json!({ "old_name": null, "name": "Push", "exercises": [
        { "exercise": "Bench press", "sets": 3, "reps": 8, "step_kg": 2.5 },
        { "exercise": "Dip", "sets": 4, "reps": 10, "step_kg": 0 },
    ] }));
    assert!(screen.contains("  Gerakan:\n    \"Bench press: 3 x 8, naik 2,5 kg\"\n    \"Dip: 4 x 10, naik 0 kg\"\n"), "{screen}");

    let screen = permission_card("add_scores", json!({ "scores": [
        { "date": "2027-01-20", "kind": "Kuis", "topic": "Aljabar", "correct": 7, "total": 10 },
    ] }));
    assert!(screen.contains("  Skor: \"2027-01-20, Kuis, Aljabar: 7 dari 10\"\n"), "{screen}");

    // A value the line has no place for must not be hidden.
    let screen = permission_card("add_scores", json!({ "scores": [
        { "date": "2027-01-20", "kind": "Kuis", "topic": "Aljabar", "correct": 7, "total": 10, "note": "susulan" }, "rusak",
    ] }));
    assert!(screen.contains("susulan") && screen.contains("rusak"), "{screen}");
}

#[test]
fn chat_splits_answers_into_blocks() {
    let text = "Fokusmu **Rust**.\nMulai 19.00.\n\n1. Baca bab 3\n   sampai selesai\n   - catat istilah\n   - buat contoh\n\n2. Kerjakan soal\n\nSelamat belajar.";
    assert_eq!(serde_json::to_value(chat::blocks(text)).unwrap(), json!([
        { "text": "Fokusmu **Rust**.\nMulai 19.00." },
        { "start": 1, "items": [
            { "text": "Baca bab 3\nsampai selesai", "children": [
                { "start": null, "items": [{ "text": "catat istilah", "children": [] }, { "text": "buat contoh", "children": [] }] },
            ] },
            { "text": "Kerjakan soal", "children": [] },
        ] },
        { "text": "Selamat belajar." },
    ]));
    // An indented list is still one list, and a list can start right below its introduction.
    assert_eq!(serde_json::to_value(chat::blocks("Tugas:\n  - A\n  - B")).unwrap(), json!([
        { "text": "Tugas:" },
        { "start": null, "items": [{ "text": "A", "children": [] }, { "text": "B", "children": [] }] },
    ]));
    // Tabs nest too, and text after a nested list belongs to the outer item.
    assert_eq!(serde_json::to_value(chat::blocks("1. A\n\t- x\n\n   lanjutan A")).unwrap(), json!([
        { "start": 1, "items": [{ "text": "A", "children": [
            { "start": null, "items": [{ "text": "x", "children": [] }] }, { "text": "lanjutan A" },
        ] }] },
    ]));
}

#[test]
fn chat_puts_files_in_the_message() {
    let files = |v: Value| serde_json::from_value::<Vec<chat::Attachment>>(v).unwrap();
    assert_eq!(chat::content("halo", &[]), "halo");
    let all = files(json!([
        { "kind": "image", "name": "papan.heic", "data": "aW1n" },
        { "kind": "pdf", "name": "kuis.pdf", "data": "cGRm" },
        { "kind": "text", "name": "main.rs", "data": "fn main() {}" },
    ]));
    assert_eq!(chat::content("jelaskan", &all), json!([
        { "type": "text", "text": "Gambar papan.heic:" },
        { "type": "image", "source": { "type": "base64", "media_type": "image/jpeg", "data": "aW1n" } },
        { "type": "document", "title": "kuis.pdf", "source": { "type": "base64", "media_type": "application/pdf", "data": "cGRm" } },
        { "type": "document", "title": "main.rs", "source": { "type": "text", "media_type": "text/plain", "data": "fn main() {}" } },
        { "type": "text", "text": "jelaskan" },
    ]));
    // A file alone is a message too, without an empty text the API would refuse.
    assert_eq!(chat::content("", &all[1..2]).as_array().unwrap().len(), 1);
}

#[test]
fn widget_file_follows_the_data() {
    let d = copy_data();
    let at = |s: &str| Local.from_local_datetime(&s.parse().unwrap()).unwrap();
    let read = || serde_json::from_str::<Value>(&fs::read_to_string(d.join("data/widget.json")).unwrap()).unwrap();

    let evening = at("2027-01-19T20:00:00");
    assert!(widget::update(&d, evening).unwrap());
    assert!(!widget::update(&d, evening).unwrap(), "nothing changed, so macOS is not asked to redraw");
    let today = &read()["Ok"];
    assert_eq!(today["day"], "Selasa");
    assert_eq!((&today["minutes"], &today["session"], &today["urgent"]), (&json!(0), &Value::Null, &Value::Null));
    assert!(today["planned"].as_u64().unwrap() > 0);
    assert_eq!(today["until"], at("2027-01-20T00:00:00").timestamp());

    // Personal deadlines on the 22nd and 23rd: 3 days left is urgent, 4 is not.
    assignments::add(&d, form("Nanti", "2027-01-25")).unwrap();
    widget::update(&d, evening).unwrap();
    assert_eq!(read()["Ok"]["urgent"], Value::Null);
    assignments::add(&d, form("Dekat", "2027-01-24")).unwrap();
    start(&d, "Rust".into(), evening).unwrap();
    assert!(widget::update(&d, evening).unwrap());
    assert_eq!(read()["Ok"]["urgent"], json!({ "name": "Dekat", "days_left": 3 }));
    assert_eq!(read()["Ok"]["session"], json!({ "start": evening.timestamp(), "category": "Rust" }));

    save_session(&d, evening + Duration::minutes(30), 30).unwrap();
    widget::update(&d, evening).unwrap();
    assert_eq!(read()["Ok"]["minutes"], 30);

    // An unreadable file shows as an error instead of old data.
    fs::write(d.join("tugas.md"), "rusak").unwrap();
    assert!(widget::update(&d, evening).unwrap());
    assert!(read()["Err"].as_str().unwrap().contains("tugas.md"));
}

/// An Office file with these parts, as path and XML.
fn office_file(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (path, xml) in parts {
        zip.start_file(*path, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn word_file(body: &str) -> Vec<u8> {
    office_file(&[
        // Word on the web really uses this name.
        ("_rels/.rels", r#"<Relationships><Relationship Id="rId2" Type="http://x/core-properties" Target="docProps/core.xml"/><Relationship Id="rId1" Type="http://x/officeDocument" Target="/word/document2.xml"/></Relationships>"#),
        ("word/document2.xml", &format!("<w:document><w:body>{body}</w:body></w:document>")),
    ])
}

#[test]
fn reads_text_from_word() {
    let text = |body: &str| office::text(&word_file(body)).unwrap();
    assert_eq!(
        text(r#"<w:p><w:pPr><w:tabs><w:tab w:val="left"/></w:tabs></w:pPr><w:r><w:t>Hukum </w:t></w:r><w:r><w:t>R &amp; D &lt;&#233;&gt;</w:t><w:tab/><w:t>a</w:t><w:br/><w:t>b</w:t></w:r></w:p><w:p><w:r><w:t>Dua</w:t></w:r></w:p>"#),
        "Hukum R & D <é>\ta\nb\nDua"
    );
    // One line per table row, with empty cells kept in place.
    let cell = |t: &str| format!("<w:tc><w:p><w:r><w:t>{t}</w:t></w:r></w:p></w:tc>");
    assert_eq!(text(&format!("<w:tbl><w:tr>{}{}</w:tr><w:tr>{}{}</w:tr></w:tbl>", cell("V"), cell("I"), cell(""), cell("2"))), "V\tI\n\t2");
    // Text boxes and moved text are stored twice, and deleted text is still in the file.
    assert_eq!(
        text("<w:p><mc:AlternateContent><mc:Choice><w:t>kotak</w:t></mc:Choice><mc:Fallback><w:t>kotak</w:t></mc:Fallback></mc:AlternateContent><w:moveFrom><w:t>pindah</w:t></w:moveFrom><w:del><w:delText>hapus</w:delText></w:del></w:p>"),
        "kotak"
    );
}

/// `presentation` is the inside of presentation.xml; a slide's file name without its extension is also its relationship ID.
fn powerpoint_file(presentation: &str, slides: &[(&str, &str)]) -> Vec<u8> {
    let targets: String = slides.iter().map(|(name, _)| format!(r#"<Relationship Id="{name}" Type="http://x/slide" Target="slides/{name}.xml"/>"#)).collect();
    let (presentation, targets) = (format!("<p:presentation {presentation}</p:presentation>"), format!("<Relationships>{targets}</Relationships>"));
    let paths: Vec<_> = slides.iter().map(|(name, xml)| (format!("ppt/slides/{name}.xml"), *xml)).collect();
    let mut parts = vec![
        ("_rels/.rels", r#"<Relationships><Relationship Id="rId1" Type="http://x/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#),
        ("ppt/presentation.xml", &presentation),
        ("ppt/_rels/presentation.xml.rels", &targets),
    ];
    parts.extend(paths.iter().map(|(path, xml)| (path.as_str(), *xml)));
    office_file(&parts)
}

#[test]
fn reads_text_from_powerpoint() {
    let slide = |t: &str| format!("<p:sld><p:sp><a:p><a:pPr><a:tabLst><a:tab/></a:tabLst></a:pPr><a:r><a:t>{t}</a:t></a:r><a:br><a:rPr/></a:br><a:r><a:t>lanjut</a:t></a:r></a:p></p:sp></p:sld>");
    let (closing, opening) = (slide("Penutup"), slide("Pembuka"));
    // File names follow the order of creation, not the order of the slides.
    let slides = [("slide1", closing.as_str()), ("slide10", &opening), ("slide2", r#"<p:sld><p:pic/><a:p><a:fld type="slidenum"><a:t>2</a:t></a:fld></a:p></p:sld>"#)];
    // Sections list the slides again, without a relationship.
    let order = r#"<p:sldIdLst><p:sldId id="256" r:id="slide10"/><p:sldId id="258" r:id="slide2"/><p:sldId id="257" r:id="slide1"/></p:sldIdLst><p:extLst><p14:sectionLst><p14:section><p14:sldIdLst><p14:sldId id="256"/></p14:sldIdLst></p14:section></p14:sectionLst></p:extLst>"#;
    assert_eq!(
        office::text(&powerpoint_file(&format!(">{order}"), &slides)).unwrap(),
        "Slide 1:\nPembuka\nlanjut\n\nSlide 2:\n(tanpa teks)\n\nSlide 3:\nPenutup\nlanjut"
    );
    // The numbers match the ones on the slides when the owner changed where they start.
    assert!(office::text(&powerpoint_file(&format!(r#"firstSlideNum="0">{order}"#), &slides)).unwrap().starts_with("Slide 0:\nPembuka"));
}

#[test]
fn explains_why_an_office_file_cannot_be_read() {
    let error = |content: &[u8]| office::text(content).unwrap_err();
    let word = word_file("<w:p><w:r><w:t>Isi</w:t></w:r></w:p>");
    let mut flipped = word.clone();
    let at = flipped.windows(3).position(|w| w == b"PK\x01").unwrap() / 2;
    flipped[at] ^= 0xff;
    let other = office_file(&[("_rels/.rels", r#"<Relationships><Relationship Id="rId1" Type="http://x/officeDocument" Target="xl/workbook.xml"/></Relationships>"#), ("xl/workbook.xml", "<workbook/>")]);
    for bad in [&b"bukan arsip"[..], &[], &word[..word.len() / 2], &flipped, &other, &office_file(&[("a.txt", "a")]), &word_file("<w:p></w:x>")] {
        assert!(error(bad).contains("rusak"), "{}", error(bad));
    }
    // Word and PowerPoint put an encrypted file, and every .doc or .ppt, in this older container.
    assert!(error(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1").contains("password"));

    assert!(error(&word_file("<w:p><w:drawing/></w:p>")).contains("tidak berisi teks"));
    let slides = powerpoint_file(r#"><p:sldId r:id="slide1"/>"#, &[("slide1", "<p:sld><p:pic/></p:sld>")]);
    assert!(error(&slides).contains("tidak berisi teks"));
}

#[test]
fn limits_what_an_office_file_unpacks_to() {
    let bomb = word_file(&" ".repeat(20_000_001));
    assert!(bomb.len() < 100_000);
    assert!(office::text(&bomb).unwrap_err().contains("20 MB"));

    // Slides count together, so many that each fit are refused too.
    let ids = r#"<p:sldId r:id="slide1"/>"#.repeat(3);
    let slides = powerpoint_file(&format!(">{ids}"), &[("slide1", &format!("<p:sld><a:t>a</a:t>{}</p:sld>", " ".repeat(8_000_000)))]);
    assert!(office::text(&slides).unwrap_err().contains("20 MB"));
}
