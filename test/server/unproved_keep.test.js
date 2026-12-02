// What nothing proves, kept where the setting says so (UNPROVED `keep`: src/net/realm/handOverLaw.js unprovedKeptOf,
// server/src/characterHome.js `_pack` and `_packed`), played through a real home with `claims` on. A found stack and a
// found plain piece no list, grant or quest of the server gave are taken in, marked as the page's word, and the log
// names each with the reason its rule would refuse it. Gear is held to the rules all the same: a weapon that is no
// ammunition, armour, anything enchanted or rolled (pieceBook.js gearPiece). Gold is held as ever, a piece past the
// game's bounds is refused as ever, and what was kept is not handed on. With the setting unset every one is refused.
// And the log holds one whole line for every piece a page tells of, whatever the answer (server/src/homeItemLog.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { PELLET_TEMPLATE } from '../../src/characters/thunderlockIds.js';
// the gun's module names its pellets ammunition as it loads, and the relay loads it
import '../../src/systems/thunderlock.js';
import { setItemFields, mintCondition } from '../../src/systems/item/itemTemplates.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { stacks, stackKeyOf, keptWhy, gearPiece } from '../../src/net/realm/pieceBook.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { magicWithoutFiles } from '../magicStandIn.mjs';
import { handOverGate, unprovedKeptOf } from '../../src/net/realm/handOverLaw.js';
import { itemLog, pieceTold, offerNamed, ITEM_LINES_MAX, PIECE_TOLD_MAX } from '../../server/src/homeItemLog.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (/** @type {string | null} */ uid = null, more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...(uid ? { uid } : {}), ...more });
/** A lantern as the game mints it: a plain piece, no gear. */
const lantern = (/** @type {string | null} */ uid = null, more = {}) => ({ ...mintCondition(setItemFields({ group: 'UselessItems2', templateIndex: 248 })), stackCount: 1, ...(uid ? { uid } : {}), ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const letter = { group: 'UselessItems2', templateIndex: 279, material: 0, stackCount: 1, name: 'Parchment', message: 1040, maxCondition: 1, currentCondition: 1 };
const gold = (/** @type {any} */ save) => countGold(save).c + countGold(save).p;
const book = (/** @type {any} */ A) => /** @type {any} */ (heldOf(A.home.held.heldClock))?.pb ?? {};
const lanterns = (/** @type {any} */ save) => save.items.filter((/** @type {any} */ it) => it.templateIndex === 248);

/** A home with `claims` on that keeps what nothing proves, and every line it logs. @param {any} t @param {any} save */
async function keeper(t, save) {
  const A = await standHome('on', save);
  A.env.UNPROVED = 'keep';
  /** @type {string[]} */
  const lines = [];
  t.mock.method(console, 'log', (/** @type {unknown[]} */ ...a) => lines.push(a.join(' ')));
  return { ...A, lines };
}

test('unproved kept: the setting reads `keep` alone, and gear is a weapon, armour or anything enchanted or rolled (mutants: arrows read as gear; a rolled piece read as plain; a gem holding a soul read as plain)', () => {
  assert.deepEqual([{ UNPROVED: 'keep' }, { UNPROVED: 'refuse' }, { UNPROVED: 'on' }, {}, null].map(unprovedKeptOf), [true, false, false, false, false]);
  const plain = [arrows(14), { group: 'Weapons', templateIndex: PELLET_TEMPLATE, stackCount: 8 }, lantern(), letter, { group: 'Jewellery', templateIndex: 133 }, { group: 'MiscItems', templateIndex: 278 }, { group: 'MiscItems', templateIndex: 274, trappedSoulType: -1 }, null];
  const gear = [sword(), sword(null, { stackCount: 5 }), { group: 'Armor', templateIndex: 102, material: 515 }, lantern(null, { enchantments: [{ type: 1, param: 0 }] }), lantern(null, { customEnchantments: [{}] }),
    { group: 'Jewellery', templateIndex: 133, rarity: 'rare' }, { group: 'Jewellery', templateIndex: 133, affixes: [{}] }, { group: 'Jewellery', templateIndex: 133, sockets: [null] }, { group: 'Jewellery', templateIndex: 133, sigil: 2 }, { group: 'MiscItems', templateIndex: 274, trappedSoulType: 30 }];
  assert.deepEqual(plain.map(gearPiece), plain.map(() => false));
  assert.deepEqual(gear.map(gearPiece), gear.map(() => true));
});

test('unproved kept: arrows and a lantern no source gave are kept, marked and named in the log with the reason; a sword is refused all the same; unset, all three are refused (mutants: the arrival held, the reason unsaid, gear kept too)', async (t) => {
  const frame = { t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: lantern() }, { i: U(2), k: 'find', it: arrows(1), n: 14 }, { i: U(3), k: 'find', it: sword() }] };
  const strict = await standHome('on', { items: [] });
  await strict.send(frame);
  assert.deepEqual(strict.ws.last('packed').rs, [{ i: U(1), no: 'source' }, { i: U(2), most: 0, no: 'source' }, { i: U(3), no: 'source' }], 'unset: refused (guard)');

  const A = await keeper(t, { items: [] });
  await A.send(frame);
  const rs = A.ws.last('packed').rs;
  assert.match(rs[0].uid, /^[0-9a-f]{16}$/, 'the lantern is his under an id the home minted');
  assert.deepEqual([rs[0].no, rs[1], rs[2]], [undefined, { i: U(2), most: 14 }, { i: U(3), no: 'source' }], 'all fourteen arrows; the sword refused');
  assert.deepEqual(A.home.held.flags, { 'log-item-find': 2, 'item-source': 1 }, 'two counted as watched, the sword as refused');
  assert.deepEqual([book(A).un, book(A).uc], [[rs[0].uid], { [stackKeyOf(arrows(1))]: 14 }], 'each kept piece marked as the word of the page');
  const said = A.lines.find((l) => l.includes(' keep kept unproved: '));
  assert.ok(said, `the reader's line: ${A.lines.join(' | ')}`);
  assert.match(said, /Lantern #248 \(find off no list\): no grant, list, stock or quest of the server gave it; Weapons #\d+ x14 \(find off no list\): no grant/);
  assert.equal(said.includes('#' + WEAPONS.Longsword + ' ('), false, 'the sword is no piece kept');
  // every arrival has a whole line of its own: the answer, the rule and its reason, the room, the page's record
  const whole = A.lines.filter((l) => l.startsWith(`items: ${A.home.held.id} keep in `));
  assert.equal(whole.length, 3, A.lines.join(' | '));
  assert.match(whole[0], /^items: \S+ keep in kept on the word of the page: Lantern #248 \(find off no list\); rule find: no grant, list, stock or quest of the server gave it; in no room; page \{"group":"UselessItems2","templateIndex":248,/);
  assert.match(whole[2], /keep in refused: Weapons #\d+ \(find off no list\); rule source: no grant, list, stock or quest of the server gave it; in no room; page \{"group":"Weapons"/);
  // the next save holds them, and no rule sets them back
  const save = await A.checkpoint({ ...A.kept(), items: [lantern(rs[0].uid), arrows(14)] });
  assert.deepEqual([lanterns(save).map((/** @type {any} */ it) => it.uid), save.items.find(stacks)?.stackCount], [[rs[0].uid], 14]);
  assert.deepEqual(A.home.held.flags, { 'log-item-find': 2, 'item-source': 1 }, 'nothing more said');
});

test('unproved kept: at a save a forged, copied and edited lantern and a risen stack stand, marked and named with the reason of each rule; a forged or edited sword and a piece past the bounds are held to the rules (mutants: the save settled strictly; the bounds unheld at the save; gear kept at the save)', async (t) => {
  const A = await keeper(t, { items: [lantern(), sword(), arrows(20)] });
  const held = A.kept();
  const mine = lanterns(held)[0];
  const blade = held.items.find((/** @type {any} */ it) => it.templateIndex === WEAPONS.Longsword && it.uid);
  const page = [{ ...mine, value: 55 }, { ...mine }, lantern(U(66)), arrows(20), arrows(980), { ...blade, material: 9 }, sword(U(67)), lantern(U(68), { currentCondition: 500 })];
  const save = await A.checkpoint({ ...held, items: page });
  assert.deepEqual(lanterns(save).map((/** @type {any} */ it) => it.value), [55, 40, 40], 'the edited lantern, its copy and the forged one stand as the page told them');
  assert.deepEqual(save.items.filter(stacks).map((/** @type {any} */ it) => it.stackCount), [20, 980], 'and the risen arrows');
  assert.deepEqual(save.items.filter((/** @type {any} */ it) => it.templateIndex === WEAPONS.Longsword).map((/** @type {any} */ it) => [it.uid, it.material]), [[blade.uid, 6]], 'the edited sword put back, the forged one gone');
  assert.equal(save.items.some((/** @type {any} */ it) => it.uid === U(68)), false, 'the lantern past the bounds gone');
  assert.deepEqual(A.home.held.flags, { 'item-power': 1, 'log-item-power': 1, 'log-item-copy': 1, 'item-piece': 1, 'log-item-piece': 1, 'log-item-stack': 1 }, 'the held ones counted as refused, the kept as watched');
  const told = A.ws.frames.filter((/** @type {any} */ f) => f.t === 'own' && (f.x || f.b)).at(-1);
  assert.deepEqual([told.x, told.b.map((/** @type {any} */ it) => [it.uid, it.material])], [[U(67), U(68)], [[blade.uid, 6]]], 'the page is told to give up the held ones alone');
  const these = A.lines.find((l) => l.includes(' keep save these: '));
  assert.ok(these, A.lines.join(' | '));
  for (const k of ['power', 'copy', 'piece', 'stack']) assert.ok(these.includes(`${k}: ${keptWhy(k)}`), `${k} is explained`);
  assert.match(these, /power Lantern #248, copy Lantern #248, piece Lantern #248, stack Weapons #\d+ x980, power Weapons #\d+ \(held to the rules\), piece Weapons #\d+ \(held to the rules\), piece Lantern #248 \(held to the rules\)/);
  assert.equal(book(A).un.length, 3, 'the edited lantern, the copy under its new id and the forged one are marked');
  // each piece a rule spoke of has a whole line: kept or held, the page's record and the home's
  const whole = A.lines.filter((l) => l.includes(' keep save '));
  assert.match(whole.find((l) => l.includes('save kept on the word of the page: Lantern #248; rule power')) ?? '', /page \{.*"value":55.*\}; server \{.*"value":40/);
  assert.match(whole.find((l) => l.includes('save refused, dropped or put back: Weapons #')) ?? '', /rule power: .*page \{.*"material":9.*\}; server \{.*"material":6/);
  // an arrival past the game's bounds: the law's refusal is no source's
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: lantern(null, { currentCondition: 500 }) }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(1), no: 'law' }]);
});

test('unproved kept: a change and a wear risen on a plain piece are kept; on a sword they are refused, and so is a plain piece told as a sword or a sword told as a plain piece (mutants: a change into gear kept; a change out of gear kept; the wear of gear kept)', async (t) => {
  const A = await keeper(t, { items: [lantern(null, { currentCondition: 20 }), sword(null, { currentCondition: 50 })] });
  const lamp = lanterns(A.kept())[0];
  const blade = A.kept().items.find((/** @type {any} */ it) => it.templateIndex === WEAPONS.Longsword && it.uid);
  await A.send({ t: 'pack', q: 1, n: 0, us: [{ i: U(1), it: { ...lamp, value: 55 } }, { i: U(2), it: { ...blade, material: 9 } }, { i: U(3), it: sword(lamp.uid) }, { i: U(4), it: lantern(blade.uid) }], ws: [[lamp.uid, 70], [blade.uid, 100]] });
  const r = A.ws.last('packed');
  assert.deepEqual(r.us.map((/** @type {any} */ u) => u.ok), [true, false, false, false], 'the lantern repriced stands; the sword edited, the lantern told as a sword and the sword told as a lantern do not');
  assert.deepEqual(r.ws, [[blade.uid, 50]], 'the lantern filled stands; the sword is set back to the wear the home holds');
  const whole = A.lines.filter((l) => l.startsWith('items: '));
  assert.ok(whole.some((l) => l.includes(' keep change kept on the word of the page: Lantern #248 changed value 40 to 55; rule power: ')), whole.join(' | '));
  assert.ok(whole.some((l) => l.includes(' keep change refused, put back: Weapons #') && l.includes('material 6 to 9')));
  assert.ok(whole.some((l) => l.includes(' keep wear kept on the word of the page: Lantern #248; rule wear: ')));
  assert.ok(whole.some((l) => l.includes(' keep wear refused, set back: Weapons #')));
});

test('unproved kept: gold is held as ever, and what was kept is not handed on (mutants: the purse watched too)', async (t) => {
  const A = await keeper(t, { items: [], goldPieces: 100 });
  // a purse written higher and a claim from no source: cut and unpaid, as where the setting is unset
  assert.equal(gold(await A.checkpoint({ ...A.kept(), goldPieces: 5_100 })), 100);
  assert.equal(A.home.held.flags?.purse, 1);
  await A.send({ t: 'gain', q: 1, cs: [{ i: U(9), k: 'misc', c: 30 }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(9), c: 0, why: 'cap' }]);
  // a lantern kept on the page's word may not leave for another player
  await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: lantern() }] });
  const uid = A.ws.last('packed').rs[0].uid;
  const with1 = await A.checkpoint({ ...A.kept(), items: [lantern(uid)] });
  const gate = handOverGate(with1);
  assert.equal(gate?.({ ...with1, items: [] }), 'piece-unproved', 'the hand-over gate refuses it');
  // sold at a counter, its gold is paid and marked, so that gold is not handed on either
  const worth = itemWorth(lantern(uid));
  assert.ok(worth > 0);
  await A.send({ t: 'pack', q: 3, of: [{ uid, sold: 1 }] });
  await A.send({ t: 'gain', q: 4, cs: [{ i: U(2), k: 'sale', c: worth }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(2), c: worth }]);
  assert.equal(/** @type {any} */ (heldOf(A.home.held.heldClock))?.cb?.ov, worth, 'every coin of the sale is marked');
  assert.ok(A.lines.some((l) => l.includes(' keep out sold: Lantern #248; in no room; server {')), 'and the sale has its line');
});

