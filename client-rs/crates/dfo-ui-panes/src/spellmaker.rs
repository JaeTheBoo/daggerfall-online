//! The spell maker (`src/ui/spell/spellMakerWindow.js`, DFU's DaggerfallSpellMakerWindow and
//! DaggerfallEffectSettingsEditorWindow) on INFO01I0.IMG, MASK01I0.IMG (the target and element marks) and
//! MASK05I0.IMG (the effect editor): the three effect rows in the large font, the target and element marks, the
//! spell's icon, the tip line with its shortcut, the labels (spell points, gold, the costs, the name), the effect
//! list pickers, the editor's spinners and description, the "how to alter" Edit / Delete box and the boxes the maker
//! answers with.
//!
//! The maker's law (src/systems/spell/spellMaker.js: the effects allowed, the costs, the settings' steps and ranges, the
//! purchase checks) and the realm's `spellMake` act are the rules crate's: it hands the window a [`MakerView`] (and
//! an [`EditorView`] while an effect is edited) and gets every press back as a [`MakerRequest`]. The window keeps
//! only what is on screen: the open picker, editor, box or name field, and the tip.

use dfo_intent::UiAsk;
use dfo_ui::hud::Art;
use dfo_ui::msgbox::{draw_message_box, layout_message_box, BoxRow, MbButton, MsgBoxArt, DEFAULT_HIGHLIGHT_COLOR};
use dfo_ui::native::{draw_img, draw_img_crop, draw_rect, native_metrics, Metrics, NATIVE_H, NATIVE_W};
use dfo_ui::servicebox::{Answered, BoxKind, ServiceBox, ServiceBoxes};
use dfo_ui::spellbook::spell_icon_rect;
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::{Quad, Quads, FULL_UV, WHITE};

use crate::listpicker::{ListPicker, PickerAnswer};
use crate::shortcuts::{first_hotkey, tip_with_key};

pub const MAIN_IMG: &str = "INFO01I0.IMG";
pub const SELECT_IMG: &str = "MASK01I0.IMG";
pub const EDITOR_IMG: &str = "MASK05I0.IMG";
pub const MAX_EFFECTS: usize = 3;
/// `MAX_SPELL_NAME`.
pub const MAX_SPELL_NAME: usize = 30;
/// `SPELL_ICON_COUNT`.
pub const SPELL_ICON_COUNT: i32 = 69;

/// One of the window's buttons: its key, its rect, its tip and its DialogShortcuts button, in the JS's order.
pub struct Button {
    pub key: &'static str,
    pub rect: [f64; 4],
    pub tip: &'static str,
    pub shortcut: &'static str,
}

const fn b(key: &'static str, rect: [f64; 4], tip: &'static str, shortcut: &'static str) -> Button {
    Button { key, rect, tip, shortcut }
}

/// `SPELL_MAKER_RECTS` with `SPELL_MAKER_TIPS` and `SPELL_MAKER_SHORTCUTS`.
pub const BUTTONS: [Button; 18] = [
    b("addEffect", [244.0, 114.0, 28.0, 28.0], "Add effect", "SpellMakerAddEffect"),
    b("buySpell", [244.0, 147.0, 24.0, 16.0], "Buy spell", "SpellMakerBuySpell"),
    b("newSpell", [244.0, 163.0, 24.0, 16.0], "New spell", "SpellMakerNewSpell"),
    b("exit", [244.0, 179.0, 24.0, 16.0], "Exit", "SpellMakerExit"),
    b("casterOnly", [275.0, 114.0, 24.0, 16.0], "Caster only", "SpellMakerTargetCaster"),
    b("byTouch", [275.0, 130.0, 24.0, 16.0], "By touch", "SpellMakerTargetTouch"),
    b("singleTargetAtRange", [275.0, 146.0, 24.0, 16.0], "Single target at range", "SpellMakerTargetSingleAtRange"),
    b("areaAroundCaster", [275.0, 162.0, 24.0, 16.0], "Area around caster", "SpellMakerTargetAroundCaster"),
    b("areaAtRange", [275.0, 178.0, 24.0, 16.0], "Area at range", "SpellMakerTargetAreaAtRange"),
    b("fireBased", [299.0, 114.0, 16.0, 16.0], "Fire based", "SpellMakerElementFire"),
    b("coldBased", [299.0, 130.0, 16.0, 16.0], "Cold based", "SpellMakerElementCold"),
    b("poisonBased", [299.0, 146.0, 16.0, 16.0], "Poison based", "SpellMakerElementPoison"),
    b("shockBased", [299.0, 162.0, 16.0, 16.0], "Shock based", "SpellMakerElementShock"),
    b("magicBased", [299.0, 178.0, 16.0, 16.0], "Magic based", "SpellMakerElementMagic"),
    b("nextIcon", [275.0, 80.0, 9.0, 16.0], "Next icon", "SpellMakerNextIcon"),
    b("previousIcon", [275.0, 96.0, 9.0, 16.0], "Previous icon", "SpellMakerPrevIcon"),
    b("selectIcon", [288.0, 94.0, 16.0, 16.0], "Select icon", "SpellMakerSelectIcon"),
    b("nameSpell", [59.0, 184.0, 142.0, 7.0], "Name spell", "SpellMakerNameSpell"),
];

