//! The spell maker under the Enhanced skins (src/ui/enhanced/enhancedPort.js over enhancedPorts.js `spellMaker`,
//! `spellEditorView` and `iconPickerView`): the classic window's law (screens/mounted/maker.rs) kept whole, its
//! pickers, name box, alter question and boxes shown as the ported window's faces. Only the purchase leaves.

use dfo_intent::Player;
use dfo_ui_enhanced::talk::picker::{PickerData, PickerRequest};
use dfo_ui_enhanced::talk::port::{Block, PortButton, PortSize, PortView};
use dfo_ui_enhanced::talk::ports::{self, SpellEditor, SpellMakerState};
use dfo_ui_panes::listpicker::PickerAnswer;
use dfo_ui_panes::spellmaker::{
    Component, Layer, MakerRequest, MakerView, SpellMakerWindow, BUTTONS, EDITOR_FIELDS, ELEMENT_KEYS, MAX_SPELL_NAME,
    SPELL_ICON_COUNT, TARGET_KEYS,
};

use super::Out;
use crate::screens::mounted::maker::Maker;
use crate::screens::mounted::widgets::SPELLMAKER_DOOR;

/// The maker as the ported window holds it, with the name being typed and whether the icon grid is up.
pub struct SpellPort {
    w: Box<SpellMakerWindow>,
    v: MakerView,
    m: Box<Maker>,
    naming: Option<String>,
    icons: bool,
}

/// What the window shows now: a port face, or the effect picker.
pub enum Face {
    Port(PortView),
    Pick(PickerData),
}

fn tip(key: &str) -> String {
    BUTTONS.iter().find(|b| b.key == key).map_or_else(String::new, |b| b.tip.to_string())
}

fn notice(rows: Vec<String>, blocks: Vec<Block>, foot: Vec<PortButton>) -> PortView {
    let mut all = vec![Block::Text { rows, center: true }];
    all.extend(blocks);
    PortView {
        kind: "spellmaker".into(),
        title: "Spellmaker".into(),
        sub: String::new(),
        size: PortSize::Narrow,
        blocks: all,
        foot,
    }
}

impl SpellPort {
    pub fn new((w, v, m): (Box<SpellMakerWindow>, MakerView, Box<Maker>)) -> SpellPort {
        SpellPort { w, v, m, naming: None, icons: false }
    }

    /// The face on top: a box first, then the name field, the picker, the alter question, the editor, the icons.
    pub fn face(&self) -> Face {
        if let Some(b) = self.w.boxes.top() {
            let rows = b.rows.iter().map(|r| r.text.clone()).collect();
            return Face::Port(notice(rows, Vec::new(), vec![PortButton::new("OK", "boxOk").primary(true)]));
        }
        if let Some(name) = &self.naming {
            let field = Block::Field {
                label: Some("Enter spell name".into()),
                value: name.clone(),
                active: true,
                placeholder: String::new(),
                button: None,
            };
            let foot = vec![
                PortButton::new("Name", "nameOk").key("Enter").primary(true),
                PortButton::new("Cancel", "nameCancel"),
            ];
            return Face::Port(notice(Vec::new(), vec![field], foot));
        }
        match &self.w.layer {
            Layer::Picker(lp) => {
                return Face::Pick(PickerData {
                    items: lp.items.clone(),
                    selected: lp.selected as i32,
                    allow_cancel: true,
                    first: 0,
                })
            }
            Layer::Alter(_) => {
                let foot =
                    vec![PortButton::new("Edit", "alterEdit").primary(true), PortButton::new("Delete", "alterDelete")];
                return Face::Port(notice(vec!["How would you like to alter the spell?".into()], Vec::new(), foot));
            }
            _ => {}
        }
        Face::Port(ports::spell_maker(&self.state()))
    }

