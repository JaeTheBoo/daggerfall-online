//! src/scenes/delve/delvePieces.js: a Delve site's marks on its floor, drawn through the gate's telegraph pass in its lit
//! grammar (a bright line, filled where the mark is live), and the vault's chest (Daggerfall's model 41811) stood on
//! the floor. The site's plan and its ledger are the server's (dfo-events `delve::law`); this says what they look like.
//!
//! The pass itself (src/render/gate/gateTelegraph.js) and the chest's mesh and collider entry are dfo-render's and the
//! host's: the shapes here are its input.

use dfo_events::delve::law::{
    brazier_spots, hold_gates, litany_plates, seal_spots, spring_count, spring_spots, weigh_plates, DelveSite, Spot,
    DELVE_WARD_PAD_M, LITANY_RING_M, LITANY_STAND_M, SEAL_RING_M, VIGIL_LIGHT,
};
use dfo_scene::mat::{trs, Mat4};
use serde_json::Value;

/// The vault: Daggerfall's chest.
pub const DELVE_CHEST_MODEL: u32 = 41811;
/// The marks are drawn for a site within this of the eye (m).
pub const DELVE_DRAW_M: f64 = 48.0;
/// A chest's collider bucket, one a site.
pub fn delve_chest_bucket(i: f64) -> String {
    format!("delve:chest:{i}")
}

/// The colours: the ward's amber, its waking red, a plate's stone, its shown and lit gold, a wrong plate's red, the
/// seal's violet, a won site's green.
pub const WARD: [f64; 3] = [0.95, 0.62, 0.25];
pub const WAKE: [f64; 3] = [1.0, 0.35, 0.18];
pub const STONE: [f64; 3] = [0.62, 0.62, 0.7];
pub const SHOWN: [f64; 3] = [1.0, 0.92, 0.6];
pub const LIT: [f64; 3] = [1.0, 0.76, 0.28];
pub const WRONG: [f64; 3] = [1.0, 0.22, 0.18];
pub const SEAL: [f64; 3] = [0.62, 0.42, 1.0];
pub const WON: [f64; 3] = [0.45, 0.95, 0.55];
const GATE_R: f64 = 0.6;
const PLATE_R: f64 = 0.9;
const SEAL_R: f64 = 0.8;
const RING_W: f64 = 0.14;
/// A mark's own clock never reaches its wind-up's end: its line throbs, nothing lands (ms).
pub const MARK_SPAN_S: f64 = 1000.0;

/// src/scenes/delve/delveLitany.js PLATE_LOOK: a Litany plate dark, shown, lit or wrong.
pub const PLATE_DARK: u8 = 0;
pub const PLATE_SHOWN: u8 = 1;
pub const PLATE_LIT: u8 = 2;
pub const PLATE_WRONG: u8 = 3;

/// src/render/gate/gateTelegraph.js TELEGRAPH_KIND: the two shapes a site uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Disc = 1,
    Ring = 4,
}

/// A mark on the floor, in the site's frame (its heart the origin): its kind, centre, radius (a ring's band from `r0`
/// to `r`), colour (its line's too), alpha, `fill` (0 a line alone, 1 filled) and the throb's clock (`since`, s).
/// The pass draws it in the weight style from the blow pool, its span MARK_SPAN_S.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub kind: MarkKind,
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub r0: f64,
    pub color: [f64; 3],
    pub alpha: f64,
    pub fill: f64,
    pub since: f64,
}

/// The ledger's phase number of `name` (src/net/delve/delveLaw.js DP).
fn dp(name: &str) -> f64 {
    dfo_events::delve::law::DP.iter().find(|(n, _)| *n == name).map_or(f64::NAN, |(_, v)| *v)
}
fn num(led: Option<&Value>, k: &str) -> Option<f64> {
    led.and_then(|l| l.get(k)).and_then(Value::as_f64)
}
fn hp_at(led: Option<&Value>, j: usize) -> Option<f64> {
    led.and_then(|l| l.get("hp")).and_then(|h| h.get(j)).and_then(Value::as_f64)
}

