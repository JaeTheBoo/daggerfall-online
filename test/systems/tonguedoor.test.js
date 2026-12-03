// A held foe's first meeting where the home holds every skill (src/systems/tongueDoor.js): the page tells the game
// server, shows its roll, and rolls nothing itself; under the five, or with no held foe, it rolls as before. The
// server's side (game-server/src/seatDeeds.js heldTongue) rolls once a body and character, only for a foe whose brain
// is its page's, and only within a foe's sight.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { tryLanguagePacification } from '../../src/scenes/hostCombat.js';
import { calculateEnemyPacification, enemyLanguageSkill } from '../../src/combat/formulas.js';
import { SKILLS } from '../../src/systems/skills.js';
import { setTongueHeld } from '../../src/systems/tongueDoor.js';
import { setDeedDoor, deedHeard } from '../../src/systems/deedDoor.js';
import { setPracticeHome } from '../../src/systems/practiceDoor.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { readGsDeed, readGsTongueAnswer, DEED_SKILL_SLOTS } from '../../src/net/gsDeedLaw.js';
import { SKILL_COUNT } from '../../src/systems/skills.js';
import { heldTongue, TONGUE_REACH_M } from '../../game-server/src/seatDeeds.js';
import { SIGHT_RADIUS } from '../../src/characters/enemy/enemyMotor.js';

const orc = () => ({ ai: { justEncountered: true, isHostile: true }, entity: { isClass: false, careerIndex: 7 }, mobileType: 7, _gs: 12 });
const player = () => ({ isPlayer: true, level: 10, skills: new Array(35).fill(100), skillUses: new Array(35).fill(0), stats: { personality: 100 } });
const deps = (lines) => ({ enemyLanguageSkill, calculateEnemyPacification, say: (/** @type {string} */ l) => lines.push(l) });

test('tongue door: under skills:server a held orc\'s meeting goes to the server and shows its roll; under the five the page rolls and tallies (mutants: the door always false; the answer\'s calm dropped)', async (t) => {
  /** @type {any[]} */
  const sent = [];
  t.after(() => {
    setTongueHeld(null);
    setDeedDoor(null);
    setPracticeHome(false);
    holdAllSkills(false);
  });
  setPracticeHome(true);
  setDeedDoor({ live: () => true, send: (f) => (sent.push(f), true) });
  const f = orc();
  setTongueHeld((ai) => (ai === f.ai ? f : null));
  holdAllSkills(true);
  const me = player();
  const lines = [];
  const r = tryLanguagePacification(f.ai, f.entity, f.mobileType, me, deps(lines));
  assert.deepEqual(r, { pacified: false, lang: SKILLS.Orcish, served: true });
  assert.deepEqual(sent, [{ t: 'deed', k: 'tg', q: sent[0]?.q, i: 12, xs: 1 }], 'the meeting was told');
  assert.equal(f.ai.isHostile, true, 'and the page rolled nothing yet');
  assert.equal(me.skillUses[SKILLS.Orcish], 0, 'nor tallied');
  assert.equal(deedHeard({ t: 'deed', k: 'tg', q: sent[0].q, ok: 1, s: SKILLS.Orcish }), true);
  await new Promise((r2) => setImmediate(r2));
  assert.equal(f.ai.isHostile, false, 'the server\'s calm is shown');
  assert.equal(lines.length, 1);
  // under the five the page's own roll stands, as before: a sure roll at 100 calms it and tallies three
  holdAllSkills(false);
  const g = orc();
  setTongueHeld((ai) => (ai === g.ai ? g : null));
  const mine = tryLanguagePacification(g.ai, g.entity, g.mobileType, me, deps([]));
  assert.equal(mine?.served, undefined, 'the page rolled itself');
  assert.equal(sent.length, 1, 'and told nothing');
  // and a foe the server does not hold is the page's under either
  holdAllSkills(true);
  const h = orc();
  setTongueHeld(() => null);
  assert.equal(tryLanguagePacification(h.ai, h.entity, h.mobileType, me, deps([]))?.served, undefined);
});

test('tongue law: the frame and its answer read their shape; the answer\'s skill slots are skills.js\'s', () => {
  assert.equal(DEED_SKILL_SLOTS, SKILL_COUNT);
  assert.deepEqual(readGsDeed({ k: 'tg', q: 3, i: 7, xs: 1 }), { k: 'tg', q: 3, i: 7, xs: true });
  assert.equal(readGsDeed({ k: 'tg', q: 3 }), null, 'a meeting names its foe');
  assert.equal(readGsDeed({ k: 'tg', q: 3, i: -1 }), null);
  assert.deepEqual(readGsTongueAnswer({ t: 'deed', k: 'tg', q: 3, ok: 1, s: 4 }), { q: 3, ok: true, s: 4, no: false });
  assert.deepEqual(readGsTongueAnswer({ t: 'deed', k: 'tg', q: 3, ok: 0, no: 1 }), { q: 3, ok: false, s: -1, no: true });
  assert.equal(readGsTongueAnswer({ t: 'deed', k: 'tg', q: 3, ok: 1, s: 35 }), null);
  assert.equal(readGsTongueAnswer({ t: 'deed', k: 'pp', q: 3, ok: 1, g: 2 }), null, 'a pocket\'s answer is not a meeting\'s');
});

test('heldTongue: a held foe within its sight is rolled once a character; past its sight, a server-brained foe and a calm one are no roll (mutants: the reach dropped; f.led unread)', () => {
  assert.ok(TONGUE_REACH_M >= SIGHT_RADIUS && TONGUE_REACH_M - SIGHT_RADIUS <= 10, 'a foe\'s sight, with slack');
  const lines = [];
  const seat = { account: 'a', ci: 'r1', sheet: { skills: new Array(35).fill(50), stats: { personality: 50 } }, shadow: { motor: { pos: [0, 0, 0] } }, log: (/** @type {string} */ l) => lines.push(l), events: null };
  const foe = (/** @type {number} */ x, led = true) => ({ led, dead: false, t: 7, ai: { feet: [x, 0, 0], isHostile: true }, entity: { isClass: false, careerIndex: 7 } });
  const room = (/** @type {any} */ f) => ({ foes: { rest: new Map([[1, f]]), foes: [], rolls: () => 0.5 } });
  const near = foe(30);
  const r = room(near);
  const got = heldTongue(r, seat, { i: 1, xs: true });
  assert.equal(got?.lang, SKILLS.Orcish, 'rolled');
  assert.equal(heldTongue(r, seat, { i: 1, xs: true }), null, 'once');
  assert.equal(heldTongue(room(foe(TONGUE_REACH_M + 1)), seat, { i: 1, xs: true }), null, 'past its sight');
  assert.equal(heldTongue(room(foe(5, false)), seat, { i: 1, xs: true }), null, 'a brain of the server\'s own');
  const calm = foe(5);
  calm.ai.isHostile = false;
  assert.equal(heldTongue(room(calm), seat, { i: 1, xs: true }), null, 'a calm foe');
  assert.equal(heldTongue(room(foe(5)), { ...seat, stock: true }, { i: 1, xs: true }), null, 'a seat on the stock sheet holds no language');
});
