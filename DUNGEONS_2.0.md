# Daggerfall Online - Dungeons 2.0

## Technical Design and Development Specification

**Project:** Daggerfall Online
**Status:** Built in part. Section 0 says what stands, what changed from this design, and what is deferred. The owner decisions are in section 18, each taken as recommended.
**References read:** Daggerfall Online `main` at `f5abdeca`; Daggerfall Unity `master` at `3d85a283`; the freeware ARENA2 (`tools/fetch-data.sh`).
**Label:** DUN2 (the label code, tests and pages use for this work).

---

# 0. As built

This section is the state of the work; the rest of the document is the design it was built from. The bible pages
`bible/03-World/Dungeons.md` and `bible/03-World/Dungeon-Traps.md` describe the running system.

## 0.1 What stands

| Spec | Built | Where |
|---|---|---|
| 7 The Plan | Plan v1, its canonical JSON and SHA-256 hash, the print (plan plus layout digest) | `src/world/dungeon/plan/` |
| 10.2 Seed lanes | Every new draw on a lane of its own; no DFRandom, no `Math.random` | `src/world/dungeon/plan/seedLanes.js` |
| 11.2 Plan hash in memory | The save's engine record and the room's memory carry the print; a record under another print is never laid back, and the player is moved to the entrance with a line that says why | `src/scenes/dungeon/dungeonEngine.js` |
| 12.2 Quests | A quest marker in a block a dungeon lays twice is found by its block's address, not the first match (126 dungeons) | `src/systems/quest/sceneMount.js` |
| 13.1-13.8 The feel | The dungeon engine and seven parts: traps, landmarks, moods, dressing, the heart, the director, last fire, each a Features row | `src/scenes/dungeon/`, `src/systems/dungeon/` |
| 13.6 AI that follows | The navmesh is baked again when a door's lock changes (see 0.2) | `src/scenes/dungeonNav.js` |
| 17.1 Parity census | 10,518 dungeons compiled in Daggerfall's blocks and 10,518 forged as the world lays them, every stage digested, no quest marker that disagrees; a ratchet | `tools/dungeonParity.mjs`, `tools/dungeonParity.json` |

The host moves: the block build to `src/scenes/dungeonBlocksHost.js`, the look round, the way out and the echoes to
`src/scenes/dungeonLegibilityHost.js`, and the navmesh bake to `src/scenes/dungeonNav.js`. `buildDungeonContext` falls
from 8,469 logical lines to 8,213. Every new player string goes through the text core, drafted in the 13 whole
languages.

## 0.2 What changed from the design

- **One runtime layer, not three.** The engine (`createDungeonEngine`) is the runtime of section 9: parts in the
  `fishHost.js` shape, wired at the host's doors. The compiler of section 8 stands as the parity census's stages
  (`compileForParity`), which prove the parsers agree; the host still builds the scene itself. Moving the build out
  whole waits for the host's text pins to thin.
- **No refs on the wire.** Section 11.3's object refs need a relay release. The print inside the existing records
  guards what they guarded instead, with no relay change.
- **Door spans.** Section 13.6 asked for door state at query time. A bake again on a lock's change gives the same
  answer through the buildings' own rule (`doorsOutOfSoup`), one bake at a time, with no change to Mac's navmesh file.
- **Room rules and looks.** Traps, the heart, the director and last fire are rules a room agrees on: each reads its
  switch alone, never the screen's skin. Landmarks, moods and dressing are looks, each player's own.
- **Words a translation can carry.** A landmark is "the {place} of {word}": nouns, so no language needs agreement.

## 0.3 The Kit is deferred; the Forge takes its place (section 20)

Section 14's Kit is not built. Measured on the game's own blocks (`tools/kitProbe.mjs`):

- 70 of 172 interior blocks share one standard frame: on every side, cell 2 opens at 32 m and cell 5 at 12.8 m. No
  block keeps its edge openings under a quarter turn, so a turned block never fits its slot.
- Two chunks side by side in a real block show each other the same face 75% of the time (88% on floor levels alone).
  Daggerfall's interiors are bespoke below the block; they do not compose from a cell kit.
- Only 44.5% of the one-cell chunks with an opening are joined inside, and 29.6% of 2 x 2 rectangles never open at
  their rim.

Four generators were built and measured on that data: cell-by-cell collapse over learned adjacency, region refill,
whole-rectangle transplant from other blocks, and a frame-keeping fill from joined chunks. None served valid blocks at
a rate worth shipping; the last found none among the 93 normal blocks. A generator that never yields a valid block is
not a feature. The Forge (section 20) builds blocks on a unit of its own instead, and the plan's `kit` field carries
its version.

## 0.4 The decisions as taken

D1 as written. D2 is moot while the Kit is deferred. D3, D4, D5, D6 and D10 yes, each on by default and each its own
Features row. D7 needs no answer: nothing names model ids. D8 is 0, the Kit deferred. D9 yes: the census commits
aggregate digests only. D11: DFU's offline rebuild is kept; the respawn hold applies where respawn applies. D12 yes,
and wider than recommended: every dungeon is forged, the main story's too, with no Features row (section 20.4).

---

# 1. Executive summary

Daggerfall Online's dungeons work. They are Daggerfall Unity's (DFU's) dungeon assembly, ported with exact data, with many good layers on top: Delve's legibility tools, Delve II's encounters, the enhanced AI's navmesh, lighting, instances, online rooms and sizes.

The problem is structure, not features:

- **One monolith.** `buildDungeonContext` (`src/scenes/dungeonContext.js`) builds and runs everything: the layout, the GPU upload, combat, the online sync, saves and the windows. It is 10,922 physical lines and 8,469 logical lines, which is exactly its HOST-SPLIT ceiling. The two hosts that wire it, `createWorldModes` and `bootWorld`, are also at their ceilings.
- **Pinned by its text.** 743 test files name the host's path, most of them reading its source text, and 305 mutant lists name it.
- **Identity by position.** Every shared or saved record names a thing by where it falls in the build order: foes by spawn index, piles by index, doors by `act:<block>:<offset>`, and quest markers by block offset.
- **Order-dependent randomness.** Some outputs depend on the order of calls into a global random generator.
- **Unchanged since Daggerfall.** The player meets the same 187 blocks across 4,232 dungeons. Each interior block appears in a median of 74 dungeons. A typical dungeon also has about 70 foes, no end and no payoff.

**Dungeons 2.0 replaces the engine under the dungeons, not the dungeons.** It has four layers:

1. **The Plan.** A small, hashed, pure-data description of which dungeon to build: its blocks, its size, its tier, its seeds and its transforms. Every way in, from Daggerfall's own dungeons to the lairs past the Bay to made levels, produces one.
2. **The Compiler.** A pure, deterministic function that turns a Plan into a Build: geometry buffers, a collider soup, the action graph, one marker table, foe, pile and searchable records, fires, flora, Delve sites and water. It runs in Node, in a worker and in CI. Each stage has a fingerprint.
3. **The Runtime.** A thin session and a set of wired modules, each in the `src/scenes/fishHost.js` shape. `buildDungeonContext` keeps its api as a facade and delegates.
4. **The Room law.** Plan hashes and stable object references on the wire and in saves, alongside today's index records.

The work follows two tracks:

- **Classic track: Daggerfall's own dungeons.** Their layouts never change (the owner's rule, `bible/03-World/Delve-II.md`). DUN2 improves how they play: legible traps, block landmarks, a living population, a reason to reach the bottom, a death that doesn't throw you out, and mood by dungeon type.
- **Made track: game-made dungeons** (spawned, Elite, the lairs past the Bay, the zone halls, the Abyss). These get new layouts from **the Kit**: a generator that builds new RDB blocks out of Daggerfall's own modular models, on Daggerfall's own cell grid, with Daggerfall's own markers. Every downstream system works on them unchanged.

**How it avoids breaking anything:**

- The migration moves code out of the host with `tools/hostMove.mjs` and changes no behaviour while it moves.
- A census proves, for all 4,232 dungeons at all three sizes, that the new compiler's outputs match today's, field for field, before any player-facing change ships.
- Each player-facing change is a Features row of its own.

---

# 2. Ground truth

Every number in this section was measured over the real data during this research, or read from source at the commits above. The census scripts are described in Appendix B.

## 2.1 Daggerfall's dungeons, measured

| Fact | Value |
|---|---|
| Dungeons in MAPS.BSA (62 regions) | 4,232 |
| By location type | Labyrinth 1,500; Ruin 1,112; Keep 843; Graveyard 774; Town (castles) 3 |
| By dungeon type | Cemetery 774, Mine 387, Natural Cave 366, Crypt 273, Ruined Castle 265, Desecrated Temple 236, Vampire Haunt 223, Orc Stronghold 206, Coven 192, Laboratory 190, Giant Stronghold 163, Human Stronghold 161, Prison 161, Spider Nest 144, Barbarian Stronghold 127, Scorpion Nest 115, Harpy Nest 104, Volcanic Caves 96, Dragon's Den 49 |
| Distinct full layouts | 4,229 (3 layouts are shared) |
| RDB blocks in BLOCKS.BSA | 187: B (border) 15, N (normal) 93, W (wet) 30, S (quest) 40, M (mausoleum) 9. All 187 are used. |
| Blocks per dungeon, border caps included | min 5, p25 8, median 10, p75 12, p90 13, max 22 (Scourg Barrow) |
| Interior blocks per dungeon | min 1, median 3, max 9 |
| Block footprint | 2048 units = 51.2 m square (`src/world/rdbLayout.js` `RDB_SIDE`) |
| Block height (span of model Y) | N and W up to 1,920 units (48 m); S up to 6,080 units (152 m) |
| Dungeons with exactly one start block | 4,232 of 4,232 |
| Dungeons that repeat any block | 3,108 (nearly all repeats are border caps) |
| Dungeons that repeat an interior block | 126 |
| Dungeons that share each interior block | median 74, max 139 (`W0000012.RDB`) |
| Quest markers (199.11, 199.18) | Only in N, W and S blocks: 187, 54 and 43 objects. Never in a border cap. |

Per dungeon, at full size, summed over its blocks' editor markers:

| Per dungeon | min | median | p90 | max |
|---|---|---|---|---|
| Random foe markers (199.15) | 12 | 71 | 105 | 151 |
| Fixed foe markers (199.16) | 0 | 0 | 3 | 74 |
| Random treasure (199.19) | 0 | 13 | 24 | 45 |
| Quest markers (199.11 + 199.18) | 0 | 6 | 8 | 18 |
| Models with an action record | 0 | 15 | 40 | 191 |
| RDB lights | 24 | 129 | 188 | 319 |

Per block, by letter:

| Letter | Blocks | Random foes (avg) | Treasure (avg) | Action models (avg) | Longest action chain |
|---|---|---|---|---|---|
| B | 15 | 4.2 | 0.0 | 0.4 | 1 |
| N | 93 | 15.8 | 4.8 | 6.4 | 6 |
| W | 30 | 15.0 | 5.3 | 5.9 | 6 |
| S | 40 | 4.7 | 2.1 | 17.2 | 5 |
| M | 9 | 2.1 | 2.1 | 0.6 | 2 |

## 2.2 The kit Daggerfall's blocks are made of

Daggerfall's RDB blocks are built from modular pieces. This is the basis of section 14.

