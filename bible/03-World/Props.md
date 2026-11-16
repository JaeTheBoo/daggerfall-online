# Props

The Prop Forge (`src/world/props/propForge.js`) stands Daggerfall Online's own props where Daggerfall's stood: the furniture
of rooms and shops, and the yards' graves, signs, fences, ruins, rocks, tents and cave mouths. Each piece keeps its
classic model id, so a room, a container, a seat, a door and a tooltip read it as they read the classic one. Its shape
is its family's, made in code from the piece's box, the side it faces, its pictures and its doors. No shape of a
classic model is kept. It stands 434 pieces in 65 families: 40.6% of the interiors' 226,268 placements and 53.0% of
the towns' 19,135.

## How it works

- `tools/propBoxes.mjs` measures each piece into `src/world/props/propTable.js`: its box (metres, in the classic
  model's frame), the three pictures it wears most, its doors and each door's picture, a board's top cover (a bar's
  L-shaped top) and a tall rock's relief. `test/world/props/props_arena2.test.js` holds the table to a fresh measure.
- A rock taller than a walker (1.2 m) has a relief: the classic's top on a grid of nodes about a metre apart, and its
  peak. The forged rock's middle stands under the peak, every point keeps under the relief, and its highest point is
  lifted to the box's top. So the ways past a rock that the classic left open stay open.
- `src/world/props/propRoles.js` names each piece's family. The interior kit's parts
  (`src/world/interior/fabricInteriorKit.js` `PIECES`) say it where they can; the rest are named by hand.
- The families live in four files by place: `propFamiliesHome.js` (beds, wardrobes, tables, chairs), `propFamiliesIndoor.js`
  (shelves, racks, boards, carts, boats, huts, tents), `propFamiliesOutdoor.js` (fences, signs, arches, rocks, ruins,
  fountains, mounds) and `propFamiliesGrave.js` (headstones, tombs, obelisks, temples). Each builds from the solids of
  `propParts.js`: boxes, prisms, gables, wedges, rocks and blocks set square to a door.
- `registerPropModels` puts each piece on the custom-model door (`src/world/customModels.js`), which
  `src/scenes/dataPipeline.js` asks before ARCH3D. An alias of a piece, such as the town mods' coloured beds, builds on
  the forged piece and swaps its pictures as before.

## Doors

A piece with a way in (a hut, a temple, a tent, a cave mouth, a boat's deckhouse, the great tree) keeps its doors as
measured, so the world's door lookups find them where they were. The family is turned to face its first door, and
builds its front on the door's plane: a hut's wall, a temple's cella over a podium and stair, a tent's lean-to, a rock
behind a sunken door with boulders flanking the way down. `src/world/props/propDoors.js` then cuts the piece's faces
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
- A chair's seat stands at the seat law's height (`src/world/chairSeat.js` `CHAIR_SEAT_DEFAULT`), so sitting reads it
  as before.
- Nothing of a piece stands before its door: a ray from the door's face meets none of it.
- A piece wears the pictures its classic piece wore, by archive and record, or Daggerfall's plain plank where it wore
  no wood. The procedural textures (`src/world/procTex/`, `07-Rendering/Procedural-Textures.md`) paint each of them
  in code, in the use the table names it for (a prop, a door, a cloth).
- Never a copy: past the corners of its box and of its doors, which are the measure, no piece shares a fifth of its
  points with its classic model.

## Code and tests

- `src/world/props/propForge.js` - the assembly and the door; `test/world/props/props.test.js`
- `src/world/props/propParts.js`, `propDoors.js` and the four family files - the solids, the doors and the families
- `src/world/props/propTable.js`, `tools/propBoxes.mjs` - the measures; `test/world/props/props_arena2.test.js`
- `tools/mutants/props.json` - the mutants
