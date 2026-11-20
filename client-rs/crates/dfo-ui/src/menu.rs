//! The front door and the pause menu: `src/ui/titleScreen.js` (TITL00I0), `src/ui/startWindow.js` (PICK03I0, DFU's
//! DaggerfallStartWindow) and `src/ui/pauseWindow.js` (OPTN00I0, DaggerfallPauseOptionsWindow, which is also the
//! classic options screen: volumes, detail, the two toggles).
//!
//! Each window draws from the state it is handed and answers a press with an intent; the caller saves the settings,
//! opens the save window and plays the click. Departures: the title's own-logo arm is not ported (the logo is not in
//! the repo, so the JS always draws TITL00I0 too); keys are the JS `e.code` names and Escape is the only close key
//! (no rebinding registry here).

use crate::hud::Art;
use crate::msgbox::{draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt};
use crate::native::{
    draw_backdrop, draw_img, draw_rect, native_metrics, Metrics, BLACK, DEFAULT_SHADOW_COLOR, NATIVE_W,
};
use crate::text::{measure_text, shadow_text, Font, Label};
use crate::Quads;

/// The title screen: any key or click advances to the menu.
pub struct TitleScreen {
    pub art: Option<Art>,
}

impl TitleScreen {
    /// `drawable`: with no art the caller goes straight to the menu.
    pub fn drawable(&self) -> bool {
        self.art.is_some()
    }

    pub fn draw(&self, out: &mut Quads, width: f64, height: f64) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, BLACK);
        if let Some(a) = self.art {
            draw_img(out, a, m, 0.0, 0.0);
        }
        m
    }
}

pub const START_IMG: &str = "PICK03I0.IMG";
pub const TITLE_IMG: &str = "TITL00I0.IMG";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartAction {
    Load,
    NewGame,
    Exit,
}

/// DaggerfallStartWindow's three buttons `[x, y, w, h]`; the labels are painted into PICK03I0.
pub const START_BUTTONS: [(StartAction, [f64; 4]); 3] = [
    (StartAction::Load, [72.0, 45.0, 147.0, 15.0]),
    (StartAction::NewGame, [72.0, 99.0, 147.0, 15.0]),
    (StartAction::Exit, [125.0, 145.0, 41.0, 15.0]),
];

pub(crate) fn in_rect([x, y, w, h]: [f64; 4], vx: f64, vy: f64) -> bool {
    vx >= x && vy >= y && vx < x + w && vy < y + h
}

/// The main menu. A press that misses every button is still consumed by the caller.
pub struct StartWindow {
    pub art: Option<Art>,
}

impl StartWindow {
    /// `hitNative`: the button under a virtual point.
    pub fn click(&self, vx: f64, vy: f64) -> Option<StartAction> {
        START_BUTTONS.iter().find(|(_, r)| in_rect(*r, vx, vy)).map(|(a, _)| *a)
    }

    pub fn draw(&self, out: &mut Quads, width: f64, height: f64) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, BLACK);
        if let Some(a) = self.art {
            draw_img(out, a, m, 0.0, 0.0);
        }
        m
    }
}

pub const PAUSE_IMG: &str = "OPTN00I0.IMG";
/// barMaxLength.
pub const BAR_MAX: f64 = 109.1;
/// optionsPanel.Position's y; x is centred.
pub const PAUSE_PANEL_Y: f64 = 40.0;
/// The quality levels (Video/QualityLevel's enum, 6 values).
pub const QUALITY_COUNT: i32 = 6;
/// The toggle tick inside its button.
pub const TICK_RECT: [f64; 4] = [64.0, 3.2, 3.7, 3.2];
/// DaggerfallUnityDefaultCheckboxToggleColor.
pub const TOGGLE_COLOR: [f64; 4] = [146.0 / 255.0, 12.0 / 255.0, 4.0 / 255.0, 1.0];
/// The TEXT.RSC record of the quit question.
pub const ARE_YOU_SURE_ID: u32 = 1069;
/// The version label's grey.
pub const VERSION_COLOR: [f64; 4] = [0.75, 0.75, 0.75, 1.0];

