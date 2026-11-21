//! A town's merchant yards standing (src/scenes/merchantYardsHost.js `frame`): each yard's site from the town's own
//! (`TownMap::yards`, pixelBuild.js `merchantYards`) laid about the town's origin, stood on the drawn ground (read
//! again each YARD_GROUND_EVERY frames), its keeper and horses posed, its boxes for the eye, its Overworld mark and the
//! joinery's workbench reach (dfo-hosts `land::yards`). A press names the trade the window opens; the stock, the
//! prices and the mend are the server's (CLIENT-DECIDES none: the trade is asked).
//!
//! The timber is drawn by world/yard_draw.rs and the keepers by the sprites ([`YardsHost::keeper_mobiles`]).
//! Seams: the horses are not drawn (Horse Cart and Cargo's `hcc` pictures are not in the app's assets); the wagons on show are not
//! tended (no wagon model boxes), and only the place drawn stands its yards, not every streamed town.

use dfo_hosts::land::yards::{
    overworld_mark, pose_horses, pose_keeper, yard_part, yard_targets, YardHorse, YardTarget, YARD_BENCH_RISE,
    YARD_GROUND_EVERY, YARD_REACH,
};
use dfo_worldrules::yards::YardSite;

/// One yard standing.
#[derive(Clone, Debug)]
pub struct Yard {
    pub key: String,
    pub site: YardSite,
    /// Its middle on the ground (None while the ground under it is not drawn).
    pub at: Option<[f64; 3]>,
    pub targets: Vec<YardTarget>,
    pub keeper: Option<([f64; 3], u32)>,
    pub horses: Vec<YardHorse>,
    ground_at: Option<(f64, f64, u32)>,
    ground_y: Option<f64>,
}

/// The yards standing.
#[derive(Default)]
pub struct YardsHost {
    pub yards: Vec<Yard>,
    frame_n: u32,
}

/// The keeper's idle frames.
// shortcut: the person record's own frame count is the drawer's (no keeper pass yet); four stands for it.
const KEEPER_FRAMES: u32 = 4;

impl YardsHost {
    /// The frame: `sites` the town's yards in the scene (x, z its middle), `ground` the drawn ground's height, `eye`
    /// the camera, `t_ms` the clock. Answers how many stand.
    pub fn frame(
        &mut self,
        sites: &[YardSite],
        ground: &dyn Fn(f64, f64) -> Option<f64>,
        eye: Option<[f64; 3]>,
        t_ms: f64,
    ) -> usize {
        self.frame_n = self.frame_n.wrapping_add(1);
        let n = self.frame_n;
        let key_of = |s: &YardSite| format!("{}@{:.0},{:.0}", s.kind, s.x, s.z);
        self.yards.retain(|y| sites.iter().any(|s| key_of(s) == y.key));
        for site in sites {
            let key = key_of(site);
            let i = match self.yards.iter().position(|y| y.key == key) {
                Some(i) => i,
                None => {
                    self.yards.push(Yard {
                        key,
                        site: site.clone(),
                        at: None,
                        targets: Vec::new(),
                        keeper: None,
                        horses: Vec::new(),
                        ground_at: None,
                        ground_y: None,
                    });
                    self.yards.len() - 1
                }
            };
            let y = &mut self.yards[i];
            y.site = site.clone();
            let stale = y
                .ground_at
                .is_none_or(|(x, z, at)| x != site.x || z != site.z || n.wrapping_sub(at) >= YARD_GROUND_EVERY);
            if stale || y.ground_y.is_none() {
                y.ground_y = ground(site.x, site.z);
                y.ground_at = Some((site.x, site.z, n));
            }
            let Some(gy) = y.ground_y else {
                y.at = None;
                continue;
            };
            let at = [site.x, gy, site.z];
            if y.at != Some(at) {
                y.at = Some(at);
                y.targets = yard_targets(&y.key, &site.kind, at, site.yaw, &[]);
            }
            y.keeper = Some(pose_keeper(&site.kind, at, site.yaw, t_ms, KEEPER_FRAMES));
            y.horses = pose_horses(&site.kind, at, site.yaw, eye);
        }
        self.yards.len()
    }

