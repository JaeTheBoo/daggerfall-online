//! The living town against the JS: every frame of conformance/fixtures/society_living, replayed over the same towns
//! and the same hooks. Run `node conformance/society_living.fixture.mjs` in client-rs first (the fixtures are written
//! by the JS, not kept in git).

use dfo_sheet::js::number_to_string;
use dfo_society::lw_carried::{FromTown, Visit};
use dfo_society::lw_census::*;
use dfo_society::lw_keepsake::{CarriedItem, LivingKeepsake};
use dfo_society::lw_lives::place_key_of;
use dfo_society::lw_living_talk::TownCtx;
use dfo_society::lw_living_town::*;
use dfo_society::lw_patrons::Told;
use dfo_society::lw_places::Door;
use dfo_society::lw_relations_full::{RelationsFull, TurnAt};
use dfo_society::lw_seed::text_seed;
use dfo_society::lw_town_paths::NavGrid;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

fn must(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_living").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|_| {
        panic!("{name} missing: run `node conformance/society_living.fixture.mjs` in client-rs first")
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

fn n(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        Value::String(s) if s == "-Infinity" => f64::NEG_INFINITY,
        v => v.as_f64().unwrap_or_else(|| panic!("not a number: {v}")),
    }
}

fn on(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(n(v))
    }
}

fn st(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("not a string: {v}"))
}

fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("not a list: {v}"))
}

/// Two JSON values equal as the JS sees them: numbers by value (0 and -0 alike), objects by keys.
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

fn jn(x: f64) -> Value {
    if x.is_finite() {
        json!(x)
    } else {
        Value::Null
    }
}

// ─── THE WORLD THE CENSUS ASKS ────────────────────────────────────────────────────────────────────────────────────────

struct World {
    area_race: HashMap<String, Option<String>>,
    theatre: HashMap<String, f64>,
    bank: HashMap<String, i32>,
    biome: HashMap<String, Option<String>>,
    names: HashMap<String, String>,
}

fn key(x: f64) -> String {
    number_to_string(x)
}

impl CensusWorld for World {
    fn area_race(&self, area: f64) -> Option<String> {
        self.area_race.get(&key(area)).unwrap_or_else(|| panic!("areaRace({area}) not asked")).clone()
    }
    fn theatre_of_area(&self, area: f64) -> f64 {
        *self.theatre.get(&key(area)).unwrap_or_else(|| panic!("theatreOfArea({area}) not asked"))
    }
    fn biome_key_at(&self, px: f64, py: f64) -> Option<String> {
        self.biome.get(&format!("{},{}", key(px), key(py))).unwrap_or_else(|| panic!("biome({px},{py})")).clone()
    }
    fn name_bank_of_area(&self, area: f64) -> i32 {
        *self.bank.get(&key(area)).unwrap_or_else(|| panic!("nameBankOfArea({area}) not asked"))
    }
    fn person_name(&self, srand: u32, bank: i32, gender: i32, race: &str, region: f64, home: Option<&str>) -> String {
        let k = format!("{srand}|{bank}|{gender}|{race}|{}|{}", key(region), home.unwrap_or(""));
        self.names.get(&k).unwrap_or_else(|| panic!("name {k} not asked")).clone()
    }
    fn full_name(&self, srand: u32, bank: i32, gender: i32) -> String {
        panic!("fullName {srand}|{bank}|{gender} not asked")
    }
}

fn world() -> World {
    let w = must("world.json");
    let map = |k: &str| w[k].as_object().unwrap().clone();
    World {
        area_race: map("areaRace").into_iter().map(|(k, v)| (k, v.as_str().map(String::from))).collect(),
        theatre: map("theatre").into_iter().map(|(k, v)| (k, n(&v))).collect(),
        bank: map("bank").into_iter().map(|(k, v)| (k, n(&v) as i32)).collect(),
        biome: map("biome").into_iter().map(|(k, v)| (k, v.as_str().map(String::from))).collect(),
        names: map("names").into_iter().map(|(k, v)| (k, st(&v).to_string())).collect(),
    }
}

