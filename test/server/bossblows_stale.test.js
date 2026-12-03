// A blow on a big boss the game server's fold of the record is too old for (game-server/src/bossBlows.js `st`): a
// piece drawn, a spell learnt or a magicka bottle drunk since the save. The room's door (server/src/bossDoor.js) asks
// the character's home once more and, on a newer save, asks the blow once more; a name no record holds is read once
// and lands nothing. Honest bots against the page's own play, and cheating ones.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossAnswer, BOSS_KINDS, BOSS_BLOWS_MAX } from '../../src/net/bossBlowLaw.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { spellKey } from '../../src/net/gsWire.js';
import { PVP_VITALS, VITAL_WHOLE } from '../../src/net/wild/pvpVitals.js';
import { createBossBlows } from '../../game-server/src/bossBlows.js';
import { createBossDoor } from '../../server/src/bossDoor.js';
import { bossRevsOf } from '../../server/src/bossRev.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { characterSave, recipeOf } from '../../tools/lib/playStage.mjs';
import { SPELL } from '../../tools/lib/playKinds.mjs';
import { setBossServed, bossSaves } from '../../src/scenes/gate/bossBlowTerms.js';
import { pvpPotionDrunk } from '../../src/combat/pvpPotions.js';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const WARDEN = { k: 'b', b: 'ruhn' };
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const quiet = async (fn) => {
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, keep);
  }
};

/**
 * A room's door over a bridge in this process: its asks go through the wire's law both ways, and the character's home
 * hands `held.save` at `held.rev` (a save is handed only for a revision the door does not name). `saveAt(rev, save)`
 * makes the home's change land while the next ask flies, told to the room as the home tells it (bossRev.js). Counts
 * each post and each home read.
 */
function bridged(held) {
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(9) });
  const seen = { posts: 0, reads: 0 };
  const room = {};
  /** @type {(() => void) | null} */
  let flying = null;
  const post = async (_env, body) => {
    seen.posts++;
    const ask = readBossAsk(JSON.parse(body));
    flying?.();
    flying = null;
    return readBossAnswer(JSON.parse(JSON.stringify(await boss.answer(ask))));
  };
  const home = async (_env, _ci, ask) => (seen.reads++, { held: true, rev: held.rev, ...(ask.rev === held.rev ? {} : { save: held.save }) });
  const door = createBossDoor({ env: {}, room, f: 'gate:1.0', post, home, log: () => {} });
  const saveAt = (/** @type {string} */ ci, /** @type {string} */ rev, /** @type {string} */ save) =>
    (flying = () => (Object.assign(held, { rev, save }), bossRevsOf(room).set(ci, rev)));
  /** A tell of `rev` while the next ask flies, the home's record left as it is: a tell the door's read raced. */
  const toldAt = (/** @type {string} */ ci, /** @type {string} */ rev) => (flying = () => bossRevsOf(room).set(ci, rev));
  return { boss, door, seen, saveAt, toldAt };
}

test('the law: an answer names the blows its record may be too old for, by their numbers, or none', () => {
  const a = readBossAnswer({ ok: true, d: [[3, 0]], need: [], v: [], st: [3] });
  assert.deepEqual([...a.st], [3]);
  assert.deepEqual([...readBossAnswer({ ok: true, d: [], need: [], v: [] }).st], []);
  for (const st of [[-1], ['3'], 3, Array(BOSS_BLOWS_MAX + 1).fill(1)]) assert.equal(readBossAnswer({ ok: true, d: [], need: [], v: [], st }), null, JSON.stringify(st).slice(0, 20));
});

