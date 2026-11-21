//! Saves moved between the website and the app (`src/systems/save/saveTransfer.js`): every slot written as one STORED
//! zip in the app's on-disk layout (`Saves/SAVE<n>/SaveData.txt`, `SaveInfo.txt`, `Screenshot.jpg`), and that layout
//! read back into a store, a slot never overwriting another. Reading a zip is the asset crate's (src/scenes/dataSource.js
//! readZipEntries); this takes its entries.

use super::base64::{base64_to_bytes, bytes_to_base64};
use super::slots::{first_free_key, Storage, SAVE_DATA_PREFIX, SAVE_INFO_PREFIX, SAVE_SHOT_PREFIX};
use serde_json::Value;

/// `src/systems/save/saveTransfer.js TRANSFER_DIR`.
pub const TRANSFER_DIR: &str = "Saves";
/// `src/systems/save/saveTransfer.js TRANSFER_DATA_FILE`.
pub const TRANSFER_DATA_FILE: &str = "SaveData.txt";
/// `src/systems/save/saveTransfer.js TRANSFER_INFO_FILE`.
pub const TRANSFER_INFO_FILE: &str = "SaveInfo.txt";
/// `src/systems/save/saveTransfer.js TRANSFER_SHOT_FILES`: each spelling and the image type it holds (`None`: the data URL as text).
pub const TRANSFER_SHOT_FILES: [(&str, Option<&str>); 3] =
    [("Screenshot.jpg", Some("image/jpeg")), ("Screenshot.png", Some("image/png")), ("Screenshot.dataurl", None)];
/// `src/systems/save/saveTransfer.js TRANSFER_ZIP_NAME`.
pub const TRANSFER_ZIP_NAME: &str = "DFO-Online-Saves.zip";

/// A stored slot (`slotsOf` row): the stored strings and the screenshot's data URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredSlot {
    /// The JS record's `key`.
    pub key: u64,
    /// The JS record's `data`.
    pub data: String,
    /// The JS record's `info`.
    pub info: String,
    /// The JS record's `shot`.
    pub shot: Option<String>,
}

/// `src/systems/save/saveTransfer.js slotsOf`: every slot whose card parses and whose key is written plainly, by key.
pub fn slots_of(storage: &dyn Storage) -> Vec<StoredSlot> {
    let mut out = Vec::new();
    for k in storage.keys() {
        let Some(tail) = k.strip_prefix(SAVE_INFO_PREFIX) else { continue };
        let Ok(key) = tail.parse::<u64>() else { continue };
        if key.to_string() != tail || key as f64 > crate::js::MAX_SAFE {
            continue;
        }
        let (Some(info), Some(data)) = (storage.get_item(&k), storage.get_item(&format!("{SAVE_DATA_PREFIX}{key}")))
        else {
            continue;
        };
        if info.is_empty() || data.is_empty() || serde_json::from_str::<Value>(&info).is_err() {
            continue;
        }
        let shot = storage.get_item(&format!("{SAVE_SHOT_PREFIX}{key}"));
        out.push(StoredSlot { key, data, info, shot });
    }
    out.sort_by_key(|s| s.key);
    out
}

/// A zip entry: its path and bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The JS record's `name`.
    pub name: String,
    /// The JS record's `data`.
    pub data: Vec<u8>,
}

/// `new TextDecoder().decode(bytes)`: UTF-8 with replacement characters, a leading byte-order mark dropped.
fn decode(bytes: &[u8]) -> String {
    let s = String::from_utf8_lossy(bytes);
    s.strip_prefix('\u{feff}').unwrap_or(&s).to_string()
}

use dfo_js::is_space as js_space;

/// `src/systems/save/saveTransfer.js shotToFile`: a jpeg/png data URL to the image's own bytes, anything else kept as text.
pub fn shot_to_file(shot: Option<&str>) -> Option<Entry> {
    let shot = shot.filter(|s| !s.is_empty())?;
    for (name, mime) in TRANSFER_SHOT_FILES {
        let Some(mime) = mime else { continue };
        if let Some(b64) = shot.strip_prefix(&format!("data:{mime};base64,")) {
            if !b64.is_empty() && b64.chars().all(|c| c.is_ascii_alphanumeric() || "+/=".contains(c) || js_space(c)) {
                return Some(Entry { name: name.into(), data: base64_to_bytes(b64) });
            }
        }
    }
    Some(Entry { name: "Screenshot.dataurl".into(), data: shot.as_bytes().to_vec() })
}

