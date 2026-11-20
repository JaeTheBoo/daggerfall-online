//! Port of src/poi/poiTransfer.js: POIs and models out of the editor and back in. A model's parts and lights as one
//! .glb ([`export_model`]), the documents and entries of a pack with every asset they name ([`export_pack`]), and a
//! checked pack into the store ([`import_pack`]): every asset put, every library entry shelved where its id is free,
//! left where the store has it as the pack does, and put under a copy's id of its own where the store has another,
//! never over it; every POI handed back to be opened as a change to the live revision, or as new.
//!
//! Left to the host: the file dialogs, the .zip a pack is written to and read from (src/poi/poiPack.js writePack and
//! readPack), decoding a part's mesh (src/poi/poiMesh.js decodePoiMesh), and the store's calls, which answer here as
//! src/poi/poiService.js answers them, synchronously.

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::gltf_export::{write_glb, GlbLight, GlbMesh, GlbModel, GlbPart, GlbPicture};
use super::image::{poi_image_meta_of, ImageFormat};
use super::js::{self, get, strict_eq, truthy};
use super::law::{mint_shelf_id, poi_assets_of};
use super::pack::pack_refusal;

/// fileNameOf: a name a file may carry (letters, digits, spaces, dashes and underscores, never empty) and `ext`.
pub fn file_name_of(name: &str, ext: &str, fallback: &str) -> String {
    // shortcut: Rust's alphabetic and numeric classes stand for \p{L} and \p{N} (they also keep a few combining
    // marks the regex drops); upgrade with a Unicode property table if a name ever turns on one.
    let kept: String = name.chars().filter(|&c| c.is_alphabetic() || c.is_numeric() || " _-".contains(c)).collect();
    let mut dashed = String::new();
    for w in dfo_js::trim(&kept).split(' ').filter(|w| !w.is_empty()) {
        if !dashed.is_empty() {
            dashed.push('-');
        }
        dashed.push_str(w);
    }
    let units: Vec<u16> = dashed.encode_utf16().take(64).collect();
    let cut = String::from_utf16_lossy(&units);
    format!("{}.{ext}", if cut.is_empty() { fallback } else { &cut })
}

fn fetch_failed(sha: &str) -> Value {
    json!({ "ok": false, "code": "export-fetch", "sha": sha })
}
fn arr<const N: usize>(v: Option<&Value>) -> [f64; N] {
    std::array::from_fn(|i| js::to_number(v.and_then(|a| a.get(i))))
}

/// exportModel: a model's parts (each `mesh` an asset's sha) and lights as a .glb, every mesh fetched and decoded and
/// every picture fetched and known by its header; `Err({ ok: false, code: 'export-fetch', sha })` where one fails.
pub fn export_model(
    name: &str,
    parts: &[Value],
    lights: &[Value],
    mut fetch_asset: impl FnMut(&str) -> Option<Vec<u8>>,
    decode_mesh: impl Fn(&[u8]) -> Option<GlbMesh>,
) -> Result<Vec<u8>, Value> {
    let mut model = GlbModel { name: name.to_string(), ..Default::default() };
    for p in parts {
        let sha = js::to_string(get(Some(p), "mesh"));
        let mesh = fetch_asset(&sha).as_deref().and_then(&decode_mesh).ok_or_else(|| fetch_failed(&sha))?;
        let materials: Vec<Value> = get(Some(p), "materials").and_then(Value::as_array).cloned().unwrap_or_default();
        for m in &materials {
            for k in ["texture", "emissive"] {
                let Some(sha) = get(Some(m), k).filter(|v| truthy(Some(v))).map(|v| js::to_string(Some(v))) else {
                    continue;
                };
                if model.pictures.contains_key(&sha) {
                    continue;
                }
                let bytes = fetch_asset(&sha).ok_or_else(|| fetch_failed(&sha))?;
                let format = match poi_image_meta_of(&bytes).map_err(|_| fetch_failed(&sha))?.format {
                    ImageFormat::Png => "png",
                    ImageFormat::Jpeg => "jpeg",
                    ImageFormat::Webp => "webp",
                };
                model.pictures.insert(sha, GlbPicture { bytes, format: format.into() });
            }
        }
        model.parts.push(GlbPart {
            name: get(Some(p), "name").and_then(Value::as_str).map(String::from),
            key: js::to_string(get(Some(p), "key")),
            mesh,
            t: arr(get(Some(p), "t")),
            r: arr(get(Some(p), "r")),
            s: arr(get(Some(p), "s")),
            materials,
        });
    }
    model.lights = lights
        .iter()
        .map(|l| GlbLight {
            t: arr(get(Some(l), "t")),
            color: arr(get(Some(l), "color")),
            radius: js::to_number(get(Some(l), "radius")),
            intensity: js::to_number(get(Some(l), "intensity")),
            flicker: truthy(get(Some(l), "flicker")),
        })
        .collect();
    Ok(write_glb(&model))
}

