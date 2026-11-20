//! src/systems/spell/spellActs.js: the spell acts' rules the page runs offline and as its prediction: a book entry's new name or
//! icon (spellEdit), the next made spell's index, a made spell's rows as the spellMake act carries them, and the book
//! with the live curse's spells (curseSpells).
//!
//! Left out: spellBuy and spellMake's refusals and sales (offeredSpell, spellBuyRefusal, buySpell, spellMakeRefusal,
//! makeSpell). They read the shops' stock, the signature offers, the halls' seats and the prices, and spend gold; the
//! judge reruns them on the server's copy. The live curse's grant (liveCurseGrant) is the host's: it is passed in.

use dfo_magic::maker::{icon_ok, is_ready_made_spell_index, last_made_index_of, spell_name_ok, SPELL_RENAME_MAX};
use dfo_magic::record::SETTING_KEYS;
use serde_json::{Map, Value};

use crate::js::{strict_eq, to_number, truthy};

/// `LYCANTHROPY_SPELL_TAG`: the tag on the werebeast's free spell.
pub const LYCANTHROPY_SPELL_TAG: &str = "lycanthrope";
/// `VAMPIRE_SPELL_TAG`: the tag on a vampire's free spells.
pub const VAMPIRE_SPELL_TAG: &str = "vampire";

/// A rule's answer: ok, or the words why not.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleAnswer {
    pub ok: bool,
    pub text: String,
}

impl RuleAnswer {
    fn yes() -> Self {
        RuleAnswer { ok: true, text: String::new() }
    }
}

const MISSING_TEXT: &str = "That spell is not in your book.";
const ICON_TEXT: &str = "That spell icon does not exist.";

fn rename_text() -> String {
    format!("Give the spell a name of 1 to {SPELL_RENAME_MAX} characters.")
}

/// `Number.isSafeInteger(v)`: the number when it is one.
fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}

/// `editBookSpell(list, index, fields)`: the entry copied with the fields over it and marked `custom`, or `None` when
/// the row is empty (falsy).
pub fn edit_book_spell<'a>(
    list: Option<&'a mut Vec<Value>>,
    index: usize,
    fields: &Map<String, Value>,
) -> Option<&'a Value> {
    let slot = list?.get_mut(index)?;
    if !truthy(Some(slot)) {
        return None;
    }
    let mut next = slot.as_object().cloned().unwrap_or_default();
    for (k, v) in fields {
        next.insert(k.clone(), v.clone());
    }
    next.insert("custom".into(), Value::Bool(true));
    *slot = Value::Object(next);
    Some(slot)
}

/// `spellEditRefusal(entity, a)`: why book entry `a.x` cannot take name `a.m`, icon `a.i` or no-icon mark `a.o`.
pub fn spell_edit_refusal(entity: &Value, a: &Value) -> Option<String> {
    let book = entity.get("spells").and_then(Value::as_array);
    let at = safe_int(a.get("x"));
    let Some((book, x)) = book.zip(at) else { return Some(MISSING_TEXT.into()) };
    if x < 0.0 || x >= book.len() as f64 || !truthy(book.get(x as usize)) {
        return Some(MISSING_TEXT.into());
    }
    let (m, i, o) = (a.get("m"), a.get("i"), a.get("o"));
    if m.is_none() && i.is_none() && o.is_none() {
        return Some(rename_text());
    }
    if m.is_some_and(|m| !m.as_str().is_some_and(|s| spell_name_ok(s, SPELL_RENAME_MAX))) {
        return Some(rename_text());
    }
    let icon_bad = i.is_some_and(|i| !i.as_f64().is_some_and(icon_ok));
    let mark_bad = o.is_some_and(|o| !matches!(o.as_f64(), Some(n) if n == 0.0 || n == 1.0));
    if icon_bad || mark_bad {
        return Some(ICON_TEXT.into());
    }
    None
}

