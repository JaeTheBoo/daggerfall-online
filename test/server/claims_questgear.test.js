// A questline's ending gear where the home holds the rules (claims on), over the real vault and the real judge: the
// giant's quest (M0B00Y16), whose sheet pays a choice of three at its ends. The judge mints the three for the
// character the home's save restores, on the home's seed, and the home holds them to the ending's steps: the giant
// slain, a building sat in on the way, the questor's seat at the end. The page shows what the end's answer carries.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questGearOf } from '../../game-server/src/questGear.js';
import { restoredSheet } from '../../game-server/src/character.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questKeyOf, questGearSym, questGearSeed, QUEST_WON_MAX, questBookOf, questWon, questNameFree, questPieceProved } from '../../src/net/realm/questBook.js';
import { SHEETS } from '../../src/systems/questlines/qlSheets.js';
import { freshSave } from '../realmSeat.mjs';
import { rollRewardChoice } from '../../src/systems/questlines/qlRewards.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { OFFERS_MAX } from '../../src/systems/questlines/qlLayer.js';
import { SAVE_VERSION } from '../../src/systems/save/save.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { standHome } from '../homeHarness.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
// the judge, and a place's stock that holds none of the pieces asked of it
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: {
      fetch: async (/** @type {Request} */ req) => {
        const bytes = new Uint8Array(await req.arrayBuffer());
        if (req.url.endsWith(STOCK_PATH)) return Response.json({ ok: true, got: JSON.parse(new TextDecoder().decode(bytes)).take.map(() => false) });
        return Response.json(judgeBody(bytes, judgeCtx).body);
      },
    },
  });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const S = 'M0B00Y16';
const GIANT = 16;
const FEED = 'f'.repeat(16);
const GUILD = 'interior:m4326545.100';
const STORE = 'interior:m4326545.200';
const DEN = 'dungeon:m4326545.300';

/** A character's home under `mode`, its quest taken in the guild. @param {string} [mode] @param {any} [beside] */
async function stood(mode = 'on', beside = null) {
  const H = await standHome(mode, { goldPieces: 100, items: [], characterId: beside ? 'c-brana' : 'c-aldric' }, beside ? { beside, name: 'Brana' } : {});
  withJudge(H.env);
  let q = 0;
  let s = 0;
  await H.home._seat(GUILD, true);
  const n = questBookHeld(H.home.held)?.n ?? 0;
  await H.send({ t: 'quest', q: ++q, k: 'take', s: S, n, f: 0, rp: 1000 });
  assert.equal(H.ws.last('quested').ok, true);
  const killed = (/** @type {number} */ t) => H.home._events(FEED, [{ s: ++s, ci: H.a.character, k: 'kill', t, l: 9 }]);
  const walk = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await H.home._seat(from, false);
    await H.home._seat(to, true);
  };
  /** The page's end on ending `o`: the answer. @param {string} o */
  const end = async (o) => {
    await H.send({ t: 'quest', q: ++q, k: 'end', s: S, ok: 1, o });
    return H.ws.last('quested');
  };
  const pack = async (/** @type {any} */ it) => {
    await H.send({ t: 'pack', q: ++q, as: [{ i: U(++q), k: 'quest', it }] });
    return H.ws.last('packed').rs[0];
  };
  /** The quest played honestly: the giant slain in its den, the merchant led to the store, the questor's seat. */
  const played = async () => {
    await walk(GUILD, DEN);
    await killed(GIANT);
    await walk(DEN, STORE);
    await walk(STORE, GUILD);
  };
  const inSave = (/** @type {any} */ it) => JSON.parse(H.home.held.save).items.some((/** @type {any} */ x) => printOf(x) === printOf(it));
  return { H, n, killed, walk, end, pack, played, inSave };
}

