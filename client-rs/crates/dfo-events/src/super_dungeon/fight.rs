//! The Remnant's fight as the page holds it, ported from `src/net/superDungeon/sdFightLink.js`: the state, one word of
//! the realm folded into it, where a body stands at a moment, and the fight's words.
//!
//! The link itself (`createSdFightLink`: its socket, retries and owed blows) is the host's wiring; it is not here.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::remnant::{
    keep_in_arena, sd_blow, sd_blow_of, sd_fight_profile, SdAtk, SD_BODY_GOLD, SD_BODY_HOUR, SD_BODY_REMNANT,
    SD_ECHO_SPOTS, SD_PHASE_AT, SD_REM_KEEP, SD_REM_START,
};
use crate::js::JsMath;

/// A body's walk as the law said it: where it set out, toward what, how fast, from when.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SdMove {
    pub x: f64,
    pub z: f64,
    pub tx: f64,
    pub tz: f64,
    pub v: f64,
    pub at: f64,
}
/// A body: where it stands and faces, its walk, its blow in flight.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SdBody {
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub mv: Option<SdMove>,
    pub atk: Option<SdAtk>,
}
/// An Echo of the Dragon Break: its body, its health and whole, when it stood and when it fell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SdEcho {
    #[serde(flatten)]
    pub body: SdBody,
    pub h: f64,
    pub m: f64,
    pub up: f64,
    pub dn: f64,
}
/// The Reset's Hearts: their Reset's number, their whole, and each `[x, z, health]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SdHearts {
    pub i: f64,
    pub m: f64,
    pub c: Vec<[f64; 3]>,
}
/// The fall: when, the top fighters, how many fought, its damage chart where told.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SdFell {
    pub at: f64,
    pub top: Value,
    pub n: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dm: Option<Value>,
}
/// The fight's state as the page holds it. `fi` the fight's number (0: none heard), `rem` the Remnant, `ec` the
/// Echoes, `clk` the Hour's own blow in flight, `cx` the Reset's Hearts, `su` the stun's end and `stunAt` its moment,
/// `rk` the next Reset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SdFightState {
    pub fi: f64,
    pub s: f64,
    pub ph: f64,
    pub h: f64,
    pub m: f64,
    pub op: f64,
    pub ou: f64,
    pub rem: SdBody,
    pub ec: Option<Vec<SdEcho>>,
    pub clk: Option<SdAtk>,
    pub pu: f64,
    pub pa: f64,
    pub ends: f64,
    pub ended: f64,
    pub cx: Option<SdHearts>,
    pub su: f64,
    #[serde(rename = "stunAt")]
    pub stun_at: f64,
    pub rk: f64,
    pub n: f64,
    pub fell: Option<SdFell>,
    pub lost: f64,
    #[serde(rename = "heardAt")]
    pub heard_at: f64,
    pub mk: Option<Vec<String>>,
}

fn still() -> SdBody {
    SdBody { x: SD_REM_START[0], z: SD_REM_START[1], yw: std::f64::consts::PI, mv: None, atk: None }
}
/// The empty state: no fight heard.
pub fn sd_fight_empty() -> SdFightState {
    SdFightState {
        fi: 0.0,
        s: 0.0,
        ph: 1.0,
        h: 0.0,
        m: 0.0,
        op: 0.0,
        ou: 0.0,
        rem: still(),
        ec: None,
        clk: None,
        pu: 0.0,
        pa: 0.0,
        ends: 0.0,
        ended: 0.0,
        cx: None,
        su: 0.0,
        stun_at: 0.0,
        rk: 0.0,
        n: 0.0,
        fell: None,
        lost: 0.0,
        heard_at: 0.0,
        mk: None,
    }
}
/// Whether the fight's Hour has ended at `now`, by the clock.
pub fn sd_hour_over(s: Option<&SdFightState>, now: f64) -> bool {
    s.is_some_and(|s| s.ends > 0.0 && now >= s.ends)
}

/// How long the page waits for the realm's answer before it says its `in` again.
pub const SD_IN_RETRY_MS: f64 = 2000.0;
/// A fight that has said nothing this long has left the page behind (three of the gate brain's state beats).
pub const SD_FIGHT_HEARD_MS: f64 = 3.0 * 5000.0;
/// The Reset's Hearts' thread on the page's voice.
pub const SD_HEARTS_KEY: &str = "hearts";
/// The whole arena's blows a link keeps owed at most.
pub const SD_OWED_MAX: f64 = 32.0;

