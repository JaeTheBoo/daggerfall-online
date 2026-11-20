//! The JS binding of the vendored quests' Places and Persons to the real world (`conformance/questworld.fixture.mjs`,
//! over ARENA2's freeware data and the world past the Bay) replayed through the Rust binding: the world's answers come
//! from the fixture's tape through `Places`, the dice are the fixture's seeded stream, and every quest's draws, error
//! and bound Places and Persons must match. Then every message of every quest, every variant, is expanded (and a probe
//! of every `%` row and every symbol form over the quest's resources), with the fixture's fixed player, and the texts
//! and the talk topics they open must match. Without the fixture (no ARENA2 when the harness ran) the test skips.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dfo_quest::bind::{
    self, Faction, FixedBuilding, Inside, Location, NpcData, Places, Region, RegionRow, SiteEntry,
    TownBuilding,
};
use dfo_quest::message::{Formatting, Token};
use dfo_quest::resource::{Marker, Resource, ResourceKind};
use dfo_quest::{
    macros, Dice, ItemMint, Machine, MintedItem, PlayerEntity, Quest, QuestTables, World,
};
use serde_json::{json, Value};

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

/// The world's draws and answers the harness recorded in call order.
#[derive(Default)]
struct Queues {
    surnames: VecDeque<String>,
    first_names: VecDeque<String>,
    mints: VecDeque<Value>,
    monster: VecDeque<String>,
    text: VecDeque<Value>,
    tavern: VecDeque<Value>,
    full_name: VecDeque<String>,
    surname2: VecDeque<String>,
    engine: VecDeque<f64>,
    travel: VecDeque<Value>,
}

impl Queues {
    fn from(world: &Value) -> Queues {
        let q = |k: &str| -> VecDeque<Value> {
            world["queues"][k]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into()
        };
        let strings = |k: &str| q(k).iter().map(s).collect();
        Queues {
            surnames: strings("surname"),
            first_names: strings("firstName"),
            mints: q("mints"),
            monster: strings("monster"),
            text: q("text"),
            tavern: q("tavern"),
            full_name: strings("fullName"),
            surname2: strings("surname2"),
            engine: q("engine").iter().filter_map(Value::as_f64).collect(),
            travel: q("travel"),
        }
    }
    fn left(&self) -> usize {
        self.surnames.len()
            + self.first_names.len()
            + self.mints.len()
            + self.monster.len()
            + self.text.len()
            + self.tavern.len()
            + self.full_name.len()
            + self.surname2.len()
            + self.engine.len()
            + self.travel.len()
    }
}

/// The world as the JS harness found it.
struct TapeWorld<'t> {
    tape: &'t serde_json::Map<String, Value>,
    scenario: &'t Value,
    barred: &'t HashSet<i64>,
    queues: Queues,
    misses: RefCell<Vec<String>>,
    reveals: Vec<Value>,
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
    fn fact_text(&self, name: &str) -> Option<String> {
        self.scenario["facts"][name].as_str().map(str::to_string)
    }
    fn text(&self, key: &str) -> Option<String> {
        self.get(key)?.as_str().map(str::to_string)
    }
    fn player(&self) -> &Value {
        &self.tape["player"]
    }
}

fn faction(v: &Value) -> Option<Faction> {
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
        children: v["children"]
            .as_array()
            .map(|a| a.iter().map(|c| i(c) as i32).collect())
            .unwrap_or_default(),
        ruler: i(&v["ruler"]) as i32,
        ruler_name_seed: i(&v["rulerNameSeed"]),
    })
}

