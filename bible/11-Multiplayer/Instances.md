# Instances

A place of your own, for you and your party. Online, every dungeon is an instance: you alone stand in your own room,
and a party stands in its leader's. The crown castles and the Arena's undercroft stay one room for everyone. An
instance is its place's world room with an owner and an epoch after it, so it keeps its own foes, loot, doors and
memory, and only its owner's party may enter. A building one of your quests names, and a guild's castle, still ask at
the door.

## How it works

**The room** (`src/net/instanceRoom.js`). An instance key is `<public room>.i<owner>.<epoch>`. The public room is a
dungeon at a layout or a building (`interior:m<id>.<key>`); `instanceRoomOf` refuses anything else. A dungeon's room
carries its layout's tags, as its public room does: `dungeon:m<id>` whole, `.m` or `.s` for a smaller size, `.c<n>` for
a curated block, then `.d<day>` for a rerolled dungeon's day (`03-World/Dungeon-Day-Rolls.md`). So two layouts of one
place are never one room. `instancePlaceOf` strips the tags back to the place, and `dungeonBaseWhole` says whether a
key is the dungeon whole: a day is no layout tag. The owner is 16 hex of SHA-256 over the account
(`instanceOwnerOf`) or a guild (`instanceGuildOwnerOf`). The epoch is 8 hex:

- the standing epoch, a digest of the owner (`standingEpochOf`): one room an owner, a place and a layout. A party
  member can key the leader's room from the leader's account alone.
- the Hold's, a digest of the character (`holdEpochOf`): a character's own start.
- a quest's own, minted at random the first time its instance opens and kept in its save
  (`src/systems/instancePlaces.js` `questInstanceEpoch`), where the old rule stands.
- the remains', a digest of the line and its row (`remainsInstanceEpoch`), where the old rule stands.

An instance is a world room (`isWorldRoom`) like its public twin: the host's simulation, acts, loot and memory. Its
memory is forgotten `INSTANCE_TTL_MS` after it drains (`worldTtlMsFor`), where a public room keeps `WORLD_TTL_MS`. A sea
vault keeps no instance. `roomKeyFor` (`src/net/online.js`) keys an identity's instance in place of its public room, at
the layout built; one that cannot be keyed is no room, never the public one.

**The standing rule** (`src/scenes/instanceDoor.js` `standingEntry`). It holds online, at a relay of
`LAYOUT_INSTANCE_RELAY_MIN` or later, at a dungeon that keeps an instance and is not shared (`isSharedDungeon`). The
layout is the one recorded, so a saved position stands in its own blocks. With nothing recorded, the dungeon is whole
where a quest of mine or the line's remains need it, else the world's layout. The room is the first of:

1. a staff landing's recorded room;
2. the room my party stands in here at that layout (`partyRoomAt`): the leader's, then each member's, then the room I
   last stood in, each only while its owner is me or a member;
3. a recorded room I may still stand in (`stillHeld`);
4. the standing room: the party leader's while I share a party (`standingOwnerAccount`), else mine.

Alone at Privateer's Hold the standing room is my character's own Hold room, so a new character starts fresh. In a
party it is the leader's. A dungeon the world never re-lays has one layout, so any room of the party's will do there.

**Cyrodiil's halls** (`keepsNone`, `hallOk`). An elite hall takes the standing rule at a relay of
`HALL_INSTANCE_RELAY_MIN` or later. An older relay refuses a hall's instance, so there the hall stays one shared room.
The hub keeps a hall's hour lock by hall and account, whatever room the player stood in. A hall's foes and the loot
its room keeps come back within that hour (`dungeonRespawnMs`), so its room needs no reset of its own. The hub's reset
still moves the hall's epoch, which keys its chests and other searches for each player.

**Its enemies** (`11-Multiplayer/Server-Combat.md`, The day's foes and A group's dungeon). The layout is the same for
everyone. The enemies are rolled for the owner and the UTC day, so your copy holds the same enemies all day, and
another player's holds others. A party meets the leader's. They are as strong as the largest group of one party that
has stood in the copy that day. That size is kept for each of its members, by dungeon and day. The game tells a player
so on the way in, and each time the size grows (`src/scenes/gsRoomStand.js`).

**The one popup** (`standingDoor`). Where my quest needs the dungeon whole and my party stands only in its smaller
layout, the door asks: Join your party, Your quest's full dungeon, or Leave. The full dungeon is the leader's room, so
the party can follow. Every other dungeon door, and every other way in, never asks. The new game's start asks
`startEntry`, which takes the same rule.

**The relay's door** (`server/src/index.js` `Room`). The hello of an instance room spends its gate after the token, by
account. `instanceAdmission` lets in the owner, staff, a castle's guild by its verified token, and anyone the hub says
is in the owner's party (`INSTANCE_INTERNAL_KIN`, `partyHoldsOwner` over the party as it stands). A yes is kept
`INSTANCE_KIN_KEEP_MS`; a no is never kept. A stranger is refused `INSTANCE_DOOR_WORD`; a silent hub is `busy`, never a
way in. A member let in as the party is asked again off its pose at most every `INSTANCE_KIN_KEEP_MS` and refused out
when no longer in the owner's party. A castle guest who changes guild is refused out. A sea vault keyed at any layout
is refused by its place. The party pose carries `ins`, the instance room a member stands in.

