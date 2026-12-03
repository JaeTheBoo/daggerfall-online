// The page's keeper of the bodies of the foes a game server holds (src/scenes/gsBodyHost.js), on its own: a lane
// that holds what the server said, a socket that records what the page sent, and a player's hands. The two ends
// together are test/server/gameserver_cellpage.test.js.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsBodies, BODY_LIVES_AFTER_MS } from '../../src/scenes/gsBodyHost.js';
import { goldStack } from '../../src/systems/inventory.js';
import { baseSignature, isPersonalLoot, ROOM_TAKEN_TEXT } from '../../src/systems/roomLoot.js';
import { CLAIM_RESEND_MS } from '../../src/systems/loot/claimLedger.js';
import { GS_REFUSED_TEXT } from '../../src/net/gsLootLane.js';

const DAGGER = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
const SWORD = { group: 'Weapons', templateIndex: 116, name: 'Shortsword', material: 0, value: 30 };
const AXE = { group: 'Weapons', templateIndex: 120, name: 'Battle Axe', material: 0, value: 50 };
const G = 7;
const names = (list) => list.map((it) => (Number.isInteger(it.stackCount) ? `${it.name} x${it.stackCount}` : it.name));

/** A page with one held foe, number 3, whose own list is a shortsword. */
function rig() {
  const clock = { now: 1000 };
  const sent = [];
  const said = [];
  const lane = { key: 'world:1,1', bases: new Map(), bonus: new Map(), uids: new Map(), whys: new Map(), refusedText: (id) => GS_REFUSED_TEXT.get(lane.whys.get(id) ?? '') ?? null };
  const entity = { items: [], goldPieces: 0 };
  const foe = { _gs: 3, dead: true, corpse: true, entity: { items: [{ ...SWORD }] }, corpseDisabled: false };
  const io = { up: true };
  const bodies = createGsBodies({ send: (f) => (io.up ? (sent.push(f), true) : false), lane: () => lane, entity, selfId: () => 'mac-0001', say: (l) => said.push(l), now: () => clock.now });
  /** The room's word of the body as a `loot` frame's read gives it: nothing taken, or what `extra` says. */
  const word = (extra = {}) => ({ k: 'enc:3', g: G, lv: 2, tm: 55, s: [], si: [], ...extra });
  /** The server's list of the body, then its word. */
  const serve = (items, extra = {}) => {
    lane.bases.set('enc:3', { g: G, h: baseSignature(items), items: items.map((it) => ({ ...it })), full: items.map((it) => it.stackCount ?? null) });
    bodies.loot({ l: [word(extra)] });
  };
  /** A window's move: `n` of `piece` out of the body's list and into the hands. */
  const move = (piece, n = piece.stackCount ?? 1) => {
    const list = foe.entity.items;
    const whole = !Number.isInteger(piece.stackCount) || n >= piece.stackCount;
    if (whole) list.splice(list.indexOf(piece), 1);
    else piece.stackCount -= n;
    if (piece.group === 'Currency') entity.goldPieces += n;
    else entity.items.push(whole ? piece : { ...piece, stackCount: n });
  };
  /** The quick door's take: the move, read at once. */
  const take = (piece, n) => {
    move(piece, n);
    bodies.of(foe).after();
    return sent.at(-1)?.w;
  };
  /** The server's verdict on a claim, in the room's word as it stands after it. */
  const verdict = (id, g, extra = {}) => bodies.loot({ l: [word({ ...extra, y: [[id, g]] })] });
  return { clock, sent, said, lane, entity, foe, io, bodies, word, serve, move, take, verdict };
}

