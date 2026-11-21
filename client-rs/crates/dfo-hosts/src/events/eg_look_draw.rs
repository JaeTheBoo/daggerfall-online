//! The Spire's look on this screen (`src/scenes/eliteGates/egLookDraw.js` createEgLookDraw): the passes of dfo-render
//! `elite` held for a breach and fed a circle at a time - THE SKY (painted a quadrant a frame, fetched in the host's
//! sky slot), THE MIST (the surges and the Cairn's rims, under the telegraphs and the lines), THE AIR (the motes about
//! the hall the eye stands in, and the halos of the lamps and the beams' feet), THE LINES (the edge line, the tracks,
//! the Gust's streamers, the trail, over the fight) and THE LIGHTS (added over the lines).
//!
//! It also holds the parts of `src/world/eliteGates/egLook.js` and `src/render/eliteGates/egMotes.js` that say where those
//! draw from a circle's specs (the relay's JSON): egCircleEdges, egGustSections, egStreamersAt, egMistSheets(At),
//! egMoteFloors, egRimMists and egHalosInto.
//!
//! Each pass is built the first time it is wanted and kept for the breach; `release` frees them all. WebGPU splits a
//! draw in two: each `prep_*` writes this frame's buffers (the JS's `draw*` up to its GL calls) and answers whether
//! anything will draw; the matching `draw_*` records it inside the world pass, in the JS's order.
//!
//! Handed in, not made here: a lane's open ends (src/world/eliteGates/egHall.js egLaneOpenEnds), the circle's lamps
//! (egCircleLights - it reads egRuin's columns) and the frame's lights (src/world/eliteGates/egLights.js egSpireLights).

use dfo_events::elite::frag::{eg_mist_at, Hazard};
use dfo_events::elite::law::eg_band_of_circle;
use dfo_events::super_dungeon::brain::SD_REALM_ORIGIN;
use dfo_render::camera::Mat4;
use dfo_render::elite::halo::{Halo, HaloPass, SD_HALO_GAIN_CLASSIC, SD_HALO_GAIN_LANE};
use dfo_render::elite::lights::{kind as light_kind, EgLight, LightPass};
use dfo_render::elite::lines::{LinePass, EG_STREAMERS_MAX};
use dfo_render::elite::mist::{MistPass, MistSheet, EG_MIST_STEPS};
use dfo_render::elite::motes::{BandMotes, MotesPass, EG_MOTE_FLOOR_CLEAR, EG_MOTE_FLOOR_MAX, EG_MOTE_KINDS};
use dfo_render::elite::sky::{eg_sky_lift, sky_gain, SkyAir, SkyPass, EG_SKY_STEPS_CLASSIC, EG_SKY_STEPS_LANE};
use dfo_render::Gpu;
use dfo_scene::elite::atmos::eg_atmos_of;
use dfo_scene::sd::steps_law::{SD_GUST_EVERY, SD_GUST_FOR, SD_GUST_WARN};
use serde_json::Value;
use std::f64::consts::PI;

/// src/world/superDungeon/sdRealm.js SD_ISLAND_SIDES: a drawn rim's sides.
pub const SD_ISLAND_SIDES: usize = 48;
/// EG_EDGE_LINE.lift: how far over its floor the edge line lies (m).
pub const EG_EDGE_LIFT: f64 = 0.02;
/// EG_TRACK: a track's dash (m), and its depth under its piece's top (SD_STEP_THICK + 0.12).
pub const EG_TRACK_DASH: f64 = 0.5;
pub const EG_TRACK_UNDER: f64 = 0.6 + 0.12;
/// EG_STREAMERS: how many a section, their length (m), speed (m/s), how high over the course and how far either side.
pub const EG_STREAMERS_N: usize = 7;
pub const EG_STREAMERS_LEN: f64 = 2.2;
pub const EG_STREAMERS_MPS: f64 = 9.0;
pub const EG_STREAMERS_LO: f64 = 0.5;
pub const EG_STREAMERS_HI: f64 = 1.9;
pub const EG_STREAMERS_REACH: f64 = 7.0;
/// EG_MIST: how far under its landing a surge's top stops, how high it rises, its colour, the flights' pad (m).
pub const EG_MIST_BELOW: f64 = 0.3;
pub const EG_MIST_RISE: f64 = 3.0;
pub const EG_MIST_COLOR: [f32; 3] = [0.5, 0.5, 0.58];
pub const EG_MIST_PAD: f64 = 3.0;
/// EG_RIM_MIST: the bands that wear it, how far under a rim, how far past it, the least disc, colour, thickness, most.
pub const EG_RIM_MIST_BANDS: [usize; 1] = [1];
pub const EG_RIM_MIST_BELOW: f64 = 2.4;
pub const EG_RIM_MIST_PAD: f64 = 6.0;
pub const EG_RIM_MIST_MIN_R: f64 = 3.0;
pub const EG_RIM_MIST_COLOR: [f32; 3] = [0.36, 0.33, 0.46];
pub const EG_RIM_MIST_ALPHA: f32 = 0.55;
pub const EG_RIM_MIST_MAX: usize = 8;
/// EG_HALO: at most `max` a frame, none past `far` m; a lamp's size and share, a beam foot's size, share and lift.
pub const EG_HALO_MAX: usize = 48;
pub const EG_HALO_FAR: f64 = 120.0;
pub const EG_HALO_LAMP: [f64; 2] = [0.6, 0.5];
pub const EG_HALO_BEAM: [f64; 3] = [1.8, 0.7, 0.3];

type V3 = [f64; 3];

// ── a spec's JSON ──────────────────────────────────────────────────────────────────────────────────────────────

fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}
/// A field the JS reads bare (`b.y`): NaN when it is not a number.
fn nan(v: &Value, k: &str) -> f64 {
    num(v, k).unwrap_or(f64::NAN)
}
/// A field the JS reads with `?? 0`.
fn or0(v: &Value, k: &str) -> f64 {
    num(v, k).unwrap_or(0.0)
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// egToDungeon: hall `spec`'s frame point in the scene's (realmToDungeon of its `x0` along).
pub fn eg_to_dungeon(spec: &Value, x: f64, y: f64, z: f64) -> V3 {
    [SD_REALM_ORIGIN[0] + (nan(spec, "x0") + x), SD_REALM_ORIGIN[1] + y, SD_REALM_ORIGIN[2] + z]
}
/// egIsleDisc: one of Grath's islands (they fall: the spans draw them).
pub fn eg_isle_disc(spec: &Value, d: &Value) -> bool {
    text(d, "role") == "isle" && text(spec, "kind") == "court"
}
fn wall_band(spec: &Value, b: &Value) -> bool {
    text(spec, "variant") == "fallingwall" && text(b, "role") == "walk"
}

// ── THE EDGE LINE and the tracks ───────────────────────────────────────────────────────────────────────────────

/// A circle's edge line and tracks, six floats a segment (the scene's frame).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EgEdges {
    pub edge: Vec<f32>,
    pub track: Vec<f32>,
}

