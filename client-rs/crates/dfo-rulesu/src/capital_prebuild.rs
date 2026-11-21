//! The Imperial City's prebuild posts: src/scenes/capitalPrebuild.js `createCapitalPrebuild` - what the frame tells
//! the city's worker (`want`: the slices about to be built, near and far, and the ring ahead of the traveller's
//! heading; `need`: the pieces a build waits on; `dispose`: out of reach), and whether a pixel of the city may build
//! now (`readyToBuild`, `firstReady`'s look at the build queue).
//!
//! The wanted slices' order (`prebuildWanted`), the queue plan's shape (`first_ready`), NEED_AHEAD and PREBUILD_REACH
//! are ported in dfo-hosts `land::town`; `capitalNear` in dfo-hosts `land::sweeps`; capitalSkyline.js in dfo-hosts
//! `land::skyline`. A slice's piece keys are `slice_piece_keys` here (src/world/imperialPrebuild.js sliceWork, over
//! dfo-scene's plan cells and landmark parts). The worker itself (imperialPrebuildClient.js) is the host's.

use dfo_hosts::land::sweeps::capital_near;
use dfo_hosts::land::town::{prebuild_wanted, Slice, NEED_AHEAD, PREBUILD_REACH};
use dfo_scene::makers::fabric_models::IMPERIAL_FABRIC_MODEL;
use dfo_scene::makers::imperial::{IMPERIAL_CELLS, IMPERIAL_PART_SLOT, IMPERIAL_SPAN};
use dfo_scene::makers::imperial_blocks::is_carrier;
use dfo_scene::makers::imperial_city::{imperial_cell, imperial_slice_parts, Cell};

/// imperialBlocks.js IMPERIAL_SKYLINE_MODEL: a slice's skyline model is this plus the slice.
pub const IMPERIAL_SKYLINE_MODEL: u32 = 7_100_000;
/// imperialCity.js: a landmark part's model id is 920000 + its landmark's slot * IMPERIAL_PART_SLOT + its slice; a
/// coarse part's (IC-TOWER-LOD) 940000 + the same.
const PART_BASE: u32 = 920_000;
const LOD_PART_BASE: u32 = 940_000;
/// The landmarks a far view stands coarse: the White-Gold Tower's slot and the palace's.
const LOD_SLOTS: [u32; 2] = [0, 13];

/// `imperialFarPartId`: a part as a far view stands it, the coarse one for the tower's and the palace's.
pub fn imperial_far_part_id(id: u32) -> u32 {
    match id.checked_sub(PART_BASE) {
        Some(k) if k < LOD_PART_BASE - PART_BASE && LOD_SLOTS.contains(&(k / IMPERIAL_PART_SLOT)) => LOD_PART_BASE + k,
        _ => id,
    }
}

/// A row or column in base 36, two digits.
fn b36(n: i32) -> String {
    let d = |v: i32| char::from_digit(v as u32, 36).unwrap_or('0');
    format!("{}{}", d(n / 36), d(n % 36))
}

/// `slicePieceKeys` (sliceWork's kinds as keys): a slice's pieces for a view - near, each own cell's block (`b:TESA<code>.RMB`)
/// and fabric model; far, each cell's far block but the lake's, the open shore's and the arena's, and the carrier's
/// skyline - its blocks, then its landmark parts (far: the coarse tower and palace), then its models.
pub fn slice_piece_keys(s: i32, near: bool) -> Vec<String> {
    let (sx, sy) = (s % IMPERIAL_SPAN, s / IMPERIAL_SPAN);
    let (mut blocks, mut models) = (Vec::new(), Vec::new());
    for i in 0..64 {
        let (pr, pc) = (7 - i / 8, i % 8);
        let (r, c) = (sy * 8 + pr, sx * 8 + pc);
        let cell = imperial_cell(r, c);
        let own = cell == Some(Cell::Own);
        if near {
            if own {
                blocks.push(format!("b:TESAI{}{}.RMB", b36(r), b36(c)));
                models.push(format!("m:{}", IMPERIAL_FABRIC_MODEL + (r * IMPERIAL_CELLS + c) as u32));
            }
        } else if !matches!(cell, Some(Cell::Lake | Cell::Open | Cell::Arena)) {
            blocks.push(format!("b:TESAK{}{}.RMB", b36(r), b36(c)));
            if own && is_carrier(r, c) {
                models.push(format!("m:{}", IMPERIAL_SKYLINE_MODEL + s as u32));
            }
        }
    }
    let parts =
        imperial_slice_parts(s).into_iter().map(|id| format!("m:{}", if near { id } else { imperial_far_part_id(id) }));
    blocks.into_iter().chain(parts).chain(models).collect()
}

