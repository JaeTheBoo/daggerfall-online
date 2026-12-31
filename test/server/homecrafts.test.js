// The crafts the page once rolled with its own dice, played through a character's home with `claims` on and the real
// judge behind it (net/realm/actKinds.js CRAFT_KINDS, systems/item/itemActs.js, net/realm/craftBook.js,
// server/src/homeCrafts.js). An honest player asks the craft as the page does and keeps what the server rolled: the home
// lays it on its save at once, the page lays the same answer, and the next frame and checkpoint keep it. A cheating
// player that changes the roll, keeps its gold or its materials, crafts what it cannot pay for or tells a changed
// piece is refused. The home's state and sockets are fakes; the vault, the account service and the judge are real.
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
import { stacks, countOf, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { enchantPicked } from '../../src/systems/item/itemActs.js';
import { applyEnchantments } from '../../src/systems/enchanting.js';
import { SOUL_TRAP_TEMPLATE } from '../../src/systems/mysticism.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { ItemMakerWindow } from '../../src/ui/item/itemMakerWindow.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potions.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { templateGroups } from '../../src/systems/item/itemLaw.js';
import { createSurvivalItem } from '../../src/systems/survival/items.js';
import { TEMPLATE } from '../../src/systems/survival/food.js';
import { PotionMakerWindow } from '../../src/ui/potionMakerWindow.js';
import { potionMakerHooks } from '../../src/scenes/potionMakerHost.js';
import { mintGem } from '../../src/systems/gems.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { craftPresses, craftServed, gemReturnAsk } from '../../src/systems/item/craftAsk.js';
import { setCraftDoor, craftDoorPresses } from '../../src/systems/item/craftDoor.js';
import { xpForRank } from '../../src/net/professionLaw.js';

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
/** A known Magic or Rare longsword, every line under its band's top, with the id `uid`. */
function graded(/** @type {string} */ tier, /** @type {string} */ uid, from = 1) {
  for (let seed = from; seed < from + 400; seed++) {
    const it = Object.assign(LR.applyRarity(createWeapon(120, 1), tier, lcg(seed)), { isIdentified: true, uid });
    if (LR.honeableLines(it).length === it.affixes.length) return it;
  }
  throw new Error('no piece wholly under its tops');
}
const shardsOf = (/** @type {any} */ save) => (save.items ?? []).filter(isWelkyndShard).reduce((n, it) => n + countOf(it), 0);
const pieceOf = (/** @type {any} */ save, /** @type {string} */ uid) => (save.items ?? []).find((it) => it?.uid === uid && !stacks(it)) ?? null;

/** A home with `claims` on, holding `items` and `gold` (and the sheet's other lists in `more`), its character seated in
 *  a shop, the real judge behind it. Each judge request is kept (`asked`), so a test reads what the judge was handed. */
async function homeIn(/** @type {any[]} */ items, gold = 10_000, more = {}) {
  _resetForTests();
  setPref('lootRarity', true);
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: gold, items, ...more });
  const A = await standHome('on', snapshotPlayer(sheet));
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
  /** The page's copy of the save, as it played up to now: the home's save before any act. */
  const page = structuredClone(A.kept());
  /** The page's half of an answer: its pieces laid on the page's copy and its gold placed, as realmActs.js lays them. */
  const lay = (/** @type {any} */ did) => {
    if (did?.pc) craftLaid(page, did.pc);
    page.goldPieces += did?.own?.c ?? 0;
  };
  return { ...A, ask, asked, page, lay };
}

