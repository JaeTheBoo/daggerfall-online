//! The forced update (`src/ui/updateScreen.js`): when a new build is out, a banner counts down a minute, waits out a
//! fight or a death screen (two minutes at most), then a card stands for five seconds - the character saved, the
//! reload coming, a Reload Now button - and the page reloads (or the desktop app restarts).
//!
//! The host feeds its clock and whether the player is busy ([`ForcedUpdate::tick`]); the save and the reload go out as
//! [`UpdateOut`]. The build tag's fetch and the shell's update signal (src/net/updateNotice.js, src/systems/shellUpdates.js) are the net's.

use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_enhanced::tones::c;
use dfo_ui_enhanced::webfont::WebFace;

pub const UPDATE_WARN_MS: f64 = 60_000.0;
pub const UPDATE_SCREEN_MS: f64 = 5_000.0;
pub const UPDATE_HOLD_MAX_MS: f64 = 120_000.0;
pub const UPDATE_TICK_MS: f64 = 250.0;
pub const OLD_PAGE_ASK_MS: f64 = 5_000.0;

/// The words, the web build's and the app's.
pub mod words {
    pub fn banner(clock: &str) -> String {
        format!("A new version is out. Reloading in {clock}")
    }
    pub const HOLD: &str = "A new version is out. Reloading when this fight or death screen ends.";
    pub const TITLE: &str = "A New Version Is Out";
    pub const BODY: &str = "Your character is saved. You will be back in a few seconds on the new version.";
    pub const SAVING: &str = "Saving your character";
    pub const RELOADING: &str = "Reloading the game";
    pub const BUTTON: &str = "Reload Now";
    pub const APP_NOTICE: &str =
        "A new version of the game is ready. Your character will be saved and the app restarted in one minute.";
    pub fn app_banner(clock: &str) -> String {
        format!("A new version is ready. The app restarts in {clock}")
    }
    pub const APP_HOLD: &str = "A new version is ready. The app restarts when this fight or death screen ends.";
    pub const APP_BODY: &str = "Your character is saved. The app closes, updates and opens again by itself.";
    pub const RESTARTING: &str = "Restarting the app";
    pub const RESTART_BUTTON: &str = "Restart Now";
    pub const READY_NOTICE: &str = "A new version of the game is out. Reload the page when you are ready to play it.";
}

/// `countdownOf(ms)`: `m:ss`, rounded up.
pub fn countdown_of(ms: f64) -> String {
    let s = (ms / 1000.0).ceil().max(0.0) as i64;
    format!("{}:{:02}", s / 60, s % 60)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Warn,
    Hold,
    Screen,
    Go,
}

/// What the run asks of the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateOut {
    /// The notice in chat as the run starts.
    Notice,
    /// Save the character (as the card first stands).
    Save,
    /// Reload the page, or restart the app.
    Reload,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForcedUpdate {
    pub app: bool,
    pub started_at: f64,
    pub hold_since: Option<f64>,
    pub screen_at: Option<f64>,
    pub done: bool,
    /// The banner's or the card's clock, as last ticked.
    pub now: f64,
    phase: Phase,
    button: [f64; 4],
}

impl ForcedUpdate {
    /// `startForcedUpdate`: answers the run and the notice to post.
    pub fn start(now: f64, app: bool) -> (Self, UpdateOut) {
        let run = ForcedUpdate {
            app,
            started_at: now,
            hold_since: None,
            screen_at: None,
            done: false,
            now,
            phase: Phase::Warn,
            button: [0.0; 4],
        };
        (run, UpdateOut::Notice)
    }

    /// `updatePhase`.
    pub fn phase_at(&self, now: f64, busy: bool) -> Phase {
        if let Some(at) = self.screen_at {
            return if now - at >= UPDATE_SCREEN_MS { Phase::Go } else { Phase::Screen };
        }
        if now - self.started_at < UPDATE_WARN_MS {
            return Phase::Warn;
        }
        if busy && self.hold_since.is_none_or(|h| now - h < UPDATE_HOLD_MAX_MS) {
            return Phase::Hold;
        }
        Phase::Screen
    }

