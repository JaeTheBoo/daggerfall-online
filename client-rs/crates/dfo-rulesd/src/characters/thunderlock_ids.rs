//! The port's own guns' numbers (src/characters/thunderlockIds.js): the templates, their art archives, the Pistolet's
//! damage span and whether a shot flies as an orb. The orb's sampled colour (`orbColourFrom`, `noteOrbColour`) is
//! the drawing thread's; the Thunderlock and Pellet templates and `ammoTemplateFor` are dfo-items'.

pub use dfo_items::inventory::ammo_template_for;

pub const THUNDERLOCK_TEMPLATE: i64 = 560;
pub const PELLET_TEMPLATE: i64 = 561;
pub const PISTOLET_TEMPLATE: i64 = 562;
pub const THUNDERLOCK_ARCHIVE: i64 = 560;
pub const PELLET_ARCHIVE: i64 = 561;
pub const PISTOLET_ARCHIVE: i64 = 562;
/// The Pistolet's damage span, min and max (`PISTOLET_SPAN`).
pub const PISTOLET_SPAN: (f64, f64) = (4.0, 15.0);
/// The orb's flight archive and record (`ORB_ARCHIVE`, `ORB_RECORD`; record 1 is the impact flash).
pub const ORB_ARCHIVE: i64 = 378;
pub const ORB_RECORD: i64 = 0;
/// The orb's billboard scale (`ORB_SCALE`).
pub const ORB_SCALE: f64 = 0.85;

/// `isGunTemplate(templateIndex)`: one of the port's own guns.
pub fn is_gun_template(template: Option<f64>) -> bool {
    template == Some(THUNDERLOCK_TEMPLATE as f64) || template == Some(PISTOLET_TEMPLATE as f64)
}

/// `orbArchiveFor(item)`: the orb's archive for a gun's shot, None for a shaft.
pub fn orb_archive_for(template: Option<f64>) -> Option<i64> {
    is_gun_template(template).then_some(ORB_ARCHIVE)
}
