// The page's level flows against the server's own judge (game-server/src/actVerdict.js). A stub home holds the
// record as the relay's does: the boot's server fields written in, each checkpoint merged by the save's owners
// (net/realm/saveOwners.js) and each act judged after the save as it stands. Every flow a player can take - the
// level-up screen in both skins, the classic sheet's close, the font-less escape, the Oghma Infinium and a class
// swap - goes through doAct, and the checkpoint after it keeps nothing: the page asked for what the server gave.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createBankAccounts } from '../../src/systems/banking.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { computeEnchantmentMods, doItemEnchantmentPayloads, PAYLOAD, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { ARTIFACTS } from '../../src/systems/artifactEffects.js';
import { mergeServerFields, serverFieldsOf, withServerSet } from '../../src/net/realm/saveOwners.js';
import { BOOT_KIND, actSetOf } from '../../src/net/realm/actKinds.js';
import { doAct, setActHome } from '../../src/systems/realmActs.js';
import { realmLevelAtLoad, levelHealthGain } from '../../src/systems/levelUpAct.js';
import { LevelUpScreen, CharSheet } from '../../src/ui/charsheet.js';
import { raiseAt, ascend } from '../../src/ui/levelUp/levelUpView.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';

const ID = 'r0123456789abcdef0456';
const { Medical, Destruction: DES, Restoration: RES, Alteration: ALT, Illusion: ILL, Thaumaturgy: THA, Mysticism: MYS } = SKILLS;
const { ShortBlade: SB, LongBlade: LB, Archery: AR, HandToHand: HH, Axe: AX, BluntWeapon: BL } = SKILLS;
const STATS = { strength: 50, intelligence: 55, willpower: 45, agility: 60, endurance: 52, personality: 40, speed: 48, luck: 50 };
const BOOK = () => ({ name: 'Oghma Infinium', currentCondition: 800, maxCondition: 800, enchantments: [{ type: ENCHANTMENT_TYPES.SpecialArtifactEffect, param: ARTIFACTS.OghmaInfinium }] });

/** A fresh sheet off the player's defaults, as a page's player and the judge's own both are. */
function blank() {
  const data = { ...playerEntity };
  delete data.equip;
  return Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(data));
}

/** A spellsword's save, all skills at 40 (a live sum of 240), from a start of `start`: 230 owes level 2. */
function saveOf({ start = 230, gold = 0 } = {}) {
  const e = blank();
  e.skills = new Array(35).fill(40);
  e.career = { name: 'Spellsword', hitPointsPerLevel: 20, advancementMultiplier: 1, primarySkills: [DES, ALT, LB], majorSkills: [SB, RES, AR], minorSkills: [ILL, THA, MYS, HH, AX, BL] };
  Object.assign(e, { characterId: ID, level: 1, maxHealth: 40, health: 40, stats: { ...STATS }, goldPieces: gold, startingLevelUpSkillSum: start, currentLevelUpSkillSum: start });
  e.bankAccounts = createBankAccounts();
  return JSON.parse(JSON.stringify(snapshotPlayer(e)));
}

const ctx = await judgeSetup();
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), ctx);

/** The page's save as its checkpoint sends it. */
const checkpointOf = (page) => JSON.parse(JSON.stringify(snapshotPlayer(page, {})));

/** A character's home: the record with the boot's server fields in it; a checkpoint merged; an act judged after the
 *  page's save goes first, its answer kept to the act's keys. */
function homeOf(save) {
  const boot = judged({ id: 'boot', k: BOOT_KIND, save });
  assert.equal(boot.status, 200);
  let record = withServerSet(save, actSetOf(BOOT_KIND, boot.body.set));
  const home = {
    lost: null,
    /** @type {any} */ page: null,
    /** @type {any[]} */ answers: [],
    get record() { return record; },
    /** The page's checkpoint merged: answers the fields the server kept against it. */
    checkpoint(page) {
      const m = mergeServerFields(serverFieldsOf(record), checkpointOf(page));
      record = m.save;
      return m.kept;
    },
    async act(k, a) {
      assert.deepEqual(home.checkpoint(home.page), [], `the save before ${k} agrees with its home`);
      const r = judged({ id: 'c1', k, a, save: record });
      assert.equal(r.status, 200, JSON.stringify(r.body));
      home.answers.push(r.body);
      if (!r.body.ok) return { ok: false, why: r.body.why };
      const set = actSetOf(k, r.body.set);
      assert.ok(set, 'the judge answers within its act');
      record = withServerSet(record, set);
      return { ok: true, set };
    },
  };
  return home;
}

/** A realm load: the home's record read, the level owed worked out from its sums, restored, the home set. */
function boot(save) {
  const home = homeOf(save);
  const snap = JSON.parse(JSON.stringify(home.record));
  realmLevelAtLoad(snap, null);
  const page = blank();
  assert.ok(restorePlayer(page, snap));
  page._online = true;
  computeEnchantmentMods(page);
  computeEntityMods(page);
  home.page = page;
  setActHome(home);
  assert.deepEqual(home.checkpoint(page), [], 'the page at its load agrees with its home');
  return { home, page };
}

