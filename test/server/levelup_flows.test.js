// The page's level flows against the server's own judge (game-server/src/actVerdict.js). A stub home holds the
// record as the relay's does: the boot's server fields written in, each checkpoint merged by the save's owners
// (net/realm/saveOwners.js) and each act judged after the save as it stands. Every flow a player can take - the
// level-up screen in both skins, the classic sheet's close, the font-less escapes, the Oghma Infinium, a class swap
// and a record still on the Oblivion rules at the boot - goes through doAct, and the checkpoint after it keeps
// nothing: the page asked for what the server gave. A realm that does not answer holds no one: each screen lets the
// player go with the level still owed, and once the realm says it kept nothing the next opening lands it. An answer
// the page lost lands with the next checkpoint's told set.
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
import { setRenownLayer } from '../../src/systems/renownLayer.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { ATLAS_COLS, ATLAS_ROWS } from '../../src/ui/text.js';
import { FNT_ASCII_START } from '../../src/formats/fntFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { LEVELING_CLASSIC, LEVELING_VIRTUE, LEVELUP_TOTAL } from '../../src/systems/oblivionLeveling.js';
import { mergeServerFields, serverFieldsOf, withServerSet } from '../../src/net/realm/saveOwners.js';
import { BOOT_KIND, actSetOf } from '../../src/net/realm/actKinds.js';
import { doAct, setActHome } from '../../src/systems/realmActs.js';
import { realmLevelAtLoad, levelHealthGain, levelHealthPreview } from '../../src/systems/levelUpAct.js';
import { LevelUpScreen, CharSheet, levelProgressPercent, preloadCharSheetArt } from '../../src/ui/charsheet.js';
import { raiseAt, ascend, leavesRefused, levelProgress, levelUpCrown } from '../../src/ui/levelUp/levelUpView.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';

const ID = 'r0123456789abcdef0456';
const { Medical, Destruction: DES, Restoration: RES, Alteration: ALT, Illusion: ILL, Thaumaturgy: THA, Mysticism: MYS } = SKILLS;
const { ShortBlade: SB, LongBlade: LB, Archery: AR, HandToHand: HH, Axe: AX, BluntWeapon: BL } = SKILLS;
const STATS = { strength: 50, intelligence: 55, willpower: 45, agility: 60, endurance: 52, personality: 40, speed: 48, luck: 50 };
const BOOK = () => ({ name: 'Oghma Infinium', currentCondition: 800, maxCondition: 800, enchantments: [{ type: ENCHANTMENT_TYPES.SpecialArtifactEffect, param: ARTIFACTS.OghmaInfinium }] });
const AWAY = 'The realm has not answered yet.';
const ONE = 'Wait for the realm to answer your last change.';
const READ = 'You have already read the Oghma Infinium.';
const books = (page) => page.items.filter((it) => it.name === 'Oghma Infinium').length;

/** A fresh sheet off the player's defaults, as a page's player and the judge's own both are. */
function blank() {
  const data = { ...playerEntity };
  delete data.equip;
  return Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(data));
}

/** A spellsword's save, all skills at 40 (a live sum of 240), from a start of `start`: 230 owes level 2. */
function saveOf({ start = 230, gold = 0, stats = STATS, extra = {} } = {}) {
  const e = blank();
  e.skills = new Array(35).fill(40);
  e.career = { name: 'Spellsword', hitPointsPerLevel: 20, advancementMultiplier: 1, primarySkills: [DES, ALT, LB], majorSkills: [SB, RES, AR], minorSkills: [ILL, THA, MYS, HH, AX, BL] };
  Object.assign(e, { characterId: ID, level: 1, maxHealth: 40, health: 40, stats: { ...stats }, goldPieces: gold, startingLevelUpSkillSum: start, currentLevelUpSkillSum: start }, extra);
  e.bankAccounts = createBankAccounts();
  return JSON.parse(JSON.stringify(snapshotPlayer(e)));
}

const ctx = await judgeSetup();
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), ctx);

/** The page's save as its checkpoint sends it. */
const checkpointOf = (page) => JSON.parse(JSON.stringify(snapshotPlayer(page, {})));

