// world/spawnedDungeons.js: the spawn roll, kind, id, template pick, clearance, sight line and the ledger.
import * as S from '../../../src/world/spawnedDungeons.js';
import { wrulesCases, mulberry32 } from './cases.mjs';

const c = wrulesCases();
const rng = mulberry32(7);
const pixels = [[0, 0], [999, 499], [1000, 0], [0, 500], [-1, -1], [-8191, 8191], [8191, -8191], [8192, 0], [1.5, 2],
  [12, 34], [500, 250], [-300, 700], [2500, -40]];
for (let i = 0; i < 400; i++) pixels.push([Math.floor(rng() * 3000) - 1000, Math.floor(rng() * 2000) - 700]);
for (const [x, y] of pixels) {
  for (const salt of [1, 2, 4095]) {
    c.add('spawnRoll', [salt, x, y], S.spawnRoll(salt, x, y));
    c.add('spawnsDungeon', [salt, x, y, S.ANY_SPAWN_CHANCE], S.spawnsDungeon(salt, x, y));
    c.add('isEliteSpawn', [salt, x, y, S.SPAWN_CHANCE, S.ELITE_CHANCE], S.isEliteSpawn(salt, x, y));
    c.add('pickTemplate', [7, salt, x, y], S.pickTemplate([0, 1, 2, 3, 4, 5, 6], salt, x, y));
  }
  c.add('spawnsDungeon', [1, x, y, 0.5], S.spawnsDungeon(1, x, y, 0.5));
  c.add('isEliteSpawn', [1, x, y, 0.2, 0.3], S.isEliteSpawn(1, x, y, 0.2, 0.3));
  c.add('spawnKept', [1, x, y, 0.4], S.spawnKept(1, x, y, 0.4));
}
c.add('pickTemplate', [0, 1, 3, 4], S.pickTemplate([], 1, 3, 4));
const mapId = (salt, x, y) => { try { return S.spawnedMapId(salt, x, y); } catch { return null; } };
for (const [x, y] of pixels) for (const salt of [0, 1, 2, 4095, 4096, 1.5]) c.add('spawnedMapId', [salt, x, y], mapId(salt, x, y));
for (const [w, h] of [[1, 1], [3, 1], [2, 8], [0, 0], [8, 8], [9, 2], [2.7, 1], [-1, 1], [null, 2], ['3', 1]])
  c.add('spawnClearance', [w, h], S.spawnClearance(w, h));
for (const m of [0, 4, 5, 14.9, 15, 140, 1234.5, -50, NaN, Infinity, 1e6])
  for (const [tier, d] of [['regular', 'North'], ['elite', 'South-East'], ['super', 'West'], ['x', 'East']]) {
    c.add('dungeonSightLine', [m, d, tier], S.dungeonSightLine(m, d, tier));
  }
c.add('sightLineOf', ['an Elite Breach', 137, 'North'], S.sightLineOf('an Elite Breach', 137, 'North'));
for (const m of [1e22, 3.3e25, -1e22, 5e20, 4.999999999999999, NaN, Infinity]) c.add('sightLineOf', ['a Rift', m, 'East'], S.sightLineOf('a Rift', m, 'East'));
// The JS number rules every port here shares (crate::js): Math.round's halves and String(n)'s forms.
for (const x of [0.49999999999999994, -0.49999999999999994, 0.5, -0.5, 1.5, -1.5, 2.5, -2.5, 4503599627370497, -4503599627370497, 1e300, -0.4, 0, -0, NaN, Infinity, -Infinity])
  c.add('mathRound', [x], Math.round(x));
for (const x of [0, -0, 1, -7, 123.25, 1e20, 1e21, 1.5e22, -2e30, 1e-6, 1e-7, 1.5e-7, 0.1 + 0.2, NaN, Infinity, -Infinity, 2 ** 53 + 2])
  c.add('numText', [x], String(x));
c.add('consts', [], [S.SPAWN_CHANCE, S.ELITE_CHANCE, S.ANY_SPAWN_CHANCE, S.SPAWN_KEEP, S.ELITE_FOE_MULTIPLIER,
  S.ELITE_HEALTH_SCALE, S.ELITE_DAMAGE_SCALE, S.ELITE_LOOT_DROP_MULT, S.ELITE_LOOT_QUALITY_MULT, S.ELITE_NAME_PREFIX,
  S.SALT_MAX, S.WORLD_SALT, S.BLOCK_M, S.SPAWN_CLEARANCE_M, S.CLEARED_TTL_MINUTES, S.GENERAL_TTL_MINUTES,
  S.REBIRTH_TTL_MINUTES]);

