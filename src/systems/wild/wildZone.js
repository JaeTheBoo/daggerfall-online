// @ts-check
// ═══════════════════════════════════════════════════════════════════
// THE OPEN ZONE (bible/11-Multiplayer/Wild-Zone.md): open PvP with foes four times as strong and loot that pays more the
// deeper a player goes. Its ground is the Eltheric Ocean past Veilhaven's peace (systems/wild/etherWild.js), whose depth
// bands are the zone's four rings.
//
// ONLINE ALONE: offline there is no other player, so no fight between players, no remains and no one to hide from - and
// the zone's harder foes and richer loot are the price and the prize of that danger, so offline the sea is the world's own
// (the death penalty's law, systems/deathPenalty.js: "online mode only").
//
// THIS FILE IS A LEAF: the numbers, the words, and the one live flag the pools read at a spawn (`wildHere`, set by the
// world host each frame). It imports nothing but the text core (itself a leaf), the store lock's leaf and the foe
// strength's leaf, so every pool can read it; a ground registers its own words here (registerZoneWords), so this leaf imports nothing of the sea.
// ═══════════════════════════════════════════════════════════════════
import { t } from '../textManager.js';
import { isLetterOfCredit } from '../peerWord.js'; // BURNT-SAID: the letters a death took, by their worth
import { WILD_STORE_LOCK_MS, noteWildBlow, wildStoreRefusal, storeLockedText } from './wildStoreLock.js'; // AUDIT PVP-EASE L2-1: the combat lock
import { noteOwnerMark } from '../foeStrength.js';

/** A foe's health and its blows in the zone. Elites and champions are built first and then this, so theirs too. */
export const WILD_FOE_HEALTH_MULT = 4;
export const WILD_FOE_DAMAGE_MULT = 4;
/** A foe's blows on Cyrodiil's tiers: half the sea's, since the sea's four times kills characters there many times as
 *  often as a dungeon does. Its health stays the sea's. */
export const CYRODIIL_FOE_DAMAGE_MULT = 2;
/** The tiered grounds: the open sea's rings and Cyrodiil's tiers. */
export const TIER_GROUND = Object.freeze({ sea: 'sea', cyrodiil: 'cyrodiil' });
/**
 * How many times its blows a foe of a tiered ground stands at, before its ring's share.
 * @param {string|null|undefined} ground a TIER_GROUND; any other the sea's.
 * @returns {number}
 */
export const tierFoeDamageMult = (ground) =>
  ground === TIER_GROUND.cyrodiil ? CYRODIIL_FOE_DAMAGE_MULT : WILD_FOE_DAMAGE_MULT;
/**
 * THE RINGS: a pixel's depth into the zone sets its ring, 1 the outer to 4 the heart. A ring's loot - its drop chance,
 * its rarity odds and its gold - is `WILD_RING_LOOT[ring - 1]` times the usual: a quarter more at the edge, twice in the
 * heart. The foes are four times as strong in every ring.
 */
export const WILD_RINGS = 4;
export const WILD_RING_LOOT = Object.freeze([1.25, 1.5, 1.75, 2]);
/** A ring's loot multiplier (1-4; anything else the heart's - a caller that cannot say is never paid less). */
export const wildRingLoot = (ring) => WILD_RING_LOOT[(ring | 0) - 1] ?? WILD_RING_LOOT[WILD_RINGS - 1];
export const wildRingBonus = (ring) => `+${Math.round((wildRingLoot(ring) - 1) * 100)}% loot`;
/** The wait an online PvE death has (ui/deathScreen.js ONLINE_RESPAWN_SECONDS) - and a body lies as long. */
export const WILD_DEATH_HOLD_S = 10;
/** A blow from another player this recent at the death names them the killer (a lingering spell, a foe's last swing
 *  after a player's - the player who brought you down). */
export const WILD_KILL_CREDIT_MS = 10_000;

