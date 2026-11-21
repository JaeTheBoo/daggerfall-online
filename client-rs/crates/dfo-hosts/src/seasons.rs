//! Seasons of the Iliac Bay 1.1 (src/systems/seasonsIliacBay.js, SeasonHelper): the woodland, hills, haunted and
//! mountain nature flats swapped for the mod's fall, spring and winter records while the season lasts. Which archives a
//! season manages, each archive's file prefix, the record set a prefix's files make, the size a seasonal record draws
//! at, and the helper's install state over the host's seams. The textures themselves come from the player's own copy
//! of the mod (src/systems/seasonsIliacBayAssets.js); the host loads them and hands them over as `SeasonTex`.
//!
//! Full paths of the JS this module ports: `src/systems/seasonsIliacBayAssets.js`.

use std::collections::{HashMap, HashSet};

/// src/systems/gameDate.js SEASONS.
pub const FALL: i32 = 0;
pub const SPRING: i32 = 1;
pub const SUMMER: i32 = 2;
pub const WINTER: i32 = 3;
/// SeasonHelper.NoInstalledSeason.
pub const NO_INSTALLED_SEASON: i32 = -1;
/// TryBuildSeasonalAtlas: `recordSizes[i] = new Vector2(w, h) * 3.1f`.
pub const BILLBOARD_SCALE: f32 = 3.1;
/// MeshReader.GlobalScale.
const GLOBAL_SCALE: f64 = 0.025;

/// The manifest's folder for each prefix (documentation: the script matches names by prefix only).
pub const PREFIX_FOLDER: [(&str, &str); 11] = [
    ("A", "HauntedF"),
    ("B", "HauntedS"),
    ("C", "HauntedW"),
    ("D", "HillsF"),
    ("E", "HillsS"),
    ("F", "HillsW"),
    ("G", "MountainF"),
    ("H", "MountainsS"),
    ("I", "TempF"),
    ("J", "TempS"),
    ("K", "TempW"),
];

/// GetManagedArchivesForSeason: Fall and Spring manage 504, 506, 508, 510; Winter 505, 507, 509; others none.
pub fn managed_archives_for_season(season: i32) -> &'static [u32] {
    match season {
        FALL | SPRING => &[504, 506, 508, 510],
        WINTER => &[505, 507, 509],
        _ => &[],
    }
}

/// ArchiveForSeason: the texture-name prefix, or None.
pub fn archive_prefix(season: i32, archive: u32) -> Option<&'static str> {
    Some(match (season, archive) {
        (WINTER, 505) => "K",
        (WINTER, 507) => "F",
        (WINTER, 509) => "C",
        (FALL, 504) => "I",
        (FALL, 506) => "D",
        (FALL, 508) => "A",
        (FALL, 510) => "G",
        (SPRING, 504) => "J",
        (SPRING, 506) => "E",
        (SPRING, 508) => "B",
        (SPRING, 510) => "H",
        _ => return None,
    })
}

fn base_name(p: &str) -> &str {
    p.rfind(['/', '\\']).map_or(p, |i| &p[i + 1..])
}

fn without_extension(b: &str) -> &str {
    match b.rfind('.') {
        Some(d) if d > 0 => &b[..d],
        _ => b,
    }
}

fn starts_with_ignore_case(s: &str, prefix: &str) -> bool {
    s.get(..prefix.len()).is_some_and(|h| h.eq_ignore_ascii_case(prefix))
}

/// ParseRecordFromFilename: the record number after the prefix (Int32.TryParse: sign and .NET's own whitespace), or -1.
pub fn parse_record_from_filename(file_name: &str, prefix: &str) -> i64 {
    let stem = without_extension(base_name(file_name));
    if !starts_with_ignore_case(stem, prefix) {
        return -1;
    }
    let rest = stem[prefix.len()..].trim_matches(['\t', '\n', '\u{0b}', '\u{0c}', '\r', ' ']);
    let digits = rest.strip_prefix(['+', '-']).unwrap_or(rest);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return -1;
    }
    match rest.parse::<i64>() {
        Ok(n) if (i32::MIN as i64..=i32::MAX as i64).contains(&n) => n,
        Ok(_) => -1,
        // a long run of digits past i64 is past Int32 too
        Err(_) => -1,
    }
}

