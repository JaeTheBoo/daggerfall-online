// What the account service makes, played through under `claims on`: the page's own professions book (net/profBook.js)
// over the real account service, its pack watch (systems/packWatch.js) over a real home, and the real judge minting
// what the service's words name. An honest crafter's mix, crafted piece, withdrawal, temper and reforge arrive and are
// kept. A bot that forges a word, spends one twice, names its own count, brings another character's word, or changes a
// piece with no word or a spent one is refused, and keeps nothing for it.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standHome, skew } from '../homeHarness.mjs';
import { sessionStorageOf } from '../accountDb.mjs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { accountProf, SESSION_KEY } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { setPackHome, packRead, PACK_POWER_EVERY } from '../../src/systems/packWatch.js';
import { proofsCleared } from '../../src/systems/proofTold.js';
import { madeReset, madeSocketed, madeTempered, madeReforged, madeAnswered } from '../../src/systems/madeWords.js';
import { nextSocket } from '../../src/systems/loot/socketCraft.js';
import { isSocketKit } from '../../src/systems/socketKitItems.js';
import { brewItems, potionsMadeOf } from '../../src/systems/alchemyItems.js';
import { mintPieces, temperItem } from '../../src/systems/smithItems.js';
import { addItem } from '../../src/systems/inventory.js';
import { withdrawIntoPack } from '../../src/systems/professions/profItems.js';
import { xpForRank, ARCANE_ESSENCE } from '../../src/net/professionLaw.js';
import { ALCHEMY_RANK_XP } from '../../src/net/alchemyRanks.js';
import { REFORGE_RANK } from '../../src/net/temperLaw.js';
import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { applyRarity, reforgeableLines, reforgeCount } from '../../src/systems/loot/lootRarity.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { stackKeyOf, printOf } from '../../src/net/realm/pieceBook.js';
import { ARRIVAL_LATE_MS } from '../../server/src/characterHome.js';
import { madeWordOf } from '../../server-account/src/madeWords.js';
import { madeVerdict, MADE_LIFE_S } from '../../src/net/realm/madeGrant.js';
import { madeSpent, madeBookOf, MADE_SPENT_MAX } from '../../src/net/realm/madeBook.js';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
/** Red Berries and Root Bulb: a mix sharing Restore Health. */
const MIX = ['p1:16', 'p1:13'];
/** The service's die steered to `b` for what `fn` asks: the lowest roll, a try that comes out. */
const realRandom = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
const steered = async (b, fn) => {
  globalThis.crypto.getRandomValues = (arr) => (arr.byteLength === 4 ? (new Uint8Array(arr.buffer, arr.byteOffset, 4).fill(b), arr) : realRandom(arr));
  try {
    return await fn();
  } finally {
    globalThis.crypto.getRandomValues = realRandom;
  }
};
const STEEL = 'ingot:steel';
const hex = (n) => n.toString(16).padStart(16, '0');
const memStorage = () => {
  const m = new Map();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) };
};
const settle = async () => {
  for (let n = 0; n < 30; n++) await new Promise((r) => setImmediate(r));
};

/** The judge behind a home, every ask it hears kept. @param {any} env @param {any[]} asks */
const withJudge = (env, asks = []) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: {
      fetch: async (/** @type {Request} */ req) => {
        const bytes = new Uint8Array(await req.arrayBuffer());
        asks.push(JSON.parse(new TextDecoder().decode(bytes)));
        return Response.json(judgeBody(bytes, judgeCtx).body);
      },
    },
  });

/**
 * A crafter held by a home under `claims on`: a found Steel Longsword worn to half and a Magic one in the pack, the
 * Stores given, the tracks at their ranks; the page's professions book and its pack watch, as a page plays them.
 */