test('unproved kept: the letter of a quest the home never took is kept and named as from a quest; unset, it is refused', async (t) => {
  const it = { ...letter, questKey: questKeyOf('_STARTIB', 0, '_letter_') };
  const frame = { t: 'pack', q: 1, as: [{ i: U(1), k: 'quest', it }] };
  const strict = await standHome('on', { items: [] });
  await strict.send(frame);
  assert.equal(strict.ws.last('packed').rs[0].no, 'source', 'unset: refused (guard)');
  const A = await keeper(t, { items: [] });
  await A.send(frame);
  const r = A.ws.last('packed').rs[0];
  assert.deepEqual([r.no, /^[0-9a-f]{16}$/.test(r.uid ?? '')], [undefined, true], JSON.stringify(r));
  assert.match(A.lines.find((l) => l.includes(' keep kept unproved: ')) ?? '', /Parchment #279 \(quest off no list\): no grant, list, stock or quest of the server gave it/);
  const save = await A.checkpoint({ ...A.kept(), items: [{ ...it, uid: r.uid }] });
  assert.equal(save.items.some((/** @type {any} */ p) => p.uid === r.uid && p.message === 1040), true, 'the letter stands in the save, readable');
});

test('unproved kept: under the key of a quest taken, a plain piece the judge never minted is kept, and the magic piece forged is refused all the same (mutants: the wait of a quest left standing)', async (t) => {
  const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
  magicWithoutFiles();
  const judged = (/** @type {any} */ env) => Object.assign(env, { GS_JUDGE_KEY: 'k'.repeat(40), JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) } });
  const key = questKeyOf('M0B00Y16', 0, '_magic_');
  const played = async (/** @type {any} */ A) => {
    judged(A.env);
    await A.send({ t: 'quest', q: 1, k: 'take', s: 'M0B00Y16', n: 0, f: 0, rp: 1000 });
    const { items } = A.ws.last('quested');
    await A.send({ t: 'pack', q: 2, as: [{ i: U(8), k: 'quest', it: { ...letter, questKey: key } }, { i: U(9), k: 'quest', it: { ...items._magic_, uid: undefined, value: 999_999, questKey: key } }] });
    return A.ws.last('packed').rs;
  };
  assert.deepEqual((await played(await standHome('on', { items: [] }))).map((/** @type {any} */ r) => r.no), ['source', 'source'], 'unset: refused (guard)');
  const A = await keeper(t, { items: [] });
  const [plain, magic] = await played(A);
  assert.deepEqual([plain.no, /^[0-9a-f]{16}$/.test(plain.uid ?? ''), magic.no], [undefined, true, 'source'], JSON.stringify([plain, magic]));
  assert.ok(A.lines.some((l) => l.includes(' keep kept unproved: Parchment #279 (quest off no list)')), A.lines.join(' | '));
  assert.ok(A.lines.some((l) => l.includes(' keep in refused: ') && l.includes('rule source: it carries the key of a quest and is not the piece the server made for that quest')));
});

