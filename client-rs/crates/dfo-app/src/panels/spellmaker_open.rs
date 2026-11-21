//! The spell maker (src/ui/spell/spellMakerWindow.js createSpellMakerWindow) as a window: dfo-ui-panes'
//! [`SpellMakerWindow`] draws it and reads its presses (its name box and list pickers), dfo-magic's maker law
//! (src/systems/spell/spellMaker.js) answers them, and Buy sends the realm's `spellMake` act as an intent.

use dfo_intent::{Intent, Player};
use dfo_magic::cost::calculate_cast_cost;
use dfo_magic::maker::{
    blank_effect_settings, enforce_selected, flag_of_index, step_setting, update_allowed_buttons, MakerEffect,
    Purchase, Settings, NO_EFFECTS_TEXT,
};
use dfo_magic::prices::maker_price;
use dfo_magic::record::{SpellRecord, SETTING_KEYS};
use dfo_rulesf::systems::spell::spell_effects::{spell_maker_groups, spell_maker_subgroups};
use dfo_scenerules::ui::top::spell_maker_window::{SheetSlot, SpellSheet};
use dfo_ui::image::load_img_art;
use dfo_ui::msgbox::{BoxRow, MsgBoxArt};
use dfo_ui::Quads;
use dfo_ui_panes::listpicker::PickerAnswer;
use dfo_ui_panes::shortcuts::m;
use dfo_ui_panes::spellmaker::{
    EditorView, MakerArt, MakerRequest, MakerView, SpellMakerWindow, EDITOR_FIELDS, EDITOR_IMG, MAIN_IMG, MAX_EFFECTS,
    NO_MORE_THAN_3_EFFECTS_ID, SELECT_IMG,
};

use super::{arena2_palette, arena2_read, ask, Out, PCtx, PEv, Panel, PanelId, TexId, UiImage};

/// The box id the window's own refusal lines use (no TEXT.RSC record).
const OWN_LINE: u32 = 0;

/// The magic schools' skills by DFSkills id (cost.rs `skill_of`), as the sheet names them.
const SCHOOLS: [(usize, &str); 6] = [
    (22, "Destruction"),
    (23, "Restoration"),
    (24, "Illusion"),
    (25, "Alteration"),
    (26, "Thaumaturgy"),
    (27, "Mysticism"),
];

/// One chosen effect: its maker row and its eleven settings.
#[derive(Clone)]
struct Chosen {
    effect: &'static MakerEffect,
    settings: Settings,
}

/// Which list the open picker holds.
#[derive(Clone, Copy, PartialEq)]
enum Picking {
    Group,
    Sub(usize),
}

pub struct SpellMaker {
    win: SpellMakerWindow,
    slots: [Option<Chosen>; MAX_EFFECTS],
    range: u8,
    element: u8,
    icon: i32,
    name: String,
    picking: Option<Picking>,
    editing: Option<usize>,
    art: Option<MakerArt>,
    tried: bool,
    /// The last icon pick taken from the feed (its count).
    icon_seen: Option<u32>,
}

pub fn make() -> SpellMaker {
    SpellMaker {
        win: SpellMakerWindow::default(),
        slots: Default::default(),
        range: dfo_magic::maker::DEFAULT_TARGET_INDEX,
        element: dfo_magic::maker::DEFAULT_ELEMENT_INDEX,
        icon: dfo_magic::maker::DEFAULT_SPELL_ICON as i32,
        name: String::new(),
        picking: None,
        editing: None,
        art: None,
        tried: false,
        icon_seen: None,
    }
}

fn skill_of(p: &Player) -> impl Fn(usize) -> f64 + '_ {
    move |id| {
        let name = SCHOOLS.iter().find(|(i, _)| *i == id).map_or("", |(_, n)| *n);
        p.skills.iter().find(|s| s.name == name).map_or(0.0, |s| f64::from(s.value))
    }
}

impl SpellMaker {
    fn keys(&self) -> Vec<Option<(i64, i64)>> {
        self.slots.iter().map(|s| s.as_ref().map(|c| (c.effect.kind, c.effect.sub_type))).collect()
    }

