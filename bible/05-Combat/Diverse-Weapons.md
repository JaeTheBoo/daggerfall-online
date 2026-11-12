# Diverse Weapons

Diverse Weapons asks for a first-person sprite set for each weapon template, where the classic art has one per weapon
class. The feature and its names come from RealAKP's DFU mod Diverse Weapons 1.7.3 (its script by RealAKP and
Kirk.O, MIT). The game carries no set: a held weapon is drawn by the forge (`07-Rendering/First-Person-Forge.md`),
and the mod's own pictures answer only from a copy the player attaches. It is on by default in the Mods pane.

## How it works

- **The mod is one line**: it sets DFU's `FPSWeapon.moddedWeaponHUDAnimsEnabled`. Everything that switches on is DFU's
  own, so the feature is DFU's law gated on the mod's switch (`moddedWeaponHUDAnimsEnabled`,
  `src/combat/diverseWeapons/diverseWeapons.js`).
- **The file name** (`moddedWeaponFilename`) is DFU's `WeaponBasics.GetModdedWeaponFilename`: the named artifact
  CIFs, `<NAME>MAGIC.CIF` while enchanted, `<NAME>.CIF`; a custom template answers none. `atlasFileName` is DFU's
  `GetWeaponTextureAtlas` choice. Each frame is asked by DFU's `<FILE>_<record>-<frame>_<Metal>` spelling and drawn
  into the classic record's box.
- **Two lanes, one law.** The classic sprite (`src/combat/fpsWeapon.js`, `loadFpsWeaponArt`) and the Weapon Widget
  clone both ask the same functions.
- **A miss is the forge's.** With nothing attached every name misses, so the forge's frame draws, with its wear, its
  sway and its left hand. An enchanted weapon swings the forge's plain sheet under the arcane outline
  (`weaponRig.js` `forgeEnchanted`), never Daggerfall's enchanted sheet.
- **A player's own copy** of the mod, attached through the textures pick, answers first while the mod is on: its
  bundle by GUID, or a loose PNG of a name (`src/combat/diverseWeapons/diverseWeaponsAssets.js`), as DFU's
  `TryImportCifRci` reads one. It keeps its own enchanted set (`diverseWeaponsArtAttached`).
- **The icons.** Weapon icons (archives 233 and 234) are the forge's doll pictures, asked by DFU's `GetItemImage` name
  with the item's dye (`07-Rendering/Forge-Doll.md`); Silver asks the bare name.
- **The Weapon Widget preset** (`DIVERSE_WEAPONS_WIDGET_PRESET`, `withDiverseWeaponsPreset`): the mod's recommended
  Weapon Widget settings as a literal table, laid over the player's own while the mod's `WeaponWidgetPreset` switch is
  on, so turning it off gives theirs back. Weapon Widget's `Enabled` is never in it. Under the preset, the doubled
  idle's offset applies only where the box is really doubled (DoubleScaleTextures without TrueTextureSize, on a `w_`
  hit).

## Rules

- The forge's frames win (the owner): the game paints no per-weapon set of its own, so one forge sword serves every
  long blade and one forge axe both axes.
- The preset is off by default, so the frames move with Weapon Widget's own defaults (Mac).
- A drawn copy wearing a Wardrobe look is no artifact: it swings the look's file (`04-Characters/Wardrobe.md`).

## Daggerfall Unity

The asking is DFU's own law (`FPSWeapon`, `WeaponBasics`, `TextureReplacement`, `ItemHelper.GetItemImage`).
Departures: a miss draws the forge's frame, not the classic one; the preset is laid over rather than overwriting; a
look copy swings the look's file; the icon key carries the dye.

## Code and tests

- `src/combat/diverseWeapons/diverseWeapons.js` - the switch, file names, preset
- `src/combat/diverseWeapons/diverseWeaponsAssets.js` - the door to a player's attached copy
- `test/combat/weapon/dw1_diverseweapons.test.js`, `test/combat/weapon/auditdw.test.js` - the law, both lanes
- `test/tooling/dw2_shipped.test.js` - nothing of the mod in the tree; `test/systems/dw3_icons.test.js` - the icon
  doors by dye

## Open

- Archives 513 and 514 (Roleplay & Realism: Items' custom items) are not asked for; a few `w_` names misspelt in the
  mod's file list are dead.
- Opening an attached bundle takes about 10 s once, in a worker; the forge's frames draw meanwhile.
