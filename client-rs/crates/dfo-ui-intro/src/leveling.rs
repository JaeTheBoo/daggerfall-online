//! The leveling question, ported from `src/ui/levelingChoice.js`: the last screen of making a character, drawn in
//! the classic text idiom (a dim and FONT rows over the 320x200 native space; Daggerfall never asked this, so no
//! native art). One table places the options for the draw and the hit test alike.
//!
//! The question answers once, as [`LevelingRequest::Answer`]. Whether the answer is legal (online characters level
//! one way) is the rules' call: [`leveling_options`] only shows a shut option as shut.

use dfo_ui::native::{draw_backdrop, native_metrics, Metrics, NATIVE_W};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

/// `LEVELING_CLASSIC`.
pub const LEVELING_CLASSIC: &str = "classic";
/// `LEVELING_VIRTUE`.
pub const LEVELING_VIRTUE: &str = "virtue";
/// `ONLINE_LEVELING_SYSTEM`: the one system a new online character may pick.
pub const ONLINE_LEVELING_SYSTEM: &str = LEVELING_CLASSIC;
/// `LEVELING_OFFLINE_ONLY_NOTE`.
pub const LEVELING_OFFLINE_ONLY_NOTE: &str = "Offline characters only";

/// `LEVELUP_SKILL_SUM_PER_LEVEL`, `LEVELUP_BONUS_POOL_MIN` / `_MAX`, `ONLINE_BONUS_POOL`, `LEVELUP_TOTAL`: the
/// numbers the option text quotes.
pub const SKILL_SUM_PER_LEVEL: u32 = 15;
pub const BONUS_POOL_MIN: u32 = 4;
pub const BONUS_POOL_MAX: u32 = 6;
pub const ONLINE_BONUS_POOL: u32 = 5;
pub const LEVELUP_TOTAL: u32 = 100;

pub const CHOICE_TOP: f64 = 44.0;
pub const CHOICE_PITCH: f64 = 70.0;
pub const CHOICE_TITLE_H: f64 = 12.0;
pub const CHOICE_LINE_H: f64 = 10.0;
pub const CHOICE_X0: f64 = 16.0;
pub const CHOICE_X1: f64 = 304.0;
/// `CHOICE_STACK_GAP`.
pub const CHOICE_STACK_GAP: f64 = 3.0;

/// One answer on the screen.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelingOption {
    pub id: String,
    pub title: String,
    pub locked: bool,
    pub lock_note: Option<String>,
    pub lines: Vec<String>,
}

/// The settings the option words quote (`levelingSettings()`'s `attributePoints` and `maxUpdatableAttribute`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelingSettings {
    pub attribute_points: u32,
    pub max_updatable_attribute: u32,
}

/// `levelingOptions(settings, { online })`: the two answers, Daggerfall's first; online every system but
/// [`ONLINE_LEVELING_SYSTEM`] is shown shut.
pub fn leveling_options(s: LevelingSettings, online: bool) -> Vec<LevelingOption> {
    let gate = |id: &str| {
        if online && id != ONLINE_LEVELING_SYSTEM {
            (true, Some(LEVELING_OFFLINE_ONLY_NOTE.to_string()))
        } else {
            (false, None)
        }
    };
    let purse = s.attribute_points;
    let virtues = if purse == 1 { "1 virtue".to_string() } else { format!("{purse} virtues") };
    let (cl, cn) = gate(LEVELING_CLASSIC);
    let (vl, vn) = gate(LEVELING_VIRTUE);
    vec![
        LevelingOption {
            id: LEVELING_CLASSIC.into(),
            title: "Classic".into(),
            locked: cl,
            lock_note: cn,
            lines: vec![
                "Level with your skills, the classic way.".into(),
                "Primary, major and minor skills make a sum;".into(),
                format!("every {SKILL_SUM_PER_LEVEL} points of it is a level."),
                if online {
                    format!("Each level gives {ONLINE_BONUS_POOL} attribute points.")
                } else {
                    format!("Each level rolls {BONUS_POOL_MIN} to {BONUS_POOL_MAX} attribute points.")
                },
            ],
        },
        LevelingOption {
            id: LEVELING_VIRTUE.into(),
            title: "Oblivion Remastered".into(),
            locked: vl,
            lock_note: vn,
            lines: vec![
                "Level with a bar, as in Oblivion Remastered.".into(),
                "Every skill you raise fills it, your best".into(),
                format!("skills fastest. At {LEVELUP_TOTAL} you level; the rest"),
                if purse > 0 {
                    format!("rolls over. Each level gives you {virtues},")
                } else {
                    "rolls over. Attribute points are set to 0,".into()
                },
                if purse > 0 {
                    format!("to spend on up to {} attributes.", s.max_updatable_attribute)
                } else {
                    "so leveling raises only your health.".into()
                },
            ],
        },
    ]
}

