//! `src/scenes/eventTheatres.js` `createEventTheatres`: the theatres past the Bay a site-bound world event stands in,
//! each theatre's gate scan warmed one at a time in the page's idle moments. A scan is warm under the stamp it was made
//! under (the registry's generation, the land's version and the scans object's identity); a new stamp is a new scan to
//! warm. With no idle queue a theatre is scanned where it is asked.
//!
//! The JS hands `drain` to `requestIdleCallback`; here the host calls [`EventTheatres::drain`] in an idle moment
//! while [`EventTheatres::busy`] says one is owed.

use dfo_trades::pass::world::SITE_EVENT_LANES;

/// `PROVINCE_EVENT_LANES`: SITE_EVENT_LANES less the Bay's.
pub fn province_event_lanes() -> impl Iterator<Item = i64> {
    SITE_EVENT_LANES.into_iter().filter(|l| *l > 0)
}

/// The gate's theatre scans (src/scenes/gate/gateLanes.js `TheatreGateScans`), as the events ask them.
pub trait TheatreScans {
    type Scan;
    /// The scans object's identity: a new one (a new world host) is a new stamp.
    fn id(&self) -> u64;
    /// `scanOf(t)`: the theatre's scan, made now if it must be; an error is the JS's throw.
    fn scan_of(&mut self, t: i64) -> Result<Option<Self::Scan>, String>;
    /// `wholeScan(t)`, where the scans slice a theatre's walk themselves; None where they have no such method.
    fn whole_scan(&mut self, _t: i64) -> Option<Result<Option<Self::Scan>, String>> {
        None
    }
}

/// What the stamp reads each time: the registry's generation and the land's version.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stamp {
    pub generation: f64,
    pub land: f64,
}

/// `createEventTheatres`' state.
#[derive(Clone, Debug, Default)]
pub struct EventTheatres {
    idle: bool,
    warm: Vec<(i64, String)>,
    owed: Vec<i64>,
    busy: bool,
}

fn stamp_of(s: Stamp, id: u64) -> String {
    format!("{}:{}:{id}", dfo_js::num_str(s.generation), dfo_js::num_str(s.land))
}

impl EventTheatres {
    /// `idle`: whether the page has an idle queue.
    pub fn new(idle: bool) -> Self {
        EventTheatres { idle, ..Default::default() }
    }

    /// Whether a drain is owed an idle moment.
    pub fn busy(&self) -> bool {
        self.busy
    }

    fn warm_is(&self, t: i64, stamp: &str) -> bool {
        self.warm.iter().any(|(k, s)| *k == t && s == stamp)
    }
    fn set_warm(&mut self, t: i64, stamp: String) {
        match self.warm.iter_mut().find(|(k, _)| *k == t) {
            Some(w) => w.1 = stamp,
            None => self.warm.push((t, stamp)),
        }
    }

    /// One theatre's scan made in an idle moment, then the next one owed.
    pub fn drain<S>(&mut self, scans: Option<&mut dyn TheatreScans<Scan = S>>, st: Stamp) {
        self.busy = false;
        let (Some(t), Some(sc)) = (self.owed.first().copied(), scans) else {
            self.owed.clear();
            return;
        };
        let got = match sc.whole_scan(t) {
            Some(r) => r,
            None => sc.scan_of(t),
        };
        match got {
            Ok(Some(_)) => {
                self.owed.retain(|o| *o != t);
                self.set_warm(t, stamp_of(st, sc.id()));
            }
            Ok(None) => {}
            Err(_) => self.owed.retain(|o| *o != t),
        }
        if !self.owed.is_empty() && self.idle {
            self.busy = true;
        }
    }

    /// `scanOf(t)`: the theatre's scan once warm, else None (asking warms it).
    pub fn scan_of<S>(
        &mut self,
        scans: Option<&mut dyn TheatreScans<Scan = S>>,
        st: Stamp,
        t: i64,
    ) -> Result<Option<S>, String> {
        let Some(sc) = scans else { return Ok(None) };
        if !province_event_lanes().any(|l| l == t) {
            return Ok(None);
        }
        let stamp = stamp_of(st, sc.id());
        if self.warm_is(t, &stamp) {
            return sc.scan_of(t);
        }
        if !self.idle {
            let s = sc.scan_of(t)?;
            self.set_warm(t, stamp);
            return Ok(s);
        }
        if !self.owed.contains(&t) {
            self.owed.push(t);
        }
        self.busy = true;
        Ok(None)
    }

    /// `ready(t)`: whether the theatre's scan is warm; `scans_id` the scans object's identity, None with none.
    pub fn ready(&self, scans_id: Option<u64>, st: Stamp, t: i64) -> bool {
        scans_id.is_some_and(|id| self.warm_is(t, &stamp_of(st, id)))
    }

    /// `warmLanes()`: the lanes past the Bay with their scans, warm ones only (asking warms the rest).
    pub fn warm_lanes<S>(
        &mut self,
        mut scans: Option<&mut dyn TheatreScans<Scan = S>>,
        st: Stamp,
    ) -> Result<Vec<(i64, S)>, String> {
        let mut out = Vec::new();
        for t in province_event_lanes() {
            let s = match scans.as_mut() {
                Some(sc) => self.scan_of(Some(&mut **sc), st, t)?,
                None => None,
            };
            if let Some(s) = s {
                out.push((t, s));
            }
        }
        Ok(out)
    }
}
