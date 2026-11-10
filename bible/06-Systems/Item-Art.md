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
engine (`itemArtKit.js`). A layer is a shape, a ramp and a shade lit from the top-left, with a lit and a shaded rim and
a dark seam where it lies over another layer. The picture gets a dark outline, is cut to what it holds, and every
texel is a step of its ramps (`itemArtRamps.js`). A gem's grade is its size and finish: Chipped a shard, Flawed a rough
cut with a crack, Flawless a clean cut, Perfect larger with a sparkle.

**The door** (`itemArtInstall.js`). Every row is a stand-in on the texture door (`src/systems/textureReplacement.js`
`addVendorTextures`), painted the first time it is asked for. The save module imports it, so every scene has it.

## Rules

- Every new item that would draw a Daggerfall record has a row. A new template on a borrowed record fails
  `test/systems/itemArt/itemart.test.js`. The Mounted Trophy is the one exception: its beast is its picture.
- A picture is painted from numbers. Nothing is read from ARENA2, since a render of game data is game data
  (`01-Overview/Port-Doctrine.md`).
- No two pictures are alike, and a picture is the same every time it is painted.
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
  door, a placed piece's flat
