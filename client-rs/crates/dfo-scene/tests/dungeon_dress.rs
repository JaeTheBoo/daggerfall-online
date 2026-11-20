//! A dungeon's dressing (`dfo_scene::dungeon_dress::{fires, flora}`) against conformance/assets/dungeon_dress.mjs: the
//! fires' candidates, landing, choice and plan, the seabed's doors, bearings and plan, over the part's made-up
//! layouts and collider answers, hash for hash.

mod sdcommon;

use dfo_scene::dungeon_dress::fires::{self as f, Collider, FireProbe, Hit};
use dfo_scene::dungeon_dress::flora::{self as g, FloraProbe};
use dfo_scene::dungeon_dress::{Door, DressBlock, DressFlat, DressLayout, Hearth, Marker, V3};
use dfo_scene::mat::Mat4;
use dfo_scene::sd::dungeon::{self as r, EnemyMark, SdProbe, SdRec};
use sdcommon::{f64s, fixture, same};
use serde_json::{json, Value};

const S: f64 = 51.2;

fn t(x: f64, y: f64, z: f64) -> Mat4 {
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x as f32, y as f32, z as f32, 1.0]
}
fn m(record: u32, x: f64, y: f64, z: f64) -> Marker {
    Marker { archive: None, record, x, y, z }
}
fn ma(record: u32, x: f64, y: f64, z: f64, archive: u32) -> Marker {
    Marker { archive: Some(archive), record, x, y, z }
}
fn fl(archive: u32, record: u32, x: f64, y: f64, z: f64) -> DressFlat {
    DressFlat { archive, record, x, y, z }
}
fn lay() -> DressLayout {
    DressLayout { water_level: Some(10000.0), ..Default::default() }
}
fn block(name: &str, ox: f64, oz: f64, starting: bool, layout: DressLayout) -> DressBlock {
    DressBlock { name: name.into(), origin_x: ox, origin_z: oz, starting, layout: Some(layout) }
}

fn small() -> Vec<DressBlock> {
    vec![
        block(
            "N1",
            0.0,
            0.0,
            true,
            DressLayout {
                markers: vec![
                    m(10, 10.0, 0.0, 10.0),
                    m(8, 12.0, 0.0, 30.0),
                    m(19, 40.0, 0.0, 40.0),
                    m(15, 25.0, 0.0, 20.0),
                    ma(3, 30.0, 0.0, 8.0, 216),
                    m(11, 5.0, 0.0, 45.0),
                    ma(5, 33.0, 6.5, 33.0, 210),
                ],
                start_markers: vec![[10.0, 0.0, 10.0]],
                flats: vec![fl(210, 1, 45.0, 1.0, 5.0), fl(100, 2, 20.0, 0.5, 20.0), fl(210, 20, 3.0, 0.7, 3.0)],
                action_doors: vec![Door { matrix: t(15.0, 0.0, 15.0), centre: None, model_id: 7, exit: false }],
                exit_doors: vec![
                    Door { matrix: t(2.0, 0.0, 2.0), centre: Some([1.0, 0.5, 0.0]), model_id: 0, exit: true },
                    Door { matrix: t(9.0, 0.0, 9.0), centre: Some([0.0, 0.0, 1.0]), model_id: 0, exit: false },
                ],
                placements: vec![t(20.0, 0.0, 30.0)],
                ..lay()
            },
        ),
        block(
            "N2",
            S,
            0.0,
            false,
            DressLayout {
                markers: vec![
                    m(19, 20.0, 0.0, 20.0),
                    m(18, 35.0, 6.5, 35.0),
                    m(16, 10.0, 0.0, 40.0),
                    m(10, 44.0, 0.0, 6.0),
                ],
                water_level: Some(-200.0),
                flats: vec![fl(105, 3, 26.0, 0.0, 26.0)],
                action_doors: vec![Door { matrix: t(30.0, 0.0, 12.0), centre: None, model_id: 9, exit: false }],
                placements: vec![t(12.0, 0.0, 12.0), t(40.0, 0.0, 30.0)],
                ..lay()
            },
        ),
        block(
            "N3",
            0.0,
            S,
            false,
            DressLayout {
                markers: vec![
                    m(19, 8.0, 0.0, 8.0),
                    m(11, 25.0, 0.0, 25.0),
                    m(15, 40.0, 0.0, 10.0),
                    m(19, 45.0, 0.0, 45.0),
                ],
                water_level: Some(-160.0),
                placements: vec![t(30.0, 0.0, 40.0), t(5.0, 0.0, 30.0)],
                ..lay()
            },
        ),
        block("B1", 2.0 * S, 0.0, false, DressLayout { markers: vec![m(19, 20.0, 0.0, 20.0)], ..lay() }),
    ]
}
fn wide() -> Vec<DressBlock> {
    (0..12)
        .map(|k| {
            let kf = k as f64;
            let name = if k % 5 == 4 { format!("B{k}") } else { format!("W{k}") };
            block(
                &name,
                (k % 4) as f64 * S,
                (k / 4) as f64 * S,
                k == 1,
                DressLayout {
                    markers: vec![
                        m(19, 10.0 + kf, (k % 3) as f64 * 6.5, 12.0 + 2.0 * kf),
                        m(if k % 2 == 1 { 11 } else { 15 }, 30.0 - kf, 0.0, 25.0 + kf),
                        m(10, 22.0, 0.0, 22.0),
                    ],
                    start_markers: if k == 1 { vec![[22.0, 0.0, 22.0]] } else { vec![] },
                    water_level: Some(if k % 4 == 2 { -200.0 } else { 10000.0 }),
                    placements: vec![t(5.0 + kf, 0.0, 40.0 - kf)],
                    ..lay()
                },
            )
        })
        .collect()
}