/// exportPack before its .zip: the pack's law asked first, then every asset the documents and entries name fetched
/// once, in order - the host's writePack writes them. `Err` is the refusal `{ ok: false, code, ... }`.
pub fn export_pack(
    pois: &[Value],
    shelf: &[Value],
    mut fetch_asset: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Result<Vec<(String, Vec<u8>)>, Value> {
    if let Some(r) = pack_refusal(pois, shelf) {
        let mut v = json!({ "ok": false });
        v.as_object_mut().unwrap().extend(r.to_json().as_object().unwrap().clone());
        return Err(v);
    }
    let mut assets: Vec<(String, Vec<u8>)> = Vec::new();
    for d in pois.iter().chain(shelf) {
        let a = poi_assets_of(d);
        for sha in a.meshes.iter().chain(&a.textures) {
            if assets.iter().any(|(s, _)| s == sha) {
                continue;
            }
            assets.push((sha.clone(), fetch_asset(sha).ok_or_else(|| fetch_failed(sha))?));
        }
    }
    Ok(assets)
}

/// JS key order: index-like keys first, then the rest.
fn in_order(v: &Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(in_order).collect()),
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort_by(|a, b| dfo_js::utf16_cmp(a, b));
            Value::Object(keys.into_iter().map(|k| (k.clone(), in_order(&m[k]))).collect())
        }
        _ => v.clone(),
    }
}

/// An entry's content as one text: every object's keys sorted, its id left out.
pub fn content_of(entry: &Value) -> String {
    let mut e = entry.as_object().cloned().unwrap_or_default();
    e.insert("id".into(), Value::Null);
    js::stringify(&in_order(&Value::Object(e)))
}

/// The ids a copy of an entry is offered before one is minted afresh.
pub const POI_COPY_IDS: i32 = 8;

/// copyIdOf: `lib-` and twelve hex of the sha256 of the entry's id, `k` and its content.
pub fn copy_id_of(entry: &Value, k: i32, content: &str) -> String {
    let text = format!("{}\n{k}\n{content}", js::to_string(get(Some(entry), "id")));
    let hex: String = Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("lib-{}", &hex[..12])
}

/// The store, as src/poi/poiService.js answers: `{ ok: true, data }` or `{ ok: false, error, problems? }`.
pub trait PoiStore {
    fn put_asset(&mut self, bytes: &[u8], kind: &str) -> Value;
    fn history(&mut self, id: &Value) -> Value;
    fn shelf_entry(&mut self, id: &Value) -> Value;
    fn shelve(&mut self, item: &Value) -> Value;
    /// Six random bytes for an id of its own.
    fn rand(&mut self) -> [u8; 6];
}

fn ok(v: &Value) -> bool {
    truthy(get(Some(v), "ok"))
}
fn error_is(v: &Value, e: &str) -> bool {
    get(Some(v), "error").and_then(Value::as_str) == Some(e)
}

/// shelveOne: one entry onto the shelf, never over another.
fn shelve_one(entry: &Value, store: &mut dyn PoiStore) -> Value {
    let content = content_of(entry);
    for k in -1..=POI_COPY_IDS {
        let id = if k < 0 {
            get(Some(entry), "id").cloned().unwrap_or(Value::Null)
        } else if k < POI_COPY_IDS {
            copy_id_of(entry, k, &content).into()
        } else {
            mint_shelf_id(store.rand()).into()
        };
        let had = store.shelf_entry(&id);
        if ok(&had) {
            let item = get(get(Some(&had), "data"), "item").cloned().unwrap_or(Value::Null);
            if content_of(&item) == content {
                return json!({ "ok": true, "id": id, "copied": k >= 0, "already": true });
            }
            continue;
        }
        if error_is(&had, "poi-gone") {
            continue;
        }
        if !error_is(&had, "not-found") {
            return had;
        }
        let item = if k < 0 {
            entry.clone()
        } else {
            let mut e = entry.as_object().cloned().unwrap_or_default();
            e.insert("id".into(), id.clone());
            Value::Object(e)
        };
        let r = store.shelve(&item);
        if ok(&r) {
            return json!({ "ok": true, "id": id, "copied": k >= 0, "already": false });
        }
        if !error_is(&r, "poi-not-author") && !error_is(&r, "poi-gone") {
            return r;
        }
    }
    json!({ "ok": false, "error": "poi-not-author" })
}

