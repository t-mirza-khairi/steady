//! MCP server over stdin/stdout (`pelacak-belajar --mcp`), exposing the same commands as the app.
use crate::commands as c;
use crate::files::AppResult;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, Write};

const VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];

const INSTRUCTIONS: &str = "Steady mencatat jadwal belajar, tugas, sesi belajar, skor, latihan presentasi, hari lab, latihan bahasa Inggris di Duolingo dan Stimuler, latihan gym, berat badan, evaluasi mingguan, dan pengingat milik pengguna. \
Deadline pribadi selalu H-2 dari deadline asli, dan tepat waktu dinilai terhadap deadline pribadi. \
Jangan mengarang data: isi jadwal, durasi, skor, hari lab, catatan latihan, hari latihan bahasa Inggris, beban, repetisi, dan target gym, berat badan, dan jawaban evaluasi harus berasal dari pengguna. Di evaluasi, hanya video, commit, dan jam belajar yang boleh diisi dari data Steady.";

/// Every property is required; optional answers are sent as null or an empty string.
fn tool(name: &str, description: &str, read_only: bool, properties: Value) -> Value {
    let required: Vec<_> = properties.as_object().unwrap().keys().collect();
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required },
        "annotations": { "readOnlyHint": read_only, "destructiveHint": (name.starts_with("delete_") || ["discard_session", "rename_exercise"].contains(&name)), "openWorldHint": false },
    })
}

