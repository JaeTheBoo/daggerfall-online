//! Port of src/scenes/naval/passageHost.js: the voyage's host half. A friendly ship at her berth offers her master's
//! ports (a list, then a Yes/No with the fare beside the purse); Yes books the passage all or nothing (her boat, the
//! helm, the journey, and only then her ship let go and the fare paid); each frame the passage lives on (her master
//! sails on while I am aboard with no journey under way, and the passage ends once I am off her for a while).
//!
//! The law (ports, fares, the charter's record and every word) is dfo-sysb's `naval::passage`. The world's doors (Come
//! Sail Away's runtime, the naval host, the journey, the motor, the purse and the street's words) are [`PassageWorld`].

use dfo_sea::gunnery::hull_build;
use dfo_society::guild_words::{English, Words};
use dfo_sysb::js::jsmath::hypot2 as hypot;
use dfo_sysb::naval::passage::{
    ask_text, ask_writ_text, booked_text, booked_writ_text, charter_record, comes_in_text, ended_text, helm_text,
    holds_text, made_fast_text, passage_destinations, plain_text, poor_text, row_text, stuck_text, PassagePort,
    PASSAGE_FIRST_S, PASSAGE_LEAVE_M, PASSAGE_OFF_S, PASSAGE_RESUMES, PASSAGE_RESUME_S, PASSAGE_SLOW,
};
use serde_json::{json, Value};

/// A boat of Come Sail Away's, by its uid.
pub type Uid = u64;

/// How far her hull reaches from her root (m), bow or stern, the farther (`hullReach`): a player on her forecastle is
/// not off her by her root's measure.
pub fn hull_reach(hull: i64) -> f64 {
    let b = hull_build(hull);
    b.bow_z.abs().max(b.aft_z.abs())
}

/// The ship a berth's Activate offers (navalHost.js passageShip): her id, name and master.
#[derive(Clone, Debug, PartialEq)]
pub struct PassageShip {
    pub id: String,
    pub name: Option<String>,
    pub captain: Option<String>,
}

/// One row of her master's list: the port, the fare (0 by a Crown writ), the wind it lies on.
#[derive(Clone, Debug, PartialEq)]
pub struct Booking {
    pub port: PassagePort,
    pub fare: f64,
    pub bearing: &'static str,
    pub writ: bool,
}

/// What the journey under way goes to (`journeyTo`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JourneyTo {
    /// A spot on the Overworld.
    Spot,
    Pixel(i64, i64),
}

/// The journey's answer when asked to set out (world.js travelViewRouteTo with `voyage`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    Sails,
    /// No way by sea: the route said so (its `noWay`).
    NoWay,
    /// Refused for another reason, which the route said itself.
    No,
}

