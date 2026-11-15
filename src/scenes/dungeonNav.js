// The dungeon's navmesh bake, off the frame, on the Enhanced AI's switch. The first is asked once the player's feet are
// known: anchored where they came in (the way in a lair's walk is measured from) and on every layout foe's floor, with
// the doors a foe opens left out of the soup - an unlocked action door, a special or a locked one staying a wall
// (interiorNav.js doorsOutOfSoup, a building's own rule). A door's lock that changes afterwards - the player picks it,
// a key or a spell opens it - changes what a foe may walk through, so the mesh is baked again with the player's feet
// among the anchors, as a building's is. One bake at a time: a change during a bake is baked once it lands. A new mesh
// moves the nav epoch, so every held route is solved again on it. Only the first bake is cached: a later one carries
// this visit's feet and doors, which no later visit asks for.
import { NavClient } from '../ai/nav/navClient.js';
import { floorLanding } from '../player/enterExit.js';
import { getPref } from '../systems/uiPrefs.js';
import { doorsOutOfSoup, soupWord } from './interiorNav.js';

/** s between two reads of which doors a foe may open. */
export const DOOR_CHECK_S = 0.5;

/**
 * The bake's keeper. `nav` the host's record ({ requested, client, chf, world, anchor, settled }); `enemies` the
 * layout's foe records; `actions` the dungeon's action system; `key` the location's cache key; `makeClient` a test's
 * door to the worker.
 */
export function createDungeonNav({ nav, collider, enemies, actions, key, makeClient = () => new NavClient() }) {
  let word = '',
    flying = false,
    again = false,
    checkT = 0,
    feet = null;
  const foeFloors = () => (enemies ?? []).map((e) => floorLanding(collider, [e.x, e.y + 0.2, e.z]));

  function bake(first) {
    if (!nav.client) return;   // the dungeon torn down: its client is gone
    if (flying) {
      again = true;
      return;
    }
    flying = true;
    again = false;
    word = soupWord(actions);
    const anchors = first ? foeFloors() : [...foeFloors(), [feet[0], feet[1], feet[2]]];
    Promise.resolve(nav.client.bake({ collider, anchor: nav.anchor, anchors, exclude: doorsOutOfSoup(actions), key, cache: first }))
      .then((b) => {
        if (!b) return;
        if (!first && nav.world) nav.world.navEpoch++;
        nav.chf = b.chf;
        console.log(`[enhanced-ai] navmesh: ${b.stats.polys} polys, cs ${b.stats.cs}${b.cached ? ', cached' : `, ${b.stats.ms}ms`}`);
      })
      .catch((e) => console.warn('[enhanced-ai] navmesh bake failed - classic motor stands:', e?.message ?? e))
      .finally(() => {
        nav.settled = true;   // the lair's walk waits no longer, landed or failed
        flying = false;
        if (again) bake(false);
      });
  }

  return {
    /** The frame's turn: the first bake once the feet are known, then a bake again when a door's lock has changed. */
    frame(dt, playerFeet) {
      if (!playerFeet || !getPref('enhancedAI')) return;
      feet = playerFeet;
      if (!nav.requested) {
        nav.requested = true;
        nav.anchor = [playerFeet[0], playerFeet[1], playerFeet[2]];
        nav.client = makeClient();
        bake(true);
        return;
      }
      if ((checkT += dt || 0) < DOOR_CHECK_S) return;
      checkT = 0;
      if (nav.client && soupWord(actions) !== word) bake(false);
    },
  };
}
