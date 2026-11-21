//! src/scenes/gsVitalsHost.js on the page: the vitals host itself is dfo-net's (`gs_hosts::vitals`), routed by the
//! combat list's `GsHostsHere`, and pumped with the others ([`super::pump`]). Here: the server's cut of the count read
//! from what the hosts told the game.

use dfo_net::gs_hosts::vitals::VitalsEvent;
use dfo_net::gs_hosts::HostEvent;

/// The server cut the count this frame (`vit`): the pools it wrote are the shown ones.
pub fn cut(told: &[HostEvent]) -> bool {
    told.iter().any(|e| matches!(e, HostEvent::Vitals(VitalsEvent::Cut)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_is_read() {
        assert!(cut(&[HostEvent::Vitals(VitalsEvent::Cut)]));
        assert!(!cut(&[HostEvent::Vitals(VitalsEvent::Died)]));
    }
}
