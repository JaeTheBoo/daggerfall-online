# Cyrodiil's Tiers

Online, Cyrodiil is cut into four tiers round the Imperial City: the Borderlands, the Wilds, the Heartlands and the
Heart. Foes grow stronger and loot richer toward the Heart. Each tier has elite halls that move every day and
two Greater Giants. A fast journey into a tier costs gold. No player may attack another on the tiers: the open PvP zone
is the Eltheric Ocean's alone (`11-Multiplayer/Wild-Zone.md`). Offline, Cyrodiil is a province like the others.

## How it works

**The mask** (`src/systems/wild/cyrodiilZone.js`, `src/systems/wild/wildMask.js`). Every map pixel the world's grid puts
in the Imperial Province, and the water it holds (Lake Rumare, the Niben), on a grid of four-pixel cells. Its walk asks
the land's law for this one province (`src/world/tamriel/tamrielLand.js` `isProvinceAt`), so no other province's coast is
made for it. The held map draws its lines without the mask, so its first open never waits for one.

**The tiers** (`wildMask.js` `centredRings`). The tiers lie round the Imperial City (`cyrodiilZone.js` `tiersCentre`).
A cell's way out is its distance from the city against its depth from the province's edge. The cells nearest the city
on that measure are the Heart, a sixteenth of the province. The next three sixteenths are the Heartlands, the next five
the Wilds and the last seven the Borderlands. These are the shares of four rings of equal width on a round ground
(`CENTRED_RING_SHARES`). The Heart reaches farthest where the land is deepest, north of the city. A cell keeps its depth
from the edge, which a Greater Giant's leash reads. The mask is built from the traced picture in the held map's idle job
(`src/ui/tamrielInk.js` `tracedSteps`). Online there is no mask until the trace lands, so every client cuts the same
tiers.

**The flag** (`src/systems/wild/wildZone.js` `setTierHere`). Each online frame the tiers' host
(`src/scenes/cyrodiilTiersHost.js`) sets the tier under the player's feet. The street's foe pool reads it at a spawn,
never the open zone's flag (`wildHere`), so no PvP law reads Cyrodiil. On the open sea the same flag carries the sea's
ring. The flag also names its ground (`tierGround`), which sets how hard a foe hits.

**Foes and loot.** A tier's foe has four times its health and twice its blows, each times its tier's share
(`applyWildFoe`, `CYRODIIL_FOE_DAMAGE_MULT`). That is x5 health and x2.5 blows at the Borderlands, up to x8 and x4 in
the Heart. Elites, champions and Greater Giants take it too, and a hall's foes alike. The open sea's foes hit twice as
hard (`tierFoeDamageMult`). Packs are four times as many: the street pool's cap (`encounterCap`) and a band born on the
tiers (`wildBornHere`). They do not grow further with a player's level (`05-Combat/Harder-Enemies.md`). Its drop chance, rarity odds and gold run at the tier's share (`wildLootOpts`). A foe stood by
another player is bounded as a tier's (`src/scenes/grantHost.js` `wildAbout`).

**A weaker Disintegrate** (`src/systems/spell/instantDeath.js`). On a strong foe of a tier it keeps a quarter of its
chance, rolled once a spell: a class foe, or a creature of level 13 or more. A common creature and the open sea's foes
meet its whole chance. An elite still takes none.

**On the game server** (`game-server/src/tierFoes.js`). The server holds a cell's foes: their health, the blows on them
and by them, and their bodies. It reads the tier itself, under where it believes the asker's body stands: the open sea's
ring there, else Cyrodiil's tier from the same mask, built as each thread warms. The page's word of the tier counts for
nothing. The server's copy wears the tier's strength, its ground's blows included (`tierMark`), after an elite's or a
champion's mark and before a mini boss's health (`src/systems/dungeon/foeMarks.js` `wearStreetMarks`). Its body rolls at
the tier's share (`src/scenes/roomBaseRoll.js`). An ally takes no tier. A building's room has no map pixel, so its foes
stand untiered on the server.

