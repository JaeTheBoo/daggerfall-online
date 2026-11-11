// The weapon review: one weapon in every metal as the game draws it, on one sheet. First person: the forge's frames
// snapped to the player's palette and dyed by the metal (forgeFrames.js, fpsWeapon.js frameToColor32), each record's
// middle frame cut to what it draws. Third person: the bare man and woman holding the metal's
// layer, composed as a look is (forgeLayers.js composeFrame), in each view of its idle, walk and attack. A metal with no
// third-person layer of its own says so. The sheet is drawn in Chromium for its labels; it stays out of the repo.
//
// Usage: ARENA2_PATH=... node tools/weaponReview.mjs <weapon> [--metals Iron,Steel] [--out <dir>] [--strips <dir>] [--frames <dir>]
//   <weapon>: staff, dagger, sword, mace, flail, warhammer, battleaxe
import { readFileSync, existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { readPng, writePng } from './pngIO.mjs';
import { DFPalette } from '../src/formats/dfPalette.js';
import { snapForgeFrame } from '../src/combat/forgeFrames.js';
import { composeLayers, BARE_HAND_DYE } from '../src/combat/handLayers.js';
import { applyDyeToIndex, DYE_TARGETS } from '../src/characters/dyes.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../src/characters/weapons.js';
import { MATERIAL_NAMES } from '../src/systems/item/itemInfo.js';
import { composeFrame, layerCellOf } from '../src/systems/studioArt/forgeLayers.js';
import { setDfLookPalette } from '../src/world/dfLook.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const STUDIO = join(ROOT, 'public', 'art', 'studio');
// FORGE_LOOKS and --strips read a trial render's index and strips (layers.py --out <dir> under FORGE_LOOKS) first
const LOOKS = JSON.parse(readFileSync(process.env.FORGE_LOOKS || join(ROOT, 'src', 'systems', 'studioArt', 'forgeLooks.json'), 'utf8'));
const SPECS = join(ROOT, 'tools', 'sprite-forge', 'specs');

/** Each weapon's first-person file, whether it is drawn in two layers (the hand and the weapon), and its third-person
 *  layer of a metal (one the forge has not drawn yet is named as it will be) with the animations it is seen in. */
const WEAPONS = {
  staff: { file: 'WEAPON01', third: (m) => `staff_${m}`, anims: ['idle_staff', 'walk_staff', 'attack_staff'] },
  dagger: { file: 'WEAPON02', layered: true, third: (m) => `dagger_${m}`, anims: ['idle', 'walk', 'attack_sword'] },
  sword: { file: 'WEAPON04', layered: true, third: (m) => `sword_${m}`, anims: ['idle', 'walk', 'attack_sword'] },
  mace: { file: 'WEAPON05', third: (m) => `mace_${m}`, anims: ['idle', 'walk', 'attack_sword'] },
  flail: { file: 'WEAPON06', third: (m) => `flail_${m}`, anims: ['idle', 'walk', 'attack_axe'] },
  warhammer: { file: 'WEAPON07', third: (m) => `warhammer_${m}`, anims: ['idle', 'walk', 'attack_axe'] },
  battleaxe: { file: 'WEAPON08', third: (m) => `axe_${m}`, anims: ['idle', 'walk', 'attack_axe'] },
};

const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 ? args[at + 1] : fallback;
};
const weapon = args[0];
const W = WEAPONS[weapon];
if (!W) {
  console.error(`usage: node tools/weaponReview.mjs <${Object.keys(WEAPONS).join('|')}> [--metals Iron,Steel] [--out dir]`);
  process.exit(1);
}
const metals = opt('metals', MATERIAL_NAMES.join(',')).split(',').filter(Boolean);
const out = opt('out', join(tmpdir(), 'weapon-review'));
const trial = opt('strips', null);
const trialFrames = opt('frames', null);   // a trial render's first-person frames (fpmetals.py --out <dir>), read first
/** A studio picture, the trial's own first. */
const studioPicture = (path) => (trial && path.startsWith('forge/layers/') && readMaybe(join(trial, path.slice('forge/layers/'.length))))
  || readMaybe(join(STUDIO, path));
const arena2 = process.env.ARENA2_PATH;
if (!arena2 || !existsSync(join(arena2, 'ART_PAL.COL'))) {
  console.error('ARENA2_PATH must name the arena2 folder (sh tools/fetch-data.sh)');
  process.exit(1);
}
mkdirSync(out, { recursive: true });

const palette = new DFPalette();
palette.load(new Uint8Array(readFileSync(join(arena2, 'ART_PAL.COL'))), 'ART_PAL.COL');
setDfLookPalette(palette);

const readMaybe = (path) => (existsSync(path) ? readPng(readFileSync(path)) : null);

