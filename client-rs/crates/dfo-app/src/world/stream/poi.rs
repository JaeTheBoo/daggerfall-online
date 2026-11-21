//! The places of interest on the streamed ground (src/scenes/poiHost.js `frame`, `stand`, `place` and `takeDown`):
//! every POI the approved feed puts on a built pixel is stood once its part meshes and pictures are held, placed on
//! the ground under it, and taken down with its pixel or when the feed drops it. The feed's law is dfo-actors'
//! `poi::feed`; the same-build and height rules are dfo-hosts' `land::poi`; the mesh is dfo-scene's `poi_mesh`.
//!
//! Departures, named: a POI stands whole once its bytes are held, stands kept to the 4 ms budget a frame between
//! POIs (the JS steps within one);
//! a part's picture is its material's baked albedo (poiRuntime.js bakeAlbedoSteps and bleedClearSteps, dfo-rulesn
//! `poi_bakes`) with its emission map (bakeEmissionSteps) as its glow, and no sampler and no blend sort; the part's
//! scale rides in its model matrix; a part casts the sun's shadow while its `shadow` holds. Its colliders
//! ([`PoiStand::colliders`]) and lights ([`PoiStand::lights`]) are the client's to file and light. The bytes come in
//! through [`PoiStand::assets`]:
//! the online driver (super::online) fetches the shas in `missing` through dfo-net's PoiBook.

use std::collections::HashMap;

use dfo_actors::poi::feed::{AssetMemory, FeedEntry, PoiFeed};
use dfo_actors::poi::runtime::{det3, material_look, TextureBook};
use dfo_hosts::land::poi::{place_parts, poi_height, same_build, scene_part, POI_RETRY_MS};
use dfo_render::{MeshData, MeshDraw, TexKey};
use dfo_scene::poi_mesh::{decode_poi_mesh, PoiMesh};
use serde_json::Value;

/// poiHost.js POI_STAND_BUDGET_MS: a frame's stands run this long, at least one.
const POI_STAND_BUDGET_MS: f64 = 4.0;
/// poiHost.js FLICKER_HZ and FLICKER_DEPTH: a light's flicker, steps a second and how far it dips.
const FLICKER_HZ: f64 = 12.0;
const FLICKER_DEPTH: f64 = 0.25;

/// A JS value's truthiness (a light's `flicker`).
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

use super::{BuiltPixel, PixelHost};
use crate::world::TextureData;

/// The POI pictures' texture archive (src/scenes/poiHost.js POI_TEXTURE_ARCHIVE's place among the made archives).
const POI_ARCHIVE: u16 = 9103;

/// One POI standing: the document it was built from and its parts' meshes, placed.
struct Stood {
    doc: Value,
    draft: bool,
    meshes: Vec<MeshData>,
    /// Each part's `collide === 'mesh'` (poiHost.js loadSteps `collide`): only those are filed in the collider.
    collide: Vec<bool>,
    /// pkg-worldhosts: its lights in the scene (poiHost.js `lightsOf` over `placeMatrix`, the pixel's corner added).
    lights: Vec<(dfo_render::PointLight, bool)>,
    // pkg-worldhosts-passes
    /// Each mesh's part casts into the sun's shadow maps (the part's `shadow`, poiHost.js drawSeen's NO_SHADOW).
    casts: Vec<bool>,
    // pkg-worldhosts-passes end
    /// The height it was placed at (NaN: no ground under it yet).
    y: f64,
}

/// The POI host on the stream.
#[derive(Default)]
pub struct PoiStand {
    /// The approved set (dfo-net `poi_feed::PoiRows`, the source's `poi_rows`), a snapshot made when it moves.
    pub feed: std::sync::Arc<PoiFeed>,
    /// The meshes and pictures held, by sha256.
    pub assets: AssetMemory,
    /// The built pixels: key to (pixel, its corner in the scene).
    pixels: HashMap<u32, ((i32, i32), [f32; 2])>,
    standing: HashMap<String, Stood>,
    /// A POI that would not stand, and when (it is tried again after POI_RETRY_MS).
    failed: HashMap<String, f64>,
    book: TextureBook,
    /// The pictures made and not yet sent.
    textures: Vec<TextureData>,
    sent: HashMap<String, TexKey>,
    /// The shas a wanted POI waits on, for the loop that asks the service.
    pub missing: Vec<String>,
    /// A POI part way through its stand: the document and the parts' meshes decoded so far (poiHost.js loadSteps).
    loading: HashMap<String, (Value, Vec<PoiMesh>)>,
}

