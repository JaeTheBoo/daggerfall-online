//! Holds the road planner, the autopilot, the steering and Travel Options' rules to the JS: each case in
//! conformance/fixtures/travel/route.json is `[name, args, answer]`, written by conformance/travel_route.fixture.mjs.
//! The grids, walks and colliders are the fixture's own made-up patterns, built here the same way.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::type_complexity)] // the JS's NaN comparisons; the case tables

mod common;

use std::collections::HashSet;

use common::{check, f, num};
use dfo_motor::jsmath;
use serde_json::{json, Value};

use dfo_travel::autopilot::{self as ap, Lane, LegOpts, Pt, Rect, TravelAutopilot};
use dfo_travel::options as to;
use dfo_travel::route::{self as rt, Grid, Leg, NativePt, PlanOpts, RingArg, RouteView, Sea, WayOf};
use dfo_travel::steer::{self as st, SteerCollider, SteerFrame, SteerInput, TravelSteer};
use dfo_travel::travel::Pixel;

const P: f64 = 32768.0;

fn to_v(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap()
}
fn b(v: &Value) -> bool {
    to::truthy(v)
}
fn i(v: &Value) -> i64 {
    f(v) as i64
}
fn px(v: &Value) -> Pixel {
    Pixel { x: i(&v[0]), y: i(&v[1]) }
}
fn pt2(v: &Value) -> Pt {
    if v.is_array() {
        [f(&v[0]), f(&v[1])]
    } else {
        [f(&v["x"]), f(&v["z"])]
    }
}
fn npt(v: &Value) -> NativePt {
    NativePt { x: f(&v["x"]), z: f(&v["z"]) }
}
fn opt_npt(v: &Value) -> Option<NativePt> {
    (!v.is_null()).then(|| npt(v))
}
fn rect(v: &Value) -> Rect {
    Rect { x_min: f(&v["xMin"]), z_min: f(&v["zMin"]), x_max: f(&v["xMax"]), z_max: f(&v["zMax"]) }
}
fn rect_json(r: &Rect) -> Value {
    json!({"xMin": num(r.x_min), "zMin": num(r.z_min), "xMax": num(r.x_max), "zMax": num(r.z_max)})
}
fn n2(p: [f64; 2]) -> Value {
    json!([num(p[0]), num(p[1])])
}
fn np_json(p: NativePt) -> Value {
    json!({"x": num(p.x), "z": num(p.z)})
}

// ---- the made-up grids (the fixture's gridOf) ----

struct G {
    w: i64,
    h: i64,
    roads: Option<Vec<u8>>,
    tracks: Option<Vec<u8>>,
    water: Vec<[i64; 4]>,
    off: String,
}
impl G {
    fn of(spec: &Value) -> G {
        let (w, h) = (i(&spec["w"]), i(&spec["h"]));
        let stamp = |lines: &Value| -> Option<Vec<u8>> {
            let lines = lines.as_array()?;
            let mut a = vec![0u8; (w * h) as usize];
            for line in lines {
                let l = line.as_array().unwrap();
                for k in 1..l.len() {
                    let (ax, ay, bx, by) = (i(&l[k - 1][0]), i(&l[k - 1][1]), i(&l[k][0]), i(&l[k][1]));
                    let Some(&(bit, _, _)) = rt::DIR_DELTA.iter().find(|d| d.1 == bx - ax && d.2 == by - ay) else {
                        continue;
                    };
                    if ax < 0 || ay < 0 || bx < 0 || by < 0 || ax >= w || bx >= w || ay >= h || by >= h {
                        continue;
                    }
                    a[(ay * w + ax) as usize] |= bit;
                    a[(by * w + bx) as usize] |= rt::opposite_bit(bit);
                }
            }
            Some(a)
        };
        G {
            w,
            h,
            roads: stamp(&spec["roads"]),
            tracks: stamp(&spec["tracks"]),
            water: spec["water"]
                .as_array()
                .map(|a| a.iter().map(|r| [i(&r[0]), i(&r[1]), i(&r[2]), i(&r[3])]).collect())
                .unwrap_or_default(),
            off: spec["off"].as_str().unwrap_or("sea").to_string(),
        }
    }
    fn wet(&self, x: i64, y: i64) -> bool {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return match self.off.as_str() {
                "land" => false,
                "stripes" => (x + 3 * y).rem_euclid(11) == 0,
                _ => true,
            };
        }
        self.water.iter().any(|&[x0, y0, x1, y1]| x >= x0 && x <= x1 && y >= y0 && y <= y1)
    }
}

fn set_of(v: &Value) -> HashSet<(i64, i64)> {
    v.as_array().map(|a| a.iter().map(|p| (i(&p[0]), i(&p[1]))).collect()).unwrap_or_default()
}