async function crafter(t, { beside = false } = {}) {
  const sword = weaponOfMaterial(120, 1);
  sword.currentCondition = Math.round(sword.maxCondition / 2);
  const magic = weaponOfMaterial(120, 1);
  applyRarity(magic, 'magic', seededRng(99));
  magic.isIdentified = true;
  const twin = weaponOfMaterial(120, 1);
  twin.currentCondition = Math.round(twin.maxCondition / 3);
  const H = await standHome('on', { goldPieces: 2000, items: [sword, magic, twin] });
  H.S.env.PROFESSIONS_OPEN = 'on';
  // a second character of the realm, held before the judge stands (a hello with a judge boots its character there)
  const B = beside ? await standHome('on', { items: [] }, { beside: H, name: 'Brenna' }) : null;
  const asks = [];
  withJudge(H.env, asks);
  const raw = H.S.env.DB._raw;
  const who = H.a;
  const track = (p, rank) =>
    raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1) ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp').run(who.id, who.character, p, xpForRank(rank));
  const give = (key, qty, at = who) =>
    raw
      .prepare('INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?) ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty')
      .run(at.id, at.character, key, 'own', qty);
  track('smithing', 10);
  track('enchanting', REFORGE_RANK);
  raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(who.id, who.character, 'alchemy', ALCHEMY_RANK_XP[50]);
  for (const k of MIX) give(k, 1);
  give(STEEL, 5);
  give('metal:copper', 1);
  give('leather:cured', 1);
  give('ingot:iron', 4);
  give(ARCANE_ESSENCE.key, 10);
  const door = accountProf({ fetch: H.S.fetch, storage: sessionStorageOf(SESSION_KEY, who) });
  const book = createProfBook({ door, storage: memStorage(), character: () => who.character, sleep: () => Promise.resolve() });
  assert.equal((await book.refresh()).ok, true);
  // the pack the page plays: the home's save, its pieces stamped
  const save = H.kept();
  const entity = { items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  let q = 0;
  const frames = [];
  const session = {
    pack: async (/** @type {any} */ f) => {
      const n = ++q;
      frames.push(f);
      await H.send({ t: 'pack', q: n, ...f });
      const g = H.ws.frames.find((/** @type {any} */ x) => x.t === 'packed' && x.q === n);
      return g?.ok ? { ok: true, rs: g.rs ?? [], us: g.us ?? [], ws: g.ws ?? [] } : { ok: false, why: g?.why ?? 'timeout' };
    },
  };
  madeReset();
  proofsCleared();
  setPackHome(session, entity, { later: () => {} });
  t.after(() => {
    setPackHome(null);
    proofsCleared();
    madeReset();
  });
  let acts = 0;
  /** The station's fee paid through the home, as the page's station pays it: its voucher for the work. */
  const pay = (f) => async () => {
    const n = ++acts + 1;
    await H.sendOnce({ t: 'do', n, k: 'stationFee', a: { w: hex(0xa000 + n), f, i: hex(0xb000 + n) } });
    const d = H.ws.frames.filter((x) => x.t === 'did' && x.n === n).at(-1);
    return d?.ok ? { ok: true, st: { v: d.v } } : { ok: false, text: JSON.stringify(d) };
  };
  /** The host's mint of a craft's, a mix's or a brew's answer (scenes/world.js profMintCraft). */
  const mintCraft = (data) => {
    const potions = potionsMadeOf(data);
    if (potions) {
      for (const it of potions) addItem(entity.items, it, 'back');
      return;
    }
    for (const it of mintPieces(data)) addItem(entity.items, it, 'back');
  };
  const mintStuff = (key, n) => {
    const got = withdrawIntoPack(entity, key, n);
    return { bag: 0, pack: got, left: n - got };
  };
  /** One read of the pack watch, and the home's answer to the frame it sent. */
  const read = async () => {
    const was = q;
    await packRead();
    await settle();
    return q > was ? H.ws.frames.find((x) => x.t === 'packed' && x.q === q) : null;
  };
  const pieceOf = (pred) => entity.items.find(pred);
  const keptOf = (pred) => (H.kept().items ?? []).filter(pred);
  return { H, B, who, raw, give, book, entity, frames, session, pay, mintCraft, mintStuff, read, pieceOf, keptOf, asks, sword, magic };
}

const potionCount = (items, key) => items.filter((it) => stackKeyOf(it) === key).reduce((n, it) => n + (it.stackCount ?? 1), 0);

test('made goods, played under claims on: a mix, a crafted piece and a withdrawal arrive with the service\'s words and are kept (mutants: no made prover; the stack given the page\'s count)', async (t) => {
  const c = await crafter(t);
  // the mix: the fee through the home, the service's answer, its potions minted by the host
  const paid = await c.pay('alchemy')();
  const brewed = await steered(0x00, () => c.book.mix(MIX, 1, null, { pay: async () => paid }, c.mintCraft));
  assert.equal(brewed.ok, true, JSON.stringify(brewed));
  assert.equal(typeof brewed.data.mw, 'string', 'the mix carries the service\'s word');
  const potion = potionsMadeOf(brewed.data)[0];
  const key = stackKeyOf(potion);
  const one = await c.read();
  const sent = c.frames.at(-1).as.find((a) => stackKeyOf(a.it) === key);
  assert.deepEqual([sent.k, sent.n, sent.pf.mg.length], ['made', brewed.data.made, 1], JSON.stringify(sent));
  const r1 = one.rs.find((r) => r.i === sent.i);
  assert.equal(r1.no, undefined, JSON.stringify(one));
  assert.equal(potionCount(c.entity.items, key), brewed.data.made, 'the page keeps the potions');
  assert.equal(potionCount(c.H.kept().items, key), brewed.data.made, 'and the home keeps them');
  // the craft: a Steel Longsword, its record its word, the fee paid through the home
  const crafted = await c.book.craft('longsword:steel', { name: 'Aldric', pay: c.pay('forge') }, c.mintCraft);
  assert.equal(crafted.ok, true, JSON.stringify(crafted));
  const prov = crafted.data.pieces[0].provenance;
  const two = await c.read();
  const arrived = c.frames.at(-1).as.find((a) => a.it.provenance === prov);
  assert.deepEqual([arrived.k, arrived.pf.mg], ['made', [crafted.data.pieces[0].record]]);
  const r2 = two.rs.find((r) => r.i === arrived.i);
  assert.ok(typeof r2.uid === 'string' && !r2.no, JSON.stringify(two));
  assert.equal(c.keptOf((it) => it.provenance === prov).length, 1, 'the home keeps the crafted piece');
  // a withdrawal from the Stores: its units by the service's word
  const out = await c.book.withdraw('ingot:iron', 3, c.mintStuff);
  assert.equal(out.ok, true, JSON.stringify(out));
  const three = await c.read();
  const iron = c.frames.at(-1).as.find((a) => a.k === 'made');
  assert.equal(three.rs.find((r) => r.i === iron.i).no, undefined, JSON.stringify(three));
  assert.equal(potionCount(c.H.kept().items, stackKeyOf(iron.it)), 3, 'the home keeps the three ingots');
  // the judge was asked for each word once: the craft's record, the mix's and the withdrawal's
  assert.equal(c.asks.filter((a) => a.k === 'made').length, 3);
});

