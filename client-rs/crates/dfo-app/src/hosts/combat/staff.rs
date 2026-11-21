//! The staff hosts of the world page, each the JS host's own state over dfo-powers' and dfo-events' staff laws:
//!
//! - the freeze and the Staff tab (src/scenes/staffFreezeHost.js): the chat's slow read on a clock of its own;
//! - the pull (src/scenes/staffPullHost.js): `/tpa` for staff, the hub's landing for a player;
//! - the follow (src/scenes/staffFollowHost.js): the follow's entering, its retry and its eye, and Play as boss
//!   (src/scenes/staffPilotHost.js) under it;
//! - the dragon's ride (src/scenes/staffDragonHost.js): `/dragon` and the saddle's firing picture;
//! - the staff view (src/scenes/staffViewHost.js): the tags over players, merged as they crowd, and its flat map
//!   (src/scenes/staffFlatMapHost.js).
//!
//! The relay and the hub decide who is staff; these hosts only read the glyphs it gave. A request leaves as an intent.

use dfo_events::dragon::staff_dragon::{may_ride_dragon, DragonRide};
use dfo_intent::Pose;
use dfo_powers::staff::boss_pilot::BossPilot;
use dfo_powers::staff::chat::{ChatOut, StaffChat, STAFF_POLL_MS};
use dfo_powers::staff::hook::{FollowHook, HookPose};
use dfo_powers::staff::teleport::{
    staff_destination_key, staff_pull_allowed, staff_pull_line, StaffTeleportClient, TpOut, STAFF_PULLED_LINE,
};
use dfo_ui_cards::staff_flat_map::{FlatPlayer, FlatView, Land};
use dfo_ui_hud::staff_pilot::pilot_bar_model;
use dfo_ui_social::chat_safety::staff_line_acts;
use dfo_ui_systems::staff::{
    crowded, no_account_text, staff_flag_key, staff_tag_words, StaffFlag, TagGroup, TagMember, DISMISSED_FLAGS_MAX,
    STAFF_FIND_WAIT_MS, STAFF_TAGS_ASK_MS, STAFF_TAG_HEAD_M,
};
use dfo_wire::relay::limits::HUB_FIND_Q_MAX;
use serde_json::{json, Value};
use std::collections::BTreeMap;

use super::{ask, Out};
use crate::rate::Rate;

/// src/scenes/staffFollowHost.js `FOLLOW_RETRY_MS` and `FOLLOW_RETRY_MAX_MS`.
pub const FOLLOW_RETRY_MS: f64 = 5000.0;
pub const FOLLOW_RETRY_MAX_MS: f64 = 60000.0;
/// src/player/motor.js: the eye over a rider's feet and a walker's (`RIDE_EYE_HEIGHT`, `CAPSULE_HEIGHT - 0.2`).
const RIDE_EYE_HEIGHT: f64 = 2.51;
const CAPSULE_HEIGHT: f64 = 1.8;
/// src/scenes/staffViewHost.js: where the dismissed flags are kept, and the most accounts a search found kept by socket.
pub const DISMISSED_KEY: &str = "dfo.staffDismissedFlags";
const KNOWN_MAX: usize = 256;

/// A player the staff view tags: socket id, name, account when the page knows it, feet, concealed, monsters near.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tagged {
    pub id: String,
    pub name: String,
    pub sub: Option<String>,
    pub feet: [f64; 3],
    pub concealed: bool,
    pub monsters: u32,
}

/// A picked player's menu (`chosen`): the name over it, the account and the rows (the line menu's staff acts, then
/// `dismiss` for a flagged player).
#[derive(Clone, Debug, PartialEq)]
pub struct TagMenu {
    pub name: String,
    pub sub: String,
    pub rows: Vec<&'static str>,
}

/// src/scenes/staffFlatMapHost.js: the Bay's politic map (BAY-OWN: POLITIC.PAK's map pixels), a region box's margin,
/// the politic map's regions (src/net/wire.js CHAT_REGION_COUNT), and the urgency's order.
const FLAT_MAP_W: i32 = 1000;
const FLAT_MAP_H: i32 = 500;
const FLAT_MARGIN: i32 = 4;
const FLAT_REGIONS: i32 = 71;
fn flat_rank(level: &str) -> u8 {
    match level {
        "high" => 0,
        "medium" => 1,
        "low" => 2,
        _ => 3,
    }
}

/// The staff's flat map (src/scenes/staffFlatMapHost.js): one region from above, its travellers dotted by their flag.
/// The land is the politic map's (`politicAt`: 128 + a region, under 128 the sea).
#[derive(Default)]
pub struct FlatMap {
    open: bool,
    region: Option<i32>,
    boxes: BTreeMap<i32, Option<[i32; 4]>>,
    /// This frame's sheet while open.
    pub view: Option<FlatView>,
}

// pkg-winrows-pastbay
/// staffFlatMapHost.js COARSE: past the Bay a sample every this many pixels.
const FLAT_COARSE: i32 = 8;

/// tamrielFrame.js tamrielFrameInBay over the continent bake's fit: the picture's corners in Bay pixels
/// (`[x0, y0, x1, y1]`, inclusive); None when the bake will not read.
fn continent_frame() -> Option<[i32; 4]> {
    use dfo_terrain::tamriel_land::{PICTURE_H, PICTURE_W};
    static ONE: std::sync::OnceLock<Option<(f64, f64, f64)>> = std::sync::OnceLock::new();
    let (ox, oy, ppu) = (*ONE.get_or_init(|| dfo_terrain::continent::Continent::load_default().ok().map(|c| c.fit)))?;
    let (x0, y0) = (-ox, -oy);
    let (w, h) = (PICTURE_W as f64 * ppu, PICTURE_H as f64 * ppu);
    Some([x0.floor() as i32, y0.floor() as i32, (x0 + w).ceil() as i32 - 1, (y0 + h).ceil() as i32 - 1])
}

/// tamrielGround.js groundPoliticIndex: on the Bay POLITIC.PAK (MapsFile politic_index, +1 X), past it a province's
/// land `128 +` its region (mapsTables.js regionOfTheatre), the sea about it the PAK's own answer.
fn ground_politic(pak: &dfo_assets::pak::PakFile, x: i32, y: i32) -> i32 {
    if dfo_terrain::in_bay(x, y) {
        return pak.value(x + 1, y);
    }
    let t = dfo_assets::arena2_path().and_then(|a| crate::places::past_trace(&a));
    let r = t.map_or(-1, |t| {
        dfo_travel::world::region_of_theatre(crate::world::theatres::theatre_at(t, i64::from(x), i64::from(y)))
    });
    if r >= 0 {
        128 + r as i32
    } else {
        pak.value(x + 1, y)
    }
}
// pkg-winrows-pastbay end

