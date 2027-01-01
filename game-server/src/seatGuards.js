// What a seat's record keeps off a foe's blow, and heals besides, read from its own gear, sets and paths as its client's
// damage door reads them (characters/playerEntity.js hurtPlayer). For each blow the server rolled, the client's report
// claims what each step of its door kept off: an evasion, a registry's guards, a Shield's pool, a death save. The server
// allows a claim only as far as the record's powers reach on that blow, by what it sees: the blow's seed, which the
// door's evasions and mercy rolled on (gsDoorRoll), its count of the seat's health, the blows and which foe struck, the
// seat's kills and casts, and its clock. What passes that sticks. The sky's are read off the tree the seat's read
// carried (character.js wearSky), as its page reads its own. A foe's spell the server landed is claimed the same way
// (`blow.spell`), held to the guards the door asks of any hurt: no evasion, and none of the guards that answer a foe's
// blow alone.
import { GUARD_TOPS } from '../../src/systems/powerCeiling.js';
import { GS_DOOR_STEP, gsDoorRoll } from '../../src/net/gsWire.js';
import { wornPowers, wornPieces, leechOf } from '../../src/systems/loot/lootPowers.js';
import { wornSets, UNBROKEN_LESS, REPRIEVE_BELOW, REPRIEVE_SECONDS } from '../../src/systems/sigil/sigilSets.js';
import { awakeMartialId } from '../../src/systems/martialPowers.js';
import { MARTIAL_NUMBERS } from '../../src/systems/martialPaths.js';
import { awakePathId } from '../../src/systems/arcanePowers.js';
import { PATH_NUMBERS } from '../../src/systems/arcanePaths.js';
import { mentorScaled, mentorPowerScale } from '../../src/systems/mentorMode.js';
import { activeMemberships } from '../../src/systems/guild/guilds.js';
import { firmamentFight } from '../../src/systems/firmamentPowers.js';
import { strongerShieldRule } from '../../src/systems/spell/shieldRule.js';
import { entitySupport } from '../../src/systems/entityMods.js';
import { foeHostile } from '../../src/systems/encounters.js';
import { HOLD_FAST_M, WARD_BACK_S, bigHitLess, holdFastLess, wardPoints } from '../../src/systems/loot/supportRules.js';
import { TRADEOFF, activeTradeoffs, heavySetLess, regeneratesHealth, tradeoffHeal, tradeoffLeech } from '../../src/systems/loot/tradeoffs.js';

/** Each registry's code on the wire (gsWire.js GS_GUARD_REGISTRIES). */
export const GUARD = Object.freeze({ loot: 1, sets: 2, martial: 3, sky: 4, arcane: 5 });
/** How far a cooldown or a window may differ between the client's clock and the times the server's blows went out. */
export const GUARD_CLOCK_SLACK_MS = 1000;
/** How far above a power's line, in parts of the maximum, the count may stand and the line still count as crossed. */
export const GUARD_LINE_SLACK = 0.1;
/** A guard keeps whole points and carries the fraction, so a blow may lose this many points more than its share. */
export const GUARD_CARRY = 1;
/** How much farther than an affix's reach, in metres, a foe may stand on the server and still count as near. */
const CROWD_SLACK_M = 2;
/** A blow the guild's mercy turns leaves this share of the maximum (playerEntity.js, DFU's SetHealth). */
const MERCY_LEAVES = 0.1;
/** Stendarr's mercy: a rank in this many (guildServices.js avoidDeath, DFU's Random.Range(0, 50) < rank). */
const MERCY_IN = 50;

const ms = (s) => s * 1000;
/** The roll the blow's seed gave the power of `code`, as the client's door rolled it. A blow with no seed rolls past all. */
const rolled = (blow, code) => (Number.isInteger(blow.ev) ? gsDoorRoll(blow.ev, code) : 1);

/**
 * What the record can do at a foe's blow, and what it heals: its powers' numbers, read once a sheet. `renown` is the
 * token's, which wakes the sets' tiers as the client's Renown does; with none, no set is awake.
 * @param {any} sheet @param {number|null} renown
 */
