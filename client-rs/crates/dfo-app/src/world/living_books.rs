//! Port of src/scenes/livingWorld/livingBooks.js: the living world's books - what the host keeps of the trips, the
//! places and the troubles so the same answers cost less each frame, and what each thing that can change an answer
//! makes again. Every entry is a pure function of the world, a seed and the character's turns, so a kept answer equals
//! the one worked out afresh.
//!
//! The trips' memo itself (trips.js memoTrip, townTrips, wayBetween: dfo-society's `lw_trips::RoadBook`) is handed in
//! as a [`TripMemo`]; [`TripBook`] is the JS class's own part of it (the trips still asked, the trips a town's word
//! waited on, each word that waits). The places' law is dfo-society's `lw_lives::place_at`.
// shortcut: dfo-society's memo_trip does not yet call a book's `waits` hook, so only the asks the host makes through
// `TripBook::waits` are asked again by `step`; wire the hook into lw_trips when the living world host is wired.

use std::collections::HashMap;

use dfo_society::lw_lives::PlaceAt;

/// The trips still waiting on a way are asked again each frame, at most this many.
pub const PENDING_PER_FRAME: usize = 64;
/// The most places kept before the places' book starts over.
pub const PLACES_KEPT: usize = 30000;
/// A turn of these kinds names a place and a cycle: that place's entries and its town's trips are made again.
pub const PLACE_TURNS: [&str; 5] = ["spared", "fallen", "slain", "died", "killed"];
/// A turn of these kinds changes a trouble (a fight's end, a band routed): every trouble is read again.
pub const TROUBLE_TURNS: [&str; 3] = ["won", "lost", "routed"];

/// The trips' memo as the books reach into it (the JS Map the trips read and write).
pub trait TripMemo {
    type Res: Clone;
    type Town: Clone;
    fn keys(&self) -> Vec<String>;
    fn has(&self, key: &str) -> bool;
    fn delete(&mut self, key: &str);
    fn clear(&mut self);
    /// A kept town's parties made again (`kept.pass = kept.out = null` for a `town:` key).
    fn parties_again(&mut self, key: &str);
    /// trips.js memoTrip: true once answered (not undefined).
    fn ask(&mut self, res: &Self::Res, town: &Self::Town, k: f64) -> bool;
}

/// One trip still asked: its traveller, town and cycle.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked<R, T> {
    pub res: R,
    pub town: T,
    pub k: f64,
}

/// `TripBook`'s own part: the trips that answered undefined (`pending`, in the order asked), which of them a town's
/// roads' word waited on while it was asked (`watch`), and each town's word that waits (`misses`).
#[derive(Clone, Debug)]
pub struct TripBook<R, T> {
    pending: Vec<(String, Asked<R, T>)>,
    watch: Option<Vec<String>>,
    misses: HashMap<String, Vec<String>>,
}

impl<R, T> Default for TripBook<R, T> {
    fn default() -> Self {
        TripBook { pending: Vec::new(), watch: None, misses: HashMap::new() }
    }
}

impl<R: Clone, T: Clone> TripBook<R, T> {
    /// `waits(key, res, town, k)`: a trip asked that still waits on a way, remembered and noted for the word asked.
    pub fn waits(&mut self, key: &str, res: R, town: T, k: f64) {
        if !self.pending.iter().any(|(p, _)| p == key) {
            self.pending.push((key.to_string(), Asked { res, town, k }));
        }
        if let Some(w) = &mut self.watch {
            if !w.iter().any(|x| x == key) {
                w.push(key.to_string());
            }
        }
    }

