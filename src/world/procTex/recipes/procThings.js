// @ts-check
// Everything else the forged world wears: the solid colours, the roofs and the doors of every climate, the dungeons'
// three sets, and the archives that stand alone - banners, signs, shelves, foliage, ships, gravestones, furniture, the
// keeps' walls. Each record names what its original shows: a kind, its parts' shade rules (procRamps.js shadeSpec, so
// each part is drawn in the original's proportions) and the kind's options.
import { Surface, box, ellipse } from '../procSurface.js';
import { RAMPS, materials, shadeSpec } from '../procRamps.js';
import { hash01, fbm, wrap, speckle } from '../procNoise.js';
import { straw, mottle, blocks, rubble, drips, fleck, crag, plates, ivy } from '../procMaterials.js';
import { windowAt, frame, arch } from '../procFeatures.js';
import { PALETTE_RGB } from '../procPalette.js';
import { tabs, tufts, courses, diamonds, doorLeaf, cladDoor, ironDoor, figure, joinery, bedding, roundShield, ironBars, timberWork, endGrain, wheel, slats, hearth, foliage, barrelSide, gravestone, gore, tracery, exitWay } from './procThingParts.js';
import { wares, notice, banner, MOTIFS } from './procEmblems.js';
import { wallSeed } from './procWalls.js';

/** The shades a sod roof's earth and leaves take, and a wooden shingle roof's, in every climate that has one. */
const SOD = ['sod', { earth: 'snd 12.1 1.5/.6 *.82, pch 13 .2/.6 *.11, gry 12.6 .8/.3 *.07', leaf: 'grs 10.4 3.2/.2 *.93, sag 9.1 .7/.7 *.07' }];
const SHINGLES = ['tabs', { tab: 'snd 7.1 .5/4.5', gap: 'pch 12.6 .2/3 *.61, org 9.2 1.2/.7 *.39' }];
const TILES = ['tabs', { tab: 'red 5.6 .2/4', gap: 'org 9.6 .7/.5 *.62, snd 15 .2/.2 *.38' }, { perRow: 5, round: 0.6, gap: 0.3, fall: 0.25 }];
/** A winter roof's snow: the palette's two whitest shades, flecked. */
const SNOW = 'lav 0 .1/.1, ~gry 0 .1/.1 *.49';

/**
 * Records painted by kind, archive by archive: each record a kind, its shades by part (procRamps.js shadeSpec rules,
 * so each part is drawn in the original's proportions) and the kind's options.
 */
const RECORDS = {
  // the desert's walls: small courses of brick in a render, a band of render or a kilim's diamonds across them
  6: [
    ['kilim', { ground: 'snd 2.4 .2/2.1', fill: 'tea 11.3 .3/1.1, ~blu 11.7 .8/1 *.22, ~lav 9.4 .3/1.8 *.11, ~gry 11.4 2.3/.2 *.09', edge: 'pch 2.1 .5/.4 *.58, mau 2.6 .3/3.3 *.42' }],
    ['courses', { brick: 'snd 3.1 .5/1.3', mortar: 'pch 1.7 .3/.5', band: 'snd 8.7 1.8/.2' }, { bands: [[0, 20], [50, 56], [108, 120], [124, 128]] }],
    ['courses', { brick: 'snd 3.3 .6/1.1', mortar: 'pch 1.9 .4/.4' }],
    ['courses', { band: 'snd 11.5 1.4/.4 *.97, pch 13 .3/.3 *.03' }, { bands: [[0, 8], [8, 18, 0.4], [18, 72], [72, 78, 0.4], [78, 128]] }],
    ['courses', { brick: 'snd 3.1 .5/1.3', mortar: 'pch 1.7 .3/.5', band: 'snd 11.7 3.5/.2', trim: 'tea 11.6 .9/.6, ~blu 14.5 1.3/.2 *.08, ~gry 10.5 .2/1.6 *.08' }, { bands: [[0, 2], [2, 19, 0, 'trim'], [19, 30], [50, 56], [108, 120], [124, 128]] }],
  ],
  // the roofs of every climate: earth, straw, sod, clay tiles, wooden shingles and slates
  69: [
    ['earth', { earth: 'snd 9.5 1.8/.3' }],
    ['earth', { earth: 'snd 11.8 1.1/.5', patch: 'pch 14.5 3.1/.2, ~rbr 10 .2/.2 *.08' }, { patches: 0.46, size: 3 }],
    ['earth', { earth: 'snd 2.7 .4/1.1', patch: 'pch 2.2 .5/.7, ~mau 3.4 .5/.9 *.12' }, { patches: 0.27, size: 1 }],
    ['straw', { straw: 'snd 8 2.4/.9' }],
  ],
  169: [['straw', { straw: 'snd 8 2.4/.9' }], SOD, TILES, SHINGLES],
  369: [['straw', { straw: 'snd 9.5 1.5/1.2' }], SOD, TILES, SHINGLES],
  469: [SOD, ['straw', { straw: 'snd 9.5 1.5/1.2' }], ['tabs', { tab: 'gry 9.6 1.5/2 *.86, lav 11.5 .2/2.3 *.14', gap: 'org 9.1 .2/.7 *.65, tea 13.9 .2/.4 *.35' }, { gap: 0.4, round: 0.3 }], SHINGLES],
  // the doors of every climate: boards, rails and braces, iron straps, a barred window, a copper-clad or iron door
  74: [
    ['door', { wood: 'snd 8.9 2.2/1.9 *.69, pch 13.6 5/.7 *.19, rbr 14.1 2.5/.8 *.05, org 9.3 .2/2.7 *.04, org 5.1 5/1.1 *.03', metal: 'gry 13.7 3.3/.2 *.43, lav 14.6 4.9/.2 *.37, tea 13.7 .8/.6 *.12, blu 13.8 .2/1 *.08' }, { rails: [[0, 5]], stiles: 6, latch: 0.55 }],
    ['door', { wood: 'snd 8.1 1.9/2.6 *.72, pch 14.5 5/.3 *.15, rbr 12.1 1.2/3 *.05, org 9.3 .2/2.4 *.05, org 4 3.3/1.4 *.02', metal: 'gry 13 3.5/1.7 *.46, lav 14.7 2.1/.2 *.38, tea 13.6 .4/.3 *.09, blu 14.3 .3/.4 *.07' }, { rails: [[0, 5], [0.47, 7], [0.94, 7]], brace: 'xlow', stiles: 5, straps: [0.5] }],
    ['door', { wood: 'snd 8.3 2.5/2.1 *.5, pch 7.8 .8/2.1 *.4, org 15 .7/.2 *.08, org 8 3.3/.2 *.02', panel: 'rbr 7.3 .2/4.2', metal: 'gry 13.6 2.9/.3 *.55, lav 13.9 1.8/.8 *.33, tea 15 .5/.2 *.1, blu 14.5 .2/.8 *.02' }, { rails: [[0, 5]], stiles: 6, grille: [0.3, 0.07, 0.7, 0.18], panel: [0.2, 0.25, 0.8, 0.92], straps: [0.5], pitch: 3 }],
    ['clad', { copper: 'fir 11 5/5 *.63, org 2.4 4.7/2.3 *.33, ylw 7.9 .8/5 *.03', wood: 'rbr 6.1 .7/5 *.51, pch 2.3 1.2/5 *.32, snd 4.8 5/5 *.16', dark: 'red 12.2 5/1 *.73, org 15 1.1/.2 *.21, gry 10.8 1.8/1.8 *.06' }],
  ],
  174: [
    ['door', { wood: 'snd 11.2 .8/5 *.44, org 9.9 4.3/1.2 *.27, pch 13.2 .2/1.6 *.25, rbr 12.9 .8/.6 *.03', metal: 'gry 15 2/.2 *.3, lav 13.1 3.9/2.4 *.26, tea 14.8 1.4/.2 *.23, blu 14.6 1.1/.3 *.2' }, { straps: [0.12, 0.5, 0.88], strapLen: 0.7, stiles: 4, handle: 0.55 }],
    ['door', { wood: 'snd 13.6 2.3/1.3 *.5, pch 13.2 .2/1.4 *.26, org 10.3 5/1.4 *.24', metal: 'gry 15 3/.2 *.37, lav 11.9 1.1/1.5 *.28, blu 15 1.3/.2 *.18, tea 14.1 .5/1.7 *.17' }, { straps: [0.15, 0.85], strapLen: 0.7, stiles: 4, handle: 0.55 }],
    ['door', { wood: 'snd 14.6 2.7/5 *.4, org 10.9 5/1.6 *.34, pch 13.4 .5/2.3 *.2, rbr 12.6 .6/1.4 *.04, grs 14.5 .2/.6 *.03', metal: 'blu 14.8 1.5/.3 *.32, tea 10.4 .2/4.9 *.28, lav 7.2 1.2/5 *.25, gry 15 1.2/.2 *.15' }, { lattice: [4, 7] }],
    ['iron', { metal: 'tea 15 .7/.2 *.37, gry 15 .8/.2 *.26, lav 14.4 .8/.6 *.15, blu 14.7 1/1.1 *.09, mau 14.7 .3/.4 *.08, grs 14.7 .2/5 *.06', dark: 'org 8.1 5/1.5 *.7, rbr 12.8 .6/.7 *.17, snd 14.6 .2/.4 *.05, pch 15 .2/.2 *.05, red 13.7 .4/.2 *.04' }, { panels: [2, 3], rim: 6 }],
  ],
  374: [
    ['door', { wood: 'snd 13 2/2.6 *.56, pch 13.4 .5/1.5 *.27, org 9 .6/2.2 *.14, red 14 .2/.2 *.03', metal: 'lav 8.3 4.5/5 *.65, gry 15 5/.2 *.2, tea 12.5 .9/.9 *.08, blu 14 .5/1.3 *.07' }, { rails: [[0.02, 7], [0.92, 7]], brace: 'z', braceW: 7, straps: [0.05, 0.95], handle: 0.55 }],
    ['door', { wood: 'snd 13.1 1.8/1.6 *.57, pch 13.4 .5/1.6 *.29, org 9 .7/2 *.12, red 14 .2/.2 *.02', metal: 'lav 9.2 5/5 *.66, gry 12.6 3.8/.2 *.2, tea 12.7 1.3/.6 *.08, blu 14.8 1.7/.2 *.06' }, { rails: [[0.02, 7], [0.92, 7]], straps: [0.05, 0.95], latch: 0.55 }],
    ['door', { wood: 'rbr 10.2 .2/1.8 *.43, pch 13.8 2.6/.3 *.35, org 15 5/.2 *.11, snd 14.8 5/5 *.1', metal: 'lav 12.3 4.6/3.4 *.51, gry 12.8 1.5/1.2 *.25, blu 14.8 1.4/.2 *.12, tea 15 1.8/.2 *.12' }, { rails: [[0.02, 7], [0.92, 7]], grille: [0.25, 0.16, 0.75, 0.28], pitch: 3, straps: [0.05, 0.95], handle: 0.6 }],
    ['door', { wood: 'rbr 10.2 .2/1.8 *.44, pch 13.8 2.3/.2 *.35, snd 15 2.4/.2 *.15, org 9.5 .3/1 *.06', metal: 'lav 9.7 5/3.3 *.49, blu 9.6 .9/3.7 *.27, gry 12.7 1.7/.2 *.18, tea 12.2 .6/1.5 *.05' }, { rails: [[0.02, 7], [0.92, 7]], straps: [0.05, 0.95], plate: [0.5, 0.42] }],
  ],
  474: [
    ['door', { wood: 'gry 13 1.8/1.5 *.43, org 10 1.4/2.5 *.23, snd 13.4 .6/.3 *.17, pch 15 .5/.2 *.1, mau 10.4 .2/5 *.04, sag 12.9 .4/.5 *.02', metal: 'lav 14.6 1.5/.2 *.62, tea 13.7 .6/.8 *.24, blu 13.5 .9/.2 *.13' }, { rails: [[0.02, 7], [0.92, 7]], brace: 'x', braceW: 7, handle: 0.55 }],
    ['door', { wood: 'gry 13.6 1.9/.8 *.46, org 10.5 1.6/2.1 *.23, snd 12.6 .3/.6 *.18, pch 14.7 .3/.5 *.13', metal: 'lav 14.6 1.3/.2 *.8, tea 14.6 .7/.2 *.11, blu 11.6 1.1/2.8 *.09' }, { rails: [[0.02, 6], [0.5, 6], [0.93, 6]], straps: [0.53], strapLen: 0.4, handle: 0.6 }],
    ['door', { wood: 'snd 13.7 2/4 *.45, pch 12.6 .2/1.6 *.27, org 10.5 1.4/1.9 *.25, sag 14.5 .8/.4 *.03', metal: 'gry 15 1.3/.2 *.39, lav 13.7 2.6/.2 *.29, tea 14.6 .8/.2 *.2, blu 12.5 1.9/5 *.13' }, { rails: [[0.02, 6], [0.93, 6]], straps: [0.6], latch: 0.6 }],
    ['door', { wood: 'snd 14.8 2.7/.3 *.43, org 14.7 5/5 *.32, pch 12.6 .2/1.7 *.25', metal: 'gry 15 2/.2 *.33, blu 12.4 .2/1.1 *.24, tea 14.8 1.2/.3 *.23, lav 13.6 2.7/.2 *.19' }, { rails: [[0.02, 6], [0.93, 6]], grille: [0.25, 0.1, 0.75, 0.3], arch: true, straps: [0.6], strapLen: 0.4, handle: 0.6 }],
  ],
};
// the dungeon doors and their arch share the climates' kinds
RECORDS[56] = [
  ['archway', { stone: 'lav 13.5 5/1 *.55, gry 11.9 2.7/1.4 *.43, blu 15 .2/.2 *.02', dark: 'org 13.7 3.1/.2' }],
  RECORDS[74][3],
  RECORDS[474][3],
  ['iron', { metal: 'lav 14.3 1.1/.2 *.79, gry 13.7 1/.4 *.21', dark: 'org 10.9 5/1.3 *.85, rbr 13.7 .5/.3 *.15' }, { bar: 0.3, handle: 0.55 }],
  ['door', { wood: 'snd 11.5 1.4/3.2 *.53, pch 14.9 4.9/.2 *.47', metal: 'gry 9.2 .8/3 *.89, lav 11.5 .2/1.5 *.12' }, { rails: [[0, 4], [0.47, 6], [0.94, 6]], brace: 'xlow', stiles: 4, straps: [0.5], strapLen: 0.5 }],
  ['clad', { copper: 'org 2.6 5/2.6 *.53, fir 14.7 2.9/.3 *.42, ylw 8 .2/2 *.05', wood: 'rbr 5.4 .2/5 *.58, pch 10.9 4.5/1.6 *.29, snd 11.5 4.2/.2 *.07, mau 9.4 1.4/.9 *.06', dark: 'red 12.8 5/.2 *.92, org 14.7 1.1/.3 *.08' }, { beamW: 7 }],
  ['door', { wood: 'snd 15 1.5/.2 *.33, pch 14.6 1.2/.2 *.25, rbr 10.5 .2/1.8 *.17, org 9.8 1.3/1.1 *.13, red 13.3 .4/.5 *.08, ylw 14.7 .2/.2 *.05', metal: 'gry 10.3 1.1/2.2 *.75, lav 13.8 .5/.2 *.22, blu 15 .2/.2 *.02' }, { rails: [[0.02, 5], [0.93, 5]], grille: [0.18, 0.32, 0.82, 0.44], pitch: 6, straps: [0.15, 0.85], strapLen: 0.4 }],
];
RECORDS[56][7] = RECORDS[56][3];

