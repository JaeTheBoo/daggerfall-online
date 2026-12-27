// @ts-check
// The balance log: what each fight the game server runs costs both sides and pays, for tuning the game's numbers. It
// only reads the fight. Each blow is followed from its roll to the health it took: what it rolled, each step that
// raised or cut it (a critical strike, armour, a saving throw, a boss's ward, a player's guards) and what landed. A
// visit adds what kept the player going and what it earned: heals, potions, pools spent, loot, skill uses, and how
// each death went. Blows are summed by source, so the log writes a line a room stood, a kill, a death, a visit and each
// thing that hurt a player on it, never one a blow: a busy room's blows would pass the room worker's lines a second.
// Each is `balance: ` and JSON. The harm a page landed itself, which the server never rolled, comes in its reports and
// is logged as the page said it (notePageHarms): a foe's spell or round the page landed, the blow of a foe the page
// runs, a foe's thorns or bleed, or a harm no foe dealt, by its cause.
import { registerAttackResolutionListener } from '../../src/combat/formulas.js';
import { SKILLS } from '../../src/systems/skills.js';
import { renownKillXp, renownPartyXp } from '../../src/net/renown.js';
import { setMagnitudeListener } from '../../src/systems/effects.js';
import { isDamageHealthEffect } from '../../src/systems/spellcast.js';
import { dfuEffectKeyOf } from '../../src/systems/spell/spellEffects.js';
import { enemyDisplayName } from '../../src/characters/enemy/enemyBasics.js';
import { championOf } from '../../src/systems/champions.js';
import { isStaffBoss } from '../../src/systems/eliteFoes.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { materialName } from '../../src/systems/item/itemInfo.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { GS_DOOR_STEP, GS_GUARD_REGISTRIES } from '../../src/net/gsWire.js';
import { GS_PAGE_HARM } from '../../src/net/gsPageHarms.js';
import { harmCauseName } from '../../src/systems/harmCause.js';
import { roomTier } from './tierFoes.js';
// seatChallenge.js imports nothing of the game server's own: the rooms' modules import this one, and a module of
// theirs imported here would close a ring that loads one of them half made
import { termsOf } from './seatChallenge.js';

/** The start of every balance line: a query finds them by it. */
export const BALANCE_LINE = 'balance: ';
/** The longest quiet between two blows that still counts as one fight, for a visit's time in the fight. */
export const FIGHT_GAP_MS = 5000;
/** How far back a death's line looks for the blows that led to it, as the death's own vitals line looks. */
export const DEATH_LOOK_MS = 10_000;
/** The most blows a seat keeps for its death's line. */
export const RECENT_BLOWS_KEPT = 24;
/** The most `harm` lines one visit writes, the most damage first, so a long visit leaves room for the others' lines. */
export const HARM_LINES_MOST = 20;
/** What a `harm` or `death` line calls a harm whose cause its page did not name, and a death no harm was seen before. */
const NOT_NAMED = 'Not named';

/** A spell's element by its number (DFU's DFCareer.Elements). */
const ELEMENT_NAMES = Object.freeze(['fire', 'frost', 'poison', 'shock', 'magic']);
/** The name of each guard the server allows a player's claim for, by its code on the wire (gsWire.js). */
const GUARD_NAMES = new Map([
  ...GS_GUARD_REGISTRIES.map((name, index) => /** @type {[number, string]} */ ([index + 1, name])),
  [GS_DOOR_STEP.shield, 'shieldSpell'],
  [GS_DOOR_STEP.evade, 'evade'],
  [GS_DOOR_STEP.save, 'deathSave'],
  [GS_DOOR_STEP.mercy, 'mercy'],
]);
/** Each equipment slot's name by its index. */
const SLOT_NAMES = new Map(Object.entries(EQUIP_SLOTS).map(([name, index]) => [index, name]));
/** Each skill's name by its id, in the code's own words: a line reads the same in every language. */
const SKILL_BY_ID = new Map(Object.entries(SKILLS).map(([name, id]) => [id, name]));
/** The kinds of blow the attack formula rolls, whose resolution names their steps. */
const ROLLED_KINDS = new Set(['melee', 'arrow', 'companion']);
/** The step and outcome of a seat's blow whose foe fell to what rode its roll, before the blow itself landed. */
const FELLED_FIRST = 'felledFirst';

/** A number as a line carries it: two places. @param {number} value */
const rounded = (value) => Math.round(value * 100) / 100;
/** A share of a health bar as a line carries it: three places. @param {number} value */
const thousandths = (value) => Math.round(value * 1000) / 1000;

// ---- what the formulas tell ------------------------------------------------------------------------------------

/** The last attack the formula resolved on this thread, until the landing that follows it reads it. */
let lastResolution = /** @type {any} */ (null);
registerAttackResolutionListener('balance', (resolution) => {
  lastResolution = resolution;
});

/** The resolution of the roll that just struck `target`, or null. It is taken, so no later blow reads it. */
function resolutionOn(/** @type {any} */ target) {
  const resolution = lastResolution;
  lastResolution = null;
  return resolution && resolution.target === target ? resolution : null;
}

/** The spell landing open now, or null. A landing runs whole between its open and its close, on one thread. */
let openLanding = /** @type {any} */ (null);
setMagnitudeListener((effect, rolled, saved) => {
  if (!openLanding || !isDamageHealthEffect(effect)) return;
  openLanding.rolled += rolled;
  openLanding.saved += saved;
});

// ---- how a source is named ---------------------------------------------------------------------------------------

/** An element's name. @param {unknown} element */
const elementName = (element) => ELEMENT_NAMES[Number(element)] ?? 'magic';

/** The effects a spell carries, by their DFU keys ("Damage-Health"); a record's empty slots (type -1) are none. @param {any} spell */
function effectsOf(spell) {
  return (spell?.effects ?? []).filter((effect) => effect && Number(effect.type) >= 0).map((effect) => {
    try {
      return dfuEffectKeyOf(effect.type, effect.subType) ?? `${effect.type},${effect.subType}`;
    } catch {
      return `${effect.type},${effect.subType}`;
    }
  });
}

/** A spell as a source: its name, element and effects, and how it came (`cast`, `strike`, `item`). @param {any} spell @param {string} via */
const spellSource = (spell, via) => ({ how: 'spell', with: spell?.name ?? 'a spell', element: elementName(spell?.element), effects: effectsOf(spell), via });

