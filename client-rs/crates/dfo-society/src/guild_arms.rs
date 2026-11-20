//! Other guilds' arms as this client knows them (`src/net/guild/guildArmsBook.js`): each guild tag's heraldry and
//! logo, asked of the account service in batches as names come into view, kept ten minutes. The JS asks on a timer
//! and a promise; here the caller drives it: [`ArmsBook::ask_soon`] says when to ask and which tags, and
//! [`ArmsBook::answered`] takes the service's answer. The heraldry's shape is `src/net/heraldryLaw.js`'s.

use crate::guild_law::tag_shape_ok;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// How long a guild's arms stay fresh, the least gap between two asks, and the most tags one ask carries.
pub const ARMS_FRESH_MS: f64 = 10.0 * 60_000.0;
pub const ARMS_ASK_GAP_MS: f64 = 2_000.0;
pub const ARMS_ASK_MAX: usize = 32;

/// `HERALDRY_COLOURS`' keys, in order.
pub const HERALDRY_COLOURS: [&str; 16] = [
    "azure", "crimson", "gold", "argent", "sable", "vert", "purpure", "tenne", "sanguine", "celeste", "murrey",
    "ochre", "teal", "rose", "ash", "umber",
];
/// The colour that means no heraldry chosen (`HERALDRY_UNHELD`).
pub const HERALDRY_UNHELD: &str = "ash";
/// `HERALDRY_DEVICES`.
pub const HERALDRY_DEVICES: [&str; 40] = [
    "wolf", "bear", "boar", "stag", "lion", "eagle", "raven", "dragon", "serpent", "fish", "tower", "gate", "crown",
    "sword", "axe", "hammer", "bow", "shield", "sun", "moon", "star", "eye", "rose", "tree", "skull", "key", "anchor",
    "ship", "horse", "spider", "hand", "flame", "scales", "book", "chalice", "dagger", "owl", "bat", "swords", "anvil",
];
/// `HERALDRY_DIVISIONS`.
pub const HERALDRY_DIVISIONS: [&str; 8] =
    ["plain", "pale", "fess", "bend", "bend-sinister", "quarterly", "chevron", "saltire"];

fn colour(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|k| HERALDRY_COLOURS.contains(k))
}

/// `heraldryOf(raw)`: a heraldry made whole and legal (field, border, device; a division with its second field; a
/// charge colour), or `None`.
pub fn heraldry_of(raw: Option<&Value>) -> Option<Value> {
    let o = raw?.as_object()?;
    let field = colour(o.get("field"))?;
    let border = colour(o.get("border"))?;
    let device = o.get("device").and_then(Value::as_str).filter(|d| HERALDRY_DEVICES.contains(d))?;
    if field == HERALDRY_UNHELD || field == border {
        return None;
    }
    // a destructuring default: only an absent key reads 'plain' (or null)
    let division = match o.get("division") {
        None => "plain",
        Some(v) => v.as_str().filter(|d| HERALDRY_DIVISIONS.contains(d))?,
    };
    let field2 = o.get("field2").filter(|v| !v.is_null());
    let charge = o.get("charge").filter(|v| !v.is_null());
    let parted = division != "plain";
    let field2 = if parted {
        let f2 = colour(field2).filter(|f| *f != HERALDRY_UNHELD && *f != field)?;
        if f2 == border {
            return None;
        }
        Some(f2)
    } else {
        if field2.is_some() {
            return None;
        }
        None
    };
    let charge = match charge {
        Some(c) => Some(colour(Some(c)).filter(|c| *c != field)?),
        None => None,
    };
    let ink = charge.unwrap_or(border);
    if ink == field || (parted && Some(ink) == field2) {
        return None;
    }
    let mut out = Map::new();
    out.insert("field".into(), field.into());
    out.insert("border".into(), border.into());
    out.insert("device".into(), device.into());
    if let Some(f2) = field2 {
        out.insert("division".into(), division.into());
        out.insert("field2".into(), f2.into());
    }
    if let Some(c) = charge.filter(|c| *c != border) {
        out.insert("charge".into(), c.into());
    }
    Some(Value::Object(out))
}