/** The crafter's next pack frame heard by the home, and its answer lost on the way back, as a dropped socket loses it. */
const loseNextAnswer = (c) => {
  const pack = c.session.pack;
  c.session.pack = async (frame) => {
    c.session.pack = pack;
    await pack(frame);
    return { ok: false, why: 'offline' };
  };
};

test('made goods, an answer lost under claims on: a crafted piece asked for again is the piece the home took, under its id, held once by the page and the home and never flagged; a save between keeps it (mutants: the lost answer refused as spent; the lost answer dropped at the save)', async (t) => {
  const c = await crafter(t);
  // the goods of two Steel Longswords
  c.give(STEEL, 6);
  c.give('metal:copper', 2);
  c.give('leather:cured', 2);
  assert.equal((await c.book.refresh()).ok, true);
  const craftBlade = async () => {
    const crafted = await c.book.craft('longsword:steel', { name: 'Aldric', pay: c.pay('forge') }, c.mintCraft);
    assert.equal(crafted.ok, true, JSON.stringify(crafted));
    const provenance = crafted.data.pieces[0].provenance;
    return { provenance, blade: c.pieceOf((it) => it.provenance === provenance) };
  };
  const keptBlades = (provenance) => c.keptOf((it) => it.provenance === provenance);
  // asked again before any save: the home took it, and answers the id it took it under
  const first = await craftBlade();
  loseNextAnswer(c);
  await c.read();
  assert.equal(first.blade.uid, undefined, 'the answer never came');
  assert.equal(keptBlades(first.provenance).length, 1, 'the home took it');
  const again = await c.read();
  const asked = c.frames.at(-1).as.find((a) => a.it.provenance === first.provenance);
  const firstUid = keptBlades(first.provenance)[0].uid;
  assert.deepEqual(again.rs.find((r) => r.i === asked.i), { i: asked.i, uid: firstUid }, JSON.stringify(again));
  assert.equal(first.blade.uid, firstUid, "the page holds it under the home's id");
  // a save between the lost answer and the next ask: it keeps the piece under the id the home took it by
  const second = await craftBlade();
  loseNextAnswer(c);
  await c.read();
  const secondUid = keptBlades(second.provenance)[0]?.uid;
  assert.equal(typeof secondUid, 'string', 'the home took it');
  const saved = await c.H.checkpoint({ ...c.H.kept(), items: c.entity.items });
  assert.deepEqual(saved.items.filter((it) => it.provenance === second.provenance).map((it) => it.uid), [secondUid], 'the save keeps it once');
  await c.read();
  assert.equal(second.blade.uid, secondUid, "the page holds it under the home's id");
  for (const { provenance } of [first, second]) {
    assert.equal(c.entity.items.filter((it) => it.provenance === provenance).length, 1, 'the page holds it once');
    assert.equal(keptBlades(provenance).length, 1, 'and the home once');
  }
  const flags = c.H.home.held.flags ?? {};
  assert.deepEqual([flags['item-spent'], flags['item-piece']], [undefined, undefined], 'nothing honest flagged');
});

test('made goods, played under claims on: a temper and a reforge are the service\'s changes, kept with the wear the temper leaves (mutants: no made prover; the temper\'s wear refused)', async (t) => {
  const c = await crafter(t);
  const sword = c.pieceOf((it) => it.uid && it.rarity === undefined && it.quality === undefined && printOf(it) === printOf({ ...c.sword, uid: it.uid }));
  assert.ok(sword, 'the found sword is in the pack');
  // a blow's wear told first, so the home holds a wear of its own for the sword before the temper
  const powerRead = async () => {
    let said = null;
    for (let i = 0; i < PACK_POWER_EVERY; i++) said = (await c.read()) ?? said;
    return said;
  };
  await powerRead();
  sword.currentCondition -= 1;
  const worn = await powerRead();
  assert.deepEqual(c.frames.at(-1).ws, [[sword.uid, sword.currentCondition]], 'the fall is told');
  assert.equal(worn.ok, true, JSON.stringify(worn));
  const before = [sword.maxCondition, sword.currentCondition];
  const tempered = await c.book.temper('longsword:steel', 1, null, { pay: c.pay('forge') });
  assert.equal(tempered.ok, true, JSON.stringify(tempered));
  assert.equal(madeTempered(sword, tempered.data), true);
  const share = sword.currentCondition / sword.maxCondition;
  const one = await c.read();
  const change = c.frames.at(-1).us?.find((u) => u.it.uid === sword.uid);
  assert.ok(change && change.k === 'made', 'the change goes at once, with its word');
  assert.equal(one.us.find((u) => u.i === change.i).ok, true, JSON.stringify(one));
  assert.deepEqual(one.ws ?? [], [], 'the wear the temper left is no mend');
  assert.deepEqual([sword.quality, sword.currentCondition / sword.maxCondition], [2, share]);
  // the wear the page tells next is the tempered sword's own: the home holds it too, and sends none back
  const told = await powerRead();
  assert.deepEqual(c.frames.at(-1).ws, [[sword.uid, sword.currentCondition]], 'the wear the temper rose to is told');
  assert.deepEqual(told.ws ?? [], [], 'and the home holds that wear, so none comes back');
  assert.equal(sword.currentCondition / sword.maxCondition, share);
  // the save the page checkpoints keeps the better sword at its share of wear
  const after = await c.H.checkpoint({ ...c.H.kept(), items: c.entity.items });
  const keptSword = after.items.find((it) => it.uid === sword.uid);
  assert.deepEqual([keptSword.quality, keptSword.maxCondition, keptSword.currentCondition], [2, sword.maxCondition, sword.currentCondition]);
  assert.ok(sword.maxCondition > before[0] && sword.currentCondition > before[1], 'the temper raised the most and, at the same share, the wear');
  // the reforge: one line of the Magic sword, rolled on the service's seed
  const magic = c.pieceOf((it) => it.rarity === 'magic');
  const line = reforgeableLines(magic)[0];
  const reforged = await c.book.reforge('magic', reforgeCount(magic), { pay: c.pay('enchant') });
  assert.equal(reforged.ok, true, JSON.stringify(reforged));
  assert.ok(madeReforged(magic, line, reforged.data));
  const two = await c.read();
  const re = c.frames.at(-1).us?.find((u) => u.it.uid === magic.uid);
  assert.equal(two.us.find((u) => u.i === re.i).ok, true, JSON.stringify(two));
  const back = await c.H.checkpoint({ ...c.H.kept(), items: c.entity.items });
  assert.equal(printOf(back.items.find((it) => it.uid === magic.uid)), printOf(magic), 'the home keeps the reforged line');
});

