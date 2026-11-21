//! The living world's roads against the JS: every case in conformance/fixtures/society_trips.
//! Run `node conformance/society_trips.fixture.mjs` in client-rs first (the fixtures are written by the JS, not kept in
//! git). The small world the JS walked is built again here from world.json and the same rules.

use dfo_sheet::js::number_to_string;
use dfo_society::lw_caravan_door::*;
use dfo_society::lw_carried::*;
use dfo_society::lw_census::{Resident, Roster};
use dfo_society::lw_deep_route::*;
use dfo_society::lw_outlaws::*;
use dfo_society::lw_relations_full::*;
use dfo_society::lw_seed::{lw_seed, text_seed, SeededRng};
use dfo_society::lw_trips::*;
use dfo_society::lw_trouble::*;
use dfo_society::lw_wagons::*;
use dfo_society::lw_ways::WayPlan;
use dfo_society::regard::regard_day_of;
use dfo_society::town_js::hypot;
use serde_json::{json, Map, Value};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

fn must(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_trips").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|_| {
        panic!("{name} missing: run `node conformance/society_trips.fixture.mjs` in client-rs first")
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the name of one JSON cannot carry (null is a NaN the JS wrote).
fn n(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::Null => f64::NAN,
        v => v.as_f64().unwrap_or_else(|| panic!("not a number: {v}")),
    }
}

fn on(v: Option<&Value>) -> Option<f64> {
    v.filter(|v| !v.is_null()).map(n)
}

fn st(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("not a string: {v}"))
}

fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("not a list: {v}"))
}

/// Two JSON values equal as the JS sees them: numbers by value, objects by keys.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn check(got: &Value, want: &Value, what: &str) {
    assert!(same(got, want), "{what}\n got {got}\nwant {want}");
}

/// A number as JSON carries it (`JSON.stringify`: a NaN or an infinity is null).
fn jn(x: f64) -> Value {
    if x.is_finite() {
        json!(x)
    } else {
        Value::Null
    }
}

fn jo(x: Option<f64>) -> Value {
    x.map_or(Value::Null, jn)
}

// ─── THE WORLD ─────────────────────────────────────────────────────────────────────────────────────────────────────────

fn town_of(v: &Value) -> Town {
    Town {
        map_id: n(&v["mapId"]),
        name: v.get("name").and_then(Value::as_str).map(String::from),
        px: on(v.get("px")),
        py: on(v.get("py")),
        kind: on(v.get("type")),
        region: on(v.get("region")),
        area: on(v.get("area")),
        blocks: on(v.get("blocks")).unwrap_or(f64::NAN),
        port: v.get("port").and_then(Value::as_bool).unwrap_or(false),
        w: on(v.get("w")),
        h: on(v.get("h")),
        dungeon_type: on(v.get("dungeonType")),
        wild: false,
    }
}

fn resident_of(v: &Value) -> Resident {
    Resident {
        id: st(&v["id"]).into(),
        town: n(&v["town"]) as u32,
        slot: n(&v["slot"]),
        roll: 't',
        name: st(&v["name"]).into(),
        gender: 0,
        sex: "male",
        race: String::new(),
        variant: 0.0,
        archive: 0,
        face: 0.0,
        guard: false,
        job: st(&v["job"]).into(),
        home: None,
        work: None,
        temper: 0,
        social: 0.0,
        pious: 0.0,
        drink: 0.0,
        cls: on(v.get("cls")).map(|c| c as i32),
        level: n(&v["level"]),
        faction: 0.0,
        civvies: None,
    }
}

fn cheb(t: &Town, px: f64, py: f64) -> f64 {
    (t.px.unwrap_or(f64::NAN) - px).abs().max((t.py.unwrap_or(f64::NAN) - py).abs())
}

fn dry(nx: f64, nz: f64) -> bool {
    let (gx, gz) = (nx / 32768.0, nz / 32768.0);
    let (px, pz) = (gx.floor(), gz.floor());
    let wet = (px * 7.0 + pz * 13.0) % 11.0 == 0.0 || (px % 4.0 == 1.0 && gx - px < 0.08);
    !wet
}

const KINDS: [&str; 3] = ["road", "track", "open"];

fn route(a: &Town, b: &Town) -> Option<WayPlan> {
    let (ax, ay) = (a.px.unwrap_or(0.0), a.py.unwrap_or(0.0));
    let (dx, dy) = (b.px.unwrap_or(0.0) - ax, b.py.unwrap_or(0.0) - ay);
    let nn = dx.abs().max(dy.abs());
    if nn == 0.0 || nn > 20.0 || (a.map_id + b.map_id) % 7.0 == 3.0 {
        return None;
    }
    let mut pixels = Vec::new();
    let mut kinds = Vec::new();
    let mut i = 0.0;
    while i <= nn {
        let x = ax + ((dx * i) / nn + 0.5).floor();
        let y = ay + ((dy * i) / nn + 0.5).floor();
        pixels.push([x as i64, y as i64]);
        kinds.push(KINDS[((((x + 2.0 * y) % 3.0) + 3.0) % 3.0) as usize].to_string());
        i += 1.0;
    }
    Some(WayPlan { pixels, kinds, cost: None })
}

fn fated(res: &Resident, k: f64) -> bool {
    lw_seed(&[f64::from(res.town), res.slot, k, 0x46415445 as f64]).is_multiple_of(19)
}

struct Fix {
    towns: Vec<Rc<Town>>,
    dungeons: Vec<Rc<Town>>,
    rosters: HashMap<u64, Rc<Roster>>,
    routs: HashMap<String, f64>,
    pending: Cell<Option<(f64, f64)>>,
    waiting: Cell<Option<f64>>,
    hideouts: RefCell<HashMap<u64, Vec<Hideout>>>,
    names: HashMap<(u32, i32, i32), String>,
    banks: HashMap<u64, i32>,
    theatre: (f64, f64, f64, Vec<f64>),
}

impl Fix {
    fn load() -> Fix {
        let w = must("world.json");
        let names_json = must("names.json");
        let towns: Vec<Rc<Town>> = arr(&w["towns"]).iter().map(|t| Rc::new(town_of(t))).collect();
        let dungeons = arr(&w["dungeons"]).iter().map(|t| Rc::new(town_of(t))).collect();
        let mut rosters = HashMap::new();
        for r in arr(&w["rosters"]) {
            let list = arr(&r[1]).iter().map(resident_of).collect();
            rosters.insert(n(&r[0]).to_bits(), Rc::new(Roster { list, wide_from: n(&r[2]) }));
        }
        let routs = arr(&w["routs"]).iter().map(|r| (st(&r[0]).to_string(), n(&r[1]))).collect();
        let names = arr(&names_json["names"])
            .iter()
            .map(|r| ((n(&r[0]) as u32, n(&r[1]) as i32, n(&r[2]) as i32), st(&r[4]).to_string()))
            .collect();
        let banks = arr(&names_json["banks"]).iter().map(|r| (n(&r[0]).to_bits(), n(&r[1]) as i32)).collect();
        let th = &names_json["theatre"];
        let theatre = (n(&th["x0"]), n(&th["x1"]), n(&th["y0"]), arr(&th["rows"]).iter().map(n).collect());
        Fix {
            towns,
            dungeons,
            rosters,
            routs,
            pending: Cell::new(None),
            waiting: Cell::new(None),
            hideouts: RefCell::default(),
            names,
            banks,
            theatre,
        }
    }