// the dungeons' three sets in each climate: cobbles, flagstones, coursed blocks and slabs, some framed in wood
const SLAB = { grey: 'lav 12.6 1.7/.2 *.66, gry 12.6 1.9/.2 *.18, blu 13.5 .2/.6 *.12, tea 15 .5/.2 *.04', dark: 'org 8.3 .8/.4' };
const DARK_BLOCKS = ['dungeon', { grey: 'gry 11.4 .2/1.1 *.83, lav 11.5 .2/.3 *.17', dark: 'org 8.6 1.5/.2' }, { lay: 'blocks', rows: 4, widths: [14, 34], gap: 1.6 }];
const PANELS = ['dungeon', { grey: 'snd 12 1.4/1.1 *.9, pch 13.5 .5/5 *.06, org 10.5 3.8/.2 *.04', wood: 'pch 15 .8/.2 *.57, snd 14.8 3.3/.2 *.43' }, { lay: 'earth', frame: 4, cross: true }];
const BANDED = ['dungeon', { grey: 'lav 12.5 1.3/.3 *.66, gry 14 3.4/.2 *.2, blu 13.9 .2/.6 *.14', wood: 'pch 12.7 2.8/.8 *.38, rbr 10.7 .5/.6 *.23, org 8.1 .5/.7 *.15, lav 15 .6/.2 *.09, snd 14 .2/.4 *.06, gry 14 .2/.2 *.04' }, { lay: 'slab', bands: 4 }];
Object.assign(RECORDS, {
  22: [
    ['dungeon', { warm: 'snd 10.1 1.5/4.9 *.79, pch 13.1 .3/1 *.21', dark: 'org 8.4 .2/2.5' }, { lay: 'cobbles', stones: ['warm'], cx: 5, cy: 3, gap: 1.8 }],
    ['dungeon', { warm: 'snd 10.1 1.6/3 *.81, pch 13 .3/1.1 *.19', dark: 'org 8.5 .2/3.1' }, { lay: 'cobbles', stones: ['warm'], cx: 5, cy: 3, gap: 1.8 }],
    ['dungeon', { earth: 'snd 10.6 1/1', patch: 'pch 13.6 3.7/.2' }, { lay: 'earth', stones: ['earth'], patches: [['patch', 0.4, 3]] }],
    ['dungeon', { grey: 'lav 12.5 1.4/.3 *.7, gry 11.8 .8/.6 *.16, blu 14.4 .2/.2 *.14', dark: 'org 10 5/1' }, { lay: 'slab', spots: 0.1 }],
    ['dungeon', { grey: 'lav 12.5 1.9/.3 *.79, tea 13.8 .2/.4 *.14, gry 11.6 2.1/.2 *.07', warm: 'snd 11.3 1.7/2.4', dark: 'org 8.1 5/2.2' }, { lay: 'blocks', stones: ['grey', 'warm', 'grey', 'grey'], rows: 2, widths: [20, 34], gap: 1.6 }],
  ],
  23: [
    ['dungeon', { grey: 'gry 9.9 1.6/2.8 *.73, lav 11.5 .2/2.1 *.17, tea 14.1 .2/4.5 *.1', warm: 'snd 9.9 1.2/4.4 *.54, pch 12.6 .2/5 *.46', dark: 'org 10.3 5/1.4', moss: 'ylw 10.8 1.6/2.1' }, { lay: 'cobbles', stones: ['grey', 'warm'], cx: 4, cy: 2, gap: 2.4, moss: 0.32, mossSize: 4 }],
    ['dungeon', { grey: 'gry 10 2.2/4.8 *.53, lav 11.5 .2/2.2 *.29, tea 13.8 .2/2.9 *.18', warm: 'snd 9.7 1.1/4.6 *.62, pch 12.6 .2/5 *.38', dark: 'org 10.5 5/1.3', moss: 'ylw 10.8 1.4/1.7' }, { lay: 'cobbles', stones: ['grey', 'warm'], cx: 4, cy: 2, gap: 2.4, moss: 0.4, mossSize: 4 }],
    ['dungeon', { warm: 'pch 7.4 .7/5 *.63, snd 10.9 1.1/2.7 *.29, org 3 .5/5 *.08', grey: 'gry 10.2 1/1.8 *.74, lav 13.9 .4/.5 *.14, mau 15 .6/.2 *.12', dark: '=grey' }, { lay: 'blocks', stones: ['warm', 'warm', 'warm', 'grey'], rows: 5, widths: [10, 22], bond: 'random', gap: 1.4 }],
    PANELS,
    ['dungeon', { grey: 'gry 10.5 1.3/.3 *.91, lav 11.5 .2/2.2 *.09', dark: '=grey' }, { lay: 'blocks', rows: 2, widths: [16, 30] }],
  ],
  24: [
    ['dungeon', { warm: 'snd 10.9 1/1.3 *.89, pch 12.7 .4/.8 *.11', dark: '=warm' }, { lay: 'blocks', stones: ['warm'], rows: 2, widths: [18, 34] }],
    ['dungeon', { warm: 'snd 10.8 1/1.5 *.92, pch 12.6 .4/1 *.08', dark: '=warm' }, { lay: 'blocks', stones: ['warm'], rows: 2, widths: [18, 34] }],
    ['dungeon', { grey: 'lav 12.6 1.5/.2 *.65, gry 11.7 1.3/4.5 *.18, tea 14 .5/3.3 *.1, blu 14.5 .8/.3 *.07', warm: 'snd 12.6 1.4/.5', dark: 'org 8.1 5/2.2' }, { lay: 'flags', stones: ['grey', 'grey', 'grey', 'warm'], gap: 1.5 }],
    ['dungeon', { grey: 'lav 12.7 1.5/.2 *.68, gry 12.6 2.1/.2 *.18, blu 13.6 .2/.7 *.14', wood: 'snd 12.7 1.3/.6 *.69, pch 12.5 .2/.6 *.31', dark: 'org 9.4 .5/.4' }, { lay: 'slab', frame: 6, spots: 0.05 }],
    BANDED,
  ],
  122: [
    ['dungeon', { grey: 'gry 10.3 2.2/1.6 *.57, lav 15 1.8/.2 *.32, tea 13.6 .2/.9 *.11', warm: 'snd 10.2 1.3/5 *.67, pch 15 .8/.2 *.33', dark: 'org 8.1 5/1.7', moss: 'grs 4.2 .6/5 *.53, sag 8.5 1.6/.3 *.47' }, { lay: 'cobbles', stones: ['grey', 'grey', 'grey', 'grey', 'warm'], cx: 6, cy: 3, gap: 2, moss: 0.1, mossSize: 1.5 }],
    ['dungeon', { grey: 'gry 9.6 2.9/5 *.69, lav 11.9 .4/5 *.22, tea 13.7 .2/.6 *.09', warm: 'snd 15 4.6/.2 *.69, pch 15 1/.2 *.31', dark: 'org 9 1.1/.8', moss: 'grs 3.3 .2/5 *.66, sag 6.9 1.3/.4 *.34' }, { lay: 'cobbles', stones: ['grey', 'grey', 'grey', 'grey', 'warm'], cx: 6, cy: 3, gap: 2, moss: 0.1, mossSize: 1.5 }],
    ['dungeon', { warm: 'snd 9.5 1.3/.3 *.94, pch 12.5 .2/1.5 *.06', dark: '=warm' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [14, 30] }],
    ['dungeon', { grey: 'gry 11.3 1.7/1.5 *.93, lav 11.2 .2/4.5 *.07', wood: 'pch 13.6 1.3/.2 *.74, snd 15 2.2/.2 *.19, rbr 12.4 .2/1 *.07', dark: 'org 10.7 4.6/.2' }, { lay: 'slab', frame: 5, spots: 0.05 }],
    ['dungeon', SLAB, { lay: 'slab', spots: 0.06 }],
    ['dungeon', SLAB, { lay: 'slab', spots: 0.06 }],
  ],
  123: [
    ['dungeon', { grey: 'lav 8.5 .3/2.5 *.57, gry 14.6 2.9/.2 *.35, blu 15 .6/.2 *.04, mau 14.6 .2/.4 *.03', moss: 'sag 10.5 2/.2 *.93, grs 6.5 .3/4.5 *.07', dark: 'org 12 5/.3' }, { lay: 'blocks', rows: 2, widths: [16, 26], moss: 0.19, mossSize: 2.5 }],
    ['dungeon', { grey: 'lav 9.4 .2/2.3 *.46, gry 14.5 3.6/.2 *.44, blu 15 1.8/.2 *.06, mau 14.6 .2/.4 *.04', moss: 'sag 9.7 1.4/.3 *.92, grs 9.6 1.5/.2 *.08', dark: 'org 12 5/.3' }, { lay: 'blocks', rows: 2, widths: [16, 26], moss: 0.28, mossSize: 2.5 }],
    ['dungeon', { warm: 'snd 10.1 2.7/.8 *.97, pch 13.5 .5/.5 *.03', grey: 'lav 11.2 .6/2.9 *.51, gry 12.7 1.4/.6 *.32, blu 15 .4/.2 *.09, mau 7.6 1.1/.2 *.08' }, { lay: 'flags', stones: ['warm'], cx: 4, cy: 4, gap: 1.6, joint: 'grey' }],
    ['dungeon', { grey: 'gry 10.5 1.2/.3 *.96, lav 12 .2/.2 *.04', dark: '=grey' }, { lay: 'blocks', rows: 4, widths: [18, 32], toneVar: 0.3 }],
    ['dungeon', { grey: 'gry 10.7 2.5/.2 *.48, lav 12 .4/5 *.42, tea 14.5 .4/1.2 *.1', warm: 'snd 10.9 3.6/5', dark: 'org 9.1 .5/.5' }, { lay: 'cobbles', cx: 6, cy: 2, gap: 1.6, patches: [['warm', 0.44, 2]] }],
  ],
  124: [
    ['dungeon', { grey: 'gry 12 3.1/1.3 *.61, lav 11.4 .2/2.6 *.29, blu 13.2 .3/1.7 *.05, tea 15 .8/.2 *.04', dark: 'org 8.1 5/2', moss: 'grs 12.7 2.9/.2' }, { lay: 'cobbles', cx: 6, cy: 3, gap: 1.8, moss: 0.15, mossSize: 2 }],
    ['dungeon', { grey: 'gry 11.8 2.7/1.4 *.68, lav 11.7 .4/3.8 *.28, tea 14.7 .3/.5 *.04', dark: 'org 8.1 .2/.4', moss: 'grs 12.2 2.7/1.2' }, { lay: 'cobbles', cx: 6, cy: 3, gap: 1.6, moss: 0.12, mossSize: 2 }],
    ['dungeon', { warm: 'pch 7.2 .2/3.8 *.77, snd 13.7 .7/.5 *.14, org 3 .4/5 *.09', grey: 'gry 10.7 1.1/1.6 *.73, mau 15 .2/.2 *.14, lav 14.6 .9/.2 *.13', dark: '=grey' }, { lay: 'blocks', stones: ['warm', 'warm', 'warm', 'warm', 'warm', 'grey'], rows: 4, widths: [14, 26], bond: 'random', gap: 1.4 }],
    ['dungeon', { grey: 'gry 9.4 .3/1.4 *.97, lav 11.9 .4/.5 *.03', dark: '=grey', wood: 'snd 13.8 .2/1.8 *.58, pch 13.1 1/.4 *.36, rbr 12 .2/.2 *.06' }, { lay: 'blocks', rows: 4, widths: [16, 28], frame: 5 }],
    ['dungeon', { grey: 'gry 10.7 2.5/.2 *.48, lav 12 .4/5 *.42, tea 14.5 .4/1.2 *.1', green: 'sag 10.9 3.6/5', dark: 'org 9.1 .5/.5' }, { lay: 'cobbles', stones: ['grey', 'green'], cx: 6, cy: 2, gap: 1.6 }],
  ],
  322: [
    ['dungeon', { grey: 'gry 10.7 2.5/.2 *.5, lav 12 .4/5 *.4, tea 14.4 .3/.8 *.1', warm: 'snd 10.4 3.2/5', dark: 'org 9.3 .6/.4', moss: 'sag 10.6 1.4/.2 *.91, grs 12.5 .6/.6 *.09' }, { lay: 'cobbles', cx: 6, cy: 2, gap: 1.6, patches: [['warm', 0.42, 2]], moss: 0.05, mossSize: 1.5 }],
    ['dungeon', { grey: 'gry 10.7 2.5/.2 *.48, lav 12 .4/5 *.42, tea 14.5 .4/1.2 *.1', warm: 'snd 10.9 3.6/5', dark: 'org 9.1 .5/.5' }, { lay: 'cobbles', cx: 6, cy: 2, gap: 1.6, patches: [['warm', 0.44, 2]] }],
    ['dungeon', { grey: 'lav 12.5 1.7/.3 *.66, gry 11.4 .9/3.3 *.18, blu 13.5 .2/.6 *.11, tea 15 1.5/.2 *.04', dark: 'org 8.1 5/2' }, { lay: 'flags', gap: 1.6 }],
    ['dungeon', { grey: 'org 8.1 .2/.4 *.48, blu 14.6 .2/.4 *.33, tea 13.9 .2/.6 *.12, lav 15 2.3/.2 *.07', wood: 'rbr 13.5 1.5/.2 *.48, red 13.5 .4/.3 *.16, tea 14.4 .4/.8 *.15, snd 13.9 .2/1.4 *.11, pch 14.5 .8/.7 *.1' }, { lay: 'slab', frame: 4, cross: true }],
    BANDED,
  ],
  323: [
    ['dungeon', { grey: 'lav 9.5 2/1.4 *.64, gry 8.9 1/1.6 *.36', dark: '=grey', moss: 'ylw 8.2 .8/3.6' }, { lay: 'blocks', rows: 3, widths: [14, 24], drips: 6 }],
    ['dungeon', { grey: 'lav 9.8 3.3/1.2 *.65, gry 9.2 2.8/1.6 *.35', dark: '=grey', moss: 'ylw 8.2 .8/3.6' }, { lay: 'blocks', rows: 3, widths: [14, 24], drips: 4 }],
    DARK_BLOCKS,
    ['dungeon', { grey: 'lav 12.5 1.4/.3 *.65, blu 14.3 .4/.3 *.12, gry 12.3 1.5/.4 *.12, org 8.1 5/1.4 *.07, tea 13.7 .2/.6 *.04', wood: 'snd 15 1.5/.2 *.45, pch 15 .8/.2 *.38, tea 14 .2/.2 *.06, lav 12.4 .2/1.6 *.04, gry 15 .2/.2 *.04, org 8.6 1.1/.2 *.03' }, { lay: 'slab', frame: 4, cross: true }],
    ['dungeon', { grey: 'gry 9.9 3.2/3.8 *.75, lav 12 1.9/.3 *.25', warm: 'snd 10.7 4/1', dark: '=grey' }, { lay: 'cobbles', stones: ['grey', 'grey', 'grey', 'grey', 'grey', 'grey', 'grey', 'grey', 'warm'], cx: 6, cy: 2, gap: 1.4 }],
  ],
  324: [
    ['dungeon', { grey: 'gry 9.8 1.4/4.1 *.51, lav 9.5 1.4/2.3 *.44, mau 14.7 .2/.2 *.05', dark: 'org 8.7 .5/2.3' }, { lay: 'blocks', rows: 4, widths: [8, 14] }],
    ['dungeon', { grey: 'gry 9.3 1.2/5 *.52, lav 9.2 1.3/3.2 *.43, mau 15 .2/.2 *.05', dark: 'org 8.4 .3/2.3' }, { lay: 'blocks', rows: 4, widths: [8, 14] }],
    ['dungeon', { grey: 'lav 8.5 1.2/.3 *.5, gry 10.9 .8/1.9 *.5', warm: 'snd 9.5 2.4/.2 *.97, fir 7.5 1.7/.2 *.03' }, { lay: 'flags', gap: 1.2, joint: 'warm' }],
    ['dungeon', { grey: 'lav 11.3 1.3/1.8 *.76, gry 11.7 1.7/.2 *.12, blu 14.7 .8/.2 *.06, tea 13.7 .2/.5 *.06', dark: 'org 10.6 5/1.2', wood: 'snd 12.5 3.2/.3 *.58, pch 14.6 2.4/.2 *.42' }, { lay: 'blocks', rows: 4, widths: [10, 16], gap: 1.4, posts: [0, 30] }],
    ['dungeon', { grey: 'gry 9.4 1.3/3 *.68, lav 14.6 2.1/.3 *.21, tea 13.6 .2/.9 *.11', warm: 'snd 7.4 .2/4.8 *.74, pch 15 .8/.2 *.26', dark: 'org 8.1 5/1.7' }, { lay: 'cobbles', stones: ['grey', 'grey', 'grey', 'warm'], cx: 5, cy: 2, gap: 2 }],
  ],
  422: [
    ['dungeon', { grey: 'lav 11.4 .2/2.6 *.51, gry 12.7 2.9/.2 *.33, blu 13.2 .3/1.7 *.09, tea 15 .8/.2 *.08', warm: 'snd 12 3.1/1.3', dark: 'org 8.1 5/2' }, { lay: 'cobbles', stones: ['grey', 'warm'], cx: 5, cy: 3, gap: 1.8 }],
    ['dungeon', { grey: 'lav 11.7 .4/3.8 *.64, gry 12.2 2.7/1.2 *.29, tea 14.7 .3/.5 *.07', warm: 'snd 11.8 2.7/1.4', dark: 'org 8.1 .2/.4' }, { lay: 'cobbles', stones: ['grey', 'warm', 'warm'], cx: 5, cy: 3, gap: 1.6 }],
    DARK_BLOCKS,
    ['dungeon', { warm: 'snd 15 2.7/.2 *.71, pch 12.5 .2/2.3 *.29', dark: 'org 8.9 .5/1.8', wood: 'pch 15 1.1/.2 *.49, snd 13.2 .8/1.7 *.48, org 8.1 5/.2 *.03' }, { lay: 'cobbles', stones: ['warm'], cx: 4, cy: 4, gap: 2.4, frame: 6 }],
    ['dungeon', SLAB, { lay: 'slab', spots: 0.06 }],
  ],
  423: [
    ['dungeon', { warm: 'snd 9.5 1.5/.3 *.91, pch 13 .3/5 *.09', grey: 'gry 10.7 1.6/.2 *.92, lav 11.9 .4/.5 *.08', dark: '=warm' }, { lay: 'blocks', stones: ['warm', 'warm', 'warm', 'grey'], rows: 2, widths: [16, 26] }],
    ['dungeon', { warm: 'snd 9.5 1.4/.3 *.94, pch 13.5 .6/1 *.06', grey: 'gry 9.3 .2/1.4 *.94, lav 12.3 .6/.3 *.06', dark: '=warm' }, { lay: 'blocks', stones: ['warm', 'warm', 'grey'], rows: 2, widths: [16, 26] }],
    ['dungeon', { grey: 'gry 11 1.7/1.4 *.97, lav 11.1 .2/1.5 *.03', warm: 'snd 12.7 .8/1 *.65, pch 13.5 .4/2.4 *.35' }, { lay: 'slab', patches: [['warm', 0.07, 2]] }],
    PANELS,
    ['dungeon', { warm: 'snd 12 1.2/.9', grey: 'lav 12 .2/.5 *.9, tea 15 .2/.2 *.1', dark: 'org 8.3 .8/.4' }, { lay: 'earth', stones: ['warm'], streaks: true, patches: [['grey', 0.35, 2], ['dark', 0.06, 1]] }],
  ],
  424: [
    ['dungeon', { grey: 'gry 9.5 3/4.6 *.7, lav 14.7 1.9/.2 *.14, mau 4.9 2.2/4.7 *.11, tea 13.7 .3/1.2 *.05', warm: 'snd 11.1 3.1/5 *.81, pch 13.5 .8/5 *.19', dark: 'org 8.5 .3/1.7', moss: 'sag 9.3 1.4/5 *.81, grs 12.7 .7/1.2 *.19' }, { lay: 'cobbles', stones: ['grey', 'grey', 'grey', 'grey', 'warm'], cx: 6, cy: 3, gap: 1.8, moss: 0.2, mossSize: 2 }],
    ['dungeon', { grey: 'gry 11.9 5/5 *.82, mau 3.2 1.5/5 *.11, lav 11.3 .2/2.1 *.07', warm: 'snd 15 5/.2 *.73, pch 15 1.9/.2 *.27', dark: 'org 10 1.3/.8', moss: 'sag 8.9 1/4.2 *.74, grs 12.3 .4/1.6 *.26' }, { lay: 'cobbles', stones: ['grey', 'grey', 'grey', 'grey', 'warm'], cx: 6, cy: 3, gap: 1.8, moss: 0.15, mossSize: 2 }],
    ['dungeon', { grey: 'gry 9.6 1.2/1.6 *.88, lav 12 .4/.5 *.06, tea 14 .2/.2 *.06', dark: 'org 10 5/1.1' }, { lay: 'blocks', rows: 3, widths: [16, 30], bond: 'random' }],
    ['dungeon', { grey: 'gry 10.8 1.6/2 *.71, mau 10.2 2.7/5 *.15, lav 14.5 .9/.3 *.14', dark: 'org 13.7 3.1/.2', wood: 'rbr 12.5 1.7/.2 *.46, snd 14.8 .5/.5 *.22, red 13.8 .4/.3 *.19, pch 14.6 .9/.2 *.07, org 8.5 .3/.2 *.06' }, { lay: 'cobbles', cx: 4, cy: 4, gap: 3.5, frame: 7 }],
    ['dungeon', { grey: 'gry 9.3 .2/2.8 *.76, lav 11.5 .2/2.1 *.15, tea 14.1 .2/4.5 *.09', warm: 'snd 9.9 1.4/3.2 *.75, pch 12.6 .2/5 *.25', dark: 'org 10.3 5/1.4' }, { lay: 'cobbles', stones: ['grey', 'warm', 'warm'], cx: 4, cy: 2, gap: 2.4 }],
  ],
});
// the crypts' set in each climate, which the Forge's caves and mines wear: blocks stained grey, slabs, earth and
// flagstones; cobbles, rough rock and blocks framed in wood; mossy cobbles, slate tiles and cracked clay. A null is a
// record whose original is another record's, texel for texel: it is that record's picture (SAME).
Object.assign(RECORDS, {
  20: [
    ['dungeon', { warm: 'snd 9 1.2/2.4 *.98, pch 12.6 .2/1.3 *.02', grey: 'gry 13.6 3.7/.8 *.61, lav 10.4 .2/2.2 *.26, blu 14.8 .4/.3 *.08, tea 14.1 .2/1.3 *.05', dark: '=grey' }, { lay: 'blocks', stones: ['warm'], rows: 2, widths: [14, 26], patches: [['grey', 0.3, 3]] }],
    ['dungeon', { warm: 'snd 10.2 2/1.9', grey: 'gry 12 1.7/.7 *.48, lav 10.3 .2/1.3 *.35, tea 14 .2/.2 *.09, blu 14.5 .2/1.2 *.05, org 8.6 .7/.7 *.02', dark: '=grey' }, { lay: 'blocks', stones: ['warm'], rows: 2, widths: [14, 26], patches: [['grey', 0.42, 3]] }],
    ['dungeon', { grey: 'lav 12.7 2.1/.2 *.71, gry 12 1.9/1.2 *.18, blu 14.4 .2/.2 *.1, tea 13.8 .2/.5 *.01', dark: 'org 9.9 5/.8' }, { lay: 'flags', cx: 2, cy: 2, jitter: 0, warp: 0, gap: 1.6, lip: 1.5 }],
    ['dungeon', { earth: 'pch 9.1 .9/.9', dark: 'rbr 9.9 .2/.5' }, { lay: 'flags', stones: ['earth'], cx: 1, cy: 1, jitter: 0, warp: 0, gap: 1 }],
    ['dungeon', { warm: 'snd 9.9 1.6/.3 *.91, pch 12.6 .2/5 *.09', dark: '=warm' }, { lay: 'blocks', stones: ['warm'], rows: 2, widths: [16, 34] }],
  ],
  120: [
    null,
    ['dungeon', { grey: 'gry 9.3 .2/2.3 *.78, lav 11.5 .2/2.2 *.14, tea 13.8 .2/2.9 *.09', warm: 'snd 9.8 1.4/4.4 *.72, pch 12.6 .2/5 *.28', dark: 'org 10.5 5/1.3' }, { lay: 'cobbles', stones: ['grey', 'warm', 'warm'], cx: 4, cy: 2, gap: 2.4 }],
    null,
    ['dungeon', { warm: 'snd 8.4 .3/1.4 *.86, pch 12.5 .3/1.2 *.14', dark: '=warm', wood: 'pch 13.4 1/.2 *.92, snd 9.2 .2/2.6 *.07, rbr 10.5 .3/.3 *.01' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [16, 40], bond: 'random', frame: 5 }],
    ['dungeon', { grey: 'lav 12.5 1.6/.3 *.66, gry 12.7 1.3/.2 *.18, blu 13.9 .2/.9 *.16', wood: 'pch 13.5 1.2/.3 *.54, snd 9.7 .4/.8 *.46', dark: 'org 8.1 5/1.8' }, { lay: 'slab', bands: 4, rim: 1.5 }],
  ],
  320: [
    ['dungeon', { grey: 'gry 11.8 2.7/1.5 *.66, lav 11.7 .4/3.8 *.28, tea 14.4 .2/1.6 *.04, blu 13.1 .2/1.7 *.01', warm: 'snd 12.4 2.5/1.1 *.97, pch 15 .6/.2 *.03', dark: 'org 8.5 .4/.2', moss: 'grs 8.4 1.1/3.7 *.65, sag 10.6 1.4/1.2 *.35' }, { lay: 'cobbles', cx: 6, cy: 3, gap: 1.4, patches: [['warm', 0.11, 1.5]], moss: 0.1, mossSize: 2 }],
    ['dungeon', { grey: 'gry 11.8 2.7/1.4 *.67, lav 11.7 .4/3.8 *.28, tea 14.7 .3/.5 *.04, blu 12.9 .2/2.2 *.01', warm: 'snd 12.2 2.7/1.2', dark: 'org 8.1 .2/.4' }, { lay: 'cobbles', cx: 6, cy: 3, gap: 1.4, patches: [['warm', 0.12, 1.5]] }],
    ['dungeon', { grey: 'lav 12.3 .5/.8 *.67, gry 13 .2/.2 *.33', dark: '=grey' }, { lay: 'flags', cx: 2, cy: 2, jitter: 0, warp: 0, gap: 1.4 }],
    null,
    ['dungeon', { warm: 'snd 12.5 1.4/.4', grey: 'lav 11.5 .2/.6 *.67, tea 14.2 .2/1.9 *.25, gry 9.8 .3/.7 *.09', dark: 'org 8.1 5/2.3' }, { lay: 'flags', stones: ['warm'], cx: 4, cy: 2, gap: 1.1, warp: 6, patches: [['grey', 0.42, 2]] }],
  ],
  420: [
    ['dungeon', { grey: 'gry 12.4 2.6/1.1 *.75, tea 14 .6/.6 *.11, lav 11.4 .2/1.5 *.11, blu 12.7 .2/1.8 *.03', warm: 'snd 12 2.2/.9', moss: 'grs 12.7 .4/.4 *.46, sag 14.7 .3/.3 *.33, org 8.1 5/1.6 *.21' }, { lay: 'cobbles', cx: 5, cy: 3, gap: 1.6, patches: [['warm', 0.16, 1.5]], joint: 'moss' }],
    ['dungeon', { grey: 'gry 12 2.5/1.5 *.74, lav 11.4 .2/2.2 *.17, tea 14.3 .3/.6 *.08, blu 13.1 .3/1.6 *.01', warm: 'snd 12.2 2.6/1.1', moss: 'grs 12.6 .2/.3 *.44, sag 15 .2/.2 *.28, org 8.4 .4/.2 *.28' }, { lay: 'cobbles', cx: 5, cy: 3, gap: 1.4, patches: [['warm', 0.12, 1.5]], joint: 'moss' }],
    ['dungeon', { warm: 'pch 12.6 .2/.8 *.55, snd 12.3 .6/.4 *.45', dark: 'mau 15 .2/.2 *.43, org 8.5 .3/.2 *.37, gry 14 .2/.2 *.2' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [14, 40], bond: 'random', gap: 1.4 }],
    ['dungeon', { grey: 'gry 10.1 2/2.8 *.65, lav 11.4 .2/2.5 *.24, blu 12.6 .2/2.8 *.05, tea 13.9 .4/2.1 *.05', warm: 'snd 11.8 3/2.5', dark: 'org 8.1 5/2', wood: 'snd 9.4 1.2/2.2 *.76, pch 10.5 .2/4.3 *.21, org 8.1 5/.7 *.03' }, { lay: 'cobbles', cx: 6, cy: 7, gap: 1.6, posts: [0, 30], patches: [['warm', 0.1, 1.5]] }],
  ],
});
// the other sets a dungeon's texture table may put in the place of the Forge's: the crypts' first set in each climate
// (coursed slabs, flagstones, rough rock framed and banded, blocks) and the sewers' (cobbles and blocks with slime
// dripping from their joints, slabs in frames, rock wet at its foot)
Object.assign(RECORDS, {
  19: [
    ['dungeon', { warm: 'snd 8.7 1.6/1.8 *.9, pch 12.5 .2/1.8 *.1', dark: '=warm' }, { lay: 'blocks', stones: ['warm'], rows: 6, widths: [10, 34], bond: 'random' }],
    ['dungeon', { warm: 'snd 8.5 2.2/2.5 *.86, pch 12.5 .2/1.3 *.14', dark: '=warm' }, { lay: 'blocks', stones: ['warm'], rows: 6, widths: [10, 34], bond: 'random' }],
    ['dungeon', { grey: 'lav 12.5 1.7/.3 *.64, gry 11.7 1.1/2.4 *.21, blu 13.7 .2/.6 *.1, tea 12.6 .4/5 *.05', dark: 'org 8.1 5/2.5' }, { lay: 'flags', cx: 3, cy: 3, gap: 1.6 }],
    ['dungeon', { grey: 'gry 11.4 1.8/1.5 *.9, lav 11.6 .5/3.8 *.08, mau 14.4 .2/.8 *.02', warm: 'snd 12.5 .8/4.9 *.44, pch 13.6 .5/2.3 *.27, org 10 5/.7 *.24, rbr 12.8 .4/.3 *.04', wood: 'snd 11.8 2.8/.4 *.87, pch 13.3 .5/.6 *.13' }, { lay: 'slab', frame: 4, patches: [['warm', 0.11, 2]] }],
    null,
  ],
  119: [
    ['dungeon', { grey: 'lav 10.1 1.2/1.8 *.69, gry 12.2 1.6/1.9 *.27, blu 15 1.9/.2 *.02, tea 14.4 .2/.2 *.02', dark: 'org 8.1 5/2.3' }, { lay: 'blocks', rows: 2, widths: [18, 34], gap: 1.6 }],
    null,
    ['dungeon', { warm: 'snd 9.5 1.4/.3 *.93, pch 12.5 .2/1.5 *.07', grey: 'gry 10.5 1.1/.3 *.97, lav 11.7 .3/.5 *.03', dark: '=warm' }, { lay: 'blocks', stones: ['warm', 'grey'], rows: 3, widths: [20, 40], bond: 'random' }],
    ['dungeon', { grey: 'lav 12.7 1.7/.2 *.66, gry 11.7 1.5/1.9 *.18, blu 14.1 .5/.5 *.14, tea 13.9 .3/.4 *.02', dark: 'org 9.5 .9/.5', wood: 'gry 14 .3/.3 *.34, pch 13.5 .3/.4 *.28, snd 15 .6/.2 *.26, mau 15 .2/.2 *.06, org 8.1 5/.2 *.04, rbr 13 .2/.2 *.03' }, { lay: 'flags', cx: 2, cy: 2, jitter: 0, warp: 0, gap: 1.2, lip: 1.5, frame: 4 }],
    ['dungeon', { grey: 'lav 12.3 1.4/.4 *.68, gry 12.1 1.5/.4 *.18, blu 14.4 .5/.3 *.14', dark: 'org 9.6 1.4/.6' }, { lay: 'slab', spots: 0.04 }],
  ],
  419: [
    null,
    ['dungeon', { grey: 'lav 11.4 1.5/1.8 *.77, gry 8.6 .2/3.2 *.1, blu 14 .5/.8 *.07, tea 14.4 .3/.2 *.06', dark: 'org 8.1 5/2.2' }, { lay: 'blocks', rows: 2, widths: [18, 34], gap: 2 }],
    ['dungeon', { warm: 'snd 7.3 1.4/2.1 *.75, pch 6.2 .2/4.1 *.23, rbr 10.2 .2/1.1 *.02', dark: '=warm' }, { lay: 'flags', stones: ['warm'], cx: 3, cy: 3, gap: 0.6, warp: 8 }],
    null,
    null,
  ],
  68: [
    ['dungeon', { warm: 'pch 10.3 .9/1.4 *.86, snd 13.1 .5/2.6 *.14', dark: 'org 9.8 1.2/1 *.84, red 14.3 .6/.2 *.12, mau 14.9 .5/.7 *.04', moss: 'ylw 13.6 2.9/5 *.72, grs 9.7 1.1/3.2 *.22, sag 15 2.5/.2 *.06' }, { lay: 'cobbles', stones: ['warm'], cx: 4, cy: 3, gap: 1, drips: 8, dripSize: 1.8 }],
    ['dungeon', { warm: 'pch 10.3 .9/1.3 *.88, snd 13 .5/1.9 *.12', dark: 'org 9.8 1/1.1 *.85, red 14 .2/.2 *.09, mau 14.8 .5/.9 *.06' }, { lay: 'cobbles', stones: ['warm'], cx: 4, cy: 3, gap: 1 }],
    ['dungeon', { warm: 'pch 13.8 .4/.4 *.76, snd 13.2 .4/.3 *.24', dark: 'org 10.6 1.2/.2 *.63, red 14 .2/.2 *.22, mau 15 .2/.2 *.15' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [14, 40], bond: 'random', gap: 2.6 }],
    ['dungeon', { warm: 'pch 14.5 .7/.4 *.45, snd 14 .4/.6 *.29, rbr 11.7 .8/.2 *.24, org 8.4 1.9/.2 *.03', dark: '=warm', wood: 'pch 13.6 1.5/.2 *.77, snd 12.7 .2/.4 *.23' }, { lay: 'flags', stones: ['warm'], cx: 2, cy: 2, jitter: 0, warp: 0, gap: 1, frame: 4 }],
    ['dungeon', { warm: 'pch 9.9 .6/1.5 *.83, snd 13.6 .9/5 *.11, rbr 11.6 1.2/.5 *.06', dark: 'org 10.7 1.4/.2 *.88, red 14 .2/.2 *.07, mau 14.3 .2/3 *.05' }, { lay: 'blocks', stones: ['warm'], rows: 3, widths: [14, 26], gap: 1.4 }],
    ['dungeon', { warm: 'rbr 10.7 .7/.6 *.54, pch 11.5 2/.3 *.27, snd 15 .7/.2 *.19', dark: 'org 10.4 .7/.9', moss: 'ylw 12.5 1.4/.3' }, { lay: 'cobbles', stones: ['warm'], cx: 4, cy: 3, gap: 1, drips: 6, dripSize: 1.8, inset: 4 }],
    ['dungeon', { warm: 'rbr 10.5 .4/.5 *.6, pch 11.6 1.4/.2 *.2, snd 15 .7/.2 *.2', dark: 'org 10.4 .7/.9', moss: 'ylw 11.4 .3/3.7 *.77, grs 11.5 1.5/.5 *.12, sag 14 .2/.2 *.11' }, { lay: 'cobbles', stones: ['warm'], cx: 4, cy: 6, gap: 1, drips: 8, dripSize: 1.8 }],
    ['dungeon', { warm: 'pch 9.3 .2/2.3 *.82, snd 12.7 .3/5 *.12, rbr 10.2 .3/1.9 *.06', dark: 'org 10.7 1.6/.2 *.82, red 14 .2/.2 *.11, mau 14.7 .4/1.3 *.07', moss: 'ylw 8.3 .2/3.5' }, { lay: 'cobbles', stones: ['warm'], cx: 4, cy: 3, gap: 1, drips: 6, dripSize: 1.8 }],
    ['dungeon', { warm: 'pch 9.3 .2/2.1 *.87, snd 12.5 .2/4.5 *.13', dark: 'org 10.7 1.7/.2 *.84, red 14 .2/.2 *.1, mau 14.7 .4/1.3 *.06' }, { lay: 'cobbles', stones: ['warm'], cx: 4, cy: 3, gap: 1 }],
    ['dungeon', { warm: 'red 14 .2/.2 *.67, snd 14.2 .3/.3 *.23, pch 14.1 .2/.4 *.1', dark: 'org 10.6 1.2/.2 *.81, mau 15 .2/.2 *.19' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [14, 40], bond: 'random', gap: 2.2 }],
  ],
  168: [
    ['dungeon', { grey: 'gry 11.9 2.3/1.2 *.53, tea 14.3 .4/1.8 *.27, lav 11.4 .2/1.4 *.17, blu 12.6 .2/.9 *.03', warm: 'snd 11.7 2.1/2.4 *.98, pch 13 .3/5 *.02', dark: 'org 8.4 .5/.3', moss: 'grs 8.1 2.9/4.4 *.7, sag 9.3 .8/1 *.3' }, { lay: 'cobbles', stones: ['grey', 'grey', 'warm'], cx: 5, cy: 3, gap: 1.1, moss: 0.22, mossSize: 3 }],
    ['dungeon', { grey: 'gry 12.1 3/1 *.46, tea 14.4 .5/1.8 *.29, lav 11.4 .2/1.1 *.17, blu 13.3 .3/1 *.07', warm: 'snd 13.9 4.1/.4', dark: 'org 10 5/1', moss: 'grs 10 1.5/3.4' }, { lay: 'cobbles', stones: ['grey', 'grey', 'warm'], cx: 5, cy: 3, gap: 1.4, moss: 0.1, mossSize: 3 }],
    ['dungeon', { grey: 'lav 12.5 1.4/.3 *.67, gry 11.9 1.5/.5 *.19, blu 13.6 .2/.6 *.14' }, { lay: 'slab' }],
    null,
    ['dungeon', { warm: 'snd 8.2 .2/2.6 *.78, pch 12.4 .2/1.4 *.18, rbr 14.5 1.6/.2 *.04', dark: '=warm', wood: 'pch 13.4 1/.2 *.93, snd 9.2 .2/2.6 *.07' }, { lay: 'blocks', stones: ['warm'], rows: 2, widths: [16, 30], frame: 3 }],
    ['dungeon', { grey: 'gry 11.3 .5/4 *.43, org 9.9 5/.7 *.31, lav 14.7 4/.2 *.22, mau 15 .2/.2 *.03', warm: 'snd 12.3 .2/3.4 *.57, pch 14.9 .6/.6 *.36, mau 15 .2/.2 *.07' }, { lay: 'slab', foot: ['warm', 0.4, 8], streaks: true }],
    ['dungeon', { grey: 'gry 13.1 2.2/1.4 *.52, lav 8 .8/5 *.17, org 8.6 4.7/.2 *.16, mau 15 .2/.2 *.15', warm: 'snd 13.1 .8/2.2 *.45, pch 14.9 .6/.3 *.29, mau 15 .2/.2 *.25' }, { lay: 'slab', foot: ['warm', 0.45, 8], streaks: true }],
    ['dungeon', { grey: 'gry 11.3 .5/4 *.43, org 9.9 5/.7 *.31, lav 14.7 4/.2 *.22, mau 15 .2/.2 *.03', warm: 'snd 12.3 .2/3.4 *.57, pch 14.9 .6/.6 *.36, mau 15 .2/.2 *.07' }, { lay: 'slab', foot: ['warm', 0.4, 8], streaks: true }],
    ['dungeon', { grey: 'lav 12.5 1.3/.3 *.71, blu 14.4 .2/.2 *.15, gry 12.1 .9/.4 *.14' }, { lay: 'slab' }],
    ['dungeon', { warm: 'snd 12.3 .9/.9 *.98, rbr 11.8 .3/.4 *.02' }, { lay: 'earth', stones: ['warm'] }],
  ],
  368: [
    ['dungeon', { grey: 'gry 9.7 1.6/2.1 *.75, lav 14.5 4.3/.3 *.19, mau 14.8 .3/.4 *.03, snd 13.1 2.1/1.3 *.03', dark: 'org 9.2 .7/1', moss: 'ylw 13.7 4.4/.2 *.69, pch 12.4 .2/4.3 *.24, grs 15 5/.2 *.07' }, { lay: 'blocks', rows: 3, widths: [14, 30], gap: 1, drips: 3, dripSize: 1.8 }],
    ['dungeon', { grey: 'gry 9.7 1.6/2.1 *.75, lav 14.6 4.4/.2 *.2, mau 14.8 .3/.3 *.03, snd 12.7 1/2.1 *.02', dark: 'org 8.9 .5/1.1' }, { lay: 'blocks', rows: 3, widths: [14, 30], gap: 1 }],
    ['dungeon', { grey: 'gry 7.2 1.1/3.9 *.73, lav 4.7 1.3/.2 *.25, tea 14 .2/.2 *.02', dark: '=grey' }, { lay: 'cobbles', cx: 5, cy: 5, gap: 1 }],
    ['dungeon', { grey: 'lav 12.5 1.3/.3 *.6, gry 12.6 1.8/.2 *.15, blu 13.9 .3/.5 *.13, org 8.1 5/2 *.09, tea 13.9 .2/.4 *.03', wood: 'snd 13.6 1/.2 *.52, pch 13.2 .9/.9 *.48' }, { lay: 'slab', frame: 3 }],
    ['dungeon', { grey: 'gry 9.7 1.6/2.1 *.74, lav 14.6 4.3/.2 *.2, mau 14.8 .3/.3 *.04, snd 12.7 1/1.7 *.02', dark: 'org 8.9 .5/1.1' }, { lay: 'blocks', rows: 3, widths: [14, 30], gap: 1 }],
    ['dungeon', { grey: 'gry 11 1.2/2 *.69, lav 12.6 1/.2 *.25, snd 15 .8/.2 *.06', dark: 'org 10.7 1.7/.6', moss: 'ylw 13.5 2.4/.8 *.64, grs 15 .2/.2 *.23, pch 14.7 .3/.5 *.13' }, { lay: 'blocks', rows: 3, widths: [14, 30], gap: 1, drips: 8, dripSize: 1.8 }],
    ['dungeon', { grey: 'gry 10.3 .2/2.2 *.69, lav 12.6 .9/.2 *.27, snd 15 .9/.2 *.04', dark: 'org 10.7 1.6/.5', moss: 'ylw 13.8 2.2/.2 *.49, grs 15 .2/.2 *.33, pch 14.5 .2/.7 *.18' }, { lay: 'blocks', rows: 6, widths: [14, 30], gap: 1, drips: 12, dripSize: 1.8 }],
    ['dungeon', { grey: 'gry 9.7 1.6/2.1 *.72, lav 14.6 4.3/.2 *.18, snd 14.6 1.7/.2 *.07, mau 14.8 .3/.3 *.03', dark: 'org 8.5 .3/1.4', moss: 'ylw 9.8 2.3/1.8 *.76, pch 11.6 .2/2.4 *.22, grs 11.5 .2/4.4 *.02' }, { lay: 'blocks', rows: 3, widths: [14, 30], gap: 1, drips: 6, dripSize: 1.8 }],
    ['dungeon', { grey: 'gry 9.7 1.6/2.2 *.73, lav 14.6 4.1/.2 *.21, mau 14.5 .2/5 *.04, snd 12.2 .2/2.3 *.02', dark: 'org 8.9 .5/1' }, { lay: 'blocks', rows: 3, widths: [14, 30], gap: 1 }],
    ['dungeon', { grey: 'gry 10.2 .5/1.8 *.67, lav 8.7 1.4/.2 *.3, blu 15 .2/.2 *.03', dark: 'org 8.1 5/1' }, { lay: 'cobbles', cx: 5, cy: 5, gap: 1.4 }],
  ],
  319: [
    ['dungeon', { grey: 'lav 8.3 .2/1.5 *.73, gry 10.5 .3/1.7 *.24, blu 11.3 .5/.3 *.03', wood: 'gry 7.5 .2/2.8 *.56, lav 9 1.8/1.4 *.39, snd 8.1 .4/2.2 *.05' }, { lay: 'slab', posts: [2, 6] }],
    ['dungeon', { grey: 'lav 8.5 .3/1.6 *.81, gry 10.3 .2/2 *.19', wood: 'gry 7.5 .2/2.7 *.54, lav 10.2 2.6/.9 *.41, snd 8.1 .4/2.2 *.05' }, { lay: 'slab', posts: [2, 6] }],
    null,
    ['dungeon', { grey: 'gry 9.6 3.7/1.2 *.96, lav 7.7 .6/.7 *.04', warm: 'snd 12.5 2.4/.2 *.96, pch 10 .2/.2 *.04', wood: 'snd 6.4 2/.3 *.9, gry 8.5 .2/1.3 *.1' }, { lay: 'slab', posts: [0, 30], patches: [['warm', 0.13, 2]] }],
    null,
  ],
  468: [
    ['dungeon', { warm: 'snd 9.7 1.7/2 *.73, pch 13.1 .2/.8 *.27', dark: 'org 8.9 .4/.4 *.55, red 14.2 .5/.2 *.4, rbr 13.6 2.1/.2 *.05', moss: 'sag 10.8 1.9/4 *.85, grs 12.5 .7/1.3 *.15' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [12, 22], gap: 1.8, round: 3, dome: 0.6, drips: 8, dripSize: 1.5, dripLen: 6 }],
    ['dungeon', { warm: 'snd 10.3 2.1/1.1 *.72, pch 13.2 .3/.7 *.28', dark: 'org 8.7 .3/.5 *.54, red 14.2 .5/.2 *.4, rbr 13.6 1.6/.2 *.06', moss: 'sag 10.6 1.8/3.7 *.8, grs 12.5 .8/1.4 *.2' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [12, 22], gap: 1.8, round: 3, dome: 0.6, drips: 4, dripSize: 1.5, dripLen: 6 }],
    null,
    ['dungeon', { warm: 'snd 10 1/.9 *.91, pch 12.6 .6/.5 *.06, gry 8.8 .4/.5 *.03', dark: '=warm', wood: 'snd 12.6 .3/.6 *.62, pch 13.4 1/.8 *.38' }, { lay: 'flags', stones: ['warm'], cx: 2, cy: 2, jitter: 0, warp: 0, gap: 1.2, lip: 1.5, frame: 4 }],
    ['dungeon', { warm: 'snd 10.4 2.2/1 *.71, pch 13.3 .4/.6 *.29', dark: 'org 9.2 .6/.3 *.5, red 14.2 .5/.2 *.44, rbr 13.6 1.6/.2 *.06' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [12, 22], gap: 1.8, round: 3, dome: 0.6 }],
    ['dungeon', { warm: 'snd 10.6 1.4/.8 *.65, pch 13.3 .2/.5 *.35', dark: 'org 9.5 .5/.5 *.66, red 14.2 .4/.2 *.3, rbr 13.6 1.4/.7 *.04', moss: 'sag 14.6 1.7/.2 *.86, grs 12 .4/.3 *.14' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [12, 22], gap: 1.8, round: 3, dome: 0.6, drips: 8, dripSize: 1.5, dripLen: 6 }],
    ['dungeon', { warm: 'snd 10.5 1.1/.7 *.64, pch 13.6 .4/.3 *.36', dark: 'org 9.4 .5/.6 *.66, red 13.7 .2/.2 *.3, rbr 13.9 1.6/.5 *.04', moss: 'sag 14.6 1.7/.2 *.86, grs 11.8 .3/.4 *.14' }, { lay: 'blocks', stones: ['warm'], rows: 8, widths: [12, 22], gap: 1.8, round: 3, dome: 0.6, drips: 10, dripSize: 1.5, dripLen: 6 }],
    ['dungeon', { warm: 'snd 9.3 1.4/3.1 *.72, pch 13.1 .2/.8 *.28', dark: 'org 9.3 .6/.2 *.55, red 13.6 .2/.2 *.39, rbr 13.6 2.1/.2 *.06', moss: 'sag 10.6 1.8/4.3 *.85, grs 12.2 .5/1.5 *.15' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [12, 22], gap: 1.8, round: 3, dome: 0.6, drips: 8, dripSize: 1.5, dripLen: 6 }],
    ['dungeon', { warm: 'snd 8.6 1/5 *.7, pch 13.2 .2/.6 *.3', dark: 'org 9.2 .6/.3 *.51, red 13.8 .3/.2 *.43, rbr 13.6 1.7/.2 *.06' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [12, 22], gap: 1.8, round: 3, dome: 0.6 }],
    null,
  ],
});
// the dungeons' way out: a stone arch, the dark way through it, slime from its crown and a skull at its foot
RECORDS[95] = [
  ['exit', { stone: 'lav 12.7 3.7/.2 *.56, gry 11.2 3.7/2.5 *.33, blu 14.3 .5/.4 *.06, mau 14.8 .3/.4 *.02, tea 13.3 .2/.8 *.02', dark: 'org 15 .8/.2', floor: 'gry 12.8 2.4/.2 *.78, lav 14.6 1.6/.2 *.19, mau 15 .2/.2 *.03', bone: 'gry 10.6 3.2/1.5 *.6, lav 14.8 5/.2 *.4', stain: 'ylw 11.8 2.2/.3 *.53, mau 6.6 2.1/.2 *.4, pch 8 .2/.2 *.07', moss: 'sag 14.5 .8/.3 *.53, grs 12.6 .3/.7 *.47' }],
];