/// egCircleEdges over the circle's `specs`: every rim (never Grath's isles), each band's two sides (never a passage's,
/// a Falling Wall's or a Collapsing Tube's), each lane's sides and its ends over the void (`open_ends(spec, lane)`:
/// egLaneOpenEnds' bits, 1 its a end, 2 its b end), and every Rail's and Drum's track ticked at each end.
pub fn eg_circle_edges(specs: &[Value], open_ends: &dyn Fn(&Value, &Value) -> u8) -> EgEdges {
    let mut out = EgEdges::default();
    fn seg(out: &mut Vec<f32>, a: V3, b: V3) {
        out.extend([a[0], a[1], a[2], b[0], b[1], b[2]].map(|v| v as f32));
    }
    let lift = EG_EDGE_LIFT;
    for spec in specs {
        let p = |x, y, z| eg_to_dungeon(spec, x, y, z);
        for d in list(spec, "discs") {
            if eg_isle_disc(spec, d) {
                continue;
            }
            let (x, y, z, r) = (nan(d, "x"), or0(d, "y") + lift, nan(d, "z"), nan(d, "r"));
            for k in 0..SD_ISLAND_SIDES {
                let a0 = (k as f64 / SD_ISLAND_SIDES as f64) * PI * 2.0;
                let a1 = ((k + 1) as f64 / SD_ISLAND_SIDES as f64) * PI * 2.0;
                seg(&mut out.edge, p(x + a0.cos() * r, y, z + a0.sin() * r), p(x + a1.cos() * r, y, z + a1.sin() * r));
            }
        }
        for b in list(spec, "bands") {
            if text(b, "role") == "cave" || wall_band(spec, b) || text(b, "role") == "tube" {
                continue;
            }
            let y = nan(b, "y") + 0.124 + lift;
            for s in [-1.0, 1.0] {
                let x = nan(b, "x") + s * nan(b, "halfW");
                seg(&mut out.edge, p(x, y, nan(b, "z0")), p(x, y, nan(b, "z1")));
            }
        }
        for l in list(spec, "lanes") {
            let (ax, az, bx, bz, hw) = (nan(l, "ax"), nan(l, "az"), nan(l, "bx"), nan(l, "bz"), nan(l, "hw"));
            let (dx, dz) = (bx - ax, bz - az);
            let len = match dx.hypot(dz) {
                v if v == 0.0 || v.is_nan() => 1.0,
                v => v,
            };
            let (nx, nz, y) = (-dz / len, dx / len, or0(l, "y") + lift);
            for s in [-1.0, 1.0] {
                seg(&mut out.edge, p(ax + s * nx * hw, y, az + s * nz * hw), p(bx + s * nx * hw, y, bz + s * nz * hw));
            }
            let open = open_ends(spec, l);
            if open & 1 != 0 {
                seg(&mut out.edge, p(ax + nx * hw, y, az + nz * hw), p(ax - nx * hw, y, az - nz * hw));
            }
            if open & 2 != 0 {
                seg(&mut out.edge, p(bx + nx * hw, y, bz + nz * hw), p(bx - nx * hw, y, bz - nz * hw));
            }
        }
        for s in list(spec, "steps") {
            let kind = text(s, "kind");
            if (kind != "rail" && kind != "drum") || {
                let amp = nan(s, "amp");
                amp.is_nan() || amp <= 0.0
            } {
                continue;
            }
            let (amp, d, w, z) = (nan(s, "amp"), nan(s, "d"), nan(s, "w"), nan(s, "z"));
            let (y, z0, z1) = (nan(s, "y") - EG_TRACK_UNDER, z - amp - d / 2.0, z + amp + d / 2.0);
            for side in [-1.0, 1.0] {
                let x = nan(s, "x") + side * (w / 2.0 - 0.2);
                seg(&mut out.track, p(x, y, z0), p(x, y, z1));
            }
            for side in [-1.0, 1.0] {
                for zz in [z0, z1] {
                    let x = nan(s, "x") + side * (w / 2.0 - 0.2);
                    seg(&mut out.track, p(x - EG_TRACK_DASH / 2.0, y, zz), p(x + EG_TRACK_DASH / 2.0, y, zz));
                }
            }
        }
    }
    out
}

// ── THE GUST'S STREAMERS ───────────────────────────────────────────────────────────────────────────────────────

/// A run of Gust pieces on one road's line in a hall (its hall's frame): x, its lowest and highest y, its z span.
#[derive(Clone, Debug, PartialEq)]
pub struct GustSection {
    /// The hall's index in the circle's specs.
    pub hall: usize,
    pub road: f64,
    pub span: Option<Value>,
    pub x: f64,
    pub y: f64,
    pub y1: f64,
    pub z0: f64,
    pub z1: f64,
}

/// egGustSections: each hall's runs of Gust pieces, a run a span link's, on its own road.
pub fn eg_gust_sections(specs: &[Value]) -> Vec<GustSection> {
    let mut out: Vec<GustSection> = Vec::new();
    for (hall, spec) in specs.iter().enumerate() {
        for road in [0.0, 1.0] {
            let mut run: Option<usize> = None;
            for q in list(spec, "steps") {
                if or0(q, "road") != road {
                    continue;
                }
                if text(q, "kind") != "gust" {
                    run = None;
                    continue;
                }
                let span = q.get("span").cloned();
                if run.is_some_and(|r| out[r].span != span) {
                    run = None;
                }
                let (y, z, d) = (nan(q, "y"), nan(q, "z"), nan(q, "d"));
                let r = *run.get_or_insert_with(|| {
                    out.push(GustSection {
                        hall,
                        road,
                        span,
                        x: nan(q, "x"),
                        y,
                        y1: y,
                        z0: z - d / 2.0 - 4.0,
                        z1: 0.0,
                    });
                    out.len() - 1
                });
                let g = &mut out[r];
                g.y = g.y.min(y);
                g.y1 = g.y1.max(y);
                g.z1 = z + d / 2.0 + 4.0;
            }
        }
    }
    out
}

