// The page's one door to a realm act (src/systems/realmActs.js). With no home the act's rule runs at once.
// Through a home the server answers first: on its yes the rule runs for the page's own fields and the server's fields
// land as it answered them; on its no the line is the rule's refusal, the server's words, or a short line of its own.
// One act waits at a time, and one whose answer timed out holds the next until its late answer. A late answer goes to
// the window that asked, or is said on the HUD's line, as is one whose window has closed.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKILLS, SKILL_NAMES, levelUpSkillSum } from '../../src/systems/skills.js';
import { PATHS } from '../../src/systems/arcanePaths.js';
import { ACT_RULES } from '../../src/systems/realmActRules.js';
import { ACT_KINDS } from '../../src/net/realm/actKinds.js';
import { doAct, setActHome, actWaiting, actSettle, ACT_REFUSALS } from '../../src/systems/realmActs.js';
import { registerPresenter, _resetNotifyForTests } from '../../src/systems/notify.js';

const WARDEN = PATHS.find((p) => p.id === 'warden');
const [ALT, RES] = WARDEN.schools;
const LB = SKILLS.LongBlade;
const flush = async (n = 8) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };
/** A promise's answer, or 'pending' while it has not settled a few turns on: a test then fails where it would hang. */
const settled = (/** @type {Promise<any>} */ p) => Promise.race([p, flush(48).then(() => 'pending')]);

/** An online character with the Warden's two schools in its class: `mastered` mastered, Long Blade at 100. */
function hero({ mastered = [] } = {}) {
  const skills = Array(35).fill(30);
  skills[LB] = 100;
  return {
    _online: true,
    career: { primarySkills: [LB, ALT, RES], majorSkills: [], minorSkills: [] },
    skills, skillUses: Array(35).fill(5), masteredSkills: [...mastered], arcanePath: null, martialPath: null,
  };
}

/** A home's session as realmHome.js's: each act answered with `answer(k, a)` through the page's `settle`, or held
 *  until `release()`. `settles` keeps each act's settle, so a test can hand it a late answer. */
function fakeHome(answer = (/** @type {string} */ _k, /** @type {any} */ _a) => /** @type {any} */ ({ ok: true, set: {} })) {
  /** @type {Array<{ k: string, a: any }>} */
  const asked = [];
  /** @type {Array<() => void>} */
  const held = [];
  /** @type {Array<(r: any, late: boolean) => any>} */
  const settles = [];
  const home = {
    lost: /** @type {string | null} */ (null),
    asked,
    settles,
    hold: false,
    release: () => { for (const go of held.splice(0)) go(); },
    act(/** @type {string} */ k, /** @type {any} */ a, settle = (/** @type {any} */ r, /** @type {boolean} */ _late) => r) {
      asked.push({ k, a });
      settles.push(settle);
      if (!home.hold) return Promise.resolve(settle(answer(k, a), false));
      return new Promise((resolve) => { held.push(() => resolve(settle(answer(k, a), false))); });
    },
  };
  return home;
}

/** The HUD's line as a host takes it, for one test: what it was told. */
function hud() {
  _resetNotifyForTests();
  /** @type {string[]} */
  const said = [];
  registerPresenter({ hudText: (/** @type {string} */ line) => { said.push(line); return true; } });
  return said;
}

test('every act the judge knows has its refusal on the page, so none is asked of the home that the rule would refuse', () => {
  assert.deepEqual(Object.keys(ACT_REFUSALS).sort(), Object.keys(ACT_RULES).sort());
  assert.deepEqual(Object.keys(ACT_REFUSALS).sort(), Object.keys(ACT_KINDS).sort());
});

test('with no home the rule runs at once: the mastery and the fold before the answer', async () => {
  setActHome(null);
  const e = hero();
  const p = doAct(e, 'master', { id: LB });
  assert.deepEqual([e.masteredSkills, e.skillUses[LB]], [[LB], 0], 'the rule ran in the ask itself');
  assert.ok(e._mods, 'the mods folded');
  assert.deepEqual(await p, { ok: true, text: `${SKILL_NAMES[LB]} mastered: it can now pass 100.` });
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Already mastered.' });
  assert.deepEqual(await doAct(e, 'fly', {}), { ok: false, text: 'The realm refused this change. Try again later.' });
  const away = fakeHome();
  away.lost = 'left';
  setActHome(away);
  assert.equal((await doAct(hero({ mastered: [ALT, RES] }), 'arcanePath', { id: 'warden' })).ok, true);
  assert.deepEqual(away.asked, [], 'a session that ended is no home');
});

