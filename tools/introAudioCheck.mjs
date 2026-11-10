// Decode the ACTUAL shipped recordings and measure their onsets, independently of
// the cue sheet. No mux correction is allowed to manufacture a passing result.
// Both recordings are measured: the Ogg master and the MP3 a browser without
// Vorbis plays. Each landmark must sit within a millisecond of the cue in both.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  TITLE_IMPACT_TIME,
  CLOUD_REVEAL_TIME,
  CREST_TIME,
  DISTRICTS_TIME,
  ASCENT_TIME,
  MAP_TIME,
} from '../src/ui/intro/introCue.js';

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
    ['-v', 'error', '-i', track, '-t', '60', '-ac', '1', '-ar', String(rate), '-f', 'f32le', 'pipe:1'],
    { maxBuffer: 8e6 },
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
  // The recording runs at 113.33 BPM, a bar 2.1177 s. The film is cut on the downbeats of six of its bars, each the
  // peak of the flux inside a window of its bar: bar 7, where the theme enters (the mist breaks); bar 12, the crest;
  // bar 16, the dive; bar 20, the ascent; bar 23, the map's words; and bar 25, the hit after the breath of bar 24,
  // where the logo lands.
  const landmarks = {
    clouds: peakBetween(14.6, 15.05),
    crest: peakBetween(25.18, 25.63),
    districts: peakBetween(33.65, 34.1),
    ascent: peakBetween(42.12, 42.57),
    map: peakBetween(48.47, 48.92),
    title: peakBetween(52.71, 53.16),
  };
  const cue = {
    clouds: CLOUD_REVEAL_TIME,
    crest: CREST_TIME,
    districts: DISTRICTS_TIME,
    ascent: ASCENT_TIME,
    map: MAP_TIME,
    title: TITLE_IMPACT_TIME,
  };
  return {
    file: track.slice(root.length),
    sha256: createHash('sha256').update(readFileSync(track)).digest('hex'),
    ...landmarks,
    errorsMs: Object.fromEntries(Object.entries(cue).map(([k, v]) => [k, (v - landmarks[k].time) * 1000])),
  };
}
const report = {
  method: 'Positive spectral flux; Hann 1024; hop 128; mono 12000 Hz; local mean ±0.5 s; peak centre',
  resolutionMs: (hop / rate) * 1000,
  recordings: tracks.map(measure),
};
console.log(JSON.stringify(report, null, 2));
if (process.argv[2]) writeFileSync(process.argv[2], JSON.stringify(report, null, 2) + '\n');
if (report.recordings.some((r) => Object.values(r.errorsMs).some((e) => Math.abs(e) > 1))) process.exitCode = 1;
