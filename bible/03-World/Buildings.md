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
ridge (highest top), its rectangles, the picture its walls wear most and the picture its top wears.
`test/world/buildings/buildings_arena2.test.js` holds the table to a fresh measure.

A wing that climbs more than a metre from near the ground is a flight of steps, each rectangle one 0.2 m tread. So is
a wing that climbs more than 0.5 m with four in five of its squares topped level, each rectangle at its squares'
lowest top: a stair up a tower, a deck that rises to its bow, a covered stair over a passage. A rectangle of a pitched wing whose squares all stand
within 0.5 m of its eaves is named level: a flat court the wing's slopes do not reach.

`tools/lib/forgeWalls.mjs` reads where the walls wear their pictures: each upright face onto the square behind it,
for its wing's wall picture, and the faces wearing the glass, square to an axis, as panes: rectangles on their wall's
plane. A rectangle whose walls wear another picture than its wing's keeps its own, where that picture covers 4 m² or
more and most of its walls: a gate's leaf standing open against its passage, a tower's corner stones.

A square is a covered way where the first faces over it look down, a walker's height or more up, and the mass over it
is thicker than an eave. It stays open under its ceiling even where the inside test calls it solid: a town gate's
passage is open at both ends. Covered squares whose lows climb no more than 0.45 m a square are one way, standing from
its lowest: a tower's crown over its corbel. A covered strip one square wide is a roof's lip and is left to the roof,
unless it runs beside a wider covered way (a parapet over a gate's mouth, a crown's rim over its corbel). A covered
way's rectangles each keep to a 0.4 m step of its underside, so a crown's corbel steps out from its tower.

The plan reads from the ground only: a way through a tower at its wall walk stands solid. A solid square under a slab
no thicker than an eave (a roof's overhang), or under a deeper roof with a walker's height of air beneath it, stands
to its own top, so a terrace or a ledge under a roof is a terrace. Under a thicker mass (a tower's crown), or a level
mass deeper than a storey (a tower over a passage in it), it stands to the mass's top.

Under a measured roof, an underside more than half a metre under the top over it is a vault's ceiling: the square
stands to its floor and keeps the ceiling. A square beside a vault on the same floor, under a sloped underside (the
vault's haunch), is the vault's too. The vaults are their squares gathered into rectangles of one ceiling, within a
step, each at its lowest: a gatehouse's arches over its wall walk, the space under a house's roof over its ceiling.

The roof plan (`tools/lib/forgeRoofs.mjs`) reads the classic's roofs as convex pieces: each its outline in plan and
the planes of its slopes, its top the lowest of them. Faces that look up join a piece where they meet on a ridge or a
hip; a valley parts them. A piece the lowest of its planes cannot stand is parted into its single slopes. So a gable,
a hip, a swept verge or a hooded end stands as the classic's does. Faces steeper than a parapet's bevel, and pieces
wholly level, are left to the plan.

The sheet plan (`tools/lib/forgeSheets.mjs`) reads a thin upright sheet, a ship's sail, as its rim and the point it
bellies out to. A sheet is faces of one picture joined at their corners, each looking its way or its back, both sides
worn, thin beside its span and standing more than lying. From the ground the plan would read a sail as a wall to its
top, so its faces are left out of the plan.

The plan, the roof plan and the heights are the measure: where a building stands, how high and how its roofs fall,
never a face of it. Everything built on them is Daggerfall Online's own.

## How a building is built

- Each rectangle is a mass from the ground, or from its covered way's step of the underside, to its eaves. Only the
  sides that stand in the open are walled, so a taller wing's wall rises over a lower wing's roof. A side under a
  covered mass beside it that starts above its top (a tower's crown) rises to meet that mass's underside.
- A flat wing's edge that steps a square at a time runs on the diagonal, as the classic's does: each open square in
  such a staircase, between two squares of the wing, is filled half, a wall on its diagonal. An octagonal crown and a
  round tower stand so; a lone notch (an L's inner corner) and one beside a door stay square.
- Each vault is a mass from its ceiling up to the roof over it: its ceiling and each step down to a lower ceiling
  beside it in the picture the classic's underside wore, and walled to the roof in the building's wall where it
  meets open air. So a vault opens over its floor as the classic's arch does.
- Each roof piece is built from the roof plan (`src/world/buildings/buildingRoofs.js`): each slope its plane's share
  of the outline, its picture running down the fall line, a soffit a slab's thickness under it and a fascia round its
  edge. A piece whose lowest edge is under 2 m is a ramp, built with no soffit. Under an edge where a piece peaks over
  another piece's slope (a dormer on a roof), a gable in the building's wall rises from that slope to the piece.
- A mass the roof pieces cover whole, whose wing the roof sits on, takes the roof as its top: its walls rise to the
  roof's soffit, a gable end to its peak. A roof high over a terrace is not the terrace's roof, and a roof higher than
  a wing's ridge is another wing's; a wing climbing more than 8 m (a ship's curved hull) takes a roof up to its ridge
  as its own. A mass a roof covers in part rises to it where it stands and is topped level. A
  piece no wall rises to, up to 1.5 m over the mass under it (a merlon's cap), stands on its own walls, closed up to
  its soffit where its planes peak over an edge.
- A pitched wing no roof piece covers gets a roof per rectangle, hipped or gabled by the building's own seed, with up
  to two chimneys, except a level rectangle and one walled in (masses a metre or more higher round three quarters of
  its edge past its own wing: a tower's floor), each built flat. A flat wing gets a parapet on each side the classic
  rims (an upright face a hand to a storey over its top along half that side's open edge or more); the rest stand
  bare, as the classic's do. A wing a door opens onto at its eaves is a terrace, built flat. A flight of steps stands to its
  own treads, never to a roof beside it.
- Each sheet is its rim drawn a little in and fanned to its belly, its two sides back to back
  (`src/world/buildings/buildingSheets.js`). Its picture is laid large across it, about one every three metres, as
  Daggerfall lays a sail's.
- Each wing's walls wear the picture its classic walls wore most, a rectangle its own where it keeps one, and its
  level top the picture its top wore. Every picture stands the right way round, as Daggerfall's own models lay it:
  u runs along a face's normal crossed with up (back again under a soffit, seen from below) and v rises up a wall and
  toward a roof's ridge. Windows are the classic's panes of glass, laid just off the wall on its plane at
  the wall's own scale (a window a tile), up to the roof on a gable and 0.3 m clear of every door, so the window light
  (`src/render/windowLight.js`) finds them.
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
- Never a copy: past the corners of its box and its doors, its plan's grid and its roofs' outlines at the plan's
  heights, its roof plan's slopes and its panes, no building shares a fifth of its points with its classic model.

## Code and tests

- `src/world/buildings/buildingForge.js` - the builder and the door; `test/world/buildings/buildings.test.js`
- `src/world/buildings/buildingRoofs.js` - the roofs built from the roof plan; `buildingSheets.js` - the sheets
- `src/world/buildings/buildingTable.js`, `tools/buildingPlans.mjs`, `tools/lib/forgeRoofs.mjs`,
  `tools/lib/forgeWalls.mjs`, `tools/lib/forgeSheets.mjs` - the measures;
  `test/world/buildings/buildings_arena2.test.js`
- `tools/mutants/buildings.json` - the mutants
