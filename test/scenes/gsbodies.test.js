// The page's keeper of the bodies of the foes a game server holds (src/scenes/gsBodyHost.js), on its own: a lane
// that holds what the server said, a socket that records what the page sent, and a player's hands. The two ends
// together are test/server/gameserver_cellpage.test.js.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsBodies, BODY_LIST_WAIT_MS, BODY_LIVES_AFTER_MS } from '../../src/scenes/gsBodyHost.js';
import { goldStack } from '../../src/systems/inventory.js';
import { baseSignature, ROOM_TAKEN_TEXT } from '../../src/systems/roomLoot.js';
import { CLAIM_RESEND_MS } from '../../src/systems/loot/claimLedger.js';

const DAGGER = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
const SWORD = { group: 'Weapons', templateIndex: 116, name: 'Shortsword', material: 0, value: 30 };
const G = 7;
const names = (list) => list.map((it) => (Number.isInteger(it.stackCount) ? `${it.name} x${it.stackCount}` : it.name));

/** A page with one held foe, number 3, whose own roll is a shortsword. `lay` is its pool's, which here puts the
 *  pieces straight on the list. */
function rig({ pool = true } = {}) {
  const clock = { now: 1000 };
  const sent = [];
  const said = [];
  const why = new Map();
  const lane = { key: 'world:1,1', bases: new Map(), bonus: new Map(), uids: new Map(), refusedText: (id) => why.get(id) ?? null };
  const entity = { items: [], goldPieces: 0 };
  const laid = [];
  const foe = { _gs: 3, entity: { items: [{ ...SWORD }] }, corpseDisabled: false, _gsPool: pool ? { lay: (f, pieces) => (laid.push(...pieces), f.entity.items.push(...pieces)) } : null };
  const io = { up: true };
  const bodies = createGsBodies({ send: (f) => (io.up ? (sent.push(f), true) : false), lane: () => lane, entity, selfId: () => 'mac-0001', say: (l) => said.push(l), now: () => clock.now });
  /** The server's list of the body and its word, as a `loot` frame's read gives them. */
  const serve = (items, word = {}) => {
    lane.bases.set('enc:3', { g: G, h: baseSignature(items), items: items.map((it) => ({ ...it })), full: items.map((it) => it.stackCount ?? null) });
    bodies.loot({ l: [{ k: 'enc:3', g: G, lv: 2, tm: 55, s: [], si: [], ...word }] });
  };
  /** The window's take: `n` of `piece` out of the body's list and into the hands, then said to the keeper. */
  const take = (piece, n = piece.stackCount ?? 1) => {
    const whole = !Number.isInteger(piece.stackCount) || n >= piece.stackCount;
    if (whole) foe.entity.items.splice(foe.entity.items.indexOf(piece), 1);
    else piece.stackCount -= n;
    if (piece.group === 'Currency') entity.goldPieces += n;
    else entity.items.push(whole ? piece : { ...piece, stackCount: n });
    return bodies.took(foe, piece, n);
  };
  const verdict = (id, g) => bodies.loot({ l: [{ k: 'enc:3', g: G, lv: 2, tm: 55, s: [], si: [], y: [[id, g]] }] });
  return { clock, sent, said, why, lane, entity, foe, laid, io, bodies, serve, take, verdict };
}

test('a body waits shut and empty for the server’s list, and one that never comes shows the page’s own roll again', () => {
  const p = rig();
  assert.equal(p.bodies.fell(p.foe), true);
  assert.deepEqual([p.foe.entity.items.length, p.foe.corpseDisabled, p.foe._gsBody, p.bodies.holds(p.foe)], [0, true, 'enc:3', true]);
  p.clock.now += BODY_LIST_WAIT_MS - 1;
  p.bodies.pump();
  assert.equal(p.bodies.holds(p.foe), true, 'still waited for');
  p.clock.now += 1;
  p.bodies.pump();
  assert.deepEqual([names(p.foe.entity.items), p.foe.corpseDisabled, p.foe._gsBody, p.bodies.holds(p.foe)], [['Shortsword'], false, null, false]);
});

test('a list that came before the foe fell here is laid at once: the room’s pieces not yet taken, at the counts left, and never the page’s roll', () => {
  const p = rig();
  p.serve([DAGGER, goldStack(25), SWORD], { x: [2], c: [[1, 9]] });
  p.bodies.fell(p.foe);
  assert.deepEqual(names(p.foe.entity.items), ['Dagger', 'Gold Pieces x9']);
  assert.equal(p.foe.corpseDisabled, false);
  // a take names the server's own place, its terms and its list's signature
  const dagger = p.foe.entity.items[0];
  assert.equal(p.take(dagger), true);
  const { w } = p.sent.at(-1);
  assert.deepEqual([w.k, w.g, w.lv, w.tm, w.h, w.q[0].p, w.q[0].n, w.q[0].tm], ['enc:3', G, 2, 55, p.lane.bases.get('enc:3').h, 0, 1, 55]);
  assert.match(w.q[0].id, /^mac-0001:/);
  assert.deepEqual([p.entity.items.length, p.bodies.pending], [0, 1], 'out of the hands until the verdict');
  p.lane.uids.set(w.q[0].id, '00aa11bb22cc33dd');
  p.verdict(w.q[0].id, 1);
  assert.deepEqual([p.entity.items.map((it) => it.uid), p.bodies.pending, p.lane.uids.size], [['00aa11bb22cc33dd'], 0, 0]);
  p.verdict(w.q[0].id, 1);
  assert.equal(p.entity.items.length, 1, 'a verdict said twice gives once');
});