/// The pause panel's buttons, panel-relative `[x, y, w, h]`.
pub mod pause_rects {
    use super::BAR_MAX;
    pub const SAVE: [f64; 4] = [4.0, 4.0, 45.0, 16.0];
    pub const LOAD: [f64; 4] = [52.0, 4.0, 46.0, 16.0];
    pub const EXIT: [f64; 4] = [101.0, 4.0, 45.0, 16.0];
    pub const SOUND_BAR: [f64; 4] = [6.15, 23.2, BAR_MAX, 5.5];
    pub const MUSIC_BAR: [f64; 4] = [6.15, 30.85, BAR_MAX, 5.5];
    pub const DETAIL_BAR: [f64; 4] = [6.15, 39.0, BAR_MAX, 5.5];
    pub const FULL_SCREEN: [f64; 4] = [5.0, 47.0, 70.0, 8.0];
    pub const HEAD_BOBBING: [f64; 4] = [76.0, 47.0, 70.0, 8.0];
    pub const CONTROLS: [f64; 4] = [5.0, 60.0, 70.0, 17.0];
    pub const CONTINUE: [f64; 4] = [76.0, 60.0, 70.0, 17.0];
}

/// `barClickValue`: a bar-local x as a volume, the ends snapped, two decimals.
pub fn bar_click_value(x: f64) -> f64 {
    let x = if x / BAR_MAX > 0.99 {
        BAR_MAX
    } else if x / BAR_MAX < 0.01 {
        0.0
    } else {
        x
    };
    crate::msgbox::js_round((x / BAR_MAX) * 100.0) / 100.0
}

/// `detailBarWidth`.
pub fn detail_bar_width(value: f64) -> f64 {
    (BAR_MAX * value) / (QUALITY_COUNT - 1) as f64
}

/// `detailClickValue`.
pub fn detail_click_value(x: f64, w: f64) -> i32 {
    crate::msgbox::js_round(((QUALITY_COUNT - 1) as f64 * x) / w) as i32
}

/// What the pause window shows: the effective settings.
pub trait PauseState {
    fn sound_volume(&self) -> f64;
    fn music_volume(&self) -> f64;
    fn quality_level(&self) -> i32;
    fn large_hud(&self) -> bool;
    fn head_bobbing(&self) -> bool;
    /// "DFO Online <update> (<build>)", drawn top-right.
    fn version(&self) -> String;
}

/// A pause-window press, for the caller to carry out. Every one but `None` plays ButtonClick.
#[derive(Debug, Clone, PartialEq)]
pub enum PauseIntent {
    /// Continue, or the Escape toggle: close and relock the pointer.
    Continue,
    Save,
    Load,
    /// Yes in the quit box.
    ExitToMenu,
    SetSoundVolume(f64),
    SetMusicVolume(f64),
    SetQuality(i32),
    /// The new value of GUI/LargeHUD.
    SetLargeHud(bool),
    SetHeadBobbing(bool),
    Controls,
    /// A button that only changed this window (Exit opened the quit box, No closed it): ButtonClick, nothing else.
    Click,
    /// Consumed with nothing to do (a miss, or a note dismissed).
    None,
}

enum Top {
    Exit(Vec<String>),
    Note(Vec<String>),
}

/// DaggerfallPauseOptionsWindow.
pub struct PauseWindow {
    pub art: Art,
    top: Option<Top>,
    close_deferred: bool,
    boxed: Option<BoxLayout>,
}

impl PauseWindow {
    pub fn new(art: Art) -> PauseWindow {
        PauseWindow { art, top: None, close_deferred: false, boxed: None }
    }

    fn panel_x(&self) -> f64 {
        crate::msgbox::js_round((NATIVE_W - self.art.w) / 2.0)
    }

    /// Stack a note over the panel (the caller's "You cannot save now."); any press clears it.
    pub fn note(&mut self, rows: Vec<String>) {
        self.top = Some(Top::Note(rows));
    }

    /// Exit was pressed: the quit question, its rows from TEXT.RSC 1069 (`ARE_YOU_SURE_ID`) or the fallback.
    fn ask_exit(&mut self, rows: Vec<String>) {
        let rows = if rows.is_empty() { vec!["Are you sure you want to quit?".to_string()] } else { rows };
        self.top = Some(Top::Exit(rows));
    }

    /// A key's down edge (`e.code`). Escape arms the toggle close, which fires on its release.
    pub fn key_down(&mut self, code: &str, repeat: bool) -> PauseIntent {
        match &self.top {
            Some(Top::Exit(_)) => {
                if code == "KeyY" {
                    return PauseIntent::ExitToMenu;
                }
                if code == "KeyN" || code == "Escape" {
                    self.top = None;
                }
            }
            Some(Top::Note(_)) => self.top = None,
            None if code == "Escape" && !repeat => self.close_deferred = true,
            None => {}
        }
        PauseIntent::None
    }

    /// A key's release: Escape's toggle close.
    pub fn key_up(&mut self, code: &str) -> PauseIntent {
        if self.top.is_some() || code != "Escape" || !self.close_deferred {
            return PauseIntent::None;
        }
        self.close_deferred = false;
        PauseIntent::Continue
    }

