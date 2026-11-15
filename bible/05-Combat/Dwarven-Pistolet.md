# The Dwarven Pistolet

The port's second gun: a one-handed Dwemer flintlock-style pistol that spends the Thunderlock's Dwemer Pellet, so two
of them (or a Pistolet and a blade) make a pair. It is not found as loot; players who hold one keep it. Its feel
is tuned in the pistol lab (`Pistol-Lab.md`), which runs the same code.

## How it works

- **The item** (`PISTOLET_TEMPLATES`, `src/systems/pistolet.js`): template and art archive 562
  (`PISTOLET_TEMPLATE`, `src/characters/thunderlockIds.js`), 2.5 kg, 260 gold, damage 4-15 (`PISTOLET_SPAN`, stated
  once on the leaf), Archery, either hand. It spends the Dwemer Pellet (`ammoTemplateFor`) and fires the same shock orb.
- **Guns answered together.** Every reader that asks about a gun rather than one gun answers for both: `isGunTemplate`,
  `isGunType` (`src/combat/fpsWeapon.js`), the technique family (Piercing Shot), the siege referee, the item law, the
  icons. An element line glows on each pistol of a pair and lands its damage on a shot as on a swing. Its name says its
  metal once.
- **One gun in first person.** The pistol lab's strip and viewmodel draw it (`src/combat/gun/pistolStrip.js`,
  `src/combat/gun/pistolViewmodel.js`, wired by `src/combat/gun/pistolLane.js`): the owner's six frames
  (`public/art/pistol-frames.png`, 88 x 113 a frame), placed by `PISTOLET_FEEL` (`src/combat/gun/gunFeel.js`), raised
  -60. A player's own strip (the Replacements pane) is cut and placed the same way. A Pistolet takes the room's light.
  Each frame's forearm is carried past its canvas along the arm's lean so the sprite never shows an unfilled edge.
- **The forge's frames**, drawn only with the Daggerfall Online art on and no strip of the player's (`specs/PISTOLET.json`):
  the gun in the right hand, high on the grip, its barrel forward to the crosshair, cut from the bottom right of the
  320 x 200 screen, 200 x 150 (`FORGE_PISTOL_STRIP`). The hand wears the gauntlets worn, as the Thunderlock's do
  (`src/combat/gun/gunForge.js`); without the studio's layers the forge's bare-glove strip stands
  (`public/art/pistol-forge-frames.png`), and without that the owner's. The shot throws a blast of lightning, the
  priming flashes in the pan, and the muzzle flips up; smoke rolls off after. The frames sit flush in the corner at
  their own size, sunk the kick's height (`PISTOLET_FORGE_POSE`).
- **At a run**, with the forge's frames drawn, it is held up, muzzle to the sky, a six-frame stride as the Thunderlock's
  carry is (`src/combat/gun/gunSprint.js`, `public/art/pistol-sprint.png`); each pistol of a pair is held so. The
  owner's strip and a player's own are never carried. Its lock falls on the shot as the Thunderlock's does.
- **The pair** (`DUAL_GUN_TYPES`, `src/combat/twoHands/handsLaw.js`). Two machines, one a pistol, each with its own six
  frames and reload (`src/combat/gun/pistolPair.js`). The hands alternate by the flurry law; a pull given to a hand
  still reloading falls to the loaded one; a gun's flurry never skips a frame. The off hand's shot carries the dual
  terms (0.8 damage, Agility's to-hit, 0.8 of a blow), read where the shot lands. A reload is kept through a pair broken
  for a frame. A technique is the lead hand's. A blade and a Pistolet also pair (`Two-Hands.md`).
- **The paperdoll** has both hands' pictures, the forge's renders of the gun (`tools/sprite-forge/gunpics.py`), each
  with the fist's gap cut and hung as the owner hung that hand's (`PISTOLET_PAPERDOLL_OFFSET`, `PISTOLET_DOLL_GRIP`,
  `PISTOLET_ART_RECORDS`). Each is snapped to the player's palette as it is decoded. Every list draws the forge's
  render of the whole gun, nearly level, its lock side out, in each finish (`public/art/pistolet-list.png`).
- **Third person** (`07-Rendering/Sprite-Forge.md`, The guns). The forge's Pistolet is the Morrowind model's parts
  (`tools/sprite-forge/guns3p.py`). It is held up by the shoulder, fired in a duellist's shot and rammed home in a
  reload; a brace is held in both fists and fired right then left (`gunplay.py`). Not drawn, it is holstered at the hip
  across from its hand.
- **The Morrowind arm.** The model is built part by part and painted (`tools/modelPistolet.mjs`, baked by
  `tools/bakePistolet.mjs`). While drawn, the arms are solved onto the pistol in an idle and an aim stance
  (`src/combat/gun/pistolStance.js`, chosen by `holdAs` in `src/combat/gun/gunHold.js`); a pair holds one in each hand,
  the left mirrored.
- **Gilded.** A gold Pistolet a save holds stays lawful as its record's Pistolet era (`SOVEREIGN_PISTOLET_ERA`,
  `src/systems/gilded.js`); the serpent's Gilded record itself is the Ebony Saber. A Legendary
  Pistolet is The Last Lock, the Thunderlock's record.

## Rules

- A dwarven flintlock-style pistol that can be dual wielded, named the Dwarven Pistolet, using the Thunderlock's ammo
  (the owner).
- The lab's values and sounds exactly (the owner); the pistols sit flush in the screen's corner, as the forge drew them.
- Its own stance, idle and active, like the Thunderlock's (the owner).
- Neither gun drops any more; held guns stay the player's (the owner).
- A Morrowind model built from the sprite as a real 3D model (the owner).

## Daggerfall Unity

DFU has no gun and no dual wielding. Departures: the arms solved onto the pistol rather than a borrowed throw clip; the
gun pair and its per-hand reload; the lab's camera shake, tint, Offset and Bob switches, holster and handedness; a
weapon's own Weapon Widget tuning over Diverse Weapons' preset; the doll's two hands for a custom weapon; the forearm
carried past its canvas.

## Code and tests

- `src/systems/pistolet.js` - templates, damage, icons, paperdoll
- `src/combat/gun/` - `pistoletArt.js`, `pistolStrip.js`, `pistolViewmodel.js`, `pistolLane.js`, `pistolPair.js`,
  `pistolStance.js`, `gunFeel.js`
- `tools/pistoletArt.mjs`, `tools/modelPistolet.mjs`, `tools/bakePistolet.mjs` - art and the Morrowind model
- `test/systems/pistolet.test.js`, `test/combat/pistolet_law.test.js` - the item and the pair
- `test/combat/pistolstance.test.js`, `test/combat/gun/pistolport.test.js`, `test/combat/gun/pistoledge.test.js` - the
  stance, the lab's port, the edge

## Open

- The stance was picked on the vendored retail skeleton, not on Morrowind's own bodies.
- The pistol's sounds are the gun lab's clips; a flintlock's own were never searched for.
- The doll's placement waits on the owner's eye.
- Its third-person moves are not rendered into the studio yet, so no look holds it.
- No Legendary of its own: it borrows The Last Lock.
