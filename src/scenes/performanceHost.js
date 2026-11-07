// @ts-check
// The songs' frame, wired into the world host's music chain, which runs every frame
// of every mode (the street, a building, a dungeon) before the modal return. `performanceFrame`, first, keeps my song to
// its end, plays every part near me (systems/instruments/liveMusic.js) and draws the song's stage (ui/songStage.js);
// `songsHoldMusic`, last, holds the room's own music while a song near me is played. The pose's instrument fields are
// `performancePose`, spread into the pose the host sends. Its state is this module's (HOST-SPLIT).
import { audio } from '../systems/audio.js';
import { music } from '../systems/music.js';
import { hudText } from '../systems/notify.js';
import { t } from '../systems/textManager.js';
import { playerDoor } from '../systems/playerDoor.js';
import { sharedNowMs, setSharedClockWanted } from '../net/sharedClock.js';
import { heldInstrument, currentPerformance, keepPerformance, instrumentPose } from '../systems/instruments/instrumentPlay.js';
import { performanceQuality } from '../systems/instruments/performance.js';
import { liveMusicFrame, joinableSongs, playersSongNear } from '../systems/instruments/liveMusic.js';
import { createSongStage, songBuffWords } from '../ui/songStage.js';

/** @type {ReturnType<typeof createSongStage> | undefined} */
let stage;
let holds = false,
  holding = false,
  asked = false;

export const PERFORMANCE_TEXT = Object.freeze({
  ended: (/** @type {string} */ song, /** @type {number} */ score) => t('song.ended', '{song} is done. Your score: {q}%.', { song, q: score }),
  buff: (/** @type {string} */ song, /** @type {string} */ words) => t('song.buff', '{song} stays with you: {words}.', { song, words }),
});

/**
 * One frame of the songs, first in the music chain so it runs whatever score holds the music. Answers false always
 * (THE MODAL CONTRACT): whether a song holds the music is `songsHoldMusic`'s, last in the chain.
 * @param {{ say?: (s: string) => void, doc?: Document }} [o]
 */
export function performanceFrame({ say = hudText, doc = globalThis.document } = {}) {
  if (!asked) holding = false;   // the chain stopped short of asking: no song held the music last frame
  asked = false;
  try {
    const nowMs = sharedNowMs();
    const ended = keepPerformance(nowMs);
    if (ended) say(PERFORMANCE_TEXT.ended(ended.song.title, Math.round(performanceQuality(ended) * 100)));
    const perf = currentPerformance();
    const kind = heldInstrument()?.kind ?? null;
    const [x, y, z] = audio.listenerPosition();
    holds = liveMusicFrame({
      nowMs,
      mine: perf ? { song: perf.song, part: perf.part, startMs: perf.startMs, quality: performanceQuality(perf) } : null,
      kind,
      listener: { x, y, z },
      entity: playerDoor()?.player?.() ?? null,
      onBuff: (/** @type {any} */ song, /** @type {string} */ key) => say(PERFORMANCE_TEXT.buff(song.title, songBuffWords(key))),
    });
    setSharedClockWanted(!!kind || !!perf || playersSongNear());   // the clock's pings only while music is in play
    if (stage === undefined && (kind || perf)) stage = createSongStage({ doc, now: sharedNowMs });
    stage?.frame({ perf, nowMs, kind, joinable: joinableSongs() });
  } catch (e) {
    holds = false;
    console.warn('[songs] a frame threw', /** @type {any} */ (e)?.message ?? e);
  }
  return false;
}

/** Whether a song near me holds the room's music, last in the chain (no other score holds it): the director's song
 *  faded once as the hold begins, and its own again the frame it ends. A boolean from every exit. */
export function songsHoldMusic(fade = () => music.fadeOut()) {
  asked = true;
  if (holds && !holding) fade();
  holding = holds;
  return holds;
}

/** The pose's instrument fields, spread into the pose the host sends (net/wire.js validPose). */
export const performancePose = () => instrumentPose();

export function _resetPerformanceHostForTests() {
  stage?.dispose();
  stage = undefined;
  holds = holding = asked = false;
}
