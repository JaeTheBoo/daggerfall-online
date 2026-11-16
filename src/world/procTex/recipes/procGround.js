// @ts-check
// The ground's tile sets: the twelve terrain archives (four climates, each with its winter and its rain set), 56
// records a set. A record is known by the ground classes at its corners (the marching-squares rule the tile map is
// built by: records 5-7 and 48 are dirt meeting water, 10-12 and 51 grass meeting dirt, and so on, the higher class at
// the top left), by an island of one class in another, or as a town's ground (paving, a ploughed field). Each class
// is painted by its climate's painter in its climate's shades, and classes mix where they meet by the climate's
// rules: stones and weed at a shore, mud under the water's edge, grass reaching into dirt.
import { Surface } from '../procSurface.js';
import { materials, shadeSpec } from '../procRamps.js';
import { fbm, hash01, smooth, stream, speckle, worley, wrap } from '../procNoise.js';
import { mottle, water, dirt, grass, rubble, snow } from '../procMaterials.js';
import { finish } from '../procFinish.js';

export const WATER = 0,
  DIRT = 1,
  GRASS = 2,
  STONE = 3;
// the four classes, then the stones (K) and weed (V) a shore has, which no plain record shows
const CLASS = 'WDGSKV';
const PEBBLE = 4,
  REED = 5,
  // a texel of the place's own class, darker than its plain record ever is: a rock at a snowy shore
  DEEP = 6;

/** Each transition record's classes at its top left, top right, bottom left and bottom right. */
export const CORNERS = Object.freeze({
  0: 'WWWW', 1: 'DDDD', 2: 'GGGG', 3: 'SSSS',
  5: 'DWWW', 6: 'DWDW', 7: 'DDDW', 48: 'DWWD',
  10: 'GDDD', 11: 'GDGD', 12: 'GGGD', 51: 'GDDG',
  15: 'SGGG', 16: 'SGSG', 17: 'SSSG', 53: 'SGGS',
  20: 'GWWW', 21: 'GWGW', 22: 'GGGW', 49: 'GWWG',
  25: 'SDDD', 26: 'SDSD', 27: 'SSSD', 52: 'SDDS',
  30: 'SWWW', 31: 'SWSW', 32: 'SSSW', 50: 'SWWS',
  34: 'DWGW', 35: 'GWSW', 36: 'DWSW', 37: 'DGDW', 38: 'DSDW', 39: 'DSDG',
  40: 'GDGW', 41: 'GSGW', 42: 'GSGD', 43: 'SDSW', 44: 'SGSW', 45: 'SGSD',
});
/** Each island record's surrounding class and the class of its island. */
export const ISLES = Object.freeze({
  4: 'WD', 8: 'DW', 9: 'DG', 13: 'GD', 14: 'GS', 18: 'SG', 19: 'WG', 23: 'GW', 24: 'DS', 28: 'SD', 29: 'WS', 33: 'SW',
});
/** A town's ground: paving, ground with paving across its lower right, and a ploughed field. */
export const TOWN = Object.freeze({ 46: 'paving', 47: 'pavedDirt', 54: 'field', 55: 'pavedGrass' });

/**
 * Each terrain archive's ground: its four classes (a painter `kind`, its `shades` as procRamps.js shadeSpec reads
 * them, its `tune`), the shades of its shore's stones, weed, paving and field, and a `meet` rule per pair of classes,
 * weightier first: each class reaching in as `letter share centre/width shift` - its share of the texels, peaking at
 * that lead (0 at the edge, 1 deep inside), drawn `shift` shades darker - and `t amount/width`, the class darkening
 * toward the edge. W D G S the classes, K shore stones, V weed, X the class darker than its plain ground ever is.
 * Desert 2-4, mountain 102-104, temperate 302-304, swamp 402-404: the plain set, then winter, then rain.
 */
