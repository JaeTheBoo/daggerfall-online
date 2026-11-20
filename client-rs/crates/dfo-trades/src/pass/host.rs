//! The season host's rule parts (`src/scenes/seasonHost.js`): when a fissure is built and let go, when its camp is
//! stood, when a character saw it cleared and how long it stays quiet, the tremor's beats, the map's card, and the
//! Resonant Maul asked of the service. The meshes, lights, sounds, bursts and the boss bar are drawn elsewhere.

use std::collections::BTreeMap;

use dfo_society::guild_words::Words;
use serde_json::{Map, Value};

use super::words as sw;
use super::world::{tremor_at, Fissure};

/// A fissure is built for a player this near (m), and let go past a fifth more.
pub const SEASON_BUILD_M: f64 = 700.0;
pub const SEASON_STEAM_M: f64 = 160.0;
pub const SEASON_STEAM_MS: f64 = 2400.0;
pub const SEASON_HUM_M: f64 = 45.0;
pub const SEASON_HUM_MS: f64 = 2100.0;
/// Its constructs are sprung by a player this near its heart, stand on a ring this far out, and are given up past
/// `SEASON_LEAVE_M`.
pub const SEASON_SPRING_M: f64 = 90.0;
pub const SEASON_RING_M: [f64; 2] = [7.0, 10.0];
pub const SEASON_LEAVE_M: f64 = 260.0;
/// A fissure a character saw cleared is quiet for it this long; a peer's camp nobody spoke for this long is gone; a
/// stand is tried again no sooner than this.
pub const SEASON_QUIET_MS: f64 = 20.0 * 60_000.0;
pub const SEASON_ORPHAN_MS: f64 = 10_000.0;
pub const SEASON_RESTAND_MS: f64 = 5000.0;
pub const SEASON_ALERT_M: f64 = 25.0;
/// The Colossus's traits, and its bar for a player this near.
pub const COLOSSUS_TRAITS: [&str; 3] = ["warded", "stormproof", "bladeturning"];
pub const COLOSSUS_BAR_M: f64 = 60.0;
pub const TREMOR_KICK_MS: f64 = 350.0;
pub const TREMOR_DUST_MS: f64 = 1500.0;
pub const SEASON_QUIET_STORE: &str = "dagger:fissureQuiet";
/// The Maul is the service's to give: asked this many times, this far apart, while no answer comes back.
pub const SEASON_MAUL_ASKS: u32 = 3;
pub const SEASON_MAUL_ASK_MS: f64 = 4000.0;
pub const SEASON_MAUL_HELD_STORE: &str = "dagger:maulHeld";
pub const SEASON_MAUL_REASK_MS: f64 = 30_000.0;

/// `fissureBucket(key)`: the collider's bucket its wreckage stands under.
pub fn fissure_bucket(key: &str) -> String {
    format!("brass:{key}")
}

/// What a frame does with one of the stage's fissures, by the player's distance to its heart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// Not built, and too far to build.
    Skip,
    /// Built, and now past the let-go distance.
    Leave,
    /// Built, or built now.
    Keep,
}
pub fn presence(built: bool, d: f64) -> Presence {
    if !built && d > SEASON_BUILD_M {
        Presence::Skip
    } else if built && d > SEASON_BUILD_M * 1.2 {
        Presence::Leave
    } else {
        Presence::Keep
    }
}
/// What the camp does by the distance: given up (walked off), stood if it may be, or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampReach {
    GiveUp,
    MaybeStand,
    Hold,
}
pub fn camp_reach(d: f64) -> CampReach {
    if d > SEASON_LEAVE_M {
        CampReach::GiveUp
    } else if d <= SEASON_SPRING_M {
        CampReach::MaybeStand
    } else {
        CampReach::Hold
    }
}

