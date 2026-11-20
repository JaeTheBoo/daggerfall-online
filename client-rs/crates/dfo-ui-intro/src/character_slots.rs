//! The character on the signed-in profile (`characterSlots.js`): its slots around the stage, and the picker of the
//! slot pressed. A choice pointed at is tried on; a choice pressed asks to be worn through the account flow.
//!
//! The armory, effect and title laws (`armoryLaw.js`, `effectLaw.js`; their Rust is dfo-netrest `side::armory`) and
//! the words (`armoryText.js`, `effectText.js`, `playerBadge.js`) come in through `SlotsLaw`, so this crate never
//! decides what a kit holds. Not drawn here: the stage itself (`characterStage.js`, the body and its plate rendered in
//! 3D), the mount's horse (`mountPreview.js`) and the title flames on the words; the stage stands as an empty frame.

use dfo_ui_enhanced::kit::{Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

/// Where a slot stands: down the left of the stage, down its right, or in the row under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Under,
}

/// A slot: its id, where it stands, and the armory slot it is (if any).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub id: &'static str,
    pub side: Side,
    pub armory: Option<&'static str>,
}

/// The armory's slots in the kit's order (`ARMORY_SLOTS`).
pub const ARMORY_SLOTS: [&str; 5] = ["head", "torso", "arms", "legs", "weapon"];
/// The effects' slots (`EFFECT_SLOTS`).
pub const EFFECT_SLOTS: [&str; 3] = ["kill", "portal", "mount"];

/// The slots, in the stage's columns (`CHARACTER_SLOTS`).
pub const CHARACTER_SLOTS: [Slot; 11] = [
    Slot { id: "head", side: Side::Left, armory: Some("head") },
    Slot { id: "torso", side: Side::Left, armory: Some("torso") },
    Slot { id: "arms", side: Side::Left, armory: Some("arms") },
    Slot { id: "legs", side: Side::Left, armory: Some("legs") },
    Slot { id: "plate", side: Side::Right, armory: None },
    Slot { id: "weapon", side: Side::Right, armory: Some("weapon") },
    Slot { id: "icon", side: Side::Right, armory: None },
    Slot { id: "aura", side: Side::Right, armory: None },
    Slot { id: "kill", side: Side::Under, armory: None },
    Slot { id: "portal", side: Side::Under, armory: None },
    Slot { id: "mount", side: Side::Under, armory: None },
];

/// The stage's picture size for a Morrowind body (`SLOTS_STAGE_PX`).
pub const SLOTS_STAGE_PX: (u32, u32) = (300, 400);

pub fn is_effect_slot(id: &str) -> bool {
    EFFECT_SLOTS.contains(&id)
}
pub fn is_armory_slot(id: &str) -> bool {
    ARMORY_SLOTS.contains(&id)
}

/// What the account wears and holds (`flow.wardrobe`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wardrobe {
    pub title: Option<String>,
    pub aura: Option<String>,
    pub icon: Option<String>,
    pub armory: Option<String>,
    pub effects: Option<String>,
    pub glyphs: Vec<String>,
    pub glyphs_off: Vec<String>,
    pub titles: Vec<String>,
    pub auras: Vec<String>,
    pub icons: Vec<String>,
    pub armory_held: Vec<String>,
    /// Per effect slot, the effects held.
    pub effects_held: Vec<(String, Vec<String>)>,
}

/// What a kind of slot holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WornKind {
    Title,
    Aura,
    Icon,
    Effect,
    Armory,
}

