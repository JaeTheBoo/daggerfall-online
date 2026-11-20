//! The floating damage numbers, ported from `src/ui/hitNumbers.js` and its sheet (`.hitnum` in src/ui/enhanced/enhancedStyle.js): a
//! blow's number rises from above the reticle and fades over 950 ms; a crit is bigger and gold; a word (Stagger,
//! Perfect) rides the number it joins or rises alone. The app feeds [`HitNumbers::blow`] from the formula's report
//! (the JS's `setPlayerAttackHook` seam) and draws the layer each frame.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{rgb, text, text_w};

/// How long a number lives.
pub const RISE_MS: f64 = 950.0;
/// A door's word joins the number my blow raised this long before it.
pub const TAG_JOIN_MS: f64 = 250.0;

/// `HIT_TAGS`.
pub const STAGGER: &str = "Stagger";
pub const HOLDS: &str = "Holds";
pub const OPEN: &str = "Open";
pub const PERFECT: &str = "Perfect";
pub const WEAKNESS: &str = "Weakness";

/// A number's class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumKind {
    Hit,
    Crit,
    Miss,
    Ineffective,
    Absorbed,
    Warded,
    Heal,
    Word,
    Perfect,
}

/// What a resolution report says, for [`number_for`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    pub hit: bool,
    pub ineffective: bool,
    pub damage: f64,
    pub critical: bool,
    pub backstab: bool,
    /// The target's ward text (`Some("")` for the plain word "Warded").
    pub warded: Option<String>,
    /// The target's room says what a blow landed: no number.
    pub lands_by_word: bool,
    pub target: Option<u64>,
}

/// One number's words.
#[derive(Debug, Clone, PartialEq)]
pub struct Num {
    pub kind: NumKind,
    pub text: String,
    pub tag: Option<String>,
}

fn num(kind: NumKind, text: impl Into<String>, tag: Option<&str>) -> Option<Num> {
    Some(Num { kind, text: text.into(), tag: tag.map(str::to_string) })
}

/// `numberFor`: what a resolution report becomes on screen.
pub fn number_for(r: &Report) -> Option<Num> {
    if r.ineffective {
        return num(NumKind::Ineffective, "Ineffective", None);
    }
    if !r.hit {
        return num(NumKind::Miss, "Miss", None);
    }
    if let Some(w) = &r.warded {
        return num(NumKind::Warded, if w.is_empty() { "Warded" } else { w }, None);
    }
    if r.lands_by_word {
        return None;
    }
    let dmg = r.damage.round().max(0.0);
    if dmg == 0.0 {
        return num(NumKind::Absorbed, "0", None);
    }
    let kind = if r.backstab || r.critical { NumKind::Crit } else { NumKind::Hit };
    num(kind, format!("{dmg}"), r.backstab.then_some("Backstab"))
}

/// `healNumberFor`: a heal I took, between two frames the HUD drew (`prev` none for the first frame back from a window).
pub fn heal_number_for(prev: Option<f64>, now: f64) -> Option<Num> {
    let n = (now - prev?).round();
    (n.is_finite() && n > 0.0).then(|| Num { kind: NumKind::Heal, text: format!("+{n}"), tag: None })
}

#[derive(Debug, Clone)]
struct Floating {
    num: Num,
    tags: Vec<String>,
    dx: f64,
    born: f64,
    seq: u64,
}

/// The layer: the numbers in the air and the last hit a word may join.
#[derive(Debug, Clone, Default)]
pub struct HitNumbers {
    live: Vec<Floating>,
    /// `(target, the number's seq, when)`.
    last_hit: Option<(u64, u64, f64)>,
    seq: u64,
}

impl HitNumbers {
    /// `showNumber`: one number at `now`, `scatter01` in 0..1 placing it up to 36 px either side.
    pub fn show(&mut self, n: Num, now: f64, scatter01: f64) -> u64 {
        let dx = ((scatter01 * 2.0 - 1.0) * 36.0).round();
        let tags = n.tag.iter().cloned().collect();
        self.seq += 1;
        self.live.push(Floating { num: n, tags, dx, born: now, seq: self.seq });
        self.seq
    }

    /// The formula's report of my blow (mountHitNumbers' hook).
    pub fn blow(&mut self, r: &Report, now: f64, scatter01: f64) {
        let i = number_for(r).map(|n| self.show(n, now, scatter01));
        self.last_hit = match (i, r.target) {
            (Some(i), Some(t)) if r.hit && !r.ineffective => Some((t, i, now)),
            _ => None,
        };
    }

    fn joined(&self, target: u64, now: f64) -> Option<usize> {
        let (t, seq, at) = self.last_hit?;
        if t != target || now - at > TAG_JOIN_MS {
            return None;
        }
        self.live.iter().position(|f| f.seq == seq)
    }

    /// `tagHit`: `word` on the number my blow on `target` just raised, or alone.
    pub fn tag_hit(&mut self, target: Option<u64>, word: &str, now: f64) {
        if word.is_empty() {
            return;
        }
        match target.and_then(|t| self.joined(t, now)) {
            Some(i) => self.live[i].tags.push(word.into()),
            None => {
                self.show(Num { kind: NumKind::Word, text: word.into(), tag: None }, now, 0.5);
            }
        }
    }

    /// `retellHit`: my last hit's number on `target` told again (a trait resisted it), with `word` on it.
    pub fn retell_hit(&mut self, target: u64, n: f64, word: Option<&str>, now: f64) -> bool {
        let Some(i) = self.joined(target, now) else { return false };
        self.live[i].num.text = format!("{}", n.round().max(0.0));
        self.live[i].tags.extend(word.map(str::to_string));
        true
    }