/// What `maybeStand` reads of a fissure's camp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandAsk {
    /// Foes on their way, mine standing, a peer's copies.
    pub pending: u32,
    pub own_live: u32,
    pub pup_live: u32,
    pub stand_at: f64,
    /// When this character saw it cleared.
    pub quiet_at: Option<f64>,
    /// A peer sprang its site, and how long ago it was last spoken for.
    pub peer_sprang: bool,
    pub peer_held_ago: f64,
}
/// `maybeStand`'s word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandWord {
    No,
    Stand,
    /// Its peer went quiet: its sites forgotten, then stood.
    ForgetPeerThenStand,
}
pub fn should_stand(a: &StandAsk, t: f64) -> StandWord {
    if a.pending > 0 || a.own_live > 0 || a.pup_live > 0 || t - a.stand_at < SEASON_RESTAND_MS {
        return StandWord::No;
    }
    if a.quiet_at.is_some_and(|q| t - q < SEASON_QUIET_MS) {
        return StandWord::No;
    }
    if a.peer_sprang {
        if a.peer_held_ago.is_nan() || a.peer_held_ago < SEASON_ORPHAN_MS {
            return StandWord::No;
        }
        return StandWord::ForgetPeerThenStand;
    }
    StandWord::Stand
}

/// The fissures this device's characters saw cleared: `<who>|<fissure>` to when (`readQuiet`, `keepQuiet`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuietBook(pub BTreeMap<String, f64>);
impl QuietBook {
    /// The store's text read: finite numbers alone.
    pub fn read(text: Option<&str>) -> QuietBook {
        let m = serde_json::from_str::<Value>(text.unwrap_or("{}")).ok();
        QuietBook(
            m.as_ref()
                .and_then(Value::as_object)
                .map(|o| {
                    o.iter().filter_map(|(k, v)| v.as_f64().filter(|x| x.is_finite()).map(|x| (k.clone(), x))).collect()
                })
                .unwrap_or_default(),
        )
    }
    /// `quietKey`: the character's own.
    pub fn key(who: &str, fissure: &str) -> String {
        format!("{who}|{fissure}")
    }
    pub fn at(&self, key: &str) -> Option<f64> {
        self.0.get(key).copied()
    }
    /// A fissure seen cleared at `t`, its stale neighbours dropped; answers the store's text.
    pub fn keep(&mut self, key: String, t: f64) -> String {
        self.0.insert(key, t);
        self.0.retain(|_, at| t - *at < SEASON_QUIET_MS);
        // a whole number written as JS writes it, no ".0"
        let num = |v: f64| if v.fract() == 0.0 && v.abs() < 9e15 { Value::from(v as i64) } else { Value::from(v) };
        Value::Object(self.0.iter().map(|(k, v)| (k.clone(), num(*v))).collect::<Map<_, _>>()).to_string()
    }
}

/// The tremor's beats this host keeps: the hour said, the last kick and dust.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TremorBeat {
    pub hour: f64,
    pub kick_at: f64,
    pub dust_at: f64,
}
impl Default for TremorBeat {
    fn default() -> Self {
        TremorBeat { hour: f64::NAN, kick_at: f64::NEG_INFINITY, dust_at: f64::NEG_INFINITY }
    }
}
/// What a frame of the tremor does: the stage's line said (once an hour), the camera kicked, dust raised.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quake {
    pub say: Option<String>,
    pub kick: Option<f64>,
    pub dust: bool,
}
impl TremorBeat {
    /// `quake(t, feet)`: `feet` whether the player stands in the world (the dust and the rumble are at its feet).
    pub fn frame(&mut self, w: &dyn Words, t: f64, feet: bool) -> Quake {
        let mut q = Quake::default();
        let Some(tr) = tremor_at(t) else { return q };
        if self.hour != tr.hour {
            self.hour = tr.hour;
            self.kick_at = f64::NEG_INFINITY;
            self.dust_at = f64::NEG_INFINITY;
            q.say = Some(sw::tremor_text(w, tr.stage).unwrap_or_default());
        }
        if t - self.kick_at >= TREMOR_KICK_MS {
            self.kick_at = t;
            q.kick = Some(tr.kick);
        }
        if feet && t - self.dust_at >= TREMOR_DUST_MS {
            self.dust_at = t;
            q.dust = true;
        }
        q
    }
}