/// The world's doors the passage is handed (the JS `deps`). `csa_on`/`naval_on` false stand for `csa()`/`naval()`
/// answering null; the boat methods then go unasked.
pub trait PassageWorld {
    fn words(&self) -> &dyn Words {
        &English
    }
    // Come Sail Away's runtime.
    fn csa_on(&self) -> bool;
    /// The boat my passage rides (AllBoats' one with a charter).
    fn charter_boat(&self) -> Option<Uid>;
    /// Her `charter` record as it stands on her.
    fn charter_of(&self, b: Uid) -> Value;
    fn hull_of(&self, b: Uid) -> i64;
    /// Her root's position, or None without a GameObject.
    fn root_of(&self, b: Uid) -> Option<[f64; 3]>;
    /// `boat.packable = false`.
    fn set_unpackable(&mut self, b: Uid);
    fn start_sailing(&mut self, b: Uid) -> Result<(), String>;
    fn is_sailing(&self) -> bool;
    /// `state.CurrentBoat`.
    fn current_boat(&self) -> Option<Uid>;
    fn stop_sailing(&mut self) -> Result<(), String>;
    /// `LayUpBoat`: false while she cannot go yet.
    fn lay_up(&mut self, b: Uid) -> bool;
    /// `laidUpHold(uid).splice(0)`: what was put in her hold, taken out.
    fn take_laid_up_hold(&mut self, b: Uid) -> Vec<Value>;
    fn forget_hold(&mut self, b: Uid);
    // The naval host.
    fn naval_on(&self) -> bool;
    fn charter(&mut self, ship_id: &str, record: &Value) -> Option<Uid>;
    fn charter_sailed(&mut self, ship_id: &str);
    fn boat_in_play(&self) -> Option<Uid>;
    fn forget_boat(&mut self, b: Uid);
    /// passageQuay.js: her port's harbour near with a free berth, so she is brought in.
    fn bring_in(&mut self, b: Uid) -> bool;
    /// passageQuay.js: "fast", "in", "foul" or None.
    fn berthing(&self, b: Uid) -> Option<String>;
    // The world and the journey.
    fn ports(&self) -> Vec<PassagePort>;
    fn here_key(&self) -> Option<String>;
    fn pixel(&self) -> (f64, f64);
    /// Past the Veil.
    fn ether(&self, pixel: (f64, f64)) -> bool;
    /// The travel map knows the port (`place(port)` is not null).
    fn known(&self, port: &PassagePort) -> bool;
    /// A journey may set out now (says why not).
    fn can_go(&mut self) -> bool;
    fn route(&mut self, to: &PassagePort) -> Route;
    fn travel_live(&self) -> bool;
    fn stop_journey(&mut self);
    fn journey_to(&self) -> Option<JourneyTo>;
    /// Her deck underfoot.
    fn stands_on(&self, b: Uid) -> bool;
    /// A world's move under way (a door, a jump).
    fn busy(&self) -> bool;
    // The motor, the purse and the street.
    fn feet(&self) -> Option<[f64; 3]>;
    fn spawn(&mut self, at: [f64; 3]);
    fn transport_mode(&self) -> Option<String>;
    fn remount(&mut self, mode: &str);
    fn gold(&self) -> f64;
    fn pay(&mut self, n: f64);
    fn add_to_pack(&mut self, item: Value);
    /// START2: an opened commission's writ of passage is for this port.
    fn writ(&self, port: &PassagePort) -> bool;
    fn say(&mut self, text: String);
    fn show_list(&mut self, rows: Vec<String>);
    fn show_yes_no(&mut self, rows: [String; 3]);
}

/// The window up: her master's list, or the question for one row of it.
#[derive(Clone, Debug, PartialEq)]
enum Menu {
    List(PassageShip, Vec<Booking>),
    Ask(PassageShip, Booking),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Said {
    Fast,
    Helm,
    Stuck,
}

/// The passage host (`createPassageHost`): the voyage's own clock and the window up.
#[derive(Debug, Default)]
pub struct PassageHost {
    idle: f64,
    fails: f64,
    first: bool,
    said: Option<Said>,
    off: f64,
    clock_of: Option<Uid>,
    menu: Option<Menu>,
}

fn plain(w: &dyn PassageWorld, key: &str) -> String {
    plain_text(w.words(), key).unwrap_or_default()
}

fn gold_of(w: &dyn PassageWorld) -> f64 {
    let g = w.gold();
    if g.is_nan() {
        0.0
    } else {
        g.floor().max(0.0)
    }
}

impl PassageHost {
    pub fn new() -> PassageHost {
        PassageHost { first: true, ..PassageHost::default() }
    }

    fn reset_clock(&mut self, boat: Option<Uid>, fresh: bool) {
        self.idle = 0.0;
        self.fails = 0.0;
        self.first = fresh;
        self.said = None;
        self.off = 0.0;
        self.clock_of = boat;
    }

    fn aboard(w: &dyn PassageWorld, b: Uid) -> bool {
        w.current_boat() == Some(b) || w.stands_on(b) || (w.naval_on() && w.boat_in_play() == Some(b))
    }