/** A try for the next socket of `item` by hand, with a Chipped Ruby, as the bench asks it. @param {any} c @param {any} item */
const tryBySelf = (c, item) => {
  const { gear, nth, fails, isHard } = nextSocket(item);
  return c.book.socket({ gear, nth, fails, hard: isHard, gem: 'chipped-ruby', ore: null }, { on: item.uid });
};
/** A Jewelcrafter of rank `rank` with the goods of a first socket. @param {any} c @param {number} [rank] */
const jeweler = async (c, rank = 25) => {
  c.raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(c.who.id, c.who.character, 'jewelcrafting', xpForRank(rank));
  c.give('metal:silver', 30);
  c.give('metal:brass', 10);
  c.give('gem:chipped-ruby', 10);
  assert.equal((await c.book.refresh({ force: true })).ok, true);
};

test('made goods, played under claims on: a failed try for a socket and the one that opens it are kept on the found sword, and a Socket Kit arrives with its record (mutants: no socket made at the judge; the kit unread)', async (t) => {
  const c = await crafter(t);
  await jeweler(c);
  const sword = c.pieceOf((it) => it.uid && it.templateIndex === c.sword.templateIndex && it.rarity === undefined);
  const told = async () => {
    const answer = await c.read();
    const change = c.frames.at(-1).us?.find((u) => u.it.uid === sword.uid);
    assert.equal(change?.k, 'made', 'the change goes with its word');
    assert.equal(answer.us.find((u) => u.i === change.i).ok, true, JSON.stringify(answer));
    const after = await c.H.checkpoint({ ...c.H.kept(), items: c.entity.items });
    return after.items.find((it) => it.uid === sword.uid);
  };
  const failed = await steered(0xff, () => tryBySelf(c, sword));
  assert.deepEqual([failed.ok, failed.data?.opened], [true, false], JSON.stringify(failed));
  assert.equal(madeSocketed(sword, failed.data), true);
  assert.deepEqual([(await told()).socketFails, sword.sockets], [1, undefined]);
  const opened = await steered(0x00, () => tryBySelf(c, sword));
  assert.equal(opened.data?.opened, true, JSON.stringify(opened));
  assert.equal(madeSocketed(sword, opened.data), true);
  const held = await told();
  assert.deepEqual([held.socketFails, held.sockets], [undefined, ['empty']]);
  // a kit made at the bench arrives as every crafted piece does, by its record
  const kit = await c.book.craft('socket-kit-weapon:silver', { gems: ['gem:chipped-ruby'], pay: async () => ({ ok: true, st: null }) }, c.mintCraft);
  assert.equal(kit.ok, true, JSON.stringify(kit));
  const came = await c.read();
  assert.equal(came.rs.every((r) => !r.no), true, JSON.stringify(came));
  assert.equal(c.keptOf(isSocketKit).length, 1);
});

