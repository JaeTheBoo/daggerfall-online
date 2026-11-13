# Beautiful Towns: the town dress

Every town built from Daggerfall's blocks, in every province, stands as Daggerfall lays it and is dressed by our own
law: lamps along its streets, trade goods at its shops, taverns and temples, the zone's plants round its wells, and a
market of our own stalls near its middle. It takes the place of carademono's two town mods, Beautiful Villages of
Daggerfall 1.4.2 and Beautiful Cities of Daggerfall 0.5.0 (OWN-WORK, the owner; their record is in
`01-Overview/Own-Work.md`). No building moves, so every building key is Daggerfall's.

## How it works

- **The law** (`src/world/townDress.js`, pure). `DRESSED_TYPES` names the location types it dresses and how;
  `DRESS_PIECES` the pictures it stands, at the widths Daggerfall draws them; `TRADE_GOODS` a building's goods by its
  type; `WELL_FLORA` the plants round a well by its climate; `STALL_WARES` what a stall sells. Every piece keeps off a
  road, a door's step and the four metres before it (`DOOR_CLEAR_M`), every wall, model and flat, a home's lot, and
  what the town already stands. The answer is the same on every client.
- **The wiring** (`src/scenes/townDressHost.js`, in a town pixel's build). It hands the law the town's walk grid - its
  blocks' cells, ground, wall and painted paths, its yards, its port and its monument carved out - and the models of
  its blocks, then dresses the town before its blocks are drawn. It stands after the yards and the port, so none of
  theirs moves.
- **Our stall** is a model of our own shapes in the capitals' timber and cloth (`buildTownStall`, `TOWN_STALL_MODEL`),
  on the model door behind no switch (`installTownDress`).
- **The stand-ins** (`src/world/townStandIns.js`, `src/world/detStandIns.js`) stand at every boot for the decor
  catalogue: our own pieces for five peer mods the game does not carry, never a copy of a peer's file.
- **The drawn flats.** A flat Daggerfall draws nothing like (a hen, a sheep, a rock dove, a cheese, an easel:
  `DET_FLAT_DRAWINGS`) wears the sprite forge's render of our own model (`tools/sprite-forge/items/standins.py`,
  under `public/art/studio/forge/standins/`). Each drawing has one render, named for the first record that draws it
  (`DET_DRAWN_RENDERS`), fetched when its archive is first asked for. Its canvas is its size, and its subject stands
  on the bottom row, so the drawing's record scale sizes it as a sprite: a texel is 2.5 cm at scale 0. Things on a
  table are seen from a little above; the animals and the easel stand before a near-level eye.
- **Homes made in a pack's layout** (`src/systems/layoutPins.js`). A save's building-keyed records (a bought house and
  its decor, a rented room, a quest site, a Recall anchor, an indoor save) carry the layout they were made in
  (`layoutStampOf`). A record stamped with a retired pack's layout never stands (`recordStands`), and it is never held
  back for a session (`RETIRED_LAYOUT_MODS`): a quest's site and questor are seated again in the town as it stands. A
  house is sold back (`01-Overview/Own-Work.md`, "Homes in a retired layout"). A town's discovered buildings are
  forgotten when its layout moved (`src/systems/discovery.js` `pruneDiscoveryLayouts`).
- **Housing customisation.** A built-in piece can always be taken out (`src/net/decorLaw.js` `DECOR_BASE_KEY_RE`),
  including scenery furniture. A town's coloured bed rests the player as a classic bed does (`classicModelIdOf`).

## Rules

- Our own dress for every town (OWN-WORK, the owner). Missing peers are built as our own (Mac: "Build your own").
- Online the account service keeps the layout each home's town was bought in (`homes.layout`). A claim from a client
  whose town stands in another layout is refused (`src/net/homeLaw.js` `homeLayoutsMatch`). Every home of a retired
  pack's layout was sold back (migration 0215), so every town takes claims in Daggerfall's layout.
- An interior landing takes only a spot with a floor (`src/player/enterExit.js` `interiorLanding`), and a room with
  nowhere to stand says "This house has nothing of value."
- Tamriel: the dress is the same in every province. The towns past the Bay are our own (`Urban-Fabric.md`,
  `Town-Shapes.md`).

## Daggerfall Unity

DFU stands a town's blocks as they are, with no dress of its own. Departures: our dress, and the house sold back for
a home made in a layout no pack stands.

## Code and tests

- `src/world/townDress.js` - the law; `src/scenes/townDressHost.js` - the wiring
- `test/world/townDress.test.js` - the dress: what stands, where, and what it keeps off
- `src/systems/layoutPins.js` - stamps, and the retired layouts no record is held back for
- `src/systems/packHomes.js`, `src/scenes/packHomesHost.js` - a save's houses in a retired layout, sold back
- `test/systems/packHomes.test.js`, `test/server/packhomes_migration.test.js` - the sale, offline and online
- `src/world/townStandIns.js`, `src/world/detStandIns.js` - the stand-ins
- `test/systems/wd3_layoutPins.test.js` - stamps, pins, cached scenes and discoveries
- `test/net/wd3_online.test.js` - the service's layouts
- `test/world/wd3_standins.test.js` - every stand-in; `test/world/standinDoor.test.js` - the drawn flats on the door
- `tools/sprite-forge/items/standins.py`, `tools/sprite-forge/specs/pictures/standins.json` - the drawn flats' models
  and rows
