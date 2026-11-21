//! An Elite Breach's arch in the open world (src/scenes/eliteGates/egArch.js): the Oblivion gate at 0.62 scale, rising out
//! of the ground over the gate's rise, its fire open while the breach admits, sinking as it ends, with a gold beacon
//! column. A pixel not built yet shows its beacon alone. The stone is dfo-scene's gate model on the arch's records
//! (`dfo_scene::gate::model::eg_arch_record_of`); the gate pass draws it with [`EgArchDraw`].

use dfo_events::elite::law::{eg_times, BreachRec};
use dfo_events::gate::law::{GATE_COLLAPSE_MS, GATE_RISE_MS};
use dfo_scene::gate::model::{gate_half_w, gate_height};

/// The arch is the gate at this scale.
pub const EG_ARCH_SCALE: f64 = 0.62;
pub fn eg_arch_height() -> f64 {
    gate_height() * EG_ARCH_SCALE
}
pub fn eg_arch_half_w() -> f64 {
    gate_half_w() * EG_ARCH_SCALE
}
pub const EG_ARCH_CLEAR_M: f64 = 8.0;
pub const EG_ARCH_GATE_NEAR_M: f64 = 300.0;
pub const EG_ARCH_NEAR_M: f64 = 150.0;
pub const EG_ARCH_PER_CELL: usize = 2;
/// The beacon stands this far over its foot, gold; the fire's tint toward gold.
pub const EG_ARCH_BEACON_UP_M: f64 = 400.0;
pub const EG_ARCH_GOLD: [f64; 3] = [1.0, 0.78, 0.32];
pub const EG_ARCH_TINT: [f64; 3] = [1.0, 1.5, 0.75];
/// src/render/gate/gatePass.js BEACON_BELOW_M and BEACON_START_M; src/world/gate/gateArena.js GATE_LANDING_M; src/scenes/gate/gatePool.js RISE_SLACK_M.
pub const BEACON_BELOW_M: f64 = 400.0;
pub const BEACON_START_M: f64 = 15.0;
pub const GATE_LANDING_M: f64 = 10.0;
pub const RISE_SLACK_M: f64 = 0.3;
/// EG_ARCH_BEACON: the beacon's per-draw values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beacon {
    pub below: f64,
    pub height: f64,
    pub start: f64,
    pub color: [f64; 3],
}
pub const EG_ARCH_BEACON: Beacon = Beacon {
    below: BEACON_BELOW_M,
    height: BEACON_BELOW_M + EG_ARCH_BEACON_UP_M,
    start: BEACON_START_M * EG_ARCH_SCALE,
    color: EG_ARCH_GOLD,
};
pub const EG_ARCH_LANDING_M: f64 = GATE_LANDING_M * EG_ARCH_SCALE;
pub const EG_ARCH_SAY_M: f64 = 32.0;
pub const EG_ARCH_PEER_M: f64 = 40.0;
pub const EG_ARCH_SIGHT_M: f64 = 800.0;
/// The held map's ring about an arch, map pixels.
pub const EG_ARCH_MAP_R: f64 = 0.75;
/// The collider's bucket and a press's key for breach `b`.
pub fn eg_arch_key(b: &str) -> String {
    format!("egarch:{b}")
}

/// The arch's life stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchPhase {
    Rising,
    Sealed,
    Open,
    Sinking,
}

/// egArchLife's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchLife {
    pub phase: ArchPhase,
    pub rise: f64,
    pub open: bool,
    pub sink_at: f64,
    pub open_at: f64,
    pub admit_until: f64,
}

/// The arch's record as the cell's word gives it: its opening, the first hall's wake and its end (0 none).
#[derive(Clone, Copy, Debug, Default)]
pub struct ArchRec {
    pub op: f64,
    pub wk: f64,
    pub end: f64,
}

/// egArchLife: its stage at `now`, how far it stands out of the ground, whether its fire burns open; None before it
/// opens and once it has sunk.
pub fn eg_arch_life(a: ArchRec, now: f64) -> Option<ArchLife> {
    let t = eg_times(&BreachRec { opened_at: a.op, ..Default::default() });
    let pos = |v: f64| if v > 0.0 { v } else { f64::INFINITY };
    let sink_at = pos(a.wk).min(pos(a.end)).min(t.admit_until);
    if now < a.op || now >= sink_at + GATE_COLLAPSE_MS {
        return None;
    }
    let up = ((now - a.op) / GATE_RISE_MS).min(1.0);
    let down = ((now - sink_at) / GATE_COLLAPSE_MS).max(0.0);
    let rise = up.min(1.0 - down).clamp(0.0, 1.0);
    let phase = if now >= sink_at {
        ArchPhase::Sinking
    } else if up < 1.0 {
        ArchPhase::Rising
    } else if now < t.open_at {
        ArchPhase::Sealed
    } else {
        ArchPhase::Open
    };
    Some(ArchLife {
        phase,
        rise,
        open: phase == ArchPhase::Open,
        sink_at,
        open_at: t.open_at,
        admit_until: t.admit_until,
    })
}