    fn state(&self) -> SpellMakerState {
        let v = &self.v;
        let editor = (self.w.layer == Layer::Editor).then(|| self.m.editor()).flatten().map(|e| {
            let on = |c: Component| match c {
                Component::Duration => e.duration,
                Component::Chance => e.chance,
                Component::Magnitude => e.magnitude,
            };
            SpellEditor {
                effect: self.m.editing().and_then(|i| v.slots[i].clone()),
                description: e.description.iter().map(|r| r.text.clone()).collect(),
                fields: EDITOR_FIELDS
                    .iter()
                    .zip(e.values)
                    .map(|((k, _, c), x)| (k.to_string(), x as i32, on(*c)))
                    .collect(),
                cost: e.cost.to_string(),
            }
        });
        // shortcut: the icons are their numbers, no SPELLICONS picture; upgrade when the panel uploads the sheet
        SpellMakerState {
            gold: v.gold.to_string(),
            gold_cost: v.gold_cost.to_string(),
            sp_cost: v.spell_point_cost.to_string(),
            max_sp: v.max_spell_points.to_string(),
            slots: v.slots.clone(),
            full: v.slots.iter().all(Option::is_some),
            name: v.name.clone(),
            targets: TARGET_KEYS.iter().enumerate().map(|(i, k)| (tip(k), self.m.allows(false, i))).collect(),
            range_type: v.range_type,
            elements: ELEMENT_KEYS.iter().enumerate().map(|(i, k)| (tip(k), self.m.allows(true, i))).collect(),
            element: v.element,
            icon: None,
            icon_index: v.icon.max(0) as usize,
            editor,
            picker: self.icons.then(|| vec![None; SPELL_ICON_COUNT as usize]),
        }
    }

    fn press(&mut self, r: MakerRequest, p: &Player) -> Out {
        let out = self.m.press(&r, &mut self.w, &mut self.v);
        self.m.view(&mut self.v, Some(p));
        match out {
            Some(i) if matches!(r, MakerRequest::Exit) => Out::SendClose(i),
            Some(i) => Out::Send(i),
            None => Out::None,
        }
    }

    /// A press on a port face, as spellMakerWindow.js answers the button it stands for.
    pub fn act(&mut self, a: &str, p: &Player) -> Out {
        let n = |s: &str| s.parse::<usize>().ok();
        let r = match (a, a.split_once(':')) {
            ("boxOk", _) => {
                let id = self.w.boxes.top().map_or(0, |b| b.id);
                self.w.boxes.advance(Vec::new());
                MakerRequest::Dismissed(id)
            }
            ("nameOk", _) => MakerRequest::Name(self.naming.take().unwrap_or_default()),
            ("nameCancel", _) => {
                self.naming = None;
                return Out::None;
            }
            ("nameSpell", _) => {
                self.naming = Some(self.v.name.clone());
                return Out::None;
            }
            ("alterEdit" | "alterDelete", _) => {
                let Layer::Alter(s) = self.w.layer else { return Out::None };
                self.w.layer = Layer::None;
                if a == "alterEdit" {
                    MakerRequest::EditSlot(s)
                } else {
                    MakerRequest::DeleteSlot(s)
                }
            }
            ("editorExit", _) => {
                self.w.layer = Layer::None;
                MakerRequest::CloseEditor
            }
            ("selectIcon", _) => {
                self.icons = true;
                return Out::None;
            }
            ("iconCancel", _) => {
                self.icons = false;
                return Out::None;
            }
            ("previousIcon", _) => MakerRequest::Icon((self.v.icon - 1).rem_euclid(SPELL_ICON_COUNT)),
            ("nextIcon", _) => MakerRequest::Icon((self.v.icon + 1) % SPELL_ICON_COUNT),
            ("addEffect", _) => MakerRequest::AddEffect,
            ("buySpell", _) => MakerRequest::Buy,
            ("newSpell", _) => MakerRequest::New,
            ("exit", _) => MakerRequest::Exit,
            (_, Some(("icon", i))) => {
                self.icons = false;
                MakerRequest::Icon(i.parse().unwrap_or(0))
            }
            (_, Some(("effect", i))) => match n(i) {
                Some(i) => MakerRequest::AlterSlot(i),
                None => return Out::None,
            },
            (_, Some(("target", i))) => match n(i) {
                Some(i) => MakerRequest::Target(i),
                None => return Out::None,
            },
            (_, Some(("element", i))) => match n(i) {
                Some(i) => MakerRequest::Element(i),
                None => return Out::None,
            },
            (_, Some((dir @ ("down" | "up"), f))) => match EDITOR_FIELDS.iter().find(|(k, ..)| *k == f) {
                Some((k, ..)) => MakerRequest::Step(k, if dir == "up" { 1 } else { -1 }),
                None => return Out::None,
            },
            _ => return Out::None,
        };
        self.press(r, p)
    }

