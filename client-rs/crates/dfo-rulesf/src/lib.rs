//! The rules-side JS files no crate named by full path (the list `left-rules.txt`): what the client shows and the
//! intents it sends. Each module names the JS file it ports by its full path and what it leaves out. The servers
//! referee every outcome; the rules the JS client still decides are listed in `README.md` under CLIENT-DECIDES.

pub mod characters;
pub mod combat;
pub mod net;
pub mod player;
pub mod systems;