    /// `offer(ship)`: her master's ports put up as a list. Answers whether the list went up.
    pub fn offer(&mut self, w: &mut dyn PassageWorld, ship: &PassageShip) -> bool {
        let no = |w: &mut dyn PassageWorld, key: &str| {
            let t = plain(w, key);
            w.say(t);
            false
        };
        if !w.csa_on() {
            return no(w, "noSail");
        }
        if w.charter_boat().is_some() {
            return no(w, "booking");
        }
        if w.ether(w.pixel()) {
            return no(w, "ether");
        }
        let ports = w.ports();
        let here_key = w.here_key();
        let list: Vec<Booking> = {
            let wr: &dyn PassageWorld = w;
            passage_destinations(&ports, wr.pixel(), here_key.as_deref(), &|p| wr.known(p))
                .into_iter()
                .map(|d| {
                    let port = ports[d.port].clone();
                    let writ = wr.writ(&port);
                    Booking { fare: if writ { 0.0 } else { d.fare }, bearing: d.bearing, writ, port }
                })
                .collect()
        };
        if list.is_empty() {
            return no(w, "none");
        }
        let rows = list.iter().map(|d| row_text(w.words(), &d.port.name, d.bearing, d.fare, d.writ)).collect();
        w.show_list(rows);
        self.menu = Some(Menu::List(ship.clone(), list));
        true
    }

    /// The list's pick: the question put, the port, the fare and the purse - nothing paid until Yes.
    pub fn pick(&mut self, w: &mut dyn PassageWorld, i: usize) {
        let Some(Menu::List(ship, list)) = self.menu.take() else { return };
        let Some(d) = list.get(i).cloned() else { return };
        let rows = if d.writ {
            ask_writ_text(w.words(), ship.name.as_deref(), &d.port.name)
        } else {
            ask_text(w.words(), ship.name.as_deref(), &d.port.name, d.fare, gold_of(w))
        };
        w.show_yes_no(rows);
        self.menu = Some(Menu::Ask(ship, d));
    }

    /// The question's Yes. Answers whether she sails.
    pub fn yes(&mut self, w: &mut dyn PassageWorld) -> bool {
        match self.menu.take() {
            Some(Menu::Ask(ship, d)) => self.book(w, &ship, &d),
            _ => false,
        }
    }

    /// `book(ship, d)`: the passage made, all of it or none of it. Answers whether she sails.
    pub fn book(&mut self, w: &mut dyn PassageWorld, ship: &PassageShip, d: &Booking) -> bool {
        let say = |w: &mut dyn PassageWorld, t: String| {
            w.say(t);
            false
        };
        if !w.csa_on() || !w.naval_on() {
            {
                let t = plain(w, "noSail");
                return say(w, t);
            }
        }
        if w.charter_boat().is_some() {
            {
                let t = plain(w, "booking");
                return say(w, t);
            }
        }
        if gold_of(w) < d.fare {
            {
                let t = poor_text(w.words(), d.fare);
                return say(w, t);
            }
        }
        if !w.known(&d.port) || !w.can_go() {
            return false; // the journey's own gate says why
        }
        let Some(record) = charter_record(&json!({
            "to": { "name": d.port.name, "px": d.port.px, "py": d.port.py },
            "ship": ship.name,
            "captain": ship.captain,
            "fare": d.fare,
        })) else {
            return false;
        };
        let stood = w.feet();
        let ride = w.transport_mode(); // the helm puts a rider on foot
        let Some(boat) = w.charter(&ship.id, &record) else {
            {
                let t = plain(w, "gone");
                return say(w, t);
            }
        };
        let (mut helm, mut sails) = (false, false);
        match w.start_sailing(boat) {
            Ok(()) => {
                helm = w.is_sailing() && w.current_boat() == Some(boat);
                if helm {
                    sails = match w.route(&d.port) {
                        Route::Sails => true,
                        Route::NoWay => {
                            let t = plain(w, "noWay");
                            w.say(t);
                            false
                        }
                        Route::No => false,
                    };
                }
            }
            Err(_) => w.stop_journey(), // no journey left aimed at a boat taken back
        }
        if !sails {
            // refused: her boat gone, the player where they stood and riding as they rode, she at her berth
            if w.is_sailing() {
                let _ = w.stop_sailing();
            }
            if let Some(at) = stood {
                w.spawn(at);
            }
            if let Some(mode) = ride {
                w.remount(&mode);
            }
            self.remove(w, boat);
            if !helm {
                {
                    let t = plain(w, "failed");
                    return say(w, t);
                }
            }
            return false;
        }
        w.charter_sailed(&ship.id); // under way: her ship let go, her boat in her place
        w.pay(d.fare);
        self.reset_clock(Some(boat), false);
        let t = if d.writ {
            booked_writ_text(w.words(), ship.name.as_deref(), &d.port.name)
        } else {
            booked_text(w.words(), ship.name.as_deref(), ship.captain.as_deref(), d.fare, &d.port.name)
        };
        w.say(t);
        true
    }