- **Size of the kit.** The 187 blocks hold 22,962 model placements of 1,042 distinct ARCH3D models. The top 50 models cover 51% of placements, the top 100 cover 65% and the top 200 cover 79%. 242 models appear in 10 or more blocks.
- **Pieces are tagged.** The models' 3-letter descriptions are the pieces' kinds: `C00`, `C09`, `C0I`, `C0K` and other `C**` corridor and room pieces (12,413 placements), `DOR` doors (2,503), and `XXX` (3,093).
- **Pieces turn in quarters.** 92% of placements turn only about Y, in quarter turns (512 of 2,048 rotation units).
- **Pieces sit on a cell grid.** 75% of corridor-kit placements sit at the centre of a 256-unit cell (x ≡ 128 and z ≡ 128, mod 256). That is an 8 × 8 grid of 6.4 m cells per block. 95% of their Y values are multiples of 128 units (3.2 m).
- **The edge vocabulary.** Editor flats in archive 199 carry it all (DFU `RDBLayout.cs:336-406`):

| Record | Meaning |
|---|---|
| 8 | Enter marker |
| 10 | Start marker; its sound index also carries the block's water level |
| 11 | Quest spawn marker |
| 15 | Random foe |
| 16 | Fixed foe |
| 18 | Quest item marker |
| 19 | Random treasure |

## 2.3 How DFU builds them (the reference)

The cited sheet is in Appendix C. The parts that shape this design:

- **Layout** (`DaggerfallDungeon.cs:286-335`). The blocks lie on a flat XZ grid of signed-byte coordinates. Only the start block keeps the exit door, model 70300. Overlapping action doors are removed after layout.
- **Water and the castle flag** come from each block's own 199.10 start marker, not from MAPS (`DaggerfallDungeon.cs:321-328`).
- **Action chains never cross a block.** The link dictionary is made fresh for each block (`GameObjectHelper.cs:605`). Next objects fire first. Moves are linear tweens lasting duration/20 s. A lever-only "special door" can't be picked or bashed.
- **Locks.** There are 16 lock tiers; 20 and up are magically held.
- **Traps exist in the data.** Hurt 21-25 deals level × magnitude damage, and 21 fires only every 20th time. CastSpell and DrainMagicka work. Poison is an empty stub (`DaggerfallAction.cs:728-789`).
- **Foes.**
  - Each dungeon type picks a 20-entry table, ordered low to high level (`RandomEncounters.cs`).
  - Classic mode seeds `srand(LocationId)`. The marker's flags pick the slot, and 80% of picks fall within ±3 of the player's level.
  - Monsters keep a fixed level; class foes take the player's level.
- **Loot** is rolled at layout time from a loot key by dungeon type (`LootTables.cs:123-143`).
- **Quests.** One random 199.11 or 199.18 marker anywhere in the dungeon (`Place.cs:385-462`): searching a deep dungeon is the core loop.
- **No dungeon cache.** Leaving destroys the dungeon, and re-entry rebuilds it (`PlayerEnterExit.cs:1056-1065`).
- **Duplicate LoadIDs.** The LoadID is the block's file position plus the object's offset, so a block laid twice gives the same IDs twice. DFU keeps the first and drops the second's state.
- **Smaller dungeons** (`MapsFile.cs:1360-1450`) re-lay from the location's own blocks, seeded by MapId, and a quest freezes the setting.

## 2.4 How Daggerfall Online builds them today

Everything is entered through `src/scenes/worldModes.js`. `tryEnterDungeon` hands off to `dungeonTransition`, which:

1. Sizes the location: `src/world/smallerDungeons.js` `dungeonLocationFor`, then `src/world/dungeon/curatedSplice.js` `curatedLocation`.
2. Takes the place hold.
3. Calls `buildDungeonContext(deps, dfLocation, blocks, climate, opts)`, with 130 option keys.

Inside the host, in order:

1. **Layout:** `src/world/dungeon/dungeonLayout.js` `layoutDungeon`, calling `src/world/rdbLayout.js` `layoutRdbBlock` (DFU's `RDBLayout.cs` ported 1:1).
2. **Runtime objects:** the collider (`src/player/collider.js` `Collider`), the action system (`src/world/actionSystem.js` `ActionSystem`) and the static batch.
3. **The block loop:** placements, doors, flats, people, lights, water and exits.
4. **Fires and flora:** `dungeonFirePlan` and `standDungeonFlora`.
5. **Foes:** `src/characters/dungeonEnemies.js` `collectDungeonEnemies`, then the elite, champion and zone passes, then `buildFoeAt`.
6. **Treasure piles.**
7. **The automap.**
8. **The api:** 227 properties.
9. **Last:** the Aurum cache, then `createDelveHost`.

Two things are done lazily: the static mesh on the first draw, and the navmesh bake (`src/ai/nav/navClient.js`) on the first frame, in a worker, cached in IndexedDB.

**Variants all go through the same host:**
- Small, medium and online sizes (`dungeonSizeFor`, `onlineDungeonSize`).
- Spawned and Elite clones (`src/world/spawnedDungeons.js`).
- Lairs past the Bay, grown by `lairLayout` (`src/world/tamrielDungeons.js`).
- Zone halls (`src/systems/wild/wildDungeons.js`).
- Curated blocks (`src/world/dungeon/curatedBlocks.js`).
- The Abyss Hollow (`src/systems/superDungeon/sdSite.js`).
- The Ocean Holes abyss.
- Made levels: the gate court, the arena floor and undercroft, the Shattered Hour, the Elite Breach hall and the Sky-Ketch, flagged inside the host as `_sdRealm`, `_egHall`, `_ketch` and `_made`.

**Seeds:**
- `locationId` seeds textures, random foes, champions, elites, fires, flora, Delve and the foe-stream key.
- `mapId` seeds size, the online size, curated draws, lair plans and the room key.
- Size re-laying calls the global `setSeed(mapId)` and never restores it. `lairLayout` saves and restores it.

**Online:**
- The room is `dungeon:m<mapId>` plus `.m`, `.s` or `.c<n>` (`src/net/online.js` `roomKeyFor`, `src/net/wire.js` `dungeonRoomTag`). Instances are `dungeon:m<id>.i<owner>.<epoch>` (`src/net/instanceRoom.js`).
- One simulation per room: the host client's (`src/net/seatLive.js`). It streams `foes` every 200 ms under `FOES_FRAME_MAX` (64 KiB). Any player sends an `act`.
- The relay keeps the room's memory as an opaque blob for 30 days (`WORLD_TTL_MS`), or 7 days for an instance (`INSTANCE_TTL_MS`). It never parses that blob.
- Respawn: each dead foe and emptied container has its own clock. 20 minutes in a regular dungeon, 40 in Elite, 30 in the zone and the Abyss (`src/systems/dungeon/dungeonRespawn.js`).
- The relay is at `RELAY_VERSION` `world312`. A version bump redeploys the relay, which drops every player.

**Saves:**
- `collectWorld` stores foes by index, piles by index and doors by `act:<bi>:<pos>`.
- The size stamp holds DFU's 1 and 2, plus the port's 3, 4 and 5 (`MEDIUM_DISTINCT_STAMP`).
- `needsStartWarp` returns false for the 14 main-story dungeons.
- Realm checkpoints are save blobs kept in R2, so the loader must read them forever.
- The automap is keyed by region and name, and bound to the layout by block names.

**Quests:**
- `src/systems/quest/place.js` `_enumerateDungeonQuestMarkersOf` reads the raw BlocksFile, not the layout. It runs where no dungeon is built, when a quest picks a remote site.
- `src/systems/quest/sceneMount.js` `sceneMarkerOf` returns null when a marker ID repeats. That is DFU's workaround, and it applies to the 126 dungeons that repeat an interior block.
- `src/systems/quest/questRepair.js` re-lays markers moved by sizes.
- Main-story scripts address fixed marker indexes, for example `Chapter6 at _scourgbarrow_ marker 5` in `vendor/dfu-quests/Quests`.

## 2.5 The rules this work obeys

| Rule | Owner | What it means here |
|---|---|---|
| "Curated blocks stand only in game-made dungeons … Daggerfall's own dungeons keep their layouts" (`bible/03-World/Delve-II.md`, the owner's decisions) | the owner | The Classic track never changes a Daggerfall layout. The Kit's blocks follow the same line by default (decision D2). |
| "The layout stays: no block added, moved or removed in Daggerfall's dungeons, so every marker stands where it did" (`Delve-II.md`, standing laws) | standing law | Every marker DUN2 reads stands where it did. |
| "Make dungeons less esoteric, give them logical interaction moments and a way to detect interactables" (`bible/03-World/Delve-Arc.md`) | the owner | The brief for the Classic track's improvements. |
| "The dungeon's layout stays Daggerfall's; only the size tiers re-lay it" (`Delve-Arc.md`) | standing law | Sizes stay the only re-lay of a Daggerfall dungeon. |
| "Large, medium and small all play online" (`Delve-Arc.md`) | Mac | Sizes keep working. |
| Instances: "A quest's dungeon is whole inside its instance" (`bible/11-Multiplayer/Instances.md`) | Mac | Unchanged. |
| "One simulation per room, the host's"; "The world is the server: a place's memory is the relay's" (`bible/11-Multiplayer/Multiplayer.md`) | Mac | New simulation runs on the room's host client and is saved in the room's memory. |
| SCOPE1, Readers stay exact (`bible/01-Overview/Port-Doctrine.md`) | Mac | DFU is read first and every departure is named. Format readers are untouched. |
| TAMRIEL-WIDE | the owner | Every feature works in every province. The Kit's first customers are the lairs past the Bay. |
| HOST-SPLIT | Mac | Hosts do not grow. DUN2 shrinks `buildDungeonContext`. |
| POWER-CEILING | the owner | No new rung, band or higher number. Rewards reuse the vault law. |
| LOOT-GATE | Dudey | No public text gives the level gate's numbers. |
| A render of game data is game data | Mac | No block geometry, render or derived raster enters the repo. The Kit stores code and hand-written rules; everything derived from ARENA2 is computed on the player's machine. |
| A PIN MUST FAIL; TEST THE SHAPE THE PRODUCER MINTS | - | Parity pins compare against the real producer's output and are mutation-checked. |

---

# 3. The Daggerfall feel, written down as invariants

"Keep the feel" has to be testable. DUN2 treats these as invariants. A change that breaks one is a named, owner-approved departure, never an accident.

| # | Invariant | Source |
|---|---|---|
| F1 | A dungeon is a flat grid of 51.2 m blocks, sealed at the edge by border caps, with one start block that holds the only exit. | DFU `DaggerfallDungeon.cs:286-335`; census 2.1 |
| F2 | Blocks are deep. Each block stacks its own levels, up to 48 m in N and W blocks, so the maze is three-dimensional. | Census 2.1 |
| F3 | Built from the kit: the same corridor, room, stair and door pieces, on the 6.4 m cell grid, in quarter turns. | Census 2.2 |
| F4 | Darkness and pools of light: a near-black ambient (DFU 0.12) and white point lights at 3 × the RDB radius. The player carries their own light. | `src/world/dungeon/dungeonLights.js`; `PlayerAmbientLight.cs:31-33` |
| F5 | Dense, typed populations: about 15 random foes for each N or W block, drawn from the type's 20-entry table. Monsters keep their level. | Census 2.1; `RandomEncounters.cs` |
| F6 | The mechanism vocabulary: levers, movers, lever-only doors, teleporters, walk-on triggers, locked doors with 16 tiers, and traps. Chains stay inside one block. | `src/world/actionSystem.js`; `DaggerfallAction.cs` |
| F7 | Water by block: flooded blocks with swimming, breath, underwater foes and fog. | `RDBLayout.cs:552-577` |
| F8 | The search: a quest target on one marker somewhere in the maze. The automap reveals only what you have seen. | `Place.cs:385-462`; `Automap.cs:1160-1199` |
| F9 | The type is the identity: a dungeon's type picks its foes, its loot key, its texture set and its music. | `LootTables.cs:123-143`; `DungeonTextureTables.cs` |
| F10 | The same dungeon every visit: layouts are fixed per location. | DFU `MapsFile.cs`; the owner's layout rule |

DUN2 also adds invariants of its own, the "improve" half:

- **I1. Never lost for long.** Information mode always helps, and a way out is always available.
- **I2. Never empty for long.** A median-size dungeon never holds long stretches with nothing to see, fight, search or work.
- **I3. A reason to go deep.** Every dungeon has an end worth reaching.
- **I4. Death is a setback, not an eviction.**
- **I5. Mechanisms are fair.** A trap can be noticed before it bites.
- **I6. Variety where Daggerfall had none to give.** Game-made dungeons stop being copies of the same 187 blocks.

---

# 4. What is wrong today

## 4.1 For the player

| Problem | Evidence |
|---|---|
| Too big, too same | The median dungeon is 10 blocks with 71 foes and 13 piles. The owner's rule "Make dungeons less esoteric" and three size laws exist because of this (`Delve-Arc.md`). |
| Repetition | Each interior block appears in a median of 74 dungeons. Curated blocks reach only game-made dungeons, and there are only 4 of them. |
| Getting lost | The way out knows only cells you have walked (`src/systems/wayOut.js`). The secrets tier and Exact guidance are opt-in. DFU's automap makes big halls slow to reveal. |
| Empty stretches | Foes outside DFU's spawn band are dormant (`src/characters/enemy/enemyMotor.js` `wouldBeSpawnedInClassic`), so other floors sleep. There are at most 3 Delve sites a dungeon. |
| No end | A regular dungeon has no end, boss or payoff beyond quests and Delve vaults. |
| Punishing death | Online you wake outside the door while the dungeon respawns behind you (Instances Open). |
| Invisible traps | Hurt, CastSpell and DrainMagicka traps exist in the data. There is no notice, detect or disarm, and no bible page. |
| Foes that can't follow | The dungeon bakes its navmesh once. A door unlocked later appears to stay a wall to foes, though this is not verified. Teleporters are not in the mesh, and the ported foe-as-obstacle pass (`src/ai/nav/navmesh.js` `syncNavObstacles`) has no caller. |
| No dungeon packs | `src/combat/enemyGroups.js` is a career-to-group map, not packs. A fight doesn't draw neighbours beyond the classic motor. |

## 4.2 For the engineers

| Problem | Evidence |
|---|---|
| The monolith is full | `buildDungeonContext` is at its 8,469 ceiling, as are `createWorldModes` (10,982) and `bootWorld` (33,761). No dungeon feature can be wired in without moving lines out first. |
| It can't run in Node | It needs ARENA2 and a renderer, so tests pin its text: 743 test files name its path. |
| Shared mutable state | 96 host-scope `let`s, 21 written by two or more members (`activeOverlay` has 10 writers). |
| Identity by position | Foes, piles, searchables and doors are keyed by index or offset. Saves, room memory, the automap, Delve, deep stops, Aurum and veins all assume the same build order. |
| Order-dependent random | `regenerateDungeon` seeds the global DFRandom and doesn't restore it. Texture tables and foe tables call `srand` too. |
| Two identities | `locationId` and `mapId` both act as "the dungeon" in different systems. |
| Two marker parsers | Quest markers are parsed from the raw BlocksFile (`place.js`), separately from `layoutRdbBlock`. |
| One mixed marker list | `layout.markers` mixes archive 199 and 216 records in one namespace (`rdbLayout.js`, AUDIT 39 #19 comment). |
| Duplicated laws | Light culling lives in `src/scenes/dungeon.js` and in `worldModes.js`. `tools/dungeonFireProbe.mjs` re-implements the host's collider buckets by hand. Delve's 20/40 respawn numbers copy `dungeonRespawn.js`. |
| Stale memory | A layout change under the same room key is read into the new layout for up to 30 days, or 7 for an instance (Delve-Arc Open). The memory carries no layout identity. |
| Per-client species | Random foe species are rolled at each client's own level. Online, the host's frame wins and `retypeFoe` rebuilds the puppet. |
| Draw and collider cost | About 91 action doors per dungeon before overlapping doors are removed (a 400-dungeon sample), each its own draw and collider bucket. |
| Desync risk | `varied-dungeon-monsters` isn't forced online, and `collectDungeonEnemies` reads it per client. |

---

# 5. Goals, non-goals, success measures

## Goals

1. A dungeon engine Daggerfall Online owns: its own plan format, compiler, runtime modules and generator, with DFU kept as the cited reference and the readers exact.
2. Zero regressions. Every Daggerfall dungeon builds field-identical outputs until a named, flagged change says otherwise.
3. Shrink the host. `buildDungeonContext` moves out group by group, and its ceiling comes down with each move.
4. Make the build testable in Node and in CI without ARENA2, wherever the logic allows.
5. Stable identity: a plan hash per layout and an object ref per thing, in saves and on the wire.
6. Improve the feel through the invariants I1 to I6, each behind its own Features row.
7. New layouts for game-made dungeons from Daggerfall's own kit.
8. Tamriel-wide from the first line.

## Non-goals

- Changing any Daggerfall dungeon's block layout (owner rule).
- Replacing the format readers, the action system's DFU law, the encounter tables or the loot tables.
- Replacing the Abyss's made level, the Elite Gates or the arena. These become `made` plans and keep their own modules.
- A new art style. The Kit uses Daggerfall's models. Studio art is a separate track.
- Raising any number past the power ceiling.

## Success measures

| Measure | How it is read |
|---|---|
| Parity | The census reports 0 differences over 4,232 × 3 sizes, plus the lairs, a spawned sample, the halls and the curated variants, for every compiler stage. |
| Host size | The `buildDungeonContext` ceiling goes down at every phase. The target is under 2,500 logical lines when phase 3 ends. |
| Node coverage | Every compiler stage has a Node test on the real producer, gated on ARENA2, plus data-free tests in CI. |
| Load time | No regression in `npm run perf` (Privateer's Hold sample), plus a new entry-time probe over 20 sample dungeons. |
| Feel | Owner playtests per feature, with the success criteria in section 13 for each. |

---

# 6. Architecture

```
            ┌─────────────────────────── Sources ────────────────────────────┐
 MAPS loc ─►│ classic │ spawned │ lair │ hall │ hollow │ made │ kit (DUN2) │
            └────┬───────────────────────────────────────────────────────────┘
                 ▼  plan transforms: size(small|medium) · curated(slot) · kit(slot)
         ┌───────────────┐   canonical JSON, sha-256 → plan.hash
         │  DungeonPlan  │   (pure data: blocks, ids, type, tier, size, seeds)
         └──────┬────────┘
                ▼  compileDungeon(plan, readers)   [Node · worker · CI]
   layout → markers → actions → geometry → collision → water → lights
          → population (foes, piles, searchables) → fires → flora → sites
          → fingerprints (one digest per stage)
         ┌───────────────┐   transferable buffers + plain records,
         │ DungeonBuild  │   cached in IndexedDB by (plan.hash, COMPILER_VERSION)
         └──────┬────────┘
                ▼  createDungeonSession(build, deps)
   wired modules: geometry · actions · water · lights · foes · loot · automap
   · legibility · director · heart · online · save · overlay · (delve, sd*, eg*)
                ▼
   buildDungeonContext(...)  →  the same api facade (227 properties) the
   hosts already call; worldModes / world / exterior / dungeon.js unchanged
```

## 6.1 Where the code goes

This follows `bible/01-Overview/Code-Map.md`: by layer, then by feature.

| Folder | Holds |
|---|---|
| `src/world/dungeon/plan/` | `dungeonPlan.js` (the schema, canonical form and hash), `planSources.js` (one function per source), `planTransforms.js` (size, curated, kit), `seedLanes.js` |
| `src/world/dungeon/compile/` | `compileDungeon.js` and one file per stage (`stageLayout.js`, `stageMarkers.js`, `stageActions.js`, `stageGeometry.js`, `stageCollision.js`, `stageWater.js`, `stageLights.js`, `stagePopulation.js`, `stageSites.js`), `fingerprint.js`, `compileWorker.js`, `buildCache.js` |
| `src/world/dungeon/kit/` | `kitCensus.js` (computed on the player's machine), `kitGrammar.js` (hand-written rules), `kitGenerate.js`, `kitValidate.js`, `kitServe.js` |
| `src/scenes/dungeon/` | The session and the wired modules: `dungeonSession.js`, `dungeonGeometryHost.js`, `dungeonActionsHost.js`, `dungeonFoesHost.js`, `dungeonOnlineHost.js`, `dungeonSaveHost.js`, `dungeonOverlayHost.js`, `dungeonDirectorHost.js`, `dungeonHeartHost.js`, `dungeonEntry.js` (the transition, moved out of worldModes) |
| `src/systems/dungeon/` | Laws with no scene: `dungeonRespawn.js` (exists), `dungeonTier.js` (exists), `directorLaw.js`, `heartLaw.js`, `trapLaw.js`, `landmarkLaw.js`, `objectRef.js` |
| `src/net/dungeon/` | Wire law for refs and plan hashes: `dungeonWire.js` |
| `tools/` | `dungeonCensus.mjs`, `dungeonParity.mjs`, `kitProbe.mjs` |
| `test/world/dungeon/`, `test/scenes/dungeon/`, `test/systems/dungeon/`, `test/net/dungeon/` | Tests mirror the code |

## 6.2 The facade principle

`buildDungeonContext` keeps its name, signature and api. Each phase replaces a body with a call:

- `api.collider` becomes `geometry.collider`.
- `api.drawFoes` becomes `session.frame(...)`.

Callers never change. The 39 tests that build a real context keep working. The source pins move with the code, as the HOST-SPLIT method requires: `tools/hostMove.mjs` re-aims mutant records and doc anchors, and test assertions that quote moved code are moved by hand in the same change.

---

# 7. The Plan

## 7.1 Schema (v1)

```js
/** @typedef {object} DungeonPlan */
{
  v: 1,                                   // schema version; a change bumps it
  id: {
    mapId: 1204685,                       // the room's id (unsigned)
    locationId: 50015,                    // DFU's seed id (texture, foes, ...)
    region: 17,                           // 0..70 (TAMRIEL-WIDE)
    name: "Scourg Barrow",
    kind: "classic",                      // classic | spawned | lair | hall | hollow | made | kit
    made: null,                           // 'sdRealm' | 'egHall' | 'ketch' | 'court' | 'arenaFloor' | 'undercroft' | null
    mainStory: false,                     // isMainStoryDungeon
  },
  type: 0,                                // DUNGEON_TYPES 0..18 (or the lair's)
  tier: "regular",                        // regular | elite | super
  size: "full",                           // full | medium | small
  sizeStamp: 1,                           // 1..5, the save stamp law
  climate: { base: 300, world: 231 },
  blocks: [
    // in build order; index i is the block instance (bi)
    { i: 0, name: "N0000071.RDB", x: 0, z: 0, start: true,
      src: "bsa",                         // bsa | port (curated) | kit
      index: 912,                         // BLOCKS.BSA or served index
      water: 10000, castle: false },      // from the block's 199.10 marker
  ],
  transforms: [                           // what made this plan from its source
    { op: "size", to: "medium", distinct: true },
    { op: "curated", slot: 2, record: "crypt-hall" },
  ],
  versions: { kit: null, curated: 4 },    // generator and record versions in force
  hash: "…64 hex…",                       // sha-256 of the canonical form without `hash`
}
```

- **Canonical form.** Keys are sorted, there is no whitespace, and numbers are integers only. `water` stays in raw RDB units so no float enters the hash.
- **The hash covers everything that changes the build:** blocks, served indexes, transforms and versions. It leaves out what doesn't, such as the name. Two clients with the same hash compile identical builds.
- **A plan is cheap.** It needs MAPS and the block names only; no models are read. Quest site selection, the travel view, room keys and the automap can all ask for a plan without building anything.

## 7.2 Sources

Each source is a pure function: `(input, ctx) -> DungeonPlan`. All of them wrap code that exists today. Behaviour is unchanged.

| Source | Wraps | Notes |
|---|---|---|
| `planClassic(loc)` | MAPS `loc.dungeon.blocks` | Never re-lays. Main-story plans are marked. |
| `planSpawned(template, salt, px, py)` | `synthesizeDungeonLocation` | Elite tier per `isEliteSpawn`. |
| `planLair(pool, count, mapId)` | `lairLayout` | TAMRIEL-WIDE lairs. |
| `planHall(template, ring, px, py)` | `wildHallPicks`, `synthesizeDungeonLocation` | Elite, no curated. |
| `planHollow(site)` | `sdHollowLocation` | Super tier, always full. |
| `planMade(kind, blocksFile)` | The made levels' own entries | Carries `made`. Its modules replace the host's `_sdRealm`, `_egHall` and `_ketch` flags. |
| `planKit(...)` | Section 14 | Game-made only. |

## 7.3 Transforms

A transform is `(plan, ctx) -> plan`, and composes left to right. A typical chain is `planClassic(loc) |> size(online) |> curated(gameMade)`.

| Transform | Wraps | Rule kept |
|---|---|---|
| `size(to)` | `generateSmallerDungeon`, `generateMediumDungeon`, `distinctInterior`, `onlineDungeonSize` | Never on main story, capitals, the undercroft or Hollows. A quest freezes it. |
| `curated(slot)` | `curatedLocation`, `curatedTakes` | Game-made only, never the start block. |
| `kit(slot)` | Section 14 | Game-made only (decision D2). |

`dungeonPlanFor(hit, opts)` becomes the one door. It replaces `dungeonLocationFor` plus `ownDungeonLocation` in `dungeonTransition`. In phase 1 it returns `{ plan, location }`, where `location` is the same object the host builds from today.

---

# 8. The Compiler

## 8.1 Contract

```js
compileDungeon(plan, readers, { stages = ALL, worker = false }) -> DungeonBuild
```

- **Pure:** it reads only `plan` and `readers` (BLOCKS, ARCH3D, the texture door, the custom-model door). It reads no client setting, player level, time or globals.
- **Deterministic:** every random draw comes from a seed lane (section 10.2).
- **Runs in Node:** no GL and no DOM. Geometry comes out as CPU buffers, and the session uploads them.
- **Staged:** each stage is a function of the plan and the earlier stages' outputs, so a consumer can ask for markers without geometry.
- **Fingerprinted:** each stage emits a 16-hex digest of its canonical output (section 17).

Settings that change outputs today become explicit inputs, never ambient ones:

- The texture mode (`Video/RandomDungeonTextures`) becomes `opts.textureMode`, and it enters the session's key, not the plan hash.
- The foe-selection mode (`AlternateRandomEnemySelection`) becomes a population input. Online it is forced, closing the desync in 4.2.

## 8.2 Stages

| Stage | Today's code it absorbs | Output |
|---|---|---|
| `layout` | `layoutDungeon`, `layoutRdbBlock` (unchanged code, called by the stage) | Per block: origin and placements, with action doors, flats and static doors. `removeOverlappingDoors`. |
| `markers` | The marker half of `layoutRdbBlock`, and `place.js` `_enumerateDungeonQuestMarkersOf` | One typed table (section 8.3). |
| `actions` | Placement classification (`classifyPlacementAction`), the action-door and flat-action registration now in the host's block loop | An action graph: nodes, edges, triggers and kinds (door, special door, mover, effect, relay, teleport, trap) with keys `act:<bi>:<pos>`. |
| `geometry` | The host's per-placement remap (`levelModelRemap`, `applyTextureTable`), `StaticBatchBuilder` input | Static mesh groups by texture as CPU buffers; action placements separate; texture table. |
| `collision` | `collider.addMesh('dungeon', …)`, the trigger surfaces, the cover index | A collider soup and buckets as typed arrays. The one function `tools/dungeonFireProbe.mjs` will import instead of copying. |
| `water` | Water levels from 199.10, `waterQuads` | Per-block level, quads, an `automapWaterLevel` input. |
| `lights` | `collectDungeonLights`, `dungeonAmbientFor`, the culling now duplicated in `dungeon.js` and `worldModes.js` | A light list, ambient by block, and one culling law (`cullDungeonLights`). |
| `population` | `collectDungeonEnemies` (records only), `expandEliteEnemies`, `markDungeonChampions`, `pickDungeonElites`, `wildHallFoes`, the pile list, `searchableKind`, beds, shelves | Foe, pile and searchable records with refs (section 10.1). **Species are not resolved here** (section 9.4). |
| `sites` | `dungeonFirePlan`, `dungeonFloraPlan`, `delveSitePlan` (inputs), `dungeonEndOf`, `reachableEndOf`, `aurumCacheSpotOf`, DUN2's landmarks and heart | Fire, flora, Delve-site, end, heart and landmark plans. |
| `nav` (optional, worker) | `navInputFromCollider` | The bake input, cache-keyed by `plan.hash` and `NAV_BAKE_VERSION`, not by triangle count and bounds. |

## 8.3 One marker table

```js
{ ref: "3:0x1f2c4",        // `${bi}:${position}` - the object ref (10.1)
  bi: 3, position: 0x1f2c4,
  loadID: 1234567,          // blockData.position + obj.position - DFU's LoadID, kept for saves and quests
  archive: 199, record: 15, // 216 rows carry archive 216; never one namespace
  kind: "foeRandom",        // enter | start | questSpawn | questItem | foeRandom | foeFixed | treasureRandom | treasureFixed
  x, y, z,                  // scene metres
  dungeonX, dungeonZ,       // block address, as Place stores it
  flags, factionOrMobileId, soundIndex, actionByte, magnitude }
```

- **`markersOf(plan, blocksFile)`** is the cheap entry. It runs the `markers` stage alone, needs no models, and replaces `place.js`'s private parser. The parity gate (section 17) proves the quest markers' `markerID`, `dungeonX`, `dungeonZ` and order are identical for every dungeon.
- **`kind` replaces the record and archive tests** that every reader repeats today.

## 8.4 Build cache and worker

- `compileWorker.js` runs the compiler off the main thread. Buffers are transferred, not copied.
- `buildCache.js` keeps a build in IndexedDB under `(plan.hash, COMPILER_VERSION, textureMode)`. A cache hit skips the layout, the collider soup and the population. It is evicted on a version bump, and the oldest entries are dropped past a size cap.
- The cache is a cache: the game builds correctly with storage blocked. Every read and write is wrapped, as the rest of the client's IndexedDB use is.

---

# 9. The Runtime

## 9.1 The session

```js
createDungeonSession(build, deps, opts) -> session
session.modules   // the wired modules, by name
session.frame(dt, frameCtx)  // the one per-frame entry, in a fixed module order
session.destroy() // reverse construction order; the slot law holds
```

Every module is built once, owns its state and its frame, and takes `handles`. Handles are live getters and setters for any state still in the host, never copies, as `tools/hostMove.mjs` writes them.

## 9.2 The modules

| Module | Takes over | From today |
|---|---|---|
| `dungeonGeometryHost` | Upload, static batch, draw lists, billboard batches, the texture remap | The block loop's draw half; the api's `staticBatch`, `drawList`, `dynamicDraws` and `billboardBatches`. Owns every GPU allocation it makes (EVERY ALLOCATION HAS AN OWNER). |
| `dungeonActionsHost` | `ActionSystem` wiring, triggers, teleports, traps (section 13.5), door-state events for the nav | The 46-line `new ActionSystem(collider, {…})` deps and `registerFlatAction`. |
| `dungeonWaterHost` | Water queries, breath, underwater fog, block overrides (Ocean Holes) | `waterSurfaceYAt`, `blockWaterLevelAt`, `_blockWaterOverride`, `breathTick`. |
| `dungeonLightsHost` | Point lights, ambient, flicker, fires' lights, one culling law | The culling in `dungeon.js` and `worldModes.js` becomes one call. |
| `dungeonFoesHost` | `buildFoeAt`, the foe step, the spawn band, combat hooks, missiles | The largest group: the enemy setup, `drawFoes`' foe loop, `damageFoe`, `updateMissiles`. It moves last, in pieces. |
| `dungeonLootHost` | Piles, searchables, records, `takeLoot` | It wraps `createRoomLoot` and `createSearchRoom` (already modules). |
| `dungeonAutomapHost` | Ticking, records, the trail, binding | `automapTick` and `automapRecord`; the window stays `createAutomapWindow`. |
| `dungeonLegibilityHost` | Sense, echo, way out, landmarks, trap notice | It wraps `createSensePulse`, `createEchoBook` and `createWayOut` (already modules). |
| `dungeonDirectorHost` | Section 13.2 | New. |
| `dungeonHeartHost` | Section 13.3 | New. |
| `dungeonOnlineHost` | `foesFrame`, `applyFoes`, the own lane, `collectWorld`, `applyWorld`, `sharedWorld`, authority | The 1749-1790 and 5074-6093 groups. |
| `dungeonSaveHost` | `quickSave`, `quickLoad`, `restoreSaved`, stamps and the plan hash | The api's 116-line `restoreSaved`. |
| `dungeonOverlayHost` | `activeOverlay` (10 writers), the window stack, rest asks, chargen | The hardest shared state. It becomes one owner with a `setOverlay` door. |
| Existing | `createDelveHost`, `createLockpickHost`, `createPlayerMagic`, `createDroppedLoot`, `createCamps`, the `createSd*` modules, `createEgSpan`, `standAurumCache` | Unchanged. They take the session's handles. |

## 9.3 Frame order

`session.frame` runs the order `drawFoes` runs today, made explicit as a list the test can pin:

```
respawn → loot claims → rig → hit effects → torches → camps → delve → sd end
→ traits → breath → ambience → survival → triggers → missiles → magic
→ director → foes → fate → sounds → draws → heart → hud → way out
```

## 9.4 Species resolution

The compiler stores a random foe as `{ marker, slot, table }`. The session resolves the species with `resolveSpecies(record, levelSource)`:

- **Offline:** `levelSource` is the player, and the result is DFU's law exactly (`chooseRandomEnemyType`).
- **Online:** the room's host resolves it and the frame carries the type. Puppets never roll a species, so `retypeFoe` stops being a repair and becomes dead code.

The relay's minimum version for this is the same as for refs (section 11).

---

# 10. Identity, seeds and determinism

## 10.1 Object refs

One ref per thing, readable, stable for a given plan:

| Thing | Ref | Notes |
|---|---|---|
| RDB object (model, flat, marker, light) | `<bi>:<position>` | `position` is the object's byte offset in its block, which is what `act:` keys and searchables use today. |
| Action object | `act:<bi>:<position>` | Unchanged. |
| Foe from a marker | `foe:<bi>:<position>` | An Elite or Super copy appends `#<n>` (n = 1, 2). |
| Foe off the layout | `own:<kind>:<id>` | Quest, encounter, summon: the own lane already names these. |
| Pile | `loot:<bi>:<position>` | 199.19 or 216. |
| Searchable | `srch:<bi>:<position>` | Today's cooldown key is already `<bi>:<position>`. |
| Fire, flora, site, heart, landmark | `fire:<k>`, `flora:<bi>:<k>`, `delve:<i>`, `heart`, `mark:<bi>` | From the `sites` stage, in its order. |

Refs never replace LoadIDs. `loadID` stays on every marker record, because quest saves store `markerID = loadID` and DFU's scripts address markers by index within those lists.

**Index compatibility.** The build keeps the current index order exactly, because the parity gate holds it, and exposes `indexOfRef` and `refOfIndex` for foes, piles and searchables:

- Old saves and old peers keep working by index.
- New saves and new frames write refs, and readers prefer refs.

This is how the migration avoids a flag day.

## 10.2 Seed lanes

Every random draw in the compiler and in the new modules comes from a named lane:

```js
dungeonLaneSeed(plan, 'fires')      // hash32(plan.id.mapId, plan.id.locationId, LANE_FIRES)
withDfSeed(seed, () => …)    // DFRandom setSeed / srand, saved and restored around fn
```

- **Classic outputs stay DFU-exact.** The texture table and the classic foe table still use `srand(locationId)`. The size re-lay still uses `setSeed(mapId)`. Each now runs inside `withDfSeed`, which restores the generator after, as `lairLayout` already does. Their outputs don't change, but order dependence goes away.
- **Every new draw uses `dungeonLaneSeed`,** never DFRandom and never `Math.random`. A test sweeps the new folders for `Math.random` and for `srand` or `setSeed` outside `withDfSeed`.

## 10.3 Which id is which

The plan carries both ids and says which is for what:

- `mapId` is the room's identity and the size draw.
- `locationId` is DFU's seed for its own laws.

New code reads `plan.id.mapId` or `plan.id.locationId`, never a location object, so the choice is made once, here.

---

# 11. Online

## 11.1 What does not change

- **Room keys:** `dungeon:m<mapId>[.m|.s][.c<n>]` and the instance keys. `WORLD_ROOM` is not touched in phases 1 to 5.
- **One simulation per room**, the host client's (SEAT-LIVE). The foe stream, the own lane and the act fan-out are unchanged.
- **The respawn numbers:** 20, 40 and 30 minutes, the owner's and Mac's.
- **The relay never parses room memory.**

## 11.2 Plan hash in the room's memory (client only)

The relay splices the memory blob into a joiner's welcome raw, so the layout check can live in the blob.

- `sharedWorld()` adds `ph: plan.hash` and `cv: COMPILER_VERSION`.
- `restoreSharedWorld()` refuses a memory whose `ph` differs. It plays fresh and says so once, with the existing `LAYOUT_MISMATCH_TEXT`.

This fixes the stale-memory problem in 4.2 (Delve-Arc Open) for public rooms and instances alike, with **no relay deploy.** A memory with no `ph` (written by an older page) is read as today, through the stamp checks.

## 11.3 Refs on the wire (relay deploy, batched)

- **Phase 4:** the full foe frame (`FOES_FULL_MS`) carries a ref for each index, delta frames keep indexes, and acts carry refs. `validSharedFoe` and `validActionRecord` accept either, and the host resolves a ref first.
- **Version gate:** a new `DUN2_RELAY_MIN` gates the ref-only shape. Below it the page sends indexes as today. This is the Delve pattern (`delveOk` / `delveReady`).
- **Batched deploy:** the relay's import graph hash (`test/net/relayversion.test.js`) means any change to a law the relay imports forces a deploy that drops every player. DUN2 batches its relay-side changes into one release, scheduled with Mac.

## 11.4 Frame budget

`FOES_FRAME_MAX` is 64 KiB, proven at 151 markers with 3 foes each. Patrols (section 13.2) move foes that exist; they add none. The delta frames grow with moving foes, so phase 5 includes a probe with `onlineFrameProbe.mjs` over the largest Super and Elite dungeons, with the director on. Refs are longer than indexes, which is why only the full frame carries them (11.3).

## 11.5 New simulation, one owner

The director (section 13.2), the heart guardian (13.3) and trap state (13.5) are run by the room's host and published in the room's memory. They are pure functions of the plan, the collider and the room clock, so a host hand-off (`ownHandOverFrame`) resumes them exactly.

---

# 12. Saves and quests

## 12.1 Saves

- The dungeon record adds `ph` (the plan hash) and `refs: true`.
- `needsStartWarp` compares `ph` when both sides have one, and otherwise falls back to the stamp. This closes the gap where a main-story dungeon's record lands by index on a layout that differs. Their layouts never change, but the check stops depending on that being true.
- `collectWorld` writes refs. `applyWorld` reads refs, else indexes through `indexOfRef`.
- **Read old forever.** Realm checkpoints live in R2 and can't be migrated before a deploy, so the loader accepts every shape it has ever written. A fixture of each historic shape is minted by the real `collectWorld` at each version, kept under `test/fixtures/`, and must load.
- Stamps 1 to 5 keep their meanings, and DUN2 mints none. A Kit plan's identity is its hash.

## 12.2 Quests

- **One parser.** `place.js` calls `markersOf(plan, blocksFile)`, with the parity gate in section 17.
- **Repeated blocks.** `sceneMarkerOf(blocks, markerID, dungeonX, dungeonZ)` takes the block address the quest already stores. When an ID repeats, it picks the block at that address. This resolves the 126 dungeons where DFU's workaround returns null. It is a named departure from `GameObjectHelper.cs:1165-1186`, written at the site.
- **Sizes and re-lays:** `questRepair.js` is unchanged. A Kit plan never hosts a main-story quest, and its quest markers are minted like Daggerfall's (section 14.5), so remote quests work there.
- **Main story:** no main-story dungeon is ever resized, curated or kitted. The plan's `mainStory` flag is the guard, and a test walks the 14 ids.

---

# 13. The feel features (Classic and Made tracks)

Each feature is a Features row with an id, a default, an online rule, the invariant it serves and the owner decision it needs. None of them moves a block, a marker or a door. Where a feature places anything, it uses Delve's site laws: off doors, off markers, off the way in, on level floor, the same on every client.

## 13.1 Landmarks (I1) - `dungeon-landmarks`, on, the player's

- **What:** each interior block instance gets a name from its type and kind, such as "the Flooded Gallery" for a W block in a Mine or "the Ossuary Stair" for an N block in a Crypt. The name is drawn by `dungeonLaneSeed(plan, 'landmarks')` from a bank per dungeon type.
  - It shows once as a HUD line the first time you enter the block.
  - It also shows as a label on the held map's 3D sheet and in Information mode.
- **Why:** Daggerfall's mazes have no names inside them. A name per block gives the player "I've been in the Flooded Gallery" without spoiling a route.
- **Law:** `src/systems/dungeon/landmarkLaw.js`. Names follow PLAIN-TEXT and the localisation path (`locales/`). It names a place, never a direction.
- **Success:** in playtests, players name where they are when asked.

## 13.2 The Director (I2) - `dungeon-director`, on, forced on online

The Director keeps Daggerfall's populations and makes them act like they live there. It adds no foe and moves no marker.

**Noise travels the maze:**
- A fight's noise (a weapon hit, a spell, a death cry) reaches foes along the navmesh, by path length, not straight-line distance.
- Closed doors cut the path. The muffling departure already in `enemyMotor.js` becomes geometric.
- A foe it reaches, inside the classic spawn band or its block's neighbours, wakes, hunts the noise's source for `GIVE_UP_TICKS`, and returns to its marker.
- Dormant foes on other floors stay dormant unless the noise reaches them, so DFU's spawn band, and its feel, holds.

**A few foes walk:**
- In each block, `dungeonLaneSeed(plan, 'patrol')` picks at most two random-marker foes.
- Each walks a loop between its marker and up to two markers within 25 m of path, on the navmesh, at the motor's walk speed.
- Fixed foes (199.16) and passive foes (`actionByte 99`) never patrol.

**Kin share a target:** foes of the same career group (`enemyEntityGroup`) within 8 m of path share a detection, as the wilderness camps already do.

**No pop-in:** a respawn due by the respawn law is held while any player within 40 m is in the foe's block, or any player within 100 m has line of sight to its marker. The numbers stay 20, 40 and 30 minutes; only the "not while watched" condition is new (decision D4).

The distances and counts above (25 m, 8 m, two patrols a block) are starting values, set in the law module and tuned in playtest.

**Where it runs and what it uses:**
- It is run by the room's host. Patrol phase and wake state ride the foe frame's existing state bits, and wake timers ride the room clock.
- It calls the ported but unused `syncNavObstacles`, so walking foes route round each other.
- It needs the nav door states in 13.6.

**Success:** a fight in an N block draws 1 to 3 neighbours more often than not. Patrols are met within 2 minutes of entering a median dungeon. No foe appears in sight of a player.

## 13.3 The Heart (I3) - `dungeon-heart`, on, forced on online

- **Where:** the plan's end is `reachableEndOf`, already used for revenant lairs and the Abyss Rift. At its nearest Delve-legal disc stands the heart: a guardian and a heart cache.
- **The guardian** is one elite from the dungeon's own table (`pickDungeonElites`, `promoteEliteFoe`), with the boss-trait law (`BOSS_TRAITS`). In a regular dungeon it takes the place of the one elite the normal chance may roll, so a regular dungeon still holds at most one elite. Elite and Super dungeons keep their own elite counts plus the guardian.
- **The heart cache** is a vault rolled by the existing vault law (`src/systems/delve/delveVault.js`). So no new loot law, no new number and no new rung (POWER-CEILING), and LOOT-GATE applies unchanged. It opens when the guardian falls. It holds once per respawn, keyed `heart` in the room's memory and the save.
- **The way back:** a heart stone beside the cache offers a one-way return to the start block's enter marker, using the teleport law of DFU's action 0x0E (`DaggerfallAction.cs:583-606`). It is offered once the guardian falls, and it ends the dungeon on a high note instead of a long walk back.
- **Not in:** main-story dungeons, Privateer's Hold, made levels, palaces, or anywhere Delve stands none (`delveStandsNone`).
- **Text:** the cache says it holds gold, a Magic or better piece and treasure, never its odds.
- **Success:** players report a reason to finish. Heart reach rate is measured from the existing session metrics.

## 13.4 Last fire (I4) - `dungeon-last-fire`, online only

- **What:** online, a death in a dungeon wakes you beside the last dungeon fire you stood by for 4 s, on a side whose floor is at the fire's level. The fires come from `dungeonFirePlan`: one at the entrance, one deep, the rest spread out.
- **What stays:** the world host's respawn runs first, so the heal, the gold penalty, the revenant's theft and the ended chase are as at the door. With no fire, or no floor beside it, you wake at the door, as today. Privateer's Hold keeps its rise at the start.
- **Why:** this closes "A dungeon death still wakes you outside the door" (Instances Open) without changing the penalty.
- **Needs** decision D5.

## 13.5 Fair traps (I5) - `dungeon-traps`, on, forced on online

DFU's trap actions stay exactly as DFU runs them (Hurt 21-25, CastSpell, DrainMagicka). What is new:

- **Notice.** Look round (`dungeonSense.js`) gains a fifth kind, "danger", for trap triggers within `SENSE_M` and in sight. It is told apart by shape and colour, like the other four kinds. A trap is also noticed passively at 3 m with a Luck check rolled once per trap per visit, on `dungeonLaneSeed`.
- **Disarm.** A noticed trap's trigger takes the lockpick minigame (`src/scenes/lockpickHost.js`) at a difficulty from its magnitude. Success stops the trap until the dungeon's respawn; failure springs it.
- **Poison.** DFU's action 0x1A is an empty stub. DUN2 makes it apply the classic poison the effect's magnitude names. It is a named departure from `DaggerfallAction.cs:786-789` (decision D6).
- **Bible:** a page of its own, `bible/03-World/Dungeon-Traps.md`.
- **Success:** in a playtest of N0000007's stair, the player notices the trap before stepping on it more often than not.

## 13.6 AI that follows (I2) - part of `enhanced-ai`

- **Door spans.** Door spans are baked into the navmesh as tagged regions and filtered at query time by the door's current state: open, closed, locked or magically held. No re-bake when a lock changes; the query sees it at once.
- **Teleporters** are off-mesh links, from the action graph's teleport edges. A hunting foe follows you through one. Flyers and swimmers keep the classic vertical.
- **Movers.** Spans over movers are tagged and are walkable only at the mover's rest pose.
- **Cache key:** the nav cache key becomes `plan.hash` plus `NAV_BAKE_VERSION`.
- **Not new:** this is the Enhanced-AI arc's own work, finished. Its stale Features note ("Pathfinding works in dungeons only for now…") is corrected in the same change.

## 13.7 Mood by type (F9) - `dungeon-moods`, on, the player's

Small, data-driven departures, tied to the dungeon's type and to the light's own flat:

- **Light colour by source.** A torch flat's light is warm, a candle's is pale, and a Volcanic Caves light leans red. Today every RDB light is the same white, intensity 0.8.
- **Ambient tint by type,** inside the Enhanced Lighting lane's dungeon ambient. Darkness stays the default; the tint changes hue, not level.
- **Integration:** it works with Better Ambience's fog by name, never against it.
- **Classic:** the Classic lighting stays one choice away.

## 13.8 Dressing (I6, Classic) - `dungeon-dressing`, on, the player's

- **What:** per dungeon type, a small set of Daggerfall's own clutter flats, collision-free, placed on the compiled floor by the site law.
- **The set** comes from the flats the type's own blocks already use. The census counts them per type on the player's machine, so the dressing always comes from that type's own art.
- **Limits:** at most a few per block. Never on a marker, door or way, never in water and never in a castle block.
- **Why:** it gives the 74 dungeons that share a block different floors to look at, without changing a layout.
- **Success:** in a side-by-side blind test of two dungeons sharing a block, players tell them apart.

## 13.9 Size presets stay

Sizes stay as they are: small, medium, full and the online mix. DUN2 changes no size law. Medium's Open item (the room named by size, not by draw) is closed by 11.2's plan hash: the memory now knows its layout.

---

# 14. The Kit: new layouts for game-made dungeons

## 14.1 Why the Kit

- **Repetition.** Game-made dungeons today are clones of Daggerfall's layouts (spawned, Elite, halls, the Hollow), or Daggerfall's blocks re-laid on DFRandom (lairs). The player meets the same 187 blocks everywhere, and the 9 provinces past the Bay have no layouts of their own.
- **The pieces are already there.** Section 2.2 shows Daggerfall's blocks are modular: a kit of pieces on a 6.4 m grid in quarter turns. A generator that uses the same pieces under the same local rules makes new blocks that feel like Daggerfall's because they are made of Daggerfall.

## 14.2 What the repository holds, and what it never holds

**Holds:**
- The generator's code.
- A hand-written grammar: piece roles, room templates, mechanism templates and density targets, which name model ids and nothing more.
- The validator.
- A Kit version number.

**Never holds** (doctrine, "A render of game data is game data"):
- Any geometry, render, raster or block of the game.
- Any table derived from ARENA2's contents: sockets, adjacency or bounds.

Those are computed on the player's machine from their own ARENA2 by `kitCensus.js`, cached in IndexedDB, and versioned with the Kit. The curated blocks set this line ("built from a base block rather than a whole World Data JSON, so no block of the game's enters the repository", `Delve-II.md`). Whether a hand-written grammar naming model ids is clean is decision D7.

## 14.3 The census (on the player's machine)

Over the 172 interior blocks and 15 border caps:

1. **Pieces.** For each model id: its tag (`C0I`, `DOR` and so on), its bounds, and the cells it covers on the 8 × 8 grid at each quarter turn.
2. **Sockets.** For each piece and turn: which of its cell faces are open, by casting rays through each face of each covered cell against the model's triangles. A face with a clear path at standing height is open.
3. **Adjacency.** Every pair of pieces that touch in a real block, by face, turn and Y offset. This is the local grammar Daggerfall's designers used, learned from their own blocks.
4. **Edge signatures.** For each border cap, which edge cells are open on its inner face. A generated interior block must open exactly there on every side a cap may close.
5. **Densities by type and letter.** Random foes per block, treasure, quest markers, lights per cell, action chains per block, and the Y span.

## 14.4 Generation

`kitGenerate(spec, seed) -> rdbBlockJson`:

1. **Frame.** Fix the edge signature for each side from the caps the plan will use.
2. **Rooms first.** Place 2 to 5 "room" pieces (large `C**` and `XXX` pieces the grammar marks as rooms) on chosen cells and levels, with room templates per type.
3. **Corridors.** Fill between rooms and the edge openings with a constrained solver over the 8 × 8 × L grid. Each cell takes a piece-and-turn whose sockets agree with its neighbours by the census adjacency (wave-function collapse over learned adjacency). A failed cell restarts that region on the next sub-seed.
4. **Levels.** Stairs and shafts from the grammar join levels. Each block holds at least two levels (F2), within its letter's measured Y span.
5. **Water.** A W-kind block takes a water level under its lower level. Wet pieces and wet foes follow (F7).
6. **Mechanisms.** From a template library: a lever opening a door, a lever raising a bridge, a teleporter pair, a lever-only door and a trap. They are written as RDB action records with chains inside the block (F6) and the same flag vocabulary `rdbLayout.js` reads.
7. **Markers.** 199.15, 199.19, 199.11/18 and lights at the type's measured densities, placed by the site law on reachable floor. At least 2 quest markers per interior block, so remote quests can use a kit dungeon (F8). A start block takes 199.10 and 199.8 and the exit door model 70300.
8. **Serialise.** The block becomes a world-data RDB block (`rdbBlockFromJson`'s shape). It is served through the world-data door (`registerPortBlockOf`) at an index range of its own, past the curated range (`907000+n`). Object positions start in a reserved range past `CURATED_POSITION`, so LoadIDs never clash with BSA blocks or curated ones.

## 14.5 Validation

`kitValidate(block)` must pass before a block is served. A failed seed takes the next sub-seed, at most 16 times; after that the plan falls back to the source's own block, so a dungeon is never missing. The checks:

| Check | How |
|---|---|
| Reachable | A navmesh bake of the block with its caps reaches every marker, every edge opening and every lever from the start or the openings. |
| Fits | Every model id exists in ARCH3D. No two pieces overlap past a tolerance. No marker sits inside geometry. |
| Fair | No marker within 2 m of a door. Every lever-only door has its lever on the reachable side. No chain crosses the block. Traps follow 13.5. |
| Like Daggerfall | Densities sit within the type's measured p10 to p90. The Y span is within the letter's. The light count is within its range. |
| Budget | Triangles and draw groups under the largest real N block's. |

## 14.6 Where the Kit goes, in order

1. **Lairs past the Bay** (`tamrielDungeons.js`). They are already grown on DFRandom from pools, and no Daggerfall layout exists to keep. They get one kit block in place of one interior block, at a rate the owner sets (decision D8), then more.
2. **Spawned dungeons and Elite,** in the curated slot's way: one interior block, never the start block.
3. **Zone halls and the Hollow,** after the Director is proven there.
4. **Never Daggerfall's own dungeons,** unless the owner changes the layout rule (decision D2).

The room key gains a tag for a kitted plan, `.k<kitVersion>`, the way curated blocks carry `.c<n>`. This needs the `WORLD_ROOM` shape to accept it, and a relay deploy, so it ships in the batched relay release (11.3).

## 14.7 The lab

`?dungeon=kit` opens the existing bench (`src/scenes/delve/delveBench.js`, the `delve.html` page) on a generated block. You can turn the seed, see the census's sockets, the validator's report and the nav, walk the block and export the spec. Nothing is written to the repository.

---

# 15. Performance

**Measure first.** Phase 0 adds an entry-time probe (`tools/dungeonEntryProbe.mjs`). It enters 20 sample dungeons (5 small, 5 median, 5 large, Scourg Barrow, Privateer's Hold, a lair, a Hollow and an Elite) and reports the time per stage. `npm run perf` stays the frame gate.

| Cost | Today | DUN2 |
|---|---|---|
| Layout | About 6 ms per dungeon, headless | Unchanged, plus the cache |
| Collider soup and population | On the main thread at entry | In the compile worker; cached by plan hash |
| GPU mesh | Static batch built on first draw | Unchanged, fed from transferred buffers |
| Action doors | About 91 per dungeon before overlap removal, each its own draw and bucket | Instanced: one draw per door model, per-instance transforms. Buckets stay per door, since collision needs them. |
| Navmesh | Baked on first frame in a worker, cached by triangle count and bounds | Same worker, cached by plan hash; door spans tagged, never re-baked |
| Lights | Culled per frame in two places | One law, one place |

Targets:
- No regression in the probe or in `npm run perf` at any phase.
- A cache-hit entry at least as fast as today's best case.

---

# 16. Migration plan

Each phase ships on its own and leaves the game working. Each lowers the host ceiling it moves code out of. Each lists its own exit. No phase starts the next phase's behaviour.

## Phase 0 - Ground truth (no behaviour change)

- **Tools:**
  - `tools/dungeonCensus.mjs`: the census in Appendix B, made a tool.
  - `tools/dungeonParity.mjs`: the per-stage fingerprints, over every plan.
  - `tools/dungeonEntryProbe.mjs`: the entry-time probe.
- **Golden digests:** a 16-hex digest per dungeon per stage, written locally from today's code. Whether they are committed is decision D9: they are hashes, not data.
- **Bible:** `bible/03-World/Dungeons.md`, how dungeons work now, which the later phases update.
- **Exit:** the census and fingerprints reproduce bit-for-bit on two runs and on two machines.

## Phase 1 - The Plan (no behaviour change)

- **Code:** `src/world/dungeon/plan/` with `dungeonPlanFor`. `dungeonTransition` asks it and hands `plan.location` on, the same object as today.
- **Seeds:** `withDfSeed` around `regenerateDungeon`, the texture table and the foe tables.
- **Wiring room:** `dungeonTransition` moves out of `worldModes.js` into `src/scenes/dungeon/dungeonEntry.js` with `tools/hostMove.mjs`. This lowers `createWorldModes`' ceiling and gives the later phases room to wire.
- **Tests:** data-free tests for canonical form and hash stability. An ARENA2 test that every Bay dungeon's plan hash is stable and distinct where layouts differ.
- **Exit:** census parity at 0 differences. Mac plays a dungeon of each kind.

## Phase 2 - The Compiler (no behaviour change)

- **Moves:**
  - The host's build prelude and block loop (about lines 476-1063) move into the stages, called by the host.
  - `markersOf` replaces `place.js`'s parser.
  - One light-culling law replaces the two copies.
  - `tools/dungeonFireProbe.mjs` imports the collision stage.
- **Tests:** a Node test on the real producer per stage, ARENA2-gated. Data-free tests of each stage's logic on minted fixtures from the stage's own producer.
- **Exit:** census parity at 0 differences per stage. The host's ceiling drops by the moved logical lines; the prelude and block loop are about 590 physical lines. The pins that quote them are re-aimed (`npm run cites -- --check` and `test/tooling/mutantdrift.test.js` green).

## Phase 3 - The Runtime split (no behaviour change)

- **Moves:** groups move out in hostScope's cheapest-first order:
  1. automap
  2. sense, echo and way out
  3. missiles
  4. `collectWorld` / `applyWorld`
  5. the super-dungeon group
  6. water
  7. lights
  8. geometry
  9. actions
  10. room foe streaming
  11. the own lane
  12. combat
  13. loot records
  14. saves
  15. the overlay owner
  16. `drawFoes`, stage by stage
- **Shape:** each move is one change, behaviour unchanged, with the HOST-SPLIT method's steps 1 to 5.
- **Exit:** `buildDungeonContext` under 2,500 logical lines, as a facade over the session. Every move's mutants are green.

## Phase 4 - Identity (behaviour-safe; one batched relay release)

- **Refs:** in the build, saves and room memory (`ph`, `cv`), with reading of old shapes kept.
- **Repeated blocks:** `sceneMarkerOf` by block address.
- **Species:** resolved by the room's host; puppets never roll.
- **Desync:** `varied-dungeon-monsters` forced online.
- **Navmesh:** door spans and teleporter links in the nav (13.6).
- **Relay:** one batched release with refs on the wire, `DUN2_RELAY_MIN` and the `.k` tag shape, scheduled with Mac.
- **Exit:**
  - `test/net/world1` to `world4`, `respawn1`, `own1`, `instances1` and `instances2_relay` green.
  - A two-page probe (`delveOnlineProbe.mjs`'s harness) plays a dungeon across a host hand-off.
  - Saves of every historic shape load.

## Phase 5 - The feel (behaviour change, each its own row)

- **Order:** landmarks, traps, mood, the Director, the Heart, dressing, last fire. Each row starts at the default its owner decision sets.
- **For each:** a law module with pins, a host module, the bible page in the same change, `ste-notes` patch notes, and a playtest against its success criteria.
- **Exit:** each feature's success criteria are met in an owner playtest.

## Phase 6 - The Kit (behaviour change, game-made only)

- **Code:** census, grammar, generator, validator, lab.
- **Rollout:** lairs past the Bay first, at the owner's rate, then spawned and Elite, then the halls and the Hollow.
- **Exit:** a kit corpus gate. Over 1,000 seeds per type, the validator passes after at most 16 sub-seeds every time, with no fallback. Owner playtests in two provinces past the Bay.

## Phase 7 - Retire

- **Removed:** the old paths once the new are default and proven: the private marker parser, the duplicated culling and `retypeFoe`.
- **Flags:** retired flags delete their sentence (RETIRING A FLAG DELETES THE SENTENCE).

---

# 17. Verification: how we know nothing broke

## 17.1 The parity census

`tools/dungeonParity.mjs --all` compiles every plan with the old path and the new path and compares their fingerprints per stage. The corpus:

- All 4,232 Bay dungeons at full, medium and small.
- Every lair past the Bay the world places.
- A spawned sample of 500 pixels with salts.
- The zone halls of 7 relay days.
- Every curated variant.
- The made levels.

As built, the census lays the Bay's 4,232 dungeons at full size and at each smaller size that lays anew, 400 spawned
dungeons and 160 lairs past the Bay: 10,518 in Daggerfall's blocks, and each again forged as the world lays it
(`forged-<corpus>`), 10,518 more. The halls, the curated variants and the made levels are not in it yet.

**The fingerprints:**

| Stage | Fingerprint covers |
|---|---|
| plan | The hash, plus the block list in order |
| layout | Per block: origin and the placements' (model id, matrix) in order |
| markers | Every record's (ref, loadID, kind, x, y, z, dungeonX, dungeonZ, flags) in order |
| actions | Every node's (key, kind, flags, axis, duration, magnitude, next, prev, lock) |
| collision | Triangle count and a hash of the quantised soup, per bucket |
| water | Per-block level and quads |
| lights | Per light (x, y, z, range) and the ambient per block |
| population | Foes' (ref, marker, slot, table, flags, elite, champion), piles' (ref, archive, record), searchables' (ref, kind) |
| sites | Fires, flora, Delve plan hash, end, Aurum spot |
| quest | `markersOf` against `place.js`'s parser: (markerID, dungeonX, dungeonZ) per list, in order |

**The rule:** a phase that claims "no behaviour change" ships only at 0 differences. A phase that changes behaviour names the stages it changes and, for each, the census diff the owner reviewed.

## 17.2 In CI, without ARENA2

CI has no ARENA2. What CI runs:

- The plan's canonical form and hash.
- The seed lanes and `withDfSeed`, including restoring the generator around a throw.
- The ref and index maps.
- The wire validators for refs.
- Save shapes of every historic version, from fixtures minted by the real producer.
- The Director's, Heart's, trap and landmark laws, on builds the real compiler makes from small hand-written test blocks. The blocks go through the world-data door's own reader (`rdbBlockFromJson`), name no game model, and carry markers, chains and a box floor. The shape is the producer's (TEST THE SHAPE THE PRODUCER MINTS) and no game data is needed.
- The frame-order list.
- Mutation pins on every new law (`tools/mutate.mjs`).

## 17.3 Locally, with ARENA2 (Mac's run, as today)

- The parity census.
- The Node stage tests on real data.
- The kit corpus gate.
- `npm run perf` and the entry-time probe.
- `delveOnlineProbe.mjs`-style two-page probes.
- `tools/delveSiteProbe.mjs --all`, `dungeonFireProbe.mjs --all` and `dungeonFloraCheck.mjs --all`, unchanged and still green.

## 17.4 Dual run

`?dungeon2=shadow` (development only) compiles each entered dungeon on both paths and logs the first differing field. It runs during phases 1 to 4 so day-to-day play exercises parity.

## 17.5 Determinism across clients

A Node test loads the compiler in two fresh module instances, with different call orders before them (a texture table rolled, a size re-laid), compiles the same plan, and requires equal fingerprints. It is the test that order-dependent randomness can't pass.

---

# 18. Owner decisions

| # | Decision | Recommendation | Default until decided |
|---|---|---|---|
| D1 | The work's label and this spec's place | DUN2, this spec at the repo root beside `WORLD_2.0.md`, the bible updated per phase | As written |
| D2 | May Kit blocks ever stand in Daggerfall's own dungeons? | No. Keep the layout rule; the Kit serves game-made dungeons. | No |
| D3 | The Heart: a guardian and a vault at every regular dungeon's end, plus the way back | Yes, rolled by the vault law, so no new number | Off until decided |
| D4 | Respawn not while a player is in the block or in sight of the marker | Yes; the numbers are unchanged | Off until decided |
| D5 | Last fire: an online dungeon death wakes you at the last fire you rested at | Yes; the penalty is unchanged | Off until decided |
| D6 | Poison traps do what their flag says (a departure from DFU's empty stub) | Yes, named at the site | DFU's stub |
| D7 | Is a hand-written grammar that names ARCH3D model ids clean under the doctrine? (No geometry or derived table is committed.) | Yes. Curated records already name model ids (`src/assets/delve/`). | Treated as yes; reviewed before phase 6 |
| D8 | The Kit's rate in lairs past the Bay | One kit block per lair at launch, more after playtests | 0 |
| D9 | May the parity census's per-dungeon digests (16-hex hashes) be committed? | Yes; they are one-way digests, not data or renders | Kept local |
| D10 | The Director's patrols and noise, forced on online | Yes; one simulation per room | Off until decided |
| D11 | Offline persistence: keep DFU's rebuild on re-entry, or give offline the online respawn law | Keep DFU's offline (SCOPE1 keeps the reference where nothing is gained) | DFU's |
| D12 | Does the Forge lay Daggerfall's own dungeons by default? | Game-made dungeons by default; Daggerfall's behind a Features row | Decided: every dungeon, the main story's too |

---

# 19. Risks

| Risk | Likelihood | Effect | Mitigation |
|---|---|---|---|
| The pin churn (743 files) slows the moves | High | Weeks of re-aiming | `tools/hostMove.mjs` re-aims mutants and anchors. Moves are small, cheapest-first, one group per change. |
| A missed consumer of the index order | Medium | A save or room memory lands on the wrong foe | Parity on population order; refs plus index maps; historic save fixtures; the `ph` check. |
| The relay deploy drops players | Certain, per deploy | Session disruption | One batched relay release, scheduled with Mac; the page works below `DUN2_RELAY_MIN`. |
| The Director grows the foe frame | Medium | Over 64 KiB in Super | Patrols add no foes; deltas only; probe on the largest Super and Elite. |
| Kit blocks feel off | Medium | Variety without the feel | Learned adjacency, measured densities and the "Like Daggerfall" check; lab review; owner playtests before each rollout step. |
| A grammar or census crosses the doctrine | Low | Data in the repo | Derived tables computed on the player's machine only; D7 asked before phase 6. |
| Two hosts still at their ceilings | Certain | No room to wire | Phase 1 moves `dungeonTransition` out of `worldModes.js` first. |
| Scope creep | Medium | A phase never ends | Each phase ships alone and its exit is written above. |

---

# Appendix A - Today's files, by job

| Job | Files |
|---|---|
| Readers | `src/formats/blocksFile.js`, `src/formats/mapsFile.js` |
| Layout | `src/world/rdbLayout.js`, `src/world/dungeon/dungeonLayout.js` |
| Sizes and variants | `src/world/smallerDungeons.js`, `src/world/spawnedDungeons.js`, `src/world/tamrielDungeons.js`, `src/systems/wild/wildDungeons.js`, `src/systems/superDungeon/sdSite.js`, `src/world/dungeon/curated*.js` |
| Look | `src/world/dungeon/dungeonTextures.js`, `dungeonLights.js`, `dungeonFires.js`, `dungeonFlora.js` |
| Actions and collision | `src/world/actionSystem.js`, `src/player/collider.js` |
| Foes | `src/characters/dungeonEnemies.js`, `src/characters/encounterTables.js`, `src/characters/enemy/enemyMotor.js`, `src/ai/enhancedMotor.js`, `src/ai/nav/` |
| Legibility | `src/systems/dungeon/dungeonSense.js`, `dungeonEcho.js`, `src/systems/wayOut.js`, `src/systems/automap/automap.js` |
| Encounters | `src/world/dungeon/delveSites.js`, `src/scenes/delve/`, `src/net/delve/`, `src/systems/delve/` |
| Host | `src/scenes/dungeonContext.js`, `src/scenes/worldModes.js` (`dungeonTransition`), `src/scenes/dungeon.js` |
| Online | `src/net/online.js`, `src/net/wire.js`, `src/net/instanceRoom.js`, `server/src/index.js`, `server/src/delveRoom.js`, `src/systems/dungeon/dungeonRespawn.js` |
| Quests | `src/systems/quest/place.js`, `sceneMount.js`, `questRepair.js` |
| Saves | `src/systems/save/save.js` |

# Appendix B - The census

Section 2's numbers came from four Node scripts over MAPS.BSA and BLOCKS.BSA through the repo's own readers (`MapsFile`, `BlocksFile`):

1. **Dungeons:** count, types, sizes, borders, starts and block reuse.
2. **Density:** markers per dungeon and per letter, action chains and Y spans.
3. **The kit:** model ids, tags, rotations and the cell grid.
4. **Quest markers by letter.**

Phase 0 makes them `tools/dungeonCensus.mjs`. They run in seconds with `ARENA2_PATH` set, and print only counts.

# Appendix C - DFU reference (master `3d85a283`)

| Topic | Where |
|---|---|
| Layout record, block letters, water and the castle flag | `DFLocation.cs:618-681`, `MapsFile.cs:1342-1352`, `DaggerfallDungeon.cs:321-328` |
| Assembly order | `GameObjectHelper.cs:589-641` (per-block link dictionary at 605) |
| Models, exit doors, action doors | `RDBLayout.cs:586-691`, `751-765` |
| Editor flats 199 | `RDBLayout.cs:336-406`, `DaggerfallBillboard.cs:78-79, 222-229` |
| Foes | `RDBLayout.cs:512-524, 1337-1535`; `RandomEncounters.cs:22-627`; `EnemyEntity.cs:276-303` |
| Textures | `DungeonTextureTables.cs:22-121`; `DaggerfallDungeon.cs:141-195` |
| Lights and ambient | `RDBLayout.cs:1203-1216`; `DungeonLightHandler.cs:17-70`; `PlayerAmbientLight.cs:31-33, 82-90` |
| Smaller dungeons | `MapsFile.cs:769-797, 1360-1450` |
| Actions and traps | `DFBlock.cs:651-786`; `DaggerfallAction.cs:178-896`; `DaggerfallActionCollision.cs:36-58` |
| Doors and locks | `DaggerfallActionDoor.cs:30-378`; `RDBLayout.cs:1189-1190`; `DaggerfallActionDoorSpecial.cs:19-20` |
| Loot | `LootTables.cs:123-258`; `RDBLayout.cs:1575-1640` |
| Quests | `Place.cs:385-462, 892-990, 1502-1632`; `PlayerEnterExit.cs:895-1017`; `GameObjectHelper.cs:1165-1186` |
| Water | `RDBLayout.cs:552-577`; `PlayerEnterExit.cs:325-413` |
| Persistence | `PlayerEnterExit.cs:1056-1065`; `SaveLoadManager.cs:864-1012, 1476`; `SerializableStateManager.cs:248-251, 404-460` |
| Automap | `Automap.cs:72-73, 168-173, 1125-1199, 1901-1945, 2557-2564` |
| Settings | `defaults.ini.txt`; `SettingsManager.cs:567` |

# 20. The Forge: Daggerfall Online's own blocks

The Kit failed because Daggerfall's blocks do not compose below the block. The Forge does not cut them. It builds
blocks of its own: its own layouts, on its own grid, out of its own geometry, drawn with each dungeon's own textures.
Every system downstream reads a Forge block exactly as it reads one of Daggerfall's, because a Forge block is served
through the same doors: a block family (`registerPortBlockFamily`) for the block, and the model registry
(`registerCustomModel`) for its meshes - each id of its dungeon's window as its block is made, and the door, portcullis,
riddle stone and trap plate once, shared.

## 20.1 What it keeps, and what it departs from

- **Kept:** the 51.2 m block square (`RDB_SIDE`), so the layout, the director, fires, the navmesh and quests all work
  unchanged. Daggerfall's marker vocabulary (archive 199: 10 start, 8 enter, 15 random foe, 16 fixed foe, 19 treasure,
  11 quest spawn, 18 quest item), its action doors (`DOR`), its lights and light flats, its scenery flats (the type's
  set, `forgeScenery.js`, which dressing then reads) and its trap actions (a pressure plate of the Forge's own that
  hurts, drains or poisons). A forged block carries its source block's kind (N, W, S, M), which landmarks read.
  Each dungeon's own texture table (`dungeonTextures.js`): a Forge mesh names the swappable archives 120, 122, 123,
  124 and 168 by role (0 and 1 walls, 2 floor, 3 ceiling, 4 trim, measured on every dungeon model), so a crypt is
  drawn in a crypt's stone and a mine in a mine's.
- **Departs (named):** no geometry, block or model of Daggerfall's stands in a Forge block. Its unit is a 3.2 m cell,
  16 x 16 to a block, half Daggerfall's 6.4 m cell, in storeys of its own height. A Forge dungeon has no border caps:
  a block closes its own outer edges. DFU builds every dungeon from `BLOCKS.BSA` (`RDBLayout.cs`); the Forge is
  Daggerfall Online's own.

## 20.2 The pipeline

What is built, in order (`src/world/forge/`):

1. **Spec** (`forgeDungeon.js` `forgeDungeonSpec`). From the location as sized: its key (the Forge's version, the map
   id, the location id and the interior squares), its type, and for each interior square its source block's kind,
   cast and riddles. Each seed is the FNV-1a hash of a string that names it: a block's is `forge:block:<key>:<i>`,
   and its storeys (1 to 3, the way-in block 1 or 2) are drawn on `forge:storeys:<key>:<i>`.
2. **Edges.** Each shared edge between two blocks gets an opening contract on `forge:edge:<key>:<i>:<j>`: 1 or 2
   doorways, each a cell along the edge (2 to 13) and a storey both blocks have. Both blocks honour it. An outer edge
   is closed.
3. **Rooms** (`forgeGrid.js`). Per storey, rooms are carved by a seeded split of the 16 x 16 square, by the type's
   room count, size, height and shape: rectangles, an L two times in five in halls and temples, a rough ellipse with
   an uneven roof in caves and mines.
4. **Ways.** Rooms, stair landings and edge openings are joined by a spanning tree plus a share of loops, by A* over
   the cell grid, through rock and rooms. Corridors are one cell wide. A stair run joins two storeys, one storey down
   over three cells.
5. **Features** (`forgeMesh.js`, `forgeBlock.js`, `forgeRiddle.js`). Pillars at the inner corners of a room four cells
   or more each way; two jambs and a lintel at every doorway; doors in the type's share of doorways, a fifth on a low
   lock; the riddle vault where the source asked a riddle.
6. **Mesh.** Floors, ceilings and walls from the cell grid, with trim bands, stair treads, risers and wells. UVs run
   in world metres (3.2 m to a tile), so faces meet without seams. A block's static geometry is one model a storey,
   sub-meshes by texture; doors, portcullises and plates stand alone.
7. **Population.** Markers on a room's quiet cells (no side meeting a corridor or a stair): the way in's start, enter
   and exit door, two quest spawn and two quest item markers first, the cast's people in the court, fixed foes through
   the other rooms, random foes and treasure. A torch and its light on each room's wall and every fourth corridor
   cell. The type's scenery flats against the walls, and its traps in passages (`forgeScenery.js`).
8. **Block.** The block becomes an RDB block object (`rdbLayout.js` reads it as it reads Daggerfall's) under a name
   of the family's (`NF` and fourteen base-36 digits, a 64-bit hash, `.RDB`). Its index and its dungeon's model
   window are the session's own, handed out in turn past every other range, so no two dungeons share a mesh id.

Not built yet: corridors two cells wide, ramps in caves, shafts with a ledge, niches in crypts, timber frames in mines,
flooded lower storeys, a balcony over a hall, a pit with a bridge.

## 20.3 Validation

A layout is used only when it passes; a failed seed takes the next sub-seed, at most 16 times, and after that the
block falls back to its simplest form (one small room a storey, the edge contract's corridors).

| Check | How |
|---|---|
| Reachable | In the layout: the cell graph from any edge opening reaches every room piece, landing and opening. |
| Way out | In the layout: a way-in block has a storey-0 room cell with rock behind it for the exit door. |
| Placed | By construction: every marker on a room's floor, never on a cell beside a doorway or a stair; quest places first. |
| Lit | By construction: every room carries a torch and its light; no torch in a passage out or over the exit door. |
| Fair | By construction: no foe marker in the way-in room. |
| Budget | In the tests: a Forge block's triangles under the largest Daggerfall N block's. |

## 20.4 Where it stands

- **Every dungeon** is forged, Daggerfall's own and the game's alike, the main story's and the Abyss's Hollows too
  (decision D12). The world asks one door, `dungeonLocationFor`, so the layout, the quests and the room read one list.
  There is no Features row: every client lays the same dungeon.
- **Never:** a made level and the arena's floor, built in blocks of their own already (`forgeTakes`). A curated block
  stands only on Daggerfall's layout, which `forge: false` still builds.
- **The cast:** the people, fixed foes and castle blocks Daggerfall's blocks held (81 people, 346 fixed foes in 42
  blocks, 5 castle blocks) are measured into `forgePeople.js`. People stand in their block's greatest room; fixed foes
  through its other rooms, a water creature left out; a castle's block takes the court's style and its start marker's
  flag. A capital's castle takes its Bay palace's court as the capitals' law seats it.
- **The riddle vault:** the first set piece. A block whose source asked a riddle lays its smallest sealed room behind
  portcullises that the riddle lifts (`forgeRiddle.js`); the vault holds treasure and no quest place. A room a way runs
  through is never sealed, so the block stays one walk with its vault shut.

## 20.5 Identity, saves and online

- The plan's `kit` field carries the Forge version; the print covers the block names, so a save made on another
  layout moves the player to the entrance, as a size change does. A forged save's stamp is its classic stamp plus
  16 times the Forge's version (`FORGE_STAMP`); a save made in Daggerfall's blocks, the main story's included, or with
  no stamp, stands at the start with the words for a changed dungeon.
- The room key is unchanged: every client of a version forges, and a room's memory is applied only under its own
  print, so a room laid by another layout is never read into this one.
- Everything is computed on the player's machine from code: the repository holds the generator and its hand-written
  style tables, nothing derived from ARENA2.

## 20.6 As built

Phases 1 to 5 stand, and phase 6 has begun: the grid law with rectangles, Ls and cave ellipses; stairs, pillars,
doorway frames and doors; the block with its markers, torches, people, scenery, traps and exit door; the dungeon laid
on its source's squares, served through a block family and the model registry. The world lays every dungeon so, and
the bench does too (`?classic` keeps Daggerfall's blocks). The riddle vault is the first set piece; water, levers and
more set pieces are phase 6's next.

## 20.7 Phases

1. The grid law, the edge contracts, rooms, ways and storeys (pure, tested).
2. The mesh: walls, floors, ceilings, doorways, stairs, pillars, trims; the model family.
3. The block: markers, lights, flats, doors, water; the block family; validation.
4. The dungeon: the location as built, the plan and print, the bench (`?dungeon=forge`), screenshots.
5. Every dungeon on by default (D12): the save stamp, the people, the bench.
6. Variety: more room shapes, set pieces and type features, measured against the census.

