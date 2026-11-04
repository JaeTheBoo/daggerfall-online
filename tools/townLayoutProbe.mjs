// THE TOWN LAYOUT EDITOR in the real game.
// Boots the streaming world headless on SwiftShader with a prototype region behind `?wg2=` and the editor behind
// `?layout=<town>`, waits for it to open over the town, and lays out by hand as a designer does - the palette's tavern
// picked, the pointer moved over the world until its ghost is green, a click - then waits for the town to stand again
// and judges what stood: the region's bake holds one more building, the panel counts it, and the rebuilt pixel has a
// door for it. Photographs the town before and after, and with the outlines hidden. Every wait is on the frame counter
// or the stream's idle flag, never a sleep.
//
//  ARENA2_PATH=/home/claude/dfdata/arena2 OUT=/tmp/townlayout node tools/townLayoutProbe.mjs
//
// Env: OUT the PNGs' directory (renders of game data stay outside the tree); TOWN a prototype's id (default Tava Wells);
// PORT the dev server's; W/H the viewport; CHROMIUM a browser other than Playwright's.
import { createServer } from 'vite';
import { chromium } from 'playwright';
import { mkdirSync } from 'node:fs';
import { TEST_SETTLEMENTS } from '../src/world/gen2/settle/testSettlements.js';

process.env.PLAYWRIGHT_BROWSERS_PATH ??= '/opt/pw-browsers';
const port = Number(process.env.PORT || 5373);
const OUT = process.env.OUT || '/tmp/townlayout';
const TOWN = TEST_SETTLEMENTS.find((spec) => spec.id === (process.env.TOWN || 'set-tava-wells'));
mkdirSync(OUT, { recursive: true });
const fail = (message) => {
  console.log('FAIL:', message);
  throw new Error(message);
};
const server = await createServer({
  root: process.cwd(),
  configFile: process.cwd() + '/vite.config.js',
  server: { port, strictPort: true, hmr: false, watch: null },
  logLevel: 'error',
});
await server.listen();
const browser = await chromium.launch({
  headless: true,
  ...(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {}),
  args: [
    '--use-gl=angle',
    '--use-angle=swiftshader',
    '--enable-unsafe-swiftshader',
    '--ignore-gpu-blocklist',
    '--disable-renderer-backgrounding',
    '--disable-background-timer-throttling',
  ],
});
const page = await browser.newPage({
  viewport: { width: Number(process.env.W || 1280), height: Number(process.env.H || 760) },
});
const errors = [];
page.on('pageerror', (e) => {
  errors.push(e.message);
  console.log('[pageerror]', e.message);
});
page.on('crash', () => {
  console.log('[crash] the page crashed');
  process.exit(3);
});
page.on('console', (m) => {
  const text = m.text();
  if ((m.type() === 'error' || /\[(wg2|layout)\]/.test(text)) && !/404|cursor|CERT|GL Driver/i.test(text))
    console.log(`[page:${m.type()}]`, text.slice(0, 300));
});
await page.addInitScript(() => {
  localStorage.setItem('dagger.ui.v1', JSON.stringify({ landViewDistance: 1, tutorialPopups: false, survival: false }));
  localStorage.setItem('dagger.settings.v1', JSON.stringify({ Experimental: { TerrainDistance: '1' } }));
  for (const key of Object.keys(localStorage)) if (key.startsWith('dfo.townLayout.')) localStorage.removeItem(key);
});
const ev = (fn, ...args) => page.evaluate(fn, ...args);
const frames = async (n) => {
  const f0 = await ev(() => window.__frame);
  await page.waitForFunction(([from, k]) => window.__frame >= from + k, [f0, n], { timeout: 900000, polling: 500 });
};
const idle = () =>
  page.waitForFunction(() => window.__streamIdle?.() === true, null, { timeout: 1800000, polling: 2000 });
const t0 = Date.now(),
  secs = () => ((Date.now() - t0) / 1000).toFixed(0);