/** ZONE-WATCH: the open zone's towns post their watch ten times as strong (scenes/world.js guardScale ->
 *  scenes/cityGuards.js stands it on a watchman's health); FOE-BOUNDS reads it (net/foeBounds.js FOE_BOUND.zoneWatch). */
export const ZONE_WATCH_SCALE = 10;

/** A STRANGER is another player in the zone outside my party and my guild - marked within WILD_STRANGER_SEE_M, warned of
 *  within WILD_STRANGER_M, slowing a journey within WILD_STRANGER_SLOW_M, in WILD_STRANGER_RGBA. */
export const WILD_STRANGER_M = 600;
export const WILD_STRANGER_SEE_M = 1500;
export const WILD_STRANGER_SLOW_M = 200;
export const WILD_STRANGER_RGBA = Object.freeze([1, 0.23, 0.18, 1]);

// ── the live flag: where the player stands now ───────────────────────────────────────────────────────────────────────
let _here = false;
let _ring = 0;
let _kind = null;
/** The world host's word each frame: the player stands in the zone, online (scenes/world.js) - and in which ring, and on
 *  which ground (`kind`, the ground that registered its words: 'ether', the Eltheric Ocean past Veilhaven's peace). Every
 *  law of the zone reads the flag alike; only its words read the kind. */
export function setWildHere(on, ring = 0, kind = _defaultKind) {
  _here = !!on;
  _ring = _here ? Math.max(1, Math.min(WILD_RINGS, ring | 0 || WILD_RINGS)) : 0;
  _kind = _here ? kind || _defaultKind : null;
}
/** Does the player stand in the zone now? (The foe pools ask at a spawn, the loot rolls at a death.) */
export const wildHere = () => _here;

// AUDIT PVP-EASE L2-1: THE COMBAT LOCK on storing - a leaf of its own (wildStoreLock.js: the inventory's law asks it, and
// the account Worker bundles that law), re-exported here for the zone's readers.
export { WILD_STORE_LOCK_MS, noteWildBlow, wildStoreRefusal };
/** The ring the player stands in (1 the outer, 4 the heart), 0 outside. */
export const wildRing = () => _ring;
/** The ground of the zone the player stands in, or null outside it. */
export const wildZoneKind = () => _kind;

// ── the tiered ground: where foes and loot go by ring, with or without PvP ──────────────────────────────────────────
// The open sea's rings are the PvP zone's; Cyrodiil's four tiers are rings with no PvP (systems/wild/cyrodiilTiers.js).
// The foe pools and the loot rolls read this flag, never the zone's, so a tier's foes scale where no player may fight.
// Both grounds stand their foes four times as healthy, times the ring's share, in packs four times as many. Their
// blows are the ground's own (tierFoeDamageMult): four times at sea, twice on Cyrodiil's tiers.
let _tierRing = 0;
/** @type {string|null} */
let _tierGround = null;
/**
 * The world host sets this each frame: the ring of the tiered ground the player stands on, and which ground it is.
 * @param {number} [ring] 1 the outer ring to 4 the heart; 0 (or anything below 1) off every tiered ground.
 * @param {string} [ground] a TIER_GROUND.
 */
export function setTierHere(ring = 0, ground = TIER_GROUND.sea) {
  _tierRing = ring > 0 ? Math.max(1, Math.min(WILD_RINGS, ring | 0)) : 0;
  _tierGround = _tierRing ? ground : null;
}
/** The ring of the tiered ground the player stands on (1 the outer, 4 the heart), 0 off every tiered ground. */
export const tierRing = () => _tierRing;
/** The tiered ground the player stands on (a TIER_GROUND), null off every tiered ground. */
export const tierGround = () => _tierGround;

