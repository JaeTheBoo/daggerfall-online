// @ts-check
// A PROOF OF WORK FOR MAKING AN ACCOUNT. A new account costs its maker a second of arithmetic: the service hands out
// a challenge, and the request that makes the account carries a number whose hash with the challenge starts with
// enough zero bits. A person never notices it; a script making accounts by the thousand pays for every one, and pays
// more each time from one address. It asks nothing of a third party and runs wherever the game does, the desktop app
// included. Both ends read this one law: the service checks a proof, the game and the website find one.
import { PROOF_PATH } from './sitePaths.js';

/** The fewest and the most zero bits a challenge asks for. */
export const PROOF_BITS_MIN = 12;
export const PROOF_BITS_MAX = 26;
/** The bits asked of a first account from an address, where the service names no other figure. */
export const PROOF_BITS_DEFAULT = 18;
/** How long a challenge at the base bits is good for, seconds. The service gives a harder one longer. */
export const PROOF_TTL_S = 300;
/** A nonce: lower-case hex, a few characters. */
export const PROOF_NONCE_RE = /^[0-9a-f]{1,16}$/;
/** A challenge's most characters. */
export const PROOF_CHALLENGE_MAX = 200;
/** How many hashes the search runs before it lets the page breathe. */
export const PROOF_SLICE = 20_000;
/**
 * The longest the search holds the page between two breaths, ms, and how often it reads the clock to know. A device
 * that runs a whole slice inside it breathes by count alone; only a slower one breathes by time.
 */
export const PROOF_SLICE_MS = 30;
const PROOF_CLOCK_EVERY = 1023;

/** A challenge's four parts: its id, the bits it asks, when it lapses, and the service's mark over the three. */
const CHALLENGE_RE = /^([A-Za-z0-9_-]{16,32})\.(\d{1,2})\.(\d{9,11})\.([A-Za-z0-9_-]{20,64})$/;

/**
 * A challenge taken apart: `{ id, bits, expires, mark, signed }`, `signed` the text the mark is over. Null for
 * anything that is not one. Whether the mark is the service's is the service's to say.
 * @param {unknown} challenge
 */
export function readChallenge(challenge) {
  if (typeof challenge !== 'string' || challenge.length > PROOF_CHALLENGE_MAX) return null;
  const found = CHALLENGE_RE.exec(challenge);
  if (!found) return null;
  const bits = Number(found[2]);
  const expires = Number(found[3]);
  if (bits < PROOF_BITS_MIN || bits > PROOF_BITS_MAX || !Number.isSafeInteger(expires)) return null;
  return { id: found[1], bits, expires, mark: found[4], signed: `${found[1]}.${bits}.${expires}` };
}

/** What is hashed: the whole challenge, a colon, the nonce. @param {string} challenge @param {string} nonce */
export const proofWords = (challenge, nonce) => `${challenge}:${nonce}`;

/** How many zero bits a hash starts with. @param {Uint8Array} hash */
export function leadingZeroBits(hash) {
  let bits = 0;
  for (const byte of hash) {
    if (byte === 0) {
      bits += 8;
      continue;
    }
    return bits + Math.clz32(byte) - 24;
  }
  return bits;
}

const ROUND = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74,
  0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d,
  0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e,
  0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
  0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

const START = new Uint32Array([0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19]);
const words = new Uint32Array(64);

