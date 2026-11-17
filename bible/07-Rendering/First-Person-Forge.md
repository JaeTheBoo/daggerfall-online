# First-Person Forge

The first-person forge makes the game's own first-person weapon frames. It renders a weapon of its own in Blender, seen
by the player's eye, into every record and frame of a Daggerfall first-person archive (`WEAPON*.CIF`), at each
record's own size. The game wears those frames in place of Daggerfall's, dyed by metal as the classic frames are.
WEAPON01.CIF, WEAPON02.CIF, WEAPON04.CIF, WEAPON05.CIF, WEAPON06.CIF, WEAPON07.CIF, WEAPON08.CIF, WEAPON09.CIF and
WEAPON10.CIF are forged: the staff's swings, the dagger in its gauntleted fist, the sword every sword swings, from the
tanto to the dai-katana, its hilt and fist in sight, the mace, the flail, the warhammer, the battleaxe, the bow's shot, and the bare-handed
fighter's punches and kicks. So are the climbing arms, opening and closing on the wall, the held map, our hands holding
the travel map's sheet, and the life skills' seven tools in the hand.

It is the sprite forge's workflow (`07-Rendering/Sprite-Forge.md`) turned on the first-person view.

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
  hollow. The result is written as the record's key, its joints held, so the archive's fits keep it. A frame of a
  record of several (`--frame`) has its pose alone refined so: its light and shape are its record's, shared by its
  frames.
- **A frame's own exposure.** A frame swung up to the lamp would whiten in the archive's exposure: its sheen clips, and
  no grade brings clipped light back. So a frame may have its own exposure (`<spec>-light.json` `records`, keyed
  `<record>:<frame>`; `fpfit.py --expose 6:0`): stepped down from its record's until under a hundredth of the texels it
  draws are white. Its lamp and sun stay its record's. The mace's nearest strike up is exposed so.
- **The archive's light by its renders.** The fitter's light has no sheen and no texture, so the archive's light may
  be refined by renders too (`fprefine.py --archive 1:1,2:3,...`): the lamp, the sun, the ambient and the exposure,
  over a spread of frames, each scored on where its light and dark fall against Daggerfall's frame. The battleaxe's
  is so: its lamp before the eye, near the axe.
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
- **The hands in armour.** `tools/sprite-forge/fparmset.py` renders the casting hands and the climbing hands again in
  each armour set's gauntlets, as the fists wear them (`fparmour.py`): the set's outfit and plate on the same arm, at
  the same poses, light and grade, plate and mail onto the metal band. A set's sleeve, glove and plate are one layer,
  as the held hands are. An element's light is the bare hand's: drawn round the glove, it may cross a plate's edge by
  a texel.
- **The held map.** `specs/HELDMAP.json` forges the enhanced travel map's picture (`10-UI/Held-Map-Arc.md`), fitted to
  Mac's painting (`public/art/held-map.png`): a parchment sheet held up before the eye in both hands
  (`tools/sprite-forge/fpheld.py`). The hands are ours: the climbing and casting hands' own arm, its leather glove
  over its linen sleeve, at the size they were fitted to and in their colours (`HANDS`, never fitted here). The
  painting sets only the sheet, where the hands hold it and how they grip it.
- **The held map's grip.** Each hand pinches the sheet's side: the edge lies in the crook between the thumb and the
  index, the palm toward the sheet's middle. The wrist stands on the sheet's plane, so the fingers lie behind the paper
  and only the thumb comes in front, turned in across its face; the hand's outer side shows beside the edge. The left
  arm's wrist, its forearm's lean, reach and turn, and the hand's joints are fitted (`PLACE`, `fphand.JOINTS`). The
  right arm is the left mirrored: the painting holds the sheet alike in both hands. The sheet stays square to the eye:
  its key holds its turn.
- **The held map's sheet.** Paper, not a slab: a plane cut ragged at its edge, curled a little toward the eye at its
  sides and shaped as a kept map is. Two folds cross it off its middle and aslant, one a valley and one a ridge, each
  a broad tent and a sharp crease (`FOLDS`). Long crinkles run across it each its own way, short wrinkles fan in from
  each pinch (`GRIP_WRINKLES`), and one corner is dog-eared (`DOG_EAR`). Its parchment is cream, stained and grained,
  grimed along the creases where worn, and burnt dark along its edge (`fpheld.py` `parchment`). It is graded onto the
  painting's paper; the hands keep the climbing hands' grade (`fpforge.py` `load`).
- **No hand through the paper.** A pinch holds the sheet in the hand's crook: the thumb before it, the fingers behind.
  So the fit pays for every thumb point over the sheet's face that lies behind it, and every finger point before it
  (`fpheld.py` `through`, `penalty`; `fpfit.py` takes a weapon's own `penalty`). A frame of the hold that passes
  through the paper is never rendered.
- **The held map's hold.** The hands rest, and now and then one of them stirs (`hold`, `HOLD_CLIPS`, `STIR`): the left
  thumb shifts on the paper while its fingers re-grip behind it, or the right thumb slides a little along the paper
  while its fingers shift. A stir is a few degrees, easing out from rest and back. Only the hands' joints move: the
  arms and the sheet stay where they were fitted, and the right hand takes its own joints (`scene`'s `right`).
- **The painting, read.** `reference.mjs` reads the painting at its own grid, a texel a 6-pixel block (`grid`), each
  texel glove or parchment (`classes`, `tools/sprite-forge/heldClasses.mjs`): a glove is dark, dull and reaches the
  picture's foot, where the burnt rim is as dark but saturated. The canvas ends at the painting's lowest drawn row
  (`foot`), so our arms run on past where it cuts them. The fitter reads our whole arm as the painting's glove
  (`fpheld.py` `READ`), since that glove runs where our sleeve does.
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
  never reads it as metal. The game reads the same table (`src/combat/castLight.js`), so a cast seen in third person
  is drawn in these colours too: the dressed body's spark (`07-Rendering/Sprite-Forge.md`) and the worn-armour body's
  orb (`04-Characters/Layered-Gearing.md`).
- **The weapon.** `tools/sprite-forge/fpmodel.py` makes each weapon from numbers in its own space: its root at the
  origin, its axis up. Tubes are lofts of rings; a hand and a foot are blended blobs, made once in Blender. The same
  mesh goes to the renderer (`build`) and to the fitter (`triangles`), so what is fitted is what is drawn. Its sizes are
  `<spec>-shape.json`.
- **Parts.** A weapon may have parts: a spec record names the `part` it shows, and each part has its own root, length
  and proportions.
- **The staff.** WEAPON01.CIF is a round wooden pole tapering a little to a short metal cap, flat on top, its rim
  rounded (`fpmodel.py` `_staff`). Only the pole shows: Daggerfall draws no hand on it. Its wood is grained in long
  streaks, bright grain against dark heartwood, with dull red patches and dark flecks (`_staff_wood`); the cap is the
  metal band, grey for the dye. The pole reaches 0.9 m from the hands to the cap. The thrust (record 6) slides it
  through the leading hand, so that record reaches 0.6 m (its own shape): longer, the pole tapers to a point where
  Daggerfall's stays nearly as thick to its cap. Record 4 is record 3 mirrored; record 5 is drawn apart from record 2.
- **Each metal's staff.** `tools/sprite-forge/staffs.py` makes each metal's staff, which the sprite forge's bodies
  carry 1.6 times as big. It speaks its metal's warhammer's and long blade's language. Its pole is dressed as that
  warhammer's haft is, from the head down past the first-person root (`REACH`), by the warhammer's own work
  (`fpwarhammers.py` `_dressed`, `_wrapped`, `_leafed`, `_sheathed`, `_engraved`, `_bound`). Its head is the metal's
  motif, small enough that the fitted poses hold it. The fits turn the pole to any roll, so each head stands round its
  pole, three or more of each piece. The swings look up the pole from below, so a head reads by its breadth: its
  wings, claws and wheels spread out. `tools/sprite-forge/fpstaffs.py` renders WEAPON01's frames once a metal
  (`_Iron`), steel's too.
- **The staff makes.** Iron: a forged block and blunt point on a nailed socket, square bands down the pole. Steel: a
  squared block under a spike, each side a framed panel round a boss; straps, three rings and a studded cord. Silver:
  a ringed orb on beaded scrolls under a spike, wrapped navy and wound in wire. Elven: three feathered wings cupping
  an orb, wrapped copper in a gold lattice. Dwarven: a stepped block in a toothed wheel, sheathed and studded.
  Mithril: two crossed crescents round a blue orb, on wood. Adamantium: a dark shard in a gold-crowned band, on a
  pale sheath. Ebony: a crown of black shards edged in silver, on a black sheath. Orcish: three horns and hooked claws
  over a fur ruff, bound in braided leather. Daedric: four claws round a glowing core under a toothed spike, on a
  black sheath.
- **The staff's colours.** A staff wears its warhammer's materials and grades (`fpwarhammers.py` `palette`,
  `own_grade`). Elven's, dwarven's, adamantium's and daedric's metal is in the forge's own colours; the rest is grey
  for the dye. Iron's, steel's and mithril's metal is graded share for share onto a spread of the band of its own
  (`fpstaffs.py` `GREY`): Daggerfall's cap's grade holds all but its glints near black. The staff's light is brighter
  than the warhammer's, so its grip is not lifted (`GRIP_LIFT`) and its core glows twice as strong (`CORE_LIFT`).
  Ebony's shards are edged in its long blade's satin silver (`ACCENT`).
- **The steel staff.** Daggerfall's steel staff is a plain pole under a flat cap. Ours is a smith's dressed work, as
  the steel warhammer is. Daggerfall's staff stays the frames a staff with no metal of its own falls back to.
- **The sword.** `tools/sprite-forge/fpsword.py` puts the sword characters wear in the world (`gear.py`
  `build_sword`) in the right fist: its metal's hilt (`metals.py`, read as arrays by `hilt_arrays`) and its whole
  blade (`blades.py`), fins and inlay too. The fist is the dagger's arm, closed round the grip (`fpdagger.py` `grip`).
  Its index sits just under the guard (`guard_under`, `GAP`), under whatever of the hilt stands proud of the wrap
  straight over it, so a quillon may hang beside the knuckles. The forearm turns at the wrist (`lean`, `swing`). The
  blade is flat and double-edged, each face its own strip, so each takes the lamp's light as Daggerfall's faces do.
- **The owner's swords in the fist.** A metal the owner modelled draws the owner's sword whole (`gear.py`
  `owner_arrays`; the orcish ones, `Sprite-Forge.md`), its guard's underside just over the fist. It is turned half round
  its grip (`fpsword.py` `OWNER_TURN`), so its barbed edge lies on the side the fingers close toward. Its blade is the
  forged blade's grey for the dye; its fittings, grip and cord keep their own colours. A metal's short sword is a make
  of its own (`OrcishShort`, `owner`), the one a Shortsword or a Wakazashi draws in the hand.
- **The sword's frames.** Its strikes are fitted to Diverse Weapons' longsword (`dwReference.mjs`, RealAKP's paintings,
  read from a folder of the mod's PNGs the tree does not carry), the guard in sight in the side ones. The right strikes
  are fitted, never flipped, so the hand stays a right hand. The idle is set by hand (`fpsword.py` `SET`), and the fit
  leaves it as it is: the sword raised and leaning out, its edge forward and a little of its flat in sight, the fingers
  closed round the grip in sight. Departures, named (the owner): Daggerfall's frames cut the blade off below the
  guard, its idle 60 x 86; the mod's idle shows the back of the hand and the sword's flat.
- **The sword's canvases.** Each record is fitted on the mod's canvas, where the mod's Weapon Widget preset draws it: at
  its own size on the screen's foot, a strike down's and a strike up's inner edge on the screen's middle (`placed`).
  Where the mod's painting runs into its canvas's edge, the sword goes on past it, as a classic frame's does. Its
  frames are cut to that canvas grown to all its pictures draw in the record (`drawn`, `fpgrow.py`), so nothing is cut
  short inside the screen, where the mod's own strike down is.
- **Grown canvases.** Daggerfall cut each frame to a box no larger than its painting, and a weapon fitted to that
  painting often runs on past the box: the battleaxe's blade, a hammer's head, a bow's tip. So every weapon file but
  the sword's is grown (`grown`): each record's pictures, every metal's, set's, left twin's and layer's, are cut to the
  rect they all draw in, round Daggerfall's box and on the screen's foot (`fpgrow.py`). Each PNG carries its place
  (`oFFs`) and where the box lies in it (`boXs`). The game lays the box out as it lays the classic frame, in the plain
  rig and the Weapon Widget, with their alignment, flip and lift, and draws the picture round it (`fpsWeapon.js`
  `fpsWeaponQuad`, `weaponWidget.js` `grown`). So no frame moves, and none is cut short. Departure, named (the
  owner): Daggerfall's frames end at their boxes.
- **Room past the screen.** The Weapon Widget moves a resting frame: its bob and look lower the idle and the bow's
  draw up to 16 pixels, and its inertia drags them sideways, up to 94 pixels on a fast turn (`weaponWidgetMotion.js`).
  So those records are rendered with room past the screen's top and sides (`fpforge.py` `ROOM`, `room_of`;
  `fpstage.py` `bleed`), and the weapon runs on into it, the sword's idle too. The camera widens and shifts, so the
  screen's pixels stay where they were, and the screen is rendered again alone and laid over (`Eye.screen`): Cycles
  seeds a pixel's noise by where it lies. There is no room below: the game never lifts a frame off the screen's foot.
- **The back of the hand.** A blade reads the same from either flat, so its outline cannot tell which side of the fist
  faces the eye. The fit costs a pose that turns the palm toward the eye (`facing`, `penalty`, `FACE`): the back of
  the hand is seen, as the eye sees its own hand on a sword, and as the mod's gauntlet is.
- **The sword's light.** The blade is lit by the long blade's lamp at the eye and graded as its blade
  (`WEAPON04-light.json`, `-grade.json` `blade`; `GRADED_AS`), grey, so the game dyes it. Each frame's blade is then
  graded onto the mod's frame's (`fpcolour.py --frames`). The hilt keeps its metal's own colours, polished as the
  dagger's hilt is (`first_person`), so no dye touches it. The knife and the sickle still borrow the archive's lamp.
- **Each metal's blade.** The sword's blade has a shape a metal (`tools/sprite-forge/blades.py` `LOOK`). Iron is broad
  with a short fuller; silver straight to a short sharp point, one channel down its middle; elven a straight gold
  leaf, a line inside each edge; dwarven broad, its rib raised and its edge notched square. Mithril is an arming
  sword, broad to a short point, a long fuller down its middle. Adamantium is broad and near parallel, a ridge down
  its middle, its point clipped from the back edge. Steel's is the fitted blade.
- **The Dunmer, Orsimer and Daedra.** Ebony is narrow at its root and swells past its middle, its point swept over,
  its flats in a darker metal inside bright bevels (`patina`). Orcish is narrow at its root, both edges stepping out
  twice in angled shoulders toward a long point (`steps`), straight in first person (see `bend`). Daedric's flats are
  black inside grey bevels, a dull red seam glowing between them (`veins`). Its front edge is sawn in teeth raked
  toward the hilt, and a long prong rises off its back toward the point (`spikes_tipward`).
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
- **A grown canvas.** A forge weapon may reach past Daggerfall's record where Daggerfall's is whole: each metal's staff
  head is broader than its plain pole. Such a record's spec has a `grow` (left, top, right), and its frames are cut to
  its canvas grown so (`fpforge.py` `cut`). The grown canvas keeps the record's foot and the side the game aligns it by,
  so it grows only leftward for a record aligned right, and evenly for a centred one. The game draws a record whose
  every frame comes grown at its own size, where the record stands (`src/combat/forgeFrames.js` `FORGE_GROWN`,
  `forgedRecord`). A record that holds a mod's frame keeps Daggerfall's size, so Daggerfall's frames stand beside it.
- **The grown records.** WEAPON01's idle grows 30 left and 28 up, its thrust 17 left and 22 up, its strikes 16 to 26
  away from their aligned side. The battleaxe's idle (WEAPON08) grows to the screen's top, its strike up 39. The
  warhammer's idle, strikes left and right and strike up (WEAPON07) grow 21 to 25 up. The flail's strikes left and
  right (WEAPON06) grow 12 up, and its swing canvas is 146 wide, so its far left frame holds the ball.
- **The life skills' tools.** `tools/sprite-forge/lifetools.py` makes the Wood-Axe, the Pick-Axe, the Sickle, the
  Skinning Knife, the Spade, the Basket and the Fishing Rod, each low and faceted, its iron grey for the dye. Bars are
  forged octagons (`_prism`), each face its own facet: the axe's eye and poll, the pick's head and boss, the knife's
  bolster and scales. Blades are ground in bands, a flat, a bevel and an edge bevel, each taking the lamp apart; the
  axe's cheeks fall from a ridge, the sickle's edge is toothed, the spade carries a frog and a tread. The knife is
  pinned in brass, the rod's grip is bound in cord with a spool of line on its side, and the Basket holds its finds.
- **The tools' borrowed frames.** A tool an act drew as a weapon moves as that weapon did. The Wood-Axe takes the
  battleaxe's fitted poses and lights (WEAPON08's Idle and StrikeDownRight), a felling axe's head on the battleaxe's
  haft. The Pick-Axe is fitted to the warhammer's Idle and StrikeDown (`specs/PICKAXE.json`), poses, light and each
  frame's tones, as a block of a head on a haft (`hammer`); the pick is drawn in those poses, its arms past the block's
  ends. A pick's long arms would mislead the fit.
- **The keyed tools.** The Sickle and the Skinning Knife stand where the tanto's and the dagger's idles stood, keyed by
  hand in the long blade's light: a short broad knife cannot be fitted to Daggerfall's long dagger. The Sickle reaps
  (`Reap`), hooked round the stems and drawn back toward the hand; the knife cuts (`Cut`), edge down, slid along the
  body. The Spade, the Basket and the Fishing Rod have no Daggerfall frames; their poses are keyed in the battleaxe's
  light. The Basket is held well off and woven coarse, as plain as the other tools. The rod bends (`bend`); its frames
  carry no line, and its tip is its working point (below). The gathering hand (`specs/GATHER.json`) is the climbing
  arms' left arm, keyed reaching in from under the screen, open over a find, closed on it and carried to the Basket.
- **The tools' shading.** Each tool is graded on its own render (`fptools.py` `tones`): a material's brightness, or a
  wood's every channel, at the grade's shares over all the tool's frames, onto Daggerfall's tones for its like
  (`TONES`). Iron takes the battleaxe's or the warhammer's, a blade the long blade's steel, wood a haft's or the staff's,
  wicker the warhammer's haft. The Wood-Axe and the Pick-Axe take each frame's own metal tones from Daggerfall's same
  frame, so a frame lit dim or bright is as dim or bright as Daggerfall drew it. So shadows fall as deep and glints flare
  as bright as Daggerfall's, whatever light a keyed tool is drawn in.
- **The mace.** `tools/sprite-forge/maces.py` makes it: a wooden haft from the hand, a metal collar round its top, a
  round core over the collar, flat flanges standing round the core, and a short spike on top. Each flange is a plate cut
  to a polygon, as an axe's bit is (`axes.py` `plate`): its corners stand at set angles about its centre on the core,
  each one's distance fitted (`f_r0`...). So the fit finds the spur at a flange's foot, the step up its edge and the
  wide corner at its top. The flanges are alike, set evenly round the core (`flanges`), each with its own facets'
  stray.
- **The mace's metal.** The flanges, the collar and the spike are smooth iron, faintly grained: a frame's own grade
  spreads a flat face's light wide, and a coarse grain would break into noise. The core is cast: its grain is finer
  than a pixel, so it sparkles as Daggerfall's does. Both are graded as one metal (`fpcolour.py` `SHARED`), so the core
  keeps its own light against the flanges'. The haft's wood is darker than the axe's, its grain finer and streaked
  harder, as Daggerfall's is where it passes the eye.
- **The mace's records.** Daggerfall lights the mace from beyond its head: the head falls dark but for the flanges'
  feet and the collar, nearest the lamp. Its idle is lit apart, refined by its renders with its own head's proportions
  (`f_scale`, `f_tall`, `core_r`), and graded apart. The strike up's first frame holds the head close, from below: its
  key holds that reading (`WEAPON05-keys.json`), its pose is refined by its renders and it has its own exposure. Every
  frame's metal is graded apart.
- **The metals' frames.** `tools/sprite-forge/fpmetals.py` renders WEAPON08's frames once for each other metal, at the
  same poses, lights and grade, with that metal's axe in hand (`--weapon battleaxe`); WEAPON05's maces are
  `fpmaces.py`'s and WEAPON06's flails `fpflails.py`'s (below). The sword's metals are layers, over the hand in any
  gauntlets (`fplayers.py --weapon sword`, below). A daedric vein's
  glow is a material of its own, never grey, so it keeps its colour. Its strength is set against each render's
  exposure, a record's or a frame's own, so it is one colour in every frame.
- **A metal's own way.** A fuller may be cut in a darker metal of its own (`blades.py` `groove`), so it reads facing
  the lamp: classed and graded as the blade, in each record's and frame's own grade too (`fpforge.py` `GRADE_AS`), so
  the dye takes it. A metal may light a record on its own and cap its grade (`fpmetals.py` `OWN`), the sword's blade
  and groove alone, never its hand. Silver's dye makes the top grey a pale yellow,
  so a broad lit face would flatten into one yellow patch; silver is graded to the white below it.
- **A metal's own colours.** A metal may draw its sword's blade in a ramp of its own, by brightness (`OWN` `colours`
  and `at`). It is never grey, so Daggerfall's dye never touches it. Elven is its armour's gold (`ELVEN_GOLD`).
  Dwarven is a dull olive brass on the palette's own colours (`DWARVEN_BRASS`), not Daggerfall's lemon. The grade
  clips about a fifth of the blade to its top, so dwarven's top is a dull brass, not a pale glint. Adamantium wears
  its armour's polished steel (`ADAMANTIUM_STEEL`), met evenly up to a pale steel at that top (`ADAMANTIUM_AT`).
  Daedric wears its armour's black (`DAEDRIC_BLACK`), its seam the armour's dull deep red (`glow`), not the orange
  the other daedric weapons glow.
- **A whole sword's bend.** A blade may curve harder on the third-person sword than in first person (`bend`, past
  `curve`). The first-person sword is the whole one, fins and inlay, but its blade near straight (`blades.py`
  `long_blade` `bend`): a hard bend up close shortens a swing's reach and turns the point toward the eye, so it reads
  blunt. Orcish's scimitar is straight up close.