/// poiHost.js `turn`: the frame's stand work, a step at a time while the budget lasts, at least one.
struct Turn {
    clock: std::time::Instant,
    units: usize,
}

impl Turn {
    fn new() -> Turn {
        Turn { clock: std::time::Instant::now(), units: 0 }
    }
    /// Whether the budget is spent (a step was taken and the time is up).
    fn spent(&self) -> bool {
        self.units > 0 && self.clock.elapsed().as_secs_f64() * 1000.0 >= POI_STAND_BUDGET_MS
    }
    /// poiHost.js `turn`: one more step, when the budget lasts.
    fn take(&mut self) -> bool {
        if self.spent() {
            return false;
        }
        self.units += 1;
        true
    }
}

impl PixelHost for PoiStand {
    fn built(&mut self, b: &BuiltPixel) {
        let (x, y) = dfo_travel::world::world_pixel_of_key(b.key as i64);
        self.pixels.insert(b.key, ((x as i32, y as i32), b.corner));
    }
    fn unbuilt(&mut self, key: u32) {
        self.pixels.remove(&key);
    }
}

impl PoiStand {
    /// A new place: the feed and its bytes outlive it; only what stood on its pixels goes.
    pub fn new_place(&mut self) {
        let (feed, assets) = (std::mem::take(&mut self.feed), std::mem::take(&mut self.assets));
        *self = PoiStand { feed, assets, ..PoiStand::default() };
    }

    /// `frame`: the POIs on the built pixels stood, placed and the rest taken down. `ground` is the drawn ground's
    /// height at scene (x, z); `now` the wall clock (ms). Whether anything drawn changed.
    pub fn frame(&mut self, ground: &dyn Fn(f64, f64) -> Option<f64>, now: f64) -> bool {
        let mut want: HashMap<String, (FeedEntry, [f32; 2])> = HashMap::new();
        for &((px, py), corner) in self.pixels.values() {
            for e in self.feed.at_pixel(px as f64, py as f64) {
                want.insert(e.id.clone(), (e.clone(), corner));
            }
        }
        let before = self.standing.len();
        // A draft and its live revision are two stands; a new document of another build stands again.
        self.standing.retain(|id, s| {
            want.get(id).is_some_and(|(e, _)| e.draft == s.draft && (e.doc == s.doc || same_build(&s.doc, &e.doc)))
        });
        let mut changed = before != self.standing.len();
        self.missing.clear();
        self.loading.retain(|id, (doc, _)| want.get(id).is_some_and(|(e, _)| e.doc == *doc));
        // poiHost.js stepWork: the stand work is steps (a part's mesh decoded, the models made), POI_STAND_BUDGET_MS
        // of them a frame and at least one; a stand cut off keeps its decoded parts for the next frame.
        // shortcut: a part's picture bakes in one step, not in the bake's slices; upgrade if a big texture stalls.
        let mut turn = Turn::new();
        for (id, (e, corner)) in want {
            if turn.spent() {
                break;
            }
            if self.failed.get(&id).is_some_and(|&t| now - t < POI_RETRY_MS) {
                continue;
            }
            let t = [corner[0] as f64, 0.0, corner[1] as f64];
            let place = e.doc.get("place").cloned().unwrap_or(Value::Null);
            let at = |k: &str| place.get(k).and_then(Value::as_f64).unwrap_or(0.0);
            let g = ground(t[0] + at("x"), t[2] + at("z")).unwrap_or(f64::NAN);
            let y = poi_height(&place, g, t);
            if let Some(s) = self.standing.get_mut(&id) {
                let moved = !(y - s.y).abs().le(&dfo_hosts::land::poi::POI_Y_EPS);
                if s.doc == e.doc && !moved {
                    continue;
                }
                s.doc = e.doc.clone();
            }
            if !y.is_finite() {
                continue;
            }
            match self.stand(&id, &e, t, y, &mut turn) {
                Ok(Some((meshes, casts))) => {
                    self.failed.remove(&id);
                    let pl = dfo_actors::poi::runtime::place_matrix(&place, y);
                    let lights = dfo_actors::poi::runtime::lights_of(&e.doc, &pl)
                        .iter()
                        .map(|l| dfo_render::PointLight {
                            pos: [(l.at[0] + t[0]) as f32, (l.at[1] + t[1]) as f32, (l.at[2] + t[2]) as f32],
                            range: l.range as f32,
                            color: [0, 1, 2].map(|k| l.color.get(k).copied().unwrap_or(0.0) as f32),
                        })
                        .zip(dfo_actors::poi::runtime::lights_of(&e.doc, &pl).iter().map(|l| js_truthy(&l.flicker)))
                        .collect();
                    let collide = parts_of(&e.doc)
                        .iter()
                        .map(|p| p.get("collide").and_then(Value::as_str) == Some("mesh"))
                        .collect();
                    self.standing.insert(id, Stood { doc: e.doc, draft: e.draft, meshes, casts, lights, collide, y });
                    changed = true;
                }
                Ok(None) => {}
                Err(why) => {
                    eprintln!("dfo-app: POI {id} r{} would not stand ({why})", e.rev);
                    self.failed.insert(id, now);
                }
            }
        }
        changed
    }