// the lone archives' woodwork: plain faces of wood, joinery, a bed, a shield, hay and iron bars
/** @type {[string, object][]} */
const GRAINS = [
  ['pch 13.4 1.8/.2 *.85, snd 13.4 1/.2 *.15', { arch: 1 }],
  ['pch 8.6 .7/.6 *.87, rbr 6.8 .2/.5 *.08, org 6.1 .4/.9 *.05', { depth: 0.1 }],
  ['rbr 13.3 1.9/.2 *.64, red 13.5 .4/.3 *.28, pch 14.5 3.5/.2 *.08', { arch: 2, pitch: 4 }],
  ['rbr 11.4 .7/.5 *.46, pch 14.5 3.1/.2 *.39, red 13 .2/.2 *.12, snd 14.6 .3/.5 *.04', { arch: 2, pitch: 4 }],
  ['snd 8.8 .7/.4 *.78, org 4.5 .7/.2 *.16, pch 6 .3/.6 *.06', { arch: 1 }],
  ['snd 7.8 1.7/.3', { arch: 1 }],
  ['snd 13.5 1.2/.2 *.64, pch 12.6 .6/1.1 *.36', { arch: 1 }],
  ['pch 13.6 1.5/1.7 *.73, snd 14.5 1.4/.4 *.23, rbr 10.6 .4/.6 *.04', { arch: 2 }],
];
Object.assign(RECORDS, {
  // a board's face of each wood, upright and then edge on
  67: [...GRAINS.map(([wood, opts]) => ['grain', { wood }, opts]), ...GRAINS.map(([wood, opts]) => ['grain', { wood }, { ...opts, dir: 'h' }])],
  88: [
    ['shield', { wood: 'snd 10 1/2.6 *.71, pch 13.6 .7/.6 *.29', metal: 'tea 15 .2/.2 *.52, gry 14 .2/.4 *.22, blu 15 .2/.2 *.21, lav 14 .2/.2 *.05', dark: 'org 14.7 .3/.5' }],
    ['grain', { wood: 'snd 15 1.4/.2 *.73, org 8.1 5/1 *.11, rbr 14.3 1.5/.5 *.1, pch 13.9 1/.7 *.06' }, { dir: 'h', warp: 10, pitch: 4 }],
    ['hay', { straw: 'snd 5.9 2.1/3.3 *.95, pch 13.2 1.2/1 *.05' }],
    ['hay', { straw: 'snd 7.8 3.6/.9 *.96, org 8.5 .9/.2 *.04' }],
    ['grain', { wood: 'snd 14.6 4.9/.3 *.86, pch 12.9 .4/5 *.09, gry 15 .6/.2 *.05' }],
    ['bars', { metal: 'gry 11.7 2.8/.2 *.81, snd 12.6 2.1/.2 *.11, pch 7.9 .4/.5 *.08', dark: 'org 13 1/1' }, { rails: [0.47] }],
    ['bars', { metal: 'gry 9.8 1.5/1 *.44, blu 12 .2/.2 *.28, lav 11.3 .4/.5 *.17, pch 7.7 .5/.4 *.08, snd 11 .2/.2 *.03', dark: 'org 13 1/1' }],
  ],
  90: [
    ['joinery', { wood: 'pch 13.5 1.9/.2 *.74, snd 13.6 2.1/.2 *.22, org 10.7 .8/.6 *.04', metal: 'gry 9.6 1.8/.2 *.55, ylw 15 .2/.2 *.45' }, { cols: 2, handles: 'rings' }],
    ['joinery', { wood: 'pch 13.5 2/.2 *.59, snd 10.5 .7/5 *.24, rbr 14.4 .6/.3 *.09, org 11 .5/.5 *.07', metal: 'gry 9.6 1.8/.2 *.75, ylw 15 .2/.2 *.25' }, { rows: 4, handles: 'pairs', dir: 'h' }],
    ['joinery', { wood: 'pch 13 1.3/1.1 *.6, snd 15 3.5/.2 *.27, org 10.8 .8/.6 *.07, rbr 14.6 3.2/.2 *.06', metal: 'ylw 14.8 .3/.4 *.58, gry 12.6 2.9/.2 *.29, lav 10 .4/.4 *.13' }, { frame: 4, boards: 6, brackets: 7 }],
    ['joinery', { wood: 'pch 13.7 1.9/.2 *.7, snd 13.1 2/3.2 *.23, rbr 9.5 .2/4.7 *.04, org 10.8 .8/.6 *.04', metal: 'ylw 14.8 .3/.4 *.53, gry 14.1 4.1/5 *.34, lav 9.9 .4/.5 *.13' }, { frame: 4, boards: 5, brackets: 7 }],
    ['joinery', { wood: 'pch 13 1.2/1 *.66, snd 13.6 2.2/5 *.26, rbr 9.5 .2/3.1 *.04, org 11.5 1.3/.3 *.04', metal: 'gry 14.1 4.1/5 *.46, ylw 14.5 .2/.6 *.4, lav 9.7 .3/.6 *.14' }, { frame: 4, boards: 3, brackets: 6 }],
    ['bed', { cloth: 'sag 8.5 1.1/.3', pillow: 'gry 1.5 .3/1 *.93, lav 0 .2/.6 *.07' }, { pillow: 0.17 }],
    ['bed', { cloth: 'sag 9.6 2.6/.7', pillow: 'gry 1.5 .2/1.2 *.62, blu 14.9 .3/5 *.21, lav 4 .5/.5 *.17' }, { pillow: 0.14 }],
    ['bed', { cloth: 'sag 8.9 2.3/2', pillow: 'gry 1.5 .3/1' }],
    ['joinery', { wood: 'pch 12 1.8/.5 *.71, rbr 10.4 .5/1.2 *.19, snd 14.6 1.2/.3 *.1', metal: 'ylw 5 1/2' }, { cols: 2, handles: 'knobs' }],
    ['grain', { wood: 'pch 12.8 2.1/.3 *.82, snd 13 .2/.2 *.18' }, { dir: 'h' }],
    ['grain', { wood: 'pch 12.7 2/.4 *.81, snd 13 .2/.2 *.19' }, { dir: 'h' }],
    ['joinery', { wood: 'pch 10.5 .8/1.4 *.87, rbr 9.8 .2/1.8 *.1, snd 13.9 1.9/.7 *.03', metal: 'gry 9.6 1.8/.2' }],
    ['joinery', { wood: 'pch 13.3 .9/1 *.42, snd 10 .8/5 *.37, org 10.4 .3/.3 *.11, rbr 9.5 .2/3.7 *.1', metal: 'ylw 14.5 .4/1.2 *.75, gry 11 .2/.2 *.25' }, { frame: 2, brackets: 4 }],
    ['joinery', { wood: 'pch 13.3 1.8/.9 *.47, snd 10.1 1.2/5 *.36, rbr 13.6 2.5/.2 *.09, org 9.7 .3/.6 *.08', metal: 'ylw 14.7 .4/.2 *.71, gry 11 .2/.2 *.29' }, { frame: 2, brackets: 4 }],
    ['joinery', { wood: 'pch 13.7 2.1/.2 *.67, snd 13.3 2.3/5 *.24, rbr 14.6 3.1/.2 *.05, org 11.5 .8/.2 *.03', metal: 'gry 11.1 .5/5 *.56, ylw 15 .2/.2 *.29, lav 9.9 .4/.5 *.15' }, { frame: 3, boards: 3, brackets: 5 }],
  ],
});