/// The laws and words the slots read: rule functions flagged back for dfo-scenerules (`armoryKitPieces`,
/// `armoryKitWith`, `effectWorn`, `armoryPieceOf`, `ARMORY_PIECES`, `EFFECTS`, `ARMORY_LOOK`, `effectLook`) and the
/// text tables.
pub trait SlotsLaw {
    /// The piece a kit wears in an armory slot.
    fn kit_piece(&self, kit: Option<&str>, slot: &str) -> Option<String>;
    /// The kit with one armory slot changed (None key: bared); None for a kit left bad.
    fn kit_with(&self, kit: Option<&str>, slot: &str, key: Option<&str>) -> Option<String>;
    /// The effect a kit wears in an effect slot.
    fn effect_worn(&self, effects: Option<&str>, slot: &str) -> Option<String>;
    /// The word for what is worn (`TITLE_TEXT`, `AURA_TEXT`, `ICON_TEXT`, `effectName`, `armoryPieceName`).
    fn word(&self, kind: WornKind, slot: &str, key: &str) -> String;
    /// An armory or effect slot's name (`armorySlotName`, `effectSlotName`).
    fn slot_name(&self, id: &str) -> String;
    /// Every choice a slot offers, keys in the catalogue's order (`ARMORY_PIECES`, `EFFECTS`).
    fn choices(&self, slot: &str) -> Vec<String>;
    /// The look of a key tried on in a slot, and how one not held is had.
    fn look(&self, slot: &str, key: &str, held: bool) -> String;
}

/// A slot's name in the player's words (`characterSlotName`).
pub fn character_slot_name(id: &str, law: &dyn SlotsLaw) -> String {
    match id {
        "plate" => "Over the head".into(),
        "aura" => "Aura".into(),
        "icon" => "Portrait".into(),
        _ => law.slot_name(id),
    }
}

/// What a wardrobe wears in a slot (`slotWorn`).
#[derive(Debug, Clone, PartialEq)]
pub struct SlotWorn {
    pub kind: WornKind,
    pub key: Option<String>,
    pub word: Option<String>,
}

fn some(s: &Option<String>) -> Option<String> {
    s.as_ref().filter(|s| !s.is_empty()).cloned()
}

pub fn slot_worn(w: &Wardrobe, id: &str, law: &dyn SlotsLaw) -> SlotWorn {
    let (kind, key) = match id {
        "plate" => (WornKind::Title, some(&w.title)),
        "aura" => (WornKind::Aura, some(&w.aura)),
        "icon" => (WornKind::Icon, some(&w.icon)),
        _ if is_effect_slot(id) => (WornKind::Effect, law.effect_worn(w.effects.as_deref(), id)),
        _ => (WornKind::Armory, law.kit_piece(w.armory.as_deref(), id)),
    };
    let word = key.as_deref().map(|k| law.word(kind, id, k));
    SlotWorn { kind, key, word }
}

/// A choice tried on: its slot (or "glyph", "set") and key (None to bare the slot).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trial {
    pub slot: String,
    pub key: Option<String>,
}

impl Trial {
    pub fn new(slot: &str, key: Option<&str>) -> Trial {
        Trial { slot: slot.into(), key: key.map(String::from) }
    }
}

/// The wardrobe as the stage shows it with a trial on (`slotsShown`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SlotsShown {
    pub kit: Option<String>,
    pub aura: Option<String>,
    pub title: Option<String>,
    pub glyphs: Vec<String>,
}

pub fn slots_shown(w: &Wardrobe, trial: Option<&Trial>, law: &dyn SlotsLaw) -> SlotsShown {
    let mut s = SlotsShown {
        kit: w.armory.clone(),
        aura: w.aura.clone(),
        title: w.title.clone(),
        glyphs: w.glyphs.iter().filter(|g| !w.glyphs_off.contains(g)).cloned().collect(),
    };
    if let Some(t) = trial {
        match t.slot.as_str() {
            "aura" => s.aura = t.key.clone(),
            "plate" => s.title = t.key.clone(),
            "glyph" => {
                if let Some(k) = &t.key {
                    if s.glyphs.contains(k) {
                        s.glyphs.retain(|g| g != k);
                    } else {
                        s.glyphs.push(k.clone());
                    }
                }
            }
            "set" => s.kit = t.key.clone(),
            slot if is_armory_slot(slot) => s.kit = law.kit_with(s.kit.as_deref(), slot, t.key.as_deref()),
            _ => {}
        }
    }
    s
}

