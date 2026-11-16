// @ts-check
// The town's outer walls: every exterior texture set in its four climates, each a family written as a few words - its
// face (plaster, rubble, blocks, bricks, boards...) and the shades it is drawn in, the frame it stands in, the stones
// at its corner, its band at the top, its window - and the records laid out as Daggerfall lays them: an edge (a
// corner, a brace, ivy), a plain wall, a weathered one, and the wall with the window. A winter set is its summer one
// with the snow its family names.
import { Surface, ellipse } from '../procSurface.js';
import { materials, shadeSpec, RAMPS } from '../procRamps.js';
import { hash01, fbm } from '../procNoise.js';
import { trowel, plaster, mottle, blocks, rubble, herringbone, planks, marble, moss, ivy, drips, grime, cracks, fleck, snowfall } from '../procMaterials.js';
import { timberFrame, quoins, blockBand, windowAt, pillar, reliefFace, frame } from '../procFeatures.js';

/**
 * Each set's family by archive: `face` its surface, `mat` its material, `shades` its shade rule (shadeSpec; its
 * joints take the darkest shades), `tones` other materials' rules by name; `frame` a timber frame (`brace` on the
 * edge record), `quoin` corner stones, `pier` a pilaster and `strip` bricks up the edge record; `ivy` a vine, `vines`
 * leaves, `moss` mossy joints; `top`, `foot` bands; `pillars`; `window` its kind, materials, lit `glass` and broad
 * `frameW`. `records` a record's own words; `snow` how its winter lies (SNOWS), `buried` a record it buries, `fall`
 * its leaves' winter shades or 'bare', `fallVines` how thick they stand in winter.
 */
