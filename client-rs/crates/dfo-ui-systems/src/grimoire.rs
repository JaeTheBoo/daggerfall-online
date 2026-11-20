//! The Grimoire dress: the GrimoireUI pack worn over the enhanced windows. [`dress`] holds the dress's choices, its
//! tones and its colour laws (`src/ui/grimoireDress.js`); [`art`] cuts the pack's pictures into the dress's pieces
//! (`src/ui/grimoireArt.js`). The JS dresses DOM windows with generated CSS; that CSS has no meaning here, so the
//! selector and rule rewriting (`inkCss`, `sayRule`, the surface marks) is not ported.

pub mod art;
pub mod dress;