test('a piece drawn from the pack since the save: its save told while the swing flies, the swing is asked again on the newer record and rolled with it; a piece no record holds reads nothing and lands nothing (mutants: the pack; the stale mark; the door\'s second ask)', { skip: NO_DATA }, async (t) => {
  const used = [];
  registerFormulaOverride('calculateAttackDamage', (_a, _t, o) => (used.push(o.weapon?.templateIndex ?? null), 10));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  await quiet(async () => {
    const dagger = createWeapon(WEAPONS.Dagger, 3, () => 0.5);
    const held = { rev: REV(1), save: await characterSave(ARENA2, { name: 'Drew' }) };
    const { door, seen, saveAt, toldAt } = bridged(held);
    const ci = CI(1);
    const blow = (at, extra = {}) => door.blow({ s: 'a', ci, r: BOSS_KINDS.Melee, t: WARDEN, at, ...extra });
    assert.ok((await blow(10_000)) > 0, 'the held blade lands');
    // the honest one: a dagger drawn, its home's copy saved and told while the blow's ask flies
    saveAt(ci, REV(2), await characterSave(ARENA2, { name: 'Drew', kit: { pack: [dagger] } }));
    const [posts, reads] = [seen.posts, seen.reads];
    const d = await blow(13_000, { hw: [dagger.templateIndex, dagger.material] });
    assert.ok(d > 0, `the dagger lands: ${d}`);
    assert.deepEqual([seen.posts - posts, seen.reads - reads], [2, 1], 'asked again once, on one read of its home');
    assert.equal(used.at(-1), WEAPONS.Dagger, 'rolled with the dagger');
    // the cheat: a Claymore no record of its holds
    const [p2, r2] = [seen.posts, seen.reads];
    assert.equal(await blow(16_000, { hw: [WEAPONS.Claymore, 6] }), 0, 'nothing');
    assert.deepEqual([seen.posts - p2, seen.reads - r2], [1, 0], 'no read of its home, which told no change, and no second ask');
    assert.ok(!used.slice(-1).includes(WEAPONS.Claymore));
    // a tell while it flies whose read finds the record unchanged: one read, and still no second ask
    toldAt(ci, REV(3));
    const [p3, r3] = [seen.posts, seen.reads];
    assert.equal(await blow(16_000, { hw: [WEAPONS.Claymore, 6] }), 0, 'nothing');
    assert.deepEqual([seen.posts - p3, seen.reads - r3], [1, 1], 'one read, no newer save, no second ask');
    // and a swing after it is not slowed: the refusal spent none of its weapon's bank
    assert.ok((await blow(16_000)) > 0, 'the next swing lands at once');
  });
});

test('a spell learnt since the save: the cast is asked again on the newer record and lands; one no book holds lands nothing (mutants: the book\'s stale mark)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const both = await characterSave(ARENA2, { name: 'Lern', spells: [SPELL.wizardsFire, SPELL.shock] });
    const book = createBossBlows({ arena2: ARENA2 });
    await book.answer({ f: 't', saves: [{ ci: CI(9), rev: REV(9), save: both, firm: null }], blows: [], hurts: [] });
    const shock = book.sheets.get(CI(9)).sheet.spells[1];
    const held = { rev: REV(3), save: await characterSave(ARENA2, { name: 'Lern', spells: [SPELL.wizardsFire] }) };
    const { boss, door, seen, saveAt } = bridged(held);
    const ci = CI(2);
    const cast = (at, sp) => door.blow({ s: 'a', ci, r: BOSS_KINDS.Spell, t: WARDEN, at, sp });
    assert.equal(await cast(20_000, [1, 12345]), 0, 'a spell no book holds');
    const m = boss.counts.get(ci)?.m;
    const was = m?.v;
    assert.ok(was > 0, 'its pool counted, and spent on nothing');
    saveAt(ci, REV(4), both);
    const posts = seen.posts;
    await cast(23_000, [1, spellKey(shock)]);
    assert.equal(seen.posts - posts, 2, 'asked again once');
    const cost = calculateCastCost(shock, boss.sheets.get(ci).sheet, { online: true }).sp;
    assert.ok(cost > 0 && was - m.v > cost / 2, `the Shock learnt since is cast and paid: ${was} to ${m.v}, its cost ${cost}`);
  });
});

