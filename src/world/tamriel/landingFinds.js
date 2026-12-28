// @ts-check
// What the page finds on the land as it lands: the lakes and the harbours' water, where each capital stands, the places
// past the Bay and the peaks' lines. Finding them holds a thread for a third of a second, so the worker that loads the
// land finds them (landingWorker.js) and the page adopts them. A page with no worker finds each at its first read.
import { adoptPictureWaters, pictureHarbours, pictureLakes, tamrielTrace } from './tamrielLand.js';
import { adoptPeaksLines, peaksLines } from './tamrielRelief.js';
import { adoptArenaPlaces, arenaPixels, arenaPlaces } from '../arenaPlaces.js';
import { adoptCapitalStands, capitalStands } from '../tamrielCapitals.js';

/** Everything found on the trace and the fit installed on this thread; null with no trace. */
export function landingFinds() {
  const trace = tamrielTrace();
  if (!trace) return null;
  return {
    waters: { harbours: pictureHarbours(trace), lakes: pictureLakes(trace) },
    capitals: capitalStands(),
    places: { model: arenaPlaces(), pixels: arenaPixels() },
    peaks: peaksLines(),
  };
}

/**
 * Take another thread's finds for the trace and the fit installed here, right after they are installed.
 * @param {ReturnType<typeof landingFinds>} finds landingFinds' answer over the same trace and fit
 */
export function adoptLandingFinds(finds) {
  if (!finds) return;
  adoptPictureWaters(finds.waters);
  adoptCapitalStands(finds.capitals);
  adoptArenaPlaces(finds.places);
  adoptPeaksLines(finds.peaks);
}
