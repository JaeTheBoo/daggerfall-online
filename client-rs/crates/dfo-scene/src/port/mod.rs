//! A port town's places, the port's own geometry in each place's own frame (y up, its front along +z): the lighthouse
//! (`src/world/lighthouseModel.js`) and the shipyard (`src/world/shipyardModel.js`), built with the yards' face kit
//! (`crate::merchant::kit`) under the port's pictures (`src/world/portArt.js` PORT_ARCHIVE). Procedural: no ARENA2
//! bytes are read.

pub mod art;
pub mod lighthouse;
pub mod quay;
pub mod shipyard;

/// src/world/portArt.js PORT_ARCHIVE.
pub const PORT_ARCHIVE: u32 = 38231;

/// src/world/portArt.js PORT_REC: each material's record in PORT_ARCHIVE.
pub mod rec {
    pub const WOOD: u32 = 0;
    pub const PLANK: u32 = 1;
    pub const SHINGLE: u32 = 2;
    pub const HAY: u32 = 3;
    pub const DIRT: u32 = 4;
    pub const GRAVEL: u32 = 5;
    pub const WATER: u32 = 6;
    pub const IRON: u32 = 7;
    pub const STONE: u32 = 10;
    pub const WHITEWASH: u32 = 11;
    pub const SLATE: u32 = 13;
    pub const GLASS: u32 = 14;
    pub const WINDOW: u32 = 15;
    pub const ROPE: u32 = 16;
    pub const CANVAS: u32 = 17;
    pub const TAR: u32 = 18;
    pub const SAWDUST: u32 = 20;
    pub const HULL: u32 = 21;
    pub const COBBLE: u32 = 22;
    pub const DOOR: u32 = 23;
    pub const NOTICES: u32 = 24;
    pub const BRASS: u32 = 25;
    pub const SIGN_SHIPS: u32 = 26;
    pub const SIGN_CREW: u32 = 27;
    pub const FLAME: u32 = 28;
    pub const EMBERS: u32 = 29;
}

/// src/world/portSites.js PORT_FOOT: each place's half extents [hx, hz].
pub const SHIPYARD_FOOT: [f64; 2] = [11.0, 8.0];
pub const LIGHTHOUSE_FOOT: [f64; 2] = [6.5, 6.5];
