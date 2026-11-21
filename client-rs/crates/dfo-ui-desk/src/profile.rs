//! The profile (`src/ui/profileWindow.js`): the card in the middle of the screen for the player the F key found,
//! opened from the F-menu's Inspect row. Their title, name, Renown and guild tag, glyphs and house, their record's
//! plaques, then their attributes and vitals beside what they wear, and Challenge / Propose / Close.
//!
//! Whose word each part is stays the host's: the relay's badges, the peer's own card, the room's look, the account
//! service's record and the duel and house laws' buttons come in as a [`ProfileView`] (the JS's `profileView`
//! composes them from net/ modules). The card words its own lines ([`profile_note`], the record lines,
//! [`gear_groups`]), lays them out and answers presses as [`ProfileRequest`]s.

use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_social::badge::{bitmap_text, draw_title, TitleBadge};
use dfo_ui_world::canvas::hex;
use dfo_ui_world::gate::Hud;
use dfo_ui_world::kit::in_rect;

/// The card's attribute shorts and names, and the vitals, in STAT_KEYS_ORDER.
pub const ATTR_SHORT: [&str; 8] = ["STR", "INT", "WIL", "AGI", "END", "PER", "SPD", "LUC"];
pub const ATTR_LABELS: [&str; 8] =
    ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];
pub const VITAL_LABELS: [&str; 3] = ["Health", "Fatigue", "Magicka"];

/// `GEAR_PARTS`: the worn pieces' parts, in the order a reader looks for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearPart {
    Hand,
    Armour,
    Clothing,
    Jewellery,
}

pub const GEAR_PARTS: [(GearPart, &str); 4] = [
    (GearPart::Hand, "In hand"),
    (GearPart::Armour, "Armour"),
    (GearPart::Clothing, "Clothing"),
    (GearPart::Jewellery, "Jewellery"),
];

/// `gearPartOf`: a hand's piece is in hand whatever it is; else the piece's item group.
pub fn gear_part_of(hand_slot: bool, group: &str) -> GearPart {
    match group {
        _ if hand_slot || group == "Weapons" => GearPart::Hand,
        "Armor" => GearPart::Armour,
        "Jewellery" => GearPart::Jewellery,
        _ => GearPart::Clothing,
    }
}

/// One worn piece in `GEAR_ROWS` order: its slot's word, its long name, its part.
#[derive(Debug, Clone, PartialEq)]
pub struct GearRow {
    pub slot: String,
    pub name: String,
    pub part: GearPart,
}

/// One part's head and its `(slot, names)` rows.
pub type GearGroup = (&'static str, Vec<(String, Vec<String>)>);

/// `gearGroups`: the rows in their parts (an empty part left out), a pair worn in two slots of one word one row
/// under the plural with both names. Answers `(part head, [(slot, names)])`.
pub fn gear_groups(rows: &[GearRow]) -> Vec<GearGroup> {
    // (part head, [(slot word, shown slot, names)])
    #[allow(clippy::type_complexity)]
    let mut parts: Vec<(&'static str, Vec<(String, String, Vec<String>)>)> =
        GEAR_PARTS.iter().map(|(_, head)| (*head, Vec::new())).collect();
    for r in rows {
        let at = GEAR_PARTS.iter().position(|(p, _)| *p == r.part).unwrap_or(2);
        let part = &mut parts[at].1;
        if let Some(last) = part.last_mut().filter(|l| l.0 == r.slot) {
            last.2.push(r.name.clone());
            last.1 = format!("{}s", r.slot);
            continue;
        }
        part.push((r.slot.clone(), r.slot.clone(), vec![r.name.clone()]));
    }
    parts
        .into_iter()
        .filter(|p| !p.1.is_empty())
        .map(|(head, rows)| (head, rows.into_iter().map(|(_, slot, names)| (slot, names)).collect()))
        .collect()
}

/// `PROFILE_STATES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProfileState {
    #[default]
    Asking,
    Answered,
    Silent,
    Unsupported,
}

/// `profileNote`: the line under the head for a state.
pub fn profile_note(state: ProfileState, who: &str) -> Option<String> {
    match state {
        ProfileState::Asking => Some(format!("Asking {who} for their card...")),
        ProfileState::Silent => Some(format!("{who} did not answer. This is what they are wearing.")),
        ProfileState::Unsupported => Some(format!("Their card is not available yet. This is what {who} is wearing.")),
        ProfileState::Answered => None,
    }
}

/// The account service's record counts (each `None` or 0 is not said).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Record {
    pub gates: Option<i64>,
    pub raids: Option<i64>,
    pub serpents: Option<i64>,
    pub dragons: Option<i64>,
    pub hours: Option<i64>,
    pub stars: Option<i64>,
    pub voyages: Option<i64>,
}

