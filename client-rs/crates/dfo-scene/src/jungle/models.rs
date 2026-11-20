//! The jungle's trees, read (`src/world/jungle/jungleModels.js`): the owner's OBJ and MTL files under
//! `src/assets/jungle/source/` read into Low Poly Trees' shape - one vertex run of f32 x 8 a vertex (position, normal,
//! uv), one run of u16 indices, each tree mirrored in x (the OBJ is right-handed, the port's meshes are Unity's) and
//! moved so its root is the origin - and each tree measured off the texels its picture draws.

use crate::makers::js::hypot;

/// The archive a jungle tree is a flat of: the rainforest's nature archive.
pub const JUNGLE_ARCHIVE: u32 = 500;

/// One of the five trees: its key in the code, its OBJ's name, the rainforest Tree record it is a flat of.
#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub key: &'static str,
    pub file: &'static str,
    pub record: u32,
}

/// The five trees, in the order the layout numbers them.
pub const JUNGLE_SPECIES: [Species; 5] = [
    Species { key: "banyan", file: "jungle_tree", record: 12 },
    Species { key: "kapok", file: "jungle_tree2", record: 13 },
    Species { key: "fig", file: "jungle_tree3", record: 14 },
    Species { key: "flame", file: "jungle_tree4", record: 15 },
    Species { key: "mahogany", file: "jungle_tree5", record: 16 },
];

/// A species' OBJ and MTL names, relative to src/assets/jungle/source/.
pub fn jungle_files(s: &Species) -> (String, String) {
    (format!("{}.obj", s.file), format!("{}.mtl", s.file))
}

/// The record a jungle tree's far picture goes up under.
pub fn jungle_record(s: &Species) -> String {
    format!("jungle-{}", s.key)
}

/// How high above the lowest vertex the root is read (m).
pub const JUNGLE_ROOT_BAND: f64 = 2.5;
/// The height (m) below which a tree's drawn parts are its foot.
pub const FOOT_TOP: f64 = 3.0;
/// Where a crown begins at the foot's top, the band (m) above it the trunk is read in.
pub const TRUNK_BAND: f64 = 3.0;
/// The quantile of the drawn radii under the crown read as the trunk's girth, and its bounds (m).
pub const TRUNK_QUANTILE: f64 = 0.3;
pub const TRUNK_MIN: f64 = 0.35;
pub const TRUNK_MAX: f64 = 1.6;
/// A crown's cover radius as a share of its reach.
pub const JUNGLE_CROWN_COVER: f64 = 0.7;

/// A tree as it stands, measured (metres at the owner's size).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measures {
    pub foot: f64,
    pub crown: f64,
    pub crown_from: f64,
    pub trunk: f64,
    pub height: f64,
}

/// Each tree as measured off the owner's files (measureTree at 0.1 m), JUNGLE_SPECIES's order.
pub const JUNGLE_MEASURES: [Measures; 5] = [
    Measures { foot: 8.3, crown: 8.73, crown_from: 3.0, trunk: 1.44, height: 22.54 },
    Measures { foot: 8.53, crown: 9.63, crown_from: 9.0, trunk: 0.99, height: 21.41 },
    Measures { foot: 7.58, crown: 9.42, crown_from: 8.0, trunk: 1.1, height: 22.53 },
    Measures { foot: 5.6, crown: 7.8, crown_from: 3.0, trunk: 0.43, height: 16.23 },
    Measures { foot: 6.37, crown: 9.48, crown_from: 8.0, trunk: 1.33, height: 22.54 },
];

/// One OBJ face: its corners `[v, vt, vn]` (0-based, -1 where a corner names none) and its material.
#[derive(Clone, Debug)]
pub struct Face {
    pub corners: Vec<[i64; 3]>,
    pub material: Option<String>,
}

/// An OBJ, read: positions, uvs and normals as written, faces whole.
#[derive(Clone, Debug, Default)]
pub struct Obj {
    pub positions: Vec<f64>,
    pub uvs: Vec<f64>,
    pub normals: Vec<f64>,
    pub faces: Vec<Face>,
    pub mtllib: Option<String>,
}

