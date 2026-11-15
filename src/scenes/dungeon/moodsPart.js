// The moods part of the dungeon engine: hangs each of the layout's lights its hue (systems/dungeon/moodLaw.js) while
// the row is on, and tones the dungeon's ambient. The hosts colour a light by its `moodHue` (moodColor); a light the
// layout did not hang - a campfire a player made, a spell's glow - carries none and keeps the host's colour.
import { isEnhanced } from '../../systems/uiSkin.js';
import { getPref } from '../../systems/uiPrefs.js';
import { madeLevelOf } from '../../systems/madeLevel.js';
import { isArenaFloor } from '../../world/arena/arenaFloor.js';
import { isPalaceLayout } from '../../world/dungeon/dungeonFires.js';
import { MOOD_PREF, moodHues, moodAmbient, typeHue } from '../../systems/dungeon/moodLaw.js';

/** Does this dungeon take a mood? Not a palace (its halls are lit as DFU lights them), a made level or the arena. */
export function moodStands(location, blocks) {
  return madeLevelOf(location) == null && !isArenaFloor(location) && !isPalaceLayout(blocks);
}

/** The engine part, or null where the dungeon has no lights or takes no mood. */
export function moodsPart(engine) {
  const { api, location, blocks } = engine.ctx;
  if (!Array.isArray(api?.lights) || !moodStands(location, blocks)) return null;
  const on = () => isEnhanced() && getPref(MOOD_PREF) !== false;   // a look, this screen's own
  const type = engine.plan?.type ?? location?.mapTableData?.dungeonType;
  const hued = new Map();
  const hues = moodHues(api.lights, api.iilLightFlats, type);
  api.lights.forEach((light, i) => hued.set(light, hues[i]));
  const tone = typeHue(type);
  let applied = false;
  const hang = (want) => {
    for (const [light, hue] of hued) light.moodHue = want ? hue : null;
    applied = want;
  };
  return {
    name: 'moods',
    frame() {
      if (on() !== applied) hang(!applied);
    },
    ambient: (rgb) => (applied && rgb ? moodAmbient(rgb, tone) : rgb),
    /** For a test: each light's hue, by the layout's order. */
    state: () => ({ applied, hues }),
    destroy() {
      hang(false);
    },
  };
}