fn town_of_row(t: &Value) -> LwTown {
    LwTown {
        map_id: n(&t["mapId"]),
        name: t["name"].as_str().map(String::from),
        px: on(&t["px"]),
        py: on(&t["py"]),
        kind: on(&t["type"]),
        region: on(&t["region"]),
        area: on(&t["area"]),
        people: on(&t["people"]),
        blocks: n(&t["blocks"]),
        port: t["port"].as_bool().unwrap(),
    }
}

fn res_of_row(v: &Value) -> Resident {
    let a = arr(v);
    Resident {
        id: st(&a[0]).into(),
        town: n(&a[1]) as u32,
        slot: n(&a[2]),
        roll: st(&a[3]).chars().next().unwrap(),
        name: st(&a[4]).into(),
        gender: n(&a[5]) as i32,
        sex: if st(&a[6]) == "female" { "female" } else { "male" },
        race: st(&a[7]).into(),
        variant: n(&a[8]),
        archive: n(&a[9]) as i32,
        face: n(&a[10]),
        guard: a[11].as_bool().unwrap(),
        job: st(&a[12]).into(),
        home: on(&a[13]),
        work: on(&a[14]),
        temper: n(&a[15]) as u8,
        social: n(&a[16]),
        pious: n(&a[17]),
        drink: n(&a[18]),
        cls: on(&a[19]).map(|c| c as i32),
        level: n(&a[20]),
        faction: n(&a[21]),
        civvies: on(&a[22]).map(|c| c as i32),
    }
}

// ─── THE GRID ─────────────────────────────────────────────────────────────────────────────────────────────────────────

struct Grid {
    width: usize,
    height: usize,
    bytes: Vec<u8>,
}

impl NavGrid for Grid {
    fn width(&self) -> usize {
        self.width
    }
    fn height(&self) -> usize {
        self.height
    }
    fn weight_at(&self, gx: i64, gy: i64) -> f64 {
        if gx < 0 || gy < 0 || gx as usize >= self.width || gy as usize >= self.height {
            return f64::NAN;
        }
        f64::from(self.bytes[gy as usize * self.width + gx as usize] >> 4)
    }
    fn grid(&self) -> Option<&[u8]> {
        Some(&self.bytes)
    }
}

// ─── THE HOOKS ────────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Default)]
struct Live {
    clock: f64,
    rate: f64,
    player: [f64; 3],
    dangers: Option<Vec<[f64; 2]>>,
    patrons: Option<PatronsWord>,
}

struct Host {
    live: Rc<RefCell<Live>>,
    rel: RelationsFull,
    has_roads: bool,
    roads: HashMap<i64, RoadsWord>,
    asked: HashSet<i64>,
    crews: Vec<CrewHand>,
    harbour: bool,
    extra: Option<Rc<Vec<Res>>>,
    households: HashMap<String, String>,
    keepsakes: Vec<CarriedItem>,
    family: Vec<Value>,
    carried: Vec<Visit>,
    dead: HashMap<String, f64>,
}

