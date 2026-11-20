//! Port of src/world/texRemap.js: the draw-time texture remap. A host remaps a mesh's textures without touching its
//! UVs (DFU's MaterialReader.ChangeClimate / SetDungeonTextures): pixels come from the swapped archive, UVs stay the
//! original's, so the swap is a table the draw consults. The remap's law (ApplyClimate for a climate and season, or
//! a dungeon's texture table) is the caller's; this holds the table, its law's name and its recipe.
//!
//! A swapped archive can be short of the record the original had; such a pair is left unmapped, so the mesh keeps its
//! own texture rather than a wrong one.
//!
//! Departure: the JS keeps a table's recipe by each sub-mesh list's identity; this keeps it by the list's contents,
//! which asks the same of the same list.

use std::collections::HashMap;

/// A texture, as (archive, record).
pub type Tex = (u32, u32);

/// What the remap asks of the host: how many records an archive holds (None: it cannot be read), and the upload of
/// one record as a mesh material (opaque).
pub trait RemapDeps {
    fn record_count(&mut self, archive: u32) -> Option<u32>;
    fn upload_record(&mut self, archive: u32, record: u32);
}

/// A remap table: original (archive, record) to the record drawn; its law's name (markRemapLaw) and its recipe
/// (every sub-mesh list asked under a law that can turn, by that law's key).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TexRemap {
    pub map: HashMap<Tex, Tex>,
    pub law: Option<String>,
    recipe: Vec<(i32, Vec<Vec<Tex>>)>,
}

impl TexRemap {
    /// markRemapLaw: a new table named for the law it is built in.
    pub fn with_law(law: &str) -> Self {
        TexRemap { law: Some(law.to_string()), ..Default::default() }
    }
    /// remapAsked: whether the table was asked anything under a law that can turn.
    pub fn asked(&self) -> bool {
        self.recipe.iter().any(|(_, v)| !v.is_empty())
    }
    fn asked_under(&self, key: i32) -> Option<&Vec<Vec<Tex>>> {
        self.recipe.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }
}

/// remapSubMeshes: fill `table` for one mesh's sub-meshes under `remap_archive`; `law_key` the key of a law that can
/// turn (a climate), kept in the table's recipe, or None for a table that never turns.
pub fn remap_sub_meshes(
    sub_meshes: &[Tex],
    table: &mut TexRemap,
    remap_archive: &dyn Fn(u32, u32) -> u32,
    deps: &mut dyn RemapDeps,
    law_key: Option<i32>,
) {
    if let Some(k) = law_key {
        let i = match table.recipe.iter().position(|(key, _)| *key == k) {
            Some(i) => i,
            None => {
                table.recipe.push((k, Vec::new()));
                table.recipe.len() - 1
            }
        };
        if !table.recipe[i].1.iter().any(|s| s == sub_meshes) {
            table.recipe[i].1.push(sub_meshes.to_vec());
        }
    }
    for &(archive, record) in sub_meshes {
        let swapped = remap_archive(archive, record);
        if swapped == archive || table.map.contains_key(&(archive, record)) {
            continue;
        }
        // shortcut: an archive the host cannot read leaves the pair unmapped (the JS's load would throw)
        let Some(count) = deps.record_count(swapped) else { continue };
        if record >= count {
            continue;
        }
        deps.upload_record(swapped, record);
        table.map.insert((archive, record), (swapped, record));
    }
}

/// reskinRemap: a new table (`law` its name), every sub-mesh list the standing table's recipe holds asked again
/// under its own key's law now (`law_of`), the recipe carried. Handed the table it began (`next`), it asks only what
/// the standing table was asked since.
pub fn reskin_remap(
    table: &TexRemap,
    law: &str,
    law_of: &dyn Fn(i32) -> Box<dyn Fn(u32, u32) -> u32>,
    deps: &mut dyn RemapDeps,
    next: Option<TexRemap>,
) -> TexRemap {
    let mut out = next.unwrap_or_else(|| TexRemap::with_law(law));
    let mut owed = true;
    while owed {
        owed = false;
        for (key, asked) in &table.recipe {
            for subs in asked {
                if out.asked_under(*key).is_some_and(|had| had.contains(subs)) {
                    continue;
                }
                owed = true;
                let f = law_of(*key);
                remap_sub_meshes(subs, &mut out, &*f, deps, Some(*key));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Deps {
        counts: HashMap<u32, u32>,
        uploads: Vec<Tex>,
    }
    impl RemapDeps for Deps {
        fn record_count(&mut self, a: u32) -> Option<u32> {
            self.counts.get(&a).copied()
        }
        fn upload_record(&mut self, a: u32, r: u32) {
            self.uploads.push((a, r));
        }
    }

    #[test]
    fn remap_prunes_and_reskins() {
        // the JS's law: a swapped archive short of the record is left unmapped; a kept archive is skipped
        let mut d = Deps { counts: HashMap::from([(312, 4), (313, 2)]), uploads: Vec::new() };
        let mut t = TexRemap::with_law("temperate:summer");
        let summer = |a: u32, _r: u32| if a == 12 { 312 } else { a };
        remap_sub_meshes(&[(12, 1), (12, 3), (40, 0), (12, 9)], &mut t, &summer, &mut d, Some(300));
        assert_eq!(t.map, HashMap::from([((12, 1), (312, 1)), ((12, 3), (312, 3))]));
        assert_eq!(d.uploads, [(312, 1), (312, 3)]);
        assert!(t.asked());
        let winter = reskin_remap(
            &t,
            "temperate:winter",
            &|_| Box::new(|a: u32, _r: u32| if a == 12 { 313 } else { a }),
            &mut d,
            None,
        );
        assert_eq!(winter.map, HashMap::from([((12, 1), (313, 1))]));
        assert_eq!(winter.law.as_deref(), Some("temperate:winter"));
        assert!(winter.asked());
        assert!(!TexRemap::default().asked());
    }
}