export const WALL_FAMILIES = Object.freeze({
  // ---- desert -------------------------------------------------------------------------------------------------
  7: {
    face: 'cobbles', mat: 'sandstone', shades: 'snd 7.1 5/5 *.79, pch .5 .4/2.5 *.21, org 10.3 .9/1.5 *.064',
    records: { 1: { face: 'lumps', shades: 'snd 4.2 3/4.1, pch 1.7 .7/4.5 *.089, fir 1.5 .6/.6 *.032' } },
  },
  9: {
    face: 'blocks', mat: 'sandstone', shades: 'snd 11.1 1.3/1.1, pch 13.5 .2/.6 *.034, tea 14 .4/.4 *.022',
    pier: 'stoneWarm', tones: { stoneWarm: 'snd 7.7 1.2/1.4, mau 6.2 .5/1.1 *.02' }, window: { kind: 'slit', frame: 'stoneWarm' },
    records: { 2: { face: 'slabs', shades: 'snd 7.9 1.3/1.5, mau 6.5 1/1.4 *.023' }, 4: { face: 'flags', mat: 'brick', shades: 'pch 7.2 .2/3.7 *.86, snd 13.5 .4/.5 *.14' } },
  },
  12: { face: 'plaster', mat: 'sandstone', shades: 'snd 3 .6/.6 *.73, pch 1.5 .2/.7 *.27', strip: 'brickTan', window: { kind: 'arch', frame: 'sandstone', lead: 'iron' }, snow: 'flakes' },
  14: { face: 'plaster', mat: 'sandstone', shades: 'snd 2.3 .2/1.3 *.72, pch 2.6 .8/.3 *.28', foot: 'brickTan', window: { kind: 'arch', frame: 'sandstone', lead: 'iron' }, snow: 'flakes' },
  17: {
    face: 'cobbles', mat: 'sandstone', shades: 'snd 7.6 5/5 *.74, pch .5 .4/2.5 *.16, org 10 .9/1.5 *.1', window: { kind: 'slit', frame: 'sandstone' },
    records: { 1: { shades: 'snd 8.2 5/5 *.68, pch 2 .6/.6 *.1, pch 14.5 1/.5 *.1, org 10 .9/2 *.12' }, 2: { face: 'slabs', shades: 'snd 10.6 .7/.8, pch 13.1 .2/.4 *.061', buried: true } },
  },
  26: { face: 'adobe', mat: 'adobe', shades: 'snd 7.5 .3/1.8, pch 11.1 4.4/1.6 *.037', pegs: 'woodDark', window: { kind: 'hole', frame: 'adobe' } },
  29: {
    face: 'cobbles', mat: 'cobbleBrown', shades: 'snd 11.6 2.8/1.6 *.51, org 9.4 .2/1.5 *.27, pch 15 1.5/.2 *.22, mau 10.5 1.8/1.8 *.049', big: true,
    records: { 1: { face: 'boulders', shades: 'snd 10.7 1.5/2.4 *.6, org 9.7 1.4/2 *.22, pch 13.5 .7/5 *.18', buried: true }, 4: { face: 'fence', mat: 'wood', shades: 'pch 13.6 2/.2 *.7, snd 15 2.3/.2 *.15, org 14.4 .2/1.1 *.15, rbr 11.9 .8/.8 *.045', snow: 'laden' } },
  },
  35: {
    face: 'blocks', mat: 'stoneGreen', shades: 'org 8.8 .5/2 *.9, gry 9.5 1.5/1.5 *.1, lav 12.8 3.9/.5 *.026, mau 15 .8/0 *.04',
    quoin: 'stone', moss: 0.2, tones: { moss: 'sag 11.5 2.2/1.4, grs 12.7 .3/.9 *.27', stone: 'gry 11.2 3.2/1.3 *.6, lav 10.7 3.5/1.3 *.4' }, window: { kind: 'lattice', frame: 'iron', lead: 'iron' },
  },
  38: { face: 'plaster', mat: 'sandstone', shades: 'snd 2.3 .9/.4 *.62, pch 1.4 .7/.7 *.28, snd 9 1/1 *.06, pch 9.5 1/1 *.04', pier: 'stoneWarm', tones: { stoneWarm: 'snd 9.8 1.1/1.6 *.88, pch 8.4 .2/1.1 *.12' }, window: { kind: 'arch', frame: 'sandstone', lead: 'iron' } },
  42: { face: 'bricks', mat: 'sandstone', shades: 'snd 3.1 1/2.1 *.85, pch 2.5 .9/.3 *.15, mau 4.3 .9/2.3 *.016', small: true, top: 'stoneGreen', strip: 'stoneGreen', window: { kind: 'arch', frame: 'stoneGreen', lead: 'iron', glass: 'glassBlue', frameW: 4 } },
  58: { face: 'panel', mat: 'woodRed', shades: 'org 5.5 1.5/.7, pch 6.4 1/1 *.06', trim: 'woodDark', tones: { woodDark: 'pch 10.5 .7/.6, rbr 10.5 2.2/1 *.027' }, window: { kind: 'tall', frame: 'woodDark', lead: 'iron' } },
  61: {
    face: 'bricks', mat: 'brickTan', shades: 'snd 9.4 1.7/2.3 *.75, org 8.3 .2/2.1 *.25, pch 13.3 2.9/.7 *.049', pillars: 'stone', moss: 0.05,
    tones: { stone: 'gry 11.8 3.7/.6, lav 12.9 3.6/.4 *.097', moss: 'sag 13 1.6/.8, grs 11.8 1.9/.5 *.4' }, window: { kind: 'gothic', frame: 'gold', lead: 'iron' },
  },
  64: { face: 'adobe', mat: 'adobe', shades: 'snd 10.6 1/1 *.59, pch 13.5 3.8/.3 *.41', boulders: 'stone', tones: { stone: 'gry 10.9 1.9/1.3 *.6, lav 12.7 .8/1 *.25, org 9.4 1.9/.8 *.15' }, window: { kind: 'hole', frame: 'stone' } },
  // ---- mountain -----------------------------------------------------------------------------------------------
  107: {
    face: 'blocks', mat: 'stoneDark', shades: 'lav 12.4 1/5 *.4, gry 14.3 1.7/.5 *.33, org 9 .9/.5 *.27', moss: 0.35, vines: 0.2, tones: { moss: 'sag 11.1 2.3/3, grs 13.5 1.8/.6 *.25', leafDark: 'sag 11.1 2.3/3' }, snow: 'none',
    records: { 3: { face: 'cobbles', mat: 'stone', big: true, shades: 'gry 9.1 3.3/4.1 *.7, org 8.3 .2/2 *.2, mau 7.9 2.8/2.8 *.08, snd 10.8 3.9/1.7 *.054, lav 11.8 3.9/1.3 *.061', moss: 0.2, vines: 0.1 } },
  },
  109: {
    face: 'blocks', mat: 'stone', shades: 'lav 12.7 1.5/.2 *.52, gry 12.8 1.7/.2 *.48, tea 14.2 .9/.3 *.068, blu 14 .8/.4 *.039',
    pier: 'stoneBlue', tones: { stoneBlue: 'lav 8.8 2.6/1.5 *.54, gry 9.3 2.3/2.2 *.46, blu 11.5 1/1.4 *.028' }, window: { kind: 'slit', frame: 'woodDark' }, snow: 'heavy',
    records: { 2: { face: 'slabs', shades: 'lav 8.8 2.8/1.2 *.58, gry 8.3 2/2.4 *.42, blu 11.3 2.1/1.5 *.031' }, 4: { face: 'flags', mat: 'stoneDark', shades: 'tea 14.4 .2/.2 *.47, org 11.5 3.4/.3 *.27, gry 12.6 .2/2 *.15, lav 14 .4/.9 *.11' } },
  },
  112: { face: 'rubble', mat: 'cobbleBrown', shades: 'gry 12.5 2/2.6 *.54, snd 10.8 1.6/3.1 *.32, pch 13.2 .6/5 *.14, tea 14.4 .2/.2 *.05', dark: true, quoin: 'stone', window: { kind: 'shutters', frame: 'stone', lead: 'woodDark', shutters: 'clothGreen' }, snow: 'icicles' },
  114: { face: 'blocks', mat: 'stone', shades: 'gry 10.5 1.9/1.6 *.8, lav 8.9 .4/2.6 *.2', small: true, quoin: 'stone', window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'icicles' },
  117: {
    face: 'blocks', mat: 'stoneDark', shades: 'lav 12 1.1/1.5 *.52, gry 12.1 1.5/1.7 *.33, org 8.1 .5/3.2 *.15, tea 14.3 .5/.3 *.026', big: true, window: { kind: 'slit', frame: 'stoneDark' }, snow: 'heavy',
    records: { 2: { face: 'slabs', shades: 'tea 14.2 .3/.3 *.3, lav 14.5 .8/.3 *.29, org 11.5 3.5/.3 *.25, gry 13 .6/5 *.16', buried: true } },
  },
  126: { face: 'plaster', mat: 'sandstone', shades: 'snd 3.3 .6/1.8 *.82, snd 12 1/1.5 *.12, pch 2 .3/.3 *.03, pch 14 .6/.6 *.03', quoin: 'stone', patches: true, window: { kind: 'grid', frame: 'stone', lead: 'iron' }, snow: 'flakes' },
  129: {
    face: 'rubble', mat: 'stone', shades: 'gry 9.7 .9/1.6 *.71, org 14.6 3.2/.2 *.17, pch 13.8 1.7/.2 *.12, lav 12.7 .7/.5 *.042', snow: 'deep',
    records: { 0: { snow: 'laden' }, 3: { buried: true }, 1: { face: 'slabs', shades: 'gry 9.7 .9/1.7 *.86, pch 14.2 2.4/.3 *.14, org 11 1.2/1.6 *.098', cracked: true, buried: true }, 4: { face: 'fence', mat: 'woodDark', shades: 'snd 12.6 1/.6 *.84, org 14.4 .2/1.1 *.16, pch 14.2 .5/.3 *.048', snow: 'laden' } },
  },
  135: {
    face: 'rubble', mat: 'stone', shades: 'gry 10.9 5/5 *.76, org 10.3 1.6/.9 *.24, mau 7.7 3.1/2.9 *.064, snd 11.3 4.5/1.5 *.065', quoin: 'stoneDark', moss: 0.1, vines: 0.15,
    tones: { moss: 'sag 9.5 1.3/5', leafDark: 'sag 9.5 1.3/5, grs 13 1/.8 *.15' }, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'icicles', fall: 'bare',
  },
  138: { face: 'rubble', mat: 'stoneDark', window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'icicles' },
  142: { face: 'blocks', mat: 'stone', shades: 'gry 9.2 2.3/2.8 *.64, lav 11.5 5/1.9 *.36, org 9.5 .6/1.4 *.078', small: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'icicles', records: { 3: { snow: 'heavy' } } },
  158: { face: 'blocks', mat: 'stoneDark', panels: 'wood', window: { kind: 'grid', frame: 'woodDark', lead: 'woodDark' }, snow: 'heavy' },
  161: { face: 'blocks', mat: 'stoneBlue', pillars: 'stoneBlue', relief: 'demon', window: { kind: 'tall', frame: 'stone', lead: 'iron' }, snow: 'heavy' },
  164: { face: 'cobbles', mat: 'stone', frame: 'timber', brace: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'drifts' },
  // ---- temperate ----------------------------------------------------------------------------------------------
  307: {
    face: 'blocks', mat: 'stoneDark', shades: 'org 10.3 2.3/1.1 *.86, lav 14.7 .7/.7 *.14', moss: 0.3, vines: 0.2, tones: { moss: 'grs 11.5 2.2/1.4, sag 13.2 .5/.3 *.2', leafDark: 'grs 12 2.2/1.4, sag 13.2 .5/.3 *.2' }, snow: 'none',
    records: { 3: { face: 'cobbles', mat: 'stone', big: true, shades: 'gry 10.9 1.4/4.2 *.66, lav 13.8 1.2/2.2 *.3, org 8.9 .4/1.2 *.072', moss: 0.35, vines: 0.1, tones: { moss: 'grs 12.8 3.3/.8, sag 13.4 1.8/.6 *.25' } } },
  },
  309: {
    face: 'blocks', mat: 'stone', shades: 'lav 12.7 1.5/.2 *.52, gry 12.8 1.7/.2 *.48, tea 14.2 .9/.3 *.068, blu 14 .8/.4 *.039',
    pier: 'stoneBlue', tones: { stoneBlue: 'lav 8.8 2.6/1.5 *.54, gry 9.3 2.3/2.2 *.46, blu 11.5 1/1.4 *.028' }, window: { kind: 'slit', frame: 'woodDark' }, snow: 'heavy',
    records: { 2: { face: 'slabs', shades: 'lav 8.8 2.8/1.2 *.58, gry 8.3 2/2.4 *.42, blu 11.3 2.1/1.5 *.031' }, 4: { face: 'flags', mat: 'brickDark', shades: 'red 13.6 .8/.4 *.71, org 11.5 5/.3 *.29, snd 15 .4/0 *.077' } },
  },
  312: { face: 'plaster', mat: 'sandstone', top: 'brickTan', quoin: 'brickTan', cracked: true, window: { kind: 'shutters', frame: 'woodPale', lead: 'woodPale', shutters: 'woodOlive', sill: 'brickTan' }, snow: 'flakes' },
  314: { face: 'stucco', mat: 'plaster', frame: 'timber', brace: true, cracked: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'drifts' },
  317: {
    face: 'rubble', mat: 'stone', shades: 'lav 8.5 .3/4.7 *.45, gry 12 2.6/1.5 *.41, org 8.1 5/2.3 *.15, tea 14.3 .2/.3 *.032', window: { kind: 'slit', frame: 'stoneDark' }, snow: 'caps',
    records: { 1: { snow: 'flakes' }, 2: { face: 'slabs', mat: 'stoneDark', shades: 'tea 14.4 .2/.2 *.47, org 11.5 3.4/.3 *.27, gry 12.6 .2/2 *.15, lav 14 .4/.9 *.11', buried: true } },
  },
  326: { face: 'bricks', mat: 'brickDark', frame: 'timber', brace: true, window: { kind: 'grid', frame: 'iron', lead: 'iron' }, snow: 'drifts' },
  329: {
    face: 'cobbles', mat: 'cobbleBrown', shades: 'org 8.2 .2/1.9 *.42, snd 11.3 1.9/5 *.28, gry 15 2.6/.2 *.17, pch 12.7 .4/5 *.13, lav 14 1.6/.4 *.043', big: true, snow: 'deep',
    records: { 3: { buried: true }, 1: { face: 'boulders', shades: 'snd 11.9 1.1/5 *.39, org 8.1 .3/3.2 *.25, pch 13.5 .8/2 *.22, gry 15 2.9/.2 *.13, lav 12.1 1.6/1.2 *.062', buried: true }, 4: { face: 'fence', mat: 'wood', shades: 'pch 13.9 1.6/1 *.56, snd 15 1.7/.2 *.24, org 15 .7/.2 *.21, rbr 11.4 .6/1.4 *.068', snow: 'laden' } },
  },
  335: { face: 'rubble', mat: 'cobbleBrown', quoin: 'stone', moss: 0.06, vines: 0.12, foot: 'stone', window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'icicles', records: { 3: { snow: 'heavy' } }, fall: 'ylw 14 3.6/.9' },
  338: { face: 'bricks', mat: 'brick', frame: 'timber', brace: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'drifts' },
  342: { face: 'herringbone', mat: 'brickDark', frame: 'timber', brace: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'drifts' },
  358: { face: 'cobbles', mat: 'stone', frame: 'timber', brace: true, posts: 'timber', ivy: 'third', window: { kind: 'tall', frame: 'iron', lead: 'iron' }, snow: 'icicles', ice: true },
  361: { face: 'marble', mat: 'marbleTeal', shades: 'tea 11.5 1.7/2, snd 6.6 1.4/1.4 *.057, sag 6 1.2/2.8 *.019', pillars: 'stoneWarm', tones: { stoneWarm: 'gry 11.8 2.2/.2 *.73, snd 7.4 .6/.7 *.27' }, quoin: 'stone', window: { kind: 'gothic', frame: 'stone', lead: 'iron' }, snow: 'flakes', records: { 3: { snow: 'icicles' } }, ice: true },
  364: { face: 'planks', mat: 'wood', ivy: 'edge', window: { kind: 'lattice', frame: 'woodGap', lead: 'iron' }, snow: 'flakes' },
  // ---- swamp --------------------------------------------------------------------------------------------------
  407: {
    face: 'lumps', mat: 'sandstone', shades: 'snd 8.2 4.5/2.5, pch 4.5 1.4/4.2 *.034', vines: 0.3, tones: { leafDark: 'sag 9.4 2.2/1.9, grs 8.8 3.5/2.1 *.1' }, snow: 'none',
    records: { 3: { face: 'rubble', mat: 'stoneDark', shades: 'org 8.2 5/2.5 *.5, snd 12.8 2.3/1.7 *.5, gry 13.6 2.2/.6 *.088', vines: 0.95, tones: { leafDark: 'sag 11.4 2.6/.3, grs 12.4 1.8/1 *.07' } } },
  },
  409: {
    face: 'rubble', mat: 'cobbleBrown', shades: 'snd 12.4 1.4/5, org 9.6 .7/.9 *.069, tea 14.2 .9/.3 *.032, pch 13.8 .3/.5 *.027', moss: 0.12, vines: 0.4, ivy: 'edge',
    pier: 'stone', tones: { stone: 'lav 12.1 2.4/.7 *.55, gry 10.7 1/2.7 *.45', leafDark: 'sag 9.8 1.7/4, grs 13.3 .5/.7 *.08' }, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'icicles', fall: 'ylw 12 .3/3', fallVines: 0.25,
    records: { 2: { face: 'slabs', mat: 'stone', shades: 'lav 9.8 .8/1.8 *.4, gry 10.6 1.2/1.7 *.32, org 8.5 .2/.9 *.28', vines: 0.6 }, 4: { face: 'flags', mat: 'sandstone', shades: 'snd 7.2 .2/3.7 *.86, pch 13.5 .4/.5 *.14', vines: 0, moss: 0 } },
  },
  412: { face: 'cobbles', mat: 'stone', frame: 'timber', brace: true, moss: 0.1, vines: 0.15, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'drifts', fall: 'bare' },
  414: { face: 'bricks', mat: 'brickDark', frame: 'timber', brace: true, vines: 0.25, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'banks', fall: 'ylw 10.8 1/2.2' },
  417: {
    face: 'cobbles', mat: 'sandstone', shades: 'snd 10.3 2.1/1.7 *.72, pch 12.4 .2/2.8 *.28', window: { kind: 'slit', frame: 'sandstone' }, snow: 'heavy',
    records: { 2: { face: 'slabs', shades: 'snd 10.8 1.7/2.5 *.79, pch 12.6 .2/1.1 *.21, gry 12.8 1.5/.9 *.026', buried: true } },
  },
  426: { face: 'vplanks', mat: 'wood', shades: 'snd 11.3 1.4/.4 *.78, pch 13.4 .6/.6 *.22', vines: 0.35, tones: { leafDark: 'sag 10.6 .9/2.3' }, window: { kind: 'lattice', frame: 'woodDark', lead: 'iron' }, snow: 'flakes', records: { 3: { snow: 'heavy' } }, fall: 'ylw 10.8 1/2.2' },
  429: {
    face: 'cobbles', mat: 'cobbleBrown', shades: 'org 8.2 .2/1.9 *.42, snd 11.3 1.9/5 *.28, gry 15 2.6/.2 *.17, pch 12.7 .4/5 *.13, lav 14 1.6/.4 *.043', big: true, snow: 'deep',
    records: { 3: { buried: true }, 1: { face: 'boulders', shades: 'snd 11.9 1.1/5 *.39, org 8.1 .3/3.2 *.25, pch 13.5 .8/2 *.22, gry 15 2.9/.2 *.13, lav 12.1 1.6/1.2 *.062', buried: true }, 4: { face: 'fence', mat: 'wood', shades: 'pch 13.9 1.6/1 *.56, snd 15 1.7/.2 *.24, org 15 .7/.2 *.21, rbr 11.4 .6/1.4 *.068', snow: 'laden' } },
  },
  435: { face: 'rubble', mat: 'cobbleBrown', quoin: 'stone', moss: 0.1, vines: 0.12, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'icicles' },
  438: { face: 'plaster', mat: 'sandstone', shades: 'snd 3.5 .3/4, pch 2 .5/.5 *.08', frame: 'timber', brace: true, vines: 0.3, tones: { leafDark: 'sag 9.1 2.1/1.9' }, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'banks', fall: 'ylw 10.8 1/2.2' },
  442: { face: 'plaster', mat: 'sandstone', shades: 'snd 8.7 3.4/2.3, pch 8.8 2.3/2.5 *.02', vines: 0.5, tones: { leafDark: 'sag 8.5 1.8/2.3, grs 9.1 1.6/2 *.05' }, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'flakes', fall: 'bare' },
  458: { face: 'blocks', mat: 'stone', moss: 0.08, vines: 0.1, window: { kind: 'lattice', frame: 'woodRed', lead: 'woodRed' }, snow: 'icicles', fall: 'ylw 9.9 2.7/2.1' },
  461: { face: 'blocks', mat: 'stone', shades: 'gry 7.4 .2/3.4 *.79, lav 12.6 1.8/.2 *.21, tea 13.7 1.5/.5 *.03', posts: 'wood', tones: { wood: 'snd 8 1.8/1.7' }, vines: 0.08, window: { kind: 'gothic', frame: 'wood', lead: 'iron' }, snow: 'flakes' },
  464: { face: 'blocks', mat: 'stoneDark', vines: 0.7, window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, snow: 'flakes', fall: 'snd 9.3 .2/2.1' },
});

