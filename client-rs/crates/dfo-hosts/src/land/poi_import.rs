//! Port of src/poi/poiImport.js: a model file into the POI store, from the file a builder chose to the parts the
//! editor places. Prepared ([`prepare_import`]): each part's mesh held to the realm's law (dfo-scene `poi_mesh`), its
//! glTF materials as the document's, each image read by its own header (one the store would refuse set aside with a
//! warning, the materials that wore it plain). Uploaded ([`upload_import`]): every mesh and every worn image put
//! once by its bytes, the materials' image indices turned into the pictures' names; a refusal stops the import and
//! says which part.
//!
//! Also here: the two glTF readers' helpers the import calls (src/poi/gltfImport.js poiMaterialOf and poiLightOf).
//! The glTF reader and bake themselves come in as [`GltfModel`] and [`BakedPart`].

use dfo_actors::poi::image::poi_image_meta_of;
use dfo_js::round;
use dfo_render::dynamic_skies::presets::linear_to_srgb;
use dfo_scene::poi::edit::{law_name, new_light};
use dfo_scene::poi_mesh::{encode_poi_mesh, poi_mesh_error, PoiMesh};
use serde_json::{json, Value};

/// POI_LIMITS.name.
const NAME_MAX: usize = 64;

fn round6(v: f64) -> f64 {
    round(v * 1e6) / 1e6 + 0.0
}

fn clamp01(v: Option<&Value>, or: f64) -> f64 {
    let n = match v {
        None | Some(Value::Null) => or,
        Some(x) => x.as_f64().unwrap_or(0.0),
    };
    if n.is_nan() {
        0.0
    } else {
        n.clamp(0.0, 1.0)
    }
}

/// poiMaterialOf: a glTF material (readGltf's) as a POI material, its texture fields the images' indices.
pub fn poi_material_of(m: &Value) -> Value {
    let tex = m.get("base").filter(|v| !v.is_null()).or_else(|| m.get("emissive").filter(|v| !v.is_null()));
    let strength =
        m.get("emissiveStrength").map_or(1.0, |v| v.as_f64().filter(|f| !f.is_nan()).unwrap_or(0.0)).max(0.0);
    let ones = json!([1, 1, 1, 1]);
    let color = m.get("color").filter(|v| !v.is_null()).unwrap_or(&ones);
    let mut c: Vec<f64> = (0..3).map(|k| round6(linear_to_srgb(clamp01(color.get(k), 0.0)))).collect();
    c.push(clamp01(color.get(3), 1.0));
    let image = |k: &str| m.get(k).filter(|v| !v.is_null()).map_or(Value::Null, |v| v["image"].clone());
    let zero = json!([0, 0, 0]);
    let ef = m.get("emissiveFactor").filter(|v| !v.is_null()).unwrap_or(&zero);
    let emissive_color: Vec<f64> = ef
        .as_array()
        .map(|a| a.iter().map(|c| round6(linear_to_srgb(clamp01(Some(c), 0.0)) * strength).clamp(0.0, 16.0)).collect())
        .unwrap_or_default();
    json!({
        "texture": image("base"),
        "color": c,
        "emissive": image("emissive"),
        "emissiveColor": emissive_color,
        "alpha": m.get("alpha").filter(|v| !v.is_null()).cloned().unwrap_or(json!("opaque")),
        "cutoff": clamp01(m.get("cutoff"), 0.5),
        "twoSided": m.get("twoSided").is_some_and(|v| v.as_bool().unwrap_or(!v.is_null())),
        "wrap": tex.and_then(|t| t.get("wrap")).cloned().unwrap_or(json!(["repeat", "repeat"])),
        "filter": tex.and_then(|t| t.get("filter")).cloned().unwrap_or(json!("linear")),
        "uv": { "offset": [0, 0], "scale": [1, 1], "rotation": 0 },
    })
}

