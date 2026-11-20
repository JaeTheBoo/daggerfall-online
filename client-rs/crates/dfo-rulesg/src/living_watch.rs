//! The turned watch (`// src/scenes/livingWorld/livingWatch.js`): a resident the watch's conversion took is followed
//! through the guard standing for them. While the guard stands the resident is lent to it; at its end they are slain
//! (cut down by the player), killed (cut down by any other hand) or sent back to their day (gone with no body, or not of
//! the watch).
//!
//! The port answers the deeds in order ([`WatchDeed`]); the host lays each on its town, as the JS calls the town.
//!
//! CLIENT-DECIDES: src/scenes/livingWorld/livingWatch.js:39 `watchStep`: the page decides a resident's end (slain,
//! killed, back) from its own guard's death. Server: the game server would need the town's residents and the guard's
//! killing blow to judge the deed.

/// The beats a guard's resident is looked for (a load's guard knows only the id) before it is let be.
pub const WATCH_WAIT: u32 = 600;

/// A resident as the watch reads it: its id, and whether it is of the watch.
#[derive(Clone, Debug, PartialEq)]
pub struct Resident {
    pub id: String,
    pub guard: bool,
}

/// A guard of the town's watch as it stands this beat.
#[derive(Clone, Debug, PartialEq)]
pub struct WatchGuard<T> {
    /// The host's handle for this guard (the JS compares the guard object itself).
    pub id: u64,
    /// Whether it is in the watch's list now (`guards.includes(g)`). A guard gone from the list is still handed in,
    /// as the JS still holds the object, so its end is read from its last state.
    pub standing: bool,
    /// The resident it was stood from (`livingFrom`): its id, and its record and town where they were known.
    pub living_from: Option<(String, Option<Resident>, Option<T>)>,
    /// Followed once, whatever its end (`livingFollowed`).
    pub followed: bool,
    pub dead: bool,
    pub corpse: bool,
    /// Whether the killing blow was the player's (`killedBy === 'player'`).
    pub killed_by_player: bool,
    pub feet: Option<[f64; 3]>,
}

/// One followed guard (`Turned`).
#[derive(Clone, Debug, PartialEq)]
pub struct Turned<T> {
    pub guard: u64,
    pub from_id: String,
    pub res: Option<Resident>,
    pub town: Option<T>,
    pub lent: bool,
    pub waited: u32,
}

/// What the beat asks of a town.
#[derive(Clone, Debug, PartialEq)]
pub enum WatchDeed<T> {
    /// The resident is off the street while the guard stands (`town.lend(res)`).
    Lend { town: T, res: Resident },
    /// Cut down by the player: one of the watch slain where he fell (`town.slain`).
    Slain { town: T, res: Resident, pos: Option<[f64; 3]> },
    /// Cut down by another hand: dead for good, nobody's regard moved (`town.killed`).
    Killed { town: T, res: Resident, pos: Option<[f64; 3]> },
    /// Back to their day (`town.back(res)`).
    Back { town: T, res: Resident },
}

/// One beat over the turned watch (`watchStep`). `turned` is the host's list (changed in place); `guards` the watch
/// it knows, standing or gone (a cut-down guard stays standing while his body lies). `resolve(id)` finds a resident and its town, or None while
/// its town is not stood; `local_of(town, feet)` a world point in the town's own frame.
pub fn watch_step<T: Clone>(
    turned: &mut Vec<Turned<T>>,
    guards: &mut [WatchGuard<T>],
    mut resolve: impl FnMut(&str) -> Option<(T, Resident)>,
    local_of: impl Fn(&T, Option<[f64; 3]>) -> Option<[f64; 3]>,
) -> Vec<WatchDeed<T>> {
    let mut deeds = Vec::new();
    for g in guards.iter_mut() {
        let Some((id, res, town)) = &g.living_from else { continue };
        if g.followed || !g.standing {
            continue;
        }
        g.followed = true;
        turned.push(Turned {
            guard: g.id,
            from_id: id.clone(),
            res: res.clone(),
            town: town.clone(),
            lent: false,
            waited: 0,
        });
    }
    for i in (0..turned.len()).rev() {
        let w = &mut turned[i];
        if w.res.is_none() || w.town.is_none() {
            if let Some((town, res)) = resolve(&w.from_id) {
                w.res = Some(res);
                w.town = Some(town);
            }
        }
        if !w.lent {
            if let (Some(res), Some(town)) = (&w.res, &w.town) {
                deeds.push(WatchDeed::Lend { town: town.clone(), res: res.clone() });
                w.lent = true;
            }
        }
        let g = guards.iter().find(|g| g.id == w.guard);
        let ended = g.is_none_or(|g| g.dead || !g.standing);
        if !ended {
            if !w.lent {
                w.waited += 1;
                if w.waited > WATCH_WAIT {
                    turned.remove(i); // a load's guard whose resident is never found: let be
                }
            }
            continue;
        }
        let w = turned.remove(i);
        if !w.lent {
            continue; // nobody was lent to it
        }
        let (Some(res), Some(town)) = (w.res, w.town) else { continue };
        match g {
            Some(g) if g.dead && g.corpse && res.guard => {
                let pos = local_of(&town, g.feet);
                deeds.push(if g.killed_by_player {
                    WatchDeed::Slain { town, res, pos }
                } else {
                    WatchDeed::Killed { town, res, pos }
                });
            }
            _ => deeds.push(WatchDeed::Back { town, res }),
        }
    }
    deeds
}
