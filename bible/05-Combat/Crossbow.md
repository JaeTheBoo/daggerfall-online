# Crossbow

A one-handed ranged weapon that can be carried in pairs. It looses Crossbow Bolts, is scored on Archery and is made in
six metals: Iron, Steel, Silver, Elven, Dwarven and Mithril, each its own model and colours. Shops sell it and its
bolts, and the random weapon roll finds both. The art is the owner's: the first-person frames are Crossbows Pack 1, and
everything else is rendered from the owner's `Crossbows.blend`.

## How it works

- **The items** (`CROSSBOW_TEMPLATES`, `src/systems/crossbow.js`; the numbers on the leaf
  `src/characters/crossbowIds.js`). The Crossbow is template 564: 3 kg, 220 gold before its metal, one-handed, rarity
  1, damage 5-16. The Crossbow Bolt is template 565: a stackable round with no weight and no metal, registered as
  ammunition. Every mint keeps the crossbow to its six metals (`crossbowMetal`): a finer metal asked for is made as
  Mithril, and a crossbow that holds one is drawn as Mithril in first person, in a list and on the doll. The bolts
  are minted by the arrow's arm of `createWeapon`, a stack of 1-20. The item maker refuses the bolts as it refuses
  the Arrow (`itemMakerFilter`), and the item law finds a maker's row on one.
- **The type and the hands.** `weaponTypeForItem` answers Crossbow (21) or Crossbow_Magic (22). `isShooterType` covers
  the guns and the crossbow; `isGunType` stays the guns' alone, so no orb, Pellet or gun power reaches it.
  `getItemHands` answers Either, and two crossbows are a pair (`DUAL_GUN_TYPES`). A crossbow beside a Pistolet is not:
  `handsModeOf` answers Single for two shooters of two kinds.
- **The machine.** It fires on the Pistolet's lane (`_pistolsFor`, `src/combat/playerWeapon.js`), one crossbow or a
  pair, with its own row (`CROSSBOW_FEEL`, `src/combat/crossbowFeel.js`): seven frames at 7 fps, the bolt leaving on
  the second, then 0.6 s held before the next. One crossbow looses every 1.6 s; a pair takes turns, one bolt a second.
- **The first-person art** (`src/combat/crossbowArt.js`). One strip a metal, `public/art/crossbow/crossbow-<metal>.png`:
  the rest frame, then the loose, the string forward, two frames lowered to span, the spanned frame and the bolt laid.
  Each cell is the owner's 218x156 frame with its pixels unchanged, and the stock past its right and bottom edges
  rendered from the .blend through the same camera. The anchor is the rest frame's own box, so a bob or a slide never
  shows a cut edge. The frames draw the reload, so the crossbow is not lowered while it reloads. It has no flash and
  lights nothing.
- **The pair's art.** A crossbow held as one hand of a pair draws from its metal's pair strip,
  `crossbow-<metal>-pair.png` (`pistolLane.js` `artOf`). It is the same seven-frame cycle, rendered from the .blend
  with the crossbow farther off and to the side: about two thirds of one alone's size. Each hand plays its own cycle.
  Through every frame the right crossbow stays right of the middle and the left one is its mirror, so the two never
  meet. A crossbow beside a blade draws the pair's art too.
- **At a run** (`src/combat/crossbowSprint.js`), with the forge's art on: one crossbow is carried low across the
  chest in both hands, as the Thunderlock is (`gun/gunSprint.js`), a six-frame stride on the head bob's clock. The
  hands wear the gauntlets worn. Without the studio's layers the metal's strip in the bare glove stands
  (`crossbow-<metal>-sprint.png`). A pair keeps its own frames.
- **The sounds** are Daggerfall's own: the bow's loose for the shot, the bow's equip as the prod is spanned, a short
  blade's equip as the bolt is laid. Drawn, it sounds as a bow.
- **The bolts.** A shot spends a bolt (`ammoTemplateFor`). A bolt that strikes a foe lodges in its pack as an arrow
  does, and one that strikes the world stays there to pick up (`stickArrow`, `src/combat/arrowFlight.js`). Out of
  bolts, the crossbow is put away with "You have no bolts." The HUD's arrow counter counts bolts while a crossbow is
  drawn in either hand. A bout on the sand hands spent bolts back (`QUIVER_TEMPLATES`).
- **Shops and loot.** Both templates are on the Weapons shelves and in the random weapon roll as DFU's custom items
  are. A shelf's roll that draws the bolts mints a stack by the arrow's arm. Every counter that sells weapons also
  carries bolts beside its arrows, half the arrows' stack (`shopBoltStack`, `src/systems/shopStock.js`). No enchanted
  item is minted on a bolt.
- **The pictures.** Archive 564 holds three records a metal: the inventory picture from above, and the doll's
  pictures, the crossbow hanging muzzle down along the leg from each fist, with the fist's gap cut across the stock.
  Archive 565 holds the bolt's. All are stand-ins, so they take no dye.
- **Third person.** The layered body draws it as its own shape (`xb`, `src/player/eyeOfTheBeholder/layeredWeapon.js`)
  and looses it from the hip, as it does a Pistolet.
- **The sprite forge.** Each metal's crossbow is a forge layer (`crossbow_iron` .. `crossbow_mithril`), drawn on
  both bodies in the bow's frames, in its own colours. At a run it is carried at port arms, its butt by the right hip
  and its prod up by the left shoulder (gunplay.py `xbowrun`). A forged foe carrying one draws its class archive composed with
  it, in an archive of its own from 57344 (`src/systems/studioArt/forgeCrossbows.js`,
  [Sprite Forge](../07-Rendering/Sprite-Forge.md)).

## Rules

- The crossbow is one-handed and can be carried in pairs (the owner).
- Its metals are the owner's six, each its own model and colours, never dyed (the owner).
- It is sold and found, and its bolts are its own, sold and found as arrows are (the owner).
- The item law knows both templates (`CUSTOM_TEMPLATE_GROUPS`, `src/systems/item/itemLaw.js`).

## Daggerfall Unity

DFU has no crossbow. It is a custom template fired on the port's own pistol lane, not DFU's bow machine. Its frames
come from a strip, not a `WEAPON*.CIF`. DFU's class sprites hold no crossbow: the layered body and the sprite forge
draw it.

## Code and tests

- `src/systems/crossbow.js`, `src/characters/crossbowIds.js` - the items, the pictures
- `src/combat/crossbowFeel.js`, `src/combat/crossbowArt.js` - the first-person row and art
- `src/combat/playerWeapon.js`, `src/combat/weapon/weaponRig.js`, `src/combat/gun/pistolLane.js` - the lane
- `test/systems/crossbow.test.js` - the item, the pair, the machine, the art, the bolts, the shelf and the law
- `src/systems/studioArt/forgeCrossbows.js`, `tools/sprite-forge/models/crossbows.blend`,
  `test/systems/studioArt/forge_crossbows.test.js` - the forged crossbows' layers and archives

## Open

- The Morrowind arms have no crossbow model of their own (`ownWeaponModelFor`); the .blend's model is the source for
  one.
- No foe's equipment table carries a crossbow yet. The forge draws one for any forged foe that carries it.
