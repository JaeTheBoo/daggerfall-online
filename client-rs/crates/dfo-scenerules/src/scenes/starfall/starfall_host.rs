//! The fallen star's defence (`src/scenes/starfall/starfallHost.js` `createStarfallHost`), its rules as plain
//! structs: the blows each account's character saw land on each star (kept across a reload), the cell's credited word,
//! one leash, whether I hold the coven, the master lost or handed on, the word to the star's cell and the ledger's
//! moves said at the star. The sky, the crater, the foes' bodies and the sounds are the drawing thread's and the host's.
//!
//! CLIENT-DECIDES:
//! - src/scenes/starfall/starfallHost.js:217 `blowStore.set`: the blows this character saw land on a star are counted on this machine and
//!   kept in its own storage; the word's `hb` carries them to the relay, which never lowers or checks them beyond its
//!   cap. The server needs the landed blows from the game server (`starKillTag` kills and the star's damage).
//! - src/scenes/starfall/starfallHost.js:938 `owner`: the owner's machine stands every wave, the master and its circle (its careers and
//!   places off the ledger) and judges the wave cleared (`wc`). The server needs the foes it stood and their falls.

use dfo_events::starfall::client::{star_word_key, star_word_of, Mine, StarWord, STAR_RESAY_MS};
use dfo_events::starfall::coven::Master;
use dfo_events::starfall::law::{
    P_BREATH, P_HELD, P_LOST, P_MASTER, P_WAVE, STAR_BLOWS_WIRE_MAX, STAR_LOST_DARK, STAR_LOW_LIGHT, STAR_ORPHAN_MS,
    STAR_WORD_MS,
};
use serde_json::{Map, Value};

use crate::js::{is_safe_integer, string_to_number, t, to_int32};

/// `STAR_BLOWS_STORE`: the storage key of the blows kept across a reload.
pub const STAR_BLOWS_STORE: &str = "dagger:starBlows";
/// `STAR_RESTAND_MS`: a master none of whose site stands is stood again this long after.
pub const STAR_RESTAND_MS: f64 = 4000.0;
/// `STAR_YIELD_MS`: a screen that handed the master on holds the star again only this long after.
pub const STAR_YIELD_MS: f64 = 2.0 * STAR_ORPHAN_MS;

/// `blowStore(storage)`: the blows each account's character saw land on each star, by `who|key`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StarBlows {
    pub map: Map<String, Value>,
}

impl StarBlows {
    /// The store read back from storage's text (anything unreadable is empty; JSON.parse's object or array kept).
    pub fn load(text: Option<&str>) -> Self {
        let v: Value = serde_json::from_str(text.unwrap_or("{}")).unwrap_or(Value::Null);
        let map = match v {
            Value::Object(m) => m,
            // an array is an object to the JS: its slots are keys "0", "1", ...
            Value::Array(a) => a.into_iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
            _ => Map::new(),
        };
        StarBlows { map }
    }
    /// `get(who, key)`: a whole count, else 0.
    pub fn get(&self, who: &str, key: &str) -> f64 {
        self.map.get(&format!("{who}|{key}")).and_then(Value::as_f64).filter(|v| is_safe_integer(*v)).unwrap_or(0.0)
    }
    /// `set(who, key, n, night)`: kept, and every count of a night before the last let go.
    pub fn set(&mut self, who: &str, key: &str, n: f64, night: f64) {
        self.map.insert(format!("{who}|{key}"), crate::js::number(n));
        let night_of = |k: &str| {
            let last = k.rsplit('|').next().unwrap_or(k);
            string_to_number(last.split('.').next().unwrap_or(last))
        };
        self.map.retain(|k, _| night_of(k) >= night - 1.0);
    }
}

/// A star's own copy of my count (`S.hb`, read once a character).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StarCount {
    pub who: Option<String>,
    pub hb: f64,
}

impl StarCount {
    /// `blowsOf(S)`: my count at star `key`, read from the store when the character changes.
    pub fn blows_of(&mut self, store: &StarBlows, who: &str, key: &str) -> f64 {
        if self.who.as_deref() != Some(who) {
            self.who = Some(who.to_string());
            self.hb = store.get(who, key);
        }
        self.hb
    }
}

/// `creditedSaid(key, n, hm)`: the cell's word of what I was credited at star `key` of night `n` - never under my
/// count, never lowering it. `star` the star while it stands here.
pub fn credited_said(store: &mut StarBlows, mut star: Option<&mut StarCount>, who: &str, key: &str, n: f64, hm: f64) {
    if !is_safe_integer(hm) || !(0.0..=STAR_BLOWS_WIRE_MAX).contains(&hm) {
        return;
    }
    let had = match star.as_deref_mut() {
        Some(s) => s.blows_of(store, who, key),
        None => store.get(who, key),
    };
    if hm <= had {
        return;
    }
    if let Some(s) = star {
        s.hb = hm;
    }
    store.set(who, key, hm, n);
}

