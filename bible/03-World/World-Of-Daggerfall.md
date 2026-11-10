# World of Daggerfall

A port of Kamer's mod **World of Daggerfall** 2.0 (Nexus 181), with permission: bandit camps and forts, ruins,
shrines, caves, nature spots and rock fields across the Iliac Bay's wilderness, with bandits, bears and treasure, and a
camp outside Privateer's Hold. The mod is text only: eight C# sources (`vendor/world-of-daggerfall/Scripts/`), 65 prefab
layouts and 2,413 instance lists in 44 region folders. The player meets it wandering the Bay's wilderness.

## How it works

- **The loader** (`src/world/worldOfDaggerfall/worldOfDaggerfall.js` `WodWorld`). One per page, as the mod's
  `LocationLoader` lives for the game. `open` reads the prefabs and region 17's folder; each region the player enters
  appends its folder in event order. Online the list is every folder at once in one order (17, then ascending), so a
  room agrees on the ground the mod levels.
- **The pick** (`src/world/worldOfDaggerfall/wodLocationLoader.js`). When a terrain tile promotes, the whole instance
  list is walked in order, and an instance is refused when the tile already holds a location, the tile is sea, it
  names another pixel, its position is out of range, a road or track crosses the pixel, its prefab is missing or it
  overruns the tile. The first that passes is picked and its ground flattened.
- **Objects** (`src/world/worldOfDaggerfall/wodLocationObjects.js`). `LoadObject` as data: models, flats, lights and
  markers, aligned to the ground (`src/world/groundAlign.js`).
- **Spawners** (`src/world/worldOfDaggerfall/wodSpawner.js`). A marker the player is within 300 of on its first frame
  never springs; otherwise it springs once, the first frame the player comes within 100.
- **Privateer's Hold's camp** (`src/world/worldOfDaggerfall/wodPrivateersHold.js`). The mod's `DungeonExterior` and
  `PrivateersHold` as data: 33 models and the rest of the camp in the `CUSTAA30.RMB` block's frame.
- **Shared online** (`src/world/worldOfDaggerfall/wodShared.js`). The first player to spring a marker owns what it made;
  its foes carry their site key (pixel, objectID, index) and ride the cell stream to the room.
- **Off the roads** (`src/world/road/roadClearance.js`). A site's whole footprint is tested against the painted road
  network in every pixel it reaches. A camp, fort, shrine, ruin, cave or nature spot that reaches a road is refused
  whole at its pick; a rock field or mountain drops only the pieces whose mesh reaches a road.