    /// A press at virtual `(vx, vy)`. `exit_rows` are TEXT.RSC 1069's rows, read only when Exit is pressed.
    pub fn click(
        &mut self,
        s: &dyn PauseState,
        vx: f64,
        vy: f64,
        exit_rows: impl FnOnce() -> Vec<String>,
    ) -> PauseIntent {
        use pause_rects::*;
        if let Some(top) = &self.top {
            if let Top::Exit(_) = top {
                match self.boxed.as_ref().and_then(|b| message_box_hit(b, vx, vy)) {
                    Some(MbButton::Yes) => return PauseIntent::ExitToMenu,
                    Some(MbButton::No) => {
                        self.top = None;
                        return PauseIntent::Click;
                    }
                    _ => {}
                }
            } else {
                self.top = None;
            }
            return PauseIntent::None;
        }
        let (px, py) = (self.panel_x(), PAUSE_PANEL_Y);
        let hit = |r: [f64; 4]| in_rect([r[0] + px, r[1] + py, r[2], r[3]], vx, vy);
        let bx = vx - px;
        if hit(CONTINUE) {
            PauseIntent::Continue
        } else if hit(EXIT) {
            self.ask_exit(exit_rows());
            PauseIntent::Click
        } else if hit(SAVE) {
            PauseIntent::Save
        } else if hit(LOAD) {
            PauseIntent::Load
        } else if hit(SOUND_BAR) {
            PauseIntent::SetSoundVolume(bar_click_value(bx - SOUND_BAR[0]))
        } else if hit(MUSIC_BAR) {
            PauseIntent::SetMusicVolume(bar_click_value(bx - MUSIC_BAR[0]))
        } else if hit(DETAIL_BAR) {
            PauseIntent::SetQuality(detail_click_value(bx - DETAIL_BAR[0], DETAIL_BAR[2]))
        } else if hit(FULL_SCREEN) {
            PauseIntent::SetLargeHud(!s.large_hud())
        } else if hit(HEAD_BOBBING) {
            PauseIntent::SetHeadBobbing(!s.head_bobbing())
        } else if hit(CONTROLS) {
            PauseIntent::Controls
        } else {
            PauseIntent::None
        }
    }

    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn PauseState,
        width: f64,
        height: f64,
        font: &Font,
        boxes: Option<&MsgBoxArt>,
    ) {
        use pause_rects::*;
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, BLACK);
        let (px, py) = (self.panel_x(), PAUSE_PANEL_Y);
        draw_img(out, self.art, m, px, py);
        let mut fill = |r: [f64; 4], w: f64| {
            if w > 0.0 {
                draw_rect(out, m, px + r[0], py + r[1] + 1.0, w, 3.5, TOGGLE_COLOR);
            }
        };
        fill(SOUND_BAR, s.sound_volume().clamp(0.0, 1.0) * BAR_MAX);
        fill(MUSIC_BAR, s.music_volume().clamp(0.0, 1.0) * BAR_MAX);
        fill(DETAIL_BAR, detail_bar_width(s.quality_level().clamp(0, QUALITY_COUNT - 1) as f64));
        let tick = |out: &mut Quads, r: [f64; 4]| {
            draw_rect(
                out,
                m,
                px + r[0] + TICK_RECT[0],
                py + r[1] + TICK_RECT[1],
                TICK_RECT[2],
                TICK_RECT[3],
                TOGGLE_COLOR,
            )
        };
        if !s.large_hud() {
            tick(out, FULL_SCREEN);
        }
        if s.head_bobbing() {
            tick(out, HEAD_BOBBING);
        }
        let ver = s.version();
        let label = Label { color: VERSION_COLOR, shadow: DEFAULT_SHADOW_COLOR, ..Label::default() };
        shadow_text(out, font, &ver, m, NATIVE_W - 2.0 - measure_text(&font.fnt, &ver), 2.0, label);
        self.boxed = None;
        let (rows, buttons): (&[String], &[MbButton]) = match &self.top {
            Some(Top::Exit(r)) => (r, &[MbButton::Yes, MbButton::No]),
            Some(Top::Note(r)) => (r, &[]),
            None => return,
        };
        let b = layout_message_box(font, rows.iter().map(BoxRow::centred).collect(), buttons);
        match boxes {
            Some(art) => draw_message_box(out, art, m, font, &b, None, crate::msgbox::DEFAULT_HIGHLIGHT_COLOR),
            None => {
                for (i, r) in b.rows.iter().enumerate() {
                    shadow_text(out, font, &r.text, m, 20.0, 20.0 + i as f64 * b.row_h, Label::default());
                }
            }
        }
        self.boxed = Some(b);
    }
}
