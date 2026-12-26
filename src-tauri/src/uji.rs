//! Semua tes memakai salinan data di folder sementara, bukan ~/Kuliah.
use crate::{catatan::*, evaluasi, perintah, rencana, tugas};
use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NO: AtomicUsize = AtomicUsize::new(0);

struct Salinan(PathBuf);
impl Drop for Salinan {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl std::ops::Deref for Salinan {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

fn salinan() -> Salinan {
    let asal = Path::new(env!("CARGO_MANIFEST_DIR")).join("contoh");
    let p = std::env::temp_dir().join(format!("kuliah-uji-{}-{}", std::process::id(), NO.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(p.join("minggu")).unwrap();
    for f in ["README.md", "rencana-persiapan.md", "tugas.md", "kunci-diagnostik.md", "minggu/template.md"] {
        fs::copy(asal.join(f), p.join(f)).unwrap();
    }
    Salinan(p)
}

fn tgl(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn isian(nama: &str, deadline: &str) -> tugas::Isian {
    tugas::Isian {
        mata_kuliah: "Sinyal".into(),
        nama: nama.into(),
        deadline_asli: tgl(deadline),
        langkah: "Buka modul".into(),
    }
}

fn isi(p: &Path) -> String {
    fs::read_to_string(p.join("tugas.md")).unwrap()
}

#[test]
fn deadline_pribadi_h_min_2() {
    assert_eq!(tugas::deadline_pribadi(tgl("2027-01-01")), tgl("2026-12-30"));
    assert_eq!(tugas::deadline_pribadi(tgl("2027-03-01")), tgl("2027-02-27"));
    assert_eq!(tugas::deadline_pribadi(tgl("2028-03-01")), tgl("2028-02-28"));
}

#[test]
fn tambah_ubah_tandai_tugas() {
    let d = salinan();
    let asli = isi(&d);
    tugas::tambah(&d, isian("Laporan a|b\nbaris dua", "2027-02-10")).unwrap();
    tugas::tambah(&d, isian("Paling dekat", "2027-02-03")).unwrap();

    let t = tugas::daftar(&d).unwrap();
    assert_eq!(t[0].nama, "Paling dekat");
    assert_eq!(t[1].nama, "Laporan a|b baris dua");
    assert_eq!(t[1].deadline_pribadi, tgl("2027-02-08"));
    assert!(isi(&d).starts_with(asli.split("| Mata").next().unwrap()));
    assert!(isi(&d).contains("| Status | Tanggal selesai |\n|---|---|---|---|---|---|---|\n"));

    tugas::ubah(&d, t[1].indeks, &t[1].baris, isian("Diganti", "2027-02-12")).unwrap();
    tugas::tandai(&d, t[0].indeks, &t[0].baris, true, tgl("2027-02-01")).unwrap();
    assert!(isi(&d).ends_with(
        "| Sinyal | Diganti | 2027-02-12 | 2027-02-10 | Buka modul | belum |  |\n\
         | Sinyal | Paling dekat | 2027-02-03 | 2027-02-01 | Buka modul | selesai | 2027-02-01 |\n"
    ));
    let t = tugas::daftar(&d).unwrap();
    assert_eq!(t[0].nama, "Diganti");
    assert!(t[1].selesai);
    tugas::tandai(&d, t[1].indeks, &t[1].baris, false, tgl("2027-02-02")).unwrap();
    assert!(tugas::daftar(&d).unwrap().iter().all(|t| !t.selesai && t.tanggal_selesai.is_none()));
    assert_eq!(fs::read_dir(d.join("data/cadangan")).unwrap().count(), 5);
}

#[test]
fn baris_lama_dan_teks_sekitar_dipertahankan() {
    let d = salinan();
    let lama = "|Numerik|Tugas 1|2027-02-01|2027-01-30|Baca soal|proses|";
    fs::write(d.join("tugas.md"), format!("{}{lama}\n\nCatatan bawah.\n", isi(&d))).unwrap();
    tugas::tambah(&d, isian("Baru", "2027-02-10")).unwrap();
    assert!(isi(&d).contains(&format!("{lama}  |\n| Sinyal | Baru |")));
    assert!(isi(&d).ends_with("|\n\nCatatan bawah.\n"));
    assert_eq!(tugas::daftar(&d).unwrap()[0].status, "proses");
}

#[test]
fn format_rusak_tidak_ditimpa() {
    let baik = isi(&salinan());
    for rusak in [
        "kosong".to_string(),
        baik.replace("Deadline asli", "Tenggat"),
        format!("{baik}| A | B | besok | - | - | belum |\n"),
        format!("{baik}| A | B |\n"),
        format!("{baik}\n| A | B | 2027-02-01 | 2027-01-30 | - | belum |\n"),
    ] {
        let d = salinan();
        fs::write(d.join("tugas.md"), &rusak).unwrap();
        assert!(tugas::tambah(&d, isian("X", "2027-02-10")).is_err(), "{rusak}");
        assert_eq!(isi(&d), rusak);
    }
}

#[test]
fn perubahan_luar_tidak_tertimpa() {
    let d = salinan();
    tugas::tambah(&d, isian("X", "2027-02-10")).unwrap();
    let t = tugas::daftar(&d).unwrap().remove(0);
    let diubah = isi(&d).replace("Buka modul", "Diubah di editor");
    fs::write(d.join("tugas.md"), &diubah).unwrap();
    assert!(tugas::tandai(&d, t.indeks, &t.baris, true, tgl("2027-02-01")).is_err());
    assert_eq!(isi(&d), diubah);
}

#[test]
fn persentase_h_min_2() {
    let d = salinan();
    let baris = "| A | tepat | 2027-02-10 | 2027-02-08 | - | selesai | 2027-02-08 |\n\
                 | A | telat | 2027-02-10 | 2027-02-08 | - | selesai | 2027-02-09 |\n\
                 | A | lewat | 2027-02-10 | 2027-02-08 | - | belum |  |\n\
                 | A | nanti | 2027-02-20 | 2027-02-18 | - | belum |  |\n\
                 | A | tanpa | 2027-02-10 | 2027-02-08 | - | selesai |  |\n";
    let kepala = isi(&d).replace("Status |", "Status | Tanggal selesai |").replace("|---|\n", "|---|---|\n");
    fs::write(d.join("tugas.md"), kepala + baris).unwrap();
    let h = tugas::tepat_waktu(&tugas::daftar(&d).unwrap(), tgl("2027-02-09"));
    assert_eq!(h, tugas::TepatWaktu { tepat: 1, total: 3, tanpa_tanggal: 1 });
}

fn jam(s: &str) -> DateTime<Local> {
    Local.from_local_datetime(&format!("{s}:00").parse().unwrap()).unwrap()
}

#[test]
fn timer_bertahan_dan_total_mingguan() {
    let d = salinan();
    for (mulai_, kategori, menit) in [
        ("2027-01-17T23:30", "Rust", 60), // Minggu, lewat tengah malam: masuk minggu lama
        ("2027-01-18T00:00", "Matematika", 90),
        ("2027-01-20T19:00", "Matematika", 45),
        ("2027-01-24T23:59", "Rust", 10),
        ("2027-01-25T00:00", "Laporan", 30),
    ] {
        mulai(&d, kategori.into(), jam(mulai_)).unwrap();
        assert!(mulai(&d, "Rust".into(), jam(mulai_)).is_err());
        assert_eq!(berjalan(&d).unwrap().unwrap().kategori, kategori); // dibaca ulang dari file
        assert!(simpan_sesi(&d, jam(mulai_) + Duration::minutes(menit), menit as u32 + 1).is_err());
        simpan_sesi(&d, jam(mulai_) + Duration::minutes(menit), menit as u32).unwrap();
        assert!(berjalan(&d).unwrap().is_none());
    }
    let s = semua_sesi(&d).unwrap();
    let m = menit_mingguan(&s, tgl("2027-01-18"));
    assert_eq!((m["Matematika"], m["Rust"], m.len()), (135, 10, 2));
    assert_eq!(menit_mingguan(&s, tgl("2027-01-11"))["Rust"], 60);
}

#[test]
fn csv_rusak_tidak_ditimpa() {
    let d = salinan();
    mulai(&d, "Rust".into(), jam("2027-01-18T19:00")).unwrap();
    let rusak = "mulai,selesai,kategori,menit\nrusak,x,Rust,1\n";
    fs::write(d.join("data/sesi.csv"), rusak).unwrap();
    assert!(simpan_sesi(&d, jam("2027-01-18T20:00"), 60).is_err());
    assert_eq!(fs::read_to_string(d.join("data/sesi.csv")).unwrap(), rusak);
    assert!(berjalan(&d).unwrap().is_some());
}

#[test]
fn rencana_dan_target() {
    let d = salinan();
    let h = rencana::hari_ini(&d, tgl("2026-12-26")).unwrap();
    assert_eq!(h.langkah.as_deref(), Some("Atur blokir aplikasi di HP"));
    assert_eq!(h.blok[0].kategori, Some("Teori lain"));
    assert!(rencana::hari_ini(&d, tgl("2026-12-31")).unwrap().libur);
    assert_eq!(rencana::hari_ini(&d, tgl("2027-01-17")).unwrap().blok[0].kategori, Some("Rust"));
    let h = rencana::hari_ini(&d, tgl("2027-01-18")).unwrap();
    assert_eq!((h.hari, h.blok[0].menit, h.blok[1].menit), ("Senin", 90, 60));

    let t = rencana::target_mingguan(&d, tgl("2027-01-18")).unwrap();
    let angka = KATEGORI.map(|k| t[k]);
    assert_eq!(angka, [240, 360, 120, 240, 60]);
    // Persiapan: 6 hari tanpa Kamis libur = 5 x 90 + 240.
    let t = rencana::target_mingguan(&d, tgl("2026-12-28")).unwrap();
    assert_eq!(t.values().sum::<u32>(), 690);
    assert_eq!(rencana::topik_diagnostik(&d).unwrap().iter().map(|t| t.total).sum::<u32>(), 20);
}

#[test]
fn evaluasi_dan_minggu_minimum() {
    let d = salinan();
    let i = evaluasi::Isian { video: Some(true), jam: Some(7.5), minimum: true, ..Default::default() };
    evaluasi::simpan(&d, tgl("2027-01-23"), &i).unwrap();
    let teks = fs::read_to_string(d.join("minggu/2027-01-23.md")).unwrap();
    assert!(teks.starts_with("# Evaluasi minggu 2027-01-23\n\n- Video latihan: ada. Satu hal"));
    assert!(teks.contains("- Commit kode: ada / tidak."));
    assert!(teks.contains("kira-kira: 7,5 jam\n- Blokir aplikasi dibuka: _ kali\n"));
    assert!(evaluasi::simpan(&d, tgl("2027-01-23"), &i).is_err());
    assert_eq!(fs::read_to_string(d.join("minggu/2027-01-23.md")).unwrap(), teks);

    assert!(!evaluasi::minggu_minimum(&d, tgl("2027-01-24")).unwrap());
    assert!(evaluasi::minggu_minimum(&d, tgl("2027-01-25")).unwrap());
    assert!(!evaluasi::minggu_minimum(&d, tgl("2027-02-01")).unwrap());
    assert_eq!(rencana::target_mingguan(&d, tgl("2027-01-25")).unwrap()["Matematika"], 50);
    assert_eq!(rencana::hari_ini(&d, tgl("2027-01-25")).unwrap().minimum.unwrap().len(), 4);
}

#[test]
fn skor_disimpan_dan_diperiksa() {
    let d = salinan();
    let s = |benar| Skor { tanggal: tgl("2026-12-29"), jenis: "kuis".into(), topik: "Sinyal, bab 1".into(), benar, total: 10 };
    assert!(tambah_skor(&d, vec![s(11)]).is_err());
    tambah_skor(&d, vec![s(7)]).unwrap();
    tambah_skor(&d, vec![s(8)]).unwrap();
    let semua = semua_skor(&d).unwrap();
    assert_eq!((semua.len(), semua[1].benar, semua[0].topik.as_str()), (2, 8, "Sinyal, bab 1"));
}

#[test]
fn commit_dihitung() {
    let d = salinan();
    let repo = d.join("rust/latihan");
    fs::create_dir_all(&repo).unwrap();
    let git = |a: &[&str]| {
        let semua = [&["-C", repo.to_str().unwrap(), "-c", "user.name=u", "-c", "user.email=u@localhost", "-c", "commit.gpgsign=false"], a].concat();
        assert!(Command::new("/usr/bin/git").args(semua).output().unwrap().status.success());
    };
    git(&["init"]);
    let sejak = Local::now() - Duration::days(1);
    assert_eq!(perintah::hitung_commit(&d.join("rust"), sejak).unwrap(), 0);
    git(&["commit", "--allow-empty", "-m", "a"]);
    assert_eq!(perintah::hitung_commit(&d.join("rust"), sejak).unwrap(), 1);
}
