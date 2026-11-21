//! The Elite Gates' drawing part (`src/world/eliteGates`): the mesh kit their made levels are built from and the
//! models it lays. The rule part (the halls' law, rooms, picks) is not here: the server decides it.

pub mod atmos;
/// Each band's own dress, painted in code (src/world/eliteGates/egBandArt.js).
pub mod band_art;
pub mod fall;
pub mod floors;
pub mod ground;
pub mod hero;
pub mod keyart;
pub mod kit;
pub mod platform;
pub mod platform_art;
pub mod room;
/// The ruin under and round a hall (src/world/eliteGates/egRuin.js).
pub mod ruin;
pub mod span;
pub mod underside;

/// src/world/eliteGates/pseudoArchives.js EG_BAND_ARCHIVES: each band's own picture archive.
pub const BAND_ARCHIVES: [u32; 4] = [38241, 38251, 38261, 38271];

/// src/world/eliteGates/egBandArt.js egBandArchive: band `band`'s archive, the band held to 0..3.
pub fn band_archive(band: i32) -> u32 {
    BAND_ARCHIVES[band.clamp(0, 3) as usize]
}