test('hone: the honest page asks it and keeps the server\'s roll; the home lays it at once and its checkpoint stands (mutants: the pieces not laid at the home; the seed the page\'s)', { skip }, async () => {
  const blade = graded('magic', U(1));
  const X = await homeIn([blade, welkyndShards(10)]);
  const before = blade.affixes[0].value;
  // the page's own seed is never the one the judge rolls on
  const did = await X.ask('hone', { u: U(1), x: 0, r: 'f'.repeat(64) });
  assert.equal(did?.ok, true, JSON.stringify(did));
  assert.match(X.asked.at(-1).a.r, /^[0-9a-f]{64}$/);
  assert.notEqual(X.asked.at(-1).a.r, 'f'.repeat(64), "the home's seed, never the page's");
  const held = X.kept();
  const honed = pieceOf(held, U(1));
  assert.ok(honed.affixes[0].value > before, `the line rose: ${before} -> ${honed.affixes[0].value}`);
  assert.equal(honed.honed, 1);
  assert.equal(shardsOf(held), 9, 'one shard spent at the home');
  assert.equal(held.goldPieces, 9_950, 'and the hone\'s 50 gold');
  assert.deepEqual(did.pc.b.map((it) => it.uid), [U(1)], 'the answer names the piece it changed');
  // the page lays the same answer, and its checkpoint keeps the honed piece as the server rolled it
  X.lay(did);
  assert.deepEqual(pieceOf(X.page, U(1)).affixes, honed.affixes);
  const after = await X.checkpoint(X.page);
  assert.deepEqual(pieceOf(after, U(1)).affixes, honed.affixes, 'the honed piece stands');
  assert.equal(shardsOf(after), 9);
  assert.equal(after.goldPieces, 9_950);
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
  // and the page's frame telling the piece's new power is the home's own copy
  await X.send({ t: 'pack', q: 1, us: [{ i: U(50), it: pieceOf(X.page, U(1)) }] });
  assert.deepEqual(X.ws.last('packed').us, [{ i: U(50), ok: true }]);
});

test('hone: a cheating page is refused - a hone it cannot pay for, a roll it changed, the shards and the gold it kept (mutants: a craft\'s refusal taken as a yes)', { skip }, async () => {
  const blade = graded('magic', U(1), 50);
  const X = await homeIn([blade, welkyndShards(1)], 30);
  // 30 gold, and a Magic's first hone costs 50: refused, nothing moved
  const poor = await X.ask('hone', { u: U(1), x: 0 });
  assert.equal(poor?.ok, false, JSON.stringify(poor));
  assert.deepEqual(pieceOf(X.kept(), U(1)).affixes, blade.affixes, 'the line as it was');
  assert.equal(shardsOf(X.kept()), 1);
  // a piece the pack does not hold
  const none = await X.ask('hone', { u: U(9), x: 0 });
  assert.equal(none?.ok, false);
  // the page writes the line's top on its own, tells the home, and saves it
  const forged = structuredClone(pieceOf(X.page, U(1)));
  forged.affixes[0].value = LR.affixBand(forged, 0)[1];
  await X.send({ t: 'pack', q: 1, us: [{ i: U(51), it: forged }] });
  assert.equal(X.ws.last('packed').us[0].ok, false, 'the forged roll is refused');
  X.page.items = X.page.items.map((it) => (it?.uid === U(1) ? forged : it));
  const after = await X.checkpoint(X.page);
  assert.deepEqual(pieceOf(after, U(1)).affixes, blade.affixes, 'and put back as the home holds it');
});

test('hone: a page that keeps its shards and its gold after an honest hone is held to the home\'s count', { skip }, async () => {
  const blade = graded('rare', U(1), 7);
  const X = await homeIn([blade, welkyndShards(5)]);
  const did = await X.ask('hone', { u: U(1), x: 0 });
  assert.equal(did?.ok, true, JSON.stringify(did));
  // the page lays the honed piece and keeps the shards and the gold the hone spent
  craftLaid(X.page, { b: did.pc.b });
  const after = await X.checkpoint(X.page);
  assert.equal(shardsOf(after), 3, "a Rare's first hone spent two shards, and the save holds the home's count");
  assert.equal(after.goldPieces, 9_850, "and the home's gold");
  assert.equal(pieceOf(after, U(1)).honed, 1);
});

