//! `src/scenes/gsMagicHost.js`: this player's spells where the game server runs the foes or counts the body. A spell
//! released at a foe the server runs goes up as `cast` (by its place in the book and its key, or an item's piece),
//! and lands nothing here; the server's word on it (`spell`) sets the magicka the page took right. A foe's spell that
//! met this player comes down on a `harm` ([`landing`]) or as a round (`fx`); what this player's spell gave back comes
//! down as `gain`. A gift to a mate goes up (`a`, `gift`) wherever the server counts health.
//!
//! The engine's casts call this host where the JS engine calls `servedCasts()`: [`MagicHost::casts_open`] says
//! whether that door stands (the JS closes it for good at the first stop).

use super::{centimetres, js_round, Mode, RoomAt, Send};
use crate::js::num;
use dfo_wire::gs::down::read_down;
use dfo_wire::gs::js::count;
use dfo_wire::gs::pure::spell_key;
use dfo_wire::gs::{
    CARRIED_NUMBER_MAX, GS_BOOK_MAX, GS_CARRIED_EFFECTS_MAX, GS_CAST_N_MAX, GS_CAST_ON_MAX,
    GS_GIFT_MATES_MAX, GS_PACK_MAX, GS_SPELL_INDEX_MAX, SPELL_EFFECT_KEYS,
};
use indexmap::IndexMap;
use serde_json::{json, Map, Value};

/// `SPELL_REFUSED_TEXT`: what a player reads when the server refused a cast.
pub const SPELL_REFUSED_TEXT: &str = "Your spell fizzles.";
/// `SERVED_COSTS_KEPT`: the casts whose cost this page keeps until the server's word of each.
pub const SERVED_COSTS_KEPT: usize = 32;

fn ten_thousandths(v: f64) -> f64 {
    js_round(v * 1e4) / 1e4
}

/// How a `harm` frame's spell lands on this player (`landing`): the app names the spell and lands it.
#[derive(Debug, Clone, PartialEq)]
pub enum Landing {
    /// A foe's spell the server landed itself: its numbers and what lingers are shown, no word goes back.
    Served {
        /// The spell's index (`spellRecordOfIndex`).
        sp: u32,
        /// Its level.
        sl: u32,
    },
    /// A foe's spell the page lands through the player's own effects; `reflect` is the server's roll of this
    /// player's Spell Reflection where it rolled one. A reflection the chain reached goes up ([`reflect_frame`]).
    Foe {
        /// The spell's index.
        sp: u32,
        /// Its level.
        sl: u32,
        /// The server's reflection verdict.
        reflect: Option<bool>,
    },
    /// This player's own spell a foe reflected: the book's spell at place `bk` with key `bh`, else the first with it.
    Own {
        /// Its place in the book.
        bk: u32,
        /// Its key.
        bh: u32,
        /// Its level.
        sl: u32,
    },
}

/// `landing(harm)`: None for a blow that carries no spell.
pub fn landing(harm: &Value) -> Option<Landing> {
    let u = |k: &str| harm.get(k).and_then(Value::as_u64).map(|n| n as u32);
    let sl = u("sl").unwrap_or(0);
    // a spell named but not one of the book's (a negative or broken index) lands nothing, as the JS's lookup fails
    if harm.get("sp").is_some_and(|v| !v.is_null()) {
        let sp = harm
            .get("sp")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())?;
        if harm.get("sv").is_some_and(|s| !s.is_null()) {
            return Some(Landing::Served { sp, sl });
        }
        let reflect = harm.get("rf").and_then(Value::as_f64).map(|r| r == 1.0);
        return Some(Landing::Foe { sp, sl, reflect });
    }
    Some(Landing::Own {
        bk: u("bk")?,
        bh: u("bh").unwrap_or(0),
        sl,
    })
}

