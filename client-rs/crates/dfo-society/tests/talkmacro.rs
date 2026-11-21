//! The talk system's macros, sessions, world reads and building directory against the JS: every case in
//! conformance/fixtures/society_talkmacro. Run `node conformance/society_talkmacro.fixture.mjs` first (the fixtures
//! are written by the JS, not kept in git).
//!
//! The JS cases run against stub contexts whose answers and calls are written down; the stubs here answer the same
//! way and log the same calls, so each macro's words and the calls it made are both held to the JS.

use dfo_sheet::dfrandom::DfRandom;
use dfo_sheet::js::number_to_string;
use dfo_society::talk_buildings::*;
use dfo_society::talk_macros::*;
use dfo_society::talk_session::*;
use dfo_society::talk_text::{TextRecords, TextToken};
use dfo_society::talk_world::*;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::PathBuf;

fn must(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_talkmacro").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|_| {
        panic!("{name} missing: run `node conformance/society_talkmacro.fixture.mjs` in client-rs first")
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the name of one JSON cannot carry.
fn n(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "NaN" => f64::NAN,
        v => v.as_f64().unwrap_or_else(|| panic!("not a number: {v}")),
    }
}

fn i(v: &Value) -> i64 {
    n(v) as i64
}

/// A JS string that may be null or undefined (`"__u"` in the talk cases).
fn os(v: &Value) -> Option<String> {
    v.as_str().filter(|s| *s != "__u").map(String::from)
}

fn absent(v: &Value) -> bool {
    v.is_null() || v.as_str() == Some("__u")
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

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or_default().to_string()).collect()).unwrap_or_default()
}

// ─── THE GLOBALS ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// The world's global rows as the JS answered them.
struct Globals<'a>(&'a Map<String, Value>);
impl MacroGlobals for Globals<'_> {
    fn global(&mut self, symbol: &str) -> Option<String> {
        let v = self.0.get(symbol).unwrap_or_else(|| panic!("no global answer for {symbol}"));
        v.as_str().filter(|s| *s != format!("{symbol}[nullMCP]")).map(String::from)
    }
}

// ─── THE TABLE ────────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn the_table_is_the_js_table() {
    let t = must("talk.json");
    let symbols = strs(&t["symbols"]);
    assert_eq!(symbols.len(), MACRO_TABLE.len());
    for ((sym, row), js) in MACRO_TABLE.iter().zip(&symbols) {
        assert_eq!(sym, js);
        let probe = t["table"].as_array().unwrap().iter().find(|r| r[0] == *sym).unwrap();
        let kind = t["rowOf"][sym].as_str().unwrap();
        match row {
            Row::Null => assert_eq!(kind, "null", "{sym}"),
            Row::Title => assert_eq!(kind, "title", "{sym}"),
            Row::World => assert_eq!(kind, "world", "{sym}"),
            // the probe's source answered every method by its name, capitalised where the row capitalises
            Row::Source(method, cap) => {
                assert_eq!(kind, "source", "{sym}");
                assert_eq!(probe[1].as_str(), Some(*method), "{sym}");
                assert_eq!(probe[2].as_str().unwrap().starts_with('X'), *cap, "{sym}");
            }
        }
    }
    assert_eq!(strs(&t["talkMacros"]), TALK_MACROS.to_vec());
    assert_eq!(strs(&t["methods"]), TALK_SOURCE_METHODS.to_vec());
    assert_eq!(i(&t["oathBase"]), OATH_BASE_TEXT_ID);
}

// ─── THE TALK PARTNER ─────────────────────────────────────────────────────────────────────────────────────────────────

const FACTION_RACE: [(&str, i64); 8] = [
    ("Nord", 0),
    ("Khajiit", 1),
    ("Redguard", 2),
    ("Breton", 3),
    ("Argonian", 4),
    ("WoodElf", 5),
    ("HighElf", 6),
    ("DarkElf", 7),
];

/// One talk case's partner, pipeline and session, as the fixture's JS stubs answer.
struct Stub {
    c: Value,
    hooks_gender: Option<String>,
    session: Option<TalkSessionView>,
    log: Vec<String>,
    fn_count: u32,
    rfn_count: u32,
}

