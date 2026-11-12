// The studio's strips packed into sheets the viewer page reads in a few files: each strip's colour beside its depth,
// shelf by shelf, a sheet at most SHEET wide and tall and about BUDGET of strips. `index.json` says where each strip
// lies: { "<body>/<layer>_<anim>": [sheet, x, y, w, h] }, its depth at x + w.
import { existsSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng, writePng } from '../pngIO.mjs';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../../', import.meta.url));
const LAYERS = join(ROOT, 'public/art/studio/forge/layers');
const LOOKS = JSON.parse(readFileSync(join(ROOT, 'src/systems/studioArt/forgeLooks.json'), 'utf8'));
const SHEET = 4096;
const BUDGET = 9e6;   // the strips' own bytes a sheet takes, so a sheet stays well under a published file's 16 MB

/** Packs every strip `bodies` draw in `anims`. Returns the sheets' file names and their bytes. */
export async function packStrips({ out, bodies, anims }) {
  const strips = [];
  for (const body of bodies) {
    for (const [layer, drawn] of Object.entries(LOOKS.bodies[body].layers)) {
      for (const anim of anims) {
        if (!drawn.includes(anim)) continue;
        const c = join(LAYERS, body, `${layer}_${anim}.png`), z = join(LAYERS, body, `${layer}_${anim}_z.png`);
        if (existsSync(c) && existsSync(z)) strips.push({ key: `${body}/${layer}_${anim}`, c, z, bytes: statSync(c).size + statSync(z).size });
      }
    }
  }
  /** @type {Record<string, number[]>} */
  const index = {};
  const files = [];
  let total = 0;
  let sheet = null;
  const flush = () => {
    if (!sheet) return;
    const name = `sheet-${files.length}.png`;
    const h = sheet.shelfY + sheet.shelfH;
    const png = writePng({ width: SHEET, height: h, data: sheet.data.subarray(0, SHEET * h * 4) });
    writeFileSync(join(out, name), png);
    files.push(name);
    total += png.length;
    sheet = null;
  };
  const open = () => ({ data: new Uint8Array(SHEET * SHEET * 4), x: 0, shelfY: 0, shelfH: 0, bytes: 0 });
  strips.sort((a, b) => readHeight(b) - readHeight(a));
  for (const s of strips) {
    const c = readPng(readFileSync(s.c)), z = readPng(readFileSync(s.z));
    const w = c.width * 2, h = c.height;
    if (!sheet) sheet = open();
    if (sheet.x + w > SHEET) { sheet.shelfY += sheet.shelfH; sheet.x = 0; sheet.shelfH = 0; }
    if (sheet.shelfY + h > SHEET || sheet.bytes + s.bytes > BUDGET) { flush(); sheet = open(); }
    for (const [img, dx] of [[c, 0], [z, c.width]]) {
      for (let y = 0; y < h; y++) {
        const from = y * img.width * 4;
        sheet.data.set(img.data.subarray(from, from + img.width * 4), ((sheet.shelfY + y) * SHEET + sheet.x + dx) * 4);
      }
    }
    index[s.key] = [files.length, sheet.x, sheet.shelfY, c.width, h];
    sheet.x += w;
    sheet.shelfH = Math.max(sheet.shelfH, h);
    sheet.bytes += s.bytes;
  }
  flush();
  writeFileSync(join(out, 'index.json'), JSON.stringify({ sheets: files, strips: index }));
  return { files, bytes: total };
}

/** Packs pictures (`files`: { key, path }) into sheets named `<prefix>-<n>.png`: each where `<prefix>.json` says,
 *  { "<key>": [sheet, x, y, w, h] }. The first-person frames go this way. */
export function packPictures({ out, prefix, files }) {
  const sized = files.map((f) => ({ ...f, h: readFileSync(f.path).readUInt32BE(20), bytes: statSync(f.path).size }))
    .sort((a, b) => b.h - a.h);
  /** @type {Record<string, number[]>} */
  const index = {};
  const names = [];
  let total = 0, sheet = null;
  const flush = () => {
    if (!sheet) return;
    const name = `${prefix}-${names.length}.png`, h = sheet.shelfY + sheet.shelfH;
    const png = writePng({ width: SHEET, height: h, data: sheet.data.subarray(0, SHEET * h * 4) });
    writeFileSync(join(out, name), png);
    names.push(name);
    total += png.length;
    sheet = null;
  };
  for (const f of sized) {
    const img = readPng(readFileSync(f.path));
    if (!sheet) sheet = { data: new Uint8Array(SHEET * SHEET * 4), x: 0, shelfY: 0, shelfH: 0, bytes: 0 };
    if (sheet.x + img.width > SHEET) { sheet.shelfY += sheet.shelfH; sheet.x = 0; sheet.shelfH = 0; }
    if (sheet.shelfY + img.height > SHEET || sheet.bytes + f.bytes > BUDGET) {
      flush();
      sheet = { data: new Uint8Array(SHEET * SHEET * 4), x: 0, shelfY: 0, shelfH: 0, bytes: 0 };
    }
    for (let y = 0; y < img.height; y++) {
      sheet.data.set(img.data.subarray(y * img.width * 4, (y + 1) * img.width * 4), ((sheet.shelfY + y) * SHEET + sheet.x) * 4);
    }
    index[f.key] = [names.length, sheet.x, sheet.shelfY, img.width, img.height];
    sheet.x += img.width;
    sheet.shelfH = Math.max(sheet.shelfH, img.height);
    sheet.bytes += f.bytes;
  }
  flush();
  writeFileSync(join(out, `${prefix}.json`), JSON.stringify({ sheets: names, pictures: index }));
  return { files: names, bytes: total };
}

/** A strip's height off its PNG header, without decoding it. */
function readHeight(s) {
  const b = readFileSync(s.c);
  return b.readUInt32BE(20);
}