/// src/world/superDungeon/sdSteps.js breathSeen: the way the gust at `t` blows (+1 or -1, 0 when none is due) and how far through its span.
pub fn breath_seen(t: f64) -> (f64, f64) {
    let n = ((t + SD_GUST_WARN) / SD_GUST_EVERY).floor();
    let u = t + SD_GUST_WARN - n * SD_GUST_EVERY;
    let span = SD_GUST_WARN + SD_GUST_FOR;
    if u < span {
        (if n % 2.0 == 0.0 { 1.0 } else { -1.0 }, u / span)
    } else {
        (0.0, 0.0)
    }
}

/// egStreamersAt: the streamers at `t` (six floats a segment, the scene's frame) and an alpha each, blowing the way the
/// breath will from its rise through the gust - none between; at most `room` segments.
pub fn eg_streamers_at(specs: &[Value], sections: &[GustSection], t: f64, room: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut segs, mut alphas) = (Vec::new(), Vec::new());
    let (dir, k) = breath_seen(t);
    if dir == 0.0 {
        return (segs, alphas);
    }
    let a = (k * 3.0).min(1.0) * (1.0 - (k - 0.85).max(0.0) / 0.15);
    for g in sections {
        for i in 0..EG_STREAMERS_N {
            if alphas.len() + 1 > room {
                return (segs, alphas);
            }
            let fi = i as f64;
            let z = g.z0 + ((fi + 0.5) / EG_STREAMERS_N as f64) * (g.z1 - g.z0);
            let y = g.y + EG_STREAMERS_LO + ((fi * 0.618) % 1.0) * (EG_STREAMERS_HI - EG_STREAMERS_LO);
            let run = 2.0 * EG_STREAMERS_REACH + EG_STREAMERS_LEN;
            let x0 = -EG_STREAMERS_REACH + (((t * EG_STREAMERS_MPS + fi * 3.7) % run + run) % run) - EG_STREAMERS_LEN;
            let xa = if dir > 0.0 { x0 } else { -x0 };
            let xb = xa + dir * EG_STREAMERS_LEN;
            let spec = &specs[g.hall];
            let (pa, pb) = (eg_to_dungeon(spec, g.x + xa, y, z), eg_to_dungeon(spec, g.x + xb, y, z));
            segs.extend([pa[0], pa[1], pa[2], pb[0], pb[1], pb[2]].map(|v| v as f32));
            alphas.push(a as f32);
        }
    }
    (segs, alphas)
}

// ── THE MIST ───────────────────────────────────────────────────────────────────────────────────────────────────

/// A mist surge's sheet, made once a circle: its hazard, its box in the scene's frame and the frame's height.
#[derive(Clone, Debug)]
pub struct MistSource {
    pub hz: Hazard,
    pub rect: [f64; 4],
    pub oy: f64,
}

/// egMistSheets: each mist surge of a circle as a sheet - over its Mist Stair's passage, or over the Sinking Stair's
/// flights past it.
pub fn eg_mist_sheets(specs: &[Value]) -> Vec<MistSource> {
    let mut out = Vec::new();
    for spec in specs {
        let sheet = |hz: &Value, x0: f64, z0: f64, x1: f64, z1: f64| {
            let (a, b) = (eg_to_dungeon(spec, x0, 0.0, z0), eg_to_dungeon(spec, x1, 0.0, z1));
            MistSource {
                hz: Hazard::from_json(hz),
                rect: [a[0].min(b[0]), a[2].min(b[2]), a[0].max(b[0]), a[2].max(b[2])],
                oy: a[1],
            }
        };
        for hz in list(spec, "hazards") {
            if text(hz, "kind") != "mist" {
                continue;
            }
            let hzz = nan(hz, "z");
            let cave = list(spec, "caves")
                .iter()
                .find(|c| text(c, "kit") == "mist" && hzz >= nan(c, "z0") - 1.0 && hzz <= nan(c, "z1"));
            if let Some(q) = cave {
                let (x, hw) = (nan(q, "x"), nan(q, "halfW"));
                out.push(sheet(hz, x - hw, nan(q, "z0"), x + hw, nan(q, "z1")));
                continue;
            }
            let fl: Vec<&Value> =
                list(spec, "steps").iter().filter(|t| text(t, "kind") == "sink" && nan(t, "z") >= hzz - 1.0).collect();
            if fl.is_empty() {
                continue;
            }
            let fold = |f: &dyn Fn(&Value) -> f64, min: bool| {
                fl.iter().map(|t| f(t)).fold(if min { f64::INFINITY } else { f64::NEG_INFINITY }, |a, b| {
                    if min {
                        a.min(b)
                    } else {
                        a.max(b)
                    }
                })
            };
            out.push(sheet(
                hz,
                fold(&|t| nan(t, "x") - nan(t, "w") / 2.0, true) - EG_MIST_PAD,
                fold(&|t| nan(t, "z") - nan(t, "d") / 2.0, true) - EG_MIST_PAD,
                fold(&|t| nan(t, "x") + nan(t, "w") / 2.0, false) + EG_MIST_PAD,
                fold(&|t| nan(t, "z") + nan(t, "d") / 2.0, false) + EG_MIST_PAD,
            ));
        }
    }
    out
}

/// egMistSheetsAt: the sheets risen at `t` (the shared clock, s) - their line the surge's, never past EG_MIST.below
/// under its landing; none while the mist lies low.
pub fn eg_mist_sheets_at(sheets: &[MistSource], t: f64) -> Vec<MistSheet> {
    let mut out = Vec::new();
    for m in sheets {
        let line = eg_mist_at(&m.hz, t);
        if line.is_nan() || line <= 0.05 {
            continue;
        }
        let top = line.min(EG_MIST_RISE - EG_MIST_BELOW);
        out.push(MistSheet {
            rect: m.rect.map(|v| v as f32),
            y: (m.oy + m.hz.y.unwrap_or(f64::NAN) + top) as f32,
            alpha: (line / 1.5).min(1.0) as f32,
            round: false,
        });
    }
    out
}

