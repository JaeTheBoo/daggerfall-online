// @ts-check
// THE RECORDED CLIPS (vendor/cc0-sounds): each clip a sound mod asks for by name, cut from a public-domain recording
// the owner chose by ear (tools/ownSounds/build.py). On disk each peaks at -1 dBFS; the mod's own law sets its level
// once it is decoded (audio/synth/clips.js, systems/windfall/windfallClips.js, csaSynth/csaClips.js).
import CLIPS from '../../vendor/cc0-sounds/clips.json' with { type: 'json' };
import { crush, filterAll } from './synth/dsp.js';

/** @typedef {{ file: string, rate: number, samples: number, sources: string[] }} RecordedClip */

const IN_BROWSER = typeof window !== 'undefined';
// Vite's glob door, as the vendored packs': each file a URL the build emits beside the bundle. Node sees none.
const URLS = IN_BROWSER
  ? // @ts-ignore - Vite rewrites this literal call at build; a cast would hide it from Vite
    import.meta.glob('../../vendor/cc0-sounds/clips/*/*.{mp3,wav}', { eager: true, query: '?url', import: 'default' })
  : {};

/** The clips by `<mod>/<name>` (if, ba, wind, csa) and the packs they were cut from. */
export const RECORDED = /** @type {{ clips: Record<string, RecordedClip>, packs: Record<string, { name: string, page: string, licence: string }> }} */ (CLIPS);

/** A clip's record; null for a name none was cut for. @param {string} mod @param {string} name */
export const recordedClipOf = (mod, name) => RECORDED.clips[`${mod}/${name}`] ?? null;

/** The retro quality: under 7 kHz and held to 8 bits, as Daggerfall's own sounds are. */
export const RETRO = Object.freeze({ rate: 22050, lowpassHz: 7000, bits: 8 });

/**
 * An MP3 decoder may leave the encoder's lead-in ahead of a one-shot: the silence before its onset (a sample over a
 * three-hundredth of its peak), trimmed to a millisecond before it, at most `maxSeconds`.
 * @param {Float32Array} samples @param {number} rate
 */
export function trimLead(samples, rate, maxSeconds = 0.08) {
  let peak = 0;
  for (let i = 0; i < samples.length; i++) peak = Math.max(peak, Math.abs(samples[i]));
  const floor = peak * 0.003,
    limit = Math.min(samples.length, Math.round(maxSeconds * rate));
  let i = 0;
  while (i < limit && Math.abs(samples[i]) <= floor) i++;
  return i < limit ? samples.subarray(Math.max(0, i - Math.round(rate / 1000))) : samples;
}

/** `samples` exactly `n` long: cut, or padded with silence. @param {Float32Array} samples @param {number} n */
export function toLength(samples, n) {
  if (samples.length === n) return samples;
  const out = new Float32Array(n);
  out.set(samples.subarray(0, Math.min(n, samples.length)));
  return out;
}

/** A clip at the retro quality, decoded at its rate: under 7 kHz, 8 bits. @param {Float32Array} samples */
export function retro(samples) {
  const buf = Float64Array.from(samples);
  filterAll(buf, RETRO.rate, [['lowpass', RETRO.lowpassHz, 0.707]]);
  crush(buf, RETRO.bits);
  return Float32Array.from(buf);
}

/** The bytes decoded, mono, at `rate` (the browser resamples). @param {ArrayBuffer} bytes @param {number} rate */
async function decode(bytes, rate) {
  const Ctor = globalThis.OfflineAudioContext ?? /** @type {any} */ (globalThis).webkitOfflineAudioContext;
  const ctx = new Ctor(1, 1, rate);
  const buf = await ctx.decodeAudioData(bytes);
  if (buf.numberOfChannels === 1) return Float32Array.from(buf.getChannelData(0));
  const out = new Float32Array(buf.length);
  for (let channel = 0; channel < buf.numberOfChannels; channel++) {
    const channelData = buf.getChannelData(channel);
    for (let i = 0; i < out.length; i++) out[i] += channelData[i] / buf.numberOfChannels;
  }
  return out;
}

/**
 * A recorded clip's samples: fetched and decoded at `rate` (its own by default); a one-shot's lead-in trimmed. Null
 * where none was cut for the name or it cannot be had (no browser, a failed fetch).
 * @param {string} mod @param {string} name @param {{ rate?: number, oneShot?: boolean }} [o]
 * @returns {Promise<{ samples: Float32Array, rate: number } | null>}
 */
export async function recordedClip(mod, name, { rate, oneShot = true } = {}) {
  const rec = recordedClipOf(mod, name);
  const url = rec && /** @type {Record<string, string>} */ (URLS)[`../../vendor/cc0-sounds/${rec.file}`];
  if (!rec || !url) return null;
  try {
    const res = await fetch(url);
    if (!res.ok) return null;
    const at = rate ?? rec.rate;
    const samples = await decode(await res.arrayBuffer(), at);
    return { samples: oneShot ? trimLead(samples, at) : samples, rate: at };
  } catch {
    return null;
  }
}