/** A Magic blade with one socket, empty or with `gem` set. */
function socketed(/** @type {string} */ uid, /** @type {string | null} */ gem = null) {
  const it = graded('magic', uid, 20);
  it.sockets = [LR.SOCKET_EMPTY];
  if (gem) LR.setGem(it, gem);
  return it;
}
const gemsOf = (/** @type {any} */ save, /** @type {string} */ gem) =>
  (save.items ?? []).filter((it) => it?.group === 'Gems' && it.templateIndex === mintGem(gem)?.templateIndex).reduce((n, it) => n + countOf(it), 0);

/**
 * One craft played honestly: asked as the page asks it, the home's save checked by `held`, then the page lays the
 * answer and its checkpoint keeps the server's result whole, with no rule speaking.
 * @param {any} X @param {string} k @param {any} a @param {(save: any, did: any) => void} held
 */
async function honest(X, k, a, held) {
  const flags = JSON.stringify(X.home.held.flags ?? null);
  const did = await X.ask(k, a);
  assert.equal(did?.ok, true, JSON.stringify(did));
  held(X.kept(), did);
  const home = X.kept();
  X.lay(did);
  const after = await X.checkpoint(X.page);
  const mine = (/** @type {any} */ s) => JSON.stringify((s.items ?? []).filter((it) => it?.group !== 'Currency').map((it) => ({ ...it, equipSlot: undefined })));
  assert.equal(mine(after), mine(home), `${k}: the page's checkpoint keeps the home's pieces`);
  assert.equal(after.goldPieces, home.goldPieces, `${k}: and its gold`);
  assert.equal(JSON.stringify(X.home.held.flags ?? null), flags, `${k}: no rule spoke`);
  return did;
}

test('reforge: a line replaced on the home\'s seed, its shards and gold spent at the home; one the purse cannot pay is refused (mutants: the reforge not worked on the home\'s copy)', { skip }, async () => {
  const blade = graded('magic', U(1), 3);
  const line = LR.reforgeableLines(blade)[0];
  const X = await homeIn([blade, welkyndShards(2)]);
  await honest(X, 'reforge', { u: U(1), x: line }, (held) => {
    const it = pieceOf(held, U(1));
    assert.equal(LR.reforgeCount(it), 1);
    assert.notDeepEqual(it.affixes[line], blade.affixes[line], 'the line is another');
    assert.equal(shardsOf(held), 0);
    assert.equal(held.goldPieces, 9_900);
  });
  // the next costs twice: four shards the pack no longer has
  const again = await X.ask('reforge', { u: U(1), x: line });
  assert.equal(again?.ok, false, JSON.stringify(again));
});

test('imbue: a plain piece raised to Magic at the home, at its price; a page that rolls its own Magic lines is put back (mutants: the Imbue not worked on the home\'s copy)', { skip }, async () => {
  const plain = Object.assign(createWeapon(120, 1), { uid: U(1) });
  const X = await homeIn([plain, welkyndShards(2)]);
  // the page's own roll, told before any act: refused
  const mine = Object.assign(LR.applyRarity(structuredClone(plain), 'magic', lcg(4)), { isIdentified: true });
  await X.send({ t: 'pack', q: 1, us: [{ i: U(60), it: mine }] });
  assert.equal(X.ws.last('packed').us[0].ok, false, "the page's own Imbue is refused");
  const did = await honest(X, 'imbue', { u: U(1) }, (held) => {
    const it = pieceOf(held, U(1));
    assert.equal(it.rarity, 'magic');
    assert.equal(it.imbued, true);
    assert.equal(shardsOf(held), 0);
    assert.equal(held.goldPieces, 7_500);
  });
  assert.equal(did.own.c, -2_500);
});