/** A weapon as a source: its kind and metal, or bare hands. @param {any} item @param {string} kind */
function weaponSource(item, kind) {
  if (!item) return { with: kind === 'arrow' ? 'Bow' : 'Hand-to-Hand' };
  return { with: templateByIndex(item.templateIndex)?.name ?? item.name ?? 'a weapon', metal: materialName(item) || null };
}

/**
 * What struck a foe, from the landing's `how` (`{ kind, weapon, element }`) and the caller's `source`, which names
 * what `how` alone does not: `{ weapon }` a shaft's bow, `{ spell, via }`, `{ companion }` a companion's mobile type,
 * `{ power }`, `{ rider }`, `{ reflect }`, `{ charge }`, `{ told }` a number a page told, `{ round }` a spell's round.
 * @param {any} how @param {any} source
 */
export function sourceOf(how, source) {
  const kind = how?.kind ?? 'melee';
  if (source?.companion != null) return { how: 'companion', with: enemyDisplayName(source.companion) ?? `foe ${source.companion}`, attack: kind };
  if (source?.power) return { how: 'power', with: String(source.power) };
  if (source?.rider) return { how: 'rider' };
  if (source?.reflect) return { how: 'reflect' };
  if (source?.charge) return { how: 'charge' };
  if (source?.told) return { how: 'told', with: kind, why: String(source.told) };
  if (source?.round) return { how: 'spellRound', element: elementName(how?.element) };
  if (source?.spell) return spellSource(source.spell, source.via ?? 'cast');
  if (kind === 'melee' || kind === 'arrow') return { how: kind, ...weaponSource(source?.weapon ?? how?.weapon ?? null, kind) };
  if (kind === 'spell') return { how: 'spell', element: elementName(how?.element) };
  return { how: String(kind) };
}

/** The marks a foe wears, in one order. @param {any} foe */
function marksOf(foe) {
  const entity = foe?.entity ?? {};
  const champion = championOf(entity);
  return [
    entity.eliteFoe === true ? 'elite' : null,
    champion ? `champion ${champion.name}` : null,
    foe?.led === true ? 'held' : null,
    entity.bossTraits ? 'boss' : null,
    isStaffBoss(entity) ? 'staff boss' : null,
    foe?.quest ? 'quest' : null,
    entity.wildFoe === true ? `tier ${entity.wildRing}` : null,
    entity.wildGiant === true ? 'greater giant' : null,
  ].filter(Boolean);
}

/** A foe's kind as a line names it; a body carried from another room names its kind as `mobileType`. @param {any} foe */
function kindOf(foe) {
  if (!foe) return 'no foe';
  const type = foe.t ?? foe.mobileType;
  return enemyDisplayName(type) ?? `foe ${type}`;
}

/** A foe as a line describes it: its kind, marks, level, health and the scales it was built with. @param {any} foe */
export function foeOf(foe) {
  const entity = foe?.entity ?? {};
  const progression = entity.progression ?? null;
  return {
    kind: kindOf(foe),
    type: foe?.t ?? null,
    marks: marksOf(foe),
    level: entity.level ?? null,
    health: entity.maxHealth ?? null,
    damageScale: rounded(Number.isFinite(entity.damageScale) ? entity.damageScale : 1),
    ...(entity.fewestHits > 1 ? { fewestHits: rounded(entity.fewestHits) } : {}),
    ...(entity.groupSize > 1 ? { group: entity.groupSize } : {}),
    place: Number.isFinite(progression?.place) ? rounded(progression.place) : null,
    hero: progression?.hero ?? null,
  };
}

/** What a seat's record wears, slot by slot: each piece's kind, metal and rarity. @param {any} sheet */
function wornOf(sheet) {
  let slots = null;
  try {
    slots = equipTableOf(sheet);
  } catch {
    return [];
  }
  const worn = [];
  for (const [index, item] of Object.entries(slots ?? {})) {
    if (!item || typeof item !== 'object' || item.templateIndex == null) continue;
    worn.push({ slot: SLOT_NAMES.get(Number(index)) ?? index, item: templateByIndex(item.templateIndex)?.name ?? item.name ?? null, metal: materialName(item) || null, rarity: item.rarity ?? null });
  }
  return worn;
}

/** The level a seat plays at, as its lines say it. @param {any} seat @returns {number | null} */
const levelOf = (seat) => seat?.level ?? seat?.sheet?.level ?? null;

/**
 * A seat as a line names it: its realm character's id (the relay's lines name a character by it), its name, level,
 * Renown and most health, and with `build` its career, attributes, skills and worn pieces.
 * @param {any} seat @param {number | null | undefined} health @param {boolean} build
 */
function whoOf(seat, health, build) {
  const sheet = seat?.sheet ?? null;
  const who = { id: seat?.ci ?? null, name: seat?.name ?? '?', level: levelOf(seat), renown: seat?.renown ?? null, health: health ?? sheet?.maxHealth ?? null };
  if (!build || !sheet) return who;
  return { ...who, career: sheet.career?.name ?? null, stats: sheet.stats ?? null, skills: Array.isArray(sheet.skills) ? sheet.skills : null, worn: wornOf(sheet) };
}

/** The room's place terms its foes were scaled by. @param {any} room */
function placeOf(room) {
  const terms = termsOf(room);
  return { place: rounded(terms.place), share: rounded(terms.share) };
}

/** The places a `harm` or `death` line can name: Cyrodiil and the sea's zone by their ground's own key. */
export const HARM_PLACES = Object.freeze({ dungeon: 'dungeon', openWorld: 'open world', cyrodiil: 'Cyrodiil', sea: 'sea zone', building: 'building' });

/**
 * Where in the world a room is (HARM_PLACES), in the words a dashboard sorts by: Cyrodiil (its halls too), the open sea's zone, a
 * dungeon, a building or the open world. @param {any} room
 */
function whereOf(room) {
  const tier = roomTier(room.key, room.level);
  if (tier) return HARM_PLACES[tier.ground];
  const key = String(room.key ?? '');
  if (key.startsWith('dungeon:')) return HARM_PLACES.dungeon;
  return key.startsWith('interior:') || room.level?.location?.building ? HARM_PLACES.building : HARM_PLACES.openWorld;
}

