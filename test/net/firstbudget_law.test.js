// A first-make pays its track's share, set so a crafting track reaches Master in tools/craftPace.mjs MASTER_CRAFTS crafts
// (net/recipeLaw.js FIRST_MAKE_SHARE, FIRST_MAKE_FLOOR, firstMakesOf, firstMakeXp, firstCraftXp, workFirstXp). Pinned
// here: the shares and the floor, each track's count, the keys the service keys a first by, the words that say it, the
// pace it makes and the derivation that sets it - through the real Worker.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import {
  FIRST_MAKE_SHARE, FIRST_MAKE_FLOOR, firstMakesOf, firstMakeXp, firstCraftXp, workFirstXp, firstCraftKey, firstCraftKin, firstCraftPays,
  RECIPES, recipeById, COOKING_RECIPES, craftXp, cookXp,
} from '../../src/net/recipeLaw.js';
import { MASON_RECIPES, WORK_RECIPES, PROFESSIONS, trackOf, xpForRank } from '../../src/net/professionLaw.js';
import { alchemyDiscoveryXp } from '../../src/net/alchemyRanks.js';
import { MIX_EFFECTS } from '../../src/net/mixTables.js';
import { mixXp } from '../../src/net/mixLaw.js';
import { craftXpLine, dishFirstLine, refiningXpLine } from '../../src/ui/craftXpWords.js';
import { craftPace, firstShares, MASTER_CRAFTS } from '../../tools/craftPace.mjs';
import { MINT_VERSION } from '../../src/net/productRecord.js';

const TRACKS = ['smithing', 'jewelcrafting', 'outfitting', 'building', 'provisioning'];
const shares = (track) => {
  const out = {};
  for (const k of firstMakesOf(track)) out[firstMakeXp(track, k)] = (out[firstMakeXp(track, k)] ?? 0) + 1;
  return out;
};

test('FIRST-BUDGET the law: a first-make pays its track\'s share - Smithing 500, Jewelcrafting 2,000, Outfitting 504, Building 1,832, Provisioning 3,171 - none under the floor\'s 500; each crafting track\'s every first-make its share, Smithing 257, Jewelcrafting 18, Outfitting 381 (CLOTH-GEMS\' cloth patterns in it), Building 43, Provisioning its 4 dishes; Alchemy\'s potions no share but a discovery at the brewer\'s rank; Enchanting and the gathering tracks none (mutants: a share moved; Smithing\'s moved; the floor moved; a work counted that pays none; a smelt counted; the pool asked as bought; a brew of the Apothecaries\' goods alone counted)', () => {
  assert.deepEqual({ ...FIRST_MAKE_SHARE }, { smithing: 500, jewelcrafting: 2000, outfitting: 504, building: 1832, provisioning: 3171 });
  assert.ok(Object.isFrozen(FIRST_MAKE_SHARE), 'one home, read, never written');
  assert.equal(FIRST_MAKE_FLOOR, 500, 'the flat first every track paid before - no track pays less');
  for (const t of TRACKS) assert.ok(FIRST_MAKE_SHARE[t] >= FIRST_MAKE_FLOOR, `${t}: no less than the 500 it paid`);
  assert.deepEqual(TRACKS.map((t) => firstMakesOf(t).length), [257, 18, 381, 43, 4]);
  assert.deepEqual(TRACKS.map((t) => shares(t)), [{ 500: 257 }, { 2000: 18 }, { 504: 381 }, { 1832: 43 }, { 3171: 4 }], 'every first-make of a track its share');
  assert.deepEqual(Object.keys(FIRST_MAKE_SHARE).sort(), PROFESSIONS.map((p) => p.id).filter((id) => trackOf(id) === id && id !== 'alchemy' && firstMakesOf(id).length).sort(), 'a share for every track with a first-make but Alchemy, and none other');
  const prov = firstMakesOf('provisioning');
  assert.deepEqual(prov, ['stew@1', 'supper@1', 'tart@2', 'feast@6'], 'the dishes\' patterns alone');
  const effects = firstMakesOf('alchemy');
  assert.deepEqual(effects, MIX_EFFECTS.filter((e) => e.potion).map((e) => e.id), 'each effect a potion can carry');
  assert.ok(effects.length > 60 && !effects.includes('vampirism'));
  // a discipline answers its craft's track
  assert.deepEqual([firstMakesOf('cooking'), firstMakesOf('jewelcrafting').length, firstMakesOf('masonry').length, firstMakesOf('carpentry').length], [prov, 18, 43, 43]);
  assert.deepEqual([firstMakeXp('cooking', 'stew@1'), firstMakeXp('jewelcrafting', firstMakesOf('jewelcrafting')[0]), firstMakeXp('masonry', 'cut:stone')], [3171, 2000, 1832]);
  // Alchemy's first of an effect: half the XP from the mixer's rank to the next, at most 100
  assert.deepEqual([0, 49, 50, 70, 90, 100].map((r) => firstMakeXp('alchemy', 'restoreHealth', r)), [1, 99, 100, 100, 100, 0]);
  assert.deepEqual([0, 50, 90].map((r) => firstMakeXp('alchemy', 'restoreHealth', r)), [0, 50, 90].map(alchemyDiscoveryXp), 'the discovery, read off Alchemy\'s curve');
  assert.deepEqual([firstMakeXp('alchemy', 'stew@1', 50), firstMakeXp('provisioning', 'restoreHealth'), firstMakeXp('alchemy', 'healing', 50), firstMakeXp('alchemy', 'vampirism', 50)], [0, 0, 0, 0], 'a potion is no dish, a dish no potion; a classic recipe and an effect no potion carries no first');
  for (const t of PROFESSIONS.filter((p) => trackOf(p.id) === p.id && ![...TRACKS, 'alchemy'].includes(p.id))) {
    assert.deepEqual(firstMakesOf(t.id), [], `${t.id}: no first-make, no share`);
  }
  assert.deepEqual([firstMakeXp('provisioning', 'nothing@1'), firstMakeXp('smithing', 'stew@1'), firstMakeXp('enchanting', 'stew@1'), firstMakeXp('smithing', firstMakesOf('jewelcrafting')[0])], [0, 0, 0, 0], 'a key none of the track\'s pays none');
});

