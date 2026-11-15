// Anything bought with Aurum cannot be replaced. The shop's wares are drawn in code; the one meeting place is a mount
// look, which dyes the horse's own pictures - so a horse that wears one is always the game's own, never the player's.
// The forge's ride stands in for the game's own riding picture alone: the player's frame and an attached mod's outrank
// it, and the Daggerfall Online art switch off keeps it out.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { replacementItems, itemNotes } from '../../src/systems/replacements/replacementCatalog.js';
import { setPlayerPictures } from '../../src/systems/replacements/playerPictures.js';
import { loadRidingArt } from '../../src/systems/riding.js';
import { TRANSPORT_MODES } from '../../src/systems/transport.js';
import { wearsMountLook, withMountLook, horseLookCode } from '../../src/systems/horse/horseCoats.js';
import { MOUNT_LOOKS } from '../../src/net/effectLaw.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { RIDE_CANVAS } from '../../src/systems/horse/rideForge.js';
import { createRideHands } from '../../src/systems/horse/rideHands.js';
import { setDfmodSources, clearDfmodSources } from '../../src/systems/dfmodTextures.js';
import { setValue } from '../../src/systems/settings/settings.js';
import { setPref, _resetForTests as resetPrefs } from '../../src/systems/uiPrefs.js';
import { writePng } from '../../tools/pngIO.mjs';
import { browserDecode } from '../fixtures/forgeRenders.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = !ARENA2 || !existsSync(ARENA2) ? 'no ARENA2 (ARENA2_PATH)' : false;
const gameBytes = (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
if (!NO_DATA) {
  // the game's files as the browser fetches them, from the player's ARENA2
  globalThis.fetch = async (url) => {
    const path = join(ARENA2, String(url).split('/').pop());
    if (!existsSync(path)) return { ok: false, status: 404 };
    const bytes = readFileSync(path);
    return { ok: true, arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) };
  };
}
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

test('replacements aurum: a mount look is bought with Aurum, and its horse is the game\'s own in first person', { skip: NO_DATA }, async () => {
  const plain = horseLookCode({ coat: 2, pattern: 1, legs: 0, seed: 7 });
  const paid = withMountLook(plain, MOUNT_LOOKS[0]);
  assert.equal(wearsMountLook(plain), false);
  assert.equal(wearsMountLook(paid), true);
  assert.equal(wearsMountLook('spectral'), false, 'a code or nothing');
  const palette = new DFPalette();
  palette.load(gameBytes('ART_PAL.COL'), 'ART_PAL.COL');
  const renderer = { uploadTexture: (kind, key) => key };
  let asked = 0;
  const frame = { name: 'MRED00I0.CFA_0-1', stamp: 3, load: async () => { asked++; return new Uint8Array([3]); } };
  const keysOf = async (look) => (await loadRidingArt(async (name) => gameBytes(name), palette, renderer, TRANSPORT_MODES.Horse, look)).records;
  try {
    setPlayerPictures([frame]);
    await keysOf(plain);
    assert.equal(asked, 1, 'a plain horse: the player\'s frame is asked for');
    asked = 0;
    const keys = await keysOf(paid);
    assert.equal(asked, 0, 'a mount look: never');
    assert.ok(keys.every((key) => !key.includes('#over')), 'the game\'s frames, dyed with the look');
  } finally {
    setPlayerPictures([]);
  }
});

test('replacements aurum: on horseback a mount look is dyed over the game\'s rider sprite, a plain horse over the player\'s', async () => {
  const { createEotbBody } = await import('../../src/player/eyeOfTheBeholder/eotbBody.js');
  const asked = [];
  const body = createEotbBody({
    count: () => 3035,
    urlFor: (key) => `/art/${key}.png`,
    decode: async (url, options) => {
      asked.push(options?.own ?? true);
      return { width: 4, height: 6, colors: new Uint32Array(24) };
    },
  });
  body.attach({ uploadTexture() {}, createBillboardBatch(archive, rec, size) { return { archive, rec, size, origin: [0, 0, 0] }; }, destroyBillboardBatch() {}, drawBillboards() {} }, () => ({}));
  await new Promise((resolve) => setTimeout(resolve, 5));
  const ride = async (horseLook) => {
    for (let frame = 0; frame < 80; frame++) {
      body.tick(1 / 60, { horseLook });
      await tick();
    }
  };
  // a horse's sprites are decoded once and dyed for each look: a plain look reads the decode the body made at first
  const plain = horseLookCode({ coat: 3, pattern: 0, legs: 1, seed: 11 });
  await ride(plain);
  assert.ok(asked.length > 0 && asked.every((ownAllowed) => ownAllowed === true), 'a plain horse: the player\'s picture where they have one');
  asked.length = 0;
  await ride(withMountLook(plain, MOUNT_LOOKS[1]));
  assert.ok(asked.length > 0, 'a mount look decodes its horse again');
  assert.deepEqual([...new Set(asked)], [false], 'from the game\'s own picture, always');
});

test('replacements aurum: the riding items say a mount look draws the game\'s horse', async () => {
  const player = await replacementItems('player');
  const riding = player.find((item) => item.id === 'riding');
  assert.ok((await itemNotes(riding)).includes('mountLook'));
  const horseback = player.find((item) => item.id.startsWith('horse-'));
  if (horseback) assert.ok((await itemNotes(horseback)).includes('mountLook'));
});

