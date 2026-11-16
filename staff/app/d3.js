// D3, from the copy this repository carries (vendor/d3: the official package's own built file, its licence beside
// it). The file hangs D3 on the page's global where it is read as a plain script and answers it as a module's
// export where a bundler wraps it, so both are looked at. Nothing is fetched from another site.
import * as carried from '../../vendor/d3/d3.min.js';

/** @type {any} */
const d3 = globalThis.d3 ?? /** @type {any} */ (carried).default ?? carried;
export default d3;