// ── THE ZONE'S WORDS BY ITS GROUND ───────────────────────────────────────────────────────────────────────────────────
// A ground registers its own words (systems/wild/etherWild.js, the Eltheric Ocean's) so this leaf imports nothing of it.
// The first ground registered is the one a word asks of when none is named.
/** @type {Map<string, Record<string, any>>} */
const _kindWords = new Map();
/** @type {string|null} */
let _defaultKind = null;
/** A ground's own words: `name` (the zone's name in a sentence), `ringName(ring)`, and any key it says its own way. */
export function registerZoneWords(kind, words) {
  _kindWords.set(kind, words);
  _defaultKind ??= kind;
} // kept as given: a getter reads its words in the language of the moment
/** The words of a ground, the one the player stands on by default, else the first registered. */
const wordsOf = (kind) => _kindWords.get(kind ?? _defaultKind ?? '');
/** A word of the zone - its ground's own, else WILD_TEXT's. */
export const zoneWord = (key, kind = _kind) => wordsOf(kind)?.[key] ?? WILD_TEXT[key];
/** The zone's name in a sentence, with its own article where it takes one ("the Eltheric Ocean"). */
export const zoneName = (kind = _kind) => wordsOf(kind)?.name ?? '';
/** A ring's name on the zone's ground ("The Shallows" .. "The Abyss" at sea). */
export const zoneRingName = (ring, kind = _kind) => wordsOf(kind)?.ringName?.(ring) ?? '';

// ── PARTY-TRUCE ─────────────────────────────────────────────────────────────────────────────────────────────────────
// A party mate is never fair (world.js wildFair), and a kick or a leave ends the party in the instant - so a stranger
// could lead a new player's party walk into the zone and kill them the moment the party ended. A player who leaves my
// party, or whose party I leave, is held out of the fight both ways for WILD_PARTY_TRUCE_MS - a walk out of the zone -
// before they are a stranger like any other. Each side reads its own party (the defender's own
// client refuses an unfair blow, net/wild/wildFight.js onFrame), so a doctored attacker gains nothing. Held in memory: a
// reload forgets it (Wild-Zone.md's known limits).
export const WILD_PARTY_TRUCE_MS = 10 * 60_000;
/** The truce's clock. `frame(peers, now)` each frame with my party's peer ids as they stand (social.partyPeers - a Set)
 *  answers the ones that just left it; `holds(id, now)` - is that player under truce with me. */
export function createPartyTruce(ms = WILD_PARTY_TRUCE_MS) {
  let was = new Set();
  /** peer id -> when its truce ends */
  const until = new Map();
  return {
    frame(peers, now) {
      const gone = [];
      for (const id of was)
        if (!peers.has(id)) {
          until.set(id, now + ms);
          gone.push(id);
        }
      for (const id of peers) until.delete(id); // a mate again: the party's own protection
      for (const [id, t] of until) if (t <= now) until.delete(id);
      was = new Set(peers);
      return gone;
    },
    holds: (id, now) => (until.get(id) ?? 0) > now,
  };
}

