// The region a POLITIC.PAK value names, for a page that reads the file without MapsFile (staff/app/bayLand.js).
// MapsFile.getRegionIndexAt keeps its own copy: the relay bundles mapsFile.js and mapsTables.js, and their bytes
// are its version's, so a map change never touches them. test/staff/continent.test.js holds the two to one answer
// for every value the file can hold.
import { REGION_NAMES } from './mapsTables.js';

/**
 * The region index for a POLITIC.PAK value. High Rock's sea coast (64) is the one value below the +128 band, 105 is a
 * known bad value for the Wrothgarian Mountains, and anything out of range reads as region 0. A province's region
 * past the Bay is in range.
 * @param {number} politicIndex
 */
export function regionOfPolitic(politicIndex) {
  let region = politicIndex === 64 ? 31 : politicIndex - 128;
  if (region === 105) region = 16;
  if (region < 0 || region >= REGION_NAMES.length) region = 0;
  return region;
}