pub fn tools() -> Vec<Value> {
    let text = |d: &str| json!({ "type": "string", "description": d });
    let date = |d: &str| json!({ "type": "string", "format": "date", "description": d });
    let count = |d: &str| json!({ "type": ["integer", "null"], "minimum": 0, "description": d });
    let yes_no = |d: &str| json!({ "type": ["boolean", "null"], "description": d });
    let index = json!({ "type": "integer", "minimum": 0, "description": "Nomor tugas, index dari list_assignments" });
    let line = text("Baris tugas, line dari list_assignments yang disalin persis");
    let real_deadline = date("Deadline asli, YYYY-MM-DD");
    let id = |list: &str| json!({ "type": "integer", "description": format!("Nomor catatan, id dari {list}") });
    let first_step = text("Langkah pertama yang selesai dalam 5 menit");
    vec![
        tool("today", "Fokus hari ini, langkah pertama, dan blok belajar.", true, json!({})),
        tool("list_schedule", "Jadwal belajar: isi tiap hari dalam seminggu (Senin sampai Minggu, berulang), isi tanggal yang punya jadwal sendiri (YYYY-MM-DD, menggantikan jadwal mingguan di tanggal itu), dan revision. Daftar kosong = libur.", true, json!({})),
        tool("save_schedule", "Mengubah jadwal belajar. Isi setiap hari yang disebut diganti seluruhnya. Panggil list_schedule dulu; kirim ulang juga kegiatan di hari itu yang tidak berubah, \
              dan untuk tanggal tanpa jadwal sendiri, salin dulu isi hari mingguannya. Hari yang tidak disebut tetap. Untuk memindahkan kegiatan, kirim hari asal dan hari tujuan dalam satu panggilan: semuanya tersimpan, atau tidak sama sekali. \
              Pakai nama hari hanya kalau pengguna mau mengubah semua minggu. Kalau tidak jelas, tanyakan. Jam, durasi, dan kategori yang tidak disebut pengguna juga ditanyakan.", false, json!({
            "revision": { "type": "integer", "description": "Nomor versi, revision dari list_schedule" },
            "changes": { "type": "array", "description": "Hari yang diubah", "minItems": 1, "items": {
                "type": "object",
                "required": ["day", "blocks"],
                "additionalProperties": false,
                "properties": {
                    "day": text("YYYY-MM-DD untuk satu tanggal saja, atau Senin sampai Minggu untuk setiap minggu"),
                    "blocks": { "type": ["array", "null"], "description": "Semua kegiatan hari itu. Kosong = libur. null = tanggal itu kembali mengikuti jadwal mingguan", "items": {
                        "type": "object",
                        "required": ["name", "category", "start", "minutes", "first_step", "done_when"],
                        "additionalProperties": false,
                        "properties": {
                            "name": text("Nama kegiatan"),
                            "category": { "type": ["string", "null"], "description": "Salah satu dari list_categories, atau null kalau tidak masuk target" },
                            "start": text("Jam mulai, HH:MM"),
                            "minutes": { "type": "integer", "minimum": 5, "maximum": 720, "description": "Durasi dalam menit" },
                            "first_step": { "type": ["string", "null"], "description": "Langkah pertama yang selesai dalam 5 menit, atau null" },
                            "done_when": { "type": ["string", "null"], "description": "Selesai kalau, atau null" },
                        },
                    } },
                },
            } },
        })),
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
        tool("delete_assignment", "Menghapus satu tugas dari tugas.md. Hanya kalau pengguna memintanya. Panggil list_assignments dulu.", false, json!({ "index": index, "line": line })),
        tool("active_session", "Sesi belajar yang sedang berjalan, atau null.", true, json!({})),
        tool("list_categories", "Kategori belajar yang bisa dipakai.", true, json!({})),
        tool("add_category", "Menambah kategori belajar. Hanya kalau pengguna memintanya.", false, json!({ "name": text("Nama kategori, paling panjang 24 huruf") })),
        tool("delete_category", "Menghapus kategori tambahan yang belum dipakai sesi. Hanya kalau pengguna memintanya.", false, json!({ "name": text("Nama kategori, dari list_categories") })),
        tool("start_session", "Memulai timer sesi belajar sekarang.", false, json!({
            "category": text("Kategori, salah satu dari list_categories"),
        })),
        tool("save_session", "Mengakhiri sesi yang berjalan sekarang dan menyimpannya.", false, json!({
            "minutes": { "type": "integer", "minimum": 1, "description": "Menit belajar yang diakui pengguna, paling banyak lama timer berjalan" },
        })),
        tool("discard_session", "Membuang sesi yang berjalan tanpa menyimpannya. Tidak bisa dibatalkan.", false, json!({})),
        tool("list_sessions", "Sesi belajar yang sudah disimpan, terbaru di atas.", true, json!({ "since": date("Tanggal paling awal, YYYY-MM-DD") })),
        tool("update_session", "Mengoreksi kategori dan menit satu sesi yang sudah disimpan. Panggil list_sessions dulu; kirim ulang juga isi yang tidak berubah.", false, json!({
            "id": id("list_sessions"),
            "category": text("Kategori, salah satu dari list_categories"),
            "minutes": { "type": "integer", "minimum": 1, "description": "Menit belajar yang diakui pengguna, paling banyak lama timer berjalan" },
        })),
        tool("delete_session", "Menghapus satu sesi belajar yang sudah disimpan. Hanya kalau pengguna memintanya.", false, json!({ "id": id("list_sessions") })),
        tool("todays_minutes", "Menit belajar hari ini per kategori, dari sesi yang sudah disimpan.", true, json!({})),
        tool("week_plan", "Jadwal Senin sampai Minggu pekan ini dan menit belajar yang sudah disimpan per hari.", true, json!({})),
        tool("hours_progress", "Menit belajar dan target per kategori, sampai 8 minggu terakhir.", true, json!({})),
        tool("on_time_progress", "Jumlah tugas yang selesai H-2 dari yang sudah bisa dinilai.", true, json!({})),
        tool("output_progress", "Jumlah video latihan dan commit Rust minggu ini.", true, json!({})),
        tool("list_materials", "File materi per mata kuliah di semester_4/, terbaru di atas. path relatif terhadap semester_4/.", true, json!({})),
        tool("list_scores", "Semua skor tes diagnostik dan kuis.", true, json!({})),
        tool("diagnostic_topics", "Topik tes diagnostik dan jumlah soalnya.", true, json!({})),
        tool("add_scores", "Menambah skor tes diagnostik atau kuis.", false, json!({
            "scores": { "type": "array", "description": "Skor", "minItems": 1, "items": {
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
        tool("update_score", "Mengoreksi satu skor. Panggil list_scores dulu; kirim ulang juga isi yang tidak berubah.", false, json!({
            "id": id("list_scores"),
            "date": date("Tanggal tes, YYYY-MM-DD"),
            "kind": { "type": "string", "enum": crate::records::SCORE_KINDS, "description": "Jenis" },
            "topic": text("Topik"),
            "correct": { "type": "integer", "minimum": 0, "description": "Jawaban benar" },
            "total": { "type": "integer", "minimum": 1, "description": "Jumlah soal" },
        })),
        tool("delete_score", "Menghapus satu skor. Hanya kalau pengguna memintanya.", false, json!({ "id": id("list_scores") })),
        tool("list_presentations", "Latihan presentasi, terbaru di atas, dan fokus latihan minggu ini.", true, json!({})),
        tool("add_presentation", "Mencatat satu latihan presentasi hari ini.", false, json!({
            "topic": text("Materi yang dijelaskan"),
            "focus": { "type": "string", "enum": crate::presentations::FOCUSES, "description": "Fokus latihan" },
            "target_minutes": { "type": "integer", "enum": crate::presentations::TARGET_MINUTES, "description": "Target menit" },
            "seconds": { "type": "integer", "minimum": 1, "description": "Lama bicara sebenarnya dalam detik, dari pengguna" },
            "fix": text("Satu hal yang diperbaiki di latihan berikutnya"),
        })),
        tool("update_presentation", "Mengoreksi satu latihan presentasi. Tanggalnya tetap. Panggil list_presentations dulu; kirim ulang juga isi yang tidak berubah.", false, json!({
            "id": id("list_presentations"),
            "topic": text("Materi yang dijelaskan"),
            "focus": { "type": "string", "enum": crate::presentations::FOCUSES, "description": "Fokus latihan" },
            "target_minutes": { "type": "integer", "enum": crate::presentations::TARGET_MINUTES, "description": "Target menit" },
            "seconds": { "type": "integer", "minimum": 1, "description": "Lama bicara sebenarnya dalam detik, dari pengguna" },
            "fix": text("Satu hal yang diperbaiki di latihan berikutnya"),
        })),
        tool("delete_presentation", "Menghapus satu latihan presentasi. Hanya kalau pengguna memintanya.", false, json!({ "id": id("list_presentations") })),
        tool("list_labs", "Mata kuliah praktikum dan hari labnya. day null = belum diatur.", true, json!({})),
        tool("set_lab_day", "Mengatur hari lab satu praktikum, atau null untuk menghapusnya.", false, json!({
            "folder": text("Folder praktikum, folder dari list_labs"),
            "day": { "type": ["string", "null"], "description": "Hari lab, Senin sampai Minggu, atau null" },
        })),
        tool("due_labs", "Praktikum yang datanya belum diolah, dari hari ini sampai 6 hari lalu.", true, json!({})),
        tool("mark_lab", "Menandai data praktikum sudah diolah, atau hari itu tidak ada lab. Panggil due_labs dulu.", false, json!({
            "folder": text("Folder praktikum, folder dari due_labs"),
            "date": date("Tanggal lab, date dari due_labs"),
            "processed": { "type": "boolean", "description": "Data sudah diolah (tidak = hari itu tidak ada lab), true atau false" },
        })),
        tool("marked_labs", "Praktikum yang sudah ditandai, dari hari ini sampai 6 hari lalu. processed false = hari itu tidak ada lab.", true, json!({})),
        tool("unmark_lab", "Membatalkan tanda praktikum, sehingga datanya kembali menunggu diolah. Panggil marked_labs dulu.", false, json!({
            "folder": text("Folder praktikum, folder dari marked_labs"),
            "date": date("Tanggal lab, date dari marked_labs"),
        })),
        tool("english_days", "Tanggal latihan bahasa Inggris di Duolingo dan Stimuler, 4 minggu terakhir.", true, json!({})),
        tool("mark_english", "Menandai pengguna sudah atau belum latihan di satu aplikasi bahasa Inggris. Hanya hari di minggu ini, sampai hari ini.", false, json!({
            "app": { "type": "string", "enum": crate::english::APPS, "description": "Aplikasi" },
            "date": date("Tanggal latihan, YYYY-MM-DD"),
            "done": { "type": "boolean", "description": "Sudah latihan" },
        })),
        tool("list_gym", "Gerakan gym, terbaru di atas: semua set di latihan terakhir, set terberat, dan set terberat tiap hari latihan (history).", true, json!({})),
        tool("add_gym_sets", "Mencatat set gym yang beban dan repetisinya sama. Panggil sekali per kombinasi, misalnya dua kali untuk 40 kg 2x8 lalu 1x6.", false, json!({
            "date": date("Tanggal latihan, YYYY-MM-DD, paling lambat hari ini"),
            "exercise": text("Nama gerakan. Pakai nama dari list_gym kalau sudah ada"),
            "weight_kg": { "type": "number", "minimum": 0, "maximum": 1000, "description": "Beban dalam kg, 0 = tanpa beban tambahan" },
            "reps": { "type": "integer", "minimum": 1, "maximum": 1000, "description": "Repetisi per set" },
            "sets": { "type": "integer", "minimum": 1, "maximum": 20, "description": "Jumlah set yang sama" },
        })),
        tool("list_gym_sets", "Semua set satu gerakan, hari terbaru di atas.", true, json!({ "exercise": text("Nama gerakan, dari list_gym") })),
        tool("update_gym_set", "Mengoreksi satu set gym. Panggil list_gym_sets dulu; kirim ulang juga isi yang tidak berubah.", false, json!({
            "id": id("list_gym_sets"),
            "date": date("Tanggal latihan, YYYY-MM-DD, paling lambat hari ini"),
            "exercise": text("Nama gerakan. Pakai nama dari list_gym kalau sudah ada"),
            "weight_kg": { "type": "number", "minimum": 0, "maximum": 1000, "description": "Beban dalam kg, 0 = tanpa beban tambahan" },
            "reps": { "type": "integer", "minimum": 1, "maximum": 1000, "description": "Repetisi" },
        })),
        tool("delete_gym_set", "Menghapus satu set gym. Hanya kalau pengguna memintanya.", false, json!({ "id": id("list_gym_sets") })),
        tool("list_gym_programs", "Program gym dan target tiap gerakan. next = beban berikutnya, reached = target tercapai di latihan terakhir, null = belum pernah dilatih.", true, json!({})),
        tool("save_gym_program", "Membuat program gym, atau mengganti seluruh isi program yang ada. Target harus dari pengguna. Panggil list_gym_programs dulu; kirim ulang juga gerakan yang tidak berubah.", false, json!({
            "old_name": { "type": ["string", "null"], "description": "Nama program yang diganti, atau null untuk program baru" },
            "name": text("Nama program, misalnya Push"),
            "exercises": { "type": "array", "description": "Gerakan", "minItems": 1, "items": {
                "type": "object",
                "required": ["exercise", "sets", "reps", "step_kg"],
                "properties": {
                    "exercise": text("Nama gerakan. Pakai nama dari list_gym kalau sudah ada"),
                    "sets": { "type": "integer", "minimum": 1, "maximum": 20 },
                    "reps": { "type": "integer", "minimum": 1, "maximum": 1000, "description": "Target repetisi di setiap set" },
                    "step_kg": { "type": "number", "minimum": 0, "maximum": 100, "description": "Kenaikan beban saat target tercapai, 0 = tidak naik" },
                },
            } },
        })),
        tool("delete_gym_program", "Menghapus program gym. Hanya kalau pengguna memintanya. Catatan set tidak ikut terhapus.", false, json!({ "name": text("Nama program, name dari list_gym_programs") })),
        tool("rename_exercise", "Mengganti nama gerakan gym di semua catatan set dan semua program. Kalau nama baru sudah dipakai, riwayat keduanya digabung dan tidak bisa dipisah lagi. Hanya kalau pengguna memintanya.", false, json!({
            "old_name": text("Nama lama, dari list_gym atau list_gym_programs"),
            "new_name": text("Nama baru. Untuk menggabungkan, pakai nama gerakan yang sudah ada"),
        })),
        tool("gym_week", "Tanggal latihan gym minggu ini dan target hari per minggu.", true, json!({})),
        tool("set_gym_target", "Mengatur target hari latihan gym per minggu.", false, json!({ "days": { "type": "integer", "minimum": 1, "maximum": 7, "description": "Hari per minggu" } })),
        tool("list_body_weights", "Catatan berat badan, terbaru di atas.", true, json!({})),
        tool("add_body_weight", "Mencatat berat badan. Nilai lama di tanggal yang sama diganti.", false, json!({
            "date": date("Tanggal timbang, YYYY-MM-DD, paling lambat hari ini"),
            "weight": { "type": "number", "minimum": 20, "maximum": 400, "description": "Berat badan dalam kg" },
        })),
        tool("delete_body_weight", "Menghapus catatan berat badan di satu tanggal. Hanya kalau pengguna memintanya.", false, json!({ "date": date("Tanggal timbang, date dari list_body_weights") })),
        tool("list_reminders", "Pengingat yang belum muncul, paling dekat di atas, dan waktu sekarang di now.", true, json!({})),
        tool("add_reminder", "Membuat pengingat sekali muncul sebagai notifikasi. Panggil list_reminders dulu untuk tahu waktu sekarang. \
              Tidak bisa berulang, dan Steady harus terbuka saat waktunya. Kalau jamnya tidak disebut, tanyakan ke pengguna.", false, json!({
            "date": date("Tanggal, YYYY-MM-DD"), "time": text("Jam, HH:MM waktu setempat"), "text": text("Isi pengingat"),
        })),
        tool("delete_reminder", "Menghapus pengingat yang belum muncul. Hanya kalau pengguna memintanya. Panggil list_reminders dulu.", false, json!({ "id": id("list_reminders") })),
        tool("todays_review", "Isi evaluasi bertanggal hari ini, atau null.", true, json!({})),
        tool("save_review", "Menyimpan evaluasi mingguan untuk hari ini. Hanya bisa sekali. \
              Video, commit, dan jam belajar boleh dari data; yang lain, kalau tidak dijawab pengguna, diisi null atau teks kosong.", false, json!({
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
            "minimum": { "type": "boolean", "description": "Minggu depan memakai versi minimum" },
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
        "list_schedule" => show(c::list_schedule()),
        "save_schedule" => saved(c::save_schedule(arg(a, "revision")?, arg(a, "changes")?)),
        "list_assignments" => show(c::list_assignments()),
        "add_assignment" => saved(c::add_assignment(parse(a)?)),
        "update_assignment" => saved(c::update_assignment(arg(a, "index")?, arg(a, "line")?, parse(a)?)),
        "mark_assignment" => saved(c::mark_assignment(arg(a, "index")?, arg(a, "line")?, arg(a, "done")?)),
        "delete_assignment" => saved(c::delete_assignment(arg(a, "index")?, arg(a, "line")?)),
        "active_session" => show(c::active_session()),
        "list_categories" => show(c::list_categories()),
        "add_category" => saved(c::add_category(arg(a, "name")?)),
        "delete_category" => saved(c::delete_category(arg(a, "name")?)),
        "start_session" => show(c::start_session(arg(a, "category")?)),
        "save_session" => saved(c::save_session(chrono::Local::now(), arg(a, "minutes")?)),
        "discard_session" => saved(c::discard_session()),
        "list_sessions" => show(c::list_sessions(Some(arg(a, "since")?))),
        "update_session" => saved(c::update_session(arg(a, "id")?, arg(a, "category")?, arg(a, "minutes")?)),
        "delete_session" => saved(c::delete_session(arg(a, "id")?)),
        "todays_minutes" => show(c::todays_minutes()),
        "week_plan" => show(c::week_plan()),
        "hours_progress" => show(c::hours_progress()),
        "on_time_progress" => show(c::on_time_progress()),
        "output_progress" => show(c::output_progress()),
        "list_materials" => show(c::list_materials()),
        "list_scores" => show(c::list_scores()),
        "diagnostic_topics" => show(c::diagnostic_topics()),
        "add_scores" => saved(c::add_scores(arg(a, "scores")?)),
        "update_score" => saved(c::update_score(arg(a, "id")?, parse(a)?)),
        "delete_score" => saved(c::delete_score(arg(a, "id")?)),
        "list_presentations" => show(c::list_presentations()),
        "add_presentation" => saved(c::add_presentation(parse(a)?)),
        "update_presentation" => saved(c::update_presentation(arg(a, "id")?, parse(a)?)),
        "delete_presentation" => saved(c::delete_presentation(arg(a, "id")?)),
        "list_labs" => show(c::list_labs()),
        "set_lab_day" => saved(c::set_lab_day(arg(a, "folder")?, arg(a, "day")?)),
        "due_labs" => show(c::due_labs()),
        "mark_lab" => saved(c::mark_lab(arg(a, "folder")?, arg(a, "date")?, arg(a, "processed")?)),
        "marked_labs" => show(c::marked_labs()),
        "unmark_lab" => saved(c::unmark_lab(arg(a, "folder")?, arg(a, "date")?)),
        "english_days" => show(c::english_days()),
        "mark_english" => saved(c::mark_english(arg(a, "app")?, arg(a, "date")?, arg(a, "done")?)),
        "list_gym" => show(c::list_gym()),
        "add_gym_sets" => saved(c::add_gym_sets(parse(a)?)),
        "list_gym_sets" => show(c::list_gym_sets(Some(arg(a, "exercise")?))),
        "update_gym_set" => saved(c::update_gym_set(arg(a, "id")?, parse(a)?)),
        "delete_gym_set" => saved(c::delete_gym_set(arg(a, "id")?)),
        "list_gym_programs" => show(c::list_gym_programs()),
        "save_gym_program" => saved(c::save_gym_program(parse(a)?)),
        "delete_gym_program" => saved(c::delete_gym_program(arg(a, "name")?)),
        "rename_exercise" => saved(c::rename_exercise(arg(a, "old_name")?, arg(a, "new_name")?)),
        "gym_week" => show(c::gym_week()),
        "set_gym_target" => saved(c::set_gym_target(arg(a, "days")?)),
        "list_body_weights" => show(c::list_body_weights()),
        "add_body_weight" => saved(c::add_body_weight(arg(a, "date")?, arg(a, "weight")?)),
        "delete_body_weight" => saved(c::delete_body_weight(arg(a, "date")?)),
        "list_reminders" => show(c::list_reminders()),
        "add_reminder" => saved(c::add_reminder(arg(a, "date")?, arg(a, "time")?, arg(a, "text")?)),
        "delete_reminder" => saved(c::delete_reminder(arg(a, "id")?)),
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
