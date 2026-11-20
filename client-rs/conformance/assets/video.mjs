// Playback pacing: every *.VID through src/ui/videoPlayer.js's VideoPlayer and every *.FLC/*.CEL through
// src/ui/flcPlayer.js's FlcPlayer, driven by a 60 Hz host clock. For a VID it traces, step by step, which block was
// read, the next event time, each audio clip scheduled (start time, length, every 8th one hashed) and each frame
// uploaded (every 8th one hashed). For an FLC it traces each tick that shows a new frame and the tick the animation
// ends. crates/dfo-video/tests/video.rs replays the same clock through the Rust players.
import { VideoPlayer } from '../../../src/ui/videoPlayer.js';
import { FlcPlayer } from '../../../src/ui/flcPlayer.js';
import { FlcFile } from '../../../src/formats/flcFile.js';
import { fnv, readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

/** Host steps per second, and the most a run may take (a reader parked on a bad block never ends). */
export const STEP_HZ = 60;
export const MAX_STEPS = 20000;
export const FLC_LOOP_TICKS = 600;

export function playVid(bytes) {
  let t = 0;
  const clips = [];
  const ctx = {
    destination: {},
    createBuffer: (_ch, len, rate) => {
      const data = new Float32Array(len);
      return { len, rate, getChannelData: () => data, data };
    },
    createGain: () => ({ gain: { value: 0 }, connect: (d) => d }),
    createBufferSource() {
      const s = { buffer: null, connect: (g) => g, start: (when) => clips.push({ when, buffer: s.buffer }) };
      return s;
    },
  };
  let uploads = 0;
  let lastHash = null;
  const renderer = {
    releaseTexture() {},
    uploadTexture(_ns, _key, { width, height, colors }) {
      lastHash = uploads++ % 8 === 0 ? fnv(colors) : null;
      return { width, height };
    },
  };
  const p = new VideoPlayer({ renderer, now: () => t, audioContext: () => ctx, soundVolume: 0.5 });
  if (!p.play(bytes)) return { opened: false };
  const trace = [];
  let step = 0;
  let error = null;
  for (; step < MAX_STEPS; step++) {
    t = step / STEP_HZ;
    const before = { pos: p.vidFile.streamPosition, clips: clips.length, uploads, eof: p.endOfFile };
    try {
      p.update();
    } catch {
      error = 'block';
      break;
    }
    const v = p.vidFile;
    if (v.streamPosition !== before.pos || clips.length !== before.clips || uploads !== before.uploads || v.endOfFile !== before.eof) {
      let line = `${step}:${v.currentBlock}:${v.lastBlockType}:${p._nextEventTime}`;
      if (clips.length !== before.clips) {
        const c = clips[clips.length - 1];
        line += `|c${c.when}:${c.buffer.len}:${c.buffer.rate}`;
        if ((clips.length - 1) % 8 === 0) line += ':' + fnv(c.buffer.data);
      }
      if (uploads !== before.uploads) line += `|u${uploads}` + (lastHash ? ':' + lastHash : '');
      trace.push(line);
    }
    if (p.shouldClose(false, true, false)) break;
  }
  return { steps: step, error, clips: clips.length, uploads, endOfFile: p.endOfFile, lines: trace.length, trace: fnv(new TextEncoder().encode(trace.join('\n'))), head: trace.slice(0, 12) };
}

function playFlc(flc, loop, maxTicks) {
  let ended = -1;
  const p = new FlcPlayer(flc, { loop, onAnimEnd: () => {} });
  if (!p.start()) return { started: false };
  const trace = [];
  let prev = null;
  let tick = 0;
  for (; tick < maxTicks; tick++) {
    try {
      p.tick(1 / STEP_HZ);
    } catch {
      trace.push(`${tick}:error`);
      break;
    }
    if (p.frame !== prev) {
      prev = p.frame;
      trace.push(`${tick}:${flc.currentFrame}:${fnv(p.frame.colors)}`);
    }
    if (!p.playing) {
      ended = tick;
      break;
    }
  }
  return { ended, ticks: tick, lines: trace.length, trace: fnv(new TextEncoder().encode(trace.join('\n'))), head: trace.slice(0, 6) };
}

export default function (arena2) {
  const out = {};
  for (const name of names(arena2, /\.VID$/i)) out[name] = playVid(readArena2(arena2, name));
  const anim = readArena2(arena2, 'ANIM0001.VID');
  for (const n of [0, 786, 900, anim.length >> 1]) out[`ANIM0001.VID@${n}`] = playVid(anim.subarray(0, n));
  const warn = console.warn;
  console.warn = () => {};
  try {
    for (const name of names(arena2, /\.(FLC|CEL)$/i)) {
      const load = () => {
        const f = new FlcFile();
        f.load(readArena2(arena2, name), name);
        return f;
      };
      try {
        out[name] = { once: playFlc(load(), false, MAX_STEPS), looped: playFlc(load(), true, FLC_LOOP_TICKS) };
      } catch {
        out[name] = { error: true };
      }
    }
  } finally {
    console.warn = warn;
  }
  return out;
}