- **Mountains as massifs** (`src/world/worldOfDaggerfall/wodMassif.js`, stood by `wodMassifStand.js` and
  `src/scenes/wodMassifHost.js`). With the `Mountains` switch on (the default), each Mountains instance stands one rock
  massif, not its pieces. The footprint is the union of the pieces' parts over the site's level, seen from above; the object scaled by a
  million and any piece wholly under the level are left out. The summit stands where the spires stood tallest, at most
  400 m (the landforms' tallest peak) and a third of the footprint's narrowest width over its base.
- **Beside the landforms' peaks.** The massif's relief stands on its base: the ground on its outline carried inward
  (each point the inverse-distance mean of the outline's ground), never on a hill inside it. Where the land itself stands
  higher, as a landform's peak under a massif does, the rock stays buried at its own height and the peak stands
  through as grass: the two never stack (a 380 m hill under the middle stands at most half the cap under rock). No rock
  shell lies just under the land, so no rock shows through its hollows, and buried rock stands no rock box. The site's
  levelling is the mod's, kept: it lies under the massif.
- **The massif's detail.** Spurs run down the fall line from each summit; crags roughen the heights; strata ledges terrace
  the steep flanks on gently dipping beds; talus lies at the foot. All of it is hash noise in sums, products, quotients and
  square roots, so every client stands the same rock.
- **The massif's mesh.** A restricted quadtree refines the drawn form to about 9,000 faces (8,680 to 9,090 on the nine
  layouts). The collision form and the far form are it coarsened, the merge that departs least first. The collision form
  stays within 1.5 m of the drawn one, so it is barely coarser (8,230 to 8,670 faces). The far form stays within 10 m
  (2,610 to 3,990 faces) and is drawn past its distance (`render/renderer.js` `lodFar`): 515 m for each metre of its
  error, 0.9 to 2.6 km past the massif's reach (2.6 km on the nine). A massif builds in 0.1 to 0.4 s, a breath at a
  time, the first up to 0.7 s. A kept massif holds its three forms, about 0.5 MB; the twelve most recent are kept.
- **The massif's foot.** It stands on the pixel's own samples over its tile, and past the tile on the neighbours' ground
  as their builds stand it (`TerrainGenClient.groundKernel`). It eases 3 m under the ground over 24 m past the outline,
  and a 40 m skirt hangs under it, so its edge never floats. Every edge is shared by two faces but the skirt's lowest ring.
- **The massif's rock.** TEXTURE.302's stone (record 3), swapped by the pixel's climate table to its own ground set and
  season, so winter's set stands in winter. Faces over the summits' snowline take the winter set's snow (record 2) by
  the snow-cap law (`Peaks.md`), on the snow lane. The texture is laid by world position, a ground tile a repeat: from
  above on a gentle face, on the nearest of four upright planes on a steep one, so no face is stretched past 1.52 times.
- **Off the Oblivion Gate** (`src/world/gate/gateClearance.js`). A site whose objects reach the gate's 24 m clearing
  stands none of them (its pick and levelled ground stay); a rock piece whose mesh box reaches it is not stood. When the
  gate's clearing moves, the pixels it touched are built again.

## Rules

- Mods are ported 1:1 with permission (Mac).
- One switch, `Enabled`, on by default (`src/systems/modSettings.js` `world-of-daggerfall`), read once at the world's
  mount.
- The mod's Mountains layouts stand by default and online, each as one rock massif no taller than the landforms' own
  peaks: rounded, not huge (the owner). They are the port's own `Mountains` switch (`src/systems/features.js`); off, the
  landforms' rounded peaks stand alone.
- Camps and mountains are never placed on roads (Mac).
- Online the mod and its Mountains are forced on (`src/systems/online/onlineLane.js`), since they level the ground and
  stand rock the room must agree on. The massif is the same on every client: the same pieces, ground and seed, and
  exact arithmetic.
- Tamriel: the mod's data names only the Bay's 1000 x 500 map and its regions (BAY-OWN). Past the Bay no instance list
  exists, so nothing of it stands there.

## Daggerfall Unity

The mod's `LocationLoader`, `LocationEnemySpawner`, `DungeonExterior` and `PrivateersHold` are ported line by line.
Departures:

- The sea test asks the pixel's own region (`src/formats/mapsFile.js` `getRegionIndexAt`); in DFU the test is dead
  code.
- A region with no folder loads nothing and throws nothing, where DFU's handler throws every frame.
- The room's list is every folder in one order online.
- Off the roads and off the Gate are the port's own clearances.
- DFU stands a Mountains layout's prefab as its pebbles, each an ARCH3D model stretched by its scale
  (`LocationHelper.LoadObject`, `GameObjectHelper.CreateDaggerfallMeshGameObject`): faceted spires up to 1.4 km tall. The
  port stands one procedural massif in their place, on the ground under it, its rock the climate's ground set.
- The Mountains layouts' ground levelling is the mod's, kept: it lies under the massif, and the massif follows the
  levelled ground.

## Code and tests

- `src/world/worldOfDaggerfall/` - data readers, packs, loader, objects, spawner, the Hold's camp, shared ownership
- `tools/worldOfDaggerfallAssets.mjs` - the archive to `vendor/`
- `test/world/worldOfDaggerfall/wod3_spawner.test.js` - the spawner machine
- `test/world/worldOfDaggerfall/wod4_privateershold.test.js` - the Hold's camp against the C#
- `test/world/worldOfDaggerfall/roadsclear.test.js` - off the roads
- `test/world/worldOfDaggerfall/audit_wod_branch.test.js` - the branch audit's pins
- `test/world/worldOfDaggerfall/fb1018f_wodsea.test.js` - the sea test
- `test/world/worldOfDaggerfall/wodmassif.test.js` - the massif: its closure, its cap, its footprint, its sameness,
  its collision form, its faces, its texture, its snow, its ground, its keep and its far form
- `tools/mutants/wodmassif.json` - the massif's mutants
