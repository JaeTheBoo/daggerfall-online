//! The PvP flag: its law (src/systems/wild/pvpFlag.js) and the flag host's state (src/scenes/pvpFlagHost.js) - my flag,
//! every peer's skull and bar as the zone's referee says them, my combat lock and the last hits. The button, the keys
//! and the name layer's drawing stay with the host.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::hud::{pvp_hit_line, pvp_hits_add, pvp_lock_over_text, pvp_slew_text};
use super::js::{ceil, max, min, num_of, num_value, round, truthy};
use super::text::Text;
use super::villain::is_villain;

/// `PVP_FLAG` (pvpFlag.js): the lock after a PvP blow, the level the flag opens at, how often the referee says aggro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PvpFlagConsts {
    /// The combat lock, ms.
    pub lock_ms: f64,
    /// The level the flag opens at.
    pub level: f64,
    /// How often the referee says a fighter's aggro again, ms.
    pub say_ms: f64,
}

/// `PVP_FLAG` (src/systems/wild/pvpFlag.js).
pub const PVP_FLAG: PvpFlagConsts = PvpFlagConsts { lock_ms: 60_000.0, level: 30.0, say_ms: 10_000.0 };

/// The question `pvpFlagRefusal` answers (src/systems/wild/pvpFlag.js): may my flag go to `on` now?
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlagAsk {
    /// The state asked for.
    pub on: bool,
    /// My level.
    pub level: f64,
    /// My last PvP blow given or taken, ms.
    pub fight_at: f64,
    /// Now, ms.
    pub now: f64,
    /// I am a villain.
    pub red: bool,
}

impl Default for FlagAsk {
    fn default() -> Self {
        FlagAsk { on: false, level: 1.0, fight_at: f64::NEG_INFINITY, now: 0.0, red: false }
    }
}

/// Why the flag may not go to `on` now, or None (src/systems/wild/pvpFlag.js `pvpFlagRefusal`).
pub fn pvp_flag_refusal(q: &FlagAsk) -> Option<Text> {
    if q.on {
        return if q.level >= PVP_FLAG.level {
            None
        } else {
            Some(Text::num("pvp.flag.level", "PvP opens at level {n}.", "n", PVP_FLAG.level))
        };
    }
    if q.red {
        return Some(Text::new("pvp.flag.villain", "You are a villain. Your PvP flag stays on."));
    }
    let left = PVP_FLAG.lock_ms - (q.now - q.fight_at);
    if left > 0.0 {
        Some(Text::num(
            "pvp.flag.locked",
            "You are in combat. You can turn PvP off in {s} s.",
            "s",
            ceil(left / 1000.0),
        ))
    } else {
        None
    }
}

/// May the flag come down by the relay's clock (src/systems/wild/pvpFlag.js `pvpFlagCanDrop`)?
pub fn pvp_flag_can_drop(fight_at: f64, now: f64) -> bool {
    !(now - fight_at < PVP_FLAG.lock_ms)
}

/// Is a character of signed level `cl` too young for PvP (src/systems/wild/pvpFlag.js `pvpYoung`)? None: no level.
pub fn pvp_young(cl: Option<f64>) -> bool {
    matches!(cl, Some(c) if super::js::is_safe_int(c) && c < PVP_FLAG.level)
}

/// The aggro left on a fighter, ms (src/systems/wild/pvpFlag.js `pvpAggroLeft`).
pub fn pvp_aggro_left(fight_at: f64, now: f64) -> f64 {
    max(0.0, min(PVP_FLAG.lock_ms, PVP_FLAG.lock_ms - (now - fight_at)))
}

/// A skull's tint (src/ui/pvpSkull.js): white flagged, gold in aggro, red a villain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skull {
    /// Flagged.
    White,
    /// In aggro.
    Gold,
    /// A villain.
    Red,
}

impl Skull {
    /// The JS's name for it.
    pub fn as_str(self) -> &'static str {
        match self {
            Skull::White => "white",
            Skull::Gold => "gold",
            Skull::Red => "red",
        }
    }
}

/// A flagged fighter's bar, per cent (`wref` `bar`).
#[derive(Debug, Clone, PartialEq)]
pub struct PeerBar {
    /// Health, per cent (the word's value as said).
    pub h: Value,
    /// A Shield's share, per cent.
    pub s: Value,
}

/// What the host reads each call (src/scenes/pvpFlagHost.js's closures): the clock, the zone, my level and my id.
#[derive(Debug, Clone, Default)]
pub struct FlagCtx {
    /// Now, ms.
    pub now: f64,
    /// I stand in the zone (`wildHere`).
    pub zone: bool,
    /// My level as the player entity holds it.
    pub level: f64,
    /// My peer id (`online().id`).
    pub me: Option<String>,
}

/// A line the host says: mid-screen (for `PVP_SAY_S` when `lock`) and in the town talk.
#[derive(Debug, Clone, PartialEq)]
pub struct FlagSay {
    /// The line.
    pub line: Text,
    /// A combat timer's line (mid-screen 3 s).
    pub lock: bool,
}

