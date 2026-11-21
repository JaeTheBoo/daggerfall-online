//! src/scenes/gsVitalsHost.js on the page: the vitals host itself is dfo-net's (`gs_hosts::vitals`), routed by the
//! combat list's `GsHostsHere`. Here: the server's cut of the count read from what the hosts told the game, and the
//! vitals pump the JS runs with the session's own after each frame, with the held report's timer. Online the session
//! is the driver's seat lent to the combat list, so the driver's own pump does not run it.

use dfo_net::gs_hosts::vitals::{VitalsCtx, VitalsEvent};
use dfo_net::gs_hosts::{HostEvent, Mode};
use serde_json::Value;

use crate::hosts::combat::gs::GsHostsHere;

/// The server cut the count this frame (`vit`): the pools it wrote are the shown ones.
pub fn cut(told: &[HostEvent]) -> bool {
    told.iter().any(|e| matches!(e, HostEvent::Vitals(VitalsEvent::Cut)))
}

/// gsShadowHost.js pump, the vitals' part: a report when the pools moved (at most every GS_VIT_REPORT_MS), and one the
/// pace held when its timer is due.
// shortcut: the held foes' and the wear host's pumps wait for the online driver: the wear reads the save's piece uids,
// which the view's pack does not carry, and the led pump the room's frame.
pub fn pump(here: &mut GsHostsHere, now: f64, mode: Mode) {
    let (v, ctx) =
        (here.vitals(), VitalsCtx { live: here.hosts.foes.live(), mode, cast_seen: here.hosts.magic.seen() });
    let Some(session) = here.session.as_mut() else { return };
    let send = &mut |f: &Value| session.send_frame(f);
    if here.hosts.vitals.timer_at().is_some_and(|t| now >= t) {
        here.hosts.vitals.fire_timer(now, &ctx, &v, send);
    } else {
        here.hosts.vitals.pump(now, &ctx, &v, send);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_is_read_and_no_session_pumps_nothing() {
        assert!(cut(&[HostEvent::Vitals(VitalsEvent::Cut)]));
        assert!(!cut(&[HostEvent::Vitals(VitalsEvent::Died)]));
        let mut here = GsHostsHere::new(None, false);
        pump(&mut here, 0.0, Mode::Dungeon);
        assert!(here.session.is_none() && here.hosts.vitals.timer_at().is_none());
    }
}