/// `editSpell(entity, a)`: the edit, as both books write it.
pub fn edit_spell(entity: &mut Value, a: &Value) -> RuleAnswer {
    if let Some(why) = spell_edit_refusal(entity, a) {
        return RuleAnswer { ok: false, text: why };
    }
    let mut fields = Map::new();
    if let Some(m) = a.get("m") {
        fields.insert("name".into(), m.clone());
    }
    if let Some(i) = a.get("i") {
        fields.insert("icon".into(), i.clone());
    }
    if let Some(o) = a.get("o") {
        fields.insert("noIcon".into(), Value::Bool(o.as_f64() == Some(1.0)));
    }
    let x = safe_int(a.get("x")).unwrap_or(0.0) as usize;
    edit_book_spell(entity.get_mut("spells").and_then(Value::as_array_mut), x, &fields);
    RuleAnswer::yes()
}

/// `nextMadeIndex(entity)`: one below the lowest made index the book holds and the last the maker gave.
pub fn next_made_index(entity: &Value) -> f64 {
    let mut low = last_made_index_of(entity.get("lastMadeIndex").and_then(Value::as_f64).unwrap_or(f64::NAN));
    for sp in entity.get("spells").and_then(Value::as_array).into_iter().flatten() {
        if let Some(i) = safe_int(sp.get("index")) {
            if i < low && !is_ready_made_spell_index(i) {
                low = i;
            }
        }
    }
    low - 1.0
}

/// `madeRows(spell)`: each real effect's 13 numbers as the spellMake act carries them (a missing one null).
pub fn made_rows(spell: &Value) -> Vec<Vec<Value>> {
    let field = |e: &Value, k: &str| e.get(k).cloned().unwrap_or(Value::Null);
    spell
        .get("effects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|e| truthy(Some(e)) && to_number(e.get("type")) >= 0.0)
        .map(|e| {
            let mut row = vec![field(e, "type"), field(e, "subType")];
            row.extend(SETTING_KEYS.iter().map(|k| field(e, k)));
            row
        })
        .collect()
}

/// What the live curse grants (`curseGrant`): its tag, the SPELLS.STD indices of its spells, and the book's copies of
/// the records loaded of them.
#[derive(Clone, Debug, PartialEq)]
pub struct CurseGrant {
    pub tag: String,
    pub ids: Vec<f64>,
    pub spells: Vec<Value>,
}

fn cursed(s: &Value) -> bool {
    matches!(s.get("tag").and_then(Value::as_str), Some(VAMPIRE_SPELL_TAG | LYCANTHROPY_SPELL_TAG))
}

/// `curseBookOf(entity)`: the book with its curse spells made the grant's (`None` no live curse). Each it holds
/// stays, each missing goes at the end, every other curse spell goes.
pub fn curse_book_of(entity: &Value, grant: Option<&CurseGrant>) -> Vec<Value> {
    let wanted = |s: &Value| {
        grant.is_some_and(|g| {
            s.get("tag").and_then(Value::as_str) == Some(g.tag.as_str())
                && s.get("index").and_then(Value::as_f64).is_some_and(|i| g.ids.contains(&i))
        })
    };
    let mut book: Vec<Value> = entity
        .get("spells")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|s| !cursed(s) || wanted(s))
        .cloned()
        .collect();
    for s in grant.map(|g| g.spells.as_slice()).unwrap_or_default() {
        let held = book.iter().any(|b| {
            b.is_object() && strict_eq(b.get("tag"), s.get("tag")) && strict_eq(b.get("index"), s.get("index"))
        });
        if !held {
            book.push(s.clone());
        }
    }
    book
}

/// `curseSpells(entity)`: the curse's spells written into the book.
pub fn curse_spells(entity: &mut Value, grant: Option<&CurseGrant>) -> RuleAnswer {
    let book = curse_book_of(entity, grant);
    if let Some(e) = entity.as_object_mut() {
        e.insert("spells".into(), Value::Array(book));
    }
    RuleAnswer::yes()
}
