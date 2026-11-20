// dfo-net gate_feed: the Gate's fight as the page folds it and the floor its court host lays from it, recorded off the
// real JS. Writes fixtures/net9gate/gate.json, read by crates/dfo-net/tests/net9_gate.rs.
// - steps: synthetic relay frames, each projected by the real wire law (net/wire.js validGateOut) and handed to the
//   real link (net/gate/gateLink.js createGateLink, its fold foldGate under the court's bossPlace) as the page's onGate
//   does (scenes/world.js: a `bd` goes to the boss count, never the link); the link's state after each one;
// - floors: at a few instants after a step, the floor the court host lays from that state - his mark and his blow
//   (scenes/gate/gateCourt.js frame, the Captive's dress over the blow), his host's shapes (scenes/gate/gateHost.js
//   hostShapes), his Flame's mark and blow (scenes/gate/gateFlame.js frame), the Captive's chains
//   (scenes/gate/gateCaptive.js), and the night's courts with the ones that are floor now.
// All the data is synthetic.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net9gate');
const src = '../../src/';
await import('../../test/modsOff.js');

const { validGateOut } = await import(`${src}net/wire.js`);
const { createGateLink } = await import(`${src}net/gate/gateLink.js`);
const B = await import(`${src}net/gate/gateBrain.js`);
const { profileOf, nearestCourt, planOf, liveFloors, COURTS, COURT_R, COURT_CENTRE, ATTACKS, HOST, HALF } = B;
const { bossPlace, bossAct, emberColor, EMBER_COLOR, WARD_COLOR } = await import(`${src}world/gate/gateBoss.js`);
const { telegraphShape, markShape } = await import(`${src}render/gate/gateTelegraph.js`);
const { markColorOf, MARK_COLOR } = await import(`${src}scenes/gate/gateCourt.js`);
const { hostShapes } = await import(`${src}scenes/gate/gateHost.js`);
const { flameOf } = await import(`${src}scenes/gate/gateFlame.js`);
const { createGateCaptive, captiveShown, captiveChains } = await import(`${src}scenes/gate/gateCaptive.js`);

const captive = createGateCaptive({});
const clone = (v) => JSON.parse(JSON.stringify(v));
/** Where this screen sees marked fighter k (the court's arsenal): the first one moved, the rest where the word said. */
const markAt = (k) => (k === 0 ? [1.5, 2.5] : null);

/** One mark refilled as the court and the Flame refill theirs: made at the origin, then moved (its `end` stays put). */
function markOf(at, yaw, color, body, court) {
  const m = markShape([0, 0], 0, color, body);
  m.origin[0] = at[0];
  m.origin[1] = at[1];
  m.yaw = yaw;
  m.color = color;
  m.court = court;
  return m;
}

/** The floor the court host lays at `t` from the link's state `s`, in its pass's order (the pools aside). */
function floorOf(s, t) {
  if (!s || s.day === null) return null;
  const P = profileOf(s);
  const shapes = [];
  const shape = s.fell ? null : captive.dress(telegraphShape(s.atk, s.phase, t, P, markAt), s);
  if (!(s.fell || s.wrath != null || bossAct(s, t, -Infinity).act === 'gone')) {
    const ember = emberColor(P),
      markEmber = ember === EMBER_COLOR ? MARK_COLOR : markColorOf(ember);
    const [mx, mz] = bossPlace(s, t);
    shapes.push(markOf([mx, mz], s.yaw, t < s.shieldUntil ? WARD_COLOR : markEmber, P.bossR, nearestCourt(mx, mz)));
  }
  if (shape) shapes.push(shape);
  if (s.lg) shapes.push(...hostShapes(s, t, P, [], null));
  const F = flameOf(s);
  if (F && !s.fell && s.wrath == null) {
    const PF = profileOf(F);
    const [mx, mz] = bossPlace(F, t);
    shapes.push(markOf([mx, mz], F.yaw, t < F.shieldUntil ? WARD_COLOR : emberColor(PF), PF.bossR, nearestCourt(mx, mz)));
    const fs = telegraphShape(F.atk, F.phase, t, PF, markAt);
    if (fs) shapes.push(fs);
  }
  if (s.cp && captiveShown(s, t)) shapes.push(...captiveChains(s, t, []));
  const plan = planOf(s),
    live = liveFloors(plan, s.xa, t);
  const courts = plan.floors.map((k) => ({ k, centre: [COURTS[k][0], COURTS[k][1]], r: COURT_R, live: live.includes(k) }));
  return clone({ centre: COURT_CENTRE, courts, shapes });
}

