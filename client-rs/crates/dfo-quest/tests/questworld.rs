//! The JS binding of the vendored quests' Places and Persons to the real world (`conformance/questworld.fixture.mjs`,
//! over ARENA2's freeware data and the world past the Bay) replayed through the Rust binding: the world's answers come
//! from the fixture's tape through `Places`, the dice are the fixture's seeded stream, and every quest's draws, error
//! and bound Places and Persons must match. Without the fixture (no ARENA2 when the harness ran) the test skips.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dfo_quest::bind::{
    self, Faction, FixedBuilding, Inside, Location, NpcData, Places, Region, RegionRow, SiteEntry,
    TownBuilding,
};
use dfo_quest::resource::{Marker, Resource, ResourceKind};
use dfo_quest::{Dice, Machine, Quest, QuestTables, World};
use serde_json::{json, Value};

/// The draws of the parts this binding leaves to others: the item mint, a foe's name (the JS draws it with a
/// world bound), the macros' gods.
const UNMODELLED: [&str; 5] = [
    "item._createItem",
    "item._templateItem",
    "foe._range",
    "foe._setFoeName",
    "questMacros.god",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn fixture(name: &str) -> Option<Value> {
    let path = root()
        .join("client-rs/conformance/fixtures/questworld")
        .join(name);
    let text = std::fs::read_to_string(path).ok()?;
    Some(serde_json::from_str(&text).expect("fixture JSON"))
}

fn vendor_lines(name: &str) -> Vec<String> {
    let path = root().join(format!("vendor/dfu-quests/Quests/{name}.txt"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let text = String::from_utf8_lossy(&bytes);
    text.strip_prefix('\u{feff}')
        .unwrap_or(&text)
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect()
}

/// mulberry32, as the harness draws.
fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

#[derive(Default)]
struct TapeState {
    queues: HashMap<String, VecDeque<f64>>,
    used: Vec<String>,
}

#[derive(Clone, Default)]
struct Tape(Rc<RefCell<TapeState>>);

impl Dice for Tape {
    fn draw(&mut self, site: &str) -> f64 {
        let mut s = self.0.borrow_mut();
        s.used.push(site.to_string());
        s.queues
            .get_mut(site)
            .and_then(VecDeque::pop_front)
            .unwrap_or(0.0)
    }
}

fn i(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_f64().map(|f| f as i64))
        .unwrap_or(0)
}
fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn px(v: &Value) -> Option<(f64, f64)> {
    let a = v.as_array()?;
    Some((a.first()?.as_f64()?, a.get(1)?.as_f64()?))
}
fn pos(v: &Value) -> [f64; 3] {
    let f = |k: usize| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    [f(0), f(1), f(2)]
}

fn location(v: &Value) -> Option<Location> {
    if v.is_null() {
        return None;
    }
    Some(Location {
        region: i(&v["region"]) as i32,
        map_id: i(&v["mapId"]),
        location_id: v["locationId"].as_i64(),
        region_name: s(&v["regionName"]),
        name: s(&v["name"]),
        pixel: px(&v["pixel"]),
        world_pixel: px(&v["worldPixel"]),
        has_dungeon: v["hasDungeon"].as_bool().unwrap_or(false),
        buildings: i(&v["buildings"]) as usize,
        directory: v["directory"]
            .as_array()
            .map(|a| a.iter().map(i).collect())
            .unwrap_or_default(),
    })
}

/// The world as the JS harness found it.
struct TapeWorld<'t> {
    tape: &'t serde_json::Map<String, Value>,
    scenario: &'t Value,
    barred: &'t HashSet<i64>,
    surnames: VecDeque<String>,
    first_names: VecDeque<String>,
    misses: RefCell<Vec<String>>,
}

impl TapeWorld<'_> {
    fn get(&self, key: &str) -> Option<&Value> {
        let v = self.tape.get(key);
        if v.is_none() {
            self.misses.borrow_mut().push(key.to_string());
        }
        v
    }
    fn fact(&self, name: &str) -> i32 {
        self.scenario["facts"][name].as_i64().unwrap_or(-1) as i32
    }
}

impl World for TapeWorld<'_> {
    fn player_level(&self) -> i32 {
        1
    }
    fn places(&mut self) -> Option<&mut dyn Places> {
        Some(self)
    }
}