- **A metal's own dye.** Mithril keeps its dye, as its armour does. That dye is blue only over the band's top half,
  black below, so its blade's grey is lifted onto the blues (`lift`). Only its deepest shade is near black.
- **Each metal's axe.** `tools/sprite-forge/axes.py` gives each metal an axe of its own, in the language of its
  warhammer and its long sword (`LOOK`, `MAKES`). Each head stands where the fitted bits stand and reaches about as
  far, so the fitted swings still hold it. A make brings its socket, its top, its back bit and its haft's dressing,
  which is its warhammer's (`fpwarhammers.py`, read through `axes.py` `_dressing`). Iron is a bearded crescent on a
  squared socket, a long beak behind, riveted langets down a haft wound in crossed thongs. Departure: DFU draws one
  axe for every metal, dyed by the metal (`FPSWeapon.GetWeaponTexture2D`).
- **The steel axe.** Daggerfall's fitted axe, undyed, as DFU draws steel's (`FPSWeapon.GetWeaponTexture2D`). The steel
  sword is the fitted blade under its squared hilt. So steel's axe is the fitted head. In third person its haft is
  wrapped in a strip and its butt collared, as that hilt is. A make in the steel warhammer's dressed work would be the
  hammer's sibling, not the sword's. Steel wears the frames every metal shares.
- **The plainer axes.** Silver is a deep half-moon on a slim neck, a channel inside its edge and a bead on each tip. A
  short horn curls up behind to a bead. Its slim socket is ringed in beads under an orb and a slender spike, over an
  engraved sleeve and a navy wrap wound in wire. Mithril is a thin crescent on a slim neck, its tips horned, a long
  fuller down it. A long square pick stands behind. Its slim socket is banded blue under an orb and a tall spike, on a
  plain haft under a blue-banded sleeve.
- **The cultures' axes.** Elven is a gold wing of a crescent, its horn swept up and its back stepped in feathers, a
  line inside its edge. A feathered wing sweeps up behind and a leaf stands on top, over a leafed sleeve and a copper
  wrap latticed in gold. Dwarven is a straight-edged bit flaring from a squared block socket, square notches in its
  top and foot. A raised frame runs inside its edge, with bolts by the socket and a ribbed drum behind. A stepped cap
  tops it, over a studded sheath. Adamantium is a broad slab, its top corner clipped, gold rivets down its ridge. A
  dark shard stands behind and one on top. Its socket is crowned in gold at both ends, over a pale sheath banded in
  gold and set with dark stones.
- **The rarer axes.** Ebony is narrow at its root and swells, its horn swept over toward the haft, a barb on its
  beard. Its flats are black inside bright bevels. A long edged blade curves up behind. Its six-sided socket has a
  spiralled boss each side and a fin of glass on top, over an engraved sleeve and a sheath, all black. Orcish steps
  out in angled shoulders, its beard hooked into a claw, rivets by the socket. A heavy hook curls forward behind and a
  thick tooth stands on top, over a ridged sleeve, a tuft of fur and braided leather.
- **The daedric axe.** Horned at both tips, its edge sawn in teeth raked toward the hand. Its flats are black inside
  grey bevels, a dull red seam between, as its sword's are. A long spike sweeps up behind, toothed along its top. A
  glowing slit marks each side of its black socket, under a spike leaning back, over a black sheath banded and
  studded.
- **An axe's own shapes.** A fan from the socket cannot hook a beard back toward the haft. So a bit may be a band
  from its back to its edge (`b_back`, `b_edge`), the back bit too (`k_back`, `k_edge`). A back bit may also be a beak
  (`beak`) or a piece of the make's own (`k_own`). A band kept as drawn (`b_res` 0) keeps its corners sharp: a
  feather's step, a notch, a tooth. A bit's flats may be a darker metal inside its bevels (`patina`). A channel may run
  inside its edge (`line`), and a seam may glow (`veins`).
- **An axe's haft.** A socket may be squared (`sock_square`), a haft wound in thongs (`wrap`, `haft_wrap`, graded as
  the haft). A dressing is made on the fitted haft and slid to a record's own, so the strike up keeps every vertex.
  Every axe's haft is capped at a lit brown (`HAFT_TOP`). The strike down's first frame is lit lower, so a haft by the
  eye is never one orange bar.
- **The axes' colours.** Each axe takes its long sword's colours (`fpmetals.py` `OWN`). Elven's gold, dwarven's brass,
  adamantium's steel and daedric's black are graded in the forge's own colours, so no dye touches them. Silver,
  mithril, ebony, orcish and iron stay grey for the dye: silver capped and mithril lifted, as their swords are.
  Daggerfall's axe grade holds most of the head at the band's floor. So the axe meets its sword's colours higher up the
  ramp (`AXE_AT`): at the sword's places, its gold would be brown and its steel black. The darker metal is graded as
  the head at about half its light (`AXE_FLATS`). Fittings are matte in the metal's own colours.
- **The dark axes.** Daggerfall's axe grade lays the darker half of a head's light on one step, which ebony and
  daedric show as flat black. So their heads are graded on a smooth ramp instead (`AXE_SPREAD`), each shade the lamp
  gives a step of its own: a departure from Daggerfall's axe, kept to these two. Their flats are a worked dark metal
  with the head's sheen and dents (`AXE_GROOVE`), graded at two thirds of its light. Their sheaths' black is lifted so
  their work shows (`AXE_GRIP_LIFT`). Daedric's axe steps its armour black evenly up to the armour's warm grey
  (`DAEDRIC_AXE`).
- **Each metal's flail.** `tools/sprite-forge/fpflails.py` renders each metal's own flail, steel's too. Daggerfall's
  fitted flail stays the frames every metal falls back to. Each make is `flails.py`'s (`MAKES`), in the language that
  metal's warhammer speaks. Its head stands in the ball's place at about the fitted ball's size, so the fitted swings
  and the idle's swing still hold it. Its handle is dressed as that warhammer's haft is: `fpwarhammers.py`'s dressings
  read the handle as a haft whose head stands on the ferrule (`flails._haft`). Each metal's links are its own
  (`LOOK`). The head, the ferrule and the sleeves take the warhammer's surface and grade (`fpflails.palette`,
  `own_grade`). `fpmetals.py --weapon flail` still renders a make, in the fitted flail's grey iron and wood
  (`flails.materials`).
- **The steel flail.** A smith's dressed work, where Daggerfall's flail is a plain spiked ball. DFU shows steel the
  file's own frames undyed (`FPSWeapon.GetWeaponTexture2D`). Three bands gird the ball, one about its middle and two
  over its far end, framing eight panels. Each panel holds a boss and a spike, a boss stands where the bands cross,
  and a beak stands on the far end. A chamfered ferrule stands over straps nailed down the handle. Three rings stand
  close together below them, and a studded cord is wound below those.
- **The iron flail.** Forged rough: a lumpy ball girt by a square band, a dozen heavy four-sided spikes and one on its
  far end. Its metal is dented as coarsely as the iron warhammer's. A socket flares into the ferrule, nailed through
  its straps, and square bands run down a darker handle (`fpflails.py` `WOOD`).
- **The other makes.** Silver's is a round ball ringed about its middle and beaded all round the ring, with two crowns
  of slender spikes and a tall one on top. Its handle is wrapped navy under an engraved sleeve. Elven's is a gold ball
  in six feathered fins swept up round it, with a needle on top. Its handle is wrapped in copper under a gold lattice
  and a leafed sleeve. Dwarven's is a bronze drum, rimmed and ribbed, with a toothed band about its middle and a
  stepped knob on its end. Its handle is sheathed and studded. Mithril's is a small ball banded blue, with six long
  square picks and a tall spike over a blue orb. It stands on a plain handle under a ferrule banded blue.
- **The rarer makes.** Adamantium's is a dark crystal shard held in a gold-crowned band. Its chain and handle are pale
  steel, the handle banded gold and set with dark stones. Ebony's is a faceted black core broken out in long glass
  shards. Its handle is sheathed black under an engraved sleeve. Orcish's is a lumpy ball in a riveted band, with two
  crowns of hooked claws and a hook curling over it. Its handle is bound in braided leather under a ridged sleeve and
  a tuft of fur. Daedric's is a cage of six black claws round a glowing core, a barb on each and a toothed spike
  rising through them. Its handle is sheathed black, banded and studded.
- **A flail's colours.** As the warhammers' are: elven's, dwarven's, adamantium's and daedric's metal is graded in the
  forge's own colours, so no dye touches it. Silver's, ebony's and orcish's stay grey for the dye, graded as their
  armour is. Silver's wrap is on the navy and orcish's leather is graded as its armour's. Iron's, steel's and
  mithril's head and sleeves are graded as the fitted flail's iron, frame by frame. The chain is graded as the head.
  Daedric's core is its armour's seam, its light set against each render's exposure (`CORE_LIGHT`), so it burns the
  warhammer's deep red under the flail's dimmer lamp.
- **Each metal's mace.** `tools/sprite-forge/fpmaces.py` gives each metal its own mace, steel too, in the language of
  its warhammer and its long blade: the head's make, its collar and the dressing on its haft. Each head fills the
  fitted flanges' box (`maces.py` `box`), so the fitted swings hold it and the idle keeps its own proportions. Its
  flanges are plates cut to the metal's motif (`axes.py` `plate`); its sleeves, wraps and cords are its warhammer's
  (`fpwarhammers.py`). Daggerfall's mace is the frames every metal falls back to. DFU draws that one mace for steel,
  undyed (`FPSWeapon.GetWeaponTexture2D`); ours gives steel its own dressed make, as its warhammer has.
- **The plainer maces.** Iron has four thick, blunt flanges, each forged a little unlike the next, under a four-sided
  spike; a nailed socket and square bands run down its dark haft. Steel has six squared flanges, each with a beak at
  its top and a boss on each face, ringed above and below, under a squared cap; straps, three rings and a studded
  cord dress its haft. Silver has eight slim flanges, scrolled at their tops, round a ringed ball under a slender
  spike; an engraved sleeve and a navy wrap dress its haft. Mithril has six thin crescents, a blue band and a tall
  spike; its collar is banded blue.
- **The cultures' maces.** Elven has six gold wings swept up past the head, stepped in feathers, and a leaf on top;
  its haft is wrapped in copper and latticed in gold. Dwarven is a bronze drum: four thick blocks, each bolted, a broad
  rim round their necks at each end, and a stepped cap, on a sheathed and studded haft. Adamantium is a dark crystal
  with shards standing out round it, in a gold-crowned band, on a pale haft set with dark stones. Ebony has seven
  black blades sweeping up to points, barbed low, in bright bevels, on a haft sheathed black. Orcish has five heavy
  claws hooking down over a fur ruff, and braided leather down its haft. Daedric is a cage of five black claws round a
  glowing core, a toothed spike on top.
- **The maces' colours.** As the warhammers': elven's, dwarven's, adamantium's and daedric's metal is graded in the
  forge's own colours, never grey, so no dye touches it; silver's, ebony's and orcish's stay grey for the dye, graded
  as their armour is (`fpmaces.py` `own_grade`). Iron's, steel's and mithril's take the fitted mace's grade, frame by
  frame, their sleeves graded as the head is. Every head keeps the fitted mace's smooth iron: the warhammer's hammered
  metal broke into blotches on a flange's broad faces. Ebony's bevels are graded to the top of the band, its dye's
  palest grey. Daedric's core is its armour's seam red, lit against each render's exposure (`GLOW_LIGHT`), so it is one
  deep red in every frame. Orcish's leather is held darker than its warhammer's (`GRIP_GRADE`).
- **The bow.** `tools/sprite-forge/fpbow.py` makes WEAPON09.CIF's one record, the shot, as one jointed part: the bow,
  its string, an arrow and both arms. Its root is the grip's middle, its axis up the upper limb. Each limb bends as an
  arc, so the string keeps its length; drawn, they bend further until the string reaches the nock. The grip's round
  wrap is metal, mottled as Daggerfall's is, bound by a rounded collar at each end; so is the arrow's point. The
  arrow's three vanes stand 2 cm tall along its last 10 cm, turned about the shaft so their green lies where
  Daggerfall's does (`VANE`, `VANE_TURN`). An arm or
  the arrow taken away shrinks to a point, so every frame keeps the part's vertices.
- **The bow fist.** Each hand holds as a hand does (`fpbow.py`). The left fist closes on the grip (`grip`): the
  stave lies where the closed hand wraps most of its round, each finger closes until it touches it, and the thumb
  turns in over it. Nothing of the hand lies in the stave. The fist turns about the stave, and its forearm leans at
  the wrist. It is smaller than the drawing hand (`fist`), and sits low on the wrap (`fist_z`), as Daggerfall's
  compact fist is: the arrow rests at the wrap's foot, and the wrap stands bare above it to the collar.
- **The drawing hand.** The right hand pinches the arrow's nock (`nock_hold`): its index curls and its thumb closes
  until only the shaft lies between them. It turns about the arrow; its other fingers hook below. Drawn at half size
  about the nock (`draw_hand`), it is as big as Daggerfall's near hand, but its forearm keeps its own length
  (`FOREARM_TO`), so it runs off the screen's edge as Daggerfall's does.
- **One skin.** The bow's hands are each one surface (`fphand.py` `fused`): the palm, the thumb and the fingers are
  distance fields blended at each finger's root, meshed once, so no seam shows at a knuckle. Each vertex rides the
  piece it lies nearest; a knuckle bends across a wider band, and the palm's end over it follows it.
- **The arrow's rest.** The arrow lies on the bow hand, beside the stave, as low as it clears every part of the hand
  from its nock to its point (`rest_point`). The nock is level with it, so the drawing hand follows.
- **The string behind the hands.** Daggerfall draws its hands over the string. A string braced or drawn toward the
  eye would cross in front of the bow fist, so the forge sets the string back along the eye's lines of sight wherever
  it passes within a few pixels of a hand, until it lies past that hand (`fpbow.py` `behind_hands`). Each ring of the
  string keeps its place on the screen and its width there; elsewhere it keeps its own depth and its own light.