/// What a press asks the account flow. The app answers each; the slots decide nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum SlotsAsk {
    /// `flow.equip`, `wearAura`, `wearIcon`, `wearArmory`, `wearEffect`: wear `key` in `slot` (None bares it).
    Wear(Trial),
    /// `flow.wearArmoryKit`: a whole line's kit, or None to take it off.
    WearSet(Option<String>),
    /// `flow.toggleGlyph`.
    ToggleGlyph(String),
}

/// A press on the section's sheet.
#[derive(Debug, Clone, PartialEq)]
pub enum SlotsPress {
    /// A slot's tile: open its picker.
    Slot(&'static str),
    /// A choice in the picker; `locked` when it is not held (tried on, never worn).
    Choice { on: Trial, locked: bool },
    /// The stage's body switch.
    Body(String),
}

/// The section's own state, kept for the card's life (`picked`, `trial`, `kind`, `lastPress`).
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSlots {
    pub picked: &'static str,
    pub trial: Option<Trial>,
    pub kind: Option<String>,
    last_press: String,
}

impl Default for CharacterSlots {
    fn default() -> Self {
        CharacterSlots { picked: "head", trial: None, kind: None, last_press: String::new() }
    }
}

impl CharacterSlots {
    /// A slot's tile pressed: its picker opens and nothing is tried on.
    pub fn open(&mut self, id: &'static str) {
        self.picked = id;
        self.trial = None;
    }
    /// A choice pointed at: tried on.
    pub fn point(&mut self, on: Trial) {
        self.trial = Some(on);
    }
    /// A choice given the focus: tried on, unless it is the repaint giving the last press its focus back.
    pub fn focus(&mut self, on: Trial) {
        let key = format!("{}:{}", on.slot, on.key.as_deref().unwrap_or("null"));
        if key == self.last_press {
            self.last_press.clear();
            return;
        }
        self.trial = Some(on);
    }
    /// The pointer or focus left a choice: its trial comes off.
    pub fn leave(&mut self, on: &Trial) {
        if self.trial.as_ref() == Some(on) {
            self.trial = None;
        }
    }
    /// A choice pressed: a locked one is tried on; a held one asks to be worn.
    pub fn press(&mut self, on: Trial, locked: bool) -> Option<SlotsAsk> {
        if locked {
            self.trial = Some(on);
            return None;
        }
        self.trial = None;
        self.last_press = format!("{}:{}", on.slot, on.key.as_deref().unwrap_or("null"));
        Some(match on.slot.as_str() {
            "glyph" => SlotsAsk::ToggleGlyph(on.key.unwrap_or_default()),
            "set" => SlotsAsk::WearSet(on.key),
            _ => SlotsAsk::Wear(on),
        })
    }
    /// A press on the sheet.
    pub fn answer(&mut self, p: SlotsPress) -> Option<SlotsAsk> {
        match p {
            SlotsPress::Slot(id) => {
                self.open(id);
                None
            }
            SlotsPress::Choice { on, locked } => self.press(on, locked),
            SlotsPress::Body(k) => {
                self.kind = Some(k);
                None
            }
        }
    }
    /// The effect the stage plays: the one tried on, else the open slot's worn one; none outside kill and portal.
    pub fn effect_shown(&self, w: &Wardrobe, law: &dyn SlotsLaw) -> Option<Trial> {
        if let Some(t) = &self.trial {
            if t.slot == "kill" || t.slot == "portal" {
                return Some(t.clone());
            }
        }
        (self.picked == "kill" || self.picked == "portal")
            .then(|| Trial { slot: self.picked.into(), key: law.effect_worn(w.effects.as_deref(), self.picked) })
    }
    /// The mount the horse wears: the one tried on, else the worn one.
    pub fn mount_key(&self, w: &Wardrobe, law: &dyn SlotsLaw) -> Option<String> {
        match &self.trial {
            Some(t) if t.slot == "mount" => t.key.clone(),
            _ => law.effect_worn(w.effects.as_deref(), "mount"),
        }
    }
    /// What the picker says under its choices (`lookText`).
    pub fn look_text(&self, w: &Wardrobe, law: &dyn SlotsLaw) -> String {
        let slot = self.trial.as_ref().map(|t| t.slot.clone()).unwrap_or_else(|| self.picked.into());
        let key = match &self.trial {
            Some(t) => t.key.clone(),
            None => slot_worn(w, self.picked, law).key,
        };
        let Some(key) = key else {
            return if slot == "portal" {
                "Your portals open as the violet vortex.".into()
            } else {
                "Point at a choice to see it on you. Press it to wear it.".into()
            };
        };
        if is_armory_slot(&slot) {
            let held = w.armory_held.contains(&key);
            let mut s = law.look(&slot, &key, held);
            if slot == "weapon" {
                s = format!("{s} It shows on the weapon in your hand.");
            }
            return s.trim().to_string();
        }
        if slot == "set" {
            return "Every piece of the set at once.".into();
        }
        if is_effect_slot(&slot) {
            let held = w.effects_held.iter().any(|(s, keys)| *s == slot && keys.contains(&key));
            return law.look(&slot, &key, held);
        }
        if slot == "aura" {
            return law.look("aura", &key, true);
        }
        String::new()
    }
}

/// One choice in the picker as it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub on: Trial,
    pub word: String,
    pub worn: bool,
    pub locked: bool,
}

