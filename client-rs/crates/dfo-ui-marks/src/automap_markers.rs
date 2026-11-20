//! The automap's beacons and marker meshes, ported from `src/ui/automap/automapMarkers.js` (DFU Automap.cs's
//! SetupBeacons): the player's and the pivot's rays, the pivot's two curved arrows, the entrance's ray and cube,
//! the user notes' diamonds and the teleporters' portals and their joining rod. Each is a small model built in the
//! shape the dungeon's own models take (positions, normals, uvs, indices, one sub-mesh naming a 1x1 solid colour in
//! the `amap` archive), placed by a row's matrix, so the automap's existing draw path draws them.
//!
//! The pick (which marker a ray hits, src/systems/automap/automapPick.js) and the notes' store are the automap's rules, not here.

/// A column-major 4x4 matrix, as src/world/mat4.js keeps it.
pub type Mat4 = [f64; 16];

/// `MARKER_TEX`: the 1x1 textures' records.
pub mod tex {
    pub const PLAYER: &str = "beaconPlayer";
    pub const PIVOT: &str = "beaconPivot";
    pub const ENTRANCE: &str = "beaconEntrance";
    pub const NOTE: &str = "noteMarker";
    pub const PORTAL_ENTRANCE: &str = "portalEntrance";
    pub const PORTAL_EXIT: &str = "portalExit";
    pub const CONNECTION: &str = "portalConnection";
}

/// `BEACON_COLOURS` (RGBA 0..1).
pub mod colour {
    pub const PLAYER: [f64; 4] = [1.0, 0.0, 0.0, 0.5];
    pub const PIVOT: [f64; 4] = [0.0, 0.0, 1.0, 0.5];
    pub const ENTRANCE_RAY: [f64; 4] = [0.0, 1.0, 0.0, 0.75];
    pub const ENTRANCE_CUBE: [f64; 4] = [0.0, 1.0, 0.0, 1.0];
    pub const NOTE: [f64; 4] = [1.0, 0.55, 0.0, 1.0];
    pub const PORTAL_ENTRANCE: [f64; 4] = [0.513, 0.4, 1.0, 1.0];
    pub const PORTAL_EXIT: [f64; 4] = [0.355, 0.279, 0.7, 1.0];
    pub const CONNECTION: [f64; 4] = [0.43, 0.34, 0.85, 1.0];
}

/// src/systems/automap/automapPick.js `MARKER_NAMES`: the names the pick answers by.
pub mod names {
    pub const PLAYER_ARROW: &str = "PlayerMarkerArrow";
    pub const PLAYER_BEACON: &str = "BeaconPlayerPosition";
    pub const PIVOT_BEACON: &str = "BeaconRotationPivotAxis";
    pub const ROTATE_ARROW: &str = "CurvedArrow";
    pub const ENTRANCE_RAY: &str = "BeaconEntrancePositionMarker";
    pub const ENTRANCE_CUBE: &str = "CubeEntrancePositionMarker";
    pub const PORTAL: &str = "PortalMarker";
    /// src/systems/automap/automap.js `USER_NOTE_MARKER_PREFIX`.
    pub const NOTE_PREFIX: &str = "UserNoteMarker_";
}

/// `colour32`: a colour as the 1x1 texel's ABGR word, alpha always opaque.
pub fn colour32(c: [f64; 4]) -> u32 {
    let b8 = |f: f64| (f * 255.0).floor().clamp(0.0, 255.0) as u32;
    (255 << 24) | (b8(c[2]) << 16) | (b8(c[1]) << 8) | b8(c[0])
}

/// `MARKER_TEXELS`: each texture's texel.
pub fn marker_texel(record: &str) -> Option<u32> {
    Some(match record {
        tex::PLAYER => 0xff0000ff,
        tex::PIVOT => 0xffff0000,
        tex::ENTRANCE => 0xff00ff00,
        tex::NOTE => colour32(colour::NOTE),
        tex::PORTAL_ENTRANCE => colour32(colour::PORTAL_ENTRANCE),
        tex::PORTAL_EXIT => colour32(colour::PORTAL_EXIT),
        tex::CONNECTION => colour32(colour::CONNECTION),
        _ => return None,
    })
}