/// `profileRecordLines`, in the card's order: gates closed, towns defended, serpents, dragons, Hours, stars, voyages.
pub fn record_lines(r: &Record) -> Vec<String> {
    let said = |n: Option<i64>, w: &str| n.filter(|n| *n > 0).map(|n| format!("{w}: {n}"));
    [
        said(r.gates, "Breaches closed"),
        said(r.raids, "Towns defended"),
        said(r.serpents, "Serpents slain"),
        said(r.dragons, "Dragons slain"),
        said(r.hours, "Hours broken"),
        said(r.stars, "Stars held"),
        said(r.voyages, "Voyages sailed"),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// A button's state as its law says it (`{ label, enabled, why }`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Act {
    pub label: String,
    pub enabled: bool,
    pub why: Option<String>,
}

/// The view the host composes (`profileView`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProfileView {
    pub name: String,
    /// Renown, left of the name.
    pub level: Option<String>,
    /// The guild's tag, right of the name ("<HND>").
    pub guild: Option<String>,
    pub house: Option<String>,
    pub title: Option<TitleBadge>,
    /// The glyphs' marks in the classic face (`glyph_marks`).
    pub glyphs: String,
    /// "Level 12 Breton Mage", or less.
    pub line: String,
    /// Their card's eight attributes and three vitals' maxima, when it came.
    pub attrs: Option<[i64; 8]>,
    pub vitals: [i64; 3],
    pub gear: Vec<GearRow>,
    pub state: ProfileState,
    /// The duelling record's line ("Duels: ..."), the host's duelRecordText.
    pub duels: Option<String>,
    pub record: Record,
    pub duel: Option<Act>,
    pub wed: Option<Act>,
}

/// What the card asks of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileRequest {
    /// Close: the host takes the pointer back.
    Close,
    Duel(String),
    Wed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Btn {
    Duel,
    Wed,
    Close,
}

/// The card: which peer it stands for, and its buttons as last drawn.
#[derive(Debug, Clone, Default)]
pub struct ProfileWindow {
    pub peer: Option<String>,
    pub view: ProfileView,
    buttons: Vec<([f64; 4], Btn)>,
    card: [f64; 4],
}

const INK: [f64; 4] = [0.91, 0.89, 0.85, 1.0];
const DIM: [f64; 4] = [0.60, 0.58, 0.53, 1.0];
const BRASS: [f64; 4] = [0.95, 0.81, 0.53, 1.0];
/// A press on the card's foot: its label, lit, which press, its ground and its edge.
type Press = (String, bool, Btn, [f64; 4], [f64; 4]);

const IRON: [f64; 4] = [43.0 / 255.0, 50.0 / 255.0, 59.0 / 255.0, 1.0];

impl ProfileWindow {
    pub fn is_open(&self) -> bool {
        self.peer.is_some()
    }

    /// `show`: stand the card for one peer.
    pub fn show(&mut self, peer: &str, view: ProfileView) {
        self.peer = Some(peer.into());
        self.view = view;
    }

    /// `update`: redraw the card standing for `peer`; an answer for anyone else draws nothing. `false` when ignored.
    pub fn update(&mut self, peer: &str, view: ProfileView) -> bool {
        if self.peer.as_deref() != Some(peer) {
            return false;
        }
        self.view = view;
        true
    }

    fn hide(&mut self) -> Option<ProfileRequest> {
        self.peer.take().map(|_| ProfileRequest::Close)
    }

    /// Escape closes, unless a surface stands over this one (`above`).
    pub fn key(&mut self, code: &str, above: bool) -> Option<ProfileRequest> {
        if code != "Escape" || above {
            return None;
        }
        self.hide()
    }

    /// A press at window pixels: the card's buttons; a press inside the card is the card's (`Some(None)`), outside
    /// it falls through (`None`).
    pub fn click(&mut self, x: f64, y: f64) -> Option<Option<ProfileRequest>> {
        let peer = self.peer.clone()?;
        if let Some((_, b)) = self.buttons.iter().find(|(r, _)| in_rect(*r, x, y)).copied() {
            return Some(match b {
                Btn::Close => self.hide(),
                Btn::Duel => Some(ProfileRequest::Duel(peer)),
                Btn::Wed => Some(ProfileRequest::Wed(peer)),
            });
        }
        in_rect(self.card, x, y).then_some(None)
    }

