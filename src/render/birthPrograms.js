// @ts-check
// The renderer's constructor builds its first programs - the classic world set and the water's - and reads each link
// at once: on a cold cache the page's thread was held for their compile before anything had been drawn. This starts
// them on the canvas's own context before the renderer is made and asks the driver each turn whether they are done,
// never waiting on it; the constructor then takes each one, built. Where the driver cannot be asked nothing is started,
// and the constructor builds as it always did.
import { parallelCompile, startPrograms, startedDone } from './glProgram.js';
import { birthPrograms, CONTEXT_ATTRIBUTES } from './renderer.js';

/** The longest the page waits for the first programs before the renderer is made whatever the driver says. */
export const BIRTH_WAIT_MS = 30_000;
/** A turn of the wait: short, so the renderer is made within a frame or two of the last program. */
const turn = () => new Promise((resolve) => /** @type {any} */ (setTimeout(resolve, 20)).unref?.());

/**
 * The renderer's first programs started on `canvas`'s context and built: resolves true once the driver has finished
 * them, or BIRTH_WAIT_MS has passed, or the context is lost; false at once where there is no context or no way to ask.
 * @param {{ getContext: (id: string, attributes?: object) => any }} canvas
 * @param {() => Promise<unknown>} [wait] @param {() => number} [clock] @returns {Promise<boolean>}
 */
export async function birthProgramsBuilt(canvas, wait = turn, clock = () => globalThis.performance?.now?.() ?? 0) {
  const gl = canvas.getContext('webgl2', CONTEXT_ATTRIBUTES);
  if (!gl || !parallelCompile(gl)) return false;
  const programs = /** @type {Array<[string, string]>} */ (birthPrograms());
  startPrograms(gl, programs);
  for (const from = clock(); !startedDone(gl, programs) && clock() - from < BIRTH_WAIT_MS;) await wait();
  return true;
}