impl FlatMap {
    /// `boxOf`: a region's own box on the politic map, grown by the margin, found once. A province's land lies past
    /// the Bay's map, so it is looked for over the continent's frame (tamrielFrame.js tamrielFrameInBay), a coarse
    /// step apart; `politic_at` answers past the Bay (tamrielGround.js groundPoliticIndex).
    fn box_of(&mut self, r: i32, politic_at: &dyn Fn(i32, i32) -> i32) -> Option<[i32; 4]> {
        if let Some(b) = self.boxes.get(&r) {
            return *b;
        }
        let province = dfo_assets::maps::is_province_region(r);
        let [fx0, fy0, fx1, fy1] = if province {
            let Some(f) = continent_frame() else {
                self.boxes.insert(r, None);
                return None;
            };
            f
        } else {
            [0, 0, FLAT_MAP_W - 1, FLAT_MAP_H - 1]
        };
        let (step, grow) = if province { (FLAT_COARSE, FLAT_MARGIN + FLAT_COARSE) } else { (1, FLAT_MARGIN) };
        let mut b: Option<[i32; 4]> = None;
        for y in (fy0..=fy1).step_by(step as usize) {
            for x in (fx0..=fx1).step_by(step as usize) {
                if politic_at(x, y) - 128 == r {
                    let k = b.get_or_insert([x, y, x, y]);
                    *k = [k[0].min(x), k[1].min(y), k[2].max(x), k[3].max(y)];
                }
            }
        }
        let b =
            b.map(|k| [(k[0] - grow).max(fx0), (k[1] - grow).max(fy0), (k[2] + grow).min(fx1), (k[3] + grow).min(fy1)]);
        self.boxes.insert(r, b);
        b
    }

    /// Shift+N: open on the region the staff member stands in (else the last one), or close; the link told which.
    pub fn toggle(&mut self, pixel: Option<(i32, i32)>, politic_at: &dyn Fn(i32, i32) -> i32, out: &mut Out) -> bool {
        self.open = !self.open;
        if self.open {
            let here = pixel.map(|(x, y)| politic_at(x, y) - 128).filter(|r| (0..FLAT_REGIONS).contains(r));
            let r = here.or(self.region).unwrap_or(0);
            self.region = Some(r);
            out.intents.push(ask("staff-map", "pick", vec![r.to_string()]));
        } else {
            self.view = None;
            out.intents.push(ask("staff-map", "pick", vec![]));
        }
        self.open
    }

    /// The sheet's region step (`onRegion`), wrapping round the regions.
    pub fn step_region(&mut self, by: i32, out: &mut Out) {
        let r = (self.region.unwrap_or(0) + by).rem_euclid(FLAT_REGIONS);
        self.region = Some(r);
        out.intents.push(ask("staff-map", "pick", vec![r.to_string()]));
    }

    /// The frame while open: the region's travellers as the link last heard them (`answer`: `{ region, list, state }`),
    /// most urgent first, the hint, the box and me in it.
    pub fn frame(
        &mut self,
        answer: Option<&Value>,
        flag_of: &dyn Fn(Option<&str>) -> Option<StaffFlag>,
        pixel: Option<(i32, i32)>,
        politic_at: &dyn Fn(i32, i32) -> i32,
    ) {
        let Some(region) = self.region.filter(|_| self.open) else { return };
        let ours = answer.filter(|v| v.get("region").and_then(Value::as_i64) == Some(i64::from(region)));
        let list = ours.and_then(|v| v.get("list")).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
        let mut players: Vec<FlatPlayer> = list
            .iter()
            .map(|p| {
                let flag = flag_of(p.get("sub").and_then(Value::as_str));
                let level = flag
                    .as_ref()
                    .and_then(|f| f.level.clone())
                    .or_else(|| flag.as_ref().filter(|f| f.watch).map(|_| "low".to_owned()));
                let line = staff_tag_words(flag.as_ref(), 0, false);
                FlatPlayer {
                    id: p.get("id").and_then(Value::as_str).unwrap_or("").into(),
                    name: p.get("name").and_then(Value::as_str).unwrap_or("").into(),
                    line: (!line.is_empty()).then_some(line),
                    level,
                    px: p.get("px").and_then(Value::as_f64).unwrap_or(f64::NAN),
                    py: p.get("py").and_then(Value::as_f64).unwrap_or(f64::NAN),
                }
            })
            .collect();
        let rank = |p: &FlatPlayer| flat_rank(p.level.as_deref().unwrap_or(""));
        players.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.name.cmp(&b.name)));
        let state = ours.and_then(|v| v.get("state")).and_then(Value::as_str).unwrap_or("connecting");
        let hint = match state {
            "hide" => "Turn Hide me on (the bar at the top) to watch a region - it opens only while you are hidden."
                .to_owned(),
            "open" => format!(
                "{} traveller{} outdoors - indoors and dungeons send no position",
                players.len(),
                if players.len() == 1 { "" } else { "s" }
            ),
            _ => "Connecting…".to_owned(),
        };
        let bbox = self.box_of(region, politic_at);
        let me = pixel.filter(|&(x, y)| bbox.is_some_and(|b| x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3]));
        let name = dfo_assets::maps::REGION_NAMES.get(region as usize).map_or(format!("#{region}"), |n| n.to_string());
        self.view =
            Some(FlatView { name, hint, bbox, players, me: me.map(|(x, y)| (f64::from(x) + 0.5, f64::from(y) + 0.5)) });
    }

    /// `landAt`: a map pixel's land against the open region.
    pub fn land_at(&self, x: i32, y: i32, politic_at: &dyn Fn(i32, i32) -> i32) -> Land {
        let p = politic_at(x, y);
        if Some(p - 128) == self.region {
            Land::Own
        } else if p < 128 {
            Land::Sea
        } else {
            Land::Other
        }
    }
}

/// A tag's click waiting on the hub's search: the socket, the name, the query and the answer the hub held at the ask.
#[derive(Clone, Debug)]
struct Finding {
    id: String,
    name: String,
    q: String,
    was: Option<Value>,
    at: f64,
}