// ── the words ─────────────────────────────────────────────────────────────────────────────────────────────────────────
export const WILD_TEXT = Object.freeze({
  // PVP-WORDS (PVP-REWARD, 2026-10-29: no bag drops): a player's kill may take one uninsured worn piece, or gold; a foe's
  // death pays the usual death penalty - said where the zone is entered, on its chip and at a foe's death; through the
  // text core (L10N4), read when they are said (a getter: a string where the callers read one).
  chip: 'Open PvP',
  // PVP-LINGER-RISE: my body fell while I was away
  deathAway: (/** @type {string | null | undefined} */ name) =>
    name
      ? t('wild.death.away', 'Slain by {name} while you were away.', { name })
      : t('wild.death.awayAnon', 'You were slain while you were away.'),
  deathSlain: (name) =>
    name ? t('wild.death.slain', 'Slain by {name}.', { name }) : t('wild.death.slainAnon', 'Slain by another player.'), // PVP-HUD: the mockup's head
  deathPvp: (name) => `${name || 'Another player'} may take one uninsured worn piece of yours, or gold.`, // PVP-WORDS: the service's roll
  deathDrop: (n) =>
    n > 0
      ? `${n} ${n === 1 ? 'thing you carried lies' : 'things you carried lie'} where you fell, for ten minutes.`
      : '',
  // FOE-KEEPS: a foe's kill. AUDIT FOE-KEEPS O1, H5: it said "You keep what you carry" over the gold the same death
  // claims, and a revenant's theft at the rise - nothing DROPS, which is true of both
  deathKept: () => t('wild.death.kept', 'Nothing dropped. You pay the usual death penalty.'), // PVP-WORDS: no bag drops at a kill either
  // BURNT-SAID (FIELD BUGS 2026-10-18b): a held record's drop is taken and laid nowhere (Integrity-Arc, Lane 1's freeze) -
  // said, where it was said as nothing at all; and the letters of credit among what a death took, by their worth - through
  // the text core (L10N4), read when they are said
  deathBurnt: (n) =>
    n > 0
      ? t(
          'wild.death.burnt',
          "{n, plural, one {# thing you carried was} other {# things you carried were}} lost where you fell. This character's trading is frozen, so nothing is left for anyone to take.",
          { n },
        )
      : '',
  // AUDIT FOE-KEEPS LETTERS-TENTH: a kill takes a tenth of each letter's worth into the remains' gold, the letter kept
  deathLettersTenth: (gold) =>
    gold > 0
      ? t('wild.death.lettersTenth', 'A tenth of your letters of credit, {gold} gold, lies where you fell.', {
          gold: Number(gold).toLocaleString('en-US'),
        })
      : '',
  deathLetters: (n, gold) =>
    n > 0
      ? t(
          'wild.death.letters',
          '{n, plural, one {A letter} other {# letters}} of credit worth {gold} gold left your wallet.',
          { n, gold: Number(gold).toLocaleString('en-US') },
        )
      : '',
  deathClaim: (name, item) => `${name || 'Another player'} took your ${item || 'gear'}.`,
  // MAC (2026-10-14, the two-phase handoff): the piece claimed is held in escrow until its killer collects it - its words
  // through the text core (L10N4), read when they are said
  deathHeld: (name, item) =>
    name
      ? t(
          'wild.escrow.deathHeld',
          '{name} claimed your {item}. It is held until they collect it, and comes back to you if they do not.',
          { name, item: item || t('wild.escrow.gear', 'gear') },
        )
      : t(
          'wild.escrow.deathHeldAnon',
          'Another player claimed your {item}. It is held until they collect it, and comes back to you if they do not.',
          { item: item || t('wild.escrow.gear', 'gear') },
        ),
  heldNote: (name, item, min) =>
    name
      ? t(
          'wild.escrow.heldNote',
          'Your {item} is held for {name}. If they do not collect it within {min, plural, one {# minute} other {# minutes}}, it comes back to you.',
          { name, item: item || t('wild.escrow.gear', 'gear'), min },
        )
      : t(
          'wild.escrow.heldNoteAnon',
          'Your {item} is held for your killer. If they do not collect it within {min, plural, one {# minute} other {# minutes}}, it comes back to you.',
          { item: item || t('wild.escrow.gear', 'gear'), min },
        ),
  heldBack: (item) =>
    t('wild.escrow.heldBack', 'Your {item} has come back to you. It was never collected.', {
      item: item || t('wild.escrow.gear', 'gear'),
    }),
  heldTaken: (name, item) =>
    name
      ? t('wild.escrow.heldTaken', '{name} collected your {item}.', {
          name,
          item: item || t('wild.escrow.gear', 'gear'),
        })
      : t('wild.escrow.heldTakenAnon', 'Your killer collected your {item}.', {
          item: item || t('wild.escrow.gear', 'gear'),
        }),
  collected: (item) => t('wild.escrow.collected', 'You take {item}.', { item }),
  collectLate: () => t('wild.escrow.collectLate', 'That piece was no longer held for you.'),
  // PVP-REWARD: every piece the fallen wore was insured - the gold of one policy, as coin or as a letter of credit
  policyGold: (n) =>
    t('pvp.reward.gold', 'All their gear was insured. You take {n} gold from one policy.', {
      n: Number(n).toLocaleString('en-US'),
    }),
  policyLetter: (n) =>
    t(
      'pvp.reward.letter',
      'All their gear was insured. The coin was too heavy, so you take a letter of credit for {n} gold.',
      { n: Number(n).toLocaleString('en-US') },
    ),
  // PVP-NO-TENTH: no piece to take and no policy to pay - the last roll, a tenth of the coin and the letters together
  lastGold: (n) =>
    t('pvp.reward.last', 'They had no gear to take and no insurance. You take {n} gold, a tenth of their wealth.', {
      n: Number(n).toLocaleString('en-US'),
    }),
  lastLetter: (n) =>
    t(
      'pvp.reward.lastLetter',
      'They had no gear to take and no insurance. The coin was too heavy, so you take a letter of credit for {n} gold.',
      { n: Number(n).toLocaleString('en-US') },
    ),
  deathLast: (name, gold) =>
    gold > 0
      ? name
        ? t(
            'wild.death.last',
            '{name} took {gold} gold, a tenth of your coin and letters of credit. You had no gear to take and no insurance.',
            { name, gold: Number(gold).toLocaleString('en-US') },
          )
        : t(
            'wild.death.lastAnon',
            'Your killer took {gold} gold, a tenth of your coin and letters of credit. You had no gear to take and no insurance.',
            { gold: Number(gold).toLocaleString('en-US') },
          )
      : '',
  remainsName: (name) => (name ? `${name}'s remains` : 'Remains'),
  mine: 'Your remains',
  taken: 'Someone took that first.',
  gone: 'The body gives nothing up.',
  picked: (name, item) => `You take ${item} from ${name || 'the body'}.`,
  chosen: (name, item) => `You choose ${item} from ${name || 'the body'}. It comes to you from their remains.`, // INT9: the pick is the relay's to sign
  lostPiece: (name, item) => `${name || 'Your killer'} took your ${item}.`,
  noFight: 'You cannot attack a member of your party.',
  // WILD3: the strangers
  stranger: 'Stranger',
  strangerNear: (m) => `A stranger is near - ${Math.max(10, Math.round(m / 10) * 10)} m.`,
  // WILD-INSURE (2026-10-26, the owner: "being able to insure gear on death"; asked, "Kept, policy spent" at "20% of
  // worth" - systems/wild/wildInsureLaw.js): the pack's card and menu (net/wild/wildInsureBook.js) and the death screen -
  // through the text core (L10N4), read when they are said
  insureAct: (gold) => t('wild.insure.act', 'Insure ({gold} gold)', { gold: Number(gold).toLocaleString('en-US') }),
  insuredLine: () =>
    t(
      'wild.insure.line',
      "Insured. A player's kill in an open PvP zone will not take it, unless you are a villain. The policy is spent when it saves this piece.",
    ), // PVP-WORDS: wild.js pvpInsuredFor keeps nothing of a villain's
  insuredSoon: (min) =>
    t('wild.insure.soon', 'Insured. The policy takes effect in {min, plural, one {# minute} other {# minutes}}.', {
      min,
    }),
  insureDone: (gold) =>
    t('wild.insure.done', 'Insured for {gold} gold. The policy takes effect in two minutes.', {
      gold: Number(gold).toLocaleString('en-US'),
    }),
  insureInZone: () =>
    t('wild.insure.inZone', 'No one writes insurance inside an open PvP zone. Insure your gear before you go in.'),
  insureOffline: () => t('wild.insure.offline', 'Insurance is written online, for a realm character.'),
  deathInsured: (n) =>
    n > 0
      ? t(
          'wild.death.insured',
          'Insurance kept {n, plural, one {# piece} other {# pieces}} of your gear. Each policy that saved a piece is spent.',
          { n },
        )
      : '',
  // REPEAT-SHIELD (2026-10-26, the owner chose "Repeat-kill shield"): a kill by the same hand inside half an hour takes nothing
  deathShield: () =>
    t('wild.death.shield', 'The same player killed you less than half an hour ago, so nothing was taken.'),
  // ZONE-GRACE (2026-10-26, the owner chose "Entry/rise grace" - systems/wild/wildGrace.js): safe passage, begun, ended, and
  // a blow of mine it kept off
  graceOn: (s) =>
    t(
      'wild.grace.on',
      'Safe passage: no player can harm you for {s, plural, one {# second} other {# seconds}}, or until you attack one.',
      { s },
    ),
  graceOff: () => t('wild.grace.off', 'Your safe passage has ended. Other players can attack you.'),
  storeLocked: (s) => storeLockedText(s), // AUDIT PVP-EASE L2-1 (wildStoreLock.js)
  graceKept: (s) =>
    t(
      'wild.grace.kept',
      'That player is under safe passage for {s, plural, one {# more second} other {# more seconds}}.',
      { s },
    ),
});

