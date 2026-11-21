//! The step through the Rift into the Shattered Hour (src/scenes/world.js sdEnterRealm): the Abyss end's Enter ask
//! answered by the Hour's hall staged over the Hollow's dungeon, its slot the Hour's, the player stood at its arrival.
//!
//! Two departures. The JS steps out to the Hollow's door outside first, then builds the realm; here the hall stands
//! straight over the dungeon, since no realm room exists past the hall itself. And the realm holds only while the
//! source still names the Hollow's dungeon: a move the server makes takes the player out of the Hour.

use dfo_intent::Place;

/// sdRealm.js SD_REALM_TEXT.lost: the realm would not build.
pub const TEXT_LOST: &str = "The way to the Shattered Hour is lost.";

/// The Hour held over a dungeon: its slot and the dungeon it stands over.
#[derive(Clone, Debug, PartialEq)]
pub struct Realm {
    pub slot: u32,
    pub over: Place,
}

/// The realm's hold on a frame's wanted place: None (the staged hall) while the source still names the dungeon the
/// realm stands over; otherwise the realm lapses and the wanted place stands.
pub fn want(realm: &mut Option<Realm>, want: Option<Place>) -> Option<Place> {
    match realm {
        Some(r) if want.as_ref() == Some(&r.over) => None,
        _ => {
            *realm = None;
            want
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dungeon() -> Place {
        Place::Dungeon { px: 1, py: 2, kind: 0, region: "R".into(), location: "Hollow".into() }
    }

    #[test]
    fn the_realm_holds_over_its_dungeon_and_lapses_on_a_move() {
        let mut r = Some(Realm { slot: 2, over: dungeon() });
        assert_eq!(want(&mut r, Some(dungeon())), None, "the hall stands");
        assert!(r.is_some());
        assert_eq!(want(&mut r, None), None);
        assert!(r.is_none(), "a move ends it");
        assert_eq!(want(&mut r, Some(dungeon())), Some(dungeon()));
    }
}
