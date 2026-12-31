//! Every test uses a copy of the data in a temporary folder, never ~/Kuliah.
use crate::{records::*, review, chat, commands, mcp, plan, assignments};
use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone};
use serde_json::{json, Value};
use std::fs;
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
    assert_eq!(content(&d), changed);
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
        assert_eq!(active_session(&d).unwrap().unwrap().category, category); // read back from the file
        assert!(save_session(&d, time(started) + Duration::minutes(minutes), minutes as u32 + 1).is_err());
        save_session(&d, time(started) + Duration::minutes(minutes), minutes as u32).unwrap();
        assert!(active_session(&d).unwrap().is_none());
    }
    let s = all_sessions(&d).unwrap();
    let m = weekly_minutes(&s, date("2027-01-18"));
    assert_eq!((m["Matematika"], m["Rust"], m.len()), (135, 10, 2));
    assert_eq!(weekly_minutes(&s, date("2027-01-11"))["Rust"], 60);
}

#[test]
fn never_overwrites_a_broken_csv() {
    let d = copy_data();
    start(&d, "Rust".into(), time("2027-01-18T19:00")).unwrap();
    let broken = "start,end,category,minutes\nrusak,x,Rust,1\n";
    fs::write(d.join("data/sessions.csv"), broken).unwrap();
    assert!(save_session(&d, time("2027-01-18T20:00"), 60).is_err());
    assert_eq!(fs::read_to_string(d.join("data/sessions.csv")).unwrap(), broken);
    assert!(active_session(&d).unwrap().is_some());
}

#[test]
fn plan_and_targets() {
    let d = copy_data();
    let h = plan::today(&d, date("2026-12-26")).unwrap();
    assert_eq!(h.first_step.as_deref(), Some("Atur blokir aplikasi di HP"));
    assert_eq!(h.blocks[0].category, Some("Teori lain"));
    assert!(plan::today(&d, date("2026-12-31")).unwrap().day_off);
    assert_eq!(plan::today(&d, date("2027-01-17")).unwrap().blocks[0].category, Some("Rust"));
    let h = plan::today(&d, date("2027-01-18")).unwrap();
    assert_eq!((h.day, h.blocks[0].minutes, h.blocks[1].minutes), ("Senin", 90, 60));

    let t = plan::weekly_target(&d, date("2027-01-18")).unwrap();
    let numbers = CATEGORIES.map(|k| t[k]);
    assert_eq!(numbers, [240, 360, 120, 240, 60]);
    // Prep: 6 days without Thursday off = 5 x 90 + 240.
    let t = plan::weekly_target(&d, date("2026-12-28")).unwrap();
    assert_eq!(t.values().sum::<u32>(), 690);
    assert_eq!(plan::diagnostic_topics(&d).unwrap().iter().map(|t| t.total).sum::<u32>(), 20);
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
    assert_eq!(plan::today(&d, date("2027-01-25")).unwrap().minimum.unwrap().len(), 4);
}

#[test]
fn scores_are_validated_and_saved() {
    let d = copy_data();
    let s = |correct| Score { date: date("2026-12-29"), kind: "quiz".into(), topic: "Sinyal, bab 1".into(), correct, total: 10 };
    assert!(add_scores(&d, vec![s(11)]).is_err());
    assert!(add_scores(&d, vec![Score { kind: "kuis".into(), ..s(7) }]).is_err());
    add_scores(&d, vec![s(7)]).unwrap();
    add_scores(&d, vec![s(8)]).unwrap();
    let all = all_scores(&d).unwrap();
    assert_eq!((all.len(), all[1].correct, all[0].topic.as_str()), (2, 8, "Sinyal, bab 1"));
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
    assert!(assignments::list(&d).unwrap()[0].done);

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
        chat::converse(typed.as_bytes(), &mut screen, &mut sent, events.as_bytes()).unwrap();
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