/// A read pack: its documents, its entries, and its assets by sha (kind and bytes), in the pack's order.
#[derive(Clone, Debug, Default)]
pub struct ReadPack {
    pub pois: Vec<Value>,
    pub shelf: Vec<Value>,
    pub assets: Vec<(String, String, Vec<u8>)>,
}

/// importPack: a checked pack into the store. Answers `{ ok: true, open, shelved, copied, already, uploaded, existed }`
/// or the store's refusal `{ ok: false, error, at, problems? }`.
pub fn import_pack(pack: &ReadPack, store: &mut dyn PoiStore, mut progress: impl FnMut(usize, usize)) -> Value {
    let total = pack.assets.len() + pack.shelf.len() + pack.pois.len();
    let (mut done, mut uploaded, mut existed, mut shelved, mut copied, mut already) = (0, 0, 0, 0, 0, 0);
    let refusal = |r: &Value, at: Value| {
        let mut m = Map::new();
        m.insert("ok".into(), false.into());
        m.insert("error".into(), get(Some(r), "error").cloned().unwrap_or(Value::Null));
        m.insert("at".into(), at);
        if let Some(p) = get(Some(r), "problems").filter(|p| truthy(Some(p))) {
            m.insert("problems".into(), p.clone());
        }
        Value::Object(m)
    };
    let name = |d: &Value| get(Some(d), "name").cloned().unwrap_or(Value::Null);
    for (sha, kind, bytes) in &pack.assets {
        let r = store.put_asset(bytes, kind);
        if !ok(&r) {
            return refusal(&r, sha.clone().into());
        }
        if truthy(get(get(Some(&r), "data"), "existed")) {
            existed += 1;
        } else {
            uploaded += 1;
        }
        done += 1;
        progress(done, total);
    }
    for entry in &pack.shelf {
        let r = shelve_one(entry, store);
        if !ok(&r) {
            return refusal(&r, name(entry));
        }
        shelved += 1;
        copied += usize::from(truthy(get(Some(&r), "copied")));
        already += usize::from(truthy(get(Some(&r), "already")));
        done += 1;
        progress(done, total);
    }
    let mut open = Vec::new();
    for doc in &pack.pois {
        let id = get(Some(doc), "id").cloned().unwrap_or(Value::Null);
        let h = store.history(&id);
        if ok(&h) {
            let data = get(Some(&h), "data");
            let live_rev = get(data, "liveRev");
            let live = get(data, "revs")
                .and_then(Value::as_array)
                .and_then(|revs| revs.iter().find(|x| strict_eq(get(Some(x), "rev"), live_rev)))
                .and_then(|x| get(Some(x), "doc"))
                .cloned()
                .unwrap_or(Value::Null);
            let base = live_rev.cloned().unwrap_or(Value::Null);
            let state = if truthy(live_rev) { "live" } else { "draft" };
            open.push(json!({ "id": id, "doc": doc, "saved": live, "base": base, "state": state }));
        } else if error_is(&h, "not-found") {
            open.push(json!({ "id": id, "doc": doc, "saved": null, "base": null, "state": "new" }));
        } else {
            return refusal(&h, name(doc));
        }
        done += 1;
        progress(done, total);
    }
    json!({ "ok": true, "open": open, "shelved": shelved, "copied": copied, "already": already, "uploaded": uploaded, "existed": existed })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_keep_letters_digits_and_dashes() {
        assert_eq!(file_name_of("  My Tower: été!  2 ", "glb", "poi"), "My-Tower-été-2.glb");
        assert_eq!(file_name_of("???", "zip", "poi"), "poi.zip");
        assert_eq!(file_name_of(&"a".repeat(80), "glb", "poi").len(), 64 + 4);
    }

    #[test]
    fn content_leaves_the_id_out_and_sorts_keys() {
        let a = json!({ "id": "lib-1", "b": 1, "a": { "y": 2, "x": [1, { "d": 0, "c": 1 }] } });
        let b = json!({ "a": { "x": [1, { "c": 1, "d": 0 }], "y": 2 }, "b": 1, "id": "lib-2" });
        assert_eq!(content_of(&a), content_of(&b));
        assert_eq!(content_of(&a), r#"{"a":{"x":[1,{"c":1,"d":0}],"y":2},"b":1,"id":null}"#);
    }
}