    fn town(&self, id: f64) -> Rc<Town> {
        self.towns.iter().find(|t| t.map_id == id).cloned().unwrap_or_else(|| panic!("no town {id}"))
    }

    fn dungeon(&self, id: f64) -> Rc<Town> {
        self.dungeons.iter().find(|t| t.map_id == id).cloned().unwrap_or_else(|| panic!("no dungeon {id}"))
    }

    fn resident(&self, id: &str) -> Resident {
        self.rosters.values().flat_map(|r| r.list.iter()).find(|r| r.id == id).cloned().expect("resident")
    }

    fn hideouts_for(&self, area: f64) -> Vec<Hideout> {
        if let Some(h) = self.hideouts.borrow().get(&area.to_bits()) {
            return h.clone();
        }
        let h = hideouts_of(area, self as &dyn OutlawWorld).unwrap_or_default();
        self.hideouts.borrow_mut().insert(area.to_bits(), h.clone());
        h
    }
}

impl TripWorld for Fix {
    fn towns_near(&self, px: f64, py: f64, r: f64) -> Vec<Rc<Town>> {
        if let Some(w) = self.waiting.get() {
            if self.towns.iter().any(|t| t.map_id == w && cheb(t, px, py) <= 0.0) {
                return Vec::new();
            }
        }
        self.towns.iter().filter(|t| cheb(t, px, py) <= r).cloned().collect()
    }
    fn route_of(&self, a: &Town, b: &Town) -> Option<Option<WayPlan>> {
        if self.pending.get() == Some((a.map_id, b.map_id)) {
            return None;
        }
        Some(route(a, b))
    }
    fn roster_of(&self, town: &Town) -> Rc<Roster> {
        self.rosters
            .get(&town.map_id.to_bits())
            .cloned()
            .unwrap_or_else(|| Rc::new(Roster { list: Vec::new(), wide_from: 0.0 }))
    }
    fn temple_town(&self, town: &Town) -> Option<bool> {
        Some(town.map_id % 3.0 == 0.0)
    }
    fn holder_of(&self, res: &Resident, k: f64) -> Option<Resident> {
        (!lw_seed(&[f64::from(res.town), res.slot, k, 0x484f4c44 as f64]).is_multiple_of(13)).then(|| res.clone())
    }
    fn has_dungeons(&self) -> bool {
        true
    }
    fn dungeons_near(&self, px: f64, py: f64, r: f64) -> Vec<Rc<Town>> {
        self.dungeons.iter().filter(|t| cheb(t, px, py) <= r).cloned().collect()
    }
    fn fated(&self, res: &Resident, k: f64) -> bool {
        fated(res, k)
    }
    fn has_fate(&self) -> bool {
        true
    }
    fn fate(&self, trip: Trip, book: &mut RoadBook) -> Option<Trip> {
        let cover = patrol_cover(&trip, self, book)?;
        let enc = trouble_of(&trip, &Tw { fix: self, cover });
        Some(troubled_trip(&trip, enc))
    }
    fn lanes_from(&self, t: &Town) -> Lanes {
        if !t.port {
            return Lanes::Got(Vec::new());
        }
        let tx = t.px.unwrap_or(0.0);
        Lanes::Got(
            self.towns
                .iter()
                .filter(|p| p.port && p.map_id != t.map_id)
                .map(|p| Lane {
                    to: Some(p.clone()),
                    len: (hypot(p.px.unwrap_or(0.0) - tx, p.py.unwrap_or(0.0) - t.py.unwrap_or(0.0)) * 819.2 * 1.3)
                        .floor(),
                    key: format!("{}>{}", number_to_string(t.map_id), number_to_string(p.map_id)),
                    far: (tx >= 1000.0) != (p.px.unwrap_or(0.0) >= 1000.0),
                })
                .collect(),
        )
    }
    fn dry_at(&self) -> Option<DryFn> {
        Some(Rc::new(dry))
    }
    fn market_band_of(&self, t: &Town, day: f64) -> Option<String> {
        match ((((t.map_id + day) % 4.0) + 4.0) % 4.0) as i32 {
            0 => Some("Booming".into()),
            1 => Some("Destitute".into()),
            _ => None,
        }
    }
    fn waiting(&self, t: &Town) -> bool {
        self.waiting.get() == Some(t.map_id)
    }
    fn long_passages(&self) -> bool {
        true
    }
}

impl OutlawWorld for Fix {
    fn towns_in(&self, area: f64) -> Vec<Rc<Town>> {
        self.towns.iter().filter(|t| t.area == Some(area)).cloned().collect()
    }
    fn route_of(&self, a: &Town, b: &Town) -> Option<Option<WayPlan>> {
        Some(route(a, b))
    }
    fn towns_near(&self, px: f64, py: f64, r: f64) -> Vec<Rc<Town>> {
        self.towns.iter().filter(|t| cheb(t, px, py) <= r).cloned().collect()
    }
    fn dry_at(&self, nx: f64, nz: f64) -> Option<bool> {
        Some(dry(nx, nz))
    }
    fn theatre_at(&self, px: f64, py: f64) -> f64 {
        let (x0, x1, y0, rows) = &self.theatre;
        assert!(px >= *x0 && px <= *x1 && py >= *y0, "theatreAt({px}, {py}) was never asked of the JS");
        let w = x1 - x0 + 1.0;
        *rows.get(((py - y0) * w + (px - x0)) as usize).expect("theatre table")
    }
}

impl OutlawNames for Fix {
    fn name_bank_of_area(&self, area: f64) -> i32 {
        *self.banks.get(&area.to_bits()).unwrap_or_else(|| panic!("no bank asked for area {area}"))
    }
    fn person_name(&self, seed: u32, bank: i32, gender: i32, _region: f64) -> String {
        self.names.get(&(seed, bank, gender)).cloned().unwrap_or_else(|| panic!("name {seed} {bank} {gender} unasked"))
    }
}

struct Tw<'a> {
    fix: &'a Fix,
    cover: bool,
}

