//! Tabel di tugas.md. Baris yang tidak diubah dipertahankan persis apa adanya.
use crate::berkas::{baca, tulis, Hasil};
use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::Path;

const KOLOM: [&str; 6] =
    ["Mata kuliah", "Tugas", "Deadline asli", "Deadline pribadi", "Langkah pertama (5 menit)", "Status"];
const KOLOM_SELESAI: &str = "Tanggal selesai";

#[derive(Serialize, Clone, Debug)]
pub struct Tugas {
    /// Baris asli, dipakai untuk memastikan file belum berubah sejak dibaca.
    pub baris: String,
    pub indeks: usize,
    pub mata_kuliah: String,
    pub nama: String,
    pub deadline_asli: NaiveDate,
    pub deadline_pribadi: NaiveDate,
    pub langkah: String,
    pub status: String,
    pub selesai: bool,
    pub tanggal_selesai: Option<NaiveDate>,
}

#[derive(Deserialize)]
pub struct Isian {
    pub mata_kuliah: String,
    pub nama: String,
    pub deadline_asli: NaiveDate,
    pub langkah: String,
}

pub fn deadline_pribadi(asli: NaiveDate) -> NaiveDate {
    asli - Days::new(2)
}

/// Memecah satu baris tabel Markdown; `\|` dibaca sebagai karakter `|` biasa.
pub fn sel(baris: &str) -> Vec<String> {
    let mut hasil = vec![String::new()];
    let mut huruf = baris.trim().strip_prefix('|').unwrap_or(baris.trim()).chars().peekable();
    while let Some(c) = huruf.next() {
        match c {
            '\\' if huruf.peek() == Some(&'|') => hasil.last_mut().unwrap().push(huruf.next().unwrap()),
            '|' => hasil.push(String::new()),
            _ => hasil.last_mut().unwrap().push(c),
        }
    }
    if hasil.last().is_some_and(|s| s.trim().is_empty()) {
        hasil.pop();
    }
    hasil.into_iter().map(|s| s.trim().to_string()).collect()
}

fn baris_tabel(sel: &[&str]) -> String {
    let isi: Vec<_> = sel
        .iter()
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ").replace('|', "\\|"))
        .collect();
    format!("| {} |", isi.join(" | "))
}

struct Dokumen {
    baris: Vec<String>,
    /// Indeks baris judul tabel; pemisah ada di +1, data mulai +2.
    judul: usize,
    akhir: usize,
    punya_kolom_selesai: bool,
}

fn urai(teks: &str) -> Hasil<(Dokumen, Vec<Tugas>)> {
    let baris: Vec<String> = teks.split('\n').map(String::from).collect();
    let tabel = |b: &String| b.trim_start().starts_with('|');
    let judul = baris.iter().position(tabel).ok_or("tugas.md: tabel tugas tidak ditemukan.")?;
    let kepala = sel(&baris[judul]);
    let punya_kolom_selesai = kepala.len() == 7 && kepala[6] == KOLOM_SELESAI;
    if kepala.len() < 6 || kepala[..6] != KOLOM || (kepala.len() > 6 && !punya_kolom_selesai) {
        return Err(format!("tugas.md baris {}: judul kolom tidak dikenali.", judul + 1));
    }
    let pemisah = baris.get(judul + 1).map(|b| sel(b)).unwrap_or_default();
    if pemisah.len() != kepala.len()
        || !pemisah.iter().all(|s| s.contains('-') && s.chars().all(|c| "-: ".contains(c)))
    {
        return Err(format!("tugas.md baris {}: garis pemisah tabel rusak.", judul + 2));
    }
    let akhir = (judul + 2..baris.len()).find(|&i| !tabel(&baris[i])).unwrap_or(baris.len());
    if let Some(i) = (akhir..baris.len()).find(|&i| tabel(&baris[i])) {
        return Err(format!("tugas.md baris {}: ada baris tabel yang terpisah dari tabel tugas.", i + 1));
    }

    let mut tugas = vec![];
    for (indeks, b) in baris[judul + 2..akhir].iter().enumerate() {
        let no = judul + 3 + indeks;
        let mut s = sel(b);
        // Sel terakhir yang kosong ikut terbuang oleh `sel`, jadi baris boleh kurang satu.
        if s.len() + 1 == kepala.len() {
            s.push(String::new());
        }
        if s.len() != kepala.len() && !(punya_kolom_selesai && s.len() == 6) {
            return Err(format!("tugas.md baris {no}: jumlah kolom {} tidak cocok, seharusnya {}.", s.len(), kepala.len()));
        }
        let tanggal = |t: &str, kolom: &str| {
            NaiveDate::parse_from_str(t, "%Y-%m-%d")
                .map_err(|_| format!("tugas.md baris {no}: {kolom} \"{t}\" bukan tanggal YYYY-MM-DD."))
        };
        let asli = tanggal(&s[2], "deadline asli")?;
        let tanggal_selesai = match s.get(6).map(String::as_str) {
            None | Some("") | Some("-") => None,
            Some(t) => Some(tanggal(t, "tanggal selesai")?),
        };
        tugas.push(Tugas {
            baris: b.clone(),
            indeks,
            mata_kuliah: s[0].clone(),
            nama: s[1].clone(),
            deadline_asli: asli,
            deadline_pribadi: deadline_pribadi(asli),
            langkah: s[4].clone(),
            selesai: s[5].eq_ignore_ascii_case("selesai"),
            status: s[5].clone(),
            tanggal_selesai,
        });
    }
    Ok((Dokumen { baris, judul, akhir, punya_kolom_selesai }, tugas))
}

