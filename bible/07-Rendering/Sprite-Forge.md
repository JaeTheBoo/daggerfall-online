# Sprite Forge

The forge makes the game's own class sprites. There are two bodies, male and female, and every animation is rendered
once on each, bare, in Blender. Each piece of gear and each weapon is rendered alone over the same frames, with each
pixel's depth. A class archive's look names a body, its gear and its weapon. The game stacks those layers into every
record and frame of the Daggerfall archive, at each record's own size, in place of Daggerfall's frames. TEXTURE.488
and 487 are forged: the male and female medium fighters that the Monk, Barbarian, Warrior and Knight enemies wear. So
are TEXTURE.482 and 481, the male and female archers that the Archer and Ranger enemies wear, TEXTURE.399, the
City Watch, and TEXTURE.486 and 485, the male and female mages that the Mage and Healer enemies wear. The
first-person forge renders the first-person weapons (`07-Rendering/First-Person-Forge.md`).

## How it works

- **The body.** `tools/sprite-forge/anatomy.py` builds the naked man or woman. The torso, arms and legs are lofts of
  measured cross-sections with the muscles laid on as swells (`tools/sprite-forge/body.py` `vloft`); the head and
  feet are blended blobs. A voxel remesh fuses them into one closed mesh. The creases where they meet are smoothed,
  and the mesh is thinned where it is flat. Each vertex keeps its share of each piece (`alpha`) and takes its joint
  weights from them, so the body bends at elbow, knee, hip and waist by the forge's own dual-quaternion skinning
  (`Skinned`, `body.py` `skin`). A point shared by two joints moves by one blended rigid motion, so it keeps its
  distance from the joint where a linear blend would cave it in. The hands, open or closed round a grip, are rigid on the hand joints (`tools/sprite-forge/rig.py`).
- **The shoulders.** The pieces are fused with each arm spread out from the side (`anatomy.py` `SPREAD`), so the armpit
  is a fold of its own. Then each arm is turned back down by its own weights. Fused hanging, an arm sinks into the
  torso and the armpit fills solid, so a raised arm drags a sheet of torso after it. The torso's skin over the
  shoulder rides the collarbone (`CLAV_TORSO`). Where the torso meets the arm, the weights are eased over a hand's
  width (`SEAM_EASE`), so the shoulder bends as one round joint, even with the drawing arm pulled back.
- **The muscles.** A body's muscles are blocks (`anatomy.py` `SHARP`): a flat top and steep sides with a crease
  round each, so the light lays a line along it at a sprite's size. What is finer, Daggerfall paints on its figures'
  skin, and so does the forge (`PAINT`, `materials.py` `paint`). His lines are the crease under the pecs, the belly in
  their shade, the abs' rows parted and their tops lit, the spine and the lats. Hers are the line between her breasts
  and the shade under them, the navel, her waist's sides and the cleft of her seat. Each lies at its place at rest,
  so it rides the body through every pose.
- **Hands and feet.** Each finger is three bones (`model.py` `FINGERS`, `PHALANX`), each bone's blob run on into the
  next so the finger is smooth (`body.py` `bone`). Open, the fingers curl a little toward the palm, the little finger
  most. Closed, each wraps the haft at the grip, its tip pressed into the palm, and the thumb crosses them. A bare
  foot (`anatomy.py` `foot`) has a heel, an instep falling to the ball, an outer edge flat on the ground and five toes.
- **The hips.** The thigh's top lies inside the torso, so the leg comes out of the hip at the groin's crease. The
  torso's front swells over each hip joint, and the buttocks rise out of the lower back and fold into the thighs.
  The seat's foot takes a share of the thigh's turn under it (`anatomy.py` `SEAT_RIDE`), so a stride draws its fold
  down over the leg and never bares its underside as a shelf.
- **The two bodies.** A spec names its `body`, and `anatomy.use` lays that body's tables in. The woman stands on the
  man's skeleton, as tall as he is, as Daggerfall's are. So every key, grip and fitted adjustment fits either body.
  Her waist is narrower and her hips wider, a bust takes the place of the pectorals, her limbs are slimmer and their
  muscles softer, and her face is finer. Seen from the side she is an S, her seat out behind and her bust forward.
  Her seat is a modest round bulb rising from the small of her back in one curve: its muscles are sharper along
  their length than across (`vloft`), so it is full in profile with soft sides, never stepped or peaked to a point.
- **Her shoulders.** Her deltoid is fuller than her arm's other muscles (`anatomy.py` `DELTOID_F`), so her shoulder
  rounds over the arm's root. Without it the arm met her wider fitted torso in a notch. It grows her shoulder by less
  than the 4.5 mm a shirt is drawn over the body, so a garment's layer still covers it.
- **The bare body's fit.** Layered, each body takes its archive's proportions and colours (488, 487), then its own
  (`specs/mannequin-male.json`, `mannequin-female.json`). Those archives' fits were made with armour and clothes over
  the body, which hid its shape and most of its skin. So its own proportions are those fitted to Daggerfall's bare
  archers (482, 481), and her head is widened a little (`head_w`), to a man's breadth. His are set by hand between
  that fit, which made him squat, and a slim man: a narrower chest and waist, slimmer arms and legs, and shoulders
  that slope a little from his neck over a low trapezius (`anatomy.py` `TORSO`). His torso is about 8% slimmer and
  his limbs about 10% than that fit.
- **Her legs and seat.** Her legs are slimmed to `leg_r` 1.05, and her hips narrowed by about 20% row by row
  (`torso_pw`), the waist eased, so waist and hip run in one line. Her seat is drawn in from behind alone, the torso's
  lowest rows (`torso_pb`) and the thighs' tops (`leg_pb`) about a third flatter there, her front left as it is.
- **The bare body's skin.** Its grade maps the skin's light share for share onto the archer's own skin colour at
  that share (`ramp`), so every tone is one of Daggerfall's. It does so a view at a time (`skin@3`), as Daggerfall's
  skin is darker seen from behind.
- **The gear.** `tools/sprite-forge/model.py` dresses that body. The cuirass, the mail, the coif's neck and the
  bracers are layers of the body's own surface over a region, pushed out along its normals (`Skinned.shell`), so
  they bend as the body does. The mesh is cut along each layer's edge, so the edge is a clean ring, and the skin
  under the layers and the boots is dropped: no view sees it. The helm, pauldrons, boots, belt and loincloth are rigid
  on one joint each. Another outfit is another set of layers over the same body.
- **The gear library.** `tools/sprite-forge/gear.py` holds the weapons and the rigid pieces of armour, each built in
  one place for whatever figure wears it. A weapon is built in its own frame, in metres: its grip (the bow's riser) at
  the origin, its business end up +Z. A rigid piece is built where it sits on the body at rest and hung on the joint
  that carries it (`hang`). A hung piece can bend with the skin under it (`bend`, `BENT`): it is still placed by its
  joint, and only its shape follows the body, in the render and in the depth strips alike (`fit.py` `Cloud`). The
  layers that follow the body's surface stay with the outfits (`model.py`).
- **The woman's gear.** Her outfit (`medium_f`) is a dark bodice open in a V at the bust, teal leggings with dark
  plates over the thighs, green boots, bracers, the silver pauldrons, a plate at the small of her back and a dark
  horned helm over her face. She wears no hood, only mail at her neck. Her bodice runs over the tops of her legs, so
  no seam opens between it and the leggings. Her face is skin, as Daggerfall shows it, so the fit tells her head
  from her helm.
- **The guard's gear.** Daggerfall's City Watch is its male medium fighter in other armour, and the forge's guard
  (`guard`) is the man so dressed. He has plate sleeves from shoulder to wrist, mail to the boots with no loincloth or
  belt, and brown leather boots, with the fighter's helm, pauldrons and axe. Daggerfall's colour classes read the
  brown boots as skin, so they are fitted as skin.
- **The archers' gear.** Daggerfall's archer is bare to the waist and the knee. The forge's (`archer`) wears a dark
  pointed helm, bracers, the belt and loincloth and the cuffed boots, and no cuirass, mail or pauldrons. The woman
  archer (`archer_f`) wears a green top open at the bust, teal panels at the hips front and back, dark plates over
  her bare thighs, green boots and bracers. Her pointed helm is grey steel with dark guards, and it closes round the
  back of her head to the neck, her face in its shadow. Her top and boots share the green colour class. Her helm and
  face share a class too, so the fit cannot tell them apart: the helm keeps to her head's centre and size, and
  the fit moves and sizes the two together.
- **The weapons.** A spec names its `weapon`, and `gear.py` `build_weapon` builds it from `WEAPONS` in its own frame.
  The fighters and the guard carry the double-bit war axe. The archers carry a long sword (`build_sword`): a cross
  guard, a hilt long enough for two fists, and the first-person forge's long blade (`fpmodel.py` `longblade`), built
  from the shape it was fitted to there (`specs/WEAPON04-shape.json`). So one blade is seen from either view, and the
  sword reaches from the grip to the guard and then the blade's length (`SWORD_TIP`). Its blade is half metal
  (`steel`): all mirror, its long flat faces would show the dark stage and read black, where Daggerfall's is light.
- **The war axe.** The fighters' and the guard's axe is Daggerfall's (`gear.py` `build_axe`, `WAR_AXE`), measured on
  488's side view: two broad bits, each a crescent from the socket to a curved edge, from 0.42 to 0.82 m up its haft
  at its horns and reaching 0.195 m out. Its middle is 0.6 m from the fist and its spike 0.84 m, before the fitted
  size (`axe`). Each bit is dark metal inside a band of the bright edge (`blade`, `edge`). It is thicker at its cheek
  than at its edge and swells in its middle, so its faces turn through the light.
- **No white flats.** A flat plate has one normal over its whole face. Turned within a few degrees of the key light's
  mirror direction, every pixel of it takes the light's full highlight and goes white. So the carry holds the edge
  straight down, and a face seen from the side looks level at the eye, well off the highlight. The war axe's faces
  swell, so they spread the light over a band, and no grade has a white face to map.
- **A sword a metal.** Each of the ten metals has its own sword: its blade (`blades.py`, shared with the first-person
  forge) and its hilt (`tools/sprite-forge/metals.py` `HILTS`), in its own colours (`LOOK`). `build_sword` builds the
  one a metal names, and the archers carry steel's. Daggerfall tells its metals apart by colour alone; here each has a
  shape of its own, drawn from its makers in the series (the owner). Orcish's is the owner's own model (below).
- **An axe a metal.** Each metal has its own battleaxe too: the first-person forge's axe (`axes.py` `LOOK`, `MAKES`).
  It is built from the shape it was fitted to there (`specs/WEAPON08-shape.json`), so one axe of each metal is seen
  from either view. `build_axe` builds the one a metal names in its sword's colours. Its head is its sword's blade
  (elven's gold, daedric's grey round dark flats), its sleeves the head's, its fittings and grip the metal's own.
  Ebony's and daedric's flats are lifted toward their blade (`gear.py` `AXE_FLATS_LIFT`), so a sprite's axe is not one
  black shape. Its grip is wrapped (`AXE_GRIP`) and its butt capped (`AXE_BUTTS`) in the metal's language. A haft
  dressed or wound from the hand up (`axes.py` `dressed`, `wrap`) has its grip below the hand alone. With no metal it
  is the war axe (above).
- **A metal's axe in the fist.** The fist holds it 0.1 m further up its haft than the first-person hand does
  (`gear.py` `AXE_HOLD`). So its head's middle lies where the war axe's does, 0.6 m from the fist, and it reaches no
  farther. Its head is as long and as broad as the war axe's, give or take a fifth.
- **The staff.** The mages carry Daggerfall's staff (`gear.py` `build_staff`): a plain brown pole, an iron head and
  an iron ferrule, 2.05 m from foot to spike. The head is 486's walk (`staffs.py` `KNOB`): a collar, a neck flaring
  over the pole's top, an onion's dome 0.15 m across and a short spike. Its iron is the metal a metal staff is made
  of (`bowmetal`), graded as a bow's metal is. Walking, the right fist holds it
  0.8 m under the spike. In the attack it slides down to 0.75 m off the foot, the left fist 0.45 m above it.
- **A staff a metal.** Each metal's staff is the first-person forge's make (`staffs.py`), its work 1.6 times as
  big, so a head reads on a sprite. Its metal is grey for the game to dye, graded as a bow's metal is
  (`BOW_METAL_GRADE`), its gold and its orbs too. Its wraps, braids and fur are its armour's strap leather, and
  daedric's core its armour's glow. The wood staffs keep their bows' woods (`bows.py` `WOODS`).
- **A mace, a flail and a warhammer a metal.** Each is the first-person forge's own make, at its own size
  (`tools/sprite-forge/blunts3p.py`). So one weapon is seen from either view (`fpmaces.py`, `flails.py` `MAKES`,
  `fpwarhammers.py`). Each haft ends below the right fist in a cap, as the metal's battleaxe's does
  (`gear.py` `AXE_BUTTS`). A mace's haft runs on 18 cm past the fist, so the second fist in the sword's attack holds
  it. It wears the dressing it has just over the fist: a wrap, a sheath or braided leather. A warhammer is held 12 cm
  under the first person's upper hand. So it reaches no farther than the class axe, and its face is on the side of a
  battleaxe's broad bit, which leads the axe's blows.
- **The crossbow.** Each of the six crossbows is the owner's own model (`models/crossbows.blend`, `xbow_<metal>.*`),
  in its own colours, so no dye touches it (`gear.py` `build_crossbow`). It is 0.70 m long. Shooting, the left fist
  holds it near the stock's end, aimed along the left forearm, so it rises and falls with the arm (`crossbow_at`).
  At rest the fist holds it by its stock (`crossbow_frame`); let fall, it lies flat (`crossbow_fallen`).
- **The orcish swords.** The orcish long sword and short sword are the owner's own models (`models/orcish_swords.blend`,
  `gear.py` `OWNER_SWORD`). `tools/sprite-forge/ownermodels.py` cuts them from the owner's files: each stands on its
  grip, its guard's underside on the origin and its barbed edge toward +X. The long one reaches 1.045 m from the fist,
  as steel's does. The short one reaches 0.71 of that, as the doll's shortsword records reach of its longsword's. Each
  face takes a role by the owner's paint: the blade, the fittings, the grip or the red wrap. The forge dresses each
  role in an orcish material of its own (`OWNER_LOOK`): the blade and fittings in the orcish blade's olive, the grip in
  the forged hilt's thongs, the wrap an oxblood cord. The owner's texture is not drawn. A Shortsword or a Wakazashi
  draws the short sword; every other orcish blade draws the long one (`build_sword` `short`).
- **The mages' gear.** Each mage wears Daggerfall's own pieces, the wardrobe's garments no template wears
  (`clothes.py` `mage_*`). The man's hooded robe is teal (Aquamarine), its sleeves loose to the elbow
  (`mage_robes`). His forearms are bare to green gloves (`mage_gloves`). A dark brown belt hangs leather pouches at
  his hips and behind (`mage_belt`), over his shoes, dyed DarkBrown five steps deep (`SHADES_OF`). The woman wears
  the hooded cloak in teal, a dark green top to her waist, open at the bust (`mage_top`), and the belt with one pouch
  at her right hip. Her loincloth is two narrow green panels to the shin, front and back (`mage_loincloth`). She is
  bare-legged and barefoot. Under a hood, each face is painted deep in its shade (`face_hooded`).
- **Each metal's language.** Iron is a smith's plain bar, wheel and peen. Steel is squared, collared and langeted.
  Silver is scrolled and beaded. Elven is the Altmer's gold wings, leaf and spines. Dwarven is the Dwemer's stepped
  blocks, bolts and bands. Mithril is a fine crescent, orbs and a gem. Adamantium is a broad riveted slab. Ebony is the
  Dunmer's black spikes. Orcish is the Orsimer's horns, studs and claws. Daedric is horns, barbs and a glow.
- **A sword's own colour.** A sword may draw its blade in a colour of its own (`LOOK` `blade`), which its hilt
  shares. Elven's is gold and dwarven's a dull olive brass. Mithril's is its dye's brightest blue, adamantium's its
  armour's steel, orcish's its dye's greens. Ebony's is a satin silver-grey (`blade_rough`) round near-black flats
  (`groove`), so it reads black with silver edges, as its armour does. Daedric's is a grey edge round black flats,
  its seam a dull deep red (`blade_glow`) where its other work glows orange.
- **A sword's own hilt.** Mithril's is an arming sword's: a curved guard and a wheel pommel, each panelled in a
  chequer (`_ladder`), over a banded leather grip. Adamantium's is an S-guard: a crowned block, one arm swept up and
  one down. Three pale drops are inlaid down its ridge (`blades.py` `motifs`, on the whole sword only). Ebony's has
  no cross bar: a curl round an eye and a swept wing, a black grip in pale chevrons (`_chevrons`), a beaked cap.
  Orcish draws the owner's model, whose grip wears the thongs of the orcish hilt `metals.py` `_orcish` makes.
- **The daedric hilt.** A black block at the root, a horn curving up from its back and a long spurred hook curving
  down from its front. A long grey grip runs down to a crescent blade for a pommel.
- **The parts.** A hilt is built of `metals.py`'s parts, so any weapon of a metal can share them. `sweep` runs a
  section along a path (a quillon, a horn), `lathe` turns a profile (a pommel, a rivet; few sides facet it) and
  `block` is a chamfered box. `grip` wraps a round, square or eight-sided grip in a leather strip, a cord, crossed
  cords or ribs, and `collar` rings it.
- **Patterns.** Every mesh keeps its rest position as a `rest` attribute, which the patterns read
  (`tools/sprite-forge/materials.py`). The mail is a diamond lattice round each limb's own axis (`chain`). A lattice
  or a fleck stays on its texel however the body bends.
- **The poses.** `tools/sprite-forge/poses.py` keys walk (4 frames), attack (6), hurt (1), idle (1) and bow (4). An
  arm reaches its grip by two-bone IK (`solve_arm`), so the axe's place drives the hands. Daggerfall turns the body
  differently in each view of the attack: from the side its back is to the viewer at the wind-up. So the attack is
  keyed per view (`ATTACK`), by where the fist and the axe head show on screen. The sword's cut has keys of its own
  (`SWORD_ATTACK`), measured the same way from the archer's outlines: the fist, and the point at the far end of the
  longest thin shape above the knees. The archer stands side-on to the shot in every view (`BOW_TURN`). Drawn, the
  bow arm is straight (`BOW_KEYS`).
- **The shot's string arm.** Drawn, the string fist comes back to the front of the right shoulder (`DRAW_FIST`), and
  its elbow points straight out to the side at the shoulder's height (`DRAW_POLE`). From behind, both arms make one
  level line, as Daggerfall's archer draws. Drawn back to the jaw, the elbow could only tuck in behind the head or
  rise over it. The arrow runs a hand past the bow, however long the draw. Loosed, the fist stays before the chest
  with its elbow out. Lowered, it drops to the right hip (`BOW_RIGHT`). This arm is keyed in every view and never
  fitted.
- **The arms.** `solve_arm` rolls the upper arm so the biceps faces the way the forearm bends. The elbow only hinges,
  and the forearm takes half the hand's roll (`PRONATE`). A hand given no way of its own keeps the turn it had, so
  what it holds stays put. A raised arm lifts the collarbone, and an upper arm that points ahead or behind swings it
  forward or back (`_girdle`). A captured arm already moves its collarbone, so it is only rolled onto its hinge where
  it lies (`rehinge`).

- **The carry.** The layers' walk and idle hold the weapon as Daggerfall's carriers do: forward and level at the
  hip, its head or point ahead, its edge down, an axe's crescent under the haft (`poses.py` `CARRY`, `WALK_CARRY`,
  `IDLE_CARRY`). It is alike in every view, where a fitted view turned its weapon its own way and the blade ran
  through the hips. The fist sits out and ahead of the fitted one, so a long hilt behind it clears the hip. The idle
  keeps its fitted stance and the arm is solved again to the fist; the fit's weapon and elbow are left
  (`WEAPON_FIT`). The class archives' own fits and renders (`forge.py`, `fit.py`) keep the fitted carry
  (`IDLE_AXE`).
- **The walk.** The walk takes no view's fit: one keyed walk is turned to every view (`pose_for`). A view's own fit
  would twist the body its own way frame to frame, so the walk would wobble from behind and the side and change as a
  walker is circled.
- **Fitting the carry.** Each walk and idle frame of the sword's archives (482, 481) and the axe's (488, 487, 399) is
  marked where it shows the fist and the weapon's far end, and the line is fitted to the weapon's texels between
  them. Each keyed frame's fist and line are fitted in body space so the forge's fist and line match those marks on
  screen in every view, and the line is as short as Daggerfall draws it as it turns toward the eye. The depth no view
  shows is taken from all five views at once. The weapon is kept clear of the hips and legs and the fist within the
  arm's reach.
- **The staff's poses.** The mage walks with the staff as a walking stick, upright in the right fist: planted ahead,
  passed, lifted and carried on (`STAFF_WALK`). Its foot stays level with the feet on screen, never lower. It stands
  planted in the idle and is thrown back in the hurt. The attack sweeps it in both fists, keyed per view as the
  axe's is (`STAFF_ATTACK`), measured where Daggerfall's mage shows the knob and the foot.
- **The spell.** The mage holds the staff out in the right fist, its foot planted wide. The open left hand winds up
  high and behind with the spark in it, flings it out, thrusts the burst forward and points (`SPELL`). The spark is
  Daggerfall's mage's: a pale heart in a yellow star whose tapering arms bend like tendrils, spread round in the
  picture's plane and edged darker, with dark-gold lightning threads leading off their tips. Its tones and its reach
  at each of three sizes are measured off TEXTURE.486 records 20-24 (`gear.py` `SPARKS`, `SPARK_SHAPE`), lit by itself. A gun's flash
  keeps its own (`FLASH_SPARKS`). A weapon held one-handed stands upright in the right fist where the staff would, so
  any caster can use the spell.
- **Asymmetry.** A figure whose sides move as mirrors reads as a robot, so the keys differ side to side by a few
  degrees (`walk`, `idle`). The right step is a little shorter than the left, its foot turned out a little more, and
  the free arm swings back less than forward. The idle drops a hip over the standing leg. The axe's shoulder sits a
  little lower and the head keeps a slight tilt. The fit keeps what Daggerfall's outlines allow.
- **Holding.** `poses.py` `grip` closes a fist round a haft or a bow. A grip past the arm's reach is held where the
  straight arm puts the fist, and the weapon goes with it, so nothing floats off a hand. The attack's left fist holds
  the axe's haft further up from the right fist, or the sword's hilt below it, toward the pommel. If it cannot reach,
  the fit pays for each metre it falls short (`fit.py` `GAP_PULL`). While an arrow is nocked, the string is where the
  right fist holds it. Loosed, the fist has let it go, and the string is back at rest.