- **The bow's keys.** The outline cannot place a bow's arms, nor tell the back of a hand from its palm. So
  `tools/sprite-forge/fpbowkeys.py` solves each frame's pose from screen points read off Daggerfall's frames: the grip,
  the wrap's upper collar, the arrow's point and its nock (or, where the nock lies below the screen, a point on the
  shaft), the braced string, and the drawing hand's knuckles. The bow arm's elbow lies below the screen, and the
  drawing forearm leaves the view past its right edge. An arrow not yet loosed stays on the string; a loosed one
  starts both just off the bow and far down its flight. The keys hold the bow's turn and the drawing hand.
  `fpbowfit.py` refines the bow's place on Daggerfall's frames, its arrow's points weighing ten times its own.
- **The bow's colour.** The wrap's darkest share, as much as Daggerfall draws grey off the metal band, takes the
  archive's dark colours (`fpcolour.py` `SHADED`). The arrow's point is graded with the wrap, and the fletching takes
  the archive's green. A metal's make wears its warhammer's materials and grades (`fpbowlayers.py` `make_palette`,
  `own_grade`). Elven's gold, dwarven's bronze, adamantium's steels and daedric's black are never grey, so no dye
  touches them. Silver's, ebony's and orcish's stay grey for their dye, graded as their armour's plate is up close.
  Iron's, steel's and mithril's make is graded share for share onto a spread of the band (`spread`), their wrap and point
  as the archive's. Silver's wrap is navy, elven's copper, orcish's its armour's leather. Iron's wood is darker
  (`WOOD`), as its warhammer's haft is. Daedric's core and vein glow
  its armour's seam red, a light of their own (`fpbow.py` `_vein`).
- **Bow types.** Daggerfall draws one bow for both of its bows; the forge draws each its own.
  `tools/sprite-forge/fpbowtypes.py` renders a type's frames at the archive's poses with its own bow (`fpbow.py`
  `BOW_TYPES`): the short bow shorter and recurved. Its hands, draw and arrow are the long bow's, so both play one shot.
- **Each metal's bow.** `tools/sprite-forge/bows.py` gives each metal its own bow, steel's too, in the language of
  its warhammer (`fpwarhammers.py`). Its grip is dressed as that warhammer's haft is, by the warhammer's own work
  (`grip`), held near a collar's girth (`CAP`). Each limb carries the warhammer head's motif over its first 30 cm past
  the riser; the tips never reach the screen. Platings lie on the belly, which the eye meets. Wings, horns and claws
  stand off the edge its outline shows. A short bow's make runs up its shorter limb. DFU draws one bow for every
  metal, dyed (`FPSWeapon.GetWeaponTexture2D`). Daggerfall's plain bow (`look(None)`) stays the frames every metal
  falls back to.
- **The bow's slimness.** Every bow in first person is drawn slimmer than its fitted size, by the bow's shape
  (`specs/WEAPON09-shape.json`). The stave past the grip is `limb` of its width, and the wrap and collars `wrap`. A make
  keeps `swell` of its own stave's extra girth and of its sleeves' flare. Its grip work stays near `grip_cap` times the
  wrap. Whatever stands off the stave, a horn, a blade, a leaf or a stud, is `ornament` of its own size, so it keeps
  its proportion to the thinner stave.
- **The plainer bows.** Iron is a dark stave forged rough. A socket flares from the riser, nailed through a strap down
  each face, and square bands run up the limb. Steel is a smith's dressed work: a squared band at the riser, and a
  framed panel round a boss on each face. Its grip is strapped, ringed three times and wound in a studded cord. Silver's
  grip is wrapped navy and wound in silver wire. Its limb is ringed and beaded at the riser, a slender horn off its
  edge and a framed lozenge on each face. Mithril is wood under a sleeve banded blue, with a blue orb on each face and
  two thin crescents off its edge.
- **The cultures' bows.** Elven is faced in gold, its grip wrapped in copper under a gold lattice. A leaf stands on
  each face of its sleeve, and a wing of four feathers sweeps up off its edge. Dwarven is a square bronze limb on a
  sheathed, studded grip. A ribbed drum with a toothed rim stands at its riser, then a wheel, framed panels, rails and
  rivets. Adamantium is a pale sheath banded in gold. A dark crystal shard grips its riser in a gold-crowned band, and
  dark stones are set round the limb.
- **The rarer bows.** Ebony is black glass under an engraved sleeve wound in wire. A long blade edged in satin silver curves
  up off its edge, and a crest of shards runs on past it. Orcish is a heavy stave on a braided grip. A ridged, riveted
  sleeve ends in a ruff of fur, and three heavy claws hook back off its edge. Daedric is black, its grip sheathed and
  studded. A cage of claws bows round a glowing core at its riser. Its spine is serrated and horned, and a vein glows
  down its belly.
- **The bow's layers.** `tools/sprite-forge/fpbowlayers.py` renders WEAPON09 apart, so any bow plays under any
  gauntlets: each type in each metal alone (`_LongIron`), the hands unseen but still shading it, and the hands alone
  in the bare glove (`_Hands`) or a set's gauntlets (`_HandsDaedric`), cut where the bow lies nearer the eye. The hands hold Daggerfall's plain bow, whose grip, string and arrow every bow shares. Every
  set holds the bow as the bare hands do (`fpbow.py` `bare`): its grip, its pinch and the arrow's rest are found on the
  glove. The hands are one layer, so they draw every face as a whole frame does.
- **The bow's gauntlets.** A set dresses the bow's arms as it dresses the fists' (`fparmour.py`). The bow arm's
  forearm armour sits high, by the wrist (`GUARD`); a leather set's bracer is the archer's arm guard. The drawing arm
  wears none past its gauntlet's cuff, where its forearm runs back toward the eye; a leather set's keeps the glove.
- **The armour sets.** `tools/sprite-forge/fparmour.py` renders WEAPON10's frames once for each of the twelve armour
  sets, at the same poses, lights and grade, in the sets' close-up hand (`armour.py` `CLOSE_UP`). A plate gauntlet is
  a mail glove under plates: a lame over each finger's and the thumb's bones, three over the hand's back, a knuckle
  plate, a cuff and a vambrace (below). The plates bend with the fist. A plate
  kick is a greave over a poleyn, and a sabaton fitted to the boot's own foot, its toe the culture's. The culture shows
  in rivets, flutes, teeth, spikes, claws and a daedric seam's glow. Chain is a mail sleeve and glove over the leather
  boot and mail chausses; leather is the glove and sleeve with a laced bracer. Plate and mail are graded onto the metal
  band (`METAL_GRADE`).
- **The cuff.** A plate gauntlet's cuff closes on the vambrace under it, only its plate's thickness wider (`_cuff`).
  The vambrace sits close round the sleeve, its end by the elbow turned in onto it. Seen down the arm, as a held
  torch's or shield's is, an open end reads as a bell gaping round the arm. With no vambrace under it, the cuff closes
  on the sleeve itself.
- **Plate up close.** The plate is graded a frame at a time (`share`): each frame's own light share for share onto
  one spread, so a gauntlet shows its shade to its glints whether its lamp floods it or lights it from behind. A
  gauntlet rides a mail glove, so the gaps between its plates show mail. Iron's vambrace is stepped in lames
  (`stepped`) and strapped on with two buckled leather straps (`buckled`), its knuckles studded and its cuff ringed
  with rivets.
- **Steel up close.** Steel's plate is polished (`polish`): grey still, so the game's grade and dye work as before, but
  a horizon is reflected in each face over the lamp's highlight. Each face turns dark or bright with its slope, as a
  mirror's does, so it reads as steel and not as enamel. It is smooth as the guard's plate, with no straps or studs:
  a bar raised across the knuckles, its edges rolled bold so the light runs along them, and a few rivets round the
  cuff. Its own grade (`grade`) is darker in the shade and brighter in the glints than the plate's.
- **Silver up close.** Silver is polished too, and graded further down the band (`grade`): its ramp starts at a light
  blue-grey, so the plate's own grade left it near white. Its vambrace is blackened (`dark_vambrace`), as its third-person
  bracer is dark: a dark plate (`shade`) wholly off the band, in its own blue-blacks to a dull blue-grey at its glints,
  which no dye lifts (`fpforge.py` `shade`). Its fluted lines, bands and rivets stay silver over it, and its hand and
  cuff are polished silver.
- **Elven up close.** Elven is gold, as its sprite is (`armour.py` `ELVEN_GOLD`): its polished plate's light is graded
  share for share, then laid on the palette's warm golds (`fpforge.py` `colours`). It is never grey, so no dye touches
  it. Its rims, flutes and lines are the dark plate (`dark_trim`), and the mail under its plates is graded low on the
  same gold, so each rim draws a line between plates. A spiral boss sits on a dark disc on the vambrace's back and on
  the knee's cop (`spirals`). The kick's leggings are its dark red under-cloth on the palette's copper
  (`cloth_legs`, `ELVEN_COPPER`), as its sprite's thighs are.
- **Dwarven up close.** Dwarven is bronze, as its sprite is (`armour.py` `DWARVEN_BRONZE`), polished and graded share
  for share onto the palette's bronzes, so no dye touches it. Its rims and lines are the dark plate (`dark_trim`), and
  its mail sits low in the same bronze. Bold raised bands circle the vambrace and the greave (`bold_bands`), studs ride
  the knuckles and rivets run down the plates. The kick's leggings are its violet under-cloth, its hue kept
  (`cloth_legs`).
- **Mithril up close.** Mithril keeps Daggerfall's mithril dye, polished, its fluted vambrace's lines picked out. Its
  plate is graded onto the band's upper half (`grade`), where that ramp runs from slate to steel blue: the plate's own
  grade would lay its shade on the ramp's blacks, in dark blotches.
- **Daedric up close.** Daedric is blackened, as its sprite is (`armour.py` `DAEDRIC_BLACK`), never grey: its broad lit
  faces a dark warm grey, never pale. Its rims and lines are a plate of their own (`own_trim`), graded up into the warm
  greys, so they catch a pale light over the black as its sprite's do. Its seams are its sprite's dull deep red, dimly
  lit (`seam`), not a weapon's bright vein. Its fingertips are clawed, its knuckles and vambrace spiked, and the kick's
  leggings are its dark red under-cloth (`cloth_legs`).
- **Adamantium up close.** Adamantium is polished steel, as its sprite is (`armour.py` `ADAMANTIUM_STEEL`), never
  grey: a mirror's dark and bright faces, its plate down in the dark steels through half its light and up to the pale
  steels only at its glints. A smooth bar crosses its knuckles (`knuckles`), its edges are rolled, and the kick's
  leggings are its dark slate under-cloth (`cloth_legs`).
- **Ebony up close.** Ebony keeps Daggerfall's ebony dye, polished, its plate graded low on the ramp (`grade`), black
  through most of its light. Its rims and trim lines catch the ramp's dull grey, as the reference's silver edges do.
  Two blades sweep back off the vambrace's outer edge toward the elbow (`fins`), a ridge crosses its knuckles, and the
  kick's leggings are its dark under-cloth (`cloth_legs`).
- **Orcish up close.** Orcish keeps Daggerfall's orcish dye, held low on its ramp (`grade`) in its sprite's dark
  olive. Its vambrace is in stepped lames, riveted, its edges rolled, with studs over the knuckles, and the kick's
  leggings are its dark leather (`cloth_legs`).
- **Thieves up close.** The Thieves Guild's set wears the leather glove, its sleeve its dark under-leather
  (`leather_sleeve`, `cloth_legs`). Its bracer sits snug on the sleeve in the glove's leather, never flared open,
  strapped twice round in the boot's darker leather (`bracer`), so the straps keep their hue when snapped to the
  palette. The boot's leather has its own armour slot (`fparmour.py` `STRAP`), graded as that picture's boot, so a
  bracer keeps it in every picture with a hand, not only the fists.
- **Mages up close.** The Mages Guild's set wears a dark brown glove and boots, as its sprite does (`glove_leather`,
  `boot_leather`), graded onto the palette's dark browns so they never read as skin. Its sleeve and the kick's
  breeches are its teal cloth (`leather_sleeve`, `cloth_legs`), held light as its coat is. Its bracer sits snug on
  the sleeve in the glove's leather, laced three times round in cream (`bracer`, the `strap` grade).
- **Fighters up close.** The Fighters Guild's set is polished silver in its own steels (`FIGHTERS_STEEL`), lit high
  and never grey (`grade`). A bar crosses its knuckles, its edges are rolled, and the kick's leggings are its dark
  blue under-cloth (`cloth_legs`).
- **Knights up close.** The knightly orders' set is bright plate in its own steels (`KNIGHT_STEEL`), lit higher
  than the fighters' and never grey (`grade`). A ridge crosses its knuckles, and the kick's leggings are its dark blue
  under-cloth (`cloth_legs`).
- **Brotherhood up close.** The Dark Brotherhood's set wears a black leather glove, a black sleeve and black breeches
  (`leather_sleeve`, `cloth_legs`). Its bracer sits snug on the sleeve in crimson, banded black three times round
  (`bracer`). Its boots are crimson. Its own leathers (`glove_leather`, `boot_leather`) are graded on their own
  (`grade`): the glove onto the palette's near blacks, the crimson onto its dark reds, as in its sprite.
- **Mail up close.** Here a ring is many pixels, so mail is drawn in rings (`materials.py` `rings`), not the
  third-person lattice. Rows of rings 2 cm across (`fparmour.py` `RING`), about five pixels on the forearm, go round
  the part, each row half a ring along from the last. Each ring is thick wire round a small hole (`WIRE`), lit along
  its top, and stands in relief, so the lamp lays a glint along it. It is half metal, so its rings still show in shade.
  As many go round as the girth holds, so they stay round from forearm to wrist. The fists, the running arms and the
  bow's hands wear it. The fists and the running arms wear a dark leather strap, buckled snug round the glove's cuff
  (`chain_pieces`).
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
- **Each metal's dagger.** `tools/sprite-forge/fpdaggers.py` gives each metal its own, on Daggerfall's fitted dagger
  (`fpdagger.py`), whose shape still holds the hand. Each is its long sword's sibling at a dagger's size: its blade's
  shape (`BLADE_LOOK`), its hilt and its colours (`TONE`). Iron and steel are drawn after the owner's references.
  Silver is near parallel to a short point, one dark channel down it; elven a gold leaf with a line inside each edge;
  dwarven broad and spined, notched square near its point; mithril an arming blade with a dark fuller; adamantium
  broad, ridged and clipped; ebony narrow at its root and swelling, its flats black inside bright bevels; orcish
  stepping out twice in angled shoulders (`necks`); daedric black inside grey bevels, a red seam, its edge toothed.
- **The daggers' hilts.** Silver's are beaded quillons and a pear, elven's gold wings and a drop, dwarven's a stepped
  block and a nut (`HILT_LOOK`). The rest are their swords' (`HILTS`). Mithril's guard curves toward the blade,
  chequered down each arm, over a banded leather grip and a wheel pommel. Adamantium's is an S-guard: a block crowned
  in gold points, one arm up to a paddle and one down. Ebony's has no cross bar: a curl round a pale ringed eye, a
  wing and a beaked cap. Orcish's is a claw hooked down over a hide ruff, a thonged grip and a flared cap. Daedric's
  is a black block with a red seam, a horn up, a spurred hook down, a grey grip, a crescent pommel, and a prong off the
  blade's back.
- **The daggers' colours.** The blade is rendered grey. Iron's and steel's keep the dagger's fitted grade. Every other
  metal's takes its armour's plate grade up close (`own_grade`, `armour.py` `CLOSE_UP`), as its warhammer's head does,
  its groove the same at under half the light. So elven's is its gold, dwarven's its bronze, adamantium's its pale
  steel and daedric's blackened, never grey, and no dye touches them. Silver's, mithril's, ebony's and orcish's stay
  grey on their armour's spread for the dye. The hilt is polished in its own colours (`TONE`). Departure: Daggerfall
  dyes every dagger by its metal alone.
- **The iron dagger** is drawn after the owner's reference (`_iron_hilt`). Its blade is broad, its edges near parallel
  to a long spear point, with a narrow fuller three quarters of its length. Its guard is a rounded block with a flat bar
  each side that waves twice and swells to an arrowhead (`IRON_ARM`). Its wooden grip is longer than the fist, so its
  end shows below the little finger (`IRON_GRIP`): an iron collar and a rivet under the guard, a band, then two pairs.
  Its pommel is an iron cap that flares to a rim, a pointed tongue up each face.
- **The steel dagger** is drawn after the owner's reference (`_steel_hilt`). Departure: Daggerfall draws steel's as its
  own dagger, a brass guard of horns and green stones and a skull; that dagger is no longer drawn. Its blade is long
  and tapers evenly to its point, a fuller down its middle; above the guard a narrow neck, whose edges step out in a
  hook each side (`necks`). Its guard is a tall crescent, its horns turned up toward the point (`STEEL_GUARD`), each
  face an engraved field in a darker steel with a knot raised either side. Its grip is wrapped in dark cord, its
  pommel a plain steel cap. Its hilt is bright steel (`TONE`), and the game does not dye steel.
- **The dagger's layers.** `tools/sprite-forge/fplayers.py` renders each frame as two layers: the hand alone, bare and
  in each armour set, and the dagger alone, in each metal's make. The hand is dressed with the set's garments and plate
  (`fparmour.py`), graded grey for the dye as the fists' are, and closed on the grip by the bare hand's joints; the
  plate rides the hand's pieces, so it closes too.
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
  strike up's keys also hold the root far below the screen, where Daggerfall's haft runs. The fit places the rest. Each
  metal's own head is turned end for end on those turns (`fpwarhammers.py` `part`): the groove's end faces the eye in
  the swings, so a striking face drawn there trailed the side swings and looked back at the player in the strike down.
