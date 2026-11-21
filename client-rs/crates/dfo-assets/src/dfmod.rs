//! Port of the `.dfmod` loader's rules in src/systems/dfmodTextures.js: the stored key and file name of a bundle
//! (dfmodStoreKey, dfmodFileName), the name index built from an opened bundle (buildDfmodIndex, manifestOf,
//! manifestDeps), DFU's load order (dfmodLoadOrder, AutoSortMods), the walk of the mods switched on (install's `_prio`),
//! and the ground door it answers (groundSource, winterGroundSnowless). The bundle itself is read by
//! [`crate::unity_bundle`]. The texture-replacement gate and the loose folder are the caller's ([`Dfmods::gate`],
//! [`Dfmods::loose_record0`]). No mod is carried in the repo: the player attaches their own.

use std::collections::{HashMap, HashSet};

use crate::unity_bundle::{ByteSource, UnityBundle};

/// dfmodTextures.js DFMOD_PREFIX
pub const DFMOD_PREFIX: &str = "dfmod/";
/// dfmodTextures.js DFMOD_INDEX_VERSION
pub const DFMOD_INDEX_VERSION: u32 = 3;
/// dfmodTextures.js SNOWLESS_FILE_NAME: Vanilla Enhanced's Snowless Swamps and Jungles (its Mod.FileName).
pub const SNOWLESS_FILE_NAME: &str = "vanilla enhanced - snowless swamps and jungles";

/// dfmodStoreKey: the lower-cased basename under `dfmod/`, or None for a name that is not a `.dfmod`.
pub fn dfmod_store_key(file_name: &str) -> Option<String> {
    let base = file_name.replace('\\', "/");
    let base = base.rsplit('/').next().unwrap_or("");
    base.to_lowercase().ends_with(".dfmod").then(|| format!("{DFMOD_PREFIX}{}", base.to_lowercase()))
}

/// dfmodFileName: the store key without its prefix and `.dfmod` (Mod.FileName).
pub fn dfmod_file_name(key: &str) -> String {
    let s = key.get(DFMOD_PREFIX.len()..).unwrap_or("");
    if s.to_lowercase().ends_with(".dfmod") {
        s[..s.len() - 6].to_string()
    } else {
        s.to_string()
    }
}

/// buildDfmodIndex's record: what is stored beside a bundle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DfmodIndex {
    pub v: u32,
    pub title: Option<String>,
    pub version: Option<String>,
    pub author: Option<String>,
    pub guid: Option<String>,
    /// manifestDeps: (name, isOptional, isPeer)
    pub deps: Vec<(String, bool, bool)>,
    pub textures: Vec<(String, i64, i64)>,
    /// (name, width, height, depth)
    pub arrays: Vec<(String, i64, i64, i64)>,
    pub xml: HashMap<String, String>,
    /// ALIKR1: the archives a loose pack's ground decides
    pub loose_ground: Vec<i32>,
}

fn ends_dfmod(name: &str) -> bool {
    name.to_lowercase().ends_with(".dfmod")
}

/// manifestOf: the first `.dfmod` text asset that parses as JSON.
pub fn manifest_of(texts: &[(String, String)]) -> Option<serde_json::Value> {
    texts.iter().filter(|t| ends_dfmod(&t.0)).find_map(|t| serde_json::from_str(&t.1).ok())
}

/// manifestDeps: ModInfo.Dependencies as (Name, IsOptional, IsPeer), those with a name.
pub fn manifest_deps(manifest: &serde_json::Value) -> Vec<(String, bool, bool)> {
    let Some(deps) = manifest.get("Dependencies").and_then(|d| d.as_array()) else { return Vec::new() };
    deps.iter()
        .filter_map(|d| {
            let name = d.get("Name")?.as_str().filter(|n| !n.is_empty())?;
            let flag = |k: &str| d.get(k).and_then(|v| v.as_bool()) == Some(true);
            Some((name.to_string(), flag("IsOptional"), flag("IsPeer")))
        })
        .collect()
}

/// buildDfmodIndex over the bundle's parts: its text assets (name, text), textures and arrays.
pub fn build_index(
    texts: &[(String, String)],
    textures: Vec<(String, i64, i64)>,
    arrays: Vec<(String, i64, i64, i64)>,
) -> DfmodIndex {
    let manifest = manifest_of(texts).unwrap_or(serde_json::Value::Null);
    let s = |k: &str| manifest.get(k).and_then(|v| v.as_str()).map(str::to_string);
    let mut xml = HashMap::new();
    for (name, text) in texts.iter().filter(|t| !ends_dfmod(&t.0)) {
        let low = text.to_lowercase();
        if low.contains("<info>") && (low.contains("<scalex>") || low.contains("<scaley>") || low.contains("<rect")) {
            xml.insert(name.clone(), text.clone());
        }
    }
    DfmodIndex {
        v: DFMOD_INDEX_VERSION,
        title: s("ModTitle"),
        version: s("ModVersion"),
        author: s("ModAuthor"),
        guid: s("GUID"),
        deps: manifest_deps(&manifest),
        textures,
        arrays,
        xml,
        loose_ground: Vec::new(),
    }
}

