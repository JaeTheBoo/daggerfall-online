//! The rest window, ported from `src/ui/restWindow.js`: the selection page (rest for a while, rest until healed,
//! loiter) on REST00I0, the hours prompt, the illegal-camping question, the running page on REST01I0 (hours past) or
//! REST02I0 (hours remaining) with its stop button, the act's channel bar, and the refusal and end notes as SPOP.RCI
//! message boxes. Without the art it keeps the JS's text chain.
//!
//! The window decides nothing: `canRest`, the session's clock, the act's channel and the limits on the hours are the
//! rest rules'. It answers [`RestRequest`]s, and the app moves it on with [`RestWindow::refuse`],
//! [`RestWindow::ask_hours`], [`RestWindow::start`], [`RestWindow::hours_refused`], [`RestWindow::channel`],
//! [`RestWindow::camp_wait`] and [`RestWindow::end`].

use dfo_ui::hud::Art;
use dfo_ui::msgbox::{
    draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt,
    DEFAULT_HIGHLIGHT_COLOR,
};
use dfo_ui::native::{draw_backdrop, draw_img, draw_img_crop, native_metrics, Metrics, BLACK, NATIVE_W};
use dfo_ui::text::{draw_text, measure_text, shadow_text, Font, Label};
use dfo_ui::{Quad, Quads, FULL_UV};

/// `REST_VEIL`: the enhanced skin's translucent veil; the classic skin keeps DFU's opaque black.
pub const REST_VEIL: [f64; 4] = [0.0, 0.0, 0.0, 0.35];
const PANEL: [f64; 4] = [0.05, 0.05, 0.09, 0.92];
const TEXT: [f64; 4] = [0.86, 0.82, 0.68, 1.0];
const DIM: [f64; 4] = [0.55, 0.52, 0.45, 1.0];

/// `REST_RECTS`: the three selection buttons, children of the main panel.
pub const REST_WHILE: [f64; 4] = [4.0, 13.0, 48.0, 24.0];
pub const REST_HEALED: [f64; 4] = [53.0, 13.0, 48.0, 24.0];
pub const REST_LOITER: [f64; 4] = [102.0, 13.0, 48.0, 24.0];
pub const REST_COUNTER_RECT: [f64; 4] = [0.0, 50.0, 105.0, 41.0];
pub const REST_COUNTER_TEXT_RECT: [f64; 4] = [4.0, 10.0, 16.0, 8.0];
pub const REST_STOP_RECT: [f64; 4] = [33.0, 26.0, 40.0, 10.0];
pub const REST_COUNTER_LABEL_Y: f64 = 2.0;
pub const REST_PANEL_Y: f64 = 50.0;
/// `REST_COUNTER_X`: (320 - 105) / 2, the half pixel kept.
pub const REST_COUNTER_X: f64 = (NATIVE_W - REST_COUNTER_RECT[2]) / 2.0;

/// `PROMPT_MAX_CHARS` and `PROMPT_INITIAL`: the field holds 8 digits and opens on "0".
pub const PROMPT_MAX_CHARS: usize = 8;
pub const PROMPT_INITIAL: &str = "0";
pub const REST_PROMPT: &str = "Rest how many hours : ";
pub const LOITER_PROMPT: &str = "Loiter how many hours : ";
pub const ILLEGAL_REST_WARNING: &str = "It is illegal to camp in or near a city. Continue?";
pub const LOITER_OFFER_LINE: &str = "3 - Loiter instead";

/// `restPanelX`: the main panel centred by REST00I0's own width.
pub fn rest_panel_x(img_w: f64) -> f64 {
    (NATIVE_W - img_w) / 2.0
}

fn in_rect([rx, ry, rw, rh]: [f64; 4], ox: f64, oy: f64, x: f64, y: f64) -> bool {
    x >= ox + rx && y >= oy + ry && x < ox + rx + rw && y < oy + ry + rh
}

/// A selection button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestButton {
    While,
    Healed,
    Loiter,
}

