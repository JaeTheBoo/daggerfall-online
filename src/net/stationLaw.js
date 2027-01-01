// @ts-check
// A crafting station's fee for a realm character a home holds. The home debits the fee, coin first and then paper, and
// signs a one-use voucher for one work (`w`); a disenchant's pays a fee for each of its pieces. The account service
// checks the voucher and spends it in the work's own batch. A work the service refuses gets a signed refusal, and the
// home refunds the fee once on it. Both signatures use a key derived from the vault's key, kept apart from its other
// uses by the derivation's own words.
import { ALCHEMY_FEE, ENCHANT_FEE, FORGE_FEE, JEWEL_FEE, LOOM_FEE, MASON_FEE, WORKBENCH_FEE, smeltRecipe, trackOf } from './professionLaw.js';
import { SOCKET_KIT_KIND, recipeById } from './recipeLaw.js';
import { countGold } from './realm/homeChange.js';
import { REALM_LETTER_TEMPLATE } from './realm/realmGoldLaw.js';
import { sameSig, vaultSigned } from './realm/vaultSigning.js';

/** Each station's fee, by its name in a voucher. */
export const STATION_FEES = Object.freeze({
  alchemy: ALCHEMY_FEE,
  enchant: ENCHANT_FEE,
  forge: FORGE_FEE,
  jewel: JEWEL_FEE,
  loom: LOOM_FEE,
  mason: MASON_FEE,
  workbench: WORKBENCH_FEE,
});
/** Whether `f` names a station that asks a fee. @param {unknown} f */
export const stationOk = (f) => typeof f === 'string' && Object.hasOwn(STATION_FEES, f);
/** The decor piece's name for a station, where it is not the voucher's. */
const DECOR_STATIONS = Object.freeze({ jewel: 'jeweller' });
/** The name a room's decor piece gives station `f` (`place.station`). @param {string} f */
export const decorStationOf = (f) => (Object.hasOwn(DECOR_STATIONS, f) ? DECOR_STATIONS[/** @type {keyof typeof DECOR_STATIONS} */ (f)] : f);
/** A whole number from `least` to `most`. @param {unknown} v @param {number} least @param {number} most */
const whole = (v, least, most) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= least && /** @type {number} */ (v) <= most;
/**
 * A free station's word: the room it stands in, `[mapId, buildingKey]`, which the service finds in its own records
 * (the account's home, its guild's hall, its guild's palace). @param {unknown} v
 */
export const freeRoomOk = (v) => Array.isArray(v) && v.length === 2 && whole(v[0], -(2 ** 31), 2 ** 32 - 1) && whole(v[1], 0, 2 ** 32 - 1);
/** The most pieces one disenchant takes apart, and so the most fees one voucher pays at once. */
export const DISENCHANT_MOST = 500;
/** Whether one voucher may pay `n` fees at station `f`: one at any, and at the Enchanting Station one for each piece of a
 *  disenchant. @param {string} f @param {unknown} n */
export const feeWorksOk = (f, n) => n === 1 || (f === 'enchant' && whole(n, 1, DISENCHANT_MOST));
/** What `n` fees at station `f` come to. @param {string} f @param {number} [n] */
export const stationFeeOf = (f, n = 1) => STATION_FEES[/** @type {keyof typeof STATION_FEES} */ (f)] * n;
/** How many fees work `kind` with body `b` costs: a disenchant one for each piece, any other work one.
 *  @param {string} kind @param {any} b @returns {number} */
export const feesOf = (kind, b) => (kind === 'disenchant' && Array.isArray(b?.provenances) ? b.provenances.length : 1);
/** A work's id, which the page mints: 16 hex digits. */
export const WORK_ID_RE = /^[0-9a-f]{16}$/;
/** A voucher's or a refusal's signature: a hex HMAC. */
export const STATION_SIG_RE = /^[0-9a-f]{64}$/;
/** A voucher on the wire: the work, the station, the fee and the signature. */
const VOUCHER_RE = /^([0-9a-f]{16})\.([a-z]{1,12})\.([0-9]{1,9})\.([0-9a-f]{64})$/;
/** The longest voucher a work carries. */
export const VOUCHER_MAX = 120;

/** The station each craft's profession is worked at. Cooking's fire asks no fee. */
const CRAFT_STATIONS = Object.freeze({
  smithing: 'forge',
  carpentry: 'workbench',
  outfitting: 'loom',
  masonry: 'mason',
  jewelcrafting: 'jewel',
});

/**
 * The station work `kind` with body `b` is done at, as the page and the service both read it, or null for a work that
 * asks no fee or names no recipe. A mix `away` from a station uses the pack's own apparatus alone, so it names none. A
 * smelt's station is its recipe's (the forge's when it names none); a temper's the loom for a tailor's piece, else the
 * forge.
 * @param {string} kind @param {any} b
 */