/** A fake attached mod in unityBundleClient's shape, its pictures [[name, width, height]] each one colour. */
async function attachMod(textures) {
  setValue('Enhancements', 'AssetInjection', 'True');
  const manifest = JSON.stringify({ ModTitle: 'Test', ModVersion: '1.0', ModAuthor: 'K', GUID: 'test' });
  const bundle = {
    textAssets: [{ name: 'Test.dfmod', bytes: new TextEncoder().encode(manifest), get text() { return manifest; } }],
    textures: textures.map(([name, width, height]) => ({ name, width, height, format: 4 })),
    rgba: async (name) => {
      const found = textures.find((texture) => texture[0] === name);
      return found ? { width: found[1], height: found[2], data: new Uint8Array(found[1] * found[2] * 4).fill(180) } : null;
    },
    close() {},
  };
  const open = async (bytes) => (new TextDecoder().decode(bytes) === 'dfmod/test.dfmod' ? bundle : null);
  const load = async (key) => (key === 'dfmod/test.dfmod' ? new TextEncoder().encode(key) : null);
  await setDfmodSources(['dfmod/test.dfmod'], load, { open, saveIndex: async () => {}, background: false });
}

test('replacements aurum: the forge\'s ride stands in for the game\'s frames alone - the player\'s frame and a mod\'s outrank it, a mount look reads the mod\'s alone, the art switch off keeps it out, and no rein is drawn over a picture not the forge\'s (mutants: the forge first, the switch unread, the mount look\'s exception dropped)', { skip: NO_DATA }, async () => {
  const palette = new DFPalette();
  palette.load(gameBytes('ART_PAL.COL'), 'ART_PAL.COL');
  const renderer = { uploadTexture: (kind, key) => key };
  const served = [];
  // the forge's frames served, each a blank of its canvas; the 3D horse's coat not, so a look is dyed on the picture
  const forge = {
    fetchArt: async (file) => (served.push(file), file),
    decode: async () => ({ width: RIDE_CANVAS.width, height: RIDE_CANVAS.height, data: new Uint8Array(RIDE_CANVAS.width * RIDE_CANVAS.height * 4) }),
    coat: async () => { throw new Error('no coat in this test'); },
  };
  const ride = (look, mode = TRANSPORT_MODES.Horse) => loadRidingArt(async (name) => gameBytes(name), palette, renderer, mode, look, forge);
  const plain = horseLookCode({ coat: 2, pattern: 1, legs: 0, seed: 7 });
  const paid = withMountLook(plain, MOUNT_LOOKS[0]);
  const loads = [];
  const hands = createRideHands({ renderer: { ...renderer, drawScreenQuad() {} }, palette, load: async (...a) => { loads.push(a); return null; } });
  const reins = (art) => hands.draw({ x: 0, y: 0, w: 100, h: 100 }, art, { strip: 'walk', k: 0, turn: '', key: 'walk-0' });
  const classic = (art, over) => {
    assert.equal(art.forged, undefined, 'Daggerfall\'s picture');
    assert.equal(art.fileName, 'MRED00I0.CFA');
    assert.deepEqual(art.records.map((key) => key.includes('#over')), [0, 1, 2, 3].map((f) => f === over));
    reins(art);
    assert.equal(loads.length, 0, 'no hand loaded or drawn over it');
  };
  const quiet = console.warn;
  console.warn = () => {};
  const restoreDecode = browserDecode();
  try {
    assert.equal((await ride(plain)).forged, true, 'none of the player\'s or a mod\'s: the forge\'s');
    assert.equal((await ride(0, TRANSPORT_MODES.Cart)).forged, true, 'and the cart\'s');
    const picture = writePng({ width: 4, height: 3, data: new Uint8Array(4 * 3 * 4).fill(200) });
    setPlayerPictures([{ name: 'MRED00I0.CFA_0-1', stamp: 3, load: async () => picture }]);
    served.length = 0;
    classic(await ride(plain), 1);
    assert.deepEqual(served, [], 'a frame of the player\'s: the forge\'s ride never asked');
    assert.equal((await ride(0, TRANSPORT_MODES.Cart)).forged, true, 'the cart\'s file is not the ride\'s');
    assert.equal((await ride(paid)).forged, true, 'a mount look never wears the player\'s frame: the forge\'s, in the look');
    setPlayerPictures([]);
    await attachMod([['MRED00I0.CFA_0-2', 8, 8]]);
    classic(await ride(plain), 2);
    classic(await ride(paid), 2);
    clearDfmodSources();
    setPref('forgeArt', false);
    served.length = 0;
    classic(await ride(plain), -1);
    const cart = await ride(0, TRANSPORT_MODES.Cart);
    assert.deepEqual([cart.forged, cart.fileName], [undefined, 'MRED01I0.CFA'], 'the switch off: the cart\'s own too');
    assert.deepEqual(served, [], 'the switch off: nothing of the forge\'s asked');
  } finally {
    console.warn = quiet;
    restoreDecode();
    setPlayerPictures([]);
    clearDfmodSources();
    resetPrefs();
  }
});