test('a body waits shut and empty for the server’s list however long it takes, and never shows what the page rolled for it', () => {
  const p = rig();
  assert.equal(p.bodies.fell(p.foe), true);
  assert.deepEqual([p.foe.entity.items.length, p.foe.corpseDisabled, p.foe._gsBody, p.bodies.holds(p.foe), p.bodies.of(p.foe).count()], [0, true, 'enc:3', true, 0]);
  p.clock.now += 3_600_000;
  p.bodies.pump();
  assert.deepEqual([p.foe.entity.items.length, p.foe.corpseDisabled, p.bodies.holds(p.foe)], [0, true, true], 'an hour on it waits still, shut and empty');
  p.serve([DAGGER]);
  assert.deepEqual([names(p.foe.entity.items), p.foe.corpseDisabled], [['Dagger'], false], 'and a list that comes late is shown');
  // a body let go holds nothing, and is asked for no more
  p.bodies.forget(p.foe);
  assert.deepEqual([p.foe.entity.items.length, p.foe._gsBody, p.bodies.of(p.foe), p.bodies.fell(p.foe)], [0, false, null, false]);
  assert.equal(p.foe.entity.items.some((it) => it.name === 'Shortsword'), false);
});

test('a list that came before the foe fell here shows at once: the room’s places not yet taken, at the counts left, and never the page’s own', () => {
  const p = rig();
  p.serve([DAGGER, goldStack(25), SWORD], { x: [2], c: [[1, 9]] });
  p.bodies.fell(p.foe);
  assert.deepEqual(names(p.foe.entity.items), ['Dagger', 'Gold Pieces x9']);
  assert.deepEqual([p.foe.corpseDisabled, p.bodies.of(p.foe).count()], [false, 2]);
  // a take names the server's own place, its terms and its list's signature
  const w = p.take(p.foe.entity.items[0]);
  assert.deepEqual([w.k, w.g, w.lv, w.tm, w.h, w.q[0].p, w.q[0].n, w.q[0].tm], ['enc:3', G, 2, 55, p.lane.bases.get('enc:3').h, 0, 1, 55]);
  assert.match(w.q[0].id, /^mac-0001:/);
  assert.deepEqual([p.entity.items.length, p.bodies.pending, names(p.foe.entity.items)], [0, 1, ['Gold Pieces x9']], 'out of the hands until the verdict');
  p.lane.uids.set(w.q[0].id, '00aa11bb22cc33dd');
  p.verdict(w.q[0].id, 1, { x: [0, 2], c: [[1, 9]] });
  assert.deepEqual([p.entity.items.map((it) => it.uid), p.bodies.pending, p.lane.uids.size], [['00aa11bb22cc33dd'], 0, 0]);
  assert.deepEqual(names(p.foe.entity.items), ['Gold Pieces x9']);
  p.verdict(w.q[0].id, 1, { x: [0, 2], c: [[1, 9]] });
  assert.equal(p.entity.items.length, 1, 'a verdict said twice gives once');
});

test('a stack granted short: what the server gave is in the purse, and the body shows the count the room’s word leaves', () => {
  const p = rig();
  p.serve([goldStack(25)]);
  p.bodies.fell(p.foe);
  const w = p.take(p.foe.entity.items[0], 10);
  assert.deepEqual([p.entity.goldPieces, names(p.foe.entity.items), w.q[0].n], [0, ['Gold Pieces x15'], 10]);
  p.verdict(w.q[0].id, 4, { c: [[0, 21]] });
  assert.deepEqual([p.entity.goldPieces, names(p.foe.entity.items)], [4, ['Gold Pieces x21']]);
  assert.deepEqual(p.said, [], 'a part granted is no refusal');
});

test('a take refused for where the player stands is said as that and shows on the body again; one another took first is said as taken and does not', () => {
  const p = rig();
  p.serve([DAGGER, SWORD]);
  p.bodies.fell(p.foe);
  const [dagger, sword] = p.foe.entity.items;
  const far = p.take(dagger).q[0].id;
  p.take(sword);
  const lost = p.sent.at(-1).w.q[0].id;
  assert.deepEqual(names(p.foe.entity.items), []);
  p.foe.corpseDisabled = true;   // a press that found the body empty shut it
  p.lane.whys.set(far, 'far');
  p.verdict(far, 0);
  assert.deepEqual([names(p.foe.entity.items), p.foe.corpseDisabled], [['Dagger'], false], 'and a piece laid back opens it');
  assert.equal(p.foe.entity.items[0], dagger, 'the very piece, so a second take holds it');
  p.verdict(lost, 0, { x: [1] });
  assert.deepEqual(p.said, [GS_REFUSED_TEXT.get('far'), ROOM_TAKEN_TEXT]);
  assert.deepEqual([p.entity.items.length, names(p.foe.entity.items), p.bodies.pending], [0, ['Dagger'], 0]);
});

