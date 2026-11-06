# First-Person Forge

The first-person forge makes the game's own first-person weapon frames. It renders a weapon of its own in Blender, seen
by the player's eye, into every record and frame of a Daggerfall first-person archive (`WEAPON*.CIF`), at each
record's own size. The game wears those frames in place of Daggerfall's, dyed by metal as the classic frames are.
WEAPON04.CIF, WEAPON06.CIF, WEAPON08.CIF and WEAPON10.CIF are forged: the long blade every sword swings, from the
tanto to the dai-katana, the flail, the battleaxe, and the bare-handed fighter's punches and kicks. So are the climbing arms, the hands the
enhanced climb draws on the wall, opening and closing. It is the sprite forge's workflow
(`07-Rendering/Sprite-Forge.md`) turned on the first-person view.

## How it works

- **The eye.** `tools/sprite-forge/fpstage.py` sets a perspective camera over Daggerfall's 320 x 200 screen. The game
  draws each record at its own place on that screen (`src/combat/fpsWeapon.js` `fpsWeaponQuad`), and the spec keeps
  that place as the record's `screen`. So every frame is rendered over the whole screen and cut to its record's canvas
  there: a swing is one weapon moving before one eye. The camera's focal length (`focal`) is fitted.
- **The light.** Daggerfall lit its first-person weapons from the eye: a blade's near end is almost white, its point
  falls dark, and one bevel is brighter than the other. Its gloves and boots are lit from above as well. So the light is
  a lamp by the eye, a sun and a faint ambient (`fpstage.py` `LIGHT`, `<spec>-light.json`).
- **Fitting the light.** `fpfit.py --light` places the lamp and the sun so that the weapon's light ranks as Daggerfall's
  brightness does over every frame at once, each material apart. It keeps a map from that light onto Daggerfall's
  brightness (`map`), and the render's exposure. The fitter's light is darkened by each face's occlusion
  (`fpstage.py` `occlusion`), as Cycles darkens a hollow. The scene's lights are set in the fitter's ratios
  (`set_lights`).
- **A record drawn apart.** Daggerfall drew each record by hand, and the fists' idle far from the punches: its light,
  and a long gauntlet where the strikes have a short glove. So a record may have its own light (`<spec>-light.json`
  `records`, `fpfit.py --light --records 0`), its own grade (`fpcolour.py --records 0`) and its own shape values
  (`<spec>-shape.json` `records`, `fpfit.py --shape --records 0 --keys cuff`). The fitter scores its frames in them, the
  renderer draws them so, and the archive's fits leave the record out.
- **Refined by its renders.** The fitter's raster cannot see shadow, so a hollow going dark is lost to it. A record of
  one frame drawn apart is refined last by real renders (`tools/sprite-forge/fprefine.py`): its pose, its joints, its
  own light and shape, each try rendered quickly and scored on its outline and its brightness mapped onto Daggerfall's.
  Boxes the spec marks (`weigh`) are what the eye reads first, so their brightness counts more: the idle's ring and
  hollow. The result is written as the record's key, its joints held, so the archive's fits keep it. A frame of a
  record of several (`--frame`) has its pose alone refined so: its light and shape are its record's, shared by its
  frames.
- **The archive's light by its renders.** The fitter's light has no sheen and no texture, so the archive's light may
  be refined by renders too (`fprefine.py --archive 1:1,2:3,...`): the lamp, the sun, the ambient and the exposure,
  over a spread of frames, each scored on where its light and dark fall against Daggerfall's frame. The battleaxe's
  is so: its lamp before the eye, near the axe.
- **The weapon.** `tools/sprite-forge/fpmodel.py` makes each weapon from numbers in its own space: its root at the
  origin, its axis up. Tubes are lofts of rings; a hand and a foot are blended blobs, made once in Blender. The same
  mesh goes to the renderer (`build`) and to the fitter (`triangles`), so what is fitted is what is drawn. Its sizes are
  `<spec>-shape.json`.
- **Parts.** A weapon may have parts: a spec record names the `part` it shows, and each part has its own root, length
  and proportions.
- **The long blade.** It is flat and double-edged, its edges bevelled, a fuller down its middle from the guard, its root
  closed. Each face is its own strip, flat across and smooth along, so each takes the lamp's light as Daggerfall's
  faces do. It narrows toward a long point and may sweep toward one edge. Only the blade shows: the classic frames cut
  it off at the screen's foot, below the guard.