/// The `reflect` frame for a foe's spell this player's reflection sent back, once the chain reached it.
pub fn reflect_frame(harm: &Value) -> Option<Value> {
    if harm.get("rf").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    let mut f = Map::new();
    f.insert("t".into(), json!("reflect"));
    f.insert("i".into(), harm.get("i").cloned().unwrap_or(Value::Null));
    f.insert("sp".into(), harm.get("sp").cloned().unwrap_or(Value::Null));
    if harm
        .get("xs")
        .is_some_and(|x| !x.is_null() && x != &json!(0))
    {
        f.insert("xs".into(), json!(1));
    }
    Some(Value::Object(f))
}

/// `carriedPart`: what a cast frame carries of its spell (a stock spell's `s`, else a made spell's `m`).
pub fn carried_part(spell: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    let index = spell.get("index");
    let custom = spell
        .get("custom")
        .is_some_and(|c| !matches!(c, Value::Null | Value::Bool(false)));
    if count(index)
        && index
            .and_then(Value::as_f64)
            .is_some_and(|i| i < GS_SPELL_INDEX_MAX)
        && !custom
    {
        out.insert("s".into(), index.cloned().unwrap_or(Value::Null));
        return out;
    }
    let effects: Vec<&Value> = spell
        .get("effects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|e| {
            e.get("type")
                .and_then(Value::as_f64)
                .is_some_and(|t| t >= 0.0)
        })
        .collect();
    let rows: Vec<Vec<Value>> = effects
        .iter()
        .map(|e| {
            SPELL_EFFECT_KEYS
                .iter()
                .map(|k| e.get(*k).cloned().unwrap_or(Value::Null))
                .collect()
        })
        .collect();
    let small = |v: Option<&Value>, most: f64| {
        count(v) && v.and_then(Value::as_f64).is_some_and(|n| n <= most)
    };
    let (r, e) = (spell.get("rangeType"), spell.get("element"));
    let ok = small(r, 4.0)
        && small(e, 4.0)
        && (1..=GS_CARRIED_EFFECTS_MAX).contains(&rows.len())
        && rows.iter().all(|row| {
            row.iter().all(|n| {
                n.as_f64()
                    .is_some_and(|n| n.fract() == 0.0 && n.abs() <= CARRIED_NUMBER_MAX)
            })
        });
    if ok {
        out.insert("m".into(), json!({"r": r, "e": e, "f": rows}));
    }
    out
}

/// `readGsFx`'s round from a frame its reader took: what lingers `l`, the fatigue `f`, magicka `m` and health `dmg`
/// it took, and the health's word `w` and door seed `ev` where it carries them.
pub fn read_fx(frame: &Value) -> Value {
    let or0 = |k: &str| {
        frame
            .get(k)
            .filter(|v| !v.is_null())
            .cloned()
            .unwrap_or(json!(0))
    };
    let mut out = Map::new();
    out.insert("l".into(), frame.get("l").cloned().unwrap_or(json!([])));
    out.insert("f".into(), or0("f"));
    out.insert("m".into(), or0("m"));
    out.insert("dmg".into(), or0("dmg"));
    for k in ["w", "ev"] {
        if let Some(v) = frame.get(k).filter(|v| !v.is_null()) {
            out.insert(k.into(), v.clone());
        }
    }
    Value::Object(out)
}

/// A piece an item's release came from: its id, else its place in the pack.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Its id.
    pub uid: Option<String>,
    /// Its place in the pack.
    pub place: Option<usize>,
}

/// `usedPart`: an item's `it` part, or None.
pub fn used_part(item: Option<&Item>, spell: &Value) -> Option<Value> {
    let item = item?;
    let s = spell
        .get("index")
        .filter(|i| count(Some(i)) && i.as_f64().is_some_and(|i| i < GS_SPELL_INDEX_MAX))?;
    if let Some(u) = item.uid.as_ref().filter(|u| {
        u.len() == 16
            && u.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }) {
        return Some(json!({"u": u, "s": s}));
    }
    item.place
        .filter(|p| (*p as f64) < GS_PACK_MAX)
        .map(|p| json!({"p": p, "s": s}))
}

