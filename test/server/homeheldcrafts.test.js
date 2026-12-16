// The imprint played through a character's home with `claims` on and the real judge behind it. A Legendary destroyed
// gives one imprint of its power, and a Rare imprinted spends one: the count is a server field only those acts move, so
// the home lays each answer at once, the page lays the same, and the next checkpoint keeps it. A cheating page that
// names an imprint it does not hold, says its own codex or count, pays short or keeps its own copy of a piece is
// refused. A record from before imprints were counted gets one of each Legendary its codex found, once, at its boot.
// The home's state and sockets are fakes; the vault, the account service and the judge are real.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { welkyndShards, isWelkyndShard } from '../../src/systems/gate/gateSpoils.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { stacks, countOf } from '../../src/net/realm/pieceBook.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { craftPresses, craftServed } from '../../src/systems/item/craftAsk.js';
import { setCraftDoor, craftDoorPresses } from '../../src/systems/item/craftDoor.js';
import { CODEX_SAVE_VENDOR, IMPRINT_PRICE } from '../../src/systems/loot/lootImprint.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** A building of a Bay town, where the Reforge's works are asked (homeservices.test.js's shop). */
const SHOP = `interior:m233992630.${266 + 3 * 0x1000000}`;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const lcg = (/** @type {number} */ seed) => () => {
  seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  return (seed >>> 8) / 0x800000;
};
/** A known Rare longsword with the id `uid`. */
const rare = (/** @type {string} */ uid, seed = 1) => Object.assign(LR.applyRarity(createWeapon(120, 1), 'rare', lcg(seed)), { isIdentified: true, uid });
/** A known Legendary of record `id`, with the id `uid`. */
const legendary = (/** @type {string} */ uid, id = 'nightwhisper') => {
  const record = LR.legendaryById(id);
  return Object.assign(LR.applyRarity(createWeapon(record.templates?.[0] ?? 113, 1), 'legendary', lcg(1), [record]), { isIdentified: true, uid });
};
const shardsOf = (/** @type {any} */ save) => (save.items ?? []).filter(isWelkyndShard).reduce((n, it) => n + countOf(it), 0);
const pieceOf = (/** @type {any} */ save, /** @type {string} */ uid) => (save.items ?? []).find((it) => it?.uid === uid && !stacks(it)) ?? null;
const pieces = (/** @type {any} */ s) => JSON.stringify((s.items ?? []).filter((it) => it?.group !== 'Currency').map((it) => ({ ...it, equipSlot: undefined })));
/** A codex as a save keeps it, with the Legendaries `ids` found. */
const codexOf = (/** @type {string[]} */ ids) => ({ [CODEX_SAVE_VENDOR]: { legendary: Object.fromEntries(ids.map((id) => [id, 3])), aetheric: {}, gilded: {} } });
/** A live sheet holding `items` and `gold`, as a page's player is. */
const sheetOf = (/** @type {any[]} */ items, gold = 10_000) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: gold, items });

/** A home with `claims` on, holding `items`, `gold` and the imprints `charges`, its save's `modData` `mods`, its
 *  character seated in a shop, the real judge behind it. Each judge request is kept (`asked`). */
async function homeIn(/** @type {any[]} */ items, gold = 10_000, { charges = {}, mods = {} } = {}) {
  _resetForTests();
  setPref('lootRarity', true);
  const A = await standHome('on', { ...snapshotPlayer(sheetOf(items, gold)), imprintCharges: charges, modData: mods });
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  /** @type {any[]} */
  const asked = [];
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      const bytes = new Uint8Array(await req.arrayBuffer());
      asked.push(JSON.parse(Buffer.from(bytes).toString('utf8')));
      return Response.json(judgeBody(bytes, /** @type {any} */ (judgeCtx)).body);
    },
  };
  await A.home._seat(SHOP, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { i: U(1000 + n), ...a } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  const page = structuredClone(A.kept());
  /** The page's half of an answer: its pieces laid, its gold, and the server's fields it carries. */
  const lay = (/** @type {any} */ did) => {
    if (did?.pc) craftLaid(page, did.pc);
    page.goldPieces += did?.own?.c ?? 0;
    Object.assign(page, did?.set ?? {});
  };
  return { ...A, ask, asked, page, lay };
}