    /// `showFollowUp`: a follow-up blow's number, the power's name its tag.
    pub fn follow_up(&mut self, damage: f64, word: Option<&str>, lands_by_word: bool, now: f64, scatter01: f64) {
        let n = damage.round().max(0.0);
        if n > 0.0 && !lands_by_word {
            self.show(Num { kind: NumKind::Hit, text: format!("{n}"), tag: word.map(str::to_string) }, now, scatter01);
        }
    }

    /// Draws the numbers in the air at `now` (and drops the spent ones). `scale` is the HUD's scale.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, view: (f64, f64), now: f64, scale: f64) {
        self.live.retain(|f| now - f.born < RISE_MS);
        for f in &self.live {
            let (size, ink, shadow, low) = look(f.num.kind);
            let t = ((now - f.born) / RISE_MS).clamp(0.0, 1.0);
            let crit = f.num.kind == NumKind::Crit;
            let (rise, pop) = keyframe(t, crit);
            let alpha = if t < 0.12 {
                t / 0.12
            } else if t > 0.7 {
                1.0 - (t - 0.7) / 0.3
            } else {
                1.0
            };
            let size = size * scale * pop;
            let words = if matches!(f.num.kind, NumKind::Word | NumKind::Perfect) {
                f.num.text.to_uppercase()
            } else {
                f.num.text.clone()
            };
            let w = text_w(font, &words, size);
            let cx = view.0 / 2.0 + f.dx;
            let y = view.1 * if low { 0.5 } else { 0.42 } + rise;
            let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * alpha];
            text(out, font, &words, cx - w / 2.0 + 2.0, y + 2.0, size, a(shadow));
            text(out, font, &words, cx - w / 2.0, y, size, a(ink));
            let mut ty = y + size - 2.0;
            for tag in &f.tags {
                let tag = tag.to_uppercase();
                let ts = 12.0 * scale;
                let tw = text_w(font, &tag, ts);
                text(out, font, &tag, cx - tw / 2.0, ty, ts, a(rgb(0xf1c04f, 1.0)));
                ty += ts;
            }
        }
    }
}

/// `(rise px, scale)` at `t` in 0..1: `hitnum-rise`, or `hitnum-crit` (overshoots, then climbs higher).
fn keyframe(t: f64, crit: bool) -> (f64, f64) {
    let ease = |u: f64| 1.0 - (1.0 - u).powi(3);
    if crit {
        if t < 0.14 {
            let u = t / 0.14;
            (10.0 - 14.0 * u, 0.6 + 0.58 * u)
        } else if t < 0.3 {
            let u = (t - 0.14) / 0.16;
            (-4.0 - 4.0 * u, 1.18 - 0.18 * u)
        } else {
            (-8.0 - 72.0 * ease((t - 0.3) / 0.7), 1.0)
        }
    } else if t < 0.12 {
        let u = t / 0.12;
        (10.0 - 10.0 * u, 0.9 + 0.1 * u)
    } else {
        (-64.0 * ease((t - 0.12) / 0.88), 1.0)
    }
}

/// `(font px, ink, shadow, a little under the reticle)` for a kind, from the sheet.
fn look(k: NumKind) -> (f64, [f64; 4], [f64; 4], bool) {
    let dark = [0.0, 0.0, 0.0, 0.9];
    let gold_dark = [60.0 / 255.0, 40.0 / 255.0, 0.0, 0.95];
    match k {
        NumKind::Hit => (26.0, rgb(0xe6dcb8, 1.0), dark, false),
        NumKind::Crit => (36.0, rgb(0xf1c04f, 1.0), gold_dark, false),
        NumKind::Miss | NumKind::Ineffective | NumKind::Absorbed => {
            (20.0, [168.0 / 255.0, 159.0 / 255.0, 136.0 / 255.0, 0.85], dark, false)
        }
        NumKind::Warded => (20.0, rgb(0xffdf8e, 1.0), dark, false),
        NumKind::Heal => (26.0, rgb(0x8fe27f, 1.0), [0.0, 40.0 / 255.0, 0.0, 0.9], true),
        NumKind::Word => (16.0, rgb(0xf1c04f, 1.0), dark, false),
        NumKind::Perfect => (24.0, rgb(0xfff6d8, 1.0), gold_dark, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_become_numbers_and_words_join_them() {
        let hit = Report { hit: true, damage: 12.4, target: Some(7), ..Report::default() };
        assert_eq!(number_for(&hit), Some(Num { kind: NumKind::Hit, text: "12".into(), tag: None }));
        assert_eq!(number_for(&Report::default()).unwrap().kind, NumKind::Miss);
        let back = Report { backstab: true, ..hit.clone() };
        assert_eq!(number_for(&back).unwrap().tag.as_deref(), Some("Backstab"));
        assert_eq!(number_for(&Report { lands_by_word: true, ..hit.clone() }), None);
        assert_eq!(heal_number_for(None, 50.0), None);
        assert_eq!(heal_number_for(Some(40.0), 50.0).unwrap().text, "+10");
        let mut l = HitNumbers::default();
        l.blow(&hit, 0.0, 0.5);
        l.tag_hit(Some(7), STAGGER, 100.0);
        assert_eq!(l.live.len(), 1);
        assert_eq!(l.live[0].tags, vec!["Stagger".to_string()]);
        l.tag_hit(Some(7), HOLDS, 400.0);
        assert_eq!(l.live.len(), 2, "too late: the word rises alone");
        assert!(!l.retell_hit(7, 3.0, None, 400.0));
    }
}