/// The target buttons' keys in `rangeType` order, then the elements' in `element` order.
pub const TARGET_KEYS: [&str; 5] = ["casterOnly", "byTouch", "singleTargetAtRange", "areaAroundCaster", "areaAtRange"];
pub const ELEMENT_KEYS: [&str; 5] = ["fireBased", "coldBased", "poisonBased", "shockBased", "magicBased"];
pub const TARGET_LABELS: [&str; 5] =
    ["Caster Only", "By Touch", "Single Target at Range", "Area Around Caster", "Area at Range"];
pub const ELEMENT_LABELS: [&str; 5] = ["Fire", "Frost", "Poison", "Shock", "Magic"];

/// `SELECT_SUBRECTS`: each mark's place on MASK01I0 (40x80): the targets down the left, the elements beside.
pub fn select_subrect(key: &str) -> Option<[f64; 4]> {
    if let Some(i) = TARGET_KEYS.iter().position(|k| *k == key) {
        return Some([0.0, i as f64 * 16.0, 24.0, 16.0]);
    }
    ELEMENT_KEYS.iter().position(|k| *k == key).map(|i| [24.0, i as f64 * 16.0, 16.0, 16.0])
}

pub const EFFECT_PANEL_W: f64 = 230.0;
pub const EFFECT_PANEL_X: f64 = 45.0;
/// `EFFECT_NAME_PANELS`.
pub const EFFECT_NAME_PANELS: [[f64; 4]; 3] =
    [[EFFECT_PANEL_X, 30.0, 230.0, 9.0], [EFFECT_PANEL_X, 62.0, 230.0, 9.0], [EFFECT_PANEL_X, 94.0, 230.0, 9.0]];
/// `SPELL_MAKER_LABELS`.
pub const TIP_AT: (f64, f64) = (5.0, 22.0);
pub const MAX_SP_AT: (f64, f64) = (43.0, 149.0);
pub const MONEY_AT: (f64, f64) = (39.0, 158.0);
pub const GOLD_COST_AT: (f64, f64) = (59.0, 167.0);
pub const SP_COST_AT: (f64, f64) = (70.0, 176.0);
pub const NAME_AT: (f64, f64) = (60.0, 185.0);

/// `SPELL_MAKER_TEXT`, the boxes' words when TEXT.RSC is not read.
pub fn maker_text(id: u32) -> &'static [&'static str] {
    match id {
        1702 => &["You do not have enough gold", "to purchase this spell."],
        1703 => &["You do not have a spellbook", "with which to inscribe this spell."],
        1704 => &["You must choose a name to call", "this spell in your grimoire."],
        1705 => &["The spell has been inscribed", "in your grimoire."],
        1707 => &["You can choose no more than three", "effects for any spell."],
        1708 => &["How would you like to alter the spell?"],
        _ => &[],
    }
}
pub const NO_MORE_THAN_3_EFFECTS_ID: u32 = 1707;
pub const HOW_TO_ALTER_SPELL_ID: u32 = 1708;