test("imprint: a Legendary destroyed at the home gives one imprint of its power, and a Rare spends it there with its shards and gold; the page lays the server's answer (mutants: no gain rule; the count not the act's)", { skip }, async () => {
  const X = await homeIn([legendary(U(3)), rare(U(1)), welkyndShards(25)], 6_000);
  const gained = await X.ask('imprintGain', { u: U(3) });
  assert.equal(gained?.ok, true, JSON.stringify(gained));
  assert.deepEqual(X.kept().imprintCharges, { nightwhisper: 1 }, 'the home holds the imprint');
  assert.equal(pieceOf(X.kept(), U(3)), null, 'and the Legendary is gone');
  assert.deepEqual([gained.pc.x, gained.set.imprintCharges], [[U(3)], { nightwhisper: 1 }]);
  X.lay(gained);
  const did = await X.ask('imprint', { u: U(1), x: 'nightwhisper' });
  assert.equal(did?.ok, true, JSON.stringify(did));
  const held = X.kept();
  assert.equal(pieceOf(held, U(1)).imprint, 'nightwhisper');
  assert.deepEqual(held.imprintCharges, {}, 'its one imprint spent');
  assert.equal(shardsOf(held), 25 - IMPRINT_PRICE.shards);
  assert.equal(held.goldPieces, 6_000 - IMPRINT_PRICE.gold);
  assert.deepEqual(did.pc.b.map((/** @type {any} */ it) => it.uid), [U(1)]);
  X.lay(did);
  const after = await X.checkpoint(X.page);
  assert.equal(pieces(after), pieces(held), "the page's checkpoint keeps the home's pieces");
  assert.deepEqual([after.goldPieces, after.imprintCharges], [held.goldPieces, {}]);
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});

test('imprint: imprints stack, one a Legendary destroyed, and each Rare spends one', { skip }, async () => {
  const X = await homeIn([legendary(U(3)), legendary(U(4)), legendary(U(5), 'wyrmbane'), rare(U(1)), rare(U(2), 9), welkyndShards(60)], 20_000, { charges: { nightwhisper: 1 } });
  for (const u of [U(3), U(4), U(5)]) assert.equal((await X.ask('imprintGain', { u }))?.ok, true);
  assert.deepEqual(X.kept().imprintCharges, { nightwhisper: 3, wyrmbane: 1 });
  assert.equal((await X.ask('imprint', { u: U(1), x: 'nightwhisper' }))?.ok, true);
  assert.equal((await X.ask('imprint', { u: U(2), x: 'nightwhisper' }))?.ok, true);
  assert.deepEqual(X.kept().imprintCharges, { nightwhisper: 1, wyrmbane: 1 });
});

test('imprint: a cheating page is refused - an imprint it does not hold, its own codex or count said, a purse too thin, a piece that is no Legendary destroyed, its own imprint told and saved (mutants: the count the page\'s)', { skip }, async () => {
  const X = await homeIn([rare(U(1)), rare(U(2), 9), welkyndShards(20)], 5_000, { mods: codexOf(['nightwhisper', 'wyrmbane']) });
  // a codex that found the record, in the save and on the act, holds no imprint of it
  const unheld = await X.ask('imprint', { u: U(1), x: 'nightwhisper', cx: { legendary: { nightwhisper: 1 } } });
  assert.equal(unheld?.ok, false, JSON.stringify(unheld));
  assert.equal(pieceOf(X.kept(), U(1)).imprint, undefined);
  assert.equal(shardsOf(X.kept()), 20);
  // the page says a count of its own at a checkpoint: the home keeps its own and tells it
  X.page.imprintCharges = { nightwhisper: 5 };
  const told = await X.checkpoint(X.page);
  assert.deepEqual(told.imprintCharges, {}, 'the count is the home\'s');
  assert.equal((await X.ask('imprint', { u: U(1), x: 'nightwhisper' }))?.ok, false, 'and an imprint is still refused');
  // a Rare named as the Legendary to destroy
  assert.equal((await X.ask('imprintGain', { u: U(2) }))?.ok, false);
  assert.ok(pieceOf(X.kept(), U(2)), 'nothing destroyed');
  // the page imprints on its own, tells the home and saves it
  const forged = structuredClone(pieceOf(X.page, U(2)));
  forged.imprint = 'nightwhisper';
  await X.send({ t: 'pack', q: 1, us: [{ i: U(51), it: forged }] });
  assert.equal(X.ws.last('packed').us[0].ok, false, "the page's own imprint is refused");
  X.page.items = X.page.items.map((/** @type {any} */ it) => (it?.uid === U(2) ? forged : it));
  const put = await X.checkpoint(X.page);
  assert.equal(pieceOf(put, U(2)).imprint, undefined, 'and put back as the home holds it');
});

