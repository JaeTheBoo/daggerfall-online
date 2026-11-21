//! The Hollow a hub's record names, found once a slot over the world's scan (src/scenes/superDungeon/sdHost.js
//! createSdHost's `hollowOf`): its site by the lane's own law (the Bay's findSdSite, a province's
//! findSdTheatreSite), its template by the slot's roll, its location built over the site.
//!
//! [`HollowMemo`] holds the memo the JS closure holds: a slot's Hollow, or that the world offers none, with the scan it
//! was found over. A lane that finds again over a new scan (`rescan`: a province's ground moves with the registry)
//! keeps what stands while its scan is made again, and finds anew once a different scan is ready. A region with no
//! town rises by the Bay's great cities (`cities(-1)`), the same on every client.
//!
//! The scan, its warming, the cities, the site's law and the location's build are the host's ([`HollowWorld`]); the
//! location is built by src/world/spawnedDungeons.js through sdHollowLocation, which is the world's builder.

use std::rc::Rc;

use dfo_events::super_dungeon::site::{pick_sd_template, SdPlace, SdSite};

/// A hub's record: its slot and region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdRec {
    pub s: f64,
    pub r: f64,
}

/// A slot's Hollow: its site, its location and its index key (`px,py`).
#[derive(Clone, Debug, PartialEq)]
pub struct Hollow<L> {
    pub s: f64,
    pub site: SdSite,
    pub loc: L,
    pub key: String,
}

/// The site's law: the record (its region perhaps -1), the scan and the cities.
pub type FindSite<'a, S> = dyn FnMut(SdRec, &S, &[SdPlace]) -> Option<SdSite> + 'a;

/// What the host answers the find.
pub struct HollowWorld<'a, S, L> {
    /// The world's scan, None while it is not ready. A new scan is a new `Rc` (the JS compares it by identity).
    pub scan: &'a mut dyn FnMut() -> Option<Rc<S>>,
    /// Starts the scan's build.
    pub warm_scan: &'a mut dyn FnMut(),
    /// The cities a region's Hollow may rise by (-1 the Bay's great cities).
    pub cities: &'a mut dyn FnMut(f64) -> Vec<SdPlace>,
    /// The site's law over the record (its region perhaps -1), the scan and the cities, on dry ground.
    pub find_site: &'a mut FindSite<'a, S>,
    /// How many templates there are.
    pub templates: &'a mut dyn FnMut() -> usize,
    /// sdHollowLocation over the record, the site and the template picked (its index), with the site's `where`.
    pub locate: &'a mut dyn FnMut(SdRec, &SdSite, usize) -> Option<L>,
}

enum Memo<S, L> {
    None { s: f64, sc: Rc<S> },
    Found { hollow: Box<Hollow<L>>, sc: Rc<S> },
}

impl<S, L> Memo<S, L> {
    fn s(&self) -> f64 {
        match self {
            Memo::None { s, .. } => *s,
            Memo::Found { hollow, .. } => hollow.s,
        }
    }
    fn sc(&self) -> &Rc<S> {
        match self {
            Memo::None { sc, .. } | Memo::Found { sc, .. } => sc,
        }
    }
    fn hollow(&self) -> Option<&Hollow<L>> {
        match self {
            Memo::None { .. } => None,
            Memo::Found { hollow, .. } => Some(hollow),
        }
    }
}

/// The memo of `hollowOf`, one per host.
pub struct HollowMemo<S, L> {
    memo: Option<Memo<S, L>>,
    rescan: bool,
}

impl<S, L> HollowMemo<S, L> {
    pub fn new(rescan: bool) -> Self {
        Self { memo: None, rescan }
    }

    /// hollowOf: the Hollow `rec` names, None for no record (or slot 0), while the scan is not ready (it is warmed), or
    /// where the world offers none.
    pub fn hollow_of(&mut self, rec: Option<SdRec>, w: &mut HollowWorld<'_, S, L>) -> Option<&Hollow<L>> {
        let r = rec?;
        if r.s == 0.0 || r.s.is_nan() {
            return None;
        }
        let same_slot = self.memo.as_ref().is_some_and(|m| m.s() == r.s);
        if same_slot && !self.rescan {
            return self.memo.as_ref().and_then(Memo::hollow);
        }
        let sc = (w.scan)();
        if self.rescan && same_slot && sc.as_ref().is_some_and(|sc| Rc::ptr_eq(sc, self.memo.as_ref().unwrap().sc())) {
            return self.memo.as_ref().and_then(Memo::hollow);
        }
        let Some(sc) = sc else {
            if self.rescan && same_slot && self.memo.as_ref().is_some_and(|m| m.hollow().is_some()) {
                return self.memo.as_ref().and_then(Memo::hollow);
            }
            (w.warm_scan)();
            return None;
        };
        let mut at = r;
        let mut near = (w.cities)(r.r);
        if near.is_empty() && r.r >= 0.0 {
            at = SdRec { r: -1.0, ..r };
            near = (w.cities)(-1.0);
        }
        let site = (w.find_site)(at, &sc, &near);
        let template = site.as_ref().and_then(|_| pick_sd_template(r.s, (w.templates)()));
        let loc = match (&site, template) {
            (Some(site), Some(t)) => (w.locate)(r, site, t),
            _ => None,
        };
        self.memo = Some(match (site, loc) {
            (Some(site), Some(loc)) => {
                let key = format!("{},{}", dfo_js::num_str(site.px), dfo_js::num_str(site.py));
                Memo::Found { hollow: Box::new(Hollow { s: r.s, site, loc, key }), sc }
            }
            _ => Memo::None { s: r.s, sc },
        });
        self.memo.as_ref().and_then(Memo::hollow)
    }
}