test('a take the server has no body for is settled at once: nothing comes to the pack, no take on the body is said again, and the body holds nothing from there', () => {
  const p = rig();
  p.serve([DAGGER, SWORD]);
  p.bodies.fell(p.foe);
  const [dagger, sword] = p.foe.entity.items;
  const first = p.take(dagger).q[0].id;
  p.take(sword);
  assert.equal(p.bodies.pending, 2);
  // another reason settles nothing here, and neither does a claim that is not this page’s
  p.bodies.loot({ l: [], n: [[first, 'far'], ['mac-0001:zz:9', 'unborn']] });
  assert.deepEqual([p.bodies.pending, p.bodies.holds(p.foe)], [2, true]);
  p.bodies.loot({ l: [], n: [[first, 'unborn']] });
  assert.deepEqual([p.bodies.pending, p.entity.items.length, names(p.foe.entity.items)], [0, 0, []], 'both takes settled, and nothing given');
  assert.deepEqual([p.foe._gsBody, p.bodies.holds(p.foe), p.bodies.of(p.foe)], [false, false, null], 'the body is let go');
  assert.deepEqual(p.said, [ROOM_TAKEN_TEXT, ROOM_TAKEN_TEXT]);
  const sent = p.sent.length;
  p.clock.now += CLAIM_RESEND_MS * 20;
  p.bodies.pump();
  p.bodies.loot({ l: [], n: [[first, 'unborn']] });
  assert.deepEqual([p.sent.length, p.said.length], [sent, 2], 'nothing is said again, to the server or the player');
});

test('the body follows the room’s word: a piece another player took is gone from it, and a stack is at the count left', () => {
  const p = rig();
  p.serve([DAGGER, goldStack(25), SWORD]);
  p.bodies.fell(p.foe);
  p.bodies.loot({ l: [p.word({ x: [0], c: [[1, 5]] })] });
  assert.deepEqual(names(p.foe.entity.items), ['Gold Pieces x5', 'Shortsword']);
  // what reached the foe alive is the word's own, by its id
  p.bodies.loot({ l: [p.word({ x: [0, 1, 2], s: [{ ...AXE }], si: ['s:0'] })] });
  assert.deepEqual(names(p.foe.entity.items), ['Battle Axe x1']);
  const w = p.take(p.foe.entity.items[0]);
  assert.deepEqual([w.q[0].sp, w.q[0].n], ['s:0', 1]);
  assert.equal(p.sent.length, 1, 'and nothing was said of another’s take');
});

test('this player’s own bonus lies beside the room’s list, is claimed as a bonus place, and is spent as it is granted', () => {
  const p = rig();
  p.serve([DAGGER]);
  p.bodies.fell(p.foe);
  assert.deepEqual(names(p.foe.entity.items), ['Dagger']);
  // a bonus that comes late shows when it comes, once
  p.lane.bonus.set('enc:3', { g: G, pieces: [{ ...SWORD }, { ...AXE }], h: 'b0b0b0b0' });
  p.bodies.loot({ l: [] });
  p.bodies.loot({ l: [] });
  assert.deepEqual(names(p.foe.entity.items), ['Dagger', 'Shortsword', 'Battle Axe']);
  assert.deepEqual(p.foe.entity.items.map(isPersonalLoot), [false, true, true]);
  const w = p.take(p.foe.entity.items[1]);
  assert.deepEqual([w.q, w.bq[0].bp, w.bq[0].bh, w.bq[0].n], [undefined, 0, 'b0b0b0b0', 1]);
  p.verdict(w.bq[0].id, 1);
  assert.deepEqual([names(p.entity.items), names(p.foe.entity.items)], [['Shortsword'], ['Dagger', 'Battle Axe']]);
  // a place the server holds as spent already is gone from the body
  const again = p.take(p.foe.entity.items[1]).bq[0];
  assert.equal(again.bp, 1);
  p.lane.whys.set(again.id, 'bonus');
  p.verdict(again.id, 0);
  assert.deepEqual([names(p.entity.items), names(p.foe.entity.items)], [['Shortsword'], ['Dagger']]);
  // a bonus of another generation is not this body's
  const q = rig();
  q.lane.bonus.set('enc:3', { g: G + 1, pieces: [{ ...SWORD }], h: 'b0b0b0b0' });
  q.serve([DAGGER]);
  q.bodies.fell(q.foe);
  assert.deepEqual(names(q.foe.entity.items), ['Dagger']);
});

