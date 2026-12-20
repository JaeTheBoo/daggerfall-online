// A Mastery Scroll read as a realm act (systems/scrolls/masteryScroll.js, actKinds.js masteryScroll), played under
// `claims on` over the real home and judge (tools/lib/redHome.mjs openRealm). The judge undoes the mastery on the home's
// copy: the scroll leaves the pack, the skill is back at 100, and the levels its climb earned are taken back with the
// points the page chose. The same read asked again takes nothing more, and a read of a skill no longer mastered is
// refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { ACT_KINDS, SEAT_OF, actFrameMax, craftKind } from '../../src/net/realm/actKinds.js';
import { actFrameOk } from '../../server/src/homeActs.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { scrollsHeld } from '../../src/net/scrollLaw.js';
import { giveScroll } from '../../src/systems/scrolls/scrolls.js';
import { levelUpSkillSum } from '../../src/systems/skills.js';
import { onlineLevelFor } from '../../src/systems/levelClimb.js';
import { STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import { masteryReadPlan, pointsAbove } from '../../src/systems/scrolls/masteryScroll.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const I1 = '0000000000000011';
const I2 = '0000000000000022';
/** How far the mastered skill has climbed past 100. */
const CLIMBED = 170;

/** A pack of `n` Mastery Scrolls. @param {number} n */
const scrollPack = (n) => {
  /** @type {any[]} */
  const items = [];
  for (let k = 0; k < n; k++) giveScroll(items, 'mastery');
  return items;
};
const held = (/** @type {any[]} */ items) => scrollsHeld(items, 'mastery');
/** A save read as a sheet online, as the judge reads it. @param {any} save @param {string} characterId */
const sheetOf = (save, characterId) => ({ ...save, _online: true, isPlayer: true, characterId });

/** The points `plan` gives back, taken from the attributes in order, each down to its floor. @param {any} sheet @param {any} plan */
function givenBack(sheet, plan) {
  let left = plan.pool;
  return STAT_KEYS_ORDER.map((_, index) => {
    const take = Math.min(left, pointsAbove(sheet.stats, plan.floors, index));
    left -= take;
    return take;
  });
}

test('mastery scroll act: a craft with no seat, read where the character stands, and its frame fits at its most', () => {
  assert.equal(craftKind('masteryScroll'), true);
  assert.equal(Object.hasOwn(SEAT_OF, 'masteryScroll'), false);
  const a = { id: 34, n: 44, s: [220, 220, 220, 220, 220, 220, 220, 220], i: I1, r: 'cd'.repeat(32) };
  assert.equal(ACT_KINDS.masteryScroll.ok(a), true);
  const m = { t: 'do', n: 2 ** 31 - 1, k: 'masteryScroll', a, m: I2 };
  const raw = JSON.stringify(m);
  assert.ok(raw.length <= actFrameMax('masteryScroll'), String(raw.length));
  assert.equal(actFrameOk(raw, m), true);
});

test('mastery scroll act played under claims on: the judge undoes the mastery on the home\'s save, the page lays the same scroll, and a read asked again takes nothing more (mutants: the scroll kept; the levels never taken back; read twice)', { skip, timeout: 120_000 }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const base = (await realm.character()).save();
  const id = base.career.primarySkills[0];
  const skills = [...base.skills];
  skills[id] = 100;
  const at100 = levelUpSkillSum(sheetOf({ ...base, skills, masteredSkills: [id] }, ''));
  skills[id] = CLIMBED;
  const sum = levelUpSkillSum(sheetOf({ ...base, skills, masteredSkills: [id] }, ''));
  const level = onlineLevelFor(base.startingLevelUpSkillSum, sum);
  const levelAt100 = onlineLevelFor(base.startingLevelUpSkillSum, at100);
  assert.ok(level > levelAt100, 'the climb earned levels (guard)');
  const x = await realm.character({ items: scrollPack(1), more: { masteredSkills: [id], skills, currentLevelUpSkillSum: sum, level } });
  const before = x.save();
  assert.deepEqual([before.level, held(before.items)], [level, 1], 'the home stands it as given (guard)');

  const sheet = sheetOf(before, x.id);
  const plan = /** @type {any} */ (masteryReadPlan(sheet, id));
  assert.equal(plan.lost, level - levelAt100);
  const give = givenBack(sheet, plan);
  const read = await x.act('masteryScroll', { id, n: plan.lost, s: give, i: I1 });
  assert.equal(read?.ok, true, JSON.stringify(read));
  const after = x.save();
  assert.equal(held(after.items), 0, 'the home took the scroll');
  assert.deepEqual(after.masteredSkills, []);
  assert.equal(after.skills[id], 100);
  assert.equal(after.level, levelAt100);
  assert.equal(after.currentLevelUpSkillSum, at100);
  STAT_KEYS_ORDER.forEach((k, index) => assert.equal(after.stats[k], before.stats[k] - give[index], k));
  assert.equal(after.maxHealth, Math.max(1, before.maxHealth - plan.health));
  const page = { items: scrollPack(1) };
  assert.ok(craftLaid(page, read.pc), JSON.stringify(read.pc));
  assert.equal(held(page.items), 0, 'and the page lays the same');

  // its answer lost: asked again by its id, the kept answer; once the money acts forget it, the judge refuses it
  const again = await x.act('masteryScroll', { id, n: plan.lost, s: give, i: I1 });
  assert.equal(again?.ok, true);
  x.H.home.held.heldClock = { ...heldOf(x.H.home.held.heldClock), ma: [] };
  const forgotten = await x.act('masteryScroll', { id, n: plan.lost, s: give, i: I1 });
  assert.equal(forgotten?.ok, false);
  assert.deepEqual([x.save().level, x.save().stats], [after.level, after.stats], 'nothing taken twice');
});

test('mastery scroll act played under claims on: a pack with no scroll reads none, and a plan that moved is refused (mutants: read with no scroll)', { skip, timeout: 120_000 }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const base = (await realm.character()).save();
  const id = base.career.primarySkills[0];
  const skills = [...base.skills];
  skills[id] = 100;
  const none = await realm.character({ more: { masteredSkills: [id], skills } });
  const zero = [0, 0, 0, 0, 0, 0, 0, 0];
  assert.equal((await none.act('masteryScroll', { id, n: 0, s: zero, i: I1 }))?.ok, false);
  assert.deepEqual(none.save().masteredSkills, [id]);
  const x = await realm.character({ items: scrollPack(1), more: { masteredSkills: [id], skills } });
  assert.equal((await x.act('masteryScroll', { id, n: 1, s: [5, 0, 0, 0, 0, 0, 0, 0], i: I2 }))?.ok, false);
  assert.deepEqual([x.save().masteredSkills, held(x.items())], [[id], 1], 'nothing taken');
});
