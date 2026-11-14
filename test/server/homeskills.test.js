// The skills a character's home holds under `ownMode` `skills:server` (server/src/homeSkills.js): every slot is the
// server's, so the game server's uses and the referees' credits fold into the save, the page's written skill, uses
// and progress never stand, each answer tells the page so (`ss`), the page tallies none of them itself, and a level is
// owed only on the server's skills. Under `page`, as before, only the five motion and Stealth slots are. Over the real
// vault and judge; the home's object state and its sockets are fakes of the runtime's calls (charhome_changes.test.js).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { askHome } from '../../server/src/characterHome.js';
import { SKILLS, tallySkill } from '../../src/systems/skills.js';
import { SERVER_SKILL_SLOTS, BASE_SKILL_SLOTS, holdAllSkills, skillsAllHeld, mergeServerFields, serverFieldsOf } from '../../src/net/realm/saveOwners.js';
import { ownModesOf, ownModeRefusal, OWN_GROUPS } from '../../src/net/realm/ownedFields.js';
import { setPracticeHome } from '../../src/systems/practiceDoor.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { createBankAccounts } from '../../src/systems/banking.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { stood, usesOf, valueOf, sheetOf, ownFrames } from '../skillHome.mjs';

const LB = SKILLS.LongBlade;
const CRIT = SKILLS.CriticalStrike;
const DES = SKILLS.Destruction;
const RUN = SKILLS.Running;