export function guardBookOf(sheet, renown = null) {
  const kinds = new Map();
  for (const { power } of wornPowers(sheet)) if (!kinds.has(power.kind)) kinds.set(power.kind, power);
  const worn = (k) => kinds.get(k) ?? null;
  const tiers = new Map();
  if (Number.isInteger(renown)) for (const st of wornSets(sheet, renown, true, { text: false })) tiers.set(st.id, st.tiers.map((t) => (t.awake ? t.values : null)));
  const tier = (id, i) => tiers.get(id)?.[i] ?? null;
  const martial = awakeMartialId(sheet);
  const arcane = awakePathId(sheet);
  const M = MARTIAL_NUMBERS;
  const A = PATH_NUMBERS;
  const scaled = (n) => mentorScaled(sheet, n);
  const oneIn = (n) => mentorPowerScale(sheet) / n;
  // Each evader's chance, by its registry. The Phantom Strike's window is the client's: the server takes it as open.
  const evaders = new Map();
  if (martial === 'bladedancer') evaders.set(GUARD.martial, oneIn(M.dancersStep.oneIn));
  if (martial === 'shadowdancer') evaders.set(GUARD.martial, oneIn(M.phantomStrike.oneIn));
  if (arcane === 'seer') evaders.set(GUARD.arcane, oneIn(A.foresight.oneIn));
  // the sky the record plays under, at the mentor's share as its page's (firmamentPowers.js firmamentEvade, firmamentDamage)
  const sky = firmamentFight(sheet);
  if (sky.evade > 0) evaders.set(GUARD.sky, sky.evade / 100);
  const lighter = { vanguard: M.ironDiscipline.lighter, juggernaut: M.earthsplitter.lighter, brawler: M.knockout.lighter };
  let leech = 0;
  for (const it of wornPieces(sheet)) leech = Math.max(leech, leechOf(it));
  leech *= tradeoffLeech(sheet);
  if (martial === 'berserker') leech += scaled(M.savageWhirl.leech);
  let kill = ['rage', 'sanctified', 'undertow'].reduce((n, k) => n + (worn(k)?.heal ?? 0), 0);
  if (martial === 'bloodletter') kill += scaled(M.bloodlust.health);
  if (martial === 'woodsman') kill += scaled(M.fellingStrike.heal);
  if (arcane === 'necromancer') kill += scaled(A.deathsDue.health);
  kill += tier('wyrd', 2)?.heal ?? 0;
  kill += sky.killHeal ?? 0;
  let mercy = 0;
  for (const m of Object.values(activeMemberships(sheet) ?? {})) if (m?.guild === 'Temple:Stendarr') mercy = Math.max(mercy, m.rank ?? 0);
  const grace = worn('grace');
  const tradeoffs = activeTradeoffs(sheet);
  return {
    evaders,
    loot: { ...tradeoffGuards(tradeoffs), ...supportGuards(sheet), hex: worn('hex'), bedrock: worn('bedrock'), bulwark: worn('bulwark')?.less ?? 0, last: worn('laststand'), dawn: worn('dawnward')?.charges ?? 0, raven: worn('evade')?.chance ?? 0 },
    sets: { unbroken: tier('malacath', 2), hold: tier('oath', 2)?.less ?? 0, ward: tier('orcsbane', 2), gear: tier('numidium', 1), reprieve: tier('panoply', 2) },
    martial: lighter[martial] ? scaled(lighter[martial]) : 0,
    arcane: arcane === 'warden' ? scaled(A.livingAegis.lighter) : 0,
    saves: {
      [GUARD.loot]: grace ? [{ key: 'grace', recover: grace.recover, heal: grace.heal }] : [],
      [GUARD.sets]: [
        tier('malacath', 2) && { key: 'unbroken', recover: tier('malacath', 2).recover, halved: tier('malacath', 2).halved },
        tier('numidium', 2) && { key: 'hour', recover: tier('numidium', 2).recover, heal: tier('numidium', 2).heal },
      ].filter(Boolean),
    },
    mercy,
    leech,
    kill,
    recovery: entitySupport(sheet, 'recovery'), // per cent of an enemy's hit that comes back (seatRecovery.js)
    // whether Long Fuse may hold a part of a blow back, and the share of a heal that lands (tradeoffs.js)
    fuse: tradeoffs.includes('longFuse'),
    heal: tradeoffHeal(sheet),
    // a share off a blow and off a spell (a negative channel is less taken; a price the page takes whole itself), and
    // the regeneration a magic round gives, in tenths of a per cent of the maximum, none under Blood Price
    sky: { blow: Math.max(0, -(sky.blowTaken ?? 0)), spell: Math.max(0, -(sky.spellTaken ?? 0)), regen: regeneratesHealth(sheet) ? (sky.hpRegen ?? 0) : 0 },
  };
}