test("through a home the server answers first; on its yes the rule runs here too and the server's fields land", async () => {
  const home = fakeHome((k, a) => ({ ok: true, set: { masteredSkills: [a.id] } }));
  setActHome(home);
  const e = hero();
  home.hold = true;
  const p = doAct(e, 'master', { id: LB });
  await flush();
  assert.deepEqual([e.masteredSkills, e.skillUses[LB], e._mods], [[], 5, undefined], 'nothing moves before the server says yes');
  home.release();
  assert.deepEqual(await p, { ok: true, text: `${SKILL_NAMES[LB]} mastered: it can now pass 100.` });
  assert.deepEqual(home.asked, [{ k: 'master', a: { id: LB } }]);
  assert.deepEqual([e.masteredSkills, e.skillUses[LB]], [[LB], 0], "the server's mastery, and the page's own practice dropped");
  assert.ok(e._mods, 'the mods folded');
  home.hold = false;
  const w = hero({ mastered: [ALT, RES] });
  const sent = fakeHome(() => ({ ok: true, set: { arcanePath: 'warden', pathPrompted: true } }));
  setActHome(sent);
  assert.deepEqual(await doAct(w, 'arcanePath', { id: 'warden' }), { ok: true, text: 'Specialization chosen: Warden.' });
  assert.deepEqual([w.arcanePath, w.pathPrompted], ['warden', true]);
});

test("the server's yes over a rule that now refuses: its fields still land, the divergence is logged, and the line says only part of it applied, never that it is done (mutants: Done. said)", async () => {
  const e = hero({ mastered: [ALT, RES] });
  setActHome(fakeHome(() => { e.arcanePath = 'riftwalker'; return { ok: true, set: { arcanePath: 'warden' } }; }));
  /** @type {string[]} */
  const warned = [];
  const warn = console.warn;
  console.warn = (...w) => { warned.push(w.join(' ')); };
  try {
    assert.deepEqual(await doAct(e, 'arcanePath', { id: 'warden' }), { ok: true, text: 'The realm made this change, but part of it could not be applied.' });
  } finally { console.warn = warn; }
  assert.equal(e.arcanePath, 'warden', "the server's fields are the truth");
  assert.equal(warned.length, 1);
  assert.match(warned[0], /arcanePath/);
  setActHome(null);
});

test("the page's half throwing at the answer: the server's yes still lands and says it only partly applied; its no keeps the realm's line, and neither reads as a realm away (mutants: the rule's throw, the refusal's throw)", async () => {
  /** A sheet the rules cannot read once the act is asked (its skills throw), as a page torn mid-act would be. */
  const torn = (/** @type {any} */ e) => Object.defineProperty(e, 'skills', { get() { throw new Error('torn sheet'); }, configurable: true });
  const warn = console.warn;
  console.warn = () => {};
  try {
    const e = hero();
    setActHome(fakeHome(() => { torn(e); return { ok: true, set: { masteredSkills: [LB] } }; }));
    assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: true, text: 'The realm made this change, but part of it could not be applied.' });
    assert.deepEqual(e.masteredSkills, [LB], "the server's fields landed");
    const no = hero();
    setActHome(fakeHome(() => { torn(no); return { ok: false, why: 'nope' }; }));
    assert.deepEqual(await doAct(no, 'master', { id: LB }), { ok: false, text: 'The realm refused this change. Try again later.' });
  } finally { console.warn = warn; }
  setActHome(null);
});

test("a refusal says the rule's own words first, then the server's, then a short line of the page's", async () => {
  const e = hero();
  const never = fakeHome();
  setActHome(never);
  assert.deepEqual(await doAct(e, 'arcanePath', { id: 'warden' }), { ok: false, text: `Master ${SKILL_NAMES[ALT]} and ${SKILL_NAMES[RES]} first.` });
  assert.deepEqual(never.asked, [], 'what the rule refuses is never asked');
  /** @type {any} */
  let why = 'Master Skills is off.';
  setActHome(fakeHome(() => ({ ok: false, why })));
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Master Skills is off.' });
  // the home's short answers say the act was not kept: the away words, never a refusal
  for (why of ['hello', 'shape', 'held', 'leaving', 'busy', 'judge', 'error', 'save', 'size', 'unkept', 'offline']) {
    assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'The realm did not answer. Try again in a moment.' }, why);
  }
  why = 'unanswered';
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Wait for the realm to answer your last change.' }, 'one ahead of it has no answer yet');
  // a judge that holds no chapter sheet after the asks again: the page says what is missing, not the away words
  why = 'sheet';
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: "The realm has not read this hall's prices yet. Try again in a few minutes." });
  why = null;
  assert.equal((await doAct(e, 'master', { id: LB })).text, 'The realm refused this change. Try again later.');
  why = 'timeout';
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'The realm has not answered yet.' }, 'it may still land');
  assert.deepEqual([e.masteredSkills, e.skillUses[LB]], [[], 5], 'nothing moved');
  setActHome(fakeHome(() => { e.masteredSkills = [LB]; return { ok: false, why: 'busy' }; }));
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Already mastered.' }, 'the rule as things stand now');
  setActHome({ lost: null, act: () => { throw new Error('gone'); } });
  assert.deepEqual(await doAct(hero(), 'master', { id: LB }), { ok: false, text: 'The realm did not answer. Try again in a moment.' });
});

