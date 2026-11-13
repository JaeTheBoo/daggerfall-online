// @ts-check
// Every new item's own picture: the template index, the model the item forge builds it from and the words that make it
// its own. A new item (a custom template, systems/item/itemTemplates.js registerCustomTemplates) that would draw a
// borrowed Daggerfall record draws its row here instead: the forge's render of its model (tools/sprite-forge/itempics.py,
// under ITEM_ART_FOLDER), worn by itemArtInstall.js. Nothing is read from the player's data.
//
// Data only, no imports: the account worker reads templates through itemTemplates.js, which reads this table.

/** The first of the pictures' pseudo-archives (world/eliteGates/pseudoArchives.js). */
export const ITEM_ART_ARCHIVE = 38371;
/** How many archives the block holds: a template index up to 20 x 512 has a place. */
export const ITEM_ART_SPAN = 20;
/** Where template `index`'s picture stands: one archive a 512 indices, the rest its record, so a record stays in
 *  TEXTURE's 0..511 as a placed piece's flat needs (net/decorLaw.js DECOR_RECORD_MAX). */
export const itemArtAddress = (index) => ({ archive: ITEM_ART_ARCHIVE + (index >> 9), record: index & 511 });
/** Where the forge's renders stand under the studio (public/art/studio/). */
export const ITEM_ART_FOLDER = 'forge/items';
/** Template `index`'s render, its path under the studio. */
export const itemArtPicture = (index) => `${ITEM_ART_FOLDER}/${index}.png`;

/** @type {ReadonlyArray<[string, Record<string, string>]>} */
const GEM_STONES = Object.freeze([
  ['clearGem', { stone: 'ruby', cut: 'cushion' }],
  ['clearGem', { stone: 'emerald', cut: 'step' }],
  ['clearGem', { stone: 'sapphire', cut: 'oval' }],
  ['clearGem', { stone: 'diamond', cut: 'round' }],
  ['opaqueGem', { stone: 'jade' }],
  ['opaqueGem', { stone: 'turquoise', pattern: 'matrix' }],
  ['opaqueGem', { stone: 'malachite', pattern: 'bands' }],
  ['opaqueGem', { stone: 'amber', pattern: 'glow' }],
]);
const GEM_GRADES = Object.freeze(['chipped', 'flawed', 'flawless', 'perfect']);
/** The gems, 1900-1931: each grade's eight stones in turn (systems/gems.js GEM_GRADE_ROWS). */
const GEMS = Object.fromEntries(
  GEM_GRADES.flatMap((grade, gradeIndex) =>
    GEM_STONES.map(([model, words], stoneIndex) => [1900 + gradeIndex * 8 + stoneIndex, [model, { ...words, grade }]]),
  ),
);