/// `BEACON_SCALES`.
pub mod scale {
    pub const PLAYER: [f64; 3] = [0.3, 50.0, 0.3];
    pub const PIVOT: [f64; 3] = [0.15, 50.2, 0.15];
    pub const ROTATE_ARROW: [f64; 3] = [0.15, 0.0005, 0.15];
    pub const ENTRANCE_RAY: [f64; 3] = [0.3, 50.0, 0.3];
    pub const ENTRANCE_CUBE: [f64; 3] = [0.8, 0.8, 0.8];
    pub const NOTE: [f64; 3] = [0.6, 0.6, 0.6];
    pub const PORTAL: [f64; 3] = [2.0, 0.1, 1.0];
}
pub const PORTAL_MARKER_LOCAL_EULER: [f64; 3] = [0.0, 90.0, 90.0];
pub const PORTAL_PARENT_YAW_OFFSET: f64 = 90.0;
pub const CONNECTION_RADIUS_SCALE: f64 = 0.2;
/// `ROTATE_ARROW_LOCAL`: the two arrows' places about the pivot, and their yaws.
pub const ROTATE_ARROW_LOCAL: [([f64; 3], f64); 2] = [([2.0, -0.02, -2.0], 0.0), ([-2.0, -0.02, 2.0], 180.0)];

/// A marker model: one sub-mesh of the `amap` archive's `texture_record`.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerModel {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub texture_record: &'static str,
    pub bounds: ([f64; 3], [f64; 3]),
}

fn finish(positions: Vec<f64>, normals: Vec<f64>, indices: Vec<u32>, record: &'static str) -> MarkerModel {
    let p: Vec<f32> = positions.iter().map(|&v| v as f32).collect();
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for v in p.chunks(3) {
        for a in 0..3 {
            lo[a] = lo[a].min(v[a] as f64);
            hi[a] = hi[a].max(v[a] as f64);
        }
    }
    let uvs = vec![0.5f32; p.len() / 3 * 2];
    MarkerModel {
        positions: p,
        normals: normals.iter().map(|&v| v as f32).collect(),
        uvs,
        indices,
        texture_record: record,
        bounds: (lo, hi),
    }
}

/// `buildCylinderModel`: a unit cylinder (radius 0.5, y -1..1), its sides then its caps.
pub fn build_cylinder(record: &'static str, sides: usize) -> MarkerModel {
    let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    let mut push = |p: [f64; 3], n: [f64; 3]| {
        pos.extend(p);
        nrm.extend(n);
        (pos.len() / 3 - 1) as u32
    };
    let ang = |i: usize| (i as f64 / sides as f64) * std::f64::consts::PI * 2.0;
    let (mut bot, mut top) = (Vec::new(), Vec::new());
    for i in 0..sides {
        let a = ang(i);
        let (cx, cz) = (a.cos() * 0.5, a.sin() * 0.5);
        bot.push(push([cx, -1.0, cz], [a.cos(), 0.0, a.sin()]));
        top.push(push([cx, 1.0, cz], [a.cos(), 0.0, a.sin()]));
    }
    for i in 0..sides {
        let j = (i + 1) % sides;
        idx.extend([bot[i], top[j], bot[j], bot[i], top[i], top[j]]);
    }
    let (mut cap_top, mut cap_bot) = (Vec::new(), Vec::new());
    for i in 0..sides {
        let a = ang(i);
        let (cx, cz) = (a.cos() * 0.5, a.sin() * 0.5);
        cap_top.push(push([cx, 1.0, cz], [0.0, 1.0, 0.0]));
        cap_bot.push(push([cx, -1.0, cz], [0.0, -1.0, 0.0]));
    }
    for i in 1..sides.saturating_sub(1) {
        idx.extend([cap_top[0], cap_top[i + 1], cap_top[i]]);
        idx.extend([cap_bot[0], cap_bot[i], cap_bot[i + 1]]);
    }
    finish(pos, nrm, idx, record)
}

