//! `src/net/wedSession.js`: a proposal's bounds and why it came to nothing, in words. The manager that sends the wed frames
//! and calls the account service's half of the wedding is the host's session glue, not ported here.
//!
//! Full paths of the JS this module ports: `src/net/wedSession.js`.

/// `src/net/wedSession.js` WED_ASK_TTL_MS.
pub const WED_ASK_TTL_MS: f64 = 60_000.0;
/// `src/net/wedSession.js` WED_DONE_WAIT_MS.
pub const WED_DONE_WAIT_MS: f64 = 20_000.0;
/// `src/net/wedSession.js` WED_REASK_MS.
pub const WED_REASK_MS: f64 = 30_000.0;
/// `src/net/wedSession.js` WED_INCOMING_MAX.
pub const WED_INCOMING_MAX: usize = 4;

/// `src/net/wedSession.js` `wedWhyText(why, name)`: why a proposal came to nothing (`name` the other player, 'They' for none).
pub fn wed_why_text(why: &str, name: &str) -> String {
    match why {
        "declined" => format!("{name} declined your proposal."),
        "busy" => format!("{name} cannot answer a proposal now."),
        "temple" => "Weddings take place in a temple. Both of you must stand inside one.".into(),
        "house" => "Only characters who belong to a house (Project Legacy) can wed in the realm.".into(),
        "wed" => format!("{name} is wed already."),
        "timeout" => "No answer came, and the proposal lapsed.".into(),
        "cancelled" => format!("{name} took the proposal back."),
        "refused" => "The temple could not record the wedding.".into(),
        _ => "The wedding did not happen.".into(),
    }
}

/// `src/net/wedSession.js` `wedMineText(why)`: why I cannot wed now.
pub fn wed_mine_text(why: &str) -> &'static str {
    match why {
        "house" => "Only a character who belongs to a house (Project Legacy) can wed in the realm.",
        "wed" => "You are wed already.",
        "temple" => "Weddings take place in a temple. Stand inside one together.",
        "busy" => "Not now.",
        _ => "The wedding did not happen.",
    }
}
