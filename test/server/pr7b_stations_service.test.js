// A crafting station's voucher at the account service (server-account/src/stationVouchers.js): a work claims its voucher
// in its own batch, so one voucher makes one work. A refused work answers the service's signed refusal, and its voucher
// pays for nothing later. A held character's fee-bearing work with no voucher comes from a page older than the home's
// law, and is told `reload`. Driven through the real Worker over the real migrations, with a temper at the forge.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import { VAULT_KEY_HEADER, VAULT_CHECKOUT_PATH } from '../../src/net/realm/vaultWire.js';
import { xpForRank, FORGE_FEE, LOOM_FEE } from '../../src/net/professionLaw.js';
import { OWN_STATION_FEE, refusalTrue, voucherSig, voucherText } from '../../src/net/stationLaw.js';
import { MIX_APPARATUS } from '../../src/net/mixTables.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-station-pins';
const STEEL = 'ingot:steel';
const SWORD = 'longsword:steel';
const W1 = '00000000000000a1';
const W2 = '00000000000000b2';
const W3 = '00000000000000c3';
/** A town's map id, and a palace seat's. */
const MAP = 1050578;
const PALACE = 2000123;
/** A Mortar and Pestle's template, the one apparatus a mix cannot go without. */
const MORTAR_TEMPLATE = MIX_APPARATUS.find((tool) => tool.kind === 'mortar').template;
let _rid = 0;
const rid = () => `stations-${String(++_rid).padStart(6, '0')}`;

/**
 * Mac at the forge, Smithing at rank 10 and `steel` Steel Ingots in his Stores; `hold` checks him out to his home, and
 * `pack` the templates his pack holds.
 */
async function stood({ steel = 8, hold = false, pack = [] } = {}) {
  _resetVaultKey();
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure', PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  S.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  const raw = S.env.DB._raw;
  const items = pack.map((templateIndex) => ({ templateIndex, group: 'UselessItems2', name: `piece ${templateIndex}` }));
  const mac = await S.seated('Mac', { save: freshSave({ name: 'Mac', level: 9, items }) });
  raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, 'smithing', xpForRank(10));
  const give = (n) =>
    raw.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)
      ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty`).run(mac.id, mac.character, STEEL, n);
  if (steel) give(steel);
  if (hold) {
    const tok = (await S.call('/v1/auth/token', { character: mac.character, home: true }, mac.secret)).body.token;
    const res = await worker.fetch(
      new Request(`https://accounts.invalid${VAULT_CHECKOUT_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY },
        body: JSON.stringify({ tok, id: mac.character }),
      }),
      S.env,
    );
    assert.equal(res.status, 200, 'the home checked him out');
  }
  const held = () => Number(raw.prepare('SELECT COALESCE(SUM(qty), 0) AS n FROM prof_stores WHERE player = ? AND material = ?').get(mac.id, STEEL).n);
  const tempers = () => Number(raw.prepare('SELECT COUNT(*) AS n FROM prof_tempers WHERE player = ?').get(mac.id).n);
  const voucher = async (w, f = 'forge', g = FORGE_FEE, ci = mac.character) => voucherText(w, f, g, await voucherSig(KEY, ci, w, f, g));
  const temper = (body) => S.call('/v1/prof/temper', { character: mac.character, recipe: SWORD, quality: 1, ...body }, mac.secret);
  const row = (w) => {
    const r = raw.prepare('SELECT rid, made FROM station_vouchers WHERE char_id = ? AND w = ?').get(mac.character, w);
    return r ? { rid: r.rid, made: Number(r.made) } : undefined;
  };
  return { S, raw, mac, give, held, tempers, voucher, temper, row };
}

test('service stations: the state says the service checks vouchers', async () => {
  const { S, mac } = await stood();
  const st = await S.call('/v1/prof/state', { character: mac.character }, mac.secret);
  assert.equal(st.body.stations, 1);
  // with no vault key no voucher could be read: the page pays itself
  delete S.env.VAULT_KEY;
  assert.equal((await S.call('/v1/prof/state', { character: mac.character }, mac.secret)).body.stations, 0);
});