test('ownMode: `skills:server` alone holds the skills; `server` is refused for every group at once and for a group with no count of the server\'s', () => {
  const page = Object.fromEntries(OWN_GROUPS.map((g) => [g, 'page']));
  assert.deepEqual(ownModesOf('skills:server'), { ...page, skills: 'server' });
  assert.deepEqual(ownModesOf('measure,skills:server'), { ...Object.fromEntries(OWN_GROUPS.map((g) => [g, 'measure'])), skills: 'server' });
  assert.deepEqual(ownModesOf('server'), page, 'a bare server holds nothing');
  assert.deepEqual(ownModesOf('gold:server'), page);
  assert.equal(ownModeRefusal('skills:server'), null);
  assert.equal(ownModeRefusal('measure, skills:server'), null);
  for (const bad of ['server', 'gold:server', 'level:server'])
    assert.match(String(ownModeRefusal(bad)), /^ownMode's server is for skills alone/, bad);
});

test('the slots held: a live list, the five or all 35, refilled in place (mutants: the list replaced, not refilled)', () => {
  const list = SERVER_SKILL_SLOTS;
  try {
    holdAllSkills(true);
    assert.equal(SERVER_SKILL_SLOTS, list, 'the same array every reader holds');
    assert.deepEqual([skillsAllHeld(), list.length, list.includes(LB), list.includes(SKILLS.Medical)], [true, 35, true, true]);
    holdAllSkills(false);
    assert.deepEqual([skillsAllHeld(), [...list]], [false, [...BASE_SKILL_SLOTS]]);
  } finally {
    holdAllSkills(false);
  }
});

test('skills:server: the game server\'s uses of every skill fold into the save and are told; under page only the five do, as before (mutants: the uses of a page slot dropped; ss left untold)', async (t) => {
  t.after(() => holdAllSkills(false));
  for (const mode of [undefined, 'skills:server']) {
    const held = mode === 'skills:server';
    const { player, hello, ck, post } = await stood(mode);
    const a = await player('Aldric');
    const { home, ws } = await hello(a);
    assert.equal(ws.all('ready')[0].ss, held ? 1 : undefined, 'the ready says whether every slot is held');
    const base = sheetOf(ws.ready());
    const r = await post([{ ci: a.character, k: 'use', u: { [LB]: 3, [CRIT]: 3, [DES]: 2, [RUN]: 1 } }]);
    assert.equal(r.body.applied, 1);
    assert.deepEqual(home.held.owned.pend, held ? { [LB]: 3, [CRIT]: 3, [DES]: 2, [RUN]: 1 } : { [RUN]: 1 }, `${mode ?? 'page'}: what waits to fold`);
    assert.deepEqual(ownFrames(ws).at(-1).u, held ? { [LB]: 3, [CRIT]: 3, [DES]: 2, [RUN]: 1 } : { [RUN]: 1 }, 'and what the page is told');
    // the page applied the change, and its checkpoint says so
    const save = { ...base, skillUses: [...base.skillUses] };
    save.skillUses[RUN] = usesOf(base, RUN) + 1;
    if (held) for (const [i, n] of [[LB, 3], [CRIT, 3], [DES, 2]]) save.skillUses[i] = usesOf(base, i) + n;
    await ck(home, ws, 1, save, ownFrames(ws).at(-1).n);
    const kept = JSON.parse(home.held.save);
    assert.equal(usesOf(kept, LB), usesOf(base, LB) + (held ? 3 : 0), 'Long Blade rose by the server\'s count, once');
    assert.equal(usesOf(kept, DES), usesOf(base, DES) + (held ? 2 : 0));
    assert.equal(usesOf(kept, RUN), usesOf(base, RUN) + 1);
    assert.equal(ws.all('ckd').at(-1).ss, held ? 1 : undefined, 'each answer says it');
    assert.deepEqual(ws.all('ckd').at(-1).set ?? {}, {}, 'an honest page is kept against nothing');
  }
});

/** The lines `fn` logs. @param {() => Promise<unknown>} fn */
async function logged(fn) {
  const lines = [];
  const was = console.log;
  console.log = (...a) => lines.push(a.join(' '));
  try {
    await fn();
  } finally {
    console.log = was;
  }
  return lines;
}

test('skills:measure, the log mode: the page\'s skills still stand, and each use the page counted apart from the server\'s is logged (mutants: ss told under measure)', async (t) => {
  t.after(() => holdAllSkills(false));
  const { player, hello, ck, post } = await stood('skills:measure');
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  assert.equal(ws.all('ready')[0].ss, undefined, 'the page still tallies its own');
  const base = sheetOf(ws.ready());
  await post([{ ci: a.character, k: 'use', u: { [LB]: 3 } }]);
  const page = { ...base, skillUses: [...base.skillUses] };
  page.skillUses[LB] = usesOf(base, LB) + 5;
  const lines = await logged(() => ck(home, ws, 1, page, 0));
  assert.deepEqual(lines.filter((l) => l.startsWith('own:')), [`own: ${a.character} skills u${LB}: the server holds ${usesOf(base, LB) + 3}, the page ${usesOf(base, LB) + 5}`]);
  assert.equal(usesOf(JSON.parse(home.held.save), LB), usesOf(base, LB) + 5, 'and the page\'s count is kept, as under page');
});

test('skills:server: a skill, its uses and its progress the page writes never stand, and the home tells it its own; under page they did (mutants: slotsTaken over the five)', async (t) => {
  t.after(() => holdAllSkills(false));
  for (const mode of [undefined, 'skills:server']) {
    const held = mode === 'skills:server';
    const { player, hello, ck } = await stood(mode);
    const a = await player('Aldric');
    const { home, ws } = await hello(a);
    const base = sheetOf(ws.ready());
    const forged = { ...base, skills: base.skills.map(() => 200), skillUses: base.skillUses.map(() => 19_000), skillProgress: base.skills.map(() => 50) };
    await ck(home, ws, 1, forged, 0);
    const kept = JSON.parse(home.held.save);
    for (const i of [LB, DES, SKILLS.Medical, SKILLS.Etiquette, SKILLS.Mercantile])
      assert.deepEqual([valueOf(kept, i), usesOf(kept, i), kept.skillProgress?.[i] ?? 0], held ? [valueOf(base, i), usesOf(base, i), 0] : [200, 19_000, 50], `${mode ?? 'page'}: skill ${i}`);
    assert.deepEqual([valueOf(kept, RUN), usesOf(kept, RUN)], [valueOf(base, RUN), usesOf(base, RUN)], 'Running was the server\'s either way');
    const set = ws.all('ckd').at(-1).set ?? {};
    // the value is told whole, the uses as the home's own shift back
    if (held) assert.deepEqual([set.skills?.[LB], ws.all('ckd').at(-1).own?.d?.[LB]], [valueOf(base, LB), usesOf(base, LB) - 19_000], 'the page is told the home\'s');
    else assert.deepEqual([set.skills?.[LB], set.skills?.[RUN]], [200, valueOf(base, RUN)], 'the page was told its own Long Blade back, and only the five put right');
  }
});

test('skills:server: a referee\'s believed blow folds its weighed credits into the save; under page it reached only the copy (mutants: relayedUses with nothing placed)', async (t) => {
  t.after(() => holdAllSkills(false));
  for (const mode of [undefined, 'skills:server']) {
    const held = mode === 'skills:server';
    const { env, player, hello } = await stood(mode);
    const a = await player('Aldric');
    const { home, ws } = await hello(a);
    const r = await askHome(env, a.character, { t: 'rel', evs: [{ ci: a.character, k: 'use', u: { [LB]: 1, [CRIT]: 1 }, r: 1, m: Date.now(), c: [[LB, 5]] }] });
    assert.equal(r?.applied, 1, JSON.stringify(r));
    assert.ok(home.held.owned.own.skills.uses[LB] > 0, 'the copy counted it either way');
    assert.deepEqual(home.held.owned.pend, held ? { [LB]: 1, [CRIT]: 1 } : {}, `${mode ?? 'page'}: what folds`);
    assert.equal(ownFrames(ws).length, held ? 1 : 0, 'and the page is told it');
  }
});

test('skills:server: the page tallies no skill it does not practise for its home, and still tallies one it does (mutants: serverCounts always false)', (t) => {
  t.after(() => {
    holdAllSkills(false);
    setPracticeHome(false);
  });
  const e = { skills: new Array(35).fill(40), skillUses: new Array(35).fill(0), masteredSkills: [] };
  setPracticeHome(true);
  holdAllSkills(true);
  tallySkill(e, LB, 1);
  tallySkill(e, SKILLS.Climbing, 1);
  assert.deepEqual([e.skillUses[LB], e.skillUses[SKILLS.Climbing], e.practice?.[SKILLS.Climbing]], [0, 1, 1], 'a blade use is the server\'s; a climb is practice');
  holdAllSkills(false);
  tallySkill(e, LB, 1);
  assert.equal(e.skillUses[LB], 1, 'with the five held the page tallies its own as before');
  setPracticeHome(false);
  holdAllSkills(true);
  tallySkill(e, LB, 1);
  assert.equal(e.skillUses[LB], 2, 'and with no home it tallies its own');
  // a checkpoint's told list writes every slot while all are held, and only the five otherwise
  const told = { skills: new Array(35).fill(55) };
  applyServerFields(e, told);
  assert.deepEqual([e.skills[LB], e.skills[RUN]], [55, 55]);
  holdAllSkills(false);
  applyServerFields(e, { skills: new Array(35).fill(60) });
  assert.deepEqual([e.skills[LB], e.skills[RUN]], [55, 60]);
});

/** A fresh sheet off the player's defaults (levelup_flows.test.js). */
function blank() {
  const data = { ...playerEntity };
  delete data.equip;
  return Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(data));
}
/** A spellsword's save, all skills at 40, from a start of 240: no level is owed. */
function levelSave() {
  const e = blank();
  e.skills = new Array(35).fill(40);
  e.career = { name: 'Spellsword', hitPointsPerLevel: 20, advancementMultiplier: 1, primarySkills: [DES, SKILLS.Alteration, LB], majorSkills: [SKILLS.ShortBlade, SKILLS.Restoration, SKILLS.Archery], minorSkills: [SKILLS.Illusion, SKILLS.Thaumaturgy, SKILLS.Mysticism, SKILLS.HandToHand, SKILLS.Axe, SKILLS.BluntWeapon] };
  Object.assign(e, { characterId: 'r0123456789abcdef0456', level: 1, maxHealth: 40, health: 40, startingLevelUpSkillSum: 240, currentLevelUpSkillSum: 240 });
  e.bankAccounts = createBankAccounts();
  return JSON.parse(JSON.stringify(snapshotPlayer(e)));
}
const judgeCtx = await judgeSetup();
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), judgeCtx);