/// `choiceHeight`: the title and its lines.
pub fn choice_height(o: &LevelingOption) -> f64 {
    CHOICE_TITLE_H + o.lines.len() as f64 * CHOICE_LINE_H
}

/// `choiceTop`.
pub fn choice_top(i: usize) -> f64 {
    CHOICE_TOP + i as f64 * CHOICE_PITCH
}

/// `stackedTops`: each block under the last by its height and the gap; one past the last is the footer's.
pub fn stacked_tops(options: &[LevelingOption]) -> Vec<f64> {
    let mut tops = vec![CHOICE_TOP];
    for (i, o) in options.iter().enumerate() {
        tops.push(tops[i] + choice_height(o) + CHOICE_STACK_GAP);
    }
    tops
}

/// `choiceAtNative`: the option under a native point.
pub fn choice_at_native(vx: f64, vy: f64, options: &[LevelingOption], tops: Option<&[f64]>) -> Option<usize> {
    if !(CHOICE_X0..=CHOICE_X1).contains(&vx) {
        return None;
    }
    options.iter().enumerate().position(|(i, o)| {
        let top = tops.map_or(choice_top(i), |t| t[i]);
        vy >= top && vy < top + choice_height(o)
    })
}

/// `choiceKeysWord`: '1 or 2', '1, 2 or 3'.
pub fn choice_keys_word(n: usize) -> String {
    if n <= 1 {
        return "1".into();
    }
    let head: Vec<String> = (1..n).map(|i| i.to_string()).collect();
    format!("{} or {n}", head.join(", "))
}

/// `LEVELING_SCREEN_TEXT`: the title and two lines over the options.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenText {
    pub title: String,
    pub lines: [String; 2],
}

impl Default for ScreenText {
    fn default() -> ScreenText {
        ScreenText {
            title: "HOW WILL YOU GROW?".into(),
            lines: ["Choose how this character will level.".into(), "It cannot be changed later.".into()],
        }
    }
}

/// What a press asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum LevelingRequest {
    /// The click sound (a pointer pick, or a key move).
    Click,
    /// The one answer, by option id.
    Answer(String),
}

/// `LevelingChoiceScreen`'s canvas face: the cursor, the one answer, keys, click and draw. The Plus face is
/// dfo-ui-enhanced's `talk::leveling_choice`.
#[derive(Debug, Clone)]
pub struct LevelingChoice {
    pub options: Vec<LevelingOption>,
    /// Stacked block tops (a third answer), else the fixed pitch.
    pub tops: Option<Vec<f64>>,
    pub text: ScreenText,
    pub cursor: usize,
    fired: bool,
}

/// The colours the JS draws in.
const GOLD: [f64; 4] = [0.85, 0.72, 0.35, 1.0];
const WHITE: [f64; 4] = [0.9, 0.9, 0.85, 1.0];
const HOT: [f64; 4] = [1.0, 0.95, 0.6, 1.0];
const DIM: [f64; 4] = [0.5, 0.5, 0.45, 1.0];
const SHADE: [f64; 4] = [0.04, 0.03, 0.02, 0.94];

impl LevelingChoice {
    pub fn new(options: Vec<LevelingOption>, stacked: bool, text: Option<ScreenText>) -> LevelingChoice {
        let tops = stacked.then(|| stacked_tops(&options));
        let mut s = LevelingChoice { options, tops, text: text.unwrap_or_default(), cursor: 0, fired: false };
        s.cursor = s.default_index();
        s
    }

    /// The first open option: where the cursor starts.
    pub fn default_index(&self) -> usize {
        self.options.iter().position(|o| !o.locked).unwrap_or(0)
    }

    pub fn done(&self) -> bool {
        self.fired
    }

    fn top_of(&self, i: usize) -> f64 {
        self.tops.as_ref().map_or(choice_top(i), |t| t[i])
    }

    /// `pickIndex`: refused for a shut option and after the answer.
    pub fn pick_index(&mut self, i: usize, sound: bool, out: &mut Vec<LevelingRequest>) -> bool {
        if self.fired {
            return false;
        }
        let Some(o) = self.options.get(i).filter(|o| !o.locked) else { return false };
        self.cursor = i;
        if sound {
            out.push(LevelingRequest::Click);
        }
        self.fired = true;
        out.push(LevelingRequest::Answer(o.id.clone()));
        true
    }

    /// `input(action)`: the host's action names and raw key codes alike.
    pub fn input(&mut self, action: &str) -> Vec<LevelingRequest> {
        let mut out = Vec::new();
        if self.fired {
            return out;
        }
        match action {
            "up" | "ArrowUp" | "down" | "ArrowDown" => {
                let n = self.options.len();
                let step = if matches!(action, "up" | "ArrowUp") { n - 1 } else { 1 };
                let mut next = self.cursor;
                for _ in 0..n {
                    next = (next + step) % n;
                    if !self.options[next].locked {
                        break;
                    }
                }
                if next != self.cursor {
                    self.cursor = next;
                    out.push(LevelingRequest::Click);
                }
            }
            "char:1" | "Digit1" | "Numpad1" => {
                self.pick_index(0, false, &mut out);
            }
            "char:2" | "Digit2" | "Numpad2" => {
                self.pick_index(1, false, &mut out);
            }
            "char:3" | "Digit3" | "Numpad3" => {
                self.pick_index(2, false, &mut out);
            }
            "confirm" | "Enter" | "NumpadEnter" | "KeyE" => {
                let c = self.cursor;
                self.pick_index(c, false, &mut out);
            }
            _ => {}
        }
        out
    }

