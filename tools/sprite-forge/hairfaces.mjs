// Each face's hair, measured off Daggerfall's own faces (FACE<gender><race>I0.CIF): its colour and its style, for
// src/systems/studioArt/forgeHair.js. The faces stand on the paper doll at their own offsets, so one chin, one middle
// and one face's breadth hold for every face of a gender. Hair is what is drawn outside the face's oval, less the
// race's skin; its colour the palette's runs it is drawn in. Its style is its outline: hair beside the cheeks, how far
// below the chin it hangs on each side, and a band tying it (a tie's gold, which no hair is drawn in).
//
//   ARENA2_PATH=... node tools/sprite-forge/hairfaces.mjs      writes src/systems/studioArt/forgeHairFaces.json
import { readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { CifRciFile } from '../../src/formats/cifRciFile.js';
import { ImgFile } from '../../src/formats/imgFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { skinIndices, RUNS_OF } from './haircolours.mjs';
import { isMain } from '../lib/isMain.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
export const OUT = join(HERE, '..', '..', 'src', 'systems', 'studioArt', 'forgeHairFaces.json');
/** The races with hair, in Daggerfall's order (their art index); the Argonian's faces have none. */
export const RACES = Object.freeze(['breton', 'redguard', 'nord', 'darkelf', 'highelf', 'woodelf', 'khajiit']);
export const FACES = 10;
/** A tie's gold: the palette's bright yellows a band is drawn in. Blond hair is drawn in them too, so no band is told on
 *  blond hair. */
export const TIE = Object.freeze([[144, 151]]);
/**
 * What decides a style, in the paper doll's pixels and shares: how near the chin a man's hair beside his face must
 * reach to hang to his shoulders (`reach`); how far below it a woman's must to be long (`long`); a tail's least drop
 * below the chin (`hang`) while the other side keeps above `clear`; a band's least texels (`tie`); the most a head
 * rises over the face's brow and is bald (`bald`); the light three quarters of a grey's texels lie under that makes
 * it white (`white`).
 */
export const RULES = Object.freeze({ reach: -4, long: 2, hang: 5, clear: -4, tie: 2, bald: 3, white: 140 });

const lum = (c) => 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
const inRuns = (i, runs) => runs.some(([lo, hi]) => i >= lo && i <= hi);
const median = (a) => [...a].sort((x, y) => x - y)[a.length >> 1];

/**
 * A gender's face on the paper doll, from its faces' skin: its middle column, the rows of its brow and chin, its
 * half breadth. Each face: { data, width, height, offset: {x, y}, skin: Set } (its race's skin indices).
 */
export function faceFrame(faces) {
  const cx = [], top = [], chin = [], half = [];
  for (const f of faces) {
    const xs = [], ys = [];
    for (let y = 0; y < f.height; y++) for (let x = 0; x < f.width; x++) {
      const v = f.data[y * f.width + x];
      if (v && f.skin.has(v)) { xs.push(x + f.offset.x); ys.push(y + f.offset.y); }
    }
    if (xs.length < 40) continue;
    xs.sort((a, b) => a - b); ys.sort((a, b) => a - b);
    const q = (a, s) => a[Math.min(a.length - 1, Math.floor(s * a.length))];
    cx.push((q(xs, 0.03) + q(xs, 0.97)) / 2); half.push((q(xs, 0.97) - q(xs, 0.03)) / 2);
    top.push(q(ys, 0.05)); chin.push(q(ys, 0.97));
  }
  return { cx: median(cx), top: median(top), chin: median(chin), half: median(half) };
}

/** A palette index's colour family for hair: one of the colours, or null (no hair colour). */
export function familyOf(i, rgb) {
  if (inRuns(i, RUNS_OF.teal)) return 'teal';
  if (inRuns(i, RUNS_OF.green)) return 'green';
  if (inRuns(i, [[144, 159], [231, 239]])) return 'blond';
  if (inRuns(i, [[240, 254]])) return 'red';
  if (inRuns(i, [[176, 191]])) return 'redbrown';
  if (inRuns(i, [[32, 47], [64, 79], [208, 215]])) return 'brown';
  if (inRuns(i, [[96, 111], [216, 223]])) return 'black';
  if (inRuns(i, [[80, 95], [112, 127]])) return lum(rgb) < 64 ? 'black' : 'grey';
  return null;
}

/**
 * A face's hair measured: its colour, its style on `body`, and what decided them. `face` as faceFrame takes it,
 * `frame` its gender's, `rgbOf` the palette. Beside the face is outside its breadth; a side's drop is how far below
 * the chin its outline there reaches, and hair reaching the picture's own last row goes on past it (the paper doll
 * crops a head at its neck).
 */
export function measureFace(face, frame, body, rgbOf) {
  const { cx, top, chin, half } = frame;
  const midY = (top + chin) / 2 + 1, ry = (chin - top) / 2 + 1, rx = half;
  const last = face.offset.y + face.height - 1;
  const counts = {}, greys = [];
  const drop = { L: -99, R: -99 }, tie = { L: 0, R: 0 }, cut = { L: false, R: false };
  let outlineTop = Infinity;
  for (let y = 0; y < face.height && outlineTop === Infinity; y++) {
    for (let x = 0; x < face.width; x++) if (face.data[y * face.width + x]) { outlineTop = y; break; }
  }
  // a skin drawn in hair's own colours (the Dark Elf's greys) is told from hair by place alone: outside the oval
  const greySkin = [...face.skin].filter((i) => inRuns(i, [[80, 95], [112, 127]])).length * 2 > face.skin.size;
  for (let y = 0; y < face.height; y++) for (let x = 0; x < face.width; x++) {
    const v = face.data[y * face.width + x];
    if (!v) continue;
    const px = x + face.offset.x, py = y + face.offset.y, dx = px - cx, side = dx < 0 ? 'L' : 'R';
    if (Math.abs(dx) > half) {   // beside the face: its outline, and a band tying what hangs there
      drop[side] = Math.max(drop[side], py - chin);
      if (py === last) cut[side] = true;
      if (inRuns(v, TIE) && py >= chin - 2) tie[side]++;
    }
    const inside = (dx / rx) ** 2 + ((py - midY) / ry) ** 2 <= 1;
    if (inside || (face.skin.has(v) && !greySkin) || inRuns(v, TIE)) continue;
    const fam = familyOf(v, rgbOf(v));
    if (!fam) continue;
    counts[fam] = (counts[fam] ?? 0) + 1;
    if (fam === 'grey') greys.push(lum(rgbOf(v)));
  }
  const colour = colourOf(counts, greys);
  const deep = Math.max(drop.L, drop.R), shallow = Math.min(drop.L, drop.R);
  const tail = deep >= RULES.hang && shallow <= RULES.clear;   // one side hangs below the chin, the other keeps above
  const rise = top - (face.offset.y + outlineTop);   // how far the head rises over the brow: its hair's volume
  const bald = rise <= RULES.bald;
  const tied = colour !== 'blond' && tie.L >= RULES.tie && tie.R >= RULES.tie && shallow >= RULES.hang;
  let style;
  if (bald) style = null;
  else if (body === 'male') style = tail ? 'tied' : deep >= RULES.reach ? 'shoulder' : 'crop';
  else style = tail ? 'braid' : tied ? 'tails' : deep >= RULES.long || ((cut.L || cut.R) && deep >= 0) ? 'long' : 'short';
  return { style, colour, measures: { drop, cut, tie, rise, counts } };
}

/** The colour of hair drawn in these families' texels: the most of them; a red-brown run told red, auburn or brown
 *  by how much of it is the bright reds; a grey told white by its light (its texels' upper quartile). */
export function colourOf(counts, greys) {
  const reds = (counts.red ?? 0) + (counts.redbrown ?? 0) + (counts.brown ?? 0);
  const groups = { black: counts.black ?? 0, grey: counts.grey ?? 0, blond: counts.blond ?? 0, teal: counts.teal ?? 0,
    green: counts.green ?? 0, reds };
  const best = Object.entries(groups).sort((a, b) => b[1] - a[1])[0][0];
  if (best === 'grey') return [...greys].sort((a, b) => a - b)[Math.floor(0.75 * (greys.length - 1))] >= RULES.white ? 'white' : 'grey';
  if (best !== 'reds') return best;
  const share = (counts.red ?? 0) / Math.max(1, reds);
  return share >= 0.55 ? 'red' : share >= 0.25 ? 'auburn' : 'brown';
}

/** Every face of each race and gender measured: { male: { breton: [{ style, colour, measures }] } }. */
export function measureAll(arena2) {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(arena2, 'ART_PAL.COL'))), 'ART_PAL.COL');
  const rgbOf = (i) => [pal.getRed(i), pal.getGreen(i), pal.getBlue(i)];
  const out = {};
  for (const [g, body] of [['0', 'male'], ['1', 'female']]) {
    const faces = {};
    RACES.forEach((race, r) => {
      const img = new ImgFile();
      const bodyName = `BODY${g}${r}I0.IMG`;
      if (!img.load(new Uint8Array(readFileSync(join(arena2, bodyName))), bodyName, pal)) throw new Error(`${bodyName} would not load`);
      const skin = skinIndices(img.getDFBitmap(0, 0).data, rgbOf);
      const cif = new CifRciFile();
      const name = `FACE${g}${r}I0.CIF`;
      if (!cif.load(new Uint8Array(readFileSync(join(arena2, name))), name, pal)) throw new Error(`${name} would not load`);
      faces[race] = Array.from({ length: FACES }, (_, k) => {
        const bm = cif.getDFBitmap(k, 0);
        return { data: bm.data, width: bm.width, height: bm.height, offset: cif.getOffset(k), skin };
      });
    });
    const frame = faceFrame(Object.values(faces).flat());
    out[body] = Object.fromEntries(Object.entries(faces).map(([race, list]) =>
      [race, list.map((f) => measureFace(f, frame, body, rgbOf))]));
  }
  return out;
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('ARENA2_PATH is not set (sh tools/fetch-data.sh)');
  const all = measureAll(arena2);
  const table = Object.fromEntries(Object.entries(all).map(([body, races]) => [body, Object.fromEntries(
    Object.entries(races).map(([race, list]) => [race, list.map((m) => (m.style ? `${m.style} ${m.colour}` : ''))]))]));
  writeFileSync(OUT, JSON.stringify(table) + '\n');
  console.log(`forgeHairFaces.json: ${RACES.length} races, ${FACES} faces, both bodies`);
}
