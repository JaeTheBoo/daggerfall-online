//! Come Sail Away's boats read back (src/systems/comeSailAway/comeSailAwayModels.js): a mesh out of the extractor's
//! `meshes.json` + `meshes.bin`, Unity's bind poses as column-major matrices, DFU's RuntimeMaterials and
//! ApplyGameTextures slots, and the model one renderer draws. Fetching the files and building the port's own ships
//! over hulls 1, 2 and 4 (galleonPrefab and its kin) are the loader's, not here.

use serde_json::Value;

/// One mesh decoded to the port's model shape: 32-bit indices with each sub-mesh's base vertex folded in.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshGeometry {
    pub vertex_count: usize,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    /// `(start_index, primitive_count)` a sub-mesh.
    pub sub_meshes: Vec<(u32, u32)>,
    /// A skinned mesh's one bone a vertex.
    pub blend_indices: Option<Vec<u16>>,
    pub bind_poses: Option<Vec<[f32; 16]>>,
}

/// matrixFromUnityRows: Unity's Matrix4x4 as serialized (e00 e01 ... e33, row by row) as a column-major array.
pub fn matrix_from_unity_rows(m: &[f64]) -> [f32; 16] {
    let mut out = [0f32; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[c * 4 + r] = m[r * 4 + c] as f32;
        }
    }
    out
}

fn le_f32s(bin: &[u8], offset: usize, count: usize) -> Vec<f32> {
    bin[offset..offset + count * 4].chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()
}

fn le_u16s(bin: &[u8], offset: usize, count: usize) -> Vec<u16> {
    bin[offset..offset + count * 2].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
}

fn us(v: &Value) -> usize {
    v.as_u64().unwrap_or(0) as usize
}

/// decodeMeshGeometry: one mesh out of meshes.bin by its meshes.json record. A four-wide normal keeps its first three;
/// a missing normal or uv channel is zeros.
pub fn decode_mesh_geometry(entry: &Value, bin: &[u8]) -> MeshGeometry {
    let n = us(&entry["vertexCount"]);
    let attrs = &entry["attributes"];
    let positions = le_f32s(bin, us(&attrs["position"]["offset"]), n * 3);
    let normals = match attrs.get("normal").filter(|v| !v.is_null()) {
        Some(a) => {
            let nd = a["dim"].as_u64().unwrap_or(3) as usize;
            let raw = le_f32s(bin, us(&a["offset"]), n * nd);
            (0..n).flat_map(|v| (0..3).map(move |d| (v, d))).map(|(v, d)| raw[v * nd + d]).collect()
        }
        None => vec![0f32; n * 3],
    };
    let uvs = match attrs.get("uv0").filter(|v| !v.is_null()) {
        Some(a) => le_f32s(bin, us(&a["offset"]), n * 2),
        None => vec![0f32; n * 2],
    };
    let ix = &entry["indices"];
    let (off, count) = (us(&ix["offset"]), us(&ix["count"]));
    let raw: Vec<u32> = if ix["type"] == "u32" {
        bin[off..off + count * 4].chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()
    } else {
        le_u16s(bin, off, count).into_iter().map(u32::from).collect()
    };
    let mut indices = vec![0u32; count];
    let mut sub_meshes = Vec::new();
    for s in entry["submeshes"].as_array().into_iter().flatten() {
        let (start, cnt, base) = (us(&s["start"]), us(&s["count"]), s["baseVertex"].as_u64().unwrap_or(0) as u32);
        for i in start..start + cnt {
            indices[i] = raw[i] + base;
        }
        sub_meshes.push((start as u32, (cnt / 3) as u32));
    }
    let blend_indices = attrs.get("blendIndices").filter(|v| !v.is_null()).map(|bi| le_u16s(bin, us(&bi["offset"]), n));
    let bind_poses = entry.get("bindPoses").and_then(|b| b.as_array()).map(|ms| {
        ms.iter()
            .map(|m| {
                matrix_from_unity_rows(&m.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>())
            })
            .collect()
    });
    MeshGeometry { vertex_count: n, positions, normals, uvs, indices, sub_meshes, blend_indices, bind_poses }
}

/// A renderer's material slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    /// An empty slot.
    Empty,
    /// The bundle's own material, by name (never drawn by the port).
    Bundle(String),
    /// MaterialReader.GetMaterial(archive, record), opaque.
    Df { archive: i64, record: i64 },
}