/// src/scenes/staffFollowHost.js `followInFrame`: a place's kind in the mode the page shows.
pub fn follow_in_frame(place: Option<&Value>, mode: &str) -> bool {
    let Some(d) = place else { return true };
    let kind = d.get("kind").and_then(Value::as_str).unwrap_or("");
    let m = match kind {
        "exterior" => "exterior",
        "interior" => "interior",
        "dungeon" | "gate" | "abyss" => "dungeon",
        _ => return false,
    };
    m == mode
}

/// What the staff hosts read each frame.
#[derive(Clone, Debug, Default)]
pub struct StaffFeed {
    /// My glyphs as the relay said them (`dev`, `shadowfang`, ...).
    pub glyphs: Vec<String>,
    /// The Staff Panel is joined to this game (`door.panel()`).
    pub panel: bool,
    /// The page's mode (`exterior`, `interior`, `dungeon`) and where I stand (`mode|x,y`).
    pub mode: String,
    pub where_key: String,
    /// The hub's `frozen` (s since the epoch) and its nudge, heard since the last frame.
    pub frozen: Option<f64>,
    pub nudged: bool,
    /// The hub's `fol` words for the follow, and the target's pose seen in the eye's room.
    pub follow_words: Vec<Value>,
    pub seen: Option<HookPose>,
    /// The hub's `stp` words heard since the last frame (online.js onStaffTeleport -> staffTeleport.js receive).
    pub teleports: Vec<Value>,
    /// The page's answers to the hosts' place asks since the last frame: the ask's verb (`travel` the follow's,
    /// `land` a pull's) and whether the place stands.
    pub entered: Vec<(String, bool)>,
    /// The follow's eye's room (its own link's, None before it stands): `frame`'s `eye_room`.
    pub eye_room: Option<String>,
    /// The target rides (its pose's `rd`).
    pub seen_rides: bool,
    /// My event's boss while I steer it: its name, health, most health and whether it is dead.
    pub boss: Option<(String, f64, f64, bool)>,
    /// The players the staff view tags, and the panel's flags by account (net/staffHook.js validTags).
    pub tagged: Vec<Tagged>,
    pub flags: BTreeMap<String, StaffFlag>,
    /// The hub's last search answer (`hubFound`: `{ q, l: [{ id, sub }] }`).
    pub hub_found: Option<Value>,
    /// My map pixel, and the flat map's link's last answer (net/staffMap.js `answer`: `{ region, list, state }`).
    pub pixel: Option<(i32, i32)>,
    pub flat_answer: Option<Value>,
    /// A frozen screen hides me (`Hide me`).
    pub hidden: bool,
}

/// What a staff frame leaves for the draw.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaffDraw {
    /// The freeze screen: until (s), the reason and the invite; None when no freeze stands.
    pub freeze: Option<(f64, Option<String>, Option<String>)>,
    /// The boss bar while I steer (src/ui/staffPilotBar.js): its title and health line.
    pub pilot_bar: Option<(String, String)>,
    /// The dragon's saddle drawn over my view, its firing picture when true.
    pub saddle: Option<bool>,
    /// The staff view's boxes in screen pixels.
    pub tags: Vec<TagGroup>,
    /// The follow's camera this frame.
    pub follow_eye: Option<Pose>,
    /// A picked player's menu while it is open.
    pub menu: Option<TagMenu>,
}

/// The follow's own state (createStaffFollowHost's lets); `prepare` is the page's travel, asked as an intent.
#[derive(Clone, Debug, Default)]
struct FollowState {
    entered: Option<String>,
    entering: Option<String>,
    held: bool,
    parked: Option<String>,
    failed: Option<String>,
    retry_at: f64,
    retry_ms: f64,
}

pub struct StaffHosts {
    pub chat: StaffChat,
    chat_poll: Rate,
    pub hook: FollowHook,
    follow: FollowState,
    pub pilot: BossPilot,
    pilot_bar_up: bool,
    pub dragon: DragonRide,
    tags_asked: f64,
    view_was_on: bool,
    finding: Option<Finding>,
    known: BTreeMap<String, String>,
    /// FLAG-DISMISS: account -> the flag's key, oldest first; `dismissed_dirty` until the store keeps it.
    dismissed: Vec<(String, String)>,
    dismissed_dirty: bool,
    dismissed_loaded: bool,
    /// The flat map (Shift+N) and the politic map it reads, read from ARENA2 the first time it opens.
    pub flat: FlatMap,
    politic: Option<Option<dfo_assets::pak::PakFile>>,
    pub draw: StaffDraw,
    /// Where the follow's eye goes this frame (src/net/staffHook.js `tick`'s second half), for the online driver's
    /// eye link; None while the hub has not said `on` or no room is known.
    pub eye: Option<dfo_powers::staff::hook::EyeFrame>,
    /// The hub's teleport words (src/net/staffTeleport.js createStaffTeleportClient), and the pull being landed.
    pub tp: StaffTeleportClient,
    landing: Option<Value>,
}

impl Default for StaffHosts {
    fn default() -> Self {
        StaffHosts {
            chat: StaffChat::default(),
            chat_poll: Rate::new(1000.0 / (STAFF_POLL_MS / 3.0)),
            hook: FollowHook::default(),
            follow: FollowState { retry_ms: FOLLOW_RETRY_MS, ..FollowState::default() },
            pilot: BossPilot::default(),
            pilot_bar_up: false,
            dragon: DragonRide::new(),
            tags_asked: f64::NEG_INFINITY,
            view_was_on: false,
            finding: None,
            known: BTreeMap::new(),
            dismissed: Vec::new(),
            dismissed_dirty: false,
            dismissed_loaded: false,
            flat: FlatMap::default(),
            politic: None,
            draw: StaffDraw::default(),
            eye: None,
            tp: StaffTeleportClient::new(true),
            landing: None,
        }
    }
}