/// The picker's choices for the slot open: None first, then every choice (held or not, for armory and effects).
pub fn picker_choices(w: &Wardrobe, picked: &str, law: &dyn SlotsLaw) -> Vec<Choice> {
    let worn = slot_worn(w, picked, law).key;
    let none_word = if picked == "icon" { "Your face" } else { "None" };
    let mut out =
        vec![Choice { on: Trial::new(picked, None), word: none_word.into(), worn: worn.is_none(), locked: false }];
    let (kind, keys, held): (WornKind, Vec<String>, Option<Vec<String>>) = match picked {
        "plate" => (WornKind::Title, w.titles.clone(), None),
        "aura" => (WornKind::Aura, w.auras.clone(), None),
        "icon" => (WornKind::Icon, w.icons.clone(), None),
        s if is_effect_slot(s) => (
            WornKind::Effect,
            law.choices(s),
            Some(w.effects_held.iter().find(|(k, _)| k == s).map(|(_, v)| v.clone()).unwrap_or_default()),
        ),
        s => (WornKind::Armory, law.choices(s), Some(w.armory_held.clone())),
    };
    for k in keys {
        let locked = held.as_ref().is_some_and(|h| !h.contains(&k));
        out.push(Choice {
            word: law.word(kind, picked, &k),
            worn: worn.as_deref() == Some(k.as_str()),
            on: Trial::new(picked, Some(&k)),
            locked,
        });
    }
    out
}

/// `text` cut with an ellipsis to fit `w` (`text-overflow: ellipsis`).
fn cut_to(v: &View, face: Face, text: &str, w: f64) -> String {
    if v.measure.width(face, text) <= w {
        return text.to_string();
    }
    let mut s = text.to_string();
    while !s.is_empty() && v.measure.width(face, &format!("{s}...")) > w {
        s.pop();
    }
    format!("{}...", s.trim_end())
}

const IRON: &str = "#2b323b";
const DIM: &str = "#9a9486";
const BRASS: &str = "#c08a3e";
const BONE: &str = "#e9e4d9";

