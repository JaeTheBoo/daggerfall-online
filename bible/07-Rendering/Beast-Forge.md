# Beast Forge

The beast forge makes the game's own creature sprites, the enemies that are not built like a person. It is the sprite
forge's sibling (`07-Rendering/Sprite-Forge.md`): it renders a 3D creature of its own in Blender into every record
and frame of a Daggerfall creature archive, at each record's own size. The game wears the frames through the studio
only where its monster switch is on (below); live, every creature keeps Daggerfall's sprite. TEXTURE.255 (the rat), TEXTURE.258 (the giant bat), TEXTURE.259 (the grizzly
bear), TEXTURE.260 (the sabretooth tiger), TEXTURE.261 (the giant spider), TEXTURE.266 (the slaughterfish),
TEXTURE.275 (the giant scorpion), TEXTURE.289 and 295 (the dragonling), TEXTURE.256 (the imp), TEXTURE.296 (the
dreugh), TEXTURE.268 (the harpy), TEXTURE.297 (the lamia), TEXTURE.263 (the centaur), TEXTURE.277
(the gargoyle), TEXTURE.257 (the spriggan), TEXTURE.264 (the werewolf) and TEXTURE.269 (the
wereboar) are forged.

## How it works

- **The kit.** `tools/sprite-forge/beasts/beastkit.py` holds what every creature is made of. A `Skeleton` is the
  creature's own joint table, posed by forward kinematics (`Pose`), with the fighter's axes: +X its left, +Y its
  back, +Z up, facing -Y. A `tube` is a smooth body of rings along a chain of points, each row a share of the way
  along it with a half width, a height above and below, and a lift. `fuse` joins a creature's tubes and blobs into one
  closed skinned mesh by the sprite forge's own remesh, crease fill and thinning (`anatomy.py`). Each vertex keeps its
  share of each piece and takes its weights from them. `chain_weights` gives a piece's weights along its bones. A
  pose can also size a joint's part (`Pose` `scales`), so a part grows and shrinks through an animation.
- **Parts.** A limb's tube starts narrowed inside the body it joins (`beastkit.buried`), so no ledge shows where
  the fused skin meets a shoulder or a hip. `cone` makes a spike: a claw, a fang, a horn's tip, a fin's ray. `web`
  stretches a membrane between rays, its free edge bowed in between their tips: a fin, a crest's sail.
- **The surfaces.** `tools/sprite-forge/beasts/hides.py` holds the creatures' materials. A `hide` shades one colour
  softly from dark to light over a broad mottle and a fine grain, with a bump relief that breaks the light a pixel at
  a time. `two_sided` colours a membrane by which face the camera meets, with a net of veins if asked. `spotted`
  strews round spots on a hide and blends in a pale band above a height. `grooved` cuts crooked dark grooves across
  a hide, as bark. Every pattern reads the mesh's rest place, and every colour sits on a ramp a fitted tint reaches.
- **Matte.** Daggerfall's creatures are matte: their light shades them softly and never flashes off a hide. The
  forge holds every material to a dull sheen as it builds a creature (`beastforge.py` `MATTE`: little specular, a
  rough surface, hardly any metal). Only the small hard bits (`GLINT`: eyes, teeth, fangs, tusks, a jewel) keep a
  little shine.
- **Faces.** A face reads at a sprite's size by its shadows: dark eye sockets and a dark mouth under a lit brow, a
  nose and cheekbones catching the light. `tools/sprite-forge/beasts/faces.py` `face` builds a head of metaballs (a
  cranium, a jaw, a chin, a brow ridge, cheekbones and a nose) with the sockets and the mouth carved into it by
  negative balls, a dark floor to each socket and the eye set in it. A man's, a woman's and the dreugh's differ in
  the jaw, the brow, the sockets and the nose. The lamia, the harpy, the centaur and the dreugh wear it.
