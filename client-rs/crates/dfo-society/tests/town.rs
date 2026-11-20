//! The living world's towns against the JS: every case in conformance/fixtures/society_town.
//! Run `node conformance/society_town.fixture.mjs` in client-rs first (the fixtures are written by the JS, not kept in
//! git).

use dfo_sheet::js::number_to_string;
use dfo_society::lw_census::*;
use dfo_society::lw_companies::*;
use dfo_society::lw_day_plan::*;
use dfo_society::lw_friend_word::*;
use dfo_society::lw_keepsake::*;
use dfo_society::lw_lives::*;
use dfo_society::lw_looks::*;
use dfo_society::lw_patrons::*;
use dfo_society::lw_people::*;
use dfo_society::lw_places::*;
use dfo_society::town_tables as tt;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

fn must(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_town").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|_| {
        panic!("{name} missing: run `node conformance/society_town.fixture.mjs` in client-rs first")
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the name of one JSON cannot carry.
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

// ─── THE WORLD THE CENSUS ASKS ────────────────────────────────────────────────────────────────────────────────────────

/// The census's questions and the JS's answers; a question the JS never asked fails the test.
struct World {
    area_race: HashMap<String, Option<String>>,
    theatre: HashMap<String, f64>,
    bank: HashMap<String, i32>,
    biome: HashMap<String, Option<String>>,
    names: HashMap<String, String>,
    full: HashMap<String, String>,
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
        full: map("full").into_iter().map(|(k, v)| (k, st(&v).to_string())).collect(),
    }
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
        self.biome
            .get(&format!("{},{}", key(px), key(py)))
            .unwrap_or_else(|| panic!("biome({px},{py}) not asked"))
            .clone()
    }
    fn name_bank_of_area(&self, area: f64) -> i32 {
        *self.bank.get(&key(area)).unwrap_or_else(|| panic!("nameBankOfArea({area}) not asked"))
    }
    fn person_name(&self, srand: u32, bank: i32, gender: i32, race: &str, region: f64, home: Option<&str>) -> String {
        let k = format!("{srand}|{bank}|{gender}|{race}|{}|{}", key(region), home.unwrap_or(""));
        self.names.get(&k).unwrap_or_else(|| panic!("name {k} not asked")).clone()
    }
    fn full_name(&self, srand: u32, bank: i32, gender: i32) -> String {
        let k = format!("{srand}|{bank}|{gender}");
        self.full.get(&k).unwrap_or_else(|| panic!("fullName {k} not asked")).clone()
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

fn res_row(r: &Resident) -> Value {
    json!([
        r.id,
        r.town,
        jn(r.slot),
        r.roll.to_string(),
        r.name,
        r.gender,
        r.sex,
        r.race,
        jn(r.variant),
        r.archive,
        jn(r.face),
        r.guard,
        r.job,
        jo(r.home),
        jo(r.work),
        r.temper,
        r.social,
        r.pious,
        r.drink,
        r.cls,
        jn(r.level),
        jn(r.faction),
        r.civvies
    ])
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

fn buildings_of(v: &Value) -> Vec<LwBuilding> {
    arr(v)
        .iter()
        .map(|b| LwBuilding { key: n(&b[0]), kind: n(&b[1]), quality: on(&b[2]), faction_id: on(&b[3]) })
        .collect()
}

fn nums(v: &Value) -> Vec<f64> {
    arr(v).iter().map(n).collect()
}

#[test]
fn tables_match_the_js() {
    let t = must("tables.json");
    let b = &t["building"];
    use tt::building as bt;
    for (k, v) in [
        ("Alchemist", bt::ALCHEMIST),
        ("HouseForSale", bt::HOUSE_FOR_SALE),
        ("Armorer", bt::ARMORER),
        ("Bank", bt::BANK),
        ("Bookseller", bt::BOOKSELLER),
        ("ClothingStore", bt::CLOTHING_STORE),
        ("FurnitureStore", bt::FURNITURE_STORE),
        ("GemStore", bt::GEM_STORE),
        ("GeneralStore", bt::GENERAL_STORE),
        ("Library", bt::LIBRARY),
        ("GuildHall", bt::GUILD_HALL),
        ("PawnShop", bt::PAWN_SHOP),
        ("WeaponSmith", bt::WEAPON_SMITH),
        ("Temple", bt::TEMPLE),
        ("Tavern", bt::TAVERN),
        ("Palace", bt::PALACE),
        ("House1", bt::HOUSE1),
        ("House6", bt::HOUSE6),
        ("Ship", bt::SHIP),
    ] {
        assert_eq!(n(&b[k]), v, "{k}");
    }
    use tt::mobile as m;
    let mt = &t["mobile"];
    for (k, v) in [
        ("Mage", m::MAGE),
        ("Spellsword", m::SPELLSWORD),
        ("Battlemage", m::BATTLEMAGE),
        ("Sorcerer", m::SORCERER),
        ("Healer", m::HEALER),
        ("Nightblade", m::NIGHTBLADE),
        ("Bard", m::BARD),
        ("Burglar", m::BURGLAR),
        ("Rogue", m::ROGUE),
        ("Acrobat", m::ACROBAT),
        ("Thief", m::THIEF),
        ("Assassin", m::ASSASSIN),
        ("Monk", m::MONK),
        ("Archer", m::ARCHER),
        ("Ranger", m::RANGER),
        ("Barbarian", m::BARBARIAN),
        ("Warrior", m::WARRIOR),
        ("Knight", m::KNIGHT),
    ] {
        assert_eq!(n(&mt[k]) as i32, v, "{k}");
    }
    assert_eq!(n(&t["navCell"]), tt::NAV_CELL);
    assert_eq!(n(&t["halfCell"]), tt::HALF_CELL);
    assert_eq!(n(&t["mages"]), tt::MAGES_GUILD);
    assert_eq!(n(&t["fighters"]), tt::FIGHTERS_GUILD);
    check(&json!(tt::ORDERS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()), &t["orders"], "orders");
    for r in arr(&t["banks"]) {
        assert_eq!(tt::name_bank_of_race(st(&r[0])), n(&r[1]) as i32, "{r}");
        assert_eq!(folk_name_bank(st(&r[0])), n(&r[2]) as i32, "{r}");
    }
    assert_eq!(n(&t["imperial"]) as i32, tt::BANK_IMPERIAL);
    assert_eq!(n(&t["genders"]["Male"]) as i32, tt::MALE);
    assert_eq!(n(&t["genders"]["Female"]) as i32, tt::FEMALE);
    check(&json!(tt::THEATRE_KEYS), &t["theatres"], "theatres");
    for r in arr(&t["theatreOfRegion"]) {
        assert_eq!(tt::theatre_of_region(n(&r[0])), n(&r[1]), "{r}");
    }
    check(&json!(tt::HOLIDAY_DAYS_OF_YEAR.to_vec()), &t["holidayDays"], "holidays");
    check(&json!(tt::REGION_CELEBRATING_HOLIDAY.to_vec()), &t["holidayRegions"], "holiday regions");
    let folk = |list: &[Folk]| {
        json!(list
            .iter()
            .map(|f| json!([f.key, f.rows.iter().map(|(r, w)| json!([r, w])).collect::<Vec<_>>()]))
            .collect::<Vec<_>>())
    };
    check(&folk(&PROVINCE_FOLK), &t["provinceFolk"], "province folk");
    check(&folk(&ZONE_FOLK), &t["zoneFolk"], "zone folk");
    let tab = |l: &[(&str, [i32; 4], [i32; 4])]| {
        json!(l.iter().map(|(r, ma, fe)| json!([r, {"male": ma, "female": fe}])).collect::<Vec<_>>())
    };
    check(&tab(&PERSON_TEXTURES), &t["textures"], "textures");
    check(&tab(&PERSON_FACE_RECORDS), &t["faces"], "faces");
    let stills = json!(STILL_FLATS
        .iter()
        .map(|k| json!([k.role, {"male": k.male.iter().map(|(a, r)| json!([a, r])).collect::<Vec<_>>(), "female": k.female.iter().map(|(a, r)| json!([a, r])).collect::<Vec<_>>()}]))
        .collect::<Vec<_>>());
    check(&stills, &t["stills"], "stills");
    check(&json!(MOVING_STILLS.iter().map(|(a, r)| format!("{a}.{r}")).collect::<Vec<_>>()), &t["moving"], "moving");
    check(
        &json!([[tt::MAGES_GUILD.to_string(), MAGES_CLASSES], [tt::FIGHTERS_GUILD.to_string(), FIGHTERS_CLASSES]]),
        &t["guildClasses"],
        "guild classes",
    );
    check(&json!(JOBS), &t["jobs"], "jobs");
    check(&json!(TRAVELLER_JOBS), &t["travellerJobs"], "traveller jobs");
    check(&json!(ROAD_JOBS), &t["roadJobs"], "road jobs");
    check(&json!(MORE_JOBS), &t["moreJobs"], "more jobs");
    check(&json!(WIDE_JOBS), &t["wideJobs"], "wide jobs");
    check(
        &json!([
            ADVENTURER_CLASSES.to_vec(),
            MERCENARY_CLASSES.to_vec(),
            COURIER_CLASSES.to_vec(),
            HUNTER_CLASSES.to_vec(),
            RETAINER_CLASSES.to_vec()
        ]),
        &t["classes"],
        "classes",
    );
    for e in arr(&t["errandNeeds"]) {
        check(&json!(errand_needs(st(&e[0])).iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>()), &e[1], st(&e[0]));
    }
    assert!(errand_needs("pedlar").is_empty());
    check(&json!(COMPANY_WORDS), &t["companyWords"], "words");
    check(&json!(COMPANY_BEASTS), &t["companyBeasts"], "beasts");
    check(&json!(HAZARD.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()), &t["hazard"], "hazard");
    check(&json!(ROAD_HAZARD.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()), &t["roadHazard"], "road hazard");
}

// ─── THE CENSUS ───────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn census_matches_the_js() {
    let w = world();
    let c = must("census.json");
    let towns: Vec<LwTown> = arr(&c["towns"]).iter().map(|t| town_of_row(&t["town"])).collect();
    for (t, case) in towns.iter().zip(arr(&c["towns"])) {
        let what = &t.name.clone().unwrap_or_default();
        let buildings = buildings_of(&case["buildings"]);
        let opens = case["opens"].as_array().map(|_| nums(&case["opens"]));
        let got: Vec<Value> = town_census(&w, t, &buildings, opens.as_deref()).iter().map(res_row).collect();
        check(&json!(got), &case["census"], &format!("townCensus {what}"));
        let roster = traveller_roster(&w, t);
        check(&json!(roster.list.iter().map(|r| r.id.clone()).collect::<Vec<_>>()), &case["roster"], "roster");
        assert_eq!(roster.wide_from, n(&case["wideFrom"]), "{what}");
        check(&json!(watch_roster(&w, t).iter().map(|r| r.id.clone()).collect::<Vec<_>>()), &case["watch"], "watch");
        let (q1, q2) = (nums(&case["q1"]), nums(&case["q2"]));
        let own: Vec<f64> =
            opens.clone().unwrap_or_default().into_iter().filter(|k| !q1.contains(k) && !q2.contains(k)).collect();
        let got: Vec<Value> = quarter_census(&w, t, &buildings, &[own, q1, q2]).iter().map(res_row).collect();
        check(&json!(got), &case["quarter"], &format!("quarterCensus {what}"));
        let counts = json!([
            traveller_counts(t).to_vec(),
            road_counts(t).to_vec(),
            more_counts(t).to_vec(),
            wide_counts(t).to_vec()
        ]);
        check(&counts, &case["counts"], "counts");
        assert_eq!(census_max_of(t), n(&case["max"]), "{what}");
        assert_eq!(house_crowd_of(t), n(&case["crowd"]), "{what}");
        assert_eq!(watch_shift_size(t), n(&case["shift"]), "{what}");
        assert_eq!(watch_extra_of(t), n(&case["extra"]), "{what}");
        assert_eq!(town_watch_count(t), n(&case["watchCount"]), "{what}");
    }
    for m in arr(&c["mints"]) {
        let t = &towns[n(&m["town"]) as usize];
        let at = &m["at"];
        let at =
            MintAt { home: on(&at["home"]), work: on(&at["work"]), faction: on(&at["faction"]), gen: on(&at["gen"]) };
        let slot = n(&arr(&m["out"])[2]);
        let got = mint_resident(&w, t, st(&m["roll"]).chars().next().unwrap(), slot, st(&m["job"]), at);
        check(&res_row(&got), &m["out"], "mintResident");
    }
    for c in arr(&c["names"]) {
        let got = resident_name(&w, n(&c["seed"]), n(&c["bank"]) as i32, n(&c["gender"]) as i32);
        assert_eq!(got, st(&c["name"]), "{c}");
    }
    let roster = traveller_roster(&w, &towns[1]);
    let wide: Vec<bool> = [0.0, 3.0, 40.0].iter().map(|s| is_wide_place(*s, Some(&roster))).collect();
    check(&json!(wide), &c["isWide"], "isWidePlace");
}

// ─── THE PLACES ───────────────────────────────────────────────────────────────────────────────────────────────────────

struct Built {
    nav: Nav,
    doors: Vec<Door>,
    buildings: Vec<PlaceBuilding>,
    places: Places,
}

fn build(case: &Value) -> Built {
    let width = n(&case["width"]) as usize;
    let height = n(&case["height"]) as usize;
    let walk = st(&case["walk"]).bytes().map(|b| b == b'1').collect();
    let nav = Nav { width, height, walk };
    let doors: Vec<Door> = arr(&case["doors"])
        .iter()
        .map(|d| Door { key: n(&d[0]), x: n(&d[1]), z: n(&d[2]), nx: n(&d[3]), nz: n(&d[4]) })
        .collect();
    let buildings: Vec<PlaceBuilding> = arr(&case["buildings"])
        .iter()
        .map(|b| PlaceBuilding { key: n(&b[0]), kind: n(&b[1]), faction_id: on(&b[2]) })
        .collect();
    let o = PlacesOptions { quarters: case["quarters"].as_bool().unwrap(), ..PlacesOptions::default() };
    let places = town_places(&nav, &doors, &buildings, o);
    Built { nav, doors, buildings, places }
}

fn net_hash(net: &[i32]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &v in net {
        h ^= (v & 0xffff) as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h
}

fn spot_row(s: &Spot) -> Value {
    json!([s.key, s.kind, s.cell, s.x, s.z, s.yaw, jo(s.building), s.side.map(|c| c.to_string())])
}

fn places_row(p: &Places) -> Value {
    let list = |l: &[SpotId]| json!(l.iter().map(|s| spot_row(p.spot(*s))).collect::<Vec<_>>());
    json!({
        "doors": p.doors.iter().map(|(k, s)| json!([k, spot_row(p.spot(*s))])).collect::<Vec<_>>(),
        "square": p.square.map_or(Value::Null, |s| spot_row(p.spot(s))),
        "squares": list(&p.squares),
        "corners": list(&p.corners),
        "social": list(&p.social),
        "market": list(&p.market),
        "dock": list(&p.dock),
        "exits": list(&p.exits),
        "netId": p.net_id,
        "net": net_hash(&p.net),
        "quarters": p.quarters.as_ref().map_or(Value::Null, |q| json!(q.iter().map(places_row).collect::<Vec<_>>())),
        "quarterAt": p.quarters.as_ref().map_or(Value::Null, |_| json!(p.doors.iter().map(|(_, s)| p.quarter_at(p.spot(*s).cell)).collect::<Vec<_>>())),
    })
}

fn sref(p: &Places, s: Option<SpotId>) -> Value {
    s.map_or(Value::Null, |s| json!(format!("{}:{}", p.spot(s).kind, p.spot(s).key)))
}

/// The spot a fixture's `kind:key` names.
fn spot_of(p: &Places, v: &Value) -> Option<SpotId> {
    let r = v.as_str()?;
    let found = (0..p.spots.len()).find(|&i| format!("{}:{}", p.spots[i].kind, p.spots[i].key) == r);
    Some(found.unwrap_or_else(|| panic!("no spot {r}")))
}

#[test]
fn places_match_the_js() {
    for (i, case) in arr(&must("places.json")).iter().enumerate() {
        let b = build(case);
        let p = &b.places;
        check(&places_row(p), &case["places"], &format!("places {i}"));
        let streets = street_net(&b.nav);
        check(
            &json!({ "id": streets.id, "size": streets.size, "hash": net_hash(&streets.label) }),
            &case["streets"],
            "streets",
        );
        let street = street_geometry(&b.nav, p, STAND_REACH_M);
        for pr in arr(&case["probes"]) {
            let (ax, az, bx, bz) = (n(&pr[0]), n(&pr[1]), n(&pr[2]), n(&pr[3]));
            let got = json!([
                ax,
                az,
                bx,
                bz,
                street.holds(ax, az),
                street.reach(ax, az, bx, bz),
                street.clear(ax, az, bx, bz)
            ]);
            check(&got, pr, "street");
        }
        for br in arr(&case["berths"]) {
            let (x, z) = (n(&br[0]), n(&br[1]));
            let got = harbour_dock(&b.nav, p, x, z)
                .map_or(json!([null, null, null, null, null, null, null, null]), |s| spot_row(&s));
            check(&got, &br[2], "harbourDock");
        }
        for t in arr(&case["toward"]) {
            check(&sref(p, exit_toward(p, n(&t[0]))), &t[1], "exitToward");
        }
        for t in arr(&case["nearest"]) {
            let c = [n(&t[0][0]) as i64, n(&t[0][1]) as i64];
            check(&sref(p, exit_nearest(p, c)), &t[1], "exitNearest");
        }
        let mut ordered: Vec<Door> = b.doors.iter().copied().filter(|d| d.x.is_finite() && d.z.is_finite()).collect();
        dfo_js::sort_by(&mut ordered, |a, b| {
            [a.key - b.key, a.x - b.x, a.z - b.z].into_iter().find(|d| *d != 0.0 && !d.is_nan()).unwrap_or(0.0)
        });
        check(&json!(quarters_of(&b.nav, &ordered, &streets, p.net_id)), &case["quartersOf"], "quartersOf");
        let _ = &b.buildings;
    }
}

// ─── THE DAY ──────────────────────────────────────────────────────────────────────────────────────────────────────────

fn entry_row(p: &Places, e: &Entry) -> Value {
    let absent = || json!("absent");
    json!([
        e.kind,
        sref(p, e.at),
        e.t0,
        e.t1,
        sref(p, e.from),
        sref(p, e.to),
        e.armed.map_or_else(absent, |a| json!(a)),
        e.duty.map_or_else(absent, |d| json!(d)),
        e.pair.map_or_else(absent, |pr| json!(pr)),
    ])
}

#[test]
fn day_plans_match_the_js() {
    let w = world();
    let place_cases = must("places.json");
    for case in arr(&must("days.json")) {
        let b = build(&arr(&place_cases)[n(&case["spec"]) as usize]);
        let p = &b.places;
        let town = town_of_row(&case["town"]);
        let by_id: HashMap<String, Resident> =
            arr(&case["residents"]).iter().map(res_of_row).map(|r| (r.id.clone(), r)).collect();
        for plan in arr(&case["plans"]) {
            let id = st(&plan["res"]).to_string();
            let res = if let Some(nc) = plan.get("newcomer") {
                let at = MintAt { gen: Some(7.0), home: on(&nc[2]), ..MintAt::default() };
                mint_resident(&w, &town, 't', n(&nc[0]), st(&nc[1]), at)
            } else {
                by_id.get(&id).cloned().unwrap_or_else(|| panic!("no resident {id}"))
            };
            assert_eq!(res.id, id);
            let away: Vec<Away> = arr(&plan["away"])
                .iter()
                .map(|a| Away {
                    t0: n(&a[0]),
                    t1: n(&a[1]),
                    exit: spot_of(p, &a[2]),
                    armed: a[3].as_bool().unwrap(),
                    halt: n(&a[4]),
                })
                .collect();
            let bands: Option<HashMap<String, Option<String>>> = plan["bands"]
                .as_array()
                .map(|l| l.iter().map(|e| (st(&e[0]).to_string(), e[1].as_str().map(String::from))).collect());
            let band_fn = |f: f64| bands.as_ref().and_then(|b| b.get(&number_to_string(f)).cloned().flatten());
            let errands: Vec<Errand> = arr(&plan["errands"])
                .iter()
                .map(|e| Errand { at: spot_of(p, &e[0]), from: n(&e[1]), dur: n(&e[2]) })
                .collect();
            let browse: Vec<SpotId> = arr(&plan["browse"]).iter().filter_map(|s| spot_of(p, s)).collect();
            let o = PlanOptions {
                mpm: n(&plan["mpm"]),
                away: &away,
                visitor: plan["visitor"].as_bool().unwrap(),
                home: spot_of(p, &plan["home"]),
                watch: n(&plan["watch"]),
                band_of: if bands.is_some() { Some(&band_fn) } else { None },
                errands: &errands,
                browse: &browse,
            };
            let day = n(&plan["day"]);
            let got = day_plan(&res, p, day, &o);
            let rows: Vec<Value> = got.iter().map(|e| entry_row(p, e)).collect();
            check(&json!(rows), &plan["plan"], &format!("dayPlan {id} day {day}"));
            let d0 = day * DAY_MIN + DAY_START_MIN;
            let at: Vec<Value> = [d0 + 1.0, d0 + 600.0, d0 + 1439.0]
                .iter()
                .map(|t| json!(entry_at(&got, *t).map_or(-1, |i| i as i64)))
                .collect();
            if !arr(&plan["at"]).is_empty() {
                check(&json!(at), &plan["at"], "entryAt");
            }
        }
        for d in arr(&case["duties"]) {
            let res = by_id[st(&d[0])].clone();
            let duty = watch_duty(&res, p, n(&d[1]), n(&d[2]));
            let got = json!([
                res.id,
                d[1],
                d[2],
                duty.shift,
                duty.company,
                duty.rank,
                duty.kind,
                sref(p, duty.post),
                duty.patrol,
                duty.pair
            ]);
            check(&got, d, "watchDuty");
        }
        for bt in arr(&case["beats"]) {
            let a = arr(&bt[0]);
            let beat = patrol_beat(p, n(&a[0]) as u32, n(&a[1]), n(&a[2]), n(&a[3]), n(&a[4]));
            check(&json!(beat.iter().map(|s| sref(p, Some(*s))).collect::<Vec<_>>()), &bt[1], "patrolBeat");
        }
        for f in arr(&case["favs"]) {
            let res = by_id[st(&f[0])].clone();
            let home = res.home.and_then(|h| p.door(h));
            let fav = favourites(&res, p, home);
            let refs = |l: &[SpotId]| json!(l.iter().map(|s| sref(p, Some(*s))).collect::<Vec<_>>());
            let got = json!([
                res.id,
                refs(&fav.social),
                sref(p, fav.tavern),
                sref(p, fav.temple),
                sref(p, fav.guild),
                sref(p, fav.market),
                refs(&fav.shops),
                sref(p, fav.square),
                sref(p, square_of(&res, p)),
                guild_day(&res, 3.0, 2.0),
                guild_day(&res, -4.0, 3.0),
                guild_day(&res, 10.0, 1.0),
                is_lodger(&res, p, home)
            ]);
            check(&got, f, "favourites");
        }
    }
    let small = must("day_small.json");
    let (a, b) = (Spot { cell: [0, 0], ..spot() }, Spot { cell: [3, 4], ..spot() });
    let c = Spot { cell: [1, 1], ..spot() };
    for r in arr(&small["walk"]) {
        let m = n(&r[0]);
        let got = walk_minutes(Some(&a), Some(&b), m);
        assert!(got == n(&r[1]) || (got.is_nan() && n(&r[1]).is_nan()), "{r}");
        assert_eq!(walk_minutes(Some(&c), Some(&c), m), n(&r[2]));
    }
    for r in arr(&small["classes"]) {
        let cls = on(&r[0]).map(|c| c as i32);
        assert_eq!(is_mage_class(cls), r[1].as_bool().unwrap(), "{r}");
        assert_eq!(is_warrior_class(cls), r[2].as_bool().unwrap(), "{r}");
    }
}

#[test]
fn a_bad_spot_never_panics() {
    let b = build(&arr(&must("places.json"))[0]);
    let mut res = res_of_row(&blank_row());
    let away = [Away { t0: 300.0, t1: 900.0, exit: Some(1 << 40), armed: true, halt: 3.0 }];
    let errands = [Errand { at: Some(1 << 41), from: 700.0, dur: 20.0 }];
    let browse = [1 << 42];
    for job in ["guard", "adventurer", "keeper", "fisher", "nobody"] {
        res.job = job.into();
        res.guard = job == "guard";
        let o = PlanOptions {
            mpm: 60.0,
            away: &away,
            home: Some(1 << 43),
            errands: &errands,
            browse: &browse,
            ..PlanOptions::default()
        };
        assert!(!day_plan(&res, &b.places, 0.0, &o).is_empty());
    }
}

fn spot() -> Spot {
    Spot { key: String::new(), kind: "door", cell: [0, 0], x: 0.0, z: 0.0, yaw: 0.0, building: None, side: None }
}

// ─── COMPANIES, LOOKS, LIVES, KEEPSAKES, PATRONS, PEOPLE, THE FRIEND LINE ─────────────────────────────────────────────

#[test]
fn companies_match_the_js() {
    let w = world();
    let c = must("companies.json");
    let towns: Vec<LwTown> = arr(&must("census.json")["towns"]).iter().map(|t| town_of_row(&t["town"])).collect();
    for case in arr(&c["comps"]) {
        let town = &towns[n(&case["town"]) as usize];
        let roster = traveller_roster(&w, town);
        let list: Vec<Value> = companies_of(&roster)
            .iter()
            .map(|c| {
                let ids: Vec<String> = c.places.iter().map(|p| p.id.clone()).collect();
                json!([c.key, ids, c.name, c.wide, named_in(c, town.name.as_deref().unwrap_or("")).name])
            })
            .collect();
        check(&json!(list), &case["list"], "companiesOf");
        let of: Vec<Value> =
            roster.list.iter().map(|r| company_of_place(r, &roster).map_or(Value::Null, |c| json!(c.key))).collect();
        check(&json!(of), &case["of"], "companyOfPlace");
        let heads: Vec<Value> =
            companies_of(&roster).iter().map(|c| head_of(&c.places).map_or(Value::Null, |h| json!(h.id))).collect();
        check(&json!(heads), &case["heads"], "headOf");
        check(&json!(by_role(&roster.list).iter().map(|r| r.id.clone()).collect::<Vec<_>>()), &case["roles"], "byRole");
    }
    for r in arr(&c["names"]) {
        assert_eq!(company_name(st(&r[0]), st(&r[1]), st(&r[2])), st(&r[3]), "{r}");
    }
    for r in arr(&c["holy"]) {
        let regions: Vec<Option<f64>> = arr(&r[0]).iter().map(on).collect();
        let got = holy_day_of(&regions, n(&r[1]), n(&r[2])).map_or(Value::Null, |h| json!([h.town, h.day, h.id]));
        check(&got, &r[3], "holyDayOf");
    }
    for r in arr(&c["depart"]) {
        assert_eq!(holy_depart_min(n(&r[0]), n(&r[1])), n(&r[2]), "{r}");
    }
    for r in arr(&c["draws"]) {
        let res = Resident { town: n(&r[0]) as u32, slot: n(&r[1]), ..res_of_row(&blank_row()) };
        assert_eq!(holy_draw(&res, n(&r[2])), r[3].as_bool().unwrap(), "{r}");
    }
    for r in arr(&c["roles"]) {
        assert_eq!(role_of(on(&r[0]).map(|c| c as i32)), r[1].as_str(), "{r}");
    }
}

fn blank_row() -> Value {
    json!(["", 0, 0, "h", "", 0, "male", "", 0, 0, 0, false, "", null, null, 1, 0, 0, 0, null, 1, 0, null])
}

#[test]
fn looks_match_the_js() {
    let c = must("looks.json");
    for r in arr(&c["cls"]) {
        let got = town_class_of(st(&r[0]), st(&r[1]), on(&r[2]).map(|c| c as i32), on(&r[3]));
        assert_eq!(got, on(&r[4]).map(|c| c as i32), "{r}");
    }
    for r in arr(&c["still"]) {
        let got = still_role_of(st(&r[0]), on(&r[1]), r[2].as_str(), on(&r[3]));
        assert_eq!(got, r[4].as_str(), "{r}");
    }
    for r in arr(&c["flats"]) {
        let got = still_flat_of(st(&r[0]), st(&r[1]), st(&r[2]));
        check(&got.map_or(Value::Null, |(a, rec)| json!({"archive": a, "record": rec})), &r[3], "stillFlatOf");
    }
}

#[test]
fn lives_match_the_js() {
    let c = must("lives.json");
    for case in arr(&c["cases"]) {
        let r = &case["res"];
        let res = Slot { id: st(&r["id"]), town: n(&r["town"]), slot: n(&r["slot"]), job: st(&r["job"]) };
        let turns = case["turns"].as_object().map(|t| {
            let set = |k: &str| arr(&t[k]).iter().map(|v| st(v).to_string()).collect::<HashSet<_>>();
            let map = |k: &str| arr(&t[k]).iter().map(|v| (st(&v[0]).to_string(), n(&v[1]))).collect::<HashMap<_, _>>();
            Turns {
                spared: set("spared"),
                fallen: set("fallen"),
                slain: map("slain"),
                died: map("died"),
                killed: map("killed"),
            }
        });
        for (k, want) in arr(&case["out"]).iter().enumerate() {
            let k = k as f64;
            let pa = place_at(&res, k, turns.as_ref());
            let got = json!([
                pa.vacant,
                jo(pa.holder),
                pa.dies,
                pa.diced,
                jo(pa.since),
                jo(pa.hand),
                fate_hits(&res, k, turns.as_ref()),
                death_counted(&res, k, turns.as_ref())
            ]);
            check(&got, want, &format!("placeAt {} {k}", res.id));
        }
    }
    for r in arr(&c["keys"]) {
        assert_eq!(place_key_of(st(&r[0])), st(&r[1]), "{r}");
    }
}

#[test]
fn keepsakes_match_the_js() {
    let c = must("keepsake.json");
    for r in arr(&c["minted"]) {
        let k = mint_keepsake(st(&r[0]), st(&r[1]), n(&r[2]), on(&r[3]));
        let lk = &k.living_keepsake;
        let got = json!({
            "group": k.group, "templateIndex": k.template_index, "material": k.material, "flags": k.flags,
            "variant": k.variant, "message": k.message, "stackCount": k.stack_count, "name": k.name, "value": k.value,
            "maxCondition": k.max_condition, "currentCondition": k.current_condition,
            "livingKeepsake": { "id": lk.id, "name": lk.name, "town": lk.town, "home": jo(lk.home) },
        });
        check(&got, &r[4], "mintKeepsake");
    }
    for r in arr(&c["found"]) {
        let items: Vec<CarriedItem> = arr(&r[0])
            .iter()
            .map(|it| CarriedItem {
                template_index: n(&it[0]),
                living_keepsake: it[1].as_array().map(|l| LivingKeepsake {
                    id: st(&l[0]).into(),
                    name: st(&l[1]).into(),
                    town: n(&l[2]) as u32,
                    home: on(&l[3]),
                }),
            })
            .collect();
        let homes = r[4].as_object().cloned();
        let home_of = |id: &str| homes.as_ref().and_then(|h| h.get(id)).and_then(|v| v.as_f64());
        let f: Option<HomeOf> = if homes.is_some() { Some(&home_of) } else { None };
        let got = keepsake_for(&items, n(&r[1]), on(&r[2]), st(&r[3]), f);
        assert_eq!(got.map(|i| i as f64), on(&r[5]), "{r}");
    }
}

#[test]
fn patrons_match_the_js() {
    let c = must("patrons.json");
    let residents: Vec<Resident> = arr(&c["residents"]).iter().map(res_of_row).collect();
    let told: Vec<Told> =
        arr(&c["told"]).iter().map(|v| Told { door: n(&v["door"]), t: n(&v["t"]), seed: n(&v["seed"]) }).collect();
    for v in arr(&c["visits"]) {
        let got: Vec<Value> = patron_visits(&told, n(&v[0]), &residents)
            .iter()
            .map(|x| json!({"resId": x.res_id, "door": x.door, "from": x.from, "dur": x.dur}))
            .collect();
        check(&json!(got), &v[1], "patronVisits");
    }
    let ofs: Vec<Value> =
        told.iter().map(|v| patron_of(v.seed, &residents).map_or(Value::Null, |i| json!(residents[i].id))).collect();
    check(&json!(ofs), &c["ofs"], "patronOf");
    for r in arr(&c["words"]) {
        assert_eq!(patron_words(r[0].as_str(), st(&r[1])), st(&r[2]), "{r}");
    }
    assert!(patron_of(5.0, &[]).is_none());
}

#[test]
fn people_match_the_js() {
    let w = world();
    let c = must("people.json");
    let towns: Vec<LwTown> = arr(&must("census.json")["towns"]).iter().map(|t| town_of_row(&t["town"])).collect();
    let town_of = |map: f64| towns.iter().find(|t| f64::from(dfo_society::town_js::u32_of(t.map_id)) == map).cloned();
    for m in arr(&c["minted"]) {
        let got = resident_of_id(&w, st(&m[0]), &town_of).map_or(Value::Null, |r| res_row(&r));
        check(&got, &m[1], "residentOfId");
    }
    let regards: HashMap<String, f64> = arr(&c["regards"]).iter().map(|r| (st(&r[0]).to_string(), n(&r[1]))).collect();
    let entries: Vec<(String, f64)> = arr(&c["entries"]).iter().map(|e| (st(&e[0]).to_string(), n(&e[1]))).collect();
    let pairs = |k: &str| arr(&c[k]).iter().map(|e| (st(&e[0]).to_string(), st(&e[1]).to_string())).collect::<Vec<_>>();
    let (died, slain) = (pairs("died"), pairs("slain"));
    let regard = |id: &str, _day: f64| regards[id];
    let rel = Known { entries: &entries, regard: &regard, died: &died, slain: &slain };
    let page = people_page(&w, &rel, 20.0, &town_of);
    let rows = |l: &[PersonRow]| {
        json!(l
            .iter()
            .map(|p| json!([p.id, p.name, p.town, p.standing, p.regard, p.days, p.fate, p.words, p.company]))
            .collect::<Vec<_>>())
    };
    let comps: Vec<Value> =
        page.companies.iter().map(|c| json!({"name": c.name, "town": c.town, "members": c.members})).collect();
    let got = json!({"friends": rows(&page.friends), "enemies": rows(&page.enemies), "known": rows(&page.known), "companies": comps});
    check(&got, &c["page"], "peoplePage");
    for b in arr(&c["badges"]) {
        let got = regard_badge(n(&b[0]), st(&b[1])).map_or(
            Value::Null,
            |x| json!({"standing": x.standing, "label": x.label, "value": x.value, "share": x.share, "words": x.words}),
        );
        check(&got, &b[2], &format!("regardBadge {b}"));
    }
    for r in arr(&c["words"]) {
        assert_eq!(person_words(r[0].as_str(), st(&r[1]), n(&r[2])), st(&r[3]), "{r}");
    }
    let ids: Vec<String> = arr(&c["ids"]).iter().take(30).map(|v| st(v).to_string()).collect();
    let cards = friend_cards(&w, &ids, &town_of, &|r: &Resident| r.slot % 3.0 == 0.0);
    check(&json!(cards.iter().map(|c| json!([c.name, c.court])).collect::<Vec<_>>()), &c["cards"], "friendCards");
    for l in arr(&c["lines"]) {
        assert_eq!(friend_line(st(&l[0]), l[1].as_bool().unwrap(), &|_| None), st(&l[2]), "{l}");
    }
}
