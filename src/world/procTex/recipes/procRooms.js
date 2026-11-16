// @ts-check
// The rooms: every interior texture set in its four climates - three walls (the third with its window), a floor and a
// ceiling - each family written as a few words: the wall's upper face and its wainscot, a timber grid of panels,
// pillars, trims, the window; the floor's and the ceiling's kind. And the marble floors, and the paintings hung on
// the walls.
import { Surface, ellipse, stroke, polygon } from '../procSurface.js';
import { materials, shadeSpec, RAMPS } from '../procRamps.js';
import { hash01, fbm, smooth } from '../procNoise.js';
import { trowel, plaster, mottle, blocks, rubble, planks, marble, tiles, cracks, grime } from '../procMaterials.js';
import { timberFrame, band, windowAt, pillar, reliefFace, runes, shelves, frame } from '../procFeatures.js';

/**
 * Each set's family by archive: `upper` and `lower` the wall's faces (`[face, material, shades]`, the shade rule
 * optional; no lower, the upper runs down), `split` where they meet; `grid` a timber grid of panels; `posts` a timber
 * post at each side and `rails` beams across at these heights; `pillars` stone ones; `top` and `foot` trims; `runes` a carved band; `window` its kind; `floor`
 * and `ceiling` as the faces are (a second material and rule after, for a floor of two); `tones` other materials'
 * rules; `first` and `second` what the first two walls carry (shelves, a relief, a statue, an emblem).
 */
