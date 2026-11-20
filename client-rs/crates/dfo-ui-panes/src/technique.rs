//! The technique's block on an item's card (src/ui/techniqueCard.js): the glyph, the name and the roll, what a press
//! does, the key and how it is pressed, the fatigue and the recovery; in the Info box's full dress also the power line
//! and how to press it. Asleep (a duel, a bout between players) it is drawn grey with the note that says why.
//!
//! The view is the rules' (`techniqueCardView`), handed in; `key_word` is the bound key's word (src/ui/
//! src/ui/techniqueKeyWord.js: the Controls page's word for the Weapon technique action, a pad's glyph name under a pad),
//! which the host reads from its bindings.

use dfo_ui_enhanced::kit::{Ink, Rect};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

/// `techniqueCardView`'s answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TechniqueView {
    pub id: String,
    pub name: String,
    /// The rolled percent, and the band it was rolled in.
    pub value: i64,
    pub band: Option<(i64, i64)>,
    pub base: f64,
    pub mult: f64,
    pub what: String,
    pub aims: bool,
    pub fatigue: i64,
    pub cooldown: f64,
}

pub const TECH_UNBOUND: &str = "no key bound";
pub const TECH_DUEL_NOTE: &str = "Doesn't work in a duel or against players.";

fn pct(x: f64) -> String {
    format!("{}%", (x * 100.0).round())
}

/// Saturate(0.35) for an asleep block: a colour pulled most of the way to its grey.
fn tone(css: &str, asleep: bool) -> Ink {
    let mut k = c(css);
    if asleep {
        let g = 0.2126 * k[0] + 0.7152 * k[1] + 0.0722 * k[2];
        for ch in k.iter_mut().take(3) {
            *ch = g + (*ch - g) * 0.35;
        }
    }
    Ink { color: k, shadow: Some(c("#050608")), outline: false }
}

