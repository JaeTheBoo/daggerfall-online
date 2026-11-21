//! The PvP spell menu (`src/ui/pvpSpellMenu.js`): the panel over the hot bar where a flagged player makes toolkit
//! spells (a spell, its element or attribute, its icon), lists them with their cost and reach, removes them, and picks
//! one to drop on a hot-bar slot (or drags it there). Under the combat lock it says how long until it may change.
//!
//! The toolkit's law (the slots, names, costs, tags, the lock line) is dfo-arena's `pvp::kit` and `pvp::set`. The
//! store, the hot bar's second set, the casting and the drag are the host's (src/systems/quickslots.js,
//! src/ui/enhanced/enhancedHotbar.js): the panel reads the made list and the lock, and asks through [`PvpMenuRequest`].

use dfo_arena::pvp::kit::{
    kit_attribute_name, kit_base_name, kit_def, kit_element_name, kit_slot_name, kit_slot_of, kit_slot_value, KitPick,
    KitSlot, KIT_ATTRIBUTES, KIT_ELEMENTS, KIT_SPELLS,
};
use dfo_arena::pvp::set::{kit_cost_line, kit_tag, pvp_set_lock_line};
use dfo_ui::hud::Art;
use dfo_ui::native::Metrics;
use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_world::canvas::hex;
use dfo_ui_world::gate::Hud;
use dfo_ui_world::kit::{draw_art, in_rect};

/// The spell icons a made spell may wear (0..68).
pub const ICONS: i64 = 69;
pub const TITLE: &str = "PvP spells";
pub const HINT: &str = "Drag a spell onto a slot. Drag a slot off the bar, or right-click it, to clear it.";
pub const BOOK_LINE: &str = "Your PvP hot bar takes only your PvP spells and items.";

/// What the panel reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PvpMenuView {
    /// The made spells, in the store's order.
    pub made: Vec<KitSlot>,
    /// The combat lock's time left (ms); 0 when free.
    pub lock_ms: f64,
    /// The made spell armed for a hot-bar slot.
    pub armed: Option<KitSlot>,
}

/// What the panel asks of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PvpMenuRequest {
    /// Add the spell to the made list; answer with [`PvpSpellMenu::made`].
    Make(KitSlot),
    Remove(usize),
    /// Arm a made spell for the next hot-bar slot pressed (`None` disarms).
    Arm(Option<KitSlot>),
    /// The player pressed a made spell's row and may drag it to the bar.
    BeginDrag(usize),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
enum Hit {
    Close,
    Spell(&'static str),
    Pick(i64),
    Icon(i64),
    Make,
    Row(usize),
    Remove(usize),
}

/// The panel.
#[derive(Debug, Clone, PartialEq)]
pub struct PvpSpellMenu {
    pub open: bool,
    pub draft: KitSlot,
    pub note: String,
    hits: Vec<([f64; 4], Hit)>,
}

impl Default for PvpSpellMenu {
    fn default() -> Self {
        PvpSpellMenu {
            open: false,
            draft: kit_slot_of(&serde_json::json!({ "id": "damage" }), 0),
            note: String::new(),
            hits: Vec::new(),
        }
    }
}

/// A slot's name ("Damage (Frost)").
pub fn slot_name(s: &KitSlot) -> String {
    kit_slot_name(&kit_slot_value(s))
}

impl PvpSpellMenu {
    pub fn open_menu(&mut self) {
        self.open = true;
        self.note.clear();
    }

    /// Closing disarms the pick.
    pub fn close(&mut self) -> Vec<PvpMenuRequest> {
        if !self.open {
            return Vec::new();
        }
        self.open = false;
        vec![PvpMenuRequest::Arm(None), PvpMenuRequest::Close]
    }

    /// The host's answer to [`PvpMenuRequest::Make`]: `false` when the list is full.
    pub fn made(&mut self, ok: bool) {
        self.note = if ok { String::new() } else { "Your list is full. Remove a spell first.".into() };
    }

