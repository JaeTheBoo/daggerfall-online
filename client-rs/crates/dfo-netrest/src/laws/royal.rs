//! `src/net/royalLink.js`: the Royal Tourney's room words folded into what this page knows, and what the HUD says of it. The
//! room referees every bout; this only shows it.
//!
//! Full paths of the JS this module ports: `src/net/royalLink.js`.

use serde_json::Value;

use super::util::{text_of, truthy};
use crate::js::{grouped, jsmath, num_str, round};

/// `src/net/siege/siegeRef.js` ROYAL_RING.askMs: how long a challenge stands.
pub const ROYAL_ASK_MS: f64 = 30_000.0;
/// `src/net/royalLink.js` ROYAL_HUD_ROWS.
pub const ROYAL_HUD_ROWS: usize = 5;
/// `src/net/royalLink.js` ROYAL_LAST_SHOWN_MS.
pub const ROYAL_LAST_SHOWN_MS: f64 = 10_000.0;

/// A contender's vitality.
#[derive(Clone, Debug, PartialEq)]
pub struct Fighter {
    /// Health now.
    pub hp: f64,
    /// Its most.
    pub max: f64,
    /// Down.
    pub down: bool,
}

/// The bout in the ring.
#[derive(Clone, Debug, PartialEq)]
pub struct Bout {
    /// One contender.
    pub a: String,
    /// The other.
    pub b: String,
    /// Its number.
    pub n: f64,
    /// When it starts, ms.
    pub s: f64,
    /// When it ends, ms.
    pub e: f64,
}

/// A bout's end as heard.
#[derive(Clone, Debug, PartialEq)]
pub struct BoutEnd {
    /// Its number.
    pub n: f64,
    /// The winner.
    pub w: String,
    /// The loser.
    pub l: String,
    /// Whether it counts on the ladder.
    pub c: bool,
    /// When it was heard.
    pub at: f64,
}

/// `src/net/royalLink.js` RoyalState: what this page knows of the Tourney. Keyed lists keep JS's object key order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoyalState {
    /// Each contender's vitality.
    pub roll: Vec<(String, Fighter)>,
    /// The bout in the ring.
    pub bout: Option<Bout>,
    /// The ladder's rows, `[id, wins, losses]`.
    pub ladder: Vec<Vec<Value>>,
    /// Challenges at this player, by challenger, when heard.
    pub asks: Vec<(String, f64)>,
    /// The last bout's end.
    pub last: Option<BoutEnd>,
    /// The room's last refusal.
    pub no: Option<Value>,
    /// When a word was last heard.
    pub heard_at: f64,
}

/// A canonical array index: JS lists such object keys first, ascending.
fn index_key(k: &str) -> Option<u32> {
    let n: u32 = k.parse().ok()?;
    (n.to_string() == k && n != u32::MAX).then_some(n)
}

/// Keys in JS's own order.
fn js_keys<T>(v: &[(String, T)]) -> Vec<&str> {
    let mut idx: Vec<(u32, &str)> = v.iter().filter_map(|(k, _)| index_key(k).map(|n| (n, k.as_str()))).collect();
    idx.sort_by_key(|p| p.0);
    let mut out: Vec<&str> = idx.into_iter().map(|p| p.1).collect();
    out.extend(v.iter().filter(|(k, _)| index_key(k).is_none()).map(|(k, _)| k.as_str()));
    out
}