fn plan_case(a: &[Value]) -> Value {
    let g = G::of(&a[0]);
    let o = &a[3];
    let ring: HashSet<(i64, i64)> = if b(&o["ring"]) {
        (-2i64..=2)
            .flat_map(|dy| (-2i64..=2).map(move |dx| (dx, dy)))
            .filter(|(dx, dy)| dx.abs().max(dy.abs()) == 2)
            .map(|(dx, dy)| (-60 + dx, 10 + dy))
            .collect()
    } else {
        HashSet::new()
    };
    let water = |x: i64, y: i64| ring.contains(&(x, y)) || g.wet(x, y);
    let grid =
        Grid { width: g.w, height: g.h, roads: g.roads.as_deref(), tracks: g.tracks.as_deref(), is_water: &water };
    let peaks = set_of(&o["peaks"]);
    let blocked = set_of(&o["blocked"]);
    let ob = |_: i64, _: i64, bx: i64, by: i64, leaving: bool| {
        !leaving && (blocked.contains(&(bx, by)) || peaks.contains(&(bx, by)))
    };
    let peak = |x: i64, y: i64| peaks.contains(&(x, y));
    let apart_v = b(&o["apart"]);
    let apart = |_: Pixel, _: Pixel| apart_v;
    let mut opts = PlanOpts::new(grid);
    if let Some(m) = o["margins"].as_array() {
        opts.margins = m.iter().map(i).collect();
    }
    if !o["maxExpansions"].is_null() {
        opts.max_expansions = f(&o["maxExpansions"]);
    }
    if !o["blocked"].is_null() || !o["peaks"].is_null() {
        opts.open_blocked = Some(&ob);
    }
    if !o["peaks"].is_null() {
        opts.peak_at = Some(&peak);
    }
    if !o["goalExempt"].is_null() {
        opts.goal_exempt = b(&o["goalExempt"]);
    }
    if !o["apart"].is_null() {
        opts.apart = Some(&apart);
    }
    if let Some(s) = o["sea"].as_object() {
        opts.sea = Some(Sea {
            start_sea: s.get("start").and_then(Value::as_str) == Some("sea"),
            again: s.get("again").is_some_and(b),
            goal_sea: s.get("goal").and_then(Value::as_str) == Some("sea"),
            voyage: s.get("voyage").is_some_and(b),
        });
    }
    opts.end_pad = o["endPad"].as_i64().unwrap_or(0);
    opts.cost_law = b(&o["costLaw"]);
    to_v(rt::plan_route(px(&a[1]), px(&a[2]), &opts))
}

/// The fixture's made-up town ring.
fn ring_at(x: i64, y: i64, from: RingArg, to: RingArg) -> Option<Vec<NativePt>> {
    if (3 * x + y).rem_euclid(4) != 0 {
        return None;
    }
    let a = match from {
        RingArg::Step(dx, dy) => (dx * 10 + dy) as f64,
        RingArg::Point(p) => p.x * 0.5,
    };
    let bb = match to {
        RingArg::Step(dx, dy) => (dx * 10 + dy) as f64,
        RingArg::Point(p) => p.z * 0.25,
    };
    let mut pts = vec![NativePt { x: x as f64 * 1000.0 + a, z: y as f64 * 1000.0 + bb }];
    if (x + y) % 2 == 0 {
        pts.push(NativePt { x: x as f64 * 1000.0 - bb, z: y as f64 * 1000.0 + a });
    }
    Some(pts)
}

fn mid(l: &Leg) -> [f64; 2] {
    [(l.x as f64 + 0.5) * P, ((499 - l.y) as f64 + 0.5) * P]
}