    /// The hot bar changed under the panel.
    pub fn changed(&mut self) {
        self.note.clear();
    }

    pub fn key(&mut self, code: &str) -> Vec<PvpMenuRequest> {
        if self.open && code == "Escape" {
            self.close()
        } else {
            Vec::new()
        }
    }

    fn set_draft(&mut self, id: &str, pick: Option<i64>, icon: i64) {
        let mut v = serde_json::json!({ "id": id, "icon": icon });
        if let Some(p) = pick {
            v["pick"] = p.into();
        }
        self.draft = kit_slot_of(&v, 0);
    }

    /// A press at window pixels. `down`: the pointer went down (a made row starts a drag); else it is a click.
    pub fn press(&mut self, v: &PvpMenuView, x: f64, y: f64, down: bool) -> Vec<PvpMenuRequest> {
        let Some((_, hit)) = self.hits.iter().rev().find(|(r, _)| in_rect(*r, x, y)).cloned() else {
            return Vec::new();
        };
        let locked = v.lock_ms > 0.0;
        if down {
            return match hit {
                Hit::Row(i) if !locked => vec![PvpMenuRequest::BeginDrag(i)],
                _ => Vec::new(),
            };
        }
        match hit {
            Hit::Close => return self.close(),
            Hit::Spell(id) => {
                let icon = kit_def(id).map_or(0, |d| d.icon);
                self.set_draft(id, None, icon);
            }
            Hit::Pick(p) => {
                let (id, icon) = (self.draft.id.clone(), self.draft.icon);
                self.set_draft(&id, Some(p), icon);
            }
            Hit::Icon(n) => {
                let (id, pick) = (self.draft.id.clone(), self.draft.pick);
                self.set_draft(&id, pick, n);
            }
            Hit::Make => return vec![PvpMenuRequest::Make(self.draft.clone())],
            Hit::Remove(i) => return vec![PvpMenuRequest::Remove(i)],
            Hit::Row(i) if !locked => {
                let Some(s) = v.made.get(i).cloned() else {
                    return Vec::new();
                };
                let picked = v.armed.as_ref() == Some(&s);
                self.note = if picked { String::new() } else { "Now click a slot on your hot bar.".into() };
                return vec![PvpMenuRequest::Arm((!picked).then_some(s))];
            }
            Hit::Row(_) => {}
        }
        Vec::new()
    }

