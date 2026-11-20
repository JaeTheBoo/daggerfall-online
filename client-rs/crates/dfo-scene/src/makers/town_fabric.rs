//! `src/world/urban/townFabricModel.js`: a town's fabric made, one model over its blocks in the location's metres (x
//! east, z north, its ground y 0) from its plan (`src/world/urban/townFabric.js` fabricPlan, handed in as [`FabricPlan`]): the main
//! streets' setts between kerbs and the pavements' flags over them, a city's side streets in cobbles, the yards closed by
//! Daggerfall's own fence (ARCH3D 41206, stretched along each run) or by a low wall of the style's with a coping and
//! gate pillars, the dead ends' walls, and the woodpiles against the yard fences with Daggerfall's crate beside each.
//! The port's own faces are mapped at vanilla's texel density; Daggerfall's pieces keep their pictures; one sub-mesh a
//! picture. Also `src/world/urban/townFabric.js` edgeRuns, the one piece of the plan's law the model reads.

use super::js::hypot;
use super::meshkit::{vanilla_texels, MeshBuilder, Tex, CAPITAL_TEXEL_METRES, V3};
use super::paint::{art, urban_art, CAPITAL_ARCHIVE, URBAN_ARCHIVE};
use crate::arena::model::compose_arena_model;
use crate::build::RMB_SIDE;
use crate::mesh::ModelMesh;
use std::collections::BTreeMap;

/// Daggerfall's own pieces the fabric stands: the yard fence's rails and posts, and a crate.
pub const FABRIC_FENCE: u32 = 41206;
pub const FABRIC_CRATE: u32 = 41818;
/// Heights over the town's ground: a carriageway's and a cobbled street's face, a pavement's top, the land under the town.
pub const FABRIC_ROAD_Y: f64 = 0.0;
pub const FABRIC_PAVE_Y: f64 = 0.08;
pub const FABRIC_LAND_Y: f64 = -0.05;
/// A yard's low wall: height, thickness, coping overhang and depth, a gate pillar's side and height.
pub const WALL_H: f64 = 1.5;
pub const WALL_T: f64 = 0.36;
pub const WALL_COPING: f64 = 0.07;
pub const WALL_COPING_H: f64 = 0.08;
pub const WALL_PILLAR: f64 = 0.56;
pub const WALL_PILLAR_H: f64 = 1.9;
/// A dead end's wall: height and thickness.
pub const DEAD_WALL_H: f64 = 2.6;
pub const DEAD_WALL_T: f64 = 0.5;
/// A woodpile's length along its fence, its height and its depth.
pub const PILE_L: f64 = 1.5;
pub const PILE_H: f64 = 0.95;
pub const PILE_D: f64 = 0.62;

/// src/world/urban/townFabric.js FABRIC_KIND.
pub mod kind {
    pub const OFF: u8 = 0;
    pub const BUILT: u8 = 1;
    pub const MAIN: u8 = 2;
    pub const PAVE: u8 = 3;
    pub const SIDE: u8 = 4;
    pub const ALLEY: u8 = 5;
    pub const YARD: u8 = 6;
    pub const OPEN: u8 = 7;
}

/// FABRIC_FACE: what the model lays on a cell.
pub mod face {
    pub const NONE: u8 = 0;
    pub const ROAD: u8 = 1;
    pub const FLAGS: u8 = 2;
}

/// src/world/city/cityNavigation.js NAV_CELL: a fabric cell's side, metres.
pub const NAV_CELL: f64 = RMB_SIDE / 64.0;
/// A town block's side in cells.
const BLOCK_CELLS: i64 = 64;
const UP: V3 = [0.0, 1.0, 0.0];
/// src/world/urban/townFabric.js STEPS: 0 east, 1 west, 2 north, 3 south.
const STEPS: [[i64; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// A cell's edge: its cell, the cell past it (may lie off the grid) and the step out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub inner: i64,
    pub outer: i64,
    pub dir: usize,
}

/// A woodpile: its cell and the step out to its fence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub cell: i64,
    pub dir: usize,
}

