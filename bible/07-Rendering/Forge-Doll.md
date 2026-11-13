# Forge Doll

The paper doll and the pack show the weapons, armour and clothes the sprite forge made. Every metal's sword, dagger,
mace, flail, warhammer, battleaxe, staff and bow, every armour set's helm, cuirass, pauldrons, gauntlets, greaves,
boots and shields, and every clothing item in each of its variants, is rendered from the forge's own models into
Daggerfall's doll records. Since an item's pack icon is its doll record, the pack shows the same picture. A weapon is
drawn in its metal's own colours; armour and clothes in the shading and the dye of Daggerfall's own doll.

## How it works

**Where the pictures go.** Each picture replaces one of Daggerfall's doll records, named as the texture door asks for
it: `<archive>_<record>-0_<Metal>.png` under `public/art/studio/forge/doll/`, the metal's dye in the name (Silver's,
Unchanged, by the bare name). Leather, chain and silver armour share Silver's dye, so a leather or chain piece's picture
carries its set's name (`_Leather`, `_Chain`), and the doll and the pack ask a piece of that set by it where the studio
holds one (`src/systems/studioArt/forgeDollAsk.js`); anywhere else they ask by the dye, so a mod's picture still
answers. The studio registers them (`studioArt.js`), over a mod's pictures and the classic ones.

