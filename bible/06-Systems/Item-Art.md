# Item Art

Every item DFO Online adds to Daggerfall's has a picture of its own. Each is rendered in Blender by the item forge,
from a 3D model of our own, and shaded in the manner of Daggerfall's own icons. Nothing is read from the player's data.
The one picture is the item's icon in the pack, on the hotbar and in every list, and its sprite in the world: a piece on
the ground under Physical Items, a piece placed in a home, a quest item, a fishing school on the water.

## How it works

**The table** (`src/systems/itemArt/itemArtTable.js` `ITEM_ART`). One row a template: the model that builds it and the
words that make it its own, such as its materials, its shape and the mark struck on an ingot. The template index is
the model's seed, so two rows never build the same mesh.

**The address.** A picture stands at archive `ITEM_ART_ARCHIVE` (38371) plus the index's 512s, and the rest of the
index is its record (`itemArtAddress`). The block 38371-38390 is registered in
`src/world/eliteGates/pseudoArchives.js`. A record stays in 0..511, as a placed piece's flat needs.

**The row.** `registerCustomTemplates` (`src/systems/item/itemTemplates.js` `withOwnArt`) points a template that has a
row at its address. It drops the dye that once told borrowed pictures apart: a material's `iconDye` and the Repair
Kit's `kitDye`. An item's own picture still wins over its template's: a spoiled food draws Climates & Calories' spoiled
picture, and a Mounted Trophy draws its beast.

**The forge** (`tools/sprite-forge/itempics.py`, `07-Rendering/Sprite-Forge.md`). It reads each row and its size from
`tools/sprite-forge/specs/items.json`, which `node tools/sprite-forge/itemSpecs.mjs` writes from the table. It builds
the row's model and renders it twice from one eye, above and before the item. The first pass is lit, with every
surface white. The second is flat, and gives each texel its material and its distance from the eye. It writes
`public/art/studio/forge/items/<index>.png`, at most 40 texels a side.

**Daggerfall's shading.** Each texel takes its material's ramp at its light (`tools/sprite-forge/specs/item-ramps.json`),
smooth between the ramp's steps. The light falls from the top left. A crease or a contact is darkened by how little of
the world it sees. Where one part lies before another, the texel behind it is darkened, so the parts read apart at a
sprite's size. The picture's edge away from the light is its ramp's darkest, sunk further (`SHADOW_EDGE`). Its light is
spread about its middle (`CONTRAST`). It has no outline. A cut stone's facets each take one tone (`steps`), and a perfect
stone carries a sparkle laid texel by texel.

**Daggerfall's colours.** The door snaps each picture to the player's own palette as it decodes (`world/dfLook.js`; the
entry's `look`), with no grain, as every forge render is. Each hue falls onto the ramp Daggerfall paints it with. The
palette is the player's, so nothing of Daggerfall's ships. With none laid on, as in a test, the picture shows as
rendered.

**The door** (`itemArtInstall.js`). Every row is a stand-in on the texture door (`src/systems/textureReplacement.js`
`addVendorTextures`) that fetches its render the first time it is asked for. The save module imports it, so every scene
has it. The studio's listing knows the item folder (`src/systems/studioArt/studioArt.js` `forgeItemFile`), so the
renders ship with the site and the folder test checks them.

## Rules

- Every new item that would draw a Daggerfall record has a row. A new template on a borrowed record fails
  `test/systems/itemArt/itemart.test.js`. The Mounted Trophy is the one exception: its beast is its picture.
- A picture is rendered from a model made of numbers. Nothing is read from ARENA2, since a render of game data is game
  data (`01-Overview/Port-Doctrine.md`).
- No two pictures are alike, and every row has its render, at its row's size.
- A picture is shaded as Daggerfall's icons are: lit on the top left, its shadowed edge darker than its lit edge, no
  outline, in many tones, on the player's palette as shown.
- An item that already has art of its own keeps it: the Thunderlock, the Pistolet, the crossbow and its bolts, the
  instruments, Deep Waters' fish, Foraging's tools, the Lockpick, the Weir Key, Starfall Glass and the festival's cakes.
- The Repair Kit's metal is in its name, not in a dye.

## Code and tests

- `src/systems/itemArt/itemArtTable.js` - the rows, the archive, the address and the render's path
- `src/systems/itemArt/itemArtInstall.js` - the renders on the texture door
- `src/systems/item/itemTemplates.js` `registerCustomTemplates` - a row pointed at its picture
- `tools/sprite-forge/itempics.py` - the forge's run; `tools/sprite-forge/items/` - the stage and the grade
  (`kit.py`), the meshes (`shapes.py`) and the models, one module a kind of item
- `tools/sprite-forge/itemSpecs.mjs` - the rows and sizes the forge reads
- `test/systems/itemArt/itemart.test.js` - every new item covered, each render its row's and its own, the shading, the
  addresses, the row, the door and its snap, a placed piece's flat, the studio's listing
- `tools/mutants/itemart.json` - the door's and the listing's mutants