- **The mesh's grain.** The fit's time grows with a creature's triangles. A tube's rings are 6 mm apart unless its
  creature asks for fewer (`tube` `step`, `Wing` `step`): the slaughterfish's body, the dragonling, the imp and the
  dreugh mesh their tubes and blobs about half a pixel apart at the nearest size they are drawn. A fused skin keeps
  three tenths of its remesh's faces unless its creature asks for fewer (`fuse` `decimate`): the gargoyle, the
  spriggan and the were-creatures keep 0.08.
- **The creature.** A creature is a module beside the kit (`tools/sprite-forge/beasts/rat.py`). It names its joints,
  builds its meshes and materials, keys its animations, and lists what the fit may turn (`PARAMS`). A rigid part (an
  ear, an eye, a tooth, a claw) hangs on one joint (`beastkit.hang`); one that sits on a piece of the body names it
  (`rides`), so it moves as that piece is shaped.
- **The rat.** One fused skin covers the rat's trunk, broad head, cheeks and four legs. The tail is skinned along
  eight bones of its own. The jaw drops on its own joint, wide, with the lower incisors and a row of cheek teeth. The
  upper incisors, the palate, the round ears, the red eyes, the nose and the toes, five fanned a fore paw and four a
  hind, are rigid. The fur is a brown `hide` streaked from front to back. The eyes glow faintly, as Daggerfall's do in
  a dark dungeon.
- **The spider.** `spider.py` sets eight legs on the cephalothorax, each skinned along its own bones
  (`arthropod.py` `Leg`): a long femur rising gently to a knee a metre up and far out, a short steep tibia, and the
  foot standing under it, as Daggerfall's spider stands. The cephalothorax, the abdomen and the fangs are skinned or
  rigid on their own joints; four red eyes glow on the head. It walks the alternating tetrapod: four legs swing
  forward lifted while the other four push back.
- **The scorpion.** `scorpion.py` sets eight thin legs on the same jointed `Leg`, a long flat body a metre off the
  ground, two pincers on arms of their own and a tail of five beaded segments and a sting, skinned along its bones.
  Its shell is graded onto every reference pixel under it, deep shadow and lit orange alike.
- **The bat.** `bat.py` sets two membrane wings (`wing.py`) on a small furred body with tall ears, red eyes and fangs.
  A wing is an arm of humerus and forearm and four long fingers, its membrane skinned to the bones at its corners,
  scalloped between the fingertips and bellied between its bones. Its flap keys Daggerfall's: wings raised in a V,
  level, hanging, coming up.
- **The slaughterfish.** `fish.py` is one tube three and a half metres long, skinned along a spine of five joints
  anchored at its middle, so its head and its tail each bend from there as it swims. Its jaw drops on its own joint
  over a dark cavern ringed with teeth, and a crest of spines runs along its back. It swims gaping, as Daggerfall's
  does.
- **The dragonling.** `dragonling.py` sets three-fingered membrane wings on a small purple dragon with horns, red
  eyes, clawed legs and a long tail curled under it. It breathes fire as it strikes: a mottled ball of flame half a
  metre across grows at its jaws through the attack, a part the pose sizes (`Pose` `scales`).
- **The imp.** `imp.py` sets four-fingered bat wings on a lean green body six tenths of a metre tall, horned and
  red-eyed, its legs hanging as it flies. Its torso, arms and legs are skinned along their own joints. Its flap
  curls the hands down from the arms and sweeps the wings back (`Wing.flap`), as Daggerfall's front view shows. A
  spark of lightning grows before its chest through its attack.
- **The dreugh.** `dreugh.py` is a mottled torso and horned head over a trunk that parts into seven tentacles, each
  skinned along a chain of four joints, with arms ending in crab claws and six thin legs fanned from a hub between
  its shoulder blades. It swims with its tentacles and legs beating slowly out of step.
- **The harpy.** `harpy.py` sets feathered wings of five rays on a dark body with a woman's head, long grey-black
  hair and bird's legs ending in talons. Its wing's faces all face up at rest (`Wing` `faces_up`), so its feathers
  are dark above and pink-grey beneath by which side the camera meets. Daggerfall draws it upright from the front
  and back and level from every other side, so its keyed pitch follows the view.
