//! The HUD's renown bar (`src/ui/hud/hudRenown.js` `renownHudView`): the level, how far into it, the XP a pending
//! award would add, and the bar's words. The curve is dfo-netrest's port of `src/net/renown.js`.

use dfo_netrest::laws::renown::{grouped_xp, renown_for_xp, renown_progress, RENOWN_MAX};

use crate::js::is_safe_integer;

pub const RENOWN_HUD_TOP: &str = "Highest";

/// `renownHudView(level, xp, pending)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct RenownHudView {
    pub level: f64,
    pub bar: bool,
    pub frac: f64,
    pub ghost: f64,
    pub text: String,
}

/// `renownHudView(level, xp, pending)`: None for a level off the curve; no bar where the XP does not make that level.
pub fn renown_hud_view(level: f64, xp: f64, pending: f64) -> Option<RenownHudView> {
    if !is_safe_integer(level) || !(1.0..=RENOWN_MAX).contains(&level) {
        return None;
    }
    let plain = |bar, frac, text: &str| RenownHudView { level, bar, frac, ghost: 0.0, text: text.into() };
    if !is_safe_integer(xp) || xp < 0.0 || renown_for_xp(xp) != level {
        return Some(plain(false, 0.0, ""));
    }
    let p = renown_progress(xp);
    if p.need <= 0.0 {
        return Some(plain(true, 1.0, RENOWN_HUD_TOP));
    }
    let more = if pending.is_finite() && pending > 0.0 { pending.trunc() } else { 0.0 };
    Some(RenownHudView {
        level,
        bar: true,
        frac: p.frac,
        ghost: crate::js::min(1.0 - p.frac, more / p.need),
        text: format!("{} / {} XP", grouped_xp(p.into), grouped_xp(p.need)),
    })
}