impl StaffHosts {
    /// The staff chat's asks, as the host answers them.
    fn chat_out(&mut self, outs: Vec<ChatOut>, out: &mut Out) {
        for o in outs {
            match o {
                ChatOut::Push(line) => {
                    out.staff.push(line.get("text").and_then(Value::as_str).unwrap_or("").to_owned())
                }
                ChatOut::Shown(_) | ChatOut::Select => {}
                ChatOut::Read { after } => out.intents.push(ask("staff-chat", "read", vec![after.to_string()])),
                ChatOut::Send(text) => out.intents.push(ask("staff-chat", "send", vec![text])),
                ChatOut::Nudge(id) => out.intents.push(ask("staff-chat", "nudge", vec![id.to_string()])),
                ChatOut::Frozen { until, reason, invite } => {
                    self.draw.freeze = (until > 0.0).then_some((until, reason, invite));
                    out.intents.push(ask("staff", "frozen", vec![until.to_string()]));
                }
            }
        }
    }

    /// A line typed on a tab while a freeze may stand (`send`): the Staff tab's goes to the thread; another tab's is
    /// refused with the frozen line. True when the freeze host claimed it.
    pub fn send(&mut self, tab: &str, text: &str, now: f64, out: &mut Out) -> bool {
        if tab == dfo_ui_social::staff_hosts::STAFF_TAB {
            let o = self.chat.say(text);
            self.chat_out(o, out);
            return true;
        }
        if self.chat.frozen(now) {
            out.staff.push(dfo_powers::staff::chat::FROZEN_CHAT.into());
            return true;
        }
        false
    }

    /// `/tpa <player>` (createStaffPull `command`): staff alone; the hub answers the line.
    pub fn pull_command(&self, player: &str, glyphs: &[String], out: &mut Out) {
        if !staff_pull_allowed(glyphs) {
            out.talk.push("Only an admin or the Shadow Fang may bring a player.".into());
            return;
        }
        out.intents.push(ask("staff", "pull", vec![player.to_owned()]));
        out.talk.push(staff_pull_line(player));
    }

    /// The hub's pull landed me (src/scenes/staffPullHost.js `land`): refused at once when `why` says so; else the
    /// place is asked as an intent and the landing answered in [`StaffHosts::entered`].
    pub fn pull_land(&self, dest: &Value, why: Option<&str>, out: &mut Out) -> Result<(), String> {
        if let Some(no) = why {
            return Err(no.to_owned());
        }
        out.intents.push(ask("staff", "land", vec![dest.to_string()]));
        Ok(())
    }

    /// The hub's `stp` words (src/net/staffTeleport.js `receive`): a pull lands here (staffPullHost.js `land`); a
    /// capture is answered `unavailable`.
    // shortcut: a staff ask's capture (my exact place, staffTeleport.js `capture`) is refused; upgrade when the page
    // keeps its staff destination (world.js staffHere).
    fn teleport_words(&mut self, words: &[Value], out: &mut Out) {
        for w in words {
            for o in self.tp.receive(w, || Err(())) {
                match o {
                    TpOut::Send(f) => out.intents.push(ask("staff", "stp", vec![f.to_string()])),
                    TpOut::Land { ticket, dest } => match self.pull_land(&dest, None, out) {
                        Ok(()) => self.landing = Some(ticket),
                        Err(no) => {
                            let f = self.tp.landed(&ticket, Some(&no));
                            out.intents.push(ask("staff", "stp", vec![f.to_string()]));
                        }
                    },
                    TpOut::Settle { .. } => {}
                }
            }
        }
    }

    /// The page answered a place ask: the follow's entering (`travel`, staffFollowHost.js prepare's two arms) or a
    /// pull's landing (`land`: the hub told `landed`, the line said once it stands).
    pub fn entered(&mut self, verb: &str, ok: bool, now: f64, out: &mut Out) {
        match verb {
            "travel" => self.follow_entered(ok, now),
            "land" => {
                let Some(ticket) = self.landing.take() else { return };
                let f = self.tp.landed(&ticket, (!ok).then_some("unavailable"));
                out.intents.push(ask("staff", "stp", vec![f.to_string()]));
                if ok {
                    out.talk.push(STAFF_PULLED_LINE.into());
                }
            }
            _ => {}
        }
    }

    /// `/dragon [on|off|blue|brass]` (createStaffDragonHost `command`): `on` None turns the ride over.
    pub fn dragon_command(&mut self, on: Option<bool>, look: Option<f64>, glyphs: &Value, fly_was: bool) -> String {
        if !may_ride_dragon(glyphs) {
            return "Only an Admin may ride the Dwarven Dragon.".into();
        }
        let riding = self.dragon.riding();
        let on = on.unwrap_or(!riding);
        let name = |l: f64| if l != 0.0 { "Aetherbright" } else { "Dwarven" };
        if on && riding {
            if let Some(l) = look {
                self.dragon.set_look(l);
                return format!("You ride the {} Dragon.", name(l));
            }
        }
        if on == riding {
            return if on {
                "You are already riding the Dwarven Dragon.".into()
            } else {
                "You are not riding the Dwarven Dragon.".into()
            };
        }
        if on {
            let l = look.unwrap_or(0.0);
            self.dragon.mount(fly_was, l);
            format!("You mount the {} Dragon. Click to fire its cannons; /dragon to land.", name(l))
        } else {
            self.dragon.land();
            "You land the Dwarven Dragon.".into()
        }
    }

    /// The panel's `pilot` word (createStaffPilotHost `word`).
    pub fn pilot_word(&mut self, m: &Value, now: f64, out: &mut Out) {
        if m.get("on") != Some(&Value::Bool(true)) {
            if self.pilot.piloting() {
                self.pilot_end("left", out);
            }
            return;
        }
        let ev = m.get("ev").and_then(Value::as_str).unwrap_or("");
        if !self.pilot.start(ev, now) {
            out.intents.push(ask("staff-panel", "pilot", vec!["off".into(), ev.into(), "bad".into()]));
            return;
        }
        out.intents.push(ask("staff-panel", "pilot", vec!["on".into(), ev.into()]));
    }

    fn pilot_end(&mut self, why: &str, out: &mut Out) {
        let ev = self.pilot.key().map(|k| k.get(2..).unwrap_or("").to_owned()).unwrap_or_default();
        self.pilot.stop();
        out.intents.push(ask("staff-panel", "pilot", vec!["off".into(), ev, why.into()]));
    }

