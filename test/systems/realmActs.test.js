// The page's one door to a realm act (src/systems/realmActs.js). With no home the act's rule runs at once.
// Through a home the server answers first: on its yes the rule runs for the page's own fields and the server's fields
// land as it answered them; on its no the line is the rule's refusal, the server's words, or a short line of its own.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKILLS, SKILL_NAMES, levelUpSkillSum } from '../../src/systems/skills.js';
import { PATHS } from '../../src/systems/arcanePaths.js';
import { ACT_RULES } from '../../src/systems/realmActRules.js';
import { ACT_KINDS } from '../../src/net/realm/actKinds.js';
import { doAct, setActHome, ACT_REFUSALS } from '../../src/systems/realmActs.js';

const WARDEN = PATHS.find((p) => p.id === 'warden');
const [ALT, RES] = WARDEN.schools;
const LB = SKILLS.LongBlade;
const flush = async (n = 8) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };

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

/** A home's session that answers each act with `answer(k, a)`, or holds it until `release()`. */
function fakeHome(answer = () => ({ ok: true, set: {} })) {
  /** @type {Array<{ k: string, a: any }>} */
  const asked = [];
  /** @type {Array<() => void>} */
  const held = [];
  const home = {
    lost: /** @type {string | null} */ (null),
    asked,
    hold: false,
    release: () => { for (const go of held.splice(0)) go(); },
    act(/** @type {string} */ k, /** @type {any} */ a) {
      asked.push({ k, a });
      if (!home.hold) return Promise.resolve(answer(k, a));
      return new Promise((resolve) => { held.push(() => resolve(answer(k, a))); });
    },
  };
  return home;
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

test("the server's yes over a rule that now refuses: its fields still land, and the line says it is done", async () => {
  const e = hero({ mastered: [ALT, RES] });
  setActHome(fakeHome(() => { e.arcanePath = 'riftwalker'; return { ok: true, set: { arcanePath: 'warden' } }; }));
  assert.deepEqual(await doAct(e, 'arcanePath', { id: 'warden' }), { ok: true, text: 'Done.' });
  assert.equal(e.arcanePath, 'warden');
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
  why = 'busy';
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'The realm refused this change. Try again later.' });
  for (why of ['timeout', 'offline']) {
    assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'The realm did not answer. Try again in a moment.' });
  }
  why = null;
  assert.equal((await doAct(e, 'master', { id: LB })).text, 'The realm refused this change. Try again later.');
  assert.deepEqual([e.masteredSkills, e.skillUses[LB]], [[], 5], 'nothing moved');
  setActHome(fakeHome(() => { e.masteredSkills = [LB]; return { ok: false, why: 'busy' }; }));
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Already mastered.' }, 'the rule as things stand now');
  setActHome({ lost: null, act: () => { throw new Error('gone'); } });
  assert.deepEqual(await doAct(hero(), 'master', { id: LB }), { ok: false, text: 'The realm did not answer. Try again in a moment.' });
});

test('the same act asked again before the home answers is not sent twice, and hears the first answer', async () => {
  const kept = new Set();
  const home = fakeHome((k, a) => { kept.add(a.id); return { ok: true, set: { masteredSkills: [...kept] } }; });
  home.hold = true;
  setActHome(home);
  const e = hero();
  e.skills[ALT] = 100;
  const first = doAct(e, 'master', { id: LB });
  const again = doAct(e, 'master', { id: LB });
  const other = doAct(e, 'master', { id: ALT });
  assert.equal(again, first);
  assert.notEqual(other, first);
  await flush();
  assert.deepEqual(home.asked.map((x) => x.a.id), [LB, ALT]);
  home.release();
  assert.equal((await first).ok, true);
  assert.equal((await again).ok, true);
  home.hold = false;
  assert.deepEqual(await doAct(e, 'master', { id: LB }), { ok: false, text: 'Already mastered.' }, 'answered: asked afresh');
  setActHome(null);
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
