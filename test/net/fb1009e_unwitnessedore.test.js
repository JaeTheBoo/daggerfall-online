// FIELD BUGS 2026-10-09e - UNWITNESSED-ORE, the Discord's "Mining veins": "I mined about 200-300 veins of iron, but
// there were not a single vein of silver, gold, platinum or mithril in the mountains. There were only veins of iron and
// boulders... maybe Mountain area and MountainWoods area are bugged".
//
// They were the law, not a bug: a pixel no three witnesses have vouched for (net/nodeLaw.js witnessedFact) was held to
// tier 2, and the Mountain's table holds Iron at 1 and nothing again until Silver at 3 - so every mountain pixel nobody
// else had worked stood Iron alone, and the Mountain Woods never stood its Silver. A lone miner confirms nothing. A vein
// on such ground is held where a dungeon's deep vein already is - UNCONFIRMED_VEIN_TIER, 3 - and the Mining page says
// what still waits on the witnesses. `01-Overview/bugs/Field-Bugs-2026-10-09e.md`. DEEP-OPEN (Professions-Arc.md section
// 50, the owner: "FULL ORE TABLE"): the dungeon's deep vein is held no more - it draws its whole table on anyone's word,
// bounded by the account's four a day - so the cap is the surface's alone now.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService, T0 } from '../accountDb.mjs';
import {
  UNCONFIRMED_VEIN_TIER, VEIN_TABLES, veins, dungeonVeins, herbPatches, trees, regionWritTable, nodeKey,
} from '../../src/net/nodeLaw.js';
import { xpForRank } from '../../src/net/professionLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { CLIMATES as C } from '../../src/formats/mapsTables.js';
import { SEASONS } from '../../src/systems/gameDate.js';
import { MINING_GROUND_LINE, gatherHow } from '../../src/ui/professions/profPages.js';
import { hostStations, openProfession } from '../craftStation.mjs';

const DAY = 20_300;
/** Every material a climate's veins stand over many days and pixels, by the witnesses' word. */
const stood = (climate, confirmed, region = 21) => {   // Anticlere: a lesser home of Mithril, Platinum and Moonstone
  const out = new Set();
  for (let d = 0; d < 120; d++) for (let x = 300; x < 306; x++) for (const v of veins({ x, y: 150, day: DAY + d, climate, region, confirmed })) out.add(v.material);
  return [...out].sort();
};

test('UNWITNESSED-ORE law: a vein on ground the game server has not read is held to tier 3 - the Mountain stands Silver beside its Iron, the Mountain Woods its Silver beside its four; Gold and the rare ores only on read ground', () => {
  assert.equal(UNCONFIRMED_VEIN_TIER, 3);
  assert.deepEqual(stood(C.Mountain, false), ['metal:iron', 'metal:silver'], 'the field\'s mountains: Iron alone before');
  assert.deepEqual(stood(C.MountainWoods, false), ['metal:copper', 'metal:iron', 'metal:lead', 'metal:silver', 'metal:zinc']);
  assert.deepEqual(stood(C.Mountain, true), ['metal:gold', 'metal:iron', 'metal:platinum', 'metal:silver', 'ore:mithril', 'ore:moonstone'], 'the read Mountain\'s table and its region\'s rare ores');
  // no other climate's unread ground stands a metal past tier 3
  for (const k of ['Woodlands', 'HauntedWoodlands', 'Swamp', 'Rainforest', 'Subtropical', 'Desert', 'Desert2']) {
    assert.deepEqual(stood(C[k], false), [...VEIN_TABLES[C[k]]].filter((m) => !/silver|gold|platinum|mithril|ebony/.test(m)).sort(), `${k} as it was`);
  }
  // Wayrest, Orichalcum's main source, stands none of it unread
  for (let d = 0; d < 40; d++) assert.ok(veins({ x: 400, y: 150, day: DAY + d, climate: C.Mountain, region: 23, confirmed: false }).every((v) => !v.regional && v.tier <= 3));
});

