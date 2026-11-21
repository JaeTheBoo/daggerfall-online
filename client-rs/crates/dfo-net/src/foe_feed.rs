//! The foes other clients own, as the world frame tells them (`onFoes`, `onOwnFoes`, and the game server's stream
//! under GS_FOE_OWNER): per record, its health as last sent (a drop is the hit flash's, src/systems/hitFlash.js
//! foeHitFlash), whether it stands as an elite (`z`) and a staff event's mini boss (the frame's `sb` and `rz` tags,
//! src/world/raidShared.js), its pulse's phase (src/systems/eliteFoes.js eliteGlow's), and its wind-up's glint (the record's
//! `wk`..`ws`, src/ai/puppetBlows.js applyBlowRecord onto a puppet's synthetic brain, read by src/ai/tactics.js foeGlint).
//!
//! A frame is the owner's (src/scenes/exteriorFoes.js applyFoes): one older than the owner's last (`n`) is not the world,
//! a full one (`full` 1) takes down every record of that owner it does not name, and a record of another species, or
//! one that says a dead foe lives, stands anew. The puppet's clock is the caller's, seconds (tacticsNow).

use std::collections::{BTreeMap, HashMap, HashSet};

use dfo_actors::ai::foe_blows::{blow_phase, make_blow, Blow, Phase, BLOW_COLOR, BLOW_SHATTER, IRON_COLOR};
use dfo_actors::ai::tactics::{foe_glint, BrainBlow, BrainState};
use dfo_actors::ai::tells::{blow, TELL_IRON_EXTRA};
use serde_json::Value;

/// src/net/wire.js FOE_SEQ_MAX, FOE_TYPE_MAX, FOE_HEALTH_MAX.
const FOE_SEQ_MAX: f64 = 1e9;
const FOE_TYPE_MAX: f64 = 65535.0;
const FOE_HEALTH_MAX: f64 = 1e5;
/// src/ai/puppetBlows.js WIRE_KINDS and `wk`'s flags.
const WIRE_KINDS: [&str; 7] = ["lunge", "sweep", "slam", "ring", "charge", "leap", "aimed"];
const WIRE_IRON: i64 = 8;
const WIRE_FEINT: i64 = 16;
const WIRE_LANDED: i64 = 32;
/// src/net/staffEvent/staffEventLaw.js STAFF_BOSS_SIZE_MIN..MAX: a mini boss tag's size, per cent.
const STAFF_BOSS_SIZE: std::ops::RangeInclusive<i64> = 150..=300;
/// src/world/raidShared.js RAID_TAGS_MAX.
const RAID_TAGS_MAX: usize = 64;

/// One foe's tells for the frame (dfo-app `world::frame::FoeTells`; `id` its record number, which a puppet's `seq` is).
#[derive(Clone, Debug, PartialEq)]
pub struct FoeTell {
    /// The client that owns it.
    pub owner: String,
    pub id: u64,
    /// Its species (`t`), as last sent.
    pub kind: Option<u32>,
    /// Its health and its maximum as last sent (`h`, `k`).
    pub health: Option<f64>,
    pub max: Option<f64>,
    pub dead: bool,
    pub elite: bool,
    pub staff_boss: bool,
    /// eliteGlow's phase: `(seq * 1.7) % 6.28` in the open (src/scenes/exteriorFoes.js), `(mobileType * 1.7) % 6.28` in a dungeon.
    pub phase: f64,
    /// `[r, g, b, strength]`: an honest wind-up's glint now.
    pub glint: Option<[f64; 4]>,
    /// pkg-dungeon: the runner's word that the body is gone (`bg`: 1 taken away, 2 burnt to ash), else 0.
    pub bg: u8,
    /// Its wound-up blow's ground mark while it is drawn (src/ai/puppetBlows.js applyBlowRecord's `setLiveBlow`): at
    /// the record's `wo`, turned to `wy`, a leap's point `wp`; kept through its landing's flash and a feint's cut.
    pub blow: Option<Blow>,
    /// The mark's phase where it is not the clock's: a wind-up its owner staggered, shattering (foeBlows.js
    /// shatterBlow's shard).
    pub blow_phase: Option<Phase>,
    /// The World of Daggerfall site the record stood for (the frame's `st`, wodShared.js validSiteTags), kept from
    /// its build as exteriorFoes.js keeps `_site`.
    pub site: Option<String>,
}