test("gems: the ordinary gems set in a piece come back whole at the home, one the pack holds too, the sockets left open, for nothing; a piece with none is refused, and a page that keeps the setting beside the gem is put back (mutants: the return not worked on the home's copy; the stone not given)", { skip }, async () => {
  const two = socketed(U(2), 'emerald');
  two.sockets = [LR.SOCKET_EMPTY, LR.SOCKET_EMPTY];
  LR.setGem(two, 'emerald');
  LR.setGem(two, 'perfect-ruby');
  const X = await homeIn([socketed(U(1)), two, socketed(U(3), 'diamond'), { ...mintGem('diamond'), stackCount: 1 }]);
  const none = await X.ask('gemReturn', { u: U(1) });
  assert.equal(none?.ok, false, 'no gem is set in it');
  await honest(X, 'gemReturn', { u: U(2) }, (held) => {
    assert.deepEqual(pieceOf(held, U(2)).sockets, [LR.SOCKET_EMPTY, LR.SOCKET_EMPTY], 'both sockets stay, open');
    assert.deepEqual([gemsOf(held, 'emerald'), gemsOf(held, 'perfect-ruby')], [1, 1]);
    assert.equal(held.goldPieces, 10_000, 'for nothing');
  });
  const old = structuredClone(pieceOf(X.page, U(3)));
  await honest(X, 'gemReturn', { u: U(3) }, (held) => assert.equal(gemsOf(held, 'diamond'), 2, 'beside the one the pack held'));
  // a cheat keeps the piece as it was, the diamond still set, beside the diamond it was given
  X.page.items = X.page.items.map((it) => (it?.uid === U(3) ? old : it));
  const after = await X.checkpoint(X.page);
  assert.deepEqual(LR.socketGems(pieceOf(after, U(3))), [], 'the setting is put back empty');
  assert.equal(gemsOf(after, 'diamond'), 2);
  for (const gone of ['gemSet', 'gemUnset', 'gemExtract']) assert.equal((await X.ask(gone, { u: U(1), g: 'ruby' }))?.ok, false, `${gone} is no act now`);
});

test('curse: lifted at the home for its price; a curse the purse cannot pay for stands (mutants: the curse lifted on the page\'s word)', { skip }, async () => {
  const cursed = graded('rare', U(1), 11);
  assert.ok(LR.cursePiece(cursed, lcg(2)), 'cursed');
  const X = await homeIn([structuredClone(cursed)], 200);
  const poor = await X.ask('curseLift', { u: U(1) });
  assert.equal(poor?.ok, false, 'the floor is 300');
  assert.ok(LR.isCursed(pieceOf(X.kept(), U(1))));
  const Y = await homeIn([structuredClone(cursed)]);
  await honest(Y, 'curseLift', { u: U(1) }, (held) => {
    assert.ok(!LR.isCursed(pieceOf(held, U(1))), 'lifted');
    assert.ok(held.goldPieces < 10_000);
  });
});

test('salvage: the pieces out and their shards in at the home; a page that keeps a salvaged piece loses it at its checkpoint, and one that tells shards from nothing is held to the count (mutants: the pieces not taken out; the shards not laid)', { skip }, async () => {
  const X = await homeIn([graded('magic', U(1), 5), graded('rare', U(2), 9), welkyndShards(1)]);
  const kept = structuredClone(pieceOf(X.page, U(1)));
  await honest(X, 'salvage', { u: [U(1), U(2)] }, (held) => {
    assert.equal(pieceOf(held, U(1)), null);
    assert.equal(pieceOf(held, U(2)), null);
    assert.equal(shardsOf(held), 5, "one held, and a Magic's one and a Rare's three");
  });
  // the page puts the salvaged blade back and tells ten shards more
  X.page.items.push(kept);
  for (const it of X.page.items) if (isWelkyndShard(it)) it.stackCount += 10;
  const after = await X.checkpoint(X.page);
  assert.equal(pieceOf(after, U(1)), null, 'the salvaged blade is gone for good');
  assert.equal(shardsOf(after), 5, "and the shards are the home's count");
  const gone = await X.ask('salvage', { u: [U(1)] });
  assert.equal(gone?.ok, false, 'a piece salvaged is salvaged once');
});

