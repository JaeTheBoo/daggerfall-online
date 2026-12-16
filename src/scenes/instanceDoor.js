// THE DOOR, the page's half of an instance. The law is systems/instancePlaces.js's (what the door offers, where a
// quest's things stand) and net/instanceRoom.js's (the room). This module holds what a page must: the account's digest
// (async, worked out once), the popup (ui/talkWindow.js ChoiceWindow), and the one rule for every other way into a
// place. The hosts construct it once and ask it; it grows here, not in them.
//
// THE POPUP IS A PLAYER'S DOOR'S ALONE. A host asks `choose`, through `atDoor`, when the player takes a door, and awaits
// the answer; the entry itself (worldModes.js tryEnterDungeon, enterInteriorCore) is handed the entry decided,
// `{ instance, whole }`, and never asks. Every other way in (a quest's `teleport pc` and `transfer pc`, a Recall, a load,
// a staff landing, the cemetery, the Abyss, the arena) asks `entryFor`, which never shows anything. A popup asked from
// inside the entry would answer "not entered" to a quest's transfer and strand the player outside.
//
// THE STANDING RULE. Where the relay keys an instance at the world's layout (layoutOk), every dungeon but the shared
// castles and the undercroft is a standing instance: the room my party already stands in, else my party leader's, else
// mine. Its one popup asks only where my quest needs the full dungeon and my party stands in a smaller one.
//
// THE DOOR REMEMBERS THE PARTY'S ROOM. A pose names a member's room only while they stand inside, so a party that fell
// together came back to the door with no pose naming its room. The room the relay last joined this page to is kept
// (poseWord), forgotten if the relay shuts it on me (refused), and offered after the rooms members stand in. It lives
// as long as the page: a reload inside records the room in the save, a reload outside forgets it.
//
// deps: online(); instanceOk() - the relay admits instances (relaySupportsInstances); layoutOk() - it keys one at the
// world's layout (relaySupportsLayoutInstances); hallOk() - it admits a Cyrodiil hall's (relaySupportsHallInstances);
// account(), character() - the verified account and the character's id; leader() - my party's leader's account, or
// null; members() - the party's OTHER members, each with its pose `p`; questMachine(); openOverlay(window, onClosed) -
// true when the window went up; say(line); wild() - the player stands on the open sea, where nothing keeps an
// instance; remains() - where the line's remains lie; castle(site) - my guild's own castle at this dungeon,
// `{ guild, epoch }`, or null; startLair(mapId) - a province start's dungeon whose commission is still in it.
import { ChoiceWindow } from '../ui/talkWindow.js';
import { t, getLocalizedLocationName } from '../systems/textManager.js';
import { SITE_TYPES } from '../systems/quest/place.js';
import {
  instanceOwnerOf,
  instanceGuildOwnerOf,
  holdEpochOf,
  standingEpochOf,
  instanceOf,
  instanceOfWord,
  instancePlaceOf,
  isInstanceRoom,
  INSTANCE_DOOR_WORD,
} from '../net/instanceRoom.js';
import { rolledDayOf } from '../world/dungeon/dungeonDayRoll.js';
import { roomKeyFor } from '../net/online.js';
import { wdunHallOfRoom, seaRoomCell } from '../net/wire.js';
import {
  openerQuestOf,
  partnerInstances,
  instanceOffer,
  questDungeonWhole,
  questsAtSite,
  questInstanceEpoch,
  remainsWholeAt,
  remainsInstanceEpoch,
  startPublicShut,
  isSharedDungeon,
  standingOwnerAccount,
  sharesParty,
  partyRoomAt,
} from '../systems/instancePlaces.js';
import { isPrivateersHold } from '../systems/startDungeon.js'; // HOLD-ONCE: online the Hold's public room is entered once - its instance any time
import { relaidOnline } from '../world/smallerDungeons.js'; // QUEST-ELSEWHERE: the size the world builds a dungeon's public room at (DELVE II: and its curated block)