- **The bow.** `gear.py` `build_bow` makes the bow straight, and `shape.py` `_bow` bends it each frame. Each limb is
  a circular arc that keeps its length. Braced, its tip turns a little from straight. Drawn, it turns further for
  each metre of draw (`bow_flex`), so the tips come back and in. Daggerfall's drawn bow is bent deep: its tips sit
  0.35 to 0.48 m behind the grip.
- **A bow a metal.** Each bow type in each metal is a bow of its own (`gear.py` `build_metal_bow`), from the makes
  the first-person forge draws (`bows.py`). The long bow is fitted as the class bow is; the short bow is three quarters
  as long, bent harder and recurved (`BOW_KINDS`). It is seen in its plane, so its work stands off its outline: elven
  feathers, mithril crescents, orcish claws, daedric horns and ebony's blade. Its metal, its motif and its fittings are
  grey for the game to dye (`bows.py` `PLAIN`), graded onto the metal band from its foot (`BOW_METAL_GRADE`), so a
  thin shaded limb keeps its colour. Its wraps and fur are its armour's strap leather. Each wood bow has a wood of its
  own (`bows.py` `WOODS`), because its metal work is smaller than a pixel: iron black bog oak, silver silvered ash,
  elven gold, orcish smoked. Steel's is yew.

- **The bow at rest.** A bow or a crossbow in hand is held in the left fist outside the bow's own frames, the right
  hand empty (`poses.py` `AT_REST`, `bow_in_left`). Walking and standing, the forearm is forward as a staff's is and the
  fist swings with the stride (`BOW_WALK`, `BOW_IDLE`). The bow is upright, its foot a little ahead, clear of the leg,
  and its string toward the body (`BOW_UP`). The crossbow is held by its stock, pointing down and forward
  (`XBOW_AIM`). Hurt, the bow is flung out in the left fist and the empty right arm is flung out too. In the parry, the
  war cry and the breathing it is held where the captured left hand is. Daggerfall's archers carry a sword between
  shots; this is the owner's departure.
- **The bow's own holds.** A bow, never a crossbow, has a combat hold of its own (`bowhold.py`). In `bowready` both
  hands are on the bow, the arrow nocked and the string drawn back part way (`DRAW`). The body is bladed, the left
  shoulder toward the target (`TURN`). The bow is held low before the left hip and canted (`CANT`), its arrow ahead and
  down (`PITCH`), the string fist by the right hip. `bowwalk` carries the hold over the march's legs. `bowrun` is the
  bow's sprint: the captured run, the bow level beside the left hip, top ahead, and an arrow in the right fist. A long
  bow upright in a swinging fist would strike the ground, and the captured fist swings across the legs, so the fist
  keeps out beside the hip (`OUT_X`).
- **Motion capture.** `tools/sprite-forge/mocap.py` puts a captured motion on the forge's body. It reads CMU's ASF/AMC
  files, or an FBX, BVH or glTF armature with Mixamo's, Rigify's, the Unreal mannequin's or KayKit's bone names. A
  file of many clips, such as Quaternius's CC0 Universal Animation Library, plays the one `--clip` names. Each trunk and leg joint
  turns until its bone points as the captured bone does, and each arm is solved to the captured wrist (`solve_arm`).
  Only the bones' directions are carried, never their lengths, so the forge keeps its own proportions. It renders the
  bare body from the sprites' views beside the captured skeleton, a row a frame.
- **KayKit's rig.** Kay Lousberg's CC0 Character Animations have no neck bone and no thumb. The neck is the chest's
  tip, and the thumb lies along the hand's weapon slot, whose axes give the blade's way and its edge. The wide body
  hangs the arms about 25 degrees further out than a man's, so each arm is turned in toward the body (`ARMS_IN`). The
  turn fades out as the wrist rises toward the shoulder or the arm crosses the body.
- **Fitting the poses.** `tools/sprite-forge/fit.py` adjusts each frame's keyed pose until the body covers the
  record's outline, its colour regions (skin, boot teal, cloth green) and its weapon best. It turns joints, the
  shoulders, the body, the weapon's grip, roll and slide along the haft, the bow's draw, and each solved elbow's
  swivel, searching by CMA-ES. It lays the body's triangles on the work frame as Cycles samples it, the nearest
  surface over each pixel's centre, so its picture is the render's pixel for pixel. A standing frame keeps both feet
  down, and the bow stays near its keyed lean. `--restarts` runs several searches a frame (its last fit, its keys,
  then the best so far), and `--reg` sets how hard each adjustment is pulled back toward its key. The adjustments are
  kept in `tools/sprite-forge/specs/488-fit.json`; `poses.py` `load_fit` lays them on.
- **Fitting a robed body.** A robe hides the legs the fitter poses bare. So a spec may score its outline and colours
  only above a height (`fit` `above`, metres) and weigh them its own way (`weights`); the mages' specs score above
  the hips, the weapon over all. A spell's spark is light, not body: its yellow is cleared from the reference first
  (`fit.py` `spark_of`).
- **Fitting the body.** `fit.py --shape` fits the proportions over every frame in its fitted pose: the torso's width
  and depth, the limbs', the head's, the hands', the boots', the pauldrons' size and place, the loincloth's width, the
  axe's size, the bow's length, braced bend, flex and thickness, and the whole body's size on screen. `--keys` fits only the named
  proportions, over the frames of `--records`. `tools/sprite-forge/shape.py` `transform` lays them on the meshes
  the renderer draws and on the fitter's triangles alike (`specs/488-shape.json`). A vertex of the fused body or its
  layers moves as each piece it lies on would move it, by its shares. A shape file's `pinned` keys are never fitted.
  The woman's head is pinned at a woman's size, because her archive's helm hides it. Her helms keep their fitted size.
- **Fitting the colour.** `tools/sprite-forge/colour.py` tints each material until its pixels' mean colour is the
  record's over the same pixels (`specs/488-colour.json`, `materials.py` `tint`). Then it grades: skin, boots and
  cloth have a colour class of their own in the record, so each channel of their own pixels is mapped onto the
  class's, share for share. Where two materials share a class (the guard's brown boots read as skin), each maps onto
  the record's pixels under it. The other materials, the silver and the blades too, map their brightness onto the
  record's under them. The renderer applies the grade (`forge.py` `grade_frame`) through the fitter's exact material
  map (`specs/488-grade.json`). `--light` can fit the lights too (`stage.py` `LIGHT`); the forge keeps its default
  lights.
- **Daggerfall's shade.** Daggerfall draws a form's shade in the palette's dark ramps and in browns and dim teals that
  miss a colour class's tests (`colour.py` `with_shadows`). So a dark texel (no channel over `SHADOW_MAX`) takes the
  class of the lit texel nearest it. A half-lit texel (under `HALF_MAX`) of a class's hue within `NEAR` texels of it
  takes that class. The skin's shade is skin and a fold is its cloth's, so each grade reaches Daggerfall's darks.
- **The bare skin's grade.** `tools/sprite-forge/skingrade.py` lays the bare body's skin, rendered ungraded
  (`layers.py --raw`), onto the bare archers' (482, 481), shade included, a view at a time. Its brightness at each of
  34 shares takes the archer's colour at that share (`specs/mannequin-<body>.json` `skin@<view>`).
- **The stage.** `tools/sprite-forge/stage.py` uses an orthographic camera at 62 pixels a metre, looking 8 degrees
  down. The lights ride the camera, so every view is lit as Daggerfall's figures are: from the front and a little
  above. Measured on their skin, each form is brightest in its middle and as bright on its left as on its right.
  Cycles takes one sample point a pixel, so edges stay hard, and alpha is cut at one half.
- **The record table.** Each archive's spec (`tools/sprite-forge/specs/488.json`, `487.json`, `482.json`, `481.json`,
  `399.json`) names the body, outfit and weapon it wears, and gives each record its animation and view (the five
  angles; the game mirrors the other three), its frame count, its canvas and its `place`: the canvas pixel under the
  body. The canvases are Daggerfall's record sizes, because the game sizes a mobile by its classic record
  (`src/world/rmbFlats.js` `mobileBillboardSize`) and stretches the picture to it. A fighter's archive has 25 records,
  ending in its bow; the guard's has 20, with a five-frame attack.
- **Keyed frames.** A record's `keys` name the keyed frame each of its frames takes (`poses.py` `load_spec`). The
  guard's attack drops one of the fighter's two wind-ups, seeded from the 488 key and fit that covered it best. The
  woman's archives keep keys matched to Daggerfall's women (her walk steps off on another foot in some views), but
  the layers pose her as the man (`layers.py` `moves`). A look uses a record's keys only where the record has more or
  fewer frames than its animation.
- **Placing.** `tools/sprite-forge/reference.mjs` reads the outlines of the player's own archive into a file outside
  the repo. `forge.py --register` sets each record's `place` where the forge's frames overlap those outlines most,
  with the feet on the canvas's last row. It keeps only the place, and prints the overlap (intersection over union)
  as a measure. Pixels cut off past the canvas count as the forge's alone, here and in the fit, so neither can gain
  by pushing a weapon off the canvas.
- **Wearing.** The game wears the looks composed from the layers (below). `forge.py` renders a spec's own records
  into a folder outside the studio, for the fit, the place and the measure. A forge picture is snapped to the
  player's ART_PAL.COL with no grain as it is composed or decoded (`src/world/dfLook.js` `dfLook` at grain 0).

## Two bodies, gear in layers

Animations are the man's, never a class's (the owner). `tools/sprite-forge/layers.py` renders every animation once on
the bare male and once on the bare female body (`BODIES`). Each body takes its proportions, colours and lights from
the archive fitted to it: 488's for the man, 487's for the woman. Both move as he does (`moves`), fitted on 488,
the sword's attack on 482, the staff's on 486. Each gear group of each outfit is rendered alone over the same frames: helms, coif, cuirass, mail, bracers,
boots, pauldrons, belt, loincloth, bodice, tights, plates. So is each weapon: the axe, the sword and the bow. The head's
paint under a helm is two shells of its own, the face's shadow (`face`) and the woman archer's closed helm (`hood`).
A layer's name is its strips' name, so no gear group takes a wardrobe garment's: the fighters wear `cuffed_boots`,
`war_belt`, `loin_panels` and `leggings` (`layers.py` `class_names`).


Each layer and animation is two strips in `public/art/studio/forge/layers/<body>/`: the colour, and the depth
(`<layer>_<anim>_z.png`, 16 bits in red and green, nearer smaller). A strip holds a row a view and a cell a keyed frame,
every cell the animation's size with the ground under the body on the cell's root pixel. A record's `keys` pick among
the keyed frames. The fitter's raster gives the depth pixel for pixel as Cycles draws (`fit.py` `rasterize`). A
bowstring and an arrow are thinner than a pixel, so the raster misses them; each of their pixels takes the depth of
its line where it passes (`layers.py` `on_lines`), and the body hides a string drawn behind it.

The tree keeps the strips as PNG, and the forge writes PNG. The deployed site serves each strip as lossless WebP, every
texel exact, and the game asks for its `.webp` under the PNG name the listing gives
(`src/systems/studioArt/forgeWebp.js`; `Home.md`, Deploy). The dev server and the tests read the PNGs. Many strips
are byte-for-byte copies of another: a face that no run moves, or a depth that two garments share. The site ships
each such set once, and the listing sends the game to the kept file (`Studio-Art.md`).

A layer drawn past its animation's cell has a cell of its own, round every frame it draws, so nothing of it is cut
(`layers.py`, `beastfolk.py` `own_cells`, `forgeLooks.json` `cells`). A run that draws a few layers keeps the cell an
earlier run set, so a layer that reaches past it takes its own. The death and the fall render with 60 rows under the
ground (`layers.py` `BELOW`). A weapon a fallen body drops lies nearer the eye than the body, so it is drawn under the
body's feet, most of all seen from behind.

Each strip is drawn to fit the bare body strip of its animation. `layers.py` lists every layer it draws under a hash
of that body strip's colour and depth (`tools/sprite-forge/fitted/<body>.json`, `fitted_mark`). When the body is
drawn again, every strip listed under the old hash is stale: a garment drawn on a broader body lies behind the new
one, and the skin shows through it. `test/systems/studioArt/forge_fitted.test.js` fails until each is drawn again.
It reads the body strips' bytes alone, so it is cheap. After the body is drawn again, draw again every layer in that
animation.

`src/systems/studioArt/forgeLooks.json` holds the cells, the layers each body draws, and each class archive's look:
its body, gear and weapon, and its records' canvases, places and keys (`layers.py` `LOOKS_OF`). The studio composes a
look's records from its strips when they are first asked (`src/systems/studioArt/forgeLayers.js`). Each pixel takes
the nearest of the layers, the cell's root on the record's place, and the bow's frames draw the bow for the weapon.
Daggerfall draws a class archive whole; this is the owner's departure.

A record's canvas is Daggerfall's, grown so no layer is cut (`forgeLooks.json` `grow`, `forgeLayers.js`
`recordCanvas`). The forge's strides, carried weapons and staffs reach past Daggerfall's frames.
`tools/forgeCanvas.mjs` measures how far every layer the body draws reaches past each record's canvas, in every frame
the record plays, and writes one `[side, top]` a record. The canvas grows by `side` on each side, so its middle stays
Daggerfall's, and by `top` over the head. Its bottom is Daggerfall's ground line.

Each frame of a class record is moved up or down its canvas so the bare body's soles stand on the bottom row
(`forgeLayers.js` `groundLift`). The forge fits a record's root once, and the soles drift a few rows from it frame by
frame. Daggerfall draws a frame as it was stored, its bottom at the foe's feet (DFU `MobileUnit`); the forge's frames
are rendered, so it stands them there itself. The soles are the lowest row the depth strip names a foot (`solesOf`).
A beast's tail that hangs toward the eye under them lies under the ground, and is cut. Every layer moves with the
body, and so do the body's points (`forgePoints.js`). The tool measures each frame so moved, at every body a look may
wear.

The death and the fallen are laid by `laidOnGround` instead, the body moved down to the canvas's bottom row. The
weapon's mask, the spark's and the depth move down with the picture, and the kept depth says how far (`gap`), so the
points move too.

The picture carries how much bigger than its record it is (`quad`, through the texture door to the upload). The
renderer draws the billboard that much bigger and casts its shadow that big (`renderer.js` `_quadArt`, `drawnQuad`). A
peer's weapon glow and body points are laid on it at that size (`peerForge.js`). The upload also records that size
by the texture's key (`bounds.js` `setDrawnGrow`), and a batch's cull sphere reaches the picture as drawn
(`batchReach`). So the host's cull, the shadow and air replays and the billboard pass answer alike, and no batch carries
a field for it. The capsule and the anchor keep the record's size. Run the tool again when new strips land:
`forge_canvas.test.js` FC6 fails while the table is stale.

A composed frame also marks the pixels its weapon in hand wins (`composeFrame`'s `held`; `heldLayerOf` names the
layer), and the texture door's build keeps that mask by archive, record and frame (`forgeHeld.js`). It keeps the
drawn texel's depth at each pixel too, a byte a pixel along the forge eye's line from the feet (`forgeDepth.js`), so
what a peer wears stands before or behind its painted body (Aura-Armory). The weapon glow
outlines it on a peer drawn as the class sprite (Weapon-Glow). Each store holds 32 MB, about two thousand frames:
every frame of a few looks at once. A read keeps a frame longest, and the least recently read goes first. A frame read
and not kept is composed again by its archive's maker (`forgeHeld.js` `remakeMasks`, filed by `forgeLayers.js`
`frameMaker`), so a frame still drawn gets its masks back.

The forge also writes where each of the Aura Armory's
seventeen points stands in every frame it draws (`tools/sprite-forge/forgepoints.py`). It poses each frame as the
layers do, projects the rig's joints, and marks a point hidden where the bare body lies 9 cm nearer the eye. Each
body's table (`src/systems/studioArt/forgePoints-<body>.json`) is read lazily by `forgePoints.js`, so the armory and
the cape stand on the picture as drawn (Aura-Armory). A class archive is the forge's picture only while the forge's art
is on and no picture of the player's own or a mod's draws it (`forgePoints.js` `isForgeArchive`). Otherwise it has no
points, and nothing is placed on Daggerfall's picture by them. A dressed look's archive is always the forge's.

Each bow a metal is a layer of its own on both bodies (`bow_long_iron` .. `bow_short_daedric`, `layers.py`
`BOW_LAYERS`), drawn in the bow's frames, at rest and in the fall. A look that draws a bow is composed again with each
of them, in an archive of its own: 40000, plus 512 a bow, plus the class archive's number
(`src/systems/studioArt/forgeBows.js`). A foe draws the bow it carries: an Archer with a daedric short bow is
TEXTURE.482 drawn with `bow_short_daedric`, its metal on its weapon table. Its billboard keeps the class archive until
that archive has loaded (`src/characters/enemy/foeWeapon.js` `wieldForgedWeapon`). Its death and its name in a tale
keep the class archive.

The staff has animations of its own on both bodies: `walk_staff`, `attack_staff`, `hurt_staff`, `idle_staff` and
`spell` (`layers.py` `STAFF_ANIMS`), fitted on 486. A mage's look plays them in its records. The class
staff (`staff`) and each metal's (`staff_iron` .. `staff_daedric`, `STAFF_LAYERS`) are drawn in them and in the
forge's own. The axe and the sword are drawn in the spell too. The spark (`spark`) is a layer of its own, drawn in
the spell. The woman mage's archive has a five-frame spell, which holds the last pose (`keys`).

A look that carries a staff is composed again with each metal's, in an archive of its own: 50240, plus 512 a staff,
plus the class archive's number (`src/systems/studioArt/forgeStaffs.js`). A Mage or a Healer carrying an ebony staff
is TEXTURE.486 drawn with `staff_ebony`, as an archer draws its bow. One carrying another weapon draws the class
staff.

Each crossbow (`crossbow_iron` .. `crossbow_mithril`, `layers.py` `CROSSBOW_LAYERS`) is drawn in the bow's frames on
both bodies, in the bow's place, and at rest and in the fall as a bow is. A look that draws a bow is composed again
with each crossbow, in an archive of its own: 57344, plus 512 a crossbow, plus the class archive's number
(`src/systems/studioArt/forgeCrossbows.js`). A foe carrying a dwarven crossbow is its class archive drawn with
`crossbow_dwarven`, in the crossbow's own colours.

Each metal's sword and battleaxe is a layer of its own on both bodies (`sword_iron` .. `sword_daedric`, `axe_iron` ..
`axe_daedric`, `layers.py` `SWORD_LAYERS`, `AXE_LAYERS`). Each is drawn in every animation its class weapon is drawn
in, held and sized as the class weapon is. Each keeps its metal's own colours, so no dye touches it. A
dressed look holds them (below). A metal with a short sword of the owner's has a layer for it too (`sword_orcish_short`,
`layers.py` `SHORT_LAYERS`), drawn wherever its long sword is. A dressed look holds it for a Shortsword or a Wakazashi
(`src/systems/studioArt/forgeShortSwords.js`).

Each metal's dagger (`dagger_iron` .. `dagger_daedric`, `tools/sprite-forge/daggers3p.py`) is a layer held where the
class sword is, in every animation the sword is drawn in, on both bodies. It is the first-person forge's own make of
that metal (`fpdaggers.py`) at its own size, so one dagger is seen from either view, in its long sword's colours
(`fpdaggers.py` `TONE`) and never dyed. A dressed look holds one (below). `layers.py --layers dagger_iron --anims
walk,attack_sword,hurt,idle,spell,death,fallen,parry,warcry,breathe` renders one, about seven minutes a body.

Each metal's mace, flail and warhammer is a layer on both bodies (`mace_iron` .. `warhammer_daedric`, `blunts3p.py`
`LAYERS`). Daggerfall holds a mace in either hand and a flail or a warhammer in both (DFU
`ItemEquipTable.GetItemHands`; the item templates' `isOneHanded`). So the mace is held where the class sword is, in
the sword's animations. The flail and the warhammer are held where the class axe is, in the axe's. Each keeps its
metal's own colours and is never dyed, as its sword and dagger are. Its head is its metal (`metals.py` `LOOK`).
Elven's is gold, adamantium's dark steel in a pale steel sleeve banded gold, daedric's black round a deep red core
(`blunts3p.py` `TONE`). Its fittings and grip are its sword's, its wood brown.

A flail's chain does not swing with the frames: it keeps one rest pose (`blunts3p.py` `CHAIN`). It leaves the
ferrule's eye 40 degrees off the handle and curls 40 more. So in the carry the ball hangs below the handle's end, and
in a blow it stands out from the handle. At a sprite's size it never reads as a mace's head. A held weapon drawn
past its animation's cell has a cell of its own, as any layer does (`forgeLooks.json` `cells`). A warhammer's
head in the carry is one. No look carries one of these weapons yet.

## A person drawn in what they wear

A class look draws its class's own kit over its armour, never Daggerfall's outfit (`classKits.js` `CLASS_ARCHIVES`,
written to `tools/sprite-forge/specs/class-looks.json` by `classLooks.mjs` and read by `layers.py` `LOOKS_OF`). It is
worn as a dressed look is (`wornLook`). Every archive a class foe is drawn from has one. An archive with no fitted spec
plays the records of one whose own lie as its do, frame for frame (`layers.py` `STAND_IN`): 476, 478, 480 and 484 play
482's, and the women's play 481's. A caster's records 20 to 24 play the spell, as the mage's do, and a thirty-record
archive's 25 to 29 the bow. `layers.py --index` writes the looks without rendering.

Each townsfolk archive (`mobilePerson.js` `PERSON_TEXTURES`: a race, a sex and four outfits) has a forged look too: its
race's skin and the wardrobe's own clothes (`characters/mobile/townsfolkKits.js` `TOWNSFOLK`). Redguards dress light,
Nords warm and dark, Bretons in the Bay's colours. Its records are read off its own archive (`peopleSpecs.mjs`,
`specs/people/`): the walk in five views, and the idle, its two frames the forge's one. A person holds nothing.

Each of Daggerfall's placed people (the NPC flat archives, `world/npcFlatArchives.js`) is dressed by rule
(`src/systems/studioArt/forgeStanding.js`). Their role is their faction's, as the Morrowind bodies read it
(`peopleBodies.js` `wardrobeOf`): a knightly order wears the knights' own plate, a temple's priest robes, a mage a robe
and a staff, a noble formal clothes, the street its own. Their race is their place's: on the Bay their region's
(`REGION_RACES`), past it one of the place's own people by their seed (`provinceFolk.js`), an Imperial in the Breton
skin. Their sex is their record's, and their clothes and dyes are one of their role's (`OUTFITS`) by their seed.

The forge's people stand in only for the art the game ships. Where a picture the player chose on the Replacements
pane, the player's loose pack or an attached mod draws what a forged person stands in for, that is drawn instead
(`src/systems/studioArt/forgeYields.js`). A placed person keeps the flat it is drawn as. A class or townsfolk archive
any of whose pictures they draw keeps its own records, with no dress, own moves or forged fall, and a body keeps a
corpse they draw. An Eye of the Beholder body picture the player replaced outranks the dress of their kit
(`src/player/eyeOfTheBeholder/eotbSprite.js` `spriteFor`).