test('ending gear, an honest page under claims on: the end mints the three, the one chosen is laid and kept through a checkpoint (mutants: no gear on the end; the steps not kept; the piece not proved)', async () => {
  const { H, n, end, pack, played, inSave } = await stood();
  await played();
  const r = await end('rescued');
  assert.equal(r.ok, true);
  assert.equal(r.gear?.length, 3, JSON.stringify(r).slice(0, 300));
  r.gear.forEach((/** @type {any} */ p, /** @type {number} */ i) => assert.equal(p.item.questKey, questKeyOf(S, n, questGearSym(i))));
  // a first-level character's quest is of the first tier; `rescued` keeps its own pay, the better of the two endings
  // no play the server sees tells apart (claims_gearseen.test.js): Magic or Rare
  assert.ok(r.gear.every((/** @type {any} */ p) => p.item.isIdentified === true && ['magic', 'rare'].includes(p.tier)), JSON.stringify(r.gear.map((/** @type {any} */ p) => p.tier)));
  const won = questBookHeld(H.home.held).t.find((/** @type {any} */ t) => t.s === S);
  assert.equal(won.w, 1);
  assert.deepEqual(won.st['ql-0'], [[]], 'every step held at the end');
  // the same quest taken again while its gear waits: a new take, the gear still the character's
  await H.send({ t: 'quest', q: 900, k: 'take', s: S, n: n + 1, f: 0, rp: 1000 });
  assert.equal(H.ws.last('quested').ok, true, JSON.stringify(H.ws.last('quested')));
  const got = await pack(r.gear[1].item);
  assert.ok(got.uid, JSON.stringify(got));
  assert.equal(got.no, undefined);
  assert.ok(inSave(r.gear[1].item), 'the save holds it at once');
  const save = await H.checkpoint({ ...H.kept(), items: JSON.parse(H.home.held.save).items });
  assert.ok(save.items.some((/** @type {any} */ x) => x.uid === got.uid), 'kept through the checkpoint');
  // the ended take stands on only for the gold its page has not claimed yet (questBook.js goldKept): its pieces are spent
  assert.equal((questBookHeld(H.home.held)?.t ?? []).some((/** @type {any} */ t) => t.s === S && t.w && t.p?.length), false, 'the gear is spent');
  assert.ok((questBookHeld(H.home.held)?.t ?? []).some((/** @type {any} */ t) => t.s === S && t.n === n + 1), 'the new take runs');
  // the restart reads the same record
  const back = await H.restart();
  assert.ok(JSON.parse(back.home.held.save).items.some((/** @type {any} */ x) => x.uid === got.uid));
});

test('ending gear, packed before the kill tells: kept under its id, laid on the kill (mutants: laid with no giant; left waiting)', async () => {
  const { H, end, pack, walk, killed, inSave } = await stood();
  await walk(GUILD, DEN);
  await walk(DEN, STORE);
  await walk(STORE, GUILD);
  const r = await end('rescued');
  assert.equal(r.gear?.length, 3);
  const got = await pack(r.gear[0].item);
  assert.ok(got.uid, 'kept under the id answered');
  assert.equal(inSave(r.gear[0].item), false, 'not the save\'s before the giant');
  // a second of the three while the first is kept: the first is the one chosen
  assert.equal((await pack(r.gear[2].item)).no, 'source');
  await H.checkpoint({ ...H.kept(), items: [] });
  await killed(0);
  assert.equal(inSave(r.gear[0].item), false);
  await killed(GIANT);
  assert.ok(inSave(r.gear[0].item), 'laid on the kill');
  assert.equal(inSave(r.gear[2].item), false);
  assert.ok(H.ws.all('own').some((/** @type {any} */ f) => (f.a ?? []).some((/** @type {any} */ x) => x.uid === got.uid)), 'told to the page');
});

test('ending gear, cheats under claims on: before the end, a better piece, twice, the greater ending unplayed (mutants: an open take proves gear; one of three not spending the rest; the print not checked)', async () => {
  const { H, n, end, pack, played, killed, walk, inSave } = await stood();
  // the page knows the seed: it rolls the judge's own pieces and packs one before the quest is done
  const sheet = restoredSheet({ ...JSON.parse(H.home.held.save), v: SAVE_VERSION }, judgeCtx.spellsByIndex);
  const early = asOnlinePage(() => questGearOf(sheet, { s: S, sd: questBookHeld(H.home.held).sd, n, o: 'rescued', lv: 1, nd: 1 }));
  assert.ok(early?.pieces.length);
  const before = await pack(early.pieces[0].item);
  assert.equal(before.no, 'source', 'no gear while the quest runs');
  await played();
  const r = await end('rescued');
  assert.equal(r.gear.length, 3);
  assert.equal(printOf(r.gear[0].item), printOf(early.pieces[0].item), 'the same dice');
  // a better piece than the mint under its key: the same dice rolled at the top tier and a high level, a lawful piece
  const minted = new Set(r.gear.map((/** @type {any} */ p) => printOf(p.item)));
  const seed = questGearSeed(questBookHeld(H.home.held).sd, n, S, 'rescued');
  const top = asOnlinePage(() => [0, 1, 2, 3].flatMap((d) => rollRewardChoice({ seed: seed + d, level: 30, tier: 4, entity: sheet }))).find((p) => !minted.has(printOf(p.item)));
  assert.ok(top, 'a piece the mint did not make');
  assert.equal((await pack({ ...top.item, questKey: r.gear[0].item.questKey })).no, 'source');
  // and the mint's own with a power added
  const forged = { ...r.gear[0].item, rarity: 'legendary', enchantments: [...(r.gear[0].item.enchantments ?? []), { type: 1, param: 1 }] };
  assert.ok(['source', 'law'].includes((await pack(forged)).no));
  const one = await pack(r.gear[2].item);
  assert.ok(one.uid);
  // the choice is spent: neither of the other two, nor the same one again under a new id
  assert.equal((await pack(r.gear[0].item)).no, 'source');
  assert.equal((await pack({ ...r.gear[2].item, uid: undefined })).no, 'source');
  // a second end of the same quest mints nothing
  const again = await end('rescued');
  assert.equal(again.gear, undefined);
  await H.checkpoint({ ...H.kept(), items: [...JSON.parse(H.home.held.save).items, r.gear[0].item, r.gear[1].item] });
  assert.equal(inSave(r.gear[0].item) || inSave(r.gear[1].item), false);
  assert.ok(inSave(r.gear[2].item));

  // the greater ending claimed on a quest whose merchant was never led out: no building sat in, so it is never laid
  const B = await stood();
  await B.walk(GUILD, DEN);
  await B.killed(GIANT);
  await B.walk(DEN, GUILD);
  const rb = await B.end('rescued');
  assert.equal(rb.gear.length, 3);
  const kept = await B.pack(rb.gear[0].item);
  assert.ok(kept.uid);
  await B.H.checkpoint({ ...B.H.kept(), items: [...JSON.parse(B.H.home.held.save).items, rb.gear[0].item] });
  assert.equal(B.inSave(rb.gear[0].item), false, 'held to the step it skipped');
  void killed;
  void walk;
});