impl LivingHost for Host {
    fn clock(&self) -> f64 {
        self.live.borrow().clock
    }
    fn rate(&self) -> f64 {
        self.live.borrow().rate
    }
    fn ground_y(&self, x: f64, z: f64) -> f64 {
        0.01 * x - 0.02 * z
    }
    fn relations(&self) -> Option<&RelationsFull> {
        Some(&self.rel)
    }
    fn relations_mut(&mut self) -> Option<&mut RelationsFull> {
        Some(&mut self.rel)
    }
    fn player_name(&self) -> Option<String> {
        Some("Ada Lark".into())
    }
    fn weather(&self) -> Option<String> {
        Some("rain".into())
    }
    fn carried_of(&self, _day: f64) -> Option<Vec<Visit>> {
        Some(self.carried.clone())
    }
    fn has_trips(&self) -> bool {
        self.has_roads
    }
    fn trips_of(&mut self, day: f64) -> Option<RoadsWord> {
        let k = day as i64;
        if self.asked.insert(k) {
            return None;
        }
        Some(self.roads.get(&k).unwrap_or_else(|| panic!("the JS never asked the roads of day {day}")).clone())
    }
    fn arm_of(&self, _res: &Resident, cls: i32) -> Option<ArmLook> {
        Some(ArmLook { mobile_type: cls, archive: 500 + cls % 7 })
    }
    fn flat_of(&self, archive: i32, record: i32) -> Option<FlatLook> {
        Some(FlatLook { archive, record, frame_count: 4.0 })
    }
    fn ashore(&self, res: &Resident) -> Option<&'static str> {
        (res.job == "sailor").then(|| ["home", "sea", "abroad"][(text_seed(&res.id) % 3) as usize])
    }
    fn crews(&self) -> Vec<CrewHand> {
        self.crews.clone()
    }
    fn harbour(&self) -> Option<(f64, f64)> {
        self.harbour.then_some((40.0, 1.0))
    }
    fn holder_of(&self, res: &Resident, day: f64) -> Option<Option<Res>> {
        let k = (f64::from(text_seed(&res.id)) + day) % 29.0;
        Some(if k == 0.0 {
            None
        } else if k == 1.0 {
            Some(Rc::new(Resident {
                id: format!("{}~{}", res.id, number_to_string(day)),
                name: "Newcomer Vane".into(),
                ..res.clone()
            }))
        } else {
            Some(Rc::new(res.clone()))
        })
    }
    fn dead_at(&self, res: &Resident, t: f64) -> bool {
        self.dead.get(&res.id).is_some_and(|d| t >= *d)
    }
    fn slay(&mut self, res: &Resident, t: f64, seen: bool) {
        self.dead.insert(res.id.clone(), t);
        let at = TurnAt { t, seen, who: Some(res.name.clone()) };
        self.rel.turn("slain", &format!("{}@0", place_key_of(&res.id)), Some(&at));
    }
    fn killed(&mut self, res: &Resident, t: f64) {
        self.dead.insert(res.id.clone(), t);
        let at = TurnAt { t, seen: false, who: Some(res.name.clone()) };
        self.rel.turn("killed", &format!("{}@0", place_key_of(&res.id)), Some(&at));
    }
    fn sees(&self, a: [f64; 3], b: [f64; 3]) -> bool {
        ((a[0].floor() as i64 + b[2].floor() as i64) & 3) != 0
    }
    fn legal_standing(&self, region: Option<f64>) -> Option<(f64, bool)> {
        Some((if region == Some(17.0) { 15.0 } else { 5.0 }, false))
    }
    fn keepsakes(&self) -> Vec<CarriedItem> {
        self.keepsakes.clone()
    }
    fn take_keepsake(&mut self, index: usize) {
        if index < self.keepsakes.len() {
            self.keepsakes.remove(index);
        }
    }
    fn extra_people(&self, _day: f64) -> Option<Rc<Vec<Res>>> {
        self.extra.clone()
    }
    fn household_of(&self, res: &Resident) -> Option<String> {
        self.households.get(&res.id).cloned()
    }
    fn family_news(&self, _t: f64) -> Vec<Value> {
        self.family.clone()
    }
    fn has_chapters(&self) -> bool {
        true
    }
    fn chapter_of(&self, f: f64) -> Option<Chapter> {
        let bands = ["failing", "steady", "thriving", "ascendant"];
        Some(Chapter {
            band: Some(bands[(f % 4.0) as usize].into()),
            name: format!("the Guild {}", number_to_string(f)),
            event: (f % 5.0 == 0.0).then(|| "feast".into()),
            shut: f % 7.0 == 0.0,
        })
    }
    fn econ_band_of(&self) -> Option<String> {
        Some("Booming".into())
    }
    fn dangers(&self) -> Option<Vec<[f64; 2]>> {
        self.live.borrow().dangers.clone()
    }
    fn patrons_of(&self) -> Option<PatronsWord> {
        self.live.borrow().patrons.clone()
    }
    fn wants_to_stop(&self, body: &Body) -> bool {
        let p = self.live.borrow().player;
        dfo_society::town_js::hypot(body.pos[0] - p[0], body.pos[2] - p[2]) < 2.0
    }
    fn town_place(&self, map_id: f64) -> DeedTown {
        assert_eq!(map_id, 777.0, "a deed of a town the visits never named");
        DeedTown { map_id, region: Some(18.0), area: None }
    }
}