The people's poses are keyed in body space (`people.py` `PEOPLE`): crouched, sat on a stool or a chest or
cross-legged, knelt, begging, lying, leant on a cane, serving, carrying a yoke, praying, addressing someone, holding
a bowl or a book, drinking, dancing, juggling, at the anvil, sweeping and charming a snake. A seated or kneeling body
rests on its lowest point. Each prop (`props3p.py`) is a layer of its own, drawn only in the poses that set it out
(`PROPS_OF`). A child (`boy`, `girl`) is the man's or the woman's body at two thirds the height, the head larger and
the limbs slimmer (`layers.py` `CHILD`). It wears the grown body's garments, in the children's poses alone.
`poseview.py` shows a pose's frames on the bare body before any layer is drawn. `armourview.py --sets Iron,Steel
--body female` shows armour sets worn whole at rest, large and at the sprite's size.

A person's pose is their picture's: Daggerfall's words for it name a smith, a beggar, a dancer or a musician
(`peopleLooks.mjs` reads them once and keeps only each record's frames and pose, `specs/people/npc-records.json`).
Everyone else stands, a mage with a staff, and a knight or a fighter always stands armed. Each distinct look is a
picture of its own, from archive 61000, taken the first time it is drawn once the studio holds every strip of it
(`standingArchive`). `drawnFlat` stands a placed person in it where a room, a dungeon or a town lists them. The
Princes and anyone of no mortal faction keep Daggerfall's picture.

There are 512 such archives. With every one taken, the one asked least recently, not asked for 30 seconds
(`STANDING_IDLE_MS`) and with no picture on the GPU, is given to the new look (`src/systems/studioArt/forgeRecycle.js`).
A person's role is read from the faction table, so a town's or a room's builder waits for it before it dresses its
people: until it is read, at most 4 seconds and only the first time (`forgePeopleIds.js` `standingFactionsReady`). `peopleLooks.mjs` also lists, by body, each layer's
poses that some rule can ask for (`specs/people-worn.json`), so a render draws only those.

A dressed look (`src/systems/studioArt/forgeDressed.js`) draws the same
body in the same records in what a character has: each armour piece in its own metal, the clothes under it dyed, its
race's skin, and its own weapon (`heldWeaponLayer`: its metal's sword, axe or dagger, else the class one of its kind).
A blade held where the class swings an axe is swung as the sword swings, in the axe's records: their canvases cut
under a hundredth of the swing. An axe held where the class swings a sword is swung as the sword is. A staff is
drawn as the class looks draw it.

A bow or a crossbow is held at rest in the left fist. The look's walk, idle and hurt records, and its parry, war cry
and breathing, play their twins at rest (`forgeLayers.js` `AT_REST`) wherever the body draws that bow so. A bow's walk
and idle play its own hold instead (`BOW_HOLD`), once every layer of the look is drawn there. It falls with the body,
and the class weapon keeps its swing in the attack.

Each distinct look gets an archive pair when first asked (`dressedArchive`): its records at an even number past 70000
(`forgeMoves.js` `DRESSED_ARCHIVE`), the forge's own moves at the odd one beside it. Its frames are composed when first
drawn, as the class looks' are. A look is used only when every layer it draws is listed in every animation it plays
(`dressedWhole`); until then the character keeps its class look.

There are 4096 pairs (`DRESSED_KEPT`). With every one taken, a pair is given to the new look: a forgotten one first,
else the one asked least recently that no person and no foe holds, with as many records and own moves
(`forgeDressed.js` `recycledFor`). A block gives an archive away only while the world's renderer is set to let its
old pictures go (`forgeRecycle.js` `setForgeGpu`, set where my own sprite is attached). Everything keyed by the archive
goes first: its masks, its depth, its points, a peer's glow mask and its pictures on the GPU. Frames the old look had
past the new one's are registered as nothing, so no old frame shows under the new look.

A class foe is dressed at its spawn (`characters/enemy/foeWeapon.js` `wieldForgedWeapon`, which every foe host
already calls): its rolled pieces as rolled, and its class's own clothes in every slot they leave empty
(`characters/enemy/classKits.js` `CLASS_KITS`, worn by `foeBodies.js` `foeSpriteDress`). So each class reads apart at a
glance: a mage's hooded robe, a knight's surcoat and cloak, a ranger's hooded cloak, a bard's tunic. The roll and the
loot stay Daggerfall Unity's, which dresses every class alike (`enemyEquipment.js`). A foe of no class takes the
shirt, legs and shoes the Morrowind lane gives it (`FOE_WARDROBE`). Its race is a Bay person's, seeded by its kind and
its pieces.

A dressed foe falls in its own dress (`corpseMarker.js` `corpseFlatOf`), and a posted watchman in his
(`cityGuards.js`). A fallen player lies in their dress (`remotePlayers.js` `dressedCorpseOf`), the weapon worn if they
died with it put away; with no whole look, as their class sprite's own body, fallen (`corpseTextureFor`). Each keeps
Daggerfall's corpse only where the studio has no fall for it.

A Mage or a Healer is dressed too. Each piece a foe can roll, in each of the twelve sets (the helm, the pauldrons,
the cuirass, the greaves, the boots and the face under the helm), and the shirts, legs and shoes it can wear under
them, are drawn in the staff's animations as well. Its staff stays in its hand; a sword it rolled is worn sheathed.

A dressed foe's stand loads its dressed look, never its class look (`foeWeapon.js` `standingTexture`, which the street's
pool awaits). The class archive's file is read alone, for the billboard's size (`dataPipeline.js` `getTexture` with
`pictures: false`), and its own moves are not warmed. The billboard then draws the dressed archive from its first frame.

A peer's copy of a street foe holds no loot and no kit of its own (`puppetEntity`): its owner's grant holds its body.
Its sprite is dressed off the kit its owner streams (`lw`, read by `foeBodies.js` `applyWireLook`): the very pieces
its owner's sprite was seeded by, so it is the same person in the same clothes (`puppetGear`). A new kit, or a new
weapon (`w`), dresses it again. Until the kit comes it draws its class look.

### The players

The players are dressed as a foe is, with the forge's art on (`src/systems/studioArt/forgePeople.js`). A person is drawn
on the class body whose records fit their right hand: the Archer's for a bow or a crossbow, the Mage's for a staff,
the Warrior's for anything else (`personClassOf`). It is that class's archive in the person's own body, in their race
and in each piece they wear (`personArchive`). DFU draws no player in the world, so this is the game's own.

My own sprite wears my kit as drawn: a hidden cloak is not worn (`eotbBody.js` `playerPerson`). Another player wears
the kit their look carries (`src/net/peer/peerDress.js`, `peerStubEntity`), as a walker or a class sprite. Each is
drawn in the body chosen for the Layered Gearing Skin, else their own; every garment is drawn on both bodies. A beast
form keeps its own sprite. Each look is composed whole before it is drawn (`createDressing`), and the look before it
stands until then. Where no look is whole, or the art is off, the sprite is drawn as before.

A person's look grows a class foe's with what a player does (`src/systems/studioArt/forgePersonLook.js`
`personDressLook`). The weapon in use is drawn in the right fist and the other worn (`leadSlots`). One rule names the
hand, for my sprite and for the others' (`dressLead`), from what the wire sends: a pair follows the hand that struck
last, between blows too (`ah`, the rig's `pairLast`), the right before its first blow; else the hand H leads with
(`lh`). A bare fist holds nothing and jabs (`thrust`).

The forge draws five views, and the game mirrors three of them for the other side, so a mirrored picture shows a
left-handed body. A person's worn records seen from a mirrored view are drawn from a twin record of their own
(`src/systems/studioArt/forgeMirror.js`). The twin wears each hip piece at the other hip (a sword's, a dagger's or a
Pistolet's `_l`), so the mirror lays it back at its own hip. A record with anything in hand, a torch, or a piece with
no twin (the quiver, a weapon on the back) keeps the plain mirror. The dress never takes Beholder's Mirror string
after a swing (`eotbSprite.js` `spriteFor`): that flip turns the mod's own art alone.

A one-handed blade with a shield plays the guard, the march and the slash, and blocks when struck. A one-handed blade
or a mace alone cuts with the same slash, the free fist up; a claymore or a dai-katana keeps the class's two-handed
swing (`ONE_HAND_MOVES`). Two blades held as a pair play the twin
moves, the left sheath empty, the left fist holding its own weapon where the studio draws it (`<layer>_l`), else the
class sword.

A torch lit in an empty left hand (`torch`, `06-Systems/Handheld-Torches.md`) is held beside one hand's weapon or a
bare fist. With the weapon drawn it is held up where a shield is: the guard, the march and the slash, a bare fist
cutting too. With the weapon put away, the idle, the walk and the hurt are the bow at rest's, the fist carried ahead.
Each such record answers for the move it stands for (`as`, `personMove`).

The dressing keeps the look it showed before, so a pair turning between its hands never composes again. A class
sprite that turns to another look on the same class's records keeps its unit, so a swing begun under one look ends
under the other (`remotePlayers.js` `_syncMobilePeer`).

Every look wears its weapon put away (`forgeLayers.js` `lookAs`, `worn: 'sheath'`): the idle, the walk and the hurt on
the class records' own canvases, so nothing moves when the weapon is drawn; the cast with the hands free; the death and
the fall. A shield is slung on the back, and stays there beside a weapon its moves do not hold: an axe, a Pistolet or
a crossbow.

The tables map to them (`eotbDressed.js` `personRecord`): Idle and Move, and
a spell readied, wear the weapon while it is put away (a low ready stance plays them drawn too); the cast is the
player's own (`cast`, below) where the body draws it, else the class's spell; Death is the death once dead, run at its own pace to the body lying (`FORGE_DEATH_FPS`), else a flinch for a
quarter of a second, the hurt (a block behind a shield). My own sprite flinches as another player's does, in a class
skin too while the forge's art is on (`flinches`): a blow is the health falling (`eotbDressState.js`). A gun's reload plays over its ready and its walk while it runs: mine at
the rig's share, a peer's from its shot's end at the gun's own law (`peerRiders.js` `walkerReload`). The body's moves
lie over these where the look draws them (below).

In the saddle a person has a look of its own (`mounted`): the three mounted moves, the weapon worn, the horse in its
look, dyed on the 3D horse's texels (`composeFrame`, "The horse and the rider" below). Both hands hold the reins, so the weapons
are worn with the right hand's at the right hip, mine and the others' alike. It is drawn at a body's own size, not the
mounted sets' (`spriteSize`). A cart off its bench plays the mounted tables, so it wears this look too; a dragon's
rider is the dragon's own art, and a saddle look left from a horse is never drawn on it (`lookShown`). A fallen player lies in the look they walked in, their hands as they last stood
(`peerBodies.js` `peerDressHow`).

### The body's moves

A person's look plays nine moves of its own, drawn as Drawing the body's moves (below) says, five views each on a cell
of its own (`forgeBodyMoves.js`): the run (`run`, 4 frames); crouched still (`crouch_idle`, 1) and walking
(`crouch_walk`, 4); the jump (`jump`, 3: rising, at the top, falling); the hang (`hang`, 1), the shimmy along a lip
(`shimmy`, 4), the climb up a face (`climb`, 4), the mantle and the vault (4 each). The run, the crouch and the jump
are drawn with the weapon held and with it put away; the climb with it put away alone, as the hands are on the wall.

A look plays a move, held or worn, only where every layer it stacks there is drawn in the index and both its strips
are listed (`bodyMovePlays`): its body (a beast race's own), its hair, every piece worn (a sheath, a scabbard, a slung
shield and a quiver too), the weapon in hand and the left fist's. A bow or a crossbow is held in its own sprint alone,
so a look holding one plays the other moves worn alone. `personArchive` hands the studio's listing to `personDressLook`, which adds each move drawn
whole after every other record (`bodyMoveEntries`). A move half drawn is left out: `dressedWhole` never asks for one,
so the look keeps its whole archive and shows the picture it shows without the move. A class look's own list never
carries one in (`dressedLook`), and the look's key follows the moves it plays.

Held, a gun's run is its own sprint, a crossbow's its own port arms and a bow's its own sprint (`bodyMoveDrawn`,
gunplay.py `RUNS`, `forgeLayers.js` `BOW_RUN`).
Each plays as the run (`as`), so the player, the others and a running foe ask for it by that name.

Which move shows is one law for my sprite and the others' (`eotbMoves.js` `spriteMoveOf`), read off the motion bag
(`motor.js` `motionBagOf`) or a peer's pose. Swimming or levitating, none. A climb in flight shows its kind on the
move's clock: a mantle and a vault their own, a lower the mantle played backward, a catch the hang, a corner one round
of the shimmy, a leap the jump in thirds, a wall run the climb. Hanging, the hang, or the shimmy while the last step
moved the body along the lip; on a face or the classic climb, the climb, its first frame while the body is still.
The shimmy and the climb loop once a second (`MOVE_LOOP_S`).

In the air off the wall, the jump: rising over 1.5 m/s up, falling past 1.5 m/s down, else at the top
(`JUMP_TOP_SPEED`). Crouched, the crouch, walking while it moves. Running and moving, the run; a crouch keeps its own
walk. The run plays on the walk's frame clock, which a run halves (`eotbBillboard.js` `speedMod`).

`personRecord` lays them over the tables in order: the death; the saddle; the climb over any table; then the run, the
crouch and the jump over the idle and the walk in each stance `chooseTable` answers, held while the weapon is out, worn
while it is put away or a spell is readied. An attack, a cast, a reload and a flinch keep their own pictures, and a
move the look does not draw leaves the table as it was. A crouch drawn crouched stands on the feet, never sunk by half
the capsule (`eotbBody.js` `place`). A hang and a shimmy hang with the hands at the lip, 1.8 m over the feet, and a
climb with them at the reach the climbing body's hands rest at (`bodyMoveLift`); every other move stands on the feet.

Another player's walker reads the same law off their pose (`peerMoves.js` `peerSpriteMove`): the run (`mv` 2), the
crouch and the air as their own sprite chose them (`ca`), the climb off `cl` and `ck`, a move's clock rebuilt as the bodies rebuild it
(`PeerClimbTrack`), and a shimmy or a climb when the feet moved along the wall since the frame before. It stands where
mine does (`peerRiders.js` `figureLayer`). The class-sprite peers draw none of them.

### Actions on the move

Each blow, the bow's shot, a gun's shot and reload and the cast is drawn again on the move (`onthemove.py`): the walk's
hips and legs under the action's chest, arms and head, the spine turned so the chest keeps the action's turn and half
its lean (`LEAN`; a lunge's full lean bows the body over straight legs), and what is held carried with it. The hips go
the walk's way, and the action keeps its own fit, so the bow's shot matches its standing frames. Keyed arms (a thrust's,
both hands') are laid again on the walking body (`blows.struck`), so a thrust's point still drives level.

One stride runs over the action's frames, so a blow is struck from the stride at the walk's height. The legs walk as the
weapon walks: the bow's shot in the bow's own walk, a gun's in its walk at the ready. A layer is drawn on the move
wherever it is drawn in the action (`layers.py` `weapon_anims`). Each is named for its action and `walk` (`over1hwalk`,
`gunreloadwalk`, `castwalk`); the bow's shot is `bowshotwalk`.

A person's look gains each action on the move its art draws whole, five views each, after the body's moves
(`forgeOnTheMove.js` `onTheMoveEntries`, `playsOnTheMove`): its blows' strokes (never one the thrust stands in for),
its gun's shot and reload, its bow's or crossbow's shot, and the cast with the weapon worn. The dress plays one while
the body walks (`personRecord`, `moving`: my body's `!last.stopped`, a walker's `peerMoving`). Standing, or where it
is not drawn, the action plays as it stands. A foe stops to strike and plays its own.

### Memory

Every picture the forge composes is registered `readOnly`, as DFU imports a mobile's pictures
(`TextureReplacement.GetMobileBillboardMaterial`). Once a frame is uploaded its CPU copy goes. A frame asked again after
its GPU copy was evicted is composed again (`textureReplacement.js` `letGoTexture`), a class archive's too, never the
classic record in its place. A dressed look that no living billboard draws, and no stand is loading, lets every picture
go at once (`foeWeapon.js` `sweepDressed`, `forgeDressed.js` `forgetDressed`). Asked again, it is registered afresh
under its own archive, so its frames are composed together again.

A registration moves the texture tiers' epoch of the archives it adds to, and of no other (`textureTierEpoch(archive)`),
so a scene asks no other archive again when a foe's look is registered.

An archive's frames are composed together, an animation at a time, so each strip is decoded once an archive
(`forgeLayers.js` `composeGroup`). A strip that will not load is not kept, and the next frame that needs it asks again
(`forgeStripsOf`). A frame that stacks a listed strip that would not load fails whole, so the texture door keeps none
of it and builds it again when it is asked again. The forge's archives compose one at a time (`setForgeLanes`). Two at once, each with
strips of its own, changed a hall's metal under a tenth faster and held 100 MB more.

## The wardrobe and the armour sets in layers

Every garment Daggerfall's players wear is a layer of its own on each body (`tools/sprite-forge/clothes.py`), and so
is each piece of each of the twelve armour sets (`armour.py`). Daggerfall's own sprites show how a cloak hangs; every
garment's design is the forge's own.

- **What clings** is the body's own surface a few millimetres out, cut cleanly along the garment's edges and skinned
  with the body's weights (`clothkit.py` `Shell`). Its edges are rolled, and its folds lie where the cloth bends or
  gathers. At the armpits and the crotch its weights bridge the crease, so the cloth never follows the skin into it.
  The bridging is the body's once, so every garment over one point moves alike. Posed, the cloth is set back out to
  its rest distance wherever skin comes nearer (`keep_out`), so a bent elbow or a rising thigh never shows through.
- **Floors.** A garment stands a cloth's thickness clear of everything the game lets be worn under it in a lower
  band (`clothes.py` `unders`, `reach_of`; the slots are the game's own, `gametables.py`). So a shirt swells over
  breeches and a vest over a shirt, and no lower garment shows through.
- **What hangs** - a skirt, a robe's skirt, a tunic's, a hood, a bell sleeve - is made again each frame
  (`drape.py`). At each station down it, the cloth lies round the hull of what it hangs over, never narrowing faster
  than cloth falls. A stride pushes a skirt out, and the cloth never cuts what it covers. The middle it lies round is
  smoothed down it. What it clears is each hull widened over its neighbours and smoothed, so no band runs across the
  cloth.
- **Skirts.** A skirt hangs over the hips and legs below its own top at rest, never over a torso leaning out over
  it, and over the feet only where its hem reaches the ankle. Its waist hugs the waist: its top rows are neither
  widened nor smoothed toward the hips below, and its band closes round the hips alone, so a thigh thrown up lifts
  the cloth below it. A belt or a cord draws a skirt's top in (`cinch`), and a gown's is gathered close. A robe is
  heavy wool: it falls back in sooner below a knee (`fall`), with a small flare.
- **A leg thrown out.** Below what it lies on, a skirt hangs free at most 4 cm (`drape.py` `HANG`), as from a knee
  in a stride. Past that its cloth is spent: under a leg kicked up in a hurt, its hem rises to the foot and runs to
  the other foot, as Daggerfall's robes do, never a curtain to the ground. What it clears is widened a row down, so
  over a leg thrown out it never swells past it.
- **A short skirt in the body's moves.** A skirt whose hem stops above the knee (`drape.py` `rides_up`, `RIDE_ABOVE`)
  rides up in the moves that spread the legs (`RIDE_UP`: every body move but the hang and the shimmy). There it is
  drawn at 35% of its length (`RIDE_KEEP`), the same in every frame. Laid round both legs it would stretch between
  them, and cut by each frame's stride it would jump from frame to frame. A skirt to the knee or below hangs as it
  always has. Where it rides up, its strip's and its cloth's keys carry the law (`layers.py` `ride_tag`); every other
  strip keeps its key.
- **Panels.** A loincloth's or a tabard's panels are cut apart (`Skirt` `panels`): the cloth between them is left
  out, so the legs show at both sides. A panel hangs over what lies behind it alone (`drape.py` `sector_reach`), so a
  leg thrown to the side passes it by, and it hangs its full length between the legs.
- **The long skirt** (`clothes.py` `LONG_SKIRT`) is cut as Daggerfall's townswomen wear theirs: fitted to the hips
  and seat, falling straight to the lower calf with no flare, its folds soft. A stride steps out from under its hem, where
  a hem to the ground would have to cover the back foot and tent. The slit skirt is cut the same.
- **Cloaks** are cloth (`cloth.py`). A cloak is cut flat, a share wider at its hem than across its shoulders
  (`fullness`), and sewn round the foot of the neck. Its yoke lies on the shoulders at every key, each column laid as
  a chain from the collar, so it covers them; its foot lies on the shoulder blades, so it hangs between the arms
  (`Cloak._yoke`). Below the yoke the cloth falls under gravity. Its lengths hold hard against stretching and soft
  against crushing, so it folds. It lies only on surfaces open to the air (`cloth.outside`), never on skin folded into
  a bent joint. It is cut once, on the body standing (`layers.py` `CUT`: the idle's first key), whichever move a run
  carries it through first, so a cloak is the same cloth in every strip.
- **A cloak in motion.** Before a frame is drawn it is carried through the animation's keys in that view (`layers.py`
  `swing`), in the chest's own frame, since a sprite's fitted poses turn the torso far more than a walk does. Half its
  gravity is the chest's own down, so it stays along a body leant far over. It comes to rest at each key, so a frame
  shows it hanging.
- **Astride.** On horseback a drape lies over the horse (`drape.py` `hang`, `horse_points`). Each column of a skirt
  is laid from its band in its own upright slab, taut over the top of the rider's legs and the horse's back, saddle
  and bags below it, then straight down past the last of them. So a skirt parts over the saddle and falls down each
  flank past the knee, never under the belly. Near where it is sewn it climbs over a pommel or a cantle (`LAP`,
  `RISE`), so a panel lies over either. Past that, where the top ahead rises (the horse's neck), the cloth gathers
  (`CLIMB`), and holds its neighbours' hems up (`SPREAD`): a long skirt's front rides up over the knees.
- **A cloak astride.** Its first guess is laid the same way down the back and over the rump, and its carry keeps it
  off the horse's hide above the legs and the saddle (`horse_points`), blowing back at a walk or a gallop (`PACE`).
  Belt tails are laid the same way. Whatever else hangs is lifted clear of the horse (`ride_clear`).
- **Hoods** are roomy, rise behind to a soft peak, and stand forward round the face, so the face lies in their
  shade. A cloak's hood spreads over its yoke as a short mantle (`MANTLE`).
- **Gloves.** A glove is each hand's open and closed mesh 2.5 mm out, shown and moved with its hand, as a
  gauntlet's glove is (`clothes.py` `glove_covers`), and a cuff up the forearm. A belt hung with pouches lies over a
  robe's skirt (`ORDER` `pouch`).
- **Drapes and the arms.** Over the arms and feet a drape hangs clear of the clothes worn with it (`envelope`), since
  there no order weighs. A skirt lies just inside a hanging arm, and a bell sleeve is sewn to the sleeve under it.
- **Each band** lies outside the one under it: tights, then trousers, boots, shirts, tunics and vests, then belts.
  Each garment is three layers: its shells (`<garment>`), its drapes over the body (`<garment>_drape`), and its drapes
  over armour (`<garment>_plated`), which hang clear of every armour set at once, the guilds' and their pauldrons
  included (`layers.py` `envelope`), and of what the game lets be worn under the garment (`hang_over`). A drape names
  that by its copy on the envelope (`<garment>_under.001`) or by its name before the copy number (`drape.py` `named`).
  A cloak has two more:
  `<cloak>_skirted`, hung clear of a skirt that falls to the ankles, and `<cloak>_plated_skirted`, clear of such a
  skirt over armour.

### The wardrobe's cloth

The wardrobe's cloth is drawn as Daggerfall draws its robes and cloaks at a sprite's size (`clothes.py`
`cloth_material`). It is matte, in the armour's broad painted folds (`fabric.py`): rings at the knee, the ankle and
the elbow, falls down the thigh and slack across the belly. Each shell keeps where it lies on the body (`body_at`), so
its folds stay put as it moves. A drape's folds are its own shape. The tights and the Khajiit suit are skin-tight and
take no painted folds (`worn` `painted`), so they are as smooth as Daggerfall's tights. The cloth is darkest where it closes round itself
(`fabric.py` `occluded`): between a skirt's folds, under a belt, inside a hem. It has no weave, mottle, sheen or seam,
since each would only speckle once graded.

A few garments are patterned in an accent colour, which takes no dye (`clothes.py` `LOOK`): the formal and reversible
tunics in diamonds, the Dwynnen surcoat in chevrons, the formal eodoric in a grid. The tunics' diamonds are a few
texels across at a sprite's size (`PATTERN_SCALE`); finer, each breaks into a lone gold speck. A pattern is read from
a mesh's rest position. A drape's rest spans about a metre down it (`drape.py` `REST_SIZE`), so on a skirt a quarter
that long a weave's rows close up into stripes. A woven tunic's skirt therefore spans its own length and the hips'
round (`tunic` `woven`), and its diamonds match the body's.

Its light is mapped share for share onto Daggerfall's mages' robe and cloak (TEXTURE.486, 485; `CLOTH_GRADE`). A
tenth falls in the black of their deepest folds and most of the rest low on the band, with the lit tops near its head.
Each texel then lands on the nearest step of their clothing band (`CLOTH_BAND`), grey at that step for the dye.
Darker than the band's foot, in a crease or patch of three pixels or more (`CREASE`), it is shadow: kept in the
palette's blacks, which no dye touches. A lone dark dot stays on the band's foot. An accent's cloth takes the same
grade in its own colour, and the clothes' leather takes the armour's (`LEATHER_GRADE`). A formal cloak's fur is a
soft collar over the shoulders, swelling in lumps (`drape.py` `Fur`); hooded, its hood is the fur, as Daggerfall's
are.

Every garment takes its item's dye, its leather too (the owner's). This departs from Daggerfall, which draws its vest,
sash, kimono, trousers, breeches, Khajiit suit, straps and footwear in fixed colours, outside the band DFU's
`ImageProcessing.ChangeDye` swaps. Shoes, boots, sandals, belts and straps are leather in the dye's grey (`hide`),
creased as leather is. Gilt, fur, soles, buckles and embroidery keep their own colours. Where a woman's garment is cut
otherwise, she wears her own (`clothes.py` `WOMAN`): her vest unlaced, as TEXTURE.235 draws it.

The grade lies between the robe and the cloak, so the mages' looks step their dye (`layers.py` `SHADES_OF`): the
man's robe one step down its ramp, the woman's cloak two up, her top three down and the belt three down.
`layers.py --set wardrobe --ungraded` renders the cloth in its own light, so the grade can be measured again when the
cloth changes.
- **Each armour piece** is a layer, `<piece>_<material>`, and the set's padding is `under_<material>`.

### The armour's look

Each set has its own make of each piece, and no two sets share a piece's design (the owner's). A make lives in
`armourmakes.py` (`MAKES`, by set and piece). `armour.py` fits a set to the body (`Fit`), gives it its materials
(`palette`) and draws its under-suit and yoke. Where a set has no make of a piece, `armour.py`'s shared builder draws
it from the set's `STYLE`, and only that set wears the builder that way. Makes share only the kit's solids
(`armourkit.py`) and a few shapes: a hoop, splints, flutes, scallops, a disc, a blade, a wrap and a cuff.

A make is told by its outline and its broad masses. A pixel is 1.6 cm, so a splint, a band, a flute, a fur roll or a
blade is two pixels or more across. A set's own dressing over its gauntlets' hands is in `HANDS`: studs, a bar, a
leaf, a gear, spikes, claws or gadlings. Every pauldron is fitted to the shoulder (`Fit.shoulder`): across, the torso's
flank out to the arm's top; front to back, the arm's own depth a little over, never the chest's, so none swells seen
from the side. On the woman the hip lame follows her body and is cut up behind over her seat.
No set hangs a loin cloth from its belt (the owner's).

`armourview.py` draws sets at rest from the views asked, large and at the sprite's own size side by side, for judging
a design before any layer is drawn. Its metal is tinted near the set's colour, never graded or dyed.

Leather is a hunter's boiled leather. Its cap with ear flaps and its strapped jerkin under a fur collar are the shared
builders'. Each shoulder carries three stitched lappets hung over the arm, held by a buckled strap. A stiff flared
cuff sits over a bracer buckled twice. Leather is wound round the shin in a puttee under a padded knee, and soft
boots stand under a roll of fur (`fleece`).

Chain is a hauberk and its coif. The hauberk's hem and sleeves are cut in round dags bound in leather (`scallops`). A
mail tippet over the shoulders is dagged the same, its middle on the chest and its sides on each shoulder, so a raised
arm carries its side up. A belt's end hangs down. The forearms are mail under two leather bands and a stiff leather
cuff. The chausses are cross-gartered under a boiled leather knee, over low leather boots buckled at the ankle.

Iron is the north's crude iron, hooped and splinted over mail. Its helm is a spangenhelm: a cone framed by four
riveted ribs from a broad brow band to a knob, a nasal, and bone horns (`S_HORN`) collared in iron at the root. The
cuirass is hoops round the body, each lapping the one below, a leather strap down the front and the back, and a
riveted iron collar. The arms are hooped to the elbow, a disc over each elbow.

Iron's shoulders are angular lames, never round: each flat across the shoulder's top and folded hard down the front
and back. The top lame is broadest from the neck out, and each under it lies lower and further out. Their feet are
rolled, a leather strap is buckled down their middle, and fur shows at the neck. Splints run down the forearm and the
shin, strapped on. A round riveted disc covers each knee. Heavy boots are shod in iron, a strap buckled over the
instep. Studs stand on the knuckles.

Steel is plain polished plate, well made. Its helm is round, a nasal in place of cheek plates and mail hung from its
rim (`aventail`), so its profile reads as a face, a keeled comb along its crown and a band round its brow. Its breastplate swells over the chest and is keeled down its
middle, its edges rolled bold, a raised rib across its top in a V, and the back is ridged down the spine. A plackart
arches over its foot, buckled straps join breast and back at each flank, a gorget of two lames stands at the neck, and
a fauld of three rolled lames hangs under a narrow belt, a culet over the seat and a small tasset over each thigh.

Steel's pauldrons are spaulders of lames: a small cap with a rib across it, four lames stepping down the arm, each a
little broader and lapping the next. The arms are jointed at the elbow: a ridged rerebrace flared under the pauldron,
a lame above and below a pointed cop with a leaf of a wing outside. The vambrace is keeled, strapped above the wrist,
over a short rolled cuff, and a bar crosses the knuckles. A round knee cop,
fanned outside, stands over a smooth shin arched under the knee. Its boots are cuffed.

Silver is Daggerfall's medium fighter (TEXTURE.488) made silversmith's work, fluted and scalloped. His helm is a
burgonet in the dark plate (`S_SHADE`): a tall comb from the brow over the crown to the nape, its edge rolled bright, a
peak over the eyes, broad cheek plates rimmed bright and a neck guard of two lames. His breastplate is the dark plate,
round to his flanks and swelling to a low peascod, his back left to the mail. It is fluted in a fan from the waist up
to the collar, its foot cut in lobes and rimmed bright, over two dark lames to the belt.

Silver's shoulders are broad plates fluted out from the neck, their edges cut in round lobes (`scallops`), each with a
haute-piece standing by the neck. His arms are bare to a dark bracer fluted down its length, rimmed bright, its
cuff's lip lobed. A knee cop is fluted like a shell over a fluted shin, its top lobed. His boots' cuffs are lobed and
his toes long, pointed and fluted down the instep.

The woman's Silver is cut as Daggerfall's woman fighter wears it (TEXTURE.487, `STYLE`'s `woman`): a V to her breast,
her shoulder plates drawn to a point, dark fluted plates on her thighs and a plate over her seat. Her burgonet carries
bone horns rising in a crescent.

Silver's ramp starts at a light blue-grey, so metal left under the band would jump from light silver straight to
black. Its own grades (`armour.py` `SET_GRADE`, laid over the run's for its layers alone, `layers.py` `set_graded`)
keep its mail and its plate's mid shade on the band, so only its deepest shadow is black. Its breastplate and her
thigh plates are half its plate's grey under a soft sheen, dark as Daggerfall's are.

Elven is gold, our own departure: Daggerfall's elven ramp is silver's pale white. Its metal is not dyed but graded
straight onto the palette's own warm golds (`SET_GRADE`), umber in its shade, amber gold, a pale glint, apart from
dwarven's yellow; never grey, so the game lays no dye on it. Its trim is darker than its plate, so each rim and crest
draws a line between the plates.

Elven's helm is drawn up to a peak under a crest, with two plates swept back along each
side and broad cheek guards drawn forward to a point. Each shoulder is three curved lames layered like leaves, the upper lapping the lower,
each wrapped round the shoulder and drawn at its foot to a leaf's point swept back, a vein raised down its middle, a
spiral on the topmost. Three ridges run in a V down the breast (`chevrons`), and a spiral boss on a dark disc marks each forearm and knee
(`spirals`). Its arms are full plate. Its dark red tunic shows on the thighs between the cuirass and the knee, with no
tassets or cuisses. The tunic and the belt are graded onto the palette's copper (`SET_GRADE`), never salmon.

Elven's limbs are leaves. Three leaves lap down the outer forearm, each pointing to the wrist, a spiral behind the
elbow, and the cuff is drawn to a leaf's point over the back of the hand, where a leaf lies too. A knee plate is drawn
to a point above and below round a spiral, the shin ridged in a long S. The boots' fronts rise to a point, their toes
curl up, and a leaf is swept back off each ankle.

Dwarven is bronze, our own departure from Daggerfall's lemon dwarven ramp. Its metal is graded straight onto the
palette's bronzes (`DWARVEN_BRONZE`): a deep brown in its shade, bronze across most of it, pale brass on its tops.
Its plate renders in a narrow band of light, so the ramp's steps lie close together. Never grey, it takes no dye.

Dwarven is bronze over near-black cloth, the plates standing apart from the dark (the owner's reference). Its helm is
closed under a tall crest, a wedge from the brow over the crown and down behind, a grim faceplate under it: a heavy
brow over a dark slit for the eyes, a ridge down the nose, a grille of bars over a dark mouth, the cheeks flared out.
A collar of three stacked rolls stands round the neck. The breastplate is broad, two bands raised across it, a strip
down its middle studded either side, two banded lames under it, a broad dark belt under a bronze buckle plate. It wears
no skirt: its dark under-cloth (`under`, `sash`) shows on the thighs and the upper arms.

Dwarven's pauldrons are rounded, a cap over two lames, studs along the cap's rim and its outer edge swept up behind
into a horn of plate. A cop covers each elbow. The vambraces are bulky, banded twice, flared over the elbow and drawn
up behind it to a point, over a flared cuff, a gear on the back of the hand. A square knee plate is bordered and
bossed over a tall square greave, flared under the knee, ridged down its front and banded over the ankle. Blocky
boots stand on a thick sole, banded at the top and the ankle, a plate over the instep and square toes.

Daedric is blackened metal, our own departure from Daggerfall's bright red ramp. Its metal is graded onto the
palette's near-blacks (`DAEDRIC_BLACK`), black through most of its light and a dull warm grey only on its brightest
glints. Its trim is a bright metal (`FINISH`), so its rims, the feet of its plates and its mask's beak catch that
pale light over the black. Red shows only between its plates, a dull deep crimson dimly lit (`seam`): bands under
three plates layered in a V down the breast (`vplates`), and between the ribs of a spine down the belly
(`belly_spine`).

Daedric's helm is shut: a mask wrapped past the ears and over the jaw (`mask_wrap`, `mask_low`), a pale beaked plate
down its middle (`beak`), a guard behind down the neck (`neck_guard`), two spikes swept back off each side
(`helm_spikes`) and a crescent of thick horns rising over the crown. Its pauldrons are four bands layered over each
shoulder like a wing's feathers (`blades`), each draped down front and back. The lowest reaches past the arm; each
above is shorter, its solid claw curling higher up and out. Spikes stand off the elbows.

Daedric's limbs are faceted. A seam glows round the wrist under the vambrace's two swept blades, over a toothed cuff;
spikes stand on the knuckles and a claw off each finger. A horn curves forward off each knee, two blades sweep back off
each shin, and a seam glows under the knee. The boots' tops are toothed, three claws reach off the toes and a spike off
the heel.

Mithril keeps Daggerfall's mithril dye, its plate grey for the game to lay that ramp on. Its own grade (`SET_GRADE`)
lays most of its light on the ramp's slate blues, so its polished breastplate, a brighter shade plate (`FINISH`),
and its glints alone reach the bright blue, and only its deepest shadow reaches the ramp's blacks.

Mithril's helm is tall and round, shut by a broad dark visor from the brow to the jaw behind a narrow plate (`slit`,
`beak_w`), with thin feathers fanned up and back off each side (`feathers`) and a high collar. Its breastplate is
smooth, ridged and drawn down to a point over the belly (`breast_point`, `breast_ridge`), a small pointed emblem at
its top (`emblem`), lames in a V under it (`vplates_at`). Its pauldrons are two bands (`blades`, no `claws`): the
lower a broad wing drawn to a point past the arm, the upper a cap with a lip standing by the neck (`flange`).

Mithril's limbs are slight and feathered (`feathers`). A slender vambrace carries a fan of three feathers swept back
from the wrist. A narrow cuisse sits over a small knee with a feathered wing off its outer side, and the shin is drawn
up to a long point over the knee. Its toes are long and pointed, two feathers swept back off each heel.

Adamantium is polished steel in its own colours, our own departure from Daggerfall's dark adamantium ramp. Its metal
is graded onto the palette's whole blue-grey run (`ADAMANTIUM_STEEL`), the run that ramp draws its dark third from,
carried up to its palest. A third of its light lies in black and half under the run's dark third, so only its lit
faces and glints reach the pale steels, as the reference's chrome is lit. Each step is a little blue, never grey, so it
takes no dye. The plate facing the viewer lies in the run's dark third, not its blacks, so the shapes on the breast
and belly read. Its breastplate is a brighter shade plate (`FINISH`), and the lames under it are its darker trim
(`dark_belly`), so the chest's plates read over a dark waist.

Adamantium's helm is smooth and closed, a comb raised from the brow over the crown to the nape, its faceplate opened
in a dark T (a slit across the eyes and a slot down to the chin, a ridge either side of the slot) under a pale blue gem
in a ring, lit in its `seam` colour, a bevor round the jaw. Its breastplate is muscled, with a ridge down its middle
(`breast_ridge`). A plackart over its foot arches up into it to a point and comes down to a V over the belly
(`plackart_point`). Lit as the breastplate and stood proud of it (`bright`), its arched top catches the light and its
foot casts a shadow. It has tassets, a round buckle and a dark slate under-cloth.

Adamantium's pauldrons are rounded caps, each foot turned out in a broad flared brim like a bell's lip and rolled bold,
a low comb along the crown with a gem in a ring at its front, two lames under each flared the same, smaller. The arms are a rerebrace keeled
outside under a raised band, a domed cop over the elbow with a ringed fan outside, and a keeled vambrace drawn up
behind the elbow, banded twice above a rolled cuff, a thick roll over the knuckles.

Adamantium's legs are swollen. A heavy cuisse sits over a great domed knee, and the shin is
flared under the knee and ribbed round. Broad sabatons of three lames end in toes spread like a paw, a thick roll
round the ankle.

A breastplate drawn to a point (`breast_point`, mithril's) has the first lame under it cut to sit beneath that point
(`_lames` `crown`), so no lame shows through it.

Ebony keeps Daggerfall's ebony dye, its plate grey for the game to lay that ramp on, from black to a dull grey. Its
own grade (`SET_GRADE`) keeps most of its light in the ramp's blacks and dark greys, so it reads as black steel. Only
its rims, its bright trim (`FINISH`) and its glints reach the ramp's top, as the reference's silver edges do.

Ebony's helm is tall. Its front is one lit plate run up over the crown with a thin bright ridge down its middle, its
foot drawn down to a point between the eyes (`brow_v`), over a face all black and wrapped back to the ears
(`mask_dark`). A long thin blade of the bright trim rises up each side from the jaw, bowed out with the helm and on
past the crown to a point (`cheek_blades`), framing the dark face.

Each ebony shoulder is one broad plate (`scythe`): it stands high by the neck, curves over the shoulder draped front
and back, and sweeps out past the arm into a long point turned a little up. Two shorter plates under it run down the
arm, each drawn to a point of its own, so the shoulder reads as a fan of blades.

Ebony's breastplate is dark (`FINISH`'s fourth). A shield of the bright trim runs down it from the collar (`emblem`: its breadth, its length, its drop),
broadest a third of the way down and drawn to a point, ridged down its middle, over three chevrons on the belly
(`vplates`). A ring stands on its dark belt for a buckle (`buckle`). Its tassets are drawn to points over the thighs
(`tasset_point`).

Ebony's limbs are cut to points. The cuff is drawn up the outer forearm to a long point, one blade swept back off the
elbow, a fin down the back of the hand. A knee plate is drawn up over the thigh to a point, the shin ridged bright
down its middle into it. The boots are cut to a point up the shin, the toes long and pointed, a spur of a blade at the
heel.

Orcish keeps Daggerfall's orcish dye, its plate grey for the game to lay that ramp on. Its own grade (`SET_GRADE`)
holds most of its light on the ramp's dark olives over its greys, so it reads as old dark bronze, and only its rims
and glints reach the ramp's green.

Orcish's helm is open, its face bare, with no cheek guards (`cheeks`). A crest blade stands on its middle from the
bridge of the nose, tallest over the front of the crown and run down behind it (`crest_blade`): a low ridge with
sides, so it reads from the front and never as a tall hat from the side, its edge in the bright trim. A dark topknot
is bound at its back (`topknot`), and leaf ribs fan back along each side (`leaf_ribs`). Her helm is already grown
over her hair, so hers has a lower crest and no topknot.

Orcish shoulders are rounded caps over three lames down the arm, each cap's outer corner swept up into a horn
(`horn`): a broad plate rooted along the cap's outer side, so its face is to the front, stopped just short of a single
point so its rim has a length to run along. A studded yoke lies over the top of the breast, dipped in a V (`yoke`).
Five chevron plates are stacked down the middle under it (`chevron_stack`), from the breast on through the waist and
over the belt to a point over the groin, each narrower than the one above. They are shingled: each top tucks under
the plate above and each foot stands out, rolled bright over a dark line of shadow, so every V reads at a sprite's
size.

Broad dark leather braces run down beside the orcish chevrons to the belt, a ring at each one's foot (`braces`),
and a ring hangs on the belt at each hip (`belt_rings`). Tassets drawn to points cover the fronts of its thighs
(`tasset_point`), over its dark leather. Tall boot-greaves rise to under the knee, flared, with no knee plates over them. A bone tusk stands up from
each knee (`S_HORN`), a pointed plate runs down each shin, and dark fur rolls round the ankle (`fur_colour`). The
boots have big round toes, two straps buckled over the instep.

Orcish forearms are thick bracers, three bone tusks curving back off the outer side, leather wound round the wrist.
Short spikes stand on the knuckles.

The guilds have sets of their own beside the materials' (`armour.py` `GUILDS`; `SETS` is both). A guild set is an
outfit, not a metal, so nothing in it is grey for the dye: it is drawn in its own colours.

The Thieves Guild's is brown leather (`kind` leather), its leather in its own colours (`leather_colour`,
`strap_colour`) under a darker grade of its own (`SET_GRADE`). Its buckles, clasps and badge are brass, in their own
colour (`seam`). Its hood is loose over the head, drawn up to a soft peak leaning forward and low over the brow, so
the eyes lie in its shadow (`hood`). Its cowl falls round the neck onto the shoulders' tops, open at the front over a
high collar buckled at the throat (`cowl`, `stand_collar`).

The thieves' jacket has a bandolier from the right shoulder to the left hip, four pouches along it, each with a
lighter flap and a brass clasp, and a brass badge beside it (`bandolier`). Two belts cross the waist (`belts`), and
the jacket stops just under them, fitted, its hem rolled: no skirt (`jacket_hem`). Its breeches and sleeves are its
dark under-leather.

The thieves' shoulders are not alike. The right is a flat pad of stiff leather under the bandolier, stitched round and
studded in brass; the left is a strap alone, buckled. Snug bracers are buckled three times down their outer side. Padded knees sit over a shin
guard strapped twice, and a pouch is strapped to the right thigh. Tall soft boots are turned down in a cuff under the
knee and buckled at the ankle.

The Dark Brotherhood's is black leather plated in deep crimson leather (`crimson`), in its own colours. Its crimson
is graded on its own onto the palette's dark reds (`SET_GRADE`), a red-brown through most of its light and crimson
only at its brightest, never the bright reds. Which pieces are crimson it names (`trim_pieces`): the shoulders, the
bracers, the knees, the shins and the boots.

The brotherhood's hood fits close round the head, hardly peaked, its face open (`hood_fit`), its edges in its black
and its cowl round the neck.
Four crimson plates are layered in a V across the breast, their feet rolled black (`vplates`, `vplates_slot`), and a
crimson panel rimmed black runs down the belly to a point (`belly_panel`). One wide belt is studded along its front
(`belt_studs`), and the jacket is fitted under it: no skirt, no sash.

Every brotherhood plate is drawn to a point. Two crimson plates are layered over each shoulder, rimmed black and
drawn to a point over the arm. The crimson bracers are drawn to a point toward the elbow and banded black three times. A
crimson plate lies down each thigh's front, pointed at each end, and a crimson knee is drawn up to a point. Tall
crimson boots are cut to a point over the knee.

The Mages Guild's is a coat of teal cloth (`cloth`) trimmed in brown leather, its clasps silver (`seam`). Its loose
hood is edged in brown, the face open. Its cowl is a capelet, down over the breast's top and the shoulders, rimmed in
brown (`cowl_low`, `cowl_open`, `cowl_flare`). Two brown panels run down the coat's
front near its middle (`braces_at`), five silver clasps between them (`clasps`). One belt has a round emblem for its
buckle, and the coat is fitted under it: the reference's long tabard is left off, as no set wears a skirt.

The mages' shoulders are stiff epaulettes: a flat teal board on each, rimmed in brown, a silver stud at its heart and
a fringe of brown leather from its outer edge. Their bracers are brown
leather laced in cream under a turned-back teal cuff, with brown gloves, since a cloth set's gloves are its trim's
leather. Its breeches are teal, a brown panel laced down each thigh's outer side. Tall brown boots rise to just under
the knee, their tops rolled and laced up the front in cream, with no knee guard.

The Fighters Guild's is polished silver plate in its own colours: the palette's steels, as adamantium's, but
lit high up them, its glints near white (`FIGHTERS_STEEL`), so nothing in it is grey for the dye. Its straps and belt
are a dark red-brown leather, held low so they never run to orange. It is a sellsword's kit. Its helm is a kettle hat,
its brim round and sloping, a low comb over its crown, over a mail coif round the face. Its gauntlets' gloves are its
steel (`glove`), as brown gloves read as bare hands at a sprite's size.

The fighters wear a mail shirt to the hips under a steel breastplate on the front alone, strapped round the flanks
and across the back, buckled at each side. A gorget of two lames stands at the neck, a red-brown belt at the waist.
The arms are mail to a round cop at the elbow. Each shoulder is a splinted spaulder: a pad of stiff
leather, four steel splints riveted down it, a strap buckled across. Hourglass gauntlets are strapped at the elbow. A heart of two lobes fans off each knee's outer side over a strap of the red-brown leather.
Round-toed sabatons of three lames are strapped at the ankle.

The knightly orders' set is bright faceted plate (`section`, twelve faces, its gap wide enough that no padding shows
between them) in the same steels, lit whiter than the
fighters' (`KNIGHT_STEEL`), under the order's blue (`sash`). Its helm is an armet: a smooth round skull, its visor drawn
forward to a point like a sparrow's beak under a dark slit, a bevor round the jaw, a comb along the crown and a plume
of the order's blue swept back from its top. A surcoat of the blue covers the plate from the shoulders to
the hips, a bright cross on the breast and the back, a dark belt with a bright buckle, a gorget above it.

The knights' arms are plate to a cop fanned outside. Each shoulder is a flat plate folded down front and back, an ailette standing on it: a
square board of the blue, leaning out, a bright cross on it.

The knights' vambrace is faceted and ridged down its outer side, its great flared cuff drawn to a point, a ridge set
with gadlings over the knuckles. A great round fan stands off each faceted knee over a shin keeled hard. Square-toed
sabatons of four lames carry a spur at each heel.

A leather set's suit is drawn a little nearer than skin (`under_order`), so at the armpit, where the suit lies on the
skin, the skin never shows through it. Every set's boot is shut right round the back of the heel, and its shaft runs
on down over the foot's top, so no bare heel or ankle shows in a stride.

Mail on every set is the armour's own (`armourmail`): a fine lattice, its rings a little brighter than its gaps, so
the light on the form leads as it does on Daggerfall's mail. It is graded share for share onto the greys of the
medium fighter's mail legs (`MAIL_GRADE`) and dyed with the set's metal. A limb's lattice has fewer cells round it, so
its rings never fall under a pixel. Chain's coif is open at the face alone, closed over the brow and crown, and its boots stop just under the mail's
foot, so no leather shows through the rings. Leather on every set is graded share for share onto Daggerfall's leather boots
(`LEATHER_GRADE`), from the ramp's darkest brown in its creases to a lit tan on its tops.

The armour's cloth and leather are drawn as Daggerfall draws them at a sprite's size (`fabric.py`). Cloth lies in
broad folds four to six pixels apart, each a lit ridge beside a dark crease: rings at the knee, the ankle and the
elbow, falls down the thigh and under the belt that come and go, and slack across the belly. It is mottled in soft
clouds. Leather is stiffer: mottled where it is worn, creased only where it bends, with a faint grain. Each piece
keeps where it lies on the body at rest (`body_at`), and its material draws the folds from that a pixel at a time,
however coarse the piece's mesh. They are drawn in the light and the colour, not the shape, so nothing worn over the
cloth is pushed through.

Under a helm the face is a layer of its own (`face_<set>`), painted as Daggerfall paints its helmed faces
(`layers.py` `painted_face`). It is drawn in their browns, from (47, 31, 15) to about (173, 127, 78), and never
graded, since the bare skin's grade would lift its shade. The brim's shade lies across the brow, the eyes are near
black under it, and the cheeks, the mouth and the jaw are darkened (a man's jaw more, as a beard's). The nose's tip
is lit. Each mark is placed off that head's own nose, so it sits right on either body. Under a hood the same face is
painted far darker and on down the neck to the collar (`face_hooded`, `FACE_HOOD`, `HOOD_NECK_Z`), as Daggerfall's
hooded mages' faces run from (35, 23, 11) to (59, 39, 19) and their throats are dark.

Nothing is drawn finer than a sprite shows. A pixel is 1.6 cm, so a rivet, a flute or a finger's lame would only
sparkle. A lone metal pixel brighter or darker than all round it takes their light (`SPECK`). The first-person forge,
where a gauntlet fills the view, keeps each culture's fine detail (`CLOSE_UP`).

Its metal (`metal.*`: plate, trim and mail) is rendered
grey, and the game lays the set's own metal ramp on it, Daggerfall's armour dye tables (`dyes.js` `METAL_TABLES`).
So a set's colour is its ramp's: mithril blue, orcish green. Elven's is its own gold, dwarven's its own bronze,
adamantium's its own blue-grey steel, the fighters' its own bright silver, the knights' a whiter silver still and daedric's its own black (below). No metal graded in its own colours is laid
grey for the dye, however near grey it runs, and its lone glints take their neighbours' light as the dyed metal's do
(`layers.py` `despeck`). Leather, straps, fur and a daedric seam keep their own colours.

The plate is mostly lit under a soft sheen, so a plate facing the key light takes it and a highlight blooms where it
curves. Its light is mapped share for share onto the greys Daggerfall's guard draws his armour in (`armour.py`
`METAL_GRADE`): half in the blacks under the metal band, a tenth past the band's middle, the brightest tops near
white. Each texel then lands on its nearest step of the steel band (`STEEL_BAND`), the band the game dyes. Darker
than the band's foot, where two pixels wide or more, it stays in the palette's blacks at its own light
(`METAL_SHADOW`). Each culture has its own finish (`FINISH`): its plate's grey, its roughness, and its trim lighter
or darker.

Armour does not cover all of the body (`COVERAGE`). Daggerfall's armoured folk show bare arms and cloth thighs between
their plates, and so do ten of the sets:

| Set | Arms | Hips and thighs | Padding |
| --- | --- | --- | --- |
| Leather | bare | no tassets; a knee guard and shin | brown, arms bare |
| Chain | dagged mail to above the elbow | mail from just above the knee | grey, arms bare |
| Iron | hooped to the elbow | mail thighs, no tassets or cuisses | mail |
| Steel | full plate | mail thighs, no tassets or cuisses | mail |
| Silver | bare, bracers | mail thighs; hers plated in front, a plate over her seat | mail, arms bare |
| Elven | full plate | its tunic's thighs, no tassets or cuisses | copper |
| Orcish | its shoulders' lames, bracers | pointed tassets over dark leather, no cuisses | dark brown leather |
| Thieves | its jacket's leather sleeves, bracers | its jacket's hem, no tassets or cuisses | dark brown leather |
| Brotherhood | its jacket's leather sleeves, bracers | its jacket's hem, crimson thigh plates, no tassets | black leather |
| Mages | its coat's teal sleeves, bracers | its coat's hem, no tassets or cuisses | teal cloth |

Steel, dwarven, mithril, adamantium, ebony, daedric, the fighters' and the knights' are whole. The padding's cloth is in Daggerfall's greens, teals and
browns.

Every cuirass has a yoke and collar in its set's own plate, mail or leather (`yoke`). It lies over the shoulders' tops
and up the neck to the jaw, a little out past the padding, and moves with the shoulders and the head. The padding
stops at the neck's foot (`NECK_FOOT`). So with no pauldrons worn, no padding or skin shows between the helm and the
armour, and the yoke draws as part of the cuirass. A set's mail or leather leggings stand off the padding by the
set's own gap, as its plate does, so the padded thighs never push through them. The cuirass's rings on the pelvis,
the spine and the chest bend with the torso (`_bend`): each point follows the joints its nearest skin follows. So a
lean or a twist never lifts one ring off the next to show the padding between them.

### Order and dye

A layer can be drawn nearer than it lies (`forgeLooks.json` `order`, metres), so what Daggerfall draws over lies over
where two meet. Armour lies over the clothes it covers, and what hangs lies over the armour. Each depth strip's blue
names the part of the body its pixel shows (`fit.py` `PIECE_OF`). An order weighs only on one part, or for a drape
over what it hangs over, never over an arm, a foot or a weapon (`forgeLayers.js` `ordersMeet`). So armour may lie
3.5 cm over the cloth under it while a hand in front of a cloak stays in front. A strip naming no part weighs as
before.

On the torso an armour piece is drawn 7 cm nearer over a layer of lower order (`cover`). A belt or a sash stands
4 cm off the body, and the cuirass's own belt lies over it. On a limb, where a forearm can pass behind an upper
arm, the order alone weighs.

A garment's cloth is drawn in a dye's grey, and every other colour of it never quite grey (`layers.py` `dyeable`).
A look's `dyes` lays a dyeable layer's grey on that dye's clothing ramp: the palette's run for the dye, by
brightness (`forgeLayers.js` `dyeRamp`). The layers the index names `metal` (each armour piece and padding) are laid
on the dye's armour table instead. Leather, gilt, fur and embroidery keep their colours. A garment's lining is a
shade under its cloth, and only its shadow falls to black. A helm lays the hood down: a look wears the cloak without
its hood under one.

### What is worn

`src/systems/studioArt/forgeWardrobe.js` reads a character's look from what they wear (`wornLook`). Each clothing
template and variant is the forge's garments (`GARMENTS_OF_TEMPLATE`), each taking its item's dye. Each piece of armour
is its set's piece, dyed on its set's metal (`metalDye`): leather's buckles and chain's mail on steel's ramp, the band
Daggerfall draws a sprite's metal in. A helm lays a hood down and puts the painted face under it (`face_<set>`). A
hood worn up puts the hood's darker face under it (`face_hooded`).
Armour with no clothing over the chest has its set's padding under it. Both pauldrons are one piece, worn as either
is. Each hand's weapon is worn on the body (`sheathOf`, `SHEATH_OF_TEMPLATE`): sheathed, or its empty sheath, holster
or quiver while it is drawn. A dressed look wears the left hand's sheathed unless its left fist holds it, as a brace
of Pistolets does.

Armour on the body hangs the drapes over it. A gown, a robe or a long skirt (`FULL_SKIRT`) keeps its own fitted drape
over armour, since its hang clear of every set reads as a box, and the greaves under it are not drawn. A cloak worn
with one hangs clear of that skirt, over armour too.

### Weapons worn on the body

`tools/sprite-forge/sheaths.py` hangs a weapon not in the hand on the body, starting where the Morrowind body's
Weapon Sheathing hangs it (`06-Systems/Weapon-Sheathing.md`). A dagger or a sword sits in its sheath at the front of
the left hip, its grip at the belt, and runs back and down past it. A great sword hangs across the back, its grip over
the right shoulder and its tip out past the left leg. An axe rides the back, its head behind the right shoulder blade.
A staff lies across the back, its head over the right shoulder. A bow, braced and strung, lies flat across the back
from the left hip to over the right shoulder.

The quiver lies sideways across the top of the hips, on the pelvis, its mouth a little up and the arrows out past the
right hip, where the right hand draws. It is laid clear in every frame it is drawn in but the flinch (`QUIVER_LAID`):
the flinch's bent back alone would push it off every other frame's back. It lies clear of every armour set worn at
once, so on a bare back it stands off a little.

Each metal's bow, staff and dagger is worn as its held one is made: `sheath_bow_<type>_<metal>` and
`sheath_staff_<metal>`, dyed as the held ones, and `sheath_dagger_<metal>`, its blade's sheath fitted to it. A sword
or a dagger is two layers: sheathed (`sheath_<kind>`), and its sheath empty
while it is drawn (`scabbard_<kind>`). A sword's scabbard is flat as its blade (`FLAT`): half again as wide across the
flat as its girth, two thirds as deep, so at a sprite's size it reads as a scabbard. A bow is worn with the quiver, a
layer of its own that stays while the bow is drawn. A drawn axe or staff leaves nothing. Maces, flails, war hammers
and crossbows have no worn layer yet.

Each hand's weapon is worn at the other hip, so a pair never shares one. The left hand's sword and each metal's dagger
hang at the right hip, the left hip's hold mirrored (`hip_r`): `sheath_sword_l`, `scabbard_sword_l`,
`sheath_dagger_<metal>_l` and `scabbard_dagger_<metal>_l`. The left fist holds a weapon only in a brace's moves and
the twin blades', so the left's layers are drawn through whatever the right hand does beside them (`LEFT`): the idle,
the walk, the sword's and the axe's attacks, and the Pistolet's, a brace's and the twin blades' moves.

A Pistolet is holstered at the front of the hip across from its hand (`holster`, `holster_r`), its muzzle down and
back and its butt forward to the drawing hand: `sheath_pistolet` and `sheath_pistolet_gilded`, the left's with `_l`.
The holster is leather round the barrel, its mouth and foot in the sheath's metal (`guns3p.py` `build_holster`).
Drawn, the holster is empty (`scabbard_pistolet`, `scabbard_pistolet_l`), and it stays through the Pistolet's and a
brace's moves. The Thunderlock is slung across the back (`sling`; `sheath_thunderlock`, `sheath_thunderlock_gilded`),
its butt at the left hip and its muzzle up past the right shoulder. Drawn, it leaves nothing.

A crossbow is slung flat down the spine (`crossbow`; `sheath_crossbow_<metal>`), its prod across the shoulders under
the neck, in its own colours. Laid so, it lies nearest the back, clear of every set's pauldrons. Either hand's crossbow
is worn there. It is drawn put away, and beside the other hand's weapon out: a blade's, an axe's, a bare fist's, a
Pistolet's and the other crossbow's moves (`BESIDE`). Put away with a shield, it is drawn from a layer laid over every
slung shield of that kind (`sheath_crossbow_<metal>_<kind>`), so the two never cross and it lies near the shield. The left hand's blade and Pistolet are
drawn in a crossbow's moves too (`SHOT`).

Each piece rides the pelvis, the spine or the chest, so it moves with the body. It is laid clear in its standing
frames: sheathed in the idle and the walk, an empty sheath in the sword's attack as well, and the quiver in the bow's
and with a bow at rest. In none of those frames may a surface of it cross the body's or any piece of any armour set,
the guilds' included (`Envelope`, `clear`). The arms are left out: they swing past a sheath, not under it. Where it
would cross, it leans out at its foot, as a sheath against a hip plate does, and only then is pushed out.

It is drawn, rigid where it was laid, in more frames (`anims_of`): sheathed while the body is struck, casts, falls,
lies and rides; an empty sheath in every move the blade is in the hand. A sheath lies where it lay with the sword in
it, and the quiver over every bow. A worn weapon that passes its animation's cell, as a staff's head does, has a cell
of its own.

A hip's sheath or holster runs down and back, so under a body on its back it would run into the ground. In the death
and the fall, where it would, it is turned about its grip onto its thigh, then raised clear of the floor (`grounded`).
A piece on the back lies under the body there. In the body's moves a hip's piece swings on its belt as the hips lean:
it is turned about its grip back toward the way it runs with the hips upright, most of the lean taken (`hung`,
`HANG_SHARE`), so it never sticks out behind in the run. Either way its depth is laid with it (`laid`, `fit.py`
`Cloud.mesh` `moved`), so it is never drawn over the body.

The sword's, the great sword's and each dagger's sheath are drawn in the bow at rest's idle, walk and flinch too
(`CARRIED`), where a torch is carried with the blade put away (The torch, below).

A shield is slung flat on the back while the weapon is put away (`slung_shield_<kind>_<metal>`, the `shield` hold),
clear of the body and the armour as every piece is, so it lies the same in every run. Beside a weapon it is never held
with (an axe, a Pistolet, a crossbow) it stays slung while that weapon is out.

The frames are taken one at a time (`clear`). Each frame's body and every armour set are posed once for all the pieces
that frame holds, and let go before the next. A lean's push is the most any of a piece's frames needs. Every set in
every frame of the left hand's moves would not fit in memory at once.

A worn weapon's order is over a skirt's and a cloak's, so it rides over either, as a belt or a strap does. Where it
meets a drape it is drawn over it wherever the weapon lies over the body, however far out the drape hangs
(`forgeLayers.js`): a great sword, a bow or a staff over a cape from behind, a sheath over a robe's skirt. Past the
body's outline it is drawn over within 20 cm (`forgeLooks.json` `under`). Behind the body it is drawn as it lies, so
a cape or a robe in front of the body hides it.

The quiver alone sits under a cape: its order lies between a skirt's and a cloak's. A cape covers it however far out
it rides, seen from the side round to the back, and from ahead where the cape lies over the body. Its arrows past the
hip show from ahead.

### Races

The bare body is rendered once. A look's `race` lays that race's skin on it as each frame is composed
(`src/systems/studioArt/forgeRaces.js`). Every skin texel lies on the body's skin ramp, a ramp a view (the
mannequin's grade). So a texel's brightness gives its share of the ramp. The race keeps the body's light there,
Daggerfall's shade and all, and takes its own tone: its colour over the races' mean at that share, smoothed over
twelve shares either side (`raceTones`). The paper-doll bodies are lit as no sprite is, so only their tone is read.
Under the ramp's floor a texel is as much darker, so a shadow stays a shadow. A face painted under a helm or a hood
takes the race's tone as a whole: its skin's mean over the races' mean. Gear keeps its colours.

Each race's skin is read off Daggerfall's own paper-doll body, `BODY<gender><race>I0.IMG`
(`tools/sprite-forge/raceskins.mjs`, `forgeRaceSkins.json`). Its texels are sorted by brightness and taken at 64
shares. Texels off the body's own hue are hair or cloth, and are left out. Daggerfall paints its High Elves in the
Breton's skin and its Wood Elves in the Nord's. Here each is cast to read as its own race (`CAST`). The palette holds
no gold skin, so the High Elf takes its palest, yellowest tans; the Wood Elf takes its copper browns.

Khajiit and Argonians wear bodies of their own, each a layer drawn in place of the bare body (`body_khajiit`,
`body_argonian`, and each helmed; `tools/sprite-forge/beastfolk.py`, `--set beast`). A look's `race` picks it
(`forgeLayers.js` `layersOf`). Each is the bare body with its own head, feet, claws and tail. The Khajiit has a cat's
ears and a short muzzle. The Argonian has a long snout, frills swept back off its skull, and spines along its tail.
Both stand digitigrade: the heel is raised to a hock and the weight is on the toes. Under a helm or a raised hood each
wears a body of its own with nothing to stand out of it, no ears and no frills (`body_<race>_helmed`, `forgeLayers.js`
`beastOf`), and its own face in the shade (`face_<race>`, `face_hooded_<race>`), never a man's.

The tail hangs from the small of the back. Each frame it turns with the hips and swings against their turn and with
the stride, more toward its end. When the body falls it lies down with it. Each hide is graded onto Daggerfall's own
colours (`specs/beast-skins.json`, written by `raceskins.mjs`). The Khajiit's fur is flecked and paler down its
front. The Argonian's scales are green, and its belly has yellow ribs from the throat to the groin.

Gear is drawn over a beast as over the bare body. A boot keeps its own shape over the raised heel. Under a helm or a
raised hood a beast wears its body helmed (`body_<race>_helmed`): the Khajiit has no ears, so none stands through the
helm, and the Argonian's frills are cut to stubs, so none stands out of its back. Its own face is painted in the
shade, in its hide's colour (`face_<race>`, `face_hooded_<race>`, `beastfolk.py` `face_skins`), in place of the
man's face the look names (`forgeLayers.js` `beastOf`). Its muzzle stands out of an open helm.

A beast draws past the bare body's cell: its ears rise over the top and its tail reaches past a side. So each beast
layer has a cell of its own in each animation, the animation's grown round every frame it draws (`beastfolk.py`
`own_cells`, `forgeLooks.json` `cells`). A frame places each layer by its own root (`forgeLayers.js` `layerCellOf`). A
look's canvas for the forge's own animations holds every layer it stacks (`lookCell`).

### Hair

Daggerfall draws a player's hair as part of the head. Each race and gender has ten faces (`FACE<gender><race>I0.CIF`),
and the face picks the hair. The forge draws a few styles on each body (`tools/sprite-forge/hair.py`): his cropped, to
the shoulders or tied back; hers long, short, in a braid or in two tails. Each style is a layer, `hair_<style>`, drawn
in every animation the body plays. Each face's style and colour were read by eye off its picture
(`src/systems/studioArt/forgeHair.js` `FACE_HAIR`). One Nord is bald, and the Argonian has no hair. Daggerfall's
Khajiit faces show hair, so a Khajiit wears it over its own head, its ears standing through it.

- **The cap.** The head's own surface above the hairline, pushed out and fuller at the crown (`STYLE` `cap`). It moves
  with the head, and the nape with the neck.
- **What hangs.** Loose hair (`Fall`) hangs from round the back of the head at its widest, from behind one temple to
  the other, longer behind than beside the face. A tail (`Tail`) is a tube tied at its root: a ponytail, a braid, or
  two tails behind the ears. Each is made again every frame. It falls down the world from the head as it stands, and
  at each height lies clear of the body's reach, as a skirt does (`drape.py`). It never draws in faster than hair falls.
- **Over armour.** Each style that hangs is drawn four ways (`VARIANTS`). `_plated` hangs clear of every armour set's
  cuirass and pauldrons at once (`armour_envelope`), up to the jaw, as a garment's `_plated` drapes hang clear of
  armour. A pauldron lifted over the head by its arm is left out. A look wears it with a cuirass, greaves, boots or
  pauldrons (`wornLook`'s `plated`, `pauldrons`).
- **Over a cloak.** `_cloaked` hangs a cloak's ease and thickness farther out (`CLOAK`) and straight down from the
  shoulder blades, as the cloak does; `_plated_cloaked` does both. A look wears it with a cloak whose hood is down.
  Hair is drawn over the cloak wherever it lies over the body, and past the body's outline within 3 cm, as a worn
  weapon is (`order`, `under`).
- **Its own part.** Hair's depth names a part of its own (`fit.py` `HAIR_PIECE`, `PART.hair`). So against the head,
  the body and armour depth alone decides, and no armour's order reaches over it.
- **Its motion.** Carried through the animation's keys, each hang trails the head's way a little (`LAG`, at most
  5 cm) and blows back on a walk or a gallop (`WIND`). It hangs from the head, never near the horse, so it is drawn
  mounted too.
- **Its colour.** Hair is rendered grey and graded so its light falls evenly on 16 steps (`GRADE`, `BAND`). As a frame
  is composed, each step takes the race's hair colour at that share (`hairRampOf`), as a dye's grey takes its ramp. So
  one strip a style serves every colour.
- **The colours.** `tools/sprite-forge/haircolours.mjs` reads them off the faces. A face's hair is its texels in its
  colour's runs of the palette, less the race's skin. A race's faces of one colour are pooled and taken at 16 even
  shares (`forgeHairColours.json`); only those ramps are kept. A race whose faces never show a colour takes its
  body's own, pooled over every race. Where the skin is drawn in the hair's own colours, the Dark Elf's grey skin
  and white hair, the skin takes the hair's middle light. That ramp keeps its own darkest and brightest and takes the
  other races' spread between (`filled`).
- **Covered.** No hair is drawn under a helm or a hood that is up (`hairCovered`). Daggerfall's helmed women
  (TEXTURE.487, 481) show no hair below the helm, so no style hangs below one. The class looks keep their gear: each
  wears a helm or a hood.
- **The look.** `dressedLook(base, slots, { race, face })` puts the face's hair on the look (`look.hair`), where
  nothing covers it and the body draws its layer. The look's key holds the hair. A look is whole only where its hair
  is drawn in every animation it plays.
- **Whose face.** A foe's face is its seed's (`foeBodies.js` `foeSpriteDress`), so a peer's copy, dressed off its
  owner's kit, wears the same hair. The player's race, gender and face are its entity's. A peer's ride the wire in
  its look (`race`, `gender`, `faceIndex`) and stand on its stub (`peerStubEntity`).
- **The townsfolk.** A placed townsperson wears their race's hair for the face their seed picks (`forgeStanding.js`
  `standingHairOf`), hung for their armour and cloak, and none under a hood or a helm. It is worn only where the
  studio draws it in their pose. The people's worn list names each hair a pose can ask for (`peopleLooks.mjs`), so
  the forge draws hair there. A child wears none.

## The forge's own animations

Daggerfall's class archives hold a walk, an attack, a hurt, an idle and a bow. The forge plays five more from
motion capture (`poses.py` `OWN`, `MOVES`), the same keys on either body. Each serves the five views, the body only
turned. The clips are Quaternius's Universal Animation Library 1 and 2 (CC0).

- **Death** (6 frames, `Death01`): struck, the knees going, down hard and over onto the back, the legs kicking up,
  then still. The fist lets the weapon go as the body goes over, and it lies flat by the right hand.
- **Fallen** (1 frame): the death's last frame alone.
- **Parry** (3, `Sword_Block`): crouched into a guard with the blade across the body, the blow taken on it, risen.
- **War cry** (4, `Yes`, mirrored so the weapon arm makes it): the weapon thrown up and shaken at the foe, and down.
- **Breathing** (4, `Idle_Loop`): the weight shifting, the chest rising and falling, the weapon carried low.
- **Thrust, chop and two-handed swing** (6 each, keyed in body space, `attacks.py`): the point drawn back and driven
  out on a lunge, rising across the body; the weapon raised high over the head and brought straight down; a haft held
  in both fists, wound back over the right shoulder and swept down round through the front, past the middle at the
  blow. Neither points straight at the front view's eye, where no weapon would show. Each edge leads its stroke.
- **The blows** (9 frames each, `blows.py`): three strokes for each way a weapon is held, each running guard, wind-up,
hit (frame 4), follow-through and back. Every stroke is captured from Quaternius's sword clips (CC0) and plays in
every hold, so the legs step and bend and the body turns into the blow. The weapon runs along the hand bone's own axes
as he held it, its edge leading the cut (`captured_blade`).
- **Both hands.** On a haft (a war axe, a flail, a warhammer), a claymore's hilt or a staff (fists a forearm apart,
  struck with its head), both arms are keyed (`TWO`), since a one-handed clip swings its arm wide of any left hand. The
  right fist is keyed off the shoulders with the weapon's way. The overhead and the side cut are level and turned as the
  chest is, so the body's twist drives the swing and a crouch or lean never tips it into the floor; the thrust is in the
  body's own turn. The left fist closes on the weapon below the right (`TWO_HANDS`, `both`), the edge faces the way the
  stroke swings (`SWING`), and both ends stay off the floor (`ENDS`). In a pair the left blade is held at guard before
  the chest while the right strikes (`guard_left`).
- **The strokes.** The overhead is his `Sword_Attack`: the blade raised back over the right shoulder, cut down across
  the front, the hips dropped into a crouch. The side cut is `Sword_Regular_A` and its recovery, a low lunge sweeping
  the blade up across the front. The thrust is `Sword_Dash_RM`'s crouched charge, the sword arm driven straight ahead
  by the forge's IK (`THRUST`).

`mocap.py --bake` turns the frames `--pick` names into each joint's turn and the body's travel over the ground, in
`tools/sprite-forge/specs/moves.json`. Only the turns are kept, never the clip; `--mirror` swaps a clip's sides. A
frame with a fraction (`9.3`) reads the clip between its keys. A clip that holds a sword lays the weapon in the captured fist (`in_hand`). A rig with weapon slots also keeps each
blade's way and edge in body space, so the weapon lies as the clip held it (`captured_blade`). A hand captured empty holds it on a line the
animation sets, the arm solved again to the same fist (`held`), and a point aimed at the floor is raised to clear it.

`--clip A+B` plays two clips back to back, the second moved to start where the first ended. A rig with no weapon slot
names the hand bone's axes its weapon runs along and its edge faces (`--blade Z,Y`). `--travel` keeps a share of a
clip's travel over the ground, and `--home` draws it back by the last frame, so a sprite that lunges ends where it
stood.

A body down or lying touches the ground with more than its soles. `poses.py` `grounded_body` sets the body on its
lowest point: a knee, a hip, a shoulder blade. The weapon let go lies flat on the ground (`dropped_by`).

The animations are an archive of their own beside the class archive: TEXTURE.39000 plus its number (39482 for 482),
registered in `src/world/eliteGates/pseudoArchives.js`. No classic record moves. Its records run death, fallen,
parry, war cry, breathing, the three attacks and the three strokes, five views each (`src/systems/studioArt/forgeMoves.js`
`FORGE_MOVES`), then the run once the look's body, all it wears and its weapon are drawn in it (`layers.py`
`class_looks`).

Each stroke's records (`blowover`, `blowside`, `blowthrust`) hold the look's own hold's blow once its body, all it
wears and its weapon are drawn in it: a class sword's in one hand, a class axe's on its haft (`blows.py` `CLASS_HOLD`).
Until then the thrust's frames stand in for it (`blow_records`, `stands`), so the run keeps its record. A dressed look
lays its weapon's hold (`forgeDressed.js` `withHold`, `forgeMoves.js` `HOLD_OF_TEMPLATE`) and keeps each stroke only
where its strips are listed (`settledBlows`). A held weapon is drawn in its own holds' blows alone (`blows_of`). A
beast's own archive numbers its own moves (`BEAST_MOVES`: its run at 40).

Each own record is composed from the look's layers on its animation's cell. The cell holds every layer's frames, with the body's spot on its
middle column and its lowest pixel on its last row. The pictures stand by the class records' scale (-70), as the
forge draws them at those records' pixels a metre.

The game wears the death as a forged foe's body (`src/scenes/corpseMarker.js` `corpseFlatOf`). A foe drawn alive a
moment ago (`MobileUnit` `drivenAt`, 1.5 seconds) falls: its death plays once, from the view the player last saw it
in, at 6 frames a second, and its last frame stays. A body the game lays down later, from a save or a stream, lies
fallen. A foe whose archive has no forged death lies as its classic corpse. The loot window's icon and a mod's
corpse prefab keep the classic picture. The class archive's load warms its own (`src/scenes/dataPipeline.js`), so
the first body falls at once. Daggerfall has no death animation: its foes become a corpse picture where they stood.
This is the owner's departure.

In play, a forged foe breathes while it stands, gives a war cry the first time it moves on its target, runs while it
pursues (moving, its give-up timer running: `foePursues`), parries a blow of the player's that misses it, and swings
every second blow with the owner's blow for its hold where its look draws it, the overhead, the side cut and the
thrust in turn (`foeBlowOf`). Else it swings the older attack: a blade thrusts, a haft chops, a long haft swings two-handed (`src/characters/enemy/foeOwnMoves.js`).

The older attack keeps the class swing's timing, its strike frame on the blow (`ownAttackFrame`). A blow runs on the
swing's own clock between its steps (`blowSwingFrame`, `MobileUnit` `_stepEvery`): its frames before the landing
one up to the blow, the landing frame as it lands, the rest over the swing's steps after it. All nine play in the
class swing's 0.6 seconds. A held swing stands on the frame before the landing one. A swing of two blows
stays the class's. The war cry holds it still while it
plays, through the same one-shot gate as the Seducer's transforms (`MobileUnit` `ownHolding`). A move stands in for
the class records' frames only where the studio draws the foe's own moves and their pictures are loaded, and an
attack, a hurt or a cast cuts it. Daggerfall Unity's foes have none of these. This is the owner's departure.

A person in the forge's dress strikes too (`src/player/eyeOfTheBeholder/eotbStrike.js`, `eotbDressed.js`). The swing
picks the stroke: down the overhead, up the thrust, left, right or a diagonal the side cut (`forgeMoves.js`
`strokeOfState`, the weapon's state as the blow starts). Another player's stroke is the swing its pose sends (`as`).
The swing picks the blow's frame by how far it has run, not by the swing record's frames. The frames before the
landing one run up to the hit (0.4 seconds at Speed 50), the landing frame shows on it, the rest run over
three-quarters of that time after (`STRIKE_RECOVER`), and the guard holds to the swing's end. Another player's walker
runs the same clock at Speed 50.

A pair strikes as a pair. A shield's and a torch's blows keep their cuts, and a bare fist its jab. Where the studio
has not drawn the blow, the swing's record plays one stroke, as before. DFU draws no player in the world; this is the
game's own.

### Drawing the body's moves

The player runs, crouches, jumps and climbs, and the forge draws each on both bodies (`tools/sprite-forge/agility.py`
`MOVES`), five views each. Daggerfall draws none of them. How a look plays them is under The body's moves (above).

- **Run** (4 frames, `Sprint_Loop`): a foot down, the other knee through, the other foot down, the first knee
  through; leaning in, the arms pumping. Each fist is laid again, its thumb up and its knuckles along the forearm,
  so the wrist stays straight, armed or bare (`agility.py` `pumping`, `PUMP`). The weapon rises past the thumb, its
  blade up and a little ahead, its edge to the front, ready to strike (`run`). A shield held rides the left fist and swings with that
  arm, turned in its own plane until its top points up, as the pumping fist is turned over (`ShieldBearer` `UPRIGHT`).
- **Crouch** (1 frame, `Crouch_Idle_Loop`) and **crouch walk** (4, `Crouch_Fwd_Loop`): low on bent knees, the arms
  forward; the weapon carried low and ahead.
- **Jump** (3, `Jump_Start`): rising with the knees drawn up, at the top, coming down with a leg reaching for the
  ground. The arms are out for balance, let down at the shoulder to at most 60 degrees from the side
  (`JUMP_SPREAD`): raised higher, the armpit's skin sheets out. The weapon rides up along the forearm.
- **Hang** (1) and **shimmy** (4): plumb under both fists on the lip, the head back to it. The shimmy goes toward
  the body's left: the left hand reaches, the body shifts, the right is brought in. Played backward it goes right.
- **Climb** (4): up a face, hand over hand, a hand high and the other knee up, then the other side.
- **Mantle** (4): pulled up to the lip, then pushed up on straight arms, a knee onto the top, risen.
- **Vault** (4): the hands planted, the legs tucked over them, landed, stepped off.

The forge also draws a dodge roll for use outside the game, never played in it (`agility.py` `ELSEWHERE`, 6 frames,
`Roll`, Quaternius's Universal Animation Library, CC0): crouched, a dive with the arms reaching, over on the shoulders,
the legs over, sat up, rising, the hands open and nothing held. A run draws it only when it names it
(`--anims roll`), and its strips go to their own folder, never the studio's: `tools/sprite-forge/elsewhere/roll`, with
its own index (`FORGE_LOOKS`) and keys beside them. The game never reads that folder, and git does not track it: a
picture outside the studio is not kept in the repository.

The mantle and the vault play Quaternius's climb onto a box (`ClimbUp_1m`, Universal Animation Library 2). The hang,
the shimmy, the climb and the mantle's pull are keyed in `agility.py`, each fist laid on the lip or a hold by the
arm's IK. A hanging or climbing body keeps its first frame's height, so it does not bob as the lowest foot changes.
The run, the crouch and the jump are drawn with the weapon in the fist and put away. The climbing's hands are on the
wall, so it is drawn only with the weapon put away (`BARE`): a held weapon or staff is never drawn in it, and the
sheath, the quiver and a slung shield ride the body through all nine (`sheaths.py` `STRUCK`). These moves are the
player's; a class look's own moves name the run alone, which a pursuing foe plays.

Both fists are closed in the run, the crouch and the jump, so a pair's second blade and a torch are held in the left
(`poses.py` `FISTS`).

### One-handed fighting

The forge fights one-handed on both bodies (`tools/sprite-forge/onehand.py` `ONEHAND`): a sword in the right fist and
a shield on the left arm, or a sword in each fist. Daggerfall draws neither, so each animation is keyed in body space,
as the idle and the walk are, the same in every view.

- **Guard** (1 frame): the left foot ahead, the knees bent, the shield up before the chest, the sword forward and up.
- **March** (4): the walk's legs, the shield carried at the side, the sword out to the side so it is never end on.
- **Slash** (6): wound back onto the right leg, the sword over the right shoulder; raised; thrown forward; a lunge
  onto the bent left knee as it cuts down across the body to the left hip; through; back to the guard. The chest turns
  through 60 degrees, and the shield swings out to the left so the blade passes clear of it.
- **Block** (1): braced on both knees, the shield thrown up before the face, the sword drawn back.
- **Twin guard, twin march, twin slash** (1, 4, 6): a pair held in a light, upright stance, each fist out at its hip
  and each blade forward, up and out to its own side (`TWIN_GUARD`, `TWIN_LEGS`). The V reads apart from ahead and from
  behind and never crosses the chest. The march carries them ready, each swaying a little against its own foot. The slash is a combination (`TWIN_SLASH`): the right wound back over its shoulder and thrown
  down across to the left hip while the left winds up over its own, then the left thrown down across to the right hip
  while the right comes back to the guard. The chest turns through each cut and the weight is thrown onto the bent
  left knee; the last key eases back into the twin guard's own stance, so the idle after it never jumps.

A shield is set by where it stands: its middle, the way its face looks and its up. The left fist is solved onto a
handle behind its middle, the forearm coming in behind it, and the shield is laid where the fist holds it, so it never
floats off the hand. What the left hand holds is a second held slot beside the weapon (`forge.py`, `fit.py` `off`).

The shield is its own layer, one for each kind and metal (`layers.py` `SHIELD_LAYERS`: `shield_round_silver`), drawn
in the shield's animations, the run, the death and the fall. Outside its own animations it rides the left fist as the
guard holds it, going down with the body in the fall. In the run it swings with the arm, turned in its own plane
about the fist until its top points up (`ShieldBearer` `UPRIGHT`). Once the hand is down by the ground (nearer it than a forearm's length), it is turned about the fist
until its face looks up, so a fallen arm lays it flat (`ShieldBearer`).

A pair's left weapon is its own: each metal's sword, short sword, dagger and mace has a left-hand layer
(`<layer>_l`, `layers.py` `LEFT_HELD`), made and sized as the right hand's, and the class sword (`sword_l`) stands for
any other. Each is drawn in the twin animations and in the run, the crouch and the jump. There it is held as the right
blade is, mirrored across the body's middle (`agility.py` `left_hold`). It is laid in the fist the move
closes, the arm never solved again, so the body drawn without it closes the same hand (`PairBearer`, `poses.py`
`in_fist`).

A shield's outline is the first-person shield's at a body's scale, face out (`shields3p.py`): boards or its metal's plate, a slim rim, a boss,
and its metal's own front. Silver's is a cross broadening to the rim and a ring, steel's two loops, dwarven's dome and
spine, ebony's vee. Its metal is its armour set's, so the layer is graded as that set's plate is.

A run renders these animations only when `--anims` names them. A dressed player plays them (`forgePersonLook.js`).

### The player's cast

A player casts with the weapon put away, so the forge draws a cast of its own for them (`tools/sprite-forge/casting.py`
`cast`, four frames, both grown bodies). The left hand gathers the spell before the belly, palm up; draws it back
beside the shoulder; thrusts it out at the foe on a lunge onto the front foot; and follows through, the hand sinking.
The chest winds back and turns into the throw. The right fist balances it and holds a torch where one is carried. The
spark is the mage's, at the mage's three sizes in the same beats: small, swelling, burst ahead of the palm, gone.

It is drawn in every layer but a weapon in hand, and never a class look's own: a foe casts as Daggerfall's mage does.
Its keys are its own, in body space and the same in every view, with no fit to a reference.

The spark is rendered in the mage's yellow, and a player's cast shows it in the cast's element, in the first-person
hands' colours (`src/combat/castLight.js`). A composed frame marks the pixels its spark wins (`composeFrame` `light`),
and the texture door's build keeps that mask beside the weapon's (`forgeHeld.js`). The dress names the element in the
cast's sprite key, so each element is a picture of its own (`eotbDressed.js` `dressedSprite`). At decode the spark's
brightness is laid on the element's ramp share for share, as the hands' light is, and snapped to the palette
(`dyeCastLight`); the texture door's picture is never changed. The player's own element is the last cast's, kept to the
body's cast's end (`eotbDressState.js`); another player's is the pose's `ce`. A foe's spark stays yellow.

### The torch

A torch lit in a person's empty left hand is a layer of its own, `torch_l` (`tools/sprite-forge/torch3p.py`). It is the
first-person torch's make at a carried torch's length: a wooden handle, an iron socket, four straps in a cage and a
bed of coals (`fptorch.py` `torch_mesh`). Its flame is three teardrops round the cage's axis, deep orange to white-hot
at the root, with a few tongues licking up off it. The flame is lit by itself, and the grade leaves every part of it
(`torch.<role>`) as rendered.

It stands upright in the fist, leant a little ahead, laid where the pose closes that fist, the arm never solved again
(`TorchBearer`, `poses.py` `in_fist`). It is drawn in the guard, the march and the slash, held up where a shield is,
and in the bow at rest's idle, walk and flinch, the left fist carried ahead, the right arm free. It is drawn in the
flinch too, and in the run, the crouch and the jump. In the cast it is in the right fist, as the left throws the
spell (`cast`). It is never drawn on the wall, in the saddle or in a fall; on the wall it never keeps a look off the climb
(`bodyMovePlays`). The left fist closes in the flinch for it.

### The guns

The Dwarven Thunderlock and the Dwarven Pistolet are the forge's own models (`tools/sprite-forge/guns3p.py`): real
flintlocks of Dwemer make, each part at a gunsmith's size. The Thunderlock is a 1.11 m rifle: a heavy dark steel
barrel, octagonal at the breech, to a finned bronze crown; a walnut stock with a raked pistol grip and a full
forestock held by chevroned bands. Its tonal coil is a fine brass wire wound round barrel and forestock, a teal gem on
top. A brass lock carries a steel cock and frizzen; Dwemer plates with a cog armour the butt. The Pistolet is a 0.45 m
horse pistol of the same make: a walnut stock that sweeps from under the barrel down into a grip raked 22 degrees to a
brass pommel with claws. Each has a gilded twin in gold leaf over dark rosewood (`FINISH`). Neither is dyed.

Both carry Dwemer brass along the barrel: a conduit down each side on its clamps (`_conduits`), and a ring sight on
the spine (`_peep`). The Thunderlock's conduits run from the coil to a focus ring behind the crown, a teal gem on its
top; the Pistolet's run from the breech's ring to its band.

Each gun is a layer in the right fist (`thunderlock`, `thunderlock_gilded`, `pistolet`, `pistolet_gilded`), and the
Pistolet in the left for a brace (`pistolet_l`, `pistolet_gilded_l`), a weapon in its depth strip as the right's is. A
gun's frame is a held weapon's: the grip's middle at the origin, the muzzle up +Z, the grip and the guard toward +X.
Each is drawn in its own moves, and in the hurt, the spell and the forge's own as the class weapon is held there.

The moves (`tools/sprite-forge/gunplay.py` `GUNPLAY`) are keyed in body space, the same in every view:

- **The Thunderlock**: port arms, the muzzle up past the left shoulder (`gunready`, 1 frame); the walk at port arms
  (`gunwalk`, 4); the shot (`gunshot`, 6): brought down, the butt set in the right shoulder's pocket, aimed, fired,
  kicked back and up, steadied, lowered; the reload (`gunreload`, 4): across the right hip on the left fist while the
  right winds the coil's crank, as the lore says.
- **The Pistolet**: out before the chest at its height, the forearm up, the muzzle up and a little ahead (`HELD`:
  `pistolready`, 1; the walk so, `pistolwalk`, 4); the duellist's shot (`pistolshot`, 6): the right shoulder turned to
  the foe, aimed straight ahead down the straight arm and a little out past its shoulder (`pistol_aimed`), never across
  the body, fired, flipped up by the kick, raised by the shoulder (`HIGH`); the reload (`pistolreload`, 4): before the
  chest while the left fist rams it.
- **A brace**: both out before the chest, the left a little lower (`HELD_L`: `braceready`, 1; `bracewalk`, 4); the
  shot (`braceshot`, 6), the right fired and then the left, the chest turning to each.
- **The sprints** (4 each, `RUNS`): the captured run with each held as it is at the ready, the hold riding the chest
  (`_on_chest`): the Thunderlock at port arms (`gunrun`), a Pistolet up by the right shoulder with the left arm pumping
  (`pistolrun`), a brace up by both shoulders and held out clear of the body (`bracerun`, `RUN_HIGH`). A crossbow has its own (`xbowrun`, `XPORT`): its stock
  through the right fist behind the lock, its butt by the right hip, its prod up by the left shoulder over the left
  fist (the gear's `xbow`).

A key is the grip, the muzzle's way and the top's. The fist is solved onto the grip, closed round it with its knuckles
along the barrel, and the gun is laid where it holds it, so it never floats off the hand. The left fist holds the
Thunderlock's forestock, as far out along it as the arm reaches (`FORE_SLIDE`). A shot's flash is the spell's star of
light in the blue of the orb the guns fire, shown on the shot's frame alone (the gear's `flash`, `guns3p.py`
`gunner`), so the spell's spark never lights a gun.

A dressed look holding a gun (`src/systems/studioArt/forgeGuns.js` `gunLook`) plays its moves in place of its class
records' walk, idle and attack, as a blade in an axe's archive is swung as the sword. A brace holds the left gun as
the look's `off`, stacked and marked for the weapon glow as the weapon in hand is. The reload follows the forge's own
moves in the look's own archive, from record 25, five views. A record that plays a gun's move grows to hold the
move's cell (`gunGrow`, the record's own `grow`), so an aimed Thunderlock is not cut. The look is used only once its
guns are drawn in every move it plays (`dressedWhole`).

In first person (`tools/sprite-forge/fpguns.py`) each gun and the fists that hold it are one part, drawn as held
things are (`fpheldforge.py`): the gun alone in each finish (`Gun`, `GunGilded`), and the hands in the bare glove or
any set, cut where the gun lies nearer. A spec's records keep a `hold` (the grip's screen point, its depth, the bore's
turn and lift, its cant) and each frame's `kick` and `flash`; `fpguns.py --spec` makes the poses from them. The right
fist closes high on the grip, its forearm dropping back to the shoulder. The left hand is open under the
Thunderlock's forestock (`CRADLE`): its palm up under the wood, its fingers curled up the far side, never over the
barrel, its forearm rising from below. `--grade` lays the fists' glove and sleeve colours (`WEAPON10`) over the guns'
own light.

Each frame's `lock` turns the cock and the frizzen about their pivots (`guns3p.py` `lock_pivots`): the model stands
cocked (`COCKED`), the shot lets the cock fall and flings the frizzen open, and the settling frames bring both back.
Each spec's record 1 is the sprint: the Thunderlock carried low, its muzzle down and turned out ahead, its top to
the eye, and the Pistolet held up; six frames of a stride, its `kick` the sway, the footfall's dip and the roll.

The shot is drawn over the gun's layer (`over`), sized in metres at the muzzle and larger on the rifle
(`BLAST_SCALE`). The game cuts each texel at half alpha, so the fire is a heat field drawn solid and stippled at its
fringe (`_paint`, `HEAT`): a white-hot heart, a jet thrown ahead, four petals off the crown, a shock ring round the
bore, lightning and sparks. Only the shot's frame burns white-hot, the game's mark of the muzzle. The next frame
flickers under it, its ring flown wide. The priming flashes orange in the pan (`PAN`).

Smoke billows from the muzzle and the pan and rises, lit from above, its wisps stippled away (`SMOKE`, `PAN_SMOKE`).
Each pose's `after` counts frames from the shot, so a record that never fires draws no smoke. Fire and smoke thin away
before the canvas's cut edges (`EDGE_FADE`). The kick settles a little past rest before it stops.

The flash lights the gun and the hands blue (`glow_power`), and the teal gems flare with it (`frame_light`).

The guns' materials are dressed as the model makes them (`guns3p.py` `materials_of`, `dress`), so every view wears one
shading: third person, the worn guns, first person, the doll and the list. The metals reflect a sky over the eye,
bright above and dark below (`LOOK`, `_look`), so a barrel's top reads bright and its belly dark in any room. Their
edges are rounded to catch the lamps and their crevices darkened. The brass is deepened toward gold, so the game's
brass test finds it. The walnut's grain is figured to read at the screen's size (`GRAIN`), and the gems glow.

Each gun's paper-doll picture is the forge's render of it (`tools/sprite-forge/gunpics.py`): in profile at the doll's
85 px a metre, outlined dark, the fist's gap cut across its grip. The Thunderlock hangs from the right fist, its muzzle
down across the body as Daggerfall's long sword hangs. The right hand's Pistolet points down toward the other gun at
60 degrees and the left hand's down and out at 45, as the owner hung them. Each picture's fist (`THUNDERLOCK_DOLL_GRIP`,
`PISTOLET_DOLL_GRIP`) lands on the doll's (`DOLL_FISTS`), and it is snapped to the player's palette as it is decoded.

Each gun's list picture is the same render whole (`ICONS`): the rifle on a diagonal and the pistol nearly level, each
lock side out, at about a weapon's median size, which a list's tile shrinks smoothly.

A run renders the guns' moves only when `--anims` names them, and no strip of them is in the studio yet.

## The horse and the rider

The forge's horse is the Courser the Morrowind lane rides, whole (`tools/sprite-forge/horse.py`). Its meshes, skin
weights, bones and gaits come from the game's own bake (`src/assets/horse/courser.json`), and its coat, mane and tail
from the game's own pictures. A gait's pose is worked out as the game works it (`src/world/horseModel.js`
`gaitLocals`, `writeHorsePalette`), so the forge's horse takes every stride the 3D horse takes. The mane's and the
tail's cards are cut to their picture's alpha, so a pixel takes the hair's depth only where hair is drawn.

Daggerfall paints a mane as strands, black or grey, glinting where they curl (the owner: match its shading and its
strands). So each card carries strands (`horse.py` `clump_paths`, `card_strands`), traced through the cards' strand
picture from its root edge down, fanned as it fans, each ending where its hair ends. Each holds to its card's skin and
curls across it and off its face. They are hair curves in Cycles' hair shader; the cards stay under them as the mane's
mass and depth, and the strands are kept out of the raster.

At a sprite's size a lone strand is a grey speck, so the horse under a rider wears locks (`SPRITE_LOCKS`): 36 strands a
card, each 1.1 cm round, drawn 0.9 of the way to their lock's middle at the tip, in a soft hair shader. A lock reads as
hair a pixel or two across. The cards are darkened to 0.55 under them (`CARD_SHADE`), so the mass is one dark body.
Below the crown each hoof is dark horn (`HORN`), not the picture's grey-white.

The coat and the mane are graded onto Daggerfall's brown town horse (TEXTURE.201 record 0), colour for colour at the
grade's shares (`horsegrade.py`, `specs/HORSE-grade.json`, laid on the horse's layer by `layers.py`).

**The texel strip.** Beside its colour and depth the horse layer has a third strip, `horse_<anim>_t.png` (`horse.py`
`texel_kinds`). Each pixel holds the texel of the 3D horse's body picture it shows (red its column, green its row) and
what it is (blue): 1 hide, 2 mane and tail, 3 leather, 4 cloth, 5 metal. It is read off a pass where each part glows
its numbers raw, one ray a pixel and no dither; a pixel the pass missed takes its nearest neighbour's. The composer
dyes the horse's pixels by it (`forgeLayers.js` `composeFrame`, `horseTexelDye.js` `dyeHorsePixel`): the hide in the
look's texel colour, lit as the forge lit the bay; the mane in the look's mane; the blanket in a mount look's cloth;
leather and metal as drawn. A strip without its texel strip is dyed on the picture as before (`recolorHorse`).

**The mount looks' layers.** Each shop mount look has a layer of its own, `horse_<look>` (`riding.py` `LOOK_LAYERS`):
its pieces (`barding.py`) rendered with the horse held out, so only what stands in front of it draws. Its depth names
the horse's part, so depth decides against the rider. A look stacks it over the horse (`forgeLayers.js`
`mountLayerOf`), and dyes the horse's hide in the look's own material. A look's colour strip is written on a palette
of 256 of its own colours (`layers.py` `write_palette`), as the game snaps every composed frame to its palette anyway;
its depth is kept in 6.4 mm steps (`LOOK_DEPTH_STEP`), finer than any piece stands off the hide. The texel strip is
written with PNG's row filters (`write_small`).

The horse wears its tack (`tools/sprite-forge/tack.py`), built from numbers over its own body: a saddle with a pommel
and a cantle on a red cloth blanket, a girth, a pair of saddlebags behind the seat, stirrup leathers and irons, and a
bridle with a bit. Each is cut from planes through the body's mesh, so it lies on the hide. Each rides the bone under
it (the saddle the spine, the bags the pelvis, the bridle the head), so it moves with the stride. The Small Cart's
horse also wears a driving harness (`collar_pieces`, `blinker_pieces`): a padded collar with brass hames and terrets,
blinkers, and a studded headstall. The stirrups hang at the rider's height, and the reins run from
the bit to the rider's fists. `tack.py --bake src/assets/horse` writes the same tack for the 3D horse
(`06-Systems/Horse-Coats.md`).

The rider sits it as the Morrowind body does (`tools/sprite-forge/riding.py`, `src/player/seatPose.js`
`saddleRigInput`). The hips sit on the horse's seat as its back carries them (`src/world/horseRig.js` `HORSE_SEAT`, on
the Spine bone). Each foot is in a stirrup 0.32 m out from the horse's middle, the knee forward and out round the
barrel. Each fist is on the reins over the withers, and the trunk leans 0.28 radians into the gallop. The stirrups'
drop and the reins' reach are scaled by the forge body's height against the measured biped's, as the game scales a
race's. The legs and the arms are solved onto their marks (`solve_leg`, `rig.py` `solve_arm`).

The mounted animations are Eye of the Beholder's mount tables (`src/player/eyeOfTheBeholder/eotbBillboard.js`
`TABLE_FRAMES`), five views each:

- **Standing** (`horseidle`, 1 frame): the Courser's idle at its start.
- **Walking** (`horsewalk`, 8): its walk, the frames spread evenly over one stride.
- **Galloping** (`horsegallop`, 8): its gallop, the rider leaning into it.

The horse is a layer of its own (`horse`), drawn in these animations alone. Its depth strip names it a part of its
own (`fit.py` `HORSE_PIECE`, `forgeLayers.js` `PART.horse`), which no layer's order reaches over. So depth alone
decides between the horse and the rider: the far leg is behind the horse, the near leg before it. A look stacks the
horse in a mounted animation (`layersOf`; `mountedAnims` lists a body's). The fists hold the reins, so nothing is in
hand. The body, its head's shells, each class's gear, the wardrobe, the armour sets, what hangs (hung over the horse,
above), the weapons worn and a slung shield are drawn mounted. A weapon or a shield in hand is not (`weapon_anims`).

**The driver** (`tools/sprite-forge/driving.py`) sits a bench wagon's bench on the game's own seat
(`src/player/seatPose.js`, `src/world/wagonModels.js` `driverSeatFor`). Its body space's origin is the footboard under
the hips, so a strip's root is the seat's feet, where the game stands the sprite. The hips are 0.61 m over the
footboard and the soles 0.45 m ahead of them. Both fists are on the reins 0.42 m ahead, 0.13 m either side and 0.82 m
up, the right 0.012 m higher. Each is scaled by the forge body's height, as the rider's. A worn weapon, the quiver and
a slung shield stay on the body; nothing is drawn in hand (`layers.py`, `sheaths.py`). Two moves, five views each:

- **Stopped** (`benchidle`, 1 frame): the driver's easy stoop over the lines, the chin up to the road.
- **Rolling** (`benchdrive`, 4): the hips lift twice a cycle as the bed bumps, the trunk nodding and swaying with them.

The game plays them on the dress's seated look (`src/systems/studioArt/forgePersonLook.js` `DRIVE_MOVES`, under the
tables `IdleBench` and `MoveBench`), stopped while the wagon stands and rolling while its team walks, faced down the
wagon's heading (`src/player/eyeOfTheBeholder/eotbBench.js`). The world's reins end at the forge's fists
(`FORGE_REINS`), whose numbers `test/systems/studioArt/forge_seated.test.js` pins to `driving.py`'s.

**The cart's horse** (`tools/sprite-forge/carthorse.py`) is the Courser in its tack without reins, unridden: Horse
Cart and Cargo's 45 pictures, five views standing and eight walk frames a view (`06-Systems/Horse-Cart-And-Cargo.md`).
It is drawn at the billboard's own scale, 40 pixels a metre, so it stands as big as the 3D horse. The middle of its
length stands on each picture's middle column, and the lowest hoof of a view's frames two rows over the foot. Its
coat takes the riders' horse's grade; its mane and tail take the riding bay's black (`specs/RIDE-grade.json`), so a
mount look finds its points. Seen whole, the saddle's leather is matte. Each picture carries its tack's mask in a
`taCk` chunk, and the coat dye spares it (`src/systems/horse/horseArt.js` `horseDyeOptions`). With the Daggerfall Online art
switch off, or a standing view missing, the game draws the mod's own 45 pictures instead
(`06-Systems/Horse-Cart-And-Cargo.md`).

## The item forge

The item forge renders pictures of things the game draws in place of a picture painted in code: the dropped torch, the
quiver and the gathering's debris. The cart's horse and the torch and lantern hands are the forge's too, by their own
scripts (`carthorse.py`, `fplantern.py`). The quiver's render is worn only with the Daggerfall Online art switch on; off, or
while the render will not load, its tube is painted in code with the Arrow's own picture standing in it
(`src/player/eyeOfTheBeholder/eotbQuiver.js`).

A model is a few dozen lines of meshes (`tools/sprite-forge/items/shapes.py`) and materials, each material a colour
ramp (`specs/item-ramps.json`). It is built in metres, z up, with the eye before it. The eye is orthographic and looks
down `ELEVATION` (38 degrees) on an item, or at a row's own angle: level for a billboard, square for a tool in a list.

Each picture is rendered twice, four samples a texel's side (`tools/sprite-forge/items/kit.py`). The lit pass shows
every surface white, so it gives the light. The flat pass gives each texel's material and its distance from the eye.
A texel takes the material most of its samples show, and that material's ramp at their light. A crease darkens by how
little of the world it sees.

Where a part lies before another beyond what the near surface's own slope would give, the texel behind darkens, so the
parts read apart (`SEAM_GAP`). A level top steps cot(elevation) texels nearer each row, so under a low eye a slope that
steep is still a slope, never a seam (`STEEPEST` caps it). The edge away from the light is sunk where the shape runs
three texels deep. A stroke one or two texels across stays lit. Then the light is spread (`CONTRAST`) and the picture
cut to what it draws. The lights ride the eye, so a thing is lit from the eye's upper left at any angle.

A material may carry other ramps, each where its node mask passes a half and laid in order (stripes over a belly, spots,
rings, labels), a relief, a glow, crisp facets (`steps`) or a light of its own (`dim`). A spoiled food is its fresh model at a stage of `SPOIL`. The
stage draws its colours toward a sick green-grey and grows mould over its surface. A model draws its randomness from the
row's seed, so a render repeats; Cycles' sampling may move a few texels between machines.

`python -I tools/sprite-forge/itempics.py --set pictures --out public/art/studio/forge` renders them, their rows in
`specs/pictures/<family>.json`. A picture there is named for
the record it stands for, and may set its eye, a `canvas` and its `anchor`. `--only`, `--sheet`, `--ref`, `--cols` and
`--scale` draw rows side by side with references, to look at.

## Running it

Blender runs as a Python module: `pip install bpy==5.2.3` (Python 3.13). Then:

```
ARENA2_PATH=... node tools/sprite-forge/reference.mjs 488 /tmp/forge-ref-488.json
python -I tools/sprite-forge/fit.py --spec tools/sprite-forge/specs/488.json --ref /tmp/forge-ref-488.json --shape
python -I tools/sprite-forge/fit.py --spec tools/sprite-forge/specs/488.json --ref /tmp/forge-ref-488.json \
  --restarts 2 --iters 600
