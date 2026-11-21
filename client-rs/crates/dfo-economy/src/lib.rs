//! The economy's client rules, ported from the JS the servers also run: the market and its auctions
//! (`src/net/marketLaw.js`, `src/net/marketBook.js`, `src/net/marketArrivals.js`, the Market tab's rules in `src/ui`), player trade
//! (`src/net/tradeSession.js`, `src/systems/tradeActs.js`, `src/systems/tradeModes.js`, `src/systems/tradePack.js`), house vendors
//! (`src/net/vendorLaw.js`, `src/systems/vendorHouses.js`, `src/systems/vendorWaypoint.js`), banks (`src/systems/banking.js`,
//! `src/systems/bankActs.js`), gems (`src/systems/gems.js`), crafting writs (`src/net/craftWritLaw.js`) and mail (`src/net/mail.js`).
//!
//! The server decides: these rules show what the account service and the realm hold and predict what they will
//! answer. `conformance/economy.fixture.mjs` runs the JS and `tests/` hold every module to it; `js` is the shared helpers.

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