    /// Her boat out of the world: laid up, then what was put in her hold into the pack, her number's hold and her
    /// sea-fight record forgotten. False while she cannot go yet: nothing has moved.
    fn remove(&mut self, w: &mut dyn PassageWorld, boat: Uid) -> bool {
        if !w.csa_on() || !w.lay_up(boat) {
            return false;
        }
        let held = w.take_laid_up_hold(boat);
        let goods = !held.is_empty();
        for it in held {
            w.add_to_pack(it);
        }
        w.forget_hold(boat);
        if w.naval_on() {
            w.forget_boat(boat);
        }
        if goods {
            let t = plain(w, "goods");
            w.say(t);
        }
        true
    }

    /// `end(boat)`: the passage over, she stands out to sea.
    pub fn end(&mut self, w: &mut dyn PassageWorld, boat: Uid) -> bool {
        let name = w.charter_of(boat).get("ship").and_then(Value::as_str).map(String::from);
        if !self.remove(w, boat) {
            return false;
        }
        self.reset_clock(None, true);
        let t = ended_text(w.words(), name.as_deref());
        w.say(t);
        true
    }

    /// `frame(dt, paused)`: the passage's life, each frame.
    pub fn frame(&mut self, w: &mut dyn PassageWorld, dt: f64, paused: bool) {
        let boat = if w.csa_on() { w.charter_boat() } else { None };
        let Some(boat) = boat else { return };
        if paused || w.busy() {
            return; // nor through a world's move: its feet are not yet where it put them
        }
        if Some(boat) != self.clock_of {
            self.reset_clock(Some(boat), true); // a load's boat: her own clock, the first try soon
        }
        w.set_unpackable(boat);
        let dt = dt.max(0.0);
        if !Self::aboard(w, boat) {
            // off her by her hull's measure, and for PASSAGE_OFF_S together
            let far = match (w.root_of(boat), w.feet()) {
                (Some(p), Some(f)) => hypot(p[0] - f[0], p[2] - f[2]) > PASSAGE_LEAVE_M + hull_reach(w.hull_of(boat)),
                _ => true,
            };
            self.off = if far { self.off + dt } else { 0.0 };
            if self.off >= PASSAGE_OFF_S {
                self.end(w, boat);
            }
            return;
        }
        self.off = 0.0;
        let Some(rec) = charter_record(&w.charter_of(boat)) else { return };
        let to_name = rec["to"]["name"].as_str().unwrap_or_default().to_string();
        let (to_px, to_py) = (rec["to"]["px"].as_i64().unwrap_or(0), rec["to"]["py"].as_i64().unwrap_or(0));
        let rec_ship = rec["ship"].as_str().map(String::from);
        if w.travel_live() {
            // a journey aimed anywhere but her port: her master holds his course
            if let Some(to) = w.journey_to() {
                if to == JourneyTo::Spot || to != JourneyTo::Pixel(to_px, to_py) {
                    w.stop_journey();
                    let t = holds_text(w.words(), &to_name);
                    w.say(t);
                    self.idle = 0.0;
                    self.first = true;
                    return;
                }
            }
            if w.naval_on() && w.bring_in(boat) {
                w.stop_journey();
                self.said = None;
                let t = comes_in_text(w.words(), rec_ship.as_deref(), &to_name);
                w.say(t);
            }
            self.idle = 0.0;
            return;
        }
        let at_helm = |w: &dyn PassageWorld| w.is_sailing() && w.current_boat() == Some(boat);
        let quay = if w.naval_on() { w.berthing(boat) } else { None };
        match quay.as_deref() {
            Some("fast") => {
                if self.said != Some(Said::Fast) {
                    self.said = Some(Said::Fast);
                    if at_helm(w) {
                        let _ = w.stop_sailing();
                    }
                    let t = made_fast_text(w.words(), rec_ship.as_deref(), &to_name);
                    w.say(t);
                }
                self.idle = 0.0;
                return;
            }
            Some("in") => {
                if !at_helm(w) && self.said != Some(Said::Helm) {
                    self.said = Some(Said::Helm);
                    let t = helm_text(w.words(), &to_name);
                    w.say(t);
                }
                self.idle = 0.0;
                return;
            }
            Some("foul") => {
                let t = plain(w, "quayFoul");
                w.say(t);
            }
            _ => {}
        }
        self.idle += dt;
        let wait = if self.first {
            PASSAGE_FIRST_S
        } else if self.fails >= PASSAGE_RESUMES {
            PASSAGE_RESUME_S * PASSAGE_SLOW
        } else {
            PASSAGE_RESUME_S
        };
        if self.idle < wait {
            return;
        }
        self.idle = 0.0;
        if !at_helm(w) {
            if self.said != Some(Said::Helm) {
                self.said = Some(Said::Helm);
                let t = helm_text(w.words(), &to_name);
                w.say(t);
            }
            return;
        }
        self.first = false;
        let port = PassagePort { key: String::new(), name: to_name.clone(), px: to_px as f64, py: to_py as f64 };
        if !w.known(&port) || !w.can_go() {
            return; // a foe near is what she waits out: no try spent on it
        }
        if w.route(&port) == Route::Sails {
            self.fails = 0.0;
            self.said = None;
            return;
        }
        self.fails += 1.0;
        if self.fails == PASSAGE_RESUMES {
            self.said = Some(Said::Stuck);
            let t = stuck_text(w.words(), &to_name);
            w.say(t);
        }
    }