export const ROOM_FAMILIES = Object.freeze({
  16: {
    upper: ['plaster', 'sandstone', 'snd 3.1 .8/.5 *.64, pch 1.7 .3/1.2 *.36'], foot: 'brickTan', window: 'arch',
    floor: ['diamond', 'brickTan', 'pch 3.3 .7/1.3 *.65, snd 3.5 .7/4.1 *.35'], ceiling: ['panel', 'woodPale', 'snd 3.2 .2/2 *.77, pch 2.9 .5/4.2 *.23'],
  },
  116: {
    upper: ['plaster', 'plasterWhite', 'gry .4 .2/2.1, lav 2.4 1/3.8 *.067'], lower: ['blocks', 'stoneBlue', 'gry 9.7 1/1 *.5, snd 10 .7/5 *.36, pch 14.3 .9/.2 *.14'], split: 92, grid: 'woodDark', window: 'lattice',
    tones: { woodDark: 'snd 14.9 .6/5 *.7, pch 13.6 .6/.2 *.3' },
    floor: ['planks', 'woodDark', 'snd 14.3 .2/2.8 *.44, pch 14.4 .9/.2 *.3, org 11.5 1.5/.2 *.26'], ceiling: ['panel', 'woodDark', 'rbr 10.5 .3/1 *.38, pch 14.6 2.9/.2 *.33, red 13.3 .3/.5 *.16, snd 14.5 .2/.4 *.13'],
  },
  316: {
    upper: ['plaster', 'plasterGrey', 'gry 6.2 .2/1 *.7, lav 4.4 .2/1.2 *.3'], lower: ['vplanks', 'wood', 'pch 8.4 .7/1.2 *.76, snd 14.2 3.2/1.1 *.24'], split: 80, posts: 'wood', top: 'woodDark', window: 'grid',
    floor: ['planks', 'woodOlive', 'snd 12.9 .8/.9 *.74, pch 12.6 .2/1.5 *.26'], ceiling: ['panel', 'woodRed', 'pch 11.7 2.3/.4, rbr 8.1 .4/.8 *.027'],
  },
  416: {
    upper: ['vplanks', 'wood', 'pch 8.3 .7/1.3, rbr 7.2 .1/1.9 *.064'], lower: ['cobbles', 'stone', 'gry 8.1 .6/3.9 *.67, lav 12.6 3.3/.2 *.33'], split: 92, window: 'grid',
    floor: ['blocks', 'stoneDark', 'tea 14.4 .2/.2 *.48, org 11.5 3.8/.3 *.25, gry 12.8 .2/1.8 *.15, lav 14 .4/.9 *.11'], ceiling: ['planks', 'woodPale', 'snd 10.9 1.8/.2'],
  },
  28: { upper: ['adobe', 'adobe', 'snd 9.7 1.2/.6'], window: 'hole', floor: ['diagonal', 'wood', 'snd 7.3 .6/3.4, pch 12.6 3.9/.5 *.059'], ceiling: ['panel', 'woodPale', 'snd 8.8 1.6/1 *.53, pch 8.5 .4/3.5 *.47'] },
  128: {
    upper: ['plaster', 'clothBlue', 'blu 11.3 1/1.3 *.55, lav 8.1 2/3.5 *.45'], lower: ['blocks', 'stone', 'lav 8.2 1.8/2.4 *.7, snd 8.9 .5/2.8 *.3'], split: 92, grid: 'wood', window: 'lattice',
    tones: { wood: 'snd 10.6 1.4/2.3 *.6, pch 14.8 5/.2 *.4' },
    floor: ['planks', 'wood', 'pch 13.3 3/1.5 *.86, snd 15 3.3/.2 *.14'], ceiling: ['panel', 'clothBlue', 'blu 12.1 .9/1.5 *.77, pch 13.8 4.3/.2 *.12, snd 9.4 .2/2.7 *.11'],
  },
  328: {
    upper: ['plaster', 'plasterGrey', 'gry 6.5 .6/.7 *.67, lav 4.6 .3/1 *.33'], grid: 'wood', window: 'grid', tones: { wood: 'pch 13.5 1.7/.3 *.8, snd 11.4 .9/1.5 *.2' },
    floor: ['planks', 'woodPale', 'snd 8.4 .6/1.1 *.84, org 4.3 .6/.3 *.16'], ceiling: ['shutters', 'woodDark', 'snd 15 .8/.2 *.39, pch 14.5 1.2/.2 *.38, org 10.5 1.1/.6 *.23'],
  },
  428: {
    upper: ['plaster', 'clothBlue', 'blu 8.8 .4/.5 *.75, gry 6.4 .4/.7 *.25'], grid: 'woodDark', window: 'lattice', tones: { woodDark: 'snd 14.7 .5/1.2 *.55, pch 14.4 1.1/.2 *.45' },
    floor: ['planks', 'woodDark', 'rbr 12.4 1.4/.5 *.65, red 14 .2/.2 *.2, org 9 .2/.2 *.15'], ceiling: ['shutters', 'woodDark', 'snd 15 .8/.2 *.41, pch 14.5 1.2/.2 *.37, org 10.4 1/.8 *.22'],
  },
  37: {
    upper: ['granite', 'stoneBlue', 'lav 11.6 1.3/.3 *.62, gry 12.7 1.4/.2 *.38, blu 11.7 3.5/1.3 *.052, tea 12.1 3.6/1.2 *.042'], runes: 'stone', first: 'none', second: 'lion', window: 'lattice',
    floor: ['tiles', 'stoneDark', 'org 10 5/.6 *.53, grs 14.5 .2/.6 *.3, gry 15 .9/.2 *.17, tea 14.5 .6/.2 *.096'], ceiling: ['tiles', 'stoneDark', 'org 10 5/.6 *.53, grs 14.5 .2/.6 *.3, gry 15 .9/.2 *.17, tea 14.5 .6/.2 *.096'],
  },
  137: {
    upper: ['granite', 'stoneDark', 'gry 13.6 3.7/.2 *.43, tea 13.8 .2/.5 *.33, lav 14.5 2.4/.2 *.24'], runes: 'stone', second: 'man', window: 'lattice',
    floor: ['checker', 'marbleGold', 'pch 11.6 3.7/.2, org 3 1.2/1.2 *.07', 'marbleBlack', 'gry 15 3/.2 *.7, lav 14.3 1.7/.3 *.3'], ceiling: ['marble', 'marbleGreen', 'sag 9.8 1.3/.9 *.61, grs 12.4 .3/.4 *.39'],
  },
  337: {
    upper: ['granite', 'stoneDark', 'gry 11.8 1.4/.3 *.42, lav 12.6 5/.2 *.28, pch 11.5 .6/2.9 *.17, org 8.4 5/3.3 *.13'], runes: 'stone', frame: 'stone', first: 'shelves', second: 'lion', window: 'lattice',
    floor: ['marbleTiles', 'stone', 'lav 5.7 1/1.7 *.63, gry 8.8 1.4/1.5 *.37'], ceiling: ['marble', 'stone', 'lav 5.8 .9/1.4 *.63, gry 8.6 1.2/1.5 *.37'],
  },
  437: {
    upper: ['granite', 'stone', 'gry 11.8 1.4/.3 *.42, lav 12.6 5/.2 *.28, pch 11.5 .6/2.9 *.17, org 8.4 5/3.3 *.13'], runes: 'stone', frame: 'stone', first: 'shelves', second: 'lion', window: 'lattice',
    floor: ['marbleTiles', 'stone', 'lav 5.7 1/1.7 *.63, gry 8.8 1.4/1.5 *.37'], ceiling: ['marble', 'stone', 'lav 5.8 .9/1.4 *.63, gry 8.6 1.2/1.5 *.37'],
  },
  40: {
    upper: ['plaster', 'sandstone', 'snd 3.6 1.1/.2 *.72, pch 1.9 .5/.9 *.28'], foot: 'brickTan', window: 'arch',
    floor: ['tiles', 'sandstone', 'snd 7.1 1.3/1.8 *.83, pch 6.2 .2/2.2 *.17'], ceiling: ['panel', 'woodPale', 'snd 5.4 .3/1.5 *.79, pch 5.7 .2/3.5 *.21'],
  },
  140: {
    upper: ['plaster', 'clothBlue', 'blu 11.3 1/1.3 *.55, lav 6.1 .6/4.7 *.45'], lower: ['blocks', 'stone', 'lav 8.2 1.8/2.6 *.83, snd 9.2 .5/2.7 *.17'], split: 92, grid: 'wood', window: 'lattice',
    tones: { wood: 'snd 10.7 1.4/2.2 *.65, pch 14.8 5/.2 *.35' },
    floor: ['blocks', 'stoneDark', 'blu 14.1 .6/.6 *.54, org 11 5/.6 *.31, tea 13.6 .4/1 *.16'], ceiling: ['panel', 'wood', 'rbr 10.5 .3/1 *.38, pch 14.6 3/.2 *.33, red 13.5 .4/.3 *.16, snd 14.5 .2/.4 *.13'],
  },
  340: {
    upper: ['bricks', 'brickDark', 'red 12.9 3.2/.4'], lower: ['vplanks', 'wood', 'pch 8.4 .7/1.2, rbr 7.3 .1/1.9 *.081, org 6.4 .6/.2 *.05'], split: 80, window: 'lattice',
    floor: ['blocks', 'brickDark', 'red 13.6 .8/.4 *.71, org 11.5 5/.3 *.29'], ceiling: ['panel', 'wood', 'pch 13.7 2.7/.2 *.83, snd 14 .5/.5 *.17'],
  },
  440: {
    upper: ['plaster', 'marbleTeal', 'tea 8.3 .7/.7 *.89, blu 12.6 2.8/.2 *.11'], top: 'clothBlue', window: 'lattice',
    floor: ['insets', 'stoneDark', 'org 11 5/.4 *.75, gry 14.6 1.3/.2 *.25, grs 13.5 .2/.2 *.088', 'glassBlue', 'blu 1.9 .6/.5 *.55, tea 1.6 .3/.8 *.45'], ceiling: ['plaster', 'clothBlue', 'blu 8.3 .5/1.4'],
  },
  44: {
    upper: ['plaster', 'sandstone', 'snd 2.3 .2/.8 *.68, pch 2.5 .5/.3 *.32'], top: 'stoneGreen', window: 'arch',
    floor: ['tiles', 'marbleTeal', 'tea 9.4 1.4/1.7, blu 13.9 2.8/.4 *.044'], ceiling: ['plaster', 'sandstone', 'snd 4.3 .8/.5 *.62, pch 3.3 .6/.6 *.2, org 10 1/2 *.12, red 13 .5/.5 *.06'],
  },
  144: { upper: ['plaster', 'adobe', 'snd 5.5 .9/2'], top: 'gold', foot: 'gold', window: 'grid', floor: ['octagons', 'stone', 'gry 6.5 1.2/.7 *.84, sag 2.4 .2/.9 *.16, mau 4.7 1.1/2.9 *.042'], ceiling: ['plaster', 'adobe', 'snd 8.1 .7/1.7'] },
  344: {
    upper: ['plaster', 'plasterWhite', 'gry 3.1 1.1/.8 *.8, lav 2.5 .2/1.2 *.2'], lower: ['vplanks', 'wood', 'snd 9.7 .9/1.1 *.83, pch 6.6 .3/.8 *.17'], split: 80, cracked: true, window: 'lattice',
    floor: ['planks', 'wood', 'snd 9.5 .9/1'], ceiling: ['shutters', 'woodDark', 'snd 13.3 2.1/1.2 *.81, pch 13.8 1.8/.2 *.19'],
  },
  444: {
    upper: ['panelled', 'wood', 'snd 6.3 .2/1.7'], lower: ['vplanks', 'woodDark', 'snd 11.9 1.5/.3'], split: 92, window: 'lattice',
    floor: ['ring', 'stone', 'gry 12.5 3.2/.3 *.85, snd 12.8 .4/.8 *.15, mau 10.2 4.1/1.9 *.097, lav 3.5 1.4/3 *.058'], ceiling: ['planks', 'wood', 'snd 10.7 2.6/.4'],
  },
  60: {
    upper: ['plaster', 'adobe', 'org 5.5 1/.6 *.72, pch 7.6 1.9/5 *.28'], lower: ['vplanks', 'woodDark', 'snd 15 1.5/.2 *.46, pch 14.5 1.4/.2 *.4, rbr 9.6 .3/.8 *.14'], split: 100, posts: 'wood', window: 'lattice', pane: [6, 6, 58, 88],
    floor: ['blocks', 'stoneDark', 'org 9.5 1/1.2 *.87, lav 14.1 .4/.2 *.13'], ceiling: ['panel', 'wood', 'snd 10.4 2.4/1.3 *.8, pch 10.4 .2/2.6 *.2'],
  },
  160: {
    upper: ['plaster', 'adobe', 'pch 11.9 1.1/.5, rbr 11.5 .6/1.4 *.071'], pillars: 'stone', window: 'grid', pane: [14, 10, 50, 78], tones: { stone: 'gry 10.1 3.2/2.6' },
    floor: ['blocks', 'stoneDark', 'org 10.8 2/.2 *.74, gry 14.3 .9/.7 *.26'], ceiling: ['panel', 'wood', 'snd 11.8 4.1/5 *.67, pch 14.5 1.2/.3 *.33'],
  },
  360: {
    upper: ['plaster', 'plasterGrey', 'lav 2.9 .5/2.4 *.75, gry 3.5 .3/3.6 *.25'], grid: 'wood', cracked: true, window: 'lattice', pane: [8, 6, 56, 84], tones: { wood: 'pch 13.5 1.6/.3' },
    floor: ['blocks', 'stoneDark', 'gry 12.4 .5/1.2 *.5, lav 12 .2/.2 *.5'], ceiling: ['panel', 'wood', 'snd 13.3 2.1/1.2 *.81, pch 13.8 1.8/.2 *.19'],
  },
  460: {
    upper: ['blocks', 'stone', 'lav 8.3 1.8/3.6 *.76, gry 12.6 1.3/1.1 *.24'], window: 'gothic',
    floor: ['blocks', 'stoneDark', 'org 10.8 2/.2 *.74, gry 14.3 .9/.7 *.26'], ceiling: ['planks', 'woodRed', 'pch 8.2 .7/3.7 *.58, rbr 10.7 2.9/1.2 *.32, snd 12.6 1.5/.2 *.11'],
  },
  63: {
    upper: ['marble', 'marbleTeal', 'tea 11.6 1.9/1.4 *.81, gry 7.5 5/5 *.19'], window: 'gothic',
    floor: ['diamond', 'gold', 'ylw 13.7 1.4/.2 *.82, snd 10.1 1.5/1.4 *.13, ylw 3 .6/.6 *.05'], ceiling: ['granite', 'stoneDark', 'lav 12 1.1/.6 *.8, blu 14.3 .4/.3 *.2, gry 11.9 4/1.2 *.095'],
  },
  163: {
    upper: ['granite', 'stoneDark', 'gry 10.9 1.1/.9 *.58, lav 8.3 .2/2.8 *.42'], frame: 'stone', first: 'statue', window: 'tall',
    floor: ['blocks', 'stoneDark', 'tea 14.4 .2/.2 *.47, org 11.5 3.4/.3 *.27, gry 12.6 .2/2 *.15, lav 14 .4/.9 *.11'], ceiling: ['panel', 'wood', 'snd 11.8 4.1/5 *.67, pch 14.5 1.2/.3 *.33'],
  },
  363: {
    upper: ['marble', 'marbleTeal', 'tea 11.6 1.9/1.4 *.81, gry 7.5 5/5 *.19'], window: 'gothic',
    floor: ['diamond', 'gold', 'ylw 13.7 1.4/.2 *.82, snd 10.1 1.5/1.4 *.13, ylw 3 .6/.6 *.05'], ceiling: ['granite', 'stoneDark', 'lav 12 1.1/.6 *.8, blu 14.3 .4/.3 *.2, gry 11.9 4/1.2 *.095'],
  },
  463: {
    upper: ['marble', 'marblePink', 'mau 2.2 .9/1.1 *.62, gry 2.9 1.1/2 *.38'], lower: ['vplanks', 'wood', 'snd 10.3 1.2/.9 *.82, pch 13.5 .7/.8 *.18'], split: 104, posts: 'wood', second: 'emblem', window: 'gothic', pane: [21, 26, 43, 62], paneFrame: 5, sill: true, lattice: true, rails: [3],
    floor: ['marbleTiles', 'marblePink', 'mau 13.7 2.2/.2 *.72, pch 13.8 .7/1.3 *.17, snd 10.6 1/2.5 *.11'], ceiling: ['panel', 'marblePink', 'snd 10.7 2.5/.2 *.46, mau 1.5 .3/1.8 *.38, gry 2.3 .2/2.1 *.16'],
  },
  66: {
    upper: ['adobe', 'adobe', 'snd 10.7 1.1/.9 *.62, pch 13.5 4/.3 *.38'], cracked: true, window: 'hole',
    floor: ['crossed', 'woodPale', 'snd 7.3 2.3/1.8'], ceiling: ['diagonal', 'woodPale', 'snd 5.8 1/5 *.86, pch 13.7 .9/.3 *.14'],
  },
  166: {
    upper: ['plaster', 'plasterGrey', 'gry 6.4 .5/.7 *.7, lav 4.6 .3/.9 *.3'], lower: ['cobbles', 'stone', 'gry 6.6 .7/.7 *.5, snd 14.6 .5/.6 *.3, lav 4.4 .2/1.1 *.2'], split: 92, posts: 'wood', window: 'lattice',
    floor: ['planks', 'woodDark', 'pch 14.5 2.9/.2 *.41, rbr 10.9 .5/.2 *.3, snd 14.7 .3/1.1 *.16, red 13 .2/.2 *.12'], ceiling: ['shutters', 'woodDark', 'snd 15 .8/.2 *.41, pch 14.5 1.2/.2 *.37, org 10.4 1/.8 *.22'],
  },
  366: {
    upper: ['planks', 'wood', 'pch 8.2 .6/1.4, rbr 7.5 .2/2.6 *.083, org 6.5 .2/.2 *.051'], lower: ['planks', 'woodPale', 'snd 8.2 1.6/1 *.88, pch 9 1.1/.8 *.12'], split: 80, window: 'lattice',
    floor: ['blocks', 'stoneDark', 'pch 13.5 .2/.3 *.65, snd 12.8 .2/.3 *.19, org 10.6 1.1/.2 *.16'], ceiling: ['planks', 'woodPale', 'snd 8.2 1.6/1 *.84, pch 11.4 1.9/.2 *.16'],
  },
  466: {
    upper: ['vplanks', 'woodDark', 'snd 15 .7/.2 *.41, org 11.6 1.7/.2 *.3, pch 14.3 .9/.2 *.29'], lower: ['cobbles', 'stoneDark', 'org 11.5 1.6/.2 *.35, snd 15 2.3/.2 *.23, pch 13.6 .5/.6 *.15, lav 11.5 1.6/1.9 *.14, gry 14.7 2.6/.2 *.12'], split: 100, window: 'lattice',
    floor: ['blocks', 'stoneDark', 'tea 14.4 .2/.2 *.47, org 11.5 3.4/.3 *.27, gry 12.6 .2/2 *.15, lav 14 .4/.9 *.11'], ceiling: ['shutters', 'woodDark', 'snd 15 1/.2 *.4, pch 14.6 1.3/.2 *.37, org 10.2 .9/.9 *.22'],
  },
});

