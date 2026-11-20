// MIDI.BSA through src/formats/hmiFile.js: every song's header fields and timing, every track's layout, and a hash of
// each track's and each song's decoded event stream. An event hashes as one text line (eventLine; the Rust test writes
// the same line), so the order, the ticks and every field are covered.
import { MidiBsaFile } from '../../../src/formats/hmiFile.js';
import { fnv, readArena2 } from './_util.mjs';

const hex = (b) => Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');

/** One event as text: tick, type, channel ("-" for none), then the type's own fields, then the track. */
export function eventLine(e) {
  const ch = e.channel === null ? '-' : e.channel;
  let f;
  switch (e.type) {
    case 'noteOn': f = `${e.note} ${e.velocity} ${e.duration}`; break;
    case 'noteOff': f = `${e.note} ${e.velocity}`; break;
    case 'polyPressure': f = `${e.note} ${e.pressure}`; break;
    case 'controller': f = `${e.controller} ${e.value}`; break;
    case 'programChange': f = `${e.program}`; break;
    case 'channelPressure': f = `${e.pressure}`; break;
    case 'pitchBend': f = `${e.value}`; break;
    case 'meta': f = `${e.metaType} ${hex(e.data)}`; break;
    case 'hmi': f = `${e.subtype} ${hex(e.data)}`; break;
    case 'sysEx': f = `${e.status} ${hex(e.data)}`; break;
    default: throw new Error(`unknown event ${e.type}`);
  }
  return `${e.tick} ${e.type} ${ch} ${f} ${e.track}\n`;
}

const hashEvents = (events) => fnv(new TextEncoder().encode(events.map(eventLine).join('')));

export default function (arena2) {
  const bsa = new MidiBsaFile();
  if (!bsa.load(readArena2(arena2, MidiBsaFile.filename))) throw new Error('MIDI.BSA did not load');
  const songs = [];
  for (let i = 0; i < bsa.count; i++) {
    const s = bsa.getSong(i);
    songs.push({
      name: bsa.getSongName(i),
      headerResolution: s.headerResolution,
      beatsPerMinute: s.beatsPerMinute,
      trackCount: s.trackCount,
      durationTicks: s.durationTicks,
      secondsPerTick: s.secondsPerTick,
      microsecondsPerQuarterNote: s.microsecondsPerQuarterNote,
      sourceName: s.sourceName,
      eventCount: s.events.length,
      events: hashEvents(s.events),
      tracks: s.tracks.map((t) => ({
        channel: t.channel,
        byteOffset: t.byteOffset,
        byteLength: t.byteLength,
        dataOffset: t.dataOffset,
        headerEventCount: t.headerEventCount,
        header: fnv(t.header),
        prologue: fnv(t.prologue),
        streamEventCount: t.streamEventCount,
        endTick: t.endTick,
        eventCount: t.events.length,
        events: hashEvents(t.events),
      })),
    });
  }
  return { count: bsa.count, songs };
}
