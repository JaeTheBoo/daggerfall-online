//! `src/scenes/gsVitalsHost.js`: this player's health as the game server counts it. While the server runs the room's
//! foes and its welcome says it counts this player (`vt`), the page reports its health, magicka and fatigue when they
//! move (`vit`, at most every GS_VIT_REPORT_MS), with the last word of the count it applied, the potions it drank, the
//! items and services it used, and what its damage door kept off each blow the server rolled. The server's own `vit`
//! cuts the count, or calls this player dead.
//!
//! The JS timer that sends a report held by the pace is [`VitalsHost::timer_at`]: the driver calls
//! [`VitalsHost::fire_timer`] when it is due.

use super::{js_round, Mode, Send};
use crate::js::num;
use dfo_wire::gs::js::{count, finite, get, nullish, safe_integer};
use dfo_wire::gs::other::{DECLARES_PER_REPORT, DECLARE_POTIONS};
use dfo_wire::gs::{
    door_step, GS_GUARD_REGISTRIES, GS_RISE_SAY_MS, GS_VIT_CLAIMS_MAX, GS_VIT_MOST,
    GS_VIT_REPORT_MS, VIT_WORD_MAX,
};
use serde_json::{json, Map, Value};

/// The player's pools as the page holds them; a pool the entity lacks is NaN.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vitals {
    /// Health and its most.
    pub health: f64,
    /// The most health.
    pub max_health: f64,
    /// Magicka.
    pub magicka: f64,
    /// The most magicka.
    pub max_magicka: f64,
    /// Fatigue.
    pub fatigue: f64,
    /// The most fatigue (`maxFatigue(entity)`).
    pub max_fatigue: f64,
}

/// What the door did to one blow (`closeDoorTrace()`'s entry): the evasion, each registry's points, the Shield's,
/// then a death save or the guild's mercy.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DoorSeen {
    /// The registry that evaded the blow.
    pub evade: Option<String>,
    /// Each registry's points kept off.
    pub kept: Vec<(String, f64)>,
    /// The Shield's points.
    pub shield: f64,
    /// The registry of a death save.
    pub save: Option<String>,
    /// The guild's mercy.
    pub mercy: bool,
}

/// What the vitals host tells the game.
#[derive(Debug, Clone, PartialEq)]
pub enum VitalsEvent {
    /// The server called this player dead: the player's own death runs (`forcePlayerDeath`).
    Died,
    /// The server cut the count: the pools were set to the server's (already written to the [`Vitals`]).
    Cut,
}

/// What the page knows at a pump.
#[derive(Debug, Clone, Copy)]
pub struct VitalsCtx {
    /// The server runs this room's foes (`foes.live`).
    pub live: bool,
    /// The world's mode.
    pub mode: Mode,
    /// The last cast whose verdict the page applied (`magic.seen`).
    pub cast_seen: u32,
}

fn registry_of(name: &str) -> f64 {
    GS_GUARD_REGISTRIES
        .iter()
        .position(|r| *r == name)
        .map_or(0.0, |i| i as f64 + 1.0)
}

fn points(n: f64) -> f64 {
    js_round(n * 100.0) / 100.0
}

/// `doorClaims`: the claims a report makes for word `w`'s blow. A step no registry names is left out, so it sticks.
pub fn door_claims(w: f64, seen: &DoorSeen) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    if let Some(e) = &seen.evade {
        if registry_of(e) > 0.0 {
            out.push([w, door_step::EVADE, registry_of(e)]);
        }
        return out;
    }
    for (name, n) in &seen.kept {
        if registry_of(name) > 0.0 && points(*n) > 0.0 {
            out.push([w, registry_of(name), points(*n)]);
        }
    }
    if seen.shield > 0.0 && points(seen.shield) > 0.0 {
        out.push([w, door_step::SHIELD, points(seen.shield)]);
    }
    match &seen.save {
        Some(s) if registry_of(s) > 0.0 => out.push([w, door_step::SAVE, registry_of(s)]),
        _ if seen.mercy => out.push([w, door_step::MERCY, 0.0]),
        _ => {}
    }
    out
}