    /// One frame, in the JS's order: the freeze's clock, then the follow (with the pilot under it), the view's tags and
    /// the dragon's saddle. `project` puts a scene point on the screen (None behind the eye).
    pub fn step(&mut self, now: f64, feed: &StaffFeed, project: &dyn Fn([f64; 3]) -> Option<[f64; 2]>, out: &mut Out) {
        if let Some(u) = feed.frozen {
            let o = self.chat.heard_frozen(u, now);
            self.chat_out(o, out);
        }
        if feed.nudged {
            let o = self.chat.heard_nudge(now);
            self.chat_out(o, out);
        }
        if self.chat_poll.due(now, false) {
            let o = self.chat.tick(now);
            self.chat_out(o, out);
        }
        for w in &feed.follow_words {
            self.hook.heard(w, true);
        }
        self.teleport_words(&feed.teleports, out);
        for (verb, ok) in &feed.entered {
            self.entered(verb, *ok, now, out);
        }
        self.eye = self.hook.frame(feed.seen, feed.eye_room.as_deref());
        self.follow_frame(now, feed, out);
        self.pilot_frame(feed, out);
        self.draw.follow_eye = self.follow_eye(feed);
        self.view_frame(now, feed, project, out);
        self.draw.saddle = self.dragon.riding().then(|| self.dragon.firing(now));
    }

    /// createStaffFollowHost `frame`: true while the follow holds the page (its body stands in no room).
    fn follow_frame(&mut self, now: f64, feed: &StaffFeed, out: &mut Out) -> bool {
        let f = &mut self.follow;
        if !self.hook.locked() {
            if f.held {
                f.held = false;
                f.entered = None;
                f.parked = Some(feed.where_key.clone());
            }
            if f.parked.as_ref().is_some_and(|p| feed.hidden || *p != feed.where_key) {
                f.parked = None;
            }
            return f.parked.is_some();
        }
        f.held = true;
        let d = self.hook.place();
        let key = d.as_ref().map(staff_destination_key);
        let retrying = key.is_some() && key == f.failed && now < f.retry_at;
        let here = d.as_ref().is_some_and(|d| d.get("kind").and_then(Value::as_str) == Some("exterior"))
            && feed.mode == "exterior"
            && feed.seen.is_some();
        if let (Some(d), None) = (&d, &f.entering) {
            if key != f.entered && !retrying && !here {
                f.entering = key.clone();
                out.intents.push(ask("staff", "travel", vec![d.to_string()]));
            }
        }
        true
    }

    /// The page's travel answered the follow's entering (the promise's two arms).
    pub fn follow_entered(&mut self, ok: bool, now: f64) {
        let f = &mut self.follow;
        let Some(key) = f.entering.take() else { return };
        if ok {
            f.entered = Some(key);
            f.failed = None;
            f.retry_ms = FOLLOW_RETRY_MS;
        } else {
            f.retry_ms = if f.failed.as_ref() == Some(&key) {
                (f.retry_ms * 2.0).min(FOLLOW_RETRY_MAX_MS)
            } else {
                FOLLOW_RETRY_MS
            };
            f.failed = Some(key);
            f.retry_at = now + f.retry_ms;
            f.entered = None;
        }
    }

    /// createStaffFollowHost `eye`: the target's pose as my camera, while locked and in frame.
    fn follow_eye(&self, feed: &StaffFeed) -> Option<Pose> {
        if self.follow.entering.is_some() || !self.hook.locked() {
            return None;
        }
        if !follow_in_frame(self.hook.place().as_ref(), &feed.mode) {
            return None;
        }
        let v = feed.seen?;
        let eye = if feed.seen_rides { RIDE_EYE_HEIGHT } else { CAPSULE_HEIGHT - 0.2 };
        Some(Pose { eye: [v.x as f32, (v.y + eye) as f32, v.z as f32], yaw: v.yaw as f32, pitch: v.pitch as f32 })
    }

    /// createStaffPilotHost `frame`: the boss bar while I steer; the steering ends when its boss fell.
    fn pilot_frame(&mut self, feed: &StaffFeed, out: &mut Out) {
        if !self.pilot.piloting() {
            if self.pilot_bar_up {
                self.draw.pilot_bar = None;
                self.pilot_bar_up = false;
            }
            return;
        }
        if let Some(why) = self.pilot.lost(feed.boss.as_ref().map(|b| b.3)) {
            self.pilot_end(why, out);
        }
        self.draw.pilot_bar = match (&feed.boss, self.pilot.piloting()) {
            (Some((name, hp, max, dead)), true) => {
                pilot_bar_model(name, *hp, *max, *dead).map(|(b, line)| (b.title, line))
            }
            _ => None,
        };
        self.pilot_bar_up = self.draw.pilot_bar.is_some();
    }

    /// createStaffViewHost `frame`: on for a staff member with a line act and the panel joined; the tags asked again
    /// every STAFF_TAGS_ASK_MS; each tagged player over its head, crowds merged.
    fn view_frame(
        &mut self,
        now: f64,
        feed: &StaffFeed,
        project: &dyn Fn([f64; 3]) -> Option<[f64; 2]>,
        out: &mut Out,
    ) {
        let glyphs: Vec<&str> = feed.glyphs.iter().map(String::as_str).collect();
        let on = feed.panel && !staff_line_acts(&glyphs).is_empty();
        if on && (!self.view_was_on || now - self.tags_asked >= STAFF_TAGS_ASK_MS) {
            self.tags_asked = now;
            out.intents.push(ask("staff-panel", "tags", vec![]));
        }
        self.view_was_on = on;
        if !on {
            self.draw.tags.clear();
            return;
        }
        self.answered(feed, out);
        if self.finding.as_ref().is_some_and(|f| now - f.at >= STAFF_FIND_WAIT_MS) {
            let f = self.finding.take().map(|f| f.name).unwrap_or_default();
            out.mid.push(no_account_text(&f));
        }
        let tagged = feed
            .tagged
            .iter()
            .filter_map(|t| {
                let p = project([t.feet[0], t.feet[1] + STAFF_TAG_HEAD_M, t.feet[2]])?;
                let line = staff_tag_words(self.flag_of(feed, t.sub.as_deref()).as_ref(), t.monsters, t.concealed);
                Some((p, TagMember { id: t.id.clone(), name: t.name.clone(), line }))
            })
            .collect();
        self.draw.tags = crowded(tagged);
        if let Some(Some(m)) = &self.politic {
            let politic = |x: i32, y: i32| ground_politic(m, x, y);
            let mut flat = std::mem::take(&mut self.flat);
            flat.frame(feed.flat_answer.as_ref(), &|sub| self.flag_of(feed, sub), feed.pixel, &politic);
            self.flat = flat;
        }
    }