test('fletch: a twig off the pack, two arrows into it, at the home; wood the pack does not hold makes none (mutants: the fletching not worked on the home\'s copy)', { skip }, async () => {
  const X = await homeIn([{ group: 'PlantIngredients1', templateIndex: 8, stackCount: 3 }]);
  const none = await X.ask('fletch', { t: 14, w: 'i' });
  assert.equal(none?.ok, false, 'no pine branch');
  await honest(X, 'fletch', { t: 8, w: 'i' }, (held) => {
    const twig = held.items.find((it) => it.templateIndex === 8);
    const shafts = held.items.filter((it) => it.group === 'Weapons' && stacks(it)).reduce((n, it) => n + countOf(it), 0);
    assert.equal(twig.stackCount, 2);
    assert.equal(shafts, 2);
  });
});

/** The page's session for `X`'s home, as realmHome.js asks: each act sent as a frame, the home's gold change placed on
 *  `me` as the session places it, and the answer settled. */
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

test("the Reforge's presses played: offline they are the window's own; through a home each asks the realm and the page lays the server's pieces (mutants: a press that rolls on the page)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    setCraftDoor(null);
  });
  const own = { reforge: () => ({ ok: true }), salvage: () => ({ ok: true }), payer: () => null };
  assert.equal(craftDoorPresses(own), own, 'with no door the presses are the host\'s');
  setCraftDoor({ served: craftServed, presses: craftPresses });
  assert.equal(craftDoorPresses(own), own, 'and offline too');
  const X = await homeIn([graded('magic', U(1)), graded('magic', U(2), 30), socketed(U(3), 'ruby'), welkyndShards(10)]);
  const me = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), structuredClone(X.page));
  setActHome(sessionOf(X, me), me);
  const presses = craftDoorPresses({ payer: () => me, reforge: () => ({ ok: false }), salvage: () => ({ ok: false }) });
  const honed = await presses.hone(pieceOf(me, U(1)), 0);
  assert.equal(honed.ok, true, JSON.stringify(honed));
  assert.deepEqual(pieceOf(me, U(1)), pieceOf(X.kept(), U(1)), "the page's blade is the one the server honed");
  assert.deepEqual(await gemReturnAsk(me, pieceOf(me, U(3))), { ok: true });
  assert.deepEqual(LR.socketGems(pieceOf(me, U(3))), []);
  assert.equal(gemsOf(me, 'ruby'), 1, 'the stone came to the page\'s pack too');
  const broke = await presses.salvageAll([pieceOf(me, U(2))]);
  assert.equal(broke.count, 1, JSON.stringify(broke));
  assert.equal(pieceOf(me, U(2)), null);
  assert.equal(shardsOf(me), shardsOf(X.kept()), "the page's shards are the home's count");
  const after = await X.checkpoint(me);
  const pieces = (/** @type {any} */ s) => JSON.stringify((s.items ?? []).filter((it) => it?.group !== 'Currency').map((it) => ({ ...it, equipSlot: undefined })));
  assert.equal(pieces(after), pieces(X.kept()), "the page's checkpoint keeps every piece the server made");
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
  // a press the craft refuses on the page is never asked
  const before = X.asked.length;
  const none = await presses.imbue(pieceOf(me, U(1)));
  assert.equal(none.ok, false);
  assert.equal(X.asked.length, before, 'the realm was not asked');
});

/** The Item Maker's own enchant of `item`, run offline on a copy as its window runs it: what the realm must make. */
function madeHere(/** @type {any} */ item, /** @type {any[]} */ picks, souls = new Set()) {
  const copy = structuredClone(item);
  const picked = /** @type {any} */ (enchantPicked(copy, picks, souls));
  applyEnchantments(copy, [...picked.powers, ...picked.sideEffects], { owner: null, nowMinutes: 0 });
  return copy;
}
const PICKS = [['FeatherWeight', -1, 0], ['BadReactionsFrom', 1, 1]];