test('a stack granted short: what the server gave is in the purse and the rest lies on the body again at the same place', () => {
  const p = rig();
  p.serve([goldStack(25)]);
  p.bodies.fell(p.foe);
  const gold = p.foe.entity.items[0];
  p.take(gold, 10);
  assert.deepEqual([p.entity.goldPieces, names(p.foe.entity.items)], [0, ['Gold Pieces x15']]);
  const first = p.sent.at(-1).w.q[0];
  p.verdict(first.id, 4);
  assert.deepEqual([p.entity.goldPieces, names(p.foe.entity.items)], [4, ['Gold Pieces x15', 'Gold Pieces x6']]);
  assert.deepEqual(p.said, [], 'a part granted is no refusal');
  // the six laid back are claimed at the place they came from
  p.take(p.foe.entity.items[1]);
  assert.deepEqual([p.sent.at(-1).w.q[0].p, p.sent.at(-1).w.q[0].n], [0, 6]);
});

test('a refusal says the server’s reason where it has one and the room’s line where it has none, and the piece lies on the body again', () => {
  const p = rig();
  p.serve([DAGGER, SWORD]);
  p.bodies.fell(p.foe);
  const [dagger, sword] = p.foe.entity.items;
  p.take(dagger);
  const far = p.sent.at(-1).w.q[0].id;
  p.why.set(far, 'You are too far away...');
  p.verdict(far, 0);
  p.take(sword);
  p.verdict(p.sent.at(-1).w.q[0].id, 0);
  assert.deepEqual(p.said, ['You are too far away...', ROOM_TAKEN_TEXT]);
  assert.deepEqual([p.entity.items.length, names(p.foe.entity.items).sort()], [0, ['Dagger', 'Shortsword']]);
  assert.equal(p.laid.length, 2, 'laid by the pool, so never under an open window');
});

test('this player’s own bonus lies beside the room’s list, is claimed as a bonus place, and one that comes late is laid when it comes', () => {
  const p = rig();
  p.serve([DAGGER]);
  p.bodies.fell(p.foe);
  assert.deepEqual(names(p.foe.entity.items), ['Dagger']);
  p.lane.bonus.set('enc:3', { g: G, pieces: [{ ...SWORD }], h: 'b0b0b0b0' });
  p.bodies.loot({ l: [] });
  assert.deepEqual(names(p.foe.entity.items), ['Dagger', 'Shortsword']);
  p.bodies.loot({ l: [] });
  assert.equal(p.foe.entity.items.length, 2, 'laid once');
  p.take(p.foe.entity.items[1]);
  const { w } = p.sent.at(-1);
  assert.deepEqual([w.q, w.bq[0].bp, w.bq[0].bh, w.bq[0].n], [undefined, 0, 'b0b0b0b0', 1]);
  // a bonus of another generation is not this body's
  const q = rig();
  q.lane.bonus.set('enc:3', { g: G + 1, pieces: [{ ...SWORD }], h: 'b0b0b0b0' });
  q.serve([DAGGER]);
  q.bodies.fell(q.foe);
  assert.deepEqual(names(q.foe.entity.items), ['Dagger']);
});

test('a claim with no verdict is said again under the same id, and a piece the server never laid is no claim', () => {
  const p = rig();
  p.serve([DAGGER]);
  p.bodies.fell(p.foe);
  const dagger = p.foe.entity.items[0];
  p.take(dagger);
  const id = p.sent.at(-1).w.q[0].id;
  p.clock.now += CLAIM_RESEND_MS;
  p.bodies.pump();
  assert.deepEqual(p.sent.map((f) => f.w.q[0].id), [id, id]);
  // the player's own piece, laid on the body and taken back
  const own = { ...SWORD };
  p.foe.entity.items.push(own);
  assert.equal(p.take(own), false);
  assert.deepEqual([p.sent.length, p.entity.items.includes(own)], [2, true], 'it stays in the hands, and nothing is said');
});

test('the socket closing gives each piece in flight to its claimer and lets every body go, and a frame that never left is no claim', () => {
  const p = rig();
  p.serve([DAGGER, SWORD]);
  p.bodies.fell(p.foe);
  const [dagger, sword] = p.foe.entity.items;
  p.take(dagger);
  p.io.up = false;
  assert.equal(p.take(sword), false);
  assert.deepEqual([p.entity.items.includes(sword), p.bodies.pending], [true, 1], 'the sword stays where the window put it');
  p.bodies.stop();
  assert.deepEqual([names(p.entity.items).sort(), p.bodies.pending, p.foe._gsBody, p.bodies.holds(p.foe)], [['Dagger', 'Shortsword'], 0, null, false]);
  // a verdict that comes after lands nothing more
  p.verdict(p.sent[0].w.q[0].id, 1);
  assert.equal(p.entity.items.length, 2);
});

test('a record that says the foe stands lets the body go only after the grace, and never one whose list is laid', () => {
  const p = rig();
  p.bodies.fell(p.foe);
  p.clock.now += BODY_LIVES_AFTER_MS - 1;
  p.bodies.lives(p.foe);
  assert.equal(p.bodies.holds(p.foe), true, 'a record sent before the blow is still on its way');
  p.clock.now += 1;
  p.bodies.lives(p.foe);
  assert.deepEqual([p.bodies.holds(p.foe), names(p.foe.entity.items), p.foe.corpseDisabled], [false, ['Shortsword'], false]);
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
  assert.deepEqual([names(p.foe.entity.items), p.foe.corpseDisabled], [['Shortsword'], true]);
  const q = rig();
  q.foe._gs = null;
  assert.equal(q.bodies.fell(q.foe), false);
  const none = createGsBodies({ send: () => true, lane: () => null, entity: { items: [] } });
  const foe = { _gs: 1, entity: { items: [{ ...SWORD }] } };
  assert.equal(none.fell(foe), false);
  assert.equal(foe.entity.items.length, 1);
});