// timberwork walls: boards with dark timbers over them, the two drawn from one rule so the timbers take its dark end
const TIMBER = (wood, opts, more = {}) => ['timber', { wood, beam: '=wood', ...more }, opts];
const PANELLED = { boards: 'v', count: 5, rails: [[0.06, 4], [0.5, 4], [0.92, 4]] };
Object.assign(RECORDS, {
  121: [
    TIMBER('snd 13.7 3/.2 *.71, pch 13.8 1.1/.5 *.25, org 9 .5/.5 *.04', { boards: 'd', posts: [[0.06, 8], [0.84, 9]], rails: [[0.03, 6]] }),
    TIMBER('snd 10.9 1/3 *.7, pch 13.9 1.1/.2 *.27, org 8.7 .3/.7 *.03', { posts: [[0.06, 7], [0.94, 7]], rails: [[0.03, 6]], braces: [[0.1, 0.95, 0.9, 0.1, 7]] }),
    TIMBER('snd 10.9 1.1/2.8 *.75, pch 13.8 1.1/.4 *.25', { boards: 'd', posts: [[0.06, 8], [0.84, 9]], rails: [[0.03, 6]] }),
    TIMBER('snd 13.5 2.6/.3 *.73, pch 13.9 1.2/.3 *.27', { count: 4, posts: [[0.06, 8], [0.94, 8]], rails: [[0.05, 6], [0.95, 6]] }),
  ],
  146: [
    TIMBER('org 8.9 .6/1.2 *.47, snd 15 1.8/.2 *.35, pch 13.6 1.1/.6 *.1, rbr 12.4 .2/4.2 *.08', { count: 30, posts: [[0.02, 6], [0.98, 6]], rails: [[0.02, 6]], braces: [[0.02, 0.4, 0.22, 0.02, 7], [0.98, 0.4, 0.78, 0.02, 7]] }),
    TIMBER('snd 12.4 .2/1.3 *.59, pch 13.8 1.2/.4 *.3, org 8.3 .2/.9 *.04, ylw 15 .2/.2 *.03, rbr 12.4 .9/.9 *.03', { count: 1, rails: [[0.5, 2]] }),
    ['dungeon', { grey: 'gry 11 2.8/2.3 *.88, lav 8.4 .2/3.3 *.12', dark: 'org 8.2 .3/2.5 *.73, mau 14.6 .2/.3 *.24, grs 15 .2/.2 *.03' }, { lay: 'slab', spots: 0.13 }],
    ['dungeon', { grey: 'gry 11.2 2.1/1.1 *.73, lav 11.2 .5/1.4 *.27', dark: 'org 8.1 5/2.6' }, { lay: 'slab', spots: 0.04 }],
  ],
  171: [
    TIMBER('snd 11 1.2/.7 *.88, pch 13.5 .3/.5 *.12', PANELLED),
    TIMBER('snd 10.9 1.1/.8 *.9, pch 13.9 .6/.4 *.1', PANELLED),
    TIMBER('snd 11.2 1.3/.7 *.86, pch 13.4 .4/.7 *.14', { ...PANELLED, window: [0.14, 0.3, 0.86, 0.5] }, { glass: 'blu 8.5 .3/.7', metal: 'gry 11 2/1.5' }),
    TIMBER('snd 7.9 .8/1.1', { count: 5 }),
    TIMBER('snd 8.8 1/2.1 *.91, pch 13.4 .6/.7 *.09', { count: 6, posts: [[0.05, 5], [0.95, 5]], rails: [[0.05, 5], [0.48, 6], [0.95, 5]] }),
  ],
  172: [
    TIMBER('snd 11 1.2/.7 *.88, pch 13.5 .3/.5 *.12', PANELLED),
    TIMBER('snd 11.2 1.3/.6 *.88, pch 13.7 .5/.4 *.12', PANELLED),
    TIMBER('snd 11 1.3/.8 *.9, pch 13.5 .3/.5 *.1', PANELLED),
    TIMBER('snd 11 1.2/.8 *.86, pch 13.4 .4/.7 *.14', { ...PANELLED, window: [0.14, 0.3, 0.86, 0.5] }, { glass: 'tea 3 .4/.4', metal: 'gry 11 2/1.5 *.93, lav 5.5 .2/4.9 *.07' }),
  ],
  321: [
    TIMBER('snd 13.7 2.1/.2 *.62, pch 13.8 1/.5 *.31, org 8.4 .2/2.6 *.07', { posts: [[0.05, 7]], rails: [[0.02, 5]], braces: [[0.12, 0.98, 0.9, 0.12, 8]] }),
    TIMBER('snd 13.6 2.5/.2 *.7, pch 13.8 1.2/.4 *.26, org 8.4 .2/.9 *.04', { count: 4, posts: [[0.08, 7], [0.92, 7]], rails: [[0.18, 6], [0.8, 6]] }),
    TIMBER('snd 14.9 1.1/5 *.47, pch 15 .8/.2 *.33, org 10.7 2.3/.2 *.15, rbr 14.5 1.4/.3 *.04', { count: 3, posts: [[0.08, 6], [0.92, 6]] }),
    TIMBER('snd 6.7 1.2/2.3', { slants: [[0.2, 0.35], [0.8, 0.65]], rails: [[0.92, 5]] }, { beam: 'snd 13 1.3/1.5 *.47, pch 13.5 1/1 *.35, org 12.7 2.8/.2 *.1, rbr 12.3 .2/2.2 *.04, red 14 .2/.2 *.04' }),
    TIMBER('snd 12.5 .3/1.2 *.52, pch 13.4 .9/1.2 *.34, org 8.4 .2/2.5 *.11, rbr 12 .6/5 *.03', { count: 2, straps: [0.5] }, { metal: 'gry 9.7 1.9/3.3 *.83, lav 14.6 3.1/.2 *.17' }),
    TIMBER('snd 7.8 1.7/1.4', { count: 9, slants: [[0.25, 0.3], [0.75, 0.7]], rails: [[0.15, 10]] }, { beam: 'snd 13.3 1.7/5 *.48, pch 13.5 .8/2.1 *.39, org 12.7 2.9/.2 *.1, red 14 .2/.2 *.04' }),
    TIMBER('snd 7.2 1.6/1.8', { count: 9, slants: [[0.15, 0.3], [0.85, 0.7]], rails: [[0.9, 6]] }, { beam: 'snd 11.2 .4/5 *.52, pch 13.6 1/1.3 *.31, org 12.7 2.4/.2 *.09, red 14 .2/.2 *.04, rbr 12.6 .8/5 *.03' }),
    TIMBER('snd 7.1 1.4/2', { slants: [[0.05, 0.15], [0.75, 0.5]], rails: [[0.1, 7], [0.92, 5]] }, { beam: 'snd 13.1 1.6/2.3 *.44, pch 13.7 .9/1.6 *.37, org 12.7 2.6/.2 *.12, red 14 .2/.2 *.04, rbr 15 2.1/.2 *.04' }),
    TIMBER('snd 7.7 1.7/1.7', { slants: [[0.1, 0.1], [0.45, 0.7]], rails: [[0.92, 5]] }, { beam: 'snd 13.2 1.6/4.6 *.44, pch 13.3 .8/1.5 *.32, org 12.7 2.4/.2 *.15, red 14 .2/.2 *.05, rbr 15 2.2/.2 *.04' }),
    TIMBER('snd 12.4 .2/1.6 *.46, pch 13.8 1.3/.4 *.22, org 8.4 .2/3.1 *.16, rbr 10.6 .2/4.5 *.09, red 13.4 .2/.4 *.04', { count: 4, posts: [[0.05, 6], [0.95, 6]], rails: [[0.05, 6], [0.95, 6]], braces: [[0.1, 0.1, 0.9, 0.9, 6], [0.1, 0.9, 0.9, 0.1, 6]], brackets: 7 }, { metal: 'gry 11.3 1.1/1.6 *.84, lav 13.5 .4/.5 *.16' }),
  ],
});

