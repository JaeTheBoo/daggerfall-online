// A pocket the home rolls where it holds every skill (`skills:server`) and the game server rolls none of it
// (server/src/homePocket.js, src/net/realm/pocketLaw.js): a person met where the game server's socket is not open or
// the room is not its, and a foe of the page's own it does not hold. The home rolls on the save's own Pickpocket and
// level, tallies the use, pays the coin into the copy, and keeps a person's failed pocket as a crime where it holds
// the law; the page's own `pick` claim stays refused. Over the real home, vault and account service, its socket faked.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { pocketAsked, POCKET_MARKS_MAX } from '../../server/src/homePocket.js';
import { pocketChance, pocketRolled, pocketFrameOk, readPocketAnswer } from '../../src/net/realm/pocketLaw.js';
import { calculatePickpocketingChance } from '../../src/combat/formulas.js';
import { SKILLS } from '../../src/systems/skills.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { standHome } from '../homeHarness.mjs';

const STREET = 'world:200,300';
const HOUSE = 'interior:m4242.7';
/** Dice that answer `seq` in turn, then the last of it. */
const dice = (/** @type {number[]} */ seq) => {
  let n = 0;
  return () => seq[Math.min(n++, seq.length - 1)];
};
const PINCH_4 = [0, 0.99, 0.5];
const NOTHING = [0, 0];
const FAIL = [0.99];

/** A home under `mode` with claims `on`, its character of Pickpocket `pp` seated at `seat`. */
async function homeAt(/** @type {string} */ mode, /** @type {string} */ seat, pp = 40) {
  const skills = Array.from({ length: 35 }, () => 20);
  skills[SKILLS.Pickpocket] = pp;
  const A = await standHome('on', { items: [], goldPieces: 100, skills, level: 5 });
  A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  await A.home._seat(seat, true);
  /** A pocket asked with the home's dice at `seq`. */
  const pocket = async (/** @type {any} */ m, /** @type {number[]} */ seq = PINCH_4) => {
    await pocketAsked(A.home, A.ws, { t: 'pocket', ...m }, { rolls: dice(seq) });
    return A.ws.last('pocketed');
  };
  const told = (/** @type {string} */ f) => A.ws.frames.filter((x) => x.t === 'own' && x[f] !== undefined).map((x) => x[f]);
  return { ...A, pocket, told };
}
const clean = () => {
  holdAllSkills(false);
  holdGroups([]);
};

test("the home's roll is the game's: the chance FormulaHelper gives, then a third of a hundred for nothing, else one to six (mutants: the level's term; the clamp; the nothing arm)", () => {
  for (const pp of [0, 3, 40, 99, 150]) for (const lv of [null, 1, 5, 30]) for (const level of [1, 5, 40]) assert.equal(pocketChance(pp, level, lv), calculatePickpocketingChance(pp, level, lv), `${pp} ${level} ${lv}`);
  assert.deepEqual(pocketRolled(40, 5, null, dice([0.39, 0.33, 0])), { ok: true, g: 1 });
  assert.deepEqual(pocketRolled(40, 5, null, dice([0.4])), { ok: false, g: 0 });
  assert.deepEqual(pocketRolled(40, 5, null, dice([0, 0.32])), { ok: true, g: 0 });
  assert.deepEqual(pocketRolled(40, 5, null, dice([0, 0.5, 0.999])), { ok: true, g: 6 });
  assert.deepEqual(pocketRolled(40, 5, 1, dice([0.59, 0.5, 0])), { ok: true, g: 1 }, 'a foe four levels under: 60');
});