const shot = async (name) => {
  const path = `${OUT}/${name}.png`;
  await page.screenshot({ path, timeout: 1500000 });
  console.log('shot', path);
};
/** The installed bake's count of the town's buildings, and the doors the world stands for it. */
const stood = () =>
  ev(
    async ([id, px, py]) => {
      const G = await import('/src/world/gen2/gen2Ground.js'),
        T = await import('/src/world/settle2/settle2Towns.js');
      const town = G.gen2Regions()
          .flatMap((region) => region.header.towns ?? [])
          .find((one) => one.id === id),
        at = T.settle2TownAt(px, py);
      const names = new Set(
        (at?.town.buildings ?? []).map((b) => T.settle2BlockName(at.town.ordinal, b.slot[0], b.slot[1])),
      );
      return {
        buildings: town?.buildings.length ?? 0,
        doors: (window.__doors?.() ?? []).filter((door) => names.has(door.block)).length,
        built: window.__tesaPlace?.(px, py)?.built ?? false,
      };
    },
    [TOWN.id, Math.floor(TOWN.x), Math.floor(TOWN.y)],
  );
const panelCount = () => ev(() => Number(document.querySelector('.tle-right .tle-tally b')?.textContent ?? -1));
let verdict = 0;
try {
  const q = `world&shot&play&fps&region=Daggerfall&loc=Daggerfall&class=1&novideo&nofoes&tod=12:00&skin=enhanced&touch=off&season=summer&weather=sunny&wg2=${TOWN.region}&layout=${TOWN.id}`;
  await page.goto(`http://localhost:${port}/play/?${q}`, { timeout: 900000, waitUntil: 'domcontentloaded' });
  await page.waitForFunction(() => window.__shotReady === true, null, { timeout: 1800000, polling: 2000 });
  await ev(() => window.__arenaCloseOverlays?.());
  console.log('ready in', secs(), 's');
  // the editor opens itself once its region stands and the body is at the town
  await page.waitForFunction(
    () => {
      const side = document.querySelector('.tle-left');
      return !!side && side.parentElement.style.display !== 'none';
    },
    null,
    { timeout: 1800000, polling: 2000 },
  );
  console.log('the editor opened in', secs(), 's');
  await idle();
  await frames(30);
  const before = await stood();
  console.log(
    `${TOWN.name} before: ${before.buildings} buildings in the bake, ${before.doors} doors stood, built ${before.built}; the panel counts ${await panelCount()}`,
  );
  if (!before.built || before.doors < before.buildings)
    fail(`${TOWN.name}: the town did not stand under the editor (${before.doors} doors of ${before.buildings})`);
  await shot('1-opened');
  // the palette's tavern, and the pointer over the world until its ghost is green
  await page.locator('.tle-left button[data-prefab="tavern"]').click();
  const box = await page.locator('canvas').first().boundingBox();
  let at = null;
  for (let gy = 0.3; gy <= 0.75 && !at; gy += 0.05)
    for (let gx = 0.3; gx <= 0.7 && !at; gx += 0.04) {
      await page.mouse.move(box.x + box.width * gx, box.y + box.height * gy);
      await frames(2);
      const why = await ev(() => document.querySelector('.tle-why')?.dataset.codes ?? 'none');
      if (!why) at = [box.x + box.width * gx, box.y + box.height * gy];
    }
  if (!at) fail('no green spot for a tavern under the camera');
  await shot('2-ghost');
  await page.mouse.click(at[0], at[1]);
  await page.keyboard.press('Escape');
  // the laws stand it once the edit settles; the pixel is built again behind its view
  await page.waitForFunction(
    async ([id, n]) =>
      (await import('/src/world/gen2/gen2Ground.js'))
        .gen2Regions()
        .flatMap((region) => region.header.towns ?? [])
        .find((one) => one.id === id)?.buildings.length === n,
    [TOWN.id, before.buildings + 1],
    { timeout: 900000, polling: 1000 },
  );
  await frames(10);
  await idle();
  await frames(30);
  const after = await stood();
  console.log(
    `${TOWN.name} after: ${after.buildings} buildings in the bake, ${after.doors} doors stood, built ${after.built}; the panel counts ${await panelCount()}`,
  );
  if (after.buildings !== before.buildings + 1)
    fail(`the bake holds ${after.buildings} buildings, not ${before.buildings + 1}`);
  if (after.doors < after.buildings)
    fail(`the rebuilt pixel stands ${after.doors} doors for ${after.buildings} buildings`);
  if ((await panelCount()) !== after.buildings) fail('the panel does not count what stood');
  await shot('3-placed');
  await page.keyboard.press('o');
  await frames(10);
  await shot('4-clean');
  if (errors.length) fail(`page errors: ${errors.slice(0, 3).join(' | ')}`);
  console.log('PASS in', secs(), 's');
} catch (e) {
  verdict = 1;
  console.log('the probe failed:', e?.message ?? e);
  await shot('fail').catch(() => {});
} finally {
  await browser.close();
  await server.close();
}
process.exit(verdict);
