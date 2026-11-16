# Buildings

The Building Forge (`src/world/buildings/buildingForge.js`) stands Daggerfall Online's own town buildings where Daggerfall's
stood: houses, shops, guild halls, temples, palaces, castles and the garden walls. Each keeps its classic model id, so
a block, a door, a sign and a quest read it as they read the classic one. It stands all 387 models under 1000 that a
town block places: 9,003 placements.

## The plan

`tools/buildingPlans.mjs` measures each building into `src/world/buildings/buildingTable.js`: its box, its doors and
their picture, the pictures its walls, roofs and glass wear most, and its plan. The plan reads the classic building on
a 0.4 m grid: where it stands solid from the ground, where it covers an open way (an arch, a passage), and where a low
platform or a flight of steps stands. Squares whose tops run on smoothly form a wing, with its eaves (lowest top), its
ridge (highest top) and its rectangles. `test/world/buildings/buildings_arena2.test.js` holds the table to a fresh
measure.

A square is a covered way where the first faces over it look down, a walker's height or more up, and the mass over it
is thicker than an eave. It stays open under its ceiling even where the inside test calls it solid: a town gate's
passage is open at both ends. A covered strip one square wide is a roof's lip and is left to the roof, unless it runs
beside a wider covered way (a parapet over a gate's mouth). The plan reads from the ground only: a way through a tower
at its wall walk stands solid.

The plan and the heights are the measure: where a building stands and how high, never a face of it. Everything built
on the plan is Daggerfall Online's own.

## How a building is built

- Each rectangle is a mass from the ground, or from a covered way's low, to its eaves. Only the sides that stand in the
  open are walled, so a taller wing's wall rises over a lower wing's roof. A side under a covered mass beside it that
  starts above its top (a tower's crown) rises to meet that mass's underside.
- A pitched wing gets a roof per rectangle, hipped or gabled by the building's own seed, its eaves out over open ground
  with a soffit under them, and up to two chimneys. A flat wing gets a parapet. A wing a door opens onto at its eaves is
  a terrace, built flat.
- Walls wear the building's plain wall picture. Windows are its glass picture, laid once per window, a storey apart
  along each exposed wall and clear of every door, so the window light (`src/render/windowLight.js`) finds them.
- Doors use the props' door code (`src/world/props/propDoors.js`): kept as measured with the classic's indices, the
  faces before them cut clear, pictured in the classic door's own picture and framed. A face 2 m or more out that
  looks back at a door (the far side of a passage) and a floor near the sill are kept.
- `withoutDoors` builds a model again with no door, its faces whole: a town wall's length or gate on a city's own
  outline stands that way (`wallDoorless` in `src/world/townWalls.js`).

## Rules

- A building stands inside its classic box and on its floor, solid to its eaves over each wing, open under its covered
  ways and on its open ground.
- Every way through a building at its floor that the classic leaves open stays open, the town gate (446) among them.
- Nothing stands within 2 m before a door; each door is pictured over its middle, in a door's picture.
- A building wears the pictures its classic building wore, by archive and record. The procedural textures
  (`src/world/procTex/`, `07-Rendering/Procedural-Textures.md`) paint each of them in code, in the use the table
  names it for (wall, roof, window, door).
- Never a copy: past the corners of its box, its doors and its plan, no building shares a fifth of its points with its
  classic model.

## Code and tests

- `src/world/buildings/buildingForge.js` - the builder and the door; `test/world/buildings/buildings.test.js`
- `src/world/buildings/buildingTable.js`, `tools/buildingPlans.mjs` - the measures;
  `test/world/buildings/buildings_arena2.test.js`
- `tools/mutants/buildings.json` - the mutants
