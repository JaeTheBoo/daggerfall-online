//! The lamp (`src/systems/lampKeeper.js`): one day in twenty-five a shop's keeper stands as Kludge Town's street lamp,
//! the same keeper for every client in the room that day, and speaking to it earns the account the I Love Lamp title
//! (the account service grants it; the page only says what it was told).

use std::collections::HashSet;

use crate::js::{imul, t, to_int32, to_uint32, SeededRng};

pub const LAMP_KEEPER_ODDS: f64 = 25.0;
pub const LAMP_KEEPER_ARCHIVE: f64 = 182.0;
pub const LAMP_KEEPER_RECORDS: [f64; 3] = [0.0, 1.0, 2.0];
/// The classic picture: TEXTURE.197 record 6.
pub const LAMP_CLASSIC: (i64, i64) = (197, 6);
/// The port's own key its picture is uploaded under.
pub const LAMP_ARCHIVE: i64 = 38232;
pub const LAMP_TITLE: &str = "ilovelamp";
/// The pick's own stream ('LAMP').
pub const LAMP_SALT: u32 = 0x4c41_4d50;

/// `isShop(buildingType)` (src/systems/shopStock.js): the nine shops.
pub fn is_shop(building_type: f64) -> bool {
    [0.0, 2.0, 5.0, 6.0, 7.0, 8.0, 9.0, 12.0, 13.0].contains(&building_type)
}

/// An interior person as the pick reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Person {
    pub texture_archive: Option<f64>,
    pub texture_record: Option<f64>,
    pub faction_id: Option<f64>,
    pub position: Option<f64>,
}

/// Where the person stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Where {
    pub building_type: f64,
    pub building_faction_id: f64,
    pub building_key: f64,
    pub map_id: f64,
    pub day: f64,
}

impl Default for Where {
    fn default() -> Self {
        Where { building_type: -1.0, building_faction_id: 0.0, building_key: 0.0, map_id: 0.0, day: 0.0 }
    }
}

/// `isLampCandidate(pn, buildingType, buildingFactionId)`: a keeper's picture, or the shop's own faction, in a shop.
pub fn is_lamp_candidate(pn: Option<&Person>, building_type: f64, building_faction_id: f64) -> bool {
    let Some(pn) = pn else { return false };
    is_shop(building_type)
        && ((pn.texture_archive == Some(LAMP_KEEPER_ARCHIVE)
            && pn.texture_record.is_some_and(|r| LAMP_KEEPER_RECORDS.contains(&r)))
            || (building_faction_id != 0.0
                && !building_faction_id.is_nan()
                && pn.faction_id == Some(building_faction_id)))
}

/// `isLampKeeper(pn, where)`: one seeded draw of the town, the building, the day and the person's place.
pub fn is_lamp_keeper(pn: Option<&Person>, w: Where) -> bool {
    if !is_lamp_candidate(pn, w.building_type, w.building_faction_id) {
        return false;
    }
    let pos = pn.and_then(|p| p.position).unwrap_or(0.0);
    let seed = to_uint32(w.map_id) as i32
        ^ imul(to_int32(w.building_key), 0x9e37_79b1_u32 as i32)
        ^ imul(to_int32(w.day), 0x85eb_ca6b_u32 as i32)
        ^ imul(to_int32(pos), 0xc2b2_ae35_u32 as i32)
        ^ LAMP_SALT as i32;
    (SeededRng::new(seed as u32).next_f64() * LAMP_KEEPER_ODDS).floor() == 0.0
}

/// `lampLines(day)`: the day's two lines.
pub fn lamp_lines(day: f64) -> [String; 2] {
    let n = 4;
    let i = ((to_int32(day) % n) + n) % n;
    let (a, b) = match i {
        0 => ("The lamp regards you.", "\"Yes, I am a lamp. No, I do not wish to discuss it. Are you buying or not?\""),
        1 => (
            "The lamp flickers, a little embarrassed.",
            "\"I was an ordinary shopkeeper until the business in Kludge Town. Now I am a lamp. Trade has never been better.\"",
        ),
        2 => ("The flame leans toward you.", "\"Do not stare at the wick, friend. It is rude, and it is also my face.\""),
        _ => (
            "The lamp burns a little brighter.",
            "\"Twenty years behind this counter and nobody has ever asked how the lamp is doing. You are the first. I love you. I mean - I love lamp.\"",
        ),
    };
    [t(a, &[]), t(b, &[])]
}