/** The marble floors' four slabs by archive: each record's kind - a speckled granite, a streaked stone (its grain
 *  'level' or slanting), a veined or a swirled marble - and its shade rule. */
const MARBLE_FLOORS = {
  41: [
    ['granite', 'gry 15 .9/.2 *.69, tea 14.9 .4/.2 *.17, org 8.4 .3/.2 *.13, pch 15 .8/0 *.077, mau 12.9 1.6/0 *.034'],
    ['granite', 'lav 11.6 1.2/.3 *.65, gry 12.5 1.1/.3 *.35, blu 11.7 3.5/.5 *.095, tea 7.6 1.4/2.6 *.024'],
    ['level', 'gry 1.3 .6/1.3 *.86, sag 0 .2/.4 *.14, mau .3 .1/.7 *.057'],
    ['streaked', 'mau 6.1 1.1/.9 *.6, snd 8.6 1.2/1.5 *.4, pch 8.1 2.1/2.3 *.098'],
  ],
  141: [
    ['streaked', 'gry 8.5 .8/2.1 *.64, snd 9.2 1.1/3.3 *.21, mau 7.7 1.6/3.6 *.15, pch 14 1.6/.4 *.067'],
    ['granite', 'gry 1.1 .5/1.3 *.89, lav .6 .5/.5 *.11, sag 0 .2/.2 *.095'],
    ['swirled', 'gry 10.5 2.9/.7 *.55, snd 9.1 .7/2 *.26, mau 8.6 2.8/.6 *.19'],
    ['granite', 'mau 5.6 1.8/2.6 *.53, gry 6.3 1.8/2.4 *.3, snd 11 2.2/.9 *.17, pch 12.1 4.4/1.2 *.043'],
  ],
  341: [
    ['streaked', 'gry 7.6 1/1.3, sag 4.8 1.1/1.3 *.067'],
    ['veined', 'gry 3.2 1.2/.8, lav 2.9 .8/2 *.061'],
    ['swirled', 'gry 9 1.9/1.3 *.88, mau 6.9 1.7/1.8 *.12, snd 10.1 2.4/2 *.065'],
    ['granite', 'grs 14.7 .3/.3 *.47, org 8.3 2.1/.4 *.35, gry 15 .6/.2 *.18, tea 14.5 .6/.2 *.086, pch 15 .2/0 *.085, sag 10.2 2.5/1.5 *.039'],
  ],
};
MARBLE_FLOORS[441] = MARBLE_FLOORS[341];

