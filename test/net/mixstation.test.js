// A mix at an alchemy station, as the account service decides it (server-account/src/mixing.js, /v1/prof/mix): the law's
// potion for the mixer's rank and its realm record's Intelligence and Luck, each try rolled, the Brewer's seconds and
// Frugal's kept ingredients, the Stores spent, the XP and a discovery per new effect, the counter's goods held to their
// cost, the refusals, and the made word the judge mints the same bottle from. Driven through the real Worker over
// node:sqlite with every migration applied (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import { utcDay } from '../../src/net/marksLaw.js';
import { ALCHEMY_RANK_XP, alchemyDiscoveryXp } from '../../src/net/alchemyRanks.js';
import { BREWER } from '../../src/net/alchemyLaw.js';
import {
  FRUGAL,
  MIX_TRIES_MOST,
  mixPotion,
  mixToolsOf,
  mixXp,
  mixValue,
  mixGoodOf,
  mixFactor,
  mixKeyOf,
  mixNameRefusal,
} from '../../src/net/mixLaw.js';
import { readMadeWord } from '../../src/net/realm/madeGrant.js';
import { madeMintedBody } from '../../game-server/src/madeMints.js';
import { mixedPotionOf } from '../../src/systems/alchemyItems.js';
import { madeGoodsOf } from '../../server-account/src/madeWords.js';

const DAY = 86_400;
const _now = utcDay(T0) * DAY + 43_200;
const realNow = Date.now;
Date.now = () => _now * 1000;
test.after(() => {
  Date.now = realNow;
});
let _rid = 0;
const rid = () => `mix-${String(++_rid).padStart(6, '0')}`;
const realRandom = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
/** The service's dice steered: every four-byte draw (unitRoll.js dice) all `b` while `fn` runs - 0 the lowest roll. */
async function steered(b, fn) {
  globalThis.crypto.getRandomValues = (arr) =>
    arr.byteLength === 4 ? (new Uint8Array(arr.buffer, arr.byteOffset, 4).fill(b), arr) : realRandom(arr);
  try {
    return await fn();
  } finally {
    globalThis.crypto.getRandomValues = realRandom;
  }
}

/** Red Berries and Root Bulb: the world's herbs, sharing Restore Health alone. */
const BERRIES_BULB = ['p1:16', 'p1:13'];
const BERRIES_BULB_T = [16, 13];
/** Troll's Blood and Elixir Vitae: the Apothecaries' goods alone, sharing Restore Health. */
const COUNTER = ['reagent:troll-blood', 'reagent:elixir-vitae'];
const COUNTER_T = [42, 62];
const STATION = mixToolsOf([], true);

async function stand() {
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const held = (who, m) =>
    raw
      .prepare(
        'SELECT origin, qty FROM prof_stores WHERE player = ? AND char_id = ? AND material = ? AND qty > 0 ORDER BY origin',
      )
      .all(who.id, who.character, m)
      .map((r) => [r.origin, Number(r.qty)]);
  const give = (who, m, origin, qty) =>
    raw
      .prepare(
        `INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)
        ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty`,
      )
      .run(who.id, who.character, m, origin, qty);
  const xpOf = (who) =>
    Number(
      raw
        .prepare("SELECT xp FROM prof_tracks WHERE player = ? AND char_id = ? AND profession = 'alchemy'")
        .get(who.id, who.character)?.xp ?? 0,
    );
  const setRank = (who, rank, { spec50 = null, spec100 = null } = {}) =>
    raw
      .prepare(
        `INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'alchemy', ?, ?, ?, ?)
        ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp, spec50 = excluded.spec50, spec100 = excluded.spec100`,
      )
      .run(who.id, who.character, ALCHEMY_RANK_XP[rank], spec50, spec100, _now);
  const found = (who) =>
    raw
      .prepare('SELECT effect FROM prof_mix_found WHERE player = ? AND char_id = ? ORDER BY effect')
      .all(who.id, who.character)
      .map((r) => r.effect);
  const mixes = (who) => Number(raw.prepare('SELECT COUNT(*) AS n FROM prof_mixes WHERE player = ?').get(who.id).n);
  const mix = (who, keys, tries, extra = {}) =>
    s.call('/v1/prof/mix', { character: who.character, keys, tries, rid: rid(), ...extra }, who.secret);
  /** A mixer seated with its record's Intelligence and Luck, and the templates of what its pack holds. */
  const mixer = (handle, intelligence = 60, luck = 50, pack = []) =>
    s.seated(handle, {
      save: freshSave({
        name: handle,
        stats: { ...freshSave().stats, intelligence, luck },
        items: pack.map((templateIndex) => ({ templateIndex, group: 'UselessItems2', name: `piece ${templateIndex}` })),
      }),
    });
  return { ...s, raw, held, give, xpOf, setRank, found, mixes, mix, mixer };
}

