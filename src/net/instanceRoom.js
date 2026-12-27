// @ts-check
// INSTANCES (2026-10-15, Mac: "Instead of one room for houses, dungeons, etc - for quests and other uses, including
// future work, lets implement an instanced system ... The player approaches, should be met with an enhanced UI popup that
// lets them select public or instanced (if applicable)"; bible/11-Multiplayer/Instances.md): AN INSTANCE IS A WORLD ROOM
// OF ITS OWN. The public room of a dungeon or a building (net/online.js roomKeyFor - `dungeon:m<mapId>`,
// `interior:m<mapId>.<key>`) with an owner and an epoch after it:
//
//   <public room>.i<owner>.<epoch>        dungeon:m187853213.i0f1e2d3c4b5a6978.89abcdef
//
// - `owner`, 16 hex: the account's digest (instanceOwnerOf). The relay checks it against the subject its token verified,
//   never a hello field (instanceAdmits).
// - `epoch`, 8 hex: what opened the room - a quest's own, minted at random the first time its instance opens and kept
//   in the quest's save (systems/instancePlaces.js questInstanceEpoch), or Privateer's Hold's, the character's digest
//   (holdEpochOf). Mac, of what an instance remembers: "Kept per owner, 30-min respawn" and "Kept until quest ends" - a
//   quest that ends takes its epoch with it, so no later quest keys its room (a uid would: quest.js nextUid restarts past
//   the uids a save still holds), and the room's memory is forgotten INSTANCE_TTL_MS (net/wire.js) after it last drained.
//
// A DUNGEON'S INSTANCE CARRIES ITS LAYOUT: its public room's key, size and curated-block tags included, so every page in
// it builds one layout, whose foes, doors and piles the room's streams and memory address by index. The untagged room
// is the dungeon whole (smallerDungeons.js dungeonSizeFor's `whole`), the layout a quest's markers are chosen on; a
// tagged one is the world's size for the dungeon, which every standing instance takes unless a quest needs the whole.
//
// It is a WORLD room (net/wire.js WORLD_ROOM admits it): the host's simulation, its acts, its loot, its memory and
// RESPAWN-30's half-hour, exactly as a public room's. Who comes in is the relay's to say: its owner, staff, or a member
// of the owner's party, which the hub answers (partyHoldsOwner). Mac: "You and your party".
//
// DOMAIN2 (bible/11-Multiplayer/Domains.md section 6): A GUILD'S CASTLE IS AN INSTANCE OWNED BY A GUILD - its owner the
// guild's digest (instanceGuildOwnerOf, a hash domain of its own, so no account's digest is ever a guild's), its epoch the
// one the account service minted when the castle was bought. The relay admits a socket whose verified token names that
// guild (`guild`), and no guest: the owner chose one owner a castle.
import { digest } from './privateInterior.js';

/** The owner's digest, in hex characters (eight bytes). */
export const INSTANCE_OWNER_HEX = 16;
/** The epoch's digest, in hex characters (four bytes). */
export const INSTANCE_EPOCH_HEX = 8;
/** The instance tag's spelling, ONE home: net/wire.js composes WORLD_ROOM from it. */
export const INSTANCE_TAG_SOURCE = '\\.i[0-9a-f]{16}\\.[0-9a-f]{8}';
/** DOMAIN2: the relay that admits a guild's own instance - a castle's (instanceAdmission's `guild` arm): an older one
 *  refuses every member but staff, so no page offers a castle's instance until its relay says this. */
export const GUILD_INSTANCE_RELAY_MIN = 276; // world276 (the eighth merge of main into #1184, 2026-10-28: past main's world275, SD-PARTY, already live); world275 (the seventh merge of main into #1184, 2026-10-28: past main's world274, LADDER-CUT); world274 (the fourth merge of main into #1184, 2026-10-27: past main's world272 and world273); world272 (the third merge of main into #1184, 2026-10-27: past MASTER-THREE's world271, main's); world271 (the second merge of main into #1184, 2026-10-27: past CHAT-POST's world270, main's); world270 (the merge of main into TESA, 2026-10-27: #1184's world269 folded into its world270 past BOW-TOPS's world269, main's): the merged release's (world256 on TESA's, renumbered past main's world256 to world259 at the merge, then world260 past main's world260 to world268 at the next)
/** Does the relay whose welcome said `v` admit a guild's instance? */
export const relaySupportsGuildInstances = (v) => {
  const m = /^world(\d+)$/.exec(typeof v === 'string' ? v : '');
  return !!m && Number(m[1]) >= GUILD_INSTANCE_RELAY_MIN;
};
/** DOMAIN2 (AUDIT DOMAINS R2): THE ROOMS A GUILD MAY OWN - the castles', each a crown city's own dungeon whole (its key the
 *  crown seat's, the city's own location: Sentinel's, Wayrest's and Daggerfall's - world/dungeon/dungeonTextures.js
 *  MAIN_STORY_DUNGEON_IDS, measured on the freeware's MAPS.BSA). The `guild` arm admits these alone: it admitted any room
 *  a guild's digest owned, so a modified client opened its whole guild a private copy of any dungeon or building. */
