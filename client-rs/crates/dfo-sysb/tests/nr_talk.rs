//! The nr group's talk and HUD rules against the JS: conformance/fixtures/sysb/nr_talk.json.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{check, f, num, same};
use dfo_sheet::dfrandom::DfRandom;
use dfo_sysb::nr::nearby_objects as near;
use dfo_sysb::nr::notebook::{
    breakable_note, header_data, wrap_lines_into_note, FinishedQuest, NoteDeps, PlayerNotebook, Token,
};
use dfo_sysb::nr::notify::{to_rows, Notify, Presenter};
use dfo_sysb::nr::npc_session::{
    portrait_index_from_static_npc_billboard, BuildingType, Faction, Greeting, NpcDeps, NpcSession, TalkOpen,
};
use dfo_sysb::nr::racial_quests::{racial_arm_idle, start_racial_override_quest, RacialHost, RacialOverride, Started};
use serde_json::{json, Value};

fn mulberry32(mut a: u32) -> impl FnMut() -> f64 {
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}
fn s_of(v: &Value) -> String {
    dfo_sysb::js::value_to_string(v)
}

// ── the NPC session ──

fn table() -> Vec<Faction> {
    let mk = |id: f64, parent: f64, kind: f64, o: Value| {
        let mut v = json!({ "id": id, "parent": parent, "type": kind, "name": format!("F{id}") });
        for (k, x) in o.as_object().unwrap() {
            v[k] = x.clone();
        }
        Faction::from_json(&v)
    };
    vec![
        mk(1.0, 0.0, 7.0, json!({ "name": "Daggerfall" })),
        mk(2.0, 1.0, 14.0, json!({ "name": "Court", "sgroup": 3, "rep": 40 })),
        mk(3.0, 1.0, 15.0, json!({ "name": "People", "sgroup": 0, "rep": 3 })),
        mk(60.0, 0.0, 7.0, json!({ "name": "Morrowind" })),
        mk(61.0, 60.0, 15.0, json!({ "name": "Dunmer", "sgroup": 1, "rep": 12 })),
        mk(10.0, 0.0, 2.0, json!({ "name": "Mages", "sgroup": 7, "ally1": 20, "enemy1": 30 })),
        mk(11.0, 10.0, 3.0, json!({ "name": "Mages Sub", "rep": 35, "sgroup": 1, "enemy2": 40 })),
        mk(20.0, 0.0, 9.0, json!({ "name": "Temple", "ally1": 10, "enemy1": 40, "rep": 8, "sgroup": 2 })),
        mk(30.0, 0.0, 2.0, json!({ "name": "Thieves", "sgroup": 4, "ally1": 40, "enemy1": 10, "rep": -30 })),
        mk(40.0, 0.0, 2.0, json!({ "name": "Dark", "sgroup": 6, "ally2": 30, "enemy3": 20 })),
        mk(41.0, 40.0, 4.0, json!({ "name": "Lone", "face": 75, "flat1": 900, "flat2": 1000 })),
        mk(42.0, 0.0, 4.0, json!({ "name": "Lone2", "face": 12 })),
        mk(50.0, 99.0, 3.0, json!({ "name": "Orphan", "sgroup": 1, "rep": 31 })),
        mk(242.0, 0.0, 12.0, json!({ "name": "RandomNoble" })),
        mk(70.0, 10.0, 2.0, json!({ "name": "Kin", "ally1": 20, "enemy2": 30, "ally3": 10, "sgroup": 0, "rep": 20 })),
    ]
}

#[derive(Default)]
struct Deps {
    table: Vec<Faction>,
    court: Option<f64>,
    people: Option<f64>,
    guilds: Vec<f64>,
    sg_rep: f64,
    active_questor: bool,
    castle: bool,
    loc: Option<f64>,
    bank: Option<f64>,
}

impl Deps {
    fn of(o: &Value) -> Self {
        Deps {
            table: table(),
            court: o.get("court").map(f),
            people: o.get("people").map(f),
            guilds: o.get("guilds").and_then(Value::as_array).map_or(vec![], |a| a.iter().map(f).collect()),
            sg_rep: o.get("sgRep").map_or(0.0, f),
            active_questor: o.get("activeQuestor").and_then(Value::as_bool).unwrap_or(false),
            castle: o.get("castle").and_then(Value::as_bool).unwrap_or(false),
            loc: o.get("loc").map(f),
            bank: o.get("bank").map(f),
        }
    }
}

