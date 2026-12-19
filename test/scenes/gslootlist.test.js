// Where the game server judges a dungeon's loot, the list a page shows of a container is the server's own
// (net/gsLootLane.js heldGsBase, scenes/roomLootHost.js rollRoomBase), never a roll of the page's. A page whose own
// roll differs - other game files, a later build - showed a pile it could not take from, and was told another player
// was on a different version. Driven through the real room module over one pile, for a page whose own chain rolls
// a coin more than the server's.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRoomLoot } from '../../src/scenes/roomLootHost.js';
import { createGsLootHost } from '../../src/scenes/gsLootHost.js';
import { serveGsLoot, stopGsLoot, heldGsBase, heldGsWhy, gsLootLane, gsLootSaves, GS_REFUSED_TEXT, GS_LOOT_UIDS_KEPT } from '../../src/net/gsLootLane.js';
import { LOOT_CARRY_WHY } from '../../src/systems/loot/lootCarry.js';
import { readGsLoot, GS_FOE_OWNER, GS_LOOT_BASES_A_FRAME, GS_LOOT_WORDS_MAX } from '../../src/net/gsWire.js';
import { LOOT_LIST_MAX } from '../../src/systems/loot/loot.js';
import { baseSignature, roomState, roomWord, roomContainerName, seededRolls, ROOM_TAKEN_TEXT } from '../../src/systems/roomLoot.js';
import { midScreenText } from '../../src/ui/midScreenText.js';
import { rollRoomBonus } from '../../src/scenes/hostCombat.js';

const ROOM = 'dungeon:4242';
const coins = (n) => ({ name: 'Gold Pieces', templateIndex: 276, group: 'Currency', value: 1, stackCount: n });
const TORC = { name: 'Torc', templateIndex: 138, group: 'Jewellery', value: 120 };
const DAGGER = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
/** The server's list of the pile, and the page's own roll of it: a coin apart. */
const SERVERS = [coins(40), TORC];
const chainOf = (n) => () => [coins(n), { ...TORC }];
const G = 7;

/** A page in a room the game server judges: the room module over one layout pile, and the lane its socket keeps. */
function page({ chain = chainOf(41), served = true } = {}) {
  const sent = [];
  const lane = serveGsLoot(ROOM, (frame) => (sent.push(JSON.parse(JSON.stringify(frame))), true), served);
  const host = {
    _deepCleared: new Set(), _deepFoeCleared: new Set(), _sharedFoe: () => false, _wildDungeon: false, _wildRing: null, eliteLootOpts: () => ({}), fightN: () => 1,
    foes: [], lootKeyOf: (k) => k, lootableBody: () => false, respawnDue: () => false, rollPileItems: chain, roomLootKey: (k) => k, searchHeard: () => {},
    searchables: [], settleLootFlat: () => {}, dfLocation: { mapTableData: { dungeonType: 0 } },
    opts: { selfId: () => 'b0b0-0002', onActions: () => {}, onLootClaimed: () => {}, partyLevels: () => [], roomHost: () => null },
    lootPiles: [{ items: [], pos: [0, 0, 0] }], _lootUnreadable: new Set(), _lootSeen: new Set(), _lootAt: new Map(), _lootOpenKey: null, _lootTooBig: new Set(),
    _authority: false, _foesFrom: GS_FOE_OWNER, _locationKey: ROOM, _layoutFoes: 0, _sharedById: new Map(), _sharedStamp: 'stb',
    _roomClaimN: 0, _roomMintHold: 0, _roomNowMs: 0, _retyping: new Set(), lootKey: 'N', onlineRoom: () => true, _wallNow: () => 1_000_000,
    searchRoom: { ours: () => true, fields: () => ({}), whose: () => null },
  };
  return { host, lane, sent, m: createRoomLoot(host) };
}
/** The server's word about the pile at generation `g`, signed by its own list. */
const serversWord = (g = G, list = SERVERS) => roomWord('loot:0', roomState({ g, lv: 3, n: 1, tm: g }), baseSignature(list), { s: [], si: [] });

