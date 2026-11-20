//! `src/net/stationLaw.js`: the stations' fees and the voucher a fee's payment leaves on a work. `workStation` reads the
//! recipe tables (src/net/professionLaw.js, src/net/recipeLaw.js) and `feeSplit` the save's coin (src/net/realm/homeChange.js), neither in this
//! crate's reach; the HMAC signing is the account service's (it holds the vault key), and so are its checks
//! (`voucherTrue`, `refusalTrue`, run by the game server's station acts): the client never checks a voucher's HMAC.
//! Those are not ported here.
//!
//! Full paths of the JS this module ports: `src/net/stationLaw.js`.

use serde_json::Value;

use crate::js::is_safe_integer;

/// `src/net/stationLaw.js` STATION_FEES: each station's fee, by its name in a voucher.
pub const STATION_FEES: [(&str, f64); 7] = [
    ("alchemy", 25.0),
    ("enchant", 50.0),
    ("forge", 50.0),
    ("jewel", 50.0),
    ("loom", 50.0),
    ("mason", 50.0),
    ("workbench", 50.0),
];
/// `src/net/stationLaw.js` VOUCHER_MAX.
pub const VOUCHER_MAX: usize = 120;

/// A station's fee, or None.
pub fn station_fee(f: &str) -> Option<f64> {
    STATION_FEES.iter().find(|s| s.0 == f).map(|s| s.1)
}

/// `src/net/stationLaw.js` `stationOk(f)`: a station that asks a fee.
pub fn station_ok(f: Option<&str>) -> bool {
    f.and_then(station_fee).is_some()
}

/// `src/net/stationLaw.js` `decorStationOf(f)`: the decor piece's name for a station.
pub fn decor_station_of(f: &str) -> &str {
    if f == "jewel" {
        "jeweller"
    } else {
        f
    }
}

fn whole(v: &Value, least: f64, most: f64) -> bool {
    v.as_f64().is_some_and(|x| is_safe_integer(x) && x >= least && x <= most)
}

/// `src/net/stationLaw.js` `freeRoomOk(v)`: a free station's room, `[mapId, buildingKey]`.
pub fn free_room_ok(v: &Value) -> bool {
    v.as_array().is_some_and(|a| {
        a.len() == 2 && whole(&a[0], -2_147_483_648.0, 4_294_967_295.0) && whole(&a[1], 0.0, 4_294_967_295.0)
    })
}

fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `src/net/stationLaw.js` WORK_ID_RE: 16 hex digits.
pub fn work_id_ok(s: &str) -> bool {
    hex(s, 16)
}

/// `src/net/stationLaw.js` STATION_SIG_RE: a hex HMAC.
pub fn station_sig_ok(s: &str) -> bool {
    hex(s, 64)
}

/// A voucher's parts: `src/net/stationLaw.js` `voucherParts`' answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Voucher {
    /// The work's id.
    pub w: String,
    /// The station.
    pub f: String,
    /// The fee.
    pub g: f64,
    /// The signature.
    pub sig: String,
}

/// `src/net/stationLaw.js` `voucherParts(v)`: the parts when the fee is its station's, or None.
pub fn voucher_parts(v: &str) -> Option<Voucher> {
    if super::util::js_len(v) > VOUCHER_MAX {
        return None;
    }
    let p: Vec<&str> = v.split('.').collect();
    let [w, f, g, sig] = p[..] else { return None };
    let fee_ok = (1..=9).contains(&g.len()) && g.bytes().all(|b| b.is_ascii_digit());
    if !work_id_ok(w) || !(1..=12).contains(&f.len()) || !f.bytes().all(|b| b.is_ascii_lowercase()) || !fee_ok {
        return None;
    }
    if !station_sig_ok(sig) {
        return None;
    }
    let g: f64 = g.parse().ok()?;
    (station_fee(f) == Some(g)).then(|| Voucher { w: w.into(), f: f.into(), g, sig: sig.into() })
}

/// `src/net/stationLaw.js` `voucherText(w, f, g, sig)`.
pub fn voucher_text(w: &str, f: &str, g: f64, sig: &str) -> String {
    format!("{w}.{f}.{}.{sig}", crate::js::num_str(g))
}
