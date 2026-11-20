//! ARCH3D.BSA mesh reader, ported from `src/formats/arch3dFile.js` and `src/formats/faceUVTool.js` (DFU's
//! Arch3dFile.cs and FaceUVTool.cs). A mesh comes out as DFMesh does: submeshes grouped by texture, each plane a
//! triangle fan of points with positions and normals divided by 256 and UVs by 16.
//!
//! Kept from the JS: the patch table (`arch3d_patch.rs`) is laid on each record's copy before parsing; the bounding
//! box starts at 0, so it always spans the origin; UVs unpack only on a plane's first 3 points and only for ids below
//! 905; v2.5 meshes multiply point offsets by 3; the fixed decomposition buffers (16 corners, 32 textures, 512 planes
//! a submesh, 16 points a plane, 24 UV slots) fail the record on overflow, as does a zero-length edge. The corner
//! buffer is shared scratch, as in DFU: a plane with under 3 corners reads earlier leftovers. Maths is f64, as in JS.

use crate::{
    arch3d_patch::ARCH3D_PATCH,
    bsa::{BsaFile, NUMBER_RECORD},
    le::{i16_at, i32_at, record_clamped, u16_at, u32_at, u8_at},
    FormatError, Result,
};
use std::collections::HashMap;

const CORNER_BUFFER_LENGTH: usize = 16;
const UNIQUE_TEXTURE_BUFFER_LENGTH: usize = 32;
const PLANE_BUFFER_LENGTH: usize = 512;
const POINT_BUFFER_LENGTH: usize = 16;
const CALCULATED_UV_BUFFER_LENGTH: usize = 24;
const POINT_DIVISOR: f64 = 256.0;
const TEXTURE_DIVISOR: f64 = 16.0;

/// How a plane's UVs were made (UV_GENERATION_METHODS).
pub const UV_UNKNOWN: u32 = 0;
pub const UV_TRIANGLE_ONLY: u32 = 1;
pub const UV_MODIFIED_MATRIX_GENERATOR: u32 = 2;

/// One fan point: position and normal in native units / 256, UV in texels (/ 16).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub nx: f32,
    pub ny: f32,
    pub nz: f32,
    pub u: f32,
    pub v: f32,
}

/// A plane as a triangle fan: triangles (0, i, i + 1) for i in 1..points.len() - 1.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plane {
    pub points: Vec<Point>,
    /// `UV_TRIANGLE_ONLY`, `UV_MODIFIED_MATRIX_GENERATOR` or `UV_UNKNOWN` (the UV solve found no matrix).
    pub uv_generation_method: u32,
}

/// The planes that share one texture (archive is the TEXTURE.### number, record the image in it).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SubMesh {
    pub texture_archive: u32,
    pub texture_record: u32,
    pub total_triangles: u32,
    pub planes: Vec<Plane>,
}

/// A decoded ARCH3D mesh (DFMesh).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub object_id: u32,
    pub radius: f32,
    pub size: [f32; 3],
    pub centre: [f32; 3],
    pub total_vertices: u32,
    pub total_triangles: u32,
    pub sub_meshes: Vec<SubMesh>,
}

/// A native point while parsing (f64, as the JS numbers are).
#[derive(Clone, Copy)]
struct Raw {
    x: f64,
    y: f64,
    z: f64,
    nx: f64,
    ny: f64,
    nz: f64,
    u: f64,
    v: f64,
}

/// UVunpack: a packed coordinate lies outside -14335..14335 (-7168 is the one known exception).
pub fn uv_unpack(u: i32) -> i32 {
    if u > -14336 && u < 14336 && u != -7168 {
        return u;
    }
    let next_mult = (((u - 1) >> 13) + 1) << 13;
    let prev_mult = next_mult - 8192;
    let mult = if u - prev_mult < next_mult - u { prev_mult } else { next_mult };
    u - mult
}