/// The plan the model reads (fabricPlan's): each cell's kind and what lies under a built cell, and the edges of its
/// yards' fences, their gates and its dead ends' walls, and its woodpiles.
#[derive(Clone, Debug, Default)]
pub struct FabricPlan {
    pub w: i64,
    pub h: i64,
    pub kind: Vec<u8>,
    pub under: Vec<u8>,
    pub fences: Vec<Edge>,
    pub gates: Vec<Edge>,
    pub walls: Vec<Edge>,
    pub props: Vec<Prop>,
}

/// src/world/urban/urbanRecords.js URBAN_STYLES: how a style lays its streets - a carriageway of setts, side streets of cobbles, and
/// its yards closed by a fence (else a wall). Its records in URBAN_STYLE_KEYS order.
pub struct StreetStyle {
    pub key: &'static str,
    pub carriage: bool,
    pub side: bool,
    pub fence: bool,
}
pub const URBAN_STYLES: [StreetStyle; 8] = [
    StreetStyle { key: "granite", carriage: true, side: true, fence: true },
    StreetStyle { key: "breton", carriage: true, side: true, fence: true },
    StreetStyle { key: "sandstone", carriage: true, side: true, fence: false },
    StreetStyle { key: "redstone", carriage: true, side: true, fence: false },
    StreetStyle { key: "limestone", carriage: true, side: true, fence: false },
    StreetStyle { key: "ochre", carriage: true, side: true, fence: false },
    StreetStyle { key: "imperial", carriage: true, side: true, fence: false },
    StreetStyle { key: "planks", carriage: false, side: false, fence: true },
];
/// URBAN_KINDS: a style's pictures.
pub const SETTS: u32 = 0;
pub const FLAGS: u32 = 1;
pub const COBBLES: u32 = 2;
pub const WALL: u32 = 3;

/// src/world/urban/urbanRecords.js styleArt: a style's picture of a kind (an unknown style's index is -1, as the JS's indexOf).
pub fn style_art(style: &str, kind: u32) -> Tex {
    let i = URBAN_STYLES.iter().position(|s| s.key == style).map_or(-1, |i| i as i64);
    [URBAN_ARCHIVE, (i * 8 + kind as i64) as u32]
}

fn style_of(style: &str) -> &'static StreetStyle {
    URBAN_STYLES.iter().find(|s| s.key == style).unwrap_or(&URBAN_STYLES[6])
}

/// fabricFaces: the face each cell is laid with, and each cell's kind as laid (a built cell's `under` where it has one).
pub fn fabric_faces(plan: &FabricPlan, style: &str, cobbles: bool) -> (Vec<u8>, Vec<u8>) {
    let st = style_of(style);
    let surf: Vec<u8> =
        plan.kind.iter().zip(&plan.under).map(|(&k, &u)| if k == kind::BUILT && u != 0 { u } else { k }).collect();
    let faces = surf
        .iter()
        .map(|&k| {
            if k == kind::PAVE {
                face::FLAGS
            } else if (k == kind::MAIN && st.carriage) || (k == kind::SIDE && cobbles && st.side) {
                face::ROAD
            } else {
                face::NONE
            }
        })
        .collect();
    (faces, surf)
}

/// src/world/urban/townFabric.js edgeRuns: a set of edges as runs - each straight line of edges side by side, the same way out, in
/// order along it; the lines in their keys' text order.
pub fn edge_runs(w: i64, edges: &[Edge]) -> Vec<Vec<Edge>> {
    let mut by_line: BTreeMap<String, Vec<(Edge, i64)>> = BTreeMap::new();
    for &e in edges {
        let (x, z) = (e.inner.rem_euclid(w), e.inner.div_euclid(w));
        let [dx, dz] = STEPS[e.dir];
        let (along, at, pos) =
            if dx != 0 { ("z", if dx > 0 { x + 1 } else { x }, z) } else { ("x", if dz > 0 { z + 1 } else { z }, x) };
        by_line.entry(format!("{along}|{at}|{}", e.dir)).or_default().push((e, pos));
    }
    let mut runs = Vec::new();
    for list in by_line.values_mut() {
        list.sort_by_key(|p| p.1);
        let mut run = vec![list[0].0];
        for k in 1..list.len() {
            if list[k].1 == list[k - 1].1 + 1 {
                run.push(list[k].0);
            } else {
                runs.push(std::mem::replace(&mut run, vec![list[k].0]));
            }
        }
        runs.push(run);
    }
    runs
}