test('service stations: a voucher makes one work; asked again it is the same work, and on another it is refused (mutants: voucher used twice)', async () => {
  const t = await stood();
  const v = await t.voucher(W1);
  const a = rid();
  const first = await t.temper({ rid: a, v });
  assert.equal(first.status, 200, JSON.stringify(first.body));
  assert.equal(t.held(), 8 - 2);
  assert.deepEqual(t.row(W1), { rid: a, made: 1 });
  // the answer was lost: the same ask again is answered from its row, and nothing moves twice
  const again = await t.temper({ rid: a, v });
  assert.deepEqual([again.status, again.body.repeat, again.body.rs], [200, true, undefined]);
  assert.equal(t.held(), 8 - 2);
  // the same voucher on another work pays for nothing
  const other = await t.temper({ rid: rid(), v });
  assert.deepEqual([other.status, other.body.error, other.body.rs], [409, 'voucher-used', undefined]);
  assert.equal(t.held(), 8 - 2);
  assert.equal(t.tempers(), 1);
});

test('service stations: a work refused answers a signed refusal of its own work, and its voucher pays for nothing later', async () => {
  const t = await stood({ steel: 1 });
  const v = await t.voucher(W2);
  const short = await t.temper({ rid: rid(), v });
  assert.equal(short.body.error, 'stores-short');
  assert.equal(await refusalTrue(KEY, t.mac.character, W2, short.body.rs), true, 'the refusal the home gives the fee back on');
  assert.equal(await refusalTrue(KEY, t.mac.character, W1, short.body.rs), false);
  assert.equal(t.row(W2).made, 0);
  t.give(8);
  const later = await t.temper({ rid: rid(), v });
  assert.equal(later.body.error, 'voucher-used', 'burnt: no later work spends it');
  assert.equal(typeof later.body.rs, 'string', 'and its fee may still come back, once, at the home');
  assert.equal(t.held(), 8);
  assert.equal(t.tempers(), 0);
});

test('service stations: a forged voucher, another character\'s, a wrong fee and another station\'s are refused', async () => {
  const t = await stood();
  const forged = voucherText(W1, 'forge', FORGE_FEE, '0'.repeat(64));
  assert.deepEqual([(await t.temper({ rid: rid(), v: forged })).body.error], ['voucher']);
  const theirs = await t.voucher(W1, 'forge', FORGE_FEE, 'r' + 'f'.repeat(20));
  assert.equal((await t.temper({ rid: rid(), v: theirs })).body.error, 'voucher');
  const cheap = await t.voucher(W1, 'forge', 1);
  assert.equal((await t.temper({ rid: rid(), v: cheap })).body.error, 'voucher', 'a fee that is not the station\'s');
  assert.equal(t.row(W1), undefined, 'none of them claimed anything');
  // a loom's voucher at the forge: refused, burnt and answered its refusal, so the home gives its fee back
  const loom = await t.voucher(W3, 'loom', LOOM_FEE);
  const at = await t.temper({ rid: rid(), v: loom });
  assert.deepEqual([at.status, at.body.error], [403, 'voucher']);
  assert.equal(await refusalTrue(KEY, t.mac.character, W3, at.body.rs), true);
  assert.equal(t.held(), 8);
});

test('service stations: a voucher the home signed at no fee, for a station of the character\'s own, makes one work (mutants: own station refused)', async () => {
  const t = await stood({ hold: true });
  const free = await t.voucher(W1, 'forge', OWN_STATION_FEE);
  const a = rid();
  const made = await t.temper({ rid: a, v: free });
  assert.equal(made.status, 200, JSON.stringify(made.body));
  assert.deepEqual([t.held(), t.row(W1)], [8 - 2, { rid: a, made: 1 }]);
  assert.equal((await t.temper({ rid: rid(), v: free })).body.error, 'voucher-used', 'one work, as any voucher');
});

test("service stations: a held character's mix away from a station uses the pack's apparatus and needs no voucher (mutants: an away mix told reload)", async () => {
  const t = await stood({ hold: true, pack: [MORTAR_TEMPLATE] });
  for (const [m, n] of [['p1:16', 5], ['p1:13', 5]])
    t.raw.prepare("INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)").run(t.mac.id, t.mac.character, m, n);
  const mix = (/** @type {object} */ body) => t.S.call('/v1/prof/mix', { character: t.mac.character, keys: ['p1:16', 'p1:13'], tries: 1, rid: rid(), ...body }, t.mac.secret);
  const away = await mix({ away: true });
  assert.equal(away.status, 200, JSON.stringify(away.body));
  assert.equal(away.body.tries, 1);
  const atStation = await mix({});
  assert.deepEqual([atStation.status, atStation.body.error], [409, 'reload'], 'at a station the fee is still asked');
});