impl TroubleWorld for Tw<'_> {
    fn climate_at(&self, px: f64, py: f64) -> f64 {
        (((px + py * 2.0) % 5.0) + 5.0) % 5.0
    }
    fn foes_of(&self, q: &FoeAsk, rolls: &mut SeededRng) -> Option<Vec<f64>> {
        if q.climate_index == 0.0 {
            return None;
        }
        let mut out = Vec::new();
        let mut i = 0.0;
        while i < q.size {
            out.push((rolls.next_f64() * 30.0).floor() + q.dungeon_type.unwrap_or(0.0));
            i += 1.0;
        }
        Some(out)
    }
    fn foe_level(&self, kind: f64, level: f64) -> Option<f64> {
        Some(level + kind % 3.0)
    }
    fn dies(&self, m: &Resident, trip: &Trip) -> bool {
        fated(m, trip.k) && !text_seed(&m.id).is_multiple_of(3)
    }
    fn diced(&self, m: &Resident, trip: &Trip) -> bool {
        fated(m, trip.k)
    }
    fn turn_of(&self, id: &str) -> Option<&'static str> {
        match text_seed(id) % 6 {
            0 => Some("won"),
            1 => Some("lost"),
            _ => None,
        }
    }
    fn covered(&self, _trip: &Trip) -> bool {
        self.cover
    }
    fn band_at(&self, trip: &Trip, px: f64, py: f64, t: f64) -> Option<BandTrouble> {
        let hs = self.fix.hideouts_for(trip.from.area.unwrap_or(f64::NAN));
        band_trouble(trip, px, py, t, &hs, Some(&self.fix.routs), 6, self.fix)
    }
}

// ─── THE TRIPS AS JSON ─────────────────────────────────────────────────────────────────────────────────────────────────

fn enc_out(e: &Encounter) -> Value {
    json!({
        "id": e.id, "leg": e.leg, "camp": e.camp, "t0": jn(e.t0), "t1": jn(e.t1), "fightEnd": jn(e.fight_end), "s": jn(e.s),
        "x": jn(e.x), "z": jn(e.z), "px": jn(e.px), "py": jn(e.py), "foes": e.foes.iter().map(|f| jn(*f)).collect::<Vec<_>>(),
        "level": jn(e.level), "kind": e.kind, "shape": e.shape, "dead": e.dead, "band": e.band, "bandName": e.band_name,
        "inside": e.inside, "atSea": e.at_sea,
    })
}

fn trip_out(t: &Trip) -> Value {
    json!({
        "id": t.id, "k": jn(t.k), "kind": t.kind, "leader": t.leader.id,
        "party": t.party.iter().map(|p| p.id.clone()).collect::<Vec<_>>(),
        "from": jn(t.from.map_id), "to": jn(t.to.map_id), "pace": jn(t.pace),
        "t": [jn(t.out_t0), jn(t.out_t1), jn(t.back_t0), jn(t.back_t1)], "trim": [jn(t.trim0), jn(t.trim1)],
        "way": {
            "n": t.way.pts.len(), "len": jn(t.way.len),
            "inns": t.way.inns.iter().flatten().map(|i| json!([jn(i.s), jn(i.town.map_id)])).collect::<Vec<_>>(),
            "dry": t.way.dry.is_some(),
        },
        "enc": t.enc.as_ref().map_or(Value::Null, |e| enc_out(e)),
        "halt": t.halt.as_ref().map_or(Value::Null, |h| json!({"t0": jn(h.t0), "t1": jn(h.t1), "fightEnd": jn(h.fight_end), "s": jn(h.s), "leg": h.leg})),
        "fallen": t.fallen.iter().map(|f| json!([f.res.id, jn(f.t), jn(f.s), f.inside, f.hand, f.at_sea])).collect::<Vec<_>>(),
        "turned": t.turned,
        "dive": t.dive.map_or(Value::Null, |d| json!([jn(d[0]), jn(d[1])])),
        "sea": t.sea.as_ref().map_or(Value::Null, |s| json!([s.key, jn(s.len), jo(s.cycles)])),
        "market": t.market,
        "wild": t.wild.map_or(Value::Null, |w| json!([jn(w[0]), jn(w[1])])),
        "company": t.company.as_ref().map_or(Value::Null, |c| json!([c.0, c.1])),
        "holy": t.holy.map_or(Value::Null, |h| json!([jn(h[0]), jn(h[1])])),
        "hiredBy": t.hired_by,
        "robbed": t.robbed.as_ref().map_or(Value::Null, |r| json!([jn(r.0), r.1])),
        "toWild": t.to.wild,
    })
}

fn at_out(p: &PartyAt) -> Value {
    let mut m = Map::new();
    m.insert("phase".into(), json!(p.phase));
    let mut put = |k: &str, v: Option<f64>| {
        if let Some(v) = v {
            m.insert(k.into(), jn(v));
        }
    };
    put("x", p.x);
    put("z", p.z);
    put("yaw", p.yaw);
    put("s", p.s);
    for (k, v) in [("camp", p.camp), ("halt", p.halt), ("fight", p.fight)] {
        if let Some(v) = v {
            m.insert(k.into(), json!(v));
        }
    }
    if let Some(inn) = &p.inn {
        m.insert("inn".into(), jn(inn.map_id));
    }
    Value::Object(m)
}

fn ids(trips: &[Rc<Trip>]) -> Value {
    json!(trips.iter().map(|t| t.id.clone()).collect::<Vec<_>>())
}

fn trip_key(mpm: f64, t: &Trip) -> String {
    format!("{}|{}|{}|{}", number_to_string(mpm), t.id, t.party.len(), number_to_string(t.back_t1))
}

#[test]
fn tables_match_the_js() {
    let t = must("tables.json");
    assert_eq!(NATIVE_PER_M, n(&t["nativePerM"]));
    assert_eq!(HITCH_N, n(&t["hitchN"]));
    assert_eq!(CART_FOOT_N.back, n(&t["cartFoot"]["back"]));
    assert_eq!(CART_FOOT_N.front, n(&t["cartFoot"]["front"]));
    assert_eq!(CART_FOOT_N.half, n(&t["cartFoot"]["half"]));
    assert_eq!(HORSE_FOOT_HALF, n(&t["horseFoot"]["half"]));
    assert_eq!(HORSE_FOOT_SIDE, n(&t["horseFoot"]["side"]));
    assert_eq!(REGION_COUNT, n(&t["regionCount"]));
    let crimes: Vec<f64> = arr(&t["crimes"]).iter().map(n).filter(|c| *c != 0.0).collect();
    assert_eq!(crimes, (1..=15).map(f64::from).collect::<Vec<_>>());
    assert_eq!(counter_kind("merchant"), Some(n(&t["generalStore"])));
    assert_eq!(counter_kind("pedlar"), Some(n(&t["pawnShop"])));
    assert_eq!(
        OUTLAW_CLASSES.iter().map(|c| f64::from(*c)).collect::<Vec<_>>(),
        arr(&t["outlawClasses"]).iter().map(n).collect::<Vec<_>>()
    );
    assert_eq!(WORLD_PIXEL_KEYS, n(&t["worldPixelKeys"]));
    assert_eq!(AREA_COUNT, n(&t["areaCount"]));
    assert_eq!(DISTRICTS_ACROSS, n(&t["districtsAcross"]));
    assert_eq!(STOP_FOE, n(&t["stopFoe"]));
    assert_eq!(STOP_TREASURE, n(&t["stopTreasure"]));
    assert_eq!(CALENDAR_MPM, n(&t["calendarMpm"]));
    assert_eq!(n(&t["genders"]["Female"]) as i32, dfo_society::town_tables::FEMALE);
}