/// `restButtonAt`.
pub fn rest_button_at(vx: f64, vy: f64, panel_w: f64) -> Option<RestButton> {
    let ox = rest_panel_x(panel_w);
    [(REST_WHILE, RestButton::While), (REST_HEALED, RestButton::Healed), (REST_LOITER, RestButton::Loiter)]
        .into_iter()
        .find(|(r, _)| in_rect(*r, ox, REST_PANEL_Y, vx, vy))
        .map(|(_, b)| b)
}

/// `restStopHit`: the stop button, in the counter panel's frame.
pub fn rest_stop_hit(vx: f64, vy: f64) -> bool {
    in_rect(REST_STOP_RECT, REST_COUNTER_X, REST_PANEL_Y, vx, vy)
}

/// The vitals the running page shows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RestVitals {
    pub health: f64,
    pub max_health: f64,
    pub fatigue: f64,
    pub magicka: f64,
}

/// `restVitalsLine`.
pub fn rest_vitals_line(v: &RestVitals) -> String {
    let f = |x: f64| if x.is_finite() { x.floor() as i64 } else { 0 };
    format!("Health {}/{}  Fatigue {}  Magicka {}", f(v.health), f(v.max_health), f(v.fatigue), f(v.magicka))
}

/// `restClockLine`, from the world clock's hour and minute.
pub fn rest_clock_line(hour: u32, minute: u32, loiter: bool) -> String {
    format!("World time {hour:02}:{minute:02} - you {} on your own clock", if loiter { "wait" } else { "rest" })
}

/// The kind of rest running or asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestMode {
    /// Rest for a while (hours remaining).
    Timed,
    /// Rest until healed (hours past).
    Full,
    Loiter,
    /// The online act: a fire, a tent, a bed or a candle.
    Act,
}

/// The window's page.
#[derive(Debug, Clone, PartialEq)]
pub enum RestPage {
    Selection,
    /// The illegal-camping question, before `pending` goes on.
    Confirm(RestButton),
    Hours,
    HoursRefused(Vec<String>),
    /// `refused`: CanRest's message; `loiter_offer` adds "3 - Loiter instead".
    Refused {
        lines: Vec<String>,
        loiter_offer: bool,
    },
    /// The act's channel bar. `title` is `REST_ACT_TEXT`'s channel line.
    Channel {
        title: String,
    },
    /// A camp mate's night: "Resting with <name>...".
    CampWait(String),
    Resting,
    Ended(Vec<String>),
}

/// What the running page and the channel read each frame.
pub trait RestState {
    /// The running session: total hours past (full rest) or hours remaining.
    fn hours(&self) -> i64;
    fn vitals(&self) -> Option<RestVitals>;
    /// The shared world clock's `(hour, minute)`, when online.
    fn world_clock(&self) -> Option<(u32, u32)> {
        None
    }
    /// The act's channel, `0.0..=1.0` (`_actT / channelSeconds`).
    fn channel_fraction(&self) -> f64 {
        0.0
    }
    /// `illegalRestWarning() && restPlace().inTownOutside`: ask before a rest outside in town.
    fn warn_illegal(&self) -> bool {
        false
    }
    /// The prompts and the warning in the player's language.
    fn rest_prompt(&self) -> String {
        REST_PROMPT.into()
    }
    fn loiter_prompt(&self) -> String {
        LOITER_PROMPT.into()
    }
    fn illegal_warning(&self) -> String {
        ILLEGAL_REST_WARNING.into()
    }
}

/// A press, as the app's request. Every press but `None` plays ButtonClick in the JS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RestRequest {
    None,
    /// "Rest for a while": run CanRest (`warned` once the illegal question was answered Yes), then
    /// [`RestWindow::ask_hours`] or [`RestWindow::refuse`].
    RestWhile {
        warned: bool,
    },
    /// "Rest until healed": CanRest, then start a full rest and move to the bed.
    RestHealed {
        warned: bool,
    },
    /// Begin `mode` for `hours`; the rules refuse too many with [`RestWindow::hours_refused`].
    Start {
        mode: RestMode,
        hours: u32,
    },
    /// The act's "loiter instead": the camp's roll is no longer this player's (`camp.settle`).
    LoiterInstead,
    /// End the running rest early (`session.endEarly()`).
    Stop,
    /// Stop holding the act's channel; `snuff` puts out a meditation candle unspent.
    StopChannel {
        snuff: bool,
    },
    /// The window closes (`onClose`).
    Close,
    /// The end note dismissed: close and `onRestFinished`.
    Finished,
}