fn legs_case(a: &[Value]) -> Value {
    let pixels: Vec<Pixel> = a[0].as_array().unwrap().iter().map(px).collect();
    let kinds: Vec<&str> = a[1].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
    let (mode, odd) = (i(&a[2]), i(&a[3]));
    let bytes: Vec<(i64, i64, String, u8)> = a[4]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (i(&e[0]), i(&e[1]), e[2].as_str().unwrap().to_string(), i(&e[3]) as u8))
        .collect();
    let byte_at =
        |kind: &str, x: i64, y: i64| bytes.iter().find(|e| e.0 == x && e.1 == y && e.2 == kind).map_or(0, |e| e.3);
    let start = (mode >= 1 && !pixels.is_empty()).then(|| {
        let m = mid(&Leg { x: pixels[0].x, y: pixels[0].y, kind: String::new(), at: None, ring: false, line: None });
        NativePt { x: m[0] + 1234.5, z: m[1] - 777.0 }
    });
    let end = (mode == 2 && !pixels.is_empty()).then(|| {
        let p = pixels[pixels.len() - 1];
        let m = mid(&Leg { x: p.x, y: p.y, kind: String::new(), at: None, ring: false, line: None });
        NativePt { x: m[0] - 300.0, z: m[1] + 50.0 }
    });
    let ring: Option<rt::RingAt> = if mode == 0 && odd == 1 { None } else { Some(&ring_at) };
    let legs = rt::route_legs(&pixels, &kinds, ring, start, end, &byte_at);
    let mut draws = Vec::new();
    if let Some(last) = legs.last() {
        let me = start.unwrap_or(NativePt { x: 1000.25, z: -5.0 });
        let lm = mid(last);
        let fin = end.unwrap_or(NativePt { x: lm[0] + 10.0, z: lm[1] - 10.0 });
        let mid_np = |l: &Leg| {
            let m = mid(l);
            NativePt { x: m[0], z: m[1] }
        };
        for place in [false, true] {
            let via = rt::final_road_via(&legs, Some(fin), &mid_np, place);
            let natives = rt::route_draw_points(me, &legs, fin, &mid, via);
            let n = legs.len() as i64;
            let ways_in: [(i64, f64, Option<Vec<NativePt>>, Option<NativePt>); 4] = [
                (0, 0.0, None, None),
                (
                    1,
                    2.0,
                    Some(vec![NativePt { x: 1.0, z: 2.0 }, NativePt { x: 3.0, z: 4.0 }, NativePt { x: 5.0, z: 6.0 }]),
                    Some(NativePt { x: 9.0, z: 9.0 }),
                ),
                (n - 1, -3.0, Some(vec![NativePt { x: 7.0, z: 7.0 }]), None),
                (99, 1.7, None, Some(NativePt { x: 0.0, z: 0.0 })),
            ];
            let ways: Vec<Value> = ways_in
                .into_iter()
                .map(|(i, seg, street, join)| {
                    let route = RouteView { street, join, legs: Some(legs.len()), i: Some(i) };
                    way_json(rt::way_still_to_walk(me, Some(&route), seg, &natives))
                })
                .collect();
            draws.push(json!({
                "via": via.map_or(Value::Null, np_json),
                "natives": natives.iter().map(|d| json!({"p": n2(d.p), "via": to_v(&d.via)})).collect::<Vec<_>>(),
                "ways": ways,
            }));
        }
    }
    json!({"legs": to_v(&legs), "draws": draws})
}

fn way_json(w: Option<(Vec<[f64; 2]>, Vec<WayOf>)>) -> Value {
    let Some((points, of)) = w else { return Value::Null };
    json!({
        "points": points.iter().map(|&p| n2(p)).collect::<Vec<_>>(),
        "of": of.iter().map(|o| match o {
            WayOf::Street => json!("street"),
            WayOf::Join => json!("join"),
            WayOf::Leg(k) => json!(k),
        }).collect::<Vec<_>>(),
    })
}

// ---- the autopilot ----

fn leg_opts(o: &Value) -> LegOpts {
    let pts = |v: &Value| v.as_array().map(|a| a.iter().map(pt2).collect::<Vec<_>>());
    let mut l = LegOpts {
        grow: b(&o["grow"]),
        lane: o["lane"].as_object().map(|_| Lane {
            ax: f(&o["lane"]["ax"]),
            az: f(&o["lane"]["az"]),
            bx: f(&o["lane"]["bx"]),
            bz: f(&o["lane"]["bz"]),
        }),
        path: pts(&o["path"]),
        ahead: pts(&o["ahead"]),
        corner_turn: f(&o["cornerTurn"]),
        ..LegOpts::default()
    };
    if !o["lookMin"].is_null() {
        l.look_min = f(&o["lookMin"]);
    }
    if !o["lookMax"].is_null() {
        l.look_max = f(&o["lookMax"]);
    }
    if !o["edgeArrival"].is_null() {
        l.edge_arrival = Some(b(&o["edgeArrival"]));
    }
    l
}

fn drive_json(d: &ap::Drive) -> Value {
    json!({"yaw": num(d.yaw), "pitch": num(d.pitch), "forward": num(d.forward), "arrived": d.arrived})
}

fn ap_state(a: &TravelAutopilot) -> Value {
    json!({
        "yaw": num(a.yaw), "pitch": num(a.pitch), "seg": a.seg,
        "walk": {"at": a.walk.at.map_or(Value::Null, n2), "reach": num(a.walk.reach), "share": num(a.walk.share)},
        "inPixel": a.in_destination_map_pixel, "edge": a.edge_arrival,
        "runYaw": a.run_yaw().map_or(Value::Null, num), "steerTarget": n2(a.steer_target()),
        "corners": a.corners.as_ref().map_or(Value::Null, |c| json!(c.iter().map(|&x| u8::from(x)).collect::<Vec<_>>())),
        "ahead": a.ahead.as_ref().map_or(Value::Null, |v| json!(v.iter().map(|&p| n2(p)).collect::<Vec<_>>())),
        "rect": rect_json(&a.destination_world_rect), "centre": n2(a.destination_centre),
    })
}

