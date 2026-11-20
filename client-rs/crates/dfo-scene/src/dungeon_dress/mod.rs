//! A dungeon's dressing laid by pure laws over its layout, the collider's answers handed in: its own campfires
//! (src/world/dungeon/dungeonFires.js, [`fires`]) and the seabed under its water (src/world/dungeon/dungeonFlora.js, [`flora`]). Every client stands the
//! same and nothing rides the wire. Standing the plants into the host's flat batches (standDungeonFlora's texture
//! reads) is the renderer's.

pub mod fires;
pub mod flora;

use crate::mat::Mat4;

pub type V3 = [f64; 3];

/// A layout marker: an editor marker (archive 199, `archive` None) or a fixed treasure (its archive), block-local.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub archive: Option<u32>,
    pub record: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A flat the layout stands, block-local (an RDB flat's y is its centre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DressFlat {
    pub archive: u32,
    pub record: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A door: its block-local matrix, its face's centre (an exit door's face; None for a model's action door), its
/// model and whether it is a dungeon-exit door (src/world/dungeon/dungeonLayout.js isDungeonExitDoor).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub matrix: Mat4,
    pub centre: Option<V3>,
    pub model_id: u32,
    pub exit: bool,
}

/// What the laws read of a block's layout (src/world/rdbLayout.js's fields of the same names).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DressLayout {
    pub markers: Vec<Marker>,
    pub start_markers: Vec<V3>,
    pub castle_block: bool,
    /// Native units; None or 10000 for a dry block.
    pub water_level: Option<f64>,
    pub flats: Vec<DressFlat>,
    pub action_doors: Vec<Door>,
    pub exit_doors: Vec<Door>,
    /// The static models' matrices.
    pub placements: Vec<Mat4>,
}

/// A laid block: its name, origin (x, z metres) and layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DressBlock {
    pub name: String,
    pub origin_x: f64,
    pub origin_z: f64,
    pub starting: bool,
    pub layout: Option<DressLayout>,
}

/// A layout fire row (the scene's `dungeonHearths`): its point, its foot (the classic size's; `law_foot` over it),
/// its size, and whether the law placed it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hearth {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub foot: Option<f64>,
    pub law_foot: Option<f64>,
    pub w: Option<f64>,
    pub h: Option<f64>,
    pub placed: bool,
}