/// A puppet's synthetic brain: the wind-up its owner's word stands, and the serial of the last one stood.
#[derive(Clone, Debug, Default)]
struct Brain {
    s: BrainState,
    /// The live blow's serial (`b.n`) and the last serial stood (`s.wn`).
    n: Option<i64>,
    wn: Option<i64>,
    /// The live blow's ground mark (the JS's `_live` entry for this puppet).
    mark: Option<Blow>,
    /// When the mark broke into shards (shatterBlow).
    shattered: Option<f64>,
}

#[derive(Clone, Debug, Default)]
struct Foe {
    kind: Option<u32>,
    health: Option<f64>,
    max: Option<f64>,
    dead: bool,
    elite: bool,
    staff_boss: bool,
    brain: Option<Brain>,
    bg: u8,
    site: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct Owner {
    n: Option<f64>,
    foes: BTreeMap<u64, Foe>,
}

/// The foes heard, by owner.
#[derive(Debug, Default)]
pub struct FoeBook {
    owners: HashMap<String, Owner>,
}

fn int(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9.007_199_254_740_991e15).map(|n| n as i64)
}

/// src/net/wire.js `validFoeRecord`'s refusals, field by field: whether the record stands at all (one bad field refuses it
/// whole). What the record projects to is [`rec`]'s, for the fields the tells read.
fn foe_record_ok(r: &Value) -> bool {
    use dfo_wire::relay::limits as lim;
    let Some(m) = r.as_object() else { return false };
    let has = |k: &str| m.contains_key(k);
    let int_in = |k: &str, lo: i64, hi: i64| int(m.get(k)).is_some_and(|v| (lo..=hi).contains(&v));
    let opt_int = |k: &str, lo: i64, hi: i64| !has(k) || int_in(k, lo, hi);
    let one = |k: &str| m.get(k).and_then(Value::as_f64) == Some(1.0);
    let d_is = |v: f64| m.get("d").and_then(Value::as_f64) == Some(v);
    let id = |v: Option<&Value>| v.and_then(Value::as_str).is_some_and(id_ok);
    let target = |k: &str| !has(k) || m[k].as_str().is_some_and(|s| s.is_empty() || s == "." || id_ok(s));
    let point = |v: Option<&Value>| {
        let Some(p) = v.and_then(Value::as_array).filter(|p| p.len() == 3) else { return false };
        let n: Vec<f64> = p.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
        n.len() == 3
            && n[0].abs() <= lim::POSE_BOUND as f64
            && n[2].abs() <= lim::POSE_BOUND as f64
            && n[1].abs() <= lim::POSE_Y_BOUND as f64
    };
    let finite = |k: &str| m.get(k).and_then(Value::as_f64).is_some_and(f64::is_finite);
    if !int_in("i", 0, lim::FOE_SEQ_MAX) || !opt_int("t", 0, lim::FOE_TYPE_MAX) {
        return false;
    }
    if ["x", "d", "m", "z", "bw", "rl", "pc"].iter().any(|k| has(k) && !int_in(k, 0, 1)) {
        return false;
    }
    let plain = opt_int("bt", 0, lim::FOE_TRAITS_MAX)
        && opt_int("bv", 0, 100)
        && (!has("f") || point(m.get("f")))
        && (!has("y") || finite("y"))
        && (!has("h") || m["h"].as_f64().is_some_and(|h| h.is_finite() && (0.0..=1e5).contains(&h)))
        && (!has("k") || m["k"].as_f64().is_some_and(|k| k.is_finite() && (1.0..=1e5).contains(&k)))
        && opt_int("a", 0, (1i64 << 31) - 1)
        && target("g")
        && opt_int("l", 0, lim::FOE_LEVEL_MAX)
        && opt_int("c", 0, 0xffff)
        && opt_int("s", 0, lim::SPELL_INDEX_MAX)
        && target("u")
        && target("b")
        && opt_int("o", 0, 255)
        && opt_int("cp", 0, lim::CHAMPION_TRAIT_MAX)
        && opt_int("gg", 0, 7)
        && ["yd", "ex", "sp", "p2"].iter().all(|k| !has(k) || one(k))
        && opt_int("n", 2, lim::PARTY_MAX)
        && (!has("e") || id(m.get("e")))
        && opt_int("ls", 0, 0xffff_ffff)
        && opt_int("wq", 0, lim::FOE_WEAK_MAX)
        && opt_int("rt", 0, lim::FOE_SEQ_MAX)
        && opt_int("rb", lim::FOE_BLOWS_MIN, lim::FOE_BLOWS_MAX)
        && (!has("ws") || int_in("ws", 1, 2));
    if !plain {
        return false;
    }
    if let Some(gr) = m.get("gr") {
        let ok = ints(gr, 2).is_some_and(|g| {
            int(g.first()).is_some_and(|a| (0..=0x7fff_ffff).contains(&a))
                && int(g.get(1)).is_some_and(|b| (0..=23).contains(&b))
        });
        if !ok {
            return false;
        }
    }
    if let Some(nm) = m.get("nm") {
        let ok = nm.as_str().is_some_and(|s| {
            let n = dfo_wire::relay::js_len(s);
            n > 0 && n as i64 <= lim::REVENANT_NAME_MAX && !s.chars().any(|c| c <= '\u{1f}' || c == '\u{7f}')
        });
        if !ok {
            return false;
        }
    }
    let it_ok = !has("it") || (has("e") && d_is(0.0) && m["it"].as_array().is_some_and(|a| a.len() <= 64));
    let v_ok = !has("v") || (id(m.get("v")) && d_is(1.0));
    let bg_ok = !has("bg") || (int_in("bg", 1, 2) && d_is(1.0));
    let jq_ok = !(has("j") || has("q")) || (id(m.get("j")) && d_is(1.0) && int_in("q", 0, 100));
    let w_ok = match m.get("w") {
        None | Some(Value::Null) => true,
        Some(w) => ints(w, 2).is_some_and(|w| {
            int(w.first()).is_some_and(|t| (0..=1023).contains(&t))
                && int(w.get(1)).is_some_and(|x| (0..=255).contains(&x))
        }),
    };
    if !(it_ok && v_ok && bg_ok && jq_ok && w_ok) {
        return false;
    }
    let mut worn = None;
    if let Some(lw) = m.get("lw") {
        let Some(a) = lw.as_array().filter(|a| a.len() as i64 <= lim::WORN_PIECES_MAX) else { return false };
        for it in a {
            let Some(p) = ints(it, 6) else { return false };
            let p: Vec<i64> = p.iter().filter_map(|x| int(Some(x))).collect();
            let piece = |i: usize, lo: i64, hi: i64| (lo..=hi).contains(&p[i]);
            // LOOK_GROUPS holds 5 groups
            if !(piece(0, 0, lim::WORN_PIECES_MAX - 1)
                && piece(1, 0, 4)
                && piece(2, 0, 65535)
                && piece(3, -1, 4095)
                && piece(4, -1, 4095)
                && piece(5, -1, 4095))
            {
                return false;
            }
        }
        worn = Some(a.len());
    }
    if let Some(la) = m.get("la") {
        let Some((a, n)) = la.as_array().zip(worn).filter(|(a, n)| a.len() <= *n) else { return false };
        let mut last = -1;
        for it in a {
            let Some(first) = ints(it, 4).and_then(|p| int(p.first())) else { return false };
            if first <= last || first >= n as i64 {
                return false;
            }
            last = first;
        }
    }
    let windup = ["wk", "wy", "wl", "wo", "wp", "wn"].iter().any(|k| has(k));
    if windup
        && !(int_in("wk", 0, 127)
            && int(m.get("wk")).is_some_and(|w| (w & 7) <= 6)
            && int_in("wn", 0, 255)
            && finite("wy")
            && int_in("wl", 0, lim::FOE_WINDUP_MS)
            && point(m.get("wo"))
            && (!has("wp")
                || m["wp"]
                    .as_f64()
                    .is_some_and(|p| p.is_finite() && (0.0..=lim::FOE_WINDUP_REACH as f64).contains(&p))))
    {
        return false;
    }
    if has("ad")
        && !int(m.get("ad")).is_some_and(|a| {
            (1..=lim::FOE_ADAPT_MASK_MAX).contains(&a) && i64::from(a.count_ones()) <= lim::FOE_ADAPT_MAX
        })
    {
        return false;
    }
    !has("lr") || m["lr"].as_str().is_some_and(living_id_ok)
}