impl Stub {
    fn new(c: &Value, hooks_gender: Option<String>) -> Self {
        let s = &c["session"];
        let session = (!s.is_null()).then(|| TalkSessionView {
            npc_race: os(&s["npcRace"]),
            questor_name: os(&s["questorName"]),
            questor_location: os(&s["questorLocation"]),
            reaction_to_player: (!absent(&s["reaction"])).then(|| n(&s["reaction"])),
            name_npc: os(&s["nameNPC"]),
        });
        Stub { c: c.clone(), hooks_gender, session, log: Vec::new(), fn_count: 0, rfn_count: 0 }
    }
    fn p(&self) -> &Value {
        &self.c["pipeline"]
    }
    fn seam(&self, k: &str) -> &Value {
        &self.c["seams"][k]
    }
    fn v(&self, tag: &str) -> Option<String> {
        (self.p()["nulls"] != true).then(|| tag.to_string())
    }
    fn logged(&mut self, entry: &str, tag: &str) -> Option<String> {
        self.log.push(entry.to_string());
        self.v(tag)
    }
}

impl TalkPipeline for Stub {
    fn current_item(&self) -> Option<QuestionItem> {
        let item = &self.p()["item"];
        (!item.is_null()).then(|| QuestionItem {
            question_type: (!absent(&item["questionType"])).then(|| i(&item["questionType"])),
            caption: os(&item["caption"]),
        })
    }
    fn greeting_name_npc(&self) -> Option<String> {
        os(&self.p()["greeting"])
    }
    fn key_subject_location_compass_direction(&mut self) -> Option<String> {
        self.logged("compass", "north")
    }
    fn key_subject_building_hint(&mut self) -> Option<String> {
        self.logged("buildingHint", "bh")
    }
    fn key_subject_person_hint(&mut self) -> Option<String> {
        self.logged("personHint", "ph")
    }
    fn dialog_hint(&mut self) -> Option<String> {
        self.logged("dialogHint", "dh")
    }
    fn dialog_hint2(&mut self) -> Option<String> {
        self.logged("dialogHint2", "dh2")
    }
    fn organization_info(&mut self) -> Option<String> {
        self.logged("orgInfo", "org")
    }
    fn key_subject_type(&self) -> Option<String> {
        os(&self.p()["keyType"])
    }
    fn key_subject(&self) -> Option<String> {
        os(&self.p()["keySubject"])
    }
    fn work_string(&mut self) -> Option<String> {
        self.logged("work", "work")
    }
    fn mark_location_on_map(&self) -> bool {
        self.p()["mark"] == true
    }
    fn mark_key_subject_location_on_map(&mut self) {
        self.log.push("mark".into());
    }
    fn location_of_regional_building(&self) -> Option<String> {
        os(&self.p()["regional"])
    }
    fn honoric(&mut self, g: &str) -> Option<String> {
        self.logged(&format!("honoric:{g}"), &format!("hon:{g}"))
    }
    fn pc_greeting_or_follow_up_text(&mut self, tone: f64, reaction: f64, name: &str) -> Option<String> {
        let t = format!("pcg:{}:{}:{name}", number_to_string(tone), number_to_string(reaction));
        self.logged(&t, &t)
    }
}

impl TalkContext for Stub {
    fn pipeline(&mut self) -> Option<&mut dyn TalkPipeline> {
        if self.p().is_null() {
            None
        } else {
            Some(self)
        }
    }
    fn session(&self) -> Option<&TalkSessionView> {
        self.session.as_ref()
    }
    fn full_name(&mut self, gender: &str) -> Option<String> {
        if self.seam("fullName") != true {
            return None;
        }
        self.log.push(format!("fullName:{gender}"));
        self.fn_count += 1;
        Some(format!("{gender}-name#{}", self.fn_count))
    }
    fn random_full_name(&mut self) -> Option<String> {
        if self.seam("randomFullName") != true {
            return None;
        }
        self.log.push("randomFullName".into());
        self.rfn_count += 1;
        Some(format!("stranger#{}", self.rfn_count))
    }
    fn random_text(&mut self, id: i64) -> Option<String> {
        if self.seam("randomText") != true {
            return None;
        }
        self.log.push(format!("randomText:{id}"));
        Some(format!("text:{id}"))
    }
    fn localized_text(&self, key: &str) -> Option<String> {
        (*self.seam("localizedText") == true && key.starts_with("pronounH")).then(|| format!("L:{key}"))
    }
    fn race_of_current_region(&self) -> Option<String> {
        os(self.seam("raceOfCurrentRegion"))
    }
    fn faction_race_id(&mut self, race: Option<&str>) -> Option<i64> {
        if self.seam("factionRaceId") != true {
            return None;
        }
        self.log.push(format!("factionRaceId:{}", race.unwrap_or("null")));
        FACTION_RACE.iter().find(|(k, _)| Some(*k) == race).map(|(_, v)| *v)
    }
    fn bump_seed(&mut self, delta: i64) {
        if self.seam("bumpSeed") == true {
            self.log.push(format!("bump:{delta}"));
        }
    }
    fn questor_gender(&self) -> Option<i64> {
        let g = self.seam("questorGender");
        (!absent(g)).then(|| i(g))
    }
    fn player_gender(&self) -> Option<String> {
        os(self.seam("playerGender")).or_else(|| self.hooks_gender.clone())
    }
    fn tone_index(&self) -> Option<f64> {
        let t = self.seam("toneIndex");
        (!absent(t)).then(|| n(t))
    }
}