    /// `set(key, value)`: an answer kept, so the trip waits no more.
    pub fn answered(&mut self, key: &str) {
        self.pending.retain(|(p, _)| p != key);
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    fn clear(&mut self) {
        self.pending.clear();
        self.misses.clear();
        self.watch = None;
    }
}

/// What a resident's place holds in a cycle (`placeOf`): who holds it (None: empty), whether the road takes its
/// holder that cycle, and the minute a hand took them.
#[derive(Clone, Debug, PartialEq)]
pub struct Place<R> {
    pub holder: Option<R>,
    pub dies: bool,
    pub hand: Option<f64>,
}

/// The character's record and the places' law (the JS `relations`, `townOfId` and the census's mint).
pub trait BooksWorld {
    type Res: Clone;
    /// lives.js turnKey(res, k).
    fn turn_key(&self, res: &Self::Res, k: f64) -> String;
    /// lives.js placeAt(res, k, turns) over the character's turns.
    fn place_at(&self, res: &Self::Res, k: f64) -> PlaceAt;
    /// census.js mintResident: the newcomer of generation `gen` in the resident's place; None where the town is not
    /// known (the resident stands).
    fn mint(&self, res: &Self::Res, gen: f64) -> Option<Self::Res>;
    /// The record's identity and its turns' version.
    fn turns_version(&self) -> (u64, f64);
    /// The turns since a version, `(kind, key)`; None for more than the record keeps.
    fn turns_since(&self, seen: f64) -> Option<Vec<(String, String)>>;
}

/// `createLivingBooks`: the places' and the fates' books and the trips' book's own part.
#[derive(Debug)]
pub struct LivingBooks<R, T, F> {
    pub book: TripBook<R, T>,
    places: HashMap<String, Place<R>>,
    pub fates: HashMap<String, F>,
    rel: Option<u64>,
    seen: f64,
}

impl<R, T, F> Default for LivingBooks<R, T, F> {
    fn default() -> Self {
        LivingBooks { book: TripBook::default(), places: HashMap::new(), fates: HashMap::new(), rel: None, seen: -1.0 }
    }
}

fn word_key(town_map_id: f64, day: f64) -> String {
    format!("{}:{}", dfo_sysb::js::to_uint32(town_map_id), dfo_sysb::js::number_to_string(day))
}

impl<R: Clone, T: Clone, F> LivingBooks<R, T, F> {
    /// `placeOf(res, k)`.
    pub fn place_of<W: BooksWorld<Res = R>>(&mut self, w: &W, res: &R, k: f64) -> Place<R> {
        let key = w.turn_key(res, k);
        if let Some(p) = self.places.get(&key) {
            return p.clone();
        }
        let pl = w.place_at(res, k);
        let holder = if pl.vacant {
            None
        } else {
            Some(match pl.holder {
                None => res.clone(),
                Some(gen) => w.mint(res, gen).unwrap_or_else(|| res.clone()),
            })
        };
        let got = Place { holder, dies: !pl.vacant && pl.dies, hand: pl.hand };
        if self.places.len() > PLACES_KEPT {
            self.places.clear();
        }
        self.places.insert(key, got.clone());
        got
    }

    /// The troubles' book cleared, and every kept town's parties made again.
    fn troubles_again<M: TripMemo>(&mut self, memo: &mut M) {
        self.fates.clear();
        for k in memo.keys() {
            if k.starts_with("town:") {
                memo.parties_again(&k);
            }
        }
    }

    /// A turn on a place (`L<town>.<slot>@<cycle>`): its entries and its town's trips go, the other towns' stand.
    /// False for a key of another shape.
    fn place_turned<M: TripMemo>(&mut self, memo: &mut M, key: &str) -> bool {
        let (Some(at), Some(dot)) = (key.find('@'), key.find('.')) else { return false };
        if !key.starts_with('L') || dot < 2 || at < dot {
            return false;
        }
        let place = format!("{}@", &key[..at]);
        let own = &key[..=dot];
        let town = format!("town:{}:", &key[1..dot]);
        self.places.retain(|k, _| !k.starts_with(&place));
        for k in memo.keys() {
            if k.starts_with(own) || k.starts_with(&town) {
                memo.delete(&k);
            }
        }
        self.book.pending.retain(|(k, _)| !k.starts_with(own));
        true
    }

    fn everything<M: TripMemo>(&mut self, memo: &mut M) {
        self.places.clear();
        self.fates.clear();
        memo.clear();
        self.book.clear();
    }

    /// `turnsFresh()`: the character's turns read; only what the new ones can change is made again. Another
    /// character's record, or more turns than the record keeps, makes everything again.
    pub fn turns_fresh<W: BooksWorld<Res = R>, M: TripMemo>(&mut self, w: &W, memo: &mut M) {
        let (r, v) = w.turns_version();
        if self.rel == Some(r) && self.seen == v {
            return;
        }
        let made = if self.rel == Some(r) { w.turns_since(self.seen) } else { None };
        self.rel = Some(r);
        self.seen = v;
        let Some(made) = made else {
            self.everything(memo);
            return;
        };
        let mut troubles = false;
        for (kind, key) in &made {
            if PLACE_TURNS.contains(&kind.as_str()) {
                if !self.place_turned(memo, key) {
                    self.everything(memo);
                    return;
                }
                troubles = true;
            } else if TROUBLE_TURNS.contains(&kind.as_str()) {
                troubles = true;
            }
        }
        if troubles {
            self.troubles_again(memo);
        }
        self.book.misses.clear();
    }

    /// `waits(town, day)`: is a town's roads' word for `day` still waiting on the trips it waited on last time? Not
    /// waiting, the asking begins and the trips it waits on are watched.
    pub fn waits<M: TripMemo>(&mut self, memo: &M, town_map_id: f64, day: f64) -> bool {
        let key = word_key(town_map_id, day);
        if let Some(miss) = self.book.misses.get(&key) {
            if !miss.iter().all(|k| memo.has(k)) {
                return true;
            }
            self.book.misses.remove(&key);
        }
        self.book.watch = Some(Vec::new());
        false
    }

    /// `wait(town, day)`: the word answered undefined; the trips it waited on kept by the town and the day.
    pub fn wait(&mut self, town_map_id: f64, day: f64) {
        let watched = self.book.watch.take().unwrap_or_default();
        self.book.misses.insert(word_key(town_map_id, day), watched);
    }

    /// `done(word)`: the word answered, nothing waits.
    pub fn done(&mut self) {
        self.book.watch = None;
    }