impl NpcDeps for Deps {
    fn faction(&self, id: f64) -> Option<Faction> {
        self.table.iter().find(|x| x.id == id).cloned()
    }
    fn court_of_current_region(&self) -> f64 {
        self.court.unwrap_or(2.0)
    }
    fn people_of_current_region(&self) -> f64 {
        self.people.unwrap_or(3.0)
    }
    fn guild_memberships(&self) -> Vec<f64> {
        self.guilds.clone()
    }
    fn sgroup_reputation(&self, g: f64) -> f64 {
        self.sg_rep + g
    }
    fn last_npc_is_active_questor(&self) -> bool {
        self.active_questor
    }
    fn inside_castle(&self) -> bool {
        self.castle
    }
    fn current_location_index(&self) -> f64 {
        self.loc.unwrap_or(5.0)
    }
    fn name_bank(&self) -> f64 {
        self.bank.unwrap_or(2.0)
    }
}

fn bt(v: &Value) -> BuildingType {
    match v {
        Value::String(s) => BuildingType::Name(s.clone()),
        Value::Number(n) => BuildingType::Number(n.as_f64().unwrap_or(f64::NAN)),
        _ => BuildingType::None,
    }
}

fn open_json(t: TalkOpen) -> Value {
    match t {
        TalkOpen::QuestOffer { npc, social_group, menu } => {
            json!({ "kind": "questOffer", "npc": npc, "socialGroup": social_group, "menu": menu })
        }
        TalkOpen::Suppressed(m) => json!({ "kind": "suppressed", "message": m }),
        TalkOpen::NoResponse => json!({ "kind": "noResponse", "textId": 7205 }),
        TalkOpen::Rejected(r) => json!({ "kind": "rejected", "record": r, "tokens": r }),
        TalkOpen::Talk(Greeting::Record(r)) => json!({ "kind": "talk", "greeting": format!("rec:{r}") }),
        TalkOpen::Talk(Greeting::Text(t)) => json!({ "kind": "talk", "greeting": t }),
    }
}

fn talk(a: &[Value]) -> Value {
    let o = &a[0];
    let d = Deps::of(o);
    let seed = f(&a[2]);
    let mut rolls = mulberry32(seed as u32);
    let mut rnd = DfRandom::default();
    rnd.srand(seed as i64);
    let base = o.get("reaction").map_or(0.0, f);
    let reaction = move |fa: Option<&Faction>| base + fa.map_or(0.0, |x| x.rep);
    let suppress = o.get("suppress").and_then(Value::as_str).map(String::from);
    let building = bt(o.get("building").unwrap_or(&Value::Null));
    let mut s = NpcSession::new();
    let mut out = Vec::new();
    for st in a[1].as_array().unwrap() {
        let key = st[1].as_str().unwrap();
        let r = if st[0] == "mobile" {
            let race = st[3].as_str().unwrap_or("");
            s.talk_to_mobile(&d, &mut rnd, key, st[2].as_str().unwrap(), race, &reaction, suppress.clone())
        } else {
            s.talk_to_static(
                &d,
                &mut rnd,
                &mut rolls,
                key,
                st[2].as_str().unwrap(),
                &st[3],
                st[4].as_bool().unwrap(),
                &building,
                st[5].as_bool().unwrap(),
                st[6].as_bool().unwrap(),
                &reaction,
                suppress.clone(),
                None,
            )
        };
        out.push(json!({
            "r": open_json(r), "type": s.current_npc_type, "react": s.reaction_to_player,
            "same": s.same_talk_target_as_before, "rejected": s.already_rejected_once,
            "sg": s.npc_data.social_group, "gg": s.npc_data.guild_group, "guild": s.npc_data.allow_guild_response,
            "spy": s.npc_data.is_spy_master, "fid": s.npc_data.faction.as_ref().map(|x| x.id),
        }));
    }
    Value::Array(out)
}