test('gs loot list: a page whose own roll differs shows the server\'s list and takes from it by the server\'s signature; without the list it is the old refusal', () => {
  try {
    // the fallback: no list on the lane, so the page's own roll is read against the server's signature
    const old = page();
    assert.equal(old.m.landRoomWord('loot:0', serversWord(), GS_FOE_OWNER), 0);
    assert.equal(old.host._lootUnreadable.has('loot:0'), true, 'a page left to its own roll cannot read the pile (guard: the defect)');
    // the list, then the word
    const p = page();
    assert.equal(heldGsBase(p.lane, 'loot:0', G, baseSignature(SERVERS), SERVERS), true);
    assert.equal(p.m.landRoomWord('loot:0', serversWord(), GS_FOE_OWNER), 1, 'the word lands');
    assert.equal(p.host._lootUnreadable.has('loot:0'), false);
    const pile = p.host.lootPiles[0].items;
    assert.deepEqual(pile.map((it) => [it.name, it.stackCount ?? 1]), [['Gold Pieces', 40], ['Torc', 1]], 'the pile is the server\'s list, not this page\'s 41 coins');
    // a take: the claim names the server's signature
    pile.splice(pile.findIndex((it) => it.name === 'Torc'), 1);
    p.m.roomSettle('loot:0');
    p.m.roomSayNow('loot:0');
    const claim = p.sent.find((f) => f.t === 'claim' && f.w.q?.length);
    assert.ok(claim, 'the take went up the server\'s socket');
    assert.equal(claim.w.h, baseSignature(SERVERS), 'by the server\'s signature');
    assert.equal(claim.w.b, undefined, 'and the list is not said back');
    assert.deepEqual(claim.w.q.map((c) => c.p), [1], 'the Torc\'s place in the server\'s list');
    // the list is kept once: the same generation again changes nothing a take holds
    const held = p.lane.bases.get('loot:0');
    assert.equal(heldGsBase(p.lane, 'loot:0', G, baseSignature(SERVERS), SERVERS), false);
    assert.equal(p.lane.bases.get('loot:0'), held);
    // a new generation's list replaces it, and the pile is that one
    const next = [coins(12), DAGGER];
    assert.equal(heldGsBase(p.lane, 'loot:0', G + 1, baseSignature(next), next), true);
    assert.equal(p.m.landRoomWord('loot:0', serversWord(G + 1, next), GS_FOE_OWNER), 1);
    assert.deepEqual(p.host.lootPiles[0].items.map((it) => [it.name, it.stackCount ?? 1]), [['Gold Pieces', 12], ['Dagger', 1]]);
    // a word of a generation the lane holds no list of is read by this page's own roll, never by another generation's list
    const mine = roomWord('loot:0', roomState({ g: G + 9, lv: 3, n: 1, tm: G + 9 }), baseSignature(chainOf(41)()), { s: [], si: [] });
    assert.equal(p.m.landRoomWord('loot:0', mine, GS_FOE_OWNER), 1);
    assert.deepEqual(p.host.lootPiles[0].items.map((it) => it.stackCount ?? 1).slice(0, 2), [41, 1]);
  } finally {
    stopGsLoot();
  }
});

test('gs loot list: where the server judges, the bonus a page shows is the one the server sent and none until it has; a room no server judges still rolls its own list', () => {
  try {
    // a generation at which this page's own roll of its bonus would hold a piece
    const own = (g) => rollRoomBonus({ rolls: seededRolls(`${roomContainerName(ROOM, 'loot:0', g)}|b0b0-0002`), player: undefined, pile: true, deepPile: true, rejects: [], basics: null, mobileType: null, champion: null, level: 3, lootCap: null, baseItems: SERVERS, fighters: 1 });
    const g = Array.from({ length: 400 }, (_, i) => i + 1).find((n) => own(n).length > 0);
    assert.ok(g, 'a generation whose own bonus roll is not empty (guard)');
    const p = page();
    heldGsBase(p.lane, 'loot:0', g, baseSignature(SERVERS), SERVERS);
    p.m.landRoomWord('loot:0', serversWord(g), GS_FOE_OWNER);
    assert.equal(p.host.lootPiles[0].items.length, 2, 'the list alone: no bonus of this page\'s own roll beside it');
    p.lane.bonus.set('loot:0', { g, pieces: [{ ...DAGGER }], h: baseSignature([DAGGER]) });
    assert.equal(p.m.composeRoomContainer('loot:0'), true);
    assert.deepEqual(p.host.lootPiles[0].items.map((it) => it.name), ['Gold Pieces', 'Torc', 'Dagger'], 'the server\'s bonus, once it came');
    stopGsLoot();
    // no lane: the room's own roll, as ever
    const alone = page({ chain: chainOf(41) });
    stopGsLoot();
    const word = roomWord('loot:0', roomState({ g: G, lv: 3, n: 1, tm: G }), baseSignature(chainOf(41)()), { s: [], si: [] });
    assert.equal(alone.m.landRoomWord('loot:0', word, 'a0a0-0001'), 1);
    assert.deepEqual(alone.host.lootPiles[0].items.map((it) => it.stackCount ?? 1).slice(0, 2), [41, 1]);
  } finally {
    stopGsLoot();
  }
});

