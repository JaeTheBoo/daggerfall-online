//! `src/net/foesQuiet.js`: a full foes frame that says nothing is said once to each room, not again every two
//! seconds.

use serde_json::Value;

/// src/net/foesQuiet.js `FOES_FRAME_OWN`: the frame's own bookkeeping, which says nothing about the world.
pub const FOES_FRAME_OWN: [&str; 3] = ["n", "k", "full"];

/// src/net/foesQuiet.js `quietFoesFrame`: every field but the bookkeeping absent, null or an empty list.
pub fn quiet_foes_frame(frame: Option<&Value>) -> bool {
    let Some(m) = frame.and_then(Value::as_object) else { return false };
    m.iter()
        .all(|(k, v)| FOES_FRAME_OWN.contains(&k.as_str()) || v.is_null() || v.as_array().is_some_and(Vec::is_empty))
}

/// src/net/foesQuiet.js `quietFoesGate`: one stream's memory of what its room last heard.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuietFoesGate {
    said_in: Option<String>,
}

impl QuietFoesGate {
    /// A stream that has said nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// src/net/foesQuiet.js `skip`: leave the frame unsaid - full, in a cell, quiet, and the same room's last was quiet too.
    pub fn skip(&self, frame: Option<&Value>, full: bool, cell: bool, room: Option<&str>) -> bool {
        cell && full && room.is_some() && self.said_in.as_deref() == room && quiet_foes_frame(frame)
    }

    /// src/net/foesQuiet.js `sent`: told after a frame went (`ok` false: it did not).
    pub fn sent(&mut self, frame: Option<&Value>, full: bool, room: Option<&str>, ok: bool) {
        self.said_in = if ok && full && quiet_foes_frame(frame) { room.map(str::to_string) } else { None };
    }
}