#[test]
fn laws_match_the_js() {
    let fix = Fix::load();
    let l = must("laws.json");
    for c in arr(&l["laws"]) {
        let w = &c["walked"];
        assert_eq!(walked_minutes(n(&w[0]), n(&w[1])), n(&w[2]), "walked {w}");
        let w = &c["when"];
        assert_eq!(when_walked(n(&w[0]), n(&w[1])), n(&w[2]), "when {w}");
    }
    for c in arr(&l["paces"]) {
        assert_eq!(pace_scale(n(&c[0])), n(&c[1]));
    }
    for c in arr(&l["nearKeys"]) {
        assert_eq!(living_near_key(n(&c[0]), n(&c[1]), n(&c[2])), n(&c[3]), "near key {c}");
    }
    for c in arr(&l["marketDays"]) {
        let t = fix.town(n(&c[0]));
        assert_eq!(market_day(&t, n(&c[1]), c[2].as_str()), c[3].as_bool().unwrap(), "market {c}");
    }
    for c in arr(&l["cycles"]) {
        let res = fix.resident(st(&c[0]));
        let cy = cycle_of(&res, n(&c[1]), n(&c[2]));
        check(&json!({"k": cy.k, "start": cy.start, "len": cy.len}), &c[3], "cycle");
    }
    for c in arr(&l["leaders"]) {
        let res = fix.resident(st(&c[0]));
        let town = fix.town(f64::from(res.town));
        let roster = TripWorld::roster_of(&fix, &town);
        if c[1] == "voyage" {
            let (k0, m) = voyage_block(&res, &town, 30.0, &fix, 2.0);
            check(&json!({"k0": k0, "m": m}), &c[2], "voyage block");
            check(&json!(cycles_about(&res, &town, 30.0, &fix, 2.0)), &c[3], "cycles about");
            assert_eq!(sea_rolled(&res, 30.0), c[4].as_bool().unwrap());
            continue;
        }
        check(&json!(leader_of(&res, &roster).map(|r| r.id)), &c[1], &format!("leader of {}", res.id));
        check(&json!(contract_of(&res, &roster).map(|r| r.id)), &c[2], &format!("contract of {}", res.id));
        assert_eq!(place_cycle(&res, &roster, 120.0, 2.0), n(&c[3]));
    }
    for c in arr(&l["bounds"]) {
        let (a, b) = (fix.town(n(&c[1])), fix.town(n(&c[2])));
        assert_eq!(road_bound(st(&c[0]), &a, &b), c[3].as_bool().unwrap(), "bound {c}");
    }
}

fn point(p: WayPoint) -> Value {
    json!({"x": jn(p.x), "z": jn(p.z), "yaw": jn(p.yaw)})
}

#[test]
fn ways_match_the_js() {
    let fix = Fix::load();
    for c in arr(&must("ways.json")) {
        let (a, b) = (fix.town(n(&c["a"])), fix.town(n(&c["b"])));
        let plan = route(&a, &b).expect("a way");
        let way = inns_along(way_of(&plan, TripWorld::dry_at(&fix)), &plan, &fix, &a, &b);
        check(&json!(way.pts), &c["pts"], "pts");
        check(&json!(way.cum), &c["cum"], "cum");
        assert_eq!(way.len, n(&c["len"]));
        check(
            &json!(way.inns.iter().flatten().map(|i| json!([i.s, i.town.map_id])).collect::<Vec<_>>()),
            &c["inns"],
            "inns",
        );
        check(&json!([town_exit(&a, &way, false), town_exit(&b, &way, true), town_trim(&a)]), &c["exit"], "exit");
        check(&json!(way_trims(&a, Some(&b), &way)), &c["trims"], "trims");
        check(&json!(way_trims(&a, None, &way)), &c["trimsWild"], "trims wild");
        for s in arr(&c["samples"]) {
            let (at, side, dir) = (n(&s[0]), n(&s[1]), n(&s[4]));
            check(&point(way_at(&way, at)), &s[2], "wayAt");
            check(&point(lane_at(&way, at, side)), &s[3], "laneAt");
            let (lo, hi) = (3000.0, way.len - 3000.0);
            assert_eq!(dry_stop(&way, at, dir, lo, hi), n(&s[5]), "dryStop {s}");
            assert_eq!(night_stop(&way, at, dir, lo, hi), n(&s[6]), "nightStop {s}");
        }
    }
}

/// Every run's trips, in the order the JS first met them (the take reads them so).
struct Ran {
    all: Vec<(String, f64, Rc<Trip>)>,
}