/** Template index -> [model, its words]. A model's seed is the index unless its words name one. */
export const ITEM_ART = Object.freeze({
  // the road's supplies and food
  530: ['campPack', {}],
  531: ['rations', {}],
  532: ['apple', { skin: 'appleRed' }],
  533: ['orange', {}],
  534: ['bread', {}],
  535: ['fish', { skin: 'fishSilver', belly: 'silkWhite' }],
  536: ['fish', { skin: 'fishCooked', cooked: true }],
  537: ['haunch', {}],
  540: ['skillet', {}],
  541: ['campfire', {}],
  // the gate's spoils, the wallet, the cards
  570: ['deadlandsEmber', {}],
  571: ['crystal', { ramp: 'welkynd' }],
  572: ['portalStone', {}],
  573: ['crystal', { ramp: 'welkynd', count: 3, base: 'marble' }],
  574: ['radiantStone', {}],
  577: ['book', { cover: 'bookPurple', sigil: 'swirl' }],
  580: ['purse', { ramp: 'darkLeather' }],
  581: ['card', {}],
  582: ['book', { cover: 'bookRed', clasp: true, cards: true }],
  583: ['cardPack', {}],
  563: ['wraps', {}],
  // the professions' tools and bag
  600: ['satchel', { ramp: 'leather' }],
  603: ['knife', {}],
  604: ['rod', {}],
  692: ['repairKit', {}],
  // ores and stone
  610: ['ore', { rock: 'rock', vein: 'moonstone', crystals: 3 }],
  611: ['scrap', { metal: 'dwarven' }],
  612: ['ore', { rock: 'darkRock', vein: 'mithril', glints: 6 }],
  613: ['ore', { rock: 'rock', vein: 'adamantium', crystals: 2, fleck: 0.55 }],
  614: ['ore', { rock: 'ebony', vein: 'ebony', glassy: true, fleck: 0.72 }],
  615: ['ore', { rock: 'redRock', vein: 'orichalcum', fleck: 0.56 }],
  673: ['stoneLump', { rock: 'granite' }],
  674: ['cutStone', { rock: 'granite' }],
  675: ['mortar', {}],
  // ingots, each struck with its own mark
  620: ['ingot', { metal: 'iron', mark: { kind: 'rust' } }],
  621: ['ingot', { metal: 'steel', mark: { kind: 'stamp' } }],
  622: ['ingot', { metal: 'silver', mark: { kind: 'ring' } }],
  623: ['ingot', { metal: 'moonstone', mark: { kind: 'moon' } }],
  624: ['ingot', { metal: 'dwarven', mark: { kind: 'groove' } }],
  625: ['ingot', { metal: 'mithril', mark: { kind: 'star' } }],
  626: ['ingot', { metal: 'adamantium', mark: { kind: 'chevron' } }],
  627: ['ingot', { metal: 'ebony', mark: { kind: 'dots' } }],
  628: ['ingot', { metal: 'orichalcum', mark: { kind: 'cross' } }],
  629: ['ingot', { metal: 'daedric', mark: { kind: 'rune', ramp: 'ember', t: 0.8 } }],
  630: ['ingot', { metal: 'warforged', mark: { kind: 'hammer', ramp: 'steel', t: 0.9 } }],
  // logs, boards, and what else a tree gives
  635: ['log', { bark: 'barkPine', wood: 'pine', pattern: 'plates', hw: 4.6, len: 21 }],
  636: ['log', { bark: 'barkOak', wood: 'oak', pattern: 'fissure', knot: true, hw: 5.6, len: 18 }],
  637: ['log', { bark: 'barkCherry', wood: 'cherry', pattern: 'lenticel' }],
  638: ['log', { bark: 'barkTeak', wood: 'teak', pattern: 'smooth' }],
  639: ['log', { bark: 'barkMahogany', wood: 'mahogany', pattern: 'fissure', hw: 5.4, ringGap: 1.2 }],
  640: ['log', { bark: 'barkIron', wood: 'ironwood', pattern: 'fissure', hw: 4.8, ringGap: 0.9, knot: true }],
  641: ['log', { bark: 'barkGhost', wood: 'ghostwood', pattern: 'eyes' }],
  645: ['sawnBoards', { wood: 'pine', knot: true }],
  646: ['sawnBoards', { wood: 'oak', flecks: 6 }],
  647: ['sawnBoards', { wood: 'cherry' }],
  648: ['sawnBoards', { wood: 'teak', grain: 2.4 }],
  649: ['sawnBoards', { wood: 'mahogany', figure: 3 }],
  650: ['sawnBoards', { wood: 'ironwood', grain: 1.1 }],
  651: ['sawnBoards', { wood: 'ghostwood', flecks: 4 }],
  652: ['charcoal', {}],
  653: ['resin', {}],
  654: ['heartwood', {}],
  // hides, shells and the hunt's spoils
  655: ['pelt', { fur: 'furRat', size: 0.7, tail: 'thin' }],
  656: ['batWing', {}],
  657: ['pelt', { fur: 'furBrown', size: 1.15, tail: 'stub' }],
  658: ['pelt', { fur: 'furTiger', pattern: 'stripes', belly: 'furPale' }],
  659: ['skein', { ramp: 'silkWhite' }],
  660: ['tailPiece', { ramp: 'chitin' }],
  661: ['scales', { ramp: 'scaleTeal' }],
  662: ['feathers', { ramp: 'feather', bar: 'featherPale' }],
  663: ['shellPlate', { ramp: 'dreugh' }],
  664: ['bigScale', { ramp: 'dragon' }],
  681: ['pelt', { fur: 'furGrey', belly: 'furPale' }],
  682: ['pelt', { fur: 'furBoar', pattern: 'spine', tail: 'thin', over: 0.7 }],
  683: ['claw', { ramp: 'crab' }],
  // leather and cloth
  665: ['leatherRoll', { ramp: 'tan' }],
  666: ['leatherSlab', { ramp: 'darkLeather' }],
  668: ['bolt', { ramp: 'linen' }],
  669: ['bolt', { ramp: 'wool', weave: 0.15 }],
  670: ['bolt', { ramp: 'silkBlue', sheen: true }],
  671: ['bolt', { ramp: 'silkRed', sheen: true, stripe: 'gold' }],
  678: ['crackedGem', { stone: 'smoky' }],
  680: ['bottle', { glass: 'glass', liquid: 'liquidCyan', full: 0.45, shape: 'slim', wisp: true }],
  // the sculptor's pieces
  696: ['stoneColumn', { rock: 'marble' }],
  697: ['bench', { rock: 'granite' }],
  698: ['font', { rock: 'marble' }],
  699: ['plinth', { rock: 'sandstone' }],
  // the four dishes
  685: ['stewBowl', {}],
  686: ['supper', {}],
  687: ['tart', {}],
  688: ['feast', {}],
  // a boat's parts and deed, a ship's stores and trade
  1320: ['boatParts', {}],
  1321: ['deed', {}],
  1330: ['crate', {}],
  1331: ['bottle', { glass: 'glassGreen', shape: 'bottle', seal: 'wax', label: 'parchment' }],
  1332: ['sack', { cloth: 'burlap', grain: 'straw', open: false }],
  1333: ['fleece', {}],
  1334: ['barStack', { metal: 'iron', rows: 'pyramid', mark: { kind: 'stamp' } }],
  1335: ['spiceBox', {}],
  1336: ['foldedSilk', { ramps: ['silkRed', 'silkBlue'] }],
  1337: ['barStack', { metal: 'silver', rows: 'two', mark: { kind: 'ring' } }],
  1338: ['tusk', {}],
  1339: ['lightAmber', {}],
  1340: ['starShard', {}],
  1341: ['skein', { ramp: 'void' }],
  1342: ['chart', {}],
  // gathering's finds
  1605: ['fish', { skin: 'fishTrout', spots: 'black', belly: 'pink', len: 0.9 }],
  1607: ['basket', {}],
  1608: ['apple', { skin: 'appleGold', blush: 'appleRed', leaf: false }],
  1609: ['orange', { pair: true }],
  1610: ['mushrooms', {}],
  // rest and upkeep
  1700: ['bedroll', {}],
  1701: ['emberJar', {}],
  1702: ['firewood', {}],
  1703: ['bottle', { glass: 'glass', liquid: 'liquidRed', shape: 'round' }],
  1704: ['candle', {}],
  1705: ['saltsTin', {}],
  1706: ['bottle', { glass: 'glass', liquid: 'liquidViolet', shape: 'slim', full: 0.75 }],
  1710: ['sack', { cloth: 'burlap', grain: 'oats' }],
  1711: ['wheelKit', {}],
  1712: ['oilCan', {}],
  // keepsakes, remains, music
  1800: ['locket', {}],
  1810: ['urn', {}],
  1830: ['musicSheet', {}],
  ...GEMS,
});

/** Whether template `index` has a picture of its own here. */
export const hasItemArt = (index) => Object.hasOwn(ITEM_ART, index);
