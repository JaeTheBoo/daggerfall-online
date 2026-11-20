// RUN: export ARENA2_PATH=/home/claude/dfdata/arena2 && node client-rs/conformance/shots/itemart-js.mjs [--runs 3] [--out /home/user/wt2/reports]
//   [--screen pack|classic|shop|trade|loot|portalbook] [--race Breton] [--gender male|female] [--root <repo checkout>]
//   (from the repo root, with node_modules present or symlinked; uses the installed chromium at /opt/pw-browsers/chromium)
//
// Shoots the JS game's item screens for one fixed character and kit (itemart.html mounts each screen alone with fake
// deps, no world boot) at 960x540, so the Rust port can be compared side by side. Writes PNGs, the items JSON and the
// pack's picture boxes. Every run shoots every screen; the runs must give identical pixels. An existing file is never
// overwritten: the new one is named v2_<name>, v3_<name>, ...
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const arg = (k, d) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : d; };
// the checkout whose client-rs/conformance/shots/itemart.html is served (this file's own, unless copied elsewhere)
const ROOT = resolve(arg('--root', resolve(dirname(fileURLToPath(import.meta.url)), '../../..')));
const SCREEN = arg('--screen', null);
// vite and playwright from the checkout's node_modules, so a copy of this file runs from anywhere
const need = createRequire(join(ROOT, 'package.json'));
const { createServer } = await import(pathToFileURL(need.resolve('vite')).href);
const { chromium } = need('playwright');
const WHO = `&race=${encodeURIComponent(arg('--race', 'Breton'))}&gender=${arg('--gender', 'male')}`;
const RUNS = Number(arg('--runs', 3));
const OUT = arg('--out', '/home/user/wt2/reports');
const PORT = Number(arg('--port', 5233));
const CHROMIUM = process.env.CHROMIUM_PATH ?? '/opt/pw-browsers/chromium';
const VIEW = { width: 960, height: 540 };
process.env.ARENA2_PATH ??= '/home/claude/dfdata/arena2';
mkdirSync(OUT, { recursive: true });

// [file, screen, pack page to click (enhanced only)]
const SHOTS = [
  ['itemart-js-pack.png', 'pack', null],
  ['itemart-js-pack-clothing.png', 'pack', 'Clothing'],
  ['itemart-js-pack-misc.png', 'pack', 'Misc'],
  ['itemart-js-classic.png', 'classic', null],
  ['itemart-js-shop.png', 'shop', null],
  ['itemart-js-trade.png', 'trade', null],
  ['itemart-js-loot.png', 'loot', null],
  ['itemart-js-portalbook.png', 'portalbook', null],
];

/** A name not yet on disk: `name`, else v2_name, v3_name, ... */
function freshPath(name) {
  if (!existsSync(join(OUT, name))) return join(OUT, name);
  for (let v = 2; ; v++) if (!existsSync(join(OUT, `v${v}_${name}`))) return join(OUT, `v${v}_${name}`);
}

const server = await createServer({
  root: ROOT,
  configFile: join(ROOT, 'vite.config.js'),
  logLevel: 'error',
  optimizeDeps: { noDiscovery: true },   // the scanner trips on the generated pins import; the pages need no pre-bundled deps
  server: { port: PORT, strictPort: true, host: '127.0.0.1', hmr: false, watch: { ignored: ['**/client-rs/**', '**/target/**'] } },
  plugins: [{
    // src/firstVisitPins.js is generated and git-ignored; the dev plugin's `load` answers it, but a fresh worktree has
    // no file for the import to resolve to. Resolve it here so nothing is written under src/.
    name: 'itemart-pins-resolve', enforce: 'pre',
    resolveId: (id) => (id.endsWith('/firstVisitPins.js') ? join(ROOT, 'src/firstVisitPins.js') : null),
  }],
});
await server.listen();
const BASE = `http://127.0.0.1:${PORT}/client-rs/conformance/shots/itemart.html`;

const browser = await chromium.launch({
  executablePath: CHROMIUM,
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--font-render-hinting=none', '--disable-lcd-text'],
});
const consoleLog = [];
const failures = [];

/** Every <img> in the window loaded, and no tile still showing initials - or a timeout naming what did not. */
async function picturesLanded(page, sel) {
  const t0 = Date.now();
  for (;;) {
    const s = await page.evaluate((sel) => {
      const root = document.querySelector(sel);
      if (!root) return { missing: true };
      const imgs = [...root.querySelectorAll('img')];
      const bad = imgs.filter((i) => !(i.complete && i.naturalWidth > 0)).map((i) => i.alt || i.closest('[title]')?.title || i.src.slice(0, 40));
      const initials = [...root.querySelectorAll('.tile:not(.has-icon)')].map((t) => `${t.textContent} (${t.title})`);
      return { imgs: imgs.length, bad, initials };
    }, sel);
    if (!s.missing && s.imgs > 0 && !s.bad.length && !s.initials.length) return s;
    if (Date.now() - t0 > 30000) return { ...s, timeout: true };
    await page.waitForTimeout(250);
  }
}

/** The canvas skin has no DOM to ask: wait until two screenshots 500 ms apart are the same pixels. */
async function canvasSettled(page) {
  await page.waitForFunction(() => window.__itemart.frames > 30, null, { timeout: 60000 });
  let last = null;
  for (let i = 0; i < 60; i++) {
    const buf = await page.screenshot();
    const h = hash(buf);
    if (h === last) return { settled: true };
    last = h;
    await page.waitForTimeout(500);
  }
  return { settled: false };
}

const hash = (buf) => createHash('sha256').update(buf).digest('hex');