fn replay_runs(fix: &Fix, cases: &Value) -> Ran {
    let mut all: Vec<(String, f64, Rc<Trip>)> = Vec::new();
    for run in arr(&cases["runs"]) {
        let mpm = n(&run["mpm"]);
        let mut book = RoadBook::new(mpm);
        for c in arr(&run["towns"]) {
            let town = fix.town(n(&c[0]));
            let got = town_trips(&town, n(&c[1]), fix, &mut book);
            check(&got.as_ref().map_or(Value::Null, |g| ids(g)), &c[2], &format!("townTrips {} at {}", c[0], c[1]));
            for t in got.unwrap_or_default() {
                let key = trip_key(mpm, &t);
                if !all.iter().any(|(k, _, _)| *k == key) {
                    all.push((key, mpm, t));
                }
            }
        }
        for c in arr(&run["news"]) {
            let town = fix.town(n(&c[0]));
            let m = n(&c[1]);
            let got = town_trips(&town, m, fix, &mut book).expect("trips");
            let news: Vec<Value> = news_of(&got, m + 2000.0)
                .into_iter()
                .map(|x| {
                    let mut v = json!({"id": x.id, "enc": x.enc, "kind": x.kind, "who": x.who, "foe": jo(x.foe), "place": x.place, "t": jn(x.t), "dive": x.dive, "sea": x.sea});
                    if let Some(b) = x.band {
                        v["band"] = json!(b);
                    }
                    v
                })
                .collect();
            check(&json!(news), &c[2], "news");
        }
        for c in arr(&run["away"]) {
            let town = fix.town(n(&c[0]));
            let got = town_trips(&town, n(&c[1]), fix, &mut book).expect("trips");
            let res = fix.resident(st(&c[2]));
            let away: Vec<Value> = away_of(&res, &got)
                .iter()
                .map(|a| json!({"t0": jn(a.t0), "t1": jn(a.t1), "yaw": jn(a.yaw), "armed": a.armed, "dock": a.dock}))
                .collect();
            check(&json!(away), &c[3], "away");
        }
        for c in arr(&run["visitors"]) {
            let town = fix.town(n(&c[0]));
            let got = visitors_of(&town, n(&c[1]), fix, &mut book).map(|v| {
                v.iter()
                    .map(|x| json!([x.res.id, x.trip.id, jn(x.in_t), jn(x.out_t), jn(x.yaw), x.dock]))
                    .collect::<Vec<_>>()
            });
            check(&json!(got), &c[2], "visitors");
        }
        for c in arr(&run["inns"]) {
            let town = fix.town(n(&c[0]));
            let got = inn_guests_of(&town, n(&c[1]), fix, &mut book).map(|v| {
                v.iter().map(|x| json!([x.res.id, x.trip.id, jn(x.in_t), jn(x.out_t), jn(x.yaw)])).collect::<Vec<_>>()
            });
            check(&json!(got), &c[2], &format!("inn guests {} {}", c[0], c[1]));
        }
        for c in arr(&run["parties"]) {
            let (px, py, m) = (n(&c[0]), n(&c[1]), n(&c[2]));
            let (p, pending) = parties_near(px, py, m, fix, &mut book, 6.0);
            assert_eq!(pending, c[3].as_bool().unwrap());
            check(
                &json!(p.iter().map(|x| json!([x.trip.id, at_out(&x.at)])).collect::<Vec<_>>()),
                &c[4],
                "parties near",
            );
            let (r, pending) = remains_near(px, py, m, fix, &mut book, 8.0);
            assert_eq!(pending, c[5].as_bool().unwrap());
            let r: Vec<Value> =
                r.iter().map(|x| json!([x.key, x.res.id, jn(x.x), jn(x.z), jn(x.yaw), x.trip.id])).collect();
            check(&json!(r), &c[6], "remains near");
        }
        for c in arr(&run["deep"]) {
            let d = fix.dungeon(n(&c[0]));
            let m = n(&c[1]);
            let (dv, p1) = divers_at(&d, m, fix, &mut book);
            let (fi, p2) = fallen_in(&d, m, fix, &mut book);
            let (di, p3) = dives_in(&d, m - 3000.0, m + 3000.0, fix, &mut book);
            let got = json!([
                c[0],
                c[1],
                p1,
                dv.iter()
                    .map(|x| json!([x.trip.id, x.members.iter().map(|y| y.id.clone()).collect::<Vec<_>>()]))
                    .collect::<Vec<_>>(),
                p2,
                fi.iter().map(|x| json!([x.key, x.res.id, jn(x.t), x.trip.id])).collect::<Vec<_>>(),
                p3,
                ids(&di),
            ]);
            check(&got, c, "the deep");
        }
        for c in arr(&run["setsOut"]) {
            let town = fix.town(n(&c[0]));
            let res = fix.resident(st(&c[1]));
            check(&json!(sets_out(&res, &town, n(&c[2]), fix, &mut book)), &c[3], "setsOut");
        }
        for c in arr(&run["voyage"]) {
            let res = fix.resident(st(&c[0]));
            let town = fix.town(f64::from(res.town));
            let got = match voyage_over(&res, &town, n(&c[1]), fix, &mut book) {
                None => json!("wait"),
                Some(t) => json!(t.map(|t| t.id.clone())),
            };
            check(&got, &c[2], "voyageOver");
        }
    }
    Ran { all }
}

#[test]
fn trips_match_the_js() {
    let fix = Fix::load();
    let cases = must("cases.json");
    let ran = replay_runs(&fix, &cases);
    // a way still asked, and a town past the Bay still being laid
    for c in arr(&cases["pendingCases"]) {
        let town = fix.town(n(&c[0]));
        if c[1].is_null() {
            fix.waiting.set(Some(town.map_id));
            let got = town_trips(&town, 105.0 * 1440.0, &fix, &mut RoadBook::new(3.25));
            check(&got.as_ref().map_or(Value::Null, |g| ids(g)), &c[2], "a waiting town's trips");
            let v = visitors_of(&town, 105.0, &fix, &mut RoadBook::new(3.25));
            check(&json!(v.map(|v| v.len())), &c[3], "a waiting town's visitors");
            fix.waiting.set(None);
        } else {
            fix.pending.set(Some((n(&c[1][0]), n(&c[1][1]))));
            let got = town_trips(&town, 105.0 * 1440.0, &fix, &mut RoadBook::new(3.25));
            check(&got.as_ref().map_or(Value::Null, |g| ids(g)), &c[2], "a pending way's trips");
            fix.pending.set(None);
        }
    }
    let mut robbed = Vec::new();
    for c in arr(&cases["trips"]) {
        let key = st(&c["key"]);
        let (_, _, t) = ran.all.iter().find(|(k, _, _)| k == key).unwrap_or_else(|| panic!("trip {key} not made"));
        check(&trip_out(t), &c["trip"], &format!("trip {key}"));
        if t.enc.as_ref().is_some_and(|e| e.kind == "robbed") {
            robbed.push(t.id.clone());
        }
        let mins: Vec<f64> = arr(&c["at"]).iter().map(|a| n(&a[0])).collect();
        for a in arr(&c["at"]) {
            check(&at_out(&party_at(t, n(&a[0]))), &a[1], &format!("partyAt {key} {}", a[0]));
        }
        let span = t.back_t1 - t.out_t0;
        let part = |a: usize, b: usize| &mins[a.min(mins.len())..b.min(mins.len())];
        if let Some(d) = c.get("door") {
            let counter = counter_of(t).map_or(
                Value::Null,
                |c| json!({"buildingType": c.building_type, "quality": c.quality, "name": c.name, "purse": c.purse}),
            );
            check(&counter, &d["counter"], "counter");
            check(
                &json!(part(4, 10).iter().map(|m| keeps_counter(t, &t.leader, *m)).collect::<Vec<_>>()),
                &d["keeps"],
                "keeps",
            );
            check(&json!(part(4, 8).iter().map(|m| report_at(t, *m)).collect::<Vec<_>>()), &d["reportAt"], "reportAt");
            let down = |r: &Resident| text_seed(&r.id).is_multiple_of(2);
            check(&json!(part(4, 8).iter().map(|m| yields(t, *m, &down)).collect::<Vec<_>>()), &d["yields"], "yields");
            let offers: Vec<bool> = [t.out_t0 - 2000.0, t.out_t0 - 100.0, t.out_t1 - 1.0, t.out_t1]
                .iter()
                .map(|m| escort_offer(t, *m))
                .collect();
            check(&json!(offers), &d["offer"], "offer");
            let pays: Vec<Value> =
                [(3.0, 0.0, f64::NEG_INFINITY), (7.9, 2.0, t.out_t0 + span / 4.0), (1.0, 1.0, t.out_t0 - 5.0)]
                    .iter()
                    .map(|(lv, f, from)| jn(escort_pay(t, *lv, *f, *from)))
                    .collect();
            check(&json!(pays), &d["pay"], "pay");
            if let Some(near) = d.get("near") {
                let m = t.out_t0 + span / 3.0;
                let p = party_at(t, m);
                let here = match (p.x, p.z) {
                    (Some(x), Some(z)) => (x + 2000.0, z - 1000.0),
                    _ => (0.0, 0.0),
                };
                assert_eq!(escort_near(t, Some(here), m - 200.0, m + 120.0), n(&near[2]), "escortNear {key}");
            }
        }
        let Some(w) = c.get("wag") else { continue };
        let team = team_of(t);
        check(&json!({"wagons": team.wagons, "packs": team.packs}), &w["team"], "team");
        check(&json!(part(0, 6).iter().map(|m| cargo_of(t, *m)).collect::<Vec<_>>()), &w["cargo"], "cargo");
        assert_eq!(camp_turn(t), n(&w["turn"]));
        let spans = [file_span(t, t.party.len() as f64, HITCH_N, WALK_GAP_N), file_span(t, 2.0, 150.0, 60.0)];
        check(
            &json!(spans.iter().map(|s| json!({"ahead": s.0, "behind": s.1})).collect::<Vec<_>>()),
            &w["span"],
            "span",
        );
        if let Some(train) = w.get("train") {
            let m = n(&train[0]);
            let p = party_at(t, m);
            let members = members_at(t, m);
            let tr = train_of(t, &p, &members, m, n(&train[1]), n(&train[2]));
            let people: Vec<Value> =
                tr.people.iter().map(|x| json!([x.res.id, jn(x.x), jn(x.z), jn(x.yaw), x.moving])).collect();
            check(&json!(people), &train[3], &format!("train people {key}"));
            check(&json!(tr.horses.iter().map(horse).collect::<Vec<_>>()), &train[4], "train horses");
            check(&json!(tr.wagons.iter().map(wagon).collect::<Vec<_>>()), &train[5], "train wagons");
            let camp = &w["camp"];
            let slots = camp[2].as_object().map(|s| CampSlots { k0: n(&s["k0"]), n: n(&s["n"]), turn: n(&s["turn"]) });
            let (horses, wagons) = camp_team(t, n(&camp[0]), n(&camp[1]), 180.0, m, slots);
            check(
                &json!({"horses": horses.iter().map(horse).collect::<Vec<_>>(), "wagons": wagons.iter().map(wagon).collect::<Vec<_>>()}),
                &camp[3],
                "camp",
            );
            let ws: Vec<(f64, f64, f64)> = tr.wagons.iter().chain(&wagons).map(|w| (w.x, w.z, w.yaw)).collect();
            let hs: Vec<(f64, f64, f64)> = tr.horses.iter().chain(&horses).map(|w| (w.x, w.z, w.yaw)).collect();
            for c in arr(&w["clear"]) {
                let (x, z) = clear_of_team(n(&c[0]), n(&c[1]), &ws, &hs, CART_FOOT_N);
                check(&json!({"x": x, "z": z}), &c[2], "clear of team");
            }
        }
        for c in arr(&w["wheel"]) {
            assert_eq!(wheel_angle_at(n(&c[0]), n(&c[1])), n(&c[2]));
        }
    }
    check(&json!(robbed), &cases["robbed"], "robbed");
    outlaws_match(&fix, &cases, &ran);
    deep_matches(&cases, &ran);
}