/// `buildCubeModel`: a unit cube about the origin, one quad a face.
pub fn build_cube(record: &'static str) -> MarkerModel {
    const FACES: [([f64; 3], [[f64; 3]; 4]); 6] = [
        ([1.0, 0.0, 0.0], [[0.5, -0.5, 0.5], [0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5]]),
        ([-1.0, 0.0, 0.0], [[-0.5, -0.5, -0.5], [-0.5, -0.5, 0.5], [-0.5, 0.5, 0.5], [-0.5, 0.5, -0.5]]),
        ([0.0, 1.0, 0.0], [[-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.5, -0.5], [-0.5, 0.5, -0.5]]),
        ([0.0, -1.0, 0.0], [[-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5], [-0.5, -0.5, 0.5]]),
        ([0.0, 0.0, 1.0], [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]]),
        ([0.0, 0.0, -1.0], [[0.5, -0.5, -0.5], [-0.5, -0.5, -0.5], [-0.5, 0.5, -0.5], [0.5, 0.5, -0.5]]),
    ];
    let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for (n, quad) in FACES {
        let base = (pos.len() / 3) as u32;
        for v in quad {
            pos.extend(v);
            nrm.extend(n);
        }
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    finish(pos, nrm, idx, record)
}

/// `buildCurvedArrowModel`: a flat bent band (radius 0.3..0.45, 25..145 degrees) with a head, both sides.
pub fn build_curved_arrow(record: &'static str, segments: usize) -> MarkerModel {
    let (r_out, r_in) = (0.45, 0.3);
    let (a0, a1) = (25f64.to_radians(), 145f64.to_radians());
    let at = |r: f64, a: f64| [a.cos() * r, 0.0, a.sin() * r];
    let ring: Vec<_> = (0..=segments)
        .map(|i| {
            let a = a0 + (a1 - a0) * (i as f64 / segments as f64);
            (at(r_in, a), at(r_out, a))
        })
        .collect();
    let a_head = a1 + 22f64.to_radians();
    let mut tris = Vec::new();
    for i in 0..segments {
        let ((i0, o0), (i1, o1)) = (ring[i], ring[i + 1]);
        tris.push([i0, o0, o1]);
        tris.push([i0, o1, i1]);
    }
    tris.push([at(r_in - 0.09, a1), at(r_out + 0.09, a1), at((r_in + r_out) / 2.0, a_head)]);
    let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for [a, b, c] in tris {
        let base = (pos.len() / 3) as u32;
        for v in [a, b, c] {
            pos.extend(v);
            nrm.extend([0.0, 1.0, 0.0]);
        }
        for v in [a, c, b] {
            pos.extend(v);
            nrm.extend([0.0, -1.0, 0.0]);
        }
        idx.extend(base..base + 6);
    }
    finish(pos, nrm, idx, record)
}

/// `buildDiamondModel`: a square bipyramid, unit tall each way, flat-shaded.
pub fn build_diamond(record: &'static str) -> MarkerModel {
    let (p0, p1, p2, p3): ([f64; 3], [f64; 3], [f64; 3], [f64; 3]) =
        ([0.5, 0.0, -0.5], [-0.5, 0.0, -0.5], [-0.5, 0.0, 0.5], [0.5, 0.0, 0.5]);
    let (s1, s2) = ([0.0, 1.0, 0.0], [0.0, -1.0, 0.0]);
    let tris = [
        [p0, p1, s1],
        [p1, p2, s1],
        [p2, p3, s1],
        [p3, p0, s1],
        [p1, p0, s2],
        [p2, p1, s2],
        [p3, p2, s2],
        [p0, p3, s2],
    ];
    let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for [a, b, c] in tris {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [u[2] * v[1] - u[1] * v[2], u[0] * v[2] - u[2] * v[0], u[1] * v[0] - u[0] * v[1]];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let l = if l == 0.0 { 1.0 } else { l };
        let base = (pos.len() / 3) as u32;
        for p in [a, b, c] {
            pos.extend(p);
            nrm.extend(n.map(|x| x / l));
        }
        idx.extend([base, base + 1, base + 2]);
    }
    finish(pos, nrm, idx, record)
}