/// `LAMP_TEXT`: the rest of what it says, and what is said of it.
pub mod lamp_text {
    pub const NAME: &str = "Lamp";
    pub const TRADE: &str = "Trade";
    pub const LEAVE: &str = "Leave";
    pub const GRANTED: &str = "The lamp glows warmly. You have earned the title I Love Lamp.";
    pub const GUEST: &str = "Add a username to your account to keep the title I Love Lamp.";
    pub const OFFLINE: &str = "I Love Lamp is a title for your account. Speak to a lamp online to earn it.";
    pub const SIGNIN: &str = "Sign in to an account to earn the title I Love Lamp.";
}

/// What a press on the lamp did (`speak()`'s answer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spoke {
    Granted,
    Held,
    Guest,
    Signin,
    Offline,
    Busy,
    Failed,
    Done,
    /// The service is asked now: `answered` follows with its answer.
    Asking,
}

impl Spoke {
    /// The JS word.
    pub fn as_str(self) -> &'static str {
        match self {
            Spoke::Granted => "granted",
            Spoke::Held => "held",
            Spoke::Guest => "guest",
            Spoke::Signin => "signin",
            Spoke::Offline => "offline",
            Spoke::Busy => "busy",
            Spoke::Failed => "failed",
            Spoke::Done => "done",
            Spoke::Asking => "asking",
        }
    }
}

/// The account service's answer to a claim.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Claim {
    pub ok: bool,
    pub granted: bool,
    pub why: Option<String>,
    pub error: Option<String>,
}

/// The title's carrier (`createLampTitle`): one per page. `say` lines and the `announce` banner are handed back.
#[derive(Clone, Debug, Default)]
pub struct LampTitle {
    busy: bool,
    done: bool,
    /// Whose answers these are: None before the first press, `Some(None)` for no account.
    whose: Option<Option<String>>,
    told: HashSet<&'static str>,
    /// The account asked for while busy.
    asking: Option<Option<String>>,
}

/// One press's outcome: what it did, the lines it says, and whether the title's banner rises.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Press {
    pub spoke: Spoke,
    pub said: Vec<String>,
    pub announce: bool,
}

impl LampTitle {
    fn tell(&mut self, k: &'static str, text: &str, said: &mut Vec<String>) {
        if self.told.insert(k) {
            said.push(text.into());
        }
    }

    /// `speak()` up to its ask: `account` the signed-in id now; `has_claim` false where the host has no service.
    pub fn speak(&mut self, account: Option<&str>, has_claim: bool) -> Press {
        let id = account.map(str::to_string);
        let mut said = Vec::new();
        if self.whose.as_ref() != Some(&id) {
            self.whose = Some(id.clone());
            self.done = false;
            self.told.clear();
        }
        let spoke = if self.done {
            Spoke::Done
        } else if !has_claim {
            self.tell("offline", lamp_text::OFFLINE, &mut said);
            Spoke::Offline
        } else if self.busy {
            Spoke::Busy
        } else {
            self.busy = true;
            self.asking = Some(id);
            Spoke::Asking
        };
        Press { spoke, said, announce: false }
    }

    /// The claim's answer (`None` for a throw: offline), read for `account` signed in now.
    pub fn answered(&mut self, account: Option<&str>, a: Option<Claim>) -> Press {
        self.busy = false;
        let id = self.asking.take().unwrap_or(None);
        let a = a.unwrap_or(Claim { error: Some("offline".into()), ..Claim::default() });
        let mut said = Vec::new();
        let mut announce = false;
        let spoke = if account.map(str::to_string) != id {
            Spoke::Failed
        } else if a.ok && a.granted {
            self.done = true;
            said.push(lamp_text::GRANTED.into());
            announce = true;
            Spoke::Granted
        } else if a.ok && a.why.as_deref() == Some("held") {
            self.done = true;
            Spoke::Held
        } else if a.ok && a.why.as_deref() == Some("guest") {
            self.tell("guest", lamp_text::GUEST, &mut said);
            Spoke::Guest
        } else if matches!(a.error.as_deref(), Some("no-session" | "auth")) {
            self.tell("signin", lamp_text::SIGNIN, &mut said);
            Spoke::Signin
        } else {
            Spoke::Failed
        };
        Press { spoke, said, announce }
    }
}