/// What a call asks of the page: lines said, and my flag sent to the relay (`setWildFlag`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlagOut {
    /// The lines, in order.
    pub said: Vec<FlagSay>,
    /// The flags sent, in order.
    pub sent: Vec<bool>,
}

/// The flag host's state (src/scenes/pvpFlagHost.js `createPvpFlagHost`).
#[derive(Debug, Clone)]
pub struct PvpFlagHost {
    on: bool,
    fight_at: f64,
    peers: HashMap<String, f64>,
    bars: HashMap<String, PeerBar>,
    foes: HashMap<String, f64>,
    reds: HashSet<String>,
    villainy: Option<f64>,
    names: Vec<(String, String)>,
    hit_lines: Vec<String>,
    was_lock: bool,
}

impl Default for PvpFlagHost {
    fn default() -> Self {
        PvpFlagHost {
            on: false,
            fight_at: f64::NEG_INFINITY,
            peers: HashMap::new(),
            bars: HashMap::new(),
            foes: HashMap::new(),
            reds: HashSet::new(),
            villainy: None,
            names: Vec::new(),
            hit_lines: Vec::new(),
            was_lock: false,
        }
    }
}

/// `WILD_TEXT.stranger` (src/systems/wild/wildZone.js).
// shortcut: private copy of src/systems/wild/wildZone.js:WILD_TEXT.stranger (owned by module wild), dedupe at merge.
const STRANGER: &str = "Stranger";

fn id_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(v) => super::js::js_string(v),
        None => "undefined".into(),
    }
}

impl PvpFlagHost {
    /// A host with my flag down.
    pub fn new() -> Self {
        Self::default()
    }

    fn red(&self) -> bool {
        is_villain(self.villainy.unwrap_or(f64::NAN))
    }

    fn say(out: &mut FlagOut, line: Text, lock: bool) {
        out.said.push(FlagSay { line, lock });
    }

    fn set(&mut self, v: bool, out: &mut FlagOut) {
        self.on = v;
        out.sent.push(v);
    }

    /// The key or the button: up at once from level 30, down at once outside the lock (`toggle`).
    pub fn toggle(&mut self, ctx: &FlagCtx, out: &mut FlagOut) -> bool {
        if !self.on && !ctx.zone {
            return false;
        }
        let level = if ctx.level.is_nan() || ctx.level == 0.0 { 1.0 } else { ctx.level.trunc() };
        let ask = FlagAsk { on: !self.on, level, fight_at: self.fight_at, now: ctx.now, red: self.red() };
        if let Some(why) = pvp_flag_refusal(&ask) {
            let lock = self.on && pvp_aggro_left(self.fight_at, ctx.now) > 0.0;
            Self::say(out, why, lock);
            return false;
        }
        self.set(!self.on, out);
        let line = if self.on {
            Text::new("pvp.flag.on", "PvP is on. Flagged players can attack you.")
        } else {
            Text::new("pvp.flag.off", "PvP is off.")
        };
        Self::say(out, line, false);
        true
    }

    /// Out of the zone the flag comes down as soon as the lock and a villain's meter let it (`leave`).
    pub fn leave(&mut self, ctx: &FlagCtx, out: &mut FlagOut) -> bool {
        let ask = FlagAsk { on: false, fight_at: self.fight_at, now: ctx.now, red: self.red(), ..FlagAsk::default() };
        if !self.on || ctx.zone || pvp_flag_refusal(&ask).is_some() {
            return false;
        }
        self.set(false, out);
        Self::say(out, Text::new("pvp.flag.off", "PvP is off."), false);
        true
    }

    /// The lock's end said once, and the last hits cleared with it (`beat`).
    pub fn beat(&mut self, ctx: &FlagCtx, out: &mut FlagOut) {
        let lock = pvp_aggro_left(self.fight_at, ctx.now) > 0.0;
        if self.was_lock && !lock {
            self.hit_lines.clear();
            Self::say(out, pvp_lock_over_text(), true);
        }
        self.was_lock = lock;
    }

