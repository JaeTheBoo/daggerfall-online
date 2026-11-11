// Decode the ACTUAL shipped recordings and measure their onsets, independently of
// the cue sheet. No mux correction is allowed to manufacture a passing result.
// Both recordings are measured: the Ogg master and the MP3 a browser without
// Vorbis plays. The cue is the owner's bar grid: each phrase mark and the map's hit
// must have the recording's onset within ONSET_MS after or before it, and the MP3's
// every onset must sit within a millisecond of the Ogg's (one recording, encoded once).
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { TITLE_IMPACT_TIME, THEME_ENTER_TIME, PAN_TIME, ASCENT_TIME, MAP_TIME } from '../src/ui/intro/introCue.js';

/** How far a mark may stand from its onset, ms: a soft attack peaks a little after the bar line it starts on. */
const ONSET_MS = 60;

const root = fileURLToPath(new URL('../', import.meta.url));
const tracks = [`${root}src/assets/intro/theme.ogg`, `${root}src/assets/intro/theme.mp3`];
const rate = 12000,
  size = 1024,
  hop = 128;
function magnitude(samples, start) {
  const real = new Float64Array(size),
    imag = new Float64Array(size);
  for (let i = 0; i < size; i++) real[i] = samples[start + i] * (0.5 - 0.5 * Math.cos((2 * Math.PI * i) / (size - 1)));
  for (let i = 1, j = 0; i < size; i++) {
    let bit = size >> 1;
    for (; j & bit; bit >>= 1) j ^= bit;
    j ^= bit;
    if (i < j) [real[i], real[j]] = [real[j], real[i]];
  }
  for (let n = 2; n <= size; n <<= 1) {
    const angle = (-2 * Math.PI) / n;
    for (let i = 0; i < size; i += n) {
      for (let j = 0; j < n / 2; j++) {
        const a = i + j,
          b = a + n / 2,
          c = Math.cos(angle * j),
          s = Math.sin(angle * j);
        const r = real[b] * c - imag[b] * s,
          v = real[b] * s + imag[b] * c;
        real[b] = real[a] - r;
        imag[b] = imag[a] - v;
        real[a] += r;
        imag[a] += v;
      }
    }
  }
  return real.slice(0, size / 2 + 1).map((r, i) => Math.hypot(r, imag[i]));
}
/** One recording's landmarks: positive spectral flux, normalised by its local mean, the peak inside each bar's window. */
function measure(track) {
  const bytes = execFileSync(
    'ffmpeg',
    ['-v', 'error', '-i', track, '-t', '72', '-ac', '1', '-ar', String(rate), '-f', 'f32le', 'pipe:1'],
    { maxBuffer: 1e7 },
  );
  const pcm = new Float32Array(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  const count = 1 + Math.floor((pcm.length - size) / hop);
  const flux = new Float64Array(count);
  let previous = null;
  for (let i = 0; i < count; i++) {
    const m = magnitude(pcm, i * hop);
    if (previous) for (let k = 0; k < m.length; k++) flux[i] += Math.max(0, m[k] - previous[k]);
    previous = m;
  }
  const radius = Math.floor((0.5 * rate) / hop);
  const normalized = flux.map((f, i) => {
    let sum = 0;
    for (let j = Math.max(0, i - radius); j <= Math.min(flux.length - 1, i + radius); j++) sum += flux[j];
    return f / Math.max(1e-9, sum / (radius * 2 + 1));
  });
  function peakBetween(from, to) {
    let peak = -1;
    for (let i = 0; i < count; i++) {
      const time = (i * hop + size / 2) / rate;
      if (time >= from && time <= to && (peak < 0 || normalized[i] > normalized[peak])) peak = i;
    }
    return { time: (peak * hop + size / 2) / rate, strength: normalized[peak], analysisSample: peak * hop + size / 2 };
  }
  // The recording runs at 113.33 BPM, a bar 16.941 / 8 s. The owner's four marks start bars 9, 17, 25 and 33: the
  // theme's entry (the white flash gone), the pan, the ascent and the logo's landing; the map's words land on bar 30's hit.
  // Each is the peak of the flux inside a window of a fifth of a second round its mark.
  const cue = { flash: THEME_ENTER_TIME, pan: PAN_TIME, ascent: ASCENT_TIME, map: MAP_TIME, title: TITLE_IMPACT_TIME };
  const landmarks = Object.fromEntries(Object.entries(cue).map(([k, v]) => [k, peakBetween(v - 0.1, v + 0.1)]));
  return {
    file: track.slice(root.length),
    sha256: createHash('sha256').update(readFileSync(track)).digest('hex'),
    ...landmarks,
    errorsMs: Object.fromEntries(Object.entries(cue).map(([k, v]) => [k, (v - landmarks[k].time) * 1000])),
  };
}
const recordings = tracks.map(measure);
const [ogg, mp3] = recordings;
const report = {
  method: 'Positive spectral flux; Hann 1024; hop 128; mono 12000 Hz; local mean ±0.5 s; peak centre',
  resolutionMs: (hop / rate) * 1000,
  onsetMs: ONSET_MS,
  recordings,
  mp3AgainstOggMs: Object.fromEntries(Object.keys(ogg.errorsMs).map((k) => [k, (mp3[k].time - ogg[k].time) * 1000])),
};
console.log(JSON.stringify(report, null, 2));
if (process.argv[2]) writeFileSync(process.argv[2], JSON.stringify(report, null, 2) + '\n');
const off = recordings.some((r) => Object.values(r.errorsMs).some((e) => Math.abs(e) > ONSET_MS));
const apart = Object.values(report.mp3AgainstOggMs).some((e) => Math.abs(e) > 1);
if (off || apart) process.exitCode = 1;