/** What a source is ranked as: an elite, a champion, a boss, a plain foe, or no enemy at all. @param {any} source */
function rankOf({ foe = null, marks = [] }) {
  if (foe == null) return 'no enemy';
  if (marks.includes('elite')) return 'elite';
  if (marks.some((/** @type {string} */ mark) => mark.startsWith('champion'))) return 'champion';
  return marks.includes('boss') || marks.includes('staff boss') ? 'boss' : 'plain';
}

/** What a blow's or a tally's source is, in the words the `harm` and `death` lines share. @param {any} source */
const harmSourceOf = (source) => ({ source: source.foe ?? source.cause ?? NOT_NAMED, attack: source.how, rank: rankOf(source) });

// ---- tallies ---------------------------------------------------------------------------------------------------

/** Adds `change` to the step `name` of `steps`. @param {Record<string, number>} steps @param {string} name @param {number} change */
function addStep(steps, name, change) {
  if (!change) return;
  steps[name] = (steps[name] ?? 0) + change;
}

/** The tally of `source` in `tallies`, made on its first blow. @param {Map<string, any>} tallies @param {any} source */
function tallyIn(tallies, source) {
  const key = JSON.stringify(source);
  let tally = tallies.get(key);
  if (!tally) tallies.set(key, (tally = { source, blows: 0, hits: 0, misses: 0, crits: 0, backstabs: 0, rolled: 0, steps: {}, landed: 0, most: 0, kills: 0, outcomes: {} }));
  return tally;
}

/** Adds one blow to a tally, and remembers the tally on the blow, for a guard allowed later. @param {any} tally @param {any} blow */
function addBlow(tally, blow) {
  tally.blows++;
  if (blow.hit) tally.hits++;
  else tally.misses++;
  if (blow.crit) tally.crits++;
  if (blow.backstab) tally.backstabs++;
  tally.rolled += blow.rolled;
  tally.landed += blow.landed;
  tally.most = Math.max(tally.most, blow.landed);
  for (const [name, change] of Object.entries(blow.steps)) addStep(tally.steps, name, change);
  for (const [name, count] of Object.entries(blow.outcomes ?? {})) tally.outcomes[name] = (tally.outcomes[name] ?? 0) + count;
  blow.tallies.push(tally);
}

/** The health the blows of `tallies` took together. @param {Map<string, any>} tallies */
const landedIn = (tallies) => rounded([...tallies.values()].reduce((total, tally) => total + tally.landed, 0));

/** The tallies as a line carries them, the most damage first. @param {Map<string, any>} tallies */
function talliesOut(tallies) {
  return [...tallies.values()]
    .sort((a, b) => b.landed - a.landed)
    .map((tally) => {
      const steps = Object.fromEntries(Object.entries(tally.steps).map(([name, change]) => [name, rounded(change)]));
      const outcomes = Object.keys(tally.outcomes).length ? { outcomes: tally.outcomes } : {};
      // only a player's blows backstab, so a tally says its count only when it has one
      const backstabs = tally.backstabs ? { backstabs: tally.backstabs } : {};
      return { ...tally.source, blows: tally.blows, hits: tally.hits, misses: tally.misses, crits: tally.crits, ...backstabs, rolled: rounded(tally.rolled), steps, landed: rounded(tally.landed), most: rounded(tally.most), kills: tally.kills, ...outcomes };
    });
}

/** A blow as a death's line carries it. @param {any} blow @param {number} nowMs */
const blowOut = (blow, nowMs) => ({
  secondsBefore: rounded((nowMs - blow.at) / 1000),
  ...blow.source,
  foe: blow.foe,
  rolled: rounded(blow.rolled),
  steps: Object.fromEntries(Object.entries(blow.steps).map(([name, change]) => [name, rounded(/** @type {number} */ (change))])),
  landed: rounded(blow.landed),
  hit: blow.hit,
  crit: blow.crit,
});

/** A blow begun: the source it came from, what it rolled, and nothing landed yet. @param {any} source @param {number} nowMs */
const newBlow = (source, nowMs) => ({ at: nowMs, source, foe: null, rolled: 0, steps: /** @type {Record<string, number>} */ ({}), landed: 0, hit: false, crit: false, backstab: false, outcomes: null, tallies: /** @type {any[]} */ ([]) });

// ---- visits and fights -----------------------------------------------------------------------------------------

/** Each seat's visit to its room: what it dealt and took, its kills, deaths and time in the fight. */
const visits = new WeakMap();
/** Each foe's fight: what it took and dealt since its first blow, and who fought it. */
const fights = new WeakMap();
/** The balance blow of each blow the seats' counts hold (seatVitals.js), for the guards allowed against it later. */
const countedBlows = new WeakMap();

/**
 * The visit of `seat` to its room, begun at the first thing the log heard of it: what it dealt and took (`otherTaken`
 * what no foe dealt, by its cause), its kills and the Renown they paid, each death and what followed it, the health it regained and what gave it, what it drank
 * and used, the pools it spent, its skill uses and its loot.
 * @param {any} seat
 */
function visitOf(seat) {
  let visit = visits.get(seat);
  if (!visit)
    visits.set(
      seat,
      (visit = {
        firstFightMs: null,
        lastFightMs: null,
        fightMs: 0,
        dealt: new Map(),
        taken: new Map(),
        kills: 0,
        renown: 0,
        recent: [],
        deaths: [],
        regained: 0,
        heals: {},
        used: {},
        spent: { magicka: 0, fatigue: 0 },
        skillUses: {},
        looted: new Map(),
        otherTaken: new Map(),
      }),
    );
  return visit;
}

/**
 * A blow given or taken at `nowMs`: a quiet under FIGHT_GAP_MS since the last one counts as time in the fight, and
 * the first blow after a death's rise marks the seat back in the fight.
 * @param {any} visit @param {number} nowMs
 */
function fought(visit, nowMs) {
  visit.firstFightMs ??= nowMs;
  if (visit.lastFightMs != null && nowMs - visit.lastFightMs <= FIGHT_GAP_MS) visit.fightMs += nowMs - visit.lastFightMs;
  visit.lastFightMs = nowMs;
  const death = visit.deaths.at(-1);
  if (death?.roseAt != null && death.backAt == null) death.backAt = nowMs;
}

/** Adds `amount` to `name` in a plain record of sums. @param {Record<string, number>} sums @param {string} name @param {number} amount */
function addTo(sums, name, amount) {
  sums[name] = (sums[name] ?? 0) + amount;
}