fn towns(i: usize) -> Value {
    let people = |seed0: f64, n: usize, fids: &[f64], child: &[usize]| -> Value {
        Value::Array(
            (0..n)
                .map(|i| {
                    json!({ "nameSeed": seed0 + i as f64, "factionID": fids[i % fids.len()], "gender": i % 2,
                        "isChild": child.contains(&i) })
                })
                .collect(),
        )
    };
    match i {
        0 => json!([
            { "buildingType": 16, "buildingKey": 7, "buildingName": "Castle Sentinel", "isNamedBuilding": true,
              "npcs": people(100.0, 6, &[0.0, 242.0, 11.0], &[]) },
            { "buildingType": "Tavern", "buildingKey": 9, "buildingName": "The Rat", "isNamedBuilding": true,
              "npcs": people(200.0, 8, &[0.0, 3.0, 61.0, 40.0], &[2]) },
            { "buildingType": 3, "buildingKey": 11, "buildingName": "House", "isNamedBuilding": false,
              "npcs": people(300.0, 5, &[0.0], &[]) },
        ]),
        1 => json!([
            { "buildingType": "Palace", "buildingKey": 1, "buildingName": "Vivec Palace", "isNamedBuilding": true,
              "npcs": people(400.0, 12, &[0.0, 2.0, 50.0, 70.0], &[]) },
        ]),
        _ => json!([]),
    }
}

fn questor_pool(a: &[Value]) -> Value {
    let ti = f(&a[0]) as usize;
    let mut o = a[2].clone();
    o["loc"] = json!(3000 + ti);
    let d = Deps::of(&o);
    let mut r = mulberry32(f(&a[1]) as u32);
    let town = towns(ti);
    let b = town.as_array().unwrap();
    let mut s = NpcSession::new();
    let built = s.build_questor_pool(&d, b, &mut r);
    let again = s.build_questor_pool(&d, b, &mut r);
    let save1 = s.save_data();
    let sel1 = s.selected_npc_work_key;
    s.set_random_questor(&mut r);
    let sel2 = s.selected_npc_work_key;
    s.remove_npc_questor(sel2);
    let sel3 = s.selected_npc_work_key;
    let offering: Vec<bool> =
        [100.0, 101.0, 203.0, 400.0, 402.0, sel1].iter().map(|k| s.is_npc_offering_quest(&d, *k)).collect();
    let q = s.questor();
    json!({
        "built": built, "again": again, "save1": save1, "sel1": sel1, "sel2": sel2, "sel3": sel3, "offering": offering,
        "gender": q.and_then(|q| q.npc.get("gender").cloned()).unwrap_or(Value::Null),
        "place": q.map_or(String::new(), |q| q.building_name.clone()),
        "work": s.work_available(),
    })
}

// ── the notebook ──

fn tokens(v: &Value) -> Vec<Token> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|t| Token::new(t["formatting"].as_str().unwrap(), t["text"].as_str().unwrap()))
        .collect()
}
fn entries(e: &[Vec<Token>]) -> Value {
    Value::Array(e.iter().map(|x| Value::Array(x.iter().map(Token::to_json).collect())).collect())
}