- **The warhammer's light.** Daggerfall lights the head from afar: each flat face is one tone under its texture, and
  those turned away are near black. Each record's light is a sun alone with the world (`fpfit.py --light --sun
  --records <r>`, `specs/WEAPON07-light.json`), and each record is graded apart. The metal is mottled in small blotches
  over dents a few millimetres across, as Daggerfall's painted texture is.
- **The warhammer's grade.** A grade of every texel would lay Daggerfall's whole spread over one evenly lit face, and
  its faint bounce of light and its mottle would come out as clouds. So the metal is graded by each face's tone (the
  median over a few texels, `fpforge.py` `tone`), never steeper than a cap (`fpcolour.py` `gentle`), and its texture is
  laid back over the tone at its own contrast (`fpwarhammer.py` `DETAIL`).
- **Each metal's warhammer.** `tools/sprite-forge/fpwarhammers.py` gives each metal its own head at about Daggerfall's
  head's size, so the fitted swings hold it. Daggerfall's is the fallback. Iron and steel are below. The head is grey
  and dyed by its metal, but where the forge keeps the metal in its own colours (below); its studs are matte in its own
  colours (`metals.py` `LOOK`).
- **The other makes.** Silver is a round, ringed hammer with a horn behind and a spike on top, its haft wrapped navy;
  elven a beak of a hammer with a feathered wing swept up behind, its haft wrapped and latticed in gold; dwarven a
  framed eye block between two ribbed drums, its haft sheathed in the metal; mithril a small round face, a long square
  pick and a tall spike; adamantium a dark shard in a gold-crowned band on a pale haft; ebony a faceted hammer with a
  long edged blade curving up behind, its haft sheathed black; orcish a clawed face and a hook curling up behind, a fur
  tuft under its sleeve and braided leather down its haft; daedric a cage of claws round a glowing core and a toothed
  spike behind, its haft sheathed black.
- **Warhammers in the forge's own colours.** Elven's, dwarven's, adamantium's and daedric's metal is not dyed: it is
  graded as their armour's plate is up close (`armour.py` `CLOSE_UP`), each frame's light share for share onto the
  forge's own colours, never grey, so no dye touches it (`fpwarhammers.py` `own_grade`). Each is graded by each face's
  tone, its texture laid back at half its contrast (`detail`): stretched texel by texel, the render's noise on a shaded
  sleeve came out as speckle. Silver's, ebony's and orcish's stay grey for their dye, graded as their armour is:
  silver's down the band, ebony's black through most of its light, orcish's low on its ramp, its leather as its
  armour's.
- **Each make's colours.** Elven's head and sleeve are its gold (`ELVEN_GOLD`), its wrap its leather's copper held in
  its umbers (`WRAP`). Dwarven's head and haft are its bronze (`DWARVEN_BRONZE`), not the dye's lemon. Adamantium's
  shard is its polished steels held dark as stone (`SHARD`), its band and haft the same steels lit pale
  (`KNIGHT_STEEL`), its points and bands gold (`ELVEN_GOLD`). Daedric's is blackened (`DAEDRIC_BLACK`), its core lit in
  its armour's seam's deep red (`CORE`). Silver's wrap is graded onto the palette's navy (`NAVY`).
- **The iron warhammer.** Forged rough: one bar from a heavy block, its face parted by a slot into two teeth, past a
  ridge each side of the eye into a long spike drooping toward the hands. A spike stands on top. A socket flares into
  the head, nailed through its straps, and square bands run down a darker haft (`fpwarhammers.py` `HAFT`). Its dents
  and blotches are coarser than Daggerfall's (`GRAIN`): the smith's hammer marks, a few pixels across, where a finer grain
  would grey out to speckle. Its socket and haft cast no shadow (`fpwarhammer.py` `shadowless`), as nothing in
  Daggerfall's frames does: under the idle's grazing light they would lay a dark band across the head.
- **The steel warhammer.** A smith's dressed work, where Daggerfall's is plain: a long block from the eye to a broad
  face flaring past a band, each side a framed panel round a boss, and a long beak behind tapering in a curve to its
  point. Straps run from the head down the haft to three rings close together. Below them a cord winds the haft,
  studded where it crosses each side (`_dressed`). Its haft is lighter wood than iron's, and its metal smoother, its
  dents shallow. Like iron's, its haft and its fittings cast no shadow.
- **The punch.** The arm's hand closed in a fist, the thumb across the fingers' middle joints: its joints are fitted as
  the climbing hand's are, held between a tight fist and a loose one curled round a tunnel (`fphand.FIST_JOINTS`). The
  idle is the loose one, raised the right way up and seen down its knuckle line from the thumb's side: the index
  finger's curl and the thumb close an O round the fist's dark hollow, as Daggerfall's do. The sleeve is drawn in
  Daggerfall's metal band, so it is grey, and dyed as Daggerfall's is.
- **The kick.** A right leg: a slouched boot creased slantwise, deepest by the ankle, its cuff turned down over
  leggings laced up the front with bright eyelets. Its ankle and foot are one rounded mass, bent `ankle` degrees from
  the shin. The root is the knee. The ankle flexes through the swing: a pose's `bend` turns the foot about it
  (`fpmodel.py` `joint`, `posed`), in the fitter and the render alike.
- **The claws.** A werecreature's arm, right or left (`beasts/claws/WEAPON11.json`, `tools/sprite-forge/fpclaws.py`):
  the forge's jointed hand under a pelt, a long claw past every finger and the thumb hooked toward the palm, dark pads
  on the palm, and a shaggy fur sleeve. Daggerfall draws the claws in its metal band, so they are grey. It draws the fur
  in its other ramps, and the pads and the pink round the nails in the red-brown ramp's darks: the fitter reads each
  so (`fpforge.py` `CLASSES`). Every joint of the hand and each finger's own curl are fitted.
- **The claws' fit.** An open hand's outline is much the same from its back and its palm, so no score tells them
  apart. Each frame's key holds the hand's turn and the bend of its knuckles and middle joints, chosen by eye: the
  frame drawn at eight turns, open and hooked, beside Daggerfall's, and the one that reads as Daggerfall's kept
  (`beasts/claws/WEAPON11-keys.json`). The fit places the hand and sets its wrist, thumb, spread and each finger's own
  curl round them. It also searches what a key leaves free from where the hand lies (`fpmodel.py` `grid`, `fpfit.py`
  `grid_seeds`).
- **The claws' score.** Daggerfall's red-brown darks are its fur's shadows as well as the pads, and the claws draw
  nothing tan. Scored there, the fit would turn the palm to the eye wherever the fur is shaded. So the claws are scored
  on their outline, their claws and their light alone (`weights`). The claws are thin, so their overlap is blurred
  1.5 pixels (`soft`, `fpfit.py` `soft_iou`): a claw a pixel off counts as a near miss, not a miss.
- **The running arms.** Daggerfall has no running arm, so `specs/RUN.json` forges one of its own: the punching arm
  (`fists`, with the fists' shape, light and grade) through one stride, eight frames, the fist's back to the eye as the
  jab's is. The stroke is a few numbers (`tools/sprite-forge/fprun.py` writes `RUN-fit.json`): the knuckles at its
  top, their travel down and out to its bottom below the view, the elbow and the wrist following. Frame k is k eighths
  of the stride, the top at 2. One canvas holds every frame of every armour set, its foot on the view's bottom edge,
  so the arm only ever leaves through the foot.
- **The ride.** `tools/sprite-forge/fpride.py` forges the riding picture (MRED00I0.CFA) from the Courser, the Morrowind
  lane's horse (`07-Rendering/Sprite-Forge.md`, "The horse and the rider"). The eye is the seated forge body's own, its
  head carried by the horse's back through each gait and leaning into the gallop. The lens is the running arms'. Each
  gait's look puts the ears' tips, on average over its stride, on the classic picture's top row: about 14 degrees down
  standing and walking, 19 galloping, where the head carries lower.
- **The framing.** Daggerfall's rider looks along a long neck to a head held up before them, its face away, the mane a
  band down the neck's left side. So the eye is drawn 0.4 m back along the horse, and the neck is carried 10 degrees
  higher at its foot with the head turned 5 back down at the poll (`EYE_BACK`, `NECK_UP`, `HEAD_DOWN`): the neck shows
  from the poll to the screen's foot and the head is about Daggerfall's size.
- **The ride's stride.** A stride is the riding animator's four frames, on its clock, as Daggerfall's picture steps.
  Daggerfall holds the head on its rows, a row at most, and sways it across instead: 0, 4 texels left, 0 and 2 right
  over its four frames, while its mane flares. So the neck's and the head's own swing is held to 0.6 of its size at
  the walk and 0.45 at the gallop (`CALM`), the look follows most of the ears' rise and fall (`STEADY`), and the view
  sways across as Daggerfall's does (`SWAY`). The gallop also has a lead, the head turning a little aside and the rider
  rolling with it (`LEAD`), and its frames are taken unevenly through the stride (`LILT`).
- **The ride's turns and ear flicks.** Every gait's frame is also drawn turned to the left and to the right (`turned`):
  the neck and the head bent 15 degrees into the turn, the head rolled into it, the inside ear along it and the outside
  one swivelled back. Standing, the horse flicks an ear now and then (`FIDGETS`): either ear swivelled out and laid
  back, three frames. The mane and the forelock stay where they lie while an ear flicks.
- **The ears.** An ear turns about its own long axis, and its turn fades from nothing at its root to the whole at its
  tip (`horse.py` `ear_ramp`): its root is skinned wholly to its bone, so a whole turn tore the hide round it. On the
  move the ears move too (`EARS_ON_THE_MOVE`): at the walk they swivel by turns, listening, and at the gallop they lie
  back a little and bob with the stride, the right a share of a stride behind the left.
- **The mane up close.** Seen from the saddle the Courser's cards stand out from the neck as a wing. Daggerfall's mane
  falls over the crest and lies down the neck's left side as a band of locks: its top level, its tips drooping, its
  edge on the crest scalloped, drawn in level grey strokes on black. So the ride's mane is grown on the neck (`horse.py`
  `Groom`), and the cards are left out.
- **The groom.** About 1,400 strands, 3.4 mm round, grow from the crest in 20 uneven locks from the withers to the poll
  (`GROOM`, `LOCKS`). Each rises off the hide toward the left, bends toward its pull a step at a time and lies on the
  hide. Only a fifth of its pull runs along the crest, so it lies across the neck, and its lie holds it out to the
  left. A lock's top strands draw together toward the tip; its deepest lie loose and thick, a dark mass under it.
- **The forelock.** It grows from the poll between the ears, a little toward the right ear, where the mane falling left
  leaves the poll bare (`FORELOCK`). Its strands hug the poll and fall forward over the brow, each fanned toward its own
  side. From the saddle the eye looks along the neck nearly level with the poll, so a forelock arching off it stands up
  between the ears as a crest. This one is a low tuft as wide as the gap between the ears, as Daggerfall's hair there is.
- **The mane's look.** A lock's middle is rooted further over the crest than its edges, so the mane's edge there is a
  row of scallops. Each strand crosses its lock a little (`cross`) and waves off the hide (`WAVE`), so some strands
  everywhere catch the light along their length and show as strokes. Its hair is rougher than the sprites'
  (`GROOM_HAIR`), so a glint runs along a strand. Measured as MRED00I0's is, the band is 27 to 32 texels wide at the
  neck's top, 36 to 37 midway and 43 to 44 at its foot, standing; Daggerfall's is 24 to 36, 39 to 43 and 44 to 46.
- **The mane in motion.** Each lock is a damped spring on its root (`horse.py` `mane_load`, `SPRING`: 1.3 Hz, damped
  0.6), driven by the root's motion through the stride as the calmed neck carries it. Its load is gravity, its swing and
  the pace's air (`AIR`), and the strands grow under it. So the mane floats where the neck drops away under it and lies
  heavy where the neck lifts it. At the gallop the four frames carry about 0.5, 1.0, 1.6 and 1.4 g: the mane flares
  out on the first and lies flat on the last two, as Daggerfall's flares on one frame of its four. The walk swings the
  neck little, so its mane only stirs. Daggerfall plays one stride at both paces, and so its mane flares at the walk too.
- **The ride's light.** Daggerfall's neck reads round: its crest lit tan beside the mane, the neck turning into shade
  on its far side, the ears matte. So the sun stands high over the rider's left shoulder, a little behind (`fpride.py`
  `LIGHT`), with a faint ambient round it: the crest and the poll catch the light, the far side falls away, and the
  mane's strands still glint. The Courser's neck is smooth, so its form is the coat's painted shading. The hide this
  near has no shine and is sampled smoothly (`COAT`; `horse.py` `COAT` keeps the sprites' sheen and texels), so the
  painting reads as form and not as blocks of texels.
- **The ears.** Any shine lays a glossy stripe down each ear, a cone. Daggerfall's ears are matte and furred: flecked,
  lighter toward their tips. So the ears are flecked with fur fixed on the hide whatever the pose, lighter toward the tip
  (`COAT` `fur`), from a quarter of the way up each (`horse.py` `ear_ramp`): an ear's skin runs down onto the poll, and
  the poll stays smooth.
- **The ride's shading.** The coat and the mane are graded onto the riding picture, colour for colour at the grade's
  shares (`specs/RIDE-grade.json`): the warm, bright hide and the black mane, a few of its texels glinting grey. The
  mane is its grown strands alone. The sprites keep the cards and their strands (`07-Rendering/Sprite-Forge.md`).
- **The ride's frames.** 33 shots: the stand and the walk's and the gallop's four, each as it is and turned either way,
  and the ear flicks' six (`src/systems/horse/rideForge.js` `rideShotKeys`). Each texel is 0.8 as wide as tall, as the game
  draws the riding picture, so the frames take that picture's own law (`riding.js` `ridingRect`): on the screen's foot,
  in its middle. The look's lift and the neck band under it, the HUD's offset and the room's light apply as to
  Daggerfall's picture. Every shot is cut on one canvas, 152 by 111, centred on the screen's middle, its foot the
  screen's (`fpride.py` `CANVAS`, `rideForge.js` `RIDE_CANVAS`); the cart's blinkers reach widest. A horse past it fails
  the forge. The horse wears its bridle (`tack.py`). Each gallop frame is sunk half the rows its ears stand above the
  lowest-eared frame's (`RIDE_EASE`, `ridingSink`), so the head does not leap between frames.
- **The ride's look.** Each frame is dyed by its coat map on the 3D horse's texels (`rideForge.js` `dyeRideFrame`,
  `systems/horse/horseTexelDye.js`): a coat's colour and markings, or a shop mount look's own material and glow. The
  mane takes the coat's mane colour or the look's (`dyeRideMane`). `fpride.py --looks` forges each mount look's own
  pieces over the ride, the horse held out (`RIDE_<shot>_<look>.png`, `rideLookFile`): the Warhorse's plated neck and
  horns, the Spectral Steed's glowing spine and wisps, the Dawnfire Charger's flame mane and plume, the Brass
  Automaton's collars, fins and faceplate. Flames and wisps off the crest behind the poll would stream at the eye, so
  the ride leaves them out (`barding.py` `near_rider`). The cart, the bench and the touch wear the look's material
  alone.
- **The ride's motion.** `src/systems/horse/rideMotion.js` picks the shot each frame. A stride's frame is the riding
  animator's. A turn is read off the look's yaw, faster than 0.7 radians a second, and held a quarter of a second past
  it. Standing still and not turning, an ear flicks every 3 to 9 seconds, 0.11 seconds a frame. The mount, its neck
  band and the hands all draw the same shot.
- **Whose ride.** The forged ride and cart stand in only for the game's own riding pictures (`src/systems/riding.js`
  `loadRidingArt`). Where the player painted a riding frame on the Replacements pane, or an attached mod has one, that
  is drawn, and the forge's hands on the reins are not. With the Daggerfall Online art off, the ride, the cart, the bench, the
  touch and the reins are not drawn. Each forged picture, the hands' too, is uploaded clamped at its edges
  (`rideForge.js` `RIDE_UPLOAD`). Pictures of a look or gauntlets no longer worn are let go under that same key
  (`evictRideArt`).
- **The cart.** `fpride.py --cart` forges the cart's picture (MRED01I0.CFA) the same way. The Small Cart's driver rides
  the horse in its shafts (`06-Systems/Wagons.md`), so the eye, the shots and the canvas are the ride's. The horse wears
  the driving harness over its tack (`tack.py` `blinker_pieces`, `collar_pieces`): blinkers on their stays and a studded
  headstall, as Daggerfall's cart horse wears them. The collar and its hames sit below the saddle's view. The cart is
  never dyed (`riding.js` `ridingLook`), so it has no coat maps. A frame that will not load leaves Daggerfall's picture.
- **The bench.** `tools/sprite-forge/fpbench.py` forges a bench wagon's pair as its driver sees it from the bench of
  the Open Wagon or the Caravan. Daggerfall has no bench wagon, so the pair takes the riding picture's law. The Courser
  stands twice in a pole team's harness (`tack.py` `all_pieces`'s team: the collar and hames, and a pad with its
  terrets in place of the saddle), either side of the pole at the hitch, where the game stands its team. The pole, the
  neck yoke and the traces are the game's (`wagonModels.js` `TEAM`). The off horse walks a share of a stride behind the
  near, and its mane grows from a seed of its own.
- **The bench's eye.** The eye is the seated eye over the bench's top, and steady: the bench rides the wagon, not a
  horse. A kind's look puts the ears' tips on row 75 on average over every stride (`TOP`), higher than the ride's, so
  the backs and the pads stand above the hands: about 7 degrees down from the Open Wagon's bench and 22 from the
  Caravan's, which is higher. Each horse's rise and fall through a stride is held to half its size at the walk and a
  third at the gallop (`BOB`), as the ride holds its head. A turn swings the pair and the pole on the kingpin to the
  front axle's lock and bends the necks into it.
- **The bench's lines.** `fpreins.py --bench` draws them. The fists are the ride's, drawn 70 texels in toward the
  middle and 8 down (`BENCH_HANDS`), as a driver holds a pair's lines before the body. Each hand's line runs forward
  and forks halfway to its horse's pad, a little slack (`FORK`, `SAG`): the draught rein to the horse on its side, the
  coupling rein across to the other, each through the terrets on that side (the pad's, then the hame's) to the bit.
  The couplings cross between the backs. The leather is matte (`LINE_FINISH`), so a line along the view does not shine.
- **The bench's frames.** Both pairs are cut on one canvas, 400 by 144, and the lines on their own, 400 by 96
  (`rideForge.js` `BENCH_CANVAS`, `BENCH_LINES_CANVAS`), each centred on the screen's middle, its foot the screen's. Each
  shot has a coat map, both horses on the 3D horse's texels, so the pair is dyed as the ride is.
- **The bench in the game.** `src/systems/horse/benchView.js` draws it in first person on the bench, on the classic and
  the Eye of the Beholder lanes, in the ride's shots (`rideMotion.js`) and my mount's look. The pair stands at the
  hitch, not under the eye, so the picture slides across the screen as the look turns from the wagon's heading, and is
  gone past 70 degrees. A turn is read off the front axle's steer, past half its lock. The hands draw as the ride's do
  (`rideHands.js`), on the bench's places. While it shows, my team's billboards, its traces and lines and the pole stand
  down (`horseCartPool.js`, `benchShown`). The Morrowind lane keeps its 3D team.
- **The touch.** `tools/sprite-forge/fptouch.py` forges my horse up close as I pet it or feed it on foot: the ride's
  Courser, bridled and saddled, in its idle, its body smoothed so its facets do not show this near. Each kind has its
  own eye at the standing eye's height, where my arm reaches the horse with its elbow off the screen. A pet stands off
  the right of the neck: the head turns round to me and lowers into my hand. A feed stands an arm's reach from my palm
  held out before the muzzle, seeing the head from the side. The head reaches down until its lower lip rests on the
  palm (`FEED_TURN`, `FEED_LOWER`, solved by `--reach` and checked each run). The turns are touchPose.js's, bone for
  bone, so the 3D horse and the close-up react alike.
- **The touch's head.** `tools/sprite-forge/fphead.py` gives the close-up the face the game's bake has no room for.
  The bake paints its eyes on the coat and blends its head and jaw across the whole face. `install` subdivides the
  body once and cuts a mouth along the lip line (`LIP_LINE`). Each crossing is two vertices, the upper lip the head's
  and the lower the jaw's, and one shared at each corner, so the corner stretches as skin. Each lip's edge folds in
  toward the mouth (`LIP_FOLD`), so the smoothing rounds it as a lip.
- **The touch's face.** `Head` dresses the Courser with the mouth's inside (dark, its gums along the lips), the
  incisors and the tongue; each eye (a glossy eyeball, its pupil a bar, in dark lids and lashes); the nostrils and the
  muzzle's dark skin. Each rides its bones as the tack does. Each shot sets its upper lids (soft while stroked, a
  blink), its nostrils (a sniff), its upper lip reaching for the food, and at the bite its lips: the upper curled off
  the teeth and the lower drooped (fptouch.py `LIDS`, `SNIFFS`, `LIPS`, `GAPE`). The jaw moves whole, so a degree parts
  the incisors about 9 mm, and the bite opens 13. The mouth lies in the head's own shadow, where it would draw as a
  black hole, so its inside, teeth and tongue glow a little of their own colour (`MOUTH_GLOW`).
- **The touch's texel.** Blender takes no pixel narrower than it is tall, so the forge's ask of 0.8 wide is kept
  square and the picture comes out 1.25 times too tall. The touch asks the same shape as 1 wide and 1.25 tall
  (`fphead.true_texels`), for its horse and its hand alike. The hand's grade reads the fitter's raster, which lies
  on the render, so the palm held out is graded as the glove it is.
- **The touch's shots.** Twelve for a pet and fourteen for a feed, on the screen's whole canvas, graded as the ride is,
  with coat maps. Each kind's `SEQUENCES` is the order the game plays them: a stroke down the nose and back twice, or a
  bite and two chews. A bluish grey on the coat is warmed (`warm_greys`): the sky's light lies on the muzzle's grey
  skin up close.
- **The touch's hand.** `fpreins.py --touch` draws the right hand in each shot it is seen in, at its own size
  (`TOUCH_HAND`). The fists are drawn larger, as Daggerfall's are, and that large they would hide the horse's face. Its
  pose is solved once on the fitter's mesh (`place_hand`): the palm on the shot's target (fptouch.py `hand_targets`),
  facing it, the fingers along it as near as the wrist allows, the elbow off the screen. A pet's palm lies on the nose
  where the stroke casts on the hide (`STROKE`), the fingers up the face. A feed's is held under the lips, rises into
  place and lowers away once the food is taken. The horse is held out, so its lips hide the fingers they close over.
  Each shot comes in the glove and every set.
- **The touch's food.** The apple and the oats are modelled from numbers and laid on the palm in each shot they are on
  it, drawn raw, with the hand and the horse held out.
- **The touch in the game.** `src/systems/horse/touchView.js` plays it in first person on the classic lanes while a pet
  or a feed lasts: the kind's sequence, each shot an equal share of the moment (`touchFrameAt`). It draws the horse in
  my horse's look, then my hand in my gauntlets, then the food. The food leaves the palm at the bite, and the bite and
  the chewing sound as the jaw closes. While it shows, my horse in the world, the weapon and the other hand stand
  down. Turning or stepping away ends it.

- **The ride's coat.** Each shot has a coat map (`RIDE_<shot>_uv.png`): each coat pixel's texel of the 3D horse's coat,
  its column in red and its row in green. A look is dyed on those texels, as the 3D horse is dyed, and the frame lights
  each one as it lights the bay (`rideForge.js` `dyeRideFrame`). A marking sits where the 3D horse wears it.
  A mount look paints the mane too, as the 3D horse's hair is painted (`dyeRideMane`): the mane is the frame's grey
  pixels off the coat map in strands of 40 pixels or more (`rideManeMask`), so the bridle's leather keeps its colour.
- **The hands on the reins.** `tools/sprite-forge/fpreins.py` draws two kinds of frame, the one laid over the other. A
  rein frame is a rein alone, from its fist to the bit, in each of the ride's shots: the fist is hidden from the eye and
  the horse held out, so the head hides the rein where it passes behind the jaw. A fist frame is the fists' own arm
  (`specs/RUN.json`) in one of eleven poses, in the leather glove and each armour set the running hands wear.
- **Each hand its own.** The two hands hold apart (`HOLD`): the left a little lower, nearer and flatter. They give to
  the rider's motion and never to the horse's head: a beat a frame, a row or two, the left a beat behind (`GIVE`,
  `PHASE`). In a turn the inside hand draws its rein out and back and the outside hand gives forward and in
  (`STEER`), as the horse's head follows into the turn. Standing, the hands are still.
- **The hands' frames.** The left hand is drawn as a right hand in a mirrored world, and the game turns it back about
  the screen's middle. 66 rein frames and each set's 22 fists are cut on one canvas, centred on the screen's middle,
  from the highest row a fist or a rein reaches to the screen's foot (`rideForge.js` `RIDE_HANDS_CANVAS`). Plate and
  mail are grey, and the game dyes them as it dyes the running hands. The cart takes the same reins.
- **The hands in the game.** `src/systems/horse/rideHands.js` draws each free hand's rein and then its fist over the
  forged ride, at its scale, on its foot, so the reins meet the bit wherever the ride is lifted. The fist a shot's hand
  holds is `fistPoseOf`'s. They wear the fists' gauntlets. A hand that holds something else lets its rein go: a weapon
  takes the main hand, a light or a shield the other, a pair or a spell both. The weapon's rig says which hands it took
  each frame (`noteHandsBusy`).
- **The torch.** `specs/TORCH.json` forges Handheld Torches' torch hand (TEXTURE.112359 record 0) in its own view: the
  mod draws it at 0.8 on the screen, so the forge renders a texel a pixel (`view`, `fpstage.view`). The part
  (`tools/sprite-forge/fptorch.py`) is a wooden handle, an iron socket and four square iron bars caging a bed of coals,
  as the mod's is, one bar turned to the eye (`cage_turn`). The left fist closes on the handle as the bow fist closes
  on its grip (`fpbow.grip`).
- **The held arm's upper arm.** Past the elbow the arm goes on in its sleeve (`fptorch.py` `upper_arm`) to the
  shoulder off the screen. The torch is held out straight, so its arm does not bend. A shield's arm bends at the elbow
  (`e_bend`, its way about the forearm `e_swing`). The fit holds the arm off the canvas, past its foot or its left
  edge, so the arm never ends in sight.
- **The torch's pose.** `tools/sprite-forge/fpheldfit.py` fits it to the mod's picture (`read`: `torch`): its
  outline, its glove, its sleeve, its cage (grey over the fist, `held_above`) and its handle (`handle_rows`); the flame
  and the wrap burning in the cage are left out. The arm is held to one a body could hold: the elbow nearer the eye
  than the wrist, the torch near upright (`axis`), the wrist within 20 degrees of straight forward and back and 25 to
  either side (`l_tilt`). Its sizes and its pose are fitted in turns. The hand holds still; only the flame moves.
  The canvas's right edge is mid-screen, so anything drawn there is cut flat. The mod paints its torch against it,
  so the fit reads the picture nine texels left (`shift`) and keeps the torch off the edge (`margin`).
- **The flame.** It is drawn from numbers over the torch (`fptorch.py` `flame`): tongues licking up from the coals,
  white-hot low in the middle, a little different each frame, sparks rising off it. It burns inside the cage and up
  out of it: the bars and coals on the eye's side stand before it (`over`). Its height, width and root are
  fitted to the mod's flame above its cage over its four frames (`fpheldfit.py --flame`; the coals inside the cage are
  the cage's), and kept off the canvas's top and right edges, so no frame's flame is cut flat. Its tongues die out
  above its crest. Its colours are the mod's flame's, brightness for brightness (the grade's
  `flame`). A warm light where it burns lights the hand (`glow_point`).
- **The lantern.** `tools/sprite-forge/fplantern.py` forges Handheld Torches' lantern hand (TEXTURE.112359 record 1,
  110 x 138) in the torch's own arm, view, light and grade, so the two hands are one hand. The lantern is the hip
  lantern's make (`lanternpics.py`) on an iron bail with a wooden grip; the fist closes on the grip and the lantern
  hangs plumb from it. The candle's flame leans and reaches its own way each frame, and the panes and hand brighten
  or dim with it. The hand holds still.
- **The crossbow at a run.** `specs/CROSSBOW.json` forges the owner's crossbow carried low across the chest
  (`tools/sprite-forge/fpcrossbow.py`): six frames of a stride, swayed as the Thunderlock's carry. Each metal is its own
  model in its own colours, never dyed: its wood matte and toned down to the owner's crossbow at rest (`WOOD_TONE`,
  which the lamps would lift half again and pale), its metal lit by the lamps (`dress`). The right fist closes on
  the tiller behind the lock; the left hand lies open under the stock behind the prod. Its layers are each metal's
  crossbow (`_CrossbowIron`) and the hands in each set. `tools/gunStrips.mjs` lays a metal's strip in the bare glove
  (`public/art/crossbow/crossbow-<metal>-sprint.png`).
- **The shields.** `specs/SHIELD.json` forges Shield Widget's four kinds (TEXTURE.112360 to 112363), their five frames
  each, raised to lowered (`tools/sprite-forge/fpshield.py`). The back of the hand and the forearm lie against the
  shield; the curled fingers face the eye. An arm shield's inside is a plane behind the arm: a strap over the forearm
  and the handle's two mounts are riveted to it, the strap's rivets clear of the arm on either side
  (`strap_reach`). A buckler is a metal dish with a ring spun into it, its fist on a bar across its boss.
- **A shield's make.** The Round is a disc, the Kite a heater, the Tower an arched slab; each bows away from the eye.
  Its boards run up it, each its own shade, a dark seam between (`planks`). Its rim, rivets and mounts, and a
  buckler's dish, are its metal (below). A worn shield has lost a bite of its edge, a battered
  one three, splintered, the rim gone there (`BITES`, a variant a condition tier). A shield is seen from inside, so
  its layer draws both sides of every face (`SHEETS`): a layer that hid inner faces would lose the boards.
- **Each metal's make.** Each shield metal has a make of its own (`fpshield.py` `DESIGNS`), drawn as its own layer
  (`_ShieldIron`). Every rim is a slim band, low and flat-topped (`_rim` `band`): a thick round roll read as a tube
  round the shield. Iron has two riveted bands and nails round the rim. Steel, after its reference's front, is kept
  clean: its boss's hollow held by four rivets, its two braided loops echoed as two clean bands along their ovals
  (`loops`), no nails. Silver is all metal, as its reference's front: its boss's and inner disc's rings, and the cross's rivets
  in four rows out from the boss (`ray_rivets`). Leather and chain draw the plain wooden shield.
- **The other makes.** Elven has pale boards, a scalloped edge and an almond of two arcs. Dwarven, after its
  reference, has flanges swept up at its top corners and a point at its foot (`flanges`), its dome's hollow ringed
  near the top (`dome`), a riveted spine down from it and a fluted rib either side. Mithril is ribbed; adamantium
  faceted and ringed. Ebony, after its reference, is bat-winged: two horns either side of a notch at its top, a spike
  over a notch at each side, a point at its foot (`wings`); inside, its V of clean bands, its dome's ring, its polished
  face cut in planes as black glass is. Orcish is spiked, its rim and bands
  beaten out unevenly; daedric horned, with hooked blades and a dim red seam at their feet.
- **A make's metal.** A make's rim, rivets, dish and facing are graded as its armour set's plate is up close
  (`variant_grade`, armour.py `CLOSE_UP`), so a shield matches the gauntlets that hold it. Elven is its own gold,
  dwarven its own bronze, adamantium its own steel and daedric its own black, none of it grey for the dye. The rest
  are grey, dyed by the metal, held where their gauntlets are: mithril high on its blue, ebony and orcish low.
- **A shield's relief.** Its fittings are drawn as a painted sprite draws relief (`fpshield.py` `over`): a raised
  edge toward the light (up and left) lit, its far edge dark, and the face just past it in shadow. Grey stays grey.
- **A shield's pose.** The shield and the arm are one rigid part, so a frame is only its place before the eye. It is
  fitted to the mod's frame (`read`: `shield`) by its outline, its rim (what another material group's picture draws
  apart, `rim_from`) and its sleeve (the light grey reaching in from the canvas's edge). Its sizes, its place on the
  arm and its turn in its plane are fitted in turns with its pose. A key holds the back of the hand toward the shield.
- **The held grades.** `fpheldfit.py --grade` maps each material onto the mod's picture where both draw it: a grey one
  its brightness share for share, any other its brightness and then the mod's colour at it (fpcolour.py's ramp).
- **The left hand.** Flipping a frame flips its light. So `tools/sprite-forge/fpleft.py` renders the sword's, the
  battleaxe's and the fists' frames again under the light mirrored across the eye (`Left`), and `fplayers.py --left`
  the sword's layers. The game draws them wherever it mirrors a frame, so both hands of a pair are lit from one
  side.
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
  each pixel's centre.
- **Seeds.** A frame with no pose is seeded from its outline: its long axis, the narrow end the far end, the wide end
  the root. An axe narrows at both ends, so its root is the end nearer the screen's foot (`wide_far`). An outline that runs off its canvas is also seeded with the root past that edge. Each frame starts from its
  neighbours' poses as well, since a swing is one motion, and from its own turned a quarter, a half and three quarters
  about its axis. Seeds read the outline's largest piece: a stray texel is no weapon.
- **Continuity and keys.** A swing is one motion, so each frame is pulled toward its neighbours' poses, the roll the
  short way round (`fpfit.py` `prior_distance`). Where even that leaves a frame's outline reading two ways (the fists'
  idle: a fist near the eye, or a gauntlet with the fist far off; a kick's last frame: the foot's top, or its sole), a
  key typed by hand pulls it to the reading Daggerfall's frame shows (`<spec>-keys.json`). A key is found by settling
  the frame from many starts and choosing the one whose render looks like Daggerfall's frame.
- **What a key holds.** A key pulls only on what it names: one that leaves out its turn or a joint leaves it to the
  fit. A key may hold some of its joints where it puts them (`hold`), and its turn (`roll`): the outline cannot tell a
  tight fist from a loose one, nor a fist from itself turned half round, so the idle's key holds Daggerfall's loose
  grip.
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
- **Mirrors.** Daggerfall's right-hand strikes are its left-hand ones flipped: WEAPON02's and WEAPON04's records 4 and
  5 are 3 and 2. The sword's are its own, fitted to the mod's (above). WEAPON02's record 5 is two columns narrower than record 2: the flip is cut short on its inner side. A
  right hand cannot be turned into its mirror, so the dagger's flipped strikes are never fitted.
  A spec record with `mirror` is its source's whole screen flipped, then cut to its own canvas. It is never fitted.
  Daggerfall drew WEAPON05's record 5 as record 2 flipped, 3 pixels lower, its canvas 3 rows shorter at its foot. So a
  mirror may be dropped that many pixels (`drop`) before the cut. It drew WEAPON02's record 5 a pixel left of record 2
  flipped, so a mirror may be shifted along too (`shift`, `fpforge.py` `flipped`).
- **Fitting the shape.** `fpfit.py --shape` fits the lens and the weapon's proportions over every frame in its fitted
  pose. The weapon's length is fixed: the depths set the scale.
- **The colour.** `tools/sprite-forge/fpcolour.py` maps the metal's brightness onto the reference's metal, share for
  share, over every frame (`<spec>-grade.json`). Another material's channels are each mapped onto Daggerfall's colours
  where both draw it, off the metal band (its shadows are drawn in darker ramps than its own). The renderer applies the
  grade (`fpforge.py` `finish`).
- **A frame's own grade.** One curve over every frame gives each frame whatever range its light gives it. Daggerfall
  drew bright and dark inside each frame. So a frame may have its metal graded apart (`fpcolour.py --frames`): its
  brightness share for share onto Daggerfall's frame's. Each frame then has Daggerfall's range of light and dark, and
  the render says only where each falls. Metals graded as one share a frame's curve. The battleaxe and the mace are
  graded so.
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
  Each is dyed as the paper doll dyes the piece; leather, chain and steel take no dye, and elven's gold, dwarven's
  bronze and daedric's black have no grey for a dye to touch. The held hands wear a set's own grade too. With nothing worn, the frames are
  the leather glove and boot they always were. The atlas is cached by the sets, so changing a piece changes the fists.
- **The bow's frames.** A bow wears two layers (`src/combat/bowLook.js`): its own type in its metal (`_LongIron`),
  dyed by its metal, and over it the hands in the gauntlets worn (`_HandsIron`, `_Hands` with none), dyed as the
  fists' gauntlets are. The loader asks the hands' layer as its own alone and lays it over the bow
  (`fpsWeapon.js` `layFrame`). The atlas is cached by the type, the metal and the gauntlets. The whole frames
  (`WEAPON09.CIF_0-<frame>.png`, `_Short`) are Daggerfall's plain bow in the bare glove; steel's own is its layer
  (`_LongSteel`).
- **The held bows.** A layered body holds a bow as its picture (`src/player/eyeOfTheBeholder/layeredWeapon.js`). The
  forge draws each type in each metal so (`tools/sprite-forge/bowpics.py`): the bow seen in its plane, braced, the
  short bow recurved as first person draws it, a gap at the grip for the hand, its metal in the metal's own colours. Daedric's glow is its blade's deep red seam (`metals.py` `LOOK`).
  A wood bow is its metal's own wood (`bows.py` `WOODS`), as the sprite forge's are: its metal work is smaller than a
  pixel there. The string is a pixel wide and taut from nock to nock, round the bow's string side, so it lies along
  the belly of a recurve's tips. They go to `public/art/studio/forge/bows/` by the weapon code (`lb9`, the daedric
  long bow), and the body holds the forge's over the doll's (`forgeBowPicture`). A forged foe's bow is the sprite
  forge's own (`07-Rendering/Sprite-Forge.md`).
- **The hip lantern.** A sprite's lantern at the waist (`src/player/eyeOfTheBeholder/eotbLantern.js`) is Daggerfall's
  Lantern made whole (`tools/sprite-forge/lanternpics.py`): a six-sided iron cage under a bell cap, a ring to hang it
  by, a knob at its foot, and amber panes lit by the candle inside, 0.3 m tall at Daggerfall's picture's density. One
  sheet holds it from each view the right hip shows in (the eye before the body, round its right side, behind it),
  each at five swings of its foot toward or away from the eye (`TILTS`). Every cell hangs from one pixel, its ring's
  top, and the sheet's `oFFs` says which. The sprite draws the cell for the view it is painted from and the swing's
  nearest tilt, and turns it in the view plane by the sideways swing. The studio lists it as
  `public/art/studio/forge/lantern/lantern.png` (`forgeLanternFile`, `forgeLanternPicture`).
- **The dagger's and the sword's layers.** They go to `forge/WEAPON02/layers/` and `forge/WEAPON04/layers/` as
  `<FILE>_<record>-<frame>_hand[_<Set>].png` and `..._weapon[_<Make>].png`, each with its depth (`_z`: tenths of a
  millimetre, its high byte red and low green). A make is a metal, or a metal's short sword (`_OrcishShort`). The studio
  lists them (`forgeCifLayerFile`, `forgeLayerPicture`). The loader asks the hand in the worn gauntlets' set and the
  weapon in its make (`forgeShortSwords.js` `swordMake`), each the shared one where it has none
  (`src/combat/handLayers.js`). Each is snapped and dyed apart: a set's hand as the fists' gauntlets are, the bare
  hand as the bare fists, the weapon by its metal. The nearer is drawn at each texel. A frame without both whole
  layers is the whole frame. The atlas is cached by the gauntlets' set and a short sword's make too.
- **The left hand's layers.** A layer's left twin is named with `Left` after its look (`_hand_IronLeft`, the shared
  `_hand_Left`, `_weapon_DaedricLeft`), rendered under the mirrored light (`fplayers.py --left`). The loader asks the
  twin of exactly the layer it lays (`forgeLayerPicture` `left`), never the right one in its place, and mirrors the
  laid frame with it. A left twin is worn by its right layer's map.
- **A canvas of its own.** A spec drawn `placed` (the sword's) writes each frame's place on the 320 x 200 screen in its
  PNG (`oFFs`, `fpforge.py` `place_of`), its layers' too. The studio reads it as it decodes (`decodePlaced`). A record
  whose every frame is the forge's, at one size and one place, is drawn at that size and place (`fpsWeapon.js`
  `recordPlace`, `fpsWeaponQuad`; the Weapon Widget's `placed`), mirrored with its frame, and the widget's motions move
  it from there. A mod's frame in the record brings back Daggerfall's frames and box (`forgeFrames.js` `placedRow`).
- **The long blade's drop.** The long blade was forged with its hand high and its blade past the screen's top. The game
  draws its placed records 60 pixels below their forged place (`forgeFrames.js` `FORGE_DROP`), so the guard and the
  hand stand at the screen's foot, as the other weapons' do. Its frames and their `oFFs` are unchanged.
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
  whole series is loaded, and for good if one will not load. The garments are not palette frames: no snap, no dye.
  The hands wear an outfit, a garment a layer (`climbForge.js` `CLIMB_OUTFIT`), and `wear` swaps one. With the Daggerfall
  Online art off, or over the player's own painting, the paintings alone are drawn.
- **The climbing hands in armour.** In gauntlets (`fistRecordLook`) both hands wear the set's arm,
  `public/art/climb/<Set>/`, one layer (`climbGarments`), once its every frame of both series is in. Each is snapped to
  the player's palette and dyed as the fists' gauntlets are. Until then, and for good where one will not load, they
  wear the bare garments: never a mix.
- **The casting hands' frames.** Each record goes to `public/art/cast/<garment>/cast-<r>.png`, a layer a garment, and
  each element's light to `public/art/cast/<element>/cast-<r>.png`. The classic archive's hands load and draw at once;
  the forge's are laid over them once every frame of an element is in, never half (`fpsSpellCasting.js`
  `attachCastForgeArt`, `loadCastForgeArt`, `src/combat/castForge.js`), so a slow fetch never leaves a cast without
  hands. Each layer is snapped to the player's palette and baked as the classic art is. Both hands of a cast draw the
  layers in order, the right mirrored; the spell hand beside a weapon draws them on its own side. The records are one
  size for every element, so the classic fire's small fourth record does not apply. With the Daggerfall Online art off, or
  over the player's own hands or a mod's (`art.own`), the classic hands alone are drawn.
- **The casting hands in armour.** In gauntlets (`fistRecordLook`) each record is the set's arm,
  `public/art/cast/<Set>/cast-<r>.png`, under the element's light (`castLayerNames`). Only the set's layer takes the
  gauntlets' dye. Where a frame of the set's will not load, every record is the bare garments, never a mix. The rig
  keys the hands by the gauntlets, and the last hands stay drawn while new ones load (`weaponRig.js` `spellArtFor`).
  The two-handed cast, the readied hands and the spell hand beside a weapon all draw them.
- **The held map's pictures.** `fpheld.py --out public/art` renders two. The sheet alone (`held-map-forge-sheet.png`)
  is rendered with the arms set far off, so they neither show on it nor shade it, at the painting's size. The hands'
  hold (`held-map-forge-hands.png`) is a strip on the painting's grid, its rest and then each hand's stir, each frame
  the hands alone where they lie nearer the eye than the sheet. So the measured `PAPER` and `THUMB_ZONES` stay true.
  The held map paints its stage from the sheet and draws the hands over the ink (`src/ui/heldMapForge.js`
  `ForgedHands`), texels hard: at rest a while (`HOLD_REST`, never the same twice), then one hand's stir once at
  `HOLD_FPS`. The thumbs' boxes are read over every frame, so the ink keeps clear of a thumb wherever it goes. The
  painting stands in until both have landed, and for good if either will not load.
- **The held map in armour.** `fpheld.py --sets all` renders the hold again in each armour set's gauntlets
  (`held-map-forge-hands-<Set>.png`): the same poses, both arms in the set's outfit and plate (`fparmset.py`). The
  window asks the gauntlets worn as it opens: the rig tells them once a frame, with the player's palette
  (`heldMapForge.js` `tellHeldMapHands`, `heldMapHandsLook`). A set's hold is snapped to that palette and dyed as the
  fists' gauntlets are, on a canvas of its own (`dyedStrip`). Where it will not load or cannot be dyed, the bare hold
  is worn whole, as painted.
- **The held map without the forge.** With the Daggerfall Online art off, or over the player's own painting, the painting
  alone is drawn (`heldMapForgeOn`).
- **The tools' frames.** `fptools.py --out public/art/tools` writes `<tool>/<state>-<frame>.png`, the screen drawn
  `OVER` (64) texels past each edge. A state's frames share one canvas, as big as the tool needs. `<tool>/frames.json`
  says where each canvas stands on the 320 x 200 screen (`rect`) and where each frame's working point lands (`points`,
  [u, v, depth]): the axe's edge, the pick's striking end, the sickle's hook, the knife's tip, the spade's edge, the
  Basket's mouth, the rod's tip, the hand's palm. The act's hand names its tool and frame (`src/combat/toolForge.js`);
  the Spade digs once when its Use digs (`playToolClip`). `src/combat/toolArt.js` snaps each frame to the palette, dyes
  it as Iron and draws it at its rect; a left hand mirrors all but the one-way swings. Until a tool's frames are in, a
  tool an act drew as a weapon is drawn as that weapon.
- **The gathering hand in armour.** The gathering hand is the one tool that is a hand (`fptools.py` `ARMOURED`,
  `toolForge.js` `ARMOURED_TOOLS`). `fptools.py --armour` renders it in each set, `<state>-<frame>_<Set>.png`, on the
  bare frames' canvas, the table's rect grown to hold them all. The game draws it in the gauntlets worn, dyed by them,
  both as the Basket's free hand and alone; the bare hand until the set's frames are in, and for good where one will
  not load.
- **The tools without the forge.** With the Daggerfall Online art off, or with the frames of the weapon a tool stands in for
  the player's own or a mod's (`forgesTool`, `src/combat/ownWeaponArt.js`), a tool an act drew as a weapon is that
  weapon for good: the Wood-Axe's and the Pick-Axe's swings, the Sickle and the Knife at rest (`standInHand`). A tool no
  weapon stands in for is not held, and the view draws as it does without the forge.
- **Tools on their marks.** A hand may carry a mark in the world (`target`), seen through the world's lens
  (`src/combat/toolAim.js`). The frame is moved so its working point stands on it, at most `TOOL_REACH` (the forge's
  `OVER`) each way, so no cut edge shows; a hand naming one frame (`onto`) is seated by it, the rest moving from there,
  as the Sickle's hook round the stems. A strike takes the frame whose edge meets the mark's near side along its
  travel with the least move (`strikeOnto`): it is drawn at the blow, held bitten in (`BITE_HOLD`), then pulled back a
  frame. The Basket's free hand reaches for its find, then is moved onto the Basket's own working point and sinks away.
- **The fishing line.** The game runs the rod's line itself (`src/combat/fishLine.js`), from the frame's tip to a float
  in the world. The cast lands `throwM` ahead along the look, on the water there (`castPoint`). The float dangles under
  the tip while the rod is drawn back, arcs out as the line flies, bobs where it landed while it waits, is snatched under
  at the tug. On the haul a fighter drags it under across the water where it runs, splashing as it darts, and the line
  shortens as it tires (`floatOf`, `fishOnWater`). A tired or small fish breaks the surface and is drawn in from where
  it was, easing onto the line's bearing. The float is seen
  through the world's own lens; the line is laid in whole texels, slack while it waits, taut at the tug and on the haul,
  with a ripple where it meets the water.
- **The running arms' frames.** They go to `public/art/run/` as `RUN_0-<k>.png`, an armour set's own beside them
  (`_Iron`, `fparmour.py --spec`). The rig lays them on the fists' art in the gauntlets' set (`src/combat/runForge.js`):
  all eight of the set's or all eight of the leather glove's, never a mix, each snapped and dyed as the fists' punch is.
  The running hands draw them (`twoHands.js` `drawRun`): a hand shows the frame for its place in the stride, at the
  canvas's own place; the left is the right mirrored, half a stride behind, and a left-handed player's hands cross. The
  fists' jab frame, moved by the pump, stands in until they are in, and for good with the Daggerfall Online art off or on
  fists the player's own frames or a mod's draw (`loadFpsWeaponArt`'s `own`).
- **The held layers.** The torch's, the lantern's and the shields' frames go to `public/art/studio/forge/held/` as
  `<archive>_<record>-<frame>_<layer>.png` (`forgeHeldFile`, `forgeHeldPicture`): the held thing's own (`_Torch`,
  `_Lantern`, a tier's `_Shield`) and the hands, bare or in a set (`_Hands`, `_HandsDaedric`). Each is the record's own
  canvas. The flat twins under `forge/torches/` lay each frame over the bare glove (`fplantern.py --flat`).
  `src/combat/heldForge.js` snaps both to the palette, dyes them and lays the hands over the held thing: a shield's
  metal by its material, the hands by the gauntlets. Handheld Torches' and Shield Widget's doors ask it first, the
  mod's picture behind it.
- **The left hand's frames.** A set's left frame is named with `Left` after it (`_Left`, `_IronLeft`). The loader
  bakes each forged frame's twin beside it, dyed alike (`loadFpsWeaponArt` `mirrored`, `mirroredTex`), asked only
  where the forge drew the frame itself.
- **The wear.** The condition's word picks a tier (`src/combat/weaponWear.js` `WEAR_TIERS`, `weaponWearTier`): none
  from Slightly Used up, Used (reveal 48), Worn (110), and Battered and below (180). The loader wears each forge frame
  by the map of the frame it draws, on its palette indices before the dye (`wearFrame`). A scratch is the metal two
  steps lighter. A stain is the metal's own: rust brown on iron, steel and orcish, a dark tarnish on silver, a dull
  brown on elven, green verdigris on dwarven, a dull grey-blue on mithril. Adamantium, ebony and daedric chip four steps
  darker instead. A nick clears a texel on the outline, one texel deep at Used and two past it. Past Used the metal's
  brightest steps dull, one at Worn and two at Battered.
- **The wear's colours.** A metal the game dyes steps along the metal band, so its dye takes a scratch up its own
  ramp. A metal in the forge's own colours takes the palette's nearest shade of its hue, outside the band. Each stain
  is a run of `ART_PAL` indices outside the band, picked by the texel's own lightness, so the frame stays in the
  palette and no dye recolours a stain.
- **The left hand's wear.** A left frame lies in its right-hand twin's grid, so it takes the twin's map as it lies. The
  draw mirrors the frame and its wear together.
- **The wear's atlas.** A worn texture is keyed by its tier (`wearMark`), and the rig caches a weapon's atlas by its
  tier too (`src/combat/weapon/weaponRig.js` `artFor`). A tier crossed loads the atlas again. A point lost inside a tier
  does not. Until the new atlas is in, the rig draws the weapon's last one (`createWearHold`). The dagger's hand, a
  bow's hands, the fists, a mod's frame and a classic frame are never worn. A frame with no map is drawn as it is.
- **Over and under.** A frame a copy of a mod answers (Diverse Weapons or Weapon Widget the player attached, an
  attached texture mod) is worn first. The game carries no such frame, so the forge's draws, over the classic one
  (`loadFpsWeaponArt`'s `forgeFirst`, `attachedWeaponImage`). With the forge's art switched off
  (`07-Rendering/Studio-Art.md`), the forge's frames are not worn at all. A forge picture that is not the classic
  frame's size is not worn.

## Wear maps

- **What a map is.** Each forged weapon frame has a wear map beside it: a PNG of the frame's size, named as the frame
  with `_wear` before `.png` (`WEAPON04.CIF_1-2_Daedric_wear.png`, `WEAPON04.CIF_1-2_wear.png` for the shared frame,
  `WEAPON09.CIF_0-3_LongIron_wear.png`, `WEAPON02.CIF_1-2_weapon_Daedric_wear.png`). The game shows more of a weapon's
  wear as its condition falls, and the map says where. Hand layers have no map.
- **The left hand.** A left-hand frame (`_Left`, `_DaedricLeft`) has no map of its own. It is its right-hand frame's
  silhouette, unflipped, under another light. So the right-hand map fits it pixel for pixel, and flips with it.
- **Its channels.** Each channel holds the condition at which a wear shows at that pixel: lower shows sooner, 255
  never. Red is scratches, green rust, tarnish and pitting, blue nicks in an edge. Alpha is 255 on the metal: blade,
  head, socket, sleeves, guard and fittings. It is 0 on wood, leather, cord, stone, glow, hands and the clear ground.
  Wear is drawn only where alpha is 255, and a pixel with no metal holds 255 in every channel.
- **Fixed on the weapon.** A map is no render. The fitter's raster (`fpforge.py` `Eye.surface`) gives each pixel its
  triangle and where on it the pixel falls. That point is read back on the part at rest, before its joints bend it
  and before the pose places it. Every value is a function of that point, its piece and its material. So a scratch
  stays in its place on the blade through every frame of every swing, the flail's chain links too.
- **Cut as the frame is.** The map takes the frame's own path: the same whole screen, the same mirror (`drop`,
  `shift`), the same canvas, the flail's swing records too. The raster and the render agree to a pixel at the
  outline, and `fpwear.py` cuts any map pixel where its frame draws nothing.
- **Scratches.** Thin streaks along a piece's length, under a pixel wide and up to ten long, from two grids a little
  aslant to each other. A short or blocky piece (a stud, a hammer's head) is scratched along the part's axis instead.
- **Rust.** Blotches of three sizes, more where another piece meets the surface within a pixel or two: a guard on its
  blade, a socket on its haft, a flange at its core. A piece lying under the surface is no meeting, so a sleeve does
  not rust all along its haft. Each part's rust is measured over its own metal at rest. So the same share of every
  weapon rusts at each condition, a staff's small cap as a long blade.
- **Nicks.** Sparse spots, a pixel or two across, on the edges and points of the metal that cuts or strikes: a blade,
  an axe's bit, a mace's flanges and spikes, a flail's spikes, an arrow's head. An edge is where a piece's two sides
  meet sharply, or where its two faces close to nothing. A block's corner is never one. A point stands out from its
  neighbours, and a stud of many points takes one nick.
- **Its sizes.** Each mark is sized in a frame's pixel on that weapon (`fpwear.py` `PIXEL`). That is the metres a
  pixel spans, the median over the archive's frames. A near frame draws them larger and a far one smaller.
- **How much shows.** Over every forged frame, 5% of the metal shows some wear at 48, 16% at 110 and 39% at 180. Nicks
  stay under a fifth of a percent. `fpwear.py` prints these shares for the maps it writes.

## Running it

Blender runs as a Python module: `pip install bpy==5.2.3` (Python 3.13). Fitting needs `scipy` and `cma` beside it, and
the hand's meshes `scikit-image`.

The battleaxe's run; the fists' is the same with `WEAPON10`, the mace's with `WEAPON05`, the flail's with `WEAPON06`,
the dagger's with `WEAPON02` and the warhammer's with `WEAPON07`. The
climbing arms' is
the same with `CLIMB`, its reference read from its paintings with no ARENA2 (`node tools/sprite-forge/reference.mjs
tools/sprite-forge/specs/CLIMB.json /tmp/ref-CLIMB.json`) and its frames written with `--out public/art/climb`.
The casting hands' is the same with `CAST`, its reference read from the casting archives (`ARENA2_PATH=...
node tools/sprite-forge/reference.mjs tools/sprite-forge/specs/CAST.json /tmp/ref-CAST.json`) and its frames written
with `--out public/art/cast`; then the light:

```
python -I tools/sprite-forge/fpspell.py --spec tools/sprite-forge/specs/CAST.json --ref /tmp/ref-CAST.json --grade
python -I tools/sprite-forge/fpspell.py --spec tools/sprite-forge/specs/CAST.json --out public/art/cast
```

Then both in every armour set, and the gathering hand (about 4, 10 and 6 minutes):

```
python -I tools/sprite-forge/fparmset.py --spec tools/sprite-forge/specs/CAST.json --out public/art/cast
python -I tools/sprite-forge/fparmset.py --spec tools/sprite-forge/specs/CLIMB.json --out public/art/climb
python -I tools/sprite-forge/fptools.py --out public/art/tools --tools gather --armour all --sets-only
```

The held map's reference is read from the painting, with no ARENA2. Its one pose is fitted, then the sheet's shape and
the light, then the parchment is graded and both pictures rendered:

```
node tools/sprite-forge/reference.mjs tools/sprite-forge/specs/HELDMAP.json /tmp/ref-HELD.json
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/HELDMAP.json --ref /tmp/ref-HELD.json --jobs 1
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/HELDMAP.json --ref /tmp/ref-HELD.json --shape
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/HELDMAP.json --ref /tmp/ref-HELD.json --light
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/HELDMAP.json --ref /tmp/ref-HELD.json
python -I tools/sprite-forge/fpheld.py --out public/art
python -I tools/sprite-forge/fpheld.py --out public/art --sets all
```

The held map's hold and its sheet's folds are written, not fitted: render the pictures again after changing them. The
sets' holds take about 80 seconds a set.

The ride's frames are rendered from the Courser and the rider's seat. Only their grade is fitted, from the riding
picture's measure (outside the repo):

```
ARENA2_PATH=... node tools/sprite-forge/rideReference.mjs /tmp/ride-ref.json
python -I tools/sprite-forge/fpride.py --out public/art/ride --samples 64 --reference /tmp/ride-ref.json
```

The cart's frames take the ride's grade, so they are rendered after it:

```
python -I tools/sprite-forge/fpride.py --cart --out public/art/ride --samples 64
```

The touch's close-up takes the ride's grade, and its hand and food are rendered after it. A feed's palm moved needs
its reach solved again first (`--reach` prints `FEED_TURN` and `FEED_LOWER`, and touchPose.js takes the same):

```
python -I tools/sprite-forge/fptouch.py --reach
python -I tools/sprite-forge/fptouch.py --out public/art/ride --samples 64
python -I tools/sprite-forge/fpreins.py --touch --out public/art/ride --samples 64
```

The bench's pairs take the ride's grade too, and their lines are rendered after them:

```
python -I tools/sprite-forge/fpbench.py --out public/art/ride --samples 64
python -I tools/sprite-forge/fpreins.py --bench --out public/art/ride --samples 64
```

The hands on the reins are rendered after the ride's frames: the reins, then the fists in every set the running hands
wear, each in a process of its own:

```
python -I tools/sprite-forge/fpreins.py --out public/art/ride --samples 64
```

The running arms have no reference: their stride is written, then rendered and dressed in every armour set:

```
python -I tools/sprite-forge/fprun.py
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/RUN.json --out public/art/run --samples 128
python -I tools/sprite-forge/fparmour.py --spec tools/sprite-forge/specs/RUN.json --out public/art/run --samples 128 \
  --materials Leather,Chain,Iron,Steel,Silver,Elven,Dwarven,Mithril,Adamantium,Ebony,Orcish,Daedric
