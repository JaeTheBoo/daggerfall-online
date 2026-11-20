// The name banks as family.js sees them, under the legacy fixture's load hook (legacy.mjs): the real nameHelper.js,
// each draw logged with the DFRandom seed it began on, so the Rust replays the same names in the same order.
import * as real from '../../../src/characters/nameHelper.js';
import { getSeed } from '../../../src/formats/dfRandom.js';

export * from '../../../src/characters/nameHelper.js';

const log = (globalThis.__legacyNames ??= []);
let lastRace = null;
export const getNameBank = (raceKey) => {
  lastRace = raceKey;
  return real.getNameBank(raceKey);
};
export function firstName(bank, gender) {
  const seed = getSeed();
  const out = real.firstName(bank, gender);
  log.push({ fn: 'first', seed, race: lastRace, female: gender === real.GENDERS.Female, out });
  return out;
}
export function surname(bank) {
  const out = real.surname(bank);
  log.push({ fn: 'sur', race: lastRace, out });
  return out;
}