    /// Shift+N (the staff view's `flatMap().toggle()`): only while the view is on and the politic map reads.
    pub fn toggle_flat_map(&mut self, feed: &StaffFeed, out: &mut Out) -> bool {
        let glyphs: Vec<&str> = feed.glyphs.iter().map(String::as_str).collect();
        if !feed.panel || staff_line_acts(&glyphs).is_empty() {
            return false;
        }
        let pak = self.politic.get_or_insert_with(|| {
            let bytes = dfo_assets::arena2_path().and_then(|a| crate::places::maps_bytes(&a).ok())?;
            dfo_assets::maps::MapsFile::new(&bytes[0], &bytes[1], &bytes[2]).ok().map(|m| m.politic_pak)
        });
        let Some(m) = pak else { return false };
        self.flat.toggle(feed.pixel, &|x, y| ground_politic(m, x, y), out)
    }

    /// A dot's or a row's press on the flat map (`choose`): the tag menu for that traveller.
    pub fn flat_pick(&mut self, now: f64, id: &str, feed: &StaffFeed, out: &mut Out) {
        let ours = feed.flat_answer.as_ref().and_then(|v| v.get("list")).and_then(Value::as_array);
        let p = ours.and_then(|l| l.iter().find(|p| p.get("id").and_then(Value::as_str) == Some(id)));
        let Some(p) = p else { return };
        let name = p.get("name").and_then(Value::as_str).unwrap_or("");
        let sub = p.get("sub").and_then(Value::as_str).filter(|s| dfo_powers::staff::follow::id_ok(s));
        match sub.map(str::to_owned).or_else(|| self.known.get(id).cloned()) {
            Some(sub) => self.chosen(&sub, name, feed),
            None => self.search(now, id, name, feed, out),
        }
    }

    /// `flagOf`: the panel's flag on an account, none once this staff member dismissed what it says.
    fn flag_of(&self, feed: &StaffFeed, sub: Option<&str>) -> Option<StaffFlag> {
        let sub = sub?;
        let f = feed.flags.get(sub)?;
        let key = staff_flag_key(f);
        (!self.dismissed.iter().any(|(s, k)| s == sub && *k == key)).then(|| f.clone())
    }

    /// A tag's click (`pick`): the player's account as the page knows it, else the hub's search by the name they wear.
    pub fn pick(&mut self, now: f64, id: &str, feed: &StaffFeed, out: &mut Out) {
        let t = feed.tagged.iter().find(|t| t.id == id);
        let name = t.map_or_else(String::new, |t| t.name.clone());
        let sub = t.and_then(|t| t.sub.clone()).or_else(|| self.known.get(id).cloned());
        match sub {
            Some(sub) => self.chosen(&sub, &name, feed),
            None => self.search(now, id, &name, feed, out),
        }
    }

    /// `search`: the hub asked for the name (askFind's own cut), its row matched by the socket, never by the name.
    fn search(&mut self, now: f64, id: &str, name: &str, feed: &StaffFeed, out: &mut Out) {
        let q: String = name.trim().chars().take(HUB_FIND_Q_MAX as usize).collect::<String>().trim().to_owned();
        if q.is_empty() {
            out.mid.push(no_account_text(name));
            return;
        }
        let was = feed.hub_found.clone();
        self.finding = Some(Finding { id: id.into(), name: name.into(), q: q.to_lowercase(), was, at: now });
        if !self.answered(feed, out) {
            out.intents.push(ask("hub", "find", vec![q]));
        }
    }

    /// `answered`: the search settled by the hub's answer to the same name (a no only from an answer after the ask).
    fn answered(&mut self, feed: &StaffFeed, out: &mut Out) -> bool {
        let (Some(f), Some(found)) = (&self.finding, &feed.hub_found) else { return false };
        let q = found.get("q").and_then(Value::as_str).unwrap_or("").to_lowercase();
        if q != f.q {
            return false;
        }
        let rows = found.get("l").and_then(Value::as_array);
        let row = rows.and_then(|l| l.iter().find(|r| r.get("id").and_then(Value::as_str) == Some(f.id.as_str())));
        let sub =
            row.and_then(|r| r.get("sub")).and_then(Value::as_str).filter(|s| dfo_powers::staff::follow::id_ok(s));
        if sub.is_none() && f.was.as_ref() == Some(found) {
            return false;
        }
        let Some(f) = self.finding.take() else { return false };
        let Some(sub) = sub else {
            out.mid.push(no_account_text(&f.name));
            return true;
        };
        if self.known.len() >= KNOWN_MAX {
            self.known.clear();
        }
        self.known.insert(f.id, sub.to_owned());
        self.chosen(sub, &f.name, feed);
        true
    }

    /// `chosen`: the picked player's menu, the line menu's staff acts and the dismiss row for a flagged player.
    fn chosen(&mut self, sub: &str, name: &str, feed: &StaffFeed) {
        let glyphs: Vec<&str> = feed.glyphs.iter().map(String::as_str).collect();
        let mut rows = staff_line_acts(&glyphs);
        if self.flag_of(feed, Some(sub)).is_some() {
            rows.push("dismiss");
        }
        let name = if name.is_empty() { sub } else { name };
        self.draw.menu = Some(TagMenu { name: name.into(), sub: sub.into(), rows });
    }

    /// A row of the open menu pressed: Follow follows at once and hands the panel its card; Dismiss keeps the flag off
    /// this staff member's own tags; every other act is the panel's to check and carry out.
    pub fn menu_act(&mut self, row: &str, feed: &StaffFeed, out: &mut Out) {
        let Some(m) = self.draw.menu.take().filter(|m| m.rows.contains(&row)) else { return };
        match row {
            "follow" => {
                // shortcut: the panel's card is asked beside the follow; the JS asks it once the follow took. Upgrade
                // when the source answers the follow.
                out.intents.push(ask("staff", "follow", vec![m.sub.clone()]));
                let name: String = m.name.chars().take(64).collect();
                out.intents.push(ask("staff-panel", "act", vec!["follow".into(), m.sub, name]));
            }
            "dismiss" => {
                if let Some(f) = feed.flags.get(&m.sub) {
                    self.dismissed.retain(|(s, _)| *s != m.sub);
                    self.dismissed.push((m.sub, staff_flag_key(f)));
                    let over = self.dismissed.len().saturating_sub(DISMISSED_FLAGS_MAX);
                    self.dismissed.drain(..over);
                    self.dismissed_dirty = true;
                }
            }
            act => out.intents.push(ask("staff-act", act, vec![m.sub, m.name])),
        }
    }