```

```
ARENA2_PATH=... node tools/sprite-forge/reference.mjs WEAPON08.CIF /tmp/ref-W08.json
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON08.json --ref /tmp/ref-W08.json \
  --iters 250 --restarts 2
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON08.json --ref /tmp/ref-W08.json --light
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON08.json --ref /tmp/ref-W08.json --shape
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON08.json --ref /tmp/ref-W08.json
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON08.json \
  --out public/art/studio/forge/WEAPON08
python -I tools/sprite-forge/fpmetals.py --weapon battleaxe --out public/art/studio/forge/WEAPON08
python -I tools/sprite-forge/fpleft.py --spec tools/sprite-forge/specs/WEAPON08.json \
  --out public/art/studio/forge/WEAPON08 --no-shared
python -I tools/sprite-forge/fpflails.py --out public/art/studio/forge/WEAPON06
python -I tools/sprite-forge/fparmour.py --out public/art/studio/forge/WEAPON10
python -I tools/sprite-forge/fplayers.py --out public/art/studio/forge/WEAPON02/layers
python -I tools/sprite-forge/fpwarhammers.py --out public/art/studio/forge/WEAPON07
```

`fpfit.py --report` prints each frame's score. `--own` fits each frame again from its own pose alone, after a rule
moves. `--records 2` limits a run; `fpforge.py --work` writes whole screens and
`--samples` sets Cycles' samples a pixel (128 keeps a hollow's shadow clean).

Every weapon file's pictures are cut by one step after them all. Its runs above write whole canvases with
`FORGE_WHOLE=1` (each with its room past the screen), then `fpgrow.py` cuts every picture of a record, its maps and
depths with them, to the rect they all draw in and writes it into the spec (`drawn`). `--keep` names the pictures as
they were cut before: inside the rect each was cut to, its pixels are kept, so growing never changes what a frame
already showed. Last, each mirror is made again from its source as cut, so the two agree texel for texel. The sword's
runs take `--records 0` for its idle alone:

```
FORGE_WHOLE=1 python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON08.json \
  --out <dir>/WEAPON08 --samples 128
