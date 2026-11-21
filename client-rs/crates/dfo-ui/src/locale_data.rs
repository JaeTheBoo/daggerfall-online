//! The locales' text files and the translation packs a player installed (`src/scenes/localeData.js`,
//! `src/scenes/translationStore.js`, with the pack reader of `src/systems/translationPacks.js`).
//!
//! The build's drafts are `locales/<tag>/<table>.csv` (DFU string tables); a bundled pack is `locales/<tag>/pack/...`
//! with its `PACK.json`; a player's installed pack is kept on this machine, never uploaded. English is the code's own
//! text and never loads a file. A language's text loads along its chain (`pt-BR`, then `pt`): for each tag its
//! drafts, then the bundled pack over them, then the installed pack over both (the player's choice is the last word).
//!
//! Departures: the files come from the disk, not Vite's globs; the store is a folder, not IndexedDB. The string
//! tables are patched by the caller into the text core (dfo-items `locale::LocaleText::load_csv`); the language
//! catalog (src/systems/localeCatalog.js) is the caller's, asked through [`Catalog`]. Fonts are kept as bytes; making a
//! face of them is the text renderer's.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// English: the code's own text.
pub const BASE_LOCALE: &str = "en";

/// A file a pack holds, by the path DFU reads it from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PackKind {
    /// `Text/<Table>.csv`: a string table.
    Table,
    /// `Text/Quests/<QUEST>-LOC.txt`.
    Quest,
    /// `Text/Books/<BOOK>-LOC.txt`.
    Book,
    /// `Text/NameGen.txt`.
    NameGen,
    /// `Text/<Name>.txt`: a text table.
    TextTable,
    /// `Fonts/FONT000N-SDF.ttf|.otf`.
    Font,
    /// `Fonts/FONT000N-SDF.txt`.
    FontChars,
}

impl PackKind {
    pub const ALL: [PackKind; 7] = [
        PackKind::Table,
        PackKind::Quest,
        PackKind::Book,
        PackKind::NameGen,
        PackKind::TextTable,
        PackKind::Font,
        PackKind::FontChars,
    ];

    /// The JS name (`PACK_KIND`), used in the store's keys.
    pub fn word(self) -> &'static str {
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

    fn of_word(w: &str) -> Option<PackKind> {
        PackKind::ALL.into_iter().find(|k| k.word() == w)
    }

    /// `TEXT_KINDS`: read as text; a font is bytes.
    pub fn is_text(self) -> bool {
        self != PackKind::Font
    }
}

fn ident(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn strip_suffix_ci<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    let n = s.len().checked_sub(suffix.len())?;
    (s.is_char_boundary(n) && s[n..].eq_ignore_ascii_case(suffix)).then(|| &s[..n])
}

fn font_name(stem: &str) -> Option<String> {
    let up = stem.to_ascii_uppercase();
    (up.len() == 8 && up.starts_with("FONT000") && matches!(up.as_bytes()[7], b'0'..=b'4')).then_some(up)
}