/// ARCH3D.BSA over borrowed bytes. `mesh` takes `&mut self` for the scratch corner buffer DFU shares across records.
pub struct Arch3dFile<'a> {
    bytes: &'a [u8],
    bsa: BsaFile<'a>,
    patch: HashMap<usize, Vec<(usize, &'static [u8])>>,
    corner_buffer: [Option<usize>; CORNER_BUFFER_LENGTH],
    /// The last mesh decoded: the JS hands it back on a repeat ask rather than decoding with newer scratch.
    last: Option<(usize, Mesh)>,
}

impl<'a> Arch3dFile<'a> {
    pub const FILENAME: &'static str = "ARCH3D.BSA";

    pub fn new(bytes: &'a [u8]) -> Result<Self> {
        let bsa = BsaFile::new(bytes)?;
        if bsa.directory_type() != NUMBER_RECORD {
            return Err(FormatError("ARCH3D.BSA must have a NumberRecord directory.".into()));
        }
        let patch = index_patch(&bsa);
        Ok(Self { bytes, bsa, patch, corner_buffer: [None; CORNER_BUFFER_LENGTH], last: None })
    }

    pub fn count(&self) -> usize {
        self.bsa.count()
    }

    /// The model id of a record (0 out of range).
    pub fn record_id(&self, record: usize) -> u32 {
        self.bsa.entries().get(record).and_then(|e| e.id).unwrap_or(0)
    }

    /// The record holding model `id`.
    pub fn record_index(&self, id: u32) -> Option<usize> {
        self.bsa.entries().iter().position(|e| e.id == Some(id))
    }

    /// Decodes a record into a mesh; an error where the JS `getMesh` hands back its empty mesh.
    pub fn mesh(&mut self, record: usize) -> Result<Mesh> {
        if let Some((r, m)) = &self.last {
            if *r == record {
                return Ok(m.clone());
            }
        }
        let e = self.bsa.entries().get(record).ok_or_else(|| FormatError(format!("No ARCH3D record {record}.")))?;
        let mut bytes = record_clamped(self.bytes, e).to_vec();
        for &(at, data) in self.patch.get(&record).map(Vec::as_slice).unwrap_or_default() {
            for (i, &b) in data.iter().enumerate() {
                if let Some(slot) = bytes.get_mut(at + i) {
                    *slot = b;
                }
            }
        }
        let object_id = self.record_id(record);
        let mesh = self.decode(&bytes, object_id)?;
        self.last = Some((record, mesh.clone()));
        Ok(mesh)
    }

