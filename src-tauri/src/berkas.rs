//! Baca-tulis file yang aman: cadangan dulu, lalu tulis atomik.
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub type Hasil<T> = Result<T, String>;

pub fn nama(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn baca(p: &Path) -> Hasil<String> {
    fs::read_to_string(p).map_err(|e| format!("Tidak bisa membaca {}: {e}", p.display()))
}

/// `None` hanya kalau file memang belum ada; error lain tetap dilaporkan.
pub fn baca_opsional(p: &Path) -> Hasil<Option<String>> {
    match fs::read_to_string(p) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Tidak bisa membaca {}: {e}", p.display())),
    }
}

fn tulis_sementara(tujuan: &Path, isi: &str) -> Hasil<PathBuf> {
    let gagal = |e: std::io::Error| format!("Gagal menulis {}: {e}", tujuan.display());
    fs::create_dir_all(tujuan.parent().unwrap()).map_err(gagal)?;
    let tmp = tujuan.with_file_name(format!(".{}.tmp", nama(tujuan)));
    let mut f = File::create(&tmp).map_err(gagal)?;
    f.write_all(isi.as_bytes()).map_err(gagal)?;
    f.sync_all().map_err(gagal)?;
    Ok(tmp)
}

/// Mengganti isi file. File lama disalin ke data/cadangan/ lebih dulu.
pub fn tulis(akar: &Path, tujuan: &Path, isi: &str) -> Hasil<()> {
    if tujuan.exists() {
        let dir = akar.join("data/cadangan");
        let cap = chrono::Local::now().format("%Y%m%d-%H%M%S%.6f");
        fs::create_dir_all(&dir)
            .and_then(|_| fs::copy(tujuan, dir.join(format!("{}.{cap}", nama(tujuan)))))
            .map_err(|e| format!("Gagal membuat cadangan {}, jadi file tidak diubah: {e}", nama(tujuan)))?;
    }
    let tmp = tulis_sementara(tujuan, isi)?;
    fs::rename(&tmp, tujuan).map_err(|e| format!("Gagal menulis {}: {e}", tujuan.display()))
}

/// Membuat file baru. Gagal kalau file sudah ada, tidak pernah menimpa.
pub fn buat_baru(tujuan: &Path, isi: &str) -> Hasil<()> {
    let tmp = tulis_sementara(tujuan, isi)?;
    let hasil = fs::hard_link(&tmp, tujuan);
    let _ = fs::remove_file(&tmp);
    hasil.map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => format!("{} sudah ada dan tidak ditimpa.", nama(tujuan)),
        _ => format!("Gagal menulis {}: {e}", tujuan.display()),
    })
}
