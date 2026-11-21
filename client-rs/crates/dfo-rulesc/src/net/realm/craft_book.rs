//! A craft's pieces as its judged act answers them (`src/net/realm/craftBook.js`), the page's half: whether an answer is
//! one, and laying it on the character the page carries: the pieces gone (`x`), changed (`b`), made (`n`) and each
//! stacking kind's count moved in a list (`s`).

use serde_json::{json, Map, Value};

use dfo_items::piece::{count_of, is_purse, print_of, stack_key_of};
use dfo_items::{Item, ItemRules};

use super::piece_book_shape::piece_uid_ok;
use crate::js::truthy;
use crate::net::v::{is_safe, n};

/// `CRAFT_PIECES_MOST`: the most pieces one list of an answer names.
pub const CRAFT_PIECES_MOST: usize = 32;
/// `CRAFT_COUNT_MOST`: the most one stack count moves.
pub const CRAFT_COUNT_MOST: f64 = 65_535.0;
/// `CRAFT_LISTS`: an answer's list letter and the character's list it names.
pub const CRAFT_LISTS: [(&str, &str); 3] = [("i", "items"), ("w", "wagonItems"), ("b", "bagItems")];

fn item(v: &Value) -> Item {
    Item(v.as_object().cloned().unwrap_or_default())
}

fn list_name(at: &Value) -> Option<&'static str> {
    let at = at.as_str()?;
    CRAFT_LISTS.iter().find(|(k, _)| *k == at).map(|(_, l)| *l)
}

fn uid_of(it: &Value) -> Option<&str> {
    it.get("uid").filter(|u| piece_uid_ok(u)).and_then(Value::as_str)
}

fn stack_key_ok(k: &Value) -> bool {
    k.as_str()
        .is_some_and(|k| (1..=16).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()))
}

/// `bare`: a copy with no worn slot.
fn bare(it: &Value) -> Value {
    let mut out = it.clone();
    if let Some(o) = out.as_object_mut() {
        o.shift_remove("equipSlot");
    }
    out
}

struct Craft<'a> {
    rules: &'a ItemRules,
}

impl Craft<'_> {
    fn piece_ok(&self, it: &Value) -> bool {
        it.is_object() && !is_purse(&item(it))
    }

    fn stacks(&self, it: &Value) -> bool {
        self.rules.piece_stacks(&item(it))
    }

    fn list_ok(v: Option<&Value>, ok: impl Fn(&Value) -> bool) -> bool {
        match v {
            None => true,
            Some(Value::Array(a)) => (1..=CRAFT_PIECES_MOST).contains(&a.len()) && a.iter().all(ok),
            _ => false,
        }
    }

    fn answer_ok(&self, pc: Option<&Value>) -> bool {
        let Some(p) = pc.and_then(Value::as_object) else { return false };
        if p.keys().any(|k| !matches!(k.as_str(), "x" | "b" | "n" | "s")) {
            return false;
        }
        if !Self::list_ok(p.get("x"), piece_uid_ok) {
            return false;
        }
        if let Some(x) = p.get("x").and_then(Value::as_array) {
            if x.iter().enumerate().any(|(i, u)| x[..i].contains(u)) {
                return false;
            }
        }
        if !Self::list_ok(p.get("b"), |it| self.piece_ok(it) && uid_of(it).is_some() && !self.stacks(it))
            || !Self::list_ok(p.get("n"), |it| self.piece_ok(it) && !self.stacks(it))
        {
            return false;
        }
        Self::list_ok(p.get("s"), |e| {
            let Some(e) = e.as_array().filter(|e| e.len() == 3 || e.len() == 4) else { return false };
            let d = n(e.get(1)).unwrap_or(f64::NAN);
            stack_key_ok(&e[0])
                && is_safe(e.get(1))
                && d != 0.0
                && d.abs() <= CRAFT_COUNT_MOST
                && list_name(&e[2]).is_some()
                && if d < 0.0 {
                    e.len() == 3
                } else {
                    e.get(3).is_some_and(|r| {
                        self.piece_ok(r) && self.stacks(r) && e[0].as_str() == Some(stack_key_of(&item(r)).as_str())
                    })
                }
        })
    }

    /// `standing`: the list and index of the single piece of id `uid`.
    fn standing(&self, target: &Map<String, Value>, uid: &str) -> Option<(&'static str, usize)> {
        CRAFT_LISTS.iter().find_map(|(_, name)| {
            let i = target
                .get(*name)?
                .as_array()?
                .iter()
                .position(|it| self.piece_ok(it) && !self.stacks(it) && uid_of(it) == Some(uid))?;
            Some((*name, i))
        })
    }

    fn held_of(&self, target: &Map<String, Value>, key: &str, name: &str) -> f64 {
        target.get(name).and_then(Value::as_array).into_iter().flatten().fold(0.0, |acc, it| {
            let i = item(it);
            acc + if self.piece_ok(it) && self.stacks(it) && stack_key_of(&i) == key { count_of(&i) } else { 0.0 }
        })
    }
}

/// `craftAnswerOk`.
pub fn craft_answer_ok(rules: &ItemRules, pc: Option<&Value>) -> bool {
    Craft { rules }.answer_ok(pc)
}

