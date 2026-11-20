//! The GPU skin's data, ported from src/formats/morrowind/mwGpuSkin.js: the layout of palette entries a built body
//! names and every vertex's influences in them (laid out once), the static corner stream in packFpArm's order, the
//! palette a pose writes (an affine per live bone, per skinned piece's post, per rigid placement), the boxes a
//! pose carries through those entries (bounds from bones, never from posed vertices), and the vertex shader's law
//! in Rust for the readers that need one posed point.
//!
//! The law is the CPU skin's entry for entry: the per-bone product is skin.rs affine_mul_into, the blend runs in
//! bone order, the post is skin_post, a missing bone is skipped and nothing is renormalised.
//!
//! The JS identifies pieces by object; here a piece is its index in `Assembly::pieces`, and a replaced batch bumps
//! `batch_gen`, which is what skin_same_pieces compares.
use crate::affine::{Affine, AFFINE_IDENTITY};
use crate::character::attachment_transform;
use crate::cloakfit::Follow;
use crate::mesh::Batch;
use crate::nif::Ref;
use crate::place::{hang_affine, Hang};
use crate::skin::{affine_mul_into, skin_post, Pose, Skeleton};
use std::collections::HashMap;

/// Palette entries in one texture row: three texels an entry, 341 of them under a 1024-texel width. Baked from
/// src/render/skinPalette.js SKIN_PAL_ROW, the shape the renderer and the shader share.
pub const SKIN_PAL_ROW: usize = 341;
/// The influences a vertex may carry: two vec4 pairs. More is refused, never trimmed.
pub const SKIN_MAX_INFLUENCES: usize = 8;
/// A corner's static floats: position 3, diffuse 3, normal 3, UV 2, emission 3.
pub const SKIN_STATIC_FLOATS: usize = 14;

/// Floats a corner for `pairs` influence pairs: the static fourteen, four indices and four weights a pair, the post.
pub fn skin_stream_floats(pairs: usize) -> usize {
    SKIN_STATIC_FLOATS + 8 * pairs + 1
}

/// An axis-aligned box; an empty one has min at +Infinity and max at -Infinity.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Box3 {
    #[serde(rename = "minX")]
    pub min_x: f64,
    #[serde(rename = "minY")]
    pub min_y: f64,
    #[serde(rename = "minZ")]
    pub min_z: f64,
    #[serde(rename = "maxX")]
    pub max_x: f64,
    #[serde(rename = "maxY")]
    pub max_y: f64,
    #[serde(rename = "maxZ")]
    pub max_z: f64,
}