/**
 * What a kill paid its killer, as the game server told the character's home (seatEvents.js tellKill, `paid` its
 * event): the kill's Renown before the home's caps, with its partymates' bonus, the Tribute's gold and whether it was
 * a hunter's mark. Null where no home heard it.
 * @param {any} seat @param {any} foe @param {any} paid
 */
function paysOf(seat, foe, paid) {
  if (!seat || !paid) return null;
  const party = paid.p ?? 1;
  return { renown: renownPartyXp(renownKillXp(paid.l ?? foe?.entity?.level ?? 1, seat.renown ?? null), party), party, tribute: paid.tg ?? 0, huntersMark: paid.hm === 1 };
}

/**
 * The body of `foe` burnt, so it never gets up again: what the kill paid `killer`, whose line at its fall paid nothing
 * (killPay.js). `burner` is the seat whose spell burnt it, `paid` as paysOf has it.
 * @param {any} room @param {any} foe @param {any} killer @param {any} burner @param {any} paid
 */
export function noteBodyBurnt(room, foe, killer, burner, paid) {
  const pays = paysOf(killer, foe, paid);
  if (pays) visitOf(killer).renown += pays.renown;
  room.log?.(BALANCE_LINE + JSON.stringify({ kind: 'burn', room: room.key, ...placeOf(room), foe: foeOf(foe), killer: whoOf(killer, killer.vitals?.max, false), burner: burner.name ?? '?', pays }));
}

/** The fight of `foe`, begun at its first blow. @param {any} foe @param {number} nowMs */
function fightOf(foe, nowMs) {
  let fight = fights.get(foe);
  if (!fight) fights.set(foe, (fight = { firstMs: nowMs, taken: new Map(), dealt: new Map(), fighters: new Set() }));
  return fight;
}

/**
 * A blow on a foe, summed into the foe's fight and the striking seat's visit; a kill writes the foe's line, with what
 * it paid its killer (`paid`, the kill's event, paysOf).
 */
function commitOnFoe(/** @type {any} */ room, /** @type {any} */ foe, /** @type {any} */ seat, /** @type {any} */ blow, /** @type {boolean} */ killed, /** @type {number} */ nowMs, /** @type {any} */ paid = null) {
  const fight = fightOf(foe, nowMs);
  addBlow(tallyIn(fight.taken, blow.source), blow);
  let visit = null;
  if (seat) {
    fight.fighters.add(seat.name ?? '?');
    visit = dealtBy(seat, blow, nowMs);
  }
  if (!killed) return;
  for (const tally of blow.tallies) tally.kills++;
  const pays = paysOf(seat, foe, paid);
  if (visit) {
    visit.kills++;
    visit.renown += pays?.renown ?? 0;
  }
  fights.delete(foe);
  room.log?.(
    BALANCE_LINE +
      JSON.stringify({
        kind: 'kill',
        room: room.key,
        ...placeOf(room),
        foe: foeOf(foe),
        seconds: rounded((nowMs - fight.firstMs) / 1000),
        killer: seat ? whoOf(seat, seat.vitals?.max, false) : null,
        killedBy: blow.source,
        pays,
        fighters: [...fight.fighters],
        taken: talliesOut(fight.taken),
        dealt: talliesOut(fight.dealt),
      }),
  );
}

/** A seat's blow, summed into what its visit dealt. Answers the visit. */
function dealtBy(/** @type {any} */ seat, /** @type {any} */ blow, /** @type {number} */ nowMs) {
  const visit = visitOf(seat);
  fought(visit, nowMs);
  addBlow(tallyIn(visit.dealt, blow.source), blow);
  return visit;
}

/** A blow on a seat, summed into its visit and the striking foe's fight, and kept for its death's line. */
function commitOnSeat(/** @type {any} */ seat, /** @type {any} */ foe, /** @type {any} */ blow, /** @type {any} */ ownSource, /** @type {number} */ nowMs) {
  const visit = visitOf(seat);
  fought(visit, nowMs);
  addBlow(tallyIn(visit.taken, blow.source), blow);
  if (foe) addBlow(tallyIn(fightOf(foe, nowMs).dealt, ownSource), blow);
  visit.recent.push(blow);
  if (visit.recent.length > RECENT_BLOWS_KEPT) visit.recent.shift();
}

// ---- the hooks -------------------------------------------------------------------------------------------------

/**
 * A blow that came to foe `foe` through the room's one landing (foes.js _land). `dmg` is what came, `struck`, `limited`
 * and `taken` what a boss's traits, the fewest hits that fell the foe and a staff boss's share left of it, `spared` a
 * revenant that took no health, `reached` what the landing answered and `killed` whether the foe fell to it. `how` and
 * `source` name what struck (sourceOf). `paid` is the kill's event its home was told (paysOf). A spell's blow while its
 * landing is open belongs to that landing. A seat's ally (`ally`) is no foe the balance weighs: its blows are left out.
 * @param {any} room the room's foes @param {any} foe @param {any} seat the striker, or null for nobody's blow
 * @param {{ dmg: number, how: any, source: any, struck: number, limited?: number, taken: number, spared: boolean, reached: number, killed: boolean, ally?: boolean, paid?: any }} landing
 * @param {number} nowMs
 */
export function noteFoeStruck(room, foe, seat, { dmg, how, source, struck, limited = struck, taken, spared, reached, killed, ally = false, paid = null }, nowMs) {
  if (ally) return;
  /** @type {Record<string, number>} */
  const steps = {};
  addStep(steps, 'boss', struck - dmg);
  addStep(steps, 'fewestHits', limited - struck);
  addStep(steps, 'staffBoss', taken - limited);
  if (spared) addStep(steps, 'revenant', -taken);
  const landed = spared ? 0 : reached;
  const landing = openLanding;
  if (how?.kind === 'spell' && source?.spell && landing && landing.target === foe) {
    landing.incoming += dmg;
    for (const [name, change] of Object.entries(steps)) addStep(landing.blow.steps, name, change);
    landing.blow.landed += landed;
    landing.killed ||= killed;
    landing.paid ??= paid;
    return;
  }
  const blow = rolledBlowOn(foe, how, source, dmg, nowMs);
  for (const [name, change] of Object.entries(steps)) addStep(blow.steps, name, change);
  blow.landed = landed;
  commitOnFoe(room, foe, seat, blow, killed, nowMs, paid);
}