// The effect settings editor.
pub const SPINNER_W: f64 = 24.0;
pub const SPINNER_H: f64 = 16.0;
pub const SPINNER_UP: [f64; 4] = [0.0, 0.0, 24.0, 5.0];
pub const SPINNER_VALUE: [f64; 4] = [0.0, 5.0, 24.0, 6.0];
pub const SPINNER_DOWN: [f64; 4] = [0.0, 11.0, 24.0, 5.0];
/// `EDITOR_RECTS` (the spinners' top-left) with `EDITOR_COMPONENT`, in the JS's order.
pub const EDITOR_FIELDS: [(&str, (f64, f64), Component); 11] = [
    ("durationBase", (64.0, 94.0), Component::Duration),
    ("durationMod", (104.0, 94.0), Component::Duration),
    ("durationPerLevel", (160.0, 94.0), Component::Duration),
    ("chanceBase", (64.0, 114.0), Component::Chance),
    ("chanceMod", (104.0, 114.0), Component::Chance),
    ("chancePerLevel", (160.0, 114.0), Component::Chance),
    ("magnitudeBaseLow", (64.0, 134.0), Component::Magnitude),
    ("magnitudeBaseHigh", (104.0, 134.0), Component::Magnitude),
    ("magnitudeLevelBase", (144.0, 134.0), Component::Magnitude),
    ("magnitudeLevelHigh", (184.0, 134.0), Component::Magnitude),
    ("magnitudePerLevel", (235.0, 134.0), Component::Magnitude),
];
pub const EDITOR_EXIT: [f64; 4] = [281.0, 94.0, 24.0, 16.0];
pub const EDITOR_DESCRIPTION: [f64; 4] = [7.0, 19.0, 306.0, 69.0];
pub const EDITOR_COST_AT: (f64, f64) = (275.0, 119.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    Duration,
    Chance,
    Magnitude,
}

/// `spinnerPart`.
pub fn spinner_part((cx, cy): (f64, f64), [px, py, pw, ph]: [f64; 4]) -> [f64; 4] {
    [cx + px, cy + py, pw, ph]
}

fn in_rect([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

/// The maker as the rules hold it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MakerView {
    /// Each slot's effect name, or empty.
    pub slots: [Option<String>; MAX_EFFECTS],
    pub range_type: usize,
    pub element: usize,
    pub icon: i32,
    pub max_spell_points: i64,
    pub gold: i64,
    pub gold_cost: i64,
    pub spell_point_cost: i64,
    pub name: String,
}

/// The effect being edited: each field's value where its component is enabled, the effect's cost and its text.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EditorView {
    pub duration: bool,
    pub chance: bool,
    pub magnitude: bool,
    /// Values by `EDITOR_FIELDS` order.
    pub values: [i64; 11],
    pub cost: i64,
    pub description: Vec<BoxRow>,
}

impl EditorView {
    fn enabled(&self, c: Component) -> bool {
        match c {
            Component::Duration => self.duration,
            Component::Chance => self.chance,
            Component::Magnitude => self.magnitude,
        }
    }
}

/// A press, for the maker's law (or the realm's act, `Buy`).
#[derive(Debug, Clone, PartialEq)]
pub enum MakerRequest {
    /// Add effect (the law answers with the group picker, or box 1707 when all three are set).
    AddEffect,
    /// A pick in the open effect picker (group or subgroup, the caller knows which), or its cancel.
    Picked(PickerAnswer),
    /// A set slot's row: the law asks "how would you like to alter" ([`SpellMakerWindow::ask_alter`]).
    AlterSlot(usize),
    EditSlot(usize),
    DeleteSlot(usize),
    Target(usize),
    Element(usize),
    /// The icon stepped: the new index (wrapping over the 69).
    Icon(i32),
    SelectIcon,
    /// The name field's answer.
    Name(String),
    Buy,
    New,
    Exit,
    /// An editor spinner stepped: its field and +1 or -1.
    Step(&'static str, i32),
    CloseEditor,
    /// A click-anywhere box dismissed (its id).
    Dismissed(u32),
}

impl MakerRequest {
    /// The press as the server reads it (only the purchase is the realm's; the rest are the window's own law).
    pub fn ask(&self, v: &MakerView) -> Option<UiAsk> {
        matches!(self, MakerRequest::Buy).then(|| UiAsk {
            screen: "spellmaker".into(),
            verb: "buy".into(),
            args: vec![v.range_type.to_string(), v.element.to_string(), v.icon.to_string(), v.name.trim().into()],
        })
    }
}

/// The art.
pub struct MakerArt {
    pub main: Art,
    pub select: Art,
    pub editor: Art,
    /// ICON00I0.
    pub icons: Option<Art>,
    /// PICK00I0, for the effect pickers.
    pub picker: Option<Art>,
    pub boxes: MsgBoxArt,
}

/// What is over the maker.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Layer {
    #[default]
    None,
    Picker(ListPicker),
    Editor,
    /// "How would you like to alter the spell?" for this slot: Edit or Delete.
    Alter(usize),
}

