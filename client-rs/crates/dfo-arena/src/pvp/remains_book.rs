//! The room's remains on my side (src/net/wild/wildRemains.js `createWildRemains`): the room's `ri` chunks become ground
//! piles in the pool I stand in, a take the loot window makes off one is lifted back out of my pack and asked of the room
//! (`take`), and the room's answer (`got`, `no`, `cr`, `rm`, `gone`) settles it. A take is never a copy: the pile stands
//! as the room holds it less my takes in flight.
//!
//! The pile pool, the pack and the items are the host's: the book holds handles and asks the host through
//! `RemainsHost`, the methods the JS calls on them. The book never decides what a take gets: the room grants it.

use serde_json::{json, Value};

use super::js::{is_int, is_safe_int, max, truthy};
use super::remains::WILD_REMAINS_ITEMS_MAX;

/// An item the host holds (a pile's piece, a pack's), by handle.
pub type ItemId = u64;
/// A pile the host's pool stood, by handle.
pub type PileId = u64;
/// A dropped-loot pool (the street's, a building's, a dungeon's), by handle.
pub type PoolId = u64;

/// The item law's one count for a coin pile (src/systems/item/itemLaw.js `GOLD_INT_MAX`).
// shortcut: private copy of src/systems/item/itemLaw.js:GOLD_INT_MAX (owned by the rules-item port), dedupe at merge.
pub const GOLD_INT_MAX: f64 = 2_147_483_647.0;

/// What a remains pile wears (the JS sets `pile.wild` and `pile.label` on the pile it stood).
#[derive(Debug, Clone, PartialEq)]
pub struct PileTag {
    /// The remains' id.
    pub r: String,
    /// The fallen's name, as the room said it.
    pub name: Value,
    /// A remains of mine.
    pub mine: bool,
    /// The plaque's name (`WILD_TEXT.mine` or `WILD_TEXT.remainsName`).
    pub label: String,
}

/// `WILD_TEXT.mine` and `WILD_TEXT.remainsName` (`src/systems/wild/wildZone.js`), over any JS value as a name.
fn label_of(mine: bool, nm: &Value) -> String {
    if mine {
        return crate::wild::text::MINE.into();
    }
    match nm {
        Value::String(s) if !s.is_empty() => format!("{s}'s remains"),
        v if truthy(Some(v)) => format!("{}'s remains", super::js::js_string(v)),
        _ => "Remains".into(),
    }
}

/// Everything the book touches that is the host's (`createWildRemains`' options, and the pool's, pile's, pack's and
/// item's methods it calls).
pub trait RemainsHost {
    /// A monotonic clock, ms (`now`).
    fn now(&mut self) -> f64;
    /// A frame to the room that keeps the pile (`send`); true when it left.
    fn send(&mut self, frame: &Value, room: Option<&str>) -> bool;
    /// A room point to this scene's (`toScene`).
    fn to_scene(&mut self, p: &Value) -> [f64; 3];
    /// Is this remains mine (`mine`).
    fn mine(&mut self, rec: &RemainsRec) -> bool;
    /// May I take from this remains (`canTake`).
    fn can_take(&mut self, rec: &RemainsRec) -> bool;
    /// My account, as the relay knows it (`me`).
    fn me(&mut self) -> Option<String>;
    /// A wire record to an item (`mint([r])[0]`), or None.
    fn mint(&mut self, rec: &Value) -> Option<ItemId>;
    /// Is a record a coin pile (src/systems/inventory.js `isGoldPieces`).
    fn is_gold(&mut self, rec: &Value) -> bool;
    /// A coin pile of `n` (src/systems/inventory.js `goldStack`).
    fn gold_stack(&mut self, n: f64) -> ItemId;
    /// An item's `stackCount`, None where it has none.
    fn count(&mut self, item: ItemId) -> Option<f64>;
    /// Set an item's `stackCount`.
    fn set_count(&mut self, item: ItemId, n: f64);
    /// Is an item coin (`group === 'Currency'`).
    fn is_currency(&mut self, item: ItemId) -> bool;
    /// What `n` of an item weighs (src/systems/inventory.js `pieceKg`).
    fn piece_kg(&mut self, item: ItemId, n: f64) -> f64;
    /// What `n` of a wire record weighs (src/systems/inventory.js `pieceKg`).
    fn record_kg(&mut self, rec: &Value, n: f64) -> f64;
    /// Stand a pile of `items` at `feet` in `pool` (the pool's `seedPile`, the sack's icon, unsaved, owner 'wild'),
    /// wearing `tag`.
    fn seed_pile(&mut self, pool: PoolId, items: &[ItemId], feet: [f64; 3], tag: &PileTag) -> PileId;
    /// Take a pile down (the pool's `removePile`).
    fn remove_pile(&mut self, pool: PoolId, pile: PileId);
    /// A pile its pool let go (`pile.dead`).
    fn pile_dead(&mut self, pile: PileId) -> bool;
    /// A pile's items now (`pile.items`).
    fn pile_items(&mut self, pile: PileId) -> Vec<ItemId>;
    /// Put an item back on a pile (`pile.items.push`).
    fn pile_push(&mut self, pile: PileId, item: ItemId);
    /// Take an item off a pile (`pile.items.splice`).
    fn pile_remove(&mut self, pile: PileId, item: ItemId);
    /// My pack's items (`pack()`).
    fn pack(&mut self) -> Vec<ItemId>;
    /// Take an item out of my pack (`list.splice`).
    fn pack_remove(&mut self, item: ItemId);
    /// The pack's stack rule (src/systems/inventory.js `stacksWith`).
    fn stacks_with(&mut self, held: ItemId, item: ItemId) -> bool;
    /// Take a piece off before it leaves the pack (`unequip`).
    fn unequip(&mut self, item: ItemId);
    /// Take `n` gold back out of the purse; how much was there (`unpurse`).
    fn unpurse(&mut self, n: f64) -> f64;
    /// Add an item to my pack (src/systems/inventory.js `addItem`, which stacks).
    fn add_item(&mut self, item: ItemId);
    /// Say a line (`say`).
    fn say(&mut self, line: String);
    /// An item's name (`nameOf`).
    fn name_of(&mut self, item: ItemId) -> String;
    /// The room's collect of my piece in escrow, for the host to carry to the service (`collect`).
    fn collect(&mut self, cr: &Value, r: &str, i: &Value, rec: Option<Value>);
}