/**
 * A blow on `foe`, named by what struck it (sourceOf), at `dmg` as its striker weighed it. A rolled kind takes the
 * roll that just struck the foe, with its steps, and the technique or shape between that roll and `dmg`.
 * @param {any} foe @param {any} how @param {any} source @param {number} dmg @param {number} nowMs
 */
function rolledBlowOn(foe, how, source, dmg, nowMs) {
  const blow = newBlow(sourceOf(how, source), nowMs);
  const resolution = ROLLED_KINDS.has(blow.source.how) ? resolutionOn(foe.entity) : null;
  blow.rolled = resolution?.rolled ?? dmg;
  blow.hit = resolution ? resolution.damage > 0 : dmg > 0;
  blow.crit = !!resolution?.critical;
  blow.backstab = !!resolution?.backstab;
  if (!resolution) return blow;
  for (const [name, change] of resolution.steps ?? []) addStep(blow.steps, name, change);
  addStep(blow.steps, blow.source.how === 'companion' ? 'shape' : 'technique', dmg - resolution.damage);
  if (resolution.shieldBlocked) blow.outcomes = { shieldBlocked: 1 };
  return blow;
}

/**
 * A seat's blow or shot whose own roll felled `foe` first (foes.js blowOnFelledFoe): a strike spell or a follow-up
 * that rode the roll took the last health and wrote the kill. The blow counts in its striker's visit as it rolled,
 * with nothing landed: its `felledFirst` step cuts it to 0, and its outcome of that name counts it. The foe took none
 * of it, so no fight holds it. A seat's ally is left out, as noteFoeStruck leaves it. `dmg` is the blow as its striker
 * weighed it, `how` and `source` as the landing had them. @param {any} foe @param {any} seat @param {number} nowMs
 * @param {{ dmg: number, how: any, source?: any, ally?: boolean }} felled
 */
export function noteFelledBlow(foe, seat, { dmg, how, source = null, ally = false }, nowMs) {
  if (ally || !seat) return;
  const blow = rolledBlowOn(foe, how, source, dmg, nowMs);
  addStep(blow.steps, FELLED_FIRST, -dmg);
  blow.outcomes = { ...blow.outcomes, [FELLED_FIRST]: 1 };
  dealtBy(seat, blow, nowMs);
}

/**
 * A foe's blow or shaft at a seat as the seat's count took it (seatVitals.js harm): `dmg` as the foe rolled it,
 * `scaled` after the foe's own scale, `raw` after the most one hit of a dungeon's foe takes, and `counted` after the
 * guard that keeps a full count from one blow, 0 for a miss.
 * `counted` is the count's record of it, which the seat's guards are allowed against later (noteGuarded). A spell's
 * blow belongs to the spell landing open on the seat.
 * @param {any} room the room's foes @param {any} seat @param {any} foe
 * @param {{ dmg: number, scaled?: number, raw: number, counted: number, attack: string, spell: boolean, countedBlow: any }} blow
 * @param {number} nowMs
 */
export function noteSeatStruck(room, seat, foe, { dmg, raw, scaled = raw, counted, attack, spell, countedBlow }, nowMs) {
  const landing = openLanding;
  if (spell && landing && landing.seat === seat && landing.target === null) {
    landing.incoming += raw;
    addStep(landing.blow.steps, 'oneHitGuard', counted - raw);
    landing.blow.landed += counted;
    if (countedBlow) countedBlows.set(countedBlow, landing.blow);
    return;
  }
  const own = { how: attack };
  const blow = newBlow({ ...own, foe: kindOf(foe), marks: marksOf(foe) }, nowMs);
  blow.foe = foeOf(foe);
  const resolution = resolutionOn(seat.sheet);
  blow.rolled = resolution?.rolled ?? dmg;
  blow.hit = dmg > 0;
  blow.crit = !!resolution?.critical;
  if (resolution) {
    for (const [name, change] of resolution.steps ?? []) addStep(blow.steps, name, change);
    addStep(blow.steps, 'partyAndTelegraph', dmg - resolution.damage);
    blow.outcomes = outcomesOf(resolution);
  }
  addStep(blow.steps, 'foeScale', scaled - dmg);
  addStep(blow.steps, 'blowLimit', raw - scaled);
  addStep(blow.steps, 'oneHitGuard', counted - raw);
  blow.landed = counted;
  if (countedBlow) countedBlows.set(countedBlow, blow);
  commitOnSeat(seat, foe, blow, own, nowMs);
}

/** What a foe's rolled blow at a seat came to past its roll, as the tallies count them: a shield's block, and the
 *  seat's Dodging dodging a hit or letting the blow graze. Null for none. @param {any} resolution */
function outcomesOf(resolution) {
  const outcomes = {
    ...(resolution.shieldBlocked ? { shieldBlocked: 1 } : {}),
    ...(resolution.dodged ? { dodged: 1 } : {}),
    ...(resolution.grazed ? { grazed: 1 } : {}),
  };
  return Object.keys(outcomes).length ? outcomes : null;
}

/** How a foe's page harm is named as a source, by its kind (GS_PAGE_HARM). */
const PAGE_HARM_HOW = Object.freeze({ [GS_PAGE_HARM.spell]: 'spell', [GS_PAGE_HARM.round]: 'spellRound', [GS_PAGE_HARM.blow]: 'blow', [GS_PAGE_HARM.thorns]: 'thorns', [GS_PAGE_HARM.bleed]: 'bleed' });

/**
 * The foe a page harm names: the room's own foe when its id and type match, else a description from what the page
 * said of it, with no marks and no health, since the page does not say them.
 * @param {any} room the room's foes @param {import('../../src/net/gsPageHarms.js').GsPageHarm} harm
 * @returns {{ foe: any, described: any }}
 */
function pageHarmFoe(room, harm) {
  const held = harm.i == null ? null : harm.xs === 1 ? room.rest?.get?.(harm.i) : room.foes?.[harm.i];
  if (held && (harm.t == null || held.t === harm.t)) return { foe: held, described: foeOf(held) };
  const type = harm.t ?? null;
  const kind = type == null ? 'a foe' : (enemyDisplayName(type) ?? `foe ${type}`);
  return { foe: null, described: { kind, type, marks: [], level: harm.l ?? null, health: null, damageScale: rounded(harm.d ?? 1), place: null, hero: null } };
}