/// The window: its tip, its layer and the boxes over it.
#[derive(Debug, Default)]
pub struct SpellMakerWindow {
    pub tip: String,
    lock_tip: bool,
    hot: Option<&'static str>,
    pub layer: Layer,
    /// Click-anywhere boxes and the name field (dfo-ui's service boxes).
    pub boxes: ServiceBoxes,
    alter_rects: [[f64; 4]; 2],
}

/// The name field's box id.
pub const NAME_BOX: u32 = 1;

impl SpellMakerWindow {
    /// `tipFor`: the button's words with its binding.
    pub fn tip_for(key: &str) -> String {
        BUTTONS.iter().find(|b| b.key == key).map_or_else(String::new, |b| tip_with_key(b.tip, b.shortcut))
    }

    /// `_setHot`: a button under the pointer says its tip; leaving it clears the line unless a tip stood before.
    fn set_hot(&mut self, now: Option<&'static str>) {
        if now == self.hot {
            return;
        }
        if let Some(k) = now {
            if !self.tip.is_empty() {
                self.lock_tip = true;
            }
            self.tip = Self::tip_for(k);
        }
        if self.hot.is_some() {
            if !self.lock_tip {
                self.tip.clear();
            } else {
                self.lock_tip = false;
            }
        }
        self.hot = now;
    }