fn base(p: V3) -> f64 {
    (if ((p[0] / 9.0).floor() + (p[2] / 7.0).floor()) % 5.0 == 0.0 { 0.3 } else { 0.0 })
        + if p[1] > 4.0 { 6.0 } else { 0.0 }
}
fn floor(p: V3) -> Option<(f64, f64)> {
    let y = base(p);
    let d = p[1] + 1.0 - y;
    if !(0.0..=5.0).contains(&d) {
        return None;
    }
    Some((y, if (p[0] / 13.0).floor() % 4.0 == 3.0 { 0.95 } else { 1.0 }))
}
fn fire_room(p: V3) -> bool {
    (p[0] * 3.0 + p[2] * 7.0).floor() % 6.0 != 0.0
}
fn flora_room(p: V3, half: f64, h: f64) -> bool {
    (p[0] * 5.0 + p[2] * 3.0 + half * 10.0 + h).floor() % 5.0 != 1.0
}
fn size_of(a: u32, r: u32) -> Option<(f64, f64)> {
    (r != 9).then_some((0.5 + (r % 4) as f64 * 0.8, 0.6 + (a % 3) as f64 * 0.7 + r as f64 * 0.1))
}
fn positions_of(id: u32) -> Option<Vec<f32>> {
    (id == 7).then(|| [0.0f64, 0.0, 0.0, 1.0, 2.0, 0.5, -0.4, 1.0, 0.2].map(|v| v as f32).to_vec())
}

struct Made;
impl Collider for Made {
    fn raycast_hit(&self, from: V3, dir: V3, far: f64) -> Option<Hit> {
        let hit = |dist: f64, normal: V3, back: bool, key: &str| {
            (!(dist < 0.0 || dist > far)).then(|| Hit { dist, normal: Some(normal), back, key: key.into() })
        };
        if dir[1] < 0.0 {
            let dist = from[1] - if (from[0] / 4.0).floor() % 3.0 == 0.0 { 0.5 } else { 0.0 };
            return hit(dist, [0.0, 1.0, 0.0], from[2] > 20.0, if from[0] > 30.0 { "lift" } else { "dungeon" });
        }
        if dir[1] > 0.0 {
            let dist = 3.0 + ((from[2] / 5.0).floor() % 2.0) * 8.0 - from[1];
            return hit(dist, [0.0, -1.0, 0.0], from[0] < -5.0, "dungeon");
        }
        let w = 6.0 + (from[1].floor() % 3.0) * 10.0;
        let tx = if dir[0] != 0.0 { ((if dir[0] > 0.0 { w } else { -w }) - from[0]) / dir[0] } else { f64::INFINITY };
        let tz = if dir[2] != 0.0 { ((if dir[2] > 0.0 { w } else { -w }) - from[2]) / dir[2] } else { f64::INFINITY };
        let tt = tx.min(tz);
        hit(tt, [0.0, 0.0, 1.0], tt == tx && from[2] < -3.0, "dungeon")
    }
    fn raycast_dungeon(&self, from: V3, dir: V3, far: f64) -> f64 {
        self.raycast_hit(from, dir, far).map_or(f64::INFINITY, |h| h.dist)
    }
    fn penetration_at(&self, p: V3) -> f64 {
        if (p[0] + p[2]) % 1.0 < 0.5 {
            0.0
        } else {
            0.05
        }
    }
}

