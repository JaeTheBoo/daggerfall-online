//! Where a new character's story begins (`src/ui/startChoice.js`): the classic face of the start page, a row for each
//! start with its story under the chosen one, the homeland marked and the starts past the Bay shut while that land is
//! off. Up, down, a digit or a click picks; the page has no way out but an answer.
//!
//! The starts (`src/systems/starts/starts.js`, dfo-realm's `STARTS`) and which are open come from the host as
//! [`StartOption`]s; the answer goes out as [`StartOut::Answer`] with the start's key. The Enhanced Plus face
//! (src/ui/enhanced/enhancedStartChoice.js) is not here.

use dfo_ui::native::{native_metrics, NATIVE_W};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

/// `startWords(start)`: a start's title, its place and its story.
pub fn start_words(key: &str) -> (&'static str, &'static str, &'static str) {
    match key {
        "Skyrim" => (
            "Skyrim",
            "A haunted hall near Solitude",
            "The Emperor's courier sheltered from a blizzard in an old hall near Solitude, where the dead do not rest. He carried your sealed orders, and he never came out. You go in after him.",
        ),
        "Morrowind" => (
            "Morrowind",
            "A dig near Mournhold",
            "Diggers near Mournhold broke through into old Dwemer halls and fled what they found. The Emperor's courier went down after them with your sealed orders. Neither came back up.",
        ),
        "Imperial" => (
            "The Imperial Province",
            "An old prison near the Imperial City",
            "The Blades test the Emperor's agents before they trust them. Your sealed orders lie at the heart of a disused prison near the Imperial City. Bring them out, and you have passed.",
        ),
        "BlackMarsh" => (
            "Black Marsh",
            "A smugglers' ruin near Helstrom",
            "Smugglers seized the Emperor's courier on the road from Helstrom and carried his satchel into a ruin in the marsh. Your sealed orders are in it.",
        ),
        "Elsweyr" => (
            "Elsweyr",
            "A bandits' hold near Torval",
            "Bandits took a caravan of Dwemer brass bound for Sentinel, and the Emperor's courier who rode with it. Your sealed orders are somewhere in their hold.",
        ),
        "Valenwood" => (
            "Valenwood",
            "A cave under the roots near Falinesti",
            "A wounded Blades courier crawled into a cave near Falinesti to hide from the men hunting her. She carried your sealed orders. Find her.",
        ),
        "Sumurset" => (
            "Sumurset Isle",
            "A sorcerer's hall near Alinor",
            "A scholar of the Mantella was to hand you the Emperor's sealed orders. She was found dead in the hall near Alinor where she kept her notes, and the orders are still inside.",
        ),
        _ => (
            "The Iliac Bay",
            "Privateer's Hold",
            "Your ship to Daggerfall goes down in a storm, and you wake in a pirates' cave on the coast. The Emperor's sealed orders were lost in the wreck. The tide may have carried them in.",
        ),
    }
}

pub const TITLE: &str = "WHERE DOES YOUR STORY BEGIN?";
pub const LEAD: &str = "Choose where this character wakes. Wherever it is, the Emperor's orders send you to Daggerfall, and the main story begins when you get there.";
pub const HOMELAND: &str = "Your homeland";
pub const SHUT: &str = "The land past the Bay is off";
pub fn hint(n: usize) -> String {
    format!("Click one, or up/down and Enter, or press 1 to {n}")
}

pub const START_ROW_TOP: f64 = 46.0;
pub const START_ROW_H: f64 = 11.0;
pub const START_X0: f64 = 16.0;
pub const START_X1: f64 = 304.0;
pub const START_LEAD_LINES: usize = 3;
pub const START_BODY_LINE_H: f64 = 9.0;
pub const START_BODY_W: f64 = 280.0;
pub const START_BODY_LINES: usize = 4;

/// `START_BODY_TOP` for `n` starts.
pub fn start_body_top(n: usize) -> f64 {
    START_ROW_TOP + n as f64 * START_ROW_H + 6.0
}

