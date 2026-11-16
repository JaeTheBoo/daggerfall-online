// How the terrain sets' classes mix where they meet, measured from the player's ARENA2 and written as shares to
// src/world/procTex/recipes/procGroundBlend.js, so the procedural ground mixes its classes as the classic sets do.
// Each texel of a set's plain records names its class; every transition record is then read texel by texel against
// the corner weights (or the island's rings) and tallied. Only shares and shade shifts are written - never a texel.
//   ARENA2_PATH=... node tools/procGroundBlend.mjs           write the shares
//   ARENA2_PATH=... node tools/procGroundBlend.mjs --check   exit 1 if the written shares differ from the files
import { readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { TextureFile } from '../src/formats/textureFile.js';
import { DFPalette } from '../src/formats/dfPalette.js';
import { classWeights, CORNERS, ISLES, TERRAIN_ARCHIVES } from '../src/world/procTex/recipes/procGround.js';
import { MEET_BINS, ISLE_BINS, ISLE_RING } from '../src/world/procTex/recipes/procGroundBlend.js';
import { isMain } from './lib/isMain.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
export const BLEND_FILE = 'src/world/procTex/recipes/procGroundBlend.js';
// the four classes, then two the plain records never show: stones (K) and weed (V) by the water's edge
const CLASS = 'WDGSKV';
const KINDS = CLASS.length;
const SIDE = 64;
/** The class a colour no plain record holds is read as, by its run: greens weed, blues water, the rest stones. */
const UNSEEN = { 2: 4, 3: 4, 4: 4, 5: 4, 7: 4, 11: 4, 13: 4, 10: 5, 12: 5, 6: 0, 8: 0 };

/**
 * Which class each palette index belongs to in this set: the plain record it is most common in; else the record
 * that holds the most of its run (the snow's own greys); else, for a run no plain record holds, by UNSEEN. Answers
 * too each class's mean shade and how often each plain record's texels are named as each class.
 */
function classOfIndex(texture) {
  const perIndex = [0, 1, 2, 3].map(() => new Float64Array(256));
  const perRun = [0, 1, 2, 3].map(() => new Float64Array(16));
  const meanShade = new Array(KINDS).fill(0);
  // each plain record's middle shade and its darkest but one in a hundred
  const midShade = new Array(KINDS).fill(8),
    deepShade = new Array(KINDS).fill(15);
  for (let k = 0; k < 4; k++) {
    const data = texture.getDFBitmap(k, 0).data;
    for (const v of data) {
      perIndex[k][v] += 1 / data.length;
      perRun[k][v >> 4] += 1 / data.length;
      meanShade[k] += (v & 15) / data.length;
    }
    const sorted = Array.from(data, (v) => v & 15).sort((a, b) => a - b);
    midShade[k] = sorted[sorted.length >> 1];
    deepShade[k] = sorted[Math.floor(sorted.length * 0.99)];
  }
  const out = new Int8Array(256).fill(-1);
  for (let v = 1; v < 256; v++) {
    let best = -1,
      top = 0.002;
    for (let k = 0; k < 4; k++) if (perIndex[k][v] > top) [best, top] = [k, perIndex[k][v]];
    if (best < 0)
      for (let k = 0, most = 0.002; k < 4; k++) if (perRun[k][v >> 4] > most) [best, most] = [k, perRun[k][v >> 4]];
    if (best < 0 && UNSEEN[v >> 4] !== undefined) best = UNSEEN[v >> 4];
    out[v] = best;
  }
  // the stones' and weed's mean shade: of every texel of theirs in the set's transition records
  const unseen = [0, 0, 0, 0, 0, 0];
  const seenCount = [0, 0, 0, 0, 0, 0];
  for (let rec = 4; rec < 56; rec++) {
    if (rec >= 46 && rec <= 55 && !CORNERS[rec] && !ISLES[rec]) continue;
    for (const v of texture.getDFBitmap(rec, 0).data) if (out[v] >= 4) [unseen[out[v]], seenCount[out[v]]] = [unseen[out[v]] + (v & 15), seenCount[out[v]] + 1];
  }
  for (let k = 4; k < KINDS; k++) meanShade[k] = seenCount[k] ? unseen[k] / seenCount[k] : 8;
  // how often each plain record's texels are named as each class: sets whose classes share colours confuse them
  const confusion = Array.from({ length: KINDS }, (_, k) => {
    const row = new Array(KINDS).fill(0);
    if (k >= 4) {
      row[k] = 1;
      return row;
    }
    for (let v = 1; v < 256; v++) if (out[v] >= 0) row[out[v]] += perIndex[k][v];
    const sum = row.reduce((a, b) => a + b, 0) || 1;
    return row.map((v) => v / sum);
  });
  return { out, meanShade, midShade, deepShade, confusion };
}

/** Two plain classes alike enough in colour that a texel cannot say which it is (the desert's sands). */
const alike = (confusion, a, b) => a !== b && a < 4 && b < 4 && confusion[a][b] + confusion[b][a] > 0.3;

/** The true mix behind an observed one, given how each class is misnamed: the likeliest mix, found by EM. */
function unmix(seen, confusion) {
  let mix = new Array(KINDS).fill(1 / KINDS);
  for (let round = 0; round < 200; round++) {
    const next = new Array(KINDS).fill(0);
    for (let j = 0; j < KINDS; j++) {
      const named = confusion.reduce((sum, row, k) => sum + row[j] * mix[k], 0);
      if (named > 0) for (let k = 0; k < KINDS; k++) next[k] += (seen[j] * confusion[k][j] * mix[k]) / named;
    }
    mix = next;
  }
  return mix;
}

/** A tally per key and bin: how many texels of each class, and the shades of the key's own class. */
function tally(store, key, bin, cls, shade, own) {
  const row = (store[key] ??= []);
  const cell = (row[bin] ??= { n: 0, of: new Array(KINDS).fill(0), shades: new Array(16).fill(0), owned: 0 });
  cell.n++;
  cell.of[cls]++;
  if (cls === own) {
    cell.shades[shade]++;
    cell.owned++;
  }
  // an invading class's shade, over the whole key: mud in water is darker than the dirt it came from
  const invaders = (row.invaders ??= Array.from({ length: KINDS }, () => ({ shade: 0, n: 0 })));
  if (cls !== own) {
    invaders[cls].shade += shade;
    invaders[cls].n++;
  }
}

/**
 * Each plain record's shades: the count of each palette index, grouped by run. A small run whose light lies mostly
 * within the main runs' is marked an accent (`~`): a few teal glints in water rather than a band of its own. `lum` gives an
 * index's light; it only sorts, and no colour is written.
 */
export function measurePlain(texture, lum) {
  const out = {};
  // the four classes' plain records, then the town's paving (P) and ploughed field (F)
  const records = { W: 0, D: 1, G: 2, S: 3, P: 46, F: 54 };
  for (const [letter, rec] of Object.entries(records)) {
    const counts = new Map();
    for (const v of texture.getDFBitmap(rec, 0).data) if (v) counts.set(v, (counts.get(v) ?? 0) + 1);
    out[letter] = runsText(counts, lum);
  }
  return out;
}

/** Counts by palette index as text, grouped by run, the main runs first; a small run within their light an accent. */
function runsText(counts, lum) {
  {
    const runs = new Map();
    for (const [v, n] of counts) if (n >= 3) (runs.get(v >> 4) ?? runs.set(v >> 4, []).get(v >> 4)).push([v & 15, n]);
    const total = [...counts.values()].reduce((a, b) => a + b, 0);
    const share = (list) => list.reduce((sum, [, n]) => sum + n, 0) / total;
    const big = [...runs].filter(([, list]) => share(list) >= 0.12);
    const light = big.flatMap(([run, list]) => list.map(([shade]) => lum(run * 16 + shade)));
    const [dark, bright] = [Math.min(...light), Math.max(...light)];
    const parts = [];
    for (const [run, list] of [...runs].sort((a, b) => share(b[1]) - share(a[1]))) {
      list.sort((a, b) => a[0] - b[0]);
      const within = list.filter(([shade]) => lum(run * 16 + shade) > dark && lum(run * 16 + shade) < bright);
      const accent = share(list) < 0.12 && share(within) >= share(list) * 0.6;
      parts.push(`${accent ? '~' : ''}${run}:${list.map(([shade, n]) => `${shade}/${n}`).join(',')}`);
    }
    return parts.join(' ');
  }
}

/**
 * One set's shares: `meet` by the weight lead of the weightier class, `isle` by the ring from the middle; and the
 * shades of the stones (K) and weed (V) by the water, counted over the records where land meets water.
 */
export function measureSet(texture, lum) {
  const { out: classOf, meanShade, midShade, deepShade, confusion } = classOfIndex(texture);
  const meet = {};
  const isle = {};
  const shoreCounts = { K: new Map(), V: new Map() };
  for (const [rec, code] of Object.entries({ ...CORNERS, ...ISLES })) {
    if (!code.includes('W') || new Set(code).size < 2) continue;
    for (const v of texture.getDFBitmap(Number(rec), 0).data) {
      const letter = CLASS[classOf[v]];
      if (letter === 'K' || letter === 'V') shoreCounts[letter].set(v, (shoreCounts[letter].get(v) ?? 0) + 1);
    }
  }
  const shore = {};
  for (const [letter, counts] of Object.entries(shoreCounts)) if (counts.size) shore[letter] = runsText(counts, lum);
  for (const [rec, code] of Object.entries(CORNERS)) {
    const data = texture.getDFBitmap(Number(rec), 0).data;
    for (let y = 0; y < SIDE; y++)
      for (let x = 0; x < SIDE; x++) {
        const w = classWeights(Number(rec), x, y, SIDE);
        const order = [0, 1, 2, 3].sort((a, b) => w[b] - w[a]);
        if (w[order[1]] <= 0) continue;
        const cls = classOf[data[y * SIDE + x]];
        if (cls < 0) continue;
        const bin = Math.min(MEET_BINS - 1, Math.floor((w[order[0]] - w[order[1]]) * MEET_BINS));
        tally(meet, CLASS[order[0]] + CLASS[order[1]], bin, cls, data[y * SIDE + x] & 15, order[0]);
      }
  }
  for (const [rec, code] of Object.entries(ISLES)) {
    const data = texture.getDFBitmap(Number(rec), 0).data;
    const own = CLASS.indexOf(code[1]);
    for (let y = 0; y < SIDE; y++)
      for (let x = 0; x < SIDE; x++) {
        const ring = Math.min(ISLE_BINS - 1, Math.floor(Math.hypot(x + 0.5 - SIDE / 2, y + 0.5 - SIDE / 2) / ISLE_RING));
        const cls = classOf[data[y * SIDE + x]];
        if (cls >= 0) tally(isle, code, ring, cls, data[y * SIDE + x] & 15, own);
      }
  }
  // each key as text: a class letter and its share per bin in percent, then `t` and the own class's shade shift
  const text = (store, bins, ownOf, otherOf, isIsle) => {
    const res = {};
    for (const key of Object.keys(store).sort()) {
      const row = store[key];
      const own = ownOf(key),
        other = otherOf(key);
      const parts = [];
      // a bin too thin to read takes the one before it
      const mixes = [];
      for (let bin = 0; bin < bins; bin++) {
        const cell = row[bin];
        const mix = cell?.n >= 24 ? unmix(cell.of.map((v) => v / cell.n), confusion) : [...(mixes[bin - 1] ?? new Array(KINDS).fill(0))];
        // stones, weed and water belong to the water's edge: elsewhere they are the ground's own odd shades
        if (!key.includes('W')) for (const k of [0, 4, 5]) [mix[own], mix[k]] = [mix[own] + mix[k], 0];
        // a class alike in colour to one of the two is that one; two alike fade evenly over 40% of the lead
        for (let k = 0; k < 4; k++) {
          if (k === own || k === other) continue;
          if (alike(confusion, k, own)) [mix[own], mix[k]] = [mix[own] + mix[k], 0];
          else if (alike(confusion, k, other)) [mix[other], mix[k]] = [mix[other] + mix[k], 0];
        }
        if (!isIsle && alike(confusion, own, other)) {
          const both = mix[own] + mix[other];
          mix[other] = both * 0.5 * Math.max(0, 1 - (bin + 0.5) / bins / 0.4);
          mix[own] = both - mix[other];
        }
        mixes.push(mix);
      }
      for (let k = 0; k < KINDS; k++) {
        const shares = mixes.map((mix) => Math.round(100 * mix[k]));
        const seen = row.invaders?.[k];
        const shift = seen?.n >= 24 ? Math.round((seen.shade / seen.n - meanShade[k]) * 10) : 0;
        if (k !== own && Math.max(...shares) >= 5) parts.push(CLASS[k] + shares.join(',') + '@' + shift);
      }
      // the own class's middle shade, against its plain record's; its texels darker than the plain record ever is
      // are not a darkening but things of their own (rocks at a snowy shore): their share is X, their shift X's @
      const shift = [],
        dark = [];
      let darkShade = 0,
        darkCount = 0;
      for (let bin = 0; bin < bins; bin++) {
        const cell = row[bin];
        if (!(cell?.owned >= 24)) {
          shift.push(0);
          dark.push(0);
          continue;
        }
        let deep = 0;
        for (let shade = deepShade[own] + 2; shade < 16; shade++) {
          deep += cell.shades[shade];
          darkShade += cell.shades[shade] * shade;
        }
        darkCount += deep;
        let seen = 0,
          middle = 0;
        while (middle < 15 && seen + cell.shades[middle] <= (cell.owned - deep) / 2) seen += cell.shades[middle++];
        // only a shift of half a shade or more is read: less is the record's own grain
        const moved = middle - midShade[own];
        shift.push(Math.abs(moved) >= 1 ? moved * 10 : 0);
        dark.push(Math.round(100 * mixes[bin][own] * (deep / cell.owned)));
      }
      if (Math.max(...dark) >= 3) parts.push('X' + dark.join(',') + '@' + Math.round((darkShade / darkCount - meanShade[own]) * 10));
      parts.push('t' + shift.join(','));
      res[key] = parts.join(' ');
    }
    return res;
  };
  return {
    shore,
    meet: text(meet, MEET_BINS, (key) => CLASS.indexOf(key[0]), (key) => CLASS.indexOf(key[1]), false),
    isle: text(isle, ISLE_BINS, (key) => CLASS.indexOf(key[1]), (key) => CLASS.indexOf(key[0]), true),
  };
}

export function blendSource(sets) {
  const block = (obj) =>
    Object.entries(obj)
      .map(([key, val]) => `      ${key}: '${val}',`)
      .join('\n');
  const lines = Object.entries(sets).map(
    ([a, set]) => `  ${a}: {\n    plain: {\n${block(set.plain)}\n    },\n    meet: {\n${block(set.meet)}\n    },\n    isle: {\n${block(set.isle)}\n    },\n  },`,
  );
  return `// @ts-check
// Each terrain set's class shades and mixes, written by tools/procGroundBlend.mjs from the player's files: shares
// only, never a texel. \`plain\`: each class's runs as \`run:shade/count\` (\`~\` an accent); P paving, F field, K and V
// the shore's stones and weed. \`meet\`: a pair, weightier class first, by bins of its lead; \`isle\`: an island by
// rings. A letter's share is percent per bin, \`@\` its shade shift reaching in; X the own class darker than its plain
// record ever is; \`t\` the own class's middle shade by bin. Shifts are tenths of a shade, more is darker.

/** Bins of the weight lead where two classes meet, and the rings of an island, each \`ISLE_RING\` texels wide. */
export const MEET_BINS = 10;
export const ISLE_BINS = 15;
export const ISLE_RING = 3;

/** @type {Record<number, { plain: Record<string, string>, meet: Record<string, string>, isle: Record<string, string> }>} */
export const BLEND = {
${lines.join('\n')}
};

/**
 * A set's shares as numbers: \`{ plain, meet, isle }\`. \`plain\` maps a class letter to \`{ runs, counts }\`: its runs
 * as \`[run, lightest, darkest]\` (an accent's with its share) and each main-run index's count. \`meet\` and \`isle\`
 * map each key to an object of class letter to per-bin fractions and \`t\` to per-bin shade shifts. Null for a set
 * the file does not hold.
 * @returns {{ plain: Record<string, { runs: number[][], counts: Record<number, number> }>,
 *   meet: Record<string, Record<string, number[]>>, isle: Record<string, Record<string, number[]>> } | null}
 */
export function blendOf(archive) {
  const set = BLEND[archive];
  if (!set) return null;
  const parse = (text) => {
    /** @type {Record<string, number[]>} */
    const res = {};
    for (const part of text.split(' ')) {
      const [values, shift] = part.slice(1).split('@');
      res[part[0]] = values.split(',').map((value) => (part[0] === 't' ? Number(value) / 10 : Number(value) / 100));
      if (shift !== undefined) res[part[0] + '@'] = [Number(shift) / 10];
    }
    return res;
  };
  const each = (obj) => Object.fromEntries(Object.entries(obj).map(([key, text]) => [key, parse(text)]));
  const shades = (text) => {
    const runs = [];
    /** @type {Record<number, number>} */
    const counts = {};
    let total = 0;
    const groups = text.split(' ').map((part) => {
      const accent = part.startsWith('~');
      const [run, list] = part.replace('~', '').split(':');
      const pairs = list.split(',').map((pair) => pair.split('/').map(Number));
      for (const [, n] of pairs) total += n;
      return { accent, run: Number(run), pairs };
    });
    for (const { accent, run, pairs } of groups) {
      const shadesOf = pairs.map(([shade]) => shade);
      const sum = pairs.reduce((acc, [, n]) => acc + n, 0);
      runs.push(accent ? [run, shadesOf[0], shadesOf[shadesOf.length - 1], sum / total] : [run, shadesOf[0], shadesOf[shadesOf.length - 1]]);
      if (!accent) for (const [shade, n] of pairs) counts[run * 16 + shade] = n;
    }
    return { runs, counts };
  };
  const plain = Object.fromEntries(Object.entries(set.plain).map(([key, text]) => [key, shades(text)]));
  return { plain, meet: each(set.meet), isle: each(set.isle) };
}
`;
}

if (isMain(import.meta.url)) {
  const a2 = process.env.ARENA2_PATH;
  if (!a2) {
    console.error('set ARENA2_PATH to the game files (sh tools/fetch-data.sh)');
    process.exit(2);
  }
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(a2, 'ART_PAL.COL'))), 'ART_PAL.COL');
  const lum = (i) => 0.2126 * pal.getRed(i) + 0.7152 * pal.getGreen(i) + 0.0722 * pal.getBlue(i);
  const sets = {};
  for (const a of TERRAIN_ARCHIVES) {
    const name = `TEXTURE.${String(a).padStart(3, '0')}`;
    const t = new TextureFile();
    t.load(new Uint8Array(readFileSync(join(a2, name))), name);
    const { shore, ...rest } = measureSet(t, lum);
    sets[a] = { plain: { ...measurePlain(t, lum), ...shore }, ...rest };
  }
  const src = blendSource(sets);
  const file = join(ROOT, BLEND_FILE);
  if (process.argv.includes('--check')) {
    const now = readFileSync(file, 'utf8');
    if (now !== src) {
      console.error(`${BLEND_FILE} differs from the files: node tools/procGroundBlend.mjs`);
      process.exit(1);
    }
    console.log(`${BLEND_FILE} matches`);
  } else {
    writeFileSync(file, src);
    console.log(`wrote ${BLEND_FILE}`);
  }
}
