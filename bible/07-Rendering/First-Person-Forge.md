# First-Person Forge

The first-person forge makes the game's own first-person weapon frames. It renders a weapon of its own in Blender, seen
by the player's eye, into every record and frame of a Daggerfall first-person archive (`WEAPON*.CIF`), at each
record's own size. The game wears those frames in place of Daggerfall's, dyed by metal as the classic frames are.
WEAPON02.CIF, WEAPON04.CIF, WEAPON07.CIF and WEAPON10.CIF are forged: the dagger in its gauntleted fist, the long
blade every sword swings, from the tanto to the dai-katana, the warhammer, and the bare-handed fighter's punches and
kicks. So are the climbing arms,
the hands the enhanced climb draws on the wall, opening and closing. It is the sprite forge's workflow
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
  (`set_lights`). `--light --sun` fits a sun alone and no lamp (`fit_sun`), for a weapon Daggerfall lit from afar.
- **A record drawn apart.** Daggerfall drew each record by hand, and the fists' idle far from the punches: its light,
  and a long gauntlet where the strikes have a short glove. So a record may have its own light (`<spec>-light.json`
  `records`, `fpfit.py --light --records 0`), its own grade (`fpcolour.py --records 0`) and its own shape values
  (`<spec>-shape.json` `records`, `fpfit.py --shape --records 0 --keys cuff`). The fitter scores its frames in them, the
  renderer draws them so, and the archive's fits leave the record out.
- **Refined by its renders.** The fitter's raster cannot see shadow, so a hollow going dark is lost to it. A record of
  one frame drawn apart is refined last by real renders (`tools/sprite-forge/fprefine.py`): its pose, its joints, its
  own light and shape, each try rendered quickly and scored on its outline and its brightness mapped onto Daggerfall's.
  Boxes the spec marks (`weigh`) are what the eye reads first, so their brightness counts more: the idle's ring and
  hollow. The result is written as the record's key, its joints held, so the archive's fits keep it.
- **The casting hands.** `specs/CAST.json` forges the six records of Daggerfall's casting hand (`FIRE00C6.CIF` and
  its kin, one hand drawn alike in all five). The arm is the climbing arms' (`castarm`), built, lit and graded as they
  are: the left hand, its back to the eye, in the short glove over the linen sleeve. It takes Daggerfall's place, not
  its claw: the hand is held open and flat, the fingers a little apart, the thumb out; at rest it lies beside the hand.
  Each key holds the hand, its turn and its elbow's screen point (`hold` takes `base` and `roll` as well as joints), so
  the forearm reaches in from the lower left. The fitter places the rest where Daggerfall's stands, bottom-aligned on
  the 300-wide casting screen, the small records 0 and 5 pushed 40 in.
- **The casting reference.** It keeps only the glove's texels (`reference.mjs` `castClasses`: the leather's palette
  ramps and the outline beside them). Each element's light crosses the hand in its own places, so the other archives'
  glove fills the gaps one archive's light leaves (`union`).
- **The elements' light.** `tools/sprite-forge/fpspell.py` draws each element's light round the posed hand, from
  numbers: strands reach in from the sight's top and near edge (record 1), run down onto the fingers (2), cling round
  the hand as a net of small cells (3), gather beside the fingers (4) and are flung to the sight's middle (5), where
  two hands' meet as one; a lone spell hand's is whole. A strand lies in front of the hand or behind it, and the hand
  cuts what is behind.
- **Each element's drawing.** Frost, poison, shock and magic are strands in three tones (white-hot, their own colour,
  a dark rim) with short twigs along them, and the light coils round each finger's middle joint. Fire is ragged sheets
  licking upward: it wreathes the hand's outline behind it (3) and gathers into a fireball behind the fingers (4).
  Frost and magic sparkle; each leaves the hand in its own shape. A ball is drawn whole within its record's canvas,
  never cut flat by its edge.