export const CLIMATES = Object.freeze({
  2: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031' },
      { kind: 'sand', shades: 'snd 3.9 .9/1.1, ~pch 2 .6/.6 *.08' },
      { kind: 'sand', shades: 'snd 3.5 1/3.1, ~pch 2 .6/.6 *.071, ~mau 5.5 .8/.8 *.02, ~org 3 1.4/1.4 *.009', dark: 0.06 },
      { kind: 'gravel', shades: 'snd 7.6 1.3/1.6 *.81, pch 6.3 .2/.8 *.19, ~org 2 1/1 *.018' },
    ],
    shore: 'lav 9.8 1.1/1.5, ~rbr 8.5 .8/.8 *.008',
    weed: 'sag 7.7 1.4/.6 *.98, grs 1.4 .5/2.1 *.02',
    paving: 'snd 8.8 2.9/1.3, ~pch 2 .6/.6 *.011',
    field: 'snd 6.2 1.6/1.9, ~pch 5 1.4/1.4 *.08, ~org 2 1/1 *.035, ~mau 6.5 .8/.8 *.004',
    meet: {
      DS: 'S .15 .05/.14',
      DW: 'W .06 0/.08 1.6, S .68 .15/.16, V .39 -.05/.08, X .35 -.1/.08 8.2, t 1.2/.15',
      GW: 'X .96 -.25/.24 7.1',
      SD: 'D .92 -.2/.2',
      SW: 'W .62 -.15/.16 3.4, K .18 -.3/.28, X .15 .1/.12 6.1, t 3.3/.35',
      WD: 'D .37 .15/.12 5.7, S .29 0/.08 1.7, K .07 .1/.24, V .29 .2/.18',
      WG: 'G .93 -.1/.26 6.1, K .18 .25/.18, V .06 .25/.16, t 3/.45',
      WS: 'S .32 .05/.16 3.1, K .07 0/.24 .8, V .09 .25/.14, t 2.1/.45',
    },
  },
  3: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031' },
      { kind: 'sand', shades: 'snd 3.9 .9/1.1, ~pch 2 .6/.6 *.08' },
      { kind: 'sand', shades: 'snd 8.8 5/1.7 *.85, pch 1 .5/.5 *.1, fir 4 .5/.5 *.05, ~lav 7.5 1.2/1.2 *.015, ~mau 6.5 1.2/1.2 *.01, ~ylw 12.5 .4/.4 *.009', dark: 0.1 },
      { kind: 'gravel', shades: 'pch 7.8 .9/5 *.63, snd 9.3 1.2/2.4 *.37' },
    ],
    shore: 'org 10.8 5/.5',
    weed: 'sag 7.7 1.4/.6 *.98, grs 1.6 1.9/2.4 *.02',
    paving: 'snd 10.4 1.2/.9, ~gry 10.5 .8/.8 *.064, ~pch 1.5 .4/.4 *.016',
    field: 'snd 7.5 2.5/1.5, ~pch 7 2.2/2.2 *.114',
    meet: {
      DS: 'S .11 .05/.1',
      DW: 'V .39 -.05/.08, X .6 -.25/.14 9.1, t 1.2/.15',
      GS: 'S .44 -.3/.36, t 1.9/.75',
      GW: 'S .42 .1/.26 1.3, t 2.7/.63',
      SD: 'D .95 -.3/.46',
      SG: 'G .56 .1/.32 1.8',
      SW: 'W .74 -.3/.26 3.7, D .07 .4/.14 8.4, G .42 .05/.14 4.4',
      WD: 'D .61 0/.2 2.9, V .29 .2/.18',
      WG: 'G .66 .1/.22 4.1, S .25 .05/.08 1.7, V .06 .25/.16, t 3/.45',
      WS: 'G .3 .1/.16 5.4, S .09 0/.1 1.5, V .09 .25/.14, t 2.1/.45',
    },
  },
  4: {
    classes: [
      { kind: 'water', shades: 'blu 9.5 1.2/1.4, ~tea 11 1/1 *.031' },
      { kind: 'sand', shades: 'snd 4.4 .7/2, ~pch 3 .2/.2 *.067, ~org 0 .2/.2 *.006' },
      { kind: 'sand', shades: 'snd 7.1 2.8/1.3, ~pch 5 1/1 *.062, ~mau 6.5 .8/.8 *.02, ~org 0 .2/.2 *.009', dark: 0.06 },
      { kind: 'gravel', shades: 'snd 8.5 1.2/1.7 *.8, pch 8 .9/.4 *.2, ~org 2 1/1 *.008' },
    ],
    shore: 'lav 10.8 1.1/1.5, ~rbr 9.5 .8/.8 *.048',
    weed: 'sag 8.7 1.4/.6 *.99',
    paving: 'snd 7 .3/3.2, ~pch 13 .2/.2 *.011, ~org 5 2.2/2.2 *.01',
    field: 'snd 6.5 .2/2, ~pch 6.5 1.6/1.6 *.09, ~org 2 1/1 *.025, ~mau 7.5 .8/.8 *.004',
    meet: {
      DS: 'S .35 -.2/.2',
      DW: 'W .06 0/.08 1.6, S .71 .15/.14, V .39 -.05/.08',
      GW: 'X .72 -.2/.22 6.9',
      SD: 'D .7 -.05/.08',
      SW: 'W .62 -.15/.16 3.4, K .2 -.25/.26, X .09 .05/.18 5.7, t 3.6/.38',
      WD: 'D .37 .15/.12, S .96 -.15/.12 1.8, K .07 .1/.24, V .29 .2/.18',
      WG: 'G .94 -.1/.26 5.9, K .18 .25/.18, V .06 .25/.16, t 3/.45',
      WS: 'S .32 .05/.16 3.1, K .07 0/.24 .8, V .09 .25/.14, t 2.1/.45',
    },
  },
  102: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031' },
      { kind: 'earth', shades: 'snd 12.8 1.3/.7 *.85, grs 13.5 1.1/.2 *.15, ~pch 14 .6/.6 *.056, ~sag 11 1.8/1.8 *.054, ~gry 11.5 1.2/1.2 *.031, ~ylw 14.5 .4/.4 *.025' },
      { kind: 'sward', shades: 'sag 10.3 1/.9 *.35, snd 13.6 1.2/.2 *.32, gry 12.5 .7/1 *.18, grs 12.1 .5/.7 *.15, ~tea 14.5 .4/.4 *.042, ~pch 14 .6/.6 *.023, ~lav 13 .6/.6 *.013, ~ylw 14.5 .4/.4 *.007' },
      { kind: 'gravel', shades: 'gry 11.6 .6/1 *.96, ~lav 12.5 .8/.8 *.098, ~sag 9.5 .8/.8 *.08, ~snd 12 1/1 *.069, pch 14.4 .2/1.4 *.03, ~mau 11 .6/.6 *.014, ~tea 14 .2/.2 *.01, ~grs 12.5 .4/.4 *.01' },
    ],
    shore: 'lav 10 1.2/1.2, ~ylw 14 .4/.4 *.08',
    paving: 'gry 13.9 2.4/1.3 *.76, lav 13 .2/.2 *.18, org 8.5 .3/.2 *.07',
    field: 'snd 8.9 2/1.6, ~pch 8 2.2/2.2 *.02, ~gry 12.5 .8/.8 *.007',
    meet: {
      DG: 'G .45 0/.18 -1, S .05 .55/.28',
      DS: 'S .18 -.3/.42',
      DW: 'W .14 .05/.08 2.1, S .64 -.1/.3 -.9',
      GD: 'D .45 0/.18, S .09 1/.48',
      GS: 'S .08 .45/.24',
      GW: 'W .87 -.3/.36 2.8, S .1 1/.28',
      SD: 'D .81 -.3/.48',
      SG: 'G .96 -.05/.18 -.8',
      SW: 'W .32 .05/.28 2.9, G .05 .7/.18 -1.4',
      WD: 'D .29 .35/.24 -2.2, S .8 -.15/.32 -1, t 2.2/.3',
      WG: 'G .6 -.3/.26, S .06 .2/.12, t 2.2/.22',
      WS: 'G .06 .3/.22 -1.6, S .96 -.3/.3, t 2.6/.38',
    },
  },
  103: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031' },
      { kind: 'snow', shades: 'lav .7 2/.2 *.57, gry .4 .7/.3 *.43, ~tea .5 .4/.4 *.022' },
      { kind: 'snow', shades: 'lav .2 .4/.5 *.56, gry .3 .3/.3 *.44, ~tea .5 .4/.4 *.022' },
      { kind: 'snow', shades: 'lav .2 .4/.5 *.56, gry .1 .2/.4 *.44, ~tea 0 .2/.2 *.022' },
    ],
    shore: 'gry 9 1.5/1.5 *.5, lav 8 1.5/1.5 *.3, org 9 .6/.6 *.2',
    weed: 'sag 6 1.5/1.5',
    paving: 'gry 11.4 3/.6 *.89, lav 11.7 .4/.8 *.09',
    field: 'lav .2 .4/.5 *.56, gry .1 .2/.4 *.44, ~tea 0 .2/.2 *.022',
    meet: {
      DW: 'W .71 -.05/.14 1.4, X .23 .15/.12 6.3',
      GD: 'D .45 0/.18 1',
      GW: 'W .74 -.25/.2 2.1',
      SD: 'D .45 0/.18 1',
      SW: 'W .81 -.1/.22, X .16 .15/.16 4.5',
      WD: 'D .23 0/.16 4.2, X .05 .2/.18 5.6, t 1.2/.27',
      WG: 'G .55 0/.24, X .17 .2/.22 5.6, t 3.3/.38',
      WS: 'S .28 -.1/.22 4.8',
    },
  },
  104: {
    classes: [
      { kind: 'water', shades: 'blu 10.5 1.2/1.5, ~tea 11.5 .8/.8 *.028' },
      { kind: 'earth', shades: 'pch 14.8 1.2/1.4 *.64, sag 14 .5/.5 *.19, snd 15 .6/.2 *.17, ~gry 12.5 .8/.8 *.029, ~ylw 15 .2/.2 *.026' },
      { kind: 'sward', shades: 'sag 14.5 1.9/.2 *.55, pch 15 .8/.2 *.32, ~gry 13.5 .8/.8 *.111, mau 14.6 .2/.6 *.09, ~snd 13.5 .8/.8 *.051, org 8.1 5/.2 *.04, ~lav 14 .2/.2 *.012, ~ylw 15 .2/.2 *.007' },
      { kind: 'gravel', shades: 'gry 13.8 .8/.4 *.77, mau 14.7 .3/5 *.21, ~lav 14 .6/.6 *.092, ~sag 12 1/1 *.09, ~snd 13.5 .8/.8 *.047, ~pch 14 .6/.6 *.046, org 8.3 .8/.4 *.02' },
    ],
    shore: 'lav 9.5 1.2/1',
    weed: 'sag 9 1/1',
    paving: 'gry 15 1.5/.2 *.41, org 8.1 5/2.1 *.38, lav 12.9 .4/.5 *.21',
    field: 'snd 11.5 2.4/.5 *.86, pch 12.7 .2/.8 *.14',
    meet: {
      DG: 'G .45 0/.18 -1, S .08 .5/.24',
      DS: 'S .16 -.3/.44',
      DW: 'W .14 .05/.08 2, S .63 -.1/.3 -.8',
      GD: 'D .45 0/.18, S .09 .9/.44',
      GS: 'S .08 .4/.22',
      GW: 'W .94 -.3/.36 2.8, S .08 1/.48',
      SD: 'D .86 -.3/.46',
      SG: 'G .95 -.05/.18',
      SW: 'W .33 0/.3 2.9, G .05 .7/.2 -1.6',
      WD: 'D .26 .35/.22 -2.1, S .82 -.15/.32 -.9, t 2.2/.3',
      WG: 'G .66 -.3/.24, S .07 .2/.12, t 2.2/.22',
      WS: 'G .06 .15/.26 -1.4, S .94 -.3/.3, t 2.6/.38',
    },
  },
  302: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031', tune: { base: 0.37, amp: 0.72, fine: 0.16, texel: 0.14 } },
      { kind: 'earth', shades: 'snd 9.5 2.1/.3, ~pch 8 2.6/2.6 *.013, ~gry 11.5 .4/.4 *.009', tune: { amp: 0.14, fine: 0.11, bump: 0.16, stones: 13, specks: 9 } },
      { kind: 'sward', shades: 'grs 12.4 1.5/.2 *.56, sag 9.4 .8/.7 *.44', tune: { amp: 0.27, cells: 5, texel: 0.35, bump: 0.47, blades: 1.9, dark: 0.19, light: 0.09 } },
      { kind: 'gravel', shades: 'gry 8.4 .2/1.8 *.67, lav 11.3 .4/.9 *.32, ~snd 12 1/1 *.039, ~pch 14 .6/.6 *.019', tune: { base: 0.66, amp: 0.36, cells: 12, fine: 0.13, texel: 0.15, bump: 4.6, pebbles: 0.26 } },
    ],
    weed: 'sag 6.5 1/.8',
    shore: 'gry 10.5 1/1 *.6, lav 10 1.2/1 *.4, ~mau 6 .8/.8 *.04',
    paving: 'gry 8.9 3/1.2',
    field: 'snd 8.9 2/1.6, ~pch 8 2.2/2.2 *.02, ~gry 12.5 .8/.8 *.007',
    meet: {
      DG: 'G .47 -.3/.66, S .07 .2/.4 .8, t 1.1/.88',
      DS: 'S .28 -.3/.32',
      DW: 'W .17 0/.1 2, S .53 .05/.26, t 2.6/.43',
      GD: 'D .47 -.3/.4 1.5, S .06 .15/.2 1.1',
      GS: 'D .11 -.05/.18 2.2, S .17 -.25/.24, t -1.2/.15',
      GW: 'W .84 -.25/.36 2.9, S .2 -.3/.24, t -.9/.73',
      SD: 'D .9 -.3/.42 1.4, t -1/.25',
      SG: 'D .12 .15/.16 2.9, G .77 -.05/.2',
      SW: 'W .34 0/.3 2.9, t -1.8/.4',
      WD: 'D .18 -.15/.38 2.8, G .21 .35/.24 -3.6, S .61 -.15/.34, t 2.2/.3',
      WG: 'G .33 -.3/.28 -1.3, S .06 .1/.16, t 2.2/.22',
      WS: 'S .93 -.3/.3 -1.2, X .04 .15/.18 5.6, t 2.6/.38',
    },
  },
  303: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031' },
      { kind: 'snow', shades: 'gry .1 5/.6 *.66, lav .6 1/.2 *.34, ~blu 0 .2/.2 *.015, ~sag 0 .2/.2 *.014' },
      { kind: 'snow', shades: 'gry .1 5/.6 *.59, lav .6 .8/.2 *.41, ~sag .5 .4/.4 *.021, ~blu 0 .2/.2 *.015, ~tea 0 .2/.2 *.005' },
      { kind: 'snow', shades: 'gry 0 .2/.7 *.58, lav .3 .7/.4 *.42, ~blu .5 .4/.4 *.015, ~sag .5 .4/.4 *.014, ~tea .5 .4/.4 *.005' },
    ],
    shore: 'snd 10.9 2/1.1 *.97, ~pch 13.5 .8/.8 *.103, org 8.6 .9/.2 *.03',
    weed: 'sag 6 1.2/1',
    paving: 'gry 8.9 3/1.2',
    field: 'gry 0 .2/.5 *.61, lav .6 .7/.2 *.39, ~sag 0 .2/.2 *.016, ~blu 0 .2/.2 *.015, ~tea 0 .2/.2 *.005',
    meet: {
      DS: 'S .45 0/.18 .9',
      DW: 'W .48 -.25/.18 1.6, K .08 .05/.1 1.5, X .57 -.05/.16 8.3',
      GW: 'W .53 0/.12 2.3, X .17 .05/.14 8.3',
      SD: 'D .45 0/.18, X .11 .15/.1 6.6',
      SW: 'W .4 -.3/.3 2.5, X .55 .1/.24 8.1',
      WD: 'D .72 0/.36 9.6, K .06 .05/.32 1.2, t 2.2/.3',
      WG: 'G .64 -.3/.28 5.4, t 1.8/.22',
      WS: 'S 1 -.25/.28 8, t 2.3/.4',
    },
  },
  304: {
    classes: [
      { kind: 'water', shades: 'blu 9.5 1.2/1.4, ~tea 11 1/1 *.031' },
      { kind: 'earth', shades: 'snd 10.5 2.1/.3, ~gry 12.5 .4/.4 *.009, ~pch 7 1.8/1.8 *.008' },
      { kind: 'sward', shades: 'sag 11.7 1.5/.5, ~grs 10.5 .4/.4 *.112' },
      { kind: 'gravel', shades: 'gry 9.4 .2/1.8 *.66, lav 12.3 .4/.9 *.32, ~pch 14 .6/.6 *.033, ~snd 13 1/1 *.025, org 8.1 .3/.5 *.02' },
    ],
    weed: 'sag 7 1/.8',
    shore: 'lav 8 1/1.5 *.6, gry 11.5 1/1 *.4, ~mau 7 .8/.8 *.04',
    paving: 'gry 9.8 2.9/1.3, ~lav 8.5 2.8/2.8 *.008',
    field: 'snd 9.8 1.9/1.5 *.99, ~pch 10 2.2/2.2 *.045',
    meet: {
      DG: 'G .47 -.3/.66, S .07 .2/.4 .9, t 1.1/.88',
      DS: 'S .26 -.3/.32',
      DW: 'W .43 -.3/.24 1.8, S .53 0/.36, t 2.5/.5',
      GD: 'D .47 -.3/.4 1.5, S .06 .15/.2 1.2',
      GS: 'D .11 -.05/.18 2.2, S .15 -.25/.26',
      GW: 'W .9 -.3/.38 2.9, S .2 -.3/.24 .8',
      SD: 'D .9 -.3/.42 1.4, t -1/.25',
      SG: 'D .12 .15/.16 2.9, G .77 -.05/.2',
      SW: 'W .34 0/.3 2.9, t -1.8/.4',
      WD: 'D .17 -.05/.32 2.8, G .21 .35/.24 -3.1, S .56 -.1/.32, t 2.2/.3',
      WG: 'G .33 -.3/.28 -1, S .06 .1/.16, t 2.2/.22',
      WS: 'S .94 -.3/.3 -1.1, t 2.6/.38',
    },
  },
  402: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031' },
      { kind: 'mud', shades: 'grs 14.5 .9/.2 *.37, sag 10 1/.8 *.27, blu 13.8 .2/.5 *.18, tea 13 .7/.7 *.15, ~gry 11.5 .8/.8 *.043, ~snd 13 .6/.6 *.028, org 9.8 .3/.3 *.02, ~pch 15 .2/.2 *.01' },
      { kind: 'marsh', shades: 'pch 13.3 1.2/1.5 *.47, grs 11.4 .3/2.3 *.34, sag 14 3.7/.4 *.14, ~snd 12.5 1.2/1.2 *.113, org 8.4 3.8/.3 *.03, ~gry 13.5 .4/.4 *.011' },
      { kind: 'moss', shades: 'grs 11.6 .4/1.8 *.48, sag 11.5 1/.3 *.48, org 11.3 1.5/.4 *.04, ~tea 14 .6/.6 *.009' },
    ],
    weed: 'sag 5.5 .8/.8',
    shore: 'lav 10 1.5/1.5 *.6, snd 13.5 .5/.5 *.4',
    paving: 'gry 8.9 3/1.2',
    field: 'pch 9.4 .2/2.3 *.64, snd 9.6 .4/1 *.36',
    meet: {
      DG: 'G .55 -.25/.42 .9',
      DW: 'W .55 -.3/.62 3.2',
      GD: 'D .3 .1/.3, t 1.1/.88',
      GW: 'W .49 -.3/.36 3.5, D .44 .2/.32',
      SG: 'G .45 0/.18 1',
      SW: 'W .95 -.3/.38 3.1, t -1.2/.15',
      WD: 'D .28 -.3/.56, t 2.2/.45',
      WG: 'D .46 -.3/.36 -1, G .29 -.3/.26 -1.3, t 2.9/.25',
      WS: 'S .27 -.3/.4 -2.4, t 1.5/.45',
    },
  },
  403: {
    classes: [
      { kind: 'water', shades: 'blu 8.5 1.2/1.4, ~tea 10 1/1 *.031' },
      { kind: 'snow', shades: 'gry 9.8 3.4/.3 *.76, lav 8.7 5/.2 *.24, ~sag 4.5 1.2/1.2 *.067', tune: { amp: 0.6, cells: 6, octaves: 3, fine: 0.04, texel: 0.03, bump: 1.6 } },
      { kind: 'snow', shades: 'gry 0 .2/.6 *.56, lav .2 1.4/.5 *.44, ~blu 0 .2/.2 *.014, ~sag 0 .2/.2 *.006' },
      { kind: 'snow', shades: 'gry 0 .2/1.8 *.57, lav 0 .2/.9 *.41, ~sag 7 3/3 *.102, grs 10.1 .3/3.2 *.02, ~blu 0 .2/.2 *.009, ~tea 1 .6/.6 *.004', tune: { blades: 2.4, clumps: 1, spread: 4, lean: [0.2, 1], dark: 0.6, light: 0, length: 3 } },
    ],
    shore: 'pch 12.3 .2/2.8 *.49, snd 12.5 .3/1.3 *.42, org 8.1 5/1.1 *.09',
    paving: 'gry 8.9 3/1.2',
    field: 'gry .5 .3/.2 *.56, lav .3 5/.4 *.44, ~blu 0 .2/.2 *.014, ~sag 0 .2/.2 *.007, ~tea 0 .2/.2 *.004',
    meet: {
      DG: 'G .5 -.3/.4',
      DS: 'S .23 -.05/.44',
      DW: 'W .78 -.3/.32 3.2, S .11 0/.92 2.5',
      GD: 'D .31 .05/.14',
      GW: 'W .24 0/.12 3.3, D .23 .05/.2, X .37 -.3/.2 10.7',
      SD: 'D 1 -.15/.16, t 1.2/.15',
      SG: 'D .05 .8/.08 -.9, G .45 0/.18',
      SW: 'W .58 -.05/.16 2.7, D .19 .15/.14 -.8, X .05 .55/.22 12.4, t 1.7/.3',
      WD: 'D .19 .05/.4 1.3, S .08 -.3/.56 6.6, X .08 -.1/.56 5.6, t 2.2/.45',
      WG: 'D .17 0/.24, G .56 -.25/.28 3.4, t 2.9/.25',
      WS: 'D .17 .15/.16, S .5 -.25/.24 3.6, t 1.2/.35',
    },
  },
  404: null,
});
const climateOf = (archive) => CLIMATES[archive] ?? CLIMATES[archive - 2] ?? CLIMATES[302];

