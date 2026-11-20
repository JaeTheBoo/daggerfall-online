//! A POI's mesh as the realm stores it and the game draws it (src/poi/poiMesh.js): one little-endian binary that
//! every reader decodes and every writer encodes, refused whole (never cut) past the limits.
//!
//! Layout: 'POIM', u16 version 1, u16 flags (bit 0: u32 indices), u32 vertex count, u32 index count, u16 submesh
//! count, u16 0, f32[3] bounds min, f32[3] bounds max; then a {u32 start, u32 count} run per material, positions
//! f32[3], normals f32[3], uvs f32[2] (glTF's: (0,0) the image's top-left), indices, padded to 4 bytes. Metres in
//! the game's model frame.
//!
//! The JS reads in steps a frame to spare its main thread; this decodes whole.

pub const POI_MESH_MAGIC: u32 = 0x4d49_4f50;
pub const POI_MESH_VERSION: u16 = 1;
const HEADER_BYTES: usize = 44;
const FLAG_U32: u16 = 1;

/// The bounds a mesh is held to.
pub const LIMIT_VERTICES: usize = 262_144;
pub const LIMIT_INDICES: usize = 3 * 1_048_576;
pub const LIMIT_SUBMESHES: usize = 64;
/// Metres from the model's origin on every axis.
pub const LIMIT_EXTENT: f32 = 2048.0;
pub const LIMIT_BYTES: usize = 24 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct PoiMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    /// The indices were u32 (else u16).
    pub wide: bool,
    /// (start, count) index runs, one per material, in order.
    pub submeshes: Vec<(u32, u32)>,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}

/// The bounds of a position list; none answers zeros.
pub fn mesh_box_of(p: &[f32]) -> ([f32; 3], [f32; 3]) {
    if p.is_empty() {
        return ([0.0; 3], [0.0; 3]);
    }
    let (mut min, mut max) = ([p[0], p[1], p[2]], [p[0], p[1], p[2]]);
    for v in p[3..].chunks(3) {
        for k in 0..v.len() {
            if v[k] < min[k] {
                min[k] = v[k];
            }
            if v[k] > max[k] {
                max[k] = v[k];
            }
        }
    }
    (min, max)
}

/// Why a mesh is not one the realm takes, the first reason, or None.
pub fn poi_mesh_error(m: &PoiMesh) -> Option<&'static str> {
    let v = m.positions.len() / 3;
    if !m.positions.len().is_multiple_of(3) || v < 3 {
        return Some("vertices");
    }
    if v > LIMIT_VERTICES {
        return Some("too-many-vertices");
    }
    if m.normals.len() != v * 3 || m.uvs.len() != v * 2 {
        return Some("attribute-length");
    }
    let i = m.indices.len();
    if i < 3 || !i.is_multiple_of(3) {
        return Some("indices");
    }
    if i > LIMIT_INDICES {
        return Some("too-many-indices");
    }
    if m.submeshes.is_empty() {
        return Some("submeshes");
    }
    if m.submeshes.len() > LIMIT_SUBMESHES {
        return Some("too-many-submeshes");
    }
    let mut at = 0usize;
    for &(start, count) in &m.submeshes {
        if start as usize != at || count == 0 || !count.is_multiple_of(3) {
            return Some("submesh-run");
        }
        at += count as usize;
    }
    if at != i {
        return Some("submesh-run");
    }
    if m.positions.iter().chain(&m.normals).chain(&m.uvs).any(|x| !x.is_finite()) {
        return Some("not-finite");
    }
    if m.positions.iter().any(|x| x.abs() > LIMIT_EXTENT) {
        return Some("too-large");
    }
    if m.indices.iter().any(|&x| x as usize >= v) {
        return Some("index-range");
    }
    None
}

fn index_bytes(i: usize, wide: bool) -> usize {
    let n = i * if wide { 4 } else { 2 };
    n + (4 - n % 4) % 4
}

