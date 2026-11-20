//! The world host's gate lanes (`src/scenes/gate/gateLanes.js`): the theatres' gate scans kept a registry generation
//! and a picture (`createTheatreGateScans`), made whole when asked or a slice at a time in the page's idle moments,
//! and the lanes that stand with the nearest of their gates (`createGateLanes`). The scanner itself is dfo-events'
//! (`TheatreGateScanner`); the host answers the registry, the picture, the open lanes and each theatre's scanner
//! through [`ScanHost`]. Each lane's omen is dfo-events' `GateOmen`, the host's to keep.
//!
//! Not ported: `groundIn` (the Dwarven Dragon's square of ground past the Bay), which reads the registry pixel by
//! pixel; `pageIdle` (the browser's idle callback) - the host calls [`TheatreGateScans::warm_slice`] in its idle time.

use std::collections::BTreeMap;

use dfo_events::gate::law::{gate_lane_of, GATE_LANES};

/// `BAY_THEATRE`: the Iliac Bay's lane.
pub const BAY_THEATRE: i64 = 0;
/// `SCAN_FORCED_SLICE_MS`: a slice the idle callback's timeout forced takes this long.
pub const SCAN_FORCED_SLICE_MS: f64 = 4.0;

/// What the scans read from the host.
pub trait ScanHost {
    type Scan: Clone;
    type Site;
    type Scanner;
    /// The place registry's generation.
    fn generation(&self) -> f64;
    /// The land picture's version.
    fn land(&self) -> f64;
    /// The theatres the registry lists.
    fn theatres(&self) -> Vec<i64>;
    /// Whether lane `t` stands (`gateLaneOpen`).
    fn open(&self, t: i64) -> bool;
    /// Theatre `t`'s scanner, fresh.
    fn scanner(&self, t: i64) -> Self::Scanner;
    /// One slice of a scanner while `more` says there is time (all of it with None); the scan once whole.
    fn step(&self, s: &mut Self::Scanner, more: Option<&mut dyn FnMut() -> bool>) -> Option<Self::Scan>;
    /// Whether a whole scan offers ground for a gate (`theatreGateAreas(s).length > 0`).
    fn has_ground(&self, s: &Self::Scan) -> bool;
    /// Gate `n`'s site in a scan (`findTheatreGateSite`).
    fn site(&self, n: f64, s: &Self::Scan) -> Option<Self::Site>;
}

/// The theatres' scans as `createTheatreGateScans` keeps them. `idle` the page has idle moments to slice them into.
pub struct TheatreGateScans<H: ScanHost> {
    gen: f64,
    ver: f64,
    scans: BTreeMap<i64, H::Scan>,
    scanners: BTreeMap<i64, H::Scanner>,
    grounds: BTreeMap<i64, bool>,
    theatres: Option<Vec<i64>>,
    /// A warm is under way: the host owes it [`warm_slice`](Self::warm_slice) calls in its idle time.
    pub warming: bool,
    pub idle: bool,
}