/// The section in `r` (`node`): the head, the left column, the stage frame, the right column, the effects row and the
/// picker. Answers the sheet and the stage's frame (the app draws the body there).
pub fn slots_sheet(
    v: &View,
    r: Rect,
    st: &CharacterSlots,
    w: &Wardrobe,
    law: &dyn SlotsLaw,
) -> (Sheet<SlotsPress>, Rect) {
    let mut sheet = Sheet::new();
    let kit = v.kit();
    let small = v.measure.line_h(Face::Small);
    let body = v.measure.line_h(Face::Body);
    // the head: its word centred between two engraved rules
    let head_w = v.measure.width(Face::Small, "CHARACTER");
    let hy = r.y + 7.0;
    sheet.text(r.x + r.w / 2.0, r.y + 1.0, "CHARACTER", Face::Small, kit.tinted(c(BRASS)), Align::Centre);
    let rule = [0.6, 0.55, 0.45, 0.35];
    sheet.fill(Rect::new(r.x, hy, (r.w - head_w) / 2.0 - 12.0, 1.0), rule);
    sheet.fill(Rect::new(r.x + (r.w + head_w) / 2.0 + 12.0, hy, (r.w - head_w) / 2.0 - 12.0, 1.0), rule);
    let top = r.y + 22.0;
    // the stage's columns: 1fr, minmax(150, 220), 1fr, gap 10 (the middle takes its most first)
    let mid_w = (r.w - 20.0).clamp(150.0, 220.0);
    let side_w = (r.w - 20.0 - mid_w) / 2.0;
    let stage = Rect::new(r.x + side_w + 10.0, top, mid_w, (mid_w * 4.0 / 3.0).round());
    sheet.fill(stage, [8.0 / 255.0, 7.0 / 255.0, 12.0 / 255.0, 1.0]);
    let edge = c(IRON);
    for e in [
        Rect::new(stage.x, stage.y, stage.w, 2.0),
        Rect::new(stage.x, stage.bottom() - 2.0, stage.w, 2.0),
        Rect::new(stage.x, stage.y, 2.0, stage.h),
        Rect::new(stage.right() - 2.0, stage.y, 2.0, stage.h),
    ] {
        sheet.fill(e, edge);
    }
    let tile_h = 46.0;
    let tile = |sheet: &mut Sheet<SlotsPress>, t: Rect, s: &Slot, right: bool| {
        let worn = slot_worn(w, s.id, law);
        let on = st.picked == s.id;
        let over = t.contains(v.pointer.x, v.pointer.y);
        let ground = if on || over { [1.0, 1.0, 1.0, 0.06] } else { [0.0, 0.0, 0.0, 0.25] };
        sheet.fill(t, ground);
        let e = if on { c(BRASS) } else { c(IRON) };
        for b in [
            Rect::new(t.x, t.y, t.w, 1.0),
            Rect::new(t.x, t.bottom() - 1.0, t.w, 1.0),
            Rect::new(t.x, t.y, 1.0, t.h),
            Rect::new(t.right() - 1.0, t.y, 1.0, t.h),
        ] {
            sheet.fill(b, e);
        }
        if on {
            let i = t.inset(1.0);
            for b in [
                Rect::new(i.x, i.y, i.w, 1.0),
                Rect::new(i.x, i.bottom() - 1.0, i.w, 1.0),
                Rect::new(i.x, i.y, 1.0, i.h),
                Rect::new(i.right() - 1.0, i.y, 1.0, i.h),
            ] {
                sheet.fill(b, e);
            }
        }
        let (x, al) = if right { (t.right() - 10.0, Align::Right) } else { (t.x + 10.0, Align::Left) };
        let name = character_slot_name(s.id, law).to_uppercase();
        sheet.text(x, t.y + 8.0, name, Face::Small, kit.tinted(c(DIM)), al);
        let word = cut_to(v, Face::Body, &worn.word.clone().unwrap_or_else(|| "None".into()), t.w - 20.0);
        let ink = if worn.key.is_some() { c(BONE) } else { c(DIM) };
        sheet.text(x, t.y + 8.0 + small + 2.0, word, Face::Body, kit.tinted(ink), al);
        sheet.hit(t, SlotsPress::Slot(s.id));
    };
    for (side, x) in [(Side::Left, r.x), (Side::Right, stage.right() + 10.0)] {
        let col: Vec<&Slot> = CHARACTER_SLOTS.iter().filter(|s| s.side == side).collect();
        // space-between down the stage's height
        let n = col.len() as f64;
        // the columns end 16px short of the framed stage's foot
        let step = if n > 1.0 { (stage.h - 16.0 - tile_h) / (n - 1.0) } else { 0.0 };
        for (i, s) in col.into_iter().enumerate() {
            let t = Rect::new(x, (top + i as f64 * step).round(), side_w, tile_h);
            tile(&mut sheet, t, s, side == Side::Left);
        }
    }
    let under_y = stage.bottom() + 10.0;
    let uw = (r.w - 16.0) / 3.0;
    for (i, s) in CHARACTER_SLOTS.iter().filter(|s| s.side == Side::Under).enumerate() {
        let t = Rect::new((r.x + i as f64 * (uw + 8.0)).round(), under_y, uw.floor(), tile_h);
        tile(&mut sheet, t, s, false);
    }
    // the picker
    let mut y = under_y + tile_h + 34.0;
    let pick = character_slot_name(st.picked, law).to_uppercase();
    sheet.text(r.x, y, pick, Face::Small, kit.tinted(c(BRASS)), Align::Left);
    y += small + 6.0;
    let mut x = r.x;
    let bh = body + 8.0;
    for ch in picker_choices(w, st.picked, law) {
        let bw = v.measure.width(Face::Body, &ch.word) + 20.0;
        if x + bw > r.right() && x > r.x {
            x = r.x;
            y += bh + 6.0;
        }
        let b = Rect::new(x, y, bw, bh);
        let look = Look { on: ch.worn, disabled: false, ..v.look_at(b) };
        sheet.boxed(b, Role::Tile, look);
        let ink = if ch.locked || ch.on.key.is_none() { kit.tinted(c(DIM)) } else { kit.ink(Role::Button, look) };
        sheet.label(v, b, &ch.word, Face::Body, ink);
        sheet.hit(b, SlotsPress::Choice { on: ch.on.clone(), locked: ch.locked });
        x += bw + 6.0;
    }
    y += bh + 4.0;
    sheet.para(v, Rect::new(r.x, y, r.w, 0.0), &st.look_text(w, law), Face::Small, kit.tinted(c(DIM)));
    (sheet, stage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    /// A kit is five characters, '0' empty; the pieces are "<slot>_<n>" with code n.
    struct Law;
    impl SlotsLaw for Law {
        fn kit_piece(&self, kit: Option<&str>, slot: &str) -> Option<String> {
            let i = ARMORY_SLOTS.iter().position(|s| *s == slot)?;
            let ch = kit?.chars().nth(i)?;
            (ch != '0').then(|| format!("{slot}_{ch}"))
        }
        fn kit_with(&self, kit: Option<&str>, slot: &str, key: Option<&str>) -> Option<String> {
            let i = ARMORY_SLOTS.iter().position(|s| *s == slot)?;
            let mut k: Vec<char> = kit.unwrap_or("00000").chars().collect();
            k[i] = key.map(|k| k.chars().last().unwrap()).unwrap_or('0');
            let s: String = k.into_iter().collect();
            (s != "00000").then_some(s)
        }
        fn effect_worn(&self, effects: Option<&str>, slot: &str) -> Option<String> {
            let i = EFFECT_SLOTS.iter().position(|s| *s == slot)?;
            let ch = effects?.chars().nth(i)?;
            (ch != '0').then(|| format!("{slot}{ch}"))
        }
        fn word(&self, _: WornKind, _: &str, key: &str) -> String {
            key.to_uppercase()
        }
        fn slot_name(&self, id: &str) -> String {
            id.to_string()
        }
        fn choices(&self, slot: &str) -> Vec<String> {
            vec![format!("{slot}_1"), format!("{slot}_2")]
        }
        fn look(&self, slot: &str, key: &str, held: bool) -> String {
            format!("{slot}/{key}{}", if held { "" } else { " Sold in the shop." })
        }
    }

    fn ward() -> Wardrobe {
        Wardrobe {
            title: Some("genesis".into()),
            armory: Some("10000".into()),
            effects: Some("010".into()),
            glyphs: vec!["a".into(), "b".into()],
            glyphs_off: vec!["b".into()],
            titles: vec!["genesis".into()],
            armory_held: vec!["head_1".into()],
            ..Wardrobe::default()
        }
    }

    #[test]
    fn worn_reads_each_kind() {
        let w = ward();
        assert_eq!(slot_worn(&w, "head", &Law).word.as_deref(), Some("HEAD_1"));
        assert_eq!(slot_worn(&w, "torso", &Law).key, None);
        assert_eq!(slot_worn(&w, "portal", &Law).key.as_deref(), Some("portal1"));
        assert_eq!(slot_worn(&w, "plate", &Law).kind, WornKind::Title);
        assert_eq!(slot_worn(&w, "aura", &Law).key, None);
    }

    #[test]
    fn shown_tries_on_each_kind() {
        let w = ward();
        assert_eq!(slots_shown(&w, None, &Law).glyphs, ["a"]);
        assert_eq!(slots_shown(&w, Some(&Trial::new("glyph", Some("b"))), &Law).glyphs, ["a", "b"]);
        assert_eq!(slots_shown(&w, Some(&Trial::new("glyph", Some("a"))), &Law).glyphs, Vec::<String>::new());
        assert_eq!(slots_shown(&w, Some(&Trial::new("torso", Some("torso_2"))), &Law).kit.as_deref(), Some("12000"));
        assert_eq!(slots_shown(&w, Some(&Trial::new("head", None)), &Law).kit, None);
        assert_eq!(slots_shown(&w, Some(&Trial::new("plate", None)), &Law).title, None);
        assert_eq!(slots_shown(&w, Some(&Trial::new("set", Some("33330"))), &Law).kit.as_deref(), Some("33330"));
    }

    #[test]
    fn presses_try_on_or_ask() {
        let w = ward();
        let mut s = CharacterSlots::default();
        assert!(s.look_text(&w, &Law).starts_with("head/head_1"));
        s.open("torso");
        assert!(s.look_text(&w, &Law).starts_with("Point at a choice"));
        let locked = Trial::new("torso", Some("torso_2"));
        assert_eq!(s.press(locked.clone(), true), None);
        assert_eq!(s.trial.as_ref(), Some(&locked));
        assert!(s.look_text(&w, &Law).ends_with("Sold in the shop."));
        s.leave(&locked);
        assert_eq!(s.trial, None);
        let held = Trial::new("head", Some("head_1"));
        assert_eq!(s.press(held.clone(), false), Some(SlotsAsk::Wear(held.clone())));
        // the repaint gives the press its focus back: nothing is tried on
        s.focus(held.clone());
        assert_eq!(s.trial, None);
        s.focus(held.clone());
        assert_eq!(s.trial, Some(held));
        assert_eq!(s.press(Trial::new("glyph", Some("a")), false), Some(SlotsAsk::ToggleGlyph("a".into())));
        s.open("portal");
        assert_eq!(s.effect_shown(&w, &Law), Some(Trial::new("portal", Some("portal1"))));
        s.open("kill");
        assert!(s.look_text(&w, &Law).starts_with("Point"));
        s.open("portal");
        s.trial = Some(Trial::new("portal", None));
        assert_eq!(s.look_text(&w, &Law), "Your portals open as the violet vortex.");
    }

    #[test]
    fn picker_offers_none_then_each_choice() {
        let w = ward();
        let ch = picker_choices(&w, "head", &Law);
        let words: Vec<_> = ch.iter().map(|c| (c.word.as_str(), c.worn, c.locked)).collect();
        assert_eq!(words, [("None", false, false), ("HEAD_1", true, false), ("HEAD_2", false, true)]);
        assert_eq!(picker_choices(&w, "icon", &Law)[0].word, "Your face");
    }

    #[test]
    fn sheet_presses_every_slot_and_choice() {
        let mono = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::Enhanced, None), &mono);
        let (sheet, stage) =
            slots_sheet(&v, Rect::new(20.0, 20.0, 600.0, 560.0), &CharacterSlots::default(), &ward(), &Law);
        assert_eq!(stage.w, 220.0);
        let slots = sheet.hits().iter().filter(|(_, p)| matches!(p, SlotsPress::Slot(_))).count();
        assert_eq!(slots, CHARACTER_SLOTS.len());
        let choices = sheet.hits().iter().filter(|(_, p)| matches!(p, SlotsPress::Choice { .. })).count();
        assert_eq!(choices, 3);
    }
}
