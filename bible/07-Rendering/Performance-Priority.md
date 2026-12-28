# Performance

Performance is a standing priority (the owner): the game must hold its frame rate in crowded towns, with many players
and placed objects about, at long render range, and on first launch. This page holds how performance is measured, the
laws every change keeps, and the mechanisms that keep the boot, the world frame and the crowds cheap. The exterior's
render frame is `Performance-Exterior.md`; the characters' bodies are `Performance-Rig.md`.

## How it is measured

- **In the game:** `?perf` prints the GPU frame time and the lighting lane's counts (`src/render/perfMeter.js`);
  `?perf=zones` tiles the frame into passes; `?perf=cpu` splits the main thread into spans. A span closes at the next
  mark, so the span before the present includes the vsync wait. The FPS counter (`src/ui/fpsCounter.js`) shows draws,
  the view-out and shadow draws, the GPU's name, and what holds the frame rate when it is not the default.
- **A fight online:** `?perf=combat` shows what this player feels of a fight, and turns no GPU meter on
  (`Server-Combat.md`, Measuring the feel).
- **Probes:** `tools/frameProbe.mjs` (the real game on SwiftShader, a scene a run) and `tools/frameAb.mjs` (two trees
  compared); `tools/onlineFrameProbe.mjs`; `tools/bootFreezeProbe.mjs` (the boot's long tasks); `tools/owHitchProbe.mjs`
  (the overworld); `tools/compileStallProbe.mjs`; `tools/realGpu/realGpuProbe.mjs` (shader compiles and uploads on a real
  driver). SwiftShader's milliseconds are relative; GL call counts are exact.
- The frame probe's scenes: a crowded town (`town`), the castle (`castle`: the classic start cell moved to Castle
  Necromoghan), the exterior at land view 6 (`far`) and the Overworld raised over it (`overworld`). Every scene turns
  the tutorial pages off; a record names the mode and pixel it was taken in. A dungeon is ready once its frames have
  run, since the exterior's stream never drains underground. `READY_MS` and `PROGRESS=1` wait longer and say where
  the page is.
- `sh tools/fetch-data.sh` puts the freeware ARENA2 in place, so a measure is taken in the real game.

## Rules

- Measure first, in the real game where it can be run. A cost is found by a profile, not a guess.
- A change that moves the picture (a cull past the fog, a cap, a coarser step) is the owner's call. Every other change
  keeps the picture byte for byte.
- No allocation in a hot frame path: reuse arrays, fill in place, key by number rather than by a minted string. A kept
  list is reset by its count, not by `length = 0`, which lets the array's storage go, so every push grows it again.
- The world host's frame functions stay under V8's optimization ceiling, and under three quarters of it
  (`test/scenes/perfv8.test.js`); growth moves into helper modules (HOST-SPLIT).
- Everything drawn is culled to the view, every pool alike: yards, teams, wagons, peers, boats.
- A pass never waits on its own compile (below).
- Work that does not fit a frame takes a budget and resumes (the stream's breather, the snow's `budgetMs`, the grass rim).
- Work that needs neither the GPU nor the page runs on a worker, with the page's own code, so its answer is the page's
  to the byte. The page keeps its own path for when no worker can run, and a test compares the two.
- Far things run on a cadence the eye cannot tell from every frame.
- Nothing in a frame reads the page's layout after the frame has written to it: the browser then lays the page out at
  once, once for every such read.
- Settings are read once a search, never parsed per frame: `src/systems/pageQuery.js` `pageParam`.

## How it works

### Boot and compile

- **Programs start together, off the main thread.** Where the driver compiles in parallel
  (`KHR_parallel_shader_compile`), the boot starts every program play will meet while it works
  (`src/render/bootPrograms.js`, `src/render/warmPrograms.js`, `src/render/playPrograms.js`). The passes play meets,
  Sethrakul's among them, are started one at a time, a wanted one moved to the front (`src/render/glProgram.js`
  `startProgramsInTurn`).
- **A pass never waits.** `compiledPass` builds a pass the first frame its program is done; a fault is that pass's alone,
  warned and not drawn. The clouds arrive when their programs are done (`src/render/cloudsArrival.js`). Auras use one
  program a look, so each compiles small.