    /// `loadDismissedFlags`: the kept list (`[[account, key], ...]`), the newest DISMISSED_FLAGS_MAX, valid ids only.
    pub fn load_dismissed(&mut self, raw: &str) {
        let v: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
        let rows = v.as_array().map(Vec::as_slice).unwrap_or(&[]);
        let from = rows.len().saturating_sub(DISMISSED_FLAGS_MAX);
        self.dismissed = rows[from..]
            .iter()
            .filter_map(|e| {
                let (s, k) = (e.get(0)?.as_str()?, e.get(1)?.as_str()?);
                dfo_powers::staff::follow::id_ok(s).then(|| (s.to_owned(), k.to_owned()))
            })
            .collect();
    }

    /// `saveDismissedFlags`: the list to keep once a dismissal changed it.
    pub fn take_dismissed_save(&mut self) -> Option<String> {
        std::mem::take(&mut self.dismissed_dirty).then(|| json!(self.dismissed).to_string())
    }

    /// The dismissed flags kept in the page's store: read at the first frame, written when a dismissal changed them.
    pub fn keep_dismissed(&mut self, store: &mut crate::store::Store) {
        if !self.dismissed_loaded {
            self.dismissed_loaded = true;
            let raw = store.get(DISMISSED_KEY, "null").to_owned();
            self.load_dismissed(&raw);
        }
        if let Some(raw) = self.take_dismissed_save() {
            store.set(DISMISSED_KEY, raw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_freeze_heard_paints_the_screen_and_the_poll_reads_the_thread() {
        let mut h = StaffHosts::default();
        let feed = StaffFeed { frozen: Some(2e9), ..StaffFeed::default() };
        let mut out = Out::default();
        h.step(1000.0, &feed, &|_| None, &mut out);
        assert!(h.draw.freeze.is_some());
        assert!(h.chat.frozen(1000.0));
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "frozen")));
    }

    #[test]
    fn the_dragon_answers_only_an_admin_and_turns_its_ride_over() {
        let mut h = StaffHosts::default();
        assert!(h.dragon_command(None, None, &json!(["mod"]), false).starts_with("Only an Admin"));
        assert!(h.dragon_command(None, None, &json!(["dev"]), false).starts_with("You mount"));
        assert!(h.dragon.riding());
        h.step(0.0, &StaffFeed::default(), &|_| None, &mut Out::default());
        assert!(h.draw.saddle.is_some());
        assert!(h.dragon_command(None, None, &json!(["dev"]), false).starts_with("You land"));
    }