/// Rectangles of cells cut wherever they cross a block's edge.
fn rects_by_block(rects: Vec<[i64; 4]>) -> Vec<[i64; 4]> {
    let mut out = Vec::new();
    for [x0, z0, x1, z1] in rects {
        let mut bx = x0.div_euclid(BLOCK_CELLS);
        while bx * BLOCK_CELLS < x1 {
            let mut bz = z0.div_euclid(BLOCK_CELLS);
            while bz * BLOCK_CELLS < z1 {
                out.push([
                    x0.max(bx * BLOCK_CELLS),
                    z0.max(bz * BLOCK_CELLS),
                    x1.min((bx + 1) * BLOCK_CELLS),
                    z1.min((bz + 1) * BLOCK_CELLS),
                ]);
                bz += 1;
            }
            bx += 1;
        }
    }
    out
}

/// Runs of edges cut wherever their inner cells cross into another block.
fn runs_by_block(runs: Vec<Vec<Edge>>, w: i64) -> Vec<Vec<Edge>> {
    let block_of = |e: &Edge| {
        let x = e.inner % w;
        (
            (x as f64 / BLOCK_CELLS as f64).floor() as i64,
            (((e.inner - x) / w) as f64 / BLOCK_CELLS as f64).floor() as i64,
        )
    };
    let mut out = Vec::new();
    for run in runs {
        let mut cur = vec![run[0]];
        for e in &run[1..] {
            if block_of(e) == block_of(&cur[0]) {
                cur.push(*e);
            } else {
                out.push(std::mem::replace(&mut cur, vec![*e]));
            }
        }
        out.push(cur);
    }
    out
}

/// A mesh's copy raised `dy` metres.
fn raised(mut m: ModelMesh, dy: f64) -> ModelMesh {
    if dy != 0.0 {
        for p in m.positions.iter_mut().skip(1).step_by(3) {
            *p = (*p as f64 + dy) as f32;
        }
    }
    m
}

/// cellRects: the rectangles of cells a mask marks, greedily (a row's run, grown down while every cell holds), each
/// [x0, z0, x1, z1] in cells, the far edges exclusive.
pub fn cell_rects(w: i64, h: i64, mask: &[u8]) -> Vec<[i64; 4]> {
    let mut used = vec![false; (w * h) as usize];
    let mut out = Vec::new();
    let at = |x: i64, z: i64| (z * w + x) as usize;
    for z in 0..h {
        for x in 0..w {
            if mask[at(x, z)] == 0 || used[at(x, z)] {
                continue;
            }
            let mut x1 = x;
            while x1 < w && mask[at(x1, z)] != 0 && !used[at(x1, z)] {
                x1 += 1;
            }
            let mut z1 = z + 1;
            while z1 < h && (x..x1).all(|k| mask[at(k, z1)] != 0 && !used[at(k, z1)]) {
                z1 += 1;
            }
            for zz in z..z1 {
                used[at(x, zz)..at(x1, zz)].fill(true);
            }
            out.push([x, z, x1, z1]);
        }
    }
    out
}

/// A run of edges as a segment on its line, metres: its two ends, the way out of its inner cells and its length.
pub struct Segment {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub out: [f64; 2],
    pub length: f64,
}

/// runSegment.
pub fn run_segment(run: &[Edge], w: i64) -> Segment {
    let c = NAV_CELL;
    let ends = |e: &Edge| -> [[f64; 2]; 2] {
        let x = e.inner % w;
        let (x, z) = (x as f64, ((e.inner - x) / w) as f64);
        match e.dir {
            0 => [[(x + 1.0) * c, z * c], [(x + 1.0) * c, (z + 1.0) * c]],
            1 => [[x * c, z * c], [x * c, (z + 1.0) * c]],
            2 => [[x * c, (z + 1.0) * c], [(x + 1.0) * c, (z + 1.0) * c]],
            _ => [[x * c, z * c], [(x + 1.0) * c, z * c]],
        }
    };
    let (a, b) = (ends(&run[0])[0], ends(&run[run.len() - 1])[1]);
    let out = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]][run[0].dir];
    Segment { a, b, out, length: hypot(&[b[0] - a[0], b[1] - a[1]]) }
}