struct Records(Vec<TextToken>);
impl TextRecords for Records {
    fn random_tokens(&self, _record: i64) -> Option<Vec<TextToken>> {
        Some(self.0.clone())
    }
}

fn tokens(v: &Value) -> Vec<Option<String>> {
    v.as_array().unwrap().iter().map(|t| t.as_str().map(String::from)).collect()
}

#[test]
fn talk_macros_match_the_js() {
    let t = must("talk.json");
    let globals: Vec<&Map<String, Value>> =
        t["globals"].as_array().unwrap().iter().map(|g| g.as_object().unwrap()).collect();
    let hooks_gender: Vec<Option<String>> = t["hooksGender"].as_array().unwrap().iter().map(os).collect();
    let mut checked = 0;
    for (ci, case) in t["cases"].as_array().unwrap().iter().enumerate() {
        let c = &case["c"];
        let h = i(&c["hooks"]) as usize;
        let mut stub = Stub::new(c, hooks_gender[h].clone());
        // a mounted pipeline gives a host with no world an empty one, which some global rows answer from
        let gv = if h == 1 && !c["pipeline"].is_null() { 2 } else { h };
        let mut g = Globals(globals[gv]);
        for v in case["values"].as_array().unwrap() {
            let sym = v[0].as_str().unwrap();
            stub.log.clear();
            let got = talk_macro_value(sym, &mut stub, &mut g);
            assert_eq!(Some(got.as_str()), v[1].as_str(), "case {ci} {sym}");
            assert_eq!(stub.log, strs(&v[2]), "case {ci} {sym} calls");
            checked += 1;
        }
        let src = ["%fn met %fn and %mn|s %g3 %2com. %G said \"%oth\"", "%key|s %loc, %hnt? %di"];
        let toks: Vec<TextToken> =
            src.iter().map(|s| TextToken { text: Some(s.to_string()) }).chain([TextToken { text: None }]).collect();
        stub.log.clear();
        let mut walk = toks.clone();
        expand_talk_tokens(&mut walk, &mut stub, &mut g);
        let walked: Vec<Option<String>> = walk.into_iter().map(|t| t.text).collect();
        assert_eq!(walked, tokens(&case["walk"][0]), "case {ci} walk");
        assert_eq!(stub.log, strs(&case["walk"][1]), "case {ci} walk calls");
        stub.log.clear();
        let boxed: Vec<Option<String>> =
            expand_message_box_tokens(&toks, &mut stub, &mut g).into_iter().map(|t| t.text).collect();
        assert_eq!(boxed, tokens(&case["box"][0]), "case {ci} box");
        assert_eq!(stub.log, strs(&case["box"][1]), "case {ci} box calls");
        stub.log.clear();
        let rec = Records(vec![
            TextToken { text: Some("%n says 7".into()) },
            TextToken { text: Some(String::new()) },
            TextToken { text: Some(" %pqn at %pqp %2com.".into()) },
        ]);
        let said = expand_talk_record(&rec, 7, &mut stub, &mut g);
        assert_eq!(said, case["record"][0].as_str().unwrap(), "case {ci} record");
        assert_eq!(stub.log, strs(&case["record"][1]), "case {ci} record calls");
    }
    assert!(checked > 5000, "{checked}");
}