// shelves of wares, a notice, a log's end, a wheel, slats, the hearth, and stone and water by the hearth
const BOOKSHELF = {
  wood: 'snd 11.1 1.8/5 *.48, pch 13.5 .4/.5 *.46, rbr 12.6 .3/5 *.06',
  back: 'org 13.6 2.9/.2',
  grey: 'gry 13.6 4.3/.2 *.6, lav 13.6 3.1/.2 *.4',
  green: 'grs 12.8 2.6/2.8 *.59, tea 14.6 3.2/.2 *.23, sag 13.4 1/.5 *.18',
  blue: 'blu 15 3/.2',
  red: 'red 11.4 3.6/1.8 *.74, mau 10.4 .3/2 *.26',
  gold: 'ylw 15 2.4/.2',
};
const SPINES = ['red', 'red', 'green', 'gold', 'gold', 'blue', 'wood'];
const BOOKS = ['wares', BOOKSHELF, { rows: 5, goods: ['book', 'book', 'book', 'book', 'book', 'book', 'skull', 'scroll', 'jar'], colours: { book: SPINES, skull: ['grey'], scroll: ['gold', 'grey'], jar: ['green', 'grey'] } }];
const VESSELS = { bottle: ['green', 'red', 'grey', 'blue'], jar: ['grey', 'wood', 'green'] };
Object.assign(RECORDS, {
  71: [
    ['wares', { wood: 'snd 10.7 1.3/5 *.6, pch 13.8 1.1/.5 *.4', back: 'org 13.6 .9/.2', grey: 'lav 12.6 .3/.7 *.69, gry 13.6 5/.2 *.31', green: 'sag 14.6 5/.2 *.48, tea 12.3 5/2.2 *.29, grs 9.5 1.3/5 *.22', red: 'red 14.6 2.9/.2 *.54, mau 7.3 3.6/4 *.46' }, { rows: 5, goods: ['herbs', 'bottle', 'jar', 'bottle', 'herbs'], colours: { herbs: ['green'], ...VESSELS } }],
    ['wares', { wood: 'snd 15 4.1/.2 *.81, rbr 13.7 .2/.6 *.1, pch 13.1 .4/.9 *.09', back: 'org 9.5 .2/1.5', grey: 'gry 13.7 3.3/.6 *.57, lav 10.5 2.7/5 *.43', gold: 'ylw 14.4 .2/1.3' }, { rows: 2, goods: ['blade', 'helm', 'blade', 'helm', 'blade'], colours: { blade: ['grey'], helm: ['grey', 'grey', 'gold'] } }],
    ['wares', { ...BOOKSHELF, wood: 'snd 11.1 1.8/5 *.48, pch 13.5 .4/.5 *.45, rbr 13 .6/5 *.07', back: 'org 13.8 2.4/.2', red: 'red 10.9 3.4/1.8 *.78, mau 10.4 .3/2 *.22' }, { rows: 4, goods: ['book', 'book', 'book', 'skull', 'bottle', 'jar'], colours: { book: SPINES, skull: ['grey'], ...VESSELS } }],
    ['wares', { wood: 'snd 10.3 2/5 *.82, pch 14.6 1.2/.2 *.12, rbr 13.8 .3/3.7 *.06', back: 'org 9.4 .2/2.2', grey: 'gry 14.5 2.8/.2 *.69, lav 8.9 1.5/5 *.31', green: 'sag 9 1.4/2.2' }, { rows: 3, goods: [['hat', 'sack', 'hat'], ['helm', 'hat', 'scroll'], ['sack', 'scroll', 'sack']], colours: { hat: ['wood', 'green', 'grey'], scroll: ['green', 'wood'], helm: ['grey'] } }],
  ],
  72: [
    ['wares', { wood: 'snd 13 5/5 *.79, pch 14.7 2.9/.2 *.15, rbr 13.6 .2/1.1 *.06', back: 'org 9.5 .2/2.1', green: 'tea 15 5/.2 *.61, sag 11.6 5/.3 *.39' }, { rows: 2, goods: [['bottle', 'jar', 'bottle', 'jar'], ['sack']], colours: { bottle: ['green'], jar: ['wood', 'green'] } }],
    ['wares', { wood: 'snd 12 2.6/5 *.66, pch 14.4 1.4/.4 *.27, rbr 13.7 .3/.8 *.06', back: 'org 9 .6/2.5', grey: 'gry 14.6 3.3/.2 *.7, lav 15 .7/.2 *.3', green: 'tea 14 5/5 *.72, grs 12.1 5/5 *.28', red: 'red 14.6 1.1/.2', blue: 'blu 9 2/2', gold: 'ylw 11 1.5/1.5', straw: 'snd 6 1.5/1.5' }, { rows: 2, heights: [0.42, 0.58], fill: [0.62, 1], lineup: true, goods: [['bottle', 'bottle', 'bottle', 'barrel', 'bottle'], ['ladle', 'pan', 'broom']], colours: { bottle: ['green', 'blue', 'gold', 'red', 'grey'], pan: ['grey'], ladle: ['grey'], broom: ['straw'] } }],
    ['wares', { ...BOOKSHELF, wood: 'snd 11.1 2.3/5 *.52, pch 13.6 .6/.5 *.44, rbr 12.4 .2/3.1 *.05', back: 'org 13.7 1.1/.2', grey: 'gry 11.9 4.2/2.1 *.65, lav 13.7 4.1/.2 *.35', green: 'tea 13.6 5/2 *.54, sag 14.4 4.9/.2 *.3, grs 11.4 .2/2.8 *.16', red: 'red 11.2 3.1/2.2 *.62, mau 10.7 1.3/2.5 *.38', gold: 'ylw 15 3.8/.2' }, { rows: 4, goods: ['bottle', 'jar', 'skull', 'book', 'bottle'], colours: { book: SPINES, skull: ['grey'], ...VESSELS } }],
    ['dungeon', { grey: 'gry 12.6 .9/.2', dark: '=grey', wood: 'snd 12.3 2/.2 *.9, pch 13.3 .3/.7 *.1' }, { lay: 'blocks', rows: 6, widths: [24, 30], frame: 7, toneVar: 0.05 }],
  ],
  81: [BOOKS, BOOKS, BOOKS, BOOKS, BOOKS, BOOKS],
  85: [
    ['dungeon', { water: 'blu 8.5 1.2/1.4' }, { lay: 'earth', stones: ['water'] }],
    ['dungeon', { warm: 'snd 11.6 5/.9 *.77, pch 8.3 3.1/4 *.23', dark: '=warm' }, { lay: 'cobbles', stones: ['warm'], cx: 8, cy: 8, gap: 1.6, mortarTone: 0.9 }],
    ['dungeon', { grey: 'gry 11.8 5/1.3 *.84, lav 8.5 5/5 *.16', dark: 'org 10 5/.4' }, { lay: 'cobbles', cx: 7, cy: 7, gap: 1.2 }],
    ['dungeon', { warm: 'snd 14.2 .4/.4 *.85, pch 14 .5/.5 *.15', joint: 'snd 10.8 1.2/.6' }, { lay: 'flags', stones: ['warm'], cx: 3, cy: 3, gap: 3, joint: 'joint' }],
    ['dungeon', { warm: 'snd 9 1.2/4.4 *.71, pch 14.6 4.1/.3 *.29', dark: 'org 8.1 5/2.9', moss: 'grs 11.4 .3/2.6 *.68, sag 9.7 .8/4.1 *.32' }, { lay: 'cobbles', stones: ['warm'], cx: 6, cy: 6, gap: 1.2, moss: 0.18, mossSize: 2 }],
    ['grain', { wood: 'snd 11.6 2.2/.2 *.47, pch 13.5 .5/.4 *.4, red 14 .2/.2 *.13' }, { pitch: 2 }],
    ['slats', { wood: 'snd 13.1 1.1/2.6 *.56, pch 13.2 .3/5 *.44', back: 'org 8.1 5/.7 *.85, gry 15 .2/.2 *.15' }, { pitch: 9, width: 5.5, rise: 0.8 }],
    ['grain', { wood: 'pch 13.7 3.1/.2 *.94, snd 9.5 .2/3.5 *.06' }],
  ],
  86: [
    ['rings', { wood: 'snd 8.7 1.7/1.2' }],
    ['grain', { wood: 'pch 13.3 .3/2.9 *.67, snd 13.9 1/.4 *.33' }, { pitch: 4, warp: 8 }],
    ['notice', { paper: 'snd 3.2 .4/1.5 *.9, org 1.3 .2/2.2 *.1', edge: 'rbr 12.2 5/5 *.53, snd 6.4 .2/5 *.27, pch 14.9 5/5 *.12, red 10.4 .2/.9 *.05', ink: '=edge', back: 'org 8.3 .2/3.6' }, { margin: 3, rim: 6 }],
    TIMBER('snd 15 1.4/.2 *.38, pch 14.6 1.2/.2 *.37, rbr 11.1 .5/.5 *.17, red 13.1 .4/.5 *.08', { boards: 'h', count: 4 }),
    ['dungeon', { water: 'blu 2.8 .3/.5' }, { lay: 'earth', stones: ['water'] }],
  ],
  87: [
    ['hearth', { stone: 'gry 12.4 2.2/1.6 *.53, lav 11.7 3.3/1.6 *.47', brick: 'snd 11.6 1.5/5 *.45, rbr 13.7 1.8/.2 *.33, pch 13.6 4.8/.7 *.13, mau 14.6 .2/.6 *.04, red 14.5 3.2/.3 *.04', back: 'rbr 12 2.5/3', fire: null }, { ringW: 9, finish: { spread: { back: null, fire: null } } }],
    ['dungeon', { grey: 'lav 12.6 1.6/.2 *.71, gry 12.6 1.7/.2 *.19, blu 14.5 .6/.2 *.1' }, { lay: 'slab' }],
    ['dungeon', { grey: 'lav 11.8 3.5/.9 *.75, gry 11 1.6/1.5 *.2, blu 14 .5/.7 *.05', dark: '=grey' }, { lay: 'blocks', rows: 6, widths: [20, 20] }],
    ['wares', { wood: 'pch 10.3 1.2/3.1 *.58, snd 10.3 .7/5 *.29, rbr 10.3 .2/1.4 *.12', back: 'org 10.4 .2/1.3', green: 'tea 14.8 5/5 *.62, sag 11.2 4.9/.6 *.2, grs 13.5 5/.2 *.17', red: 'red 14.3 .8/.3', blue: 'blu 7.9 4.5/2.3' }, { rows: 2, goods: ['bottle', 'bottle', 'barrel'], colours: { bottle: ['green', 'green', 'red', 'blue'] } }],
    TIMBER('pch 10.5 .9/1.5 *.86, snd 13 1.1/1.6 *.08, rbr 9.5 .2/2 *.06', { count: 2 }),
    ['dungeon', { grey: 'lav 9.1 1.3/2 *.65, gry 9.2 .8/2 *.35', dark: '=grey' }, { lay: 'blocks', rows: 6, widths: [10, 16] }],
    ['timber', { wood: 'org 8.8 .6/1.5', beam: 'snd 14.7 1.4/.2 *.56, pch 15 1.4/.2 *.44' }, { count: 1, posts: [[0.15, 5], [0.88, 5]] }],
    ['wheel', { wood: 'snd 14.5 2.3/.3 *.62, pch 13.5 1.3/.8 *.33, red 13.7 .5/.2 *.05', back: 'org 14.6 .2/.5' }],
    ['slats', { wood: 'snd 15 4.6/.2 *.86, rbr 13.3 .3/1 *.14', back: 'org 8.2 .2/2.7' }, { pitch: 12, width: 7, rise: -0.7, posts: [[0.05, 6], [0.95, 6]] }],
  ],
});

