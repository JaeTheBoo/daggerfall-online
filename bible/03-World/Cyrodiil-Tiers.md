# Cyrodiil's Tiers

Online, Cyrodiil is cut into four tiers by depth from the province's edge: the Borderlands, the Wilds, the Heartlands
and the Heart. Foes grow stronger and loot richer toward the Heart. Each tier has elite halls that move every day and
two Greater Giants. A fast journey into a tier costs gold. No player may attack another on the tiers: the open PvP zone
is the Eltheric Ocean's alone (`11-Multiplayer/Wild-Zone.md`). Offline, Cyrodiil is a province like the others.

## How it works

**The mask** (`src/systems/wild/cyrodiilZone.js`, `src/systems/wild/wildMask.js`). Every map pixel the world's grid puts
in the Imperial Province, and the water it holds (Lake Rumare, the Niben), on a grid of four-pixel cells. A cell's
depth from the edge sets its tier: the outer quarter of the deepest depth is the Borderlands, the last quarter the
Heart. The Imperial City stands in the Heart. The mask is built from the traced picture in the held map's idle job
(`src/ui/tamrielInk.js` `tracedSteps`). Online there is no mask until the trace lands, so every client cuts the same
tiers.

**The flag** (`src/systems/wild/wildZone.js` `setTierHere`). Each online frame the tiers' host
(`src/scenes/cyrodiilTiersHost.js`) sets the tier under the player's feet. The street's foe pool reads it at a spawn,
never the open zone's flag (`wildHere`), so no PvP law reads Cyrodiil. On the open sea the same flag carries the sea's
ring at its own strength.

**Foes and loot.** A tier's foe stands its share more health and blows: x1.25 at the Borderlands to x2 in the Heart
(`applyWildFoe` with `CYRODIIL_FOE_STRENGTH`), elites and champions too. Its drop chance, rarity odds and gold run at the
same share (`wildLootOpts`). Packs keep their usual size. A foe stood by another player is bounded as a tier's
(`src/scenes/grantHost.js` `wildAbout`).

**The elite halls** (`src/systems/wild/wildDungeons.js`, `src/scenes/zoneHallsHost.js`). Each real day, by the relay's
clock, ten, eight, six and four halls stand in the four tiers, on empty ground near each tier's middle, never a
graveyard. A hall is an elite clone of a real dungeon on its own map id lane. Its low foes are swapped for its tier's
high ones. Leaving a hall locks it for an hour (the hub's `wdun` lock). The province's other dungeons are sealed online.
A capital's castle, an Abyss Dungeon, an Ocean Hole's abyss, a dungeon a running quest names and a province start's
dungeon stay open. No
spawned dungeon stands on the tiers, on the page or the game server.

**The Greater Giants** (`src/systems/wild/wildGiants.js`). Two per tier wander by the relay's clock, the same for
everyone, and are marked as skulls on the maps. A Greater Giant is four times a giant's size, with ten times its health
and four times its blows over its tier's share. At half health it calls ten giants. It cannot leave the province and
walks back when the player leaves (`src/scenes/giantLeash.js`). A death is the hub's: down for half an hour for all.

**Travel** (`src/systems/wild/cyrodiilTiers.js` `cyrodiilJourney`). A fast journey that lands in a tier costs 2,500,
5,000, 10,000 or 15,000 gold by the tier, and one may go every ten minutes. Leaving is free. Teleports pay nothing.

**The maps** (`src/ui/wild/wildZoneMap.js`). The world map draws the tiers' lines; the key's Tiered lands button, or V
on the tiers, opens the tiers' map: each tier washed, a legend with the four tiers and their laws. The halls, their
locks and the giants are marked. The HUD shows the tier as a tile, and a crossing is said on screen.

## Rules

- Cyrodiil's tiered areas come back without PvP (the owner).
- A tier's foes are its share stronger: x1.25 to x2, not the open sea's x4; packs keep their size (the owner).
- Elite halls (10, 8, 6, 4), two Greater Giants per tier, the tiers on the map and the tier fee all come back (the
  owner).
- Online alone, as before (the owner).

## Daggerfall Unity

DFU's world stops at the Iliac Bay. Every rule here is the port's own.

## Code and tests

- `src/systems/wild/cyrodiilZone.js`, `cyrodiilTiers.js`, `wildMask.js`, `wildDungeons.js`, `wildGiants.js` - the law
- `src/scenes/cyrodiilTiersHost.js`, `zoneHallsHost.js`, `giantLeash.js` - the scene's wiring
- `src/ui/wild/wildZoneMap.js`, `src/ui/heldMap.js` - the maps
- `test/systems/wild/cyrodiiltiers.test.js`, `zonemasksteps.test.js`, `wildfree.test.js`