- **Each metal's blade.** The long blade has a shape a metal (`tools/sprite-forge/blades.py` `LOOK`). Iron is broad
  with a short fuller; silver slim, its deep fuller lined either side; elven a fluted, curved leaf; dwarven broad, its
  rib raised and its edge notched square; mithril a needle with twin fullers; adamantium a ribbed wedge. Ebony curves,
  its back notched; orcish flares, its back hooked; daedric's front edge waves, its back is barbed and veins glow
  inside its bevels. Steel's is the fitted blade.
- **The battleaxe.** `tools/sprite-forge/axes.py` makes it: a wooden haft from the hand and a bulbous iron socket, a
  lip where the haft enters it. Over the socket a band of the haft's wood shows under a collar, and a tall spike
  rises from that. A prong stands from the socket's side under the back bit, at its own height and turn.
- **The battleaxe's bits.** Each bit is a flat plate cut to a polygon, as Daggerfall's model was. Its corners stand at
  set angles about its centre by the socket (`ANGLES`), each one's distance fitted (`b_r0`, `k_r0`...). The plate is
  joined to the socket over a height of its own (`b_att`, `k_att`) and fans from there out to its corners. So a corner
  by the socket above a horn far out leaves a notch: the broad bit is a crescent, its top climbing to a horn, its edge
  sweeping to a beard, and the back bit is a beak.
- **The battleaxe's facets.** Daggerfall's axe was a low model, shaded flat: each bit is a few flat faces, each its own
  tone with a hard step to the next. So is the forge's. A bit's face falls from a ridge to its top and foot, from a
  thick cheek by the socket to its flat, and to its edge's bevel. Each band is cut in one flat facet a polygon edge
  (`facets`), their corners straying a little in thickness (`facet_jitter`), so neighbours tilt apart and catch the
  lamp differently. The fitter shades each facet by its own face, so their tilt is fitted.
- **The battleaxe's iron.** Worked iron (`axes.py` `iron`): a grain of light and dark a few pixels across, hammer
  dents in its bump, and a sheen, so a facet turned to the lamp flares white and one turned away falls dark. A grain
  finer than a pixel would sparkle, since the render samples one point a pixel.
- **The battleaxe's records.** The root is the hand, the far end the spike's point. The head is hammered metal and the
  haft wood, which is graded as any other material is. Daggerfall drew the strike up from below with the haft running
  at the eye, so that record has a shorter haft of its own (`WEAPON08-shape.json` `records`). A record's bits may be
  scaled apart (`b_scale`, `b_tall`, `k_scale`, `k_tall`), the idle's and the strike up's so. The idle and the
  weakest frames of the diagonal strikes and the strike up are refined last by their renders (`fprefine.py`).
- **The flail.** `tools/sprite-forge/flails.py` makes it: a wooden handle from the hand, an iron ferrule capping it (a
  rolled lip on the wood, a rounded shoulder, an eye on its top), a chain of thick links hung from the eye, and a ball
  at the chain's end. The ball is studded with conical spikes and pocked with deep oval sockets, the spikes clear of
  the sockets and of where the chain hangs. The handle is wood; the rest is the metal the dye recolours.
- **The flail's chain.** A pose places the handle: the root is the hand and the far end the ferrule's top. The chain is
  not rigid, so the pose's joints hang it: it runs `swing` degrees off the handle's line (the roll turns its plane about
  the handle), bends `curl` degrees more along its length, and `sway` out of that plane. Its first link stands on the
  ferrule, turned no further than the rim lets it (`EYE_TURN`), and the chain turns over the rim past it. Each link is
  rigid and hooked through the last, alternately face-on and edge-on. A link is an open oblong, as Daggerfall's are:
  its round bar a quarter of its width (`link_bar`), its hole half. Its middle stands a share of its length from the
  next's (`link_pitch`). The ball hangs from the last link. The fitter and the renderer move the same vertices
  (`flails.posed`).
- **The flail's fit.** The wood weighs as much as the metal in its score (`fpmodel.py` `weights`): the chain is thin,
  and a handle laid where Daggerfall drew the chain fills the chain's outline. A frame with no pose is seeded by the
  flail's own read (`flails.seeds`). Where the wood shows, the ferrule stands past the wood's end nearer the metal,
  its depth from the wood's width. Where it does not, the ferrule stands just past the canvas edge the chain runs into.
  The handle runs back from there to the hand, leaning toward the eye a little. Each seed is tried at every roll, swing
  and curl of a grid (`fpfit.py` `grid_seeds`), and the best few are fitted.