test("A JOURNEYMAN'S MIX: the law's potion at the record's Intelligence and Luck and the station's Apprentice Mortar and Pestle, each try made at the lowest roll, one of each ingredient spent a try, the XP of each potion and a discovery for its new effect, the service's word naming the bottle the judge mints - and asked twice, one mix (mutants: the record's stats unread; the station's Mortar; the spend; the XP a potion; the discovery)", async () => {
  const s = await stand();
  const mac = await s.mixer('Mac', 60, 50);
  s.setRank(mac, 50);
  s.give(mac, 'p1:16', 'own', 5);
  s.give(mac, 'p1:13', 'own', 5);
  const r = await steered(0, () => s.mix(mac, BERRIES_BULB, 3));
  assert.equal(r.status, 200, JSON.stringify(r.body));
  const law = mixPotion({ templates: BERRIES_BULB_T, tools: STATION, rank: 50, intelligence: 60, luck: 50 });
  assert.deepEqual(r.body.record, law.record, 'the law at factor 61 and an Apprentice Mortar');
  assert.deepEqual(r.body.record, { e: [['restoreHealth', 41, 0]] });
  assert.deepEqual([r.body.tries, r.body.made, r.body.failed, r.body.spent], [3, 3, 0, [3, 3]]);
  assert.deepEqual([s.held(mac, 'p1:16'), s.held(mac, 'p1:13')], [[['own', 2]], [['own', 2]]]);
  const xp = 3 * mixXp({ effects: 1, templates: BERRIES_BULB_T, rank: 50 }) + alchemyDiscoveryXp(50);
  assert.deepEqual([r.body.xp, r.body.found, s.xpOf(mac) - ALCHEMY_RANK_XP[50]], [xp, 1, xp]);
  assert.deepEqual(s.found(mac), ['restoreHealth']);
  assert.equal(r.body.worth, mixValue(61, STATION.mortar, 4 + 4), "twice the herbs' worth, below the factor's");
  const word = readMadeWord(r.body.mw);
  assert.deepEqual(word.g, [mixGoodOf(law.record, 3, r.body.worth)], 'the word names the bottles');
  assert.equal(word.w, 'mix');
  const minted = madeMintedBody({ k: 'made', w: [{ m: word.m, w: 'mix', g: word.g }] });
  assert.deepEqual(
    minted.body.w[word.m],
    [{ it: { ...mixedPotionOf(word.g[0]), stackCount: 3 } }],
    'the judge mints the same bottles',
  );
  const { it } = minted.body.w[word.m][0];
  assert.deepEqual(
    [it.mix, it.potionRecipeKey, it.name, it.value],
    [law.record, mixKeyOf(law.record), 'Potion of Restore Health', r.body.worth],
    'the bottle: its record, its key, its name and its worth',
  );

  const again = await s.call(
    '/v1/prof/mix',
    { character: mac.character, keys: BERRIES_BULB, tries: 3, rid: `mix-${String(_rid).padStart(6, '0')}` },
    mac.secret,
  );
  assert.deepEqual(
    [again.status, again.body.repeat, again.body.mw],
    [200, true, r.body.mw],
    'the same request, the same answer',
  );
  assert.deepEqual([s.held(mac, 'p1:16'), s.mixes(mac)], [[['own', 2]], 1]);
  const next = await steered(0, () => s.mix(mac, BERRIES_BULB, 1));
  assert.deepEqual(
    [next.body.found, next.body.xp],
    [0, mixXp({ effects: 1, templates: BERRIES_BULB_T, rank: 50 })],
    'Restore Health is found once',
  );
});