/// `src/systems/save/saveTransfer.js fileToShot`: a screenshot file back to its data URL.
pub fn file_to_shot(name: &str, data: &[u8]) -> Option<String> {
    let (_, mime) = TRANSFER_SHOT_FILES.iter().find(|(n, _)| *n == name)?;
    Some(match mime {
        None => decode(data),
        Some(m) => format!("data:{m};base64,{}", bytes_to_base64(data)),
    })
}

/// `src/systems/save/saveTransfer.js crc32`.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for b in bytes {
        let mut t = (c ^ u32::from(*b)) & 255;
        for _ in 0..8 {
            t = if t & 1 != 0 { 0xedb8_8320 ^ (t >> 1) } else { t >> 1 };
        }
        c = t ^ (c >> 8);
    }
    c ^ 0xffff_ffff
}

/// `src/systems/save/saveTransfer.js zipStore`: entries to one zip, method 0 (stored), UTF-8 names, no zip64.
pub fn zip_store(entries: &[Entry]) -> Vec<u8> {
    let u16b = |v: usize| [(v & 255) as u8, ((v >> 8) & 255) as u8];
    let u32b = |v: u32| v.to_le_bytes();
    let (mut locals, mut centrals) = (Vec::new(), Vec::new());
    let mut offset = 0u32;
    for e in entries {
        let name = e.name.as_bytes();
        let crc = crc32(&e.data);
        let len = e.data.len() as u32;
        let start = locals.len();
        locals.extend(u32b(0x0403_4b50));
        for v in [20, 0x0800, 0, 0, 0] {
            locals.extend(u16b(v));
        }
        locals.extend(u32b(crc));
        locals.extend(u32b(len));
        locals.extend(u32b(len));
        locals.extend(u16b(name.len()));
        locals.extend(u16b(0));
        locals.extend(name);
        let local_len = (locals.len() - start) as u32;
        locals.extend(&e.data);
        centrals.extend(u32b(0x0201_4b50));
        for v in [20, 20, 0x0800, 0, 0, 0] {
            centrals.extend(u16b(v));
        }
        centrals.extend(u32b(crc));
        centrals.extend(u32b(len));
        centrals.extend(u32b(len));
        centrals.extend(u16b(name.len()));
        for _ in 0..4 {
            centrals.extend(u16b(0));
        }
        centrals.extend(u32b(0));
        centrals.extend(u32b(offset));
        centrals.extend(name);
        offset = offset.wrapping_add(local_len + len);
    }
    let mut out = locals;
    let central_size = centrals.len() as u32;
    out.extend(centrals);
    out.extend(u32b(0x0605_4b50));
    for v in [0, 0, entries.len(), entries.len()] {
        out.extend(u16b(v));
    }
    out.extend(u32b(central_size));
    out.extend(u32b(offset));
    out.extend(u16b(0));
    out
}

/// `src/systems/save/saveTransfer.js exportEntries`: the store's slots in the app's layout.
pub fn export_entries(storage: &dyn Storage) -> Vec<Entry> {
    let mut out = Vec::new();
    for s in slots_of(storage) {
        let dir = format!("{TRANSFER_DIR}/SAVE{}/", s.key);
        out.push(Entry { name: format!("{dir}{TRANSFER_DATA_FILE}"), data: s.data.into_bytes() });
        out.push(Entry { name: format!("{dir}{TRANSFER_INFO_FILE}"), data: s.info.into_bytes() });
        if let Some(shot) = shot_to_file(s.shot.as_deref()) {
            out.push(Entry { name: format!("{dir}{}", shot.name), data: shot.data });
        }
    }
    out
}

/// `src/systems/save/saveTransfer.js exportSavesZip`: one zip's bytes, or none when the store holds nothing.
pub fn export_saves_zip(storage: &dyn Storage) -> Option<Vec<u8>> {
    let e = export_entries(storage);
    (!e.is_empty()).then(|| zip_store(&e))
}

/// `src/systems/save/saveTransfer.js slotPathOf`: `.../SAVE<n>/<file>` to `(n, file)`; `n` written plainly.
pub fn slot_path_of(name: &str) -> Option<(u64, String)> {
    let (dir, file) = name.rsplit_once('/')?;
    if file.is_empty() {
        return None;
    }
    let seg = dir.rsplit('/').next()?;
    let digits = seg.strip_prefix("SAVE")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: f64 = digits.parse().ok()?;
    (crate::js::num_to_string(n) == digits).then(|| (n as u64, file.to_string()))
}

/// A slot carried in (`collectSlots` row).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarriedSlot {
    /// The JS record's `n`.
    pub n: u64,
    /// The JS record's `data`.
    pub data: String,
    /// The JS record's `info`.
    pub info: String,
    /// The JS record's `shot`.
    pub shot: Option<String>,
}