/// One piece of a pile and its place: the record `i` it stands for, and the count it stood at (`seen`'s entry).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// The record's place.
    pub i: usize,
    /// The count the pile showed.
    pub n: f64,
}

/// One remains as this book holds it (`recs`' entry).
#[derive(Debug, Clone, PartialEq)]
pub struct RemainsRec {
    /// Its id.
    pub r: String,
    /// The room that keeps it.
    pub room: Option<String>,
    /// Where it lies, the room's frame.
    pub p: Value,
    /// The fallen's name.
    pub nm: Value,
    /// The fallen's account (the order's word).
    pub os: Value,
    /// The peer that laid it.
    pub oid: Value,
    /// When it goes, by my clock.
    pub until: f64,
    /// Its records as the room holds them (None taken, or not said yet).
    pub items: Vec<Option<Value>>,
    /// The room's `end`.
    pub end: Value,
    /// Its pile, and the pool that stood it.
    pub pile: Option<(PoolId, PileId)>,
    /// The pile's pieces, in the order stood.
    pub seen: Vec<(ItemId, Seen)>,
    /// A remains of mine.
    pub mine: bool,
    /// The killer its piece is named for.
    pub wk: Option<String>,
    /// That piece's place (-1 none).
    pub wi: f64,
}

impl RemainsRec {
    fn live(&self) -> bool {
        self.items.iter().any(|x| truthy(x.as_ref()))
    }
}

/// A remains for the maps (`list`'s entry).
#[derive(Debug, Clone, PartialEq)]
pub struct RemainsMark {
    /// Its id.
    pub r: String,
    /// Where it lies.
    pub p: Value,
    /// The fallen's name.
    pub nm: Value,
    /// Mine.
    pub mine: bool,
    /// When it goes.
    pub until: f64,
}

/// A record's count (`countOf`): its `stackCount`, at least 1.
fn count_of(it: Option<&Value>) -> f64 {
    let c = it.and_then(|v| v.get("stackCount")).filter(|v| !v.is_null());
    max(1.0, c.map_or(1.0, |v| v.as_f64().unwrap_or(f64::NAN)))
}

/// The room's remains on my side (src/net/wild/wildRemains.js `createWildRemains`).
#[derive(Debug, Clone, Default)]
pub struct WildRemains {
    recs: Vec<RemainsRec>,
    rooms: Vec<String>,
    pool_now: Option<PoolId>,
    /// `${r}:${i}` -> my takes in flight, (count, weight), in the order asked.
    asked: Vec<(String, Vec<(f64, f64)>)>,
    said_ids: Vec<String>,
    collected: Vec<String>,
}

