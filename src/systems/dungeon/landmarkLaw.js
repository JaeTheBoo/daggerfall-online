// LANDMARKS: Daggerfall's mazes have no names inside them, so a player cannot say where they are. Each interior block a
// dungeon lays gets a name of its own - from the dungeon's type and what kind of block it is - the same on every client
// and every visit, said once as the player first walks into it. A name says which part of the maze this is; it never
// says which way to go. Border blocks are walls and get none; the start block is always the entrance.
import { laneRandom, dungeonLaneSeed } from '../../world/dungeon/plan/seedLanes.js';
import { RDB_SIDE } from '../../world/rdbLayout.js';
import { t } from '../textManager.js';

export const LANDMARK_PREF = 'dungeonLandmarks';

/** The words of each dungeon type (DUNGEON_TYPES 0..18), in the type's own voice: nouns, so a name needs no agreement in
 *  any language. Each is a getter of the player's language. */
export const LANDMARK_WORDS = Object.freeze([
  Object.freeze([
    // Crypt
    () => t('dungeon.landmark.crypt.silence', 'Silence'),
    () => t('dungeon.landmark.crypt.ash', 'Ash'),
    () => t('dungeon.landmark.crypt.dust', 'Dust'),
    () => t('dungeon.landmark.crypt.bones', 'Bones'),
    () => t('dungeon.landmark.crypt.shadows', 'Shadows'),
    () => t('dungeon.landmark.crypt.seals', 'Seals'),
  ]),
  Object.freeze([
    // OrcStronghold
    () => t('dungeon.landmark.orcStronghold.tusks', 'Tusks'),
    () => t('dungeon.landmark.orcStronghold.iron', 'Iron'),
    () => t('dungeon.landmark.orcStronghold.smoke', 'Smoke'),
    () => t('dungeon.landmark.orcStronghold.raiders', 'Raiders'),
    () => t('dungeon.landmark.orcStronghold.blood', 'Blood'),
    () => t('dungeon.landmark.orcStronghold.skulls', 'Skulls'),
  ]),
  Object.freeze([
    // HumanStronghold
    () => t('dungeon.landmark.humanStronghold.guards', 'Guards'),
    () => t('dungeon.landmark.humanStronghold.captains', 'Captains'),
    () => t('dungeon.landmark.humanStronghold.arms', 'Arms'),
    () => t('dungeon.landmark.humanStronghold.banners', 'Banners'),
    () => t('dungeon.landmark.humanStronghold.stone', 'Stone'),
    () => t('dungeon.landmark.humanStronghold.spears', 'Spears'),
  ]),
  Object.freeze([
    // Prison
    () => t('dungeon.landmark.prison.chains', 'Chains'),
    () => t('dungeon.landmark.prison.wardens', 'Wardens'),
    () => t('dungeon.landmark.prison.rust', 'Rust'),
    () => t('dungeon.landmark.prison.damp', 'Damp'),
    () => t('dungeon.landmark.prison.debtors', 'Debtors'),
    () => t('dungeon.landmark.prison.shackles', 'Shackles'),
  ]),
  Object.freeze([
    // DesecratedTemple
    () => t('dungeon.landmark.desecratedTemple.defilement', 'Defilement'),
    () => t('dungeon.landmark.desecratedTemple.ruin', 'Ruin'),
    () => t('dungeon.landmark.desecratedTemple.shadows', 'Shadows'),
    () => t('dungeon.landmark.desecratedTemple.blasphemy', 'Blasphemy'),
    () => t('dungeon.landmark.desecratedTemple.sorrow', 'Sorrow'),
    () => t('dungeon.landmark.desecratedTemple.penance', 'Penance'),
  ]),
  Object.freeze([
    // Mine
    () => t('dungeon.landmark.mine.ore', 'Ore'),
    () => t('dungeon.landmark.mine.rubble', 'Rubble'),
    () => t('dungeon.landmark.mine.copper', 'Copper'),
    () => t('dungeon.landmark.mine.gems', 'Gems'),
    () => t('dungeon.landmark.mine.shafts', 'Shafts'),
    () => t('dungeon.landmark.mine.timbers', 'Timbers'),
  ]),
  Object.freeze([
    // NaturalCave
    () => t('dungeon.landmark.naturalCave.dripstone', 'Dripstone'),
    () => t('dungeon.landmark.naturalCave.echoes', 'Echoes'),
    () => t('dungeon.landmark.naturalCave.moss', 'Moss'),
    () => t('dungeon.landmark.naturalCave.roots', 'Roots'),
    () => t('dungeon.landmark.naturalCave.frost', 'Frost'),
    () => t('dungeon.landmark.naturalCave.bats', 'Bats'),
  ]),
  Object.freeze([
    // Coven
    () => t('dungeon.landmark.coven.moonlight', 'Moonlight'),
    () => t('dungeon.landmark.coven.whispers', 'Whispers'),
    () => t('dungeon.landmark.coven.thorns', 'Thorns'),
    () => t('dungeon.landmark.coven.hags', 'Hags'),
    () => t('dungeon.landmark.coven.hemlock', 'Hemlock'),
    () => t('dungeon.landmark.coven.veils', 'Veils'),
  ]),
  Object.freeze([
    // VampireHaunt
    () => t('dungeon.landmark.vampireHaunt.velvet', 'Velvet'),
    () => t('dungeon.landmark.vampireHaunt.pallor', 'Pallor'),
    () => t('dungeon.landmark.vampireHaunt.midnight', 'Midnight'),
    () => t('dungeon.landmark.vampireHaunt.thirst', 'Thirst'),
    () => t('dungeon.landmark.vampireHaunt.coffins', 'Coffins'),
    () => t('dungeon.landmark.vampireHaunt.blood', 'Blood'),
  ]),
  Object.freeze([
    // Laboratory
    () => t('dungeon.landmark.laboratory.alchemy', 'Alchemy'),
    () => t('dungeon.landmark.laboratory.glass', 'Glass'),
    () => t('dungeon.landmark.laboratory.fumes', 'Fumes'),
    () => t('dungeon.landmark.laboratory.sigils', 'Sigils'),
    () => t('dungeon.landmark.laboratory.brass', 'Brass'),
    () => t('dungeon.landmark.laboratory.retorts', 'Retorts'),
  ]),
  Object.freeze([
    // HarpyNest
    () => t('dungeon.landmark.harpyNest.feathers', 'Feathers'),
    () => t('dungeon.landmark.harpyNest.screeches', 'Screeches'),
    () => t('dungeon.landmark.harpyNest.winds', 'Winds'),
    () => t('dungeon.landmark.harpyNest.carrion', 'Carrion'),
    () => t('dungeon.landmark.harpyNest.talons', 'Talons'),
    () => t('dungeon.landmark.harpyNest.nests', 'Nests'),
  ]),
  Object.freeze([
    // RuinedCastle
    () => t('dungeon.landmark.ruinedCastle.lords', 'Lords'),
    () => t('dungeon.landmark.ruinedCastle.ivy', 'Ivy'),
    () => t('dungeon.landmark.ruinedCastle.rubble', 'Rubble'),
    () => t('dungeon.landmark.ruinedCastle.crowns', 'Crowns'),
    () => t('dungeon.landmark.ruinedCastle.ages', 'Ages'),
    () => t('dungeon.landmark.ruinedCastle.pennants', 'Pennants'),
  ]),
  Object.freeze([
    // SpiderNest
    () => t('dungeon.landmark.spiderNest.webs', 'Webs'),
    () => t('dungeon.landmark.spiderNest.silk', 'Silk'),
    () => t('dungeon.landmark.spiderNest.venom', 'Venom'),
    () => t('dungeon.landmark.spiderNest.eggs', 'Eggs'),
    () => t('dungeon.landmark.spiderNest.husks', 'Husks'),
    () => t('dungeon.landmark.spiderNest.darkness', 'Darkness'),
  ]),
  Object.freeze([
    // GiantStronghold
    () => t('dungeon.landmark.giantStronghold.giants', 'Giants'),
    () => t('dungeon.landmark.giantStronghold.boulders', 'Boulders'),
    () => t('dungeon.landmark.giantStronghold.clubs', 'Clubs'),
    () => t('dungeon.landmark.giantStronghold.bones', 'Bones'),
    () => t('dungeon.landmark.giantStronghold.thunder', 'Thunder'),
    () => t('dungeon.landmark.giantStronghold.hides', 'Hides'),
  ]),
  Object.freeze([
    // DragonsDen
    () => t('dungeon.landmark.dragonsDen.embers', 'Embers'),
    () => t('dungeon.landmark.dragonsDen.gold', 'Gold'),
    () => t('dungeon.landmark.dragonsDen.cinders', 'Cinders'),
    () => t('dungeon.landmark.dragonsDen.scales', 'Scales'),
    () => t('dungeon.landmark.dragonsDen.smoke', 'Smoke'),
    () => t('dungeon.landmark.dragonsDen.flame', 'Flame'),
  ]),
  Object.freeze([
    // BarbarianStronghold
    () => t('dungeon.landmark.barbarianStronghold.clans', 'Clans'),
    () => t('dungeon.landmark.barbarianStronghold.antlers', 'Antlers'),
    () => t('dungeon.landmark.barbarianStronghold.wolves', 'Wolves'),
    () => t('dungeon.landmark.barbarianStronghold.feasts', 'Feasts'),
    () => t('dungeon.landmark.barbarianStronghold.furs', 'Furs'),
    () => t('dungeon.landmark.barbarianStronghold.war', 'War'),
  ]),
  Object.freeze([
    // VolcanicCaves
    () => t('dungeon.landmark.volcanicCaves.magma', 'Magma'),
    () => t('dungeon.landmark.volcanicCaves.sulphur', 'Sulphur'),
    () => t('dungeon.landmark.volcanicCaves.basalt', 'Basalt'),
    () => t('dungeon.landmark.volcanicCaves.cinders', 'Cinders'),
    () => t('dungeon.landmark.volcanicCaves.obsidian', 'Obsidian'),
    () => t('dungeon.landmark.volcanicCaves.ashfall', 'Ashfall'),
  ]),
  Object.freeze([
    // ScorpionNest
    () => t('dungeon.landmark.scorpionNest.sand', 'Sand'),
    () => t('dungeon.landmark.scorpionNest.stings', 'Stings'),
    () => t('dungeon.landmark.scorpionNest.burrows', 'Burrows'),
    () => t('dungeon.landmark.scorpionNest.venom', 'Venom'),
    () => t('dungeon.landmark.scorpionNest.chitin', 'Chitin'),
    () => t('dungeon.landmark.scorpionNest.dunes', 'Dunes'),
  ]),
  Object.freeze([
    // Cemetery
    () => t('dungeon.landmark.cemetery.mourners', 'Mourners'),
    () => t('dungeon.landmark.cemetery.lanterns', 'Lanterns'),
    () => t('dungeon.landmark.cemetery.tears', 'Tears'),
    () => t('dungeon.landmark.cemetery.yews', 'Yews'),
    () => t('dungeon.landmark.cemetery.graves', 'Graves'),
    () => t('dungeon.landmark.cemetery.rest', 'Rest'),
  ]),
]);