    /// Each POI standing now with its meshes (the POI editor's pick, poiHost.js pick).
    pub fn stood(&self) -> impl Iterator<Item = (&str, &Value, &[MeshData])> {
        self.standing.iter().map(|(id, s)| (id.as_str(), &s.doc, s.meshes.as_slice()))
    }

    /// The POIs' meshes standing now.
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.standing.values().flat_map(|s| &s.meshes)
    }

    /// pkg-worldhosts: every standing POI's lights at wall clock `now` (ms), a flickering one's range stepped
    /// (poiHost.js `lights`: FLICKER_HZ steps a second, each a hash of the light and the step, down to FLICKER_DEPTH).
    pub fn lights(&self, now: f64) -> Vec<dfo_render::PointLight> {
        let tick = (now / (1000.0 / FLICKER_HZ)).floor() as i64 as i32;
        let mut out = Vec::new();
        for s in self.standing.values() {
            for (i, (l, flicker)) in s.lights.iter().enumerate() {
                let f = if *flicker {
                    let h =
                        (tick.wrapping_add((i as i32).wrapping_mul(7919))).wrapping_mul(2_654_435_761u32 as i32) as u32;
                    1.0 - FLICKER_DEPTH * f64::from(h % 1000) / 1000.0
                } else {
                    1.0
                };
                out.push(dfo_render::PointLight { range: (f64::from(l.range) * f) as f32, ..*l });
            }
        }
        out
    }

    /// pkg-worldhosts: each standing POI's parts for the motor's collider, by the POI's id (poiHost.js `fileColliders`).
    /// Each part comes with whether it collides.
    pub fn colliders(&self) -> impl Iterator<Item = (&String, &[MeshData], &[bool])> {
        self.standing.iter().map(|(id, s)| (id, s.meshes.as_slice(), s.collide.as_slice()))
    }

    // pkg-worldhosts-passes
    /// The POIs' meshes standing now with whether each casts a shadow, in [`Self::meshes`]' order (dfo-render
    /// `Renderer::set_no_cast` takes the ones that do not).
    pub fn meshes_casting(&self) -> impl Iterator<Item = (&MeshData, bool)> {
        self.standing.values().flat_map(|s| s.meshes.iter().zip(s.casts.iter().copied()))
    }
    // pkg-worldhosts-passes end

    /// The pictures made since the last call.
    pub fn textures(&mut self) -> Vec<TextureData> {
        std::mem::take(&mut self.textures)
    }

    /// One POI's parts placed at height `y` in the pixel whose translation is `t`; None while a byte is not held or
    /// the frame's budget ran out (poiHost.js loadSteps: a part's mesh decoded a step, the models a step).
    fn stand(
        &mut self,
        id: &str,
        e: &FeedEntry,
        t: [f64; 3],
        y: f64,
        turn: &mut Turn,
    ) -> Result<Option<Parts>, String> {
        let parts = parts_of(&e.doc);
        let missing: Vec<String> = parts
            .iter()
            .map(|p| p.get("mesh").and_then(Value::as_str).unwrap_or_default())
            .filter(|sha| self.assets.get(sha).is_none())
            .map(str::to_string)
            .collect();
        if !missing.is_empty() {
            self.missing.extend(missing);
            return Ok(None);
        }
        let (_, meshes) = self.loading.entry(id.to_string()).or_insert_with(|| (e.doc.clone(), Vec::new()));
        while meshes.len() < parts.len() {
            if !turn.take() {
                return Ok(None);
            }
            let p = &parts[meshes.len()];
            let bytes = self.assets.get(p.get("mesh").and_then(Value::as_str).unwrap_or_default()).unwrap_or_default();
            match decode_poi_mesh(bytes) {
                Ok(m) => meshes.push(m),
                Err(w) => {
                    self.loading.remove(id);
                    return Err(format!("part {}: {w}", p["key"]));
                }
            }
        }
        if !turn.take() {
            return Ok(None);
        }
        let Some((_, meshes)) = self.loading.remove(id) else { return Ok(None) };
        // The looks first: a picture not held keeps the decoded parts for when it is.
        let mut looks = Vec::with_capacity(parts.len());
        for p in parts {
            let materials = p.get("materials").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
            let mut keys = Vec::new();
            for m in materials {
                let Some(k) = self.look(m) else {
                    self.loading.insert(id.to_string(), (e.doc.clone(), meshes));
                    return Ok(None);
                };
                keys.push((k, m.get("twoSided").and_then(Value::as_bool).unwrap_or(false)));
            }
            looks.push(keys);
        }
        let bounds: Vec<_> =
            meshes.iter().map(|m| (m.bounds_min.map(|v| v as f64), m.bounds_max.map(|v| v as f64))).collect();
        let placed = place_parts(&e.doc, y, &bounds);
        let mut out = Vec::new();
        // pkg-worldhosts-passes: each part's `shadow` (absent or false: none, poiHost.js `p.shadow ? undefined : NO_SHADOW`)
        let casts = parts.iter().map(|p| p.get("shadow").and_then(Value::as_bool).unwrap_or(false)).collect();
        // pkg-worldhosts-passes end
        for ((mesh, keys), at) in meshes.iter().zip(&looks).zip(&placed) {
            let (model, _) = scene_part(at, t);
            out.push(part_mesh(mesh, keys, model, det3(&at.local) < 0.0));
        }
        Ok(Some((out, casts)))
    }

    /// A material's picture's key, made once a look (its colour over its texture); None while the texture is not held.
    fn look(&mut self, m: &Value) -> Option<TexKey> {
        let look = material_look(m);
        if let Some(&k) = self.sent.get(&look) {
            return Some(k);
        }
        let image = match m.get("texture").and_then(Value::as_str) {
            Some(sha) => {
                let Some(bytes) = self.assets.get(sha) else {
                    self.missing.push(sha.to_string());
                    return None;
                };
                match crate::panels::decode_png_bytes(bytes) {
                    Ok(i) => (i.width, i.height, i.rgba),
                    Err(e) => {
                        eprintln!("dfo-app: a POI picture {sha} did not decode ({e}); it is drawn white");
                        (1, 1, vec![255; 4])
                    }
                }
            }
            None => (1, 1, vec![255; 4]),
        };
        let key = TexKey::new(POI_ARCHIVE, self.book.record_of(&look) as u16, 0);
        // pkg-worldhosts-passes: the emission map (poiRuntime.js bakeEmissionSteps) as the picture's glow
        let glow_image = match m.get("emissive").and_then(Value::as_str) {
            Some(sha) => {
                let Some(bytes) = self.assets.get(sha) else {
                    self.missing.push(sha.to_string());
                    return None;
                };
                crate::panels::decode_png_bytes(bytes).ok().map(|i| (i.width, i.height, i.rgba))
            }
            None => None,
        };
        let glow = emission(glow_image, (image.0, image.1), m);
        let (w, h) = (image.0 as usize, image.1 as usize);
        let mut td = TextureData::plain(key, image.0, image.1, albedo(image.2, w, h, m));
        td.glow = glow;
        self.textures.push(td);
        // pkg-worldhosts-passes end
        self.sent.insert(look, key);
        Some(key)
    }
}

