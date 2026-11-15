// The parts the dungeon engine runs, in the order it builds them. A part is a factory `(engine) => part`; the engine
// calls each part's doors it answers (frame, drawPass, press, contents, snapshot, restore, memory, applyMemory,
// respawnHeld, wakeSpot, destroy). The heart marks its guardian before the director reads who may walk.
import { trapsPart } from './trapsPart.js';
import { landmarksPart } from './landmarksPart.js';
import { heartPart } from './heartPart.js';
import { directorPart } from './directorPart.js';
import { lastFirePart } from './lastFirePart.js';
import { moodsPart } from './moodsPart.js';
import { dressingPart } from './dressingPart.js';

export const DUNGEON_ENGINE_PARTS = Object.freeze([landmarksPart, trapsPart, moodsPart, dressingPart, heartPart, directorPart, lastFirePart]);
