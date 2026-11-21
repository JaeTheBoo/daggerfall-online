//! The roads' live rules against the JS (conformance/dfo-rulesj/d_roads.mjs): each stub host of the fixture is
//! rebuilt here and its record compared.
// the calls run in the JS's order, the slay noted between them
#![allow(clippy::vec_init_then_push)]
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesj::living_roads::{caught, refuses, regard_card, slain, talked, toned, RoadRelations};
use dfo_rulesj::road_fights::{
    FightHost, FightMember, FightParty, FightState, FightTrip, RoadFights, ENDED_MAX, FOE_STAND_M, LIVE_GRACE_MIN,
    LIVE_KEEP_M, LIVE_M,
};
use dfo_rulesj::road_stands::{
    RoadStands, StandCand, StandHost, StandKind, CALM_S, DRAW_M, FIGHT_NEAR_M, HELP_M, KEEP_M,
};
use dfo_rulesj::road_teams::{
    drawn_wagons, hitch_n, horse_capped, wagon_bucket, RoadTeamBoxes, RoadWagon, WagonParts, ROAD_WAGON_KIND,
    WAGONS_DRAWN,
};

const N: f64 = 32768.0 / 819.2;

struct Rel {
    log: Vec<Value>,
    standing: String,
}
impl RoadRelations for Rel {
    fn note(&mut self, id: &str, kind: &str, day: f64) {
        self.log.push(json!(["note", id, kind, day]));
    }
    fn regard(&self, _id: &str, day: f64) -> f64 {
        day * 3.0 - 50.0
    }
    fn standing(&self, _id: &str, _day: f64) -> &str {
        &self.standing
    }
}

fn opt(s: Option<String>) -> Value {
    s.map_or(Value::Null, Value::from)
}
fn s(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}
fn o(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[derive(Default)]
struct Rec {
    dead: bool,
    corpse: bool,
    in_pool: bool,
    by_player: bool,
}

struct Fh {
    recs: Vec<Rec>,
    allied: Vec<bool>,
    spawns: Vec<Value>,
    notes: Vec<Value>,
    turns: Vec<Value>,
    died: Vec<Value>,
    has_died: bool,
    owner: bool,
}
impl FightHost for Fh {
    fn scene_of(&self, x: f64, z: f64) -> [f64; 3] {
        [x / N - 100.0, 2.0, z / N + 50.0]
    }
    fn spawn(&mut self, kind: f64, feet: [f64; 3], yaw: f64, level: f64, allied: bool, gender: &str) -> Option<usize> {
        self.spawns.push(json!([kind, [num(feet[0]), num(feet[1]), num(feet[2])],
            { "yaw": num(yaw), "level": level, "allied": allied, "gender": gender }]));
        self.recs.push(Rec { in_pool: true, ..Default::default() });
        self.allied.push(allied);
        Some(self.recs.len() - 1)
    }
    fn in_pool(&self, r: usize) -> bool {
        self.recs[r].in_pool
    }
    fn remove(&mut self, r: usize) {
        self.recs[r].in_pool = false;
    }
    fn dead(&self, r: usize) -> bool {
        self.recs[r].dead
    }
    fn killed(&self, r: usize) -> bool {
        self.recs[r].dead && self.recs[r].corpse
    }
    fn ready(&self) -> bool {
        true
    }
    fn owner(&self, _: [f64; 3]) -> bool {
        self.owner
    }
    fn has_relations(&self) -> bool {
        true
    }
    fn standing(&self, id: &str, _: f64) -> String {
        let i: usize = id.split('_').nth(1).unwrap().parse().unwrap();
        ["neutral", "enemy", "friend", "hostile", "neutral", "neutral"][i].into()
    }
    fn note(&mut self, id: &str, kind: &str, day: f64) {
        self.notes.push(json!([id, kind, day]));
    }
    fn turn(&mut self, kind: &str, key: &str) -> bool {
        self.turns.push(json!([kind, key]));
        true
    }
    fn on_turn(&mut self) {}
    fn has_died(&self) -> bool {
        self.has_died
    }
    fn died(&mut self, id: &str, t: f64) {
        self.died.push(json!([id, t]));
    }
    fn dies(&self, id: &str) -> bool {
        id.ends_with('2')
    }
    fn turn_key_of(&self, id: &str) -> String {
        format!("key:{id}")
    }
}

struct Sh {
    recs: Vec<Rec>,
    log: Vec<Value>,
    fighting: bool,
    spawn_none: bool,
    cands: Vec<(String, String, Option<String>, bool)>,
}
impl Sh {
    fn cand(&self, id: &str) -> &(String, String, Option<String>, bool) {
        self.cands.iter().find(|c| c.0 == id).unwrap()
    }
}
impl StandHost for Sh {
    fn scene_of(&self, x: f64, z: f64) -> [f64; 3] {
        [x / N, 0.0, z / N]
    }
    fn spawn(&mut self, cls: f64, feet: [f64; 3], yaw: f64, level: f64, allied: bool, gender: &str) -> Option<usize> {
        self.log.push(json!(["spawn", cls, [num(feet[0]), num(feet[1]), num(feet[2])],
            { "yaw": num(yaw), "level": level, "allied": allied, "gender": gender }]));
        if self.spawn_none {
            return None;
        }
        self.recs.push(Rec { in_pool: true, ..Default::default() });
        Some(self.recs.len() - 1)
    }
    fn in_pool(&self, r: usize) -> bool {
        self.recs[r].in_pool
    }
    fn remove(&mut self, r: usize) {
        self.recs[r].in_pool = false;
        self.log.push(json!(["remove"]));
    }
    fn dead(&self, r: usize) -> bool {
        self.recs[r].dead
    }
    fn killed(&self, r: usize) -> bool {
        self.recs[r].dead && self.recs[r].corpse
    }
    fn killed_by_player(&self, r: usize) -> bool {
        self.recs[r].by_player
    }
    fn ready(&self) -> bool {
        true
    }
    fn fighting(&self) -> bool {
        self.fighting
    }
    fn has_relations(&self) -> bool {
        true
    }
    fn standing(&self, id: &str, _: f64) -> String {
        self.cand(id).1.clone()
    }
    fn note(&mut self, id: &str, kind: &str, day: f64) {
        self.log.push(json!(["note", id, kind, day]));
    }
    fn dead_at(&self, id: &str, _: f64) -> bool {
        self.cand(id).3
    }
    fn wanted(&self, id: &str) -> Option<String> {
        self.cand(id).2.clone()
    }
    fn say(&mut self, line: String) {
        self.log.push(json!(["say", line]));
    }
    fn slay(&mut self, id: &str, t: f64) {
        self.log.push(json!(["slay", id, t, true]));
    }
    fn killed_fate(&mut self, id: &str, t: f64) {
        self.log.push(json!(["killed", id, t]));
    }
    fn died(&mut self, id: &str, t: f64) {
        self.log.push(json!(["died", id, t]));
    }
}

fn state_name(s: FightState) -> &'static str {
    match s {
        FightState::Standing => "standing",
        FightState::Live => "live",
        FightState::Won => "won",
        FightState::Lost => "lost",
    }
}

