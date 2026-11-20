//! Port of src/render/ghostfenceGlow.js, its pure part: the glow's meshes (glowMeshes), the ground they stand on
//! (fenceGround, cellHeight) and the feet the draw lays (GhostfenceGlow._feetFor), plus the fence's panels and curtain
//! points it reads (src/world/tamriel/ghostfence.js ghostfencePanel, ghostfenceCurtainPoint, sampleToPixel). The
//! fence's frame itself (ghostfenceFrame, off the volcano's frame) comes in as a [`GhostfenceFrame`]; the draw is
//! dfo-render `ghostfence_glow`'s.

use dfo_scene::ghostfence::model::{gate as ghostgate, pylon, GHOSTGATE_HALF};
use dfo_terrain::sampler::TERRAIN_SIZE;
use dfo_terrain::tamriel_land::BAY_H;

const SAMPLE_M: f64 = TERRAIN_SIZE / 128.0;
/// ghostfence.js CURTAIN_STEPS: the curtain's points a run, end to end less one.
pub const CURTAIN_STEPS: usize = 8;
/// ghostfence.js GHOSTFENCE_DIALS.spacing: the pylons' spacing along the fence (m).
pub const GHOSTFENCE_SPACING: f64 = 48.0;

/// The fence's frame (ghostfence.js GhostfenceFrame), the parts the glow reads: the centre and the pylons (world
/// samples, x east, y north; `pts` and `tan` x, y pairs, `tan` each pylon's unit tangent) and Ghostgate's pylon.
#[derive(Clone, Debug, PartialEq)]
pub struct GhostfenceFrame {
    pub cx: f64,
    pub cy: f64,
    pub n: usize,
    pub pts: Vec<f64>,
    pub tan: Vec<f64>,
    pub gate: usize,
}

/// sampleToPixel: world samples to the Bay pixel holding them.
pub fn sample_to_pixel(gx: f64, gy: f64) -> (i32, i32) {
    ((gx / 128.0).floor() as i32, (BAY_H + 1.0 - gy / 128.0).floor() as i32)
}

/// ghostfencePanel: run `i`'s two ends in world samples, a pylon's foot or where it meets Ghostgate's tower.
pub fn ghostfence_panel(f: &GhostfenceFrame, i: usize) -> [[f64; 2]; 2] {
    let j = (i + 1) % f.n;
    let h = GHOSTGATE_HALF / SAMPLE_M;
    let end = |k: usize, side: f64| {
        if k == f.gate {
            [f.pts[2 * k] + side * f.tan[2 * k] * h, f.pts[2 * k + 1] + side * f.tan[2 * k + 1] * h]
        } else {
            [f.pts[2 * k], f.pts[2 * k + 1]]
        }
    };
    [end(i, 1.0), end(j, -1.0)]
}

/// ghostfenceCurtainPoint: run `i`'s curtain point `k` (0..=CURTAIN_STEPS) in world samples.
pub fn ghostfence_curtain_point(f: &GhostfenceFrame, i: usize, k: usize) -> [f64; 2] {
    let [[ax, ay], [bx, by]] = ghostfence_panel(f, i);
    let t = k as f64 / CURTAIN_STEPS as f64;
    [ax + (bx - ax) * t, ay + (by - ay) * t]
}

/// cellHeight: a cell's height at (u, v) on the two triangles every ring draws it as (the diagonal from its first
/// corner to its last).
pub fn cell_height(h00: f64, h10: f64, h01: f64, h11: f64, u: f64, v: f64) -> f64 {
    if u >= v {
        h00 + u * (h10 - h00) + v * (h11 - h10)
    } else {
        h00 + v * (h01 - h00) + u * (h11 - h01)
    }
}

/// A built pixel's noted feet (noteFenceFeet): its pylons' indices and heights, its curtain points' indices
/// (run x (CURTAIN_STEPS + 1) + step) and their ground. Only the feet stood for the frame in use are handed in.
#[derive(Clone, Debug, Default)]
pub struct FenceFeet {
    pub idx: Vec<usize>,
    pub seats: Vec<f64>,
    pub points: Vec<usize>,
    pub heights: Vec<f64>,
}

/// The middle ring's kernel: its heights, base pixel, radius (pixels) and cells a pixel.
#[derive(Clone, Copy, Debug)]
pub struct MidLayer<'a> {
    pub heights: &'a [f32],
    pub base_x: f64,
    pub base_y: f64,
    pub radius: f64,
    pub sub: f64,
}

/// The far ring's centres: base pixel, radius, side, positions (x, y, z a centre) and its ground where it keeps one.
#[derive(Clone, Copy, Debug)]
pub struct RingLayer<'a> {
    pub base_x: f64,
    pub base_y: f64,
    pub radius: f64,
    pub side: usize,
    pub positions: &'a [f32],
    pub ground: Option<&'a [f32]>,
}

