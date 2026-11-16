// The living world's gains under `claims on`, played through a real home (test/homeHarness.mjs) and the real judge. A
// caravan escort's pay and a caravan counter's pieces and purse are the page's word, watched: paid as the page says,
// each counted and logged by its own name (net/realm/claimBook.js CLAIM_WATCHED, server/src/homeWatched.js), an escort
// once a trip; every other word stays strict. A hideout's chest and a fallen resident's remains are the home's roll
// (server/src/homeSites.js, game-server/src/siteRolls.js): where they lie is the page's word, watched, and what they
// hold is the server's, paid and proved by its slots once a character; a bigger purse, a richer piece, a second take
// or a second roll gets nothing.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';

const { judgeSetup, judgeBody } = await import('../../game-server/src/actVerdict.js');
const { standHome } = await import('../homeHarness.mjs');
const { setSpoilHome } = await import('../../src/systems/spoilHome.js');
const { setPackHome, packRead } = await import('../../src/systems/packWatch.js');
const { setGainHome, coinTaken } = await import('../../src/systems/gainGate.js');
const { addGoldPieces, isGoldPieces } = await import('../../src/systems/inventory.js');
const { chestServed, remainsServed } = await import('../../src/scenes/livingWorld/siteServed.js');
const { escortGold, counterTold } = await import('../../src/systems/livingWorld/watchedOrigin.js');
const { roadBought, markCounterBought } = await import('../../src/systems/tradeModes.js');
const { chestList } = await import('../../src/systems/livingWorld/siteLoot.js');
const { takeOf } = await import('../../src/systems/livingWorld/outlaws.js');
const { CARAVAN_QUALITY } = await import('../../src/systems/livingWorld/caravanDoor.js');
const { stockShopShelf } = await import('../../src/systems/shopStock.js');
const { BUILDING_TYPES } = await import('../../src/world/buildingNames.js');
const { lwRng } = await import('../../src/systems/livingWorld/seed.js');
const { escortMost, COUNTER_PURSE_MOST } = await import('../../src/net/realm/roadLaw.js');
const { createRandomWeapon } = await import('../../src/systems/loot/loot.js');
const { setItemFields, mintCondition } = await import('../../src/systems/item/itemTemplates.js');
const { siteRolledBody } = await import('../../game-server/src/siteRolls.js');
const { spoilBookHeld } = await import('../../server/src/homeSpoils.js');
const { siteSpoilId } = await import('../../server/src/homeSites.js');
const { printOf, stacks } = await import('../../src/net/realm/pieceBook.js');
const { CLAIM_WATCHED } = await import('../../src/net/realm/claimBook.js');
const { MOBILE_TYPES: M } = await import('../../src/characters/mobile/mobileTypes.js');

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const settle = async (n = 60) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
const blade = (/** @type {number} */ k) => mintCondition(setItemFields(createRandomWeapon(8, () => (k % 7) / 7)));
const ROBBED = [{ kind: 'merchant', from: { blocks: 24 } }, { kind: 'pilgrim', from: { blocks: 4 } }];
const RES = { id: 'lw-res-41', cls: M.Knight, sex: 'male', name: 'Grosh gro-Mak', town: 1234, home: 7, level: 9 };
/** A piece a caravan's counter stocks for a character of level 12: a General Store's shelf at quality 20. @param {number} k */
const ware = (k) => stockShopShelf({ buildingType: BUILDING_TYPES.GeneralStore, quality: 20 }, { level: 12 }, { rolls: lwRng(k, 0x77617265) }).find((it) => !stacks(it) && it.group === 'Weapons');

