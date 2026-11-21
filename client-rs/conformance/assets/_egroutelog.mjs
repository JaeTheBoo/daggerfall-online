// egRoute.js as egruin.mjs's own egRuin.js sees it: every export the real one's, egRouteAlongAt's answers logged
// ([x, y (null in plan), z, along]) in the order the ruin asked them.
import { egRouteAlongAt as real } from '../../../src/net/eliteGates/egRoute.js';

export * from '../../../src/net/eliteGates/egRoute.js';
export const LOG = [];
export function egRouteAlongAt(spec, x, y, z, road = 0) {
  const v = real(spec, x, y, z, road);
  LOG.push([x, y ?? null, z, v]);
  return v;
}