/** A foe of the zone's loot options for spawnEnemyLoot (scenes/hostCombat.js): every category's chance and the rarity
 *  ladder's odds at its ring's multiplier (WILD2: x1.25 the outer ring to x2 the heart - `lootDropMult`'s and
 *  `lootQualityMult`'s doors), over whatever an elite's already are. The gold is hostCombat.js wildLootAfter's, and a
 *  plain foe's cap is as much wider (systems/foeLootCap.js, by the foe's `wildRing`). */
export function wildLootOpts(opts = {}, ring = WILD_RINGS) {
  const m = wildRingLoot(ring);
  return { ...opts, lootDropMult: (opts.lootDropMult ?? 1) * m, lootQualityMult: (opts.lootQualityMult ?? 1) * m };
}
/** A foe's loot multiplier: its ring's (stamped by applyWildFoe), or 1 for a foe of no zone. */
export const wildFoeLoot = (entity) => (entity?.wildFoe ? wildRingLoot(entity.wildRing) : 1);
/**
 * WILD2: A TREASURE PILE of the zone's dungeons - its ring's share of a SECOND roll through the pile's one home
 * (`roll`, dungeonContext.js rollPileItems): the heart's always (the owner's "double drops"), the outer ring's one time
 * in four - so a pile's drops, its gold and its odds of a rare piece are its ring's multiplier on average. In place;
 * answers the items.
 */