fn living_roads(a: &[Value]) -> Value {
    let clock = f(&a[0]);
    let mut rel = Rel { log: Vec::new(), standing: a[1].as_str().unwrap().into() };
    let mut out = Vec::new();
    out.push(opt(talked(Some(&mut rel), Some("a"), clock)));
    out.push(opt(talked(Some(&mut rel), None, clock)));
    out.push(opt(caught(Some(&mut rel), Some("b"), clock)));
    out.push(opt(caught(Some(&mut rel), None, clock)));
    out.push(opt(toned(Some(&mut rel), Some("c"), -2.0, clock)));
    out.push(opt(toned(Some(&mut rel), Some("c"), 0.5, clock)));
    out.push(opt(toned(Some(&mut rel), Some("c"), 0.0, clock)));
    rel.log.push(json!(["slay", "d", clock, true]));
    out.push(opt(slain(Some(&mut rel), Some("d"), &[], clock)));
    out.push(opt(slain(Some(&mut rel), None, &[], clock)));
    out.push(
        regard_card(Some(&rel), Some("a"), None, clock)
            .map_or(Value::Null, |(r, s)| json!({ "regard": r, "standing": s })),
    );
    out.push(regard_card(Some(&rel), None, None, clock).map_or(Value::Null, |_| json!(1)));
    out.push(opt(refuses(Some(&rel), Some("a"), None, "Anna Ves", clock)));
    out.push(opt(refuses(Some(&rel), Some("a"), None, "", clock)));
    json!({ "out": out, "log": rel.log })
}

