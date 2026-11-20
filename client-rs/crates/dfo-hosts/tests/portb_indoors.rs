//! The living indoors (src/scenes/livingWorld/livingIndoors.js) against Node on the toy room of
//! conformance/portb-hosts.fixture.mjs.

use dfo_hosts::living_indoors::*;
use dfo_society::lw_census::Resident;
use dfo_society::lw_living_talk::TownCtx;
use dfo_society::lw_living_town::{LEntry, Res};
use serde_json::Value;
use std::rc::Rc;

const R: f64 = 0.3;
// (x0, x1, z0, z1, top)
const BOXES: [[f64; 5]; 2] = [[4.9, 5.1, -1.0, 5.0, 9.0], [2.0, 3.0, 2.0, 3.0, 0.8]];

fn blocked(x: f64, z: f64) -> bool {
    BOXES.iter().any(|b| x > b[0] - R && x < b[1] + R && z > b[2] - R && z < b[3] + R)
}

struct Toy;

impl RoomCollider for Toy {
    fn walk(&self, q: &mut [f64; 3], dx: f64, _dy: f64, dz: f64, _h: f64) -> bool {
        let mut nx = (10.0 - R).min(R.max(q[0] + dx));
        if blocked(nx, q[2]) {
            nx = q[0];
        }
        let mut nz = (8.0 - R).min(R.max(q[2] + dz));
        if blocked(nx, nz) {
            nz = q[2];
        }
        q[0] = nx;
        q[2] = nz;
        true
    }
    fn raycast(&self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<f64> {
        let mut best: Option<f64> = None;
        for b in BOXES {
            if o[1] >= b[4] {
                continue;
            }
            let (mut t0, mut t1, mut miss) = (f64::NEG_INFINITY, f64::INFINITY, false);
            for (p, v, lo, hi) in [(o[0], d[0], b[0], b[1]), (o[2], d[2], b[2], b[3])] {
                if v.abs() < 1e-12 {
                    if p < lo || p > hi {
                        miss = true;
                    }
                    continue;
                }
                let (a, c) = ((lo - p) / v, (hi - p) / v);
                t0 = t0.max(a.min(c));
                t1 = t1.min(a.max(c));
            }
            if miss || t0 > t1 || t1 < 0.0 || t0 > max {
                continue;
            }
            let t = t0.max(0.0);
            if best.is_none_or(|b| t < b) {
                best = Some(t);
            }
        }
        best
    }
}

fn floor_at(x: f64, _y: f64, z: f64) -> Option<f64> {
    if !(0.0..=10.0).contains(&x) || !(0.0..=8.0).contains(&z) {
        return None;
    }
    if (2.0..=3.0).contains(&x) && (2.0..=3.0).contains(&z) {
        return Some(0.8);
    }
    if (7.5..=9.0).contains(&x) && (6.5..=8.0).contains(&z) {
        return Some(0.5);
    }
    Some(0.0)
}

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portb-hosts/indoors.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: {p} missing (node conformance/portb-hosts.fixture.mjs)");
            None
        }
    }
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-9 * (1.0 + b.abs()), "{what}: {a} vs {b}");
}

fn close3(a: &[f64; 3], b: &Value, what: &str) {
    for k in 0..3 {
        close(a[k], b[k].as_f64().unwrap(), what);
    }
}