    /// spellMakerWindow.js `_spell`: the record the slots make (its cost read online).
    fn spell(&self) -> SpellRecord {
        let mut effects: Vec<_> = self.slots.iter().flatten().map(|c| c.settings.clone()).collect();
        while effects.len() < MAX_EFFECTS {
            effects.push(dfo_magic::record::SpellEffect::empty());
        }
        SpellRecord {
            effects,
            range_type: f64::from(self.range),
            element: f64::from(self.element),
            icon: f64::from(self.icon),
            name: self.name.clone(),
            custom: true,
            ..SpellRecord::default()
        }
    }

    /// `updateCosts`: (gold price, spell points).
    // CLIENT-DECIDES: the price shown uses the hall factor 1; the realm's act charges its own.
    // dfo-scenerules SpellSheet::costs holds DFU's empty-sheet quirk (no slot: 0 and 0, not the casting floor).
    fn costs(&self, p: &Player) -> (i64, i64) {
        let (g, sp) = self.sheet().costs(|| {
            let c = calculate_cast_cost(&self.spell(), &skill_of(p), true);
            (maker_price(c.gold, 1.0), c.sp)
        });
        (g as i64, sp as i64)
    }

    /// The window's sheet as dfo-scenerules' spell_maker_window law reads it (spellMakerWindow.js `_sheet`).
    fn sheet(&self) -> SpellSheet {
        let mut s = SpellSheet::default();
        for (i, c) in self.slots.iter().enumerate().take(s.slots.len()) {
            s.slots[i] =
                c.as_ref().map(|c| SheetSlot { kind: c.effect.kind, sub_type: c.effect.sub_type, key: String::new() });
        }
        s.update_allowed();
        (s.range_type, s.element, s.icon, s.name) =
            (self.range as u8, self.element as u8, f64::from(self.icon), self.name.clone());
        s
    }

    /// `updateAllowedButtons` with the selection held to what is allowed.
    fn enforce(&mut self) {
        let a = update_allowed_buttons(&self.keys());
        if a.forced {
            self.range = dfo_magic::maker::DEFAULT_TARGET_INDEX;
            self.element = dfo_magic::maker::DEFAULT_ELEMENT_INDEX;
        } else {
            self.range = enforce_selected(self.range, a.targets);
            self.element = enforce_selected(self.element, a.elements);
        }
    }

    /// The window's numbers; `max_sp` is the world's magicka maximum (spellMakerWindow.js `maxSpellPoints`).
    fn view(&self, p: &Player, max_sp: i64) -> MakerView {
        let (gold_cost, spell_point_cost) = self.costs(p);
        MakerView {
            slots: std::array::from_fn(|i| self.slots[i].as_ref().map(|c| c.effect.name.clone())),
            range_type: usize::from(self.range),
            element: usize::from(self.element),
            icon: self.icon,
            max_spell_points: max_sp,
            gold: p.gold,
            gold_cost,
            spell_point_cost,
            name: self.name.clone(),
        }
    }

    fn editor(&self, p: &Player) -> Option<EditorView> {
        let c = self.slots[self.editing?].as_ref()?;
        let cost = dfo_magic::cost::effect_cost(&c.settings, &skill_of(p), true);
        Some(EditorView {
            duration: c.effect.duration,
            chance: c.effect.chance,
            magnitude: c.effect.magnitude,
            values: std::array::from_fn(|i| c.settings.setting(EDITOR_FIELDS[i].0).unwrap_or(1.0) as i64),
            cost: cost.gold as i64,
            description: vec![BoxRow::centred(c.effect.name.clone())],
        })
    }

    fn say(&mut self, text: &str) {
        self.win.say(OWN_LINE, vec![BoxRow::centred(text)]);
    }

    /// The icon picker's pick for the maker (open_doors puts it on the feed, counted so each is taken once).
    fn take_icon(&mut self, c: &PCtx) {
        if let Some((n, icon)) = c.feed.maker_icon {
            if self.icon_seen != Some(n) {
                self.icon_seen = Some(n);
                self.icon = icon;
            }
        }
    }