/** The words, one home - drafted in the thirteen whole languages (locales/), keys under `instance.door`. */
export const INSTANCE_TEXT = Object.freeze({
  line: () => t('instance.door.line', 'Enter the shared world, or an instance of your own for you and your party?'),
  holdLine: () =>
    t(
      'instance.door.holdLine',
      "Privateer's Hold is closed to the public. You may enter an instance of your own, for you and your party.",
    ),
  public: () => t('instance.door.public', 'Public'),
  mine: () => t('instance.door.mine', 'Your instance'),
  join: (name) => t('instance.door.join', "{name}'s instance", { name }),
  castle: () => t('instance.door.castle', "Your guild's castle"), // DOMAIN2: the guild's own castle (Domains.md 6)
  castleLine: () =>
    t(
      'instance.door.castleLine',
      "Enter the shared castle, or your guild's own? Only your guild's members can enter it.",
    ),
  leave: () => t('instance.door.leave', 'Leave'),
  questHere: () => t('instance.door.questHere', "Your quest's business here waits in your instance."),
  questPublic: () =>
    t(
      'instance.door.questPublic',
      "Your quest's business here is only in your instance. The shared dungeon is smaller and has none of it.",
    ),
  unavailable: () => t('instance.door.unavailable', 'Your instance could not be opened. Try again in a moment.'),
  refused: () =>
    t('instance.door.refused', 'That instance is closed to you. Only its owner and their party can enter.'),
  party: () => t('instance.door.party', 'Join your party'),
  questFull: () => t('instance.door.questFull', "Your quest's full dungeon"),
  splitLine: () =>
    t(
      'instance.door.splitLine',
      "Your party is in the smaller dungeon. Your quest's business is only in the full one.",
    ),
  questInFull: () =>
    t(
      'instance.door.questInFull',
      "Your quest's business here is only in the full dungeon. Leave and enter again to go there.",
    ),
});

/** An entry: the place's public room, as the world lays it. */
const PUBLIC = Object.freeze({ instance: null, whole: false });

/** A dungeon's site, from the location its door names. QUEST-ELSEWHERE (FIELD BUGS 2026-10-16c): `relaid` - online the
 *  world builds its public room smaller, where a quest's things never stand (systems/instancePlaces.js questMountsHere)
 *  and the line's remains laid whole never lie (remainsWholeAt). AUDIT FB1019f B1: the size BUILT
 *  (world/smallerDungeons.js builtSizeFor, relaidOnline), the size the mount reads (worldModes.js mountQuestResources' dungeonRoomSize) -
 *  never the size drawn, which a dungeon at or under its size's threshold never takes: its public room is the dungeon
 *  whole, and its quest's things and its remains stand there. */
export const dungeonSite = (dfLocation) => {
  const mapId = (Number(dfLocation?.mapTableData?.mapId) || 0) >>> 0;
  return {
    siteType: SITE_TYPES.Dungeon,
    mapId,
    buildingKey: 0,
    layout: null,
    isHold: isPrivateersHold(dfLocation),
    home: false,
    name: dfLocation?.name ? getLocalizedLocationName(mapId, dfLocation.name) : '',
    relaid: relaidOnline(dfLocation),
    shared: isSharedDungeon(mapId), // a castle or the fighters' hall: one room for everyone, never a standing instance
    day: rolledDayOf(dfLocation), // a rerolled dungeon's day: each day's layout is a room of its own
  };
};
/** A building's site in the town `mapId`, from its building record (buildingDataForDoor's): `layout` its town's (the
 *  room's - WD3), `home` a player's home or a house of the player's own - whose room is its owner's, never an instance. */
export const buildingSite = (mapId, building, { layout = null, home = false } = {}) => ({
  siteType: SITE_TYPES.Building,
  mapId: (Number(mapId) || 0) >>> 0,
  buildingKey: (Number(building?.buildingKey) || 0) >>> 0,
  layout,
  isHold: false,
  home: !!home,
  name: '',
});
/** The place's public room - the room an instance of it stands beside (net/instanceRoom.js): a dungeon whole on its
 *  day's layout, a building in its town's layout. Null for a place no room keys. */