/// `markerModels`' keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelKey {
    /// The player's own arrow (the automap's model, not built here).
    PlayerArrow,
    CylinderPlayer,
    CylinderPivot,
    CylinderEntrance,
    CubeEntrance,
    CurvedArrow,
    DiamondNote,
    CylinderPortalEntrance,
    CylinderPortalExit,
    CylinderConnection,
}

/// `markerModels`: the model for a key (`None` for the player's arrow).
pub fn marker_model(k: ModelKey) -> Option<MarkerModel> {
    Some(match k {
        ModelKey::PlayerArrow => return None,
        ModelKey::CylinderPlayer => build_cylinder(tex::PLAYER, 20),
        ModelKey::CylinderPivot => build_cylinder(tex::PIVOT, 20),
        ModelKey::CylinderEntrance => build_cylinder(tex::ENTRANCE, 20),
        ModelKey::CubeEntrance => build_cube(tex::ENTRANCE),
        ModelKey::CurvedArrow => build_curved_arrow(tex::PIVOT, 12),
        ModelKey::DiamondNote => build_diamond(tex::NOTE),
        ModelKey::CylinderPortalEntrance => build_cylinder(tex::PORTAL_ENTRANCE, 20),
        ModelKey::CylinderPortalExit => build_cylinder(tex::PORTAL_EXIT, 20),
        ModelKey::CylinderConnection => build_cylinder(tex::CONNECTION, 20),
    })
}

/// src/world/mat4.js `trs`: translation x rotation (Unity's ZXY euler, degrees) x scale.
pub fn trs(t: [f64; 3], r_deg: [f64; 3], s: [f64; 3]) -> Mat4 {
    let [rx, ry, rz] = r_deg.map(f64::to_radians);
    let (cx, sxn, cy, syn, cz, szn) = (rx.cos(), rx.sin(), ry.cos(), ry.sin(), rz.cos(), rz.sin());
    let r00 = cy * cz + syn * sxn * szn;
    let r01 = -cy * szn + syn * sxn * cz;
    let r02 = syn * cx;
    let r10 = cx * szn;
    let r11 = cx * cz;
    let r12 = -sxn;
    let r20 = -syn * cz + cy * sxn * szn;
    let r21 = syn * szn + cy * sxn * cz;
    let r22 = cy * cx;
    #[rustfmt::skip]
    let m = [
        r00 * s[0], r10 * s[0], r20 * s[0], 0.0,
        r01 * s[1], r11 * s[1], r21 * s[1], 0.0,
        r02 * s[2], r12 * s[2], r22 * s[2], 0.0,
        t[0], t[1], t[2], 1.0,
    ];
    m
}

/// src/world/mat4.js `multiply`.
pub fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            r[col * 4 + row] = dfo_js::sum((0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]));
        }
    }
    r
}

/// `fromToRotationUp`: the quaternion turning +Y onto `d` (a half turn about +X when `d` points straight down).
pub fn from_to_rotation_up(d: [f64; 3]) -> [f64; 4] {
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len.is_nan() || len <= 0.0 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let (ax, ay, az, w) = (d[2], 0.0, -d[0], len + d[1]);
    let n = (ax * ax + ay * ay + az * az + w * w).sqrt();
    if n.is_nan() || n <= 1e-9 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    [ax / n, ay / n, az / n, w / n]
}

/// `trsQuat`: translation x the quaternion's rotation x scale.
pub fn trs_quat(pos: [f64; 3], q: [f64; 4], s: [f64; 3]) -> Mat4 {
    let [x, y, z, w] = q;
    #[rustfmt::skip]
    let r = [
        1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y),
        2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x),
        2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y),
    ];
    let mut m = [0.0; 16];
    for col in 0..3 {
        for row in 0..3 {
            m[col * 4 + row] = r[col * 3 + row] * s[col];
        }
    }
    (m[12], m[13], m[14], m[15]) = (pos[0], pos[1], pos[2], 1.0);
    m
}