FORGE_WHOLE=1 python -I tools/sprite-forge/fpmetals.py --weapon battleaxe --out <dir>/WEAPON08
python -I tools/sprite-forge/fpgrow.py --spec tools/sprite-forge/specs/WEAPON08.json --dir <dir>/WEAPON08 \
  --keep public/art/studio/forge/WEAPON08
``` Fit the poses again after the shape or the
lights move, and the lights again after the poses.

The sword's reference is Diverse Weapons' longsword, read from a folder of the mod's pictures with no ARENA2. Its poses are
fitted (its idle is set by hand and left out), each frame's blade graded onto the mod's, then its frames, their left
hand's, its layers and their left twins rendered; the wear maps are `fpwear.py`'s. The layers' run draws every metal's
make and each short sword's (`fplayers.py` `makes_of`). The owner's swords are cut into the forge's model file first:

```
python -I tools/sprite-forge/ownermodels.py --long /path/to/OrcishLongSword.blend --short /path/to/orcish_shortsword.blend
node tools/sprite-forge/dwReference.mjs tools/sprite-forge/specs/WEAPON04.json /tmp/ref-SWORD.json /path/to/dw-pngs
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-SWORD.json \
  --iters 150
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-SWORD.json \
  --frames
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON04.json \
  --out public/art/studio/forge/WEAPON04 --samples 128