#[test]
fn attribute_boxes_match_the_js() {
    let s = must("session.json");
    for (k, case) in s["statRows"].as_array().unwrap().iter().enumerate() {
        let rows = strs(&case["rows"]);
        let live = case["live"].as_object().unwrap();
        let mut g = Globals(case["globals"].as_object().unwrap());
        let got = stat_description_rows(&rows, Some(|stat: &str| n(&live[stat])), &mut g);
        assert_eq!(got, strs(&case["out"]), "box {k}");
    }
    let none = stat_description_rows(&["%str".to_string()], None::<fn(&str) -> f64>, &mut NoGlobals);
    assert_eq!(none, strs(&s["statNone"]));
}

// ─── THE SESSION ──────────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn session_matches_the_js() {
    let s = must("session.json");
    let t = must("talk.json");
    let globals: Vec<&Map<String, Value>> =
        t["globals"].as_array().unwrap().iter().map(|g| g.as_object().unwrap()).collect();
    for g in s["greetings"].as_array().unwrap() {
        assert_eq!(greeting_text_id(n(&g[0])), i(&g[1]), "{g}");
    }
    for f in s["firsts"].as_array().unwrap() {
        assert_eq!(first_name(f[0].as_str().unwrap()), f[1].as_str().unwrap());
    }
    for r in s["races"].as_array().unwrap() {
        assert_eq!(race_display_name(r[0].as_str()), r[1].as_str().unwrap(), "{r}");
    }
    for o in s["oaths"].as_array().unwrap() {
        assert_eq!(oath_text_id(o[0].as_str().unwrap()), i(&o[1]));
    }
    for h in s["honorifics"].as_array().unwrap() {
        assert_eq!(honorific_of(h[0].as_str().unwrap()), h[1].as_str().unwrap());
    }
    for (k, v) in s["raceIndex"].as_object().unwrap() {
        assert!(OATH_RACE_INDEX.contains(&(k.as_str(), i(v))), "{k}");
    }
    assert_eq!(s["raceIndex"].as_object().unwrap().len(), OATH_RACE_INDEX.len());

    for (k, e) in s["expand"].as_array().unwrap().iter().enumerate() {
        let mut world = (!e["world"].is_null()).then(|| Globals(globals[i(&e["world"]) as usize]));
        let text = e["text"].as_str().unwrap();
        let a = &e["a"];
        let (pn, oath, city) =
            (a["playerName"].as_str().unwrap(), a["oath"].as_str().unwrap(), a["cityName"].as_str().unwrap());
        let got = expand_macros(text, pn, oath, city, world.as_mut().map(|g| g as &mut dyn MacroGlobals));
        assert_eq!(got, e["macros"].as_str().unwrap(), "expand {k}");
        let b = &e["answer"];
        let mut v = AnswerValues {
            player_name: pn.into(),
            oath: oath.into(),
            city_name: city.into(),
            hint: b["hint"].as_str().unwrap().into(),
            key: b["key"].as_str().unwrap().into(),
            ..AnswerValues::default()
        };
        if let Some(h) = b["honorific"].as_str() {
            v.honorific = h.into();
        }
        if let Some(r) = b["race"].as_str() {
            v.race = r.into();
        }
        let names = b["names"].as_str().unwrap();
        let (mut fc, mut mc) = (0, 0);
        let mut female = || -> Option<String> {
            (names == "fn").then(|| {
                fc += 1;
                format!("F{fc}")
            })
        };
        let mut male = || -> Option<String> {
            (names == "fn").then(|| {
                mc += 1;
                format!("M{mc}")
            })
        };
        let (f, m): (NameDraw, NameDraw) =
            if names == "none" { (None, None) } else { (Some(&mut female), Some(&mut male)) };
        let got = expand_answer_record(text, &v, f, m, world.as_mut().map(|g| g as &mut dyn MacroGlobals));
        assert_eq!(got, e["record"].as_str().unwrap(), "answer {k}");
    }

    for (k, m) in s["mobile"].as_array().unwrap().iter().enumerate() {
        let mut world = (!m["world"].is_null()).then(|| Globals(globals[i(&m["world"]) as usize]));
        let variants = m["variants"].as_object().unwrap();
        let rolls: Vec<f64> = m["rolls"].as_array().unwrap().iter().map(n).collect();
        let mut at = 0;
        let a = &m["args"];
        let r = start_mobile_talk(
            n(&a["reaction"]),
            |id| variants.get(&id.to_string()).map(strs),
            a["playerName"].as_str().unwrap(),
            a["npcRace"].as_str().unwrap(),
            a["cityName"].as_str().unwrap(),
            || {
                at += 1;
                rolls[at - 1]
            },
            world.as_mut().map(|g| g as &mut dyn MacroGlobals),
        );
        let want = &m["r"];
        assert_eq!(r.refused, want["refused"] == true, "mobile {k}");
        assert_eq!(r.text_id, i(&want["textId"]), "mobile {k}");
        assert_eq!(r.text, want["text"].as_str().unwrap(), "mobile {k}");
        assert_eq!(at, rolls.len(), "mobile {k} rolls");
    }
}