- **An aura's look is started when it is first seen worn**, never at the boot's idle (`src/scenes/auraHost.js`,
  `test/scenes/auraherald.test.js`). A browser keeps about 6 MB of compiled programs and the 21 looks are most of the
  game's shader text: started at every launch they pushed out programs every launch needs. A wearer in sight, however
  far, starts its look; one met inside the compile stands without it for that long.
- **The boot's two reads wait by asking.** The renderer's first programs are started and done before it is made
  (`src/render/birthPrograms.js`), and the world's mount installs the lighting lane once its programs are done
  (`src/render/bootPrograms.js` `laneWhenBuilt`). Each asks the driver every turn and never reads a link that is not
  made, so a cold cache compiles with the page alive; the loading screen says "Preparing the graphics". The terrain's
  clip is built the turn the driver says done (`terrainClipSoon`), and the boot takes one breath there, so its work
  before and after is two tasks.
- **First visit.** Answers whose inputs never change between launches (port sites, ground tiles, the coastal towns'
  and the isles' rects, ship builds, ship stand-ins, land pieces, the colosseum's sealed mesh) are kept in the player's IndexedDB under a key naming the computation's pin and its inputs
  (`src/systems/firstVisit/firstVisitStore.js`), so a stale answer is never read. The snow's packs about the player are
  kept the same way, and a returning boot steps them on from their kept step (`src/systems/weather/snowpackKept.js`).
- **An online load starts at its save.** The world stands first on the save's pixel, so the boot builds the place the
  player returns to, with its kept snow, and never the classic start's (`src/scenes/bootStartHost.js`
  `savedStartPixelOf`). Online the relay's clock runs the world, so that place stands in the hour the load restores.
  An offline load, a save underground and a save past the Bay keep the boot's own start.
- **The first files are read early.** While the main menu is up, the front door reads the world's first files into
  memory (`src/scenes/worldFilesHost.js` `warmWorldFiles`). They come from where the data gate lets the boot read: a
  whole stored set, or the server when nothing is stored (`src/scenes/dataSource.js` `warmArena2Bytes`). It never asks
  for a folder and never wipes a set. A realm character's boot parses them beside its join, because that boot plays
  online or returns to the door whatever the join answers. Other boots parse them at their data step.
- **Boot reads.** The network is asked beside the boot's work; a MAPS region's records are read where MAPS.BSA holds them
  (`src/formats/mapsFile.js`); the rect walks read each block once; a town file's edits are laid on its own base
  (`src/formats/worldData/`); the isles' rects read a template's outline basis and draw no outline of it (`src/world/etherWatersBake.js` `etherPlaceRects`); a port
  block's name is found by its index in a table. A block's index and its alternate name are read from one table of the
  archive's names (`src/formats/blocksFile.js`), where DFU walks every record for each name. A province is found by
  testing only the rings whose box holds the point (`src/world/tamriel/tamrielGeography.js` `provinceAt`), and a
  capital's search reads each pixel's province once (`src/world/tamrielCapitals.js` `capitalPixel`).
- **Town blocks.** A pack's block files are rebuilt on a worker ahead of the pixel that reads them, and read a breath
  apart (`src/scenes/blockAhead.js`, `bible/02-Formats/World-Data-Patches.md`).
- **Town people.** A town's roads' word is begun during its build, a traveller a step (`bible/06-Systems/Living-World.md`,
  the warm). The atlas's check reads a capital only where it stands (`src/scenes/atlasHost.js`). A blade of grass asks
  the snow cover's lattice cell, kept between asks (`src/scenes/snowCoverHost.js`). The skin and two weather switches
  answer once a frame.
- **People indoors.** A building's floor is walked out by the collider before anyone stands on it, a tenth of a second
  and more for a tavern. That is done at most 8 ms a frame (`src/scenes/livingWorld/roomMeasure.js` `ROOM_SLICE_MS`),
  with the day's trips its lodgers are read from, and the people come in once it is done. The room is the same as one
  measured at once.