impl World for TapeWorld<'_> {
    fn quest_travel_seconds(&mut self, _uid: u64, place: Option<&str>, home: bool) -> Option<i64> {
        let got = self.queues.travel.pop_front().unwrap_or(Value::Null);
        assert_eq!(
            (&got[0], &got[1]),
            (&json!(place), &json!(home)),
            "a clock's trip"
        );
        got[2].as_f64().map(|t| t as i64)
    }
    fn player_level(&self) -> i32 {
        1
    }
    fn places(&mut self) -> Option<&mut dyn Places> {
        Some(self)
    }
    fn sky_seconds(&self) -> f64 {
        self.player()["sky"].as_f64().unwrap_or(0.0)
    }
    fn gold_pieces(&self) -> i64 {
        i(&self.player()["gold"])
    }
    fn current_location_type(&self) -> Option<i32> {
        self.scenario["facts"]["currentLocationType"]
            .as_i64()
            .map(|t| t as i32)
    }
    fn player_name(&self) -> Option<String> {
        self.player()["name"].as_str().map(str::to_string)
    }
    fn player_race_name(&self) -> Option<String> {
        self.player()["race"].as_str().map(str::to_string)
    }
    fn player_gender(&self) -> i32 {
        i(&self.player()["gender"]) as i32
    }
    fn player_entity(&self) -> Option<PlayerEntity> {
        let e = &self.tape["entity"];
        Some(PlayerEntity {
            magicka: e["magicka"].as_f64(),
            max_magicka: e["maxMagicka"].as_f64(),
            max_encumbrance: e["maxEncumbrance"].as_f64().unwrap_or(0.0),
            willpower: i(&e["willpower"]) as i32,
            to_hit_modifier: i(&e["toHit"]) as i32,
            damage_modifier: i(&e["damage"]) as i32,
            hit_points_modifier: i(&e["hitPoints"]) as i32,
            healing_rate_modifier: i(&e["healingRate"]) as i32,
            primary_skills: e["primary"]
                .as_array()
                .map(|a| a.iter().map(|p| (s(&p[0]), i(&p[1]) as i32)).collect()),
        })
    }
    fn engine_roll(&mut self) -> f64 {
        self.queues.engine.pop_front().unwrap_or(0.0)
    }
    fn seeded_person_name(&mut self, bank: i32, gender: Option<i32>, seed: u32) -> Option<String> {
        let g = gender.map_or("coin".to_string(), |g| g.to_string());
        self.text(&format!("sname:{bank}:{g}:{seed}"))
    }
    fn random_surname(&mut self) -> Option<String> {
        self.queues.surname2.pop_front()
    }
    fn mint_item(
        &mut self,
        _uid: u64,
        _symbol: &str,
        _mint: &ItemMint,
        dice: &mut dyn Dice,
    ) -> Option<MintedItem> {
        let m = self.queues.mints.pop_front()?;
        for site in m["sites"].as_array().into_iter().flatten() {
            dice.draw(&s(site));
        }
        Some(MintedItem {
            name: m["name"].as_str().map(str::to_string),
            parchment: m["parchment"].as_bool().unwrap_or(false),
            data: None,
        })
    }
    fn reveal_dialog(&mut self, _uid: u64, symbol: &str, kind: i32) {
        let kind = ["", "Location", "Person", "Thing"][kind as usize];
        self.reveals.push(json!([symbol, kind]));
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
                            raw: None,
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
        self.queues.surnames.pop_front().unwrap_or_default()
    }
    fn first_name(&mut self, _bank: i32, _gender: i32) -> String {
        self.queues.first_names.pop_front().unwrap_or_default()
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
        faction(self.get(&format!("faction:{id}"))?)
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
    fn region_index(&self, name: &str) -> Option<i32> {
        self.get(&format!("rindex:{name}"))?
            .as_i64()
            .map(|r| r as i32)
    }
    fn province_name(&self, region: i32) -> Option<String> {
        (region == self.current_region_index())
            .then(|| self.fact_text("province"))
            .flatten()
    }
    fn faction_by_type_and_region(&self, t: i32, region: i32) -> Option<Faction> {
        faction(self.get(&format!("ftr:{t}:{region}"))?)
    }
    fn region_temple(&self, region: i32) -> i32 {
        if region == self.current_region_index() {
            self.fact("rtemple")
        } else {
            0
        }
    }
    fn random_text(&mut self, id: i32) -> Option<String> {
        let v = self.queues.text.pop_front()?;
        assert_eq!(i(&v[0]), i64::from(id), "TEXT.RSC record asked");
        v[1].as_str().map(str::to_string)
    }
    fn player_vampire_clan_name(&self) -> Option<String> {
        self.fact_text("playerVampireClanName")
    }
    fn location_compass_direction(&self, name: &str) -> Option<String> {
        self.fact_text(&format!("compass:{name}"))
    }
    fn building_compass_direction(&self, key: i64) -> Option<String> {
        self.fact_text(&format!("bcompass:{key}"))
    }
    fn show_clocks_as_countdown(&self) -> bool {
        self.scenario["facts"]["showClocksAsCountdown"]
            .as_bool()
            .unwrap_or(false)
    }
    fn legal_rep_now(&self) -> Option<i32> {
        self.scenario["facts"]["legalRepNow"]
            .as_i64()
            .map(|r| r as i32)
    }
    fn map_name(&self, region: i32, index: usize) -> Option<String> {
        self.fact_text(&format!("mapname:{region}:{index}"))
    }
    fn world_text(&mut self, member: &str) -> Option<String> {
        if member == "randomTavernName" {
            return self.queues.tavern.pop_front()?.as_str().map(str::to_string);
        }
        self.fact_text(member)
    }
    fn lord_name_for_faction(&self, id: i32, old: bool) -> Option<String> {
        self.text(&format!("lord:{id}:{old}"))
    }
    fn old_leader_fate(&mut self, roll: Option<&mut dyn FnMut() -> f64>) -> Option<String> {
        let u = roll.map_or(0.0, |r| r());
        let k = (u * 5.0).floor() as usize;
        self.tape["fates"].get(k)?.as_str().map(str::to_string)
    }
    fn random_full_name(&mut self, _bank: i32) -> Option<String> {
        self.queues.full_name.pop_front()
    }
    fn classic_full_name(&mut self, bank: i32, gender: i32, seed: i64) -> Option<String> {
        self.text(&format!("cfull:{bank}:{gender}:{seed}"))
    }
    fn monster_name(&mut self, _seed: i64, _bank: i32) -> String {
        self.queues.monster.pop_front().unwrap_or_default()
    }
    fn enemy_name(&self, foe_type: i32) -> Option<String> {
        self.text(&format!("enemy:{foe_type}"))
    }
}