/// egRimMists: THE CAIRN'S MIST SHEETS for hall `spec` in band `band` - one under each disc of at least
/// EG_RIM_MIST.minR (round, never an isle), then each open band (square), the largest first, each EG_RIM_MIST.below
/// under the lowest top of every floor its footprint meets. None outside the bands that wear it.
pub fn eg_rim_mists(spec: &Value, band: usize) -> Vec<MistSheet> {
    let mut out = Vec::new();
    if !EG_RIM_MIST_BANDS.contains(&band) {
        return out;
    }
    let mut floors: Vec<[f64; 5]> = Vec::new();
    for d in list(spec, "discs") {
        let (x, z, r) = (nan(d, "x"), nan(d, "z"), nan(d, "r"));
        floors.push([x - r, z - r, x + r, z + r, or0(d, "y")]);
    }
    for b in list(spec, "bands") {
        let (x, hw, z0, z1) = (nan(b, "x"), nan(b, "halfW"), nan(b, "z0"), nan(b, "z1"));
        floors.push([x - hw, z0.min(z1), x + hw, z0.max(z1), or0(b, "y")]);
    }
    for l in list(spec, "lanes") {
        let (ax, az, bx, bz, hw) = (nan(l, "ax"), nan(l, "az"), nan(l, "bx"), nan(l, "bz"), nan(l, "hw"));
        floors.push([ax.min(bx) - hw, az.min(bz) - hw, ax.max(bx) + hw, az.max(bz) + hw, or0(l, "y")]);
    }
    for q in list(spec, "ramps") {
        let (ax, az, bx, bz, hw) = (nan(q, "ax"), nan(q, "az"), nan(q, "bx"), nan(q, "bz"), nan(q, "hw"));
        floors.push([
            ax.min(bx) - hw,
            az.min(bz) - hw,
            ax.max(bx) + hw,
            az.max(bz) + hw,
            nan(q, "y0").min(nan(q, "y1")),
        ]);
    }
    for s in list(spec, "steps") {
        let r = or0(s, "amp") + or0(s, "w").max(or0(s, "d")) / 2.0;
        let (x, z) = (nan(s, "x"), nan(s, "z"));
        floors.push([x - r, z - r, x + r, z + r, or0(s, "y")]);
    }
    let low_under = |x0: f64, z0: f64, x1: f64, z1: f64| {
        floors
            .iter()
            .filter(|g| g[0] < x1 && g[2] > x0 && g[1] < z1 && g[3] > z0)
            .fold(f64::INFINITY, |y, g| y.min(g[4]))
    };
    let p = EG_RIM_MIST_PAD;
    // (area, box, round)
    let mut cands: Vec<(f64, [f64; 4], bool)> = Vec::new();
    for d in list(spec, "discs") {
        let (x, z, r) = (nan(d, "x"), nan(d, "z"), nan(d, "r"));
        if r >= EG_RIM_MIST_MIN_R && !eg_isle_disc(spec, d) {
            cands.push((r * r * PI, [x - r - p, z - r - p, x + r + p, z + r + p], true));
        }
    }
    for b in list(spec, "bands") {
        if text(b, "role") != "cave" {
            let (x, hw, z0, z1) = (nan(b, "x"), nan(b, "halfW"), nan(b, "z0"), nan(b, "z1"));
            cands.push((2.0 * hw * (z1 - z0).abs(), [x - hw - p, z0.min(z1) - p, x + hw + p, z0.max(z1) + p], false));
        }
    }
    // Array.prototype.sort is stable: the largest first, ties in the order laid
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, c, round) in cands {
        if out.len() >= EG_RIM_MIST_MAX {
            break;
        }
        let y = low_under(c[0], c[1], c[2], c[3]);
        if !y.is_finite() {
            continue;
        }
        let a = eg_to_dungeon(spec, c[0], y - EG_RIM_MIST_BELOW, c[1]);
        let b = eg_to_dungeon(spec, c[2], y - EG_RIM_MIST_BELOW, c[3]);
        out.push(MistSheet {
            rect: [a[0].min(b[0]), a[2].min(b[2]), a[0].max(b[0]), a[2].max(b[2])].map(|v| v as f32),
            y: a[1] as f32,
            alpha: EG_RIM_MIST_ALPHA,
            round,
        });
    }
    out
}

// ── THE AIR ────────────────────────────────────────────────────────────────────────────────────────────────────

/// egMoteFloors: the hall's floors for the motes, eight floats each (the scene's frame) - every disc, band, passage,
/// ramp and lane, and each road's run of pieces as one box; at most EG_MOTE_FLOOR.max.
pub fn eg_mote_floors(spec: &Value) -> Vec<[f32; 8]> {
    let mut out: Vec<[f32; 8]> = Vec::new();
    let clear = EG_MOTE_FLOOR_CLEAR;
    let mut put = |f: [f64; 8]| {
        if out.len() < EG_MOTE_FLOOR_MAX {
            out.push(f.map(|v| v as f32));
        }
    };
    let pt = |x, y, z| eg_to_dungeon(spec, x, y, z);
    let rect = |put: &mut dyn FnMut([f64; 8]), x0: f64, z0: f64, x1: f64, z1: f64, top: f64, low: f64, clear: f64| {
        let (a, b) = (pt(x0, top, z0), pt(x1, top, z1));
        put([1.0, a[0].min(b[0]), a[2].min(b[2]), a[0].max(b[0]), a[2].max(b[2]), pt(0.0, low, 0.0)[1], a[1], clear]);
    };
    for d in list(spec, "discs") {
        let c = pt(nan(d, "x"), or0(d, "y"), nan(d, "z"));
        put([0.0, c[0], c[2], nan(d, "r"), c[1], 0.0, c[1], clear]);
    }
    let caves = list(spec, "caves");
    for b in list(spec, "bands") {
        let (x, hw, z0, z1) = (nan(b, "x"), nan(b, "halfW"), nan(b, "z0"), nan(b, "z1"));
        let cave = (text(b, "role") == "cave")
            .then(|| {
                caves
                    .iter()
                    .find(|q| (nan(q, "x") - x).abs() < 0.01 && z0 >= nan(q, "z0") - 0.01 && z1 <= nan(q, "z1") + 0.01)
            })
            .flatten();
        let cl = cave.map_or(clear, |q| nan(q, "height") + 1.0);
        rect(&mut put, x - hw, z0.min(z1), x + hw, z0.max(z1), or0(b, "y") + 0.124, or0(b, "y"), cl);
    }
    for q in caves {
        let (y, yb) = (or0(q, "y"), num(q, "yB").unwrap_or(or0(q, "y")));
        let (x, hw) = (nan(q, "x"), nan(q, "halfW"));
        rect(&mut put, x - hw, nan(q, "z0"), x + hw, nan(q, "z1"), y.max(yb), y.min(yb), nan(q, "height") + 1.0);
    }
    for q in list(spec, "ramps") {
        let pad = num(q, "hw").unwrap_or(1.0);
        let (ax, az, bx, bz, y0, y1) =
            (nan(q, "ax"), nan(q, "az"), nan(q, "bx"), nan(q, "bz"), nan(q, "y0"), nan(q, "y1"));
        rect(
            &mut put,
            ax.min(bx) - pad,
            az.min(bz) - pad,
            ax.max(bx) + pad,
            az.max(bz) + pad,
            y0.max(y1),
            y0.min(y1),
            clear,
        );
    }
    for l in list(spec, "lanes") {
        let (a, b) = (pt(nan(l, "ax"), or0(l, "y"), nan(l, "az")), pt(nan(l, "bx"), or0(l, "y"), nan(l, "bz")));
        put([2.0, a[0], a[2], b[0], b[2], nan(l, "hw"), a[1], clear]);
    }
    for road in [0.0, 1.0] {
        let (mut x0, mut z0, mut x1, mut z1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        let (mut top, mut low) = (f64::NEG_INFINITY, f64::INFINITY);
        for s in list(spec, "steps") {
            if or0(s, "road") != road {
                continue;
            }
            let reach = or0(s, "amp") + or0(s, "w").max(or0(s, "d")) / 2.0;
            let (x, z, y) = (nan(s, "x"), nan(s, "z"), or0(s, "y"));
            x0 = x0.min(x - reach);
            x1 = x1.max(x + reach);
            z0 = z0.min(z - reach);
            z1 = z1.max(z + reach);
            top = top.max(y);
            low = low.min(y);
        }
        if top > f64::NEG_INFINITY {
            rect(&mut put, x0, z0, x1, z1, top, low, clear);
        }
    }
    out
}

/// A lamp of egCircleLights (the scene's frame): where, its colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lamp {
    pub at: V3,
    pub color: [f64; 3],
}

