//! Fokus harian dan target mingguan, dibaca dari rencana-persiapan.md dan README.md.
use crate::berkas::{baca, Hasil};
use crate::tugas::sel;
use chrono::{Datelike, Days, NaiveDate};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

const HARI: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"];

pub fn akhir_persiapan() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 17).unwrap()
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Blok {
    pub nama: String,
    pub menit: u32,
    /// `None` = tidak masuk target (evaluasi dan cadangan laporan).
    pub kategori: Option<&'static str>,
}

#[derive(Serialize, Debug)]
pub struct HariIni {
    pub tanggal: NaiveDate,
    pub hari: &'static str,
    pub fokus: String,
    pub libur: bool,
    pub langkah: Option<String>,
    pub selesai_kalau: Option<String>,
    pub blok: Vec<Blok>,
    /// Isi versi minimum README, kalau minggu ini ditandai minimum.
    pub minimum: Option<Vec<String>>,
}

pub fn kategori(nama: &str) -> Option<&'static str> {
    let n = nama.to_lowercase();
    let kata: Vec<_> = n.split(|c: char| !c.is_alphanumeric()).collect();
    let ada = |daftar: &[&str]| daftar.iter().any(|d| kata.contains(d));
    if ada(&["cadangan", "evaluasi"]) {
        None
    } else if ada(&["rust"]) {
        Some("Rust")
    } else if ada(&["laporan"]) {
        Some("Laporan")
    } else if ada(&["video"]) {
        Some("Video")
    } else if ada(&[
        "matematika", "tes", "diagnostik", "aljabar", "trigonometri", "turunan", "integral", "kompleks", "vektor",
        "matriks", "numerik", "sinyal",
    ]) {
        Some("Matematika")
    } else {
        Some("Teori lain")
    }
}

fn baris_tabel(teks: &str) -> impl Iterator<Item = Vec<String>> + '_ {
    teks.lines().filter(|b| b.trim_start().starts_with('|')).map(sel)
}

struct Persiapan {
    fokus: String,
    langkah: String,
    selesai_kalau: String,
}

fn persiapan(akar: &Path, t: NaiveDate) -> Hasil<Persiapan> {
    let teks = baca(&akar.join("rencana-persiapan.md"))?;
    let iso = t.to_string();
    let b = baris_tabel(&teks)
        .find(|b| b[0] == iso)
        .ok_or(format!("rencana-persiapan.md: tidak ada baris untuk {iso}."))?;
    match <[String; 5]>::try_from(b) {
        Ok([_, _, fokus, langkah, selesai_kalau]) => Ok(Persiapan { fokus, langkah, selesai_kalau }),
        Err(b) => Err(format!("rencana-persiapan.md {iso}: jumlah kolom {} seharusnya 5.", b.len())),
    }
}

fn jam(t: &str) -> Option<u32> {
    let (j, m) = t.split_once('.')?;
    Some(j.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?)
}

/// "Matematika 90 menit" atau "09.00-13.00 Rust".
fn blok(teks: &str) -> Option<Blok> {
    let kata: Vec<_> = teks.split_whitespace().collect();
    let (nama, menit) = match kata.as_slice() {
        [nama @ .., n, "menit"] => (nama, n.parse().ok()?),
        [rentang, nama @ ..] => {
            let (a, b) = rentang.split_once('-')?;
            (nama, jam(b)?.checked_sub(jam(a)?)?)
        }
        _ => return None,
    };
    let nama = nama.join(" ");
    let kategori = kategori(&nama);
    let mut huruf = nama.chars();
    let nama = huruf.next()?.to_uppercase().chain(huruf).collect();
    Some(Blok { nama, menit, kategori })
}

fn jadwal(akar: &Path, t: NaiveDate) -> Hasil<(String, Vec<Blok>)> {
    let teks = baca(&akar.join("README.md"))?;
    let hari = HARI[t.weekday().num_days_from_monday() as usize];
    let isi = baris_tabel(&teks)
        .find(|b| b.len() == 2 && b[0] == hari)
        .ok_or(format!("README.md: jadwal hari {hari} tidak ditemukan."))?
        .remove(1);
    let blok: Vec<_> = isi.split(',').filter_map(blok).collect();
    if blok.is_empty() && !isi.to_lowercase().contains("libur") {
        return Err(format!("README.md: jadwal {hari} \"{isi}\" tidak terbaca."));
    }
    Ok((isi, blok))
}

