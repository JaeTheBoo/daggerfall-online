//! The mobile's renderer dress (src/characters/enemy/foeLook.js, SetupDemoEnemy.cs): a Spectral row wears the ghost
//! shader, a mod's word may lay it on any mobile, and a NoShadow row casts none.

use crate::basics::{basics, Basics, Behaviour};

/// Whether a mobile wears the ghost shader: a Spectral row, or `mod_says` (a mod's registered word for it).
pub fn foe_wears_ghost(row: Option<&Basics>, mod_says: bool) -> bool {
    row.is_some_and(|r| r.behaviour == Behaviour::Spectral) || mod_says
}

/// The batch's dress: (ghost, no shadow).
pub fn setup_foe_look(mobile_type: u16, mod_says: bool) -> (bool, bool) {
    let row = basics(mobile_type);
    (foe_wears_ghost(row, mod_says), row.is_some_and(|r| r.no_shadow == Some(true)))
}
