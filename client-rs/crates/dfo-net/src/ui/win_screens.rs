//! The dfo-app window hosts' asks on the wire (see [`super`]): the presses the hosts in `dfo-app/src/hosts/windows`
//! make on their own screens, as the JS hosts they port send them.

use serde_json::{json, Value};

use super::args::Args;
use super::UiRoute;
use crate::account_routes::{Ask, Door};

/// The portal told to the character's home (src/systems/portalSay.js portalSaid, src/systems/realmHome.js `portal`).
const PORTAL_HOME: &str = "realmHome.js portal: the home's { t: 'portal', q, n, to } (no character-home link here yet)";

/// src/systems/portalBook.js PORTAL_BOOK_MAX (dfo-ui-world's, which this crate does not read).
const PORTAL_BOOK_MAX: usize = 10;

/// The portal book changed in the save, which the next checkpoint carries.
const BOOK_SAVE: &str = "portalBook.js: the save's book changed, then saved";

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
        // src/scenes/portalBookHost.js: the book is the save's (keepPortalSpot, forgetPortalSpot, then `saved`); a
        // spot opened is the stone's own door (portalStoneHost.js openToSpot), which asks as `portalStone` does
        ("portalBook", "keep") if a.is_empty() => UiRoute::Local(BOOK_SAVE),
        ("portalBook", "forget") if spot(a) => UiRoute::Local(BOOK_SAVE),
        ("portalBook", "open") if spot(a) => {
            UiRoute::Local("portalStoneHost.js openToSpot: the stone's door on the spot")
        }
        ("portalBook", _) => UiRoute::Refused,
        // src/scenes/townEconHost.js command: `/town strike` and `/town audit`, judged by the service
        ("town", "strike") => match a.u32("", 0).filter(|k| *k >= 1 && a.len() == 1) {
            Some(k) => towns("accountTowns.strike", "/v1/towns/strike", json!({ "map": k })),
            None => UiRoute::Refused,
        },
        ("town", "audit") => match (a.at(0), a.u32("", 1)) {
            (Some(r), Some(page)) if a.len() == 2 => {
                let region = r.parse::<i64>().map_or(Value::Null, Value::from);
                let body =
                    if page > 0 { json!({ "region": region, "page": page }) } else { json!({ "region": region }) };
                towns("accountTowns.audit", "/v1/towns/audit", body)
            }
            _ => UiRoute::Refused,
        },
        // the book sends it with the Watch's receipt for the walk (src/net/townEconBook.js witness)
        ("town", "witness") => UiRoute::Unported("townEconBook.js witness: the town with the Watch's receipt"),
        ("town", _) => UiRoute::Refused,
        _ => return None,
    };
    Some(r)
}

/// The map pixel a press names in its first two arguments, on the world's grid (src/net/realm/leapLaw.js leapPixelOk).
fn pixel(a: &Args) -> Option<(i32, i32)> {
    let (x, y) = (a.at(0)?.parse().ok()?, a.at(1)?.parse().ok()?);
    (dfo_intent::world_pixel_ok(x) && dfo_intent::world_pixel_ok(y)).then_some((x, y))
}

/// src/net/accountClient.js accountTowns: a session post waited ACCOUNT_ACT_WAIT_MS at most.
fn towns(route: &'static str, path: &str, body: Value) -> UiRoute {
    let mut ask = Ask::new(route, "POST", path.into(), Door::Session { wait_ms: Some(15_000) });
    ask.body = Some(body);
    UiRoute::Account(ask)
}

/// Whether a book press names one spot (src/systems/portalBook.js PORTAL_BOOK_MAX spots at most).
fn spot(a: &Args) -> bool {
    a.len() == 1 && a.usize("", 0).is_some_and(|i| i < PORTAL_BOOK_MAX)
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

    #[test]
    fn the_book_is_the_saves_and_a_spot_opens_through_the_stone() {
        assert_eq!(r("portalBook", "keep", &[]), Some(UiRoute::Local(BOOK_SAVE)));
        assert_eq!(r("portalBook", "forget", &["9"]), Some(UiRoute::Local(BOOK_SAVE)));
        assert!(matches!(r("portalBook", "open", &["0"]), Some(UiRoute::Local(l)) if l.contains("openToSpot")));
        assert_eq!(r("portalBook", "open", &["10"]), Some(UiRoute::Refused));
        assert_eq!(r("portalBook", "forget", &[]), Some(UiRoute::Refused));
        assert_eq!(r("portalBook", "keep", &["1"]), Some(UiRoute::Refused));
    }

    fn sent(r: Option<UiRoute>) -> (String, String, Value) {
        match r {
            Some(UiRoute::Account(a)) => (a.method.to_string(), a.path, a.body.unwrap_or_default()),
            other => panic!("not an account ask: {other:?}"),
        }
    }

    #[test]
    fn the_town_words_ask_the_registry() {
        let post = |p: &str, b: Value| ("POST".to_string(), p.to_string(), b);
        assert_eq!(sent(r("town", "strike", &["12"])), post("/v1/towns/strike", json!({ "map": 12 })));
        assert_eq!(sent(r("town", "audit", &["17", "0"])), post("/v1/towns/audit", json!({ "region": 17 })));
        let paged = json!({ "region": 61, "page": 2 });
        assert_eq!(sent(r("town", "audit", &["61", "2"])), post("/v1/towns/audit", paged));
        assert_eq!(sent(r("town", "audit", &["", "0"])), post("/v1/towns/audit", json!({ "region": null })));
        assert_eq!(r("town", "strike", &["0"]), Some(UiRoute::Refused));
        assert_eq!(r("town", "strike", &["x"]), Some(UiRoute::Refused));
        assert_eq!(r("town", "audit", &["17"]), Some(UiRoute::Refused));
        assert!(matches!(r("town", "witness", &["5", "1", "2"]), Some(UiRoute::Unported(_))));
    }
}