- **The lamia.** `lamia.py` sets a woman's torso, arms and head with long hair and a gold band over a serpent's
  tail four metres long, skinned along a chain of eight joints. The tail is brown beneath and green along its back
  and over its last half, with a ridge of spines and a fin at its end. It swims with the tail's undulation.
- **Four legs.** `tools/sprite-forge/beasts/quadruped.py` is the body plan the sabretooth tiger (`tiger.py`) and the
  grizzly bear (`bear.py`) stand on: a spine of pelvis, spine, chest, neck and head with a jaw, four legs of three
  bones, and a tail on its own. A creature gives where its joints stand and its trunk's, head's and legs' sections; the
  plan gives its skeleton, its fused skin, its grounding, its walk and what the fit may turn.
- **The centaur.** `centaur.py` stands on the four-legged plan: a chestnut horse whose neck and head joints are a
  man's waist and chest. The torso is the plan's head piece, fused onto the withers and weighted by height; the
  arms are skinned along their own joints. It carries a spear level in its right fist as it walks, whatever the fit
  turns its arm, as Daggerfall's centaur does.
- **Two legs.** `tools/sprite-forge/beasts/biped.py` is the four-legged plan's sibling: a spine of pelvis, spine,
  chest, neck and head with a jaw, two legs and two arms of three bones, fused into one skin, grounded on each
  foot's heel and toes, with a walk that swings each arm against its leg.
