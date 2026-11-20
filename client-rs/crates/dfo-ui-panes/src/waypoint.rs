//! The waypoint box (src/ui/waypointMenu.js): the right-click box on both maps. On the land it adds a waypoint there
//! (a name, its kind, its flag's colour); on a flag it edits that waypoint (rename, recolour, follow, travel, share
//! again, remove).
//!
//! It is the HUD's kind of thing, not a window: the world runs on under it. Escape closes it, Enter answers it, a press
//! outside lets it go. The waypoints themselves (the store, the next name, the share) are the host's: every change goes
//! out as a [`WaypointRequest`].

use dfo_intent::UiAsk;
use dfo_ui_enhanced::kit::{Ink, Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

/// `WAYPOINT_KINDS`.
pub const KINDS: [&str; 3] = ["personal", "party", "guild"];
/// `WAYPOINT_COLORS`: id, CSS, name.
pub const COLORS: [(&str, &str, &str); 8] = [
    ("red", "#e0473a", "Red"),
    ("orange", "#f08a2c", "Orange"),
    ("gold", "#f2cf4a", "Gold"),
    ("green", "#5cc464", "Green"),
    ("teal", "#3fc1b4", "Teal"),
    ("blue", "#4f8ff0", "Blue"),
    ("purple", "#b072e8", "Purple"),
    ("white", "#f1ece0", "White"),
];
/// `WAYPOINT_NAME_MAX`.
pub const NAME_MAX: usize = 32;
const MENU_W: f64 = 248.0;

fn kind_word(k: &str) -> &'static str {
    match k {
        "party" => "Party",
        "guild" => "Guild",
        _ => "Personal",
    }
}

/// The waypoint being edited, as the host keeps it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Waypoint {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub color: String,
    pub mine: bool,
    pub by: String,
    pub followed: bool,
}

/// What the box opened on.
#[derive(Debug, Clone, PartialEq)]
pub enum Opened {
    /// Add: where on the map, and the name the host offers next (`nextWaypointName`).
    Add {
        mx: f64,
        my: f64,
        offered: String,
    },
    Edit(Waypoint),
}

/// What the box asks of the host.
#[derive(Debug, Clone, PartialEq)]
pub enum WaypointRequest {
    Add { kind: String, mx: f64, my: f64, name: String, color: String },
    Rename { id: String, name: String },
    Recolor { id: String, color: String },
    Follow { id: String, on: bool },
    Travel(String),
    Share(String),
    Remove(String),
    Close,
}

impl WaypointRequest {
    pub fn ask(&self) -> UiAsk {
        use WaypointRequest::*;
        let (verb, args): (&str, Vec<String>) = match self {
            Add { kind, mx, my, name, color } => {
                ("add", vec![kind.clone(), mx.to_string(), my.to_string(), name.clone(), color.clone()])
            }
            Rename { id, name } => ("rename", vec![id.clone(), name.clone()]),
            Recolor { id, color } => ("recolor", vec![id.clone(), color.clone()]),
            Follow { id, on } => ("follow", vec![id.clone(), on.to_string()]),
            Travel(id) => ("travel", vec![id.clone()]),
            Share(id) => ("share", vec![id.clone()]),
            Remove(id) => ("remove", vec![id.clone()]),
            Close => ("close", vec![]),
        };
        UiAsk { screen: "waypoint".into(), verb: verb.into(), args }
    }
}

/// A press in the box.
#[derive(Debug, Clone, PartialEq)]
pub enum WpHit {
    Close,
    Name,
    Kind(usize),
    Color(usize),
    Add,
    Save,
    Follow,
    Travel,
    Share,
    Remove,
}

/// The box: where it stands, what it opened on, and what is chosen.
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointMenu {
    pub at: (f64, f64),
    pub opened: Opened,
    pub name: String,
    pub kind: usize,
    pub color: usize,
    /// Which kinds the player may share with (party, guild); personal always.
    pub can_kind: [bool; 3],
    /// The map can travel there (`onTravel`).
    pub can_travel: bool,
    /// Sharing is live (online); offline a shared kind is saved and shared later.
    pub live: bool,
    pub note: Option<String>,
}

impl WaypointMenu {
    /// `openWaypointMenu` at the pointer (`x`, `y`).
    pub fn open(x: f64, y: f64, opened: Opened, can_kind: [bool; 3], can_travel: bool, live: bool) -> Self {
        let (name, color) = match &opened {
            Opened::Add { offered, .. } => (offered.clone(), 0),
            Opened::Edit(w) => (w.name.clone(), COLORS.iter().position(|c| c.0 == w.color).unwrap_or(0)),
        };
        WaypointMenu { at: (x, y), opened, name, kind: 0, color, can_kind, can_travel, live, note: None }
    }