/// LoadTexturesFromMod's filter: the files whose name without extension starts with the prefix, in the list's order.
pub fn files_for_prefix<'a>(file_names: &[&'a str], prefix: &str) -> Vec<&'a str> {
    file_names.iter().copied().filter(|f| starts_with_ignore_case(without_extension(base_name(f)), prefix)).collect()
}

/// A loaded seasonal picture: its file name and size; the host keeps the image under the name.
#[derive(Clone, Debug, PartialEq)]
pub struct SeasonTex {
    pub name: String,
    pub width: u32,
    pub height: u32,
}

fn tex_name(archive: u32) -> String {
    format!("TEXTURE.{archive:03}")
}

/// TryBuildSeasonalAtlas's record assembly: `records[i]` is record i's picture, slot 0 holding record 1; or the
/// warning the mod logs when it keeps the vanilla atlas.
pub fn seasonal_record_set(
    prefix: &str,
    archive: u32,
    record_count: usize,
    textures: &[SeasonTex],
) -> Result<Vec<SeasonTex>, String> {
    if textures.is_empty() {
        return Err(format!("SeasonHelper: No textures found for prefix '{prefix}' and {}.", tex_name(archive)));
    }
    let mut by_record = HashMap::new();
    for t in textures {
        let rec = parse_record_from_filename(&t.name, prefix);
        if rec >= 0 {
            by_record.insert(rec as usize, t);
        }
    }
    if record_count < 2 {
        return Err(format!("SeasonHelper: {} has invalid record metadata.", tex_name(archive)));
    }
    if let Some(r) = (1..record_count).find(|r| !by_record.contains_key(r)) {
        return Err(format!(
            "SeasonHelper: Missing {prefix}{r}.png for {}. Atlas replacement was skipped so stock billboard batching \
             remains valid.",
            tex_name(archive)
        ));
    }
    Ok((0..record_count).map(|r| by_record[&r.max(1)].clone()).collect())
}

/// The size a seasonal record draws at: (w, h) * 3.1f with a zero record scale, times the global scale.
pub fn seasonal_billboard_size(width: u32, height: u32) -> (f64, f64) {
    let w = (width as f32 * BILLBOARD_SCALE) as f64;
    let h = (height as f32 * BILLBOARD_SCALE) as f64;
    (w * GLOBAL_SCALE, h * GLOBAL_SCALE)
}

/// The host's seams.
pub trait SeasonDeps {
    /// DaggerfallDateTime.SeasonValue now.
    fn current_season(&self) -> i32;
    /// The vanilla archive's record count, None when it could not be read.
    fn record_count(&mut self, archive: u32) -> Option<usize>;
    /// The mod's pictures for a prefix (empty: none).
    fn load(&mut self, prefix: &str) -> Vec<SeasonTex>;
    /// RefreshLoadedNatureBatches.
    fn refresh(&mut self);
    fn warn(&mut self, message: &str);
}

/// SeasonHelper's state. The JS serialises its async applies; here each call runs to the end.
#[derive(Default)]
pub struct SeasonHelper {
    pub installed_season: i32,
    vanilla_atlas_by_archive: HashSet<u32>,
    seasonal_atlas_by_key: HashMap<(i32, u32), Vec<SeasonTex>>,
    cache: HashMap<u32, Vec<SeasonTex>>,
    refresh_after_travel: bool,
    refresh_after_load: bool,
    /// Counts every install, so a host can rebuild only the batches built under an older one.
    pub generation: u64,
}

impl SeasonHelper {
    pub fn new() -> Self {
        SeasonHelper { installed_season: NO_INSTALLED_SEASON, ..Default::default() }
    }

    /// ApplyCurrentSeason(force): whether it installed.
    pub fn apply(&mut self, deps: &mut dyn SeasonDeps, force: bool) -> bool {
        let season = deps.current_season();
        if force {
            self.installed_season = NO_INSTALLED_SEASON;
        }
        if season == self.installed_season {
            return false;
        }
        self.ensure_installed(deps, season);
        deps.refresh();
        true
    }