- **The gargoyle.** `gargoyle.py` stands hunched on the two-legged plan, grey stone with a broad toothed muzzle,
  curled ivory horns and glowing eyes. Its red wings are sculpted half spread and keep their sweep in the world
  however it hunches (the wing kit's joints prefixed `wing_`, since its arms hold `shoulder_L` and the rest). As it
  walks it carries its flail's handle ahead with the chain and skull hung from its end.
- **The spriggan.** `spriggan.py` stands stooped on the two-legged plan, pale wood two metres high, its elbows held
  wide, with claws of twigs, a skirt of splinters, bark on its shoulders and sprigs of leaves at its crown, one
  forearm and its knees.
- **The were-creatures.** Both stand in silvercrow101's werewolf model (CC BY 4.0, `models/README.md`), skinned on the
  forge's two-legged were skeleton (`weremodel.py`). `wereprep.py` makes the asset once: the model's outer skin in its
  bind pose, the arms let down, its weights laid on the forge's joints, its tail drawn a quarter as thick. Both cut the
  model's long wolf head away for Daggerfall's (`weremodel.py` `head_cut`). `werewolf.py` builds a broad skull under a
  jutting brow, a short blunt muzzle, open jaws ringed with teeth and tall pointed ears, in dark brown. `wereboar.py`
  builds a boar's flat snout, ivory tusks and drooping ears at the werewolf's head's size, in tan. The forge adds red
  eyes and the wound's blood, and picks the claws from the skin by place.
- **Their mane.** Daggerfall's were-creatures wear a bushy crest of wavy locks from the crown down the nape, over the
  shoulders and along the back to its middle. The forge roots each lock on the skin, raises it off and lays it back
  and down, fanning out (`weremodel.py` `_mane`). The skin under the mane is drawn in the mane's colour, so the back
  shows hair between the locks, not bare hide. That bed stops short of the locks' reach (`BED_WIDE`), so the locks
  hang over its border and no clean edge shows.
- **Their moves.** The lope, the swipe and the hurt stand in for Daggerfall's own frames, so they are the shared
  body's keys (`were.py`), with the model's gentler hunch, fitted to those frames. The moves Daggerfall draws none of
  are made clips. Its breath and its war cry are imitate's werewolf (CC BY 4.0), baked by `wereclips.py`: the Idle at
  even quarters, and the roar after its Attack's first blow. Its sprint on all fours is CoinCoin's wolf (CC BY 4.0),
  baked by `weresprint.py`: the forelegs onto the arms, the hind legs onto the legs, the trunk laid level. All three go
  to `specs/were-clips.json`. The tail rides a joint of its own at its root, still in every move but the gallop, which
  lays it back along the level trunk (`weremodel.py` `TAIL_RUN`).
- **One pose, five views.** Each frame is one pose over all five views, as Daggerfall posed one model and turned it
  before the camera (`beastfit.py --joint`): each view keeps only its own turn and lift. Fitted view by view, a back
  view could bend its spine where the front's stood straight, and the creature changed pose as it turned. The lope
  holds the arms out from the body (`weremodel.py` `ARM_OUT`), as Daggerfall's hang.
- **Their own moves.** A spec's `own` records are drawn to the creature's own archive, `TEXTURE.39264` beside 264
  (`beastforge.py` `OWN_ARCHIVE`), at scale 0 as its records are: the breath (`breathe`, 20-24), the war cry (15-19)
  and the sprint (`run`, 40-44, six frames). Nothing places or fits them on Daggerfall's. In play they are the
  forge's own moves (`characters/enemy/foeOwnMoves.js`): a werewolf breathes standing, cries as it first closes and
  gallops on all fours while it pursues, round the run's own six frames.
- **The tiger.** `tiger.py` stands on the four-legged plan with its cheeks' ruffs, brow and muzzle fused into its
  head, two ivory sabers and a coat banded across with black. The face takes its own thinner bands, running across it:
  bands along the body would ring the face seen head on. Its pounce lifts it clear of the ground in the middle frames.
- **The bear.** `bear.py` stands on the four-legged plan, heavy and humped, its head carried low with a brow, a
  muzzle and round ears, and five long pale curved claws a paw. Its strike rears onto its hind legs and swings its
  forepaws, one high and one wide, then drops; its hips turn back under the reared body so its feet stay down. Its
  fur is a brown `hide`, its muscles shading it. Struck, it shows a wound at its head.
- **The poses.** `rat.py` keys a scurry (8 frames, diagonal legs together), the bite (6: crouch, rear back with the
  jaw dropping, lunge, return), hurt (1) and idle (1). The root is lowered or lifted so the lowest sole touches the
  ground (`grounded`); in the bite the hind feet bear the weight.
- **Each record's size.** Daggerfall draws a creature's records at more than one size: the rat's front and idle
  records hold about 79 pixels a metre, its other records 40. The game sizes each billboard by its record's header
  scale (`src/world/rmbFlats.js` `scaledBillboardSize`), so the forge draws each record at the pixels a metre that
  scale gives (`beastforge.py` `density`). The camera is re-aimed for each record (`aim`).
- **Facing.** View k turns the creature k eighths to the viewer's left, as the fighter's does. Where the game shows
  a record unflipped on the viewer's right, Daggerfall drew it facing right; its spec marks it `mirror`, and the forge
  turns the creature the other way. The rat's idle is so (DFU `RatIdleAnims`), and every view of the giant scorpion,
  whose flips the game turns over (`src/characters/mobile/mobileUnit.js` `MOBILE_GIANT_SCORPION`).

### The spec

- `tools/sprite-forge/beasts/specs/<archive>.json` names the beast module, the camera's elevation and the work
  frame, and gives each record its animation, view, frame count, canvas, header scale, `mirror`, and `place` (the
  canvas pixel under the creature).
- `tools/sprite-forge/beasts/seed.mjs` writes a new spec from the player's archive and the game's animation tables
  (`src/characters/mobile/mobileUnit.js` `stateAnims`): sizes, scales and facings only, never a picture.
- A spec is seeded before its creature is fitted. The creature is worn once its frames' folder stands in the studio.
- Daggerfall draws some enemies with the same pictures: the dragonling's TEXTURE.289 and TEXTURE.295 are equal pixel
  for pixel. The second's spec names only its archive, its name and the archive it is drawn `as`. The forge renders
  it from that spec's records, places and tables and names the pictures after its own archive (`beastforge.py`
  `read_spec`). The fitter and the colour fit refuse such a spec: the other is fitted.

### Fitting