/// `heraldryKey(raw)`: a heraldry as one string, '' for none.
pub fn heraldry_key(raw: Option<&Value>) -> String {
    let Some(h) = heraldry_of(raw) else { return String::new() };
    let s = |k: &str| h.get(k).and_then(Value::as_str).unwrap_or("");
    let base = format!("{}|{}|{}", s("field"), s("border"), s("device"));
    if h.get("division").is_some() || h.get("charge").is_some() {
        let division = h.get("division").and_then(Value::as_str).unwrap_or("plain");
        format!("{base}|{division}|{}|{}", s("field2"), s("charge"))
    } else {
        base
    }
}

/// A guild's arms: its heraldry and approved logo.
#[derive(Clone, Debug, PartialEq)]
pub struct Arms {
    pub heraldry: Option<Value>,
    pub logo: Option<String>,
}

/// `armsKey(arms)`.
pub fn arms_key(arms: Option<&Arms>) -> String {
    let h = arms.and_then(|a| a.heraldry.as_ref());
    format!("{}#{}", heraldry_key(h), arms.and_then(|a| a.logo.as_deref()).unwrap_or(""))
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    arms: Arms,
    name: Option<String>,
    at: f64,
}

/// What [`ArmsBook::ask_soon`] wants of the caller.
#[derive(Clone, Debug, PartialEq)]
pub enum AskPlan {
    /// Nothing now.
    Nothing,
    /// Call [`ArmsBook::timer_fired`] after this many ms.
    Timer(f64),
    /// Ask the service's `arms(tags)`, then [`ArmsBook::answered`].
    Ask(Vec<String>),
}

/// The book (`src/net/guild/guildArmsBook.js`' module state). `door` is whether the service can be asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArmsBook {
    arms: BTreeMap<String, Entry>,
    wanted: Vec<String>,
    pub door: bool,
    asking: bool,
    asked_at: Option<f64>,
    timer: bool,
    version: u64,
    own: Option<String>,
    hall: Option<Arms>,
}