fn autopilot_walk(a: &[Value]) -> Value {
    let o = &a[3];
    let r = ap::rect_of(f(&a[1][0]), f(&a[1][1]), f(&a[1][2]), f(&a[1][3]));
    let mut pilot = TravelAutopilot::new(
        (f(&a[0][0]), f(&a[0][1])),
        r,
        f(&a[2]),
        b(&o["isLocation"]),
        b(&o["edgeArrival"]),
        None,
        leg_opts(o),
    );
    let w = WALKS[i(&a[4]) as usize];
    let (mut x, mut z) = (w.from[0], w.from[1]);
    let mut frames = Vec::new();
    let mut arrivals = 0;
    for k in 0..w.steps {
        let reaim = w.reaim == Some(k);
        if reaim {
            pilot.init_target_rect(
                (4.0, 4.0),
                ap::rect_of(4.0 * P, 4.0 * P, P, P),
                0.8,
                LegOpts {
                    lane: Some(Lane { ax: P, az: 0.0, bx: 4.0 * P, bz: 4.0 * P }),
                    edge_arrival: Some(true),
                    ..LegOpts::default()
                },
            );
        }
        let wob = if w.wobble > 0.0 { ((k * 7919) % 13) as f64 * w.wobble / 13.0 - w.wobble / 2.0 } else { 0.0 };
        let (mx, my) = ((x / P).floor(), (z / P).floor());
        let out = pilot.update(x, z + wob, mx, my);
        if out.arrived {
            arrivals += 1;
        }
        frames.push(json!({"at": [num(x), num(z + wob), num(mx), num(my)], "reaim": reaim, "out": drive_json(&out), "state": ap_state(&pilot)}));
        if out.arrived {
            break;
        }
        if w.follow > 0.0 {
            let rad = (out.yaw * std::f64::consts::PI) / 180.0;
            let m = 1.0 + (k % 4) as f64 * 0.25;
            x += jsmath::sin(rad) * w.follow * out.forward * m;
            z += jsmath::cos(rad) * w.follow * out.forward * m;
        } else {
            x += w.v[0] * P * (1.0 + (k % 3) as f64 * 0.1);
            z += w.v[1] * P;
        }
    }
    let (yaw, pitch) = pilot.mouse_look_at_destination();
    json!({"frames": frames, "arrivals": arrivals, "look": {"yaw": num(yaw), "pitch": num(pitch)}})
}

#[derive(Clone, Copy)]
struct WalkSpec {
    steps: usize,
    from: [f64; 2],
    v: [f64; 2],
    wobble: f64,
    reaim: Option<usize>,
    follow: f64,
}
const WALKS: [WalkSpec; 10] = [
    WalkSpec { steps: 30, from: [5.0 * P, 7.0 * P], v: [0.3, 0.2], wobble: 0.0, reaim: None, follow: 0.0 },
    WalkSpec { steps: 30, from: [5.0 * P, 7.0 * P], v: [0.3, 0.2], wobble: 0.0, reaim: None, follow: 0.0 },
    WalkSpec { steps: 25, from: [P, P], v: [0.1, 0.1], wobble: 3000.0, reaim: None, follow: 0.0 },
    WalkSpec { steps: 25, from: [-500.0, 300.0], v: [0.15, 0.15], wobble: 800.0, reaim: None, follow: 0.0 },
    WalkSpec { steps: 40, from: [0.0, 0.0], v: [0.12, 0.1], wobble: 0.0, reaim: None, follow: 0.0 },
    WalkSpec { steps: 20, from: [0.0, 0.0], v: [0.08, 0.001], wobble: 0.0, reaim: None, follow: 0.0 },
    WalkSpec { steps: 20, from: [0.0, 0.0], v: [0.08, 0.002], wobble: 0.0, reaim: Some(10), follow: 0.0 },
    WalkSpec { steps: 60, from: [0.0, 0.0], v: [0.0, 0.0], wobble: 0.0, reaim: None, follow: 3700.0 },
    WalkSpec { steps: 80, from: [100.0, -50.0], v: [0.0, 0.0], wobble: 0.0, reaim: None, follow: 2100.0 },
    WalkSpec { steps: 40, from: [0.0, 0.0], v: [0.0, 0.0], wobble: 0.0, reaim: None, follow: 6000.0 },
];