/// An array of `n` integers (`Number.isInteger` each).
fn ints(v: &Value, n: usize) -> Option<&Vec<Value>> {
    v.as_array().filter(|a| a.len() == n && a.iter().all(|x| int(Some(x)).is_some()))
}

/// src/net/identityToken.js `ID_RE`: an account or peer id, 4 to 40 of `[A-Za-z0-9_-]`.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// src/net/wire.js `LIVING_ID_RE`: `L<digits>.[t|w]<digits>[~<digits>]`.
fn living_id_ok(s: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"^L[0-9]{1,10}\.[tw]?[0-9]{1,6}(?:~[0-9]{1,9})?$").unwrap()).is_match(s)
}

/// The record's fields the tells read, each held to validFoeRecord's bound for it; None where one breaks it (the
/// record is refused whole).
struct Rec<'a> {
    i: u64,
    t: Option<u32>,
    d: Option<i64>,
    z: bool,
    h: Option<f64>,
    k: Option<f64>,
    raw: &'a Value,
}

fn rec(r: &Value) -> Option<Rec<'_>> {
    if !foe_record_ok(r) {
        return None;
    }
    let i = int(r.get("i")).filter(|i| *i >= 0 && (*i as f64) <= FOE_SEQ_MAX)? as u64;
    let t = match r.get("t") {
        Some(v) => Some(int(Some(v)).filter(|t| *t >= 0 && (*t as f64) <= FOE_TYPE_MAX)? as u32),
        None => None,
    };
    let bit = |k: &str| match r.get(k) {
        None => Some(None),
        Some(v) => int(Some(v)).filter(|b| *b == 0 || *b == 1).map(Some),
    };
    let d = bit("d")?;
    let z = bit("z")? == Some(1);
    let num = |k: &str, lo: f64| match r.get(k) {
        None => Some(None),
        Some(v) => v.as_f64().filter(|h| h.is_finite() && *h >= lo && *h <= FOE_HEALTH_MAX).map(Some),
    };
    let h = num("h", 0.0)?;
    let k = num("k", 1.0)?;
    // the wind-up's five go together or not at all
    if ["wk", "wy", "wl", "wo", "wp", "wn"].iter().any(|f| r.get(*f).is_some()) {
        int(r.get("wk")).filter(|w| (0..=127).contains(w) && (w & 7) <= 6)?;
        int(r.get("wn")).filter(|n| (0..=255).contains(n))?;
        r.get("wy").and_then(Value::as_f64).filter(|y| y.is_finite())?;
        int(r.get("wl")).filter(|l| (0..=3000).contains(l))?;
        let wo = r.get("wo").and_then(Value::as_array).filter(|a| a.len() == 3)?;
        if !wo.iter().all(|c| c.as_f64().is_some_and(f64::is_finite)) {
            return None;
        }
    }
    if let Some(ws) = r.get("ws") {
        int(Some(ws)).filter(|w| *w == 1 || *w == 2)?;
    }
    Some(Rec { i, t, d, z, h, k, raw: r })
}