- **The flail's measures.** A link's bar, a spike's length and a socket's depth are measured off Daggerfall's frames,
  not fitted: the forge's links and spikes never stand exactly where Daggerfall's do, so the outline alone would close
  the links and shorten the spikes.
- **The flail's look.** Its iron is cast (`flails.iron`): a granular grain a pixel or two across, raised in its bump, and
  a sheen; the ferrule is wound in fine bands, and the chain's drawn links are smooth. A spike casts no shadow on the
  ball, as none does in Daggerfall's frames. The handle's wood is flat-sawn (`flails.wood`): growth rings leaning off
  the handle, cut by its round in long streaks that close in arches. It is graded as the gauntlet is, by brightness
  onto Daggerfall's own ramp of colours.
- **The flail's records.** Daggerfall's strike right and strike down right are its strike left and strike down left
  flipped, on canvases of the same sizes: WEAPON06's records 4 and 5 mirror 3 and 2.
- **The flail's swing.** The idle is rendered again, its ball swung through an arc about the ferrule's eye, a frame a
  step (the spec's `sway`: its frames, its arc either way, its canvas). Each frame's joints put the ball's centre on
  the idle's own turned about the eye's line of sight, held near the idle's hang (`flails.sway_joints`). So the ball
  keeps its depth and its size, and passes behind the handle as it swings toward it. The canvas holds the whole arc and
  shares the idle's bottom-right corner. Its frames stand as a record past the file's own (`WEAPON06.CIF_7-<k>.png`).
- **The metals' frames.** `tools/sprite-forge/fpmetals.py` renders WEAPON04's frames once for each other metal, at the
  same poses, lights and grade, with that metal's blade in hand, WEAPON08's with that metal's axe
  (`--weapon battleaxe`) and WEAPON06's with that metal's flail (`--weapon flail`). A daedric vein's glow is a material of its own, never grey, so it keeps its colour. Its
  strength is set against the archive's exposure, so it is one colour in every archive.
- **Each metal's axe.** `axes.py` `LOOK` gives each metal an axe of its own: it multiplies the fitted axe's sizes and
  sets its own features, so a record drawn in a shape of its own keeps its proportions. Iron is heavy and plain, its
  poll squared. Silver is slim, spurred and beaded. Elven sweeps up, its back a curling fluke. Dwarven is squared, its
  edge straight. Mithril is light, its back a needle. Adamantium is a thick wedge. Ebony is jagged black glass.
  Orcish is a horned crescent, notched, its back hooked down. Daedric is horned, barbed and veined with glow.
- **Each metal's flail.** `flails.py` `LOOK` gives each metal a flail of its own: Daggerfall's spiked ball in its
  makers' hands, never far from it. Its sizes are the fitted flail's multiplied and its features set (`EXTRA`, each
  nothing at its default); the dye gives it its colour, as it does every metal. Iron is a heavier plain ball with fewer,
  thicker spikes, thick links and a banded handle. Silver has more spikes, a little longer, and a ringed ferrule.
  Elven is a lighter head of many longer spikes, each curved a little, on a long ringed ferrule. Dwarven has four-sided
  studs, a flange round the head's middle and squared links.
- **The rarer metals' flails.** Mithril is a smaller head of many long spikes on a slender handle. Adamantium is a great
  ball of thick spikes, flanged, on heavy links. Ebony's spikes are four-sided shards, a little longer and uneven.
  Orcish is crude: longer, thicker spikes, uneven and leaning, and spikes round its ferrule. Daedric has two short horns
  curling up its head, its spikes curved a little, its sockets glowing from deep within.
- **A flail's iron, a metal's.** The iron tells its pieces apart by where they lie at rest, so each metal's is made
  over that metal's flail (`fpmetals.py` `wield`): its ferrule's bands, its smooth chain, its head's grain and its
  sockets' dark hollows.
- **The armour sets.** `tools/sprite-forge/fparmour.py` renders WEAPON10's frames once for each of the twelve armour
  sets, at the same poses, lights and grade, in the third-person sets' hand (`armour.py` `STYLE`). A plate gauntlet is
  a leather glove under plates: a lame over each finger's and the thumb's bones, three over the back of the hand, a
  knuckle plate, a flared cuff and a vambrace. The plates ride the hand's own pieces, so they bend with the fist. A plate
  kick is a greave over a poleyn, and a sabaton fitted to the boot's own foot, its toe the culture's. The culture shows
  in rivets, flutes, teeth, spikes, claws and a daedric seam's glow. Chain is a mail sleeve and glove over the leather
  boot and mail chausses; leather is the glove and sleeve with a laced bracer. Plate and mail are graded smooth onto
  the metal band (`METAL_GRADE`).
- **The arm.** Every picture with a hand in it wears one arm (`tools/sprite-forge/fparm.py`): the punches its right, the
  climbing hands its left (the right mirrored). The root is the elbow. Its look is its garments, one a layer: the arm's
  (a linen sleeve) and the hand's (a leather glove, `gauntlet`). An outfit names a garment a layer, so armour is a
  garment more, swapped without the rest.
- **The punch.** The arm's hand closed in a fist, the thumb across the fingers' middle joints: its joints are fitted as
  the climbing hand's are, held between a tight fist and a loose one curled round a tunnel (`fphand.FIST_JOINTS`). The
  idle is the loose one, raised the right way up and seen down its knuckle line from the thumb's side: the index
  finger's curl and the thumb close an O round the fist's dark hollow, as Daggerfall's do. The sleeve is drawn in Daggerfall's metal band, so it is grey, and dyed as
  Daggerfall's is.
- **The kick.** A right leg: a slouched boot creased slantwise, deepest by the ankle, its cuff turned down over
  leggings laced up the front with bright eyelets. Its ankle and foot are one rounded mass, bent `ankle` degrees from
  the shin. The root is the knee. The ankle flexes through the swing: a pose's `bend` turns the foot about it
  (`fpmodel.py` `joint`, `posed`), in the fitter and the render alike.
- **The garments.** The linen sleeve is creased in its shape, never two folds alike: chevrons whose points wander round
  the arm, climbing steeper on one side than the other, each set at its own wavering spacing and dying out on one side.
  They run deeper where the sleeve bunches toward the wrist. The sleeve hangs fuller on one side, and each crease's
  valley falls dark in its own shadow, as a painted fold does. The glove's cuff is Daggerfall's: a short band hugging
  the sleeve's end at the wrist, its edge a small roll. Its length is its own (`cuff`, a shape's). A cuff far longer
  than that band, as the idle's gauntlet is, hugs the forearm as it narrows, meets the heel of the hand flush and
  slouches in deep slanted folds down its length (`fparm.py` `_slouch`).