test('a claim with no verdict is said again under the same id, and so is one whose frame never left', () => {
  const p = rig();
  p.serve([DAGGER, SWORD]);
  p.bodies.fell(p.foe);
  const [dagger, sword] = p.foe.entity.items;
  const id = p.take(dagger).q[0].id;
  p.io.up = false;
  p.move(sword);
  p.bodies.of(p.foe).after();
  assert.deepEqual([p.sent.length, p.bodies.pending, p.entity.items.length], [1, 2, 0], 'out of the hands, though its frame did not go');
  p.io.up = true;
  p.clock.now += CLAIM_RESEND_MS;
  p.bodies.pump();
  assert.deepEqual(p.sent.map((f) => f.w.q[0].id).slice(0, 2), [id, id]);
  assert.deepEqual(p.sent.map((f) => f.w.q[0].p), [0, 0, 1]);
});

test('a piece the player lays on the body is no piece of the server’s: it comes back to the pack, and nothing is said', () => {
  const p = rig();
  p.serve([DAGGER]);
  p.bodies.fell(p.foe);
  p.foe.entity.items.push({ ...SWORD });
  p.bodies.of(p.foe).after();
  assert.deepEqual([names(p.foe.entity.items), names(p.entity.items), p.sent.length, p.bodies.pending], [['Dagger'], ['Shortsword'], 0, 0]);
});

test('nothing is written under an open window: the room’s word waits, and the window’s takes are read as it closes', () => {
  const p = rig();
  p.serve([DAGGER, SWORD]);
  p.bodies.fell(p.foe);
  let hooks = null;
  p.bodies.of(p.foe).window((h) => (hooks = h))({ title: 'body' });
  assert.equal(hooks.title, 'body');
  hooks.opened();
  const [dagger] = p.foe.entity.items;
  p.bodies.loot({ l: [p.word({ x: [1] })] });
  assert.deepEqual(names(p.foe.entity.items), ['Dagger', 'Shortsword'], 'the list under the window stays as it was shown');
  p.move(dagger);
  p.bodies.pump();
  assert.deepEqual([p.sent.length, p.entity.items.length], [0, 1], 'no take is read while it stands');
  hooks.closed();
  assert.deepEqual([p.sent.map((f) => f.w.q[0].p), p.entity.items.length, names(p.foe.entity.items)], [[0], 0, []]);
});

test('the socket closing gives nothing without a verdict and sets every body aside: shut and empty, until the next room’s list is laid on it', () => {
  const p = rig();
  p.serve([DAGGER, SWORD]);
  p.bodies.fell(p.foe);
  const id = p.take(p.foe.entity.items[0]).q[0].id;
  assert.deepEqual([names(p.foe.entity.items), p.entity.items.length], [['Shortsword'], 0]);
  p.bodies.stop();
  assert.deepEqual([names(p.foe.entity.items), p.entity.items.length, p.bodies.pending], [[], 0, 0]);
  assert.deepEqual([p.foe._gsBody, p.bodies.holds(p.foe), p.bodies.of(p.foe), p.foe._gsCarry, p.foe.corpseDisabled], [null, false, null, true, true]);
  // a verdict that comes after lands nothing
  p.verdict(id, 1, { x: [0] });
  assert.deepEqual([names(p.foe.entity.items), p.entity.items.length], [[], 0]);
  // the next room holds the foe under another number, and says what its body still holds
  p.foe._gs = 9;
  p.lane.bases.set('enc:9', p.lane.bases.get('enc:3'));
  p.bodies.loot({ l: [{ ...p.word({ x: [0] }), k: 'enc:9' }] });
  assert.equal(p.bodies.fell(p.foe), true);
  assert.deepEqual([names(p.foe.entity.items), p.foe.corpseDisabled, p.foe._gsCarry, p.foe._gsBody], [['Shortsword'], false, false, 'enc:9']);
});

