// The game server owns a dungeon's loot (game-server/src/loot.js): it mints each body's and pile's terms, rolls each
// list on the client's own roll, judges every take by the room's own rules, and tells the grant feed of each piece.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { readGsClaim, readGsLoot, encodeFrame, GS_LOOT_WORDS_MAX } from '../../src/net/gsWire.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { LOOT_REACH_SLACK_M } from '../../game-server/src/loot.js';
import { createGameServer, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import * as RL from '../../src/systems/roomLoot.js';
import { grantUid, grantUidKey } from '../../src/systems/loot/grantUid.js';
import { pieceWealth } from '../../server-account/src/judge.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { CORPSE_ACTIVATION_DISTANCE } from '../../src/player/activate.js';
import { rollerLevel } from '../../src/systems/loot/lootLevelGate.js';
import { stockSheet } from '../../game-server/src/character.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
/** A Bay dungeon with monsters, class foes, a champion and three piles. */
const PARITY = 'dungeon:m187853213';
const CLOCK = 1_760_000_000_000;
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
const GRANT_KEYS = ['account', 'at', 'bonus', 'canon', 'ci', 'g', 'gold', 'item', 'p', 'room', 'uid', 'worth'];

function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** A seat as the server keeps one: its account, relay id and record's character, and a body standing at `pos`. */
function seatAt(pos, { account = 'acct0001', rid = 'seat0001', ci = 'char0001', level = 5, renown = null, sheet = null, lootSpent = null } = {}) {
  const sent = [];
  const send = (frame) => sent.push(JSON.parse(JSON.stringify(frame)));
  return { account, rid, ci, level, renown, sheet, lootSpent, name: account, sent, send, shadow: { anchored: true, motor: { pos: [...pos] } } };
}

/** A dungeon's foes stood on the server at `level`, its loot on a clock the test turns. */
async function roomFoes(key = CEMETERY, { onGrant = null, level = 5 } = {}) {
  const foes = new RoomFoes({ level: dungeonLevel(files, key), rolls: seeded(), onGrant });
  const clock = { t: CLOCK };
  foes.loot.clock = () => clock.t;
  await foes.stand(level);
  return { foes, clock };
}

/** The foe at `i` killed by `seat`, which stands over its body. */
function kill(foes, i, seat, nowMs = 1000) {
  const f = foes.foes[i];
  seat.shadow.motor.pos = [...f.ai.feet];
  foes._land(f, seat, 1e9, nowMs);
  return f;
}

let claimN = 0;
/** A take of `n` of place `p`, in `seat`'s name. */
const take = (seat, p, n = 1) => ({ id: RL.roomClaimId(seat.rid, 'st', ++claimN), p, n, tm: 0 });
/** A take of bonus place `bp`, naming the bonus `pieces` it is a place of. */
const takeBonus = (seat, bp, pieces, n = 1) => ({ id: RL.roomClaimId(seat.rid, 'st', ++claimN), bp, n, tm: 0, bh: RL.baseSignature(pieces) });

/** The claim frame a client says for `canon`, as the server reads it: its word on the terms the server said. */
function claimOf(foes, canon, { q = [], a = [], bq = [], terms = null, h } = {}) {
  const box = foes.loot.boxes.get(canon);
  const sig = h === undefined ? foes.loot._base(box).h : h;
  const word = RL.claimWord(canon, RL.roomState(terms ?? box.terms), sig, q, a);
  return readGsClaim({ t: 'claim', w: JSON.parse(JSON.stringify(bq.length ? { ...word, bq } : word)) });
}

/** A base piece of `canon` worth taking, and its place. */
function pieceOf(foes, canon) {
  const base = foes.loot._base(foes.loot.boxes.get(canon));
  const p = base.items.findIndex(Boolean);
  return { p, piece: base.items[p], n: RL.pieceCount(base.items[p]) };
}

/** The first body of the room with `min` base pieces or more, killed by `seat`. */
function bodyWithLoot(foes, seat, min = 1) {
  for (const [i] of foes.foes.entries()) {
    kill(foes, i, seat);
    if (foes.loot._base(foes.loot.boxes.get(`corpse:${i}`)).items.length >= min) return `corpse:${i}`;
  }
  throw new Error('no body with loot');
}

test('loot: a grant\'s id is a pure hash of where the piece came from and who took it, 16 hex digits', () => {
  assert.equal(grantUidKey('dungeon:5', 'corpse:1', 7, false, 2, null), 'dungeon:5|corpse:1#7|p2|null');
  assert.equal(grantUidKey('dungeon:5', 'loot:0', 7, true, 0, 'ch1'), 'dungeon:5|loot:0#7|b0|ch1');
  const one = { room: 'dungeon:5', canon: 'corpse:1', g: 7, bonus: false, p: 2, ci: 'ch1' };
  assert.match(grantUid(one), /^[0-9a-f]{16}$/);
  assert.equal(grantUid(one), grantUid({ ...one }), 'the same take, the same id');
  for (const other of [{ ci: 'ch2' }, { ci: null }, { g: 8 }, { p: 3 }, { bonus: true }, { canon: 'corpse:2' }, { room: 'dungeon:6' }]) {
    assert.notEqual(grantUid({ ...one, ...other }), grantUid(one), JSON.stringify(other));
  }
});

test('loot wire: a claim frame is a room word on a container the server judges, its bonus claims bounded; anything else is refused', () => {
  const st = RL.roomState({ g: 5, lv: 3, n: 1, tm: 5 });
  const q = [{ id: 'seat0001:st:1', p: 0, n: 1, tm: 0 }];
  const ok = readGsClaim({ t: 'claim', w: RL.claimWord('corpse:3', st, 'abc', q, []) });
  assert.deepEqual([ok.k, ok.g, ok.lv, ok.q.length, ok.bq], ['corpse:3', 5, 3, 1, []]);
  const bq = [{ id: 'seat0001:st:2', bp: 1, n: 2, tm: 0, bh: 'x1' }];
  assert.deepEqual(readGsClaim({ w: { ...RL.claimWord('loot:0', st, 'abc', [], []), bq } }).bq, bq);
  assert.ok(readGsClaim({ w: RL.claimWord('enc:4', st, 'abc', [], []) }), 'a rest encounter\'s body');
  const word = RL.claimWord('corpse:3', st, 'abc', q, []);
  for (const bad of [null, {}, { w: null }, { w: { ...word, k: 'srch:0' } }, { w: { ...word, k: 'corpse:x' } }, { w: { ...word, g: -1 } },
    { w: { ...word, bq: [{ ...bq[0], bp: -1 }] } }, { w: { ...word, bq: [{ ...bq[0], n: 0 }] } }, { w: { ...word, bq: [{ ...bq[0], bh: 'NOT-A-SIG' }] } },
    { w: { ...word, bq: Array.from({ length: RL.ROOM_CLAIMS_MAX + 1 }, (_, i) => ({ ...bq[0], id: `seat0001:st:${i}` })) } }, { w: { ...word, bq: 'x' } }]) {
    assert.equal(readGsClaim(bad), null, JSON.stringify(bad).slice(0, 80));
  }
  const words = [{ k: 'corpse:1', g: 5, lv: 3, tm: 5, s: [], si: [] }];
  const dagger = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
  assert.deepEqual(readGsLoot({ t: 'loot', l: words, b: [['loot:0', 5, [dagger]]] }).b.map((r) => [r.k, r.g, r.pieces.length]), [['loot:0', 5, 1]]);
  for (const bad of [{ l: 'x' }, { l: [{ k: 'srch:1' }] }, { l: Array(GS_LOOT_WORDS_MAX + 1).fill(words[0]) }, { l: words, b: [['loot:0', 5]] }, { l: words, b: [['loot:0', -1, []]] }, { l: words, b: [['loot:0', 5, [{ group: 'Nothing' }]]] }]) {
    assert.equal(readGsLoot(bad), null, JSON.stringify(bad).slice(0, 80));
  }
});

/** One process's rows of the parity fixture (test/server/gsLootParity.mjs), `input` its stdin. */
function fixture(mode, key, past, input = '') {
  return new Promise((resolve, reject) => {
    const args = [fileURLToPath(new URL('./gsLootParity.mjs', import.meta.url)), mode, key, ...(past ? ['past'] : [])];
    const child = spawn(process.execPath, args, { stdio: ['pipe', 'pipe', 'pipe'] });
    let out = '';
    let err = '';
    child.stdout.on('data', (d) => (out += d));
    child.stderr.on('data', (d) => (err += d));
    child.on('error', reject);
    child.on('close', (code) => (code === 0 ? resolve(JSON.parse(out)) : reject(new Error(`${mode} ${key}: exit ${code}: ${err.slice(-600)}`))));
    child.stdin.end(input);
  });
}

for (const past of [false, true]) {
  test(`loot: the server's list and signature are the client's, body by body and pile by pile, ${past ? 'with the dungeon past the Bay' : 'in a Bay dungeon'}`, { skip, timeout: 60_000 }, async () => {
    const server = await fixture('server', PARITY, past);
    const client = await fixture('client', PARITY, past, JSON.stringify(server));
    assert.equal(client.key, server.key);
    const rows = server.rows;
    assert.ok(rows.some((r) => r.rec && !r.rec.isClass) && rows.some((r) => r.rec?.isClass) && rows.some((r) => r.rec?.marks?.champion) && rows.some((r) => !r.rec), 'monsters, class foes, a champion and piles (guard)');
    assert.ok(rows.reduce((n, r) => n + r.items.length, 0) > rows.length, 'with pieces in them (guard)');
    for (const [i, row] of rows.entries()) {
      assert.equal(client.rows[i].name, row.name, row.canon);
      assert.equal(client.rows[i].h, row.h, `${row.canon}: one signature`);
      assert.deepEqual(client.rows[i].items, row.items, `${row.canon}: one list`);
    }
  });
}

test('loot: a pile\'s terms are minted when the layout stands and a body\'s when it dies - the wall clock\'s generation, the room\'s level over its seats, the fight\'s count - and a body that stands again takes its container with it', { skip }, async () => {
  const { foes, clock } = await roomFoes();
  const piles = [...foes.loot.boxes.keys()].filter((k) => k.startsWith('loot:'));
  assert.ok(piles.length >= 1, 'the cemetery has a pile (guard)');
  for (const k of piles) assert.deepEqual(foes.loot.boxes.get(k).terms, { g: CLOCK, lv: RL.roomBaseLevel(5), n: 1, tm: CLOCK });
  assert.equal(foes.loot.rolled, 0, 'nothing rolled until a seat opens or claims');
  const a = seatAt([0, 0, 0], { account: 'acct000a', rid: 'seat000a', level: 30 });
  const b = seatAt([0, 0, 0], { account: 'acct000b', rid: 'seat000b', level: 3 });
  foes.loot.players = new Map([[a.account, a], [b.account, b]]);
  clock.t += 5000;
  const f = foes.foes[0];
  foes._land(f, a, 1, 900);
  kill(foes, 0, b, 1000);
  assert.deepEqual(foes.loot.boxes.get('corpse:0').terms, { g: CLOCK + 5000, lv: RL.roomBaseLevel(30, [3]), n: 2, tm: CLOCK + 5000 });
  assert.equal(foes.loot.rolled, 0);
  const sent = foes.loot.flush(foes.loot.players);
  assert.equal(sent, 2, 'one frame to each seat');
  const read = readGsLoot(a.sent[0]);
  assert.deepEqual(read.l.map((w) => w.k).sort(), ['corpse:0', ...piles].sort());
  for (const w of read.l) assert.ok(RL.validRoomWord(w), `${w.k}: a room word the client lands`);
  assert.equal(read.l.find((w) => w.k === 'corpse:0').t, undefined, 'no respawn stamp: the server sweeps its own');
  // the body stands again: its container goes
  foes._rise(0);
  for (let n = 0; n < 200 && foes.foes[0] === f; n++) await new Promise((r) => setTimeout(r, 5));
  assert.notEqual(foes.foes[0], f, 'the foe stood again (guard)');
  assert.equal(foes.loot.boxes.has('corpse:0'), false);
});

test('loot: a take within reach on the terms the server said is granted by the room\'s rule, and every refusal says why', { skip }, async () => {
  const { foes } = await roomFoes();
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  const canon = bodyWithLoot(foes, seat);
  const box = foes.loot.boxes.get(canon);
  const { p, n } = pieceOf(foes, canon);
  const verdict = (read, as = seat) => foes.loot.claim(as, read);
  // the refusals first, none of which takes anything
  assert.deepEqual(verdict({ ...claimOf(foes, canon), k: 'corpse:999' }), [], 'unborn');
  const refuse = (why, read, as = seat) => {
    const was = foes.loot.refused[why];
    const out = verdict(read, as);
    assert.deepEqual(out.map(([, g]) => g), read.q.map(() => 0), `${why}: refused`);
    assert.equal(foes.loot.refused[why], was + read.q.length, `${why}: counted`);
  };
  refuse('stale', claimOf(foes, canon, { q: [take(seat, p, n)], terms: { ...box.terms, g: box.terms.g - 1 } }));
  refuse('skew', claimOf(foes, canon, { q: [take(seat, p, n)], h: 'zz' }));
  refuse('name', claimOf(foes, canon, { q: [{ ...take(seat, p, n), id: RL.roomClaimId('other001', 'st', 1) }] }));
  const at = seat.shadow.motor.pos;
  seat.shadow.motor.pos = [at[0] + CORPSE_ACTIVATION_DISTANCE + LOOT_REACH_SLACK_M + 1, at[1], at[2]];
  refuse('far', claimOf(foes, canon, { q: [take(seat, p, n)] }));
  seat.shadow.motor.pos = at;
  seat.shadow.anchored = false;
  refuse('dead', claimOf(foes, canon, { q: [take(seat, p, n)] }));
  seat.shadow.anchored = true;
  const clear = foes._clear;
  foes._clear = () => false;
  refuse('wall', claimOf(foes, canon, { q: [take(seat, p, n)] }));
  foes._clear = clear;
  const put = { id: RL.roomClaimId(seat.rid, 'st', ++claimN), it: { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 }, tm: 0 };
  const before = foes.loot.refused.put;
  assert.deepEqual(verdict(claimOf(foes, canon, { a: [put] })), [[put.id, 0]], 'a put is refused');
  assert.equal(foes.loot.refused.put, before + 1);
  assert.equal(box.state.taken.size + box.state.counts.size, 0, 'nothing taken (guard)');
  // the take
  const mine = take(seat, p, n);
  const frame = claimOf(foes, canon, { q: [mine] });
  assert.deepEqual(verdict(frame), [[mine.id, n]], 'granted');
  assert.ok(box.state.taken.has(p), 'the place is gone');
  const again = take(seat, p, n);
  assert.deepEqual(verdict(claimOf(foes, canon, { q: [again] })), [[again.id, 0]], 'a place gone is gone');
  // a claim asked again is answered from the ledger, once
  assert.deepEqual(verdict(frame), [[mine.id, n]], 'the ledger\'s answer');
  assert.deepEqual(verdict(frame), [], 'and only once');
  // the verdicts ride the container's next word to every seat
  const other = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002' });
  foes.loot.players.set(other.account, other);
  seat.sent.length = 0;
  foes.loot.flush(foes.loot.players);
  for (const s of [seat, other]) {
    const w = readGsLoot(s.sent.at(-1)).l.find((x) => x.k === canon);
    const st = RL.validRoomWord(w);
    assert.ok(st.x.includes(p) && st.y.some(([id, g]) => id === mine.id && g === n), `${s.account}: the take and its verdict`);
  }
  assert.equal(foes.loot.flush(foes.loot.players), 0, 'nothing waiting: nothing sent');
});

test('loot: each seat\'s bonus is its own - rolled at its character, Renown and level, sent to it alone, and judged against its own bonus; a place its record spent is spent', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const a = seatAt([0, 0, 0], { account: 'acct000a', rid: 'seat000a', ci: 'char000a', level: 30, renown: 45 });
  const b = seatAt([0, 0, 0], { account: 'acct000b', rid: 'seat000b', ci: 'char000b', level: 3, renown: 45 });
  foes.loot.players = new Map([[a.account, a], [b.account, b]]);
  for (const [i] of foes.foes.entries()) kill(foes, i, a);
  b.shadow.motor.pos = [...a.shadow.motor.pos];
  const open = (seat, canon) => foes.loot.claim(seat, claimOf(foes, canon));
  let canon = null;
  for (const k of foes.loot.boxes.keys()) {
    const at = foes.loot.boxes.get(k).holder.pos;
    for (const s of [a, b]) s.shadow.motor.pos = [...at];
    open(a, k);
    open(b, k);
    const box = foes.loot.boxes.get(k);
    const [ownA, ownB] = ['char000a', 'char000b'].map((who) => box.bonus.get(who).pieces);
    if (ownA.length && ownB.length && RL.baseSignature(ownA) !== RL.baseSignature(ownB)) {
      canon = k;
      break;
    }
  }
  assert.ok(canon, 'a container where both seats have a bonus, and the two differ (guard)');
  const box = foes.loot.boxes.get(canon);
  const mineA = box.bonus.get('char000a').pieces;
  const mineB = box.bonus.get('char000b').pieces;
  for (const s of [a, b]) s.sent.length = 0;
  foes.loot.flush(foes.loot.players);
  const rows = (s) => s.sent.flatMap((f) => readGsLoot(f).b).filter((r) => r.k === canon);
  assert.deepEqual(rows(a).map((r) => [r.g, r.pieces.length]), [[box.terms.g, mineA.length]], 'A gets its own bonus');
  assert.deepEqual(rows(b).map((r) => [r.g, r.pieces.length]), [[box.terms.g, mineB.length]], 'and B its own');
  assert.equal(RL.baseSignature(rows(a)[0].pieces), RL.baseSignature(mineA));
  assert.equal(RL.baseSignature(rows(b)[0].pieces), RL.baseSignature(mineB));
  // A takes its bonus place; B cannot take A's bonus as its own
  const ca = takeBonus(a, 0, mineA, RL.pieceCount(mineA[0]));
  assert.deepEqual(foes.loot.claim(a, claimOf(foes, canon, { bq: [ca] })), [[ca.id, RL.pieceCount(mineA[0])]], 'A\'s bonus place, granted');
  const cb = takeBonus(b, 0, mineA);
  const refused = foes.loot.refused.bonus;
  assert.deepEqual(foes.loot.claim(b, claimOf(foes, canon, { bq: [cb] })), [[cb.id, 0]], 'B claiming A\'s bonus is refused');
  const past = takeBonus(b, mineB.length, mineB);
  assert.deepEqual(foes.loot.claim(b, claimOf(foes, canon, { bq: [past] })), [[past.id, 0]], 'a place B\'s bonus does not hold');
  assert.equal(foes.loot.refused.bonus, refused + 2);
  const twice = takeBonus(a, 0, mineA);
  assert.deepEqual(foes.loot.claim(a, claimOf(foes, canon, { bq: [twice] })), [[twice.id, 0]], 'a bonus place is taken once');
  // a seat whose record spent a place of its bonus here, on a later visit
  const c = seatAt([0, 0, 0], { account: 'acct000c', rid: 'seat000c', ci: 'char000c', level: 30, renown: 45 });
  foes.loot.players.set(c.account, c);
  const held = [...foes.loot.boxes.keys()].find((k) => {
    c.shadow.motor.pos = [...foes.loot.boxes.get(k).holder.pos];
    open(c, k);
    return foes.loot.boxes.get(k).bonus.get('char000c').pieces.length;
  });
  assert.ok(held, 'a container with a bonus for C (guard)');
  const cbox = foes.loot.boxes.get(held);
  cbox.bonus.delete('char000c');
  c.lootSpent = new Map([[`${foes.loot._base(cbox).name}|char000c`, [0]]]);
  open(c, held);
  const mineC = cbox.bonus.get('char000c').pieces;
  const cc = takeBonus(c, 0, mineC);
  assert.deepEqual(foes.loot.claim(c, claimOf(foes, held, { bq: [cc] })), [[cc.id, 0]], 'the record spent it');
  // an open from afar rolls and sends nothing
  const d = seatAt([1e4, 0, 0], { account: 'acct000d', rid: 'seat000d', ci: 'char000d' });
  foes.loot.players.set(d.account, d);
  const far = foes.loot.refused.far;
  open(d, canon);
  assert.equal(box.bonus.has('char000d'), false, 'an open from afar rolls no bonus');
  assert.equal(foes.loot.refused.far, far + 1, 'and is counted');
  // a body's bonus reads the sheet at the seat's own level, the one the level gate reads
  const body = [...foes.loot.boxes.keys()].find((k) => {
    c.shadow.motor.pos = [...foes.loot.boxes.get(k).holder.pos];
    open(c, k);
    return k.startsWith('corpse:') && foes.loot.boxes.get(k).bonus.get('char000c').pieces.length;
  });
  assert.ok(body, 'a body with a bonus for C (guard)');
  const bbox = foes.loot.boxes.get(body);
  const levels = new Set();
  const sheet = stockSheet();
  c.sheet = new Proxy(sheet, {
    get: (target, name) => {
      levels.add(rollerLevel());
      const value = Reflect.get(target, name);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  c.level = 23;
  c.shadow.motor.pos = [...bbox.holder.pos];
  bbox.bonus.delete('char000c');
  open(c, body);
  assert.ok(levels.size, 'the roll read the sheet (guard)');
  assert.deepEqual([...levels], [23], 'the bonus is rolled at the seat\'s level');
});

test('loot: each granted take goes to the grant feed at once, with exactly the record\'s fields, the piece the seat receives stamped with the grant\'s id', { skip }, async () => {
  const grants = [];
  const { foes } = await roomFoes(CEMETERY, { onGrant: (g) => grants.push(structuredClone(g)) });
  const seat = seatAt([0, 0, 0], { ci: 'char0001', renown: 45, level: 30 });
  const anon = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: null });
  foes.loot.players = new Map([[seat.account, seat], [anon.account, anon]]);
  const canon = bodyWithLoot(foes, seat, 2);
  anon.shadow.motor.pos = [...seat.shadow.motor.pos];
  const base = foes.loot._base(foes.loot.boxes.get(canon));
  const box = foes.loot.boxes.get(canon);
  for (const [p, piece] of base.items.entries()) foes.loot.claim(p % 2 ? anon : seat, claimOf(foes, canon, { q: [take(p % 2 ? anon : seat, p, RL.pieceCount(piece))] }));
  foes.loot.claim(seat, claimOf(foes, canon));
  const bonus = box.bonus.get('char0001').pieces;
  if (bonus.length) foes.loot.claim(seat, claimOf(foes, canon, { bq: [takeBonus(seat, 0, bonus, RL.pieceCount(bonus[0]))] }));
  assert.equal(grants.length, base.items.length + (bonus.length ? 1 : 0), 'one record a granted take');
  for (const g of grants) {
    assert.deepEqual(Object.keys(g).sort(), GRANT_KEYS);
    const piece = g.bonus ? bonus[g.p] : base.items[g.p];
    assert.equal(g.account, g.p % 2 && !g.bonus ? 'acct0002' : 'acct0001');
    assert.equal(g.ci, g.p % 2 && !g.bonus ? null : 'char0001', 'a seat with no record has no character');
    assert.deepEqual([g.room, g.canon, g.g, g.at], [foes.key, canon, box.terms.g, CLOCK]);
    assert.equal(g.uid, grantUid({ room: g.room, canon, g: g.g, bonus: g.bonus, p: g.p, ci: g.ci }));
    assert.match(g.room, /^[A-Za-z0-9_.,:+-]{1,80}$/);
    assert.match(g.canon, /^[a-z]{1,16}:[A-Za-z0-9_.-]{1,40}$/);
    assert.ok(JSON.stringify(g).length < 8192, 'under 8 KB');
    if (isGoldPieces(piece)) {
      assert.deepEqual([g.item, g.gold, g.worth], [null, piece.stackCount, piece.stackCount], 'gold is no piece');
    } else {
      assert.equal(g.gold, 0);
      assert.equal(g.item.uid, g.uid, 'the piece carries the grant\'s id');
      assert.deepEqual({ ...g.item, uid: undefined }, { ...piece, uid: undefined }, 'the very piece the seat receives');
      assert.equal(g.worth, pieceWealth(g.item), 'at the budget\'s price');
    }
  }
  assert.ok(grants.some((g) => g.ci === null) && grants.some((g) => g.ci === 'char0001'), 'both seats took (guard)');
});

test('loot: a seat welcomed gets every container\'s word; an emptied pile comes back at the dungeon\'s respawn time and a rest encounter\'s body goes with it', { skip }, async () => {
  const { foes, clock } = await roomFoes();
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  foes.loot.flush(foes.loot.players);
  const late = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002' });
  foes.loot.players.set(late.account, late);
  foes.loot.welcome(late);
  seat.sent.length = 0;
  assert.equal(foes.loot.flush(foes.loot.players), 1, 'one frame, to the newcomer');
  assert.deepEqual(readGsLoot(late.sent[0]).l.map((w) => w.k).sort(), [...foes.loot.boxes.keys()].sort());
  assert.equal(seat.sent.length, 0);
  // the pile emptied, then its hour
  const pile = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:') && foes.loot._base(foes.loot.boxes.get(k)).items.length);
  assert.ok(pile, 'a pile with pieces (guard)');
  const box = foes.loot.boxes.get(pile);
  seat.shadow.motor.pos = [...box.holder.pos];
  const base = foes.loot._base(box);
  foes.loot.claim(seat, claimOf(foes, pile, { q: base.items.map((it, p) => take(seat, p, RL.pieceCount(it))) }));
  assert.ok(RL.roomEmptied(box.state, base.items.length), 'emptied (guard)');
  clock.t += foes.respawnMs - 1;
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.get(pile), box, 'not before its time');
  clock.t += 1;
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.get(pile).terms.g, clock.t, 'minted again');
  // a rest encounter's body, which the room let go
  const enc = { enc: true, i: 3, t: foes.foes[0].t, entity: foes.foes[0].entity, src: {}, ai: { feet: [0, 0, 0] } };
  foes.loot.fell(enc, 1000);
  assert.equal(foes.loot.boxes.get('enc:3').terms.g, clock.t, 'minted at its death');
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.has('enc:3'), false, 'gone with its foe');
});