fn roads_of(log: &Value) -> HashMap<i64, RoadsWord> {
    let mut out = HashMap::new();
    for (day, w) in log.as_object().unwrap() {
        let visitors_res: Vec<Res> = arr(&w["visitors"]).iter().map(|v| Rc::new(res_of_row(&v[0]))).collect();
        let visitors = arr(&w["visitors"])
            .iter()
            .zip(&visitors_res)
            .map(|(v, res)| VisitorWord {
                res: res.clone(),
                in_t: n(&v[1]),
                out_t: n(&v[2]),
                yaw: n(&v[3]),
                dock: v[4].as_bool().unwrap(),
                trip: Some(TripWord { from_name: v[5].as_str().map(String::from), party: visitors_res.clone() }),
            })
            .collect();
        let away = arr(&w["away"])
            .iter()
            .map(|a| {
                let wins = arr(&a[1])
                    .iter()
                    .map(|x| AwayWin {
                        t0: n(&x[0]),
                        t1: n(&x[1]),
                        yaw: n(&x[2]),
                        armed: x[3].as_bool().unwrap(),
                        dock: x[4].as_bool().unwrap(),
                    })
                    .collect();
                (st(&a[0]).to_string(), wins)
            })
            .collect();
        let holders = arr(&w["holders"])
            .iter()
            .map(|h| (st(&h[0]).to_string(), (!h[1].is_null()).then(|| Rc::new(res_of_row(&h[1])))))
            .collect();
        let word = RoadsWord {
            away,
            visitors,
            holders: Some(holders),
            news: Some(arr(&w["news"]).clone()),
            places: Some(arr(&w["places"]).iter().map(|p| st(p).to_string()).collect()),
        };
        out.insert(day.parse::<i64>().unwrap(), word);
    }
    out
}

fn host_of(t: &Value, live: Rc<RefCell<Live>>) -> Host {
    let crews = arr(&t["crews"])
        .iter()
        .map(|c| CrewHand {
            res: Rc::new(res_of_row(&c[0])),
            in_t: n(&c[1]),
            out_t: n(&c[2]),
            berth: Some((st(&c[3]).to_string(), n(&c[4]))),
        })
        .collect();
    let (extra, households) = match t["extra"].as_array() {
        Some(list) => {
            let rs: Vec<Res> = list.iter().map(|e| Rc::new(res_of_row(&e[0]))).collect();
            let hh = list.iter().zip(&rs).map(|(e, r)| (r.id.clone(), st(&e[1]).to_string())).collect();
            (Some(Rc::new(rs)), hh)
        }
        None => (None, HashMap::new()),
    };
    let keepsakes = arr(&t["keepsakes"])
        .iter()
        .map(|k| CarriedItem {
            template_index: n(&k[0]),
            living_keepsake: k[1].as_array().map(|l| LivingKeepsake {
                id: st(&l[0]).into(),
                name: st(&l[1]).into(),
                town: n(&l[2]) as u32,
                home: on(&l[3]),
            }),
        })
        .collect();
    let carried = arr(&t["carried"])
        .iter()
        .map(|v| Visit {
            from: Some(FromTown {
                map_id: on(&v["from"]["mapId"]),
                name: v["from"]["name"].as_str().map(String::from),
            }),
            in_t: n(&v["inT"]),
            out_t0: n(&v["outT0"]),
            courier: v["courier"].as_bool().unwrap(),
            news: arr(&v["news"]).clone(),
            relay: Vec::new(),
        })
        .collect();
    Host {
        live,
        rel: RelationsFull::from_record_json(st(&t["record"])),
        has_roads: t["hasRoads"].as_bool().unwrap(),
        roads: roads_of(&t["roads"]),
        asked: HashSet::new(),
        crews,
        harbour: t["hasHarbour"].as_bool().unwrap(),
        extra,
        households,
        keepsakes,
        family: arr(&t["family"]).clone(),
        carried,
        dead: HashMap::new(),
    }
}