/// The realm's refusals as the player reads them.
pub fn sd_fight_no(word: &str) -> Option<&'static str> {
    Some(match word {
        "the Hour has closed" => "The Hour has closed.",
        "the fight is over" => "The Last Moment is over.",
        "the arena is full" => "The arena is full.",
        "an older Hour" => "Your game is older than this Hour. Leave it, then reload or update the app to fight.",
        _ => return None,
    })
}
/// The refusals the page never says its `in` again after, this visit.
pub const SD_FIGHT_FOR_GOOD: [&str; 2] = ["the Hour has closed", "an older Hour"];
/// The Dragon Break's call, its window in seconds.
pub fn sd_text_dragon_break(ms: f64) -> String {
    format!(
        "The Dragon Break! Fell Gold and Silver within {} seconds of each other.",
        crate::js::num_str(crate::js::round(ms / 1000.0))
    )
}
pub const SD_TEXT_LAST_MOMENT: &str = "The Last Moment! The Remnant returns.";
fn echo_name(e: f64) -> &'static str {
    if e == 0.0 {
        "Gold"
    } else {
        "Silver"
    }
}
/// An Echo felled, by whom.
pub fn sd_text_echo_fell(name: &str, e: f64) -> String {
    format!("{name} fells the {} Echo.", echo_name(e))
}
/// An Echo risen again.
pub fn sd_text_echo_rose(e: f64) -> String {
    format!("The {} Echo rises again!", echo_name(e))
}
pub const SD_TEXT_STUNNED: &str = "The Reset breaks! Strike now!";
/// A Heart broken, by whom, and how many remain.
pub fn sd_text_heart_broken(who: &str, left: f64) -> String {
    let who = if who.is_empty() { "A fighter" } else { who };
    if left > 0.0 {
        let verb = if left == 1.0 { "remains" } else { "remain" };
        format!("{who} breaks a Heart. {} {verb}.", crate::js::num_str(left))
    } else {
        format!("{who} breaks the last Heart!")
    }
}
pub const SD_TEXT_LOST: &str = "The Hour turns back. The Remnant waits.";

/// Where a body stands at `now`: its walk carried on from the last word, kept within the Remnant's keep.
pub fn sd_body_at(b: Option<&SdBody>, now: f64) -> [f64; 2] {
    let Some(b) = b else { return [SD_REM_START[0], SD_REM_START[1]] };
    let Some(m) = b.mv.filter(|m| m.v > 0.0) else { return [b.x, b.z] };
    let (lx, lz) = (m.tx - m.x, m.tz - m.z);
    let len = (lx * lx + lz * lz).sqrt();
    if len < 1e-6 {
        return [m.tx, m.tz];
    }
    let along = len.js_min((0f64.js_max(now - m.at) / 1000.0) * m.v);
    keep_in_arena(m.x + ((m.tx - m.x) / len) * along, m.z + ((m.tz - m.z) / len) * along, SD_REM_KEEP)
}
/// Whether `atk` is one of the End's strikes after its first landing.
pub fn sd_end_again(atk: Option<&SdAtk>, s: Option<&SdFightState>) -> bool {
    atk.is_some_and(|a| a.a == sd_blow("end").id && s.is_some_and(|s| s.ended > 0.0 && a.at > s.ended))
}
/// Whether a blow in flight is done by `now`: landed, its span and stillness after spent.
pub fn sd_blow_done(atk: Option<&SdAtk>, now: f64) -> bool {
    match atk.and_then(|t| sd_blow_of(t.a).map(|a| (t, a))) {
        None => true,
        Some((t, a)) => now >= t.at + a.active + a.recover,
    }
}
/// The Reset's Hearts standing at `now`, else None.
pub fn sd_hearts_of(s: &SdFightState, now: f64) -> Option<&SdHearts> {
    let a = s.rem.atk.as_ref()?;
    let cx = s.cx.as_ref()?;
    (a.a == sd_blow("reset").id && a.i == cx.i && now < a.at).then_some(cx)
}