/// `classifyPackFile`: a pack file's kind and name by its path, read from its last `Text` or `Fonts` folder on (any
/// case, either slash); None for a file the game does not read.
pub fn classify_pack_file(path: &str) -> Option<(PackKind, String)> {
    let path = path.replace('\\', "/");
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let at = (0..parts.len().saturating_sub(1))
        .rev()
        .find(|&i| parts[i].eq_ignore_ascii_case("text") || parts[i].eq_ignore_ascii_case("fonts"))?;
    let rest = &parts[at + 1..];
    let file = *rest.last()?;
    if parts[at].eq_ignore_ascii_case("fonts") {
        if rest.len() != 1 {
            return None;
        }
        for ext in [".ttf", ".otf"] {
            if let Some(n) = strip_suffix_ci(file, ext).and_then(|s| strip_suffix_ci(s, "-SDF")).and_then(font_name) {
                return Some((PackKind::Font, n));
            }
        }
        return strip_suffix_ci(file, "-SDF.txt").and_then(font_name).map(|n| (PackKind::FontChars, n));
    }
    if rest.len() == 2 {
        let name = strip_suffix_ci(file, "-LOC.txt").filter(|s| !s.is_empty())?;
        return match rest[0].to_ascii_lowercase().as_str() {
            "quests" => Some((PackKind::Quest, name.to_uppercase())),
            "books" => Some((PackKind::Book, name.to_uppercase())),
            _ => None,
        };
    }
    if rest.len() != 1 {
        return None;
    }
    if let Some(n) = strip_suffix_ci(file, ".csv").filter(|n| ident(n)) {
        return Some((PackKind::Table, n.to_string()));
    }
    if file.eq_ignore_ascii_case("NameGen.txt") {
        return Some((PackKind::NameGen, "NameGen".into()));
    }
    strip_suffix_ci(file, ".txt").filter(|n| ident(n)).map(|n| (PackKind::TextTable, n.to_string()))
}

/// A file a pack's listing holds that the game reads.
#[derive(Debug, Clone, PartialEq)]
pub struct PackFile {
    pub kind: PackKind,
    pub name: String,
    pub path: String,
}

/// `packContents`: one file per kind and name (a later path replaces an earlier, as DFU's later search path does),
/// in first-seen order, and how many of each kind.
pub fn pack_contents<'a>(paths: impl IntoIterator<Item = &'a str>) -> (Vec<PackFile>, BTreeMap<PackKind, usize>) {
    let mut files: Vec<PackFile> = Vec::new();
    for path in paths {
        let Some((kind, name)) = classify_pack_file(path) else { continue };
        match files.iter_mut().find(|f| f.kind == kind && f.name == name) {
            Some(f) => f.path = path.to_string(),
            None => files.push(PackFile { kind, name, path: path.to_string() }),
        }
    }
    let mut counts: BTreeMap<PackKind, usize> = PackKind::ALL.into_iter().map(|k| (k, 0)).collect();
    for f in &files {
        *counts.entry(f.kind).or_default() += 1;
    }
    (files, counts)
}

/// `isTranslationPack`: a string table, a quest or a book.
pub fn is_translation_pack(counts: &BTreeMap<PackKind, usize>) -> bool {
    [PackKind::Table, PackKind::Quest, PackKind::Book]
        .iter()
        .map(|k| counts.get(k).copied().unwrap_or(0))
        .sum::<usize>()
        > 0
}

/// `packNameOf`: the folder above the listing's `Text` or `Fonts` (above StreamingAssets when that is it).
pub fn pack_name_of<'a>(paths: impl IntoIterator<Item = &'a str>, fallback: &str) -> String {
    for path in paths {
        let path = path.replace('\\', "/");
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let at = parts.iter().enumerate().position(|(i, p)| {
            i + 1 < parts.len() && (p.eq_ignore_ascii_case("text") || p.eq_ignore_ascii_case("fonts"))
        });
        let Some(at) = at else { continue };
        let streaming = at > 0 && parts[at - 1].eq_ignore_ascii_case("streamingassets");
        if at > 0 && !streaming {
            return parts[at - 1].to_string();
        }
        if at > 1 && streaming {
            return parts[at - 2].to_string();
        }
    }
    fallback.to_string()
}

/// `localeFileOf`: `locales/<tag>/<table>.csv` as its tag and table.
pub fn locale_file_of(path: &str) -> Option<(String, String)> {
    let path = path.replace('\\', "/");
    let parts: Vec<&str> = path.split('/').collect();
    let n = parts.len();
    if n < 3 || parts[n - 3] != "locales" {
        return None;
    }
    let tag = parts[n - 2];
    let table = parts[n - 1].strip_suffix(".csv")?;
    let tag_ok = !tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    (tag_ok && ident(table)).then(|| (tag.to_string(), table.to_string()))
}