// ─── WHAT IS COMPARED ─────────────────────────────────────────────────────────────────────────────────────────────────

fn body_row(p: &Body) -> Value {
    json!([
        jn(p.pos[0]),
        jn(p.pos[1]),
        jn(p.pos[2]),
        jn(p.yaw),
        p.moving,
        jn(p.pace),
        p.archive,
        p.guard,
        p.cls,
        p.still_look.map(|l| l.archive),
        p.still_look.map(|l| l.record),
        p.still_role,
        p.attending,
        p.talk_seed,
        p.name,
        jn(p.face),
        p.gender
    ])
}

fn row_row(r: &Row, i: usize) -> Value {
    json!([
        i,
        r.res.as_ref().map(|x| x.id.clone()),
        r.active,
        r.visible,
        r.schedule_enable,
        r.schedule_recycle,
        r.arrival,
        r.paused,
        r.halt,
        jn(r.side),
        r.flee.map(|f| json!([[jn(f.at[0]), jn(f.at[1])], jn(f.left), [jn(f.from[0]), jn(f.from[1])]])),
        body_row(&r.body)
    ])
}

fn ctx_row(c: &TownCtx) -> Value {
    json!({
        "town": c.town, "region": c.region, "weather": c.weather, "hour": jn(c.hour), "news": c.news,
        "places": c.places, "player": c.player,
    })
}

fn pv(list: &[f64]) -> [f64; 3] {
    [list[0], list[1], list[2]]
}

#[test]
fn living_tables_match_the_js() {
    let t = must("tables.json");
    assert_eq!(n(&t["recycle"]), POP_RECYCLE_DISTANCE);
    assert_eq!(n(&t["visible"]), POP_VISIBLE_RANGE);
    assert_eq!(n(&t["per16"]), POP_PER_16_BLOCKS);
    assert_eq!(n(&t["speed"]), PERSON_MOVE_SPEED);
    assert_eq!(n(&t["lane"]) as u32, CAPITAL_LANE);
    assert_eq!(n(&t["navCell"]), dfo_society::town_tables::NAV_CELL);
    let divines: Vec<(String, f64)> = arr(&t["divines"]).iter().map(|d| (st(&d[0]).to_string(), n(&d[1]))).collect();
    assert_eq!(divines, DIVINES.iter().map(|(g, f)| (g.to_string(), *f)).collect::<Vec<_>>());
    for c in arr(&t["maxPop"]) {
        assert_eq!(max_population_for(n(&c[0])), n(&c[1]), "maxPopulationFor {c}");
    }
    for c in arr(&t["cap"]) {
        assert_eq!(living_street_cap(n(&c[0])), n(&c[1]), "livingStreetCap {c}");
    }
    for c in arr(&t["allow"]) {
        assert_eq!(pop_allow_change(n(&c[0]), n(&c[1]), n(&c[2])), c[3].as_bool().unwrap(), "popAllowChange {c}");
    }
    for c in arr(&t["capital"]) {
        assert_eq!(is_capital_place_id(n(&c[0])), c[1].as_bool().unwrap(), "isCapitalPlaceId {c}");
    }
    for c in arr(&t["gap"]) {
        let a = (n(&c[0]), n(&c[1]));
        let b = (n(&c[2]), n(&c[3]));
        let p = [n(&c[6]), 0.0, n(&c[7])];
        assert_eq!(walk_gap(a, b, p), n(&c[9]), "walkGap {c}");
        assert_eq!(walk_near(a, b, n(&c[4]), n(&c[5]), n(&c[8]), p), n(&c[10]), "walkNear {c}");
    }
    for c in arr(&t["household"]) {
        let res = Resident {
            id: "x".into(),
            town: 0,
            slot: 0.0,
            roll: 'h',
            name: String::new(),
            gender: 0,
            sex: "male",
            race: String::new(),
            variant: 0.0,
            archive: 0,
            face: 0.0,
            guard: false,
            job: String::new(),
            home: on(&c[1]),
            work: None,
            temper: 0,
            social: 0.0,
            pious: 0.0,
            drink: 0.0,
            cls: None,
            level: 0.0,
            faction: 0.0,
            civvies: None,
        };
        let got = household_key_of(&res, c[0].as_str().map(String::from));
        assert_eq!(got.as_deref(), c[2].as_str(), "householdKeyOf {c}");
    }
}

