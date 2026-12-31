//! Safe file reads and writes: back up first, then write atomically.
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub type AppResult<T> = Result<T, String>;

pub fn file_name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn read(p: &Path) -> AppResult<String> {
    fs::read_to_string(p).map_err(|e| format!("Tidak bisa membaca {}: {e}", p.display()))
}

pub fn folder_entries(p: &Path) -> AppResult<Vec<PathBuf>> {
    fs::read_dir(p)
        .and_then(|d| d.map(|e| e.map(|e| e.path())).collect())
        .map_err(|e| format!("Tidak bisa membuka {}: {e}", p.display()))
}

/// `None` only when the file does not exist yet; other errors are still reported.
pub fn read_optional(p: &Path) -> AppResult<Option<String>> {
    match fs::read_to_string(p) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Tidak bisa membaca {}: {e}", p.display())),
    }
}

/// Held while a file is read, changed and written back, so the app and the MCP server cannot undo each other's change.
/// Released when the returned file is dropped.
pub fn lock(root: &Path) -> AppResult<File> {
    let p = root.join("data/.lock");
    fs::create_dir_all(root.join("data"))
        .and_then(|()| File::create(&p))
        .and_then(|f| f.lock().map(|()| f))
        .map_err(|e| format!("Tidak bisa mengunci {}: {e}", p.display()))
}

fn write_temp(target: &Path, content: &[u8]) -> AppResult<PathBuf> {
    let fail = |e: std::io::Error| format!("Gagal menulis {}: {e}", target.display());
    fs::create_dir_all(target.parent().unwrap()).map_err(fail)?;
    let tmp = target.with_file_name(format!(".{}.tmp", file_name(target)));
    let mut f = File::create(&tmp).map_err(fail)?;
    f.write_all(content).map_err(fail)?;
    f.sync_all().map_err(fail)?;
    Ok(tmp)
}

/// Replaces a file's content. The old file is copied to data/backups/ first.
pub fn write(root: &Path, target: &Path, content: &str) -> AppResult<()> {
    if target.exists() {
        let dir = root.join("data/backups");
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S%.6f");
        fs::create_dir_all(&dir)
            .and_then(|_| fs::copy(target, dir.join(format!("{}.{stamp}", file_name(target)))))
            .map_err(|e| format!("Gagal membuat cadangan {}, jadi file tidak diubah: {e}", file_name(target)))?;
    }
    let tmp = write_temp(target, content.as_bytes())?;
    fs::rename(&tmp, target).map_err(|e| format!("Gagal menulis {}: {e}", target.display()))
}

/// Creates a new file. Fails if it already exists and never overwrites.
pub fn create_new(target: &Path, content: &[u8]) -> AppResult<()> {
    let tmp = write_temp(target, content)?;
    let result = fs::hard_link(&tmp, target);
    let _ = fs::remove_file(&tmp);
    result.map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => format!("{} sudah ada dan tidak ditimpa.", file_name(target)),
        _ => format!("Gagal menulis {}: {e}", target.display()),
    })
}