/// A spell as a cast names it: the record and, when it is the book's very spell, its place there.
#[derive(Clone, Copy)]
pub struct Spell<'a> {
    /// The spell record (`rangeType`, `element`, `effects`, `index`, `custom`).
    pub value: &'a Value,
    /// Its own place in the book, when it is the book's spell.
    pub at: Option<usize>,
    /// All its effects are ones a mate may be given (`allyCastable`).
    pub gift_only: bool,
}

impl Spell<'_> {
    fn range(&self) -> Option<f64> {
        self.value.get("rangeType").and_then(Value::as_f64)
    }
}

/// `bookPlace`: where the spell stands, else the first with its key, else None.
pub fn book_place(book: &[Value], spell: &Spell) -> Option<usize> {
    if let Some(at) = spell.at.filter(|a| *a < book.len()) {
        return Some(at);
    }
    let key = spell_key(spell.value);
    book.iter()
        .position(|o| !o.is_null() && spell_key(o) == key)
}

/// A release's token: what the page took for it, and the cast number it went up as.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// The token's identity.
    pub id: u64,
    /// The magicka the page took for it.
    pub cost: Option<f64>,
    /// The cast number it went up as.
    pub served: Option<u32>,
}

/// What the page knows for a cast.
pub struct CastCtx<'a> {
    /// The server runs this room's foes.
    pub live: bool,
    /// The world's mode.
    pub mode: Mode,
    /// The room's frame (a cell's or a building's), or None while it has none.
    pub frame: Option<&'a RoomAt<'a>>,
    /// The player's spellbook.
    pub book: &'a [Value],
}

impl CastCtx<'_> {
    fn served(&self) -> bool {
        self.live && self.mode == Mode::Dungeon
    }
    fn led_room(&self) -> bool {
        self.live && self.mode.led()
    }
    fn counts(&self) -> bool {
        self.served() || self.led_room()
    }
    fn in_room(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        if self.mode == Mode::Dungeon {
            return Some(p);
        }
        super::in_room(self.frame, p)
    }
}

/// A foe as `holds` reads it.
#[derive(Debug, Clone, Copy, Default)]
pub struct FoeView {
    /// A companion.
    pub companion: bool,
    /// A party member owns it.
    pub owned_by_other: bool,
    /// The dungeon stands it as a puppet.
    pub puppet: bool,
    /// The led host holds it (`ledHeld`), and its number when whole.
    pub led_held: Option<Option<i64>>,
}

/// One release, as the engine hands it.
pub struct Cast<'a> {
    /// The spell.
    pub spell: Spell<'a>,
    /// The eye, on the page.
    pub eye: [f64; 3],
    /// The aim.
    pub dir: [f64; 3],
    /// A free cast (an item's).
    pub free: bool,
    /// A touch met a body the server does not run.
    pub elsewhere: bool,
    /// The piece an item's release came from.
    pub item: Option<Item>,
}

/// What the magic host tells the game.
#[derive(Debug, Clone, PartialEq)]
pub enum MagicEvent {
    /// Nothing the last room's server held stands on the player (`clearServedLingering`).
    ClearLingering,
    /// The engine casts as it always has (`setServedCasts(null)`).
    CastsOff,
    /// A round the server ran on what a foe's spell left, as [`read_fx`] reads it: through the player's door
    /// (`servedRound`), or the list alone (`setServedLingering`).
    Rounds(Value),
    /// What this player's spell took from a foe, landed once (`restore(h, f, m)`), and a rider's bundle cast.
    Gain {
        /// Health.
        h: f64,
        /// Fatigue.
        f: f64,
        /// Magicka.
        m: f64,
        /// The path whose rider lands its bundle.
        r: Option<String>,
        /// Its magnitude.
        rn: f64,
    },
    /// The server refused a cast: its magicka is back, and the line says why (a silence the player holds, or
    /// SPELL_REFUSED_TEXT).
    Refused,
}

struct Reach {
    spell: Value,
    at: Option<usize>,
    token: Token,
    on: Vec<i64>,
}

/// The magic host for one socket.
pub struct MagicHost {
    n: f64,
    costs: IndexMap<u32, f64>,
    seen: u32,
    open: bool,
    reached: IndexMap<u64, Reach>,
    items: IndexMap<u64, Item>,
}

