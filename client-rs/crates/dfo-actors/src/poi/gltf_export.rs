//! Port of src/poi/gltfExport.js: a POI's parts (or a library entry's) and lights written as one glTF 2.0 binary for a
//! builder's own modelling tool. The game's left-handed frame is mirrored across X (a position's, a normal's and a
//! node's translation's x negated, a rotation written (x, -y, -z, w), each triangle's winding reversed); one node and
//! mesh a part, a primitive a submesh wearing its material (sRGB colours turned linear, the glow's strength past one
//! in KHR_materials_emissive_strength, the picture's transform in KHR_texture_transform, WebP through the required
//! EXT_texture_webp); lights as KHR_lights_punctual points beside the game's own numbers. Bytes in, bytes out.

use std::collections::{BTreeSet, HashMap};

use dfo_travel::skies::srgb_to_linear;
use serde_json::{json, Map, Value};

use super::js::{self, get, num, truthy};

const GLB_MAGIC: u32 = 0x46546c67;
const CHUNK_JSON: u32 = 0x4e4f534a;
const CHUNK_BIN: u32 = 0x004e4942;
const F32: u32 = 5126;
const U16: u32 = 5123;
const U32: u32 = 5125;
const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY_BUFFER: u32 = 34963;

fn wrap_code(w: &str) -> Option<u32> {
    match w {
        "repeat" => Some(10497),
        "clamp" => Some(33071),
        "mirror" => Some(33648),
        _ => None,
    }
}
fn mime(format: &str) -> Option<&'static str> {
    match format {
        "png" => Some("image/png"),
        "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// mirrorQuatX: the same turn in the other hand.
pub fn mirror_quat_x(q: [f64; 4]) -> [f64; 4] {
    [q[0], -q[1] + 0.0, -q[2] + 0.0, q[3]]
}

/// A part's decoded mesh (src/poi/poiMesh.js decodePoiMesh's): its vertices and its submeshes' (start, count).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlbMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub submeshes: Vec<(usize, usize)>,
}

/// A part: its name and key, its mesh, its offset, turn and size, and a material a submesh (the document's own).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlbPart {
    pub name: Option<String>,
    pub key: String,
    pub mesh: GlbMesh,
    pub t: [f64; 3],
    pub r: [f64; 4],
    pub s: [f64; 3],
    pub materials: Vec<Value>,
}

/// A light: where it stands, its sRGB colour, its reach and its intensity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlbLight {
    pub t: [f64; 3],
    pub color: [f64; 3],
    pub radius: f64,
    pub intensity: f64,
    pub flicker: bool,
}

/// A picture as stored: its bytes and format ('png', 'jpeg' or 'webp').
#[derive(Clone, Debug, PartialEq)]
pub struct GlbPicture {
    pub bytes: Vec<u8>,
    pub format: String,
}

/// writeGlb's model; a picture not given is left out, its material plain.
#[derive(Clone, Debug, Default)]
pub struct GlbModel {
    pub name: String,
    pub parts: Vec<GlbPart>,
    pub lights: Vec<GlbLight>,
    pub pictures: HashMap<String, GlbPicture>,
}

fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|&x| num(x)).collect())
}
fn f(v: Option<&Value>) -> f64 {
    js::to_number(v)
}
fn push(g: &mut Map<String, Value>, key: &str, v: Value) -> usize {
    let a = g.entry(key).or_insert_with(|| Value::Array(Vec::new())).as_array_mut().unwrap();
    a.push(v);
    a.len() - 1
}

struct Writer<'a> {
    g: Map<String, Value>,
    used: BTreeSet<&'static str>,
    required: BTreeSet<&'static str>,
    bin: Vec<u8>,
    pictures: &'a HashMap<String, GlbPicture>,
    image_of: HashMap<String, Option<(usize, bool)>>,
    texture_of: HashMap<String, usize>,
    sampler_of: HashMap<String, usize>,
}