impl Places for TapeWorld<'_> {
    fn current_location(&self) -> Option<Location> {
        location(&self.scenario["current"])
    }
    fn current_region_index(&self) -> i32 {
        i(&self.scenario["regionIndex"]) as i32
    }
    fn current_region_name(&self) -> String {
        s(&self.scenario["facts"]["currentRegionName"])
    }
    fn current_location_index(&self) -> i32 {
        i(&self.scenario["locationIndex"]) as i32
    }
    fn player_pixel(&self) -> Option<(f64, f64)> {
        px(&self.scenario["playerPixel"])
    }
    fn player_inside(&self) -> Inside {
        let b = &self.scenario["inside"]["building"];
        if b.is_object() {
            return Inside::Building {
                key: i(&b["buildingKey"]),
                building_type: i(&b["buildingType"]),
                faction_id: i(&b["factionId"]),
                name: s(&b["name"]),
            };
        }
        Inside::Outside
    }
    fn player_in_location_rect(&self) -> bool {
        self.scenario["inRect"].as_bool().unwrap_or(false)
    }
    fn nearby_quests(&self) -> bool {
        true
    }
    fn region(&self, r: i32) -> Option<Region> {
        let v = self.get(&format!("region:{r}"))?;
        if v.is_null() {
            return None;
        }
        Some(Region {
            name: s(&v["name"]),
            rows: v["rows"]
                .as_array()?
                .iter()
                .map(|row| {
                    let a = row.as_array()?;
                    Some(RegionRow {
                        map_id: i(&a[0]),
                        location_type: i(&a[1]) as i32,
                        dungeon_type: i(&a[2]) as i32,
                        pixel: (a.len() >= 5)
                            .then(|| (a[3].as_f64().unwrap_or(0.0), a[4].as_f64().unwrap_or(0.0))),
                    })
                })
                .collect(),
        })
    }
    fn location(&self, r: i32, index: usize) -> Option<Location> {
        location(self.get(&format!("loc:{r}:{index}"))?)
    }
    fn location_by_id(&self, id: i64) -> Option<Location> {
        location(self.get(&format!("locid:{id}"))?)
    }
    fn town_buildings(&self, map_id: i64) -> Vec<TownBuilding> {
        let Some(list) = self
            .get(&format!("town:{map_id}"))
            .and_then(Value::as_array)
        else {
            return Vec::new();
        };
        list.iter()
            .map(|b| TownBuilding {
                key: i(&b[0]),
                building_type: i(&b[1]),
                faction_id: i(&b[2]),
                name_seed: i(&b[3]),
                spawn: i(&b[4]) as usize,
                item: i(&b[5]) as usize,
            })
            .collect()
    }
    fn building_markers(&self, map_id: i64, key: i64) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        let Some(v) = self.get(&format!("bmark:{map_id}:{key}")) else {
            return (Vec::new(), Vec::new());
        };
        let list = |k: usize| {
            v[k].as_array()
                .map(|a| a.iter().map(pos).collect())
                .unwrap_or_default()
        };
        (list(0), list(1))
    }
    fn fixed_building(&self, map_id: i64, location_id: i64) -> Option<FixedBuilding> {
        let v = self.get(&format!("fixedb:{map_id}:{location_id}"))?;
        let list = |k: &str| {
            v[k].as_array()
                .map(|a| a.iter().map(pos).collect())
                .unwrap_or_default()
        };
        Some(FixedBuilding {
            key: i(&v["key"]),
            spawn: list("spawn"),
            item: list("item"),
        })
    }
    fn dungeon_markers(&self, map_id: i64) -> (Vec<Marker>, Vec<Marker>) {
        let Some(v) = self.get(&format!("dungeon:{map_id}")) else {
            return (Vec::new(), Vec::new());
        };
        let list = |k: &str| -> Vec<Marker> {
            v[k].as_array()
                .map(|a| {
                    a.iter()
                        .map(|m| Marker {
                            targets: None,
                            pos: pos(m),
                            dungeon_x: i(&m[3]) as i32,
                            dungeon_z: i(&m[4]) as i32,
                            marker_id: i(&m[5]),
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        (list("spawn"), list("item"))
    }
    fn dungeon_barred(&self, map_id: i64) -> bool {
        self.barred.contains(&map_id)
    }
    fn slice_sites(&self, r: i32, index: usize) -> Option<Vec<SiteEntry>> {
        let v = self.get(&format!("slice:{r}:{index}"))?.as_array()?;
        Some(
            v.iter()
                .map(|e| SiteEntry {
                    building_type: i(&e[0]),
                    faction_id: i(&e[1]),
                    key: i(&e[2]),
                })
                .collect(),
        )
    }
    fn capital_slices_near(&self, map_id: i64, p2: i64, p3: i64) -> Vec<Location> {
        self.get(&format!("slices:{map_id}:{p2}:{p3}"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(location).collect())
            .unwrap_or_default()
    }
    fn mods_took_kind(&self, map_id: i64, p2: i64, p3: i64) -> bool {
        self.get(&format!("modsTook:{map_id}:{p2}:{p3}"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn mods_took_kind_from_region(&self, r: i32, required: i64, p2: i64, p3: i64) -> bool {
        self.get(&format!("modsTookRegion:{r}:{required}:{p2}:{p3}"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn house_owned(&self, key: i64) -> bool {
        self.tape.contains_key(&format!("owned:{key}"))
    }
    fn player_home(&self, map_id: i64, key: i64) -> bool {
        self.tape.contains_key(&format!("home:{map_id}:{key}"))
    }
    fn building_name(&self, map_id: i64, seed: i64, t: i64, f: i64) -> String {
        self.get(&format!("bname:{map_id}:{seed}:{t}:{f}"))
            .map(s)
            .unwrap_or_default()
    }
    fn name_bank(&self, region: i32) -> i32 {
        self.get(&format!("bank:{region}"))
            .map_or(0, |v| i(v) as i32)
    }
    fn residence_surname(&mut self, _bank: i32) -> String {
        self.surnames.pop_front().unwrap_or_default()
    }
    fn first_name(&mut self, _bank: i32, _gender: i32) -> String {
        self.first_names.pop_front().unwrap_or_default()
    }
    fn person_name(&mut self, bank: i32, gender: i32, seed: i64) -> String {
        self.get(&format!("pname:{bank}:{gender}:{seed}"))
            .map(s)
            .unwrap_or_default()
    }
    fn flat_caption(&self, archive: i32, record: i32) -> Option<String> {
        self.get(&format!("flat:{archive}:{record}"))?
            .as_str()
            .map(str::to_string)
    }
    fn faction(&self, id: i32) -> Option<Faction> {
        let v = self.get(&format!("faction:{id}"))?;
        if v.is_null() {
            return None;
        }
        Some(Faction {
            id: i(&v["id"]) as i32,
            parent: i(&v["parent"]) as i32,
            faction_type: i(&v["type"]) as i32,
            name: s(&v["name"]),
            race: i(&v["race"]) as i32,
            flat1: i(&v["flat1"]) as i32,
            flat2: i(&v["flat2"]) as i32,
        })
    }
    fn factions_of_type(&self, t: i32) -> Vec<i32> {
        self.get(&format!("ftype:{t}"))
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|v| i(v) as i32).collect())
            .unwrap_or_default()
    }
    fn region_people(&self) -> i32 {
        self.fact("currentRegionPeople")
    }
    fn region_court(&self) -> i32 {
        self.fact("currentRegionCourt")
    }
    fn region_faction(&self) -> i32 {
        self.fact("currentRegionFaction")
    }
    fn region_vampire_clan(&self) -> i32 {
        self.fact("currentRegionVampireClan")
    }
    fn player_vampire_clan(&self) -> i32 {
        self.fact("playerVampireClan")
    }
    fn region_race(&self) -> i32 {
        self.fact("currentRegionRace")
    }
}

/// A float as the JS prints it: an integral one as an integer.
fn num(f: f64) -> Value {
    if f.fract() == 0.0 && f.abs() < 9e15 {
        json!(f as i64)
    } else {
        json!(f)
    }
}
fn micro(f: f64) -> Value {
    json!((f * 1e6 + 0.5).floor() as i64)
}
fn pixel(p: Option<(f64, f64)>) -> Value {
    p.map_or(Value::Null, |(x, y)| json!([num(x), num(y)]))
}
fn markers(list: &[Marker]) -> Value {
    Value::Array(
        list.iter()
            .map(|m| {
                json!([
                    micro(m.pos[0]),
                    micro(m.pos[1]),
                    micro(m.pos[2]),
                    m.dungeon_x,
                    m.dungeon_z,
                    m.marker_id
                ])
            })
            .collect(),
    )
}
fn opt_text(v: Option<Option<String>>) -> Value {
    match v {
        None => json!(false),
        Some(None) => Value::Null,
        Some(Some(t)) => json!(t),
    }
}

fn bound(quest: &Quest, r: &Resource, places: &dyn Places) -> Option<Value> {
    match &r.kind {
        ResourceKind::Place(p) => {
            let site = p.site.as_ref().map_or(Value::Null, |sd| {
                json!({
                    "siteType": sd.site_type, "mapId": sd.map_id, "locationId": sd.location_id, "regionIndex": sd.region_index,
                    "regionName": sd.region_name, "locationName": sd.location_name, "worldPixel": pixel(sd.world_pixel),
                    "buildingKey": sd.building_key, "buildingName": sd.building_name, "magic": sd.magic_number_index,
                    "nearSite": sd.near_site, "layout": sd.layout, "spawn": markers(&sd.spawn_markers), "item": markers(&sd.item_markers),
                })
            });
            let macros: Vec<Value> = (1..=4)
                .map(|k| opt_text(bind::place_macro(p, k, places)))
                .collect();
            let here = p
                .site
                .as_ref()
                .is_some_and(|sd| bind::is_player_here(sd, places));
            Some(
                json!({"kind": "place", "symbol": r.symbol.name, "p2": p.p2, "site": site, "macros": macros, "here": here}),
            )
        }
        ResourceKind::Person(p) => {
            let macros: Vec<Value> = (1..=6)
                .map(|k| opt_text(bind::person_macro(quest, r, k, places)))
                .collect();
            Some(json!({
                "kind": "person", "symbol": r.symbol.name, "factionId": p.faction.as_ref().map(|f| f.id), "tableKey": p.faction_table_key,
                "race": p.race, "factionRace": p.faction_race, "bank": p.name_bank, "gender": p.gender, "face": p.face_index,
                "seed": p.name_seed, "name": p.display_name, "questor": p.is_questor, "individual": p.is_individual,
                "atHome": p.individual_at_home, "home": p.home_place.as_ref().map(|h| h.name.clone()), "macros": macros,
            }))
        }
        _ => None,
    }
}

fn digest(v: &Value) -> String {
    fn canonical(v: &Value) -> String {
        match v {
            Value::Array(a) => format!(
                "[{}]",
                a.iter().map(canonical).collect::<Vec<_>>().join(",")
            ),
            Value::Object(o) => {
                let mut keys: Vec<&String> = o.keys().collect();
                keys.sort();
                let fields: Vec<String> = keys
                    .into_iter()
                    .map(|k| format!("{}:{}", Value::String(k.clone()), canonical(&o[k])))
                    .collect();
                format!("{{{}}}", fields.join(","))
            }
            _ => v.to_string(),
        }
    }
    if std::env::var("QUEST_FIXTURE_FULL").as_deref() == Ok("1") {
        return canonical(v);
    }
    let h = canonical(v)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("fnv:{h:016x}")
}

fn npc(v: &Value) -> NpcData {
    NpcData {
        hash: i(&v["hash"]),
        map_id: i(&v["mapID"]),
        name_seed: i(&v["nameSeed"]),
        building_key: i(&v["buildingKey"]),
        faction_id: i(&v["factionID"]) as i32,
        gender: i(&v["gender"]) as i32,
        layout: None,
    }
}

#[test]
fn bound_quests_match_the_js_over_the_real_world() {
    let (Some(world), Some(runs)) = (fixture("world.json"), fixture("runs.json")) else {
        eprintln!("questworld: no fixture (run `node conformance/run-all.mjs` with ARENA2_PATH set) - skipped");
        return;
    };
    let tables =
        QuestTables::from_dir(&root().join("vendor/dfu-quests/Tables")).expect("quest tables");
    let tape = world["tape"].as_object().expect("tape");
    let barred: HashSet<i64> = tape
        .iter()
        .filter(|(k, _)| k.starts_with("region:"))
        .flat_map(|(_, v)| v["barred"].as_array().cloned().unwrap_or_default())
        .map(|v| i(&v))
        .collect();
    let queue = |k: &str| -> VecDeque<String> {
        world["queues"][k]
            .as_array()
            .map(|a| a.iter().map(s).collect())
            .unwrap_or_default()
    };
    let (mut surnames, mut first_names) = (queue("surname"), queue("firstName"));
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut past_bay = 0;
    for scenario in runs.as_array().expect("runs") {
        let mut prev: Option<Quest> = None;
        let clicked = npc(&scenario["npc"]);
        let faction_id = i(&scenario["factionId"]) as i32;
        for q in scenario["quests"].as_array().expect("quests") {
            let name = s(&q["name"]);
            let mut js_sites = Vec::new();
            for d in q["draws"].as_array().expect("draws") {
                for _ in 0..i(&d[1]) {
                    js_sites.push(s(&d[0]));
                }
            }
            let mut stream = mulberry32(i(&q["seed"]) as u32);
            let dice = Tape::default();
            for site in &js_sites {
                let v = stream();
                dice.0
                    .borrow_mut()
                    .queues
                    .entry(site.clone())
                    .or_default()
                    .push_back(v);
            }
            let mut machine = Machine::new(tables.clone(), Box::new(|_| Box::new(Tape::default())));
            if let Some(p) = prev.take() {
                let _ = machine.start(p, &mut dfo_quest::Headless);
            }
            machine.set_last_npc_clicked(Some(clicked.clone()));
            let mut tw = TapeWorld {
                tape,
                scenario,
                barred: &barred,
                surnames: std::mem::take(&mut surnames),
                first_names: std::mem::take(&mut first_names),
                misses: RefCell::new(Vec::new()),
            };
            let parsed = machine.parse(
                &vendor_lines(&name),
                faction_id,
                &mut tw,
                Box::new(dice.clone()),
            );
            let label = format!("{} {name}", s(&scenario["name"]));
            let keep = |v: &[String]| -> Vec<String> {
                v.iter()
                    .filter(|d| !UNMODELLED.contains(&d.as_str()))
                    .cloned()
                    .collect()
            };
            let (want, got) = (keep(&js_sites), keep(&dice.0.borrow().used));
            if want != got {
                let at = want
                    .iter()
                    .zip(&got)
                    .position(|(a, b)| a != b)
                    .unwrap_or(want.len().min(got.len()));
                failures.push(format!(
                    "{label}: draws differ at {at} of {}/{}: js {:?} rust {:?} misses {:?}",
                    want.len(),
                    got.len(),
                    want.get(at),
                    got.get(at),
                    tw.misses.borrow().iter().take(5).collect::<Vec<_>>()
                ));
            }
            match (&parsed, q["error"].as_str()) {
                (Err(e), Some(js)) if e.0 != js => {
                    failures.push(format!("{label}: error {:?} vs js {js:?}", e.0))
                }
                (Err(e), None) => {
                    failures.push(format!("{label}: rust failed ({}) where js parsed", e.0))
                }
                (Ok(_), Some(js)) => {
                    failures.push(format!("{label}: rust parsed where js failed ({js})"))
                }
                _ => {}
            }
            if let Ok(quest) = &parsed {
                let order: Vec<&str> = quest
                    .resources
                    .iter()
                    .map(|r| r.symbol.name.as_str())
                    .collect();
                if json!(order) != q["order"] {
                    failures.push(format!(
                        "{label}: resource order {order:?} vs {}",
                        q["order"]
                    ));
                }
                let got: Vec<Value> = quest
                    .resources
                    .iter()
                    .filter_map(|r| bound(quest, r, &tw))
                    .collect();
                for (k, g) in got.iter().enumerate() {
                    let d = digest(g);
                    let w = &q["bound"][k];
                    let same = match w.as_str() {
                        Some(ws) => ws == d,
                        None => *w == *g,
                    };
                    if !same {
                        failures.push(format!("{label}: {} differs: rust {g} js {w}", g["symbol"]));
                    }
                    if g["site"]["worldPixel"].is_array() {
                        past_bay += 1;
                    }
                }
                checked += 1;
            }
            surnames = std::mem::take(&mut tw.surnames);
            first_names = std::mem::take(&mut tw.first_names);
            if let Ok(quest) = parsed {
                prev = Some(quest);
            }
        }
    }
    assert!(
        surnames.is_empty() && first_names.is_empty(),
        "names left on the tape: {}",
        surnames.len()
    );
    assert!(checked > 600, "only {checked} quests bound");
    assert!(past_bay > 100, "only {past_bay} sites past the Bay");
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
