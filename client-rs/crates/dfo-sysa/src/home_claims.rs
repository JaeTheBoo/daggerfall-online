//! The home's claims mode as its boot told it (`src/systems/homeClaims.js`). Under `log` the home only writes down
//! what it would refuse, so a page path that serves a player differently once the home decides reads `on`.

/// The mode a home's boot told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClaimsMode {
    On,
    Log,
    #[default]
    Off,
}

/// The module's state: whether a session told the mode, and the mode.
#[derive(Clone, Debug, Default)]
pub struct HomeClaims {
    held: bool,
    mode: ClaimsMode,
}

impl HomeClaims {
    /// `setHomeClaims(session, claims)`: `claims` `"on"` or `"log"` with a session; anything else is off.
    pub fn set(&mut self, session: bool, claims: Option<&str>) {
        self.held = session;
        self.mode = match claims {
            Some("on") if session => ClaimsMode::On,
            Some("log") if session => ClaimsMode::Log,
            _ => ClaimsMode::Off,
        };
    }

    /// The mode as it stands.
    pub fn mode(&self) -> ClaimsMode {
        self.mode
    }

    /// `homeClaimsOn()`: the home refuses what it cannot prove. `lost` is the held session's `lost` flag now.
    pub fn on(&self, lost: bool) -> bool {
        self.mode == ClaimsMode::On && self.held && !lost
    }
}
