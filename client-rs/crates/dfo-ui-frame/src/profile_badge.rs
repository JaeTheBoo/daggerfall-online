//! The profile badge in the front door's corner (`src/ui/profileBadge.js`): the character's face (or a silhouette)
//! in a frame with a gem lit when signed in, the account's name, and the character's line. A click opens the profile
//! ([`BadgeOut::Open`]).

use dfo_ui::{Quad, Quads, TexId, FULL_UV};
use dfo_ui_enhanced::tones::c;
use dfo_ui_enhanced::webfont::WebFace;

/// A save's or the live character's reading.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CharacterRow {
    pub name: String,
    pub level: Option<i64>,
    pub race: String,
    /// Character creation not finished (a save with no race yet is none).
    pub unfinished: bool,
}

/// `portraitSave(saves)`: the first finished save with a race.
pub fn portrait_save(saves: &[CharacterRow]) -> Option<&CharacterRow> {
    saves.iter().find(|s| !s.unfinished && !s.race.is_empty())
}

/// `characterLine(save)`: `Name · level 12`, or no character yet.
pub fn character_line(save: Option<&CharacterRow>) -> String {
    let Some(s) = save else { return "No character yet".into() };
    let name = if s.name.is_empty() { "Unnamed".to_string() } else { s.name.clone() };
    match s.level {
        Some(l) => format!("{name} \u{b7} level {l}"),
        None => name,
    }
}

/// The badge's spoken label.
pub fn aria_label(session: Option<&str>, save: Option<&CharacterRow>) -> String {
    match session {
        Some(n) => match save {
            Some(_) => format!("Profile: {n}, playing {}", character_line(save)),
            None => format!("Profile: {n}"),
        },
        None => "Sign in or create an account".into(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeOut {
    Open,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProfileBadge {
    rect: [f64; 4],
}

impl ProfileBadge {
    /// The badge with its top-left at `at`; `name` 15px, `sub` 12px; `face` the portrait's texture.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        name_face: &WebFace,
        sub_face: &WebFace,
        at: (f64, f64),
        session: Option<&str>,
        save: Option<&CharacterRow>,
        face: Option<TexId>,
    ) {
        let fill = |out: &mut Quads, r: [f64; 4], col: [f64; 4]| {
            out.push(Quad { tex: None, x: r[0], y: r[1], w: r[2], h: r[3], uv: FULL_UV, color: col })
        };
        let side = 48.0;
        let (x, y) = at;
        let name = session.unwrap_or("Sign in");
        let line = character_line(save);
        let w = side + 12.0 + name_face.width(name).max(sub_face.width(&line)) + 12.0;
        self.rect = [x, y, w, side + 8.0];
        fill(out, self.rect, c("rgba(12,14,18,0.84)"));
        let frame = [x + 4.0, y + 4.0, side, side];
        fill(out, frame, c("#7a7260"));
        fill(out, [frame[0] + 2.0, frame[1] + 2.0, side - 4.0, side - 4.0], c("#0e1013"));
        match face {
            Some(t) => out.push(Quad {
                tex: Some(t),
                x: frame[0] + 2.0,
                y: frame[1] + 2.0,
                w: side - 4.0,
                h: side - 4.0,
                uv: FULL_UV,
                color: [1.0; 4],
            }),
            None => {
                // the silhouette: a head over shoulders
                let dim = c("#3a352a");
                fill(out, [frame[0] + 17.0, frame[1] + 9.0, 14.0, 14.0], dim);
                fill(out, [frame[0] + 9.0, frame[1] + 27.0, 30.0, 17.0], dim);
            }
        }
        let gem = if session.is_some() { c("#f3cf86") } else { c("#5a5446") };
        fill(out, [frame[0] + side - 10.0, frame[1] + side - 10.0, 8.0, 8.0], gem);
        let tx = x + side + 16.0;
        name_face.draw(out, name, tx, y + 8.0, c("#e9e4d9"));
        sub_face.draw(out, &line, tx, y + 10.0 + name_face.line_h, c("#9a9486"));
    }

    pub fn click(&self, x: f64, y: f64) -> Option<BadgeOut> {
        let [rx, ry, rw, rh] = self.rect;
        (x >= rx && y >= ry && x < rx + rw && y < ry + rh).then_some(BadgeOut::Open)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_and_labels() {
        let s = CharacterRow { name: "Mira".into(), level: Some(12), race: "Breton".into(), unfinished: false };
        assert_eq!(character_line(Some(&s)), "Mira \u{b7} level 12");
        assert_eq!(character_line(None), "No character yet");
        let half = CharacterRow { race: String::new(), ..s.clone() };
        assert_eq!(portrait_save(&[half, s.clone()]), Some(&s));
        assert_eq!(aria_label(Some("ash"), Some(&s)), "Profile: ash, playing Mira \u{b7} level 12");
        assert_eq!(aria_label(None, None), "Sign in or create an account");
    }
}