/** A real home under `claims` with the real judge, and the page over it (`bare`: frames sent by hand alone). */
async function stand(claims = 'on', bare = false) {
  const me = { isPlayer: true, name: 'Aldric', characterId: 'x', level: 12, health: 100, maxHealth: 100, items: [], goldPieces: 100 };
  const H = await standHome(claims, { level: 12 });
  Object.assign(H.env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  me.characterId = H.a.character;
  let q = 0;
  const ask = async (/** @type {any} */ frame, /** @type {string} */ t, ms = 0) => {
    const n = ++q;
    await H.send({ ...frame, q: n });
    const got = () => H.ws.frames.find((/** @type {any} */ g) => g.t === t && g.q === n) ?? null;
    for (const end = Date.now() + ms; !got() && Date.now() < end; ) await new Promise((r) => setTimeout(r, 5));
    return got();
  };
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const f = await ask({ t: 'pack', ...asks }, 'packed');
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
    gain: async (/** @type {any[]} */ cs, sp = 0) => {
      const f = await ask({ t: 'gain', cs, ...(sp > 0 ? { sp } : {}) }, 'gained');
      return f?.ok ? { ok: true, rs: f.rs } : { ok: false, why: f?.why ?? 'timeout' };
    },
    spoil: async (/** @type {any} */ word) => {
      const f = await ask({ t: 'spoil', ...word }, 'spoiled', 5_000);
      return f?.ok ? { ok: true, s: f.s, ls: f.ls } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  if (!bare) {
    setPackHome(session, me, { later: () => {} });
    setGainHome(session, me, { later: () => {} });
    setSpoilHome(session, claims);
    await packRead();
  }
  const read = async () => {
    await settle();
    await packRead();
    await settle();
  };
  const flags = () => H.home.held.flags ?? {};
  return { H, me, session, read, flags, purse: () => H.home._goldHeld(H.home.held) };
}
const after = () => {
  setPackHome(null);
  setGainHome(null);
  setSpoilHome(null);
};
/** What a site lays once its home answers. @param {() => any} lay */
async function laid(lay) {
  for (let n = 0; n < 400; n++) {
    const got = lay();
    if (got !== undefined) return got;
    await settle(5);
  }
  return undefined;
}
/** The pieces of a site taken as the page takes them: coin to the purse by its source, the rest to the pack. @param {any} P @param {any[]} items */
function taken(P, items) {
  for (const it of items) if (isGoldPieces(it)) addGoldPieces(P.me, it.stackCount, coinTaken(it));
  else P.me.items.push(it);
}

test('watched words: the list names the escort\'s pay, the caravan counter, the hideout\'s site and the remains\' site, and nothing else (mutants: a name dropped)', () => {
  assert.deepEqual(Object.keys(CLAIM_WATCHED).sort(), ['counter', 'escort', 'hideout', 'remains']);
  assert.deepEqual(escortGold('res:3'), { kind: 'escort', key: 'res:3', pf: 'res:3' });
  assert.equal(escortGold(undefined), 'contract');
});

test('watched escort and counter: an honest escort is paid once a trip and logged, a counter\'s piece and purse taken and logged, and every other word stays strict (mutants: the escort prover unwired; an escort paid twice; the counter\'s piece refused; the flags not counted)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on', true);
  const had = P.purse();
  const pay = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), ...c }]);
  assert.deepEqual((await pay(1, { k: 'escort', key: 'res-9:2', pf: 'res-9:2', c: 430 })).rs.map((r) => r.c), [430], 'an escort, paid as the page says');
  assert.deepEqual((await pay(2, { k: 'escort', key: 'res-9:2', pf: 'res-9:2', c: 430 })).rs.map((r) => r.c), [0], 'the same trip again: nothing');
  assert.deepEqual((await pay(3, { k: 'escort', key: 'res-9:2', c: 430 })).rs.map((r) => r.c), [0], 'no trip told: nothing');
  assert.deepEqual((await pay(4, { k: 'contract', c: 500 })).rs.map((r) => r.c), [0], 'the keyless contract stays strict');
  assert.deepEqual((await pay(5, { k: 'counter', key: 'res-4:1', pf: { t: 'res-4:1' }, c: 75 })).rs.map((r) => r.c), [75], 'a robbed counter\'s purse, taken');
  assert.equal(P.purse(), had + 430 + 75);
  const piece = ware(3);
  const r = (await P.session.pack({ as: [{ i: id(10), k: 'counter', pf: { t: 'res-4:1', n: 1 }, it: piece }] })).rs[0];
  assert.ok(r.uid && !r.no, JSON.stringify(r));
  const save = await P.H.checkpoint(P.H.kept());
  assert.ok(save.items.some((it) => it.uid === r.uid), 'the counter\'s piece kept through a checkpoint');
  assert.equal((await P.session.pack({ as: [{ i: id(11), k: 'find', it: blade(4) }] })).rs[0].no, 'source', 'a found piece stays strict');
  assert.equal(P.flags()['watch-escort-pay'], 1);
  assert.equal(P.flags()['watch-caravan-counter'], 2);
  assert.equal(P.flags()['watch-escort-over'], undefined, 'an honest escort is no escort past the most');
  assert.equal(P.flags()['watch-counter-kind'], undefined);
});