/// A wall along a segment: a box `t` thick and `h` high centred on its line, its ends `inset` in from the segment's.
#[allow(clippy::too_many_arguments)]
fn wall_along(mb: &mut MeshBuilder, tex: Tex, s: &Segment, h: f64, t: f64, inset: f64, y0: f64) {
    let (dx, dz) = ((s.b[0] - s.a[0]) / s.length, (s.b[1] - s.a[1]) / s.length);
    let l = s.length - 2.0 * inset;
    if l <= 0.05 {
        return;
    }
    let (cx, cz) = ((s.a[0] + s.b[0]) / 2.0, (s.a[1] + s.b[1]) / 2.0);
    mb.box_(tex, [cx, y0 + h / 2.0, cz], [dx.abs() * l + dz.abs() * t, h, dz.abs() * l + dx.abs() * t], 1.0);
}

/// pieceAlong: a Daggerfall piece stood along a segment - its longer horizontal axis along it, stretched to `len`, its
/// foot on the ground, its middle at `at`; its pictures its own.
pub fn piece_along(m: &ModelMesh, at: [f64; 2], dir: [f64; 2], len: f64) -> ModelMesh {
    let p = &m.positions;
    let n = p.len() / 3;
    let (mut x0, mut x1, mut y0, mut z0, mut z1) =
        (f64::INFINITY, -f64::INFINITY, f64::INFINITY, f64::INFINITY, -f64::INFINITY);
    for i in 0..n {
        let (x, y, z) = (p[i * 3] as f64, p[i * 3 + 1] as f64, p[i * 3 + 2] as f64);
        (x0, x1, y0, z0, z1) = (x0.min(x), x1.max(x), y0.min(y), z0.min(z), z1.max(z));
    }
    let along_x = x1 - x0 >= z1 - z0;
    let own = if along_x { x1 - x0 } else { z1 - z0 };
    let k = if own > 0.0 { len / own } else { 1.0 };
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let [ux, uz] = dir;
    let (wx, wz) = (-uz, ux); // along the segment, and across it
    let mut positions = vec![0f32; n * 3];
    let mut normals = vec![0f32; n * 3];
    for i in 0..n {
        let (lx, lz) = (p[i * 3] as f64 - cx, p[i * 3 + 2] as f64 - cz);
        let along = (if along_x { lx } else { lz }) * k;
        let across = if along_x { lz } else { lx };
        positions[i * 3] = (at[0] + along * ux + across * wx) as f32;
        positions[i * 3 + 1] = (p[i * 3 + 1] as f64 - y0) as f32;
        positions[i * 3 + 2] = (at[1] + along * uz + across * wz) as f32;
        let (nx, nz) = (m.normals[i * 3] as f64, m.normals[i * 3 + 2] as f64);
        let na = (if along_x { nx } else { nz }) / k;
        let nc = if along_x { nz } else { nx };
        let (ox, oz, oy) = (na * ux + nc * wx, na * uz + nc * wz, m.normals[i * 3 + 1] as f64);
        let l = hypot(&[ox, oy, oz]);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        normals[i * 3] = (ox / l) as f32;
        normals[i * 3 + 1] = (oy / l) as f32;
        normals[i * 3 + 2] = (oz / l) as f32;
    }
    // a turn that mirrors (the across axis taken from x to z) keeps its winding by turning each triangle back
    let turn = ux * wz - uz * wx;
    let mirrored = if along_x { turn < 0.0 } else { turn > 0.0 };
    let mut indices = m.indices.clone();
    if mirrored {
        for t in indices.chunks_exact_mut(3) {
            t.swap(1, 2);
        }
    }
    ModelMesh { positions, normals, uvs: m.uvs.clone(), indices, draws: m.draws.clone() }
}