impl ArmsBook {
    /// `armsVersion()`: moves when a guild's arms change.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// `noteGuildArms(tag, heraldry, logo, name)`: a guild's arms as heard; a name not given keeps the one known.
    pub fn note(&mut self, tag: &str, heraldry: Option<&Value>, logo: Option<&Value>, name: Option<&Value>, now: f64) {
        if !tag_shape_ok(tag) {
            return;
        }
        let h = heraldry_of(heraldry);
        let l = logo.and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string);
        let was = self.arms.get(tag).cloned();
        self.wanted.retain(|t| t != tag);
        let name = match name {
            Some(Value::String(s)) => Some(s.clone()),
            _ => was.as_ref().and_then(|w| w.name.clone()),
        };
        let changed = was
            .as_ref()
            .is_none_or(|w| heraldry_key(w.arms.heraldry.as_ref()) != heraldry_key(h.as_ref()) || w.arms.logo != l);
        self.arms.insert(tag.to_string(), Entry { arms: Arms { heraldry: h, logo: l }, name, at: now });
        if changed {
            self.version += 1;
        }
    }

    /// `guildArmsOf(tag)`: the arms known; a tag unknown or stale is wanted, and an ask may be due.
    pub fn arms_of(&mut self, tag: &str, now: f64) -> (Option<Arms>, AskPlan) {
        if !tag_shape_ok(tag) {
            return (None, AskPlan::Nothing);
        }
        let e = self.arms.get(tag).cloned();
        let mut plan = AskPlan::Nothing;
        if e.as_ref().is_none_or(|e| now - e.at > ARMS_FRESH_MS) {
            if !self.wanted.iter().any(|t| t == tag) {
                self.wanted.push(tag.to_string());
            }
            plan = self.ask_soon(now);
        }
        (e.map(|e| e.arms), plan)
    }

    /// `noteOwnGuild(tag)`.
    pub fn note_own(&mut self, tag: Option<&str>) {
        self.own = tag.filter(|t| tag_shape_ok(t)).map(str::to_string);
    }

    /// `ownGuildArms()`.
    pub fn own_arms(&mut self, now: f64) -> (Option<Arms>, AskPlan) {
        match self.own.clone() {
            Some(t) => self.arms_of(&t, now),
            None => (None, AskPlan::Nothing),
        }
    }

    /// `noteHallArms(arms)`: the hall's arms the character stands in, and its guild's.
    pub fn note_hall(&mut self, arms: Option<&Value>, now: f64) {
        let obj = arms.filter(|a| a.is_object() || a.is_array());
        self.hall = obj.map(|a| Arms {
            heraldry: heraldry_of(a.get("heraldry")),
            logo: a.get("logo").and_then(Value::as_str).map(str::to_string),
        });
        if let Some(a) = obj {
            if let Some(tag) = a.get("tag").and_then(Value::as_str) {
                let null = Value::Null;
                let logo = a.get("logo").unwrap_or(&null);
                let name = a.get("name").unwrap_or(&null);
                self.note(tag, a.get("heraldry"), Some(logo), Some(name), now);
            }
        }
    }

    /// `hallArms()`.
    pub fn hall_arms(&self) -> Option<&Arms> {
        self.hall.as_ref()
    }

    /// `askSoon()`: ask now (at most `ARMS_ASK_MAX` tags), or after the gap.
    pub fn ask_soon(&mut self, now: f64) -> AskPlan {
        if self.asking || !self.door || self.wanted.is_empty() {
            return AskPlan::Nothing;
        }
        let wait = ARMS_ASK_GAP_MS - self.asked_at.map_or(f64::INFINITY, |at| now - at);
        if wait > 0.0 {
            if self.timer {
                return AskPlan::Nothing;
            }
            self.timer = true;
            return AskPlan::Timer(wait);
        }
        self.asking = true;
        self.asked_at = Some(now);
        AskPlan::Ask(self.wanted.iter().take(ARMS_ASK_MAX).cloned().collect())
    }

    /// The gap's timer ran out.
    pub fn timer_fired(&mut self, now: f64) -> AskPlan {
        self.timer = false;
        self.ask_soon(now)
    }

    /// The service's answer to an ask of `tags` (`{ ok, data: { arms } }`; `None` for a failed ask): each tag's arms
    /// noted, then the next ask if more are wanted.
    pub fn answered(&mut self, tags: &[String], r: Option<&Value>, now: f64) -> AskPlan {
        let ok = r.is_some_and(|r| r.get("ok").is_some_and(|v| dfo_sheet::jsval::JsNum::from_value(v).truthy()));
        if ok {
            let empty = Value::Object(Map::new());
            let got =
                r.and_then(|r| r.get("data")).and_then(|d| d.get("arms")).filter(|v| !v.is_null()).unwrap_or(&empty);
            for t in tags {
                let a = got.get(t.as_str());
                let field = |k: &str| a.and_then(|a| a.get(k)).filter(|v| !v.is_null());
                let null = Value::Null;
                self.note(
                    t,
                    field("heraldry"),
                    Some(field("logo").unwrap_or(&null)),
                    Some(field("name").unwrap_or(&null)),
                    now,
                );
            }
        }
        self.asking = false;
        self.ask_soon(now)
    }

    /// The tags wanted, in the order asked for.
    pub fn wanted(&self) -> &[String] {
        &self.wanted
    }
}

/// `guildLogoSrc(id)`: the logo's address through the door's `logoUrl`.
pub fn guild_logo_src(id: Option<&str>, logo_url: Option<&dyn Fn(&str) -> String>) -> Option<String> {
    Some(logo_url?(id?))
}

/// `peerGuildTag(id)`: what the peer tag reader said, where it is a guild tag.
pub fn peer_guild_tag(read: Option<&Value>) -> Option<String> {
    read.and_then(Value::as_str).filter(|t| tag_shape_ok(t)).map(str::to_string)
}

/// `peerHoldsCloth(id)`: the peer cloth reader said exactly true.
pub fn peer_holds_cloth(read: Option<&Value>) -> bool {
    read == Some(&Value::Bool(true))
}