fn fight(a: &[Value]) -> Value {
    let enc_id = a[0].as_str().unwrap();
    let k: f64 = enc_id[3..enc_id.find(':').unwrap()].parse().unwrap();
    let n_foes = f(&a[1]) as usize;
    let (ax, az) = (f(&a[2]["x"]), f(&a[2]["z"]));
    let here = [f(&a[3]["x"]), f(&a[3]["z"])];
    let party: Vec<FightMember> = a[4]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| FightMember { id: s(&m["id"]).unwrap(), cls: o(&m["cls"]), level: o(&m["level"]), sex: s(&m["sex"]) })
        .collect();
    let fallen = a[5].as_array().unwrap().iter().map(|x| (s(&x["res"]["id"]).unwrap(), f(&x["t"]))).collect();
    let tri = |v: &Value| -> Vec<(f64, f64, f64)> {
        v.as_array().unwrap().iter().map(|w| (f(&w["x"]), f(&w["z"]), f(&w["yaw"]))).collect()
    };
    let team = (!a[6].is_null()).then(|| (tri(&a[6]["wagons"]), tri(&a[6]["horses"])));
    let kill_plan = f(&a[7]) as u32;
    let trip = FightTrip {
        id: format!("trip{k}"),
        party,
        fallen,
        enc_id: enc_id.into(),
        foes: (0..n_foes).map(|i| 1.0 + i as f64 * 3.0).collect(),
        level: 7.0 + k,
        enc_x: ax,
        enc_z: az,
        t1: 500.0,
    };
    let p = FightParty { trip, x: ax, z: az, fight: true, team };
    let mut h = Fh {
        recs: Vec::new(),
        allied: Vec::new(),
        spawns: Vec::new(),
        notes: Vec::new(),
        turns: Vec::new(),
        died: Vec::new(),
        has_died: a[8].as_bool().unwrap(),
        owner: a[9].as_bool().unwrap(),
    };
    let mut rf = RoadFights::default();
    let dist = dfo_motor::jsmath::hypot2(ax - here[0], az - here[1]) / N;
    rf.frame(&mut h, std::slice::from_ref(&p), Some(here), 100.0, true);
    let stood = rf.fights.len();
    let peer = [
        RoadFights::peer_stands(&h, [ax, az], Some(here)),
        RoadFights::peer_stands(&h, [ax, az], None),
        RoadFights::peer_stands(&h, [ax + 200.0 * N, az], Some(here)),
    ];
    let n = h.recs.len();
    for i in 0..n {
        let allied = h.allied[i];
        let kill = match kill_plan {
            0 => !allied,
            1 => allied,
            _ => i == 0 || i == n - 1,
        };
        if kill {
            h.recs[i].dead = true;
            h.recs[i].corpse = true;
        }
    }
    rf.frame(&mut h, std::slice::from_ref(&p), Some(here), 120.0, true);
    let state = rf.fights.first().map_or(Value::Null, |(_, f)| state_name(f.state).into());
    rf.frame(&mut h, &[], Some(here), if k as u32 % 2 == 1 { 700.0 } else { 499.0 }, true);
    json!({ "dist": dist, "stood": stood, "spawns": h.spawns, "peer": peer, "state": state, "notes": h.notes,
        "turns": h.turns, "died": h.died, "after": rf.fights.len() })
}

fn stands(a: &[Value]) -> Value {
    let k = f(&a[5]) as u32;
    let cands: Vec<StandCand> = a[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| StandCand {
            id: s(&c["res"]["id"]).unwrap(),
            cls: o(&c["res"]["cls"]),
            name: s(&c["res"]["name"]).unwrap(),
            level: o(&c["res"]["level"]),
            sex: s(&c["res"]["sex"]),
            members: c["trip"]["party"].as_array().unwrap().iter().map(|m| s(&m["id"]).unwrap()).collect(),
            x: f(&c["x"]),
            z: f(&c["z"]),
            yaw: o(&c["yaw"]),
        })
        .collect();
    let here = [f(&a[1]["x"]), f(&a[1]["z"])];
    let mut h = Sh {
        recs: Vec::new(),
        log: Vec::new(),
        fighting: a[2].as_bool().unwrap(),
        spawn_none: a[3].as_bool().unwrap(),
        cands: a[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (s(&c["res"]["id"]).unwrap(), s(&c["standing"]).unwrap(), s(&c["wanted"]), c["dead"].as_bool().unwrap())
            })
            .collect(),
    };
    let ground = a[4].as_bool().unwrap();
    let mut rs = RoadStands::default();
    rs.frame(&mut h, &cands, Some(here), 3000.0, 1.0, true);
    let kind = |k: StandKind| if k == StandKind::Foe { "foe" } else { "friend" };
    let stood: Vec<Value> = rs.stands.iter().map(|(id, s)| json!([id, kind(s.kind), s.failed])).collect();
    for (i, rec) in h.recs.iter_mut().enumerate() {
        if i % 3 == 0 {
            rec.dead = true;
            rec.corpse = true;
            rec.by_player = (i as u32 + k) % 2 == 1;
        }
        if i % 3 == 1 && k % 4 == 1 {
            rec.dead = true;
        }
    }
    h.fighting = false;
    for st in 0..3 {
        rs.frame(&mut h, &cands, Some(here), 3001.0 + f64::from(st), 3.0, ground);
    }
    let left: Vec<Value> = rs.stands.iter().map(|(id, s)| json!([id, s.calm])).collect();
    json!({ "stood": stood, "log": h.log, "left": left })
}