// ─── THE WORLD ────────────────────────────────────────────────────────────────────────────────────────────────────────

fn faction(v: &Value) -> Faction {
    Faction {
        id: i(&v["id"]),
        name: v["name"].as_str().unwrap().into(),
        kind: i(&v["type"]),
        region: i(&v["region"]),
        sgroup: i(&v["sgroup"]),
        ggroup: i(&v["ggroup"]),
        rep: n(&v["rep"]),
        children: v["children"].as_array().unwrap().iter().map(i).collect(),
        ruler: i(&v["ruler"]),
        race: i(&v["race"]),
        ruler_name_seed: n(&v["rulerNameSeed"]) as u32,
    }
}

fn nums(v: &Value) -> Option<Vec<f64>> {
    v.as_array().map(|a| a.iter().map(n).collect())
}

struct Names<'a>(&'a Map<String, Value>);
impl NameBank for Names<'_> {
    fn full_name(&mut self, rng: &mut DfRandom, race: Option<&str>, gender: i64) -> String {
        let key = format!("{}/{gender}/{}", race.unwrap_or("null"), rng.seed);
        self.0.get(&key).and_then(|v| v.as_str()).unwrap_or_else(|| panic!("no name {key}")).to_string()
    }
}

struct Maps {
    politic: Option<i64>,
    regions: HashMap<i64, RegionMap>,
}
impl MapsReader for Maps {
    fn politic_index(&self, _x: i64, _y: i64) -> Option<i64> {
        self.politic
    }
    fn region(&self, region: i64) -> Option<&RegionMap> {
        self.regions.get(&region)
    }
}

struct Thief {
    skill: f64,
    level: f64,
    suppress: bool,
    calls: Vec<String>,
    gold: i64,
    crime: Option<i64>,
}
impl PickpocketPlayer for Thief {
    fn tally_pickpocket(&mut self) {
        self.calls.push("tally".into());
    }
    fn pickpocket_skill(&self) -> f64 {
        self.skill
    }
    fn level(&self) -> f64 {
        self.level
    }
    fn add_gold(&mut self, gold: i64) {
        self.gold += gold;
    }
    fn tally_thieving(&mut self) {
        self.calls.push("thieving".into());
    }
    fn suppress_crime(&self) -> bool {
        self.suppress
    }
    fn commit_pickpocketing(&mut self) {
        self.crime = Some(CRIME_PICKPOCKETING);
    }
}