/// poiLightOf: a glTF point light as a POI light, where it stands from the model's origin in the game's frame (X
/// mirrored); the editor's own numbers kept where the light still says them.
pub fn poi_light_of(l: &Value, fresh: &Value) -> Value {
    let at = |k: usize| l["at"].get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    let t = [round6(-at(0)), round6(at(1)), round6(at(2))];
    let color: Vec<f64> =
        (0..3).map(|k| round6(linear_to_srgb(clamp01(l.get("color").and_then(|c| c.get(k)), 1.0)))).collect();
    let intensity = round6(
        l.get("intensity").and_then(Value::as_f64).filter(|f| !f.is_nan()).unwrap_or(0.0) / std::f64::consts::PI,
    );
    let radius = l.get("range").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| fresh["radius"].clone());
    let own = l.get("poi").filter(|v| v.is_object());
    let flicker = own
        .and_then(|o| o.get("flicker"))
        .and_then(Value::as_bool)
        .unwrap_or(fresh["flicker"].as_bool().unwrap_or(false));
    let near = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) if a.is_finite() && b.is_finite() => (a - b).abs() <= 1e-4 * 1f64.max(b.abs()),
        _ => false,
    };
    let own_color = own
        .and_then(|o| o.get("color"))
        .and_then(Value::as_array)
        .filter(|c| c.len() == 3 && c.iter().enumerate().all(|(k, v)| near(v.as_f64(), Some(color[k]))))
        .cloned()
        .map_or_else(|| json!(color), Value::Array);
    let own_num = |k: &str| own.and_then(|o| o.get(k)).and_then(Value::as_f64);
    json!({
        "t": t,
        "color": own_color,
        "radius": if near(own_num("radius"), radius.as_f64()) { json!(own_num("radius")) } else { radius },
        "intensity": if near(own_num("intensity"), Some(intensity)) { json!(own_num("intensity")) } else { json!(intensity) },
        "flicker": flicker,
    })
}

/// One image of a read glTF: its name and bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct GltfImage {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// A read glTF (readGltf's): its name, warnings, images, materials and point lights.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GltfModel {
    pub name: String,
    pub warnings: Vec<Value>,
    pub images: Vec<GltfImage>,
    pub materials: Vec<Value>,
    pub lights: Vec<Value>,
}

/// One baked part (bakeGltf's): its name, where it stands, its mesh, its materials' indices, and the law's code when
/// the bake would not build it.
#[derive(Clone, Debug, PartialEq)]
pub struct BakedPart {
    pub name: String,
    pub position: [f64; 3],
    pub mesh: PoiMesh,
    pub materials: Vec<usize>,
    pub refused: Option<String>,
}

/// A prepared part: its encoded mesh, its counts and its materials.
#[derive(Clone, Debug, PartialEq)]
pub struct PreparedPart {
    pub name: String,
    pub position: [f64; 3],
    pub bytes: Vec<u8>,
    pub submeshes: usize,
    pub vertices: usize,
    pub triangles: usize,
    pub materials: Vec<Value>,
}

/// prepareImport's answer: the parts, the lights, the images the store would take (None for one set aside), the
/// warnings and the refused parts (`(name, code)`).
#[derive(Clone, Debug, PartialEq)]
pub struct Prepared {
    pub name: String,
    pub parts: Vec<PreparedPart>,
    pub lights: Vec<Value>,
    pub images: Vec<Option<GltfImage>>,
    pub warnings: Vec<Value>,
    pub refused: Vec<(String, String)>,
}

/// prepareImport: a baked model as an import.
pub fn prepare_import(model: &GltfModel, baked: &[BakedPart]) -> Prepared {
    let mut warnings = model.warnings.clone();
    let images: Vec<Option<GltfImage>> = model
        .images
        .iter()
        .enumerate()
        .map(|(i, im)| match poi_image_meta_of(&im.bytes) {
            Ok(_) => Some(im.clone()),
            Err(why) => {
                warnings.push(json!({ "code": "image-format", "image": i, "why": why }));
                None
            }
        })
        .collect();
    let has = |v: &Value| v.as_u64().is_some_and(|i| images.get(i as usize).is_some_and(Option::is_some));
    let (mut parts, mut refused) = (Vec::new(), Vec::new());
    for p in baked {
        if let Some(code) = p.refused.clone().or_else(|| poi_mesh_error(&p.mesh).map(str::to_string)) {
            refused.push((p.name.clone(), code));
            continue;
        }
        let materials = p
            .materials
            .iter()
            .map(|&mi| {
                let mut m = poi_material_of(model.materials.get(mi).unwrap_or(&Value::Null));
                // a picture the store will not take: the material plain (its colour kept)
                for k in ["texture", "emissive"] {
                    if !m[k].is_null() && !has(&m[k]) {
                        m[k] = Value::Null;
                    }
                }
                m
            })
            .collect();
        let name = law_name(&p.name, NAME_MAX);
        parts.push(PreparedPart {
            name: if name.is_empty() { law_name(&model.name, NAME_MAX) } else { name },
            position: p.position,
            bytes: encode_poi_mesh(&p.mesh).unwrap_or_default(),
            submeshes: p.mesh.submeshes.len(),
            vertices: p.mesh.positions.len() / 3,
            triangles: p.mesh.indices.len() / 3,
            materials,
        });
    }
    let fresh = new_light([0.0, 2.0, 0.0]);
    let lights = model.lights.iter().map(|l| poi_light_of(l, &fresh)).collect();
    Prepared { name: law_name(&model.name, NAME_MAX), parts, lights, images, warnings, refused }
}

