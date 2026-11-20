//! The terms a page names for a site of the living world whose spoils its home rolls (`net/realm/siteTerms.js`): a
//! hideout's chest names each party its band robbed, a fallen resident's remains name its class, sex, name, town,
//! home and id.

use serde_json::Value;

use crate::net::v::{arr, int_in, is_num, len16, nullish, rec, s};

/// `SITE_POOLS`.
pub const SITE_POOLS: [&str; 2] = ["hideout", "remains"];
/// `SITE_ROBBED_MAX`.
pub const SITE_ROBBED_MAX: usize = 8;
/// `SITE_QUALITY`: a robbed party's counter quality, 6 to 20.
pub const SITE_QUALITY: [f64; 2] = [6.0, 20.0];
/// `SITE_CLASSES`: 128 to 145.
pub const SITE_CLASSES: [f64; 2] = [128.0, 145.0];
const REMAINS_KEYS: [&str; 6] = ["c", "x", "n", "w", "h", "i"];

fn text(v: Option<&Value>) -> bool {
    s(v).is_some_and(|t| !t.is_empty() && len16(t) <= 64 && !t.contains(['\n', '\r']))
}

fn robbed_ok(r: &Value) -> bool {
    arr(Some(r)).is_some_and(|r| {
        r.len() == 2
            && int_in(r.first(), SITE_QUALITY[0], SITE_QUALITY[1])
            && (is_num(r.get(1), 0.0) || is_num(r.get(1), 1.0))
    })
}

/// `siteTermsOk`: whether `t` is the terms of a site of pool `pool`.
pub fn site_terms_ok(pool: Option<&Value>, t: Option<&Value>) -> bool {
    let Some(m) = rec(t) else { return false };
    if s(pool) == Some("hideout") {
        return m.len() == 1
            && arr(m.get("rb")).is_some_and(|rb| {
                !rb.is_empty() && rb.len() <= SITE_ROBBED_MAX && rb.iter().all(robbed_ok)
            });
    }
    if s(pool) != Some("remains") || !m.keys().all(|k| REMAINS_KEYS.contains(&k.as_str())) {
        return false;
    }
    int_in(m.get("c"), SITE_CLASSES[0], SITE_CLASSES[1])
        && (is_num(m.get("x"), 0.0) || is_num(m.get("x"), 1.0))
        && text(m.get("n"))
        && int_in(m.get("w"), 0.0, 4_294_967_295.0)
        && (nullish(m.get("h")) || int_in(m.get("h"), 0.0, 4_294_967_295.0))
        && text(m.get("i"))
}