impl Box3 {
    pub const EMPTY: Box3 = Box3 {
        min_x: f64::INFINITY,
        min_y: f64::INFINITY,
        min_z: f64::INFINITY,
        max_x: f64::NEG_INFINITY,
        max_y: f64::NEG_INFINITY,
        max_z: f64::NEG_INFINITY,
    };
    pub fn grow(&mut self, x: f64, y: f64, z: f64) {
        if x < self.min_x {
            self.min_x = x;
        }
        if x > self.max_x {
            self.max_x = x;
        }
        if y < self.min_y {
            self.min_y = y;
        }
        if y > self.max_y {
            self.max_y = y;
        }
        if z < self.min_z {
            self.min_z = z;
        }
        if z > self.max_z {
            self.max_z = z;
        }
    }
    fn union(&mut self, b: &Box3) {
        if b.min_x < self.min_x {
            self.min_x = b.min_x;
        }
        if b.max_x > self.max_x {
            self.max_x = b.max_x;
        }
        if b.min_y < self.min_y {
            self.min_y = b.min_y;
        }
        if b.max_y > self.max_y {
            self.max_y = b.max_y;
        }
        if b.min_z < self.min_z {
            self.min_z = b.min_z;
        }
        if b.max_z > self.max_z {
            self.max_z = b.max_z;
        }
    }
    fn is_some(&self) -> bool {
        self.min_x <= self.max_x
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceKind {
    Skinned,
    Rigid,
}

/// A placement held in f64 throughout (the cloak follow's), where an [`Affine`] rounds its 3x3 to f32.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine64 {
    pub a: [f64; 9],
    pub t: [f64; 3],
}

/// One drawn piece of an assembled body, as mwFirstPerson's assembly carries it.
#[derive(Clone, Debug)]
pub struct Piece {
    pub slot: String,
    pub bone: Option<String>,
    pub kind: PieceKind,
    /// A rigid left-side part, its x negated before placement.
    pub mirrored: bool,
    /// A skinned piece's batch, rebound onto the skeleton.
    pub batch: Option<Batch>,
    /// Counts replacements of `batch`.
    pub batch_gen: u32,
    /// A rigid piece's authored positions, and its count of re-poses.
    pub source: Option<Vec<f32>>,
    pub source_gen: u32,
    pub source_normals: Option<Vec<f32>>,
    pub attach_ref: Option<Ref>,
    pub bone_offset: Option<[f32; 3]>,
    pub hang: Option<Hang>,
    /// The posed buffers.
    pub positions: Vec<f32>,
    pub normals: Option<Vec<f32>>,
    pub indices: Vec<u16>,
    pub uvs: Option<Vec<f32>>,
    pub texture_file: Option<String>,
    /// The placement the cloak follow left this pose, read by the palette instead of the bone's.
    pub follow_at: Option<Affine64>,
    /// The posed box the palette writes.
    pub bbox: Option<Box3>,
}

/// An assembled body: its skeleton, its pieces, and the last pose (`mats` in graph space).
#[derive(Clone, Debug, Default)]
pub struct Assembly {
    pub skeleton: Skeleton,
    pub pieces: Vec<Piece>,
    pub pose: Option<Pose>,
    pub mats: Option<HashMap<Ref, Affine>>,
    /// False when the GPU skins this pose: no piece is blended on the CPU.
    pub cpu_skinned: bool,
    pub bounds: Option<Box3>,
    /// The cloak follow run after every pose (the JS assembly's afterPose).
    pub follow: Option<Follow>,
}

pub(crate) fn attach_of(mats: &HashMap<Ref, Affine>, r: Option<Ref>) -> Affine {
    r.map_or(AFFINE_IDENTITY, |r| attachment_transform(mats, r))
}

#[derive(Clone, Debug)]
pub struct Row {
    pub piece: usize,
    pub kind: PieceKind,
    pub n: usize,
    /// A skinned row's post entry, a rigid row's placement entry.
    pub entry: usize,
    /// Per skin bone, its palette entry; -1 for a missing bone.
    pub bone_entry: Vec<i32>,
    pub pos: Vec<f32>,
    pub nrm: Option<Vec<f32>>,
    pub batch_gen: u32,
    pub gen: i64,
    pub inf_e: Vec<i32>,
    pub inf_w: Vec<f32>,
    pub post_e: Vec<i32>,
    /// Per palette entry, the box of the authored vertices it moves, in first-use order.
    pub boxes: Vec<(usize, Box3)>,
    pub untouched: Option<Box3>,
    pub collapse: bool,
    pub negative: bool,
    pub w_min: f64,
    pub w_max: f64,
    pub corner0: usize,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub entries: usize,
    pub pairs: usize,
    pub most: usize,
    pub width: usize,
    pub height: usize,
    pub rows: Vec<Row>,
    /// The drawn pieces, by index.
    pub pieces: Vec<usize>,
    pub palette: Vec<f32>,
}

fn box_entry(boxes: &mut Vec<(usize, Box3)>, e: usize) -> &mut Box3 {
    let at = match boxes.iter().position(|(k, _)| *k == e) {
        Some(at) => at,
        None => {
            boxes.push((e, Box3::EMPTY));
            boxes.len() - 1
        }
    };
    &mut boxes[at].1
}

/// The layout: entry 0 the identity, then per piece in order a skinned piece's post and one entry per live bone,
/// or a rigid piece's placement. Refuses a vertex with more than SKIN_MAX_INFLUENCES live influences.
pub fn skin_layout(pieces: &[Piece]) -> Result<Layout, String> {
    let mut next = 1usize;
    let mut most = 1usize;
    let mut rows = vec![];
    let mut list = vec![];
    for (pi, p) in pieces.iter().enumerate() {
        list.push(pi);
        if p.kind == PieceKind::Skinned {
            let Some((batch, skin)) = p.batch.as_ref().and_then(|b| b.skin.as_ref().map(|s| (b, s))) else {
                return Err(format!("{}: a skinned piece with no skin to blend", p.slot));
            };
            let n = batch.positions.len() / 3;
            let post = next;
            next += 1;
            let mut bone_entry = vec![-1i32; skin.bones.len()];
            for (j, b) in skin.bones.iter().enumerate() {
                if b.bone.is_some() {
                    bone_entry[j] = next as i32;
                    next += 1;
                }
            }
            // Pass 1: per vertex, the influences that blend and whether any influence touched it at all.
            let mut count = vec![0u8; n];
            let mut touched = vec![false; n];
            let mut negative = false;
            for (j, bone) in skin.bones.iter().enumerate() {
                for (k, &v) in bone.indices.iter().enumerate() {
                    let v = v as usize;
                    if v < n {
                        touched[v] = true;
                    }
                    let w = bone.weights[k];
                    if bone_entry[j] < 0 || w == 0.0 {
                        continue;
                    }
                    if w < 0.0 {
                        negative = true;
                    }
                    if v < n && count[v] < 255 {
                        count[v] += 1;
                    }
                }
            }
            let k8 = count.iter().fold(1usize, |m, &c| m.max(c as usize));
            if k8 > SKIN_MAX_INFLUENCES {
                return Err(format!(
                    "{}: a vertex blended by {k8} bones - the shader carries {SKIN_MAX_INFLUENCES}, and rule 39 forbids trimming",
                    p.slot
                ));
            }
            most = most.max(k8);
            // Pass 2: the influences, in bone order, the order the CPU skin accumulates in.
            let mut inf_e = vec![0i32; n * SKIN_MAX_INFLUENCES];
            let mut inf_w = vec![0f32; n * SKIN_MAX_INFLUENCES];
            let mut post_e = vec![0i32; n];
            let mut fill = vec![0usize; n];
            let mut wsum = vec![0f64; n];
            for (j, bone) in skin.bones.iter().enumerate() {
                if bone_entry[j] < 0 {
                    continue;
                }
                for (k, &v) in bone.indices.iter().enumerate() {
                    let w = bone.weights[k];
                    let v = v as usize;
                    if w == 0.0 || v >= n {
                        continue;
                    }
                    let s = v * SKIN_MAX_INFLUENCES + fill[v];
                    fill[v] += 1;
                    inf_e[s] = bone_entry[j];
                    inf_w[s] = w;
                    wsum[v] += w as f64;
                }
            }
            let pos = &batch.positions;
            let mut boxes = vec![];
            let mut untouched = Box3::EMPTY;
            let mut collapse = false;
            let (mut w_min, mut w_max) = (f64::INFINITY, f64::NEG_INFINITY);
            for v in 0..n {
                let (x, y, z) = (pos[v * 3] as f64, pos[v * 3 + 1] as f64, pos[v * 3 + 2] as f64);
                if !touched[v] {
                    inf_e[v * SKIN_MAX_INFLUENCES] = 0;
                    inf_w[v * SKIN_MAX_INFLUENCES] = 1.0;
                    post_e[v] = 0;
                    untouched.grow(x, y, z);
                    continue;
                }
                post_e[v] = post as i32;
                // The CPU skin's collapse by its own test: live weights summing to none or less land on the post.
                if fill[v] == 0 || wsum[v].partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
                    for s in 0..fill[v] {
                        inf_w[v * SKIN_MAX_INFLUENCES + s] = 0.0;
                    }
                    collapse = true;
                    continue;
                }
                if wsum[v] < w_min {
                    w_min = wsum[v];
                }
                if wsum[v] > w_max {
                    w_max = wsum[v];
                }
                for s in 0..fill[v] {
                    let e = inf_e[v * SKIN_MAX_INFLUENCES + s] as usize;
                    box_entry(&mut boxes, e).grow(x, y, z);
                }
            }
            let nrm = match (&p.normals, &batch.normals) {
                (Some(pn), Some(bn)) if pn.len() == pos.len() && bn.len() == pos.len() => Some(bn.clone()),
                _ => None,
            };
            rows.push(Row {
                piece: pi,
                kind: PieceKind::Skinned,
                n,
                entry: post,
                bone_entry,
                pos: pos.clone(),
                nrm,
                batch_gen: p.batch_gen,
                gen: -1,
                inf_e,
                inf_w,
                post_e,
                boxes,
                untouched: untouched.is_some().then_some(untouched),
                collapse,
                negative,
                w_min: if w_min.is_finite() { w_min } else { 1.0 },
                w_max: if w_max.is_finite() { w_max } else { 1.0 },
                corner0: 0,
            });
        } else {
            let Some(src) = &p.source else {
                return Err(format!("{}: a rigid piece with no authored positions", p.slot));
            };
            let n = src.len() / 3;
            let entry = next;
            next += 1;
            let mut inf_e = vec![0i32; n * SKIN_MAX_INFLUENCES];
            let mut inf_w = vec![0f32; n * SKIN_MAX_INFLUENCES];
            for v in 0..n {
                inf_e[v * SKIN_MAX_INFLUENCES] = entry as i32;
                inf_w[v * SKIN_MAX_INFLUENCES] = 1.0;
            }
            let mut row = Row {
                piece: pi,
                kind: PieceKind::Rigid,
                n,
                entry,
                bone_entry: vec![],
                pos: vec![0.0; src.len()],
                nrm: None,
                batch_gen: p.batch_gen,
                gen: -1,
                inf_e,
                inf_w,
                post_e: vec![0; n],
                boxes: vec![],
                untouched: None,
                collapse: false,
                negative: false,
                w_min: 1.0,
                w_max: 1.0,
                corner0: 0,
            };
            sync_rigid_row(&mut row, p);
            rows.push(row);
        }
    }
    let mut corner = 0;
    for r in &mut rows {
        r.corner0 = corner;
        corner += pieces[r.piece].indices.len() / 3 * 3;
    }
    if list.is_empty() {
        return Err("no drawable piece".into());
    }
    let entries = next;
    let width = 3 * entries.min(SKIN_PAL_ROW);
    let height = entries.div_ceil(SKIN_PAL_ROW);
    let palette = vec![0f32; width * height * 4];
    Ok(Layout { entries, pairs: if most > 4 { 2 } else { 1 }, most, width, height, rows, pieces: list, palette })
}