test("THE MIXER'S STATS ARE ITS RECORD'S: a record's Intelligence and Luck of 100 make a stronger potion than one's of 10, at one rank (mutants: the record unread; Luck unread)", async () => {
  const s = await stand();
  const sharp = await s.mixer('Sharp', 100, 100);
  const dull = await s.mixer('Dull', 10, 10);
  for (const who of [sharp, dull]) {
    s.setRank(who, 30);
    s.give(who, 'p1:16', 'own', 1);
    s.give(who, 'p1:13', 'own', 1);
  }
  const a = await steered(0, () => s.mix(sharp, BERRIES_BULB, 1));
  const b = await steered(0, () => s.mix(dull, BERRIES_BULB, 1));
  const at = (intelligence, luck) =>
    mixPotion({ templates: BERRIES_BULB_T, tools: STATION, rank: 30, intelligence, luck }).record;
  assert.deepEqual([a.body.record, b.body.record], [at(100, 100), at(10, 10)]);
  assert.ok(a.body.record.e[0][1] > b.body.record.e[0][1]);
  assert.equal(mixFactor({ rank: 30, intelligence: 100, luck: 10 }), 41);
  const lucky = await s.mixer('Lucky', 10, 100);
  s.setRank(lucky, 30);
  s.give(lucky, 'p1:16', 'own', 1);
  s.give(lucky, 'p1:13', 'own', 1);
  const c = await steered(0, () => s.mix(lucky, BERRIES_BULB, 1));
  assert.deepEqual(c.body.record, at(10, 100), 'Luck counts too');
});

test("THE PACK'S APPARATUS ARE THE RECORD'S: the best of each kind its pack holds, past the station's Mortar; away from a station only the pack's, and no Mortar and Pestle refused with nothing spent (mutants: the pack unread; the lend away; the away flag's shape)", async () => {
  const s = await stand();
  // an Apprentice and a Journeyman Mortar and Pestle, a Master Alembic and an Apprentice Retort, and a Mortar's look-alike
  const kit = await s.mixer('Kit', 60, 50, [700, 701, 706, 708, 675]);
  const bare = await s.mixer('Bare', 60, 50);
  for (const who of [kit, bare]) {
    s.setRank(who, 50);
    s.give(who, 'p1:16', 'own', 5);
    s.give(who, 'p1:13', 'own', 5);
  }
  const tools = mixToolsOf([701, 706, 708], true);
  assert.deepEqual(tools, { mortar: 1, alembic: 1.2, retort: 0.5, calcinator: 0 });
  const law = (t) => mixPotion({ templates: BERRIES_BULB_T, tools: t, rank: 50, intelligence: 60, luck: 50 }).record;
  const at = await steered(0, () => s.mix(kit, BERRIES_BULB, 1));
  assert.equal(at.status, 200, JSON.stringify(at.body));
  assert.deepEqual(at.body.record, law(tools), "the pack's Journeyman Mortar, Master Alembic and Apprentice Retort");
  assert.notDeepEqual(at.body.record, law(STATION));
  assert.equal(at.body.worth, mixValue(61, 1, 4 + 4), "the pack's Mortar sets the worth");
  const away = await steered(0, () => s.mix(kit, BERRIES_BULB, 1, { away: true }));
  assert.deepEqual(away.body.record, law(tools), 'away from a station, the same pack');
  const refused = await s.mix(bare, BERRIES_BULB, 1, { away: true });
  assert.equal(refused.body.error, 'mix-mortar', 'away, no Mortar and Pestle is lent');
  assert.deepEqual([s.held(bare, 'p1:16'), s.mixes(bare)], [[['own', 5]], 0], 'nothing spent');
  const lent = await steered(0, () => s.mix(bare, BERRIES_BULB, 1));
  assert.deepEqual(lent.body.record, law(STATION), "at a station, its Apprentice Mortar and Pestle");
  assert.equal((await s.mix(bare, BERRIES_BULB, 1, { away: 'yes' })).body.error, 'bad-mix');
});