fn notebook(a: &[Value]) -> Value {
    let with = a[1].as_bool().unwrap();
    let mut nb = PlayerNotebook::default();
    if with {
        nb.deps = NoteDeps {
            date_time: "Morndas, 4 Morning Star".into(),
            mid_date_time: "4 Morning Star".into(),
            city: "Sentinel".into(),
            now_minutes: Some(5000.0),
            place: Some(json!({ "mapId": 77, "name": "Sentinel" })),
        };
    }
    let rendered = a[3].as_array().unwrap().clone();
    let render = move |h: &Value| -> String {
        rendered.iter().find(|p| same(&p[0], h)).and_then(|p| p[1].as_str()).unwrap_or("").to_string()
    };
    let mut out = Vec::new();
    for op in a[2].as_array().unwrap() {
        let mut got = Value::Null;
        let thrown = |r: Result<(), String>| if r.is_err() { Value::from("throw") } else { Value::Null };
        match op[0].as_str().unwrap() {
            "addNote" => {
                let idx = op.get(2).and_then(Value::as_f64).filter(|i| *i >= 0.0).map(|i| i as usize);
                got = thrown(nb.add_note(op[1].as_str().unwrap_or(""), idx));
            }
            "addNoteTokens" => got = thrown(nb.add_note_tokens(&tokens(&op[1]))),
            "moveNote" => nb.move_note(f(&op[1]) as usize, f(&op[2]) as usize),
            "removeNote" => nb.remove_note(f(&op[1]) as usize),
            "hide" => got = nb.hide_quest(&s_of(&op[1])).into(),
            "unhide" => got = nb.unhide_quest(&s_of(&op[1])).into(),
            "prune" => {
                let live: Vec<String> = op[1].as_array().unwrap().iter().map(s_of).collect();
                got = nb.prune_hidden_quests(&live).into();
            }
            "finished" => {
                let q = &op[1];
                let fq = FinishedQuest {
                    uid: q.get("uid").filter(|u| !u.is_null()).map(s_of),
                    display_name: q.get("displayName").and_then(Value::as_str).unwrap_or("").into(),
                    own_display_name: q.get("ownDisplayName").map(|o| o.as_str().map(String::from)),
                    quest_name: q.get("questName").and_then(Value::as_str).map(String::from),
                    success: dfo_sysb::js::truthy(q.get("questSuccess")),
                };
                let msgs: Vec<Vec<Token>> = (0..f(&op[2]) as usize)
                    .map(|i| vec![Token::new("text", &format!(" line {i}")), Token::new("nothing", "")])
                    .collect();
                nb.add_finished_quest(&fq, &msgs);
            }
            "outcome" => got = nb.file_finished_outcome(op[1].as_str().unwrap_or("")).into(),
            "finishedTokens" => nb.add_finished_quest_tokens(&tokens(&op[1])),
            "moveFinished" => nb.move_finished_quest(f(&op[1]) as usize, f(&op[2]) as usize),
            "removeFinished" => nb.remove_finished_quest(f(&op[1]) as usize),
            "message" => nb.add_message(op[1].as_str().unwrap_or("")),
            "clear" => nb.clear(),
            "clearFinished" => nb.clear_finished_quests(),
            "restore" => {
                // the fixture writes the JS's NaN id as a tag; the JS read a number that is not finite
                let mut data = op[1].clone();
                if let Some(ids) = data.get_mut("hiddenQuestIds").and_then(Value::as_array_mut) {
                    for id in ids.iter_mut().filter(|id| common::tagged(id).is_some()) {
                        *id = Value::Null;
                    }
                }
                nb.restore_save_data(&data, &render);
            }
            other => panic!("no op {other}"),
        }
        out.push(json!({
            "got": got, "save": nb.get_save_data(), "notes": entries(&nb.notes), "finished": entries(&nb.finished_quests),
            "messages": nb.get_messages().iter().map(|m| m[1].text.clone()).collect::<Vec<_>>(),
            "hidden": nb.hidden_quests,
        }));
    }
    Value::Array(out)
}

// ── the notice door ──

struct Spec {
    id: String,
    priority: f64,
    active: bool,
    hud: Option<bool>,
    mount: Option<bool>,
    holds: Option<bool>,
}
struct P {
    spec: Rc<RefCell<Spec>>,
    log: Rc<RefCell<Vec<Value>>>,
}
impl Presenter<String> for P {
    fn mount(&mut self, win: &String, _push: bool) -> Option<bool> {
        let s = self.spec.borrow();
        let m = s.mount?;
        self.log.borrow_mut().push(json!([s.id, "mount", win]));
        Some(m)
    }
    fn hud_text(&mut self, text: &str, _delay: Option<f64>) -> Option<bool> {
        let s = self.spec.borrow();
        let h = s.hud?;
        self.log.borrow_mut().push(json!([s.id, "hud", text]));
        Some(h)
    }
    fn holds(&self, _win: &String) -> Option<bool> {
        self.spec.borrow().holds
    }
    fn active(&self) -> bool {
        self.spec.borrow().active
    }
    fn priority(&self) -> f64 {
        self.spec.borrow().priority
    }
}