python -I tools/sprite-forge/colour.py --spec tools/sprite-forge/specs/488.json --ref /tmp/forge-ref-488.json
python -I tools/sprite-forge/layers.py --body male --raw --out /tmp/raw --layers body \
  --anims walk,idle,hurt,attack_sword,bow
python -I tools/sprite-forge/skingrade.py --body male --raw /tmp/raw --ref /tmp/forge-ref-482.json
python -I tools/sprite-forge/forge.py --spec tools/sprite-forge/specs/488.json --register /tmp/forge-ref-488.json --out /tmp/x
python -I tools/sprite-forge/forge.py --spec tools/sprite-forge/specs/488.json --out /tmp/forge-488
python -I tools/sprite-forge/layers.py --body male --out public/art/studio/forge/layers
python -I tools/sprite-forge/layers.py --body female --out public/art/studio/forge/layers
python -I tools/sprite-forge/carthorse.py --out public/art/studio/forge/horse
```

`python -I tools/sprite-forge/forgepoints.py --body male` writes that body's points for every animation the index
draws; `--anims walk,idle` writes those again. Run it after the poses, the carry or a cell
changes.

`layers.py --anims walk,death --layers body,helm` renders those again, in the cells the index already has. A layer
drawn past its animation's cell (a helm's crest, a hood, a staff thrown up in the death) gets a cell of its own round
it, as a beast's does, so nothing of it is cut.
`--views 4` renders the back view alone and keeps the other views from the strips as they stand, each in the cell
the run gives the layer (`kept_view`).
`--anims bow --layers bow_long_iron,bow_short_daedric` renders those bows, and all twenty take about four minutes a
body. `--anims bow --layers crossbow_iron,crossbow_mithril` renders those crossbows.

`--anims walk,attack_sword,attack_axe,hurt,idle,spell,death,fallen,parry,warcry,breathe --layers sword_iron,axe_iron`
renders each metal's sword and axe (`SWORD_LAYERS`, `AXE_LAYERS`), held and sized as the class weapon is
(`layers.py` `HELD`, `Bare.arm_held`), in its metal's own colours. All twenty take under an hour a body. A sword is drawn in the
one-handed animations too (`onehand.py` `ONEHAND`), as the class sword is.

`--layers mace_iron,flail_iron,warhammer_iron` with the same `--anims` renders those (`blunts3p.py`), each held as
`layers.py` `HELD` says. All thirty take about an hour and a quarter a body.

`--anims gunready,gunwalk,gunshot,gunreload,gunrun,pistolready,pistolwalk,pistolshot,pistolreload,pistolrun,braceready,
bracewalk,braceshot,bracerun,xbowrun --layers body,face,thunderlock,pistolet,pistolet_l` renders the guns' moves. The first run sets their cells, so it
holds the guns. A worn layer named in `--layers` (`sheath_pistolet_l`) is laid clear alone (`sheaths.py` `build`
`want`). `python -I tools/sprite-forge/gunpics.py --out public/art` renders the guns' doll and list pictures and
prints each doll picture's fist. `node tools/gunStrips.mjs` lays the guns' default first-person strips, the shot's and
the run's, from the forge's held layers.

`--anims walk_bow,idle_bow,hurt_bow,parry_bow,warcry_bow,breathe_bow` renders the bow at rest (`layers.py`
`BOW_REST`). Its first run sets their cells, so it holds the body, every bow and crossbow and the quiver. Every
piece a look may wear is drawn in them too, as in the walk. `--anims bowready,bowwalk,bowrun` renders a bow's own
holds (`bowhold.py`) the same way: every bow, never a crossbow, the quiver rigid and every worn piece.

`--anims walk_staff,attack_staff,hurt_staff,idle_staff,spell` renders the staff's animations. A new
animation's cell is set by its first run, so that run holds the widest layers: the staff and the spark.
`--set wardrobe` renders the garments' layers and `--set armour --materials Iron,Daedric` the armour sets', each in the
cells the classic layers set. `--set beast` renders the Khajiit's and the Argonian's bodies, bare-headed and helmed,
and their faces under a helm and a hood, about forty minutes a body. The layers
render on a wider work frame (`layers.py` `WORK`, `stage.py` `resize`), with room for a body fallen its length, and
the death and the fall with room under the ground (`BELOW`). Every run lists what it drew in `fitted/<body>.json`.

`--set hair` renders the hair's seven styles, each that hangs four ways: 25 layers on the two bodies, in every
animation unless `--anims` names some. Draw it after the bodies, and again after the body strips are drawn again.
`ARENA2_PATH=... node tools/sprite-forge/haircolours.mjs` reads the hair's colours again.

`ARENA2_PATH=... node tools/sprite-forge/rideReference.mjs /tmp/horse-ref.json TEXTURE.201:0`, then
`python -I tools/sprite-forge/horsegrade.py --reference /tmp/horse-ref.json`, fits the horse's grade again.
`--anims horseidle,horsewalk,horsegallop --layers body,face,hood,face_hooded,<the body's class gear>,horse` renders
the mounted animations. `--layers horse,horse_warhorse,horse_spectral,horse_dawnfire,horse_automaton` renders the
horse and the mount looks' layers alone, about forty minutes a body; run `barding.py --bake src/assets/horse` first,
as the looks' pieces wear its swatches. The horse is the widest layer: drawn after the bare body has set their cells, it takes a cell
of its own round it, as any layer drawn past its animation's does. Both bodies run
at once, at 64 samples, in about half an hour.