/// egHalosInto: THE HALOS this frame - every beam's foot in `lights`, then the lamps nearest `eye`, at most
/// EG_HALO.max and none past EG_HALO.far.
pub fn eg_halos(lamps: &[Lamp], lights: &[EgLight], eye: V3) -> Vec<Halo> {
    let mut out = Vec::new();
    for l in lights {
        if out.len() >= EG_HALO_MAX {
            break;
        }
        if l.k != light_kind::BEAM || l.h.is_nan() || l.h <= 0.0 {
            continue;
        }
        let w = f64::from(l.w) / 1.4;
        let wk = if w == 0.0 || w.is_nan() { 1.0 } else { w };
        let k = EG_HALO_BEAM[1] * f64::from(l.a);
        out.push(Halo {
            at: [l.x, (f64::from(l.y) + EG_HALO_BEAM[2]) as f32, l.z],
            size: (EG_HALO_BEAM[0] * wk.min(1.6)) as f32,
            color: l.c.map(|c| (f64::from(c) * k) as f32),
        });
    }
    let d2 = |l: &Lamp| (0..3).map(|i| (l.at[i] - eye[i]) * (l.at[i] - eye[i])).sum::<f64>();
    let mut near: Vec<(f64, usize)> = lamps
        .iter()
        .enumerate()
        .map(|(i, l)| (d2(l), i))
        .filter(|(d, _)| d.is_nan() || *d <= EG_HALO_FAR * EG_HALO_FAR)
        .collect();
    near.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, i) in near {
        if out.len() >= EG_HALO_MAX {
            break;
        }
        let l = &lamps[i];
        out.push(Halo {
            at: l.at.map(|v| v as f32),
            size: EG_HALO_LAMP[0] as f32,
            color: l.color.map(|c| (c * EG_HALO_LAMP[1]) as f32),
        });
    }
    out
}

/// The band's air as the sky's painters read it, a band each (dfo-scene `elite::atmos`).
pub fn eg_sky_air() -> [SkyAir; 4] {
    [0, 1, 2, 3].map(|b| {
        let a = eg_atmos_of(b);
        SkyAir { sky: a.sky.clone(), key_dir: a.key_dir }
    })
}

/// EG_MOTE_COLOURS: each kind's cold and hot colour, by id, from the band whose air holds it.
pub fn eg_mote_colours() -> [([f64; 3], [f64; 3]); 6] {
    EG_MOTE_KINDS.map(|k| {
        (0..4)
            .find_map(|b| eg_atmos_of(b).motes.iter().find(|m| m.kind == k.name).map(|m| (m.lo, m.hi)))
            .unwrap_or_else(|| panic!("the mote kind {} is no band's", k.name))
    })
}

/// A band's motes (its air's `motes`), for the pass's layout.
pub fn eg_band_motes(band: usize) -> Vec<BandMotes> {
    eg_atmos_of(band as i32).motes.iter().map(|m| BandMotes { kind: m.kind, n: m.n, lo: m.lo, hi: m.hi }).collect()
}

// ── THE LOOK ───────────────────────────────────────────────────────────────────────────────────────────────────

/// What a pass is built with: the device, the world pass's colour format and the frame's bind group layout.
pub struct LookGpu<'a> {
    pub gpu: &'a Gpu,
    pub format: dfo_render::wgpu::TextureFormat,
    pub frame_layout: &'a dfo_render::wgpu::BindGroupLayout,
}

/// state(): what the look holds.
#[derive(Clone, Debug, PartialEq)]
pub struct LookState {
    pub key: String,
    pub band: usize,
    pub edges: usize,
    pub tracks: usize,
    pub gusts: usize,
    pub mists: usize,
    pub lines: bool,
    pub mist: bool,
    pub sky: bool,
}

/// createEgLookDraw: the look of one breach.
pub struct EgLookDraw {
    /// The phones' tier: the sky's paint a quadrant every fourth call, half the motes.
    pub lite: bool,
    lines: Option<LinePass>,
    mist: Option<MistPass>,
    sky: Option<SkyPass>,
    lights: Option<LightPass>,
    motes: Option<MotesPass>,
    halo: Option<HaloPass>,
    key: String,
    band: usize,
    made: Vec<Value>,
    sections: Vec<GustSection>,
    sheets: Vec<MistSource>,
    edge_count: usize,
    track_count: usize,
    lamps: Vec<Lamp>,
    hall_at: i32,
    hall_motes: i32,
    rims: Vec<MistSheet>,
    halos: usize,
    sky_t: f64,
    air_t: f64,
    sky_steps: f32,
    /// This frame's prepared draws: sky, under, air, over, lights.
    ready: [bool; 5],
}