impl Default for MagicHost {
    fn default() -> Self {
        Self::new()
    }
}

impl MagicHost {
    /// A host whose cast door stands.
    pub fn new() -> Self {
        Self {
            n: 0.0,
            costs: IndexMap::new(),
            seen: 0,
            open: true,
            reached: IndexMap::new(),
            items: IndexMap::new(),
        }
    }
    /// The last cast whose verdict the page applied, 0 for none.
    pub fn seen(&self) -> u32 {
        self.seen
    }
    /// The engine's casts come here.
    pub fn casts_open(&self) -> bool {
        self.open
    }
    /// The cost kept for each cast sent, by its number.
    pub fn costs(&self) -> &IndexMap<u32, f64> {
        &self.costs
    }

    fn next(&mut self) -> f64 {
        self.n = (self.n + 1.0) % (GS_CAST_N_MAX + 1.0);
        self.n
    }
    fn paid_for(&mut self, cast: f64, token: Option<&Token>, free: bool) {
        let cost = if free {
            0.0
        } else {
            token
                .and_then(|t| t.cost)
                .filter(|c| c.is_finite())
                .unwrap_or(0.0)
        };
        self.costs.insert(cast as u32, cost);
        if self.costs.len() > SERVED_COSTS_KEPT {
            self.costs.shift_remove_index(0);
        }
    }
    fn used_of(&self, token: Option<&Token>, spell: &Value) -> Option<Value> {
        token
            .and_then(|t| self.items.get(&t.id))
            .and_then(|i| used_part(Some(i), spell))
    }
    fn place(book: &[Value], spell: &Spell) -> Option<usize> {
        book_place(book, spell).filter(|k| (*k as f64) < GS_BOOK_MAX)
    }

    /// `holds`: a foe whose landing is the server's (a layout foe or rest's encounter it streams, or a held one).
    pub fn holds(&self, ctx: &CastCtx, foe: Option<&FoeView>, spell: Option<&Spell>) -> bool {
        let Some(foe) = foe.filter(|f| !f.companion) else {
            return false;
        };
        let near = spell
            .and_then(Spell::range)
            .is_some_and(|r| r == 1.0 || r == 3.0);
        (ctx.served() && !foe.owned_by_other && foe.puppet)
            || (ctx.live && near && foe.led_held.is_some())
    }

    /// `cast`: a release goes up. `token` is told the cast's number.
    pub fn cast(&mut self, c: &Cast, token: Option<&mut Token>, ctx: &CastCtx, send: Send) -> bool {
        if let (Some(t), true, Some(item)) = (token.as_deref(), c.free, &c.item) {
            self.items.insert(t.id, item.clone());
        }
        let range = c.spell.range();
        let counted = ctx.led_room() && range == Some(0.0);
        let near = range.is_some_and(|r| r == 1.0 || r == 3.0);
        let given = ctx.led_room() && c.spell.gift_only;
        if !(ctx.served() || counted || (ctx.led_room() && near) || given) {
            return false;
        }
        let Some(at) = ctx.in_room(c.eye) else {
            return false;
        };
        let it = if c.free {
            used_part(c.item.as_ref(), c.spell.value)
        } else {
            None
        };
        let k = if it.is_some() {
            Some(0)
        } else {
            Self::place(ctx.book, &c.spell)
        };
        let Some(k) = k.filter(|_| !(c.free && it.is_none())) else {
            return false;
        };
        let n = self.next();
        let mut f = Map::new();
        f.insert("t".into(), json!("cast"));
        f.insert("n".into(), num(n));
        f.insert("h".into(), json!(spell_key(c.spell.value)));
        f.insert("e".into(), json!(at.map(|x| num(centimetres(x)))));
        f.insert("d".into(), json!(c.dir.map(|x| num(ten_thousandths(x)))));
        if c.elsewhere {
            f.insert("o".into(), json!(1));
        }
        match it {
            Some(it) => {
                f.insert("it".into(), it);
            }
            None => {
                f.insert("k".into(), json!(k));
                f.extend(carried_part(c.spell.value));
            }
        }
        let sent = send(&Value::Object(f));
        if sent {
            let snapshot = token.as_deref().cloned();
            if let Some(t) = token {
                t.served = Some(n as u32);
            }
            self.paid_for(n, snapshot.as_ref(), c.free);
        }
        sent
    }