/// `leashSlipped(S, t, inside)`: an owner outside the word's reach STAR_ORPHAN_MS gives the star up. `away_at` NaN
/// while inside.
pub fn leash_slipped(away_at: &mut f64, t: f64, inside: bool) -> bool {
    if inside {
        *away_at = f64::NAN;
        return false;
    }
    if !away_at.is_finite() {
        *away_at = t;
    }
    t - *away_at >= STAR_ORPHAN_MS
}

/// `holds(S)`: whether I hold the star's foes, and whether a quiet peer is forgotten on the way.
pub fn star_holds(peer_sprang: bool, peer_held_ago: f64) -> (bool, bool) {
    if peer_sprang {
        if !(peer_held_ago >= STAR_ORPHAN_MS) {
            return (false, false);
        }
        return (true, true);
    }
    (true, false)
}

/// `masterLost(S)`: whether to stand the master again - none of its site seen for STAR_RESTAND_MS. `lost_at` NaN
/// while one is seen.
pub fn master_lost(lost_at: &mut f64, now: f64, seen: bool) -> bool {
    if seen {
        *lost_at = f64::NAN;
        return false;
    }
    if !lost_at.is_finite() {
        *lost_at = now;
    }
    now - *lost_at >= STAR_RESTAND_MS
}

/// `defend`'s gate on owning the star: online at its cell, a foe pool, its place known, my feet inside the word's
/// reach, holding it, and past the yield after a master handed on.
pub fn may_own(online: bool, known: bool, inside: bool, holds: bool, t: f64, yield_at: f64) -> bool {
    online && known && inside && holds && t - yield_at >= STAR_YIELD_MS
}

/// `defend`'s `over`: held, its ledger held or lost, or the star not yet fallen.
pub fn star_over(held: bool, p: Option<f64>, fallen: bool) -> bool {
    held || p == Some(P_HELD) || p == Some(P_LOST) || !fallen
}

/// `word(S, t)`'s schedule: every STAR_WORD_MS, at once when it changes and once more STAR_RESAY_MS after.
#[derive(Clone, Debug, PartialEq)]
pub struct StarWordClock {
    word_at: f64,
    said_key: Option<String>,
    resay_at: f64,
}

impl Default for StarWordClock {
    fn default() -> Self {
        StarWordClock { word_at: f64::NEG_INFINITY, said_key: None, resay_at: f64::INFINITY }
    }
}

impl StarWordClock {
    /// The word for star (n, k) at pixel (px, py), sent when due; `send` answers whether it went.
    #[allow(clippy::too_many_arguments)]
    pub fn word(
        &mut self,
        t: f64,
        n: f64,
        k: f64,
        px: f64,
        py: f64,
        mine: &Mine,
        level: f64,
        send: impl FnOnce(&StarWord) -> bool,
    ) {
        let w = star_word_of(n, k, px, py, mine, level);
        let key = star_word_key(&w);
        let changed = self.said_key.as_deref() != Some(key.as_str());
        if !changed && t - self.word_at < STAR_WORD_MS && t < self.resay_at {
            return;
        }
        if !send(&w) {
            return;
        }
        self.resay_at = if changed { t + STAR_RESAY_MS } else { f64::INFINITY };
        self.word_at = t;
        self.said_key = Some(key);
    }
}

/// A star's ledger as the moves read it: its phase, wave, light and why it was lost.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarLedger {
    pub p: f64,
    pub w: f64,
    pub lt: f64,
    pub why: f64,
}

/// `STAR_AT_TEXT.wave(w)`.
pub fn wave_call(w: f64) -> String {
    let i = (f64::from(to_int32(w)).clamp(1.0, 4.0) as usize) - 1;
    let (key, en) = [
        ("starfall.wave.1", "The coven comes for the star!"),
        ("starfall.wave.2", "What the coven called comes out of the dark."),
        ("starfall.wave.3", "What the coven made comes for the star."),
        ("starfall.wave.4", "Mephala's own join the fight."),
    ][i];
    t(key, en, &serde_json::json!({}))
}

