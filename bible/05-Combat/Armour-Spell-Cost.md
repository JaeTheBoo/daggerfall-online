# Armour Spell Cost

Worn armour makes a player's own spells cost more magicka. Plate adds the most, chain half of that, and leather
nothing. The Unburdened affix takes part of it off again. A mage in robes keeps the cheapest spells, and a fighter in
plate pays for the protection. This is online only, and Daggerfall Unity has no such cost.

## How it works

**The cost** (`src/combat/armourSpellCost.js`). Each of the seven pieces of body armour adds a share by its kind, never
by its metal:

| Kind | A piece | A full suit |
|---|---|---|
| Leather and Brigandine | nothing | nothing |
| Chain and Mail | 1.5% | 10.5% |
| Plate | 3% | 21% |

A shield adds nothing. Only the magicka changes: a spell is cast as fast in plate as in robes.

**Unburdened** (`AFFIX_KINDS.unburdened`, `src/systems/loot/lootRarity.js`). An affix of plate and chain alone. It takes
10 to 15% off what the armour adds on a Magic piece, 15 to 25% on a Rare and 25 to 40% on a Legendary. All that a player
wears takes off 75% at most, so plate never costs what leather does. Three Rare pieces of 20% bring full plate from 21%
to 8.4%.

It is a special affix, as thorns is. A found piece of plate or chain rolls either one, and the Enchanter can reroll one
to the other. A Jade gives it on plate and chain as a Prized affix (`Gem-Crafting.md`), and a Master may choose it.
It does not take the place of a piece's one spell affix. A piece crafted before gems mints from its record with the
special affixes of that time.

**Where it stands in the price** (`lootCastCost`, `src/systems/loot/lootPowers.js`). The armour adds its share first.
The spell cost affixes and powers take theirs off that, and a trade-off's price comes last. The one price is the
spellbook's, the readied spell's and the cast's. A foe's spell and a spell cast from an item pay nothing of it. A shop
prices a spell without it.

**In a fight with a player** the duel's own numbers stand alone (`src/combat/pvpArmourCasting.js`,
`11-Multiplayer/PvP-Rework.md`). The two costs are never added together, and Unburdened does nothing there.

**The game server** prices a cast by the same rule on the seat's record (`game-server/src/spells.js`, `bossBlows.js`),
so a page that leaves the cost out runs out of magicka on the server's count.

**The switch** is `spellCost` on the staff page's Settings (`src/net/jewelParts.js`). A page and each thread of the game
server hear it with the gathering tables (`src/net/armourCostSwitch.js`, `src/net/regionalBook.js`). Each asks again
when it prices a cast and its last answer is ten minutes old. At `dev` only developers pay the cost, and the game server
counts none. While it is off, armour adds nothing and Unburdened's line on a card says so.

**What the player sees.** The card of a plate or chain piece has a Spell cost row. The Stats page of the equipment
window says what everything worn adds, with Unburdened in it.

## Rules

- **Only magicka** (the owner). Casting speed stays as it was outside a fight with a player.
- **Plate never casts as cheaply as leather** (the owner).
- **The duel keeps its own numbers** (the owner).

## Daggerfall Unity

A departure. In DFU armour changes neither a spell's cost nor its speed (`FormulaHelper.CalculateTotalEffectCosts`).
Offline the game is as DFU is: no armour adds a cost, and an Unburdened line says that it does nothing.

## Code and tests

- `src/combat/armourSpellCost.js` - a piece's share, the sum and the most Unburdened takes off
- `src/net/armourCostSwitch.js` - whether the cost is on here
- `src/systems/loot/lootPowers.js` `wornArmourCost`, `lootCastCost` - the cost in the price
- `src/systems/item/itemInfo.js` `itemSpellCostLine`, `src/ui/statsCard.js` - what the player reads
- `test/combat/armour_spell_cost.test.js`, `test/systems/unburdened.test.js`, `test/net/regionalbook.test.js`,
  `test/server/gsgathertables.test.js`, `tools/mutants/armour_spell_cost.json`

## Open

- Whether casters in plate run short of magicka once Wellspring gives less a kill. Measure it on the live game before
  the release, and lower the cost if they do.
