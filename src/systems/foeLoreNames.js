// @ts-check
// An Unquiet foe's or a champion's own name, drawn from its kind and the place it stands. People, Orcs and lizard men
// are named by their culture's customs in their region (characters/regionNames.js); the dead and the cursed by the
// people of the place they once were; a vampire by the bloodline that holds its region. Daedra and Daggerfall's other
// monsters take its own monster names, a dragonling the dragon tongue, a Dwemer machine Dwemer sounds and a beast a
// byname. Many titles end with the place. Pure: one seed, kind, gender and place make one name on every machine. Not a
// DFU member: DFU names no foe.
import { eliteHash, eliteRng } from './eliteFoes.js';
import { seededPersonName } from '../characters/personNames.js';
import { regionName } from '../characters/regionNames.js';
import { folkNameBank } from '../characters/provinceFolk.js';
import { monsterName, GENDERS } from '../characters/nameHelper.js';
import { srand, getSeed, setSeed } from '../formats/dfRandom.js';
import { isClassEnemyId } from '../characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../characters/mobile/mobileTypes.js';
import { REGION_NAMES, isProvinceRegion } from '../formats/mapsTables.js';

/** The Enemy Expansion's kinds, by the ids its tables give them (MonsterBase.mdb.csv, ClassBase.mdb.csv). */
export const EXPANSION_KINDS = Object.freeze({
  Goblin: 256,
  Homunculus: 257,
  LizardMan: 258,
  LizardWarrior: 259,
  Bat: 260,
  Medusa: 261,
  Wolf: 262,
  SnowWolf: 263,
  HellHound: 264,
  Grotesque: 265,
  SkeletalSoldier: 266,
  Dog: 267,
  Nymph: 268,
  Minotaur: 269,
  IronGolem: 270,
  BloodSpider: 271,
  Troll: 272,
  GloomWraith: 273,
  FadedGhost: 274,
  VengefulKingLysandus: 275,
  FireDaemon: 276,
  Ghoul: 277,
  Boar: 278,
  LandDreugh: 279,
  MountainLion: 280,
  Mudcrab: 281,
  Ogre: 282,
  WillOWisp: 283,
  IceGolem: 284,
  DremoraChurl: 285,
  StoneGolem: 286,
  DireGhoul: 287,
  Scamp: 288,
  CenturionSphere: 289,
  SteamCenturion: 290,
  Druid: 384,
  Guard: 385,
  KnightRider: 386,
  RogueRider: 387,
  NecromancerAcolyte: 388,
  RogueDruid: 389,
  BountyHunter: 390,
  RoyalKnight: 391,
  ThiefRider: 392,
  NecromancerGlaivier: 393,
  NecromancerAssassin: 394,
  DarkSlayer: 395,
  WitchDefender: 396,
  SpellswordRider: 397,
  ArcherRider: 398,
});

/** The longest name and epithet a foe is called by, in characters, so it stands on one line over the target bar. One
 *  its epithet would run past this is called by another epithet, else by its name alone. */
export const LORE_TITLE_MOST = 48;
/** The longest monster name kept from Daggerfall's banks, which can draw names of sixteen letters. */
const MONSTER_NAME_MOST = 11;
/** How many draws a monster name gets to come in under MONSTER_NAME_MOST before the shortest is kept. */
const MONSTER_NAME_TRIES = 4;
/** One draw of a whole 32-bit seed off a stream in [0, 1). */
const SEED_SPAN = 0x100000000;

/**
 * How a kind's given name is made:
 * - `person`: a person of the place's people; `dead`: the person an undead or cursed foe once was;
 * - `orc` and `lizard`: an Orc's or an Argonian's customs;
 * - `monster`: Daggerfall's own monster banks; `dragon`, `dwemer`, `brute`, `sylvan` and `beast`: this module's parts.
 * @typedef {'person'|'dead'|'orc'|'lizard'|'monster'|'dragon'|'dwemer'|'brute'|'sylvan'|'beast'} NameStock
 */
