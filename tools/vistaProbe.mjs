// THE VISTA in a real browser. What a node test cannot see:
//   1. the website goes live: the vista's first frame lands in its worker and the CSS stars step aside;
//   2. the worker and the page's thread draw the same pixels at one frozen instant (?vistaat);
//   3. the ground mode stands in, and ?vista=off leaves the CSS night alone;
//   4. the front door's section stands on the vista, one element however many rebuilds;
//   5. desktop, phone upright and an ultrawide each get a picture, kept under PROBE_SHOTS for a person to look at;
//   6. in its worker it keeps drawing while the page's thread is held, as a load holds it; on the page's thread it stops;
//   7. a theme that puts the backdrop away stops its frames, and bringing it back starts them.
// Boots vite itself:
//     node tools/vistaProbe.mjs            (CHROMIUM=/path/to/chrome for a browser of the machine's own)
import { createServer } from 'vite';
import { chromium } from 'playwright';

const shots = process.env.PROBE_SHOTS ?? '/tmp';
const AT = 1012; // a moment with the beam swung east and the ship by the headland
const results = [];
const check = (name, ok, detail = '') => {
  results.push({ name, ok });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${detail ? ` - ${detail}` : ''}`);
};

const server = await createServer({ server: { host: '127.0.0.1', port: 5231, strictPort: true }, logLevel: 'error' });
await server.listen();
const BASE = 'http://127.0.0.1:5231';
const browser = await chromium.launch({
  ...(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {}),
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});

async function open(url, ctxOpts = { viewport: { width: 1280, height: 800 } }) {
  const ctx = await browser.newContext(ctxOpts);
  const page = await ctx.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(`${BASE}${url}`, { waitUntil: 'load' });
  return { page, ctx, errors };
}
const live = (page) =>
  page.waitForFunction(() => document.querySelector('.night.live'), null, { timeout: 90000 }).then(() => true, () => false);

try {
  // 1 + 2: the site, in each thread, at one instant
  const pics = {};
  for (const mode of ['worker', 'main']) {
    const { page, ctx, errors } = await open(`/?vista=${mode}&vistaat=${AT}&shot`);
    const up = await live(page);
    const drawn = await page.evaluate(() => document.querySelector('.px-vista canvas')?.className ?? '');
    check(`the website goes live in the ${mode} thread`, up && /\bon\b/.test(drawn), drawn);
    check(`no page error (${mode})`, errors.length === 0, errors.join(' | '));
    // the stars' fade, on a thread a software GPU may keep busy: waited for, not timed
    const faded = await page
      .waitForFunction(() => getComputedStyle(document.querySelector('.night'), '::after').opacity === '0', null, {
        timeout: 15000,
      })
      .then(() => true, () => false);
    check(`the CSS stars step aside (${mode})`, faded);
    await page.waitForTimeout(300);
    pics[mode] = await page.screenshot({ path: `${shots}/vista-site-${mode}.png` });
    await ctx.close();
  }
  check('the worker and the page\'s thread draw the same pixels', Buffer.compare(pics.worker, pics.main) === 0);

  // 6: a held thread - a load's - does not stop the worker's sky
  for (const mode of ['worker', 'main']) {
    const { page, ctx } = await open(`/?vista=${mode}&shot`);
    await live(page);
    // the rate free, then held: a software GPU draws a few frames a second, a real one thirty, so the law is the ratio
    const { free, held } = await page.evaluate(async () => {
      const v = globalThis.__vista;
      const a = await v.frames();
      await new Promise((f) => setTimeout(f, 3000));
      const b = await v.frames();
      const t = Date.now();
      while (Date.now() - t < 3000) {
        /* a load's long task */
      }
      return { free: b - a, held: (await v.frames()) - b };
    });
    const ok = mode === 'worker' ? held > 0 && held >= free * 0.7 : held <= 2;
    const what = mode === 'worker' ? 'the worker keeps drawing' : 'the page thread waits, as it must';
    check(`a 3 s held thread: ${what}`, ok, `${free} frames free, ${held} held`);
    await ctx.close();
  }

  // 7: a theme that puts the backdrop away stops its frames; brought back, they run again
  {
    const { page, ctx } = await open('/?vista=worker&shot');
    await live(page);
    const counts = await page.evaluate(async () => {
      const v = globalThis.__vista;
      const nap = (ms) => new Promise((f) => setTimeout(f, ms));
      const away = document.createElement('style');
      away.textContent = '.px-ground { opacity: 0 !important; }';
      document.head.append(away);
      v.resize(); // what a theme's repaint or a resize asks; the vista reads its own styles there
      await nap(400);
      const a = await v.frames();
      await nap(2000);
      const hidden = (await v.frames()) - a;
      away.remove();
      v.resize();
      await nap(400);
      const b = await v.frames();
      await nap(2000);
      return { hidden, back: (await v.frames()) - b };
    });
    check('styled away, it draws nothing; back, it draws again', counts.hidden === 0 && counts.back > 0, JSON.stringify(counts));
    await ctx.close();
  }

  // 3: the fallbacks
  {
    const { page, ctx } = await open('/?vista=off');
    await page.waitForTimeout(1500);
    const kids = await page.evaluate(() => document.querySelector('.px-vista')?.children.length ?? -1);
    const isLive = await page.evaluate(() => document.querySelector('.night').classList.contains('live'));
    check('?vista=off leaves the CSS night alone', kids === 0 && !isLive, `${kids} children, live ${isLive}`);
    await ctx.close();
  }

  // 5: the shapes of screen
  for (const [name, opts] of [
    ['phone', { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true }],
    ['ultrawide', { viewport: { width: 2560, height: 1080 } }],
  ]) {
    const { page, ctx } = await open(`/?vistaat=${AT}`, opts);
    check(`the website goes live on the ${name}`, await live(page));
    await page.waitForTimeout(900);
    await page.screenshot({ path: `${shots}/vista-site-${name}.png` });
    await ctx.close();
  }

  // 4: the front door's section
  {
    const { page, ctx, errors } = await open(`/play/?nointro&vistaat=${AT}`, { viewport: { width: 1440, height: 900 } });
    await page.waitForSelector('.px-menu', { timeout: 90000 });
    if (await page.locator('.px-acctstage').count()) await page.keyboard.press('Escape');
    const on = await page
      .waitForFunction(() => document.querySelector('#enhanced-menu .px-vista canvas.on'), null, { timeout: 90000 })
      .then(() => true, () => false);
    check('the front door\'s home stands on the vista', on);
    await page.screenshot({ path: `${shots}/vista-menu-home.png` });
    for (let i = 0; i < 3; i++) {
      await page.locator('.door-settings').click();
      await page.locator('.railhome').click();
    }
    await page.locator('.door-settings').click();
    await page.waitForTimeout(900);
    const n = await page.evaluate(() => document.querySelectorAll('#enhanced-menu .px-vista').length);
    const workers = await page.evaluate(() => document.querySelectorAll('#enhanced-menu .px-vista canvas').length);
    check('one vista however many rebuilds', n === 1 && workers === 1, `${n} vistas, ${workers} canvases`);
    await page.screenshot({ path: `${shots}/vista-menu-settings.png` });
    check('no page error in the game', errors.length === 0, errors.join(' | '));
    await ctx.close();
  }
} finally {
  await browser.close();
  await server.close();
}
const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} ok; pictures in ${shots}`);
process.exit(failed.length ? 1 : 0);