// pkg-worldhosts-passes
/// A POI's part meshes and whether each casts a shadow.
type Parts = (Vec<MeshData>, Vec<bool>);

/// bakeEmissionSteps (dfo-rulesn poi_bakes::bake_emission): the emissive picture (`glow`, decoded) times the emissive
/// colour at the albedo's size, its rows turned back to the decoded order the albedo keeps. None for a material that
/// emits nothing, or for an emissive picture whose size is not the albedo's (the glow layer shares its texture's).
fn emission(glow: Option<(u32, u32, Vec<u8>)>, size: (u32, u32), m: &Value) -> Option<Vec<u8>> {
    use dfo_rulesn::poi_bakes::{bake_emission, Picture, PoiMaterial};
    let list = |k: &str| {
        m.get(k).and_then(Value::as_array).map(|a| a.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect())
    };
    let mat = PoiMaterial {
        emissive: m.get("emissive").and_then(Value::as_str).is_some(),
        emissive_color: list("emissiveColor"),
        ..Default::default()
    };
    if glow.as_ref().is_some_and(|g| (g.0, g.1) != size) {
        eprintln!("dfo-app: a POI's emissive picture is not its texture's size; it is drawn without its glow");
        return None;
    }
    let pic = glow.map(|(w, h, data)| Picture { width: w as usize, height: h as usize, data });
    let (bw, bh, c) = bake_emission(pic.as_ref(), &mat, (size.0 as usize, size.1 as usize))?;
    let row = bw * 4;
    Some((0..bh).rev().flat_map(|y| c[y * row..(y + 1) * row].iter().copied()).collect())
}
// pkg-worldhosts-passes end

