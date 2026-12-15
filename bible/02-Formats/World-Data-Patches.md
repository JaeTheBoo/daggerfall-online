# World data

World data is Daggerfall Unity's way for a mod to replace or add a region's locations, a block or a building record,
as JSON. The port serves it through one door that MapsFile and BlocksFile ask before they read MAPS.BSA or
BLOCKS.BSA. The player meets it as the mods' towns, ships, gates and forts, and as the port's own blocks (the arena,
the capitals past the Bay, the curated dungeon blocks).

## How it works

**The door.** `src/formats/worldData/worldDataDoor.js` is a leaf the readers import.
`src/formats/worldData/worldDataReplacement.js` installs itself there (`installWorldDataReplacement`) and answers
DFU's `WorldDataReplacement` asks: a new location in a region, a location replaced, a block served from JSON (a new
block gets an index past the BSA's count) and a building record replaced inside a classic RMB block. A JSON block may
be RMB, RDB or RDI. `src/systems/worldDataVariants.js` says which variant is in force. The JSON is converted into the
readers' own shapes (`locationFromJson`, `blockFromJson`, `rdbBlockFromJson`).

**Three ways a mod's files arrive** (`src/scenes/modWorldData.js` `loadModWorldData`, once, before the first region
loads):

1. `vendor/*/WorldData/*.json` - a file of the mod's own, registered whole (Roleplay & Realism's fort).
2. `vendor/*/WorldDataPatches/*.json` - a patch: the author's edit of one classic block or building record
   (Warm Ashes - Ships). It is rebuilt at load from the player's own BLOCKS.BSA.
3. `vendor/*/WorldDataPack/*.pack.json.gz` - a pack: thousands of files as edits over the player's MAPS.BSA and
   BLOCKS.BSA (Beautiful Villages, Beautiful Cities). It is fetched as a URL, never a code chunk, only when its mod
   is loaded for the game. Each file is rebuilt the first time the door asks for it.

**A patch** (`src/formats/worldData/worldDataPatch.js` `rebuildWorldDataPatch`) names its base block or building and
the sha256 of the author's file. `src/formats/worldData/worldDataJson.js` `blockToDfuJson` writes the classic block in
FullSerializer's shape, member for member, and `patchJson` lays the ops on it. The ops are `s` (set), `d` (delete a
key), `i` (insert), `r` (remove) and the copy ops `ci` and `cs`, which insert or set a copy of a node of a classic
block. `diffJson` makes the ops, with Myers' shortest edit script for arrays. `canonicalJson` (sorted keys) is what the
sha256 is taken over.

**A pack** (`src/formats/worldData/worldDataPack.js` `openWorldDataPack`) holds `files: { name: [sha256, base, ops] }`
and shared `nodes`. A base is a classic block (checked by name at its index), a classic location (checked by name) or
another file of the pack. Ops are the patch's plus `sr`, a run of elements set at once. A value may hold references:
`$n` a pack node, `$c` a node of a classic block, `$o` ops laid on a copy, `$r` a run-length number array, and
`$m $f $d $3 $b $t $g` records carried as rows of numbers. A pack keeps at most `DECODED_NODES_MAX` decoded nodes.

**Load order.** The door keeps every mod's entry of a file name, highest priority first, and the first live one
answers (`ModManager.TryGetAsset` walks enabled mods in reverse load order). `WORLD_DATA_PRIORITY` puts Beautiful
Cities over Beautiful Villages. Every patch vendor stands at 0. The served blocks are kept up to `BLOCK_CACHE_MAX`.

**Blocks made ahead.** A town's block is rebuilt from a pack the first time it is read, and a city's sixty-four in one
task froze the page. A worker (`packAheadWorker.js`) holds its own copy of BLOCKS.BSA and of the game's packs and
rebuilds block files. The page's client (`packAheadClient.js`) holds each made file until the pack's reader takes it in
place of its own rebuild (`openWorldDataPack` `take`). A pixel's build first asks for the files its towns owe
(`blockFileOwed`), waits off the frame, and reads each block a breath apart (`src/scenes/blockAhead.js`). It does the
same for the towns on the eight pixels about it and keeps their outlines. The stream's next three pixels are asked
ahead. With no worker, the page makes every file itself.

**Towns made at the front door** (`src/formats/worldData/townFilesWarm.js`). The boot's index reads every town once,
and each pack town's location file was rebuilt then. While the intro and the menu show, a worker
(`townWarmWorker.js`) reads both packs and dilates the climate map as the boot does. The page then makes every
location file in idle slices of at most `SLICE_MS`. The boot's loader takes the pack and its files
(`openWorldDataPack` `take`), and the boot takes the dilated map (`dilateWorldClimate`). A file is handed over only
while its inputs are the boot's own: the same pack object, MAPS.BSA bytes, politic map and dilated climate map. Any
difference, or no data set chosen yet, and the boot makes its own. Files not taken are dropped `UNTAKEN_FILES_KEPT_MS`
after the boot binds. `?townwarm=off` makes none; `?townwarm=verify` has the boot make each again and compare.

**Layout pins** (`src/systems/layoutPins.js`): a save's town records which mods it was made under. A pinned town is
served with those mods and without the others, and `ensureWorldDataPack` loads a pack a pin needs.

**The port's own blocks** (`registerPortBlock`, `registerPortBlockOf`, `registerPortBlockFamily`,
`registerPortBuilding`, `registerLocationEdit`) are served behind no switch: the arena, the capitals and the towns past
the Bay, the curated dungeon blocks, the ship refit. A layer (`registerWorldDataLayer`) adds records to whichever file
the door serves under a name. A layer marked `onClassic` is also laid onto Daggerfall's own block where no mod's file is
served, behind no door and no switch. The carriage stops at the city gates are one (`06-Systems/Carriages.md`).