    /// `click(vx, vy)` in native units: picks and answers.
    pub fn click(&mut self, vx: f64, vy: f64) -> Vec<LevelingRequest> {
        let mut out = Vec::new();
        if let Some(i) = choice_at_native(vx, vy, &self.options, self.tops.as_deref()) {
            self.pick_index(i, true, &mut out);
        }
        out
    }

    /// `hover(vx, vy)`: the highlight follows the pointer onto an open option.
    pub fn hover(&mut self, vx: f64, vy: f64) {
        if self.fired {
            return;
        }
        if let Some(i) = choice_at_native(vx, vy, &self.options, self.tops.as_deref()) {
            if !self.options[i].locked {
                self.cursor = i;
            }
        }
    }

    /// `draw`: the dim, the three head lines, each option and the footer, in a `width` x `height` window.
    pub fn draw(&self, out: &mut Quads, font: &Font, width: f64, height: f64) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SHADE);
        let at = |out: &mut Quads, t: &str, x: f64, y: f64, c| {
            draw_text(out, font, t, m.ox + x * m.s, m.oy + y * m.s, m.s, c);
        };
        let centre = |out: &mut Quads, t: &str, y: f64, c| {
            at(out, t, (NATIVE_W - measure_text(&font.fnt, t)) / 2.0, y, c);
        };
        centre(out, &self.text.title, 12.0, GOLD);
        centre(out, &self.text.lines[0], 24.0, DIM);
        centre(out, &self.text.lines[1], 34.0, DIM);
        for (i, o) in self.options.iter().enumerate() {
            let on = i == self.cursor;
            let mut y = self.top_of(i);
            let note = if o.locked { format!(" - {}", o.lock_note.as_deref().unwrap_or("")) } else { String::new() };
            let head = format!("{} {}. {}{note}", if on { '>' } else { ' ' }, i + 1, o.title);
            at(
                out,
                &head,
                20.0,
                y,
                if o.locked {
                    DIM
                } else if on {
                    HOT
                } else {
                    WHITE
                },
            );
            y += CHOICE_TITLE_H;
            for line in &o.lines {
                at(out, &format!("   {line}"), 20.0, y, if on { WHITE } else { DIM });
                y += CHOICE_LINE_H;
            }
        }
        let foot = self.top_of(self.options.len()) + 2.0;
        let words = format!("click one, or up/down and ENTER, or press {}", choice_keys_word(self.options.len()));
        centre(out, &words, foot, DIM);
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: LevelingSettings = LevelingSettings { attribute_points: 12, max_updatable_attribute: 3 };

    #[test]
    fn options_quote_the_settings() {
        let o = leveling_options(S, false);
        assert_eq!(o[1].lines[3], "rolls over. Each level gives you 12 virtues,");
        assert_eq!(o[0].lines[3], "Each level rolls 4 to 6 attribute points.");
        let one = leveling_options(LevelingSettings { attribute_points: 1, ..S }, false);
        assert!(one[1].lines[3].contains("1 virtue,"));
    }

    #[test]
    fn online_shuts_the_virtue_option_and_the_cursor_skips_it() {
        let mut s = LevelingChoice::new(leveling_options(S, true), false, None);
        assert!(s.options[1].locked);
        assert_eq!(s.cursor, 0);
        assert!(s.input("down").is_empty());
        assert!(s.input("Digit2").is_empty());
        assert_eq!(s.input("Enter"), vec![LevelingRequest::Answer("classic".into())]);
        assert!(s.input("Enter").is_empty(), "answers once");
    }

    #[test]
    fn the_hit_box_covers_every_painted_line() {
        let o = leveling_options(S, false);
        // the virtue block: title + 5 lines = 62 tall from 114
        assert_eq!(choice_at_native(100.0, 114.0 + 61.0, &o, None), Some(1));
        assert_eq!(choice_at_native(100.0, 114.0 + 62.0, &o, None), None);
        assert_eq!(choice_at_native(10.0, 50.0, &o, None), None);
        assert_eq!(stacked_tops(&o), vec![44.0, 44.0 + 52.0 + 3.0, 99.0 + 62.0 + 3.0]);
    }

    #[test]
    fn keys_word() {
        assert_eq!(choice_keys_word(2), "1 or 2");
        assert_eq!(choice_keys_word(3), "1, 2 or 3");
    }
}