/** One 64-byte block of `block`, from `from`, folded into `state`. @param {Uint32Array} state @param {Uint8Array} block @param {number} from */
function fold(state, block, from) {
  for (let i = 0; i < 16; i++) {
    const at = from + i * 4;
    words[i] = (block[at] << 24) | (block[at + 1] << 16) | (block[at + 2] << 8) | block[at + 3];
  }
  for (let i = 16; i < 64; i++) {
    const near = words[i - 15];
    const far = words[i - 2];
    const mixNear = ((near >>> 7) | (near << 25)) ^ ((near >>> 18) | (near << 14)) ^ (near >>> 3);
    const mixFar = ((far >>> 17) | (far << 15)) ^ ((far >>> 19) | (far << 13)) ^ (far >>> 10);
    words[i] = (words[i - 16] + mixNear + words[i - 7] + mixFar) | 0;
  }
  let va0 = state[0] | 0;
  let vb0 = state[1] | 0;
  let vc0 = state[2] | 0;
  let vd0 = state[3] | 0;
  let ve0 = state[4] | 0;
  let vf0 = state[5] | 0;
  let vg0 = state[6] | 0;
  let vh0 = state[7] | 0;
  for (let i = 0; i < 64; i++) {
    const mixE = ((ve0 >>> 6) | (ve0 << 26)) ^ ((ve0 >>> 11) | (ve0 << 21)) ^ ((ve0 >>> 25) | (ve0 << 7));
    const first = (vh0 + mixE + ((ve0 & vf0) ^ (~ve0 & vg0)) + ROUND[i] + words[i]) | 0;
    const mixA = ((va0 >>> 2) | (va0 << 30)) ^ ((va0 >>> 13) | (va0 << 19)) ^ ((va0 >>> 22) | (va0 << 10));
    const second = (mixA + ((va0 & vb0) ^ (va0 & vc0) ^ (vb0 & vc0))) | 0;
    vh0 = vg0;
    vg0 = vf0;
    vf0 = ve0;
    ve0 = (vd0 + first) | 0;
    vd0 = vc0;
    vc0 = vb0;
    vb0 = va0;
    va0 = (first + second) | 0;
  }
  state[0] += va0;
  state[1] += vb0;
  state[2] += vc0;
  state[3] += vd0;
  state[4] += ve0;
  state[5] += vf0;
  state[6] += vg0;
  state[7] += vh0;
}

/**
 * Hash the first `size` bytes of `room` into `state`. `room` is the caller's own and is written past `size`: it
 * must hold the message's padding, 72 bytes more at most, rounded up to a block.
 * @param {Uint32Array} state @param {Uint8Array} room @param {number} size
 */
function hashInto(state, room, size) {
  const total = (((size + 8) >> 6) + 1) << 6;
  room.fill(0, size, total);
  room[size] = 0x80;
  const high = Math.floor(size / 0x20000000);
  const low = (size << 3) >>> 0;
  for (let i = 0; i < 4; i++) {
    room[total - 5 - i] = (high >>> (i * 8)) & 255;
    room[total - 1 - i] = (low >>> (i * 8)) & 255;
  }
  state.set(START);
  for (let at = 0; at < total; at += 64) fold(state, room, at);
}

/** How many zero bits a hash still in its eight words starts with. @param {Uint32Array} state */
function zeroBitsOf(state) {
  let bits = 0;
  for (let i = 0; i < 8; i++) {
    if (state[i] !== 0) return bits + Math.clz32(state[i]);
    bits += 32;
  }
  return bits;
}

/**
 * SHA-256 of bytes, in plain arithmetic. The search hashes a few hundred thousand short texts; asking the browser's
 * own hash for each one waits on a promise every time and takes many times as long.
 * @param {Uint8Array} bytes @returns {Uint8Array}
 */
export function sha256(bytes) {
  const room = new Uint8Array((((bytes.length + 8) >> 6) + 1) << 6);
  room.set(bytes);
  const state = new Uint32Array(8);
  hashInto(state, room, bytes.length);
  const out = new Uint8Array(32);
  for (let i = 0; i < 8; i++) {
    out[i * 4] = state[i] >>> 24;
    out[i * 4 + 1] = (state[i] >>> 16) & 255;
    out[i * 4 + 2] = (state[i] >>> 8) & 255;
    out[i * 4 + 3] = state[i] & 255;
  }
  return out;
}

const encoder = new TextEncoder();

/** Whether `nonce` answers `challenge`: the hash of the two starts with the bits the challenge asks. @param {string} challenge @param {unknown} nonce */
export function proofAnswers(challenge, nonce) {
  const read = readChallenge(challenge);
  if (!read || typeof nonce !== 'string' || !PROOF_NONCE_RE.test(nonce)) return false;
  return leadingZeroBits(sha256(encoder.encode(proofWords(challenge, nonce)))) >= read.bits;
}