test('loot: the cost - a tick with every container rolled and open costs what one with none opened does: with nothing waiting, the flush sends nothing and builds no word', { skip }, async (t) => {
  /** A room whose foes all fell beside one seat; `open` has the seat open every container, rolling each list. */
  const roomOf = async (open) => {
    const { foes } = await roomFoes();
    const seat = seatAt([0, 0, 0]);
    const players = new Map([[seat.account, seat]]);
    foes.loot.players = players;
    for (const [i] of foes.foes.entries()) kill(foes, i, seat);
    if (open) {
      for (const k of foes.loot.boxes.keys()) {
        seat.shadow.motor.pos = [...foes.loot.boxes.get(k).holder.pos];
        foes.loot.claim(seat, claimOf(foes, k));
      }
    }
    const tick = (ms) => {
      foes.step(ms, players);
      foes.loot.flush(players);
    };
    tick(1000);
    return { foes, seat, tick };
  };
  const rooms = { open: await roomOf(true), shut: await roomOf(false) };
  const { foes, seat } = rooms.open;
  assert.ok([...foes.loot.boxes.values()].every((box) => box.base && box.bonus.size === 1), 'every base and bonus rolled (guard)');
  assert.ok([...rooms.shut.foes.loot.boxes.values()].every((box) => !box.base), 'none rolled in the other (guard)');
  const run = ({ tick }, n, from) => {
    const t0 = process.hrtime.bigint();
    for (let k = 0; k < n; k++) tick(from + k * 50);
    return Number(process.hrtime.bigint() - t0) / n / 1000;
  };
  for (const room of Object.values(rooms)) run(room, 1000, 1500);
  let words = 0;
  const word = foes.loot.word.bind(foes.loot);
  foes.loot.word = (...args) => (words++, word(...args));
  const sent = seat.sent.length;
  const us = { open: 0, shut: 0 };
  for (let round = 0; round < 4; round++) for (const [name, room] of Object.entries(rooms)) us[name] += run(room, 1000, 100_000 + round * 60_000) / 4;
  assert.equal(words, 0, 'no word built on a quiet tick');
  assert.equal(seat.sent.length, sent, 'no loot frame sent');
  t.diagnostic(`a tick, ${foes.loot.boxes.size} containers rolled and open: ${us.open.toFixed(2)} us; none opened: ${us.shut.toFixed(2)} us`);
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const until = async (ok, ms = 5000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 20));
  }
  return ok();
};