/// The language catalog's word on a tag (src/systems/localeCatalog.js `catalogLocale`).
pub trait Catalog {
    /// Whether the catalog lists the tag.
    fn listed(&self, code: &str) -> bool;
    /// A language still drafting is not offered by its drafts alone.
    fn drafting(&self, code: &str) -> bool;
}

/// The build's locale files, bundled packs and translators, read off a `locales/` folder.
#[derive(Debug, Clone, Default)]
pub struct LocaleFiles {
    /// tag -> (table, file)
    pub drafts: BTreeMap<String, Vec<(String, PathBuf)>>,
    /// tag -> the pack's files (PACK.json makes it a pack)
    pub bundled: BTreeMap<String, Vec<(PackKind, String, PathBuf)>>,
    /// tag -> names (`translators.json`)
    pub translators: BTreeMap<String, Vec<String>>,
}

impl LocaleFiles {
    /// `indexLocaleFiles`, `indexBundledPacks` and `indexTranslators` over a `locales/` folder. `names(text)`: a
    /// translators.json's names (the caller parses the JSON). English is left out: it is the code's.
    pub fn read(root: &Path, names: impl Fn(&str) -> Vec<String>) -> io::Result<LocaleFiles> {
        let mut out = LocaleFiles::default();
        for tag_dir in fs::read_dir(root)? {
            let tag_dir = tag_dir?.path();
            let Some(tag) = tag_dir.file_name().and_then(|t| t.to_str()).map(str::to_string) else { continue };
            if !tag_dir.is_dir() || tag == BASE_LOCALE {
                continue;
            }
            for f in fs::read_dir(&tag_dir)? {
                let f = f?.path();
                let rel = format!("locales/{tag}/{}", f.file_name().and_then(|n| n.to_str()).unwrap_or(""));
                if let Some((_, table)) = locale_file_of(&rel) {
                    out.drafts.entry(tag.clone()).or_default().push((table, f.clone()));
                }
            }
            let tr = tag_dir.join("translators.json");
            if let Ok(text) = fs::read_to_string(&tr) {
                let list: Vec<String> =
                    names(&text).into_iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
                if !list.is_empty() {
                    out.translators.insert(tag.clone(), list);
                }
            }
            let pack = tag_dir.join("pack");
            if pack.join("PACK.json").is_file() {
                let mut files = Vec::new();
                walk(&pack, &pack, &mut |rel, p| {
                    if let Some((k, n)) = classify_pack_file(rel) {
                        files.push((k, n, p.to_path_buf()));
                    }
                })?;
                files.sort_by(|a, b| a.2.cmp(&b.2));
                out.bundled.insert(tag.clone(), files);
            }
        }
        for v in out.drafts.values_mut() {
            v.sort();
        }
        Ok(out)
    }

    /// `hasLocaleText`: English always; a tag's drafts unless it is still drafting; or a pack, installed or bundled,
    /// for a language the catalog lists.
    pub fn has_locale_text(&self, code: &str, installed: &[String], catalog: &dyn Catalog) -> bool {
        code == BASE_LOCALE
            || (self.drafts.contains_key(code) && !catalog.drafting(code))
            || ((installed.iter().any(|c| c == code) || self.bundled.contains_key(code)) && catalog.listed(code))
    }

    /// `loadLocaleText`'s order: for each tag of `chain` with any text, its drafts, then its bundled pack, then the
    /// installed pack (when `installed` names it).
    pub fn load_order(&self, chain: &[String], installed: &[String]) -> Vec<LoadStep> {
        let mut out = Vec::new();
        for tag in chain {
            let has_installed = installed.iter().any(|c| c == tag);
            if !self.drafts.contains_key(tag) && !self.bundled.contains_key(tag) && !has_installed {
                continue;
            }
            for (table, path) in self.drafts.get(tag).into_iter().flatten() {
                out.push(LoadStep::Draft { tag: tag.clone(), table: table.clone(), path: path.clone() });
            }
            if self.bundled.contains_key(tag) {
                out.push(LoadStep::Bundled(tag.clone()));
            }
            if has_installed {
                out.push(LoadStep::Installed(tag.clone()));
            }
        }
        out
    }
}