/**
 * How each winter lies (procMaterials.js snowfall), lightest first: a dusting of flakes; icicles under the ledges
 * and a little snow on them; heavy, snow along half the joints and a drift at the foot; drifts banked in a timber
 * frame's panels against its posts (banks, lighter); caps on every stone; laden, a fence's rail; deep, the face buried
 * but its joints. A buried record is snow all over.
 */
const SNOWS = {
  none: null,
  flakes: { cap: 0.6, drift: 0.4, share: 0, icicles: 0.02, len: 6, flakes: 0.02 },
  icicles: { cap: 0.8, drift: 0.4, share: 0.25, icicles: 0.04, len: 14, ground: 2 },
  heavy: { cap: 1, drift: 0.6, share: 0.4, icicles: 0.05, len: 18, ground: 7 },
  drifts: { cap: 0.6, drift: 0.4, share: 0.1, bank: 20, icicles: 0.05, len: 16, ground: 3 },
  banks: { cap: 0.6, drift: 0.4, share: 0, bank: 12, icicles: 0.03, len: 14, ground: 3 },
  caps: { cap: 3, drift: 1.2, share: 1, icicles: 0.04, len: 8, ground: 3 },
  deep: { cap: 2.4, drift: 1, share: 1, icicles: 0.1, len: 10, ground: 6, cover: 0.4 },
  laden: { cap: 3, drift: 2, share: 1, icicles: 0.3, len: 16, ground: 6 },
};
/** Daggerfall's snow: near white, a little lavender, a rare blush. */
const SNOW_SHADES = 'gry 1 .6/1.2 *.82, lav .3 .4/.6 *.13, mau .3 .3/.4 *.05';