    /// `buttonAt`.
    pub fn button_at(vx: f64, vy: f64) -> Option<&'static str> {
        BUTTONS.iter().find(|b| in_rect(b.rect, vx, vy)).map(|b| b.key)
    }

    /// The law's effect list: the picker opens over the maker (the tip line clears, as `tipLabel.Text = ""`).
    pub fn open_picker(&mut self, items: Vec<String>) {
        self.tip.clear();
        self.layer = Layer::Picker(ListPicker::new(items, 0));
    }

    pub fn open_editor(&mut self) {
        self.layer = Layer::Editor;
    }

    /// "How would you like to alter the spell?" over a set slot.
    pub fn ask_alter(&mut self, slot: usize) {
        self.layer = Layer::Alter(slot);
    }

    /// A click-anywhere box with the law's rows (TEXT.RSC's, or [`maker_text`]'s).
    pub fn say(&mut self, id: u32, rows: Vec<BoxRow>) {
        let rows = if rows.is_empty() { maker_text(id).iter().map(|t| BoxRow::centred(*t)).collect() } else { rows };
        self.boxes.push(vec![ServiceBox { id, rows, kind: BoxKind::Click, own_escape: false }]);
    }

    fn press(&self, v: &MakerView, key: &str) -> Option<MakerRequest> {
        Some(match key {
            "addEffect" => MakerRequest::AddEffect,
            "buySpell" => MakerRequest::Buy,
            "newSpell" => MakerRequest::New,
            "exit" => MakerRequest::Exit,
            "nameSpell" => return None,
            "nextIcon" => MakerRequest::Icon(if v.icon + 1 >= SPELL_ICON_COUNT { 0 } else { v.icon + 1 }),
            "previousIcon" => MakerRequest::Icon(if v.icon - 1 < 0 { SPELL_ICON_COUNT - 1 } else { v.icon - 1 }),
            "selectIcon" => MakerRequest::SelectIcon,
            k => {
                if let Some(t) = TARGET_KEYS.iter().position(|x| *x == k) {
                    MakerRequest::Target(t)
                } else {
                    MakerRequest::Element(ELEMENT_KEYS.iter().position(|x| *x == k)?)
                }
            }
        })
    }

    /// Name spell opens the field over the maker (DaggerfallInputMessageBox, 30 characters, the name as it stands).
    fn open_name(&mut self, v: &MakerView) {
        let field = BoxKind::Field {
            label: "Enter spell name: ".into(),
            numeric: false,
            max: MAX_SPELL_NAME,
            value: v.name.clone(),
        };
        self.boxes.push(vec![ServiceBox { id: NAME_BOX, rows: Vec::new(), kind: field, own_escape: false }]);
    }

    fn answered(&mut self, a: Option<Answered>) -> Option<MakerRequest> {
        let a = a?;
        if a.id == NAME_BOX {
            if let dfo_ui::servicebox::BoxAnswer::Input(s) = a.answer {
                self.boxes.advance(Vec::new());
                return Some(MakerRequest::Name(s));
            }
        }
        self.boxes.advance(Vec::new());
        Some(MakerRequest::Dismissed(a.id))
    }

    /// The pointer at native `(vx, vy)`.
    pub fn hover(&mut self, vx: f64, vy: f64, held: bool) {
        if let Layer::Picker(p) = &mut self.layer {
            p.hover(vx, vy, held);
            return;
        }
        if self.layer != Layer::None || !self.boxes.done() {
            return;
        }
        self.set_hot(Self::button_at(vx, vy));
    }

    /// A key; `mods` the held modifiers ([`crate::shortcuts::keyboard_modifiers`]), `typed` the character.
    pub fn key(&mut self, v: &MakerView, code: &str, mods: u32, typed: Option<char>) -> Option<MakerRequest> {
        if let Layer::Picker(p) = &mut self.layer {
            let a = p.key(code)?;
            self.layer = Layer::None;
            return Some(MakerRequest::Picked(a));
        }
        if !self.boxes.done() {
            let a = self.boxes.key_down(code, typed);
            return self.answered(a);
        }
        match self.layer {
            Layer::Alter(_) => {
                if code == "Escape" {
                    self.layer = Layer::None;
                }
                return None;
            }
            Layer::Editor => {
                return (code == "Escape").then(|| {
                    self.layer = Layer::None;
                    MakerRequest::CloseEditor
                })
            }
            _ => {}
        }
        if code == "Escape" {
            return Some(MakerRequest::Exit);
        }
        let names: Vec<&str> = BUTTONS.iter().map(|b| b.shortcut).collect();
        let hit = first_hotkey(&names, code, mods)?;
        let key = BUTTONS.iter().find(|b| b.shortcut == hit)?.key;
        if key == "nameSpell" {
            self.open_name(v);
            return None;
        }
        self.press(v, key)
    }

    /// A click at native `(vx, vy)`; `now_ms` for the picker's double click.
    pub fn click(
        &mut self,
        v: &MakerView,
        ed: Option<&EditorView>,
        vx: f64,
        vy: f64,
        now_ms: f64,
    ) -> Option<MakerRequest> {
        if let Layer::Picker(p) = &mut self.layer {
            let a = p.click(vx, vy, now_ms)?;
            self.layer = Layer::None;
            return Some(MakerRequest::Picked(a));
        }
        if !self.boxes.done() {
            let a = self.boxes.click(vx, vy);
            return self.answered(a);
        }
        if let Layer::Alter(slot) = self.layer {
            if in_rect(self.alter_rects[0], vx, vy) {
                self.layer = Layer::None;
                return Some(MakerRequest::EditSlot(slot));
            }
            if in_rect(self.alter_rects[1], vx, vy) {
                self.layer = Layer::None;
                return Some(MakerRequest::DeleteSlot(slot));
            }
            return None;
        }
        if self.layer == Layer::Editor {
            let ed = ed?;
            for (field, cell, comp) in EDITOR_FIELDS {
                if !ed.enabled(comp) {
                    continue;
                }
                if in_rect(spinner_part(cell, SPINNER_UP), vx, vy) {
                    return Some(MakerRequest::Step(field, 1));
                }
                if in_rect(spinner_part(cell, SPINNER_DOWN), vx, vy) {
                    return Some(MakerRequest::Step(field, -1));
                }
            }
            if in_rect(EDITOR_EXIT, vx, vy) {
                self.layer = Layer::None;
                return Some(MakerRequest::CloseEditor);
            }
            return None;
        }
        if let Some(i) = EFFECT_NAME_PANELS.iter().position(|r| in_rect(*r, vx, vy)) {
            return v.slots[i].is_some().then_some(MakerRequest::AlterSlot(i));
        }
        let key = Self::button_at(vx, vy)?;
        if key == "nameSpell" {
            self.open_name(v);
            return None;
        }
        self.press(v, key)
    }

    /// The maker, then whatever is over it. `big` is the large font (FONT0000) for the effect rows.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        width: f64,
        height: f64,
        v: &MakerView,
        ed: Option<&EditorView>,
        art: &MakerArt,
        font: &Font,
        big: Option<&Font>,
    ) -> Metrics {
        let m = native_metrics(width, height);
        draw_rect(out, m, 0.0, 0.0, NATIVE_W, NATIVE_H, [0.0, 0.0, 0.0, 0.75]);
        draw_img(out, art.main, m, 0.0, 0.0);
        for (keys, i) in [(&TARGET_KEYS, v.range_type), (&ELEMENT_KEYS, v.element)] {
            let key = keys[i.min(4)];
            let (Some(src), Some(btn)) = (select_subrect(key), BUTTONS.iter().find(|b| b.key == key)) else { continue };
            draw_img_crop(out, art.select, m, src, [btn.rect[0], btn.rect[1], src[2], src[3]]);
        }
        if let Some(icons) = art.icons {
            if let Some(src) = spell_icon_rect(icons.w, v.icon) {
                draw_img_crop(out, icons, m, src, BUTTONS[16].rect);
            }
        }
        let plain = Label::default();
        shadow_text(out, font, &self.tip, m, TIP_AT.0, TIP_AT.1, plain);
        for (text, at) in [
            (v.max_spell_points.to_string(), MAX_SP_AT),
            (v.gold.to_string(), MONEY_AT),
            (v.gold_cost.to_string(), GOLD_COST_AT),
            (v.spell_point_cost.to_string(), SP_COST_AT),
        ] {
            shadow_text(out, font, &text, m, at.0, at.1, plain);
        }
        shadow_text(out, font, &v.name, m, NAME_AT.0, NAME_AT.1, Label { shadow_offset: 0.0, ..plain });
        let big = big.unwrap_or(font);
        for (i, name) in v.slots.iter().enumerate() {
            let Some(name) = name else { continue };
            let [px, py, pw, _] = EFFECT_NAME_PANELS[i];
            shadow_text(out, big, name, m, px, py, Label { center_in: Some(pw), shadow_offset: 0.0, ..plain });
        }
        if !self.boxes.done() {
            self.boxes.draw(out, m, font, Some(&art.boxes));
            return m;
        }
        match &mut self.layer {
            Layer::Editor => {
                if let Some(ed) = ed {
                    draw_editor(out, m, ed, art, font);
                }
            }
            Layer::Picker(p) => {
                if let Some(pa) = art.picker {
                    p.draw(out, width, height, pa, font);
                }
            }
            Layer::Alter(_) => {
                let rows = maker_text(HOW_TO_ALTER_SPELL_ID).iter().map(|t| BoxRow::centred(*t)).collect();
                // two buttons' places, drawn as BUTTONS.RCI's Edit (10) and Delete (9)
                let mut b = layout_message_box(font, rows, &[MbButton::Accept, MbButton::Reject]);
                let places: Vec<[f64; 4]> = b.buttons.drain(..).map(|(_, r)| r).collect();
                draw_message_box(out, &art.boxes, m, font, &b, None, DEFAULT_HIGHLIGHT_COLOR);
                for (rec, r) in [10usize, 9].into_iter().zip(&places) {
                    if let Some(a) = art.boxes.buttons.get(rec) {
                        out.push(Quad {
                            tex: Some(a.tex),
                            x: m.ox + r[0] * m.s,
                            y: m.oy + r[1] * m.s,
                            w: r[2] * m.s,
                            h: r[3] * m.s,
                            uv: FULL_UV,
                            color: WHITE,
                        });
                    }
                }
                self.alter_rects = [places[0], places[1]];
            }
            Layer::None => {}
        }
        m
    }
}