fn versi_minimum(akar: &Path) -> Hasil<Vec<String>> {
    let teks = baca(&akar.join("README.md"))?;
    let isi: Vec<_> = teks
        .lines()
        .skip_while(|b| !b.starts_with("## Versi minimum"))
        .skip(1)
        .take_while(|b| !b.starts_with("## "))
        .filter_map(|b| b.strip_prefix("- ").map(String::from))
        .collect();
    if isi.is_empty() {
        return Err("README.md: bagian \"Versi minimum\" tidak ditemukan.".into());
    }
    Ok(isi)
}

pub fn hari_ini(akar: &Path, t: NaiveDate) -> Hasil<HariIni> {
    let minimum = crate::evaluasi::minggu_minimum(akar, t)?.then(|| versi_minimum(akar)).transpose()?;
    let hari = HARI[t.weekday().num_days_from_monday() as usize];
    if t <= akhir_persiapan() {
        let p = persiapan(akar, t)?;
        let libur = p.fokus.eq_ignore_ascii_case("libur");
        let isi = |s: String| (s != "-" && !s.is_empty()).then_some(s);
        return Ok(HariIni {
            tanggal: t,
            hari,
            blok: blok_persiapan(&p.fokus, t).into_iter().collect(),
            fokus: p.fokus,
            libur,
            langkah: isi(p.langkah),
            selesai_kalau: isi(p.selesai_kalau),
            minimum,
        });
    }
    let (fokus, blok) = jadwal(akar, t)?;
    Ok(HariIni { tanggal: t, hari, fokus, libur: blok.is_empty(), langkah: None, selesai_kalau: None, blok, minimum })
}

/// Rencana persiapan: Minggu 4 jam, hari lain 90 menit, semuanya untuk fokus pertama hari itu.
fn blok_persiapan(fokus: &str, t: NaiveDate) -> Option<Blok> {
    if fokus.eq_ignore_ascii_case("libur") {
        return None;
    }
    let utama = fokus.split(',').next().unwrap_or(fokus);
    let menit = if t.weekday() == chrono::Weekday::Sun { 240 } else { 90 };
    Some(Blok { nama: utama.into(), menit, kategori: kategori(utama) })
}

/// Target menit per kategori untuk minggu yang dimulai pada `senin`.
pub fn target_mingguan(akar: &Path, senin: NaiveDate) -> Hasil<BTreeMap<String, u32>> {
    let mut h = BTreeMap::new();
    if crate::evaluasi::minggu_minimum(akar, senin)? {
        // "2 sesi matematika, masing-masing 25 menit"
        let isi = versi_minimum(akar)?;
        let angka = isi.iter().find(|b| b.contains("sesi matematika")).map(|b| {
            b.split(|c: char| !c.is_ascii_digit()).filter_map(|a| a.parse::<u32>().ok()).collect::<Vec<_>>()
        });
        let Some([sesi, menit]) = angka.as_deref() else {
            return Err("README.md: target matematika di versi minimum tidak terbaca.".into());
        };
        h.insert("Matematika".into(), sesi * menit);
        return Ok(h);
    }
    let awal_rencana = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
    for i in 0..7 {
        let t = senin + Days::new(i);
        let blok = if t < awal_rencana {
            vec![]
        } else if t <= akhir_persiapan() {
            blok_persiapan(&persiapan(akar, t)?.fokus, t).into_iter().collect()
        } else {
            jadwal(akar, t)?.1
        };
        for b in blok {
            if let Some(k) = b.kategori {
                *h.entry(k.to_string()).or_default() += b.menit;
            }
        }
    }
    Ok(h)
}

#[derive(Serialize)]
pub struct Topik {
    pub nama: String,
    pub total: u32,
}

/// Hanya tabel Skor yang dibaca, supaya kunci jawaban tidak pernah tampil di aplikasi.
pub fn topik_diagnostik(akar: &Path) -> Hasil<Vec<Topik>> {
    let teks = baca(&akar.join("kunci-diagnostik.md"))?;
    let t: Vec<_> = baris_tabel(&teks)
        .filter_map(|b| {
            let (a, z) = b.get(1)?.split_once('-')?;
            let (a, z): (u32, u32) = (a.trim().parse().ok()?, z.trim().parse().ok()?);
            Some(Topik { nama: b[0].clone(), total: z.checked_sub(a)? + 1 })
        })
        .collect();
    if t.is_empty() {
        return Err("kunci-diagnostik.md: tabel Skor tidak terbaca.".into());
    }
    Ok(t)
}
