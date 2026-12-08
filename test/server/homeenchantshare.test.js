// The Item Maker's guild share and minute as the home decides them (server/src/homeEnchant.js), played under `claims on`
// over the real vault, account service, judge and home (tools/lib/redHome.mjs openRealm). An honest enchanter pays the
// share its Enchanting rank at the account service gives, at each step of the ladder, whatever its page sent. A
// cheating page that names a Master's quarter for a character with none pays the whole price; a share no rank gives is
// refused; a forged minute is not laid on the piece. With the account service away the enchant is asked again, and
// nothing is taken. At an enchanting station in a private house, a caravan or a ship's cabin at sea, rooms the relay
// never seats, the enchant is made and paid as in the hall; from a dungeon or a street it is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';
import { xpForRank } from '../../src/net/professionLaw.js';
import { enchantGold } from '../../src/net/alchemyLaw.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { VAULT_ENCHANT_PATH, VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { worldRoom } from '../../src/net/wire.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** Charing's guild hall, where the Item Maker stands (tools/lib/redCrafts.mjs). */
const HALL = 'interior:m4326545.132107';
/** The starting dungeon (tools/lib/redDoors.mjs). */
const DUNGEON = 'dungeon:m187853213';
/** A town's street, where no station stands. */
const TOWN = 'town:m233992630';
const PICKS = [['FeatherWeight', -1, 0], ['BadReactionsFrom', 1, 1]];
/** The sky the enchanters' saves hold: an honest page's classic minute. */
const SKY = 3_000_000;

/**
 * An enchanter with a plain longsword and `gold`, its Enchanting at `rank` (none at 0) under the choice `spec50` at
 * the account service, the professions open there. It sits in `seat`, the hall unless named; null sits nowhere.
 */
async function enchanter(/** @type {any} */ realm, rank = 0, spec50 = /** @type {string | null} */ (null), gold = 20_000, seat = /** @type {string | null} */ (HALL)) {
  const x = await realm.character({ kind: null, gold, items: [Object.assign(createWeapon(120, 1, () => 0.5), { isIdentified: true })], more: { classicMinutes: SKY } });
  realm.S.env.PROFESSIONS_OPEN = 'on';
  if (rank > 0) {
    realm.S.env.DB._raw
      .prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, updated_at) VALUES (?, ?, ?, ?, ?, 1)')
      .run(x.H.a.id, x.H.a.character, 'enchanting', xpForRank(rank), spec50);
  }
  if (seat) await x.seat(seat);
  const sword = x.items().find((/** @type {any} */ it) => it.group === 'Weapons' && it.templateIndex === 120);
  /** The enchant asked with `a` over the picks: its answer and the gold it took. */
  const enchant = async (/** @type {any} */ a = {}) => {
    const g = x.gold();
    const r = await x.act('enchant', { u: sword.uid, e: PICKS, ...a });
    return { r, paid: g - x.gold(), piece: x.items().find((/** @type {any} */ it) => it.uid === sword.uid) };
  };
  return { x, sword, enchant };
}

test('the enchant share, honest: no Enchanting pays the whole price, each step of the ladder its own share, a Master the quarter even when the page sent none (mutants: the page\'s share read; the rank unread)', { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const none = await (await enchanter(realm)).enchant();
  assert.equal(none.r?.ok, true, JSON.stringify(none.r));
  const full = none.paid;
  assert.ok(full > 0, 'the whole price taken');
  assert.ok((none.piece?.enchantments?.length ?? 0) >= 2, 'the rows laid');
  for (const [rank, spec, d] of /** @type {const} */ ([[50, null, 10], [50, 'efficient', 15], [100, null, 20], [100, 'efficient', 25]])) {
    const e = await enchanter(realm, rank, spec);
    const got = await e.enchant({ d });
    assert.equal(got.r?.ok, true, `rank ${rank} ${spec}: ${JSON.stringify(got.r)}`);
    assert.equal(got.paid, enchantGold(full, d), `rank ${rank} ${spec ?? ''} pays its ${d}% share off`);
  }
  // the page's own read lagging: the home's price is the one taken
  const master = await enchanter(realm, 100, 'efficient');
  const quiet = await master.enchant();
  assert.equal(quiet.r?.ok, true, JSON.stringify(quiet.r));
  assert.equal(quiet.paid, enchantGold(full, 25), "a Master's quarter, though the page named none");
});