    /// Draws the card centred in a `w` x `h` window, to the profile sheet's measures (PROFILE_CSS): 560 wide, the
    /// head centred over a rule, the sheet and the gear side by side at 1 : 1.5, the presses under them.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, w: f64, h: f64) {
        self.buttons.clear();
        if self.peer.is_none() {
            return;
        }
        let hud = Hud::new(w, h);
        let cw = hud.css(560.0).min(w - hud.css(28.0));
        // laid out once to measure, then drawn centred
        let ch = self.lay(&mut Quads::new(), font, hud, [0.0, 0.0, cw]);
        let (cx, cy) = (((w - cw) / 2.0).round(), ((h - ch) / 2.0).round().max(8.0));
        self.buttons.clear();
        self.card = [cx, cy, cw, ch];
        hud.rect(out, cx, cy, cw, ch, [14.0 / 255.0, 16.0 / 255.0, 19.0 / 255.0, 0.94]);
        hud.frame(out, self.card, 1.0, IRON);
        self.lay(out, font, hud, [cx, cy, cw]);
    }

    /// Lays the card out from its top-left; answers its height.
    fn lay(&mut self, out: &mut Quads, font: &Font, hud: Hud, [cx, cy, cw]: [f64; 3]) -> f64 {
        let k = |px: f64| hud.css(px);
        let sz = |px: f64| px / 13.0;
        let v = self.view.clone();
        let (pad_x, pad_y, gap) = (k(14.0), k(12.0), k(10.0));
        let iw = cw - 2.0 - 2.0 * pad_x;
        let (ix, mid) = (cx + 1.0 + pad_x, cx + cw / 2.0);
        let mut y = cy + 1.0 + pad_y;
        // the head: the title, renown, the name and the guild, the glyphs, the house, the line, the record
        let line = |px: f64, lh: f64| k(px * lh);
        let centred = |out: &mut Quads, t: &str, y: f64, px: f64, lh: f64, c: [f64; 4]| {
            let dy = (line(px, lh) - hud.line_h(font, sz(px))) / 2.0;
            hud.text_c(out, font, &hud.fit(font, t, sz(px), iw), mid, y + dy, sz(px), c);
            line(px, lh)
        };
        if let Some(t) = &v.title {
            let tw = hud.text_w(font, &bitmap_text(&t.text), sz(12.0));
            draw_title(out, font, t, mid - tw / 2.0, y, hud.u * sz(12.0));
            y += line(12.0, 1.4);
        }
        let parts: Vec<(String, f64, [f64; 4])> = [
            v.level.clone().map(|l| (l, 13.0, BRASS)),
            Some((if v.name.is_empty() { "Someone".into() } else { v.name.clone() }, 19.0, INK)),
            v.guild.clone().map(|g| (g, 13.0, [0.66, 0.77, 0.87, 1.0])),
        ]
        .into_iter()
        .flatten()
        .collect();
        let run: f64 = dfo_js::sum(parts.iter().map(|p| hud.text_w(font, &p.0, sz(p.1)) + k(6.0))) - k(6.0);
        let mut x = mid - run / 2.0;
        for (t, px, c) in &parts {
            let dy = (line(19.0, 1.3) - hud.line_h(font, sz(*px))) / 2.0;
            x += hud.text(out, font, t, x, y + dy, sz(*px), *c) + k(6.0);
        }
        y += line(19.0, 1.3);
        if !v.glyphs.is_empty() {
            y += k(6.0) + centred(out, &bitmap_text(&v.glyphs), y + k(6.0), 13.0, 1.3, BRASS);
        }
        if let Some(house) = &v.house {
            y += k(2.0) + centred(out, &bitmap_text(house), y + k(2.0), 12.0, 1.3, [0.85, 0.78, 0.6, 1.0]);
        }
        if !v.line.is_empty() {
            y += centred(out, &v.line, y, 13.0, 1.4, DIM);
        }
        let facts: Vec<String> = v.duels.iter().cloned().chain(record_lines(&v.record)).collect();
        if !facts.is_empty() {
            y += k(8.0);
            let fw: Vec<f64> = facts.iter().map(|f| hud.text_w(font, f, sz(12.0)) + k(16.0)).collect();
            let fh = line(12.0, 1.35) + k(6.0);
            let mut fx = mid - (dfo_js::sum(fw.iter().copied()) + k(6.0) * (facts.len() - 1) as f64) / 2.0;
            for (f, w) in facts.iter().zip(fw) {
                hud.rect(out, fx, y, w, fh, [0.12, 0.11, 0.09, 0.9]);
                hud.text_c(out, font, f, fx + w / 2.0, y + (fh - hud.line_h(font, sz(12.0))) / 2.0, sz(12.0), INK);
                fx += w + k(6.0);
            }
            y += fh;
        }
        y += k(8.0);
        hud.rect(out, ix, y, iw, 1.0, IRON);
        y += 1.0;
        let who = if v.name.is_empty() { "Someone" } else { &v.name };
        if let Some(n) = profile_note(v.state, who) {
            y += gap;
            y += centred(out, &n, y, 12.0, 1.3, [0.78, 0.76, 0.71, 1.0]);
        }
        // the body: the sheet left, the gear right
        y += gap;
        let col1 = ((iw - k(14.0)) / 2.5).floor();
        let (lx, rx, col2) = (ix, ix + col1 + k(14.0), iw - col1 - k(14.0));
        let head = |out: &mut Quads, t: &str, x: f64, y: f64| {
            hud.text(out, font, &t.to_uppercase(), x, y, sz(11.0), DIM);
            line(11.0, 1.2) + k(4.0)
        };
        let mut ly = y + head(out, "Attributes", lx, y);
        let row = line(14.0, 1.5);
        let pair = |out: &mut Quads, key: &str, value: i64, x: f64, y: f64, w: f64| {
            let dy = (row - hud.line_h(font, sz(14.0))) / 2.0;
            hud.text(out, font, key, x, y + dy, sz(14.0), DIM);
            let vs = value.to_string();
            hud.text(out, font, &vs, x + w - hud.text_w(font, &vs, sz(14.0)), y + dy, sz(14.0), INK);
        };
        match &v.attrs {
            Some(a) => {
                let cell = (col1 - k(12.0)) / 2.0;
                for (i, (short, value)) in ATTR_SHORT.iter().zip(a).enumerate() {
                    let ax = lx + (i % 2) as f64 * (cell + k(12.0));
                    pair(out, short, *value, ax, ly + (i / 2) as f64 * (row + k(2.0)), cell);
                }
                ly += 4.0 * (row + k(2.0)) - k(2.0) + k(8.0);
                for (label, value) in VITAL_LABELS.iter().zip(v.vitals) {
                    pair(out, label, value, lx, ly, col1);
                    ly += row;
                }
            }
            None => {
                let t = if v.state == ProfileState::Asking { "..." } else { "Not shown." };
                hud.text(out, font, t, lx, ly, sz(13.0), DIM);
                ly += line(13.0, 1.3);
            }
        }
        let mut gy = y + head(out, "Worn", rx, y);
        let groups = gear_groups(&v.gear);
        let grow = line(13.0, 1.5);
        if groups.is_empty() {
            hud.text(out, font, "Nothing worn that shows.", rx, gy, sz(13.0), DIM);
            gy += line(13.0, 1.3);
        }
        let slot_w = k(13.0 * 6.5);
        for (gi, (part, rows)) in groups.iter().enumerate() {
            if gi > 0 {
                gy += k(8.0);
            }
            hud.text(out, font, &part.to_uppercase(), rx, gy, sz(11.0), [0.75, 0.54, 0.24, 1.0]);
            gy += line(11.0, 1.2) + k(2.0);
            for (slot, names) in rows {
                let dy = (grow - hud.line_h(font, sz(13.0))) / 2.0;
                hud.text(out, font, slot, rx, gy + dy, sz(13.0), DIM);
                for n in names {
                    hud.text(
                        out,
                        font,
                        &hud.fit(font, n, sz(13.0), col2 - slot_w),
                        rx + slot_w,
                        gy + dy,
                        sz(13.0),
                        INK,
                    );
                    gy += grow;
                }
            }
        }
        y = ly.max(gy) + gap;
        // Challenge, Propose, Close
        // (label, lit, press, ground, edge)
        let mut presses: Vec<Press> = Vec::new();
        if let Some(a) = &v.duel {
            presses.push((a.label.clone(), a.enabled, Btn::Duel, hex(0x3a2226, 1.0), hex(0x7a3b3b, 1.0)));
        }
        if let Some(a) = &v.wed {
            presses.push((a.label.clone(), a.enabled, Btn::Wed, hex(0x2e2a1e, 1.0), hex(0x8a7440, 1.0)));
        }
        presses.push(("Close".into(), true, Btn::Close, IRON, IRON));
        let bh = k(44.0);
        let widths: Vec<f64> =
            presses.iter().map(|p| (hud.text_w(font, &p.0, sz(14.0)) + k(24.0)).max(k(120.0))).collect();
        let total = dfo_js::sum(widths.iter().copied()) + k(8.0) * (presses.len() - 1) as f64;
        let mut bx = (mid - total / 2.0).round();
        for ((label, enabled, b, bg, edge), bw) in presses.into_iter().zip(widths) {
            let r = [bx, y, bw, bh];
            let a = if enabled { 1.0 } else { 0.55 };
            hud.rect(out, r[0], r[1], r[2], r[3], [bg[0], bg[1], bg[2], a]);
            if b != Btn::Close {
                hud.frame(out, r, 1.0, [edge[0], edge[1], edge[2], a]);
            }
            let ty = y + (bh - hud.line_h(font, sz(14.0))) / 2.0;
            hud.text_c(out, font, &label, bx + bw / 2.0, ty, sz(14.0), [INK[0], INK[1], INK[2], a]);
            if enabled {
                self.buttons.push((r, b));
            }
            bx += bw + k(8.0);
        }
        y += bh;
        for a in [&v.duel, &v.wed].into_iter().flatten() {
            if let Some(why) = &a.why {
                y += gap + centred(out, why, y + gap, 12.0, 1.3, hex(0xcf4a3a, 1.0));
            }
        }
        y + pad_y + 1.0 - cy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(slot: &str, name: &str, part: GearPart) -> GearRow {
        GearRow { slot: slot.into(), name: name.into(), part }
    }

    #[test]
    fn a_pair_is_one_row_under_the_plural() {
        let rows = [
            g("Head", "Iron Helm", GearPart::Armour),
            g("Ring", "Ruby Ring", GearPart::Jewellery),
            g("Ring", "Gold Ring", GearPart::Jewellery),
            g("Right hand", "Steel Longsword", GearPart::Hand),
        ];
        let groups = gear_groups(&rows);
        assert_eq!(groups.iter().map(|g| g.0).collect::<Vec<_>>(), ["In hand", "Armour", "Jewellery"]);
        assert_eq!(groups[2].1, vec![("Rings".to_string(), vec!["Ruby Ring".to_string(), "Gold Ring".to_string()])]);
    }

    #[test]
    fn notes_and_record_lines() {
        assert_eq!(profile_note(ProfileState::Asking, "Ysolda").unwrap(), "Asking Ysolda for their card...");
        assert_eq!(profile_note(ProfileState::Answered, "Ysolda"), None);
        let r = Record { gates: Some(3), raids: Some(0), stars: Some(1), ..Record::default() };
        assert_eq!(record_lines(&r), vec!["Breaches closed: 3", "Stars held: 1"]);
        assert_eq!(gear_part_of(false, "Weapons"), GearPart::Hand);
        assert_eq!(gear_part_of(true, "Armor"), GearPart::Hand);
        assert_eq!(gear_part_of(false, "MensClothing"), GearPart::Clothing);
    }

    #[test]
    fn an_answer_for_another_peer_draws_nothing_and_escape_closes() {
        let mut p = ProfileWindow::default();
        p.show("a", ProfileView::default());
        assert!(!p.update("b", ProfileView { name: "B".into(), ..ProfileView::default() }));
        assert_eq!(p.key("Escape", true), None, "a surface above owns the key");
        assert_eq!(p.key("Escape", false), Some(ProfileRequest::Close));
        assert!(!p.is_open());
    }

    #[test]
    fn buttons_answer_for_the_peer_shown() {
        let mut p = ProfileWindow::default();
        let duel = Act { label: "Challenge".into(), enabled: true, why: None };
        p.show("peer1", ProfileView { name: "Ysolda".into(), duel: Some(duel), ..ProfileView::default() });
        p.draw(&mut Vec::new(), &crate::test_font(), 1280.0, 720.0);
        let (r, _) = p.buttons[0];
        assert_eq!(p.click(r[0] + 1.0, r[1] + 1.0), Some(Some(ProfileRequest::Duel("peer1".into()))));
        assert_eq!(p.click(1.0, 1.0), None);
    }
}