test('skills:server: a level is owed only on the server\'s skills: a page that writes its skills to 200 and asks a level is refused, one the server raised is granted whatever its page sends; under page the forged one was granted (mutants: slotsTaken over the five)', (t) => {
  t.after(() => holdAllSkills(false));
  for (const held of [false, true]) {
    holdAllSkills(held);
    const record = levelSave();
    const forged = { ...record, skills: record.skills.map(() => 200) };
    const merged = mergeServerFields(serverFieldsOf(record), forged).save;
    const r = judged({ id: 'r0123456789abcdef0456', k: 'levelUp', a: { s: [0, 0, 0, 0, 2, 0, 0, 3], to: 2 }, save: merged });
    assert.equal(r.status, 200);
    assert.equal(r.body.ok, !held, held ? `refused: ${r.body.why ?? r.body.text}` : 'the written skills gave a level');
  }
  // the honest way: the skills the server raised give the level, whatever the page sends
  holdAllSkills(true);
  const record = levelSave();
  const raised = { ...record, skills: record.skills.map(() => 200) };
  const merged = mergeServerFields(serverFieldsOf(raised), { ...record, skills: record.skills.map(() => 1) }).save;
  const r = judged({ id: 'r0123456789abcdef0456', k: 'levelUp', a: { s: [0, 0, 0, 0, 2, 0, 0, 3], to: 2 }, save: merged });
  assert.equal(r.body.ok, true, `the server's skills gave the level: ${r.body.why ?? r.body.text}`);
});