/// A message-box page: its rows, its buttons, and the rows it is sized by when they differ (the hours field).
type BoxPlan = (Vec<BoxRow>, Vec<MbButton>, Option<Vec<BoxRow>>);

/// The three REST IMGs.
#[derive(Debug, Clone, Copy)]
pub struct RestArt {
    pub base: Art,
    pub hours_past: Art,
    pub hours_remaining: Art,
}

/// The rest window's own state: its page, the typed hours and the box under the pointer.
#[derive(Debug, Clone)]
pub struct RestWindow {
    pub page: RestPage,
    pub mode: Option<RestMode>,
    pub value: String,
    /// The Rest key's code (`getBinding('Rest')`): it closes the selection page and stops a rest.
    pub toggle_code: Option<String>,
    /// An act opened the window: backing out of a prompt closes instead of showing the selection.
    pub act: bool,
    /// The act is a meditation candle's kneel.
    pub meditate: bool,
    toggle_armed: bool,
    box_layout: Option<BoxLayout>,
}

fn digit(code: &str) -> Option<char> {
    let d = code.strip_prefix("Digit").or_else(|| code.strip_prefix("Numpad"))?;
    let c = d.chars().next()?;
    (d.len() == 1 && c.is_ascii_digit()).then_some(c)
}

impl RestWindow {
    /// The selection page; `toggle_code` is the Rest key.
    pub fn new(toggle_code: Option<String>) -> RestWindow {
        RestWindow {
            page: RestPage::Selection,
            mode: None,
            value: String::new(),
            toggle_code,
            act: false,
            meditate: false,
            toggle_armed: false,
            box_layout: None,
        }
    }

    /// CanRest refused (or the act found no point): the note, with the loiter offer where the act was refused.
    pub fn refuse(&mut self, lines: Vec<String>, loiter_offer: bool) {
        self.page = RestPage::Refused { lines, loiter_offer };
    }

    /// The hours prompt for `mode` (Timed after CanRest allowed it, or Loiter).
    pub fn ask_hours(&mut self, mode: RestMode) {
        self.mode = Some(mode);
        self.value = PROMPT_INITIAL.into();
        self.page = RestPage::Hours;
    }

    /// The rules refused the hours typed (`cannotLoiterLines`, or text 26 past 99 hours).
    pub fn hours_refused(&mut self, lines: Vec<String>) {
        self.value = PROMPT_INITIAL.into();
        self.page = RestPage::HoursRefused(lines);
    }

    /// The session began.
    pub fn start(&mut self, mode: RestMode) {
        self.mode = Some(mode);
        self.page = RestPage::Resting;
    }

    /// The act's channel began.
    pub fn channel(&mut self, title: String, meditate: bool) {
        self.act = true;
        self.meditate = meditate;
        self.mode = Some(RestMode::Act);
        self.page = RestPage::Channel { title };
    }

    /// A camp mate's night is held.
    pub fn camp_wait(&mut self, who: String) {
        self.page = RestPage::CampWait(who);
    }

    /// The rest ended with its note; `None` (died, or no note) closes at once and answers [`RestRequest::Finished`].
    pub fn end(&mut self, lines: Option<Vec<String>>) -> RestRequest {
        match lines {
            Some(l) => {
                self.page = RestPage::Ended(l);
                RestRequest::None
            }
            None => RestRequest::Finished,
        }
    }

    fn holds_toggle(&self) -> bool {
        matches!(self.page, RestPage::Selection | RestPage::Resting | RestPage::Channel { .. } | RestPage::CampWait(_))
    }