/// src/world/raidShared.js validRaidTags' numbers (`[[i, key], ...]`) and validStaffBossTags' (`[[i, size%]]`, one at most):
/// a record is the event's mini boss when it is in both.
fn staff_bosses(data: &Value) -> HashSet<u64> {
    let raid_like = |k: &Value| {
        k.as_str()
            .is_some_and(|k| dfo_events::raid::law::raid_key_ok(k) || dfo_events::staff::law::staff_event_key_ok(k))
    };
    let number = |v: Option<&Value>| int(v).filter(|i| *i >= 0 && (*i as f64) <= FOE_SEQ_MAX).map(|i| i as u64);
    let mut raid = HashSet::new();
    for e in data.get("rz").and_then(Value::as_array).into_iter().flatten() {
        if raid.len() >= RAID_TAGS_MAX {
            break;
        }
        if let Some(a) = e.as_array().filter(|a| a.len() == 2) {
            if let (Some(i), true) = (number(a.first()), raid_like(&a[1])) {
                raid.insert(i);
            }
        }
    }
    let mut boss = HashSet::new();
    for e in data.get("sb").and_then(Value::as_array).into_iter().flatten() {
        if !boss.is_empty() {
            break;
        }
        if let Some(a) = e.as_array().filter(|a| a.len() == 2) {
            if let (Some(i), Some(sz)) = (number(a.first()), int(a.get(1))) {
                if STAFF_BOSS_SIZE.contains(&sz) {
                    boss.insert(i);
                }
            }
        }
    }
    boss.retain(|i| raid.contains(i));
    boss
}