fn sd_ray(kind: u8, from: V3, dir: V3, max: f64) -> Option<f64> {
    let x1 = if kind == 0 { 12.0 + if from[1] > 2.0 { 0.0 } else { 6.0 } } else { 4.0 };
    let zw = if kind == 0 { 3.5 } else { 1.6 };
    let ceil = if kind == 0 { 5.0 + if from[0] > 5.0 { 3.0 } else { 0.0 } } else { 2.9 };
    let mut t = f64::INFINITY;
    if dir[0] > 0.0 {
        t = t.min((x1 - from[0]) / dir[0]);
    }
    if dir[0] < 0.0 {
        t = t.min((-12.0 - from[0]) / dir[0]);
    }
    if dir[2] > 0.0 {
        t = t.min((zw - from[2]) / dir[2]);
    }
    if dir[2] < 0.0 {
        t = t.min((-zw - from[2]) / dir[2]);
    }
    if dir[1] > 0.0 {
        t = t.min((ceil - from[1]) / dir[1]);
    }
    if dir[1] < 0.0 {
        t = t.min((-1.0 - from[1]) / dir[1]);
    }
    if t > max {
        None
    } else {
        Some(t.max(0.0))
    }
}
fn sd_floor(p: V3) -> Option<f64> {
    (p[0] >= -15.0)
        .then(|| (if p[0] > 2.0 { 1.0 } else { 0.0 }) + if (p[2] / 3.0).floor() % 4.0 == 1.0 { 0.4 } else { 0.0 })
}

fn sd_part(blocks: &[DressBlock]) -> Value {
    let mut out: Vec<f64> = Vec::new();
    let feet = [[0.0, 0.0, 0.0], [3.0, 1.0, 0.5], [-8.0, 0.0, 2.0], [10.0, 1.0, -2.0], [1.5, 0.0, 1.0]];
    let water = |x: f64, _z: f64| (x > 1.0).then_some(0.5);
    for kind in [0u8, 1] {
        let ray = move |f: V3, d: V3, m: f64| sd_ray(kind, f, d, m);
        let probe = SdProbe { floor: &sd_floor, ray: &ray, water: if kind == 1 { Some(&water) } else { None } };
        for f in feet {
            let rift = r::sd_rift_place(f, &probe);
            let ret = r::sd_return_place(&rift, &probe);
            let land = r::sd_landing_place(&rift, ret, &probe);
            out.extend(rift.at);
            out.push(rift.size);
            out.extend(rift.face);
            out.extend(ret);
            out.extend(land);
            for yaw in [0.0, 1.0, -2.5, f64::NAN] {
                match r::sd_through_place(f, yaw, &probe) {
                    Some(w) => {
                        out.extend(w.at);
                        out.push(w.size);
                        out.extend(w.face);
                    }
                    None => out.extend([-9.0; 7]),
                }
            }
        }
        out.extend(r::sd_rift_face([0.0; 3], 4.0, &probe));
        out.push(r::sd_rift_sweep([0.0; 3], 7.0, [1.0, 0.0, 0.0], &probe));
        out.push(r::sd_rift_sweep([0.0; 3], 7.0, [0.0, 0.0, 1.0], &probe));
    }
    for h in [f64::INFINITY, 1.0, 3.0, 5.5, 9.0] {
        for c in [f64::INFINITY, 0.5, 2.0, 3.2, 9.0] {
            out.push(r::sd_rift_fit(h, c));
        }
    }
    let portal = [[0.0, 0.0, 0.0], [1.1, 0.0, 0.5], [0.0, -0.7, 0.0], [0.0, 2.4, 0.0], [0.5, 2.2, 0.5]]
        .map(|p| r::in_sd_portal(p, [0.0; 3], 1.2, 2.3));
    let e = |x: f64, y: f64, z: f64, elite_copy: bool| EnemyMark { at: [x, y, z], elite_copy };
    let en = [
        e(60.0, 0.0, 10.0, false),
        e(10.0, 0.0, 30.0, true),
        e(20.0, -6.0, 70.0, false),
        e(110.0, 0.0, 10.0, false),
        e(f64::NAN, 0.0, 1.0, false),
    ];
    let up = |m: V3| m[1] + 1.0;
    let ends: Vec<Value> = [
        r::sd_end_marks(&en, blocks, None),
        r::sd_end_marks(&en, blocks, Some(&up)),
        r::sd_end_marks(&en[3..4], blocks, None),
        r::sd_end_marks(&[], blocks, None),
        r::sd_end_marks(&[], blocks, None),
    ]
    .iter()
    .map(|l| pts(l))
    .collect();
    let rec = |s: u32, ph: &str, fell_at: Option<f64>| Some(SdRec { s, ph: ph.into(), until: 9e6, fell_at });
    let recs = [
        None,
        rec(2, "found", None),
        rec(1, "found", None),
        rec(1, "risen", None),
        rec(1, "found", Some(1e6)),
        rec(1, "gone", None),
        rec(0, "found", None),
    ];
    let mut looks = Vec::new();
    for rc in &recs {
        for now in [1e6, 1.1e6, 2e6, 8.9e6, 9.5e6] {
            for (entered, fallen) in [(false, false), (true, false), (false, true)] {
                let l = r::rift_look(rc.as_ref(), 1, now, entered, fallen);
                looks.push(json!([l.state, l.aperture, l.tick_hz, l.studs, l.ember, l.tone, l.light]));
            }
        }
    }
    json!({ "place": f64s(&out), "portal": portal, "ends": ends, "looks": looks })
}