test('watched words held to the road\'s own tables: an escort of a million is paid the most an escort pays, a counter\'s purse the most a purse holds, and a piece no counter stocks is refused, each flagged (mutants: the escort unbounded; the purse unbounded; the counter\'s law unread; the flags uncounted)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on', true);
  const had = P.purse();
  const most = escortMost(12);
  assert.deepEqual([escortMost(1), escortMost(10), escortMost(30)], [1650, 3540, 7740], 'the most at levels 1, 10 and 30');
  const pay = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), ...c }]);
  assert.deepEqual((await pay(1, { k: 'escort', key: 'res-9:3', pf: 'res-9:3', c: 1_000_000 })).rs.map((r) => r.c), [most], 'a million: the most');
  assert.deepEqual((await pay(2, { k: 'counter', key: 'res-4:2', pf: { t: 'res-4:2' }, c: 1_000_000 })).rs.map((r) => r.c), [COUNTER_PURSE_MOST], 'a purse past the most: the most');
  assert.equal(P.purse(), had + most + COUNTER_PURSE_MOST);
  assert.equal(P.flags()['watch-escort-over'], 1);
  const sent = async (/** @type {number} */ n, /** @type {any} */ it) => (await P.session.pack({ as: [{ i: id(n), k: 'counter', pf: { t: 'res-4:2', n: 1 }, it }] })).rs[0];
  const plain = ware(4);
  assert.equal((await sent(10, { ...blade(3), rarity: 'legendary' })).no, 'source', 'a legendary weapon');
  assert.equal((await sent(11, { ...plain, maxDamage: (plain.maxDamage ?? 1) * 40 })).no, 'source', 'a blade sharper than its mint');
  assert.equal((await sent(12, { ...plain, value: plain.value * 50 })).no, 'source', 'a piece dearer than its mint');
  assert.equal((await sent(13, { ...plain, magic: true, enchantments: [{ type: 0, param: 99 }], value: 1 })).no, 'source', 'a power no regular magic item has');
  assert.ok(!(await sent(14, plain)).no, 'the counter\'s own piece, taken');
  assert.equal(P.flags()['watch-counter-kind'], 4);
});

test('a site\'s terms are what the living world can make: no more robbed parties than fill a take, a caravan\'s qualities, a resident\'s class (mutants: the terms unbounded)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on', true);
  for (const tm of [{ rb: Array(9).fill([12, 1]) }, { rb: [[21, 1]] }, { rb: [[5, 0]] }]) assert.equal((await P.session.spoil({ p: 'hideout', r: 'den-x', tm })).why, 'shape', JSON.stringify(tm));
  assert.equal((await P.session.spoil({ p: 'remains', r: 'res-x', tm: { c: M.Orc, x: 0, n: 'Grosh', w: 1, h: null, i: 'res-x' } })).why, 'shape', 'a monster\'s remains');
  assert.equal((await P.session.spoil({ p: 'hideout', r: 'den-y', tm: { rb: Array(8).fill([20, 1]) } })).ok, true, 'the richest take there can be');
});

