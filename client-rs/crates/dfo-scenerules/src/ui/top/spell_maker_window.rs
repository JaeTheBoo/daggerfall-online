//! The spell maker window's rules (`src/ui/spell/spellMakerWindow.js`, DFU's DaggerfallSpellMakerWindow): the three
//! effect slots and the full sheet's refusal, the targets and elements the slots allow (and the selection they force),
//! the edit-or-delete slot, the icon's wrap, the empty sheet's zero costs, the Buy ladder and the realm act's
//! arguments. The law is dfo-magic's (`maker`, `prices`); the pickers, the editor's spinners and the panel are the
//! drawing thread's.

use dfo_magic::maker::{
    enforce_selected, flag_of_index, update_allowed_buttons, validate_spell_purchase, Purchase, DEFAULT_ELEMENT_INDEX,
    DEFAULT_SPELL_ICON, DEFAULT_TARGET_INDEX, ELEMENT_FLAGS_MAGIC_ONLY, SPELL_ICON_COUNT, TARGET_FLAGS_ALL,
};
use serde_json::{json, Value};

/// "No more than 3 effects" (TEXT.RSC 1707): Add Effect on a full sheet.
pub const NO_MORE_THAN_3_EFFECTS_ID: u32 = 1707;
/// "How to alter the spell" (TEXT.RSC 1708): the Edit / Delete box.
pub const HOW_TO_ALTER_SPELL_ID: u32 = 1708;

/// One chosen effect: its `(type, subType)` and the maker's key.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetSlot {
    pub kind: i64,
    pub sub_type: i64,
    pub key: String,
}

/// The sheet the window edits.
#[derive(Debug, Clone, PartialEq)]
pub struct SpellSheet {
    pub slots: [Option<SheetSlot>; 3],
    pub allowed_targets: u8,
    pub allowed_elements: u8,
    pub range_type: u8,
    pub element: u8,
    pub icon: f64,
    pub name: String,
    /// The slot the Edit / Delete box or the editor holds, else None.
    pub edit_or_delete: Option<usize>,
}

impl Default for SpellSheet {
    /// `_reset()`: OnPush's empty sheet.
    fn default() -> Self {
        let mut s = Self {
            slots: [None, None, None],
            allowed_targets: TARGET_FLAGS_ALL,
            allowed_elements: ELEMENT_FLAGS_MAGIC_ONLY,
            range_type: DEFAULT_TARGET_INDEX,
            element: DEFAULT_ELEMENT_INDEX,
            icon: DEFAULT_SPELL_ICON,
            name: String::new(),
            edit_or_delete: None,
        };
        s.update_allowed();
        s
    }
}

impl SpellSheet {
    /// `_updateAllowedButtons()`: the slots' targets and elements; an empty sheet forces Caster Only and Magic, else an
    /// illegal selection moves to the first allowed.
    pub fn update_allowed(&mut self) {
        let keys: Vec<Option<(i64, i64)>> =
            self.slots.iter().map(|s| s.as_ref().map(|s| (s.kind, s.sub_type))).collect();
        let a = update_allowed_buttons(&keys);
        self.allowed_targets = a.targets;
        self.allowed_elements = a.elements;
        if a.forced {
            self.range_type = DEFAULT_TARGET_INDEX;
            self.element = DEFAULT_ELEMENT_INDEX;
        } else {
            self.range_type = enforce_selected(self.range_type, a.targets);
            self.element = enforce_selected(self.element, a.elements);
        }
    }

    /// `firstFreeSlot()`.
    pub fn first_free_slot(&self) -> Option<usize> {
        self.slots.iter().position(Option::is_none)
    }

    /// `_addEffect()`'s gate: a full sheet says 1707 and opens no picker.
    pub fn add_effect_refusal(&self) -> Option<u32> {
        self.first_free_slot().is_none().then_some(NO_MORE_THAN_3_EFFECTS_ID)
    }