    fn home(&mut self) -> RestRequest {
        if !self.act {
            self.page = RestPage::Selection;
            return RestRequest::None;
        }
        RestRequest::Close
    }

    fn loiter(&mut self) -> RestRequest {
        self.ask_hours(RestMode::Loiter);
        RestRequest::LoiterInstead
    }

    fn button(&mut self, s: &dyn RestState, b: RestButton, warned: bool) -> RestRequest {
        if b != RestButton::Loiter && !warned && s.warn_illegal() {
            self.page = RestPage::Confirm(b);
            return RestRequest::None;
        }
        match b {
            RestButton::While => RestRequest::RestWhile { warned },
            RestButton::Healed => RestRequest::RestHealed { warned },
            RestButton::Loiter => {
                self.ask_hours(RestMode::Loiter);
                RestRequest::None
            }
        }
    }

    /// `input`: a key down, by its code (`Digit1`, `KeyF`, `Enter`, `Escape`, `Backspace`).
    pub fn key_down(&mut self, s: &dyn RestState, code: &str) -> RestRequest {
        let toggle = self.toggle_code.as_deref() == Some(code);
        if self.holds_toggle() && (code == "Escape" || toggle) {
            self.toggle_armed = true;
        }
        let page = self.page.clone();
        let offer = matches!(page, RestPage::Refused { loiter_offer: true, .. });
        if (matches!(page, RestPage::Channel { .. }) || offer) && (code == "Digit3" || code == "KeyL") {
            return self.loiter();
        }
        match page {
            RestPage::Channel { .. } | RestPage::CampWait(_) => RestRequest::None,
            RestPage::Refused { .. } => RestRequest::Close,
            RestPage::HoursRefused(_) => self.home(),
            RestPage::Confirm(b) => match code {
                "KeyY" | "Enter" => self.button(s, b, true),
                "KeyN" | "Escape" => {
                    self.page = RestPage::Selection;
                    RestRequest::None
                }
                _ => RestRequest::None,
            },
            RestPage::Ended(_) => RestRequest::Finished,
            RestPage::Resting if code == "KeyS" => RestRequest::Stop,
            RestPage::Resting => RestRequest::None,
            RestPage::Selection => match code {
                "Digit1" | "KeyF" => self.button(s, RestButton::While, false),
                "Digit2" | "KeyU" => self.button(s, RestButton::Healed, false),
                "Digit3" | "KeyL" => self.button(s, RestButton::Loiter, false),
                _ => RestRequest::None,
            },
            RestPage::Hours => match code {
                "Escape" => self.home(),
                "Backspace" => {
                    self.value.pop();
                    RestRequest::None
                }
                "Enter" | "NumpadEnter" => {
                    if self.value.is_empty() {
                        self.value = PROMPT_INITIAL.into();
                        return self.home();
                    }
                    let hours = self.value.parse().unwrap_or(u32::MAX);
                    RestRequest::Start { mode: self.mode.unwrap_or(RestMode::Timed), hours }
                }
                _ => {
                    if let Some(d) = digit(code) {
                        if self.value.len() < PROMPT_MAX_CHARS {
                            self.value.push(d);
                        }
                    }
                    RestRequest::None
                }
            },
        }
    }

    /// `keyup`: Escape or the Rest key, released after its own press, stops a rest or closes the window.
    pub fn key_up(&mut self, code: &str) -> RestRequest {
        if !self.holds_toggle() || !(code == "Escape" || self.toggle_code.as_deref() == Some(code)) {
            return RestRequest::None;
        }
        if !std::mem::take(&mut self.toggle_armed) {
            return RestRequest::None;
        }
        match self.page {
            RestPage::Resting => RestRequest::Stop,
            RestPage::Channel { .. } => RestRequest::StopChannel { snuff: self.meditate },
            _ => RestRequest::Close,
        }
    }