- **The jointed hand.** The hand is jointed (`tools/sprite-forge/fphand.py`): each finger bends at its three knuckles,
  the thumb bends at two and turns under the palm, the fingers fan, and the wrist bends two ways. Each finger is its own
  tube shaped by numbers, so a groove stays between fingers: a little squarer than round, a proud knuckle, each joint a
  bump with a slight waist past it, a rounded tip. The palm is a broad, flat slab rounded off under the knuckles, and
  the thumb grows from it with no seam: both are distance fields, joined smoothly at the heel of the hand and meshed
  once (`_palm_thumb`). A pose turns the vertices about each joint, blended across it, in the fitter and the render
  alike.
- **Leather.** The gauntlet's and the boot's leather is crumpled: dark slanted folds, each with a lit ridge beside it,
  bent about by noise and bunched in patches with plain stretches of hide between (`fpmodel.py` `_leather`). A fold is a
  few pixels wide, so it stays a stroke at the frames' size.
- **A pose.** A frame's pose is where the weapon's root and far end show on the screen, how deep its root sits, and how
  it is turned about its own axis (`fpstage.py` `pose_matrix`), and for a jointed part how far its joint bends. The far
  end is put on its screen point, the weapon's length from the root, on the far side from the eye.
- **The hand.** The hand holding the weapon is never on the screen and never over the eye. So a pose's root lies past
  the screen's left, right or foot by half its own width there, below the screen's middle, within an arm's reach
  (0.12 to 0.9 m). The fit pays for each pixel and metre a pose strays from that.
