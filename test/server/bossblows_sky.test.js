// A caster's magicka in a big boss's fight as its stars move (game-server/src/bossBlows.js poolRecordMoved): the bridge
// keeps the pool from the fight's first cast, so a star taken or given back moves its maximum and its round gifts.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createBossBlows } from '../../game-server/src/bossBlows.js';
import { BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { spellKey } from '../../src/net/gsWire.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { firmamentVitals } from '../../src/systems/firmamentPowers.js';
import { skyWith } from '../../tools/lib/playSky.mjs';

const CHARACTER = `r${'c'.repeat(20)}`;
const ACCOUNT = 'acct';
const WARDEN = { k: 'b', b: 'ruhn' };
/** A made fire spell of the character's own book. */
const BOLT = {
  name: 'Bolt', element: 0, rangeType: 2, icon: 1, custom: true,
  effects: [{
    type: 4, subType: 0, durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
    magnitudeBaseLow: 5, magnitudeBaseHigh: 5, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
  }],
};

/** A mage's save, its Intelligence `intelligence`. */
function mageSave({ intelligence = 50 } = {}) {
  const saved = snapshotPlayer(playerEntity);
  return JSON.stringify({ ...saved, career: { name: 'Mage' }, level: 11, magicka: 50, stats: { ...saved.stats, intelligence }, spells: [BOLT] });
}

/** A bridge with a mage in a fight, its count carried from its last room where `carried` is given. */
function fight(carried = null) {
  const bridge = createBossBlows({ rolls: () => 0.5, vitals: { read: () => carried, write() {} } });
  let revision = 0;
  let at = 10_000;
  /** The record handed again as its home tells it moved, and one cast after it. Answers the count's pool. */
  const record = async (firm, save = mageSave()) => {
    const saves = [{ ci: CHARACTER, rev: `${++revision}`, save, firm }];
    await bridge.answer({ f: 'gate:1.0', saves, blows: [], hurts: [] });
    const { sheet } = bridge.sheets.get(CHARACTER);
    const moved = { ...bridge.counts.get(CHARACTER)?.m };
    at += 3000;
    await bridge.answer({ f: 'gate:1.0', saves: [], blows: [{ q: revision, s: ACCOUNT, ci: CHARACTER, r: BOSS_KINDS.Spell, t: WARDEN, at, sp: [0, spellKey(sheet.spells[0])] }], hurts: [] });
    return { sheet, moved, pool: bridge.counts.get(CHARACTER).m };
  };
  return { record };
}

test('a magicka star taken in the fight raises the pool\'s maximum at its fraction and its round gifts; given back, the pool stands as before it', async () => {
  const { record } = fight();
  const before = { ...(await record(null)).pool };
  assert.equal(before.round.pct, 0);
  const starred = await record(skyWith([['mp', 1], ['mpRegen', 1]]));
  const most = starred.sheet.maxMagicka + firmamentVitals(starred.sheet).mp;
  assert.ok(most > before.max + 1, `the stars raise it: ${before.max} to ${most}`);
  assert.equal(starred.moved.max, most);
  assert.equal(starred.moved.v, Math.round((before.v * most) / before.max), 'at its fraction, as its page keeps it');
  assert.ok(starred.pool.round.pct > 0, 'and the regeneration star pays from the next cast');
  const plain = await record(null);
  assert.equal(plain.moved.max, before.max);
  assert.ok(plain.moved.v <= plain.moved.max);
  assert.equal(plain.pool.round.pct, 0);
});

test('a pool carried from the last room keeps the Renown\'s magicka in it as the stars move, and never stands under the record\'s own', async () => {
  const renownMagicka = 40;
  const sky = skyWith([['mp', 1]]);
  const { sheet } = await fight().record(sky);
  const starredMost = sheet.maxMagicka + firmamentVitals(sheet).mp;
  const whole = { hp: 50, max: 50, dead: false, at: 5 };
  const carried = fight({ ...whole, m: { v: 60, max: starredMost + renownMagicka, credit: 0, creditAt: -Infinity } });
  await carried.record(sky);
  const plain = await carried.record(null);
  assert.equal(plain.moved.max, plain.sheet.maxMagicka + renownMagicka);
  // a count its last room left before the star: the maximum has no star's share to give back
  const short = fight({ ...whole, m: { v: 10, max: sheet.maxMagicka, credit: 0, creditAt: -Infinity } });
  await short.record(sky);
  const floored = await short.record(null);
  assert.equal(floored.moved.max, floored.sheet.maxMagicka);
});

test('a save that moves the maximum with the same stars leaves the pool: a piece put on and off again refills nothing', async () => {
  const { record } = fight();
  const before = { ...(await record(null)).pool };
  const wiser = await record(null, mageSave({ intelligence: 80 }));
  assert.ok(wiser.sheet.maxMagicka > before.max);
  assert.deepEqual([wiser.moved.v, wiser.moved.max], [before.v, before.max]);
});
