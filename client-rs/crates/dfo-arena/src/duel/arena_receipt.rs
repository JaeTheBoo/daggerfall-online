//! A bout's receipt (`a1.<claims>.<signature>`) read the client's way: the claims, signed or not, never a verdict.
//! Ported from `src/net/arena/arenaReceipt.js` (`readArenaReceipt`, `arenaReceiptValid`); minting is the relay's and
//! verifying the account service's.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::arena_law::{arena_bout_id_ok, arena_ticket_ok, ARENA_HOW, ARENA_TIERS, ARENA_TIER_BOUTS};
use super::js;

/// `ARENA_RECEIPT_V`.
pub const ARENA_RECEIPT_V: &str = "a1";
/// `ARENA_RECEIPT_TTL_S`: a week.
pub const ARENA_RECEIPT_TTL_S: i64 = 7 * 24 * 3600;
/// `ARENA_RECEIPT_MAX`.
pub const ARENA_RECEIPT_MAX: usize = 640;
/// `FOREIGN`: another signed shape's fields.
const FOREIGN: [&str; 12] = ["n", "k", "t", "g", "o", "d", "b", "c", "x", "w", "y", "l"];

/// A bout receipt's claims: a ladder bout's (`a` 'l': `s q u z`) or a players' (`a` 'p': `f`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArenaReceiptClaims {
    /// 'l' the ladder, 'p' players.
    pub a: String,
    /// The bout's id.
    pub j: String,
    /// A ladder bout's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s: Option<String>,
    /// A ladder bout's tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<i64>,
    /// A ladder bout's bout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<i64>,
    /// A ladder attempt's ticket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<String>,
    /// A players' bout's two accounts, side 0 first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub f: Option<[String; 2]>,
    /// The result: a ladder bout 1 won / 0 lost; players' 0 / 1 the side that won, 2 a draw.
    pub r: i64,
    /// How it ended.
    pub h: String,
    /// Issued.
    pub i: i64,
    /// Expires.
    pub e: i64,
    /// A signature rides it.
    pub signed: bool,
}

/// `arenaReceiptValid`: everything a well-formed bout receipt's claims must be, before any signature.
pub fn arena_receipt_valid(c: &Value) -> bool {
    claims_of(c, false).is_some()
}

fn claims_of(c: &Value, signed: bool) -> Option<ArenaReceiptClaims> {
    let o = c.as_object()?;
    if FOREIGN.iter().any(|k| o.contains_key(*k)) {
        return None;
    }
    let j = o.get("j")?.as_str().filter(|j| arena_bout_id_ok(j))?;
    let h = o.get("h")?.as_str().filter(|h| ARENA_HOW.contains(h))?;
    let int_in = |k: &str, lo: f64, hi: f64| {
        js::num_of(o.get(k)).filter(|x| js::is_int(*x) && *x >= lo && *x <= hi).map(|x| x as i64)
    };
    let a = o.get("a").and_then(Value::as_str);
    let mut out = ArenaReceiptClaims {
        a: String::new(),
        j: j.into(),
        s: None,
        q: None,
        u: None,
        z: None,
        f: None,
        r: 0,
        h: h.into(),
        i: 0,
        e: 0,
        signed,
    };
    match a {
        Some("l") => {
            if o.contains_key("f") {
                return None;
            }
            out.s = Some(o.get("s")?.as_str().filter(|s| js::id_ok(s))?.into());
            out.q = Some(int_in("q", 0.0, (ARENA_TIERS - 1) as f64)?);
            out.u = Some(int_in("u", 0.0, ARENA_TIER_BOUTS as f64)?);
            out.r = int_in("r", 0.0, 1.0)?;
            if o.contains_key("z") {
                out.z = Some(o.get("z")?.as_str().filter(|z| arena_ticket_ok(z))?.into());
            }
        }
        Some("p") => {
            if ["s", "q", "u", "z"].iter().any(|k| o.contains_key(*k)) {
                return None;
            }
            let f = o.get("f")?.as_array().filter(|f| f.len() == 2)?;
            let x = f[0].as_str().filter(|s| js::id_ok(s))?;
            let y = f[1].as_str().filter(|s| js::id_ok(s))?;
            if x == y {
                return None;
            }
            out.f = Some([x.into(), y.into()]);
            out.r = int_in("r", 0.0, 2.0)?;
        }
        _ => return None,
    }
    out.a = a.unwrap_or_default().into();
    out.i = js::safe_int_of(o.get("i"))?;
    out.e = js::safe_int_of(o.get("e"))?;
    if out.e <= out.i || out.e - out.i > ARENA_RECEIPT_TTL_S {
        return None;
    }
    Some(out)
}

/// `readArenaReceipt`: the claims of a bout receipt the relay handed this socket, signed or not; None for anything
/// else.
pub fn read_arena_receipt(r: &str) -> Option<ArenaReceiptClaims> {
    let (c, signed) = js::receipt_body(r, ARENA_RECEIPT_V, ARENA_RECEIPT_MAX)?;
    claims_of(&c, signed)
}
