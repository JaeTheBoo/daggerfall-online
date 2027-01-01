// The imprint gem played through a character's home with `claims` on and the real judge behind it. A Legendary, shards,
// gold and one fine gem make a gem of its power, and the gem is set in a Rare for good: the home lays each answer at
// once, the page lays the same, and the next checkpoint keeps it. A page that makes or sets a gem on its own, names one
// it does not hold or pays short is refused. The imprints a character held as a count turn into bound gems, and a
// record from before they were counted gets one of each Legendary its codex found, once, at its boot. The home's state
// and sockets are fakes; the vault, the account service and the judge are real.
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
import { gemKindOf } from '../../src/systems/loot/lootRarity.js';
import { isImprintGem } from '../../src/systems/loot/imprintGem.js';
import { welkyndShards, isWelkyndShard } from '../../src/systems/gate/gateSpoils.js';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { stacks, countOf } from '../../src/net/realm/pieceBook.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { craftPresses, craftServed, imprintTurnAsk } from '../../src/systems/item/craftAsk.js';
import { setCraftDoor, craftDoorPresses } from '../../src/systems/item/craftDoor.js';
import { CODEX_SAVE_VENDOR, IMPRINT_PRICE, IMPRINTS_TURNED_MOST } from '../../src/systems/loot/lootImprint.js';
import { imprintGem, legendary as legendaryOf, makings, masterWork, rareWeapon } from '../imprintPieces.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** A building of a Bay town, where the Reforge's works are asked (homeservices.test.js's shop). */
const SHOP = `interior:m233992630.${266 + 3 * 0x1000000}`;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** A known Rare longsword with the id `uid` and `sockets`. */
const rare = (/** @type {string} */ uid, sockets = ['empty']) => Object.assign(rareWeapon('', { sockets }), { uid });
/** A known Legendary of record `id`, with the id `uid`. */
const legendary = (/** @type {string} */ uid, id = 'nightwhisper', marks = {}) =>
  Object.assign(legendaryOf(id), { uid, ...marks });
/** An imprint gem of Legendary `id`, with the id `uid`. */
const gem = (/** @type {string} */ uid, id = 'nightwhisper') => Object.assign(imprintGem(id), { uid });
/** The imprint gems of a save: each one's power, and whether it is bound. */
const gemsOf = (/** @type {any} */ save) =>
  (save.items ?? []).filter(isImprintGem).map((/** @type {any} */ it) => [it.imprint, it.bound === true]);
const shardsOf = (/** @type {any} */ save) =>
  (save.items ?? []).filter(isWelkyndShard).reduce((n, it) => n + countOf(it), 0);
const pieceOf = (/** @type {any} */ save, /** @type {string} */ uid) =>
  (save.items ?? []).find((it) => it?.uid === uid && !stacks(it)) ?? null;
const pieces = (/** @type {any} */ s) =>
  JSON.stringify(
    (s.items ?? []).filter((it) => it?.group !== 'Currency').map((it) => ({ ...it, equipSlot: undefined })),
  );
/** A codex as a save keeps it, with the Legendaries `ids` found. */
const codexOf = (/** @type {string[]} */ ids) => ({
  [CODEX_SAVE_VENDOR]: { legendary: Object.fromEntries(ids.map((id) => [id, 3])), aetheric: {}, gilded: {} },
});
/** A live sheet holding `items` and `gold`, as a page's player is. */
const sheetOf = (/** @type {any[]} */ items, gold = 10_000) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: gold,
    items,
  });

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

test(
  "a Legendary is made into a gem at the home with its price, the gem is set there in a Rare for nothing, and the page lays the server's answers",
  { skip },
  async () => {
    const X = await homeIn([legendary(U(3)), rare(U(1)), ...makings(25, 'perfect-jade')], 6_000);
    const made = await X.ask('imprintMake', { u: U(3), g: 'perfect-jade' });
    assert.equal(made?.ok, true, JSON.stringify(made));
    assert.deepEqual(gemsOf(X.kept()), [['nightwhisper', false]], 'the home holds the gem');
    assert.equal(pieceOf(X.kept(), U(3)), null, 'and the Legendary is gone');
    assert.equal(
      X.kept().items.some((/** @type {any} */ it) => gemKindOf(it)),
      false,
      'with the gem its power went in',
    );
    assert.deepEqual(
      [shardsOf(X.kept()), X.kept().goldPieces],
      [25 - IMPRINT_PRICE.shards, 6_000 - IMPRINT_PRICE.gold],
    );
    X.lay(made);
    const held = X.page.items.find(isImprintGem);
    assert.match(held.uid, /^[0-9a-f]{16}$/, 'the server gave it an id, by which the ledger follows it');
    const did = await X.ask('imprintSet', { u: U(1), g: held.uid });
    assert.equal(did?.ok, true, JSON.stringify(did));
    const kept = X.kept();
    assert.deepEqual([pieceOf(kept, U(1)).imprint, gemsOf(kept)], ['nightwhisper', []], 'the gem is in the piece');
    assert.equal(kept.goldPieces, 6_000 - IMPRINT_PRICE.gold, 'setting costs nothing');
    X.lay(did);
    const after = await X.checkpoint(X.page);
    assert.equal(pieces(after), pieces(kept), "the page's checkpoint keeps the home's pieces");
    assert.equal(after.goldPieces, kept.goldPieces);
    assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
  },
);