/// How many slices' looks are kept (a slice and its view each).
pub const LOOKS_KEEP: usize = 256;

/// A post to the city's worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrebuildPost {
    /// The slices wanted, in order.
    Want(Vec<Slice>),
    /// The pieces a build waits on, the first wanted first.
    Need(Vec<String>),
    /// Let the worker go, and what it held.
    Dispose,
}

/// A slice's view's pieces and how far along them every key was found had.
#[derive(Debug, Clone)]
struct Look {
    keys: Vec<String>,
    at: usize,
}

/// What the looks read of the world: the family capital's slice on a pixel, a slice's piece keys for a view, and
/// whether a piece is had (held from the worker, or the page's own).
pub struct LookIn<'a> {
    pub slice_on: &'a dyn Fn(i32, i32) -> Option<i32>,
    pub keys_of: &'a dyn Fn(i32, bool) -> Vec<String>,
    pub had: &'a dyn Fn(&str) -> bool,
    /// The traveller's pixel (capitalNear's `current`).
    pub current: Option<[i32; 2]>,
}

/// createCapitalPrebuild's state.
#[derive(Debug, Default)]
pub struct CapitalPrebuild {
    /// A worker stands (made by the sweep, let go out of reach).
    pub client: bool,
    at: Option<([i32; 2], [i32; 2])>,
    was: Option<[i32; 2]>,
    /// The way the traveller last crossed, each -1, 0 or 1.
    pub heading: Option<[i32; 2]>,
    looks: Vec<(i32, Look)>,
}

impl CapitalPrebuild {
    /// The looks kept.
    pub fn looks(&self) -> usize {
        self.looks.len()
    }

    fn let_go(&mut self, posts: &mut Vec<PrebuildPost>) {
        if self.client {
            posts.push(PrebuildPost::Dispose);
        }
        self.client = false;
        self.looks.clear();
    }

    /// `sweep`: asked a frame, acting only when the traveller's pixel or the city's centre moves - the heading taken,
    /// the worker let go out of PREBUILD_REACH, else made (once) and told the slices wanted.
    pub fn sweep(&mut self, current: Option<[i32; 2]>, centre: Option<[i32; 2]>) -> Vec<PrebuildPost> {
        let mut posts = Vec::new();
        let key = current.zip(current.and(centre));
        if key == self.at {
            return posts;
        }
        self.at = key;
        if let (Some(c), Some(w)) = (current, self.was) {
            if c != w {
                self.heading = Some([(c[0] - w[0]).signum(), (c[1] - w[1]).signum()]);
            }
        }
        self.was = current;
        let (Some(cur), Some(c)) = (current, centre) else {
            self.let_go(&mut posts);
            return posts;
        };
        if (cur[0] - c[0]).abs().max((cur[1] - c[1]).abs()) > PREBUILD_REACH {
            self.let_go(&mut posts);
            return posts;
        }
        self.client = true;
        let heading = self.heading.map(|[x, y]| (x, y));
        posts.push(PrebuildPost::Want(prebuild_wanted(cur[0], cur[1], c[0], c[1], heading)));
        posts
    }

    /// `drop`: the worker let go and the sweep's memory with it.
    pub fn drop_all(&mut self) -> Vec<PrebuildPost> {
        let mut posts = Vec::new();
        self.let_go(&mut posts);
        self.at = None;
        self.was = None;
        self.heading = None;
        posts
    }