    pub fn tick(&mut self, now: f64, busy: bool) -> Vec<UpdateOut> {
        if self.done {
            return Vec::new();
        }
        self.now = now;
        self.phase = self.phase_at(now, busy);
        match self.phase {
            Phase::Go => self.go(),
            Phase::Screen if self.screen_at.is_none() => {
                self.screen_at = Some(now);
                vec![UpdateOut::Save]
            }
            Phase::Hold => {
                self.hold_since.get_or_insert(now);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn go(&mut self) -> Vec<UpdateOut> {
        if self.done {
            return Vec::new();
        }
        self.done = true;
        vec![UpdateOut::Reload]
    }

    /// The card's button; every other key and click is held while the card stands.
    pub fn click(&mut self, x: f64, y: f64) -> Vec<UpdateOut> {
        let [bx, by, bw, bh] = self.button;
        if self.screen_at.is_some() && x >= bx && y >= by && x < bx + bw && y < by + bh {
            return self.go();
        }
        Vec::new()
    }

    /// The banner's or the hold's line.
    pub fn banner_text(&self) -> String {
        let clock = countdown_of(UPDATE_WARN_MS - (self.now - self.started_at));
        match (self.phase, self.app) {
            (Phase::Hold, false) => words::HOLD.into(),
            (Phase::Hold, true) => words::APP_HOLD.into(),
            (_, false) => words::banner(&clock),
            (_, true) => words::app_banner(&clock),
        }
    }

    /// The banner at the top, or the card over a dark veil. `face` 15px, `title` 19px, `count` 22px.
    pub fn draw(&mut self, out: &mut Quads, face: &WebFace, title: &WebFace, count: &WebFace, width: f64, height: f64) {
        let fill = |out: &mut Quads, r: [f64; 4], col: [f64; 4]| {
            out.push(Quad { tex: None, x: r[0], y: r[1], w: r[2], h: r[3], uv: FULL_UV, color: col })
        };
        let gold = c("#d9a94e");
        let bone = c("#e9dfcf");
        let Some(at) = self.screen_at else {
            let t = self.banner_text();
            let w = (face.width(&t) + 32.0).min(width - 32.0);
            let r = [((width - w) / 2.0).round(), 12.0, w, face.line_h + 16.0];
            fill(out, [r[0] - 1.0, r[1] - 1.0, r[2] + 2.0, r[3] + 2.0], gold);
            fill(out, r, c("rgba(27,21,16,0.94)"));
            face.draw(out, &t, r[0] + 16.0, r[1] + 8.0, bone);
            return;
        };
        fill(out, [0.0, 0.0, width, height], c("rgba(11,9,7,0.92)"));
        let cw = 360f64.min(width - 32.0);
        let lines: Vec<(&WebFace, String, [f64; 4])> = vec![
            (title, words::TITLE.into(), gold),
            (face, (if self.app { words::APP_BODY } else { words::BODY }).into(), bone),
            (face, format!("\u{2713} {}", words::SAVING), c("#7fb37a")),
            (face, format!("\u{25cf} {}", if self.app { words::RESTARTING } else { words::RELOADING }), gold),
            (count, countdown_of(UPDATE_SCREEN_MS - (self.now - at)), gold),
        ];
        // the body wraps to the card's width
        let mut rows: Vec<(&WebFace, String, [f64; 4], bool)> = Vec::new();
        for (i, (f, t, col)) in lines.into_iter().enumerate() {
            if i == 1 {
                let mut line = String::new();
                for w in t.split_whitespace() {
                    let next = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
                    if !line.is_empty() && f.width(&next) > cw - 40.0 {
                        rows.push((f, std::mem::replace(&mut line, w.to_string()), col, true));
                    } else {
                        line = next;
                    }
                }
                rows.push((f, line, col, true));
            } else {
                rows.push((f, t, col, !(i == 2 || i == 3)));
            }
        }
        let btn_t = if self.app { words::RESTART_BUTTON } else { words::BUTTON };
        let bh = face.line_h + 14.0;
        let ch = 36.0 + dfo_js::sum(rows.iter().map(|r| r.0.line_h + 4.0)) + 12.0 * 3.0 + bh;
        let (cx, cy) = (((width - cw) / 2.0).round(), ((height - ch) / 2.0).round());
        fill(out, [cx - 6.0, cy - 6.0, cw + 12.0, ch + 12.0], c("#2b241d"));
        fill(out, [cx - 2.0, cy - 2.0, cw + 4.0, ch + 4.0], c("#4a3d2f"));
        fill(out, [cx, cy, cw, ch], c("#1f1a15"));
        let mut y = cy + 18.0;
        for (i, (f, t, col, centred)) in rows.iter().enumerate() {
            let x = if *centred { cx + (cw - f.width(t)) / 2.0 } else { cx + 20.0 };
            f.draw(out, t, x, y, *col);
            y += f.line_h + 4.0;
            if i == 0 || i + 1 == rows.len() || t.starts_with('\u{25cf}') {
                y += 8.0;
            }
        }
        let bw = face.width(btn_t) + 36.0;
        self.button = [cx + (cw - bw) / 2.0, y, bw, bh];
        fill(out, self.button, gold);
        let [bx, by, _, _] = self.button;
        fill(out, [bx + 1.0, by + 1.0, bw - 2.0, bh - 2.0], c("#2b241d"));
        face.draw(out, btn_t, bx + 18.0, by + 7.0, gold);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warn_hold_screen_go() {
        let (mut r, n) = ForcedUpdate::start(0.0, false);
        assert_eq!(n, UpdateOut::Notice);
        assert!(r.tick(30_000.0, true).is_empty());
        assert_eq!(r.banner_text(), "A new version is out. Reloading in 0:30");
        assert!(r.tick(60_000.0, true).is_empty());
        assert_eq!(r.banner_text(), words::HOLD);
        assert!(r.tick(150_000.0, true).is_empty());
        assert_eq!(r.tick(180_000.0, true), vec![UpdateOut::Save], "two minutes of hold at most");
        assert!(r.tick(184_000.0, true).is_empty());
        assert_eq!(r.tick(185_000.0, false), vec![UpdateOut::Reload]);
        assert!(r.tick(186_000.0, false).is_empty());
        assert_eq!(countdown_of(61_001.0), "1:02");
        assert_eq!(countdown_of(-5.0), "0:00");
    }
}