#[test]
fn world_reads_match_the_js() {
    let w = must("world.json");
    assert_eq!(i(&w["regionCount"]), REGION_COUNT);
    assert_eq!(i(&w["nothing"]), FOUND_NOTHING_VALUABLE_TEXT_ID);
    let factions: Vec<Faction> = w["factions"].as_array().unwrap().iter().map(faction).collect();
    for f in w["finds"].as_array().unwrap() {
        let q = &f["f"];
        let filter = FactionFilter {
            kind: i(&q["type"]),
            social_group: i(&q["socialGroup"]),
            guild_group: i(&q["guildGroup"]),
            region: i(&q["region"]),
        };
        let ids: Vec<i64> = find_factions(&factions, filter).iter().map(|x| x.id).collect();
        assert_eq!(json!(ids), f["ids"], "{q}");
        let one = find_faction_by_type_and_region(&factions, filter.kind, filter.region).map(|x| x.id);
        assert_eq!(json!(one), f["one"], "{q}");
    }
    for r in w["regions"].as_array().unwrap() {
        assert_eq!(json!(people_of_region(&factions, i(&r[0])).map(|x| x.id)), r[1], "{r}");
        assert_eq!(json!(court_of_region(&factions, i(&r[0])).map(|x| x.id)), r[2], "{r}");
    }
    for r in w["reactions"].as_array().unwrap() {
        let p = &r["p"];
        let mut player = ReactionPlayer {
            biography_reaction_mod: p.get("biographyReactionMod").map(n),
            reaction_mods: p.get("reactionMods").and_then(nums),
            sgroup_reputations: p.get("sGroupReputations").and_then(nums),
            dress_temple: p.get("_dressStanding").map(|d| n(&d["temple"])),
        };
        let f = factions.iter().find(|f| f.id == i(&r["f"])).unwrap();
        assert_eq!(reaction_to_player(f, &mut player), n(&r["r"]), "{r}");
        assert_eq!(player.reaction_mods, nums(&r["after"][0]));
        assert_eq!(player.sgroup_reputations, nums(&r["after"][1]));
    }
    let names = w["nameTable"].as_object().unwrap();
    for l in w["lords"].as_array().unwrap() {
        let mut rng = DfRandom::default();
        let got = lord_name_for_faction(&factions, i(&l["id"]), l["old"] == true, &mut rng, &mut Names(names));
        assert_eq!(got, l["name"].as_str().unwrap(), "{l}");
    }
    let regions = w["mapRegions"].as_object().unwrap();
    for (k, c) in w["compass"].as_array().unwrap().iter().enumerate() {
        let maps = c["maps"].as_bool().unwrap().then(|| Maps {
            politic: c["politic"].as_i64(),
            regions: regions
                .iter()
                .map(|(r, m)| {
                    let lookup = m["lookup"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| (e[0].as_str().unwrap().to_string(), i(&e[1]) as usize))
                        .collect();
                    let region = RegionMap {
                        map_names: strs(&m["mapNames"]),
                        map_name_lookup: (c["hadLookup"] != false).then_some(lookup),
                        map_table: m["mapTable"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|t| MapRow { longitude: n(&t["longitude"]), latitude: n(&t["latitude"]) })
                            .collect(),
                    };
                    (r.parse().unwrap(), region)
                })
                .collect(),
        });
        let pixel = c["pixel"].as_array().map(|p| (i(&p[0]), i(&p[1])));
        let got =
            location_compass_direction(pixel, maps.as_ref().map(|m| m as &dyn MapsReader), c["name"].as_str().unwrap());
        assert_eq!(got, c["d"].as_str().unwrap(), "compass {k}: {c}");
    }
    for (k, p) in w["picks"].as_array().unwrap().iter().enumerate() {
        let mut thief = Thief {
            skill: n(&p["skill"]),
            level: n(&p["level"]),
            suppress: p["suppress"] == true,
            calls: Vec::new(),
            gold: 0,
            crime: None,
        };
        let rolls: Vec<f64> = p["rolls"].as_array().unwrap().iter().map(n).collect();
        let mut at = 0;
        let told = p["told"].as_object().map(|t| (t["ok"] == true, i(&t["g"])));
        let r = pickpocket(
            &mut thief,
            p["target"].as_f64(),
            || {
                at += 1;
                rolls[at - 1]
            },
            || "You found nothing valuable.".to_string(),
            told,
        );
        let want = &p["r"];
        let got = json!({ "success": r.success, "gold": r.gold, "modal": r.modal, "message": r.message });
        assert!(same(&got, want), "pick {k}: {got} vs {want}");
        assert_eq!(at, rolls.len(), "pick {k} rolls");
        assert_eq!(thief.gold, i(&p["gold"]), "pick {k} gold");
        let thieving = thief.calls.contains(&"thieving".to_string());
        assert_eq!(i64::from(thieving && p["letter"] != true), i(&p["tally"]), "pick {k} tally");
        assert_eq!(json!(thief.crime), p["crime"], "pick {k} crime");
        assert_eq!(thief.calls.first().map(String::as_str), Some("tally"));
    }
}

// ─── THE BUILDINGS ────────────────────────────────────────────────────────────────────────────────────────────────────

