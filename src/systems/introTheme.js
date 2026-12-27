// @ts-check
// The main theme: the recording the front door plays, looped, from the moment the menu opens until a game is chosen.
// A browser plays nothing before the player's first press, and Chromium hears a resume only from inside one, so the
// front door calls `unlock` at once and again in the first press. The desktop app needs no press and plays at once.
import { trackGain } from './song/songPlayer.js';
import { onSettingChange } from './settings/settings.js';

/** The recording. */
export const THEME_URL = new URL('../assets/intro/theme.mp3', import.meta.url).href;
/** The theme's share of the player's Music Volume. */
export const THEME_GAIN = 0.82;
/** How long the recording may take to arrive and decode before the menu goes on in silence (milliseconds). */
export const THEME_LOAD_TIMEOUT_MS = 15000;
/** How long a change of Music Volume takes to reach the theme (seconds): a dragged slider glides, never clicks. */
const VOLUME_GLIDE_SECONDS = 0.12;
/** How far ahead the first note is scheduled (seconds), so it never starts halfway through a render quantum. */
const START_LEAD_SECONDS = 0.06;

/** The page's own audio context, or null where Web Audio is missing. */
function makeThemeContext() {
  const Context = globalThis.AudioContext ?? globalThis.webkitAudioContext;
  return Context ? new Context({ latencyHint: 'interactive' }) : null;
}

/** One playing of the main theme: its context, its decoded recording and its single looping source. */
export class MainTheme {
  /**
   * @param {object} [seams] the tests' stand-ins; the game passes only `fetcher`
   * @param {() => AudioContext | null} [seams.makeContext] the audio context to play on
   * @param {(url: string, init?: RequestInit) => Promise<Response>} [seams.fetcher] how the recording is fetched
   * @param {() => number} [seams.readVolume] the player's Music Volume, 0 to 1
   * @param {(listener: (section: string, key: string) => void) => () => void} [seams.subscribe] settings changes
   */
  constructor({
    makeContext = makeThemeContext,
    fetcher = globalThis.fetch?.bind(globalThis),
    readVolume = trackGain,
    subscribe = onSettingChange,
  } = {}) {
    this.makeContext = makeContext;
    this.fetcher = fetcher;
    this.readVolume = readVolume;
    this.subscribe = subscribe;
    /** @type {AudioContext | null} */
    this.context = null;
    /** @type {AudioBufferSourceNode | null} */
    this.source = null;
    /** @type {GainNode | null} */
    this.gain = null;
    /** @type {AudioBuffer | null} */
    this.buffer = null;
    /** @type {Promise<boolean> | null} */
    this.loading = null;
    /** @type {(() => void) | null} */
    this.unsubscribe = null;
    this.disposed = false;
    this.abort = new globalThis.AbortController();
    /** @type {ReturnType<typeof setTimeout> | null} */
    this.loadTimer = null;
  }

  /**
   * Fetch and decode the recording, once. Answers whether it is ready to play; never rejects.
   * @returns {Promise<boolean>}
   */
  prepare() {
    this.loading ??= this.load();
    return this.loading;
  }

  /** @returns {Promise<boolean>} */
  async load() {
    try {
      this.context = this.makeContext();
      if (!this.context) throw new Error('Web Audio is unavailable');
      this.gain = this.context.createGain();
      this.gain.gain.value = this.targetLevel();
      this.gain.connect(this.context.destination);
      this.unsubscribe = this.subscribe((section, key) => {
        if (section === 'Controls' && key === 'MusicVolume') this.followVolume();
      });
      // fetch and decode are bounded together: aborting the fetch cannot stop a decoder that never settles
      const timedOut = new Promise((_, reject) => {
        this.loadTimer = setTimeout(() => {
          this.abort.abort();
          reject(new Error('Theme loading timed out'));
        }, THEME_LOAD_TIMEOUT_MS);
      });
      const buffer = await Promise.race([this.fetchAndDecode(this.context), timedOut]);
      if (this.disposed) return false;
      this.buffer = buffer;
      return true;
    } catch (error) {
      if (!this.disposed) console.warn('[theme] music unavailable:', error.message);
      return false;
    } finally {
      clearTimeout(this.loadTimer);
      this.loadTimer = null;
    }
  }

  /**
   * @param {AudioContext} context
   * @returns {Promise<AudioBuffer | null>}
   */
  async fetchAndDecode(context) {
    const response = await this.fetcher(THEME_URL, { signal: this.abort.signal });
    if (!response.ok) throw new Error(`Theme request failed (${response.status})`);
    const bytes = await response.arrayBuffer();
    if (this.disposed) return null;
    return context.decodeAudioData(bytes);
  }

  /**
   * Ask the browser to let the theme sound. Answers whether the context runs. Call it from inside a press: a browser
   * that refuses sound before one keeps the promise waiting until a later call from a press lets it run.
   * @returns {Promise<boolean>}
   */
  unlock() {
    if (this.disposed) return Promise.resolve(false);
    void this.prepare();
    try {
      return Promise.resolve(this.context?.resume())
        .then(() => this.context?.state === 'running')
        .catch(() => false);
    } catch {
      return Promise.resolve(false);
    }
  }

  /**
   * Start the loop, once. Answers whether it plays.
   * @returns {boolean}
   */
  start() {
    if (this.disposed || !this.buffer || this.context?.state !== 'running') return false;
    if (this.source) return true;
    const source = this.context.createBufferSource();
    source.buffer = this.buffer;
    source.loop = true;
    source.connect(this.gain);
    this.source = source;
    source.start(this.context.currentTime + START_LEAD_SECONDS);
    return true;
  }

  /** The gain the theme plays at: its share of the player's Music Volume, a muted player's nothing. */
  targetLevel() {
    return THEME_GAIN * Math.max(0, Math.min(1, this.readVolume()));
  }

  /** Glide to the player's new Music Volume. */
  followVolume() {
    if (!this.gain || this.disposed) return;
    const param = this.gain.gain;
    const now = this.context.currentTime;
    if (param.cancelAndHoldAtTime) param.cancelAndHoldAtTime(now);
    else {
      const held = param.value;
      param.cancelScheduledValues(now);
      param.setValueAtTime(held, now);
    }
    param.linearRampToValueAtTime(this.targetLevel(), now + VOLUME_GLIDE_SECONDS);
  }

  /** Hold the theme while the page is hidden; `unlock` resumes it. */
  async pause() {
    if (this.context?.state === 'running') await this.context.suspend();
  }

  /** Release the graph, the decoded recording, the timer, the fetch and the settings listener. */
  async dispose() {
    if (this.disposed) return;
    this.disposed = true;
    this.abort.abort();
    clearTimeout(this.loadTimer);
    this.unsubscribe?.();
    this.unsubscribe = null;
    const source = this.source;
    this.source = null;
    try {
      source?.stop();
    } catch {
      /* a source can already have ended */
    }
    source?.disconnect();
    this.gain?.disconnect();
    this.buffer = null;
    this.gain = null;
    const context = this.context;
    this.context = null;
    try {
      await context?.close();
    } catch {
      /* already closed */
    }
  }
}