/** A character's home: the record with the boot's server fields in it; a checkpoint merged; an act judged after the
 *  page's save goes first, its answer kept to the act's keys, with the home's own id for the character, as the honest
 *  page's record holds it, and handed to the page's half as realmHome.js's session does. `away` stands for a realm
 *  that does not answer, and `late()` hands such an act its late answer. */
function homeOf(save) {
  const boot = judged({ id: 'boot', k: BOOT_KIND, save });
  assert.equal(boot.status, 200);
  let record = withServerSet(save, actSetOf(BOOT_KIND, boot.body.set));
  const home = {
    lost: null,
    away: false,
    /** @type {any} */ page: null,
    /** @type {any[]} */ answers: [],
    /** @type {Array<{ k: string, a: any, settle: (r: any, late: boolean) => any }>} acts it did not answer, oldest first */
    unheard: [],
    get record() { return record; },
    /** The page's checkpoint merged: answers the fields the server kept against it. */
    checkpoint(page) {
      return home.merge(page).kept;
    },
    /** The page's checkpoint merged: answers the set the home tells the page back, its value of each field kept. */
    tell(page) {
      return home.merge(page).told;
    },
    merge(page) {
      const m = mergeServerFields(serverFieldsOf(record), checkpointOf(page));
      record = m.save;
      return m;
    },
    /** The judge's answer to an act, after the page's save. */
    judge(k, a) {
      if (home.away) return { ok: false, why: 'timeout' };
      assert.deepEqual(home.checkpoint(home.page), [], `the save before ${k} agrees with its home`);
      const r = judged({ id: ID, k, a, save: record });
      assert.equal(r.status, 200, JSON.stringify(r.body));
      home.answers.push(r.body);
      if (!r.body.ok) return { ok: false, why: r.body.why };
      const set = actSetOf(k, r.body.set);
      assert.ok(set, 'the judge answers within its act');
      record = withServerSet(record, set);
      return { ok: true, set };
    },
    /** The answer reaches the page after the press, as the session's frames do. */
    async act(k, a, settle = (/** @type {any} */ r) => r) {
      const r = home.judge(k, a);
      await null;
      if (r.why === 'timeout') home.unheard.push({ k, a, settle });
      return settle(r, false);
    },
    /** The late answer to the oldest act the realm did not answer, as the session hands it on: `r`, or the judge's now. */
    late(r = null) {
      const { k, a, settle } = /** @type {any} */ (home.unheard.shift());
      const away = home.away;
      home.away = false;
      try { return settle(r ?? home.judge(k, a), true); } finally { home.away = away; }
    },
  };
  return home;
}

/** A page restored from `snap`, online, its mods folded. */
function pageOf(snap) {
  const page = blank();
  assert.ok(restorePlayer(page, snap));
  page._online = true;
  computeEnchantmentMods(page);
  computeEntityMods(page);
  return page;
}

/** A realm load through a home: the home's record read, the level owed worked out from its sums, restored, the home
 *  set. */