- **The first frame.** What a game's first frame reads for the first time is kept small or spread out. The ship feed
  makes the lanes past the Bay and each way in reach a piece a frame, and hands its list over once all stand
  (`src/scenes/naval/laneShips.js` `LANE_MAKING_MS`). A Bay port counts the Bay's lanes alone, which give its count
  (`src/scenes/townEconHost.js`). A pixel outside Cyrodiil's tiers is no hall, answered without the day's picks
  (`src/systems/wild/wildDungeons.js` `wildHallMayStand`). A place's walk back to its last death reads the dice alone
  in a cycle the character's turns do not name. A townsperson the road never takes reads only the cycles they name
  (`src/systems/livingWorld/lives.js`).
- **Desktop store.** The installed app answers a storage read from memory (`app/lib/fileStorage.cjs`).

### Work off the main thread

- **The job client.** A system hands a job to its worker through `src/systems/threads/jobClient.js`, and the worker
  answers through `jobServer.js`. The page runs a job itself when no worker can be made, when the worker refuses it,
  or when the worker fails or stays silent for 60 s. After three failed workers, every job stays on the page. Each
  system has a switch: `?<name>thread=off` runs on the page, and `=verify` runs each job in both places, keeps the
  page's answer and logs any difference.
- **The snow.** The page makes the snow window's points, and a worker steps their packs (`snowpack`,
  `src/systems/weather/snowpackThread.js`). The weather cells the steps read are made there too.
- **The grass.** A worker places each grass cell with the page's placement and ground code (`grass`,
  `src/render/grassPlaceClient.js`). The page keeps the snow and jungle checks and the GPU writes.
- **The sea lanes.** The lanes past the Bay and across its edge, with the ways in reach, are made on a worker
  (`lanes`, `src/scenes/naval/worldLanesClient.js`). The page makes only the Bay's lanes, a piece a frame. Every
  reader on the page waits for the part it reads and asks again: the lanes alone (`lanesReady`), one lane's way
  (`wayReady`) or every way (`everyWayReady`). A new reader of `worldLanes.all()` or `way` must wait too, or it makes
  them itself, a second or more in one frame.
- **At the front door.** While the main menu shows, a worker reads the town packs and dilates the climate map
  (`townwarm`), and another makes the blood marks' atlas (`blood`). The page makes the towns' location files in idle
  slices of at most 6 ms, and the boot takes them when its maps are the same (`?townwarm=off|verify`,
  `src/formats/worldData/townFilesWarm.js`).
- **The land past the Bay.** At login one worker loads the lore land's trace, kept or new, and finds what the page reads
  on it as it lands: the lakes and harbours' water, the capitals, the places and the peaks (`landing`,
  `src/world/tamriel/landingClient.js`). The page installs the trace, then takes the finds (`adoptLandingFinds`). A new
  find made at that moment belongs in `landingFinds.js`.
- **A worker's size.** A worker is one file that holds every module its entry reaches, with no part of it shared with
  the page. So a module a worker reaches imports no save, window or host. A small law such a module needs lives in a
  leaf (`src/systems/talk/compassHints.js`, `src/systems/sharedClockOn.js`), and `dataSource.js` hands its store to the
  kept answers (`src/systems/firstVisit/derivedDoors.js`). `test/tooling/workergraph.test.js` holds this for every worker.
- **The held map.** One worker makes the map's lines and cuts its hands (`mapink`), and up to three paint the land past
  the Bay a tile at a time (`maptiles`): `10-UI/Held-Map-Arc.md`.

### Online and crowds

- **Peer range.** Past a distance the player chooses (`src/net/peer/peerRange.js` `PEER_RANGE_TIERS` 150, 300, 600 or
  all; default 300 m) another player is neither stepped nor drawn. **Players shown at once** can cap a crowd to the
  nearest 12 or 24 (`src/net/gate/gateCrowd.js`).
- **Arrivals.** A crowd met all at once is let onto the screen eight players a frame, the nearest first
  (`src/net/peer/peerArrival.js`), so their figures are not all built in one frame.
- **Others' things.** Another player's team, the road's teams and the town's wagons are culled
  (`src/scenes/horseCartPool.js`, `src/world/road/roadTeams.js` `WAGONS_DRAWN`); a standing team's harness rests; a
  far ship stands no hull, whether another player's or my own sea's (`src/scenes/naval/navalHost.js`).
