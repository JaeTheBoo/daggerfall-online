// Every *.VID through src/formats/vidFile.js, played block by block to the end: header, palette, and a trace of every
// block (type, audio length, frame delay) with the frame buffer hashed at every 8th video block read and at the end. A block that failed (the reader parks on it)
// is traced but not hashed.
import { VidFile, VID_BLOCK_TYPES as T } from '../../../src/formats/vidFile.js';
import { fnv, readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

/** A reader parked on a block it cannot read never reaches EndOfFile: stop after this many calls. */
export const VID_MAX_BLOCKS = 20000;
const VIDEO = new Set([T.Video_StartFrame, T.Video_IncrementalFrame, T.Video_IncrementalRowOffsetFrame]);

export function play(bytes) {
  const v = new VidFile();
  try {
    if (!v.open(bytes)) return { opened: false };
  } catch {
    return { error: 'open' };
  }
  const trace = [];
  let video = 0;
  let calls = 0;
  let error = null;
  while (!v.endOfFile && calls < VID_MAX_BLOCKS) {
    calls++;
    const before = v.currentBlock;
    try {
      v.readNextBlock();
    } catch {
      error = 'block';
      break;
    }
    const advanced = v.currentBlock !== before;
    let line = `${v.lastBlockType}:${v.currentBlock}:${v.audioBuffer?.length ?? -1}:${v.frameDelay}:${v.lastDelay}`;
    if (advanced && VIDEO.has(v.lastBlockType) && video++ % 8 === 0) line += ':' + fnv(v.frameBuffer);
    trace.push(line);
  }
  return {
    header: v.header,
    palette: fnv(v.palette),
    calls,
    error,
    endOfFile: v.endOfFile,
    streamPosition: v.streamPosition,
    video,
    last: fnv(v.frameBuffer),
    trace: fnv(new TextEncoder().encode(trace.join('\n'))),
  };
}

export default function (arena2) {
  const out = {};
  for (const name of names(arena2, /\.VID$/i)) out[name] = play(readArena2(arena2, name));
  // Cut short: the tail block fails to read and the reader parks on it, or the type byte runs out and throws.
  const anim = readArena2(arena2, 'ANIM0001.VID');
  for (const n of [0, 2, 20, 900, anim.length >> 1]) out[`ANIM0001.VID@${n}`] = play(anim.subarray(0, n));
  return out;
}
