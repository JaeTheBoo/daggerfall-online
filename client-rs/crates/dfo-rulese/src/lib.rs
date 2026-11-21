//! The rules still waiting after the scenes rounds: the enchant chain (src/systems/enchanting.js applyEnchantments and what it
//! calls), the rule parts of the scene files the scenes worker left (`scenes`), and the rule files no crate cited
//! (`files`). Each module names the JS file it ports and what it leaves out. The servers referee every outcome; the
//! rules the JS client still decides are listed in `crates/dfo-rulese/README.md` under CLIENT-DECIDES.

pub mod files;
pub mod scenes;
pub mod systems;