test("enchant: the Item Maker's picks taken again at the home, the price and the piece's room the window's, the gold spent there; the page lays the server's piece (mutants: the gold not spent)", { skip }, async () => {
  const blade = Object.assign(createWeapon(120, 1), { uid: U(1) });
  const X = await homeIn([structuredClone(blade)]);
  const did = await honest(X, 'enchant', { u: U(1), e: PICKS, nm: 'Feather', m: 5000 }, (held) => {
    const it = pieceOf(held, U(1));
    assert.deepEqual(it.enchantments, madeHere(blade, PICKS).enchantments, "the window's own rows");
    assert.equal(it.name, 'Feather', 'and the name the player gave it');
    assert.equal(it.isIdentified, true);
    assert.ok(held.goldPieces < 10_000, 'the gold spent at the home');
  });
  assert.ok(did.own.c < 0);
  // the rank's share off: a fifth less gold for a Master, whose Enchanting the account service holds
  const Y = await homeIn([structuredClone(blade)]);
  const full = 10_000 - (await Y.ask('enchant', { u: U(1), e: PICKS }), Y.kept().goldPieces);
  const Z = await homeIn([structuredClone(blade)]);
  Z.S.env.PROFESSIONS_OPEN = 'on';
  Z.S.env.DB._raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(Z.a.id, Z.a.character, 'enchanting', xpForRank(100));
  await Z.ask('enchant', { u: U(1), e: PICKS, d: 20 });
  assert.equal(10_000 - Z.kept().goldPieces, Math.ceil((full * 80) / 100));
});

test('enchant: a cheating page is refused - picks the window would not offer, a piece past its room, a purse too thin, a soul it does not hold, its own enchant told (mutants: the picks unchecked; the price unread; the soul unchecked)', { skip }, async () => {
  const blade = Object.assign(createWeapon(120, 1), { uid: U(1) });
  // a purse that pays for any of them, so each refusal is the picks' own
  const X = await homeIn([structuredClone(blade)]);
  const no = async (/** @type {any} */ a, /** @type {string} */ why, at = X) => {
    const did = await at.ask('enchant', { u: U(1), ...a });
    assert.equal(did?.ok, false, `${why}: ${JSON.stringify(did)}`);
  };
  await no({ e: [['FeatherWeight', -1, 0], ['ExtraWeight', -1, 1]] }, 'two picks that exclude each other');
  await no({ e: [['FeatherWeight', -1, 1]] }, 'a power from the side effects list');
  await no({ e: [['PotentVs', 9, 0]] }, 'a setting the effect has not');
  await no({ e: [['PotentVs', 1, 0], ['RegensHealth', 0, 0]] }, 'past the piece\'s room');
  await no({ e: PICKS }, 'thirty gold', await homeIn([structuredClone(blade)], 30));
  await no({ e: [['SoulBound', MOBILE_TYPES.Ghost, 1]] }, 'a soul the pack does not hold');
  assert.deepEqual(pieceOf(X.kept(), U(1)), pieceOf(X.page, U(1)), 'nothing moved');
  // the page's own enchant, told and saved: refused and put back
  const mine = madeHere(pieceOf(X.page, U(1)), PICKS);
  await X.send({ t: 'pack', q: 1, us: [{ i: U(70), it: mine }] });
  assert.equal(X.ws.last('packed').us[0].ok, false, "the page's own enchant is refused");
  X.page.items = X.page.items.map((it) => (it?.uid === U(1) ? mine : it));
  const after = await X.checkpoint(X.page);
  assert.equal(pieceOf(after, U(1)).enchantments, undefined, 'and put back plain');
});