/**
 * The harm a seat's page landed on it itself since its last report (seatVitals.js report, gsPageHarms.js): a foe's
 * spell or round the page landed, the blow of a foe the page runs, a foe's thorns or bleed, or a harm no foe dealt, by
 * its cause. Each is logged as the page said it, with `via: 'page'`: its roll and steps are the health it took, since
 * the page does not say them. A foe's harm counts as damage taken, and as its foe's damage dealt when the room holds
 * that foe; a harm no foe dealt counts apart, and both are kept for a death's line.
 * @param {any} room the room's foes @param {any} seat
 * @param {import('../../src/net/gsPageHarms.js').GsPageHarm[]} harms
 * @param {number} nowMs
 */
export function notePageHarms(room, seat, harms, nowMs) {
  if (!seat) return;
  const visit = visitOf(seat);
  for (const harm of harms) {
    const how = PAGE_HARM_HOW[harm.k];
    if (!how) {
      const cause = harmCauseName(harm.c);
      const blow = newBlow({ how: 'other', ...(cause ? { cause } : {}), via: 'page' }, nowMs);
      Object.assign(blow, { rolled: harm.n, landed: harm.n, hit: true });
      addBlow(tallyIn(visit.otherTaken, blow.source), blow);
      visit.recent.push(blow);
      if (visit.recent.length > RECENT_BLOWS_KEPT) visit.recent.shift();
      continue;
    }
    const { foe, described } = pageHarmFoe(room, harm);
    const spell = harm.k === GS_PAGE_HARM.spell && harm.sp != null ? room.spells?.book?.get?.(harm.sp) : null;
    /** @type {Record<string, any>} */
    const own = { how };
    if (harm.k === GS_PAGE_HARM.spell) Object.assign(own, { with: spell?.name ?? 'a spell', element: elementName(spell?.element ?? harm.el), effects: effectsOf(spell) });
    else if (harm.k === GS_PAGE_HARM.round) own.element = elementName(harm.el);
    own.via = 'page';
    const blow = newBlow({ how, foe: described.kind, marks: described.marks, ...own }, nowMs);
    Object.assign(blow, { foe: described, rolled: harm.n, landed: harm.n, hit: true });
    commitOnSeat(seat, foe, blow, own, nowMs);
  }
}

/**
 * The guards a seat's claims were allowed against one of its counted blows (seatVitals.js _claims): `steps` each
 * guard's `[code, kept]`, `back` the health they gave back, `raised` what a death save or mercy raised the count by.
 * The blow's tallies take the same steps, and what it landed falls by what came back.
 * @param {any} countedBlow the count's record of the blow @param {{ steps: number[][], back: number, raised: number }} guarded
 */
export function noteGuarded(countedBlow, { steps, back, raised }) {
  const blow = countedBlows.get(countedBlow);
  if (!blow) return;
  countedBlows.delete(countedBlow);
  const change = (/** @type {string} */ name, /** @type {number} */ amount) => {
    addStep(blow.steps, name, amount);
    for (const tally of blow.tallies) addStep(tally.steps, name, amount);
  };
  for (const [code, kept] of steps) change(GUARD_NAMES.get(code) ?? `guard ${code}`, -kept);
  if (raised > 0) change('deathSave', raised);
  const lost = back + Math.max(0, raised);
  if (!(lost > 0)) return;
  blow.landed -= lost;
  for (const tally of blow.tallies) tally.landed -= lost;
}

/**
 * Runs `land`, one spell's landing, and sums it as one blow: a seat's spell on foe `target`, or foe `foe`'s spell on
 * `seat` (`target` null). While it runs, the magnitudes its damage effects roll and the blows it lands are its own.
 * The blow's roll is those magnitudes; `save` is what the target's saving throw took off them, `spellScale` what the
 * caster's scales and the target's stagger made of the rest, and the landing's own steps come after. `outcomeOf`
 * reads `land`'s answer: whether the spell landed at all, and the effects the target turned aside. Answers `land`'s.
 * @template T
 * @param {any} room the room's foes
 * @param {{ seat: any, target: any, foe: any, spell: any, via: string }} spellLanding `via` is `cast`, `strike` or `foe`
 * @param {() => T} land
 * @param {(answer: T | null) => { landed: boolean, resisted?: number, reflected?: number, absorbed?: number }} outcomeOf
 * @returns {T}
 */
export function withSpellLanding(room, { seat, target, foe, spell, via }, land, outcomeOf) {
  const nowMs = room.nowMs;
  const source = target ? spellSource(spell, via) : { how: 'spell', foe: kindOf(foe), marks: marksOf(foe), with: spell?.name ?? 'a spell', element: elementName(spell?.element), effects: effectsOf(spell) };
  const blow = newBlow(source, nowMs);
  if (!target) blow.foe = foeOf(foe);
  const landing = { seat, target, foe, blow, rolled: 0, saved: 0, incoming: 0, killed: false, paid: null, outer: openLanding };
  openLanding = landing;
  /** @type {T | null} */
  let answer = null;
  try {
    answer = land();
    return answer;
  } finally {
    openLanding = landing.outer;
    closeLanding(room, landing, outcomeOf(answer));
  }
}

/** A spell landing's blow, summed once `land` has run (withSpellLanding). */
function closeLanding(/** @type {any} */ room, /** @type {any} */ landing, /** @type {{ landed: boolean, resisted?: number, reflected?: number, absorbed?: number }} */ outcome) {
  const { blow } = landing;
  blow.rolled = landing.rolled > 0 ? landing.rolled : landing.incoming;
  if (landing.rolled > 0) {
    addStep(blow.steps, 'save', landing.saved - landing.rolled);
    addStep(blow.steps, 'spellScale', landing.incoming - landing.saved);
  }
  blow.hit = !!outcome.landed;
  const turned = Object.entries({ resisted: outcome.resisted ?? 0, reflected: outcome.reflected ?? 0, absorbed: outcome.absorbed ?? 0 }).filter(([, count]) => count > 0);
  if (turned.length) blow.outcomes = Object.fromEntries(turned);
  if (landing.target) return commitOnFoe(room, landing.target, landing.seat, blow, landing.killed, blow.at, landing.paid);
  const own = { how: 'spell', with: blow.source.with, element: blow.source.element, effects: blow.source.effects };
  return commitOnSeat(landing.seat, landing.foe, blow, own, blow.at);
}