impl EgLookDraw {
    pub fn new(lite: bool) -> Self {
        EgLookDraw {
            lite,
            lines: None,
            mist: None,
            sky: None,
            lights: None,
            motes: None,
            halo: None,
            key: String::new(),
            band: 0,
            made: Vec::new(),
            sections: Vec::new(),
            sheets: Vec::new(),
            edge_count: 0,
            track_count: 0,
            lamps: Vec::new(),
            hall_at: -1,
            hall_motes: -1,
            rims: Vec::new(),
            halos: 0,
            sky_t: f64::NAN,
            air_t: f64::NAN,
            sky_steps: EG_SKY_STEPS_LANE,
            ready: [false; 5],
        }
    }

    /// The circle the screen stands in (its seed, number and span decrees) and its five halls' `specs`: its edges made
    /// once, its streamers' and mist's places kept, its `lamps` (egCircleLights) for the halos. Made again when the halls
    /// are no longer the ones it was made from (a breach of another law's halls). Answers whether it changed.
    #[allow(clippy::too_many_arguments)]
    pub fn set_circle(
        &mut self,
        g: &LookGpu,
        seed: u32,
        c: f64,
        geo: i32,
        specs: Vec<Value>,
        open_ends: &dyn Fn(&Value, &Value) -> u8,
        lamps: Vec<Lamp>,
    ) -> bool {
        let k = format!("{seed}:{c}:{geo}");
        if k == self.key && specs == self.made {
            return false;
        }
        self.key = k;
        self.band = eg_band_of_circle(c);
        let edges = eg_circle_edges(&specs, open_ends);
        self.sections = eg_gust_sections(&specs);
        self.sheets = eg_mist_sheets(&specs);
        self.made = specs;
        self.edge_count = edges.edge.len() / 6;
        self.track_count = edges.track.len() / 6;
        let lines = self.lines.get_or_insert_with(|| LinePass::new(&g.gpu.device, g.format, g.frame_layout));
        lines.set_circle(&g.gpu.device, &edges.edge, &edges.track);
        self.lamps = lamps;
        self.hall_at = -1;
        self.hall_motes = -1;
        true
    }

    /// standAt: the hall `eye` stands in - the nearest of the circle's along the level - and, when it changes, its rim
    /// sheets (the Cairn's).
    fn stand_at(&mut self, eye: V3) -> Option<usize> {
        if self.made.is_empty() {
            return None;
        }
        let ex = eye[0] - SD_REALM_ORIGIN[0];
        let mut h = 0;
        for j in 1..self.made.len() {
            if (nan(&self.made[j], "x0") - ex).abs() < (nan(&self.made[h], "x0") - ex).abs() {
                h = j;
            }
        }
        if h as i32 != self.hall_at {
            self.hall_at = h as i32;
            self.rims = eg_rim_mists(&self.made[h], self.band);
        }
        Some(h)
    }

    /// THE SKY: the band's, fetched from its painted map (`gain` the realm's light against its fog, `fog` the frame's
    /// fog colour - else the band's own); `seconds` the sky's clock, kept for the paint. Nothing until the map holds it.
    pub fn prep_sky(&mut self, g: &LookGpu, seconds: f64, fog: Option<[f32; 3]>, gain: f64) -> bool {
        self.ready[0] = false;
        if self.key.is_empty() {
            return false;
        }
        let lite = self.lite;
        let sky =
            self.sky.get_or_insert_with(|| SkyPass::new(&g.gpu.device, g.format, g.frame_layout, eg_sky_air(), lite));
        self.sky_t = seconds;
        let fog = fog.unwrap_or_else(|| eg_atmos_of(self.band as i32).fog_color.map(|v| v as f32));
        self.ready[0] = sky.set(g.gpu, self.band as i32, gain, fog, self.sky_steps);
        self.ready[0]
    }

    /// THE SKY'S PAINT: the band's map's next quadrant (the whole map for a new band) on the sky's clock (the one
    /// `prep_sky` was handed; `ts` until it has been), `lane` the lit lane (its steps). Answers whether it painted.
    pub fn paint_sky(&mut self, g: &LookGpu, lane: bool, ts: f64) -> bool {
        if self.key.is_empty() {
            return false;
        }
        let lite = self.lite;
        let sky =
            self.sky.get_or_insert_with(|| SkyPass::new(&g.gpu.device, g.format, g.frame_layout, eg_sky_air(), lite));
        self.sky_steps = if lane { EG_SKY_STEPS_LANE } else { EG_SKY_STEPS_CLASSIC };
        sky.paint(g.gpu, self.band as i32, if self.sky_t.is_finite() { self.sky_t } else { ts })
    }

    /// THE MIST, before the telegraphs and the lines: each surge's sheet on the shared clock `ts`, and the Cairn's
    /// sheets under the rims of the hall the eye stands in, held still.
    pub fn prep_under(&mut self, g: &LookGpu, eye: V3, ts: f64) -> bool {
        self.ready[1] = false;
        if self.key.is_empty() {
            return false;
        }
        self.stand_at(eye);
        let at = eg_mist_sheets_at(&self.sheets, ts);
        if at.is_empty() && self.rims.is_empty() {
            return false;
        }
        let mist = self.mist.get_or_insert_with(|| MistPass::new(&g.gpu.device, g.format, g.frame_layout));
        mist.begin();
        let mut drew = mist.add(g.gpu, &at, EG_MIST_COLOR, ts, EG_MIST_STEPS);
        let rim_t = if self.air_t.is_finite() { self.air_t } else { ts };
        drew |= mist.add(g.gpu, &self.rims, EG_RIM_MIST_COLOR, rim_t, EG_MIST_STEPS);
        self.ready[1] = drew;
        drew
    }