/// What a placed marker is, past its name.
#[derive(Debug, Clone, PartialEq)]
pub enum MarkerWhat {
    Beacon,
    /// A user note: its id and words.
    Note {
        id: String,
        note: String,
    },
    /// One end of a teleporter: its key and whether it is the entrance.
    Portal {
        key: String,
        entrance: bool,
    },
}

/// One placed marker: its pick name, model, world matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerRow {
    pub name: String,
    pub model: ModelKey,
    pub matrix: Mat4,
    pub what: MarkerWhat,
}

/// A teleporter's two ends: each's place and yaw.
#[derive(Debug, Clone, PartialEq)]
pub struct Teleporter {
    pub entrance: ([f64; 3], f64),
    pub exit: ([f64; 3], f64),
}

/// `teleporterMarkerRows`: the portal discs at both ends, each turned by the entrance's yaw.
pub fn teleporter_marker_rows(key: &str, t: &Teleporter) -> Vec<MarkerRow> {
    let e = PORTAL_MARKER_LOCAL_EULER;
    let child = trs([0.0; 3], e, scale::PORTAL);
    let yaw = t.entrance.1 + PORTAL_PARENT_YAW_OFFSET;
    let row = |p: [f64; 3], model, entrance| MarkerRow {
        name: names::PORTAL.into(),
        model,
        matrix: multiply(&trs(p, [0.0, yaw, 0.0], [1.0; 3]), &child),
        what: MarkerWhat::Portal { key: key.into(), entrance },
    };
    vec![row(t.entrance.0, ModelKey::CylinderPortalEntrance, true), row(t.exit.0, ModelKey::CylinderPortalExit, false)]
}

/// `teleporterConnectionTransform`: the rod joining a teleporter's ends.
pub fn teleporter_connection_transform(t: &Teleporter) -> Mat4 {
    let (a, b) = (t.entrance.0, t.exit.0);
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5];
    let half = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() * 0.5;
    trs_quat(mid, from_to_rotation_up(d), [CONNECTION_RADIUS_SCALE, half, CONNECTION_RADIUS_SCALE])
}

/// `userNoteMarkerRows`: a diamond at each note.
pub fn user_note_marker_rows(notes: &[(String, [f64; 3], String)]) -> Vec<MarkerRow> {
    notes
        .iter()
        .map(|(id, p, note)| MarkerRow {
            name: format!("{}{id}", names::NOTE_PREFIX),
            model: ModelKey::DiamondNote,
            matrix: trs(*p, [0.0; 3], scale::NOTE),
            what: MarkerWhat::Note { id: id.clone(), note: note.clone() },
        })
        .collect()
}

/// `automapMarkerSet`'s inputs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarkerInput {
    pub player: Option<([f64; 3], f64)>,
    pub pivot: Option<([f64; 3], f64)>,
    pub entrance: Option<[f64; 3]>,
    pub entrance_discovered: bool,
    pub notes: Vec<(String, [f64; 3], String)>,
    pub teleporters: Vec<(String, Teleporter)>,
}