/** The four climates' city specials: a painted timber frame round plaster panels, each record its paint and kind. */
const SPECIALS = {
  79: ['red window', 'red brace', 'green window', 'green brace'],
  82: ['blue window', 'blue brace', 'red', 'green', 'blue'],
};
/** The specials' paints and plaster as shade rules. */
const SPECIAL_SHADES = { red: 'red 6.8 .4/1', green: 'sag 12.7 1.3/.4', blue: 'blu 12.7 1.3/.4', plaster: 'snd 2.6 .4/.9 *.75, pch 1.5 .3/.6 *.25', brick: 'pch 2.3 .2/4.1 *.66, snd 6.4 1.6/2 *.34' };
/** The city specials' sets, and those of them a winter set snows over (80 is 79's winter, 83 is 82's). */
const SPECIAL_SETS = [79, 80, 82, 83];
export const SPECIAL_SUMMER = Object.freeze([79, 82]);

/** The window's opening on a 64 x 128 wall, by kind: [x0, y0, x1, y1]. */
const OPENING = {
  shutters: [19, 40, 45, 76],
  lattice: [8, 48, 56, 84],
  grid: [10, 46, 54, 82],
  arch: [8, 34, 56, 80],
  gothic: [18, 24, 46, 88],
  hole: [20, 44, 44, 72],
  slit: [22, 30, 42, 92],
  tall: [10, 6, 54, 96],
};

