//! What a Daggerfall Unity translation pack holds, by the path DFU reads each file from
//! (src/systems/translationPacks.js). A pack is loose files for StreamingAssets; this sorts a listing's paths.

use std::collections::BTreeMap;

/// A pack file's kind (`PACK_KIND`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PackKind {
    /// A string table (`Text/<name>.csv`).
    Table,
    /// A quest's text (`Text/Quests/<name>-LOC.txt`).
    Quest,
    /// A book (`Text/Books/<name>-LOC.txt`).
    Book,
    /// `Text/NameGen.txt`.
    NameGen,
    /// A Table-format text database (`Text/<name>.txt`).
    TextTable,
    /// A font (`Fonts/FONT000n-SDF.ttf|otf`).
    Font,
    /// A font's characters (`Fonts/FONT000n-SDF.txt`).
    FontChars,
}

impl PackKind {
    /// The kind's name in the JS.
    pub fn name(self) -> &'static str {
        match self {
            PackKind::Table => "table",
            PackKind::Quest => "quest",
            PackKind::Book => "book",
            PackKind::NameGen => "nameGen",
            PackKind::TextTable => "textTable",
            PackKind::Font => "font",
            PackKind::FontChars => "fontChars",
        }
    }
    /// Every kind, in `PACK_KIND`'s order.
    pub const ALL: [PackKind; 7] = [
        PackKind::Table,
        PackKind::Quest,
        PackKind::Book,
        PackKind::NameGen,
        PackKind::TextTable,
        PackKind::Font,
        PackKind::FontChars,
    ];
    /// `TEXT_KINDS`: read as text; a font is bytes.
    pub fn is_text(self) -> bool {
        self != PackKind::Font
    }
}

fn parts(path: &str) -> Vec<&str> {
    path.split(['/', '\\']).filter(|s| !s.is_empty()).collect()
}

/// `name` with a case-blind `suffix` cut off, when it ends so and something stands before it.
fn strip_ci<'a>(name: &'a str, suffix: &str) -> Option<&'a str> {
    let cut = name.len().checked_sub(suffix.len())?;
    (cut > 0 && name.is_char_boundary(cut) && name[cut..].eq_ignore_ascii_case(suffix)).then(|| &name[..cut])
}

fn word(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn font(file: &str, ext: &[&str]) -> Option<String> {
    let lower = file.to_ascii_lowercase();
    let stem = lower.get(..8)?;
    let ok = stem.starts_with("font000") && (b'0'..=b'4').contains(&stem.as_bytes()[7]);
    let rest = &lower[8..];
    (ok && ext.iter().any(|e| rest == format!("-sdf.{e}"))).then(|| stem.to_ascii_uppercase())
}

/// `classifyPackFile(path)`: `(kind, name)`, or None for a file the game does not read. The path is read from its
/// last `Text` or `Fonts` folder on (any case, either slash).
pub fn classify_pack_file(path: &str) -> Option<(PackKind, String)> {
    let p = parts(path);
    let at = (0..p.len().saturating_sub(1)).rev().find(|&i| {
        let s = p[i].to_ascii_lowercase();
        s == "text" || s == "fonts"
    })?;
    let folder = p[at].to_ascii_lowercase();
    let rest = &p[at + 1..];
    let file = *rest.last()?;
    if folder == "fonts" {
        if rest.len() != 1 {
            return None;
        }
        return font(file, &["ttf", "otf"])
            .map(|n| (PackKind::Font, n))
            .or_else(|| font(file, &["txt"]).map(|n| (PackKind::FontChars, n)));
    }
    if rest.len() == 2 {
        let kind = match rest[0].to_ascii_lowercase().as_str() {
            "quests" => PackKind::Quest,
            "books" => PackKind::Book,
            _ => return None,
        };
        return strip_ci(file, "-LOC.txt").map(|n| (kind, n.to_uppercase()));
    }
    if rest.len() != 1 {
        return None;
    }
    if let Some(n) = strip_ci(file, ".csv").filter(|n| word(n)) {
        return Some((PackKind::Table, n.to_string()));
    }
    if file.eq_ignore_ascii_case("NameGen.txt") {
        return Some((PackKind::NameGen, "NameGen".into()));
    }
    strip_ci(file, ".txt").filter(|n| word(n)).map(|n| (PackKind::TextTable, n.to_string()))
}

/// One file a pack holds that the game reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackFile {
    /// Its kind.
    pub kind: PackKind,
    /// Its name.
    pub name: String,
    /// Its path in the listing.
    pub path: String,
}

/// `packContents(paths)`: one file per kind and name (a later path replaces an earlier one, keeping the earlier's
/// place), and how many of each kind.
pub fn pack_contents(paths: &[String]) -> (Vec<PackFile>, BTreeMap<PackKind, usize>) {
    let mut files: Vec<PackFile> = Vec::new();
    for path in paths {
        let Some((kind, name)) = classify_pack_file(path) else { continue };
        let f = PackFile { kind, name, path: path.clone() };
        match files.iter_mut().find(|g| g.kind == f.kind && g.name == f.name) {
            Some(g) => *g = f,
            None => files.push(f),
        }
    }
    let mut counts: BTreeMap<PackKind, usize> = PackKind::ALL.iter().map(|k| (*k, 0)).collect();
    for f in &files {
        *counts.entry(f.kind).or_insert(0) += 1;
    }
    (files, counts)
}

/// `isTranslationPack(counts)`: a string table, a quest or a book.
pub fn is_translation_pack(counts: &BTreeMap<PackKind, usize>) -> bool {
    [PackKind::Table, PackKind::Quest, PackKind::Book].iter().any(|k| counts.get(k).copied().unwrap_or(0) > 0)
}

/// `packNameOf(paths, fallback)`: the folder above its `Text` or `Fonts` (past a `StreamingAssets`), else the
/// fallback.
pub fn pack_name_of(paths: &[String], fallback: &str) -> String {
    let is = |s: &str, w: &str| s.eq_ignore_ascii_case(w);
    for path in paths {
        let p = parts(path);
        let Some(at) = (0..p.len().saturating_sub(1)).find(|&i| is(p[i], "text") || is(p[i], "fonts")) else {
            continue;
        };
        if at > 0 && !is(p[at - 1], "streamingassets") {
            return p[at - 1].to_string();
        }
        if at > 1 && is(p[at - 1], "streamingassets") {
            return p[at - 2].to_string();
        }
    }
    fallback.to_string()
}