fn horse(h: &HorsePlace) -> Value {
    json!({"key": h.key, "x": jn(h.x), "z": jn(h.z), "yaw": jn(h.yaw), "moving": h.moving})
}

fn wagon(w: &WagonPlace) -> Value {
    json!({"key": w.key, "x": jn(w.x), "z": jn(w.z), "yaw": jn(w.yaw), "moving": w.moving, "tier": w.tier, "s": jn(w.s), "hitched": w.hitched})
}

fn hideout_json(h: &Hideout) -> Value {
    json!({"key": h.key, "area": h.area, "i": h.i, "px": h.px, "py": h.py, "x": h.x, "z": h.z, "a": h.a, "b": h.b, "patrolled": h.patrolled, "top": h.top})
}

fn outlaws_match(fix: &Fix, cases: &Value, ran: &Ran) {
    let o = &cases["outlaws"];
    for c in arr(&o["counts"]) {
        assert_eq!(band_count(n(&c[0])), n(&c[1]));
    }
    for a in arr(&o["areas"]) {
        let area = n(&a[0]);
        let hs = fix.hideouts_for(area);
        let rows = arr(&a[1]);
        assert_eq!(hs.len(), rows.len(), "hideouts of {area}");
        for (h, row) in hs.iter().zip(rows) {
            check(&hideout_json(h), &row["h"], "hideout");
            let eras: Vec<Value> = [0.0, 1.0, 2.0, 3.0, 7.0].iter().map(|e| jo(rout_of_era(h, *e))).collect();
            check(&json!(eras), &row["eras"], "eras");
            for g in arr(&row["gens"]) {
                let m = n(&g[0]);
                let gen = gen_at(h, m);
                check(&json!({"gen": gen.gen, "formedT": jn(gen.formed_t), "vacant": gen.vacant}), &g[1], "genAt");
                let band = outlaw_band_at(h, m, Some(&fix.routs), fix).map_or(Value::Null, |b| {
                    let people: Vec<Value> = b
                        .people
                        .iter()
                        .map(|p| json!({"id": p.id, "name": p.name, "cls": p.cls, "level": p.level, "gender": p.gender, "sex": p.sex}))
                        .collect();
                    json!({"key": b.key, "gen": b.gen, "heir": b.heir, "formedT": jn(b.formed_t), "name": b.name, "level": b.level, "people": people})
                });
                check(&band, &g[2], &format!("band at {} {m}", h.key));
            }
        }
    }
    for c in arr(&o["names"]) {
        assert_eq!(outlaw_band_name(st(&c[0]), st(&c[1])), st(&c[2]));
    }
    let any = ran.all.first().expect("a trip").2.clone();
    for c in arr(&o["holdups"]) {
        let mut fake = (*any).clone();
        fake.id = st(&c[1]).into();
        let hs = fix.hideouts_for(n(&c[0]));
        let got = band_trouble(&fake, n(&c[2]), n(&c[3]), n(&c[4]), &hs, Some(&fix.routs), n(&c[5]) as usize, fix)
            .map_or(Value::Null, |b| json!([b.band.key, b.foes, b.level]));
        check(&got, &c[6], "hold-up");
    }
    let all: Vec<Rc<Trip>> = ran.all.iter().map(|(_, _, t)| t.clone()).collect();
    for c in arr(&o["takes"]) {
        let band = Band {
            key: st(&c[0]).into(),
            hideout: fix.hideouts_for(17.0).first().cloned().expect("a hideout"),
            gen: 0.0,
            heir: 0.0,
            formed_t: c[1].as_f64().unwrap_or(f64::NEG_INFINITY), // JSON writes -Infinity as null
            name: String::new(),
            level: 0.0,
            people: Vec::new(),
        };
        let tk = take_of(&band, &all, n(&c[2]));
        check(&json!([c[0], c[1], c[2], ids(&tk.robbed), tk.gold, tk.goods]), c, "take");
    }
}

fn stop_json(s: &Stop) -> Value {
    json!({"key": s.key, "kind": s.kind, "x": jn(s.x), "y": jn(s.y), "z": jn(s.z), "block": s.block, "loadID": jn(s.load_id)})
}

fn deep_point(p: &DeepPoint) -> Value {
    let mut v = json!({"x": jn(p.x), "z": jn(p.z)});
    if let Some(y) = p.y {
        v["y"] = jn(y);
    }
    v
}