    // shortcut: no Overworld marks list, Stores station or world press router in dfo-app reads it yet.
    #[allow(dead_code)]
    /// overworldMarks: each standing yard's mark (key, where, its look's kind).
    pub fn overworld_marks(&self) -> Vec<(String, [f64; 3], String)> {
        (self.yards.iter())
            .filter_map(|y| y.at.map(|at| (format!("yard:{}", y.key), overworld_mark(at, &y.site.kind))))
            .map(|(k, (at, kind))| (k, at, kind))
            .collect()
    }

    // shortcut: no Overworld marks list, Stores station or world press router in dfo-app reads it yet.
    #[allow(dead_code)]
    /// workbenchNear: the joinery whose workbench the feet stand at.
    pub fn workbench_near(&self, f: [f64; 3]) -> Option<&YardSite> {
        self.yards.iter().find_map(|y| {
            let at = y.at?;
            if dfo_scene::merchant::models::yard_points(&y.site.kind).bench.is_none()
                || (f[1] - at[1]).abs() > YARD_BENCH_RISE
            {
                return None;
            }
            y.targets
                .iter()
                .any(|b| {
                    let dx = (b.min[0] - f[0]).max(0.0).max(f[0] - b.max[0]);
                    let dz = (b.min[2] - f[2]).max(0.0).max(f[2] - b.max[2]);
                    dx * dx + dz * dz <= YARD_REACH * YARD_REACH
                })
                .then_some(&y.site)
        })
    }

    /// activate's trade: what a press on `key` asks (`Buy`, `Sell`, `bench`, `mend`), and of which yard. None for a key
    /// not a yard's.
    pub fn trade_of(&self, key: &str, verb: Option<&str>) -> Option<(&YardSite, &'static str)> {
        let (site_key, what, _) = yard_part(key)?;
        let y = self.yards.iter().find(|y| y.key == site_key)?;
        let counter = what == "keeper" || what == "sign";
        let t = match (y.site.kind.as_str(), verb) {
            ("carpenter", _) => "bench",
            ("transport", Some("mend")) if counter => "mend",
            (_, Some("sell")) if counter => "Sell",
            _ => "Buy",
        };
        Some((&y.site, t))
    }
}