test('a record that says the foe stands lets the body go only after the grace, to hold nothing, and never one whose list is shown', () => {
  const p = rig();
  p.bodies.fell(p.foe);
  p.clock.now += BODY_LIVES_AFTER_MS - 1;
  p.bodies.lives(p.foe);
  assert.equal(p.bodies.holds(p.foe), true, 'a record sent before the blow is still on its way');
  p.clock.now += 1;
  p.bodies.lives(p.foe);
  assert.deepEqual([p.bodies.holds(p.foe), names(p.foe.entity.items), p.foe.corpseDisabled], [false, [], false], 'the server has no body for it, and the page gives it none');
  const q = rig();
  q.serve([DAGGER]);
  q.bodies.fell(q.foe);
  q.clock.now += 60_000;
  q.bodies.lives(q.foe);
  q.bodies.pump();
  assert.deepEqual([q.bodies.holds(q.foe), names(q.foe.entity.items)], [true, ['Dagger']]);
});

test('a body no one may search, a foe the server does not hold and a page with no lane are left as they are', () => {
  const p = rig();
  p.foe.corpseDisabled = true;
  assert.equal(p.bodies.fell(p.foe), false);
  assert.deepEqual([names(p.foe.entity.items), p.foe.corpseDisabled, p.bodies.of(p.foe)], [['Shortsword'], true, null]);
  const q = rig();
  q.foe._gs = null;
  assert.equal(q.bodies.fell(q.foe), false);
  const none = createGsBodies({ send: () => true, lane: () => null, entity: { items: [] } });
  const foe = { _gs: 1, entity: { items: [{ ...SWORD }] } };
  assert.equal(none.fell(foe), false);
  assert.equal(foe.entity.items.length, 1);
});

test('a quest’s own pieces stay on the body: kept as the foe falls, shown beside the server’s list, taken with no claim, and still there when the body is let go', () => {
  const p = rig();
  const letter = { name: 'Letter', questKey: 'q|1|_letter_' };
  p.foe.entity.items.push(letter);
  p.bodies.fell(p.foe);
  assert.deepEqual([names(p.foe.entity.items), p.foe.corpseDisabled], [['Letter'], false], 'the page’s roll is gone, and the body is open for the quest’s piece');
  p.serve([DAGGER]);
  assert.deepEqual(names(p.foe.entity.items), ['Dagger', 'Letter']);
  // the quest gives its foe another piece while its body lies: it stays there, and is no piece the player laid
  const seal = { name: 'Seal', questItem: true };
  p.foe.entity.items.push(seal);
  p.bodies.of(p.foe).after();
  assert.deepEqual([names(p.foe.entity.items), p.entity.items.length], [['Dagger', 'Letter', 'Seal'], 0]);
  // taking one is the quest's own business: straight to the pack, with nothing asked of the server
  p.move(letter);
  p.bodies.of(p.foe).after();
  assert.deepEqual([p.sent.length, names(p.entity.items), p.bodies.pending], [0, ['Letter'], 0]);
  // the room's word moves the server's pieces and leaves the quest's
  p.bodies.loot({ l: [p.word({ x: [0] })] });
  assert.deepEqual(names(p.foe.entity.items), ['Seal']);
  p.bodies.stop();
  assert.deepEqual(names(p.foe.entity.items), ['Seal'], 'a body let go keeps what its quest put on it');
  assert.deepEqual([p.foe.corpseDisabled, p.foe._gsShut, p.foe._gsCarry], [false, false, true], 'and, set aside, stays open for it');
});
