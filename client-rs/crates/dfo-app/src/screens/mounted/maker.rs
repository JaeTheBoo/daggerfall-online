//! The spell maker's own law on the client (src/ui/spell/spellMakerWindow.js over src/systems/spell/spellMaker.js,
//! ported in dfo-magic): the slots, the pickers, the editor's spinners, the costs and the spell points. Only the
//! purchase leaves: the realm's `spellMake` act (spellActs.js), which judges the spell again.

use dfo_intent::{Intent, Player};
use dfo_magic::maker::{self as law, MakerEffect, Slot};
use dfo_ui_panes::spellmaker::{EditorView, MakerRequest, MakerView, SpellMakerWindow, EDITOR_FIELDS, MAX_EFFECTS};
use dfo_ui_panes::spellmaker::{HOW_TO_ALTER_SPELL_ID, NO_MORE_THAN_3_EFFECTS_ID};
use serde_json::json;

/// The open picker: the groups, or one group's effects (indices into `maker_effects`).
enum Picking {
    Groups(Vec<String>),
    Subs(Vec<usize>),
}

/// The maker's state (`_reset`: SetDefaults).
pub struct Maker {
    slots: [Option<(usize, Slot)>; MAX_EFFECTS],
    targets: u8,
    elements: u8,
    edit: Option<usize>,
    picking: Option<Picking>,
    /// The sheet the costs read: the purse, the spell points and the schools' skills.
    me: Player,
    /// The caster's most spell points (the HUD's magicka, `entity.maxMagicka`).
    pub max_sp: i64,
    /// The hall's chapter band on the price and the hall's word (worldModes.js makerFactor, hallKeyOf), and the spells
    /// the realm has made this sitting, as the maker's door rows carry them.
    factor: f64,
    hall: String,
    made: Option<u32>,
}

impl Default for Maker {
    fn default() -> Self {
        let mut m = Maker {
            slots: Default::default(),
            targets: law::TARGET_FLAGS_ALL,
            elements: law::ELEMENT_FLAGS_MAGIC_ONLY,
            edit: None,
            picking: None,
            me: Player::default(),
            max_sp: 0,
            factor: 1.0,
            hall: String::new(),
            made: None,
        };
        m.allowed(&mut MakerView::default());
        m
    }
}

/// spellEffects.js spellMakerGroups: the craftable groups, sorted.
fn groups() -> Vec<String> {
    let mut g: Vec<String> = law::maker_effects().iter().filter(|e| e.craftable).map(|e| e.group.clone()).collect();
    g.sort();
    g.dedup();
    g
}

/// spellEffects.js spellMakerSubgroups.
fn subgroups(group: &str) -> Vec<usize> {
    let all = law::maker_effects();
    let mut v: Vec<usize> = (0..all.len()).filter(|&i| all[i].craftable && all[i].group == group).collect();
    v.sort_by(|a, b| all[*a].subgroup.cmp(&all[*b].subgroup));
    v
}

/// A school's skill on the player's sheet (FormulaHelper's live skill), by DFU's skill id.
fn skill_of(p: &Player) -> impl Fn(usize) -> f64 + '_ {
    move |i| {
        let name = dfo_sheet::skills::SKILL_NAMES_EN.get(i).copied().unwrap_or("");
        p.skills.iter().find(|s| s.name == name).map_or(0.0, |s| f64::from(s.value))
    }
}

