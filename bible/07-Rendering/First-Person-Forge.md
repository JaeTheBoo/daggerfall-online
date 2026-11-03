# First-Person Forge

The first-person forge makes the game's own first-person weapon frames. It renders a weapon of its own in Blender, seen
by the player's eye, into every record and frame of a Daggerfall first-person archive (`WEAPON*.CIF`), at each
record's own size. The game wears those frames in place of Daggerfall's, dyed by metal as the classic frames are.
WEAPON04.CIF is forged: the long blade every sword swings, from the tanto to the dai-katana. It is the sprite forge's
workflow (`07-Rendering/Sprite-Forge.md`) turned on the first-person view.

## How it works

- **The eye.** `tools/sprite-forge/fpstage.py` sets a perspective camera over Daggerfall's 320 x 200 screen. The game
  draws each record at its own place on that screen (`src/combat/fpsWeapon.js` `fpsWeaponQuad`), and the spec keeps
  that place as the record's `screen`. So every frame is rendered over the whole screen and cut to its record's canvas
  there: a swing is one weapon moving before one eye. The camera's focal length (`focal`) is fitted.
- **The light.** Daggerfall lit its first-person weapons from the eye: a blade's near end is almost white, its point
  falls dark, and one bevel is brighter than the other. So the light is a lamp by the eye with a faint ambient
  (`fpstage.py` `LIGHT`, `<spec>-light.json`). Its place is fitted (`fpfit.py --light`).
- **The weapon.** `tools/sprite-forge/fpmodel.py` makes each weapon from numbers, as quads in its own space: its root at
  the origin, its axis up. The same quads go to the renderer (`build`) and to the fitter (`triangles`), so what is
  fitted is what is drawn. Its sizes are `<spec>-shape.json`.
- **The long blade.** It is double-edged and diamond in section. Each of its four faces is its own strip, flat across
  and smooth along, so one face takes the lamp's light and the other falls dark. It narrows toward a long point and may
  sweep toward one edge. Only the blade shows: the classic frames cut it off at the screen's foot, below the guard.
- **A pose.** A frame's pose is where the weapon's root and far end show on the screen, how deep its root sits, and how
  it is turned about its own axis (`fpstage.py` `pose_matrix`). The far end is put on its screen point, the weapon's
  length from the root, on the far side from the eye.
- **The hand.** The hand holding the weapon is never on the screen and never over the eye. So a pose's root lies past
  the screen's left, right or foot, below its middle, within an arm's reach (0.12 to 0.9 m). The fit pays for each
  pixel and metre a pose strays from that.
- **Fitting.** `tools/sprite-forge/fpfit.py` adjusts each frame's pose by CMA-ES until the weapon covers the record's
  outline, its metal and its light best. The light is scored by rank: how the brightness over the metal both draw
  ranks against the reference's, since the grade maps one onto the other. It tells a blade's two faces apart, and its
  near end from its far one, where the outline reads either way.
- **The raster.** The fitter lays the weapon's triangles on the screen as Cycles samples it, the nearest surface over
  each pixel's centre. In the long blade's frames the two agree on every pixel.
- **Seeds.** A frame with no pose is seeded from its outline: its long axis, the narrow end the far end, the wide end
  the root. An outline that runs off its canvas is also seeded with the root past that edge. Each frame starts from its
  neighbours' poses as well, since a swing is one motion. Seeds read the outline's largest piece: a stray texel is no
  weapon.
- **Canvases.** Past a canvas edge the outline runs into, Daggerfall's canvas cut the weapon off, so the weapon may go
  on there. Anywhere else, what the weapon draws on the screen past the canvas counts against the fit.
- **Mirrors.** Daggerfall's right-hand strikes are its left-hand ones flipped: WEAPON04's records 4 and 5 are 3 and 2.
  A spec record with `mirror` is its source's whole screen flipped, then cut to its own canvas. It is never fitted.
- **Fitting the shape.** `fpfit.py --shape` fits the lens and the weapon's proportions over every frame in its fitted
  pose. The weapon's length is fixed: the depths set the scale.
- **The colour.** `tools/sprite-forge/fpcolour.py` maps the metal's brightness onto the reference's metal, share for
  share, over every frame (`<spec>-grade.json`). Another material's brightness is mapped onto the reference's other
  texels, keeping its hue. The renderer applies the grade (`fpforge.py` `finish`).
- **Metal is grey.** The renderer writes a metal's texels exactly grey, and nudges every other material's off grey. In
  the game a grey texel is metal, and nothing else is.

## Wearing

