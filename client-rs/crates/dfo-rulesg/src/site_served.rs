//! A hideout's chest and a fallen resident's remains under the character's home (`src/scenes/livingWorld/siteServed.js`):
//! the home rolls what they hold, and the page lays its roll, never its own. Each answers "asking" while the home is
//! asked, the pieces to lay once it answers (coin as gold stacks claimed by their slot's key), or "refused" where the
//! home refused. With no home that holds the rules the page lays its own.
//!
//! The home's half (`src/systems/spoilHome.js` `spoilsServed`, `spoilsNow`) is the caller's: it passes a [`SpoilHome`],
//! the same seam shape as dfo-scenerules `delve_vault_served`.

use serde_json::{json, Value};

use dfo_loot::generate::Gen;
use dfo_rulesc::net::realm::site_terms::SITE_ROBBED_MAX;

/// What `spoilsNow(pool, receipt, OWN, { t })` answers for a site's receipt.
#[derive(Clone, Debug, PartialEq)]
pub enum SpoilsNow {
    /// `undefined`: the home is being asked.
    Asking,
    /// `null`: the home refused the receipt.
    Refused,
    /// `OWN` came back: the home holds no rules for spoils, the page lays its own.
    Own,
    /// The home's roll: its `{ kind: 'item', item }` and `{ kind: 'gold', gold, key? }` entries.
    Roll(Vec<Value>),
}

/// The home spoils are asked through: `None` where no home serves spoils (`spoilsServed()` false), else
/// `spoilsNow(pool, receipt, OWN, { t })` as a function of the pool, the receipt and the site's terms `t`.
pub type SpoilHome<'a> = Option<&'a dyn Fn(&str, &str, &Value) -> SpoilsNow>;

/// A piece a site lays. `coin` is `Some` for a gold stack of the home's roll: it is claimed as `{ kind: 'spoil', key }`
/// (src/systems/coinOrigin.js `coinMarked`), `key` the roll entry's slot key if it had one.
#[derive(Clone, Debug, PartialEq)]
pub struct LaidPiece {
    pub item: Value,
    pub coin: Option<Option<String>>,
}

/// What a site lays.
#[derive(Clone, Debug, PartialEq)]
pub enum SiteLay {
    /// `undefined`: not laid until the home answers.
    Asking,
    /// `null`: the home refused; nothing is laid.
    Refused,
    /// The pieces to lay.
    Lay(Vec<LaidPiece>),
}

/// The kinds of party that keep a counter, whose purse a band takes a share of (`COUNTER_KINDS`).
const COUNTER_KINDS: [&str; 3] = ["merchant", "carter", "pedlar"];

/// A trip a band robbed, as the chest's terms read it.
#[derive(Clone, Debug, PartialEq)]
pub struct RobbedTrip {
    /// `CARAVAN_QUALITY(trip)`.
    pub quality: f64,
    /// The trip's kind (`tr.kind`).
    pub kind: Option<String>,
}

impl RobbedTrip {
    /// A living-world trip as robbed.
    pub fn of(trip: &dfo_society::lw_trips::Trip) -> RobbedTrip {
        RobbedTrip { quality: dfo_society::lw_caravan_door::caravan_quality(trip), kind: Some(trip.kind.clone()) }
    }
}