/** A family's materials, those of the record's faces drawn in the faces' rules, each face's `:dim` (its joints and
 *  grout) ranked with it; `faces` the record's face entries. */
function roomMats(family, faces = []) {
  const names = new Set(['black', 'mortar', 'glassBlue', 'glassDark', 'iron', 'wood', 'woodDark', 'stone', 'bronze', 'clothRed', 'clothGreen', 'clothPurple', 'glassCyan', 'petalYellow', 'gold']);
  for (const key of ['upper', 'lower', 'floor', 'ceiling']) if (family[key]) names.add(family[key][1]);
  for (const key of ['grid', 'posts', 'pillars', 'top', 'foot', 'runes', 'frame']) if (typeof family[key] === 'string') names.add(family[key]);
  const rules = { ...family.tones };
  for (const face of faces) {
    if (face?.[2]) rules[face[1]] = face[2];
    if (face?.[4]) rules[face[3]] = face[4];
    if (face?.[3]) names.add(face[3]);
  }
  const list = [...names];
  const specs = new Map();
  const own = (name) => {
    const base = name.split(':')[0];
    if (!rules[base]) return name;
    if (!specs.has(base)) specs.set(base, shadeSpec(rules[base]));
    const spec = specs.get(base);
    return [name, RAMPS[base], spec.runs, spec.counts];
  };
  return materials([...list, ...list.filter((n) => !['black', 'gold', 'bronze'].includes(n)).map((n) => `${n}:dim`)].map(own));
}

/** A face of `kind` in `matName` over the box: the wall's upper or lower part, a floor, a ceiling; `otherName` the
 *  second material of a floor of two (a checker's other slabs, the insets). */