fn key(r: &str, i: impl std::fmt::Display) -> String {
    format!("{r}:{i}")
}

impl WildRemains {
    /// An empty book.
    pub fn new() -> Self {
        Self::default()
    }

    fn at(&self, r: &str) -> Option<usize> {
        self.recs.iter().position(|x| x.r == r)
    }

    /// What my takes in flight weigh (src/systems/inventory.js `claimedCarryKg`'s keeper): None once none is in flight, 0 for
    /// another entity's pack (`my_pack` false).
    pub fn claimed_kg(&self, my_pack: bool) -> Option<f64> {
        if self.asked.is_empty() {
            return None;
        }
        if !my_pack {
            return Some(0.0);
        }
        Some(self.asked.iter().flat_map(|(_, l)| l.iter()).fold(0.0, |kg, (_, w)| kg + w))
    }

    fn ask(&mut self, k: String, n: f64, kg: f64) {
        match self.asked.iter_mut().find(|(x, _)| *x == k) {
            Some((_, l)) => l.push((n, kg)),
            None => self.asked.push((k, vec![(n, kg)])),
        }
    }

    fn answered(&mut self, k: &str) {
        if let Some(at) = self.asked.iter().position(|(x, _)| x == k) {
            self.asked[at].1.remove(0);
            if self.asked[at].1.is_empty() {
                self.asked.remove(at);
            }
        }
    }

    fn in_flight(&self, r: &str, i: usize) -> f64 {
        let k = key(r, i);
        self.asked.iter().find(|(x, _)| *x == k).map_or(0.0, |(_, l)| l.iter().fold(0.0, |a, (n, _)| a + n))
    }

    /// One record minted (`mintOne`): a coin pile by its count, any other the host's mint.
    fn mint_one(h: &mut impl RemainsHost, r: &Value) -> Option<ItemId> {
        if !h.is_gold(r) {
            return h.mint(r);
        }
        let n = match r.get("stackCount") {
            None | Some(Value::Null) => 1.0,
            Some(v) => v.as_f64().unwrap_or(f64::NAN),
        };
        (is_safe_int(n) && (1.0..=GOLD_INT_MAX).contains(&n)).then(|| h.gold_stack(n))
    }

    fn unseed(h: &mut impl RemainsHost, rec: &mut RemainsRec) {
        if let Some((pool, pile)) = rec.pile.take() {
            h.remove_pile(pool, pile);
        }
        rec.seen.clear();
    }

    /// A record's pile in the pool I stand in, what is left of it less my takes in flight (`seed`).
    fn seed(&mut self, h: &mut impl RemainsHost, at: usize) {
        self.settle(h, at);
        let mut rec = self.recs[at].clone();
        Self::unseed(h, &mut rec);
        self.stand(h, &mut rec);
        self.recs[at] = rec;
    }

    fn stand(&self, h: &mut impl RemainsHost, rec: &mut RemainsRec) {
        let Some(pool) = self.pool_now else { return };
        if !rec.live() || !h.can_take(rec) {
            return;
        }
        let mut live = Vec::new();
        let mut seen = Vec::new();
        for i in 0..rec.items.len() {
            let Some(r) = rec.items[i].as_ref().filter(|r| truthy(Some(r))) else { continue };
            if i as f64 == rec.wi {
                continue; // the killer's piece is no pile's: theirs comes by itself
            }
            let n = count_of(Some(r)) - self.in_flight(&rec.r, i);
            let Some(minted) = (if n > 0.0 { Self::mint_one(h, r) } else { None }) else { continue };
            let c = max(1.0, h.count(minted).unwrap_or(1.0));
            if n != c {
                h.set_count(minted, n);
            }
            live.push(minted);
            seen.push((minted, Seen { i, n }));
        }
        if live.is_empty() {
            return;
        }
        let f0 = h.to_scene(&rec.p);
        let feet = [f0[0] + 1.8, f0[1], f0[2] + 1.2];
        let tag =
            PileTag { r: rec.r.clone(), name: rec.nm.clone(), mine: rec.mine, label: label_of(rec.mine, &rec.nm) };
        let pile = h.seed_pile(pool, &live, feet, &tag);
        rec.pile = Some((pool, pile));
        rec.seen = seen;
    }