/// One step of loading a language's text, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadStep {
    /// A draft string table: patch it into the tag's table.
    Draft { tag: String, table: String, path: PathBuf },
    /// The bundled pack's files ([`LocaleFiles::bundled`]).
    Bundled(String),
    /// The installed pack's files ([`PackStore::pack_files`]).
    Installed(String),
}

fn walk(root: &Path, dir: &Path, f: &mut dyn FnMut(&str, &Path)) -> io::Result<()> {
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            walk(root, &p, f)?;
        } else if let Ok(rel) = p.strip_prefix(root) {
            f(&rel.to_string_lossy(), &p);
        }
    }
    Ok(())
}

/// An installed pack's record.
#[derive(Debug, Clone, PartialEq)]
pub struct PackRecord {
    pub code: String,
    pub name: String,
    /// Seconds since the epoch.
    pub installed_at: u64,
    pub counts: BTreeMap<PackKind, usize>,
}

/// A file a pack keeps: text or a font's bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredFile {
    pub kind: PackKind,
    pub name: String,
    pub data: Vec<u8>,
}

/// `src/scenes/translationStore.js`: the installed packs, one per language, in a folder of this machine:
/// `<root>/<tag>/pack.txt` (the record) and `<root>/<tag>/<kind>-<name>` (each file; no colon, which Windows refuses in a name). Every read answers as if
/// nothing were installed when the folder cannot be read.
#[derive(Debug, Clone)]
pub struct PackStore {
    pub root: PathBuf,
}