/// buildDfmodIndex(bundle) on an opened bundle.
pub fn build_dfmod_index<S: ByteSource + ?Sized>(b: &UnityBundle<S>) -> DfmodIndex {
    let texts: Vec<_> = b.text_assets.iter().map(|t| (t.name.clone(), t.text())).collect();
    build_index(
        &texts,
        b.textures.iter().map(|t| (t.name.clone(), t.width, t.height)).collect(),
        b.arrays.iter().map(|a| (a.name.clone(), a.width, a.height, a.depth)).collect(),
    )
}

/// One attached mod: its store key and index.
#[derive(Clone, Debug)]
pub struct DfmodEntry {
    pub key: String,
    pub index: DfmodIndex,
}

/// dfmodLoadOrder (AutoSortMods): by key, each after the non-peer dependencies it names; a cycle keeps the key order.
pub fn dfmod_load_order(mods: &[DfmodEntry]) -> Vec<DfmodEntry> {
    let mut base: Vec<&DfmodEntry> = mods.iter().collect();
    base.sort_by(|a, b| a.key.cmp(&b.key));
    let by_name: HashMap<String, usize> = base.iter().enumerate().map(|(i, m)| (dfmod_file_name(&m.key), i)).collect();
    let deps_of = |i: usize| -> Vec<usize> {
        base[i].index.deps.iter().filter(|d| !d.2).filter_map(|d| by_name.get(&d.0.to_lowercase()).copied()).collect()
    };
    fn visit(
        i: usize,
        deps_of: &dyn Fn(usize) -> Vec<usize>,
        visited: &mut HashSet<usize>,
        sorted: &mut Vec<usize>,
    ) -> bool {
        if visited.insert(i) {
            for d in deps_of(i) {
                if !visit(d, deps_of, visited, sorted) {
                    return false;
                }
            }
            sorted.push(i);
            true
        } else {
            sorted.contains(&i)
        }
    }
    let (mut visited, mut sorted) = (HashSet::new(), Vec::new());
    let ok = (0..base.len()).all(|i| visit(i, &deps_of, &mut visited, &mut sorted));
    let order: Vec<usize> = if ok { sorted } else { (0..base.len()).collect() };
    order.into_iter().map(|i| base[i].clone()).collect()
}

/// A mod in the walk (install's `_prio` row).
#[derive(Clone, Debug)]
pub struct DfmodWalk {
    pub key: String,
    /// archives whose record 0 (frame 0, undyed albedo) this mod carries
    pub record0: HashSet<i32>,
    /// GROUND1: `<archive>-TexArray` -> (name, depth)
    pub arrays: HashMap<i32, (String, i64)>,
    pub loose_ground: HashSet<i32>,
}

/// A picture name `{archive}_0-0` (textureEntry with record 0, frame 0, no dye, the albedo map).
fn record0_archive(name: &str) -> Option<i32> {
    let name = name.strip_suffix(".png").unwrap_or(name);
    let (a, rest) = name.split_once('_')?;
    let num =
        |s: &str| (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<i64>().ok()).flatten();
    let (r, f) = rest.split_once('-')?;
    (num(r)? == 0 && num(f)? == 0).then_some(num(a)? as i32)
}

/// groundSource's answer.
#[derive(Clone, Debug, PartialEq)]
pub enum GroundSource {
    Records { pack: Option<String> },
    Array { key: String, name: String, depth: i64 },
}

/// The registered mods and the walk of those switched on, last loaded first.
#[derive(Default)]
pub struct Dfmods {
    /// textureReplacementEnabled (Enhancements/AssetInjection)
    pub gate: bool,
    /// looseTextureExists(archive, 0, 0): the player's loose folder
    pub loose_record0: HashSet<i32>,
    /// dfmodGeneration: bumped by each install, so a reader knows to ask again
    pub generation: u64,
    prio: Vec<DfmodWalk>,
}

impl Dfmods {
    /// setDfmodSources + install: `mods` attached, `enabled` dfmodEnabled.
    pub fn install(&mut self, mods: &[DfmodEntry], enabled: &dyn Fn(&str) -> bool) {
        self.generation += 1;
        self.prio = dfmod_load_order(mods)
            .into_iter()
            .rev()
            .filter(|m| enabled(&m.key))
            .map(|m| {
                let mut arrays = HashMap::new();
                for (name, _, _, depth) in &m.index.arrays {
                    let low = name.to_lowercase();
                    if let Some(a) = low.strip_suffix("-texarray").and_then(|a| a.parse::<i32>().ok()) {
                        arrays.entry(a).or_insert((name.clone(), *depth));
                    }
                }
                DfmodWalk {
                    record0: m.index.textures.iter().filter_map(|t| record0_archive(&t.0)).collect(),
                    arrays,
                    loose_ground: m.index.loose_ground.iter().copied().collect(),
                    key: m.key,
                }
            })
            .collect();
    }