python -I tools/sprite-forge/fpleft.py --spec tools/sprite-forge/specs/WEAPON04.json \
  --out public/art/studio/forge/WEAPON04 --samples 128
python -I tools/sprite-forge/fplayers.py --weapon sword --out public/art/studio/forge/WEAPON04/layers --samples 128
python -I tools/sprite-forge/fplayers.py --weapon sword --left --out public/art/studio/forge/WEAPON04/layers \
  --samples 128
```

The mace runs as the battleaxe does, with `WEAPON05`, its idle's light fitted apart (`--light --records 0`). Then
its idle and its nearest strike up are refined by their renders, the strike up's exposure is set, and it is graded
again, the idle apart and every frame's metal apart:

```
python -I tools/sprite-forge/fprefine.py --spec tools/sprite-forge/specs/WEAPON05.json --ref /tmp/ref-W05.json \
  --record 0 --keys core_r,f_scale,f_tall
python -I tools/sprite-forge/fprefine.py --spec tools/sprite-forge/specs/WEAPON05.json --ref /tmp/ref-W05.json \
  --record 6 --frame 0
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON05.json --ref /tmp/ref-W05.json \
  --expose 6:0
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON05.json --ref /tmp/ref-W05.json \
  --records 0 --samples 96
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON05.json --ref /tmp/ref-W05.json \
  --samples 96
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON05.json --ref /tmp/ref-W05.json \
  --frames --samples 96
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON05.json \
  --out public/art/studio/forge/WEAPON05 --samples 128
python -I tools/sprite-forge/fpmaces.py --out public/art/studio/forge/WEAPON05 --samples 128
```

The staff runs as the battleaxe does, with `WEAPON01`: the poses, the shape, the light, the grade and the frames
(`--out public/art/studio/forge/WEAPON01 --samples 128`); then each metal's
(`fpstaffs.py --out public/art/studio/forge/WEAPON01 --samples 128`).

The bow's poses are solved from landmarks, then refined on Daggerfall's frames; its short bow is rendered at the
same poses:

```
ARENA2_PATH=... node tools/sprite-forge/reference.mjs WEAPON09.CIF /tmp/ref-W09.json
python -I tools/sprite-forge/fpbowkeys.py
python -I tools/sprite-forge/fpbowfit.py --ref /tmp/ref-W09.json
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON09.json --ref /tmp/ref-W09.json
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON09.json \
  --out public/art/studio/forge/WEAPON09 --samples 128
python -I tools/sprite-forge/fpbowtypes.py --out public/art/studio/forge/WEAPON09
python -I tools/sprite-forge/fpbowlayers.py --out public/art/studio/forge/WEAPON09
python -I tools/sprite-forge/bowpics.py --out public/art/studio/forge/bows --samples 64
python -I tools/sprite-forge/lanternpics.py --out public/art/studio/forge/lantern --samples 64
```

The torch and the shields are fitted to the mods' pictures, then rendered in layers. A shield's pose is fitted from
four turns, its size and its turn in its plane after, then its pose again:

```
python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/TORCH.json --turns 0 90 180 270
python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/TORCH.json \
  --shape hand,arm_r,cuff,handle_r,socket,cage_len,cage_r
python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/TORCH.json --flame
python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/TORCH.json --grade
python -I tools/sprite-forge/fpheldforge.py --spec tools/sprite-forge/specs/TORCH.json \
  --out public/art/studio/forge/held --objects
python -I tools/sprite-forge/fplantern.py --out public/art/studio/forge/held --objects
python -I tools/sprite-forge/fplantern.py --flat public/art/studio/forge/torches --held public/art/studio/forge/held
python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/SHIELD.json --records 2 --frames 0 \
  --turns 0 90 180 270
python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/SHIELD.json --records 2 --frames 0 \
  --shape kite_tilt,kite_w,kite_h,kite_cf,kite_cz
python -I tools/sprite-forge/fpheldfit.py --spec tools/sprite-forge/specs/SHIELD.json --records 1 --upright
python -I tools/sprite-forge/fpheldforge.py --spec tools/sprite-forge/specs/SHIELD.json \
  --out public/art/studio/forge/held --objects
python -I tools/sprite-forge/fpcrossbow.py --spec tools/sprite-forge/specs/CROSSBOW.json
python -I tools/sprite-forge/fpcrossbow.py --spec tools/sprite-forge/specs/CROSSBOW.json --grade
python -I tools/sprite-forge/fpheldforge.py --spec tools/sprite-forge/specs/CROSSBOW.json \
  --out public/art/studio/forge/held --objects
node tools/gunStrips.mjs
```

The held layers' run renders the materials' sets; the guilds' hands for the guns and the crossbow run apart:

```
for s in THUNDERLOCK PISTOLET CROSSBOW; do python -I tools/sprite-forge/fpheldforge.py \
  --spec tools/sprite-forge/specs/$s.json --out public/art/studio/forge/held \
  --hands Thieves,Brotherhood,Mages,Fighters,Knights; done
```

A shield's layers are rendered in every make; `--layers ShieldDaedric,HandsIron` renders only the layers it names.
Cycles renders only each record's canvas (`fpheldforge.py` `_border`).

The left hand's frames are each archive's again under the mirrored light, every set's:

```
python -I tools/sprite-forge/fpleft.py --spec tools/sprite-forge/specs/WEAPON04.json --out public/art/studio/forge/WEAPON04
```

A record of one frame drawn apart is refined last by its renders, then graded again (`fpcolour.py --records 0`):

```
python -I tools/sprite-forge/fprefine.py --spec tools/sprite-forge/specs/WEAPON10.json --ref /tmp/ref-W10.json \
  --record 0