/// A rigid row's stream positions and normals off its piece's source when the source moved since (`source_gen`):
/// the mirror and BoneOffset baked as placeAtBone applies them, and the box for its one entry. True when it moved.
fn sync_rigid_row(r: &mut Row, p: &Piece) -> bool {
    let gen = p.source_gen as i64;
    if r.gen == gen {
        return false;
    }
    r.gen = gen;
    let src = p.source.as_deref().unwrap_or(&[]);
    let [ox, oy, oz] = p.bone_offset.unwrap_or([0.0; 3]).map(|v| v as f64);
    let mut bx = Box3::EMPTY;
    r.pos.resize(src.len(), 0.0);
    for v in (0..src.len() / 3).map(|i| i * 3) {
        r.pos[v] = ((if p.mirrored { -src[v] } else { src[v] }) as f64 + ox) as f32;
        r.pos[v + 1] = (src[v + 1] as f64 + oy) as f32;
        r.pos[v + 2] = (src[v + 2] as f64 + oz) as f32;
        bx.grow(r.pos[v] as f64, r.pos[v + 1] as f64, r.pos[v + 2] as f64);
    }
    r.boxes.clear();
    if r.n > 0 {
        r.boxes.push((r.entry, bx));
    }
    let len = r.pos.len();
    r.nrm = match (&p.normals, &p.source_normals) {
        (Some(pn), Some(sn)) if pn.len() == len && sn.len() == len => {
            Some(sn.chunks_exact(3).flat_map(|n| [if p.mirrored { -n[0] } else { n[0] }, n[1], n[2]]).collect())
        }
        _ => None,
    };
    true
}

