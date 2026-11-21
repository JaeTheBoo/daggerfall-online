//! The dungeon's Delve encounters (src/scenes/delve/delveHost.js `createDelveHost`), as far as the client shows them
//! today: the sites the law stands in this dungeon (dfo-worldrules `delve_site_plan`, over the motor's collider), and
//! each site's near line said once as the player first comes within its reach (`nearSite`). The ledgers' fold, the
//! waves' foes, the pieces' meshes and the vault are not stood here (see the dungeon hosts' report).

use dfo_events::delve::law::{delve_plates, spring_count, DelveSite, DELVE_WARD_PAD_M};
use dfo_hosts::delve::props::source_look;
use dfo_hosts::halls::delve_host::{near_line, DELVE_NEAR_M};
use dfo_motor::collider::Collider;
use dfo_scenerules::scenes::delve::delve_host::{delve_kinds_for, delve_stands_none};
use dfo_worldrules::delve::{delve_site_plan, dsite, Block, BlockLayout, Floor, Marker, PlanInput, SiteProbe};
use serde_json::Value;

use super::site::{door_points, DungeonData};

type V3 = [f64; 3];

/// dungeonFires.js ringOf's eight bearings, the order the site law asks them in.
const R2: f64 = std::f64::consts::FRAC_1_SQRT_2;
const EIGHT: [[f64; 2]; 8] =
    [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [R2, R2], [R2, -R2], [-R2, R2], [-R2, -R2]];
/// dungeonFires.js DFIRE.floorM: a floor within this far under the point.
const FLOOR_M: f64 = 4.0;

/// colliderSiteProbe (src/world/dungeon/delveSites.js) over the motor's collider of the dungeon's meshes.
// shortcut: every bucket is the dungeon's own (no mover or door bucket stands in the app's collider yet), and a face
// is never read as struck from behind; read the buckets' keys once movers are hung in the collider.
struct Probe<'a>(&'a Collider);

impl SiteProbe for Probe<'_> {
    fn floor(&self, p: V3) -> Option<Floor> {
        let from = [p[0], p[1] + 1.0, p[2]];
        let (hit, normal) = self.0.raycast_normal(from, [0.0, -1.0, 0.0], FLOOR_M + 1.0, false);
        (hit.dist.is_finite()).then_some(())?;
        Some(Floor { y: from[1] - hit.dist, ny: normal?[1] })
    }

    fn room(&self, p: V3, r: f64) -> Option<Vec<f64>> {
        let law = dsite();
        let c = self.0;
        c.raycast([p[0], p[1] + 0.2, p[2]], [0.0, 1.0, 0.0], law.ceiling_m, false).is_finite().then_some(())?;
        let walls: Vec<f64> = EIGHT
            .iter()
            .map(|[dx, dz]| c.raycast([p[0], p[1] + 0.9, p[2]], [*dx, 0.0, *dz], law.enclosed_m, false))
            .collect();
        if walls.iter().any(|d| *d < r) || (walls.iter().filter(|d| d.is_finite()).count() as f64) < law.enclosed_rays {
            return None;
        }
        (c.penetration_at([p[0], p[1] + 0.05, p[2]], dfo_motor::motor::CAPSULE_HEIGHT) < 0.03).then_some(walls)
    }
}

/// The laid blocks as the site law reads them.
fn law_blocks(d: &DungeonData) -> Vec<Block> {
    (d.laid.blocks.iter().zip(&d.markers))
        .map(|(b, ms)| Block {
            name: b.name.clone(),
            origin_x: b.origin[0],
            origin_z: b.origin[1],
            is_starting_block: b.starting,
            layout: Some(BlockLayout {
                castle_block: b.layout.castle_block,
                water_level: Some(b.layout.water_level as f64),
                markers: (ms.iter())
                    .map(|m| Marker {
                        x: m.x,
                        y: m.y,
                        z: m.z,
                        archive: m.archive.map(f64::from),
                        record: m.record as f64,
                    })
                    .collect(),
                start_markers: b.layout.start_marker.into_iter().collect(),
            }),
        })
        .collect()
}

/// One site the dungeon stands, and what its host keeps of it.
struct Run {
    site: DelveSite,
    /// Its plates (the Litany's and the Weighing's).
    plates: usize,
    /// Its near line was said.
    said: bool,
}

/// The Delve host of one dungeon.
pub struct Delve {
    runs: Vec<Run>,
    seed: f64,
    look: &'static str,
}