```

The wear maps need no Blender scene and no ARENA2. One run writes every weapon file's maps, each script in turn. Then
it cuts each map to its frame and prints the shares worn:

```
python -I tools/sprite-forge/fpwear.py --out public/art/studio/forge
python -I tools/sprite-forge/fpwear.py --out <dir> --frames public/art/studio/forge --files WEAPON04,WEAPON08
python -I tools/sprite-forge/fpwear.py --out public/art/studio/forge --report
```

Each script that writes weapon frames writes their maps instead with `--wear-only`, its other arguments as for its
frames: `fpforge.py`, `fpmetals.py`, `fpmaces.py`, `fpflails.py`, `fpstaffs.py`, `fpwarhammers.py`, `fpbowtypes.py`,
`fplayers.py` (the dagger's layer, no hand) and `fpbowlayers.py` (the bow's layers, no hands). A map follows its
frame's shape and poses, not its light or grade. So write the maps again after a weapon's shape or poses change.

```
python -I tools/sprite-forge/fpmetals.py --weapon battleaxe --out public/art/studio/forge/WEAPON08 --wear-only
```

## Rules

- The forge's frames are the game's own. They are rendered from the forge's weapons, never traced or repainted from a
  record or a painting. The reference outlines and colours that fit them never enter the repo; only poses, sizes, a
  lamp's place and grade curves do (Port-Doctrine).
- They match Daggerfall's first-person frames as closely as the forge can: the same records, frames, canvases, places
  on the screen, swings and metals. Daggerfall's metals differ in colour alone; the sword's and the bow's differ in
  shape too (the owner), and each keeps its dye.
- The sword's are Diverse Weapons' longsword's instead, its hilt and the back of its fist in sight (the owner): its
  canvases, its places under the mod's Weapon Widget preset and its swings, every right strike its own. Its idle is
  the owner's own pose.
- The palette is the player's own, laid on as each picture is decoded (DF-Art).

## Daggerfall Unity

DFU draws the classic weapon from WEAPON*.CIF (`FPSWeapon`), and a mod replaces a frame through
`TextureReplacement.TryImportCifRci` by `<FILE>_<record>-<frame>_<Metal>`. The forge's frames go in under that door, by
the file's own name, with no metal or with one, and `ImageProcessing.ChangeDye` dyes them as it dyes the classic
frames. DFU draws a mod's frame in the classic frame's box; Weapon Widget's TrueTextureSize draws it at
its own size. Departure, named: the forge's sword is drawn at its own size and place in either lane, where Diverse
Weapons' preset would draw the mod's. Departures: DFU has no art of its own between the mods' frames and the classic ones. And `FPSWeapon` draws
the idle's one frame still, Weapon Widget's Bob moving it whole; the flail's idle swings its chain as its bearer walks
(the owner), a frame of the forge's swing a step.

Departure, named (the owner): every other forged frame is grown past the classic box, which is laid out where DFU
lays it, and the resting ones run on past the screen's edge.

DFU's `FPSWeapon` draws a weapon the same at every condition and loads its atlas again only for a new `WeaponType` or
`MetalType`. The port shows the condition's wear on the forge's frames and loads the atlas again for a new wear tier
too. The tiers follow `DaggerfallUnityItemMCP` `Condition()`'s words, as the shield's art follows its own thresholds
(`src/combat/shieldWidget.js` `shieldConditionOffset`).

DFU has no bench wagon, so the bench's picture of its pair is this game's own. It takes `TransportManager`'s law for
the riding picture: on the screen's foot, in its middle, its texels 0.8 as wide as tall. Departure: it slides across
the screen with the look's turn from the wagon's heading, where DFU's riding picture never moves with the look.

## Code and tests

- `tools/sprite-forge/fpride.py` - the ride's frames and the cart's (`--cart`); `src/systems/horse/rideForge.js` - their
  catalogue, their load
  (snapped and dyed in the horse's look) and the frame a gait shows; `src/systems/riding.js` `loadRidingArt` takes
  them for a horse; `test/systems/horse/rideforge.test.js` - the catalogue against the forge and the animator, every
  frame on its canvas, the mane's band against Daggerfall's and its swing with the gallop, the forelock a low tuft and
  the ears matte and furred, the loader all or nothing,
  the cart and a failed load on Daggerfall's picture, and the law
- `tools/sprite-forge/fpreins.py` - the reins and the fists; `src/systems/horse/rideHands.js` - their load, the hands
  a frame leaves free and their draw over the ride; `test/systems/horse/ridehands.test.js` - every rein and fist on
  their canvas, each hand its own, the loader, the busy hands and the draw
- `src/systems/horse/rideMotion.js` - the shot a frame shows: the animator's frame, the turn and the ear flicks;
  `test/systems/horse/ridemotion.test.js`
- `tools/sprite-forge/fptouch.py` - the touch's close-up, and `fpreins.py --touch` its hand and food;
  `src/systems/horse/touchView.js` - its timeline and draw; `test/systems/horse/horsetouch.test.js`
- `tools/sprite-forge/fpbench.py` - the bench's pairs, and `fpreins.py --bench` their lines;
  `src/systems/horse/benchView.js` - the bench's draw, its slide and its turn; `test/systems/horse/benchview.test.js` -
  the forge's numbers against the game's, every frame on its canvas, the held stride, the turn, the slide, the draw and
  the pool's team standing down under it
- `tools/sprite-forge/` - `fpforge.py`, `fpfit.py`, `fprefine.py`, `fpcolour.py`, `fpspell.py`, `fprun.py`,
  `fpmodel.py`, `fparm.py`, `fphand.py`, `fpstage.py`, `fpmetals.py` and `blades.py` (each metal's blade), `axes.py`
  (the battleaxe), `maces.py` (the mace), `fpmaces.py` (each metal's mace), `flails.py` (the flail and each metal's
  make), `fpflails.py` (each metal's flail), `fparmour.py` (each armour set's gauntlets and boots),
  `fpbow.py` (the bow and both arms), `fpbowkeys.py` (its landmarks and keys), `fpbowfit.py` (its refine),
  `fpbowtypes.py` (each bow type's frames), `bows.py` (each metal's bow), `fpbowlayers.py` (the bow and its hands
  apart), `bowpics.py` (the held bows), `fpdagger.py` (the dagger and the arm that holds it), `fpdaggers.py` (each
  metal's dagger), `fpsword.py` (the sword in the fist), `fplayers.py` (the dagger's and the sword's layers),
  `fpwarhammer.py` (the warhammer),
  `fpwarhammers.py` (each metal's warhammer), and the tables beside `specs/WEAPON01.json`, `specs/WEAPON02.json`,
  `specs/WEAPON04.json`, `specs/WEAPON05.json`, `specs/WEAPON06.json`, `specs/WEAPON07.json`, `specs/WEAPON08.json`,
  `specs/WEAPON09.json`, `specs/WEAPON10.json`, `specs/CLIMB.json`, `specs/CAST.json` and `specs/RUN.json` (keys among
  them); `reference.mjs` reads an archive or a spec's pictures, `dwReference.mjs` the sword's mod
- `tools/sprite-forge/fpgrow.py` - every picture of a record cut to the rect they all draw in, its place and box
  written in; `fpstage.py` `bleed` and `fpforge.py` `ROOM` - the room past the screen a resting frame is rendered with
- `tools/sprite-forge/fparmset.py` - the climbing and casting arms in each armour set; `fptools.py --armour` - the
  gathering hand in each set
- `public/art/studio/forge/WEAPON01/`, `WEAPON02/`, `WEAPON04/`, `WEAPON05/`, `WEAPON06/`, `WEAPON07/`, `WEAPON08/`,
  `WEAPON09/` and `WEAPON10/` - the frames; `public/art/studio/forge/WEAPON02/layers/` and `WEAPON04/layers/` - the
  dagger's and the sword's layers;
  `public/art/studio/forge/bows/` - the held bows; `public/art/studio/forge/lantern/` - the hip lantern's sheet
  (`tools/sprite-forge/lanternpics.py`; `test/player/eyeOfTheBeholder/forgedlantern.test.js`); `public/art/climb/` -
  the climbing arms', a folder a garment and a set; `public/art/cast/` - the casting hands', a folder a garment, a set
  and an element; `public/art/run/` - the running arms'
- `tools/sprite-forge/lifetools.py` (the seven tools), `fptools.py` (their frames and points) and
  `specs/PICKAXE.json`, `KNIFE.json`, `SICKLE.json`, `SPADE.json`, `BASKET.json`, `ROD.json` and `GATHER.json` with
  their tables; `public/art/tools/` - the frames and tables; `src/combat/toolForge.js` (the catalogue, each act's frame,
  the float), `src/combat/toolArt.js` (the draw), `src/combat/toolAim.js` (a tool on its mark)
  and `src/combat/fishLine.js` (the line);
  `test/combat/toolforge.test.js`
- `src/combat/climbForge.js` - the climbing frames' catalogue, a frame by how open a hand is and its box, a set's
  garments; `src/combat/climbHands.js` - each hand's openness and the draw, in the gauntlets worn
- `src/combat/castForge.js` - the casting frames' catalogue, a record's layers, bare or a set's;
  `src/combat/fpsSpellCasting.js` `loadCastForgeArt`, `drawSpellCastHands`; `src/combat/twoHands/spellHand.js`
  `drawSpellHand`
- `src/combat/forgeSway.js` - the swing's catalogue, its frames' door, the pendulum and the wearing;
  `test/combat/forge_sway.test.js` - the catalogue against the spec, the frames for steel and each metal, the pendulum
  through a walk, a run and a stop, the wearing, and (ARENA2) the flail's art carrying the swing
- `src/combat/forgeFrames.js` - the snap and the ask; `src/combat/fpsWeapon.js` `loadFpsWeaponArt`;
  `src/systems/studioArt/studioArt.js` `forgeCifFile`, `forgeWeaponPicture`; `scripts/studioArtIndex.mjs` (the listing)
- `src/combat/ownWeaponArt.js` - whether a weapon file's frames are the player's own or a mod's, which the forge's
  enchanted sheet and its tools step aside for; `test/combat/weapon/forgeaside.test.js` - the rig's enchanted sheet and
  a tool's stand-in with the forge's art off
- `test/combat/forge_firstperson.test.js` - each spec against the game's table and screen places, each folder (grey
  only where metal is drawn), the mirrors, the listing, the snap, the ask, the poses and tables in bounds, the
  reference kept out of the repo, and (ARENA2) the canvases against each archive and each weapon worn and dyed;
  `tools/mutants/fpforge.json`
- `test/combat/forge_sword.test.js` - the sword's canvases and places against Diverse Weapons' preset, every pose
  showing the back of the hand, its frames and layers on their own canvases, each metal's blade and hilt;
  `test/combat/forge_placed.test.js` - a record drawn on its own canvas, whole or not at all, in either lane, and the
  left hand's layers; `test/combat/forge_grown.test.js` - a grown record's box laid out as the classic frame in every
  state, either hand and either lane, its rows, swing and PNG; `test/combat/forge_clip.test.js` - every forged picture
  holding all its weapon draws, cut only at the screen's foot, a strike's screen edge or a resting frame's room;
  `tools/mutants/fpplaced.json`
- `test/combat/forge_metals.test.js` - each metal's own frames of the battleaxe, the mace, the staff,
  the flail and the warhammer, the studio serving a metal its own or the shared one, and (ARENA2) the first-person
  weapon asking for its metal
- `src/combat/bowLook.js` - a bow's layers and their dyes; `src/combat/fpsWeapon.js` `layFrame`;
  `src/systems/studioArt/studioArt.js` `forgeBowPicture`; `test/combat/bowlook.test.js` - a bow's look in the
  gauntlets worn, every layer named and at the archive's canvas, each held bow found and held, and (ARENA2) the loader
  laying the hands over the bow; `tools/mutants/bowlook.json`
- `src/combat/fistArmour.js` - the sets the fists and kicks wear, a record's set and dye;
  `test/combat/fist_armour.test.js` - each set's frames, the worn pieces read, a record's set and dye, the listing and
  the ask, and (ARENA2) the fists asking and dyeing each record by its piece
- `src/combat/handLayers.js` - the dagger's layers asked, dyed apart and laid nearest first;
  `test/combat/hand_layers.test.js` - the names, the laying, the loader's asks and dyes, every frame's layers, and
  (ARENA2) a dagger in daedric gauntlets
- `src/combat/weaponWear.js` - the tiers, the looks by metal, the pass, the wearer and the hold;
  `src/systems/studioArt/studioArt.js` `forgeWearFile`, `forgeWearPicture`; `src/systems/item/itemInfo.js`
  `conditionRung`; `test/combat/weapon_wear.test.js` - the tiers at the ladder's boundaries, the pass on frames and
  maps of its own, the left hand, a missing map, the names and the listing, the loader's keys, the dagger's hand, the
  flail's swing, the rig's reload and hold, and (ARENA2) each stain in the weapon palette
- `tools/sprite-forge/fpwear.py` - the wear maps: each frame's channels from its pixels' points at rest
  (`fpforge.py` `Eye.surface`); every weapon file's run; each map cut to its frame; the shares worn
- `test/combat/climbforge.test.js` - the climbing frames against their catalogue and spec, each hand's openness through
  holds and moves, and the draw wearing them with the paintings standing in; every set's arm, the hands taking it
  whole or the bare garments whole, and its dye
- `test/combat/castforge.test.js` - the casting frames against their catalogue and spec, the loader taking them all or
  none, and both draws wearing their layers; every set's arm, the loader taking it or the bare garments for every
  record, and the dye on the set's layer alone
- `tools/sprite-forge/fpheld.py` (the held map's sheet and grip, its pictures, a set's hold) and `heldClasses.mjs`
  (the painting read); `src/ui/heldMapForge.js` - the held map's pictures, their loader, a set's dye and the hold
  (`ForgedHands`);
  `test/ui/heldmapforge.test.js` - the spec against the painting, its classes, the sheet under `PAPER` with no hand
  on it, every frame's thumbs in `THUMB_ZONES`, a stir moving its hand a little, the loader, the hold resting and
  stirring once at `HOLD_FPS`, and the tables; every set's hold, the loader taking it dyed or the bare hold whole;
  `test/ui/heldmap.test.js` (FORGED HANDS) - the window wearing them over the painting
- `tools/sprite-forge/fptorch.py` (the torch, the arm closed on a handle), `fpshield.py` (the shields),
  `fpheldfit.py` (their fit to the mods' pictures), `fpheldforge.py` (their layers), `fpleft.py` (the left hand's
  frames), and the tables beside `specs/TORCH.json` and `specs/SHIELD.json`; `src/combat/heldForge.js` - the held
  layers laid and dyed, the torch's and the shields' doors; `test/combat/held_forge.test.js`
- `test/combat/forge_left.test.js` - every paired archive's left frames, the studio's names, the loader's bake and the
  draws that take them
- `src/combat/runForge.js` - the running arms' catalogue, a hand's frame and box in the stride, the loader;
  `test/combat/runforge.test.js` - the stride against its spec and the fists' tables, every set's frames, the loader
  taking a set whole or the glove's, and the running hands drawing them mirrored; `tools/mutants/runforge.json`

## Open

- The bench's picture slides with the look's turn but not with its pitch, as the ride's does not: looked up or down, the
  pair stays where the forge's look puts it, over the world.
- On the Caravan, whose pair stands further off, the fists stand over the inner edges of the horses' backs.
- The touch's close-up is one view for each kind, from the horse's right, whatever side I stand on. A parked pair's
  other horse stands down with mine while it plays.
- To reach the horse with its elbow off the screen, the touch's arm takes the shoulder forward with it (`UPPER_ARM`),
  further than a shoulder goes. The upper arm is never seen.
- The ride's, the cart's and the bench's renders still ask 0.8-wide pixels, which Blender keeps square, so they come
  out 1.25 times too tall against the forge's own projection; the touch alone asks the true shape (`true_texels`).
- The 3D horse on the Morrowind lane has the bake's painted eyes and blended jaw: the close-up's head is the forge's.
- On the Morrowind lane the 3D horse is drawn in first person, and the Morrowind arms hold no reins there.
- The ride's neck shows no muscle of its own: Daggerfall paints the neck's muscles, and the Courser's neck is smooth, so
  only the coat's painted shading gives it form. Its view also shows the head from behind, where Daggerfall's shows the
  face's near cheek.
- WEAPON01.CIF, WEAPON02.CIF, WEAPON04.CIF, WEAPON05.CIF, WEAPON06.CIF, WEAPON07.CIF, WEAPON08.CIF, WEAPON09.CIF and
  WEAPON10.CIF are forged. The claws (WEAPON11) have a weapon and a spec of their own, kept outside the specs
  (`tools/sprite-forge/beasts/claws`) until their frames are drawn: the game draws Daggerfall's claws.
- The Pick-Axe's stand-in fits the warhammer's idle at 0.83 and its strike down's far frames at 0.74 to 0.83; its two
  nearest, the haft close before the eye, fit least (0.43 to 0.50). It is fitted apart from the forged warhammer.
- Peers still see a tool as the weapon it stood in for (`peerGather.js` `GATHER_POSE_TOOLS`), and no rod, Basket or
  Spade, nor another angler's line and float. The float sits on the water's plane, never in front of a wave or a hull.
- A tool reaches its mark by moving its one swing, not by swings forged for each reach: a mark farther than
  `TOOL_REACH` from where the swing passes is met short of it. One tree shudders at a time, every climate's chips are
  the woodland's logs, and peers see neither, nor another's cut plants.
- The mace's outline overlaps Daggerfall's by 0.881 a frame, each frame's brightness off by 12 of 255 a texel where
  both draw. The lowest are the strike down's last frame (0.81) and the strike up's middle (0.81). Its far frames are
  closest: Daggerfall's dark star over a bright collar.
- The mace's flanges stand taller and narrower than Daggerfall's in the diagonal strikes, where its star's points are
  sharper and its top flat. The nearest strike up shows more of a flange's face than Daggerfall's view from below.
- Each metal's mace takes the fitted mace's poses and lights as they are: Daggerfall's metals share one mace, so there
  is nothing of a metal's own to fit it to.
- The flail's frames overlap Daggerfall's outlines by 0.873 a frame, the idle by 0.916, the lowest strike down left's
  fourth (0.805). Where both draw metal, a texel's brightness is off by 36 of 255, texel for texel.
- The flail's idle hangs its chain down the handle's left side, a link or two behind its edge. Daggerfall's hangs a
  little farther out, clear of it.
- The flail ball's spikes and sockets stand where the forge's pattern puts them, not where Daggerfall's do, and its
  turn about the chain is not fitted: a frame may show fewer sockets than Daggerfall's.
- Each metal's flail takes the fitted flail's poses, lights and grade as they are, as each metal's axe does. Its
  frames are not refined by their renders (`fprefine.py`), and the class sprites carry no flail.
- The flail's swing turns the ball across the view only: walking straight on, a real chain would swing toward and away
  from the eye as well.
- The battleaxe's outlines overlap Daggerfall's by 0.906 a frame, each frame's brightness off by 18 of 255 a texel.
  The lowest is the strike up's last frame (0.724). Its metal's spread of light and dark, its highlights and its
  shadows are Daggerfall's; its fine texture and its hard steps between tones are half to two thirds of Daggerfall's.
- The battleaxe's prong is small beside Daggerfall's horn, and its socket a smoother, brighter bulb. Its broad bit
  falls dark where it turns from the lamp, plain, where Daggerfall's keeps its facets in mid greys.
- Each metal's axe takes the fitted axe's poses, lights and grade as they are, under its sword's colours. Daggerfall's
  metals share one axe, so there is nothing of a metal's own to fit it to. A make's frames are not refined by their
  renders (`fprefine.py`). Each make's idle cuts fewer texels at its canvas's edge than iron's does.
- The battleaxe's strike down right (record 5) is fitted, not mirrored. Daggerfall drew it as strike down left
  flipped, but on a canvas a pixel narrower and three taller, so the mirror's rule does not hold.
- The staff's outline overlaps Daggerfall's by 0.90 a frame; its far frames least, the thrust's first at 0.87. Its wood
  is a little smoother than Daggerfall's, which has more short dark dashes.
- The bow's outline overlaps Daggerfall's by 0.67 a frame, the loosed arrow's far frame by 0.52: its keys hold the
  arrow on Daggerfall's line first. Its brightness is off by 34 of 255 a texel where both draw. Frame 0's bow stands
  about 12 pixels lower than Daggerfall's, the drawing hand is darker, and the full draw's fletching is smaller.
- A class's sprite (the archer's) holds the one bow its archive draws; only the layered bodies hold each metal's.
- The hands' layer is cut by the steel long bow: every bow shares its grip, string and arrow, so the metals' own work
  starts past the riser.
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
- The dagger, the sword and the bow are drawn in layers, their hands apart; the other forged weapons are whole
  frames.
- The sword's strikes overlap Diverse Weapons' longsword's by 0.885 a frame, 0.81 to 0.97. The lowest are the side
  strikes' middle frames (0.81 to 0.83): the mod's brass guard is broader than steel's, and its gauntlet bulkier than
  the glove every first-person hand wears. The idle is the owner's pose, not the mod's.
- Every sword type swings its metal's one sword, but a Shortsword or a Wakazashi swings its metal's short sword where
  the owner modelled one: the mod draws a katana curved and a claymore long.
- Each metal is held at the steel sword's poses.
- In the leftward strikes an orcish sword's barbed edge trails its spine; the poses are fitted for a double edge.
- The sword's point falls dark, lit from the eye as the long blade was; the mod's blade stays light to its point.
- The fists' outlines overlap Daggerfall's by 0.923 a frame, the idle's by 0.91. Each frame's brightness is off by 18
  of 255 a texel where both draw, 15 for the idle. The lowest are the kicks' strike left and strike up (0.87 at a
  frame).
- The idle's fist stands about 3 pixels lower than Daggerfall's, misses the knuckles below its thumb and its forearm
  is narrower on the far side. Its leather is smoother than Daggerfall's speckled shading.
- The fists' light ranks with Daggerfall's at 0.43: Daggerfall's leather carries more of its own shading than any lamp
  gives. The idle's light is fitted by its renders instead (`fprefine.py`).
- The climbing arms' outlines overlap their paintings by 0.93 (the grip holding the stone) and 0.85 (the reach's
  nearest frame). The reach's hand comes out smaller than the painting's: the two share one shape.
- The climb's other moves (the press over a top, the vault's planted hands) wear the grip's open frames.
- The casting hands take Daggerfall's place, not its claw: they overlap its outline by 0.68 a record. Left to itself
  the fitter closes the hand to a mitten and stands the forearm upright, so the hand and the elbow are held.
  Daggerfall's glove runs to the screen's foot; ours is the climbing hands' short one, so every hand wears one arm.
- The elements' light follows Daggerfall's run by eye; only its colours are read from the archives.
- The armour sets' frames are not fitted to a reference: Daggerfall's fists wear no armour. They take the fists' fitted
  poses and lights as they are. A plate gauntlet's palm is leather, which shows on its open side.
- The running arms are posed by hand, not fitted: Daggerfall has none. Only bare hands run; a weapon in hand is held
  as it was, and the Morrowind arms pump their own.
- The enchanted files (WEAPO1xx.CIF) are not forged.
- The torch hand scores 0.57 against the mod's picture moved nine texels left (outline, glove, sleeve, cage and
  handle together). Its forearm rises more steeply than the mod's, and goes on straight past the elbow: a natural arm
  with the torch upright cannot take the painting's diagonal. The
  lantern keeps the mod's frames, since it hangs at the waist.
- The shields score 0.69 to 0.77 in their raised frames (outline, rim and sleeve) and 0.57 to 0.82 lowered. The mod
  pastes one arm into every arm shield, so the Round's arm serves the Kite and the Tower. The mod's glove and boards
  share their browns, so neither is fitted apart.
- The shields' frames take the shield's dye and its metal's make, not the mod's art a material group: the mod
  recolours only the rim. The running arms and the bow have no left-hand frames: the bow is never a pair's, and the
  running arms are mirrored as they were.
- An artist's drawn first-person frame has no studio door.
- The held map's outline overlaps the painting's by 0.94 at its grid. Our arms are slimmer than the painting's gauntlets
  and wear their linen sleeves where its gloves run to the foot: the hands are ours, as every forged hand is.
- The held map's sheet has folds and wrinkles where the painting has thin orange veins: paper, not the painting's.