    /// Take `n` of `item` back out of my pack: the very piece, or as much of a stack it joined (`lift`).
    fn lift(h: &mut impl RemainsHost, item: ItemId, n: f64) {
        let mut left = n;
        if h.pack().contains(&item) {
            let have = max(1.0, h.count(item).unwrap_or(1.0));
            if have <= left {
                h.unequip(item);
                h.pack_remove(item);
                left -= have;
            } else {
                h.set_count(item, have - left);
                left = 0.0;
            }
        }
        for held in h.pack().into_iter().rev() {
            if !(left > 0.0) {
                break;
            }
            if held == item || !h.stacks_with(held, item) {
                continue;
            }
            let have = max(1.0, h.count(held).unwrap_or(1.0));
            if have <= left {
                h.unequip(held);
                h.pack_remove(held);
                left -= have;
            } else {
                h.set_count(held, have - left);
                left = 0.0;
            }
        }
        if left > 0.0 && h.is_currency(item) {
            h.unpurse(left); // the window's take of coin went to the purse
        }
    }

    /// What the window took off a record's pile since the last look: lifted back out of my pack and asked of the room
    /// (`settle`).
    fn settle(&mut self, h: &mut impl RemainsHost, at: usize) {
        let Some((_, pile)) = self.recs[at].pile else { return };
        if h.pile_dead(pile) {
            return;
        }
        let r = self.recs[at].r.clone();
        let room = self.recs[at].room.clone();
        for (obj, info) in self.recs[at].seen.clone() {
            let there = h.pile_items(pile).contains(&obj);
            let cur = if there { max(0.0, h.count(obj).unwrap_or(1.0)) } else { 0.0 };
            if cur >= info.n {
                continue;
            }
            let k = info.n - cur;
            Self::lift(h, obj, k);
            let frame = json!({ "k": "take", "r": r, "i": info.i, "n": super::js::num_value(k) });
            if !h.send(&frame, room.as_deref()) {
                // the ask never left: it goes back on the pile as it was, and nothing was lost
                if info.n > 1.0 || h.count(obj).is_some() {
                    h.set_count(obj, info.n);
                }
                if !there {
                    h.pile_push(pile, obj);
                }
                continue;
            }
            let kg = h.piece_kg(obj, k);
            self.ask(key(&r, info.i), k, kg);
            let seen = &mut self.recs[at].seen;
            if let Some(s) = seen.iter_mut().find(|(o, _)| *o == obj) {
                s.1.n = cur;
            }
            if !there {
                seen.retain(|(o, _)| *o != obj);
            }
        }
    }

    /// Record `i`'s piece on the pile, in place, as the room holds it less my takes in flight (`follow`).
    fn follow(&mut self, h: &mut impl RemainsHost, at: usize, i: usize) {
        let Some((_, pile)) = self.recs[at].pile else { return };
        if h.pile_dead(pile) {
            return;
        }
        let rec = &self.recs[at];
        let want =
            rec.items.get(i).and_then(Option::as_ref).filter(|v| truthy(Some(v))).map_or(0.0, |v| count_of(Some(v)))
                - self.in_flight(&rec.r, i);
        let rec = &mut self.recs[at];
        if let Some(j) = rec.seen.iter().position(|(_, s)| s.i == i) {
            let (obj, info) = rec.seen[j];
            if want > 0.0 {
                if want != info.n {
                    h.set_count(obj, want);
                    rec.seen[j].1.n = want;
                }
            } else {
                h.pile_remove(pile, obj);
                rec.seen.remove(j);
            }
        }
        if h.pile_items(pile).is_empty() {
            Self::unseed(h, rec);
        }
    }

    /// The piece I picked off a fallen's body, asked of the room, the whole of it (`askMine`).
    fn ask_mine(&mut self, h: &mut impl RemainsHost, at: usize) {
        let rec = &self.recs[at];
        let me = h.me();
        let it = match &rec.wk {
            Some(wk) if !wk.is_empty() && Some(wk) == me.as_ref() && rec.wi >= 0.0 => {
                rec.items.get(rec.wi as usize).cloned().flatten().filter(|v| truthy(Some(v)))
            }
            _ => None,
        };
        let k = key(&rec.r, super::js::num_str(rec.wi));
        let Some(it) = it else { return };
        if self.asked.iter().any(|(x, _)| *x == k) {
            return;
        }
        let n = count_of(Some(&it));
        let frame = json!({ "k": "take", "r": rec.r, "i": super::js::num_value(rec.wi), "n": super::js::num_value(n) });
        let room = rec.room.clone();
        if h.send(&frame, room.as_deref()) {
            let kg = h.record_kg(&it, n);
            self.ask(k, n, kg);
        }
    }