test('the frame: a mark of the deed law, a foe level of 1..100 or none; the answer read back (mutants: the mark not held; the level not held)', () => {
  assert.equal(pocketFrameOk({ m: 'p12.3' }), true);
  assert.equal(pocketFrameOk({ m: 'p.1', lv: 100 }), true);
  for (const bad of [{}, { m: '' }, { m: 'a b' }, { m: 'x'.repeat(97) }, { m: 'p', lv: 0 }, { m: 'p', lv: 101 }, { m: 'p', lv: 2.5 }, null]) assert.equal(pocketFrameOk(bad), false, JSON.stringify(bad));
  assert.deepEqual(readPocketAnswer({ t: 'pocketed', q: 3, ok: true, got: true, g: 4 }), { q: 3, ok: true, got: true, g: 4 });
  assert.equal(readPocketAnswer({ t: 'pocketed', q: 3, ok: true, got: true, g: 7 })?.ok, false);
  assert.deepEqual(readPocketAnswer({ t: 'pocketed', q: 3, ok: false, why: 'again' }), { q: 3, ok: false, why: 'again' });
});

test("honest: a person's pocket and a foe's are the home's roll, the coin paid into the copy and the use counted (mutants: the coin not paid; the use not tallied; tallied only on a success)", async (t) => {
  t.after(clean);
  const A = await homeAt('skills:server', STREET);
  const pc = A.home.held.owned.pc ?? 0;
  assert.deepEqual(await A.pocket({ q: 0, m: 'p.0' }, FAIL), { t: 'pocketed', q: 0, ok: true, got: false, g: 0 });
  assert.ok(A.told('u').some((u) => u[SKILLS.Pickpocket] > 0), `a failed attempt tallies Pickpocket: ${JSON.stringify(A.told('u'))}`);
  assert.deepEqual(await A.pocket({ q: 1, m: 'p7.1' }), { t: 'pocketed', q: 1, ok: true, got: true, g: 4 });
  assert.equal(A.home.held.owned.pc, pc + 4);
  assert.deepEqual(A.told('c'), [4]);
  assert.deepEqual(await A.pocket({ q: 2, m: 'p.2', lv: 3 }, NOTHING), { t: 'pocketed', q: 2, ok: true, got: true, g: 0 });
  assert.deepEqual(await A.pocket({ q: 3, m: 'p.3', lv: 9 }, FAIL), { t: 'pocketed', q: 3, ok: true, got: false, g: 0 });
  assert.equal(A.home.held.owned.pc, pc + 4, 'nothing and a failure pay nothing');
});

test("honest: where the home holds the law a person's failed pocket is Pickpocketing kept with the town; a foe's is none (mutants: the crime not kept; a foe's kept)", async (t) => {
  t.after(clean);
  const A = await homeAt('skills:server,law:server', HOUSE);
  await A.pocket({ q: 1, m: 'p.9', lv: 4 }, FAIL);
  assert.equal(lawOf(A.home.held), null, "a foe's pocket turns the foe");
  await A.pocket({ q: 2, m: 'p.10' }, FAIL);
  assert.deepEqual([lawOf(A.home.held)?.c, lawOf(A.home.held)?.s], [CRIMES.Pickpocketing, HOUSE]);
});

test('cheats: a pocket tried again, of a bad shape, with no seat, or where the home does not hold the skills, rolls nothing; a pick the page claims is refused (mutants: a mark tried twice; the setting not read; no seat asked)', async (t) => {
  t.after(clean);
  const A = await homeAt('skills:server', STREET);
  await A.pocket({ q: 1, m: 'p.1' });
  const pc = A.home.held.owned.pc;
  assert.equal((await A.pocket({ q: 2, m: 'p.1' })).why, 'again');
  assert.equal((await A.pocket({ q: 3, m: 'p.4', lv: 0 })).why, 'shape');
  assert.equal(A.home.held.owned.pc, pc);
  await A.send({ t: 'gain', q: 9, cs: [{ i: '00000000000000a1', k: 'pick', c: 6 }] });
  assert.deepEqual(A.ws.last('gained')?.rs?.map((/** @type {any} */ r) => r.c), [0], 'the page\'s own pocket coin');
  assert.ok(POCKET_MARKS_MAX >= 1024);

  const B = await homeAt('', STREET);
  assert.equal((await B.pocket({ q: 1, m: 'p.1' })).why, 'off', 'the page counts the skills: it rolls its own');
  t.after(clean);
  const C = await homeAt('skills:server', STREET);
  C.home.held.owned.rooms = [];
  assert.equal((await C.pocket({ q: 1, m: 'p.1' })).why, 'seat');
});
