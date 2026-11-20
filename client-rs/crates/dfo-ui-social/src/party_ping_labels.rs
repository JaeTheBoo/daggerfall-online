//! Port of src/render/partyPingLabels.js: what a party ping's label says and in which inks - its author over the
//! pin, the pin in the author's colour, and under it the mark's name (an elite's pulsing blue) and its distance. The
//! JS lays these out as DOM nodes over the canvas; here [`label_lines`] answers the lines for the HUD to draw.
//! `pingDistanceText` is party_ping's [`ping_distance_text`](crate::party_ping::ping_distance_text).

use crate::party_ping::PingLabel;
use dfo_js::jsmath::sin;

/// The label's plain ink (#d8cfae).
pub const LABEL_INK: [u8; 3] = [0xd8, 0xcf, 0xae];
/// The pin's side, pixels.
pub const PIN_PX: f64 = 16.0;
/// The author's and the name's size, and the distance's, pixels.
pub const LINE_PX: f64 = 12.0;
pub const DIST_PX: f64 = 11.0;

/// `eliteInk(now)`: an elite mark's name, a blue that pulses with the clock (`now` ms).
pub fn elite_ink(now: f64) -> [u8; 3] {
    let k = 0.775 + 0.225 * sin((now / 1000.0) * 3.2);
    let c = |v: f64| dfo_js::round((v * 2.0 * k).min(1.0) * 255.0) as u8;
    [c(0.35), c(0.75), c(1.0)]
}

/// Where a line stands about the pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Over the pin, 2 px above it.
    Above,
    /// Under the pin, 2 px below it, in order.
    Below,
}

/// One line of a label: its text, ink, size and place; `glow` an elite's name's own ink about it.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelLine {
    pub text: String,
    pub ink: [u8; 3],
    pub px: f64,
    pub place: Place,
    pub glow: bool,
}

/// A label's lines, centred on (`l.x`, `l.y`): the author (none when there is no author), the name (none when
/// unnamed) and the distance. The pin itself is drawn in `l.color`, PIN_PX a side.
pub fn label_lines(l: &PingLabel, now: f64) -> Vec<LabelLine> {
    let mut out = Vec::new();
    if !l.author.is_empty() {
        out.push(LabelLine { text: l.author.clone(), ink: l.color, px: LINE_PX, place: Place::Above, glow: false });
    }
    if !l.name.is_empty() {
        let ink = if l.elite { elite_ink(now) } else { LABEL_INK };
        out.push(LabelLine { text: l.name.clone(), ink, px: LINE_PX, place: Place::Below, glow: l.elite });
    }
    out.push(LabelLine { text: l.dist.clone(), ink: LABEL_INK, px: DIST_PX, place: Place::Below, glow: false });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(author: &str, name: &str, elite: bool) -> PingLabel {
        PingLabel {
            id: 1,
            x: 10.0,
            y: 20.0,
            name: name.into(),
            elite,
            alpha: 1.0,
            author: author.into(),
            color: [1, 2, 3],
            dist: "4 m".into(),
        }
    }

    #[test]
    fn the_elite_ink_pulses_as_the_js_paints_it() {
        // eliteInk(0): k = 0.775, c(v) = round(min(1, 1.55 v) * 255)
        assert_eq!(elite_ink(0.0), [138, 255, 255]);
        // k at its least, 0.55 (sin = -1 at now = 1000 * 1.5 PI / 3.2)
        let low = elite_ink(1000.0 * 1.5 * std::f64::consts::PI / 3.2);
        assert_eq!(low, [98, 210, 255]);
    }

    #[test]
    fn a_label_says_its_author_name_and_distance() {
        let l = label("Ann", "Wolf", true);
        let lines = label_lines(&l, 0.0);
        assert_eq!(lines.len(), 3);
        assert_eq!((lines[0].text.as_str(), lines[0].ink, lines[0].place), ("Ann", [1, 2, 3], Place::Above));
        assert_eq!((lines[1].ink, lines[1].glow), (elite_ink(0.0), true));
        assert_eq!((lines[2].text.as_str(), lines[2].px), ("4 m", DIST_PX));
        let bare = label_lines(&label("", "", false), 0.0);
        assert_eq!(bare.len(), 1);
    }
}
