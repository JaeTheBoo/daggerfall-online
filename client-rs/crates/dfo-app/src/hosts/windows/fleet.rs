//! The Fleet page's host (src/scenes/fleetHost.js): where each ship of the captain's lies, the reasons a button is
//! refused, and a press sent. The page is dfo-ui-world's `fleet`. A summon, a lay-up, a refit and a repair move ships and
//! gold: the world's to do; the host refuses what the JS refused before asking, in the JS's words, and says the answer.

use super::{ask, WinOut};
use crate::panels::PanelId;

pub const SCREEN: &str = "fleet";

/// The hulls that sail with a crew.
pub const CREWED_HULLS: [u32; 3] = [2, 3, 4];

pub const UNPORTED: &[(&str, &str)] = &[
    ("fleet", "src/systems/fleet.js:fleetShips, titleOf, knowShip (the fleet book: the world's rows)"),
    (
        "fleet",
        "src/systems/fleet.js:upgradeCost, materialsFor, meltCounts (a refit's price and stores: the world's offer)",
    ),
    ("fleet", "src/systems/naval/navalShips.js:batteriesOf (hasGuns: the row says it)"),
];

const COMPASS: [&str; 8] = ["east", "north-east", "north", "north-west", "west", "south-west", "south", "south-east"];

/// `compassWay(dx, dy)`: the eighth of the compass a map offset points (map y runs south), None for none.
pub fn compass_way(dx: f64, dy: f64) -> Option<&'static str> {
    if dx == 0.0 && dy == 0.0 {
        return None;
    }
    let turn = ((-dy).atan2(dx) / (std::f64::consts::PI / 4.0)).round() as i64;
    Some(COMPASS[(turn + 8).rem_euclid(8) as usize])
}

/// Where a ship is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Where {
    Sailing,
    Here,
    #[default]
    Laidup,
    Away,
    Packed,
}

/// The ship's crew word (`naval.fleetStatus(boat)`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Status {
    pub crew: u32,
    pub wants: bool,
    pub fire: bool,
    pub in_fight: bool,
}

/// What the refusals read of the ship and the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ctx {
    /// Come Sail Away runs.
    pub csa: bool,
    /// Naval Combat is on.
    pub naval: bool,
    pub at: Where,
    pub hull: u32,
    pub status: Option<Status>,
    pub inside: bool,
    pub at_helm: bool,
    pub hostile_near: bool,
    pub at_port: bool,
    /// The ship lies across the Veil from the captain.
    pub apart: bool,
    pub open_sea: bool,
    pub passengers: u32,
    /// Bought on credit: what is owed and to whom.
    pub loan: Option<(f64, String)>,
}

/// Each button's refusal, None where it may be pressed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Refusals {
    pub summon: Option<String>,
    pub away: Option<String>,
    pub repair: Option<String>,
    pub yard: Option<String>,
    pub refit: Option<String>,
}

fn s(t: &str) -> Option<String> {
    Some(t.into())
}