/** @param {NameStock} stock @param {readonly string[]} epithets @param {Partial<KindNaming>} [extra] @returns {KindNaming} */
const naming = (stock, epithets, extra = {}) => Object.freeze({ stock, epithets: Object.freeze([...epithets]), ...extra });
/**
 * A kind's naming: its stock, its epithets (`{place}` the place it stands, `{bloodline}` a vampire's bloodline), the
 * ranks one of which stands before its name, and a beast's byname parts (`heads` its first, `tails` its last).
 * @typedef {{ stock: NameStock, epithets: readonly string[], ranks?: readonly string[], heads?: readonly string[], tails?: readonly string[] }} KindNaming
 */

// People by their calling. Lore: the Black Hand's Silencers serve Sithis; necromancers the King of Worms.
const WARRIOR = naming('person', ['the Ironhanded', 'the Unbroken', 'Shieldbreaker', 'the Red', 'the Bold', 'Skullsplitter', 'Champion of {place}', 'Blade of {place}', 'of {place}']);
const MAGE = naming('person', ['the Learned', 'the Ashen', 'the Spellwright', 'the Hexer', 'the Grey', 'Magus of {place}', 'of {place}']);
const SHADOW = naming('person', ['the Knife', 'Silverfingers', 'the Quiet', 'Nightshade', 'the Smiling', 'Shadow of {place}', 'of {place}']);
const KNIGHT = naming('person', ['the Oathsworn', 'the Gallant', 'the Iron Knight', 'Knight of {place}', 'of {place}']);
const NECROMANCER = naming('person', ['the Grave-Caller', 'the Bone-Binder', 'the Pale', 'Servant of the King of Worms', 'of {place}']);
const BROTHERHOOD = naming('person', ['Hand of Sithis', 'the Silencer', 'the Unseen Blade']);
// Lore: Malacath is the Orcs' god, and a stronghold answers to its chief.
const ORC = naming('orc', ["Malacath's Fist", 'the Tusked', 'Bloodaxe', 'Skullcrusher', 'the Iron-Jawed', 'Stonefist', 'of {place}']);
const ORC_SHAMAN = naming('orc', ['the Spirit-Speaker', "Malacath's Voice", 'the Wise', 'Shaman of {place}']);
const ORC_WARLORD = naming('orc', ['Chief of {place}', 'Warlord of {place}', "Malacath's Chosen"]);
const LIZARD = naming('lizard', ['the Hist-Touched', 'the Marsh-Born', 'the Swamp-Stalker', 'of {place}']);
const SKELETON = naming('dead', ['the Unburied', 'the Hollow', 'the Bone-Knight', 'Risen of {place}']);
const ZOMBIE = naming('dead', ['the Rotting', 'the Shambler', 'the Unresting', 'Risen of {place}']);
const MUMMY = naming('dead', ['the Embalmed', 'the Entombed', 'the Withered', 'Ancient of {place}']);
const GHOUL = naming('dead', ['the Gravefeaster', 'the Corpse-Eater', 'the Hungering', 'Ghoul of {place}']);
const GHOST = naming('dead', ['the Restless', 'the Forsaken', 'the Wailing', 'Shade of {place}']);
const WRAITH = naming('dead', ['the Hollow', 'the Lightless', 'the Hateful', 'Wraith of {place}']);
const LICH = naming('dead', ['the Deathless', 'the Undying', 'the Soul-Hoarder', 'Dread of {place}']);
const ANCIENT_LICH = naming('dead', ['the Eternal', 'the Elder Deathless', 'Ancient Dread of {place}']);
// Daggerfall's nine bloodlines each hold their regions (FormulaHelper.GetVampireClan).
const VAMPIRE = naming('dead', ['of the {bloodline}', 'Blood of the {bloodline}']);
const ANCIENT_VAMPIRE = naming('dead', ['Elder of the {bloodline}', 'Eldest of the {bloodline}']);
// Lore: the lycanthropes are Hircine's children.
const WEREWOLF = naming('dead', ["Hircine's Hound", 'the Moon-Cursed', 'the Wolf-Blooded', 'Child of Hircine']);
const WEREBOAR = naming('dead', ["Hircine's Boar", 'the Moon-Cursed', 'the Boar-Blooded', 'Child of Hircine']);
// Lore: the Dremora's own ranks; the Deadlands are Mehrunes Dagon's realm.
const DAEDRA_LORD = naming('monster', ['of the Deadlands', 'Herald of Oblivion', 'Scourge of {place}'], { ranks: Object.freeze(['Markynaz', 'Valkynaz']) });
const DREMORA = naming('monster', ['of the Deadlands', 'Scourge of {place}'], { ranks: Object.freeze(['Kynval', 'Kynreeve']) });
const DAEDROTH = naming('monster', ['Hound of Dagon', 'of the Deadlands', 'the Scaled Horror', 'Scourge of {place}']);
const FIRE_DAEDRA = naming('monster', ['the Flame-Wreathed', 'of the Deadlands', 'the Burning', 'Scourge of {place}']);
const FROST_DAEDRA = naming('monster', ['the Rimeheart', 'the Winter-Born', 'the Frozen Horror', 'Scourge of {place}']);
const SEDUCER = naming('monster', ['the Temptress', 'the Silver-Tongued', 'the Beguiler', 'Bane of {place}']);
const SCAMP = naming('monster', ['the Cackling', 'of the Deadlands', 'Pest of {place}']);
const HELL_HOUND = naming('monster', ['Hound of the Deadlands', 'the Fire-Eyed', 'Terror of {place}']);
const IMP = naming('monster', ['the Cackling', 'the Mischief-Maker', 'Pest of {place}']);
const FIRE_ATRONACH = naming('monster', ['the Ember-Born', 'the Living Pyre']);
const ICE_ATRONACH = naming('monster', ['the Rime-Wrought', 'the Frostheart']);
const IRON_ATRONACH = naming('monster', ['the Iron-Bound', 'the Unyielding']);
const FLESH_ATRONACH = naming('monster', ['the Stitched', 'the Many-Sewn']);
const IRON_GOLEM = naming('monster', ['the Iron-Bound', 'the Tireless']);
const STONE_GOLEM = naming('monster', ['the Stone-Hewn', 'the Mountain-Heart']);
const HARPY = naming('monster', ['the Shrieking', 'the Carrion-Hag', 'Hag of {place}']);
const LAMIA = naming('monster', ['the Coiled', 'the Siren', 'Siren of {place}']);
const MEDUSA = naming('monster', ['the Stone-Gazer', 'the Serpent-Haired', 'Terror of {place}']);
const GARGOYLE = naming('monster', ['the Stone-Watcher', 'the Unblinking', 'Warden of {place}']);
const HOMUNCULUS = naming('monster', ['the Misbegotten', 'the Vat-Born', 'Pest of {place}']);
const DREUGH = naming('monster', ['the Deep-Dweller', 'the Shell-Lord', 'Terror of {place}']);
const MONSTER = naming('monster', ['the Dread', 'Terror of {place}', 'Scourge of {place}']);
const DRAGONLING = naming('dragon', ['the Wyrmling', 'the Fire-Tongued', 'Wyrm of {place}']);
const DWEMER = naming('dwemer', ['the Brass Warden', 'the Tireless', 'the Steam-Hearted', 'Guardian of {place}']);
const GIANT = naming('brute', ['the Mountain', 'Earthshaker', 'the Hill-Shaker', 'Giant of {place}']);
const OGRE = naming('brute', ['the Gorger', 'the Bone-Gnawer', 'Ogre of {place}']);
const TROLL = naming('brute', ['the Ever-Hungry', 'the Unkillable', 'Troll of {place}']);
// Lore: the minotaurs descend from Morihaus, Alessia's consort.
const MINOTAUR = naming('brute', ['Son of Morihaus', 'the Horned', 'Bull of {place}']);
const GOBLIN = naming('brute', ['the Wretched', 'Knife-Ear', 'War-Chief of {place}']);
const SPRIGGAN = naming('sylvan', ['the Thornheart', 'the Barkskinned', 'Warden of {place}']);
const NYMPH = naming('sylvan', ['the Fair', 'the Faithless', 'Lady of {place}']);
const WISP = naming('sylvan', ['the Pale Light', 'the Lantern', 'Light of {place}']);
const CENTAUR = naming('sylvan', ['the Swift-Hoofed', 'the Wild', 'Runner of {place}']);
const BEAST_HEADS = Object.freeze(['Grim', 'Grey', 'Black', 'Blood', 'Ash', 'Iron', 'Night', 'Scar', 'Bone', 'Red', 'Storm', 'Old']);
const SNOW_HEADS = Object.freeze(['Frost', 'Snow', 'Rime', 'White', 'Winter', 'Ice']);
const BEAST_EPITHETS = Object.freeze(['Terror of {place}', 'Scourge of {place}', 'the Beast of {place}', 'the Old One', 'the Ravenous', 'the Unslain']);
/** A beast's naming: a byname of `heads` and `tails` (Grimfang). @param {string[]} tails @param {readonly string[]} [heads] */
const beastNaming = (tails, heads = BEAST_HEADS) => naming('beast', BEAST_EPITHETS, { heads, tails: Object.freeze(tails) });
const RODENT = beastNaming(['tail', 'tooth', 'whisker', 'gnaw']);
const BAT = beastNaming(['wing', 'shriek', 'fang']);
const BEAR = beastNaming(['paw', 'hide', 'claw', 'maw']);
const CAT = beastNaming(['claw', 'fang', 'mane', 'stripe']);
const SPIDER = beastNaming(['silk', 'fang', 'web', 'leg']);
const FISH = beastNaming(['fin', 'gill', 'jaw', 'scale']);
const SCORPION = beastNaming(['sting', 'claw', 'tail', 'shell']);
const HOUND = beastNaming(['fang', 'maw', 'howl', 'pelt']);
const SNOW_WOLF = beastNaming(['fang', 'maw', 'howl', 'pelt'], SNOW_HEADS);
const BOAR = beastNaming(['tusk', 'bristle', 'hide', 'snout']);
const CRAB = beastNaming(['shell', 'claw', 'pincer']);

