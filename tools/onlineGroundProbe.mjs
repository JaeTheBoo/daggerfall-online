// THE ONLINE GROUND HELD TO THE RUNNING GAME: a town's plan as tools/lib/onlineGround.mjs lays it (the ground the revise
// tool stands on) beside the plan the game stands, building by building - key, anchor, kind, access, place and facing.
// The page runs under the room's own mod switches (systems/online/onlineLane.js ONLINE_ROOM_MOD_KEYS). Exit 1 on any
// difference or no plan stood. Needs ARENA2 (the dev server's /arena2).
//  ARENA2_PATH=... node tools/onlineGroundProbe.mjs <Bay town name | row:<ordinal> | past:<px>,<py>>
import { createServer } from 'vite';
import { chromium } from 'playwright';
import { existsSync } from 'node:fs';
import { loadOnlineGround } from './lib/onlineGround.mjs';
import { dressSettlement } from '../src/world/settlement/settlementGen.js';
import { SETTLEMENT_ROWS, settlementPixel, settlementInput } from '../src/world/settlement/settlementPlaces.js';
import { ONLINE_ROOM_MOD_KEYS } from '../src/systems/online/onlineLane.js';

const ASK = process.argv[2] ?? 'Atriga';
const PORT = 5251;
const ground = await loadOnlineGround(/** @type {string} */ (process.env.ARENA2_PATH));
/** The town asked: its pixel, its name, whether the page jumps to it, and the tool's plan of it. */
async function toolPlan() {
  const plan = (/** @type {any} */ out, /** @type {any} */ input) =>
    out.settlement ? dressSettlement(input ?? out.settlement.input, out.settlement.layout).plan.buildings : [];
  if (ASK.startsWith('row:')) {
    const row = SETTLEMENT_ROWS.find((r) => r.ordinal === Number(ASK.slice(4)));
    if (!row) throw new Error(`no settlement row ${ASK}`);
    const [px, py] = settlementPixel(row);
    return {
      px,
      py,
      name: row.name,
      jump: true,
      query: '',
      buildings: plan(await ground.ground(null, px, py), settlementInput(row, px, py)),
    };
  }
  if (ASK.startsWith('past:')) {
    const [px, py] = ASK.slice(5).split(',').map(Number),
      loc = ground.world.tamriel.provinceQuestPlaces.standAt(px, py);
    if (!loc) throw new Error(`no place stands at ${px},${py}`);
    return { px, py, name: loc.name, jump: true, query: '', buildings: plan(await ground.ground(loc, px, py)) };
  }
  for (const p of ground.world.places.all()) {
    const loc = ground.locationAt(p.px, p.py);
    if (loc?.name !== ASK) continue;
    const query = `&region=${encodeURIComponent(ground.maps.getRegionName(loc.regionIndex))}&loc=${encodeURIComponent(ASK)}`;
    return { px: p.px, py: p.py, name: ASK, jump: false, query, buildings: plan(await ground.ground(loc, p.px, p.py)) };
  }
  throw new Error(`no Bay town named ${ASK}`);
}
const town = await toolPlan();
console.log(`the online ground: ${town.name} at ${town.px},${town.py}, ${town.buildings.length} buildings`);

const server = await createServer({ server: { port: PORT, strictPort: true }, logLevel: 'error' });
await server.listen();
const exe = process.env.CHROMIUM ?? (existsSync('/opt/pw-browsers/chromium') ? '/opt/pw-browsers/chromium' : undefined);
const browser = await chromium.launch({
  headless: true,
  ...(exe ? { executablePath: exe } : {}),
  args: ['--use-gl=angle', '--enable-unsafe-swiftshader'],
});
const page = await browser.newPage({ viewport: { width: 640, height: 400 } });
const errors = [];
let traced = false;
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (/\[tamriel\] (the picture traced|.*authored continent stands)/.test(m.text())) traced = true;
});
await page.addInitScript((mods) => {
  localStorage.setItem('dagger.ui.v1', JSON.stringify({ landViewDistance: 1, tutorialPopups: false, survival: false }));
  localStorage.setItem('dfjs-mod-settings', JSON.stringify(mods));
}, ONLINE_ROOM_MOD_KEYS);
const wait = (/** @type {number} */ ms) => page.waitForTimeout(ms);
let failed = false;
try {
  await page.goto(
    `http://localhost:${PORT}/play/?world&nomenu&class=0&novideo&shot&play&skin=enhanced&nofoes&tod=12:00${town.query}`,
  );
  if (town.jump) {
    // booted, the boot's boxes closed (a box up holds the stream), the trace landed: then the jump
    for (let t = Date.now(); Date.now() - t < 600000; await wait(2000))
      if (
        await page
          .evaluate(() => (window.__frame ?? 0) > 5 && typeof window.__tesaJump === 'function')
          .catch(() => false)
      )
        break;
    await page.mouse.click(320, 200).catch(() => {});
    for (let i = 0, quiet = 0; i < 30 && quiet < 3; i++) {
      const up = await page
        .evaluate(() => {
          try {
            return !!JSON.parse(window.__talk()).overlay;
          } catch {
            return false;
          }
        })
        .catch(() => false);
      if (up) {
        quiet = 0;
        await page.keyboard.press('Escape');
      } else quiet++;
      await wait(500);
    }
    for (let t = Date.now(); !traced && Date.now() - t < 300000;) await wait(2000);
    for (let tries = 0; tries < 10; tries++) {
      if (
        await page
          .evaluate(
            ([x, y]) => {
              if (typeof window.__tesaJump !== 'function') return false;
              window.__tesaJump(x, y);
              return true;
            },
            [town.px, town.py],
          )
          .catch(() => false)
      )
        break;
      await wait(5000);
    }
  }
  let view = null;
  for (let t = Date.now(); Date.now() - t < 900000 && !view?.plan?.length; await wait(2000))
    view = await page
      .evaluate(
        ([n, k]) => (window.__settlementView?.() ?? []).find((x) => x.name === n || x.key === k) ?? null,
        [town.name, `${town.px},${town.py}`],
      )
      .catch(() => null);
  if (!view?.plan?.length) throw new Error(`the game stood no plan at ${town.px},${town.py}`);
  const round = (/** @type {number} */ v) => Math.round(v * 100) / 100;
  const print = (/** @type {any} */ b) => JSON.stringify([b.anchor, b.type, b.access, b.at.map(round), round(b.yaw)]);
  const tool = new Map(town.buildings.map((b) => [b.key, print(b)])),
    game = new Map(view.plan.map((/** @type {any} */ b) => [b.key, print(b)]));
  const differ = [...game].filter(([k, v]) => tool.get(k) !== v).map(([k]) => k),
    toolOnly = [...tool.keys()].filter((k) => !game.has(k));
  console.log(
    `the game: ${game.size} buildings; ${game.size - differ.length} the same, ${differ.length} differ or the game's alone, ${toolOnly.length} the tool's alone`,
  );
  for (const k of differ.slice(0, 3))
    console.log(`  key ${k}: the game ${game.get(k)}, the tool ${tool.get(k) ?? 'none'}`);
  failed = differ.length > 0 || toolOnly.length > 0;
} catch (e) {
  console.log('FAIL:', /** @type {Error} */ (e)?.message ?? e);
  failed = true;
}
if (errors.length) console.log('page errors:', errors.slice(0, 5).join(' | '));
await browser.close();
await server.close();
process.exit(failed ? 1 : 0);