test('the classic level-up screen: its confirm asks, the level and health it showed land as the judge answered, and the checkpoint after keeps nothing', async () => {
  const { home, page } = boot(saveOf());
  assert.deepEqual([page.readyToLevelUp, page.pendingLevel], [true, 2]);
  const scr = new LevelUpScreen(page);
  assert.equal(scr.pool, 5);
  const shown = { level: page.pendingLevel, maxHealth: page.maxHealth + scr.healthGain };
  for (let i = 0; i < 5; i++) scr.input('plus');
  scr.input('confirm');
  assert.ok(scr.asking, 'asked, not applied');
  assert.equal(page.level, 1);
  await scr.asking;
  assert.equal(scr.done, true);
  assert.deepEqual([page.level, page.maxHealth, page.stats.strength], [shown.level, shown.maxHealth, STATS.strength + 5]);
  const { set } = home.answers.at(-1);
  assert.deepEqual([set.level, set.maxHealth, set.stats.strength], [shown.level, shown.maxHealth, STATS.strength + 5], 'the judge answered what the screen showed');
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('the enhanced skin presses the same screen: its stars, its Ascend held while the server answers, then closed', async () => {
  const { home, page } = boot(saveOf());
  const scr = new LevelUpScreen(page);
  for (let i = 0; i < 5; i++) assert.equal(raiseAt(scr, 'luck'), true);
  assert.equal(ascend(scr), false, 'the window waits for the answer');
  await scr.asking;
  assert.equal(scr.done, true);
  assert.deepEqual([page.level, page.stats.luck], [2, STATS.luck + 5]);
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('the classic sheet online: its opening shows the next level and health and commits nothing; its close asks for them with the points', async () => {
  const { home, page } = boot(saveOf());
  const health = page.maxHealth;
  const sheet = new CharSheet(page, {}, () => 0);
  assert.deepEqual([sheet.leveling, sheet.pool, page.level, page.maxHealth], [true, 5, 1, health], 'nothing taken at the opening');
  const shown = { ...sheet.preview };
  assert.deepEqual(shown, { level: 2, maxHealth: health + levelHealthGain(page) });
  sheet.input('back');
  assert.ok(sheet.child, 'the close refused while points are owed');
  sheet.child = null;
  for (let i = 0; i < 5; i++) sheet.input('plus');
  sheet.input('back');
  assert.ok(sheet.asking, 'the close asks');
  assert.equal(sheet.done, false);
  await sheet.asking;
  assert.deepEqual([sheet.leveling, sheet.done, page.level, page.maxHealth], [false, true, shown.level, shown.maxHealth]);
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('the font-less escape spends the pool lowest first and confirms through the act', async () => {
  const { home, page } = boot(saveOf());
  const scr = new LevelUpScreen(page);
  scr.spendRemainingHeadless();
  await scr.asking;
  assert.equal(scr.done, true);
  assert.deepEqual([page.level, page.stats.personality], [2, STATS.personality + 5], 'the lowest attribute takes them');
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('the Oghma Infinium: the book stays until the server says yes, then its thirty points land, the read is marked and the book is gone', async () => {
  const { home, page } = boot(saveOf({ start: 240 }));
  assert.equal(page.readyToLevelUp, false, 'no level owed');
  page.items.push(BOOK(), BOOK());
  doItemEnchantmentPayloads(PAYLOAD.Used, page.items.at(-1), { entity: page, ctx: { openCharacterSheet() {} }, collection: page.items });
  const books = () => page.items.filter((it) => it.name === 'Oghma Infinium').length;
  assert.deepEqual([books(), page.readyToLevelUp, page.oghmaLevelUp], [2, true, true], 'the use leaves the book');
  const scr = new LevelUpScreen(page);
  assert.equal(scr.pool, 30);
  for (const key of ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality']) for (let i = 0; i < 5; i++) raiseAt(scr, key);
  scr.input('confirm');
  await scr.asking;
  assert.equal(scr.done, true);
  assert.deepEqual([page.oghmaRead, page.level, page.stats.strength], [1, 1, STATS.strength + 5]);
  assert.equal(books(), 1, 'one book used up');
  assert.deepEqual(home.checkpoint(page), []);
  const said = [];
  doItemEnchantmentPayloads(PAYLOAD.Used, page.items.at(-1), { entity: page, ctx: { say: (s) => said.push(s) }, collection: page.items });
  assert.deepEqual([said, page.readyToLevelUp], [['You have already read the Oghma Infinium.'], false], 'one read for each character');
  assert.deepEqual(await doAct(page, 'oghma', { s: [5, 5, 5, 5, 5, 5, 0, 0] }), { ok: false, text: 'You have already read the Oghma Infinium.' });
  setActHome(null);
});

test('a class swap: the server\'s career and sums land as the page\'s own rule makes them', async () => {
  const { home, page } = boot(saveOf({ gold: 100000 }));
  const r = await doAct(page, 'skillSwap', { out: LB, inn: Medical });
  assert.equal(r.ok, true, r.text);
  assert.deepEqual(page.career.primarySkills, [DES, ALT, Medical]);
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});