/// The block at (`x`, `y`), `w` wide; its bottom. `full` the Info box's dress.
#[allow(clippy::too_many_arguments)]
pub fn technique_block<R: Clone>(
    s: &mut Sheet<R>,
    v: &View,
    x: f64,
    y: f64,
    w: f64,
    t: &TechniqueView,
    full: bool,
    key_word: &str,
    asleep: bool,
) -> f64 {
    let ink = |css: &str| tone(css, asleep);
    let at = s.items.len();
    let (px, pt) = if full { (10.0 + 2.0, 8.0 + 2.0) } else { (8.0 + 2.0, 5.0 + 2.0) };
    let (ix, iw) = (x + px, w - 2.0 * px);
    let mut cy = y + pt;
    let glyph = if full { 20.0 } else { 16.0 };
    let mut roll = format!("+{}%", t.value);
    if let Some((a, b)) = t.band {
        roll.push_str(&format!(" [{a}-{b}]"));
    }
    let name = t.name.to_uppercase();
    // the glyph: a lit diamond (the JS's SVG mark is not drawn)
    let g = Rect::new(ix + glyph * 0.2, cy + glyph * 0.2, glyph * 0.6, glyph * 0.6);
    s.fill(g, ink("#59c7ff").color);
    s.fill(g.inset(glyph * 0.15), ink("#c4ecff").color);
    let tx = ix + glyph + if full { 8.0 } else { 7.0 };
    if full {
        s.text(tx, cy, "TECHNIQUE", Face::Small, ink("#9fd3f0"), Align::Left);
        s.text(ix + iw, cy, roll, Face::Small, ink("#c4ecff"), Align::Right);
        cy += 13.0;
        s.text(tx, cy, name, Face::Body, ink("#59c7ff"), Align::Left);
        cy += v.measure.line_h(Face::Body);
    } else {
        let rw = v.measure.width(Face::Small, &roll);
        let nw = v.measure.width(Face::Body, &name);
        s.text(tx, cy, name, Face::Body, ink("#59c7ff"), Align::Left);
        if tx + nw + 7.0 + rw <= ix + iw {
            s.text(tx + nw + 7.0, cy + 2.0, roll, Face::Small, ink("#c4ecff"), Align::Left);
            cy += v.measure.line_h(Face::Body).max(glyph);
        } else {
            cy += v.measure.line_h(Face::Body) + 1.0;
            s.text(tx, cy, roll, Face::Small, ink("#c4ecff"), Align::Left);
            cy += 14.0;
        }
    }
    cy += if full { 5.0 } else { 3.0 };
    for line in v.measure.wrap(Face::Small, &t.what, iw) {
        s.text(ix, cy, line, Face::Small, ink("#e6f6ff"), Align::Left);
        cy += 17.5;
    }
    cy += 6.0;
    // the foot: the keycap, how, and at the right the fatigue and the recovery
    let key = if key_word.is_empty() { TECH_UNBOUND } else { key_word };
    let kw = v.measure.width(Face::Small, key) + 10.0;
    let cap = Rect::new(ix, cy, kw, 16.0);
    if key_word.is_empty() {
        s.fill(cap, c("#3c5566"));
        s.fill(cap.inset(1.0), c("rgba(0,0,0,0.5)"));
        s.text(cap.x + 5.0, cap.y + 1.0, key, Face::Small, ink("#9fc4da"), Align::Left);
    } else {
        s.fill(cap, c("#050608"));
        s.fill(cap.inset(1.0), ink("#c4ecff").color);
        s.fill(cap.inset(2.0), ink("#59c7ff").color);
        let dark = Ink { color: c("#050608"), shadow: None, outline: false };
        s.text(cap.x + 5.0, cap.y + 1.0, key, Face::Small, dark, Align::Left);
    }
    let how = if t.aims { "hold to aim" } else { "press" };
    s.text(cap.right() + 8.0, cy + 1.0, how, Face::Small, ink("#9fc4da"), Align::Left);
    let every = format!("{}s", t.cooldown);
    let ew = v.measure.width(Face::Small, &every) + 8.0;
    let er = Rect::new(ix + iw - ew, cy + 1.0, ew, 14.0);
    s.fill(er, ink("#2f8fc8").color);
    s.fill(er.inset(1.0), c("rgba(6,14,22,1)"));
    s.text(er.x + 4.0, er.y, every, Face::Small, ink("#c4ecff"), Align::Left);
    s.text(er.x - 8.0, cy + 1.0, format!("{} fatigue", t.fatigue), Face::Small, ink("#cfe6f3"), Align::Right);
    cy += 16.0;
    if full {
        let band = t.band.map(|(a, b)| format!(" ({a}-{b})")).unwrap_or_default();
        let power =
            format!("+{}% rolled{band} on its {} base hit: {} of a normal hit.", t.value, pct(t.base), pct(t.mult));
        let press = if key_word.is_empty() {
            "Bind Weapon technique in Controls to use it.".to_string()
        } else if t.aims {
            format!("Hold {key_word} to aim and release to strike. Tap it to strike where you're looking.")
        } else {
            format!("Press {key_word} to strike.")
        };
        for p in [power, press] {
            cy += 5.0;
            for line in v.measure.wrap(Face::Small, &p, iw) {
                s.text(ix, cy, line, Face::Small, ink("#cfe6f3"), Align::Left);
                cy += 16.0;
            }
        }
    }
    if asleep {
        cy += 4.0;
        for line in v.measure.wrap(Face::Small, TECH_DUEL_NOTE, iw) {
            s.text(ix, cy, line, Face::Small, ink("#85a3b5"), Align::Left);
            cy += 15.0;
        }
    }
    let bottom = cy + if full { 7.0 } else { 6.0 } + 2.0;
    let r = Rect::new(x, y, w, bottom - y);
    // the frame: lit top and left, dark bottom and right, over the deep blue
    let fills = [
        (r, "#050608"),
        (r.inset(1.0), "#12405e"),
        (Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, 2.0), "#4fb0e6"),
        (Rect::new(r.x + 1.0, r.y + 1.0, 2.0, r.h - 2.0), "#4fb0e6"),
        (r.inset(3.0), "rgba(6,14,22,0.84)"),
    ];
    for (k, (fr, css)) in fills.into_iter().enumerate() {
        s.items.insert(at + k, dfo_ui_enhanced::sheet::Item::Fill { r: fr, color: tone(css, asleep).color });
    }
    bottom
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    #[test]
    fn full_and_asleep() {
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let t = TechniqueView {
            name: "Cleave".into(),
            value: 12,
            band: Some((8, 15)),
            base: 0.5,
            mult: 0.62,
            what: "A wide swing.".into(),
            aims: true,
            fatigue: 20,
            cooldown: 6.0,
            ..TechniqueView::default()
        };
        let mut s: Sheet<()> = Sheet::new();
        let b = technique_block(&mut s, &v, 0.0, 0.0, 320.0, &t, true, "KeyR", true);
        let words = s.words().join(" ");
        assert!(words.contains("+12% rolled (8-15) on its 50% base hit: 62% of a normal hit."));
        assert!(words.contains("Hold KeyR to aim and release to strike. Tap it to strike where you're looking."));
        assert!(words.contains(TECH_DUEL_NOTE));
        let mut s2: Sheet<()> = Sheet::new();
        let b2 = technique_block(&mut s2, &v, 0.0, 0.0, 320.0, &t, false, "", false);
        assert!(s2.words().contains(&TECH_UNBOUND));
        assert!(b2 < b, "the card's dress is the shorter");
    }
}