// foliage, a ship's timbers and barrels, gravestones, a torture chamber's bloodied stone, and the special places' stone
const CANOPY = { leaf: 'sag 10 2.5/2.9 *.72, grs 14 5/.4 *.28', light: 'ylw 12.3 2.7/5', shade: 'org 9.3 5/2.1 *.6, blu 14.2 .6/.5 *.15, tea 12.2 .5/.4 *.1, gry 11 .5/.5 *.1, lav 8.4 .2/1.1 *.05', bark: 'pch 13.9 .7/5 *.5, snd 15 .8/.2 *.43, rbr 12.6 .2/1.2 *.07' };
const FRINGE = { leaf: 'sag 9.7 2.2/.9 *.62, grs 9 1.4/2.1 *.38', light: 'ylw 12.9 2.6/1.3', shade: 'tea 13.3 .9/.2 *.25, gry 10.8 .6/1.1 *.25, blu 13.9 .2/.7 *.2, snd 12.4 .6/.5 *.3' };
const TRAIL = { leaf: 'sag 14.7 4.8/.2 *.65, grs 12.7 3.3/.2 *.35', light: 'ylw 15 5/.2', shade: 'org 10.6 5/2.4 *.55, blu 15 .7/.2 *.2, rbr 12.5 .2/1.2 *.15, gry 10.5 .2/2.5 *.1' };
const LEAVES = [
  ['foliage', CANOPY, { gaps: 0.36, light: 0.16, trunks: [0.18, 0.34] }],
  ['foliage', FRINGE, { gaps: 0.08, light: 0.15, streak: 'v' }],
  ['foliage', TRAIL, { gaps: 0.34, light: 0.12, streak: 'h' }],
];
const DRIPPED = { stone: 'gry 12.1 .9/.7 *.85, lav 10.3 .2/2.5 *.15', blood: 'red 9.5 1/1', crust: 'pch 13.4 .6/.3 *.52, rbr 10.4 .2/.9 *.4, snd 11.3 .4/1.3 *.08' };
const SANDSTONE_PANEL = ['dungeon', { warm: 'snd 3.5 .4/4.2', dark: '=warm', wood: 'gry 5.5 1.6/4.9 *.86, lav 1.4 .2/3.7 *.14' }, { lay: 'blocks', stones: ['warm'], rows: 4, widths: [24, 40], gap: 1.6, frame: 12 }];
const PLATED = 'lav 9.5 1.4/3.4 *.72, gry 14.7 4.1/.4 *.14, org 9.7 5/1.8 *.1, blu 13.4 .4/.9 *.04';
const RUNGS = ['iron', { metal: 'lav 11.9 2.3/1.1 *.5, gry 11.6 2.2/1.1 *.36, blu 15 1.3/.2 *.09, tea 12.1 .2/.6 *.05', dark: '=metal' }, { panels: [1, 8], rim: 3 }];
Object.assign(RECORDS, {
  33: LEAVES,
  89: [...LEAVES, ['foliage', { leaf: 'snd 13 .9/5 *.51, pch 13.4 .6/.9 *.42, mau 14 .8/.5 *.07', light: 'lav 14.4 2/.2 *.72, gry 12.6 .2/5 *.28', shade: 'org 9.5 .2/1.7' }, { gaps: 0.18, light: 0.35, streak: 'v' }], ['pillory', { wood: 'pch 13.5 1.9/.2 *.77, snd 11.9 1.5/5 *.23', back: 'org 14.8 .3/5' }]],
  46: [
    ['iron', { metal: 'gry 15 1.1/.2 *.67, lav 11.9 1.6/1.6 *.21, tea 14.5 .2/.8 *.12', dark: 'org 8.1 5/1.6 *.7, pch 15 .2/.2 *.15, mau 13.2 .6/.4 *.15' }, { panels: [1, 1], rim: 2, handle: 0.5 }],
    ['iron', { metal: 'gry 15 1.4/.2 *.75, tea 14.6 .3/1.1 *.16, lav 11.3 .2/2.2 *.09', dark: 'org 8.1 5/2.9 *.72, pch 14.8 .3/.4 *.14, mau 12.6 .3/.8 *.08, snd 13 .6/5 *.06' }, { panels: [1, 1], rim: 4 }],
    ['dungeon', { grey: 'org 12.1 1.9/3', dark: 'gry 15 .7/.2' }, { lay: 'slab', spots: 0.08 }],
  ],
  50: [
    TIMBER('pch 11.1 1.2/.8 *.87, rbr 11.5 1/.5 *.13', { boards: 'h', count: 5 }),
    TIMBER('pch 13.5 .8/.5 *.56, snd 10.9 1.8/1.1 *.35, rbr 13.5 .6/.6 *.09', { boards: 'h', count: 2, rails: [[0.15, 6], [0.85, 6]], posts: [[0.1, 3], [0.3, 3], [0.5, 3], [0.7, 3], [0.9, 3]] }),
    ['porthole', { wood: 'pch 9.1 1.2/.5 *.75, org 6.4 1.9/5 *.13, rbr 6.5 .2/2.5 *.08, snd 11 1/.7 *.04', beam: '=wood', metal: 'gry 12 5/.6 *.95, lav 11.9 .4/.5 *.05', dark: 'org 13 1/1' }, { boards: 'h', count: 6 }],
    ['shield', { wood: 'snd 10.5 .2/1.1 *.66, pch 10.7 .2/.4 *.34', metal: '=wood', dark: 'org 14 1/1' }],
    ['barrel', { wood: 'snd 10.7 4.4/1 *.85, pch 5.2 .5/5 *.15', metal: 'lav 10.9 .6/.2', back: 'org 14 1/1' }],
    ['barrel', { wood: 'snd 11.6 3.4/.9 *.72, pch 13.5 4.5/.2 *.28', metal: 'lav 10.5 .3/.4', back: 'org 14 1/1' }],
    TIMBER('pch 8.8 1.1/.7 *.77, org 3.4 .2/2.6 *.13, rbr 6.4 .2/.9 *.1', { boards: 'h', count: 5 }),
    ['dungeon', { cloth: 'snd 3.7 .3/.5' }, { lay: 'earth', stones: ['cloth'] }],
  ],
  73: [
    ['grave', { stone: 'gry 15 1.1/.2 *.33, org 8.1 5/2.4 *.24, lav 12.3 1.7/3.1 *.12, snd 15 .9/.2 *.12, tea 15 .5/.2 *.07, pch 14.7 .3/.3 *.05, grs 15 .2/.2 *.04, mau 12.4 .2/1.6 *.03', carve: '=stone' }],
    ['grave', { stone: 'mau 5.6 1.1/2.1 *.47, snd 10.6 2.4/.9 *.43, pch 12.7 5/1.9 *.1', carve: '=stone' }],
    ['grave', { stone: 'gry 9.7 2.5/2.1 *.58, snd 9.1 .9/2.4 *.23, mau 7.1 2.1/2.1 *.19', carve: '=stone' }, { border: 6 }],
    ['grave', { stone: 'gry 3.1 1.6/2.2 *.9, lav 2.2 .5/2.6 *.1', carve: '=stone', moss: 'sag 2.8 .6/.9' }, { emblem: true, moss: 0.06 }],
  ],
  93: [
    ['gore', { stone: 'gry 6.6 .2/1.2', blood: 'red 7.3 .4/.3', crust: 'rbr 9.2 .3/.3 *.6, mau 6.5 .2/1.1 *.2, pch 10.1 .4/.8 *.1, snd 9.3 .2/.8 *.1' }, { pool: 0.33 }],
    ['gore', { stone: 'gry 8.3 .2/1.6 *.88, lav 9.2 .7/2.3 *.12', blood: 'red 7.4 .2/2.4', crust: 'pch 10.6 .3/.7 *.28, rbr 10.9 .9/1.1 *.27, mau 8.7 1.2/1.2 *.27, snd 10.6 .3/.5 *.18' }, { smears: 14, drips: 3 }],
    ['dungeon', { grey: 'gry 9.8 .4/1.4' }, { lay: 'slab' }],
    ['gore', { stone: 'gry 6.5 .2/1', blood: 'red 7 .2/.2', crust: 'rbr 9 .2/.2 *.65, mau 6.6 .2/1 *.26, snd 9.3 .4/.5 *.09' }, { pool: 0.56 }],
    ['gore', DRIPPED, { drips: 6 }],
    ['grain', { wood: 'gry 8.8 1.3/1.9' }, { pitch: 4 }],
    ['gore', { stone: 'gry 6.4 .2/1.5 *.93, lav 8.5 1.9/3 *.07', blood: 'red 7 .3/3.5', crust: 'rbr 9.2 .5/2.7 *.31, snd 9.4 .7/1.9 *.26, mau 6.4 .2/1.3 *.26, pch 9.3 1/2.8 *.17' }, { smears: 34, drips: 4 }],
    ['gore', DRIPPED, { drips: 6 }],
    ['grain', { wood: 'pch 12.3 4.2/.2 *.67, snd 8.8 .9/.2 *.33' }, { dir: 'h' }],
    ['dungeon', { grey: 'gry 6.9 .3/.6' }, { lay: 'slab' }],
    ['gore', { stone: 'gry 10.1 .5/.6 *.54, lav 8.9 .3/.4 *.46', blood: 'red 8.5 .2/1', crust: 'snd 11.2 .3/.3 *.41, pch 11.7 .3/.2 *.35, rbr 11.3 .6/.2 *.24' }, { smears: 8 }],
  ],
  132: [
    SANDSTONE_PANEL,
    ['dungeon', { grey: 'gry 8.9 3/1.2', dark: '=grey' }, { lay: 'flags', cx: 8, cy: 8, gap: 1 }],
    ['dungeon', { grey: 'gry 15 1/.2 *.72, tea 15 .5/.2 *.18, lav 14 1.6/.5 *.1', dark: 'org 8.1 5/.6', warm: 'pch 14.6 .2/.7 *.53, mau 13.3 .6/.3 *.28, snd 12.3 .2/1.9 *.19', moss: 'grs 15 .2/.2' }, { lay: 'earth', patches: [['dark', 0.19, 1], ['warm', 0.15, 1], ['moss', 0.06, 1]] }],
    ['dungeon', { grey: 'gry 12.1 1/.8 *.7, lav 12.4 .3/.3 *.3' }, { lay: 'slab' }],
    SANDSTONE_PANEL,
  ],
  151: [
    ['dungeon', { grey: 'gry 10.2 .2/1.9 *.9, lav 12.6 1.5/.2 *.1', dark: 'org 13.7 .3/.6', moss: 'sag 9.6 1.8/5 *.91, grs 12.3 .3/.5 *.09', stem: 'snd 15 1.4/.2' }, { lay: 'blocks', rows: 8, widths: [14, 26], ivy: [0.25, 12, 1, 5] }],
    ['dungeon', { grey: 'gry 10.4 .3/.9 *.94, lav 12 .2/.2 *.06', dark: '=grey' }, { lay: 'blocks', rows: 8, widths: [14, 26] }],
    ['dungeon', { grey: 'gry 10.4 .3/.9 *.94, lav 12 .2/.2 *.06', dark: '=grey' }, { lay: 'blocks', rows: 8, widths: [14, 26] }],
    ['dungeon', { grey: 'gry 11.7 1.5/.2 *.95, lav 11.7 .2/.5 *.05', dark: '=grey', moss: 'sag 10.1 1.8/3.7', stem: 'snd 15 1.6/.2', glass: 'org 12 1/1' }, { lay: 'blocks', rows: 8, widths: [14, 26], ivy: [0.7, 6, 0.8, 2], window: [0.25, 0.3, 0.5, 0.55] }],
  ],
  154: [
    ['plated', { metal: PLATED }],
    ['plated', { metal: PLATED }],
    ['plated', { metal: 'lav 12 2.6/1.4 *.65, gry 13.2 2.3/1.4 *.15, org 8.1 5/2.7 *.09, blu 13.9 .7/.7 *.06, tea 13.8 .5/.3 *.05' }],
    ['plated', { metal: 'lav 10.7 2.5/2.3 *.75, gry 14.7 2.9/5 *.1, org 8.1 5/2.7 *.1, blu 14.6 1/.2 *.05', glass: 'tea 9.5 .2/.6' }, { window: [0.2, 0.06, 0.8, 0.36] }],
  ],
  167: [
    ['tracery', { metal: 'lav 11.4 1.8/1 *.52, gry 12.6 2/.3 *.33, blu 12.8 .8/5 *.08, tea 12.1 .2/.4 *.07' }, { pitch: 22 }],
    ['tracery', { metal: 'lav 11.7 2.3/1.5 *.55, gry 11.2 2.1/1.5 *.36, blu 15 1.5/.2 *.09' }, { pitch: 16 }],
    RUNGS,
    RUNGS,
  ],
});