fn building_data(v: &Value) -> BuildingData {
    BuildingData {
        name_seed: i(&v["nameSeed"]),
        service_time_limit: i(&v["serviceTimeLimit"]),
        unknown: i(&v["unknown"]),
        unknown2: i(&v["unknown2"]),
        unknown3: i(&v["unknown3"]),
        unknown4: i(&v["unknown4"]),
        faction_id: i(&v["factionId"]),
        sector: i(&v["sector"]),
        location_id: i(&v["locationId"]),
        building_type: i(&v["buildingType"]),
        quality: i(&v["quality"]),
    }
}

fn data_json(d: &BuildingData) -> Map<String, Value> {
    let v = json!({
        "nameSeed": d.name_seed, "serviceTimeLimit": d.service_time_limit, "unknown": d.unknown,
        "unknown2": d.unknown2, "unknown3": d.unknown3, "unknown4": d.unknown4, "factionId": d.faction_id,
        "sector": d.sector, "locationId": d.location_id, "buildingType": d.building_type, "quality": d.quality,
    });
    v.as_object().cloned().unwrap_or_default()
}

fn sub_record(v: &Value) -> SubRecord {
    let model = v["exterior"]["block3dObjectRecords"]
        .as_array()
        .and_then(|a| a.first())
        .map(|m| Model { model_id: m["modelId"].as_str().unwrap().into(), model_id_num: i(&m["modelIdNum"]) });
    SubRecord {
        x_pos: n(&v["xPos"]),
        z_pos: n(&v["zPos"]),
        y_rotation: n(&v["yRotation"]),
        model,
        interior_made: v["interior"]["made"] == true,
        interior_models: v["interior"]["header"]["num3dObjectRecords"].as_i64(),
        footprint_m2: v.get("footprintM2").map(n),
    }
}

fn df_block(v: &Value) -> DfBlock {
    let fld = &v["rmbBlock"]["fldHeader"];
    DfBlock {
        name: v["name"].as_str().unwrap().into(),
        index: i(&v["index"]),
        own_named_buildings: v["ownNamedBuildings"] == true,
        building_data_list: fld["buildingDataList"].as_array().unwrap().iter().map(building_data).collect(),
        num_block_data_records: fld["numBlockDataRecords"].as_u64().map(|x| x as usize),
        other_names: fld["otherNames"].as_array().map(|_| strs(&fld["otherNames"])),
        sub_records: v["rmbBlock"]["subRecords"].as_array().unwrap().iter().map(sub_record).collect(),
    }
}

struct Mods(Option<Map<String, Value>>);
impl BuildingReplacements for Mods {
    fn replacement(&mut self, name: &str, index: i64, record: usize) -> Option<Replacement> {
        let r = self.0.as_ref()?.get(&format!("{name}/{index}/{record}"))?;
        Some(Replacement {
            faction_id: i(&r["factionId"]),
            quality: i(&r["quality"]),
            name_seed: i(&r["nameSeed"]),
            building_type: i(&r["buildingType"]),
        })
    }
}

struct Namer<'a>(&'a Map<String, Value>);
impl BuildingNamer for Namer<'_> {
    fn name(&mut self, seed: i64, t: i64, faction: i64) -> Option<String> {
        let key = format!("{seed}/{t}/{faction}");
        self.0.get(&key).unwrap_or_else(|| panic!("no name {key}")).as_str().map(String::from)
    }
}

struct Nobody(Vec<i64>);
impl BuildingPeople for Nobody {
    type Npc = Value;
    fn people(&mut self, _df: &DfBlock, _record: usize, key: i64) -> Vec<Value> {
        self.0.push(key);
        Vec::new()
    }
}

fn with(mut m: Map<String, Value>, extra: Value) -> Value {
    if let Value::Object(e) = extra {
        m.extend(e);
    }
    Value::Object(m)
}

fn footprint_json(f: Option<f64>) -> Value {
    f.map_or(json!({}), |f| json!({ "footprintM2": f }))
}