/// The effect editor: MASK05I0 over a 0.65 black, each enabled spinner's value centred, the cost, and the
/// description on the parchment in its own rect.
fn draw_editor(out: &mut Quads, m: Metrics, ed: &EditorView, art: &MakerArt, font: &Font) {
    draw_rect(out, m, 0.0, 0.0, NATIVE_W, NATIVE_H, [0.0, 0.0, 0.0, 0.65]);
    draw_img(out, art.editor, m, 0.0, 0.0);
    for (i, (_, cell, comp)) in EDITOR_FIELDS.iter().enumerate() {
        if !ed.enabled(*comp) {
            continue;
        }
        let [vx, vy, vw, _] = spinner_part(*cell, SPINNER_VALUE);
        shadow_text(out, font, &ed.values[i].to_string(), m, vx, vy, Label { center_in: Some(vw), ..Label::default() });
    }
    shadow_text(out, font, &ed.cost.to_string(), m, EDITOR_COST_AT.0, EDITOR_COST_AT.1, Label::default());
    let mut b = layout_message_box(font, ed.description.clone(), &[]);
    let [x, y, w, h] = EDITOR_DESCRIPTION;
    b.x = x;
    b.y = y;
    b.w = w;
    b.h = h;
    b.text_y = y + ((h - b.text_h) / 2.0 + 0.5).floor();
    draw_message_box(out, &art.boxes, m, font, &b, None, DEFAULT_HIGHLIGHT_COLOR);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> MakerView {
        MakerView { slots: [Some("Heal".into()), None, None], icon: 68, ..MakerView::default() }
    }

    #[test]
    fn presses_and_hotkeys() {
        let v = view();
        let mut w = SpellMakerWindow::default();
        assert_eq!(w.click(&v, None, 250.0, 120.0, 0.0), Some(MakerRequest::AddEffect));
        assert_eq!(w.click(&v, None, 280.0, 150.0, 0.0), Some(MakerRequest::Target(2)));
        assert_eq!(w.click(&v, None, 276.0, 82.0, 0.0), Some(MakerRequest::Icon(0)), "the icon wraps past the 69");
        assert_eq!(w.click(&v, None, 100.0, 31.0, 0.0), Some(MakerRequest::AlterSlot(0)));
        assert_eq!(w.click(&v, None, 100.0, 63.0, 0.0), None, "an empty slot does nothing");
        assert_eq!(w.key(&v, "KeyC", crate::shortcuts::m::SHIFT, None), Some(MakerRequest::Target(0)));
        assert_eq!(w.key(&v, "KeyF", crate::shortcuts::m::CTRL, None), Some(MakerRequest::Element(0)));
        assert_eq!(w.key(&v, "KeyB", 0, None), Some(MakerRequest::Buy));
        assert_eq!(w.key(&v, "Escape", 0, None), Some(MakerRequest::Exit));
        assert_eq!(MakerRequest::Buy.ask(&v).unwrap().verb, "buy");
    }

    #[test]
    fn the_tip_follows_the_pointer_and_the_editor_steps_only_enabled_fields() {
        let v = view();
        let mut w = SpellMakerWindow::default();
        w.hover(250.0, 120.0, false);
        assert_eq!(w.tip, "Add effect (KeyA)");
        w.hover(5.0, 5.0, false);
        assert_eq!(w.tip, "");
        w.open_editor();
        let ed = EditorView { magnitude: true, ..EditorView::default() };
        assert_eq!(w.click(&v, Some(&ed), 65.0, 95.0, 0.0), None, "duration is off for this effect");
        assert_eq!(w.click(&v, Some(&ed), 65.0, 134.0 + 12.0, 0.0), Some(MakerRequest::Step("magnitudeBaseLow", -1)));
        assert_eq!(w.click(&v, Some(&ed), 282.0, 95.0, 0.0), Some(MakerRequest::CloseEditor));
        assert_eq!(w.layer, Layer::None);
    }
}