## Rules

- **The port never carries game data** (Port-Doctrine). A mod file that is mostly a classic block ships as its edit,
  rebuilt from the player's own BSA files.
- **A tool will not write a patch or pack that does not rebuild.** `tools/worldDataPatch.mjs` and
  `tools/worldDataPackBuild.mjs` rebuild every file through the runtime's own reader and refuse when one file's
  canonical sha256 differs from the author's. A pack build is decided by the bundle and ARENA2 alone.
- **A rebuild that differs is served and said.** If the player's BSA is not the one the mod was made against, the
  rebuild is the author's edit on the player's data, which is what the mod does to any block. A patch whose ops do not
  land is said and not served. A pack checks one block in 8 and one location in 64 in the background, the first time
  each is served, and says once how many differ.
- **The door's gate** (`latchWorldDataDoor`): offline it is the Replace Game Artwork setting (DFU's `AssetInjection`),
  read once for the game. Online it is open whatever the setting says, because the room's mods stand buildings every
  player walks (`ONLINE_ROOM_MOD_KEYS` in `src/systems/online/onlineLane.js`). Each mod's own switch still decides its
  files.
- **A pack mod is loaded for the game or not at all.** Its switch is read once and latched, so a switch flipped
  mid-game moves no town. A pack that fails to load leaves its towns classic, and `worldDataPacksMissing` names it.
- **What DFU's editor writes is kept**, because DFU loads it: the automap with its ground-flat bytes (0xFB) zeroed
  (`GetBlockAutoMap` mutates its block), regrouped RDB root lists, rotations after a round trip through Euler angles,
  and header record counts that do not match the arrays. Layout reads the arrays, as DFU does.
- **TAMRIEL-WIDE:** a location file names a MAPS.BSA region and index, so it changes a Bay town only. A block file
  replaces that block wherever it is read, so it also reaches a town past the Bay that lays the block (those towns are
  laid from the game's own town templates, `src/world/townOutline.js`).

## Daggerfall Unity

`WorldDataReplacement.cs` reads loose files under StreamingAssets and mod assets through ModManager. The port has
the mod half only: a vendored mod registers its files by name. Building replacements apply to RMB blocks only, as in
DFU. Two `DFBlock` fields only world data sets are carried:

- `RmbBlock3dObjectRecord` X, Y and Z scales, read as float32 and applied at every RMB layout site through
  `src/world/rmbLayout.js` `modelScaleVector` (`RMBLayout.GetModelScaleVector`, a zero read as 1). An unevenly scaled
  model lights through its inverse transpose (`src/render/staticBatch.js` `unevenScaleNormalMatrix`), as Unity
  lights it.
- `RdbFlatResource.IsCustomData`: such a marker takes all 16 bits of `FactionOrMobileId` as its mobile type and skips
  the 99 test (`src/characters/dungeonEnemies.js`).

Departures:

- Packs and patches are the port's own: DFU's mods ship whole files. The port ships the edit and rebuilds the file.
- A layer adds its records to the file served under a name, or to Daggerfall's own block. DFU serves one file a name,
  whole.
- Online, the door is open whatever Replace Game Artwork says (above).
- DFU keeps every served block for the session. The port keeps the most recent `BLOCK_CACHE_MAX` and rebuilds the rest
  when asked.

## Code and tests

- `src/formats/worldData/worldDataDoor.js` - the readers' seam.
- `src/formats/worldData/worldDataReplacement.js` - the door: assets, load order, pins, port blocks, JSON converters.
- `src/formats/worldData/worldDataJson.js` - classic block and location to DFU JSON, diff, patch, canonical form.
- `src/formats/worldData/worldDataPatch.js` - a patch rebuilt.
- `src/formats/worldData/worldDataPack.js` - the pack format and reader.
- `src/formats/worldData/packAheadWorker.js`, `packAheadClient.js` - the packs' worker and the page's side of it.
- `src/formats/worldData/townFilesWarm.js`, `townWarmJobs.js`, `townWarmWorker.js`, `townWarmClient.js` - the towns
  made at the front door; `src/scenes/worldFilesHost.js` starts it and hands it to the boot.
- `src/scenes/blockAhead.js` - a pixel's town blocks readied before its build reads them.
- `src/scenes/modWorldData.js` - the loader, the background checks, and the worker's start.
- `tools/worldDataPatch.mjs`, `tools/worldDataPackBuild.mjs`, `tools/worldDataPackNames.mjs` - the builders.
- `test/formats/worldData/wd1_worlddata.test.js` - patches and the serialiser.
- `test/formats/worldData/wd3_pack.test.js` - packs. With `ARENA2_PATH` set it rebuilds every file of both packs,
  sha256 for sha256.
- `test/formats/worldData/packahead.test.js`, `test/scenes/blockahead.test.js` - blocks made ahead.
- `test/formats/worldData/townfileswarm.test.js` - towns made at the front door. With `ARENA2_PATH` set, the boot's
  index over them equals the index it makes alone, location for location, past the Bay too.
- `test/world/carriagestops.test.js` - a layer on a served gate file and on Daggerfall's own gate block.
- `test/formats/worldData/wdowned.test.js` - a location's base patched in place (`patchJson` `owned`).
- `test/formats/worldData/fb1005_hills.test.js`, `fb1005_sealedcellar.test.js` - fixes to houses in the pack towns.