- **Yards.** Others' yards are drawn as far as the player says (`src/net/yardRange.js` `YARD_DRAW_M` 300); a yard's
  models are merged into one mesh and its flats of one picture into one batch (`src/scenes/yardBlockMerge.js`); its
  pieces are culled as the town's models are.
- **Names** move by their transform, each value compared before it is written.
- **A glyph that moves.** The browser makes a style pass for each animated picture on every frame. So the small moving
  glyphs, by a name, in the chat and on the lists, are paused and stepped together on one clock, 15 times a second
  (`src/ui/glyphMotion.js`). The shop's large drawing stays with the browser (`glyphSvgNode`'s `smooth`).
- **Horses and boats.** A 3D horse is posed only where it is seen (`src/world/horseView.js`); a far boat, my own
  included, lives on the far law every `FAR_LIFE_EVERY` (4) frames (`src/scenes/comeSailAway/farLife.js`); a far
  captain keeps her watch on the same cadence; a held boat is drawn from what her walk found. A horse's look is dyed a
  few pictures a frame.
- **The living world.** Its ways, trips, holy days and road plans give the same answers for less work
  (`src/systems/livingWorld/ways.js`, `trips.js`, `src/systems/holidays.js`). A town's roads' day that waits on a way is
  kept waiting until the trips it waited on have answered, and those trips are asked again a few a frame on the ways'
  leftover budget; a turn of fate renews only the trips it can change (`src/scenes/livingWorld/livingBooks.js`).
- **The chat roster** is derived once, not once a frame (`src/net/roster.js`); the movable HUD sweeps on one clock.

### Placed objects, colliders and memory

- The shadow pass remembers a mesh's copies by place (`src/render/shadowPass.js`).
- A streamed pixel's collider buckets are filed by place; a boat's are asked only where she stands
  (`src/player/collider.js`).
- The cover index is typed columns, not sets (`src/ai/cover.js`). A pixel's build lets its own list of the flat groups'
  cover records go once they are filed: a function the pixel keeps closes over the build, so the list would live as
  long as the pixel (`src/scenes/pixelBuild.js`, `test/scenes/coverletgo.test.js`).
- The trading windows draw only the rows on screen (`src/ui/virtualRows.js`).
- Every pixel, place, window and session lets go of what it held when it ends; a long-lived cache is measured before
  a bound is set on it.

### Reads kept across frames

- A typed setting's parse is kept per key until its text changes (`src/systems/settings/settings.js` `parseOf`): the
  field of view, retro mode's keys and the frame cap are read every frame.
- A vendored mod's switches are kept per vendor until a switch is set, the page's online state changes or a room roll
  raises its scope (`src/systems/modSettings.js` `modSettingsOf`): the widgets, torches and footsteps read theirs every
  frame.
- A mod key's answer is kept per key until a switch is set (`src/systems/modSettings.js` `modSetting`). A key the room
  can own online is kept only while the page stays on the side it was. A read inside a room roll is never kept, nor a
  pair, since each read of a pair is a new frozen pair.
- The skin keeps its two halves (`src/systems/uiSkin.js` `uiSkin`): the URL's override until the search string
  changes, and the stored choice's reading until `getPref` answers something else. The search is still read at every
  ask, so a replaceState is answered at once.
- Windfall's model takes a settings object that holds what it already plays by (`src/systems/windfall.js`
  `configure`), so the host's one object is keyed once and not every frame.
- A key binding's answer is kept on the store until a binding changes (`src/systems/inputActions.js` `getBinding`,
  `codeForAction`; `src/ui/input.js` `swingCodes`): the HUD's key words and the swing's latch ask every frame.
- The game canvas keeps its client size (`src/render/canvasSize.js`, set up in `src/main.js`): it is read off the page
  once, and again after the window's `resize` or an observer's notice. So any pass, outdoors, in a building or in a
  dungeon, may ask `canvas.clientWidth` with no layout made for it. The world frame also reads it once at its start and
  hands that read to its outdoor passes (`src/render/renderer.js` `setWorldViewport`).