fn set<T>(v: &mut Vec<(String, T)>, k: String, x: T) {
    match v.iter_mut().find(|(key, _)| *key == k) {
        Some(e) => e.1 = x,
        None => v.push((k, x)),
    }
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// `src/net/royalLink.js` `foldRoyal(s, g, now)`: one room word folded in.
pub fn fold_royal(s: &mut RoyalState, g: &Value, now: f64) {
    if !truthy(Some(g)) {
        return;
    }
    let id = || text_of(g.get("id"));
    match g["k"].as_str() {
        Some("st") => {
            s.roll.clear();
            for r in g["f"].as_array().into_iter().flatten() {
                let f = Fighter { hp: num(&r[1]), max: num(&r[2]), down: r[3] == 1 };
                set(&mut s.roll, text_of(r.get(0)), f);
            }
        }
        Some("hp") => {
            let h = num(&g["h"]);
            set(&mut s.roll, id(), Fighter { hp: h, max: num(&g["m"]), down: h <= 0.0 });
        }
        Some("fell") => {
            let max = s.roll.iter().find(|(k, _)| *k == id()).map_or(0.0, |(_, f)| f.max);
            set(&mut s.roll, id(), Fighter { hp: 0.0, max, down: true });
        }
        Some("bout") => {
            let (a, b) = (text_of(g.get("a")), text_of(g.get("b")));
            s.asks.retain(|(k, _)| *k != a && *k != b);
            s.bout = Some(Bout { a, b, n: num(&g["n"]), s: num(&g["s"]), e: num(&g["e"]) });
        }
        Some("bend") => {
            let n = num(&g["n"]);
            if s.bout.as_ref().is_some_and(|b| b.n == n) {
                s.bout = None;
            }
            s.last =
                Some(BoutEnd { n, w: text_of(g.get("w")), l: text_of(g.get("l")), c: truthy(g.get("c")), at: now });
        }
        Some("lad") => {
            s.ladder =
                g["l"].as_array().into_iter().flatten().map(|r| r.as_array().cloned().unwrap_or_default()).collect();
        }
        Some("ask") => set(&mut s.asks, id(), now),
        Some("no") => s.no = Some(g["m"].clone()),
        _ => return,
    }
    s.heard_at = now;
}

/// `src/net/royalLink.js` `royalAskStands(s, id, now)`: whether a challenge at this player still stands.
pub fn royal_ask_stands(s: &RoyalState, id: &str, now: f64) -> bool {
    s.asks.iter().find(|(k, _)| k == id).is_some_and(|(_, at)| at.is_finite() && now - at <= ROYAL_ASK_MS)
}

fn clock(ms: f64) -> String {
    let t = jsmath::max(0.0, jsmath::ceil(ms / 1000.0));
    format!("{}:{:0>2}", num_str(jsmath::floor(t / 60.0)), num_str(t % 60.0))
}

fn days_hours(ms: f64) -> String {
    let h = jsmath::max(0.0, jsmath::floor(ms / 3_600_000.0));
    if h >= 24.0 {
        format!("{}d {}h", num_str(jsmath::floor(h / 24.0)), num_str(h % 24.0))
    } else {
        format!("{}h {}m", num_str(h), num_str(jsmath::max(0.0, jsmath::floor(ms / 60_000.0)) % 60.0))
    }
}

/// The Tourney's facts the HUD names: `royalHudModel`'s `t`.
#[derive(Clone, Debug, PartialEq)]
pub struct Tourney {
    /// The seat's name.
    pub seat: String,
    /// The prize, silver.
    pub prize: f64,
    /// When it ends (None: now).
    pub ends_ms: Option<f64>,
}

/// What the HUD says: `royalHudModel`'s answer (its `card` is always null).
#[derive(Clone, Debug, PartialEq)]
pub struct RoyalHud {
    /// The title and the ring.
    pub bar: [String; 2],
    /// The ladder.
    pub sides: String,
    /// This player's own lines.
    pub own: Vec<String>,
}

/// `src/net/royalLink.js` `royalHudModel(s, t, me, now, { watching, name })`: the siege HUD's shape for the Tourney.
pub fn royal_hud_model(
    s: &RoyalState,
    t: &Tourney,
    me: &str,
    now: f64,
    watching: bool,
    name: &dyn Fn(&str) -> String,
) -> RoyalHud {
    let who = |id: &str| -> String {
        if id == me {
            return "You".into();
        }
        let n = name(id);
        if n.is_empty() {
            "a contender".into()
        } else {
            n
        }
    };
    let title = format!(
        "THE ROYAL TOURNEY OF {}   prize {} silver   ends in {}",
        t.seat.to_uppercase(),
        if t.prize < 0.0 { format!("-{}", grouped(t.prize)) } else { grouped(t.prize) },
        days_hours(t.ends_ms.unwrap_or(now) - now)
    );
    let ring = match &s.bout {
        None => "The ring is empty. Challenge a contender from their card.".to_string(),
        Some(b) if now < b.s => format!(
            "BOUT {}: {} against {} - begins in {}",
            num_str(b.n),
            who(&b.a),
            who(&b.b),
            num_str(jsmath::max(1.0, jsmath::ceil((b.s - now) / 1000.0)))
        ),
        Some(b) => format!("BOUT {}: {} against {}   {}", num_str(b.n), who(&b.a), who(&b.b), clock(b.e - now)),
    };
    let ladder = s
        .ladder
        .iter()
        .take(ROYAL_HUD_ROWS)
        .enumerate()
        .map(|(i, r)| {
            let c = |k: usize| r.get(k).map_or_else(|| "undefined".to_string(), |v| text_of(Some(v)));
            let id = r
                .first()
                .filter(|v| truthy(Some(v)))
                .map_or_else(|| "someone gone".to_string(), |v| who(&text_of(Some(v))));
            format!("{}. {id} {}-{}", i + 1, c(1), c(2))
        })
        .collect::<Vec<_>>()
        .join("   ");
    let mut own = Vec::new();
    if watching {
        own.push("Watching the Royal Tourney".to_string());
    } else {
        let f = s.roll.iter().find(|(k, _)| k == me).map(|(_, f)| f);
        if let (Some(f), Some(b)) = (f, &s.bout) {
            if b.a == me || b.b == me {
                let bars = if f.max > 0.0 { round((10.0 * f.hp) / f.max) } else { 0.0 };
                // the JS throws past 0..10 (a negative repeat); held to it here
                let full = bars.clamp(0.0, 10.0) as usize;
                own.push(format!(
                    "vitality  {}{}  {} / {}",
                    "|".repeat(full),
                    ".".repeat(10 - full),
                    num_str(f.hp),
                    num_str(f.max)
                ));
            }
        }
        let mine = s.ladder.iter().find(|r| r.first().and_then(Value::as_str) == Some(me));
        own.push(match mine {
            Some(r) => {
                let (w, l) = (r.get(1).cloned().unwrap_or(Value::Null), r.get(2).cloned().unwrap_or(Value::Null));
                format!(
                    "You: {} {}, {} {}",
                    text_of(Some(&w)),
                    if w == 1 { "win" } else { "wins" },
                    text_of(Some(&l)),
                    if l == 1 { "loss" } else { "losses" }
                )
            }
            None => "You have no bout won yet.".into(),
        });
        for id in js_keys(&s.asks) {
            if royal_ask_stands(s, id, now) {
                own.push(format!("{} challenges you. Challenge them back from their card to accept.", who(id)));
            }
        }
        if let Some(last) = s.last.as_ref().filter(|l| (l.w == me || l.l == me) && now - l.at < ROYAL_LAST_SHOWN_MS) {
            own.push(
                if last.w == me {
                    if last.c {
                        "You won the bout."
                    } else {
                        "You won the bout, but you two have met 3 times today, so it does not count on the ladder."
                    }
                } else {
                    "You lost the bout."
                }
                .into(),
            );
        }
    }
    RoyalHud {
        bar: [title, ring],
        sides: if ladder.is_empty() { "No bout has been won yet.".into() } else { ladder },
        own,
    }
}