fn notify_script(a: &[Value]) -> Value {
    let mut n: Notify<String> = Notify::default();
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut specs: Vec<(String, Rc<RefCell<Spec>>, u64)> = Vec::new();
    let mut out = Vec::new();
    for st in a[0].as_array().unwrap() {
        let before = log.borrow().len();
        let mut got = Value::Null;
        match st[0].as_str().unwrap() {
            "reg" => {
                let v = &st[1];
                let spec = Rc::new(RefCell::new(Spec {
                    id: v["id"].as_str().unwrap().into(),
                    priority: v.get("priority").map_or(0.0, f),
                    active: true,
                    hud: v.get("hud").and_then(Value::as_bool),
                    mount: v.get("mount").and_then(Value::as_bool),
                    holds: v.get("holds").and_then(Value::as_bool),
                }));
                let id = n.register(Box::new(P { spec: spec.clone(), log: log.clone() }));
                specs.push((v["id"].as_str().unwrap().into(), spec, id));
            }
            "unreg" => {
                if let Some((_, _, id)) = specs.iter().find(|(k, _, _)| k == st[1].as_str().unwrap()) {
                    n.unregister(*id);
                }
            }
            "set" => {
                if let Some((_, s, _)) = specs.iter().find(|(k, _, _)| k == st[1].as_str().unwrap()) {
                    let mut s = s.borrow_mut();
                    match st[2].as_str().unwrap() {
                        "active" => s.active = st[3].as_bool().unwrap(),
                        "hud" => s.hud = st[3].as_bool(),
                        _ => {}
                    }
                }
            }
            "hud" => got = n.hud_text(st[1].as_str().unwrap(), None).into(),
            "hudShown" => n.hud_text_when_shown(st[1].as_str().unwrap(), None),
            "mount" => got = n.mount_window(&st[1].as_str().unwrap().to_string(), true).into(),
            "held" => got = n.window_held(&st[1].as_str().unwrap().to_string()).map_or(Value::Null, Value::from),
            "prio" => got = json!(n.priorities()),
            "box" => got = n.message_box(&"box".to_string(), &to_rows(&st[1]), true).into(),
            other => panic!("no op {other}"),
        }
        let said: Vec<Value> = log.borrow()[before..].to_vec();
        out.push(json!({ "got": got, "said": said }));
    }
    Value::Array(out)
}

// ── the curse's quests ──

struct Host {
    found: usize,
    clan: Value,
    started: Vec<Value>,
}
impl RacialHost for Host {
    fn find_quests(&self, _name: &str) -> usize {
        self.found
    }
    fn start_quest(&mut self, name: &str) {
        self.started.push(name.into());
    }
    fn start_vampire_clan_quest(&mut self, faction_id: f64, level: f64) -> Option<Option<String>> {
        if self.clan.is_null() {
            return None;
        }
        self.started.push(json!(["clan", faction_id, level]));
        Some(self.clan.as_str().filter(|c| *c != "noname").map(String::from))
    }
    fn active_quest_names(&self) -> Option<Vec<String>> {
        None
    }
}

fn racial(a: &[Value]) -> Value {
    let mut o = (!a[0].is_null()).then(|| RacialOverride {
        racial: a[0]["racial"].as_str().unwrap_or("").into(),
        ended: a[0]["ended"].as_bool().unwrap_or(false),
        has_started_initial_vampire_quest: a[0]["hasStartedInitialVampireQuest"].as_bool().unwrap_or(false),
        clan: a[0].get("clan").map(f),
    });
    let mut host = Host { found: f(&a[2]) as usize, clan: a[3].clone(), started: Vec::new() };
    let mut r = mulberry32(f(&a[4]) as u32);
    let got = start_racial_override_quest(o.as_mut(), 7.0, a[1].as_bool().unwrap(), Some(&mut host), &mut r);
    let got = match got {
        Started::Quest(Some(n)) => Value::from(n),
        _ => Value::Null,
    };
    json!({
        "got": got, "started": host.started,
        "initial": o.as_ref().is_some_and(|o| o.has_started_initial_vampire_quest), "next": r(),
    })
}

// ── the nearby scan ──

