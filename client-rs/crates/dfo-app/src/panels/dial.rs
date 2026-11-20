//! The quick dial (src/ui/pixelDial.js, Enhanced skins): the QuickDial key raises a rose of four doors over the world, and
//! the door chosen opens its window (src/scenes/world.js `toggleDial`: Skills, Items, Map, Magic). Under the DFO Grimoire dress
//! each door wears Daggerfall's own art (src/ui/dialClassicArt.js), read again when the player's face changes.

use dfo_intent::Player;
use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::{Quads, TexId};
use dfo_ui_hud::dial_classic_art::{face_source_of, read_classic_dial, HeadCurse};
use dfo_ui_hud::pixel_dial::{DialEntry, DialOut, Dir, PixelDial};

use super::{arena2_palette, arena2_read, Feed, Out, PCtx, PEv, Panel, PanelId};
use crate::screens::Screen;

/// src/scenes/world.js `toggleDial`'s four doors: the dial art's name, the label, the arm and the window it opens.
const DOORS: [(&str, &str, Dir, Screen); 4] = [
    ("skills", "Skills", Dir::N, Screen::Sheet),
    ("items", "Items", Dir::E, Screen::Inventory),
    ("map", "Map", Dir::S, Screen::Travel),
    ("magic", "Magic", Dir::W, Screen::Spellbook),
];

pub fn make(id: PanelId, _f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    (id == PanelId::QuickDial).then(|| Box::new(Dial { dial: dial(None), worn: None }) as Box<dyn Panel>)
}

fn dial(art: Option<&[Option<Art>; 4]>) -> PixelDial {
    let entries: Vec<DialEntry> = DOORS
        .iter()
        .enumerate()
        .map(|(i, &(_, label, dir, _))| DialEntry { dir, label: label.into(), art: art.and_then(|a| a[i]) })
        .collect();
    PixelDial::new(&entries)
}

/// The player's face key (src/ui/dialClassicArt.js `faceKey`): the race, the body and the face.
type FaceKey = (String, bool, u8);

struct Dial {
    dial: PixelDial,
    /// The face whose art the doors wear (None: plain labels).
    worn: Option<FaceKey>,
}

impl Dial {
    /// `refreshClassicDial`: the doors' pictures for this face, uploaded; None when ARENA2 is not there.
    fn wear(&mut self, p: &Player, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let key = (p.race.clone(), p.female, p.face);
        if self.worn.as_ref() == Some(&key) {
            return;
        }
        let Some(pal) = arena2_palette() else { return };
        // shortcut: a cursed head (were-beast, vampire) is not on the Player; the face is the race's. Upgrade when
        // the world says the curse.
        let face = face_source_of(&p.race, p.female, p.face as i32, HeadCurse::None);
        let read = |n: &str| arena2_read(n);
        let pics = read_classic_dial(&read, &pal, &face, None);
        let art = DOORS.map(|(name, ..)| {
            pics.get(name).map(|pic| {
                let (w, h) = pic.drawn();
                Art { tex: up(&pic.image), w, h }
            })
        });
        let selected = self.dial.selected;
        self.dial = dial(Some(&art));
        self.dial.selected = selected;
        self.worn = Some(key);
    }
}

/// The DOM key name the dial reads from a key's code and the character it types.
fn key_name(code: &str, ch: Option<char>) -> String {
    match (code, ch) {
        (_, Some(c)) if code.starts_with("Key") || code == "Space" => c.to_string(),
        _ => code.to_string(),
    }
}

impl Panel for Dial {
    fn id(&self) -> PanelId {
        PanelId::QuickDial
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let out = match ev {
            PEv::Key { code, ch, own } => self.dial.key(&key_name(code, ch), own, false, c.ctrl),
            PEv::Move { x, y, .. } => {
                self.dial.hover(x, y);
                None
            }
            PEv::Down { x, y, right: false, .. } => Some(self.dial.click(x, y)),
            _ => None,
        };
        match out {
            Some(DialOut::Open(i)) => Out::Classic(DOORS[i].3),
            Some(DialOut::Close) => Out::Close,
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if c.grimoire {
            self.wear(c.player, up);
        } else if self.worn.take().is_some() {
            self.dial = dial(None);
        }
        self.dial.draw(q, c.font, (c.w, c.h));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dial_opens_the_chosen_door_and_its_own_key_closes_it() {
        let (f, p) = (Feed::default(), Player::default());
        let icons = super::super::enh::Icons::default();
        let c = PCtx::bare(&f, &p, &icons, dfo_ui_enhanced::skin::Dress::new(super::super::Skin::Enhanced, None));
        let mut d = make(PanelId::QuickDial, &f, &p).unwrap();
        d.input(PEv::Key { code: "KeyD", ch: Some('d'), own: false }, &c);
        assert_eq!(d.input(PEv::Key { code: "Enter", ch: None, own: false }, &c), Out::Classic(Screen::Inventory));
        assert_eq!(d.input(PEv::Key { code: "Tab", ch: None, own: true }, &c), Out::Close);
    }
}