    /// `step()`, a frame: the trips still waiting on a way asked again, PENDING_PER_FRAME at most, each still waiting
    /// moved behind the rest so every one gets its turn. `fresh` (the memo kept to the network and the world's places)
    /// is the caller's, before this.
    pub fn step<W: BooksWorld<Res = R>, M: TripMemo<Res = R, Town = T>>(&mut self, w: &W, memo: &mut M) {
        self.turns_fresh(w, memo);
        let n = self.book.pending.len().min(PENDING_PER_FRAME);
        let mut still = Vec::new();
        for (key, e) in self.book.pending.drain(..n) {
            if !memo.ask(&e.res, &e.town, e.k) {
                still.push((key, e));
            }
        }
        self.book.pending.extend(still);
    }

    /// `warmSteps(town, day)`'s order: the noon its trips are planned at, then the towns within its visitors' reach
    /// (`near`, the town's own map id left out) - one town a step, so the caller spreads them over frames.
    pub fn warm_order<N: Clone>(day: f64, town: N, town_id: f64, near: &[(N, f64)]) -> (f64, Vec<N>) {
        let noon = day * 1440.0 + 240.0 + 720.0;
        let mut out = vec![town];
        out.extend(near.iter().filter(|(_, id)| *id != town_id).map(|(n, _)| n.clone()));
        (noon, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Memo(BTreeMap<String, bool>, Vec<String>);
    impl TripMemo for Memo {
        type Res = String;
        type Town = u32;
        fn keys(&self) -> Vec<String> {
            self.0.keys().cloned().collect()
        }
        fn has(&self, k: &str) -> bool {
            self.0.contains_key(k)
        }
        fn delete(&mut self, k: &str) {
            self.0.remove(k);
        }
        fn clear(&mut self) {
            self.0.clear();
        }
        fn parties_again(&mut self, k: &str) {
            self.1.push(k.to_string());
        }
        fn ask(&mut self, res: &String, _t: &u32, _k: f64) -> bool {
            res == "ready"
        }
    }

    struct W(f64, Option<Vec<(String, String)>>);
    impl BooksWorld for W {
        type Res = String;
        fn turn_key(&self, res: &String, k: f64) -> String {
            format!("{res}@{k}")
        }
        fn place_at(&self, _r: &String, _k: f64) -> PlaceAt {
            PlaceAt { vacant: false, holder: Some(2.0), dies: true, diced: false, since: None, hand: None }
        }
        fn mint(&self, res: &String, gen: f64) -> Option<String> {
            Some(format!("{res}~{gen}"))
        }
        fn turns_version(&self) -> (u64, f64) {
            (1, self.0)
        }
        fn turns_since(&self, _s: f64) -> Option<Vec<(String, String)>> {
            self.1.clone()
        }
    }

    #[test]
    fn a_place_turn_drops_its_town_and_the_rest_stand() {
        let mut memo = Memo::default();
        for k in ["L5.3@2", "L5.4@2", "L6.1@2", "town:5:2", "town:6:2"] {
            memo.0.insert(k.into(), true);
        }
        let mut b: LivingBooks<String, u32, ()> = LivingBooks::default();
        b.turns_fresh(&W(1.0, None), &mut memo);
        assert!(memo.0.is_empty(), "a first record makes everything again");
        for k in ["L5.3@2", "L5.4@2", "L6.1@2", "town:5:2", "town:6:2"] {
            memo.0.insert(k.into(), true);
        }
        assert_eq!(b.place_of(&W(1.0, None), &"L5.3".to_string(), 2.0).holder.as_deref(), Some("L5.3~2"));
        b.turns_fresh(&W(2.0, Some(vec![("slain".into(), "L5.3@2".into())])), &mut memo);
        assert_eq!(memo.keys(), vec!["L6.1@2", "town:6:2"]);
        assert_eq!(memo.1, vec!["town:6:2"], "a place turn reads every trouble again");
        assert!(b.places.is_empty());
    }

    #[test]
    fn a_word_waits_until_its_trips_are_kept_and_pending_rotates() {
        let mut memo = Memo::default();
        let mut b: LivingBooks<String, u32, ()> = LivingBooks::default();
        assert!(!b.waits(&memo, 9.0, 3.0));
        b.book.waits("a:1", "slow".into(), 9, 1.0);
        b.book.waits("b:1", "ready".into(), 9, 1.0);
        b.wait(9.0, 3.0);
        assert!(b.waits(&memo, 9.0, 3.0));
        memo.0.insert("a:1".into(), true);
        memo.0.insert("b:1".into(), true);
        assert!(!b.waits(&memo, 9.0, 3.0));
        b.done();
        b.turns_fresh(&W(1.0, None), &mut memo);
        assert_eq!(b.book.pending_len(), 0, "a first record clears the book");
        b.book.waits("a:1", "slow".into(), 9, 1.0);
        b.book.waits("b:1", "ready".into(), 9, 1.0);
        b.book.waits("c:1", "slow".into(), 9, 1.0);
        b.step(&W(1.0, None), &mut memo);
        let keys: Vec<_> = b.book.pending.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, vec!["a:1", "c:1"], "the answered goes, the rest wait in turn");
    }
}
