// dfo-net section_feed: the world's sections the relay's words fill, recorded off the real JS over scripted synthetic
// words. Writes fixtures/net9sect/sections.json, read by crates/dfo-net/tests/net9_sections.rs:
// - siege: net/siege/siegeLink.js foldSiege over one battle room's words, the state after each;
// - dragon: the real dragon host (scenes/dragonHost.js createDragonHost over net/dragon/dragonLink.js) stepped through a
//   watch: its omen, its fight's words, a fight left unheard and too far, its fall and its remains. At each step the
//   host's own `live` (its position in the scene and its act) and the row's pieces read off the same state with the
//   frame's own lines (planAt, the blow's pick, `moving`), and dragonAct's answer to them;
// - camps: the other players' camps landed by the real scenes/camps.js applyOwner, off a foes frame through the real
//   exteriorFoes.js applyFoes (the owner's frame order, the room test on `k`) and an act keyed to my dungeon, and the
//   rows' fires lit at the world's minute (fireLit).
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net9sect');
const src = '../../src/';
await import('../../test/modsOff.js');

// ---- siege ----
const { foldSiege, SIEGE_STATE_EMPTY } = await import(`${src}net/siege/siegeLink.js`);
const siegeSteps = [];
{
  const ROOM = 'siege:seat-7';
  const steps = [
    [1000, ROOM, { k: 'st', f: [['p1', 80, 100, 0, 1], ['p2', 0, 90, 1, 2]] }],
    [1500, ROOM, { k: 'f', b: [[1, 0, 0], [2, 5, 1]], th: 3, s: 900, e: 90_000, n: [2, 1, 0], g: [400, 500], w: 1, v: 1,
      np: [['n0', 3, 300, 300, 10, 20, 40, 60, 0, 0], ['n1', 2, 80, 80, -5.5, 7.25, -5.5, 7.25, 0, 2300], ['n2', 1, 0, 60, 3, 3, 3, 3, 1, 0]] }],
    [2100, ROOM, { k: 'hp', id: 'n0', h: 250, m: 300 }],
    [2200, ROOM, { k: 'hp', id: 'p1', h: 0, m: 100 }],
    [2600, ROOM, { k: 'fell', id: 'n1', by: 'p1' }],
    [2700, ROOM, { k: 'fell', id: 'p2' }],
    [3000, ROOM, { k: 'f', b: [[1, 0, 0]], th: 4, s: 900, e: 90_000, n: [2, 1, 0], r: [10, 20, 3.5, 1],
      np: [['n0', 3, 250, 300, 30, 50, 35, 55, 0, 3100], ['n1', 2, 0, 80, 0, 0, 0, 0, 1, 0], ['n2', 1, 0, 60, 9, 9, 9, 9, 1, 0]] }],
    [3200, ROOM, { k: 'up', id: 'p2', p: [1, 2, 3, 0] }],
    [3300, ROOM, { k: 'no', m: 'full' }],
    [3400, ROOM, { k: 'end', r: 'att', a: 1, rc: 'rc.1' }],
    // another battle's room: a battle of its own
    [4000, 'siege:seat-9', { k: 'f', b: [], th: 0, s: 0, e: 1, n: [0, 0, 0], np: [['n3', 1, 50, 60, 1, 2, 3, 4, 0, 0]] }],
  ];
  let room = null, s = SIEGE_STATE_EMPTY;
  for (const [now, r, g] of steps) {
    if (r !== room) { room = r; s = SIEGE_STATE_EMPTY; }   // siegeSession.js: one battle's room, a new one a new state
    s = foldSiege(s, g, now);
    siegeSteps.push({ now, room: r, word: g, state: s });
  }
}

// ---- dragon ----
const { installDwarvenDragon } = await import(`${src}characters/dwarvenDragon.js`);
installDwarvenDragon();   // its mobile's row, as the game installs it
const { createDragonHost, dragonAct, skyWatchAt, dragonSkyAt } = await import(`${src}scenes/dragonHost.js`);
const { createDragonLink } = await import(`${src}net/dragon/dragonLink.js`);
const { isDragonOmen, dragonTimes, DRAGON_NATIVE_PER_M: K, DRAGON_REMAINS_MS } = await import(`${src}net/dragon/dragonLaw.js`);
const { planAt, lineLeg, orbitLeg, EASE } = await import(`${src}net/dragon/dragonBody.js`);
const { DRAGON_MODE } = await import(`${src}net/dragon/dragonBrain.js`);

