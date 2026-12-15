// What the game server's loot tests share (test/server/gameserver_loot*.test.js): a dungeon's foes stood on the
// server, seats as the server keeps them, kills, the claim frames a client says, and the parity fixture's rows.
// Not a .test.js: a helper.
import { existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { readGsClaim } from '../../src/net/gsWire.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import * as RL from '../../src/systems/roomLoot.js';

const ARENA2 = process.env.ARENA2_PATH;
export const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
export const files = skip ? null : loadGameFiles(ARENA2);
export const CEMETERY = 'dungeon:m131233';
/** A Bay dungeon with monsters, class foes, a champion and three piles. */
export const PARITY = 'dungeon:m187853213';
export const CLOCK = 1_760_000_000_000;
export const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
/** A realm character a token names. */
export const REALM = { rc: 1, ci: 'r0123456789abcdef0123' };

export function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** A seat as the server keeps one: its account, relay id and realm character, its read answered, and a body at `pos`. */
export function seatAt(pos, { account = 'acct0001', rid = 'seat0001', ci = 'char0001', level = 5, renown = null, sheet = null, lootSpent = null, lootRead = true } = {}) {
  const sent = [];
  const send = (frame) => sent.push(JSON.parse(JSON.stringify(frame)));
  return { account, rid, ci, level, renown, sheet, lootSpent, lootRead, name: account, sent, send, shadow: { anchored: true, motor: { pos: [...pos] } } };
}

/**
 * A dungeon's foes stood on the server at `level`, its loot on a clock the test turns. Its claim frames are not
 * metered unless `metered`, so a test that says many on one instant is judged on them alone.
 */
export async function roomFoes(key = CEMETERY, { onGrant = null, level = 5, kept = null, metered = false, log } = {}) {
  const foes = new RoomFoes({ level: dungeonLevel(files, key), rolls: seeded(), onGrant, kept, ...(log ? { log } : {}) });
  const clock = { t: CLOCK };
  foes.loot.clock = () => clock.t;
  if (!metered) foes.loot._admit = () => true;
  await foes.stand(level);
  return { foes, clock };
}

/** The foe at `i` killed by `seat`, which stands over its body: where the body lies, on the floor under a flyer. */
export function kill(foes, i, seat, nowMs = 1000) {
  const f = foes.foes[i];
  seat.shadow.motor.pos = [...f.ai.feet];
  foes._land(f, seat, 1e9, nowMs);
  const box = foes.loot.boxes.get(`corpse:${i}`);
  if (box) seat.shadow.motor.pos = [...box.holder.pos];
  return f;
}

let claimN = 0;
/** A take of `n` of place `p`, in `seat`'s name. */
export const take = (seat, p, n = 1) => ({ id: RL.roomClaimId(seat.rid ?? 'self', 'st', ++claimN), p, n, tm: 0 });
/** A take of bonus place `bp`, naming the bonus `pieces` it is a place of. */
export const takeBonus = (seat, bp, pieces, n = 1) => ({ id: RL.roomClaimId(seat.rid ?? 'self', 'st', ++claimN), bp, n, tm: 0, bh: RL.baseSignature(pieces) });
/** A put of a dagger, which the server refuses. */
export const put = (seat) => ({ id: RL.roomClaimId(seat.rid ?? 'self', 'st', ++claimN), it: { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 }, tm: 0 });

/** The claim frame a client says for `canon`, as the server reads it: its word on the terms the server said. */
export function claimOf(foes, canon, { q = [], a = [], bq = [], terms = null, h } = {}) {
  const box = foes.loot.boxes.get(canon);
  const sig = h === undefined ? foes.loot._base(box).h : h;
  const word = RL.claimWord(canon, RL.roomState(terms ?? box.terms), sig, q, a);
  return readGsClaim({ t: 'claim', w: JSON.parse(JSON.stringify(bq.length ? { ...word, bq } : word)) });
}

/** A base piece of `canon` worth taking, and its place. */
export function pieceOf(foes, canon) {
  const base = foes.loot._base(foes.loot.boxes.get(canon));
  const p = base.items.findIndex(Boolean);
  return { p, piece: base.items[p], n: RL.pieceCount(base.items[p]) };
}

/** The first body of the room with `min` base pieces or more, killed by `seat`. */
export function bodyWithLoot(foes, seat, min = 1) {
  for (const [i] of foes.foes.entries()) {
    kill(foes, i, seat);
    if (foes.loot._base(foes.loot.boxes.get(`corpse:${i}`)).items.length >= min) return `corpse:${i}`;
  }
  throw new Error('no body with loot');
}

/** One process's rows of the parity fixture (test/server/gsLootParity.mjs), `input` its stdin, `env` its switches. */
export function fixture(mode, key, past, input = '', env = {}) {
  return new Promise((resolve, reject) => {
    const args = [fileURLToPath(new URL('./gsLootParity.mjs', import.meta.url)), mode, key, ...(past ? ['past'] : [])];
    const child = spawn(process.execPath, args, { stdio: ['pipe', 'pipe', 'pipe'], env: { ...process.env, ...env } });
    let out = '';
    let err = '';
    child.stdout.on('data', (d) => (out += d));
    child.stderr.on('data', (d) => (err += d));
    child.on('error', reject);
    child.on('close', (code) => (code === 0 ? resolve(JSON.parse(out)) : reject(new Error(`${mode} ${key}: exit ${code}: ${err.slice(-600)}`))));
    child.stdin.end(input);
  });
}

/** A signing pair: the private key mints tokens, the public one is what a game server believes. `raw` is the public
 *  half as a service's environment holds it, `pkcs8` the private half as a game server's does. */
export async function keys() {
  const { subtle } = globalThis.crypto;
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const pkcs8 = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }), raw, pkcs8 };
}

/** Whether `ok()` comes true within `ms`. */
export const until = async (ok, ms = 5000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 20));
  }
  return ok();
};
