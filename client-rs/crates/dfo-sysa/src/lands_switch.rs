//! The lands past the Bay's switch (`src/systems/landsSwitch.js`): the Features row on the enhanced skin, on for
//! everyone online, and `?lands=off` the kill door offline.

/// What the page knows when the world host asks.
#[derive(Clone, Copy, Debug, Default)]
pub struct LandsAsk<'a> {
    /// `pageParam('lands')`.
    pub lands_param: Option<&'a str>,
    /// `isOnlinePage()`.
    pub online_page: bool,
    /// `onlineForcedPref('tamrielLands')`: Some on an online page that forces the row.
    pub forced: Option<bool>,
    /// `getPref('tamrielLands')`, truthy.
    pub pref: bool,
    /// `isEnhanced()`.
    pub enhanced: bool,
}

/// `tamrielLandsOn(search)`.
pub fn tamriel_lands_on(a: LandsAsk) -> bool {
    if a.lands_param == Some("off") && !a.online_page {
        return false;
    }
    let row = a.forced.unwrap_or(a.pref);
    row && (a.online_page || a.enhanced)
}
