//! The outdoor scene hosts no other list stands (src/scenes/*Host.js), and the draws of the render passes they and
//! the combat list feed (`draw`). Each host is made once and stepped from the client's frame after the exterior's and
//! the dungeon's, reading the same [`HostFrame`] and writing into the same [`HostOut`]: sounds, lines and requests.
//! What a host would decide in the JS goes to the server as a request; a rule not yet in the app is a seam named in
//! the host's own file.

// shortcut: the hosts' answer doors (an escrow held, a fall heard, a caravan's choice ...) wait for the online driver
// (NetWorld) that calls them; drop this allow when dfo-app drives a NetWorld.
#![allow(dead_code)]

pub mod aurum;
pub mod caravan;
pub mod dragon;
pub mod draw;
pub mod monument;
pub mod ports;
pub mod rite;
pub mod serpent;
pub mod snow_cover;
pub mod wild_drop;
pub mod wild_escrow;
pub mod wild_seize;
pub mod witches;

pub use crate::hosts::combat::ask;
pub use crate::hosts::exterior::{HostFrame, HostOut};

/// This list's hosts and passes.
pub struct Scenes3Hosts {
    pub passes: draw::Passes,
    pub sheet: draw::FlatSheet,
    pub rite: rite::RiteSceneHost,
    pub serpent: serpent::SerpentHost,
    pub snow_cover: snow_cover::SnowCoverHost,
    pub caravan: caravan::CaravanHost,
    pub dragon_keep: dragon::DragonKeepHost,
    pub dragon_view: dragon::DragonView,
    pub witches: witches::WitchesHost,
    pub monuments: monument::Monuments,
    pub aurum: aurum::AurumHost,
    /// The town's map id under the player (the place's own; the online driver's seam until a place names it).
    pub town_map_id: Option<i64>,
    pub ports: ports::PortsHost,
    pub wild_drop: wild_drop::WildDropHost,
    pub wild_escrow: wild_escrow::WildEscrowHost,
    pub wild_seize: wild_seize::WildSeizeHost,
    /// The online session is live (the online driver's seam: none offline).
    pub wild_session: bool,
}

impl Scenes3Hosts {
    pub fn new(format: dfo_render::wgpu::TextureFormat) -> Scenes3Hosts {
        Scenes3Hosts {
            passes: draw::Passes::new(format),
            sheet: draw::FlatSheet::default(),
            rite: Default::default(),
            serpent: Default::default(),
            snow_cover: Default::default(),
            caravan: Default::default(),
            dragon_keep: Default::default(),
            dragon_view: Default::default(),
            witches: Default::default(),
            monuments: Default::default(),
            aurum: Default::default(),
            town_map_id: None,
            ports: ports::PortsHost,
            wild_drop: Default::default(),
            wild_escrow: Default::default(),
            wild_seize: Default::default(),
            wild_session: false,
        }
    }

    /// The hosts' frame, in world.js's order.
    pub fn step(&mut self, f: &HostFrame, out: &mut HostOut) {
        let online = self.wild_session;
        self.rite.frame(f, online, out);
        self.serpent.frame(f, out);
        self.snow_cover.tick(f);
        let feet = f.ground_at(f.eye[0], f.eye[2]).map(|y| [f.eye[0], y, f.eye[2]]);
        self.dragon_keep.tick(feet);
        self.witches.frame(f, self.town_map_id, online, out);
        self.monuments.frame(f);
        let alive = f.view.hud.health.0 > 0.0;
        self.wild_escrow.frame(f, self.wild_session, alive, out);
        // shortcut: whether a room signs the collect is the relay's room word, not in the app; none do here.
        self.wild_seize.frame(f, |_| false, out);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use dfo_intent::WorldView;

    static VIEW: std::sync::LazyLock<WorldView> = std::sync::LazyLock::new(WorldView::default);
    static STORE: std::sync::LazyLock<crate::store::Store> = std::sync::LazyLock::new(crate::store::Store::default);

    /// A frame at the shared clock `wall_ms`, outdoors, with nothing loaded.
    pub fn frame_at(wall_ms: f64) -> HostFrame<'static> {
        HostFrame {
            dt: 0.05,
            wall_ms,
            view: &VIEW,
            eye: [0.0, 1.7, 0.0],
            fwd: [0.0, 0.0, 1.0],
            outside: true,
            loaded: None,
            sea: None,
            enhanced: false,
            own_sounds: false,
            paused: false,
            fog: [0.5; 3],
            store: &STORE,
        }
    }
}