/// THE TOWN'S FABRIC MODEL: `cobbles` whether its side streets are laid (a city's), `classic_model` Daggerfall's pieces
/// (None where the model door has none: the port's own alone), `lift` a block's metres over the ground, cut by block.
pub fn town_fabric_model(
    plan: &FabricPlan,
    style: &str,
    cobbles: bool,
    classic_model: &dyn Fn(u32) -> Option<ModelMesh>,
    lift: Option<&dyn Fn(i64, i64) -> f64>,
) -> ModelMesh {
    let st = style_of(style);
    let (w, h) = (plan.w, plan.h);
    let n = (w * h) as usize;
    let c = NAV_CELL;
    let mut mb = MeshBuilder::new();
    let mut parts: Vec<ModelMesh> = Vec::new();
    let (setts, flags, cobble, wall_tex) =
        (style_art(style, SETTS), style_art(style, FLAGS), style_art(style, COBBLES), style_art(style, WALL));
    let block = |v: i64| (v as f64 / BLOCK_CELLS as f64).floor() as i64;
    let lift_at = |x: i64, z: i64| lift.map_or(0.0, |f| f(block(x), block(z)));
    let run_lift = |run: &[Edge]| {
        let x = run[0].inner % w;
        lift_at(x, (run[0].inner - x) / w)
    };
    let runs_of = |edges: &[Edge]| {
        let runs = edge_runs(w, edges);
        if lift.is_some() {
            runs_by_block(runs, w)
        } else {
            runs
        }
    };
    let flat = |mb: &mut MeshBuilder, tex: Tex, mask: &[u8], y: f64| {
        let rects = cell_rects(w, h, mask);
        let rects = if lift.is_some() { rects_by_block(rects) } else { rects };
        for [x0, z0, x1, z1] in rects {
            let yy = y + lift_at(x0, z0);
            let (x0, z0, x1, z1) = (x0 as f64, z0 as f64, x1 as f64, z1 as f64);
            mb.quad(tex, [x0 * c, yy, z0 * c], [x1 * c, yy, z0 * c], [x1 * c, yy, z1 * c], [x0 * c, yy, z1 * c], UP);
        }
    };
    let (faces, surf) = fabric_faces(plan, style, cobbles);
    let of = |k: u8, f: u8| -> Vec<u8> { (0..n).map(|i| (surf[i] == k && faces[i] == f) as u8).collect() };
    // the main streets: setts between the kerbs
    flat(&mut mb, setts, &of(kind::MAIN, face::ROAD), FABRIC_ROAD_Y);
    flat(&mut mb, cobble, &of(kind::SIDE, face::ROAD), FABRIC_ROAD_Y);
    let pave = of(kind::PAVE, face::FLAGS);
    flat(&mut mb, flags, &pave, FABRIC_PAVE_Y);
    // each kerb's face: a pavement's edge onto anything but a house or another pavement, down to the face laid past it,
    // or to the land where none is
    let mut kerbs: [Vec<Edge>; 2] = [Vec::new(), Vec::new()];
    for i in 0..n as i64 {
        if pave[i as usize] == 0 {
            continue;
        }
        let (x, z) = (i % w, i / w);
        for (dir, [dx, dz]) in STEPS.iter().enumerate() {
            let (nx, nz) = (x + dx, z + dz);
            let j = nz * w + nx;
            let inside = nx >= 0 && nz >= 0 && nx < w && nz < h;
            if inside && (pave[j as usize] != 0 || surf[j as usize] == kind::BUILT) {
                continue;
            }
            let road = inside && faces[j as usize] == face::ROAD;
            kerbs[if road { 0 } else { 1 }].push(Edge { inner: i, outer: j, dir });
        }
    }
    for (k, foot) in [(0, FABRIC_ROAD_Y), (1, FABRIC_LAND_Y)] {
        for run in runs_of(&kerbs[k]) {
            let s = run_segment(&run, w);
            let ([ox, oz], dy) = (s.out, run_lift(&run));
            mb.quad(
                flags,
                [s.a[0], foot + dy, s.a[1]],
                [s.b[0], foot + dy, s.b[1]],
                [s.b[0], FABRIC_PAVE_Y + dy, s.b[1]],
                [s.a[0], FABRIC_PAVE_Y + dy, s.a[1]],
                [ox, 0.0, oz],
            );
        }
    }
    // the yards' fences or walls, and the pillars at their gates
    let fence = if st.fence { classic_model(FABRIC_FENCE) } else { None };
    for run in runs_of(&plan.fences) {
        let s = run_segment(&run, w);
        let dir = [(s.b[0] - s.a[0]) / s.length, (s.b[1] - s.a[1]) / s.length];
        let dy = run_lift(&run);
        if let Some(fm) = &fence {
            let pieces = super::js::round(s.length / 3.2).max(1.0);
            let len = s.length / pieces;
            for k in 0..pieces as i64 {
                let t = len * (k as f64 + 0.5);
                parts.push(raised(piece_along(fm, [s.a[0] + dir[0] * t, s.a[1] + dir[1] * t], dir, len), dy));
            }
        } else {
            wall_along(&mut mb, wall_tex, &s, WALL_H, WALL_T, 0.0, dy);
            wall_along(&mut mb, flags, &s, WALL_COPING_H, WALL_T + 2.0 * WALL_COPING, -WALL_COPING, WALL_H + dy);
        }
    }
    if fence.is_none() {
        for run in runs_of(&plan.gates) {
            let (s, dy) = (run_segment(&run, w), run_lift(&run));
            for [x, z] in [s.a, s.b] {
                mb.box_(wall_tex, [x, WALL_PILLAR_H / 2.0 + dy, z], [WALL_PILLAR, WALL_PILLAR_H, WALL_PILLAR], 1.0);
            }
        }
    }
    // the dead ends' walls
    for run in runs_of(&plan.walls) {
        wall_along(
            &mut mb,
            wall_tex,
            &run_segment(&run, w),
            DEAD_WALL_H,
            DEAD_WALL_T,
            -DEAD_WALL_T / 2.0,
            run_lift(&run),
        );
    }
    // the woodpiles: against their fence, log ends to the yard and along it, bark over the top; Daggerfall's crate beside
    let crate_model = classic_model(FABRIC_CRATE);
    let (ends, bark): (Tex, Tex) = ([URBAN_ARCHIVE, urban_art::LOG_ENDS], [CAPITAL_ARCHIVE, art::BARK]);
    for p in &plan.props {
        let (x, z) = (p.cell % w, (p.cell - p.cell % w) / w);
        let out = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]][p.dir];
        let along = [-out[1], out[0]];
        let dy = lift_at(x, z);
        let back = [
            (x as f64 + 0.5) * c + out[0] * (c / 2.0 - PILE_D / 2.0 - 0.2),
            (z as f64 + 0.5) * c + out[1] * (c / 2.0 - PILE_D / 2.0 - 0.2),
        ];
        let (l, d, y) = (PILE_L, PILE_D, PILE_H);
        let corner = |a: f64, b: f64, yy: f64| {
            [back[0] + along[0] * a + out[0] * b, yy + dy, back[1] + along[1] * a + out[1] * b]
        };
        let q = |mb: &mut MeshBuilder, tex: Tex, pts: [V3; 4], nn: V3| mb.quad(tex, pts[0], pts[1], pts[2], pts[3], nn);
        let (hl, hd) = (l / 2.0, d / 2.0);
        q(
            &mut mb,
            ends,
            [corner(-hl, -hd, 0.0), corner(hl, -hd, 0.0), corner(hl, -hd, y), corner(-hl, -hd, y)],
            [-out[0], 0.0, -out[1]],
        );
        q(
            &mut mb,
            ends,
            [corner(hl, hd, 0.0), corner(-hl, hd, 0.0), corner(-hl, hd, y), corner(hl, hd, y)],
            [out[0], 0.0, out[1]],
        );
        q(&mut mb, bark, [corner(-hl, -hd, y), corner(hl, -hd, y), corner(hl, hd, y), corner(-hl, hd, y)], UP);
        q(
            &mut mb,
            bark,
            [corner(hl, -hd, 0.0), corner(hl, hd, 0.0), corner(hl, hd, y), corner(hl, -hd, y)],
            [along[0], 0.0, along[1]],
        );
        q(
            &mut mb,
            bark,
            [corner(-hl, hd, 0.0), corner(-hl, -hd, 0.0), corner(-hl, -hd, y), corner(-hl, hd, y)],
            [-along[0], 0.0, -along[1]],
        );
        if let Some(cm) = &crate_model {
            let at = [back[0] + along[0] * (hl + 0.5), back[1] + along[1] * (hl + 0.5)];
            parts.push(raised(piece_along(cm, at, along, 0.58), dy));
        }
    }
    let mut all = Vec::with_capacity(parts.len() + 1);
    if !mb.groups.is_empty() {
        all.push(vanilla_texels(mb.build(), CAPITAL_TEXEL_METRES).into_mesh());
    }
    all.extend(parts);
    compose_arena_model(&all)
}
