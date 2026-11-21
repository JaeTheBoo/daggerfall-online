//! `src/systems/caravanVisit.js`: who may walk into a caravan, the driven caravan's entry, and the caravan's decor
//! document. The entry codes and guild tag are ported in `dfo-powers::mounts::wire`; this holds the rest.

use serde_json::{json, Value};

use dfo_seats::home::{home_entry_ok, home_may_enter, HomeDoor, HOME_ENTRY_DEFAULT};
use dfo_tail::decor::law::{decor_base_key_ok, decor_piece_of, DECOR_CAP, DECOR_HIDDEN_CAP};

/// `src/systems/wagon/wagonKinds.js`: the Small Cart's template, every wagon's.
const TRANSPORT_SMALL_CART: f64 = 93.0;

/// `caravanGuildTag(tag)`: two to four capitals or digits, else None.
pub fn caravan_guild_tag(tag: &Value) -> Option<&str> {
    tag.as_str()
        .filter(|t| (2..=4).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()))
}

fn wagon_kind(item: &Value) -> &'static str {
    item.get("wagonKind")
        .and_then(Value::as_str)
        .and_then(dfo_travel::wagon::valid_wagon_kind)
        .map_or("cart", |w| w.key)
}
fn wagon_rank(item: &Value) -> u8 {
    dfo_travel::wagon::valid_wagon_kind(wagon_kind(item)).map_or(0, |w| w.rank)
}
fn is_wagon_item(item: &Value) -> bool {
    item.get("templateIndex").and_then(Value::as_f64) == Some(TRANSPORT_SMALL_CART)
}

/// `src/systems/wagon/wagonKinds.js` activeWagonItem: the best wagon carried (the highest rank; the first of a rank).
pub fn active_wagon_item(items: &[Value]) -> Option<usize> {
    let mut best: Option<(usize, u8)> = None;
    for (i, it) in items.iter().enumerate().filter(|(_, it)| is_wagon_item(it)) {
        let r = wagon_rank(it);
        if best.is_none_or(|(_, b)| r > b) {
            best = Some((i, r));
        }
    }
    best.map(|(i, _)| i)
}

/// `setDrivenCaravanEntry(items, entry)`: sets the driven caravan's entry (the default drops the field; the item is
/// rebuilt with `wagonEntry` last); the entry set, or None.
pub fn set_driven_caravan_entry(items: &mut [Value], entry: &str) -> Option<String> {
    let at = active_wagon_item(items)?;
    if wagon_kind(&items[at]) != "caravan" || !home_entry_ok(entry) {
        return None;
    }
    let mut rest = items[at].as_object()?.clone();
    rest.shift_remove("wagonEntry");
    if entry != HOME_ENTRY_DEFAULT {
        rest.insert("wagonEntry".into(), json!(entry));
    }
    items[at] = Value::Object(rest);
    Some(entry.to_string())
}

/// `caravanMayEnter(t, { partyNames, guild })`: `t` is the caravan's `{ owner, entry, guild }`; `guild` the
/// visitor's own guild tag.
pub fn caravan_may_enter(t: &Value, party_names: &[String], guild: &Value) -> bool {
    let Some(owner) = t.get("owner").and_then(Value::as_str).filter(|o| !o.is_empty()) else { return false };
    let tag = caravan_guild_tag(guild);
    let door = HomeDoor {
        entry: t.get("entry").and_then(Value::as_str).unwrap_or("").to_string(),
        owner: owner.to_string(),
        guildmate: tag.is_some() && caravan_guild_tag(t.get("guild").unwrap_or(&Value::Null)) == tag,
        tenant: f64::NAN,
        ..HomeDoor::default()
    };
    home_may_enter(Some(&door), party_names, 0.0)
}

/// `CARAVAN_VISIT_TEXT`.
pub mod text {
    pub fn entry_row(words: &str) -> String {
        format!("Who may enter: {words}")
    }
    pub fn entry_line(words: &str) -> String {
        format!("Who may enter your caravan: {words}.")
    }
    pub fn shut(owner: &str) -> String {
        format!("This is {owner}'s caravan. Its door is shut.")
    }
    pub const GONE: &str = "The caravan has moved on. You step outside.";
    pub fn closed(owner: &str) -> String {
        format!("{owner} has shut the caravan's door. You step outside.")
    }
}

/// The decor document's version.
pub const CARAVAN_DECOR_V: f64 = 1.0;
/// The most a decor document may weigh: a relay frame's cap (`src/net/wire.js` MAX_FRAME_BYTES) less a margin.
pub const CARAVAN_DECOR_BYTES: usize = 16384 - 512;

fn caravan_hidden_of(raw: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for k in raw.and_then(Value::as_array).into_iter().flatten() {
        if k.as_str().is_some_and(decor_base_key_ok) && !out.contains(k) {
            out.push(k.clone());
        }
    }
    out.truncate(DECOR_HIDDEN_CAP);
    out
}

fn json_len(v: &Value) -> usize {
    crate::js::js_len(&crate::js::js_stringify(v))
}

/// `caravanDecorDoc(pieces, hidden)`: the pieces that are whole and fit, in order, up to the cap and the bytes.
pub fn caravan_decor_doc(pieces: &Value, hidden: &Value) -> Value {
    let h = caravan_hidden_of(Some(hidden));
    let mut bytes = 32 + json_len(&Value::Array(h.clone()));
    let mut p = Vec::new();
    for raw in pieces.as_array().into_iter().flatten() {
        if p.len() as f64 >= DECOR_CAP {
            break;
        }
        let Some(piece) = decor_piece_of(Some(raw)) else { continue };
        let n = json_len(&piece) + 1;
        if bytes + n > CARAVAN_DECOR_BYTES {
            break;
        }
        bytes += n;
        p.push(piece);
    }
    json!({ "v": 1, "p": p, "h": h })
}

fn doc_ok(doc: &Value) -> bool {
    doc.is_object() && doc.get("v").and_then(Value::as_f64) == Some(CARAVAN_DECOR_V)
}

/// `readCaravanDecor(doc)`: the whole pieces of a document, or None.
pub fn read_caravan_decor(doc: &Value) -> Option<Vec<Value>> {
    if !doc_ok(doc) {
        return None;
    }
    let p = doc.get("p")?.as_array()?;
    Some(p.iter().take(DECOR_CAP as usize).filter_map(|x| decor_piece_of(Some(x))).collect())
}

/// `readCaravanHidden(doc)`.
pub fn read_caravan_hidden(doc: &Value) -> Vec<Value> {
    if doc_ok(doc) {
        caravan_hidden_of(doc.get("h"))
    } else {
        Vec::new()
    }
}