/// JS's unary `+` on a word: a decimal number, else NaN.
fn num(s: Option<&str>) -> f64 {
    s.map_or(f64::NAN, |s| s.parse().unwrap_or(f64::NAN))
}

/// `Number.parseInt(s, 10)`: the leading integer, or None.
fn parse_int(s: &str) -> Option<i64> {
    let s = s.trim_start();
    let (neg, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let end = digits.bytes().take_while(u8::is_ascii_digit).count();
    let n: i64 = digits[..end].parse().ok()?;
    Some(if neg { -n } else { n })
}

/// A corner's reference made 0-based, a negative one counted back from `count`; -1 where none.
fn reference(s: Option<&str>, count: usize) -> i64 {
    // shortcut: a word that is no integer reads as no reference (the JS reads NaN), fine for Blender's exports
    match s.filter(|s| !s.is_empty()).and_then(parse_int) {
        Some(n) if n < 0 => count as i64 + n,
        Some(n) => n - 1,
        None => -1,
    }
}

/// An OBJ's text, read (parseObj).
pub fn parse_obj(text: &str) -> Obj {
    let mut o = Obj::default();
    let mut material: Option<String> = None;
    for raw in text.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let p: Vec<&str> = line.split_whitespace().collect();
        match p[0] {
            "v" => o.positions.extend([num(p.get(1).copied()), num(p.get(2).copied()), num(p.get(3).copied())]),
            "vt" => o.uvs.extend([num(p.get(1).copied()), p.get(2).map_or(0.0, |s| num(Some(s)))]),
            "vn" => o.normals.extend([num(p.get(1).copied()), num(p.get(2).copied()), num(p.get(3).copied())]),
            "usemtl" => material = p.get(1).map(|s| s.to_string()),
            "mtllib" => o.mtllib = p.get(1).map(|s| s.to_string()),
            "f" => {
                let corners: Vec<[i64; 3]> = p[1..]
                    .iter()
                    .map(|c| {
                        let mut w = c.split('/');
                        let (v, vt, vn) = (w.next(), w.next(), w.next());
                        [
                            reference(v, o.positions.len() / 3),
                            reference(vt, o.uvs.len() / 2),
                            reference(vn, o.normals.len() / 3),
                        ]
                    })
                    .collect();
                if corners.len() >= 3 {
                    o.faces.push(Face { corners, material: material.clone() });
                }
            }
            _ => {}
        }
    }
    o
}

/// A material's diffuse and alpha pictures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Material {
    pub map_kd: Option<String>,
    pub map_d: Option<String>,
}

/// A map statement's file: what follows its options, spaces and all.
fn map_name(words: &[&str]) -> Option<String> {
    let opt_arg = |w: &str| {
        w == "on"
            || w == "off"
            || (!w.is_empty() && w.strip_prefix('-').unwrap_or(w).chars().all(|c| c.is_ascii_digit() || c == '.'))
                && !w.strip_prefix('-').unwrap_or(w).is_empty()
    };
    let mut i = 0;
    while i < words.len() && words[i].starts_with('-') {
        i += 1;
        while i < words.len() && opt_arg(words[i]) {
            i += 1;
        }
    }
    (i < words.len()).then(|| words[i..].join(" "))
}

/// An MTL's text, read (parseMtl): each material by name, in the file's order.
pub fn parse_mtl(text: &str) -> Vec<(String, Material)> {
    let mut out: Vec<(String, Material)> = Vec::new();
    let mut cur: Option<usize> = None;
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw).trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let (k, rest) = (words[0], &words[1..]);
        if k == "newmtl" {
            let name = rest.join(" ");
            // a Map's set: a name named again keeps its first place, takes the new material
            if let Some(i) = out.iter().position(|(n, _)| *n == name) {
                out[i].1 = Material::default();
                cur = Some(i);
            } else {
                out.push((name, Material::default()));
                cur = Some(out.len() - 1);
            }
        } else if let Some(i) = cur {
            if k == "map_Kd" {
                out[i].1.map_kd = map_name(rest);
            } else if k == "map_d" {
                out[i].1.map_d = map_name(rest);
            }
        }
    }
    out
}

/// A run of an OBJ mesh's indices drawn with one material.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub {
    pub material: Option<String>,
    pub at: usize,
    pub count: usize,
}

