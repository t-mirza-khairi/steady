//! Perintah yang dipanggil tampilan.
use crate::berkas::{nama, Hasil};
use crate::{catatan, evaluasi, rencana, tugas};
use chrono::{DateTime, Days, Local, NaiveDate, TimeZone};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// KULIAH_DIR dipakai untuk mencoba aplikasi dengan salinan data.
fn akar() -> PathBuf {
    std::env::var_os("KULIAH_DIR").map_or_else(|| "/Users/me/Kuliah".into(), PathBuf::from)
}

fn hari_ini_lokal() -> NaiveDate {
    Local::now().date_naive()
}

#[tauri::command]
fn hari_ini() -> Hasil<rencana::HariIni> {
    rencana::hari_ini(&akar(), hari_ini_lokal())
}

#[tauri::command]
fn daftar_tugas() -> Hasil<Vec<tugas::Tugas>> {
    tugas::daftar(&akar())
}

#[tauri::command]
fn tambah_tugas(isian: tugas::Isian) -> Hasil<()> {
    tugas::tambah(&akar(), isian)
}

#[tauri::command]
fn ubah_tugas(indeks: usize, baris: String, isian: tugas::Isian) -> Hasil<()> {
    tugas::ubah(&akar(), indeks, &baris, isian)
}

#[tauri::command]
fn tandai_tugas(indeks: usize, baris: String, selesai: bool) -> Hasil<()> {
    tugas::tandai(&akar(), indeks, &baris, selesai, hari_ini_lokal())
}

#[tauri::command]
fn sesi_berjalan() -> Hasil<Option<catatan::Berjalan>> {
    catatan::berjalan(&akar())
}

#[tauri::command]
fn mulai_sesi(kategori: String) -> Hasil<catatan::Berjalan> {
    catatan::mulai(&akar(), kategori, Local::now())
}

#[tauri::command]
fn simpan_sesi(selesai: DateTime<Local>, menit: u32) -> Hasil<()> {
    catatan::simpan_sesi(&akar(), selesai, menit)
}

#[tauri::command]
fn buang_sesi() -> Hasil<()> {
    catatan::buang(&akar())
}

#[derive(Serialize)]
struct Minggu {
    senin: NaiveDate,
    menit: BTreeMap<String, u32>,
    target: BTreeMap<String, u32>,
}

/// Delapan minggu terakhir, paling awal minggu rencana persiapan dimulai.
#[tauri::command]
fn progres_jam() -> Hasil<Vec<Minggu>> {
    let akar = akar();
    let sesi = catatan::semua_sesi(&akar)?;
    let ini = catatan::senin(hari_ini_lokal());
    let awal = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
    (0..8)
        .rev()
        .map(|i| ini - Days::new(7 * i))
        .filter(|s| *s >= awal)
        .map(|senin| {
            Ok(Minggu {
                senin,
                menit: catatan::menit_mingguan(&sesi, senin),
                target: rencana::target_mingguan(&akar, senin)?,
            })
        })
        .collect()
}

#[tauri::command]
fn progres_tugas() -> Hasil<tugas::TepatWaktu> {
    Ok(tugas::tepat_waktu(&tugas::daftar(&akar())?, hari_ini_lokal()))
}

#[derive(Serialize)]
struct Bukti {
    video: usize,
    commit: usize,
}

fn isi_folder(p: &Path) -> Hasil<Vec<PathBuf>> {
    std::fs::read_dir(p)
        .and_then(|d| d.map(|e| e.map(|e| e.path())).collect())
        .map_err(|e| format!("Tidak bisa membuka {}: {e}", p.display()))
}

fn hitung_video(p: &Path, sejak: DateTime<Local>) -> Hasil<usize> {
    let mut n = 0;
    for f in isi_folder(p)? {
        if nama(&f).starts_with('.') {
            continue;
        }
        if f.is_dir() {
            n += hitung_video(&f, sejak)?;
            continue;
        }
        let ext = f.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let waktu = f.metadata().and_then(|m| m.modified()).map_err(|e| format!("{}: {e}", f.display()))?;
        n += (["mov", "mp4", "m4v", "mkv", "webm", "avi"].contains(&ext.as_str())
            && DateTime::<Local>::from(waktu) >= sejak) as usize;
    }
    Ok(n)
}

pub fn hitung_commit(p: &Path, sejak: DateTime<Local>) -> Hasil<usize> {
    if p.join(".git").exists() {
        let o = Command::new("/usr/bin/git")
            .arg("-C")
            .arg(p)
            .args(["log", "--all", "--format=%H", "--since"])
            .arg(sejak.to_rfc3339())
            .output()
            .map_err(|e| format!("Git tidak bisa dijalankan: {e}"))?;
        if !o.status.success() {
            return Err(format!("Git di {}: {}", p.display(), String::from_utf8_lossy(&o.stderr).trim()));
        }
        return Ok(String::from_utf8_lossy(&o.stdout).lines().count());
    }
    let mut n = 0;
    for f in isi_folder(p)? {
        if f.is_dir() && !f.is_symlink() && !["target", "node_modules"].contains(&nama(&f).as_str()) {
            n += hitung_commit(&f, sejak)?;
        }
    }
    Ok(n)
}

#[tauri::command]
fn progres_bukti() -> Hasil<Bukti> {
    let senin = catatan::senin(hari_ini_lokal()).and_hms_opt(0, 0, 0).unwrap();
    let sejak = Local.from_local_datetime(&senin).earliest().ok_or("Awal minggu tidak valid.")?;
    Ok(Bukti { video: hitung_video(&akar().join("video"), sejak)?, commit: hitung_commit(&akar().join("rust"), sejak)? })
}

#[tauri::command]
fn daftar_skor() -> Hasil<Vec<catatan::Skor>> {
    catatan::semua_skor(&akar())
}

#[tauri::command]
fn topik_diagnostik() -> Hasil<Vec<rencana::Topik>> {
    rencana::topik_diagnostik(&akar())
}

#[tauri::command]
fn tambah_skor(skor: Vec<catatan::Skor>) -> Hasil<()> {
    catatan::tambah_skor(&akar(), skor)
}

#[tauri::command]
fn evaluasi_hari_ini() -> Hasil<Option<String>> {
    evaluasi::baca_tanggal(&akar(), hari_ini_lokal())
}

#[tauri::command]
fn simpan_evaluasi(isian: evaluasi::Isian) -> Hasil<()> {
    evaluasi::simpan(&akar(), hari_ini_lokal(), &isian)
}

pub fn jalankan() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            hari_ini, daftar_tugas, tambah_tugas, ubah_tugas, tandai_tugas, sesi_berjalan, mulai_sesi, simpan_sesi,
            buang_sesi, progres_jam, progres_tugas, progres_bukti, daftar_skor, topik_diagnostik, tambah_skor,
            evaluasi_hari_ini, simpan_evaluasi
        ])
        .run(tauri::generate_context!())
        .expect("aplikasi gagal dibuka");
}