- **Fitting.** `tools/sprite-forge/fpfit.py` adjusts each frame's pose by CMA-ES until the weapon covers the record's
  outline, its colour classes and its light best. The classes are Daggerfall's palette ramps: the metal band, the tan
  a glove and cloth are drawn in, and the red-brown of a boot. The light is mapped onto Daggerfall's brightness and
  scored by how far it is off, texel for texel. It tells a blade's two faces apart, a fist's sides, and a near end from
  a far one, where the outline reads either way.
- **The raster.** The fitter lays the weapon's triangles on the screen as Cycles samples it, the nearest surface over
  each pixel's centre. In the long blade's frames the two agree on every pixel.
- **Seeds.** A frame with no pose is seeded from its outline: its long axis, the narrow end the far end, the wide end
  the root. An axe narrows at both ends, so its root is the end nearer the screen's foot (`wide_far`). An outline that runs off its canvas is also seeded with the root past that edge. Each frame starts from its
  neighbours' poses as well, since a swing is one motion, and from its own turned a quarter, a half and three quarters
  about its axis. Seeds read the outline's largest piece: a stray texel is no weapon.
- **Continuity and keys.** A swing is one motion, so each frame is pulled toward its neighbours' poses, the roll the
  short way round (`fpfit.py` `prior_distance`). Where even that leaves a frame's outline reading two ways (the fists'
  idle: a fist near the eye, or a gauntlet with the fist far off; a kick's last frame: the foot's top, or its sole), a
  key typed by hand pulls it to the reading Daggerfall's frame shows (`<spec>-keys.json`). A key is found by settling
  the frame from many starts and choosing the one whose render looks like Daggerfall's frame. A key may hold some of its
  joints where it puts them (`hold`): the outline cannot tell a tight fist from a loose one, nor a fist from itself
  turned half round, so the idle's key holds Daggerfall's loose grip.
- **Canvases.** Past a canvas edge the outline runs into, Daggerfall's canvas cut the weapon off, so the weapon may go
  on there. Anywhere else, what the weapon draws on the screen past the canvas counts against the fit.
- **Pictures.** A spec record may name a `picture` in place of a classic record: the climbing arms are fitted to the
  two climbing paintings (`public/art/climb-grip.png`, `climb-reach.png`). `reference.mjs` reads a picture with no
  ARENA2: its outline from its alpha, its grey cloth (class 5) told from its leather (6) by colour. The hand's joints
  are fitted with the arm's place.
- **Series.** A record with a `series` renders a run of frames instead of its own: the arm held where it was fitted, the
  hand stepped through the series' keys (`fpforge.py` `series_poses`). The grip runs from holding the stone to an open
  hand, the reach from a closed claw to a spread hand. Each frame is the painting's canvas grown by the series' `pad`,
  so open fingers have room.
- **Mirrors.** Daggerfall's right-hand strikes are its left-hand ones flipped: WEAPON04's records 4 and 5 are 3 and 2.
  A spec record with `mirror` is its source's whole screen flipped, then cut to its own canvas. It is never fitted.
- **Fitting the shape.** `fpfit.py --shape` fits the lens and the weapon's proportions over every frame in its fitted
  pose. The weapon's length is fixed: the depths set the scale.
- **The colour.** `tools/sprite-forge/fpcolour.py` maps the metal's brightness onto the reference's metal, share for
  share, over every frame (`<spec>-grade.json`). Another material's channels are each mapped onto Daggerfall's colours
  where both draw it, off the metal band (its shadows are drawn in darker ramps than its own). The renderer applies the
  grade (`fpforge.py` `finish`).
- **A frame's own grade.** One curve over every frame gives each frame whatever range its light gives it. Daggerfall
  drew bright and dark inside each frame. So a frame may have its metal graded apart (`fpcolour.py --frames`): its
  brightness share for share onto Daggerfall's frame's. Each frame then has Daggerfall's range of light and dark, and
  the render says only where each falls. The battleaxe is graded so.
- **Leather's grade.** The gauntlet's brightness is mapped share for share onto the reference's, and each brightness
  takes the colour the reference draws at it (`fpcolour.py` `RAMPED`). So a highlight is Daggerfall's highlight, never a
  hue between two channels' maps.
- **Metal is grey.** The renderer writes a metal's texels exactly grey, and nudges every other material's off grey. In
  the game a grey texel is metal, and nothing else is.

## Wearing

- **The frames.** They go to `public/art/studio/forge/<FILE>/` as `<FILE>.CIF_<record>-<frame>.png`: TryImportCifRci's
  spelling, with no metal for the frames every metal shares, or with one (`_Daedric`) for a metal's own. The studio
  lists them by their weapon file (`src/systems/studioArt/studioArt.js` `forgeCifFile`, `forgeWeaponPicture`). Only
  the forge's folder carries first-person frames.