test("enchant: a bound soul's gem taken at the home with its forced rows; one gem of a stack enchanted, the rest left plain (mutants: the stack not split)", { skip }, async () => {
  const blade = Object.assign(createWeapon(120, 1), { uid: U(1) });
  const trap = { group: 'MiscItems', templateIndex: SOUL_TRAP_TEMPLATE, name: 'Soul Gem', value: 5000, trappedSoulType: MOBILE_TYPES.Ghost, uid: U(2) };
  const X = await homeIn([structuredClone(blade), structuredClone(trap)]);
  const souls = [['SoulBound', MOBILE_TYPES.Ghost, 1]];
  await honest(X, 'enchant', { u: U(1), e: souls }, (held) => {
    const it = pieceOf(held, U(1));
    assert.deepEqual(it.enchantments, madeHere(blade, souls, new Set([MOBILE_TYPES.Ghost])).enchantments, 'the soul and its forced rows');
    assert.equal(pieceOf(held, U(2)), null, 'the filled gem is spent');
  });
  const again = await X.ask('enchant', { u: U(1), e: souls });
  assert.equal(again?.ok, false, 'one gem binds one piece');
  // one ruby of three
  const ruby = Object.assign(mintGem('ruby'), { stackCount: 3 });
  const Y = await homeIn([ruby]);
  await honest(Y, 'enchant', { k: stackKeyOf(ruby), e: [['FeatherWeight', -1, 0]] }, (held) => {
    const plain = held.items.filter((it) => it?.group === 'Gems' && !it.enchantments?.length);
    assert.equal(plain.reduce((n, it) => n + countOf(it), 0), 2, 'two left plain');
    const made = held.items.filter((it) => it?.group === 'Gems' && it.enchantments?.length);
    assert.equal(made.length, 1);
    assert.match(made[0].uid, /^[0-9a-f]{16}$/, "the enchanted ruby under an id the home gave it");
  });
});

test("the Item Maker played through a home: its enchant asks the realm, and the page's piece and purse are the home's (mutants: the window enchants on the page)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    setCraftDoor(null);
  });
  const X = await homeIn([Object.assign(createWeapon(120, 1), { uid: U(1) })]);
  const me = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), structuredClone(X.page));
  setActHome(sessionOf(X, me), me);
  setCraftDoor({ served: craftServed, presses: craftPresses });
  const w = new ItemMakerWindow({ packItems: () => me.items, player: me, entity: me, icons: { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() } });
  w._selectItem(pieceOf(me, U(1)));
  w.selectingPowers = true;
  w._pickPrimary('FeatherWeight');
  w.selectingPowers = false;
  w._pickSecondary('BadReactionsFrom', 1);
  w._enchant();
  assert.equal(pieceOf(me, U(1)).enchantments, undefined, 'nothing laid before the realm answers');
  await settle();
  await settle();
  assert.deepEqual(pieceOf(me, U(1)), pieceOf(X.kept(), U(1)), "the page's blade is the one the server enchanted");
  assert.ok(pieceOf(me, U(1)).enchantments.length >= 2);
  assert.equal(me.goldPieces, X.kept().goldPieces, 'and its purse the home\'s');
  assert.equal(w.selected, null, 'the window clears as its own enchant does');
  await X.checkpoint(me);
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});

/** One of each of a recipe's ingredients, as a pack carries them (`n` a stack), and the cauldron the window would hold. */
function ingredientsOf(/** @type {any} */ recipe, n = 1) {
  const items = recipe.ingredients.map((/** @type {number} */ t) =>
    mintCondition(setItemFields({ group: templateGroups(t).at(-1), templateIndex: t, stackCount: n })));
  return { items, cauldron: items.map((/** @type {any} */ it) => [it.templateIndex, it.group]) };
}
const RECIPE = POTION_RECIPES[0];
const potionsOf = (/** @type {any} */ save) => (save.items ?? []).filter((it) => it?.potionRecipeKey === potionRecipeKey(RECIPE.ingredients)).reduce((n, it) => n + countOf(it), 0);

