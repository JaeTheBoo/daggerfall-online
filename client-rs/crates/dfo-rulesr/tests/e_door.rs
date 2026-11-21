//! worldModes.js activateStaticDoor and doorBash.js's page arm against the JS (conformance/dfo-rulesr/e_door.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesr::static_door::{
    bash_served_crime, bash_served_lock, door_bash, static_door, DoorEnd, DoorPress, DoorStep, DoorWorld, OpenRoll,
    ATTEMPTED_BREAKING_AND_ENTERING, BREAKING_AND_ENTERING,
};
use dfo_sysa::building_greeting::QualityShown;

/// The case's host answers, its asks written down as the fixture writes them.
struct World<'a> {
    c: &'a Value,
    calls: Vec<Value>,
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

fn shown(v: &Value) -> QualityShown {
    match v.as_str() {
        Some("popup") => QualityShown::Popup,
        Some("hud") => QualityShown::Hud,
        _ => QualityShown::None,
    }
}

impl World<'_> {
    fn b(&self, k: &str) -> bool {
        self.c.get(k).is_some_and(truthy)
    }
    fn n(&self, k: &str) -> f64 {
        f(&self.c[k])
    }
}

impl DoorWorld for World<'_> {
    fn duel_holds(&self) -> bool {
        self.b("duel")
    }
    fn building(&self) -> Option<Value> {
        self.c.get("bd").filter(|v| !v.is_null()).cloned()
    }
    fn discovery_location(&self) -> Option<f64> {
        self.c.get("disc").filter(|v| !v.is_null()).map(f)
    }
    fn scene_map_id(&self) -> f64 {
        self.n("mapId")
    }
    fn online_homes(&self) -> bool {
        self.b("online")
    }
    fn home(&self, _bd: &Value) -> Option<Value> {
        self.c.get("home").filter(|v| !v.is_null()).cloned()
    }
    fn may_enter(&self, _bd: &Value, _home: &Value) -> bool {
        self.b("may")
    }
    fn quest_site(&self, _bd: &Value) -> bool {
        self.b("quest")
    }
    fn mode(&self) -> String {
        self.c["mode"].as_str().unwrap().to_string()
    }
    fn declined(&self, home_id: &str) -> bool {
        // the trait answers through &self; the ask is written down by the wrapper below
        let _ = home_id;
        self.b("declined")
    }
    fn offer_price(&self, _bd: &Value) -> f64 {
        self.n("price")
    }
    fn press_mute(&mut self, verb: Option<&str>, town: f64, home: Option<&Value>) -> bool {
        self.calls.push(json!(["Mute", verb, num(town), home.is_some()]));
        self.b("mute")
    }
    fn unlocked(&self, _bd: &Value) -> bool {
        self.b("unlocked")
    }
    fn open_spell(&self) -> Option<f64> {
        self.c.get("spell").filter(|v| !v.is_null()).map(f)
    }
    fn roll_open(&mut self, lock: f64, holder_level: f64) -> OpenRoll {
        self.calls.push(json!(["RollOpen", num(lock), num(holder_level)]));
        let r = &self.c["roll"];
        OpenRoll { opened: truthy(&r["opened"]), alert: r["alert"].as_str().map(str::to_string) }
    }
    fn lockpick(&self) -> f64 {
        self.n("lockpick")
    }
    fn level(&self) -> f64 {
        self.n("level")
    }
    fn bash(&mut self, lock: f64, opened: bool, shop: bool, mark: &str) -> bool {
        self.calls.push(json!(["Bash", num(lock), opened, shop, mark]));
        self.b("bash")
    }
    fn house_owned_at(&self, _bd: &Value) -> bool {
        self.b("owned")
    }
    fn seat_hall_here(&self, _town: f64) -> bool {
        self.b("seatHall")
    }
    fn home_decor(&self) -> bool {
        self.b("decor")
    }
    fn presentation(&self) -> QualityShown {
        shown(&self.c["shown"])
    }
    fn random_text(&self, _id: f64) -> Option<String> {
        self.c["random"].as_str().map(str::to_string)
    }
    fn text_lines(&self, _id: f64) -> Vec<String> {
        self.c["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_string()).collect()
    }
    fn hud_delay(&self) -> f64 {
        self.n("hudDelay")
    }
}

fn step_json(s: &DoorStep) -> Value {
    use DoorStep as S;
    match s {
        S::BashSound => json!(["BashSound"]),
        S::MidText(t) => json!(["MidText", t]),
        S::Discover(l) => json!(["Discover", num(*l)]),
        S::WaitHomes(t) => json!(["WaitHomes", num(*t)]),
        S::OpenHomeRent => json!(["OpenHomeRent"]),
        S::AnswerTransfer(b) => json!(["AnswerTransfer", b]),
        S::PressVote(v) => json!(["PressVote", v]),
        S::Say(t, d) => json!(["Say", t, d.map(num)]),
        S::OpenVoteMenu(b) => json!(["OpenVoteMenu", b]),
        S::PressHomeBuy(p) => json!(["PressHomeBuy", num(*p)]),
        S::TurnHomeEntry => json!(["TurnHomeEntry"]),
        S::OpenHomeSale => json!(["OpenHomeSale"]),
        S::OpenHomeTransfer => json!(["OpenHomeTransfer"]),
        S::PressHallBuy(p) => json!(["PressHallBuy", num(*p)]),
        S::TurnHallEntry => json!(["TurnHallEntry"]),
        S::OpenHallSale => json!(["OpenHallSale"]),
        S::OpenOwnerMenu => json!(["OpenOwnerMenu"]),
        S::OpenHallMenu => json!(["OpenHallMenu"]),
        S::OpenOffer(p) => json!(["OpenOffer", num(*p)]),
        S::SpellSpent => json!(["SpellSpent"]),
        S::PrimeDecor(k) => json!(["PrimeDecor", k]),
        S::Overlay(l) => json!(["Overlay", l]),
    }
}

