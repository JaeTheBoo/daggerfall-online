//! The card table (`dfo_scene::cards`) against conformance/assets/cards.mjs: every motion swept over the clock, the
//! seats, frames and places, the prop's model and textures, the held cards and hit tests, two scripted evenings on the
//! cloth and the regulars' looks and chairs, hash for hash.

mod sdcommon;

use dfo_scene::cards::hand as h;
use dfo_scene::cards::motion as m;
use dfo_scene::cards::regulars as rg;
use dfo_scene::cards::scene::{self as sc, CardScene, Event, HandSeat, View, ViewSeat};
use dfo_scene::cards::table_prop as p;
use dfo_scene::cards::tables::{self as t, Aabb, Seat, Table};
use dfo_scene::mat::Mat4;
use sdcommon::{f32s, f64s, first_diff, fixture, fnv, picture, u32s};
use serde_json::{json, Value};
use std::f64::consts::PI;

const SEEDS: [u32; 6] = [0, 1, 7, 12345, 4000000000, 0x9e3779b9];
const AMOUNTS: [f64; 13] = [0.0, 1.0, 4.0, 7.0, 26.0, 99.0, 131.0, 500.0, 1234.0, 2599.0, 10000.0, -5.0, 3.7];
const BOXES: [Aabb; 5] = [
    Aabb { min: [-0.75, 0.0, -0.5], max: [0.75, 0.802, 0.5] },
    Aabb { min: [-2.0, 0.0, -0.4], max: [2.0, 0.8, 0.4] },
    Aabb { min: [1.0, 0.0, 3.0], max: [1.5, 0.8, 3.5] },
    Aabb { min: [-1.2, 2.0, -1.2], max: [1.2, 2.9, 1.2] },
    Aabb { min: [0.0, 0.0, 0.0], max: [3.1, 0.75, 1.6] },
];

fn mat(v: &Value) -> Mat4 {
    let a: Vec<f32> = v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
    a.try_into().unwrap()
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}
fn str_hash(s: &str) -> String {
    fnv(s.as_bytes())
}
fn mats(ms: &[Mat4]) -> String {
    f32s(&ms.iter().flatten().copied().collect::<Vec<f32>>())
}

fn pose(p: m::Pose) -> [f64; 7] {
    [p.pos[0], p.pos[1], p.pos[2], p.yaw, p.roll, p.moving as u8 as f64, p.held as u8 as f64]
}
fn sweep(at: impl Fn(f64) -> m::Pose, t0: f64, t1: f64, land: f64) -> String {
    let mut ts: Vec<f64> = (-3..=100).map(|k| t0 + k as f64 * 0.013).collect();
    ts.extend([t0, t1, land, f64::INFINITY]);
    f64s(&ts.iter().flat_map(|&t| pose(at(t))).collect::<Vec<f64>>())
}

fn table_of(i: usize, matrices: &[Option<Mat4>]) -> Table {
    let b = BOXES[i];
    match matrices[i] {
        Some(mx) => Table { aabb: b, model_box: Some(b), matrix: Some(mx) },
        None => Table { aabb: b, model_box: None, matrix: None },
    }
}
fn seat_nums(s: &Seat) -> Vec<f64> {
    let mut v = vec![s.x, s.z, s.floor_y];
    v.extend(s.feet);
    v.push(s.top);
    v.extend(s.eye);
    v.extend([s.yaw, s.pitch]);
    v
}
fn sides(s: &[Seat]) -> String {
    s.iter().map(|x| x.side.name()).collect::<Vec<_>>().join(",")
}
fn seat_ats(s: &[Seat]) -> Vec<sc::SeatAt> {
    s.iter().map(|x| sc::SeatAt { feet: x.feet, yaw: x.yaw }).collect()
}
fn place_nums(pl: &sc::Places) -> Vec<f64> {
    let mut v = Vec::new();
    for s in &pl.seats {
        v.push(s.yaw);
        for q in [s.holes[0], s.holes[1], s.bet, s.stack, s.deal, s.deck] {
            v.extend(q);
        }
    }
    v.extend(pl.board.iter().flatten());
    v.push(pl.board_yaw);
    v.extend(pl.burn);
    v.extend(pl.muck);
    v.extend(pl.pot);
    v
}
fn look_str(l: &rg::Look) -> String {
    let items: Vec<String> =
        l.items.iter().map(|i| format!("{},{},{},{}", i.template_index, i.group, i.equip_slot, i.variant)).collect();
    format!("{}|{}|{}|{}", l.race, l.gender, l.face_index, items.join(";"))
}

