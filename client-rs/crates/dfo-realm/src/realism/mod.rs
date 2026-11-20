//! Roleplay & Realism and Roleplay & Realism: Items, from `src/systems/roleplayRealism/` and
//! `src/systems/roleplayRealismItems/`: the rules the client shows and predicts. The rest is already ported: the item
//! virtuals, weapon damage and the bandage stack (dfo-items rri.rs), the swing times (dfo-combat swing.rs), the riding
//! terrain ring and look (dfo-motor ride.rs).
//!
//! The mods' switches are `modSetting(vendor, key)` in the JS (src/systems/modSettings.js, which the parent ports into
//! `settings/`): here each rule takes them as a [`ModSwitches`], the effective values (defaults included).

// the JS's NaN-sensitive `!(a > b)` tests are kept as written; float cases read as guards
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::redundant_guards, clippy::collapsible_match)]

pub mod install;
pub mod quest_line;
pub mod riding;
pub mod rr;
pub mod rri;
pub mod rri_kits;
pub mod rri_spells;
pub mod variants;

use serde_json::{Map, Value};

/// One mod's effective settings: what `modSetting(vendor, key)` answers for each key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModSwitches {
    /// The JS record's `values`.
    pub values: Map<String, Value>,
}

impl ModSwitches {
    /// Settings from `(key, value)` pairs.
    pub fn of(pairs: &[(&str, Value)]) -> Self {
        ModSwitches { values: pairs.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect() }
    }

    /// `modSetting(vendor, key)`.
    pub fn setting(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }

    /// `modSetting(vendor, 'Enabled') === true`.
    pub fn enabled(&self) -> bool {
        self.setting("Enabled") == Some(&Value::Bool(true))
    }

    /// `rrModule(key)` / `rriModule(key)`: the mod on and its module's switch `true`.
    pub fn module(&self, key: &str) -> bool {
        self.enabled() && self.setting(key) == Some(&Value::Bool(true))
    }
}