const CLASSIC = MOBILE_TYPES;
const EXPANSION = EXPANSION_KINDS;
/** Each kind's naming by mobile id. A kind not here is named as a person (a class) or a monster; null keeps its own. */
const KIND_NAMING = new Map(
  /** @type {Array<[number, KindNaming|null]>} */ ([
    [CLASSIC.Mage, MAGE],
    [CLASSIC.Spellsword, WARRIOR],
    [CLASSIC.Battlemage, MAGE],
    [CLASSIC.Sorcerer, MAGE],
    [CLASSIC.Healer, MAGE],
    [CLASSIC.Nightblade, SHADOW],
    [CLASSIC.Bard, SHADOW],
    [CLASSIC.Burglar, SHADOW],
    [CLASSIC.Rogue, SHADOW],
    [CLASSIC.Acrobat, SHADOW],
    [CLASSIC.Thief, SHADOW],
    [CLASSIC.Assassin, SHADOW],
    [CLASSIC.Monk, WARRIOR],
    [CLASSIC.Archer, WARRIOR],
    [CLASSIC.Ranger, WARRIOR],
    [CLASSIC.Barbarian, WARRIOR],
    [CLASSIC.Warrior, WARRIOR],
    [CLASSIC.Knight, KNIGHT],
    [EXPANSION.Druid, MAGE],
    [EXPANSION.KnightRider, KNIGHT],
    [EXPANSION.RogueRider, SHADOW],
    [EXPANSION.NecromancerAcolyte, NECROMANCER],
    [EXPANSION.RogueDruid, MAGE],
    [EXPANSION.RoyalKnight, KNIGHT],
    [EXPANSION.ThiefRider, SHADOW],
    [EXPANSION.NecromancerGlaivier, NECROMANCER],
    [EXPANSION.NecromancerAssassin, NECROMANCER],
    [EXPANSION.DarkSlayer, BROTHERHOOD],
    [EXPANSION.WitchDefender, MAGE],
    [CLASSIC.Orc, ORC],
    [CLASSIC.OrcSergeant, ORC],
    [CLASSIC.OrcShaman, ORC_SHAMAN],
    [CLASSIC.OrcWarlord, ORC_WARLORD],
    [EXPANSION.LizardMan, LIZARD],
    [EXPANSION.LizardWarrior, LIZARD],
    [CLASSIC.SkeletalWarrior, SKELETON],
    [EXPANSION.SkeletalSoldier, SKELETON],
    [CLASSIC.Zombie, ZOMBIE],
    [CLASSIC.Mummy, MUMMY],
    [EXPANSION.Ghoul, GHOUL],
    [EXPANSION.DireGhoul, GHOUL],
    [CLASSIC.Ghost, GHOST],
    [EXPANSION.FadedGhost, GHOST],
    [CLASSIC.Wraith, WRAITH],
    [EXPANSION.GloomWraith, WRAITH],
    [CLASSIC.Lich, LICH],
    [CLASSIC.AncientLich, ANCIENT_LICH],
    [CLASSIC.Vampire, VAMPIRE],
    [CLASSIC.VampireAncient, ANCIENT_VAMPIRE],
    [CLASSIC.Werewolf, WEREWOLF],
    [CLASSIC.Wereboar, WEREBOAR],
    [CLASSIC.DaedraLord, DAEDRA_LORD],
    [EXPANSION.DremoraChurl, DREMORA],
    [CLASSIC.Daedroth, DAEDROTH],
    [CLASSIC.FireDaedra, FIRE_DAEDRA],
    [EXPANSION.FireDaemon, FIRE_DAEDRA],
    [CLASSIC.FrostDaedra, FROST_DAEDRA],
    [CLASSIC.DaedraSeducer, SEDUCER],
    [EXPANSION.Scamp, SCAMP],
    [EXPANSION.HellHound, HELL_HOUND],
    [CLASSIC.Imp, IMP],
    [CLASSIC.FireAtronach, FIRE_ATRONACH],
    [CLASSIC.IceAtronach, ICE_ATRONACH],
    [CLASSIC.IronAtronach, IRON_ATRONACH],
    [CLASSIC.FleshAtronach, FLESH_ATRONACH],
    [EXPANSION.IronGolem, IRON_GOLEM],
    [EXPANSION.IceGolem, ICE_ATRONACH],
    [EXPANSION.StoneGolem, STONE_GOLEM],
    [CLASSIC.Harpy, HARPY],
    [CLASSIC.Lamia, LAMIA],
    [EXPANSION.Medusa, MEDUSA],
    [CLASSIC.Gargoyle, GARGOYLE],
    [EXPANSION.Grotesque, GARGOYLE],
    [EXPANSION.Homunculus, HOMUNCULUS],
    [CLASSIC.Dreugh, DREUGH],
    [EXPANSION.LandDreugh, DREUGH],
    [CLASSIC.Dragonling, DRAGONLING],
    [CLASSIC.Dragonling_Alternate, DRAGONLING],
    [EXPANSION.CenturionSphere, DWEMER],
    [EXPANSION.SteamCenturion, DWEMER],
    [CLASSIC.Giant, GIANT],
    [EXPANSION.Ogre, OGRE],
    [EXPANSION.Troll, TROLL],
    [EXPANSION.Minotaur, MINOTAUR],
    [EXPANSION.Goblin, GOBLIN],
    [CLASSIC.Spriggan, SPRIGGAN],
    [CLASSIC.Nymph, NYMPH],
    [EXPANSION.Nymph, NYMPH],
    [EXPANSION.WillOWisp, WISP],
    [CLASSIC.Centaur, CENTAUR],
    [CLASSIC.Rat, RODENT],
    [CLASSIC.GiantBat, BAT],
    [EXPANSION.Bat, BAT],
    [CLASSIC.GrizzlyBear, BEAR],
    [CLASSIC.SabertoothTiger, CAT],
    [EXPANSION.MountainLion, CAT],
    [CLASSIC.Spider, SPIDER],
    [EXPANSION.BloodSpider, SPIDER],
    [CLASSIC.Slaughterfish, FISH],
    [CLASSIC.GiantScorpion, SCORPION],
    [EXPANSION.Wolf, HOUND],
    [EXPANSION.Dog, HOUND],
    [EXPANSION.SnowWolf, SNOW_WOLF],
    [EXPANSION.Boar, BOAR],
    [EXPANSION.Mudcrab, CRAB],
    // A figure of the lore keeps the name it has, and a horse is never a foe.
    [EXPANSION.VengefulKingLysandus, null],
    [CLASSIC.Horse_Invalid, null],
  ]),
);