export function wildPileMore(items, roll, ring = WILD_RINGS, rand = Math.random) {
  const extra = wildRingLoot(ring) - 1;
  if (Array.isArray(items) && typeof roll === 'function' && (extra >= 1 || rand() < extra)) {
    const more = roll();
    if (Array.isArray(more)) items.push(...more);
  }
  return items;
}

/**
 * A FOE OF A TIERED GROUND (the open sea or Cyrodiil's tiers), over an elite's or a champion's: four times its health
 * and its ground's blows (tierFoeDamageMult), each times its ring's share - health x5 at the edge to x8 in the heart.
 * @param {any} entity the foe, scaled in place.
 * @param {{ own?: boolean, ring?: number, ground?: string|null }} [options] `own` false for a puppet, whose maximum is
 *   its owner's word: only its blows scale. `ring` 1 the outer to 4 the heart. `ground` a TIER_GROUND, the sea's unsaid.
 * @returns {boolean} whether it scaled: false for no entity or one already scaled (`wildFoe`).
 */
export function applyWildFoe(entity, { own = true, ring = WILD_RINGS, ground = TIER_GROUND.sea } = {}) {
  if (!entity || entity.wildFoe) return false;
  entity.wildFoe = true;
  entity.wildRing = Math.max(1, Math.min(WILD_RINGS, ring | 0 || WILD_RINGS)); // its loot's ring
  entity.wildGround = ground; // read by eliteFoes.js: a strong foe of Cyrodiil's tiers takes no instant death
  // the ring's own share - +25% in the outer ring to +100% in the heart - over the ground's own
  const ringShare = wildRingLoot(entity.wildRing);
  entity.wildTierMult = ringShare;
  if (own) {
    entity.maxHealth = Math.max(1, Math.round((entity.maxHealth || 1) * WILD_FOE_HEALTH_MULT * ringShare));
    entity.health = entity.maxHealth;
    entity.healthMult = (entity.healthMult ?? 1) * WILD_FOE_HEALTH_MULT * ringShare; // what was stood on the kind's own health (its poise)
  } else noteOwnerMark(entity, { health: WILD_FOE_HEALTH_MULT * ringShare });
  const prior = Number.isFinite(entity.damageScale) && entity.damageScale > 0 ? entity.damageScale : 1;
  entity.damageScale = prior * tierFoeDamageMult(ground) * ringShare;
  return true;
}

