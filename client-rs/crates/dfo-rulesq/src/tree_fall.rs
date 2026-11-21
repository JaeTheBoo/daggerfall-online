//! A felled tree's fall in the streaming world: src/scenes/treeHost.js `treeKind`'s `felled` (the tree's own picture
//! tips about its root away from the player, its logs laid at its foot once their picture is in), `frame` (the tip, gone
//! once flat; the logs taken when walked over), `refused` (a fall taken back, its logs never laid) and `dropped` (a pixel
//! torn down: its falls and logs forgotten, never laid later).
//!
//! The host owns the batches: it makes them through the `make` callbacks (each answering the batch's id) and destroys
//! every id this model hands back as gone. The logs' texture is the host's wait: `felled` answers a [`LogsAsk`] where the
//! archive has logs, and the host calls [`TreeFalls::logs_arrived`] when the texture is in.

use std::collections::HashSet;

use dfo_motor::jsmath::hypot2;

/// `FALL_S`: the fall's length (s).
pub const FALL_S: f64 = 1.5;
/// `FALL_ANGLE`: the angle the fall ends at (flat on the ground).
pub const FALL_ANGLE: f64 = std::f64::consts::FRAC_PI_2;
/// `LOGS_TAKE_M`: the logs are taken from this near (m).
pub const LOGS_TAKE_M: f64 = 1.5;
/// `LOGS_RECORD`: the archive's Logs flat.
pub const LOGS_RECORD: f64 = 31.0;
/// `LOGS_ARCHIVES`: the forests' climates whose archive has logs.
pub const LOGS_ARCHIVES: [f64; 2] = [504.0, 508.0];

#[derive(Clone, Debug, PartialEq)]
struct Fall {
    key: String,
    entry: u64,
    batch: u64,
    t: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Logs {
    key: String,
    entry: u64,
    batch: u64,
    at: [f64; 3],
}

/// Logs waiting on their picture: laid at `at` (pixel-local) once it is in.
#[derive(Clone, Debug, PartialEq)]
pub struct LogsAsk {
    pub key: String,
    pub entry: u64,
    pub at: [f64; 3],
}

/// A fall begun: its batch's tip `[dx, dz, 0]` (the direction away from the player) and its logs' ask, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct Felled {
    pub batch: u64,
    pub tip: [f64; 3],
    pub logs: Option<LogsAsk>,
}

/// What the logs' picture coming in did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogsLaid {
    /// Not laid: no picture, no Logs record, or the pixel torn down.
    No,
    /// Laid as this batch.
    Laid(u64),
    /// Made as this batch and gone at once: its fall was refused while the picture came.
    Gone(u64),
}

/// A frame of the falls: each fall's tip angle, the batches gone, and how many logs were taken (each heard as 'logs').
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameOut {
    pub tips: Vec<(u64, f64)>,
    pub gone: Vec<u64>,
    pub logs_taken: usize,
}

/// One treeKind's falls and logs.
#[derive(Clone, Debug, Default)]
pub struct TreeFalls {
    falls: Vec<Fall>,
    logs: Vec<Logs>,
    unlaid: HashSet<String>,
    torn: HashSet<u64>,
}

impl TreeFalls {
    pub fn new() -> Self {
        Self::default()
    }

    /// `felled(n, { entry, from, tr })`: `centre` the flat's centre (None where its wood no longer has it), `base` the
    /// forest's climate archive; `make` makes the one-flat fall batch at the centre.
    #[allow(clippy::too_many_arguments)]
    pub fn felled(
        &mut self,
        key: &str,
        entry: u64,
        centre: Option<[f64; 3]>,
        tr: [f64; 3],
        from: [f64; 3],
        base: f64,
        make: &mut dyn FnMut([f64; 3]) -> u64,
    ) -> Option<Felled> {
        if self.torn.contains(&entry) {
            return None;
        }
        let c = centre?;
        let (mut dx, mut dz) = (c[0] + tr[0] - from[0], c[2] + tr[2] - from[2]);
        let l = hypot2(dx, dz);
        if l < 1e-6 {
            (dx, dz) = (0.0, 1.0);
        } else {
            (dx, dz) = (dx / l, dz / l);
        }
        let batch = make(c);
        self.falls.push(Fall { key: key.to_string(), entry, batch, t: 0.0 });
        let logs = LOGS_ARCHIVES.contains(&base).then(|| LogsAsk {
            key: key.to_string(),
            entry,
            at: [c[0] + dx * 0.8, c[1], c[2] + dz * 0.8],
        });
        Some(Felled { batch, tip: [dx, dz, 0.0], logs })
    }

    /// The logs' picture in (`record_count` its archive's records, None where it never came); `make` makes the logs'
    /// batch at the ask's point.
    pub fn logs_arrived(
        &mut self,
        ask: LogsAsk,
        record_count: Option<f64>,
        make: &mut dyn FnMut([f64; 3]) -> u64,
    ) -> LogsLaid {
        if record_count.is_none_or(|n| LOGS_RECORD >= n) || self.torn.contains(&ask.entry) {
            return LogsLaid::No;
        }
        let batch = make(ask.at);
        if self.unlaid.remove(&ask.key) {
            return LogsLaid::Gone(batch);
        }
        self.logs.push(Logs { key: ask.key, entry: ask.entry, batch, at: ask.at });
        LogsLaid::Laid(batch)
    }

    /// `frame(dt, { feet, translation })`: `translation` the pixel's (None once it is gone).
    pub fn frame(&mut self, dt: f64, feet: [f64; 3], translation: &dyn Fn(u64) -> Option<[f64; 3]>) -> FrameOut {
        let mut out = FrameOut::default();
        for i in (0..self.falls.len()).rev() {
            let fl = &mut self.falls[i];
            fl.t += dt;
            let k = (fl.t / FALL_S).min(1.0);
            // it goes slowly, then all at once
            out.tips.push((fl.batch, FALL_ANGLE * k * k));
            if k >= 1.0 {
                out.gone.push(fl.batch);
                self.falls.remove(i);
            }
        }
        for i in (0..self.logs.len()).rev() {
            let lg = &self.logs[i];
            let Some(tr) = translation(lg.entry) else {
                self.logs.remove(i);
                continue;
            };
            if hypot2(lg.at[0] + tr[0] - feet[0], lg.at[2] + tr[2] - feet[2]) <= LOGS_TAKE_M {
                out.gone.push(lg.batch);
                self.logs.remove(i);
                out.logs_taken += 1;
            }
        }
        out
    }

    /// `refused(key)`: the key's falls and logs gone (their batches answered); logs still waiting on their picture
    /// are never laid.
    pub fn refused(&mut self, key: &str) -> Vec<u64> {
        let mut gone = Vec::new();
        let (mut fell, mut laid) = (false, false);
        for i in (0..self.falls.len()).rev() {
            if self.falls[i].key == key {
                gone.push(self.falls.remove(i).batch);
                fell = true;
            }
        }
        for i in (0..self.logs.len()).rev() {
            if self.logs[i].key == key {
                gone.push(self.logs.remove(i).batch);
                laid = true;
            }
        }
        if fell && !laid {
            self.unlaid.insert(key.to_string());
        }
        gone
    }

    /// `dropped(entry)`: a pixel torn down - its falls and logs went with its batches.
    pub fn dropped(&mut self, entry: u64) {
        self.torn.insert(entry);
        self.falls.retain(|f| f.entry != entry);
        self.logs.retain(|l| l.entry != entry);
    }
}
