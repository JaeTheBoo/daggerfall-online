//! The trade panels' rules over what the service and the relay said (pkg-panels-trade): pure models the live feeds
//! (panels/netfeed_trade.rs) hand to the windows. Each cites the JS it ports.

pub mod eg;
pub mod eg_hud;
pub mod market;
// shortcut: the Work tab's model waits on its window; tested here, called once that screen reads a feed.
pub mod vendor;
#[allow(dead_code)]
pub mod work;