    /// THE AIR, after the mist and before the fight's pass: the band's motes about the hall `eye` stands in (held where
    /// they stood while `still`), and the halos of the lamps and the way's beams' feet (`list` egSpireLights' answer);
    /// `fog` the frame's fog colour, `lane` the lit lane (the halos' gain), `proj5` the projection's [5], the world
    /// image `vw` x `vh` px.
    #[allow(clippy::too_many_arguments)]
    pub fn prep_air(
        &mut self,
        g: &LookGpu,
        eye: V3,
        ts: f64,
        fog: Option<[f32; 3]>,
        lane: bool,
        still: bool,
        list: &[EgLight],
        proj5: f32,
        vw: f32,
        vh: f32,
    ) -> bool {
        self.ready[2] = false;
        if self.key.is_empty() {
            return false;
        }
        let spec = self.stand_at(eye);
        if !still || !self.air_t.is_finite() {
            self.air_t = ts;
        }
        let (lite, band) = (self.lite, self.band);
        let motes = self
            .motes
            .get_or_insert_with(|| MotesPass::new(&g.gpu.device, g.format, g.frame_layout, &eg_mote_colours(), lite));
        let mut drew = false;
        if let Some(h) = spec {
            motes.set_band(&g.gpu.device, band as i32, &eg_band_motes(band));
            if self.hall_motes != self.hall_at {
                let s = &self.made[h];
                motes.set_hall(&eg_mote_floors(s), eg_to_dungeon(s, 0.0, 0.0, 0.0).map(|v| v as f32));
                self.hall_motes = self.hall_at;
            }
            let gain = eg_sky_lift(sky_gain(fog, eg_atmos_of(band as i32).fog_color));
            let eye32 = eye.map(|v| v as f32);
            drew = motes.set(g.gpu, eye32, self.air_t, gain, proj5, vw, vh);
        }
        let halos = eg_halos(&self.lamps, list, eye);
        self.halos = halos.len();
        if !halos.is_empty() {
            let halo = self.halo.get_or_insert_with(|| HaloPass::new(&g.gpu.device, g.format, g.frame_layout));
            if halo.set(g.gpu, &halos, if lane { SD_HALO_GAIN_LANE } else { SD_HALO_GAIN_CLASSIC }) {
                drew = true;
            }
        } else if let Some(h) = &mut self.halo {
            h.set(g.gpu, &[], 0.0);
        }
        self.ready[2] = drew;
        drew
    }

