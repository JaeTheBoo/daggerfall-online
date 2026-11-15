# The Dwarven Thunderlock

The port's own two-handed Dwemer long gun and its ammunition, the Dwemer Pellet: the first item Daggerfall does not
have. It fires a ball of bound lightning on the Archery skill, with a visible reload. It is not found as loot;
players who hold one keep it. Pellets are a rare find. The gun lab (`Gun-Lab.md`) is where its feel is tuned.

## How it works

- **Templates** (`src/characters/thunderlockIds.js`, a leaf that imports nothing): the gun is 560 and the Pellet 561
  (`THUNDERLOCK_TEMPLATE`, `PELLET_TEMPLATE`), past DFU's 288 and Climates & Calories' rows, registered through
  `registerCustomTemplates` (`THUNDERLOCK_TEMPLATES`, `src/systems/thunderlock.js`). DFU's tables are untouched; the
  damage and skill arms sit ahead of the verbatim tables in `src/characters/weapons.js` as named departures.
- **The numbers.** Damage 7-26 (`THUNDERLOCK_DAMAGE`), weight 6.0 (the heaviest weapon), base price 480 on the
  material ladder. The Pellet weighs 0.2, costs 4 and stacks.
- **Skill.** `weaponSkillUsed` names Archery, so every host's ranged gate takes the gun: the loose, the fatigue, the
  Archery and Critical Strike tally, the projectile.
- **A trigger, not a draw.** The swing machine keeps the gun on the melee one-shot (`isBow` false) and takes only the
  ranged half of the bow's laws (`machine.ranged`), with seven frames (`THUNDERLOCK_NUM_FRAMES`,
  `src/characters/weaponStates.js`), 14 frames a second. A shot is followed by the reload: 1.7 s at Speed 50, 0.4%
  shorter a point of Speed above it, never under 1 s (`thunderlockReloadSeconds`, `src/combat/gun/gunFeel.js`).
- **Ammunition** is asked of the weapon (`spendAmmoFor`, `ammoCountFor`, `ammoTemplateFor`): the gun spends a Pellet;
  everything else spends an Arrow.
- **The shot** is an orb, Daggerfall's own spell-missile billboard, not an arrow (`orbArchiveFor`, read by
  `src/combat/arrowFlight.js`), and leaves no shaft to pull out. The muzzle lights the room on the flash
  (`thunderlockMuzzleLight`).
- **First-person art** (`src/combat/thunderlockArt.js`): the owner's seven-frame strip
  (`public/art/thunderlock-frames.png`, 160 x 98 a frame), cut at a fixed stride and drawn at the owner's placement
  (`THUNDERLOCK_ART`: 44% of the screen's width, offset 0.085, raised -11, seated so the shot's kick never shows the
  cut). A player's own strip (the Replacements pane) is cut and placed the same way.
- **The forge's frames** (`src/combat/gun/gunForge.js`), drawn only with the Daggerfall Online art on and no strip of the
  player's: the forge's seven (`tools/sprite-forge/fpguns.py`, `specs/THUNDERLOCK.json`), the gun in both hands with its
  barrel forward to the crosshair. They are cut from the bottom right of the 320 x 200 screen, 200 x 150
  (`FORGE_THUNDERLOCK_STRIP`), and sit flush in its corner, sunk the kick's height (`FORGE_THUNDERLOCK_ART`). The shot
  throws lightning and a shock ring round a white-hot heart, the priming flashes in the pan, and the gun kicks back and
  up; smoke rolls off after. Each frame is the gun's layer (`_Gun`, `_GunGilded`) under the hands in the gauntlets
  worn, dyed as the fists' are. Without the studio's layers the loader reads the forge's bare-glove strip
  (`public/art/thunderlock-forge-frames.png`, `tools/gunStrips.mjs`); without that, the owner's.
- **At a run** (`src/combat/gun/gunSprint.js`), with the forge's frames drawn: running on the ground with the gun idle,
  it is carried low across the chest, its muzzle down and turned out ahead, its top to the eye, a six-frame stride on
  the head bob's clock (the spec's record 1, `public/art/thunderlock-sprint.png`). Into and out of the carry the gun
  dips below the view. The owner's strip and a player's own are never carried; with no sprint strip in, the gun keeps
  its own hold.