**Drawn whole.** A picture is the whole weapon or piece, cut to what it draws, and its place on the doll is written in
the PNG (its `oFFs` chunk, in the doll's own pixels; `src/formats/pngOffset.js`). As the studio decodes it, the texture
door hands that place to the doll as the picture's rect, as it hands on a mod's paper-doll `<rect>`, so the doll draws
it whole there. Daggerfall's variants of a piece (three cuirasses, four greaves, six helms) each have a box of their
own, and a forge piece stands past most of them. The pack shows the whole piece too.

**Weapons** (`tools/sprite-forge/dollweapons.py`, `dollrender.py`). The weapon archives are 234 (a man's) and 233 (a
woman's). A one-handed weapon has a record for each hand, a two-handed one a single record. Each record is fitted from
the player's own picture (`dollReference.mjs`): the weapon's line, its grip where that line passes the doll's fist (the
doll's hands never move), and its far end. The forge's model of the kind (`SHEATH_OF_TEMPLATE`'s: every sword type
draws its metal's sword, the Shortsword and the Wakazashi its short one where it has one, `dollweapons.py`
`SHORT_BLADES`) is turned, scaled and placed to match, and drawn in its metal's own colours on the forge's own
stage and lights, as its held weapons are. Its face is the one whose outline overlaps the record's more (`--face`). The
left hand's fingers are cut across its grip.

**Staff and flail.** A staff is placed by its two ends, Daggerfall's head to its foot, since it is held anywhere along
it. A flail's chain hangs straight down from its eye (`hanging`), as Daggerfall's does by its ball's weight, and its
handle is measured to that eye.

**Armour: the fit** (`tools/sprite-forge/dollarmour.py`, `dollarmourrender.py`). Each gender's four body shapes have an
archive of their own (245-248 a woman's, 249-252 a man's). The forge's body is fitted to each doll body's outline by
CMA-ES, as `fit.py` fits a class sprite's frames: its turn, its arms, legs, spine and head, its size and width, where it
stands. Each set is worn by the fitted body and each piece rendered alone, the body held out. A smooth warp then carries
the forge body's outline onto the doll's (`warp_field`: demons on their signed distances), and every piece moves with
it, so a shoulder or a splayed foot lands where the doll's is. The doll's hair is left out of that outline.

**Armour: the head.** The head is turned square to the camera (`facing`). Daggerfall's doll turns its body but looks
straight at the viewer, so a helm shows its face full on, its visor over the doll's face. Daggerfall's doll heads are
narrow for their bodies, so a helm is measured across the middle of the head, crown to chin, as the doll draws it
(horns and crests not counted), against the middle width of Daggerfall's own helm records for that body. A wider helm
is narrowed across, its height kept, and drawn again (`fit_helm`).

**Armour: the plate's light.** A piece's plate takes its light from its facing (`chrome`, a normal render): bright
down each plate's middle, dark at its rims, a dark seam where plates meet, as Daggerfall's records draw plate. A seam
is a line (`seams`). A texel turned from nearly all round it, such as a rivet, takes its neighbours' facing. A line
broken by one texel is joined, and a seam shorter than ten texels is dropped, so none reads as a black fleck or a
stitch. Mail keeps the render's light.

**Armour: the light.** Each piece is rendered grey on the forge's own lights, its fine detail averaged into its texels.
Every texel's material is read by a second render (`_ids`): plate, mail, leather or other. Plate and mail are graded
share for share onto the shading of Daggerfall's own records of that piece, by each face's tone, so a helm under the
top light stays as grey as Daggerfall's helms. They are then laid grey on the metal band's steps (layers.py `dyeable`). As the studio decodes an armour
picture, it dyes that grey as ChangeDye dyes the classic band: step `k` takes the dye table's place `15 - k`
(`dyeForgeDoll`). A set the forge draws in its own colours (elven gold, dwarven bronze, daedric black) lays the same
light across its own ramp, never grey, so no dye touches it.

**Armour: the cut.** A sliver of one material a texel wide inside another is drawn as the one round it, and a lit line
a texel thin takes its neighbour's colour (`unglint`), so no rim reads as stitching. A plate or mail helm's padding,
seen through its slits, takes the metal's darkest, as Daggerfall draws a visor's slits. A few texels the render breaks
off a piece, such as a horn's tip, are taken off (`unstray`). Where Daggerfall's record covers
the doll's body and the forge's piece misses it by a few texels, the nearest texel carries over it (`cover`). Each
record's picture is then written whole and placed (`write_placed`). The cuirass's arm plates go to
the pauldrons and its hip plates and mail skirt to the greaves, as Daggerfall draws them. The shields are fitted to
their records by outline and graded the same way.

**Armour: the helm's mask.** A helm's records each have a mask (`_Mask`), at its picture's own size and place: every
texel of the doll's head the helm leaves bare but its face (`doll_face`, what one of Daggerfall's helm records for the
body leaves showing), so hair, a circlet or the scalp never shows past a helm.

**Clothing** (`tools/sprite-forge/dollclothes.py`). A clothing item's records are its template's archive plus the body
shape (235-238 a woman's, 239-242 a man's), one a variant. Each variant is drawn as the garments the wardrobe makes for
it (`forgeWardrobe.js` `GARMENTS_OF_TEMPLATE`), the ones characters wear in the world (`Sprite-Forge.md`). Every garment
a body's items name is worn at once by the fitted body, posed, its drapes hung over it. Each variant's garments are
rendered together, the body held out, and warped onto the doll's outline as the armour is.

**Clothing: the dye.** The cloth and its leather are graded share for share onto the cloth band (0x60) of Daggerfall's
own record, or its archive's where a record has little, and laid grey on that band's steps. Gilt, fur, trim and soles
keep their own colours. A clothing record is drawn once, under its bare name (`<archive>_<record>-0.png`). The studio
registers it again under every clothing dye (`forgeDollAsk.js` `CLOTH_DYE_NAMES`, `dollDyeEntries`). It dyes each on
the clothing band as it decodes (`dyeForgeDoll`, the Clothing table), as ChangeDye dyes Daggerfall's.

**Clothing: cloaks and hoods.** A cloak's first record is its inside, drawn behind the body: the cloak rendered with the
body hidden. A record whose hood is up (a hooded cloak, the hooded robe) has a mask, as a helm's has, so the doll's
hair never shows past the hood. A cloak's variants start past its inside's record. Daggerfall's casual cloak is hooded
at its second, third and sixth variant, the man's robe at its first and the woman's at its second, as their hair
masks show.

**Roleplay & Realism: Items** (`tools/sprite-forge/rripics.py`). The mod's 280 pictures are drawn by this same
pipeline at the names, sizes and places its index keeps (`06-Systems/Roleplay-Realism-Items.md`). The Hatchet and the
Short Flail are the battleaxe and flail makes cut down, placed on the doll's fist as the battleaxe is. The light set is
worn by the fitted bodies, warped onto the doll's outline and graded onto Daggerfall's shading of the matching piece:
the jacket the cuirass's, the cap the helm's. Each cap's mask is the hair it covers. They go to
`public/art/studio/forge/rri/` as `rri-<name>.png`, and the mod's own door wears them, not the studio.

## Rules

- A picture is rendered from the forge's models. Only where Daggerfall's hand, body and head stand, and how its records
  are shaded, are read from the player's data (`01-Overview/Port-Doctrine.md`).
- Every weapon template's records, every armour piece's records in every body and every shield's, in every metal,
  hold a whole picture placed on the doll, and every helm record its mask at its size and place:
  `test/systems/studioArt/forgedoll.test.js`.
- Every clothing template's records in every body hold a whole picture placed on the doll, a cloak's inside too, and
  a hooded record its mask: `test/systems/studioArt/forgedoll.test.js`.
- An armour or a clothing picture's grey is the dye's. A weapon's picture is its metal's own colours and takes no dye.
- A clothing variant shows the garments the world sprite wears for it. Where Daggerfall draws several designs for one
  item (the formal brassiere's five), the forge draws its one garment in each.
- Elves wear the human body, fitted to the elves' doll. Khajiit and Argonians wear it too, fitted to their doll's
  outline, since the forge builds no armour on a beast body yet.

## Running it

```
ARENA2_PATH=... node tools/sprite-forge/dollReference.mjs /tmp/doll-ref.json
python -I tools/sprite-forge/dollweapons.py --ref /tmp/doll-ref.json --fit
python -I tools/sprite-forge/dollweapons.py --ref /tmp/doll-ref.json --face
python -I tools/sprite-forge/dollweapons.py --ref /tmp/doll-ref.json --out public/art/studio/forge/doll
python -I tools/sprite-forge/dollarmour.py --ref /tmp/doll-ref.json --fit
python -I tools/sprite-forge/dollarmour.py --ref /tmp/doll-ref.json --out public/art/studio/forge/doll
python -I tools/sprite-forge/dollclothes.py --ref /tmp/doll-ref.json --out public/art/studio/forge/doll
python -I tools/sprite-forge/rripics.py --ref /tmp/doll-ref.json --out public/art/studio/forge/rri
```

`dollclothes.py --bodies male:2 --templates 165,166` renders those again; all eight bodies take about half an hour.

## Code and tests

- `tools/sprite-forge/dollReference.mjs` - the doll's records and bodies, read from ARENA2, outside the repo
- `tools/sprite-forge/dollweapons.py`, `dollrender.py` - the weapons' fit and render; `specs/doll-weapons.json`
- `tools/sprite-forge/dollarmour.py`, `dollarmourrender.py` - the bodies' fit and the armour's render;
  `specs/doll-bodies.json`
- `tools/sprite-forge/dollclothes.py` - the clothes' render, from the wardrobe's garments
- `tools/sprite-forge/rripics.py` - Roleplay & Realism: Items' pictures; `test/systems/ownwork4_rriart.test.js`
- `public/art/studio/forge/doll/` - the pictures
- `src/systems/studioArt/forgeDollAsk.js` - the set's name a leather or chain piece is asked by; the clothing dyes a
  clothing picture answers
- `test/systems/studioArt/forgedoll.test.js` - every record covered, at its size, named as the door asks
- `test/systems/studioArt/forgedollask.test.js` - the set's ask, the doll folder's names, the dye at decode, a
  clothing picture under every dye