// ---- the steering ----

/// The fixture's boxProbe: the first box a feeler enters (0 from inside one), `None` past `max`.
fn box_probe(boxes: &[[f64; 4]], bx: f64, bz: f64, dx: f64, dz: f64, lateral: f64, max: f64) -> f64 {
    let (sx, sz) = (bx + dz * lateral, bz - dx * lateral);
    let mut best = f64::INFINITY;
    for &[x0, z0, x1, z1] in boxes {
        let (mut t0, mut t1, mut ok) = (0.0f64, f64::INFINITY, true);
        for (s, d, lo, hi) in [(sx, dx, x0, x1), (sz, dz, z0, z1)] {
            if d == 0.0 {
                if s < lo || s > hi {
                    ok = false;
                }
                continue;
            }
            let (mut a, mut c) = ((lo - s) / d, (hi - s) / d);
            if a > c {
                std::mem::swap(&mut a, &mut c);
            }
            if a > t0 {
                t0 = a;
            }
            if c < t1 {
                t1 = c;
            }
        }
        if ok && t0 <= t1 && t0 < best {
            best = t0;
        }
    }
    if best > max {
        f64::INFINITY
    } else {
        best
    }
}

fn boxes_of(v: &Value) -> Vec<[f64; 4]> {
    v.as_array().unwrap().iter().map(|b| [f(&b[0]), f(&b[1]), f(&b[2]), f(&b[3])]).collect()
}

fn steer_out(o: &st::SteerOutput) -> Value {
    json!({"yaw": num(o.yaw), "forward": num(o.forward), "stop": o.stop.map(st::Stop::as_str), "deflected": o.deflected})
}

fn steer_walk(w: &Value) -> Value {
    let boxes = boxes_of(&w["boxes"]);
    let mut params = st::travel_steer_params();
    if !w["params"]["detourBudget"].is_null() {
        params.detour_budget = f(&w["params"]["detourBudget"]);
    }
    if !w["params"]["maxFeelers"].is_null() {
        params.max_feelers = i(&w["params"]["maxFeelers"]) as u32;
    }
    let mut steer = TravelSteer::new(params);
    let (mut x, mut z) = if w["from"].is_array() { (f(&w["from"][0]), f(&w["from"][1])) } else { (0.0, 0.0) };
    let mut target = [f(&w["target"][0]), f(&w["target"][1])];
    let mut key = 1u64;
    let still = b(&w["still"]);
    let mut out_frames = Vec::new();
    for k in 0..i(&w["frames"]) {
        if w["keyAt"].as_i64() == Some(k) {
            key = 2;
        }
        if w["retarget"][0].as_i64() == Some(k) {
            target = [f(&w["retarget"][1][0]), f(&w["retarget"][1][1])];
        }
        if w["jumpAt"].as_i64() == Some(k) {
            z += 300.0;
        }
        let yaw = jsmath::atan2(target[0] - x, target[1] - z);
        let reach = 0.5 + (k % 4) as f64 * 0.25;
        let manual = w["manual"].is_array() && k >= i(&w["manual"][0]) && k < i(&w["manual"][1]);
        let inp = SteerInput {
            key: Some(key),
            x,
            z,
            tx: target[0],
            tz: target[1],
            yaw,
            goal: jsmath::hypot2(target[0] - x, target[1] - z),
            reach,
            quantum: 0.2,
            asked: if still {
                reach
            } else if k > 0 {
                reach * 0.9
            } else {
                0.0
            },
            manual,
            pathed: b(&w["pathed"]),
        };
        let (bx, bz) = (x, z);
        let out = steer.step(&inp, &mut |dx, dz, lat, max| box_probe(&boxes, bx, bz, dx, dz, lat, max));
        let s = &steer.state;
        out_frames.push(json!({"out": steer_out(&out), "state": {
            "side": s.side, "k": s.k, "episode": s.episode, "probes": s.probes, "holds": s.holds, "flips": s.flips,
            "episodes": s.episodes, "grind": s.grind, "walked": num(s.walked), "noGain": num(s.no_gain),
            "sBlock": num(s.s_block), "commitLeft": num(s.commit_left)}}));
        if out.stop.is_some() {
            break;
        }
        if !still {
            let len = out.forward * reach;
            x += jsmath::sin(out.yaw) * len;
            z += jsmath::cos(out.yaw) * len;
        }
    }
    Value::Array(out_frames)
}

