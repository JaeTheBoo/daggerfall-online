//! The Skins card's settings, kept on this device (src/systems/modSettings.js over its one storage key, the card's
//! own reads in src/ui/skinCard.js): the Eye of the Beholder mod's switch, the set worn on foot and mounted, and
//! Layered Gearing's body. A press writes the store and the file at once; nothing goes on the wire.

use std::path::PathBuf;

use dfo_realm::settings::mods::{mod_settings, ModStore, Page};
use dfo_ui_panes::cards::skin::{SkinSet, SkinSets, SkinWorn, FOOT, HORSE, LAYERED, LAYERED_OWN};
use serde_json::Value;

/// `skinCard.js VENDOR`.
pub const VENDOR: &str = "eye-of-the-beholder";

/// The device's mod settings and the file they live in (none: kept for this run only).
#[derive(Default)]
pub struct SkinStore {
    store: ModStore,
    path: Option<PathBuf>,
}

impl SkinStore {
    /// `modSettings.js load`: the file's text, migrated (and written back when the migration changed it).
    pub fn load(path: Option<PathBuf>) -> SkinStore {
        let raw = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
        let (store, changed) = ModStore::load(raw.as_deref());
        let s = SkinStore { store, path };
        if changed {
            s.save();
        }
        s
    }

    fn save(&self) {
        if let Some(p) = &self.path {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if let Err(e) = std::fs::write(p, self.store.to_text()) {
                eprintln!("dfo-app: the mod settings were not kept ({e})");
            }
        }
    }

    fn get(&self, key: &str) -> Value {
        self.store.get(VENDOR, key, Page::default()).unwrap_or(Value::Null)
    }

    /// `setModSetting(VENDOR, key, value)` off the card's ask (`[key, value]`): a number, or `true`/`false`.
    pub fn press(&mut self, args: &[String]) -> bool {
        let (Some(key), Some(v)) = (args.first(), args.get(1)) else { return false };
        let value = match v.as_str() {
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            n => match n.parse::<f64>() {
                Ok(n) => serde_json::json!(n),
                Err(_) => return false,
            },
        };
        let ok = self.store.set(VENDOR, key, &value).is_ok();
        if ok {
            self.save();
        }
        ok
    }

    /// `skinSets()` (its pictures are the panel's) and `wornSkin()`, the character's own body female or not.
    pub fn card(&self, female: bool) -> (SkinSets, SkinWorn) {
        let labels = |key: &str| -> Vec<SkinSet> {
            mod_settings()[VENDOR]["keys"][key]["labels"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .enumerate()
                        .map(|(index, n)| SkinSet { index, name: n.as_str().unwrap_or_default().into(), art: None })
                        .collect()
                })
                .unwrap_or_default()
        };
        let num = |key: &str| self.get(key).as_f64().unwrap_or(0.0).max(0.0) as usize;
        let worn = SkinWorn {
            foot: num(FOOT),
            horse: num(HORSE),
            layered: self.get(LAYERED).as_f64().map_or(0, |n| n as u8),
            chosen: self.store.stored(VENDOR, FOOT).is_some(),
            on: self.get("Enabled") == Value::Bool(true),
            own_female: female,
        };
        let _ = LAYERED_OWN;
        (SkinSets { foot: labels(FOOT), horse: labels(HORSE), layered: labels(LAYERED) }, worn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_is_kept_on_the_device_and_read_back() {
        let path = std::env::temp_dir().join(format!("dfo-skins-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut s = SkinStore::load(Some(path.clone()));
        let (sets, worn) = s.card(true);
        assert_eq!(sets.foot.len(), 36);
        assert_eq!(sets.layered.len(), 4);
        assert!(!worn.chosen);
        assert!(s.press(&["Graphics.OnFoot".into(), "5".into()]));
        assert!(s.press(&["Enabled".into(), "true".into()]));
        let again = SkinStore::load(Some(path.clone()));
        let (_, worn) = again.card(false);
        assert_eq!((worn.foot, worn.chosen, worn.on), (5, true, true));
        assert!(!s.press(&["Nope.Key".into(), "1".into()]), "an undeclared key is refused");
        let _ = std::fs::remove_file(&path);
    }
}
