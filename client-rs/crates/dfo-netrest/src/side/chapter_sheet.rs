//! src/net/chapterSheet.js: the Chapters' sheet as the page last read it. The JS asks its door itself; here `refresh` says
//! when to ask, and the host hands the answer to `answer` (or `failed`).
//!
//! Full paths of the JS this module ports: `src/net/chapterSheet.js`.

use dfo_events::board::chapter::{chapter_season_of, hall_hidden, ChapterSeason};
use serde_json::{json, Map, Value};

use super::heraldry::heraldry_of;
use super::util::{js_num_str, js_trim, utf16_cmp};
use crate::js::is_safe_integer;

/// src/net/chapterSheet.js `SHEET_KEPT_MS`: how long a read stands.
pub const SHEET_KEPT_MS: f64 = 10.0 * 60_000.0;
/// src/net/chapterSheet.js `SHEET_STOPS`: the refusals that end the asking.
pub const SHEET_STOPS: [&str; 3] = ["chapters-closed", "no-session", "auth"];
/// src/net/npcChapterLaw.js `CHAPTER_ROLL_NAME_MAX`.
pub const CHAPTER_ROLL_NAME_MAX: usize = 32;
/// src/net/guild/guildLaw.js `GUILD_NAME_MAX`.
pub const GUILD_NAME_MAX: usize = 32;

fn u16_slice(s: &str, n: usize) -> String {
    String::from_utf16_lossy(&s.encode_utf16().take(n).collect::<Vec<_>>())
}

/// JS `String(v)` for a seat's kind (undefined as "undefined").
fn seat_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => js_num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Array(_)) | Some(Value::Object(_)) => "[object]".into(),
    }
}

/// src/net/npcChapterLaw.js `chapterRollSeatsOf`: the master, then up to three officers, as `(seat, name)`.
pub fn chapter_roll_seats_of(seats: Option<&Value>) -> Vec<(String, String)> {
    let Some(a) = seats.and_then(Value::as_array) else { return vec![] };
    let ok: Vec<(String, String)> = a
        .iter()
        .filter_map(|s| {
            let name = s.get("name")?.as_str().filter(|n| !js_trim(n).is_empty())?;
            Some((seat_string(s.get("seat")), u16_slice(js_trim(name), CHAPTER_ROLL_NAME_MAX)))
        })
        .collect();
    let of = |k: &'static str, n: usize| ok.iter().filter(move |s| s.0 == k).take(n).cloned();
    of("master", 1).chain(of("officer", 3)).collect()
}

/// src/net/npcChapterLaw.js `chapterPatronOf`: a patron guild as `{ id, name, tag }`, or None.
pub fn chapter_patron_of(p: Option<&Value>) -> Option<Value> {
    let p = p?;
    let id = p.get("id")?.as_str().filter(|id| {
        id.len() == 11 && id.starts_with('g') && id[1..].bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
    })?;
    let name = p.get("name")?.as_str().filter(|n| !js_trim(n).is_empty())?;
    let tag = p
        .get("tag")
        .and_then(Value::as_str)
        .filter(|t| (2..=4).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_uppercase()))
        .unwrap_or("");
    Some(json!({"id": id, "name": u16_slice(js_trim(name), GUILD_NAME_MAX), "tag": tag}))
}

/// src/net/chapterSheet.js `sheetPatronOf`: the patron with its arms.
fn sheet_patron_of(p: Option<&Value>) -> Option<Value> {
    let mut k = chapter_patron_of(p)?;
    let arms = heraldry_of(p.and_then(|p| p.get("heraldry"))).unwrap_or(Value::Null);
    k.as_object_mut()?.insert("heraldry".into(), arms);
    Some(k)
}

#[derive(Clone, Debug)]
struct Chapter {
    strength: f64,
    seats: Vec<(String, String)>,
    season: ChapterSeason,
    patron: Option<Value>,
}

fn opt_str(v: &Option<String>) -> Value {
    v.as_ref().map_or(Value::Null, |s| json!(s))
}
fn opt_num(v: Option<f64>) -> Value {
    v.map_or(Value::Null, |x| json!(x))
}

/// src/net/chapterSheet.js `createChapterSheet`: the sheet, its asking and its reads.
#[derive(Clone, Debug)]
pub struct ChapterSheet {
    strengths: Vec<(String, Chapter)>,
    read_at: f64,
    busy: bool,
    stopped: bool,
}

impl Default for ChapterSheet {
    fn default() -> Self {
        Self { strengths: Vec::new(), read_at: f64::NEG_INFINITY, busy: false, stopped: false }
    }
}

fn key(f: f64, r: f64) -> String {
    format!("{}|{}", js_num_str(f), js_num_str(r))
}

impl ChapterSheet {
    /// Nothing read.
    pub fn new() -> Self {
        Self::default()
    }