    /// `gift`: the mates a told release reached; one frame names them all.
    pub fn gift(&mut self, token: &Token, ids: &[String], ctx: &CastCtx, send: Send) -> bool {
        let Some(n) = token.served.filter(|_| ctx.counts()) else {
            return false;
        };
        let mut sent = false;
        for chunk in ids.chunks(GS_GIFT_MATES_MAX) {
            sent = send(&json!({"t": "gift", "n": n, "as": chunk})) || sent;
        }
        sent
    }

    /// `land`: this player's missile, or its blast, reached the held foe `gs` in a cell or a building. One frame
    /// names every foe a release reached: the driver calls [`MagicHost::flush`] once the engine's call returns.
    pub fn land(
        &mut self,
        spell: &Spell,
        gs: Option<i64>,
        token: Option<&Token>,
        ctx: &CastCtx,
        send: Send,
    ) -> bool {
        let far = spell.range().is_some_and(|r| r == 2.0 || r == 4.0);
        let Some(gs) = gs.filter(|_| ctx.led_room() && far) else {
            return false;
        };
        if self.used_of(token, spell.value).is_none() && book_place(ctx.book, spell).is_none() {
            return false;
        }
        // a missile of gifts was told as it left: it is not told again, and lands on no foe
        let Some(token) = token else {
            return self.landed(spell.value, spell.at, None, &[gs], ctx, send);
        };
        if token.served.is_some() {
            return true;
        }
        let r = self.reached.entry(token.id).or_insert_with(|| Reach {
            spell: spell.value.clone(),
            at: spell.at,
            token: token.clone(),
            on: Vec::new(),
        });
        if !r.on.contains(&gs) && r.on.len() < GS_CAST_ON_MAX {
            r.on.push(gs);
        }
        true
    }

    /// The releases whose reach was gathered go up, one frame each.
    pub fn flush(&mut self, ctx: &CastCtx, send: Send) {
        for (_, r) in std::mem::take(&mut self.reached) {
            self.landed(&r.spell, r.at, Some(&r.token), &r.on, ctx, send);
        }
    }

    fn landed(
        &mut self,
        spell: &Value,
        at: Option<usize>,
        token: Option<&Token>,
        on: &[i64],
        ctx: &CastCtx,
        send: Send,
    ) -> bool {
        let it = self.used_of(token, spell);
        let s = Spell {
            value: spell,
            at,
            gift_only: false,
        };
        let k = if it.is_some() {
            Some(0)
        } else {
            Self::place(ctx.book, &s)
        };
        let Some(k) = k.filter(|_| !on.is_empty()) else {
            return false;
        };
        let n = self.next();
        let mut f = Map::new();
        f.insert("t".into(), json!("cast"));
        f.insert("n".into(), num(n));
        f.insert("h".into(), json!(spell_key(spell)));
        f.insert("d".into(), json!([0, 0, 1]));
        f.insert("on".into(), json!(on));
        let item = it.is_some();
        match it {
            Some(it) => {
                f.insert("it".into(), it);
            }
            None => {
                f.insert("k".into(), json!(k));
                f.extend(carried_part(spell));
            }
        }
        let sent = send(&Value::Object(f));
        if sent && token.is_some() {
            self.paid_for(n, token, item);
        }
        sent
    }

    /// `raise`: a Resurrect cast at a fallen mate's body, wherever the server counts this player.
    pub fn raise(
        &mut self,
        spell: &Spell,
        eye: [f64; 3],
        dir: [f64; 3],
        ctx: &CastCtx,
        send: Send,
    ) -> bool {
        let Some(k) = Self::place(ctx.book, spell).filter(|_| ctx.live && ctx.mode.roomed()) else {
            return false;
        };
        let n = self.next();
        let mut f = Map::new();
        f.insert("t".into(), json!("cast"));
        f.insert("n".into(), num(n));
        f.insert("k".into(), json!(k));
        f.insert("h".into(), json!(spell_key(spell.value)));
        f.insert("e".into(), json!(eye.map(|x| num(centimetres(x)))));
        f.insert("d".into(), json!(dir.map(|x| num(ten_thousandths(x)))));
        f.insert("o".into(), json!(1));
        f.insert("rz".into(), json!(1));
        f.extend(carried_part(spell.value));
        send(&Value::Object(f))
    }