    /// The law's answer to one press (spellMakerWindow.js's handlers).
    fn law(&mut self, r: MakerRequest, p: &Player) -> Out {
        match r {
            // AddEffectButton_OnMouseClick
            MakerRequest::AddEffect => match self.slots.iter().position(Option::is_none) {
                None => self.win.say(NO_MORE_THAN_3_EFFECTS_ID, Vec::new()),
                Some(_) => {
                    self.picking = Some(Picking::Group);
                    self.win.open_picker(spell_maker_groups().into_iter().map(String::from).collect());
                }
            },
            MakerRequest::Picked(PickerAnswer::Cancel) => self.picking = None,
            MakerRequest::Picked(PickerAnswer::Pick(i)) => match self.picking.take() {
                Some(Picking::Group) => {
                    let g = spell_maker_groups()[i];
                    let subs = spell_maker_subgroups(g);
                    // a group of one row adds it at once (AddEffectGroupListBox_OnUseSelectedItem)
                    if subs.len() == 1 {
                        self.add(subs[0]);
                    } else {
                        self.picking = Some(Picking::Sub(i));
                        self.win.open_picker(subs.iter().map(|e| e.subgroup.clone()).collect());
                    }
                }
                Some(Picking::Sub(g)) => {
                    if let Some(e) = spell_maker_subgroups(spell_maker_groups()[g]).get(i) {
                        self.add(e);
                    }
                }
                None => {}
            },
            MakerRequest::AlterSlot(i) => self.win.ask_alter(i),
            MakerRequest::EditSlot(i) => {
                self.editing = Some(i);
                self.win.open_editor();
            }
            MakerRequest::DeleteSlot(i) => {
                self.slots[i] = None;
                self.enforce();
            }
            MakerRequest::Target(t) | MakerRequest::Element(t) if t > 4 => {}
            MakerRequest::Target(t) => {
                let a = update_allowed_buttons(&self.keys());
                if a.targets & flag_of_index(t as u8) != 0 {
                    self.range = t as u8;
                }
            }
            MakerRequest::Element(e) => {
                let a = update_allowed_buttons(&self.keys());
                if a.elements & flag_of_index(e as u8) != 0 {
                    self.element = e as u8;
                }
            }
            MakerRequest::Icon(i) => self.icon = i,
            // SelectIconButton_OnMouseClick: the icon picker over the maker; its pick comes back through
            // open_doors (feed.maker_icon)
            MakerRequest::SelectIcon => return Out::Open(PanelId::IconPicker),
            MakerRequest::Name(s) => self.name = s.chars().take(dfo_magic::maker::MAX_SPELL_NAME).collect(),
            MakerRequest::Step(field, d) => {
                if let Some(c) = self.editing.and_then(|i| self.slots[i].as_mut()) {
                    let key = Some((c.effect.kind, c.effect.sub_type));
                    c.settings = step_setting(&c.settings, field, f64::from(d), key);
                }
            }
            MakerRequest::CloseEditor => self.editing = None,
            MakerRequest::Buy => return self.buy(p),
            MakerRequest::New => {
                // NewSpellButton_OnMouseClick: SetDefaults; the art stays
                let (art, seen) = (self.art.take(), self.icon_seen);
                *self = make();
                (self.art, self.tried, self.icon_seen) = (art, true, seen);
            }
            MakerRequest::Exit => return Out::Close,
            MakerRequest::Dismissed(_) => {}
        }
        Out::None
    }

    /// AddEffect's pick: the first free slot takes it at blank settings, then the editor opens (`_addEffect`).
    fn add(&mut self, e: &'static MakerEffect) {
        let Some(i) = self.slots.iter().position(Option::is_none) else { return };
        let mut settings = blank_effect_settings();
        settings.kind = e.kind as f64;
        settings.sub_type = e.sub_type as f64;
        self.slots[i] = Some(Chosen { effect: e, settings });
        self.enforce();
        self.editing = Some(i);
        self.win.open_editor();
    }

    /// BuyButton_OnMouseClick: the law's checks, then the realm's `spellMake` act (src/net/realm/actKinds.js).
    fn buy(&mut self, p: &Player) -> Out {
        let (gold_cost, _) = self.costs(p);
        // spellMaker.js hasSpellbook: MiscItems' Spellbook template.
        // shortcut: Item carries no group/template, so the piece is known by its name; upgrade when Item has them
        let book = p.items.iter().any(|i| i.name.eq_ignore_ascii_case("spellbook"));
        match self.sheet().buy_check(book, p.gold as f64, gold_cost as f64) {
            Purchase::Refused(id) => self.win.say(id, Vec::new()),
            Purchase::NoEffects => self.say(NO_EFFECTS_TEXT),
            Purchase::Ok => return Out::Send(make_intent(&self.spell())),
        }
        Out::None
    }
}