/** The naming of kind `mobileType`, or null for one that keeps its own name: a kind of the table's, else a class foe
 *  as a warrior and any other as a monster. @param {number} mobileType @returns {KindNaming|null} */
export function kindNaming(mobileType) {
  if (KIND_NAMING.has(mobileType)) return KIND_NAMING.get(mobileType) ?? null;
  return isClassEnemyId(mobileType) ? WARRIOR : MONSTER;
}

// Lore: words of the dragon tongue from the Thu'um's shouts, three to a name as the dragons' own (Od-Ah-Viing).
const DRAGON_WORDS = Object.freeze(['Od', 'Ah', 'Viing', 'Mir', 'Mul', 'Nir', 'Sah', 'Lok', 'Yol', 'Toor', 'Fo', 'Krah', 'Nah', 'Kest', 'Krii', 'Lun', 'Gron', 'Grah', 'Dov', 'Zii', 'Faas', 'Maar', 'Bah', 'Strun', 'Koor', 'Iiz', 'Slen', 'Ven', 'Joor', 'Feim', 'Tiid', 'Hah', 'Zun', 'Kaan', 'Dur']);
const DRAGON_WORDS_IN_NAME = 3;
// Lore: the Dwemer's consonants run together before a vowel (Bthuand, Mzahnch, Nchuleft, Raldbthar).
const DWEMER_HEADS = Object.freeze(['Bth', 'Mz', 'Nch', 'Ark', 'Rk', 'Alf', 'Mch', 'Raldb', 'Ngh', 'Drom', 'Chr', 'Thal']);
const DWEMER_TAILS = Object.freeze(['uand', 'ahnch', 'uleft', 'ardamz', 'undzel', 'tand', 'ard', 'alag', 'ynd', 'anchar', 'unthand', 'adrin']);
const BRUTE_HEADS = Object.freeze(['Gor', 'Ug', 'Mog', 'Krag', 'Thrak', 'Bor', 'Grum', 'Dur', 'Hruk', 'Ogg', 'Skul', 'Rag', 'Bul', 'Grak', 'Nar', 'Zog']);
const BRUTE_TAILS = Object.freeze(['ash', 'nak', 'gul', 'rok', 'mash', 'thar', 'bul', 'dak', 'gor', 'lug', 'rash', 'mog', 'grim', 'ruk']);
const SYLVAN_HEADS = Object.freeze(['Ael', 'Syl', 'Wyn', 'Fen', 'Eli', 'Thal', 'Ara', 'Lyr', 'Mae', 'Nim', 'Oss', 'Rhi', 'Iel', 'Cae']);
const SYLVAN_TAILS = Object.freeze(['wen', 'ra', 'ys', 'eth', 'ril', 'anna', 'iel', 'eda', 'lith', 'ora', 'is', 'yn']);