const T = 1_800_000_000_000;
const clock = { t: T };
const link = createGateLink({ now: () => clock.t, place: bossPlace, watches: () => true });
const steps = [];
/** A frame from the relay at `at` (ms after T), its floor looked at `looks` ms after it. */
function hear(at, m, looks = []) {
  clock.t = T + at;
  const g = validGateOut(m);
  if (!g) throw new Error(`not a gate word: ${JSON.stringify(m)}`);
  if (g.k !== 'bd') link.word(g);
  const s = link.state();
  steps.push({ now: clock.t, word: clone(g), state: clone(s), floors: looks.map((dt) => ({ t: clock.t + dt, floor: floorOf(s, clock.t + dt) })) });
}
const ms = (dt) => T + dt;
const st = (o) => ({ k: 'st', ph: 1, h: 5000, m: 5000, x: 0, z: 0, yw: 0, sh: 0, wr: ms(3_600_000), n: 3, mv: null, atk: null, fell: null, ...o });
const atk = (i, key, at, x, z, yw, tg, extra = {}) => ({ k: 'atk', i, a: ATTACKS[key].id, at: ms(at), x, z, yw, tg, ...extra });

// ── a Legion-Lord's night in rime: his walk, his blows, his host, the crystals, the bound, the Wrath and his fall ──
hear(1000, st({ d: 100, b: 'warden', md: ['rime', 'legion'], lg: [
  [1, HOST.harrier, 80, 80, 6.25, -3.5, 0, 0, 0, 0, 0, 0, 0],
  [2, HOST.sapper, 60, 60, -9, 4, -1.5, 0.75, 2.4, ms(900), 0, 0, 0],
  [3, HOST.brute, 200, 200, 11, 11, 0, 0, 0, 0, ms(1600), 10.5, 10.25],
] }), [0, 700, 1300]);
hear(1100, { k: 'mv', x: 0, z: 0, tx: 7.5, tz: -3.25, v: 3.2, at: ms(1050) }, [0, 900, 4000]);
hear(1400, atk(1, 'cleave', 2800, 2.5, -1, 0.7, [[4, -2]]), [0, 700, 1400, 1500, 1700]);
hear(2900, { k: 'hp', h: 4700, m: 5000 });
hear(3000, atk(2, 'hellfire', 5000, 2.5, -1, 0.7, [[3, 3], [-4.5, 6]], { pk: ['peerAAAA', 'peerBBBB'] }), [0, 1000, 2100]);
hear(3100, { k: 'aatk', a: [[1, ms(3800), 6, -3], [3, ms(4200), 10, 9.5]] }, [0, 400, 800, 1200]);
hear(3200, { k: 'amv', m: [[2, -9, 4, -2, 1, 1.75, ms(3200)], [1, 6.25, -3.5, 6.25, -3.5, 0, ms(3200)]] }, [0, 1500]);
hear(3300, { k: 'ah', h: [[1, 40], [3, 150]] });
hear(3400, { k: 'ad', w: HOST.bearer, m: 120, a: [[4, -12, 3], [5, 12, -3.5]], at: ms(3400) });
hear(3500, { k: 'ph', n: 2, until: ms(6500) }, [0, 1000]);
hear(3600, { k: 'adie', is: [1, 2], w: 0, n: 'Ana', at: ms(3600) });
hear(3700, { k: 'adie', is: [3], w: 1, h: 4800, m: 5000, at: ms(3700) });
hear(3800, { k: 'fed', ns: ['Bo', 'Cy'], h: 4900, m: 5000, at: ms(3800) });
hear(4000, atk(3, 'charge', 6000, 1, 1, -2.2, [[-8, -6]]), [0, 2100, 2600, 3000]);
hear(7000, atk(4, 'cross', 9400, 0, 0, -1.9, [[-68, -22]]), [0, 1500, 2300, 2500]);
hear(9500, { k: 'mv', x: -68, z: -22, tx: -68, tz: -22, v: 0, at: ms(9500) }, [0, 4000, 6000]);
hear(16000, { k: 'cx', i: 5, m: 300, c: [[-60, -20], [-72, -30], [-75, -15]] });
hear(16100, atk(5, 'reckon', 38000, -68, -22, 0, []), [0, 10000]);
hear(16200, { k: 'cxh', i: 5, h: [250, 300] });
hear(16300, { k: 'cxh', i: 9, h: [1] });
hear(16400, { k: 'cxb', i: 5, c: 1, n: 'Ana', at: ms(16400) });
hear(16500, { k: 'stun', until: ms(24500), at: ms(16500) }, [0]);
hear(17000, { k: 'vgw', e: 2, s: 0, w: 1, x: 3, at: ms(17000) });
hear(17100, { k: 'vgw', e: 1, s: 1, w: 2, at: ms(17100) });
hear(17200, { k: 'tithe', c: 123456, at: ms(17200), r: 't1.abc' });
hear(25000, atk(6, 'wheel', 27200, -68, -22, 0.3, []), [0, 2000, 4000, 8300]);
hear(26000, atk(7, 'chains', 29000, -68, -22, 1, [[-60, -21]], { pk: ['peerAAAA'] }), [0, 2000]);
hear(26500, atk(8, 'unmake', 29500, -68, -22, 1, [[-70, -25]]), [0, 3100]);
hear(27000, { k: 'no', m: 'the court is full' });
hear(27100, { k: 'cf', at: ms(27100), top: ['Ana'], n: 3, d: 99, c: 1 });
hear(27200, { k: 'fell', at: ms(27200), top: ['Zed'], n: 9, d: 99 });
hear(27300, { k: 'bd' });
hear(30000, { k: 'wrath', at: ms(30000) }, [0]);
hear(31000, { k: 'fell', at: ms(31000), top: ['Ana', 'Bo'], n: 3 }, [0]);
hear(31100, { k: 'fell', at: ms(31000), top: ['Ana', 'Bo'], n: 3, dm: [{ n: 'Ana', l: 20, d: 3000, x: 100, h: 40, b: 200, f: 0 }] });
hear(31200, { k: 'fell', at: ms(31000), top: ['Ana'], n: 3, d: 77 });
hear(32000, { k: 'go', d: 100, c: 2 }, [0]);
hear(32100, { k: 'hp', h: 1, m: 5 });