test('watched escort and counter on the page: the escort\'s pay claims its trip and a counter\'s pieces and purse are told as the counter\'s (mutants: the purse unmarked)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on');
  const had = P.purse();
  addGoldPieces(P.me, 250, escortGold('res-7:5'));
  const goods = counterTold([ware(5), { group: 'Currency', templateIndex: 276, stackCount: 40, value: 1 }], 'res-7:5');
  taken(P, goods);
  await P.read();
  await settle(100);
  assert.equal(P.purse(), had + 250 + 40);
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.length && packed.every((x) => !x.no), JSON.stringify(packed));
  assert.equal(P.flags()['watch-caravan-counter'], 2, JSON.stringify(P.flags()));
});

test('a caravan counter on the road: what the page paid it is the page\'s own spend, told to the home, never a price the home takes (mutants: the road\'s price the home\'s)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on');
  await P.read();
  const had = P.purse();
  const bought = [ware(6)];
  roadBought(bought);
  P.me.goldPieces -= 60;
  markCounterBought(bought, { online: true, price: 60 });
  counterTold(bought, 'res-8:1');
  P.me.items.push(...bought);
  await P.read();
  await settle(100);
  await P.read();
  assert.equal(bought[0].counterPaid, undefined, 'no counter-paid mark');
  assert.equal(P.purse(), had - 60, 'the price, spent at the home');
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.length && packed.every((x) => !x.no), JSON.stringify(packed));
  const shop = [blade(7)];
  markCounterBought(shop, { online: true, price: 60 });
  assert.ok(Number.isInteger(shop[0].counterPaid), 'a town counter\'s piece keeps its mark');
  const host = readFileSync(new URL('../../src/scenes/caravanHost.js', import.meta.url), 'utf8');
  assert.match(host, /allow: \(mode, staged, price\) => \{[^]*?if \(mode === 'Buy'\) roadBought\(staged\);[^\n]*\n\s+return true;/, 'the road\'s Buy marks its pieces before the deal');
});