/// `readGsVitDown`: `(w, c, d, cm, cf)`, or None for anything malformed.
pub fn read_vit_down(f: &Value) -> Option<(f64, f64, bool, f64, f64)> {
    let g = |k| get(f, k);
    let w = g("w");
    if !(count(w) && w?.as_f64()? < VIT_WORD_MAX) {
        return None;
    }
    let w = w?.as_f64()?;
    if !nullish(g("d")) {
        return (g("d")?.as_f64() == Some(1.0) && nullish(g("c")))
            .then_some((w, 0.0, true, 0.0, 0.0));
    }
    let cut_ok = |v: Option<&Value>| {
        nullish(v)
            || (finite(v)
                && v.and_then(Value::as_f64)
                    .is_some_and(|n| n > 0.0 && n < GS_VIT_MOST))
    };
    let n = |v: Option<&Value>| v.and_then(Value::as_f64).unwrap_or(0.0);
    if (!nullish(g("cm")) || !nullish(g("cf")))
        && cut_ok(g("c"))
        && cut_ok(g("cm"))
        && cut_ok(g("cf"))
    {
        return Some((w, n(g("c")), false, n(g("cm")), n(g("cf"))));
    }
    let c = g("c");
    (finite(c) && n(c) > 0.0 && n(c) < GS_VIT_MOST).then(|| (w, n(c), false, 0.0, 0.0))
}

/// The vitals host for one socket.
#[derive(Debug, Clone)]
pub struct VitalsHost {
    on: bool,
    n: f64,
    w: f64,
    sent_at: f64,
    last: String,
    timer_at: Option<f64>,
    fell: bool,
    fell_in: Option<Mode>,
    rose_at: f64,
    drunk: Vec<f64>,
    poured: Vec<f64>,
    claims: Vec<[f64; 3]>,
    used: Vec<f64>,
    placed: Vec<f64>,
    out_cold: bool,
}

impl Default for VitalsHost {
    fn default() -> Self {
        Self::new()
    }
}

impl VitalsHost {
    /// A host that counts nothing yet.
    pub fn new() -> Self {
        Self {
            on: false,
            n: 0.0,
            w: 0.0,
            sent_at: f64::NEG_INFINITY,
            last: String::new(),
            timer_at: None,
            fell: false,
            fell_in: None,
            rose_at: f64::NEG_INFINITY,
            drunk: Vec::new(),
            poured: Vec::new(),
            claims: Vec::new(),
            used: Vec::new(),
            placed: Vec::new(),
            out_cold: false,
        }
    }

