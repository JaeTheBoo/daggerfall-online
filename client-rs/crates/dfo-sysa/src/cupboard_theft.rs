//! `src/systems/cupboardTheft.js`: a stranger's cupboard shut on pieces of theirs. Where the server judges the theft it
//! rolls whether the character was seen and the page acts out its answer; elsewhere the host rolls as it always did.

/// What the host does with a cupboard's basket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CupboardTheft {
    /// No served theft: the host acts out `privatePropertyTheft(args)` itself.
    Local,
    /// The server is asked (`askTheft(basket, 'house')`); its answer is acted out by [`cupboard_told`].
    Asked,
}

/// `cupboardTheft`'s first step: whether the basket's theft is the server's (`theftServed(basket)`).
pub fn cupboard_theft(served: bool) -> CupboardTheft {
    if served {
        CupboardTheft::Asked
    } else {
        CupboardTheft::Local
    }
}

/// The effects the server's answer brings, in the JS's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TheftTold {
    /// `tallyCrimeGuildRequirements(player, true, 1)`: the Thieves Guild's tally.
    pub tally: bool,
    /// `setCrimeCommitted(player, CRIMES.Theft)`.
    pub crime: bool,
    /// `host.spawnCityGuards(true)`.
    pub guards: bool,
}

/// The server's answer (`None` for none, `Some(caught)`) acted out.
pub fn cupboard_told(told: Option<bool>) -> TheftTold {
    match told {
        None => TheftTold::default(),
        Some(caught) => TheftTold { tally: true, crime: caught, guards: caught },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn told_effects() {
        assert_eq!(cupboard_theft(false), CupboardTheft::Local);
        assert_eq!(cupboard_told(None), TheftTold::default());
        assert_eq!(cupboard_told(Some(false)), TheftTold { tally: true, crime: false, guards: false });
        assert_eq!(cupboard_told(Some(true)), TheftTold { tally: true, crime: true, guards: true });
    }
}