/// An OBJ's mesh in the port's frame: f32 x 8 a vertex ([x, y, z, nx, ny, nz, u, v]), u16 indices, its faces by
/// material, its box.
#[derive(Clone, Debug)]
pub struct ObjMesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
    pub subs: Vec<Sub>,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// A tree's mesh (jungleMesh): its root where it stood in the owner's scene, its one material.
#[derive(Clone, Debug)]
pub struct JungleMesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
    pub root: [f64; 2],
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub material: Option<String>,
}

/// The faces' materials in the order the file first names them.
fn materials(obj: &Obj) -> Vec<Option<String>> {
    let mut out: Vec<Option<String>> = Vec::new();
    for f in &obj.faces {
        if !out.contains(&f.material) {
            out.push(f.material.clone());
        }
    }
    out
}

/// A tree's mesh in the port's frame, moved so its root (the middle of its lowest JUNGLE_ROOT_BAND) is the origin.
pub fn jungle_mesh(obj: &Obj) -> Result<JungleMesh, String> {
    let n = materials(obj).len();
    if n > 1 {
        return Err(format!("jungle: a tree is one picture - this one names {n} materials"));
    }
    let p = &obj.positions;
    let min_y = p.iter().skip(1).step_by(3).fold(f64::INFINITY, |m, &y| m.min(y));
    let (mut x0, mut x1, mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for v in p.chunks_exact(3) {
        if v[1] > min_y + JUNGLE_ROOT_BAND {
            continue;
        }
        x0 = x0.min(v[0]);
        x1 = x1.max(v[0]);
        z0 = z0.min(v[2]);
        z1 = z1.max(v[2]);
    }
    let (rx, rz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let m = obj_mesh(obj, rx, rz)?;
    Ok(JungleMesh {
        vertices: m.vertices,
        indices: m.indices,
        root: [rx, rz],
        min: m.min,
        max: m.max,
        material: obj.faces.first().and_then(|f| f.material.clone()),
    })
}

/// An OBJ's mesh in the port's frame, moved so (rx, rz) of the owner's scene is the origin: mirrored in x, each
/// polygon fanned so its front stays the file's and wound as its corners' normals say; faces by material.
pub fn obj_mesh(obj: &Obj, rx: f64, rz: f64) -> Result<ObjMesh, String> {
    let p = &obj.positions;
    let pos = |i: i64| p.get(i as usize).copied().unwrap_or(f64::NAN);
    let mut verts: Vec<f64> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let mut seen: std::collections::HashMap<[i64; 3], u32> = std::collections::HashMap::new();
    let mut subs = Vec::new();
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for material in materials(obj) {
        let at = idx.len();
        for f in obj.faces.iter().filter(|f| f.material == material) {
            // the face's own normal, in the port's frame (mirrored x), for a corner the file gives none
            let (a, b, c) = (f.corners[0][0] * 3, f.corners[1][0] * 3, f.corners[2][0] * 3);
            let e1 = [-(pos(b) - pos(a)), pos(b + 1) - pos(a + 1), pos(b + 2) - pos(a + 2)];
            let e2 = [-(pos(c) - pos(a)), pos(c + 1) - pos(a + 1), pos(c + 2) - pos(a + 2)];
            let mut fnm = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            let fl = hypot(&fnm);
            let fl = if fl == 0.0 || fl.is_nan() { 1.0 } else { fl };
            for v in &mut fnm {
                *v /= fl;
            }
            let ids: Vec<u32> = f
                .corners
                .iter()
                .map(|k| {
                    if let Some(&i) = seen.get(k) {
                        return i;
                    }
                    let i = (verts.len() / 8) as u32;
                    seen.insert(*k, i);
                    let x = -(pos(k[0] * 3) - rx);
                    let y = pos(k[0] * 3 + 1);
                    let z = pos(k[0] * 3 + 2) - rz;
                    let nm = |j: i64| obj.normals.get(j as usize).copied().unwrap_or(f64::NAN);
                    let n = if k[2] >= 0 { [-nm(k[2] * 3), nm(k[2] * 3 + 1), nm(k[2] * 3 + 2)] } else { fnm };
                    let uv = |j: i64| obj.uvs.get(j as usize).copied().unwrap_or(f64::NAN);
                    let (u, v) = if k[1] >= 0 { (uv(k[1] * 2), uv(k[1] * 2 + 1)) } else { (0.0, 0.0) };
                    verts.extend([x, y, z, n[0], n[1], n[2], u, v]);
                    for (d, w) in [x, y, z].into_iter().enumerate() {
                        if w < min[d] {
                            min[d] = w;
                        }
                        if w > max[d] {
                            max[d] = w;
                        }
                    }
                    i
                })
                .collect();
            let (mut nx, mut ny, mut nz) = (0.0, 0.0, 0.0);
            for &id in &ids {
                let o = id as usize * 8;
                nx += verts[o + 3];
                ny += verts[o + 4];
                nz += verts[o + 5];
            }
            let turned = -(fnm[0] * nx + fnm[1] * ny + fnm[2] * nz) < 0.0;
            for k in 1..ids.len() - 1 {
                if turned {
                    idx.extend([ids[0], ids[k], ids[k + 1]]);
                } else {
                    idx.extend([ids[0], ids[k + 1], ids[k]]);
                }
            }
        }
        subs.push(Sub { material, at, count: idx.len() - at });
    }
    if verts.len() / 8 > 65535 {
        return Err("jungle: a tree over 65535 vertices cannot ride the u16 index run".into());
    }
    Ok(ObjMesh {
        vertices: verts.iter().map(|&v| v as f32).collect(),
        indices: idx.iter().map(|&i| i as u16).collect(),
        subs,
        min,
        max,
    })
}

/// A picture, top-down RGBA.
pub struct Picture<'a> {
    pub width: usize,
    pub height: usize,
    pub data: &'a [u8],
}

/// Each point a mesh draws (eachDrawn): each triangle of the index run [at, at + count) sampled on a grid of `step` m
/// in its own plane, `each(x, y, z)` at every sample whose texel's alpha is at least half.
pub fn each_drawn(
    vertices: &[f32],
    indices: &[u16],
    pic: &Picture,
    step: f64,
    at: usize,
    count: usize,
    mut each: impl FnMut(f64, f64, f64),
) {
    let v = |i: usize| vertices[i] as f64;
    let mut t = at;
    while t + 2 < at + count {
        let (a, b, c) = (indices[t] as usize * 8, indices[t + 1] as usize * 8, indices[t + 2] as usize * 8);
        let l1 = hypot(&[v(b) - v(a), v(b + 1) - v(a + 1), v(b + 2) - v(a + 2)]);
        let l2 = hypot(&[v(c) - v(a), v(c + 1) - v(a + 1), v(c + 2) - v(a + 2)]);
        let n1 = (l1 / step).ceil().max(1.0) as usize;
        let n2 = (l2 / step).ceil().max(1.0) as usize;
        for i in 0..=n1 {
            for j in 0..=n2 {
                let (s, r) = (i as f64 / n1 as f64, j as f64 / n2 as f64);
                if s + r > 1.0 {
                    continue;
                }
                let w0 = 1.0 - s - r;
                let u = w0 * v(a + 6) + s * v(b + 6) + r * v(c + 6);
                let vv = w0 * v(a + 7) + s * v(b + 7) + r * v(c + 7);
                let (w, h) = (pic.width as f64, pic.height as f64);
                let tx = ((u - u.floor()) * w).floor().max(0.0).min(w - 1.0) as usize;
                // uv's v=0 is the picture's bottom
                let ty = ((1.0 - (vv - vv.floor())) * h).floor().max(0.0).min(h - 1.0) as usize;
                if pic.data[(ty * pic.width + tx) * 4 + 3] < 128 {
                    continue;
                }
                each(
                    w0 * v(a) + s * v(b) + r * v(c),
                    w0 * v(a + 1) + s * v(b + 1) + r * v(c + 1),
                    w0 * v(a + 2) + s * v(b + 2) + r * v(c + 2),
                );
            }
        }
        t += 3;
    }
}

/// A tree as it stands, measured off what it draws (measureTree): its foot, crown, where its crown begins, its trunk's
/// girth and its height.
pub fn measure_tree(vertices: &[f32], indices: &[u16], pic: &Picture, step: f64) -> Measures {
    let mut samples: Vec<[f64; 2]> = Vec::new();
    each_drawn(vertices, indices, pic, step, 0, indices.len(), |x, y, z| samples.push([y, hypot(&[x, z])]));
    let (mut crown, mut foot, mut top) = (0f64, 0f64, 0f64);
    for &[y, d] in &samples {
        crown = crown.max(d);
        top = top.max(y);
        if y < FOOT_TOP {
            foot = foot.max(d);
        }
    }
    // the drawn width by half-metre band (f32, as the JS's Float32Array), from the ground up
    let mut bands = vec![0f32; (top / 0.5).ceil() as usize + 1];
    for &[y, d] in &samples {
        let k = (y / 0.5).floor().max(0.0) as usize;
        if k < bands.len() {
            bands[k] = (bands[k] as f64).max(d) as f32;
        }
    }
    let mut crown_from = top;
    for (k, &b) in bands.iter().enumerate().skip((FOOT_TOP / 0.5).ceil() as usize) {
        if b as f64 >= crown * 0.5 {
            crown_from = k as f64 * 0.5;
            break;
        }
    }
    let trunk_to = if crown_from > FOOT_TOP { crown_from } else { FOOT_TOP + TRUNK_BAND };
    let mut radii: Vec<f64> = samples.iter().filter(|s| s[0] >= FOOT_TOP && s[0] < trunk_to).map(|s| s[1]).collect();
    dfo_js::sort_by(&mut radii, |a, b| a - b);
    let trunk = if radii.is_empty() { 0.5 } else { radii[(radii.len() as f64 * TRUNK_QUANTILE).floor() as usize] };
    Measures { foot, crown, crown_from, trunk: trunk.clamp(TRUNK_MIN, TRUNK_MAX), height: top }
}

/// One cover proxy at the tree's base (the caller holds the base): radius, height, lift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    pub r: f64,
    pub h: f64,
    pub lift: f64,
}

