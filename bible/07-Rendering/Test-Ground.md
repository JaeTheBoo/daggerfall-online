# Test Ground

The test ground is where the sprites are tried in the real game. `play/?testground` boots a small place's open ground
in the location host (`src/scenes/exterior.js`), with a course of blocks laid on it. You play it with the game's own
controls and code. A panel dresses you and stands figures round you, each looping one move. Its front page is
`testground.html`, built and shipped with the site as `forge-viewer.html` is.

## How it works

**The place.** `main.js` hands a `?testground` link to the location host, its place filled in by
`src/scenes/testGround/testGroundCourse.js` `testGroundPlace`: the link's `region` and `loc`, else the Jhim Sei
Shrine's one block in the Daggerfall region. `view=third` opens it in third person. `art=on` or `art=off` sets the
Daggerfall Online art switch, the player's own pref, and leaves it so. The ground, the sky, the light and the season are the
place's own.

**A quiet screen.** While the test ground stands, it turns three of the game's own switches off: survival (its cold,
hunger and thirst, and their messages), the quest herald's cards and the tutorial's pages (`testGroundQuiet.js`
`QUIET_PREFS`). They are held for the page alone (`uiPrefs.js` `setSessionPref`): read before the stored prefs and
never written to them, so a crash or a killed tab leaves the next session the player's prefs. When the page goes, they
are let go. The location host starts no story on a test ground, so no commission is handed over.

**The course.** `courseModel` builds the blocks as one model: steps of 0.3, 0.6 and 0.9 m, a 1 m wall to vault, a
1.4 m crate to mantle, a 2.3 m ledge, a 4 m wall to climb, and eight stairs up to a 2 m platform. Each face is laid
both ways, so it shows whatever the pass culls. They wear TEXTURE.067's wood (record 1), stand in the collider's
`testground` bucket, and draw among the location's meshes. `clearStand` picks the stand: the open spot nearest the
place's middle whose whole footprint no model stands on, each metre of it cast down at. The player is stood there
facing the course.

**The module the host wires.** The location host wires the test ground in three lines. `testGroundWire.js`
`wireTestGround` takes the host's own handles and makes `testGroundHost.js` `mountTestGround` of them, once. Its
`draw` runs with the camps' meshes, and its `batches` join the person pass. A link that is not a test ground, or an
online page, gets a ground that does nothing. The panel drives its api. Behind the shot gate (`&shot`, as every host's
probe surface is) it is also `globalThis.__testGround`, which the probe drives.

**Dressing.** Every choice is minted by the game's own constructors (`testGroundItems.js`): `createWeapon`, the
crossbow's, the Thunderlock's and the Pistolet's own, an armour piece as a corpse's is, a garment in its cut and dye.
It is worn through `equipItem`, so the first-person rig, the third-person dress and the doll all read it as a found
piece. A bow, a crossbow or a gun gets its ammunition. The left hand holds a shield in any set, a lit torch (the light
in hand's one door, `setLightSource`), or a one-handed weapon for a pair or a brace. Sex, race and face are the
entity's own fields, which the dress reads every frame.

**What the panel gives it takes back** (`createGifts`). A new weapon, left hand, armour set or garment takes the last
of its kind out of the pack and off the body first, and the page going takes every one back, the horse with them.
Arrows merged into the pack's own stack give back their count. The pack and its weight stay the player's own.

**Ready.** A look is composed whole before the sprite shows it; until then the body keeps the last look. `ready`
waits until the sprite puts up a picture of the new look under its own key, and the panel says when it is drawn or
why it is not.

**The switches.** A horse goes in the pack as the Test Room's does, and the mount's one door (`mountRig.setMode`) puts
you on it. The view's toggle, the rig's sheathe and the art switch are the game's.

**Figures** (`testGroundFigures.js`). A figure is a forged class foe, or a person dressed as you are now. It is drawn
from the archives a foe or a player is drawn from: its class records, and the forge's own moves beside them
(`FORGE_MOVES_ARCHIVE` plus the class archive for a foe, the dressed archive plus one for a person). It is a billboard
of the person pass, posed by `figureFrame` with no mind and no blows. Its facing and its turn, in degrees, set the view
through MobileUnit's own orientation law (`mobileOrientation`, `forgeView`). Fight me stands a real foe of the
location host, which fights as any foe does.

**Moves.** The class records' moves are walk, the class attack, hurt, idle and the spell or bow group. The own moves
are every one the source's records list. A move such as an attack, a death or a parry plays once, rests on its last
frame 0.8 s, and begins again; any other loops.

**Tests.** `test/scenes/testground.test.js` holds the wardrobe to the game's tables: every weapon template in every
metal it is made in, every garment in its cuts. It holds the move list to every move the forge draws, and checks the
link, the course, the stand and the figures' frame law. It checks that the stored prefs keep the player's values
through a write and a crash, and that the panel's gifts leave the pack as it was. `tools/testGroundProbe.mjs` boots
the ground on the freeware's data and pictures a Thunderlock's and a crossbow's sprint in third person, the one-handed
slash, a forged foe's thrust and the crossbow's first-person sprint. Where it means the crossbow's own sprint it reads
`CROSSBOW_RUN`.

## Departures

Daggerfall Unity has no test ground and draws no player in the world; this is Daggerfall Online's own. The course is the
port's own geometry in Daggerfall's texture.
