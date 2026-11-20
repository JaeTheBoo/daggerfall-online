//! A craft asked of the realm where acts go through a home (`src/systems/item/craftAsk.js`): the press's own refusal
//! first, on what the page holds, then the act the page sends, and a salvage asked in parts. The refusals and prices
//! are dfo-rulesd's (`systems::reforge`), the curse's and the codex's are their laws'; laying the home's answer on
//! the character is dfo-rulesc's `craft_book`. The act's queue, the window's sounds and the questline's note are the
//! host's. Offline the press's own function runs on the page (see the README's CLIENT-DECIDES).

use serde_json::{json, Map, Value};

/// `SERVICE_PIECES_MOST` (src/net/realm/actKinds.js): the most pieces one salvage act names.
pub const SERVICE_PIECES_MOST: usize = 16;

/// The words for a piece the realm does not hold yet (no realm uid).
pub fn unnamed_text() -> &'static str {
    "The realm does not hold one of those pieces yet. Try again in a moment."
}

/// `PIECE_UID_RE`: 16 lower-case hex digits.
pub fn uid_ok(uid: Option<&Value>) -> bool {
    uid.and_then(Value::as_str)
        .is_some_and(|u| u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// `pressed`'s gate: refused at once with the press's own reason (`why`), or with the unnamed words for a piece with
/// no realm uid. None when the act is asked.
pub fn press_gate(why: Option<&str>, uid: Option<&Value>) -> Option<Value> {
    match why {
        Some(w) if !w.is_empty() => Some(json!({ "ok": false, "reason": w })),
        _ if !uid_ok(uid) => Some(json!({ "ok": false, "text": unnamed_text() })),
        _ => None,
    }
}

/// A press of the Reforge's window, with what it reads.
#[derive(Clone, Debug)]
pub enum Press<'a> {
    /// The Reforge on line `x`.
    Reforge(f64),
    /// The hone on line `x`.
    Hone(f64),
    /// The Imbue.
    Imbue,
    /// Gem `g` set, in socket `x` or the first free.
    SetGem(&'a str, Option<f64>),
    /// A gem unset from socket `x` or the last set.
    UnsetGem(Option<f64>),
    /// A gem extracted from socket `x` or the last set.
    ExtractGem(Option<f64>),
    /// The curse lifted.
    Lift,
    /// The Codex's imprint of found Legendary `x`.
    Imprint(&'a str),
}

/// The act a press sends for the piece of realm uid `u`: its kind and arguments.
pub fn press_act(press: &Press, u: &str) -> (&'static str, Value) {
    let mut a = Map::new();
    a.insert("u".into(), json!(u));
    let at = |a: &mut Map<String, Value>, x: Option<f64>| {
        if let Some(x) = x {
            a.insert("x".into(), json!(x));
        }
    };
    let k = match press {
        Press::Reforge(x) => {
            at(&mut a, Some(*x));
            "reforge"
        }
        Press::Hone(x) => {
            at(&mut a, Some(*x));
            "hone"
        }
        Press::Imbue => "imbue",
        Press::SetGem(g, x) => {
            a.insert("g".into(), json!(g));
            at(&mut a, *x);
            "gemSet"
        }
        Press::UnsetGem(x) => {
            at(&mut a, *x);
            "gemUnset"
        }
        Press::ExtractGem(x) => {
            at(&mut a, *x);
            "gemExtract"
        }
        Press::Lift => "curseLift",
        Press::Imprint(id) => {
            a.insert("x".into(), json!(id));
            "imprint"
        }
    };
    (k, Value::Object(a))
}

/// The potion maker's mix of a cauldron's `[templateIndex, group]` units: `potionMix`'s arguments.
pub fn mix_args(cauldron: &[(Value, Value)]) -> Value {
    json!({ "c": cauldron.iter().map(|(t, g)| json!([t, g])).collect::<Vec<_>>() })
}

/// A raw food cooked at a fire, off the pack (`i`) or the Materials Bag (`b`): `cook`'s arguments. `stage` is
/// survival's foodStage.
pub fn cook_args(template: &Value, group: &Value, stage: f64, w: &str) -> Value {
    json!({ "t": template, "g": group, "s": stage, "w": w })
}

/// How the Item Maker's enchant names its piece: by realm uid, or a stacking kind by its key (src/net/realm/pieceBook.js).
#[derive(Clone, Copy, Debug)]
pub enum EnchantRef<'a> {
    /// `{ u }`.
    Uid(&'a str),
    /// `{ k }`.
    Stack(&'a str),
}

/// The Item Maker's enchant: `picks` as its pickers took them, a new name, the share off and the page's classic
/// minute (`enchantNowMinutes`). With no reference the page answers the unnamed words and sends nothing.
pub fn enchant_args(
    r: Option<EnchantRef>,
    picks: &Value,
    name: Option<&str>,
    discount: f64,
    m: f64,
) -> Result<Value, Value> {
    let mut a = Map::new();
    match r {
        Some(EnchantRef::Uid(u)) => a.insert("u".into(), json!(u)),
        Some(EnchantRef::Stack(k)) => a.insert("k".into(), json!(k)),
        None => return Err(json!({ "ok": false, "text": unnamed_text() })),
    };
    a.insert("e".into(), picks.clone());
    if let Some(nm) = name.filter(|n| !n.is_empty()) {
        a.insert("nm".into(), json!(nm));
    }
    if discount > 0.0 {
        a.insert("d".into(), json!(discount));
    }
    a.insert("m".into(), json!(m));
    Ok(Value::Object(a))
}

/// A piece offered to the salvage, as the page reads it: its uid, the salvage's own refusal and the shards it gives.
#[derive(Clone, Debug)]
pub struct SalvagePiece {
    /// Its `uid` field, whatever it holds.
    pub uid: Value,
    /// `salvageRefusal(it)`.
    pub refusal: Option<String>,
    /// `salvageShards(it)`.
    pub shards: f64,
}

/// `salvageAsk(entity, pieces)` as a plan: the pieces refused at once (by index, with the reason) and the parts of
/// at most SERVICE_PIECES_MOST asked one after another. The caller passes each piece once (the JS's Set).
#[derive(Clone, Debug)]
pub struct SalvageAsk {
    pieces: Vec<SalvagePiece>,
    /// Refused pieces, by index, with the reason (`realm` for a part the realm refused).
    pub refused: Vec<(usize, String)>,
    /// The parts asked, by index.
    pub parts: Vec<Vec<usize>>,
    count: f64,
    shards: f64,
    text: String,
}

impl SalvageAsk {
    /// The plan: a piece the salvage refuses, or with no realm uid (`gone`), is refused at once.
    pub fn new(pieces: Vec<SalvagePiece>) -> Self {
        let mut refused = Vec::new();
        let mut open = Vec::new();
        for (i, p) in pieces.iter().enumerate() {
            match p.refusal.clone().or_else(|| (!uid_ok(Some(&p.uid))).then(|| "gone".to_owned())) {
                Some(why) => refused.push((i, why)),
                None => open.push(i),
            }
        }
        let parts = open.chunks(SERVICE_PIECES_MOST).map(<[usize]>::to_vec).collect();
        Self { pieces, refused, parts, count: 0.0, shards: 0.0, text: String::new() }
    }

    /// Part `p`'s `salvage` arguments: `{ u: [uid...] }`.
    pub fn part_args(&self, p: usize) -> Value {
        json!({ "u": self.parts[p].iter().map(|&i| self.pieces[i].uid.clone()).collect::<Vec<_>>() })
    }

    /// Part `p` answered: on a yes, the uids the home broke (its answer's `x`); on a refusal its words.
    pub fn answered(&mut self, p: usize, ok: bool, text: &str, broke: &[Value]) {
        if !ok {
            self.text = text.to_owned();
            let part = self.parts[p].clone();
            self.refused.extend(part.into_iter().map(|i| (i, "realm".to_owned())));
            return;
        }
        for uid in broke {
            self.count += 1.0;
            // the last piece of the part with that uid gives its worth: the JS builds a Map, the last set kept
            let worth =
                self.parts[p].iter().rev().find(|&&i| &self.pieces[i].uid == uid).map(|&i| self.pieces[i].shards);
            self.shards += worth.unwrap_or(0.0);
        }
    }

    /// `{ ok, count, shards, refused: [{ item, reason }], text? }`, each refused piece by its index.
    pub fn out(&self) -> Value {
        let mut o = json!({
            "ok": self.count > 0.0,
            "count": self.count,
            "shards": self.shards,
            "refused": self.refused.iter().map(|(i, r)| json!({ "item": i, "reason": r })).collect::<Vec<_>>(),
        });
        if !self.text.is_empty() {
            o["text"] = json!(self.text);
        }
        o
    }

    /// The window's one-piece salvage: `{ ok, shards }`, or the first refusal's reason (none for the realm's) and
    /// the realm's words.
    pub fn one_out(&self) -> Value {
        if self.count > 0.0 {
            return json!({ "ok": true, "shards": self.shards });
        }
        let mut o = json!({ "ok": false });
        if let Some((_, r)) = self.refused.first().filter(|(_, r)| r != "realm") {
            o["reason"] = json!(r);
        }
        if !self.text.is_empty() {
            o["text"] = json!(self.text);
        }
        o
    }
}