test("made goods, a cheating bot under claims on: a socket with no word, one try's word laid twice, on another sword or on a piece with other failed tries are refused, and the home's piece stands (mutants: the socket's good not matched to the piece)", async (t) => {
  const c = await crafter(t);
  await jeweler(c);
  let q = 1000;
  const send = async (it, mg = null) => {
    q += 1;
    await c.H.sendOnce({ t: 'pack', q, us: [{ i: hex(0xd000 + q), it, ...(mg ? { k: 'made', pf: { mg } } : {}) }] });
    return c.H.ws.frames.find((x) => x.t === 'packed' && x.q === q).us[0];
  };
  const [first, second] = c.entity.items.filter((it) => it.uid && it.templateIndex === c.sword.templateIndex && it.rarity === undefined);
  const word = (await steered(0x00, () => tryBySelf(c, first))).data;
  assert.equal(word.opened, true);
  const own = { ...structuredClone(first), sockets: ['empty'] };
  assert.equal((await send(own)).ok, false, "the page's own socket");
  const two = { ...structuredClone(first), sockets: ['empty', 'empty'] };
  assert.equal((await send(two, [word.mw])).ok, false, 'two sockets for one try');
  assert.equal((await send(own, [word.mw])).ok, true, "the service's word");
  assert.equal((await send({ ...structuredClone(second), sockets: ['empty'] }, [word.mw])).ok, false, 'a word already spent');
  // the second sword has a failed try: a word for a sword with none is not its word
  const fail = (await steered(0xff, () => tryBySelf(c, second))).data;
  const once = { ...structuredClone(second), socketFails: 1 };
  assert.equal((await send(once, [fail.mw])).ok, true);
  const fresh = (await steered(0x00, () => c.book.socket({ gear: 'weapon', nth: 1, fails: 0, hard: false, gem: 'chipped-ruby', ore: null }, { on: 'another piece' }))).data;
  assert.equal(fresh.opened, true);
  assert.equal((await send({ ...structuredClone(second), sockets: ['empty'] }, [fresh.mw])).ok, false, 'a word for other failed tries');
  // the page's save says a socket on the second one all the same: the home's copy stands
  const cheat = c.entity.items.map((it) => (it.uid === second.uid ? { ...it, sockets: ['empty'] } : it.uid === first.uid ? own : it));
  const after = await c.H.checkpoint({ ...c.H.kept(), items: cheat });
  const shown = (/** @type {any} */ piece) => after.items.filter((it) => it.uid === piece.uid).map((it) => [it.sockets, it.socketFails]);
  assert.deepEqual([shown(first), shown(second)], [[[['empty'], undefined]], [[undefined, 1]]]);
});

/** A made word with its claims changed and its signature kept, as a bot forges one. @param {string} word @param {(c: any) => void} edit */
const forged = (word, edit) => {
  const [v, body, sig] = word.split('.');
  const c = JSON.parse(Buffer.from(body, 'base64url').toString('utf8'));
  edit(c);
  return `${v}.${Buffer.from(JSON.stringify(c)).toString('base64url')}.${sig}`;
};