/// `startRowAt`: the row under native `(vx, vy)`, or `None`.
pub fn start_row_at(vx: f64, vy: f64, n: usize) -> Option<usize> {
    if !(START_X0..=START_X1).contains(&vx) || vy < START_ROW_TOP {
        return None;
    }
    let i = ((vy - START_ROW_TOP) / START_ROW_H).floor() as usize;
    (i < n).then_some(i)
}

/// `wrapToWidth`: words into lines no wider than `width` (a single long word stands alone).
pub fn wrap_to_width(text: &str, width: f64, measure: &dyn Fn(&str) -> f64) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if !line.is_empty() && measure(&next) > width {
            out.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// One start as the host sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct StartOption {
    pub key: String,
    pub homeland: bool,
    /// Shut, with why (the host's word, else [`SHUT`]). The Bay's start is never shut.
    pub lock_note: Option<String>,
}

/// What a press asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOut {
    /// The ButtonClick sound.
    Click,
    Answer(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartChoiceScreen {
    pub options: Vec<StartOption>,
    pub cursor: usize,
    pub done: bool,
    shown: Option<usize>,
}

impl StartChoiceScreen {
    pub fn new(options: Vec<StartOption>) -> Self {
        let mut s = StartChoiceScreen { options, cursor: 0, done: false, shown: None };
        s.cursor = s.options.iter().position(|o| o.homeland && o.lock_note.is_none()).unwrap_or(s.default_index());
        s
    }

    fn locked(&self, i: usize) -> bool {
        self.options.get(i).is_none_or(|o| o.lock_note.is_some())
    }

    pub fn default_index(&self) -> usize {
        self.options.iter().position(|o| o.lock_note.is_none()).unwrap_or(0)
    }

    fn pick(&mut self, i: usize, sound: bool) -> Vec<StartOut> {
        if self.done || self.locked(i) {
            return Vec::new();
        }
        self.cursor = i;
        self.done = true;
        let mut out = Vec::new();
        if sound {
            out.push(StartOut::Click);
        }
        out.push(StartOut::Answer(self.options[i].key.clone()));
        out
    }

    /// `pressIndex`: the row whose story is shown answers; another row is chosen first.
    pub fn press(&mut self, i: usize) -> Vec<StartOut> {
        if self.done {
            return Vec::new();
        }
        if Some(i) == self.shown {
            return self.pick(i, true);
        }
        let was = self.cursor;
        self.hover(i);
        if self.cursor != was {
            vec![StartOut::Click]
        } else {
            Vec::new()
        }
    }

    pub fn hover(&mut self, i: usize) {
        if !self.done && !self.locked(i) {
            self.cursor = i;
        }
    }

    /// `input(action)`: a key code or action name.
    pub fn input(&mut self, action: &str) -> Vec<StartOut> {
        if self.done {
            return Vec::new();
        }
        let digit = action
            .strip_prefix("Digit")
            .or_else(|| action.strip_prefix("Numpad"))
            .or_else(|| action.strip_prefix("char:"))
            .and_then(|d| d.parse::<usize>().ok())
            .filter(|&d| d >= 1 && d <= self.options.len());
        if let Some(d) = digit {
            return self.pick(d - 1, false);
        }
        let n = self.options.len();
        let step = match action {
            "confirm" | "Enter" | "NumpadEnter" | "KeyE" => return self.pick(self.cursor, false),
            "up" | "ArrowUp" => n - 1,
            "down" | "ArrowDown" => 1,
            _ => return Vec::new(),
        };
        let mut next = self.cursor;
        for _ in 0..n {
            next = (next + step) % n;
            if !self.locked(next) {
                break;
            }
        }
        if next != self.cursor {
            self.cursor = next;
            return vec![StartOut::Click];
        }
        Vec::new()
    }

    pub fn click(&mut self, vx: f64, vy: f64) -> Vec<StartOut> {
        match start_row_at(vx, vy, self.options.len()) {
            Some(i) if !self.done => self.press(i),
            _ => Vec::new(),
        }
    }

    /// The classic face on a `width` x `height` window.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, width: f64, height: f64) {
        let m = native_metrics(width, height);
        let s = m.s;
        out.push(Quad { tex: None, x: 0.0, y: 0.0, w: width, h: height, uv: FULL_UV, color: [0.04, 0.03, 0.02, 0.94] });
        let gold = [0.85, 0.72, 0.35, 1.0];
        let white = [0.9, 0.9, 0.85, 1.0];
        let hot = [1.0, 0.95, 0.6, 1.0];
        let dim = [0.5, 0.5, 0.45, 1.0];
        let measure = |t: &str| measure_text(&font.fnt, t);
        let at = |out: &mut Quads, t: &str, x: f64, y: f64, c: [f64; 4]| {
            draw_text(out, font, t, m.ox + x * s, m.oy + y * s, s, c);
        };
        let centre_x = |t: &str| (NATIVE_W - measure(t)) / 2.0;
        at(out, TITLE, centre_x(TITLE), 6.0, gold);
        for (k, line) in wrap_to_width(LEAD, START_BODY_W, &measure).iter().take(START_LEAD_LINES).enumerate() {
            at(out, line, centre_x(line), 17.0 + k as f64 * 9.0, dim);
        }
        for (i, o) in self.options.iter().enumerate() {
            let on = i == self.cursor;
            let tag = match (&o.lock_note, o.homeland) {
                (Some(note), _) => format!(" - {note}"),
                (None, true) => format!(" ({HOMELAND})"),
                _ => String::new(),
            };
            let c = if o.lock_note.is_some() {
                dim
            } else if on {
                hot
            } else {
                white
            };
            let row = format!("{} {}. {}{tag}", if on { '>' } else { ' ' }, i + 1, start_words(&o.key).0);
            at(out, &row, START_X0, START_ROW_TOP + i as f64 * START_ROW_H, c);
        }
        let top = start_body_top(self.options.len());
        let x = (NATIVE_W - START_BODY_W) / 2.0;
        if let Some(o) = self.options.get(self.cursor) {
            let (_, place, body) = start_words(&o.key);
            at(out, place, x, top, gold);
            for (k, line) in wrap_to_width(body, START_BODY_W, &measure).iter().take(START_BODY_LINES).enumerate() {
                at(out, line, x, top + (k + 1) as f64 * START_BODY_LINE_H, white);
            }
        }
        let h = hint(self.options.len());
        at(out, &h, centre_x(&h), 190.0, dim);
        self.shown = Some(self.cursor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Vec<StartOption> {
        ["IliacBay", "Skyrim", "Morrowind"]
            .iter()
            .enumerate()
            .map(|(i, k)| StartOption {
                key: k.to_string(),
                homeland: i == 2,
                lock_note: (i == 1).then(|| SHUT.to_string()),
            })
            .collect()
    }

    #[test]
    fn the_homeland_starts_chosen_and_locked_rows_are_skipped() {
        let mut s = StartChoiceScreen::new(opts());
        assert_eq!(s.cursor, 2);
        assert_eq!(s.input("ArrowUp"), vec![StartOut::Click]);
        assert_eq!(s.cursor, 0, "Skyrim is shut");
        assert!(s.input("Digit2").is_empty());
        assert_eq!(s.input("Enter"), vec![StartOut::Answer("IliacBay".into())]);
        assert!(s.input("Enter").is_empty(), "one answer");
    }

    #[test]
    fn a_click_chooses_then_answers_and_wrap_matches_the_js() {
        let mut s = StartChoiceScreen::new(opts());
        assert_eq!(start_row_at(20.0, 46.0 + 11.0 * 2.0, 3), Some(2));
        assert_eq!(start_row_at(10.0, 60.0, 3), None);
        s.shown = Some(2);
        assert_eq!(s.click(20.0, 47.0), vec![StartOut::Click]);
        assert_eq!(s.cursor, 0);
        s.shown = Some(0);
        assert_eq!(s.click(20.0, 47.0), vec![StartOut::Click, StartOut::Answer("IliacBay".into())]);
        let w = wrap_to_width("aa bb cc", 5.0, &|t| t.len() as f64);
        assert_eq!(w, vec!["aa bb", "cc"]);
    }
}