fn steer_drive_case(spec: &Value) -> Value {
    const R: f64 = 39.5;
    let boxes = boxes_of(&spec["boxes"]);
    let r = ap::rect_of(f(&spec["rect"][0]), f(&spec["rect"][1]), f(&spec["rect"][2]), f(&spec["rect"][3]));
    let mut pilot = TravelAutopilot::new((5.0, 5.0), r, 1.0, false, false, None, leg_opts(&spec["opts"]));
    let mut steer = TravelSteer::new(st::travel_steer_params());
    let (mut x, mut z) = (0.0f64, 0.0f64);
    let mut frames = Vec::new();
    for k in 0..i(&spec["frames"]) {
        let (wx, wz) = (x * R, z * R);
        let (mx, my) = ((wx / 32768.0).floor(), (wz / 32768.0).floor());
        let mut drive = pilot.update(wx, wz, mx, my);
        let strafe = spec["strafe"].is_array() && k >= i(&spec["strafe"][0]) && k < i(&spec["strafe"][1]);
        let frame = SteerFrame {
            speed: 6.0,
            dt: 0.05 + (k % 3) as f64 * 0.02,
            scale: 2.0,
            asked: if k > 0 { 0.6 } else { 0.0 },
            ratio: R,
            strafe,
        };
        let before = drive;
        let (bx, bz) = (x, z);
        let stop = if drive.arrived {
            None
        } else {
            st::steer_drive(&mut steer, &mut drive, wx, wz, &pilot, 1, &frame, &mut |dx, dz, lat, max| {
                box_probe(&boxes, bx, bz, dx, dz, lat, max)
            })
        };
        frames.push(json!({"before": drive_json(&before), "drive": drive_json(&drive), "stop": stop.map(st::Stop::as_str), "seg": pilot.seg}));
        if drive.arrived || stop.is_some() {
            break;
        }
        let len = drive.forward * 0.8;
        x += jsmath::sin((drive.yaw * std::f64::consts::PI) / 180.0) * len;
        z += jsmath::cos((drive.yaw * std::f64::consts::PI) / 180.0) * len;
    }
    Value::Array(frames)
}