/// `automapMarkerSet`: every marker this frame, in the JS's order.
pub fn automap_marker_set(i: &MarkerInput) -> Vec<MarkerRow> {
    let beacon = |name: &str, model, matrix| MarkerRow { name: name.into(), model, matrix, what: MarkerWhat::Beacon };
    let mut out = Vec::new();
    if let Some((p, yaw)) = i.player {
        out.push(beacon(names::PLAYER_ARROW, ModelKey::PlayerArrow, trs(p, [0.0, yaw, 0.0], [1.0; 3])));
        out.push(beacon(names::PLAYER_BEACON, ModelKey::CylinderPlayer, trs(p, [0.0; 3], scale::PLAYER)));
    }
    if let Some((p, yaw)) = i.pivot {
        let pivot = trs(p, [0.0, yaw, 0.0], scale::PIVOT);
        out.push(beacon(names::PIVOT_BEACON, ModelKey::CylinderPivot, pivot));
        for (at, ay) in ROTATE_ARROW_LOCAL {
            let local = trs(at, [0.0, ay, 0.0], scale::ROTATE_ARROW);
            out.push(beacon(names::ROTATE_ARROW, ModelKey::CurvedArrow, multiply(&pivot, &local)));
        }
    }
    if let (Some(e), true) = (i.entrance, i.entrance_discovered) {
        out.push(beacon(names::ENTRANCE_RAY, ModelKey::CylinderEntrance, trs(e, [0.0; 3], scale::ENTRANCE_RAY)));
        out.push(beacon(names::ENTRANCE_CUBE, ModelKey::CubeEntrance, trs(e, [0.0; 3], scale::ENTRANCE_CUBE)));
    }
    out.extend(user_note_marker_rows(&i.notes));
    for (k, t) in &i.teleporters {
        out.extend(teleporter_marker_rows(k, t));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_have_the_js_counts_and_bounds() {
        let c = build_cylinder(tex::PLAYER, 20);
        assert_eq!((c.positions.len() / 3, c.indices.len()), (80, 20 * 6 + 18 * 6));
        assert_eq!(c.bounds, ([-0.5, -1.0, -0.5], [0.5, 1.0, 0.5]));
        let q = build_cube(tex::ENTRANCE);
        assert_eq!((q.positions.len() / 3, q.indices.len()), (24, 36));
        let a = build_curved_arrow(tex::PIVOT, 12);
        assert_eq!(a.indices.len(), 25 * 6);
        let d = build_diamond(tex::NOTE);
        assert_eq!(d.indices.len(), 24);
        // the JS takes -(u x v): DFU's clockwise winding, so the top half's first face reads down
        assert!(d.normals[1] < 0.0);
        assert_eq!(c.uvs.len(), 160);
    }

    #[test]
    fn texels_are_abgr_words() {
        assert_eq!(colour32(colour::NOTE), 0xff008cff);
        assert_eq!(marker_texel(tex::PLAYER), Some(0xff0000ff));
        assert_eq!(marker_texel("x"), None);
    }

    #[test]
    fn the_set_places_each_beacon() {
        let i = MarkerInput {
            player: Some(([1.0, 2.0, 3.0], 90.0)),
            pivot: Some(([0.0; 3], 0.0)),
            entrance: Some([5.0, 0.0, 5.0]),
            entrance_discovered: true,
            notes: vec![("7".into(), [1.0, 1.0, 1.0], "loot".into())],
            teleporters: vec![(
                "t".into(),
                Teleporter { entrance: ([0.0, 0.0, 0.0], 0.0), exit: ([0.0, 4.0, 0.0], 0.0) },
            )],
        };
        let set = automap_marker_set(&i);
        let names: Vec<&str> = set.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "PlayerMarkerArrow",
                "BeaconPlayerPosition",
                "BeaconRotationPivotAxis",
                "CurvedArrow",
                "CurvedArrow",
                "BeaconEntrancePositionMarker",
                "CubeEntrancePositionMarker",
                "UserNoteMarker_7",
                "PortalMarker",
                "PortalMarker"
            ]
        );
        // the player's ray: scaled 0.3 x 50 x 0.3 at the player
        let m = set[1].matrix;
        assert_eq!((m[0], m[5], m[10], m[12], m[13], m[14]), (0.3, 50.0, 0.3, 1.0, 2.0, 3.0));
        // the rod between two ends straight above each other is along +Y, half the gap tall
        let rod = teleporter_connection_transform(&i.teleporters[0].1);
        assert!((rod[5].abs() - 2.0).abs() < 1e-9 && (rod[13] - 2.0).abs() < 1e-9);
        assert_eq!(from_to_rotation_up([0.0, -1.0, 0.0]), [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(from_to_rotation_up([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0, 1.0]);
    }
}