export function paintSurfaceKind(surf, mats, kind, matName, seed, box, otherName) {
  const mat = mats[matName],
    dim = mats[`${matName}:dim`] ?? mats.black,
    other = mats[otherName] ?? mat;
  const x0 = box?.x0 ?? 0,
    y0 = box?.y0 ?? 0,
    x1 = box?.x1 ?? surf.w,
    y1 = box?.y1 ?? surf.h;
  const midX = (x0 + x1) / 2,
    midY = (y0 + y1) / 2;
  switch (kind) {
    case 'checker':
      // four slabs, two of each marble, corner to corner
      for (const [right, lower] of [[0, 0], [1, 0], [0, 1], [1, 1]]) {
        const quarter = { x0: right ? midX : x0, y0: lower ? midY : y0, x1: right ? x1 : midX, y1: lower ? y1 : midY };
        marble(surf, { mat: right === lower ? mat : other, veins: right === lower ? 0.12 : 0.22, seed: seed + right * 2 + lower, base: 0.55, amp: 0.2, sharp: 14 }, quarter);
      }
      tiles(surf, { nx: 2, ny: 2, gap: 1, groutMat: dim, groutTone: 0.1, relief: 0.4 }, box);
      break;
    case 'insets':
      // a dark stone floor, a small light square set in the middle of each of its four slabs
      mottle(surf, { mat, base: 0.45, amp: 0.15, cells: 6, fine: 0.08, seed }, box);
      tiles(surf, { nx: 4, ny: 4, gap: 1, groutMat: dim, groutTone: 0.15, relief: 0.3 }, box);
      for (const insetX of [x0 + (x1 - x0) * 0.25, x0 + (x1 - x0) * 0.75])
        for (const insetY of [y0 + (y1 - y0) * 0.25, y0 + (y1 - y0) * 0.75])
          surf.each((x, y, i) => {
            surf.mat[i] = other;
            surf.tone[i] = 0.55 + hash01(seed, x, y) * 0.2 - (Math.abs(x + 0.5 - insetX) + Math.abs(y + 0.5 - insetY)) * 0.02;
            surf.height[i] = 0.6;
          }, insetX - (x1 - x0) * 0.11, insetY - (y1 - y0) * 0.11, insetX + (x1 - x0) * 0.11, insetY + (y1 - y0) * 0.11);
      break;
    case 'octagons':
    case 'ring': {
      // tiles laid with octagons, small dark squares between their corners; or one great ring over four slabs
      const cells = kind === 'octagons' ? 4 : 1,
        cellW = (x1 - x0) / cells,
        cellH = (y1 - y0) / cells;
      mottle(surf, { mat, base: 0.5, amp: 0.15, cells: 6, fine: 0.06, seed }, box);
      surf.each(
        (x, y, i) => {
          const across = (((x + 0.5 - x0) % cellW) / cellW) * 2 - 1,
            down = (((y + 0.5 - y0) % cellH) / cellH) * 2 - 1;
          const octagon = Math.max(Math.abs(across), Math.abs(down), (Math.abs(across) + Math.abs(down)) * 0.72);
          if (kind === 'octagons') {
            surf.tone[i] += octagon > 0.98 ? -0.3 : 0.12 - octagon * 0.1;
            surf.height[i] = octagon > 0.98 ? -0.4 : 0.4;
          } else if (Math.abs(octagon - 0.62) < 0.1) {
            surf.tone[i] += 0.35;
            surf.height[i] += 0.6;
          }
        },
        x0,
        y0,
        x1,
        y1,
      );
      tiles(surf, { nx: kind === 'octagons' ? 4 : 2, ny: kind === 'octagons' ? 4 : 2, gap: 1, groutMat: dim, groutTone: 0.15, relief: 0.4 }, box);
      break;
    }
    case 'streaked':
    case 'level': {
      // a stone's grain in streaks, slanting or level, wandering a little
      const across = (x, y) => (kind === 'level' ? y : x + y);
      surf.each(
        (x, y, i) => {
          const wander = fbm(seed, x, y, surf.w, surf.h, { cells: 3, octaves: 3 });
          const streak = Math.sin(((across(x, y) * Math.PI * 2) / surf.h) * 5 + wander * 14);
          surf.mat[i] = mat;
          surf.tone[i] = 0.5 + streak * 0.18 + (wander - 0.5) * 0.4 + (hash01(seed + 1, x, y) - 0.5) * 0.2;
          surf.height[i] = streak * 0.2;
        },
        x0,
        y0,
        x1,
        y1,
      );
      break;
    }
    case 'veined':
      marble(surf, { mat, veins: 0.25, seed, base: 0.55, amp: 0.15, sharp: 14 }, box);
      break;
    case 'swirled':
      // a marble's bands swept round in broad swirls, clouded, a thin dark vein through them
      surf.each(
        (x, y, i) => {
          const sweep = (k) => (fbm(seed + k, x, y, surf.w, surf.h, { cells: 2, octaves: 4 }) - 0.5) * surf.w * 0.8;
          const turn = ((x + sweep(1)) / surf.w + (y + sweep(2)) / surf.h) * Math.PI * 2;
          const band = Math.sin(turn * 2) * 0.6 + Math.sin(turn * 5 + 2) * 0.4;
          const cloud = fbm(seed + 3, x, y, surf.w, surf.h, { cells: 4, octaves: 4 });
          const vein = Math.abs(Math.sin(turn * 3 + 1)) < 0.06 ? -0.16 : 0;
          surf.mat[i] = mat;
          surf.tone[i] = 0.5 + band * 0.09 + (cloud - 0.5) * 0.5 + vein + (hash01(seed + 4, x, y) - 0.5) * 0.16;
          surf.height[i] = band * 0.15;
        },
        x0,
        y0,
        x1,
        y1,
      );
      break;
    case 'plaster':
      trowel(surf, { mat, seed, cells: 9, cloud: 0.8, texel: 0.1, count: 5, wid: 2, amp: 0.7 }, box);
      break;
    case 'adobe':
      plaster(surf, { mat, seed, base: 0.55, amp: 0.16, rough: 0.6, patches: 0.1, pits: 0.15, bump: 0.6, fine: 0.05 }, box);
      break;
    case 'granite':
      mottle(surf, { mat, base: 0.5, amp: 0.14, bump: 0.3, cells: 8, fine: 0.08, texel: 0.22, seed }, box);
      break;
    case 'marble':
      marble(surf, { mat, veins: 0.18, seed, base: 0.55, amp: 0.12, sharp: 20 }, box);
      break;
    case 'blocks':
      blocks(surf, { mat, mortar: dim, rows: Math.max(2, Math.round((y1 - y0) / 14)), widths: [18, 30], gap: 1, bevel: 1.2, seed, base: 0.5, toneVar: 0.18, amp: 0.35, relief: 0.8, mortarTone: 0.2 }, box);
      break;
    case 'bricks':
      blocks(surf, { mat, mortar: dim, rows: Math.max(2, Math.round((y1 - y0) / 6)), widths: [10, 14], gap: 1, bevel: 0.6, seed, base: 0.5, toneVar: 0.15, relief: 0.5, mortarTone: 0.25 }, box);
      break;
    case 'cobbles':
      rubble(surf, { mat, mortar: mats.black, cx: 5, cy: Math.max(2, Math.round((y1 - y0) / 8)), dome: 1, gap: 1, seed, base: 0.55, toneVar: 0.12, mortarTone: 0.4, relief: 0.8, bevel: 2 }, box);
      break;
    case 'planks':
      planks(surf, { mat, dir: 'h', count: Math.max(2, Math.round((y1 - y0) / 10)), seed, gapMat: dim, gapTone: 0.25, base: 0.55, knots: 1, grain: 0.1, amp: 0.25, joints: 'few', crown: 0.3, edge: 0.5 }, box);
      break;
    case 'vplanks':
      planks(surf, { mat, dir: 'v', count: Math.max(2, Math.round((x1 - x0) / 11)), seed, gapMat: dim, gapTone: 0.2, base: 0.55, knots: 1, grain: 0.12, amp: 0.3, joints: false, crown: 0.3, edge: 0.6 }, box);
      break;
    case 'diagonal':
    case 'crossed': {
      // boards laid on the slant: stripes along the diagonal, each board its own tone
      const period = 9;
      surf.each(
        (x, y, i) => {
          const along = kind === 'crossed' && x + y < (x1 + y1) / 2 ? x - y : x + y;
          const k = Math.floor(along / period),
            within = (((along % period) + period) % period) / period;
          surf.mat[i] = within < 0.12 ? dim : mat;
          surf.tone[i] = 0.45 + hash01(seed, k) * 0.25 + (within - 0.5) * 0.15;
          surf.height[i] = within < 0.12 ? -0.5 : 0.3;
        },
        x0,
        y0,
        x1,
        y1,
      );
      break;
    }
    case 'tiles':
      mottle(surf, { mat, base: 0.55, amp: 0.15, cells: 6, fine: 0.06, seed }, box);
      tiles(surf, { nx: 2, ny: 2, gap: 1, groutMat: dim, groutTone: 0.3, relief: 0.5 }, box);
      break;
    case 'marbleTiles':
      marble(surf, { mat, dark: true, veins: 0.12, seed, base: 0.62, amp: 0.2, sharp: 14 }, box);
      tiles(surf, { nx: 2, ny: 2, gap: 1, groutMat: dim, groutTone: 0.35, relief: 0.4 }, box);
      break;
    case 'diamond': {
      mottle(surf, { mat, base: 0.55, amp: 0.15, cells: 5, fine: 0.06, seed }, box);
      const midX = (x0 + x1) / 2,
        midY = (y0 + y1) / 2,
        rad = (x1 - x0) * 0.28;
      surf.each(
        (x, y, i) => {
          const away = Math.abs(x + 0.5 - midX) + Math.abs(y + 0.5 - midY);
          if (Math.abs(away - rad) < 1.6) {
            surf.tone[i] += 0.3;
            surf.height[i] += 0.8;
          }
        },
        x0,
        y0,
        x1,
        y1,
      );
      frame(surf, 2, { mat: dim, base: 0.4 });
      break;
    }
    case 'panel':
      planks(surf, { mat, dir: 'v', count: 3, seed, gapMat: dim, gapTone: 0.25, base: 0.55, knots: 1, grain: 0.12, amp: 0.3, joints: false, crown: 0.3 }, box);
      frame(surf, 4, { mat: dim, base: 0.45 });
      break;
    case 'shutters':
      planks(surf, { mat, dir: 'v', count: 8, seed, gapMat: mats.black, gapTone: 0.15, base: 0.5, grain: 0.1, amp: 0.25, joints: false, crown: 0.4 }, box);
      frame(surf, 3, { mat, base: 0.4 });
      band(surf, Math.round((y0 + y1) / 2) - 2, Math.round((y0 + y1) / 2) + 2, { mat, base: 0.45, relief: 1.2 });
      break;
    case 'panelled':
      planks(surf, { mat, dir: 'v', count: 2, seed, gapMat: dim, base: 0.5, grain: 0.1, amp: 0.25, joints: false, crown: 0.2 }, box);
      break;
    default:
      mottle(surf, { mat, base: 0.5, amp: 0.15, cells: 4, seed }, box);
  }
}