/** What took the most health of `blows` together, as harmSourceOf names it, and how much. @param {any[]} blows */
function mostHarmful(blows) {
  const sums = new Map();
  for (const blow of blows) {
    const named = harmSourceOf(blow.source);
    const key = JSON.stringify(named);
    sums.set(key, { ...named, landed: (sums.get(key)?.landed ?? 0) + blow.landed });
  }
  const [most] = [...sums.values()].sort((a, b) => b.landed - a.landed);
  return most?.landed > 0 ? { ...most, landed: rounded(most.landed) } : { ...harmSourceOf({ how: 'other' }), landed: 0 };
}

/**
 * A seat's death (seatVitals.js _die): a line with the character and its build, what its count held, and every blow
 * on it in the DEATH_LOOK_MS before, each with its foe, roll and steps. What took the most health of those blows is
 * named beside them in single fields, as a `harm` line names it. Its visit keeps the death, for what follows it.
 * @param {any} room the room's foes @param {any} seat @param {{ why: string, count: number, max: number }} death @param {number} nowMs
 */
export function noteSeatDied(room, seat, { why, count, max }, nowMs) {
  if (!seat) return;
  const visit = visitOf(seat);
  visit.deaths.push({ at: nowMs, rose: null, roseAt: null, backAt: null });
  const blows = visit.recent.filter((/** @type {any} */ blow) => nowMs - blow.at <= DEATH_LOOK_MS);
  room.log?.(
    BALANCE_LINE +
      JSON.stringify({ kind: 'death', room: room.key, where: whereOf(room), ...placeOf(room), playerLevel: levelOf(seat), ...mostHarmful(blows), why, count: rounded(count), who: whoOf(seat, max, true), blows: blows.map((/** @type {any} */ blow) => blowOut(blow, nowMs)) }),
  );
}

/**
 * A dead seat stood again in its room (seatVitals.js _rise, _rejoined): `how` says how (the starting dungeon's rise,
 * a mate's Resurrect, a page that came back), `health` what it stood at. Its next blow, given or taken, is its return
 * to the fight (fought).
 * @param {any} seat @param {string} how @param {number} health @param {number} nowMs
 */
export function noteSeatRose(seat, how, health, nowMs) {
  const death = visitOf(seat).deaths.at(-1);
  if (!death || death.roseAt != null) return;
  Object.assign(death, { rose: how, roseAt: nowMs, health });
}

/** Health the seat's count took back at its page's report (seatVitals.js report), whatever gave it. @param {any} seat @param {number} amount */
export function noteHealthRegained(seat, amount) {
  if (amount > 0) visitOf(seat).regained += amount;
}

/**
 * A heal the server saw a cause for (seatVitals.js heal, healCast): `cause` names it (`leech`, `onKill`, `weapon`,
 * `vampiric`, `path`, `server spell`, a heal spell's name), `amount` what it gave, as far as the count lacked it.
 * @param {any} seat @param {string} cause @param {number} amount
 */
export function noteHealed(seat, cause, amount) {
  if (amount > 0) addTo(visitOf(seat).heals, cause, amount);
}

/** A potion drunk or an item used for its pools (seatVitals.js report), counted by `kind` and its name. @param {any} seat @param {string} kind @param {string} name */
export function noteUsed(seat, kind, name) {
  const used = visitOf(seat).used;
  addTo((used[kind] ??= {}), name, 1);
}

/** An item used for its pools (seatVitals.js _used): a tonic, a food, a Welkynd Stone, by its template's name. @param {any} seat @param {number} templateIndex */
export function noteItemUsed(seat, templateIndex) {
  noteUsed(seat, 'item', templateByIndex(templateIndex)?.name ?? `template ${templateIndex}`);
}

/** Magicka (`m`) or fatigue (`f`) the seat spent (seatVitals.js spent). @param {any} seat @param {string} pool @param {number} amount */
export function noteSpent(seat, pool, amount) {
  if (!(amount > 0)) return;
  const spent = visitOf(seat).spent;
  if (pool === 'm') spent.magicka += amount;
  else if (pool === 'f') spent.fatigue += amount;
}

/** Uses of skill `skill` the seat earned (seatEvents.js tallyUse), weighed as its home weighs them. @param {any} seat @param {number} skill @param {number} uses */
export function noteSkillUse(seat, skill, uses) {
  if (uses > 0) addTo(visitOf(seat).skillUses, SKILL_BY_ID.get(skill) ?? `skill ${skill}`, uses);
}

/**
 * Loot the seat was granted (loot.js _grant), from the body of `foe` or from a pile (`foe` null): summed by where it
 * came from, as gold, pieces, their worth and the pieces by rarity.
 * @param {any} seat @param {any} foe @param {{ gold: number, item: any, worth: number }} take
 */
export function noteLooted(seat, foe, { gold, item, worth }) {
  const source = foe ? { from: kindOf(foe), marks: marksOf(foe) } : { from: 'a pile', marks: [] };
  const looted = visitOf(seat).looted;
  const key = JSON.stringify(source);
  let loot = looted.get(key);
  if (!loot) looted.set(key, (loot = { ...source, gold: 0, pieces: 0, worth: 0, rarities: {} }));
  loot.gold += gold;
  loot.worth += worth;
  if (!item) return;
  loot.pieces++;
  addTo(loot.rarities, item.rarity ?? 'common', 1);
}

/**
 * A room's foes stood (foes.js _stand): a line with its place, the group and the seat they stood for and its hero
 * threat (`scale`, seatChallenge.js seatScaleOf), and the roster by kind, level and marks: how many, how many lie dead
 * from before, their health and their blows' scale on the average.
 * @param {any} room the room's foes @param {any} seat the seat the room stood for, or null @param {any[]} foes @param {any} scale
 */