/** How every ground set is finished: its light, shadows and how far its shades spread (a climate may set its own). */
export const GROUND_FINISH = { strength: 0.55, cast: 0.2, ao: 0.15, contrast: 0.42, spread: 0.9, hsoft: 0.6 };

/** The archives this module paints. */
export const TERRAIN_ARCHIVES = Object.freeze([2, 3, 4, 102, 103, 104, 302, 303, 304, 402, 403, 404]);

/** How much of each class the place (x, y) of a record is, before noise: by its corners, its island, or its town plan. */
export function classWeights(record, x, y, fullW = 64) {
  const relU = (x + 0.5) / fullW,
    relV = (y + 0.5) / fullW;
  const w = [0, 0, 0, 0];
  const corners = CORNERS[record];
  if (corners) {
    const cell = [...corners].map((cellH) => CLASS.indexOf(cellH));
    w[cell[0]] += (1 - relU) * (1 - relV);
    w[cell[1]] += relU * (1 - relV);
    w[cell[2]] += (1 - relU) * relV;
    w[cell[3]] += relU * relV;
    return w;
  }
  const isle = ISLES[record];
  if (isle) {
    const [opts, i] = [...isle].map((cellH) => CLASS.indexOf(cellH));
    const dist = Math.hypot(relU - 0.5, relV - 0.5) / 0.42;
    // an island of land in land is thin, its middle still flecked with what surrounds it
    const full = i === WATER || opts === WATER ? 1 : 0.72;
    const inner = (1 - smooth(0.35, 1.5, dist)) * full;
    w[i] += inner;
    w[opts] += 1 - inner;
    return w;
  }
  w[DIRT] = 1;
  return w;
}

