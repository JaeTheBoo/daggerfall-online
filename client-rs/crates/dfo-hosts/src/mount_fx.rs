//! A mount look in the world (src/systems/horse/mountFx.js): the beat each horse in a look throws (a hoof's smoke,
//! print or sparks, a mane of fire or light) through the magic engine's burst, a beat a stride while it moves and a
//! slow one while it stands. The host plays the burst it answers.

use std::collections::HashMap;

/// The beat (s): standing, walking, running.
pub const MOUNT_FX_BEAT_S: [f64; 3] = [0.9, 0.34, 0.2];
/// A horse's measure for its beat (m): its height to the crest and its length nose to rump.
pub const MOUNT_FX_H: f64 = 1.7;
pub const MOUNT_FX_W: f64 = 2.1;

/// A beat to throw: the burst `mount-<look>` at the hooves' ground.
#[derive(Clone, Debug, PartialEq)]
pub struct MountBurst {
    pub key: String,
    pub feet: [f64; 3],
    pub h: f64,
    pub w: f64,
    /// Forward, [sin yaw, cos yaw].
    pub dir: [f64; 2],
    pub pace: u8,
    pub mane: bool,
}

#[derive(Default)]
pub struct MountFx {
    clocks: HashMap<String, (f64, bool)>,
}

impl MountFx {
    /// src/systems/horse/mountFx.js step: one horse this frame. `look` None lets its clock go; `pace` 0 standing, 1 walking, 2 running;
    /// `mane` whether its head is seen. Answers the beat to throw, if one is due.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        id: &str,
        look: Option<&str>,
        feet: Option<[f64; 3]>,
        yaw: f64,
        pace: u8,
        dt: f64,
        mane: bool,
    ) -> Option<MountBurst> {
        let (Some(look), Some(feet)) = (look, feet.filter(|f| f.iter().all(|v| v.is_finite()))) else {
            self.clocks.remove(id);
            return None;
        };
        if look.is_empty() {
            self.clocks.remove(id);
            return None;
        }
        let c = self.clocks.entry(id.to_string()).or_insert((0.0, true));
        c.1 = true;
        c.0 += if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let p = match pace {
            2 => 2,
            0 => 0,
            _ => 1,
        };
        let beat = MOUNT_FX_BEAT_S[p as usize];
        if c.0 + 1e-9 < beat {
            return None;
        }
        // the remainder carried, so the beat keeps its time: never a burst of them after a long frame
        c.0 = (c.0 - beat).min(beat);
        let y = if yaw.is_finite() { yaw } else { 0.0 };
        Some(MountBurst {
            key: format!("mount-{look}"),
            feet,
            h: MOUNT_FX_H,
            w: MOUNT_FX_W,
            dir: [y.sin(), y.cos()],
            pace: p,
            mane,
        })
    }

    /// The riders not stepped since the last sweep let go: once a frame, after every horse.
    pub fn sweep(&mut self) {
        self.clocks.retain(|_, c| std::mem::replace(&mut c.1, false));
    }

    pub fn len(&self) -> usize {
        self.clocks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.clocks.is_empty()
    }
}
