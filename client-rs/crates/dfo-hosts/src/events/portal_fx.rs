//! The violet portal a companion steps out of (src/scenes/portalFx.js): a vortex painted in code, standing a step behind
//! the body as seen from the eye, tearing open with a little overshoot, held, then sealing. A wearer's portal skin
//! (portal_skins.rs) swaps the vortex and stands its pieces about it. The set answers each portal's billboard and the
//! cast's sound; the app draws the billboards with the pool's flats (self-lit, no shadow).

use super::portal_skins::{clamp01, dress_place, portal_skin_of, u8c, Frame, Skin};
use dfo_audio::cues::{Clip, Cue, Opts3d};
use std::f64::consts::PI;

pub const PORTAL_ARCHIVE: &str = "fxportal";
pub const PORTAL_FRAMES: u32 = 12;
pub const PORTAL_FPS: f64 = 14.0;
pub const PORTAL_TEX: [u32; 2] = [48, 72];
/// Its size at full open (m): a person's height and more.
pub const PORTAL_SIZE: [f64; 2] = [1.6, 2.5];
/// How long it opens, holds and closes (ms); a short one's hold.
pub const PORTAL_OPEN_MS: f64 = 360.0;
pub const PORTAL_HOLD_MS: f64 = 700.0;
pub const PORTAL_CLOSE_MS: f64 = 420.0;
pub const PORTAL_SHORT_HOLD_MS: f64 = 260.0;
/// How far behind the body (from the eye) it stands.
pub const PORTAL_BACK: f64 = 0.35;
/// The magic school's cast (DAGGER.SND's sound ID).
pub const PORTAL_SOUND: u32 = 349;
/// The least time between two portal sounds of one set (ms): the party's portals ring once.
pub const PORTAL_SOUND_GAP_MS: f64 = 1500.0;

/// portalFrame: frame `k` of `n` of the vortex, RGBA rows from the bottom up.
pub fn portal_frame(k: u32, n: u32, w: u32, h: u32) -> Frame {
    let mut out = vec![0u8; (w * h * 4) as usize];
    let phase = (k as f64 / n as f64) * PI * 2.0;
    for y in 0..h {
        for x in 0..w {
            let u = ((x as f64 + 0.5) / w as f64) * 2.0 - 1.0;
            let v = ((y as f64 + 0.5) / h as f64) * 2.0 - 1.0;
            let r = u.hypot(v);
            if r > 1.0 {
                continue;
            }
            let o = ((y * w + x) * 4) as usize;
            let a = v.atan2(u);
            let arms = 0.5 + 0.5 * (a * 3.0 + r * 9.0 - phase * 2.0).sin();
            let rim = clamp01((r - 0.78) / 0.14) * (1.0 - clamp01((r - 0.94) / 0.06));
            let core = clamp01(1.0 - r / 0.32);
            let swirl = clamp01(arms * (0.35 + 0.65 * r));
            let flick = 0.85 + 0.15 * (a * 7.0 + phase * 3.0).sin();
            let rr = (40.0 + 120.0 * swirl + 215.0 * rim * flick) * (1.0 - 0.65 * core);
            let gg = (14.0 + 70.0 * swirl + 190.0 * rim * flick) * (1.0 - 0.75 * core);
            let bb = (80.0 + 150.0 * swirl + 175.0 * rim * flick) * (1.0 - 0.45 * core);
            out[o] = u8c(rr);
            out[o + 1] = u8c(gg);
            out[o + 2] = u8c(bb);
            out[o + 3] =
                u8c((255.0 * clamp01(0.55 + 0.45 * swirl.max(rim) + 0.25 * core) * clamp01((1.0 - r) / 0.05)).round());
        }
    }
    Frame { width: w, height: h, colors: out }
}

/// A portal's timing: a short one, or a hold of its own (a Portal Stone's).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct When {
    pub short: bool,
    pub hold_ms: Option<f64>,
}

fn hold_of(w: When) -> f64 {
    match w.hold_ms.filter(|h| h.is_finite()) {
        Some(h) => h.max(0.0),
        None if w.short => PORTAL_SHORT_HOLD_MS,
        None => PORTAL_HOLD_MS,
    }
}