    /// What the hello says: this client reports its health.
    pub fn hello() -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("vt".into(), json!(1));
        m
    }

    /// The server counts this player's health.
    pub fn on(&self) -> bool {
        self.on
    }
    /// The last word of the server's count this page applied.
    pub fn word(&self) -> f64 {
        self.w
    }
    /// The last report's number.
    pub fn number(&self) -> f64 {
        self.n
    }
    /// When the held report is due, or None.
    pub fn timer_at(&self) -> Option<f64> {
        self.timer_at
    }
    /// The claims waiting for a report.
    pub fn claims(&self) -> &[[f64; 3]] {
        &self.claims
    }

    fn served(&self, ctx: &VitalsCtx) -> bool {
        self.on && ctx.live && ctx.mode.roomed()
    }

    /// A bottle drunk (`setPotionListener`): its kinds (`health`, `magicka`, `other`) and its recipe.
    pub fn potion(&mut self, kinds: &[&str], recipe: f64, ctx: &VitalsCtx) {
        if !self.served(ctx) {
            return;
        }
        for k in kinds {
            let code = match *k {
                "health" => DECLARE_POTIONS[0],
                "magicka" => DECLARE_POTIONS[1],
                "other" => DECLARE_POTIONS[2],
                _ => continue,
            };
            if self.drunk.len() < DECLARES_PER_REPORT {
                self.drunk.push(code);
            }
        }
        if recipe.fract() == 0.0 && recipe != 0.0 && self.poured.len() < DECLARES_PER_REPORT {
            self.poured.push(recipe);
        }
    }
    /// An item used that gives the pools at once (`setItemUseListener`), by its template.
    pub fn item_used(&mut self, template: f64, ctx: &VitalsCtx) {
        if self.served(ctx) && self.used.len() < DECLARES_PER_REPORT {
            self.used.push(template);
        }
    }
    /// A building's service used (`setPlaceUseListener`), by its code.
    pub fn place_used(&mut self, code: f64, ctx: &VitalsCtx) {
        if self.served(ctx) && self.placed.len() < DECLARES_PER_REPORT {
            self.placed.push(code);
        }
    }
    /// The player collapsed from exhaustion: said at once.
    pub fn out_cold(&mut self, now: f64, ctx: &VitalsCtx, vit: &Vitals, send: Send) {
        if !self.served(ctx) {
            return;
        }
        self.out_cold = true;
        self.pump(now, ctx, vit, send);
    }

    /// The held report's timer came due.
    pub fn fire_timer(&mut self, now: f64, ctx: &VitalsCtx, vit: &Vitals, send: Send) {
        self.timer_at = None;
        self.pump(now, ctx, vit, send);
    }

    /// A report when the vitals moved, a word came, something was drunk or the door kept something off, at most
    /// every GS_VIT_REPORT_MS. Whether one went.
    pub fn pump(&mut self, now: f64, ctx: &VitalsCtx, vit: &Vitals, send: Send) -> bool {
        if !self.served(ctx) {
            return false;
        }
        let whole = |v: f64| {
            if v.is_finite() {
                v.floor().max(0.0)
            } else {
                0.0
            }
        };
        let v = [
            whole(vit.health),
            whole(vit.max_health),
            whole(vit.magicka),
            whole(vit.max_magicka),
            whole(vit.fatigue),
            whole(vit.max_fatigue),
        ];
        if v[0] <= 0.0 {
            if !self.fell {
                self.fell_in = Some(ctx.mode);
            }
            self.fell = true;
        } else if self.fell {
            // a respawn out of a dungeon or a building is no rise in its room, whose socket stands until the body moves
            if Some(ctx.mode) == self.fell_in {
                self.rose_at = now;
            }
            self.fell = false;
            self.last.clear();
        }
        let rising = now - self.rose_at < f64::from(GS_RISE_SAY_MS);
        let cv = ctx.cast_seen;
        let key = format!(
            "{},{},{},{},{},{},{},{}",
            self.w, v[0], v[1], v[2], v[3], v[4], v[5], cv
        );
        if key == self.last
            && !self.out_cold
            && self.drunk.is_empty()
            && self.poured.is_empty()
            && self.claims.is_empty()
            && self.used.is_empty()
            && self.placed.is_empty()
        {
            return false;
        }
        // a rise no report said yet goes at once: until the server hears it, it answers none of this player's swings
        let wait = if self.rose_at > self.sent_at || self.out_cold {
            0.0
        } else {
            f64::from(GS_VIT_REPORT_MS) - (now - self.sent_at)
        };
        if wait > 0.0 {
            self.timer_at.get_or_insert(now + wait);
            return false;
        }
        self.n += 1.0;
        let told = std::mem::take(&mut self.drunk);
        let bottles = std::mem::take(&mut self.poured);
        let said: Vec<[f64; 3]> = self
            .claims
            .drain(..self.claims.len().min(GS_VIT_CLAIMS_MAX))
            .collect();
        let items = std::mem::take(&mut self.used);
        let places = std::mem::take(&mut self.placed);
        let list = |l: &[f64]| Value::Array(l.iter().map(|x| num(*x)).collect());
        let mut f = Map::new();
        f.insert("t".into(), json!("vit"));
        f.insert("n".into(), num(self.n));
        f.insert("w".into(), num(self.w));
        for (k, x) in ["h", "hm", "m", "mm", "f", "fm"].iter().zip(v) {
            f.insert((*k).into(), num(x));
        }
        if !places.is_empty() {
            f.insert("pl".into(), list(&places));
        }
        f.insert("cv".into(), json!(cv));
        if !told.is_empty() {
            f.insert("u".into(), list(&told));
        }
        if !bottles.is_empty() {
            f.insert("p".into(), list(&bottles));
        }
        if !said.is_empty() {
            f.insert(
                "g".into(),
                Value::Array(said.iter().map(|c| list(c)).collect()),
            );
        }
        if rising {
            f.insert("rz".into(), json!(1));
        }
        if !items.is_empty() {
            f.insert("it".into(), list(&items));
        }
        if self.out_cold {
            f.insert("x".into(), json!(1));
        }
        if !send(&Value::Object(f)) {
            self.used.splice(0..0, items);
            self.placed.splice(0..0, places);
            self.drunk.splice(0..0, told);
            self.poured.splice(0..0, bottles);
            self.claims.splice(0..0, said);
            return false;
        }
        self.timer_at = None;
        self.out_cold = false;
        self.last = if rising { String::new() } else { key };
        self.sent_at = now;
        if !self.claims.is_empty() {
            self.pump(now, ctx, vit, send);
        }
        true
    }

    /// The welcome's word: the server counts this player's health, or it does not. Each welcome starts afresh.
    pub fn welcome(&mut self, counted: bool) {
        *self = Self {
            on: counted,
            fell_in: self.fell_in,
            ..Self::new()
        };
    }

    /// A `harm` or `fx` frame is about to land: when the server counts its word, the damage door's trace opens for
    /// it (`openDoorTrace`), its rolls on the blow's seed where it carries one. Answers the word and the seed, or
    /// None when no trace opens. Close it with [`VitalsHost::saw_close`] whether the blow landed or not.
    pub fn saw_open(&self, harm: &Value) -> Option<(f64, Option<u32>)> {
        let w = get(harm, "w");
        if !self.on || !safe_integer(w) {
            return None;
        }
        let ev = get(harm, "ev");
        // the seed is a uint32 on the wire (readGsHarm); the low 32 bits hold any other, as `>>> 0` does
        let seed = safe_integer(ev)
            .then(|| {
                ev.and_then(Value::as_f64)
                    .map(|e| e.rem_euclid(4_294_967_296.0) as u32)
            })
            .flatten();
        Some((w.and_then(Value::as_f64).unwrap_or(0.0), seed))
    }

    /// The trace closed on word `w`'s blow: the word is applied, and what the door kept off it is claimed on the
    /// next report.
    pub fn saw_close(&mut self, w: f64, trace: &[DoorSeen]) {
        if w > self.w {
            self.w = w;
        }
        for seen in trace {
            self.claims.extend(door_claims(w, seen));
        }
    }

    /// A `vit` frame: a cut off this player's health, never to below 1, or a death the server called.
    pub fn apply(&mut self, frame: &Value, vit: &mut Vitals) -> Option<VitalsEvent> {
        if !self.on {
            return None;
        }
        let (w, c, d, cm, cf) = read_vit_down(frame)?;
        self.w = self.w.max(w);
        if d {
            if vit.health.is_nan() || vit.health <= 0.0 {
                return None;
            }
            vit.health = 0.0;
            return Some(VitalsEvent::Died);
        }
        if vit.health.is_nan() || vit.health <= 0.0 {
            return None;
        }
        let or0 = |x: f64| if x.is_nan() { 0.0 } else { x };
        if cm > 0.0 {
            vit.magicka = (or0(vit.magicka) - cm).max(0.0);
        }
        if cf > 0.0 {
            vit.fatigue = (or0(vit.fatigue) - cf).max(0.0);
        }
        vit.health = (vit.health - c).max(1.0);
        Some(VitalsEvent::Cut)
    }

    /// The socket closed or left the room: nothing is reported.
    pub fn stop(&mut self) {
        self.on = false;
        self.claims.clear();
        self.timer_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_evasion_claims_alone_and_mercy_only_without_a_save() {
        let seen = DoorSeen {
            evade: Some("sigilSets".into()),
            kept: vec![("lootPowers".into(), 3.0)],
            ..Default::default()
        };
        assert_eq!(door_claims(7.0, &seen), vec![[7.0, 7.0, 2.0]]);
        let seen = DoorSeen {
            kept: vec![("nope".into(), 3.0), ("firmament".into(), 1.234)],
            shield: 0.004,
            mercy: true,
            ..Default::default()
        };
        assert_eq!(
            door_claims(1.0, &seen),
            vec![[1.0, 4.0, 1.23], [1.0, 9.0, 0.0]]
        );
    }
}