fn teams(a: &[Value]) -> Value {
    let wagons: Vec<RoadWagon> = a[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            let v3 = |v: &Value| [f(&v[0]), f(&v[1]), f(&v[2])];
            RoadWagon {
                key: s(&w["key"]).unwrap(),
                dist_m: f(&w["distM"]),
                feet: v3(&w["feet"]),
                front: v3(&w["front"]),
                yaw: f(&w["yaw"]),
                tier: f(&w["tier"]),
                s: f(&w["s"]),
                moving: w["moving"].as_bool().unwrap(),
                hitched: w["hitched"] != json!(false),
            }
        })
        .collect();
    let parts = (!a[2].is_null()).then(|| WagonParts {
        wheel_radius: f(&a[2]["wheelRadius"]),
        min: [f(&a[2]["bounds"]["min"][0]), f(&a[2]["bounds"]["min"][1]), f(&a[2]["bounds"]["min"][2])],
        max: [f(&a[2]["bounds"]["max"][0]), f(&a[2]["bounds"]["max"][1]), f(&a[2]["bounds"]["max"][2])],
    });
    let (ground, grow, k) = (a[3].as_bool().unwrap(), f(&a[4]), f(&a[5]) as u32);
    let drawn = drawn_wagons(&wagons);
    let horses =
        a[1].as_array().unwrap().iter().filter(|h| !horse_capped(h["key"].as_str().unwrap(), &wagons, &drawn)).count();
    let mut boxes = RoadTeamBoxes::default();
    let mut meshes = Vec::new();
    let poses = boxes.sync(
        &wagons,
        parts.as_ref(),
        ground,
        grow,
        |key, m| meshes.push(json!([wagon_bucket(key), m.iter().map(|v| f64::from(*v)).collect::<Vec<_>>()])),
        |_| {},
    );
    let drawn_out: Vec<Value> = poses
        .iter()
        .map(|p| {
            json!([p.position.map(num), p.rotation.map(num), p.tier, num(p.angle), p.grow, ROAD_WAGON_KIND, p.hitched])
        })
        .collect();
    let hitch = match k {
        2 => Some(3.5),
        3 => Some(-1.0),
        _ => None,
    };
    json!({ "drawn": drawn_out, "meshes": meshes,
        "shown": { "horses": horses, "wagons": poses.len(), "boxes": boxes.boxes.keys().collect::<Vec<_>>() },
        "hitchN": hitch_n(hitch) })
}

#[test]
fn roads_match_js() {
    check("d_roads.json", 30, |name, a| match name {
        "livingRoads" => living_roads(a),
        "livingRoadsNoRel" => {
            json!([opt(talked(None, Some("a"), 5000.0)), Value::Null, opt(refuses(None, Some("a"), None, "A", 5000.0))])
        }
        "fightConsts" => json!({ "LIVE_M": LIVE_M, "LIVE_KEEP_M": LIVE_KEEP_M, "FOE_STAND_M": FOE_STAND_M,
            "LIVE_GRACE_MIN": LIVE_GRACE_MIN, "ENDED_MAX": ENDED_MAX }),
        "fight" => fight(a),
        "standConsts" => json!({ "DRAW_M": DRAW_M, "HELP_M": HELP_M, "KEEP_M": KEEP_M, "CALM_S": CALM_S,
            "FIGHT_NEAR_M": FIGHT_NEAR_M }),
        "stands" => stands(a),
        "teamConsts" => json!({ "kind": ROAD_WAGON_KIND, "drawn": WAGONS_DRAWN, "bucket": wagon_bucket("k1") }),
        "teams" => teams(a),
        _ => panic!("unknown case {name}"),
    });
}