impl Maker {
    fn effect(&self, slot: usize) -> Option<&'static MakerEffect> {
        self.slots[slot].as_ref().and_then(|(i, _)| law::maker_effects().get(*i))
    }

    /// The slot the editor works on, if one.
    pub fn editing(&self) -> Option<usize> {
        self.edit
    }

    /// Whether target or element `i` is allowed for the effects set (`allowedTargets`, `allowedElements`).
    pub fn allows(&self, element: bool, i: usize) -> bool {
        let flags = if element { self.elements } else { self.targets };
        flags & law::flag_of_index(i as u8) != 0
    }

    fn law_slots(&self) -> Vec<Option<Slot>> {
        self.slots.iter().map(|s| s.as_ref().map(|(_, s)| s.clone())).collect()
    }

    fn spell(&self, v: &MakerView) -> dfo_magic::record::SpellRecord {
        let mut mint = law::CustomIndexMint::default();
        let (r, e) = (v.range_type as f64, v.element as f64);
        law::build_custom_spell(&self.law_slots(), r, e, &v.name, f64::from(v.icon), Some(-1.0), &mut mint)
    }

    /// `_updateAllowedButtons`, then `_updateSpellCosts`.
    fn allowed(&mut self, v: &mut MakerView) {
        let keys: Vec<Option<(i64, i64)>> =
            (0..MAX_EFFECTS).map(|i| self.effect(i).map(|e| (e.kind, e.sub_type))).collect();
        let a = law::update_allowed_buttons(&keys);
        (self.targets, self.elements) = (a.targets, a.elements);
        if a.forced {
            v.range_type = 0;
            v.element = 4;
        } else {
            v.range_type = usize::from(law::enforce_selected(v.range_type as u8, a.targets));
            v.element = usize::from(law::enforce_selected(v.element as u8, a.elements));
        }
    }

    /// The door's rows: the band, the hall and the spells made. A count that moved is a yes to the last purchase:
    /// the inscribed box, then SetDefaults (spellMakerWindow.js _buy's answer).
    pub fn rows(&mut self, w: &mut SpellMakerWindow, v: &mut MakerView, p: Option<&Player>) {
        let Some(rows) = p.map(|p| &p.door_rows) else { return };
        self.factor = rows.first().and_then(|f| f.parse().ok()).filter(|f: &f64| *f > 0.0).unwrap_or(1.0);
        self.hall = rows.get(1).cloned().unwrap_or_default();
        let made = rows.get(2).and_then(|m| m.parse::<u32>().ok());
        if let (Some(was), Some(now)) = (self.made, made) {
            if now > was {
                w.say(law::SPELL_INSCRIBED_ID, vec![]);
                let (max_sp, factor, hall) = (self.max_sp, self.factor, std::mem::take(&mut self.hall));
                *self = Maker { max_sp, factor, hall, ..Maker::default() };
                *v = MakerView::default();
            }
        }
        self.made = made.or(self.made);
        self.view(v, p);
    }

    /// `_updateSpellCosts` and the labels, over the player's sheet.
    pub fn view(&mut self, v: &mut MakerView, p: Option<&Player>) {
        if let Some(p) = p {
            self.me = Player { gold: p.gold, skills: p.skills.clone(), ..Player::default() };
        }
        let p = &self.me;
        v.slots = std::array::from_fn(|i| self.effect(i).map(|e| e.name.clone()));
        v.gold = p.gold;
        v.max_spell_points = self.max_sp;
        if self.slots.iter().all(Option::is_none) {
            (v.gold_cost, v.spell_point_cost) = (0, 0);
            return;
        }
        let c = dfo_magic::cost::calculate_cast_cost(&self.spell(v), &skill_of(p), true);
        v.gold_cost = dfo_magic::prices::maker_price(c.gold, self.factor) as i64;
        v.spell_point_cost = c.sp as i64;
    }

    /// The editor's spinners and cost for the slot being edited.
    pub fn editor(&self) -> Option<EditorView> {
        let i = self.edit?;
        let (_, s) = self.slots[i].as_ref()?;
        let e = self.effect(i)?;
        let st = law::build_custom_spell(
            &[Some(s.clone())],
            0.0,
            4.0,
            "",
            0.0,
            Some(-1.0),
            &mut law::CustomIndexMint::default(),
        );
        let first = st.effects.first().cloned().unwrap_or_default();
        let values = std::array::from_fn(|k| first.setting(EDITOR_FIELDS[k].0).unwrap_or(1.0) as i64);
        let cost = law::edited_effect_cost(Some(s), &skill_of(&self.me), true).gold as i64;
        Some(EditorView {
            duration: e.duration,
            chance: e.chance,
            magnitude: e.magnitude,
            values,
            cost,
            description: Vec::new(),
        })
    }

    fn add_slot(&mut self, w: &mut SpellMakerWindow, v: &mut MakerView, i: usize) {
        let Some(free) = self.slots.iter().position(Option::is_none) else { return };
        let e = &law::maker_effects()[i];
        let slot = Slot { kind: Some(e.kind as f64), sub_type: Some(e.sub_type as f64), settings: Vec::new() };
        self.slots[free] = Some((i, slot));
        self.allowed(v);
        self.edit = Some(free);
        w.open_editor();
    }

    /// One press of the window, answered here; the purchase is the one request that leaves.
    pub fn press(&mut self, r: &MakerRequest, w: &mut SpellMakerWindow, v: &mut MakerView) -> Option<Intent> {
        use dfo_ui_panes::listpicker::PickerAnswer;
        match r {
            MakerRequest::AddEffect if self.slots.iter().all(Option::is_some) => {
                w.say(NO_MORE_THAN_3_EFFECTS_ID, vec![])
            }
            MakerRequest::AddEffect => {
                let g = groups();
                w.open_picker(g.clone());
                self.picking = Some(Picking::Groups(g));
            }
            MakerRequest::Picked(PickerAnswer::Pick(i)) => match self.picking.take() {
                Some(Picking::Groups(g)) => {
                    let subs = g.get(*i).map(|g| subgroups(g)).unwrap_or_default();
                    let all = law::maker_effects();
                    if subs.len() == 1 && all[subs[0]].subgroup.is_empty() {
                        self.add_slot(w, v, subs[0]);
                    } else if !subs.is_empty() {
                        w.open_picker(subs.iter().map(|&s| all[s].subgroup.clone()).collect());
                        self.picking = Some(Picking::Subs(subs));
                    }
                }
                Some(Picking::Subs(s)) => {
                    if let Some(&e) = s.get(*i) {
                        self.add_slot(w, v, e);
                    }
                }
                None => {}
            },
            // the subgroup picker's Escape goes back to the groups
            MakerRequest::Picked(PickerAnswer::Cancel) => {
                if let Some(Picking::Subs(_)) = self.picking.take() {
                    let g = groups();
                    w.open_picker(g.clone());
                    self.picking = Some(Picking::Groups(g));
                }
            }
            MakerRequest::AlterSlot(s) if self.slots[*s].is_some() => {
                self.edit = Some(*s);
                w.ask_alter(*s);
                let _ = HOW_TO_ALTER_SPELL_ID;
            }
            MakerRequest::EditSlot(s) => {
                self.edit = Some(*s);
                w.open_editor();
            }
            MakerRequest::DeleteSlot(s) => {
                self.slots[*s] = None;
                self.edit = None;
                self.allowed(v);
            }
            MakerRequest::Target(i) if self.targets & law::flag_of_index(*i as u8) != 0 => v.range_type = *i,
            MakerRequest::Element(i) if self.elements & law::flag_of_index(*i as u8) != 0 => v.element = *i,
            MakerRequest::Icon(i) => v.icon = *i,
            MakerRequest::Name(n) => v.name = n.clone(),
            MakerRequest::Step(field, d) => {
                let i = self.edit?;
                let e = self.effect(i).map(|e| (e.kind, e.sub_type));
                let (_, s) = self.slots[i].as_mut()?;
                let mut st = law::blank_effect_settings();
                for (k, x) in &s.settings {
                    st.set_setting(k, *x);
                }
                let st = law::step_setting(&st, field, f64::from(*d), e);
                s.settings = dfo_magic::record::SETTING_KEYS
                    .iter()
                    .filter_map(|k| st.setting(k).map(|x| ((*k).to_string(), x)))
                    .collect();
            }
            MakerRequest::CloseEditor => {
                self.edit = None;
                self.allowed(v);
            }
            MakerRequest::New => {
                let icon = v.icon;
                *self = Maker::default();
                *v = MakerView { icon, ..MakerView::default() };
                self.allowed(v);
            }
            MakerRequest::Buy => return self.buy(w, v),
            MakerRequest::Exit => return Some(crate::panels::ask_named("spellmaker", "Exit", Vec::new())),
            _ => {}
        }
        None
    }

    /// `_buy`: the ladder in DFU's order, then the realm's `spellMake`.
    // shortcut: the spellbook rung is the act's to refuse (the client's items carry no template); upgrade with them
    fn buy(&mut self, w: &mut SpellMakerWindow, v: &MakerView) -> Option<Intent> {
        let kinds: Vec<Option<f64>> = self.slots.iter().map(|s| s.as_ref().and_then(|(_, s)| s.kind)).collect();
        match law::validate_spell_purchase(true, &kinds, v.gold as f64, v.gold_cost as f64, Some(&v.name)) {
            law::Purchase::Ok => {}
            law::Purchase::Refused(id) => {
                w.say(id, vec![]);
                return None;
            }
            law::Purchase::NoEffects => {
                w.say(0, vec![dfo_ui::msgbox::BoxRow::centred(law::NO_EFFECTS_TEXT)]);
                return None;
            }
        }
        let spell = self.spell(v);
        let rows: Vec<Vec<f64>> = spell
            .effects
            .iter()
            .filter(|e| e.kind >= 0.0)
            .map(|e| {
                let mut r = vec![e.kind, e.sub_type];
                r.extend(dfo_magic::record::SETTING_KEYS.iter().map(|k| e.setting(k).unwrap_or(1.0)));
                r
            })
            .collect();
        let mut a = json!({ "e": rows, "r": v.range_type, "l": v.element, "m": v.name.trim(), "c": spell.icon, "f": self.factor });
        if !self.hall.is_empty() && self.hall.len() <= 24 && self.hall.chars().all(|c| c.is_ascii_alphabetic()) {
            a["g"] = json!(self.hall);
        }
        Some(crate::panels::ask_named(dfo_net::realm_acts::REALM_ACT_SCREEN, "spellMake", vec![a.to_string()]))
    }
}