- **Placing.** `beastforge.py --register` sets each record's `place` where the forge's frames overlap the classic
  outlines most, the feet on the canvas's last row (the sprite forge's `best_place`). The pose fit moves the place
  across with its first frame, then stands the record's lowest frame on the last row again (`beastfit.py`
  `settled`; `--settle` does only that). The render settles it once more: the raster marks a pixel whose centre a
  hoof's tip covers, and the render's hard alpha may drop it, so a record whose rendered frames all stop short of
  the last row is lowered by the gap (`beastforge.py` `stood_short`). A creature that flies or swims (its module's `FLIES`: the bat, the
  slaughterfish) hovers at one place while its wings or its body sweep: its place is searched and fitted across and
  up and down alike (`beastforge.py` `best_place_free`, `beastfit.py` `flies`), and never stood on the last row.
- **The poses.** `tools/sprite-forge/beasts/beastfit.py` adjusts each frame's keyed pose until the creature covers
  the record's outline and its colour classes best: for the rat, its red eyes and its white teeth
  (`rat.py` `ref_class`). It turns the joints `PARAMS` names, the body, and the root's height, searching by CMA-ES.
  It lays the creature's triangles on the work frame by the sprite forge's raster (`fit.py` `rasterize`), so its
  picture is the render's pixel for pixel. The adjustments are kept in `<archive>-fit.json`.
- **Steady poses.** Each frame's adjustment is pulled toward the frame before it (`SMOOTH`), the body's turn and
  lift ten times harder, so a walk does not jitter. A parameter named `left|right` (`beastfit.pair`) turns a joint
  and its mirrored twin as one: a pair of wings beats as one. Where Daggerfall draws a creature's front and back
  views as mirror images of themselves (the dragonling's and the harpy's flight and strike), those views
  (`SYMMETRIC`) take the animation's `MIRRORED` table, paired and with no turn. Elsewhere a pair is split
  (`beastkit.apart`), so each side fits its own way.
- **The proportions.** `beastfit.py --shape` fits each piece's girth about its own axis (`<piece>_g`), the trunk's
  girth row by row (`trunk_p`), the head's size (`head_s`, with everything riding it), the whole size on screen
  (`scale`) and how far the camera looks down (`elevation`). Each frame keeps its fitted pose, and its place may
  slide `SHAPE_SLIDE` pixels, since a size grows from the ground under the creature. A girth past `SHAPE_BOUNDS`
  (0.75 to 1.35) costs score, or a thin creature's body would swell to fill frames whose limbs its keyed poses miss.
  A girth Daggerfall's creature truly has belongs in its sculpt: a fitted girth well past 1 is worked back into the
  sculpt's rows and refitted from 1. `beastshape.py` `move` lays the
  proportions on the rendered meshes and on the fitter's points alike (`<archive>-shape.json`).
- **The colour.** `tools/sprite-forge/beasts/beastcolour.py` tints each material until its pixels' mean colour is
  the record's under them, then grades. The eyes and teeth map each channel onto their own class's pixels. A hide
  that covers the creature (`GRADE_RGB`: the rat's fur and tail, the spider's legs and body) maps each channel onto
  every reference pixel under it, lit or shadowed, so its shadows take Daggerfall's hue and depth as well as its
  brightness. It leaves out the reference pixels of another material's class, so a gum's red or a tooth's white
  beside the hide does not tint it. The rest map their brightness alone
  (`<archive>-colour.json`, `<archive>-grade.json`). The renderer applies the grade through the fitter's exact
  material map (`forge.py` `grade_frame`).
