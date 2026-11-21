//! The rest window's client host (restDoor.js createRestWindow, restWindow.js's session loop): it answers the window's
//! presses and runs the session's clock. The vitals are the world's; nothing here writes them (intents only).

use dfo_ui_systems::rest::{RestMode, RestRequest, RestState, RestVitals, RestWindow};

/// restSession.js REST_WAIT_PER_HOUR: real seconds a rested hour.
const REST_WAIT_PER_HOUR: f64 = 0.75;
/// restWindow.js: the hours prompt takes at most 99 hours (DFU text 26).
const MAX_HOURS: u32 = 99;

/// The running session: its mode, the hours asked (Timed, Loiter) and the real seconds run.
#[derive(Default)]
pub struct RestHost {
    run: Option<(RestMode, u32, f64)>,
}

/// The feed's state with the session's hours over it.
pub struct Hosted<'a>(pub &'a dyn RestState, pub i64);

impl RestState for Hosted<'_> {
    fn hours(&self) -> i64 {
        self.1
    }
    fn vitals(&self) -> Option<RestVitals> {
        self.0.vitals()
    }
    fn world_clock(&self) -> Option<(u32, u32)> {
        self.0.world_clock()
    }
}

impl RestHost {
    /// The session's hours as the running page reads them: past for a full rest, remaining else.
    pub fn hours(&self) -> i64 {
        match self.run {
            Some((RestMode::Full, _, t)) => (t / REST_WAIT_PER_HOUR).floor() as i64,
            Some((_, h, t)) => (h as i64 - (t / REST_WAIT_PER_HOUR).floor() as i64).max(0),
            None => 0,
        }
    }

    /// restWindow.js's presses that the host answers on the window itself.
    // shortcut: CanRest (foes near, the illegal-camping test) is not run; the world's own rest refusal stands for it.
    // Upgrade when restRules.js canRest reaches the feed.
    pub fn answer(&mut self, win: &mut RestWindow, r: &RestRequest) {
        match *r {
            RestRequest::RestWhile { .. } => win.ask_hours(RestMode::Timed),
            RestRequest::RestHealed { .. } => {
                self.run = Some((RestMode::Full, 0, 0.0));
                win.start(RestMode::Full);
            }
            RestRequest::Start { hours, .. } if hours == 0 || hours > MAX_HOURS => {
                win.hours_refused(vec!["You cannot rest for that many hours.".into()]);
            }
            RestRequest::Start { mode, hours } => {
                self.run = Some((mode, hours, 0.0));
                win.start(mode);
            }
            RestRequest::Stop => self.run = None,
            _ => {}
        }
    }

    /// The session's clock: a timed rest ends at its hours, a full one when health is whole. Some: it ended.
    pub fn frame(&mut self, dt: f64, vitals: Option<RestVitals>, win: &mut RestWindow) -> Option<RestRequest> {
        let (mode, h, t) = self.run.as_mut()?;
        *t += dt;
        let done = match mode {
            RestMode::Full => vitals.is_some_and(|v| v.health >= v.max_health) && *t >= REST_WAIT_PER_HOUR,
            _ => *t >= *h as f64 * REST_WAIT_PER_HOUR,
        };
        if !done {
            return None;
        }
        self.run = None;
        Some(win.end(None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timed_rest_counts_down_and_ends() {
        let (mut h, mut w) = (RestHost::default(), RestWindow::new(None));
        h.answer(&mut w, &RestRequest::Start { mode: RestMode::Timed, hours: 2 });
        assert_eq!(h.hours(), 2);
        assert!(h.frame(1.0, None, &mut w).is_none());
        assert_eq!(h.hours(), 1);
        assert_eq!(h.frame(1.0, None, &mut w), Some(RestRequest::Finished));
    }
}