    /// `_addAndEditSlot(effect)`: the effect in the first free slot, the allowed buttons updated, and that slot held
    /// for its editor. None on a full sheet.
    pub fn add_and_edit(&mut self, slot: SheetSlot) -> Option<usize> {
        let at = self.first_free_slot()?;
        self.slots[at] = Some(slot);
        self.update_allowed();
        self.edit_or_delete = Some(at);
        Some(at)
    }

    /// The editor closed: the held slot let go, the buttons updated.
    pub fn editor_closed(&mut self) {
        self.edit_or_delete = None;
        self.update_allowed();
    }

    /// `_editOrDeleteSlot(slot)`: a set slot is held and the 1708 box (Edit, Delete) asks; an empty one does nothing.
    pub fn edit_or_delete(&mut self, slot: usize) -> Option<u32> {
        self.slots.get(slot)?.as_ref()?;
        self.edit_or_delete = Some(slot);
        Some(HOW_TO_ALTER_SPELL_ID)
    }

    /// Delete on the 1708 box (`_clearPendingDeleteSlot`): the held slot emptied.
    pub fn delete_held(&mut self) {
        if let Some(at) = self.edit_or_delete.take() {
            self.slots[at] = None;
            self.update_allowed();
        }
    }

    /// The 1708 box cancelled: the held slot let go.
    pub fn cancel_held(&mut self) {
        self.edit_or_delete = None;
    }

    /// `_setTarget(index)`: an illegal target is inert. Answers whether it moved (the costs then update).
    pub fn set_target(&mut self, index: u8) -> bool {
        if self.allowed_targets & flag_of_index(index) == 0 {
            return false;
        }
        self.range_type = index;
        true
    }

    /// `_setElement(index)`: an illegal element is inert; the element prices nothing.
    pub fn set_element(&mut self, index: u8) -> bool {
        if self.allowed_elements & flag_of_index(index) == 0 {
            return false;
        }
        self.element = index;
        true
    }

    /// `_stepIcon(dir)`: the icon steps and wraps round the icon count.
    pub fn step_icon(&mut self, dir: f64) {
        let mut i = self.icon + dir;
        if i >= SPELL_ICON_COUNT {
            i = 0.0;
        }
        if i < 0.0 {
            i = SPELL_ICON_COUNT - 1.0;
        }
        self.icon = i;
    }

    /// `_updateSpellCosts()`: DFU's empty-sheet quirk - no used slot costs 0 gold and 0 points, never the casting
    /// floor; else the law's `(gold, points)` the host prices the built spell at.
    pub fn costs(&self, priced: impl FnOnce() -> (f64, f64)) -> (f64, f64) {
        if self.slots.iter().all(Option::is_none) {
            (0.0, 0.0)
        } else {
            priced()
        }
    }

    /// `_buy()`'s ladder: the spellbook, the effects, the gold (coins and letters), the name.
    pub fn buy_check(&self, has_book: bool, total_gold: f64, gold_cost: f64) -> Purchase {
        let kinds: Vec<Option<f64>> = self.slots.iter().map(|s| s.as_ref().map(|s| s.kind as f64)).collect();
        validate_spell_purchase(has_book, &kinds, total_gold, gold_cost, Some(&self.name))
    }

    /// The realm's `spellMake` act's arguments: the made rows (`madeRows`, the host's), the target, the element, the
    /// trimmed name, the icon, the hall's price factor, and the hall's key where it has one.
    pub fn make_args(&self, rows: Value, factor: f64, hall: Option<&str>) -> Value {
        let mut a = json!({
            "e": rows,
            "r": self.range_type,
            "l": self.element,
            "m": crate::js::trim(&self.name),
            "c": ((self.icon % SPELL_ICON_COUNT) + SPELL_ICON_COUNT) % SPELL_ICON_COUNT,
            "f": factor,
        });
        if let Some(g) = hall {
            a["g"] = json!(g);
        }
        a
    }
}
