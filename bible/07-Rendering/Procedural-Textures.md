# Procedural Textures

The procedural textures (`src/world/procTex/`) paint Daggerfall Online's own pictures in code: every picture the
forged world wears (the Prop Forge, the Building Forge, the Room Kit and the Forge's dungeons name it, a climate or
season swaps one of theirs for it, or a dungeon's texture table draws it in their place), 1,252 in 207 archives, and
the ground's twelve terrain sets. No TEXTURE file, measured table or game file is read to paint them. Their palette is
the textures' own (`procPalette.js`).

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
  face and the shade rule it is drawn in, its frame, its corner stones, its bands, its window (its glass lit where
  Daggerfall's is). Records follow Daggerfall's layout: an edge, a plain wall, a weathered wall and the wall with the
  window; a record that differs (a castle's slabs or flagstones, a fence) names its own words. A family's face takes
  its rule's shades, its joints the darkest of them.
- A winter wall is its summer one with the snow its family names (`SNOWS`): a dusting of flakes, icicles under the
  ledges, heavy snow along the joints with a drift at the foot, drifts banked in a timber frame's panels against its
  posts, a cap on every stone, or the face buried but its joints. Its leaves turn to its `fall` colour, thinning
  where its family says, or fall away. A roof slab winter buries is snow all over, and a roof is one flat sheet of snow (`blanket` in `procPack.js`).
- `recipes/procRooms.js` paints the rooms: upper face and wainscot, timber grids, trims, window, floor and ceiling,
  set by set, each face in its own shade rule (a floor of two - a checker, light insets - names two); the marble
  floors, each slab a granite, a streaked stone, or a veined or swirled marble in its rule; the paintings.
- A painting shows its record's subject as Daggerfall does - a portrait, a profile, a figure, fruit, blooms, a field,
  a misty shore, trees at dusk - in its own shade rule, the rule's shades laid by where the subject's light falls,
  broken into a painter's dabs, in the record's moulded frame (brown, near black, red-brown, slate or dark gilt).
- `recipes/procThings.js` paints the rest, record by record: solid colours, roofs, doors, the dungeons' four sets and
  the sewers' in each climate, the dungeons' way out (a stone arch, the dark way through, slime and a skull), and the
  archives that stand alone. Each record names a kind, its parts' shade rules (the words the ground's classes use, so
  each part is drawn in its original's proportions) and the kind's options: a door's rails, braces, straps and grille; a
  dungeon floor's lay, frame, lip, moss and slime; a shelf's rows, each its goods in order or by chance; a hearth's arch
  under its mantel, its firebox glowing round its fire. A record whose original is another record's, texel for texel, is
  that record's picture.
- `recipes/procThingParts.js` holds the parts the kinds paint with, and `recipes/procEmblems.js` the small pictures
  drawn from shapes: goods on shelves, a notice, a shop sign's ware, a banner's beast, an organ's keys and pipes. A roof
  stands wholly above its eaves, so its winter turn is white all over.

## In the game

`procPack.js` lists the pictures and paints one (`paintPackPicture`): the forges' tables give each record its uses,
`applyClimate` its climate and season turns. `procPackInstall.js` registers them all on the texture door when the data
pipeline is made. They are the game's own art: they draw over every texture mod, Vanilla Enhanced too, and only a
player's own loose pack answers first. Every archive the pack paints stands in whole, the ground's sets too, so no
TEXTURE file is read for any of them. A ground set the pack covers whole is built from its pictures alone.

The Forge's dungeons give theirs from `forge/forgePictures.js`: every set a dungeon style wears, each record by the
role its faces take, and the way out's door. A dungeon draws those sets through its texture table, which may hold any
archive of its pool (`dungeon/dungeonTexturePool.js`) in their place, so the pack paints every set of the pool too.
The pack reads those two small modules, so its paint workers never load the Forge or the settings.

Nothing is painted until an archive is asked for, then in up to four workers (`procPackWorker.js`). If a worker fails,
every waiting picture is painted on the page instead. A painted picture is kept on the device as palette indices
(`procPackCache.js`), so a later visit draws it without painting it again. A painted window keeps its panes for the
window light (`packGlassMask`); no other picture keeps glass.

## Rules

- A picture keeps its record's size and frames (`procCatalog.js`), so every model's mapping holds.
- A picture is the same on every client: its seed is its archive and record. An animated record's frames share it,
  so only the part that moves, a hearth's fire, changes from frame to frame.
- A winter wall is its summer picture, its leaves turned as its family says, with the snow's texels laid over it,
  so the two differ only where the snow and the leaves lie.
- The cache keeps pictures under `PACK_VERSION`. Any change to what a picture looks like bumps it, or devices keep
  the old pictures; `test/world/procTexVersion.test.js` holds the version to the code and the forges' uses.
- Recipes are words and rules in code. Nothing is measured from the game's files.

## Code and tests

- `src/world/procTex/` - the engine, the recipes, the pack and its cache; `test/world/procTex.test.js`,
  `test/world/procTexVersion.test.js`
