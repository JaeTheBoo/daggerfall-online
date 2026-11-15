// @ts-check
// THE RELAY'S WORD THAT THE GAME SERVER SAW AN ACCOUNT STRIKE A FALLEN BRASS COLOSSUS. The game server tells the
// Colossus's kill with every account whose blow landed (net/eventKillLaw.js); under `eventKills` `server` the fissure's
// cell signs each striker this proof, sent to that account's sockets (server/src/colossusKills.js). The page asks the
// account service for the Resonant Maul with it, the ask's id the proof's own (`n`), and the service under its own
// `EVENT_KILLS` pays no Maul without one (server-account/src/seasonClaim.js): one kill, one Maul a striker at most.
// The relay's receipt key signs it:  o1.<base64url({ s, n, i, e })>.<base64url(Ed25519 signature)>, s the account.
import { _b64url, SIG_BYTES, SKEW_S, ID_RE } from './identityToken.js';

export const MAUL_PROOF_V = 'o1';
/** How long a proof may be carried to the service: the page asks at once, and again while no answer comes. */
export const MAUL_PROOF_TTL_S = 3600;
export const MAUL_PROOF_MAX = 400;
/** The Colossus's kind (systems/pass/seasonWorld.js COLOSSUS_MOBILE, pinned equal): no other foe's kill is proof. */
export const MAUL_COLOSSUS_KIND = 290;
/** The ask's id the proof names: sixteen hex, as the service reads an ask's (seasonClaim.js MAUL_RID_RE). */
const RID_RE = /^[0-9a-f]{16}$/;

/** A Colossus as its page asks the game server to hold it: `cm.<px>.<py>`, its fissure's pixel. */
export const COLOSSUS_KILL_TAG_RE = /^cm\.(\d{1,4})\.(\d{1,4})$/;
/** The tag of the Colossus of the fissure in pixel (`px`, `py`). */
export const colossusKillTag = (px, py) => `cm.${px}.${py}`;
/** The fissure's pixel a Colossus's tag names, or null. @param {unknown} tag */
export function colossusOfKillTag(tag) {
  const m = typeof tag === 'string' ? COLOSSUS_KILL_TAG_RE.exec(tag) : null;
  return m ? { px: +m[1], py: +m[2] } : null;
}

const enc = new TextEncoder();
const dec = new TextDecoder();

/** Everything a proof's claims must be, before any signature is considered. */
export function maulProofValid(/** @type {any} */ c) {
  if (!c || typeof c !== 'object' || Array.isArray(c)) return false;
  if (Object.keys(c).some((k) => !['s', 'n', 'i', 'e'].includes(k))) return false;
  if (typeof c.s !== 'string' || !ID_RE.test(c.s) || typeof c.n !== 'string' || !RID_RE.test(c.n)) return false;
  if (!Number.isSafeInteger(c.i) || !Number.isSafeInteger(c.e)) return false;
  return c.e > c.i && c.e - c.i <= MAUL_PROOF_TTL_S;
}

/** MINT - the relay's half: for account `s`, its ask's id `n`. With no key there is no proof (null). */
export async function mintMaulProof(/** @type {{ s: string, n: string }} */ { s, n }, /** @type {CryptoKey|null} */ privateKey, /** @type {{ subtle: SubtleCrypto, nowS: number }} */ { subtle, nowS }) {
  const claims = { s, n, i: nowS, e: nowS + MAUL_PROOF_TTL_S };
  if (!privateKey || !maulProofValid(claims)) return null;
  const body = _b64url.encode(enc.encode(JSON.stringify(claims)));
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, enc.encode(`${MAUL_PROOF_V}.${body}`)));
  return `${MAUL_PROOF_V}.${body}.${_b64url.encode(sig)}`;
}

/** READ - the page's half: the claims of a proof it was handed, never a verdict. */
export function readMaulProof(/** @type {unknown} */ r) {
  if (typeof r !== 'string' || r.length > MAUL_PROOF_MAX) return null;
  const parts = r.split('.');
  if (parts.length !== 3 || parts[0] !== MAUL_PROOF_V || !parts[2]) return null;
  const raw = _b64url.decode(parts[1]);
  if (!raw) return null;
  let c;
  try {
    c = JSON.parse(dec.decode(raw));
  } catch {
    return null;
  }
  return maulProofValid(c) ? c : null;
}

/** VERIFY - the account service's half: `{ ok: true, claims }` or `{ ok: false, why }`, never a throw. */
export async function verifyMaulProof(/** @type {unknown} */ r, /** @type {CryptoKey|null} */ publicKey, /** @type {{ subtle: SubtleCrypto, nowS: number, skewS?: number }} */ { subtle, nowS, skewS = SKEW_S }) {
  if (!publicKey) return { ok: false, why: 'no-key' };
  if (typeof r !== 'string' || r.length > MAUL_PROOF_MAX) return { ok: false, why: 'shape' };
  const parts = r.split('.');
  if (parts.length !== 3 || parts[0] !== MAUL_PROOF_V) return { ok: false, why: 'version' };
  const sig = _b64url.decode(parts[2]);
  if (!sig || sig.length !== SIG_BYTES) return { ok: false, why: 'sig-shape' };
  const raw = _b64url.decode(parts[1]);
  if (!raw) return { ok: false, why: 'body-shape' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, enc.encode(`${parts[0]}.${parts[1]}`));
  } catch {
    return { ok: false, why: 'verify-threw' };
  }
  if (!good) return { ok: false, why: 'signature' };
  let claims;
  try {
    claims = JSON.parse(dec.decode(raw));
  } catch {
    return { ok: false, why: 'json' };
  }
  if (!maulProofValid(claims)) return { ok: false, why: 'claims' };
  if (!Number.isSafeInteger(nowS) || nowS >= claims.e) return { ok: false, why: 'expired' };
  if (claims.i > nowS + skewS) return { ok: false, why: 'future' };
  return { ok: true, claims };
}

/** The page's hearer of the proofs its sockets bring (scenes/seasonHost.js), attached; answers its detaching. */
let hearer = /** @type {((proof: string) => void) | null} */ (null);
export function attachMaulHearer(/** @type {(proof: string) => void} */ fn) {
  hearer = fn;
  return () => {
    if (hearer === fn) hearer = null;
  };
}
/** A relay's `maul` frame heard (net/online.js): a proof the page can read goes to the season host. */
export function hearMaulProof(/** @type {unknown} */ m) {
  const proof = /** @type {any} */ (m)?.p;
  if (readMaulProof(proof)) hearer?.(proof);
}