- **The light's colours.** Each element's ramp is read from its own archive's light (`fpspell.py --grade`,
  `<spec>-elements.json`): the light's brightness is mapped share for share onto the archive's, and each brightness
  takes the colour the archive draws at it. The archive's sparks, the bright texels far from its ramp, are read
  apart (`sparks`): magic's stars and every element's finger rings take them. Light is never exactly grey, so the snap
  never reads it as metal.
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
- **The metals' frames.** `tools/sprite-forge/fpmetals.py` renders WEAPON04's frames once for each other metal, at the
  same poses, lights and grade, with that metal's blade in hand. A daedric vein's glow is a material of its own, never
  grey, so it keeps its colour.
- **The armour sets.** `tools/sprite-forge/fparmour.py` renders WEAPON10's frames once for each of the twelve armour
  sets, at the same poses, lights and grade, in the third-person sets' hand (`armour.py` `STYLE`). A plate gauntlet is
  a leather glove under plates: a lame over each finger's and the thumb's bones, three over the back of the hand, a
  knuckle plate, a flared cuff and a vambrace. The plates ride the hand's own pieces, so they bend with the fist. A plate
  kick is a greave over a poleyn, and a sabaton fitted to the boot's own foot, its toe the culture's. The culture shows
  in rivets, flutes, teeth, spikes, claws and a daedric seam's glow. Chain is a mail sleeve and glove over the leather
  boot and mail chausses; leather is the glove and sleeve with a laced bracer.
- **The armour's polish.** Plate and mail are polished metal in the set's own colours, the third-person set's
  (`metals.py` `LOOK`, `armour.py` `TONE`; `fparmour.py` `FP_TONE` darkens iron and warms elven). Each face reflects a
  horizon over the lamp's highlight (`materials.py` `polish`): the ground dark, a bright band, the sky above. So a
  face's light turns with its slope, as a mirror's does. A steep ramp grades it with its hue kept (`METAL_GRADE`). It
  is never grey, so the game snaps it to the palette's own colours and no dye touches it. Departure: Daggerfall dyes
  armour by its metal's ramp, and the darker metals' ramps never climb past middle grey.
- **The arm.** Every picture with a hand in it wears one arm (`tools/sprite-forge/fparm.py`): the punches its right, the
  climbing hands its left (the right mirrored). The root is the elbow. Its look is its garments, one a layer: the arm's
  (a linen sleeve) and the hand's (a leather glove, `gauntlet`). An outfit names a garment a layer, so armour is a
  garment more, swapped without the rest.
- **The dagger.** `tools/sprite-forge/fpdagger.py` makes WEAPON02's dagger and the arm that holds it as one part. Its
  root is the grip's middle inside the fist and its axis runs up the blade, so a pose places the fist and the point on
  the screen. The crossguard is Daggerfall's as measured on its frames (`SPIKES`): a brass bar three and a half blades
  wide, three green stones set into each face, and four broad flat horns standing from it, half a blade wide at the
  root. The pair beside the blade are nearly a blade and a half long; the pair at its ends are shorter and lean further
  out. Its sizes are shares of the blade's width, so it grows with the blade. The grip is the glove's leather and grade
  in a material of its own (`GRADE_AS`), so it is drawn with the dagger.
- **The dagger's skull.** A small skull is the pommel, its face out of the pommel's end and its jaw jutting, so it looks
  at the eye when the point is thrust away and shows its profile from the side. Daggerfall draws it white in every
  frame, lit or not, so its bone carries a light of its own (`BONE_GLOW`). Its eyes, nose and teeth are a near-black
  metal (`skull_dark`): a hollow's floor takes the lamp's light as the bone does, so it must be dark of its own.
- **The dagger's blade.** It is `blades.py`'s at a dagger's size, shaped as Daggerfall's: parallel edges swelling a
  little before a clipped point, its back running straight on to the point and its front curving in (`drop`), a ridge
  down its middle so each face's halves take the light apart, and two short slots through it either side of the ridge:
  Daggerfall draws them clear, so the world shows through. Each is a groove cut to the blade's middle from both faces,
  its floor taken away where it runs full deep; its sides are a darker metal (`dagger_groove`).
