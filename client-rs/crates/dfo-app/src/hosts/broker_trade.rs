//! The Sigil Broker at the gate omen's cage site (pkg-panels-trade): src/scenes/sigilBrokerPool.js createSigilBroker's
//! place, cage door and press, over dfo-tail's pure rules (`sigil::pool`). The omen's site is the Bay gate's
//! (rite_feed.rs `cage_site`, gateOmen.js cageSite); her door opens when the faithful's rite is broken (the hub's word,
//! rite.rs `is_broken`). A press on her that opens her window asks the `broker` screen's `Open`, which dfo-net turns
//! into `open.want_door(Some("broker"))` (world.js openBroker).
//!
//! The JS's pool cap (one Broker a page) is lifted: she stands wherever the omen's site is held.
// shortcut: no sprite, cage mesh or collider walls (drawBody, standCage, standPost) and her yaw is not drawn; the press is
// a reach and facing test on her feet, not player/activate.js rayObb on her turned box; upgrade with a billboard pass and
// the eye's ray over the scene's boxes.

use dfo_events::gate::law::gate_spot_local;
use dfo_events::gate::rite::{cage_stands, rite_local_of, rite_window, RITE_GRACE_MS};
use dfo_intent::Intent;
use dfo_tail::sigil::pool::{broker_place, cage_spot, press, BrokerPlace, CageDoor, Press, BROKER_REACH};
use dfo_terrain::sampler::TERRAIN_SIZE;

use crate::hosts::combat::ask;
use crate::hosts::exterior::{HostFrame, HostOut};

/// The Broker's host: where she stands this frame and her cage's door.
#[derive(Debug, Default)]
pub struct BrokerHost {
    /// Her place, or None while no cage stands (or her pixel is not built).
    pub at: Option<BrokerPlace>,
    door: CageDoor,
    /// Whether the gone line was owed (she stood last frame).
    stood: Option<f64>,
}

impl BrokerHost {
    /// One frame: `site` the omen's cage site `(day, px, py)`, `freed(day, px, py)` the rite broken.
    pub fn frame(
        &mut self,
        f: &HostFrame,
        site: Option<(f64, f64, f64)>,
        freed: &dyn Fn(f64, f64, f64) -> bool,
        out: &mut HostOut,
    ) {
        let now = f.wall_ms;
        let ground = f.loaded.and_then(|l| l.ground.as_ref());
        self.at = match (site, ground) {
            (Some((day, px, py)), Some(g)) if f.outside => {
                let (tx, ty) = g.origin();
                // the pixel's south-west corner in the scene (rite.rs's frame for rite_local_of)
                let t = [(px as i32 - tx) as f64 * TERRAIN_SIZE, 0.0, -(py as i32 - ty) as f64 * TERRAIN_SIZE];
                let spot = cage_spot(rite_local_of(day), gate_spot_local(day));
                broker_place(site, cage_stands(day, now), spot, t, |x, z| f.ground_at(x, z).unwrap_or(f64::NAN))
            }
            _ => None,
        };
        match self.at {
            Some(at) => {
                let near = Some(((f.eye[0] - at.feet[0]).powi(2) + (f.eye[2] - at.feet[2]).powi(2)).sqrt());
                if self.door.tend(at.day, now, freed(at.day, at.px, at.py), f64::NAN, near) {
                    out.says.push(dfo_tail::sigil::pool::text::FREED.to_string());
                }
                self.stood = Some(at.day);
            }
            None => {
                // sigilBrokerPool.js frame: midnight takes her away
                if self.stood.take().is_some() && site.is_none() {
                    out.says.push(dfo_tail::sigil::pool::text::GONE.to_string());
                }
            }
        }
    }

    /// The frame's presses: an Activate within her reach, facing her, is a press on her (`activate(key, 'grab')`).
    pub fn press(&self, intents: &[Intent], eye: [f64; 3], fwd: [f64; 3], now: f64, out: &mut HostOut) {
        let Some(at) = self.at else { return };
        if !intents.iter().any(|i| matches!(i, Intent::Activate)) {
            return;
        }
        let (dx, dz) = (at.feet[0] - eye[0], at.feet[2] - eye[2]);
        let d = (dx * dx + dz * dz).sqrt();
        let fl = (fwd[0] * fwd[0] + fwd[2] * fwd[2]).sqrt();
        // CLIENT-DECIDES: facing her within ~45 degrees stands in for the eye's ray meeting her box
        if d > BROKER_REACH || (d > 0.5 && fl > 0.0 && (dx * fwd[0] + dz * fwd[2]) / (d * fl) < 0.7) {
            return;
        }
        match press("grab", self.door.open, now, rite_window(at.day).1 + RITE_GRACE_MS) {
            Press::Say(line) => out.says.push(line.to_string()),
            Press::Open => out.intents.push(ask("broker", "Open", Vec::new())),
        }
    }
}