test('game server: the welcome names the dungeon whose loot it judges, a body\'s word streams, a claim up the socket is granted to the feed, and a bad claim closes the socket', { skip }, async (t) => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {}, foes: true });
  t.after(() => gs.close());
  const grants = [];
  gs.rooms.onGrant = (g) => grants.push(g);
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', rc: 1, ci: 'r0123456789abcdef0123' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  // A busy machine can open the socket before an await returns, so every listener goes on before the next await.
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcomed = new Promise((resolve, reject) => {
    ws.on('message', (d) => {
      const m = JSON.parse(String(d));
      frames.push(m);
      if (m.t === 'welcome') resolve(m);
    });
    closed.then((code) => reject(new Error(`the socket closed with ${code} before the welcome`)));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, id: 'relay0001' })));
  const welcome = await welcomed;
  const room = gs.rooms.get(CEMETERY);
  await room.foes.ready;
  assert.equal(welcome.loot, room.foes.key);
  const seat = room.players.get('acct-one');
  assert.equal(seat.ci, null, 'a character the server read no record of: no character');
  const spot = [...room.foes.foes[0].ai.feet];
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [spot[0] + 1, spot[1], spot[2]], w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => seat.shadow?.anchored), 'the body stands');
  // foes fall where the first stood, beside the seat, until a body holds a piece
  let canon = null;
  for (const f of room.foes.foes) {
    for (let k = 0; k < 3; k++) f.ai.feet[k] = spot[k];
    room.foes._land(f, seat, 1e9, Date.now());
    const box = room.foes.loot.boxes.get(`corpse:${f.i}`);
    if (box && room.foes.loot._base(box).items.length) {
      canon = box.canon;
      break;
    }
  }
  assert.ok(canon, 'a body with a piece (guard)');
  const said = () => frames.filter((m) => m.t === 'loot').flatMap((m) => readGsLoot(m)?.l ?? []).filter((w) => w.k === canon);
  assert.ok(await until(() => said().length), 'the body\'s word streamed');
  const base = room.foes.loot._base(room.foes.loot.boxes.get(canon));
  const p = base.items.findIndex(Boolean);
  const claim = { id: RL.roomClaimId('relay0001', 'st', 1), p, n: RL.pieceCount(base.items[p]), tm: 0 };
  ws.send(JSON.stringify({ t: 'claim', w: RL.claimWord(canon, RL.roomState(RL.validRoomWord(said()[0])), base.h, [claim], []) }));
  assert.ok(await until(() => said().some((w) => (w.y ?? []).some(([id, g]) => id === claim.id && g === claim.n))), 'the verdict streamed');
  assert.deepEqual(grants.map((g) => [g.account, g.ci, g.canon, g.p]), [['acct-one', null, canon, p]], 'and went to the feed');
  ws.send(JSON.stringify({ t: 'claim', w: { k: 'srch:0' } }));
  assert.equal(await closed, CLOSE_BAD_FRAME);
});
