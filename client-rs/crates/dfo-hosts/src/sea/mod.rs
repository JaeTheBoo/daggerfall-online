//! The sea's display side from src/scenes (sailing, naval, Deep Waters, quays, harbours): ships' looks, crews'
//! bodies and sounds. The server decides every outcome.
//!
//! The sea's scene hosts' display side (src/scenes: src/scenes/portHost.js, src/scenes/serpentHost.js, src/scenes/oceanHolesHost.js, src/scenes/crewAshore.js,
//! src/scenes/comeSailAway/comeSailAwayAboard.js, src/scenes/naval/navalFeel.js, src/scenes/naval/navalFlames.js, src/scenes/naval/navalTally.js, src/scenes/naval/passageHelm.js): what the
//! port's places show, the sea serpent's cues and telegraphs, a passenger's place on a moving deck, a broadside's feel,
//! the deck fires, the volley's tally line, the passenger's helm and the ocean pits' records. Nothing here decides an
//! outcome: a blow, a coil, a wreck and a fare are the server's and the rule crates'.
//!
//! - [`port`]: the shipyard's and lighthouse's people, rows, words, lamp light, glow and beams.
//! - [`serpent`]: the serpent's sound and spray cues, its telegraphs on the sea and its bar's attack row.
//! - [`aboard`]: a place on a deck in a boat's own frame, carried by her bob.
//! - [`feel`]: near misses, the blow's side, a magazine's late blast and a burning deck's smoke line.
//! - [`flames`]: the deck fires' billboards.
//! - [`tally`]: the last volley's hits, shown on the HUD.
//! - [`passage`]: a passenger's keys and helm card.
//! - [`ocean_holes`]: the pits' sliders and the records their discs and miasma are drawn from.
//! - [`crew`]: a companion's person seed, the same in every place.

pub mod aboard;
pub mod aim_camera;
pub mod boats;
pub mod cabin;
pub mod crew;
pub mod crew_ashore;
pub mod crew_roster;
pub mod deep;
pub mod deep_decor;
pub mod deep_host;
pub mod feel;
pub mod figurehead;
pub mod fit_stage;
pub mod flags;
pub mod flames;
pub mod held_tasks;
pub mod helm_hull;
pub mod ketch;
pub mod lane_ships;
pub mod life;
pub mod loads;
pub mod naval_berth;
pub mod ocean_holes;
pub mod passage;
pub mod passage_berths;
pub mod pool;
pub mod port;
pub mod ports;
pub mod quays;
pub mod serpent;
pub mod sound;
pub mod spawn;
pub mod tally;

pub type V3 = [f64; 3];

/// src/systems/livingWorld/seed.js textSeed: FNV-1a over a string's UTF-16 code units.
pub fn fnv_utf16(s: &str) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for c in s.encode_utf16() {
        h = (h ^ u32::from(c)).wrapping_mul(0x01000193);
    }
    h
}

/// Math.sin and Math.cos as V8 answers them.
pub(crate) fn js_sin(x: f64) -> f64 {
    dfo_motor::jsmath::sin(x)
}
pub(crate) fn js_cos(x: f64) -> f64 {
    dfo_motor::jsmath::cos(x)
}