test('THE DICE: at the highest roll every try fails - its ingredients spent, no XP, no discovery, no word; a Brewer makes two of each at the lowest; Frugal keeps every ingredient at the lowest; a full track takes no XP (mutants: a failure unspent; a failure paid; the Brewer unread; Frugal unread; the cap unread)', async () => {
  const s = await stand();
  const mac = await s.mixer('Mac');
  s.setRank(mac, 50);
  s.give(mac, 'p1:16', 'own', 10);
  s.give(mac, 'p1:13', 'own', 10);
  const failed = await steered(0xff, () => s.mix(mac, BERRIES_BULB, 2));
  assert.equal(failed.status, 200, JSON.stringify(failed.body));
  assert.deepEqual(
    [failed.body.made, failed.body.failed, failed.body.spent, failed.body.xp, failed.body.found],
    [0, 2, [2, 2], 0, 0],
  );
  assert.equal(failed.body.mw, undefined, 'no potion, no word');
  assert.equal(
    madeGoodsOf('mix', { ok: true, made: 0, record: failed.body.record, worth: 0 }),
    null,
    'no goods to name',
  );
  assert.deepEqual([s.found(mac), s.xpOf(mac), s.held(mac, 'p1:16')], [[], ALCHEMY_RANK_XP[50], [['own', 8]]]);

  s.setRank(mac, 50, { spec50: BREWER });
  const brewer = await steered(0, () => s.mix(mac, BERRIES_BULB, 2));
  assert.deepEqual([brewer.body.made, brewer.body.spent], [4, [2, 2]], "a Brewer's second potion of each");
  assert.equal(readMadeWord(brewer.body.mw).g[0][3], 4);
  assert.equal(
    brewer.body.xp,
    2 * mixXp({ effects: 1, templates: BERRIES_BULB_T, rank: 50 }) + alchemyDiscoveryXp(50),
    'XP for the tries that came out',
  );

  s.setRank(mac, 100, { spec50: BREWER, spec100: FRUGAL });
  const frugal = await steered(0, () => s.mix(mac, BERRIES_BULB, 3));
  assert.deepEqual([frugal.body.made, frugal.body.spent], [6, [0, 0]], 'Frugal keeps them all at the lowest roll');
  assert.equal(frugal.body.xp, 0, 'a full track takes no more XP');
  assert.deepEqual(s.held(mac, 'p1:16'), [['own', 6]]);
});

test("THE COUNTER'S GOODS ALONE: no Brewer's second, nothing kept, worth what they cost, a quarter of the XP and no discovery (mutants: the counter unread in each)", async () => {
  const s = await stand();
  const mac = await s.mixer('Mac');
  s.setRank(mac, 50, { spec50: BREWER });
  s.give(mac, COUNTER[0], 'bought', 4);
  s.give(mac, COUNTER[1], 'bought', 4);
  const r = await steered(0, () => s.mix(mac, COUNTER, 2));
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.made, r.body.spent], [2, [2, 2]], "no Brewer's second");
  assert.equal(r.body.worth, 20 + 30, "Troll's Blood's 20 and Elixir Vitae's 30");
  assert.equal(r.body.worth, mixValue(0, 0, 50, true));
  assert.deepEqual(
    [r.body.xp, r.body.found, s.found(mac)],
    [2 * mixXp({ effects: 1, templates: COUNTER_T, rank: 50 }), 0, []],
  );
  assert.equal(mixXp({ effects: 1, templates: COUNTER_T, rank: 50 }), Math.floor(25 / 4));
  s.setRank(mac, 100, { spec50: BREWER, spec100: FRUGAL });
  const kept = await steered(0, () => s.mix(mac, COUNTER, 2));
  assert.deepEqual([kept.body.made, kept.body.spent], [2, [2, 2]], 'Frugal keeps none of them');
});

