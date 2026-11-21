//! A specialisation given up, for gold (src/systems/specReset.js): the price, what can pay it, and why a reset is
//! refused now. The reset itself pays gold and clears the path in the save: CLIENT-DECIDES today (src/systems/specReset.js
//! resetSpec), so the Rust client shows the refusal and leaves the act to the host.

use dfo_sheet::js::intl_number;

/// The price of a reset, one flat sum a family (src/systems/arcanePaths.js `SPEC_RESET_GOLD`).
pub const SPEC_RESET_GOLD: f64 = 200_000.0;

/// A specialisation family: the arcane paths or the martial ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// src/systems/arcanePaths.js, kept in `arcanePath`.
    Arcane,
    /// src/systems/martialPaths.js, kept in `martialPath`.
    Martial,
}

impl Family {
    /// The family by its name in the JS (`arcane`, `martial`); anything else is no family.
    pub fn of(name: &str) -> Option<Family> {
        match name {
            "arcane" => Some(Family::Arcane),
            "martial" => Some(Family::Martial),
            _ => None,
        }
    }
    /// `resetField(family)`: the entity field that keeps the family's path.
    pub fn field(self) -> &'static str {
        match self {
            Family::Arcane => "arcanePath",
            Family::Martial => "martialPath",
        }
    }
    /// The flag of the family's one ask, set on a reset.
    pub fn prompted(self) -> &'static str {
        match self {
            Family::Arcane => "pathPrompted",
            Family::Martial => "martialPrompted",
        }
    }
}

/// `resetGold(entity)`: the coins and letters, and online the Empire's account (never below 0; a value that is no
/// number counts 0). `account_gold` is None offline.
pub fn reset_gold(total_gold: f64, account_gold: Option<f64>) -> f64 {
    let acc = account_gold.filter(|g| !g.is_nan()).unwrap_or(0.0);
    total_gold + crate::js::max(0.0, acc)
}

/// `specResetRefusal(entity, family)`: why `family`'s path cannot be reset now, or None. `held` is whether the
/// family holds a path; `have` is [`reset_gold`].
pub fn spec_reset_refusal(family: Option<Family>, held: bool, have: f64, online: bool) -> Option<String> {
    if family.is_none() {
        return Some("No such specialization.".into());
    }
    if !held {
        return Some("You have no specialization of this kind to reset.".into());
    }
    if have >= SPEC_RESET_GOLD {
        return None;
    }
    let (g, h) = (intl_number(SPEC_RESET_GOLD), intl_number(have));
    Some(if online {
        format!("Resetting costs {g} gold. You have {h}.")
    } else {
        format!("Resetting costs {g} gold, paid in coins or letters of credit. You have {h}.")
    })
}

/// The word after a reset (`growth.spec.reset.done`).
pub fn spec_reset_done(name: &str) -> String {
    format!("{name} is reset.")
}