const recs = [null, {}, { seen: 0 }, { seen: 100, cleared: 200 }, { cleared: 50 }, { seen: NaN, cleared: 5 }, { seen: 1e6 }];
for (const r of recs) {
  c.add('spawnDeath', [r], S.spawnDeath(r));
  for (const now of [-10, 0, 2880, 3000, 10079, 10080, 10180, 27360, 27361, 1e6, 1e6 + 10080, 1e6 + 27360, NaN])
    c.add('spawnTimes', [r, now], [S.spawnReborn(r, now), S.spawnExpired(r, now)]);
}

// The templates: a list of loose locations and the main-story ids.
const loc = (o) => ({ hasDungeon: true, dungeon: { blocks: [1] }, exterior: { exteriorData: { width: 1, height: 1 } }, mapTableData: { mapId: 1 }, ...o });
const locs = [loc({}), loc({ mapTableData: { mapId: 7 } }), loc({ exterior: { exteriorData: { width: 2, height: 1 } } }),
  loc({ exterior: { exteriorData: { width: 3, height: 3 } } }), loc({ country: true }), loc({ spawned: true }), loc({ ether: 1 }),
  loc({ arena: 'x' }), loc({ hasDungeon: false }), loc({ dungeon: { blocks: [] } }), loc({ exterior: {} }), null,
  loc({ exterior: { exteriorData: { width: '1', height: 1 } } })];
const isMain = (id) => id === 7;
c.add('spawnTemplates', [locs], S.spawnTemplates(locs, isMain).map((l) => locs.indexOf(l)));
const noSmall = locs.filter((l) => l?.exterior?.exteriorData?.width !== 1 && l?.exterior?.exteriorData?.width !== '1');
c.add('spawnTemplates', [noSmall], S.spawnTemplates(noSmall, isMain).map((l) => noSmall.indexOf(l)));

// The ledger: a script of calls and what each answered.
const scripts = [
  [['note', '12,34', 100], ['note', '12,34', 200], ['has', '12,34', 300], ['clear', '12,34', 400], ['clear', '12,34', 500],
    ['expired', '12,34', 3279], ['expired', '12,34', 3280], ['wireRow', '12,34'], ['toJSON'], ['has', '12,34', 3280 + 17280],
    ['toJSON'], ['note', '12,34', 3280 + 17280], ['toJSON'], ['size']],
  [['merge', '-5,700', 50, NaN, 60], ['merge', '-5,700', 40, 90, 60], ['merge', '-5,700', 45, 80, 60], ['merge', '-5,700', 30, 100, 60],
    ['wireRow', '-5,700'], ['merge', '1,1', 0, NaN, 30000], ['merge', '', 1, 2, 3], ['merge', '2,2', NaN, 1, 3], ['size'],
    ['note', '8191,-8191', 5], ['wireRow', '8191,-8191'], ['note', '8192,0', 5], ['wireRow', '8192,0'], ['note', '-0,5', 1],
    ['wireRow', '-0,5'], ['note', '01,5', 1], ['wireRow', '01,5'], ['note', 'abc', 1], ['wireRow', 'abc'], ['forget', 'abc'],
    ['forget', 'abc'], ['toJSON'], ['note', 'x', NaN], ['clear', 'y', NaN], ['clear', '', 3], ['expired', 'none', 5], ['has', 'none', 5]],
  [['load', [['1,1', 10], ['2,2', 20, 30], [5, 1], ['3,3', 'x'], ['4,4', 1, 'y'], ['1,1', 15]]], ['toJSON'], ['size'],
    ['expired', '2,2', 2910], ['has', '2,2', 2910], ['note', '2,2', 1e6], ['merge', '2,2', 999, NaN, 1e6], ['toJSON'],
    ['load', null], ['size'], ['note', '9,9', 0], ['merge', '9,9', 0, NaN, 1e6], ['toJSON']],
];
const plain = (r) => (r && typeof r === 'object' && !Array.isArray(r) ? { ...r } : r);
for (const script of scripts) {
  const L = S.createSpawnLedger();
  const out = script.map(([op, ...a]) => (op === 'size' ? L.size : plain(L[op](...a))));
  c.add('ledger', [script], out);
}
console.log(`wrules/spawned: ${c.write('spawned.json')} cases`);