- **The armour's frames.** A set's frames are named for it (`_Daedric`, `_Chain`, `_Leather`). The fists wear the
  sets of what is worn (`src/combat/fistArmour.js`): a punch the gauntlets', a kick the boots', each record its own.
  Each is dyed as the paper doll dyes the piece; leather, chain and steel take no dye. With nothing worn, the frames are
  the leather glove and boot they always were. The atlas is cached by the sets, so changing a piece changes the fists.
- **A metal's own frame.** The first-person weapon asks for its metal's own frame, and takes the shared one where there
  is none. Either is grey and dyed alike: the frame gives a metal its shape, its dye its colour. A daedric vein's
  colour is outside the metal band, so no dye touches it.
- **The swing.** A flail's chain swings as its bearer walks (`src/combat/forgeSway.js`). Its art carries the forge's
  swing where the idle it wears is the forge's own: a mod's idle frame is worn still. A pendulum stepped by the walk
  (`createChainSwing`) gives where the ball hangs: walking, it sways with the stride, wider at a run, less crouched;
  stopped, it swings on at the chain's own rate and settles in a few seconds; a strafe kicks it the other way. The rig
  wears the swing's frame for that as the idle (`wearSway`): the idle record's frame and size, read by either lane as
  it draws, and anchored at the idle's corner by the idle's row of the table.
- **The snap.** The first-person weapon asks for them as it loads its art (`fpsWeapon.js` `loadFpsWeaponArt`). Each
  picture is read back into palette indices, the classic frame's own form (`src/combat/forgeFrames.js`
  `snapForgeFrame`). A grey texel goes to the nearest step of the metal band, the 16 indices ChangeDye recolours. Any
  other colour goes to its nearest palette colour outside the band. The palette is the player's own.
- **After the snap.** The metal's dye, the mirror, the widget and the glow take the frame as they take the classic one.
- **Layers.** A series is rendered a layer a garment (`fpforge.py` `_camera_switch`). The garments over it are hidden
  from the eye but still shade it and cast their shadows; the ones under it cut it where they lie nearer the eye, as the
  sleeve does the far side of the cuff's mouth. So the layers laid in order draw what is in front. A layer's inner faces
  are clear: inside a cuff is the layer under it. The game lays the arm's layer, then the hand's. A new hand's garment
  is rendered over the arm's as it is; a new arm's garment renders the hand's layers again.
- **The climbing hands.** The series go to `public/art/climb/<garment>/` as `grip-<k>.png` and `reach-<k>.png`. The
  enhanced climb's hands wear them (`src/combat/climbForge.js`, `src/combat/climbHands.js`): each hand shows the frame
  for how open it is, 0 holding the stone and 1 reaching for the next or pressed flat on a top, and the reaching arm's
  fingers flex as it feels for a hold. A frame's box is its painting's, grown by the pad. The paintings stand in until a
  whole series is loaded, and for good if one will not load. They are not palette frames: no snap, no dye. The hands
  wear an outfit, a garment a layer (`climbForge.js` `CLIMB_OUTFIT`), and `wear` swaps one: the door armour comes
  through.
- **Over and under.** A frame a mod answers (Diverse Weapons, Weapon Widget's, an attached texture mod) is worn first.
  The forge's frame stands under them and over the classic one. A forge picture that is not the classic frame's size is
  not worn.

## Running it

Blender runs as a Python module: `pip install bpy==5.2.3` (Python 3.13). Fitting needs `scipy` and `cma` beside it.

The long blade's run; the fists' is the same with `WEAPON10`, the battleaxe's with `WEAPON08` and the flail's with
`WEAPON06`. The climbing arms' is
the same with `CLIMB`, its reference read from its paintings with no ARENA2 (`node tools/sprite-forge/reference.mjs
tools/sprite-forge/specs/CLIMB.json /tmp/ref-CLIMB.json`) and its frames written with `--out public/art/climb`.

```
ARENA2_PATH=... node tools/sprite-forge/reference.mjs WEAPON04.CIF /tmp/ref-W04.json
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json \
  --iters 250 --restarts 2
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json --light
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json --shape
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON04.json \
  --out public/art/studio/forge/WEAPON04
python -I tools/sprite-forge/fpmetals.py --out public/art/studio/forge/WEAPON04
python -I tools/sprite-forge/fpmetals.py --weapon battleaxe --out public/art/studio/forge/WEAPON08
python -I tools/sprite-forge/fpmetals.py --weapon flail --out public/art/studio/forge/WEAPON06
python -I tools/sprite-forge/fparmour.py --out public/art/studio/forge/WEAPON10
```

`fpfit.py --report` prints each frame's score. `--records 2` limits a run; `fpforge.py --work` writes whole screens and
`--samples` sets Cycles' samples a pixel (128 keeps a hollow's shadow clean). Fit the poses again after the shape or the
lights move, and the lights again after the poses.

