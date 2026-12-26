//! Sesi belajar (data/sesi.csv), timer berjalan, dan skor (data/skor.csv).
use crate::berkas::{baca_opsional, nama, tulis, Hasil};
use chrono::{DateTime, Datelike, Days, FixedOffset, Local, NaiveDate, SubsecRound};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const KATEGORI: [&str; 5] = ["Matematika", "Laporan", "Teori lain", "Rust", "Video"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Sesi {
    pub mulai: DateTime<FixedOffset>,
    pub selesai: DateTime<FixedOffset>,
    pub kategori: String,
    pub menit: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Skor {
    pub tanggal: NaiveDate,
    /// "diagnostik 1", "diagnostik 2", atau "kuis"
    pub jenis: String,
    pub topik: String,
    pub benar: u32,
    pub total: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Berjalan {
    pub mulai: DateTime<FixedOffset>,
    pub kategori: String,
}

fn baca_csv<T: DeserializeOwned>(p: &Path, judul: &[&str]) -> Hasil<Vec<T>> {
    let Some(teks) = baca_opsional(p)? else { return Ok(vec![]) };
    let mut r = csv::Reader::from_reader(teks.as_bytes());
    if r.headers().map_err(|e| format!("{}: {e}", nama(p)))? != judul {
        return Err(format!("{}: judul kolom harus \"{}\".", nama(p), judul.join(",")));
    }
    r.deserialize()
        .enumerate()
        .map(|(i, b)| b.map_err(|e| format!("{} baris {}: tidak terbaca ({e})", nama(p), i + 2)))
        .collect()
}

fn tulis_csv<T: Serialize>(akar: &Path, p: &Path, isi: &[T]) -> Hasil<()> {
    let mut w = csv::Writer::from_writer(vec![]);
    for b in isi {
        w.serialize(b).map_err(|e| e.to_string())?;
    }
    let teks = String::from_utf8(w.into_inner().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    tulis(akar, p, &teks)
}

pub fn semua_sesi(akar: &Path) -> Hasil<Vec<Sesi>> {
    let s: Vec<Sesi> = baca_csv(&akar.join("data/sesi.csv"), &["mulai", "selesai", "kategori", "menit"])?;
    match s.iter().position(|s| !KATEGORI.contains(&s.kategori.as_str())) {
        Some(i) => Err(format!("sesi.csv baris {}: kategori \"{}\" tidak dikenal.", i + 2, s[i].kategori)),
        None => Ok(s),
    }
}

fn jalur_timer(akar: &Path) -> PathBuf {
    akar.join("data/sesi-berjalan.json")
}

pub fn berjalan(akar: &Path) -> Hasil<Option<Berjalan>> {
    baca_opsional(&jalur_timer(akar))?
        .map(|t| serde_json::from_str(&t).map_err(|e| format!("sesi-berjalan.json tidak terbaca: {e}")))
        .transpose()
}

pub fn mulai(akar: &Path, kategori: String, kini: DateTime<Local>) -> Hasil<Berjalan> {
    if !KATEGORI.contains(&kategori.as_str()) {
        return Err(format!("Kategori \"{kategori}\" tidak dikenal."));
    }
    if berjalan(akar)?.is_some() {
        return Err("Masih ada sesi yang berjalan.".into());
    }
    semua_sesi(akar)?; // ketahuan rusak sekarang, bukan setelah 90 menit belajar
    let b = Berjalan { mulai: kini.fixed_offset().trunc_subsecs(3), kategori };
    crate::berkas::buat_baru(&jalur_timer(akar), &serde_json::to_string(&b).unwrap())?;
    Ok(b)
}

pub fn buang(akar: &Path) -> Hasil<()> {
    std::fs::remove_file(jalur_timer(akar)).map_err(|e| format!("Gagal menghapus sesi berjalan: {e}"))
}

pub fn simpan_sesi(akar: &Path, selesai: DateTime<Local>, menit: u32) -> Hasil<()> {
    let b = berjalan(akar)?.ok_or("Tidak ada sesi yang berjalan.")?;
    let selesai = selesai.fixed_offset();
    let lama = (selesai - b.mulai).num_seconds();
    let maks = (lama.max(0) as u32).div_ceil(60);
    if menit < 1 || menit > maks {
        return Err(format!("Durasi harus antara 1 dan {maks} menit."));
    }
    let mut s = semua_sesi(akar)?;
    // Sudah tercatat kalau aplikasi mati tepat di antara dua langkah di bawah.
    if !s.iter().any(|s| s.mulai == b.mulai) {
        s.push(Sesi { mulai: b.mulai, selesai, kategori: b.kategori, menit });
        tulis_csv(akar, &akar.join("data/sesi.csv"), &s)?;
    }
    buang(akar)
}

pub fn senin(t: NaiveDate) -> NaiveDate {
    t - Days::new(t.weekday().num_days_from_monday() as u64)
}

/// Menit per kategori untuk minggu Senin-Minggu. Sesi dihitung di tanggal mulainya.
pub fn menit_mingguan(sesi: &[Sesi], senin: NaiveDate) -> BTreeMap<String, u32> {
    let mut h = BTreeMap::new();
    for s in sesi {
        let t = s.mulai.date_naive();
        if t >= senin && t < senin + Days::new(7) {
            *h.entry(s.kategori.clone()).or_default() += s.menit;
        }
    }
    h
}

const JUDUL_SKOR: [&str; 5] = ["tanggal", "jenis", "topik", "benar", "total"];

pub fn semua_skor(akar: &Path) -> Hasil<Vec<Skor>> {
    baca_csv(&akar.join("data/skor.csv"), &JUDUL_SKOR)
}

pub fn tambah_skor(akar: &Path, baru: Vec<Skor>) -> Hasil<()> {
    if baru.is_empty() {
        return Err("Belum ada skor yang diisi.".into());
    }
    for s in &baru {
        if s.topik.trim().is_empty() || s.total == 0 || s.benar > s.total {
            return Err(format!("Skor \"{}\" tidak valid: {}/{}.", s.topik, s.benar, s.total));
        }
    }
    let mut semua = semua_skor(akar)?;
    semua.extend(baru);
    tulis_csv(akar, &akar.join("data/skor.csv"), &semua)
}
