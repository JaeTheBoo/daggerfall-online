//! The decorator's two per-device lists, as text in and text out (`src/systems/decor/decorHotbar.js`,
//! `src/systems/decor/decorFavourites.js`): the hotbar's ten catalogue ids and the favourites. Where they are kept is the host's.

use serde_json::Value;

/// The storage keys the JS keeps them under.
pub const DECOR_HOTBAR_KEY: &str = "dfdecor-hotbar";
pub const DECOR_FAV_KEY: &str = "dfdecor-fav";
pub const DECOR_HOT_SLOTS: usize = 10;

fn digits(s: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}
/// A catalogue id (`m41000`, `f210.3`), never a placed piece nor a display name.
pub fn decor_catalogue_id_ok(key: &str) -> bool {
    if let Some(m) = key.strip_prefix('m') {
        return digits(m, 1, 6);
    }
    key.strip_prefix('f').and_then(|f| f.split_once('.')).is_some_and(|(a, r)| digits(a, 1, 5) && digits(r, 1, 5))
}
/// `decorHotId(key)`.
pub fn decor_hot_id(key: Option<&Value>) -> bool {
    key.and_then(Value::as_str).is_some_and(decor_catalogue_id_ok)
}

/// `loadDecorHotbar(storage)` over the stored text (None: nothing stored): ten slots, an empty one None.
pub fn load_decor_hotbar(raw: Option<&str>) -> Vec<Option<String>> {
    let mut out = vec![None; DECOR_HOT_SLOTS];
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return out };
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(raw) else { return out };
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = list.get(i).and_then(Value::as_str).filter(|k| decor_catalogue_id_ok(k)).map(str::to_string);
    }
    out
}
/// `saveDecorHotbar(slots)`'s text: ten entries, any that is no catalogue id null.
pub fn decor_hotbar_text(slots: &[Option<String>]) -> String {
    let out: Vec<Value> = (0..DECOR_HOT_SLOTS)
        .map(|i| match slots.get(i).and_then(Option::as_deref) {
            Some(k) if decor_catalogue_id_ok(k) => Value::String(k.into()),
            _ => Value::Null,
        })
        .collect();
    Value::Array(out).to_string()
}

/// `loadDecorFavourites(storage)` over the stored text: the saved ids, once each, in order.
pub fn load_decor_favourites(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    let Ok(v) = serde_json::from_str::<Value>(raw) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for k in v.as_array().into_iter().flatten().filter_map(Value::as_str) {
        if decor_catalogue_id_ok(k) && !out.iter().any(|o| o == k) {
            out.push(k.to_string());
        }
    }
    out
}
/// `saveDecorFavourites(ids)`'s text.
pub fn decor_favourites_text(ids: &[String]) -> String {
    Value::from(ids.to_vec()).to_string()
}
/// `toggleDecorFavourite(key)`: the ids after marking or unmarking `key` (a key that is no catalogue id changes none).
pub fn toggle_decor_favourite(ids: &[String], key: Option<&Value>) -> Vec<String> {
    let mut out = ids.to_vec();
    let Some(k) = key.and_then(Value::as_str).filter(|k| decor_catalogue_id_ok(k)) else { return out };
    match out.iter().position(|o| o == k) {
        Some(i) => {
            out.remove(i);
        }
        None => out.push(k.to_string()),
    }
    out
}