test("ending gear, another character's: its pieces prove nothing on a home whose take minted others (mutants: a take of another seed proves the print)", async () => {
  const A = await stood();
  await A.played();
  const ra = await A.end('rescued');
  assert.equal(ra.gear.length, 3);
  const B = await stood('on', A.H);
  await B.played();
  const rb = await B.end('rescued');
  assert.equal(rb.gear.length, 3);
  assert.notEqual(printOf(ra.gear[0].item), printOf(rb.gear[0].item));
  const theirs = { ...ra.gear[0].item, questKey: questKeyOf(S, B.n, questGearSym(0)) };
  assert.equal((await B.pack(theirs)).no, 'source');
  assert.equal((await B.pack(ra.gear[1].item)).no, 'source');
  assert.ok((await B.pack(rb.gear[1].item)).uid, 'its own still stands');
});

test('ending gear, claims log: minted and told, the piece taken as it stands', async () => {
  const { end, pack, played } = await stood('log');
  await played();
  const r = await end('done');
  assert.equal(r.gear?.length, 3);
  const got = await pack(r.gear[0].item);
  assert.notEqual(got.no, 'kept');
});

test('ending gear, the book keeps no fewer ended takes than the page keeps offers waiting', () => {
  assert.ok(QUEST_WON_MAX >= OFFERS_MAX);
  // past the most, the oldest naming no piece goes first
  const t = Array.from({ length: QUEST_WON_MAX + 2 }, (_, i) => ({ s: `S${i}`, n: i, at: 0, w: 1, ...(i === 0 ? { nq: 'ql-0' } : {}), p: [['ql-0', 'p0', 1]] }));
  const kept = questBookOf({ t })?.t ?? [];
  assert.equal(kept.length, QUEST_WON_MAX);
  assert.deepEqual(kept.slice(0, 2).map((x) => x.s), ['S0', 'S3']);
});

test('ending gear, a named piece: the judge names it only while its name is free, and the one taken spends it (mutants: named whatever the book says; the name not spent)', () => {
  const sheet = restoredSheet({ ...freshSave({ name: 'Aldric', characterId: 'c-named' }), v: SAVE_VERSION }, judgeCtx.spellsByIndex);
  const sd = '0123456789abcdef';
  const ask = (/** @type {string} */ s, /** @type {string} */ o, more = {}) => asOnlinePage(() => questGearOf(sheet, { s, sd, n: 3, o, lv: 12, ...more }));
  // the first named ending whose card this character can wear
  let found = null;
  for (const [s, sh] of SHEETS) for (const o of sh.outcomes ?? []) if (!found && o.named && ask(s, o.id, { nd: 1 })?.pieces.some((p) => p.named)) found = { s, o: o.id };
  assert.ok(found, 'some ending names a card this character wears');
  const named = /** @type {any} */ (ask(found.s, found.o, { nd: 1 }));
  assert.equal(ask(found.s, found.o)?.pieces.some((p) => p.named), false, 'its name spent, the card is unnamed');
  const at = named.pieces.findIndex((/** @type {any} */ p) => p.named);
  const prints = Object.fromEntries(named.pieces.map((/** @type {any} */ p, /** @type {number} */ i) => [questGearSym(i), [printOf(p.item), 1, 1, -1]]));
  const book = { sd, n: 4, t: [{ s: found.s, n: 3, at: 0 }] };
  const won = questWon(book, found.s, { prints, named: questGearSym(at), steps: [[]], rooms: [] });
  assert.ok(won);
  assert.equal(questNameFree(won, found.s), false, 'a waiting name is not rolled twice');
  const other = questPieceProved(won, questKeyOf(found.s, 3, questGearSym((at + 1) % 3)), prints[questGearSym((at + 1) % 3)][0]);
  assert.ok(other.ok);
  assert.equal(questNameFree(other.book, found.s), true, 'another card chosen leaves the name');
  const took = questPieceProved(won, questKeyOf(found.s, 3, questGearSym(at)), prints[questGearSym(at)][0]);
  assert.ok(took.ok);
  assert.deepEqual(took.book?.nm, [found.s]);
  assert.equal(questNameFree(took.book, found.s), false);
});
