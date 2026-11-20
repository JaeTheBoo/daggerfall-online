// The render helper's ports (crates/dfo-render and dfo-mw's horse model): runs the real JS and writes
// fixtures/portb-render/<part>.json, which the crates' tests read back. Pictures and streams go as FNV-1a hashes.
import { mkdirSync, writeFileSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as horse from '../../src/world/horseModel.js';
import * as sprite from '../../src/render/characterSprite.js';
import * as graht from '../../src/render/grahtOakArt.js';
import { vfxFade, VFX_VERTEX_FLOATS } from '../../src/render/vfxGpu.js';
import { perspective, lookAt } from '../../src/world/mat4.js';
import * as wet from '../../src/render/wetGlsl.js';
import { ECOTONE, ECOTONE_REACH } from '../../src/world/ecotone.js';
import { ECO_UNITS } from '../../src/render/ecotoneGlsl.js';
import { setPref } from '../../src/systems/uiPrefs.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'portb-render');
mkdirSync(out, { recursive: true });
const write = (part, v) => writeFileSync(join(out, `${part}.json`), JSON.stringify(v));

/** FNV-1a 32 over a typed array's bytes (little-endian, as Rust's to_le_bytes). */
function fnv(arr) {
  const b = new Uint8Array(arr.buffer, arr.byteOffset, arr.byteLength);
  let h = 0x811c9dc5;
  for (let i = 0; i < b.length; i++) h = Math.imul(h ^ b[i], 0x01000193) >>> 0;
  return h;
}

// ---- horse model
{
  const bake = JSON.parse(readFileSync(join(here, '../../src/assets/horse/courser.json'), 'utf8'));
  const speeds = [-1, 0, 0.1, 0.2, 0.22, 0.25, 1, 1.2, 1.3, 1.4, 1.5, 4, 4.3, 4.5, 5, 5.5, 5.8, 6, 10.8, 17, NaN];
  const gaitFor = [];
  for (const s of speeds)
    for (const c of horse.HORSE_GAITS)
      for (const g of [true, false]) gaitFor.push([Number.isFinite(s) ? s : null, c, g, horse.gaitFor(s, c, g)]);
  const rates = [];
  for (const name of horse.HORSE_GAITS) for (const s of speeds) rates.push([name, Number.isFinite(s) ? s : null, horse.gaitRate(bake, name, s)]);
  // a ride: speeds over steps, the state and the palette's hash each step
  const g = horse.horseGait();
  const shape = horse.horsePaletteShape(bake);
  const pal = new Float32Array(shape.width * shape.height * 4);
  const scratch = horse.horsePoseScratch(bake);
  const steps = [];
  const plan = [0, 0, 0.5, 0.5, 0.5, 2, 2, 2, 2, 8, 8, 8, 8, 8, 12, 12, 3, 3, 0.3, 0, 0, 0, 5, 5, 6, 6, 6];
  for (let i = 0; i < plan.length; i++) {
    const dt = i === 7 ? 0.5 : 1 / 30 + (i % 3) * 0.01;
    horse.stepHorseGait(g, bake, plan[i], dt, i === 19 ? 7 : 0, i < 24);
    horse.writeHorsePalette(bake, g, pal, scratch);
    steps.push({
      speed: plan[i], dt, gait: g.gait, from: g.from, fade: g.fade, clock: { ...g.clock },
      share: horse.HORSE_GAITS.map((n) => horse.gaitShare(g, n)),
      pal: fnv(pal), sample: Array.from(pal.slice(12, 36)),
    });
  }
  const locals = [];
  for (const name of horse.HORSE_GAITS)
    for (const time of [0, 0.1, 0.37, 1.2, -0.3]) {
      const nb = bake.bones.length;
      const t = new Float32Array(nb * 3), q = new Float32Array(nb * 4);
      horse.gaitLocals(bake, name, time, t, q);
      locals.push([name, time, fnv(t), fnv(q), Array.from(q.slice(4, 12))]);
    }
  const st = horse.horseSkinStream(bake);
  const hide = horse.horseHide(bake);
  const map = horse.horseTexelMap(bake, 96, 64);
  const pic = new Uint8Array(13 * 7 * 4);
  for (let i = 0; i < pic.length; i++) pic[i] = (i * 37 + (i >> 3) * 11) & 255;
  for (let i = 3; i < pic.length; i += 16) pic[i] = 0;
  const mips = horse.rgbaMips(13, 7, pic).map((m) => [m.width, m.height, fnv(m.rgba)]);
  write('horse', {
    gaitFor, rates, steps, locals, shape,
    stream: { floats: st.floats, pairs: st.pairs, ranges: st.ranges, hash: fnv(st.stream), len: st.stream.length, head: Array.from(st.stream.slice(0, 46)) },
    hide,
    texelMap: { hide: fnv(map.hide), planes: fnv(map.planes), up: fnv(map.up), count: map.hide.reduce((a, v) => a + v, 0) },
    mips,
  });
}

// ---- character sprite
{
  const queued = [];
  const mk = (over = {}) => ({
    characterSpriteBatchOpen: true,
    queueCharacterSprite: (j) => queued.push(j),
    ...over,
  });
  const canvas = { clientHeight: 720, clientWidth: 1280 };
  const proj = perspective(Math.PI / 3, 16 / 9, 0.1, 2000);
  proj[0] = -proj[0];
  proj[8] = -proj[8];
  const cases = [];
  const eyes = [[0, 2.2, -3], [0.4, 5, -1], [2, 1.0, 2], [0, 1.0, 0.2], [0.01, 6, 0.01]];
  const boxes = [
    { center: [0, 0.9, 0], halfW: 0.6, halfH: 0.9 },
    { center: [0, 0.9, 0], halfW: 0.6, halfH: 0.9, anchor: [0.1, 0.8, 0.05], fx: { elite: 1 } },
    { center: [0.3, 1.1, 0.2], halfW: 1.4, halfH: 1.1, anchor: [0.3, 1.0, 0.2], up: [0, 0.9, 0.43589], fx: { glint: [1, 1, 1, 1] } },
    { center: [0, 0.9, 0], halfW: 0.6, halfH: 0.9, fx: { elite: -1, dissolve: [0.5] } },
  ];
  const opts = [{}, { retroImageSpan: [200, 720] }, { charSpriteRoom: (n) => Math.min(64, Math.max(8, n)) }];
  const rec = (j, r) => ({
    proj: Array.from(j.proj), view: Array.from(j.view), pw: j.pw, ph: j.ph,
    quad: { at: j.quad.at, halfW: j.quad.halfW, halfH: j.quad.halfH, right: j.quad.right, up: j.quad.up, depth: j.quad.depth },
    ret: r,
  });
  for (const billboard of [false, true]) {
    try { setPref('mwBillboardLook', billboard); } catch { /* the store may refuse in Node */ }
    for (const eye of eyes)
      for (const box of boxes)
        for (const [oi, o] of opts.entries()) {
          const view = lookAt(eye, box.center, [0, 1, 0]);
          for (const which of ['rig', 'body']) {
            queued.length = 0;
            const r = mk(o);
            const ret = which === 'rig'
              ? sprite.drawRigSpriteBox(r, canvas, null, null, box, proj, view, eye, 9)
              : sprite.drawBodyPicture(r, canvas, null, null, box, proj, view, eye);
            cases.push({ which, billboard, eye, box, opt: oi, got: queued.length ? rec(queued[0], ret) : { ret } });
          }
        }
  }
  try { setPref('mwBillboardLook', false); } catch { /* as above */ }
  const pads = [null, {}, { elite: 1 }, { elite: -1 }, { glint: [0, 0, 0, 1] }, { glint: [0, 0, 0, 0] }, { dissolve: [1], elite: 1 }].map((f) => [f, sprite.bodyFxPad(f)]);
  const ups = [[0, 0, 1], [1, -1, 0.5], [0, -1, 0], [0.2, 0.3, -2]].map((d) => [d, sprite.pictureUp(d)]);
  const depths = [[[0, 0, 1], [0, 1, 0], [0.1, 1, 0.2], 4], [[0, -0.3, 0.2], [1, 1, 1], [1, 1.2, 1], 5], [[0, 0, 0], [0, 0, 0], [0, 0, 0], 4]].map(
    ([d, c, a, r]) => [d, c, a, r, sprite.pictureDepth(d, c, a, r)],
  );
  write('sprite', { cases, pads, ups, depths, near: sprite.PICTURE_NEAR });
}

// ---- graht-oak art
{
  const pics = { bark: graht.barkPicture(), leaves: graht.leavesPicture(), cards: graht.cardsPicture() };
  const res = {};
  for (const [k, p] of Object.entries(pics)) res[k] = { w: p.width, h: p.height, hash: fnv(p.data), mips: graht.mipChain(p).map((m) => [m.width, m.height, fnv(m.data)]) };
  const noise = [];
  for (const [x, y] of [[0, 0], [3.5, 7.25], [63.9, 127], [-5, 200], [17, 33]]) noise.push([x, y, graht.vnoise(x, y, 8, 16, 64, 128, 11)]);
  write('graht', { pics: res, noise });
}

// ---- vfx fade
{
  const count = 9;
  const packed = new Float32Array(count * VFX_VERTEX_FLOATS + 5);
  for (let i = 0; i < packed.length; i++) packed[i] = ((i * 7919) % 1000) / 333;
  const cases = [];
  for (const [alpha, src] of [[0.5, 0], [0.3, 6], [1, -1], [0.77, 0]]) {
    const o = vfxFade(packed, count, alpha, src, new Float32Array(packed.length));
    cases.push([alpha, src, fnv(o), Array.from(o.slice(0, 24))]);
  }
  write('vfx', { packed: Array.from(packed), count, cases });
}
// ---- shader dials
{
  const dials = Object.fromEntries(Object.entries(wet).filter(([, v]) => typeof v === 'number' || Array.isArray(v)));
  write('dials', { wet: dials, ecotone: ECOTONE, reach: ECOTONE_REACH, units: ECO_UNITS });
}
console.log('portb-render fixtures written to', out);
