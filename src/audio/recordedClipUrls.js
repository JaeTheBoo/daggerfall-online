// Vite's glob door, as the vendored packs': each recorded clip a URL the build emits beside the bundle. Node sees none.
// Apart from recordedClips.js, which is type-checked: Vite rewrites only the literal call, and a cast round
// import.meta would hide it from the build.
const IN_BROWSER = typeof window !== 'undefined';

/** The clips' URLs, keyed by their path from this folder. */
export const RECORDED_CLIP_URLS = IN_BROWSER
  ? import.meta.glob('../../vendor/cc0-sounds/clips/*/*.{mp3,wav}', { eager: true, query: '?url', import: 'default' })
  : {};
