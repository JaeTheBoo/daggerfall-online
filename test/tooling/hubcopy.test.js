// The hub of Cloudflare's relay goes to the box's: its keys read a page at a time, each value in a tagged form that
// keeps what structured clone keeps, written into the box's hub through the relay's door with each Abyss Dungeon lane's
// highest slot laid in, and refused into a hub that serves accounts already. These run the pieces on stand-ins for
// Cloudflare's door, the relay's door and a Durable Object's storage.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { DatabaseSync } from 'node:sqlite';
import { encodeStored, decodeStored, importHubEntries, HUB_IMPORT_PATH, HUB_IMPORT_BATCH } from '../../infra/relay/hubCopy.js';
import { readHub, keyKinds, writeHub, HUB_EXPORT_PATH } from '../../infra/live-move/hubExport.mjs';
import { abyssSlotFloors, withSlotFloors, readHubCopy, relayKeyOf, importHub } from '../../infra/live-move/hubImport.mjs';
import { SD_LANE_SPAN } from '../../src/net/wire.js';

const read = (/** @type {string} */ path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

/** A Durable Object's storage, as far as the import asks it: get, put and a prefixed list. */
function storageStandIn(start = new Map()) {
  const kept = new Map(start);
  /** @type {number[]} */
  const writes = [];
  return {
    kept,
    writes,
    get: async (/** @type {string} */ key) => kept.get(key),
    put: async (/** @type {Record<string, unknown>} */ batch) => {
      writes.push(Object.keys(batch).length);
      for (const [key, value] of Object.entries(batch)) kept.set(key, value);
    },
    list: async ({ prefix = '', limit = Infinity } = {}) => new Map([...kept].filter(([key]) => key.startsWith(prefix)).slice(0, limit)),
  };
}

test('a stored value comes back as it went, through JSON: maps, sets, bytes, dates, bigints, undefined, odd numbers and a `$` key of its own', () => {
  const value = {
    name: 'Kim',
    friends: ['acct-1', 'acct-2'],
    seen: new Date(1_800_000_000_000),
    party: null,
    open: undefined,
    holes: [1, undefined, 3],
    counts: new Map([['a', 1], [2, new Set(['x', 'y'])]]),
    big: 2n ** 70n,
    odd: [Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY, -0],
    buffer: new Uint8Array([0, 255, 128]).buffer,
    bytes: new Uint8Array([1, 2, 3]),
    floats: new Float64Array([0.5, -2]),
    view: new DataView(new Uint8Array([9, 8]).buffer),
    $: { 'a $ of its own': true },
  };
  const carried = decodeStored(JSON.parse(JSON.stringify(encodeStored(value))));
  assert.deepStrictEqual(carried, value);
  assert.ok(Object.is(/** @type {any} */ (carried).odd[3], -0), 'negative zero stays negative');
  for (const plain of [0, 7, 'text', true, null, [], {}]) assert.deepStrictEqual(encodeStored(plain), plain, 'a plain value travels as itself');
  for (const refused of [() => 1, /x/, new (class Thing {})()]) assert.throws(() => encodeStored(refused), TypeError, 'an export stops rather than drop part of a value');
});

test("the hub's import: asked first whether the hub serves accounts, written a storage batch at a time, and never over a hub that serves", async () => {
  const storage = storageStandIn(new Map([['hub', true]]));
  assert.deepEqual(await importHubEntries(storage, { check: true }), { status: 200, answer: { serving: false } });
  const entries = Array.from({ length: 300 }, (_, i) => [`acct:${String(i).padStart(4, '0')}`, encodeStored({ friends: [], seen: new Date(i) })]);
  assert.deepEqual(await importHubEntries(storage, { entries }), { status: 200, answer: { put: 300 } });
  assert.deepEqual(storage.writes, [HUB_IMPORT_BATCH, HUB_IMPORT_BATCH, 300 - 2 * HUB_IMPORT_BATCH]);
  assert.deepStrictEqual(storage.kept.get('acct:0007'), { friends: [], seen: new Date(7) });
  // now it serves: a second import is refused unless forced
  assert.deepEqual(await importHubEntries(storage, { check: true }), { status: 200, answer: { serving: true } });
  assert.deepEqual(await importHubEntries(storage, { entries: [['acct:0007', 'later']] }), { status: 409, answer: { error: 'serving' } });
  assert.deepEqual(await importHubEntries(storage, { entries: [['acct:0007', 'later']], force: true }), { status: 200, answer: { put: 1 } });
  for (const bad of [{}, { entries: 'x' }, { entries: [['', 1]] }, { entries: [['k']] }, { entries: [[1, 2]] }]) {
    assert.equal((await importHubEntries(storage, bad)).status, 400, JSON.stringify(bad));
  }
});

test("Cloudflare's hub is read a page at a time from the first key, and a door that answers wrong stops the read", async () => {
  const pages = new Map([
    ['', { entries: [['acct:a', 1], ['acct:b', 2]], next: 'acct:b' }],
    ['acct:b', { entries: [['relaycfg', { leaseDoor: 'on' }], ['sdslot', 9]], next: null }],
  ]);
  /** @type {string[]} */
  const asked = [];
  const fetchPage = async (/** @type {string} */ url) => {
    asked.push(url);
    const after = new URL(url).searchParams.get('after') ?? '';
    return new Response(JSON.stringify(pages.get(after)), { status: 200 });
  };
  const entries = await readHub({ origin: 'https://relay.example', fetchPage });
  assert.deepEqual(asked, [`https://relay.example${HUB_EXPORT_PATH}`, `https://relay.example${HUB_EXPORT_PATH}?after=acct%3Ab`]);
  assert.deepEqual(entries.map(([key]) => key), ['acct:a', 'acct:b', 'relaycfg', 'sdslot']);
  assert.deepEqual(keyKinds(entries), [['acct', 2], ['relaycfg', 1], ['sdslot', 1]]);
  await assert.rejects(readHub({ origin: 'https://x', fetchPage: async () => new Response('', { status: 404 }) }), /answered 404/);
  const backwards = async (/** @type {string} */ url) => new Response(JSON.stringify(new URL(url).searchParams.get('after') ? { entries: [['a', 1]], next: 'a' } : { entries: [['b', 1]], next: 'b' }), { status: 200 });
  await assert.rejects(readHub({ origin: 'https://x', fetchPage: backwards }), /went back/);
});

test("the Abyss Dungeons' slots: each lane's highest kill from live's database, laid under the hub's own, and the copy read only once it is whole", () => {
  const folder = mkdtempSync(join(tmpdir(), 'hub-copy-'));
  try {
    const databasePath = join(folder, 'live.sqlite');
    const database = new DatabaseSync(databasePath);
    database.exec('CREATE TABLE sd_kills (slot INTEGER, account TEXT, PRIMARY KEY (slot, account))');
    for (const slot of [5, 9, 9, 2 * SD_LANE_SPAN + 3, 2 * SD_LANE_SPAN + 1]) database.prepare('INSERT OR IGNORE INTO sd_kills VALUES (?, ?)').run(slot, `a${Math.random()}`);
    database.close();
    const floors = abyssSlotFloors(databasePath);
    assert.deepEqual([...floors], [['sdslot', 9], ['sdslot:2', 2 * SD_LANE_SPAN + 3]]);
    // the hub's own lane 0 is higher (a Hollow rose and nobody broke it yet) and stands; lane 2's is lower and rises
    const merged = withSlotFloors([['sdslot', encodeStored(12)], ['sdslot:2', encodeStored(2 * SD_LANE_SPAN)], ['acct:a', 1]], floors);
    assert.deepEqual(merged, [['sdslot', 12], ['sdslot:2', 2 * SD_LANE_SPAN + 3], ['acct:a', 1]]);
    assert.deepEqual(withSlotFloors([], floors), [...floors], 'with no copy, the slots alone');

    assert.equal(readHubCopy(folder), null, 'no copy');
    writeHub(folder, [['acct:a', encodeStored(new Map([['x', 1]]))]]);
    assert.deepEqual(readHubCopy(folder), [['acct:a', encodeStored(new Map([['x', 1]]))]]);
    writeFileSync(join(folder, 'relay.env'), 'IDENTITY_PUBLIC_KEY=x\nRELAY_PEER_KEY=peer-key\n');
    assert.equal(relayKeyOf(join(folder, 'relay.env')), 'peer-key');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("the import goes through the relay's door with its key, asks first, and stops at a hub that serves unless forced", async () => {
  const hub = storageStandIn();
  /** @type {string[]} */
  const keys = [];
  const post = async (/** @type {string} */ url, /** @type {RequestInit} */ init) => {
    assert.equal(new URL(url).pathname, HUB_IMPORT_PATH);
    keys.push(/** @type {Record<string, string>} */ (init.headers)['x-dfo-relay-key']);
    const { status, answer } = await importHubEntries(hub, JSON.parse(String(init.body)));
    return new Response(JSON.stringify(answer), { status });
  };
  const entries = Array.from({ length: 5000 }, (_, i) => /** @type {[string, unknown]} */ ([`acct:${i}`, i]));
  assert.equal(await importHub({ entries, key: 'peer-key', door: 'http://door', post }), 5000);
  assert.ok(keys.every((key) => key === 'peer-key') && keys.length === 4, 'a check, then 2,048 at a time');
  await assert.rejects(importHub({ entries, key: 'peer-key', door: 'http://door', post }), /serves accounts already/);
  assert.equal(await importHub({ entries: entries.slice(0, 3), key: 'peer-key', door: 'http://door', post, force: true }), 3);
});

test("the relay's door takes the import behind its key alone, and the swap carries the hub before any player comes", () => {
  const entry = read('infra/relay/relayEntry.js');
  assert.ok(HUB_IMPORT_PATH.startsWith('/__dfo/'), 'a door route: Caddy answers /__ with a 404, and the public socket clears the key');
  const door = entry.slice(entry.indexOf('function doorAnswer('), entry.indexOf('export class Room'));
  assert.ok(door.indexOf('sameKey(') < door.indexOf('HUB_IMPORT_PATH'), 'the key is checked first');
  assert.match(door, /rooms\.get\(rooms\.idFromName\(SOCIAL_ROOM\)\)\.fetch\(/, 'to the hub');
  assert.match(entry, /if \(new URL\(request\.url\)\.pathname !== HUB_IMPORT_PATH\) return super\.fetch\(request\);/, "every other request is the relay's");
  const swap = read('infra/live-move/live-swap.sh');
  assert.match(swap, /\[ -f "\$LIVE_HUB_DIRECTORY\/hub\.done" \] \|\| \[ "\$\{HUB_COPY:-\}" = skip \] \|\|\n {2}fail /, 'no swap without the copy, unless told');
  const started = swap.indexOf('systemctl start $GAME_UNIT-gs $GAME_UNIT-relay.target');
  const carried = swap.indexOf('hubImport.mjs');
  const restarted = swap.indexOf('systemctl restart $GAME_UNIT-relay.target');
  assert.ok(started > 0 && started < carried && carried < restarted, 'the relay up, the hub carried, the relay started again');
  assert.ok(swap.indexOf('fail "no copy of the hub') < swap.indexOf('systemctl stop'), 'checked before the game stops');
});