test('a bound Legendary makes a bound gem at the home, and the piece it is set in is bound', { skip }, async () => {
  const X = await homeIn([legendary(U(3), 'nightwhisper', { bound: true }), rare(U(1)), ...makings()]);
  X.lay(await X.ask('imprintMake', { u: U(3), g: 'flawless-ruby' }));
  assert.deepEqual(gemsOf(X.kept()), [['nightwhisper', true]]);
  assert.equal((await X.ask('imprintSet', { u: U(1), g: X.page.items.find(isImprintGem).uid ?? '' }))?.ok, true);
  assert.equal(pieceOf(X.kept(), U(1)).bound, true);
});

test(
  'what the home refuses: a piece that is no Legendary, a poor gem, a short price, a gem it does not hold, a second power, a piece with no socket',
  { skip },
  async () => {
    const X = await homeIn(
      [legendary(U(3)), rare(U(1)), rare(U(2), []), gem(U(7)), gem(U(8), 'graveward'), ...makings(19)],
      5_000,
    );
    const refused = async (/** @type {string} */ k, /** @type {any} */ a, /** @type {string} */ why) =>
      assert.equal((await X.ask(k, a))?.ok, false, why);
    await refused('imprintMake', { u: U(1), g: 'flawless-ruby' }, 'a Rare');
    await refused('imprintMake', { u: U(3), g: 'ruby' }, 'a gem not fine enough');
    await refused('imprintMake', { u: U(3), g: 'perfect-ruby' }, 'a gem it does not hold');
    await refused('imprintMake', { u: U(3), g: 'flawless-ruby' }, '19 shards');
    await refused('imprintSet', { u: U(1), g: U(9) }, 'an imprint gem it does not hold');
    await refused('imprintSet', { u: U(1), g: U(3) }, 'a Legendary as the gem');
    await refused('imprintSet', { u: U(2), g: U(7) }, 'a piece with no socket');
    assert.equal((await X.ask('imprintSet', { u: U(1), g: U(7) }))?.ok, true);
    await refused('imprintSet', { u: U(1), g: U(8) }, 'a second power');
    const kept = X.kept();
    assert.deepEqual(
      [shardsOf(kept), kept.goldPieces, gemsOf(kept)],
      [19, 5_000, [['graveward', false]]],
      'nothing else taken',
    );
    assert.ok(pieceOf(kept, U(3)));
  },
);

test("a gem is set in a Master's work at the home, in an older one too, and the page's checkpoint keeps it", { skip }, async () => {
  const works = [false, true].map((isOlder, n) =>
    Object.assign(masterWork('longsword:daedric', { isOlder, sockets: ['empty'] }), { uid: U(n + 1) }),
  );
  const X = await homeIn([...works, gem(U(7)), gem(U(8), 'graveward')]);
  for (const [piece, power] of [
    [U(1), U(7)],
    [U(2), U(8)],
  ]) {
    const did = await X.ask('imprintSet', { u: piece, g: power });
    assert.equal(did?.ok, true, JSON.stringify(did));
    X.lay(did);
  }
  const kept = X.kept();
  assert.deepEqual(
    [U(1), U(2)].map((uid) => [pieceOf(kept, uid).rarity, pieceOf(kept, uid).imprint]),
    [
      ['rare', 'nightwhisper'],
      ['legendary', 'graveward'],
    ],
  );
  assert.deepEqual(gemsOf(kept), [], 'both gems are spent');
  assert.equal(pieces(await X.checkpoint(X.page)), pieces(kept));
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});

test('a gem or a power a page made on its own is refused and put back', { skip }, async () => {
  const X = await homeIn([rare(U(2)), ...makings()], 9_000);
  const forged = structuredClone(pieceOf(X.page, U(2)));
  forged.imprint = 'nightwhisper';
  await X.send({ t: 'pack', q: 1, us: [{ i: U(51), it: forged }] });
  assert.equal(X.ws.last('packed').us[0].ok, false, "the page's own imprint is refused");
  X.page.items = [...X.page.items.map((/** @type {any} */ it) => (it?.uid === U(2) ? forged : it)), gem(U(9))];
  const put = await X.checkpoint(X.page);
  assert.deepEqual([pieceOf(put, U(2)).imprint, gemsOf(put)], [undefined, []], 'the save is as the home holds it');
});

