//! The part of a ship's damage a ram lays and reads (`src/systems/naval/navalDamage.js` createShipDamage: `apply` and
//! `settle`, SHIP_STATES, STRUCK_AT). Sails, fires and the last blow's time are not here: a ram touches none of them.
//!
//! Could move to dfo-sea, beside its damage constants, once another port needs the whole model.

use dfo_js::to_int32;
use dfo_motor::jsmath::{max, min};
use dfo_sea::captain::STRUCK_AT;

/// A ship's state (`SHIP_STATES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipState {
    Afloat,
    Struck,
    Sinking,
    Sunk,
    Prize,
    Wrecked,
}

impl ShipState {
    /// The state a JS name stands for, or None for an unknown name.
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "afloat" => Self::Afloat,
            "struck" => Self::Struck,
            "sinking" => Self::Sinking,
            "sunk" => Self::Sunk,
            "prize" => Self::Prize,
            "wrecked" => Self::Wrecked,
            _ => return None,
        })
    }

    /// The state's JS name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Afloat => "afloat",
            Self::Struck => "struck",
            Self::Sinking => "sinking",
            Self::Sunk => "sunk",
            Self::Prize => "prize",
            Self::Wrecked => "wrecked",
        }
    }
}

/// A ship's hull, men and state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShipDamage {
    pub state: ShipState,
    pub hull: f64,
    pub max_hull: f64,
    pub crew: f64,
    pub max_crew: f64,
    /// A player's boat: she is wrecked at no hull, and never strikes.
    pub player: bool,
}

impl ShipDamage {
    /// Whether she still fights (`fighting()`).
    pub fn afloat(&self) -> bool {
        self.state == ShipState::Afloat
    }

    /// A hurt laid on her (`apply`): `hull` and `crew` cut to whole points, the hull never taken under `floor`.
    /// Answers the state it changed her to, or None.
    pub fn apply(&mut self, hull: f64, crew: f64, floor: f64) -> Option<ShipState> {
        if matches!(self.state, ShipState::Sunk | ShipState::Prize) {
            return None;
        }
        self.hull = max(min(self.hull, floor), self.hull - max(0.0, f64::from(to_int32(hull))));
        self.crew = max(0.0, self.crew - max(0.0, f64::from(to_int32(crew))));
        self.settle()
    }

    /// The state her numbers now call for (`settle`); answers the new state on a change, else None.
    pub fn settle(&mut self) -> Option<ShipState> {
        let was = self.state;
        if self.player {
            if self.hull <= 0.0 && self.state != ShipState::Wrecked {
                self.state = ShipState::Wrecked;
            }
        } else if matches!(self.state, ShipState::Afloat | ShipState::Struck) {
            let unmanned = self.max_crew > 0.0 && self.crew <= 0.0;
            if self.hull <= 0.0 {
                self.state = ShipState::Sinking;
            } else if self.state == ShipState::Afloat && (self.hull <= self.max_hull * STRUCK_AT || unmanned) {
                self.state = ShipState::Struck;
            }
        }
        (self.state != was).then_some(self.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ship(hull: f64, crew: f64) -> ShipDamage {
        ShipDamage { state: ShipState::Afloat, hull, max_hull: 900.0, crew, max_crew: 20.0, player: false }
    }

    #[test]
    fn floor_and_strike() {
        let mut s = ship(300.0, 20.0);
        assert_eq!(s.apply(250.9, 2.7, 225.0), Some(ShipState::Struck));
        assert_eq!((s.hull, s.crew), (225.0, 18.0));
        // a hull already under the floor keeps what it has
        let mut s = ship(100.0, 20.0);
        s.state = ShipState::Struck;
        assert_eq!(s.apply(10.0, 0.0, 225.0), None);
        assert_eq!(s.hull, 100.0);
    }

    #[test]
    fn unmanned_strikes_and_none_sinks() {
        let mut s = ship(800.0, 1.0);
        assert_eq!(s.apply(1.0, 5.0, 0.0), Some(ShipState::Struck));
        let mut s = ship(5.0, 5.0);
        assert_eq!(s.apply(9.0, 0.0, 0.0), Some(ShipState::Sinking));
        let mut p = ShipDamage { player: true, ..ship(5.0, 5.0) };
        assert_eq!(p.apply(9.0, 9.0, 0.0), Some(ShipState::Wrecked));
        let mut prize = ShipDamage { state: ShipState::Prize, ..ship(5.0, 5.0) };
        assert_eq!(prize.apply(9.0, 9.0, 0.0), None);
        assert_eq!(prize.hull, 5.0);
    }
}
