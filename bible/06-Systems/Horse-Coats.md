# Horse Coats

Every horse is born with its own look: a coat, a pattern, legs and a seed that places its markings. The owner can
change the coat, pattern and legs on the Stable card at any time; the markings stay where they fell. The player sees it
on the riding sprite, the standing and following horses and wagon teams, their own and other riders in the saddle,
the 3D horse in the Morrowind lane, and the horses on the road. Daggerfall has one bay horse; this is the port's own.

## How it works

### The look (`src/systems/horse/horseCoats.js`)

A look rides the horse item (DFU's Transportation Horse, template 94) in four fields, declared in
`src/systems/item/itemFields.js`:

| Field | Values | Absent |
|---|---|---|
| `horseCoat` | `HORSE_COATS`: bay, chestnut, black, grey, dun, buckskin, palomino | bay |
| `horsePattern` | `HORSE_PATTERNS`: solid, pinto, appaloosa, dapples, roan | solid |
| `horseLegs` | `HORSE_LEGS`: plain, socks, stockings | plain |
| `horseSeed` | 1..65535 | not yet born |

The seed places the pinto patches, appaloosa spots, dapples, roan flecks and the tops of the socks, and shades the
coat a little off any other (`shadeOf`). The look worn is the ridden horse's, the first horse in the pack
(`riddenHorseLook`).

- **Born unique.** A horse with no seed is born where it is next looked at (`birthHorses`, in both exterior hosts'
  tick and before the Stable card reads it): coat, pattern and legs rolled on `BIRTH_WEIGHTS`, and a seed of its own.
- **Re-dyable.** `restyleRiddenHorse` changes coat, pattern or legs, free, from the Stable card
  (`src/ui/holdingsPages.js`). Never the seed.

### The dye

A look is the same pictures dyed as they upload (`recolorHorse`), never new art written anywhere. It reaches:

- the riding sprite (`src/systems/riding.js`, `src/player/mountRig.js`); the cart's sprite is never dyed;
- the forge's ride (`src/systems/horse/rideForge.js`), dyed on the 3D horse's own texels: each frame's coat map
  names the texel each coat pixel shows (`dyeRideFrame`), so a marking sits where the 3D horse wears it; its mane takes
  the look's mane (`dyeRideMane`);
- the forge's horse under a rider (`src/systems/studioArt/forgeLayers.js` `composeFrame`), dyed the same way: its
  texel strip names, for each pixel, the texel it shows and whether it is hide, mane, leather, cloth or metal, so the
  coat lands on the hide alone and the tack is never dyed;
- Horse Cart and Cargo's standing views and walk frames (`src/scenes/horseCartPool.js`), the sprite forge's horse
  (`src/systems/horse/horseArt.js`), its tack spared by the mask each picture carries, dyed a few pictures a frame and
  the least-used looks let go; the mod's own horse, where it stands in, has its tack told by colour;
- Eye Of The Beholder's class riders, Daggerfall's own mounted sets (`src/net/peer/peerRiders.js`), dyed on the
  picture with the rider spared (`eotbRiderMasks.js`);
- the road's strangers (`src/world/road/roadTeams.js`), each on `strangerHorseLook(key)` so every client sees the same.

A Stable's horses for sale stay bays; a horse is born when it reaches its owner.

### By texel (`src/systems/horse/horseTexelDye.js`)

Every lane that draws the Courser lays a look the same way. `lookTexels` gives the look's texels: a coat is the 3D
horse's own dye; a mount look is its own material. `dyeHorsePixel` lays one forged pixel by what it shows. The hide
takes its texel's colour, lit as the forge lit the bay there; the forge's grade tints it at most `TINT_MAX`, so a pale
coat keeps its own hue. A roan's white hairs are softened on the texels (`ROAN_SOFT`), so a sprite reads them as a
sheen and not as noise.

The mane and tail take the coat's mane colour (`COAT_MANES`, `MANE_RAMPS`): black points on a bay, a dun, a buckskin
and a black; flaxen on a palomino; grey on a grey. A chestnut wears its own shade, or flaxen by its seed
(`CHESTNUT_FLAXEN`). The blanket keeps its red unless a mount look names its own cloth. Leather and metal are never
dyed.

### The 3D horse

On the Morrowind lane every horse is a rigged 3D horse (`src/world/horseModel.js`, `src/world/horseRig.js`, baked by
`tools/bakeHorse.mjs`) with walk, trot, gallop and idle. It takes the same dye: a solid coat's texel is exactly the
colour a sprite pixel takes, and markings fall by each texel's place on the hide (`recolorHorseTexels`). Its mane and
tail take the coat's mane colour, a picture made once a colour; a black mane is the art's own. The rider sits
it through `src/player/seatPose.js`; third person is unlocked in the saddle. Every horse wears its tack
(`src/assets/horse/tack.json`, `tools/sprite-forge/tack.py --bake`): saddle, blanket, girth, saddlebags, stirrups and
bridle. The reins show only under a rider (`horseRig.js` `step`'s `ridden`). A horse whose tack will not load is drawn
without it. The sprite forge draws the same horse under its rider (`07-Rendering/Sprite-Forge.md`).

### The shop's mount looks

A mount look (`06-Systems/Storefront.md`) is its own material on the Courser, not a paint over the coat
(`MOUNT_MATERIALS`): a hide ramp by the bay picture's light, a glow, its eyes, hooves, mane and tail, and its blanket.
Its own pieces are baked as the tack is (`tools/sprite-forge/barding.py --bake`, `src/assets/horse/barding.json`),
each skinned to the hide under it:

| Look | Hide | Pieces | Glow |
| --- | --- | --- | --- |
| Daedric Warhorse | black | plate lames, blades up the crest and croup, horns, a spiked peytral | seams, eyes, hooves |
| Spectral Steed | deep blue, its bones showing | long wisps off the crest and tail, mist off the hooves | bones, eyes, mane |
| Dawnfire Charger | gold, burning red at the legs | a sunburst on the brow, a flame plume, flame mane and tail | legs, hooves, mane |
| Brass Automaton | bronze, verdigris seams | collars, a comb of fins, lenses, shoulder gears, pistons | cores, lenses, seams |

The Spectral Steed's bones are laid by place (`BONES`, `boneAt`): the spine, the ribs below the saddle, the hips, the
skull and the legs' outsides. On a sprite its legs fade out toward the hooves in an ordered dither (`dissolve`,
`dissolves`), so it floats on its mist. The Dawnfire Charger's hide burns into its second ramp below `lowUp`. The
automaton's plates are seamed and riveted by place (`AUTOMATON_PLATES`).

The 3D horse shows a look's pieces on that look alone and lights its glow in the character pass (`uEmit`): the body
picture's alpha holds it, 255 none. The crest's flames and wisps behind the poll stream back at the rider's eye, so
they are baked apart (`look_<look>_near`, `barding.py` `near_rider`) and left out of every first-person view. The forge rider stacks the look's own layer over the horse (`mountLayerOf`), and
the forged ride lays the look's pieces over its frames (`rideLookFile`). The shop's preview is the forge's horse from
the side in the look (`src/systems/horse/horsePortrait.js`); with the Daggerfall Online art switch off, or no forge picture
there, it is Horse Cart and Cargo's side view dyed (`src/ui/mountPreview.js`). Daggerfall's own mounted sets, the cart
and the riding picture keep the look painted on the picture (`mountPaint.js`).

### The wire

A look is one number, `horseLookCode`, at most `HORSE_LOOK_CODE_MAX`; 0 is the bay. It rides a mounted player's pose
(`rc`), the horse-cart pool's word, and a parked team's record. A code past the law's is drawn as a bay.

## Rules

- Every horse is born unique and re-dyable, with pinto, appaloosa, dapples, socks and roan (a player's choice when
  asked).
- The seed is the horse: never changed, and it also seeds the horse's stats (`bible/06-Systems/Horse-Care.md`).
- Recolouring is free, at any time.
- Dyed pictures are never written to disk; ARENA2's art stays the player's.

## Code and tests

- `src/systems/horse/horseCoats.js` - the look, birth, restyle, the dye, the wire code
- `src/systems/horse/horseTexelDye.js` - a look on the 3D horse's texels: the coats' manes, the mount looks' materials
- `tools/sprite-forge/barding.py`, `src/assets/horse/barding.json` - the mount looks' own pieces
- `src/scenes/horseCartPool.js`, `src/systems/riding.js`, `src/net/peer/peerRiders.js` - where it is worn
- `src/world/horseModel.js`, `src/world/horseRig.js` - the 3D horse
- `test/systems/horse/coats1_horsecoats.test.js` - the look, birth, dye and wire
- `test/formats/morrowind/coats3d_horse3d.test.js` - the 3D horse's dye and markings
- `test/systems/horse/rideforge.test.js` - the forge's ride dyed on the 3D horse's texels
- `test/systems/horse/tack3d.test.js` - the tack's bake, its fit on the horse and the rig wearing it
- `test/systems/horse/horseforgedye.test.js` - the forge rider's horse dyed by texel, the looks' layers, the viewer
- `test/systems/horse/barding3d.test.js` - the looks' pieces and glow on the 3D horse