fn view_of(v: &Value) -> Option<View> {
    if v.is_null() {
        return None;
    }
    let seats = v["seats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| ViewSeat { stack: num(&s["stack"]), gone: s["gone"].as_bool().unwrap_or(false) })
        .collect();
    let hand = (!v["hand"].is_null()).then(|| {
        v["hand"]["seats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| HandSeat { stack: num(&s["stack"]), bet: num(&s["bet"]), total: num(&s["total"]) })
            .collect()
    });
    let hand_seats = v["handSeats"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
    Some(View { seats, hand_seats, hand })
}
fn usizes(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}
fn event_of(s: &Value) -> Event {
    if let Some(a) = s.get("hand") {
        return Event::Hand {
            at_ms: num(&a[0]),
            hand: a[1].as_i64().unwrap(),
            button: a[2].as_u64().unwrap() as usize,
            seats: usizes(&a[3]),
            seed: a[4].as_u64().map(|x| x as u32),
        };
    }
    if let Some(a) = s.get("act") {
        return Event::Act {
            at_ms: num(&a[0]),
            seat: a[1].as_u64().unwrap() as usize,
            paid: num(&a[2]),
            fold: num(&a[3]) != 0.0,
        };
    }
    if let Some(a) = s.get("street") {
        return Event::Street {
            at_ms: num(&a[0]),
            board: a[1].as_array().unwrap().iter().map(|x| x.as_i64().unwrap() as i32).collect(),
        };
    }
    let a = &s["showdown"];
    let holes = a[2]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_array().map(|h| [h[0].as_i64().unwrap() as i32, h[1].as_i64().unwrap() as i32]))
        .collect();
    Event::Showdown {
        at_ms: num(&a[0]),
        seats: usizes(&a[1]),
        holes,
        shown: num(&a[3]) != 0.0,
        pot: nums(&a[4]).iter().fold(0.0, |s, x| s + x),
        payouts: nums(&a[5]),
    }
}
fn pic_of(p: &sc::Picture) -> Value {
    let cards: Vec<f64> = p
        .cards
        .iter()
        .flat_map(|c| {
            let (seat, settled) = c.tag.as_ref().map_or((99.0, -1.0), |g| (g.seat as f64, g.settled as u8 as f64));
            [c.card as f64, c.pos[0], c.pos[1], c.pos[2], c.yaw, c.roll, seat, settled]
        })
        .collect();
    let ids: Vec<&str> = p.cards.iter().map(|c| c.tag.as_ref().map_or("", |g| g.id.as_str())).collect();
    let chips: Vec<f64> = p.chips.iter().flat_map(|c| [c.value as f64, c.pos[0], c.pos[1], c.pos[2]]).collect();
    json!({ "cards": f64s(&cards), "ids": str_hash(&ids.join("|")), "chips": f64s(&chips), "n": [p.cards.len(), p.chips.len()] })
}

#[test]
fn cards_match_the_js() {
    let Some(want) = fixture("cards") else {
        return;
    };
    let script = &want["script"];
    let matrices: Vec<Option<Mat4>> =
        script["matrices"].as_array().unwrap().iter().map(|v| (!v.is_null()).then(|| mat(v))).collect();
    let views: Vec<Mat4> = want["views"].as_array().unwrap().iter().map(mat).collect();
    let proj = mat(&want["proj"]);
    let all_clear = |i: usize| t::card_table_seats(&table_of(i, &matrices), |_, _| true);
    let frames: Vec<t::Frame> = (0..5).map(|i| t::table_frame(&table_of(i, &matrices))).collect();
    let mut got = serde_json::Map::new();
    let mut put = |k: &str, v: Value| {
        got.insert(k.to_string(), v);
    };

    // src/world/card/cardMotion.js
    let seeds: [&[i64]; 7] =
        [&[], &[0], &[1, 2, 3], &[4000000000, 5, 0, 1], &[-1, 90], &[123456789, 2, 3, 100], &[7, 8, 200]];
    put("hashSeed", json!(seeds.iter().map(|x| m::hash_seed(x)).collect::<Vec<u32>>()));
    put("seedUnits", json!(f64s(&SEEDS.iter().flat_map(|&s| m::seed_units(s, 5)).collect::<Vec<f64>>())));
    let deal = |from, to, yaw, roll, t0, seed, from_yaw: Option<f64>, from_roll: Option<f64>| m::Deal {
        from,
        to,
        yaw,
        roll,
        t0,
        seed,
        from_yaw,
        from_roll: from_roll.unwrap_or(roll),
    };
    let deals = [
        deal([0.0, 0.98, 0.0], [0.4, 0.8, 0.3], 0.5, PI, 1.0, 1, None, None),
        deal([1.0, 0.98, -2.0], [0.9, 0.8, -1.7], -2.2, 0.0, 3.5, 77, None, None),
        deal([0.0, 0.8, 0.0], [0.0, 0.8, 0.0], 1.0, PI, 0.0, 5, None, None),
        deal([0.2, 0.801, 0.1], [-0.3, 0.802, 0.4], 3.0, PI, 2.25, 4000000000, Some(0.4), Some(0.0)),
        deal([5.0, 0.8, 5.0], [3.0, 0.8, 7.0], 0.0, PI, 10.0, 9, Some(-1.0), Some(PI)),
    ];
    put(
        "deals",
        json!(deals
            .iter()
            .map(|d| {
                let mo = m::deal_motion(*d);
                let head = [mo.t0, mo.land, mo.t1, mo.rest[0], mo.rest[1], mo.rest[2]];
                json!([f64s(&head), sweep(|t| mo.at(t), d.t0, mo.t1, mo.land)])
            })
            .collect::<Vec<_>>()),
    );
    let flips = [
        m::flip_motion([0.1, 0.8, 0.2], 0.3, PI, 1.0, true, 0.3),
        m::flip_motion([0.1, 0.8, 0.2], 0.3, 0.0, 1.0, false, 0.3),
        m::flip_motion([-1.0, 0.9, 2.0], -1.2, PI, 4.0, true, 2.5),
    ];
    put(
        "flips",
        json!(flips
            .iter()
            .map(|f| json!([f64s(&[f.t0, f.t1]), sweep(|t| f.at(t), f.t0, f.t1, f.t0)]))
            .collect::<Vec<_>>()),
    );
    put(
        "flipShift",
        json!(f64s(
            &[0.0, 1.0, -2.5, 4.0].iter().flat_map(|&y| m::flip_shift([0.3, 0.8, -0.2], y)).collect::<Vec<f64>>()
        )),
    );
    put(
        "chipStacks",
        json!(AMOUNTS
            .iter()
            .map(|&a| m::chip_stacks(a).iter().flat_map(|&(v, c)| [v, c]).collect::<Vec<u32>>())
            .collect::<Vec<_>>()),
    );
    put(
        "chipDiscs",
        json!(AMOUNTS
            .iter()
            .enumerate()
            .map(|(i, &a)| {
                let fi = i as f64;
                let c = m::chip_discs(a, [0.1 * fi, 0.8, -0.05 * fi], fi * 0.7 - 2.0, i % 2 == 1);
                f64s(&c.iter().flat_map(|c| [c.value as f64, c.pos[0], c.pos[1], c.pos[2]]).collect::<Vec<f64>>())
            })
            .collect::<Vec<_>>()),
    );
    let mut push = Vec::new();
    for dt in [-0.1, 0.0, 0.1, 0.2, 0.225, 0.3, 0.44, 0.45, 1.0] {
        push.extend(m::push_at([0.0, 0.8, 0.0], [0.3, 0.81, -0.2], 2.0, 2.0 + dt, 0.0));
        push.extend(m::push_at([1.0, 0.8, 1.0], [0.0, 0.8, 0.0], 2.0, 2.0 + dt, m::SCOOP_LIFT));
    }
    put("pushAt", json!(f64s(&push)));
    let from = |pos, yaw, roll| m::Pose { pos, yaw, roll, moving: false, held: false };
    let g1 = m::gather_motion(&from([0.1, 0.9, 0.2], 2.0, 0.0), [0.0, 0.8, 0.0], -1.0, 3.0);
    let g2 = m::gather_motion(&from([-2.0, 0.8, 1.0], -3.0, PI), [1.0, 0.85, 0.0], 0.5, 0.0);
    put("gather", json!([sweep(|t| g1.at(t), 3.0, g1.t1, 3.0), sweep(|t| g2.at(t), 0.0, g2.t1, 0.0)]));
    put(
        "riffle",
        json!([0.0, 0.4, 1.3]
            .iter()
            .map(|&yaw| {
                let v: Vec<f64> = (-2..=70)
                    .flat_map(|k| m::riffle_at(5.0 + k as f64 * 0.0123, 5.0, [0.2, 0.8, -0.1], yaw))
                    .flat_map(|(p, y, r)| [-1.0, p[0], p[1], p[2], y, r])
                    .collect();
                f64s(&v)
            })
            .collect::<Vec<_>>()),
    );

    // src/world/card/cardTables.js
    put("seatFloorOk", json!([0.0, 0.66, 0.67, 1.0, 2.0, 2.01, f64::INFINITY, f64::NAN, -1.0].map(t::seat_floor_ok)));
    let yt = [[0.0, 0.0, 1.0, 1.0], [0.0, 0.0, -1.0, 0.0], [2.0, 3.0, 2.0, 3.0], [1.0, -1.0, -4.0, 5.0]];
    put("yawToward", json!(f64s(&yt.map(|a| t::yaw_toward(a[0], a[1], a[2], a[3])))));
    put(
        "spots",
        json!(BOXES
            .iter()
            .map(|b| {
                let s = t::seat_spots(b);
                let n: Vec<f64> = s.iter().flat_map(|p| [p.lx, p.lz, p.nx, p.nz]).collect();
                json!([f64s(&n), s.iter().map(|p| p.side.name()).collect::<Vec<_>>().join(",")])
            })
            .collect::<Vec<_>>()),
    );
    let probe =
        |from: [f64; 3], to: [f64; 3]| ((to[0] * 7.0 + to[2] * 3.0).floor() % 5.0 + 5.0) % 5.0 != 0.0 || from[1] < 0.0;
    put(
        "seats",
        json!((0..5)
            .map(|i| {
                let s = t::card_table_seats(&table_of(i, &matrices), probe);
                json!([f64s(&s.iter().flat_map(seat_nums).collect::<Vec<f64>>()), sides(&s)])
            })
            .collect::<Vec<_>>()),
    );
    put(
        "allSeats",
        json!((0..5).map(|i| f64s(&all_clear(i).iter().flat_map(seat_nums).collect::<Vec<f64>>())).collect::<Vec<_>>()),
    );
    put(
        "frames",
        json!(f64s(
            &frames
                .iter()
                .flat_map(|f| [f.centre[0], f.centre[1], f.centre[2], f.axis_yaw, f.half_long, f.half_short])
                .collect::<Vec<f64>>()
        )),
    );
    let s0 = all_clear(0);
    put("taken", json!(t::taken_seats(&s0, &[[0.9, 0.0, 0.1], [-1.1, 0.8, 0.0], [0.0, 0.0, 0.0]])));
    let idx = |o: Option<usize>| o.map_or(-1, |i| i as i64);
    put(
        "nearest",
        json!([[0.0, 0.0], [1.0, 0.1], [-3.0, 2.0], [0.0, -1.0]]
            .map(|[x, z]| [idx(t::nearest_free_seat(&s0, x, z, &[])), idx(t::nearest_free_seat(&s0, x, z, &[0, 2]))])),
    );

    // src/world/card/cardTableProp.js
    put(
        "prop",
        json!([p::FELT_RECORD, p::GOLD_FELT_RECORD].map(|felt| {
            let mo = p::card_table_prop_model(felt);
            let subs: Vec<Value> = mo
                .draws
                .iter()
                .map(|d| {
                    json!([p::CARD_TABLE_ARCHIVE, p::RECORD_NAMES[d.record as usize], d.start_index, d.index_count / 3])
                })
                .collect();
            json!({
                "positions": f32s(&mo.positions),
                "normals": f32s(&mo.normals),
                "uvs": f32s(&mo.uvs),
                "indices": u32s(&mo.indices),
                "vertices": mo.positions.len() / 3,
                "subMeshes": subs,
            })
        })),
    );
    let tex = p::CARD_TABLE_TEX;
    put("felt", picture(tex, tex, &p::paint_felt(p::FELT_RGB)));
    put("goldFelt", picture(tex, tex, &p::paint_felt(p::GOLD_FELT_RGB)));
    put("wood", picture(tex, tex, &p::paint_wood()));
    put(
        "texelNoise",
        json!(f64s(&[(0, 0, 1), (63, 63, 3), (-5, 7, 2), (1000, -3, 1)].map(|(x, y, s)| p::texel_noise(x, y, s)))),
    );

    // src/world/card/cardHand.js
    put("faceTheEye", json!(f32s(&h::face_the_eye())));
    put("views", want["views"].clone());
    let held_cfg: [(usize, f64, f64, f64); 5] =
        [(2, 0.0, 0.0, 1.0), (2, 1.0, 0.05, 1.0), (3, 0.4, 0.2, 1.6), (1, -1.0, -1.0, 0.5), (5, 0.7, 0.01, 1.25)];
    let mut held = Vec::new();
    for v in &views {
        for (n, peek, lift, fit) in held_cfg {
            held.push(mats(&h::held_matrices(v, n, peek, lift, fit).unwrap()));
        }
    }
    put("held", json!(held));
    let mut src = h::held_matrices(&views[0], 2, 0.0, 0.0, 1.0).unwrap();
    src.extend(h::held_matrices(&views[1], 3, 1.0, 0.03, 1.3).unwrap());
    src.extend(matrices[1..].iter().map(|x| x.unwrap()));
    let mut blends = Vec::new();
    for i in 0..src.len() {
        for u in [-0.5, 0.0, 0.3, 0.5, 0.99, 1.0, 2.0] {
            blends.push(h::blend_matrix(&src[i], &src[(i + 3) % src.len()], u));
        }
    }
    put("blends", json!(mats(&blends)));
    put("heldFit", json!(f64s(&[0.0, 0.5, 0.79, 0.8, 1.7, -1.0].map(h::held_fit))));
    let lifts = [
        (500.0, 450.0, 600.0, 1.0),
        (500.0, 520.0, 600.0, 1.0),
        (700.0, 400.0, 800.0, 2.0),
        (700.0, 400.0, 0.0, 1.0),
        (900.0, 100.0, 800.0, 3.0),
    ];
    put("heldLift", json!(f64s(&lifts.map(|(b, pt, hh, f)| h::held_lift(b, pt, hh, &proj, f)))));
    put("proj", want["proj"].clone());
    let dirs = [Some([0.0, -1.0, 0.0]), Some([0.3, -0.5, 0.2]), Some([0.0, 0.2, 1.0]), Some([0.1, -1e-7, 0.0]), None];
    put("tablePoint", json!(dirs.map(|d| h::table_point([0.0, 1.22, 0.0], d, 0.8).map(|q| f64s(&q)))));
    put("tablePointAbove", json!(h::table_point([0.0, 0.5, 0.0], Some([0.0, -1.0, 0.0]), 0.8).map(|q| f64s(&q))));
    let places = sc::table_places(&frames[0], &seat_ats(&s0), &[0, 1, 2, 3]);
    let pts = [
        [0.0, 0.8, 0.0],
        [0.3, 0.8, 0.2],
        [0.74, 0.8, 0.49],
        [0.76, 0.8, 0.0],
        [-0.2, 0.8, -0.6],
        [10.3, 0.8, -3.6],
        [0.0, 0.8, 0.9],
    ];
    put(
        "hits",
        json!(pts.map(|q| [
            h::on_stack(Some(q), &places.seats[1]),
            h::on_table(Some(q), Some(&frames[0]), 0.0),
            h::on_table(Some(q), Some(&frames[1]), 0.1),
            h::in_bet_zone(Some(q), &places.seats[0], None),
            h::in_bet_zone(Some(q), &places.seats[2], Some(&frames[0])),
        ])),
    );
    let gest = [
        ([100.0, 100.0], [101.0, 102.0], 120.0, 800.0),
        ([100.0, 100.0], [101.0, 102.0], 400.0, 800.0),
        ([100.0, 500.0], [110.0, 380.0], 600.0, 800.0),
        ([100.0, 500.0], [300.0, 380.0], 600.0, 800.0),
        ([100.0, 100.0], [100.0, 120.0], 100.0, 0.0),
    ];
    put(
        "gestures",
        json!(gest.map(|(a, b, ms, hh)| match h::hand_gesture(Some(a), Some(b), ms, hh) {
            Some(h::Gesture::Click) => json!("click"),
            Some(h::Gesture::Push) => json!("push"),
            None => Value::Null,
        })),
    );
    let sq = [[0.0, 5.0], [0.0, 9.6], [0.0, 50.0], [0.0, 200.0], [0.0, -40.0]];
    put(
        "squeezes",
        json!(f64s(&sq.map(|d| h::squeeze_of(Some([0.0, d[0]]), Some([0.0, d[1]]), 800.0).unwrap_or(-1.0)))),
    );
    let base = h::held_matrices(&views[1], 2, 0.5, 0.0, 1.0).unwrap()[1];
    put("squeezeMatrix", json!(mats(&[-0.5, 0.0, 0.4, 1.0, 3.0].map(|s| h::squeeze_matrix(&base, s)))));

    // src/world/card/cardScene.js
    put("places", json!(f64s(&place_nums(&places))));
    put(
        "placesTurned",
        json!((1..5)
            .map(|i| {
                let s = all_clear(i);
                let seat_of: Vec<usize> = (0..s.len()).rev().collect();
                f64s(&place_nums(&sc::table_places(&frames[i], &seat_ats(&s), &seat_of)))
            })
            .collect::<Vec<_>>()),
    );
    let scene_views: Vec<Option<View>> = script["views"].as_array().unwrap().iter().map(view_of).collect();
    let evenings: Vec<Value> = script["evenings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let ti = e["table"].as_u64().unwrap() as usize;
            let seats = all_clear(ti);
            let pl = sc::table_places(&frames[ti], &seat_ats(&seats), &usizes(&e["seatOf"]));
            let mut scene =
                CardScene::new(pl, e["player"].as_u64().unwrap() as usize, e["seed"].as_u64().unwrap() as u32);
            let mut out = Vec::new();
            for s in e["steps"].as_array().unwrap() {
                if let Some(q) = s.get("pose") {
                    let v = q[1].as_i64().unwrap();
                    let view = if v >= 0 { scene_views[v as usize].as_ref() } else { None };
                    let cs = q[2].as_i64().unwrap();
                    let carried = (cs >= 0).then(|| (cs as usize, num(&q[3])));
                    out.push(pic_of(&scene.poses(num(&q[0]), view, carried)));
                } else {
                    scene.on_event(&event_of(s), |seat, r| (10 * seat + r + 1) as i32);
                    out.push(json!(scene.settled_at()));
                }
            }
            json!(out)
        })
        .collect();
    put("evenings", json!(evenings));
    put("script", script.clone());

    // src/world/card/cardRegulars.js
    put("nativeHere", Value::Null);
    let mut looks = Vec::new();
    for seed in SEEDS {
        for bank in 0..=10 {
            for gender in [0, 1] {
                for native in [None, Some("Argonian")] {
                    looks.push(look_str(&rg::regular_look(seed, bank, gender, native)));
                }
            }
        }
    }
    put("looks", json!(looks));
    let session: Vec<rg::SessionSeat> = [
        (true, false, "Ada"),
        (false, false, "Me"),
        (true, false, "Bran"),
        (true, true, "Cyr"),
        (true, false, "Nobody"),
    ]
    .map(|(patron, gone, name)| rg::SessionSeat { patron, gone, name: name.to_string() })
    .to_vec();
    let regs = |name: &str| match name {
        "Ada" => Some(rg::Regular { seed: 11, bank: 0, gender: 1 }),
        "Bran" => Some(rg::Regular { seed: 4000000000, bank: 7, gender: 0 }),
        "Cyr" => Some(rg::Regular { seed: 99, bank: 6, gender: 1 }),
        _ => None,
    };
    let stands = rg::regulars_to_stand(&session, &all_clear(1), &[0, 1, 2, 3, 4], regs, || None, "T1");
    put(
        "stands",
        json!([
            stands
                .iter()
                .map(|s| format!("{}|{}|{}|{}|{}", s.key, s.key, s.name, look_str(&s.look), s.st))
                .collect::<Vec<_>>(),
            f64s(&stands.iter().flat_map(|s| [s.feet[0], s.feet[1], s.feet[2], s.yaw]).collect::<Vec<f64>>()),
        ]),
    );
    put("seatTopByte", json!([0.0, 0.01, 0.025, 0.8, 1.234, 2.0, 3.0, f64::NAN, -1.0].map(rg::seat_top_byte)));

    let got = Value::Object(got);
    let fails: Vec<String> = want
        .as_object()
        .unwrap()
        .iter()
        .filter_map(|(k, w)| match got.get(k) {
            Some(g) => first_diff(k.clone(), g, w),
            None => Some(format!("{k}: missing")),
        })
        .collect();
    assert!(fails.is_empty(), "{} keys differ:\n{}", fails.len(), fails.join("\n"));
}
