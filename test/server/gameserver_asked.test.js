// A foe a page asks the server to stand (game-server/src/restEncounters.js stand, foes.js askStand): a quest's foe or
// a loose one of the page's own. The page names the species and the spot; the server builds it, runs its brain, judges
// every blow on it and leaves its body, as it does a rest's encounter.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsStand, GS_STAND_NUMBER_MAX } from '../../src/net/gsWire.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { ASKED_STANDING_MAX, ASKED_PER_WINDOW, ASKED_WINDOW_MS } from '../../game-server/src/restEncounters.js';
import { SHARED_FOES_MAX } from '../../src/systems/dungeon/roomEncounters.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const CEMETERY = 'dungeon:m131233';
const RAT = 0;

/** A seat whose body the server believes stands at `pos`, and the frames it was sent. */
const seatAt = (pos, account = 'acct-1') => {
  const sent = [];
  return { rid: `rid-${account}`, account, name: account, sheet: null, shadow: { anchored: true, motor: { pos: [...pos] } }, send: (f) => sent.push(f), sent };
};
async function room() {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), log: () => {} });
  await foes.stand(5);
  return foes;
}
const ask = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, ...more });

test('gs wire: an ask to stand a foe names a number, a species and feet, and anything else is refused', () => {
  assert.deepEqual(readGsStand({ t: 'stand', n: 1, m: 0, p: [1, 2, 3] }), { n: 1, t: 0, p: [1, 2, 3], y: null, gender: 'unspecified', passive: false, led: false });
  assert.deepEqual(readGsStand({ t: 'stand', n: 7, m: 128, p: [1, 2, 3], y: 1.5, g: 1, pc: 1 }), { n: 7, t: 128, p: [1, 2, 3], y: 1.5, gender: 'female', passive: true, led: false });
  assert.equal(readGsStand({ t: 'stand', n: 1, m: 0, p: [1, 2, 3], ld: 1 }).led, true, 'a foe its page leads');
  assert.equal(readGsStand({ t: 'stand', n: 1, m: 0, p: [1, 2, 3], ld: 0 }), null);
  assert.equal(readGsStand({ n: 1, m: 0, p: [1, 2, 3], g: 0 }).gender, 'male');
  for (const bad of [{ n: 0, m: 0, p: [1, 2, 3] }, { n: GS_STAND_NUMBER_MAX + 1, m: 0, p: [1, 2, 3] }, { n: 1, m: -1, p: [1, 2, 3] }, { n: 1, m: 0.5, p: [1, 2, 3] }, { n: 1, m: 0, p: [1, 2] },
    { n: 1, m: 0, p: [1, 2, Infinity] }, { n: 1, m: 0, p: [1, 2, 3], y: 'x' }, { n: 1, m: 0, p: [1, 2, 3], g: 2 }, { n: 1, m: 0, p: [1, 2, 3], pc: 0 }, null])
    assert.equal(readGsStand(bad), null, JSON.stringify(bad));
});

test('gs wire: an ask may name its foe’s marks: an elite and the mask of its traits, or a champion’s trait, and whether it is a quest’s', () => {
  const base = { t: 'stand', n: 1, m: 0, p: [1, 2, 3], ld: 1 };
  const plain = { n: 1, t: 0, p: [1, 2, 3], y: null, gender: 'unspecified', passive: false, led: true };
  assert.deepEqual(readGsStand({ ...base, z: 1, bt: 5 }), { ...plain, elite: true, traits: 5 });
  assert.deepEqual(readGsStand({ ...base, z: 1 }), { ...plain, elite: true, traits: 0 }, 'an elite with no trait named');
  assert.deepEqual(readGsStand({ ...base, cp: 3, q: 1 }), { ...plain, champion: 3, quest: true });
  assert.deepEqual(readGsStand({ ...base, q: 1 }), { ...plain, quest: true });
  assert.deepEqual(readGsStand({ ...base, wl: 1 }), { ...plain, wild: true }, 'built by its page as a foe of the wilds');
  assert.deepEqual(readGsStand({ ...base, cy: 1 }), { ...plain, carry: true }, 'an ask for a body its character carries');
  // a foe that is no elite may carry traits too, a hold's captain's or a mini boss's, but never beside a champion's
  assert.deepEqual(readGsStand({ ...base, bt: 3 }), { ...plain, traits: 3 });
  assert.deepEqual(readGsStand({ ...base, bt: 0 }), plain, 'a mask of none is no mark');
  assert.deepEqual(readGsStand({ ...base, sb: 1, hp: 900, bt: 1 }), { ...plain, boss: { hp: 900 }, traits: 1 });
  // a mark is one word, in its own shape: an elite or a champion and never both, and a champion carries no traits
  for (const bad of [{ z: 0 }, { z: 2 }, { q: 0 }, { q: 2 }, { wl: 0 }, { wl: 2 }, { cy: 0 }, { cy: 2 }, { cp: -1 }, { cp: 1.5 }, { cp: 0x10000 }, { bt: 3, cp: 1 }, { bt: -1 }, { bt: 1.5 }, { bt: 0x10000 }, { z: 1, cp: 1 }, { z: 1, bt: -1 }, { z: 1, bt: 0x10000 }])
    assert.equal(readGsStand({ ...base, ...bad }), null, JSON.stringify(bad));
});