/** Paint a record of an interior set or a marble floor: `{ surf, mats, finish }`, or null for none of these. */
export function paintRoom(ctx) {
  const { archive, record, width, height, seed } = ctx;
  if (MARBLE_FLOORS[archive]) {
    const [kind, rule] = MARBLE_FLOORS[archive][record % 4];
    const spec = shadeSpec(rule);
    const mats = materials([['slab', RAMPS.marble, spec.runs, spec.counts], ['slab:dim', RAMPS.marble, spec.runs, spec.counts], 'black']);
    const surf = new Surface(width, height);
    paintSurfaceKind(surf, mats, kind, 'slab', seed);
    return { surf, mats, finish: { strength: 0.5, contrast: 0.45 } };
  }
  const family = ROOM_FAMILIES[archive];
  if (!family) return null;
  // the floor and the ceiling: the square records past the three walls
  if (record >= 3 || height < 96) {
    const face = record === 4 ? family.ceiling : family.floor;
    const mats = roomMats(family, [face]);
    const surf = new Surface(width, height);
    paintSurfaceKind(surf, mats, face[0], face[1], seed, undefined, face[3]);
    return { surf, mats, finish: { strength: 0.6 } };
  }
  const mats = roomMats(family, [family.upper, family.lower]);
  const surf = new Surface(width, height);
  const split = family.lower ? (family.split ?? 80) : height;
  paintSurfaceKind(surf, mats, family.upper[0], family.upper[1], seed, { x0: 0, y0: 0, x1: width, y1: split });
  if (family.lower) {
    paintSurfaceKind(surf, mats, family.lower[0], family.lower[1], seed + 1, { x0: 0, y0: split, x1: width, y1: height });
    band(surf, split - 3, split + 3, { mat: mats[family.grid ?? family.posts ?? 'woodDark'] ?? mats.woodDark, base: 0.45, relief: 1.6 });
  }
  if (family.grid) timberFrame(surf, { mat: mats[family.grid], base: 0.42, posts: [0, 32], rails: [2, 30, 60, split - 2], w: 6 });
  if (family.posts) timberFrame(surf, { mat: mats[family.posts], base: 0.5, posts: [0], rails: family.rails ?? [], w: 7 });
  if (family.pillars) {
    pillar(surf, 0, 8, { mat: mats[family.pillars], base: 0.45 });
    pillar(surf, width - 8, width, { mat: mats[family.pillars], base: 0.45 });
  }
  if (family.frame) frame(surf, 3, { mat: mats[family.frame], base: 0.5 });
  if (family.top) band(surf, 0, 6, { mat: mats[family.top], base: 0.5, relief: 1.4 });
  if (family.foot) band(surf, height - 8, height, { mat: mats[family.foot], base: 0.5, relief: 1.2 });
  if (family.runes) runes(surf, 3, 74, width - 3, 84, { mat: mats[family.runes], seed });
  if (family.cracked && record !== 2) cracks(surf, { count: 2, seed });
  const sight = record === 0 ? family.first : record === 1 ? family.second : null;
  if (sight === 'shelves') {
    surf.each((x, y, i) => surf.put(x, y, { mat: mats.black, tone: 0.06, height: -2 }), 12, 50, 52, 68);
    shelves(surf, 12, 50, 52, 68, { rows: 1, back: mats.black, wood: mats.stone, goods: ['jar', 'jar', 'bottle', 'jar'], spines: [mats.clothRed], vessels: [mats.clothRed, mats.glassCyan, mats.petalYellow, mats.clothPurple, mats.clothGreen] });
  }
  if (sight === 'lion' || sight === 'man') reliefFace(surf, 12, 10, 52, 64, { mat: sight === 'lion' ? mats.bronze : mats.stone, kind: sight === 'lion' ? 'beast' : 'man', base: 0.45 });
  if (sight === 'statue') statue(surf, mats, 14, 12, 50, 118);
  if (sight === 'emblem') emblem(surf, mats, 32, 44, 14);
  if (record === 2) paintRoomWindow(surf, mats, family, width, seed);
  grime(surf, { k: 0.04, blot: 0.2, seed });
  return { surf, mats, finish: { strength: 0.7 }, window: record === 2 };
}

/** A statue in a niche, as Daggerfall stands one: a hooded figure in verdigris bronze, a halberd at its side, in a
 *  dark recess framed in stone. */
function statue(surf, mats, x0, y0, x1, y1) {
  surf.each((x, y) => surf.put(x, y, { mat: mats.stone, tone: 0.2 + ((y - y0) / (y1 - y0)) * 0.15, height: -1.5 }), x0, y0, x1, y1);
  const midX = (x0 + x1) / 2 + 2,
    bronze = (x, y, tone) => surf.put(x, y, { mat: mats.glassCyan, tone, height: 1.5 });
  // the robe widens to the floor, lit from the left
  polygon([[midX - 5, y0 + 28], [midX + 5, y0 + 28], [midX + 13, y1 - 4], [midX - 13, y1 - 4]], (x, y, relU) => bronze(x, y, 0.62 - relU * 0.4));
  ellipse(midX, y0 + 22, 6, 8, (x, y, relU) => bronze(x, y, relU < -0.3 ? 0.6 : 0.3));
  ellipse(midX + 1, y0 + 24, 3, 4, (x, y) => surf.put(x, y, { mat: mats.black, tone: 0.1, height: 0.5 }));
  stroke(x0 + 7, y0 + 6, x0 + 7, y1 - 4, 2, 2, (x, y) => bronze(x, y, 0.5));
  polygon([[x0 + 7, y0 + 6], [x0 + 13, y0 + 10], [x0 + 13, y0 + 18], [x0 + 7, y0 + 16]], (x, y) => bronze(x, y, 0.7));
}

/** A guild's emblem hung on the wall: a dark disc ringed in teal, a red star of eight points on it. */
function emblem(surf, mats, midX, midY, rad) {
  ellipse(midX, midY, rad, rad, (x, y, relU, relV) => {
    const away = Math.hypot(relU, relV);
    const star = away < 0.6 * (0.45 + 0.55 * Math.abs(Math.cos(Math.atan2(relV, relU) * 4)));
    if (away > 0.82) surf.put(x, y, { mat: mats.glassCyan, tone: 0.3 + (relV < 0 ? 0.1 : 0), height: 2.6 });
    else if (star) surf.put(x, y, { mat: mats.clothRed, tone: 0.65 - away * 0.4, height: 2.4 });
    else surf.put(x, y, { mat: mats.black, tone: 0.25, height: 2 });
  });
}

/** A room's window, its glass the night's blue; `pane` the box of a great window filling most of the wall, its
 *  glass the night's deeper blue; `paneFrame` its frame's width, `sill` a ledge under it, `lattice` its leads. */
