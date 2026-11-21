//! `src/poi/poiRuntime.js` `poiPartModels` (its steps run to their end): a POI part's models as the renderer takes
//! them - UVs through the material's transform and turned to the renderer's v, two-sided faces doubled back on their
//! own vertices, the blended submeshes a model of their own, the part's own scale baked in (normals through its
//! inverse), a mirrored part's faces wound back. The pictures' bakes are dfo-rulesn `poi_bakes`; the looks, samplers
//! and matrices dfo-actors `poi::runtime`. Materials are the POI document's JSON.

use dfo_motor::jsmath;
use serde_json::Value;

/// `POI_TEXTURE_ARCHIVE`: the archive every POI picture is uploaded under.
pub const POI_TEXTURE_ARCHIVE: f64 = 600000.0;

fn num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// A POI part's mesh (src/poi/poiMesh.js): its arrays and its submeshes (`start`, `count` in the index list).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoiMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub submeshes: Vec<(usize, usize)>,
}

/// A submesh of a model: its texture record, its first index, its triangles.
#[derive(Clone, Debug, PartialEq)]
pub struct SubMesh {
    pub texture_archive: f64,
    pub texture_record: f64,
    pub start_index: usize,
    pub primitive_count: usize,
}

/// A model as `createMesh` takes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub sub_meshes: Vec<SubMesh>,
}

/// src/poi/gltfImport.js applyTextureTransform (KHR_texture_transform's order).
fn texture_transform(tt: &Value, u: f64, v: f64) -> [f64; 2] {
    let pair = |k: &str, d: f64| {
        let a = tt.get(k).filter(|x| !x.is_null());
        a.map_or([d, d], |a| [num(a.get(0)), num(a.get(1))])
    };
    let [sx, sy] = pair("scale", 1.0);
    let [ox, oy] = pair("offset", 0.0);
    let r = tt.get("rotation").filter(|x| !x.is_null()).map_or(0.0, |r| num(Some(r)));
    let (c, s) = (jsmath::cos(r), jsmath::sin(r));
    let (x, y) = (u * sx, v * sy);
    [c * x + s * y + ox, -s * x + c * y + oy]
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// The material's UV transform where it moves anything.
fn moving_uv(m: &Value) -> Option<&Value> {
    let uv = m.get("uv").filter(|v| truthy(Some(v)))?;
    let at = |k: &str, i: usize| num(uv.get(k).and_then(|a| a.get(i)));
    let moves = truthy(uv.get("rotation"))
        || truthy(uv.get("offset").and_then(|a| a.get(0)))
        || truthy(uv.get("offset").and_then(|a| a.get(1)))
        || at("scale", 0) != 1.0
        || at("scale", 1) != 1.0;
    moves.then_some(uv)
}

/// `poiPartModels(mesh, materials, recordOf, { scale, mirrored })`: `(opaque, translucent)`, each a model or None.
pub fn poi_part_models(
    mesh: &PoiMesh,
    materials: &[Value],
    record_of: &mut dyn FnMut(&Value) -> f64,
    scale: Option<[f64; 3]>,
    mirrored: Option<bool>,
) -> (Option<Model>, Option<Model>) {
    let mirrored = mirrored.unwrap_or_else(|| scale.is_some_and(|s| s[0] * s[1] * s[2] < 0.0));
    let (mut opaque, mut translucent) = (Vec::new(), Vec::new());
    for i in 0..mesh.submeshes.len() {
        let blend = materials.get(i).is_some_and(|m| m.get("alpha").and_then(Value::as_str) == Some("blend"));
        if blend { &mut translucent } else { &mut opaque }.push(i);
    }
    let [sx, sy, sz] = scale.unwrap_or([1.0; 3]);
    let scaled = sx != 1.0 || sy != 1.0 || sz != 1.0;
    let v_count = mesh.positions.len() / 3;
    let mut stamp = vec![-1i64; v_count * 2];
    let mut slot = vec![0u32; v_count * 2];
    let mut gen = 0i64;
    let mut build = |list: &[usize]| -> Option<Model> {
        if list.is_empty() {
            return None;
        }
        let mut md = Model::default();
        for &i in list {
            let (start_k, count) = mesh.submeshes[i];
            let m = &materials[i];
            let tt = moving_uv(m);
            let own = gen;
            gen += 1;
            let start = md.indices.len();
            let mut vert = |md: &mut Model, v: usize, flip: bool| -> u32 {
                let key = if flip { v_count + v } else { v };
                if stamp[key] == own {
                    return slot[key];
                }
                let at = (md.positions.len() / 3) as u32;
                let p = |k: usize| f64::from(mesh.positions[v * 3 + k]);
                md.positions.extend([(p(0) * sx) as f32, (p(1) * sy) as f32, (p(2) * sz) as f32]);
                let nm = |k: usize| f64::from(mesh.normals[v * 3 + k]);
                let (mut nx, mut ny, mut nz) = (nm(0), nm(1), nm(2));
                if scaled {
                    nx /= sx;
                    ny /= sy;
                    nz /= sz;
                    let l = jsmath::hypot3(nx, ny, nz);
                    if l > 0.0 {
                        nx /= l;
                        ny /= l;
                        nz /= l;
                    }
                }
                let s = if flip { -1.0 } else { 1.0 };
                md.normals.extend([(s * nx + 0.0) as f32, (s * ny + 0.0) as f32, (s * nz + 0.0) as f32]);
                let (mut u, mut w) = (f64::from(mesh.uvs[v * 2]), f64::from(mesh.uvs[v * 2 + 1]));
                if let Some(tt) = tt {
                    [u, w] = texture_transform(tt, u, w);
                }
                // glTF's v (down from the top) to the renderer's (up from row 0, the picture's bottom)
                md.uvs.extend([u as f32, (1.0 - w) as f32]);
                stamp[key] = own;
                slot[key] = at;
                at
            };
            let two = truthy(m.get("twoSided"));
            // `m.twoSided && blend`: a falsy twoSided is the value itself, and only `false` itself equals `mirrored`
            // in the JS's `back !== mirrored` - a material with no twoSided at all winds its faces the other way
            let back_first = if two {
                Some(m.get("alpha").and_then(Value::as_str) == Some("blend"))
            } else {
                m.get("twoSided").and_then(Value::as_bool)
            };
            for side in 0..if two { 2 } else { 1 } {
                let back = if side == 0 { back_first } else { back_first.map(|b| !b) };
                let flip = back == Some(true);
                for k in (start_k..start_k + count).step_by(3) {
                    let (a, b, c) =
                        (mesh.indices[k] as usize, mesh.indices[k + 1] as usize, mesh.indices[k + 2] as usize);
                    let tri = if back != Some(mirrored) { [a, c, b] } else { [a, b, c] };
                    for v in tri {
                        let at = vert(&mut md, v, flip);
                        md.indices.push(at);
                    }
                }
            }
            md.sub_meshes.push(SubMesh {
                texture_archive: POI_TEXTURE_ARCHIVE,
                texture_record: record_of(m),
                start_index: start,
                primitive_count: (md.indices.len() - start) / 3,
            });
        }
        Some(md)
    };
    let o = build(&opaque);
    let t = build(&translucent);
    (o, t)
}