A record of one frame drawn apart is refined last by its renders, then graded again (`fpcolour.py --records 0`):

```
python -I tools/sprite-forge/fprefine.py --spec tools/sprite-forge/specs/WEAPON10.json --ref /tmp/ref-W10.json \
  --record 0
```

## Rules

- The forge's frames are the game's own. They are rendered from the forge's weapons, never traced or repainted from a
  record or a painting. The reference outlines and colours that fit them never enter the repo; only poses, sizes, a
  lamp's place and grade curves do (Port-Doctrine).
- They match Daggerfall's first-person frames as closely as the forge can: the same records, frames, canvases, places
  on the screen, swings and metals. Daggerfall's metals differ in colour alone; the long blade's differ in shape too
  (the owner), and each keeps its dye.
- The palette is the player's own, laid on as each picture is decoded (DF-Art).

## Daggerfall Unity

DFU draws the classic weapon from WEAPON*.CIF (`FPSWeapon`), and a mod replaces a frame through
`TextureReplacement.TryImportCifRci` by `<FILE>_<record>-<frame>_<Metal>`. The forge's frames go in under that door, by
the file's own name, with no metal or with one, and `ImageProcessing.ChangeDye` dyes them as it dyes the classic
frames. Departures: DFU has no art of its own between the mods' frames and the classic ones. And `FPSWeapon` draws
the idle's one frame still, Weapon Widget's Bob moving it whole; the flail's idle swings its chain as its bearer walks
(the owner), a frame of the forge's swing a step.

## Code and tests

- `tools/sprite-forge/` - `fpforge.py`, `fpfit.py`, `fprefine.py`, `fpcolour.py`, `fpmodel.py`, `fparm.py`, `fphand.py`,
  `fpstage.py`, `fpmetals.py` and `blades.py` (each metal's blade), `axes.py` (the battleaxe), `flails.py` (the flail
  and each metal's), `fparmour.py` (each armour set's gauntlets and boots), and the tables beside `specs/WEAPON04.json`,
  `specs/WEAPON06.json`, `specs/WEAPON08.json`, `specs/WEAPON10.json` and `specs/CLIMB.json` (keys among them);
  `reference.mjs` reads a CIF archive, and a spec's pictures, too
- `public/art/studio/forge/WEAPON04/`, `public/art/studio/forge/WEAPON06/`, `public/art/studio/forge/WEAPON08/`,
  `public/art/studio/forge/WEAPON10/` - the frames; `public/art/climb/` - the climbing arms'
- `src/combat/climbForge.js` - the climbing frames' catalogue, a frame by how open a hand is and its box;
  `src/combat/climbHands.js` - each hand's openness and the draw
- `src/combat/forgeSway.js` - the swing's catalogue, its frames' door, the pendulum and the wearing;
  `test/combat/forge_sway.test.js` - the catalogue against the spec, the frames for steel and each metal, the pendulum
  through a walk, a run and a stop, the wearing, and (ARENA2) the flail's art carrying the swing
- `src/combat/forgeFrames.js` - the snap and the ask; `src/combat/fpsWeapon.js` `loadFpsWeaponArt`;
  `src/systems/studioArt/studioArt.js` `forgeCifFile`, `forgeWeaponPicture`; `scripts/studioArtIndex.mjs` (the listing)
- `test/combat/forge_firstperson.test.js` - each spec against the game's table and screen places, each folder (grey
  only where metal is drawn), the mirrors, the listing, the snap, the ask, the poses and tables in bounds, the
  reference kept out of the repo, and (ARENA2) the canvases against each archive and each weapon worn and dyed;
  `tools/mutants/fpforge.json`
