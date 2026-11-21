//! The held map's waypoints (src/ui/heldMap.js `_waypointContext`, `_waypointAt`; src/ui/waypointFlags.js; the box
//! is src/ui/waypointMenu.js, dfo-ui-panes' `WaypointMenu`): a right press on the world sheet opens the box on the
//! flag under it, or the box that adds one there. Every answer goes to the world as the `waypoint` screen's request.
//!
//! The flags shown are the ones this sheet added or edited.
// shortcut: the JS's store (src/systems/map/mapWaypoints.js) keeps personal flags on the device and the shared ones
// come over the relay; neither list is on this client's wire, so the sheet echoes its own requests. Upgrade when the
// feed carries the waypoints. PARTLY.

use dfo_ui::Quads;
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_panes::waypoint::{Opened, Waypoint, WaypointMenu, WaypointRequest, WpHit, COLORS};
use dfo_ui_world::canvas::{hex, Canvas};
use dfo_ui_world::ink::{to_paper, View as InkView};

use crate::panels::PCtx;

/// waypointFlags.js `FLAG_POLE_PX`, `FLAG_CLOTH_PX`, `FLAG_HIT_PX`.
const FLAG_POLE_PX: f64 = 19.0;
const FLAG_CLOTH_PX: f64 = 13.0;
const FLAG_HIT_PX: f64 = 12.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Flag {
    pub wp: Waypoint,
    pub mx: f64,
    pub my: f64,
}

#[derive(Default)]
pub struct HeldWaypoints {
    pub flags: Vec<Flag>,
    pub menu: Option<(WaypointMenu, Sheet<WpHit>)>,
    made: u32,
}

/// waypointFlags.js `flagBox`, plus the name under the foot (`_waypointAt`'s `+ 12`).
fn in_flag_box(x: f64, y: f64, sx: f64, sy: f64) -> bool {
    sx >= x - FLAG_HIT_PX * 0.6 && sx <= x + FLAG_CLOTH_PX + 4.0 && sy >= y - FLAG_POLE_PX - 4.0 && sy <= y + 6.0 + 12.0
}

fn css_rgb(css: &str) -> u32 {
    u32::from_str_radix(css.trim_start_matches('#'), 16).unwrap_or(0xe0473a)
}

impl HeldWaypoints {
    /// mapWaypoints.js `nextWaypointName`.
    pub fn next_name(&self) -> String {
        (1..1000)
            .map(|n| format!("Waypoint {n}"))
            .find(|s| !self.flags.iter().any(|f| &f.wp.name == s))
            .unwrap_or_else(|| "Waypoint".into())
    }

    /// `_waypointAt`: the top flag under paper point `(sx, sy)`.
    pub fn at(&self, view: InkView, sx: f64, sy: f64) -> Option<usize> {
        (0..self.flags.len()).rev().find(|&i| {
            let (x, y) = to_paper(view, self.flags[i].mx, self.flags[i].my);
            in_flag_box(x, y, sx, sy)
        })
    }

    /// `_waypointContext`: the box at window `(wx, wy)` on paper point `paper`, `view` the sheet's.
    pub fn context(&mut self, wx: f64, wy: f64, paper: (f64, f64), view: InkView) {
        // CLIENT-DECIDES: which kinds the box offers; party and guild need the world's word, not on the wire.
        let can_kind = [true, false, false];
        let opened = match self.at(view, paper.0, paper.1) {
            Some(i) => Opened::Edit(self.flags[i].wp.clone()),
            None => {
                let (mx, my) = dfo_ui_world::ink::to_map(view, paper.0, paper.1);
                Opened::Add { mx, my, offered: self.next_name() }
            }
        };
        self.menu = Some((WaypointMenu::open(wx, wy, opened, can_kind, false, true), Sheet::new()));
    }