export function workStation(kind, b) {
  if (kind === 'mix') return b?.away === true ? null : 'alchemy';
  if (kind === 'brew') return 'alchemy';
  if (kind === 'disenchant' || kind === 'reforge') return 'enchant';
  if (kind === 'smelt') {
    const r = smeltRecipe(b?.recipe);
    return r ? (r.station ?? 'forge') : null;
  }
  const r = recipeById(b?.recipe);
  if (!r) return null;
  if (kind === 'temper') return trackOf(r.profession) === 'outfitting' ? 'loom' : 'forge';
  if (r.kind === SOCKET_KIT_KIND) return null; // a Socket Kit asks no fee, as a try by hand asks none
  if (kind === 'craft' || kind === 'master') {
    const p = /** @type {string} */ (r.profession ?? 'smithing');
    return Object.hasOwn(CRAFT_STATIONS, p) ? CRAFT_STATIONS[/** @type {keyof typeof CRAFT_STATIONS} */ (p)] : null;
  }
  return null;
}

/** The worth of the letters in the pack: the paper a payment draws (homeChange.js placeGold). @param {any} save */
const packPaper = (save) =>
  (Array.isArray(save?.items) ? save.items : []).reduce(
    (/** @type {number} */ n, /** @type {any} */ it) =>
      n + (it?.templateIndex === REALM_LETTER_TEMPLATE && Number.isSafeInteger(it.value) && it.value > 0 ? it.value : 0),
    0,
  );

/**
 * Fee `g` from `who`, a save or a live character, coin first and then paper: `{ c, p }` each paid, or null when the
 * coin and the pack's letters together fall short. Coin is the purse and every counted coin pile; paper is the pack's
 * letters, the ones a payment draws. DFU spends letters first when the purse cannot pay it all (court.js deductGold).
 * @param {any} who @param {number} g
 */
export function feeSplit(who, g) {
  const c = Math.min(countGold(who).c, g);
  const p = g - c;
  return p > packPaper(who) ? null : { c, p };
}

/** The fee of a station the home finds in a room of the character's own, whose licence was paid as it was placed. */
export const OWN_STATION_FEE = 0;

/**
 * A voucher's parts, or null when it is no voucher: the fee must be its station's, once or as often as one voucher may pay
 * it there, or OWN_STATION_FEE where the home found the station the character's own. @param {unknown} v
 */
export function voucherParts(v) {
  if (typeof v !== 'string' || v.length > VOUCHER_MAX) return null;
  const m = VOUCHER_RE.exec(v);
  if (!m || !stationOk(m[2])) return null;
  const g = Number(m[3]);
  if (g !== OWN_STATION_FEE && !feeWorksOk(m[2], g / stationFeeOf(m[2]))) return null;
  return { w: m[1], f: m[2], g, sig: m[4] };
}
/** A voucher as the wire carries it. @param {string} w @param {string} f @param {number} g @param {string} sig */
export const voucherText = (w, f, g, sig) => `${w}.${f}.${g}.${sig}`;

/** The stations' own words for their key, so no seed or other use of the vault's key shares it. */
const STATION_WORDS = 'dfo station vouchers';
/** `text` signed with the stations' key, in hex, or null with no vault key. @param {unknown} vault @param {string} text */
const signed = (vault, text) => vaultSigned(vault, STATION_WORDS, text);

/** The voucher's signature for work `w` of character `ci` at station `f`, fee `g`. @param {unknown} vault
 *  @param {string} ci @param {string} w @param {string} f @param {number} g */
export const voucherSig = (vault, ci, w, f, g) => signed(vault, `voucher:${ci}:${w}:${f}:${g}`);
/** The service's signed refusal of work `w` of character `ci`. @param {unknown} vault @param {string} ci @param {string} w */
export const refusalSig = (vault, ci, w) => signed(vault, `refused:${ci}:${w}`);

/** Voucher `v`'s parts when its signature is the home's for character `ci`, else null. @param {unknown} vault
 *  @param {string} ci @param {unknown} v */
export async function voucherTrue(vault, ci, v) {
  const p = voucherParts(v);
  if (!p) return null;
  const want = await voucherSig(vault, ci, p.w, p.f, p.g);
  return want && sameSig(want, p.sig) ? p : null;
}
/** Whether `sig` is the service's refusal of work `w` of character `ci`. @param {unknown} vault @param {string} ci
 *  @param {string} w @param {unknown} sig */
export async function refusalTrue(vault, ci, w, sig) {
  if (typeof sig !== 'string' || !STATION_SIG_RE.test(sig)) return false;
  const want = await refusalSig(vault, ci, w);
  return !!want && sameSig(want, sig);
}