**The elite halls** (`src/systems/wild/wildDungeons.js`, `src/scenes/zoneHallsHost.js`). Each real day, by the relay's
clock, ten, eight, six and four halls stand in the four tiers, on empty ground near each tier's middle, never a
graveyard. A hall is an elite clone of a real dungeon on its own map id lane. Its low foes are swapped for its tier's
high ones. Each player stands in their own instance of a hall, and a party in its leader's, as at every dungeon
(`11-Multiplayer/Instances.md`). Leaving a hall locks it for an hour (the hub's `wdun` lock), whichever room the
player stood in. The province's other dungeons are sealed online.
A capital's castle, an Abyss Dungeon, an Ocean Hole's abyss and a dungeon a running quest names stay open. No
spawned dungeon stands on the tiers, on the page or the game server.

**A hall on the game server** (`src/world/zoneHallPlace.js`, `game-server/src/madeDungeons.js` `zoneHallAt`). The relay
gives a hall's rooms to the game server, as it gives every dungeon the port makes (`11-Multiplayer/Server-Combat.md`).
The server reads the hall's pixel from its map id and builds the clone the page builds, from the same template, place
and salt. The day's picks read the page's places, so the server cannot know them. It builds a hall on any pixel where
one may stand on the tiers, at that cell's tier (`wildHallRingAt`). It swaps the low foes as the page does, then puts the
tier on each foe but an ally (`tierFoes.js` `hallTier`). The hall's loot and respawn run as a tier's. A chest's lock is
the same on the page and the server on every visit.

**The Greater Giants** (`src/systems/wild/wildGiants.js`). Two per tier wander by the relay's clock, the same for
everyone, and are marked as skulls on the maps. A Greater Giant is four times a giant's size, with ten times the health
and four times the blows of a giant of its tier. At half health it calls ten giants. It cannot leave the province and
walks back when the player leaves (`src/scenes/giantLeash.js`). A death is the hub's: down for half an hour for all.
It takes no instant death (`06-Systems/Systems-Arc.md`).

The page names a Greater Giant's index in its ask (`gg`), and the server checks what it can. The path reads the page's
places and its own countryside, so the server cannot walk it. It refuses a giant whose tier lies more than one tier
from the asker's, one on the sea, a second copy while one stands on its thread, and one felled there in the last 29
minutes. Its copy has a Greater Giant's health and blows, and its body carries an elite's drop twice.

**Travel** (`src/systems/wild/cyrodiilTiers.js` `cyrodiilJourney`). A fast journey that lands in a tier costs 2,500,
5,000, 10,000 or 15,000 gold by the tier, and one may go every ten minutes. Leaving is free. Teleports pay nothing.

**The maps** (`src/ui/wild/wildMapInk.js`, `src/ui/wild/wildZoneMap.js`). The world map lays a fog over the tiers
inside a red line on the province's edge. Each tier's fog is a step denser and redder than the one outside it, so the
tiers read apart with no line between them. The key's Tiered lands button, or V on the tiers, opens the tiers' map:
each tier washed, the fog a breath over it, and a legend with the four tiers and their laws. The halls, their locks
and the giants are marked. The HUD shows the tier as a tile, and a crossing is said on screen.

## Rules

- Cyrodiil's tiered areas come back without PvP (the owner).
- A tier's foes have four times their health and twice their blows, times its share, and its packs are four times as
  many (the owner).
- A tier's strong foes are immune to instant death, as elites are (the owner).
- Elite halls (10, 8, 6, 4), two Greater Giants per tier, the tiers on the map and the tier fee all come back (the
  owner).
- A hall is an instance for each player or party, as every other dungeon is (the owner).
- The world map marks the tiers with a fog and a red line, never dotted lines (the owner).
- Online alone, as before (the owner).

## Daggerfall Unity

DFU's world stops at the Iliac Bay. Every rule here is the port's own.

## Code and tests

- `src/systems/wild/cyrodiilZone.js`, `cyrodiilTiers.js`, `wildMask.js`, `wildDungeons.js`, `wildGiants.js` - the law
- `src/scenes/cyrodiilTiersHost.js`, `zoneHallsHost.js`, `giantLeash.js` - the scene's wiring
- `src/world/zoneHallPlace.js` - a hall's place, the same on the page and the game server
- `src/ui/wild/wildMapInk.js`, `src/ui/wild/wildZoneMap.js`, `src/ui/heldMap.js` - the maps
- `game-server/src/tierFoes.js` - the server's tier, its halls' foes and its Greater Giants
- `game-server/src/madeDungeons.js` `zoneHallAt` - the server's hall
- `test/systems/wild/cyrodiiltiers.test.js`, `zonemasksteps.test.js`, `wildfree.test.js`
- `test/server/gameserver_tierfoes.test.js`, `gameserver_zonehalls.test.js`