/** One of `list`, on `draw`. @template T @param {() => number} draw @param {readonly T[]} list @returns {T} */
const pickFrom = (draw, list) => list[Math.min(list.length - 1, Math.floor(draw() * list.length))];
/** A word with its first letter raised. @param {string} word */
const capitalized = (word) => (word ? word.charAt(0).toUpperCase() + word.slice(1) : word);
/** A name of two parts, the second in lower case. @param {() => number} draw @param {readonly string[]} heads
 *  @param {readonly string[]} tails */
const twoParts = (draw, heads, tails) => pickFrom(draw, heads) + pickFrom(draw, tails).toLowerCase();

/**
 * Daggerfall's own monster name (NameHelper.MonsterName, Monster1 or Monster2 by the seed) on DFRandom seeded with
 * `seed`, the stream put back after, so naming moves nobody's dice and one seed is always one name.
 * @param {number} seed @param {number} gender GENDERS' value @returns {string}
 */
export function seededMonsterName(seed, gender) {
  const saved = getSeed();
  try {
    srand(seed >>> 0);
    return capitalized(String(monsterName(/** @type {any} */ (gender), () => ((seed >>> 8) % 2) / 2) ?? '').trim());
  } finally {
    setSeed(saved);
  }
}
/** A monster name from Daggerfall's banks no longer than MONSTER_NAME_MOST, else the shortest of a few draws.
 *  @param {() => number} draw @param {number} gender @returns {string} */
