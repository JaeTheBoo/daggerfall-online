// No first-person weapon is cut short (tools/sprite-forge/fpgrow.py): every picture the forge drew of a weapon file -
// each frame, each metal's and set's, each left twin and each layer - holds all the weapon draws there. A picture's edge
// carries drawn texels only where nothing past it is ever seen:
//
//   - its foot on the screen's foot: the game never lifts a frame off it
//   - a strike's side or top on the screen's own edge: nothing moves a strike
//   - a resting frame's side or top at its room's edge past the screen (fpforge.py ROOM): the Weapon Widget's bob and
//     inertia move the idle and the bow's draw, and they never move it that far
//
// And every picture of a grown spec says where Daggerfall's box lies in it, the box its spec's: the game lays the box
// out as the classic frame.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { pngBox, pngOffset } from '../../src/formats/pngOffset.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const FORGE = join(root, 'public/art/studio/forge');
const SPECS = join(root, 'tools/sprite-forge/specs');
const W = 320, H = 200;
const ROOM = (() => {   // fpforge.py's own numbers: one home for them
  const m = /^ROOM = \((\d+), (\d+), (\d+)\)/m.exec(readFileSync(join(root, 'tools/sprite-forge/fpforge.py'), 'utf8'));
  assert.ok(m, 'fpforge.py names its ROOM');
  return m.slice(1).map(Number);
})();
const FILES = readdirSync(FORGE).filter((d) => /^WEAPON\d\d$/.test(d)).sort();

/** Record `r` of `spec`, or for a swing's frames standing as a record past the file's own, the record they swing. */
const recordOf = (spec, r) => spec.records[r] ?? spec.records.find((rec) => rec.sway?.record === r);
/** Whether record `r` is drawn moved at rest (the idle, its swing, the bow's draw): fpforge.py `room_of`. */
const moved = (spec, r) => recordOf(spec, r)?.state === 'Idle' || spec.weapon === 'bow';
/** Record `r`'s Daggerfall box on the screen: its canvas, or a swing's, sharing the idle's bottom-right corner. */
function classicBox(spec, r) {
  const rec = recordOf(spec, r);
  const [x, y] = rec.screen, [w, h] = rec.canvas;
  if (spec.records[r]) return [x, y, w, h];
  const [sw, sh] = rec.sway.canvas;
  return [x + w - sw, y + h - sh, sw, sh];
}

/** Every picture of a weapon file: [path, record, name], its frames and its layers, maps and depths aside. */
function pictures(file) {
  const out = [];
  for (const sub of ['', 'layers']) {
    const dir = join(FORGE, file, sub);
    if (!existsSync(dir)) continue;
    for (const name of readdirSync(dir).sort()) {
      const m = /^WEAPON\d\d\.CIF_(\d+)-\d+(_[A-Za-z]+)*\.png$/.exec(name);
      if (m && !/_(z|wear)\.png$/.test(name)) out.push([join(dir, name), Number(m[1]), name]);
    }
  }
  return out;
}

test('CLIP: every forged first-person picture holds all its weapon draws: no edge cut but at the screen\'s foot, a strike\'s screen edge or a resting frame\'s room', () => {
  assert.deepEqual(FILES, ['WEAPON01', 'WEAPON02', 'WEAPON04', 'WEAPON05', 'WEAPON06', 'WEAPON07', 'WEAPON08', 'WEAPON09', 'WEAPON10']);
  let read = 0;
  for (const file of FILES) {
    const spec = JSON.parse(readFileSync(join(SPECS, `${file}.json`), 'utf8'));
    assert.ok(spec.placed || spec.grown, `${file}: drawn on canvases of its own or grown past Daggerfall's`);
    const canvases = new Map();
    for (const [path, r, name] of pictures(file)) {
      const bytes = new Uint8Array(readFileSync(path));
      const p = readPng(bytes), at = pngOffset(bytes);
      assert.ok(at, `${name}: its place written in`);
      const box = pngBox(bytes);
      const [left, top, right] = recordOf(spec, r)?.room ?? (moved(spec, r) ? ROOM.map((v) => v || 0) : [0, 0, 0]);   // a record's own room first
      const [atLeft, atTop] = [left ? -left : 0, top ? -top : 0];   // the room's edges past the screen (never -0)
      const edge = { left: at.x, top: at.y, right: at.x + p.width, foot: at.y + p.height };
      assert.equal(edge.foot, H, `${name}: on the screen's foot`);
      assert.ok(edge.left >= atLeft && edge.top >= atTop && edge.right <= W + right, `${name}: within its room`);
      const opaque = (x, y) => p.data[(y * p.width + x) * 4 + 3] > 0;
      const rows = (y) => Array.from({ length: p.width }, (_, x) => opaque(x, y)).some(Boolean);
      const cols = (x) => Array.from({ length: p.height }, (_, y) => opaque(x, y)).some(Boolean);
      if (cols(0)) assert.equal(edge.left, atLeft, `${name}: cut at its left, ${edge.left}`);
      if (cols(p.width - 1)) assert.equal(edge.right, W + right, `${name}: cut at its right, ${edge.right}`);
      if (rows(0)) assert.equal(edge.top, atTop, `${name}: cut at its top, ${edge.top}`);
      if (spec.grown) {
        const [x, y, w, h] = classicBox(spec, r);
        assert.deepEqual(box && [box.x, box.y, box.width, box.height], [x - at.x, y - at.y, w, h], `${name}: Daggerfall's box in it`);
      } else {
        assert.equal(box, null, `${name}: placed, no box`);
      }
      const canvas = `${p.width}x${p.height}@${at.x},${at.y}`;
      if (!canvases.has(r)) canvases.set(r, canvas);
      assert.equal(canvas, canvases.get(r), `${name}: one canvas a record`);
      read++;
    }
  }
  assert.ok(read > 4000, `${read} pictures`);
});

test('CLIP: a resting frame runs on into its room where the weapon does, and a strike grown past its box keeps its foot', () => {
  let roomy = 0, grown = 0;
  for (const file of FILES) {
    const spec = JSON.parse(readFileSync(join(SPECS, `${file}.json`), 'utf8'));
    spec.records.forEach((rec, r) => {
      const [x, y, w, h] = rec.drawn ?? [];
      assert.ok(rec.drawn, `${file} record ${r}: its drawn rect in the spec (fpgrow.py)`);
      const [bx, by, bw, bh] = classicBox(spec, r);
      assert.ok(x <= bx && y <= by && x + w >= bx + bw && y + h === H && by + bh === H, `${file} record ${r}: round its box`);
      if (moved(spec, r) && (x < 0 || y < 0 || x + w > W)) roomy++;
      if (x < bx || y < by || x + w > bx + bw) grown++;
    });
  }
  assert.ok(roomy >= 4, `${roomy} resting frames run past the screen`);
  assert.ok(grown >= 30, `${grown} records grown past Daggerfall's box`);
});
