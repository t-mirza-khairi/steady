//! MCP server over stdin/stdout (`pelacak-belajar --mcp`), exposing the same commands as the app.
use crate::commands as c;
use crate::files::AppResult;
use crate::records::CATEGORIES;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, Write};

const VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];

const INSTRUCTIONS: &str = "Steady mencatat tugas, sesi belajar, skor, dan evaluasi mingguan milik pengguna. \
Deadline pribadi selalu H-2 dari deadline asli, dan tepat waktu dinilai terhadap deadline pribadi. \
Jangan mengarang data: durasi, skor, dan jawaban evaluasi harus berasal dari pengguna.";

/// Every property is required; optional answers are sent as null or an empty string.
fn tool(name: &str, description: &str, read_only: bool, properties: Value) -> Value {
    let required: Vec<_> = properties.as_object().unwrap().keys().collect();
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required },
        "annotations": { "readOnlyHint": read_only, "destructiveHint": name == "discard_session", "openWorldHint": false },
    })
}

pub fn tools() -> Vec<Value> {
    let text = |d: &str| json!({ "type": "string", "description": d });
    let date = |d: &str| json!({ "type": "string", "format": "date", "description": d });
    let count = |d: &str| json!({ "type": ["integer", "null"], "minimum": 0, "description": d });
    let yes_no = |d: &str| json!({ "type": ["boolean", "null"], "description": d });
    let index = json!({ "type": "integer", "minimum": 0, "description": "index dari list_assignments" });
    let line = text("line dari list_assignments, disalin persis");
    let real_deadline = date("Deadline asli, YYYY-MM-DD");
    let first_step = text("Langkah pertama yang selesai dalam 5 menit");
    vec![
        tool("today", "Fokus hari ini, langkah pertama, dan blok belajar.", true, json!({})),
        tool("list_assignments", "Semua tugas. Yang belum selesai di atas, urut deadline.", true, json!({})),
        tool("add_assignment", "Menambah tugas. Deadline pribadi dihitung otomatis.", false, json!({
            "course": text("Mata kuliah"), "name": text("Nama tugas"), "real_deadline": real_deadline, "first_step": first_step,
        })),
        tool("update_assignment", "Mengubah tugas. Panggil list_assignments dulu; kirim ulang juga isi yang tidak berubah.", false, json!({
            "index": index, "line": line,
            "course": text("Mata kuliah"), "name": text("Nama tugas"), "real_deadline": real_deadline, "first_step": first_step,
        })),
        tool("mark_assignment", "Menandai tugas selesai (tanggal hari ini) atau belum. Panggil list_assignments dulu.", false, json!({
            "index": index, "line": line, "done": { "type": "boolean", "description": "Sudah selesai" },
        })),
        tool("active_session", "Sesi belajar yang sedang berjalan, atau null.", true, json!({})),
        tool("start_session", "Memulai timer sesi belajar sekarang.", false, json!({
            "category": { "type": "string", "enum": CATEGORIES, "description": "Kategori" },
        })),
        tool("save_session", "Mengakhiri sesi yang berjalan sekarang dan menyimpannya.", false, json!({
            "minutes": { "type": "integer", "minimum": 1, "description": "Menit belajar yang diakui pengguna, paling banyak lama timer berjalan" },
        })),
        tool("discard_session", "Membuang sesi yang berjalan tanpa menyimpannya. Tidak bisa dibatalkan.", false, json!({})),
        tool("hours_progress", "Menit belajar dan target per kategori, sampai 8 minggu terakhir.", true, json!({})),
        tool("on_time_progress", "Jumlah tugas yang selesai H-2 dari yang sudah bisa dinilai.", true, json!({})),
        tool("output_progress", "Jumlah video latihan dan commit Rust minggu ini.", true, json!({})),
        tool("list_scores", "Semua skor tes diagnostik dan kuis.", true, json!({})),
        tool("diagnostic_topics", "Topik tes diagnostik dan jumlah soalnya.", true, json!({})),
        tool("add_scores", "Menambah skor tes diagnostik atau kuis.", false, json!({
            "scores": { "type": "array", "minItems": 1, "items": {
                "type": "object",
                "required": ["date", "kind", "topic", "correct", "total"],
                "properties": {
                    "date": date("Tanggal tes, YYYY-MM-DD"),
                    "kind": { "type": "string", "enum": crate::records::SCORE_KINDS },
                    "topic": text("Untuk tes diagnostik, pakai nama dari diagnostic_topics"),
                    "correct": { "type": "integer", "minimum": 0 },
                    "total": { "type": "integer", "minimum": 1 },
                },
            } },
        })),
        tool("todays_review", "Isi evaluasi bertanggal hari ini, atau null.", true, json!({})),
        tool("save_review", "Menyimpan evaluasi mingguan untuk hari ini. Hanya bisa sekali. \
              Yang tidak dijawab pengguna diisi null atau teks kosong.", false, json!({
            "video": yes_no("Ada video latihan?"),
            "video_fix": text("Satu hal yang diperbaiki di video"),
            "commit": yes_no("Ada commit kode?"),
            "commit_summary": text("Yang dibuat"),
            "reports_on_time": count("Laporan selesai H-2"),
            "reports_total": count("Jumlah laporan"),
            "hours": { "type": ["number", "null"], "minimum": 0, "description": "Jam belajar kira-kira" },
            "block_overrides": count("Berapa kali blokir aplikasi dibuka"),
            "procrastination": text("Yang paling membuat menunda"),
            "unclear_topics": text("Materi yang belum paham"),
            "next_change": text("Satu perubahan untuk minggu depan"),
            "minimum": { "type": "boolean", "description": "true = minggu depan memakai versi minimum" },
        })),
    ]
}

