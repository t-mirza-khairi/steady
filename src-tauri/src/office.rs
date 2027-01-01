//! Text from Word (.docx) and PowerPoint (.pptx) files, which are ZIP archives of XML.
//! The errors continue a sentence that starts with the file name.
use crate::files::AppResult;
use crate::materials::MAX_ATTACHMENT;
use quick_xml::{escape::resolve_predefined_entity, events::Event, Reader, XmlVersion};
use std::io::{Cursor, Read};
use zip::ZipArchive;

const DAMAGED: &str = "tidak bisa dibaca. File mungkin rusak.";
const LOCKED: &str = "dikunci dengan password atau berformat Office lama. Simpan ulang sebagai .docx atau .pptx tanpa password.";
const TOO_LARGE: &str = "terlalu besar setelah dibuka. Batasnya 20 MB.";
const EMPTY: &str = "tidak berisi teks. Kalau isinya gambar, simpan sebagai PDF dulu.";
/// Starts the container of every encrypted Office file and every .doc or .ppt.
const OLD_CONTAINER: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

fn damaged<E>(_: E) -> String {
    DAMAGED.into()
}

struct Package<'a> {
    zip: ZipArchive<Cursor<&'a [u8]>>,
    /// How many bytes may still be unpacked, because a small archive can hold a huge file.
    left: u64,
}

impl Package<'_> {
    fn part(&mut self, path: &str) -> AppResult<String> {
        let mut xml = vec![];
        self.zip.by_name(path).map_err(damaged)?.take(self.left + 1).read_to_end(&mut xml).map_err(damaged)?;
        self.left = self.left.checked_sub(xml.len() as u64).ok_or(TOO_LARGE)?;
        String::from_utf8(xml).map_err(damaged)
    }

    /// The parts that `path` refers to, as ID, type and full path. An empty path stands for the whole package.
    fn relationships(&mut self, path: &str) -> AppResult<Vec<[String; 3]>> {
        let (folder, name) = path.rsplit_once('/').map_or(("", path), |(f, n)| (&path[..f.len() + 1], n));
        let mut all = attributes(&self.part(&format!("{folder}_rels/{name}.rels"))?, "Relationship", ["Id", "Type", "Target"])?;
        for [_, _, target] in &mut all {
            *target = target.strip_prefix('/').map_or_else(|| format!("{folder}{target}"), String::from);
        }
        Ok(all)
    }
}

/// These attributes of every element with this name. A missing one is empty.
fn attributes<const N: usize>(xml: &str, element: &str, names: [&str; N]) -> AppResult<Vec<[String; N]>> {
    let mut reader = Reader::from_str(xml);
    let mut found = vec![];
    loop {
        match reader.read_event().map_err(damaged)? {
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == element => {
                let mut values = [const { String::new() }; N];
                for (value, name) in values.iter_mut().zip(names) {
                    if let Some(a) = e.try_get_attribute(name).map_err(damaged)? {
                        *value = a.normalized_value(XmlVersion::Implicit1_0).map_err(damaged)?.into_owned();
                    }
                }
                found.push(values);
            }
            Event::Eof => return Ok(found),
            _ => {}
        }
    }
}

/// Word and PowerPoint name paragraphs, text, tables and breaks alike, apart from the prefix.
fn plain_text(xml: &str) -> AppResult<String> {
    let mut reader = Reader::from_str(xml);
    // A break can be empty or hold its formatting; this makes both end the same way.
    reader.config_mut().expand_empty_elements = true;
    let mut text = String::new();
    let mut in_text = false;
    loop {
        match reader.read_event().map_err(damaged)? {
            Event::Start(e) => match e.local_name().as_ref() {
                "t" => in_text = true,
                // Fallback repeats a text box, moveFrom repeats moved text, tabs and tabLst only set tab positions,
                // and fld is a slide number or date, which would hide that a slide has no text.
                "Fallback" | "moveFrom" | "tabs" | "tabLst" | "fld" => drop(reader.read_to_end(e.name()).map_err(damaged)?),
                _ => {}
            },
            Event::Text(t) if in_text => text.push_str(&t.xml10_content()),
            Event::GeneralRef(r) if in_text => match r.resolve_char_ref().map_err(damaged)? {
                Some(c) => text.push(c),
                None => text.push_str(resolve_predefined_entity(&r).ok_or(DAMAGED)?),
            },
            Event::End(e) => match e.local_name().as_ref() {
                "t" => in_text = false,
                "tab" => text.push('\t'),
                "br" | "cr" | "p" => text.push('\n'),
                "noBreakHyphen" => text.push('-'),
                // A cell ends with a paragraph and a row ends with a cell.
                "tc" => {
                    if text.ends_with('\n') {
                        text.pop();
                    }
                    text.push('\t');
                }
                "tr" => {
                    if text.ends_with('\t') {
                        text.pop();
                    }
                    text.push('\n');
                }
                _ => {}
            },
            Event::Eof => return Ok(text.trim_end().into()),
            _ => {}
        }
    }
}

/// The text of a whole document, or of every slide under its number.
pub fn text(content: &[u8]) -> AppResult<String> {
    if content.starts_with(OLD_CONTAINER) {
        return Err(LOCKED.into());
    }
    let mut package = Package { zip: ZipArchive::new(Cursor::new(content)).map_err(damaged)?, left: MAX_ATTACHMENT };
    let [_, _, main] = package.relationships("")?.into_iter().find(|[_, kind, _]| kind.ends_with("/officeDocument")).ok_or(DAMAGED)?;
    if main.starts_with("word/") {
        return Some(plain_text(&package.part(&main)?)?).filter(|t| !t.is_empty()).ok_or(EMPTY.into());
    }
    if !main.starts_with("ppt/") {
        return Err(DAMAGED.into());
    }
    // The presentation lists its slides in order; their file names do not follow it.
    let targets = package.relationships(&main)?;
    let mut slides = vec![];
    let mut empty = true;
    let xml = package.part(&main)?;
    let first = attributes(&xml, "presentation", ["firstSlideNum"])?.first().and_then(|[n]| n.parse::<u32>().ok()).unwrap_or(1);
    // Sections list the slides again, without an r:id.
    let ids = attributes(&xml, "sldId", ["r:id"])?.into_iter().filter(|[id]| !id.is_empty());
    for (number, [id]) in (u64::from(first)..).zip(ids) {
        let [_, _, path] = targets.iter().find(|[target_id, ..]| *target_id == id).ok_or(DAMAGED)?;
        let text = plain_text(&package.part(path)?)?;
        empty &= text.is_empty();
        slides.push(format!("Slide {number}:\n{}", if text.is_empty() { "(tanpa teks)" } else { &text }));
    }
    if empty {
        return Err(EMPTY.into());
    }
    Ok(slides.join("\n\n"))
}
