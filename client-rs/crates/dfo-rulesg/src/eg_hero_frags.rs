//! The hero fragments' law halves (`// src/net/eliteGates/egHeroFrags.js`): the registry of baked fragments' laws
//! (`// src/assets/egfrags/egRefFrag.law.json` and the ten `egfrags/eghero*.law.json`), read from dfo-loot's
//! `data/eg_hero_frags.json` (dfo-loot eg_hall::lay `eg_hero_frags`, checked against the registry there), and the
//! heroes of a kit a hall may lay.
//!
//! Law files: `// src/assets/egfrags/egheroCaverns.law.json`, `// src/assets/egfrags/egheroClanPit.law.json`,
//! `// src/assets/egfrags/egheroColonnade.law.json`, `// src/assets/egfrags/egheroDeepCaverns.law.json`,
//! `// src/assets/egfrags/egheroEclipse.law.json`, `// src/assets/egfrags/egheroForgeGut.law.json`,
//! `// src/assets/egfrags/egheroGloam.law.json`, `// src/assets/egfrags/egheroMistStair.law.json`,
//! `// src/assets/egfrags/egheroOssuary.law.json`, `// src/assets/egfrags/egheroStacks.law.json`.

use std::sync::Arc;

use serde_json::Value;

pub use dfo_loot::left::eg_hall::lay::eg_hero_frags;

/// The variant of the reference fragment: the stand-in no hall lays.
pub const EG_HERO_REFERENCE: &str = "reference";

/// The hero fragments of kit `kit` a hall may lay (`egHeroFragLaws`): every one of that kit but the reference.
pub fn eg_hero_frag_laws(kit: &str) -> Vec<Arc<Value>> {
    let text = |l: &Value, k: &str| l.get(k).and_then(Value::as_str).map(str::to_string);
    eg_hero_frags()
        .iter()
        .filter(|l| text(l, "kit").as_deref() == Some(kit) && text(l, "variant").as_deref() != Some(EG_HERO_REFERENCE))
        .cloned()
        .collect()
}