/** The places of each kind of block - normal (N), wet (W), a quest's (S), a mausoleum's (M) - as the words are. */
export const LANDMARK_PLACES = Object.freeze({
  N: Object.freeze([
    () => t('dungeon.landmark.normal.hall', 'Hall'),
    () => t('dungeon.landmark.normal.gallery', 'Gallery'),
    () => t('dungeon.landmark.normal.stair', 'Stair'),
    () => t('dungeon.landmark.normal.passage', 'Passage'),
    () => t('dungeon.landmark.normal.vault', 'Vault'),
    () => t('dungeon.landmark.normal.undercroft', 'Undercroft'),
    () => t('dungeon.landmark.normal.crossing', 'Crossing'),
    () => t('dungeon.landmark.normal.chamber', 'Chamber'),
    () => t('dungeon.landmark.normal.warren', 'Warren'),
    () => t('dungeon.landmark.normal.cloister', 'Cloister'),
  ]),
  W: Object.freeze([
    () => t('dungeon.landmark.wet.cistern', 'Cistern'),
    () => t('dungeon.landmark.wet.sump', 'Sump'),
    () => t('dungeon.landmark.wet.mere', 'Mere'),
    () => t('dungeon.landmark.wet.sluice', 'Sluice'),
    () => t('dungeon.landmark.wet.floodway', 'Floodway'),
    () => t('dungeon.landmark.wet.grotto', 'Grotto'),
  ]),
  S: Object.freeze([
    () => t('dungeon.landmark.quest.keep', 'Keep'),
    () => t('dungeon.landmark.quest.court', 'Court'),
    () => t('dungeon.landmark.quest.sanctum', 'Sanctum'),
    () => t('dungeon.landmark.quest.chancel', 'Chancel'),
  ]),
  M: Object.freeze([
    () => t('dungeon.landmark.tomb.ossuary', 'Ossuary'),
    () => t('dungeon.landmark.tomb.mausoleum', 'Mausoleum'),
    () => t('dungeon.landmark.tomb.catacomb', 'Catacomb'),
    () => t('dungeon.landmark.tomb.boneyard', 'Boneyard'),
  ]),
});

