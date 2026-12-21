// @ts-check
// The Music page's words for the tag ladder: each level, each value a level offers and each of the game's moments.
// Each word is one literal call, so the catalog of strings reads it off the source. A region or a location is a
// name, shown as the map or the player spells it.

import { t } from '../systems/textManager.js';
import { MUSIC_TAG_LEVELS } from '../systems/song/musicTags.js';

/** @typedef {import('../systems/song/musicTags.js').MusicTags} MusicTags */

/** Each level's name. */
const LEVEL_WORDS = Object.freeze({
  weather: () => t('menu.music.level.weather', 'Weather'),
  time: () => t('menu.music.level.time', 'Time of day'),
  region: () => t('menu.music.level.region', 'Region'),
  climate: () => t('menu.music.level.climate', 'Climate'),
  type: () => t('menu.music.level.type', 'Place'),
  enemies: () => t('menu.music.level.enemies', 'Enemies'),
  mode: () => t('menu.music.level.mode', 'Combat or exploring'),
  location: () => t('menu.music.level.location', 'Location'),
});

/** Each fixed value's word, by its level. */
const VALUE_WORDS = Object.freeze({
  weather: {
    sunny: () => t('menu.music.weather.sunny', 'Sunny'),
    cloudy: () => t('menu.music.weather.cloudy', 'Cloudy'),
    overcast: () => t('menu.music.weather.overcast', 'Overcast'),
    rain: () => t('menu.music.weather.rain', 'Rain'),
    snow: () => t('menu.music.weather.snow', 'Snow'),
  },
  time: {
    day: () => t('menu.music.time.day', 'Day'),
    night: () => t('menu.music.time.night', 'Night'),
  },
  climate: {
    ocean: () => t('menu.music.climate.ocean', 'Ocean'),
    desert: () => t('menu.music.climate.desert', 'Desert'),
    desert2: () => t('menu.music.climate.desert2', 'Hot desert'),
    mountain: () => t('menu.music.climate.mountain', 'Mountain'),
    rainforest: () => t('menu.music.climate.rainforest', 'Rainforest'),
    swamp: () => t('menu.music.climate.swamp', 'Swamp'),
    subtropical: () => t('menu.music.climate.subtropical', 'Subtropical'),
    mountainWoods: () => t('menu.music.climate.mountainWoods', 'Mountain woods'),
    woodlands: () => t('menu.music.climate.woodlands', 'Woodlands'),
    hauntedWoodlands: () => t('menu.music.climate.hauntedWoodlands', 'Haunted woodlands'),
  },
  type: {
    city: () => t('menu.music.type.city', 'Town'),
    wilderness: () => t('menu.music.type.wilderness', 'Wilderness'),
    castle: () => t('menu.music.type.castle', 'Castle'),
    dungeonExterior: () => t('menu.music.type.dungeonExterior', 'Dungeon entrance'),
    dungeonInterior: () => t('menu.music.type.dungeonInterior', 'Dungeon'),
    graveyard: () => t('menu.music.type.graveyard', 'Graveyard'),
    magesGuild: () => t('menu.music.type.magesGuild', 'Mages Guild'),
    fighterTrainers: () => t('menu.music.type.fighterTrainers', 'Fighters Guild'),
    interior: () => t('menu.music.type.interior', 'House'),
    palace: () => t('menu.music.type.palace', 'Palace'),
    shop: () => t('menu.music.type.shop', 'Shop'),
    tavern: () => t('menu.music.type.tavern', 'Tavern'),
    templeGood: () => t('menu.music.type.templeGood', 'Good temple'),
    templeNeutral: () => t('menu.music.type.templeNeutral', 'Neutral temple'),
    templeBad: () => t('menu.music.type.templeBad', 'Dark temple'),
  },
  enemies: {
    undead: () => t('menu.music.enemies.undead', 'Undead'),
    daedra: () => t('menu.music.enemies.daedra', 'Daedra'),
    humans: () => t('menu.music.enemies.humans', 'People'),
    orcs: () => t('menu.music.enemies.orcs', 'Orcs'),
    beasts: () => t('menu.music.enemies.beasts', 'Beasts'),
    monsters: () => t('menu.music.enemies.monsters', 'Monsters'),
  },
  mode: {
    exploration: () => t('menu.music.mode.exploration', 'Exploring'),
    combat: () => t('menu.music.mode.combat', 'Combat'),
  },
});

/** Each of the game's moments' name, by its special tag. */
const MOMENT_WORDS = Object.freeze({
  court: () => t('menu.music.moment.court', 'Arrested'),
  title: () => t('menu.music.moment.title', 'Title screen'),
  intro: () => t('menu.music.moment.intro', 'Intro film'),
  oblivionGate: () => t('menu.music.moment.oblivionGate', "Dagon's Breach"),
  hour: () => t('menu.music.moment.hour', 'The Shattered Hour'),
  arena: () => t('menu.music.moment.arena', 'The Arena'),
  sea: () => t('menu.music.moment.sea', 'At sea'),
  spire: () => t('menu.music.moment.spire', 'The Spire'),
});

/**
 * A level's name.
 * @param {string} level
 * @returns {string}
 */
export const levelWord = (level) => LEVEL_WORDS[/** @type {keyof typeof LEVEL_WORDS} */ (level)]?.() ?? level;

/**
 * A value's word at its level; a name (a region, a location) as it is spelled.
 * @param {string} level
 * @param {string} value
 * @returns {string}
 */
export function valueWord(level, value) {
  const words = /** @type {Record<string, () => string> | undefined} */ (
    VALUE_WORDS[/** @type {keyof typeof VALUE_WORDS} */ (level)]
  );
  return words?.[value]?.() ?? value;
}

/**
 * A moment's name.
 * @param {string} moment
 * @returns {string}
 */
export const momentWord = (moment) => MOMENT_WORDS[/** @type {keyof typeof MOMENT_WORDS} */ (moment)]?.() ?? moment;

/** What joins the values one level accepts, and what joins the levels. */
const VALUES_JOIN = ', ';
const LEVELS_JOIN = ' / ';

/**
 * A tag set in words, its moment first and then the ladder from the bottom: "Hammerfell / Mountain / Dungeon".
 * @param {MusicTags} tags
 * @returns {string}
 */
export function tagSetWords(tags) {
  const parts = tags.special ? [momentWord(tags.special)] : [];
  for (const level of MUSIC_TAG_LEVELS) {
    const values = tags[level];
    if (values?.length) parts.push(values.map((value) => valueWord(level, value)).join(VALUES_JOIN));
  }
  return parts.join(LEVELS_JOIN);
}
