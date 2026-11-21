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
use dfo_powers::staff::teleport::{staff_destination_key, staff_pull_allowed, staff_pull_line, STAFF_PULLED_LINE};
use dfo_ui_hud::staff_pilot::pilot_bar_model;
use dfo_ui_social::chat_safety::staff_line_acts;
use dfo_ui_systems::staff::{crowded, TagGroup, TagMember, STAFF_TAGS_ASK_MS, STAFF_TAG_HEAD_M};
use serde_json::Value;

use super::{ask, Out};
use crate::rate::Rate;

/// src/scenes/staffFollowHost.js `FOLLOW_RETRY_MS` and `FOLLOW_RETRY_MAX_MS`.
pub const FOLLOW_RETRY_MS: f64 = 5000.0;
pub const FOLLOW_RETRY_MAX_MS: f64 = 60000.0;
/// src/player/motor.js: the eye over a rider's feet and a walker's (`RIDE_EYE_HEIGHT`, `CAPSULE_HEIGHT - 0.2`).
const RIDE_EYE_HEIGHT: f64 = 2.51;
const CAPSULE_HEIGHT: f64 = 1.8;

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
    /// The target rides (its pose's `rd`).
    pub seen_rides: bool,
    /// My event's boss while I steer it: its name, health, most health and whether it is dead.
    pub boss: Option<(String, f64, f64, bool)>,
    /// The players the staff view tags: id, name, the flag's words, feet.
    pub tagged: Vec<(String, String, String, [f64; 3])>,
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
    pub draw: StaffDraw,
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
            draw: StaffDraw::default(),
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

    /// The hub's pull landed me (`land`): the travel goes as a request; the line once it stands.
    pub fn pull_land(&self, dest: &Value, why: Option<&str>, out: &mut Out) -> Result<(), String> {
        if let Some(no) = why {
            return Err(no.to_owned());
        }
        out.intents.push(ask("staff", "travel", vec![dest.to_string()]));
        out.talk.push(STAFF_PULLED_LINE.into());
        Ok(())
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
        let tagged = feed
            .tagged
            .iter()
            .filter_map(|(id, name, line, feet)| {
                let p = project([feet[0], feet[1] + STAFF_TAG_HEAD_M, feet[2]])?;
                Some((p, TagMember { id: id.clone(), name: name.clone(), line: line.clone() }))
            })
            .collect();
        self.draw.tags = crowded(tagged);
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
                ("a".into(), "Ann".into(), String::new(), [0.0, 0.0, 0.0]),
                ("b".into(), "Bo".into(), String::new(), [0.1, 0.0, 0.0]),
            ],
            ..StaffFeed::default()
        };
        let mut out = Out::default();
        h.step(0.0, &feed, &|p| Some([p[0] * 100.0 + 400.0, 300.0]), &mut out);
        assert_eq!(h.draw.tags.len(), 1);
        assert_eq!(h.draw.tags[0].members.len(), 2);
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "tags")));
    }

    #[test]
    fn a_follow_that_failed_waits_before_it_tries_again() {
        let mut h = StaffHosts::default();
        h.follow_entered(false, 0.0);
        assert!(h.follow.failed.is_none(), "nothing was entering");
        assert!(follow_in_frame(Some(&json!({ "kind": "gate" })), "dungeon"));
        assert!(!follow_in_frame(Some(&json!({ "kind": "gate" })), "exterior"));
    }
}