    fn decode(&mut self, b: &[u8], object_id: u32) -> Result<Mesh> {
        // Header.
        let version: Vec<u8> = b.iter().take(4).take_while(|&&c| c != 0).copied().collect();
        let plane_count = i32_at(b, 8)?;
        let radius = u32_at(b, 12)?;
        let point_list_offset = i32_at(b, 48)? as i64;
        let normal_list_offset = i32_at(b, 52)? as i64;
        let plane_list_offset = i32_at(b, 60)? as i64;
        let point_scale = match &version[..] {
            b"v2.7" | b"v2.6" => Some(1),
            b"v2.5" => Some(3),
            _ => None,
        };
        let at = |p: i64| usize::try_from(p).map_err(|_| FormatError(format!("Offset {p} is before the record.")));

        // Planes.
        let mut textures: Vec<(u32, u32)> = Vec::new();
        let mut planes: Vec<((u32, u32), Vec<Raw>)> = Vec::new();
        let (mut normal_pos, mut pos) = (normal_list_offset, plane_list_offset);
        let (mut min, mut max) = ([0i32; 3], [0i32; 3]);
        let mut size = [0f64; 3];
        if plane_count < 0 {
            return Err(FormatError("Invalid array length".into())); // new Array(planeCount) throws
        }
        for _ in 0..plane_count {
            let point_count = u8_at(b, at(pos)?)? as usize;
            let texture = u16_at(b, at(pos + 2)?)? as u32;
            pos += 8;
            let n = [i32_at(b, at(normal_pos)?)?, i32_at(b, at(normal_pos + 4)?)?, i32_at(b, at(normal_pos + 8)?)?];
            normal_pos += 12;
            let tex = (texture >> 7, texture & 0x7f);
            if !textures.contains(&tex) {
                if textures.len() >= UNIQUE_TEXTURE_BUFFER_LENGTH {
                    return Err(FormatError("uniqueTextureBuffer overflow".into()));
                }
                textures.push(tex);
            }
            let mut points = Vec::with_capacity(point_count);
            for point in 0..point_count {
                let offset = i32_at(b, at(pos)?)? as i64;
                let mut u = i16_at(b, at(pos + 4)?)? as i32;
                let mut v = i16_at(b, at(pos + 6)?)? as i32;
                pos += 8;
                if point < 3 && object_id < 905 {
                    u = uv_unpack(u);
                    v = uv_unpack(v);
                }
                let p = at(point_list_offset + point_scale.map_or(0, |s| offset * s))?;
                let xyz = [i32_at(b, p)?, i32_at(b, p + 4)?, i32_at(b, p + 8)?];
                for k in 0..3 {
                    min[k] = min[k].min(xyz[k]);
                    max[k] = max[k].max(xyz[k]);
                }
                let f = |i: i32| i as f64;
                points.push(Raw {
                    x: f(xyz[0]),
                    y: f(xyz[1]),
                    z: f(xyz[2]),
                    nx: f(n[0]),
                    ny: f(n[1]),
                    nz: f(n[2]),
                    u: f(u),
                    v: f(v),
                });
            }
            planes.push((tex, points));
            // size is recomputed per plane, as DFU does; it stays 0 for a mesh with no planes
            size = std::array::from_fn(|k| max[k] as f64 / POINT_DIVISOR - min[k] as f64 / POINT_DIVISOR);
        }

        // Decompose into submeshes by texture.
        let mut subs: Vec<SubMesh> = textures
            .iter()
            .map(|&(a, r)| SubMesh { texture_archive: a, texture_record: r, ..Default::default() })
            .collect();
        for (tex, mut points) in planes {
            let sm = textures
                .iter()
                .position(|&t| t == tex)
                .ok_or_else(|| FormatError("GetSubMesh() index not found.".into()))?;
            if subs[sm].planes.len() >= PLANE_BUFFER_LENGTH {
                return Err(FormatError("planeBuffer overflow".into()));
            }
            let plane = if points.len() > 3 { self.variable_plane(&mut points)? } else { triangle_plane(&mut points)? };
            subs[sm].planes.push(plane);
        }
        let mut mesh = Mesh {
            object_id,
            radius: (radius as f64 / POINT_DIVISOR) as f32,
            size: size.map(|s| s as f32),
            centre: size.map(|s| (s / 2.0) as f32),
            ..Default::default()
        };
        for sm in &mut subs {
            for p in &sm.planes {
                mesh.total_vertices += p.points.len() as u32;
                sm.total_triangles += p.points.len() as u32 - 2;
            }
            mesh.total_triangles += sm.total_triangles;
        }
        mesh.sub_meshes = subs;
        Ok(mesh)
    }

    /// WriteVariablePlane: an N-point plane reduced to its corners, UVs solved over the plane.
    fn variable_plane(&mut self, points: &mut [Raw]) -> Result<Plane> {
        let corner_count = self.corner_points(points)?;
        let mut plane = Plane::default();
        if let Some(uvs) = face_uv_coordinates(points)? {
            for (p, (u, v)) in points.iter_mut().zip(uvs) {
                p.u = u;
                p.v = v;
            }
            plane.uv_generation_method = UV_MODIFIED_MATRIX_GENERATOR;
        }
        for k in 0..corner_count.max(3) {
            let p = self.corner_buffer[k]
                .and_then(|i| points.get(i))
                .ok_or_else(|| FormatError("A plane's corner is not one of its points.".into()))?;
            write_point(&mut plane, p)?;
        }
        Ok(plane)
    }