/// `ledgerSaid(S, L, was)`: the ledger's moves said at the star, each with its once-a-star id - none for a first
/// ledger (`was` None). `m` the night's master, `heart` a Heart-Star.
pub fn ledger_said(l: &StarLedger, was: Option<&StarLedger>, m: &Master, heart: bool) -> Vec<(String, String)> {
    let Some(was) = was else { return Vec::new() };
    let e = serde_json::json!({});
    let mut out = Vec::new();
    if l.p == P_WAVE && was.w != l.w {
        out.push((format!("wave{}", crate::js::number_to_string(l.w)), wave_call(l.w)));
    }
    if l.p == P_BREATH && was.p == P_WAVE {
        out.push((
            format!("breath{}", crate::js::number_to_string(l.w)),
            t("starfall.at.breath", "The star's light steadies.", &e),
        ));
    }
    if l.lt <= STAR_LOW_LIGHT && !(was.lt <= STAR_LOW_LIGHT) && l.p != P_LOST {
        out.push(("low".into(), t("starfall.at.low", "The star is going dark!", &e)));
    }
    if l.p == P_MASTER && was.p != P_MASTER {
        out.push(("master".into(), m.call.clone()));
    }
    if l.p == P_HELD && was.p != P_HELD {
        let text = if heart {
            t("starfall.at.heldHeart", "The Heart-Star is held. Its thread burns away.", &e)
        } else {
            t("starfall.at.held", "The star is held. Its thread burns away.", &e)
        };
        out.push(("held".into(), text));
    }
    if l.p == P_LOST && was.p != P_LOST {
        let text = if l.why == STAR_LOST_DARK {
            t("starfall.at.lost", "The coven has taken the star.", &e)
        } else {
            t("starfall.at.dawn", "Dawn. The coven pulls the last light home.", &e)
        };
        out.push(("lost".into(), text));
    }
    out
}

/// `STAR_AT_TEXT.circleBroken(her)`: through the text table, as every other star line.
pub fn circle_broken(her: bool) -> String {
    let her = serde_json::json!({ "her": if her { "yes" } else { "no" } });
    t("starfall.at.circleBroken", "{her, select, yes {Her} other {Its}} circle is broken.", &her)
}

/// `starfallStands(now)`: the festival runs, or its last star still stands into the hour after it.
pub fn starfall_stands(now: f64) -> bool {
    use dfo_events::starfall::law::{starfall_runs, STAR_AFTER_MS, STAR_LIFE_MS};
    starfall_runs(now) || starfall_runs(now - STAR_LIFE_MS - STAR_AFTER_MS)
}

/// `step()`'s phase stepping: each of the night's sites (n, k, px, py) with its key and clock phase, none that has not
/// begun or is gone.
pub fn star_phases(sites: &[[f64; 4]], t: f64) -> Vec<(String, &'static str)> {
    use dfo_events::starfall::client::{star_clock_phase, star_held_key};
    sites
        .iter()
        .filter_map(|&[n, k, px, py]| {
            let phase = star_clock_phase(n, k, t);
            (phase != "none" && phase != "gone").then(|| (star_held_key(n, k, px, py), phase))
        })
        .collect()
}

/// `nearest()`: of the stars (place known, phase, heart), the index of the one nearest my feet within STAR_HUD_M -
/// fallen or standing after.
pub fn nearest_star(stars: &[(bool, &str, [f64; 3])], feet: Option<[f64; 3]>) -> Option<usize> {
    let f = feet?;
    let mut best = None;
    let mut bd = dfo_events::starfall::client::STAR_HUD_M;
    for (i, (known, phase, heart)) in stars.iter().enumerate() {
        if !known || (*phase != "fallen" && *phase != "after") {
            continue;
        }
        let d = crate::js::jsmath::hypot2(heart[0] - f[0], heart[2] - f[2]);
        if d <= bd {
            bd = d;
            best = Some(i);
        }
    }
    best
}

/// A hold as a cell or the hub said it: its top names, its count and when.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub top: Value,
    pub c: f64,
    pub at: Value,
}

/// What a star word (`src/net/wire.js validStarOut`) asks of the host.
#[derive(Clone, Debug, PartialEq)]
pub enum StarEvent {
    /// Nothing more.
    None,
    /// My receipt (`rc`), for the rewards.
    Receipt(Value),
    /// A star's first hold (`hd`): the host says its region's line where its site is found.
    HeldFirst { key: String },
    /// A cell's ledger (`st`): my credited count (`hm`) to read, and the moves to say against the ledger before.
    Ledger { key: String, was: Option<Value> },
}

/// The star words kept: the holds and each star's last ledger, by `starHeldKey`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StarWords {
    pub held: std::collections::BTreeMap<String, Held>,
    pub ledgers: std::collections::BTreeMap<String, Value>,
}