fn rec(v: &Value) -> Option<near::NearbyRec> {
    let p = v.get("pos")?.as_array()?;
    Some(near::NearbyRec {
        pos: [f(&p[0]), f(&p[1]), f(&p[2])],
        mobile_type: v.get("mobileType").map_or(0.0, f),
        civilian: v.get("civilian").and_then(Value::as_bool).unwrap_or(false),
        effect_count: v.get("effectCount").map_or(0.0, f),
        item_count: v.get("itemCount").map_or(0.0, f),
        active: v.get("active") != Some(&Value::Bool(false)),
    })
}
fn ents() -> Vec<near::NearbyRec> {
    let v = json!([
        { "pos": [1, 0, 1], "mobileType": 0, "effectCount": 0 }, { "pos": [3, 1, 4], "mobileType": 128, "effectCount": 2 },
        { "pos": [10, 0, 10], "mobileType": 15 }, { "pos": [0, 0, 13.99], "mobileType": 7, "civilian": true },
        { "pos": [0, 0, 14], "mobileType": 22, "active": false }, { "pos": [-5, 2, 0], "mobileType": 17, "effectCount": 1 },
        { "mobileType": 3 }, null,
    ]);
    v.as_array().unwrap().iter().filter_map(rec).collect()
}
fn loot() -> Vec<near::NearbyRec> {
    let v = json!([
        { "pos": [2, 0, 2], "itemCount": 3 }, { "pos": [1, 1, 1], "itemCount": 0 }, { "pos": [0, 0, 20], "itemCount": 1 },
        { "pos": [4, 0, -4], "itemCount": 2, "active": false },
    ]);
    v.as_array().unwrap().iter().filter_map(rec).collect()
}
fn effects(v: &Value) -> Vec<(String, bool)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| (e["kind"].as_str().unwrap().to_string(), e["ended"].as_bool().unwrap_or(false)))
        .collect()
}
fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn nr_talk_matches_js() {
    let tab = table();
    check("nr_talk.json", 2000, |name, a| match name {
        "staticFaction" => {
            let d = Deps::of(&a[2]);
            NpcSession::new().static_npc_faction(&d, f(&a[0]), &bt(&a[1])).map_or(Value::Null, |x| num(x.id))
        }
        "parentGroup" => {
            let d = Deps::of(&json!({}));
            let fa = tab.iter().find(|x| x.id == f(&a[0]));
            num(NpcSession::parent_group_faction(&d, fa).id)
        }
        "greetingIndex" => {
            let d = Deps::of(&json!({ "guilds": a[0] }));
            let mut s = NpcSession::new();
            let npc = tab.iter().find(|x| x.id == f(&a[1])).cloned().unwrap_or_default();
            let (gi, rep) = s.greeting_index(&d, 7.0, &npc);
            let n = &s.npc_data;
            json!([gi, rep, n.npc_faction_name, n.pc_faction_name, n.ally_faction_name, n.enemy_faction_name])
        }
        "greetingRecord" => {
            let d = Deps::of(&json!({ "guilds": a[0], "sgRep": a[2] }));
            let mut s = NpcSession::new();
            s.npc_data.faction = tab.iter().find(|x| Some(x.id) == a[1].as_f64()).cloned();
            s.reaction_to_player = f(&a[3]);
            let mut rnd = DfRandom::default();
            rnd.srand(f(&a[4]) as i64);
            json!([s.greeting_record(&d, &mut rnd), s.already_rejected_once])
        }
        "talk" => talk(a),
        "questorPool" => questor_pool(a),
        "castleOffers" => {
            let d = Deps::of(&json!({ "castle": true }));
            let mut r = mulberry32(9);
            let mut s = NpcSession::new();
            let mut log: Vec<Value> = [1.0, 2.0, 1.0, 3.0, 4.0, 5.0, 6.0, 2.0]
                .iter()
                .map(|k| s.is_castle_npc_offering_quest(&d, *k, &mut r).into())
                .collect();
            s.on_enter_dungeon_interior();
            log.push(s.is_castle_npc_offering_quest(&d, 1.0, &mut r).into());
            let d2 = Deps::of(&json!({ "castle": true, "activeQuestor": true }));
            let mut r2 = mulberry32(9);
            let mut s2 = NpcSession::new();
            log.push(s2.is_castle_npc_offering_quest(&d2, 1.0, &mut r2).into());
            log.push(s2.save_data());
            json!({ "log": log, "save": s.save_data() })
        }
        "restoreSave" => {
            let d = Deps::of(&json!({}));
            let mut r = mulberry32(2);
            let mut s = NpcSession::new();
            s.build_questor_pool(&d, towns(0).as_array().unwrap(), &mut r);
            let sel = s.selected_npc_work_key;
            s.restore_save_data(&a[0]);
            json!({ "sel": sel, "after": s.selected_npc_work_key, "save": s.save_data() })
        }
        "portrait" => {
            let fa = tab.iter().find(|x| Some(x.id) == a[0].as_f64());
            let lookup = |ar: f64, r: f64| {
                if ar == 7.0 && r == 4.0 {
                    21.0
                } else if ar == 334.0 {
                    r * 2.0
                } else if ar == f64::from(1000 >> 7) && r == f64::from(1000 & 0x7f) {
                    33.0
                } else {
                    -1.0
                }
            };
            let (archive, record) = portrait_index_from_static_npc_billboard(
                f(&a[1]) == 1.0,
                (f(&a[2][0]), f(&a[2][1])),
                fa,
                Some(&lookup),
            );
            json!({ "archive": archive, "record": record })
        }
        "breakableNote" => breakable_note(a[0].as_str().unwrap_or("")).into(),
        "wrapLinesIntoNote" => {
            let mut note = Vec::new();
            match wrap_lines_into_note(&mut note, a[0].as_str().unwrap(), "question") {
                Err(_) => "throw".into(),
                Ok(()) => Value::Array(note.iter().map(|t| json!([t.formatting, t.text])).collect()),
            }
        }
        "headerData" => header_data(&a[0]).cloned().unwrap_or(Value::Null),
        "notebook" => notebook(a),
        "notify" => notify_script(a),
        "toRows" => Value::Array(to_rows(&a[0])),
        "racialQuest" => racial(a),
        "racialQuestNoHost" => {
            let mut o = RacialOverride { racial: "vampirism".into(), ..Default::default() };
            match start_racial_override_quest(Some(&mut o), 1.0, false, None, &mut || 0.0) {
                Started::Quest(Some(n)) => n.into(),
                _ => Value::Null,
            }
        }
        "racialArmIdle" => {
            let live: Option<Vec<String>> = a[0].as_array().map(|l| l.iter().map(s_of).collect());
            racial_arm_idle(a[1].as_bool().unwrap(), live.as_deref()).into()
        }
        "isPlayerInTown" => near::is_player_in_town(
            f(&a[0]),
            a[1].as_bool().unwrap(),
            a[2].as_bool().unwrap(),
            a[3].as_bool().unwrap(),
            a[4].as_bool().unwrap(),
        )
        .into(),
        "enemyGroupOf" => near::enemy_group_of(f(&a[0])).into(),
        "updateNearby" => {
            let list = near::update_nearby_objects(p3(&a[0]), &ents(), &loot());
            Value::Array(
                list.iter()
                    .map(|o| json!({ "pos": o.pos, "distance": num(o.distance), "flags": o.flags, "active": o.active }))
                    .collect(),
            )
        }
        "getNearby" => {
            let list = near::update_nearby_objects(p3(&a[0]), &ents(), &loot());
            match near::get_nearby_objects(&list, f(&a[1]) as u32, f(&a[2]), a[3].as_bool().unwrap()) {
                None => Value::Null,
                Some(v) => json!(v.iter().map(|o| list.iter().position(|x| std::ptr::eq(x, *o))).collect::<Vec<_>>()),
            }
        }
        "detectedMarkers" => {
            let list = near::update_nearby_objects(p3(&a[0]), &ents(), &loot());
            let e = effects(&a[1]);
            let e: Vec<(&str, bool)> = e.iter().map(|(k, x)| (k.as_str(), *x)).collect();
            json!(near::detected_markers(&e, &list))
        }
        "hasLiveDetector" => {
            let e = effects(&a[0]);
            let e: Vec<(&str, bool)> = e.iter().map(|(k, x)| (k.as_str(), *x)).collect();
            near::has_live_detector(&e).into()
        }
        "nearbyScan" => {
            let mut scan = near::NearbyScan::default();
            let mut n = 0.0;
            let mut log = Vec::new();
            for dt in [0.1, 0.2, 0.03, 0.01, 1.0, 0.33, 0.0001, f64::NAN, 0.5] {
                if dt.is_nan() {
                    scan.reset();
                } else {
                    scan.tick(dt, || {
                        n += 1.0;
                        vec![near::NearbyObject { index: 0, pos: [n, 0.0, 0.0], distance: 0.0, flags: 0, active: true }]
                    });
                }
                log.push(scan.list.first().map_or(0.0, |o| o.pos[0]));
            }
            json!(log)
        }
        _ => panic!("no case {name}"),
    });
}
