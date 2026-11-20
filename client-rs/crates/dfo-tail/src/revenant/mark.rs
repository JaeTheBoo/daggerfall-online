//! UNQUIET's mark (`src/systems/revenant/unquietMark.js`): which foes may rise as revenants (a quarter of them, by
//! the hash of their voice id), and the foes that never may (an event's own, the open zone's, a bout's).

use serde_json::Value;

use super::js::{get, hash_str, is_true, round, truthy};

/// `UNQUIET_MARK`: the share of foes that may rise.
pub const UNQUIET_MARK: f64 = 0.25;

/// `unquietId(id)`: whether the foe with voice id `id` is one that may rise.
pub fn unquiet_id(id: Option<&str>) -> bool {
    id.is_some_and(|s| {
        !s.is_empty() && f64::from(hash_str(&format!("{s}|unquiet")) % 1000) < round(UNQUIET_MARK * 1000.0)
    })
}

/// `isEventFoe(entity)`.
pub fn is_event_foe(entity: Option<&Value>) -> bool {
    is_true(get(entity, "eventFoe"))
}

/// `isUnquiet(entity)`: marked, and none of the foes that never rise.
pub fn is_unquiet(entity: Option<&Value>) -> bool {
    is_true(get(entity, "unquiet"))
        && !truthy(get(entity, "wildFoe"))
        && !truthy(get(entity, "wildGiant"))
        && !truthy(get(entity, "bout"))
        && !is_event_foe(entity)
}

/// `markUnquiet(entity)`'s answer once the gate is asked: the mark it keeps (`entity.unquiet`) where it has one, else
/// none where the gate is shut, else its voice id's mark. `voice_id` is its `_voiceId` (the caller mints one).
pub fn mark_unquiet(kept: Option<bool>, gate_open: bool, voice_id: &str, force: Option<bool>) -> bool {
    if let Some(k) = kept {
        return k;
    }
    gate_open && force.unwrap_or_else(|| unquiet_id(Some(voice_id)))
}