/** A snapped frame (palette indices) dyed and laid on as RGBA, as fpsWeapon.js frameToColor32 bakes it. */
function bake(bmp, dye) {
  const rgba = new Uint8Array(bmp.width * bmp.height * 4);
  for (let i = 0; i < bmp.data.length; i++) {
    let idx = bmp.data[i];
    if (!idx) continue;
    if (dye != null) idx = applyDyeToIndex(idx, dye, DYE_TARGETS.WeaponsAndArmor);
    rgba.set([palette.getRed(idx), palette.getGreen(idx), palette.getBlue(idx), 255], i * 4);
  }
  return { width: bmp.width, height: bmp.height, data: rgba };
}

/** The colours of composeLayers' color32 frame as RGBA bytes. */
const fromColor32 = ({ width, height, colors }) => ({ width, height, data: new Uint8Array(colors.buffer.slice(0)) });
const toColor32 = (rgba) => ({ width: rgba.width, height: rgba.height, colors: new Uint32Array(rgba.data.buffer.slice(0)) });

/** One first-person frame of a metal, dyed: its own frame, else the shared one (steel's, undyed). */
function firstPerson(record, frame, metal) {
  const material = WEAPON_MATERIALS[metal];
  const dye = material === WEAPON_MATERIALS.Steel ? null : weaponDyeColor(material);
  const base = join(STUDIO, 'forge', W.file);
  const name = `${W.file}.CIF_${record}-${frame}`;
  if (W.layered) {
    const layer = (kind, set) => {
      const stem = join(base, 'layers', `${name}_${kind}${set ? `_${set}` : ''}`);
      const colour = readMaybe(`${stem}.png`), depth = readMaybe(`${stem}_z.png`);
      return colour && depth ? { colour, depth } : null;
    };
    const hand = layer('hand', null), held = layer('weapon', metal) ?? layer('weapon', null);
    if (!hand || !held) return null;
    const c32 = (pic, d) => toColor32(bake(snapForgeFrame(pic.colour, palette), d));
    return fromColor32(composeLayers({ c32: c32(hand, BARE_HAND_DYE), depth: hand.depth }, { c32: c32(held, dye), depth: held.depth }));
  }
  const pic = (trialFrames && readMaybe(join(trialFrames, `${name}_${metal}.png`))) ?? readMaybe(join(base, `${name}_${metal}.png`))
    ?? readMaybe(join(base, `${name}.png`));
  return pic ? bake(snapForgeFrame(pic, palette), dye) : null;
}

/** The box a picture draws in, [x0, y0, x1, y1) grown by `pad`, or null where it draws nothing. */
function boxOf(pic, pad = 0) {
  let x0 = Infinity, y0 = Infinity, x1 = -1, y1 = -1;
  for (let y = 0; y < pic.height; y++) {
    for (let x = 0; x < pic.width; x++) {
      if (!pic.data[(y * pic.width + x) * 4 + 3]) continue;
      x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + 1); y1 = Math.max(y1, y + 1);
    }
  }
  if (x1 < 0) return null;
  return [Math.max(0, x0 - pad), Math.max(0, y0 - pad), Math.min(pic.width, x1 + pad), Math.min(pic.height, y1 + pad)];
}

/** A picture cut to a box. */
function crop(pic, [x0, y0, x1, y1]) {
  const width = x1 - x0, height = y1 - y0, data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) data.set(pic.data.subarray(((y + y0) * pic.width + x0) * 4, ((y + y0) * pic.width + x1) * 4), y * width * 4);
  return { width, height, data };
}

/** A layer's cell alone, as its strip holds it: a view's row, a keyed frame's column. */
function cellOf(body, layer, anim, view, key) {
  const strip = studioPicture(`forge/layers/${body}/${layer}_${anim}.png`);
  if (!strip) return null;
  const [w, h] = layerCellOf(LOOKS, body, layer, anim).cell;   // a layer drawn past its animation's cell has its own
  return crop(strip, [key * w, view * h, key * w + w, view * h + h]);
}

/** A body holding a metal's layer in one view of one keyed frame: the whole figure cut to what it draws, and the weapon
 *  close (the figure cut to the weapon's own box). Null where the layer is not drawn in that animation. */
async function heldBy(body, layer, metal, anim, view, key) {
  if (!LOOKS.bodies[body].layers[layer]?.includes(anim)) return null;
  const strip = async (path) => studioPicture(path);
  const look = { body, gear: [], weapon: layer, dyes: LOOKS.dye?.includes(layer) ? { [layer]: weaponDyeColor(WEAPON_MATERIALS[metal]) } : {} };
  const { cell, root } = layerCellOf(LOOKS, body, layer, anim);   // the weapon's own cell, where it is drawn past the body's
  const pic = await composeFrame(look, anim, view, key, cell, root, strip, LOOKS);   // the canvas is the cell: one place
  const figure = boxOf(pic, 2), held = boxOf(cellOf(body, layer, anim, view, key) ?? pic, 3);
  return { figure: figure ? crop(pic, figure) : pic, close: held ? crop(pic, held) : pic };
}