/// portalOpenAt: how open a portal stands `t` ms into its life (0 shut .. 1 wide, a touch over while it tears), and
/// whether it is done.
pub fn portal_open_at(t: f64, w: When) -> (f64, bool) {
    let hold = hold_of(w);
    let c = (t - PORTAL_OPEN_MS - hold) / PORTAL_CLOSE_MS;
    let x = t / PORTAL_OPEN_MS;
    let open = if t < 0.0 {
        0.0
    } else if t < PORTAL_OPEN_MS {
        (1.0 - (1.0 - x).powi(3) * (1.0 - 0.4 * x) + 0.06 * (x * PI).sin()).min(1.06)
    } else if t < PORTAL_OPEN_MS + hold {
        1.0
    } else if c >= 1.0 {
        0.0
    } else {
        1.0 - c * c
    };
    (open, c >= 1.0)
}

/// portalLife: a portal's whole life (ms).
pub fn portal_life(w: When) -> f64 {
    PORTAL_OPEN_MS + hold_of(w) + PORTAL_CLOSE_MS
}

/// portalBasis: the camera's level basis at a portal, `right` across it as the billboards face and `back` away from
/// the eye. Read off the frame's view matrix (column-major, `view[0]` and `view[8]`), else the line from `eye` to
/// `mid`, else world X.
pub fn portal_basis(view: Option<&[f64; 16]>, eye: Option<[f64; 3]>, mid: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let (mut rx, mut rz) = (1.0, 0.0);
    if let Some(v) = view {
        rx = -v[0];
        rz = -v[8];
    } else if let Some(e) = eye {
        rx = mid[2] - e[2];
        rz = e[0] - mid[0];
    }
    let l = (rx * rx + rz * rz).sqrt();
    if l > 1e-6 {
        rx /= l;
        rz /= l;
    } else {
        (rx, rz) = (1.0, 0.0);
    }
    ([rx, 0.0, rz], [-rz, 0.0, rx])
}

/// One billboard the set draws: its archive and record, its feet, its size (a negative width mirrors it) and its
/// alpha (the conceal mode 3 fade).
#[derive(Clone, Debug, PartialEq)]
pub struct PortalBoard {
    pub archive: &'static str,
    pub record: u32,
    pub origin: [f64; 3],
    pub size: [f64; 2],
    pub alpha: f64,
}

/// A burst the app plays through the player-door's kill effects (src/render/killFx.js recipe): at a portal's foot.
#[derive(Clone, Debug, PartialEq)]
pub struct Burst {
    pub recipe: &'static str,
    pub at: [f64; 3],
    pub dir: [f64; 2],
}

struct Portal {
    at: f64,
    feet: [f64; 3],
    when: When,
    life: f64,
    fixed: bool,
    origin: [f64; 3],
    look: Option<&'static Skin>,
    breath: f64,
    id: u64,
}

/// A portal's handle, for [`PortalSet::remove`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortalId(u64);

/// Options to [`PortalSet::open`].
#[derive(Clone, Copy, Debug, Default)]
pub struct OpenOpts<'a> {
    pub when: When,
    pub quiet: bool,
    pub fixed: bool,
    pub skin: Option<&'a str>,
}

/// createPortalSet: a pool's portals. Times are ms on the app's clock.
#[derive(Default)]
pub struct PortalSet {
    list: Vec<Portal>,
    eye: Option<[f64; 3]>,
    sound_at: Option<f64>,
    next: u64,
}

impl PortalSet {
    /// open: a portal at `feet`, now. Answers its handle, the cues (its sound) and the burst it tears open in.
    pub fn open(&mut self, now: f64, feet: [f64; 3], o: OpenOpts) -> (PortalId, Vec<Cue>, Option<Burst>) {
        let look = portal_skin_of(o.skin);
        let at = [feet[0], feet[1] - 0.05, feet[2]];
        let when = When { short: o.when.short, hold_ms: o.when.hold_ms.filter(|h| h.is_finite()) };
        self.next += 1;
        let id = self.next;
        self.list.push(Portal {
            at: now,
            feet: at,
            when,
            life: portal_life(when),
            fixed: o.fixed,
            origin: at,
            look,
            breath: 0.0,
            id,
        });
        let burst =
            look.map(|l| Burst { recipe: l.open, at: [at[0], at[1] + 0.05, at[2]], dir: self.facing(None, at) });
        let mut cues = Vec::new();
        let gap_ok = |s: Option<f64>| s.is_none_or(|s| now - s >= PORTAL_SOUND_GAP_MS);
        let opts = Opts3d { max_distance: Some(24.0), ..Default::default() };
        if !o.quiet && gap_ok(self.sound_at) {
            self.sound_at = Some(now);
            let clip = look.map_or(Clip::Index(PORTAL_SOUND), |l| Clip::key(l.sound));
            cues.push(Cue::Play3d { clip, pos: at, volume: 0.9, opts });
        }
        (PortalId(id), cues, burst)
    }