/**
 * Find a nonce that answers `challenge`. The search runs in slices and lets the page breathe between them, so a
 * screen stays alive while it runs. Null for a challenge that is not one, when `tries` run out, or when the
 * challenge's `life` (seconds, as the proof door answers it) has run since the search began.
 * @param {string} challenge
 * @param {{ breathe?: () => Promise<void>, tries?: number, slice?: number, now?: () => number, signal?: { aborted: boolean }|null, life?: number|null }} [how]
 * @returns {Promise<string|null>}
 */
export async function solveProof(
  challenge,
  { breathe = () => new Promise((go) => setTimeout(go, 0)), tries = 2 ** 31, slice = PROOF_SLICE, now = () => Date.now(), signal = null, life = null } = {},
) {
  const read = readChallenge(challenge);
  if (!read) return null;
  const head = encoder.encode(`${challenge}:`);
  const room = new Uint8Array((((head.length + 16 + 8) >> 6) + 1) << 6);
  room.set(head);
  const state = new Uint32Array(8);
  // A nonce found after the challenge lapsed is refused, so the search ends when its life has run. The life is
  // counted from the moment the search began: the device's clock says how long has passed, and is never asked what
  // the time is, so a clock set wrong costs nothing. With no life told, it is the longest the service gives one.
  const began = now();
  const longest = 2 * PROOF_TTL_S;
  const lapses = (typeof life === 'number' && life > 0 ? Math.min(life, longest) : longest) * 1000;
  let breath = began;
  for (let n = 0; n < tries; n++) {
    const nonce = n.toString(16);
    for (let i = 0; i < nonce.length; i++) room[head.length + i] = nonce.charCodeAt(i);
    hashInto(state, room, head.length + nonce.length);
    if (zeroBitsOf(state) >= read.bits) return nonce;
    // the page breathes by count, and by time on a slow device, where a full count would hold it still too long
    const due = (n + 1) % slice === 0 || ((n & PROOF_CLOCK_EVERY) === PROOF_CLOCK_EVERY && now() - breath >= PROOF_SLICE_MS);
    if (!due) continue;
    await breathe();
    breath = now();
    if (signal?.aborted || breath - began > lapses) return null;
  }
  return null;
}

/** Where a guest account is made, and the refusals that mean "bring a proof", or a better one. */
export const GUEST_PATH = '/v1/auth/guest';
export const PROOF_REFUSALS = Object.freeze(['proof-needed', 'proof-bad', 'proof-weak', 'proof-spent']);
/** How many challenges one press works through before it gives up. */
export const PROOF_ROUNDS = 3;

/**
 * Make a guest account, paying the proof where the service asks one. The first ask carries none, so a service that
 * asks none answers at once. `ask(path, body)` is the caller's own way to the service; the answer is its last one.
 * @param {(path: string, body: any) => Promise<{ ok: boolean, data?: any, error?: string }>} ask
 * @param {Record<string, any>} body what the guest request carries
 * @param {{ solve?: (challenge: string, how?: { signal?: { aborted: boolean }|null, life?: number|null }) => Promise<string|null>, rounds?: number, signal?: { aborted: boolean }|null }} [how]
 */
export async function provenGuest(ask, body, { solve = solveProof, rounds = PROOF_ROUNDS, signal = null } = {}) {
  let made = await ask(GUEST_PATH, body);
  for (let round = 0; round < rounds && !made.ok && PROOF_REFUSALS.includes(String(made.error)); round++) {
    const asked = await ask(PROOF_PATH, {});
    if (!asked.ok) return asked;
    const challenge = asked.data?.challenge;
    if (typeof challenge !== 'string') return made;
    const nonce = await solve(challenge, { signal, life: asked.data?.life });
    if (!nonce || signal?.aborted) return made;
    made = await ask(GUEST_PATH, { ...body, proof: { challenge, nonce } });
  }
  return made;
}
