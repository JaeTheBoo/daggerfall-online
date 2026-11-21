//! The studio (src/systems/studioArt/studioArt.js): one folder where the game's artists put their pictures, named as
//! a Daggerfall texture pack names them (`38181_1-0.png`, a label after `--` if the artist likes). Here is the pure
//! half: a picture read off its path, a listing made one picture a key, and the texture door's own name reading and
//! key (src/systems/textureReplacement.js textureEntry and textureKey). Fetching the listing, decoding and wearing the
//! pictures are the host's.

/// Where the studio is served under the site's root, and its listing's name.
pub const STUDIO_DIR: &str = "art/studio";
pub const STUDIO_INDEX: &str = "index.json";
/// What parts a picture's name from its label.
pub const STUDIO_LABEL: &str = "--";
/// How long an archive's first load waits for the studio's listing, ms.
pub const STUDIO_HOLD_MS: u32 = 3000;
/// The last classic texture archive (src/formats/textureFile.js): the studio's pictures past it are the port's own.
pub const LAST_CLASSIC_TEXTURE_ARCHIVE: u64 = 511;

/// src/systems/textureReplacement.js TEXTURE_MAPS.
pub const TEXTURE_MAPS: [&str; 6] = ["Albedo", "Normal", "Height", "Emission", "MetallicGloss", "Mask"];

/// src/characters/dyes.js DYE_COLORS' names and values.
const DYE_COLORS: [(&str, u32); 23] = [
    ("Blue", 0),
    ("Grey", 1),
    ("Red", 2),
    ("DarkBrown", 3),
    ("Purple", 4),
    ("LightBrown", 5),
    ("White", 6),
    ("Aquamarine", 7),
    ("Yellow", 8),
    ("Green", 9),
    ("Iron", 15),
    ("Steel", 16),
    ("Chain", 18),
    ("Unchanged", 18),
    ("SilverOrElven", 18),
    ("Silver", 18),
    ("Elven", 19),
    ("Dwarven", 20),
    ("Mithril", 21),
    ("Adamantium", 22),
    ("Ebony", 23),
    ("Orcish", 24),
    ("Daedric", 25),
];

/// askedDye: a dye a picture's name may carry - one the game asks a picture by (any but Unchanged's value, 18).
pub fn asked_dye(token: &str) -> bool {
    DYE_COLORS.iter().any(|(n, v)| *n == token && *v != 18)
}

/// A texture pack's file name read (textureEntry): archive, record, frame, map and dye.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextureEntry {
    pub archive: u64,
    pub record: u64,
    pub frame: u64,
    pub map: String,
    pub dye: Option<String>,
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn number(s: &str) -> u64 {
    // Number("007") is 7; a run too long for u64 saturates as a double would lose it
    s.parse::<f64>().map_or(0, |v| v as u64)
}

/// textureEntry: `{archive}_{record}-{frame}[_{dye}][_{map}].png`, or None for any other name.
pub fn texture_entry(file_name: &str) -> Option<TextureEntry> {
    let name = file_name.trim();
    let base = &name[name.rfind('/').map_or(0, |i| i + 1)..];
    let dot = base.rfind('.')?;
    if dot == 0 || !base[dot + 1..].eq_ignore_ascii_case("png") {
        return None;
    }
    let tokens: Vec<&str> = base[..dot].split('_').collect();
    if tokens.len() < 2 || !digits(tokens[0]) {
        return None;
    }
    let (rec, frame) = tokens[1].split_once('-')?;
    if !digits(rec) || !digits(frame) {
        return None;
    }
    let mut rest: Vec<&str> = tokens[2..].to_vec();
    let mut map = "Albedo";
    if let Some(last) = rest.last().copied() {
        if TEXTURE_MAPS.contains(&last) && last != "Albedo" {
            map = last;
            rest.pop();
        }
    }
    if rest.len() > 1 {
        return None;
    }
    Some(TextureEntry {
        archive: number(tokens[0]),
        record: number(rec),
        frame: number(frame),
        map: map.to_string(),
        dye: rest.first().map(|s| s.to_string()),
    })
}

/// textureKey with a dye already read off a name (a string dye is kept as it is).
pub fn texture_key(archive: u64, record: u64, frame: u64, map: &str, dye: Option<&str>) -> String {
    let mut k = format!("{archive}_{record}-{frame}");
    if let Some(d) = dye.filter(|d| !d.is_empty()) {
        k += "_";
        k += d;
    }
    if !map.is_empty() && map != "Albedo" {
        k += "_";
        k += map;
    }
    k
}

/// One studio picture: its path, its artist, its label, what it replaces and its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioFile {
    pub path: String,
    pub artist: String,
    pub label: Option<String>,
    pub entry: TextureEntry,
    pub key: String,
}

/// studioFile: a picture read off its path under the studio (`artist/.../38181_1-0--label.png`), or None when the
/// path names no picture the game can wear.
pub fn studio_file(path: &str) -> Option<StudioFile> {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() < 2 || parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..") {
        return None;
    }
    let last = parts[parts.len() - 1];
    // STUDIO_FILE: ^(.+?)(?:--(.+))?\.png$ (case-blind)
    let lower = last.to_ascii_lowercase();
    if !lower.ends_with(".png") || last.len() < 5 {
        return None;
    }
    let stem = &last[..last.len() - 4];
    let split = stem.char_indices().skip(1).find(|(i, _)| stem[*i..].starts_with(STUDIO_LABEL) && stem.len() > i + 2);
    let (head, label) = match split {
        Some((i, _)) => (&stem[..i], Some(stem[i + 2..].to_string())),
        None => (stem, None),
    };
    if head.is_empty() {
        return None;
    }
    let e = texture_entry(&format!("{head}.png"))?;
    if e.dye.as_deref().is_some_and(|d| !asked_dye(d)) {
        return None;
    }
    let key = texture_key(e.archive, e.record, e.frame, &e.map, e.dye.as_deref());
    Some(StudioFile { path: path.to_string(), artist: parts[0].to_string(), label, entry: e, key })
}

/// studioEntries: the pictures a listing names, one a key - the first path in sorted order keeps a key two name.
pub fn studio_entries(files: &[String]) -> Vec<StudioFile> {
    let mut sorted: Vec<&String> = files.iter().collect();
    // Array.prototype.sort compares UTF-16 code units
    sorted.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    let mut out: Vec<StudioFile> = Vec::new();
    for p in sorted {
        if let Some(e) = studio_file(p) {
            if !out.iter().any(|o| o.key == e.key) {
                out.push(e);
            }
        }
    }
    out
}
