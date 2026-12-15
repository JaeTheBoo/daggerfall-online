// @ts-check
// A special foe as its pool draws it: an Unquiet foe or a champion named once, at its first frame, from where it
// stands, then every foe's glow pulsed - an elite's blue, an Unquiet foe's yellow (systems/eliteFoes.js glowsYellow), a
// champion's none. The dungeon's and the street's pools call this for every foe they draw, so a foe is named wherever
// it is first seen. Its seed is its body's (characters/foeBodies.js foeSeed, which rides the wire), so every machine
// that draws one foe draws one name.
import { specialFoeGlow, setBatchEliteGlow } from '../systems/eliteFoes.js';
import { isUnquiet } from '../systems/revenant/unquietMark.js';
import { loreFoeName, regionPlaceName } from '../systems/foeLoreNames.js';
import { foeSeed, bodyRaceOf } from '../characters/foeBodies.js';
import { placeWhere, folkAt, folkKeyOf, folkRace } from '../characters/provinceFolk.js';
import { tamrielBiomeAt } from '../world/tamriel/tamrielBiomes.js';
import { REGION_PEOPLE, isProvinceRegion } from '../formats/mapsTables.js';
import { findFactions } from '../systems/talk/talk.js';
import { FACTION_TYPES } from '../formats/factionFile.js';
import { VAMPIRE_CLANS, vampireClanForFaction } from '../systems/infection.js';

/** A foe named by something else keeps that name: a revenant, its band, a raid's leader or a hunt's mark, a staff
 *  event's boss, a feature's one named foe (a rite's Summoner), a Greater Giant, a fighter on the arena's sand.
 *  @param {any} entity */
const keepsOwnName = (entity) =>
  !!(
    entity.revenant ||
    entity.bandName ||
    entity.raidLeader ||
    entity.staffBoss ||
    entity.properName ||
    entity.wildGiant ||
    entity.bout
  );

/** Whether a foe takes a lore name: one that carries the Unquiet mark (systems/revenant/unquietMark.js isUnquiet) or a
 *  champion (`champion`, its trait's id - systems/champions.js). @param {any} entity */
const takesLoreName = (entity) => isUnquiet(entity) || (typeof entity?.champion === 'string' && entity.champion !== '');

/** The place's name in a title: a land's own past the Bay (the Reach, the Ashlands), else its region's.
 *  @param {{ x: number, y: number, region: number }} place */
function placeName(place) {
  const land = isProvinceRegion(place.region) ? tamrielBiomeAt(Math.floor(place.x), Math.floor(place.y)) : null;
  return land?.name ?? regionPlaceName(place.region);
}
/** The vampire bloodline that holds `region` (FormulaHelper.GetVampireClan: its Province faction's clan, the Lyrezi
 *  where none is named), off the player's faction records. @param {number} region @param {any} playerEntity */
function bloodlineOf(region, playerEntity) {
  const factions = playerEntity?.factionRep?.dict;
  const province = factions && region >= 0 ? findFactions(factions, { type: FACTION_TYPES.Province, region })[0] : null;
  const clan = vampireClanForFaction(province);
  return Object.keys(VAMPIRE_CLANS).find((name) => VAMPIRE_CLANS[/** @type {'Lyrezi'} */ (name)] === clan) ?? null;
}

/**
 * Names an Unquiet foe or a champion from its kind and where it stands: `loreName` the title every surface calls it by
 * (systems/foeTitle.js), `loreGiven` its name alone; both null for one that keeps its own name. Any other foe is left
 * unnamed and asked again next frame, as a copy is whose owner's seed has not come yet: never named apart from it.
 * @param {any} foe a pool's foe: its entity, mobile type, gender and feet @param {any} playerEntity
 */
export function nameLoreFoe(foe, playerEntity) {
  const entity = foe?.entity;
  if (!takesLoreName(entity) || entity.loreName !== undefined) return;
  if (foe._mwWire && foe._mwSeedWire == null) return;
  if (keepsOwnName(entity)) {
    entity.loreName = null;
    entity.loreGiven = null;
    return;
  }
  const seed = foeSeed(foe);
  const place = placeWhere(foe.ai?.feet ?? null) ?? { x: 0, y: 0, region: -1 };
  // past the Bay the province's folk, on the Bay the region's own people
  const people = place.region >= 0 ? folkAt(place.x, place.y, place.region) : null;
  const placeRace = people ? folkRace(people, seed) : (REGION_PEOPLE[place.region] ?? null);
  const name = loreFoeName({
    mobileType: foe.mobileType,
    female: foe.gender === 'female',
    seed,
    region: place.region,
    place: place.region >= 0 ? placeName(place) : '',
    home: folkKeyOf(people),
    race: bodyRaceOf(foe) ?? placeRace,
    bloodline: bloodlineOf(place.region, playerEntity),
  });
  entity.loreName = name?.title ?? null;
  entity.loreGiven = name?.given ?? null;
}

/**
 * One drawn frame of a special foe's look: an Unquiet foe or a champion named at its first, and the batch's glow pulse
 * (0 for a foe that does not glow). `phase` keeps a pack from pulsing in step; `playerEntity` names a region's vampire
 * bloodline.
 * @param {any} foe @param {number} nowSeconds @param {number} phase @param {any} playerEntity
 */
export function drawSpecialFoe(foe, nowSeconds, phase, playerEntity) {
  nameLoreFoe(foe, playerEntity);
  setBatchEliteGlow(foe.batch, specialFoeGlow(foe.entity, nowSeconds, phase), nowSeconds);
}