/**
 * What the trade-offs at work keep off a blow: `heavy` the share of the count's most that Heavy Set measures a big blow
 * by, and `oath` the Blood Oath's per cent. The page measures by its own maximum, which stands lower than the count's
 * by a level or a broken oath, so the line comes down with them.
 * @param {string[]} tradeoffs
 */
function tradeoffGuards(tradeoffs) {
  const oath = tradeoffs.includes('bloodOath');
  const broken = oath ? 1 - TRADEOFF.bloodOath.healthLess / 100 : 1;
  return {
    heavy: tradeoffs.includes('heavySet') ? (1 - GUARD_LINE_SLACK) * broken : 0,
    oath: oath ? TRADEOFF.bloodOath.share : 0,
  };
}

/** What the record's guarding affixes keep off a hurt, each in per cent (supportAffixes.js). @param {any} sheet */
const supportGuards = (sheet) => ({
  bracing: entitySupport(sheet, 'bracing'),
  spellguard: entitySupport(sheet, 'spellguard'),
  holdFast: entitySupport(sheet, 'holdFast'),
  ward: entitySupport(sheet, 'ward'),
});

/**
 * How many of the room's `foes` that fight players stand within `metres` of `at`, for Hold Fast and Outnumbered.
 * @param {any[]} foes @param {number[]|null|undefined} at @param {number} [metres] Hold Fast's reach where none is said
 */
export function foesNear(foes, at, metres = HOLD_FAST_M) {
  if (!at) return 0;
  const near = metres + CROWD_SLACK_M;
  return foes.filter((foe) => foeHostile(foe) && Math.hypot(foe.ai.feet[0] - at[0], foe.ai.feet[1] - at[1], foe.ai.feet[2] - at[2]) <= near).length;
}

/** A count's guard state: what each power spent and when, and the pools the server saw raised. A Shield's rule is its
 *  share of each hit (per cent, 0 for none known) and its cap per hit (points, null for none). The worn Ward's points
 *  are null while it stands whole. */
export const guardState = () => ({
  dawnW: -1, gearAt: -Infinity, saved: {}, halvedUntil: -Infinity, ward: null, wardAt: -Infinity,
  reprieve: 0, reprieveUntil: -Infinity, reprieveAt: -Infinity, shield: 0, shieldTop: 0, shieldUntil: -Infinity,
  shieldShare: 0, shieldCap: null, lootWard: null, lootHurtAt: -Infinity,
});

/** Whether the count before `blow` stood under `line` (a share of the maximum), with the line's slack. */
const below = (blow, line) => blow.hp - GUARD_LINE_SLACK * blow.max < line * blow.max;

/**
 * A blow the server rolled at the seat, `blow` its record ({ w, d, raw, foe, at, hp, max, ev }): Battlemage's Reprieve
 * rises when the blow takes the count across its line. A spell raises none, as on the page: it answers a foe's blow.
 * Any hurt that comes long enough after the last finds the worn Ward whole.
 */
export function struck(G, book, blow) {
  if (blow.at + GUARD_CLOCK_SLACK_MS >= G.lootHurtAt + ms(WARD_BACK_S)) G.lootWard = null;
  G.lootHurtAt = blow.at;
  if (blow.spell) return;
  const rep = book.sets.reprieve;
  const line = REPRIEVE_BELOW * blow.max;
  const crossed = blow.hp + GUARD_LINE_SLACK * blow.max >= line && blow.hp - blow.d < line + GUARD_LINE_SLACK * blow.max;
  if (rep && crossed && blow.at + GUARD_CLOCK_SLACK_MS >= G.reprieveAt + ms(rep.recover)) {
    G.reprieveAt = blow.at;
    G.reprieve = Math.max(1, Math.round((blow.max * rep.shield) / 100));
    G.reprieveUntil = blow.at + ms(REPRIEVE_SECONDS) + GUARD_CLOCK_SLACK_MS;
  }
}

