// The film's heavy half, off the page's thread: the Imperial City (its landmarks' meshes, its streets, its trees, its
// ground - introCity.js) and then the continent's field (introTamriel.js, on the player's kept trace where there is
// one), each posted the moment it is built, its arrays transferred. The city is the film's first frame and comes first; the continent is not wanted until the ascent. Pure
// modules only - a worker has no DOM.
//
// Message in: {t: 'build'}. Messages out: {t: 'city', city}, {t: 'field', field}, or {t: 'error', message}.
import { loadIntroCity, introCityTransfers } from './introCity.js';
import { buildTamrielField } from './introTamriel.js';
import { latestTrace } from '../../world/tamriel/tamrielBootCache.js';

globalThis.onmessage = async (event) => {
  if (event.data?.t !== 'build') return;
  try {
    // the player's own trace of the map, kept by the last game played here - none on a first visit
    const trace = latestTrace().catch(() => null);
    const city = await loadIntroCity();
    globalThis.postMessage({ t: 'city', city }, introCityTransfers(city));
    const field = buildTamrielField({ trace: await trace });
    globalThis.postMessage({ t: 'field', field }, [field.rgba.buffer, field.border.buffer, field.province.buffer]);
  } catch (error) {
    globalThis.postMessage({ t: 'error', message: String(error?.message ?? error) });
  }
};