Fitting needs `scipy` and `cma` beside `bpy`. Fit and register again after the body or a key changes. `--records 0,5` limits a
run; `--work` writes uncropped renders; `--outfit naked` renders the body bare, with its weapons.
`mocap.py --asf <subject.asf> --amc <trial.amc> --frames 1,43 --out <sheet.png>` (or `--fbx <clip.fbx>`) shows
captured frames on the bare body. With `--out <clip.gif>` and a run such as `--frames 1-139:6`, it plays them. `fit.py --no-head`
leaves the axe head unpinned: records 0, 3, 4, 12, 15 and 19 fit better so, in every archive with an axe. The sword
is never pinned. Another archive runs the same steps on its own spec and reference (`487`, `482`, `481`, `399`,
`486`, `485`). The mages wear the fighters' fitted bodies (`486-shape.json` is 488's, `485-shape.json` 487's), as
the layers do, and their colours (the spec's `colours`).

`ARENA2_PATH=... node tools/weaponReview.mjs sword` draws a weapon in every metal on one sheet, as the game draws
it: its first-person frames dyed and its third-person layer in the man's hands. `--metals Iron` draws one metal's
every record, both bodies and every view.

### Seeing what the forge draws

The forge viewer (`forge-viewer.html`) is published with the site, at https://daggerfalljs.dev/forge-viewer.html once
`main` deploys, and `npm run viewer` opens it on the dev server. It draws with the game's own compositor and the
studio the site serves, so its picture is the game's picture. The dyes need Daggerfall's palette, and the site holds
no game data: the viewer reads the palette the game stored for a visitor, or one they pick (`ART_PAL.COL`).

- **Person**: either body in any kit a player can wear. Each weapon in each metal, a shield or a second weapon, a
  pair, each armour piece in each set, each garment in each cut and dye, a race, a face, and a horse.
- **Class looks**: each foe's and townsperson's look, with each bow, crossbow or staff it can hold.
- **Townsfolk**: a placed person by role, sex, age, race, seed and each pose the placed people take.
- **Layers**: any strip, with its colour, depth, parts, cells and roots.
- **Pictures**: every other picture, by folder, record, frame and make: the studio's, and the site's own outside it
  (the crossbow's and the guns' frames, dolls and icons, the hands that cast, climb, ride and run). The dev server
  lists the site's own, and the build writes the list (`scripts/artIndex.mjs`, `art/index.json`).

Each move plays in each view, frame by frame. The viewer shows the depth and the weapon in hand, can hide a layer or
show it alone, and says whether the game draws the look whole. The address keeps the choice, so a look can be sent.

The viewer can also be published as a page of its own, with no deploy (a claude.ai page). `tools/forgeViewer/pack.py`
re-encodes every picture as lossless WebP, its texels exact, and lays them end to end in packs, about 1.1 GiB. Its index
gives each picture's pack and byte range. `tools/forgeViewer/publish.mjs` builds the viewer in pack mode
(`VITE_FORGE_PACK`), which reads a picture's bytes out of its pack. The first packs go up as the page's files and the
rest into its asset store, whose addresses are written into the index. A visitor picks `ART_PAL.COL` for the dyes.

### Drawing only what changed

Each strip has a key (`rendercache.py`): a fingerprint of everything that goes into its frames. That is each object
of its layer as built, with its materials, its skin's weights and a bent piece's weights; the body's joints posed for
each frame and where the gear is held; the grades and the stage; and the forge's drawing version. The studio's keys
are kept beside the forge (`tools/sprite-forge/keys/keys-<body>.json`, a strip a line). A run keeps a strip whose key
is unchanged, as it stands, and draws only the rest. Renders are deterministic, so a strip drawn again gives the same
bytes. Where it keeps strips, an animation keeps its cell. `--force` draws every strip, `--plan <file>` lists the
stale ones and draws none, and `--rekey` keys the strips that stand as this code would draw them, drawing none.

A key holds the forge's version (`keys/version.json`: `draw`, and `cloth` for how a drape hangs), never its code. So a
change that draws nothing new keeps every strip. Where the code draws differently from what its inputs already say,
its author raises the version, which draws every strip again. `version.json` records the code's digest beside it, and
`test/tooling/forgeversion.test.js` fails where the code moved and neither was raised nor recorded:
`python3 tools/sprite-forge/rendercache.py --record`.

A strip's key never depends on the run that drew it. A name is hashed without the `.001` Blender adds where the name is
taken, and a frame's pose is kept by whose hold lays its gear (a shield's, a gun's). A mesh's faces are hashed in a
fixed order: some pieces (the helm) are built with their faces in an order that changes from run to run. An object in
a frame's gear (a mounted frame's stride) is hashed by its fields, never by where it lies in memory. A drape hung over
armour is keyed by the armour envelope as built and the garment's own envelope on it, never another garment's.