/** The start block's name: wherever it stands, it is the way in. */
export const entranceName = () => t('dungeon.landmark.entrance', 'the Entrance');

const kindOf = (name) => (/^[NWSM]/i.test(name ?? '') ? name[0].toUpperCase() : 'N');
const isBorder = (name) => /^B/i.test(name ?? '');

/**
 * Every laid block's name, in build order: null for a border block, the entrance for the start block, else a name of
 * the dungeon's type and the block's kind, drawn on the dungeon's own lane and never given twice in one dungeon.
 * `plan` is the dungeon's plan (its ids and type); `blocks` its laid blocks (`name`) with their start flags.
 */
export function landmarkNames(plan, blocks) {
  const words = LANDMARK_WORDS[plan?.type] ?? LANDMARK_WORDS[0];
  const used = new Set();
  return (blocks ?? []).map((b, blockIndex) => {
    if (isBorder(b.name)) return null;
    if (b.start ?? b.isStartingBlock) return entranceName();
    const places = LANDMARK_PLACES[kindOf(b.name)];
    const lane = laneRandom(dungeonLaneSeed(plan, 'landmark', blockIndex));
    for (let tries = 0; tries < 24; tries++) {
      const word = Math.floor(lane.next() * words.length);
      const place = Math.floor(lane.next() * places.length);
      if (!used.has(`${word}.${place}`)) {
        used.add(`${word}.${place}`);
        return t('dungeon.landmark.name', 'the {place} of {word}', { word: words[word](), place: places[place]() });
      }
    }
    return null;
  });
}

/** The laid block a point stands over, by its footprint (blocks have no height), or -1. */
export function blockAt(blocks, x, z) {
  for (let i = 0; i < (blocks?.length ?? 0); i++) {
    const b = blocks[i];
    if (x >= b.originX && x < b.originX + RDB_SIDE && z >= b.originZ && z < b.originZ + RDB_SIDE) return i;
  }
  return -1;
}

/** The words said on first walking into a named block. */
export const landmarkLine = (name) => t('dungeon.landmark.enter', 'You enter {name}.', { name });