// ── a death in the zone, as the death screen reads it ─────────────────────────────────────────────────────────────────
let _death = null;
/** AUDIT FOE-KEEPS H1 (L1, P1, E5; H2): this death was at another player's hand - the referee's fall heard for me, or a
 *  take against my receipt landed - whenever it came: before my first dead frame, after it (a foe's blow killed me on my
 *  own machine and a player's, in flight, reached the referee first), or long after (a hidden tab runs no frames but hears
 *  its socket). It was the killer's name alone, set at the first dead frame from a fall heard in the last 15 s - so a late
 *  word left a kill read as a foe's: the remains took its tenth and the rise the usual tenth again, under "You keep what
 *  you carry". Cleared only with the death (setWildDeath(null): the rise, a Resurrect). */
let _killed = false;
/** My fall, the referee's word (`wref` `fell`): `{ r, by, room, at }` - kept here beside the kill it makes (it was the world
 *  host's `_wildFell`), until the death ends. */
let _fell = null;
/** The world host's word at a death in the zone - `{ killer, dropped, claimed, held, burnt, letters, insured, shield, last }` (the
 *  last two: WILD-INSURE's count of pieces my policies kept, and REPEAT-SHIELD's word that nothing was taken) (the killer's name or
 *  null, how many things were left where the body fell, the worn piece the killer took - `held`: MAC (2026-10-14), held in
 *  escrow until they collect it - BURNT-SAID: how many were taken and laid nowhere, a held record's, and `letters` the
 *  pieces the death took out of the pack, of which the letters of credit are counted, and `served` the seconds it lay
 *  before this page heard of it) - or null when the death screen goes. The screen holds WILD_DEATH_HOLD_S less `served`
 *  and takes no Enter while it stands (ui/deathScreen.js). */
export function setWildDeath(d) {
  // WILD-REJOIN: a death the referee told a page that came back after its game closed on the death screen has already
  // lain this long - kept through the death's later words, which never say it again
  const served = d ? Math.min(WILD_DEATH_HOLD_S, Math.max(0, Number(d.served ?? _death?.served) || 0)) : 0;
  if (!d) {
    _killed = false;
    _fell = null;
  } else if (d.kill === true || (typeof d.killer === 'string' && d.killer)) _killed = true;
  _death = d
    ? {
        killer: typeof d.killer === 'string' && d.killer ? d.killer : null,
        kill: _killed,
        dropped: Math.max(0, d.dropped | 0),
        claimed: typeof d.claimed === 'string' && d.claimed ? d.claimed : null,
        held: d.held === true,
        burnt: Math.max(0, d.burnt | 0),
        letters: wildLettersOf(d.letters),
        insured: Math.max(0, d.insured | 0),
        shield: d.shield === true,
        last: Math.max(0, Math.floor(Number(d.last) || 0)),
        away: d.away === true || (d.away === undefined && _death?.away === true),
        kind: d.kind ?? _death?.kind ?? _kind ?? _defaultKind,
      }
    : null; // ETHER-WILD: the ground it fell on, for its words; WILD-INSURE and REPEAT-SHIELD: what kept
  if (_death) _death.served = served;
}
/** BURNT-SAID: the letters of credit among `items` - how many, and the gold they stand for. AUDIT FOE-KEEPS LETTERS-TENTH:
 *  and `tenth`, the gold a kill took out of the letters left in the wallet (wildTakeTook's `out.letters`), when any. */