    /// A press on the effect picker; its cancel goes back a level as the classic picker's does.
    pub fn pick(&mut self, r: PickerRequest, p: &Player) -> Out {
        let a = match r {
            PickerRequest::Select(i) => {
                if let Layer::Picker(lp) = &mut self.w.layer {
                    lp.selected = i;
                }
                return Out::None;
            }
            PickerRequest::Pick(i) => PickerAnswer::Pick(i),
            PickerRequest::Cancel => PickerAnswer::Cancel,
        };
        self.w.layer = Layer::None;
        self.press(MakerRequest::Picked(a), p)
    }

    /// The name field's typing (DaggerfallInputMessageBox, 30 characters); None when no field is up.
    pub fn key(&mut self, code: &str, ch: Option<char>, p: &Player) -> Option<Out> {
        let name = self.naming.as_mut()?;
        match (code, ch) {
            ("Enter" | "NumpadEnter", _) => return Some(self.act("nameOk", p)),
            ("Escape", _) => self.naming = None,
            ("Backspace", _) => {
                name.pop();
            }
            (_, Some(c)) if !c.is_control() && name.chars().count() < MAX_SPELL_NAME => name.push(c),
            _ => {}
        }
        Some(Out::None)
    }

    /// Escape: the top face shuts, the maker itself last.
    pub fn escape(&mut self, p: &Player) -> Out {
        if self.w.boxes.top().is_some() {
            return self.act("boxOk", p);
        }
        if self.icons {
            return self.act("iconCancel", p);
        }
        match self.w.layer {
            Layer::Picker(_) => self.pick(PickerRequest::Cancel, p),
            Layer::Alter(_) => {
                self.w.layer = Layer::None;
                Out::None
            }
            Layer::Editor => self.act("editorExit", p),
            Layer::None => self.act("exit", p),
        }
    }

    /// The door's rows and the caster's spell points each frame; false once the maker's door has shut.
    pub fn tick(&mut self, p: &Player, most_sp: f32) -> bool {
        self.m.max_sp = most_sp as i64;
        self.m.rows(&mut self.w, &mut self.v, Some(p));
        p.door.as_deref() == Some(SPELLMAKER_DOOR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_port_picks_edits_names_and_buys_through_the_maker() {
        let p = Player { gold: 1_000_000, ..Player::default() };
        let mut sp = SpellPort::new(Default::default());
        assert!(matches!(sp.act("addEffect", &p), Out::None));
        assert!(matches!(sp.face(), Face::Pick(_)), "the groups open");
        sp.pick(PickerRequest::Pick(0), &p);
        if matches!(sp.face(), Face::Pick(_)) {
            sp.pick(PickerRequest::Pick(0), &p);
        }
        let Face::Port(v) = sp.face() else { panic!("the editor") };
        assert_eq!(v.foot[0].act.as_deref(), Some("editorExit"));
        sp.act("editorExit", &p);
        sp.act("nameSpell", &p);
        for ch in "Ember".chars() {
            sp.key("KeyX", Some(ch), &p);
        }
        sp.key("Enter", None, &p);
        assert_eq!(sp.v.name, "Ember");
        match sp.act("buySpell", &p) {
            Out::Send(i) => assert!(format!("{i:?}").contains("spellMake")),
            _ => panic!("the purchase leaves as spellMake"),
        }
    }
}