function shortMonsterName(draw, gender) {
  let shortest = '';
  for (let tries = 0; tries < MONSTER_NAME_TRIES; tries++) {
    const name = seededMonsterName(Math.floor(draw() * SEED_SPAN), gender);
    if (name && name.length <= MONSTER_NAME_MOST) return name;
    if (name && (!shortest || name.length < shortest.length)) shortest = name;
  }
  return shortest;
}
/** A dragon's name: words of the dragon tongue run together (Odahviing). @param {() => number} draw */
function dragonName(draw) {
  let name = '';
  for (let i = 0; i < DRAGON_WORDS_IN_NAME; i++) name += pickFrom(draw, DRAGON_WORDS).toLowerCase();
  return capitalized(name);
}

/** Where a foe stands, as its name reads it.
 * @typedef {object} FoePlace
 * @property {number} region the region it stands in (formats/mapsTables.js REGION_NAMES' index), -1 for none
 * @property {string} place the place's name in a title ("Wayrest", "the Reach"), '' for none
 * @property {string|null} home provinceFolk.js's key of the people there, null on the Bay
 * @property {string|null} race the person's race: a person's own, else the people of the place
 * @property {string|null} bloodline the vampire bloodline that holds the region (Lyrezi, Montalion...) */

/** A culture's name that carries an epithet of its own ("Asgolf the Unbroken", "Teltar of Sunhold"). */
const OWN_EPITHET = / (?:the|of) |, /;
/** The name alone, without an epithet its culture gave it. @param {string} name */
const plainName = (name) => name.split(OWN_EPITHET)[0];