/// The texts of every message, every variant, then the probe, expanded as the harness expanded them.
fn expand_all(quest: &mut Quest, tw: &mut TapeWorld, probe: &[String]) -> Value {
    let mut texts = Vec::new();
    let expand = |q: &mut Quest, tw: &mut TapeWorld, id: i32, mut tokens: Vec<Token>| {
        q.current_log_message_id = id;
        match macros::expand_quest_message(q, &mut tokens, true, tw) {
            Ok(()) => {
                q.current_log_message_id = -1;
                json!(tokens.iter().map(|t| t.text.clone()).collect::<Vec<_>>())
            }
            Err(e) => json!({ "error": e.0 }),
        }
    };
    let messages: Vec<(i32, Vec<Vec<Token>>)> = quest
        .messages
        .iter()
        .map(|m| (m.id, m.variants.clone()))
        .collect();
    for (id, variants) in messages {
        for (v, tokens) in variants.into_iter().enumerate() {
            texts.push(json!([id, v, expand(quest, tw, id, tokens)]));
        }
    }
    let text = |t: String| Token {
        formatting: Formatting::Nothing,
        text: t,
    };
    let mut tokens: Vec<Token> = probe.iter().cloned().map(text).collect();
    for r in &quest.resources {
        let n = &r.symbol.name;
        tokens.push(text(format!(
            "_{n}_ __{n}_ ___{n}_ ____{n}_ ={n}_ =={n}_ =#{n}_"
        )));
    }
    texts.push(json!(["probe", 0, expand(quest, tw, -1, tokens)]));
    json!({ "texts": texts, "reveals": std::mem::take(&mut tw.reveals) })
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
        extra: Default::default(),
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
    let mut queues = Queues::from(&world);
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut past_bay = 0;
    let mut expanded = 0;
    for scenario in runs.as_array().expect("runs") {
        let mut prev: Option<Quest> = None;
        let clicked = npc(&scenario["npc"]);
        let faction_id = i(&scenario["factionId"]) as i32;
        let probe: Vec<String> = scenario["probe"]
            .as_array()
            .map(|a| a.iter().map(s).collect())
            .unwrap_or_default();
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
                queues: std::mem::take(&mut queues),
                misses: RefCell::new(Vec::new()),
                reveals: Vec::new(),
            };
            let mut parsed = machine.parse(
                &vendor_lines(&name),
                faction_id,
                &mut tw,
                Box::new(dice.clone()),
            );
            let label = format!("{} {name}", s(&scenario["name"]));
            if let Ok(quest) = &mut parsed {
                if json!(quest.uid) != q["uid"] {
                    failures.push(format!("{label}: uid {} vs js {}", quest.uid, q["uid"]));
                }
                let got = expand_all(quest, &mut tw, &probe);
                let (d, w) = (digest(&got), &q["messages"]);
                if w.as_str().map_or(*w != got, |ws| ws != d) {
                    failures.push(format!("{label}: messages differ: rust {got}\nJSWANT {w}"));
                }
                expanded += 1;
            }
            let (want, got) = (js_sites.clone(), dice.0.borrow().used.clone());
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
            queues = std::mem::take(&mut tw.queues);
            if let Ok(quest) = parsed {
                prev = Some(quest);
            }
        }
    }
    assert_eq!(queues.left(), 0, "answers left on the tape");
    assert!(expanded > 600, "only {expanded} quests' messages expanded");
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