async function shoot([file, screen, tab], run) {
  const page = await browser.newPage({ viewport: VIEW, deviceScaleFactor: 1 });
  const tag = `run${run} ${file}`;
  page.on('console', (m) => {
    if (m.type() === 'error' || m.type() === 'warning') consoleLog.push(`${tag} [${m.type()}] ${m.text().slice(0, 240)} @ ${m.location()?.url ?? ''}`);
  });
  page.on('pageerror', (e) => consoleLog.push(`${tag} [pageerror] ${e.message}`));
  await page.goto(`${BASE}?screen=${screen}${WHO}`);
  await page.waitForFunction(() => window.__itemart?.ready || window.__itemart?.error, null, { timeout: 180000 });
  const err = await page.evaluate(() => window.__itemart.error);
  if (err) throw new Error(`${tag}: mount failed: ${err}`);
  const sel = { pack: '#enhanced-inventory', loot: '#enhanced-inventory', shop: '#enhanced-trade' }[screen];
  let state;
  if (sel) {
    if (!(await page.locator(sel).count())) throw new Error(`${tag}: ${sel} is not on the page`);
    if (tab) {
      await page.locator(`${sel} .packtab`, { hasText: tab }).first().click();
      await page.locator(`${sel} .packtab.on`, { hasText: tab }).waitFor();
    }
    // the shop's pane opens on the player's pack; its stock (the shelf) is below the fold at 960x540
    if (screen === 'shop') {
      await page.locator(sel).getByText('On the shelf').first().evaluate((n) => {
        for (let p = n.parentElement; p; p = p.parentElement) {
          if (p.scrollHeight > p.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(p).overflowY)) {
            p.scrollTop = p.scrollHeight;
            p.dispatchEvent(new Event('scroll'));
            return;
          }
        }
      });
      await page.waitForTimeout(300);
    }
    state = await picturesLanded(page, sel);
    if (state.timeout) failures.push(`${tag}: pictures did not land: ${JSON.stringify(state)}`);
    await page.mouse.move(0, 0);   // no hover card
    await page.waitForTimeout(300);
  } else {
    state = await canvasSettled(page);
    if (!state.settled) failures.push(`${tag}: the canvas never settled`);
  }
  const png = await page.screenshot();
  const items = await page.evaluate(() => window.__itemart.items);
  const boxes = file === 'itemart-js-pack.png' ? await page.evaluate(() => {
    const box = (n) => { const r = n.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height }; };
    // shown: the box's middle is inside every clipping ancestor (a worn slot past the map's fold is laid out, not seen)
    const shown = (n) => {
      const r = n.getBoundingClientRect(), cx = r.x + r.width / 2, cy = r.y + r.height / 2;
      for (let p = n.parentElement; p; p = p.parentElement) {
        if (getComputedStyle(p).overflow === 'visible') continue;
        const q = p.getBoundingClientRect();
        if (cx < q.left || cx > q.right || cy < q.top || cy > q.bottom) return false;
      }
      return cx >= 0 && cy >= 0 && cx <= innerWidth && cy <= innerHeight;
    };
    const root = document.querySelector('#enhanced-inventory');
    const doll = root.querySelector('.wornmap-doll img, .wornmap-doll canvas, .wornmap-doll');
    const pics = [...root.querySelectorAll('.tile img, .tile canvas, img, canvas')].filter((n, i, a) => a.indexOf(n) === i && !n.closest('.wornmap-doll'));
    return {
      doll: { ...box(doll), naturalW: doll.naturalWidth ?? doll.width, naturalH: doll.naturalHeight ?? doll.height },
      pictures: pics.map((n) => ({
        label: n.closest('[title]')?.title ?? n.closest('button, .wornpanel, [class]')?.textContent?.trim().slice(0, 60) ?? '',
        holder: n.closest('[class]')?.parentElement?.className ?? '',
        shown: shown(n), ...box(n), naturalW: n.naturalWidth ?? n.width, naturalH: n.naturalHeight ?? n.height,
      })),
    };
  }) : null;
  await page.close();
  return { file, png, hash: hash(png), items, boxes, state };
}

const runs = [];
try {
  for (let r = 1; r <= RUNS; r++) {
    const got = [];
    for (const s of SHOTS.filter((s) => !SCREEN || s[1] === SCREEN)) {
      try { got.push(await shoot(s, r)); } catch (e) { failures.push(String(e.message ?? e)); }
    }
    runs.push(got);
    console.log(`run ${r}: ${got.map((g) => `${g.file} ${g.hash.slice(0, 12)}`).join(', ')}`);
  }
} finally {
  await browser.close();
  await server.close();
}

const first = runs[0] ?? [];
const report = { written: [], identicalAcrossRuns: {}, failures, console: [...new Set(consoleLog.map((l) => l.replace(/^run\d+ /, '')))] };
for (const g of first) {
  const hashes = runs.map((run) => run.find((x) => x.file === g.file)?.hash ?? null);
  report.identicalAcrossRuns[g.file] = hashes.every((h) => h === hashes[0]) ? true : hashes;
  const p = freshPath(g.file);
  writeFileSync(p, g.png);
  report.written.push(p);
}
const itemsPath = freshPath('itemart-js-items.json');
writeFileSync(itemsPath, JSON.stringify(Object.fromEntries(first.map((g) => [g.file, g.items])), null, 1));
const pack = first.find((g) => g.file === 'itemart-js-pack.png');
const boxesPath = freshPath('itemart-js-boxes.json');
if (pack) writeFileSync(boxesPath, JSON.stringify(pack.boxes, null, 1));
report.written.push(itemsPath, ...(pack ? [boxesPath] : []));
const reportPath = freshPath('itemart-js-run.json');
writeFileSync(reportPath, JSON.stringify(report, null, 1));
console.log(JSON.stringify({ ...report, report: reportPath }, null, 1));
process.exit(failures.length ? 1 : 0);