A drape's cloth is kept on its own, in the run's cache (`FORGE_CACHE`, else `~/.cache/dfo-forge`): its vertices each
frame, keyed without its materials. So a cloth whose colour or grade changed is drawn again without being hung again.
`FORGE_CACHE=off` turns both off.

`fanout.py` spreads a render. `plan` lists every set's stale strips with their cost (a cloth frame about four
seconds, a solid one about half a second), the armour one set a run, as `run` draws it, and on a grown body every
animation the index draws: a run left to itself leaves out the one-handed fighting and the guns' moves. `shard` splits them into shards of about equal cost, each layer whole in
one. `run` draws a shard with several processes at once (`--jobs`; `FORGE_THREADS` gives each its share of the
cores). Several runs side by side lay their strips into the index and the keys one by one, under a lock. The bare
body is drawn first, alone (`shard-first.json`), since it sets each animation's cell. Across machines, each shard is
drawn in a session of its own, on a branch from the commit that holds the body.

`merge --branches` lays each branch's strips, keys and index back: only what the branch changed since it began, so a
cell it carried unchanged never puts back one another branch has drawn anew. A layer's cell the branch let go, its
strip now inside the animation's own, is let go too, unless another branch has drawn it anew since. The merge is the
same each time it is run, so a later wave laid again after an earlier one holds its own strips.