fn tag_ok(code: &str) -> bool {
    !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

impl PackStore {
    pub fn new(root: impl Into<PathBuf>) -> PackStore {
        PackStore { root: root.into() }
    }

    fn record_of(&self, code: &str) -> Option<PackRecord> {
        let text = fs::read_to_string(self.root.join(code).join("pack.txt")).ok()?;
        let mut r =
            PackRecord { code: code.to_string(), name: String::new(), installed_at: 0, counts: BTreeMap::new() };
        for line in text.lines() {
            let (k, v) = line.split_once('=')?;
            match k {
                "name" => r.name = v.to_string(),
                "installedAt" => r.installed_at = v.parse().ok()?,
                _ => {
                    r.counts.insert(PackKind::of_word(k)?, v.parse().ok()?);
                }
            }
        }
        Some(r)
    }

    /// `installedPacks`: every installed pack, by tag.
    pub fn installed_packs(&self) -> BTreeMap<String, PackRecord> {
        let Ok(dir) = fs::read_dir(&self.root) else { return BTreeMap::new() };
        dir.flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter_map(|code| self.record_of(&code).map(|r| (code, r)))
            .collect()
    }

    /// `packFiles`: a language's installed files; empty when it has none.
    pub fn pack_files(&self, code: &str) -> Vec<StoredFile> {
        if !tag_ok(code) {
            return Vec::new();
        }
        let Ok(dir) = fs::read_dir(self.root.join(code)) else { return Vec::new() };
        let mut out: Vec<StoredFile> = dir
            .flatten()
            .filter_map(|e| {
                let file = e.file_name().to_str()?.to_string();
                let (kind, name) = file.split_once('-')?;
                Some(StoredFile {
                    kind: PackKind::of_word(kind)?,
                    name: name.to_string(),
                    data: fs::read(e.path()).ok()?,
                })
            })
            .collect();
        out.sort_by(|a, b| (a.kind, &a.name).cmp(&(b.kind, &b.name)));
        out
    }

    /// `removePack`: its files and its record. Answers whether there was one.
    pub fn remove_pack(&self, code: &str) -> bool {
        tag_ok(code) && fs::remove_dir_all(self.root.join(code)).is_ok()
    }

    /// `installPack`: `entries` (a folder's or a zip's files: path and bytes) as `code`'s pack, replacing any pack
    /// it had. Only the files the game reads are kept. Changes nothing and fails when nothing in them is a
    /// translation. `now_s`: the clock for the record.
    pub fn install_pack(
        &self,
        code: &str,
        entries: &[(String, Vec<u8>)],
        name: Option<&str>,
        now_s: u64,
    ) -> io::Result<PackRecord> {
        if !tag_ok(code) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a language tag"));
        }
        let (files, counts) = pack_contents(entries.iter().map(|(p, _)| p.as_str()));
        if !is_translation_pack(&counts) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "no string table, quest or book in it - is this a Daggerfall Unity translation?",
            ));
        }
        self.remove_pack(code);
        let dir = self.root.join(code);
        fs::create_dir_all(&dir)?;
        for f in &files {
            let data = &entries.iter().rev().find(|(p, _)| *p == f.path).expect("listed").1;
            fs::write(dir.join(format!("{}-{}", f.kind.word(), f.name)), data)?;
        }
        let record = PackRecord {
            code: code.to_string(),
            name: name.map_or_else(
                || pack_name_of(entries.iter().map(|(p, _)| p.as_str()), "Translation pack"),
                str::to_string,
            ),
            installed_at: now_s,
            counts,
        };
        let mut text = format!("name={}\ninstalledAt={}\n", record.name.replace('\n', " "), record.installed_at);
        for (k, n) in &record.counts {
            text.push_str(&format!("{}={n}\n", k.word()));
        }
        fs::write(dir.join("pack.txt"), text)?;
        Ok(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_reads_from_the_last_text_or_fonts_folder() {
        let c = |p: &str| classify_pack_file(p);
        assert_eq!(c("French files/Text/Internal_Strings.csv"), Some((PackKind::Table, "Internal_Strings".into())));
        assert_eq!(c("a\\StreamingAssets\\Text\\Quests\\s0000999-LOC.txt"), Some((PackKind::Quest, "S0000999".into())));
        assert_eq!(c("text/books/book0001-loc.TXT"), Some((PackKind::Book, "BOOK0001".into())));
        assert_eq!(c("Text/NameGen.txt"), Some((PackKind::NameGen, "NameGen".into())));
        assert_eq!(c("Text/MainMenu.txt"), Some((PackKind::TextTable, "MainMenu".into())));
        assert_eq!(c("Fonts/font0003-SDF.otf"), Some((PackKind::Font, "FONT0003".into())));
        assert_eq!(c("Fonts/FONT0004-SDF.txt"), Some((PackKind::FontChars, "FONT0004".into())));
        assert_eq!(c("Fonts/FONT0005-SDF.ttf"), None);
        assert_eq!(c("README.md"), None);
        assert_eq!(c("Text/Quests/x.txt"), None);
        assert_eq!(c("Text/a/b/c.csv"), None);
        assert_eq!(c("Text"), None);
    }

    #[test]
    fn contents_names_and_locale_files() {
        let paths = ["P/Text/A.csv", "P/Text/A.csv", "Q/Text/A.csv", "P/Fonts/FONT0000-SDF.ttf", "P/x.dfmod"];
        let (files, counts) = pack_contents(paths);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, "Q/Text/A.csv");
        assert_eq!(counts[&PackKind::Table], 1);
        assert!(is_translation_pack(&counts));
        assert!(!is_translation_pack(&pack_contents(["P/Fonts/FONT0000-SDF.ttf"]).1));
        assert_eq!(pack_name_of(["French/Text/A.csv"], "f"), "French");
        assert_eq!(pack_name_of(["French/StreamingAssets/Text/A.csv"], "f"), "French");
        assert_eq!(pack_name_of(["Text/A.csv"], "zip"), "zip");
        assert_eq!(
            locale_file_of("../../locales/pt-BR/Internal_Strings.csv"),
            Some(("pt-BR".into(), "Internal_Strings".into()))
        );
        assert_eq!(locale_file_of("locales/pt/pack/x.csv"), None);
    }

    struct Cat;
    impl Catalog for Cat {
        fn listed(&self, c: &str) -> bool {
            c != "xx"
        }
        fn drafting(&self, c: &str) -> bool {
            c == "de"
        }
    }

    #[test]
    fn files_on_disk_the_load_order_and_the_store() {
        let dir = std::env::temp_dir().join(format!("dfo-locale-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let loc = dir.join("locales");
        for (p, t) in [
            ("en/Internal_Strings.csv", "Key,Value\n"),
            ("pt/Internal_Strings.csv", "a,b\n"),
            ("pt/Internal_Items.csv", "a,b\n"),
            ("pt-BR/Internal_Strings.csv", "a,c\n"),
            ("pt/translators.json", "[\"Ana\"]"),
            ("de/Internal_Strings.csv", "a,d\n"),
            ("fr/pack/PACK.json", "{}"),
            ("fr/pack/Text/Internal_Strings.csv", "a,e\n"),
        ] {
            let f = loc.join(p);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, t).unwrap();
        }
        let files =
            LocaleFiles::read(&loc, |t| if t.contains("Ana") { vec![" Ana ".into(), " ".into()] } else { vec![] })
                .unwrap();
        assert!(!files.drafts.contains_key("en"));
        assert_eq!(files.translators["pt"], vec!["Ana".to_string()]);
        assert_eq!(files.bundled["fr"].len(), 1);
        assert!(files.has_locale_text("pt", &[], &Cat));
        assert!(!files.has_locale_text("de", &[], &Cat), "still drafting");
        assert!(files.has_locale_text("de", &["de".into()], &Cat), "a pack offers it");
        assert!(files.has_locale_text("fr", &[], &Cat));
        let chain = vec!["pt-BR".to_string(), "pt".into(), "en".into()];
        let order = files.load_order(&chain, &["pt".into()]);
        let tags: Vec<String> = order
            .iter()
            .map(|s| match s {
                LoadStep::Draft { tag, table, .. } => format!("{tag}/{table}"),
                LoadStep::Bundled(t) => format!("bundled {t}"),
                LoadStep::Installed(t) => format!("installed {t}"),
            })
            .collect();
        assert_eq!(tags, vec!["pt-BR/Internal_Strings", "pt/Internal_Items", "pt/Internal_Strings", "installed pt"]);

        let store = PackStore::new(dir.join("store"));
        assert!(store.installed_packs().is_empty());
        let bad = store.install_pack("pt", &[("P/Fonts/FONT0000-SDF.ttf".into(), vec![1])], None, 5);
        assert!(bad.is_err() && store.installed_packs().is_empty());
        let entries = vec![
            ("Mine/Text/Internal_Strings.csv".to_string(), b"a,z\n".to_vec()),
            ("Mine/Fonts/FONT0001-SDF.ttf".into(), vec![0, 1, 2]),
        ];
        let r = store.install_pack("pt", &entries, None, 7).unwrap();
        assert_eq!((r.name.as_str(), r.installed_at), ("Mine", 7));
        assert_eq!(store.installed_packs()["pt"], r);
        let got = store.pack_files("pt");
        assert_eq!(
            got.iter().map(|f| (f.kind, f.name.as_str())).collect::<Vec<_>>(),
            vec![(PackKind::Table, "Internal_Strings"), (PackKind::Font, "FONT0001")]
        );
        assert_eq!(got[1].data, vec![0, 1, 2]);
        assert!(store.remove_pack("pt"));
        assert!(!store.remove_pack("pt"));
        assert!(store.pack_files("pt").is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