#[test]
fn living_towns_match_the_js() {
    let w = world();
    let towns = must("towns.json");
    let mut frames_checked = 0;
    for t in arr(&towns) {
        let name = st(&t["name"]);
        let live = Rc::new(RefCell::new(Live::default()));
        let (width, height) = (n(&t["width"]) as usize, n(&t["height"]) as usize);
        let bytes: Vec<u8> = st(&t["walk"]).bytes().map(|b| if b == b'1' { 16 } else { 0 }).collect();
        let doors: Vec<Door> = arr(&t["doors"])
            .iter()
            .map(|d| Door { key: n(&d[0]), x: n(&d[1]), z: n(&d[2]), nx: n(&d[3]), nz: n(&d[4]) })
            .collect();
        let buildings: Vec<LwBuilding> = arr(&t["buildings"])
            .iter()
            .map(|b| LwBuilding { key: n(&b[0]), kind: n(&b[1]), quality: on(&b[2]), faction_id: on(&b[3]) })
            .collect();
        let input = TownInput {
            grid: Box::new(Grid { width, height, bytes }),
            town: town_of_row(&t["town"]),
            buildings,
            doors,
            places: None,
            mpm: 6.5,
            town_name: t["town"]["name"].as_str().map(String::from),
            region_name: t["region"].as_str().map(String::from),
            world: &w,
        };
        let host = host_of(t, live.clone());
        let mut lt = LivingTown::new(input, Box::new(host));
        let ids: Vec<String> = lt.residents.iter().map(|r| r.id.clone()).collect();
        check(&json!(ids), &t["residents"], &format!("{name}: the census"));
        assert_eq!(lt.max_population, n(&t["maxPopulation"]), "{name}: the street's cap");
        assert_eq!(lt.places.quarters.is_some(), t["quarters"].as_bool().unwrap(), "{name}: quarters");
        for (vi, v) in arr(&t["visits"]).iter().enumerate() {
            {
                let mut l = live.borrow_mut();
                l.rate = n(&v["rate"]);
                l.patrons = v["patrons"].as_object().map(|p| PatronsWord {
                    v: n(&p["v"]),
                    told: arr(&p["told"])
                        .iter()
                        .map(|x| Told { door: n(&x["door"]), t: n(&x["t"]), seed: n(&x["seed"]) })
                        .collect(),
                    traders: arr(&p["traders"]).iter().map(n).collect(),
                });
            }
            for (fi, f) in arr(&v["frames"]).iter().enumerate() {
                let what = format!("{name} visit {vi} frame {fi}");
                let player = pv(&arr(&f["player"]).iter().map(n).collect::<Vec<_>>());
                {
                    let mut l = live.borrow_mut();
                    l.clock = n(&f["clock"]);
                    l.player = player;
                    l.dangers = f["dangers"].as_array().map(|d| d.iter().map(|x| [n(&x[0]), n(&x[1])]).collect());
                }
                let step = n(&v["dt"]);
                let seats = lt.update(step, player, n(&f["viewYaw"]));
                check(&json!(seats), &f["seats"], &format!("{what}: seats"));
                let said: Vec<Value> = lt
                    .speech([player[0], 1.6, player[2]], LINE_RANGE)
                    .iter()
                    .map(|s| json!([s.row, s.text, s.kind]))
                    .collect();
                check(&json!(said), &f["said"], &format!("{what}: speech"));
                for e in arr(&f["events"]) {
                    let row = n(&e[1]) as i64;
                    let r = usize::try_from(row).unwrap_or(0);
                    let got = match st(&e[0]) {
                        "talked" => json!(lt.talked(r)),
                        "toned" => json!(lt.toned(r, n(&e[2]))),
                        "caught" => json!(lt.caught(r)),
                        "struck" => json!(lt.struck(r)),
                        "slain" => json!(lt.slain(r)),
                        "killed" => json!(lt.killed(r)),
                        "retire" => json!(lt.retire(r)),
                        "lend" => {
                            let res = lt.pool[r].res.clone().unwrap();
                            assert_eq!(res.id, st(&e[2]), "{what}: lend");
                            lt.lend(&res);
                            Value::Null
                        }
                        "back" => {
                            let res = lt.resident_of(st(&e[2]));
                            if let Some(res) = &res {
                                lt.back(res);
                            }
                            json!(res.map(|r| r.id.clone()))
                        }
                        "peerLend" => {
                            lt.peer_lend(arr(&e[2]).iter().map(|x| st(x).to_string()).collect());
                            Value::Null
                        }
                        "moment" => json!(lt.moment(r)),
                        "card" => match lt.regard_card(r) {
                            Some((regard, standing)) => json!({ "regard": jn(regard), "standing": standing }),
                            None => Value::Null,
                        },
                        "refuses" => json!(lt.refuses(r)),
                        op => panic!("{what}: an event the test does not know: {op}"),
                    };
                    check(&got, &e[3], &format!("{what}: event {e}"));
                }
                let rows: Vec<Value> = lt
                    .pool
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.active || r.res.is_some())
                    .map(|(i, r)| row_row(r, i))
                    .collect();
                // The fixture lists the rows after the frame's events.
                check(&json!(rows), &f["rows"], &format!("{what}: rows"));
                frames_checked += 1;
                live.borrow_mut().clock = n(&f["clock"]) + step * n(&v["rate"]);
            }
            let what = format!("{name} visit {vi}");
            let tm = n(&v["t"]);
            live.borrow_mut().clock = tm;
            let day = lt.day_of(tm);
            assert_eq!(day, n(&v["day"]), "{what}: day");
            let people = lt.people_of(day);
            let ids: Vec<String> = people.iter().map(|r| r.id.clone()).collect();
            check(&json!(ids), &v["people"], &format!("{what}: people"));
            let sample: Vec<Res> =
                people.iter().enumerate().filter(|(k, _)| k % 11 == 0).map(|(_, r)| r.clone()).take(24).collect();
            let mut wheres = Vec::new();
            for r in &sample {
                let wh = lt.where_at(r, tm, false).map(|w| {
                    json!([jn(w.x), jn(w.z), jn(w.yaw), w.moving, w.pending, w.from_door, w.run, w.e.kind, jn(w.e.t0)])
                });
                let e = lt
                    .entry_of(r, tm)
                    .map(|a| json!([a.e.kind, jn(a.e.t0), jn(a.e.t1), a.e.at.map(|g| lt.spot(g).key.clone())]));
                wheres.push(json!([r.id, wh, e]));
            }
            check(&json!(wheres), &v["wheres"], &format!("{what}: where"));
            let keys: Vec<f64> = arr(&v["inside"]).iter().map(|x| n(&x[0])).collect();
            let inside: Vec<Value> = keys
                .iter()
                .map(|k| {
                    let l: Vec<Value> =
                        lt.inside_at(*k, tm).iter().map(|(r, e)| json!([r.id, e.kind, jn(e.t0)])).collect();
                    json!([jn(*k), l])
                })
                .collect();
            check(&json!(inside), &v["inside"], &format!("{what}: insideAt"));
            let lodgers: Vec<Value> = arr(&v["lodgers"])
                .iter()
                .map(|x| {
                    let l: Vec<String> = lt.lodgers_at(n(&x[0]), day).iter().map(|r| r.id.clone()).collect();
                    json!([x[0], l])
                })
                .collect();
            check(&json!(lodgers), &v["lodgers"], &format!("{what}: lodgersAt"));
            check(&ctx_row(&lt.line_ctx(tm)), &v["ctx"], &format!("{what}: lineCtx"));
            check(&json!(lt.chapter_news(tm)), &v["chapters"], &format!("{what}: chapterNews"));
            check(&json!(lt.econ_news(tm)), &v["econ"], &format!("{what}: econNews"));
            check(&json!(lt.deed_news(tm, None)), &v["deeds"], &format!("{what}: deedNews"));
            check(&json!(lt.carried_at(tm)), &v["carried"], &format!("{what}: carriedAt"));
            let (regard, deeds) = lt.repute_at(tm);
            check(&json!([jn(regard), deeds]), &v["repute"], &format!("{what}: reputeAt"));
            let regards: Vec<Value> = sample.iter().take(10).map(|r| json!([r.id, jn(lt.regard_of(r, tm))])).collect();
            check(&json!(regards), &v["regards"], &format!("{what}: regardOf"));
            let kin: Vec<Value> = sample
                .iter()
                .take(8)
                .map(|r| json!([r.id, lt.kin_of(r).iter().map(|x| x.id.clone()).collect::<Vec<_>>()]))
                .collect();
            check(&json!(kin), &v["kin"], &format!("{what}: kinOf"));
            let greetings: Vec<Value> = sample
                .iter()
                .take(12)
                .enumerate()
                .map(|(k, r)| json!([r.id, lt.greeting_for(r, tm + k as f64, k % 2 == 0)]))
                .collect();
            check(&json!(greetings), &v["greetings"], &format!("{what}: greetingFor"));
            let sale: Vec<Value> = arr(&v["sale"])
                .iter()
                .map(|s| json!([s[0], lt.patron_of_sale(n(&s[0]), tm - 2.0 * 1440.0).map(|r| r.id.clone())]))
                .collect();
            check(&json!(sale), &v["sale"], &format!("{what}: patronOfSale"));
            let homes: Vec<Value> =
                arr(&v["homes"]).iter().map(|h| json!([h[0], jn(lt.home_for(st(&h[0])))])).collect();
            check(&json!(homes), &v["homes"], &format!("{what}: homeFor"));
            let res_of: Vec<Value> = arr(&v["resOf"])
                .iter()
                .map(|x| json!([x[0], lt.resident_of(st(&x[0])).map(|r| r.id.clone())]))
                .collect();
            check(&json!(res_of), &v["resOf"], &format!("{what}: residentOf"));
            let p = live.borrow().player;
            let wit: Vec<String> = lt.witnesses(Some([p[0], 0.0, p[2]]), None).iter().map(|r| r.id.clone()).collect();
            check(&json!(wit), &v["wit"], &format!("{what}: witnesses"));
            let beat = lt.talk_beat();
            check(&json!([jn(beat.0), jn(beat.1)]), &json!([v["beat"]["roundMin"], v["beat"]["lineMin"]]), &what);
            for x in arr(&v["types"]) {
                assert_eq!(lt.type_of(n(&x[0])), n(&x[1]), "{what}: typeOf {x}");
            }
        }
        let rel = lt.host.relations().unwrap().snapshot();
        check(&rel, &t["rel"], &format!("{name}: the relations at the end"));
    }
    assert!(frames_checked > 200, "only {frames_checked} frames checked");
}