/**
 * A Shield the seat cast, or a mate cast on it: `pool` points for `untilMs`, taking `rule`'s share of each hit up to its
 * cap. A recast tops the pool up to its largest. The page keeps a mate's pool beside the seat's own, and the server
 * keeps one, so it holds that one to the strongest rule of the Shields it saw raised.
 * @param {any} G the count's guard state (guardState)
 * @param {number} pool the most the cast could roll, in points
 * @param {number} untilMs when the Shield's rounds run out, on the room's clock
 * @param {number} nowMs the room's clock now
 * @param {import('../../src/systems/spell/shieldRule.js').ShieldRule} rule the caster's Shield rule (shieldRuleFor)
 */
export function shieldRaised(G, pool, untilMs, nowMs, rule) {
  if (!(pool > 0)) return;
  const fresh = nowMs > G.shieldUntil || !(G.shieldShare > 0);
  if (nowMs > G.shieldUntil) G.shield = G.shieldTop = 0;
  const kept = fresh ? rule : strongerShieldRule({ share: G.shieldShare, cap: G.shieldCap }, rule);
  G.shieldShare = kept.share;
  G.shieldCap = kept.cap;
  G.shieldTop = Math.max(G.shieldTop, pool);
  G.shield = Math.min(G.shieldTop, G.shield + pool);
  G.shieldUntil = Math.max(G.shieldUntil, untilMs + GUARD_CLOCK_SLACK_MS);
}

/**
 * What a Shield claim of `n` may keep off `x`, the blow as it reached the Shield: the live pool, held to the share of
 * the blow and the cap of its rule, with GUARD_CARRY for the page's rounding of the share. A pool carried from a
 * server that keeps no rule (shieldShare unset) takes the blow whole, so the carry refuses no honest claim.
 * @param {any} G the count's guard state @param {number} x @param {number} n @param {{ at: number }} blow
 * @returns {number}
 */
function shieldKept(G, x, n, blow) {
  if (blow.at > G.shieldUntil) return 0;
  const ruled = G.shieldShare > 0;
  const share = ruled ? (x * G.shieldShare) / 100 + GUARD_CARRY : x;
  const cap = ruled && G.shieldCap != null ? G.shieldCap : Infinity;
  return Math.min(n, x, G.shield, share, cap);
}

/** A kill of the seat's: Iron Hide's ward rises, if it is ready. */
export function wardRaised(G, book, nowMs) {
  const hide = book.sets.ward;
  if (!hide || nowMs + GUARD_CLOCK_SLACK_MS < G.wardAt + ms(hide.recover)) return;
  G.ward = hide.ward;
  G.wardAt = nowMs;
}

/** The earlier blows of `blows` that took health, latest first, before `blow`. */
function* landedBefore(blows, blow) {
  for (let i = blows.length - 1; i >= 0; i--) if (blows[i].w < blow.w && blows[i].d >= 1) yield blows[i];
}

/** Whether the foe that struck was hexed: a blow of its own landed within the Hex's seconds before. */
function hexed(blows, blow, hex) {
  for (const b of landedBefore(blows, blow)) {
    if (blow.at - b.at > ms(hex.seconds) + GUARD_CLOCK_SLACK_MS) return false;
    if (b.foe === blow.foe) return true;
  }
  return false;
}

/** Bedrock's stacks at the blow: the landed blows before it, each within its seconds of the next, to its most. */
function stacks(blows, blow, bed) {
  let n = 0;
  let at = blow.at;
  for (const b of landedBefore(blows, blow)) {
    if (n >= bed.max || at - b.at > ms(bed.seconds) + GUARD_CLOCK_SLACK_MS) break;
    n++;
    at = b.at;
  }
  return n;
}

/** Whether Dawnward has its charges at the blow: as many landed blows since its last turn. The count's first is free. */
function dawnReady(G, blows, blow, charges) {
  if (G.dawnW < 0) return true;
  let n = 0;
  for (const b of landedBefore(blows, blow)) {
    if (b.w <= G.dawnW) return n >= charges;
    n++;
  }
  return true;
}

/** The loot's guards the door asks of any hurt, a spell's among them: the Last Stand's, the worn guards' and the
 *  trade-offs'. */
const lootOfAnyHurt = (L) => ({ ...L, hex: null, bedrock: null, bulwark: 0, dawn: 0, raven: 0 });

/** What the worn guards and the trade-offs leave of `x`, as a share: the Blood Oath's with a sworn Revenant on the
 *  record alone. */