/// `refusals(rec, at)`.
pub fn refusals(c: &Ctx) -> Refusals {
    use Where::*;
    let crewed = CREWED_HULLS.contains(&c.hull);
    let in_fight = c.status.is_some_and(|s| s.in_fight) || (!matches!(c.at, Laidup | Packed) && c.hostile_near);
    let summon = if !c.csa {
        s("Come Sail Away is not running.")
    } else if matches!(c.at, Sailing | Here) {
        s("This ship is already here.")
    } else if c.at == Packed {
        s("This ship is in your pack. Launch it from its parts.")
    } else if c.inside {
        s("Go outdoors to summon a ship.")
    } else if c.at_helm {
        s("Not while you are at a helm.")
    } else if in_fight {
        s("Not while the ship is in combat.")
    } else if c.apart {
        s("This ship is on the other side of the Veil. Sail it across yourself.")
    } else if c.open_sea {
        s("Not on the open sea. Sail the ship there yourself.")
    } else if !c.at_port {
        s("Ships can only be summoned to a port. Go to one first.")
    } else {
        None
    };
    let away = if !c.csa {
        s("Come Sail Away is not running.")
    } else if c.at == Laidup {
        s("This ship is already laid up.")
    } else if c.at == Packed {
        s("This ship is in your pack.")
    } else if c.at == Sailing {
        s("Not while you are at the helm.")
    } else if in_fight {
        s("Not while the ship is in combat.")
    } else if !crewed && c.at != Here {
        s("This ship has no crew to sail it to port. Go to it yourself.")
    } else if c.apart {
        s("This ship is on the other side of the Veil. The crew won't take it across without you.")
    } else if c.open_sea {
        s("Not on the open sea. The crew won't sail it through without you.")
    } else if c.passengers > 0 {
        s("Another player is aboard.")
    } else {
        None
    };
    let repair = if !crewed {
        s("This ship has no crew to make repairs.")
    } else if c.at == Packed {
        s("This ship is in your pack.")
    } else {
        match c.status {
            None => s("Not here."),
            Some(st) if st.crew == 0 => s("This ship has no crew aboard. Hire crew at a shipwright."),
            Some(st) if !st.wants && !st.fire => s("This ship doesn't need repairs."),
            Some(st) if st.in_fight => s("The crew is busy fighting."),
            _ => None,
        }
    };
    let far = matches!(c.at, Away | Packed);
    let yard = if !c.naval {
        Some(format!(
            "Shipwrights need Naval Combat turned on ({}).",
            dfo_ui_social::holdings::option_path("feat:naval-combat")
        ))
    } else if !c.at_port {
        s("A shipwright works at a port.")
    } else if far {
        s("Bring the ship to this port first.")
    } else if in_fight {
        s("Not while the ship is in combat.")
    } else {
        None
    };
    let refit = if let Some((owed, bank)) = &c.loan {
        Some(format!("This ship was bought on credit. Pay the {owed} gold owed to {bank} first."))
    } else if !c.at_port {
        s("Ships are refitted at a port.")
    } else if far {
        s("Bring the ship to this port first.")
    } else if in_fight {
        s("Not while the ship is in combat.")
    } else {
        None
    };
    Refusals { summon, away, repair, yard, refit }
}

#[derive(Default)]
pub struct FleetHost;

/// A Fleet page press (dfo-ui-world `FleetRequest` by its name, its fields `key=value`) as the host's verb and argument
/// (`act(uid, verb, arg)`), or None for a press that is not an act.
pub fn verb_of(verb: &str, args: &[String]) -> Option<(String, &'static str, String)> {
    let field = |k: &str| args.iter().find_map(|a| a.strip_prefix(k)?.strip_prefix('=')).unwrap_or("").to_string();
    let (v, arg) = match verb {
        "Act" => (
            match field("verb").as_str() {
                "summon" => "summon",
                "away" => "away",
                "repair" => "repair",
                "yard" => "yard",
                "hold" => "hold",
                "deckPlan" => "deckPlan",
                _ => return None,
            },
            String::new(),
        ),
        "Refit" => ("refit", field("line")),
        "Rename" => ("rename", field("name")),
        "Plaque" => ("plaque", field("show")),
        "Role" => ("role", field("role")),
        "Colours" => ("colours", field("design")),
        "Paint" => ("livery", field("livery")),
        "Figurehead" => ("figurehead", String::new()),
        _ => return None,
    };
    Some((field("uid"), v, arg))
}

impl Ctx {
    /// Her rows in a save's fleet ledger (`modData.Fleet`, src/systems/fleet.js restoreFleetSaveData): her hull, and
    /// laid up while her title is in the book (fleetHost.js `whereIs`), else away. None for no ship of that number.
    // shortcut: Come Sail Away and the sea fight run on no online build, so `csa` and `naval` read off, a ship afloat
    // or packed reads away, and a loan is not read (loanOwed wants the bank's accounts); read them when they run.
    pub fn of_save(save: &serde_json::Value, uid: &str) -> Option<Ctx> {
        let mut fleet = dfo_rulesn::fleet::Fleet::default();
        fleet.restore(save.pointer("/modData/Fleet")?);
        let uid: f64 = uid.parse().ok()?;
        let rec = fleet.fleet_ship(uid)?;
        let at = if fleet.book().contains(&uid) { Where::Laidup } else { Where::Away };
        Some(Ctx { at, hull: rec.hull as u32, ..Ctx::default() })
    }
}

impl FleetHost {
    /// The Fleet page opened.
    pub fn open(&self) -> WinOut {
        WinOut { opens: vec![PanelId::Fleet], ..Default::default() }
    }