/// True when `layout` was laid out of exactly these pieces, in order, each skinned one still on the batch it was
/// laid out from.
pub fn skin_same_pieces(layout: &Layout, pieces: &[Piece]) -> bool {
    layout.pieces.len() == pieces.len()
        && layout
            .rows
            .iter()
            .zip(pieces)
            .enumerate()
            .all(|(i, (r, p))| layout.pieces[i] == i && (r.kind != PieceKind::Skinned || r.batch_gen == p.batch_gen))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    pub first: usize,
    pub count: usize,
    pub slot: String,
    pub piece: usize,
    pub texture_file: Option<String>,
}

/// The static stream: every triangle of every drawn piece, its corners in index order, and one range per piece.
/// `lanes_of` answers a piece's eight static floats a corner (diffuse 3, UV 2, emission 3).
pub fn pack_skin_stream(
    layout: &mut Layout,
    pieces: &[Piece],
    lanes_of: &dyn Fn(&Piece) -> Vec<f32>,
) -> Result<(Vec<f32>, usize, Vec<Range>), String> {
    let floats = skin_stream_floats(layout.pairs);
    let corners: usize = layout.rows.iter().map(|r| pieces[r.piece].indices.len() / 3 * 3).sum();
    let mut stream = vec![0f32; corners * floats];
    let mut ranges = vec![];
    let mut o = 0;
    let pairs = layout.pairs;
    for r in &mut layout.rows {
        let p = &pieces[r.piece];
        if r.kind == PieceKind::Rigid {
            sync_rigid_row(r, p);
        }
        if o != r.corner0 * floats {
            return Err(format!("MWNPC1: {}'s corners begin at {}, the layout says {}", p.slot, o / floats, r.corner0));
        }
        o = write_row_corners(pairs, r, p, &lanes_of(p), &mut stream, o);
        let textured = p.uvs.is_some() && p.texture_file.as_deref().is_some_and(|t| !t.is_empty());
        ranges.push(Range {
            first: r.corner0,
            count: p.indices.len() / 3 * 3,
            slot: p.slot.clone(),
            piece: r.piece,
            texture_file: if textured { p.texture_file.clone() } else { None },
        });
    }
    if o != stream.len() {
        return Err(format!("MWNPC1: the skin stream wrote {o} of {} floats", stream.len()));
    }
    Ok((stream, floats, ranges))
}