- **The dagger's shading.** Its metal and brass are smooth, as Daggerfall's light runs on them in clean gradients; the
  slots' sides are graded with the blade, as one (`fpcolour.py` `SHARED`). The skull is graded onto the metal Daggerfall
  draws under it alone (`UNDER`): on the whole band, its white would take the blade's brightest shares. The brass is
  graded as the glove's leather is, each brightness taking Daggerfall's gold at that brightness (`RAMPED`). The guard's
  sizes are set by hand from Daggerfall's frames: fitted, it shrank to nothing. The frames are rendered at 256 samples:
  the grade stretches the blade's light about three times, noise and all.
- **Each metal's dagger.** `tools/sprite-forge/fpdaggers.py` gives each metal its own; steel's is Daggerfall's. Each
  other blade departs as its long blade does (`BLADE_LOOK`), at a dagger's size: iron broad and plain, silver slim and
  fullered, elven a leaf, dwarven notched with a spine, mithril a stiletto, adamantium a wedge, ebony curved and
  faceted, orcish flared and barbed, daedric waved and barbed with glowing veins. Each hilt is the culture's
  (`HILT_LOOK`): a plain bar and wheel, quillons and a pear, gold wings and a drop, a stepped block and a nut, rondels,
  a slab and a block, swept glass and a spike, tusks and a spiked knob, horns with glowing seams. The blade is grey and
  dyed by its metal; the hilt is polished in the metal's own colours (`metals.py` `LOOK`).