    /// The referee's `wref` word `g` (`heard`): true when the flag host took it (`flag`, `vil`, `bar`).
    pub fn heard(&mut self, g: &Value, ctx: &FlagCtx, out: &mut FlagOut) -> bool {
        let k = g.get("k").and_then(Value::as_str);
        let me = ctx.me.as_deref();
        let is_me = |v: Option<&Value>| matches!((v.and_then(Value::as_str), me), (Some(a), Some(b)) if a == b);
        let one = |key: &str| g.get(key).and_then(Value::as_f64) == Some(1.0);
        match k {
            Some("flag") => {
                let id = id_of(g.get("id"));
                if !is_me(g.get("id")) && one("f") && one("v") {
                    self.reds.insert(id.clone());
                } else {
                    self.reds.remove(&id);
                }
                if is_me(g.get("id")) {
                    self.on = one("f");
                } else if one("f") {
                    let a = g.get("a");
                    let until = if truthy(a) { ctx.now + num_of(a) } else { f64::NEG_INFINITY };
                    self.peers.insert(id, until);
                } else {
                    self.peers.remove(&id);
                    self.bars.remove(&id);
                }
                true
            }
            Some("vil") => {
                self.villainy = g.get("n").and_then(Value::as_f64);
                true
            }
            Some("bar") => {
                let bar = PeerBar {
                    h: g.get("h").cloned().unwrap_or(Value::Null),
                    s: match g.get("s") {
                        None | Some(Value::Null) => Value::from(0),
                        Some(v) => v.clone(),
                    },
                };
                self.bars.insert(id_of(g.get("id")), bar);
                true
            }
            Some("fell") if is_me(g.get("by")) && !is_me(g.get("id")) => {
                let name = self.name_of(&id_of(g.get("id"))).map(str::to_owned);
                Self::say(out, pvp_slew_text(name.as_deref()), true);
                false
            }
            Some("hp") => {
                let by = id_of(g.get("by"));
                let to = id_of(g.get("to"));
                if is_me(g.get("by")) || is_me(g.get("to")) {
                    self.fight_at = ctx.now;
                    self.was_lock = true;
                    // the struck gear's powers (combat/pvpGearPowers.js pvpGearStruck) are the combat module's
                    let foe = if is_me(g.get("by")) { to.clone() } else { by.clone() };
                    self.foes.insert(foe, self.fight_at);
                    let d = g.get("d").cloned().unwrap_or(Value::Null);
                    let line = pvp_hit_line(&by, &to, &d, me, |id| self.name_of(id).map(str::to_owned));
                    self.hit_lines = pvp_hits_add(&self.hit_lines, line.english());
                }
                for row in g.get("h").and_then(Value::as_array).into_iter().flatten() {
                    let row = row.as_array();
                    let at = |i: usize| row.and_then(|r| r.get(i));
                    let (hp, mx) = (num_of(at(1)), num_of(at(2)));
                    if mx > 0.0 {
                        let h = if hp > 0.0 { max(1.0, min(100.0, round((100.0 * hp) / mx))) } else { 0.0 };
                        let id = id_of(at(0));
                        let s = self.bars.get(&id).map(|b| b.s.clone()).unwrap_or(Value::from(0));
                        self.bars.insert(id, PeerBar { h: num_value(h), s });
                    }
                }
                false
            }
            _ => false,
        }
    }

    /// My flag (`on`), and may I strike a player (`fair`: my own flag up).
    pub fn on(&self) -> bool {
        self.on
    }

    /// A peer flagged, by the referee's word (`flagOf`).
    pub fn flag_of(&self, id: &str) -> bool {
        self.peers.contains_key(id)
    }

    /// A peer's skull: none unflagged, red a villain, gold in aggro, white else (`skullOf`).
    pub fn skull_of(&self, id: &str, now: f64) -> Option<Skull> {
        let until = *self.peers.get(id)?;
        Some(if self.reds.contains(id) {
            Skull::Red
        } else if until > now {
            Skull::Gold
        } else {
            Skull::White
        })
    }

    /// A peer I struck or was struck by within the lock (`foeOf`).
    pub fn foe_of(&self, id: &str, now: f64) -> bool {
        self.foes.get(id).is_some_and(|&at| now - at < PVP_FLAG.lock_ms)
    }

    /// My own skull (`mySkull`).
    pub fn my_skull(&self, now: f64) -> Option<Skull> {
        if !self.on {
            None
        } else if self.red() {
            Some(Skull::Red)
        } else if now - self.fight_at < PVP_FLAG.lock_ms {
            Some(Skull::Gold)
        } else {
            Some(Skull::White)
        }
    }

    /// The combat lock left on me, ms (`fightLeft`).
    pub fn fight_left(&self, now: f64) -> f64 {
        pvp_aggro_left(self.fight_at, now)
    }

    /// My villain meter as the referee last said it (`villainy`).
    pub fn villainy(&self) -> Option<f64> {
        self.villainy
    }

    /// The last hits panel's lines, newest first (`hits`).
    pub fn hits(&self) -> &[String] {
        &self.hit_lines
    }

    /// A flagged peer's bar (the mask's `bar`).
    pub fn bar_of(&self, id: &str) -> Option<&PeerBar> {
        self.bars.get(id)
    }

    /// The name my name layer last showed for a peer (`nameOf`).
    pub fn name_of(&self, id: &str) -> Option<&str> {
        self.names.iter().find(|(k, _)| k == id).map(|(_, n)| n.as_str())
    }

    /// The name layer showed `name` for `id` (the mask's `noteName`): a stranger's or none is forgotten; 64 kept.
    pub fn note_name(&mut self, id: &str, name: Option<&str>) {
        let name = name.filter(|n| !n.is_empty() && *n != STRANGER);
        let at = self.names.iter().position(|(k, _)| k == id);
        match (name, at) {
            (None, Some(i)) => {
                self.names.remove(i);
            }
            (None, None) => {}
            (Some(n), Some(i)) => self.names[i].1 = n.to_owned(),
            (Some(n), None) => {
                self.names.push((id.to_owned(), n.to_owned()));
                if self.names.len() > 64 {
                    self.names.remove(0);
                }
            }
        }
    }
}