/// One row's corners into `out` from float `o`; answers the float after its last. A read past an array is NaN, as
/// a JS `undefined` stored into a Float32Array is.
fn write_row_corners(pairs: usize, r: &Row, p: &Piece, lanes: &[f32], out: &mut [f32], mut o: usize) -> usize {
    let f = |a: &[f32], i: usize| a.get(i).copied().unwrap_or(f32::NAN);
    let idx = &p.indices;
    let mut l = 0;
    let mut i = 0;
    while i + 2 < idx.len() {
        for k in 0..3 {
            let v = idx[i + k] as usize;
            let mut put = |x: f32| {
                out[o] = x;
                o += 1;
            };
            put(f(&r.pos, v * 3));
            put(f(&r.pos, v * 3 + 1));
            put(f(&r.pos, v * 3 + 2));
            put(f(lanes, l));
            put(f(lanes, l + 1));
            put(f(lanes, l + 2));
            match &r.nrm {
                Some(n) => {
                    put(f(n, v * 3));
                    put(f(n, v * 3 + 1));
                    put(f(n, v * 3 + 2));
                }
                None => {
                    put(0.0);
                    put(0.0);
                    put(0.0);
                }
            }
            for d in 3..8 {
                put(f(lanes, l + d));
            }
            l += 8;
            let base = v * SKIN_MAX_INFLUENCES;
            for pr in 0..pairs {
                for s in 0..4 {
                    put(r.inf_e.get(base + pr * 4 + s).map_or(f32::NAN, |&e| e as f32));
                }
                for s in 0..4 {
                    put(f(&r.inf_w, base + pr * 4 + s));
                }
            }
            put(r.post_e.get(v).map_or(f32::NAN, |&e| e as f32));
        }
        i += 3;
    }
    o
}

