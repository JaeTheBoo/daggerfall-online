# Props

The Prop Forge (`src/world/props/propForge.js`) stands DFO Online's own furniture where Daggerfall's stood. Each piece
keeps its classic model id, so a room, a container, a seat and a tooltip read it as they read the classic one. Its
shape is its family's, made in code from the piece's box, the side it stands against and its pictures. No shape of a
classic model is kept. It stands 28.5% of the interiors' 226,268 placements and 4.8% of the towns' 19,135.

## How it works

- `tools/propBoxes.mjs` measures each piece's box (metres, in the classic model's frame) and the two pictures it wears
  most into `src/world/props/propTable.js`. `test/world/props/props_arena2.test.js` holds the two equal.
- Thirteen families cover the 37 pieces of the interior kit's parts (`src/world/interior/fabricInteriorKit.js`
  `PIECES`): bed, canopy bed, wardrobe, cupboard, dresser, cabinet, crate, table, counter, chair, bench, hearth and
  pedestal. A wide wardrobe hangs four doors and a long table stands six legs.
- `registerPropModels` puts each piece on the custom-model door (`src/world/customModels.js`), which
  `src/scenes/dataPipeline.js` asks before ARCH3D. An alias of a piece, such as the town mods' coloured beds, builds on
  the forged piece and swaps its pictures as before.

## Rules

- A piece fits inside its classic box, stands on its floor and reaches its top. A chair's seat stands at the seat law's
  height (`src/world/chairSeat.js` `CHAIR_SEAT_DEFAULT`), so sitting reads it as before.
- A piece wears its classic piece's pictures, or Daggerfall's plain plank where it wore no wood. Pictures stay the
  player's own until the pictures phase of `OWN_DATA.md`.
- Never a copy: no piece shares more than a fifth of its points with its classic model. The two share only the corners
  of the box both fill.

## Code and tests

- `src/world/props/propForge.js` - the families and the door; `test/world/props/props.test.js`
- `src/world/props/propTable.js`, `tools/propBoxes.mjs` - the measures; `test/world/props/props_arena2.test.js`
- `tools/mutants/props.json` - the mutants