    /// EnsureSeasonalAtlasesInstalled(season).
    fn ensure_installed(&mut self, deps: &mut dyn SeasonDeps, season: i32) {
        if season == self.installed_season {
            return;
        }
        self.cache.clear();
        self.installed_season = season;
        self.generation += 1;
        for &archive in managed_archives_for_season(season) {
            let Some(prefix) = archive_prefix(season, archive) else { continue };
            let key = (season, archive);
            if !self.seasonal_atlas_by_key.contains_key(&key) {
                // only a successful build is cached; a failed one is retried, with its warning, next install
                match self.try_build(deps, archive, prefix) {
                    Some(records) => {
                        self.seasonal_atlas_by_key.insert(key, records);
                    }
                    None => continue,
                }
            }
            self.cache.insert(archive, self.seasonal_atlas_by_key[&key].clone());
        }
    }

    fn try_build(&mut self, deps: &mut dyn SeasonDeps, archive: u32, prefix: &str) -> Option<Vec<SeasonTex>> {
        let count = deps.record_count(archive).unwrap_or(0);
        if count == 0 {
            deps.warn(&format!("SeasonHelper: Could not load the native atlas metadata for {}.", tex_name(archive)));
            return None;
        }
        self.vanilla_atlas_by_archive.insert(archive);
        let textures = deps.load(prefix);
        match seasonal_record_set(prefix, archive, count, &textures) {
            Ok(r) => Some(r),
            Err(reason) => {
                deps.warn(&reason);
                None
            }
        }
    }

    /// What the material cache holds for (archive, record): the seasonal picture and its draw size, or None (vanilla).
    pub fn lookup(&self, archive: u32, record: usize) -> Option<(&SeasonTex, (f64, f64))> {
        let t = self.cache.get(&archive)?.get(record)?;
        Some((t, seasonal_billboard_size(t.width, t.height)))
    }

    /// Whether the mod has ever taken this archive over.
    pub fn manages(&self, archive: u32) -> bool {
        self.vanilla_atlas_by_archive.contains(&archive)
    }

    /// DaggerfallTerrain.OnInstantiateTerrain and WorldTime.OnNewMonth.
    pub fn on_terrain_or_month(&mut self, deps: &mut dyn SeasonDeps) -> bool {
        self.apply(deps, false)
    }

    /// SaveLoadManager.OnLoad: a forced apply now and an unforced one next frame.
    pub fn on_load(&mut self, deps: &mut dyn SeasonDeps) {
        self.apply(deps, true);
        self.refresh_after_load = true;
    }

    /// DaggerfallTravelPopUp.OnPostFastTravel.
    pub fn on_post_fast_travel(&mut self, deps: &mut dyn SeasonDeps) {
        self.apply(deps, true);
        self.refresh_after_travel = true;
    }

    /// StreamingWorld.OnUpdateTerrainsEnd: the after-travel refresh.
    pub fn on_update_terrains_end(&mut self, deps: &mut dyn SeasonDeps) -> bool {
        if !self.refresh_after_travel {
            return false;
        }
        self.refresh_after_travel = false;
        deps.refresh();
        true
    }

    /// The frame after a load: Some(installed) when it applied.
    pub fn tick(&mut self, deps: &mut dyn SeasonDeps) -> Option<bool> {
        if !self.refresh_after_load {
            return None;
        }
        self.refresh_after_load = false;
        Some(self.apply(deps, false))
    }
}

// ---- the texture door (src/systems/seasonsIliacBayAssets.js) ----
//
// The `.dfmod` door: the bundle read by dfo-assets (unity_bundle, and the dfmod loader's manifest), matched by GUID or
// title (seasonsIliacBayAssets.js seasonsBundle), its textures listed by its manifest's Files (loadSeasonsTextures).

/// src/systems/seasonsIliacBay.js SEASONS_MOD: the mod's identity in its manifest.
pub const SEASONS_GUID: &str = "25064a75-7e50-40b0-9d08-e2c3418f0940";
pub const SEASONS_TITLE: &str = "Seasons of the Iliac Bay";

/// seasonsBundle's test: this manifest is the mod's (by GUID, then by title).
pub fn is_seasons_manifest(manifest: &serde_json::Value) -> bool {
    let s = |k: &str| manifest.get(k).and_then(|v| v.as_str());
    s("GUID") == Some(SEASONS_GUID) || s("ModTitle") == Some(SEASONS_TITLE)
}

