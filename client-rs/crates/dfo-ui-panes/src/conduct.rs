//! The Code of Conduct card (src/ui/conductCard.js): the rules a player agrees to before their first line in the
//! shared chat. I agree hands the agreement to the host (and the line that waited goes on their next Enter); Not now,
//! Escape or the QuickDial key puts it off with the line kept in the field.

use dfo_intent::UiAsk;
use dfo_ui_enhanced::kit::{Ink, Rect};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

/// The card's words (`src/net/safety/conduct.js`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConductWords {
    pub title: String,
    pub rules: Vec<String>,
    pub consequence: String,
    pub agree: String,
    pub later: String,
}

impl Default for ConductWords {
    fn default() -> Self {
        let s = |x: &str| x.to_string();
        ConductWords {
            title: s("Code of Conduct"),
            rules: [
                "Treat everyone with respect. No harassment, bullying or threats, whether in chat, in names, in notes \
                 or anywhere else.",
                "No hate. Never attack anyone for their race, ethnicity, nationality, religion, sex, gender identity, \
                 sexual orientation (asexuality included), disability or age, not even as a joke.",
                "No sexual remarks aimed at other players, and nothing sexual involving minors, ever.",
                "Never share anyone's personal information, or ask for it.",
                "No spam, no scams, and no pretending to be staff.",
                "Trash talk about the game is fine. Attacking people is not.",
            ]
            .map(s)
            .to_vec(),
            consequence: s(
                "Breaking these rules leads to a mute, then longer mutes, then a ban. Moderators read every \
                            report, and an automated reviewer helps them sort what comes in. /block hides a player \
                            from you; /report sends their lines to the moderators.",
            ),
            agree: s("I agree"),
            later: s("Not now"),
        }
    }
}

/// The player's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConductAnswer {
    Agree,
    Later,
}

impl ConductAnswer {
    pub fn ask(self) -> UiAsk {
        let verb = if self == ConductAnswer::Agree { "agree" } else { "later" };
        UiAsk { screen: "conduct".into(), verb: verb.into(), args: vec![] }
    }
}

/// The card: up or down, and whether it is drawn for touch (taller presses).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConductCard {
    pub up: bool,
    pub touch: bool,
}

fn ink(css: &str) -> Ink {
    Ink { color: c(css), shadow: None, outline: false }
}

impl ConductCard {
    pub fn show(&mut self) {
        self.up = true;
    }

    /// An answer closes the card first; a second answer to a closed card is none.
    pub fn answer(&mut self, a: ConductAnswer) -> Option<ConductAnswer> {
        std::mem::replace(&mut self.up, false).then_some(a)
    }

    /// Escape (the windows' 'back') is Not now.
    pub fn key(&mut self, code: &str) -> Option<ConductAnswer> {
        if code == "Escape" {
            self.answer(ConductAnswer::Later)
        } else {
            None
        }
    }

    fn body(&self, v: &View, s: &mut Sheet<ConductAnswer>, x: f64, y: f64, w: f64, words: &ConductWords) -> f64 {
        let mut y = y;
        s.text(x, y, words.title.clone(), Face::Title, ink("#e8c46a"), Align::Left);
        y += v.measure.line_h(Face::Title) + 10.0;
        for r in &words.rules {
            s.text(x + 6.0, y, "\u{2022}", Face::Small, ink("#e9e4d9"), Align::Left);
            for line in v.measure.wrap(Face::Small, r, w - 18.0) {
                s.text(x + 18.0, y, line, Face::Small, ink("#e9e4d9"), Align::Left);
                y += 18.0;
            }
            y += 6.0;
        }
        y += 10.0 - 6.0;
        for line in v.measure.wrap(Face::Small, &words.consequence, w) {
            s.text(x, y, line, Face::Small, ink("#b9a99a"), Align::Left);
            y += 17.0;
        }
        y += 10.0;
        let bh = if self.touch { 44.0 } else { 32.0 };
        let pad = if self.touch { 16.0 } else { 14.0 };
        let bw = |t: &str| v.measure.width(Face::Small, t) + 2.0 * pad + 2.0;
        let (yw, nw) = (bw(&words.agree), bw(&words.later));
        let yes = Rect::new(x + w - yw, y, yw, bh);
        let no = Rect::new(yes.x - 8.0 - nw, y, nw, bh);
        for (r, t, bg, a) in
            [(no, &words.later, "#2b323b", ConductAnswer::Later), (yes, &words.agree, "#6b5a3a", ConductAnswer::Agree)]
        {
            s.fill(r, c("#6b5a3a"));
            s.fill(r.inset(1.0), c(bg));
            s.label(v, r, t, Face::Small, ink("#e9e4d9"));
            s.hit(r, a);
        }
        y + bh
    }

    /// The card, centred: min(460, 100vw - 32) wide, 16 by 18 inside.
    pub fn sheet(&self, v: &View, words: &ConductWords) -> Sheet<ConductAnswer> {
        let mut s = Sheet::new();
        if !self.up {
            return s;
        }
        let w = 460f64.min(v.w - 32.0);
        let inner = w - 36.0 - 2.0;
        let mut dry = Sheet::new();
        let h = self.body(v, &mut dry, 0.0, 0.0, inner, words) + 32.0 + 2.0;
        let h = h.min(v.h - 32.0);
        let r = Rect::new(((v.w - w) / 2.0).round(), ((v.h - h) / 2.0).round(), w, h);
        s.fill(r, c("#6b5a3a"));
        s.fill(r.inset(1.0), c("rgba(16,18,22,0.97)"));
        self.body(v, &mut s, r.x + 19.0, r.y + 17.0, inner, words);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    #[test]
    fn answers_once() {
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let mut card = ConductCard::default();
        assert!(card.sheet(&v, &ConductWords::default()).items.is_empty());
        card.show();
        let s = card.sheet(&v, &ConductWords::default());
        assert!(s.hits().iter().any(|(_, a)| *a == ConductAnswer::Agree));
        assert_eq!(card.key("Escape"), Some(ConductAnswer::Later));
        assert_eq!(card.answer(ConductAnswer::Agree), None, "closed: no second answer");
    }
}