    /// `click` at virtual `(vx, vy)`. `art` is the REST art when it loaded.
    pub fn click(&mut self, s: &dyn RestState, art: Option<&RestArt>, vx: f64, vy: f64) -> RestRequest {
        match self.page.clone() {
            RestPage::Confirm(b) => match self.box_layout.as_ref().and_then(|l| message_box_hit(l, vx, vy)) {
                Some(MbButton::Yes) => self.button(s, b, true),
                Some(MbButton::No) => {
                    self.page = RestPage::Selection;
                    RestRequest::None
                }
                _ => RestRequest::None,
            },
            RestPage::Ended(_) => RestRequest::Finished,
            RestPage::Refused { .. } => RestRequest::Close,
            RestPage::HoursRefused(_) => self.home(),
            RestPage::Resting if art.is_none() || rest_stop_hit(vx, vy) => RestRequest::Stop,
            RestPage::Selection => match art.and_then(|a| rest_button_at(vx, vy, a.base.w)) {
                Some(b) => self.button(s, b, false),
                None => RestRequest::None,
            },
            _ => RestRequest::None,
        }
    }

    /// `actLines`: the channel's words and its 20-cell bar.
    pub fn act_lines(&self, s: &dyn RestState) -> Vec<String> {
        let title = match &self.page {
            RestPage::Channel { title } => title.clone(),
            _ => "Resting...".into(),
        };
        let n = (s.channel_fraction().clamp(0.0, 1.0) * 20.0).round() as usize;
        vec![
            title,
            format!("[{}{}]", "#".repeat(n), ".".repeat(20 - n)),
            String::new(),
            "3 - loiter instead".into(),
            "Esc - stop".into(),
        ]
    }

    /// `restingLines`: the text chain's running page.
    pub fn resting_lines(&self, s: &dyn RestState) -> Vec<String> {
        let loiter = self.mode == Some(RestMode::Loiter);
        let full = self.mode == Some(RestMode::Full);
        let mut lines = vec![
            if loiter { "Loitering..." } else { "Resting..." }.to_string(),
            format!("{}: {}", if full { "Hours passed" } else { "Hours remaining" }, s.hours()),
        ];
        if let Some((h, m)) = s.world_clock() {
            lines.push(rest_clock_line(h, m, loiter));
        }
        if let Some(v) = s.vitals() {
            lines.push(rest_vitals_line(&v));
        }
        lines.extend([String::new(), "Esc - stop".into()]);
        lines
    }

    fn draw_native(&self, out: &mut Quads, s: &dyn RestState, art: &RestArt, m: Metrics, font: &Font) {
        if self.page == RestPage::Selection {
            draw_img(out, art.base, m, rest_panel_x(art.base.w), REST_PANEL_Y);
            return;
        }
        let full = self.mode == Some(RestMode::Full);
        let pic = if full { art.hours_past } else { art.hours_remaining };
        let [_, _, cw, ch] = REST_COUNTER_RECT;
        draw_img_crop(out, pic, m, [0.0, 0.0, pic.w, pic.h], [REST_COUNTER_X, REST_PANEL_Y, cw, ch]);
        let [tx, ty, tw, _] = REST_COUNTER_TEXT_RECT;
        let centred = |w| Label { center_in: Some(w), ..Label::default() };
        let y = REST_PANEL_Y + ty + REST_COUNTER_LABEL_Y;
        shadow_text(out, font, &s.hours().to_string(), m, REST_COUNTER_X + tx, y, centred(tw));
        if let Some(v) = s.vitals() {
            shadow_text(out, font, &rest_vitals_line(&v), m, 0.0, REST_PANEL_Y + ch + 8.0, centred(NATIVE_W));
        }
        if let Some((h, mi)) = s.world_clock() {
            let line = rest_clock_line(h, mi, self.mode == Some(RestMode::Loiter));
            shadow_text(out, font, &line, m, 0.0, REST_PANEL_Y + ch + 18.0, centred(NATIVE_W));
        }
    }

