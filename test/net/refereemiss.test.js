// A refereed miss: a swing that connected and rolled nothing goes to the relay's referee as a blow of 0. The referee
// judges it on the same rate, reach and target bucket as a hit, and it earns the weapon's skill as the page counts it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostText } from '../hostText.mjs';
import { validSiegeIn } from '../../src/net/wire.js';
import { newWildRef, wildZone, wildBlow, WILD_GRACE } from '../../src/net/wild/wildRef.js';
import { SIEGE_UNITS_PER_M, SIEGE_HIT } from '../../src/net/siege/siegeRef.js';

const W = hostText('src/scenes/world.js');
const blockOf = (head) => {
  const i = W.indexOf(head);
  assert.ok(i >= 0, `the host holds ${head}`);
  return W.slice(i, W.indexOf('\n  };\n', i) + 5);
};
const SWORD = { templateIndex: 123, group: 'Weapons', material: 9 };

/** The three strike doors of world.js as they stand, on a roll of `dmg`; each blow sender answers `left`. */
function doors(dmg, left = 7) {
  const S = {
    sent: [],
    reports: [],
    watch: 0,
    duelMgr: { fighting: true, blow: (k, b) => (S.sent.push(['duel', k, b]), left) },
    wildFight: { blow: (to, k, b) => (S.sent.push(['wild', to, k, b]), left) },
    siegeSession: { active: () => true, foes: () => ['peer-0002'], blow: (to, b) => S.sent.push(['siege', to, b]) },
    royalSession: null,
    withoutFirmament: (_e, f) => f(),
    duelAttackerOf: () => ({}),
    duelWeaponOf: () => ({ t: 123, m: 9, c: 100 }),
    duelSwingOf: () => 'StrikeDown',
    resolveDuelStrike: () => ({ dmg }),
    duelStandIn: () => ({}),
    reportPlayerAttack: (r) => S.reports.push(r),
    campToWire: (p) => p,
    player: { feetAt: () => [1, 2, 3] },
    playerEntity: {},
    weaponRig: { playerWeapon: { wraps: null } },
    _duelSent: new Map(),
    _duelLastWeapon: null,
    _wildLastWeapon: null,
    wildFair: () => true,
    zoneWatchCall: () => S.watch++,
    composeLook: () => ({ items: [SWORD] }),
    siegeBlowKind: () => SIEGE_HIT.Melee,
  };
  const body = ['  const duelStrikeOut = (', '  const siegeStrikeOut = (', '  const wildStrikeOut = ('].map(blockOf).join('');
  const fns = new Function('S', `with (S) { ${body}\n return { duelStrikeOut, siegeStrikeOut, wildStrikeOut }; }`)(S);
  return { S, ...fns };
}

test("refereed miss: a duel's miss goes to the referee as a blow of 0, said a miss, and keeps no hp word's weapon", () => {
  const miss = doors(0);
  assert.equal(miss.duelStrikeOut('melee', SWORD, 'Hit'), true, 'the swing was the duel\'s');
  assert.deepEqual(miss.S.sent, [['duel', 'strike', { by: 'melee', p: [1, 2, 3], d: 0, w: { t: 123, m: 9, c: 100 }, sw: 'StrikeDown' }]]);
  assert.equal(miss.S.reports.length, 1, 'said a miss');
  assert.equal(miss.S.reports[0].hit, false);
  assert.deepEqual([miss.S._duelSent.size, miss.S._duelLastWeapon], [0, null], 'no hp word answers a miss');
  assert.equal(doors(0, 0).duelStrikeOut('melee', SWORD, 'Hit'), true, 'a miss the socket refused is still the duel\'s swing');
  const hit = doors(7.6);
  assert.equal(hit.duelStrikeOut('melee', SWORD, 'Hit'), true);
  assert.equal(hit.S.sent[0][2].d, 7);
  assert.deepEqual([hit.S.reports.length, hit.S._duelSent.size, hit.S._duelLastWeapon], [0, 1, SWORD]);
  assert.equal(doors(7.6, 0).duelStrikeOut('melee', SWORD, 'Hit'), false, 'a hit that did not leave');
});