export function noteRoomStood(room, seat, foes, scale) {
  if (!foes.length) return;
  const groups = new Map();
  for (const foe of foes) {
    const entity = foe.entity ?? {};
    const [kind, level, marks] = [kindOf(foe), entity.level ?? null, marksOf(foe)];
    const key = JSON.stringify([kind, level, marks]);
    let group = groups.get(key);
    if (!group) groups.set(key, (group = { kind, level, marks, count: 0, dead: 0, health: 0, damageScale: 0 }));
    group.count++;
    if (foe.dead) group.dead++;
    group.health += entity.maxHealth ?? 0;
    group.damageScale += Number.isFinite(entity.damageScale) ? entity.damageScale : 1;
  }
  const roster = [...groups.values()].sort((a, b) => b.count - a.count).map((group) => ({ ...group, health: rounded(group.health / group.count), damageScale: rounded(group.damageScale / group.count) }));
  const hero = scale?.hero ? { damage: rounded(scale.hero.damage), health: rounded(scale.hero.health), missCut: scale.hero.missCut ?? 0, level: scale.hero.level, renown: scale.hero.renown } : null;
  room.log?.(
    BALANCE_LINE +
      JSON.stringify({ kind: 'room', room: room.key, ...placeOf(room), far: room.farGrade ?? 0, level: room.playerLevel ?? null, group: room.group?.size ?? 1, for: seat ? whoOf(seat, seat.vitals?.max, false) : null, hero, standing: scale?.standing ?? null, foes: roster }),
  );
}

/** A room's foes rose to stand for a group of `size` (groupStand.js). @param {any} room the room's foes @param {number} size */
export function noteGroupRaised(room, size) {
  room.log?.(BALANCE_LINE + JSON.stringify({ kind: 'group', room: room.key, ...placeOf(room), far: room.farGrade ?? 0, level: room.playerLevel ?? null, group: size }));
}

/** A record of sums with each sum at two places. @param {Record<string, number>} sums */
const roundedSums = (sums) => Object.fromEntries(Object.entries(sums).map(([name, sum]) => [name, rounded(sum)]));

/** Seconds from `fromMs` to `toMs`, or null where either is unknown. @param {number | null} fromMs @param {number | null} toMs */
const secondsBetween = (fromMs, toMs) => (fromMs == null || toMs == null ? null : rounded((toMs - fromMs) / 1000));

/**
 * The `harm` lines of a visit: one for each foe or cause that took the seat's health, by its attack and rank, the most
 * damage first. Every field is a single value, so a query can sum the lines by any of them, which it cannot do with
 * the lists of the visit's own line. `share` is the damage in whole health bars of this seat, so players of every level
 * weigh alike. `visits` is 1 on a source's first line and 0 on its others: its sum is the visits that source hurt.
 * @param {any} room the room's foes @param {any} seat @param {any} visit
 */
function writeHarmLines(room, seat, visit) {
  /** @type {Map<string, any>} */
  const harms = new Map();
  for (const tally of [...visit.taken.values(), ...visit.otherTaken.values()]) {
    if (!(tally.landed > 0)) continue;
    const named = harmSourceOf(tally.source);
    const key = JSON.stringify(named);
    const harm = harms.get(key) ?? { ...named, hits: 0, blows: 0, landed: 0, most: 0 };
    harms.set(key, { ...harm, hits: harm.hits + tally.hits, blows: harm.blows + tally.blows, landed: harm.landed + tally.landed, most: Math.max(harm.most, tally.most) });
  }
  const health = seat.vitals?.max ?? seat.sheet?.maxHealth ?? 0;
  const where = whereOf(room);
  const told = new Set();
  for (const harm of [...harms.values()].sort((a, b) => b.landed - a.landed).slice(0, HARM_LINES_MOST)) {
    const line = {
      kind: 'harm',
      room: room.key,
      where,
      id: seat.ci ?? null,
      playerLevel: levelOf(seat),
      ...harm,
      landed: rounded(harm.landed),
      most: rounded(harm.most),
      share: health > 0 ? thousandths(harm.landed / health) : 0,
      mostShare: health > 0 ? thousandths(harm.most / health) : 0,
      visits: told.has(harm.source) ? 0 : 1,
    };
    told.add(harm.source);
    room.log?.(BALANCE_LINE + JSON.stringify(line));
  }
}

/**
 * A seat left its room (seats.js seatLeave): a seat that fought or died there writes its visit's line, with its build,
 * its time in the fight, its kills and the Renown they paid, each death and what followed it, what it dealt and took
 * by source, the health no foe took and by what cause, the health it regained and what gave it, what it drank and used,
 * the pools it spent, its skill uses and its loot. Its `harm` lines follow.
 * @param {any} room the room's foes @param {any} seat @param {number} nowMs
 */
export function noteVisitEnded(room, seat, nowMs) {
  const visit = visits.get(seat);
  if (!visit) return;
  visits.delete(seat);
  if (visit.firstFightMs == null && !visit.deaths.length) return;
  const looted = [...visit.looted.values()].map((loot) => ({ ...loot, worth: rounded(loot.worth) }));
  room.log?.(
    BALANCE_LINE +
      JSON.stringify({
        kind: 'visit',
        room: room.key,
        ...placeOf(room),
        who: whoOf(seat, seat.vitals?.max, true),
        secondsFromFirstBlow: secondsBetween(visit.firstFightMs, nowMs),
        fightSeconds: rounded(visit.fightMs / 1000),
        kills: visit.kills,
        renownFromKills: visit.renown,
        deaths: visit.deaths.length,
        afterDeaths: visit.deaths.map((/** @type {any} */ death) => ({
          secondsIn: secondsBetween(visit.firstFightMs, death.at),
          rose: death.rose,
          roseAtHealth: death.health ?? null,
          secondsDown: secondsBetween(death.at, death.roseAt),
          secondsToFightAgain: secondsBetween(death.roseAt, death.backAt),
        })),
        secondsFromLastDeathToLeave: secondsBetween(visit.deaths.at(-1)?.at ?? null, nowMs),
        damageDealt: landedIn(visit.dealt),
        damageTaken: landedIn(visit.taken),
        otherDamageTaken: landedIn(visit.otherTaken),
        healthRegained: rounded(visit.regained),
        heals: roundedSums(visit.heals),
        used: visit.used,
        spent: roundedSums(visit.spent),
        skillUses: roundedSums(visit.skillUses),
        goldLooted: looted.reduce((total, loot) => total + loot.gold, 0),
        worthLooted: rounded(looted.reduce((total, loot) => total + loot.worth, 0)),
        looted,
        dealt: talliesOut(visit.dealt),
        taken: talliesOut(visit.taken),
        otherTaken: talliesOut(visit.otherTaken),
      }),
  );
  writeHarmLines(room, seat, visit);
}