    /// groundSource: who decides the archive's ground tiles, behind the gate.
    pub fn ground_source(&self, archive: i32) -> Option<GroundSource> {
        if !self.gate {
            return None;
        }
        if self.loose_record0.contains(&archive) {
            return Some(GroundSource::Records { pack: None });
        }
        for m in &self.prio {
            if m.loose_ground.contains(&archive) {
                return Some(GroundSource::Records { pack: Some(m.key.clone()) });
            }
            if let Some((name, depth)) = m.arrays.get(&archive) {
                return Some(GroundSource::Array { key: m.key.clone(), name: name.clone(), depth: *depth });
            }
            if m.record0.contains(&archive) {
                return Some(GroundSource::Records { pack: None });
            }
        }
        None
    }

    /// winterGroundSnowless: the winter ground is Snowless Swamps and Jungles' array.
    pub fn winter_ground_snowless(&self, archive: i32) -> bool {
        matches!(self.ground_source(archive), Some(GroundSource::Array { key, .. }) if dfmod_file_name(&key) == SNOWLESS_FILE_NAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str, deps: &[(&str, bool)], arrays: &[&str], textures: &[&str]) -> DfmodEntry {
        DfmodEntry {
            key: key.into(),
            index: DfmodIndex {
                deps: deps.iter().map(|d| (d.0.to_string(), false, d.1)).collect(),
                arrays: arrays.iter().map(|a| (a.to_string(), 64, 64, 56)).collect(),
                textures: textures.iter().map(|t| (t.to_string(), 64, 64)).collect(),
                ..Default::default()
            },
        }
    }

    #[test]
    fn keys_and_names() {
        assert_eq!(dfmod_store_key("C:\\Mods\\A B.DFMOD").as_deref(), Some("dfmod/a b.dfmod"));
        assert_eq!(dfmod_store_key("x.png"), None);
        assert_eq!(dfmod_file_name("dfmod/a b.dfmod"), "a b");
    }

    #[test]
    fn manifest_and_index() {
        let texts = vec![
            (
                "m.dfmod".to_string(),
                r#"{"ModTitle":"T","GUID":"g","Dependencies":[{"Name":"base","IsPeer":true},{"Name":""}]}"#.to_string(),
            ),
            ("x".to_string(), "<info><scaleX>2</scaleX></info>".to_string()),
            ("y".to_string(), "plain".to_string()),
        ];
        let i = build_index(&texts, vec![], vec![]);
        assert_eq!(i.title.as_deref(), Some("T"));
        assert_eq!(i.deps, vec![("base".to_string(), false, true)]);
        assert!(i.xml.contains_key("x") && !i.xml.contains_key("y"));
    }

    #[test]
    fn load_order_puts_dependencies_first() {
        let mods = [entry("dfmod/a.dfmod", &[("b", false)], &[], &[]), entry("dfmod/b.dfmod", &[], &[], &[])];
        let o: Vec<_> = dfmod_load_order(&mods).into_iter().map(|m| m.key).collect();
        assert_eq!(o, ["dfmod/b.dfmod", "dfmod/a.dfmod"]);
        // a peer does not order
        let mods = [entry("dfmod/a.dfmod", &[("b", true)], &[], &[]), entry("dfmod/b.dfmod", &[], &[], &[])];
        assert_eq!(dfmod_load_order(&mods)[0].key, "dfmod/a.dfmod");
        // a cycle keeps the key order
        let mods =
            [entry("dfmod/b.dfmod", &[("a", false)], &[], &[]), entry("dfmod/a.dfmod", &[("b", false)], &[], &[])];
        assert_eq!(dfmod_load_order(&mods)[0].key, "dfmod/a.dfmod");
    }

    #[test]
    fn ground_source_and_snowless() {
        let snowless = format!("{DFMOD_PREFIX}{SNOWLESS_FILE_NAME}.dfmod");
        let mods = [entry(&snowless, &[], &["403-TexArray"], &[]), entry("dfmod/z.dfmod", &[], &[], &["404_0-0"])];
        let mut d = Dfmods::default();
        d.install(&mods, &|_| true);
        assert!(!d.winter_ground_snowless(403), "behind a shut gate");
        d.gate = true;
        assert!(d.winter_ground_snowless(403));
        assert_eq!(d.ground_source(404), Some(GroundSource::Records { pack: None }));
        d.install(&mods, &|k| k != snowless);
        assert!(!d.winter_ground_snowless(403));
        d.install(&mods, &|_| true);
        d.loose_record0.insert(403);
        assert!(!d.winter_ground_snowless(403));
    }
}
