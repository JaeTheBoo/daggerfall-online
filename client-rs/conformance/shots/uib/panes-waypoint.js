// The waypoint box opened on the map to add one at (300, 150): the next name offered, Personal chosen, a guild's kind
// shut (no guild). The same box is built in dfo-ui-panes' `panes` example.
import { openWaypointMenu } from '/src/ui/waypointMenu.js';
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';

export async function mount() {
  injectEnhancedStyle(document); // the Plus kit the game lays at boot
  try {
    localStorage.clear();
  } catch {
    /* none */
  }
  openWaypointMenu({ x: 300, y: 150, point: { mx: 100, my: 100 }, canKind: { party: true, guild: false } });
  document.activeElement?.blur?.(); // the caret and the selection are the browser's
  await document.fonts?.ready;
}