/// loadSeasonsTextures' bundle arm: every texture the manifest's Files list under the prefix, decoded and turned to
/// getColor32 order (bottom row first, toColor32), as (file name, picture). One that is missing or will not decode is
/// skipped. None when the bundle is not this mod's.
pub fn seasons_bundle_textures<S: dfo_assets::unity_bundle::ByteSource + ?Sized>(
    src: &S,
    bundle: &dfo_assets::unity_bundle::UnityBundle<S>,
    prefix: &str,
) -> Option<Vec<(String, dfo_assets::unity_bundle::Rgba)>> {
    let texts: Vec<_> = bundle.text_assets.iter().map(|t| (t.name.clone(), t.text())).collect();
    let manifest = dfo_assets::dfmod::manifest_of(&texts).filter(is_seasons_manifest)?;
    let files: Vec<&str> = manifest
        .get("Files")
        .and_then(|f| f.as_array())
        .map_or(Vec::new(), |f| f.iter().filter_map(|v| v.as_str()).collect());
    let mut out = Vec::new();
    for file in files_for_prefix(&files, prefix) {
        let base = file.rsplit('/').next().unwrap_or(file);
        let stem = base.rfind('.').map_or(base, |i| &base[..i]);
        let Some(i) = bundle.textures.iter().position(|t| t.name == stem) else { continue };
        let Ok(mut img) = bundle.texture_rgba(src, i, None) else { continue };
        let row = img.width * 4;
        let flipped: Vec<u8> = img.data.chunks(row.max(1)).rev().flatten().copied().collect();
        img.data = flipped;
        out.push((base.to_string(), img));
    }
    Some(out)
}

/// Where the mod's `.dfmod` is stored, and its loose pictures.
pub const DFMOD_KEY_PREFIX: &str = "dfmod/";
pub const LOOSE_KEY_PREFIX: &str = "Seasons of the Iliac Bay/";
/// The bundle's name as the record expects it (any `.dfmod` whose name says "season" is read; its manifest decides).
pub const SEASONS_DFMOD: &str = "seasons of the iliac bay.dfmod";

fn is_seasons_dfmod(name: &str) -> bool {
    let low = name.to_lowercase();
    low.ends_with(".dfmod") && low.contains("season")
}

/// src/systems/seasonsIliacBayAssets.js seasonsAssetKey: the stored key a picked file is kept under, or None (not this mod's).
/// The `.dfmod` whole under `dfmod/<name>`; a PNG only under one of the mod's eleven folders.
pub fn seasons_asset_key(relative_path: &str) -> Option<String> {
    let path = relative_path.replace('\\', "/");
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let base = parts.last().copied().unwrap_or("");
    if is_seasons_dfmod(base) {
        return Some(format!("{DFMOD_KEY_PREFIX}{}", base.to_lowercase()));
    }
    if !base.to_lowercase().ends_with(".png") {
        return None;
    }
    let folder = |seg: &str| PREFIX_FOLDER.iter().any(|(_, f)| f.eq_ignore_ascii_case(seg));
    parts[..parts.len().saturating_sub(1)]
        .iter()
        .rev()
        .find(|s| folder(s))
        .map(|seg| format!("{LOOSE_KEY_PREFIX}{seg}/{base}"))
}

/// src/systems/seasonsIliacBayAssets.js setSeasonsSources's filter: the stored names that belong to this mod.
pub fn seasons_source_names<'a>(names: &[&'a str]) -> Vec<&'a str> {
    names
        .iter()
        .copied()
        .filter(|n| n.strip_prefix(DFMOD_KEY_PREFIX).is_some_and(is_seasons_dfmod) || n.starts_with(LOOSE_KEY_PREFIX))
        .collect()
}

/// loadSeasonsTextures' loose arm: the stored loose pictures for a prefix, each (stored name, its file name).
pub fn loose_files_for_prefix<'a>(names: &[&'a str], prefix: &str) -> Vec<(&'a str, &'a str)> {
    let loose: Vec<&str> = names.iter().copied().filter(|n| n.starts_with(LOOSE_KEY_PREFIX)).collect();
    files_for_prefix(&loose, prefix).into_iter().map(|n| (n, n.rsplit('/').next().unwrap_or(n))).collect()
}

#[cfg(test)]
mod door_tests {
    use super::*;

    #[test]
    fn the_manifest_decides() {
        assert!(is_seasons_manifest(&serde_json::json!({ "GUID": SEASONS_GUID })));
        assert!(is_seasons_manifest(&serde_json::json!({ "ModTitle": SEASONS_TITLE })));
        assert!(!is_seasons_manifest(&serde_json::json!({ "ModTitle": "Other" })));
    }
}