for (const site of ['hideout', 'remains']) {
  const lay = site === 'hideout' ? (/** @type {string} */ key) => chestServed(key, { items: [blade(1)], robbed: ROBBED }) : (/** @type {string} */ key) => remainsServed(RES, key, () => [blade(1)]);
  const terms = site === 'hideout' ? { rb: [[12, 1], [7, 0]] } : { c: M.Knight, x: 0, n: 'Grosh gro-Mak', w: 1234, h: 7, i: 'lw-res-41' };

  test(`${site} played: an honest page lays the server's roll, takes it whole, and the home keeps it through a checkpoint (mutants: the page lays its own; the site's flag uncounted)`, { skip }, async (t) => {
    t.after(after);
    const P = await stand('on');
    const had = P.purse();
    const items = await laid(() => lay('band-or-res-1'));
    assert.ok(Array.isArray(items) && items.length > 0, 'laid');
    assert.ok(!items.some((it) => printOf(it) === printOf(blade(1))) || items.length > 1, 'the server\'s roll, not the page\'s');
    taken(P, items);
    await P.read();
    await settle(100);
    const gold = items.filter(isGoldPieces).reduce((n, it) => n + it.stackCount, 0);
    assert.ok(gold > 0);
    assert.equal(P.purse(), had + gold, 'its gold, paid');
    const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
    assert.ok(packed.every((x) => !x.no), JSON.stringify(packed));
    const save = await P.H.checkpoint(P.H.kept());
    for (const it of items.filter((x) => !isGoldPieces(x) && !stacks(x))) assert.ok(save.items.some((s) => printOf(s) === printOf(it)), `kept: ${it.name}`);
    assert.equal(P.flags()[CLAIM_WATCHED[site]], 1, JSON.stringify(P.flags()));
  });

  test(`${site} played: a cheating page is refused a bigger purse, the gold twice, a richer piece, a second roll and bad terms (mutants: the seed is the page's; a second ask rolls anew; the terms unread)`, { skip }, async (t) => {
    t.after(after);
    const P = await stand('on', true);
    const had = P.purse();
    const first = await P.session.spoil({ p: site, r: 'den-7', tm: terms });
    assert.equal(first.ok, true, JSON.stringify(first));
    const row = spoilBookHeld(P.H.home.held).st.find((e) => e[0] === siteSpoilId(site, 'den-7'));
    assert.ok(row, 'the home keeps its seed');
    assert.deepEqual(siteRolledBody({ p: site, c: row[1], lv: 12, t: terms }).body.ls.length, first.ls.length);
    const g = first.ls.find((p) => p.kind === 'gold');
    assert.ok(g?.key);
    const claim = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), k: 'spoil', ...c }]);
    assert.deepEqual((await claim(1, { key: g.key, c: g.gold * 40 })).rs.map((x) => x.c), [g.gold], 'a bigger purse: the roll\'s');
    assert.deepEqual((await claim(2, { key: g.key, c: g.gold })).rs.map((x) => x.c), [0], 'the gold twice: nothing');
    assert.deepEqual((await claim(3, { c: 900 })).rs.map((x) => x.c), [0], 'bare spoil coin: nothing');
    assert.equal(P.purse(), had + g.gold);
    const piece = first.ls.find((p) => p.kind === 'item' && !stacks(p.item))?.item;
    assert.ok(piece);
    const richer = (await P.session.pack({ as: [{ i: id(10), k: 'find', it: { ...piece, value: (piece.value ?? 1) * 50, maxCondition: (piece.maxCondition ?? 100) * 10 } }] })).rs[0];
    assert.equal(richer.no, 'source', `a richer piece: ${JSON.stringify(richer)} ${JSON.stringify(piece)}`);
    // asked again, with richer terms: the one roll, its gold gone
    const again = await P.session.spoil({ p: site, r: 'den-7', tm: site === 'hideout' ? { rb: Array(8).fill([20, 1]) } : { ...terms, c: M.Warrior } });
    assert.equal(again.ok, true);
    assert.ok(!again.ls.some((p) => p.kind === 'gold' && p.key === g.key), JSON.stringify(again.ls));
    assert.ok(again.ls.length < first.ls.length, 'what was taken is gone');
    assert.equal(spoilBookHeld(P.H.home.held).st.find((e) => e[0] === siteSpoilId(site, 'den-7'))[1], row[1], 'never a new seed');
    assert.equal((await P.session.spoil({ p: site, r: 'den-8', tm: { bogus: 1 } })).why, 'shape');
    assert.equal(P.flags()[CLAIM_WATCHED[site]], 1, 'a site counted once, at its roll');
    const other = await P.session.spoil({ p: site, r: 'den-9', tm: terms });
    assert.equal(other.ok, true);
    assert.notEqual(spoilBookHeld(P.H.home.held).st.find((e) => e[0] === siteSpoilId(site, 'den-9'))[1], row[1], 'each site its own seed, drawn at the home');
  });
}

test('a chest\'s roll is the band\'s take: as many goods and as much gold as the page\'s own law gives its robbed parties (mutants: the goods moved; the gold moved)', () => {
  const band = { key: 'b1', formedT: 0 };
  for (const kinds of [['merchant'], ['pilgrim'], ['merchant', 'pilgrim', 'carter']]) {
    const trips = kinds.map((kind, i) => ({ id: `t${i}`, kind, from: { blocks: 24 }, enc: { kind: 'robbed', band: 'b1', t0: 100 } }));
    const take = takeOf(band, trips, 200);
    const rb = trips.map((tr) => /** @type {[number, number]} */ ([CARAVAN_QUALITY(tr), tr.kind === 'pilgrim' ? 0 : 1]));
    const list = chestList(12345, rb);
    assert.equal(list.filter((p) => p.kind === 'item').length, take.goods, kinds.join());
    assert.equal(list.filter((p) => p.kind === 'gold').reduce((a, p) => a + p.gold, 0), take.gold, kinds.join());
  }
});

test('hideout under claims log: the home rolls it all the same, and the page lays the roll', { skip }, async (t) => {
  t.after(after);
  const P = await stand('log', true);
  const r = await P.session.spoil({ p: 'hideout', r: 'den-1', tm: { rb: [[10, 1]] } });
  assert.equal(r.ok, true, JSON.stringify(r));
  assert.equal(P.flags()['watch-hideout-site'], 1);
});