    /// THE LINES, last over the fight: the circle's edges and tracks, the Gust's streamers on the shared clock `ts`,
    /// `trail` THE TRAIL's segments (six floats each), in the danger palette `palette` (its safety and hazard; None the
    /// Standard), on a world image `vw` x `vh` px.
    pub fn prep_over(
        &mut self,
        g: &LookGpu,
        ts: f64,
        palette: Option<([f32; 3], [f32; 3])>,
        vw: f32,
        vh: f32,
        trail: &[f32],
    ) -> bool {
        self.ready[3] = false;
        let Some(lines) = (!self.key.is_empty()).then_some(self.lines.as_mut()).flatten() else { return false };
        lines.palette(palette.map(|p| p.0), palette.map(|p| p.1));
        let (segs, alphas) = if self.sections.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            eg_streamers_at(&self.made, &self.sections, ts, EG_STREAMERS_MAX)
        };
        self.ready[3] = lines.set(g.gpu, &segs, &alphas, trail, ts, vw, vh);
        self.ready[3]
    }

    /// THE LIGHTS, after the lines: `list` egSpireLights' answer for this frame, `still` reduced motion.
    pub fn prep_lights(&mut self, g: &LookGpu, eye: V3, view: &Mat4, ts: f64, list: &[EgLight], still: bool) -> bool {
        self.ready[4] = false;
        if self.key.is_empty() || list.is_empty() {
            return false;
        }
        let lights = self.lights.get_or_insert_with(|| LightPass::new(&g.gpu.device, g.format, g.frame_layout));
        self.ready[4] = lights.set(g.gpu, list, eye.map(|v| v as f32), view, ts, still);
        self.ready[4]
    }

    pub fn draw_sky(&self, pass: &mut dfo_render::wgpu::RenderPass<'_>) {
        if let (true, Some(p)) = (self.ready[0], &self.sky) {
            p.draw(pass);
        }
    }
    pub fn draw_under(&self, pass: &mut dfo_render::wgpu::RenderPass<'_>) {
        if let (true, Some(p)) = (self.ready[1], &self.mist) {
            p.draw(pass);
        }
    }
    pub fn draw_air(&self, pass: &mut dfo_render::wgpu::RenderPass<'_>) {
        if !self.ready[2] {
            return;
        }
        if let Some(p) = &self.motes {
            p.draw(pass);
        }
        if let (true, Some(p)) = (self.halos > 0, &self.halo) {
            p.draw(pass);
        }
    }
    pub fn draw_over(&self, pass: &mut dfo_render::wgpu::RenderPass<'_>) {
        if let (true, Some(p)) = (self.ready[3], &self.lines) {
            p.draw(pass);
        }
    }
    pub fn draw_lights(&self, pass: &mut dfo_render::wgpu::RenderPass<'_>) {
        if let (true, Some(p)) = (self.ready[4], &self.lights) {
            p.draw(pass);
        }
    }

    /// state(): what the look holds (tests, stats).
    pub fn state(&self) -> LookState {
        LookState {
            key: self.key.clone(),
            band: self.band,
            edges: self.edge_count,
            tracks: self.track_count,
            gusts: self.sections.len(),
            mists: self.sheets.len(),
            lines: self.lines.is_some(),
            mist: self.mist.is_some(),
            sky: self.sky.is_some(),
        }
    }

    /// airState()'s counts: the halos and rim sheets of the frame, the hall the eye stands in, the circle's lamps.
    pub fn air_counts(&self) -> (usize, usize, i32, usize) {
        (self.halos, self.rims.len(), self.hall_at, self.lamps.len())
    }

    /// release(): out of the breach - every pass freed, the look emptied.
    pub fn release(&mut self) {
        *self = EgLookDraw::new(self.lite);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn hall(x0: f64) -> Value {
        json!({
            "x0": x0, "kind": "court",
            "discs": [{ "x": 0, "z": 0, "y": 0, "r": 6 }, { "x": 0, "z": 20, "r": 2, "role": "isle" }],
            "bands": [{ "x": 0, "z0": 6, "z1": 14, "y": 0, "halfW": 1.5, "role": "walk" },
                      { "x": 0, "z0": 30, "z1": 40, "y": 0, "halfW": 1.5, "role": "cave" }],
            "caves": [{ "x": 0, "z0": 30, "z1": 40, "y": 0, "height": 3, "halfW": 1.5, "kit": "mist" }],
            "lanes": [{ "ax": 0, "az": 14, "bx": 0, "bz": 18, "hw": 1 }],
            "steps": [{ "kind": "rail", "x": 4, "y": 1, "z": 10, "w": 2, "d": 2, "amp": 3 },
                      { "kind": "gust", "x": 8, "y": 0, "z": 50, "d": 2, "span": 1 },
                      { "kind": "gust", "x": 8, "y": 2, "z": 54, "d": 2, "span": 1 }],
            "hazards": [{ "kind": "mist", "z": 32, "y": -1, "phase": 0 }],
        })
    }

    #[test]
    fn the_edges_ring_every_rim_but_an_isle_and_track_every_rail() {
        let e = eg_circle_edges(&[hall(0.0)], &|_, _| 1);
        // 48 rim sides, the walk's two sides (never the passage's), the lane's two and its open a end
        assert_eq!(e.edge.len() / 6, 48 + 2 + 2 + 1);
        // a rail: two runs and four ticks
        assert_eq!(e.track.len() / 6, 6);
        // the rim's first point: the disc's edge at +x, over its floor by the lift, in the scene's frame
        assert_eq!(&e.edge[..3], &[(25.6 + 6.0) as f32, 0.02, 25.6]);
    }

    #[test]
    fn a_gust_run_is_one_section_and_its_streamers_blow_only_in_the_breath() {
        let specs = [hall(0.0)];
        let s = eg_gust_sections(&specs);
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].y, s[0].y1, s[0].z0, s[0].z1), (0.0, 2.0, 45.0, 59.0));
        assert_eq!(breath_seen(0.5), (1.0, 0.75));
        assert_eq!(breath_seen(5.5), (-1.0, 0.25));
        assert_eq!(breath_seen(2.0), (0.0, 0.0));
        assert!(eg_streamers_at(&specs, &s, 2.0, 64).0.is_empty());
        let (segs, a) = eg_streamers_at(&specs, &s, 0.5, 64);
        assert_eq!((segs.len(), a.len()), (EG_STREAMERS_N * 6, EG_STREAMERS_N));
        // node: egStreamersAt(egGustSections([hall(0)]), 0.5, ...)
        #[rustfmt::skip]
        let js: [f64; 12] = [28.899999618530273, 0.5, 71.5999984741211, 31.100000381469727, 0.5, 71.5999984741211,
            32.599998474121094, 1.3652000427246094, 73.5999984741211, 34.79999923706055, 1.3652000427246094, 73.5999984741211];
        assert_eq!(&segs[..12], &js.map(|v| v as f32));
        assert!((a[0] - 1.0).abs() < 1e-6);
        assert_eq!(eg_streamers_at(&specs, &s, 0.5, 3).1.len(), 3);
    }

    #[test]
    fn the_mist_rises_over_its_passage_and_lies_low_between() {
        let specs = [hall(10.0)];
        let m = eg_mist_sheets(&specs);
        assert_eq!(m.len(), 1);
        // node: egMistSheets([hall(10)]) and egMistSheetsAt(sheets, 2)
        assert_eq!((m[0].rect, m[0].oy), ([34.1, 55.6, 37.1, 65.6], 0.0));
        let risen = eg_mist_sheets_at(&m, 2.0);
        assert_eq!(risen.len(), 1);
        assert!((risen[0].y - (-1.0 + 2.7)).abs() < 1e-5 && risen[0].alpha == 1.0);
        assert!(eg_mist_sheets_at(&m, 8.0).is_empty());
    }

    #[test]
    fn the_cairns_rims_lie_under_the_floors_and_only_in_its_band() {
        let h = hall(0.0);
        assert!(eg_rim_mists(&h, 0).is_empty());
        let r = eg_rim_mists(&h, 1);
        // the disc (round, the largest), then the walk (square); never the isle or the passage
        assert_eq!(r.len(), 2);
        assert!(r[0].round && !r[1].round);
        // node: egRimMists(hall(0), 1, [])
        assert_eq!((r[0].rect, r[0].y), ([13.6, 13.6, 37.6, 37.6], -2.4));
        assert_eq!(r[1].rect, [18.1, 25.6, 33.1, 45.6]);
    }

    #[test]
    fn the_floors_and_the_halos_are_laid_as_the_js_lays_them() {
        let f = eg_mote_floors(&hall(0.0));
        // two discs, two bands, the cave, the lane, the road's run
        // node: egMoteFloors(hall(0), out), Float32Array
        #[rustfmt::skip]
        let js: [f64; 56] = [0.0,25.600000381469727,25.600000381469727,6.0,0.0,0.0,0.0,3.0,0.0,25.600000381469727,45.599998474121094,2.0,0.0,0.0,0.0,3.0,1.0,24.100000381469727,31.600000381469727,27.100000381469727,39.599998474121094,0.0,0.12399999797344208,3.0,1.0,24.100000381469727,55.599998474121094,27.100000381469727,65.5999984741211,0.0,0.12399999797344208,4.0,1.0,24.100000381469727,55.599998474121094,27.100000381469727,65.5999984741211,0.0,0.0,4.0,2.0,25.600000381469727,39.599998474121094,25.600000381469727,43.599998474121094,1.0,0.0,3.0,1.0,25.600000381469727,31.600000381469727,34.599998474121094,80.5999984741211,0.0,2.0,3.0];
        assert_eq!(f.concat(), js.map(|v| v as f32).to_vec());
        let lamps = [Lamp { at: [30.0, 0.0, 0.0], color: [1.0; 3] }, Lamp { at: [10.0, 0.0, 0.0], color: [1.0; 3] }];
        let beam = EgLight { k: light_kind::BEAM, w: 1.4, h: 10.0, a: 1.0, c: [1.0; 3], ..Default::default() };
        let h = eg_halos(&lamps, &[beam, EgLight { h: 0.0, ..beam }], [0.0; 3]);
        assert_eq!(h.len(), 3);
        assert_eq!((h[0].size, h[0].at[1]), (1.8, 0.3));
        assert_eq!(h[1].at[0], 10.0, "the nearest lamp first");
        let far = [Lamp { at: [200.0, 0.0, 0.0], color: [1.0; 3] }];
        assert!(eg_halos(&far, &[], [0.0; 3]).is_empty());
    }

    #[test]
    fn every_mote_kind_has_a_bands_colours() {
        let c = eg_mote_colours();
        assert_eq!(c[0], ([0.42, 0.08, 0.03], [1.0, 0.66, 0.26]));
        assert_eq!(eg_band_motes(3).len(), 2);
        assert_eq!(eg_sky_air()[2].sky.len(), 12);
    }
}