    /// The parchment box's rows, buttons and sizing rows for the pages that are message boxes.
    fn box_rows(&self, s: &dyn RestState) -> Option<BoxPlan> {
        let plain = |t: String| BoxRow { text: t, center: false, highlight: false };
        let lines = |l: &[String]| -> Vec<BoxRow> {
            if l.is_empty() {
                vec![BoxRow::centred("")]
            } else {
                l.iter().cloned().map(BoxRow::centred).collect()
            }
        };
        Some(match &self.page {
            RestPage::Confirm(_) => {
                (vec![BoxRow::centred(s.illegal_warning())], vec![MbButton::Yes, MbButton::No], None)
            }
            RestPage::Hours => {
                let p = self.prompt(s);
                let sizing = vec![plain(format!("{p}{}_", "M".repeat(PROMPT_MAX_CHARS)))];
                (vec![plain(format!("{p}{}_", self.value))], vec![], Some(sizing))
            }
            RestPage::HoursRefused(l) => (lines(l), vec![], None),
            RestPage::Refused { lines: l, loiter_offer } => {
                let mut rows = lines(l);
                if *loiter_offer {
                    rows.extend([BoxRow::centred(""), BoxRow::centred(LOITER_OFFER_LINE)]);
                }
                (rows, vec![], None)
            }
            RestPage::Ended(l) => (lines(l), vec![], None),
            _ => return None,
        })
    }

    fn prompt(&self, s: &dyn RestState) -> String {
        if self.mode == Some(RestMode::Loiter) {
            s.loiter_prompt()
        } else {
            s.rest_prompt()
        }
    }

    /// The text chain's lines for the page.
    pub fn text_lines(&self, s: &dyn RestState) -> Vec<String> {
        let owned = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        match &self.page {
            RestPage::Selection => owned(&[
                "How would you like to rest?",
                "",
                "1. Rest for a while",
                "2. Rest until healed",
                "3. Loiter",
                "",
                "Esc - never mind",
            ]),
            RestPage::Confirm(_) => vec![s.illegal_warning(), String::new(), "Y - yes".into(), "N - no".into()],
            RestPage::Hours => vec![format!("{}{}_", self.prompt(s), self.value)],
            RestPage::HoursRefused(l) => l.clone(),
            RestPage::Channel { .. } => self.act_lines(s),
            RestPage::CampWait(who) => vec![format!("Resting with {who}..."), String::new(), "Esc - stop".into()],
            RestPage::Resting => self.resting_lines(s),
            RestPage::Refused { lines, loiter_offer } => {
                let mut l = if lines.is_empty() { vec![String::new()] } else { lines.clone() };
                if *loiter_offer {
                    l.extend([String::new(), LOITER_OFFER_LINE.into()]);
                }
                l
            }
            RestPage::Ended(l) => {
                if l.is_empty() {
                    vec![String::new()]
                } else {
                    l.clone()
                }
            }
        }
    }