test('the item log: a grant of the game server and the arrival it proves each have a line, in every mode; a recorder bounds a piece and a frame (mutants: a proved arrival unsaid; the lines unbounded)', async (t) => {
  const A = await standHome('on', { items: [] });
  /** @type {string[]} */
  const lines = [];
  t.mock.method(console, 'log', (/** @type {unknown[]} */ ...a) => lines.push(a.join(' ')));
  assert.equal(A.home._granted(A.home.held, arrows(30)), true);
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'gs', it: arrows(1), n: 30 }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(1), most: 30 }]);
  assert.ok(lines.some((l) => /^items: \S+ grant of the game server: Weapons #\d+ x30; server \{"group":"Weapons"/.test(l)), lines.join(' | '));
  assert.ok(lines.some((l) => /^items: \S+ on in proved: Weapons #\d+ x30 \(gs off no list\); by the count or grant the home held; in no room; page \{/.test(l)), lines.join(' | '));
  // the recorder alone
  /** @type {string[]} */
  const out = [];
  const log = itemLog('rabc', 'on', 'interior:m1.2', (l) => out.push(l));
  for (let i = 0; i < ITEM_LINES_MAX + 3; i++) log.note('in', 'proved', `Thing #${i}`, { page: { name: 'x'.repeat(2_000) } });
  log.flush();
  assert.equal(out.length, ITEM_LINES_MAX + 1);
  assert.equal(out.at(-1), 'items: rabc on and 3 more this time');
  assert.ok(out[0].length < PIECE_TOLD_MAX + 120 && out[0].startsWith('items: rabc on in proved: Thing #0; in interior:m1.2; page {"name":"xxx'));
  assert.equal(pieceTold(undefined), 'null');
  assert.deepEqual([offerNamed({ uid: U(1) }, new Map([[U(1), lantern(U(1))]])), offerNamed({ uid: U(2) }, new Map()), offerNamed({ key: 'Weapons|131|0', n: 4 }, new Map())], ['Lantern #248', `piece ${U(2)} the home does not hold`, 'Weapons|131|0 x4']);
});