    fn adding(&self) -> bool {
        matches!(self.opened, Opened::Add { .. })
    }

    /// A kind's hover words (`title`).
    pub fn kind_tip(&self, i: usize) -> String {
        let k = KINDS[i];
        if i == 0 {
            "Only you see it".into()
        } else if !self.can_kind[i] {
            format!("You are not in a {k}")
        } else if !self.live {
            "Saved here. You are offline, so share it later".into()
        } else {
            format!("Your {k} sees it")
        }
    }

    /// The host's word (a share sent or not, a rename kept).
    pub fn say(&mut self, text: impl Into<String>) {
        let t = text.into();
        self.note = (!t.is_empty()).then_some(t);
    }

    /// Typing in the name: a character, Backspace. Bounded at [`NAME_MAX`].
    pub fn type_char(&mut self, ch: char) {
        if !ch.is_control() && self.name.chars().count() < NAME_MAX {
            self.name.push(ch);
        }
    }

    pub fn backspace(&mut self) {
        self.name.pop();
    }

    fn add(&self) -> Option<WaypointRequest> {
        let Opened::Add { mx, my, .. } = self.opened else { return None };
        Some(WaypointRequest::Add {
            kind: KINDS[self.kind].into(),
            mx,
            my,
            name: self.name.clone(),
            color: COLORS[self.color].0.into(),
        })
    }

    fn id(&self) -> String {
        match &self.opened {
            Opened::Edit(w) => w.id.clone(),
            Opened::Add { .. } => String::new(),
        }
    }

    /// A key: Escape closes, Enter adds (or, editing, renames).
    pub fn key(&mut self, code: &str) -> Option<WaypointRequest> {
        match code {
            "Escape" => Some(WaypointRequest::Close),
            "Enter" | "NumpadEnter" if self.adding() => self.add(),
            "Enter" | "NumpadEnter" => Some(WaypointRequest::Rename { id: self.id(), name: self.name.clone() }),
            "Backspace" => {
                self.backspace();
                None
            }
            _ => None,
        }
    }

    pub fn press(&mut self, h: &WpHit) -> Option<WaypointRequest> {
        match h {
            WpHit::Close => Some(WaypointRequest::Close),
            WpHit::Name => None,
            WpHit::Kind(i) => {
                if *i == 0 || self.can_kind[*i] {
                    self.kind = *i;
                }
                None
            }
            WpHit::Color(i) => {
                self.color = *i;
                (!self.adding()).then(|| WaypointRequest::Recolor { id: self.id(), color: COLORS[*i].0.into() })
            }
            WpHit::Add => self.add(),
            WpHit::Save => Some(WaypointRequest::Rename { id: self.id(), name: self.name.clone() }),
            WpHit::Follow => {
                let Opened::Edit(w) = &mut self.opened else { return None };
                w.followed = !w.followed;
                Some(WaypointRequest::Follow { id: w.id.clone(), on: w.followed })
            }
            WpHit::Travel => Some(WaypointRequest::Travel(self.id())),
            WpHit::Share => Some(WaypointRequest::Share(self.id())),
            WpHit::Remove => Some(WaypointRequest::Remove(self.id())),
        }
    }

