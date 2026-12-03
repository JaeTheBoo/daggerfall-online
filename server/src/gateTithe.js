// @ts-check
// A Tithe-Imp's tithe, receipted as it is said: each `tithe` word to one who struck the Imp (net/gate/gateBrain.js
// payTithe) carries the relay's signed receipt (`r`, net/gate/titheReceipt.js), so the character home rolls the tithe
// on the game server from the relay's seed, never from the page's word. The fight is kept before this is said.
import { mintTitheReceipt, TITHE_RECEIPT_LV_MAX } from '../../src/net/gate/titheReceipt.js';

/**
 * `frames` with each tithe word to one fighter given its receipt; the frames as they were when none is a tithe.
 * @param {any[]} frames @param {any} f the fight @param {() => Promise<CryptoKey | null>} keyOf @param {number} now wall ms
 * @returns {Promise<any[]>}
 */
export async function titheReceipted(frames, f, keyOf, now) {
  if (!frames.some((fr) => fr?.k === 'tithe' && fr.to != null)) return frames;
  const key = await keyOf();
  const nowS = Math.floor(now / 1000);
  return Promise.all(frames.map(async (fr) => {
    if (fr?.k !== 'tithe' || fr.to == null) return fr;
    const lv = f?.players?.[fr.to]?.lv;
    const l = Number.isSafeInteger(lv) && lv >= 1 ? Math.min(lv, TITHE_RECEIPT_LV_MAX) : 1;
    try {
      return { ...fr, r: await mintTitheReceipt({ d: f.day, s: fr.to, c: fr.c, l }, key, { subtle: crypto.subtle, nowS }) };
    } catch (e) {
      console.warn('[gate] tithe receipt refused', /** @type {any} */ (e)?.message ?? e);
      return fr;
    }
  }));
}