fn route_json(r: &Route) -> Value {
    json!({
        "legs": r.legs.iter().map(|l| json!({"stop": stop_json(&l.stop), "tIn": jn(l.t_in), "tOut": jn(l.t_out), "fight": l.fight})).collect::<Vec<_>>(),
        "entry": {"x": jn(r.entry.x), "z": jn(r.entry.z)},
        "out": {"t0": jn(r.out_t0), "t1": jn(r.out_t1), "path": r.path.iter().map(deep_point).collect::<Vec<_>>()},
        "t0": jn(r.t0),
    })
}

fn deep_matches(cases: &Value, ran: &Ran) {
    for c in arr(&cases["deep"]) {
        let blocks: Vec<DeepBlock> = arr(&c["blocks"])
            .iter()
            .map(|b| DeepBlock {
                origin_x: n(&b["originX"]),
                origin_z: n(&b["originZ"]),
                is_starting_block: b["isStartingBlock"].as_bool().unwrap_or(false),
                markers: arr(&b["layout"]["markers"])
                    .iter()
                    .map(|m| Marker {
                        archive: n(&m["archive"]),
                        record: n(&m["record"]),
                        position: n(&m["position"]),
                        x: n(&m["x"]),
                        y: n(&m["y"]),
                        z: n(&m["z"]),
                        load_id: on(m.get("loadID")),
                    })
                    .collect(),
            })
            .collect();
        let entry = c["entry"].as_object().map(|e| (n(&e["x"]), n(&e["z"])));
        let stops = stops_of(&blocks, 2048.0, entry);
        check(&json!(stops.iter().map(stop_json).collect::<Vec<_>>()), &c["stops"], "stops");
        check(&json!(stops.iter().map(stop_dwell_of).collect::<Vec<_>>()), &c["dwell"], "dwell");
        assert_eq!(fight_beat(&format!("beat{}", 0)), fight_beat("beat0"));
        let Some(key) = c["tripKey"].as_str() else { continue };
        let (_, _, trip) = ran.all.iter().find(|(k, _, _)| k == key).expect("the dive");
        let ent = DeepPoint { x: n(&c["ent"]["x"]), z: n(&c["ent"]["z"]), y: on(c["ent"].get("y")) };
        let route = route_of(&stops, ent, trip);
        check(&route.as_ref().map_or(Value::Null, route_json), &c["route"], "route");
        check(&jo(deep_fight_of(trip)), &c["fight"], "deep fight");
        for s in arr(&c["samples"]) {
            let m = n(&s[0]);
            let at = stop_at(route.as_ref(), m).map_or(Value::Null, |a| match a {
                StopAt::At { stop, fighting, resting } => {
                    let mut v = json!({"at": stop.as_ref().map_or(Value::Null, stop_json), "fighting": fighting});
                    if resting {
                        v["resting"] = json!(true);
                    }
                    v
                }
                StopAt::Between { from, from_stop, to, f } => {
                    let a = from_stop.as_ref().map_or_else(|| json!({"x": jn(from.x), "z": jn(from.z)}), stop_json);
                    json!({"between": [a, stop_json(&to)], "f": jn(f)})
                }
                StopAt::Out(p) => json!({"out": deep_point(&p)}),
            });
            check(&at, &s[1], "stopAt");
            let p = point_at(route.as_ref(), m).map_or(Value::Null, |p| {
                let mut v = json!({"x": jn(p.x), "z": jn(p.z)});
                if let Some(y) = p.y {
                    v["y"] = jn(y);
                }
                v
            });
            check(&p, &s[2], "pointAt");
            check(&json!(stop_of_minute(route.as_ref(), m).map(|s| s.key)), &s[3], "stopOfMinute");
        }
        if let Some(cl) = c["cleared"].as_array() {
            let got = cleared_of(&[route.clone(), None], n(&cl[0]));
            check(&json!(got), &cl[1], "cleared");
        }
    }
}

#[test]
fn troubles_match_the_js() {
    let fix = Fix::load();
    let cases = must("cases.json");
    let mut book = RoadBook::new(3.25);
    for c in arr(&cases["troubles"]) {
        let res = fix.resident(st(&c[0]));
        let town = fix.town(f64::from(res.town));
        let own = own_trip(&res, &town, n(&c[1]), &fix, &mut book);
        let Some(Some(own)) = own else {
            check(&json!(own.map(|_| ()).map_or(json!("wait"), |_| Value::Null)), &c[2], "no own trip");
            continue;
        };
        check(&trip_out(&own), &c[2], "own trip");
        let roster = TripWorld::roster_of(&fix, &town);
        let mut party = own.clone();
        party.party = std::iter::once(own.leader.clone())
            .chain(roster.list.iter().filter(|r| r.slot % 5.0 == res.slot % 5.0 && r.slot != res.slot).cloned())
            .collect();
        check(&json!(party.party.iter().map(|p| p.id.clone()).collect::<Vec<_>>()), &c[3], "party");
        let e0 = trouble_of(&party, &Tw { fix: &fix, cover: false });
        let e1 = trouble_of(&party, &Tw { fix: &fix, cover: true });
        check(&e0.as_ref().map_or(Value::Null, enc_out), &c[4], &format!("trouble {}", own.id));
        check(&e1.as_ref().map_or(Value::Null, enc_out), &c[5], "trouble covered");
        check(&trip_out(&troubled_trip(&party, e0)), &c[6], "troubled trip");
        let hand = |m: &Resident| match text_seed(&m.id) % 4 {
            0 => Some(party.out_t0 + 500.0),
            1 => Some(party.back_t1 + 10.0),
            _ => None,
        };
        let hands = hands_on(&party, &hand);
        let fallen = if hands.fallen.is_empty() && party.fallen.is_empty() {
            Value::Null
        } else {
            json!(hands.fallen.iter().map(|f| json!([f.res.id, f.t, f.hand])).collect::<Vec<_>>())
        };
        check(&fallen, &c[7], "hands");
        check(
            &json!(members_at(&hands, party.out_t0 + 600.0).iter().map(|m| m.id.clone()).collect::<Vec<_>>()),
            &c[8],
            "members",
        );
    }
}