    /// Draws the panel: fixed at the bottom middle, 150 CSS px over the screen's foot. `icon` answers a spell icon's
    /// art (the spellbook's ICON00I0 cut, the host's).
    pub fn draw(
        &mut self,
        out: &mut Quads,
        font: &Font,
        v: &PvpMenuView,
        w: f64,
        h: f64,
        icon: &dyn Fn(i64) -> Option<Art>,
    ) {
        self.hits.clear();
        if !self.open {
            return;
        }
        let hud = Hud::new(w, h);
        let pw = hud.css(440.0).min(w - hud.css(32.0));
        let (pad, edge) = (hud.css(8.0), hud.css(2.0));
        // the JS measures: a button is 12px serif in 2/6 padding with a 2px margin; a text line is 13px serif
        let m = hud.css(2.0);
        let bh = hud.css(21.0);
        let pitch = bh + m * 2.0;
        let tl = hud.css(15.0);
        let mid = |box_h: f64, s: f64| (box_h - hud.line_h(font, s)) / 2.0;
        let icon_sz = hud.css(22.0);
        let row_sz = pitch + hud.css(6.0);
        let inner = pw - pad * 2.0 - edge * 2.0;
        // lay out first (a dry run measures the height), then draw at the panel's place
        let mut items: Vec<(Kind, [f64; 4], Option<Hit>)> = Vec::new();
        let mut y = 0.0;
        let push_text =
            |items: &mut Vec<(Kind, [f64; 4], Option<Hit>)>, t: String, s: f64, c: [f64; 4], x: f64, y: f64| {
                items.push((Kind::Text(t, s, c), [x, y, 0.0, 0.0], None));
            };
        // inline buttons from `x0` on the line at `y`, wrapping to the left edge; `y` ends past the last line
        let buttons =
            |items: &mut Vec<(Kind, [f64; 4], Option<Hit>)>, y: &mut f64, x0: f64, list: Vec<(String, bool, Hit)>| {
                let mut x = x0;
                for (label, chosen, hit) in list {
                    let bw = hud.text_w(font, &label, 0.9) + hud.css(14.0);
                    if x + bw + m * 2.0 > inner && x > 0.0 {
                        x = 0.0;
                        *y += pitch;
                    }
                    items.push((Kind::Button(label, chosen), [x + m, *y + m, bw, bh], Some(hit)));
                    x += bw + m * 2.0;
                }
                *y += pitch;
            };
        push_text(&mut items, TITLE.into(), 1.08, hex(0xe8b62c, 1.0), 0.0, y + mid(pitch, 1.08));
        let cw = hud.text_w(font, "Close", 0.9) + hud.css(14.0);
        items.push((Kind::Button("Close".into(), false), [inner - cw - m, y + m, cw, bh], Some(Hit::Close)));
        y += pitch + hud.css(4.0);
        let locked = v.lock_ms > 0.0;
        if locked {
            y += hud.css(6.0);
            push_text(
                &mut items,
                pvp_set_lock_line(v.lock_ms).english(),
                0.9,
                hex(0xf0b8ae, 1.0),
                0.0,
                y + mid(tl, 0.9),
            );
            y += tl + hud.css(4.0);
        }
        y += m;
        push_text(&mut items, "Make a spell".into(), 1.0, hex(0xe8dcc0, 1.0), 0.0, y + mid(tl, 1.0));
        y += tl + m;
        let spells = KIT_SPELLS
            .iter()
            .map(|d| (kit_base_name(d.id).english(), self.draft.id == d.id, Hit::Spell(d.id)))
            .collect();
        buttons(&mut items, &mut y, 0.0, spells);
        if let Some(kind) = kit_def(&self.draft.id).and_then(|d| d.pick) {
            let (word, picks): (&str, &[i64]) = match kind {
                KitPick::Element => ("Element", &KIT_ELEMENTS),
                KitPick::Attribute => ("Attribute", &KIT_ATTRIBUTES),
            };
            // the label and its picks share one line
            y += m;
            push_text(&mut items, word.into(), 1.0, hex(0xe8dcc0, 1.0), 0.0, y + mid(pitch, 1.0));
            let list = picks
                .iter()
                .map(|&p| {
                    let name = match kind {
                        KitPick::Element => kit_element_name(Some(p)).english(),
                        KitPick::Attribute => kit_attribute_name(Some(p)).english(),
                    };
                    (name, self.draft.pick == Some(p), Hit::Pick(p))
                })
                .collect();
            buttons(&mut items, &mut y, hud.text_w(font, word, 1.0) + hud.css(4.0), list);
        }
        y += m;
        push_text(&mut items, "Icon".into(), 1.0, hex(0xe8dcc0, 1.0), 0.0, y + mid(tl, 1.0));
        y += tl + m;
        // shortcut: the JS scrolls its icon well (56 px high); here the well shows the rows that fit whole and does
        // not scroll, so an icon past them cannot be picked by pointer until the well scrolls.
        let cell = icon_sz + hud.css(2.0);
        let per = ((inner / cell).floor() as i64).max(1);
        let well = hud.css(56.0);
        for n in 0..ICONS {
            let (cx, cy) = ((n % per) as f64 * cell + hud.css(1.0), (n / per) as f64 * cell + hud.css(1.0));
            if cy + icon_sz <= well {
                items.push((Kind::Icon(n, n == self.draft.icon), [cx, y + cy, icon_sz, icon_sz], Some(Hit::Icon(n))));
            }
        }
        y += well;
        buttons(&mut items, &mut y, 0.0, vec![(format!("Make: {}", slot_name(&self.draft)), false, Hit::Make)]);
        y += hud.css(4.0);
        items.push((Kind::Rule, [0.0, y, inner, 1.0], None));
        y += 1.0 + hud.css(4.0);
        push_text(&mut items, "Your spells".into(), 1.0, hex(0xe8dcc0, 1.0), 0.0, y + mid(tl, 1.0));
        y += tl + m;
        for (i, s) in v.made.iter().enumerate() {
            let picked = v.armed.as_ref() == Some(s);
            items.push((Kind::Row(s.clone(), picked), [0.0, y, inner, row_sz], Some(Hit::Row(i))));
            let xw = hud.text_w(font, "x", 0.9) + hud.css(14.0);
            items.push((
                Kind::Button("x".into(), false),
                [inner - hud.css(5.0) - m - xw, y + (row_sz - bh) / 2.0, xw, bh],
                Some(Hit::Remove(i)),
            ));
            y += row_sz;
        }
        if !self.note.is_empty() {
            push_text(&mut items, self.note.clone(), 0.9, hex(0xe9d9b0, 1.0), 0.0, y + hud.css(4.0));
            y += tl + hud.css(4.0);
        }
        let (ph, (px, py)) = panel_rect(&hud, y, w, h, pw);
        hud.rect(out, px, py, pw, ph, [0x1c as f64 / 255.0, 0x18 as f64 / 255.0, 0x12 as f64 / 255.0, 0.93]);
        hud.frame(out, [px, py, pw, ph], edge, hex(0x8a7246, 1.0));
        let (ox, oy) = (px + edge + pad, py + edge + pad);
        let bottom = py + ph - edge;
        let mx = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
        for (kind, r, hit) in items {
            let r = [r[0] + ox, r[1] + oy, r[2], r[3]];
            if r[1] + r[3] > bottom {
                continue; // past the panel's 55% height: the JS scrolls it
            }
            match kind {
                Kind::Text(t, s, c) => {
                    hud.text(out, font, &hud.fit(font, &t, s, inner), r[0], r[1], s, c);
                }
                Kind::Button(label, chosen) => {
                    hud.rect(out, r[0], r[1], r[2], r[3], if chosen { hex(0x6b5a2e, 1.0) } else { hex(0x2a241c, 1.0) });
                    hud.frame(out, r, 1.0, hex(0x8a7246, 1.0));
                    hud.text_c(
                        out,
                        font,
                        &label,
                        r[0] + r[2] / 2.0,
                        r[1] + (r[3] - hud.line_h(font, 0.9)) / 2.0,
                        0.9,
                        hex(0xe8dcc0, 1.0),
                    );
                }
                Kind::Icon(n, on) => {
                    if let Some(a) = icon(n) {
                        draw_art(out, a, mx, r);
                    }
                    if on {
                        hud.frame(out, r, 2.0, hex(0xe8b62c, 1.0));
                    }
                }
                Kind::Rule => hud.rect(out, r[0], r[1], r[2], 1.0, hex(0x5a4a2e, 1.0)),
                Kind::Row(s, picked) => {
                    if picked {
                        hud.rect(out, r[0], r[1], r[2], r[3], hex(0x4a3e22, 1.0));
                        hud.frame(out, r, 1.0, hex(0xe8b62c, 1.0));
                    }
                    let isz = hud.css(24.0).min(r[3]);
                    let ix = r[0] + hud.css(5.0);
                    if let Some(a) = icon(s.icon) {
                        draw_art(out, a, mx, [ix, r[1] + (r[3] - isz) / 2.0, isz, isz]);
                    }
                    let ty = r[1] + mid(r[3], 1.0);
                    hud.text(out, font, &slot_name(&s), ix + isz + hud.css(6.0), ty, 1.0, hex(0xe8dcc0, 1.0));
                    // the cost and the tag stand right, before the remove press
                    let (cost, tag) = (kit_cost_line(&s.id).english(), kit_tag(&s.id).english());
                    let xw = hud.text_w(font, "x", 0.9) + hud.css(14.0);
                    let ty = r[1] + mid(r[3], 0.85);
                    let tag_x = r[0] + r[2] - hud.css(11.0) - m * 2.0 - xw - hud.text_w(font, &tag, 0.85);
                    hud.text(out, font, &tag, tag_x, ty, 0.85, hex(0x8fb4e8, 1.0));
                    let cost_x = tag_x - hud.css(6.0) - hud.text_w(font, &cost, 0.85);
                    hud.text(out, font, &cost, cost_x, ty, 0.85, hex(0xcbbf9e, 1.0));
                }
            }
            if let Some(hit) = hit {
                self.hits.push((r, hit));
            }
        }
    }
}

/// The panel's height and place: its content plus padding and border, at most 55% of the screen (the JS scrolls the
/// rest), standing 150 CSS px over the screen's foot, centred.
fn panel_rect(hud: &Hud, content: f64, w: f64, h: f64, pw: f64) -> (f64, (f64, f64)) {
    let ph = (content + hud.css(8.0) * 2.0 + hud.css(2.0) * 2.0).min(h * 0.55);
    (ph, ((w - pw) / 2.0, (h - hud.css(150.0) - ph).max(4.0)))
}

/// The hot bar's ten drop slots while the panel is open (src/ui/enhanced/enhancedHotbar.js `.hb.dropping`), as the shot measures them:
/// 52 CSS px boxes 3 apart, centred, their tops 129 CSS px over the screen's foot.
pub fn drop_bar_slots(w: f64, h: f64) -> [[f64; 4]; 10] {
    let hud = Hud::new(w, h);
    let (cell, pitch) = (hud.css(52.0), hud.css(55.0));
    let x0 = ((w - (pitch * 10.0 - hud.css(3.0))) / 2.0).round();
    std::array::from_fn(|i| [x0 + pitch * i as f64, h - hud.css(129.0), cell, cell])
}

/// Draws the hot bar's drop mode under the open panel: the ten slots with their keys, the set's icons, and the hint.
/// The host's hot bar owns the drop and the drag; a host that draws its own bar skips this.
pub fn draw_drop_bar(
    out: &mut Quads,
    font: &Font,
    w: f64,
    h: f64,
    set: &[Option<KitSlot>],
    icon: &dyn Fn(i64) -> Option<Art>,
) {
    let hud = Hud::new(w, h);
    let mx = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
    let slots = drop_bar_slots(w, h);
    let (one, face) = (hud.css(1.0), hud.css(6.0));
    for (i, r) in slots.iter().enumerate() {
        hud.rect(out, r[0], r[1], r[2], r[3], hex(0x050608, 1.0));
        let full = set.get(i).and_then(|s| s.as_ref());
        // the 2 px frame inset 1: lit on its top and left, dim on its foot and right
        let (lit, dim) = if full.is_some() {
            (hex(0x6d665a, 1.0), hex(0x4a453d, 1.0))
        } else {
            (hex(0x2a2928, 1.0), hex(0x191816, 1.0))
        };
        let (x, y, s) = (r[0] + one, r[1] + one, r[2] - one * 2.0);
        let t = hud.css(2.0);
        hud.rect(out, x, y, s, t, lit);
        hud.rect(out, x, y, t, s, lit);
        hud.rect(out, x, y + s - t, s, t, dim);
        hud.rect(out, x + s - t, y, t, s, dim);
        hud.rect(out, r[0] + face, r[1] + face, r[2] - face * 2.0, r[3] - face * 2.0, hex(0x090b10, 1.0));
        if let Some(a) = full.and_then(|s| icon(s.icon)) {
            draw_art(out, a, mx, [r[0] + face, r[1] + face, r[2] - face * 2.0, r[3] - face * 2.0]);
        }
        let key = ((i + 1) % 10).to_string();
        hud.text(out, font, &key, r[0] + hud.css(4.0), r[1] + hud.css(2.0), 0.66, hex(0xa89f88, 1.0));
    }
    // the classic font runs wider than the JS pixel face: 0.66 keeps the hint's JS width
    let foot = slots[0][1] + slots[0][3] + hud.css(7.0);
    hud.text_c(out, font, HINT, w / 2.0, foot, 0.66, hex(0xa89f88, 1.0));
}

enum Kind {
    Text(String, f64, [f64; 4]),
    Button(String, bool),
    Icon(i64, bool),
    Rule,
    Row(KitSlot, bool),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press_hit(m: &mut PvpSpellMenu, v: &PvpMenuView, want: &Hit) -> Vec<PvpMenuRequest> {
        let (r, _) = m.hits.iter().find(|(_, h)| h == want).cloned().expect("drawn");
        m.press(v, r[0] + 1.0, r[1] + 1.0, false)
    }