    /// `draw`: the native pages on their art, the boxes on SPOP.RCI, everything else (or everything, without art) as
    /// the text chain. `enhanced` draws the veil instead of DFU's black.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn RestState,
        art: Option<&RestArt>,
        boxes: Option<&MsgBoxArt>,
        font: &Font,
        width: f64,
        height: f64,
        enhanced: bool,
    ) {
        let m = native_metrics(width, height);
        if let Some(a) = art.filter(|_| matches!(self.page, RestPage::Selection | RestPage::Resting)) {
            draw_backdrop(out, width, height, if enhanced { REST_VEIL } else { BLACK });
            self.draw_native(out, s, a, m, font);
            self.box_layout = None;
            return;
        }
        if let (Some(b), Some((rows, buttons, sizing))) = (boxes, self.box_rows(s)) {
            let mut l = layout_message_box(font, sizing.unwrap_or_else(|| rows.clone()), &buttons);
            l.rows = rows;
            draw_message_box(out, b, m, font, &l, None, DEFAULT_HIGHLIGHT_COLOR);
            self.box_layout = Some(l);
            return;
        }
        self.box_layout = None;
        let lines = self.text_lines(s);
        let sc = m.s;
        let w = lines.iter().map(|l| measure_text(&font.fnt, l)).fold(0.0, f64::max) * sc + 24.0 * sc;
        let line_h = 12.0 * sc;
        let h = lines.len() as f64 * line_h + 20.0 * sc;
        let (x, y) = ((width - w) / 2.0, (height - h) / 2.0);
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color: PANEL });
        let mut ty = y + 12.0 * sc;
        for l in &lines {
            draw_text(out, font, l, x + 12.0 * sc, ty, sc, if l.starts_with("Esc") { DIM } else { TEXT });
            ty += line_h;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct S {
        warn: bool,
    }
    impl RestState for S {
        fn hours(&self) -> i64 {
            7
        }
        fn vitals(&self) -> Option<RestVitals> {
            Some(RestVitals { health: 40.7, max_health: 80.0, fatigue: 12.0, magicka: f64::NAN })
        }
        fn world_clock(&self) -> Option<(u32, u32)> {
            Some((9, 5))
        }
        fn warn_illegal(&self) -> bool {
            self.warn
        }
        fn channel_fraction(&self) -> f64 {
            0.5
        }
    }

    #[test]
    fn rects_hit_like_the_js() {
        assert_eq!(REST_COUNTER_X, 107.5);
        // REST00I0 is 154 wide: the panel's x is 83
        assert_eq!(rest_button_at(83.0 + 4.0, 63.0, 154.0), Some(RestButton::While));
        assert_eq!(rest_button_at(83.0 + 52.9, 63.0, 154.0), None);
        assert_eq!(rest_button_at(83.0 + 102.0, 50.0 + 36.9, 154.0), Some(RestButton::Loiter));
        assert!(rest_stop_hit(107.5 + 33.0, 76.0));
        assert!(!rest_stop_hit(107.5 + 73.0, 76.0));
    }

    #[test]
    fn the_flow_asks_and_types() {
        let s = S { warn: true };
        let mut w = RestWindow::new(Some("KeyR".into()));
        assert_eq!(w.key_down(&s, "Digit1"), RestRequest::None);
        assert_eq!(w.page, RestPage::Confirm(RestButton::While));
        assert_eq!(w.key_down(&s, "KeyY"), RestRequest::RestWhile { warned: true });
        w.ask_hours(RestMode::Timed);
        for c in ["Digit1", "Digit2", "Backspace", "Digit5"] {
            w.key_down(&s, c);
        }
        assert_eq!(w.value, "015");
        assert_eq!(w.key_down(&s, "Enter"), RestRequest::Start { mode: RestMode::Timed, hours: 15 });
        w.start(RestMode::Timed);
        assert_eq!(w.key_up("KeyR"), RestRequest::None); // a release with no press of its own
        w.key_down(&s, "KeyR");
        assert_eq!(w.key_up("KeyR"), RestRequest::Stop);
        assert_eq!(w.end(Some(vec!["You wake up.".into()])), RestRequest::None);
        assert_eq!(w.key_down(&s, "Space"), RestRequest::Finished);
        assert_eq!(w.end(None), RestRequest::Finished);
    }

    #[test]
    fn lines_are_the_js_words() {
        let s = S { warn: false };
        let mut w = RestWindow::new(None);
        w.start(RestMode::Full);
        assert_eq!(
            w.resting_lines(&s),
            [
                "Resting...",
                "Hours passed: 7",
                "World time 09:05 - you rest on your own clock",
                "Health 40/80  Fatigue 12  Magicka 0",
                "",
                "Esc - stop"
            ]
        );
        w.channel("Resting by the fire...".into(), false);
        assert_eq!(w.act_lines(&s)[1], format!("[{}{}]", "#".repeat(10), ".".repeat(10)));
        assert_eq!(w.key_down(&s, "Digit3"), RestRequest::LoiterInstead);
        assert_eq!(w.page, RestPage::Hours);
        assert_eq!(w.key_down(&s, "Escape"), RestRequest::Close); // an act's prompt backs out to closed
    }
}
