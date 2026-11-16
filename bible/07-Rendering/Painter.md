# Painter

The Painter (`src/world/paint/painter.js`) paints DFO Online's own pictures for the forged world: every wall, roof,
floor, ceiling, door, window, cloth and fitting the Prop Forge, the Building Forge and the Room Kit wear, and each
climate's and season's turn of them. 1,169 pictures in 194 archives, painted in code. No TEXTURE file is read for an
archive the Painter paints.

## The measure

`tools/paintMeasure.mjs` reads a few numbers off each classic picture into `src/world/paint/paintTable.js`: its size and
frames, its share of see-through texels, its four main colours and their weights, how much of its light runs in rows or
in columns and at what period, its grain, and the uses the forged world names it for (wall, roof, floor, ceiling, door,
window, cloth, prop). Climate and season variants are found through `applyClimate` and take their base picture's use.
The ground's own set (`Exterior_Terrain`) is left to World 2.0. `test/world/paint/painter_arena2.test.js` holds the
table to a fresh measure.

## How a picture is painted

- A style comes from the picture's use first, then its archive's climate set, then how its light runs: masonry,
  rubble, shingles, thatch, planks, boards, tiles, flagstones, plaster, cloth, door, window, lattice, painting or swatch.
- Its colours are the measured four on a 28-shade ramp, dithered through a 4 x 4 ordered dither with a texel's own
  grain, the capitals' painting laws (`src/world/capitalModels.js` `CAPITAL_PAINT`) its kit. Periods are the measured
  ones where they divide the picture's side, so every picture tiles.
- The seed is the picture's archive, record and frame: every client paints the same texels.
- A window's glass is its own panes. `paintedGlassMask` hands them to the exterior window light and to a building's
  interior glass (`src/scenes/dataPipeline.js`), bottom-up as the window light reads a mask.

## Where it stands

`installPainter` runs once when the data pipeline is made. It registers every picture on the texture door's vendor tier
as a stand-in, each archive whole, so the pipeline reads no TEXTURE file for it. Each entry yields to the player's own
pick (a loose file or an attached texture mod), and the studio's art (`Studio-Art.md`) covers it.

## Rules

- A picture keeps its classic picture's size and frames, so every model's mapping holds.
- Never a copy: no painted picture shares a tenth of its solid texels' colours with its classic picture, place for
  place (a picture of eight flat colours or fewer aside).

## Code and tests

- `src/world/paint/painter.js` - the styles, the painting and the install; `test/world/paint/painter.test.js`
- `src/world/paint/paintTable.js`, `tools/paintMeasure.mjs` - the measures; `test/world/paint/painter_arena2.test.js`
- `tools/mutants/paint.json` - the mutants
