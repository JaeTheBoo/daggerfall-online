//! The two staff strips at the top of the screen:
//! - the freeze notice (`src/ui/freezeScreen.js`): a player frozen by staff reads why, until when, and the staff's
//!   Discord invite with a Copy press ([`StaffOut::CopyInvite`]);
//! - the staff follow bar (`src/ui/staffFollowBar.js`): a staff member's line (following someone, hidden or shown),
//!   with Hide me / Show myself and, while following, Unlock.
//!
//! The freeze's words for the time and the invite's check are the net's (src/net/staffChat.js `untilText`, `inviteOf`).

use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_enhanced::tones::c;
use dfo_ui_enhanced::webfont::WebFace;

pub const FROZEN_TITLE: &str = "Frozen by staff";
pub const FROZEN_BODY: &str = "You can only look around. Talk to staff in the Staff tab of the chat.";
pub fn frozen_until(until: &str) -> String {
    format!("Frozen {until}.")
}
pub fn frozen_reason(reason: &str) -> String {
    format!("Reason: {reason}")
}
pub fn staff_invite(url: &str) -> String {
    format!("Our Discord: {url}")
}
pub const COPY: &str = "Copy";

/// `STAFF_TAG_COLORS` the bar wears (src/ui/staffTags.js).
pub const STAFF_NAME: &str = "#7FE3F0";
pub const STAFF_PLATE: &str = "rgba(16,19,23,0.86)";
pub const STAFF_HIGH: &str = "#e0503c";
pub const STAFF_PLAIN: &str = "#d8cfae";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaffOut {
    /// Copy the invite's words to the clipboard.
    CopyInvite(String),
    /// Hide me (true) or Show myself (false).
    Hide(bool),
    Unlock,
}

fn fill(out: &mut Quads, r: [f64; 4], col: [f64; 4]) {
    out.push(Quad { tex: None, x: r[0], y: r[1], w: r[2], h: r[3], uv: FULL_UV, color: col });
}

/// A 1px border round `r` with `ground` inside it, so a see-through ground never stacks on its own edge.
fn boxed(out: &mut Quads, r: [f64; 4], edge: [f64; 4], ground: [f64; 4]) {
    let [x, y, w, h] = r;
    for e in
        [[x, y, w, 1.0], [x, y + h - 1.0, w, 1.0], [x, y + 1.0, 1.0, h - 2.0], [x + w - 1.0, y + 1.0, 1.0, h - 2.0]]
    {
        fill(out, e, edge);
    }
    fill(out, [x + 1.0, y + 1.0, w - 2.0, h - 2.0], ground);
}

fn inside(r: Option<[f64; 4]>, x: f64, y: f64) -> bool {
    r.is_some_and(|r| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3])
}

/// The freeze as the server says it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Freeze {
    /// Epoch seconds the freeze lasts to; 0 or less is none.
    pub until: f64,
    /// `untilText(until)`.
    pub until_text: String,
    pub reason: Option<String>,
    pub invite: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FreezeScreen {
    copy: Option<[f64; 4]>,
    words: String,
}

impl FreezeScreen {
    /// The notice, centred at the top; nothing when not frozen. `title` 18px, `body` 14px.
    pub fn draw(&mut self, out: &mut Quads, title: &WebFace, body: &WebFace, f: &Freeze, width: f64) {
        self.copy = None;
        if f.until <= 0.0 {
            return;
        }
        let mut lines: Vec<(&WebFace, String, &str)> = vec![
            (title, FROZEN_TITLE.into(), "#b9d8ff"),
            (body, FROZEN_BODY.into(), "#e8eef6"),
            (body, frozen_until(&f.until_text), "#e8eef6"),
        ];
        if let Some(r) = f.reason.as_deref().filter(|r| !r.is_empty()) {
            lines.push((body, frozen_reason(r), "#e8eef6"));
        }
        let invite = f.invite.as_deref().map(staff_invite);
        let copy_w = body.width(COPY) + 20.0;
        let inner = lines
            .iter()
            .map(|(f, t, _)| f.width(t))
            .chain(invite.iter().map(|t| body.width(t) + 8.0 + copy_w))
            .fold(0.0, f64::max);
        let w = (inner + 32.0).min(560f64.min(width - 32.0));
        let h = 20.0
            + dfo_js::sum(lines.iter().map(|l| l.0.line_h + 4.0))
            + if invite.is_some() { body.line_h + 10.0 } else { 0.0 };
        let x = ((width - w) / 2.0).round();
        fill(out, [x, 12.0, w, h], c("#8fb4d8"));
        fill(out, [x + 1.0, 13.0, w - 2.0, h - 2.0], c("rgba(14,22,34,0.88)"));
        let mut y = 22.0;
        for (face, t, col) in &lines {
            face.draw(out, t, x + (w - face.width(t)) / 2.0, y, c(col));
            y += face.line_h + 4.0;
        }
        if let Some(t) = invite {
            let total = body.width(&t) + 8.0 + copy_w;
            let lx = x + (w - total) / 2.0;
            body.draw(out, &t, lx, y + 6.0, c("#e8eef6"));
            let r = [lx + body.width(&t) + 8.0, y + 3.0, copy_w, body.line_h + 6.0];
            fill(out, r, c("#8fb4d8"));
            fill(out, [r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0], c("#1d2e44"));
            body.draw(out, COPY, r[0] + 10.0, r[1] + 3.0, c("#e8eef6"));
            self.copy = Some(r);
            self.words = f.invite.clone().unwrap_or_default();
        }
    }

