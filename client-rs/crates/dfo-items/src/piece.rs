//! The piece book's print of an item (`src/net/realm/pieceBook.js`), as data and keys: the fields a page may change
//! with no word to the home, a piece's print of its power, a stacking kind's key. The home holds a save to these, so
//! the client computes them the same way to know what the home will take.

use serde_json::{Map, Value};

use crate::inventory::{is_gold_pieces, LETTER_OF_CREDIT_TEMPLATE};
use crate::item::Item;
use crate::js;
use crate::ItemRules;

/// `FREE_FIELDS` (`PIECE_FREE_FIELDS`): what a page may change on a piece with no word to the home. None is power.
pub const FREE_FIELDS: [&str; 29] = [
    "uid",
    "currentCondition",
    "stackCount",
    "equipSlot",
    "acquired",
    "locked",
    "junk",
    "appearance",
    "glowSet",
    "wagonLook",
    "wagonEntry",
    "decks",
    "stolen",
    "counterBought",
    "counterPaid",
    "counterValue",
    "socketBought",
    "foundCondition",
    "selfMended",
    "untaken",
    "horseFed",
    "soulBoundReleased",
    "questItem",
    "questUID",
    "questSymbol",
    "questKey",
    "isIdentified",
    "variant",
    "questClone",
];

/// `SPENT_FIELDS`: what falls to nothing in use; a spent one (absent, null or -1) reads as nothing in a print.
pub const SPENT_FIELDS: [&str; 2] = ["trappedSoulType", "poisonType"];

/// `REALM_LETTER_TEMPLATE`: the realm's letter of credit, purse like coin.
pub const REALM_LETTER_TEMPLATE: i64 = LETTER_OF_CREDIT_TEMPLATE;

fn spent(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Number(n) => n.as_f64() == Some(-1.0),
        _ => false,
    }
}

/// `printOf(it)`: a print of a piece's power, every field but the free ones, keys in JS sort order.
pub fn print_of(it: &Item) -> String {
    let mut keys: Vec<&String> = it.0.keys().collect();
    keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    let mut core = Map::new();
    for k in keys {
        // `core[k] = v` never makes an own `__proto__` key, so the JS print leaves it out
        if k == "__proto__"
            || FREE_FIELDS.contains(&k.as_str())
            || (k.starts_with("time") && k != "timeForItemToDisappear")
        {
            continue;
        }
        let v = &it.0[k];
        if SPENT_FIELDS.contains(&k.as_str()) && spent(v) {
            continue;
        }
        core.insert(k.clone(), v.clone());
    }
    js::key_of("p", &js::stringify(&Value::Object(core)))
}

/// `shapeOf(it)`: the print of the piece with no name.
pub fn shape_of(it: &Item) -> String {
    let mut bare = it.clone();
    bare.0.shift_remove("name");
    print_of(&bare)
}

/// `countOf(it)`: how many a record is.
pub fn count_of(it: &Item) -> f64 {
    match it.num("stackCount") {
        Some(n) if is_safe_integer(n) && n > 0.0 => n,
        _ => 1.0,
    }
}

fn is_safe_integer(n: f64) -> bool {
    n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0
}

fn part(v: Option<&Value>, d: &str) -> String {
    match v {
        None | Some(Value::Null) => d.into(),
        Some(v) => js::value_to_string(v),
    }
}

/// `stackKeyOf(it)`: a stacking kind as the home counts it.
pub fn stack_key_of(it: &Item) -> String {
    let parts = [
        part(it.get("group"), ""),
        part(it.get("templateIndex"), ""),
        part(it.get("material"), "0"),
        part(it.get("message"), "0"),
        part(it.get("potionRecipeKey"), "0"),
        part(it.get("card"), ""),
    ];
    js::key_of("s", &parts.join("|"))
}

/// `stackPowerOf(it)`: the kind's key with a Potent share and a conjured stack's end.
pub fn stack_power_of(it: &Item) -> String {
    let parts = [
        stack_key_of(it),
        part(it.get("potent"), "0"),
        part(it.get("timeForItemToDisappear"), "0"),
    ];
    js::key_of("s", &parts.join("|"))
}

/// `isPurse(it)`: coin and letters of credit, the purse's, never a piece.
pub fn is_purse(it: &Item) -> bool {
    is_gold_pieces(it) || it.is_template(REALM_LETTER_TEMPLATE)
}

impl ItemRules {
    /// `stacks(it)`: whether a piece is of a stacking kind, worn or not.
    pub fn piece_stacks(&self, it: &Item) -> bool {
        if it
            .num("stackCount")
            .is_some_and(|n| is_safe_integer(n) && n > 1.0)
        {
            return true;
        }
        let mut unworn = it.clone();
        if it.has("equipSlot") {
            unworn.set("equipSlot", Value::Null);
        }
        if self.is_stackable(&unworn) {
            return true;
        }
        unworn.set("equipSlot", Value::Null);
        self.book.leaf_row_stacks(it.template_index()) && self.stack_open(&unworn)
    }
}
