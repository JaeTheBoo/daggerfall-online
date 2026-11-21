//! `src/systems/revenant/revenantVoice.js`: a revenant's event is shown by the presenter (the speech card) when one
//! stands and takes it; else its line is said in the log.

/// Shows an event (`revenantSay`): true when the presenter showed it; else the line, if any, goes to `say`.
/// `presenter` answers whether it showed the event (None: none stands, or it threw).
pub fn revenant_say(has_event: bool, line: Option<&str>, presenter: Option<bool>, say: &mut dyn FnMut(&str)) -> bool {
    if !has_event {
        return false;
    }
    let shown = presenter == Some(true);
    if let Some(l) = line.filter(|l| !l.is_empty()) {
        if !shown {
            say(l);
        }
    }
    shown
}