export const siteBase = (site) =>
  roomKeyFor({
    host: 'world',
    mode: site?.siteType === SITE_TYPES.Building ? 'interior' : 'dungeon',
    mapId: site?.mapId ?? 0,
    buildingKey: site?.buildingKey ?? 0,
    layout: site?.layout ?? null,
    day: site?.day ?? null,
  });
/**
 * Does this place keep no instance? A home is its owner's room, and an isle's dungeon is the open sea's, whose instance
 * the relay refuses (seaRoomCell). A Cyrodiil hall keeps one only at a relay that admits it, since an older relay turns
 * the player out of the hall's instance. A place no room keys keeps none either.
 * @param {object} site a place's site (dungeonSite, buildingSite)
 * @param {boolean} hallOk the relay admits an instance of a Cyrodiil hall (relaySupportsHallInstances)
 * @returns {boolean}
 */
const keepsNone = (site, hallOk) => {
  const base = siteBase(site);
  const shutHall = wdunHallOfRoom(base) != null && !hallOk;
  return !base || !!site.home || shutHall || seaRoomCell(base) != null;
};

export function createInstanceDoor(deps) {
  let ownerFor = null,
    owner = null; // the account the owner digest is of, and the digest
  let refusedRoom = null; // the instance room whose refusal was said (refused)
  let stood = null; // WIPE-RETURN: the instance room the relay last joined me to (poseWord), kept past its leave - its key
  const said = new WeakSet(); // the builds whose quest-elsewhere line was said (questElsewhere)
  const online = () => !!deps.online?.();
  const machine = () => deps.questMachine?.() ?? null;
  /** Instances may be had here: online, at a relay that keeps them, at a place that keeps one. */
  const can = (site) => online() && !!deps.instanceOk?.() && !keepsNone(site, !!deps.hallOk?.()) && !deps.wild?.();
  /** HEIR-WHOLE: the line's remains that lie in this place whole, where its public room is laid smaller
   *  (systems/instancePlaces.js remainsWholeAt). */
  const remainsHere = (site) => remainsWholeAt(deps.remains?.() ?? [], site);
  /** A running quest of mine names this place (the Hold is no quest's) - or the death quest does: the line's remains lie
   *  in it whole (HEIR-WHOLE), which only a build of its own stands. */
  const questHere = (site) => !site.isHold && (openerQuestOf(machine(), site) != null || remainsHere(site).length > 0);
  /** START-INSTANCE: a province start's dungeon whose public room cannot stand its commission (startPublicShut). */
  const startShut = (site) =>
    startPublicShut({
      startLair: !!deps.startLair?.(site.mapId),
      questHere: questHere(site),
      relaid: site.relaid === true,
    });
  /** My owner digest - worked out once an account. */
  async function myOwner() {
    const a = deps.account?.() ?? null;
    if (!a) return null;
    if (ownerFor !== a) {
      ownerFor = a;
      owner = await instanceOwnerOf(a);
    }
    return owner;
  }
  /** My instance of `site`: my owner, and the epoch of the quest that names it (the oldest - its own, kept in its save:
   *  questInstanceEpoch, minted here the first time), or the Hold's (my character's) - or, no quest of the machine's
   *  naming it, the remains' that lie in it whole (HEIR-WHOLE: the first of the line's there, remainsInstanceEpoch). A
   *  quest's room stands the remains too: both are the dungeon whole. */
  async function mine(site) {
    const o = await myOwner();
    const epoch = site.isHold
      ? await holdEpochOf(deps.character?.() ?? null)
      : (questInstanceEpoch(openerQuestOf(machine(), site)) ?? (await remainsInstanceEpoch(remainsHere(site)[0])));
    return o && epoch ? { owner: o, epoch } : null;
  }
  /** HEIR-WHOLE: the epochs of the rooms the line's remains here open - one a row. */
  const remainsEpochs = (site) => Promise.all(remainsHere(site).map(remainsInstanceEpoch));
  /** The party's other members' owner digests, by account. */
  async function partyOwners() {
    const members = deps.members?.() ?? [];
    return new Map(await Promise.all(members.map(async (m) => [m?.acct, await instanceOwnerOf(m?.acct)])));
  }
  /** The party's instances standing at `site` whose owners are in the party (systems/instancePlaces.js partnerInstances) -
   *  then the room I last stood in there (WIPE-RETURN), while its owner is in the party. */
  async function partnersAt(site) {
    const owners = await partyOwners();
    return partnerInstances(
      deps.members?.() ?? [],
      siteBase(site),
      (acct) => owners.get(acct) ?? null,
      instanceOf(stood),
    );
  }
  /** DOMAIN2: my guild's castle at `site` as the door keys it - `{ owner, epoch }`, the guild's digest - or null. A castle
   *  is a DUNGEON (AUDIT DOMAINS R1: a building's site carries its town's map id, which is the crown seat's key and so the
   *  castle's - every shop and tavern door of the crown city offered the castle, and opened a guild's copy of the shop). */
  async function castleHere(site) {
    const c = site?.siteType === SITE_TYPES.Dungeon ? (deps.castle?.(site) ?? null) : null;
    const owner = c?.guild ? await instanceGuildOwnerOf(c.guild) : null;
    return owner && c.epoch ? { owner, epoch: c.epoch } : null;
  }
  /** Is every way into this place a standing instance: a dungeon that keeps one and is no shared castle or hall, at a
   *  relay that keys an instance at the world's layout? */
  const standing = (site) => site?.siteType === SITE_TYPES.Dungeon && !site.shared && can(site) && !!deps.layoutOk?.();
  /**
   * The standing room this page keys at `site`: its owner the party leader while I share a party, else me
   * (systems/instancePlaces.js standingOwnerAccount), its epoch that owner's one standing epoch. Alone, the Hold is my
   * character's own room, as it always was: a new character starts there, and another character of the account may
   * have cleared the account's room.
   * @param {object} site a dungeon's site
   * @returns {Promise<{ owner: string, epoch: string }|null>} null while no account is known
   */
  async function standingRoom(site) {
    const me = deps.account?.() ?? null;
    const members = deps.members?.() ?? [];
    const account = standingOwnerAccount({ me, leader: deps.leader?.() ?? null, members });
    const roomOwner = account === me ? await myOwner() : await instanceOwnerOf(account);
    const epoch =
      site?.isHold && !sharesParty({ me, members })
        ? await holdEpochOf(deps.character?.() ?? null)
        : await standingEpochOf(roomOwner);
    return roomOwner && epoch ? { owner: roomOwner, epoch } : null;
  }
  /**
   * The room my party stands in at `site` (systems/instancePlaces.js partyRoomAt): the leader's, the others', then the
   * room I last stood in there - each only while its owner is me or in my party. A dungeon the world does not re-lay has
   * one layout, so its whole room is its world's room and any of the party's rooms will do.
   * @param {object} site a dungeon's site
   * @param {boolean|null} whole the layout asked for, or null for any
   */
  async function partyRoomHere(site, whole) {
    const owners = await partyOwners();
    return partyRoomAt({
      members: deps.members?.() ?? [],
      place: instancePlaceOf(siteBase(site)),
      ownerOf: (acct) => owners.get(acct) ?? null,
      leader: deps.leader?.() ?? null,
      mine: await myOwner(),
      stood: instanceOf(stood),
      whole: site.relaid === true ? whole : null,
    });
  }
  /**
   * THE STANDING RULE, never asked. A staff landing goes where it landed. The layout is the one recorded, so a saved
   * position stands in its own blocks; with nothing recorded, whole where my quest or the line's remains need it, else
   * the world's. The room: my party's here at that layout, a recorded room I may still stand in, else the standing room.
   * @param {object} site a dungeon's site
   * @param {{ ins?: string|null, whole?: boolean, staff?: boolean }|undefined} recorded a save's, anchor's or staff's
   * @returns {Promise<{ instance: { owner: string, epoch: string }|null, whole: boolean }>}
   */
  async function standingEntry(site, recorded) {
    const kept = instanceOfWord(recorded?.ins);
    if (kept && recorded?.staff === true) return { instance: kept, whole: recorded.whole === true };
    const whole = recorded != null ? recorded.whole === true : questHere(site);
    const party = await partyRoomHere(site, recorded != null || whole ? whole : null);
    if (party) return { instance: { owner: party.owner, epoch: party.epoch }, whole: party.whole };
    if (kept && (await stillHeld(site, kept, false))) return { instance: kept, whole };
    return { instance: await standingRoom(site), whole };
  }
  /**
   * A PLAYER'S DOOR under the standing rule: no popup, except where a quest of mine needs the dungeon whole while my
   * party stands only in the world's smaller layout here. Then I join the party, or open the quest's full dungeon under
   * the same owner so the party can follow, or leave.
   * @param {object} site a dungeon's site
   * @returns {Promise<{ instance: object|null, whole: boolean }|null>} null for Leave
   */
  async function standingDoor(site) {
    const split = questHere(site) && !(await partyRoomHere(site, true)) ? await partyRoomHere(site, false) : null;
    if (split) {
      const pick = await askRows(
        [site.name ?? '', INSTANCE_TEXT.splitLine()],
        [
          { label: INSTANCE_TEXT.party(), value: 'party' },
          { label: INSTANCE_TEXT.questFull(), value: 'quest' },
        ],
      );
      if (pick === null) return null;
      if (pick === 'party') return { instance: { owner: split.owner, epoch: split.epoch }, whole: false };
    }
    return standingEntry(site, undefined);
  }
  /**
   * Lays a numbered choice over whatever is open and awaits it: Digit1.. a row, Escape to leave. A keyed menu takes its
   * codes alone (ui/talkWindow.js), so Leave is the Escape key's row. A window closed any other way (replaced, disposed)
   * answers null, so no door is left waiting on nothing.
   * @param {string[]} lines the window's text; empty lines are dropped
   * @param {{ label: string, value: any }[]} rows at most INSTANCE_ROWS_MAX
   * @returns {Promise<any>} the chosen row's value, or null for Leave
   */
  function askRows(lines, rows) {
    return new Promise((resolve) => {
      let settled = false;
      const done = (value) => {
        if (!settled) {
          settled = true;
          resolve(value);
        }
      };
      const options = rows.map((row, i) => ({
        code: `Digit${i + 1}`,
        label: `${i + 1} - ${row.label}`,
        action: () => done(row.value),
      }));
      options.push({ code: 'Escape', label: `Esc - ${INSTANCE_TEXT.leave()}`, action: () => done(null) });
      const win = new ChoiceWindow({ lines: lines.filter(Boolean), options });
      const dispose = typeof win.dispose === 'function' ? win.dispose.bind(win) : null;
      win.dispose = () => {
        done(null);
        dispose?.();
      };
      if (deps.openOverlay?.(win, () => done(null)) !== true) done(null);
    });
  }
  /** May a RECORDED instance (a save's, an anchor's, a staff landing's) still be stood in? A staff landing's always (the
   *  relay admits staff); mine while what opened it runs - the Hold's for good, a quest's while a running quest that names
   *  the place holds its epoch (an ended quest's room is never keyed again: Mac's "Kept until quest ends"), the remains'
   *  while they lie there whole (HEIR-WHOLE - taken up, the death quest's place is the heir's keeping); a partner's while
   *  its owner is in my party (the relay's own law). */
  async function stillHeld(site, inst, staff) {
    if (!inst) return false;
    if (staff) return true;
    if (inst.owner === (await myOwner()) && inst.epoch === (await standingEpochOf(inst.owner))) return true; // my standing room, at any dungeon
    if (inst.owner === (await myOwner()))
      return site.isHold
        ? inst.epoch === (await holdEpochOf(deps.character?.() ?? null))
        : questsAtSite(machine(), site).some((q) => q.instanceEpoch === inst.epoch) ||
            (await remainsEpochs(site)).includes(inst.epoch);
    const castle = await castleHere(site); // DOMAIN2: my guild's castle while it is still my guild's, at the epoch it keeps
    if (castle && inst.owner === castle.owner) return inst.epoch === castle.epoch;
    return [...(await partyOwners()).values()].includes(inst.owner);
  }

  /**
   * EVERY WAY IN BUT A PLAYER'S DOOR: the entry `{ instance, whole }` for `site`, never asked.
   * `recorded` - what a save, an anchor or a staff landing recorded of the place (`{ ins, whole, staff }`: its instance's
   *   word, net/instanceRoom.js instanceWord, absent for its public room; whether it stood whole; a staff landing's): that
   *   instance where it may still be had (stillHeld), else the public room laid as it was - an instance's place whole, so
   *   the recorded position stands in the blocks it was taken in. Undefined: nothing recorded -
   * a quest's place its instance (a partner's standing there first - the party together - then the partner's room I
   *   last stood in there, WIPE-RETURN - else mine), and where none can be had (an older relay, no account yet) its
   *   public room whole (questDungeonWhole: its markers are the whole's);
   * the Hold mine (HOLD-ONCE refuses its public room at the entry);
   * anywhere else the public room, as it always was.
   * Where every dungeon is a standing instance (standing), a dungeon takes the standing rule instead (standingEntry).
   */
  async function entryFor(site, recorded = undefined) {
    if (!online()) return PUBLIC;
    if (standing(site)) return standingEntry(site, recorded);
    const ok = can(site);
    if (recorded != null && !(recorded.ins == null && startShut(site))) {
      // AUDIT START-INSTANCE S3: a Recall to the shut public room goes in by the quest
      const inst = instanceOfWord(recorded.ins);
      if (ok && (await stillHeld(site, inst, recorded.staff === true))) return { instance: inst, whole: true };
      return { instance: null, whole: !!(recorded.whole || inst) };
    }
    const quest = questHere(site);
    if (!quest && !site.isHold) return PUBLIC;
    const fallback = {
      instance: null,
      whole: questDungeonWhole({ online: true, instanceOk: false, questHere: quest }),
    };
    if (!ok) return fallback;
    const partner = (await partnersAt(site))[0];
    if (partner) return { instance: { owner: partner.owner, epoch: partner.epoch }, whole: true };
    const inst = await mine(site);
    return inst ? { instance: inst, whole: true } : fallback;
  }

  /**
   * A PLAYER'S DOOR: the popup where there is a choice (systems/instancePlaces.js instanceOffer - a quest's place, the
   * Hold, a partner's instance standing here), awaited; else entryFor's answer. Resolves to the entry, or null for Leave
   * (Esc, or the window closed any other way - replaced, disposed: never a door left waiting on nothing). A dungeon
   * under the standing rule asks only where a quest and the party's layout part (standingDoor).
   */
  async function choose(site) {
    if (online() && standing(site)) return standingDoor(site);
    const ok = can(site);
    const castle = ok ? await castleHere(site) : null; // DOMAIN2: my guild's own castle, where it stands here
    const startLair = !!deps.startLair?.(site.mapId); // START-INSTANCE: a province start's dungeon, its commission still in it
    const rows = instanceOffer({
      online: online(),
      instanceOk: ok,
      isHold: !!site.isHold,
      questHere: questHere(site),
      relaid: site.relaid === true,
      partners: ok ? await partnersAt(site) : [],
      castle,
      startLair,
    }); // QUEST-FIRST: Public last where the quest's dungeon is laid smaller
    if (!rows) {
      if (startShut(site)) deps.say?.(INSTANCE_TEXT.questHere()); // AUDIT START-INSTANCE S2: no popup, so the line says why
      return entryFor(site);
    }
    // A quest's place laid smaller in public says, before the choice, that its things stand in the instance alone; the
    // line said once inside came after Public was chosen. The death quest's remains laid whole count among them.
    const quest = !site.isHold && !startLair && site.relaid === true && questHere(site); // START-INSTANCE: no Public row to warn of
    const castleOnly = !quest && rows.every((r) => r.kind === 'public' || r.kind === 'castle'); // DOMAIN2: a castle's door says what a castle is
    const rowLabel = (r) =>
      r.kind === 'public'
        ? INSTANCE_TEXT.public()
        : r.kind === 'mine'
          ? INSTANCE_TEXT.mine()
          : r.kind === 'castle'
            ? INSTANCE_TEXT.castle()
            : INSTANCE_TEXT.join(r.name);
    const row = await askRows(
      [
        site.name ?? '',
        site.isHold ? INSTANCE_TEXT.holdLine() : castleOnly ? INSTANCE_TEXT.castleLine() : INSTANCE_TEXT.line(),
        quest ? INSTANCE_TEXT.questPublic() : '',
      ],
      rows.map((r) => ({ label: rowLabel(r), value: r })),
    );
    if (!row) return null;
    if (row.kind === 'public') return PUBLIC;
    const inst = row.kind === 'mine' ? await mine(site) : { owner: row.owner, epoch: row.epoch };
    if (!inst) {
      deps.say?.(INSTANCE_TEXT.unavailable());
      return null;
    }
    return { instance: inst, whole: true };
  }

  return {
    choose,
    entryFor,
    /**
     * THE NEW GAME'S START in Privateer's Hold: a standing instance where every dungeon is one - mine, or my party
     * leader's - else null, the Hold's public room, the one shared start an older relay keeps.
     * @param {object} site the Hold's site (dungeonSite)
     * @returns {Promise<{ instance: object|null, whole: boolean }|null>}
     */
    async startEntry(site) {
      return online() && standing(site) ? standingEntry(site, undefined) : null;
    },
    dungeonSite,
    buildingSite,
    /** A player's door (worldModes.js activateStaticDoor): asked, then `go(entry)` - a Leave enters nothing and the press is
     *  spent (true: its caller says nothing more). */
    async atDoor(site, go) {
      const entry = await choose(site);
      return entry ? go(entry) : true;
    },
    /** The party pose's `ins` (net/wire.js validPartyPose): inside, the instance room the relay joined me to (`room`) - never
     *  the one I meant to enter (a private room wins the key, a refused one is none) - so a partner is offered what is there.
     *  WIPE-RETURN: and the door keeps it (`stood`) - the pose stops naming it the moment I leave it (a death leaves the room
     *  at once, world.js onlineFrame), and its place's door offers it to me again. The pose is composed whenever the page
     *  has its hub link, in a party or not (world.js partyFrame). */
    poseWord(mode, room) {
      if (mode === 'exterior' || !isInstanceRoom(room)) return {};
      stood = room;
      return { ins: room };
    },
    /** THE RELAY SHUT AN INSTANCE'S DOOR on `session` (net/instanceRoom.js INSTANCE_DOOR_WORD: not its owner, staff, nor of
     *  its owner's party - at the hello, or asked again while staying, a kick or a lapse): said once a room, true then -
     *  the host takes the player out (the realm's door's own shape, systems/realmSaves.js realmDoorShut). WIPE-RETURN: and
     *  the door no longer offers it back - the relay's word on who comes in is the hub's party, which can be ahead of mine. */
    refused(session) {
      const room = session?.room;
      if (!session?.terminal || session.error !== INSTANCE_DOOR_WORD || !isInstanceRoom(room) || refusedRoom === room)
        return false;
      refusedRoom = room;
      if (stood === room) stood = null;
      deps.say?.(INSTANCE_TEXT.refused());
      return true;
    },
    /** A re-laid room stands none of a quest's things (systems/instancePlaces.js questMountsHere): where a quest of mine
     *  names this dungeon and an instance could be had, it says so - once a build (`dungeonLoc`, the built location). Under
     *  the standing rule the room is already an instance at the world's layout, so the line names the full dungeon. */
    questElsewhere(dungeonLoc) {
      if (!dungeonLoc || said.has(dungeonLoc)) return false;
      const site = dungeonSite(dungeonLoc);
      if (!can(site) || !questsAtSite(machine(), site).length) return false;
      said.add(dungeonLoc);
      deps.say?.(standing(site) ? INSTANCE_TEXT.questInFull() : INSTANCE_TEXT.questHere());
      return true;
    },
    myOwner,
  };
}
