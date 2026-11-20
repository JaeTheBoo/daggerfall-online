//! The page's side of a theft the server judges (src/systems/stockTheft.js): whether the server takes it, and the
//! retry rule `askTheft` follows. The ask itself goes through the stock session the host holds.

/// How many times a cupboard's theft is asked while its pieces have not reached the home (`THEFT_TRIES`).
pub const THEFT_TRIES: u32 = 3;
/// What a thief who got no answer is told (`theftUnheardText`).
pub const THEFT_UNHEARD_TEXT: &str = "You hesitate, and take nothing.";

/// `theftServed(basket)`: the server counts Pickpocket, a stock session stands, and the basket holds something.
pub fn theft_served(server_counts_pickpocket: bool, stock_session: bool, basket_len: usize) -> bool {
    server_counts_pickpocket && stock_session && basket_len > 0
}

/// One answer of the server's to a theft ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TheftStep {
    /// The theft was judged: caught or not. `askTheft` answers `{ caught }`.
    Judged(bool),
    /// Ask again after PACK_WATCH_MS, the pack read first for a cupboard.
    Again,
    /// No answer: nothing moved (`askTheft` answers null).
    Unheard,
}

/// `askTheft`'s rule for answer number `n` (from 0) on a `house` cupboard or a shop's counter: `ok` with
/// `caught === true`, or the refusal's `why`. Only an `untaken` refusal on a cupboard asks again, up to
/// THEFT_TRIES asks.
pub fn theft_step(house: bool, n: u32, ok: bool, caught: bool, why: Option<&str>) -> TheftStep {
    if ok {
        return TheftStep::Judged(caught);
    }
    let tries = if house { THEFT_TRIES } else { 1 };
    if why == Some("untaken") && n + 1 < tries {
        TheftStep::Again
    } else {
        TheftStep::Unheard
    }
}
