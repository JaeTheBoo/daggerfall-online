//! The watch's ask in a town raid: src/scenes/raidHost.js `defendersAllowed`, the town watch's own two refusals
//! (`_townWatchFrame`'s): no watchman stands for a player with a crime on record or in beast form. The raid's parties,
//! lanes and stands are ported in dfo-events `raid`; the host that stands the watch is dfo-app's.

use dfo_powers::forms::lycanthropy::is_transformed_lycanthrope;
use dfo_powers::forms::FormsEntity;

/// `defendersAllowed`: the watch stands defenders unless the player committed a crime (`crimeCommitted`, its
/// truthiness) or is a lycanthrope transformed now.
pub fn raid_defenders_allowed(crime_committed: bool, e: &FormsEntity) -> bool {
    !crime_committed && !is_transformed_lycanthrope(e)
}