    /// `lookOf`: the look at a pixel's view (None: no slice of the family capital), moved past every key had now.
    fn look_of(&mut self, w: &LookIn, px: i32, py: i32) -> Option<usize> {
        let s = (w.slice_on)(px, py)?;
        let near = capital_near(px, py, w.current, false);
        let id = s * 2 + i32::from(near);
        let i = match self.looks.iter().position(|(k, _)| *k == id) {
            Some(i) => i,
            None => {
                self.looks.push((id, Look { keys: (w.keys_of)(s, near), at: 0 }));
                if self.looks.len() > LOOKS_KEEP {
                    self.looks.remove(0);
                }
                self.looks.len() - 1
            }
        };
        let look = &mut self.looks[i].1;
        while look.at < look.keys.len() && (w.had)(&look.keys[look.at]) {
            look.at += 1;
        }
        Some(i)
    }

    /// `whole`: a done look looked at again from its start; false (the look back at the first key owed) when one is.
    fn whole(&mut self, w: &LookIn, i: usize) -> bool {
        let look = &mut self.looks[i].1;
        match look.keys.iter().position(|k| !(w.had)(k)) {
            Some(at) => {
                look.at = at;
                false
            }
            None => true,
        }
    }

    fn owed_into(&self, w: &LookIn, i: usize, out: &mut Vec<String>) {
        let look = &self.looks[i].1;
        out.extend(look.keys[look.at..].iter().filter(|k| !(w.had)(k)).cloned());
    }

    fn done(&mut self, w: &LookIn, i: usize, check_whole: bool) -> bool {
        let look = &self.looks[i].1;
        look.at >= look.keys.len() && (!check_whole || self.whole(w, i))
    }

    /// `readyToBuild`: whether a pixel's build makes nothing of the city on the page; when it would, the pieces it owes
    /// are asked of the worker. `alive` whether the worker still runs (none: every pixel ready).
    pub fn ready_to_build(&mut self, w: &LookIn, alive: bool, px: i32, py: i32) -> (bool, Vec<PrebuildPost>) {
        if !(self.client && alive) {
            return (true, Vec::new());
        }
        let Some(i) = self.look_of(w, px, py) else { return (true, Vec::new()) };
        if self.done(w, i, true) {
            return (true, Vec::new());
        }
        let mut owed = Vec::new();
        self.owed_into(w, i, &mut owed);
        (false, vec![PrebuildPost::Need(owed)])
    }

    /// `firstReady`: the queue's first pixel ready to build moved to its head (the order else kept), false when none
    /// is; the first NEED_AHEAD owing pixels' pieces asked, the unbuilt (`built` false) before those built behind their view.
    pub fn first_ready(
        &mut self,
        w: &LookIn,
        alive: bool,
        queue: &mut Vec<[i32; 2]>,
        built: impl Fn(i32, i32) -> bool,
    ) -> (bool, Vec<PrebuildPost>) {
        if !(self.client && alive) || queue.is_empty() {
            return (true, Vec::new());
        }
        let (mut first, mut owing) = (None, 0usize);
        let (mut holes, mut behind) = (Vec::new(), Vec::new());
        let mut i = 0;
        while i < queue.len() && (first.is_none() || owing < NEED_AHEAD) {
            let [px, py] = queue[i];
            let look = self.look_of(w, px, py);
            let ready = match look {
                None => true,
                Some(l) => self.done(w, l, first.is_none()),
            };
            if ready {
                first.get_or_insert(i);
            } else if let Some(l) = look {
                owing += 1;
                if owing <= NEED_AHEAD {
                    let out = if built(px, py) { &mut behind } else { &mut holes };
                    self.owed_into(w, l, out);
                }
            }
            i += 1;
        }
        let mut posts = Vec::new();
        if !holes.is_empty() || !behind.is_empty() {
            holes.extend(behind);
            posts.push(PrebuildPost::Need(holes));
        }
        if let Some(f) = first.filter(|&f| f > 0) {
            let p = queue.remove(f);
            queue.insert(0, p);
        }
        (first.is_some(), posts)
    }
}