/// `s.slice(0, n)` on UTF-16 units.
fn slice_units(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// `Number.isSafeInteger(v) && v > 0`.
fn positive_safe_int(v: Option<&Value>) -> Option<f64> {
    let x = v?.as_f64()?;
    (x.fract() == 0.0 && x > 0.0 && x <= 9_007_199_254_740_991.0).then_some(x)
}

/// `laid(list)`: a roll's list as the pieces a container lays; anything else in it is skipped.
pub fn laid(gen: &Gen, list: &[Value]) -> Vec<LaidPiece> {
    let mut out = Vec::new();
    for p in list {
        match p.get("kind").and_then(Value::as_str) {
            Some("item") => {
                if let Some(it) = p.get("item").filter(|it| it.is_object() || it.is_array()) {
                    out.push(LaidPiece { item: it.clone(), coin: None });
                }
            }
            Some("gold") => {
                if let Some(g) = positive_safe_int(p.get("gold")) {
                    let key = p.get("key").and_then(Value::as_str).map(str::to_string);
                    out.push(LaidPiece { item: gen.gold_stack(g).to_value(), coin: Some(key) });
                }
            }
            _ => {}
        }
    }
    out
}

fn own(items: Vec<Value>) -> SiteLay {
    SiteLay::Lay(items.into_iter().map(|item| LaidPiece { item, coin: None }).collect())
}

/// `served(pool, key, t, local)`: the page's own `local` with no home that holds the rules, else the home's roll.
pub fn served(
    gen: &Gen,
    home: SpoilHome,
    pool: &str,
    key: &str,
    t: &Value,
    local: impl FnOnce() -> Vec<Value>,
) -> SiteLay {
    let Some(now) = home else { return own(local()) };
    match now(pool, &slice_units(&format!("{pool}:{key}"), 1024), t) {
        SpoilsNow::Asking => SiteLay::Asking,
        SpoilsNow::Refused => SiteLay::Refused,
        SpoilsNow::Own => own(local()),
        SpoilsNow::Roll(list) => SiteLay::Lay(laid(gen, &list)),
    }
}

/// `chestServed(band, take)`: a band's chest (`take.items`, robbed of `robbed`) as it lays.
pub fn chest_served(gen: &Gen, home: SpoilHome, band: &str, items: &[Value], robbed: &[RobbedTrip]) -> SiteLay {
    let rb: Vec<Value> = robbed
        .iter()
        .take(SITE_ROBBED_MAX)
        .map(|tr| {
            let counter = tr.kind.as_deref().is_some_and(|k| COUNTER_KINDS.contains(&k));
            json!([dfo_items::js::number(tr.quality), u8::from(counter)])
        })
        .collect();
    if rb.is_empty() {
        return own(items.to_vec());
    }
    served(gen, home, "hideout", band, &json!({ "rb": rb }), || items.to_vec())
}

/// A fallen resident as the remains' terms read them.
#[derive(Clone, Debug, PartialEq)]
pub struct RemainsResident<'a> {
    /// `res.id` (`None`: the key stands in).
    pub id: Option<&'a str>,
    /// `res.name` (`None`: '?').
    pub name: Option<&'a str>,
    pub cls: f64,
    pub female: bool,
    pub town: f64,
    pub home: Option<f64>,
}

/// The remains' terms `t` (`{ c, x, n, w, h, i }`).
pub fn remains_terms(res: &RemainsResident, key: &str) -> Value {
    let h = res.home.filter(|h| h.fract() == 0.0 && *h >= 0.0).map(dfo_items::js::number).unwrap_or(Value::Null);
    json!({
        "c": dfo_js::to_int32(res.cls),
        "x": u8::from(res.female),
        "n": slice_units(res.name.unwrap_or("?"), 64),
        "w": dfo_js::to_uint32(res.town),
        "h": h,
        "i": slice_units(res.id.unwrap_or(key), 64),
    })
}

/// `remainsServed(res, key, local)`: a fallen resident's remains as they lay, `local` the page's own goods.
pub fn remains_served(
    gen: &Gen,
    home: SpoilHome,
    res: &RemainsResident,
    key: &str,
    local: impl FnOnce() -> Vec<Value>,
) -> SiteLay {
    served(gen, home, "remains", key, &remains_terms(res, key), local)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_and_safe_ints() {
        assert_eq!(slice_units("abc", 2), "ab");
        assert_eq!(positive_safe_int(Some(&json!(3))), Some(3.0));
        assert_eq!(positive_safe_int(Some(&json!(0))), None);
        assert_eq!(positive_safe_int(Some(&json!(1.5))), None);
        assert_eq!(positive_safe_int(Some(&json!(1e300))), None);
        assert_eq!(positive_safe_int(Some(&json!("3"))), None);
    }

    #[test]
    fn terms_bound_their_fields() {
        let res = RemainsResident { id: None, name: None, cls: -1.5, female: true, town: -1.0, home: Some(2.5) };
        assert_eq!(
            remains_terms(&res, "k"),
            json!({ "c": -1, "x": 1, "n": "?", "w": 4294967295u32, "h": null, "i": "k" })
        );
    }
}