/// `src/systems/save/saveTransfer.js collectSlots`: the slots the entries carry, each with its data and a card that both parse.
pub fn collect_slots(entries: &[Entry]) -> Vec<CarriedSlot> {
    struct Acc {
        n: u64,
        data: Option<String>,
        info: Option<String>,
        shot: Option<String>,
        spelling: Option<usize>,
    }
    let mut by_n: Vec<Acc> = Vec::new();
    for e in entries {
        let Some((n, file)) = slot_path_of(&e.name) else { continue };
        let i = match by_n.iter().position(|a| a.n == n) {
            Some(i) => i,
            None => {
                by_n.push(Acc { n, data: None, info: None, shot: None, spelling: None });
                by_n.len() - 1
            }
        };
        let s = &mut by_n[i];
        let text = || decode(&e.data);
        if file == TRANSFER_DATA_FILE {
            s.data = Some(text());
        } else if file == TRANSFER_INFO_FILE {
            s.info = Some(text());
        } else if let Some(idx) = TRANSFER_SHOT_FILES.iter().position(|(f, _)| *f == file) {
            if s.spelling.is_none_or(|sp| idx < sp) {
                s.shot = file_to_shot(&file, &e.data);
                s.spelling = Some(idx);
            }
        }
    }
    by_n.sort_by_key(|a| a.n);
    by_n.into_iter()
        .filter_map(|s| {
            let (data, info) = (s.data.filter(|d| !d.is_empty())?, s.info.filter(|i| !i.is_empty())?);
            (serde_json::from_str::<Value>(&info).is_ok() && serde_json::from_str::<Value>(&data).is_ok())
                .then_some(CarriedSlot { n: s.n, data, info, shot: s.shot })
        })
        .collect()
}

/// `importSlots`' answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Imported {
    /// The JS record's `imported`.
    pub imported: Vec<u64>,
    /// The JS record's `skipped`.
    pub skipped: usize,
    /// The JS record's `failed`.
    pub failed: usize,
}

/// A card's identity field as `sameSave` reads it (`?? fallback`).
fn field<'a>(v: &'a Value, p: &str) -> Option<&'a Value> {
    v.pointer(p).filter(|x| !x.is_null())
}

/// `src/systems/save/saveTransfer.js sameSave`: same character, same slot name, same game minute.
fn same_save(a: &Value, b: &Value) -> bool {
    let eq = |p: &str, d: Value| {
        let x = field(a, p).cloned().unwrap_or(d.clone());
        let y = field(b, p).cloned().unwrap_or(d);
        match (&x, &y) {
            (Value::Number(p), Value::Number(q)) => p.as_f64() == q.as_f64(),
            (Value::Object(_), _) | (_, Value::Object(_)) | (Value::Array(_), _) | (_, Value::Array(_)) => false,
            _ => x == y,
        }
    };
    eq("/characterName", Value::from(""))
        && eq("/saveName", Value::from(""))
        && eq("/dateAndTime/gameTime", Value::from(-1))
}

/// `src/systems/save/saveTransfer.js importSlots`: each slot under its own number when free, the first free one otherwise, skipped
/// when the store holds the same save; the card is written last, and a refused write leaves nothing half done.
pub fn import_slots(slots: &[CarriedSlot], storage: &mut dyn Storage) -> Imported {
    let mut r = Imported::default();
    let mut held: Vec<Value> =
        slots_of(storage).iter().map(|s| serde_json::from_str(&s.info).unwrap_or(Value::Null)).collect();
    for s in slots {
        let Ok(info) = serde_json::from_str::<Value>(&s.info) else {
            r.failed += 1;
            continue;
        };
        if held.iter().any(|h| same_save(h, &info)) {
            r.skipped += 1;
            continue;
        }
        let taken = storage.get_item(&format!("{SAVE_DATA_PREFIX}{}", s.n)).is_some()
            || storage.get_item(&format!("{SAVE_INFO_PREFIX}{}", s.n)).is_some();
        let key = if taken { first_free_key(storage) } else { s.n };
        let ok = storage.set_item(&format!("{SAVE_DATA_PREFIX}{key}"), &s.data)
            && s.shot
                .as_deref()
                .filter(|x| !x.is_empty())
                .is_none_or(|x| storage.set_item(&format!("{SAVE_SHOT_PREFIX}{key}"), x))
            && storage.set_item(&format!("{SAVE_INFO_PREFIX}{key}"), &s.info);
        if ok {
            held.push(info);
            r.imported.push(key);
        } else {
            storage.remove_item(&format!("{SAVE_DATA_PREFIX}{key}"));
            storage.remove_item(&format!("{SAVE_SHOT_PREFIX}{key}"));
            r.failed += 1;
        }
    }
    r
}
