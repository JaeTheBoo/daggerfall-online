// The import graph of a module in this checkout, as a bundler walks it (tools/lib/importGraph.mjs). The relay's
// version hash reads the order it returns.
import { importGraph } from '../tools/lib/importGraph.mjs';

/** Every relative import, depth first, each file once, in the order the imports are written. @param {string} entry */
export const graph = (entry) => importGraph(entry);