fn f(w: &Value, k: &str) -> f64 {
    w.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn stopped(b: &SdBody, at: f64) -> SdBody {
    let [x, z] = sd_body_at(Some(b), at);
    SdBody { x, z, yw: b.yw, mv: None, atk: None }
}
fn body_of(w: &Value) -> SdBody {
    SdBody {
        x: f(w, "x"),
        z: f(w, "z"),
        yw: f(w, "yw"),
        mv: w.get("mv").and_then(|v| serde_json::from_value(v.clone()).ok()),
        atk: w.get("atk").and_then(|v| serde_json::from_value(v.clone()).ok()),
    }
}
fn walked(b: &SdBody, w: &Value) -> SdBody {
    let (x, z, tx, tz, v) = (f(w, "x"), f(w, "z"), f(w, "tx"), f(w, "tz"), f(w, "v"));
    let mv = (v > 0.0).then_some(SdMove { x, z, tx, tz, v, at: f(w, "at") });
    let turn = mv.is_some() && dfo_motor::jsmath::hypot2(tx - x, tz - z) > 1e-6;
    SdBody { x, z, mv, atk: None, yw: if turn { dfo_motor::jsmath::atan2(tx - x, tz - z) } else { b.yw } }
}
fn atk_of(w: &Value) -> SdAtk {
    serde_json::from_value(w.clone()).unwrap_or_default()
}
fn struck(w: &Value) -> SdBody {
    SdBody { x: f(w, "x"), z: f(w, "z"), yw: f(w, "yw"), mv: None, atk: Some(atk_of(w)) }
}
fn echo_at(e: usize) -> SdBody {
    let p = SD_ECHO_SPOTS.get(e).copied().unwrap_or([f64::NAN; 2]);
    SdBody { x: p[0], z: p[1], yw: std::f64::consts::PI, mv: None, atk: None }
}
fn mk_strs(s: &SdFightState) -> Option<Vec<&str>> {
    s.mk.as_ref().map(|m| m.iter().map(String::as_str).collect())
}
fn echo_index(w: &Value) -> Option<usize> {
    let k = f(w, "b") - SD_BODY_GOLD;
    (k >= 0.0 && k.fract() == 0.0).then_some(k as usize)
}

/// One word folded into the fight's state. A whole state (`st`) replaces everything; the rest move their own
/// fields; a word before any whole state changes nothing.
pub fn fold_sd_fight(s: &SdFightState, w: Option<&Value>, now: f64) -> SdFightState {
    let Some(w) = w.filter(|w| !w.is_null()) else { return s.clone() };
    let k = w.get("k").and_then(Value::as_str).unwrap_or("");
    if k == "st" {
        let same = s.fi == f(w, "fi");
        let su = f(w, "su");
        let ec = w.get("ec").and_then(Value::as_array).map(|list| {
            list.iter()
                .map(|e| SdEcho { body: body_of(e), h: f(e, "h"), m: f(e, "m"), up: f(e, "up"), dn: f(e, "dn") })
                .collect()
        });
        let cx = w.get("cx").filter(|c| !c.is_null()).map(|c| SdHearts {
            i: f(c, "i"),
            m: f(c, "m"),
            c: c.get("c").and_then(Value::as_array).map_or_else(Vec::new, |l| l.iter().map(triple).collect()),
        });
        return SdFightState {
            fi: f(w, "fi"),
            s: f(w, "s"),
            ph: f(w, "ph"),
            h: f(w, "h"),
            m: f(w, "m"),
            op: f(w, "op"),
            ou: f(w, "ou"),
            rem: w.get("rem").map_or_else(still, body_of),
            ec,
            clk: w.get("clk").filter(|c| !c.is_null()).map(atk_of),
            pu: f(w, "pu"),
            pa: f(w, "pa"),
            ends: f(w, "ends"),
            ended: f(w, "ended"),
            cx,
            su,
            stun_at: if same && s.su == su {
                s.stun_at
            } else if su != 0.0 && !su.is_nan() {
                now
            } else {
                0.0
            },
            rk: f(w, "rk"),
            n: f(w, "n"),
            fell: w.get("fell").filter(|c| !c.is_null()).and_then(|v| serde_json::from_value(v.clone()).ok()),
            lost: f(w, "lost"),
            heard_at: now,
            mk: w.get("mk").filter(|c| !c.is_null()).and_then(|v| serde_json::from_value(v.clone()).ok()),
        };
    }
    if s.fi == 0.0 || s.fi.is_nan() {
        return s.clone();
    }
    let mut out = s.clone();
    out.heard_at = now;
    match k {
        "mv" | "atk" => {
            let b = f(w, "b");
            if k == "atk" && b == SD_BODY_HOUR {
                out.clk = Some(atk_of(w));
                if f(w, "a") != sd_blow("end").id || (s.ended != 0.0 && !s.ended.is_nan()) {
                    return out;
                }
                // The Hour ends: every body stopped where it stood as the End was said, the Hearts and stun gone.
                let at = f(w, "at") - sd_blow("end").windup;
                out.ended = f(w, "at");
                out.rem = stopped(&s.rem, at);
                out.ec =
                    s.ec.as_ref()
                        .map(|l| l.iter().map(|e| SdEcho { body: stopped(&e.body, at), ..e.clone() }).collect());
                out.cx = None;
                out.su = 0.0;
                return out;
            }
            let moved = |body: &SdBody| if k == "mv" { walked(body, w) } else { struck(w) };
            if b == SD_BODY_REMNANT {
                out.rem = moved(&s.rem);
                return out;
            }
            let Some(i) = echo_index(w).filter(|&i| s.ec.as_ref().is_some_and(|l| i < l.len())) else {
                return s.clone();
            };
            if let Some(l) = out.ec.as_mut() {
                l[i].body = moved(&l[i].body);
            }
            out
        }
        "hp" => {
            out.h = f(w, "h");
            out.m = f(w, "m");
            out
        }
        "ph" => {
            if f(w, "n") == 2.0 {
                out.ph = 2.0;
                out.rem = stopped(&s.rem, f(w, "at"));
                return out;
            }
            out.ph = 3.0;
            out.ec = None;
            out.ou = f(w, "up");
            out.rem = SdBody { x: 0.0, z: 0.0, yw: std::f64::consts::PI, mv: None, atk: None };
            out.h = s.h.js_min(SD_PHASE_AT[1] * s.m);
            out.rk = f(w, "up") + sd_fight_profile(mk_strs(s).as_deref()).reset_first_ms;
            out
        }
        "ec" => {
            let list = w.get("e").and_then(Value::as_array).cloned().unwrap_or_default();
            let ec = list
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let had = s.ec.as_ref().and_then(|l| l.get(i));
                    let mut b = match had {
                        Some(e) if f(w, "r") != i as f64 => e.body.clone(),
                        _ => echo_at(i),
                    };
                    if had.is_some() && f(w, "d") == i as f64 {
                        b = stopped(&b, f(w, "at"));
                    }
                    let at = |k: usize| t.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
                    SdEcho { body: b, h: at(0), m: at(1), up: at(2), dn: at(3) }
                })
                .collect();
            out.ph = 2f64.js_max(s.ph);
            out.ec = Some(ec);
            out
        }
        "cx" => {
            let m = f(w, "m");
            let c = w.get("c").and_then(Value::as_array).map_or_else(Vec::new, |l| {
                l.iter()
                    .map(|q| {
                        let [x, z, _] = triple(q);
                        [x, z, m]
                    })
                    .collect()
            });
            out.cx = Some(SdHearts { i: f(w, "i"), m, c });
            out
        }
        "cxh" => {
            let Some(cx) = s.cx.as_ref().filter(|c| c.i == f(w, "i")) else { return s.clone() };
            let h = w.get("h").and_then(Value::as_array).cloned().unwrap_or_default();
            let c =
                cx.c.iter()
                    .enumerate()
                    .map(|(k, q)| {
                        let v = h.get(k).and_then(Value::as_f64).filter(|v| v.is_finite());
                        [q[0], q[1], v.unwrap_or(q[2])]
                    })
                    .collect();
            out.cx = Some(SdHearts { c, ..cx.clone() });
            out
        }
        "cxb" => {
            let c = f(w, "c");
            let Some(cx) =
                s.cx.as_ref().filter(|x| x.i == f(w, "i") && c >= 0.0 && c.fract() == 0.0 && (c as usize) < x.c.len())
            else {
                return s.clone();
            };
            let hit = c as usize;
            let list = cx.c.iter().enumerate().map(|(k, q)| if k == hit { [q[0], q[1], 0.0] } else { *q }).collect();
            out.cx = Some(SdHearts { c: list, ..cx.clone() });
            out
        }
        "stun" => {
            out.su = f(w, "until");
            out.stun_at = f(w, "at");
            out.rem = stopped(&s.rem, f(w, "at"));
            out.cx = None;
            out.rk = f(w, "until") + sd_fight_profile(mk_strs(s).as_deref()).reset_ms;
            out
        }
        "fell" => {
            let dm = w.get("dm").filter(|d| truthy(d)).cloned();
            if let Some(had) = &s.fell {
                if dm.is_some() && had.dm.as_ref().is_none_or(|d| !truthy(d)) {
                    out.fell = Some(SdFell { dm, ..had.clone() });
                }
                return out;
            }
            out.fell =
                Some(SdFell { at: f(w, "at"), top: w.get("top").cloned().unwrap_or(Value::Null), n: f(w, "n"), dm });
            out.rem = stopped(&s.rem, f(w, "at"));
            out.h = 0.0;
            out.clk = None;
            out.cx = None;
            out
        }
        "lost" => {
            out.lost = f(w, "at");
            out
        }
        _ => s.clone(),
    }
}
fn triple(q: &Value) -> [f64; 3] {
    let at = |k: usize| q.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    [at(0), at(1), at(2)]
}
/// A JSON value as JavaScript's truthiness reads it.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
