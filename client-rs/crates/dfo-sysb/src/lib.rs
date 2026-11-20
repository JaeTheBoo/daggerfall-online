//! The remaining game systems' client rules, list b: the src/systems files no other crate ports. Each module names
//! the JS file it ports. The servers referee every outcome; the rules the JS client still decides are listed in
//! the crate's report under CLIENT-DECIDES. Drawing, sound and DOM parts belong to the drawing crates.
//!
//! The modules: `naval` ports src/systems/naval/*, `nr` the files from n to r, `sw` the files from s to w.

pub mod js;
pub mod naval;
pub mod nr;
pub mod sw;
pub mod swb;