export const BAY_CASTLE_MAP_IDS = Object.freeze([6634853, 630439035, 1291010263]);
/** WW7-4 (bible/04-World/World-Wide.md WW7-4): AND EACH PROVINCE'S CAPITAL'S CASTLE but Cyrodiil's (Domains.md section 6: the
 *  Imperial City never - the White-Gold Tower's halls stand open to all) - its centre's map id, the crown seat's key
 *  (world/tamrielCapitals.js capitalPlaceId(k, 0): its lane 0x341, 0x80000, its ordinal k; Solitude 1 .. Helstrom 6). */
export const PROVINCE_CASTLE_MAP_IDS = Object.freeze(
  [1, 2, 3, 4, 5, 6].map((k) => ((0x341 << 20) | 0x80000 | k) >>> 0),
);
export const CASTLE_MAP_IDS = Object.freeze([...BAY_CASTLE_MAP_IDS, ...PROVINCE_CASTLE_MAP_IDS]);
const GUILD_ROOMS = new Set(CASTLE_MAP_IDS.map((k) => `dungeon:m${k}`));
/** The relay that admits an instance (net/wire.js RELAY_VERSION world208 - world206 then world207 on its branch, renumbered past SERPENT5's and ONE-BODY's at the merges): an older one keeps no memory for the key, gates
 *  nobody out of it, and drops the party pose's `ins` - so no page offers an instance until its relay says this. */
export const INSTANCE_RELAY_MIN = 208;
/** Does the relay whose welcome said `v` admit instances? */
export const relaySupportsInstances = (v) => {
  const m = /^world(\d+)$/.exec(typeof v === 'string' ? v : '');
  return !!m && Number(m[1]) >= INSTANCE_RELAY_MIN;
};

/**
 * The first relay that admits an instance of a dungeon built at the world's layout: its room key keeps the public
 * room's size and curated-block tags before the instance tag (`dungeon:m<id>.m.c2.i<owner>.<epoch>`). An older relay
 * holds such a key to no world room and gates nobody out of it, so a page keys every dungeon as an instance (the
 * standing rule, scenes/instanceDoor.js) only once its relay says this number or later.
 */
export const LAYOUT_INSTANCE_RELAY_MIN = 369;
/**
 * Does the relay whose welcome said `v` admit an instance at the world's layout?
 * @param {unknown} v the welcome's relay version, `world<N>`
 * @returns {boolean}
 */
export const relaySupportsLayoutInstances = (v) => {
  const m = /^world(\d+)$/.exec(typeof v === 'string' ? v : '');
  return !!m && Number(m[1]) >= LAYOUT_INSTANCE_RELAY_MIN;
};

/**
 * The first relay that admits an instance of one of Cyrodiil's elite halls. An older one refuses every hall's instance
 * at its door and turns the player out, so a page keys a hall as an instance only once its relay says this number or
 * later. Until then the hall is the shared room it was.
 */
export const HALL_INSTANCE_RELAY_MIN = 383;
/**
 * Does the relay whose welcome said `v` admit an instance of one of Cyrodiil's elite halls?
 * @param {unknown} v the welcome's relay version, `world<N>`
 * @returns {boolean}
 */
export const relaySupportsHallInstances = (v) => {
  const m = /^world(\d+)$/.exec(typeof v === 'string' ? v : '');
  return !!m && Number(m[1]) >= HALL_INSTANCE_RELAY_MIN;
};

/** The hub's internal door a place room asks whether an account's party holds an instance's owner (partyHoldsOwner). */
export const INSTANCE_INTERNAL_KIN = '/internal/instance/kin';
/** How long a place room keeps the hub's YES for one account and owner, and how often it asks again for a member it let
 *  in as the owner's party while that member stays (a kick, a lapse, the owner gone out of the party) - a no is never
 *  kept, so a party just joined is heard at once. */
export const INSTANCE_KIN_KEEP_MS = 15_000;
/** The relay's refusal of an instance's door - its error frame's word, one home for both ends (the page says it: its
 *  own instance door, scenes/instanceDoor.js refused). */
export const INSTANCE_DOOR_WORD = 'private instance';

