//! A fallen's remains as the client reads them: the drop fitted to a remains (src/net/wild/wildLaw.js `remainsFit`,
//! `recordFits`), the killer's named piece (`remainsNamedFor`), whose remains are mine (src/net/wild/wildRemains.js
//! `remainsMine`), the pile's look, and who I am in the zone (src/net/wild/wildSelf.js). The room's keeping of remains
//! and the hub's halls (the rest of src/net/wild/wildLaw.js) are the relay's.

use serde_json::Value;

use super::js::json_len;

/// A remains' most records (src/net/wire.js `WILD_REMAINS_ITEMS_MAX`).
// shortcut: private copy of src/net/wire.js:WILD_REMAINS_ITEMS_MAX and WILD_ITEMS_MAX (owned by the net port), dedupe at merge.
pub const WILD_REMAINS_ITEMS_MAX: usize = 96;
/// The most records a `ri` word carries (src/net/wire.js `WILD_ITEMS_MAX`).
pub const WILD_ITEMS_MAX: usize = 16;
/// A remains' bytes in storage, at most (src/net/wild/wildLaw.js `WILD_REMAINS_BYTES_MAX`).
pub const WILD_REMAINS_BYTES_MAX: usize = 100 * 1024;
/// One record's most JSON in a remains (src/net/wild/wildLaw.js `WILD_RECORD_BYTES_MAX`).
pub const WILD_RECORD_BYTES_MAX: usize = 4096;
/// A remains' storage key prefix (src/net/wild/wildLaw.js `WILD_REMAINS_PREFIX`).
pub const WILD_REMAINS_PREFIX: &str = "wild:";

/// How many of `items`' head a remains keeps: `WILD_REMAINS_ITEMS_MAX` of them and `WILD_REMAINS_BYTES_MAX` of their
/// JSON (src/net/wild/wildLaw.js `remainsFit`, which answers that head). None for no list: nothing.
pub fn remains_fit(items: Option<&[Value]>) -> usize {
    let mut bytes = 2;
    let mut n = 0;
    for it in items.unwrap_or(&[]) {
        if n >= WILD_REMAINS_ITEMS_MAX {
            break;
        }
        let size = json_len(it) + 1;
        if bytes + size > WILD_REMAINS_BYTES_MAX {
            break;
        }
        bytes += size;
        n += 1;
    }
    n
}

/// May this record lie in a remains at all (src/net/wild/wildLaw.js `recordFits`)?
pub fn record_fits(it: &Value) -> bool {
    json_len(it) <= WILD_RECORD_BYTES_MAX
}

/// The account record `i` is named for: the killer's worn piece is the killer's (`wk`) alone (src/net/wild/wildLaw.js
/// `remainsNamedFor`). `wk` the remains' killer, `wi` its piece's place.
pub fn remains_named_for(wk: Option<&str>, wi: f64, i: f64) -> Option<String> {
    wk.filter(|k| !k.is_empty() && i == wi).map(str::to_owned)
}

/// The pile's icon: archive 216's sack, record 0 (src/net/wild/wildRemains.js `WILD_PILE_ICON`).
pub const WILD_PILE_ICON: (u32, u32) = (216, 0);
/// What a remains pile weighs and says when something is put on it (src/net/wild/wildRemains.js `WILD_NO_STORE`).
pub const WILD_NO_STORE_KG: f64 = 0.0;
/// `WILD_NO_STORE.name` (src/net/wild/wildRemains.js).
pub const WILD_NO_STORE_NAME: &str = "These remains";

fn nz(s: Option<&str>) -> Option<&str> {
    s.filter(|s| !s.is_empty())
}

/// Is a remains mine (src/net/wild/wildRemains.js `remainsMine`): the fallen's account where both are known, else the
/// peer that laid it, or my own deposit's id. `os`, `oid`, `r` the remains'; `acct`, `peer`, `laid` mine.
pub fn remains_mine(
    os: Option<&str>,
    oid: Option<&str>,
    r: &str,
    acct: Option<&str>,
    peer: Option<&str>,
    laid: Option<&str>,
) -> bool {
    let by_owner = match (nz(os), nz(acct)) {
        (Some(o), Some(a)) => o == a,
        _ => nz(oid).is_some_and(|o| Some(o) == peer),
    };
    by_owner || nz(laid).is_some_and(|l| l == r)
}

/// My account in the zone (src/net/wild/wildSelf.js `wildSelf`): the hub's word where it seated me, else the signed-in
/// session's (`session_id`, the id of the session src/net/accountClient.js `storedSession` accepts); None for neither.
pub fn wild_self(social_acct: Option<&str>, session_id: Option<&str>) -> Option<String> {
    social_acct.filter(|s| !s.is_empty()).or(session_id.filter(|s| !s.is_empty())).map(str::to_owned)
}