    /// GetCornerPoints: a point whose two following edges turn by more than 0.001 rad is a corner.
    fn corner_points(&mut self, pts: &[Raw]) -> Result<usize> {
        let n = pts.len();
        let mut count = 0;
        for point in 0..n {
            let (a, b, c, corner) = if point + 2 < n {
                (pts[point], pts[point + 1], pts[point + 2], point + 1)
            } else if point + 1 < n {
                (pts[point], pts[point + 1], pts[0], point + 1)
            } else {
                (pts[point], pts[0], pts[1], 0)
            };
            let l0 = [b.x - a.x, b.y - a.y, b.z - a.z];
            let l1 = [c.x - a.x, c.y - a.y, c.z - a.z];
            let m0 = (l0[0] * l0[0] + l0[1] * l0[1] + l0[2] * l0[2]).sqrt();
            let m1 = (l1[0] * l1[0] + l1[1] * l1[1] + l1[2] * l1[2]).sqrt();
            if m0 == 0.0 || m1 == 0.0 {
                return Err(FormatError("Can not normalize a vector when it's magnitude is zero".into()));
            }
            let angle = ((l0[0] * l1[0] + l0[1] * l1[1] + l0[2] * l1[2]) / (m0 * m1)).acos();
            if angle > 0.001 {
                if count >= CORNER_BUFFER_LENGTH {
                    return Err(FormatError("cornerPointBuffer overflow".into()));
                }
                self.corner_buffer[count] = Some(corner);
                count += 1;
            }
        }
        Ok(count)
    }
}

/// WritePlane for a triangle: points 1 and 2 hold UV deltas from the point before.
fn triangle_plane(points: &mut [Raw]) -> Result<Plane> {
    if points.len() < 3 {
        return Err(FormatError("A plane has fewer than 3 points.".into()));
    }
    points[1].u += points[0].u;
    points[1].v += points[0].v;
    points[2].u += points[1].u;
    points[2].v += points[1].v;
    let mut plane = Plane { points: Vec::new(), uv_generation_method: UV_TRIANGLE_ONLY };
    for p in &points[..3] {
        write_point(&mut plane, p)?;
    }
    Ok(plane)
}