/// bundleSlots: the renderer's slots as the bundle left them.
pub fn bundle_slots(renderer: &Value) -> Vec<Slot> {
    renderer["m_Materials"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| match m.get("material").and_then(|x| x.as_str()) {
            Some(name) if !name.is_empty() => Slot::Bundle(name.to_string()),
            _ => Slot::Empty,
        })
        .collect()
}

/// applyRuntimeMaterials on one node (`{ components: [...] }`): every RuntimeMaterials the node carries, in its
/// order, each entry into its slot of `slots` (the renderer's, bundle_slots' when the caller has none yet). One
/// component with an entry out of range writes none of its entries; every component is marked applied, and one
/// already applied is skipped. Answers how many slots were written; `None` slots when the node has no MeshRenderer.
pub fn apply_runtime_materials(node: &mut Value, slots: Option<Vec<Slot>>) -> (usize, Option<Vec<Slot>>) {
    let Some(comps) = node["components"].as_array_mut() else { return (0, slots) };
    let Some(renderer) = comps.iter().find(|c| c["type"] == "MeshRenderer") else { return (0, slots) };
    let mut slots = slots.unwrap_or_else(|| bundle_slots(renderer));
    let mut written = 0;
    for c in comps.iter_mut() {
        if c["type"] != "MonoBehaviour" || c["m_Script"]["script"] != "RuntimeMaterials" {
            continue;
        }
        let entries = c["Materials"].as_array().cloned().unwrap_or_default();
        let applied = c.get("hasAppliedMaterials").is_some_and(|v| v.as_f64().is_some_and(|x| x != 0.0) || v == true);
        if entries.is_empty() || applied {
            continue;
        }
        let mut materials = slots.clone();
        let mut n = 0;
        let mut in_range = true;
        for m in &entries {
            let idx = m["Index"].as_f64().unwrap_or(f64::NAN);
            if !(idx >= 0.0 && idx < materials.len() as f64) {
                in_range = false;
                break;
            }
            materials[idx as usize] =
                Slot::Df { archive: m["Archive"].as_i64().unwrap_or(0), record: m["Record"].as_i64().unwrap_or(0) };
            n += 1;
        }
        if in_range {
            slots = materials;
            written += n;
        }
        c["hasAppliedMaterials"] = Value::from(1);
    }
    (written, Some(slots))
}

/// gameTextureFromName: ApplyGameTextures' `AAA_RRR` - the archive before the first '_', the record after it, each
/// Convert.ToInt32 (leading or trailing white space allowed, anything else none).
pub fn game_texture_from_name(name: &str) -> Option<Slot> {
    let i = name.find('_')?;
    let to_int = |s: &str| -> Option<i64> {
        let t = s.trim();
        let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        // Number.parseInt reads the digits as a double
        let v: f64 = t.parse().ok()?;
        Some(v as i64)
    };
    Some(Slot::Df { archive: to_int(&name[..i])?, record: to_int(&name[i + 1..])? })
}

/// One sub-mesh the renderer draws: its picture and its range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawnSub {
    pub archive: i64,
    pub record: i64,
    pub start_index: u32,
    pub primitive_count: u32,
}

/// rendererModel: the sub-meshes one renderer draws - each Daggerfall slot's texture on the sub-mesh Unity draws it
/// on (an extra slot draws the last sub-mesh again); a slot the port does not draw leaves its sub-mesh out. None
/// when nothing is drawn.
pub fn renderer_model(g: &MeshGeometry, slots: &[Slot]) -> Option<Vec<DrawnSub>> {
    if slots.is_empty() || g.sub_meshes.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for (k, s) in slots.iter().enumerate() {
        let Slot::Df { archive, record } = *s else { continue };
        let (start_index, primitive_count) = g.sub_meshes[k.min(g.sub_meshes.len() - 1)];
        if primitive_count == 0 {
            continue;
        }
        out.push(DrawnSub { archive, record, start_index, primitive_count });
    }
    (!out.is_empty()).then_some(out)
}

/// rendererModelKey: a renderer's drawn model's cache key, its mesh and its slots' textures.
pub fn renderer_model_key(mesh_key: &str, slots: &[Slot]) -> String {
    let parts: Vec<String> = slots
        .iter()
        .map(|s| match s {
            Slot::Df { archive, record } => format!("{archive}_{record}"),
            _ => "-".to_string(),
        })
        .collect();
    format!("csa:{mesh_key}|{}", parts.join(","))
}
