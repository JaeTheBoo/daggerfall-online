//! The page's half of one held foe's blow at another (src/scenes/gsMaulHost.js `createGsMauls`). Where the game server
//! holds both foes, the page rolls nothing: at the swing's damage frame it asks the server (`swing` with `at`), and
//! plays what the server answers (`maul`): the hit or the miss, with the server's number. So it is for my held ally
//! and a foe whose brain the server runs (`fo`).

use serde_json::{json, Value};

/// How long an asked blow's own terms (its shaft) wait for the verdict, ms.
pub const MAUL_KEPT_MS: f64 = 5000.0;
/// The most asked blows kept at once: past it the oldest is forgotten, and its verdict plays as a plain blow.
pub const MAULS_KEPT: usize = 64;

/// A verdict to play: the swinger, the struck foe (a held one's number, or the server's own `fo`), the server's
/// number, a miss (`far`) and whether a shaft carried it.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub swinger: u64,
    pub struck: u64,
    /// The struck foe is the server's own (`fo`), not a held one.
    pub server_foe: bool,
    pub d: f64,
    pub far: bool,
    pub shaft: bool,
}

/// Who the asked blow strikes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Struck {
    /// Another held foe, by its number.
    Held(u64),
    /// A foe whose brain the server runs, as its pool names it (`{ i, xs }`).
    Server { i: u64, xs: bool },
}

fn key_of(i: u64, struck: Struck) -> String {
    match struck {
        Struck::Held(at) => format!("{i}:{at}"),
        Struck::Server { i: on, xs } => format!("{i}:{}{on}", if xs { 'x' } else { 'f' }),
    }
}

/// The blows asked and not answered.
#[derive(Default)]
pub struct Mauls {
    /// Each asked blow's shaft flag and when it was asked, by `swinger:struck`.
    asked: Vec<(String, bool, f64)>,
}

impl Mauls {
    /// `ask`: the blow of my own held foe `i` came due (or its shaft met), the caller having checked the server rolls
    /// it (`serves` / `serverFoe`). Answers the `swing` frame for the socket.
    // shortcut: nothing in dfo-app swings a held foe yet (the pools are hostCombat's, combat2's); the swing's damage
    // frame calls this once the pool stands.
    #[allow(dead_code)]
    pub fn ask(&mut self, i: u64, struck: Struck, shaft: bool, now: f64) -> Value {
        self.asked.retain(|(_, _, at)| now - *at <= MAUL_KEPT_MS);
        let key = key_of(i, struck);
        self.asked.retain(|(k, _, _)| *k != key);
        let over = (self.asked.len() + 1).saturating_sub(MAULS_KEPT);
        self.asked.drain(..over);
        self.asked.push((key, shaft, now));
        let mut f = match struck {
            Struck::Held(at) => json!({ "t": "swing", "i": i, "at": at }),
            Struck::Server { i: on, xs } => {
                let mut f = json!({ "t": "swing", "i": i, "fo": on });
                if xs {
                    f["xs"] = json!(1);
                }
                f
            }
        };
        if shaft {
            f["sh"] = json!(1);
        }
        f
    }

    /// `verdict`: one `maul` frame, played where both foes are here (`here(n)`, a held foe of this page's). Answers
    /// the row to play, or None.
    pub fn verdict(&mut self, frame: &Value, _now: f64, here: &dyn Fn(u64) -> bool) -> Option<Played> {
        let Ok(dfo_wire::gs::down::Down::Maul(m)) = dfo_wire::gs::down::Down::from_value(frame) else { return None };
        let (swinger, struck, server_foe, key) = match (m.fo, m.i, m.at) {
            // my ally swung at the server's foe; or the server's foe swung at my held one (no ask of mine)
            (Some(fo), Some(i), _) => (i, fo, true, Some(key_of(i, Struck::Server { i: fo, xs: m.xs == Some(1) }))),
            (Some(fo), None, Some(at)) => (fo, at, true, None),
            (None, Some(i), Some(at)) => (i, at, false, Some(key_of(i, Struck::Held(at)))),
            _ => return None,
        };
        let kept = key.and_then(|k| self.asked.iter().position(|(a, _, _)| *a == k)).map(|at| self.asked.remove(at));
        // a foe of the server's own is found in the pool of the held foe it fought: only the held side is checked
        let mine =
            if server_foe { here(if m.i.is_some() { swinger } else { struck }) } else { here(swinger) && here(struck) };
        mine.then(|| Played {
            swinger,
            struck,
            server_foe,
            d: m.d,
            far: m.far == Some(1),
            shaft: kept.is_some_and(|k| k.1),
        })
    }

    /// `forget`: the room was left or the socket closed.
    pub fn forget(&mut self) {
        self.asked.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_asked_shaft_plays_its_verdict_as_a_shaft_once() {
        let mut m = Mauls::default();
        assert_eq!(m.ask(2, Struck::Held(5), true, 0.0), json!({ "t": "swing", "i": 2, "at": 5, "sh": 1 }));
        let here = |_: u64| true;
        let v = json!({ "t": "maul", "i": 2, "at": 5, "d": 7 });
        let p = m.verdict(&v, 10.0, &here).unwrap();
        assert!(p.shaft && !p.far && p.d == 7.0);
        assert!(!m.verdict(&v, 20.0, &here).unwrap().shaft, "the second plays as a plain blow");
        assert_eq!(m.verdict(&v, 20.0, &|n| n != 5), None, "the struck foe is not here");
    }

    #[test]
    fn the_servers_foe_side_and_the_lapse() {
        let mut m = Mauls::default();
        let f = m.ask(2, Struck::Server { i: 9, xs: true }, false, 0.0);
        assert_eq!(f, json!({ "t": "swing", "i": 2, "fo": 9, "xs": 1 }));
        m.ask(3, Struck::Held(4), true, MAUL_KEPT_MS + 1.0);
        assert_eq!(m.asked.len(), 1, "the first lapsed");
        let p = m.verdict(&json!({ "t": "maul", "fo": 9, "at": 2, "d": 1, "far": 1 }), 0.0, &|n| n == 2).unwrap();
        assert!(p.server_foe && p.far && p.swinger == 9);
    }
}
