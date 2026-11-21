//! `src/net/safety/chatStamp.js` (the page's half: the tab a line is heard on, a stampable line and the bytes a stamp
//! signs - minting and verifying are the relay's and the service's) and `src/net/chatVoice.js` (an admin's Me/Red
//! switch beside the chat's field), with the hub channel reading (`src/net/hubShards.js`) the tab needs.

use serde_json::Value;

use super::util::{js_len, js_space, json_quote};
use crate::js::is_safe_integer;
use crate::peer::util::get;

/// src/net/safety/chatStamp.js `STAMP_V`: the only version signed or read.
pub const STAMP_V: &str = "chat-stamp1";
/// src/net/safety/chatStamp.js `STAMP_TABS`: the tabs a stamped line can be heard on.
pub const STAMP_TABS: [&str; 8] = ["world", "region", "lang", "trade", "lfg", "party", "guild", "local"];
/// src/net/safety/chatStamp.js `PUBLIC_TABS`: the tabs said to everyone in a channel.
pub const PUBLIC_TABS: [&str; 5] = ["world", "region", "lang", "trade", "lfg"];
/// src/net/hubShards.js `HUB_SHARDS`, `REGION_SHARDS`, `REGION_CHANNELS`, `REGION_SPLIT`.
const HUB_SHARDS: u32 = 16;
const REGION_SHARDS: u32 = 4;
const REGION_CHANNELS: u32 = 71;
const REGION_SPLIT: u32 = 62;

/// src/net/safety/chatStamp.js `STAMP_RE`: a 64-byte signature in base64url, 86 characters.
pub fn stamp_ok(sg: &str) -> bool {
    sg.len() == 86 && sg.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// src/net/hubShards.js's `canon`: one or two digits written as their number writes them, under `n`.
fn canon_digits(d: &str, n: u32) -> bool {
    (1..=2).contains(&d.len())
        && d.bytes().all(|b| b.is_ascii_digit())
        && !(d.len() == 2 && d.starts_with('0'))
        && d.parse::<u32>().is_ok_and(|x| x < n)
}

/// src/net/hubShards.js `isRegionBus`: `chat:region.<r>`, r under REGION_CHANNELS (the Bay's 62 and the provinces' nine).
pub fn is_region_bus(key: &str) -> bool {
    key.strip_prefix("chat:region.").is_some_and(|r| canon_digits(r, REGION_CHANNELS))
}

/// src/net/hubShards.js `channelOf`: a shard's channel (a hub shard's world, a region shard's region), else the key.
pub fn channel_of(key: &str) -> String {
    if let Some(k) = key.strip_prefix("chat:world.") {
        if canon_digits(k, HUB_SHARDS) {
            return "chat:world".into();
        }
    }
    if let Some((r, k)) = key.strip_prefix("chat:region.").and_then(|s| s.split_once('.')) {
        if canon_digits(r, REGION_SPLIT) && canon_digits(k, REGION_SHARDS) {
            return format!("chat:region.{r}");
        }
    }
    key.to_string()
}

/// src/net/safety/chatStamp.js `stampTabOf`: the tab a line is heard on, from the room's key and its channel `ch`.
pub fn stamp_tab_of(key: &str, ch: Option<&Value>) -> &'static str {
    match ch.and_then(Value::as_str) {
        Some("party") => return "party",
        Some("guild") => return "guild",
        _ => {}
    }
    let k = channel_of(key);
    if k == "chat:world" {
        "world"
    } else if is_region_bus(&k) {
        "region"
    } else if k.starts_with("chat:lang.") {
        "lang"
    } else if k == "chat:trade" {
        "trade"
    } else if k == "chat:lfg" {
        "lfg"
    } else {
        "local"
    }
}

/// src/net/safety/chatStamp.js `stampableLine`: every field its type, the tab one of the tabs.
pub fn stampable_line(l: Option<&Value>) -> bool {
    let s = |k| get(l, k).and_then(Value::as_str);
    l.is_some_and(Value::is_object)
        && s("tab").is_some_and(|t| STAMP_TABS.contains(&t))
        && s("sub").is_some_and(|x| (1..=64).contains(&js_len(x)))
        && s("name").is_some_and(|x| js_len(x) <= 64)
        && get(l, "at").and_then(Value::as_f64).is_some_and(|a| is_safe_integer(a) && a > 0.0)
        && s("text").is_some_and(|x| js_len(x) <= 512)
}

/// src/net/safety/chatStamp.js `stampBytes`: the text a stamp signs (its UTF-8 is the bytes) - `chat-stamp1\n[tab,sub,name,at,text]`.
/// `at` is a safe integer for any stampable line.
pub fn stamp_text(tab: &str, sub: &str, name: &str, at: f64, text: &str) -> String {
    format!(
        "{STAMP_V}\n[{},{},{},{},{}]",
        json_quote(tab),
        json_quote(sub),
        json_quote(name),
        super::util::js_num_str(at),
        json_quote(text)
    )
}