test('imprint: a purse too thin keeps the imprint held', { skip }, async () => {
  const X = await homeIn([rare(U(1)), welkyndShards(19)], 5_000, { charges: { nightwhisper: 1 } });
  const poor = await X.ask('imprint', { u: U(1), x: 'nightwhisper' });
  assert.equal(poor?.ok, false, JSON.stringify(poor));
  assert.deepEqual([pieceOf(X.kept(), U(1)).imprint, X.kept().imprintCharges], [undefined, { nightwhisper: 1 }]);
});

test("the boot counts a record from before imprints were counted: one imprint of each Legendary its codex found, and a record that carries a count is never counted again (mutants: the restore's count)", { skip }, () => {
  const bootOf = (/** @type {any} */ save) =>
    judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'c1', k: 'boot', save })), /** @type {any} */ (judgeCtx)).body;
  const save = { ...snapshotPlayer(sheetOf([])), modData: codexOf(['nightwhisper', 'wyrmbane']) };
  delete save.imprintCharges;
  const first = bootOf(save);
  assert.equal(first.ok, true, JSON.stringify(first));
  assert.deepEqual(first.set.imprintCharges, { nightwhisper: 1, wyrmbane: 1 });
  assert.deepEqual(bootOf({ ...save, imprintCharges: {} }).set.imprintCharges, {}, 'counted already: the codex is not read');
  assert.deepEqual(bootOf({ ...save, imprintCharges: { wyrmbane: 3 } }).set.imprintCharges, { wyrmbane: 3 });
  assert.deepEqual(bootOf({ ...save, modData: {} }).set.imprintCharges, {}, 'a codex with none found: none');
});

/** The page's session for `X`'s home, as realmHome.js asks it: each act a frame, the gold change placed on `me`. */
function sessionOf(/** @type {any} */ X, /** @type {any} */ me) {
  let n = 500;
  return {
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      const did = X.ws.all('did').find((f) => f.n === n);
      me.goldPieces += did?.own?.c ?? 0;
      return settled(did, false);
    },
  };
}
/** What a press answers, a promise or not. @param {any} r */
const pressed = (r) => (r && typeof r.then === 'function' ? r : Promise.resolve(r));

test("the Reforge's Gain Imprint and Imprint presses played through a home: each asks the realm, and the page's pieces and imprints are the server's (mutants: the presses work on the page)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    setCraftDoor(null);
  });
  setCraftDoor({ served: craftServed, presses: craftPresses });
  const X = await homeIn([legendary(U(3)), rare(U(1)), welkyndShards(20)], 5_000);
  const me = Object.assign(sheetOf([]), structuredClone(X.page));
  setActHome(sessionOf(X, me), me);
  const presses = craftDoorPresses({ payer: () => me, imprint: () => ({ ok: true }), imprintGain: () => ({ ok: true }) });
  const gained = await pressed(presses.imprintGain(pieceOf(me, U(3))));
  assert.deepEqual(gained, { ok: true, recordId: 'nightwhisper' });
  assert.equal(pieceOf(me, U(3)), null, "the page's Legendary is gone as the server's is");
  assert.deepEqual(me.imprintCharges, { nightwhisper: 1 }, 'and its imprint is the server\'s');
  const done = await pressed(presses.imprint(pieceOf(me, U(1)), 'nightwhisper'));
  assert.equal(done.ok, true, JSON.stringify(done));
  assert.equal(pieceOf(me, U(1)).imprint, 'nightwhisper', "the page's Rare is the one the server imprinted");
  assert.deepEqual([shardsOf(me), me.goldPieces, me.imprintCharges], [0, 0, {}]);
  assert.equal(pieces(await X.checkpoint(me)), pieces(X.kept()));
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});