const W = 490_123;
let S = 1;
while (!isDragonOmen({ w: W, s: S })) S++;
const L = dragonTimes({ w: W, s: S }).landAt;
const SX = 123_456.5, SZ = -65_432.25;
const site = { w: W, px: 10, py: 20, sx: SX, sz: SZ, near: 'Daggerfall' };
const HOME = [SX + 40 * K, 0, SZ - 25 * K];
const clock = { t: L - 5000, feet: HOME };
let host = null;
const DEAD = { health: 0, maxHealth: 100 };   // a body down: no blow of its judged on me, none said to its cell
const link = createDragonLink({ now: () => clock.t, site: () => host?.site() ?? null });
host = createDragonHost({
  now: () => clock.t, link, sites: { of: (d) => (d.w === W ? site : null) },
  local: (nx, nz) => [nx, nz], native: (x, z) => [x, z], ground: () => 0,
  feet: () => clock.feet, eye: () => clock.feet, level: () => 10, player: () => DEAD,
});
const word = (w) => (w?.k === 'omen' ? host.omen(w) : link.word(w));
const at = { w: W, sx: SX, sz: SZ };
const st = (t, extra = {}) => ({ k: 'st', ...at, b: 0, ph: 1, h: 1000, m: 1000, md: 0, ma: 0, mu: 0, sh: 0,
  legs: [orbitLeg(t - 500, 0, 0, 60, 0.4, 1, 30, 20, 4000)], blows: [], n: 2, lv: t + 900_000, op: 0, fell: null, gone: null, ...extra });
const dragonSteps = [];
let hpSeen = null, roomAt = -Infinity, memW = null;
function frame(t, words, feet = HOME) {
  clock.t = t; clock.feet = feet;
  for (const w of words) word(w);
  const s0 = link.state();
  host.frame();
  const live = host._live();
  const s = link.state();
  const me = [(feet[0] - SX) / K, (feet[2] - SZ) / K], far = Math.hypot(me[0], me[1]);
  let row = null;
  if (live?.pos) {
    // the frame's own lines, over the state it read
    const mine = s.w === W;
    if (memW !== W) { memW = W; hpSeen = null; }
    const d = skyWatchAt(t, (w) => (w === W ? S : undefined));
    const p = (mine ? planAt(s.legs, t) : null) ?? dragonSkyAt(d, t);
    const blow = mine ? s.blows.filter((q) => t >= q.at - q.wu && t < q.at + 600).sort((a, b) => a.at - b.at)[0] ?? null : null;
    const ahead = mine ? planAt(s.legs, t + 100) : null;
    const moving = mine && s.md === DRAGON_MODE.ground && p.a < 1 && !!ahead && Math.hypot(ahead.x - p.x, ahead.z - p.z) > 0.05;
    const act = dragonAct(mine ? s : null, t, blow, moving, roomAt);
    if (act.act !== live.act || live.pos[0] !== SX + p.x * K || live.pos[1] !== Math.max(0, p.a)) throw new Error(`dragon row off the host's at ${t}`);
    row = { mine, pos: live.pos, p, act: act.act, frame: act.frame, k: act.k ?? null, blow: blow ? { at: blow.at, wu: blow.wu } : null,
      moving, hurtAt: roomAt };
    if (mine) { if (hpSeen !== null && s.hp < hpSeen) roomAt = t; hpSeen = s.hp; }
  }
  dragonSteps.push({ t, words, far, row, w: s.w, hp: s.hp, heardAt: s.heardAt, before: s0.w });
}
const T = (ms) => L + ms;
frame(T(1000), []);                                                        // no omen told: nothing in the sky
frame(T(2000), [{ k: 'omen', w: W, s: S }]);                               // the sky's dragon, no fight
frame(T(3000), [st(T(3000))]);                                             // its fight, mine
frame(T(3500), [{ k: 'atk', ...at, i: 1, a: 0, at: T(4300), wu: 1500, s: [] }, { k: 'atk', ...at, i: 2, a: 1, at: T(4100), wu: 900, s: [] }]);
frame(T(4000), [{ k: 'hp', ...at, h: 900, m: 1000, n: 3 }]);
frame(T(4200), []);                                                        // a strike, the room's hurt heard last frame
frame(T(4250), [{ k: 'md', ...at, m: 1, at: T(4250), until: T(60_000) },
  { k: 'mv', ...at, legs: [lineLeg(T(4250), 3000, [10, 12, 0.5], [30, 40, 0], 1.2)] }]);
frame(T(5500), [{ k: 'hp', ...at, h: 850, m: 1000 }]);                    // it walks
frame(T(5700), []);                                                        // it flinches
frame(T(7300), []);                                                        // it stands
frame(T(25_000), []);                                                      // unheard too long: left, the sky's again
frame(T(26_000), [st(T(26_000), { h: 800, md: 1, ma: T(20_000), legs: [lineLeg(T(26_000), 0, [5, 5, 0], [5, 5, 0], -2)] })]);
frame(T(26_500), [], [SX + 5000 * K, 0, SZ]);                              // too far: left
frame(T(27_000), [st(T(27_000), { h: 700 })]);
frame(T(28_000), [{ k: 'hp', ...at, h: 0, m: 1000 }, { k: 'fell', ...at, at: T(28_000), top: 'p1', n: 2 },
  { k: 'mv', ...at, legs: [lineLeg(T(28_000), 1400, [7, 8, 30], [7, 8, 0], 0.3, EASE.fall)] }]);