/** A rerolled dungeon's day: the UTC day its layout was drawn for (world/dungeon/dungeonDayRoll.js), six digits at most. */
const DAY_TAG_LIMIT = 1_000_000;
/** A dungeon's public room at any layout: its map id, then its size's tag and its curated block's (net/wire.js
 *  dungeonRoomTag), then its day's (dungeonDayTag). The untagged room is the dungeon whole. A day is no layout tag: a
 *  rerolled dungeon with no size or curated tag is laid whole. ONE home: net/wire.js composes WORLD_ROOM from it. */
export const DUNGEON_BASE_SOURCE = 'dungeon:m[1-9]\\d{0,9}(?:\\.[ms])?(?:\\.c[1-9]\\d{0,2})?(?:\\.d[1-9]\\d{0,5})?';
/**
 * The tag a rerolled dungeon's room carries for the day its layout was drawn for, or '' for none.
 * @param {unknown} day the UTC day (dungeonDayRoll.js rolledDayOf), or null for a layout laid on the map id
 * @returns {string}
 */
export const dungeonDayTag = (day) =>
  Number.isSafeInteger(day) && Number(day) > 0 && Number(day) < DAY_TAG_LIMIT ? `.d${day}` : '';
/** The public rooms an instance may stand beside: a dungeon at any layout and a building - the two world rooms of a place. */
const PUBLIC_ROOM = new RegExp(`^(?:${DUNGEON_BASE_SOURCE}|interior:m[1-9]\\d{0,9}\\.[1-9]\\d{0,7})$`);
const INSTANCE_ROOM = new RegExp(
  `^(${DUNGEON_BASE_SOURCE}|interior:m[1-9]\\d{0,9}\\.[1-9]\\d{0,7})\\.i([0-9a-f]{${INSTANCE_OWNER_HEX}})\\.([0-9a-f]{${INSTANCE_EPOCH_HEX}})$`,
);
/** A dungeon's public room: its whole room (map id alone), the layout tags after it, and its day's digits. */
const DUNGEON_BASE = /^(dungeon:m[1-9]\d{0,9})((?:\.[ms])?(?:\.c[1-9]\d{0,2})?)(?:\.d([1-9]\d{0,5}))?$/;
const OWNER_RE = new RegExp(`^[0-9a-f]{${INSTANCE_OWNER_HEX}}$`);
const EPOCH_RE = new RegExp(`^[0-9a-f]{${INSTANCE_EPOCH_HEX}}$`);
/** An account's or a character's id, as the private rooms read one (net/privateInterior.js). */
const identity = (v) => typeof v === 'string' && /^[A-Za-z0-9_-]{4,64}$/.test(v);

/** Is `v` an epoch's spelling - eight lower-case hex? */
export const isInstanceEpoch = (v) => typeof v === 'string' && EPOCH_RE.test(v);

/** The owner's digest of an account, or null for no account. */
export async function instanceOwnerOf(account) {
  return identity(account) ? digest(`instance:account:${account}`, INSTANCE_OWNER_HEX / 2) : null;
}
/** DOMAIN2: the owner's digest of a GUILD - a castle's instance's - or null for no guild. Its own hash domain
 *  (`instance:guild:`), so it is never an account's. */
export async function instanceGuildOwnerOf(guild) {
  return identity(guild) ? digest(`instance:guild:${guild}`, INSTANCE_OWNER_HEX / 2) : null;
}
/** The epoch of a character's instance of Privateer's Hold - no quest opens it, the Hold itself does (HOLD-ONCE: online
 *  its public room is entered once), so it is the character's for good - or null for no character. */
export async function holdEpochOf(character) {
  return identity(character) ? digest(`instance:epoch:${character}:hold`, INSTANCE_EPOCH_HEX / 2) : null;
}

/** The instance `{ owner, epoch }` of the public room `publicKey` - its key, or null for a room no instance stands beside
 *  (a cell, an owned room) or a malformed owner or epoch. A dungeon's room at any layout keeps its tags in the key. */
export function instanceRoomOf(publicKey, instance) {
  if (typeof publicKey !== 'string' || !PUBLIC_ROOM.test(publicKey)) return null;
  const owner = instance?.owner,
    epoch = instance?.epoch;
  if (typeof owner !== 'string' || !OWNER_RE.test(owner) || !isInstanceEpoch(epoch)) return null;
  return `${publicKey}.i${owner}.${epoch}`;
}
/**
 * The place a public room stands for, whatever its layout: a dungeon's whole room (`dungeon:m<id>`) for a dungeon room
 * at any size or curated block, a building's room as it is. Two instances of one dungeon at two layouts are one place.
 * @param {unknown} base a public room's key (instanceOf's `base`)
 * @returns {string|null} the place's key, or null for a key that is no public room
 */
