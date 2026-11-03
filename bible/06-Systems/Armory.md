# The Armory

The Armory is the game's own catalog of weapons and armour, in place of Daggerfall's. A piece is a form (a Longsword,
a Hauberk, a Kite Shield) made of a material (Ebony, Moonstone, Dragonscale). Materials are Tamriel's own, under
their own names, in the professions' seven tiers. The catalog, its numbers, its art key and the map from Daggerfall's
pieces are law today. Nothing mints a piece yet: loot, shops, foes and the stations still make Daggerfall's (Open).

## How it works

### Materials

`ARMORY_MATERIALS` in `src/systems/armory/armoryMaterials.js` holds 26 materials:

| Tier | Metal | Hide, shell or crystal | Wood |
|---|---|---|---|
| 1 | Iron | Chitin | Pine |
| 2 | Steel | Leather, Fur | Oak |
| 3 | Silver | Bonemold | Cherry |
| 4 | Moonstone, Dwarven | | Teak |
| 5 | Mithril | Glass, Hardened Leather, Dreugh | Mahogany |
| 6 | Adamantium, Ebony, Orichalcum | Stalhrim, Dragonscale | Ironwood, Ghostwood |
| 7 | Daedric | | |

- **Four axes.** A material spends points on four axes of 0 to 7. Might is a weapon's edge and an armour's guard.
  Lightness lowers weight. Durability raises condition. Arcana raises enchantment power.
- **The tier budget** (`TIER_BUDGET`): every material in a tier spends the same points, 6 at tier 1 to 20 at tier 7.
  So a tier holds equals that differ: Adamantium lasts, Orichalcum bites, Stalhrim holds magic, Ebony balances.
- **What it makes** (`makes`). Metals make every weapon, mail, plate and shields. Hides make light armour and shields.
  Woods make bows, crossbows and staves. Chitin, Glass, Bonemold, Dreugh and Stalhrim each make their own few.
- **Strike** (`strike`). Each material reads as one of Daggerfall's ten metals to the laws that still speak them: a
  foe's least metal to hit, a class's forbidden metals. Silver keeps its bane of undead and werecreatures.
- **Sources** (`sources`): the ingots, hides and planks the professions already make. Glass comes from Malachite.
  Bonemold and Stalhrim have no source yet.

### Forms

`ARMORY_FORMS` in `src/systems/armory/armoryForms.js` holds 20 weapon forms and 25 armour forms, one template each in
700 to 799.

- **Weapons**: Dagger, Shortsword, Arming Sword, Sabre, Scimitar, Longsword, Katana, Greatsword, Hand Axe, War Axe,
  Battle Axe, Halberd, Mace, Flail, Warhammer, Staff, Spear, Short Bow, Long Bow, Crossbow. Each names its skill, its
  hands, its damage span and its first-person swing.
- **Swings.** A form swings one of the classic sheets `src/combat/fpsWeapon.js` draws until the forge makes its own
  (`07-Rendering/Studio-Art.md`). The Halberd, Spear and Crossbow have no sheet yet: each names the swing it `awaits`,
  is not ready (`formReady`), and nothing mints it.
- **Armour** comes in three constructions for every slot. Light: Cap, Jerkin, Bracers, Gloves, Leggings, Boots. Mail:
  Coif, Hauberk, Spaulders, Mitts, Chausses, Sollerets. Plate: Helm, Cuirass, Pauldrons, Gauntlets, Greaves, Sabatons.
  Four shields: Buckler, Round, Kite and Tower.

### A piece

`armoryPiece` in `src/systems/armory/armory.js` gives a form made of a material its numbers, or null if that material
cannot make that form. There are 555 pieces; 512 are ready.

- **Edge**: might minus one, added to each blow and ten times to the to-hit, as Daggerfall's metal modifier is.
- **Guard** (`GUARD`): plate is Daggerfall's own plate ladder, 7 to 21. Light starts at leather's 3 and mail at chain's
  6, each on lower rungs. A shield's guard is its form's, 1 to 4, as Daggerfall's is.