    /// The box's request echoed on the sheet's flags (the store's own law, mapWaypoints.js `addWaypoint` ..).
    fn echo(&mut self, r: &WaypointRequest) {
        let find = |f: &mut Vec<Flag>, id: &str| f.iter().position(|x| x.wp.id == id);
        match r {
            WaypointRequest::Add { kind, mx, my, name, color } => {
                self.made += 1;
                let wp = Waypoint {
                    id: format!("local{}", self.made),
                    name: name.clone(),
                    kind: kind.clone(),
                    color: color.clone(),
                    mine: true,
                    ..Waypoint::default()
                };
                self.flags.push(Flag { wp, mx: *mx, my: *my });
            }
            WaypointRequest::Rename { id, name } => {
                if let Some(i) = find(&mut self.flags, id) {
                    self.flags[i].wp.name = name.clone();
                }
            }
            WaypointRequest::Recolor { id, color } => {
                if let Some(i) = find(&mut self.flags, id) {
                    self.flags[i].wp.color = color.clone();
                }
            }
            WaypointRequest::Follow { id, on } => {
                for f in &mut self.flags {
                    f.wp.followed = *on && &f.wp.id == id;
                }
            }
            WaypointRequest::Remove(id) => self.flags.retain(|f| &f.wp.id != id),
            _ => {}
        }
    }

    /// A request out of the box: the box closes on all but a recolour and a follow (waypointMenu.js keeps the box up
    /// for those), and the request goes to the world.
    fn answer(&mut self, r: WaypointRequest) -> Option<dfo_intent::UiAsk> {
        self.echo(&r);
        if !matches!(r, WaypointRequest::Recolor { .. } | WaypointRequest::Follow { .. }) {
            self.menu = None;
        }
        (r != WaypointRequest::Close).then(|| r.ask())
    }

    /// A key while the box is up: Escape, Enter, Backspace, and typing into the name.
    pub fn key(&mut self, code: &str, ch: Option<char>) -> Option<dfo_intent::UiAsk> {
        let (m, _) = self.menu.as_mut()?;
        if let Some(r) = m.key(code) {
            return self.answer(r);
        }
        if let Some(ch) = ch.filter(|c| !c.is_control()) {
            m.type_char(ch);
        }
        None
    }

    /// A press while the box is up; a press outside lets it go. `None` when nothing was asked.
    pub fn press(&mut self, x: f64, y: f64) -> Option<dfo_intent::UiAsk> {
        let (m, s) = self.menu.as_mut()?;
        match s.hit_at(x, y) {
            Some(h) => {
                let r = m.press(&h)?;
                self.answer(r)
            }
            None => {
                self.menu = None;
                None
            }
        }
    }

    /// The flags on the sheet (waypointFlags.js `paintWaypointFlag`: the pole, the cloth in its colour, a ring at the
    /// foot of the followed one).
    pub fn paint(&self, canvas: &mut Canvas, view: InkView) {
        for f in &self.flags {
            let (x, y) = to_paper(view, f.mx, f.my);
            let css = COLORS.iter().find(|c| c.0 == f.wp.color).map_or("#e0473a", |c| c.1);
            if f.wp.followed {
                canvas.stroke_circle((x, y), 5.0, 2.0, hex(0x000000, 0.7));
            }
            canvas.stroke(&[(x, y), (x, y - FLAG_POLE_PX)], 2.0, hex(0x2a1d10, 1.0));
            let cloth =
                [(x, y - FLAG_POLE_PX), (x + FLAG_CLOTH_PX, y - FLAG_POLE_PX + 4.5), (x, y - FLAG_POLE_PX + 9.0)];
            canvas.fill_poly(&cloth, hex(css_rgb(css), 1.0));
            canvas.stroke_ring(&cloth, 1.0, hex(0x2a1d10, 0.9));
        }
    }

    /// The box over everything.
    pub fn draw(&mut self, q: &mut Quads, c: &PCtx) {
        let (Some((m, s)), Some(art)) = (self.menu.as_mut(), c.enh) else { return };
        let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
        *s = m.sheet(&v);
        art.paint(q, c.dress, s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_then_edit_a_flag() {
        let mut w = HeldWaypoints::default();
        let view = InkView { ox: 0.0, oy: 0.0, scale: 1.0 };
        w.context(10.0, 10.0, (100.0, 100.0), view);
        let a = w.key("Enter", None).unwrap();
        assert_eq!((a.screen.as_str(), a.verb.as_str()), ("waypoint", "add"));
        assert_eq!(w.flags.len(), 1);
        assert_eq!(w.flags[0].wp.name, "Waypoint 1");
        assert!(w.menu.is_none());
        w.context(10.0, 10.0, (102.0, 95.0), view);
        assert!(matches!(w.menu.as_ref().unwrap().0.opened, Opened::Edit(_)));
        assert_eq!(w.next_name(), "Waypoint 2");
        assert!(w.key("Escape", None).is_none());
        assert!(w.menu.is_none());
    }
}