function paintRoomWindow(surf, mats, { window: kind, pane, paneFrame = 3, sill, lattice }, width, seed) {
  if (kind === 'hole') {
    windowAt(surf, 22, 44, 42, 66, { kind: 'arch', frame: mats.black, frameTone: 0.3, glass: mats.glassDark, glassTone: 0.02, frameW: 2, seed });
    return;
  }
  const box = pane ?? (kind === 'tall' ? [20, 16, 44, 104] : kind === 'gothic' ? [18, 18, 46, 76] : kind === 'arch' ? [8, 30, 56, 66] : [12, 28, 52, 66]);
  windowAt(surf, box[0], box[1], Math.min(width, box[2]), box[3], {
    kind: kind === 'grid' ? 'grid' : lattice ? 'lattice' : kind === 'arch' ? 'arch' : kind === 'gothic' ? 'gothic' : 'lattice',
    head: kind === 'arch' ? 'round' : kind === 'gothic' ? 'pointed' : undefined,
    pitch: lattice ? 6 : 11,
    leadW: 1.6,
    frame: mats.wood,
    frameTone: 0.5,
    glass: mats.glassBlue,
    glassTone: pane ? 0.12 : 0.2,
    lead: mats.iron,
    leadTone: 0.65,
    frameW: paneFrame,
    ...(sill ? { sill: mats.wood } : {}),
    mullion: kind !== 'grid' && !lattice,
    lit: true,
    seed,
  });
}

/** The paintings' frames by record, the same six in every climate: brown, near black, red-brown, slate, dark gilt,
 *  brown. Each is a moulding four texels wide, dark outside, lit along its crest, a dark line round the canvas. */
const PAINTING_FRAMES = {
  brown: 'snd 6.5 .2/4.6 *.79, pch 14.9 .4/.5 *.21',
  black: 'snd 15 5/.2',
  red: 'pch 11.5 3.9/.2 *.67, red 14 .2/.2 *.17, snd 14.1 .2/1.8 *.16',
  slate: 'org 8.1 5/1.7 *.59, blu 13.2 .5/.4 *.41',
  gilt: 'ylw 13.7 5/.7 *.86, snd 13.9 .8/.5 *.14',
  umber: 'snd 8.1 .2/3.9 *.87, ylw 14.8 1.4/.3 *.13',
};
const FRAME_OF = ['brown', 'black', 'red', 'slate', 'gilt', 'umber'];

/** Where each subject's light falls over the canvas (`across` and `down` 0..1, `n` a slow mottle): the shades of
 *  its rule are laid by this light, so its lightest colours take the lightest places. */
const blob = (across, down, midU, midV, radU, radV) => Math.max(0, 1 - ((across - midU) / radU) ** 2 - ((down - midV) / radV) ** 2);
const SUBJECTS = {
  // a pool among reeds: light leaves above, dark water below
  pool: (across, down, n) => 0.3 + 0.45 * (1 - smooth(0.12, 0.45, down)) + 0.25 * n,
  // a figure standing at the right, lit; the room dim about it
  figure: (across, down, n) => 0.3 + 0.55 * blob(across, down, 0.82, 0.5, 0.13, 0.65) + 0.2 * n,
  // a figure in shadow, a little light on it
  shadow: (across, down, n) => 0.3 + 0.3 * blob(across, down, 0.62, 0.45, 0.2, 0.5) + 0.25 * n,
  // fruit: round shapes heaped in the middle on a dark cloth
  fruit: (across, down, n) => 0.25 + 0.6 * Math.max(blob(across, down, 0.38, 0.55, 0.2, 0.32), blob(across, down, 0.62, 0.5, 0.2, 0.35)) + 0.2 * n,
  // blooms over all of it, the foot darker
  blooms: (across, down, n) => 0.45 + 0.4 * n - 0.2 * down,
  // a warm glow filling the middle
  glow: (across, down, n) => 0.35 + 0.4 * blob(across, down, 0.55, 0.55, 0.5, 0.5) + 0.25 * n,
  // a field under a dark sky
  field: (across, down, n) => (down < 0.32 + 0.06 * Math.sin(across * 5) ? 0.2 : 0.55 + 0.1 * down) + 0.25 * n,
  // a face low at the left under dark hair, the field behind it dark at the right
  portrait: (across, down, n) => 0.3 + 0.55 * blob(across, down, 0.3, 0.72, 0.32, 0.5) + 0.2 * blob(across, down, 0.25, 0.12, 0.4, 0.25) - 0.25 * blob(across, down, 0.45, 0.4, 0.12, 0.22) - 0.2 * smooth(0.6, 0.75, across) + 0.15 * n,
  // a sky of grey cloud, a gleam low at the right
  clouds: (across, down, n) => 0.55 + 0.25 * n - 0.15 * down + 0.2 * blob(across, down, 0.85, 0.8, 0.2, 0.25),
  // all in shade, mottled
  shade: (across, down, n) => 0.4 + 0.5 * n,
  // two robed figures, purple and red, at the right
  robes: (across, down, n) => 0.2 + 0.55 * Math.max(blob(across, down, 0.5, 0.65, 0.14, 0.45), blob(across, down, 0.8, 0.55, 0.16, 0.5)) + 0.15 * n,
  // night: dark, a gleam of water at the left
  night: (across, down, n) => 0.2 + 0.45 * blob(across, down, 0.35, 0.45, 0.3, 0.3) + 0.2 * n,
  // mist: a pale sky over dark land, darkest at the foot of the left
  mist: (across, down, n) => (down < 0.3 ? 0.85 - down : 0.4 - 0.2 * smooth(0.7, 1, down) * (1 - across)) + 0.15 * n,
  // a head in profile looking left, on a dark field
  profile: (across, down, n) => 0.2 + 0.5 * Math.max(blob(across, down, 0.55, 0.45, 0.28, 0.4), blob(across, down, 0.3, 0.55, 0.08, 0.08)) + 0.15 * n,
  // dusk: a bright sky over dark trees, their tops ragged
  dusk: (across, down, n) => (down < 0.7 - 0.25 * Math.abs(Math.sin(across * 7.5 + 0.4)) - 0.08 * n ? 0.85 - down * 0.5 : 0.2) + 0.15 * n,
  // lights: a lit band high in a dark room
  lights: (across, down, n) => 0.2 + 0.5 * blob(across, down, 0.45, 0.3, 0.4, 0.2) + 0.2 * n,
};

/** Each painting by archive and record: its subject and the shades it is painted in, and its frame where it is not
 *  the record's own. */
