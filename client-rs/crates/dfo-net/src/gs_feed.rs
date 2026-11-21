//! The game server's frames as the world frame's hosts read them (`WorldSource::gs_rows`): every event the session
//! heard since the last frame, oldest first, past the room guard, for [`crate::gs_hosts::GsHosts::route`] to run in
//! order; and, for a host that only shows what it heard, the frames that reach it
//! (`src/scenes/gsShadowHost.js` onmessage's routing).

use crate::gs::GsEvent;
use serde_json::Value;

/// A feature host on the game server's socket (`src/scenes/gs*Host.js`). The led host holds its bodies, blows, mauls
/// and told words (gsBodyHost.js, gsBlowHost.js, gsMaulHost.js, gsToldHost.js).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GsHost {
    /// gsFoesHost.js: the dungeon's foes the server runs.
    Foes,
    /// gsLootHost.js.
    Loot,
    /// gsVitalsHost.js.
    Vitals,
    /// gsWearHost.js.
    Wear,
    /// gsMagicHost.js.
    Magic,
    /// gsLedHost.js: the page's own foes the server holds.
    Led,
}

/// Every host, in the welcome's order.
pub const GS_HOSTS: [GsHost; 6] =
    [GsHost::Foes, GsHost::Loot, GsHost::Vitals, GsHost::Magic, GsHost::Led, GsHost::Wear];

/// The hosts a frame of kind `t` reaches, in the order onmessage hands it to them. A kind the shadow host keeps for
/// itself (`fu`, `files`, `deed`, `flag`, `state`) reaches none of them.
pub fn hosts_of(t: &str) -> &'static [GsHost] {
    use GsHost::*;
    match t {
        "welcome" => &GS_HOSTS,
        "foes" | "blow" => &[Led, Foes],
        "stood" | "maul" => &[Led],
        "loot" => &[Loot, Led],
        "harm" => &[Vitals, Foes, Led],
        "vit" => &[Vitals],
        "gain" | "spell" => &[Magic],
        "fx" => &[Vitals, Magic],
        "calm" => &[Foes],
        "worn" | "kit" => &[Wear],
        _ => &[],
    }
}

/// The game server's word since the last frame.
#[derive(Debug, Default)]
pub struct GsRows {
    /// The session's events, oldest first: route each through `GsHosts::route`.
    pub events: Vec<GsEvent>,
}

impl GsRows {
    /// The frames (a welcome among them) that reach `host`, oldest first.
    pub fn frames(&self, host: GsHost) -> Vec<&Value> {
        self.events
            .iter()
            .filter_map(|e| match e {
                GsEvent::Welcome(f) | GsEvent::Frame(f) => Some(f),
                _ => None,
            })
            .filter(|f| hosts_of(f.get("t").and_then(Value::as_str).unwrap_or("")).contains(&host))
            .collect()
    }
}

/// The room guard: a welcome or a frame of a session in another room than the page's is an old scene's.
pub fn of_room(ev: &GsEvent, session_room: Option<&str>, my_room: Option<&str>) -> bool {
    match ev {
        GsEvent::Welcome(_) | GsEvent::Frame(_) => session_room.is_some() && session_room == my_room,
        _ => true,
    }
}

/// The page moved to another room: what an old scene said that no host should hear now (its welcome and frames) goes;
/// the socket's word (a stop, the cells' word, no walls, an old page) stays.
pub fn left_room(events: &mut Vec<GsEvent>) {
    events.retain(|e| !matches!(e, GsEvent::Welcome(_) | GsEvent::Frame(_)));
}
