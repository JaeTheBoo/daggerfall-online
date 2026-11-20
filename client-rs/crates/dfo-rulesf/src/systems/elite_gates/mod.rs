//! Ports of `src/systems/eliteGates/`. The rest of the folder: `src/systems/eliteGates/spireVestiges.js` is
//! dfo-events `elite::spire::SpireHolder` (the holder step's Rallying Cry latch is the host's: it calls
//! `rallying_cry` when the holder's cry count changes), and `src/systems/eliteGates/egMix.js`'s mix of the Spire's
//! sound (createSpireMix, egBarkCull) is the drawing track's; its laws are dfo-events `elite::spire`.

pub mod eg_find;