// banners, shop signs and an organ's case: a field or a board, and the motifs (procEmblems.js) drawn on it
const MARBLE_FIGURE = (marble, vein, more, motif) => ['case', { marble, ...more, vein }, { ground: 'marble', border: 2, motifs: [motif] }];
Object.assign(RECORDS, {
  57: [
    ['banner', { field: 'grs 10.4 .8/.7', gold: 'ylw 8.4 3.8/1.8', red: 'red 8.6 2.6/3.9', dark: 'org 10.5 1.2/.2' }, { border: 3, motifs: [['dragon', 0.14, 0.1, 0.86, 0.9]] }],
    ['banner', { field: 'ylw 12.4 .8/.8', gold: '=field', grey: 'gry 1 .5/5 *.83, lav 1.5 .4/2.4 *.17' }, { border: 4, borderPart: 'grey', motifs: [['moon', 0.12, 0.12, 0.88, 0.88]] }],
    ['banner', { field: 'mau 12.1 .5/1.2', trim: 'fir 12.6 2.9/.2', blue: 'blu 8.8 3.8/.2', gold: 'ylw 4.5 1/4.9' }, { border: 2, motifs: [['shield', 0.12, 0.08, 0.88, 0.94]] }],
    ['banner', { field: 'org 12 .3/.3', glow: 'lav 8.7 5/3.2', gold: 'ylw 4.9 2.1/3.5' }, { layout: 'quarters', motifs: [['disc', 0.06, 0.06, 0.44, 0.44], ['disc', 0.56, 0.56, 0.94, 0.94]] }],
    ['banner', { field: 'red 4 .2/.2', field2: 'fir 9 .2/.2', gold: 'ylw 6.9 2.4/3.8' }, { layout: 'tierce', border: 3, motifs: [['bull', 0.12, 0.22, 0.88, 0.78]] }],
    ['banner', { field: 'blu 7 .3/.3', field2: 'grs 9.4 .4/.2', gold: 'ylw 10.9 4.5/1.5', dark: 'org 15 .7/.2' }, { layout: 'pale', border: 2, motifs: [['crow', 0.2, 0.18, 0.8, 0.85]] }],
    ['banner', { field: 'mau 10 .4/.4', glow: 'mau 8.5 5/3.2', gold: 'ylw 6.9 2.6/5', red: 'fir 2 1/1' }, { layout: 'quarters', motifs: [['lamp', 0.06, 0.1, 0.44, 0.44], ['lamp', 0.56, 0.56, 0.94, 0.9]] }],
    ['banner', { field: 'ylw 14.7 .3/3.2', glow: 'ylw 7.4 4.4/5', gold: '=glow', red: 'red 6.6 4.9/2.5 *.61, fir 10.9 5/5 *.39' }, { layout: 'quarters', motifs: [['flames', 0.06, 0.06, 0.44, 0.44], ['flames', 0.56, 0.56, 0.94, 0.94]] }],
  ],
  92: [
    ['case', { wood: 'pch 13.4 1.8/.2 *.83, snd 13.4 1.2/.2 *.17', keys: 'gry 3.5 .2/3.5', dark: '=wood' }, { motifs: [['keyboard', 0.04, 0.45, 0.96, 0.95]] }],
    ['case', { gold: 'ylw 6.5 .4/3.3' }, { ground: 'gold', motifs: [['pipes', 0, 0, 1, 1]] }],
    ['case', { wood: 'pch 13.4 2/.2 *.87, snd 12.7 1.2/.3 *.13', gold: 'ylw 6.4 .2/3.3' }, { motifs: [['pipes', 0.38, 0, 0.62, 1]] }],
    ['case', { wood: 'pch 15 1/.2 *.52, snd 14.5 1.7/.8 *.48', dark: 'org 9.3 1.4/.5', bone: 'gry 11.8 5/.9 *.93, lav 13.8 .3/.4 *.07' }, { motifs: [['skeleton', 0.1, 0.04, 0.9, 0.97]] }],
    ['case', { wood: 'pch 15 1.2/.2 *.63, snd 13.8 1.3/.2 *.37', gold: 'org 10.1 1.7/1' }, { motifs: [['ankh', 0.32, 0.2, 0.68, 0.62]] }],
    ['grain', { wood: 'snd 15 2.1/.2 *.5, pch 13.5 .5/5 *.3, org 8.5 .2/2.2 *.15, red 14 .2/.2 *.05' }],
    ['case', { wood: 'pch 15 1.3/.2 *.6, snd 15 1/.2 *.4', body: 'snd 9 2.5/2 *.8, pch 12 2/1 *.2', armour: 'gry 12.7 4.2/.2 *.79, lav 13.8 .4/.3 *.21' }, { motifs: [['figure', 0.12, 0.03, 0.88, 0.97]] }],
    ['case', { wood: 'pch 15 1.2/.2 *.63, snd 13.8 1.3/.2 *.37', dark: 'org 8.3 .2/1.6', gold: '=wood', red: '=wood' }, { motifs: [['eye', 0.25, 0.3, 0.75, 0.48]] }],
    MARBLE_FIGURE('mau 6.3 1.4/.8', 'snd 9.2 2/1.2 *.76, pch 7.3 .2/2.9 *.24', { gold: 'fir 5.4 4.3/.2 *.5, red 12 .2/.2 *.5' }, ['ankh', 0.38, 0.22, 0.62, 0.5]),
    MARBLE_FIGURE('mau 5.7 .9/2', 'snd 7.4 .3/2.9 *.85, pch 8.5 2.6/5 *.15', { bone: 'gry 11.9 5/.7 *.96, lav 14 .2/.2 *.04', dark: 'org 8.9 1.2/.6' }, ['skeleton', 0.1, 0.04, 0.9, 0.97]),
    MARBLE_FIGURE('mau 5.7 .9/2.1', '=body', { body: 'snd 8.5 2.5/2.6 *.88, pch 13 5/1.2 *.12', armour: 'gry 12 4.4/.6' }, ['figure', 0.12, 0.03, 0.88, 0.97]),
    MARBLE_FIGURE('mau 7.1 1.6/2.4', 'snd 11.3 2.6/1.3 *.83, pch 11.5 2.1/.8 *.17', {}, null),
    ['grain', { wood: 'pch 15 1.2/.2 *.74, snd 13.5 1/.3 *.26' }],
  ],
  333: [
    ['sign', { wood: 'snd 7.1 1.7/2.1', gold: 'ylw 12.9 4/.4', grey: 'gry 6.1 3.2/4.5 *.86, lav 4.5 1.8/.3 *.14' }, { ankh: true, motif: 'ring' }],
    ['sign', { wood: 'snd 7.8 2.2/1.1', gold: 'ylw 12.9 4/.4', teal: 'tea 10.3 .3/.3' }, { ankh: true, motif: 'triangle' }],
    ['sign', { wood: 'snd 11 2.2/.5', grey: 'gry 10.8 5/.8', teal: 'tea 10.1 4.4/2.5', green: 'grs 2.4 1/4.5', red: 'fir 9.9 5/4.8 *.66, mau 4.5 .3/2.3 *.22, red .2 .3/.4 *.12' }, { motif: 'flask', at: [0.3, 0.02, 0.7, 0.98] }],
    ['sign', { wood: 'snd 10.3 1.9/1.2 *.85, pch 14.9 3.1/.2 *.15', blue: 'blu 10.4 .9/5', dark: '=wood' }, { motif: 'clothes', at: [0.15, 0.08, 0.85, 0.95] }],
    ['sign', { wood: 'snd 10.3 1.8/.9', dark: 'org 14.5 1.6/.2', gold: 'ylw 11.5 3.3/5', red: 'red 12.6 3.1/.2' }, { motif: 'eye', at: [0.2, 0.12, 0.8, 0.88] }],
    ['sign', { wood: 'pch 13.7 2.5/.2 *.85, snd 14.4 .6/.4 *.15', dark: 'org 12 2.6/5', gold: 'ylw 10.9 2.5/1.5' }, { ankh: true, motif: 'anvil' }],
    ['sign', { wood: 'pch 13.7 2.1/.2 *.85, snd 14.6 1/.2 *.15', gold: 'ylw 10.9 2.5/1.5', grey: 'gry 4.7 5/5', green: 'grs 8.6 2.8/1.7' }, { ankh: true, motif: 'lily' }],
    ['sign', { wood: 'pch 15 1.3/.2 *.52, snd 13 1.1/1 *.48', gold: 'ylw 14 5/2', red: 'red 11.5 3.6/.2', dark: '=wood' }, { motif: 'helm', at: [0.32, 0.04, 0.68, 0.96] }],
    ['sign', { wood: 'pch 15 1.2/.2 *.6, snd 13.5 1.3/.6 *.4', gold: 'ylw 14 4.8/.7', blue: 'blu 8.9 .4/3.6' }, { motif: 'amulet', at: [0.3, 0.04, 0.7, 0.96] }],
    ['sign', { wood: 'snd 15 1.2/.2 *.78, pch 14.3 .8/3.6 *.22', gold: 'ylw 7.2 1.9/3.3', grey: 'gry .1 5/5 *.88, lav 1.5 1.4/1.4 *.12', green: 'grs 2.5 .3/2.8 *.73, sag 1.5 .3/2 *.27' }, { motif: 'tankard', at: [0.04, 0.04, 0.96, 0.96] }],
    ['sign', { wood: 'pch 13.4 3.6/.7 *.79, snd 9.9 3.8/3.3 *.21', gold: 'ylw 10.9 2.5/1.5', hand: '=wood' }, { ankh: true, motif: 'hand' }],
    ['sign', { wood: 'pch 11.3 1.7/1.8', gold: 'ylw 10.9 3.7/2.1', red: 'red 6.4 .2/1.3' }, { ankh: true, motif: 'horn' }],
    ['sign', { wood: 'pch 7.6 .3/2 *.79, snd 14.6 2.5/.2 *.1, org 5 .3/5 *.07, rbr 7 .2/.2 *.05', gold: 'ylw 9.4 5/1.7', hand: '=wood' }, { motif: 'coins', at: [0.25, 0.04, 0.75, 0.96] }],
    ['sign', { wood: 'pch 8.2 .9/3.4 *.89, org 6.2 .7/.4 *.06, rbr 7 .2/.2 *.05', gold: 'ylw 1.5 .2/4.3' }, { motif: 'letters', at: [0.04, 0.04, 0.96, 0.96] }],
    ['sign', { wood: 'snd 10.7 2.1/.9', gold: 'ylw 12.8 2.3/.2' }, { motif: 'scales', at: [0.18, 0.04, 0.82, 0.96] }],
    ['sign', { wood: 'pch 14.5 1.8/.2 *.45, snd 15 3/.2 *.44, rbr 11.1 .4/.5 *.12', gold: 'ylw 15 4.9/.2', grey: 'gry 8.8 5/5 *.58, lav 3.1 2.2/5 *.42', red: 'red 12.8 .3/.6 *.88, mau 8.5 2.4/.2 *.12' }, { ankh: true, motif: 'hourglass' }],
    ['sign', { wood: 'pch 14.5 1.5/.2 *.45, snd 15 1.5/.2 *.4, rbr 11.2 .5/.4 *.15', gold: 'ylw 15 4.5/.2', grey: 'gry 8.1 5/4.2 *.86, lav 3.2 1.1/.8 *.14', red: 'red 13.2 .4/.4' }, { ankh: true, motif: 'dagger' }],
    ['sign', { wood: 'snd 7.8 1/2.3 *.8, pch 11.6 .2/.3 *.11, org 3.8 5/.5 *.09', green: 'sag 12.6 1.1/.5 *.55, grs 7.5 .2/2.1 *.45', grey: 'gry 5.4 .2/2.6', gold: 'ylw 5.5 .3/5' }, { motif: 'books', at: [0.08, 0.06, 0.92, 0.96] }],
    ['sign', { wood: 'snd 8.3 1.2/.7 *.83, org 2.6 1.6/.2 *.1, pch 11.6 .3/.8 *.07', grey: 'lav 14 3.1/.3 *.53, gry 10.8 1.9/5 *.47', dark: 'org 10.9 5/.4', blue: 'blu 12.7 .6/1.6' }, { motif: 'arms', at: [0.12, 0.04, 0.88, 0.96] }],
  ],
});

// the keeps' walls: a face of coursed stone, its corner stones, pilasters, and a slit window
const QUOIN = 'gry 10.6 2/1.6 *.67, lav 11.9 4/1.3 *.29, org 8.2 .2/2.1 *.04';
const SLIT = 'org 9 .2/.2 *.9, gry 13 .2/.2 *.1';
const KEEP = (face, lay, post, pilasters, glass = SLIT, quoin = QUOIN) => [
  ['dungeon', { grey: face, dark: '=grey', quoin, post }, { ...lay, quoins: 10, pilasters }],
  ['dungeon', { grey: face, dark: '=grey', post }, { ...lay, pilasters }],
  ['dungeon', { grey: face, dark: '=grey', post }, { ...lay, pilasters }],
  ['dungeon', { grey: face, dark: '=grey', post, frame: quoin, glass }, { ...lay, pilasters, window: [0.36, 0.26, 0.64, 0.62] }],
];
const ASHLAR = { lay: 'blocks', rows: 11, widths: [12, 24], gap: 1, toneVar: 0.35 };
const DARK_FACE = 'lav 13.4 2.5/.7 *.71, gry 11.7 .4/1.8 *.18, org 11.5 5/.2 *.11';
Object.assign(RECORDS, {
  131: KEEP('gry 11 1.2/1.1 *.8, lav 12.5 2.5/.8 *.18, tea 14 .2/1 *.02', ASHLAR, 'gry 10.9 1.7/1.2 *.72, lav 12.4 2.4/1 *.24, org 8.1 .3/2.5 *.04', [[0.88, 5]]),
  133: KEEP(DARK_FACE, ASHLAR, DARK_FACE, [], 'org 9.2 .5/.2 *.68, gry 13.2 .6/.5 *.24, lav 14.5 3.9/.2 *.08'),
  149: KEEP('lav 9 .6/1.2 *.66, gry 11 1.5/1.3 *.34', { lay: 'blocks', rows: 4, widths: [64, 64], gap: 1, toneVar: 0.2 }, 'lav 8.4 .2/2.9 *.49, gry 10.4 .2/1.7 *.47, tea 13.7 .2/.8 *.04', [[0.06, 5], [0.9, 5]]),
  156: KEEP('gry 12 2.8/1.5 *.47, lav 11.4 .2/3.2 *.23, org 8.3 5/.4 *.16, grs 11.9 2.7/1.3 *.11, tea 15 .7/.2 *.03', { lay: 'cobbles', cx: 6, cy: 12, gap: 1.2 }, 'gry 11.5 1.4/.9 *.46, lav 12.2 2.2/2.1 *.31, org 8.1 5/1.7 *.13, grs 12.6 1.5/.2 *.1', [[0.04, 5], [0.9, 5]]),
  349: KEEP(DARK_FACE, ASHLAR, DARK_FACE, [], 'org 9.2 .5/.2 *.68, gry 13.2 .6/.5 *.24, lav 14.5 3.9/.2 *.08'),
  351: KEEP('gry 11 .5/1.3 *.92, lav 12 .2/.2 *.05, tea 14 .2/.2 *.03', { lay: 'blocks', rows: 7, widths: [16, 30], gap: 1.2, toneVar: 0.35 }, 'gry 10.3 .2/.9 *.95, lav 12 .2/.2 *.05', [], 'gry 14.2 .7/.4', 'gry 10.4 1.6/1.7 *.66, lav 12.5 4.3/.3 *.23, blu 12.4 .2/2.7 *.11'),
  331: [
    ['dungeon', { grey: 'gry 8.9 1.8/3.9 *.9, lav 11.4 .2/2 *.1', warm: 'snd 15 4.3/.2 *.5, mau 13.2 5/5 *.35, pch 13.2 .3/2.5 *.15', dark: 'org 10.7 1.2/.2' }, { lay: 'cobbles', stones: ['grey', 'warm'], cx: 6, cy: 7, gap: 1.4 }],
    ['dungeon', { grey: 'gry 10.6 2.6/2.3 *.81, lav 11.5 .2/.9 *.1, tea 14.1 .2/.3 *.09', warm: 'mau 15 2.6/.2 *.43, snd 15 3.9/.2 *.29, rbr 14.4 .2/1 *.19, pch 12.5 .2/1.8 *.09', dark: '=grey', hole: 'org 14.4 .8/.3' }, { lay: 'cobbles', stones: ['grey', 'warm'], cx: 6, cy: 7, gap: 1.2, breach: true }],
    ['door', { wood: 'snd 15 2.2/.2 *.6, pch 13.5 .3/1 *.29, red 14 .2/.2 *.06, mau 15 2.6/.2 *.05', moss: 'sag 12.3 1.7/1.2 *.95, grs 13 .4/.4 *.05', metal: 'gry 11.6 3.2/2.1 *.85, lav 11.5 .2/1.5 *.15', dark: 'org 10.6 1.5/.2' }, { rails: [[0.15, 6], [0.85, 6]], stiles: 6, straps: [0.15, 0.85], moss: 0.18 }],
    ['dungeon', { grey: 'gry 11.9 3.1/2.1 *.75, lav 11.5 .2/2.1 *.15, tea 13.9 .2/.4 *.07, blu 15 .2/.2 *.03', warm: 'snd 15 3.6/.2 *.49, mau 15 3.4/.2 *.37, pch 12.6 .2/5 *.14', dark: '=grey', hole: 'org 13.5 2.8/.4' }, { lay: 'cobbles', stones: ['grey', 'warm'], cx: 6, cy: 10, gap: 1.2, breach: true }],
  ],
});

/** A record's materials by part, each drawn in its shade rule's proportions; a rule `=part` ranks with that part as
 *  one, so a joint takes its stone's darkest shades. `more` names plain materials beside them. */
function partMats(rules, more = []) {
  const made = {};
  const list = [];
  for (const [part, text] of Object.entries(rules)) {
    // a part with no rule is the material of its name, as procRamps.js gives it (a fire keeps its own light)
    if (text === null) {
      list.push(part);
      continue;
    }
    const spec = text.startsWith('=') ? made[text.slice(1)] : shadeSpec(text);
    made[part] = spec;
    list.push([part, RAMPS.stone, spec.runs, spec.counts]);
  }
  return materials([...list, ...more]);
}