frame(T(28_700), []);                                                      // falling
frame(T(31_000), []);                                                      // its remains
frame(T(28_000) + DRAGON_REMAINS_MS + 1, []);                              // gone from the land
const dragon = { w: W, s: S, landAt: L, site, K, steps: dragonSteps };

// ---- camps ----
// The real pool (scenes/camps.js createCamps, no renderer) lands each word; a foes frame comes through the real
// exteriorFoes.js applyFoes (its owner's frame order and its room test on `k`: my cell, or a halo's I hold), an act
// through dungeonContext.js applyActions' own key test (the dungeon host cannot stand here; its one line is kept below).
const { fireLit } = await import(`${src}systems/survival/camp.js`);
const { createCamps } = await import(`${src}scenes/camps.js`);
const { createExteriorFoes } = await import(`${src}scenes/exteriorFoes.js`);
const SELF = 'me';
const ROOM = 'cell:1', HALOS = ['cell:2'], LOCATION = 'dungeon:1';
const pool = createCamps({ selfId: () => SELF });
const foes = createExteriorFoes({});
foes.setNet({ toScene: (p) => p, room: () => ROOM, inRoom: (k) => HALOS.includes(k) });
foes.setOnCamps((from, c, at) => pool.applyOwner(from, c, (p) => p, at));
function hear(on, [from, data]) {
  if (on === 'onFoes') foes.applyFoes(from, data);
  // dungeonContext.js applyActions: `if (!data || typeof data !== 'object' || data.k !== _locationKey) return false;`
  else if (on === 'onAct' && data && typeof data === 'object' && data.k === LOCATION && Array.isArray(data.c)) pool.applyOwner(from, data.c);
}
const rec = (i, k, p, u, w = 3, more = {}) => ({ i, k, p, y: 0.5, u, w, ...more });
const campSteps = [];
const campScript = [
  ['onFoes', ['ann', { n: 1, f: [], c: [rec('a1', 1, [100.25, 3, -200], 500), rec('a2', 0, [110, 3, -190], 480), rec('a1', 1, [0, 0, 0], 1)] }]],
  ['onFoes', ['bo', { k: ROOM, n: 4, f: [], c: [rec('b1', 1, [-4000.5, 12, 9000], -1), rec('b2', 1, [-4010, 12, 9001], 610, 1, { j: 1 }),
    rec('b3', 1, [-4020, 12, 9002], 700, 2, { d: ['', 7, 1.5, 2, -3, 0.25] })] }]],
  ['onFoes', ['dee', { k: 'cell:OTHER', n: 1, f: [], c: [rec('d1', 1, [9, 9, 9], 650)] }]],   // another cell: not the world
  ['onFoes', ['eve', { k: 'cell:2', n: 1, f: [], c: [rec('e1', 1, [8, 8, 8], 650)] }]],       // a halo's cell I hold
  ['onAct', ['cy', { k: LOCATION, c: [rec('c1', 1, [5, -40, 5], 620), rec('bad', 3, [0, 0, 0], 1)] }]],
  ['onAct', ['cz', { k: 'dungeon:9', c: [rec('z1', 1, [5, -40, 5], 620)] }]],                // another dungeon
  ['onAct', ['cw', { c: [rec('w1', 1, [5, -40, 5], 620)] }]],                                 // no key: no dungeon's
  ['onAct', [SELF, { k: LOCATION, c: [rec('m1', 1, [1, 1, 1], 9999)] }]],
  ['onFoes', ['ann', { n: 1, f: [], c: [] }]],                             // an old frame: dropped
  ['onFoes', ['ann', { n: 2, f: [], c: [rec('a2', 0, [110.005, 3, -190], 650, 2), rec('a3', 1, [120, 3, -180], 655)] }]],
  ['onFoes', ['bo', { n: 5, f: [], c: [rec('b1', 1, [-4000.5, 12, 9100], 640), rec('b3', 1, [-4020, 12, 9002], 700, 2, { d: ['', 7, 1.5, 2, -2.9, 0.25] })] }]],
  ['onFoes', ['bo', { n: 6, c: [] }]],                                     // no foes list: no frame
  ['onAct', ['cy', { k: LOCATION, c: [] }]],                               // none stand
];
for (const [on, args] of campScript) {
  hear(on, args);
  const camps = pool.camps.map((c) => c.rec);
  campSteps.push({ on, args, camps: JSON.parse(JSON.stringify(camps)), rows: [600, 640, 700].map((m) => camps.map((c) => ({ pos: c.pos, lit: fireLit(c, m) }))) });
}

mkdirSync(OUT, { recursive: true });
writeFileSync(join(OUT, 'sections.json'), JSON.stringify({ siege: siegeSteps, dragon, camps: { self: SELF, room: ROOM, halos: HALOS, location: LOCATION, steps: campSteps } }, null, 1) + '\n');