/**
 * Each painter kind's settings: the mottle's level (`base`), swing (`amp`) and size (`cells`), its grain in clumps
 * (`fine`) and texel by texel (`texel`), its relief (`bump`), and the pebbles or blades laid over it. A climate's
 * class may override any of them (`tune`).
 */
export const KINDS = Object.freeze({
  water: { base: 0.45, amp: 0.45, cells: 3, fine: 0.1, texel: 0.22, bump: 0 },
  earth: { base: 0.5, amp: 0.12, cells: 4, fine: 0.05, texel: 0.12, bump: 0.3, stones: 5, specks: 3 },
  mud: { base: 0.5, amp: 0.16, cells: 4, fine: 0.08, texel: 0.3, bump: 0.6, pebbles: 0.08 },
  sand: { base: 0.55, amp: 0.14, cells: 3, fine: 0.08, texel: 0.26, bump: 0.5, pebbles: 0.05 },
  gravel: { base: 0.58, amp: 0.26, cells: 6, fine: 0.1, texel: 0.4, bump: 1.2, pebbles: 0.14 },
  moss: { base: 0.55, amp: 0.24, cells: 6, fine: 0.1, texel: 0.36, bump: 1.2, pebbles: 0.1 },
  sward: { base: 0.45, amp: 0.1, cells: 4, fine: 0.06, texel: 0.22, bump: 0.4, blades: 3, lean: [0.35, 1.1], dark: 0.22, light: 0.2 },
  marsh: { base: 0.5, amp: 0.16, cells: 4, fine: 0.08, texel: 0.3, bump: 0.4, blades: 3.2 },
  snow: { base: 0.55, amp: 0.1, cells: 2, fine: 0.05, texel: 0.06, bump: 1.4 },
});

