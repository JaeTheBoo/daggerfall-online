//! `src/systems/naval/navalLaw.js`: the law at sea. Each crown's notoriety for the player (raised by firing first on,
//! sinking or boarding a lawful ship, and fading by the day), and what an act against a ship costs or earns.

use crate::js::jsmath;

/// `NOTORIETY`: the cap, what each act adds, and the fall a day.
pub const NOTORIETY_MAX: f64 = 100.0;
pub const NOTORIETY_FIRE: f64 = 30.0;
pub const NOTORIETY_SINK: f64 = 20.0;
pub const NOTORIETY_BOARD: f64 = 15.0;
pub const NOTORIETY_DECAY_PER_DAY: f64 = 12.0;
/// How far a witness sees.
pub const WITNESS_RANGE: f64 = 650.0;
pub const KNIGHTLY_FACTION: i32 = 844;
pub const TEMPLE_FACTION: i32 = 450;
/// src/systems/crimes.js `CRIMES.Piracy`.
pub const CRIME_PIRACY: i32 = 10;

/// src/systems/naval/navalShips.js `CROWNS`: each crown's name and region.
pub const CROWNS: [(&str, i32); 3] = [("Daggerfall", 17), ("Wayrest", 23), ("Sentinel", 20)];

/// A crown's region by name, Daggerfall's for any other (`crownRegion`).
pub fn crown_region(name: Option<&str>) -> i32 {
    CROWNS.iter().find(|c| Some(c.0) == name).unwrap_or(&CROWNS[0]).1
}

/// The notoriety level, 0..4 (`notorietyLevel`); `n` is `Number(n) || 0` already.
pub fn notoriety_level(n: f64) -> f64 {
    let n = if n.is_nan() { 0.0 } else { n };
    jsmath::max(0.0, jsmath::min(4.0, jsmath::floor(n / 25.0)))
}

/// Each crown's notoriety, in the order first raised (`createNotoriety`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notoriety {
    pub by: Vec<(String, f64)>,
}

impl Notoriety {
    pub fn get(&self, crown: &str) -> f64 {
        self.by.iter().find(|e| e.0 == crown).map_or(0.0, |e| e.1)
    }

    /// Raise (or lower) a crown's, held to 0..max; an empty crown does nothing and says 0.
    pub fn add(&mut self, crown: &str, amount: f64) -> f64 {
        if crown.is_empty() {
            return 0.0;
        }
        let v = jsmath::max(0.0, jsmath::min(NOTORIETY_MAX, self.get(crown) + amount));
        match self.by.iter_mut().find(|e| e.0 == crown) {
            Some(e) => e.1 = v,
            None => self.by.push((crown.to_string(), v)),
        }
        v
    }

    /// Fade every crown's by `days`; one that reaches 0 is dropped.
    pub fn decay(&mut self, days: f64) {
        if !(days > 0.0) {
            return;
        }
        for e in &mut self.by {
            e.1 = jsmath::max(0.0, e.1 - NOTORIETY_DECAY_PER_DAY * days);
        }
        self.by.retain(|e| e.1 > 0.0);
    }

    pub fn highest(&self) -> f64 {
        self.by.iter().fold(0.0, |m, e| jsmath::max(m, e.1))
    }

    pub fn snapshot(&self) -> serde_json::Value {
        serde_json::Value::Object(self.by.iter().map(|(k, v)| (k.clone(), crate::js::number(*v))).collect())
    }

    /// Read a saved record: the crowns' positive finite values, capped.
    pub fn restore(&mut self, r: Option<&serde_json::Value>) {
        self.by.clear();
        let Some(r) = r.filter(|r| r.is_object() || r.is_array()) else { return };
        for (name, _) in CROWNS {
            let v = crate::js::to_number(r.get(name));
            if v.is_finite() && v > 0.0 {
                self.by.push((name.to_string(), jsmath::min(NOTORIETY_MAX, v)));
            }
        }
    }
}

/// A reward for an act against pirates: the standings it raises and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reward {
    pub legal: f64,
    pub knightly: f64,
    pub temple: f64,
    pub region: i32,
}

/// What an act against a ship brings (`lawOf`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Law {
    /// (region, crime).
    pub crimes: Vec<(i32, i32)>,
    /// (crown, add).
    pub notoriety: Vec<(Option<String>, f64)>,
    pub rewards: Vec<Reward>,
}

/// The law of an act (`fire`, `sink`, `board`, `repel`) against a ship of a faction, under a crown.
pub fn law_of(act: &str, faction: Option<&str>, flagship: bool, crown: Option<&str>, first_strike: bool) -> Law {
    let mut out = Law::default();
    let region = crown_region(crown);
    let crown = crown.map(str::to_string);
    let reward = |(legal, knightly, temple): (f64, f64, f64)| Reward { legal, knightly, temple, region };
    if faction == Some("merchant") || faction == Some("navy") {
        if act == "fire" && first_strike {
            out.crimes.push((region, CRIME_PIRACY));
            out.notoriety.push((crown, NOTORIETY_FIRE));
        } else if act == "sink" {
            out.notoriety.push((crown, NOTORIETY_SINK));
        } else if act == "board" {
            out.crimes.push((region, CRIME_PIRACY));
            out.notoriety.push((crown, NOTORIETY_BOARD));
        }
    } else if faction == Some("pirate") && (act == "sink" || act == "board") {
        out.rewards.push(reward(if flagship {
            (3.0, 3.0, 1.0)
        } else if act == "board" {
            (1.0, 2.0, 0.0)
        } else {
            (1.0, 1.0, 0.0)
        }));
    } else if faction == Some("pirate") && act == "repel" {
        out.rewards.push(reward(if flagship { (3.0, 3.0, 1.0) } else { (1.0, 1.0, 0.0) }));
    }
    out
}
