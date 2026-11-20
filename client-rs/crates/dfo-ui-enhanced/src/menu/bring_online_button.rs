//! Ports `src/ui/enhanced/bringOnlineButton.js`: the Bring online button on an offline character's tile in the Online
//! pane. A character that can only play offline gets a dead button whose words say why.
//!
//! No departures: the words and the order of the reasons are the JS's.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Sheet, View};

/// `CUSTOMS_OPEN`: no offline character comes online while customs is closed.
pub const CUSTOMS_OPEN: bool = false;

/// What the button says, and whether the character can only play offline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BringOnline {
    pub label: &'static str,
    pub offline_only: bool,
}

/// The one press the button has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BringOnlineRequest {
    Bring,
}

/// `bringOnlineButton(save, { realmCopy, customsOpen })`.
pub fn bring_online_button(test_room: bool, realm_copy: bool, customs_open: bool) -> BringOnline {
    let (label, offline_only) = if test_room {
        ("Test Room: offline only", true)
    } else if realm_copy {
        ("Copied from online: offline only", true)
    } else if !customs_open {
        ("Offline only", true)
    } else {
        ("Bring online", false)
    };
    BringOnline { label, offline_only }
}

/// The button at `r`: the primary press, or a disabled one whose words say why.
pub fn sheet(v: &View, r: Rect, b: BringOnline) -> Sheet<BringOnlineRequest> {
    let mut s = Sheet::new();
    s.button(v, r, b.label, Role::Primary, Look::disabled(b.offline_only), BringOnlineRequest::Bring);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    #[test]
    fn reasons_in_order_and_a_dead_button_has_no_hit() {
        assert_eq!(bring_online_button(true, true, true).label, "Test Room: offline only");
        assert_eq!(bring_online_button(false, true, true).label, "Copied from online: offline only");
        assert_eq!(bring_online_button(false, false, CUSTOMS_OPEN).label, "Offline only");
        let live = bring_online_button(false, false, true);
        assert_eq!(live, BringOnline { label: "Bring online", offline_only: false });
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let r = Rect::new(10.0, 10.0, 200.0, 38.0);
        assert!(sheet(&v, r, bring_online_button(false, false, false)).hits().is_empty());
        assert_eq!(sheet(&v, r, live).hit_at(20.0, 20.0), Some(BringOnlineRequest::Bring));
    }
}