const PAINTINGS = {
  48: [
    ['pool', 'tea 8.5 3.6/.7 *.45, blu 9 2.6/1.8 *.28, lav 9.9 4/.9 *.27, gry 8.9 2.8/1.6 *.098, sag 7 1.2/1.2 *.028'],
    ['figure', 'gry 8.4 2.2/2.2 *.53, lav 6.6 1.9/1.6 *.26, snd 10.2 1.9/1.6 *.22, tea 5.3 1.3/1.9 *.087, sag 4.6 1.4/3.4 *.087, mau 5.3 1.3/1.9 *.07'],
    ['fruit', 'gry 10.6 1.2/.6 *.41, sag 5.7 .8/1.1 *.22, snd 5.6 1/1.9 *.21, pch 14.4 .4/.2 *.15, grs 4 .4/.8 *.049'],
    ['shadow', 'snd 12.3 3.1/.9 *.47, gry 12.2 1.6/1.1 *.37, sag 8.7 1/1.3 *.16, grs 6.8 1.9/2.5 *.055, pch 11.8 2.3/1.3 *.039'],
    ['blooms', 'mau 4.3 2.8/1.7 *.44, snd 8.3 5/1.9 *.31, gry 5.5 2.8/2.1 *.25, pch 1.7 .7/.9 *.048, sag 3.3 .9/.7 *.026'],
    ['glow', 'snd 2.3 .2/4.8 *.35, fir 12.7 1.7/.2 *.23, mau 7.6 2.6/.3 *.15, pch 3.5 1.7/.2 *.14, org .6 .8/.2 *.13, gry 9.2 .5/.3 *.033'],
  ],
  148: [
    ['field', 'snd 2.1 .6/5 *.43, gry 12.7 4.8/.2 *.21, sag 1.6 .3/1 *.13, grs 1.5 .6/.9 *.13, mau 2.8 1/1.9 *.11, pch 6 2/3.2 *.052'],
    ['portrait', 'snd 2.6 .4/5 *.45, gry 10.7 1.4/1.1 *.25, blu 11.3 .4/1 *.17, lav 8.4 .3/2.4 *.12, tea 10.1 .8/.8 *.058, mau 6.2 .9/2.7 *.05'],
    ['fruit', 'snd 3.4 .2/3.3 *.37, gry 10.8 1.8/.9 *.3, pch 14.5 .6/.2 *.17, sag 6.5 2.7/1.3 *.15, grs 3.1 .5/1.1 *.054, mau 6 .8/1.2 *.04'],
    ['clouds', 'gry 2.4 .2/1.9 *.83, lav 2 .5/1.2 *.17, tea 1.9 .4/1.6 *.074'],
    ['shade', 'gry 11.6 2/.7 *.38, snd 11.1 1.4/1.6 *.33, sag 7.6 .3/1.9 *.29, mau 8.1 .9/1.1 *.052, lav 9.6 1.1/.9 *.041, tea 9.2 .9/1.9 *.041'],
    ['robes', 'mau 13.2 5/1.4 *.32, red 3.2 1.3/5 *.3, snd 11 5/2.2 *.24, pch 13.2 .7/.7 *.14, rbr 7.6 .6/1.8 *.038, fir 12.8 1.1/.5 *.027'],
  ],
  348: [
    ['night', 'gry 12.5 1.6/1.4 *.5, lav 12.7 4.8/.7 *.19, tea 4.1 .7/5 *.18, snd 11.8 .8/2.9 *.13, blu 9.6 2.2/2.2 *.094, sag 7.1 1.6/2.8 *.068'],
    ['figure', 'gry 12.3 .9/.4 *.57, snd 8 1.4/2.7 *.43, mau 8.6 1.4/2.2 *.036, pch 9.5 1.8/1.8 *.025, lav 11.6 .7/.5 *.021, sag 7.3 .9/.7 *.021'],
    ['mist', 'gry 11.1 2.1/1 *.38, lav 7.3 .2/2.1 *.23, tea .5 .2/4.6 *.15, snd 12.3 5/.7 *.13, blu 4.6 2.2/.2 *.11, sag 5.9 2/1.2 *.079', 'slate'],
    ['mist', 'gry 11.1 2.1/1 *.38, lav 7.3 .2/2.1 *.23, tea .5 .2/4.6 *.15, snd 12.3 5/.7 *.13, blu 4.6 2.2/.2 *.11, sag 5.9 2/1.2 *.079'],
    ['blooms', 'mau 4.3 2.8/1.7 *.44, snd 8.3 5/1.9 *.31, gry 5.5 2.8/2.1 *.25, pch 1.7 .7/.9 *.048, sag 3.3 .9/.7 *.026'],
    ['profile', 'rbr 12.6 3.5/.2 *.55, pch 14.6 4.3/.2 *.24, red 14.5 2.4/.2 *.21, snd 13.9 1.6/.4 *.071, org 3.9 .8/1.2 *.06'],
  ],
  448: [
    ['glow', 'snd 3.7 .4/4.4 *.52, gry 10.7 2.1/.9 *.34, mau 3.5 .3/2.5 *.14, pch 5.1 1.2/3.2 *.084, fir 12.3 .5/.7 *.024'],
    ['figure', 'gry 12.3 .9/.4 *.57, snd 8 1.4/2.7 *.43, mau 8.6 1.4/2.2 *.036, pch 9.5 1.8/1.8 *.025, lav 11.6 .7/.5 *.021, sag 7.3 .9/.7 *.021'],
    ['lights', 'gry 12 3.1/.6 *.48, pch 13.8 .4/.3 *.18, snd 8.2 1.1/3.5 *.18, mau 6.1 1.1/1.6 *.16, ylw 14.2 .1/.3 *.044, lav 10.9 .8/.4 *.023'],
    ['dusk', 'gry 13.6 2.1/.2 *.42, snd 1.3 .2/5 *.38, grs 1.5 .6/1.1 *.2, sag 6 2/1.6 *.07, fir 4.2 1.3/1.9 *.065, lav 11.7 .7/.9 *.045, tea 13.7 .7/.1 *.044'],
    ['shade', 'gry 11.6 2/.7 *.38, snd 11.1 1.4/1.6 *.33, sag 7.6 .3/1.9 *.29, mau 8.1 .9/1.1 *.052, lav 9.6 1.1/.9 *.041, tea 9.2 .9/1.9 *.041'],
    ['profile', 'rbr 12.6 3.5/.2 *.55, pch 14.6 4.3/.2 *.24, red 14.5 2.4/.2 *.21, snd 13.9 1.6/.4 *.071, org 3.9 .8/1.2 *.06'],
  ],
};

/**
 * A painting: Daggerfall's own subjects - a portrait, a figure, fruit, blooms, a field, a misty shore - in its own
 * colours, each laid by the subject's light and broken into a painter's dabs, in the record's moulded frame.
 */
export function paintPainting(ctx) {
  const { archive, record, width, height, seed } = ctx;
  const [subject, canvasRule, frameName] = PAINTINGS[archive]?.[record] ?? PAINTINGS[48][record % 6];
  const canvas = shadeSpec(canvasRule),
    moulding = shadeSpec(PAINTING_FRAMES[frameName ?? FRAME_OF[record % 6]]);
  const mats = materials([
    ['canvas', RAMPS.clothRed, canvas.runs, canvas.counts],
    ['frame', RAMPS.wood, moulding.runs, moulding.counts],
  ]);
  const surf = new Surface(width, height, { tile: false });
  const light = SUBJECTS[subject];
  const rim = 4,
    innerW = width - rim * 2,
    innerH = height - rim * 2;
  // the moulding's light across it, outside in: dark, lit, lit crest, a dark line at the canvas
  const MOULD = [0.3, 0.55, 0.85, 0.05];
  surf.each((x, y, i) => {
    const edge = Math.min(x, y, width - 1 - x, height - 1 - y);
    surf.height[i] = 0;
    if (edge < rim) {
      surf.mat[i] = mats.frame;
      surf.tone[i] = MOULD[Math.floor(Math.max(0, edge))] + (hash01(seed, x, y) - 0.5) * 0.08;
      return;
    }
    const across = (x + 0.5 - rim) / innerW,
      down = (y + 0.5 - rim) / innerH;
    const mottle = fbm(seed + 1, x, y, width, height, { cells: 4, octaves: 3 });
    surf.mat[i] = mats.canvas;
    // a painter's dabs: each texel its own touch
    surf.tone[i] = light(across, down, mottle) + (hash01(seed + 2, Math.floor(x + 0.5), Math.floor(y + 0.5)) - 0.5) * 0.18;
  });
  return { surf, mats, finish: { strength: 0, edge: 0, ao: 0, cast: 0 } };
}
