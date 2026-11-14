#!/usr/bin/env node
// THE TEST GROUND PROBE: boots `play/?testground` on the freeware's data in a real browser and pictures the sprites the
// ground is for - a dressed player sprinting in third person with a Thunderlock and with a crossbow, the one-handed
// slash, a forged foe's thrust, a crossbow's first-person sprint - each through the ground's own api
// (scenes/testGround/testGroundHost.js), the game's own keys and its swing probe. Exits 1 on a page error, a course
// never laid, or a dress or a figure the ground refused.
//
//   ARENA2_PATH=... node tools/testGroundProbe.mjs [shots-dir]      CHROMIUM=/path/to/chrome   a browser of your own
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { createServer } from 'vite';
import { chromium } from 'playwright';
import { GUN_RUNS, CROSSBOW_RUN } from '../src/systems/studioArt/forgeGuns.js';

if (!process.env.ARENA2_PATH) {
  console.error('ARENA2_PATH is not set: sh tools/fetch-data.sh, then point it at the arena2 folder');
  process.exit(2);
}
const shots = process.argv[2] ?? '/tmp/testground';
mkdirSync(shots, { recursive: true });
const server = await createServer({ server: { port: 5243, strictPort: true, hmr: false, watch: null }, logLevel: 'error' });
await server.listen();
const chrome = process.env.CHROMIUM ?? '/opt/pw-browsers/chromium';
const browser = await chromium.launch({
  executablePath: chrome,
  headless: true,
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--autoplay-policy=no-user-gesture-required'],
});
const page = await browser.newPage({ viewport: { width: 960, height: 600 } });
const errors = [];
page.on('pageerror', (e) => errors.push(String(e.message)));
const failures = [];
const check = (name, ok, detail = '') => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${detail ? ` - ${detail}` : ''}`);
  if (!ok) failures.push(name);
};
const done = async () => {
  if (errors.length) console.log(`page errors:\n  ${errors.join('\n  ')}`);
  await browser.close();
  await server.close();
  process.exit(failures.length || errors.length ? 1 : 0);
};

// the tutorial's pages are a first visit's, never the probe's: off before the boot (uiPrefs.js's own store)
await page.addInitScript(() => localStorage.setItem('dagger.ui.v1', JSON.stringify({ tutorialPopups: false })));
await page.goto('http://localhost:5243/play/?testground&shot&play&nomenu&novideo&class=1');
await page.waitForFunction(() => window.__frame > 10 && !!document.getElementById('test-ground'), null, { timeout: 300000 });
const ground = (fn, arg) => page.evaluate(fn, arg);
const wait = (ms) => page.waitForTimeout(ms);
const shoot = async (name) => {
  await page.screenshot({ path: join(shots, `${name}.png`) });
  console.log('wrote', join(shots, `${name}.png`));
};
await wait(5000);
for (let k = 0; k < 6; k++) {
  if (!(await ground(() => window.__overlay?.() ?? null))) break;
  await wait(700);
  await page.keyboard.press('Space');
  await wait(300);
}
await ground(() => document.getElementById('test-ground').classList.add('folded'));
const stand = await ground(() => window.__testGround.stand());
check('the course is laid and I stand before it', Array.isArray(stand) && stand.every(Number.isFinite), JSON.stringify(stand));

/** Dress me as a guard in plate, the weapon drawn, in third person. */
const dress = async (template, material, left = null) => {
  const got = await ground(async ([t, m, l]) => {
    const g = window.__testGround;
    g.goToStart();
    const worn = g.armour(0x0201) && g.weapon(t, m) && (l ? g.left(...l) : g.left('none'));
    g.drawn(true);
    const third = g.third(true);
    return { worn: worn && third && g.isDrawn(), ready: await g.ready() };
  }, [template, material, left]);
  const how = got.ready.cached ? ', its pictures already up' : '';
  console.log(`     ${got.ready.ok ? `my sprite shows look ${got.ready.archive} after ${got.ready.seconds.toFixed(1)} s${how}` : got.ready.why}`);
  return got.worn && got.ready.ok;
};
const feet = () => ground(() => [...window.__player.pos]);
/** Run right across the course's front on the game's own keys (Shift and D), long enough to be at full pace; beside
 *  me a person dressed as I am loops the run from its side - `runs` the first of them its look draws. */
const sprint = async (name, runs) => {
  const shown = await ground(async (moves) => {
    const g = window.__testGround;
    g.figures.clear();
    const figure = await g.addFigure({ kind: 'person', move: moves[0], yaw: 90, turn: 0, across: 3, ahead: 4 });
    const move = moves.find((one) => g.figures.list().find((f) => f.id === figure?.id)?.moves.includes(one)) ?? null;
    if (figure && move) g.figures.set(figure.id, { move });
    return move;
  }, runs);
  console.log(`     the figure runs ${shown ?? 'nothing'} (asked ${runs.join(', ')})`);
  await wait(1500);
  const from = await feet();
  await page.keyboard.down('Shift');
  await page.keyboard.down('KeyD');
  await wait(1600);
  await shoot(name);
  await wait(250);
  await shoot(`${name}-2`);
  const to = await feet();
  await page.keyboard.up('KeyD');
  await page.keyboard.up('Shift');
  const moved = Math.hypot(to[0] - from[0], to[2] - from[2]);
  check(`${name}: the player ran`, moved > 3, `${moved.toFixed(1)} m in 1.85 s`);
};

check('dressed with a Thunderlock, drawn, in third person', await dress(560, 0));
await sprint('sprint-thunderlock', [GUN_RUNS.rifle]);
check('dressed with a steel crossbow, drawn, in third person', await dress(564, 1));
await sprint('sprint-crossbow', [CROSSBOW_RUN, GUN_RUNS.rifle, 'run']);

check('dressed with a steel longsword and a steel kite shield', await dress(120, 1, ['shield', 111, 0x0201]));
await ground(async () => {
  const g = window.__testGround;
  g.figures.clear();
  await g.addFigure({ kind: 'person', move: 'slash', yaw: 90, turn: 0, across: 3, ahead: 4 });
});
await wait(1500);
for (let k = 0; k < 3; k++) {
  await ground(() => window.__attack?.());
  await wait(180 + k * 60);
  await shoot(`slash-${k + 1}`);
  await wait(900);
}

// a forged warrior thrusting, seen from his side; a dressed person sprinting with my crossbow beside him
await ground(() => window.__testGround.third(false));
check('the crossbow back on: my sprite shows its look again', await dress(564, 1));
await shoot('crossbow-again');
await ground(() => window.__testGround.third(false));
const figures = await ground(async (runs) => {
  const g = window.__testGround;
  g.figures.clear();
  const foe = await g.addFigure({ kind: 'foe', mobileType: 144, gender: 'male', move: 'thrust', yaw: 90, turn: 0, across: -1.2, ahead: 3.5 });
  const person = await g.addFigure({ kind: 'person', move: runs[0], yaw: 90, turn: 0, across: 1.8, ahead: 4.5 });
  const run = runs.find((one) => g.figures.list().find((f) => f.id === person?.id)?.moves.includes(one));
  if (person && run) g.figures.set(person.id, { move: run });
  return { foe: !!foe, person: !!person, list: g.figures.list().map((f) => ({ id: f.id, move: f.move, draws: f.moves.includes(f.move) })) };
}, [CROSSBOW_RUN, GUN_RUNS.rifle, 'run']);
check('a forged foe and a dressed person stand', figures.foe && figures.person && figures.list.every((f) => f.draws), JSON.stringify(figures.list));
await wait(4000);
for (let k = 0; k < 4; k++) {
  await shoot(`foe-thrust-${k + 1}`);
  await wait(330);
}
// the crossbow's first-person sprint
await ground(() => window.__testGround.goToStart());
await page.keyboard.down('Shift');
await page.keyboard.down('KeyW');
await wait(900);
await shoot('first-person-crossbow-sprint');
await page.keyboard.up('KeyW');
await page.keyboard.up('Shift');
await done();