test('gs loot refusal: a take the server refused for where the player stands is said as that, never as another player\'s take; the wire leaves a bad reason out', () => {
  const host = createGsLootHost({ applyDungeonActions: () => true }, { send: () => true, log: () => {} });
  try {
    /** A page whose Torc take went up, and the claim's id. */
    const taking = () => {
      const p = page();
      heldGsBase(p.lane, 'loot:0', G, baseSignature(SERVERS), SERVERS);
      p.m.landRoomWord('loot:0', serversWord(), GS_FOE_OWNER);
      const pile = p.host.lootPiles[0].items;
      pile.splice(pile.findIndex((it) => it.name === 'Torc'), 1);
      p.m.roomSettle('loot:0');
      p.m.roomSayNow('loot:0');
      return { p, id: p.sent.find((f) => f.t === 'claim' && f.w.q?.length).w.q[0].id };
    };
    /** What the player reads once the server's verdict of nothing lands, with `why` said ahead of it or not at all. */
    const read = (why) => {
      const { p, id } = taking();
      if (why) heldGsWhy(p.lane, id, why);
      midScreenText.text = '';
      p.m.landRoomWord('loot:0', { ...serversWord(), y: [[id, 0]] }, GS_FOE_OWNER);
      return midScreenText.text;
    };
    assert.equal(read('wall'), GS_REFUSED_TEXT.get('wall'));
    assert.equal(read('far'), GS_REFUSED_TEXT.get('far'));
    assert.equal(read('placed'), GS_REFUSED_TEXT.get('placed'));
    assert.equal(read('dead'), GS_REFUSED_TEXT.get('dead'));
    assert.equal(read(null), ROOM_TAKEN_TEXT, 'no reason said: the room\'s own refusal');
    // a list that changed under the take, a piece of the player's own that is spent, a record not yet read: each
    // has its own line, where it read as another player's take
    for (const why of ['stale', 'skew', 'bonus', 'unread', 'unborn', LOOT_CARRY_WHY]) assert.equal(read(why), GS_REFUSED_TEXT.get(why), why);
    assert.equal(new Set(['stale', 'skew', 'bonus', 'unread', 'unborn', LOOT_CARRY_WHY].map((why) => GS_REFUSED_TEXT.get(why))).has(undefined), false);
    assert.equal(GS_REFUSED_TEXT.get('unread'), GS_REFUSED_TEXT.get('placed'), 'both ask the player to wait and take it again');
    assert.equal(read('put'), ROOM_TAKEN_TEXT, 'a reason with no line of its own');
    assert.equal(read('constructor'), ROOM_TAKEN_TEXT, 'a word that is no reason of the server\'s');
    assert.equal(new Set(GS_REFUSED_TEXT.values()).has(ROOM_TAKEN_TEXT), false, 'no reason reads as a take (guard)');
    // the wire: the reasons by claim, a bad one left out, too many refused; the page's host keeps each on the lane
    const id = 'b0b0-0002:stb:1';
    assert.deepEqual(readGsLoot({ t: 'loot', l: [] }).n, [], 'none is none');
    const bad = [[id], [id, 'WALL'], [id, 'x'], [id, 'far', 1], ['', 'far'], [id, 7], null, 'x'];
    for (const pair of bad) assert.deepEqual(readGsLoot({ t: 'loot', l: [], n: [pair, [id, 'far']] }).n, [[id, 'far']], JSON.stringify(pair));
    assert.equal(readGsLoot({ t: 'loot', l: [], n: 'x' }), null);
    assert.equal(readGsLoot({ t: 'loot', l: [], n: Array.from({ length: GS_LOOT_WORDS_MAX + 1 }, () => [id, 'far']) }), null, 'past a frame\'s share');
    host.welcome(ROOM, true);
    assert.equal(host.apply({ t: 'loot', l: [], n: [[id, 'wall']] }), true);
    assert.equal(gsLootLane(ROOM).refusedText(id), GS_REFUSED_TEXT.get('wall'));
    for (let i = 0; i < GS_LOOT_UIDS_KEPT; i++) heldGsWhy(gsLootLane(ROOM), `b0b0-0002:stb:${100 + i}`, 'far');
    assert.equal(gsLootLane(ROOM).whys.size, GS_LOOT_UIDS_KEPT, 'bounded');
    assert.equal(gsLootLane(ROOM).refusedText(id), null, 'the oldest goes first');
  } finally {
    host.stop();
    stopGsLoot();
  }
});