impl Maker {
    /// A purchase made through the window's own presses: the first group's first effect, named `name`.
    #[cfg(test)]
    pub fn local_buy(&mut self, w: &mut SpellMakerWindow, v: &mut MakerView, p: Option<&Player>, name: &str) -> Intent {
        use dfo_ui_panes::listpicker::PickerAnswer;
        self.press(&MakerRequest::AddEffect, w, v);
        self.press(&MakerRequest::Picked(PickerAnswer::Pick(0)), w, v);
        if self.slots[0].is_none() {
            self.press(&MakerRequest::Picked(PickerAnswer::Pick(0)), w, v);
        }
        self.press(&MakerRequest::CloseEditor, w, v);
        v.name = name.into();
        self.view(v, p);
        self.press(&MakerRequest::Buy, w, v).expect("the maker's ladder passed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_effect_fills_a_slot_and_prices_the_spell() {
        let (mut m, mut w, mut v) = (Maker::default(), SpellMakerWindow::default(), MakerView::default());
        m.press(&MakerRequest::AddEffect, &mut w, &mut v);
        let Some(Picking::Groups(g)) = &m.picking else { panic!("the groups open") };
        let at = g.iter().position(|g| subgroups(g).len() > 1).expect("a group with subgroups");
        use dfo_ui_panes::listpicker::PickerAnswer;
        m.press(&MakerRequest::Picked(PickerAnswer::Pick(at)), &mut w, &mut v);
        m.press(&MakerRequest::Picked(PickerAnswer::Pick(0)), &mut w, &mut v);
        assert!(m.slots[0].is_some());
        m.view(&mut v, None);
        assert!(v.slots[0].is_some());
        assert!(v.spell_point_cost >= 5, "the casting floor");
        assert!(m.editor().is_some());
        v.name = "Bolt".into();
        v.gold = 1_000_000;
        let i = m.press(&MakerRequest::Buy, &mut w, &mut v);
        assert!(matches!(i, Some(Intent::Ui(a)) if a.verb == "spellMake"));
        let mut p = Player { door_rows: vec!["0.8".into(), "MagesGuild".into(), "0".into()], ..Player::default() };
        m.rows(&mut w, &mut v, Some(&p));
        assert_eq!(m.factor, 0.8);
        p.door_rows[2] = "1".into();
        m.rows(&mut w, &mut v, Some(&p));
        assert!(m.slots.iter().all(Option::is_none), "a made spell resets the maker");
    }
}