/// A document's parts.
fn parts_of(doc: &Value) -> &[Value] {
    doc.get("parts").and_then(Value::as_array).map_or(&[][..], Vec::as_slice)
}

/// The material as dfo-rulesn's bakes read it (poiRuntime.js: `color`, `alpha`, `cutoff`, `emissive`,
/// `emissiveColor`).
fn poi_material(m: &Value) -> dfo_rulesn::poi_bakes::PoiMaterial {
    let list = |k: &str| {
        m.get(k).and_then(Value::as_array).map(|a| a.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect())
    };
    dfo_rulesn::poi_bakes::PoiMaterial {
        color: list("color"),
        alpha: m.get("alpha").and_then(Value::as_str).map(str::to_string),
        cutoff: m.get("cutoff").and_then(Value::as_f64),
        emissive: m.get("emissive").is_some_and(|e| !e.is_null()),
        emissive_color: list("emissiveColor"),
    }
}

/// pkg-worldhosts: src/poi/poiRuntime.js bakeAlbedoSteps (and bleedClearSteps) run whole (dfo-rulesn `poi_bakes`),
/// its color32 rows (row 0 the bottom) turned back to the decoded order the part's UVs read.
fn albedo(rgba: Vec<u8>, w: usize, h: usize, m: &Value) -> Vec<u8> {
    let pic = dfo_rulesn::poi_bakes::Picture { width: w, height: h, data: rgba };
    let Some((w, h, out)) = dfo_rulesn::poi_bakes::bake_albedo(Some(&pic), &poi_material(m)) else { return pic.data };
    out.chunks_exact(w * 4).rev().take(h).flatten().copied().collect()
}