    /// The remains I may see now, for the maps (`list`).
    pub fn list(&self) -> Vec<RemainsMark> {
        self.recs
            .iter()
            .filter(|r| r.live())
            .map(|r| RemainsMark { r: r.r.clone(), p: r.p.clone(), nm: r.nm.clone(), mine: r.mine, until: r.until })
            .collect()
    }

    /// Has remains `r` been said in this room, ever (`has`)?
    pub fn has(&self, r: &str) -> bool {
        self.at(r).is_some() || self.said_ids.iter().any(|x| x == r)
    }

    /// Mine, in this room (`mineHere`).
    pub fn mine_here(&self) -> Vec<RemainsMark> {
        self.list().into_iter().filter(|r| r.mine).collect()
    }

    /// Whether any remains of mine stand here (`hasMine`).
    pub fn has_mine(&self) -> bool {
        self.recs.iter().any(|r| r.mine && r.live())
    }

    /// A remains as held, by id.
    pub fn rec(&self, r: &str) -> Option<&RemainsRec> {
        self.at(r).map(|i| &self.recs[i])
    }

    /// The room I stand in changed (`setRoom`).
    pub fn set_room(&mut self, h: &mut impl RemainsHost, room: Option<&str>) {
        let keys: Vec<Option<&str>> = room.into_iter().map(Some).collect();
        self.set_rooms(h, &keys);
    }

    /// The rooms I hold now, mine and the halo's (`setRooms`): a room let go takes its piles.
    pub fn set_rooms(&mut self, h: &mut impl RemainsHost, keys: &[Option<&str>]) {
        let mut next: Vec<String> = Vec::new();
        for k in keys.iter().flatten() {
            if !next.iter().any(|x| x == k) {
                next.push((*k).to_owned());
            }
        }
        if next.len() == self.rooms.len() && next.iter().all(|k| self.rooms.contains(k)) {
            return;
        }
        self.rooms = next;
        let mut j = 0;
        while j < self.recs.len() {
            if self.recs[j].room.as_ref().is_some_and(|r| self.rooms.contains(r)) {
                j += 1;
                continue;
            }
            let mut rec = self.recs.remove(j);
            Self::unseed(h, &mut rec);
            let prefix = format!("{}:", rec.r);
            self.asked.retain(|(k, _)| !k.starts_with(&prefix));
        }
    }

    /// The host I stand in changed under the same room: the piles stood again in its pool (`setPool`).
    pub fn set_pool(&mut self, h: &mut impl RemainsHost, pool: Option<PoolId>) {
        if pool == self.pool_now {
            return;
        }
        self.pool_now = pool;
        for at in 0..self.recs.len() {
            self.seed(h, at);
        }
    }

