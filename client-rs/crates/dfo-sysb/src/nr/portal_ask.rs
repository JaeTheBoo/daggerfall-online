//! Portal Stones asked of the realm (src/systems/portalAsk.js): where acts go through a home that holds the purse and
//! its claims are on, the sale is the judge's; elsewhere the stone's own sale runs on the page.

/// `portalsServed()`: acts go through a home (`act_through_home`), it holds the purse (`death_home_held`), and its
/// claims are `on` (`home_claims_on`).
pub fn portals_served(act_through_home: bool, death_home_held: bool, home_claims_on: bool) -> bool {
    act_through_home && death_home_held && home_claims_on
}