test('one act waits at a time: the same act asked again hears the first answer and is not sent twice; another is refused until it comes (mutants: the second act sent)', async () => {
  const kept = new Set();
  const home = fakeHome((k, a) => { kept.add(a.id); return { ok: true, set: { masteredSkills: [...kept] } }; });
  home.hold = true;
  setActHome(home);
  const e = hero();
  e.skills[ALT] = 100;
  assert.equal(actWaiting(), false);
  const first = doAct(e, 'master', { id: LB });
  assert.equal(actWaiting(), true, 'every act button stands down');
  const again = doAct(e, 'master', { id: LB });
  const other = doAct(e, 'master', { id: ALT });
  assert.equal(again, first);
  assert.deepEqual(await settled(other), { ok: false, text: 'Wait for the realm to answer your last change.' });
  await flush();
  assert.deepEqual(home.asked.map((x) => x.a.id), [LB], 'the other never asked');
  home.release();
  assert.equal((await first).ok, true);
  assert.equal((await again).ok, true);
  assert.equal(actWaiting(), false);
  home.hold = false;
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Already mastered.' }, 'answered: asked afresh');
  assert.equal((await doAct(e, 'master', { id: ALT })).ok, true, 'the other may go now');
  setActHome(null);
});

test("a late answer runs the page's half, pays for it, and is said on the HUD's line; until it comes every act waits, as the home may have kept it (mutants: the late answer dropped; said only on the page; the next act asked meanwhile)", async () => {
  const said = hud();
  try {
    const e = hero({ mastered: [ALT, RES] });
    e.arcanePath = 'warden';
    e.goldPieces = 300000;
    e.items = [];
    const home = fakeHome(() => ({ ok: false, why: 'timeout' }));
    setActHome(home);
    // a paid act not answered yet says to wait: asked again now, it could pay twice
    assert.deepEqual(await doAct(e, 'specReset', { family: 'arcane' }), { ok: false, text: 'The realm has not answered yet. Wait before you try again.' });
    assert.deepEqual([e.arcanePath, e.goldPieces, said], ['warden', 300000, []], 'nothing moved, nothing said yet');
    assert.equal(actWaiting(), true, 'every act button waits for the late answer');
    assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Wait for the realm to answer your last change.' });
    assert.equal(home.asked.length, 1, 'and nothing more is asked');
    home.lost = 'left';
    assert.equal(actWaiting(), false, 'a session that ended answers nothing more');
    home.lost = null;
    // the home's numbered change for the gold came first, and the session placed it
    e.goldPieces -= 200000;
    home.ca = 1;
    const out = home.settles[0]({ ok: true, set: { arcanePath: null, pathPrompted: true }, own: { n: 1, c: -200000 } }, true);
    assert.deepEqual(out, { ok: true, text: 'Warden is reset.' });
    assert.deepEqual([e.arcanePath, e.goldPieces], [null, 100000], 'the late answer paid');
    assert.deepEqual(said, ['Warden is reset.']);
    assert.equal(actWaiting(), false, 'answered: the buttons stand again');
    assert.equal((await doAct(e, 'master', { id: LB })).ok, false, 'asked again');
    assert.equal(home.asked.length, 2);
  } finally { _resetNotifyForTests(); setActHome(null); }
});

test("an answer that comes once the window that asked has closed is said on the HUD's line; one whose window stands is not (mutants: the closed window's answer dropped)", async () => {
  const said = hud();
  try {
    const home = fakeHome((k, a) => ({ ok: true, set: { masteredSkills: [a.id] } }));
    home.hold = true;
    setActHome(home);
    let open = true;
    const p = doAct(hero(), 'master', { id: LB }, { shown: () => open });
    open = false;
    home.release();
    assert.equal((await p).ok, true);
    assert.deepEqual(said, [`${SKILL_NAMES[LB]} mastered: it can now pass 100.`]);
    said.length = 0;
    home.hold = false;
    assert.equal((await doAct(hero(), 'master', { id: LB }, { shown: () => true })).ok, true);
    assert.deepEqual(said, [], 'the window says it');
    const settle = actSettle(hero(), 'master', { id: LB }, () => true);
    assert.deepEqual(settle({ ok: false, why: 'busy' }, true), { ok: false, text: 'The realm did not answer. Try again in a moment.' });
    assert.deepEqual(said, ['The realm did not answer. Try again in a moment.'], 'a late answer with no window to take it is said there');
  } finally { _resetNotifyForTests(); setActHome(null); }
});

