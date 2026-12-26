//! Evaluasi mingguan di minggu/YYYY-MM-DD.md, mengikuti minggu/template.md.
use crate::berkas::{baca, baca_opsional, buat_baru, Hasil};
use crate::catatan::senin;
use chrono::{Days, NaiveDate};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Default)]
pub struct Isian {
    pub video: Option<bool>,
    pub video_perbaikan: String,
    pub commit: Option<bool>,
    pub commit_isi: String,
    pub laporan_tepat: Option<u32>,
    pub laporan_total: Option<u32>,
    pub jam: Option<f64>,
    pub blokir_dibuka: Option<u32>,
    pub menunda: String,
    pub belum_paham: String,
    pub perubahan: String,
    pub minimum: bool,
}

/// Mengisi template. Jawaban kosong dibiarkan seperti di template.
pub fn isi_template(template: &str, t: NaiveDate, i: &Isian) -> Hasil<String> {
    let ada = |v: Option<bool>| match v {
        Some(true) => "ada",
        Some(false) => "tidak",
        None => "ada / tidak",
    };
    let angka = |v: Option<u32>| v.map_or("_".into(), |n| n.to_string());
    let satu = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let jam = i.jam.map_or(String::new(), |j| format!("{j} jam").replace('.', ","));
    if let (Some(a), Some(b)) = (i.laporan_tepat, i.laporan_total) {
        if a > b {
            return Err("Laporan selesai H-2 tidak boleh lebih banyak dari jumlah laporan.".into());
        }
    }
    let ganti = [
        ("# Evaluasi minggu YYYY-MM-DD", format!("# Evaluasi minggu {t}")),
        (
            "- Video latihan: ada / tidak. Satu hal yang diperbaiki:",
            format!("- Video latihan: {}. Satu hal yang diperbaiki: {}", ada(i.video), satu(&i.video_perbaikan)),
        ),
        (
            "- Commit kode: ada / tidak. Yang dibuat:",
            format!("- Commit kode: {}. Yang dibuat: {}", ada(i.commit), satu(&i.commit_isi)),
        ),
        (
            "- Laporan selesai H-2: _ dari _",
            format!("- Laporan selesai H-2: {} dari {}", angka(i.laporan_tepat), angka(i.laporan_total)),
        ),
        ("- Jam belajar kira-kira:", format!("- Jam belajar kira-kira: {jam}")),
        ("- Blokir aplikasi dibuka: _ kali", format!("- Blokir aplikasi dibuka: {} kali", angka(i.blokir_dibuka))),
        ("- Yang paling membuat menunda:", format!("- Yang paling membuat menunda: {}", satu(&i.menunda))),
        ("- Materi yang belum paham:", format!("- Materi yang belum paham: {}", satu(&i.belum_paham))),
        (
            "- Satu perubahan untuk minggu depan:",
            format!("- Satu perubahan untuk minggu depan: {}", satu(&i.perubahan)),
        ),
        (
            "- Minggu depan: normal / minimum",
            format!("- Minggu depan: {}", if i.minimum { "minimum" } else { "normal" }),
        ),
    ];
    let mut baris: Vec<String> = template.lines().map(String::from).collect();
    for (lama, baru) in ganti {
        let b = baris
            .iter_mut()
            .find(|b| b.trim_end() == lama)
            .ok_or(format!("minggu/template.md berubah: baris \"{lama}\" tidak ditemukan."))?;
        *b = baru.trim_end().into();
    }
    Ok(baris.join("\n") + "\n")
}

pub fn baca_tanggal(akar: &Path, t: NaiveDate) -> Hasil<Option<String>> {
    baca_opsional(&akar.join(format!("minggu/{t}.md")))
}

pub fn simpan(akar: &Path, t: NaiveDate, i: &Isian) -> Hasil<()> {
    let teks = isi_template(&baca(&akar.join("minggu/template.md"))?, t, i)?;
    buat_baru(&akar.join(format!("minggu/{t}.md")), &teks)
}

/// Apakah evaluasi terakhir di minggu sebelumnya memilih "minimum"?
pub fn minggu_minimum(akar: &Path, t: NaiveDate) -> Hasil<bool> {
    let awal = senin(t);
    for i in 1..=7 {
        if let Some(teks) = baca_tanggal(akar, awal - Days::new(i))? {
            return Ok(teks
                .lines()
                .filter_map(|b| b.strip_prefix("- Minggu depan:"))
                .any(|v| v.trim().to_lowercase().starts_with("minimum")));
        }
    }
    Ok(false)
}