    /// `act(uid, verb, arg)`: a button the refusals hold is said; any other press goes to the world.
    pub fn act(&self, uid: &str, verb: &str, arg: &str, c: &Ctx) -> WinOut {
        let r = refusals(c);
        let held = match verb {
            "summon" => r.summon,
            "away" => r.away,
            "repair" => r.repair,
            "yard" => r.yard,
            "refit" => r.refit,
            "hold" if c.hull == 0 => s("Rowboats have no hold."),
            "role" if !CREWED_HULLS.contains(&c.hull) => s("This ship has no crew."),
            "rename" | "plaque" | "figurehead" | "colours" | "livery" | "deck" | "deckPlan" | "hold" | "role" => None,
            _ => s("Not here."),
        };
        match held {
            Some(line) => WinOut { says: vec![line], ..Default::default() },
            // `n.openYard(boat)`: the shipwright's window (navalYardWindow.js) over the world
            None if verb == "yard" => WinOut {
                says: vec!["The shipwright inspects the ship.".into()],
                opens: vec![PanelId::Yard],
                ..Default::default()
            },
            None => WinOut { intents: vec![ask(SCREEN, verb, &[uid, arg])], ..Default::default() },
        }
    }

    /// The world's answer to a press: its own line (the JS's `said(ok, text)`).
    pub fn said(reply: &serde_json::Value) -> Option<String> {
        reply.get("text").and_then(serde_json::Value::as_str).map(str::to_string)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_press_reads_as_the_hosts_verb_and_a_saves_ship_as_her_rows() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let r = |v: &str, a: &[&str]| verb_of(v, &args(a));
        assert_eq!(r("Act", &["uid=7", "verb=summon"]), Some(("7".into(), "summon", String::new())));
        assert_eq!(r("Refit", &["uid=7", "line=hull"]), Some(("7".into(), "refit", "hull".into())));
        assert_eq!(r("Paint", &["uid=7", "livery=None"]), Some(("7".into(), "livery", "None".into())));
        assert_eq!(r("Act", &["uid=7", "verb=fly"]), None);
        assert_eq!(r("summon", &["7", ""]), None, "the host's own ask is not pressed again");
        let save = serde_json::json!({ "modData": { "Fleet": { "ships": [
            { "uid": 7, "hull": 2, "title": true }, { "uid": 8, "hull": 0 } ] } } });
        let c = Ctx::of_save(&save, "7").expect("ship 7");
        assert_eq!((c.at, c.hull, c.csa), (Where::Laidup, 2, false));
        assert_eq!(Ctx::of_save(&save, "8").map(|c| c.at), Some(Where::Away));
        assert!(Ctx::of_save(&save, "9").is_none());
        assert_eq!(refusals(&c).summon.as_deref(), Some("Come Sail Away is not running."));
    }

    #[test]
    fn the_compass_eighths_read_map_y_south() {
        assert_eq!(compass_way(1.0, 0.0), Some("east"));
        assert_eq!(compass_way(0.0, -1.0), Some("north"));
        assert_eq!(compass_way(-1.0, 1.0), Some("south-west"));
        assert_eq!(compass_way(0.0, 0.0), None);
    }

    #[test]
    fn a_summon_is_refused_in_the_js_order() {
        let mut c = Ctx { csa: true, at: Where::Laidup, hull: 2, inside: true, ..Default::default() };
        assert_eq!(refusals(&c).summon.as_deref(), Some("Go outdoors to summon a ship."));
        c.inside = false;
        assert_eq!(refusals(&c).summon.as_deref(), Some("Ships can only be summoned to a port. Go to one first."));
        c.at_port = true;
        assert_eq!(refusals(&c).summon, None);
        assert_eq!(FleetHost.act("u1", "summon", "", &c).intents, vec![ask(SCREEN, "summon", &["u1", ""])]);
        c.loan = Some((300.0, "Wayrest".into()));
        assert_eq!(
            FleetHost.act("u1", "refit", "hull", &c).says,
            vec!["This ship was bought on credit. Pay the 300 gold owed to Wayrest first.".to_string()]
        );
        let yard = FleetHost.act("u1", "yard", "", &Ctx { naval: true, ..c.clone() });
        assert_eq!((yard.says.len(), yard.opens.clone()), (1, vec![PanelId::Yard]));
        assert_eq!(
            FleetHost.act("u1", "hold", "", &Ctx { hull: 0, ..c }).says,
            vec!["Rowboats have no hold.".to_string()]
        );
    }
}
