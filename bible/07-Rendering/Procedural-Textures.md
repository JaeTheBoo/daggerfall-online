# Procedural Textures

The procedural textures (`src/world/procTex/`) paint Daggerfall Online's own pictures in code: every picture the forged world
wears (the Prop Forge, the Building Forge and the Room Kit name it, or a climate or season swaps one of theirs for it),
1,171 in 194 archives, and the ground's twelve terrain sets. No TEXTURE file, measured table or game file is read to
paint them. Their palette is the textures' own (`procPalette.js`).

## The engine

- `procSurface.js` holds a picture as a grid of sub-texels, two a texel side in the pack (`PACK_SCALE`): each place
  has a material, a tone and a height. `render` averages the sub-texels down and lands each texel on its material's
  palette shades, as a painting reduced to 64 texels does.
- `procRamps.js` names the materials and their palette runs. `shadeSpec` writes a material's shades as a rule - per
  run, the shade most texels take and how far they spread lighter and darker - and the render draws the material in
  those proportions, its darkest-painted places on its darkest shades. Materials sharing one rule rank as one, so a
  mortar takes the dark end of its stone's shades.
- `procMaterials.js` paints materials (blocks, rubble, planks, plaster smears, crag, straw, tiles, marble, ground) and
  `procFeatures.js` features (timber frames, quoins, bands, windows, doors, pillars, reliefs, shelves). `procFinish.js`
  lights a picture from the top left, casts its shadows and renders it.

## The recipes

- `recipes/procGround.js` paints the terrain. Each climate gives its four classes a painter and a shade rule, and a
  `meet` rule per pair of classes: what reaches in at each lead from the edge, its share, where it peaks, how far it
  falls off and how much darker it is. Shores get stones and weed, water edges mud, grass reaches into dirt, and
  islands read the same rules by their distance from the shore.
- `recipes/procWalls.js` paints the town's walls. Each exterior set in each climate is a family of a few words: its
  face, its frame, its corner stones, its bands, its window. Records follow Daggerfall's layout: an edge, a plain wall,
  a weathered wall and the wall with the window. A winter set is its summer one with snow on every ledge.
- `recipes/procRooms.js` paints the rooms: upper face and wainscot, timber grids, trims, window, floor and ceiling,
  set by set; the marble floors; the paintings. `recipes/procThings.js` paints the rest: solid colours, roofs, doors,
  the dungeons' three sets, and the archives that stand alone, by kind and by the use the forges name a record for.

## In the game

`procPack.js` lists the pictures and paints one (`paintPackPicture`): the forges' tables give each record its uses,
`applyClimate` its climate and season turns. `procPackInstall.js` registers them all on the texture door when the data
pipeline is made. They are the game's own art: they draw over every texture mod, Vanilla Enhanced too, and only a
player's own loose pack answers first. The forged world's archives stand in whole, so no TEXTURE file is read for them.
The ground's sets register as the studio's records do; a set the pack covers whole is built from its pictures alone.
Nothing is painted until an archive is asked for, then in up to four workers (`procPackWorker.js`). A painted window
keeps its panes for the window light (`packGlassMask`).

## Rules

- A picture keeps its record's size and frames (`procCatalog.js`), so every model's mapping holds.
- A picture is the same on every client: its seed is its archive, record and frame.
- Recipes are words and rules in code. Nothing is measured from the game's files.

## Code and tests

- `src/world/procTex/` - the engine, the recipes and the pack; `test/world/procTex.test.js`