/// The map's card for a fissure (`mapMarks`).
#[derive(Clone, Debug, PartialEq)]
pub struct FissureCard {
    pub key: String,
    pub px: i64,
    pub py: i64,
    pub heart: bool,
    pub label: String,
    pub title: String,
    pub lines: Vec<String>,
}
pub fn fissure_card(w: &dyn Words, f: &Fissure, under_gate: bool) -> FissureCard {
    let heart = f.h_site.is_some();
    let title = if heart { sw::fissure_heart(w) } else { sw::fissure_name(w) };
    let mut lines =
        vec![sw::fissure_near(w, &f.near), if heart { sw::fissure_wakes(w) } else { sw::fissure_guards(w) }];
    if under_gate {
        lines.push(sw::fissure_quiet(w));
    }
    FissureCard { key: f.key.clone(), px: f.px, py: f.py, heart, label: format!("{title}, {}", f.near), title, lines }
}

/// How the Maul's asks ended.
#[derive(Clone, Debug, PartialEq)]
pub enum MaulClaim {
    /// The service said yes (its answer's `day`): the piece is minted with the claim's id.
    Yes { day: Value },
    /// A refusal: today's taken, the stage closed, no session.
    Refused,
    /// No answer to any ask.
    NoAnswer,
    /// The ask threw: nothing more is asked.
    Thrown,
}
/// `claimMaul(rid, proof)`: asked up to SEASON_MAUL_ASKS times while no answer comes back. `ask` answers the service's
/// reply (`None`: it threw); `wait` pauses; `say_taken` is the line why no Maul came.
pub fn claim_maul(
    ask: &mut dyn FnMut() -> Option<Value>,
    wait: &mut dyn FnMut(f64),
    say_taken: &mut dyn FnMut(),
) -> MaulClaim {
    for i in 0..SEASON_MAUL_ASKS {
        if i > 0 {
            wait(SEASON_MAUL_ASK_MS);
        }
        let Some(a) = ask() else { return MaulClaim::Thrown };
        if a.get("ok").is_some_and(|v| v == &Value::Bool(true)) {
            return MaulClaim::Yes { day: a.get("data").and_then(|d| d.get("day")).cloned().unwrap_or(Value::Null) };
        }
        let e = a.get("error").and_then(Value::as_str);
        if e == Some("taken") {
            say_taken();
        }
        let unreached = e == Some("offline")
            || e == Some("server")
            || a.get("status").and_then(Value::as_f64).unwrap_or(0.0) >= 500.0;
        if !unreached {
            return MaulClaim::Refused;
        }
    }
    MaulClaim::NoAnswer
}

/// A Maul held on the device from its mint until a save holding it lands (`readHeld`): its claim's day and the
/// character's `who`.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldMaul {
    pub day: Value,
    pub who: String,
    pub taken: bool,
    pub ask_at: f64,
}
/// A piece's ledger id: sixteen lowercase hex (`ITEM_UID_RE`).
pub fn item_uid_ok(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// The held Mauls the store's text keeps: by a well-formed id, with a character.
pub fn read_held(text: Option<&str>) -> Vec<(String, HeldMaul)> {
    let v = serde_json::from_str::<Value>(text.unwrap_or("{}")).ok();
    let Some(o) = v.as_ref().and_then(Value::as_object) else { return vec![] };
    o.iter()
        .filter(|(rid, h)| item_uid_ok(rid) && h.get("who").is_some_and(Value::is_string))
        .map(|(rid, h)| {
            let day = h.get("day").filter(|d| !d.is_null()).cloned().unwrap_or(Value::Null);
            let who = h["who"].as_str().unwrap_or("").to_string();
            (rid.clone(), HeldMaul { day, who, taken: false, ask_at: f64::NEG_INFINITY })
        })
        .collect()
}