// ── a Dire Breach in storm: the Sundering's halves, the Vanguard's stages ──
const fl = { x: -68, z: -22, yw: 0.5, mv: null, atk: null, sh: 0, ct: 1, su: 0 };
hear(40000, st({ d: 101, b: 'warden', md: ['storm'], pt: ['vanguard', 'sunder'], h: 3000, m: 6000, xa: [ms(39000)], vg: [1, 2],
  sd: { two: 1, m: 3000, h: [1500, 1500], kn: [0, 0], lo: [0, 0], rj: 0, fl } }), [0, 900]);
hear(40100, { k: 'mv', x: -68, z: -22, tx: -60, tz: -30, v: 2.5, at: ms(40100), b: 1 }, [0, 2000]);
hear(40200, { k: 'atk', i: 11, a: ATTACKS.slam.id, at: ms(42000), x: -64, z: -25, yw: 1.25, tg: [], b: 1 }, [0, 1700, 1900]);
hear(40300, { k: 'ph', n: 2, until: ms(43000), b: 1 }, [0]);
hear(40400, atk(12, 'cross', 43000, 0, 0, -1.9, [[-74, -94]]), [0, 3000]);
hear(40500, { k: 'sdh', h: [1200, 900], m: 3000 });
hear(40600, { k: 'kn', b: 1, at: ms(40600) }, [0]);
hear(40700, { k: 'kn', b: 0, at: ms(40700) }, [0]);
hear(41000, { k: 'kr', b: 1, h: 400, at: ms(41000) });
hear(41100, { k: 'kr', b: 0, h: 500, at: ms(41100) });
hear(41200, { k: 'atk', i: 13, a: ATTACKS.cleave.id, at: ms(43000), x: -60, z: -30, yw: 0.2, tg: [[-58, -31]], b: 1 }, [0, 1000]);
hear(41300, atk(14, 'wrath', 47000, 0, 0, 0, []), [0, 3000]);
hear(41400, { k: 'vgw', e: 3, s: 1, w: 0, x: 2, at: ms(41400) });
hear(41500, { k: 'rj', at: ms(41500) }, [0]);
hear(42000, st({ d: 101, b: 'warden', md: ['storm'], pt: ['vanguard', 'sunder'], h: 2900, m: 6000, xa: [ms(39000), null, ms(41400)], vg: [2, 0], su: ms(44000),
  sd: { two: 0, m: 3000, h: [1000, 1000], kn: [ms(41900), 0], lo: [1, 0], rj: 0, fl: { ...fl, atk: { i: 15, a: ATTACKS.leap.id, at: ms(43500), x: -68, z: -22, yw: 0, tg: [[-62, -18]] } } } }), [0, 800, 1600]);

// ── the Captive's night: his gaolers, his chains, his freeing and the Reckoning his ward takes ──
hear(50000, st({ d: 102, b: 'warden', pt: ['captive'], cp: [ms(49000), 2, 0, 0, 0], lg: [
  [21, HOST.gaoler, 90, 90, 64, -6, 0, 0, 0, 0, 0, 0, 0],
  [22, HOST.gaoler, 90, 90, 75, -14, 0, 0, 0, 0, ms(50800), 74, -13],
], xa: [ms(30000), ms(31000), null, null, null, ms(48000)] }), [0, 500, 900]);
hear(50100, { k: 'adie', is: [21], w: 0, n: 'Ana', at: ms(50100) }, [0]);
hear(50200, { k: 'cpf', at: ms(50200) });
hear(50300, { k: 'cpf', at: ms(50900) });
hear(50400, { k: 'cpw', i: 31, at: ms(50400) });
hear(50500, atk(31, 'reckon', 72500, 0, 0, 0, []), [0, 10000, 22100]);
hear(50600, st({ d: 102, b: 'warden', pt: ['captive'], cp: [ms(49000), 2, ms(50200), 31, ms(72500)], lg: [], h: 4000 }), [0]);

mkdirSync(OUT, { recursive: true });
writeFileSync(join(OUT, 'gate.json'), JSON.stringify({ T, markAt: [[0, [1.5, 2.5]]], steps }));
console.log(`net9gate: ${steps.length} words, ${steps.reduce((n, s) => n + s.floors.length, 0)} floors`);