- **The lock** falls on the shot: the cock drops forward onto the frizzen, which flips open, and both come back as the
  gun settles.
- **Its looks.** An enchanted gun shimmers blue-violet on the brass and the bright parts (`thunderlockShimmer`). A
  Gilded gun draws its gold-leaf layer; on any other strip its brass is gilded (`thunderlockGildKeep`). A gun whose
  blow carries an element draws the plain frames under the element's outline.
- **The paperdoll** is the forge's render of the gun (`tools/sprite-forge/gunpics.py`): hung from the right fist,
  its muzzle down across the body, the fist's gap cut across its grip, snapped to the player's palette as it is
  decoded (`PAPERDOLL_OFFSET`, `THUNDERLOCK_DOLL_GRIP`). The Hourlock's is the same gun in gold leaf. Every list, the
  inventory and the hotbar among them, draws the forge's render of the whole gun on a diagonal, its lock side out, in
  each finish (`public/art/thunderlock-list.png`, `installThunderlockIcons`).
- **Third person** (`07-Rendering/Sprite-Forge.md`, The guns). The forge builds it in brass and dark steel
  (`tools/sprite-forge/guns3p.py`) and keys its moves (`gunplay.py`): port arms, a walk, an aimed shot with its kick
  and flash, and the coil wound again. Not drawn, it is slung across the back.
- **Morrowind.** With Morrowind's data, the gun is a baked NIF held by its grip (`GUN_GRIP_ATTITUDE`,
  `src/characters/ownModels/ownWeaponModels.js`), and the arms hold it as a long gun: a low ready at rest, the aim in
  combat (`src/combat/gun/rifleStance.js`).
- **Lore** (`GUN_LORE`, shown as its own box in the item's Info): Rourken work; a tonal coil sings one note that
  unbinds the aetherium in a Pellet as lightning; the coil must be wound again (the reload). Two port books,
  *Rourken Thunder* (418) and *The Ketch That Never Lands* (419), tell it (`src/systems/portBooks.js`).
- **Pellets found** (`PELLET_FIND_WEIGHTS`, `rollFinalFinds` in `src/systems/loot/lootRarity.js`): a final find, the
  loot door's last draw, from source tier 1 at a few lists in a hundred at most, 4 to 12 a find
  (`PELLET_FIND_STACK`). It rolls even with the loot ladder off. The Sky-Ketch's hold also pays Pellets.

## Rules

- Called the Dwarven Thunderlock; ammo the Dwemer Pellet; works with Archery (Mac).
- Never for sale: a shop's shelf is built from DFU's group table, which holds no custom template.
- Neither gun drops any more; a held gun is the player's and stays lawful. Its old find stays registered and takes its
  one draw, but mints nothing, so every seeded list draws what it drew (the owner).
- No shop sells Pellets; they are a rare find (the owner). A smith still buys them back.
- The Last Lock, the guns' exclusive Legendary, stays registered so held pieces keep it.
- Held as a rifle on the Morrowind body, idle and ready stances (Mac).
- A left-handed player's gun is drawn mirrored.

## Daggerfall Unity

DFU has no firearm. Everything here is the port's own departure, reached through doors DFU already has: custom
templates, the skill table, the ranged machine, the ammunition question and the spell-missile billboard.

## Code and tests

- `src/characters/thunderlockIds.js`, `src/systems/thunderlock.js` - ids, templates, numbers, finds, lore, sounds
- `src/combat/thunderlockArt.js`, `src/combat/gun/` - art, feel, flash, stance
- `tools/sprite-forge/guns3p.py`, `gunplay.py`, `gunpics.py`, `src/systems/studioArt/forgeGuns.js` - the forge's
  gun, its moves, its doll picture and its look; `test/systems/studioArt/forge_guns.test.js`
- `test/systems/thunderlock.test.js`, `thunderlockart.test.js`, `thunderlockart2.test.js` - the weapon, its art
- `test/systems/pelletsscarce.test.js`, `test/systems/gunlore.test.js` - Pellets, lore
- `test/combat/riflestance.test.js`, `test/combat/mwgunfeel.test.js` - the Morrowind hold and feel

## Open

- The doll picture's placement is the owner's to make.
- Its third-person moves are not rendered into the studio yet, so no look holds it.