- `test/combat/forge_metals.test.js` - each metal's own frames of the long blade, the battleaxe and the flail, the studio
  serving a metal its own or the shared one, and (ARENA2) the first-person weapon asking for its metal
- `src/combat/fistArmour.js` - the sets the fists and kicks wear, a record's set and dye;
  `test/combat/fist_armour.test.js` - each set's frames, the worn pieces read, a record's set and dye, the listing and
  the ask, and (ARENA2) the fists asking and dyeing each record by its piece
- `test/combat/climbforge.test.js` - the climbing frames against their catalogue and spec, each hand's openness through
  holds and moves, and the draw wearing them with the paintings standing in

## Open

- WEAPON04.CIF, WEAPON06.CIF, WEAPON08.CIF and WEAPON10.CIF are forged. The staff, dagger, mace, warhammer, bow and
  claws (WEAPON01, 02, 05, 07, 09 and 11) need weapons and specs of their own.
- The flail's frames overlap Daggerfall's outlines by 0.873 a frame, the idle by 0.916, the lowest strike down left's
  fourth (0.805). Where both draw metal, a texel's brightness is off by 36 of 255, texel for texel.
- The flail's idle hangs its chain down the handle's left side, a link or two behind its edge. Daggerfall's hangs a
  little farther out, clear of it.
- The flail ball's spikes and sockets stand where the forge's pattern puts them, not where Daggerfall's do, and its
  turn about the chain is not fitted: a frame may show fewer sockets than Daggerfall's.
- Each metal's flail takes the steel flail's fitted poses, lights and grade as they are, as each metal's axe does. Its
  frames are not refined by their renders (`fprefine.py`), and the class sprites carry no flail.
- The flail's swing turns the ball across the view only: walking straight on, a real chain would swing toward and away
  from the eye as well.
- The battleaxe's outlines overlap Daggerfall's by 0.906 a frame, each frame's brightness off by 18 of 255 a texel.
  The lowest is the strike up's last frame (0.724). Its metal's spread of light and dark, its highlights and its
  shadows are Daggerfall's; its fine texture and its hard steps between tones are half to two thirds of Daggerfall's.
- The battleaxe's prong is small beside Daggerfall's horn, and its socket a smoother, brighter bulb. Its broad bit
  falls dark where it turns from the lamp, plain, where Daggerfall's keeps its facets in mid greys.
- Each metal's axe takes the steel axe's fitted poses, lights and grade as they are: Daggerfall's metals share one
  axe, so there is nothing of a metal's own to fit it to.
- The battleaxe's strike down right (record 5) is fitted, not mirrored. Daggerfall drew it as strike down left
  flipped, but on a canvas a pixel narrower and three taller, so the mirror's rule does not hold.
- The outlines overlap Daggerfall's by 0.969 a frame for the long blade and 0.923 for the fists, the fists' idle by
  0.91. Each frame's brightness is off by 19 of 255 a texel where both draw for the blade, 18 for the fists, 15 for the
  idle. The lowest are the blade's strike up (0.87 at its last frame) and the kicks' strike left and strike up (0.87 at
  a frame).
- The idle's fist stands about 3 pixels lower than Daggerfall's, misses the knuckles below its thumb and its forearm
  is narrower on the far side. Its leather is smoother than Daggerfall's speckled shading.
- The fists' light ranks with Daggerfall's at 0.43, the blade's at 0.87: Daggerfall's leather carries more of its own
  shading than any lamp gives. The idle's light is fitted by its renders instead (`fprefine.py`).
- The blade's fuller shows in fewer frames than Daggerfall's does.
- The climbing arms' outlines overlap their paintings by 0.93 (the grip holding the stone) and 0.85 (the reach's
  nearest frame). The reach's hand comes out smaller than the painting's: the two share one shape.
- The climb's other moves (the press over a top, the vault's planted hands) wear the grip's open frames.
- The climbing hands wear one outfit, the linen sleeve and the leather glove. Armour is a garment more (`fparm.py`
  `GARMENTS`), and their `wear` takes it, but nothing worn calls it yet.
- The armour sets' frames are not fitted to a reference: Daggerfall's fists wear no armour. They take the fists' fitted
  poses and lights as they are. A plate gauntlet's palm is leather, which shows on its open side.
- The enchanted files (WEAPO1xx.CIF) are not forged.
- An artist's drawn first-person frame has no studio door.