/// A site's marks: `led` its ledger as the room says it (None: none started), `looks` the plates' looks (the
/// Litany's PLATE_*; the Weighing's held, nonzero), `won` and `sealed` the site's and its vault's, `s` the encounter
/// clock (s), `seed` the dungeon's (a Wellsprings' count).
pub fn site_shapes(
    site: &DelveSite,
    led: Option<&Value>,
    looks: &[u8],
    won: bool,
    sealed: bool,
    s: f64,
    seed: f64,
) -> Vec<Mark> {
    let pulse = 0.5 + 0.5 * (s * 4.0).sin();
    let since = 1.0 + (s % 60.0);
    let mut out = Vec::new();
    let mut put = |kind, x: f64, z: f64, r: f64, r0: f64, color, alpha, fill| {
        out.push(Mark { kind, x, z, r, r0, color, alpha, fill, since })
    };
    let p = num(led, "p");
    let running = led.is_some() && p != Some(dp("idle")) && p != Some(dp("won"));
    let rel = |q: Spot| (q[0] - site.x, q[2] - site.z);
    let ring = |r: f64| {
        (
            r,
            if won {
                WON
            } else if running {
                WAKE
            } else {
                WARD
            },
            if won {
                0.5
            } else if running {
                0.75 + 0.25 * pulse
            } else {
                0.7
            },
        )
    };
    match site.kind.as_str() {
        "hold" => {
            let (r, c, a) = ring(site.r);
            put(MarkKind::Ring, 0.0, 0.0, r, r - RING_W, c, a, 1.0);
            if !won {
                for g in hold_gates(site) {
                    let (x, z) = rel(g);
                    put(
                        MarkKind::Disc,
                        x,
                        z,
                        GATE_R,
                        0.0,
                        if running { WAKE } else { WARD },
                        if running { 0.9 } else { 0.6 },
                        if running && p == Some(dp("wave")) { 1.0 } else { 0.0 },
                    );
                }
            }
        }
        "litany" => {
            let r = LITANY_RING_M + LITANY_STAND_M + 0.3;
            put(
                MarkKind::Ring,
                0.0,
                0.0,
                r,
                r - RING_W,
                if won { WON } else { WARD },
                if won { 0.5 } else { 0.7 },
                1.0,
            );
            for (j, q) in litany_plates(site).into_iter().enumerate() {
                let (x, z) = rel(q);
                let (c, a, f) = match looks.get(j).copied().unwrap_or(PLATE_DARK) {
                    PLATE_SHOWN => (SHOWN, 1.0, 1.0),
                    PLATE_LIT => (if won { WON } else { LIT }, 0.9, 1.0),
                    PLATE_WRONG => (WRONG, 1.0, 1.0),
                    _ => (STONE, 0.6, 0.0),
                };
                put(MarkKind::Disc, x, z, PLATE_R, 0.0, c, a, f);
            }
        }
        kind => {
            let ring_r = if kind == "seals" { SEAL_RING_M + LITANY_STAND_M } else { site.r };
            let (r, c, a) = ring(ring_r);
            put(MarkKind::Ring, 0.0, 0.0, r, r - RING_W, c, a, 1.0);
            if !won {
                let mut disc = |q: Spot, r: f64, c, a, f| {
                    let (x, z) = rel(q);
                    put(MarkKind::Disc, x, z, r, 0.0, c, a, f)
                };
                let heart = [site.x, site.y, site.z];
                let wake_or_ward = if running { WAKE } else { WARD };
                match kind {
                    "wellsprings" => {
                        let pouring = running && (p == Some(dp("spring")) || p == Some(dp("captain")));
                        let k = num(led, "k").filter(|k| *k != 0.0 && !k.is_nan());
                        for (j, q) in
                            spring_spots(site, k.unwrap_or_else(|| spring_count(seed, site.i))).into_iter().enumerate()
                        {
                            if !pouring || hp_at(led, j).unwrap_or(0.0) > 0.0 {
                                disc(
                                    q,
                                    GATE_R,
                                    wake_or_ward,
                                    if running { 0.9 } else { 0.6 },
                                    if pouring { 1.0 } else { 0.0 },
                                );
                            }
                        }
                    }
                    "vigil" => {
                        for g in hold_gates(site) {
                            let f = if running && p == Some(dp("wave")) { 1.0 } else { 0.0 };
                            disc(g, GATE_R, wake_or_ward, if running { 0.9 } else { 0.6 }, f);
                        }
                        let low = running && num(led, "lt").unwrap_or(VIGIL_LIGHT) <= VIGIL_LIGHT / 4.0;
                        disc(
                            heart,
                            PLATE_R,
                            if low { WRONG } else { LIT },
                            if low { 0.6 + 0.4 * pulse } else { 0.9 },
                            if running { 1.0 } else { 0.0 },
                        );
                    }
                    "brazier" => {
                        if !running || p != Some(dp("work")) || num(led, "fl") == Some(0.0) {
                            disc(heart, PLATE_R, SHOWN, 0.9, if running { 1.0 } else { 0.0 });
                        }
                        let k = num(led, "k").filter(|k| *k != 0.0 && !k.is_nan()).unwrap_or(3.0);
                        let lb = num(led, "lb").unwrap_or(0.0) as i64;
                        for (j, b) in brazier_spots(site, k).into_iter().enumerate() {
                            let on = lb & (1 << j) != 0;
                            disc(b, PLATE_R, if on { LIT } else { STONE }, 0.8, if on { 1.0 } else { 0.0 });
                        }
                    }
                    "weighing" => {
                        for (j, q) in weigh_plates(site).into_iter().enumerate() {
                            let on = looks.get(j).is_some_and(|l| *l != 0);
                            disc(
                                q,
                                PLATE_R,
                                if on { LIT } else { STONE },
                                if on { 0.9 } else { 0.6 },
                                if on { 1.0 } else { 0.0 },
                            );
                        }
                    }
                    "seals" if running && p == Some(dp("work")) => {
                        for (j, q) in seal_spots(site, num(led, "k").unwrap_or(f64::NAN)).into_iter().enumerate() {
                            if hp_at(led, j).is_some_and(|h| h > 0.0) {
                                disc(q, SEAL_R, SEAL, 0.9, 1.0);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if sealed {
        if let Some(v) = site.vault {
            put(MarkKind::Disc, v[0] - site.x, v[2] - site.z, SEAL_R, 0.0, SEAL, 0.6 + 0.4 * pulse, 0.0);
        }
    }
    out
}

/// The floor a site's marks are laid over: its ward's circle, the telegraph's one court at the heart.
pub fn site_floor(site: &DelveSite) -> f64 {
    site.r + DELVE_WARD_PAD_M
}

/// The chest's matrix: at its spot, turned `yaw` degrees about up, its lowest point (of `positions`, flat x, y, z) on
/// the floor.
pub fn chest_matrix(at: Spot, yaw: f64, positions: &[f32]) -> Mat4 {
    let lo = positions.iter().skip(1).step_by(3).fold(f64::INFINITY, |lo, y| lo.min(*y as f64));
    let lo = if positions.is_empty() { 0.0 } else { lo };
    trs([at[0], at[1] - lo, at[2]], 0.0, yaw, 0.0, [1.0, 1.0, 1.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sites and ledgers pinned from Node runs of src/scenes/delve/delvePieces.js (testdata/delve_pieces.mjs).
    #[test]
    fn matches_the_js() {
        let cases: Value = serde_json::from_str(include_str!("testdata/delve_pieces.json")).unwrap();
        let mut n = 0;
        for c in cases.as_array().unwrap() {
            let s = &c["site"];
            let v = |k: &str| s[k].as_f64().unwrap();
            let site = DelveSite {
                i: v("i"),
                kind: s["kind"].as_str().unwrap().into(),
                x: v("x"),
                y: v("y"),
                z: v("z"),
                r: v("r"),
                tier: s["tier"].as_str().unwrap().into(),
                vault: s["vault"].as_array().map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap())),
            };
            let looks: Vec<u8> = c["looks"].as_array().unwrap().iter().map(|l| l.as_u64().unwrap() as u8).collect();
            let led = (!c["led"].is_null()).then_some(&c["led"]);
            let got = site_shapes(
                &site,
                led,
                &looks,
                c["won"].as_bool().unwrap(),
                c["sealed"].as_bool().unwrap(),
                c["s"].as_f64().unwrap(),
                7.0,
            );
            let want = c["shapes"].as_array().unwrap();
            assert_eq!(got.len(), want.len(), "{}", c["name"]);
            for (g, w) in got.iter().zip(want) {
                let w: Vec<f64> = w.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
                let g = [
                    g.kind as u8 as f64,
                    g.x,
                    g.z,
                    g.r,
                    g.r0,
                    g.color[0],
                    g.color[1],
                    g.color[2],
                    g.alpha,
                    g.fill,
                    g.since,
                ];
                assert!(g.iter().zip(&w).all(|(a, b)| (a - b).abs() < 1e-9), "{}: {g:?} vs {w:?}", c["name"]);
                n += 1;
            }
        }
        assert!(n > 20);
        let m = chest_matrix([1.0, 2.0, 3.0], 90.0, &[0.0, -0.5, 0.0, 1.0, 0.25, 0.0]);
        assert!((m[13] - 2.5).abs() < 1e-6 && m[8].abs() > 0.99);
    }
}
