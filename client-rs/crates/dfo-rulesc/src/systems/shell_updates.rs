//! `src/systems/shellUpdates.js`: the desktop shell's update notice. The words the player is told when a new version is
//! ready, and whether the shell restarts for it. The shell's own hooks (`onUpdateReady`, `restartForUpdate`) are the
//! host's; [`ForcedUpdates`] is the forced-restart listener's memory.

use serde_json::Value;

fn version_of(info: Option<&Value>) -> Option<&str> {
    let v = info?.get("version")?.as_str()?;
    let mut parts = v.split('.');
    let ok = (0..3).all(|_| parts.next().is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())))
        && parts.next().is_none();
    ok.then_some(v)
}

/// The words for an update that is ready (`updateReadyText`); a manual one is downloaded by hand.
pub fn update_ready_text(info: Option<&Value>) -> String {
    let name = match version_of(info) {
        Some(v) => format!("DFO Online {v}"),
        None => "A new version of DFO Online".to_string(),
    };
    if crate::js::truthy(info.and_then(|i| i.get("manual"))) {
        format!("{name} is out. Download it from the File menu when you are ready. Your saves stay where they are.")
    } else {
        format!("{name} is ready. It runs the next time you start, or now from File > Restart to Update. Save first.")
    }
}

/// Whether the shell restarts for an update (`shellRestartsFor`): there is one, it is not manual, and the shell can.
pub fn shell_restarts_for(can_restart: bool, info: Option<&Value>) -> bool {
    crate::js::truthy(info) && !crate::js::truthy(info.and_then(|i| i.get("manual"))) && can_restart
}

/// The forced restart's memory (`forceShellUpdates`): the update heard, once the listener stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForcedUpdates {
    /// Whether the shell's listener stands.
    pub listening: bool,
    /// The last update the shell restarts for.
    pub heard: Option<Value>,
}

impl ForcedUpdates {
    /// The host asks for forced restarts: true when it should stand the shell's listener now; `Some(info)` in the
    /// second place is an update already heard, to start at once.
    pub fn force(&mut self) -> (bool, Option<Value>) {
        if self.listening {
            return (false, self.heard.clone());
        }
        self.listening = true;
        (true, None)
    }

    /// The shell heard an update: the info to start the restart with, when the shell restarts for it.
    pub fn heard(&mut self, can_restart: bool, info: &Value) -> Option<Value> {
        if !shell_restarts_for(can_restart, Some(info)) {
            return None;
        }
        self.heard = Some(info.clone());
        self.heard.clone()
    }
}