    pub fn click(&self, x: f64, y: f64) -> Option<StaffOut> {
        inside(self.copy, x, y).then(|| StaffOut::CopyInvite(self.words.clone()))
    }
}

/// The follow bar's reading.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Follow {
    pub following: bool,
    pub name: String,
    pub hidden: bool,
    /// A hide or show asked and not yet answered.
    pub asking: bool,
    /// The followed player is in view.
    pub seeing: bool,
}

impl Follow {
    pub fn line(&self) -> String {
        if self.following && !self.seeing {
            "Following - finding them\u{2026}".into()
        } else if self.following {
            if self.name.is_empty() {
                "Following".into()
            } else {
                format!("Following {}", self.name)
            }
        } else if self.hidden {
            "Hidden".into()
        } else {
            "Shown to players".into()
        }
    }

    pub fn hide_word(&self) -> &'static str {
        if self.asking {
            "\u{2026}"
        } else if self.hidden {
            "Show myself"
        } else {
            "Hide me"
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StaffFollowBar {
    hide: Option<[f64; 4]>,
    unlock: Option<[f64; 4]>,
    hidden: bool,
}

impl StaffFollowBar {
    /// The bar, centred 10px from the top, 13px words.
    pub fn draw(&mut self, out: &mut Quads, face: &WebFace, f: &Follow, width: f64) {
        self.hidden = f.hidden;
        let line = f.line();
        let bw = |t: &str| face.width(t) + 16.0;
        let hide_w = bw(f.hide_word());
        let unlock_w = if f.following { bw("Unlock") + 8.0 } else { 0.0 };
        let w = 10.0 + face.width(&line) + 8.0 + hide_w + unlock_w + 6.0;
        let h = face.line_h + 6.0;
        let x = ((width - w) / 2.0).round();
        let edge = [127.0 / 255.0, 227.0 / 255.0, 240.0 / 255.0];
        boxed(out, [x, 10.0, w, h], [edge[0], edge[1], edge[2], 0.35], c(STAFF_PLATE));
        let shadowed = |out: &mut Quads, t: &str, tx: f64, col: [f64; 4]| {
            face.draw(out, t, tx + 2.0, 13.0 + 2.0, [0.0, 0.0, 0.0, 0.85]);
            face.draw(out, t, tx, 13.0, col);
        };
        shadowed(out, &line, x + 10.0, c(STAFF_NAME));
        let mut bx = x + 10.0 + face.width(&line) + 8.0;
        let mut button = |out: &mut Quads, t: &str, edge_c: [f64; 4], ground: [f64; 4]| {
            let r = [bx, 11.5, bw(t), h - 3.0];
            boxed(out, r, edge_c, ground);
            shadowed(out, t, r[0] + 8.0, c(STAFF_PLAIN));
            bx += r[2] + 8.0;
            r
        };
        self.hide =
            Some(button(out, f.hide_word(), [edge[0], edge[1], edge[2], 0.45], [edge[0], edge[1], edge[2], 0.12]));
        self.unlock = f
            .following
            .then(|| button(out, "Unlock", c(STAFF_HIGH), [224.0 / 255.0, 80.0 / 255.0, 60.0 / 255.0, 0.35]));
    }

    pub fn click(&self, x: f64, y: f64) -> Option<StaffOut> {
        if inside(self.hide, x, y) {
            Some(StaffOut::Hide(!self.hidden))
        } else if inside(self.unlock, x, y) {
            Some(StaffOut::Unlock)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_follow_bar_says_what_it_does() {
        let f = Follow { following: true, name: "Mira".into(), seeing: true, ..Default::default() };
        assert_eq!(f.line(), "Following Mira");
        assert_eq!(Follow { following: true, ..Default::default() }.line(), "Following - finding them\u{2026}");
        assert_eq!(Follow { hidden: true, ..Default::default() }.hide_word(), "Show myself");
        assert_eq!(frozen_until("for 2 hours"), "Frozen for 2 hours.");
    }
}