impl Delve {
    /// The sites of the dungeon `d` over its collider `c`; none where the dungeon stands none.
    pub fn new(d: &DungeonData, c: &Collider) -> Delve {
        let loc = &d.loc;
        let seed = loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_f64).unwrap_or(0.0);
        let look = source_look(loc.pointer("/mapTableData/dungeonType").and_then(Value::as_i64).unwrap_or(0));
        // shortcut: the Enhanced Features row is read as on and no made level is told apart; read the prefs once
        // dfo-app keeps them.
        let none = delve_stands_none(Some(loc), false, false);
        let tier = if loc.get("elite") == Some(&Value::Bool(true)) { "elite" } else { "regular" };
        // shortcut: the encounter table is taken to hold foes, and the layout's fires are not passed (the app
        // stands no hearth row yet); pass both once the dungeon's foes and fires stand in dfo-app.
        let kinds = delve_kinds_for(true);
        let (blocks, doors) = (law_blocks(d), door_points(&d.laid));
        let probe = Probe(c);
        let plan = delve_site_plan(&PlanInput {
            blocks: &blocks,
            probe: &probe,
            doors: &doors,
            fires: &[],
            seed,
            tier,
            kinds: &kinds,
            none,
            anchors: &[],
        });
        let runs = (plan.sites.into_iter())
            .map(|s| {
                let site = DelveSite {
                    i: s.i as f64,
                    kind: s.kind,
                    x: s.x,
                    y: s.y,
                    z: s.z,
                    r: s.r,
                    tier: s.tier,
                    vault: Some(s.vault),
                };
                let plates =
                    if matches!(site.kind.as_str(), "litany" | "weighing") { delve_plates(&site).len() } else { 0 };
                Run { site, plates, said: false }
            })
            .collect();
        Delve { runs, seed, look }
    }

    /// The sites stood.
    #[cfg(test)]
    pub fn sites(&self) -> impl Iterator<Item = &DelveSite> {
        self.runs.iter().map(|r| &r.site)
    }

    /// One frame at the player's feet: the near line of each site first come near (nearSite).
    pub fn frame(&mut self, feet: Option<V3>) -> Vec<String> {
        let Some(feet) = feet else { return Vec::new() };
        let mut out = Vec::new();
        for r in &mut self.runs {
            let s = &r.site;
            let (dx, dz, near) = (feet[0] - s.x, feet[2] - s.z, s.r + DELVE_WARD_PAD_M + DELVE_NEAR_M);
            if r.said || dx * dx + dz * dz > near * near || (feet[1] - s.y).abs() > 3.0 {
                continue;
            }
            r.said = true;
            let k = if s.kind == "wellsprings" { spring_count(self.seed, s.i) } else { r.plates as f64 };
            out.push(near_line(s, k, self.look));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(kind: &str) -> Run {
        let site = DelveSite {
            i: 0.0,
            kind: kind.into(),
            x: 10.0,
            y: 0.0,
            z: 0.0,
            r: 4.0,
            tier: "regular".into(),
            vault: None,
        };
        Run { plates: delve_plates(&site).len(), site, said: false }
    }

    #[test]
    fn a_site_says_its_near_line_once_and_only_within_its_reach() {
        let mut d = Delve { runs: vec![run("litany")], seed: 7.0, look: "altar" };
        assert!(d.frame(Some([-5.0, 0.0, 0.0])).is_empty(), "13 m off a 12 m reach");
        assert!(d.frame(Some([0.0, 5.0, 0.0])).is_empty(), "another storey");
        let said = d.frame(Some([0.0, 0.0, 0.0]));
        assert_eq!(said.len(), 1);
        assert!(!said[0].is_empty());
        assert!(d.frame(Some([10.0, 0.0, 0.0])).is_empty(), "said once");
    }

    #[test]
    fn a_dungeon_with_no_room_stands_no_site() {
        let d = DungeonData {
            loc: serde_json::json!({ "hasDungeon": true }),
            laid: dfo_scene::dungeon::DungeonLayout {
                blocks: Vec::new(),
                texture_table: [0; 6],
                start_marker: None,
                enter_marker: None,
            },
            markers: Vec::new(),
        };
        assert_eq!(Delve::new(&d, &Collider::new()).sites().count(), 0);
    }

    #[test]
    fn a_bay_dungeon_stands_sites_on_its_floor() {
        let Some(arena2) = dfo_assets::arena2_path() else { return };
        let span = dfo_intent::WORLD_PIXEL_SPAN;
        for (region, location) in [
            ("Daggerfall", "Castle Necromoghan"),
            ("Daggerfall", "Dunore Laboratory"),
            ("Daggerfall", "The Mastersmith Vaults"),
        ] {
            let place = dfo_intent::Place::Dungeon {
                px: span,
                py: span,
                kind: 0,
                region: region.into(),
                location: location.into(),
            };
            let loaded = crate::places::load(&arena2, &place, false).unwrap();
            let d = super::super::site::dungeon_of(&arena2, &place).unwrap();
            assert!(d.markers.iter().any(|m| !m.is_empty()), "{location}: its markers read");
            let c = super::super::collider_of(&loaded.scene);
            let delve = Delve::new(&d, &c);
            for s in delve.sites() {
                let probe = Probe(&c);
                assert!(probe.floor([s.x, s.y, s.z]).is_some(), "{location}: site {} on a floor", s.i);
            }
            assert!(delve.sites().count() > 0, "{location} stands no site");
        }
    }
}
