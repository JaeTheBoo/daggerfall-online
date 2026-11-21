//! The windows' door to the realm's crafts: `src/systems/item/craftDoor.js` `craftDoorServed` and `craftDoorPresses`.
//! The realm home's host sets the door (`setCraftDoor`, wiring); a window asks it for its presses, which go to the realm
//! where the crafts are the realm's and stay the host's own otherwise.

/// The host's door: whether the crafts are the realm's now, and a window's presses asked of the realm.
pub trait CraftDoor<T> {
    fn served(&self) -> bool;
    fn presses(&self, deps: T) -> T;
}

/// `craftDoorServed()`: whether acts go through a home now.
pub fn craft_door_served<T>(door: Option<&dyn CraftDoor<T>>) -> bool {
    door.is_some_and(|d| d.served())
}

/// `craftDoorPresses(deps)`: the realm's presses where the crafts are the realm's, else `deps` as the host built them.
pub fn craft_door_presses<T>(door: Option<&dyn CraftDoor<T>>, deps: T) -> T {
    match door {
        Some(d) if d.served() => d.presses(deps),
        _ => deps,
    }
}