test("service stations: a held character's work with no voucher, or a bare `free`, is told reload (old page, new service; mutants: free on the page's word)", async () => {
  const t = await stood({ hold: true });
  for (const body of [{}, { free: 1 }, { free: [MAP] }, { free: 'home' }]) {
    const bare = await t.temper({ rid: rid(), ...body });
    assert.deepEqual([bare.status, bare.body.error], [409, 'reload'], JSON.stringify(body));
  }
  assert.equal(t.held(), 8, 'no work and no fee: the old page pays only on an answer');
  const paid = await t.temper({ rid: rid(), v: await t.voucher(W1) });
  assert.equal(paid.status, 200, JSON.stringify(paid.body));
  assert.equal(t.held(), 8 - 2);
});

test("service stations: a free station's work names its room, and is free only where the service's records hold it: the account's home, its guild's hall or palace, with a forge (mutants: a room's records unread)", async () => {
  const t = await stood({ hold: true });
  const { raw, mac } = t;
  const ann = await t.S.seated('Ann', { save: freshSave({ name: 'Ann', level: 9 }) });
  const home = (/** @type {number} */ m, /** @type {number} */ b, /** @type {string} */ player, guild = null) =>
    raw.prepare(`INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, price, bought_at, guild_id)
      VALUES (?, ?, ?, ?, 'x', 17, 1, 1, ?)`).run(m, b, player, player === mac.id ? mac.character : ann.character, guild);
  const piece = (/** @type {string} */ table, /** @type {number} */ m, /** @type {number} */ b, /** @type {string} */ station) =>
    raw.prepare(`INSERT INTO ${table} (map_id, building_key, id, place, placed_at) VALUES (?, ?, ?, ?, 1)`).run(m, b, `p${m}.${b}.${station}`, JSON.stringify({ pos: [0, 0, 0], station }));
  raw.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, founded_at) VALUES ('g1', 'Smiths', 'smiths', 'SMT', '[]', 1), ('g2', 'Others', 'others', 'OTH', '[]', 1)").run();
  raw.prepare("INSERT INTO guild_members (player, char_id, guild_id, rank, name, joined_at) VALUES (?, ?, 'g1', 0, 'Mac', 1)").run(mac.id, mac.character);
  home(MAP, 1, mac.id);
  piece('home_decor', MAP, 1, 'forge');
  home(MAP, 2, mac.id);
  piece('home_decor', MAP, 2, 'loom');
  home(MAP, 3, ann.id);
  piece('home_decor', MAP, 3, 'forge');
  home(MAP, 4, ann.id, 'g1');
  piece('home_decor', MAP, 4, 'forge');
  home(MAP, 5, ann.id, 'g2');
  piece('home_decor', MAP, 5, 'forge');
  raw.prepare("INSERT INTO town_seat_holds (key, guild_id, region, tier, since_week, at) VALUES (?, 'g1', 17, 'palace', 1, 1), (?, 'g2', 17, 'palace', 1, 1)").run(PALACE, PALACE + 1);
  piece('seat_hall_decor', PALACE, 9, 'forge');
  piece('seat_hall_decor', PALACE + 1, 9, 'forge');
  const work = async (/** @type {any} */ room) => (await t.temper({ rid: rid(), free: room })).body.error ?? 'made';
  assert.equal(await work([MAP, 1]), 'made', 'his own home, a forge in it');
  assert.equal(await work([PALACE, 9]), 'made', "his guild's palace, a forge in its Charter Room");
  assert.equal(await work([MAP, 4]), 'made', "his guild's hall");
  for (const room of [[MAP, 2], [MAP, 3], [MAP, 5], [MAP, 6], [PALACE + 1, 9]]) assert.equal(await work(room), 'voucher', JSON.stringify(room));
  assert.equal(t.held(), 8 - 6, 'three free works, and nothing for the rooms that are not his');
});

test('service stations: a character no home holds works with no voucher, as before', async () => {
  const t = await stood();
  const r = await t.temper({ rid: rid() });
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.equal(t.row(W1), undefined);
});