pub fn daftar(akar: &Path) -> Hasil<Vec<Tugas>> {
    let (_, mut t) = urai(&baca(&akar.join("tugas.md"))?)?;
    t.sort_by_key(|t| (t.selesai, t.deadline_asli));
    Ok(t)
}

impl Dokumen {
    fn tambah_kolom_selesai(&mut self) {
        if self.punya_kolom_selesai {
            return;
        }
        for i in self.judul..self.akhir {
            let ekor = match i - self.judul {
                0 => format!(" {KOLOM_SELESAI} |"),
                1 => "---|".into(),
                _ => "  |".into(),
            };
            let lama = self.baris[i].trim_end();
            let tutup = if lama.ends_with('|') && !lama.ends_with("\\|") { "" } else { " |" };
            self.baris[i] = format!("{lama}{tutup}{ekor}");
        }
        self.punya_kolom_selesai = true;
    }
}

fn simpan(akar: &Path, d: Dokumen) -> Hasil<()> {
    let teks = d.baris.join("\n");
    urai(&teks).map_err(|e| format!("Perubahan dibatalkan, hasilnya tidak terbaca: {e}"))?;
    tulis(akar, &akar.join("tugas.md"), &teks)
}

fn periksa(i: &Isian) -> Hasil<()> {
    if i.nama.trim().is_empty() || i.mata_kuliah.trim().is_empty() {
        return Err("Mata kuliah dan nama tugas harus diisi.".into());
    }
    Ok(())
}

fn tulis_baris(i: &Isian, status: &str, selesai: Option<NaiveDate>) -> String {
    baris_tabel(&[
        &i.mata_kuliah,
        &i.nama,
        &i.deadline_asli.to_string(),
        &deadline_pribadi(i.deadline_asli).to_string(),
        &i.langkah,
        status,
        &selesai.map(|t| t.to_string()).unwrap_or_default(),
    ])
}

pub fn tambah(akar: &Path, isian: Isian) -> Hasil<()> {
    periksa(&isian)?;
    let (mut d, _) = urai(&baca(&akar.join("tugas.md"))?)?;
    d.tambah_kolom_selesai();
    d.baris.insert(d.akhir, tulis_baris(&isian, "belum", None));
    if d.akhir + 1 == d.baris.len() {
        d.baris.push(String::new());
    }
    simpan(akar, d)
}

fn cari(akar: &Path, indeks: usize, baris: &str) -> Hasil<(Dokumen, Tugas)> {
    let (d, t) = urai(&baca(&akar.join("tugas.md"))?)?;
    let t = t
        .into_iter()
        .nth(indeks)
        .filter(|t| t.baris == baris)
        .ok_or("tugas.md sudah berubah di luar aplikasi. Daftar perlu dimuat ulang, lalu coba lagi.")?;
    Ok((d, t))
}

pub fn ubah(akar: &Path, indeks: usize, baris: &str, isian: Isian) -> Hasil<()> {
    periksa(&isian)?;
    let (mut d, t) = cari(akar, indeks, baris)?;
    d.tambah_kolom_selesai();
    let i = d.judul + 2 + indeks;
    d.baris[i] = tulis_baris(&isian, &t.status, t.tanggal_selesai);
    simpan(akar, d)
}

pub fn tandai(akar: &Path, indeks: usize, baris: &str, selesai: bool, hari_ini: NaiveDate) -> Hasil<()> {
    let (mut d, t) = cari(akar, indeks, baris)?;
    d.tambah_kolom_selesai();
    let isian = Isian { mata_kuliah: t.mata_kuliah, nama: t.nama, deadline_asli: t.deadline_asli, langkah: t.langkah };
    let i = d.judul + 2 + indeks;
    d.baris[i] = tulis_baris(&isian, if selesai { "selesai" } else { "belum" }, selesai.then_some(hari_ini));
    simpan(akar, d)
}

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct TepatWaktu {
    pub tepat: usize,
    pub total: usize,
    /// Selesai tetapi tanpa tanggal, jadi tidak bisa dinilai.
    pub tanpa_tanggal: usize,
}

/// Dinilai: tugas selesai yang punya tanggal, dan tugas belum selesai yang sudah lewat H-2.
pub fn tepat_waktu(tugas: &[Tugas], hari_ini: NaiveDate) -> TepatWaktu {
    let mut h = TepatWaktu::default();
    for t in tugas {
        match (t.selesai, t.tanggal_selesai) {
            (true, None) => h.tanpa_tanggal += 1,
            (true, Some(tgl)) => {
                h.total += 1;
                h.tepat += (tgl <= t.deadline_pribadi) as usize;
            }
            (false, _) => h.total += (t.deadline_pribadi < hari_ini) as usize,
        }
    }
    h
}