/// The fixture's made-up collider: a slope with a hole, and boxes whose hit face gives the normal.
struct Col(Vec<[f64; 6]>);
impl SteerCollider for Col {
    fn height_at(&self, x: f64, z: f64) -> f64 {
        if x > 30.0 {
            f64::NAN
        } else if x < -20.0 {
            f64::NEG_INFINITY
        } else {
            0.05 * x + 0.01 * z
        }
    }
    fn raycast_hit(&self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<(f64, [f64; 3])> {
        let mut hit: Option<(f64, [f64; 3])> = None;
        for bx in &self.0 {
            let (mut t0, mut t1, mut axis, mut sgn, mut ok) = (f64::NEG_INFINITY, f64::INFINITY, -1i32, 0.0, true);
            for k in 0..3 {
                let (lo, hi) = (bx[k], bx[k + 3]);
                if d[k] == 0.0 {
                    if o[k] < lo || o[k] > hi {
                        ok = false;
                    }
                    continue;
                }
                let (mut a, mut c, mut s) = ((lo - o[k]) / d[k], (hi - o[k]) / d[k], -1.0);
                if a > c {
                    std::mem::swap(&mut a, &mut c);
                    s = 1.0;
                }
                if a > t0 {
                    t0 = a;
                    axis = k as i32;
                    sgn = s;
                }
                if c < t1 {
                    t1 = c;
                }
            }
            let best = hit.map_or(f64::INFINITY, |h| h.0);
            if !ok || t0 > t1 || t0 < 0.0 || t0 > max || axis < 0 || !(t0 < best) {
                continue;
            }
            let mut n = [0.0; 3];
            n[axis as usize] = sgn;
            hit = Some((t0, n));
        }
        hit
    }
}

// ---- Travel Options ----

fn leg_of(v: &Value) -> Leg {
    Leg {
        x: i(&v["x"]),
        y: i(&v["y"]),
        kind: v["kind"].as_str().unwrap_or("").into(),
        at: None,
        ring: false,
        line: None,
    }
}

fn ring_arg(v: &Value) -> RingArg {
    if v.is_array() {
        RingArg::Step(i(&v[0]), i(&v[1]))
    } else {
        RingArg::Point(npt(v))
    }
}

fn rects_of(v: &Value) -> Option<(Rect, Rect)> {
    (!v.is_null()).then(|| (rect(&v["locationRect"]), rect(&v["locationBorderRect"])))
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "planRoute" => plan_case(a),
        "roadEnds" => {
            let g = G::of(&a[0]);
            let water = |x: i64, y: i64| g.wet(x, y);
            let grid = Grid {
                width: g.w,
                height: g.h,
                roads: g.roads.as_deref(),
                tracks: g.tracks.as_deref(),
                is_water: &water,
            };
            let mut tally = 0;
            let r = rt::road_ends(px(&a[1]), px(&a[2]), &grid, &mut tally);
            let mut br: Vec<i64> = r.bridges.into_iter().collect();
            br.sort_unstable();
            json!({"f": num(r.f), "t": num(r.t), "strict": r.strict, "bridges": br})
        }
        "edgeKind" => {
            let g = G::of(&a[0]);
            json!(rt::edge_kind(i(&a[1]), i(&a[2]), i(&a[3]) as u8, g.roads.as_deref(), g.tracks.as_deref()))
        }
        "openStepBlocked" => json!(rt::open_step_blocked(0, 0, 1, 1, false)),
        "routeLegs" => legs_case(a),
        "wayStillToWalk" => way_json(rt::way_still_to_walk(npt(&a[0]), None, f(&a[2]), &[])),
        "finalRoadVia" => {
            let legs: Vec<Leg> = a[0].as_array().unwrap().iter().map(leg_of).collect();
            let m = |l: &Leg| {
                let p = mid(l);
                NativePt { x: p[0], z: p[1] }
            };
            rt::final_road_via(&legs, opt_npt(&a[1]), &m, b(&a[2])).map_or(Value::Null, np_json)
        }
        "joinPoint" => np_json(rt::join_point(npt(&a[0]), npt(&a[1]), npt(&a[2]))),
        "roadShare" | "crossesWater" => {
            let kinds: Vec<&str> = a[0].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
            if name == "roadShare" {
                num(rt::road_share(&kinds))
            } else {
                json!(rt::crosses_water(&kinds))
            }
        }
        "dryLine" => {
            let g = G::of(&a[0]);
            json!(rt::dry_line(px(&a[1]), px(&a[2]), &|x, y| g.wet(x, y)))
        }
        "seaTaut" => {
            let g = G::of(&a[0]);
            let land: HashSet<(i64, i64)> = [(20, 10), (20, 11), (21, 11), (8, 20)].into_iter().collect();
            let isle = b(&a[2]);
            let wet = |x: i64, y: i64| (!isle || !land.contains(&(x, y))) && g.wet(x, y);
            let path: Vec<Pixel> = a[1].as_array().unwrap().iter().map(px).collect();
            json!(rt::sea_taut(&path, &wet).iter().map(|p| [p.x, p.y]).collect::<Vec<_>>())
        }
        "calculateYaw" => num(ap::calculate_yaw(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "rectContains" => json!(ap::rect_contains(&rect(&a[0]), f(&a[1]), f(&a[2]))),
        "rectDistance" => num(ap::rect_distance(&rect(&a[0]), f(&a[1]), f(&a[2]))),
        "rectCentre" => {
            let c = ap::rect_centre(&rect(&a[0]));
            json!({"x": num(c[0]), "z": num(c[1])})
        }
        "turnAt" => num(ap::turn_at(pt2(&a[0]), pt2(&a[1]), pt2(&a[2]))),
        "lanePursuit" => {
            let l = &a[2];
            let lane = Lane { ax: f(&l["ax"]), az: f(&l["az"]), bx: f(&l["bx"]), bz: f(&l["bz"]) };
            let r = ap::lane_pursuit(f(&a[0]), f(&a[1]), &lane, f(&a[3]));
            json!({"t": num(r.t), "x": num(r.x), "z": num(r.z)})
        }
        "pathPursuit" => {
            let path: Vec<Pt> = a[2].as_array().unwrap().iter().map(pt2).collect();
            let ahead: Option<Vec<Pt>> = a[5].as_array().map(|v| v.iter().map(pt2).collect());
            let r = ap::path_pursuit(f(&a[0]), f(&a[1]), &path, i(&a[3]) as usize, f(&a[4]), ahead.as_deref());
            json!({"seg": r.seg, "t": num(r.t), "x": num(r.x), "z": num(r.z), "end": r.end})
        }
        "travelLookaheadFor" => {
            let o = &a[0];
            num(ap::travel_lookahead_for(
                f(&o["speed"]),
                f(&o["dt"]),
                f(&o["scale"]),
                f(&o["maxFrameDt"]),
                f(&o["floor"]),
                f(&o["margin"]),
            ))
        }
        "travelDriveForward" => {
            let feet = [f(&a[0][0]), f(&a[0][1]), f(&a[0][2])];
            let h = |x: f64, z: f64| {
                if x > 1000.0 {
                    f64::NAN
                } else if z > 5000.0 {
                    f64::NEG_INFINITY
                } else {
                    x * 0.1 + z
                }
            };
            num(ap::travel_drive_forward(feet, f(&a[1]), f(&a[2]), h, b(&a[3]), 0.8))
        }
        "autopilotWalk" => autopilot_walk(a),
        "steerWalk" => steer_walk(&a[0]),
        "steerDrive" => steer_drive_case(&a[0]),
        "travelFrameReach" => num(st::travel_frame_reach(f(&a[0]), f(&a[1]), f(&a[2]))),
        "steerConsts" => json!({"FEELER_HEIGHT": st::FEELER_HEIGHT, "FEELER_LEG": st::FEELER_LEG,
            "WALKABLE_NY": st::walkable_ny(), "FEELER_RIDES": st::FEELER_RIDES}),
        "colliderProbe" => {
            let col = Col(a[0].as_array().unwrap().iter().map(|b| core::array::from_fn(|k| f(&b[k]))).collect());
            let feet = [f(&a[1][0]), f(&a[1][1]), f(&a[1][2])];
            num(st::collider_probe(
                &col,
                feet,
                st::FEELER_HEIGHT,
                st::FEELER_LEG,
                f(&a[2]),
                f(&a[3]),
                f(&a[4]),
                f(&a[5]),
            ))
        }
        "bridgedRoadLeg" => {
            let legs: Vec<Leg> = a[0].as_array().unwrap().iter().map(leg_of).collect();
            json!(to::bridged_road_leg(&legs, i(&a[1]) as usize))
        }
        "readTravelOptionsSettings" => {
            let m = a[0].clone();
            let read = move |v: &str, k: &str| m.get(format!("{v}|{k}")).cloned().unwrap_or(Value::Null);
            to::read_travel_options_settings(&read, (!a[1].is_null()).then_some(&a[1]))
        }
        "travelSpeedMultiplier" => to::travel_speed_multiplier(b(&a[0]), a[1].as_object().unwrap()),
        "locationTypeName" => json!(to::location_type_name(i(&a[0]))),
        "locationTypeString" => json!(to::location_type_string(i(&a[0]), a[1].as_str().unwrap())),
        "avoidEncounterChance" => num(to::avoid_encounter_chance(f(&a[0]), f(&a[1]), f(&a[2]))),
        "locationRectsOf" => {
            let t = &a[2];
            let tile = to::TileRect { x: f(&t["x"]), y: f(&t["y"]), width: f(&t["width"]), height: f(&t["height"]) };
            let (l, bb, aim) = to::location_rects_of(f(&a[0]), f(&a[1]), tile, b(&a[3]), b(&a[4]));
            json!({"locationRect": rect_json(&l), "locationBorderRect": rect_json(&bb), "aimForCentre": aim})
        }
        "locBorderCornerRects" => {
            let c = to::loc_border_corner_rects(&rect(&a[0]), &rect(&a[1]));
            json!({"ne": rect_json(&c.ne), "se": rect_json(&c.se), "sw": rect_json(&c.sw), "nw": rect_json(&c.nw)})
        }
        "ringSideOf" => json!(to::ring_side_of(f(&a[0]), f(&a[1]))),
        "ringSideAt" => json!(to::ring_side_at(&rect(&a[0]), npt(&a[1]))),
        "spotOffTown" => np_json(to::spot_off_town(&rect(&a[0]), &rect(&a[1]), npt(&a[2]))),
        "spotOffTownFor" => np_json(to::spot_off_town_for(npt(&a[0]), rects_of(&a[1]), opt_npt(&a[2]))),
        "segmentCrossesRect" => json!(to::segment_crosses_rect(npt(&a[0]), npt(&a[1]), &rect(&a[2]), f(&a[3]))),
        "circumnavigateTarget" => {
            let (l, bb) = (rect(&a[3]), rect(&a[4]));
            let c = to::loc_border_corner_rects(&l, &bb);
            json!(to::circumnavigate_target(f(&a[0]), f(&a[1]), f(&a[2]), &l, &bb, &c))
        }
        "ringPassPoints" => {
            let pts = to::ring_pass_points(&rect(&a[0]), &rect(&a[1]), ring_arg(&a[2]), ring_arg(&a[3]), npt(&a[4]));
            json!(pts.into_iter().map(np_json).collect::<Vec<_>>())
        }
        "optionsConsts" => json!({"SEA_LEG_LO": to::SEA_LEG_LO, "SEA_SPOT_SIZE": to::SEA_SPOT_SIZE,
            "LEG_CHAIN_MAX": to::LEG_CHAIN_MAX, "IGNORE_ENCOUNTERS_SECONDS": to::IGNORE_ENCOUNTERS_SECONDS,
            "CLIMATE_OCEAN": to::CLIMATE_OCEAN, "RESTART": to::TRAVEL_OPTIONS_RESTART_KEYS}),
        _ => json!({"unknown case": name}),
    }
}

#[test]
fn route_matches_js() {
    check("route.json", 2400, run);
}