function boot(save) {
  const home = homeOf(save);
  const snap = JSON.parse(JSON.stringify(home.record));
  assert.equal(realmLevelAtLoad(snap, null, { ok: true, home: () => home }), false, 'a home\'s record is never crossed on the page');
  const page = pageOf(snap);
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
  assert.equal(leavesRefused(scr), true, 'Escape and Tab may leave while the realm answers (test/ui/levelup_asking.test.js)');
  await scr.asking;
  assert.equal(scr.done, true);
  assert.deepEqual([page.level, page.stats.luck], [2, STATS.luck + 5]);
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('a realm that does not answer holds no one at the screen: it says so, Escape leaves with the level still owed; Ascend asks nothing until the realm says it kept nothing, then asks again and lands', async () => {
  const { home, page } = boot(saveOf());
  home.away = true;
  const scr = new LevelUpScreen(page);
  for (let i = 0; i < 5; i++) raiseAt(scr, 'strength');
  assert.equal(ascend(scr), false);
  await scr.asking;
  assert.deepEqual([scr.actRefusal, scr.done, leavesRefused(scr)], [AWAY, false, true], 'the enhanced window lets Escape and Tab close it');
  scr.input('back');
  assert.equal(scr.done, true, 'the classic screen\'s Escape leaves');
  assert.deepEqual([page.level, page.stats.strength, page.readyToLevelUp, page.pendingLevel], [1, STATS.strength, true, 2], 'nothing taken, the level still owed');
  const retry = new LevelUpScreen(page);
  for (let i = 0; i < 5; i++) raiseAt(retry, 'strength');
  assert.equal(retry.waiting, true, 'Ascend waits: the realm may have taken the level');
  ascend(retry);
  await retry.asking;
  assert.deepEqual([retry.actRefusal, home.unheard.length], [ONE, 1], 'and asks nothing meanwhile');
  home.late({ ok: false, why: 'unkept' });
  assert.deepEqual([retry.waiting, page.level, page.readyToLevelUp], [false, 1, true], 'the realm kept nothing: the level still owed');
  ascend(retry);
  await retry.asking;
  assert.equal(retry.actRefusal, AWAY);
  home.late({ ok: false, why: 'unkept' });
  home.away = false;
  assert.equal(ascend(retry), false, 'Ascend asks again');
  await retry.asking;
  assert.deepEqual([retry.done, retry.actRefusal, page.level, page.stats.strength], [true, null, 2, STATS.strength + 5]);
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('the classic sheet online: its opening shows the next level and health and commits nothing; its close asks for them with the points', async () => {
  const { home, page } = boot(saveOf());
  const health = page.maxHealth;
  const sheet = new CharSheet(page, {}, () => 0);
  assert.deepEqual([sheet.leveling, sheet.pool, page.level, page.maxHealth], [true, 5, 1, health], 'nothing taken at the opening');
  const shown = { ...sheet.preview };
  assert.deepEqual(shown, { level: 2, maxHealth: health + levelHealthGain(page), gain: levelHealthGain(page) });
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

test('the classic sheet when the realm does not answer: the box says so, the rollout ends and the sheet closes; once the realm says it kept nothing, the next opening offers the level again and lands it', async () => {
  const { home, page } = boot(saveOf());
  home.away = true;
  const sheet = new CharSheet(page, {}, () => 0);
  for (let i = 0; i < 5; i++) sheet.input('plus');
  sheet.input('back');
  await sheet.asking;
  assert.ok(sheet.child, 'the refusal said in a box');
  assert.deepEqual([sheet.leveling, sheet.preview, sheet.done], [false, null, false]);
  sheet.child = null;
  sheet.input('back');
  assert.equal(sheet.done, true, 'the sheet closes as any sheet does');
  assert.deepEqual([page.level, page.stats.strength, page.readyToLevelUp], [1, STATS.strength, true], 'nothing taken, the level still owed');
  home.late({ ok: false, why: 'unkept' });
  assert.deepEqual([page.level, page.readyToLevelUp], [1, true], 'the realm kept nothing');
  home.away = false;
  const next = new CharSheet(page, {}, () => 0);
  assert.deepEqual([next.leveling, next.preview?.level], [true, 2], 'the next opening offers it again');
  for (let i = 0; i < 5; i++) next.input('plus');
  next.input('back');
  await next.asking;
  assert.deepEqual([next.done, page.level, page.stats.strength], [true, 2, STATS.strength + 5]);
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('the font-less escapes spend the pool lowest first and confirm through the act: the level-up screen\'s and the sheet\'s', async () => {
  const { home, page } = boot(saveOf());
  const scr = new LevelUpScreen(page);
  scr.spendRemainingHeadless();
  await scr.asking;
  assert.equal(scr.done, true);
  assert.deepEqual([page.level, page.stats.personality], [2, STATS.personality + 5], 'the lowest attribute takes them');
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
  const at = boot(saveOf());
  const sheet = new CharSheet(at.page, {}, () => 0);
  sheet.spendRemainingHeadless();
  await sheet.asking;
  assert.deepEqual([sheet.done, at.page.level, at.page.stats.personality], [true, 2, STATS.personality + 5]);
  assert.deepEqual(at.home.checkpoint(at.page), []);
  setActHome(null);
});

test('a font-less escape never spends past 100: what no attribute can take is dropped, as the screens drop it, and the server takes the rest', async () => {
  const full = Object.fromEntries(Object.keys(STATS).map((k) => [k, 100]));
  for (const make of [(p) => new LevelUpScreen(p), (p) => new CharSheet(p, {}, () => 0)]) {
    const { home, page } = boot(saveOf({ stats: { ...full, luck: 98 } }));
    const screen = make(page);
    screen.spendRemainingHeadless();
    await screen.asking;
    assert.deepEqual([screen.done, page.level, page.stats.luck, page.stats.strength], [true, 2, 100, 100]);
    assert.deepEqual(home.checkpoint(page), []);
    setActHome(null);
  }
});

test('the Oghma Infinium: the book stays until the server says yes, then its thirty points land, the read is counted and the book is gone; a second book is not read', async () => {
  const { home, page } = boot(saveOf({ start: 240 }));
  assert.equal(page.readyToLevelUp, false, 'no level owed');
  page.items.push(BOOK(), BOOK());
  const said = [];
  const ctx = { openCharacterSheet() {}, say: (/** @type {string} */ text) => said.push(text) };
  doItemEnchantmentPayloads(PAYLOAD.Used, page.items.at(-1), { entity: page, ctx, collection: page.items });
  assert.deepEqual([books(page), page.readyToLevelUp, page.oghmaLevelUp], [2, true, true], 'the use leaves the book');
  const SIX = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality'];
  const scr = new LevelUpScreen(page);
  assert.equal(scr.pool, 30);
  for (const key of SIX) for (let i = 0; i < 5; i++) raiseAt(scr, key);
  scr.input('confirm');
  await scr.asking;
  assert.equal(scr.done, true);
  assert.deepEqual([page.oghmaRead, page.level, page.stats.strength], [1, 1, STATS.strength + 5]);
  assert.equal(books(page), 1, 'one book used up');
  assert.deepEqual(home.checkpoint(page), []);
  doItemEnchantmentPayloads(PAYLOAD.Used, page.items.at(-1), { entity: page, ctx, collection: page.items });
  assert.deepEqual([said, page.readyToLevelUp, page.oghmaLevelUp], [[READ], false, false], 'the second book says so and opens no sheet');
  assert.deepEqual(await doAct(page, 'oghma', { s: [5, 5, 5, 5, 5, 5, 0, 0] }), { ok: false, text: READ }, 'nor is it read');
  assert.deepEqual([page.oghmaRead, books(page), page.stats.strength], [1, 1, STATS.strength + 5], 'the book kept, nothing taken');
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('the Oghma Infinium asked twice of one record with no checkpoint between, as a page that kept the book would ask it: the second read is refused (mutants: OGHMA-second-read)', async () => {
  const { home, page } = boot(saveOf({ start: 240 }));
  page.items.push(BOOK());
  const s = [5, 5, 5, 5, 5, 5, 0, 0];
  assert.equal((await home.act('oghma', { s })).ok, true);
  assert.equal(books({ items: home.record.items }), 1, 'the record still holds the book the page kept');
  const again = judged({ id: ID, k: 'oghma', a: { s }, save: home.record });
  assert.deepEqual(again.body, { ok: false, why: READ });
  assert.deepEqual([home.record.oghmaRead, home.record.stats.strength], [1, STATS.strength + 5], 'one read, one thirty');
  setActHome(null);
});

test('the level bar moves with each raise online, though the page stores no sum: the classic Level box and the enhanced window read the held sum', () => {
  const { home, page } = boot(saveOf({ start: 200 }));
  page.readyToLevelUp = false;
  const stored = page.currentLevelUpSkillSum;
  const was = { box: levelProgressPercent(page), bar: levelProgress(page, null).now };
  page.skills[DES] += 3;
  assert.equal(page.currentLevelUpSkillSum, stored, 'the stored sum is the server\'s');
  assert.ok(levelProgressPercent(page) > was.box, `the box moved from ${was.box}%`);
  assert.ok(levelProgress(page, null).now > was.bar, `the bar moved from ${was.bar}`);
  assert.deepEqual(home.checkpoint(page), []);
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

test('a record still on the Oblivion rules at the boot: a home\'s comes crossed by the server, a join\'s crosses on the page, which says so; either levels at once', async () => {
  const virtue = saveOf({ extra: { levelingSystem: LEVELING_VIRTUE, levelProgress: LEVELUP_TOTAL, readyToLevelUp: true } });
  const { home, page } = boot(virtue);
  assert.equal(page.levelingSystem, LEVELING_CLASSIC, 'the home\'s record came crossed');
  assert.deepEqual([page.readyToLevelUp, page.pendingLevel], [true, 2], 'the full bar\'s level, owed by the sums');
  const scr = new LevelUpScreen(page);
  for (let i = 0; i < 5; i++) scr.input('plus');
  scr.input('confirm');
  await scr.asking;
  assert.deepEqual([scr.done, page.level], [true, 2]);
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
  const snap = JSON.parse(JSON.stringify(virtue));
  assert.equal(realmLevelAtLoad(snap, null, { ok: true }), true, 'a join\'s record crosses here, and the host says so');
  const joined = pageOf(snap);
  assert.deepEqual([joined.levelingSystem, joined.readyToLevelUp, joined.pendingLevel], [LEVELING_CLASSIC, true, 2]);
  const at = new LevelUpScreen(joined);
  for (let i = 0; i < 5; i++) at.input('plus');
  at.input('confirm');
  await at.asking;
  assert.deepEqual([at.done, joined.level], [true, 2], 'with no home the rule runs here, at once');
});

test('online under the health floor: the screens show the health the level lands at with the Endurance as placed, it lands at that, and the book\'s Endurance reaches the floor at once (mutants: the Endurance placed unread, a latch\'s level on the crown, the book\'s floor left unread)', async () => {
  // a spellsword at 40 under its floor of 45; at an Endurance of 58 the second point crosses into the next ten
  const { home, page } = boot(saveOf({ stats: { ...STATS, endurance: 58 } }));
  setRenownLayer(page, 1);
  assert.equal(page.maxHealth, 45, 'the floor tops the stored 40 up');
  const scr = new LevelUpScreen(page);
  page.pendingLevel = 3;
  assert.equal(levelUpCrown(page, scr).to, 2, 'the crown names the level the act takes, whatever a latch says');
  page.pendingLevel = 2;
  const before = scr.healthGain;
  raiseAt(scr, 'endurance');
  assert.equal(scr.healthGain, before, 'a point inside the ten');
  raiseAt(scr, 'endurance');
  assert.equal(scr.healthGain, before + 1, 'the point that crosses it raises the level\'s floor');
  assert.equal(levelUpCrown(page, scr).health, before + 1, 'the crown shows the same');
  for (let i = 0; i < 3; i++) raiseAt(scr, 'luck');
  const shown = page.maxHealth + scr.healthGain;
  scr.input('confirm');
  await scr.asking;
  assert.deepEqual([scr.done, page.level, page.maxHealth], [true, 2, shown], 'it lands at what the screen showed');
  assert.ok(home.record.maxHealth < shown, 'over the stored maximum the judge answered');
  assert.deepEqual(home.checkpoint(page), []);
  page.items.push(BOOK());
  const r = await doAct(page, 'oghma', { s: [10, 10, 0, 0, 10, 0, 0, 0] });
  assert.equal(r.ok, true, r.text);
  assert.equal(page.maxHealth, shown + 1, 'ten points of Endurance, from 60 to 70, raise the floor a point');
  const fresh = pageOf(JSON.parse(JSON.stringify(home.record)));
  setRenownLayer(fresh, 1);
  assert.equal(page.maxHealth, fresh.maxHealth, 'as a load of the home\'s record shows it');
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

test('an answer the page lost lands with the next checkpoint\'s told set: the level at the health the screens showed, the latches let go, and a book read leaves the pack (mutants: the told set\'s layer left unread, its latches left standing, its book kept)', async () => {
  const { home, page } = boot(saveOf({ stats: { ...STATS, endurance: 58 } }));
  setRenownLayer(page, 1);
  const s = [0, 0, 0, 0, 2, 0, 0, 3];
  const shown = levelHealthPreview(page, s);
  assert.equal((await home.act('levelUp', { s, to: 2 })).ok, true, 'judged and kept by the home, the answer lost');
  assert.deepEqual([page.level, page.readyToLevelUp], [1, true], 'the page has not heard');
  applyServerFields(page, home.tell(page));
  assert.deepEqual([page.level, page.maxHealth, page.stats.endurance], [2, shown.maxHealth, 60], 'the level, at the health shown');
  assert.deepEqual([page.readyToLevelUp, page.pendingLevel], [false, null], 'no level owed now');
  assert.deepEqual(home.checkpoint(page), []);
  page.items.push(BOOK());
  doItemEnchantmentPayloads(PAYLOAD.Used, page.items.at(-1), { entity: page, ctx: { openCharacterSheet() {} }, collection: page.items });
  assert.equal(page.oghmaLevelUp, true);
  assert.equal((await home.act('oghma', { s: [10, 10, 0, 0, 10, 0, 0, 0] })).ok, true);
  applyServerFields(page, home.tell(page));
  assert.deepEqual([page.oghmaRead, page.oghmaLevelUp, page.readyToLevelUp, books(page)], [1, false, false, 0], 'counted, the latch let go, the book gone');
  assert.equal(page.maxHealth, shown.maxHealth + 1, 'its Endurance reaches the floor');
  assert.deepEqual(home.checkpoint(page), []);
  setActHome(null);
});

const CANVAS = { width: 320, height: 200 };
/** A font of 4px glyphs, its space 3. */
const FONT = { tex: 'font', fnt: { fixedHeight: 6, fixedWidth: 4, glyphWidth: () => 4 } };
/** A renderer that reads each painted string back from its glyph cells (test/ui/l10n3g_wiring.test.js's): `at(x, y)`
 *  is the string whose first glyph stands there. */
function painter() {
  const drawn = [];
  return {
    at: (x, y) => drawn.find((d) => d.x === x && d.y === y)?.text ?? null,
    uploadTexture: () => 'tex', releaseTexture() {}, createTexture: () => ({}),
    setScreenScissor() {}, clearScreenScissor() {}, screenScissor: (_rect, body) => body(), endUiRun() {},
    drawScreenQuad() {},
    drawScreenQuadRun(_tex, run) {
      let text = '';
      let pen = null;
      for (const { dst, src } of run) {
        if (pen != null) text += ' '.repeat(Math.max(0, Math.round((dst.x - pen) / 3)));
        text += String.fromCharCode(Math.round(src.v0 * ATLAS_ROWS) * ATLAS_COLS + Math.round(src.u0 * ATLAS_COLS) + FNT_ASCII_START);
        pen = dst.x + 5;
      }
      drawn.push({ text, x: run[0].dst.x, y: run[0].dst.y });
    },
  };
}
/** A 320x200 IMG of index 0 with its palette: what the sheet needs to draw its art at all. */
const ART = { renderer: { uploadTexture: () => 'tex', createTexture: () => ({}) }, fetchBytes: async () => new Uint8Array(64768), palette: new DFPalette() };

test('the screens draw what they show: the sheet the level and the health the close lands at, the level-up screen the realm\'s words when it did not answer (mutants: the labels drawn from the sheet as it stands, the refusal not drawn)', async () => {
  await preloadCharSheetArt(ART);
  const { home, page } = boot(saveOf());
  const sheet = new CharSheet(page, {}, () => 0);
  const p = painter();
  sheet.draw(p, CANVAS, FONT, 1);
  assert.equal(p.at(45, 34), '2', 'the level the close lands');
  assert.equal(p.at(52, 64), `${page.health}/${sheet.preview.maxHealth}`, 'and the health');
  assert.notEqual(sheet.preview.maxHealth, page.maxHealth);
  home.away = true;
  const scr = new LevelUpScreen(page);
  for (let i = 0; i < 5; i++) raiseAt(scr, 'strength');
  ascend(scr);
  await scr.asking;
  const q = painter();
  scr.draw(q, CANVAS, FONT, 1);
  assert.equal(q.at(40, 188), AWAY);
  setActHome(null);
});