- **Weight**: the form's times x1.25 to x0.5 by lightness, to the nearest quarter kilogram.
- **Condition**: the form's pool times 1 to 8 by durability. Every weapon form wears from the one weapon pool.
- **Enchantment**: Daggerfall's own eight multipliers, -25% to +200%, by arcana.
- **Worth**: the form's price, times three, times the tier's worth (`TIER_WORTH`), x1 to x512.

### The art key

Every view finds a piece's picture by `artKey`, `<form>.<material>`: `longsword.ebony`, `hauberk.mithril`. The
first-person forge, third-person sprites, icons and dropped items each look up that one key.

### From Daggerfall's pieces

`fromDaggerfall` in `src/systems/armory/armoryConvert.js` maps every Daggerfall weapon and armour piece, and Roleplay
& Realism's, to its nearest piece.

- **Weapons** keep their skill, hands and metal. The Tanto joins the Dagger, the Wakizashi the Shortsword, the
  Broadsword is the Arming Sword, and the Claymore and Dai-katana join the Greatsword. Daggerfall's one-handed Battle
  Axe is the War Axe; its two-handed War Axe is the Battle Axe.
- **Armour** keeps its slot. Leather is light leather, chain is steel mail, and plate is plate of its metal. Roleplay
  & Realism's Mail and Brigandine are mail of their metal; its light set's Fur is fur.
- **Not converted**: arrows, and the game's own weapons (the guns, the Hand Wraps).

## Rules

- **Our own armory** (the owner). Weapons and armour are the Armory's forms and materials, not Daggerfall's.
- **Every piece converts** (the owner). Each owned Daggerfall piece becomes its nearest Armory piece.
- **Lore materials, own names** (the owner): Moonstone is Moonstone, not "Elven".
- **Sideways** (the owner): materials differ by trade-offs inside the ceiling, a tier's equals spending one budget.
- **Own forms, new swings** (the owner). A form without a swing waits for the forge and is never minted unready.
- **Ids are identity.** A material's `id` and `code` and a form's `id` and `templateIndex` are never renumbered.

## Daggerfall Unity

Daggerfall's catalog is `ItemTemplates.txt` with `WeaponMaterialTypes` and `ArmorMaterialTypes`
(`src/characters/weapons.js`, `src/systems/armorMaterials.js`), whose metals form one ladder. Departures: the forms and
materials are the game's own; a material is four axes on a tier's budget rather than a rung; light and mail armour take
their material's guard, where Daggerfall fixes leather at 3 and chain at 6; weight rounds a half quarter up; and the
axe names swap.

## Code and tests

- `src/systems/armory/armoryMaterials.js` - the materials, the tier budget, Daggerfall's metals
- `src/systems/armory/armoryForms.js` - the forms, the swings, readiness
- `src/systems/armory/armory.js` - a piece's numbers, name and art key
- `src/systems/armory/armoryConvert.js` - Daggerfall's pieces to the Armory's
- `test/systems/armory/armory_catalog.test.js` - the roster, the budget, the ceiling, the joins to swings, skills and
  slots, the reserved templates
- `test/systems/armory/armory_convert.test.js` - every Daggerfall piece converts and keeps its slot, hands, skill and
  strike
- `tools/mutants/armory1.json`

## Open

- **Minting**: an Armory piece as an item (its template rows, the item law, the ledger's print, the wire's bounds,
  names in every language) and the law sites that read a piece's numbers.
- **Crafting**: the anvil, loom and bench make forms from materials, in place of Daggerfall's templates.
- **Loot, shops, foes and starting kits** roll Armory pieces.
- **Art**: the forge's frames and third-person sprites keyed by `artKey`; until then a piece borrows a classic picture.
- **Conversion**: every owned piece converted once, on the service and in saves, with the ledger's prints moved.
  Artifacts keep their powers; whether their bases convert is the owner's call.
- **Sources**: Bonemold and Stalhrim nodes; bolts for the Crossbow; Hardened Leather from tier 4 to 6 hides.
- **Traits**: Silver's bane is the one trait; others (Fur's warmth, Stalhrim's frost) wait for the systems they touch.