/// src/net/chatVoice.js `VOICE_ASK_MS`: how long Me's press while hidden waits for its second.
pub const VOICE_ASK_MS: f64 = 4000.0;
/// src/net/chatVoice.js `voiceAskText`.
pub const VOICE_ASK_TEXT: &str = "This shows you to players. Turn Hide off? Press Me again to say yes.";
/// src/net/chatVoice.js `voiceShownText`.
pub const VOICE_SHOWN_TEXT: &str = "Hide is off. Players see you once your game reconnects.";
/// src/net/chatVoice.js `voiceOpenPanelText`.
pub const VOICE_OPEN_PANEL_TEXT: &str = "Open the Staff Panel to show yourself.";
/// src/net/chatVoice.js `voiceHiddenText`.
pub const VOICE_HIDDEN_TEXT: &str =
    "Not sent: you are hidden, so players would not see it. Pick Red, or press Me to show yourself.";

/// src/net/chatVoice.js `isCommandLine`: a line starting with "/" past its leading space.
pub fn is_command_line(text: &str) -> bool {
    text.trim_start_matches(js_space).starts_with('/')
}

/// What a press of the switch does (src/net/chatVoice.js `pick`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoicePick {
    /// The voice was set.
    Set,
    /// Me pressed while hidden: the ask, said on the tab.
    Ask(&'static str),
    /// Me pressed again: the host asks the Staff Panel to show me, then says `voice_shown_text(ok)`.
    ShowMe,
}

/// What a typed line does (src/net/chatVoice.js `send`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiceSend {
    /// Hand this line to the host's onSend.
    Send(String),
    /// Held in the field, with this said on the tab.
    Held(&'static str),
}

/// src/net/chatVoice.js `createChatVoice`: the switch, with my glyphs, the kept voice (`red`, the uiPrefs `chatAs`) and the
/// mint's hidden word.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatVoice {
    /// My glyphs as the service last issued them.
    pub glyphs: Vec<String>,
    /// The kept voice is Red.
    pub red: bool,
    hidden: bool,
    asked_at: f64,
}

impl ChatVoice {
    /// A switch on Me, not hidden.
    pub fn new(glyphs: Vec<String>, red: bool) -> Self {
        Self { glyphs, red, hidden: false, asked_at: f64::NEG_INFINITY }
    }
    fn admin(&self) -> bool {
        self.glyphs.iter().any(|g| g == "dev")
    }
    /// src/net/chatVoice.js `shown`: the switch stands on a public tab for an admin.
    pub fn shown(&self, tab: &str) -> bool {
        self.admin() && PUBLIC_TABS.contains(&tab)
    }
    /// src/net/chatVoice.js `mode`.
    pub fn mode(&self) -> &'static str {
        if self.red {
            "red"
        } else {
            "me"
        }
    }
    /// src/net/chatVoice.js `asking`: Me's press while hidden waits for its second.
    pub fn asking(&self, now: f64) -> bool {
        now - self.asked_at <= VOICE_ASK_MS
    }
    /// src/net/chatVoice.js `hidden`.
    pub fn hidden(&self) -> bool {
        self.hidden
    }
    /// src/net/chatVoice.js `adopt`: the mint's word on whether my token is a hidden staff member's.
    pub fn adopt(&mut self, issued: Option<&Value>) {
        self.hidden = get(issued, "hidden") == Some(&Value::Bool(true));
    }
    /// src/net/chatVoice.js `pick`: a press on one side of the switch.
    pub fn pick(&mut self, want_red: bool, now: f64) -> VoicePick {
        if want_red || !self.hidden {
            self.asked_at = f64::NEG_INFINITY;
            self.red = want_red;
            return VoicePick::Set;
        }
        if !self.asking(now) {
            self.asked_at = now;
            return VoicePick::Ask(VOICE_ASK_TEXT);
        }
        self.asked_at = f64::NEG_INFINITY;
        self.red = false;
        VoicePick::ShowMe
    }
    /// src/net/chatVoice.js `send`: Red's line with /red in front, a command or another tab's as typed, Me's while hidden held.
    pub fn send(&self, tab: &str, text: &str) -> VoiceSend {
        if !self.shown(tab) || is_command_line(text) {
            return VoiceSend::Send(text.to_string());
        }
        if self.red {
            return VoiceSend::Send(format!("/red {}", super::util::js_trim(text)));
        }
        if self.hidden {
            return VoiceSend::Held(VOICE_HIDDEN_TEXT);
        }
        VoiceSend::Send(text.to_string())
    }
}

/// What the switch says once the Staff Panel answered a show-me.
pub fn voice_shown_text(ok: bool) -> &'static str {
    if ok {
        VOICE_SHOWN_TEXT
    } else {
        VOICE_OPEN_PANEL_TEXT
    }
}