function wornShare(L, x, blow) {
  let k = 1;
  if (L.bracing) k *= 1 - bigHitLess(x, blow.max * (1 - GUARD_LINE_SLACK), L.bracing) / 100;
  if (L.spellguard && blow.spell) k *= 1 - L.spellguard / 100;
  if (L.holdFast) k *= 1 - holdFastLess(L.holdFast, blow.near ?? 0) / 100;
  if (L.heavy) k *= 1 - heavySetLess(x * k, blow.max * L.heavy) / 100;
  if (L.oath && blow.sworn) k *= 1 - L.oath / 100;
  return k;
}

/** The loot's guards on `x`: Hex, Bedrock and the Last Stand's shares, the worn guards' and the trade-offs', and
 *  Bulwark's points; Dawnward, or the Raven on its roll, for a whole blow; then the worn Ward's points. */
function lootKept(G, book, x, n, blow, blows) {
  const L = blow.spell ? lootOfAnyHurt(book.loot) : book.loot;
  let k = 1;
  if (L.hex && hexed(blows, blow, L.hex)) k *= 1 - L.hex.less / 100;
  if (L.bedrock) k *= 1 - Math.min(100, L.bedrock.less * stacks(blows, blow, L.bedrock)) / 100;
  if (L.last && below(blow, L.last.below / 100)) k *= 1 - L.last.less / 100;
  const worn = wornShare(L, x * k, blow);
  // the door rounds twice where powers and worn guards both answer
  const carry = k < 1 && worn < 1 ? GUARD_CARRY : 0;
  k *= worn;
  let left = x * Math.max(k, 1 - GUARD_TOPS.loot / 100);
  if (L.bulwark) left = Math.max(1, left - L.bulwark);
  // The door rounds what it leaves to whole points, so its rounding of the least it can leave is the most it keeps.
  const most = k < 1 || L.bulwark ? Math.min(x, x - Math.max(1, Math.round(left)) + carry) : 0;
  if (n <= most) return n;
  if (n + GUARD_CARRY < x || most >= x) return most + wardKept(G, L.ward, Math.min(n, x) - most, blow);
  if (L.dawn && dawnReady(G, blows, blow, L.dawn)) {
    G.dawnW = blow.w;
    return x;
  }
  if (L.raven > 0 && rolled(blow, GUARD.loot) * 100 < L.raven) return x;
  return most + wardKept(G, L.ward, x - most, blow);
}

/** What of `points` the worn Ward, of `share` per cent of the maximum, takes off the blow. Its pool pays for it. */
function wardKept(G, share, points, blow) {
  if (!(share > 0)) return 0;
  G.lootWard ??= wardPoints(share, blow.max);
  const taken = Math.min(G.lootWard, Math.max(0, points));
  G.lootWard -= taken;
  return taken;
}

/** The sets' guards on `x`: Unbroken's half in its window, Hold the Line under half, Gearward when wound; Iron Hide's ward and the Reprieve's points. */
function setsKept(G, book, x, n, blow) {
  const S = book.sets;
  const least = 1 - GUARD_TOPS.sets / 100;
  let k = 1;
  if (S.unbroken && blow.at <= G.halvedUntil) k *= 1 - UNBROKEN_LESS / 100;
  if (S.hold && below(blow, 0.5)) k *= 1 - S.hold / 100;
  const unwound = Math.max(k, least);
  // Gearward answers a foe's blow, never a spell
  const wound = !blow.spell && S.gear && blow.at + GUARD_CLOCK_SLACK_MS >= G.gearAt + ms(S.gear.recover);
  if (wound) k *= 1 - S.gear.lighter / 100;
  k = Math.max(k, least);
  if (G.ward == null) G.ward = S.ward?.ward ?? 0;
  const reprieve = blow.at <= G.reprieveUntil ? G.reprieve : 0;
  const shares = k < 1 ? x - x * k + GUARD_CARRY : 0;
  const allowed = Math.min(n, x, shares + G.ward + reprieve);
  if (wound && allowed > x - x * unwound + GUARD_CARRY) G.gearAt = blow.at;
  let points = Math.max(0, allowed - shares);
  const fromWard = Math.min(G.ward, points);
  G.ward -= fromWard;
  points -= fromWard;
  if (points > 0) G.reprieve = Math.max(0, G.reprieve - points);
  return allowed;
}