/** Paint one class over the places `mask` holds, by its kind and its climate's settings for it. */
function paintClass(surf, mat, kind, mask, seed, opt) {
  const tune = { ...KINDS[kind], ...(opt.tune ?? {}) };
  const base = tune.base - (opt.dark ?? 0);
  if (kind === 'water') {
    water(surf, { mat, mask, seed, amp: tune.amp, fine: tune.fine, base });
    surf.each((x, y, i) => mask(x, y) && (surf.tone[i] += (hash01(seed + 9, x, y) - 0.5) * 2 * tune.texel));
    return;
  }
  mottle(surf, { mat, base, amp: tune.amp, bump: tune.bump, cells: tune.cells, octaves: tune.octaves, seed, mask, fine: tune.fine, texel: tune.texel });
  if (tune.blades) {
    const { lean, dark, light, clumps, spread } = tune;
    grass(surf, { mat, seed: seed + 5, density: tune.blades, mask, noBase: true, lean, dark, light, clumps, spread, length: tune.length });
  }
  if (tune.pebbles || tune.stones || tune.specks)
    dirt(surf, { mat, mask, seed: seed + 1, pebbles: tune.pebbles ?? 0, stones: tune.stones, specks: tune.specks, noBase: true });
}

/** Paving: flat stones of irregular outline with thin pale joints between them, the joints the paving's lightest. */
function paving(surf, mat, mask, seed) {
  rubble(surf, { mat, mortar: mat, cx: 8, cy: 8, warp: 1.2, flat: true, gap: 0.55, bevel: 0.5, relief: 0.6, seed, base: 0.55, toneVar: 0.04, amp: 0.28, mortarTone: 0.97, mask });
  // rubble paints every place; take back what lies outside the mask
  return mask;
}