    /// `charterBoat()`.
    pub fn charter_boat(w: &dyn PassageWorld) -> Option<Uid> {
        if w.csa_on() {
            w.charter_boat()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hull_reach_matches_js() {
        // node: [0,1,2,3,4].map(hullReach) (src/scenes/naval/passageHost.js)
        let want = [2.94, 6.24, 21.93, 51.27, 26.14];
        for (h, w) in want.iter().enumerate() {
            assert_eq!(hull_reach(h as i64), *w);
        }
    }

    /// A world with one ship at her berth: her boat 7 once chartered.
    #[derive(Default)]
    struct W {
        said: Vec<String>,
        list: Vec<String>,
        boat: Option<Uid>,
        charter: Value,
        sailing: bool,
        route: Option<Route>,
        feet: [f64; 3],
        root: [f64; 3],
        spawned: Option<[f64; 3]>,
        paid: f64,
        laid_up: bool,
        routes: usize,
    }

    impl PassageWorld for W {
        fn csa_on(&self) -> bool {
            true
        }
        fn charter_boat(&self) -> Option<Uid> {
            self.boat
        }
        fn charter_of(&self, _b: Uid) -> Value {
            self.charter.clone()
        }
        fn hull_of(&self, _b: Uid) -> i64 {
            2
        }
        fn root_of(&self, _b: Uid) -> Option<[f64; 3]> {
            Some(self.root)
        }
        fn set_unpackable(&mut self, _b: Uid) {}
        fn start_sailing(&mut self, _b: Uid) -> Result<(), String> {
            self.sailing = true;
            Ok(())
        }
        fn is_sailing(&self) -> bool {
            self.sailing
        }
        fn current_boat(&self) -> Option<Uid> {
            self.boat.filter(|_| self.sailing)
        }
        fn stop_sailing(&mut self) -> Result<(), String> {
            self.sailing = false;
            Ok(())
        }
        fn lay_up(&mut self, _b: Uid) -> bool {
            self.laid_up = true;
            self.boat = None;
            true
        }
        fn take_laid_up_hold(&mut self, _b: Uid) -> Vec<Value> {
            vec![]
        }
        fn forget_hold(&mut self, _b: Uid) {}
        fn naval_on(&self) -> bool {
            true
        }
        fn charter(&mut self, _id: &str, record: &Value) -> Option<Uid> {
            self.boat = Some(7);
            self.charter = record.clone();
            self.boat
        }
        fn charter_sailed(&mut self, _id: &str) {}
        fn boat_in_play(&self) -> Option<Uid> {
            None
        }
        fn forget_boat(&mut self, _b: Uid) {}
        fn bring_in(&mut self, _b: Uid) -> bool {
            false
        }
        fn berthing(&self, _b: Uid) -> Option<String> {
            None
        }
        fn ports(&self) -> Vec<PassagePort> {
            vec![
                PassagePort { key: "a".into(), name: "Daggerfall".into(), px: 200.0, py: 200.0 },
                PassagePort { key: "b".into(), name: "Wayrest".into(), px: 900.0, py: 300.0 },
            ]
        }
        fn here_key(&self) -> Option<String> {
            Some("a".into())
        }
        fn pixel(&self) -> (f64, f64) {
            (200.0, 200.0)
        }
        fn ether(&self, _p: (f64, f64)) -> bool {
            false
        }
        fn known(&self, _p: &PassagePort) -> bool {
            true
        }
        fn can_go(&mut self) -> bool {
            true
        }
        fn route(&mut self, _to: &PassagePort) -> Route {
            self.routes += 1;
            self.route.unwrap_or(Route::Sails)
        }
        fn travel_live(&self) -> bool {
            false
        }
        fn stop_journey(&mut self) {}
        fn journey_to(&self) -> Option<JourneyTo> {
            None
        }
        fn stands_on(&self, _b: Uid) -> bool {
            false
        }
        fn busy(&self) -> bool {
            false
        }
        fn feet(&self) -> Option<[f64; 3]> {
            Some(self.feet)
        }
        fn spawn(&mut self, at: [f64; 3]) {
            self.spawned = Some(at);
        }
        fn transport_mode(&self) -> Option<String> {
            None
        }
        fn remount(&mut self, _m: &str) {}
        fn gold(&self) -> f64 {
            1000.0
        }
        fn pay(&mut self, n: f64) {
            self.paid += n;
        }
        fn add_to_pack(&mut self, _item: Value) {}
        fn writ(&self, _p: &PassagePort) -> bool {
            false
        }
        fn say(&mut self, text: String) {
            self.said.push(text);
        }
        fn show_list(&mut self, rows: Vec<String>) {
            self.list = rows;
        }
        fn show_yes_no(&mut self, _rows: [String; 3]) {}
    }

    fn ship() -> PassageShip {
        PassageShip { id: "s1".into(), name: Some("Swan".into()), captain: Some("Orla".into()) }
    }

    #[test]
    fn a_refused_route_puts_everything_back() {
        let mut w = W { route: Some(Route::NoWay), feet: [1.0, 2.0, 3.0], ..W::default() };
        let mut h = PassageHost::new();
        assert!(h.offer(&mut w, &ship()));
        assert_eq!(w.list.len(), 1, "her own port is not offered");
        h.pick(&mut w, 0);
        assert!(!h.yes(&mut w));
        assert_eq!(w.paid, 0.0);
        assert_eq!(w.spawned, Some([1.0, 2.0, 3.0]));
        assert!(w.laid_up && w.boat.is_none() && !w.sailing);
        assert_eq!(w.said, vec!["Her master knows no way there by sea from here."]);
    }

    #[test]
    fn booked_then_off_her_ends_the_passage() {
        let mut w = W::default();
        let mut h = PassageHost::new();
        h.offer(&mut w, &ship());
        h.pick(&mut w, 0);
        assert!(h.yes(&mut w));
        assert!(w.paid > 0.0);
        // over the side: no helm, feet far from her root, for PASSAGE_OFF_S together
        w.sailing = false;
        w.feet = [100.0, 0.0, 0.0];
        h.frame(&mut w, 1.0, false);
        assert!(w.boat.is_some());
        h.frame(&mut w, 0.6, false);
        assert!(w.boat.is_none());
        assert_eq!(w.said.last().unwrap(), "Swan stands out to sea.");
    }

    #[test]
    fn aboard_with_no_journey_her_master_sails_on() {
        let mut w = W::default();
        let mut h = PassageHost::new();
        h.offer(&mut w, &ship());
        h.pick(&mut w, 0);
        h.yes(&mut w);
        let before = w.routes;
        h.frame(&mut w, PASSAGE_RESUME_S - 0.5, false);
        assert_eq!(w.routes, before, "not before PASSAGE_RESUME_S once booked");
        h.frame(&mut w, 0.5, false);
        assert_eq!(w.routes, before + 1);
    }
}