    /// The box's height for its contents (measured on a dry run).
    fn body(&self, v: &View, s: &mut Sheet<WpHit>, x: f64, y: f64, w: f64) -> f64 {
        let ink = |css: &str| Ink { color: c(css), shadow: None, outline: false };
        let (bone, dim, brass) = ("#e9e4d9", "#9a9384", "#f3ef2c");
        let mut y = y;
        // the head: the title cut to fit, the close
        let title = match &self.opened {
            Opened::Add { .. } => "New waypoint".to_string(),
            Opened::Edit(w) => w.name.clone(),
        };
        let xw = v.measure.width(Face::Body, "\u{d7}") + 4.0;
        let t = crate::flow::ellipsis(v, Face::Body, &title, w - xw - 8.0);
        s.text(x, y, t, Face::Body, ink(bone), Align::Left);
        let xr = Rect::new(x + w - xw, y - 2.0, xw, 20.0);
        s.text(xr.x + xw / 2.0, y, "\u{d7}", Face::Body, ink(dim), Align::Centre);
        s.hit(xr, WpHit::Close);
        y += 18.0 + 8.0;
        if let Opened::Edit(wp) = &self.opened {
            let by = if !wp.mine && !wp.by.is_empty() { format!(" \u{b7} by {}", wp.by) } else { String::new() };
            let sub = format!("{} waypoint{by}", kind_word(&wp.kind)).to_uppercase();
            s.text(x, y, sub, Face::Small, ink(dim), Align::Left);
            y += 14.0;
        }
        let label = |s: &mut Sheet<WpHit>, y: &mut f64, text: &str| {
            *y += 1.0;
            s.text(x, *y, text.to_uppercase(), Face::Small, ink(dim), Align::Left);
            *y += 13.0 + 4.0;
        };
        label(s, &mut y, if self.adding() { "Name" } else { "Rename" });
        // the name, and Save beside it when editing
        let save_w = if self.adding() { 0.0 } else { crate::flow::button_w(v, Face::Small, "SAVE", 9.0) + 6.0 };
        let field = Rect::new(x, y, w - save_w, 30.0);
        s.boxed(field, Role::Input, Look::REST);
        s.text(field.x + 9.0, field.y + 8.0, self.name.clone(), Face::Small, ink(bone), Align::Left);
        s.hit(field, WpHit::Name);
        if !self.adding() {
            let r = Rect::new(field.right() + 6.0, y, save_w - 6.0, 30.0);
            s.button(v, r, "SAVE", Role::Primary, Look::REST, WpHit::Save);
        }
        y += 30.0 + 8.0;
        if self.adding() {
            label(s, &mut y, "Kind");
            // flex: 1 1 0 with each at least its words
            let words: Vec<String> = KINDS.iter().map(|k| kind_word(k).to_uppercase()).collect();
            let need: Vec<f64> = words.iter().map(|t| v.measure.width(Face::Small, t) + 18.0).collect();
            let widths = share(w, &need, 0.0, true);
            let mut kx = x;
            for (i, (t, kw)) in words.iter().zip(widths).enumerate() {
                let r = Rect::new(kx, y, kw, 30.0);
                let allowed = i == 0 || self.can_kind[i];
                let look = Look { on: i == self.kind, disabled: !allowed, ..Look::REST };
                let role = Role::Button; // the chosen kind is the kit button lit, not its green Chosen tab
                s.boxed(r, role, look);
                let col = if !allowed {
                    "rgba(154,147,132,0.3)"
                } else if i == self.kind {
                    brass
                } else {
                    dim
                };
                s.label(v, r, t, Face::Small, ink(col));
                if allowed {
                    s.hit(r, WpHit::Kind(i));
                }
                kx += kw;
            }
            y += 30.0 + 8.0;
        }
        label(s, &mut y, "Flag color");
        let sw = (w - 4.0 * 7.0) / 8.0;
        for (i, (_, css, _)) in COLORS.iter().enumerate() {
            let r = Rect::new(x + i as f64 * (sw + 4.0), y, sw, 22.0);
            let on = i == self.color;
            s.fill(r, c(if on { "#c08a3e" } else { "rgba(0,0,0,0.6)" }));
            s.fill(r.inset(if on { 1.0 } else { 0.0 }), c(if on { bone } else { "rgba(0,0,0,0.6)" }));
            s.fill(r.inset(2.0), c(css));
            s.hit(r, WpHit::Color(i));
        }
        y += 22.0 + 10.0;
        // the acts: flex 1 1 auto, wrapping
        let mut acts: Vec<(String, WpHit, bool)> = Vec::new();
        match &self.opened {
            Opened::Add { .. } => {
                acts.push(("ADD".into(), WpHit::Add, true));
                acts.push(("CANCEL".into(), WpHit::Close, false));
            }
            Opened::Edit(wp) => {
                acts.push((if wp.followed { "UNFOLLOW" } else { "FOLLOW" }.into(), WpHit::Follow, false));
                if self.can_travel {
                    acts.push(("TRAVEL HERE".into(), WpHit::Travel, true));
                }
                if wp.mine && wp.kind != "personal" {
                    acts.push(("SHARE AGAIN".into(), WpHit::Share, false));
                }
                acts.push(("REMOVE".into(), WpHit::Remove, false));
            }
        }
        let need: Vec<f64> = acts.iter().map(|(t, _, _)| v.measure.width(Face::Small, t) + 20.0).collect();
        let mut rows: Vec<Vec<usize>> = vec![vec![]];
        let mut used = 0.0;
        for (i, n) in need.iter().enumerate() {
            let last = rows.last_mut().expect("a row");
            if !last.is_empty() && used + 6.0 + n > w {
                rows.push(vec![i]);
                used = *n;
            } else {
                used += if last.is_empty() { *n } else { 6.0 + n };
                last.push(i);
            }
        }
        for row in rows {
            let ns: Vec<f64> = row.iter().map(|i| need[*i]).collect();
            let widths = share(w, &ns, 6.0, false);
            let mut ax = x;
            for (i, aw) in row.iter().zip(widths) {
                let (t, h, main) = &acts[*i];
                let r = Rect::new(ax, y, aw, 30.0);
                s.button(v, r, t, if *main { Role::Primary } else { Role::Button }, Look::REST, h.clone());
                ax += aw + 6.0;
            }
            y += 30.0 + 6.0;
        }
        y -= 6.0;
        if let Some(n) = &self.note {
            y += 8.0;
            for line in v.measure.wrap(Face::Small, n, w) {
                s.text(x, y, line, Face::Small, ink(dim), Align::Left);
                y += 15.0;
            }
        }
        y
    }