    /// `refresh`: whether to ask the door now (a stale sheet, none asked, not stopped).
    pub fn refresh(&mut self, now: f64) -> bool {
        if self.stopped || self.busy || now - self.read_at < SHEET_KEPT_MS {
            return false;
        }
        self.busy = true;
        self.read_at = now;
        true
    }

    /// The door's answer to the ask in flight (ignored when none is).
    pub fn answer(&mut self, r: Option<&Value>) {
        if !self.busy {
            return;
        }
        self.busy = false;
        let ok = crate::peer::util::truthy(r.and_then(|r| r.get("ok")));
        let chapters = r.and_then(|r| r.get("data")).and_then(|d| d.get("chapters")).and_then(Value::as_array);
        if let (true, Some(cs)) = (ok, chapters) {
            let mut next: Vec<(String, Chapter)> = Vec::new();
            for c in cs {
                let n = |k: &str| c.get(k).and_then(Value::as_f64);
                let (Some(f), Some(region), Some(strength)) = (
                    n("f").filter(|x| is_safe_integer(*x)),
                    n("region").filter(|x| is_safe_integer(*x)),
                    n("strength").filter(|x| x.is_finite()),
                ) else {
                    continue;
                };
                let ch = Chapter {
                    strength,
                    seats: chapter_roll_seats_of(c.get("seats")),
                    season: chapter_season_of(c),
                    patron: sheet_patron_of(c.get("patron")),
                };
                let k = key(f, region);
                match next.iter_mut().find(|(q, _)| *q == k) {
                    Some(e) => e.1 = ch,
                    None => next.push((k, ch)),
                }
            }
            self.strengths = next;
        } else if r.and_then(|r| r.get("error")).and_then(Value::as_str).is_some_and(|e| SHEET_STOPS.contains(&e)) {
            self.stopped = true;
            self.strengths.clear();
        }
    }

    /// The ask in flight failed; it is asked again at the next beat.
    pub fn failed(&mut self) {
        self.busy = false;
    }

    fn get(&self, f: f64, r: f64) -> Option<&Chapter> {
        let k = key(f, r);
        self.strengths.iter().find(|(q, _)| *q == k).map(|(_, c)| c)
    }

    /// `strengthOf`: the chapter's Strength as last read, or None; and whether to ask the door now.
    pub fn strength_of(&mut self, faction: f64, region: f64, now: f64) -> (Option<f64>, bool) {
        let ask = self.refresh(now);
        (self.get(faction, region).map(|c| c.strength), ask)
    }

    /// `chapterOf`: `{ strength, seats, ...season, patron }` as last read, or None; and whether to ask the door now.
    pub fn chapter_of(&mut self, faction: f64, region: f64, now: f64) -> (Option<Value>, bool) {
        let ask = self.refresh(now);
        let v = self.get(faction, region).map(|c| {
            let s = &c.season;
            let mut m = Map::new();
            m.insert("strength".into(), json!(c.strength));
            let seats: Vec<Value> = c.seats.iter().map(|(seat, name)| json!({"seat": seat, "name": name})).collect();
            m.insert("seats".into(), Value::Array(seats));
            m.insert("event".into(), opt_str(&s.event));
            m.insert("season".into(), opt_num(s.season));
            m.insert("rival".into(), opt_num(s.rival));
            m.insert("shut".into(), json!(s.shut));
            m.insert("doctrine".into(), opt_str(&s.doctrine));
            m.insert("sides".into(), s.sides.as_ref().map_or(Value::Null, |x| json!(x)));
            m.insert("heir".into(), opt_num(s.heir));
            m.insert("patron".into(), c.patron.clone().unwrap_or(Value::Null));
            Value::Object(m)
        });
        (v, ask)
    }

    /// `patronsIn`: a region's patron guilds, each once, never a hidden guild's chapter's - the most chapters first,
    /// then by name; and whether to ask the door now.
    pub fn patrons_in(&mut self, region: f64, now: f64) -> (Vec<Value>, bool) {
        let ask = self.refresh(now);
        let mut g: Vec<(Value, usize)> = Vec::new();
        for (k, s) in &self.strengths {
            let Some(p) = &s.patron else { continue };
            let mut parts = k.split('|').map(|x| x.parse::<f64>().unwrap_or(f64::NAN));
            let (f, r) = (parts.next().unwrap_or(f64::NAN), parts.next().unwrap_or(f64::NAN));
            if hall_hidden(f) || r != region {
                continue;
            }
            match g.iter_mut().find(|(q, _)| q["id"] == p["id"]) {
                Some(e) => e.1 += 1,
                None => g.push((p.clone(), 1)),
            }
        }
        let name = |v: &Value| v["name"].as_str().unwrap_or("").to_string();
        g.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| utf16_cmp(&name(&a.0), &name(&b.0))));
        (g.into_iter().map(|(p, _)| p).collect(), ask)
    }

    /// `stopped`: the Chapters are not this account's.
    pub fn stopped(&self) -> bool {
        self.stopped
    }
}