`run` draws each run in groups of a few animations, about twenty minutes' work each, with a process for each group.
A process lists its strips in the index only as it ends, and a strip the index does not list is drawn again. So when
a run stops part way, it keeps every group that ended, and `<shard>.done` names each one, so a later run starts none
of them again. A machine that stops long commands draws a shard in chunks: `run --until M` starts no group after M
minutes, lets the groups in hand end, and exits 3 while groups are left. `--group S` sets a group's size in seconds of
one machine's work, smaller when more processes share the cores.

## Rules

- The forge's sprites are the game's own. They are rendered from the forge's models, never traced or repainted from
  a record. The reference outlines and colours that fit and place the body never enter the repo; only joint angles
  and places do (Port-Doctrine). Motion captures stay outside it too: CMU's and Mixamo's may not be passed on as
  files. The turns baked from CC0 clips go in `specs/moves.json`, each with its clip and its maker.
- They follow Daggerfall's class sprites: the same records, frames, views, gear and palette (Mac), and its canvases,
  grown only where a layer would be cut.
  Daggerfall's poses are their reference and starting point. The forge improves on them where that reads better,
  and names each departure (the owner). The first is asymmetry at rest: no figure stands with its two sides as
  mirrors. Its walk keeps Daggerfall's even steps, the right foot's the left's mirror (the owner). The second is
  cloth: a loincloth's front panel lifts as a thigh swings forward and its back panel as one swings back, about
  the belt, by 0.55 of the swing (`poses.py` `cloth`). Daggerfall's frames hold it rigid. The fit swings it the same.
  The third is the forge's own animations (above). The fourth is the bow at rest in the left fist (above).
