//! Which sprite file the Diverse Weapons mod draws a held weapon with (`src/combat/diverseWeapons/diverseWeapons.js`
//! moddedWeaponFilename, atlasFileName, customTextureNames). The images, the bundle and the widget preset belong to
//! the drawing thread; this is only the pick of names.

/// `src/characters/weapons.js` WEAPONS: the weapon templates, by index.
pub mod weapons {
    pub const DAGGER: i64 = 113;
    pub const TANTO: i64 = 114;
    pub const STAFF: i64 = 115;
    pub const SHORTSWORD: i64 = 116;
    pub const WAKAZASHI: i64 = 117;
    pub const BROADSWORD: i64 = 118;
    pub const SABER: i64 = 119;
    pub const LONGSWORD: i64 = 120;
    pub const KATANA: i64 = 121;
    pub const CLAYMORE: i64 = 122;
    pub const DAI_KATANA: i64 = 123;
    pub const MACE: i64 = 124;
    pub const FLAIL: i64 = 125;
    pub const WARHAMMER: i64 = 126;
    pub const BATTLE_AXE: i64 = 127;
    pub const WAR_AXE: i64 = 128;
    pub const SHORT_BOW: i64 = 129;
    pub const LONG_BOW: i64 = 130;
    pub const ARROW: i64 = 131;
}

/// `ENCHANTMENT_TYPES.SpecialArtifactEffect` (`src/systems/enchantments.js`).
pub const SPECIAL_ARTIFACT_EFFECT: i64 = 26;
/// `ARTIFACTS.Wabbajack` (`src/systems/artifactEffects.js`).
pub const WABBAJACK: i64 = 6;

/// One enchantment as the pick reads it: its `type` and `param` (`None` where the JS has none, or for a null entry).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Enchantment {
    /// The enchantment's type.
    pub kind: Option<i64>,
    /// Its parameter.
    pub param: Option<i64>,
}

/// The mod's sprite file for a weapon (`moddedWeaponFilename`), or `""` for none. `artifact` is the JS's
/// `isArtifact` (an artifact that is not a look's copy), read by the caller.
pub fn modded_weapon_filename(
    template_index: i64,
    enchanted: bool,
    artifact: bool,
    enchantments: &[Enchantment],
) -> &'static str {
    use weapons::*;
    if enchanted {
        if artifact {
            return match template_index {
                DAGGER => "MEHRUNESRAZOR.CIF",
                STAFF => {
                    for e in enchantments {
                        if e.kind == Some(SPECIAL_ARTIFACT_EFFECT) {
                            if e.param == Some(WABBAJACK) {
                                return "WABBAJACK.CIF";
                            }
                        } else {
                            return "STAFFOFMAGNUS.CIF";
                        }
                    }
                    ""
                }
                KATANA => "EBONYBLADE.CIF",
                CLAYMORE => "CHRYSAMERE.CIF",
                MACE => "MACEOFMOLAGBAL.CIF",
                WARHAMMER => "VOLENDRUNG.CIF",
                LONG_BOW => "AURIELSBOW.CIF",
                _ => "",
            };
        }
        return match template_index {
            DAGGER => "DAGGERMAGIC.CIF",
            TANTO => "TANTOMAGIC.CIF",
            STAFF => "STAFFMAGIC.CIF",
            SHORTSWORD => "SHORTSWORDMAGIC.CIF",
            WAKAZASHI => "WAKAZASHIMAGIC.CIF",
            BROADSWORD => "BROADSWORDMAGIC.CIF",
            SABER => "SABERMAGIC.CIF",
            LONGSWORD => "LONGSWORDMAGIC.CIF",
            KATANA => "KATANAMAGIC.CIF",
            CLAYMORE => "CLAYMOREMAGIC.CIF",
            DAI_KATANA => "DAIKATANAMAGIC.CIF",
            MACE => "MACEMAGIC.CIF",
            FLAIL => "FLAILMAGIC.CIF",
            WARHAMMER => "WARHAMMERMAGIC.CIF",
            BATTLE_AXE => "BATTLEAXEMAGIC.CIF",
            WAR_AXE => "WARAXEMAGIC.CIF",
            SHORT_BOW => "SHORTBOWMAGIC.CIF",
            LONG_BOW => "LONGBOWMAGIC.CIF",
            ARROW => "ARROWMAGIC.CIF",
            _ => "",
        };
    }
    match template_index {
        DAGGER => "DAGGER.CIF",
        TANTO => "TANTO.CIF",
        STAFF => "STAFF.CIF",
        SHORTSWORD => "SHORTSWORD.CIF",
        WAKAZASHI => "WAKAZASHI.CIF",
        BROADSWORD => "BROADSWORD.CIF",
        SABER => "SABER.CIF",
        LONGSWORD => "LONGSWORD.CIF",
        KATANA => "KATANA.CIF",
        CLAYMORE => "CLAYMORE.CIF",
        DAI_KATANA => "DAIKATANA.CIF",
        MACE => "MACE.CIF",
        FLAIL => "FLAIL.CIF",
        WARHAMMER => "WARHAMMER.CIF",
        BATTLE_AXE => "BATTLEAXE.CIF",
        WAR_AXE => "WARAXE.CIF",
        SHORT_BOW => "SHORTBOW.CIF",
        LONG_BOW => "LONGBOW.CIF",
        ARROW => "ARROW.CIF",
        _ => "",
    }
}

/// The atlas file a held item is drawn from (`atlasFileName`): the mod's file when the mod is on and has one, else
/// `classic`. `item` is `None` for an empty hand; it carries what [`modded_weapon_filename`] reads.
pub fn atlas_file_name<'a>(
    item: Option<(i64, bool, bool, &[Enchantment])>,
    classic: &'a str,
    enabled: bool,
) -> &'a str {
    match item {
        Some((t, enchanted, artifact, e)) if enabled => match modded_weapon_filename(t, enchanted, artifact, e) {
            "" => classic,
            name => name,
        },
        _ => classic,
    }
}

/// The names a frame's custom texture is looked up by (`customTextureNames`): the double-scale `w_` name first.
pub fn custom_texture_names(file: &str, record: i64, frame: i64, metal: &str, double_scale: bool) -> Vec<String> {
    let metal = if metal.is_empty() { String::new() } else { format!("_{metal}") };
    let plain = format!("{file}_{record}-{frame}{metal}");
    if double_scale {
        vec![format!("w_{plain}"), plain]
    } else {
        vec![plain]
    }
}
