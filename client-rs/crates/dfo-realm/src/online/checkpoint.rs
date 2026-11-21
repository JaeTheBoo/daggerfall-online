//! When the online character is saved as it plays: `src/systems/online/onlineCheckpoint.js` (the gate and the periodic
//! checkpoint), `src/systems/online/onlineCheckpointClock.js` (the frame's clock and a module's ask) and `src/systems/online/realmUnsavedNotice.js` (the
//! word to the player while the realm holds nothing new). The service decides whether a put lands; these only say
//! when one is sent and what the player is told.
//!
//! Full paths of the JS this module ports: `src/systems/online/onlineCheckpointClock.js`.

/// `ONLINE_CHECKPOINT_MS`: real milliseconds between two periodic checkpoints.
pub const ONLINE_CHECKPOINT_MS: f64 = 300_000.0;
/// `REALM_UNSAVED_SAY_AFTER_MS` / `REALM_UNSAVED_SAY_EVERY_MS`: one whole checkpoint period.
pub const REALM_UNSAVED_SAY_AFTER_MS: f64 = ONLINE_CHECKPOINT_MS;
/// One of the table above, as the JS names it.
pub const REALM_UNSAVED_SAY_EVERY_MS: f64 = ONLINE_CHECKPOINT_MS;

/// `checkpointAllowed`'s inputs (each `false` when the JS's is missing).
#[derive(Clone, Copy, Debug, Default)]
pub struct Gate {
    /// The JS record's `online`.
    pub online: bool,
    /// The JS record's `spawned`.
    pub spawned: bool,
    /// The JS record's `seatOut`.
    pub seat_out: bool,
    /// The JS record's `duel`.
    pub duel: bool,
    /// The JS record's `walkWaiting`.
    pub walk_waiting: bool,
    /// The JS record's `realm`.
    pub realm: bool,
}

/// `checkpointAllowed`: online, standing, in the seat (a realm character's lease decides instead), out of a duel, and
/// no clock walk waiting.
pub fn checkpoint_allowed(g: Gate) -> bool {
    g.online && g.spawned && (!g.seat_out || g.realm) && !g.duel && !g.walk_waiting
}

/// `checkpointDue`: `now_ms` and `last_ms` on one clock.
pub fn checkpoint_due(now_ms: f64, last_ms: f64) -> bool {
    now_ms.is_finite() && now_ms - last_ms >= ONLINE_CHECKPOINT_MS
}

/// `createSaveSoon`: every change of one task gathered into one checkpoint. The host runs `run` on the next task when
/// `changed` or `ready` answers true, and saves when `run` answers true.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveSoon {
    /// The JS record's `due`.
    pub due: bool,
    queued: bool,
    ready: bool,
}

impl SaveSoon {
    fn ask(&mut self) -> bool {
        let first = !self.queued;
        self.queued = true;
        first
    }
    /// `changed()`: answers whether a run must be scheduled.
    pub fn changed(&mut self) -> bool {
        self.due = true;
        self.ask()
    }
    /// `ready(fn)`: the host's checkpoint is built; answers whether a run must be scheduled.
    pub fn ready(&mut self) -> bool {
        self.ready = true;
        self.due && self.ask()
    }
    /// The scheduled run: answers whether to save now.
    pub fn run(&mut self) -> bool {
        self.queued = false;
        if !self.ready {
            return false;
        }
        self.due = false;
        true
    }
}

/// What one frame of `createOnlineCheckpointClock` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameDo {
    /// Nothing this frame.
    Nothing,
    /// The asked checkpoint: run it, then `asked_done` with whether `lastAt` moved.
    Asked,
    /// The periodic checkpoint is due (through the session's idle door when it has one).
    Periodic,
}

/// `src/systems/online/onlineCheckpointClock.js`: a module's ask stands until a checkpoint gets past the gate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckpointClock {
    /// The JS record's `asked`.
    pub asked: bool,
}

impl CheckpointClock {
    /// `askCheckpoint` (and a restart told ahead).
    pub fn ask(&mut self) {
        self.asked = true;
    }
    /// `frame(nowMs)`'s choice. `session` whether a realm session stands, `lost` whether it ended.
    pub fn frame(&self, stands: bool, now_ms: f64, last_at: f64) -> FrameDo {
        if !stands {
            FrameDo::Nothing
        } else if self.asked {
            FrameDo::Asked
        } else if checkpoint_due(now_ms, last_at) {
            FrameDo::Periodic
        } else {
            FrameDo::Nothing
        }
    }
    /// After an asked frame: whether the checkpoint runs (`session && !lost`), and the ask is spent unless a shut gate
    /// kept `lastAt` where it was.
    pub fn asked_done(&mut self, session: bool, lost: bool, last_moved: bool) {
        if !session || lost || last_moved {
            self.asked = false;
        }
    }
}

/// The part of a realm session the unsaved notice reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct SaveState {
    /// The JS record's `savedAt`.
    pub saved_at: f64,
    /// The JS record's `missedSince`.
    pub missed_since: Option<f64>,
    /// The JS record's `busy`.
    pub busy: bool,
    /// The JS record's `lost`.
    pub lost: bool,
}

/// What the notice says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    /// Puts fail and this device keeps the save, for so many minutes.
    Unsaved(i64),
    /// No save was sent at all (the gate shut), for so many minutes.
    NotSent(i64),
    /// A save landed after a warning.
    SavedAgain,
}

/// `watchRealmUnsaved`: the last warning's time, or none since the realm last held a save.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnsavedNotice {
    /// The JS record's `warnedAt`.
    pub warned_at: Option<f64>,
}

impl UnsavedNotice {
    /// `heard()` (each frame and each answered run of puts): what to say now, if anything.
    pub fn heard(&mut self, s: SaveState, now: f64) -> Option<Said> {
        if s.lost {
            return None;
        }
        let unsaved_for = now - s.saved_at;
        if unsaved_for < REALM_UNSAVED_SAY_AFTER_MS {
            self.warned_at.take()?;
            return Some(Said::SavedAgain);
        }
        let failing = s.missed_since.is_some();
        if s.busy && !failing {
            return None;
        }
        if self.warned_at.is_some_and(|w| now - w < REALM_UNSAVED_SAY_EVERY_MS) {
            return None;
        }
        self.warned_at = Some(now);
        let minutes = (unsaved_for / 60_000.0).floor() as i64;
        Some(if failing { Said::Unsaved(minutes) } else { Said::NotSent(minutes) })
    }
}

/// `seatLost()`: the tab lost the seat - a standing realm character is checkpointed at once.
pub fn seat_lost_checkpoint(stands: bool, session: bool, lost: bool) -> bool {
    stands && session && !lost
}