impl<H: ScanHost> TheatreGateScans<H> {
    pub fn new(idle: bool) -> Self {
        TheatreGateScans {
            gen: -1.0,
            ver: -1.0,
            scans: BTreeMap::new(),
            scanners: BTreeMap::new(),
            grounds: BTreeMap::new(),
            theatres: None,
            warming: false,
            idle,
        }
    }
    /// `fresh()`: everything forgotten when the registry or the picture is another.
    fn fresh(&mut self, h: &H) {
        if h.generation() != self.gen || h.land() != self.ver {
            self.gen = h.generation();
            self.ver = h.land();
            self.scans.clear();
            self.scanners.clear();
            self.grounds.clear();
            self.theatres = None;
        }
    }
    fn keep(&mut self, h: &H, t: i64, s: H::Scan) -> H::Scan {
        self.grounds.insert(t, h.has_ground(&s));
        self.scanners.remove(&t);
        self.scans.insert(t, s.clone());
        self.theatres = None;
        s
    }
    /// `wanted()`: the theatres past the Bay a gate may stand in, on a lane that stands.
    fn wanted(h: &H) -> Vec<i64> {
        h.theatres().into_iter().filter(|&t| t != BAY_THEATRE && (t as f64) < GATE_LANES && h.open(t)).collect()
    }
    /// `scanOf(t)`: a theatre's scan, made whole now if it is not yet.
    pub fn scan_of(&mut self, h: &H, t: i64) -> H::Scan {
        self.fresh(h);
        if let Some(s) = self.scans.get(&t) {
            return s.clone();
        }
        let mut sc = self.scanners.remove(&t).unwrap_or_else(|| h.scanner(t));
        let s = h.step(&mut sc, None).expect("a scan with no deadline is made whole");
        self.keep(h, t, s)
    }
    /// `warm()`: a warm begun (only where the page has idle moments).
    fn warm(&mut self) {
        if !self.warming && self.idle {
            self.warming = true;
        }
    }
    /// One idle slice of the warm: each wanted theatre's scan on while `more()`. Answers whether another slice is
    /// owed (the warm goes on); with none owed the warm is over.
    pub fn warm_slice(&mut self, h: &H, more: &mut dyn FnMut() -> bool) -> bool {
        self.fresh(h);
        for t in Self::wanted(h) {
            if self.scans.contains_key(&t) {
                continue;
            }
            let mut sc = self.scanners.remove(&t).unwrap_or_else(|| h.scanner(t));
            let s = h.step(&mut sc, Some(&mut *more));
            let whole = s.is_some();
            match s {
                Some(s) => {
                    self.keep(h, t, s);
                }
                None => {
                    self.scanners.insert(t, sc);
                }
            }
            if !whole || !more() {
                return true;
            }
        }
        self.warming = false;
        false
    }
    /// `theatres()`: the theatres past the Bay holding ground for a gate, ascending - those whose scans are whole.
    pub fn theatres(&mut self, h: &H) -> Vec<i64> {
        self.fresh(h);
        if let Some(t) = &self.theatres {
            return t.clone();
        }
        let want = Self::wanted(h);
        if !self.idle {
            for &t in &want {
                self.scan_of(h, t);
            }
        }
        let whole = want.iter().all(|t| self.grounds.contains_key(t));
        if !whole {
            self.warm();
        }
        let out: Vec<i64> = want.into_iter().filter(|t| self.grounds.get(t) == Some(&true)).collect();
        if whole {
            self.theatres = Some(out.clone());
        }
        out
    }
    /// `siteOf(n)`: lane gate `n`'s site, or None (the Bay's, or a scan not yet whole - its warm begun).
    pub fn site_of(&mut self, h: &H, n: f64) -> Option<H::Site> {
        let t = gate_lane_of(n) as i64;
        if t == BAY_THEATRE {
            return None;
        }
        self.fresh(h);
        let s = if self.idle { self.scans.get(&t).cloned() } else { Some(self.scan_of(h, t)) };
        match s {
            Some(s) => h.site(n, &s),
            None => {
                self.warm();
                None
            }
        }
    }
    /// `wholeScan(t)`: a theatre's scan if it is whole, else None with the warm begun; made now with no idle moments
    /// or for a theatre the warm does not make.
    pub fn whole_scan(&mut self, h: &H, t: i64) -> Option<H::Scan> {
        self.fresh(h);
        if let Some(s) = self.scans.get(&t) {
            return Some(s.clone());
        }
        if !self.idle || !Self::wanted(h).contains(&t) {
            return Some(self.scan_of(h, t));
        }
        self.warm();
        None
    }
}

/// `createGateLanes`'s `lanes()`: the Bay's, and each theatre with ground on a lane that stands while the relay keeps
/// the lanes. `theatres` the scans' (`scans.theatres()`, None: no scans), asked only while the lanes stand: asking
/// starts a warm the JS would not start.
pub fn gate_lanes(theatres: impl FnOnce() -> Option<Vec<i64>>, lanes_ok: bool, open: impl Fn(i64) -> bool) -> Vec<i64> {
    match lanes_ok.then(theatres).flatten() {
        Some(ts) => std::iter::once(BAY_THEATRE).chain(ts.into_iter().filter(|&t| open(t))).collect(),
        None => vec![BAY_THEATRE],
    }
}

/// `nearest(pick)`: of each lane's pick (its pixel, or None for no pick; a pick with no pixel is NaN), the index of the
/// nearest to `here` - the Bay's at 0 when the player is nowhere, every other lane's then the farthest.
pub fn nearest_lane(lanes: &[i64], picks: &[Option<(f64, f64)>], here: Option<(f64, f64)>) -> Option<usize> {
    let mut best: Option<usize> = None;
    let mut best_d = f64::INFINITY;
    for (i, (&lane, pick)) in lanes.iter().zip(picks).enumerate() {
        let Some((px, py)) = *pick else { continue };
        let d = match here {
            Some((x, y)) if px.is_finite() => crate::js::jsmath::hypot2(px - x, py - y),
            _ if lane == BAY_THEATRE => 0.0,
            _ => f64::INFINITY,
        };
        if d < best_d || best.is_none() {
            best = Some(i);
            best_d = d;
        }
    }
    best
}