impl Brain {
    /// The mark to draw at `now` and its phase where the clock's is not it (drawableBlows' live one, or its shard).
    fn drawn(&mut self, now: f64) -> (Option<Blow>, Option<Phase>) {
        let Some(m) = self.mark.as_ref() else { return (None, None) };
        if let Some(at) = self.shattered {
            let after = now - at;
            if !(0.0..=BLOW_SHATTER).contains(&after) {
                self.mark = None;
                self.shattered = None;
                return (None, None);
            }
            let t = ((at - m.start) / (m.land - m.start)).clamp(0.0, 1.0);
            let phase = Phase { t, flash: 0.0, cut: None, shatter: Some(1.0 - after / BLOW_SHATTER) };
            return (Some(m.clone()), Some(phase));
        }
        if blow_phase(m, now).is_none() {
            self.mark = None;
            return (None, None);
        }
        (Some(m.clone()), None)
    }

    /// landPuppetBlow's part the glint reads: the blow is gone and the brain engages.
    fn land(&mut self) {
        self.s.blow = None;
        self.s.state = "engage".into();
        self.n = None;
    }

    /// puppetBlowTurn's: stepped at `now`, a wind-up at or past its landing lands on this clock.
    fn turn(&mut self, now: f64) {
        self.s.seen = Some(now);
        if self.s.state == "windup" && self.s.blow.as_ref().is_some_and(|b| now >= b.land) {
            self.land();
        }
    }

    /// applyBlowRecord's wind-up and stagger, as far as the glint reads them.
    fn apply(&mut self, r: &Value, now: f64) {
        self.s.seen = Some(now);
        let wk = int(r.get("wk"));
        let kind = wk.map(|w| WIRE_KINDS[(w & 7) as usize]);
        let windup = self.s.state == "windup" && self.s.blow.is_some();
        let wy = r.get("wy").and_then(Value::as_f64).is_some_and(f64::is_finite);
        let wl = r.get("wl").and_then(Value::as_f64).filter(|l| l.is_finite());
        let ws = int(r.get("ws"));
        match (kind, wk, wl) {
            (Some(kind), Some(wk), Some(wl)) if r.get("wo").is_some() && wy => {
                let landed_there = wk & WIRE_LANDED != 0;
                let n = int(r.get("wn"));
                if windup && self.n == n {
                    if landed_there {
                        self.land();
                    } else if let Some(m) = self.mark.as_mut() {
                        // a lunge's tracking, turned on its owner's
                        m.yaw = r["wy"].as_f64().unwrap_or(m.yaw);
                    }
                } else {
                    if windup {
                        self.land();
                    }
                    if !landed_there && n != self.wn {
                        let iron = wk & WIRE_IRON != 0;
                        let left = (wl / 1000.0).max(0.001);
                        let nominal = blow(kind).map_or(0.0, |b| b.windup) + if iron { TELL_IRON_EXTRA } else { 0.0 };
                        let total = nominal.max(left);
                        let start = now + left - total;
                        self.s.blow = Some(BrainBlow {
                            start,
                            land: start + total,
                            guard: if iron { "iron" } else { "poise" }.into(),
                            feint: wk & WIRE_FEINT != 0,
                            color: Some(if iron { IRON_COLOR } else { BLOW_COLOR }),
                            ..BrainBlow::default()
                        });
                        self.s.state = "windup".into();
                        self.n = n;
                        self.wn = n;
                        let wo = r.get("wo").and_then(Value::as_array).map(|a| {
                            let v: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
                            [v[0], v[1], v[2]]
                        });
                        self.shattered = None;
                        self.mark = wo.and_then(|o| {
                            let color = Some(if iron { IRON_COLOR } else { BLOW_COLOR });
                            let guard = if iron { "iron" } else { "poise" };
                            let wy = r["wy"].as_f64().unwrap_or(0.0);
                            let mut b = make_blow(kind, o, wy, start, color, guard, Some(total))?;
                            b.ahead = r.get("wp").and_then(Value::as_f64).filter(|p| p.is_finite());
                            Some(b)
                        });
                        // the client fits it to the place's ground (fitBlowToGround over its collider)
                    }
                }
            }
            _ if windup && self.s.blow.as_ref().is_some_and(|b| now < b.land - 0.05) => {
                // an overreach lands it; a feint's cut dashes its mark out; any other break takes the mark down
                let feint = self.s.blow.as_ref().is_some_and(|b| b.feint);
                match self.mark.as_mut() {
                    Some(m) if ws != Some(2) && feint => m.cut = Some(now),
                    // a stagger shatters it (shatterBlow); any other break takes it down
                    Some(_) if ws == Some(1) => self.shattered = Some(now),
                    _ if ws != Some(2) => self.mark = None,
                    _ => {}
                }
                self.land();
            }
            _ => {}
        }
        match ws {
            Some(1) if self.s.state != "windup" => self.s.state = "staggered".into(),
            Some(2) if self.s.state != "windup" => self.s.state = "overreach".into(),
            Some(1 | 2) => {}
            _ if self.s.state == "staggered" || self.s.state == "overreach" => self.s.state = "engage".into(),
            _ => {}
        }
    }
}