test('asked foes: the server stands the foe a page asks for, and it is the room\'s: streamed, struck and left as a body by the server', { skip: !files }, async () => {
  const foes = await room();
  const spot = [...foes.foes[0].ai.feet];
  const seat = seatAt(spot);
  const answer = foes.askStand(seat, ask(4, spot), 1000);
  const foe = await answer.stood;
  assert.ok(foe && foe.enc && foe.asked && foe.i === 1 && foe.t === RAT, 'stood as the room\'s first encounter');
  assert.deepEqual(seat.sent, [{ t: 'stood', n: 4, i: 1 }], 'the asker is told its number');
  assert.ok(foe.entity.maxHealth >= 1 && foe.entity.health === foe.entity.maxHealth, 'its health is the server\'s own roll');
  // it rides the room's stream beside the layout's foes, as a rest's encounter does
  const frame = foes.frame(2000, true);
  assert.deepEqual(frame.x.map((r) => [r.i, r.t, r.d]), [[1, RAT, 0]]);
  // a blow on it is the server's roll on the seat's sheet, told by a verdict
  const before = foe.entity.health;
  foes.nowMs = 3000;
  const landed = foes.hit(seat, { i: 1, kind: 'melee', dmg: 9999, xs: true }, 3000);
  assert.ok(landed != null && landed >= 0 && landed < 9999, `the page's number counts for nothing: ${landed}`);
  assert.equal(foe.entity.health, Math.max(0, before - landed));
  assert.deepEqual(Object.keys(seat.sent.at(-1)).sort(), ['d', 'i', 't', 'xs']);
  // its death and its body are the server's
  foe.entity.health = 0.001;
  let fell = null;
  for (let t = 4000; !foe.dead && t < 60_000; t += 1000) fell = foes.hit(seat, { i: 1, kind: 'melee', dmg: 0, xs: true }, t) || fell;
  assert.equal(foe.dead, true);
  assert.ok(foes.loot.boxes.has('enc:1'), 'its body is the room\'s loot');
  // a passive one stands passive, and a facing is kept
  const calm = await foes.askStand(seat, ask(5, spot, { passive: true, y: 1.25 }), 61_000).stood;
  assert.deepEqual([calm.ai.isHostile, calm.ai.yaw, calm.i], [false, 1.25, 2]);
});

test('asked foes: an ask the room cannot honour stands nothing and says so', { skip: !files }, async () => {
  const foes = await room();
  const spot = [...foes.foes[0].ai.feet];
  const seat = seatAt(spot);
  const refused = (a, s = seat, at = 1000) => foes.askStand(s, a, at).refused;
  assert.equal(refused(ask(1, spot, { t: 60000 })), 'no such foe');
  assert.equal(refused(ask(2, [spot[0] + 5000, spot[1], spot[2]])), 'outside the walls');
  assert.equal(refused(ask(3, spot), { ...seatAt(spot), shadow: { anchored: false, motor: null } }), 'no body');
  assert.deepEqual(seat.sent, [{ t: 'stood', n: 1, no: 1 }, { t: 'stood', n: 2, no: 1 }]);
  const blank = new RoomFoes({ level: dungeonLevel(files, CEMETERY), log: () => {} });
  assert.equal(blank.askStand(seat, ask(9, spot), 1000).refused, 'the room has no foes yet');
  // one account has only so many standing, and the room so many encounters in all
  for (let n = 0; n < ASKED_STANDING_MAX; n++) assert.ok(await foes.askStand(seat, ask(10 + n, spot), 2000).stood);
  assert.equal(refused(ask(30, spot), seat, 2000), 'the asker has its most standing');
  // its bodies told, it may ask again, but only so often
  for (const f of foes.rest.values()) Object.assign(f, { dead: true, told: true, killedMs: 2000 });
  const more = ASKED_PER_WINDOW - ASKED_STANDING_MAX;
  for (let n = 0; n < more; n++) {
    const f = await foes.askStand(seat, ask(40 + n, spot), 3000).stood;
    Object.assign(f, { dead: true, told: true, killedMs: 3000 });
  }
  assert.equal(refused(ask(60, spot), seat, 3000), 'too many asks');
  assert.ok(await foes.askStand(seat, ask(61, spot), 2000 + ASKED_WINDOW_MS + 1).stood, 'after the while');
  // another account's asks are its own
  const other = seatAt(spot, 'acct-2');
  assert.ok(await foes.askStand(other, ask(1, spot), 3000).stood);
  assert.ok(SHARED_FOES_MAX >= ASKED_STANDING_MAX * 2);
});