/** The given name of `kind`'s stock. @param {KindNaming} kind @param {() => number} draw @param {boolean} female
 *  @param {FoePlace} where @returns {string} */
function givenName(kind, draw, female, where) {
  const gender = female ? GENDERS.Female : GENDERS.Male;
  const seed = Math.floor(draw() * SEED_SPAN);
  // an Orc's and an Argonian's own customs alone: DFU's draw would name an Argonian from the Imperial bank
  const ofCulture = (/** @type {import('../characters/regionNames.js').Culture} */ culture) =>
    regionName({ culture, gender, seed, region: where.region, home: where.home });
  switch (kind.stock) {
    case 'person':
    case 'dead':
      return seededPersonName(seed, folkNameBank(where.race ?? ''), gender, {
        race: where.race,
        region: where.region,
        home: where.home,
      });
    case 'orc':
      return ofCulture('orc');
    case 'lizard':
      return ofCulture('argonian');
    case 'monster':
      return shortMonsterName(draw, gender);
    case 'dragon':
      return dragonName(draw);
    case 'dwemer':
      return twoParts(draw, DWEMER_HEADS, DWEMER_TAILS);
    case 'brute':
      return twoParts(draw, BRUTE_HEADS, BRUTE_TAILS);
    case 'sylvan':
      return twoParts(draw, SYLVAN_HEADS, SYLVAN_TAILS);
    case 'beast':
      return twoParts(draw, kind.heads ?? BEAST_HEADS, kind.tails ?? []);
    default:
      return '';
  }
}

