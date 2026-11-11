// What the left hand holds, in the forge's own art, end to end in a real browser: the studio's listing served by the dev
// server (scripts/studioArtIndex.mjs), the doors the game asks (combat/heldForge.js torchSprites, shieldSprites), each
// frame snapped to the player's palette and dyed - the torch in iron gauntlets, each shield kind in a metal of its own
// - and drawn where the mods place them on Daggerfall's 320 x 200 screen: the torch at Handheld Torches' guard, the
// shields at Shield Widget's. Writes one picture of them all.
//
//     ARENA2_PATH=... [CHROMIUM=<chrome>] node tools/heldForgeProbe.mjs [out.png]
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createServer } from 'vite';
import { chromium } from 'playwright';

const arena2 = process.env.ARENA2_PATH;
if (!arena2) {
  console.error('ARENA2_PATH is not set: the palette is the player\'s own');
  process.exit(2);
}
const out = process.argv[2] || '/tmp/held-forge-probe.png';
const pal = [...readFileSync(join(arena2, 'ART_PAL.COL')).subarray(8, 8 + 768)];
const server = await createServer({ server: { port: 5198, strictPort: true }, logLevel: 'error' });
await server.listen();
const browser = await chromium.launch(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {});   // a browser of its own, where the pinned one is not installed
const page = await browser.newPage({ viewport: { width: 1280, height: 520 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
await page.goto('http://localhost:5198/play/?probe', { waitUntil: 'domcontentloaded' });
const report = await page.evaluate(async (bytes) => {
  const { installStudioArt } = await import('/src/systems/studioArt/studioArt.js');
  const { torchSprites, shieldSprites } = await import('/src/combat/heldForge.js');
  const { ARMOR_MATERIAL } = await import('/src/systems/armorMaterials.js');
  const { EQUIP_SLOTS } = await import('/src/systems/equip.js');
  const { GAUNTLETS_TEMPLATE } = await import('/src/combat/fistArmour.js');
  const listed = await installStudioArt();
  const rgb = (i) => [bytes[i * 3], bytes[i * 3 + 1], bytes[i * 3 + 2]];
  const palette = { getRed: (i) => rgb(i)[0], getGreen: (i) => rgb(i)[1], getBlue: (i) => rgb(i)[2],
    get: (i) => ({ r: rgb(i)[0], g: rgb(i)[1], b: rgb(i)[2] }) };
  const slots = { [EQUIP_SLOTS.Gloves]: { templateIndex: GAUNTLETS_TEMPLATE, material: ARMOR_MATERIAL.Iron } };
  const missed = [];
  const torch = torchSprites({ palette, slots: () => slots, fallback: async (r, f) => { missed.push(`torch ${r}-${f}`); return null; } });
  const metals = [ARMOR_MATERIAL.Leather, ARMOR_MATERIAL.Iron, ARMOR_MATERIAL.Elven, ARMOR_MATERIAL.Daedric];
  const cv = document.createElement('canvas');
  cv.width = 4 * 320;
  cv.height = 2 * 200;
  const g = cv.getContext('2d');
  g.fillStyle = '#2a2a33';
  g.fillRect(0, 0, cv.width, cv.height);
  const blit = (img, x, y, scale = 1) => {
    if (!img) return;
    const c = document.createElement('canvas');
    c.width = img.width;
    c.height = img.height;
    c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(img.colors.buffer), img.width, img.height), 0, 0);
    g.drawImage(c, x, y, img.width * scale, img.height * scale);
  };
  // the torch at Handheld Torches' guard (its sprite at 0.8, its middle at a quarter of the screen across, 175 down)
  for (let f = 0; f < 4; f++) {
    const img = await torch.loadSprite(0, f);
    if (img) blit(img, f * 320 + 80 - (img.width * 0.8) / 2, Math.max(200 - img.height * 0.8, 175 - (img.height * 0.8) / 2), 0.8);
  }
  // each shield kind at Shield Widget's guard (its middle 80 across, 175 down, at 1:1), in a metal of its own
  for (let kind = 0; kind < 4; kind++) {
    const shield = { material: metals[kind] };
    const door = shieldSprites({ palette, slots: () => slots, item: () => shield,
      fallback: async (i) => { missed.push(`shield ${i}`); return null; } });
    const img = await door.image(kind * 150 + 5 * 1);   // the Iron group's pristine record, frame 0
    if (img) blit(img, kind * 320 + 80 - img.width / 2, 200 + Math.max(200 - img.height, 175 - img.height / 2));
  }
  return { listed, missed, png: cv.toDataURL('image/png') };
}, pal);
const { writeFileSync } = await import('node:fs');
writeFileSync(out, Buffer.from(report.png.split(',')[1], 'base64'));
console.log(`studio listed ${report.listed}; the mod's picture stood in for: ${report.missed.join(', ') || 'none'}`);
if (errors.length) console.log('page errors:', errors.join(' | '));
console.log('wrote', out);
await browser.close();
await server.close();
process.exit(report.missed.length || errors.length ? 1 : 0);