/**
 * Paint terrain record `record` of archive `archive` (64 x 64, tiling): each texel's class drawn from the set's
 * measured mix for its place (procGroundBlend.js), in clumps; each class painted by its climate; stones and weed where
 * land meets water. Answers the picture.
 */
export function paintTerrain(archive, record) {
  const fullW = 64;
  const clim = climateOf(archive);
  const names = ['water', 'dirt', 'grass', 'stone', 'shore', 'paving', 'weed', 'murk', 'field'];
  // each class and each of the climate's other grounds drawn in its own shades; the paving's joints its lightest
  const shades = [
    ...clim.classes.map((cell) => cell.shades),
    clim.shore ?? SHORE_SHADES,
    clim.paving ?? PAVING_SHADES,
    clim.weed ?? clim.classes[GRASS].shades,
    clim.murk ?? MURK_SHADES,
    clim.field ?? clim.classes[DIRT].shades,
  ].map((text) => shadeSpec(text));
  const classRuns = shades.slice(0, 4).map((spec) => spec.runs);
  const runs = shades.map((spec) => spec.runs);
  const counts = shades.map((spec) => spec.counts);
  const seed = archive * 131 + record * 7 + 3;
  const town = TOWN[record];
  const PAVE = 9,
    FIELD = 10;
  const layout = town ? null : layClasses(clim, record, seed, classRuns);
  // a class reaching into another can lie outside its own shades (mud under water): its runs moved by whole shades
  const moved = layout ? [...new Set(layout.moved.filter(Boolean))] : [];
  for (const key of moved) {
    const [k, by] = key.split(':').map(Number);
    names.push(key);
    const move = (shade) => Math.min(15, Math.max(0, shade + by));
    runs.push(runs[k].map(([run, lo, hi, share]) => (share === undefined ? [run, move(lo), move(hi)] : [run, move(lo), move(hi), share])));
    const out = counts[k] ? {} : null;
    for (const [idx, n] of Object.entries(counts[k] ?? {})) {
      const at = (Number(idx) & 0xf0) | move(Number(idx) & 15);
      out[at] = (out[at] ?? 0) + n;
    }
    counts.push(out);
  }
  const mats = materials(names.map((n, k) => [n, RAMP_OF[Math.min(k, RAMP_OF.length - 1)], runs[k], counts[k] ?? undefined]));
  const surf = new Surface(fullW, fullW);
  const cls = new Uint8Array(surf.gw * surf.gh);
  surf.each((x, y, i) => {
    if (town === 'paving') cls[i] = PAVE;
    else if (town === 'pavedDirt' || town === 'pavedGrass') {
      // the paving's edge runs from the bottom left to the top right, ragged by the stones that make it
      const edge = (x + 0.5) / fullW + (y + 0.5) / fullW - 1 + (fbm(seed + 9, x, y, fullW, fullW, { cells: 6, octaves: 2 }) - 0.5) * 0.18;
      cls[i] = edge > 0.06 ? PAVE : town === 'pavedDirt' ? DIRT : GRASS;
    } else if (town === 'field') cls[i] = FIELD;
    else cls[i] = layout.cls[texelOf(x, y, fullW)];
  });
  const mask = (k) => (x, y) => cls[surf.idx(x, y)] === k;
  for (let k = 0; k < 4; k++) paintClass(surf, mats[names[k]], clim.classes[k].kind, mask(k), seed + k * 101, clim.classes[k]);
  if (town) {
    const pave = mask(PAVE);
    const keep = [];
    surf.each((x, y, i) => (pave(x, y) ? null : keep.push([i, surf.mat[i], surf.tone[i], surf.height[i]])));
    paving(surf, mats.paving, pave, seed + 600);
    for (const [i, matIdx, frac, hgt] of keep) {
      surf.mat[i] = matIdx;
      surf.tone[i] = frac;
      surf.height[i] = hgt;
    }
    if (town === 'field') {
      paintClass(surf, mats.field, 'earth', mask(FIELD), seed + 700, {});
      furrows(surf, seed);
    }
  } else dressClumps(surf, mats, layout, seed);
  return finish(surf, mats, { archive, record, ...GROUND_FINISH, ...(clim.finish ?? {}) });
}