/// The declined set's ask, written down where the JS writes it: only the prompt asks it, after the mute.
struct Asking<'a, 'b>(&'a mut World<'b>, std::cell::RefCell<Vec<Value>>);

impl DoorWorld for Asking<'_, '_> {
    fn duel_holds(&self) -> bool {
        self.0.duel_holds()
    }
    fn building(&self) -> Option<Value> {
        self.0.building()
    }
    fn discovery_location(&self) -> Option<f64> {
        self.0.discovery_location()
    }
    fn scene_map_id(&self) -> f64 {
        self.0.scene_map_id()
    }
    fn online_homes(&self) -> bool {
        self.0.online_homes()
    }
    fn home(&self, bd: &Value) -> Option<Value> {
        self.0.home(bd)
    }
    fn may_enter(&self, bd: &Value, home: &Value) -> bool {
        self.0.may_enter(bd, home)
    }
    fn quest_site(&self, bd: &Value) -> bool {
        self.0.quest_site(bd)
    }
    fn mode(&self) -> String {
        self.0.mode()
    }
    fn declined(&self, home_id: &str) -> bool {
        self.1.borrow_mut().push(json!(["Declined", home_id]));
        self.0.declined(home_id)
    }
    fn offer_price(&self, bd: &Value) -> f64 {
        self.0.offer_price(bd)
    }
    fn press_mute(&mut self, verb: Option<&str>, town: f64, home: Option<&Value>) -> bool {
        let r = self.0.press_mute(verb, town, home);
        self.1.borrow_mut().extend(self.0.calls.drain(..));
        r
    }
    fn unlocked(&self, bd: &Value) -> bool {
        self.0.unlocked(bd)
    }
    fn open_spell(&self) -> Option<f64> {
        self.0.open_spell()
    }
    fn roll_open(&mut self, lock: f64, holder_level: f64) -> OpenRoll {
        let r = self.0.roll_open(lock, holder_level);
        self.1.borrow_mut().extend(self.0.calls.drain(..));
        r
    }
    fn lockpick(&self) -> f64 {
        self.0.lockpick()
    }
    fn level(&self) -> f64 {
        self.0.level()
    }
    fn bash(&mut self, lock: f64, opened: bool, shop: bool, mark: &str) -> bool {
        let r = self.0.bash(lock, opened, shop, mark);
        self.1.borrow_mut().extend(self.0.calls.drain(..));
        r
    }
    fn house_owned_at(&self, bd: &Value) -> bool {
        self.0.house_owned_at(bd)
    }
    fn seat_hall_here(&self, town: f64) -> bool {
        self.0.seat_hall_here(town)
    }
    fn home_decor(&self) -> bool {
        self.0.home_decor()
    }
    fn presentation(&self) -> QualityShown {
        self.0.presentation()
    }
    fn random_text(&self, id: f64) -> Option<String> {
        self.0.random_text(id)
    }
    fn text_lines(&self, id: f64) -> Vec<String> {
        self.0.text_lines(id)
    }
    fn hud_delay(&self) -> f64 {
        self.0.hud_delay()
    }
}

fn door_case(c: &Value) -> Value {
    let b = |k: &str| c.get(k).is_some_and(truthy);
    let p = DoorPress {
        door_type: f(&c["door"]) as u32,
        has_record: b("record"),
        is_bash: b("isBash"),
        home_asked: b("homeAsked"),
        verb: c["verb"].as_str().map(str::to_string),
        listed: b("listed"),
        picked: b("picked"),
    };
    let mut world = World { c, calls: Vec::new() };
    let mut w = Asking(&mut world, std::cell::RefCell::new(Vec::new()));
    let (steps, end) = static_door(&p, &mut w);
    let end = match end {
        DoorEnd::Handled(h) => json!(h),
        DoorEnd::Dungeon => json!("Dungeon"),
        DoorEnd::Building => json!("Building"),
        DoorEnd::Lockpick { lock, skill, key } => {
            json!({ "end": "Lockpick", "lock": num(lock), "skill": num(skill), "key": key })
        }
    };
    json!({ "steps": steps.iter().map(step_json).collect::<Vec<_>>(), "calls": w.1.into_inner(), "end": end })
}

#[test]
fn static_door_matches_the_js() {
    check("e_door.json", 1300, |name, a| match name {
        "door" => door_case(&a[0]),
        "bash" => {
            let mut die = common::mulberry32(f(&a[3]) as u32);
            let (open, crime) = door_bash(f(&a[0]), a[1] == true, a[2] == true, shown(&a[4]), &mut die);
            json!({ "open": open, "crime": crime })
        }
        "servedLock" => num(bash_served_lock(f(&a[0]), f(&a[1]))),
        "crimes" => {
            assert_eq!(bash_served_crime(false, false), 0);
            assert_eq!(bash_served_crime(true, true), BREAKING_AND_ENTERING);
            json!([ATTEMPTED_BREAKING_AND_ENTERING, BREAKING_AND_ENTERING])
        }
        _ => panic!("unknown case {name}"),
    });
}