- **The dagger's layers.** `tools/sprite-forge/fplayers.py` renders each frame as two layers: the hand alone, bare and
  in each armour set, and the dagger alone, in each metal's make. The hand is dressed with the set's garments and plate
  (`fparmour.py`) and closed on the grip by the bare hand's joints; the plate rides the hand's pieces, so it closes too.
  Each layer is rendered with the other in place but hidden from the eye, so each still shades and shadows the other. A
  closed solid keeps every face (`fpforge.py` `screen`'s `solid`). Each texel's depth comes from the fitter's raster.
- **The dagger's arm.** The hand holding the dagger is the arm every picture wears, the right one: the punches' arm in
  its garments, at the punches' sizes (`fpdagger.py` `arm_shape`) and in their grade (`ARM_FROM`), whatever the
  dagger's tables say. So it looks the same whatever the hand holds. Only the dagger is fitted and graded to the
  archive. In the fit alone, the sleeve is read against Daggerfall's texels off the band, where its dagger hand's sleeve
  is drawn (`FIT_CLASSES`), and the dagger's metal weighs far most (`fpdagger.py` `WEIGHTS`): the arm cannot cover
  Daggerfall's bulkier dagger hand, so its outline must not pull the dagger off Daggerfall's. The light is fitted to
  the dagger alone (`fpfit.py` `_light_pairs`), each record lit and graded apart, as Daggerfall lit each by hand.
- **The dagger's grip.** The fist closes on the grip as the bow fist closes on its stave (`fpbow.py` `grip`): the grip
  laid in front of the knuckles where the closed hand wraps most of its round, each finger closed until it touches it,
  then the thumb. The flats face the palm and the back of the hand; the edges run along the forearm. The forearm turns
  at the wrist while the fist keeps hold (`lean` toward the palm, `swing` toward the little finger), fitted with the
  pose. The fist is in sight, so the hand rule does not keep it off the screen (`root_seen`). Its elbow is kept off
  the screen instead (`fpfit.py` `elbow_off`): the forearm always runs out of the view, as Daggerfall's does.
- **The dagger's seeds.** Its outline runs from the forearm through the fist to the point, so its long axis finds no
  root. A frame is seeded from its classes instead (`fpdagger.py` `seed`): the point is the metal farthest from the
  glove, the fist the glove beside the blade's near end, and the fist's width gives its depth. Where no glove is drawn,
  the fist is below the screen under the blade.
- **The warhammer.** `tools/sprite-forge/fpwarhammer.py` makes WEAPON07's warhammer as Daggerfall draws it: a long
  grained haft, a ring over the hands, and a ringed collar where it enters the head. The head is a hammered bar across
  the haft: a flared striking face at one end, a deep groove before it; the other end cut on a slant, its top the
  shorter; and a short four-sided spike on its top, on the haft's line. The haft stands nearer the slanted end. Each
  face has corners of its own, so the smooth shading leaves it flat, as Daggerfall's faces are. Daggerfall shows no
  hand: the root is the upper hand's place on the haft, below the screen, and may come nearer the eye than a sword's
  (`REACH`), as a two-handed haft is swung from the chest. The head and collar are grey and dyed; the wood never is.
- **The warhammer's turn.** The head's two ends read alike in outline and in class, so a fit may settle with the head
  turned end for end, and both turns score alike. Each frame's turn is keyed by eye against Daggerfall's frame, the
  striking face to the right of the haft where Daggerfall's groove shows it, and held (`specs/WEAPON07-keys.json`). The
  strike up's keys also hold the root far below the screen, where Daggerfall's haft runs. The fit places the rest.
- **The warhammer's light.** Daggerfall lights the head from afar: each flat face is one tone under its texture, and
  those turned away are near black. Each record's light is a sun alone with the world (`fpfit.py --light --sun
  --records <r>`, `specs/WEAPON07-light.json`), and each record is graded apart. The metal is mottled in small blotches
  over dents a few millimetres across, as Daggerfall's painted texture is.
- **The warhammer's grade.** A grade of every texel would lay Daggerfall's whole spread over one evenly lit face, and
  its faint bounce of light and its mottle would come out as clouds. So the metal is graded by each face's tone (the
  median over a few texels, `fpforge.py` `tone`), never steeper than a cap (`fpcolour.py` `gentle`), and its texture is
  laid back over the tone at its own contrast (`fpwarhammer.py` `DETAIL`).
- **Each metal's warhammer.** `tools/sprite-forge/fpwarhammers.py` gives each metal its own head on Daggerfall's haft,
  at about Daggerfall's head's size, so the fitted swings hold it; steel's is Daggerfall's. Iron is a
  plain riveted maul; silver a slim chamfered bar with a round boss, a short point and engraved bands; elven a round
  gilt head with a long beak curving down; dwarven a stepped block, a raised rib, brass rivets and a square collar;
  mithril a small round face, a long square pick and a tall spike; adamantium a massive block, two grooves and a
  flared face; ebony a faceted hexagon with a wedge behind; orcish a studded face, a hooked spike and iron straps;
  daedric a clawed face, a sweeping horn and glowing veins. The head is grey and dyed by its metal; its bands, rivets,
  straps and studs are matte in the metal's own colours (`metals.py` `LOOK`).
- **The punch.** The arm's hand closed in a fist, the thumb across the fingers' middle joints: its joints are fitted as
  the climbing hand's are, held between a tight fist and a loose one curled round a tunnel (`fphand.FIST_JOINTS`). The
  idle is the loose one, raised the right way up and seen down its knuckle line from the thumb's side: the index
  finger's curl and the thumb close an O round the fist's dark hollow, as Daggerfall's do. The sleeve is drawn in
  Daggerfall's metal band, so it is grey, and dyed as Daggerfall's is.
- **The kick.** A right leg: a slouched boot creased slantwise, deepest by the ankle, its cuff turned down over
  leggings laced up the front with bright eyelets. Its ankle and foot are one rounded mass, bent `ankle` degrees from
  the shin. The root is the knee. The ankle flexes through the swing: a pose's `bend` turns the foot about it
  (`fpmodel.py` `joint`, `posed`), in the fitter and the render alike.
- **The running arms.** Daggerfall has no running arm, so `specs/RUN.json` forges one of its own: the punching arm
  (`fists`, with the fists' shape, light and grade) through one stride, eight frames, the fist's back to the eye as the
  jab's is. The stroke is a few numbers (`tools/sprite-forge/fprun.py` writes `RUN-fit.json`): the knuckles at its
  top, their travel down and out to its bottom below the view, the elbow and the wrist following. Frame k is k eighths
  of the stride, the top at 2. One canvas holds every frame of every armour set, its foot on the view's bottom edge,
  so the arm only ever leaves through the foot.
- **The garments.** The linen sleeve is creased in its shape, never two folds alike: chevrons whose points wander round
  the arm, climbing steeper on one side than the other, each set at its own wavering spacing and dying out on one side.
  They run deeper where the sleeve bunches toward the wrist. The sleeve hangs fuller on one side, and each crease's
  valley falls dark in its own shadow, as a painted fold does. The glove's cuff is Daggerfall's: a short band hugging
  the sleeve's end at the wrist, its edge a small roll, its top tucked under the hand (`fparm.py` `TUCK`). Its length
  is its own (`cuff`, a shape's). A cuff far longer than that band, as the idle's gauntlet is, hugs the forearm as it
  narrows, meets the heel of the hand flush and slouches in deep slanted folds down its length (`fparm.py` `_slouch`).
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
  (0.12 to 0.9 m, or a weapon's own: `fpmodel.py` `WEAPONS` `reach`). The fit pays for each pixel and metre a pose
  strays from that.
- **Fitting.** `tools/sprite-forge/fpfit.py` adjusts each frame's pose by CMA-ES until the weapon covers the record's
  outline, its colour classes and its light best. The classes are Daggerfall's palette ramps: the metal band, the tan
  a glove and cloth are drawn in, and the red-brown of a boot. The light is mapped onto Daggerfall's brightness and
  scored by how far it is off, texel for texel. It tells a blade's two faces apart, a fist's sides, and a near end from
  a far one, where the outline reads either way.
- **The raster.** The fitter lays the weapon's triangles on the screen as Cycles samples it, the nearest surface over
  each pixel's centre. In the long blade's frames the two agree on every pixel.
- **Seeds.** A frame with no pose is seeded from its outline: its long axis, the narrow end the far end, the wide end
  the root. An outline that runs off its canvas is also seeded with the root past that edge. Each frame starts from its
  neighbours' poses as well, since a swing is one motion, and from its own turned a quarter, a half and three quarters
  about its axis. Seeds read the outline's largest piece: a stray texel is no weapon.
- **Continuity and keys.** A swing is one motion, so each frame is pulled toward its neighbours' poses, the roll the
  short way round (`fpfit.py` `prior_distance`). Where even that leaves a frame's outline reading two ways (the fists'
  idle: a fist near the eye, or a gauntlet with the fist far off; a kick's last frame: the foot's top, or its sole), a
  key typed by hand pulls it to the reading Daggerfall's frame shows (`<spec>-keys.json`). A key is found by settling
  the frame from many starts and choosing the one whose render looks like Daggerfall's frame. A key may hold some of its
  joints where it puts them (`hold`), and its turn (`roll`): the outline cannot tell a tight fist from a loose one, nor
  a fist from itself turned half round, so the idle's key holds Daggerfall's loose grip.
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
- **Mirrors.** Daggerfall's right-hand strikes are its left-hand ones flipped: WEAPON04's and WEAPON02's records 4 and
  5 are 3 and 2. WEAPON02's record 5 is two columns narrower than record 2: the flip is cut short on its inner side. A
  right hand cannot be turned into its mirror, so the dagger's flipped strikes are never fitted.
  A spec record with `mirror` is its source's whole screen flipped, then cut to its own canvas. It is never fitted.
- **Fitting the shape.** `fpfit.py --shape` fits the lens and the weapon's proportions over every frame in its fitted
  pose. The weapon's length is fixed: the depths set the scale.
- **The colour.** `tools/sprite-forge/fpcolour.py` maps the metal's brightness onto the reference's metal, share for
  share, over every frame (`<spec>-grade.json`). Another material's channels are each mapped onto Daggerfall's colours
  where both draw it, off the metal band (its shadows are drawn in darker ramps than its own). The renderer applies the
  grade (`fpforge.py` `finish`).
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
  No set takes a dye: each is drawn in its own colours. With nothing worn, the frames are the leather glove and boot
  they always were. The atlas is cached by the sets, so changing a piece changes the fists.
- **The dagger's layers.** They go to `forge/WEAPON02/layers/` as `<FILE>_<record>-<frame>_hand[_<Set>].png` and
  `..._weapon[_<Metal>].png`, each with its depth (`_z`: tenths of a millimetre, its high byte red and low green). The
  studio lists them (`forgeCifLayerFile`, `forgeLayerPicture`). The loader asks the hand in the worn gauntlets' set and
  the weapon in its metal, each the shared one where it has none (`src/combat/handLayers.js`). Each is snapped and dyed
  apart: a set's hand takes none, the bare hand the bare fists' iron, the weapon its metal's. The nearer is drawn at
  each texel. A frame without both whole layers is the whole frame. The atlas is cached by the gauntlets' set too.
- **A metal's own frame.** The first-person weapon asks for its metal's own frame, and takes the shared one where there
  is none. Either is grey and dyed alike: the frame gives a metal its shape, its dye its colour. A daedric vein's
  colour is outside the metal band, so no dye touches it.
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
- **The casting hands' frames.** Each record goes to `public/art/cast/<garment>/cast-<r>.png`, a layer a garment, and
  each element's light to `public/art/cast/<element>/cast-<r>.png`. The classic archive's hands load and draw at once;
  the forge's are laid over them once every frame of an element is in, never half (`fpsSpellCasting.js`
  `attachCastForgeArt`, `loadCastForgeArt`, `src/combat/castForge.js`), so a slow fetch never leaves a cast without
  hands. Each layer is snapped to the player's palette and baked as the classic art is. Both hands of a cast draw the
  layers in order, the right mirrored; the spell hand beside a weapon draws them on its own side. The records are one
  size for every element, so the classic fire's small fourth record does not apply.
- **The running arms' frames.** They go to `public/art/run/` as `RUN_0-<k>.png`, an armour set's own beside them
  (`_Iron`, `fparmour.py --spec`). The rig lays them on the fists' art in the gauntlets' set (`src/combat/runForge.js`):
  all eight of the set's or all eight of the leather glove's, never a mix, each snapped and dyed as the fists' punch is.
  The running hands draw them (`twoHands.js` `drawRun`): a hand shows the frame for its place in the stride, at the
  canvas's own place; the left is the right mirrored, half a stride behind, and a left-handed player's hands cross. The
  fists' jab frame, moved by the pump, stands in until they are in.
- **Over and under.** A frame a mod answers (Diverse Weapons, Weapon Widget's, an attached texture mod) is worn first.
  The forge's frame stands under them and over the classic one. A forge picture that is not the classic frame's size is
  not worn.

## Running it

Blender runs as a Python module: `pip install bpy==5.2.3` (Python 3.13). Fitting needs `scipy` and `cma` beside it.

The long blade's run; the fists', the dagger's and the warhammer's are the same with `WEAPON10`, `WEAPON02` and
`WEAPON07`. The climbing arms' is
the same with `CLIMB`, its reference read from its paintings with no ARENA2 (`node tools/sprite-forge/reference.mjs
tools/sprite-forge/specs/CLIMB.json /tmp/ref-CLIMB.json`) and its frames written with `--out public/art/climb`.
The casting hands' is the same with `CAST`, its reference read from the casting archives (`ARENA2_PATH=...
node tools/sprite-forge/reference.mjs tools/sprite-forge/specs/CAST.json /tmp/ref-CAST.json`) and its frames written
with `--out public/art/cast`; then the light:

```
python -I tools/sprite-forge/fpspell.py --spec tools/sprite-forge/specs/CAST.json --ref /tmp/ref-CAST.json --grade
python -I tools/sprite-forge/fpspell.py --spec tools/sprite-forge/specs/CAST.json --out public/art/cast
```

The running arms have no reference: their stride is written, then rendered and dressed in every armour set:

```
python -I tools/sprite-forge/fprun.py
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/RUN.json --out public/art/run --samples 128
python -I tools/sprite-forge/fparmour.py --spec tools/sprite-forge/specs/RUN.json --out public/art/run --samples 128 \
  --materials Leather,Chain,Iron,Steel,Silver,Elven,Dwarven,Mithril,Adamantium,Ebony,Orcish,Daedric
```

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
python -I tools/sprite-forge/fparmour.py --out public/art/studio/forge/WEAPON10
python -I tools/sprite-forge/fplayers.py --out public/art/studio/forge/WEAPON02/layers
python -I tools/sprite-forge/fpwarhammers.py --out public/art/studio/forge/WEAPON07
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
frames. Departure:
DFU has no art of its own between the mods' frames and the classic ones.

## Code and tests

- `tools/sprite-forge/` - `fpforge.py`, `fpfit.py`, `fprefine.py`, `fpcolour.py`, `fpspell.py`, `fprun.py`,
  `fpmodel.py`, `fparm.py`, `fphand.py`, `fpstage.py`, `fpmetals.py` and `blades.py` (each metal's blade),
  `fparmour.py` (each armour set's gauntlets and boots), `fpdagger.py` (the dagger and the arm that holds it),
  `fpdaggers.py` (each metal's dagger), `fplayers.py` (the dagger's hand and dagger layers), `fpwarhammer.py` (the
  warhammer), `fpwarhammers.py` (each metal's warhammer), and the
  tables beside `specs/WEAPON02.json`, `specs/WEAPON04.json`, `specs/WEAPON07.json`, `specs/WEAPON10.json`,
  `specs/CLIMB.json`,
  `specs/CAST.json` and `specs/RUN.json` (keys among them); `reference.mjs` reads a CIF archive, a spec's pictures, and
  a casting spec's archives
- `public/art/studio/forge/WEAPON02/`, `public/art/studio/forge/WEAPON04/`, `public/art/studio/forge/WEAPON07/`,
  `public/art/studio/forge/WEAPON10/` - the
  frames; `public/art/studio/forge/WEAPON02/layers/` - the dagger's layers; `public/art/climb/` - the climbing arms';
  `public/art/run/` - the running arms'
- `src/combat/climbForge.js` - the climbing frames' catalogue, a frame by how open a hand is and its box;
  `src/combat/climbHands.js` - each hand's openness and the draw
- `src/combat/castForge.js` - the casting frames' catalogue, a record's layers; `src/combat/fpsSpellCasting.js`
  `loadCastForgeArt`, `drawSpellCastHands`; `src/combat/twoHands/spellHand.js` `drawSpellHand`
- `src/combat/forgeFrames.js` - the snap and the ask; `src/combat/fpsWeapon.js` `loadFpsWeaponArt`;
  `src/systems/studioArt/studioArt.js` `forgeCifFile`, `forgeWeaponPicture`; `scripts/studioArtIndex.mjs` (the listing)
- `test/combat/forge_firstperson.test.js` - each spec against the game's table and screen places, each folder (grey
  only where metal is drawn), the mirrors, the listing, the snap, the ask, the poses and tables in bounds, the
  reference kept out of the repo, and (ARENA2) the canvases against each archive and each weapon worn and dyed;
  `tools/mutants/fpforge.json`
- `test/combat/forge_metals.test.js` - each metal's own frames, the studio serving a metal its own or the shared one, and
  (ARENA2) the first-person weapon asking for its metal
- `src/combat/fistArmour.js` - the sets the fists and kicks wear, a record's set;
  `test/combat/fist_armour.test.js` - each set's frames in its own colours, the worn pieces read, a record's set, the
  listing and the ask, and (ARENA2) the fists asking each record its piece's set, undyed
- `src/combat/handLayers.js` - the dagger's layers asked, dyed apart and laid nearest first;
  `test/combat/hand_layers.test.js` - the names, the laying, the loader's asks and dyes, every frame's layers, and
  (ARENA2) a dagger in daedric gauntlets
- `test/combat/climbforge.test.js` - the climbing frames against their catalogue and spec, each hand's openness through
  holds and moves, and the draw wearing them with the paintings standing in
- `test/combat/castforge.test.js` - the casting frames against their catalogue and spec, the loader taking them all or
  none, and both draws wearing their layers
- `src/combat/runForge.js` - the running arms' catalogue, a hand's frame and box in the stride, the loader;
  `test/combat/runforge.test.js` - the stride against its spec and the fists' tables, every set's frames, the loader
  taking a set whole or the glove's, and the running hands drawing them mirrored; `tools/mutants/runforge.json`

## Open

- WEAPON02.CIF, WEAPON04.CIF, WEAPON07.CIF and WEAPON10.CIF are forged. The staff, mace, flail, battleaxe, bow and
  claws (WEAPON01, 05, 06, 08, 09 and 11) need weapons and specs of their own.
- The warhammer's outlines overlap Daggerfall's by 0.82 a frame and the metal by 0.80, 0.8 or better in 10 of its 21
  fitted frames; the idle, the strike down left's first three and the strike up's first two are closest (0.83 to 0.95).
  The strike down's middle frames and the strike left's last are lowest (0.68 to 0.73). A turn left free fits better
  with the striking face where Daggerfall's slanted end is, so Daggerfall's slanted end is likely bulkier than the
  model's. The spike's lit face shows in Daggerfall's frames and rarely in the forge's.
- The dagger's blade overlaps Daggerfall's blade by 0.79 a frame, 0.8 to 1 in 15 of its 21 fitted frames; the strike
  down's first three are lowest (0.31 to 0.68, the dagger close to the eye). In the second, the forearm is keyed to come
  in from the lower right, as Daggerfall's does: the outline gains far more than the blade gives. The outlines overlap
  by 0.77. The blade's brightness is off by 34 of 255 a texel where both draw metal. Most of the outline's gap is the
  arm: Daggerfall's dagger hand wears a long, bulky gauntlet, and the forge's wears the punches' arm, as every picture
  does. The fist's turn is keyed toward Daggerfall's, its curled fingers to the eye (`specs/WEAPON02-keys.json`), and
  the dagger's own look settles it.
- The metals' daggers are designed, not fitted: Daggerfall dyes one dagger, so only steel's is one for one with its
  frames. Each is held as Daggerfall's is, at its poses.
- Only the dagger is drawn in layers. The long blade's frames show no hand, and the other weapons are not forged yet.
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
- The casting hands take Daggerfall's place, not its claw: they overlap its outline by 0.68 a record. Left to itself
  the fitter closes the hand to a mitten and stands the forearm upright, so the hand and the elbow are held.
  Daggerfall's glove runs to the screen's foot; ours is the climbing hands' short one, so every hand wears one arm.
- The elements' light follows Daggerfall's run by eye; only its colours are read from the archives. Armour is a garment
  more for the casting hands too (`loadCastForgeArt` takes an outfit), but nothing worn passes one yet.
- The climbing hands wear one outfit, the linen sleeve and the leather glove. Armour is a garment more (`fparm.py`
  `GARMENTS`), and their `wear` takes it, but nothing worn calls it yet.
- The armour sets' frames are not fitted to a reference: Daggerfall's fists wear no armour. They take the fists' fitted
  poses and lights as they are. A plate gauntlet's palm is leather, which shows on its open side.
- The running arms are posed by hand, not fitted: Daggerfall has none. Only bare hands run; a weapon in hand is held
  as it was, and the Morrowind arms pump their own.
- The enchanted files (WEAPO1xx.CIF) are not forged.
- An artist's drawn first-person frame has no studio door.