/** The kinds a record may be painted as: each lays its parts on the surface. */
const KINDS = {
  earth(surf, mats, ctx, opts) {
    mottle(surf, { mat: mats.earth, base: 0.5, amp: 0.3, cells: 6, fine: 0.2, texel: 0.15, bump: 1.4, seed: ctx.seed });
    if (mats.patch !== undefined) fleck(surf, { from: mats.earth, to: mats.patch, share: opts.patches, size: opts.size, seed: ctx.seed + 1 });
  },
  straw(surf, mats, ctx) {
    straw(surf, { mat: mats.straw, seed: ctx.seed, strands: 28, rows: 3, course: 21, seam: 0.12 });
  },
  sod(surf, mats, ctx) {
    mottle(surf, { mat: mats.earth, base: 0.5, amp: 0.2, cells: 6, fine: 0.1, texel: 0.1, bump: 0.4, seed: ctx.seed });
    tufts(surf, { mat: mats.leaf, seed: ctx.seed + 1, across: 7, down: 8, len: 6.5, blades: 5, width: 2.4 });
  },
  tabs(surf, mats, ctx, opts) {
    tabs(surf, { mat: mats.tab, gapMat: mats.gap, rows: 4, perRow: 6, seed: ctx.seed, ...opts });
  },
  courses(surf, mats, ctx, opts) {
    const bands = (opts.bands ?? []).map(([y0, y1, lift, part]) => [y0, y1, lift ?? 0, part ? mats[part] : undefined]);
    courses(surf, { mat: mats.brick ?? mats.band, mortar: mats.mortar, bandMat: mats.band, bands, seed: ctx.seed });
  },
  door(surf, mats, ctx, opts) {
    doorLeaf(surf, mats, { seed: ctx.seed, ...opts });
    // an old door greened with damp along its boards
    if (opts.moss) fleck(surf, { from: mats.wood, to: mats.moss, share: opts.moss, size: 2, seed: ctx.seed + 4 });
  },
  clad(surf, mats, ctx, opts) {
    cladDoor(surf, mats, { seed: ctx.seed, ...opts });
  },
  iron(surf, mats, ctx, opts) {
    ironDoor(surf, mats, { seed: ctx.seed, ...opts });
  },
  exit(surf, mats, ctx) {
    exitWay(surf, mats, { seed: ctx.seed });
  },
  archway(surf, mats, ctx) {
    blocks(surf, { mat: mats.stone, mortar: mats.dark, rows: Math.round(ctx.height / 10), widths: [10, 18], gap: 1, bevel: 1, seed: ctx.seed, base: 0.5, toneVar: 0.2, relief: 0.8 });
    arch(surf, ctx.width * 0.22, ctx.width * 0.78, ctx.height * 0.3, ctx.height, { inner: mats.dark, ring: mats.stone, ringW: 4, depth: 3, innerTone: 0.2, fade: 0.3, seed: ctx.seed });
  },
  dungeon(surf, mats, ctx, opts) {
    const seed = ctx.seed;
    const stones = (opts.stones ?? ['grey']).map((part) => mats[part]);
    const joint = mats[opts.joint ?? 'dark'] ?? stones[0];
    // a frame's or a band's wood is laid first, so the stone inside it is laid in its own box
    const edge = opts.frame ?? 0;
    // a picture inset in a clear border lays its stones inside the border alone
    const pad = edge + (opts.inset ?? 0);
    const inner = { x0: pad, y0: pad || (opts.bands ?? 0), x1: ctx.width - pad, y1: ctx.height - (pad || (opts.bands ?? 0)) };
    const lay = { mats: stones, mat: stones[0], mortar: joint, seed, base: 0.5 };
    if (opts.lay === 'cobbles') rubble(surf, { ...lay, cx: opts.cx ?? 5, cy: opts.cy ?? 3, dome: opts.dome ?? 0.8, gap: opts.gap ?? 1.4, toneVar: 0.15, mortarTone: opts.mortarTone ?? 0.3, relief: 0.8, bevel: 2 }, inner);
    else if (opts.lay === 'flags') rubble(surf, { ...lay, cx: opts.cx ?? 5, cy: opts.cy ?? 5, flat: true, gap: opts.gap ?? 1, bevel: 0.8, relief: 0.4, toneVar: 0.1, jitter: opts.jitter, warp: opts.warp }, inner);
    else if (opts.lay === 'blocks') blocks(surf, { ...lay, rows: opts.rows ?? 2, widths: opts.widths ?? [16, 28], gap: opts.gap ?? 1, bevel: 1.2, toneVar: opts.toneVar ?? 0.15, relief: 0.8, bond: opts.bond, mortarTone: 0.2, round: opts.round, dome: opts.dome }, inner);
    else if (opts.lay === 'slab') crag(surf, { mat: stones[0], seed, cells: 3, rows: 4, sharp: 6, amp: 0.3, cloud: 0.5, relief: 0.4, bump: 0.3, base: 0.5 }, inner);
    else mottle(surf, { mat: stones[0], base: 0.5, amp: 0.3, cells: opts.streaks ? 8 : 5, fine: 0.15, texel: 0.12, bump: 0.8, seed }, inner);
    if (opts.streaks) surf.each((x, y, i) => (surf.tone[i] += (fbm(seed + 4, x, y * 0.1, ctx.width, ctx.height, { cells: 12, octaves: 2 }) - 0.5) * 0.8));
    for (const [part, share, size] of opts.patches ?? []) fleck(surf, { from: stones[0], to: mats[part], share, size, seed: seed + 3 });
    if (opts.moss) for (const stone of stones) fleck(surf, { from: stone, to: mats.moss, share: opts.moss, size: opts.mossSize ?? 2, seed: seed + 5 });
    if (opts.drips) drips(surf, { mat: mats.moss, count: opts.drips, len: opts.dripLen ?? 4, size: opts.dripSize, seed: seed + 6 });
    if (opts.spots) fleck(surf, { from: stones[0], to: joint, share: opts.spots, size: 1.5, seed: seed + 7 });
    // a slab's lip along every joint, lit all round as a carved border is, not only on the light's side
    if (opts.lip) {
      const reach = Math.round(opts.lip * surf.ss);
      const near = new Uint8Array(surf.mat.length);
      for (let gridY = 0; gridY < surf.gh; gridY++)
        for (let gridX = 0; gridX < surf.gw; gridX++) {
          if (surf.mat[gridY * surf.gw + gridX] !== joint) continue;
          for (let step = -reach; step <= reach; step++) near[surf.grid(gridX + step, gridY)] = near[surf.grid(gridX, gridY + step)] = 1;
        }
      surf.each((x, y, i) => {
        if (near[i] && surf.mat[i] !== joint) surf.tone[i] += 0.35;
      });
    }
    // a slab sunk in its bands: a dark line round it, where the bands' shadow falls
    if (opts.rim)
      surf.each(
        (x, y, i) => {
          if (Math.min(x + 0.5 - inner.x0, inner.x1 - x - 0.5, y + 0.5 - inner.y0, inner.y1 - y - 0.5) >= opts.rim) return;
          surf.mat[i] = joint;
          surf.tone[i] = 0.2 + speckle(seed, x, y) * 0.05;
          surf.height[i] = -0.5;
        },
        inner.x0,
        inner.y0,
        inner.x1,
        inner.y1,
      );
    const wood = mats.wood;
    const timber = (x0, y0, x1, y1) => box(x0, y0, x1, y1, (x, y, relU, relV) => surf.put(x, y, { mat: wood, tone: 0.5 + (fbm(seed + 8, x, y, ctx.width, ctx.height, { cells: 6, octaves: 3 }) - 0.5) * 0.5 + (x1 - x0 < y1 - y0 ? 0.3 - relU * 0.6 : 0.3 - relV * 0.6) * 0.5, height: 3 }));
    if (edge) frame(surf, edge, { mat: wood, base: 0.5, seed });
    if (opts.cross) {
      const half = edge * 0.6;
      timber(ctx.width / 2 - half, 0, ctx.width / 2 + half, ctx.height);
      timber(0, ctx.height / 2 - half, ctx.width, ctx.height / 2 + half);
    }
    if (opts.bands) for (const y0 of [0, ctx.height - opts.bands]) timber(0, y0, ctx.width, y0 + opts.bands);
    for (const x of opts.posts ?? []) timber(x - 2.5, 0, x + 2.5, ctx.height);
    // a keep's corner stones up the left edge, long and short by turns, and its pilasters standing proud
    if (opts.quoins)
      surf.each((x, y, i) => {
        const course = Math.floor((y + 0.5) / 9);
        const reach = course % 2 ? opts.quoins * 0.6 : opts.quoins;
        if (x + 0.5 > reach) return;
        const joint = wrap(y + 0.5, 9) < 1 || x + 0.5 > reach - 1;
        surf.mat[i] = joint && mats.dark !== undefined ? mats.dark : mats.quoin;
        surf.tone[i] = joint ? 0.15 : 0.6 + (hash01(seed, course) - 0.5) * 0.3 + speckle(seed, x, y) * 0.1;
        surf.height[i] = joint ? 0 : 2;
      });
    for (const [share, width] of opts.pilasters ?? [])
      box(share * ctx.width - width / 2, 0, share * ctx.width + width / 2, ctx.height, (x, y, relU) => surf.put(x, y, { mat: mats.post, tone: 0.55 + Math.sin(relU * Math.PI) * 0.2 - (relU > 0.8 ? 0.25 : 0), height: 3 }));
    let glazed = false;
    if (opts.window) {
      const [x0, y0, x1, y1] = opts.window;
      windowAt(surf, x0 * ctx.width, y0 * ctx.height, x1 * ctx.width, y1 * ctx.height, { kind: 'slit', frame: mats.frame ?? stones[0], frameTone: 0.75, glass: mats.glass, frameW: 3, seed });
      glazed = true;
    }
    // rock wet at its foot: the lower share of the face turned to the part, its edge ragged and dithered
    if (opts.foot) {
      const [part, share, reach] = opts.foot;
      surf.each((x, y, i) => {
        const line = ctx.height * (1 - share) + (fbm(seed + 10, x, 0, ctx.width, ctx.height, { cells: 4, octaves: 3 }) - 0.5) * reach;
        if (y + 0.5 - line > (hash01(seed + 11, x, y) - 0.5) * reach) surf.mat[i] = mats[part];
      });
    }
    if (opts.breach) ellipse(ctx.width / 2, ctx.height / 2, ctx.width * 0.4, ctx.height * 0.36, (x, y, relU, relV) => surf.put(x, y, { mat: mats.hole, tone: 0.2 + Math.hypot(relU, relV) * 0.4, height: -3 }));
    // ivy [x share, spread, reach share, stems] climbing from the foot
    if (opts.ivy) {
      const [share, spread, reach, stems] = opts.ivy;
      ivy(surf, { mat: mats.moss, stemMat: mats.stem, x: share * ctx.width, spread, reach: reach * ctx.height, stems, seed: seed + 9, leaves: 0.9, fan: 4 });
    }
    if (opts.inset)
      surf.each((x, y, i) => {
        if (Math.min(x + 0.5, ctx.width - x - 0.5, y + 0.5, ctx.height - y - 0.5) < opts.inset) surf.alpha[i] = 0;
      });
    return glazed;
  },
  banner(surf, mats, ctx, opts) {
    banner(surf, opts.borderPart ? { ...mats, border: mats[opts.borderPart] } : mats, { seed: ctx.seed, ...opts });
  },
  case(surf, mats, ctx, opts) {
    const ground = mats[opts.ground ?? 'wood'];
    figure(surf, { mat: ground, seed: ctx.seed, pitch: 4, warp: 8 });
    if (opts.ground === 'marble') fleck(surf, { from: ground, to: mats.vein, share: 0.48, size: 3, seed: ctx.seed + 1 });
    if (opts.border) frame(surf, opts.border, { mat: ground, base: 0.3, lift: 1 });
    for (const motif of opts.motifs ?? []) if (motif) MOTIFS[motif[0]](surf, mats, [motif[1] * ctx.width, motif[2] * ctx.height, motif[3] * ctx.width, motif[4] * ctx.height], ctx.seed);
  },
  sign(surf, mats, ctx, opts) {
    const { width, height } = ctx;
    figure(surf, { mat: mats.wood, seed: ctx.seed, pitch: 3, warp: 5 });
    if (opts.ankh) MOTIFS.ankh(surf, mats, [width * 0.05, height * 0.06, width * 0.3, height * 0.94]);
    const [x0, y0, x1, y1] = opts.at ?? [0.38, 0.08, 0.94, 0.92];
    MOTIFS[opts.motif](surf, mats, [x0 * width, y0 * height, x1 * width, y1 * height], ctx.seed);
  },
  foliage(surf, mats, ctx, opts) {
    foliage(surf, mats, { seed: ctx.seed, ...opts });
  },
  pillory(surf, mats, ctx) {
    figure(surf, { mat: mats.wood, seed: ctx.seed, dir: 'h' });
    // a board with a hole for the neck between two for the wrists
    for (const [share, rad] of [
      [0.25, 2.5],
      [0.5, 5],
      [0.75, 2.5],
    ])
      ellipse(share * ctx.width, ctx.height / 2, rad, rad * 1.6, (x, y) => surf.put(x, y, { mat: mats.back, tone: 0.2, height: -2 }));
  },
  porthole(surf, mats, ctx, opts) {
    timberWork(surf, mats, { seed: ctx.seed, ...opts });
    const midX = ctx.width * 0.4,
      midY = ctx.height / 2;
    ellipse(midX, midY, 13, 11, (x, y, relU, relV) => {
      const dist = Math.hypot(relU, relV);
      surf.put(x, y, dist < 0.55 ? { mat: mats.dark, tone: 0.2, height: -2 } : { mat: mats.metal, tone: 0.7 - (relU + relV) * 0.25, height: 2 + (1 - dist) * 2 });
    });
  },
  barrel(surf, mats, ctx) {
    barrelSide(surf, mats, { seed: ctx.seed });
  },
  grave(surf, mats, ctx, opts) {
    gravestone(surf, mats, { seed: ctx.seed, ...opts });
  },
  gore(surf, mats, ctx, opts) {
    crag(surf, { mat: mats.stone, seed: ctx.seed, cells: 3, rows: 4, sharp: 6, amp: 0.3, cloud: 0.5, relief: 0.4, bump: 0.3, base: 0.5 });
    gore(surf, mats, { seed: ctx.seed, ...opts });
  },
  plated(surf, mats, ctx, opts) {
    plates(surf, { mat: mats.metal, nx: 1, ny: 3, seed: ctx.seed, base: 0.5 }, { x0: 8, y0: 0, x1: ctx.width - 8, y1: ctx.height });
    // a riveted upright down each side
    for (const x0 of [0, ctx.width - 8])
      box(x0, 0, x0 + 8, ctx.height, (x, y, relU) => surf.put(x, y, { mat: mats.metal, tone: 0.45 + Math.sin(relU * Math.PI) * 0.2 + (Math.abs(relU - 0.5) < 0.15 && wrap(y, 8) < 1.5 ? 0.3 : 0), height: 3 }));
    if (!opts.window) return false;
    const [x0, y0, x1, y1] = opts.window;
    windowAt(surf, x0 * ctx.width, y0 * ctx.height, x1 * ctx.width, y1 * ctx.height, { kind: 'arch', panes: 'cross', frame: mats.metal, glass: mats.glass, lead: mats.metal, frameW: 2, seed: ctx.seed });
    return true;
  },
  tracery(surf, mats, ctx, opts) {
    tracery(surf, mats, { seed: ctx.seed, ...opts });
  },
  wares(surf, mats, ctx, opts) {
    wares(surf, mats, { seed: ctx.seed, ...opts });
  },
  notice(surf, mats, ctx, opts) {
    notice(surf, mats, { seed: ctx.seed, ...opts });
  },
  rings(surf, mats, ctx) {
    endGrain(surf, mats, { seed: ctx.seed });
  },
  wheel(surf, mats, ctx) {
    wheel(surf, mats, { seed: ctx.seed });
  },
  slats(surf, mats, ctx, opts) {
    slats(surf, mats, { seed: ctx.seed, ...opts });
  },
  hearth(surf, mats, ctx, opts) {
    hearth(surf, mats, { seed: ctx.seed, frame: ctx.frame, ...opts });
  },
  timber(surf, mats, ctx, opts) {
    return timberWork(surf, mats, { seed: ctx.seed, ...opts });
  },
  grain(surf, mats, ctx, opts) {
    figure(surf, { mat: mats.wood, seed: ctx.seed, ...opts });
  },
  joinery(surf, mats, ctx, opts) {
    joinery(surf, mats, { seed: ctx.seed, ...opts });
  },
  bed(surf, mats, ctx, opts) {
    bedding(surf, mats, { seed: ctx.seed, ...opts });
  },
  shield(surf, mats, ctx) {
    roundShield(surf, mats, { seed: ctx.seed });
  },
  hay(surf, mats, ctx) {
    straw(surf, { mat: mats.straw, seed: ctx.seed, strands: Math.round(ctx.width / 1.5), rows: 4, amp: 0.6, cloud: 0.4 });
  },
  bars(surf, mats, ctx, opts) {
    ironBars(surf, mats, { seed: ctx.seed, ...opts });
  },
  kilim(surf, mats, ctx) {
    courses(surf, { mat: mats.ground, seed: ctx.seed, rowH: 4, widths: [6, 9] });
    diamonds(surf, { fill: mats.fill, edge: mats.edge, centres: [ctx.height / 4, (ctx.height * 3) / 4], halfW: 48, halfH: 36, inner: 0.89, seed: ctx.seed });
  },
};

/** A record painted by its kind: `{ surf, mats, finish }`. A roof stands wholly above the eaves, so a winter's snow
 *  lies over all of it, as Daggerfall's snowed roofs are white. @param {any} ctx @param {any[]} recipe */
function paintRecord(ctx, [kind, rules, opts = {}]) {
  const roof = ctx.archive % 100 === 69;
  const mats = partMats(roof ? { ...rules, snow: SNOW } : rules, ['black']);
  const surf = new Surface(ctx.width, ctx.height);
  const glazed = KINDS[kind](surf, mats, ctx, opts) === true;
  if (roof) {
    let low = Infinity;
    for (const hgt of surf.height) low = Math.min(low, hgt);
    for (let i = 0; i < surf.height.length; i++) surf.height[i] += 0.05 - low;
  }
  return { surf, mats, finish: { strength: 0.8, ...(opts.finish ?? {}) }, window: glazed && ctx.uses.has('window') };
}

/** A solid colour: archive 0's record is that palette index, archive 1's the index past 128. */
function paintSolid(ctx) {
  const index = (ctx.archive === 1 ? 128 : 0) + ctx.record;
  const data = new Uint8Array(ctx.width * ctx.height * 4);
  for (let i = 0; i < ctx.width * ctx.height; i++) {
    data[i * 4] = PALETTE_RGB[index * 3];
    data[i * 4 + 1] = PALETTE_RGB[index * 3 + 1];
    data[i * 4 + 2] = PALETTE_RGB[index * 3 + 2];
    data[i * 4 + 3] = 255;
  }
  return { picture: { width: ctx.width, height: ctx.height, data } };
}

/** The records whose original is another record's, texel for texel: each is that record's picture, painted from its
 *  seed as well as its recipe, so the two are alike on every face that wears them. */
const SAME = { '120.0': [424, 4], '120.2': [423, 2], '320.3': [324, 3], '420.4': [20, 4], '19.4': [424, 4], '119.1': [22, 4], '319.2': [119, 2], '319.4': [320, 1], '419.0': [22, 4], '419.3': [420, 3], '419.4': [23, 4], '168.3': [120, 3], '468.2': [68, 2], '468.9': [68, 9] };

/** Paint a thing: `{ surf, mats, finish }` or `{ picture }` (a solid colour), or null for an archive it does not know. */
export function paintThing(ctx) {
  const same = SAME[`${ctx.archive}.${ctx.record}`];
  if (same) return paintThing({ ...ctx, archive: same[0], record: same[1], seed: wallSeed(same[0], same[1]) });
  const { archive, record } = ctx;
  if (archive === 0 || archive === 1) return paintSolid(ctx);
  const recipe = RECORDS[archive]?.[record];
  if (recipe) return paintRecord(ctx, recipe);
  return null;
}