/// A part's mesh in the scene: one draw a submesh in its material's picture, a two-sided one's back faces added, the
/// winding turned when its matrix mirrors.
fn part_mesh(m: &PoiMesh, keys: &[(TexKey, bool)], model: [f32; 16], mirrored: bool) -> MeshData {
    let mut indices = Vec::with_capacity(m.indices.len());
    let mut draws = Vec::new();
    for (&(start, count), &(texture, two)) in m.submeshes.iter().zip(keys) {
        let first = indices.len() as u32;
        let run = &m.indices[start as usize..(start + count) as usize];
        for tri in run.chunks_exact(3) {
            let (a, b, c) = (tri[0], tri[1], tri[2]);
            indices.extend(if mirrored { [a, c, b] } else { [a, b, c] });
            if two {
                indices.extend(if mirrored { [a, b, c] } else { [a, c, b] });
            }
        }
        draws.push(MeshDraw { first_index: first, index_count: indices.len() as u32 - first, texture });
    }
    MeshData { positions: m.positions.clone(), normals: m.normals.clone(), uvs: m.uvs.clone(), indices, draws, model }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::world_pixel_key;
    use dfo_scene::poi_mesh::encode_poi_mesh;
    use serde_json::json;

    const MESH_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// One triangle, a metre high.
    fn tri() -> Vec<u8> {
        let m = PoiMesh {
            positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            normals: vec![0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0],
            uvs: vec![0.0; 6],
            indices: vec![0, 1, 2],
            wide: false,
            submeshes: vec![(0, 3)],
            bounds_min: [0.0; 3],
            bounds_max: [1.0, 1.0, 0.0],
        };
        encode_poi_mesh(&m).unwrap()
    }

    fn feed_at(px: i32, py: i32, color: f64) -> PoiFeed {
        let mut material = dfo_actors::poi::law::default_material();
        material["color"] = json!([color, 1.0, 1.0, 1.0]);
        let doc = json!({
            "v": 1, "id": "poi-0123456789ab", "name": "A cairn",
            "place": { "px": px, "py": py, "x": 100.0, "z": 200.0, "y": 0.5, "ground": "snap",
                       "r": [0.0, 0.0, 0.0, 1.0], "s": 1.0 },
            "parts": [{ "key": "stone", "mesh": MESH_SHA, "collide": "none", "shadow": false,
                        "materials": [material],
                        "t": [0.0, 0.0, 0.0], "r": [0.0, 0.0, 0.0, 1.0], "s": [1.0, 1.0, 1.0] }],
        });
        let problems = dfo_actors::poi::law::poi_doc_problems(&doc, false);
        assert!(
            problems.is_empty(),
            "{:?}",
            problems.iter().map(dfo_actors::poi::law::problem_line).collect::<Vec<_>>()
        );
        let mut f = PoiFeed::new();
        assert!(f.take(&json!({ "v": 3, "pois": [{ "id": "poi-0123456789ab", "rev": 1, "doc": doc }] }), None));
        f
    }

    #[test]
    fn a_poi_stands_on_its_built_pixel_past_the_bay_on_the_ground_and_leaves_with_it() {
        // TAMRIEL-WIDE: a pixel past the Bay's west edge.
        let (px, py) = (-40, 260);
        let mut h = PoiStand { feed: std::sync::Arc::new(feed_at(px, py, 0.5)), ..PoiStand::default() };
        let corner = [-819.2, 409.6];
        let key = world_pixel_key(px, py);
        h.built(&BuiltPixel { key, corner, pit: None });
        let flat = |_: f64, _: f64| Some(12.0);
        assert!(!h.frame(&flat, 0.0), "nothing stands before its mesh is held");
        assert_eq!(h.missing, [MESH_SHA]);
        h.assets.remember(MESH_SHA, tri());
        assert!(h.frame(&flat, 0.0));
        let m: Vec<_> = h.meshes().collect();
        assert_eq!(m.len(), 1);
        // pkg-worldhosts-passes: the part's `shadow: false` rides beside its mesh
        assert_eq!(h.meshes_casting().map(|(_, c)| c).collect::<Vec<_>>(), [false]);
        // pkg-worldhosts-passes end
        // snap: the ground (12) plus its place's y (0.5), at its pixel's corner plus its place.
        assert_eq!([m[0].model[12], m[0].model[13], m[0].model[14]], [-719.2, 12.5, 609.6]);
        let tex = h.textures();
        assert_eq!(tex.len(), 1);
        assert_eq!(tex[0].rgba, [128, 255, 255, 255], "the material's colour over white");
        assert!(!h.frame(&flat, 0.0), "a frame with nothing new changes nothing");
        // the ground moves under it: placed again
        assert!(h.frame(&|_, _| Some(20.0), 0.0));
        assert_eq!(h.meshes().next().unwrap().model[13], 20.5);
        h.unbuilt(key);
        assert!(h.frame(&flat, 0.0));
        assert_eq!(h.meshes().count(), 0);
    }

    #[test]
    fn a_pixel_not_built_stands_nothing_and_a_new_look_rebuilds() {
        let mut h = PoiStand { feed: std::sync::Arc::new(feed_at(500, 200, 1.0)), ..PoiStand::default() };
        h.assets.remember(MESH_SHA, tri());
        h.built(&BuiltPixel { key: world_pixel_key(501, 200), corner: [0.0; 2], pit: None });
        assert!(!h.frame(&|_, _| Some(0.0), 0.0));
        assert_eq!(h.meshes().count(), 0);
        h.built(&BuiltPixel { key: world_pixel_key(500, 200), corner: [0.0; 2], pit: None });
        assert!(h.frame(&|_, _| Some(0.0), 0.0));
        h.feed = std::sync::Arc::new(feed_at(500, 200, 0.0));
        assert!(h.frame(&|_, _| Some(0.0), 0.0), "the same build in a new colour stands again");
        assert_eq!(h.textures().len(), 2);
    }

    // pkg-worldhosts-passes
    #[test]
    fn an_emissive_colour_bakes_a_glow_and_a_plain_material_none() {
        let m = serde_json::json!({ "emissiveColor": [1.0, 0.5, 0.0] });
        let g = emission(None, (1, 1), &m).expect("a colour alone glows");
        assert_eq!(&g[..3], &[255, 128, 0]);
        assert!(emission(None, (1, 1), &serde_json::json!({})).is_none());
        assert!(emission(Some((2, 2, vec![255; 16])), (1, 1), &m).is_none(), "a size not the texture's");
    }
    // pkg-worldhosts-passes end
}