/// One set's ground: `fine` the best layer's, `coarse` the far ring's, `kind` 0 fine or far, 1 the middle ring's
/// (eased), 2 on no ring (dropped).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FenceLay {
    pub fine: Vec<f32>,
    pub coarse: Vec<f32>,
    pub kind: Vec<u8>,
}

/// fenceGround: where the glow stands for each pylon and each curtain point. `feet` the built pixels' feet in the
/// order they were noted (later ones win), already held to the frame and to the pixels still built.
pub fn fence_ground(
    frame: &GhostfenceFrame,
    feet: &[&FenceFeet],
    mid: Option<MidLayer>,
    ring: Option<RingLayer>,
) -> (FenceLay, FenceLay) {
    let mut exact_p = std::collections::HashMap::new();
    let mut exact_c = std::collections::HashMap::new();
    for v in feet {
        for (j, &i) in v.idx.iter().enumerate() {
            exact_p.insert(i, v.seats[j]);
        }
        for (j, &i) in v.points.iter().enumerate() {
            exact_c.insert(i, v.heights[j]);
        }
    }
    let ring_at = |bx: f64, by: f64| -> Option<f64> {
        let ring = ring?;
        let fi = bx - 0.5 - ring.base_x + ring.radius;
        let fj = by - 0.5 - ring.base_y + ring.radius;
        let (i, j) = (fi.floor(), fj.floor());
        let side = ring.side as f64;
        if i < 0.0 || j < 0.0 || i + 1.0 >= side || j + 1.0 >= side {
            return None;
        }
        let h = |a: f64, b: f64| {
            let k = (b * side + a) as usize;
            f64::from(ring.ground.map_or(ring.positions[k * 3 + 1], |g| g[k]))
        };
        Some(cell_height(h(i, j), h(i + 1.0, j), h(i, j + 1.0), h(i + 1.0, j + 1.0), fi - i, fj - j))
    };
    let mid_at = |bx: f64, by: f64| -> Option<f64> {
        let mid = mid?;
        let side = (2.0 * mid.radius + 1.0) * mid.sub + 1.0;
        let cell = TERRAIN_SIZE / mid.sub;
        let gx = (bx - mid.base_x) * TERRAIN_SIZE / cell + mid.radius * mid.sub;
        let gz = (mid.base_y + 1.0 - by) * TERRAIN_SIZE / cell + mid.radius * mid.sub;
        let (i, j) = (gx.floor(), gz.floor());
        if i < 0.0 || j < 0.0 || i + 1.0 >= side || j + 1.0 >= side {
            return None;
        }
        let at = |a: f64, b: f64| f64::from(mid.heights[(b * side + a) as usize]);
        Some(cell_height(at(i, j), at(i + 1.0, j), at(i, j + 1.0), at(i + 1.0, j + 1.0), gx - i, gz - j))
    };
    let lay = |count: usize, place: &dyn Fn(usize) -> [f64; 2], exact: &std::collections::HashMap<usize, f64>| {
        let mut out = FenceLay { fine: vec![0.0; count], coarse: vec![0.0; count], kind: vec![0; count] };
        for i in 0..count {
            let [gx, gy] = place(i);
            let (bx, by) = (gx / 128.0, BAY_H + 1.0 - gy / 128.0);
            let c = ring_at(bx, by);
            out.coarse[i] = c.unwrap_or(0.0) as f32;
            if let Some(&e) = exact.get(&i) {
                out.fine[i] = e as f32;
            } else if let Some(m) = mid_at(bx, by) {
                out.fine[i] = m as f32;
                out.kind[i] = 1;
            } else if let Some(c) = c {
                out.fine[i] = c as f32;
            } else {
                out.kind[i] = 2;
            }
        }
        out
    };
    let per = CURTAIN_STEPS + 1;
    let pylons = lay(frame.n, &|i| [frame.pts[2 * i], frame.pts[2 * i + 1]], &exact_p);
    let points = lay(frame.n * per, &|p| ghostfence_curtain_point(frame, p / per, p % per), &exact_c);
    (pylons, points)
}

/// glowMeshes' answer: the pixel under the volcano's centre, the curtain (x, z, metres along, 0 foot .. 1 top a
/// vertex) and its curtain point a vertex, the halos (x, z, corner x, corner y, lift a vertex) and their pylon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlowMeshes {
    pub px: i32,
    pub py: i32,
    pub curtain: Vec<f32>,
    pub curtain_of: Vec<usize>,
    pub halo: Vec<f32>,
    pub halo_of: Vec<usize>,
}