/** A family's materials, with the glass and its leading: those it names a rule for drawn in that rule, its face's
 *  joints (`<mat>:dim`) ranked with its face so they take the face's darkest shades. */
function familyMats(family) {
  const names = new Set([family.mat, 'mortar', 'black', 'glassDark', 'iron', 'moss', 'leafDark', 'bark', 'snow', 'ice']);
  for (const key of ['frame', 'quoin', 'strip', 'top', 'foot', 'pillars', 'posts', 'panels', 'pegs', 'pier', 'trim', 'boulders'])
    if (typeof family[key] === 'string') names.add(family[key]);
  for (const key of ['frame', 'lead', 'shutters', 'sill', 'glass']) if (family.window?.[key]) names.add(family.window[key]);
  const rules = { snow: SNOW_SHADES, ...family.tones, ...(family.shades ? { [family.mat]: family.shades } : {}) };
  const specs = new Map();
  const own = (name) => {
    const base = name.split(':')[0];
    const rule = rules[base];
    if (!rule || (name !== base && base !== family.mat)) return name;
    if (!specs.has(rule)) specs.set(rule, shadeSpec(rule));
    const spec = specs.get(rule);
    return [name, RAMPS[base], spec.runs, spec.counts];
  };
  return materials([...names, `${family.mat}:dim`, 'plaster', 'woodPale'].map(own));
}