test('FIRST-BUDGET the keys the service keys a first by: a recipe its pattern at its tier (its kin one first, one share), a mason\'s work its id, an effect its id - each only where its first pays (AUDIT 32 S1: the Apothecaries\' goods alone none; CLOTH-GEMS: the Weavers\' cloth alone its share asked as own, none asked as bought); a smelt pays no first (mutants: the kin split; the counter\'s guard dropped; the pool asked as bought; a smelt\'s first; the brew keyed by its name)', () => {
  for (const r of RECIPES) {
    const want = firstCraftPays(r) ? firstMakeXp(r.profession, firstCraftKey(r)) : 0;
    assert.equal(firstCraftXp(r), want, r.id);
    if (firstCraftPays(r)) assert.ok(want > 0, `${r.id}: its pattern in its track's pool`);
    for (const id of firstCraftKin(r)) assert.equal(firstCraftXp(recipeById(id)), want, `${r.id}: its kin ${id} one share`);
    assert.ok(firstCraftXp(r, true) > 0 && firstCraftXp(r, true) === firstMakeXp(r.profession, firstCraftKey(r)), `${r.id}: asked as own, its pattern\'s share (CLOTH-GEMS: every recipe\'s first can pay)`);
  }
  assert.deepEqual(['garment-141:linen', 'rug-237:wool', 'fishingnet:linen'].map((id) => firstCraftXp(recipeById(id))), [0, 0, 0], 'the Weavers\' cloth alone, asked as bought');
  assert.deepEqual(['garment-141:linen', 'rug-237:wool', 'fishingnet:linen'].map((id) => firstCraftXp(recipeById(id), true)), [504, 504, 504], 'and asked as own - the loom\'s cloth: Outfitting\'s share');
  assert.deepEqual([firstCraftXp(null), workFirstXp(null)], [0, 0]);
  assert.deepEqual(MASON_RECIPES.map((w) => [w.id, workFirstXp(w)]), [['cut:stone', 1832], ['mix:mortar', 1832]], 'the bench\'s two works, Building\'s share each, as the bench\'s line says');
  assert.deepEqual(WORK_RECIPES.filter((w) => !w.act).map((w) => workFirstXp(w)).filter((x) => x !== 0), [], 'a smelt, a burn, a saw, a cure, a weave, a transmutation: no first');
  assert.deepEqual(COOKING_RECIPES.map((r) => firstCraftXp(r)), Array(COOKING_RECIPES.length).fill(3171), 'every dish Provisioning\'s share, either herb\'s way');
  assert.deepEqual([firstCraftXp(recipeById('longsword:daedric')), firstCraftXp(recipeById('ring:gold:set')), firstCraftXp(recipeById('staff:pine')), firstCraftXp(recipeById('garment-149:linen'))], [500, 2000, 1832, 504]);
});