test('gs loot refusal: a take refused for its weight saves the page at once, so the server weighs the pack as it is', () => {
  let saves = 0;
  const soon = { changed: () => (saves += 1) };
  assert.equal(gsLootSaves(soon), soon, 'the host keeps its save-soon');
  try {
    const lane = serveGsLoot(ROOM, () => true);
    heldGsWhy(lane, 'b0b0-0002:stb:1', 'wall');
    assert.equal(saves, 0, 'a refusal for where the player stands saves nothing');
    heldGsWhy(lane, 'b0b0-0002:stb:2', LOOT_CARRY_WHY);
    assert.equal(saves, 1);
    assert.equal(lane.refusedText('b0b0-0002:stb:2'), GS_REFUSED_TEXT.get(LOOT_CARRY_WHY));
    gsLootSaves(null);
    heldGsWhy(lane, 'b0b0-0002:stb:3', LOOT_CARRY_WHY);
    assert.equal(saves, 1, 'with no save-soon handed, nothing is asked');
  } finally {
    gsLootSaves(null);
    stopGsLoot();
  }
});

test('search finds: a search the server answered is the searcher\'s own - nothing of it is minted or said to the room; any other is the room\'s as before', () => {
  try {
    const p = page();
    const said = [];
    p.host.opts.onActions = (...a) => said.push(a);
    let own = true;
    p.host.searchRoom.own = () => own;
    assert.equal(p.m.searchFound(0, [{ ...DAGGER }], 600), true, 'handled: the caller says no list either');
    assert.deepEqual([said.length, p.sent.length], [0, 0], 'the room hears nothing');
    assert.equal(p.m.searchFound(0, [], 600), true, 'nor of a search that came to nothing: no partymate\'s crate is locked by it');
    // the page's own search: as before, a search of no object here is not the room's
    own = false;
    assert.equal(p.m.searchFound(5, [{ ...DAGGER }], 600), false);
    assert.deepEqual([said.length, p.sent.length], [0, 0]);
  } finally {
    stopGsLoot();
  }
});

test('gs loot wire: a loot frame carries the containers\' lists, a bad one is left out and the rest stand, and the page\'s host keeps each before the words land', () => {
  const sig = baseSignature(SERVERS);
  const frame = { t: 'loot', l: [serversWord()], s: [['loot:0', G, SERVERS, sig], ['corpse:1', G, [DAGGER], 'x1']] };
  const read = readGsLoot(frame);
  assert.deepEqual(read.s.map((r) => [r.k, r.g, r.pieces.length, r.h]), [['loot:0', G, 2, sig], ['corpse:1', G, 1, 'x1']]);
  assert.deepEqual(readGsLoot({ t: 'loot', l: [] }).s, [], 'none is none');
  const bad = [['srch:0', G, SERVERS, sig], ['loot:0', -1, SERVERS, sig], ['loot:0', G, SERVERS], ['loot:0', G, SERVERS, 'NOT-A-SIG'], ['loot:0', G, 'x', sig],
    ['loot:0', G, [{ templateIndex: 99_999 }], sig], ['loot:0', G, Array.from({ length: LOOT_LIST_MAX + 1 }, () => DAGGER), sig], null, 'x'];
  for (const row of bad) assert.deepEqual(readGsLoot({ t: 'loot', l: [], s: [row, ['corpse:1', G, [DAGGER], 'x1']] }).s.map((r) => r.k), ['corpse:1'], JSON.stringify(row).slice(0, 60));
  assert.equal(readGsLoot({ t: 'loot', l: [], s: 'x' }), null);
  assert.equal(readGsLoot({ t: 'loot', l: [], s: Array.from({ length: GS_LOOT_BASES_A_FRAME + 1 }, () => ['corpse:1', G, [DAGGER], 'x1']) }), null, 'past a frame\'s share');
  // the host: the list is on the lane when the frame's words land
  const landed = [];
  const modes = { applyDungeonActions: (from, data) => (landed.push([from, data.l.map((w) => w.k), gsLootLane(ROOM)?.bases.has('loot:0')]), true) };
  const host = createGsLootHost(modes, { send: () => true, log: () => {} });
  try {
    host.welcome(ROOM, true);
    assert.equal(host.apply(frame), true);
    assert.deepEqual(landed, [[GS_FOE_OWNER, ['loot:0'], true]]);
    const lane = gsLootLane(ROOM);
    assert.deepEqual([lane.bases.get('loot:0').h, lane.bases.get('loot:0').full, [...lane.fresh].sort()], [sig, [40, null], ['corpse:1', 'loot:0']], 'kept with its counts as rolled, and composed again');
    host.welcome(ROOM, true);
    assert.equal(gsLootLane(ROOM).bases.size, 0, 'a new welcome is a new lane: the server tells every list again');
  } finally {
    host.stop();
  }
});