**The old rule** (`instanceOffer`, `entryFor`). It holds at buildings, at the shared castles and the undercroft, and at
a relay older than `LAYOUT_INSTANCE_RELAY_MIN`. Offline, or at a relay older than `INSTANCE_RELAY_MIN`, there is nothing
to choose. Otherwise the rows are, in order: Public (never at the Hold), my guild's
castle, each partner's instance at this place whose owner is in my party (`partnerInstances`), then the room I last
stood in here, then Your instance. Where a quest of mine names the place and the world builds its public room smaller
(`dungeonSite` `relaid`), Public moves to the last row. A place with nothing but its public room has no popup.

**The door** (`createInstanceDoor`, built in `world.js`, asked by `worldModes.js`). The popup is a player's door's
alone: `atDoor` shows a numbered `ChoiceWindow` (`src/ui/talkWindow.js`) with Escape as Leave, awaits the answer and
hands the entry `{ instance, whole }`. A closed window answers Leave. Every other way in - a quest's `teleport pc` or
`transfer pc`, a Recall, a load, a staff landing, the cemetery, the Abyss, the arena - asks `entryFor`, which shows
nothing. A home is never an instance, and the open sea offers none.

**Sizes.** Online, a quest's things stand only in a dungeon whole (`questMountsHere`): a whole instance, a main-story
keep, or a dungeon the world gives its whole size. A whole instance's build asks `dungeonSizeFor` for the whole layout
(`src/world/smallerDungeons.js`), and so do the quest's markers. In a room built smaller, the game says once: "Your
quest's business here is only in the full dungeon. Leave and enter again to go there."

**The game server** (`game-server/src/levels.js` `dungeonLevel`, `server/src/gsDungeons.js`). An instance at the
world's layout is built as its public room is, under its own key, and its layout foes are the server's at the reach its
public room has (`gsDrawnInstanceRoom`). A whole instance is the server's only where `GS_REACH` holds `dungeons`.

**Refusal and wipes.** A relay refusal says "That instance is closed to you. Only its owner and their party can enter."
and takes the player out. The door keeps the instance room the relay last joined the page to (`poseWord`) and offers
it after a death, so a party that falls together finds the same room. A refused room or a public room is never kept.

## Rules

- Who may enter: you and your party (Mac). Where: every dungeon but the shared places (the owner); buildings a quest
  names and building interiors (Mac); a guild's castle (the owner, `bible/11-Multiplayer/Domains.md`).
- STANDING: a party's dungeon is its leader's room, and a member joins the room the party already stands in (the
  owner).
- SHARED: the crown castles (the Bay's three and every province capital's, the Imperial City's among them) and the
  Arena's undercroft are one room for everyone (the owner).
- HALLS: Cyrodiil's elite halls are instances like every other dungeon; the open sea's vaults stay shared (the
  owner).
- Layout: an instance is built at the world's layout, whole only where a quest or the line's remains need it (the
  owner).
- What it remembers: kept per owner under the half-hour respawn.
- Enemies: rolled for each owner and day, over a layout everyone shares for the day (the owner).
- Group: the enemies are set for the players in the group. The size is saved for each of them for the day, so the
  dungeon is as hard when the group breaks up and one comes back (the owner).
- Privateer's Hold: online a character's start is an instance where every dungeon is one. At an older relay the start
  is the Hold's public room, left for good once (HOLD-ONCE).
- The page offers only what the relay admits: a partner's room only while its owner is in my party.
- The popups are the redesigned `ChoiceWindow`, not a DFU window (Port-Doctrine, Scope); their words live in
  `INSTANCE_TEXT`.

## Daggerfall Unity

DFU has one player and no rooms, so it has no instances. Offline the game builds dungeons at DFU's frozen size.

## Code and tests

- `src/net/instanceRoom.js` - keys, layouts, digests, admission, relay minimums
- `src/systems/instancePlaces.js` - shared places, the standing owner, the party's room, quests at a site, the offer
- `src/scenes/instanceDoor.js` - the standing rule, the popups, `entryFor`, `startEntry`, `poseWord`, refusals
- `server/src/index.js` `Room` - the hello, the hub's kin ask, re-asks, guild and place refusals
- `game-server/src/levels.js`, `server/src/gsDungeons.js` - a drawn instance's build and its foes
- `src/world/smallerDungeons.js` - built sizes; `src/systems/quest/questRepair.js` - the quest re-lay
- `test/net/instances1.test.js` - keys, layouts, digests, room clocks, `roomKeyFor`
- `test/net/instances2_relay.test.js` - the real Room's door with signed tokens
- `test/systems/quest/instances3_door.test.js` - the old rule over the real quest machine, including wipes
- `test/systems/quest/instances4_standing.test.js` - the standing rule, the shared places, Cyrodiil's halls, the
  server's reach
- `test/systems/legacy/fb1019f_heirwhole.test.js` - a death in another's instance and the heir's door
- `tools/mutants/instances.json`, `tools/mutants/wipereturn.json`, `tools/mutants/standing.json` - mutant lists

## Open

- Two members entering in the same second, one by a save in their own room, can stand in two rooms; the door reads
  the party's poses once.
- One account's characters share a standing room at each dungeon; only the Hold is a character's own.
- Public re-laid dungeons can still seal an area from their entrance; no reachability pass covers them.
- A dungeon death still wakes outside the door; waking inside the instance is the owner's call.