    fn basis_at(&self, view: Option<&[f64; 16]>, foot: [f64; 3]) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let mid = [foot[0], foot[1] + PORTAL_SIZE[1] * 0.5, foot[2]];
        let (r, b) = portal_basis(view, self.eye, mid);
        (r, b, mid)
    }
    fn facing(&self, view: Option<&[f64; 16]>, foot: [f64; 3]) -> [f64; 2] {
        let (_, b, _) = self.basis_at(view, foot);
        [b[0], b[2]]
    }

    /// tick: one frame at `now`: each portal's billboard and its pieces, the closed ones dropped, and the breaths a
    /// skin gives while it stands. `view_eye` the camera, `view` the frame's view matrix.
    pub fn tick(
        &mut self,
        now: f64,
        view_eye: Option<[f64; 3]>,
        view: Option<&[f64; 16]>,
    ) -> (Vec<PortalBoard>, Vec<Burst>) {
        if view_eye.is_some() {
            self.eye = view_eye;
        }
        let (mut boards, mut bursts) = (Vec::new(), Vec::new());
        self.list.retain(|p| !portal_open_at(now - p.at, p.when).1);
        for i in 0..self.list.len() {
            let age = now - self.list[i].at;
            let (k, _) = portal_open_at(age, self.list[i].when);
            let w = PORTAL_SIZE[0] * (k * 1.25 - 0.1).clamp(0.04, 1.0);
            let hgt = PORTAL_SIZE[1] * (0.35 + k * 0.7).clamp(0.12, 1.06);
            let eye = self.eye;
            let p = &mut self.list[i];
            if p.fixed {
                p.origin[0] = p.feet[0];
                p.origin[2] = p.feet[2];
            } else if let Some(e) = eye {
                let (dx, dz) = (p.feet[0] - e[0], p.feet[2] - e[2]);
                let l = (dx * dx + dz * dz).sqrt();
                let l = if l == 0.0 { 1.0 } else { l };
                p.origin[0] = p.feet[0] + (dx / l) * PORTAL_BACK;
                p.origin[2] = p.feet[2] + (dz / l) * PORTAL_BACK;
            }
            p.origin[1] = p.feet[1] + (PORTAL_SIZE[1] - hgt) * 0.5;
            let frames = |fps: f64, n: u32, plus: f64| ((age / 1000.0 + plus) * fps).floor() as u32 % n;
            let Some(look) = p.look else {
                boards.push(PortalBoard {
                    archive: PORTAL_ARCHIVE,
                    record: frames(PORTAL_FPS, PORTAL_FRAMES, 0.0),
                    origin: p.origin,
                    size: [w, hgt],
                    alpha: clamp01(k * 1.15),
                });
                continue;
            };
            boards.push(PortalBoard {
                archive: look.archive,
                record: frames(look.fps, look.frames, 0.0),
                origin: p.origin,
                size: [w, hgt],
                alpha: clamp01(k * 1.15),
            });
            let (origin, life, breath) = (p.origin, p.life, p.breath);
            let (right, back, mid) = self.basis_at(view, origin);
            let arch_mid = [mid[0] + back[0] * 0.08, mid[1], mid[2] + back[2] * 0.08];
            let closing = age > life - PORTAL_CLOSE_MS;
            for d in look.dress {
                let centre = if d.place == super::portal_skins::Place::Arch { arch_mid } else { mid };
                for j in 0..d.count {
                    let pl = dress_place(d, j, age / 1000.0, k, centre, right, closing);
                    let phase = (j as f64 * 0.37) % 1.0;
                    boards.push(PortalBoard {
                        archive: d.archive,
                        record: frames(d.fps, d.frames, phase),
                        origin: pl.at,
                        size: [d.size[0] * pl.scale * if pl.spin < 0.0 { -1.0 } else { 1.0 }, d.size[1] * pl.scale],
                        alpha: clamp01(pl.scale * 1.2),
                    });
                }
            }
            if let Some((recipe, every)) = look.ambient {
                if k > 0.8 && !closing && age - breath >= every * 1000.0 {
                    self.list[i].breath = age;
                    bursts.push(Burst {
                        recipe,
                        at: [origin[0], origin[1] + 0.05, origin[2]],
                        dir: [back[0], back[2]],
                    });
                }
            }
        }
        (boards, bursts)
    }

    /// The floating origin moved: every portal with it.
    pub fn offset_all(&mut self, o: [f64; 3]) {
        for p in &mut self.list {
            for (k, d) in o.iter().enumerate() {
                p.feet[k] += d;
                p.origin[k] += d;
            }
        }
    }
    /// One portal out at once (a gate whose word was replaced or ran out).
    pub fn remove(&mut self, id: PortalId) {
        self.list.retain(|p| p.id != id.0);
    }
    pub fn count(&self) -> usize {
        self.list.len()
    }
    pub fn clear(&mut self) {
        self.list.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::fnv_bytes;

    // Pinned from a Node run of src/scenes/portalFx.js.
    #[test]
    fn vortex_matches_the_js() {
        for (k, h) in [(0, 4_141_034_464u32), (5, 4_167_702_102), (11, 3_757_085_533)] {
            let f = portal_frame(k, PORTAL_FRAMES, PORTAL_TEX[0], PORTAL_TEX[1]);
            assert_eq!(fnv_bytes(f.colors), h, "frame {k}");
        }
    }

    #[test]
    fn opening_matches_the_js() {
        let want = [
            (-5.0, 0.0, false),
            (0.0, 0.0, false),
            (100.0, 0.7111051753510467, false),
            (359.0, 1.0005235792460052, false),
            (500.0, 1.0, false),
            (1100.0, 0.9909297052154195, false),
            (1300.0, 0.6734693877551021, false),
            (1479.0, 0.004756235827664379, false),
            (1480.0, 0.0, true),
        ];
        for (t, o, d) in want {
            let (a, b) = portal_open_at(t, When::default());
            assert!((a - o).abs() < 1e-12 && b == d, "{t}: {a} {b}");
        }
        assert!((portal_open_at(800.0, When { short: true, hold_ms: None }).0 - 0.8163265306122449).abs() < 1e-12);
        assert_eq!(portal_open_at(800.0, When { short: false, hold_ms: Some(2000.0) }).0, 1.0);
        assert_eq!(portal_life(When::default()), 1480.0);
        assert_eq!(portal_life(When { short: true, hold_ms: None }), 1040.0);
    }

    #[test]
    fn basis_matches_the_js() {
        let mut v = [0.0; 16];
        v[0] = 0.6;
        v[8] = 0.8;
        assert_eq!(portal_basis(Some(&v), None, [0.0; 3]), ([-0.6, 0.0, -0.8], [0.8, 0.0, -0.6]));
        let (r, b) = portal_basis(None, Some([1.0, 2.0, 3.0]), [4.0, 5.0, 9.0]);
        assert!((r[0] - 0.8944271909999159).abs() < 1e-15 && (r[2] + 0.4472135954999579).abs() < 1e-15);
        assert!((b[0] - 0.4472135954999579).abs() < 1e-15);
        assert_eq!(portal_basis(None, None, [0.0; 3]), ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
    }

    #[test]
    fn set_rings_once_stands_behind_and_drops_closed() {
        let mut s = PortalSet::default();
        let (_, c1, b1) = s.open(0.0, [0.0, 0.0, 5.0], OpenOpts::default());
        let (_, c2, _) = s.open(100.0, [1.0, 0.0, 5.0], OpenOpts::default());
        assert_eq!(c1.len(), 1);
        assert!(c2.is_empty() && b1.is_none());
        let (boards, _) = s.tick(500.0, Some([0.0, 0.0, 0.0]), None);
        assert_eq!(boards.len(), 2);
        assert!((boards[0].origin[2] - (5.0 + PORTAL_BACK)).abs() < 1e-12);
        assert_eq!(boards[0].record, 7);
        let (id, _, burst) = s.open(600.0, [0.0; 3], OpenOpts { skin: Some("brass"), ..Default::default() });
        assert_eq!(burst.unwrap().recipe, "portal-brass-open");
        let (boards, _) = s.tick(700.0, None, None);
        assert_eq!(boards.len(), 2 + 1 + 6);
        s.remove(id);
        s.tick(2000.0, None, None);
        assert_eq!(s.count(), 0);
    }
}