- **The frames.** They go to `public/art/studio/forge/<FILE>/` as `<FILE>.CIF_<record>-<frame>.png`: TryImportCifRci's
  spelling, with no metal. The studio lists them by their weapon file (`src/systems/studioArt/studioArt.js`
  `forgeCifFile`, `forgeWeaponPicture`). Only the forge's folder carries first-person frames.
- **The snap.** The first-person weapon asks for them as it loads its art (`fpsWeapon.js` `loadFpsWeaponArt`). Each
  picture is read back into palette indices, the classic frame's own form (`src/combat/forgeFrames.js`
  `snapForgeFrame`). A grey texel goes to the nearest step of the metal band, the 16 indices ChangeDye recolours. Any
  other colour goes to its nearest palette colour outside the band. The palette is the player's own.
- **After the snap.** The metal's dye, the mirror, the widget and the glow take the frame as they take the classic one.
- **Over and under.** A frame a mod answers (Diverse Weapons, Weapon Widget's, an attached texture mod) is worn first.
  The forge's frame stands under them and over the classic one. A forge picture that is not the classic frame's size is
  not worn.

## Running it

Blender runs as a Python module: `pip install bpy==5.2.3` (Python 3.13). Fitting needs `scipy` and `cma` beside it.

```
ARENA2_PATH=... node tools/sprite-forge/reference.mjs WEAPON04.CIF /tmp/ref-W04.json
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json \
  --iters 250 --restarts 2
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json --light
python -I tools/sprite-forge/fpfit.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json --shape
python -I tools/sprite-forge/fpcolour.py --spec tools/sprite-forge/specs/WEAPON04.json --ref /tmp/ref-W04.json
python -I tools/sprite-forge/fpforge.py --spec tools/sprite-forge/specs/WEAPON04.json \
  --out public/art/studio/forge/WEAPON04
```

`fpfit.py --report` prints each frame's score. `--records 2` limits a run; `fpforge.py --work` writes whole screens.
Fit the poses again after the shape or the lamp moves.

## Rules

- The forge's frames are the game's own. They are rendered from the forge's weapons, never traced or repainted from a
  record. The reference outlines and colours that fit them never enter the repo; only poses, sizes, a lamp's place and
  grade curves do (Port-Doctrine).
- They match Daggerfall's first-person frames as closely as the forge can: the same records, frames, canvases, places
  on the screen, swings and metals.
- The palette is the player's own, laid on as each picture is decoded (DF-Art).

## Daggerfall Unity

DFU draws the classic weapon from WEAPON*.CIF (`FPSWeapon`), and a mod replaces a frame through
`TextureReplacement.TryImportCifRci` by `<FILE>_<record>-<frame>_<Metal>`. The forge's frames go in under that door, by
the file's own name with no metal, and `ImageProcessing.ChangeDye` dyes them as it dyes the classic frames. Departure:
DFU has no art of its own between the mods' frames and the classic ones.

## Code and tests

- `tools/sprite-forge/` - `fpforge.py`, `fpfit.py`, `fpcolour.py`, `fpmodel.py`, `fpstage.py`, and the tables beside
  `specs/WEAPON04.json`; `reference.mjs` reads a CIF archive too
- `public/art/studio/forge/WEAPON04/` - the frames
- `src/combat/forgeFrames.js` - the snap and the ask; `src/combat/fpsWeapon.js` `loadFpsWeaponArt`;
  `src/systems/studioArt/studioArt.js` `forgeCifFile`, `forgeWeaponPicture`; `scripts/studioArtIndex.mjs` (the listing)
- `test/combat/forge_firstperson.test.js` - the spec against the game's table and screen places, the folder, the
  mirrors, the listing, the snap, the ask, the poses and tables in bounds, the reference kept out of the repo, and
  (ARENA2) the canvases against WEAPON04.CIF and the long blade worn and dyed; `tools/mutants/fpforge.json`

## Open

- Only WEAPON04.CIF is forged. The staff, dagger, mace, flail, warhammer, battleaxe, bow, fists and claws (WEAPON01,
  02 and 05 to 11) need weapons and specs of their own. Their frames show wood and the player's hands, which take the
  grade's other arm.
- The outline overlap with Daggerfall's frames averages 0.978 a frame. The lowest are the strike up's last frame
  (0.880) and the mirrored strike down-right (0.92 to 0.97): Daggerfall's record is not quite its source's mirror.
- The blade's mottling is a noise of the forge's own; Daggerfall's is finer.
- The enchanted files (WEAPO1xx.CIF) are not forged.
- An artist's drawn first-person frame has no studio door.