/// glowMeshes: the glow's meshes in the frame of the pixel under the volcano's centre (x east, z north from its
/// south-west corner): CURTAIN_STEPS quads a run, and a halo a pylon's orb (Ghostgate's two on its towers).
pub fn glow_meshes(frame: &GhostfenceFrame) -> GlowMeshes {
    let (px, py) = sample_to_pixel(frame.cx, frame.cy);
    let (ox, oy) = (f64::from(px) * 128.0, (BAY_H - f64::from(py)) * 128.0);
    let local = |[gx, gy]: [f64; 2]| [(gx - ox) * SAMPLE_M, (gy - oy) * SAMPLE_M];
    let (n, per) = (frame.n, CURTAIN_STEPS + 1);
    let mut m = GlowMeshes { px, py, ..Default::default() };
    let steps = CURTAIN_STEPS as f64;
    for i in 0..n {
        for k in 0..CURTAIN_STEPS {
            let [ax, az] = local(ghostfence_curtain_point(frame, i, k));
            let [bx, bz] = local(ghostfence_curtain_point(frame, i, k + 1));
            let sa = (i as f64 + k as f64 / steps) * GHOSTFENCE_SPACING;
            let sb = (i as f64 + (k + 1) as f64 / steps) * GHOSTFENCE_SPACING;
            let pa = i * per + k;
            let pb = pa + 1;
            for (x, z, s, v, q) in [
                (ax, az, sa, 0.0, pa),
                (bx, bz, sb, 0.0, pb),
                (bx, bz, sb, 1.0, pb),
                (ax, az, sa, 0.0, pa),
                (bx, bz, sb, 1.0, pb),
                (ax, az, sa, 1.0, pa),
            ] {
                m.curtain.extend([x as f32, z as f32, s as f32, v as f32]);
                m.curtain_of.push(q);
            }
        }
    }
    const CORNERS: [[f32; 2]; 6] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let mut orb = |gx: f64, gy: f64, lift: f64, k: usize| {
        let [x, z] = local([gx, gy]);
        for [cx, cy] in CORNERS {
            m.halo.extend([x as f32, z as f32, cx, cy, lift as f32]);
            m.halo_of.push(k);
        }
    };
    let gate_lift = ghostgate::HEIGHT + ghostgate::CORNICE + ghostgate::TOP[2] + ghostgate::ORB_OVER;
    let mid = (ghostgate::PASSAGE + ghostgate::HALF) / 2.0 / SAMPLE_M;
    for i in 0..n {
        let (gx, gy) = (frame.pts[2 * i], frame.pts[2 * i + 1]);
        if i != frame.gate {
            orb(gx, gy, pylon::ORB_AT, i);
            continue;
        }
        for s in [-1.0, 1.0] {
            orb(gx + s * frame.tan[2 * i] * mid, gy + s * frame.tan[2 * i + 1] * mid, gate_lift, i);
        }
    }
    m
}

/// The feet a mesh's vertices stand on (fine, coarse, kind a vertex), a quad with any corner on no ring dropped whole.
pub fn glow_feet(of: &[usize], at: &FenceLay) -> Vec<f32> {
    let mut out = vec![0.0f32; of.len() * 3];
    for (v, &k) in of.iter().enumerate() {
        out[3 * v] = at.fine[k];
        out[3 * v + 1] = at.coarse[k];
        out[3 * v + 2] = f32::from(at.kind[k]);
    }
    for (q, quad) in of.chunks(6).enumerate() {
        if quad.iter().any(|&k| at.kind[k] == 2) {
            for c in 0..quad.len() {
                out[3 * (q * 6 + c) + 2] = 2.0;
            }
        }
    }
    out
}

/// The glow's origin in the scene (the far ring's origin moved by the pixels between its base and the mesh's) and
/// whether the eye stands within GLOW reach of the volcano's centre.
pub fn glow_origin(
    m: &GlowMeshes,
    frame: &GhostfenceFrame,
    ring_origin: [f64; 3],
    base: (f64, f64),
    eye: [f64; 3],
) -> ([f64; 3], bool) {
    let o = [
        ring_origin[0] + (f64::from(m.px) - base.0) * TERRAIN_SIZE,
        ring_origin[1],
        ring_origin[2] - (f64::from(m.py) - base.1) * TERRAIN_SIZE,
    ];
    let cx = o[0] + (frame.cx - f64::from(m.px) * 128.0) * SAMPLE_M;
    let cz = o[2] + (frame.cy - (BAY_H - f64::from(m.py)) * 128.0) * SAMPLE_M;
    (o, (eye[0] - cx).hypot(eye[2] - cz) <= dfo_render::ghostfence_glow::GLOW_REACH)
}