/** The texel a place lies in, wrapped onto the tile. */
const texelOf = (x, y, fullW) => wrap(Math.floor(y + 0.5), fullW) * fullW + wrap(Math.floor(x + 0.5), fullW);

/** Each class's clumps where it reaches into another: their size in texels, how much they follow slow noise, and how
 * much each texel is its own. */
const CLUMP = [
  { size: 2.2, smooth: 0.5, grain: 0.15 },
  { size: 2.2, smooth: 0.4, grain: 0.15 },
  { size: 1.8, smooth: 0.3, grain: 0.2 },
  { size: 3.6, smooth: 0.35, grain: 0.08 },
  { size: 3.2, smooth: 0.35, grain: 0.1 },
  { size: 1.8, smooth: 0.3, grain: 0.2 },
  { size: 2, smooth: 0.3, grain: 0.25 },
];
const SHORE = 1,
  WEED = 2,
  MURK = 3,
  ROCK = 4;
/** Water reaching into land: dark teal, flecked with the water's own deep blue. */
const MURK_SHADES = 'tea 11 1.2/1.2, ~blu 12 .8/.8 *.3';
/** A climate's shore stones and paving when it names none: grey stones, lit at their tops. */
const SHORE_SHADES = 'lav 10 1.2/1.5, ~gry 10.5 1/1 *.3';
const PAVING_SHADES = 'gry 8.9 3/1.2';

/**
 * Lay a record's classes texel by texel. Each texel reads its mix from the set's measured shares - by how far the
 * weightier class leads (a corner record) or by its ring (an island) - and draws its class against clump fields, one
 * per class, each spread evenly over 0..1 so a share is met. Answers the classes, the shore roles, and the shade
 * each texel's own class shifts by.
 */
function layClasses(clim, record, seed, classRuns) {
  const fullW = 64;
  const count = fullW * fullW;
  const fields = CLUMP.map((clump, k) => evenField(seed + 401 + k * 17, clump, fullW));
  const cls = new Uint8Array(count);
  const role = new Uint8Array(count);
  const shift = new Float32Array(count);
  const moved = new Array(count).fill('');
  const isle = ISLES[record];
  const order = [DEEP, STONE, PEBBLE, GRASS, REED, DIRT, WATER];
  const shadeSpan = classRuns.map((list) => Math.max(...list.filter((run) => run[3] === undefined).map((run) => run[2] - run[1] + 1)));
  for (let y = 0; y < fullW; y++)
    for (let x = 0; x < fullW; x++) {
      const i = y * fullW + x;
      const mix = isle ? isleMix(clim, isle, x, y, seed) : meetMix(clim, record, x, y, seed, fullW);
      let own = mix.own,
        left = 1;
      for (const k of order) {
        const share = mix.shares[k];
        if (!share || k === mix.own) continue;
        if (fields[k][i] < share / left) {
          own = k;
          break;
        }
        left = Math.max(1e-6, left - share);
      }
      if (own === DEEP) {
        cls[i] = mix.own;
        role[i] = ROCK;
        if (mix.own < PEBBLE) moved[i] = `${mix.own}:${Math.round(mix.reach[DEEP])}`;
        continue;
      }
      cls[i] = own;
      if (own === mix.own) shift[i] = mix.shift / shadeSpan[own];
      else if (own < PEBBLE && Math.abs(mix.reach[own]) >= 0.8) moved[i] = `${own}:${Math.round(mix.reach[own])}`;
      // a third class in a pair with water is the shore's own stones and weed, not that class's ground
      const third = own !== mix.own && own !== mix.other;
      if ((mix.wet && third && own === STONE) || own === PEBBLE) role[i] = SHORE;
      if ((mix.wet && third && own === GRASS) || own === REED) role[i] = WEED;
      if (own === WATER && mix.own !== WATER && mix.shares[WATER] < 0.5) role[i] = MURK;
    }
  return { cls, role, shift, moved };
}

/**
 * A clump field over the tile's texels, ranked so it is even on 0..1: cells of `size` texels, eased by slow noise
 * (`smooth`), each texel jittered on its own (`grain`) so a clump's edge is ragged and specks fall inside it.
 */
function evenField(seed, clump, fullW) {
  const cells = Math.max(2, Math.round(fullW / clump.size));
  const raw = new Float32Array(fullW * fullW);
  const cellShare = 1 - clump.smooth - clump.grain;
  for (let y = 0; y < fullW; y++)
    for (let x = 0; x < fullW; x++) {
      const cell = worley(seed, x + 0.5, y + 0.5, fullW, fullW, cells, cells);
      const slow = fbm(seed + 2, x, y, fullW, fullW, { cells: 6, octaves: 3 });
      raw[y * fullW + x] = cellShare * hash01(seed + 1, cell.id) + clump.smooth * slow + clump.grain * hash01(seed + 3, x, y);
    }
  const rank = [...raw.keys()].sort((a, b) => raw[a] - raw[b]);
  const out = new Float32Array(raw.length);
  rank.forEach((at, k) => (out[at] = (k + 0.5) / raw.length));
  return out;
}

/** A climate's rule for two classes meeting, read once: each class reaching in, and the own class's darkening. */
const RULES = new Map();
function ruleOf(clim, first, second) {
  const key = CLASS[first] + CLASS[second];
  const text = clim.meet?.[key] ?? `${CLASS[second]} .45 0/.18`;
  if (!RULES.has(text)) {
    const rule = { reach: [], own: null };
    for (const part of text.split(',')) {
      const [letter, peakText, shapeText, shiftText] = part.trim().split(/\s+/);
      if (letter === 't') {
        const [amount, width] = peakText.split('/').map(Number);
        rule.own = { amount, width };
        continue;
      }
      const [centre, width] = shapeText.split('/').map(Number);
      rule.reach.push({ k: letter === 'X' ? DEEP : CLASS.indexOf(letter), peak: Number(peakText), centre, width, shift: Number(shiftText ?? 0) });
    }
    RULES.set(text, rule);
  }
  return RULES.get(text);
}