/// The arch's site on the wire: its pixel, its foot in the pixel's own frame, its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchSite {
    pub px: i32,
    pub py: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
}

/// egArchSceneAt: the site's foot in this scene.
pub fn eg_arch_scene_at(site: &ArchSite, t: [f64; 3]) -> [f64; 3] {
    [t[0] + site.x, t[1] + site.y, t[2] + site.z]
}

/// egArchPlacement's answer: its foot (the rise in y), turn, fade, life, and whether it is its beacon alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchPlace {
    pub origin: [f64; 3],
    pub ground: f64,
    pub yaw: f64,
    pub fade: f64,
    pub risen: bool,
    pub coarse: bool,
    pub life: ArchLife,
}

/// egArchPlacement: the arch in the scene. `translation` its pixel's translation now; `ground` the height under its
/// foot (None: the pixel is not built, so its beacon alone at its site's own height).
pub fn eg_arch_placement(
    a: ArchRec,
    site: &ArchSite,
    translation: [f64; 3],
    ground: Option<f64>,
    now: f64,
) -> Option<ArchPlace> {
    let life = eg_arch_life(a, now)?;
    let [x, y0, z] = eg_arch_scene_at(site, translation);
    let g = ground.filter(|g| g.is_finite());
    let ground = g.unwrap_or(y0);
    let eased = life.rise * life.rise * (3.0 - 2.0 * life.rise);
    let sunk = eg_arch_height() + RISE_SLACK_M;
    Some(ArchPlace {
        origin: [x, ground - (1.0 - eased) * sunk, z],
        ground,
        yaw: site.yaw,
        fade: life.rise,
        risen: life.rise >= 1.0,
        coarse: g.is_none(),
        life,
    })
}

/// egArchDraw: the arch's draw record for the gate's pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EgArchDraw {
    pub origin: [f64; 3],
    pub yaw: f64,
    pub open: f64,
    pub fade: f64,
    pub spin: f64,
    pub beacon_only: bool,
    pub scale: f64,
    pub tint: [f64; 3],
    pub beacon: Beacon,
}
pub fn eg_arch_draw(p: &ArchPlace, open: f64, spin: f64) -> EgArchDraw {
    EgArchDraw {
        origin: p.origin,
        yaw: p.yaw,
        open,
        fade: p.fade,
        spin,
        beacon_only: p.coarse,
        scale: EG_ARCH_SCALE,
        tint: EG_ARCH_TINT,
        beacon: EG_ARCH_BEACON,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Pinned from a Node run of src/scenes/eliteGates/egArch.js.
    #[test]
    fn life_matches_the_js() {
        let a = ArchRec { op: 1000.0, ..Default::default() };
        assert!((eg_arch_height() - 10.039784000000001).abs() < 1e-9);
        assert!((eg_arch_half_w() - 4.7914840000000005).abs() < 1e-9);
        assert!(eg_arch_life(a, 500.0).is_none());
        let l = eg_arch_life(a, 1000.0).unwrap();
        assert_eq!((l.phase, l.rise, l.sink_at, l.open_at), (ArchPhase::Rising, 0.0, 601_000.0, 301_000.0));
        assert_eq!(eg_arch_life(a, 11_000.0).unwrap().rise, 0.5);
        assert_eq!(eg_arch_life(a, 300_999.0).unwrap().phase, ArchPhase::Sealed);
        assert!(eg_arch_life(a, 301_005.0).unwrap().open);
        let s = eg_arch_life(a, 606_000.0).unwrap();
        assert_eq!((s.phase, s.rise), (ArchPhase::Sinking, 0.5));
        assert!(eg_arch_life(a, 611_001.0).is_none());
        let w = eg_arch_life(ArchRec { wk: 301_100.0, ..a }, 304_000.0).unwrap();
        assert!((w.rise - 0.71).abs() < 1e-12 && w.sink_at == 301_100.0);
    }

    #[test]
    fn placement_matches_the_js() {
        let a = ArchRec { op: 1000.0, ..Default::default() };
        let site = ArchSite { px: 3, py: 4, x: 1.5, y: 2.0, z: -3.0, yaw: 0.7 };
        let p = eg_arch_placement(a, &site, [100.0, 10.0, 200.0], Some(5.0), 11_000.0).unwrap();
        assert_eq!((p.origin[0], p.origin[2], p.fade, p.risen, p.coarse), (101.5, 197.0, 0.5, false, false));
        assert!((p.origin[1] - -0.16989200000000082).abs() < 1e-9);
        let c = eg_arch_placement(a, &site, [100.0, 10.0, 200.0], None, 301_001.0).unwrap();
        assert_eq!((c.origin, c.coarse, c.risen), ([101.5, 12.0, 197.0], true, true));
        assert!(eg_arch_draw(&c, 1.0, 0.0).beacon_only);
    }
}