#[test]
fn the_word_carried_matches_the_js() {
    let cases = must("cases.json");
    fn visit(v: &Value) -> Visit {
        Visit {
            from: v["from"].as_object().map(|f| FromTown {
                map_id: on(f.get("mapId")),
                name: f.get("name").and_then(Value::as_str).map(String::from),
            }),
            in_t: n(&v["inT"]),
            out_t0: n(&v["outT0"]),
            courier: v["courier"].as_bool().unwrap_or(false),
            news: v.get("news").and_then(Value::as_array).cloned().unwrap_or_default(),
            relay: v.get("relay").and_then(Value::as_array).map(|r| r.iter().map(visit).collect()).unwrap_or_default(),
        }
    }
    let deeds_at = |from: Option<&FromTown>, minute: f64| -> Vec<Value> {
        let id = from.and_then(|f| f.map_id).unwrap_or(0.0);
        if id % 3.0 == 0.0 {
            return Vec::new();
        }
        let kinds = ["home", "routed", "held", "slain", "won"];
        vec![
            json!({"kind": kinds[(id % 5.0) as usize], "who": format!("Deed{id}"), "t": minute - 100.0 * (id % 4.0), "seen": id % 2.0 == 0.0, "helped": id % 7.0 == 0.0, "place": "x"}),
        ]
    };
    for c in arr(&cases["carried"]) {
        let visits: Vec<Visit> = arr(&c["visits"]).iter().map(visit).collect();
        let own = arr(&c["own"]).clone();
        let got = carried_news(&visits, n(&c["t"]), &own, &deeds_at, on(c.get("here")));
        check(&json!(got), &c["got"], "carried");
        let all: Vec<Value> = own.iter().chain(&got).cloned().collect();
        let (regard, deeds) = repute_of(&all);
        check(&json!({"regard": regard, "deeds": deeds}), &c["repute"], "repute");
        check(&json!(all.iter().map(repute_kind).collect::<Vec<_>>()), &c["kinds"], "repute kinds");
        check(&json!(all.iter().map(carried_key).collect::<Vec<_>>()), &c["keys"], "keys");
        let seed = n(&c["heard"][0]);
        check(&json!(heard_of(&deeds, seed)), &c["heard"][1], "heard");
        check(&json!([regard_with_repute(true, 12.0, 3.0), regard_with_repute(false, 12.0, 3.0)]), &c["with"], "with");
    }
}

#[test]
fn the_record_matches_the_js() {
    let cases = must("cases.json");
    for c in arr(&cases["relations"]) {
        let json = c["json"].as_str().map_or_else(|| c["json"].to_string(), String::from);
        let mut rel = RelationsFull::from_record_json(&json);
        for op in arr(&c["ops"]) {
            let what = format!("{op}");
            match st(&op[0]) {
                "note" => assert_eq!(rel.note(st(&op[1]), st(&op[2]), n(&op[3]), on(op.get(4))), n(&op[5]), "{what}"),
                "turn" => {
                    let at = op[3].as_object().map(|a| TurnAt {
                        t: n(&a["t"]),
                        seen: a["seen"].as_bool().unwrap_or(false),
                        who: a.get("who").and_then(Value::as_str).map(String::from),
                    });
                    assert_eq!(rel.turn(st(&op[1]), st(&op[2]), at.as_ref()), op[4].as_bool().unwrap(), "{what}");
                }
                "setWares" => rel.set_wares(st(&op[1]), arr(&op[2]), n(&op[3]), on(op.get(4))),
                "report" => {
                    let r = Report {
                        crime: n(&op[1]),
                        region: n(&op[2]),
                        at: n(&op[3]),
                        who: st(&op[4]).into(),
                        witnesses: arr(&op[5]).iter().map(|w| st(w).to_string()).collect(),
                        trip: op[6].as_str().map(String::from),
                    };
                    let void = |r: &Report| r.witnesses.is_empty();
                    let is_void: Option<&dyn Fn(&Report) -> bool> =
                        if op[7].as_bool().unwrap() { Some(&void) } else { None };
                    assert_eq!(rel.report(r, is_void), op[8].as_bool().unwrap(), "{what}");
                }
                "dropReport" => {
                    if let Some(r) = rel.reports().get(n(&op[1]) as usize).cloned() {
                        rel.drop_report(&r);
                    }
                }
                "setEscort" => rel.set_escort(op[1].as_object().map(|e| Escort {
                    trip: st(&e["trip"]).into(),
                    t: n(&e["t"]),
                    pay: n(&e["pay"]),
                    fights: n(&e["fights"]),
                    leader: st(&e["leader"]).into(),
                    to: n(&e["to"]),
                    near: on(e.get("near")),
                })),
                "inherit" => assert_eq!(rel.inherit(st(&op[1]), n(&op[2]), n(&op[3])), n(&op[4]), "{what}"),
                "seen" => rel.seen(st(&op[1]), n(&op[2])),
                "read" => {
                    let (id, day) = (st(&op[1]), n(&op[2]));
                    let r = &op[3];
                    assert_eq!(rel.regard(id, day), n(&r[0]), "{what}");
                    assert_eq!(rel.standing(id, day), st(&r[1]));
                    assert_eq!(rel.known(id), r[2].as_bool().unwrap());
                }
                "since" => {
                    assert_eq!(rel.turns_version(), n(&op[2]), "{what}");
                    let got = rel
                        .turns_since(n(&op[1]))
                        .map(|s| s.iter().map(|r| json!([r.v, r.kind, r.key])).collect::<Vec<_>>());
                    check(&json!(got), &op[3], &what);
                }
                "wares" => {
                    let got = rel.wares(st(&op[1])).map(|w| {
                        json!([w.gone, w.left.iter().map(|(p, c)| json!([p, c])).collect::<Vec<_>>(), w.coin, w.robbed])
                    });
                    check(&json!(got), &op[2], &what);
                }
                "snapshot" => {
                    check(&rel.snapshot(), &op[1], &format!("snapshot of {json}"));
                    assert_eq!(rel.size() as f64, n(&op[2]));
                    assert_eq!(rel.reports().len() as f64, n(&op[3]));
                    let e = rel.escort().map_or(Value::Null, |e| {
                        json!({"trip": e.trip, "t": e.t, "pay": e.pay, "fights": e.fights, "leader": e.leader, "to": e.to, "near": e.near})
                    });
                    check(&e, &op[4], "escort");
                }
                o => panic!("op {o}"),
            }
        }
    }
}

#[test]
fn the_clock_matches_the_js() {
    let cases = must("cases.json");
    for c in arr(&cases["clocks"]) {
        let json = c["json"].as_str().map_or_else(|| c["json"].to_string(), String::from);
        let own = Rc::new(Cell::new(n(&c["own0"])));
        let o2 = own.clone();
        let sky = n(&c["sky"]);
        let mut rel =
            CharacterRelations::new(&json, Box::new(move || o2.get()), c["online"].as_bool().unwrap(), &|| sky);
        for op in arr(&c["ops"]) {
            let what = format!("{op} of {json}");
            match st(&op[0]) {
                "start" => {
                    check(&rel.snapshot(), &op[1], &what);
                    assert_eq!(rel.today(), n(&op[2]));
                    assert_eq!(rel.today(), regard_day_of(own.get()));
                }
                "note" => assert_eq!(rel.note(st(&op[1]), st(&op[2]), on(op.get(3))), n(&op[4]), "{what}"),
                "inherit" => assert_eq!(rel.inherit(st(&op[1]), n(&op[2])), n(&op[3]), "{what}"),
                "advance" => own.set(n(&op[1])),
                "seen" => rel.seen(st(&op[1])),
                "read" => {
                    assert_eq!(rel.regard(st(&op[1])), n(&op[2]), "{what}");
                    assert_eq!(rel.standing(st(&op[1])), st(&op[3]));
                    assert_eq!(rel.today(), n(&op[4]));
                }
                "friends" => check(&json!(rel.friends_made()), &op[1], &what),
                "snapshot" => check(&rel.snapshot(), &op[1], &what),
                o => panic!("op {o}"),
            }
        }
    }
}