fn parse<T: DeserializeOwned>(v: &Value) -> AppResult<T> {
    T::deserialize(v).map_err(|e| format!("Argumen tidak valid: {e}"))
}

fn arg<T: DeserializeOwned>(args: &Value, key: &str) -> AppResult<T> {
    parse(&args[key]).map_err(|e| format!("{key}: {e}"))
}

fn show<T: Serialize>(result: AppResult<T>) -> AppResult<String> {
    serde_json::to_string(&result?).map_err(|e| e.to_string())
}

fn saved(result: AppResult<()>) -> AppResult<String> {
    result.map(|()| "Berhasil.".into())
}

fn call(name: &str, a: &Value) -> AppResult<String> {
    match name {
        "today" => show(c::today()),
        "list_assignments" => show(c::list_assignments()),
        "add_assignment" => saved(c::add_assignment(parse(a)?)),
        "update_assignment" => saved(c::update_assignment(arg(a, "index")?, arg(a, "line")?, parse(a)?)),
        "mark_assignment" => saved(c::mark_assignment(arg(a, "index")?, arg(a, "line")?, arg(a, "done")?)),
        "active_session" => show(c::active_session()),
        "start_session" => show(c::start_session(arg(a, "category")?)),
        "save_session" => saved(c::save_session(chrono::Local::now(), arg(a, "minutes")?)),
        "discard_session" => saved(c::discard_session()),
        "hours_progress" => show(c::hours_progress()),
        "on_time_progress" => show(c::on_time_progress()),
        "output_progress" => show(c::output_progress()),
        "list_scores" => show(c::list_scores()),
        "diagnostic_topics" => show(c::diagnostic_topics()),
        "add_scores" => saved(c::add_scores(arg(a, "scores")?)),
        "todays_review" => show(c::todays_review()),
        "save_review" => saved(c::save_review(parse(a)?)),
        _ => Err(format!("Tool \"{name}\" tidak dikenal.")),
    }
}

/// Answers one JSON-RPC message. Notifications get no answer.
pub fn handle(line: &str) -> Option<Value> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "Parse error" } }));
    };
    let id = message.get("id")?;
    let params = &message["params"];
    let result = match message["method"].as_str().unwrap_or_default() {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            json!({
                "protocolVersion": VERSIONS.iter().find(|v| **v == asked).unwrap_or(&VERSIONS[0]),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "pelacak-belajar", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS,
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => {
            let result = call(params["name"].as_str().unwrap_or_default(), &params["arguments"]);
            let failed = result.is_err();
            json!({ "content": [{ "type": "text", "text": result.unwrap_or_else(|e| e) }], "isError": failed })
        }
        _ => return Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "Method not found" } })),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

pub fn serve() -> std::io::Result<()> {
    let mut out = std::io::stdout();
    for line in std::io::stdin().lock().lines() {
        if let Some(answer) = handle(&line?) {
            writeln!(out, "{answer}")?;
            out.flush()?;
        }
    }
    Ok(())
}