/** Paint a family's face over the box (all of the picture by default). */
function paintFace(surf, mats, family, seed, box) {
  const mat = mats[family.mat],
    dim = mats[`${family.mat}:dim`];
  // a face drawn in its own rule keeps its joints in that rule; otherwise they are mortar's or black's own
  const ruled = !!family.shades;
  switch (family.face) {
    case 'plaster':
      trowel(surf, { mat, seed, cells: 9, cloud: 1.05, texel: 0.12, count: family.patches ? 4 : 8, wid: 2.2 }, box);
      break;
    case 'stucco':
      plaster(surf, { mat, seed, base: 0.66, amp: 0.1, pits: 0.7, pitSize: 1, bump: 0.4, fine: 0.04 }, box);
      break;
    case 'adobe':
      plaster(surf, { mat, seed, base: 0.55, amp: 0.16, rough: 0.6, patches: 0.1, pits: 0.15, bump: 0.6, fine: 0.05 }, box);
      break;
    case 'lumps':
      // soft clumps of packed earth or rough render, each a little domed
      rubble(surf, { mat, mortar: dim, cx: 9, cy: 9, dome: 0.5, gap: 0.6, warp: 6, seed, base: 0.55, toneVar: 0.18, amp: 0.3, mortarTone: 0.3, relief: 0.4, bevel: 2.5 }, box);
      break;
    case 'rubble':
      blocks(surf, { mat, mortar: ruled ? dim : mats.black, rows: Math.max(2, Math.round(surf.h / 13)), widths: [12, 20], bond: 'random', gap: 1.6, bevel: 3, round: 3.5, rough: 1.2, dome: 0.9, seed, base: family.dark ? 0.4 : 0.5, toneVar: 0.12, amp: 0.25, mortarTone: 0.2, patch: 4, edge: 1.2 }, box);
      if (!ruled) fleck(surf, { from: mat, to: dim, share: 0.2, size: 2, seed });
      break;
    case 'cobbles':
      rubble(surf, { mat, mortar: ruled ? dim : mats.black, cx: family.big ? 5 : 6, cy: family.big ? Math.max(2, Math.round(surf.h / 11)) : 10, dome: 1, gap: 1, seed, base: 0.6, toneVar: 0.12, mortarTone: 0.2, relief: 0.8, bevel: 2 }, box);
      break;
    case 'boulders':
      // a row of big rounded stones, dark between
      rubble(surf, { mat, mortar: dim, cx: 4, cy: 1, dome: 1, gap: 1.4, warp: 3, seed, base: 0.6, toneVar: 0.12, mortarTone: 0.1, relief: 0.8, bevel: 2 }, box);
      break;
    case 'blocks':
      blocks(surf, { mat, mortar: ruled ? dim : mats.mortar, rows: family.small ? 16 : family.big ? Math.max(2, Math.round(surf.h / 21)) : 8, widths: family.small ? [10, 16] : family.big ? [26, 38] : [22, 34], gap: 1, bevel: 1.5, seed, base: 0.45, toneVar: 0.2, amp: 0.5, rough: 0.4, cells: 4, relief: 0.9, mortarTone: 0.2, fine: 0.03 }, box);
      break;
    case 'slabs':
      // dressed slabs, big and smooth, their joints fine
      blocks(surf, { mat, mortar: dim, rows: Math.max(1, Math.round(surf.h / 32)), widths: [28, 36], gap: 1, bevel: 1, seed, base: 0.5, toneVar: 0.12, amp: 0.3, rough: 0.2, relief: 0.9, mortarTone: 0.15, fine: 0.03, patch: 10 }, box);
      break;
    case 'flags':
      // crazy paving: flat stones of every shape, thin dark joints between
      rubble(surf, { mat, mortar: dim, cx: 4, cy: 4, flat: true, gap: 1.4, warp: 6, seed, base: 0.55, toneVar: 0.15, amp: 0.2, mortarTone: 0.1, relief: 0.7, bevel: 1.2 }, box);
      break;
    case 'bricks':
      blocks(surf, { mat, mortar: dim, rows: family.small ? 21 : 16, widths: family.small ? [7, 10] : [12, 16], gap: 1, bevel: 0.8, seed, base: 0.55, toneVar: 0.16, amp: 0.25, relief: 0.6, mortarTone: 0.25, fine: 0.04 }, box);
      if (family.patchy) trowel(surf, { mat, seed: seed + 1, count: 4, cloud: 0.6, mask: (x, y) => fbm(seed + 2, x, y, surf.w, surf.h, { cells: 3 }) > 0.58 }, box);
      break;
    case 'herringbone':
      herringbone(surf, { mat, mortar: mat, rh: 12, bl: 7, slant: 1, gap: 1.7, seed, base: 0.68, toneVar: 0.18, mortarTone: 0.08, edge: 1, amp: 0.15 }, box);
      break;
    case 'planks':
      planks(surf, { mat, dir: 'h', count: 11, seed, gapMat: mat, gapTone: 0.3, base: 0.58, knots: 1, grain: 0.05, amp: 0.18, toneVar: 0.03, joints: 'few', crown: 0.4, edge: 0.5 }, box);
      break;
    case 'vplanks':
      planks(surf, { mat, dir: 'v', count: 6, seed, gapMat: ruled ? dim : mats.black, gapTone: 0.2, base: 0.45, knots: 2, grain: 0.12, amp: 0.3, joints: 'few', crown: 0.3, edge: 0.6 }, box);
      break;
    case 'fence':
      // a fence's boards, a rail across their tops
      planks(surf, { mat, dir: 'v', count: 8, seed, gapMat: dim, gapTone: 0.1, base: 0.5, knots: 1, grain: 0.1, amp: 0.3, joints: false, crown: 0.4, edge: 0.6 }, box);
      planks(surf, { mat, dir: 'h', count: 1, seed: seed + 1, gapMat: dim, gapTone: 0.1, base: 0.4, knots: 0, grain: 0.1, amp: 0.2, joints: false, crown: 0.6, edge: 0.8 }, { x0: 0, y0: 1, x1: surf.w, y1: Math.max(4, Math.round(surf.h / 7)) });
      break;
    case 'panel':
      // a wainscot panel: smooth boards inside a moulded frame
      planks(surf, { mat, dir: 'v', count: 2, seed, gapMat: dim, gapTone: 0.3, base: 0.55, knots: 1, grain: 0.06, amp: 0.2, joints: false, crown: 0.2, edge: 0.3 }, box);
      if (family.trim) frame(surf, 6, { mat: mats[family.trim], base: 0.5 });
      break;
    case 'marble':
      marble(surf, { mat, veins: 0.3, seed, base: 0.5, amp: 0.25, sharp: 10 }, box);
      break;
    default:
      mottle(surf, { mat, seed, base: 0.5, amp: 0.2, cells: 4 }, box);
  }
}

/** The window of `kind` in its opening, with shutters, a sill, leading; the glass is the picture's glass. */
function paintWindow(surf, mats, win, width, height, seed) {
  const [ox0, oy0, ox1, oy1] = OPENING[win.kind] ?? OPENING.lattice;
  const scaleX = width / 64,
    scaleY = height / 128;
  const [x0, y0, x1, y1] = [ox0 * scaleX, oy0 * scaleY, ox1 * scaleX, oy1 * scaleY].map(Math.round);
  const frameMat = mats[win.frame] ?? mats.iron,
    lead = mats[win.lead] ?? mats.iron;
  if (win.kind === 'hole') {
    windowAt(surf, x0, y0, x1, y1, { kind: 'arch', frame: frameMat, frameTone: 0.5, glass: mats.glassDark, glassTone: 0.02, frameW: 3, seed });
    return;
  }
  if (win.kind === 'slit') {
    windowAt(surf, x0, y0, x1, y1, { kind: 'arch', frame: frameMat, frameTone: 0.55, glass: mats.glassDark, glassTone: 0.02, frameW: 3, seed });
    return;
  }
  // an arched or pointed window is leaded as a lattice is, only its head round or pointed
  const kind = win.kind === 'shutters' || win.kind === 'grid' ? 'grid' : 'lattice';
  windowAt(surf, x0, y0, x1, y1, {
    kind,
    head: win.kind === 'arch' ? 'round' : win.kind === 'gothic' ? 'pointed' : undefined,
    pitch: kind === 'grid' ? 13 : 11,
    leadW: 1.6,
    frame: frameMat,
    frameTone: 0.55,
    glass: mats[win.glass] ?? mats.glassDark,
    glassTone: win.glass ? 0.62 : 0.03,
    lead,
    leadTone: 0.6,
    frameW: win.frameW ?? 2,
    mullion: kind === 'lattice',
    shutters: win.shutters ? mats[win.shutters] : undefined,
    shutterW: 12,
    louvres: !!win.shutters,
    sill: win.sill ? mats[win.sill] : undefined,
    seed,
  });
}