test("a late answer goes to the window that asked: one that shows it keeps it off the HUD's line, and one that cannot, or throws, leaves it there (mutants: the window's answer ignored; the window never told)", async () => {
  const said = hud();
  const warn = console.warn;
  console.warn = () => {};
  try {
    const away = 'The realm did not answer. Try again in a moment.';
    /** @type {any[]} */
    const shown = [];
    const late = (/** @type {(out: any) => any} */ onLate) => actSettle(hero(), 'master', { id: LB }, () => true, onLate);
    assert.deepEqual(late((out) => { shown.push(out); return true; })({ ok: false, why: 'busy' }, true), { ok: false, text: away });
    assert.deepEqual([shown, said], [[{ ok: false, text: away }], []], 'the window shows it');
    late((out) => { shown.push(out); return false; })({ ok: false, why: 'busy' }, true);
    assert.deepEqual([shown.length, said], [2, [away]], 'a window gone since');
    late(() => 'yes')({ ok: false, why: 'busy' }, true);
    assert.deepEqual(said, [away, away], 'only a plain true keeps it');
    late(() => { throw new Error('torn window'); })({ ok: false, why: 'busy' }, true);
    assert.deepEqual(said, [away, away, away], 'a window that throws');
    late((out) => { shown.push(out); return true; })({ ok: false, why: 'busy' }, false);
    assert.equal(shown.length, 2, 'an answer on time is the ask\'s own');
  } finally { console.warn = warn; _resetNotifyForTests(); setActHome(null); }
});

test('the level-up and Oghma acts: what their rules refuse is said on the page and never asked of the home', async () => {
  const home = fakeHome();
  setActHome(home);
  const e = { ...hero(), career: { primarySkills: [LB, ALT, RES], majorSkills: [SKILLS.Axe, SKILLS.Dodging], minorSkills: [SKILLS.Medical], hitPointsPerLevel: 12 }, level: 1, items: [], stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 } };
  e.startingLevelUpSkillSum = e.currentLevelUpSkillSum = levelUpSkillSum(e);
  assert.deepEqual(await doAct(e, 'levelUp', { s: [5, 0, 0, 0, 0, 0, 0, 0] }), { ok: false, text: 'No level is owed yet.' });
  assert.deepEqual(await doAct(e, 'oghma', { s: [5, 5, 5, 5, 5, 5, 0, 0] }), { ok: false, text: 'You do not carry the Oghma Infinium.' });
  e.startingLevelUpSkillSum -= 20;
  assert.deepEqual(await doAct(e, 'levelUp', { s: [4, 0, 0, 0, 0, 0, 0, 0], to: 2 }), { ok: false, text: 'Spend all your points first.' });
  e.career.hitPointsPerLevel = 40;
  assert.deepEqual(await doAct(e, 'levelUp', { s: [5, 0, 0, 0, 0, 0, 0, 0], to: 2 }), { ok: false, text: 'Your class does not follow the class rules, so it cannot level up.' });
  assert.deepEqual(home.asked, []);
  setActHome(null);
});

// a mutant that sends the second deposit leaves it held for good: the limit fails the test instead of stalling it
test("a paid act carries an id of its own: asked twice alike, the second is never the first's answer, and its gold is the home's change alone (mutants: dedupe a money kind by its arguments)", { timeout: 10_000 }, async () => {
  try {
    const home = fakeHome(() => ({ ok: true, set: {}, own: { n: 1, c: -50 } }));
    home.hold = true;
    home.ca = 0;
    setActHome(home);
    const e = { _online: true, goldPieces: 100, items: [], bankAccounts: [] };
    let ran = 0;
    const half = () => { ran++; e.goldPieces -= 50; return 'paid'; };
    const p1 = doAct(e, 'deposit', { r: 64, g: 50 }, { half });
    const p2 = doAct(e, 'deposit', { r: 64, g: 50 }, { half });
    assert.notEqual(p1, p2, 'a second deposit alike is no double press of the first');
    assert.deepEqual(await p2, { ok: false, text: 'Wait for the realm to answer your last change.' });
    assert.equal(home.asked.length, 1);
    assert.match(home.asked[0].a.i, /^[0-9a-f]{16}$/);
    e.goldPieces -= 50;   // the home's numbered change, placed by the session as it came
    home.ca = 1;
    home.release();
    assert.deepEqual(await p1, { ok: true, text: '', half: 'paid' });
    assert.deepEqual([ran, e.goldPieces], [1, 50], "the window's half ran once, and only the home's change moved the gold");
    home.hold = false;
    const p3 = doAct(e, 'deposit', { r: 64, g: 50 }, { half });
    assert.notEqual(home.asked.at(-1)?.a.i, home.asked[0].a.i, 'each ask its own id');
    await p3;
  } finally { setActHome(null); }
});