test("potion mix: a recipe's cauldron spent from the pack and the cart at the home, its potion into the pack; a page that mixes what it does not carry, or tells its own potion, gets none (mutants: the units not spent; the potion not made)", { skip }, async () => {
  const { items, cauldron } = ingredientsOf(RECIPE, 2);
  // one unit lies in the cart, as the window's walk reads it after the pack
  const cart = [items.pop()];
  const X = await homeIn(items, 10_000, { wagonItems: cart });
  await honest(X, 'potionMix', { c: cauldron }, (held) => {
    assert.equal(potionsOf(held), 1, 'one potion made');
    assert.ok(held.items.every((it) => it?.group === 'Currency' || it?.potionRecipeKey || countOf(it) === 1), 'one of each unit left');
    assert.equal(countOf(held.wagonItems[0]), 1, "and the cart's unit spent");
  });
  // the page's own: a cauldron it cannot pay for twice over
  await X.ask('potionMix', { c: cauldron });
  const none = await X.ask('potionMix', { c: cauldron });
  assert.equal(none?.ok, false, 'nothing left to mix');
  const broken = await X.ask('potionMix', { c: cauldron.slice(1) });
  assert.equal(broken?.ok, false, 'a cauldron no recipe answers makes nothing');
  // and a potion it tells from nothing is held to the home's count
  const page = structuredClone(X.kept());
  for (const it of page.items) if (it?.potionRecipeKey) it.stackCount += 5;
  const after = await X.checkpoint(page);
  assert.equal(potionsOf(after), potionsOf(X.kept()));
});

test('cook: a raw fish off the pack cooked at the home, its cooked fish into the pack, a stage nearer fresh; food the pack does not hold cooks nothing (mutants: the cook not worked on the home\'s copy)', { skip }, async () => {
  const fish = Object.assign(createSurvivalItem(TEMPLATE.RawFish), { stackCount: 2, foodStage: 1 });
  const X = await homeIn([fish]);
  const no = await X.ask('cook', { t: TEMPLATE.RawFish, g: fish.group, s: 0, w: 'i' });
  assert.equal(no?.ok, false, 'no fresh raw fish');
  await honest(X, 'cook', { t: TEMPLATE.RawFish, g: fish.group, s: 1, w: 'i' }, (held) => {
    const raw = held.items.find((it) => it?.templateIndex === TEMPLATE.RawFish);
    const cooked = held.items.find((it) => it?.templateIndex === TEMPLATE.CookedFish);
    assert.equal(raw.stackCount, 1);
    assert.equal(cooked?.foodStage ?? 0, 0, 'a stage nearer fresh');
  });
});

test("the potion maker and the camp's cooking played through a home: each asks the realm, and the page's pack is the home's (mutants: the window mixes on the page)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    setCraftDoor(null);
  });
  const { items } = ingredientsOf(RECIPE, 1);
  const fish = Object.assign(createSurvivalItem(TEMPLATE.RawFish), { stackCount: 2 });
  const X = await homeIn([...items, fish]);
  const me = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), structuredClone(X.page));
  setActHome(sessionOf(X, me), me);
  setCraftDoor({ served: craftServed, presses: craftPresses });
  const icons = { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() };
  const w = new PotionMakerWindow(potionMakerHooks({ player: me, icons }));
  w.cauldron = me.items.filter((it) => it?.group !== 'Currency' && it.templateIndex !== TEMPLATE.RawFish).map((it) => ({ ...it, stackCount: 1 }));
  w._mix();
  assert.equal(potionsOf(me), 0, 'nothing mixed before the realm answers');
  await settle();
  await settle();
  assert.equal(potionsOf(me), 1, "the server's potion in the page's pack");
  assert.deepEqual(w.cauldron, [], 'and the cauldron emptied');
  // the cooking list's pick, at a lit fire
  const realm = craftDoorPresses({ payer: () => me, cook: null });
  const out = await realm.cook(me.items.find((it) => it?.templateIndex === TEMPLATE.RawFish), 'i');
  assert.equal(out.ok, true, JSON.stringify(out));
  const pieces = (/** @type {any} */ s) => JSON.stringify((s.items ?? []).filter((it) => it?.group !== 'Currency').map((it) => ({ ...it, equipSlot: undefined })));
  assert.equal(pieces(me), pieces(X.kept()), "the page's pack is the home's");
  await X.checkpoint(me);
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});