/// A jungle tree as cover (jungleCover): its trunk to where its crown begins, its crown from there to its top.
pub fn jungle_cover(species: usize, scale: f64) -> [Cover; 2] {
    let m = &JUNGLE_MEASURES[species];
    [
        Cover { r: m.trunk * scale, h: m.crown_from * scale, lift: 0.0 },
        Cover {
            r: m.crown * JUNGLE_CROWN_COVER * scale,
            h: (m.height - m.crown_from) * scale,
            lift: m.crown_from * scale,
        },
    ]
}

/// The five trees, read (readJungleSpecies): each mesh and its picture's name (its MTL's map_Kd).
pub struct SpeciesRead {
    pub meshes: Vec<JungleMesh>,
    pub pictures: Vec<String>,
}

/// Each species' OBJ and MTL text, JUNGLE_SPECIES's order, read.
pub fn read_jungle_species(sources: &[(&str, &str)]) -> Result<SpeciesRead, String> {
    if sources.len() != JUNGLE_SPECIES.len() {
        return Err(format!("jungle: {} trees expected, {} handed", JUNGLE_SPECIES.len(), sources.len()));
    }
    let meshes = sources.iter().map(|s| jungle_mesh(&parse_obj(s.0))).collect::<Result<Vec<_>, _>>()?;
    let pictures = meshes
        .iter()
        .enumerate()
        .map(|(k, m)| {
            let mtl = parse_mtl(sources[k].1);
            let name = m.material.clone().unwrap_or_default();
            let mat = mtl.iter().find(|(n, _)| *n == name).or(mtl.first()).map(|(_, m)| m);
            mat.and_then(|m| m.map_kd.clone())
                .ok_or_else(|| format!("jungle: {}.mtl names no picture", JUNGLE_SPECIES[k].file))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SpeciesRead { meshes, pictures })
}

/// A run of a pair's faces and the picture it wears.
#[derive(Clone, Debug)]
pub struct PairSub {
    pub at: usize,
    pub count: usize,
    pub picture: String,
}

/// A roadside pair's half, packed after the five trees.
#[derive(Clone, Debug)]
pub struct PairHalf {
    pub record: String,
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
    pub subs: Vec<PairSub>,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// A mesh's place in the packed runs.
#[derive(Clone, Debug, PartialEq)]
pub struct PackedMesh {
    pub name: String,
    pub vertex: usize,
    pub vertices: usize,
    pub index: usize,
    pub subs: Vec<[usize; 2]>,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// A prototype: archive JUNGLE_ARCHIVE keyed `500_<record>`, one atlas a run of faces, drawn on both faces, cut at a
/// half; `size` w its whole reach about the root across, h its height.
#[derive(Clone, Debug, PartialEq)]
pub struct Proto {
    pub key: String,
    pub record: String,
    pub species: Option<usize>,
    pub mesh: usize,
    pub near_only: bool,
    pub atlases: Vec<&'static str>,
    pub size: [f64; 2],
}

/// The jungle in Low Poly Trees' shape: the vertex bytes' length, the bin (every vertex, then every index), each
/// mesh's runs, each species' atlas (key, picture) and the prototypes (species first, then the pairs' halves).
pub struct Packed {
    pub vertex_bytes: usize,
    pub trees_bin: Vec<u8>,
    pub meshes: Vec<PackedMesh>,
    pub atlases: Vec<(&'static str, String)>,
    pub protos: Vec<Proto>,
}

fn reach_of(min: &[f64; 3], max: &[f64; 3]) -> f64 {
    min[0].abs().max(max[0].abs()).max(min[2].abs()).max(max[2].abs())
}

/// The five trees and the pairs' halves after them, packed (packJungleTrees).
pub fn pack_jungle_trees(species: &SpeciesRead, pairs: &[PairHalf]) -> Result<Packed, String> {
    let mut bin_v: Vec<u8> = Vec::new();
    let mut bin_i: Vec<u8> = Vec::new();
    let mut meshes = Vec::new();
    let (mut v_at, mut i_at) = (0usize, 0usize);
    let all = species
        .meshes
        .iter()
        .enumerate()
        .map(|(k, m)| {
            (JUNGLE_SPECIES[k].file.to_string(), &m.vertices, &m.indices, vec![[0, m.indices.len()]], m.min, m.max)
        })
        .chain(pairs.iter().map(|p| {
            (p.record.clone(), &p.vertices, &p.indices, p.subs.iter().map(|s| [s.at, s.count]).collect(), p.min, p.max)
        }));
    for (name, verts, idx, subs, min, max) in all {
        bin_v.extend(verts.iter().flat_map(|x| x.to_le_bytes()));
        bin_i.extend(idx.iter().flat_map(|x| x.to_le_bytes()));
        meshes.push(PackedMesh { name, vertex: v_at, vertices: verts.len() / 8, index: i_at, subs, min, max });
        v_at += verts.len() / 8;
        i_at += idx.len();
    }
    let vertex_bytes = bin_v.len();
    bin_v.extend(bin_i);
    let mut atlases = Vec::new();
    let mut protos = Vec::new();
    for (k, m) in species.meshes.iter().enumerate() {
        let s = &JUNGLE_SPECIES[k];
        atlases.push((s.key, species.pictures[k].clone()));
        let record = jungle_record(s);
        protos.push(Proto {
            key: format!("{JUNGLE_ARCHIVE}_{record}"),
            record,
            species: Some(k),
            mesh: k,
            near_only: false,
            atlases: vec![s.key],
            size: [reach_of(&m.min, &m.max) * 2.0, m.max[1].max(0.5)],
        });
    }
    for (n, p) in pairs.iter().enumerate() {
        let atlases = p
            .subs
            .iter()
            .map(|s| {
                let k = species.pictures.iter().position(|q| *q == s.picture).ok_or_else(|| {
                    format!("jungle pair: {} wears {}, which no tree of the jungle wears", p.record, s.picture)
                })?;
                Ok(JUNGLE_SPECIES[k].key)
            })
            .collect::<Result<Vec<_>, String>>()?;
        protos.push(Proto {
            key: format!("{JUNGLE_ARCHIVE}_{}", p.record),
            record: p.record.clone(),
            species: None,
            mesh: species.meshes.len() + n,
            near_only: true,
            atlases,
            size: [reach_of(&p.min, &p.max) * 2.0, p.max[1].max(0.5)],
        });
    }
    Ok(Packed { vertex_bytes, trees_bin: bin_v, meshes, atlases, protos })
}
