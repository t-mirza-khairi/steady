//! Lecture files in semester_4/<course>/. Existing files are never changed.
use crate::files::{create_new, file_name, folder_entries, AppResult};
use chrono::{DateTime, Local};
use serde::Serialize;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

const FOLDER: &str = "semester_4";
/// The same as `MAX_BYTES` in attachment.ts.
pub const MAX_ATTACHMENT: u64 = 20_000_000;

#[derive(Serialize, Debug)]
pub struct Material {
    /// Relative to the course folder, so files in subfolders stay recognizable.
    pub name: String,
    /// Relative to semester_4/, the argument for `open_material`.
    pub path: String,
    pub modified: DateTime<Local>,
}

#[derive(Serialize, Debug)]
pub struct Course {
    /// Folder name in semester_4/, the argument for `add_material`.
    pub folder: String,
    pub name: String,
    pub files: Vec<Material>,
}

fn collect(folder: &Path, course: &Path, base: &Path, files: &mut Vec<Material>) -> AppResult<()> {
    for f in folder_entries(folder)? {
        // "~$" marks the lock file Office keeps beside an open document.
        if file_name(&f).starts_with('.') || file_name(&f).starts_with("~$") || f.is_symlink() {
            continue;
        }
        if f.is_dir() {
            collect(&f, course, base, files)?;
            continue;
        }
        let modified = f.metadata().and_then(|m| m.modified()).map_err(|e| format!("{}: {e}", f.display()))?;
        let relative = |to: &Path| f.strip_prefix(to).unwrap().to_string_lossy().into_owned();
        files.push(Material { name: relative(course), path: relative(base), modified: modified.into() });
    }
    Ok(())
}

/// "desain_database" becomes "Desain database".
pub fn course_name(folder: &str) -> String {
    let name = folder.replace('_', " ");
    let mut chars = name.chars();
    chars.next().into_iter().flat_map(char::to_uppercase).chain(chars).collect()
}

/// Every course folder by name, including empty ones. Newest files first.
pub fn list(root: &Path) -> AppResult<Vec<Course>> {
    let base = root.join(FOLDER);
    let mut folders = folder_entries(&base)?;
    folders.retain(|f| f.is_dir() && !f.is_symlink() && !file_name(f).starts_with('.'));
    folders.sort();
    folders
        .iter()
        .map(|f| {
            let mut files = vec![];
            collect(f, f, &base, &mut files)?;
            files.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.name.cmp(&b.name)));
            Ok(Course { folder: file_name(f), name: course_name(&file_name(f)), files })
        })
        .collect()
}

/// Saves a new file in an existing course folder. Never overwrites.
pub fn add(root: &Path, folder: &str, name: &str, content: &[u8]) -> AppResult<()> {
    if !list(root)?.iter().any(|c| c.folder == folder) {
        return Err(format!("Mata kuliah \"{folder}\" tidak ditemukan di {FOLDER}/."));
    }
    // A plain name only. Names that `collect` skips would vanish from the page.
    if file_name(Path::new(name)) != name || name.is_empty() || name.starts_with('.') || name.starts_with("~$") {
        return Err(format!("Nama file \"{name}\" tidak bisa dipakai."));
    }
    create_new(&root.join(FOLDER).join(folder).join(name), content)
}

/// The full path, only for a file that really is inside semester_4/.
pub fn resolve(root: &Path, path: &str) -> AppResult<PathBuf> {
    let full = |p: PathBuf| p.canonicalize().map_err(|e| format!("Tidak bisa membuka {}: {e}", p.display()));
    let base = full(root.join(FOLDER))?;
    let file = full(base.join(path))?;
    if !file.starts_with(&base) || !file.is_file() {
        return Err(format!("\"{path}\" bukan file di {FOLDER}/."));
    }
    Ok(file)
}

/// The content for the assistant page. A file over the limit is cut one byte past it, so the page refuses it without loading all of it.
pub fn read(root: &Path, path: &str) -> AppResult<Vec<u8>> {
    let mut content = vec![];
    File::open(resolve(root, path)?)
        .and_then(|f| f.take(MAX_ATTACHMENT + 1).read_to_end(&mut content))
        .map_err(|e| format!("Tidak bisa membaca {path}: {e}"))?;
    Ok(content)
}

/// Opens the file in its default macOS app.
pub fn open(root: &Path, path: &str) -> AppResult<()> {
    let o = Command::new("/usr/bin/open")
        .arg(resolve(root, path)?)
        .output()
        .map_err(|e| format!("Tidak bisa membuka {path}: {e}"))?;
    if !o.status.success() {
        return Err(format!("Tidak bisa membuka {path}: {}", String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(())
}