    /// The room's word (src/net/wire.js validWildOut), `from` the room that said it, None for the one room I hold
    /// (`onWord`).
    pub fn on_word(&mut self, h: &mut impl RemainsHost, w: &Value, from: Option<Option<&str>>) {
        let from = match from {
            Some(f) => f.map(str::to_owned),
            None => (self.rooms.len() == 1).then(|| self.rooms[0].clone()),
        };
        let k = w.get("k").and_then(Value::as_str).unwrap_or("");
        let r =
            w.get("r").map(|v| v.as_str().map_or_else(|| super::js::js_string(v), str::to_owned)).unwrap_or_default();
        let ttl = super::js::num_of(w.get("ttl"));
        if k == "ri" {
            let at = match self.at(&r) {
                Some(at) => at,
                None => {
                    let get = |k: &str| w.get(k).cloned().unwrap_or(Value::Null);
                    let wi = super::js::num_of(w.get("wi"));
                    let mut rec = RemainsRec {
                        r: r.clone(),
                        room: from,
                        p: get("p"),
                        nm: get("nm"),
                        os: get("os"),
                        oid: get("oid"),
                        until: h.now() + ttl,
                        items: Vec::new(),
                        end: Value::from(0),
                        pile: None,
                        seen: Vec::new(),
                        mine: false,
                        wk: w.get("wk").and_then(Value::as_str).map(str::to_owned),
                        wi: if is_int(wi) { wi } else { -1.0 },
                    };
                    rec.mine = h.mine(&rec);
                    self.recs.push(rec);
                    self.recs.len() - 1
                }
            };
            let off = super::js::num_of(w.get("off"));
            let list = w.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            {
                let rec = &mut self.recs[at];
                for (k, it) in list.iter().enumerate() {
                    let place = off + k as f64;
                    if !(place < WILD_REMAINS_ITEMS_MAX as f64) || !(place >= 0.0) {
                        break;
                    }
                    let place = place as usize;
                    if rec.items.len() <= place {
                        rec.items.resize(place + 1, None);
                    }
                    rec.items[place] = (!it.is_null()).then(|| it.clone());
                }
                rec.end = w.get("end").cloned().unwrap_or(Value::Null);
            }
            let until = h.now() + ttl;
            self.recs[at].until = until;
            if !self.said_ids.contains(&r) {
                self.said_ids.push(r);
            }
            if self.said_ids.len() > 64 {
                self.said_ids.remove(0);
            }
            self.seed(h, at);
            self.ask_mine(h, at);
            return;
        }
        let at = self.at(&r);
        if k == "gone" {
            if let Some(at) = at {
                let mut rec = self.recs.remove(at);
                Self::unseed(h, &mut rec);
            }
            return;
        }
        let wi = w.get("i").cloned().unwrap_or(Value::Null);
        let i = super::js::num_of(w.get("i"));
        if k == "rm" {
            let Some(at) = at else { return };
            let ix = (is_int(i) && i >= 0.0).then_some(i as usize);
            let Some(ix) = ix.filter(|&ix| truthy(self.recs[at].items.get(ix).and_then(Option::as_ref))) else {
                return;
            };
            self.settle(h, at);
            let it = self.recs[at].items[ix].clone();
            let stack = count_of(it.as_ref());
            let n = super::js::num_of(w.get("n"));
            self.recs[at].items[ix] = if n >= stack {
                None
            } else {
                let mut o = it.unwrap_or(Value::Null);
                if let Some(m) = o.as_object_mut() {
                    m.insert("stackCount".into(), super::js::num_value(stack - n));
                }
                Some(o)
            };
            self.follow(h, at, ix);
            return;
        }
        self.answered(&key(&r, super::js::js_string(&wi)));
        let me = h.me();
        let named = |rec: &RemainsRec| i == rec.wi && rec.wk == me;
        if k == "cr" {
            // my collect: the piece the service holds in escrow is mine once the service commits it
            let mut it = None;
            if let Some(at) = at.filter(|&at| named(&self.recs[at])) {
                let rec = &mut self.recs[at];
                if i >= 0.0 {
                    if let Some(slot) = rec.items.get_mut(i as usize) {
                        it = slot.take();
                    }
                }
            }
            if !self.collected.contains(&r) {
                self.collected.push(r.clone());
                if self.collected.len() > 64 {
                    self.collected.remove(0);
                }
                h.collect(w.get("cr").unwrap_or(&Value::Null), &r, &wi, it);
            }
            return;
        }
        if k == "got" {
            if let Some(at) = at.filter(|&at| named(&self.recs[at])) {
                if i >= 0.0 {
                    if let Some(slot) = self.recs[at].items.get_mut(i as usize) {
                        *slot = None;
                    }
                }
            }
            if let Some(item) = Self::mint_one(h, w.get("it").unwrap_or(&Value::Null)) {
                h.add_item(item);
                let name = h.name_of(item);
                h.say(format!("You take {name}."));
            }
        } else if k == "no" {
            h.say("Someone took that first.".into());
        }
    }

    /// The host's frame: a pile the window took from is asked of the room; a remains whose time is up goes (`tick`).
    pub fn tick(&mut self, h: &mut impl RemainsHost) {
        let t = h.now();
        let mut at = 0;
        while at < self.recs.len() {
            if t >= self.recs[at].until {
                let mut rec = self.recs.remove(at);
                Self::unseed(h, &mut rec);
                continue;
            }
            self.ask_mine(h, at);
            let dead = match self.recs[at].pile {
                None => true,
                Some((_, pile)) => h.pile_dead(pile),
            };
            if dead {
                self.recs[at].pile = None;
                if self.pool_now.is_some() && self.recs[at].live() {
                    self.seed(h, at);
                }
            } else {
                self.settle(h, at);
            }
            at += 1;
        }
    }

    /// Every pile down: the host is going (`clear`).
    pub fn clear(&mut self, h: &mut impl RemainsHost) {
        for rec in &mut self.recs {
            Self::unseed(h, rec);
        }
        self.recs.clear();
        self.asked.clear();
        self.rooms.clear();
    }
}