export function wildLettersOf(/** @type {any} */ items) {
  const l = (Array.isArray(items) ? items : []).filter(isLetterOfCredit);
  const tenth = Math.max(0, Math.floor(Number(items?.letters?.gold) || 0));
  return {
    n: l.length,
    gold: l.reduce((g, it) => g + (Number.isSafeInteger(it.value) && it.value > 0 ? it.value : 0), 0),
    ...(tenth > 0 ? { tenth } : {}),
  };
}
export const wildDeath = () => _death;
/** AUDIT FOE-KEEPS H1: the referee's word that I fell at another player's hand - `fell` its `{ r, by, room, at }`, `name`
 *  the killer's if known - heard at any moment of the death; the death screen, if up, says so from then on. */
export function wildDeathAtHand(/** @type {any} */ fell, /** @type {string | null | undefined} */ name) {
  _fell = fell ?? _fell;
  _killed = true;
  noteWildBlow(Date.now() + WILD_STORE_LOCK_MS); // AUDIT PVP-EASE L2-1: the take is a pick's minute behind the fall - a Resurrect inside it stores nothing first
  if (_death)
    _death = { ..._death, kill: true, killer: _death.killer ?? (typeof name === 'string' && name ? name : null) };
}
/** AUDIT FOE-KEEPS H1: whether this death was a kill (the rise pays the usual tenth only when it was not). */
export const wildDeathKill = () => _killed;
/** The referee's fall heard for me since my last rise, or null (wildDeathBegin shows my worn pieces to its killer). */
export const wildFallHeard = () => _fell;
/** PVP-HUD (the mockup): the death screen's head at a player's kill - "Slain by" the killer - or '' for any other. */
export const wildDeathSlain = (d = _death) =>
  d && !d.away && (d.killer || d.kill) ? WILD_TEXT.deathSlain(d.killer) : ''; // PVP-LINGER-RISE: away, its own line says it
/** The death screen's lines for a death in the zone (empty for any other). */
export function wildDeathLines(d = _death) {
  if (!d) return [];
  if (d.away) return [WILD_TEXT.deathAway(d.killer), ...wildDeathLines({ ...d, away: false })]; // PVP-LINGER-RISE: slain while I was away
  const head = d.shield
    ? WILD_TEXT.deathShield() // REPEAT-SHIELD: no claim, no drop - said in their place
    : d.killer || d.kill
      ? d.claimed
        ? (d.held ? WILD_TEXT.deathHeld : WILD_TEXT.deathClaim)(d.killer, d.claimed)
        : WILD_TEXT.deathPvp(d.killer)
      : WILD_TEXT.deathKept();
  return [
    head,
    WILD_TEXT.deathDrop(d.dropped),
    WILD_TEXT.deathInsured(d.insured ?? 0),
    WILD_TEXT.deathBurnt(d.burnt ?? 0),
    WILD_TEXT.deathLetters(d.letters?.n ?? 0, d.letters?.gold ?? 0),
    d.last ? WILD_TEXT.deathLast(d.killer, d.last) : WILD_TEXT.deathLettersTenth(d.letters?.tenth ?? 0),
    zoneWord('deathHold', d.kind),
  ].filter(Boolean);
}