    #[test]
    fn a_draft_is_made_and_a_made_row_arms() {
        let mut m = PvpSpellMenu::default();
        m.open_menu();
        let made = vec![kit_slot_of(&serde_json::json!({ "id": "heal" }), 0)];
        let v = PvpMenuView { made: made.clone(), ..PvpMenuView::default() };
        m.draw(&mut Vec::new(), &crate::test_font(), &v, 1280.0, 1000.0, &|_| None);
        press_hit(&mut m, &v, &Hit::Spell("fortify"));
        m.draw(&mut Vec::new(), &crate::test_font(), &v, 1280.0, 1000.0, &|_| None);
        press_hit(&mut m, &v, &Hit::Pick(3));
        assert_eq!(slot_name(&m.draft), "Fortify Agility");
        m.draw(&mut Vec::new(), &crate::test_font(), &v, 1280.0, 1000.0, &|_| None);
        assert_eq!(press_hit(&mut m, &v, &Hit::Make), vec![PvpMenuRequest::Make(m.draft.clone())]);
        assert_eq!(press_hit(&mut m, &v, &Hit::Row(0)), vec![PvpMenuRequest::Arm(Some(made[0].clone()))]);
        assert_eq!(m.note, "Now click a slot on your hot bar.");
        assert_eq!(m.key("Escape"), vec![PvpMenuRequest::Arm(None), PvpMenuRequest::Close]);
    }