/// The mesh as bytes, or the reason the realm would refuse it.
pub fn encode_poi_mesh(m: &PoiMesh) -> Result<Vec<u8>, &'static str> {
    if let Some(why) = poi_mesh_error(m) {
        return Err(why);
    }
    let (v, i) = (m.positions.len() / 3, m.indices.len());
    let wide = v > 65535 || m.wide;
    let size = HEADER_BYTES + m.submeshes.len() * 8 + v * 32 + index_bytes(i, wide);
    if size > LIMIT_BYTES {
        return Err("too-many-bytes");
    }
    let mut b = Vec::with_capacity(size);
    let (min, max) = mesh_box_of(&m.positions);
    b.extend(POI_MESH_MAGIC.to_le_bytes());
    b.extend(POI_MESH_VERSION.to_le_bytes());
    b.extend((if wide { FLAG_U32 } else { 0 }).to_le_bytes());
    b.extend((v as u32).to_le_bytes());
    b.extend((i as u32).to_le_bytes());
    b.extend((m.submeshes.len() as u16).to_le_bytes());
    b.extend(0u16.to_le_bytes());
    for x in min.iter().chain(&max) {
        b.extend(x.to_le_bytes());
    }
    for &(start, count) in &m.submeshes {
        b.extend(start.to_le_bytes());
        b.extend(count.to_le_bytes());
    }
    for x in m.positions.iter().chain(&m.normals).chain(&m.uvs) {
        b.extend(x.to_le_bytes());
    }
    for &x in &m.indices {
        if wide {
            b.extend(x.to_le_bytes());
        } else {
            b.extend((x as u16).to_le_bytes());
        }
    }
    b.resize(size, 0);
    Ok(b)
}

/// The mesh these bytes hold, or why not: a short file, a wrong magic or version, lengths the header does not account
/// for, bounds that disagree with the positions, or anything [`poi_mesh_error`] refuses.
pub fn decode_poi_mesh(bytes: &[u8]) -> Result<PoiMesh, &'static str> {
    if bytes.len() < HEADER_BYTES {
        return Err("short");
    }
    if bytes.len() > LIMIT_BYTES {
        return Err("too-many-bytes");
    }
    let u16_at = |o: usize| u16::from_le_bytes([bytes[o], bytes[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
    let f32_at = |o: usize| f32::from_bits(u32_at(o));
    if u32_at(0) != POI_MESH_MAGIC {
        return Err("magic");
    }
    if u16_at(4) != POI_MESH_VERSION {
        return Err("version");
    }
    let flags = u16_at(6);
    if flags & !FLAG_U32 != 0 {
        return Err("flags");
    }
    let (v, i, s) = (u32_at(8) as usize, u32_at(12) as usize, u16_at(16) as usize);
    if v > LIMIT_VERTICES {
        return Err("too-many-vertices");
    }
    if i > LIMIT_INDICES {
        return Err("too-many-indices");
    }
    if s > LIMIT_SUBMESHES {
        return Err("too-many-submeshes");
    }
    let wide = flags & FLAG_U32 != 0;
    if bytes.len() != HEADER_BYTES + s * 8 + v * 32 + index_bytes(i, wide) {
        return Err("length");
    }
    let bounds_min = [f32_at(20), f32_at(24), f32_at(28)];
    let bounds_max = [f32_at(32), f32_at(36), f32_at(40)];
    let submeshes = (0..s).map(|k| (u32_at(HEADER_BYTES + k * 8), u32_at(HEADER_BYTES + k * 8 + 4))).collect();
    let mut at = HEADER_BYTES + s * 8;
    let mut floats = |n: usize| {
        let out: Vec<f32> = (0..n).map(|k| f32_at(at + k * 4)).collect();
        at += n * 4;
        out
    };
    let (positions, normals, uvs) = (floats(v * 3), floats(v * 3), floats(v * 2));
    let indices = (0..i).map(|k| if wide { u32_at(at + k * 4) } else { u32::from(u16_at(at + k * 2)) }).collect();
    let mesh = PoiMesh { positions, normals, uvs, indices, wide, submeshes, bounds_min, bounds_max };
    if let Some(why) = poi_mesh_error(&mesh) {
        return Err(why);
    }
    let (min, max) = mesh_box_of(&mesh.positions);
    // Written as the bounds agreeing, so NaN bounds fail.
    for k in 0..3 {
        let near = |a: f32, b: f32| (f64::from(a) - f64::from(b)).abs() <= 1e-3;
        if !(near(min[k], bounds_min[k]) && near(max[k], bounds_max[k])) {
            return Err("bounds");
        }
    }
    Ok(mesh)
}
