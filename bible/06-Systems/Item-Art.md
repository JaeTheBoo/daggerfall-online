# Item Art

Every item DFO Online adds to Daggerfall's has a picture of its own. Each is painted in code in the manner of
Daggerfall's own icons, so nothing ships and nothing is read from the player's data. The one picture is the item's icon
in the pack, on the hotbar and in every list, and its sprite in the world: a piece on the ground under Physical Items, a
piece placed in a home, a quest item, a fishing school on the water.

## How it works

**The table** (`src/systems/itemArt/itemArtTable.js` `ITEM_ART`). One row a template: the painter that draws it and the
words that make it its own, such as its materials, its shape and the mark struck on an ingot. The template index is
the painter's seed, so two rows never paint the same picture.

**The address.** A picture stands at archive `ITEM_ART_ARCHIVE` (38371) plus the index's 512s, and the rest of the
index is its record (`itemArtAddress`). The block 38371-38390 is registered in
`src/world/eliteGates/pseudoArchives.js`. A record stays in 0..511, as a placed piece's flat needs.

**The row.** `registerCustomTemplates` (`src/systems/item/itemTemplates.js` `withOwnArt`) points a template that has a
row at its address. It drops the dye that once told borrowed pictures apart: a material's `iconDye` and the Repair
Kit's `kitDye`. An item's own picture still wins over its template's: a spoiled food draws Climates & Calories' spoiled
picture, and a Mounted Trophy draws its beast.

**The painters** (`itemArtMaterials.js`, `itemArtGems.js`, `itemArtGoods.js`) build a picture in layers on the paint
engine (`itemArtKit.js`). A layer is a shape, a ramp (`itemArtRamps.js`) and a shade lit from the top-left, with a lit
and a shaded rim and a dark seam where it lies over another layer. A gem's grade is its size and finish: Chipped a
shard, Flawed a rough cut with a crack, Flawless a clean cut, Perfect larger with a sparkle.

**Daggerfall's shading.** The picture is shaded as Daggerfall's own icons are. Its shade runs smoothly along each ramp
(`along`), with no pattern of its own. It has no outline: its edge away from the light is its ramp's darkest, sunk
further (`SHADOW_EDGE`), and a highlight laid with `dot` stays lit on the edge. Its light is spread about its middle
(`CONTRAST`), so it falls to deep shadow and rises to bright lights. A painter may still ring a glowing stone in its
own darkest (`outline`).

**Daggerfall's colours.** The door grains each picture and snaps it to the player's own palette as it decodes
(`world/dfLook.js`; the entry's `look` and `grain`). Each hue falls onto the ramp Daggerfall paints it with, and the
smooth shade onto that ramp's own steps. The palette is the player's, so nothing of Daggerfall's ships. With none laid
on, as in a test, the picture shows as painted.

**The door** (`itemArtInstall.js`). Every row is a stand-in on the texture door (`src/systems/textureReplacement.js`
`addVendorTextures`), painted the first time it is asked for, then grained and snapped. The save module imports it,
so every scene has it.

## Rules

- Every new item that would draw a Daggerfall record has a row. A new template on a borrowed record fails
  `test/systems/itemArt/itemart.test.js`. The Mounted Trophy is the one exception: its beast is its picture.
- A picture is painted from numbers. Nothing is read from ARENA2, since a render of game data is game data
  (`01-Overview/Port-Doctrine.md`).
- No two pictures are alike, and a picture is the same every time it is painted.
- A picture is shaded and coloured as Daggerfall's icons are: smooth along its ramps, dark on its edge away from the
  light, no outline, on the player's palette as shown.
- An item that already has art of its own keeps it: the Thunderlock, the Pistolet, the crossbow and its bolts, the
  instruments, Deep Waters' fish, Foraging's tools, the Lockpick, the Weir Key, Starfall Glass and the festival's cakes.
- The Repair Kit's metal is in its name, not in a dye.

## Code and tests

- `src/systems/itemArt/itemArtTable.js` - the rows, the archive and the address
- `src/systems/itemArt/itemArtKit.js` - the paint engine: shapes, shades, layers, the finished picture
- `src/systems/itemArt/itemArtRamps.js` - the materials' colours
- `src/systems/itemArt/itemArtMaterials.js`, `itemArtGems.js`, `itemArtGoods.js` - the painters
- `src/systems/itemArt/itemArtPaint.js` - a row painted
- `src/systems/itemArt/itemArtInstall.js` - the pictures on the texture door
- `src/systems/item/itemTemplates.js` `registerCustomTemplates` - a row pointed at its picture
- `test/systems/itemArt/itemart.test.js` - every new item covered, each picture its own, the addresses, the row, the
  door and its snap, a placed piece's flat, the engine's shading