test('made goods, a cheating bot under claims on: a forged word, a word spent twice, its own count, another character\'s word, a piece better than its record and a change with no word or a spent one are refused, and nothing is kept for them (mutants: a word spent twice; the count the page names; a word of another character; a copy of a heard piece taken)', async (t) => {
  const c = await crafter(t, { beside: true });
  const B = c.B;
  // what the home says of each refusal, read as its log
  const logged = [];
  const log = console.log;
  console.log = (...a) => (logged.push(a.join(' ')), log(...a));
  t.after(() => (console.log = log));
  let q = 1000;
  /** A frame as the bot sends it, and the home's answer to it. */
  const frame = async (f) => {
    const n = ++q;
    await c.H.send({ t: 'pack', q: n, ...f });
    return c.H.ws.frames.find((x) => x.t === 'packed' && x.q === n);
  };
  const id = () => hex(0xc000 + q);
  // an honest mix first, kept: its word is what the bot has to work with
  const paid = await c.pay('alchemy')();
  const brewed = await steered(0x00, () => c.book.mix(MIX, 1, null, { pay: async () => paid }, c.mintCraft));
  assert.equal((await c.read()).rs.every((r) => !r.no), true);
  const mw = brewed.data.mw;
  const potion = { ...potionsMadeOf(brewed.data)[0], stackCount: 1 };
  const key = stackKeyOf(potion);
  const have = () => potionCount(c.H.kept().items, key);
  const held = have();
  assert.equal(held, brewed.data.made);
  // the same word for another rise of the same potion: spent
  let r = await frame({ as: [{ i: id(), k: 'made', it: potion, n: held + 2, pf: { mg: [mw] } }] });
  assert.equal(r.rs[0].no, 'spent', JSON.stringify(r));
  // the word's count raised, its signature kept: not the service's
  r = await frame({ as: [{ i: id(), k: 'made', it: potion, n: held + 3, pf: { mg: [forged(mw, (x) => (x.g[0][2] = 3))] } }] });
  assert.equal(r.rs[0].no, 'forged', JSON.stringify(r));
  // the word's id changed, so it would not be spent: not the service's either
  r = await frame({ as: [{ i: id(), k: 'made', it: potion, n: held + 2, pf: { mg: [forged(mw, (x) => (x.m = 'f'.repeat(16)))] } }] });
  assert.equal(r.rs[0].no, 'forged', JSON.stringify(r));
  assert.equal(have(), held, 'nothing kept for any of them');
  // a second honest mix, the bot naming five where the word says two: held to the word's count
  for (const k of MIX) c.give(k, 2);
  const v = (await c.pay('alchemy')()).st.v;
  const again = await steered(0x00, () => c.H.S.call('/v1/prof/mix', { character: c.who.character, keys: MIX, tries: 2, rid: 'bot-mix-000001', v }, c.who.secret));
  assert.equal(again.status, 200, JSON.stringify(again.body));
  const made = again.body.made;
  assert.equal(made, 2);
  await c.H.sendOnce({ t: 'pack', q: ++q, as: [{ i: id(), k: 'made', it: potion, n: held + 5, pf: { mg: [again.body.mw] } }] });
  r = c.H.ws.frames.find((x) => x.t === 'packed' && x.q === q);
  assert.deepEqual([r.rs[0].no, r.rs[0].most], ['wait', held + made], JSON.stringify(r));
  // past the wait, the room the word gave is all there is, and the page holds to it
  for (const [k, at] of c.H.home.late) c.H.home.late.set(k, at - ARRIVAL_LATE_MS);
  r = await frame({ as: [{ i: id(), k: 'find', it: potion, n: held + 5 }] });
  assert.deepEqual([r.rs[0].no, r.rs[0].most], ['source', held + made], JSON.stringify(r));
  r = await frame({ as: [{ i: id(), k: 'find', it: potion, n: held + made }] });
  assert.equal(r.rs[0].no, undefined, JSON.stringify(r));
  assert.equal(have(), held + made, "the word's count kept, never the page's");
  // the service asked again with the same id, later, answers the same word with the work's time: spent once already
  skew.ms += 5000;
  const repeat = await c.H.S.call('/v1/prof/mix', { character: c.who.character, keys: MIX, tries: 2, rid: 'bot-mix-000001', v }, c.who.secret);
  assert.deepEqual([repeat.body.repeat, repeat.body.mw], [true, again.body.mw], 'the same request, the same word');
  r = await frame({ as: [{ i: id(), k: 'made', it: potion, n: held + 2 * made, pf: { mg: [repeat.body.mw] } }] });
  assert.equal(r.rs[0].no, 'spent', JSON.stringify(r));
  assert.equal(have(), held + made);
  // another character's word: Brenna withdraws iron, and the bot brings her word for its own iron
  c.give('ingot:iron', 2, B.a);
  const hers = await c.H.S.call('/v1/stores/withdraw', { character: B.a.character, material: 'ingot:iron', qty: 2, rid: 'bren-withdraw-01' }, B.a.secret);
  assert.equal(typeof hers.body.mw, 'string', JSON.stringify(hers.body));
  const ironIt = { ...c.entity.items.find((it) => it) };
  const ingot = (() => {
    const e = { items: [] };
    withdrawIntoPack(e, 'ingot:iron', 1);
    return e.items[0];
  })();
  r = await frame({ as: [{ i: id(), k: 'made', it: ingot, n: 2, pf: { mg: [hers.body.mw] } }] });
  assert.equal(r.rs[0].no, 'foreign', JSON.stringify(r));
  assert.equal(potionCount(c.H.kept().items, stackKeyOf(ingot)), 0, 'no iron kept');
  assert.ok(ironIt);
  // a crafted piece better than its record: its record's word proves the piece it names, not this one
  const crafted = await c.book.craft('longsword:steel', { name: 'Aldric', pay: c.pay('forge') }, () => {});
  const p = crafted.data.pieces[0];
  const blade = mintPieces({ ...crafted.data, pieces: [p] })[0];
  r = await frame({ as: [{ i: id(), k: 'made', it: { ...blade, maxDamage: blade.maxDamage + 20 }, pf: { mg: [p.record] } }] });
  assert.equal(r.rs[0].no, 'unlike', JSON.stringify(r));
  // the same piece as made arrives; then its record a second time, on a copy of it. Until a save holds the blade's id,
  // the copy may be the page asking again after a lost answer: it is answered the blade's own id, never a second blade
  r = await frame({ as: [{ i: id(), k: 'made', it: blade, pf: { mg: [p.record] } }] });
  const bladeUid = r.rs[0].uid;
  assert.ok(typeof bladeUid === 'string', JSON.stringify(r));
  r = await frame({ as: [{ i: id(), k: 'made', it: { ...blade }, pf: { mg: [p.record] } }] });
  assert.deepEqual(r.rs[0], { i: r.rs[0].i, uid: bladeUid }, JSON.stringify(r));
  assert.equal(c.keptOf((it) => it.provenance === p.provenance).length, 1, 'one blade kept');
  // a save holds the blade under its id, a copy beside it: the copy is no piece, and asked for after it is spent
  await c.H.checkpoint({ ...c.H.kept(), items: [...c.H.kept().items, { ...blade }] });
  r = await frame({ as: [{ i: id(), k: 'made', it: { ...blade }, pf: { mg: [p.record] } }] });
  assert.equal(r.rs[0].no, 'spent', JSON.stringify(r));
  assert.equal(c.keptOf((it) => it.provenance === p.provenance).length, 1, 'one blade kept');
  // a temper with no word, with a forged one, and the one word laid on a second sword: refused, the sword as the home
  // holds it coming back
  const swords = c.entity.items.filter((it) => it.uid && it.templateIndex === c.sword.templateIndex && it.rarity === undefined && it.quality === undefined);
  assert.equal(swords.length, 2);
  const tempered = await c.book.temper('longsword:steel', 1, null, { pay: c.pay('forge') });
  const better = structuredClone(swords[0]);
  assert.equal(temperItem(better, tempered.data), true);
  r = await frame({ us: [{ i: id(), it: better }] });
  assert.deepEqual([r.us[0].ok, r.us[0].it?.quality], [false, undefined], "no word: the page's own change");
  r = await frame({ us: [{ i: id(), it: better, k: 'made', pf: { mg: [forged(tempered.data.mw, (x) => (x.g[0][2] = 3))] } }] });
  assert.deepEqual([r.us[0].ok, r.us[0].it?.quality], [false, undefined], JSON.stringify(r));
  r = await frame({ us: [{ i: id(), it: better, k: 'made', pf: { mg: [tempered.data.mw] } }] });
  assert.equal(r.us[0].ok, true, 'the word the service gave');
  const twin = structuredClone(swords[1]);
  assert.equal(temperItem(twin, tempered.data), true);
  r = await frame({ us: [{ i: id(), it: twin, k: 'made', pf: { mg: [tempered.data.mw] } }] });
  assert.deepEqual([r.us[0].ok, r.us[0].it?.uid, r.us[0].it?.quality], [false, twin.uid, undefined], 'the same word on another sword');
  assert.ok(logged.some((l) => l.includes('pieces: power spent')), 'the home says why');
});