- The forge's horse is the Morrowind lane's, reused whole: its bake and pictures are read where the game ships them
  (the owner).
- It takes Daggerfall's horses' shading and strands (the owner): the ride is graded onto the riding picture and the
  horse under a rider onto the town horse, each mane drawn as strands, gathered into locks at a sprite's size.
- The palette is the player's own, laid on as each picture is decoded (DF-Art).

## Daggerfall Unity

DFU draws the class enemies from TEXTURE.475-490 (`MobileEnemy` `MaleTexture`, `FemaleTexture`), and a texture pack
replaces a record by its name. The forge's frames go in by that same door, and DFU's records and frame tables are read
as they are. Departure: DFU sizes a class sprite's billboard by its record (`DaggerfallMobileUnit.cs:657-682`, the
record sizes). A forge picture whose canvas grew is drawn bigger than its record, so its body stays the record's size
and place and nothing it holds is cut. Every size the game reads for play stays DFU's.

## Code and tests

- `tools/sprite-forge/itempics.py` - the item forge's run; `tools/sprite-forge/items/` - its stage and grade
  (`kit.py`), meshes (`shapes.py`), the models' register (`models.py`) and the models, one module a kind of thing;
  `specs/item-ramps.json`, `specs/pictures/` - its rows
- `src/systems/studioArt/forgeRender.js` - a door's stand-in that wears a forge render (`forgeStandIn`)
- `test/fixtures/forgeRenders.mjs` - a render as a door's test reads it

- `tools/sprite-forge/` - the forge: `forge.py`, `fit.py`, `colour.py`, `shape.py`, `model.py`, `gear.py`,
  `metals.py`, `blades.py`, `axes.py`, `staffs.py`, `anatomy.py`, `body.py`, `rig.py`, `poses.py`, `mocap.py`,
  `stage.py`, `shapes.py`, `materials.py`, `reference.mjs`, and the fitted tables beside each spec (`specs/488.json`,
  `specs/487.json`, `specs/482.json`, `specs/481.json`, `specs/399.json`, `specs/486.json`, `specs/485.json`)
- `tools/sprite-forge/clothes.py` (the wardrobe), `clothkit.py` (a shell that clings), `drape.py` (what hangs),
  `armour.py` and `armourkit.py` (the armour sets), `armourmakes.py` (each set's own make of each piece),
  `armourview.py` (the sets at rest on one sheet, for judging a design)
- `tools/sprite-forge/layers.py` - the bodies' and the gear's layers, and the looks; `public/art/studio/forge/layers/`
  - the strips; `src/systems/studioArt/forgeLooks.json` - the index and the looks
- `src/systems/studioArt/forgeLayers.js` - a strip's name, a look's layers, a frame composed, the looks' entries;
  `forgeWardrobe.js` - what is worn, as layers; `forgeRaces.js` and `forgeRaceSkins.json` - each race's skin on the
  bodies (`tools/sprite-forge/raceskins.mjs` writes the table); `tools/sprite-forge/beastfolk.py` - the Khajiit's and
  the Argonian's bodies
- `test/systems/studioArt/forge_races.test.js` - the races' table, their names, the ramp, the face's tone, a look's
  race composed, a beast's own body, and its body helmed with its own face under a helm or a hood
- `tools/sprite-forge/hair.py` - the hair's styles; `src/systems/studioArt/forgeHair.js` - each face's hair, the cover,
  its colour; `forgeHairColours.json`, written by `tools/sprite-forge/haircolours.mjs`;
  `test/systems/studioArt/forge_hair.test.js` - the faces' table, the colours, the choice, the cover, the stack, the
  colour composed, the look's key and gate, a foe's face, and the strips drawn in every animation
- `tools/sprite-forge/ownermodels.py` - the owner's swords cut into `models/orcish_swords.blend`;
  `src/systems/studioArt/forgeShortSwords.js` - the blades and metals a short sword stands for;
  `test/systems/studioArt/forge_shortswords.test.js` - the short blades' layer and make, the forge's and the game's
  tables agreeing, and the short sword's pictures in the hand, on the doll and on both bodies
- `tools/sprite-forge/sheaths.py` - the weapons worn on the body; `forge_layers.test.js` FL13 - a worn weapon and a
  drape; `forge_wardrobe.test.js` FW8 - the right hand's weapon worn, each layer drawn on both bodies
- `tools/sprite-forge/horse.py` - the Courser, posed from the game's bake, its strands and its texel strip;
  `tools/sprite-forge/tack.py` - its tack, and the tack's bake for the 3D horse; `tools/sprite-forge/barding.py` - the
  mount looks' own pieces; `test/systems/horse/horseforgedye.test.js` - the horse dyed by texel; `tools/sprite-forge/riding.py`
  - the rider astride it and the mounted animations; `horsegrade.py` and `rideReference.mjs` - the horse's grade; `test/systems/studioArt/forge_riding.test.js` - the game's horse, seat and
  saddle, the mount tables' frames, the horse drawn and stacked in them alone, and (the real layers) the rider on its
  back with the far leg behind it
- `forge-viewer.html` and `tools/forgeViewer/` - the forge viewer (`npm run viewer`): `kit.js` asks the game what a person may wear and
  composes each frame by the game's own calls, and `viewer.js` lays it out; `test/tooling/forgeviewer.test.js` - every
  weapon, metal, garment and cut offered, every record listed, a frame the game's own, a hidden layer left out, and the
  studio read by folder
- `tools/sprite-forge/people.py` - the placed people's poses; `props3p.py` - their props; `poseview.py` - a pose on the
  bare body; `peopleLooks.mjs` - the records' poses and the worn list; `src/systems/studioArt/forgeStanding.js` - a
  person's look by rule; `forgePeopleIds.js` - their pictures' door; `test/systems/studioArt/forge_people.test.js` -
  the role, the race by place, the look, its picture, `drawnFlat`, and the lists current
- `tools/sprite-forge/daggers3p.py` - each metal's dagger in the third person; `test/systems/studioArt/forge_daggers.test.js`
  - its layers drawn where the sword is, and its strips and first-person frames in the folder
- `tools/sprite-forge/guns3p.py`, `gunplay.py` and `gunpics.py` - the guns' models, their moves and their doll
  pictures; `fpguns.py` and `specs/THUNDERLOCK.json`, `PISTOLET.json` - the guns in first person;
  `src/combat/gun/gunForge.js` and `tools/gunStrips.mjs` - their frames laid in the gauntlets worn; `src/systems/studioArt/forgeGuns.js` - a look holding guns; `test/systems/studioArt/forge_guns.test.js` -
  the names, the hold, the look, its gate and its canvas; `forge_wardrobe.test.js` FW9 - the left hand's and the guns'
  worn layers
- `tools/sprite-forge/blunts3p.py` - each metal's mace, flail and warhammer in the third person;
  `test/systems/studioArt/forge_blunts.test.js` - the hands that hold them, their layers drawn where the class sword
  or axe is, and their strips in the folder
- `test/systems/studioArt/forge_wardrobe.test.js` - every clothing template's garments, the variants, the armour's
  sets, the worn look's rules (a raised hood's face among them), and the mages' own pieces
- `src/systems/studioArt/studioArt.js` `FORGE_FOLDER`, `isForgeRender`; `src/systems/textureReplacement.js` (an
  entry's `look` and `scale`)
- `src/systems/studioArt/forgeBows.js`, `forgeStaffs.js`, `forgeCrossbows.js` - each bow's, staff's and crossbow's
  layer, archive and dye; `src/characters/enemy/foeWeapon.js` - a foe drawn with the bow, crossbow or staff it carries;
  `tools/sprite-forge/models/crossbows.blend` - the six crossbows' model;
  `test/systems/studioArt/forge_bows.test.js`, `forge_staffs.test.js`, `forge_crossbows.test.js` - the names and
  archives, the stack, both
  bodies' strips, the looks composed with each one, the switch once loaded, and both scenes wired; FB7 - a bow or a
  crossbow at rest, its twins' records and moves, its fall, and the class weapon's swing; FB8 - a bow's own hold, walk
  and sprint where its whole look is drawn there, a crossbow's rest kept
- `src/systems/studioArt/forgeDressed.js`, `src/characters/enemy/foeWeapon.js`, `src/characters/foeBodies.js`
  `foeSpriteDress` - a character drawn in what they wear; `test/systems/studioArt/forge_dressed.test.js` - the held
  weapon, the look, its gate, its archives, a foe dressed and its fall
- `src/systems/studioArt/forgeBodyMoves.js` - the body's moves and their gate; `src/player/eyeOfTheBeholder/eotbMoves.js`
  - the move a body's state shows, the pose's crouch and air, and where its picture stands;
  `src/net/peer/peerMoves.js` - a peer's; `test/systems/studioArt/forge_bodymoves.test.js` - the gate, held and worn,
  the listing, a look kept whole and its key; `test/player/eyeOfTheBeholder/eotbbodymoves.test.js` - every state's
  move and its thresholds, the bag, the overlay's order, the crouch never sunk, the hang at the lip, the wire's `ca`
  and a peer's walker
- `test/systems/studioArt/forge_held.test.js` - each metal's sword and axe drawn on both bodies, in the class
  weapon's animations and undyed; `tools/weaponReview.mjs` - a weapon's review sheet
- `src/systems/studioArt/forgeDepth.js` - each built frame's body depth; `test/render/bodydepth.test.js`
- `src/systems/studioArt/forgeHeld.js` - each built frame's weapon mask; `src/net/peer/peerForge.js` - a forge-drawn
  class sprite's glow and points; `test/systems/studioArt/forge_glowmask.test.js` - the mask, its store and the glow
- `tools/sprite-forge/forgepoints.py`, `src/systems/studioArt/forgePoints.js` and `forgePoints-<body>.json` - each
  frame's body points; `test/render/forgepose.test.js` - the points, the pose off them, the arms and the cape
- `tools/forgeCanvas.mjs` - each record's growth; `forgeLayers.js` `recordCanvas`, `composeRecord`;
  `test/systems/studioArt/forge_canvas.test.js` - the measure, the canvas, a frame no longer cut, the quad through the
  texture door and the renderer, and the table current with the strips
- `src/characters/enemy/foeOwnMoves.js` - a forged foe's breath, war cry and parry in play;
  `test/characters/foeownmoves.test.js` - each move, the cry's hold, the parry on a miss, and the draws wired
- `src/systems/studioArt/forgeMoves.js` - the forge's own archives, their records and views; `src/scenes/corpseMarker.js`
  `corpseFlatOf`; `src/characters/mobile/mobileUnit.js` `drivenAt`; `src/scenes/dataPipeline.js` (the warm)
- `test/systems/studioArt/forge_sprites.test.js` - each spec's table and dress, one picture a frame at its canvas (its
  own archive's too), the palette snap on the forge's pictures only, grain 0, the reference kept out of the repo, and
  (ARENA2) the canvases against each spec's archive
- `test/systems/studioArt/forge_layers.test.js` - the looks, the strips, their names, the stack by depth, the order
  and the dye, the looks installed, and a look composed from the real layers
- `tools/sprite-forge/fitted/<body>.json` - each strip listed under the body it was drawn over;
  `test/systems/studioArt/forge_fitted.test.js` - every strip drawn over the body strips that stand now
- `test/systems/studioArt/forge_moves.test.js` - the own table, the archive block and views, which body a foe lies as,
  the fall played once, the class scale through the texture door, the drive's stamp, and (ARENA2) the class records'
  scale

## Open

- The studio's armour strips, and the drapes, sheaths and hair laid clear of armour, are not yet drawn from the sets'
  own makes (`armourmakes.py`). A plan lists them (`fanout.py plan --sets armour`).
- One carry serves the sword's archives and the axe's on each body, as the body's arm is drawn once. Where
  Daggerfall's archives hold the fist apart, it lies between them: the woman archer's and the woman fighter's side
  views hold it up to 9 px apart. Seen from ahead, Daggerfall's man hangs his fist up to 4 px lower than the arm
  reaches.
- Daggerfall lights its staff's knob: the man's in the idle, the woman's in every frame. The forge's head is iron in
  every frame.
- The death lets the weapon fall from the right fist. With a bow at rest in the left, the bow is in the right fist
  for the first frames of the fall.
- A worn sword or great sword is the class sword's hilt in every metal, and a worn axe the class axe. Each metal's
  held sword and axe are its own; its worn ones are not yet.
- A robe lying flat on its back shows the legs from the front; a gown's train spreads wide when its hem meets the floor.
- In the hurt's front and three-quarter views the legs stand wider apart than Daggerfall's mages' (their fit scores
  above the hips alone), so a robe spans them wider than Daggerfall's does.

- Every class archive is forged. The fighters (487, 488), the archers (481, 482), the mages (485, 486) and the
  guard (399) have specs of their own; the other ten play theirs (`STAND_IN`). Each class's kit has strips only in
  some moves, so a look whose layers are not all drawn is drawn without them until they are rendered.
- The man's overlap with Daggerfall's outlines averages 0.815 a record, pixels cut past the canvas counted: walk
  0.83-0.85, idle 0.82-0.86, attack 0.79-0.83, hurt 0.78-0.82, the bow 0.76-0.81. The bow is furthest.
- The woman's averages 0.797: walk 0.81-0.83, idle 0.79-0.83, attack 0.79-0.80, hurt 0.76-0.82, the bow 0.75-0.79.
  Her horns are thinner than Daggerfall's and rise straighter; Daggerfall's sweep wider apart.
- The guard's averages 0.827: walk 0.83-0.85, idle 0.83-0.86, attack 0.81-0.83, hurt 0.78-0.83. In 28 of his 55
  frames some pixels are cut at the canvas's edge.
- The male archer's averages 0.802: idle 0.83-0.86, walk 0.83-0.85, the bow 0.76-0.81, attack 0.72-0.82, hurt
  0.75-0.79. In 35 of his 80 frames some pixels are cut, most of them the sword in the attack and the walk.
- The woman archer's averages 0.787: walk 0.81-0.85, idle 0.79-0.86, hurt 0.70-0.82, attack 0.73-0.79, the bow
  0.72-0.78. In 33 of her 80 frames some pixels are cut, most of them the sword in the attack.
- The two forges share the long blade only. Each still builds its own hands, and the first-person forge its own glove,
  sleeve and boot (`fparm.py`, `fphand.py`).
- Drawn, Daggerfall's archer holds the drawing arm straight out behind, past where the string could reach. The
  forge's fist holds the string where it is drawn to, and the fit sets how far it is drawn.
- In 32 of the man's 80 frames some pixels fall past the canvas and are cut. Most are the hurt's raised axe, which
  Daggerfall's own frames run to the canvas's top, and the helm in the walk's back view. In 42 of the woman's, most
  are her horns at the canvas's top.
- The arms are fitted as thick as Daggerfall's outline asks, past the naked body's own girth.
- The looks play the man's animations: every body moves as 488's fit, the sword's attack as 482's. The fits of 482, 481 and 399 and their overlaps below describe the forge's own renders of those
  archives (`forge.py`), which the game no longer wears.
- Each layer is lit alone, so one casts no shadow on another (a helm's on the face, an arm's on the cuirass).
- Gear is the five outfits' pieces, each fitted to one body; a piece on the other body needs its own build.
- No look carries a metal's dagger, mace, flail or warhammer yet. A flail's chain keeps one rest pose in every
  frame; swung by each frame's motion, it would trail the blow.
- The Light Flail (`src/combat/rriEnemyEquipment.js`) is held in one hand and drawn with the flail's sheet. Its
  third person would be the flail held where the class sword is; no layer draws it yet.
- The game plays only the death. The parry, war cry and breathing are rendered, but no foe wears them yet: a live
  foe's billboard would switch to its own archive for them (`batch.archive`), as a parry's zero-damage hit, a foe's
  first sight of the player and its idle call for.
- A body seen from one of the three mirrored sides falls as the nearest view draws it, unmirrored: the corpse's
  billboard has no flip.
- From the three mirrored sides a weapon, a shield or a torch in hand shows in the other fist: the forge draws no
  views past the back. A foe's and a townsperson's worn pieces have no twins.
- The keyed poses are typed by hand. `mocap.py` carries a captured walk, chop or sword cut onto the body, but no
  key is seeded from a capture yet.
- The body has no cloth folds, and no sculpted detail finer than its muscles' blocks: what is finer is painted.
- Layered Gearing still draws the player from traced strips (`04-Characters/Layered-Gearing.md`). The forge could
  render its 27 outfits as layers instead.
- The game does not wear the mounted animations yet: a rider still wears the Mounted skin, and no foe rides.
- The guns' moves and layers, the left hand's worn layers and the holsters are not rendered into the studio yet, so no
  look holds a gun. Their body points (`forgepoints.py`) are not written. Players and peers are not forge-dressed,
  and no foe carries a gun.
- A brace has no reload of its own. In the hurt and the forge's own moves a gun is held as the class weapon is.
- The left hand's sword at the right hip leans 16 degrees out and stands 7.5 cm off the hip, further than the right
  hand's at the left: the idle and the stride are not mirrors, so the right hip is the tighter.
- The Pistolet's hand-made doll layers (`tools/pistoletArt.mjs`) and the Thunderlock's (`tools/gunPaperdoll.mjs`) are
  still written, though the doll now wears the forge's pictures.
- No weapon is drawn in hand mounted: the mount sets' riders carry a sword raised, the forge's hold the reins.
- The horse is drawn in its bay coat. The coats' dye (`06-Systems/Horse-Coats.md`) is not laid on its layer yet.