/// The rows whose source moved since they were streamed, each re-synced and re-written: (float offset of its range
/// in the stream, its floats).
pub fn restream_moved_rows(
    layout: &mut Layout,
    pieces: &[Piece],
    lanes_of: &dyn Fn(&Piece) -> Vec<f32>,
) -> Vec<(usize, Vec<f32>)> {
    let floats = skin_stream_floats(layout.pairs);
    let pairs = layout.pairs;
    let mut out = vec![];
    for r in &mut layout.rows {
        let p = &pieces[r.piece];
        if r.kind != PieceKind::Rigid || !sync_rigid_row(r, p) {
            continue;
        }
        let mut sub = vec![0f32; p.indices.len() / 3 * 3 * floats];
        write_row_corners(pairs, r, p, &lanes_of(p), &mut sub, 0);
        out.push((r.corner0 * floats, sub));
    }
    out
}

/// Palette entry `e` as three texels: [a0 a1 a2 t0] [a3 a4 a5 t1] [a6 a7 a8 t2].
fn put_entry(pal: &mut [f32], e: usize, a: &[f64; 9], t: &[f64; 3]) {
    let o = e * 12;
    let vals = [a[0], a[1], a[2], t[0], a[3], a[4], a[5], t[1], a[6], a[7], a[8], t[2]];
    for (i, v) in vals.iter().enumerate() {
        if let Some(slot) = pal.get_mut(o + i) {
            *slot = *v as f32;
        }
    }
}

fn put_affine(pal: &mut [f32], e: usize, m: &Affine) {
    put_entry(pal, e, &m.a.map(|v| v as f64), &m.t);
}

fn get_entry(pal: &[f32], e: usize) -> ([f64; 9], [f64; 3]) {
    let o = e * 12;
    let g = |i: usize| pal.get(o + i).map_or(f64::NAN, |&v| v as f64);
    ([g(0), g(1), g(2), g(4), g(5), g(6), g(8), g(9), g(10)], [g(3), g(7), g(11)])
}

/// The pose: every entry of the layout's palette for the assembly's last pose. When the CPU did not skin it
/// (`cpu_skinned` false), each drawn piece's `bbox` and the assembly's `bounds` are written off the palette.
pub fn write_skin_palette(layout: &mut Layout, asm: &mut Assembly) {
    let (Some(pose), Some(mats)) = (asm.pose.as_ref(), asm.mats.as_ref()) else { return };
    let pal = &mut layout.palette;
    put_affine(pal, 0, &AFFINE_IDENTITY);
    for r in &layout.rows {
        let p = &asm.pieces[r.piece];
        if r.kind == PieceKind::Skinned {
            let skin = p.batch.as_ref().and_then(|b| b.skin.as_ref()).expect("a laid-out skinned piece has a skin");
            put_affine(pal, r.entry, &skin_post(skin, &asm.skeleton, pose));
            for (j, bone) in skin.bones.iter().enumerate() {
                if r.bone_entry.get(j).is_none_or(|&e| e < 0) {
                    continue;
                }
                let at = bone.bone.and_then(|b| mats.get(&b)).unwrap_or(&AFFINE_IDENTITY);
                let inv = Affine { a: bone.inv_bind.a, t: bone.inv_bind.t.map(|v| v as f64) };
                put_affine(pal, r.bone_entry[j] as usize, &affine_mul_into(at, &inv));
            }
        } else if let Some(f) = &p.follow_at {
            // Stowed gear the cloak turned this pose is placed where the follow put it.
            put_entry(pal, r.entry, &f.a, &f.t);
        } else {
            let at = attach_of(mats, p.attach_ref);
            put_affine(pal, r.entry, &p.hang.as_ref().map_or(at, |h| hang_affine(&at, h)));
        }
    }
    if !asm.cpu_skinned {
        asm.bounds = skin_boxes(layout, &mut asm.pieces);
    }
}

