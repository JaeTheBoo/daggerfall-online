//! The trade panels' rules over what the service and the relay said (pkg-panels-trade): pure models the live feeds
//! (panels/netfeed_trade.rs) hand to the windows. Each cites the JS it ports.

pub mod eg;
pub mod eg_hud;
pub mod market;
// shortcut: the vendor tab's and the Work tab's models wait on their windows (no Rust screen draws the stall or the
// guild writs yet); they are tested here and called once those screens read a feed.
#[allow(dead_code)]
pub mod vendor;
#[allow(dead_code)]
pub mod work;