/** A registry's share off `x`, held to its top, with the carry. */
const shareKept = (x, n, pct, registry) => (pct > 0 ? Math.min(n, x, (x * Math.min(pct, GUARD_TOPS[registry])) / 100 + GUARD_CARRY) : 0);

/** What a registry's claim of `n` keeps off `x`, the blow as it reached it. */
function guardKept(G, book, code, x, n, blow, blows) {
  if (code === GUARD.loot) return lootKept(G, book, x, n, blow, blows);
  if (code === GUARD.sets) return setsKept(G, book, x, n, blow);
  // the sky's share answers a foe's blow and any hurt alike, each by its own channel
  if (code === GUARD.sky) return shareKept(x, n, blow.spell ? book.sky.spell : book.sky.blow, 'firmament');
  // the martial paths' lighter blows and the warden's Living Aegis answer a foe's blow, never a spell
  if (blow.spell) return 0;
  if (code === GUARD.martial) return shareKept(x, n, book.martial, 'martial');
  if (code === GUARD.arcane) return shareKept(x, n, book.arcane, 'arcane');
  return 0;
}

/** A death save the registry `code` claims, if one of its powers is on the record and ready: what it leaves and heals. */
function saved(G, book, code, blow) {
  for (const s of book.saves[code] ?? []) {
    if (blow.at + GUARD_CLOCK_SLACK_MS < (G.saved[s.key] ?? -Infinity) + ms(s.recover)) continue;
    G.saved[s.key] = blow.at;
    if (s.halved) G.halvedUntil = blow.at + ms(s.halved) + GUARD_CLOCK_SLACK_MS;
    return { to: 1, heal: s.heal ? (blow.max * s.heal) / 100 : 0 };
  }
  return null;
}

/**
 * The claims a report made of one blow, in its door's order, each held to what the record reaches on it. Answers
 * what they keep off the blow as the server rolled it (`kept`), and each claim's part of it by its code (`steps`,
 * `[code, kept]`), what a death save or the guild's mercy leaves (`to`, or null) and heals (`heal`), the points of the
 * claims refused (`refused`), whether a save was (`denied`), and what Long Fuse holds back for later (`fused`).
 * @param {any} G @param {any} book @param {{ w: number, d: number, raw: number, foe: string, at: number, hp: number, max: number }} blow
 * @param {number[][]} claims each `[code, n]` @param {any[]} blows the count's kept blows, oldest first
 */
export function allow(G, book, blow, claims, blows) {
  let x = blow.raw;
  let kept = 0;
  let refused = 0;
  let fused = 0;
  let end = null;
  /** @type {number[][]} */
  const steps = [];
  for (const [code, n] of claims) {
    if (code === GS_DOOR_STEP.save || code === GS_DOOR_STEP.mercy) {
      end ??= [code, n];
      continue;
    }
    if (!(x > 0)) {
      if (code !== GS_DOOR_STEP.evade) refused += n;
      continue;
    }
    let a = 0;
    if (code === GS_DOOR_STEP.evade) {
      if (!blow.spell && rolled(blow, n) < (book.evaders.get(n) ?? 0)) a = x;
      else refused += x;
    } else {
      if (code === GS_DOOR_STEP.shield) a = shieldKept(G, x, n, blow);
      else if (code === GS_DOOR_STEP.fuse) a = book.fuse ? Math.min(n, x, (x * TRADEOFF.longFuse.share) / 100 + GUARD_CARRY) : 0;
      else a = guardKept(G, book, code, x, n, blow, blows);
      if (code === GS_DOOR_STEP.fuse) fused += a;
      if (code === GS_DOOR_STEP.shield) G.shield -= a;
      refused += n - a;
    }
    x -= a;
    kept += a;
    if (a > 0) steps.push([code, a]);
  }
  const lethal = blow.hp - x < 1;
  let outcome = null;
  if (end && lethal) {
    const [code, n] = end;
    if (code === GS_DOOR_STEP.save) outcome = saved(G, book, n, blow);
    else if (Math.floor(rolled(blow, GS_DOOR_STEP.mercy) * MERCY_IN) < book.mercy) outcome = { to: Math.trunc(blow.max * MERCY_LEAVES), heal: 0 };
  }
  return { kept, steps, to: outcome?.to ?? null, heal: outcome?.heal ?? 0, refused, fused, denied: !!end && lethal && !outcome };
}