/// A box through an affine: its centre through the affine, its half-extent through the absolute 3x3.
fn box_through(a: &[f64; 9], t: &[f64; 3], b: &Box3) -> Box3 {
    let (cx, cy, cz) = ((b.min_x + b.max_x) / 2.0, (b.min_y + b.max_y) / 2.0, (b.min_z + b.max_z) / 2.0);
    let (hx, hy, hz) = ((b.max_x - b.min_x) / 2.0, (b.max_y - b.min_y) / 2.0, (b.max_z - b.min_z) / 2.0);
    let x = a[0] * cx + a[1] * cy + a[2] * cz + t[0];
    let y = a[3] * cx + a[4] * cy + a[5] * cz + t[1];
    let z = a[6] * cx + a[7] * cy + a[8] * cz + t[2];
    let ex = a[0].abs() * hx + a[1].abs() * hy + a[2].abs() * hz;
    let ey = a[3].abs() * hx + a[4].abs() * hy + a[5].abs() * hz;
    let ez = a[6].abs() * hx + a[7].abs() * hy + a[8].abs() * hz;
    Box3 { min_x: x - ex, max_x: x + ex, min_y: y - ey, max_y: y + ey, min_z: z - ez, max_z: z + ez }
}

/// The blend's hull scaled by every weight sum in [lo, hi]: a linear function of the scale is extreme at its ends.
fn scale_hull(b: &Box3, lo: f64, hi: f64) -> Box3 {
    let mut out = Box3::EMPTY;
    for s in [lo, hi] {
        out.grow(b.min_x * s, b.min_y * s, b.min_z * s);
        out.grow(b.max_x * s, b.max_y * s, b.max_z * s);
    }
    out
}

fn skin_boxes(layout: &Layout, pieces: &mut [Piece]) -> Option<Box3> {
    let pal = &layout.palette;
    let mut all = Box3::EMPTY;
    for r in &layout.rows {
        let mut hull = Box3::EMPTY;
        for (e, b) in &r.boxes {
            let (a, t) = get_entry(pal, *e);
            hull.union(&box_through(&a, &t, b));
        }
        let mut bx = Box3::EMPTY;
        if r.kind == PieceKind::Skinned {
            if hull.is_some() {
                if r.negative {
                    // A negative weight leaves the hull: bounded by eight influences of the largest weight each.
                    let reach = [hull.min_x, hull.max_x, hull.min_y, hull.max_y, hull.min_z, hull.max_z]
                        .iter()
                        .fold(f64::NEG_INFINITY, |m, v| m.max(v.abs()))
                        * SKIN_MAX_INFLUENCES as f64
                        * r.w_min.abs().max(r.w_max.abs()).max(1.0);
                    hull =
                        Box3 { min_x: -reach, min_y: -reach, min_z: -reach, max_x: reach, max_y: reach, max_z: reach };
                } else if r.w_min != 1.0 || r.w_max != 1.0 {
                    hull = scale_hull(&hull, r.w_min.min(1.0), r.w_max.max(1.0));
                }
                let (a, t) = get_entry(pal, r.entry);
                bx.union(&box_through(&a, &t, &hull));
            }
            if r.collapse {
                let (_, t) = get_entry(pal, r.entry);
                bx.grow(t[0], t[1], t[2]);
            }
            if let Some(u) = &r.untouched {
                bx.union(u);
            }
        } else {
            bx.union(&hull);
        }
        pieces[r.piece].bbox = Some(bx);
        if bx.is_some() {
            all.union(&bx);
        }
    }
    all.is_some().then_some(all)
}

/// One vertex by the vertex shader's law; None when the piece is not laid out or `v` is out of range.
pub fn skinned_vertex(layout: &Layout, piece: usize, v: usize) -> Option<[f64; 3]> {
    let r = layout.rows.iter().find(|r| r.piece == piece)?;
    if v >= r.n {
        return None;
    }
    let slots = row_slots(r, v);
    Some(skin_point(&layout.palette, &slots, r.post_e[v] as f32, r.pos[v * 3], r.pos[v * 3 + 1], r.pos[v * 3 + 2]))
}