fn idx(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

const ORIGIN: [f64; 3] = [1.0, 0.0, 1.0];
const KEEP: [[f64; 3]; 1] = [[3.6, 0.0, 6.4]];
const WAYS: [[f64; 3]; 1] = [[9.5, 0.0, 0.5]];

#[test]
fn the_room_pieces_match_node() {
    let Some(f) = fixture() else { return };
    let toy = Toy;
    let spots = sound_room(ORIGIN, &toy, &floor_at, &KEEP, &WAYS);
    let want = f["spots"].as_array().unwrap();
    assert_eq!(spots.len(), want.len(), "spots");
    for (a, b) in spots.iter().zip(want) {
        close3(a, b, "spot");
    }
    let bed = bed_stand([8.2, 0.5, 7.3], &toy, &floor_at);
    close3(&bed.feet, &f["bed"]["feet"], "bed feet");
    close(bed.yaw, f["bed"]["yaw"].as_f64().unwrap(), "bed yaw");
    let beds: Vec<Value> = beds_of(&["ann", "bob", "cid", "dee"], 3, 1234567.0, 1)
        .into_iter()
        .map(|(i, b)| serde_json::json!([i, b]))
        .collect();
    assert_eq!(Value::from(beds), f["bedsOf"]);
    let order = idx(&f["order"]);
    let sees = |i: usize, j: usize| in_sight(Some(&toy), &spots[i], &spots[j]);
    let tables = tables_of(&spots, &order, &sees);
    let want_t: Vec<Vec<usize>> = f["tables"].as_array().unwrap().iter().map(idx).collect();
    assert_eq!(tables, want_t, "tables");
    let spread = spread_tables(&spots, &tables);
    let want_s: Vec<Vec<usize>> = f["spread"].as_array().unwrap().iter().map(idx).collect();
    assert_eq!(spread, want_s, "spread");
    let mut table_of = vec![-1i64; spots.len()];
    for (ti, tb) in spread.iter().enumerate() {
        for &i in tb {
            table_of[i] = ti as i64;
        }
    }
    for (i, want) in f["faces"].as_array().unwrap().iter().enumerate() {
        close3(&face_of(&spots, &spread[table_of[i] as usize], i, Some(&toy)), want, "face");
    }
    for (p, want) in spots.iter().zip(f["views"].as_array().unwrap()) {
        assert_eq!(in_view(Some(&toy), &[1.0, 1.6, 1.0], p), want.as_bool().unwrap(), "view {p:?}");
    }
    let walkable = |a: &[f64; 3], b: &[f64; 3]| {
        let mut q = [a[0], a[1] + 0.05, a[2]];
        toy.walk(&mut q, b[0] - a[0], 0.0, b[2] - a[2], 1.8);
        dfo_society::town_js::hypot(q[0] - b[0], q[2] - b[2]) < 0.25
    };
    let st = |id: &str, spot: i64, walking: bool| Standing { id: id.into(), spot, walking };
    let standing = [st("ann", 0, false), st("bob", 3, false), st("cid", 7, true), st("dee", -1, false)];
    for s in f["stirs"].as_array().unwrap() {
        let (spot, n, want) = (s[0].as_u64().unwrap() as usize, s[1].as_u64().unwrap() as u32, s[2].as_i64().unwrap());
        assert_eq!(stir_place(&spots, &table_of, &standing, "ann", spot, n, &walkable), want, "stir {spot} {n}");
    }
}

struct ToyTown {
    people: Vec<Res>,
}

fn person(k: usize, id: &str) -> Res {
    let mut name = id.to_string();
    name[..1].make_ascii_uppercase();
    Rc::new(Resident {
        id: id.into(),
        town: 0,
        slot: 0.0,
        roll: 'a',
        name: format!("{name} Smith"),
        gender: 0,
        sex: if k % 2 == 1 { "female" } else { "male" },
        race: String::new(),
        variant: 0.0,
        archive: 0,
        face: 0.0,
        guard: false,
        job: if k == 4 { "minstrel" } else { "drinker" }.into(),
        home: None,
        work: None,
        temper: 0,
        social: 0.0,
        pious: 0.0,
        drink: 0.0,
        cls: None,
        level: 0.0,
        faction: 0.0,
        civvies: None,
    })
}

fn entry(kind: &'static str) -> LEntry {
    LEntry { kind, at: None, t0: 0.0, t1: 0.0, from: None, to: None, armed: None, duty: None, pair: None, uid: 0 }
}

impl IndoorTown for ToyTown {
    fn inside_at(&mut self, _key: f64, _t: f64) -> Vec<(Res, LEntry)> {
        self.people
            .iter()
            .enumerate()
            .map(|(k, r)| (r.clone(), entry(if k == 5 { "home" } else { "tavern" })))
            .collect()
    }
    fn lodgers_at(&mut self, _key: f64, _day: f64) -> Vec<Res> {
        vec![self.people[5].clone()]
    }
    fn day_of(&self, t: f64) -> f64 {
        (t / 1440.0).floor()
    }
    fn talk_beat(&self) -> Option<(f64, f64)> {
        Some((4.0, 0.05))
    }
    fn type_of(&self, _key: f64) -> f64 {
        15.0
    }
    fn greeting_for(&mut self, res: &Res, _t: f64, stopped: bool) -> Option<String> {
        stopped.then(|| format!("well met, {}", res.id))
    }
    fn line_ctx(&self, _t: f64) -> TownCtx {
        TownCtx { town: Some("Toyton".into()), region: Some("Toy Bay".into()), ..TownCtx::default() }
    }
    fn note_crime(&mut self, _id: &str, _day: f64) {}
}

#[test]
fn the_whole_room_runs_as_node_runs_it() {
    let Some(f) = fixture() else { return };
    let toy = Toy;
    let ids = ["ann", "bob", "cid", "dee", "eve", "fay", "gus"];
    let mut town = ToyTown { people: ids.iter().enumerate().map(|(k, id)| person(k, id)).collect() };
    let mut indoors = LivingIndoors::new();
    let beds = [[8.2, 0.5, 7.3]];
    let feet = [1.5, 0.0, 1.5];
    let mut clock = 600.0;
    let frames = f["frames"].as_array().unwrap();
    for (k, want) in frames.iter().enumerate() {
        let w = IndoorWorld {
            key: Some(4242.0),
            only: None,
            collider: Some(&toy),
            shut: Some(&toy),
            floor_at: &floor_at,
            origin: Some(ORIGIN),
            static_feet: &KEEP,
            ways_in: &WAYS,
            clock,
            ready: true,
            beds: &beds,
            rented: -1,
            quest_feet: &[],
        };
        indoors.frame(&w, Some(&mut town), 7.0, feet, 0.7, [feet[0], 1.6, feet[2]]);
        clock += 1.0;
        let got = indoors.stood();
        let want = want.as_array().unwrap();
        assert_eq!(got.len(), want.len(), "frame {k} count");
        for (g, x) in got.iter().zip(want) {
            assert_eq!(g.id, x[0].as_str().unwrap(), "frame {k} id");
            close3(g.at.as_ref().unwrap(), &x[1], &format!("frame {k} {} at", g.id));
            assert_eq!(g.table, x[2].as_i64().unwrap(), "frame {k} {} table", g.id);
            assert_eq!(g.walking, x[3].as_bool().unwrap(), "frame {k} {} walking", g.id);
            assert_eq!(g.bed, x[4].as_i64().unwrap(), "frame {k} {} bed", g.id);
        }
    }
    let room = &f["room"];
    assert_eq!(indoors.spots().len(), room["spots"].as_array().unwrap().len());
    let tof: Vec<i64> = room["tableOf"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
    assert_eq!(indoors.table_of(), &tof[..]);
    close3(&indoors.beds()[0].feet, &room["beds"][0]["feet"], "room bed");
    let said = indoors.speech(Some(4242.0), Some(&town), clock, [feet[0], 1.6, feet[2]]);
    assert!(said.iter().all(|s| s.kind == "talk"));
}

#[test]
fn a_room_off_the_living_town_clears() {
    let toy = Toy;
    let mut indoors = LivingIndoors::new();
    let w = IndoorWorld {
        key: None,
        only: None,
        collider: Some(&toy),
        shut: None,
        floor_at: &floor_at,
        origin: None,
        static_feet: &[],
        ways_in: &[],
        clock: 0.0,
        ready: true,
        beds: &[],
        rented: -1,
        quest_feet: &[],
    };
    assert!(indoors.frame(&w, None, 1.0, [1.0, 0.0, 1.0], 0.0, [1.0, 1.6, 1.0]).is_empty());
    assert_eq!(indoors.size(), 0);
}
