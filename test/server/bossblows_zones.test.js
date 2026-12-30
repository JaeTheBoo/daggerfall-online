// The techniques that only a gem gives, on a body that the relay runs (game-server/src/bossBlows.js rollBossBlow): such a
// body takes a technique that acts by itself as one blow, worth all its hits. A blow from the player's own smoke counts
// as one from behind there, where the record holds the technique and the smoke may stand (bossSmoke.js).
import '../modsOff.js';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { isFromSmoke } from '../../game-server/src/bossSmoke.js';
import { rollBossBlow } from '../../game-server/src/bossBlows.js';
import { stockSheet } from '../../game-server/src/character.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { TECHNIQUES, techniqueMult } from '../../src/combat/technique/techniqueRoster.js';
import { BOSS_KINDS, readBossTerms } from '../../src/net/bossBlowLaw.js';
import { hitHand } from '../../src/net/gsWire.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { blowTerms, bossHow, setBossServed } from '../../src/scenes/gate/bossBlowTerms.js';
import { equipItem } from '../../src/systems/equip.js';
import { SKILLS } from '../../src/systems/skills.js';
import { openZone } from '../../src/systems/specialGems/zones.js';
import { endGemScene, gemScene } from '../gemScene.mjs';
import { setGems } from '../specialGemPieces.mjs';

const { Melee, Shaft, Spell } = BOSS_KINDS;
const WARDEN = { k: 'b', b: 'ruhn' };
/** The gem's power, in per cent. */
const POWER = 15;
/** Every roll at its least: each blow hits, for the least it may. */
const LEAST = () => 0;

afterEach(() => {
  setBossServed(null);
  endGemScene();
});

/** A record whose hand holds a weapon with these techniques' gems. @param {readonly string[]} effects */
function record(effects, template = WEAPONS.Longsword) {
  const sheet = Object.assign(stockSheet(), { isPlayer: true, servedPlayer: true, level: 10, items: [] });
  const weapon = setGems(createWeapon(template, 1), effects);
  sheet.items.push(weapon);
  equipItem(sheet, weapon);
  return { sheet, weapon, clocks: {} };
}
const standIn = () => ({ name: 'stand-in', health: 1e6, maxHealth: 1e6, stats: {}, career: {} });

/** Rolls one melee blow of the record's on the boss. */
const swing = ({ sheet, weapon, clocks }, at, terms = {}) => {
  const hand = hitHand(weapon);
  const said = { r: Melee, t: WARDEN, at, hw: hand.w, ...(hand.u ? { hu: hand.u } : {}), ...terms };
  return rollBossBlow(sheet, standIn(), said, clocks, LEAST);
};

test('a boss takes a Tornado as one blow worth its 12 hits, and Dragon’s Breath with its burn, from a blade or a bow', () => {
  const plain = swing(record(['tornado']), 1000).d;
  assert.ok(plain > 0);
  const worth = (id, template) => {
    const holder = record([id], template);
    const { d, why } = swing(holder, 1000, { tc: id, tu: 1 });
    assert.equal(why, undefined, `${id}: ${why}`);
    return { d, holder };
  };
  const { base, hits } = TECHNIQUES.tornado;
  const tornado = worth('tornado').d;
  assert.ok(Math.abs(tornado / plain - techniqueMult(base * hits, POWER)) < 0.35, `${tornado} of ${plain}`);
  const breath = worth('dragonBreath').d;
  assert.ok(breath > plain, 'its hit and its burn');
  assert.ok(worth('dragonBreath', WEAPONS.Long_Bow).d > 0, 'a bow’s, with no shaft');
});

test('a boss takes a technique once for each cooldown, and none that the record’s piece does not carry', () => {
  const holder = record(['tornado']);
  assert.equal(swing(holder, 1000, { tc: 'tornado', tu: 1 }).why, undefined);
  assert.match(swing(holder, 3000, { tc: 'tornado', tu: 2 }).why, /before its cooldown/);
  assert.match(swing(holder, 6000, { tc: 'fireTornado', tu: 3 }).why, /does not carry/);
  const again = 1000 + TECHNIQUES.tornado.cooldown * 1000;
  assert.equal(swing(holder, again, { tc: 'tornado', tu: 4 }).why, undefined);
});

test('a blow from smoke is one from behind, for as long as the smoke stands and no sooner again than its cooldown', () => {
  const { sheet } = record(['smokescreen']);
  const clocks = {};
  const { seconds, cooldown } = TECHNIQUES.smokescreen;
  const ask = (atSeconds, sm = 1) => isFromSmoke(sheet, { sm, at: atSeconds * 1000 }, clocks);
  assert.equal(ask(100, null), false, 'not said');
  assert.equal(ask(100), true);
  assert.equal(ask(100 + seconds - 0.1), true);
  assert.equal(ask(100 + seconds + 0.1), false, 'the smoke is gone');
  assert.equal(ask(100 + cooldown - 2), false);
  assert.equal(ask(100 + cooldown), true);
  assert.equal(isFromSmoke(record(['tornado']).sheet, { sm: 1, at: 0 }, {}), false, 'a record without the technique');
  assert.equal(isFromSmoke({}, { sm: 1, at: 0 }, {}), false);
});

test('Backstabbing adds to a blow from smoke on a boss as to one on its back', () => {
  const rolled = (terms) => {
    const holder = record(['smokescreen']);
    holder.sheet.skills = new Array(35).fill(30).with(SKILLS.Backstabbing, 100);
    return swing(holder, 1000, terms).d;
  };
  const [plain, behind, smoke] = [rolled({}), rolled({ bk: 1 }), rolled({ sm: 1 })];
  assert.ok(behind > plain);
  assert.equal(smoke, behind);
});

test('the page says so of a swing and a shaft while its player stands in the smoke, and the wire takes the word on those alone', () => {
  assert.deepEqual(readBossTerms({ sw: 1, sm: 1 }, Melee), { sw: 1, sm: 1 });
  assert.deepEqual(readBossTerms({ sm: 1 }, Shaft), { sm: 1 });
  assert.equal(readBossTerms({ sm: 2 }, Melee), null);
  assert.equal(readBossTerms({ sm: 1 }, Spell), null);
  const scene = gemScene([]);
  setBossServed(() => true);
  const weapon = { machine: { state: 'StrikeDown' }, strikingWeapon: null };
  assert.equal(bossHow(weapon).sm, undefined);
  assert.deepEqual(blowTerms(HIT_KINDS.Shaft, 0), {});
  openZone(scene.player, 'smokescreen', POWER, { strike: () => 0 });
  assert.equal(bossHow(weapon).sm, 1);
  assert.deepEqual(blowTerms(HIT_KINDS.Shaft, 0), { sm: 1 });
  scene.body.feet = [20, 0, 0];
  scene.pass(0.5);
  assert.equal(bossHow(weapon).sm, undefined);
});