- The frame clock trims its window in place; the stream's nearest-first comparator answers a sign, so a sort boxes no
  number; a port's sounding asks the tile under a point from numbers alone (`tileMapIndexAtXZ`), where each ask minted
  two vectors.

### The overworld

Walking the overworld gives the same answers for less; the dry-ground answer is read only until it is certain
(`src/world/spawnedDungeons.js`); the snow's sweep keeps to the snow's frame budget, and so does its integration
where no worker runs it (`src/scenes/snowCoverHost.js`).

Where no worker can run, the places past the Bay stand on the page as the lore land lands at login, so that work is
kept small. The open sea and the harbours' water are found over runs of cells, never each of the land's five million
(`src/world/tamriel/traceWater.js`). A port reads the land near it alone (`src/world/arenaPlaces.js` `coastOf`), since the
first read of a stretch of coast is slow. `test/world/harbourwater.test.js` holds both.

A capital's own ground (its lake, gardens, approaches and landmarks' squares) holds no building, and its first read
builds the landmarks. So a walk of a city's buildings passes it by (`src/world/tamrielCapitals.js` `isCapitalGround`),
whether the city's location is made or a quest looks for a place. The ground is read as the capital's map pixel is
built, one block a breath (`src/scenes/pixelBuild.js`).

## Code and tests

- `src/render/perfMeter.js`, `src/ui/fpsCounter.js` - the readouts
- `src/render/glProgram.js`, `src/render/bootPrograms.js`, `src/render/playPrograms.js` - compile scheduling
- `src/systems/firstVisit/firstVisitStore.js` - kept answers
- `src/net/peer/peerRange.js`, `src/net/yardRange.js` - distance tiers
- `test/scenes/perfv8.test.js` - the frame functions under V8's ceiling
- `test/systems/threads/jobclient.test.js`, `test/systems/weather/snowpackthread.test.js`,
  `test/render/grassthread.test.js`, `test/systems/naval/laneworker_parity.test.js`,
  `test/formats/worldData/townfileswarm.test.js`, `test/combat/bloodatlasahead.test.js`, `test/world/landthread.test.js` -
  each worker's answers against the page's
- `test/tooling/workergraph.test.js` - no worker holds the game's hosts, saves or windows
- `test/render/shaderstall.test.js`, `test/render/compilequeue.test.js`, `test/render/bootcompile.test.js`,
  `test/render/firstuse.test.js` - no pass waits on its compile
- `test/systems/naval/laneships_making.test.js`, `test/systems/livingWorld/placeat_dice.test.js` - the first
  frame's first reads, spread out or kept small
- `test/systems/settings/parsememo.test.js`, `test/systems/modsettingsmemo.test.js`, `test/systems/bindingmemo.test.js`,
  `test/systems/frameclock_trim.test.js`, `test/systems/comeSailAway/tilexz.test.js`, `test/world/nearestfirst.test.js`,
  `test/systems/modsettingkept.test.js`, `test/systems/uiskinmemo.test.js`, `test/systems/windfallsettle.test.js` - the
  reads kept across frames
- `test/player/keptscratch.test.js`, `test/render/framekept.test.js`, `test/scenes/worldframekept.test.js` - the lists
  and records kept across frames
- `test/world/provinceringboxes.test.js` - the province lookup's ring boxes give every ring's answer
- `test/scenes/bootstarthost.test.js` - an online load starts at its save's pixel
- `test/scenes/worldfileswarm.test.js`, `test/systems/realm3.test.js` - the first files read at the front door and
  beside a realm character's join
- `test/systems/peerrange.test.js`, `test/scenes/perfyard.test.js`, `test/scenes/yardmerge.test.js`,
  `test/systems/naval/navfarai.test.js`, `test/systems/firstVisit/fv_versions.test.js`, `test/systems/memaudit.test.js`,
  `test/ai/coverCompact.test.js`, `test/tooling/storecache.test.js`, `test/scenes/ow_wide.test.js`

## Open

These would move the picture, so they are the owner's:

- Pixels past the fog's end are still drawn wholly fogged; a cull there must read the live fog row and move the far
  ring's hole with it.
- Within the peer range there is no cap by default, so a large crowd is every one of its sprites unless the player
  picks a cap.
