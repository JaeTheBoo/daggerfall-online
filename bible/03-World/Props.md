# Props

The Prop Forge (`src/world/props/propForge.js`) stands Daggerfall Online's own props where Daggerfall's stood: the furniture
of rooms and shops, and the yards' graves, signs, fences, ruins, rocks, tents and cave mouths. Each piece keeps its
classic model id, so a room, a container, a seat, a door and a tooltip read it as they read the classic one. Each reads
as the Daggerfall piece it stands for: the same thing, its silhouette and proportions, its features and its pictures on
the same parts. Its geometry is its own, built in code from measures. It stands 434 pieces: 40.6% of the interiors'
226,268 placements and 53.0% of the towns' 19,135.

## How it works

- `tools/propBoxes.mjs` measures each piece into `src/world/props/propTable.js`: its box (metres, in the classic
  model's frame), the pictures it wears most, its doors and each door's picture, a board's top cover (a bar's L-shaped
  top), a tall rock's relief and a chair's seat. `test/world/props/props_arena2.test.js` holds the table to a fresh measure.
- A monument (a headstone, an obelisk, a tomb, a statue, a column, a sign on its pole) has an outline: the span of its
  section level by level up from its floor, each level where the section turns or steps, and each corner's cut. Each
  run between two levels names the pictures its front, its sides and its top wear.
- A piece built of parts (a table and its legs, a chair, a sign frame, a gate, a cart, a ruin, a temple) has each part's
  outline. A part runs up the slabs between the heights the classic's corners stand at, as long as its section stays
  one piece. A thin wall that turns a corner or bends is a part for each way its faces look. A hollow part (a trough,
  a fountain's basin, a cart's bed) keeps its inside's span too.
- A ruin's wall that bends gently as it runs (a curved wall, a broken round tower) has a bend instead of parts
  (`tools/lib/forgeBends.mjs`): its stations, each the point on either side where its faces' feet meet and how high
  the wall stands there. `propBends.js` rounds its corners twice in plan and keeps the broken top's peaks. Each side
  stands from the floor to its top, the top lies across it and a cap closes each open end, each in the picture the
  classic wore there.
- The great tree has radii instead of parts (`tools/lib/forgeRadial.mjs`): from a middle three quarters up its trunk,
  its reach along each of 24 bearings, at the fewest levels (up to six) that keep the rest within 0.1 m on their
  mean. `propRadial.js` joins each ring of points to the next and closes the top, so its roots slope out from the
  trunk as wide wedges.
- A boat has radii too, its bearings drawn out along its length so they fall evenly round its hull. Its hull narrows
  to its bow and down to its keel. It wears the picture its outline meets round its sides, and its deck's cover on
  top.
- `propParts.js` `loft` stacks a solid along an outline. Each level is a square or an octagon, its corners drawn or cut a
  little off the measure, so no corner of it is a corner of the classic's. A run's broad faces wear their picture once
  over the face where its narrow faces wear another: a sign's board, an inscription, a cupboard's front.
- A rock is a rough blob drawn out at each height to its outline's section, along each point's bearing from its
  middle. A rock taller than a walker (1.2 m) also has a relief: the classic's top on a grid of nodes about a metre
  apart. Every point keeps under the relief, and its highest point is lifted to the box's top. So the ways past a rock
  that the classic left open stay open.
- `src/world/props/propRoles.js` names each piece's family. The interior kit's parts
  (`src/world/interior/fabricInteriorKit.js` `PIECES`) say it where they can; the rest are named by hand.
- The families live in four files by place: `propFamiliesHome.js`, `propFamiliesIndoor.js`, `propFamiliesOutdoor.js` and
  `propFamiliesGrave.js`. A measured family lofts its outline or its parts; the rest (shelves, crates, wardrobes,
  cabinets, mounds) build from the box with the solids of `propParts.js`.
- A wardrobe, a cabinet, a dresser and a crate are built in their box, each face in the look the classic's face wears
  (the table's `wears`). Their front picture is laid across their doors as many times as the classic lays it. A
  shelf's case holds the classic's picture of its goods, laid once a little behind its front. A painting, a banner and
  an upright board wear their picture once over each face.
- Some families add what a measure cannot hold. A hearth opens a firebox under its mantel, its fire picture on the back
  wall over two logs. A fountain's parts are five-sided rings, its water standing below the basin's rim.
- `registerPropModels` puts each piece on the custom-model door (`src/world/customModels.js`), which
  `src/scenes/dataPipeline.js` asks before ARCH3D. An alias of a piece, such as the town mods' coloured beds, builds on
  the forged piece and swaps its pictures as before.

## Doors

A piece with a way in (a hut, a temple, a tent, a cave mouth, a boat's deckhouse, the great tree) keeps its doors as
measured, so the world's door lookups find them where they were. It is built of its measured parts in the classic's
frame, so its door stands in its wall as the classic's did. A family built from the box instead is turned to face its
first door and builds its front on the door's plane. `src/world/props/propDoors.js` then cuts the piece's faces
clear of each door's passage, lays the door's picture once over the door, upright, and frames it with jambs, a lintel
and a sill that run back into the piece and forward through any cut. A part of the frame that would leave the box is
left out.

A door's picture is the classic door's own: the picture of its door submesh (a door archive, such as 74 or 56), never
a wall's that shares the door's corners. Each door keeps the classic's index. Daggerfall Unity counts each door
submesh's doors from 0, and saves and anchors match a door on that index, so the table names a door's index where it
is not the door's place in the list.

## Rules

- A piece fits inside its classic box, stands on its floor and touches each of the box's faces. A piece with a door
  may stand short of all but its floor. A round piece's ring is stretched to touch its box.
- A chair's seat stands at the seat law's height (`src/world/chairSeat.js` `CHAIR_SEAT_DEFAULT`): its parts are drawn
  up or down with the seat, so sitting reads it as before.
- Nothing of a piece stands before its door: a ray from the door's face meets none of it.
- A piece wears the pictures its classic piece wore, by archive and record, or Daggerfall's plain plank where it wore
  no wood. Each picture is laid at 40 texels a metre by its face's plane, or once over its face, the right way round
  as Daggerfall's own models lay it: u runs along the face's normal crossed with up (-x on a level face), left to
  right as one faces it in the game, and v rises up the face, since the GL takes every picture bottom-up. A family
  turned to its door through a mirror runs a picture laid once back again. The procedural textures
  (`src/world/procTex/`, `07-Rendering/Procedural-Textures.md`) paint each of them in code, in the use the table names
  it for (a prop, a door, a cloth).
- A piece stands in under 400 triangles: a piece of many parts has them measured coarser and squarer.
- Never a copy: past the corners of its box and of its doors, which are the measure, no piece shares a fifth of its
  points with its classic model.

## Code and tests

- `src/world/props/propForge.js` - the assembly and the door; `test/world/props/props.test.js`
- `test/world/props/pictureway.test.js` - every forged piece's pictures the right way round;
  `test/world/props/pictureway_arena2.test.js` - a sign's, a door's and a window's the way the classic's run
- `src/world/props/propParts.js`, `propBends.js`, `propRadial.js`, `propDoors.js` and the four family files - the
  solids, the lofts, the bends, the radii, the doors and the families
- `src/world/props/propTable.js`, `tools/propBoxes.mjs` - the measures; `test/world/props/props_arena2.test.js`
- `tools/mutants/props.json` - the mutants
