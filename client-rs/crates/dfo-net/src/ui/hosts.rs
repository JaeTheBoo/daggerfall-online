//! The dfo-app window hosts' asks on the wire (see [`super`]): the presses the hosts in `dfo-app/src/hosts/windows`
//! make on their own screens, as the JS hosts they port send them.

use super::args::Args;
use super::UiRoute;

/// The portal told to the character's home (src/systems/portalSay.js portalSaid, src/systems/realmHome.js `portal`).
const PORTAL_HOME: &str = "realmHome.js portal: the home's { t: 'portal', q, n, to } (no character-home link here yet)";

/// The route for `screen`'s `verb`, or None when `screen` is not one of these hosts'.
pub fn route(screen: &str, verb: &str, a: &Args) -> Option<UiRoute> {
    let r = match (screen, verb) {
        // src/scenes/portalStoneHost.js standPortal: the place, the stone and the portal are the page's; the far
        // end is told to the home, which spends its own copy of the stone
        ("portalStone", "open") => match pixel(a) {
            Some(_) => UiRoute::Unported(PORTAL_HOME),
            None => UiRoute::Refused,
        },
        ("portalStone", _) => UiRoute::Refused,
        // src/scenes/wagon/wagonWardenHost.js: the watch's throw, heard on the relay, moves my own save's wagon
        // (src/systems/horse/horseCart.js adoptYeet); the save and the cell frame carry the landing, no ask of its own
        ("wagonWarden", "adoptYeet") if a.len() == 4 && (0..4).all(|i| a.f64("", i).is_some()) => {
            UiRoute::Local("horseCart.js adoptYeet: my save's wagon moved to the throw's landing")
        }
        ("wagonWarden", _) => UiRoute::Refused,
        _ => return None,
    };
    Some(r)
}

/// The map pixel a press names in its first two arguments, on the world's grid (src/net/realm/leapLaw.js leapPixelOk).
fn pixel(a: &Args) -> Option<(i32, i32)> {
    let (x, y) = (a.at(0)?.parse().ok()?, a.at(1)?.parse().ok()?);
    (dfo_intent::world_pixel_ok(x) && dfo_intent::world_pixel_ok(y)).then_some((x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(screen: &str, verb: &str, args: &[&str]) -> Option<UiRoute> {
        let all: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        route(screen, verb, &Args::new(&all))
    }

    #[test]
    fn a_portal_pick_is_told_to_the_home() {
        assert_eq!(r("portalStone", "open", &["3", "4", "Wayrest"]), Some(UiRoute::Unported(PORTAL_HOME)));
        assert_eq!(r("portalStone", "open", &["-40", "1450", "Past the Bay"]), Some(UiRoute::Unported(PORTAL_HOME)));
        assert_eq!(r("portalStone", "open", &["9000", "4", "x"]), Some(UiRoute::Refused));
        assert_eq!(r("portalStone", "open", &[]), Some(UiRoute::Refused));
        assert_eq!(r("portalStone", "spend", &[]), Some(UiRoute::Refused));
        assert_eq!(r("heldmap", "Close", &[]), None);
    }

    #[test]
    fn a_thrown_wagon_moves_my_own_save() {
        assert!(matches!(r("wagonWarden", "adoptYeet", &["1", "2.5", "3", "-4"]), Some(UiRoute::Local(_))));
        assert_eq!(r("wagonWarden", "adoptYeet", &["1", "2", "3"]), Some(UiRoute::Refused));
        assert_eq!(r("wagonWarden", "adoptYeet", &["1", "2", "3", "NaN"]), Some(UiRoute::Refused));
        assert_eq!(r("wagonWarden", "throw", &[]), Some(UiRoute::Refused));
    }
}