fn cands(cs: &[f::Candidate]) -> Value {
    let v: Vec<f64> = cs
        .iter()
        .flat_map(|c| {
            [c.pos[0], c.pos[1], c.pos[2], c.block as f64, c.start as u8 as f64, c.water, c.marker as u8 as f64]
        })
        .collect();
    json!(f64s(&v))
}
fn pts(ps: &[V3]) -> Value {
    json!(f64s(&ps.concat()))
}
fn plan(fires: &[V3], door: Option<V3>, c: i64, v: i64) -> Value {
    json!([pts(fires), door, c, v])
}

#[test]
fn dungeon_dress_matches_the_js() {
    let Some(want) = fixture("dungeon_dress") else { return };
    let fire_probe = FireProbe { floor: &floor, room: &fire_room };
    let flora_probe = FloraProbe { floor: &floor, room: &flora_room };
    let mut out = serde_json::Map::new();
    for (name, bl) in [("small", small()), ("wide", wide())] {
        let cs = f::fire_candidates(&bl);
        let hearths = f::layout_hearths(&bl, &size_of);
        let mut rows = hearths.clone();
        rows.push(Hearth { x: 1.0, y: 2.0, z: 3.0, placed: true, ..Default::default() });
        rows.push(Hearth { x: 4.0, y: 5.0, z: 6.0, law_foot: Some(4.5), foot: Some(4.8), ..Default::default() });
        rows.push(Hearth { x: 7.0, y: 8.0, z: 9.0, ..Default::default() });
        let (doors, existing) = f::fire_layout_inputs(&bl, &rows);
        let landed = f::land_candidates(&cs, &fire_probe, &doors, &f::enemy_marks(&bl), &f::item_marks(&bl));
        let choices: Vec<Value> = [
            (0, vec![], None, 2),
            (7, vec![], None, 5),
            (7, existing.clone(), f::dungeon_start(&bl), 3),
            (99, vec![[22.0, 0.0, 22.0]], Some([22.0, 0.0, 22.0]), 1),
            (3, vec![[200.0, 0.0, 200.0]], None, 4),
            (5, vec![], Some([0.0, 0.0, 0.0]), 0),
        ]
        .into_iter()
        .map(|(seed, ex, start, count)| {
            let p = f::choose_fire_plan(&landed, seed, &ex, start, count);
            plan(&p.fires, p.door_fire, -1, -1)
        })
        .collect();
        let plans: Vec<Value> = [
            f::dungeon_fire_plan(&bl, &fire_probe, &doors, &existing, 11, false, false, &[]),
            f::dungeon_fire_plan(&bl, &fire_probe, &doors, &[], 12, true, false, &[[12.0, 0.0, 12.0]]),
            f::dungeon_fire_plan(&bl, &fire_probe, &[], &[], 13, false, true, &[]),
        ]
        .iter()
        .map(|p| plan(&p.fires, p.door_fire, p.candidates as i64, p.valid as i64))
        .collect();
        let fd = g::flora_doors(&bl, &positions_of);
        let flora: Vec<Value> = [0, 1, 77]
            .iter()
            .map(|&seed| {
                let ps = g::dungeon_flora_plan(&bl, &flora_probe, &size_of, &fd, seed);
                let v: Vec<f64> =
                    ps.iter().flat_map(|p| [p.pos[0], p.pos[1], p.pos[2], p.archive as f64, p.record as f64]).collect();
                json!([ps.len(), f64s(&v)])
            })
            .collect();
        let hv: Vec<f64> = hearths
            .iter()
            .flat_map(|h| [h.x, h.y, h.z, h.foot.unwrap_or(-1.0), h.w.unwrap_or(-1.0), h.h.unwrap_or(-1.0)])
            .collect();
        out.insert(
            name.into(),
            json!({
                "candidates": cands(&cs),
                "start": f::dungeon_start(&bl),
                "enemies": pts(&f::enemy_marks(&bl)),
                "items": pts(&f::item_marks(&bl)),
                "counts": [f::is_palace_layout(&bl), f::layout_fire_count(&bl, false), f::layout_fire_count(&bl, true)],
                "hearths": f64s(&hv),
                "doors": pts(&doors),
                "existing": pts(&existing),
                "landed": cands(&landed),
                "choices": choices,
                "plans": plans,
                "floraDoors": pts(&fd),
                "flora": flora,
            }),
        );
    }
    let mut palace = small();
    palace[2].layout.as_mut().unwrap().castle_block = true;
    out.insert(
        "palace".into(),
        json!([f::is_palace_layout(&palace), f::layout_fire_count(&palace, false), f::fire_candidates(&palace).len()]),
    );
    out.insert(
        "fireCount".into(),
        json!((0..26).map(|n| [f::dungeon_fire_count(n, false), f::dungeon_fire_count(n, true)]).collect::<Vec<_>>()),
    );
    let fires = [[0.0, 0.0, 0.0], [50.0, 0.0, 50.0]];
    out.insert(
        "ward".into(),
        json!([[0.0, 0.0, 0.0], [10.0, 0.0, 10.0], [14.9, 0.0, 0.0], [15.0, 0.0, 0.0], [3.0, 10.0, 3.0]]
            .map(|p| f::in_fire_ward(&fires, p))),
    );
    let pick: Vec<String> = (0..64u32)
        .map(|i| {
            let (a, r) = g::flora_pick((i + 1).wrapping_mul(0x9e3779b1));
            (a * 100 + r).to_string()
        })
        .collect();
    out.insert("pick".into(), json!(pick.join(",")));
    out.insert(
        "bearings".into(),
        json!([0.0, 0.1, 0.2, 0.3, 0.5, 0.75, 1.2, 1.6, 3.0].map(|h| f64s(&g::clearance_bearings(h).concat()))),
    );
    out.insert("heights".into(), json!([0.0, 0.06, 0.1, 0.5, 1.37, 3.0].map(|h| f64s(&g::clearance_heights(h)))));
    let c = Made;
    let mut probes = Vec::new();
    let mut x = -8.0;
    while x < 40.0 {
        let mut z = -6.0;
        while z < 28.0 {
            for y in [0.0, 1.2, 7.0] {
                let p = [x, y, z];
                let a = f::collider_fire_floor(&c, p);
                let b = g::collider_flora_floor(&c, p);
                let bit = |v: bool| v as u8 as f64;
                probes.extend([
                    a.map_or(-99.0, |a| a.0),
                    a.map_or(-99.0, |a| a.1),
                    b.map_or(-99.0, |b| b.0),
                    bit(f::collider_fire_room(&c, p)),
                    bit(g::collider_flora_room(&c, p, 0.3, 1.0)),
                    bit(g::collider_flora_room(&c, p, 1.2, 2.5)),
                    bit(g::collider_flora_room(&c, p, 0.05, 0.1)),
                ]);
            }
            z += 4.3;
        }
        x += 3.7;
    }
    out.insert("probes".into(), json!(f64s(&probes)));
    out.insert("sd".into(), sd_part(&small()));
    same("dungeon_dress", &Value::Object(out), &want);
}