test("REFUSED, NOTHING SPENT: tries out of bounds, a key that is no ingredient, an herb's two groups, nothing shared, all too weak, a name the filter catches, too few held; a loose unit makes the mix unwitnessed (mutants: the tries' bound; the name unread; the hold)", async () => {
  const s = await stand();
  const mac = await s.mixer('Mac', 50, 50);
  s.give(mac, 'p1:16', 'own', 2);
  s.give(mac, 'p1:13', 'own', 2);
  s.give(mac, 'p2:16', 'own', 2);
  s.give(mac, 'reagent:ivory', 'bought', 2);
  s.give(mac, 'reagent:snake-venom', 'bought', 2);
  s.give(mac, 'p1:23', 'own', 2);
  const refusals = [
    [BERRIES_BULB, 0, 'bad-mix'],
    [BERRIES_BULB, MIX_TRIES_MOST + 1, 'bad-mix'],
    [['p1:16', 7], 1, 'bad-mix'],
    [['p1:16'], 1, 'mix-count'],
    [['p1:16', 'ore:iron'], 1, 'mix-unknown'],
    [['p1:16', 'p2:16'], 1, 'mix-same'],
    [['p1:16', 'reagent:ivory'], 1, 'mix-none'],
    [['reagent:snake-venom', 'p1:23'], 1, 'mix-weak'],
    [BERRIES_BULB, 3, 'stores-short'],
  ];
  for (const [keys, tries, error] of refusals) {
    const r = await s.mix(mac, keys, tries);
    assert.equal(r.body.error, error, `${JSON.stringify(keys)} x${tries}`);
  }
  const named = await s.mix(mac, BERRIES_BULB, 1, { name: 'Tonic for an ass' });
  assert.deepEqual([named.body.error, named.body.why], ['mix-name', 'ass']);
  assert.equal((await s.mix(mac, BERRIES_BULB, 1, { name: ' Spaced' })).body.error, 'bad-mix');
  assert.deepEqual([s.held(mac, 'p1:16'), s.mixes(mac), s.xpOf(mac)], [[['own', 2]], 0, 0], 'nothing moved');

  const ok = await steered(0, () => s.mix(mac, BERRIES_BULB, 1, { name: 'Second Wind' }));
  assert.deepEqual(ok.body.record.n, 'Second Wind');
  assert.equal(Number(s.raw.prepare('SELECT witnessed FROM prof_mixes WHERE player = ?').get(mac.id).witnessed), 1);
  s.give(mac, 'p1:13', 'loose', 1);
  await steered(0, () => s.mix(mac, BERRIES_BULB, 1));
  const rows = s.raw
    .prepare('SELECT witnessed FROM prof_mixes WHERE player = ? ORDER BY rid')
    .all(mac.id)
    .map((x) => Number(x.witnessed));
  assert.deepEqual(rows, [1, 0], 'a loose unit spent: unwitnessed');
  assert.deepEqual(s.held(mac, 'p1:13'), [['own', 1]], 'the loose unit first');
});

test('A NAME IS REFUSED for the word the filter catches, read whole and word by word', () => {
  assert.equal(mixNameRefusal('Second Wind'), null);
  assert.equal(mixNameRefusal('Tonic for an ass'), 'ass');
  assert.equal(mixNameRefusal('Grass Tonic'), null, 'a word inside a word is no word');
});