test('a magicka bottle drunk in the fight: the page saves soon, the newer record holds one fewer, and its pool takes a seat\'s potion on it; a bottle still held credits nothing (mutants: the bottle\'s credit; the page\'s save)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(5) });
    const ci = CI(3);
    const save = (n) => characterSave(ARENA2, { name: 'Mira', spells: [SPELL.wizardsFire], kit: { potions: { restorePower: n } } });
    await boss.answer({ f: 't', saves: [{ ci, rev: REV(5), save: await save(3), firm: null }], blows: [], hurts: [] });
    const sheet = boss.sheets.get(ci).sheet;
    const sp = [0, spellKey(sheet.spells[0])];
    const cast = async (q, at) => boss.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci, r: BOSS_KINDS.Spell, t: WARDEN, at, sp }], hurts: [] });
    const cost = calculateCastCost(sheet.spells[0], sheet, { online: true }).sp;
    assert.equal((await cast(1, 30_000)).st, undefined, 'a cast from a full pool');
    const m = boss.counts.get(ci).m;
    Object.assign(m, { v: 0, credit: 0 });
    const dry = await cast(2, 33_000);
    assert.deepEqual([dry.d[0][1], dry.st], [0, [2]], 'a pool short: nothing, and its record may be too old');
    // the same bottles in a newer record: nothing credited
    await boss.answer({ f: 't', saves: [{ ci, rev: REV(6), save: await save(3), firm: null }], blows: [], hurts: [] });
    assert.ok(m.v < 1, `no bottle gone, no magicka: ${m.v}`);
    // one drunk
    await boss.answer({ f: 't', saves: [{ ci, rev: REV(7), save: await save(2), firm: null }], blows: [], hurts: [] });
    const credit = Math.min(m.max, (m.max * PVP_VITALS.mpPotion) / VITAL_WHOLE);
    assert.ok(Math.abs(m.v - credit) < 1, `a seat's potion on its pool: ${m.v} of ${credit}`);
    const paid = await cast(3, 36_000);
    assert.equal(paid.st, undefined, 'the cast it pays is cast');
    assert.ok(m.v < credit - cost + 1, `and paid: ${m.v}`);
  });
  // the page: a magicka bottle drunk where the game server rolls my blows asks a save soon; elsewhere none
  let asked = 0;
  const soon = { changed: () => asked++ };
  assert.equal(bossSaves(soon), soon);
  const bottle = { potionRecipeKey: recipeOf('restorePower') };
  pvpPotionDrunk(bottle);
  assert.equal(asked, 0, 'no fight of the server\'s');
  const served = () => true;
  setBossServed(served, 'stale');
  try {
    pvpPotionDrunk({ potionRecipeKey: recipeOf('healing') });
    assert.equal(asked, 0, 'a health bottle is the body\'s word');
    pvpPotionDrunk(bottle);
    assert.equal(asked, 1, 'saved soon');
  } finally {
    setBossServed(null, 'stale', served);
    bossSaves(null);
  }
});

test('the bottles\' credit: an honest mage who drinks 3 is credited 3 times; a bottle put down and picked up again, over and over, is credited once; a bottle gained after a drink takes that drink back, and the next drink pays it (mutants: the take-back; the debt; the debt paid)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    /** The bottles' magicka each newer record credits an emptied pool, from a record of `from` bottles. */
    const credits = async (counts, from = 3) => {
      const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(5) });
      const ci = CI(9);
      const save = (n) => characterSave(ARENA2, { name: 'Mira', spells: [SPELL.wizardsFire], kit: { potions: { restorePower: n } } });
      let rev = 10;
      await boss.answer({ f: 't', saves: [{ ci, rev: REV(rev++), save: await save(from), firm: null }], blows: [], hurts: [] });
      const sheet = boss.sheets.get(ci).sheet;
      await boss.answer({ f: 't', saves: [], blows: [{ q: 1, s: 'a', ci, r: BOSS_KINDS.Spell, t: WARDEN, at: 30_000, sp: [0, spellKey(sheet.spells[0])] }], hurts: [] });
      const m = boss.counts.get(ci).m;
      const each = (m.max * PVP_VITALS.mpPotion) / VITAL_WHOLE;
      const out = [];
      for (const n of counts) {
        Object.assign(m, { v: 0, credit: 0 });
        await boss.answer({ f: 't', saves: [{ ci, rev: REV(rev++), save: await save(n), firm: null }], blows: [], hurts: [] });
        out.push(Math.round(m.v / each));
      }
      return out;
    };
    assert.deepEqual(await credits([3, 2, 1], 4), [1, 1, 1], 'three drunk, three credited');
    assert.deepEqual(await credits([2, 3, 2, 3, 2]), [1, 0, 0, 0, 0], 'one bottle put down and picked up: once');
    assert.deepEqual(await credits([2, 4, 3, 2]), [1, 0, 0, 1], 'a drink, two gained, two drunk: the first of them pays the drink taken back');
  });
});