/// The `spellMake` act's args (`e` madeRows, `r`, `l`, `m`, `c`) as an ask: each arg one string.
// CLIENT-DECIDES: the rows go as one JSON string; the server's ask reader parses them.
pub fn make_intent(s: &SpellRecord) -> Intent {
    let rows: Vec<Vec<f64>> = s
        .effects
        .iter()
        .filter(|e| e.kind >= 0.0)
        .map(|e| {
            let mut r = vec![e.kind, e.sub_type];
            r.extend(SETTING_KEYS.iter().map(|k| e.setting(k).unwrap_or(1.0)));
            r
        })
        .collect();
    ask(
        PanelId::SpellMaker,
        "spellMake",
        vec![
            serde_json::to_string(&rows).unwrap_or_default(),
            s.range_type.to_string(),
            s.element.to_string(),
            s.name.trim().to_string(),
            s.icon.to_string(),
        ],
    )
}

impl Panel for SpellMaker {
    fn id(&self) -> PanelId {
        PanelId::SpellMaker
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let max_sp = c.vitals.magicka.1 as i64;
        self.take_icon(c);
        let v = self.view(c.player, max_sp);
        let r = match ev {
            PEv::Key { code, ch, .. } => {
                let mods = if c.shift { m::SHIFT } else { 0 } | if c.ctrl { m::CTRL } else { 0 };
                self.win.key(&v, code, mods, ch)
            }
            PEv::Down { v: Some((x, y)), right: false, .. } => {
                let ed = self.editor(c.player);
                self.win.click(&v, ed.as_ref(), x, y, c.now * 1000.0)
            }
            PEv::Move { v: Some((x, y)), .. } => {
                self.win.hover(x, y, false);
                None
            }
            _ => None,
        };
        match r {
            Some(r) => self.law(r, c.player),
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !self.tried {
            self.tried = true;
            let boxes = MsgBoxArt { slices: c.boxes.slices.clone(), buttons: c.boxes.buttons.clone() };
            self.art = arena2_palette().and_then(|pal| {
                let mut img = |n: &str| load_img_art(&arena2_read, &pal, n, up).ok();
                Some(MakerArt {
                    main: img(MAIN_IMG)?,
                    select: img(SELECT_IMG)?,
                    editor: img(EDITOR_IMG)?,
                    icons: img("ICON00I0.IMG"),
                    picker: img("PICK00I0.IMG"),
                    boxes,
                })
            });
        }
        self.take_icon(c);
        let v = self.view(c.player, c.vitals.magicka.1 as i64);
        let ed = self.editor(c.player);
        if let Some(art) = &self.art {
            // shortcut: the effect rows use the window's font, not FONT0000; upgrade when PCtx carries it
            self.win.draw(q, c.w, c.h, &v, ed.as_ref(), art, c.font, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_buy_and_refusals() {
        let book = dfo_intent::Item { name: "Spellbook".into(), ..Default::default() };
        let p = Player { gold: 1_000_000, items: vec![book], ..Player::default() };
        let mut w = make();
        assert!(matches!(w.law(MakerRequest::Buy, &Player::default()), Out::None), "no spellbook is refused");
        assert!(matches!(w.law(MakerRequest::SelectIcon, &p), Out::Open(PanelId::IconPicker)));
        assert!(matches!(w.law(MakerRequest::Buy, &p), Out::None), "no effects is refused");
        let e = spell_maker_subgroups(spell_maker_groups()[0])[0];
        w.add(e);
        assert_eq!(w.editing, Some(0));
        assert!(matches!(w.law(MakerRequest::Buy, &p), Out::None), "no name is refused");
        w.law(MakerRequest::Name("Zap".into()), &p);
        match w.law(MakerRequest::Buy, &p) {
            Out::Send(Intent::Ui(a)) => {
                assert_eq!(a.verb, "spellMake");
                assert_eq!(a.args[3], "Zap");
            }
            _ => panic!("buy sends the act"),
        }
        w.law(MakerRequest::DeleteSlot(0), &p);
        assert_eq!((w.range, w.element), (0, 4), "no effects snaps back to Caster Only and Magic");
    }
}