    pub fn sheet(&self, v: &View) -> Sheet<WpHit> {
        let w = MENU_W.min(v.w - 16.0);
        // the kit's frame stands 5px out from the box on each side
        let (fw, pad_x, pad_top) = (w + 10.0, 21.0, 19.0);
        let mut dry = Sheet::new();
        let bottom = self.body(v, &mut dry, 0.0, 0.0, fw - 2.0 * pad_x);
        let fh = pad_top + bottom + 12.0 + 9.0;
        let left = (self.at.0 + 6.0).min(v.w - w - 8.0).max(8.0) - 5.0;
        let top = (self.at.1 + 6.0).min(v.h - fh + 10.0 - 8.0).max(8.0) - 5.0;
        let mut s = Sheet::new();
        let r = Rect::new(left.round(), top.round(), fw, fh.round());
        s.boxed(r, Role::Window, Look::REST);
        self.body(v, &mut s, r.x + pad_x, r.y + pad_top, fw - 2.0 * pad_x);
        s
    }
}

/// Flex widths across `w` (gaps `gap`): each its `need`, the rest shared evenly (`basis0`: from a zero basis, each
/// still at least its need).
fn share(w: f64, need: &[f64], gap: f64, basis0: bool) -> Vec<f64> {
    let n = need.len() as f64;
    let room = w - gap * (n - 1.0).max(0.0);
    if basis0 {
        // flex: 1 1 0 with min-width auto: the ones that need more than an even share keep their need
        let mut fixed = vec![false; need.len()];
        loop {
            let left: f64 = room - dfo_js::sum(need.iter().zip(&fixed).filter(|(_, f)| **f).map(|(x, _)| *x));
            let free = fixed.iter().filter(|f| !**f).count() as f64;
            let even = left / free.max(1.0);
            let mut changed = false;
            for (i, x) in need.iter().enumerate() {
                if !fixed[i] && *x > even {
                    fixed[i] = true;
                    changed = true;
                }
            }
            if !changed {
                return need.iter().zip(&fixed).map(|(x, f)| if *f { *x } else { even }).collect();
            }
        }
    }
    let extra = ((room - dfo_js::sum(need.iter().copied())) / n).max(0.0);
    need.iter().map(|x| x + extra).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    #[test]
    fn add_and_edit() {
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let mut m = WaypointMenu::open(
            300.0,
            150.0,
            Opened::Add { mx: 1.0, my: 2.0, offered: "Waypoint 1".into() },
            [true, true, false],
            false,
            true,
        );
        let s = m.sheet(&v);
        assert!(s.hits().iter().any(|(_, h)| *h == WpHit::Kind(1)));
        assert!(!s.hits().iter().any(|(_, h)| *h == WpHit::Kind(2)), "no guild: its kind is shut");
        assert_eq!(m.kind_tip(2), "You are not in a guild");
        m.press(&WpHit::Kind(1));
        m.press(&WpHit::Color(3));
        m.backspace();
        m.type_char('7');
        assert_eq!(
            m.key("Enter"),
            Some(WaypointRequest::Add {
                kind: "party".into(),
                mx: 1.0,
                my: 2.0,
                name: "Waypoint 7".into(),
                color: "green".into()
            })
        );
        let wp = Waypoint {
            id: "a".into(),
            name: "Camp".into(),
            kind: "party".into(),
            color: "teal".into(),
            mine: true,
            ..Waypoint::default()
        };
        let mut e = WaypointMenu::open(10.0, 10.0, Opened::Edit(wp), [true; 3], true, true);
        assert_eq!(e.color, 4);
        let s = e.sheet(&v);
        assert!(s.hits().iter().any(|(_, h)| *h == WpHit::Share), "mine and shared: Share again");
        assert_eq!(e.press(&WpHit::Follow), Some(WaypointRequest::Follow { id: "a".into(), on: true }));
        assert_eq!(e.press(&WpHit::Color(0)), Some(WaypointRequest::Recolor { id: "a".into(), color: "red".into() }));
        assert_eq!(share(216.0, &[83.0, 50.0, 50.0], 0.0, true), vec![83.0, 66.5, 66.5]);
    }
}
