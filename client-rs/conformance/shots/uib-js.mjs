// RUN: export ARENA2_PATH=/home/claude/dfdata/arena2 && node client-rs/conformance/shots/uib-js.mjs <shot> [<shot> ...]
//   [--runs 3] [--out /home/user/wt2/reports] [--root <repo checkout>] [--wait <ms>]
//   (from the repo root, with node_modules present or symlinked; uses the installed chromium at /opt/pw-browsers/chromium)
//
// Shoots one JS window or HUD piece per <shot> (uib.html mounts ./uib/<shot>.js alone with fake deps) at 960x600, the
// size the Rust examples draw at, as <out>/uib-js-<shot>.png. Every run shoots every shot; the runs must give
// identical pixels. An existing file is never overwritten: the new one is named v2_<name>, v3_<name>, ...
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const arg = (k, d) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : d; };
const ROOT = resolve(arg('--root', resolve(dirname(fileURLToPath(import.meta.url)), '../../..')));
const need = createRequire(join(ROOT, 'package.json'));
const { createServer } = await import(pathToFileURL(need.resolve('vite')).href);
const { chromium } = need('playwright');
const RUNS = Number(arg('--runs', 3));
const OUT = arg('--out', '/home/user/wt2/reports');
const PORT = Number(arg('--port', 5300 + Math.floor(Math.random() * 400)));
const WAIT = Number(arg('--wait', 400));
const CHROMIUM = process.env.CHROMIUM_PATH ?? '/opt/pw-browsers/chromium';
const VIEW = { width: 960, height: 600 };
const flagged = new Set(['--runs', '--out', '--root', '--port', '--wait']);
const SHOTS = process.argv.slice(2).filter((a, i, all) => !a.startsWith('--') && !flagged.has(all[i - 1]));
process.env.ARENA2_PATH ??= '/home/claude/dfdata/arena2';
mkdirSync(OUT, { recursive: true });
if (!SHOTS.length) { console.error('name at least one shot (client-rs/conformance/shots/uib/<shot>.js)'); process.exit(2); }

function freshPath(name) {
  if (!existsSync(join(OUT, name))) return join(OUT, name);
  for (let v = 2; ; v++) if (!existsSync(join(OUT, `v${v}_${name}`))) return join(OUT, `v${v}_${name}`);
}

const server = await createServer({
  root: ROOT,
  configFile: join(ROOT, 'vite.config.js'),
  logLevel: 'error',
  optimizeDeps: { noDiscovery: true },
  server: { port: PORT, strictPort: true, host: '127.0.0.1', hmr: false, watch: { ignored: ['**/client-rs/**', '**/target/**'] } },
  plugins: [{
    name: 'uib-pins-resolve', enforce: 'pre',
    resolveId: (id) => (id.endsWith('/firstVisitPins.js') ? join(ROOT, 'src/firstVisitPins.js') : null),
  }],
});
await server.listen();
const BASE = `http://127.0.0.1:${PORT}/client-rs/conformance/shots/uib.html`;
const browser = await chromium.launch({
  executablePath: CHROMIUM,
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--font-render-hinting=none', '--disable-lcd-text'],
});
const failures = [];
const consoleLog = [];
const hash = (buf) => createHash('sha256').update(buf).digest('hex');

async function shoot(shot, run) {
  const page = await browser.newPage({ viewport: VIEW, deviceScaleFactor: 1 });
  page.on('console', (m) => { if (m.type() === 'error') consoleLog.push(`${shot} ${m.text().slice(0, 200)}`); });
  page.on('pageerror', (e) => consoleLog.push(`${shot} [pageerror] ${e.message}`));
  const [name, query = ''] = shot.split('?');
  await page.goto(`${BASE}?shot=${name}${query ? `&${query}` : ''}`);
  await page.waitForFunction(() => window.__uib?.ready || window.__uib?.error, null, { timeout: 180000 });
  const err = await page.evaluate(() => window.__uib.error);
  if (err) throw new Error(`run${run} ${shot}: mount failed: ${err}`);
  await page.mouse.move(959, 599);
  await page.waitForTimeout(WAIT);
  const png = await page.screenshot();
  await page.close();
  return { shot, png, hash: hash(png) };
}

const runs = [];
try {
  for (let r = 1; r <= RUNS; r++) {
    const got = [];
    for (const s of SHOTS) {
      try { got.push(await shoot(s, r)); } catch (e) { failures.push(String(e.message ?? e)); }
    }
    runs.push(got);
  }
} finally {
  await browser.close();
  await server.close();
}
const report = { written: [], identicalAcrossRuns: {}, failures, console: [...new Set(consoleLog)] };
for (const g of runs[0] ?? []) {
  const hashes = runs.map((run) => run.find((x) => x.shot === g.shot)?.hash ?? null);
  report.identicalAcrossRuns[g.shot] = hashes.every((h) => h === hashes[0]) ? true : hashes;
  const p = freshPath(`uib-js-${g.shot.replace(/[^A-Za-z0-9_-]+/g, '-')}.png`);
  writeFileSync(p, g.png);
  report.written.push(p);
}
console.log(JSON.stringify(report, null, 1));
process.exit(failures.length ? 1 : 0);
