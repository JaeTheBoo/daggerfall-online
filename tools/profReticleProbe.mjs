// THE ACTS ON THE CROSSHAIR, PHOTOGRAPHED: each act's marks (ui/professions/profReticle.js) round a drawn crosshair over a
// sky-and-grass ground, through a 65 degree lens, at the moments a player sees them. The axe in its cut and at the air, the
// pick in the crack, the Sickle reaping and a bruised patch, the Basket over a find, the knife at work and a torn pelt, the
// Gentle hold, and the rod: the wind, the wait, a spooked fish, the bite, the fight in the zone and off it, a small fish
// reeled in. Each shot checks its hint and its marks; the still forms under reduced motion; a phone's width. Driven
// headless through Vite over the real modules: no ARENA2, no world.
//
//   node tools/profReticleProbe.mjs [outDir]
import { createServer } from 'vite';
import { chromium } from 'playwright';
import { mkdirSync } from 'node:fs';

const out = process.argv[2] ?? 'probe-out/prof-reticle';
mkdirSync(out, { recursive: true });
const server = await createServer({ server: { port: 5241, strictPort: true }, logLevel: 'silent' });
await server.listen();
const browser = await chromium.launch({ headless: true });
const shots = [];
const failures = [];
/** A judgement: the marks are on the reticle, inside the screen, with no plate and no title. */
const check = (ok, what) => {
  if (!ok) failures.push(what);
};
try {
  for (const [vw, vh, tag, reduced] of [
    [1280, 800, 'desk', false],
    [390, 844, 'phone', false],
    [1280, 800, 'still', true],
  ]) {
    const page = await browser.newPage({ viewport: { width: vw, height: vh }, deviceScaleFactor: 2 });
    await page.emulateMedia({ reducedMotion: reduced ? 'reduce' : 'no-preference' });
    const errors = [];
    page.on('pageerror', (e) => errors.push(String(e)));
    await page.goto('http://localhost:5241/src/ui/professions/profHud.js', { waitUntil: 'domcontentloaded' });
    console.error('loaded', tag); // a page of the origin - the modules import from it; never the landing (U60)
    await page.evaluate(() => {
      document.head.querySelectorAll('style, link[rel=stylesheet]').forEach((n) => n.remove());
      document.body.innerHTML = '';
      document.body.style.cssText =
        'margin:0;height:100vh;background:linear-gradient(#8aa0b5 0 48%, #55663f 48% 70%, #3f4d30 70%)';
      const x = document.createElement('div');
      x.style.cssText =
        'position:fixed;left:50%;top:50%;width:9px;height:9px;transform:translate(-50%,-50%);background:linear-gradient(#e6dcc0,#e6dcc0) center/100% 1px no-repeat,linear-gradient(#e6dcc0,#e6dcc0) center/1px 100% no-repeat';
      document.body.append(x);
    });
    const scenes = await page.evaluate(async () => {
      const { createProfHud } = await import('/src/ui/professions/profHud.js');
      const { createMineAct } = await import('/src/systems/mineAct.js');
      const { createChopAct } = await import('/src/systems/chopAct.js');
      const { createHerbAct } = await import('/src/systems/herbAct.js');
      const { createTraceAct } = await import('/src/systems/traceAct.js');
      const { createFishAct } = await import('/src/systems/fishAct.js');
      const { setProfCueSink } = await import('/src/systems/professions/profSounds.js');
      setProfCueSink(() => {});
      window.__hud = createProfHud({
        anchor: () => ({
          x: window.innerWidth / 2,
          y: window.innerHeight / 2,
          focal: window.innerHeight / 2 / Math.tan((65 * Math.PI) / 360),
        }),
      });
      const run = (n, f) => {
        for (let i = 0; i < n; i++) f(i);
      };
      const onWood = { on: true, h: 1, a: 0, point: [0, 1, 1] };
      const plants = [
        [-0.4, 0, 1.6],
        [0, 0, 1.5],
        [0.4, 0, 1.6],
        [0.2, 0, 2],
      ];
      const toBite = (a) => {
        run(6, () => a.tick(0.1, { held: true }));
        a.tick(0.05, { held: false });
        for (let i = 0; i < 4000 && a.state.phase !== 'tug'; i++) a.tick(0.05, {});
      };
      // each scene: the act at its moment, the label, the HUD's options, and the words its hint must hold
      const acts = {
        chop: () => {
          const a = createChopAct({ tier: 2, rank: 40 });
          a.tick(0.01, { attack: true, contact: onWood });
          a.tick(0.5, { contact: onWood });
          return [a, '', {}, 'same cut'];
        },
        chopMiss: () => {
          const a = createChopAct({ tier: 2, rank: 40 });
          a.tick(0.01, { attack: true, contact: { on: false, h: 1, a: 0 } });
          a.tick(0.5, { contact: { on: false, h: 1, a: 0 } });
          return [a, '', {}, 'aim the axe'];
        },
        mine: () => {
          const a = createMineAct({ tier: 2 });
          a.tick(0.01, { attack: true, contact: { on: true, off: 0.5 } });
          a.tick(0.6, { contact: { on: true, off: 9 } });
          a.tick(0.01, { attack: true, contact: { on: true, off: 9 } });
          return [a, '', {}, 'strike the crack'];
        },
        reap: () => {
          const a = createHerbAct({ kind: 'steady', plants: plants.length });
          const contact = { look: [0, 0, 1.5], places: plants, feet: [0, 0, -1] };
          a.tick(0.05, { held: false, attack: true, contact });
          run(3, () => a.tick(0.1, { held: false, contact }));
          return [a, 'E', {}, 'reap the plant you look at'];
        },
        bruised: () => {
          const a = createHerbAct({ kind: 'steady', plants: plants.length });
          a.tick(0.05, { held: true, contact: { look: [0, 0, 1.5], places: plants, feet: [0, 0, 1.5] } });
          return [a, 'E', {}, 'bruised'];
        },
        basket: () => {
          let r = 0;
          const a = createHerbAct({ kind: 'basket', rng: () => (r += 0.37) % 1 });
          const places = a.state.lying.map((spot, i) => [i - 1, 0, 1.5]);
          a.tick(0.05, { held: false, contact: { look: places[0], places } });
          return [a, 'E', {}, 'click to take it'];
        },
        trace: () => {
          const a = createTraceAct({ tier: 4 });
          run(4, () => a.tick(0.1, { held: true, pos: { x: 0, z: 0 } }));
          return [a, 'E', {}, 'keep your feet still'];
        },
        torn: () => {
          const a = createTraceAct({ tier: 4 });
          run(3, () => a.tick(0.1, { held: true, pos: { x: 0, z: 0 } }));
          a.tick(0.1, { held: true, pos: { x: 1, z: 0 } });
          return [a, 'E', {}, 'the pelt tore'];
        },
        gentle: () => {
          const a = createTraceAct({ tier: 2, gentle: true });
          run(3, () => a.tick(0.2, { held: true }));
          return [a, 'E', {}, 'hold E'];
        },
        wind: () => {
          const a = createFishAct({ rng: () => 0.5 });
          run(9, () => a.tick(0.1, { held: true }));
          return [a, 'E', {}, 'draw the rod back'];
        },
        wait: () => {
          const a = createFishAct({ rng: () => 0.5, schoolAt: () => 0 });
          run(6, () => a.tick(0.1, { held: true }));
          a.tick(0.05, { held: false });
          run(30, () => a.tick(0.05, {}));
          return [a, 'E', {}, 'over a school'];
        },
        spooked: () => {
          const a = createFishAct({ rng: () => 0.5 });
          run(6, () => a.tick(0.1, { held: true }));
          a.tick(0.05, { held: false });
          run(30, () => a.tick(0.05, {}));
          a.tick(0.05, { attack: true });
          return [a, 'E', {}, 'too soon'];
        },
        bite: () => {
          const a = createFishAct({ rng: () => 0.2 });
          toBite(a);
          return [a, 'E', {}, 'Strike now'];
        },
        fight: () => {
          const a = createFishAct({ rng: () => 0.2, fight: 0.8 });
          toBite(a);
          a.tick(0.05, { attack: true });
          run(20, () => a.tick(0.05, { held: true, view: { yaw: a.state.castYaw + a.state.fishDeg, pitch: 0 } }));
          return [a, 'E', {}, 'keep the fish in your sights'];
        },
        strain: () => {
          const a = createFishAct({ rng: () => 0.2, fight: 0.8 });
          toBite(a);
          a.tick(0.05, { attack: true });
          for (let i = 0; i < 200 && a.state.tension <= 0.75; i++)
            a.tick(0.05, { held: true, view: { yaw: a.state.castYaw + a.state.fishDeg + 40, pitch: 0 } });
          return [a, 'E', {}, 'the line strains'];
        },
        small: () => {
          const a = createFishAct({ rng: () => 0.2, fight: 0.05 });
          toBite(a);
          a.tick(0.05, { attack: true });
          run(6, () => a.tick(0.05, { held: true }));
          return [a, 'E', {}, 'reeling it in'];
        },
      };
      window.__acts = acts;
      return Object.keys(acts);
    });
    for (const name of scenes) {
      await page.evaluate((n) => {
        const [a, label, o, words] = window.__acts[n]();
        window.__hud.setMeter(a, label, o);
        window.__words = words;
      }, name);
      await page.waitForTimeout(140);
      const seen = await page.evaluate(() => {
        const m = document.querySelector('.prof-meter');
        const r = m.getBoundingClientRect(),
          cs = getComputedStyle(m);
        const hint = m.querySelector('.prof-hint'),
          hr = hint.getBoundingClientRect();
        const marks = [...m.querySelectorAll('.prof-rc *')]
          .filter((n) => n !== hint && !hint.contains(n))
          .map((n) => n.getBoundingClientRect())
          .filter((b) => b.width > 0 && b.height > 0);
        return {
          reticle: m.classList.contains('prof-reticle'),
          title: !!m.querySelector('.prof-acttitle'),
          plate: cs.backgroundColor,
          cx: r.left + r.width / 2,
          cy: r.top + r.height / 2,
          hint: hint.textContent,
          hintL: hr.left,
          hintR: hr.right,
          marks: marks.length,
          left: Math.min(...marks.map((b) => b.left)),
          right: Math.max(...marks.map((b) => b.right)),
          words: window.__words,
          sw: document.documentElement.scrollWidth,
        };
      });
      const at = `${tag}-${name}`;
      check(seen.reticle && !seen.title, `${at}: the reticle, untitled`);
      check(seen.plate === 'rgba(0, 0, 0, 0)', `${at}: no plate (${seen.plate})`);
      check(
        Math.abs(seen.cx - vw / 2) < 1 && Math.abs(seen.cy - vh / 2) < 1,
        `${at}: round the crosshair (${seen.cx}, ${seen.cy})`,
      );
      check(
        seen.hint.length > 0 && seen.hintL >= 0 && seen.hintR <= vw,
        `${at}: the hint on the screen (${seen.hintL}..${seen.hintR})`,
      );
      check(
        seen.marks > 0 && seen.left >= 0 && seen.right <= vw,
        `${at}: the marks on the screen (${seen.marks}, ${seen.left}..${seen.right})`,
      );
      check(seen.sw <= vw, `${at}: no sideways scroll (${seen.sw})`);
      check(seen.hint.includes(seen.words), `${at}: the hint says "${seen.words}" (${seen.hint})`);
      const w = Math.min(vw, 420),
        h = 300;
      const file = `${out}/${tag}-${name}.png`;
      await page.screenshot({ path: file, clip: { x: (vw - w) / 2, y: vh / 2 - h / 2, width: w, height: h } });
      shots.push(file);
      console.error('shot', file);
    }
    check(errors.length === 0, `${tag}: page errors ${errors.join(' | ')}`);
    await page.close();
  }
} finally {
  await browser.close();
  await server.close();
}
console.log(shots.join('\n'));
console.log(
  failures.length
    ? `FAIL ${failures.length}:\n  ${failures.join('\n  ')}`
    : `PASS: ${shots.length} shots, every check held`,
);
if (failures.length) process.exitCode = 1;
