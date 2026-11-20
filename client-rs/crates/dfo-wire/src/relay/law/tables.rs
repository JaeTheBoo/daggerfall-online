//! The tables family of the wire's laws: the card tables (Hold'em, Iliac Hand, King's Gambit) and the arena, ported
//! from the JS (see law/mod.rs).

use serde_json::{json, Map, Value};

use crate::relay::{finite, integer, js_len, safe_int};

// ── JS value reads ────────────────────────────────────────────────────────────────────────────────────────────────

/// `v.k` as JS reads it: an object's own field, and nothing on any other value (no law here reads a string's or an
/// array's own properties by name).
fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.as_object().and_then(|o| o.get(k))
}

/// The same, through an optional value (`v?.k`).
fn get_o<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v.and_then(|v| get(v, k))
}

/// JS truthiness of a value (`undefined` is `None`).
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `v && typeof v === 'object'`: an object or an array.
fn is_obj(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_) | Value::Array(_)))
}

fn str_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

fn arr(v: Option<&Value>) -> Option<&Vec<Value>> {
    v.and_then(Value::as_array)
}

/// `v === n` for a number `n`.
fn is_num(v: Option<&Value>, n: f64) -> bool {
    v.and_then(Value::as_f64) == Some(n)
}

/// `v === s` for a string `s`.
fn is_str(v: Option<&Value>, s: &str) -> bool {
    str_of(v) == Some(s)
}

/// `Number.isInteger(v) && v >= lo && v <= hi`.
fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    integer(v).is_some_and(|f| f >= lo && f <= hi)
}

/// `Number.isSafeInteger(v) && v >= 0`.
fn safe_nonneg(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|n| n >= 0)
}

/// `list.includes(v)` for a list of numbers.
fn num_in(v: Option<&Value>, list: &[f64]) -> bool {
    v.and_then(Value::as_f64).is_some_and(|f| list.contains(&f))
}

/// `list.includes(v)` for a list of strings.
fn str_in(v: Option<&Value>, list: &[&str]) -> bool {
    str_of(v).is_some_and(|s| list.contains(&s))
}

/// Every byte one of `set`, and `lo..=hi` of them (a JS character-class regex over ASCII).
fn ascii_run(s: &str, lo: usize, hi: usize, ok: impl Fn(u8) -> bool) -> bool {
    (lo..=hi).contains(&s.len()) && s.bytes().all(ok)
}

/// `/^[0-9a-f]{16}$/`: a stake's game id, a bout's, a ticket's.
fn hex16(s: &str) -> bool {
    ascii_run(s, 16, 16, |b| {
        b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
    })
}

fn hex16_v(v: Option<&Value>) -> bool {
    str_of(v).is_some_and(hex16)
}

// ── HOLD'EM (src/net/holdemTable.js) ─────────────────────────────────────────────────────────────────────────────

const HOLDEM_SEATS_MIN: f64 = 2.0;
const HOLDEM_SEATS_MAX: f64 = 6.0;
const HOLDEM_TABLES_MAX: f64 = 16.0;
const HOLDEM_STAKE_MAX: usize = 1024;
const HOLDEM_BBS: [f64; 3] = [2.0, 10.0, 50.0];
const HOLDEM_OPS: [&str; 7] = ["sit", "stand", "act", "look", "void", "ack", "topup"];
const ACTION_TYPES: [&str; 4] = ["fold", "check", "call", "raise"];
const STATE_KEYS: [&str; 12] = [
    "chairs",
    "bb",
    "sb",
    "gold",
    "handNo",
    "button",
    "seed",
    "seats",
    "handSeats",
    "hand",
    "clockAt",
    "last",
];

fn table_ok(m: &Value) -> bool {
    int_in(get(m, "table"), 0.0, HOLDEM_TABLES_MAX - 1.0)
}