/** The mix where `own` leads `other` by `lead` (0 at the edge, 1 deep inside), by the climate's rule for the pair. */
function mixAt(clim, own, other, lead) {
  const shares = [0, 0, 0, 0, 0, 0, 0],
    reach = [0, 0, 0, 0, 0, 0, 0];
  const rule = ruleOf(clim, own, other);
  for (const bump of rule.reach) {
    shares[bump.k] = Math.min(1, bump.peak * Math.exp(-0.5 * ((lead - bump.centre) / bump.width) ** 2));
    reach[bump.k] = bump.shift;
  }
  const shift = rule.own ? rule.own.amount * Math.exp(-0.5 * (lead / rule.own.width) ** 2) : 0;
  return { own, other, shares, reach, shift, wet: own === WATER || other === WATER };
}

/** The mix at texel (x, y) of a corner record: its two weightiest classes, the lead wandering with slow noise. */
function meetMix(clim, record, x, y, seed, fullW) {
  const w = classWeights(record, x, y, fullW);
  const fade = smooth(0, 12, Math.min(x, fullW - 1 - x, y, fullW - 1 - y));
  const score = w.map((weight, k) => (weight > 0 ? weight + (fbm(seed + k * 31, x, y, fullW, fullW, { cells: 3, octaves: 4 }) - 0.5) * 0.5 * fade : -9));
  const [first, second] = [0, 1, 2, 3].sort((a, b) => score[b] - score[a]);
  if (score[second] < -1) return { own: first, other: first, shares: new Array(7).fill(0), reach: new Array(7).fill(0), shift: 0, wet: false };
  return mixAt(clim, first, second, Math.max(0, Math.min(1, score[first] - score[second])));
}

/** An island's shore lies this far from the middle, and a lead of 1 this many texels from the shore. */
const ISLE_SHORE = 23,
  ISLE_SPAN = 24;

/** The mix at texel (x, y) of an island record: by its distance from the shore, which wanders a few texels. */
function isleMix(clim, isle, x, y, seed) {
  const inner = CLASS.indexOf(isle[1]),
    outer = CLASS.indexOf(isle[0]);
  const from = Math.hypot(x + 0.5 - 32, y + 0.5 - 32) + (fbm(seed + 7, x, y, 64, 64, { cells: 4, octaves: 3 }) - 0.5) * 9 - ISLE_SHORE;
  const lead = Math.min(1, Math.abs(from) / ISLE_SPAN);
  return from < 0 ? mixAt(clim, inner, outer, lead) : mixAt(clim, outer, inner, lead);
}

/**
 * Give the laid classes their relief: a class's own texels take their measured shade shift (wet ground darkens by the
 * water); stones by the water become lit pebbles of the shore's own runs, weed there tufts of the weed's; a stone
 * reaching into land is domed as a pebble too.
 */
function dressClumps(surf, mats, layout, seed) {
  surf.each((x, y, i) => {
    const at = texelOf(x, y, surf.w);
    surf.tone[i] -= layout.shift[at];
    if (layout.moved[at] && (!layout.role[at] || layout.role[at] === ROCK)) surf.mat[i] = mats[layout.moved[at]];
    const cls = layout.cls[at];
    if (layout.role[at] === MURK) {
      surf.mat[i] = mats.murk;
      surf.tone[i] = 0.25 + hash01(seed + 4, x, y) * 0.5;
      return;
    }
    if (cls !== STONE && !layout.role[at]) return;
    // a stone's dome follows the very clump it was drawn from
    const clump = layout.role[at] === ROCK ? DEEP : cls === PEBBLE ? PEBBLE : STONE;
    const cells = Math.max(2, Math.round(surf.w / CLUMP[clump].size));
    const cell = worley(seed + 401 + clump * 17, x + 0.5, y + 0.5, surf.w, surf.h, cells, cells);
    const dome = Math.max(0, 1 - (cell.d1 / (CLUMP[clump].size * 0.62)) ** 2);
    if (layout.role[at] === SHORE) {
      surf.mat[i] = mats.shore;
      surf.tone[i] = 0.22 + hash01(seed + 5, cell.id) * 0.2 + hash01(seed + 6, x, y) * 0.35 + dome * 0.2;
      surf.height[i] += dome * 1.8;
    } else if (layout.role[at] === WEED) {
      surf.mat[i] = mats.weed;
      surf.tone[i] = 0.32 + hash01(seed + 8, x, y) * 0.4;
      surf.height[i] += 0.5;
    } else surf.height[i] += dome * 1.2;
  });
}

/** A ploughed field: furrows down the tile, each ridge lit on its left and shadowed on its right. */
function furrows(surf, seed) {
  const rng = stream(seed + 77);
  const period = 6 + rng.int(2);
  surf.each((x, y, i) => {
    const relU = ((x + 0.5 + (fbm(seed + 3, x, y, surf.w, surf.h, { cells: 2, octaves: 2 }) - 0.5) * 3) % period) / period;
    surf.height[i] += Math.sin(relU * Math.PI * 2) * 0.45;
    surf.tone[i] += Math.cos(relU * Math.PI * 2) * 0.015;
  });
}

/** The fallback ramps drawn in when no palette is loaded: the classes, shore, paving, weed, murk and field. */
const RAMP_OF = [
  [[6, 14, 36], [22, 50, 104], [54, 100, 170], [140, 176, 220]],
  [[36, 22, 11], [108, 74, 40], [176, 134, 82], [206, 166, 110]],
  [[12, 26, 7], [37, 67, 18], [75, 110, 36], [134, 160, 74]],
  [[14, 14, 16], [58, 58, 62], [116, 116, 120], [190, 190, 194]],
  [[40, 44, 46], [70, 76, 76], [100, 106, 104], [132, 136, 132]],
  [[50, 50, 54], [100, 100, 106], [150, 150, 156], [200, 200, 206]],
  [[30, 56, 24], [66, 106, 50], [120, 156, 84]],
  [[8, 30, 34], [20, 64, 70], [44, 100, 110]],
  [[60, 40, 20], [130, 96, 56], [200, 160, 104]],
];