test('made goods, a carried harvest under claims on: the service\'s one word gives each of its goods once, a material and its gem rising in one frame; again, each is spent (mutants: one word spent by its first good)', async (t) => {
  const c = await crafter(t);
  // the word the harvest route signs for a carried haul of three Copper and a Ruby, as the service mints it
  const answer = { ok: true, carry: true, material: 'metal:copper', qty: 3, gem: 'gem:ruby' };
  const ctx = { db: c.H.S.env.DB, subtle: globalThis.crypto.subtle, nowS: Math.floor(Date.now() / 1000) };
  const { mw } = await madeWordOf(ctx, c.H.S.env, { id: c.who.id }, '/v1/prof/harvest', { character: c.who.character, rid: 'haul-0000000001' }, answer);
  assert.equal(typeof mw, 'string');
  // a harvest that went to the Stores put nothing in the pack: no word
  assert.deepEqual(await madeWordOf(ctx, c.H.S.env, { id: c.who.id }, '/v1/prof/harvest', { character: c.who.character, rid: 'haul-0000000002' }, { ...answer, carry: false }), {});
  const stuff = (key) => {
    const e = { items: [] };
    withdrawIntoPack(e, key, 1);
    return e.items[0];
  };
  const copper = stuff('metal:copper');
  const ruby = stuff('gem:ruby');
  const have = (it) => potionCount(c.H.kept().items, stackKeyOf(it));
  const had = have(copper);
  let q = 2000;
  const frame = async (f) => {
    const n = ++q;
    await c.H.send({ t: 'pack', q: n, ...f });
    return c.H.ws.frames.find((x) => x.t === 'packed' && x.q === n);
  };
  let r = await frame({
    as: [
      { i: hex(0xd001), k: 'made', it: copper, n: had + 3, pf: { mg: [mw] } },
      { i: hex(0xd002), k: 'made', it: ruby, n: 1, pf: { mg: [mw] } },
    ],
  });
  assert.deepEqual(r.rs.map((x) => x.no), [undefined, undefined], JSON.stringify(r));
  assert.deepEqual([have(copper), have(ruby)], [had + 3, 1]);
  r = await frame({
    as: [
      { i: hex(0xd003), k: 'made', it: copper, n: had + 6, pf: { mg: [mw] } },
      { i: hex(0xd004), k: 'made', it: ruby, n: 2, pf: { mg: [mw] } },
    ],
  });
  assert.deepEqual(r.rs.map((x) => x.no), ['spent', 'spent'], JSON.stringify(r));
  assert.deepEqual([have(copper), have(ruby)], [had + 3, 1]);
});

/** A brew's row as the station kept it before the brew retired: asked again with its id, the service answers it and
 *  its word, so a Potent brew's potions still arrive as made. */
const oldBrew = (c, rid, potent, count = 2) =>
  c.raw
    .prepare(`INSERT INTO prof_brews (player, rid, char_id, potion, keys, count, potent, unbruised, steps, xp, first, at, n, witnessed)
      VALUES (?, ?, ?, 'healing', '[]', ?, ?, 0, 0, 0, 0, ?, ?, 1)`)
    .run(c.who.id, rid, c.who.character, count, potent, Math.floor(Date.now() / 1000), `n-${rid}`);
const askedAgain = async (c, rid) => {
  const v = (await c.pay('alchemy')()).st.v;
  const r = await c.H.S.call('/v1/prof/brew', { character: c.who.character, rid, v }, c.who.secret);
  assert.deepEqual([r.status, r.body.repeat], [200, true], JSON.stringify(r.body));
  return r.body;
};
const potentCount = (items, key, pt) => items.filter((it) => stackKeyOf(it) === key && (it.potent ?? 0) === pt).reduce((n, it) => n + (it.stackCount ?? 1), 0);

