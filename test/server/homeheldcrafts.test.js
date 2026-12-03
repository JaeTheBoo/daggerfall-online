// The crafts whose last word was still the page's, played through a character's home with `claims` on and the real
// judge behind it: the Codex's imprint asked of the codex the home's save holds. An honest player asks as the page asks
// and keeps what the server made: the home lays it at once, the page lays the same answer, and the next checkpoint
// keeps it. A cheating player that names a record its codex has not, pays short, says its own codex or keeps its own
// copy of the piece is refused. The home's state and sockets are fakes; the vault, the account service and the judge
// are real.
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
import { restoreModSaveRecords } from '../../src/systems/modSaveData.js';
import { _resetCodexForTests } from '../../src/systems/loot/lootCodex.js';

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
const shardsOf = (/** @type {any} */ save) => (save.items ?? []).filter(isWelkyndShard).reduce((n, it) => n + countOf(it), 0);
const pieceOf = (/** @type {any} */ save, /** @type {string} */ uid) => (save.items ?? []).find((it) => it?.uid === uid && !stacks(it)) ?? null;
const pieces = (/** @type {any} */ s) => JSON.stringify((s.items ?? []).filter((it) => it?.group !== 'Currency').map((it) => ({ ...it, equipSlot: undefined })));

/** A home with `claims` on, holding `items` and `gold` and the save's `modData` `mods`, its character seated in a shop,
 *  the real judge behind it. Each judge request is kept (`asked`). */
async function homeIn(/** @type {any[]} */ items, gold = 10_000, mods = {}) {
  _resetForTests();
  setPref('lootRarity', true);
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: gold, items });
  const A = await standHome('on', { ...snapshotPlayer(sheet), modData: mods });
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
  const lay = (/** @type {any} */ did) => {
    if (did?.pc) craftLaid(page, did.pc);
    page.goldPieces += did?.own?.c ?? 0;
  };
  return { ...A, ask, asked, page, lay };
}
/** A codex as a save keeps it, with the Legendaries `ids` found. */
const codexOf = (/** @type {string[]} */ ids) => ({ [CODEX_SAVE_VENDOR]: { legendary: Object.fromEntries(ids.map((id) => [id, 3])), aetheric: {}, gilded: {} } });

test("imprint: a Rare takes a found Legendary's power at the home, its shards and gold spent there; the page lays the server's piece (mutants: the codex the page's; the imprint not worked at the home)", { skip }, async () => {
  const X = await homeIn([rare(U(1)), welkyndShards(25)], 6_000, codexOf(['nightwhisper']));
  // the page says an empty codex of its own on the act: the judge reads the save's, which has the record
  const did = await X.ask('imprint', { u: U(1), x: 'nightwhisper', cx: { legendary: {} } });
  assert.equal(did?.ok, true, JSON.stringify(did));
  const held = X.kept();
  assert.equal(pieceOf(held, U(1)).imprint, 'nightwhisper');
  assert.equal(shardsOf(held), 25 - IMPRINT_PRICE.shards);
  assert.equal(held.goldPieces, 6_000 - IMPRINT_PRICE.gold);
  assert.deepEqual(did.pc.b.map((/** @type {any} */ it) => it.uid), [U(1)]);
  X.lay(did);
  const after = await X.checkpoint(X.page);
  assert.equal(pieces(after), pieces(held), "the page's checkpoint keeps the home's pieces");
  assert.equal(after.goldPieces, held.goldPieces);
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});

test('imprint: a cheating page is refused - a record its codex has not, a purse or shards too thin, its own imprint told and saved (mutants: the codex read from the act)', { skip }, async () => {
  const X = await homeIn([rare(U(1)), rare(U(2), 9), welkyndShards(20)], 5_000, codexOf(['nightwhisper']));
  // a Legendary the page says it found but the save's codex has not: and the page sends a codex that has it
  const unfound = await X.ask('imprint', { u: U(1), x: 'wyrmbane', cx: { legendary: { wyrmbane: 1 } } });
  assert.equal(unfound?.ok, false, JSON.stringify(unfound));
  assert.equal(pieceOf(X.kept(), U(1)).imprint, undefined);
  assert.equal(shardsOf(X.kept()), 20);
  // the page imprints on its own, tells the home and saves it
  const forged = structuredClone(pieceOf(X.page, U(2)));
  forged.imprint = 'nightwhisper';
  await X.send({ t: 'pack', q: 1, us: [{ i: U(51), it: forged }] });
  assert.equal(X.ws.last('packed').us[0].ok, false, "the page's own imprint is refused");
  X.page.items = X.page.items.map((/** @type {any} */ it) => (it?.uid === U(2) ? forged : it));
  const put = await X.checkpoint(X.page);
  assert.equal(pieceOf(put, U(2)).imprint, undefined, 'and put back as the home holds it');
  // one honest imprint spends all twenty shards: the next one is refused for want of them and of gold
  assert.equal((await X.ask('imprint', { u: U(1), x: 'nightwhisper' }))?.ok, true);
  const poor = await X.ask('imprint', { u: U(2), x: 'nightwhisper' });
  assert.equal(poor?.ok, false, JSON.stringify(poor));
  assert.equal(pieceOf(X.kept(), U(2)).imprint, undefined);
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

test("the Reforge's imprint press played through a home: it asks the realm, and the page's piece is the server's (mutants: the press imprints on the page)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    setCraftDoor(null);
    _resetCodexForTests();
  });
  setCraftDoor({ served: craftServed, presses: craftPresses });
  const X = await homeIn([rare(U(1)), welkyndShards(20)], 5_000, codexOf(['nightwhisper']));
  // the page's codex is the save's, as a load restores it, so the window offers the record
  restoreModSaveRecords(codexOf(['nightwhisper']));
  const me = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), structuredClone(X.page));
  setActHome(sessionOf(X, me), me);
  const presses = craftDoorPresses({ payer: () => me, imprint: () => ({ ok: true }) });
  const done = await new Promise((res) => {
    const r = presses.imprint(pieceOf(me, U(1)), 'nightwhisper');
    if (r && typeof r.then === 'function') r.then(res);
    else res(r);
  });
  assert.equal(/** @type {any} */ (done).ok, true, JSON.stringify(done));
  assert.equal(pieceOf(me, U(1)).imprint, 'nightwhisper', "the page's Rare is the one the server imprinted");
  assert.equal(shardsOf(me), 0);
  assert.equal(me.goldPieces, 0);
  assert.equal(pieces(await X.checkpoint(me)), pieces(X.kept()));
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});
