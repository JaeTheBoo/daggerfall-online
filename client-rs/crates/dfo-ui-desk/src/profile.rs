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

    /// Draws the card centred in a `w` x `h` window.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, w: f64, h: f64) {
        self.buttons.clear();
        if self.peer.is_none() {
            return;
        }
        let v = &self.view;
        let hud = Hud::new(w, h);
        let cw = hud.css(480.0).min(w - 32.0);
        let pad = hud.css(16.0);
        let lh = |s: f64| hud.line_h(font, s) + hud.css(3.0);
        // the lines, measured first so the card can be centred
        let who = if v.name.is_empty() { "Someone" } else { &v.name };
        let note = profile_note(v.state, who);
        let facts: Vec<String> = v.duels.iter().cloned().chain(record_lines(&v.record)).collect();
        let groups = gear_groups(&v.gear);
        let gear_lines: usize = groups.iter().map(|(_, rows)| 1 + rows.iter().map(|r| r.1.len()).sum::<usize>()).sum();
        let col = (cw - pad * 3.0) / 2.0;
        let sheet_lines = if v.attrs.is_some() { 4 + 3 } else { 1 };
        let mut ch = pad * 2.0 + lh(1.3);
        ch += [v.title.is_some(), !v.glyphs.is_empty(), v.house.is_some(), !v.line.is_empty(), note.is_some()]
            .iter()
            .filter(|b| **b)
            .count() as f64
            * lh(1.0);
        ch += (facts.len() as f64 / 2.0).ceil() * lh(0.85);
        ch += lh(1.0) + sheet_lines.max(gear_lines.max(1)) as f64 * lh(0.9) + pad;
        let acts = [&v.duel, &v.wed];
        let whys = acts.iter().filter(|a| a.as_ref().is_some_and(|a| a.why.is_some())).count();
        ch += lh(1.0) + hud.css(10.0) + whys as f64 * lh(0.85);
        let (cx, cy) = ((w - cw) / 2.0, ((h - ch) / 2.0).max(8.0));
        self.card = [cx, cy, cw, ch];
        hud.rect(out, cx, cy, cw, ch, [0.05, 0.06, 0.08, 0.95]);
        hud.frame(out, self.card, hud.css(2.0), hex(0x7a7260, 1.0));
        let mid = cx + cw / 2.0;
        let mut y = cy + pad;
        if let Some(t) = &v.title {
            let tw = hud.text_w(font, &bitmap_text(&t.text), 1.0);
            draw_title(out, font, t, mid - tw / 2.0, y, hud.u);
            y += lh(1.0);
        }
        // Renown, the name, the guild tag: one centred run
        let parts: Vec<(String, f64, [f64; 4])> = [
            v.level.clone().map(|l| (l, 1.0, BRASS)),
            Some((v.name.clone(), 1.3, INK)),
            v.guild.clone().map(|g| (g, 1.0, DIM)),
        ]
        .into_iter()
        .flatten()
        .collect();
        let gap = hud.css(6.0);
        let run: f64 = parts.iter().map(|p| hud.text_w(font, &p.0, p.1) + gap).sum::<f64>() - gap;
        let mut x = mid - run / 2.0;
        for (t, s, c) in &parts {
            let dy = (hud.line_h(font, 1.3) - hud.line_h(font, *s)) / 2.0;
            x += hud.text(out, font, t, x, y + dy, *s, *c) + gap;
        }
        y += lh(1.3);
        for (text, c) in [(Some(v.glyphs.clone()).filter(|g| !g.is_empty()), BRASS), (v.house.clone(), DIM)] {
            if let Some(t) = text {
                hud.text_c(out, font, &hud.fit(font, &bitmap_text(&t), 1.0, cw - pad * 2.0), mid, y, 1.0, c);
                y += lh(1.0);
            }
        }
        if !v.line.is_empty() {
            hud.text_c(out, font, &v.line, mid, y, 1.0, INK);
            y += lh(1.0);
        }
        // the record's plaques, two to a row
        for pair in facts.chunks(2) {
            for (i, f) in pair.iter().enumerate() {
                let px = cx + pad + i as f64 * (col + pad);
                hud.rect(out, px, y, col, lh(0.85) - hud.css(1.0), [0.12, 0.11, 0.09, 0.9]);
                hud.text_c(out, font, &hud.fit(font, f, 0.85, col - 4.0), px + col / 2.0, y + 1.0, 0.85, INK);
            }
            y += lh(0.85);
        }
        if let Some(n) = &note {
            hud.text_c(out, font, &hud.fit(font, n, 1.0, cw - pad * 2.0), mid, y, 1.0, DIM);
            y += lh(1.0);
        }
        // the sheet and the gear, side by side
        let (lx, rx) = (cx + pad, cx + pad * 2.0 + col);
        hud.text(out, font, "Attributes", lx, y, 1.0, BRASS);
        hud.text(out, font, "Worn", rx, y, 1.0, BRASS);
        y += lh(1.0);
        let mut ly = y;
        match &v.attrs {
            Some(a) => {
                let cell = col / 2.0;
                for (i, (short, value)) in ATTR_SHORT.iter().zip(a).enumerate() {
                    let (ax, ay) = (lx + (i % 2) as f64 * cell, ly + (i / 2) as f64 * lh(0.9));
                    hud.text(out, font, short, ax, ay, 0.9, DIM);
                    let vs = value.to_string();
                    hud.text(out, font, &vs, ax + cell - hud.text_w(font, &vs, 0.9) - 6.0, ay, 0.9, INK);
                }
                ly += 4.0 * lh(0.9);
                for (label, value) in VITAL_LABELS.iter().zip(v.vitals) {
                    hud.text(out, font, label, lx, ly, 0.9, DIM);
                    let vs = value.to_string();
                    hud.text(out, font, &vs, lx + col - hud.text_w(font, &vs, 0.9), ly, 0.9, INK);
                    ly += lh(0.9);
                }
            }
            None => {
                let t = if v.state == ProfileState::Asking { "..." } else { "Not shown." };
                hud.text(out, font, t, lx, ly, 0.9, DIM);
            }
        }
        let mut gy = y;
        if groups.is_empty() {
            hud.text(out, font, "Nothing worn that shows.", rx, gy, 0.9, DIM);
        }
        let slot_w = hud.css(80.0);
        for (head, rows) in &groups {
            hud.text(out, font, head, rx, gy, 0.85, BRASS);
            gy += lh(0.9);
            for (slot, names) in rows {
                hud.text(out, font, slot, rx, gy, 0.85, DIM);
                for n in names {
                    hud.text(out, font, &hud.fit(font, n, 0.85, col - slot_w), rx + slot_w, gy, 0.85, INK);
                    gy += lh(0.9);
                }
            }
        }
        y = cy + ch - pad - lh(1.0) - hud.css(10.0) - whys as f64 * lh(0.85);
        // Challenge, Propose, Close
        let mut row: Vec<(String, bool, Btn)> = Vec::new();
        if let Some(a) = &v.duel {
            row.push((a.label.clone(), a.enabled, Btn::Duel));
        }
        if let Some(a) = &v.wed {
            row.push((a.label.clone(), a.enabled, Btn::Wed));
        }
        row.push(("Close".into(), true, Btn::Close));
        let bh = lh(1.0) + hud.css(6.0);
        let widths: Vec<f64> = row.iter().map(|(l, _, _)| hud.text_w(font, l, 1.0) + hud.css(24.0)).collect();
        let total = widths.iter().sum::<f64>() + gap * (row.len() - 1) as f64;
        let mut bx = mid - total / 2.0;
        for ((label, enabled, b), bw) in row.into_iter().zip(widths) {
            let r = [bx, y, bw, bh];
            hud.rect(out, r[0], r[1], r[2], r[3], hex(0x1c1f26, 1.0));
            hud.frame(out, r, hud.css(2.0), if enabled { hex(0xc08a3e, 1.0) } else { hex(0x4a463d, 1.0) });
            let tc = if enabled { INK } else { DIM };
            hud.text_c(out, font, &label, bx + bw / 2.0, y + (bh - hud.line_h(font, 1.0)) / 2.0, 1.0, tc);
            if enabled {
                self.buttons.push((r, b));
            }
            bx += bw + gap;
        }
        y += bh + hud.css(4.0);
        for a in acts.into_iter().flatten() {
            if let Some(why) = &a.why {
                hud.text_c(out, font, &hud.fit(font, why, 0.85, cw - pad * 2.0), mid, y, 0.85, hex(0xcf4a3a, 1.0));
                y += lh(0.85);
            }
        }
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
