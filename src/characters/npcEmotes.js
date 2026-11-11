// @ts-check
// A standing person's own gestures, by who they are: a shopkeeper rubs their hands and shows their wares, an innkeeper
// wipes the counter and raises a toast, a guard salutes, a priest blesses, a quest giver beckons. Each greets the player
// once as they come near, and while the player is about does now and then what their work has them do. The person's
// actor carries the gesture as a count and a code (npcBodies.js npcShown); the body plays it (net/peer/peerEmote.js).
// Pure but for the two records it writes: the person's timers and their actor's fields.
import { EMOTES, emoteCode } from './bodyMotion/emotes.js';

/** Each role's gestures: `greet` as the player comes near, `idle` now and then. A name twice is twice as likely. */
export const ROLE_EMOTES = Object.freeze({
  shopkeeper: Object.freeze({ greet: ['present', 'rubhands', 'beckon', 'wave'], idle: ['rubhands', 'inspect', 'akimbo', 'crossarms', 'lookaround', 'write'] }),
  innkeeper: Object.freeze({ greet: ['greet', 'wave', 'toast'], idle: ['wipe', 'wipe', 'toast', 'stretch', 'laugh', 'akimbo'] }),
  banker: Object.freeze({ greet: ['bow', 'nod'], idle: ['write', 'write', 'inspect', 'think', 'crossarms'] }),
  smith: Object.freeze({ greet: ['nod', 'wave'], idle: ['inspect', 'akimbo', 'stretch', 'crossarms', 'flex'] }),
  quest: Object.freeze({ greet: ['beckon', 'wave', 'beckon'], idle: ['beckon', 'lookaround', 'think', 'crossarms'] }),
  knight: Object.freeze({ greet: ['salute', 'nod'], idle: ['attention', 'attention', 'akimbo', 'lookaround', 'crossarms'] }),
  fighter: Object.freeze({ greet: ['nod', 'salute'], idle: ['flex', 'crossarms', 'stretch', 'akimbo', 'shakefist'] }),
  priest: Object.freeze({ greet: ['bless', 'bow'], idle: ['pray', 'pray', 'bless', 'think'] }),
  mage: Object.freeze({ greet: ['nod', 'bow'], idle: ['think', 'inspect', 'write', 'scratch'] }),
  noble: Object.freeze({ greet: ['bow', 'nod'], idle: ['akimbo', 'scoff', 'inspect', 'lookaround', 'crossarms'] }),
  rogue: Object.freeze({ greet: ['nod', 'beckon'], idle: ['lookaround', 'lookaround', 'crossarms', 'scoff', 'shrug'] }),
  scholar: Object.freeze({ greet: ['nod', 'bow'], idle: ['write', 'think', 'scratch', 'inspect'] }),
  commoner: Object.freeze({ greet: ['wave', 'nod', 'smile'], idle: ['stretch', 'scratch', 'shrug', 'sigh', 'lookaround', 'crossarms'] }),
});

/** The distances (metres, on the ground) and the times (seconds): a greeting as the player comes within `greetIn`,
 *  ready again once they step past `greetOut` and `greetEvery` has passed; the work's gestures every `idleGap` (the
 *  first within `firstGap`) while the player is within `idleRange` - the bodies' own range. */
export const NPC_EMOTE = Object.freeze({
  greetIn: 4,
  greetOut: 6.5,
  greetEvery: 90,
  idleRange: 25,
  idleGap: Object.freeze([14, 32]),
  firstGap: Object.freeze([3, 18]),
});

/**
 * Who a standing person is to their gestures: the quest's, a tavern's keeper, a bank's, a smithy's, a shop's - read off
 * their mark (scenes/npcMarksHost.js markKindOf keeps it on them) - or the role their clothes were chosen by
 * (peopleBodies.js personLook). Null for a figure no role was read for: it stands as it was set down.
 * @param {any} pn
 */
export function emoteRoleOf(pn) {
  const worn = pn?._mwRole;
  if (!worn) return null;
  if (pn._mwMark === 'quest') return 'quest';
  const service = pn._mwMarkService;
  if (service === 'tavern') return 'innkeeper';
  if (service === 'banking') return 'banker';
  if (service === 'repair') return 'smith';
  if (service === 'sell' || worn === 'merchant') return 'shopkeeper';
  return Object.hasOwn(ROLE_EMOTES, worn) ? worn : 'commoner';
}

/** A small dice of the person's own, seeded once: every person's timing their own, the same each time they are met. */
function roll(st) {
  st.dice = (Math.imul(st.dice ^ (st.dice >>> 15), 0x2c1b3c6d) + 0x297a2d39) >>> 0;
  return (st.dice >>> 8) / 0x1000000;
}
/** @param {any} st @param {ReadonlyArray<number>} r */
const between = (st, r) => r[0] + (r[1] - r[0]) * roll(st);
const pick = (st, list) => list[Math.min(list.length - 1, Math.floor(roll(st) * list.length))];

/**
 * One frame of a standing person's gestures: `pn` the person (their timers live on it), `a` their actor (its `emote`
 * and `emotes` written), `d` the player's ground distance (metres), `dt` seconds (0 while a talk window holds the street:
 * nothing moves). Answers the gesture begun, or null.
 * @param {any} pn @param {any} a @param {number} d @param {number} dt @param {string | null} [role]
 */
export function stepNpcEmotes(pn, a, d, dt, role = emoteRoleOf(pn)) {
  if (!role || !pn || !a) return null;
  const st = (pn._mwEmote ??= { t: 0, dice: (seedOf(pn) ^ 0x9e3779b9) >>> 0, next: 0, near: false, owed: false, greetAt: -Infinity, n: 0, code: 0, until: 0 });
  if (!st.next) st.next = between(st, NPC_EMOTE.firstGap);
  if (!(dt > 0)) {
    a.emote = st.code;
    a.emotes = st.n;
    return null;
  }
  st.t += dt;
  if (st.t >= st.until) st.code = 0;
  const table = ROLE_EMOTES[/** @type {keyof typeof ROLE_EMOTES} */ (role)] ?? ROLE_EMOTES.commoner;
  let begun = null;
  // a greeting is owed as the player comes near, and made once the gesture under way (if any) is done
  if (!st.near && d <= NPC_EMOTE.greetIn) {
    st.near = true;
    st.owed = st.t - st.greetAt >= NPC_EMOTE.greetEvery;
  } else if (st.near && d > NPC_EMOTE.greetOut) st.near = st.owed = false;
  if (st.owed && st.t >= st.until) {
    begun = pick(st, table.greet);
    st.greetAt = st.t;
    st.owed = false;
  } else if (d <= NPC_EMOTE.idleRange && st.t >= st.next) begun = pick(st, table.idle); // `next` is past the last one's end
  if (begun) {
    const spec = EMOTES[/** @type {keyof typeof EMOTES} */ (begun)];
    st.n = (st.n % 255) + 1;
    st.code = emoteCode(begun);
    st.until = st.t + spec.length;
    st.next = st.until + between(st, NPC_EMOTE.idleGap);
  }
  a.emote = st.code;
  a.emotes = st.n;
  return begun;
}

/** A person's seed for their dice: their record's own name seed where it has one, else their place. */
function seedOf(pn) {
  const s = pn.nameSeed ?? pn.npcData?.nameSeed ?? pn.hash ?? null;
  if (Number.isFinite(s)) return s | 0;
  return ((Math.round((pn.x ?? 0) * 7) * 73856093) ^ (Math.round((pn.z ?? 0) * 7) * 19349663)) | 0;
}
