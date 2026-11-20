//! An event's line on its way to the board (`src/systems/eventNotices.js`): kept for the board's news and filed in the
//! journal, or said where it went before the board when the board is off.

use super::kinds::event_kind;

/// `EVENT_NOTICES_KEPT`: the lines kept waiting at most.
pub const EVENT_NOTICES_KEPT: usize = 32;
/// `EVENT_BOARD_PREF`: the player's switch for the board and its news.
pub const EVENT_BOARD_PREF: &str = "eventBoard";
/// `EVENT_BOARD_PIECE`: the board's piece in the HUD editor.
pub const EVENT_BOARD_PIECE: &str = "events";

/// `eventBoardOn`: the switch (`pref`, the stored value: on unless `false`) and, under Enhanced Plus, the piece not put
/// away in the HUD editor (`piece_off`).
pub fn event_board_on(pref: Option<bool>, enhanced: bool, piece_off: bool) -> bool {
    pref != Some(false) && !(enhanced && piece_off)
}

/// `eventKindShown`: a kind's chip (its stored pref; on unless `false`).
pub fn event_kind_shown(pref: Option<bool>) -> bool {
    pref != Some(false)
}

/// A line waiting for the board's frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub kind: String,
    pub text: String,
    pub at: f64,
    pub id: Option<String>,
}

/// Where `eventNotice` sent a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeRoute {
    /// An empty line: nothing said (the JS's `false`).
    Empty,
    /// The board is off: said in the chat (`off` seated and not a raid's line).
    Chat,
    /// The board is off: said on the HUD's line.
    Hud,
    /// Filed in the journal alone (its kind turned off).
    Filed,
    /// Filed in the journal and kept for the board.
    Kept,
}

/// The lines waiting, and whether a chat door (`off`) is seated.
#[derive(Debug, Default, Clone)]
pub struct EventNotices {
    waiting: Vec<Notice>,
    /// `seatEventBoard`'s `off`: a chat door is seated.
    pub off_seated: bool,
}

impl EventNotices {
    /// `eventNoticeElsewhere(kind, text)`: where a line goes with the board off.
    pub fn elsewhere(&self, kind: &str) -> NoticeRoute {
        if self.off_seated && kind != "raid" {
            NoticeRoute::Chat
        } else {
            NoticeRoute::Hud
        }
    }

    /// `eventNotice(kind, text, id)`: `board_on` is eventBoardOn, `shown` eventKindShown, `now_ms` the page's clock.
    /// A kind not listed is the gate's.
    pub fn notice(
        &mut self,
        kind: &str,
        text: &str,
        id: Option<&str>,
        board_on: bool,
        shown: &dyn Fn(&str) -> bool,
        now_ms: f64,
    ) -> NoticeRoute {
        let s = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
        if s.is_empty() {
            return NoticeRoute::Empty;
        }
        if !board_on {
            return self.elsewhere(kind);
        }
        let k = if event_kind(kind).is_some() { kind } else { "gate" };
        if !shown(k) {
            return NoticeRoute::Filed;
        }
        let id = id.filter(|i| !i.is_empty()).map(String::from);
        self.waiting.push(Notice { kind: k.into(), text: s.into(), at: now_ms, id });
        if self.waiting.len() > EVENT_NOTICES_KEPT {
            self.waiting.drain(..self.waiting.len() - EVENT_NOTICES_KEPT);
        }
        NoticeRoute::Kept
    }

    /// `takeEventNotices`: the lines waiting, oldest first, taken.
    pub fn take(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.waiting)
    }
}