impl FoeBook {
    /// A word the relay told (`relay::Event::Feature`) at the puppets' clock `now`, seconds: whether it was a foes
    /// frame (`onFoes`, `onOwnFoes`: the owner's id and its frame).
    pub fn heard(&mut self, on: &str, args: &[Value], now: f64) -> bool {
        if on != "onFoes" && on != "onOwnFoes" {
            return false;
        }
        if let (Some(owner), Some(data)) = (args.first().and_then(Value::as_str), args.get(1)) {
            self.frame(owner, data, now);
        }
        true
    }

    /// One owner's frame (`{n?, full?, f: [records], sb?, rz?}`): the game server's stream under GS_FOE_OWNER comes
    /// in here too.
    pub fn frame(&mut self, owner: &str, data: &Value, now: f64) {
        let Some(list) = data.get("f").and_then(Value::as_array) else { return };
        if owner.is_empty() {
            return;
        }
        let o = self.owners.entry(owner.to_string()).or_default();
        if let Some(n) = data.get("n").and_then(Value::as_f64).filter(|n| n.is_finite()) {
            if o.n.is_some_and(|was| n <= was) {
                return;
            }
            o.n = Some(n);
        }
        let bosses = staff_bosses(data);
        // src/scenes/exteriorFoes.js onFoes: `tags = validSiteTags(data.st)`
        let tags = dfo_rulesg::wod_shared::valid_site_tags(data.get("st").unwrap_or(&Value::Null));
        let mut seen = HashSet::new();
        for raw in list {
            let Some(r) = rec(raw) else { continue };
            seen.insert(r.i);
            let stale =
                o.foes.get(&r.i).is_some_and(|f| (r.t.is_some() && r.t != f.kind) || (r.d == Some(0) && f.dead));
            if stale {
                o.foes.remove(&r.i);
            }
            let f = o.foes.entry(r.i).or_default();
            // the site is the build's: a later frame's tag does not move it
            if f.site.is_none() {
                f.site = tags.iter().find(|(i, _)| *i == r.i as f64).map(|(_, s)| s.clone());
            }
            if r.t.is_some() {
                f.kind = r.t;
            }
            if r.h.is_some() {
                f.health = r.h;
            }
            if r.k.is_some() {
                f.max = r.k;
            }
            if let Some(d) = r.d {
                f.dead = d == 1;
            }
            // pkg-dungeon: the body's fate (corpseMarker.js told's `bg`), validated 1 or 2 on a dead record
            if let Some(bg) = r.raw.get("bg").and_then(Value::as_u64).filter(|b| (1..=2).contains(b)) {
                f.bg = bg as u8;
            }
            // a puppet stands as an elite, or as the event's mini boss, and stays one
            f.elite |= r.z;
            f.staff_boss |= bosses.contains(&r.i);
            let blows = r.raw.get("wk").is_some() || r.raw.get("ws").is_some() || f.brain.is_some();
            if r.d != Some(1) && blows {
                f.brain.get_or_insert_with(Brain::default).apply(r.raw, now);
            }
        }
        if data.get("full").and_then(Value::as_f64) == Some(1.0) {
            o.foes.retain(|i, _| seen.contains(i));
        }
    }

