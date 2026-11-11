// My horse's close-up drawn through the real renderer, as horse3dProbe.mjs draws the 3D horse. Node's tests stand in the
// loads and the renderer; this fetches the shipped files in a page, decodes, dyes, snaps and uploads them, and draws
// each shot of a pet, an apple and oats pressed through horseTouch.js, horse care's act stood in. It checks that each
// kind draws, covers the screen and changes shot by shot; that gauntlets change only the hand and a look the horse;
// that the foods differ on the palm and not once eaten; that turning away ends it; and no GL, page or fetch error.
// It cannot see the plaque's rows in the world, the first-person gate, the room's light or the sounds.
// Usage: node tools/horseTouchProbe.mjs [outDir]   (CHROMIUM=<path> for a browser of its own)
import { createServer } from 'vite';
import { chromium } from 'playwright';
import { mkdirSync, writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';

process.env.PLAYWRIGHT_BROWSERS_PATH ??= '/opt/pw-browsers';
const outDir = process.argv[2] || 'scratch/horseTouch';
mkdirSync(outDir, { recursive: true });
const fails = [];
const ok = (cond, label) => {
  console.log(`${cond ? 'ok  ' : 'FAIL'} ${label}`);
  if (!cond) fails.push(label);
};

function crc32(buf) {
  let c,
    crc = 0xffffffff;
  for (let n = 0; n < buf.length; n++) {
    c = (crc ^ buf[n]) & 0xff;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    crc = (crc >>> 8) ^ c;
  }
  return (crc ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, 'ascii'), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
}
/** RGBA rows bottom first (GL's) as a PNG, top first. */
function png(w, h, rgba) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) {
    const src = (h - 1 - y) * w * 4;
    raw[y * (w * 4 + 1)] = 0;
    Buffer.from(rgba.buffer, rgba.byteOffset + src, w * 4).copy(raw, y * (w * 4 + 1) + 1);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

const W = 640,
  H = 400;
const server = await createServer({ server: { port: 5262, strictPort: true }, logLevel: 'error' });
await server.listen();
const browser = await chromium.launch({
  headless: true,
  ...(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {}),
  args: ['--use-gl=angle', '--enable-unsafe-swiftshader'],
});
const page = await browser.newPage({ viewport: { width: W, height: H } });
const crashes = [];
page.on('pageerror', (e) => crashes.push(String(e.message)));
page.on('console', (m) => {
  if (m.type() === 'warning' || m.type() === 'error') console.log('[page]', m.text());
});
const missing = [];
page.on('response', (res) => {
  if (res.status() >= 400 && !res.url().endsWith('/favicon.ico')) missing.push(`${res.status()} ${res.url()}`);
});

try {
  await page.goto('http://localhost:5262/mw-inspect.html');
  // the pinto horse3dProbe.mjs dyes: a look of its own, with the coat's texels the close-up's maps dye
  const pinto = 1 + 7 * (1 + 5 * (1 + 3 * 321));
  const out = await page.evaluate(
    async ({ W, H, pinto }) => {
      const [{ Renderer }, { DFPalette }, touchMod, viewMod, forge, { ARMOR_MATERIAL }] = await Promise.all([
        import('/src/render/renderer.js'),
        import('/src/formats/dfPalette.js'),
        import('/src/systems/horse/horseTouch.js'),
        import('/src/systems/horse/touchView.js'),
        import('/src/systems/horse/rideForge.js'),
        import('/src/systems/armorMaterials.js'),
      ]);
      const palette = new DFPalette();
      const palBytes = new Uint8Array(await (await fetch('/arena2/ART_PAL.COL')).arrayBuffer());
      palette.load(palBytes, 'ART_PAL.COL');
      const cv = document.createElement('canvas');
      cv.width = W;
      cv.height = H;
      document.body.append(cv);
      const r = new Renderer(cv);
      const gl = r.gl;

      let clock = 0;
      touchMod.setTouchClock(() => clock);
      touchMod.setHorseTouch({ act: () => ({ ok: true, text: '' }), reach: () => ({}), care: () => true });
      const rows = touchMod.horseTouchRows().map((row) => row.id);
      const view = viewMod.createTouchView({ renderer: r, palette });
      const screen = { width: W, height: H };
      const gauntlets = { hand: 'Daedric', foot: null, handMaterial: ARMOR_MATERIAL.Daedric, footMaterial: null };

      const toB64 = (px) => {
        let s = '';
        for (let i = 0; i < px.length; i += 0x8000) s += String.fromCharCode(...px.subarray(i, i + 0x8000));
        return btoa(s);
      };
      /** One frame of the moment at `t` seconds: drawn over a blue no shot has, and read back. */
      const frame = (t, state) => {
        clock = t;
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, W, H);
        gl.clearColor(0, 0, 1, 1);
        gl.clear(gl.COLOR_BUFFER_BIT);
        const drew = view.draw(screen, { on: true, yaw: 0, pos: [0, 0, 0], ...state });
        const px = new Uint8Array(W * H * 4);
        gl.readPixels(0, 0, W, H, gl.RGBA, gl.UNSIGNED_BYTE, px);
        return { drew, px };
      };
      /** Press `row` and draw until the art asked for is in (the last look's and gloves' draw while it loads): the
       *  clock held at the moment's start while the files load. */
      const press = async (row, state) => {
        clock = 0;
        touchMod.touchHorse(row, null);
        for (let i = 0; i < 400; i++) {
          const drew = frame(0, state).drew;
          const { art, hands } = view.art();
          if (drew && art?.look === (state.look ?? 0) && hands?.set === (state.armour?.hand ?? null)) return true;
          await new Promise((res) => setTimeout(res, 50));
        }
        return false;
      };
      const kinds = { pet: 'horse:pet', apple: 'horse:apple', oats: 'horse:oats' };
      const seqs = {},
        loaded = {};
      /** Every shot of `kind`'s sequence, once each, in its middle. */
      const playThrough = (kind, state) => {
        const seq = kind === 'pet' ? forge.TOUCH_SEQUENCES.pet : forge.TOUCH_SEQUENCES.feed;
        const step = viewMod.touchFrameSeconds(kind);
        const shots = {};
        seq.forEach((shot, k) => {
          if (shots[shot]) return;
          const { drew, px } = frame((k + 0.5) * step, state);
          shots[shot] = { drew, px };
        });
        return shots;
      };
      for (const [kind, row] of Object.entries(kinds)) {
        loaded[kind] = await press(row, {});
        seqs[kind] = playThrough(kind, {});
      }
      // the same moments in Daedric gauntlets, and in the pinto's look
      loaded.gauntlets = await press(kinds.pet, { armour: gauntlets });
      const petGauntlets = playThrough('pet', { armour: gauntlets });
      loaded.feedGauntlets = await press(kinds.apple, { armour: gauntlets });
      const appleGauntlets = playThrough('apple', { armour: gauntlets });
      loaded.pinto = await press(kinds.pet, { look: pinto });
      const petPinto = playThrough('pet', { look: pinto });
      // turning away: the moment ends, and nothing draws after it
      await press(kinds.pet, {});
      const turned = frame(0.5, { yaw: 0.6 }).drew;
      const after = frame(0.6, { yaw: 0.6 }).drew;
      const ended = touchMod.touchMoment() === null;

      const pack = (shots) => Object.fromEntries(Object.entries(shots).map(([k, v]) => [k, { drew: v.drew, px: toB64(v.px) }]));
      return {
        rows,
        loaded,
        seqs: Object.fromEntries(Object.entries(seqs).map(([k, v]) => [k, pack(v)])),
        petGauntlets: pack(petGauntlets),
        appleGauntlets: pack(appleGauntlets),
        petPinto: pack(petPinto),
        turned,
        after,
        ended,
        handShots: [...forge.TOUCH_HAND_SHOTS],
        foodShots: [...forge.TOUCH_FOOD_SHOTS],
        err: gl.getError(),
      };
    },
    { W, H, pinto },
  );

  const unpack = (shots) =>
    Object.fromEntries(
      Object.entries(shots).map(([k, v]) => [k, { drew: v.drew, px: Uint8Array.from(Buffer.from(v.px, 'base64')) }]),
    );
  const seqs = Object.fromEntries(Object.entries(out.seqs).map(([k, v]) => [k, unpack(v)]));
  const petGauntlets = unpack(out.petGauntlets);
  const appleGauntlets = unpack(out.appleGauntlets);
  const petPinto = unpack(out.petPinto);
  const write = (name, shots) => {
    for (const [shot, { px }] of Object.entries(shots)) writeFileSync(`${outDir}/${name}_${shot}.png`, png(W, H, px));
  };
  write('pet', seqs.pet);
  write('apple', seqs.apple);
  write('oats', seqs.oats);
  write('pet-daedric', petGauntlets);
  write('apple-daedric', appleGauntlets);
  write('pet-pinto', petPinto);

  /** The share of the screen a shot covers: not the blue it was drawn over. */
  const cover = (px) => {
    let n = 0;
    for (let i = 0; i < px.length; i += 4) if (!(px[i] < 8 && px[i + 1] < 8 && px[i + 2] > 247)) n++;
    return n / (px.length / 4);
  };
  /** The share of the screen's pixels two shots disagree on, over rows [y0, y1) counted from the screen's foot. */
  const diff = (a, b, y0 = 0, y1 = H) => {
    let n = 0;
    for (let y = y0; y < y1; y++)
      for (let x = 0; x < W; x++) {
        const i = (y * W + x) * 4;
        if (Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]) > 30) n++;
      }
    return n / (W * (y1 - y0));
  };
  const allDrew = (shots) => Object.values(shots).every((s) => s.drew);
  const distinct = (shots) => {
    const list = Object.values(shots).map((s) => s.px);
    let same = 0;
    for (let i = 1; i < list.length; i++) if (diff(list[i], list[i - 1]) < 0.002) same++;
    return { same, of: list.length };
  };

  ok(out.err === 0, `no GL error (${out.err})`);
  ok(crashes.length === 0, `no page error${crashes.length ? `: ${crashes.join(' | ')}` : ''}`);
  ok(missing.length === 0, `every file the page asked for came${missing.length ? `: ${missing.join(' | ')}` : ''}`);
  ok(out.rows.join() === 'horse:pet,horse:oats,horse:apple', `the plaque's rows with care on (${out.rows.join(', ')})`);
  for (const [k, v] of Object.entries(out.loaded)) ok(v, `the close-up loads and draws: ${k}`);
  for (const kind of ['pet', 'apple', 'oats']) {
    const shots = seqs[kind];
    const covers = Object.values(shots).map((s) => cover(s.px));
    ok(allDrew(shots), `${kind}: every shot of its sequence draws (${Object.keys(shots).length})`);
    ok(
      Math.min(...covers) > 0.25,
      `${kind}: the close-up covers the screen (at least ${(Math.min(...covers) * 100).toFixed(0)}%)`,
    );
    const d = distinct(shots);
    ok(d.same === 0, `${kind}: each shot is its own picture (${d.of - d.same} of ${d.of} differ from the last)`);
  }
  // the hand's canvas is the screen's foot, 150 of 200 rows high
  const handRows = Math.round((H * 150) / 200);
  const handOn = (shot) => out.handShots.includes(shot);
  for (const [name, plain, worn] of [
    ['pet', seqs.pet, petGauntlets],
    ['apple', seqs.apple, appleGauntlets],
  ]) {
    const withHand = Object.keys(plain).filter(handOn);
    const without = Object.keys(plain).filter((s) => !handOn(s));
    const handDiffs = withHand.map((s) => diff(plain[s].px, worn[s].px, 0, handRows));
    const restDiffs = without.map((s) => diff(plain[s].px, worn[s].px));
    ok(
      handDiffs.every((d) => d > 0.002),
      `${name}: Daedric gauntlets change the hand in every shot it is in (at least ${(Math.min(...handDiffs) * 100).toFixed(2)}% of the foot)`,
    );
    ok(
      restDiffs.every((d) => d === 0),
      `${name}: and nothing in the shots it is not in (${without.join(', ')})`,
    );
  }
  const lookDiffs = Object.keys(seqs.pet).map((s) => diff(seqs.pet[s].px, petPinto[s].px));
  ok(
    lookDiffs.every((d) => d > 0.02),
    `my horse's look changes the horse (at least ${(Math.min(...lookDiffs) * 100).toFixed(1)}% of the screen)`,
  );
  const onPalm = out.foodShots.map((s) => diff(seqs.apple[s].px, seqs.oats[s].px, 0, handRows));
  ok(
    onPalm.every((d) => d > 0.001),
    `the apple and the oats differ on the palm (at least ${(Math.min(...onPalm) * 100).toFixed(2)}% of the foot)`,
  );
  const eaten = Object.keys(seqs.apple).filter((s) => !out.foodShots.includes(s));
  ok(
    eaten.every((s) => diff(seqs.apple[s].px, seqs.oats[s].px) === 0),
    `once eaten, the apple's pictures and the oats' are one (${eaten.join(', ')})`,
  );
  ok(!out.turned && !out.after && out.ended, 'turning away ends the moment, and the close-up stops drawing');
} catch (e) {
  fails.push(String(e?.stack ?? e));
  console.log('FAIL', e?.stack ?? e);
} finally {
  await browser.close();
  await server.close();
}
console.log(fails.length ? `\n${fails.length} FAILED` : '\nall ok');
console.log('pictures:', outDir);
process.exit(fails.length ? 1 : 0);