    #[test]
    fn the_staff_view_merges_crowded_tags() {
        let mut h = StaffHosts::default();
        let feed = StaffFeed {
            panel: true,
            glyphs: vec!["dev".into()],
            tagged: vec![
                Tagged { id: "a".into(), name: "Ann".into(), ..Tagged::default() },
                Tagged { id: "b".into(), name: "Bo".into(), feet: [0.1, 0.0, 0.0], ..Tagged::default() },
            ],
            ..StaffFeed::default()
        };
        let mut out = Out::default();
        h.step(0.0, &feed, &|p| Some([p[0] * 100.0 + 400.0, 300.0]), &mut out);
        assert_eq!(h.draw.tags.len(), 1);
        assert_eq!(h.draw.tags[0].members.len(), 2);
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "tags")));
    }

    fn flagged() -> StaffFeed {
        let flag = StaffFlag { level: Some("red".into()), why: "gold".into(), watch: false };
        StaffFeed {
            panel: true,
            glyphs: vec!["mod".into()],
            tagged: vec![Tagged {
                id: "sock1".into(),
                name: "Ann".into(),
                sub: Some("acct1".into()),
                ..Tagged::default()
            }],
            flags: [("acct1".to_string(), flag)].into(),
            ..StaffFeed::default()
        }
    }

    #[test]
    fn a_tag_click_opens_the_menu_and_a_dismissed_flag_leaves_my_tags() {
        let mut h = StaffHosts::default();
        let feed = flagged();
        h.step(0.0, &feed, &|_| Some([400.0, 300.0]), &mut Out::default());
        assert_eq!(h.draw.tags[0].members[0].line, "gold");
        h.pick(0.0, "sock1", &feed, &mut Out::default());
        let m = h.draw.menu.clone().unwrap();
        assert!(m.rows.contains(&"follow") && m.rows.contains(&"dismiss") && !m.rows.contains(&"freeze"));
        h.menu_act("dismiss", &feed, &mut Out::default());
        let kept = h.take_dismissed_save().unwrap();
        assert!(h.take_dismissed_save().is_none());
        h.step(1.0, &feed, &|_| Some([400.0, 300.0]), &mut Out::default());
        assert_eq!(h.draw.tags[0].members[0].line, "", "dismissed for me");
        let mut again = StaffHosts::default();
        again.load_dismissed(&kept);
        assert!(again.flag_of(&feed, Some("acct1")).is_none());
        h.pick(2.0, "sock1", &feed, &mut Out::default());
        let mut out = Out::default();
        h.menu_act("follow", &feed, &mut out);
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "follow")));
    }

    #[test]
    fn an_unknown_account_is_searched_by_name_and_matched_by_socket() {
        let mut h = StaffHosts::default();
        let mut feed = flagged();
        feed.tagged[0].sub = None;
        let mut out = Out::default();
        h.pick(0.0, "sock1", &feed, &mut out);
        assert!(out
            .intents
            .iter()
            .any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "find" && a.args == ["Ann"])));
        feed.hub_found = Some(json!({ "q": "ann", "l": [{ "id": "sock1", "sub": "acct1" }] }));
        h.step(100.0, &feed, &|_| None, &mut Out::default());
        assert_eq!(h.draw.menu.as_ref().map(|m| m.sub.as_str()), Some("acct1"));
        let mut lost = StaffHosts::default();
        feed.hub_found = None;
        lost.pick(0.0, "sock1", &feed, &mut Out::default());
        let mut out = Out::default();
        lost.step(STAFF_FIND_WAIT_MS, &feed, &|_| None, &mut out);
        assert_eq!(out.mid, vec![no_account_text("Ann")]);
    }

    #[test]
    fn the_flat_map_opens_on_my_region_with_its_travellers_most_urgent_first() {
        // a made politic map: region 17 a block of land in a sea, region 18 beside it
        let politic = |x: i32, y: i32| match (x, y) {
            (10..=19, 10..=14) => 128 + 17,
            (20..=29, 10..=14) => 128 + 18,
            _ => 0,
        };
        let mut f = FlatMap::default();
        let mut out = Out::default();
        assert!(f.toggle(Some((12, 11)), &politic, &mut out));
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.args == ["17"])));
        let answer = json!({ "region": 17, "state": "open", "list": [
            { "id": "s1", "name": "Bo", "px": 11, "py": 11 },
            { "id": "s2", "sub": "acct1", "name": "Zed", "px": 12, "py": 12 },
        ]});
        let red = StaffFlag { level: Some("high".into()), why: "gold".into(), watch: false };
        let flag_of = |s: Option<&str>| (s == Some("acct1")).then(|| red.clone());
        f.frame(Some(&answer), &flag_of, Some((12, 11)), &politic);
        let v = f.view.clone().unwrap();
        assert_eq!(v.players[0].name, "Zed", "the flagged first");
        assert_eq!(v.bbox, Some([6, 6, 23, 18]));
        assert_eq!(v.me, Some((12.5, 11.5)));
        assert!(v.hint.starts_with("2 travellers"));
        assert_eq!(f.land_at(20, 10, &politic), Land::Other);
        f.step_region(-18, &mut out);
        assert_eq!(f.region, Some(70), "wraps round the regions");
        assert!(!f.toggle(None, &politic, &mut out));
    }

    #[test]
    fn the_flat_map_reads_the_games_politic_map() {
        if dfo_assets::arena2_path().is_none_or(|a| !a.join("MAPS.BSA").exists()) {
            return eprintln!("flat map: no ARENA2, skipped");
        }
        let mut h = StaffHosts::default();
        // Daggerfall's own pixel: the region of Daggerfall (17)
        let feed = StaffFeed { pixel: Some((207, 213)), ..flagged() };
        let mut out = Out::default();
        assert!(h.toggle_flat_map(&feed, &mut out));
        h.step(0.0, &feed, &|_| None, &mut Out::default());
        let v = h.flat.view.clone().unwrap();
        assert_eq!(v.name, "Daggerfall");
        assert!(v.bbox.is_some() && v.me.is_some(), "{v:?}");
    }

    // pkg-winrows-pastbay
    #[test]
    fn a_provinces_box_is_found_past_the_bay() {
        let Some(f0) = continent_frame() else { return };
        // a made province: Skyrim's region (62) a block of land past the Bay
        let (cx, cy) = (1600, -300);
        let politic = |x: i32, y: i32| if (x - cx).abs() <= 40 && (y - cy).abs() <= 24 { 128 + 62 } else { 0 };
        let mut f = FlatMap::default();
        let b = f.box_of(62, &politic).expect("a box past the Bay");
        assert!(b[0] <= cx - 40 && b[2] >= cx + 40 && b[1] <= cy - 24 && b[3] >= cy + 24, "{b:?}");
        assert!(b[0] >= f0[0] && b[3] <= f0[3], "within the continent's frame");
        // and through the client's own politic map, the trace's Skyrim
        if dfo_assets::arena2_path().is_none_or(|a| !a.join("MAPS.BSA").exists()) {
            return;
        }
        let mut h = StaffHosts::default();
        let feed = StaffFeed { pixel: Some((cx, cy)), ..flagged() };
        assert!(h.toggle_flat_map(&feed, &mut Out::default()));
        h.step(0.0, &feed, &|_| None, &mut Out::default());
        let v = h.flat.view.clone().unwrap();
        assert_eq!(v.name, dfo_assets::maps::REGION_NAMES[62]);
        assert!(v.bbox.is_some() && v.me.is_some(), "{v:?}");
    }

    #[test]
    fn a_follow_that_failed_waits_before_it_tries_again() {
        let mut h = StaffHosts::default();
        h.follow_entered(false, 0.0);
        assert!(h.follow.failed.is_none(), "nothing was entering");
        let mut waits = Vec::new();
        for k in 0..6 {
            h.follow.entering = Some("x|1,2".into());
            h.follow_entered(false, 0.0);
            waits.push(h.follow.retry_ms);
            assert_eq!(h.follow.retry_at, h.follow.retry_ms, "try {k}");
        }
        assert_eq!(waits, [5000.0, 10000.0, 20000.0, 40000.0, 60000.0, 60000.0], "doubling to a minute");
        h.follow.entering = Some("x|1,2".into());
        h.follow_entered(true, 0.0);
        assert_eq!(h.follow.retry_ms, FOLLOW_RETRY_MS, "a follow that took starts the wait over");
        assert!(follow_in_frame(Some(&json!({ "kind": "gate" })), "dungeon"));
        assert!(!follow_in_frame(Some(&json!({ "kind": "gate" })), "exterior"));
    }

    #[test]
    fn a_pull_lands_as_a_place_ask_and_the_hub_hears_it_landed() {
        let mut h = StaffHosts::default();
        let dest = json!({ "kind": "exterior", "pixel": { "x": 207, "y": 213 }, "yaw": 0, "pitch": 0, "pos": [1.0, 2.0, 3.0] });
        let feed = StaffFeed {
            teleports: vec![json!({ "t": "stp", "k": "pull", "ticket": "abcdefgh12345678", "dest": dest })],
            ..StaffFeed::default()
        };
        let mut out = Out::default();
        h.step(0.0, &feed, &|_| None, &mut out);
        let land = out.intents.iter().find_map(|i| match i {
            dfo_intent::Intent::Ui(a) if a.verb == "land" => Some(a.args[0].clone()),
            _ => None,
        });
        assert!(land.is_some(), "the landing is asked: {:?}", out.intents);
        let mut out = Out::default();
        let feed = StaffFeed { entered: vec![("land".into(), true)], ..StaffFeed::default() };
        h.step(1.0, &feed, &|_| None, &mut out);
        let landed = out
            .intents
            .iter()
            .any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "stp" && a.args[0].contains("landed")));
        assert!(landed && out.talk.iter().any(|t| t == STAFF_PULLED_LINE));
    }
}