test('UNWITNESSED-ORE law: the one cap is the surface\'s alone - DEEP-OPEN: an unconfirmed deep vein draws its whole table, where it was Silver; the herbs and the trees keep theirs (2); the Court asks what the ground stands', () => {
  // PIN MOVED (DEEP-OPEN, Professions-Arc.md section 53): the deep vein was held to the cap - Silver - in every dungeon
  // nobody had vouched for, and Dwarven Ore stood in none; a Mountain dungeon's draw is the confirmed one's now
  for (let id = 1; id < 60; id++) assert.deepEqual(dungeonVeins({ dungeon: id, day: DAY, climate: C.Mountain, confirmed: false }), dungeonVeins({ dungeon: id, day: DAY, climate: C.Mountain, confirmed: true }));
  assert.ok([...Array(60).keys()].some((id) => dungeonVeins({ dungeon: id + 1, day: DAY, climate: C.Mountain, confirmed: false }).some((v) => v.tier > UNCONFIRMED_VEIN_TIER)), 'past the surface\'s cap');
  for (let d = 0; d < 60; d++) {
    for (const p of herbPatches({ x: 300, y: 150, day: DAY + d, climate: C.Mountain, confirmed: false })) assert.ok(p.tier <= 2, 'an herb on anyone\'s word, as it was');
    for (const t of trees({ x: 300, y: 150, day: DAY + d, climate: C.Rainforest, confirmed: false })) assert.ok(t.tier <= 2, 'a tree on anyone\'s word, as it was');
  }
  const un = regionWritTable(16, [{ climate: C.Mountain, confirmed: false }], SEASONS.Summer).map((m) => m.material);
  assert.ok(un.includes('metal:silver'), 'the Court may ask the Silver the vein stands');
  assert.ok(!un.includes('metal:gold') && !un.includes('ore:orichalcum'));
  const src = readFileSync(new URL('../../src/net/nodeLaw.js', import.meta.url), 'utf8');
  // the deep vein reads it no more, nor a Surveyor's own vein
  assert.equal(src.match(/(?:confirmed|read) \? 7 : UNCONFIRMED_VEIN_TIER[,)]/g)?.length, 2, 'the vein and the Court read the one cap');
});

test('UNWITNESSED-ORE service: an unread Mountain pixel\'s Silver vein is mined - the law\'s Silver into the Stores at tier 3\'s XP, no gem, no rare ore - and its Gold is no vein there', async () => {
  const realNow = Date.now;
  const now = utcDay(T0) * 86_400 + 4 * 3600;
  Date.now = () => now * 1000;
  try {
    const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', DEVELOPER_HANDLES: 'Mac' });
    const raw = s.env.DB._raw;
    const mac = await s.seated('Mac');
    raw.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'mining', ?, NULL, NULL, ?)`)
      .run(mac.id, mac.character, xpForRank(30), now);
    const day = utcDay(now);
    let found = null;
    for (let x = 300; x < 800 && !found; x++) {
      const v = veins({ x, y: 200, day, climate: C.Mountain, region: 16, confirmed: false }).find((n) => n.material === 'metal:silver');
      if (v) found = { x, ...v };
    }
    assert.ok(found, 'a Silver vein on an unconfirmed Mountain pixel');
    const body = {
      character: mac.character, node: nodeKey({ kind: 'vein', x: found.x, y: 200, day, slot: found.slot }), kind: 'ore',
      climate: C.Mountain, region: 16, act: { glints: 0, clean: false }, at: now - 2, rid: 'ore-000001',
    };
    const r = await s.call('/v1/prof/harvest', body, mac.secret);
    assert.equal(r.status, 200, JSON.stringify(r.body));
    assert.equal(r.body.material, 'metal:silver');
    assert.equal(r.body.xp, 45, 'tier 3\'s XP (15 x tier)');
    assert.equal(r.body.gem, undefined, 'no gem on ground nobody vouched for');
  } finally { Date.now = realNow; }
});

test('UNWITNESSED-ORE page: the Mining page says veins hold their climate\'s metals everywhere, and the rare ores only in their lands', () => {
  assert.match(MINING_GROUND_LINE, /^Veins hold their climate's metals everywhere\. Rare ores appear only in the lands known for them\./);
  hostStations();
  const page = openProfession('mining');
  try {
    const said = page.nodes('.px-note').map((note) => note.textContent);
    assert.deepEqual(said.slice(0, 2), [gatherHow('mining'), MINING_GROUND_LINE], 'how it is mined, then the ground');
  } finally {
    page.close();
  }
});