/// identityToken.js `STAKE_ID_RE`: `/^[a-z0-9]{16,32}$/`.
fn stake_id_ok(v: Option<&Value>) -> bool {
    str_of(v)
        .is_some_and(|s| ascii_run(s, 16, 32, |b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

fn stake_word_ok(v: Option<&Value>) -> bool {
    str_of(v).is_some_and(|s| (1..=HOLDEM_STAKE_MAX).contains(&js_len(s)))
}

fn seat_ok(s: &Value) -> bool {
    s.is_null()
        || (truthy(Some(s))
            && str_of(get(s, "id")).is_some()
            && str_of(get(s, "name")).is_some()
            && safe_nonneg(get(s, "stack")))
}

fn card_ok(c: &Value) -> bool {
    int_in(Some(c), 0.0, 51.0)
}

/// `holdemTable.js` `validHoldemIn`: a client's word to a Hold'em table, projected, or null.
pub fn valid_holdem_in(m: &Value) -> Value {
    if !is_obj(Some(m)) || !str_in(get(m, "op"), &HOLDEM_OPS) || !table_ok(m) {
        return Value::Null;
    }
    let op = str_of(get(m, "op")).unwrap_or_default();
    let table = get(m, "table").cloned().unwrap_or(Value::Null);
    match op {
        "sit" => {
            if !int_in(get(m, "chair"), 0.0, HOLDEM_SEATS_MAX - 1.0)
                || !int_in(get(m, "chairs"), HOLDEM_SEATS_MIN, HOLDEM_SEATS_MAX)
            {
                return Value::Null;
            }
            let chair = integer(get(m, "chair")).unwrap_or_default();
            let chairs = integer(get(m, "chairs")).unwrap_or_default();
            if chair >= chairs || !num_in(get(m, "bb"), &HOLDEM_BBS) {
                return Value::Null;
            }
            let stake = get(m, "stake");
            if stake.is_some() && !stake_word_ok(stake) {
                return Value::Null;
            }
            let mut out = json!({ "op": "sit", "table": table, "chair": get(m, "chair"), "chairs": get(m, "chairs"),
                "bb": get(m, "bb") });
            if let (Some(s), Some(o)) = (stake, out.as_object_mut()) {
                o.insert("stake".into(), s.clone());
            }
            out
        }
        "void" | "topup" => {
            if stake_word_ok(get(m, "stake")) {
                json!({ "op": op, "table": table, "stake": get(m, "stake") })
            } else {
                Value::Null
            }
        }
        "ack" => {
            if stake_id_ok(get(m, "j")) {
                json!({ "op": "ack", "table": table, "j": get(m, "j") })
            } else {
                Value::Null
            }
        }
        "act" => {
            let a = get(m, "action");
            if !is_obj(a) || !str_in(get_o(a, "type"), &ACTION_TYPES) {
                return Value::Null;
            }
            let ty = str_of(get_o(a, "type")).unwrap_or_default();
            if ty == "raise" {
                if !safe_nonneg(get_o(a, "to")) {
                    return Value::Null;
                }
                json!({ "op": "act", "table": table, "action": { "type": "raise", "to": get_o(a, "to") } })
            } else {
                json!({ "op": "act", "table": table, "action": { "type": ty } })
            }
        }
        _ => json!({ "op": op, "table": table }),
    }
}

/// `holdemTable.js` `validHoldemOut`: a relay's word from a Hold'em table, true or false.
pub fn valid_holdem_out(m: &Value) -> Value {
    Value::Bool(holdem_out(m))
}

fn holdem_out(m: &Value) -> bool {
    if !is_obj(Some(m)) || !table_ok(m) {
        return false;
    }
    if let Some(e) = str_of(get(m, "error")) {
        return js_len(e) <= 40;
    }
    if let Some(n) = get(m, "n") {
        if !safe_nonneg(Some(n)) {
            return false;
        }
    }
    if let Some(c) = get(m, "cashout") {
        return str_of(Some(c)).is_some_and(|s| js_len(s) <= HOLDEM_STAKE_MAX);
    }
    let hole = get(m, "hole");
    if truthy(hole) {
        return integer(get_o(hole, "handNo")).is_some()
            && arr(get_o(hole, "cards")).is_some_and(|c| c.len() == 2 && c.iter().all(card_ok));
    }
    let turn = get(m, "turn");
    if truthy(turn) {
        let legal = get_o(turn, "legal");
        return integer(get_o(turn, "handNo")).is_some()
            && truthy(legal)
            && is_obj(legal)
            && finite(get_o(turn, "clockAt")).is_some();
    }
    let Some(events) = arr(get(m, "events")) else {
        return false;
    };
    if events.len() > 32
        || !events
            .iter()
            .all(|e| truthy(Some(e)) && str_of(get(e, "t")).is_some())
    {
        return false;
    }
    if let Some(d) = get(m, "delta") {
        let Some(o) = d.as_object() else {
            return false;
        };
        if get(m, "state").is_some() || o.keys().any(|k| !STATE_KEYS.contains(&k.as_str())) {
            return false;
        }
        if let Some(c) = get(d, "chairs") {
            if !int_in(Some(c), HOLDEM_SEATS_MIN, HOLDEM_SEATS_MAX) {
                return false;
            }
        }
        if let Some(bb) = get(d, "bb") {
            if !num_in(Some(bb), &HOLDEM_BBS) {
                return false;
            }
        }
        return match get(d, "seats") {
            None => true,
            Some(s) => arr(Some(s))
                .is_some_and(|s| s.len() <= HOLDEM_SEATS_MAX as usize && s.iter().all(seat_ok)),
        };
    }
    let st = get(m, "state");
    if !is_obj(st) {
        return false;
    }
    let Some(t) = st else { return false };
    let Some(chairs) =
        integer(get(t, "chairs")).filter(|c| (HOLDEM_SEATS_MIN..=HOLDEM_SEATS_MAX).contains(c))
    else {
        return false;
    };
    arr(get(t, "seats")).is_some_and(|s| s.len() as f64 == chairs && s.iter().all(seat_ok))
        && num_in(get(t, "bb"), &HOLDEM_BBS)
        && hand_shape_ok(t, chairs)
}

/// `holdemTable.js` `handShapeOk`: the rest of a table's shape, each field checked only when it is there.
fn hand_shape_ok(t: &Value, chairs: f64) -> bool {
    let chair = |x: &Value| int_in(Some(x), 0.0, chairs - 1.0);
    if get(t, "handNo").is_some() && !safe_nonneg(get(t, "handNo")) {
        return false;
    }
    if let Some(b) = get(t, "button") {
        if !(is_num(Some(b), -1.0) || chair(b)) {
            return false;
        }
    }
    if get(t, "seed").is_some() && safe_int(get(t, "seed")).is_none() {
        return false;
    }
    if get(t, "clockAt").is_some() && finite(get(t, "clockAt")).is_none() {
        return false;
    }
    if get(t, "gold").is_some_and(|g| !g.is_boolean()) {
        return false;
    }
    let hand_seats = get(t, "handSeats");
    if hand_seats.is_some()
        && !arr(hand_seats).is_some_and(|h| h.len() as f64 <= chairs && h.iter().all(chair))
    {
        return false;
    }
    let h = match get(t, "hand") {
        None | Some(Value::Null) => return true,
        Some(h) => h,
    };
    is_obj(Some(h))
        && arr(get(h, "board")).is_some_and(|b| b.len() <= 5 && b.iter().all(card_ok))
        && match (arr(get(h, "seats")), arr(hand_seats)) {
            (Some(s), Some(hs)) => s.len() == hs.len() && s.iter().all(|x| is_obj(Some(x))),
            _ => false,
        }
}

// ── ILIAC HAND (src/net/iliac/iliacTable.js) ─────────────────────────────────────────────────────────────────────

const ILIAC_OPS: [&str; 6] = ["sit", "stand", "commit", "look", "vouch", "ack"];
const ILIAC_DECK_SIZE: usize = 30;
const ILIAC_TURNS: f64 = 6.0;
const ILIAC_HAND_MAX: usize = 7;
const ILIAC_HOLDINGS: usize = 3;
const ILIAC_ORDER_MAX: usize = 1024;
const ILIAC_RECEIPT_MAX: usize = 640;
const CARD_ID_MAX: usize = 32;
/// iliacCards.js: every card and holding `cardById` finds (ILIAC_CARDS then ILIAC_LOCATIONS).
const ILIAC_CARD_IDS: [&str; 124] = [
    "rat",
    "giant-bat",
    "giant-scorpion",
    "spriggan",
    "harpy",
    "nymph",
    "centaur",
    "dreugh",
    "lamia",
    "gargoyle",
    "werewolf",
    "wereboar",
    "dragonling",
    "giant",
    "grizzly-bear",
    "sabretooth-tiger",
    "spider",
    "slaughterfish",
    "skeletal-warrior",
    "zombie",
    "ghost",
    "wraith",
    "vampire",
    "ancient-vampire",
    "lich",
    "ancient-lich",
    "mummy",
    "imp",
    "daedra-seducer",
    "daedroth",
    "daedra-lord",
    "fire-atronach",
    "ice-atronach",
    "flesh-atronach",
    "iron-atronach",
    "frost-daedra",
    "fire-daedra",
    "orc",
    "orc-sergeant",
    "orc-shaman",
    "orc-warlord",
    "mages-guild-apprentice",
    "mages-guild-battlemage",
    "mages-guild-archmage",
    "fighters-guild-swordsman",
    "fighters-guild-champion",
    "thieves-guild-filcher",
    "thieves-guild-crook",
    "dark-brotherhood-assassin",
    "nightblade",
    "priest-of-arkay",
    "priest-of-stendarr",
    "priest-of-dibella",
    "priest-of-julianos",
    "priest-of-kynareth",
    "priest-of-mara",
    "priest-of-zenithar",
    "priest-of-akatosh",
    "knight-of-the-dragon",
    "knight-of-the-wheel",
    "host-of-the-horn",
    "knight-of-the-rose",
    "knight-of-the-flame",
    "king-gothryd",
    "archer",
    "ranger",
    "frostbite",
    "shock",
    "fireball",
    "heal",
    "recall",
    "turn-undead",
    "banish-daedra",
    "animate-dead",
    "mehrunes-razor",
    "wabbajack",
    "azuras-star",
    "oghma-infinium",
    "chrysamere",
    "sanguine-rose",
    "mehrunes-dagon",
    "molag-bal",
    "sanguine",
    "hircine",
    "nocturnal",
    "clavicus-vile",
    "namira",
    "boethiah",
    "azura",
    "malacath",
    "meridia",
    "valkynaz-ruhn",
    "sethrakul",
    "brass-remnant",
    "eg-grath",
    "eg-spellmaster",
    "eg-armsmaster",
    "eg-ilthys",
    "eg-cairnkeeper",
    "eg-twins",
    "eg-morvayn",
    "eg-dusk",
    "eg-stalker",
    "eg-seyth",
    "eg-colossus",
    "eg-wyrm",
    "eg-garoth",
    "warlock",
    "thaumaturge",
    "glenmoril-witch",
    "demonologist",
    "tales-and-tallows",
    "spectre-of-lysandus",
    "daggerfall",
    "sentinel",
    "wayrest",
    "shornhelm",
    "orsinium",
    "betony",
    "evermor",
    "castle-daggerfall",
    "privateers-hold",
    "mages-guild-hall",
    "vampire-crypt",
];

fn card_by_id(v: Option<&Value>) -> bool {
    str_in(v, &ILIAC_CARD_IDS)
}

fn card_id_ok(v: &Value) -> bool {
    str_of(Some(v)).is_some_and(|s| (1..=CARD_ID_MAX).contains(&js_len(s)))
}

fn order_ok(v: Option<&Value>) -> bool {
    str_of(v).is_some_and(|s| (1..=ILIAC_ORDER_MAX).contains(&js_len(s)))
}

fn plays_ok(v: Option<&Value>) -> bool {
    arr(v).is_some_and(|ps| {
        ps.len() <= ILIAC_HAND_MAX
            && ps.iter().all(|x| {
                is_obj(Some(x))
                    && int_in(get(x, "card"), 0.0, ILIAC_HAND_MAX as f64 - 1.0)
                    && int_in(get(x, "holding"), 0.0, ILIAC_HOLDINGS as f64 - 1.0)
            })
    })
}

/// `iliacTable.js` `validIliacIn`: a client's word to an Iliac table, projected, or null.
pub fn valid_iliac_in(m: &Value) -> Value {
    if !is_obj(Some(m)) || !str_in(get(m, "op"), &ILIAC_OPS) || !table_ok(m) {
        return Value::Null;
    }
    let op = str_of(get(m, "op")).unwrap_or_default();
    let table = get(m, "table").cloned().unwrap_or(Value::Null);
    match op {
        "sit" => {
            let Some(chairs) = integer(get(m, "chairs"))
                .filter(|c| (HOLDEM_SEATS_MIN..=HOLDEM_SEATS_MAX).contains(c))
            else {
                return Value::Null;
            };
            if !int_in(get(m, "chair"), 0.0, chairs - 1.0) {
                return Value::Null;
            }
            let Some(deck) = arr(get(m, "deck"))
                .filter(|d| d.len() == ILIAC_DECK_SIZE && d.iter().all(card_id_ok))
            else {
                return Value::Null;
            };
            let order = get(m, "order");
            if order.is_some() && !order_ok(order) {
                return Value::Null;
            }
            let mut out = json!({ "op": "sit", "table": table, "chair": get(m, "chair"), "chairs": get(m, "chairs"),
                "deck": deck });
            if let (Some(o), Some(map)) = (order, out.as_object_mut()) {
                map.insert("order".into(), o.clone());
            }
            out
        }
        "commit" => {
            if !safe_nonneg(get(m, "gameNo"))
                || !int_in(get(m, "turn"), 1.0, ILIAC_TURNS)
                || !plays_ok(get(m, "plays"))
            {
                return Value::Null;
            }
            let plays: Vec<Value> = arr(get(m, "plays"))
                .map(|ps| {
                    ps.iter()
                        .map(|x| json!({ "card": get(x, "card"), "holding": get(x, "holding") }))
                        .collect()
                })
                .unwrap_or_default();
            json!({ "op": "commit", "table": table, "gameNo": get(m, "gameNo"), "turn": get(m, "turn"),
                "plays": plays })
        }
        "stand" => game_no_word(m, op, table),
        "vouch" => {
            if order_ok(get(m, "order")) {
                json!({ "op": "vouch", "table": table, "order": get(m, "order") })
            } else {
                Value::Null
            }
        }
        "ack" => {
            if hex16_v(get(m, "j")) {
                json!({ "op": "ack", "table": table, "j": get(m, "j") })
            } else {
                Value::Null
            }
        }
        _ => json!({ "op": op, "table": table }),
    }
}

/// A word that may name the game its panel showed (`gameNo`), and is refused when it names one badly.
fn game_no_word(m: &Value, op: &str, table: Value) -> Value {
    let g = get(m, "gameNo");
    if g.is_some() && !safe_nonneg(g) {
        return Value::Null;
    }
    let mut out = json!({ "op": op, "table": table });
    if let (Some(g), Some(o)) = (g, out.as_object_mut()) {
        o.insert("gameNo".into(), g.clone());
    }
    out
}

fn view_card_ok(c: &Value) -> bool {
    let form = get(c, "form").filter(|f| !f.is_null());
    is_obj(Some(c))
        && safe_int(get(c, "uid")).is_some()
        && (get(c, "down") == Some(&Value::Bool(true))
            || (str_of(get(c, "id")).is_some() && card_by_id(form.or(get(c, "id")))))
}

/// `iliacTable.js` `viewOk`: what the client's panel and cloth read off a view.
fn view_ok(v: Option<&Value>) -> bool {
    if !is_obj(v) {
        return false;
    }
    let (Some(holdings), Some(players)) = (arr(get_o(v, "holdings")), arr(get_o(v, "players")))
    else {
        return false;
    };
    if holdings.len() != ILIAC_HOLDINGS || players.len() != 2 {
        return false;
    }
    if integer(get_o(v, "turn")).is_none() || !int_in(get_o(v, "viewer"), -1.0, 1.0) {
        return false;
    }
    let holding_ok = |hd: &Value| {
        truthy(Some(hd))
            && card_by_id(get(hd, "id"))
            && integer(get(hd, "room")).is_some()
            && arr(get(hd, "sides")).is_some_and(|s| {
                s.len() == 2
                    && s.iter().all(|s| {
                        arr(Some(s)).is_some_and(|s| s.len() <= 12 && s.iter().all(view_card_ok))
                    })
            })
            && arr(get(hd, "power"))
                .is_some_and(|p| p.len() == 2 && p.iter().all(|x| finite(Some(x)).is_some()))
    };
    let player_ok = |pl: &Value| {
        is_obj(Some(pl))
            && integer(get(pl, "handCount")).is_some()
            && integer(get(pl, "deckCount")).is_some()
            && integer(get(pl, "magicka")).is_some()
            && get(pl, "hand").is_none_or(|h| {
                arr(Some(h))
                    .is_some_and(|h| h.len() <= ILIAC_HAND_MAX && h.iter().all(view_card_ok))
            })
            && get(pl, "discard")
                .is_none_or(|d| arr(Some(d)).is_some_and(|d| d.len() <= 2 * ILIAC_DECK_SIZE))
    };
    holdings.iter().all(holding_ok) && players.iter().all(player_ok)
}

/// `seatOr`: a seat (0 or 1), or, when `none_null`, null for nobody.
fn seat_or(x: Option<&Value>, none_null: bool) -> bool {
    is_num(x, 0.0) || is_num(x, 1.0) || (none_null && x == Some(&Value::Null))
}

/// `iliacTable.js` `eventOk`: an event of the room's, checked for the fields the panel reads off its kind.
fn iliac_event_ok(e: &Value) -> bool {
    if !is_obj(Some(e)) {
        return false;
    }
    let Some(t) = str_of(get(e, "t")) else {
        return false;
    };
    match t {
        "sit" => {
            seat_or(get(e, "seat"), false)
                && integer(get(e, "chair")).is_some()
                && str_of(get(e, "name")).is_some()
        }
        "leave" => seat_or(get(e, "seat"), false) && name_or_none(get(e, "name")),
        "commit" | "gone" | "back" => seat_or(get(e, "seat"), false),
        "game" => {
            integer(get(e, "gameNo")).is_some()
                && arr(get(e, "holdings"))
                    .is_some_and(|h| h.len() == ILIAC_HOLDINGS && h.iter().all(card_id_ok))
        }
        "end" => seat_or(get(e, "winner"), true) && str_of(get(e, "how")).is_some(),
        "turn" => integer(get(e, "turn")).is_some(),
        _ => true,
    }
}

/// `e.name == null || typeof e.name === 'string'`.
fn name_or_none(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null | Value::String(_)))
}

/// `iliacTable.js` `validIliacOut`: a relay's word from an Iliac table, true or false.
pub fn valid_iliac_out(m: &Value) -> Value {
    Value::Bool(iliac_out(m))
}

fn iliac_out(m: &Value) -> bool {
    if !is_obj(Some(m)) || !table_ok(m) {
        return false;
    }
    if let Some(e) = str_of(get(m, "error")) {
        return js_len(e) <= 40;
    }
    if let Some(r) = get(m, "receipt") {
        return str_of(Some(r)).is_some_and(|s| js_len(s) <= ILIAC_RECEIPT_MAX);
    }
    let mine = get(m, "mine");
    if truthy(mine) {
        let seat = get_o(mine, "seat");
        let view = get_o(mine, "view");
        return integer(get_o(mine, "gameNo")).is_some()
            && seat_or(seat, false)
            && finite(get_o(mine, "clockAt")).is_some()
            && view_ok(view)
            && get_o(view, "viewer").and_then(Value::as_f64) == seat.and_then(Value::as_f64);
    }
    let Some(events) = arr(get(m, "events")) else {
        return false;
    };
    if events.len() > 96 || !events.iter().all(iliac_event_ok) {
        return false;
    }
    let Some(s) = get(m, "state") else {
        return !events.is_empty() && events.iter().all(|e| is_str(get(e, "t"), "commit"));
    };
    if !is_obj(Some(s)) {
        return false;
    }
    let Some(chairs) =
        integer(get(s, "chairs")).filter(|c| (HOLDEM_SEATS_MIN..=HOLDEM_SEATS_MAX).contains(c))
    else {
        return false;
    };
    let seat_ok = |x: &Value| {
        x.is_null()
            || (truthy(Some(x))
                && str_of(get(x, "id")).is_some()
                && str_of(get(x, "name")).is_some()
                && int_in(get(x, "chair"), 0.0, chairs - 1.0))
    };
    if !arr(get(s, "seats")).is_some_and(|x| x.len() == 2 && x.iter().all(seat_ok)) {
        return false;
    }
    if integer(get(s, "gameNo")).is_none() || finite(get(s, "clockAt")).is_none() {
        return false;
    }
    if let Some(last) = get(s, "last").filter(|l| !l.is_null()) {
        let view = get(last, "view");
        let ok = is_obj(Some(last))
            && seat_or(get(last, "winner"), true)
            && str_of(get(last, "how")).is_some()
            && (view.is_none() || (view_ok(view) && is_num(get_o(view, "viewer"), -1.0)));
        if !ok {
            return false;
        }
    }
    let game = get(s, "game");
    game == Some(&Value::Null) || (view_ok(game) && is_num(get_o(game, "viewer"), -1.0))
}

// ── KING'S GAMBIT (src/net/gambit/gambitTable.js) ────────────────────────────────────────────────────────────────

const GAMBIT_OPS: [&str; 8] = [
    "sit", "stand", "ready", "unready", "act", "forfeit", "look", "ack",
];
const GAMBIT_CROWN_COUNT: f64 = 4.0;
const WORD_MAX: usize = 40;
const GAMBIT_RECEIPT_MAX: usize = 640;
/// kingsGambit.js: the board, its tiles and the law's numbers.
const KG_COLS: f64 = 15.0;
const KG_ROWS: f64 = 13.0;
const KG_TILE_FLOOR: f64 = 0.0;
const KG_TILES: [f64; 4] = [0.0, 1.0, 2.0, 3.0];
const KG_COMMANDS: [&str; 4] = ["move", "attack", "potion", "end"];
const KG_HAZARD_KINDS: [&str; 3] = ["fire", "spikes", "poison"];
const LAYOUT_KEYS: [&str; 5] = [
    "pillared-hall",
    "guard-rooms",
    "ruined-keep",
    "moat-and-bridges",
    "open-field",
];
const KG_MAX_UNITS: usize = 12;
const KG_MAX_HAZARDS: usize = 14;
const KG_ACTIONS_PER_TURN: f64 = 2.0;
const KG_POTIONS_MAX: f64 = 9.0;
const KG_KING_CLASSES: [f64; 2] = [145.0, 143.0];
const GAMBIT_PIECES_MAX: usize = 2 * (KG_MAX_UNITS + 1);
/// kingsGambit.js `rosterUnit`: the mobile types a recruitable unit is (the roster's ids).
const KG_ROSTER_IDS: [f64; 46] = [
    0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
    17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
    33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 40.0, 41.0, 42.0, 128.0, 131.0, 141.0, 142.0,
];
/// gambitStakes.js `GAMBIT_ONLINE_STAKES`.
const GAMBIT_ONLINE_STAKES: [f64; 5] = [10.0, 50.0, 200.0, 1000.0, 5000.0];

fn crown_ok(v: Option<&Value>) -> bool {
    int_in(v, 0.0, GAMBIT_CROWN_COUNT - 1.0)
}

/// `gambitTable.js` `cmdOk`: a command as the law reads it, its numbers in range, or None.
fn cmd_ok(c: Option<&Value>) -> Option<Value> {
    if !is_obj(c) || !str_in(get_o(c, "type"), &KG_COMMANDS) {
        return None;
    }
    let ty = str_of(get_o(c, "type"))?;
    if ty == "end" {
        return Some(json!({ "type": "end" }));
    }
    let piece = get_o(c, "piece");
    if !int_in(piece, 0.0, 10_000.0) {
        return None;
    }
    match ty {
        "move" => (int_in(get_o(c, "col"), 0.0, KG_COLS - 1.0) && int_in(get_o(c, "row"), 0.0, KG_ROWS - 1.0))
            .then(|| json!({ "type": "move", "piece": piece, "col": get_o(c, "col"), "row": get_o(c, "row") })),
        "attack" => int_in(get_o(c, "target"), 0.0, 10_000.0)
            .then(|| json!({ "type": "attack", "piece": piece, "target": get_o(c, "target") })),
        _ => Some(json!({ "type": "potion", "piece": piece })),
    }
}

/// `gambitTable.js` `validGambitIn`: a client's word to a King's Gambit table, projected, or null.
pub fn valid_gambit_in(m: &Value) -> Value {
    if !is_obj(Some(m)) || !str_in(get(m, "op"), &GAMBIT_OPS) || !table_ok(m) {
        return Value::Null;
    }
    let op = str_of(get(m, "op")).unwrap_or_default();
    let table = get(m, "table").cloned().unwrap_or(Value::Null);
    match op {
        "sit" => {
            let Some(chairs) = integer(get(m, "chairs"))
                .filter(|c| (HOLDEM_SEATS_MIN..=HOLDEM_SEATS_MAX).contains(c))
            else {
                return Value::Null;
            };
            if !int_in(get(m, "chair"), 0.0, chairs - 1.0) || !crown_ok(get(m, "crown")) {
                return Value::Null;
            }
            json!({ "op": "sit", "table": table, "chair": get(m, "chair"), "chairs": get(m, "chairs"),
                "crown": get(m, "crown") })
        }
        "ready" => {
            let Some(army) = arr(get(m, "army")).filter(|a| {
                a.len() <= KG_MAX_UNITS && a.iter().all(|x| int_in(Some(x), 0.0, 10_000.0))
            }) else {
                return Value::Null;
            };
            let crown = get(m, "crown");
            if crown.is_some() && !crown_ok(crown) {
                return Value::Null;
            }
            let stake = get(m, "stake");
            if stake.is_some() && !stake_word_ok(stake) {
                return Value::Null;
            }
            let mut out = json!({ "op": "ready", "table": table, "army": army });
            if let Some(o) = out.as_object_mut() {
                if let Some(c) = crown {
                    o.insert("crown".into(), c.clone());
                }
                if let Some(s) = stake {
                    o.insert("stake".into(), s.clone());
                }
            }
            out
        }
        "ack" => {
            if hex16_v(get(m, "j")) {
                json!({ "op": "ack", "table": table, "j": get(m, "j") })
            } else {
                Value::Null
            }
        }
        "act" => match cmd_ok(get(m, "cmd")) {
            Some(cmd) if safe_nonneg(get(m, "gameNo")) => {
                json!({ "op": "act", "table": table, "gameNo": get(m, "gameNo"), "cmd": cmd })
            }
            _ => Value::Null,
        },
        "forfeit" | "stand" => game_no_word(m, op, table),
        _ => json!({ "op": op, "table": table }),
    }
}

/// `gambitTable.js` `eventOk`: an event of the room's, checked for the fields the panel reads off its kind.
fn gambit_event_ok(e: &Value) -> bool {
    if !is_obj(Some(e)) {
        return false;
    }
    let Some(t) = str_of(get(e, "t")) else {
        return false;
    };
    let side = || seat_or(get(e, "side"), false);
    let int = |k: &str| integer(get(e, k)).is_some();
    match t {
        "sit" => {
            seat_or(get(e, "seat"), false)
                && int("chair")
                && str_of(get(e, "name")).is_some()
                && crown_ok(get(e, "crown"))
        }
        "leave" => seat_or(get(e, "seat"), false) && name_or_none(get(e, "name")),
        "ready" | "unready" | "timeout" | "forfeit" => seat_or(get(e, "seat"), false),
        "game" => {
            safe_nonneg(get(e, "gameNo"))
                && str_in(get(e, "layout"), &LAYOUT_KEYS)
                && arr(get(e, "crowns"))
                    .is_some_and(|c| c.len() == 2 && c.iter().all(|c| crown_ok(Some(c))))
        }
        "result" => {
            seat_or(get(e, "winner"), true)
                && str_of(get(e, "how")).is_some_and(|h| js_len(h) <= WORD_MAX)
        }
        "end" => side(),
        "move" => {
            side() && int("piece") && arr(get(e, "from")).is_some() && arr(get(e, "to")).is_some()
        }
        "attack" => side() && int("piece") && int("target") && int("damage"),
        "potion" => side() && int("piece") && int("healed"),
        "hazard" => {
            side() && int("piece") && str_in(get(e, "kind"), &KG_HAZARD_KINDS) && int("damage")
        }
        _ => true,
    }
}

/// `gambitTable.js` `validGambitState`: whether a game state is one the law could have minted.
fn valid_gambit_state(st: Option<&Value>) -> bool {
    let Some(st) = st.filter(|s| is_obj(Some(s))) else {
        return false;
    };
    if !str_in(get(st, "layout"), &LAYOUT_KEYS) {
        return false;
    }
    let Some(tiles) = arr(get(st, "tiles")).filter(|t| {
        t.len() == (KG_COLS * KG_ROWS) as usize && t.iter().all(|x| num_in(Some(x), &KG_TILES))
    }) else {
        return false;
    };
    let hazard_ok = |h: &Value| {
        is_obj(Some(h))
            && int_in(get(h, "col"), 0.0, KG_COLS - 1.0)
            && int_in(get(h, "row"), 0.0, KG_ROWS - 1.0)
            && str_in(get(h, "kind"), &KG_HAZARD_KINDS)
            && get(h, "active").is_some_and(Value::is_boolean)
    };
    if !arr(get(st, "hazards"))
        .is_some_and(|h| h.len() <= KG_MAX_HAZARDS && h.iter().all(hazard_ok))
    {
        return false;
    }
    let Some(pieces) = arr(get(st, "pieces")).filter(|p| p.len() <= GAMBIT_PIECES_MAX) else {
        return false;
    };
    let (mut ids, mut cells) = (Vec::new(), Vec::new());
    for p in pieces {
        let id = get(p, "id");
        if !is_obj(Some(p)) || !int_in(id, 0.0, 10_000.0) {
            return false;
        }
        let id = integer(id).unwrap_or_default() as i64;
        if ids.contains(&id) || !seat_or(get(p, "side"), false) {
            return false;
        }
        let (Some(Value::Bool(king)), Some(Value::Bool(_))) = (get(p, "king"), get(p, "ranged"))
        else {
            return false;
        };
        let unit_ok = if *king {
            num_in(get(p, "unit"), &KG_KING_CLASSES)
        } else {
            num_in(get(p, "unit"), &KG_ROSTER_IDS)
        };
        if !unit_ok
            || !int_in(get(p, "col"), 0.0, KG_COLS - 1.0)
            || !int_in(get(p, "row"), 0.0, KG_ROWS - 1.0)
        {
            return false;
        }
        let cell = (integer(get(p, "row")).unwrap_or_default() * KG_COLS
            + integer(get(p, "col")).unwrap_or_default()) as usize;
        if !tiles
            .get(cell)
            .is_some_and(|t| is_num(Some(t), KG_TILE_FLOOR))
            || cells.contains(&cell)
        {
            return false;
        }
        let max_hp = integer(get(p, "maxHp"));
        if !int_in(get(p, "level"), 1.0, 100.0)
            || !int_in(get(p, "maxHp"), 1.0, 10_000.0)
            || !int_in(get(p, "hp"), 1.0, max_hp.unwrap_or_default())
            || !int_in(get(p, "atk"), 0.0, 10_000.0)
        {
            return false;
        }
        ids.push(id);
        cells.push(cell);
    }
    if !seat_or(get(st, "turn"), false)
        || !int_in(get(st, "actions"), 0.0, KG_ACTIONS_PER_TURN)
        || !int_in(get(st, "round"), 1.0, 1_000_000.0)
        || !get(st, "ending").is_some_and(Value::is_boolean)
    {
        return false;
    }
    if !arr(get(st, "potions"))
        .is_some_and(|p| p.len() == 2 && p.iter().all(|n| int_in(Some(n), 0.0, KG_POTIONS_MAX)))
    {
        return false;
    }
    let over = get(st, "over");
    over == Some(&Value::Null)
        || (is_obj(over)
            && seat_or(get_o(over, "winner"), false)
            && seat_or(get_o(over, "fallen"), false))
}

/// `gambitTable.js` `validGambitOut`: a relay's word from a King's Gambit table, true or false.
pub fn valid_gambit_out(m: &Value) -> Value {
    Value::Bool(gambit_out(m))
}

fn gambit_out(m: &Value) -> bool {
    if !is_obj(Some(m)) || !table_ok(m) {
        return false;
    }
    if let Some(e) = str_of(get(m, "error")) {
        return js_len(e) <= WORD_MAX;
    }
    if let Some(r) = get(m, "receipt") {
        return str_of(Some(r)).is_some_and(|s| js_len(s) <= GAMBIT_RECEIPT_MAX);
    }
    if !arr(get(m, "events")).is_some_and(|e| e.len() <= 64 && e.iter().all(gambit_event_ok)) {
        return false;
    }
    let Some(s) = get(m, "state").filter(|s| is_obj(Some(s))) else {
        return false;
    };
    let Some(chairs) =
        integer(get(s, "chairs")).filter(|c| (HOLDEM_SEATS_MIN..=HOLDEM_SEATS_MAX).contains(c))
    else {
        return false;
    };
    let seat_ok = |x: &Value| {
        x.is_null()
            || (truthy(Some(x))
                && str_of(get(x, "id")).is_some()
                && str_of(get(x, "name")).is_some()
                && int_in(get(x, "chair"), 0.0, chairs - 1.0)
                && crown_ok(get(x, "crown"))
                && get(x, "stake").is_none_or(|st| num_in(Some(st), &GAMBIT_ONLINE_STAKES)))
    };
    let Some(seats) = arr(get(s, "seats")).filter(|x| x.len() == 2 && x.iter().all(seat_ok)) else {
        return false;
    };
    if get(s, "pot").is_some_and(|p| !safe_int(Some(p)).is_some_and(|p| p > 0)) {
        return false;
    }
    if !safe_nonneg(get(s, "gameNo"))
        || finite(get(s, "clockAt")).is_none()
        || get(s, "endAt").is_some_and(|e| finite(Some(e)).is_none())
    {
        return false;
    }
    if let Some(last) = get(s, "last").filter(|l| !l.is_null()) {
        let game = get(last, "game");
        let ok = is_obj(Some(last))
            && seat_or(get(last, "winner"), true)
            && str_of(get(last, "how")).is_some()
            && (matches!(game, None | Some(Value::Null)) || valid_gambit_state(game));
        if !ok {
            return false;
        }
    }
    let game = get(s, "game");
    game == Some(&Value::Null)
        || (valid_gambit_state(game) && seats.iter().all(|x| truthy(Some(x))))
}

// ── THE ARENA (src/net/arena/arenaLaw.js) ────────────────────────────────────────────────────────────────────────

const ARENA_IN_KINDS: [&str; 11] = [
    "q", "x", "y", "n", "ls", "in", "hit", "yd", "ch", "out", "ps",
];
const ARENA_OUT_KINDS: [&str; 16] = [
    "qd", "qx", "of", "go", "live", "st", "ev", "hp", "mv", "atk", "blow", "rc", "cr", "no", "sp",
    "pss",
];
const ARENA_PS_ACTS: [&str; 8] = [
    "open", "join", "pick", "go", "void", "kick", "close", "lock",
];
const ARENA_BANNERS: [&str; 2] = ["red", "blue"];
const ARENA_ST_PHASES: [&str; 10] = [
    "wait", "call", "walk", "count", "fight", "end", "verdict", "heal", "done", "void",
];
const ARENA_HOW: [&str; 5] = ["yield", "fall", "ringout", "judges", "forfeit"];
const ARENA_KINDS: [&str; 3] = ["pvp", "pve", "ex"];
const ARENA_BLOW_SHAPES: [&str; 3] = ["lunge", "sweep", "slam"];
const EV_KINDS: [&str; 21] = [
    "call",
    "crier",
    "walk",
    "count",
    "fight",
    "hit",
    "crit",
    "miss",
    "knockdown",
    "comeback",
    "stall",
    "flee",
    "yield",
    "fall",
    "ringout",
    "timeout",
    "end",
    "verdict",
    "heal",
    "done",
    "cheer",
];
const ARENA_TIERS: f64 = 10.0;
const ARENA_TIER_BOUTS: f64 = 3.0;
const ARENA_ELO_MAX: f64 = 4000.0;
const MATCH_QUEUE_MAX: f64 = 256.0;
const MATCH_BAND_MAX: f64 = ARENA_ELO_MAX;
const ARENA_LIVE_MAX: usize = 24;
const ARENA_HOUR_MAX: f64 = 999_999_999.0;
const ARENA_SPECTATORS_MAX: f64 = 60.0;
const ARENA_PRIVATE_MEMBERS_MAX: usize = 62;
const ARENA_PRIVATE_HIST_MAX: usize = 20;

/// arenaLaw.js `int`: the value when it is an integer in `lo..=hi`.
fn a_int(v: Option<&Value>, lo: f64, hi: f64) -> Option<&Value> {
    v.filter(|_| int_in(v, lo, hi))
}

/// arenaLaw.js `num`: the value when it is a finite number no bigger than `lim` either way.
fn a_num(v: Option<&Value>, lim: f64) -> Option<&Value> {
    v.filter(|_| finite(v).is_some_and(|f| f.abs() <= lim))
}

/// `bannerClaim`: 'red' or 'blue', or nothing.
fn banner_claim(v: Option<&Value>) -> Option<&Value> {
    v.filter(|_| str_in(v, &ARENA_BANNERS))
}

/// `FID_RE`: `/^(p0|p1|a[0-3])$/`.
fn fid(v: Option<&Value>) -> bool {
    str_in(v, &["p0", "p1", "a0", "a1", "a2", "a3"])
}

/// `/^a[0-3]$/`: one of the relay's own fighters.
fn ai_fid(v: Option<&Value>) -> bool {
    str_in(v, &["a0", "a1", "a2", "a3"])
}

/// `ARENA_MEMBER_ID_RE`: `/^m[1-9]\d{0,2}$/`.
fn member_id(v: Option<&Value>) -> bool {
    str_of(v).is_some_and(|s| {
        let b = s.as_bytes();
        (2..=4).contains(&b.len())
            && b[0] == b'm'
            && (b'1'..=b'9').contains(&b[1])
            && b[2..].iter().all(u8::is_ascii_digit)
    })
}

/// A member id or '' for none.
fn mid(v: Option<&Value>) -> bool {
    is_str(v, "") || member_id(v)
}

/// `/^[a-z]{1,24}$/`: a title's key.
fn title_word(s: &str) -> bool {
    ascii_run(s, 1, 24, |b| b.is_ascii_lowercase())
}

/// `nameOk`: a name of 1..40 units with no control characters.
fn name_ok(v: Option<&Value>) -> bool {
    str_of(v).is_some_and(|s| {
        (1..=40).contains(&js_len(s)) && !s.chars().any(|c| c < '\u{20}' || c == '\u{7f}')
    })
}

/// `arenaLaw.js` `validArenaIn`: a client's arena word, projected, or null.
pub fn valid_arena_in(m: &Value) -> Value {
    if !is_obj(Some(m)) || !str_in(get(m, "k"), &ARENA_IN_KINDS) {
        return Value::Null;
    }
    let k = str_of(get(m, "k")).unwrap_or_default();
    arena_in(m, k).unwrap_or(Value::Null)
}

/// Sets `o[key]` to `v` when there is one.
fn put(o: &mut Map<String, Value>, key: &str, v: Option<&Value>) {
    if let Some(v) = v {
        o.insert(key.into(), v.clone());
    }
}

fn arena_in(m: &Value, k: &str) -> Option<Value> {
    let f = |key: &str| get(m, key);
    let mut out = Map::new();
    out.insert("k".into(), json!(k));
    match k {
        "q" => {
            put(&mut out, "lv", a_int(f("lv"), 1.0, 999.0));
            put(&mut out, "b", banner_claim(f("b")));
            if is_num(f("u"), 1.0) {
                out.insert("u".into(), json!(1));
            }
        }
        "x" | "ls" | "yd" | "out" => {}
        "y" | "n" => {
            if !hex16_v(f("o")) {
                return None;
            }
            put(&mut out, "o", f("o"));
        }
        "in" => {
            if !is_str(f("r"), "f") && !is_str(f("r"), "s") {
                return None;
            }
            put(&mut out, "r", f("r"));
            if f("tier").is_some() || f("bout").is_some() {
                a_int(f("tier"), 0.0, ARENA_TIERS - 1.0)?;
                a_int(f("bout"), 0.0, ARENA_TIER_BOUTS)?;
                put(&mut out, "tier", f("tier"));
                put(&mut out, "bout", f("bout"));
            }
            if f("lv").is_some() {
                put(&mut out, "lv", Some(a_int(f("lv"), 1.0, 999.0)?));
            }
            if f("mh").is_some() {
                put(&mut out, "mh", Some(a_int(f("mh"), 1.0, 99_999.0)?));
            }
            put(&mut out, "b", banner_claim(f("b")));
            if let Some(z) = f("z") {
                if !hex16_v(Some(z)) {
                    return None;
                }
                put(&mut out, "z", Some(z));
            }
        }
        "hit" => {
            if !fid(f("i")) {
                return None;
            }
            let d = a_num(f("d"), 10_000.0)?;
            let r = a_int(f("r"), 0.0, 2.0)?;
            if d.as_f64().is_some_and(|d| d < 0.0) {
                return None;
            }
            put(&mut out, "i", f("i"));
            put(&mut out, "d", Some(d));
            put(&mut out, "r", Some(r));
            for (key, lo, hi) in [
                ("w", -1.0, 9999.0),
                ("m", 0.0, 15.0),
                ("q", 0.0, 2_147_483_647.0),
            ] {
                if f(key).is_some() {
                    put(&mut out, key, Some(a_int(f(key), lo, hi)?));
                }
            }
        }
        "ch" => {
            if !is_num(f("c"), 1.0) && !is_num(f("c"), -1.0) {
                return None;
            }
            put(&mut out, "c", f("c"));
        }
        "ps" => {
            if !str_in(f("a"), &ARENA_PS_ACTS) {
                return None;
            }
            let a = str_of(f("a")).unwrap_or_default();
            put(&mut out, "a", f("a"));
            match a {
                "open" | "join" => put(&mut out, "bn", banner_claim(f("bn"))),
                "pick" => {
                    if f("r").is_none() && f("b").is_none() {
                        return None;
                    }
                    for key in ["r", "b"] {
                        if let Some(v) = f(key) {
                            if !mid(Some(v)) {
                                return None;
                            }
                            put(&mut out, key, Some(v));
                        }
                    }
                }
                "kick" => {
                    if !member_id(f("m")) {
                        return None;
                    }
                    put(&mut out, "m", f("m"));
                }
                "lock" => {
                    if !is_num(f("l"), 0.0) && !is_num(f("l"), 1.0) {
                        return None;
                    }
                    put(&mut out, "l", f("l"));
                }
                _ => {}
            }
        }
        _ => return None,
    }
    Some(Value::Object(out))
}

/// `billOk`: a fighter as the hall bills one (name, rating, title, banner, level), projected.
fn bill_ok(v: Option<&Value>) -> Option<Value> {
    if !is_obj(v) || !name_ok(get_o(v, "n")) {
        return None;
    }
    let g = |k: &str| get_o(v, k);
    let mut out = Map::new();
    out.insert("n".into(), g("n").cloned().unwrap_or_default());
    if let Some(r) = g("r") {
        out.insert("r".into(), a_int(Some(r), 0.0, ARENA_ELO_MAX)?.clone());
    }
    if let Some(t) = g("t").filter(|t| !t.is_null()) {
        if !str_of(Some(t)).is_some_and(title_word) {
            return None;
        }
        out.insert("t".into(), t.clone());
    }
    if let Some(b) = g("b").filter(|b| !b.is_null()) {
        if !str_in(Some(b), &ARENA_BANNERS) {
            return None;
        }
        out.insert("b".into(), b.clone());
    }
    if let Some(lv) = g("m") {
        out.insert("m".into(), a_int(Some(lv), 0.0, 999.0)?.clone());
    }
    Some(Value::Object(out))
}

/// `stFighterOk`: a bout's fighter in a state word, an eleven-field array, copied.
fn st_fighter_ok(f: &Value) -> Option<Value> {
    let a = f.as_array().filter(|a| a.len() == 11)?;
    let at = |i: usize| a.get(i);
    let ok = fid(at(0))
        && name_ok(at(1))
        && int_in(at(2), 0.0, 3.0)
        && int_in(at(3), 0.0, 99_999.0)
        && int_in(at(4), 1.0, 99_999.0)
        && (is_str(at(5), "") || str_in(at(5), &ARENA_HOW))
        && (is_num(at(6), 0.0) || is_num(at(6), 1.0))
        && int_in(at(7), -1.0, 999.0)
        && int_in(at(8), 0.0, 100.0)
        && str_of(at(9)).is_some_and(|s| js_len(s) <= 40)
        && str_of(at(10)).is_some_and(|s| js_len(s) <= 40);
    ok.then(|| Value::Array(a.clone()))
}

/// `evOk`: one law event as the relay says it, projected to the fields each carries.
fn ev_ok(e: &Value) -> Option<Value> {
    if !is_obj(Some(e)) || !str_in(get(e, "k"), &EV_KINDS) {
        return None;
    }
    let at = a_num(get(e, "at"), 1e15)?;
    let mut out = Map::new();
    out.insert("k".into(), get(e, "k").cloned().unwrap_or_default());
    out.insert("at".into(), at.clone());
    for key in ["a", "b"] {
        if let Some(v) = get(e, key) {
            if !fid(Some(v)) {
                return None;
            }
            out.insert(key.into(), v.clone());
        }
    }
    if let Some(v) = get(e, "dmg") {
        out.insert("dmg".into(), a_int(Some(v), 0.0, 99_999.0)?.clone());
    }
    if let Some(v) = get(e, "n") {
        out.insert("n".into(), a_int(Some(v), -1.0, 3.0)?.clone());
    }
    if let Some(v) = get(e, "side") {
        if !v.is_null() && !int_in(Some(v), 0.0, 3.0) {
            return None;
        }
        out.insert("side".into(), v.clone());
    }
    if let Some(v) = get(e, "how") {
        if !str_of(Some(v)).is_some_and(|s| js_len(s) <= 12) {
            return None;
        }
        out.insert("how".into(), v.clone());
    }
    Some(Value::Object(out))
}

/// `ARENA_PRIVATE_CODE_RE`: `/^[ABCDEFGHJKMNPQRSTUVWXYZ2-9]{6}$/`.
fn private_code(v: Option<&Value>) -> bool {
    str_of(v)
        .is_some_and(|s| ascii_run(s, 6, 6, |b| b"ABCDEFGHJKMNPQRSTUVWXYZ23456789".contains(&b)))
}

/// `wire.js` `readArenaOut` (arenaLaw.js `validArenaOut`): a relay's arena word, projected, or null.
pub fn read_arena_out(m: &Value) -> Value {
    if !is_obj(Some(m)) || !str_in(get(m, "k"), &ARENA_OUT_KINDS) {
        return Value::Null;
    }
    let k = str_of(get(m, "k")).unwrap_or_default();
    arena_out(m, k).unwrap_or(Value::Null)
}

fn arena_out(m: &Value, k: &str) -> Option<Value> {
    let f = |key: &str| get(m, key);
    let c = |key: &str| f(key).cloned().unwrap_or(Value::Null);
    match k {
        "qd" => {
            a_int(f("n"), 0.0, MATCH_QUEUE_MAX)?;
            a_int(f("band"), 0.0, MATCH_BAND_MAX)?;
            Some(json!({ "k": "qd", "n": c("n"), "band": c("band") }))
        }
        "qx" | "no" => str_of(f("m"))
            .is_some_and(|s| js_len(s) <= 80)
            .then(|| json!({ "k": k, "m": c("m") })),
        "of" | "go" => {
            if !hex16_v(f("o")) {
                return None;
            }
            let vs = bill_ok(f("vs"))?;
            let mut out = if k == "of" {
                a_num(f("until"), 1e15)?;
                json!({ "k": "of", "o": c("o"), "vs": vs, "until": c("until") })
            } else {
                a_int(f("side"), 0.0, 1.0)?;
                json!({ "k": "go", "o": c("o"), "side": c("side"), "vs": vs })
            };
            if is_num(f("u"), 1.0) {
                out.as_object_mut()?.insert("u".into(), json!(1));
            }
            Some(out)
        }
        "live" => {
            let list = arr(f("l")).filter(|l| l.len() <= ARENA_LIVE_MAX)?;
            let mut l = Vec::new();
            for b in list {
                if !truthy(Some(b))
                    || !hex16_v(get(b, "o"))
                    || !str_in(get(b, "kind"), &ARENA_KINDS)
                {
                    return None;
                }
                let ex = is_str(get(b, "kind"), "ex");
                if ex && a_int(get(b, "h"), 0.0, ARENA_HOUR_MAX).is_none() {
                    return None;
                }
                let ex_bill =
                    |v: Option<&Value>| banner_claim(get_o(v, "b")).map(|bn| json!({ "b": bn }));
                let a = if ex {
                    ex_bill(get(b, "a"))
                } else {
                    bill_ok(get(b, "a"))
                };
                let bb = truthy(get(b, "b"));
                let z = if ex {
                    ex_bill(get(b, "b"))
                } else if bb {
                    bill_ok(get(b, "b"))
                } else {
                    None
                };
                if (!ex && a.is_none())
                    || (!ex && bb && z.is_none())
                    || a_int(get(b, "sp"), 0.0, ARENA_SPECTATORS_MAX).is_none()
                    || a_num(get(b, "at"), 1e15).is_none()
                {
                    return None;
                }
                let tier = get(b, "tier");
                if tier.is_some() && a_int(tier, 0.0, ARENA_TIERS - 1.0).is_none() {
                    return None;
                }
                let mut o = Map::new();
                o.insert("o".into(), get(b, "o").cloned().unwrap_or_default());
                o.insert("kind".into(), get(b, "kind").cloned().unwrap_or_default());
                if ex {
                    o.insert("h".into(), get(b, "h").cloned().unwrap_or_default());
                }
                if let Some(a) = a {
                    o.insert("a".into(), a);
                }
                if let Some(z) = z {
                    o.insert("b".into(), z);
                }
                if let Some(t) = tier {
                    o.insert("tier".into(), t.clone());
                }
                if is_num(get(b, "u"), 1.0) {
                    o.insert("u".into(), json!(1));
                }
                o.insert("sp".into(), get(b, "sp").cloned().unwrap_or_default());
                o.insert("at".into(), get(b, "at").cloned().unwrap_or_default());
                l.push(Value::Object(o));
            }
            Some(json!({ "k": "live", "l": l }))
        }
        "st" => {
            if !hex16_v(f("o")) || !str_in(f("kind"), &ARENA_KINDS) {
                return None;
            }
            let ex = is_str(f("kind"), "ex");
            if ex && a_int(f("h"), 0.0, ARENA_HOUR_MAX).is_none() {
                return None;
            }
            if !str_in(f("ph"), &ARENA_ST_PHASES)
                || a_num(f("pa"), 1e15).is_none()
                || a_num(f("lim"), 1e9).is_none()
            {
                return None;
            }
            let fs = arr(f("f")).filter(|x| x.len() <= 4)?;
            let fighters = fs.iter().map(st_fighter_ok).collect::<Option<Vec<_>>>()?;
            if !is_str(f("me"), "") && !fid(f("me")) {
                return None;
            }
            let mut out = Map::new();
            out.insert("k".into(), json!("st"));
            for key in ["o", "kind", "ph", "pa"] {
                out.insert(key.into(), c(key));
            }
            out.insert(
                "fa".into(),
                a_num(f("fa"), 1e15).cloned().unwrap_or(Value::Null),
            );
            out.insert("lim".into(), c("lim"));
            out.insert("f".into(), Value::Array(fighters));
            out.insert("me".into(), c("me"));
            out.insert(
                "sp".into(),
                a_int(f("sp"), 0.0, ARENA_SPECTATORS_MAX)
                    .cloned()
                    .unwrap_or(json!(0)),
            );
            if ex {
                out.insert("h".into(), c("h"));
            }
            if is_str(f("kind"), "pvp") && is_num(f("u"), 1.0) {
                out.insert("u".into(), json!(1));
            }
            if f("tier").is_some() {
                a_int(f("tier"), 0.0, ARENA_TIERS - 1.0)?;
                a_int(f("bout"), 0.0, ARENA_TIER_BOUTS)?;
                out.insert("tier".into(), c("tier"));
                out.insert("bout".into(), c("bout"));
            }
            if let Some(r) = f("res").filter(|r| !r.is_null()) {
                let side = get(r, "side");
                let side_ok = side == Some(&Value::Null) || int_in(side, 0.0, 3.0);
                if !is_obj(Some(r))
                    || !side_ok
                    || !str_of(get(r, "how")).is_some_and(|s| js_len(s) <= 12)
                {
                    return None;
                }
                out.insert("res".into(), json!({ "side": side, "how": get(r, "how") }));
            }
            Some(Value::Object(out))
        }
        "ev" => {
            let e = arr(f("e")).filter(|e| e.len() <= 64)?;
            let e = e.iter().map(ev_ok).collect::<Option<Vec<_>>>()?;
            Some(json!({ "k": "ev", "e": e }))
        }
        "hp" => {
            let list = arr(f("h")).filter(|h| h.len() <= 4)?;
            let mut h = Vec::new();
            for t in list {
                let t = t.as_array().filter(|t| t.len() == 3)?;
                if !fid(t.first())
                    || !int_in(t.get(1), 0.0, 99_999.0)
                    || !int_in(t.get(2), 1.0, 99_999.0)
                {
                    return None;
                }
                h.push(Value::Array(t.clone()));
            }
            Some(json!({ "k": "hp", "h": h }))
        }
        "mv" => {
            let walk_ok = ["x", "z", "tx", "tz"]
                .iter()
                .all(|q| a_num(f(q), 1e5).is_some());
            let v_ok = a_num(f("v"), 50.0)
                .and_then(Value::as_f64)
                .is_some_and(|v| v >= 0.0);
            (ai_fid(f("i")) && walk_ok && v_ok && a_num(f("at"), 1e15).is_some()).then(|| {
                json!({ "k": "mv", "i": c("i"), "x": c("x"), "z": c("z"), "tx": c("tx"), "tz": c("tz"),
                    "v": c("v"), "at": c("at") })
            })
        }
        "atk" => {
            if !ai_fid(f("i"))
                || a_num(f("at"), 1e15).is_none()
                || a_num(f("x"), 1e5).is_none()
                || a_num(f("z"), 1e5).is_none()
                || !fid(f("tg"))
            {
                return None;
            }
            if f("s").is_some() {
                if !str_in(f("s"), &ARENA_BLOW_SHAPES)
                    || a_num(f("yw"), 10.0).is_none()
                    || a_num(f("ox"), 1e5).is_none()
                    || a_num(f("oz"), 1e5).is_none()
                {
                    return None;
                }
                return Some(
                    json!({ "k": "atk", "i": c("i"), "at": c("at"), "x": c("x"), "z": c("z"),
                    "tg": c("tg"), "s": c("s"), "yw": c("yw"), "ox": c("ox"), "oz": c("oz") }),
                );
            }
            Some(
                json!({ "k": "atk", "i": c("i"), "at": c("at"), "x": c("x"), "z": c("z"), "tg": c("tg") }),
            )
        }
        "blow" => (ai_fid(f("i")) && int_in(f("d"), 0.0, 9999.0) && str_in(f("to"), &["p0", "p1"]))
            .then(|| json!({ "k": "blow", "i": c("i"), "d": c("d"), "to": c("to") })),
        "rc" => str_of(f("r"))
            .is_some_and(|s| js_len(s) <= 640)
            .then(|| json!({ "k": "rc", "r": c("r") })),
        "cr" => ((is_num(f("c"), 1.0) || is_num(f("c"), -1.0))
            && int_in(f("n"), 1.0, ARENA_SPECTATORS_MAX))
        .then(|| json!({ "k": "cr", "c": c("c"), "n": c("n") })),
        "sp" => {
            int_in(f("n"), 0.0, ARENA_SPECTATORS_MAX).then(|| json!({ "k": "sp", "n": c("n") }))
        }
        "pss" => arena_pss(m),
        _ => None,
    }
}

/// The `pss` word: a private session, as one member is told it.
fn arena_pss(m: &Value) -> Option<Value> {
    let f = |key: &str| get(m, key);
    let c = |key: &str| f(key).cloned().unwrap_or(Value::Null);
    if !private_code(f("c")) || !name_ok(f("hn")) || !(is_num(f("h"), 0.0) || is_num(f("h"), 1.0)) {
        return None;
    }
    if !mid(f("hm")) || !mid(f("me")) || !mid(f("r")) || !mid(f("b")) {
        return None;
    }
    let list = arr(f("m")).filter(|x| x.len() <= ARENA_PRIVATE_MEMBERS_MAX)?;
    let mut members = Vec::new();
    for x in list {
        let x = x.as_array().filter(|x| x.len() == 6)?;
        let at = |i: usize| x.get(i);
        let bit = |i: usize| is_num(at(i), 0.0) || is_num(at(i), 1.0);
        let title_ok = str_of(at(4)).is_some_and(|t| t.is_empty() || title_word(t));
        let banner_ok = is_str(at(5), "") || str_in(at(5), &ARENA_BANNERS);
        if !member_id(at(0)) || !name_ok(at(1)) || !bit(2) || !bit(3) || !title_ok || !banner_ok {
            return None;
        }
        members.push(Value::Array(x.clone()));
    }
    if !is_str(f("o"), "") && !hex16_v(f("o")) {
        return None;
    }
    if !is_str(f("ph"), "") && !str_in(f("ph"), &ARENA_ST_PHASES) {
        return None;
    }
    let fs = arr(f("f"))?;
    if !(fs.is_empty() || (fs.len() == 2 && fs.iter().all(|v| member_id(Some(v))))) {
        return None;
    }
    let hist_in = arr(f("hist")).filter(|h| h.len() <= ARENA_PRIVATE_HIST_MAX)?;
    let mut hist = Vec::new();
    for r in hist_in {
        let r = r.as_array().filter(|r| r.len() == 4)?;
        if !name_ok(r.first())
            || !name_ok(r.get(1))
            || !int_in(r.get(2), -1.0, 1.0)
            || !str_of(r.get(3)).is_some_and(|s| js_len(s) <= 12)
        {
            return None;
        }
        hist.push(Value::Array(r.clone()));
    }
    if !is_num(f("lo"), 0.0) && !is_num(f("lo"), 1.0) {
        return None;
    }
    Some(
        json!({ "k": "pss", "c": c("c"), "hn": c("hn"), "hm": c("hm"), "h": c("h"), "me": c("me"),
        "m": members, "r": c("r"), "b": c("b"), "o": c("o"), "ph": c("ph"), "f": fs, "hist": hist, "lo": c("lo") }),
    )
}