/** The keyed frame an animation is shown at: the attack's blow, else its middle. */
const keyOf = (body, anim) => {
  const { frames } = LOOKS.bodies[body].anims[anim];
  return anim.startsWith('attack') ? Math.min(3, frames - 1) : Math.floor(frames / 2);
};

const spec = JSON.parse(readFileSync(join(SPECS, `${W.file}.json`), 'utf8'));
const records = spec.records.map((r, i) => ({ ...r, record: i }));
const midFrame = (r) => (r.frames > 1 ? Math.floor(r.frames / 2) : 0);
const detail = metals.length === 1;

const url = (pic) => `data:image/png;base64,${writePng(pic).toString('base64')}`;
const px = (pic, scale) => `<img src="${url(pic)}" width="${pic.width * scale}" height="${pic.height * scale}">`;
const fig = (pic, scale, caption) => `<figure>${px(pic, scale)}<figcaption>${caption}</figcaption></figure>`;
const none = (layer) => `<p class="none">third person: no <code>${layer}</code> layer yet</p>`;

let body = '';
for (const metal of metals) {
  const layer = W.third(metal.toLowerCase());
  const drawn = (b) => !!LOOKS.bodies[b].layers[layer];
  if (detail) {
    // every record's middle frame on the screen, then each body in every view of each animation, and the weapon close
    body += `<h2>${metal}: first person, every frame</h2>${records.map((r) => `<div class="row">${
      Array.from({ length: r.frames }, (_, f) => {
        const pic = firstPerson(r.record, f, metal);
        return pic ? fig(crop(pic, boxOf(pic, 1) ?? [0, 0, pic.width, pic.height]), 2, `${r.record} ${r.state ?? ''} f${f}`) : '';
      }).join('')}</div>`).join('')}`;
    for (const b of ['male', 'female']) {
      if (!drawn(b)) { body += none(layer); break; }
      body += `<h2>${metal}: ${b}, ${layer} (${LOOKS.bodies[b].layers[layer].join(', ')})</h2>`;
      for (const anim of W.anims) {
        const shots = [];
        for (let view = 0; view < 5; view++) shots.push(await heldBy(b, layer, metal, anim, view, keyOf(b, anim)));
        if (!shots[0]) { body += `<p class="none">${anim}: not drawn</p>`; continue; }
        body += `<div class="row">${shots.map((s, v) => fig(s.figure, 3, `${anim} v${v}`)).join('')}${shots.map((s, v) => fig(s.close, 5, `close v${v}`)).join('')}</div>`;
      }
    }
    continue;
  }
  // the overview: a row a metal - the idle and two blows in first person, the man's weapon close in three shots
  const fp = [0, 1, 3].filter((r) => r < records.length).map((r) => {
    const rec = records[r], pic = firstPerson(r, midFrame(rec), metal);
    return pic ? fig(crop(pic, boxOf(pic, 1) ?? [0, 0, pic.width, pic.height]), 2, `${rec.state ?? r}`) : '<p class="none">no frame</p>';
  }).join('');
  let tp = none(layer);
  if (drawn('male')) {
    const shots = [];
    for (const [anim, view] of [[W.anims[0], 0], [W.anims[0], 2], [W.anims[2], 0], [W.anims[2], 2]]) {
      const s = await heldBy('male', layer, metal, anim, view, keyOf('male', anim));
      if (s) shots.push(fig(s.figure, 2, `${anim} v${view}`), fig(s.close, 4, 'close'));
    }
    tp = shots.join('');
  }
  body += `<section><h2>${metal}</h2><div class="row">${fp}<span class="gap"></span>${tp}</div></section>`;
}

const html = `<!doctype html><meta charset="utf-8"><style>
body { margin: 0; padding: 16px; background: #1b1d22; color: #e8e6e1; font: 14px/1.3 system-ui, sans-serif; }
h1 { font-size: 20px; margin: 0 0 8px; } h2 { font-size: 15px; margin: 14px 0 4px; }
section { border-top: 1px solid #333842; }
.row { display: flex; gap: 8px; flex-wrap: wrap; align-items: flex-end; }
.gap { width: 24px; }
figure { margin: 0; } figcaption { font-size: 11px; color: #a9a59c; }
img { image-rendering: pixelated; background: #3a4048; display: block; }
.none { color: #d08a5a; font-style: italic; margin: 4px 0; }
</style><h1>${weapon} (${W.file}.CIF)${detail ? `: ${metals[0]}` : ''}</h1>${body}`;

const browser = await chromium.launch(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {});
const page = await browser.newPage({ viewport: { width: 1600, height: 900 }, deviceScaleFactor: 1 });
await page.setContent(html);
const name = `${weapon}${detail ? `-${metals[0]}` : ''}`;
const file = join(out, `${name}.png`);
await page.screenshot({ path: file, fullPage: true });
await browser.close();
writeFileSync(join(out, `${name}.html`), html);
console.log(file);
