# Room Kit

The Room Kit (`src/world/kit/roomKit.js`) stands Daggerfall Online's own pieces of the rooms' kit where Daggerfall's stood: the
floors, walls, ceilings, posts, stairs and room cells a town's interiors are put together from, and the big interior
pieces (20020 to 20029). Each keeps its classic model id, so a room's block, its doors, its people and its quests read
it as they read the classic one. It stands 751 pieces: 134,108 interior placements, every one the props and the chest
leave.

## The plan

A room's kit is flat faces, and their places are the room: a wall moved a hand makes a crack between two cells. So
`tools/kitPlans.mjs` measures each piece's plan into `src/world/kit/kitTable.js`: each face square to an axis as a
rectangle on its plane, each sloped face (or one no union of rectangles) as its triangles, with the piece's box, its
pictures and its doors. The plan keeps where the faces stand, never a picture's mapping.
`test/world/kit/kit_arena2.test.js` holds the table to a fresh measure, and each picture's planned area to the classic
piece's own.

## How a piece is built

- Each face is laid on its plan in its picture, the picture anchored at the face's own top left as one faces it (a
  floor's at its corner), at 40 texels a metre; a door's face takes its picture once. As Daggerfall's own models lay
  it, u runs along the face's normal crossed with up (-x on a floor or a ceiling) and v rises up a wall, so each
  picture stands upright and the right way round.
- A wall whose foot meets a floor takes a skirting off it, and one whose head meets a ceiling a cornice: each a strip's
  face and its lip, kept in the box.
- Each door is framed by the props' door code (`src/world/props/propDoors.js`), with no cut and no second picture: the
  door's face is in the plan already. A frame stands only where the box has room behind the door: a flat door panel
  (most of the kit's doors) keeps none, since a frame would stand out of its box.

## Classic reads

`src/world/forgedModels.js` answers the forge's model for any id the Prop Forge, the Building Forge or the Room Kit
stands. The data pipeline's classic-model reader (`classicModelOf` in `src/scenes/dataPipeline.js`) asks it first, and
so does the loading of a custom model's named pieces' pictures. A host that builds from a classic piece (a town's wall
from its towers and gate, a city wall's corner from the 445, a street's fence and crates) builds from Daggerfall Online's
own, and reads no ARCH3D record for it.

`modelMeasure` answers a model's DFMesh.Size and DFMesh.Radius as the world stands it: the forge's model's extent and
reach, else the ARCH3D record's. A forged building may stand short of its classic's box, so the HasHit boxes
(`world.js`, `exterior.js`), a house's price and footprint (`worldModes.js`) and a decor's reach (`decorScan.js`) read
it. A model's icon (`src/ui/modelIcon.js`) draws the forge's model too. A few readers still open the ARCH3D record of
a forged id: the dungeon-entrance law (`lairHost.js`, `travelViewDungeonModels.js`) reads its door submeshes, which
the forge keeps as measured, and the delve bench reads a model's foot.

## Code and tests

- `src/world/kit/roomKit.js` - the builder and the door; `test/world/kit/kit.test.js`
- `src/world/kit/kitTable.js`, `tools/kitPlans.mjs` - the measures; `test/world/kit/kit_arena2.test.js`
- `src/world/forgedModels.js` - the forges' models for the classic reader
- `tools/mutants/kit.json` - the mutants