/** An epithet's words with its place and its bloodline put in. @param {string} epithet @param {FoePlace} where */
const filled = (epithet, where) => epithet.replace('{place}', where.place).replace('{bloodline}', where.bloodline ?? '');
/** Whether an epithet can be said where the foe stands: a place or a bloodline it needs is there.
 *  @param {string} epithet @param {FoePlace} where */
const sayable = (epithet, where) =>
  (!!where.place || !epithet.includes('{place}')) && (!!where.bloodline || !epithet.includes('{bloodline}'));
/** A name and its epithet: "the" and "of" follow the name, any other after a comma (Grimfang, Terror of Wayrest).
 *  @param {string} name @param {string} epithet */
const joined = (name, epithet) => (/^(?:the|of) /.test(epithet) ? `${name} ${epithet}` : `${name}, ${epithet}`);

/**
 * An Unquiet foe's or a champion's name: `given` the name alone (the revenant it may rise as keeps it), `title` the
 * name it is called by. Null for a kind that keeps its own name. A living person's own epithet from their culture
 * stands in place of the kind's (Asgolf the Unbroken); the dead and the cursed are called by their kind's. An epithet
 * that would run the title past LORE_TITLE_MOST is never drawn.
 * @param {{ mobileType: number, female: boolean, seed: number } & FoePlace} foe
 * @returns {{ given: string, title: string } | null}
 */
export function loreFoeName({ mobileType, female, seed, ...where }) {
  const kind = kindNaming(mobileType);
  if (!kind) return null;
  const draw = eliteRng(eliteHash('lore-name', mobileType, seed >>> 0));
  const name = givenName(kind, draw, female, where).trim();
  if (!name) return null;
  const given = plainName(name);
  if (given !== name && kind.stock === 'person') return { given, title: name };
  const epithets = kind.epithets.filter((epithet) => sayable(epithet, where));
  const called = kind.ranks ? `${pickFrom(draw, kind.ranks)} ${given}` : given;
  const fitting = epithets
    .map((epithet) => joined(called, filled(epithet, where)))
    .filter((title) => title.length <= LORE_TITLE_MOST);
  return { given, title: fitting.length ? pickFrom(draw, fitting) : called };
}

/** The name alone a foe was named by (`loreGiven`, scenes/specialFoeLook.js), or null for one not named yet or
 *  that keeps a name of its own. @param {any} entity @returns {string|null} */
export const loreGivenName = (entity) =>
  typeof entity?.loreGiven === 'string' && entity.loreGiven ? entity.loreGiven : null;

/** Bay regions whose map names read badly in a title, by the place each is named for instead ('' for none). */
const BAY_PLACE_OF = Object.freeze({
  'Islands in the Western Iliac Bay': '',
  'Gen Tem High Rock village': 'High Rock',
  'Gen Rai Hammerfell village': 'Hammerfell',
  'Orsinium Area': 'Orsinium',
  'Hammerfell bay coast': 'Hammerfell',
  'Hammerfell sea coast': 'Hammerfell',
  'High Rock bay coast': 'High Rock',
  'High Rock sea coast': 'High Rock',
});
/** A land's name that reads with "the" before it (the Alik'r Desert, the Isle of Balfiera). */
const NEEDS_THE = /(?:Desert|Mountains|Foothills|Bluffs|Burrowland|Forest|Cliffs|River|Moors|Hills)$|^Isle /;

/**
 * Region `region`'s name as a title says it: a province's own past the Bay (Skyrim), a Bay region's with "the" where
 * a land's name takes one, and a coast's or a village's by its province. '' for no region.
 * @param {number} region @returns {string}
 */
export function regionPlaceName(region) {
  const name = Number.isInteger(region) && region >= 0 ? (REGION_NAMES[region] ?? '') : '';
  if (!name || isProvinceRegion(region)) return name;
  const instead = /** @type {Record<string, string>} */ (BAY_PLACE_OF)[name];
  if (instead !== undefined) return instead;
  return NEEDS_THE.test(name) ? `the ${name}` : name;
}
