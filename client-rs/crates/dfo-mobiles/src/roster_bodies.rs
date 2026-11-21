//! The roster's actors and the living world's people as their sprites show them (src/characters/rosterBodies.js): the
//! actor a body lane stands for a record (a strike counted off the swings, a hurt off the hits, its fall and its size),
//! and which look a resident wears - their class's in its sprite, a still picture's kind's garments, else the street's
//! outfit their own sprite wears - each off their own id's seed, so they are one person wherever they are drawn.
//!
//! The looks themselves are other ports' (src/characters/foeBodies.js rosterLook, src/characters/folkBodies.js folkLookOf, src/characters/wardrobe.js dressPerson):
//! [`resident_look`] answers which one to build and with what.

use dfo_society::lw_seed::text_seed;

/// A key a host changed (a swing's, a hurt's): a finite number or a string; None is no key.
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    Num(f64),
    Text(String),
}
fn key_of(k: Option<Key>) -> Option<Key> {
    k.filter(|k| !matches!(k, Key::Num(n) if !n.is_finite()))
}

/// The actor the lane stands for a record, rewritten each frame.
#[derive(Clone, Debug, PartialEq)]
pub struct RosterActor {
    pub yaw: f64,
    pub moving: bool,
    pub running: bool,
    pub drawn: bool,
    pub swings: u32,
    /// The pose's strike, 1..6, off the swing count.
    pub strike: u32,
    pub hits: u32,
    /// 0 standing, else the death's roll + 1.
    pub dead: i32,
    pub scale: f64,
    swing_key: Option<Key>,
    hit_key: Option<Key>,
}
impl Default for RosterActor {
    fn default() -> Self {
        RosterActor {
            yaw: 0.0,
            moving: false,
            running: false,
            drawn: true,
            swings: 0,
            strike: 1,
            hits: 0,
            dead: 0,
            scale: 1.0,
            swing_key: None,
            hit_key: None,
        }
    }
}

/// What a frame tells the actor (rosterActor's options).
#[derive(Clone, Debug, PartialEq)]
pub struct RosterFrame {
    pub yaw: f64,
    pub moving: bool,
    pub running: bool,
    pub swing_key: Option<Key>,
    pub hit_key: Option<Key>,
    pub dead: f64,
    pub scale: f64,
    pub drawn: bool,
}
impl Default for RosterFrame {
    fn default() -> Self {
        RosterFrame {
            yaw: 0.0,
            moving: false,
            running: false,
            swing_key: None,
            hit_key: None,
            dead: 0.0,
            scale: 1.0,
            drawn: true,
        }
    }
}

impl RosterActor {
    /// rosterActor: this frame laid on the actor.
    pub fn update(&mut self, o: RosterFrame) -> &RosterActor {
        self.yaw = if o.yaw.is_finite() { o.yaw } else { 0.0 };
        self.drawn = o.drawn;
        self.moving = o.moving;
        self.running = o.moving && o.running;
        let (sk, hk) = (key_of(o.swing_key), key_of(o.hit_key));
        if sk != self.swing_key {
            if sk.is_some() {
                self.swings = (self.swings + 1) & 0xffff;
            }
            self.swing_key = sk;
        }
        if hk != self.hit_key {
            if hk.is_some() {
                self.hits = (self.hits + 1) & 0xffff;
            }
            self.hit_key = hk;
        }
        self.strike = 1 + self.swings % 6;
        self.dead = if o.dead > 0.0 { dfo_js::to_int32(o.dead) } else { 0 };
        self.scale = if o.scale > 0.0 { o.scale } else { 1.0 };
        self
    }
}

/// STILL_WARDROBE: what a still picture's kind wears (the wardrobe's role), by the resident's job.
pub fn still_wardrobe(job: &str) -> Option<&'static str> {
    Some(match job {
        "courtier" => "noble",
        "priest" => "priest",
        "keeper" | "merchant" => "merchant",
        _ => return None,
    })
}

/// A resident as residentLook reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resident {
    pub id: String,
    pub cls: Option<u16>,
    pub female: bool,
    pub race: Option<String>,
    pub job: String,
    pub archive: u16,
    pub civvies: Option<u16>,
    pub face: u32,
    pub gender: u32,
}

/// Which look a resident wears, and what it is built from.
#[derive(Clone, Debug, PartialEq)]
pub enum ResidentLook {
    /// src/characters/foeBodies.js rosterLook: their class's look in their own race and sex.
    Class { mobile_type: u16, gender: &'static str, seed: u32, race: Option<String> },
    /// src/characters/wardrobe.js dressPerson: a still picture's kind's garments.
    Still {
        race: String,
        gender: &'static str,
        face_index: u32,
        role: &'static str,
        seed: u32,
        cut: Option<&'static str>,
    },
    /// src/characters/folkBodies.js folkLookOf: the street's outfit their own sprite wears.
    Folk { archive: u16, face: u32, gender: u32, guard: bool, race: String, seed: u32 },
}

/// residentLook: `cls` the class the sprite is armed in now (default the resident's own), `guard` the watch's
/// uniform on, `still` a still picture.
pub fn resident_look(res: &Resident, still: bool, cls: Option<Option<u16>>, guard: bool) -> ResidentLook {
    let seed = text_seed(&res.id);
    let gender = if res.female { "female" } else { "male" };
    if let Some(t) = cls.unwrap_or(res.cls) {
        return ResidentLook::Class { mobile_type: t, gender, seed, race: res.race.clone() };
    }
    let race = res.race.clone().unwrap_or_else(|| "Breton".to_string());
    if let Some(role) = still.then(|| still_wardrobe(&res.job)).flatten() {
        let cut = (role == "priest").then_some("robe");
        return ResidentLook::Still { race, gender, face_index: seed % 10, role, seed, cut };
    }
    ResidentLook::Folk {
        archive: if guard { res.archive } else { res.civvies.unwrap_or(res.archive) },
        face: res.face,
        gender: res.gender,
        guard,
        race,
        seed,
    }
}

/// residentWalkerActor's choice: the look a walking resident wears in what the row wears now, or None where their
/// picture stands (a beggar sits or lies at their pitch). Answers (look, drawn): drawn when armed in a class.
pub fn resident_walker_look(
    res: &Resident,
    still_role: Option<&str>,
    still: bool,
    cls: Option<u16>,
    guard: bool,
) -> Option<(ResidentLook, bool)> {
    let role = if still { still_role } else { None };
    if role == Some("beggar") {
        return None;
    }
    let cls = if still { None } else { cls };
    Some((resident_look(res, still, Some(cls), guard), cls.is_some()))
}