- **The ramp.** A hide its creature lists in `GRADE_RAMP` (the were-creatures' fur and mane) maps its brightness, share
  for share, onto Daggerfall's own colour at that share of its brightness (`beastcolour.py` `ramp`). Mapping each
  channel alone can turn a dark pixel a hue Daggerfall's shadow never has. `RAMP_CLASSES` names the reference classes
  a ramp reads: the mane reads Daggerfall's hair, its brown and lit tan, not the body's shadow its locks fall on.
- **A view's ramp.** Each view also takes its own ramp (`fur@v0` to `fur@v4`), so it is as light or as dark as
  Daggerfall drew it; the renderer grades a frame by its view's where there is one. `RAMP_WHOLE` names the classes a
  hide's view ramps read over the whole view: the were fur maps all of its pixels in a view onto all of Daggerfall's
  body there, lit hair and all, not only where the two outlines meet, which in a front view is mostly dark body.
- **The light.** The stage's lights stay with the camera. A creature may have its own instead
  (`<archive>-light.json`): a key, a fill and a top light fixed to the creature, turning with it, so each view takes
  the light that side of it takes (`beastforge.py` `lights_for`). `beastcolour.py --light N` fits them before the
  tints: a grid of the key's directions round and above the creature, then N tries of a (1+1) search. It matches how
  brightness falls across each frame's shape and how bright each view is against the others (`light_gap`). A
  creature whose module sets `LIGHT_MODEL = False` keeps the fitted lights with the camera instead. The
  were-creatures do: Daggerfall lit a hunched chest dark and a struck one bright, as a light from the eye's side does.
- **Wearing.** The frames go to `public/art/studio/forge/<archive>/`, named as the sprite forge names its own. The
  studio registers them over their archive and snaps each to the player's ART_PAL.COL as it decodes
  (`07-Rendering/Studio-Art.md`).
- **The monster switch.** The studio wears a forge picture of a monster only while `forgeMonstersWorn()` answers
  yes (`src/systems/studioArt/forgeMonsters.js`). A monster is a foe below the class foes' ids (MobileTypes), so
  `MONSTER_ARCHIVES` is every such foe's texture. The switch is off, so each creature keeps Daggerfall's sprite
  until a modeler's art replaces the forge's. The werewolf and the wereboar are a modeler's model
  (`MADE_MONSTER_ARCHIVES`), so theirs are worn whatever the switch says. A local build (`npm run dev`) turns it on with `?forgemonsters` in
  the address, to review the creatures in play. An artist's picture of a monster is worn either way. So are the
  class foes' looks (`07-Rendering/Sprite-Forge.md`), the people the forge's bodies are.

## Running it

Blender as a Python module, `scipy` and `cma`, as the sprite forge needs. Then:

```
ARENA2_PATH=... node tools/sprite-forge/beasts/seed.mjs 4 bear tools/sprite-forge/beasts/specs/259.json
ARENA2_PATH=... node tools/sprite-forge/reference.mjs 259 /tmp/forge-ref-259.json
B=tools/sprite-forge/beasts; S=$B/specs/259.json; R=/tmp/forge-ref-259.json
python -I $B/beastforge.py --spec $S --register $R --out /tmp/x
python -I $B/beastfit.py --spec $S --ref $R --shape --keys scale,elevation,head_s,trunk_g --iters 14
python -I $B/beastforge.py --spec $S --register $R --out /tmp/x
python -I $B/beastfit.py --spec $S --ref $R --iters 110
python -I $B/beastcolour.py --spec $S --ref $R
python -I $B/beastforge.py --spec $S --out public/art/studio/forge/259
```

A fitted light is kept only where the frames' shading follows Daggerfall's better than under the camera's lights:
over the pixels both draw, the correlation of brightness, each frame's own mean taken off. Otherwise its table is
dropped, and the colour is fitted and the frames rendered again without it.

Seed a new creature only once: the seed overwrites the places; give the spec its `elevation` and `work` frame by
hand. The size, elevation and girths are fitted on the keyed poses first, then the places, then each frame's pose.
A second pose run starts from the first's adjustments. Register and fit again after the body or a key changes.
`--records 0,5` limits a run; `--work` writes uncropped renders. The fitter runs a process a core, each with one BLAS
thread of its own.

## Rules

- The creatures are the game's own, rendered from the forge's models, never traced or repainted from a record. The
  reference outlines and colours never enter the repo; only joint angles, proportions, places and colour curves do
  (Port-Doctrine).
- They match Daggerfall's creature sprites as closely as the forge can: the same records, frames, canvases, sizes,
  facings and palette (Mac).

## Daggerfall Unity

DFU draws a monster from its `MobileEnemy` texture archive, records 0-4 moving, 5-9 attacking, 10-14 hurt and 15-19
idle, five views each, mirrored for the other three (`DaggerfallMobileUnit`). A texture pack replaces a record by its
name. The forge's frames go in by that door; the records, frame tables, sizes and flips are DFU's. With the monster
switch off, the game draws each monster as DFU does, from its archive (EnemyBasics `MaleTexture`, `FemaleTexture`).

## Code and tests

- `tools/sprite-forge/beasts/` - the kit (`beastkit.py`), the surfaces (`hides.py`), the driver (`beastforge.py`), the
  fitter (`beastfit.py`), the proportions (`beastshape.py`), the colour (`beastcolour.py`), the seed (`seed.mjs`), jointed legs
  (`arthropod.py`), the four-legged plan (`quadruped.py`), membrane wings (`wing.py`), the creatures (`rat.py`,
  `spider.py`, `scorpion.py`, `tiger.py`, `bear.py`, `bat.py`, `fish.py`, `dragonling.py`) and their specs and fitted
  tables (`specs/`)
- `public/art/studio/forge/255/`, `258/`, `259/`, `260/`, `261/`, `275/` - the rat's, the bat's, the bear's, the tiger's,
  the spider's and the scorpion's frames
- `src/systems/studioArt/forgeMonsters.js` - the monster switch; `test/systems/studioArt/forge_monsters.test.js` -
  the monsters' archives, and which pictures the studio wears with the switch off and on
- `test/systems/studioArt/forge_beasts.test.js` - each spec's table and facings, one picture a frame at its canvas,
  the fit, shape, colour and light tables, the seed, and (ARENA2) the canvases, frame counts and scales against the
  archive

## Where it stands

- The rat's 80 frames overlap Daggerfall's outlines 0.696 a frame (intersection over union). The front walk, the
  hurt and the idle are closest (0.72-0.80); the small side views of the bite are furthest (0.53-0.57), where a
  pixel is a large share of the rat. Its colour matches Daggerfall's over all its pixels: mean (52, 42, 29) against
  (51, 41, 29). Its shading correlates with Daggerfall's 0.27, under the camera's lights.
- The spider's 80 frames overlap Daggerfall's 0.642 a frame, every record between 0.58 and 0.75. Its colour
  matches over all its pixels: mean (55, 62, 50) against (57, 64, 52).
- The tiger's 60 frames overlap Daggerfall's 0.654 a frame; its records run from 0.42 (a far view a few dozen pixels
  wide) to 0.87. Its colour matches: mean (143, 110, 76) against (138, 108, 76). Its camera looks up 3 degrees.
- The bear's 50 frames overlap Daggerfall's 0.771 a frame, every record between 0.63 and 0.92. Its colour matches:
  mean (100, 61, 29) against (96, 60, 29). Its shading correlates with Daggerfall's 0.50, under its own fitted light.
- The scorpion's 50 frames overlap Daggerfall's 0.528 a frame, its records between 0.37 and 0.68: its thin legs and
  tail make every pixel of a miss count. Its colour matches: mean (74, 46, 27) against (72, 46, 26).
- The bat's 45 frames overlap Daggerfall's 0.694 a frame, every record between 0.65 and 0.73, across the five sizes
  it is drawn at (24 to 80 pixels a metre). Its colour runs a little dark: mean (87, 62, 44) against (97, 70, 48).
- The slaughterfish's 85 frames overlap Daggerfall's 0.795 a frame, every record between 0.72 and 0.83. Its colour
  matches: mean (60, 84, 82) against (64, 85, 81).
- The dragonling's 45 frames overlap Daggerfall's 0.687 a frame, every record between 0.64 and 0.75. Its colour
  matches: mean (130, 82, 97) against (126, 81, 100). TEXTURE.295's frames are TEXTURE.289's, byte for byte.
- The imp's 45 frames overlap Daggerfall's 0.701 a frame, every record between 0.65 and 0.81, across five sizes (31
  to 79 pixels a metre). Its colour runs a little dark: mean (90, 77, 44) against (95, 85, 53).
- The dreugh's 85 frames overlap Daggerfall's 0.577 a frame, its records between 0.51 and 0.65: like the
  scorpion's, its thin legs and tentacles make every pixel of a miss count. Its colour matches: mean (70, 69, 52)
  against (71, 71, 53).
- The harpy's 45 frames overlap Daggerfall's 0.708 a frame, every record between 0.62 and 0.79. Its colour matches:
  mean (89, 78, 67) against (85, 75, 69).
- The lamia's 85 frames overlap Daggerfall's 0.737 a frame, every record between 0.61 and 0.81. Its colour runs a
  little dark: mean (83, 70, 40) against (89, 76, 45).
- The centaur's 55 frames overlap Daggerfall's 0.713 a frame, every record between 0.62 and 0.80. Its colour
  matches: mean (80, 59, 40) against (78, 59, 43).
- The gargoyle's 60 frames overlap Daggerfall's 0.664 a frame, its records between 0.54 and 0.78. Its colour
  matches: mean (92, 69, 60) against (90, 70, 61).
- The spriggan's 55 frames overlap Daggerfall's 0.641 a frame, its records between 0.53 and 0.70. Its colour
  matches: mean (95, 78, 48) against (99, 81, 53).
- The werewolf's 40 frames overlap Daggerfall's 0.618 a frame, its records between 0.55 and 0.71. Its colour runs a
  little bright: mean (67, 49, 35) against (61, 46, 33). One pose a frame over all five views overlaps less than a
  pose fitted to each view (0.667), and is what Daggerfall drew.
- The wereboar's 40 frames overlap Daggerfall's 0.639 a frame, its records between 0.54 and 0.73. Its colour runs a
  little bright: mean (64, 52, 37) against (58, 48, 35).
- The fitter's raster and Cycles' render agree pixel for pixel at both of the rat's sizes.
- A fit of the rat's whole size and camera elevation after its poses moved them less than one percent: its sculpt's
  measured proportions hold.

## Open

- Seen from the front, the forge's were-creatures' faces are darker than Daggerfall's, whose face, chest and arm tops
  catch the light.
- Daggerfall's spriggan has a narrow face under a crown of points and larger leaves; the forge's head is a plain
  round.
- Daggerfall's gargoyle swings a thick flail with a large skull; the forge's handle and chain are thin.
- Daggerfall's centaur carries its spear at its waist; the forge's rides at its fist, higher.
- Daggerfall's dreugh has a muscled torso lit in pink and gold; the forge's is a plain mottled tube.
- Daggerfall's lamia raises its arms high over its head to strike; the forge's raises them to its shoulders.
- Daggerfall's harpy seen from the front shows the dark upper side of its raised wings, its head low between
  them; the forge's shows the pale under side, its head a little higher.
- Daggerfall's slaughterfish has a broad, flat head with long teeth; the forge's head is rounder, its teeth shorter.
- Daggerfall's dragonling breathes a ball of fire with a bright core and smoky edges; the forge's is one mottled
  orange. The imp's spark bursts smaller than Daggerfall's at its strike's height.
- Daggerfall's tiger seen head on shows its face in detail over its chest; the forge's face is simpler.
- Daggerfall's scorpion curls its tail up over its back to strike; the forge's raises it behind, so its bite is its
  weakest record.
- Daggerfall's bear swings its forepaws out wider as it rears; the forge's stay nearer its body, so the side view of
  its strike is its weakest record (0.63).
- Daggerfall's hurt frames carry a spray of blood. The newer creatures show a wound in theirs; the rat, the spider,
  the scorpion, the tiger, the bat and the slaughterfish show none. The game draws its own splash on a hit.
- Daggerfall's monsters built like a person - the orcs, the undead, the daedra, the atronachs, the giant and the
  daedroth - are not forged yet. The two-legged plan is where they would start.