/** The leaves that overgrow a swamp's walls: hanging fronds from the top and patches over the face. */
function overgrow(surf, mats, amount, seed) {
  drips(surf, { mat: mats.leafDark, count: Math.round(amount * 90), len: 9, size: 2.2, seed });
  surf.each((x, y, i) => {
    if (fbm(seed + 3, x, y, surf.w, surf.h, { cells: 5, octaves: 3 }) > 1 - amount * 0.55 && hash01(seed + 4, x, y) < 0.85) {
      surf.mat[i] = mats.leafDark;
      surf.tone[i] = 0.3 + hash01(seed + 5, x, y) * 0.45;
      surf.height[i] += 1.2;
    }
  });
}

/**
 * A record's winter: snow as its family's kind lies (SNOWS), or all over a record winter buries. `snow` is
 * `{ kind, rails, posts, ice }`: a timber frame's materials and its posts' places, which the drifts bank against,
 * and whether the icicles are ice.
 */
export function winterOver(surf, mats, seed, snow = { kind: 'heavy' }) {
  const mat = mats.snow ?? materials(['snow']).snow;
  if (snow.kind === 'buried') {
    mottle(surf, { mat, seed, base: 0.6, amp: 0.25, bump: 1.2, cells: 3, fine: 0.05 });
    return;
  }
  const how = SNOWS[snow.kind];
  if (!how) return;
  const posts = snow.posts ?? [];
  const half = surf.w / Math.max(1, posts.length) / 2;
  const away = (x, post) => {
    const along = (((x - post) % surf.w) + surf.w) % surf.w;
    return Math.min(along, surf.w - along);
  };
  const banked = posts.length ? (x) => 0.15 + 0.85 * Math.max(0, 1 - Math.min(...posts.map((post) => away(x, post))) / half) ** 2 : undefined;
  snowfall(surf, { ...how, mat, seed, rails: snow.rails, banked, ice: snow.ice ? mats.ice : undefined });
}

/**
 * Paint a wall record of an exterior set: `ctx` the record ({ archive, record, width, height, seed }). Answers
 * `{ surf, mats, finish, window, snow }` for the pack to finish, or null for an archive with no family.
 */
export function paintWall(ctx) {
  const set = WALL_FAMILIES[ctx.archive];
  if (!set && !SPECIAL_SETS.includes(ctx.archive)) return null;
  if (!set) return paintSpecial(ctx);
  const { width, height, record, seed } = ctx;
  const family = { ...set, ...set.records?.[record], tones: { ...set.tones, ...set.records?.[record]?.tones } };
  // in winter a family's leaves turn to its `fall` colour, or fall away (`bare`)
  if (ctx.winter && family.fall === 'bare') Object.assign(family, { vines: 0, moss: 0, ivy: null });
  else if (ctx.winter && family.fall)
    Object.assign(family, {
      tones: { ...family.tones, leafDark: family.fall, moss: family.fall },
      vines: family.fallVines ?? family.vines,
    });
  const mats = familyMats(family);
  const surf = new Surface(width, height);
  const tall = height >= 96 && width >= 64;
  const framed = !!family.frame && tall;
  const snow = { kind: family.buried ? 'buried' : (family.snow ?? 'heavy'), rails: framed ? [mats[family.frame]] : [], posts: framed ? [0] : [], ice: family.ice };
  paintFace(surf, mats, family, seed);
  if (family.pier && record === 0 && tall) {
    // a dressed pilaster up the left: tall smooth slabs standing proud of the wall
    blocks(surf, { mat: mats[family.pier], mortar: mats[family.pier], rows: 4, widths: [21, 21], gap: 1, bevel: 1.2, seed: seed + 3, base: 0.55, toneVar: 0.1, amp: 0.25, relief: 0.9, mortarTone: 0.1, patch: 8 }, { x0: 0, y0: 0, x1: 21, y1: height });
    surf.each((x, y, i) => (surf.height[i] += 1.5), 0, 0, 21, height);
  }
  if (family.panels && tall)
    planks(surf, { mat: mats[family.panels], dir: 'v', count: 3, seed: seed + 1, gapMat: mats.black, base: 0.5, grain: 0.1, amp: 0.25, joints: false, crown: 0.3 }, { x0: 10, y0: 10, x1: 54, y1: 76 });
  if (family.pillars && tall) {
    pillar(surf, 0, 6, { mat: mats[family.pillars], base: 0.5 });
    pillar(surf, 58, 64, { mat: mats[family.pillars], base: 0.5 });
  }
  if (family.posts && tall) timberFrame(surf, { mat: mats[family.posts], base: 0.45, posts: [0], rails: [], w: 7 });
  if (family.frame && tall)
    timberFrame(surf, { mat: mats[family.frame], base: 0.4, posts: [0], rails: [2, 45, 89, 126], braces: family.brace && record === 0 ? [[4, 50, 58, 126, -0.55]] : [], w: 7 });
  if (family.top && tall) blockBand(surf, 0, 6, { mat: mats[family.top], mortar: mats[`${family.mat}:dim`], widths: [12, 16], gap: 1, seed, base: 0.55, edge: 1, amp: 0.15 });
  if (family.foot && tall) blockBand(surf, height - 6, height, { mat: mats[family.foot], mortar: mats.mortar, widths: [12, 16], gap: 1, seed: seed + 1, base: 0.5, edge: 1, amp: 0.15, lift: 1 });
  if (record === 0 && tall) {
    if (family.quoin) quoins(surf, { mat: mats[family.quoin], mortar: mats.mortar, w: 18, h: 16, side: 'left', base: 0.55 });
    if (family.strip) blocks(surf, { mat: mats[family.strip], mortar: mats.mortar, rows: Math.round(height / 6), widths: [8, 14], gap: 1, bevel: 0.8, seed: seed + 2, base: 0.55, toneVar: 0.15, relief: 0.8, mortarTone: 0.3 }, { x0: 0, y0: 0, x1: 8, y1: height });
    if (family.boulders) boulderEdge(surf, mats[family.boulders], mats.black, height, seed);
    if (family.ivy === 'edge') ivy(surf, { mat: mats.leafDark, stemMat: mats.bark, x: 9, stems: 2, spread: 4, reach: height - 8, leaves: 0.4, leafSize: 4.6, fan: 10, seed });
  }
  if (record === 2 && family.ivy === 'third' && tall) ivy(surf, { mat: mats.leafDark, stemMat: mats.bark, x: 30, stems: 2, spread: 4, reach: 50, leaves: 0.3, leafSize: 3.4, fan: 10, seed });
  if (record === 1 && family.relief && tall) reliefFace(surf, 18, 10, 46, 40, { mat: mats[family.mat], kind: family.relief, base: 0.5 });
  // the ends of the roof's beams, round and dark, along the top of an adobe wall
  if (family.pegs && tall)
    for (const x of [10, 26, 42, 58])
      ellipse(x, 5, 3, 3, (px, py, relU, relV) => surf.put(px, py, { mat: mats[family.pegs], tone: 0.55 - (relU + relV) * 0.15, bump: 1.5 }));
  if (family.cracked && (record === 2 || record === 0 || !tall)) cracks(surf, { count: 3, seed });
  const glazed = record === 3 && !!family.window && tall;
  if (glazed) paintWindow(surf, mats, family.window, width, height, seed);
  if (family.moss) moss(surf, { mat: mats.moss, below: 0, joints: 0.35, amount: family.moss, seed });
  if (family.vines) overgrow(surf, mats, family.vines, seed);
  grime(surf, { k: 0.05, blot: 0.3, seed });
  return { surf, mats, finish: { strength: 0.75 }, window: glazed, snow };
}