/// One vertex's normal by the shader's law: zero where the row carries none.
pub fn skinned_normal(layout: &Layout, piece: usize, v: usize) -> Option<[f64; 3]> {
    let r = layout.rows.iter().find(|r| r.piece == piece)?;
    if v >= r.n {
        return None;
    }
    let Some(nrm) = &r.nrm else { return Some([0.0; 3]) };
    let slots = row_slots(r, v);
    Some(skin_normal(&layout.palette, &slots, r.post_e[v] as f32, nrm[v * 3], nrm[v * 3 + 1], nrm[v * 3 + 2]))
}

fn row_slots(r: &Row, v: usize) -> Vec<(f32, f32)> {
    let base = v * SKIN_MAX_INFLUENCES;
    (0..SKIN_MAX_INFLUENCES).map(|s| (r.inf_e[base + s] as f32, r.inf_w[base + s])).collect()
}

/// The stream's corner `c` by the shader's law, read off the stream as the vertex attributes are; `normal` asks
/// for its normal instead.
pub fn skin_stream_corner(
    stream: &[f32],
    floats: usize,
    pairs: usize,
    c: usize,
    pal: &[f32],
    normal: bool,
) -> [f64; 3] {
    let o = c * floats;
    let mut slots = vec![];
    for pr in 0..pairs {
        for s in 0..4 {
            let at = o + SKIN_STATIC_FLOATS + pr * 8;
            slots.push((stream[at + s], stream[at + 4 + s]));
        }
    }
    let post = stream[o + floats - 1];
    if normal {
        return skin_normal(pal, &slots, post, stream[o + 6], stream[o + 7], stream[o + 8]);
    }
    skin_point(pal, &slots, post, stream[o], stream[o + 1], stream[o + 2])
}

fn skin_normal(pal: &[f32], slots: &[(f32, f32)], post: f32, x: f32, y: f32, z: f32) -> [f64; 3] {
    let c = compose_at(pal, slots, post).map(|v| v as f64);
    let (x, y, z) = (x as f64, y as f64, z as f64);
    let nx = c[0] * x + c[1] * y + c[2] * z;
    let ny = c[4] * x + c[5] * y + c[6] * z;
    let nz = c[8] * x + c[9] * y + c[10] * z;
    let l2 = nx * nx + ny * ny + nz * nz;
    let k = if l2 > 1e-24 { 1.0 / l2.sqrt() } else { 0.0 };
    [nx * k, ny * k, nz * k]
}

fn skin_point(pal: &[f32], slots: &[(f32, f32)], post: f32, x: f32, y: f32, z: f32) -> [f64; 3] {
    let c = compose_at(pal, slots, post).map(|v| v as f64);
    let (x, y, z) = (x as f64, y as f64, z as f64);
    [
        c[0] * x + c[1] * y + c[2] * z + c[3],
        c[4] * x + c[5] * y + c[6] * z + c[7],
        c[8] * x + c[9] * y + c[10] * z + c[11],
    ]
}

/// Math.round as JS rounds: half up, toward +Infinity.
fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// The influences' rows accumulated in slot order (an f32 accumulator, as the JS scratch is) and the post composed
/// onto the sum: rows [a | t].
fn compose_at(pal: &[f32], slots: &[(f32, f32)], post: f32) -> [f32; 12] {
    let g = |o: f64, i: usize| {
        if o.is_nan() || o < 0.0 {
            f64::NAN
        } else {
            pal.get(o as usize + i).map_or(f64::NAN, |&v| v as f64)
        }
    };
    let mut acc = [0f32; 12];
    for &(e, w) in slots {
        let o = js_round(e as f64) * 12.0;
        for (i, a) in acc.iter_mut().enumerate() {
            *a = (*a as f64 + g(o, i) * w as f64) as f32;
        }
    }
    let q = js_round(post as f64) * 12.0;
    let mut cmp = [0f32; 12];
    for row in 0..3 {
        let (p0, p1, p2, pt) = (g(q, row * 4), g(q, row * 4 + 1), g(q, row * 4 + 2), g(q, row * 4 + 3));
        for col in 0..4 {
            let v = p0 * acc[col] as f64 + p1 * acc[4 + col] as f64 + p2 * acc[8 + col] as f64;
            cmp[row * 4 + col] = (v + if col == 3 { pt } else { 0.0 }) as f32;
        }
    }
    cmp
}