/// `craftLaid`: lays answer `pc` on `target`; `mint` names each made piece (else it keeps the id it came with);
/// `strict` refuses an answer whose pieces or counts the target does not hold. Answers what it laid, or None.
pub fn craft_laid(
    rules: &ItemRules,
    target: &mut Value,
    pc: Option<&Value>,
    mut mint: Option<&mut dyn FnMut() -> Option<String>>,
    strict: bool,
) -> Option<Value> {
    let c = Craft { rules };
    if !target.is_object() || !c.answer_ok(pc) {
        return None;
    }
    let pc = pc?.as_object()?;
    let t = target.as_object_mut()?;
    let list = |k: &str| pc.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let (x, b, made_in, s) = (list("x"), list("b"), list("n"), list("s"));
    if strict {
        let uids = x.iter().filter_map(Value::as_str).chain(b.iter().filter_map(uid_of));
        for uid in uids {
            c.standing(t, uid)?;
        }
        for e in &s {
            let d = n(e.get(1)).unwrap_or(0.0);
            let (key, name) = (e[0].as_str().unwrap_or(""), list_name(&e[2]).unwrap_or(""));
            if d < 0.0 && c.held_of(t, key, name) < -d {
                return None;
            }
        }
    }
    for uid in x.iter().filter_map(Value::as_str) {
        if let Some((name, i)) = c.standing(t, uid) {
            if let Some(l) = t.get_mut(name).and_then(Value::as_array_mut) {
                l.remove(i);
            }
        }
    }
    for put in &b {
        let Some((name, i)) = uid_of(put).and_then(|u| c.standing(t, u)) else { continue };
        let Some(it) = t.get_mut(name).and_then(|l| l.get_mut(i)).and_then(Value::as_object_mut) else { continue };
        let slot = it.get("equipSlot").cloned();
        let keep: Vec<String> = it.keys().filter(|k| put.get(k.as_str()).is_some()).cloned().collect();
        it.retain(|k, _| keep.contains(k));
        if let Some(p) = bare(put).as_object() {
            for (k, v) in p {
                it.insert(k.clone(), v.clone());
            }
        }
        if let Some(slot) = slot {
            it.insert("equipSlot".into(), slot);
        }
    }
    let mut made = Vec::new();
    if !made_in.is_empty() && !t.get("items").is_some_and(Value::is_array) {
        t.insert("items".into(), json!([]));
    }
    for it in &made_in {
        let mut piece = bare(it);
        let uid = match mint.as_mut() {
            Some(m) => m(),
            None => uid_of(it).map(str::to_owned),
        };
        if let (Some(uid), Some(o)) = (uid, piece.as_object_mut()) {
            o.insert("uid".into(), json!(uid));
        }
        if let Some(items) = t.get_mut("items").and_then(Value::as_array_mut) {
            items.push(piece.clone());
        }
        made.push(piece);
    }
    for e in &s {
        let (key, d) = (e[0].as_str().unwrap_or(""), n(e.get(1)).unwrap_or(0.0));
        let Some(name) = list_name(&e[2]) else { continue };
        if !t.get(name).is_some_and(Value::is_array) {
            t.insert(name.into(), json!([]));
        }
        let Some(l) = t.get_mut(name).and_then(Value::as_array_mut) else { continue };
        if d > 0.0 {
            let mut row = bare(e.get(3).unwrap_or(&Value::Null));
            if let Some(o) = row.as_object_mut() {
                o.insert("stackCount".into(), crate::net::v::num(d));
            }
            let (print, quest) = (print_of(&item(&row)), truthy(row.get("questItem")));
            let same = l.iter_mut().find(|x| {
                let xi = item(x);
                c.piece_ok(x)
                    && c.stacks(x)
                    && stack_key_of(&xi) == key
                    && print_of(&xi) == print
                    && truthy(x.get("questItem")) == quest
            });
            match same {
                Some(x) => {
                    let had = count_of(&item(x));
                    x["stackCount"] = crate::net::v::num(had + d);
                }
                None => l.push(row),
            }
            continue;
        }
        let mut owed = -d;
        // a fall spends what the player left free first: a locked or worn stack is the player's word to keep it
        for pass in [true, false] {
            let mut i = l.len();
            while i > 0 && owed > 0.0 {
                i -= 1;
                let it = &l[i];
                let kept =
                    it.get("locked") == Some(&Value::Bool(true)) || it.get("equipSlot").is_some_and(|s| !s.is_null());
                if !c.piece_ok(it) || !c.stacks(it) || stack_key_of(&item(it)) != key || (pass && kept) {
                    continue;
                }
                let have = count_of(&item(it));
                if have <= owed {
                    l.remove(i);
                    owed -= have;
                } else {
                    l[i]["stackCount"] = crate::net::v::num(have - owed);
                    owed = 0.0;
                }
            }
        }
    }
    let mut out = Map::new();
    if pc.contains_key("x") {
        out.insert("x".into(), json!(x));
    }
    if pc.contains_key("b") {
        out.insert("b".into(), Value::Array(b.iter().map(bare).collect()));
    }
    if !made.is_empty() {
        out.insert("n".into(), Value::Array(made));
    }
    if pc.contains_key("s") {
        out.insert("s".into(), json!(s));
    }
    Some(Value::Object(out))
}