impl Writer<'_> {
    /// A buffer view of these bytes, four-byte aligned in the BIN chunk.
    fn view(&mut self, bytes: &[u8], target: u32) -> usize {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let mut v = json!({ "buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len() });
        if target != 0 {
            v["target"] = json!(target);
        }
        self.bin.extend_from_slice(bytes);
        push(&mut self.g, "bufferViews", v)
    }
    fn accessor(&mut self, a: Value) -> usize {
        push(&mut self.g, "accessors", a)
    }
    /// An image's index and whether it is WebP, None where its picture is not given.
    fn image(&mut self, sha: &str) -> Option<(usize, bool)> {
        if let Some(&im) = self.image_of.get(sha) {
            return im;
        }
        let im = self.pictures.get(sha).and_then(|p| Some((p, mime(&p.format)?))).map(|(p, mime)| {
            let bv = self.view(&p.bytes.clone(), 0);
            let name: String = sha.chars().take(12).collect();
            let i = push(&mut self.g, "images", json!({ "name": name, "bufferView": bv, "mimeType": mime }));
            (i, p.format == "webp")
        });
        self.image_of.insert(sha.to_string(), im);
        im
    }
    fn sampler(&mut self, m: &Value) -> usize {
        let wrap = |k: usize| js::to_string(get(Some(m), "wrap").and_then(|w| w.get(k)));
        let filter = js::to_string(get(Some(m), "filter"));
        let key = format!("{}|{}|{}", wrap(0), wrap(1), filter);
        if let Some(&s) = self.sampler_of.get(&key) {
            return s;
        }
        let mut s = Map::new();
        if let Some(c) = wrap_code(&wrap(0)) {
            s.insert("wrapS".into(), json!(c));
        }
        if let Some(c) = wrap_code(&wrap(1)) {
            s.insert("wrapT".into(), json!(c));
        }
        let nearest = filter == "nearest";
        s.insert("magFilter".into(), json!(if nearest { 9728 } else { 9729 }));
        s.insert("minFilter".into(), json!(if nearest { 9984 } else { 9987 }));
        let i = push(&mut self.g, "samplers", Value::Object(s));
        self.sampler_of.insert(key, i);
        i
    }
    fn texture(&mut self, sha: &str, m: &Value) -> Option<usize> {
        let (index, webp) = self.image(sha)?;
        let sampler = self.sampler(m);
        let key = format!("{sha}|{sampler}");
        if let Some(&t) = self.texture_of.get(&key) {
            return Some(t);
        }
        let mut tex = json!({ "sampler": self.sampler(m) });
        if webp {
            tex["extensions"] = json!({ "EXT_texture_webp": { "source": index } });
            self.used.insert("EXT_texture_webp");
            self.required.insert("EXT_texture_webp");
        } else {
            tex["source"] = json!(index);
        }
        let i = push(&mut self.g, "textures", tex);
        self.texture_of.insert(key, i);
        Some(i)
    }
    fn texture_ref(&mut self, index: usize, m: &Value) -> Value {
        let mut r = json!({ "index": index });
        let uv = get(Some(m), "uv").filter(|u| truthy(Some(u)));
        if let Some(uv) = uv {
            let at = |k: &str, i: usize| get(Some(uv), k).and_then(|a| a.get(i));
            let moved = truthy(get(Some(uv), "rotation"))
                || truthy(at("offset", 0))
                || truthy(at("offset", 1))
                || f(at("scale", 0)) != 1.0
                || f(at("scale", 1)) != 1.0;
            if moved {
                let or_null = |v: Option<&Value>| v.cloned().unwrap_or(Value::Null);
                let mut t = Map::new();
                t.insert("offset".into(), or_null(get(Some(uv), "offset")));
                if let Some(rot) = get(Some(uv), "rotation") {
                    t.insert("rotation".into(), rot.clone());
                }
                t.insert("scale".into(), or_null(get(Some(uv), "scale")));
                r["extensions"] = json!({ "KHR_texture_transform": Value::Object(t) });
                self.used.insert("KHR_texture_transform");
            }
        }
        r
    }
    fn material(&mut self, m: &Value, label: String) -> usize {
        let c = |k: usize| f(get(Some(m), "color").and_then(|c| c.get(k)));
        let mut pbr = Map::new();
        pbr.insert(
            "baseColorFactor".into(),
            nums(&[srgb_to_linear(c(0)), srgb_to_linear(c(1)), srgb_to_linear(c(2)), c(3)]),
        );
        pbr.insert("metallicFactor".into(), json!(0));
        pbr.insert("roughnessFactor".into(), json!(1));
        if let Some(sha) = get(Some(m), "texture").filter(|t| truthy(Some(t))) {
            if let Some(ti) = self.texture(&js::to_string(Some(sha)), m) {
                let r = self.texture_ref(ti, m);
                pbr.insert("baseColorTexture".into(), r);
            }
        }
        let mut out = Map::new();
        out.insert("name".into(), label.into());
        out.insert("pbrMetallicRoughness".into(), Value::Object(pbr));
        out.insert("doubleSided".into(), truthy(get(Some(m), "twoSided")).into());
        let glow: Vec<f64> = get(Some(m), "emissiveColor")
            .and_then(Value::as_array)
            .map_or(Vec::new(), |a| a.iter().map(|v| f(Some(v))).collect());
        // Math.max(...glow, 0): NaN wins
        let strength = glow.iter().fold(0f64, |a, &v| if v.is_nan() || a.is_nan() { f64::NAN } else { a.max(v) });
        if strength > 0.0 {
            let k = strength.max(1.0);
            out.insert("emissiveFactor".into(), nums(&glow.iter().map(|&c| srgb_to_linear(c / k)).collect::<Vec<_>>()));
            if k > 1.0 {
                out.insert(
                    "extensions".into(),
                    json!({ "KHR_materials_emissive_strength": { "emissiveStrength": k } }),
                );
                self.used.insert("KHR_materials_emissive_strength");
            }
        }
        if let Some(sha) = get(Some(m), "emissive").filter(|t| truthy(Some(t))) {
            if let Some(ti) = self.texture(&js::to_string(Some(sha)), m) {
                let r = self.texture_ref(ti, m);
                out.insert("emissiveTexture".into(), r);
            }
        }
        match get(Some(m), "alpha").and_then(Value::as_str) {
            Some("cutout") => {
                out.insert("alphaMode".into(), "MASK".into());
                if let Some(c) = get(Some(m), "cutoff") {
                    out.insert("alphaCutoff".into(), c.clone());
                }
            }
            Some("blend") => drop(out.insert("alphaMode".into(), "BLEND".into())),
            _ => {}
        }
        push(&mut self.g, "materials", Value::Object(out))
    }
}

fn f32_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// writeGlb: the model as a .glb.
pub fn write_glb(model: &GlbModel) -> Vec<u8> {
    let name = &model.name;
    let mut g = Map::new();
    g.insert("asset".into(), json!({ "version": "2.0", "generator": "daggerfall-js poi" }));
    g.insert("scene".into(), json!(0));
    g.insert("scenes".into(), json!([{ "name": name, "nodes": [0] }]));
    g.insert("nodes".into(), json!([{ "name": name, "children": [] }]));
    for k in ["meshes", "materials", "accessors", "bufferViews", "buffers"] {
        g.insert(k.into(), json!([]));
    }
    let mut w = Writer {
        g,
        used: BTreeSet::new(),
        required: BTreeSet::new(),
        bin: Vec::new(),
        pictures: &model.pictures,
        image_of: HashMap::new(),
        texture_of: HashMap::new(),
        sampler_of: HashMap::new(),
    };
    for part in &model.parts {
        let mesh = &part.mesh;
        let n = mesh.positions.len() / 3;
        let (mut pos, mut nor) = (vec![0f32; n * 3], vec![0f32; n * 3]);
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for v in 0..n {
            pos[v * 3] = -mesh.positions[v * 3] + 0.0;
            pos[v * 3 + 1] = mesh.positions[v * 3 + 1];
            pos[v * 3 + 2] = mesh.positions[v * 3 + 2];
            nor[v * 3] = -mesh.normals.get(v * 3).copied().unwrap_or(f32::NAN) + 0.0;
            nor[v * 3 + 1] = mesh.normals.get(v * 3 + 1).copied().unwrap_or(f32::NAN);
            nor[v * 3 + 2] = mesh.normals.get(v * 3 + 2).copied().unwrap_or(f32::NAN);
            for k in 0..3 {
                lo[k] = dfo_js::min(lo[k], pos[v * 3 + k] as f64);
                hi[k] = dfo_js::max(hi[k], pos[v * 3 + k] as f64);
            }
        }
        let (lo, hi) = if n > 0 { (lo, hi) } else { ([0.0; 3], [0.0; 3]) };
        let bv = w.view(&f32_bytes(&pos), ARRAY_BUFFER);
        let p = w.accessor(
            json!({ "bufferView": bv, "componentType": F32, "count": n, "type": "VEC3", "min": nums(&lo), "max": nums(&hi) }),
        );
        let bv = w.view(&f32_bytes(&nor), ARRAY_BUFFER);
        let nn = w.accessor(json!({ "bufferView": bv, "componentType": F32, "count": n, "type": "VEC3" }));
        let bv = w.view(&f32_bytes(&mesh.uvs), ARRAY_BUFFER);
        let t = w.accessor(json!({ "bufferView": bv, "componentType": F32, "count": n, "type": "VEC2" }));
        let wide = n > 65535;
        let label = part.name.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| part.key.clone());
        let mut primitives = Vec::new();
        for (k, &(start, count)) in mesh.submeshes.iter().enumerate() {
            let mut idx = vec![0u32; count];
            let at = |i: usize| mesh.indices.get(start + i).copied().unwrap_or(0);
            let mut i = 0;
            while i + 2 < count {
                (idx[i], idx[i + 1], idx[i + 2]) = (at(i), at(i + 2), at(i + 1));
                i += 3;
            }
            let bytes: Vec<u8> = if wide {
                idx.iter().flat_map(|x| x.to_le_bytes()).collect()
            } else {
                idx.iter().flat_map(|&x| (x as u16).to_le_bytes()).collect()
            };
            let bv = w.view(&bytes, ELEMENT_ARRAY_BUFFER);
            let ia = w.accessor(
                json!({ "bufferView": bv, "componentType": if wide { U32 } else { U16 }, "count": count, "type": "SCALAR" }),
            );
            let m = part.materials.get(k).cloned().unwrap_or(Value::Null);
            let mi = w.material(&m, format!("{label} {}", k + 1));
            primitives.push(json!({
                "attributes": { "POSITION": p, "NORMAL": nn, "TEXCOORD_0": t }, "indices": ia, "material": mi, "mode": 4,
            }));
        }
        let mi = push(&mut w.g, "meshes", json!({ "name": label, "primitives": primitives }));
        let node = json!({
            "name": label, "mesh": mi, "translation": nums(&[-part.t[0] + 0.0, part.t[1], part.t[2]]),
            "rotation": nums(&mirror_quat_x(part.r)), "scale": nums(&part.s),
        });
        let ni = push(&mut w.g, "nodes", node);
        w.g["nodes"][0]["children"].as_array_mut().unwrap().push(json!(ni));
    }
    if !model.lights.is_empty() {
        w.used.insert("KHR_lights_punctual");
        let lights: Vec<Value> = model
            .lights
            .iter()
            .map(|l| {
                json!({
                    "type": "point", "color": nums(&l.color.map(srgb_to_linear)),
                    "intensity": num(l.intensity * std::f64::consts::PI), "range": num(l.radius),
                    "extras": { "poi": { "color": nums(&l.color), "intensity": num(l.intensity), "radius": num(l.radius), "flicker": l.flicker } },
                })
            })
            .collect();
        w.g.insert("extensions".into(), json!({ "KHR_lights_punctual": { "lights": lights } }));
        for (i, l) in model.lights.iter().enumerate() {
            let node = json!({
                "name": format!("light {}", i + 1), "translation": nums(&[-l.t[0] + 0.0, l.t[1], l.t[2]]),
                "extensions": { "KHR_lights_punctual": { "light": i } },
            });
            let ni = push(&mut w.g, "nodes", node);
            w.g["nodes"][0]["children"].as_array_mut().unwrap().push(json!(ni));
        }
    }
    let mut g = w.g;
    if !w.used.is_empty() {
        g.insert("extensionsUsed".into(), json!(w.used.iter().collect::<Vec<_>>()));
    }
    if !w.required.is_empty() {
        g.insert("extensionsRequired".into(), json!(w.required.iter().collect::<Vec<_>>()));
    }
    for k in ["meshes", "materials", "accessors", "bufferViews"] {
        if g[k].as_array().is_some_and(Vec::is_empty) {
            g.shift_remove(k);
        }
    }
    if g["nodes"][0]["children"].as_array().is_some_and(Vec::is_empty) {
        g["nodes"][0].as_object_mut().unwrap().shift_remove("children");
    }
    let pad4 = |n: usize| (n + 3) & !3;
    let bin_total = pad4(w.bin.len());
    if bin_total > 0 {
        g.insert("buffers".into(), json!([{ "byteLength": bin_total }]));
    } else {
        g.shift_remove("buffers");
    }
    let text = js::stringify(&Value::Object(g));
    let json = text.as_bytes();
    let json_len = pad4(json.len());
    let total = 12 + 8 + json_len + if bin_total > 0 { 8 + bin_total } else { 0 };
    let mut out = Vec::with_capacity(total);
    for v in [GLB_MAGIC, 2, total as u32, json_len as u32, CHUNK_JSON] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(json);
    out.resize(20 + json_len, 0x20);
    if bin_total > 0 {
        out.extend_from_slice(&(bin_total as u32).to_le_bytes());
        out.extend_from_slice(&CHUNK_BIN.to_le_bytes());
        out.extend_from_slice(&w.bin);
        out.resize(total, 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_model_is_a_header_and_its_json() {
        let b = write_glb(&GlbModel { name: "x".into(), ..Default::default() });
        assert_eq!(&b[0..4], b"glTF");
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize, b.len());
        let json = std::str::from_utf8(&b[20..]).unwrap().trim_end();
        assert_eq!(
            json,
            r#"{"asset":{"version":"2.0","generator":"daggerfall-js poi"},"scene":0,"scenes":[{"name":"x","nodes":[0]}],"nodes":[{"name":"x"}]}"#
        );
        assert_eq!(mirror_quat_x([0.0, 0.0, 0.5, 1.0]), [0.0, 0.0, -0.5, 1.0]);
        assert!(mirror_quat_x([0.0, 0.0, 0.0, 1.0])[1].is_sign_positive());
    }
}
