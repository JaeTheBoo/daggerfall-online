// @ts-check
// The Overworld's marks (src/scenes/travelViewMarks.js) over a host with nothing on it, for a test to add its own.
import { createTravelViewMarks } from '../src/scenes/travelViewMarks.js';

const none = () => [];
const never = () => false;
const nothing = () => null;

/**
 * The marks module over an empty Overworld, with `over` in place of the host's own. `kept` lists each mark's point as
 * the module asked for it: its world x and z, its lift and what holds it.
 * @param {Record<string, any>} [over]
 */
export function travelMarksHost(over = {}) {
  const kept = /** @type {any[]} */ ([]);
  const host = {
    TV_PLACE_LIFT: 12,
    _bandChase: new Map(),
    _bandSpent: new Set(),
    _hiddenPeers: new Set(),
    _lodesSensed: new Set(),
    _peerMapPoses: new Map(),
    _townOfMapId: new Map(),
    _tvBountyHold: new Map(),
    _tvLodeHold: new Map(),
    _tvPartyHold: new Map(),
    _tvVendorHold: {},
    _tvWaypointHold: new Map(),
    _veils: new Set(),
    _wildStrangerIds: new Set(),
    bandMake: nothing,
    bandNowMs: () => 0,
    bandPlace: () => ({ x: 0, z: 0 }),
    cam: { pos: [0, 0, 0] },
    carriageTown: never,
    csaOn: never,
    exteriorFoes: { foes: [] },
    livingHideoutsHostOf: () => ({ marks: none }),
    lodeSense: never,
    lodeWords: {},
    motherlodeBook: { sensedAll: none },
    myGuildTag: nothing,
    params: new URLSearchParams(),
    player: { pos: [0, 0, 0] },
    playerTravelPixel: () => ({ x: 0, y: 0 }),
    questPixel: nothing,
    seaRaidPeerChase: nothing,
    state: { worldCoords: () => ({ x: 0, z: 0 }) },
    townEcon: { tipFnAt: nothing },
    travelViewBands: none,
    travelViewCamps: none,
    travelViewDungeons: none,
    travelViewFarPlaces: none,
    travelViewPlaces: none,
    travelViewRaiders: none,
    travellerBook: { live: none },
    tvPlaceRect: nothing,
    tvPlaceSummary: nothing,
    tvRaid: { chase: new Map(), spent: new Set() },
    tvSceneKept: (/** @type {any} */ holder, /** @type {number} */ x, /** @type {number} */ z, /** @type {number} */ lift) => {
      kept.push([x, z, lift, holder]);
      return [x, lift, z];
    },
    tvTrip: {},
    tvTripLive: never,
    walkMode: true,
    wildCampKeys: () => new Set(),
    wildHidesPlayer: never,
    ...over,
  };
  return { kept, ...createTravelViewMarks(/** @type {any} */ (host)) };
}