/// The store's answer to one put: the asset's sha and its meta, or its refusal (`error`, `why`).
pub type PutResult = Result<(String, Value), (String, Option<String>)>;

/// uploadImport's answer: the asset (`{ name, parts, lights }`) and each upload's meta by sha (`kind` beside it, and
/// its bytes), or the refusal and the part or image it stopped on.
#[derive(Clone, Debug, PartialEq)]
pub enum Uploaded {
    Ok { asset: Value, metas: Vec<(String, Value)> },
    Refused { error: String, why: Option<String>, part: Option<String>, image: Option<String> },
}

/// uploadImport: every image the parts wear and every mesh, once each, by `put` (poiPutAsset over the session's door:
/// `put(bytes, "mesh" | "texture")`); `progress(done, of)` after each.
pub fn upload_import(
    prep: &Prepared,
    put: &mut dyn FnMut(&[u8], &str) -> PutResult,
    progress: &mut dyn FnMut(usize, usize),
) -> Uploaded {
    let mut metas: Vec<(String, Value)> = Vec::new();
    let mut meta_set = |sha: String, m: Value| match metas.iter_mut().find(|(s, _)| *s == sha) {
        Some(e) => e.1 = m,
        None => metas.push((sha, m)),
    };
    let mut worn: Vec<usize> = Vec::new();
    for p in &prep.parts {
        for m in &p.materials {
            for k in ["texture", "emissive"] {
                if let Some(i) = m[k].as_u64().map(|i| i as usize) {
                    if !worn.contains(&i) {
                        worn.push(i);
                    }
                }
            }
        }
    }
    let total = worn.len() + prep.parts.len();
    let mut done = 0;
    let mut sha_of_image: Vec<(usize, String)> = Vec::new();
    for &i in &worn {
        let Some(im) = prep.images.get(i).and_then(Option::as_ref) else { continue };
        match put(&im.bytes, "texture") {
            Err((error, why)) => return Uploaded::Refused { error, why, part: None, image: Some(im.name.clone()) },
            Ok((sha, meta)) => {
                let mut m = json!({ "kind": "texture" });
                if let (Some(o), Some(src)) = (m.as_object_mut(), meta.as_object()) {
                    o.extend(src.clone());
                    o.insert("bytes".into(), json!(im.bytes.len()));
                }
                sha_of_image.push((i, sha.clone()));
                meta_set(sha, m);
            }
        }
        done += 1;
        progress(done, total);
    }
    let sha_of = |v: &Value| -> Value {
        v.as_u64().map_or(Value::Null, |i| {
            sha_of_image.iter().find(|(k, _)| *k == i as usize).map_or(Value::Null, |(_, s)| json!(s))
        })
    };
    let mut parts = Vec::new();
    for p in &prep.parts {
        match put(&p.bytes, "mesh") {
            Err((error, why)) => return Uploaded::Refused { error, why, part: Some(p.name.clone()), image: None },
            Ok((sha, meta)) => {
                let mut m = json!({ "kind": "mesh" });
                if let (Some(o), Some(src)) = (m.as_object_mut(), meta.as_object()) {
                    o.extend(src.clone());
                    o.insert("bytes".into(), json!(p.bytes.len()));
                }
                meta_set(sha.clone(), m);
                let materials: Vec<Value> = p
                    .materials
                    .iter()
                    .map(|m| {
                        let mut m = m.clone();
                        m["texture"] = sha_of(&m["texture"]);
                        m["emissive"] = sha_of(&m["emissive"]);
                        m
                    })
                    .collect();
                parts.push(json!({ "name": p.name, "mesh": sha, "submeshes": p.submeshes, "t": p.position, "materials": materials }));
            }
        }
        done += 1;
        progress(done, total);
    }
    Uploaded::Ok { asset: json!({ "name": prep.name, "parts": parts, "lights": prep.lights }), metas }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every number as an f64, so an integer the JS wrote and a float this computes compare.
    fn norm(v: &Value) -> Value {
        match v {
            Value::Number(n) => json!(n.as_f64()),
            Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
            Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
            _ => v.clone(),
        }
    }

    #[test]
    #[allow(clippy::approx_constant)] // node's digits, pinned as printed
    fn material_and_light_match_js() {
        // node: poiMaterialOf({ base: { image: 2, wrap: ['clamp', 'repeat'] }, color: [0.5, 0.25, 1.2, 0.5],
        //   emissiveFactor: [0.2, 0, 1], emissiveStrength: 3, twoSided: 1 })
        let m = poi_material_of(&json!({ "base": { "image": 2, "wrap": ["clamp", "repeat"] },
            "color": [0.5, 0.25, 1.2, 0.5], "emissiveFactor": [0.2, 0, 1], "emissiveStrength": 3, "twoSided": 1 }));
        let want = json!({ "texture": 2, "color": [0.735357, 0.537099, 1, 0.5], "emissive": null,
            "emissiveColor": [1.453588, 0, 3], "alpha": "opaque", "cutoff": 0.5, "twoSided": true,
            "wrap": ["clamp", "repeat"], "filter": "linear", "uv": { "offset": [0, 0], "scale": [1, 1], "rotation": 0 } });
        assert_eq!(norm(&m), norm(&want));
        // node: poiLightOf(...) of these two lights with newLight()
        let fresh = new_light([0.0, 2.0, 0.0]);
        let l = poi_light_of(
            &json!({ "at": [1, 2, -3], "color": [0.5, 1, 0.1], "intensity": 10, "poi": { "radius": 7, "flicker": true } }),
            &fresh,
        );
        let want = json!({ "t": [-1, 2, -3], "color": [0.735357, 1, 0.34919], "radius": 5, "intensity": 3.183099, "flicker": true });
        assert_eq!(norm(&l), norm(&want));
        let l = poi_light_of(
            &json!({ "at": [0, 0, 0], "intensity": 3.14159, "range": 6.99999,
                "poi": { "radius": 7, "intensity": 1, "color": [1, 1, 1] } }),
            &fresh,
        );
        let want = json!({ "t": [0, 0, 0], "color": [1, 1, 1], "radius": 7, "intensity": 1, "flicker": false });
        assert_eq!(norm(&l), norm(&want));
    }

    #[test]
    fn prepare_sets_aside_and_refuses() {
        let model = GltfModel {
            name: "  Old   Mill ".into(),
            images: vec![GltfImage { name: "bad".into(), bytes: vec![1, 2, 3] }],
            ..Default::default()
        };
        let empty = PoiMesh {
            positions: vec![],
            normals: vec![],
            uvs: vec![],
            indices: vec![],
            wide: false,
            submeshes: vec![],
            bounds_min: [0.0; 3],
            bounds_max: [0.0; 3],
        };
        let baked =
            [BakedPart { name: "wheel".into(), position: [0.0; 3], mesh: empty, materials: vec![], refused: None }];
        let p = prepare_import(&model, &baked);
        assert_eq!(p.name, "Old Mill");
        assert_eq!(p.images, [None]);
        assert_eq!(p.warnings[0]["code"], "image-format");
        assert_eq!(p.refused.len(), 1);
        let mut calls = 0;
        let up = upload_import(
            &p,
            &mut |_, _| {
                calls += 1;
                Err(("nope".into(), None))
            },
            &mut |_, _| {},
        );
        assert_eq!(up, Uploaded::Ok { asset: json!({ "name": "Old Mill", "parts": [], "lights": [] }), metas: vec![] });
        assert_eq!(calls, 0);
    }
}