export function instancePlaceOf(base) {
  if (typeof base !== 'string' || !PUBLIC_ROOM.test(base)) return null;
  return DUNGEON_BASE.exec(base)?.[1] ?? base;
}
/**
 * Is this public room a dungeon whole - Daggerfall's own layout, no size and no curated block? An instance of it builds
 * the whole dungeon; an instance of a tagged room builds the world's layout its tags name.
 * @param {unknown} base a dungeon's public room key
 * @returns {boolean} false for a tagged dungeon room and for anything that is not a dungeon's room
 */
export function dungeonBaseWhole(base) {
  const m = typeof base === 'string' ? DUNGEON_BASE.exec(base) : null;
  return !!m && m[2] === '';
}
/**
 * The epoch of an owner's standing dungeon instance: the one room the owner (a player alone, or a party's leader) keys
 * at every dungeon, so a party member who knows only the leader's account finds the same room the leader does. Its own
 * hash domain, so it is never a quest's, the Hold's or the remains' epoch.
 * @param {unknown} owner the owner's digest (instanceOwnerOf)
 * @returns {Promise<string|null>} eight hex, or null for a malformed owner
 */
export async function standingEpochOf(owner) {
  return typeof owner === 'string' && OWNER_RE.test(owner)
    ? digest(`instance:epoch:${owner}:standing`, INSTANCE_EPOCH_HEX / 2)
    : null;
}
/** An instance room's parts - `{ base, owner, epoch }`, `base` its public room - or null for any other key. */
export function instanceOf(key) {
  const m = typeof key === 'string' ? INSTANCE_ROOM.exec(key) : null;
  return m ? { base: m[1], owner: m[2], epoch: m[3] } : null;
}
/** Is this key an instance's room? */
export const isInstanceRoom = (key) => instanceOf(key) != null;
/**
 * The day a rerolled dungeon's room names, an instance's too: the UTC day its layout was drawn for, or null for a room
 * that names none.
 * @param {unknown} key a room's key
 * @returns {?number}
 */
export function dungeonRoomDayOf(key) {
  const base = instanceOf(key)?.base ?? key;
  const match = typeof base === 'string' ? DUNGEON_BASE.exec(base) : null;
  return match?.[3] ? Number(match[3]) : null;
}
/** A party pose's word for the instance a member stands in (`ins`: its owner and epoch, 25 characters), or null. */
export function instanceWord(instance) {
  const owner = instance?.owner,
    epoch = instance?.epoch;
  return typeof owner === 'string' && OWNER_RE.test(owner) && isInstanceEpoch(epoch) ? `${owner}.${epoch}` : null;
}
/** The instance a party pose's `ins` names, `{ owner, epoch }`, or null. */
export function instanceOfWord(word) {
  const m = typeof word === 'string' ? /^([0-9a-f]{16})\.([0-9a-f]{8})$/.exec(word) : null;
  return m ? { owner: m[1], epoch: m[2] } : null;
}

/**
 * THE RELAY'S DOOR: by what right may the account `subject` (the token's verified subject - never a hello field) stand in
 * the instance room `key`? 'staff', 'owner', 'guild' (DOMAIN2: `guild` the guild the verified token names, whose digest
 * owns the room - a castle's, CASTLE_MAP_IDS' alone), or 'party' - asked of `kin(subject, owner)`, the hub's word (partyHoldsOwner), a member of
 * the owner's party, whom the room asks again while it stays. Null for none, and for anything but an instance's key.
 */
export async function instanceAdmission(key, subject, { staff = false, kin = null, guild = null } = {}) {
  const r = instanceOf(key);
  if (!r || !identity(subject)) return null;
  if (staff) return 'staff';
  if (r.owner === (await instanceOwnerOf(subject))) return 'owner';
  if (guild != null && GUILD_ROOMS.has(r.base) && r.owner === (await instanceGuildOwnerOf(guild))) return 'guild'; // a castle's, whole (AUDIT DOMAINS R2)
  return typeof kin === 'function' && (await kin(subject, r.owner)) ? 'party' : null;
}
/** May the account `subject` stand in the instance room `key`? (instanceAdmission's yes or no.) */
export const instanceAdmits = async (key, subject, opts = {}) => (await instanceAdmission(key, subject, opts)) != null;

/** THE HUB'S ANSWER: does the party whose members are `members` (account ids) hold `subject` and another member whose
 *  digest is `owner`? */
export async function partyHoldsOwner(members, subject, owner) {
  if (!Array.isArray(members) || !members.includes(subject) || typeof owner !== 'string' || !OWNER_RE.test(owner))
    return false;
  for (const m of members) {
    if (m === subject || !identity(m)) continue;
    if ((await instanceOwnerOf(m)) === owner) return true;
  }
  return false;
}