test('FIRST-BUDGET the words say it: the anvil\'s, the workbench\'s and the loom\'s line, the fire\'s and the mason\'s bench\'s say the first\'s share, its thousands grouped (mutants: the floor back in a line; the share unformatted)', () => {
  assert.equal(craftXpLine(recipeById('dagger:iron'), 0, 'Smithing'), '20 Smithing experience, and 500 more the first time you make this piece at this grade.');
  assert.equal(craftXpLine(recipeById('ring:silver:set'), 0, 'Jewelcrafting'), '20 Jewelcrafting experience, and 2,000 more the first time you make this piece at this grade.');
  assert.equal(craftXpLine(recipeById('staff:pine'), 0, 'Building'), '20 Building experience, and 1,832 more the first time you make this piece at this grade.');
  assert.equal(craftXpLine(recipeById('leather-boots:cured'), 10, 'Outfitting'), '40 Outfitting experience, and 504 more the first time you make this piece at this grade.');
  assert.equal(dishFirstLine(recipeById('stew:north'), 'Provisioning'), 'The first time you cook this dish: 3,171 more Provisioning experience.');
  assert.equal(refiningXpLine(MASON_RECIPES[0], 1, 0, 'Building', {}, true), '20 Building experience, plus a 1,832 first-time bonus.');
});

test('FIRST-BUDGET the pace it makes (tools/craftPace.mjs), and the shares it derives: crafts to Journeyman and to Master, every act at its best, clean where it can be - the flat 500: Smithing 45 and 168, Jewelcrafting 426 and 1,181, Outfitting 45 and 172, Building 116 and 525, Provisioning\'s four dishes 264 and 699; the law: Outfitting and Building at Master in 170 - Outfitting at Journeyman in 45, Building in 14 (one share a track matches Master, not both) - each share the least that does it, one XP less a 171st craft; Smithing on the floor, at Master in 168; two held where the walk would derive a share that reaches Journeyman in a handful, Provisioning at 3,171, 149 and 569, and Jewelcrafting at 2,000, 13 and 553; Alchemy walked by its own curve, not here; none under the floor (mutants: a share moved; the target moved; the floor dropped; the bisection off by one; the walk\'s flat ignored; the cloth bought; the pan unclean)', () => {
  const pace = (p) => Object.fromEntries(Object.entries(p).map(([t, v]) => [t, [v.journeyman, v.master]]));
  assert.deepEqual(pace(craftPace(500)), { smithing: [45, 168], jewelcrafting: [426, 1181], building: [116, 525], outfitting: [45, 172], provisioning: [264, 699] }, 'the flat 500 on this recipe set');
  assert.deepEqual(pace(craftPace()), { smithing: [45, 168], jewelcrafting: [22, 687], building: [14, 170], outfitting: [45, 170], provisioning: [149, 569] }, 'the law: every track but the two held at Master in 170 or sooner');
  assert.ok(!('alchemy' in craftPace()), 'Alchemy is not walked by a share');
  assert.deepEqual(craftPace(), craftPace({ ...FIRST_MAKE_SHARE }), 'the law\'s firsts are its shares, walked');
  // the derivation: each track's share the least that reaches Master in the target
  assert.equal(MASTER_CRAFTS, 170);
  const derived = firstShares();
  const { provisioning, jewelcrafting } = FIRST_MAKE_SHARE;
  assert.deepEqual({ ...derived, provisioning, jewelcrafting }, { ...FIRST_MAKE_SHARE }, 'the law\'s shares are the derivation\'s - pinned, and exact - but the two held');
  assert.equal(derived.provisioning, 16735, 'Provisioning\'s four dishes would derive a share that reaches Journeyman in two dishes: held at 3,171');
  assert.equal(craftPace({ provisioning: derived.provisioning }, ['provisioning']).provisioning.journeyman, 2);
  assert.equal(derived.jewelcrafting, 4657, 'Jewelcrafting\'s few pieces would derive a share that reaches Journeyman in six: held at 2,000');
  assert.equal(craftPace({ jewelcrafting: derived.jewelcrafting }, ['jewelcrafting']).jewelcrafting.journeyman, 6);
  assert.equal(derived.smithing, FIRST_MAKE_FLOOR, 'Smithing has patterns enough that the floor\'s 500 is under the target');
  for (const t of ['outfitting', 'building']) {
    assert.equal(craftPace({ [t]: FIRST_MAKE_SHARE[t] - 1 }, [t])[t].master, 171, `${t}: one XP less and Master is a craft later - the least share`);
  }
  // the floor: a target slower than a track at 500 answers 500 for it - no track pays less
  assert.deepEqual(firstShares(700), { smithing: 500, jewelcrafting: 1949, building: 500, outfitting: 500, provisioning: 500 });
});