    /// Everything heard let go (src/scenes/exteriorFoes.js clearPuppets: the player left the room).
    pub fn clear(&mut self) {
        self.owners.clear();
    }

    /// src/scenes/staffViewHost.js `monstersBy`: the live foes an owner's game stands here, the sea's own kinds
    /// (`STAFF_SEA_TYPES`: Slaughterfish 11, Dreugh 41, Lamia 42) not counted (`threatOf`).
    pub fn threats_of(&self, owner: &str) -> u32 {
        const SEA: [u32; 3] = [11, 41, 42];
        self.owners.get(owner).map_or(0, |o| {
            o.foes.values().filter(|f| !f.dead && !f.kind.is_some_and(|k| SEA.contains(&k))).count() as u32
        })
    }

    /// src/scenes/exteriorFoes.js pruneOwners: an owner no longer among the room's peers (`alive`) takes its foes with it.
    pub fn prune(&mut self, alive: &[&str]) {
        self.owners.retain(|o, _| alive.contains(&o.as_str()));
    }

    /// The tells at `now` (the puppets' clock, seconds; each brain stepped as puppetBlowTurn steps it), `in_cell` the
    /// open world's numbering of the pulse's phase (else a dungeon's), `reduced` the viewer's reduced motion.
    // the JS's own 6.28, not TAU
    #[allow(clippy::approx_constant)]
    pub fn tells(&mut self, now: f64, in_cell: bool, reduced: bool) -> Vec<FoeTell> {
        let mut out = Vec::new();
        let mut owners: Vec<_> = self.owners.iter_mut().collect();
        owners.sort_by(|a, b| a.0.cmp(b.0));
        for (owner, o) in owners {
            for (&id, f) in o.foes.iter_mut() {
                let seq = if in_cell { id as f64 } else { f.kind.map_or(f64::NAN, f64::from) };
                let glint = f.brain.as_mut().and_then(|b| {
                    b.turn(now);
                    foe_glint(Some(&b.s), now, reduced)
                });
                let (blow, blow_phase) = f.brain.as_mut().map_or((None, None), |b| b.drawn(now));
                out.push(FoeTell {
                    owner: owner.clone(),
                    id,
                    kind: f.kind,
                    health: f.health,
                    max: f.max,
                    dead: f.dead,
                    elite: f.elite,
                    staff_boss: f.staff_boss,
                    phase: (seq * 1.7) % 6.28,
                    glint,
                    bg: f.bg,
                    blow,
                    blow_phase,
                    site: f.site.clone(),
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // pkg-winrows-relayfeeds
    #[test]
    fn a_record_keeps_the_site_its_build_was_tagged_with() {
        let mut b = FoeBook::default();
        let site = "1200,-300:star.5.1";
        let f = json!({"n": 1, "f": [{"i": 3, "t": 5}, {"i": 4, "t": 5}], "st": [[3, site]]});
        b.heard("onFoes", &[json!("p1"), f], 0.0);
        b.heard("onFoes", &[json!("p1"), json!({"n": 2, "f": [{"i": 3, "h": 1}]})], 0.0);
        let t = b.tells(0.0, true, false);
        let site_of = |i| t.iter().find(|x| x.id == i).and_then(|x| x.site.clone());
        assert_eq!(site_of(3).as_deref(), Some(site), "kept past the Bay and past a frame with no tag");
        assert_eq!(site_of(4), None);
    }

    #[test]
    fn a_frame_stands_its_records_and_a_full_one_takes_the_rest_down() {
        let mut b = FoeBook::default();
        b.heard(
            "onFoes",
            &[json!("p1"), json!({"n": 2, "f": [{"i": 3, "t": 5, "h": 40, "z": 1}, {"i": 4, "t": 6}]})],
            0.0,
        );
        b.heard("onFoes", &[json!("p1"), json!({"n": 1, "f": [{"i": 3, "h": 1}]})], 0.0);
        let t = b.tells(0.0, true, false);
        assert_eq!((t.len(), t[0].health, t[0].elite), (2, Some(40.0), true), "an older frame is not the world");
        b.heard("onFoes", &[json!("p1"), json!({"n": 3, "full": 1, "f": [{"i": 3, "h": 30}]})], 0.0);
        assert_eq!(b.tells(0.0, true, false).len(), 1);
    }

    #[test]
    fn a_wind_up_glints_until_it_lands_and_a_feint_never() {
        let mut b = FoeBook::default();
        let w = json!({"i": 1, "t": 5, "wk": 0, "wy": 0.5, "wl": 700, "wo": [0, 0, 0], "wn": 9});
        b.frame("p1", &json!({"f": [w]}), 10.0);
        let g = b.tells(10.0, true, false)[0].glint.expect("a lunge winds up");
        assert_eq!(&g[..3], &BLOW_COLOR);
        assert!(b.tells(10.71, true, false)[0].glint.is_none(), "landed on this clock");
        let f = json!({"i": 1, "wk": 16, "wy": 0.5, "wl": 700, "wo": [0, 0, 0], "wn": 10});
        b.frame("p1", &json!({"f": [f]}), 11.0);
        assert!(b.tells(11.0, true, false)[0].glint.is_none());
    }

    #[test]
    fn the_staff_view_counts_an_owners_land_foes_alone() {
        let mut b = FoeBook::default();
        b.frame("p1", &json!({"f": [{"i": 1, "t": 5}, {"i": 2, "t": 11}, {"i": 3, "t": 6}]}), 0.0);
        assert_eq!((b.threats_of("p1"), b.threats_of("p2")), (2, 0));
    }
}

#[cfg(test)]
mod blow_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_wound_up_record_is_a_ground_mark_until_its_flash_ends() {
        let mut b = FoeBook::default();
        let rec = json!({"i": 3, "t": 5, "wk": 1 | 8, "wy": 0.5, "wl": 600, "wo": [1.0, 2.0, 3.0], "wn": 7});
        b.heard("onFoes", &[json!("p1"), json!({"n": 1, "f": [rec]})], 10.0);
        let t = b.tells(10.1, false, false);
        let m = t[0].blow.as_ref().expect("a sweep wound up");
        assert_eq!((m.kind.as_str(), m.origin, m.yaw, m.guard), ("sweep", [1.0, 2.0, 3.0], 0.5, "iron"));
        assert!((m.land - 10.6).abs() < 1e-9);
        assert!(b.tells(10.7, false, false)[0].blow.is_some(), "its landing's flash");
        assert!(b.tells(12.0, false, false)[0].blow.is_none());
    }

    #[test]
    fn a_staggered_wind_up_shatters() {
        let mut b = FoeBook::default();
        let rec = json!({"i": 3, "t": 5, "wk": 2, "wy": 0.0, "wl": 900, "wo": [0.0, 0.0, 0.0], "wn": 1});
        b.heard("onFoes", &[json!("p1"), json!({"n": 1, "f": [rec]})], 10.0);
        b.heard("onFoes", &[json!("p1"), json!({"n": 2, "f": [{"i": 3, "t": 5, "ws": 1}]})], 10.3);
        let t = b.tells(10.4, false, false);
        let s = t[0].blow_phase.and_then(|p| p.shatter).expect("its shard");
        assert!((s - (1.0 - 0.1 / BLOW_SHATTER)).abs() < 1e-9);
        assert!(b.tells(10.7, false, false)[0].blow.is_none(), "gone after the shatter");
    }
}