/** Round stones laid up a wall's left edge, a column of them as an adobe house's corner is. */
function boulderEdge(surf, mat, gap, height, seed) {
  const rows = Math.round(height / 11);
  for (let k = 0; k < rows; k++) {
    const midY = (k + 0.5) * (height / rows),
      rad = 4.6 + hash01(seed, k) * 1.2;
    ellipse(4 + hash01(seed + 1, k) * 1.5, midY, rad, height / rows / 2 + 0.3, (px, py, relU, relV) => {
      const dome = Math.max(0, 1 - relU * relU - relV * relV);
      surf.put(px, py, { mat: dome < 0.08 ? gap : mat, tone: 0.45 + Math.sqrt(dome) * 0.3 - (relU + relV) * 0.12, height: 2 + Math.sqrt(dome) * 2.5 });
    });
  }
}

/** A city's special walls: a painted timber frame (red, green or blue) round plaster panels, by record: a pair of
 *  windows in the middle storey, or a brick strip at the left and a brace, or the frame alone. */
function paintSpecial(ctx) {
  const { width, height, record, seed } = ctx;
  const summer = SPECIAL_SUMMER.includes(ctx.archive) ? ctx.archive : ctx.archive - 1;
  const [paint, kind] = (SPECIALS[summer][record] ?? 'red').split(' ');
  const [paintRule, plasterRule, brickRule, snowRule] = [paint, 'plaster', 'brick'].map((name) => shadeSpec(SPECIAL_SHADES[name])).concat(shadeSpec(SNOW_SHADES));
  const mats = materials([
    ['paint', RAMPS.woodRed, paintRule.runs, paintRule.counts],
    ['sandstone', RAMPS.sandstone, plasterRule.runs, plasterRule.counts],
    ['brickTan', RAMPS.brickTan, brickRule.runs, brickRule.counts],
    ['snow', RAMPS.snow, snowRule.runs, snowRule.counts],
    'glassDark',
    'iron',
    'black',
    'mortar',
    'ice',
  ]);
  const surf = new Surface(width, height);
  trowel(surf, { mat: mats.sandstone, seed, cells: 9, cloud: 1.05, texel: 0.12, count: 6, wid: 2.2 });
  const tall = height >= 96;
  const rails = tall ? [3, 40, 88, 125] : [3, height / 2];
  const glazed = kind === 'window' && tall;
  if (kind === 'brace') {
    timberFrame(surf, { mat: mats.paint, base: 0.5, posts: [18], rails, braces: [[22, 40, width + 2, 4, 0.25], [22, 88, width + 2, 124, -0.25]], w: 10 });
    // the rails run only from the post rightward: the brick strip stays whole
    blocks(surf, { mat: mats.brickTan, mortar: mats.mortar, rows: Math.round(height / 7), widths: [8, 14], gap: 1, bevel: 0.8, seed: seed + 2, base: 0.55, toneVar: 0.15, relief: 0.8, mortarTone: 0.3 }, { x0: 0, y0: 0, x1: 14, y1: height });
  } else timberFrame(surf, { mat: mats.paint, base: 0.5, posts: [0, width / 2], rails, w: 11 });
  if (glazed)
    for (const [x0, x1] of [[13, 27], [37, 51]])
      windowAt(surf, x0, 46, x1, 84, { kind: 'lattice', pitch: 7, leadW: 1.3, frame: mats.iron, frameTone: 0.55, glass: mats.glassDark, glassTone: 0.03, lead: mats.iron, leadTone: 0.65, frameW: 1, seed });
  return { surf, mats, finish: { strength: 0.75 }, window: glazed, snow: { kind: 'drifts', rails: [mats.paint], posts: kind === 'brace' ? [18] : [0, width / 2] } };
}

/** A record's seed: its archive and record, so every client paints the same wall. An animated record's frames share
 *  it, so only the part that moves reads its frame. */
export const wallSeed = (archive, record) => archive * 131 + record * 17 + 1;