test("refereed miss: the zone's miss goes as a blow of 0 and calls the watch; a siege's goes as a blow of 0 the wire takes", () => {
  const miss = doors(0);
  assert.equal(miss.wildStrikeOut('peer-0002', 'melee', SWORD, 'Hit'), true);
  assert.equal(miss.S.sent[0][3].d, 0);
  assert.deepEqual([miss.S.reports.length, miss.S.watch, miss.S._wildLastWeapon], [1, 1, null]);
  const refused = doors(0, 0);
  assert.equal(refused.wildStrikeOut('peer-0002', 'melee', SWORD, 'Hit'), true, "a miss the socket refused is still the zone's swing");
  assert.equal(refused.S.watch, 1, 'and calls the watch');
  const hit = doors(7.6);
  assert.equal(hit.wildStrikeOut('peer-0002', 'melee', SWORD, 'Hit'), true);
  assert.deepEqual([hit.S.sent[0][3].d, hit.S.reports.length, hit.S.watch, hit.S._wildLastWeapon], [7, 0, 1, SWORD]);
  const lost = doors(7.6, 0);
  assert.equal(lost.wildStrikeOut('peer-0002', 'melee', SWORD, 'Hit'), false);
  assert.equal(lost.S.watch, 0, 'a hit that did not leave calls no watch');

  const siege = doors(0);
  siege.S.duelMgr.fighting = false;
  assert.equal(siege.siegeStrikeOut('peer-0002', 'melee', SWORD, 'Hit'), true);
  const [, to, blow] = siege.S.sent[0];
  // the swing's way and its off hand go with it, for a game server's roll (net/siege/siegeSession.js turns them to the wire's)
  assert.deepEqual(blow, { w: 123, m: 9, d: 0, r: SIEGE_HIT.Melee, way: 'StrikeDown', off: false });
  const { way: _way, off: _off, ...wire } = blow;
  assert.deepEqual(validSiegeIn({ k: 'blow', to, ...wire }), { k: 'blow', to, ...wire }, 'the wire takes a blow of 0');
  assert.equal(validSiegeIn({ k: 'cast', to, d: 0 }), null, 'never a cast of 0');
  assert.equal(validSiegeIn({ k: 'blow', to, ...blow, d: -1 }), null);
});

const M = SIEGE_UNITS_PER_M;
const at = (x) => ({ x: 1000 * M + x * M, y: 0, z: 1000 * M });
/** Two flagged fighters a pace apart in the zone, `b` ten levels over `a`: a fifth of a's blows evaded. */
function zone(now = 10_000) {
  const st = newWildRef();
  wildZone(st, 'acct-a', { id: 'peer-a', lv: 10, cl: 30, fl: 1 }, true, at(-0.5), now - WILD_GRACE.ms);
  wildZone(st, 'acct-b', { id: 'peer-b', lv: 10, cl: 40, fl: 1 }, true, at(0.5), now - WILD_GRACE.ms);
  st.fighters.get('acct-a').flag = true;
  return st;
}

test('refereed miss: the zone referee judges a blow of 0 on the target bucket a hit takes, and never rolls it evaded', () => {
  const FIST = { w: -1, m: 0 };
  const st = zone();
  const miss = wildBlow(st, 'acct-a', 'acct-b', { d: 0, held: FIST, rid: 'eeeeeeeeee01', roll: () => 0 }, 10_000);
  assert.deepEqual([miss.ok, miss.dealt, miss.why], [true, 0, null], 'a judged miss, not an evade');
  const run = (d) => {
    const s = zone();
    const whys = [];
    for (let i = 0; i < 8; i++) whys.push(wildBlow(s, 'acct-a', 'acct-b', { d, held: FIST, rid: `eeeeeeeeee${10 + i}`, roll: () => 0.99 }, 10_000).why);
    return whys.map((w) => w ?? 'ok');
  };
  assert.deepEqual(run(0), run(8), 'misses and hits refused alike');
  assert.ok(run(0).includes('rate'), `a run at one instant meets the rate: ${run(0)}`);
});
