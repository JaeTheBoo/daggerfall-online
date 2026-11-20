//! A duel's result as the relay that refereed it signed it (`d1.<claims>.<signature>`), read the client's way: the
//! claims, signed or not, never a verdict. Ported from `src/net/duel/duelReceipt.js` (`readDuelReceipt`,
//! `duelReceiptValid`); minting and verifying are the relay's and the account service's.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::js;

/// `DUEL_RECEIPT_V`.
pub const DUEL_RECEIPT_V: &str = "d1";
/// `DUEL_RECEIPT_TTL_S`: a day.
pub const DUEL_RECEIPT_TTL_S: i64 = 24 * 3600;
/// `DUEL_RECEIPT_MAX`: the bound on a receipt's length.
pub const DUEL_RECEIPT_MAX: usize = 400;

/// Every other receipt's own fields: never in a duel's (`DUEL_FOREIGN`).
const DUEL_FOREIGN: [&str; 21] =
    ["s", "l", "sk", "sw", "sd", "r", "a", "h", "th", "k", "t", "o", "d", "b", "x", "y", "c", "j", "q", "u", "z"];

/// A duel receipt's claims, and whether it came signed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DuelReceiptClaims {
    /// The two duellists' accounts, the challenger's first.
    pub f: [String; 2],
    /// The winner's place in `f`.
    pub w: u8,
    /// The bout's id (twelve hex).
    pub n: String,
    /// Issued, epoch seconds.
    pub i: i64,
    /// Expires, epoch seconds.
    pub e: i64,
    /// A signature rides it.
    pub signed: bool,
}

/// `duelReceiptValid`: everything a well-formed duel receipt's claims must be, before any signature.
pub fn duel_receipt_valid(c: &Value) -> bool {
    claims_of(c, false).is_some()
}

fn claims_of(c: &Value, signed: bool) -> Option<DuelReceiptClaims> {
    let o = c.as_object()?;
    if DUEL_FOREIGN.iter().any(|f| o.contains_key(*f)) {
        return None;
    }
    let f = o.get("f")?.as_array().filter(|f| f.len() == 2)?;
    let a = f[0].as_str().filter(|s| js::id_ok(s))?;
    let b = f[1].as_str().filter(|s| js::id_ok(s))?;
    if a == b {
        return None;
    }
    let w = if js::is_num(o.get("w"), 0.0) {
        0
    } else if js::is_num(o.get("w"), 1.0) {
        1
    } else {
        return None;
    };
    let n = o.get("n")?.as_str().filter(|n| js::lower_hex(n, 12))?;
    let i = js::safe_int_of(o.get("i"))?;
    let e = js::safe_int_of(o.get("e"))?;
    if e <= i || e - i > DUEL_RECEIPT_TTL_S {
        return None;
    }
    Some(DuelReceiptClaims { f: [a.into(), b.into()], w, n: n.into(), i, e, signed })
}

/// `readDuelReceipt`: the claims of a duel receipt, signed or not; None for anything else.
pub fn read_duel_receipt(r: &str) -> Option<DuelReceiptClaims> {
    let (c, signed) = js::receipt_body(r, DUEL_RECEIPT_V, DUEL_RECEIPT_MAX)?;
    claims_of(&c, signed)
}