test(
  "the imprints held as a count turn into bound gems at the home, some at a time; a page's own count is not read",
  { skip },
  async () => {
    const X = await homeIn([], 0, {
      charges: { nightwhisper: IMPRINTS_TURNED_MOST, wyrmbane: 2 },
      mods: codexOf(['graveward']),
    });
    X.page.imprintCharges = { graveward: 50 };
    assert.deepEqual(
      (await X.checkpoint(X.page)).imprintCharges,
      { nightwhisper: IMPRINTS_TURNED_MOST, wyrmbane: 2 },
      "the count is the home's",
    );
    assert.equal((await X.ask('imprintTurn', {}))?.ok, true);
    assert.equal(gemsOf(X.kept()).length, IMPRINTS_TURNED_MOST);
    const last = await X.ask('imprintTurn', {});
    assert.deepEqual([last?.ok, last?.set?.imprintCharges], [true, {}]);
    const gems = gemsOf(X.kept());
    assert.equal(gems.length, IMPRINTS_TURNED_MOST + 2);
    assert.ok(gems.every(([id, isBound]) => isBound && id !== 'graveward'));
    assert.equal((await X.ask('imprintTurn', {}))?.ok, false, 'none is left');
  },
);

test(
  "the boot counts a record from before imprints were counted: one imprint of each Legendary its codex found, and a record that carries a count is never counted again (mutants: the restore's count)",
  { skip },
  () => {
    const bootOf = (/** @type {any} */ save) =>
      judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'c1', k: 'boot', save })), /** @type {any} */ (judgeCtx))
        .body;
    const save = { ...snapshotPlayer(sheetOf([])), modData: codexOf(['nightwhisper', 'wyrmbane']) };
    delete save.imprintCharges;
    const first = bootOf(save);
    assert.equal(first.ok, true, JSON.stringify(first));
    assert.deepEqual(first.set.imprintCharges, { nightwhisper: 1, wyrmbane: 1 });
    assert.deepEqual(
      bootOf({ ...save, imprintCharges: {} }).set.imprintCharges,
      {},
      'counted already: the codex is not read',
    );
    assert.deepEqual(bootOf({ ...save, imprintCharges: { wyrmbane: 3 } }).set.imprintCharges, { wyrmbane: 3 });
    assert.deepEqual(bootOf({ ...save, modData: {} }).set.imprintCharges, {}, 'a codex with none found: none');
  },
);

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

test(
  "the Reforge's Make Gem and Set Gem and the turning of old imprints played through a home: each asks the realm, and the page's pieces are the server's (mutants: the presses work on the page)",
  { skip },
  async (t) => {
    t.after(() => {
      setActHome(null);
      setCraftDoor(null);
    });
    setCraftDoor({ served: craftServed, presses: craftPresses });
    const X = await homeIn([legendary(U(3)), rare(U(1)), ...makings(20)], 5_000, { charges: { wyrmbane: 1 } });
    const me = Object.assign(sheetOf([]), structuredClone(X.page));
    setActHome(sessionOf(X, me), me);
    const presses = craftDoorPresses({
      payer: () => me,
      imprintMake: () => ({ ok: true }),
      imprintSet: () => ({ ok: true }),
    });
    const made = await pressed(presses.imprintMake(pieceOf(me, U(3)), 'flawless-ruby'));
    assert.equal(made.ok, true, JSON.stringify(made));
    assert.equal(pieceOf(me, U(3)), null, "the page's Legendary is gone as the server's is");
    assert.deepEqual([shardsOf(me), me.goldPieces, gemsOf(me)], [0, 0, [['nightwhisper', false]]]);
    const done = await pressed(presses.imprintSet(pieceOf(me, U(1)), me.items.find(isImprintGem)));
    assert.equal(done.ok, true, JSON.stringify(done));
    assert.deepEqual(
      [pieceOf(me, U(1)).imprint, gemsOf(me)],
      ['nightwhisper', []],
      "the page's Rare is the one the server set it in",
    );
    assert.equal(await imprintTurnAsk(me), 1, 'one imprint turned');
    assert.deepEqual([me.imprintCharges, gemsOf(me)], [{}, [['wyrmbane', true]]]);
    assert.equal(await imprintTurnAsk(me), 0);
    assert.equal(pieces(await X.checkpoint(me)), pieces(X.kept()));
    assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
  },
);
