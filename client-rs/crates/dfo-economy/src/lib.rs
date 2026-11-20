//! The economy's client rules, ported from the JS the servers also run: the market and its auctions
//! (`src/net/marketLaw.js`, `marketBook.js`, `marketArrivals.js`, the Market tab's rules in `src/ui`), player trade
//! (`src/net/tradeSession.js`, `src/systems/tradeActs.js`, `tradeModes.js`, `tradePack.js`), house vendors
//! (`src/net/vendorLaw.js`, `src/systems/vendorHouses.js`, `vendorWaypoint.js`), banks (`src/systems/banking.js`,
//! `bankActs.js`), gems (`src/systems/gems.js`), crafting writs (`src/net/craftWritLaw.js`) and mail (`src/net/mail.js`).
//!
//! The server decides: these rules show what the account service and the realm hold and predict what they will
//! answer. `conformance/economy.fixture.mjs` runs the JS (`conformance/economy/*.mjs`, one part each) and the tests in
//! `tests/` hold every module to its answers. `js` is the crate's one shared-helpers file.

pub mod bank;
pub mod craft_writ;
pub mod gems;
pub mod js;
pub mod mail;
pub mod market;
pub mod market_book;
pub mod market_screen;
pub mod trade;
pub mod trade_modes;
pub mod vendor;