fn write_point(plane: &mut Plane, p: &Raw) -> Result<()> {
    if plane.points.len() >= POINT_BUFFER_LENGTH {
        return Err(FormatError("pointBuffer overflow".into()));
    }
    let d = |x: f64| (x / POINT_DIVISOR) as f32;
    let t = |x: f64| (x / TEXTURE_DIVISOR) as f32;
    plane.points.push(Point {
        x: d(p.x),
        y: d(p.y),
        z: d(p.z),
        nx: d(p.nx),
        ny: d(p.ny),
        nz: d(p.nz),
        u: t(p.u),
        v: t(p.v),
    });
    Ok(())
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// ComputeFaceUVCoordinates: absolute UVs for every point of an N-point face, or `None` on a singular matrix.
fn face_uv_coordinates(pts: &[Raw]) -> Result<Option<Vec<(f64, f64)>>> {
    if pts.len() > CALCULATED_UV_BUFFER_LENGTH {
        return Err(FormatError("calculatedUVBuffer overflow".into()));
    }
    let p = |i: usize| [pts[i].x, pts[i].y, pts[i].z];
    let (p0, p1, p2) = (p(0), p(1), p(2));
    let v0 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let mut v1 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let k = dot(v1, v0) / dot(v0, v0);
    v1 = [v1[0] - v0[0] * k, v1[1] - v0[1] * k, v1[2] - v0[2] * k];
    let (m0, m1) = (dot(v0, v0).sqrt(), dot(v1, v1).sqrt());
    if m0 == 0.0 || m1 == 0.0 {
        return Err(FormatError("Can not normalize a vector when it's magnitude is zero".into()));
    }
    // DFU's Vector3.Normalize multiplies by 1 / magnitude; x * (1 / m) is not always x / m.
    let (i0, i1) = (1.0 / m0, 1.0 / m1);
    let n0 = [v0[0] * i0, v0[1] * i0, v0[2] * i0];
    let n1 = [v1[0] * i1, v1[1] * i1, v1[2] * i1];
    let x = [dot(p0, n0).trunc(), dot(p1, n0).trunc(), dot(p2, n0).trunc()];
    let y = [dot(p0, n1).trunc(), dot(p1, n1).trunc(), dot(p2, n1).trunc()];
    let su = [pts[0].u, pts[1].u + pts[0].u, pts[2].u + pts[1].u + pts[0].u];
    let sv = [pts[0].v, pts[1].v + pts[0].v, pts[2].v + pts[1].v + pts[0].v];

    // U = AX + BY + D, solved through the inverted XY matrix.
    let det = x[0] * y[1] + y[0] * x[2] + x[1] * y[2] - y[1] * x[2] - y[0] * x[1] - x[0] * y[2];
    if det == 0.0 {
        return Ok(None);
    }
    let xi = [(y[1] - y[2]) / det, (-x[1] + x[2]) / det, (x[1] * y[2] - x[2] * y[1]) / det];
    let yi = [(-y[0] + y[2]) / det, (x[0] - x[2]) / det, (-x[0] * y[2] + x[2] * y[0]) / det];
    let zi = [(y[0] - y[1]) / det, (-x[0] + x[1]) / det, (x[0] * y[1] - x[1] * y[0]) / det];
    let m = |s: [f64; 3], c: usize| s[0] * xi[c] + s[1] * yi[c] + s[2] * zi[c];
    let (ua, ub, ud) = (m(su, 0), m(su, 1), m(su, 2));
    let (va, vb, vd) = (m(sv, 0), m(sv, 1), m(sv, 2));

    Ok(Some(
        (0..pts.len())
            .map(|i| match i {
                0 => (su[0], sv[0]),
                1 => (su[1], sv[1]),
                2 => (su[2], sv[2]),
                _ => {
                    let q = p(i);
                    let (px, py) = (dot(q, n0).trunc(), dot(q, n1).trunc());
                    ((px * ua + py * ub + ud).trunc(), (px * va + py * vb + vd).trunc())
                }
            })
            .collect(),
    ))
}

/// The patch table keyed by record: (offset in the record, bytes). An entry crossing a record edge is split at it;
/// a byte no record holds is dropped.
fn index_patch(bsa: &BsaFile) -> HashMap<usize, Vec<(usize, &'static [u8])>> {
    let entries = bsa.entries();
    let record_at = |pos: i64| -> Option<usize> {
        let (mut lo, mut hi) = (0i64, entries.len() as i64 - 1);
        while lo <= hi {
            let mid = (lo + hi) / 2;
            let e = &entries[mid as usize];
            let start = e.position as i64;
            if pos < start {
                hi = mid - 1;
            } else if pos >= start + e.size as i64 {
                lo = mid + 1;
            } else {
                return Some(mid as usize);
            }
        }
        None
    };
    let mut by_record: HashMap<usize, Vec<(usize, &'static [u8])>> = HashMap::new();
    for &(offset, data) in ARCH3D_PATCH {
        let mut i = 0;
        while i < data.len() {
            let pos = (offset + i) as i64;
            let Some(r) = record_at(pos) else {
                i += 1;
                continue;
            };
            let start = entries[r].position as i64;
            let n = ((data.len() - i) as i64).min(start + entries[r].size as i64 - pos) as usize;
            by_record.entry(r).or_default().push(((pos - start) as usize, &data[i..i + n]));
            i += n;
        }
    }
    by_record
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unpacks_only_packed_coordinates() {
        assert_eq!(uv_unpack(100), 100);
        assert_eq!(uv_unpack(-7168), 1024);
        assert_eq!(uv_unpack(16384 + 5), 5);
        assert_eq!(uv_unpack(-16384 - 5), -5);
    }
}