test('the enchant share, cheating: a quarter named with no Enchanting pays the whole price, a Journeyman naming the quarter pays a tenth off, a share no rank gives is refused, a forged minute is the save\'s sky (mutants: the page\'s share read; the page\'s minute read)', { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const full = (await (await enchanter(realm)).enchant()).paid;
  const forged = await (await enchanter(realm)).enchant({ d: 25 });
  assert.equal(forged.r?.ok, true, JSON.stringify(forged.r));
  assert.equal(forged.paid, full, 'the whole price, not the page\'s quarter off');
  const journeyman = await (await enchanter(realm, 50)).enchant({ d: 25 });
  assert.equal(journeyman.paid, enchantGold(full, 10), "a Journeyman's tenth, not the page's quarter");
  const greedy = await enchanter(realm);
  const past = await greedy.enchant({ d: 30 });
  assert.deepEqual([past.r?.ok, past.paid, past.piece?.enchantments?.length ?? 0], [false, 0, 0], JSON.stringify(past.r));
  // the leech's clock starts at the minute the piece is made: a page's far minute would hold it off for ever
  const late = await enchanter(realm);
  const leech = await late.x.act('enchant', { u: late.sword.uid, e: [['FeatherWeight', -1, 0], ['HealthLeech', 1, 1]], m: 2 ** 39 });
  assert.equal(leech?.ok, true, JSON.stringify(leech));
  const piece = late.x.items().find((/** @type {any} */ it) => it.uid === late.sword.uid);
  assert.equal(piece?.timeHealthLeechLastUsed, SKY, "the save's sky, not the page's minute");
});

test('the enchant share, the account service away: the enchant is asked again, no gold taken and no row laid; back, the share it holds is paid (mutants: the page\'s share kept when unheard)', { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const full = (await (await enchanter(realm)).enchant()).paid;
  const e = await enchanter(realm, 100);
  const svc = realm.env.ACCOUNTS;
  realm.env.ACCOUNTS = { fetch: (/** @type {Request} */ req) => (req.url.endsWith(VAULT_ENCHANT_PATH) ? Promise.reject(new Error('away')) : svc.fetch(req)) };
  const away = await e.enchant({ d: 20 });
  realm.env.ACCOUNTS = svc;
  assert.deepEqual([away.r?.ok, away.r?.why, away.paid, away.piece?.enchantments?.length ?? 0], [false, 'again', 0, 0], JSON.stringify(away.r));
  const back = await e.enchant({ d: 20 });
  assert.equal(back.r?.ok, true, JSON.stringify(back.r));
  assert.equal(back.paid, enchantGold(full, 20));
});

test("the enchant at a home's, a caravan's or a ship's enchanting station: a private house, a caravan or a ship's cabin at sea is no seat the relay tells, and the enchant is made and paid there as in the hall, a Master's share too; from a dungeon or a street it is refused and nothing taken (mutants: a station's act asked again; a ship's station refused; a street taken for a station)", { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const full = (await (await enchanter(realm)).enchant()).paid;
  const home = await (await enchanter(realm, 0, null, 20_000, null)).enchant();
  assert.equal(home.r?.ok, true, JSON.stringify(home.r));
  assert.equal(home.paid, full, "the hall's price");
  assert.ok((home.piece?.enchantments?.length ?? 0) >= 2, 'the rows laid');
  const master = await (await enchanter(realm, 100, 'efficient', 20_000, null)).enchant();
  assert.deepEqual([master.r?.ok, master.paid], [true, enchantGold(full, 25)], JSON.stringify(master.r));
  // a ship's cabin at sea rides the cell it sails in, in the Bay and past it
  for (const cell of [worldRoom(200, 200), worldRoom(-40, 70)]) {
    const ship = await (await enchanter(realm, 0, null, 20_000, cell)).enchant();
    assert.deepEqual([ship.r?.ok, ship.paid], [true, full], `${cell}: ${JSON.stringify(ship.r)}`);
  }
  for (const room of [DUNGEON, TOWN]) {
    const away = await (await enchanter(realm, 0, null, 20_000, room)).enchant();
    assert.deepEqual([away.r?.ok, away.r?.why, away.paid, away.piece?.enchantments?.length ?? 0], [false, 'seat', 0, 0], `${room}: ${JSON.stringify(away.r)}`);
  }
});

test("the enchant share's door: the vault's key and the home's own checkout, never a character a caller names", { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const e = await enchanter(realm, 100);
  const h = e.x.H.home.held;
  const ask = async (/** @type {any} */ body, key = realm.env.VAULT_KEY) => {
    const res = await realm.S.fetch(`https://vault${VAULT_ENCHANT_PATH}`, { method: 'POST', headers: { 'content-type': 'application/json', ...(key ? { [VAULT_KEY_HEADER]: key } : {}) }, body: JSON.stringify(body) });
    return [res.status, await res.json()];
  };
  const at = { id: h.id, lease: h.lease, epoch: h.epoch };
  assert.deepEqual(await ask(at), [200, { d: 20 }], "the Master's fifth");
  assert.equal((await ask(at, null))[0], 404, 'no key');
  assert.equal((await ask(at, 'not-the-key'))[0], 404, 'the wrong key');
  assert.deepEqual(await ask({ ...at, lease: '0'.repeat(32) }), [409, { error: 'stale' }], 'a lease the character is not held under');
  assert.deepEqual(await ask({ ...at, epoch: h.epoch + 1 }), [409, { error: 'stale' }], 'another epoch');
  assert.deepEqual(await ask({ id: h.id }), [400, { error: 'body' }], 'no checkout');
  realm.S.env.PROFESSIONS_OPEN = 'off';
  assert.deepEqual(await ask(at), [200, { d: 0 }], 'the professions shut: no share');
});