    #[test]
    fn the_panel_and_the_bar_keep_the_js_measures() {
        let hud = Hud::new(960.0, 600.0);
        // a long list fills the 55vh cap; the panel's foot stands 150 px over the screen's
        let (ph, (px, py)) = panel_rect(&hud, 900.0, 960.0, 600.0, 440.0);
        assert_eq!((px, py, ph), (260.0, 120.0, 330.0));
        let (ph, (_, py)) = panel_rect(&hud, 100.0, 960.0, 600.0, 440.0);
        assert_eq!((py + ph, ph), (450.0, 120.0));
        let bar = drop_bar_slots(960.0, 600.0);
        assert_eq!(bar[0], [207.0, 471.0, 52.0, 52.0]);
        assert_eq!(bar[9][0] + bar[9][2], 754.0);
    }

    #[test]
    fn the_lock_holds_the_rows() {
        let mut m = PvpSpellMenu::default();
        m.open_menu();
        let v = PvpMenuView {
            made: vec![kit_slot_of(&serde_json::json!({ "id": "heal" }), 0)],
            lock_ms: 4200.0,
            ..PvpMenuView::default()
        };
        m.draw(&mut Vec::new(), &crate::test_font(), &v, 1280.0, 1000.0, &|_| None);
        assert!(press_hit(&mut m, &v, &Hit::Row(0)).is_empty());
        let (r, _) = m.hits.iter().find(|(_, h)| *h == Hit::Row(0)).cloned().unwrap();
        assert!(m.press(&v, r[0] + 1.0, r[1] + 1.0, true).is_empty(), "no drag under the lock");
    }
}