test('FIRST-BUDGET DONE WHEN, through the real Worker: Alchemy\'s first mix pays its XP and its discovery at rank 0, 1, and Provisioning\'s first dish 20 and its 3,171, a second of either its own XP alone; Smithing\'s first piece its 500; Building\'s first cut its 1,832; Outfitting\'s first Linen Boots its 504 (mutants: the service\'s binds the old 500; a brew\'s first unpaid)', async () => {
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac');
  const give = (m, n) => raw.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)
    ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = prof_stores.qty + excluded.qty`).run(mac.id, mac.character, m, n);
  const setXp = (prof, xp) => raw.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)
    ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp`).run(mac.id, mac.character, prof, xp);
  let n = 0;
  const rid = () => `firstbudget-${++n}`;
  const realRandom = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
  /** Red Berries and Root Bulb, sharing Restore Health; the service's dice at their lowest, so the try comes out. */
  const mix = async () => {
    for (const k of ['p1:16', 'p1:13']) give(k, 1);
    globalThis.crypto.getRandomValues = (arr) => (arr.byteLength === 4 ? (new Uint8Array(arr.buffer, arr.byteOffset, 4).fill(0), arr) : realRandom(arr));
    try {
      return await s.call('/v1/prof/mix', { character: mac.character, keys: ['p1:16', 'p1:13'], tries: 1, rid: rid() }, mac.secret);
    } finally {
      globalThis.crypto.getRandomValues = realRandom;
    }
  };
  const ownXp = mixXp({ effects: 1, templates: [16, 13], rank: 0 });
  const craft = async (id) => {
    for (const i of recipeById(id).inputs) give(i.key, i.n);
    return s.call('/v1/prof/craft', { character: mac.character, recipe: id, clean: false, mint: MINT_VERSION, name: 'Mac', rid: rid() }, mac.secret);
  };
  const b1 = await mix();
  assert.equal(b1.status, 200, JSON.stringify(b1.body));
  assert.deepEqual([b1.body.found, b1.body.xp, b1.body.track?.profession], [1, ownXp + alchemyDiscoveryXp(0), 'alchemy'], 'the first Restore Health: a discovery at Alchemy 0');
  setXp('alchemy', 0);
  const b2 = await mix();
  assert.deepEqual([b2.body.found, b2.body.xp], [0, ownXp], 'the second: its own XP alone');
  const d1 = await craft('stew:north');
  assert.deepEqual([d1.status, d1.body.first, d1.body.xp], [200, true, cookXp(0) + 3171], JSON.stringify(d1.body));
  setXp('provisioning', 0);
  const d2 = await craft('stew:south');
  assert.deepEqual([d2.body.first, d2.body.xp], [false, cookXp(0)], 'the southern Stew is the same dish: no second first');
  const sword = await craft('dagger:iron');
  assert.deepEqual([sword.status, sword.body.first, sword.body.xp], [200, true, craftXp(1, 0) + 500], 'Smithing\'s share');
  const boot = await craft('garment-149:linen');
  assert.deepEqual([boot.status, boot.body.first, boot.body.xp], [200, true, craftXp(1, 0) + 504], JSON.stringify(boot.body));
  give('stone:rough', 2);
  const cut = await s.call('/v1/prof/smelt', { character: mac.character, recipe: 'cut:stone', count: 1, rid: rid() }, mac.secret);
  assert.deepEqual([cut.status, cut.body.first, cut.body.xp, cut.body.track.xp], [200, true, 20 + 1832, 20 + 1832], JSON.stringify(cut.body));
  assert.equal(xpForRank(50), 25_000, 'Journeyman, the record\'s measure');
});