test('made goods, a Potent brew played under claims on: an old brew asked again beside plain potions of its recipe, its word proves it as Potent and the home keeps both stacks as made (mutants: the Potent share unread)', async (t) => {
  const c = await crafter(t);
  // the page's answer to each, as the book takes it: the word told, then the potions minted
  const answered = (data) => {
    madeAnswered(data);
    c.mintCraft(data);
    return { ok: true, data };
  };
  oldBrew(c, 'old-brew-000101', 0);
  oldBrew(c, 'old-brew-000102', 25);
  const plain = answered(await askedAgain(c, 'old-brew-000101'));
  assert.equal(plain.data.potent, 0);
  const key = stackKeyOf(brewItems(plain.data)[0]);
  assert.equal((await c.read()).rs.every((r) => !r.no), true);
  // a Potent brew: its potions a stack of their own in the pack, after the plain one
  const potent = answered(await askedAgain(c, 'old-brew-000102'));
  assert.equal(potent.data.potent, 25);
  assert.deepEqual([potentCount(c.entity.items, key, 0), potentCount(c.entity.items, key, 25)], [plain.data.count, potent.data.count]);
  const one = await c.read();
  const sent = c.frames.at(-1).as.find((a) => stackKeyOf(a.it) === key);
  assert.deepEqual([sent.it.potent, sent.n], [25, plain.data.count + potent.data.count], 'the rise is the piece its word was told for');
  assert.equal(one.rs.find((r) => r.i === sent.i).no, undefined, JSON.stringify(one));
  const kept = c.H.kept().items;
  assert.deepEqual([potentCount(kept, key, 0), potentCount(kept, key, 25)], [plain.data.count, potent.data.count], 'the home keeps the plain and the Potent as made');
  // a checkpoint of the page's pack keeps each as made: the share held is the home's (pieceBook.js stackPowersKept)
  const after = await c.H.checkpoint({ ...c.H.kept(), items: c.entity.items });
  assert.deepEqual([potentCount(after.items, key, 0), potentCount(after.items, key, 25)], [plain.data.count, potent.data.count]);
  assert.equal((c.H.home.held.flags ?? {})['item-stack-power'], undefined, 'nothing honest flagged');
});

test('made goods, a cheating bot under claims on: a plain brew\'s word laid on Potent potions of its recipe is refused, and a Potent word on plain ones too; each word proves what it made (mutants: the Potent share unread)', async (t) => {
  const c = await crafter(t);
  let q = 3000;
  const frame = async (f) => {
    const n = ++q;
    await c.H.send({ t: 'pack', q: n, ...f });
    return c.H.ws.frames.find((x) => x.t === 'packed' && x.q === n);
  };
  // the bot's own old brews, asked again through the service and never through the pack watch: a plain one, a Potent one
  oldBrew(c, 'bot-brew-000201', 0);
  oldBrew(c, 'bot-brew-000202', 25);
  const plain = await askedAgain(c, 'bot-brew-000201');
  const strong = await askedAgain(c, 'bot-brew-000202');
  assert.deepEqual([plain.potent, strong.potent], [0, 25]);
  const plainIt = { ...brewItems(plain)[0], stackCount: 1 };
  const potentIt = { ...brewItems({ ...plain, potent: 25 })[0], stackCount: 1 };
  const key = stackKeyOf(plainIt);
  assert.equal(stackKeyOf(potentIt), key, 'one kind to the home\'s count');
  const kept = () => [potentCount(c.H.kept().items, key, 0), potentCount(c.H.kept().items, key, 25)];
  // the plain word on Potent potions: not what it made
  let r = await frame({ as: [{ i: hex(0xe001), k: 'made', it: potentIt, n: plain.count, pf: { mg: [plain.mw] } }] });
  assert.equal(r.rs[0].no, 'unlike', JSON.stringify(r));
  // the Potent word on plain potions: not what it made either
  r = await frame({ as: [{ i: hex(0xe002), k: 'made', it: plainIt, n: strong.count, pf: { mg: [strong.mw] } }] });
  assert.equal(r.rs[0].no, 'unlike', JSON.stringify(r));
  assert.deepEqual(kept(), [0, 0], 'nothing kept for either');
  // each word on what it made, unspent by the refusals: kept as made
  r = await frame({ as: [{ i: hex(0xe003), k: 'made', it: plainIt, n: plain.count, pf: { mg: [plain.mw] } }] });
  assert.equal(r.rs[0].no, undefined, JSON.stringify(r));
  r = await frame({ as: [{ i: hex(0xe004), k: 'made', it: potentIt, n: plain.count + strong.count, pf: { mg: [strong.mw] } }] });
  assert.equal(r.rs[0].no, undefined, JSON.stringify(r));
  assert.deepEqual(kept(), [plain.count, strong.count]);
});

test('made book: past its 96 goods the oldest go and the floor keeps them out; a word older than its life is stale (mutants: no floor; no life)', () => {
  let book = null;
  for (let n = 0; n <= MADE_SPENT_MAX; n++) book = madeSpent(book, `${hex(n)}.0`, 1000 + n);
  const b = madeBookOf(book);
  assert.equal(b.s.length, MADE_SPENT_MAX);
  assert.equal(b.f, 1001, 'the oldest let go, the floor past its time');
  const word = (m, i) => ({ v: { m, i, w: 'brew', g: [['potion', 'healing', 2, 0]] }, outs: [{ s: 'k', n: 2 }] });
  const like = (o) => o.s === 'k';
  const at = { nowS: 2000, one: false };
  assert.deepEqual(madeVerdict(book, [word(hex(0), 1000)], like, at), { no: 'stale' }, 'the first good, let go, still refused');
  assert.deepEqual(madeVerdict(book, [word(hex(1), 1001)], like, at), { no: 'spent' });
  const fresh = madeVerdict(book, [word(hex(500), 1500)], like, at);
  assert.deepEqual([fresh.ids, fresh.n], [[`${hex(500)}.0`], 2]);
  assert.deepEqual(madeVerdict(null, [word(hex(501), 10)], like, { nowS: 10 + MADE_LIFE_S + 1, one: false }), { no: 'stale' });
  assert.deepEqual(madeVerdict(null, [{ v: { no: 'foreign' }, outs: [] }, { v: { no: 'forged' }, outs: [] }], like, at), { no: 'foreign' });
});