    /// `ally`: a gift to the mate `id` under the crosshair; the eye is told only where the room's frame is known.
    pub fn ally(
        &mut self,
        spell: &Spell,
        eye: [f64; 3],
        dir: [f64; 3],
        id: &str,
        ctx: &CastCtx,
        send: Send,
    ) -> bool {
        let Some(k) = Self::place(ctx.book, spell).filter(|_| ctx.counts()) else {
            return false;
        };
        let at = ctx.in_room(eye);
        let n = self.next();
        let mut f = Map::new();
        f.insert("t".into(), json!("cast"));
        f.insert("n".into(), num(n));
        f.insert("k".into(), json!(k));
        f.insert("h".into(), json!(spell_key(spell.value)));
        if let Some(at) = at {
            f.insert("e".into(), json!(at.map(|x| num(centimetres(x)))));
        }
        f.insert("d".into(), json!(dir.map(|x| num(ten_thousandths(x)))));
        f.insert("a".into(), json!(id));
        f.extend(carried_part(spell.value));
        send(&Value::Object(f))
    }

    /// An `fx` frame: a round the server ran on what a foe's spell left on this player.
    pub fn rounds(&self, frame: &Value, live: bool) -> Option<MagicEvent> {
        (live && read_down(frame) == Some(true)).then(|| MagicEvent::Rounds(read_fx(frame)))
    }

    /// A `gain` frame: what this player's spell took from a foe, landed once; none for a player dead since.
    pub fn gain(&self, frame: &Value, health: f64) -> Option<MagicEvent> {
        if health.is_nan() || health <= 0.0 || read_down(frame) != Some(true) {
            return None;
        }
        let n = |k: &str| frame.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let r = frame.get("r").and_then(Value::as_str).map(str::to_string);
        Some(MagicEvent::Gain {
            h: n("h"),
            f: n("f"),
            m: n("m"),
            r,
            rn: n("rn"),
        })
    }

    /// A `spell` frame: the server's word on this player's cast. What the page took for it is set right by the
    /// difference (`magicka` and its most; NaN for a pool the entity lacks). Whether it was read.
    pub fn verdict(
        &mut self,
        frame: &Value,
        magicka: &mut f64,
        max_magicka: f64,
    ) -> (bool, Option<MagicEvent>) {
        if read_down(frame) != Some(true) {
            return (false, None);
        }
        let n = frame.get("n").and_then(Value::as_f64).unwrap_or(0.0) as u32;
        let c = frame.get("c").and_then(Value::as_f64).unwrap_or(0.0);
        let no = frame.get("no").and_then(Value::as_f64) == Some(1.0);
        self.seen = n;
        if let Some(paid) = self.costs.shift_remove(&n) {
            let owed = (if no { 0.0 } else { c }) - paid;
            if owed != 0.0 {
                let most = if max_magicka.is_nan() {
                    f64::INFINITY
                } else {
                    max_magicka
                };
                let had = if magicka.is_nan() { 0.0 } else { *magicka };
                *magicka = (had - owed).min(most).max(0.0);
            }
        }
        (true, no.then_some(MagicEvent::Refused))
    }

    /// A new welcome: no cast of the last room waits.
    pub fn welcome(&mut self) -> MagicEvent {
        self.costs.clear();
        self.seen = 0;
        MagicEvent::ClearLingering
    }

    /// The door closes: the engine casts as it always has, from now on.
    pub fn stop(&mut self) -> [MagicEvent; 2] {
        self.costs.clear();
        self.open = false;
        [MagicEvent::ClearLingering, MagicEvent::CastsOff]
    }
}