/// What the host does with a star word (`onStar`), in its order.
#[derive(Clone, Debug, PartialEq)]
pub enum StarSay {
    /// `rewards.receipt(w.r)`.
    Receipt(Value),
    /// `say(line, 'star:<n>.<s>')`: a star's first hold, said once a star and only in its theatre.
    Say(String),
    /// `creditedSaid(key, w.n, w.hm)`: my own credited blows on the ledger.
    Credited { key: String, n: f64, hm: Value },
    /// `ledgerSaid(S, w, was)`: the moves against the ledger before, for a star this machine stands.
    Moves { key: String, was: Option<Value> },
}

/// A first hold's line, said where the JS says it: a line, not said yet for the star (`S?.said.has('heldRegion')`; a
/// star this machine does not stand says it unmarked), and the site in the Bay's theatre (lane 0) or in mine.
pub fn held_region_said(
    line: Option<String>,
    said: Option<&mut std::collections::HashSet<String>>,
    site_lane: f64,
    my_lane: f64,
) -> Option<String> {
    let line = line?;
    if said.as_ref().is_some_and(|s| s.contains("heldRegion")) || !(site_lane == 0.0 || site_lane == my_lane) {
        return None;
    }
    if let Some(s) = said {
        s.insert("heldRegion".into());
    }
    Some(line)
}

impl StarWords {
    /// `onStar(w)`.
    pub fn on_star(&mut self, w: &Value) -> StarEvent {
        use dfo_events::starfall::client::star_held_key;
        if !w.is_object() {
            return StarEvent::None;
        }
        let k = w.get("k").and_then(Value::as_str);
        if k == Some("rc") {
            return StarEvent::Receipt(w.get("r").cloned().unwrap_or(Value::Null));
        }
        let g = |v: &Value, key: &str| v.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN);
        if k == Some("hds") {
            for row in w.get("l").and_then(Value::as_array).into_iter().flatten() {
                let i = |n: usize| row.get(n).and_then(Value::as_f64).unwrap_or(f64::NAN);
                let key = star_held_key(i(0), i(1), i(2), i(3));
                let at = row.get(4).cloned().unwrap_or(Value::Null);
                self.held.entry(key).or_insert(Held { top: Value::Array(vec![]), c: 0.0, at });
            }
            return StarEvent::None;
        }
        let key = star_held_key(g(w, "n"), g(w, "s"), g(w, "px"), g(w, "py"));
        if k == Some("hd") {
            // `!held.get(key)?.c`: no hold yet, or one with no count
            let first = self.held.get(&key).is_none_or(|h| h.c == 0.0 || h.c.is_nan());
            let c = w.get("c").and_then(Value::as_f64).unwrap_or(f64::NAN);
            let top = w.get("top").cloned().unwrap_or(Value::Null);
            let at = w.get("at").cloned().unwrap_or(Value::Null);
            self.held.insert(key.clone(), Held { top, c, at });
            return if first { StarEvent::HeldFirst { key } } else { StarEvent::None };
        }
        let was = self.ledgers.insert(key.clone(), w.clone());
        StarEvent::Ledger { key, was }
    }

    /// `onStar(w)` with the host's own steps: `site_of(key)` the night's site for a held star (its reference and its
    /// lane, `site?.lane ?? 0`), `said` the said-sets of the stars this machine stands (by key), `my_lane` mine.
    pub fn host_on_star(
        &mut self,
        w: &Value,
        my_lane: f64,
        site_of: &dyn Fn(&str) -> (Option<dfo_events::starfall::client::StarSiteRef<'static>>, f64),
        said: &mut std::collections::HashMap<String, std::collections::HashSet<String>>,
    ) -> Vec<StarSay> {
        match self.on_star(w) {
            StarEvent::None => vec![],
            StarEvent::Receipt(r) => vec![StarSay::Receipt(r)],
            StarEvent::HeldFirst { key } => {
                let (site, lane) = site_of(&key);
                let h = &self.held[&key];
                let line = dfo_events::starfall::client::star_held_line(site.as_ref(), &h.top, h.c);
                held_region_said(line, said.get_mut(&key), lane, my_lane).map(StarSay::Say).into_iter().collect()
            }
            StarEvent::Ledger { key, was } => {
                let n = w.get("n").and_then(Value::as_f64).unwrap_or(f64::NAN);
                let hm = w.get("hm").cloned().unwrap_or(Value::Null);
                let mut out = vec![StarSay::Credited { key: key.clone(), n, hm }];
                if said.contains_key(&key) {
                    out.push(StarSay::Moves { key, was });
                }
                out
            }
        }
    }
}
