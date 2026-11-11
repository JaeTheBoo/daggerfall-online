# Emotes

Gestures the third-person Morrowind body plays: greetings, taunts, social gestures, and the work of the town's people.
Players make them with a chat command (`/wave`, `/taunt`, `/kneel`; `/emotes` lists them), and everyone near sees the
body play it. Standing people make them by themselves, each by who they are: a shopkeeper shows their wares, an
innkeeper wipes the counter, a guard salutes, a priest blesses, a quest giver beckons.

## How it works

- **The table** (`EMOTES`, `src/characters/bodyMotion/emotes.js`). Each gesture is a few keyed poses of the hands,
  the trunk, the head and the hips (and, for a kneel or a sit, the feet), eased between on the minimum-jerk path. A
  hand key is where the wrist goes off its own shoulder, in arm lengths, in the chest's frame, with the elbow's, the
  fingers' and the palm's ways. So every race and both sexes make the same gesture. A loop repeats a span (a wave's
  swing); a hold keeps the last pose (a kneel, a sit).
- **The kinds.** Greetings: wave, bow, nod, salute, greet, beckon. Taunts: taunt, challenge, scoff, flex, shakefist.
  Social: laugh, shrug, clap, cheer, facepalm, point, thank, cry, sigh, smile, dance, kneel, sit, pray. Idle and work:
  stretch, think, crossarms, akimbo, lookaround, scratch, rubhands, present, wipe, toast, bless, attention, inspect,
  write.
- **The layer** (`createBodyMotion`'s `emote`, `src/characters/bodyMotion/bodyMotion.js`). One gesture at a time a
  body, laid over the gait and the carry by its own weight, solved by the same solve as a stride or a blow
  (`solveBody`). A hand the gesture does not use keeps its carry. A whole-body gesture's feet are its own; a foot may
  name its knee's way.
- **The player** (`createEmotePlayer`). A gesture plays its length and lets go. A death, a recoil, a climb, a seat, a
  blow, a draw, the water and the air stop it, by its ease. Moving stops a whole-body gesture (bow, dance, kneel, sit);
  a hand's gesture goes on through a walk. A one-handed gesture takes the free left hand while the right holds a weapon.

## On the wire

The pose carries `ec`, a count of the gestures begun, and `em`, the one playing (`EMOTE_WIRE`'s index plus one;
`emoteOf`, `src/net/wire.js`). Both are left out at none, and a change goes out at once. The player's host
(`playerEmotes`, `src/scenes/emoteHost.js`) counts a chat gesture, plays it on the player's body and names it while
the body plays it. A body that is not drawn still names it for the gesture's own length. A peer's body plays a new
count (`peerEmote`, `src/net/peer/peerEmote.js`). A body that first meets someone kneeling or sitting takes the hold in
place, and a count met out of sight is never replayed.

## The town's people

`stepNpcEmotes` (`src/characters/npcEmotes.js`) runs in each standing person's actor (`personActor`) and writes the
same two fields onto their pose (`npcShown`). A person greets the player once as they come within 4 metres, after any
gesture already under way. They greet again only once the player has gone and 90 seconds have passed. While the
player is within the bodies' range, they make one of their work's gestures every 14 to 32 seconds. Each person's
timing is their own, seeded once. A frozen street (a talk window open) begins nothing.

Who a person is (`emoteRoleOf`): the quest's, if a live quest holds them; else their room's, read by the marks
(`markKindOf` keeps it on them, drawn or not): a tavern's keeper, a bank's, a smithy's, a shop's. Else the role their
clothes were chosen by (`personLook`). `ROLE_EMOTES` holds each role's greetings and work.

## Rules

- The gestures are our own: Morrowind's clips hold none, and no outside animation ships (OWN-WORK).
- A gesture plays only where the body-motion layer does: third person, a biped, and the Morrowind Body Motion
  setting on. Without them the chat line still says it. A body's fingers keep the clip's own shape.
- `EMOTE_WIRE` only grows at its end; the pose names at most `POSE_EMOTES` gestures.
- Every chat gesture (`EMOTES` in `src/net/chatCommands.js`) has a body gesture of the same name. A newer gesture's
  line is read through the text core (`net.emote.*`), so it is said in the player's own language.
- A person never holds a gesture for good: no role uses a hold.

## Daggerfall Unity

DFU has no emotes: its people are billboards and its players have no third-person body. The gestures are a
departure, made possible by the Morrowind bodies (`Morrowind-NPCs.md`, `Body-Motion.md`). A billboard plays none.

## Code and tests

- `src/characters/bodyMotion/emotes.js` - the table, the clock, the player, the hands and the feet
- `src/characters/npcEmotes.js` - roles and the town's people's timing
- `src/net/peer/peerEmote.js`, `src/scenes/emoteHost.js` - a peer's body, the player's own
- `test/characters/bodyMotion/emotes.test.js` - the table, the clock, each kind on our own biped
- `test/net/peeremote.test.js`, `test/characters/npcemotes.test.js` - the wire, peers, the player, the people
- `tools/bodyMotionSheet.mjs` - contact sheets of the skeleton; a gesture is watched the way a blow is

## Open

- Tuned on our own biped through contact sheets only, never on a skinned body or the retail rest poses.
- Walkers, the watch and foes make none yet; only standing people do.
- No emote menu: a gesture is a chat command.