impl YardsHost {
    /// The press under the crosshair (src/scenes/world.js's activation over `targets()`, then `activate(key)`): the
    /// nearest yard box the eye's ray meets within YARD_REACH takes an Activate and asks its trade of the game
    /// (`yard`, the trade, the yard's kind and key); every other intent passes on.
    pub fn take_press(
        &self,
        intents: Vec<dfo_intent::Intent>,
        eye: [f32; 3],
        fwd: [f32; 3],
    ) -> Vec<dfo_intent::Intent> {
        if !intents.iter().any(|i| matches!(i, dfo_intent::Intent::Activate)) {
            return intents;
        }
        let (o, d) = (eye.map(f64::from), fwd.map(f64::from));
        let hit = (self.yards.iter().flat_map(|y| y.targets.iter()))
            .filter_map(|t| ray_box(o, d, t.min, t.max).filter(|&k| k <= YARD_REACH).map(|k| (k, t)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((site, trade)) = hit.and_then(|(_, t)| self.trade_of(&t.key, None)) else { return intents };
        let ask = crate::hosts::combat::ask("yard", trade, vec![site.kind.clone(), format!("{},{}", site.gx, site.gy)]);
        let mut out: Vec<_> = intents.into_iter().filter(|i| !matches!(i, dfo_intent::Intent::Activate)).collect();
        out.push(ask);
        out
    }
}

/// The ray's entry distance into a box, None when it misses.
fn ray_box(o: [f64; 3], d: [f64; 3], min: [f64; 3], max: [f64; 3]) -> Option<f64> {
    let (mut t0, mut t1) = (0.0f64, f64::INFINITY);
    for a in 0..3 {
        if d[a].abs() < 1e-12 {
            if o[a] < min[a] || o[a] > max[a] {
                return None;
            }
            continue;
        }
        let (u, v) = ((min[a] - o[a]) / d[a], (max[a] - o[a]) / d[a]);
        t0 = t0.max(u.min(v));
        t1 = t1.min(u.max(v));
    }
    (t0 <= t1).then_some(t0)
}

impl YardsHost {
    /// pkg-worldhosts: the yards' keepers as townspeople for the sprites' flat pass (merchantYardsHost.js draws each keeper
    /// as a person's idle picture at poseKeeper's place). The PersonSprite's own idle clock picks the frame.
    /// shortcut: a keeper is a Breton by the yard's key (site.keeper's race, sex and variant are the town's people,
    /// which dfo-app does not hand the yards).
    pub fn keeper_mobiles(&self) -> Vec<dfo_intent::Mobile> {
        self.yards
            .iter()
            .filter_map(|y| {
                let (feet, _) = y.keeper?;
                let h = y
                    .key
                    .bytes()
                    .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
                let archive = dfo_mobiles::person::person_archive("Breton", h & 1 == 1, (h >> 1) as usize % 4);
                Some(dfo_intent::Mobile {
                    id: KEEPER_ID | (h >> 2),
                    kind: dfo_intent::MobileKind::Person { archive },
                    anim: dfo_intent::MobileAnim::Idle,
                    feet: feet.map(|v| v as f32),
                    yaw: y.site.yaw.to_radians() as f32,
                })
            })
            .collect()
    }
}

/// The keepers' mobile ids: a lane of their own, clear of the world's.
const KEEPER_ID: u64 = 0xc000_0000_0000_0000;

#[cfg(test)]
mod tests {
    use super::*;

    fn site(kind: &str) -> YardSite {
        YardSite { kind: kind.into(), turn: 0, yaw: 0.0, x: 10.0, z: 20.0, gx: 3, gy: 4, nx: 0, nz: 1 }
    }

    #[test]
    fn a_yard_stands_on_the_ground_and_names_its_trade() {
        let mut h = YardsHost::default();
        assert_eq!(h.frame(&[site("stable")], &|_, _| None, None, 0.0), 1);
        assert!(h.yards[0].at.is_none() && h.overworld_marks().is_empty(), "no ground, not stood");
        h.frame(&[site("stable")], &|_, _| Some(2.0), None, 0.0);
        let y = &h.yards[0];
        assert_eq!(y.at, Some([10.0, 2.0, 20.0]));
        assert!(!y.targets.is_empty() && y.keeper.is_some());
        let k = h.keeper_mobiles();
        assert!(!k.is_empty() && k[0].id & KEEPER_ID == KEEPER_ID);
        let keeper = y.targets.iter().find(|t| t.key.ends_with("|keeper")).unwrap().key.clone();
        assert_eq!(h.trade_of(&keeper, Some("sell")).map(|t| t.1), Some("Sell"));
        assert_eq!(h.trade_of(&keeper, None).map(|t| t.1), Some("Buy"));
        assert_eq!(h.overworld_marks()[0].2, "yard stable");
        h.frame(&[], &|_, _| Some(2.0), None, 0.0);
        assert!(h.yards.is_empty(), "a yard gone is taken down");
        h.frame(&[site("stable")], &|_, _| Some(0.0), None, 0.0);
        let k = h.yards[0].targets.iter().find(|t| t.key.ends_with("|keeper")).unwrap();
        let c = [(k.min[0] + k.max[0]) / 2.0, 1.0, (k.min[2] + k.max[2]) / 2.0];
        let eye = [c[0] as f32, 1.0, (c[2] - 3.0) as f32];
        let out = h.take_press(vec![dfo_intent::Intent::Activate], eye, [0.0, 0.0, 1.0]);
        assert!(matches!(&out[..], [dfo_intent::Intent::Ui(a)] if a.screen == "yard" && a.verb == "Buy"), "{out:?}");
        let away = h.take_press(vec![dfo_intent::Intent::Activate], [eye[0], 50.0, eye[2]], [0.0, 1.0, 0.0]);
        assert!(matches!(&away[..], [dfo_intent::Intent::Activate]));
    }

    #[test]
    fn the_joinery_bench_is_near_its_boxes() {
        let mut h = YardsHost::default();
        h.frame(&[site("carpenter")], &|_, _| Some(0.0), None, 0.0);
        let b = h.yards[0].targets.iter().find(|t| t.key.ends_with("|bench")).unwrap().clone();
        let f = [(b.min[0] + b.max[0]) / 2.0, 0.0, (b.min[2] + b.max[2]) / 2.0];
        assert!(h.workbench_near(f).is_some());
        assert!(h.workbench_near([f[0], 5.0, f[2]]).is_none(), "too far over its floor");
    }
}
