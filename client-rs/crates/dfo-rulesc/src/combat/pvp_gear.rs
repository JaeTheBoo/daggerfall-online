//! What a piece's power does in a fight between players (`src/combat/pvpGearPowers.js`): the share a blow gains,
//! the flat poison it adds, and the share of a blow the wearer keeps out, each held to its bound. The host reads the
//! worn powers (the loot ladder's) and the foe's sight; this keeps the powers' clocks (Flow, Bedrock, Hex, the foes
//! struck).

use serde_json::Value;

use crate::js::max;
use crate::net::v::round;

/// `PVP_GEAR.attack`: the most a blow gains, in percent.
pub const PVP_GEAR_ATTACK: f64 = 40.0;
/// `PVP_GEAR.guard`: the most a guard keeps out, in percent.
pub const PVP_GEAR_GUARD: f64 = 30.0;
/// `FOE_FRESH_S`: a foe struck longer ago is struck first again.
const FOE_FRESH_S: f64 = 60.0;
/// The most foes the struck list keeps.
const STRUCK_MAX: usize = 64;

/// A worn power (`pvpWornPowers`'s `{ power, item }`): the power's record, whether its piece is a weapon, and whether
/// that piece is the one the blow strikes with.
#[derive(Clone, Debug, PartialEq)]
pub struct GearWorn {
    pub power: Value,
    pub weapon: bool,
    pub striking: bool,
}

impl GearWorn {
    fn kind(&self) -> &str {
        self.power.get("kind").and_then(Value::as_str).unwrap_or("")
    }
    fn n(&self, k: &str) -> f64 {
        crate::js::to_number(self.power.get(k))
    }
    /// `ridesBlow`: a weapon's power rides only the blow it strikes.
    fn rides(&self) -> bool {
        !self.weapon || self.striking
    }
}

/// What the foe's sight says (`setPvpFoeSight`): its health share in percent, and whether it is fighting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoeSight {
    pub h: Option<f64>,
    pub fighting: bool,
}

/// The powers' clocks (`src/combat/pvpGearPowers.js`'s module state).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PvpGear {
    flow: f64,
    flow_until: f64,
    struck: Vec<(String, f64)>,
    bedrock: f64,
    bedrock_until: f64,
    hex_until: f64,
}

/// What a blow reads besides the powers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlowRead<'a> {
    /// The damage lines of the striking piece, summed (`readLines(piece)`'s `damage`).
    pub line_pct: f64,
    /// No weapon, or Hand Wraps.
    pub bare_or_wraps: bool,
    /// The striker's health share (health over most; 1 with no most).
    pub health_share: f64,
    /// Whether the sky says night.
    pub night: bool,
    /// The foe struck, and what its sight says.
    pub foe: Option<(&'a str, FoeSight)>,
}

impl PvpGear {
    fn flow_now(&self, now: f64) -> f64 {
        if now < self.flow_until {
            self.flow
        } else {
            0.0
        }
    }

    /// `pvpGearBlowPct`: the share a blow gains, 0..[`PVP_GEAR_ATTACK`].
    pub fn blow_pct(&self, worn: &[GearWorn], b: &BlowRead, now: f64) -> f64 {
        let mut pct = b.line_pct;
        let sight = b.foe.map(|(_, s)| s);
        let fresh = b.foe.is_some_and(|(id, _)| {
            let at = self.struck.iter().find(|(f, _)| f == id).map_or(f64::NEG_INFINITY, |(_, t)| *t);
            !(now - at < FOE_FRESH_S)
        });
        for w in worn.iter().filter(|w| w.rides()) {
            pct += match w.kind() {
                "flow" => w.n("pct") * crate::js::min(w.n("max"), self.flow_now(now)),
                "echo" => w.n("chance"),
                "fists" if b.bare_or_wraps => w.n("share"),
                "moon" if b.night => w.n("pct"),
                "rage" if b.health_share < w.n("below") / 100.0 => w.n("pct"),
                "execute" if sight.and_then(|s| s.h).is_some_and(|h| h < w.n("below")) => w.n("pct"),
                "firstblood" if fresh => w.n("pct"),
                "unaware" if fresh && !sight.is_some_and(|s| s.fighting) => w.n("pct"),
                _ => 0.0,
            };
        }
        max(0.0, crate::js::min(PVP_GEAR_ATTACK, round(pct)))
    }

    /// `pvpGearBlowFlat`: the first riding Venom's flat poison, twice on a foe under half health.
    pub fn blow_flat(worn: &[GearWorn], sight_h: Option<f64>) -> f64 {
        let Some(p) = worn.iter().find(|w| w.kind() == "venom" && w.rides()) else { return 0.0 };
        p.n("flat") * if sight_h.is_some_and(|h| h < 50.0) { 2.0 } else { 1.0 }
    }

    /// `pvpGearLanded`: a blow landed on `foe`: it is struck now, and Flow grows.
    pub fn landed(&mut self, worn: &[GearWorn], now: f64, foe: Option<&str>) {
        if let Some(foe) = foe {
            // a Map's set keeps a key's first place
            match self.struck.iter_mut().find(|(f, _)| f == foe) {
                Some(e) => e.1 = now,
                None => self.struck.push((foe.to_owned(), now)),
            }
            if self.struck.len() > STRUCK_MAX {
                self.struck.remove(0);
            }
        }
        let Some(p) = worn.iter().find(|w| w.kind() == "flow") else { return };
        self.flow = crate::js::min(p.n("max"), self.flow_now(now) + 1.0);
        self.flow_until = now + p.n("seconds");
    }

    /// `pvpGearStruck`: the wearer was struck: Bedrock grows, Hex starts.
    pub fn struck(&mut self, worn: &[GearWorn], now: f64) {
        for w in worn {
            match w.kind() {
                "bedrock" => {
                    let was = if now < self.bedrock_until { self.bedrock } else { 0.0 };
                    self.bedrock = crate::js::min(w.n("max"), was + 1.0);
                    self.bedrock_until = now + w.n("seconds");
                }
                "hex" => self.hex_until = now + w.n("seconds"),
                _ => {}
            }
        }
    }

    /// `pvpGearKept`: the share of a blow that lands, in percent, 70..100.
    pub fn kept(&self, worn: &[GearWorn], health_share: f64, now: f64) -> f64 {
        let mut kept = 1.0;
        for w in worn {
            match w.kind() {
                "dawnward" => kept *= w.n("charges") / (w.n("charges") + 1.0),
                "laststand" if health_share < w.n("below") / 100.0 => kept *= 1.0 - w.n("less") / 100.0,
                "bedrock" if now < self.bedrock_until => kept *= 1.0 - (w.n("less") * self.bedrock) / 100.0,
                "hex" if now < self.hex_until => kept *= 1.0 - w.n("less") / 100.0,
                "bulwark" => kept *= 1.0 - w.n("less") / 100.0,
                _ => {}
            }
        }
        max(100.0 - PVP_GEAR_GUARD, crate::js::min(100.0, round(kept * 100.0)))
    }

    /// `pvpGuardWithGear`: each armour value less what the gear keeps out.
    pub fn guard_with_gear(&self, armour: &[f64], worn: &[GearWorn], health_share: f64, now: f64) -> Vec<f64> {
        let k = self.kept(worn, health_share, now);
        armour.iter().map(|a| round(a * k / 100.0)).collect()
    }
}