#[test]
fn buildings_match_the_js() {
    let b = must("buildings.json");
    let counts = b["counts"].as_array().unwrap();
    let probe = DfBlock { sub_records: vec![SubRecord::default(); 2], ..DfBlock::default() };
    assert_eq!(json!(block_building_count(&probe)), counts[2]);
    let probe = DfBlock { num_block_data_records: Some(1), ..probe };
    assert_eq!(json!(block_building_count(&probe)), counts[3]);

    for (k, t) in b["towns"].as_array().unwrap().iter().enumerate() {
        let dfs: Vec<DfBlock> = t["dfBlocks"].as_array().unwrap().iter().map(df_block).collect();
        let blocks: Vec<BlockInstance> = t["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| BlockInstance {
                x: i(&x["x"]) as i32,
                y: i(&x["y"]) as i32,
                origin_x: n(&x["originX"]),
                origin_z: n(&x["originZ"]),
                df_block: i(&x["df"]) as usize,
            })
            .collect();
        let exterior: Vec<BuildingData> = t["exterior"].as_array().unwrap().iter().map(building_data).collect();
        let li = i(&t["locationIndex"]);
        let mut mods = Mods(t["repl"].as_object().cloned());
        let names = t["names"].as_object().unwrap();

        let draw = draw_named_buildings(&exterior, &blocks, &dfs, li, &mut mods);
        let merged: Vec<Value> =
            draw.merged.iter().map(|l| Value::Array(l.iter().map(|d| Value::Object(data_json(d))).collect())).collect();
        assert!(same(&Value::Array(merged), &t["merged"]), "town {k} merged");
        let drawn: Vec<Value> =
            draw.drawn.iter().map(|l| Value::Array(l.iter().map(|d| Value::Object(data_json(d))).collect())).collect();
        assert!(same(&Value::Array(drawn), &t["drawnBy"]), "town {k} drawn");

        for (d, door) in t["doors"].as_array().unwrap().iter().enumerate() {
            let p = door["position"].as_array().unwrap();
            let dr = Door {
                df_block: i(&door["df"]) as usize,
                record_index: i(&door["recordIndex"]) as usize,
                position: [n(&p[0]), n(&p[1]), n(&p[2])],
            };
            let got = building_data_for_door(&exterior, &blocks, &dfs, &dr, li, &mut mods).map(|r| {
                let extra = json!({ "buildingKey": r.building_key, "modelIdNum": r.model_id_num, "hasInterior": r.has_interior });
                with(with(data_json(&r.data), extra).as_object().cloned().unwrap_or_default(), footprint_json(r.footprint_m2))
            });
            let got = got.unwrap_or(Value::Null);
            assert!(same(&got, &door["r"]), "town {k} door {d}: {got} vs {}", door["r"]);
        }

        let located: Vec<Value> = location_buildings(&exterior, &blocks, &dfs, li, &mut mods)
            .iter()
            .map(|r| {
                let extra = json!({
                    "buildingKey": r.building_key, "recordIndex": r.record_index, "modelId": r.model_id,
                    "modelIdNum": r.model_id_num, "hasInterior": r.has_interior,
                });
                with(
                    with(data_json(&r.data), extra).as_object().cloned().unwrap_or_default(),
                    footprint_json(r.footprint_m2),
                )
            })
            .collect();
        assert!(same(&Value::Array(located), &t["located"]), "town {k} located");

        let directory: Vec<Value> = build_building_directory(
            &exterior,
            &blocks,
            &dfs,
            li,
            &mut mods,
            &mut Namer(names),
        )
        .iter()
        .map(|r| {
            json!({
                "name": r.name, "buildingType": r.building_type, "factionId": r.faction_id, "quality": r.quality,
                "position": r.position, "buildingKey": r.building_key,
            })
        })
        .collect();
        assert!(same(&Value::Array(directory), &t["directory"]), "town {k} directory");

        let mut people = Nobody(Vec::new());
        let questors: Vec<Value> =
            questor_candidate_buildings(&exterior, &blocks, &dfs, li, &mut mods, &mut Namer(names), &mut people)
                .iter()
                .map(|r| {
                    json!({
                        "buildingType": r.building_type, "buildingKey": r.building_key,
                        "isNamedBuilding": r.is_named_building, "buildingName": r.building_name,
                        "factionId": r.faction_id, "npcs": r.npcs,
                    })
                })
                .collect();
        assert!(same(&Value::Array(questors.clone()), &t["questors"]), "town {k} questors");
        let keys: Vec<Value> = questors.iter().map(|q| q["buildingKey"].clone()).collect();
        assert_eq!(people.0.iter().map(|k| json!(k)).collect::<Vec<_>>(), keys);
    }
}
