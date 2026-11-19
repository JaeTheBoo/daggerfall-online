# Studio Art

The studio is the folder where the game's own artists put their pictures, `public/art/studio/`. A picture named for a
texture it replaces is worn by the game in place of that texture: a painted ship, a wagon, a town's hanging, a yard, or
any Daggerfall texture. The player sees the artists' work over the port's painted stand-ins and over every texture
mod.

## How it works

### The folder

- `public/art/studio/README.md` is the artists' guide; `artists.json` is the roster (`{ artists: [{ folder, name,
  approved }] }`); each artist's drawings sit under `<artist>/`, any folders deep. No artist folder exists until an
  artist's first picture makes it.
- **Naming.** A picture is named for the texture it replaces, as every Daggerfall texture pack names one:
  `<archive>_<record>-<frame>[_<dye>][_<map>].png` (`src/systems/textureReplacement.js` `textureName`). A label for
  people may follow `--`, which no DFU name holds. `src/systems/studioArt/studioArt.js` `studioFile` reads a path; a dye
  must be one the game asks by (`askedDye`).
- **The rules** (`scripts/studioArtIndex.mjs` `studioListing`): a file is worn only if it is in a rostered artist's
  folder; every path name is letters, digits and `_ . -` and none of Windows' reserved names; it is a real PNG file, not
  a link; it is named for what it replaces; it is at most 2048 texels a side and 4 MB; one picture a slot (first path
  wins). A forge layer strip may be 2304 wide (`FORGE_STRIP_MAX_WIDTH`, a 256 cell for each of 9 frames): the game
  decodes it and lays its cells itself, never as a texture, and a thrust's reach makes it wider only. Artist-computer litter (`.DS_Store`, `Thumbs.db` and the like) is passed over.
- A refused file is left out of what the game is served and named as a problem. `node tools/studioArt.mjs check` tells
  the artist; the folder test fails the suite on any problem, so none ships.

### How the game finds the pictures

- The dev server keeps the listing (`scripts/studioArtIndex.mjs` `studioListingKept`). A worker thread makes it when
  the server starts, reading many pictures at once, and the server answers `art/studio/index.json` with the last one
  made, so no ask waits on the folder. The worker makes it again after every ask and every change the watcher sees in
  the folder, and opens again only a picture whose size or time changed. A dropped picture is worn on the load after
  that. The build writes the same listing beside the copied pictures for the site and the desktop app.
- The forge's layer strips are not listed one by one. The listing's `layers` names those the forge's index
  (`forgeLooks.json`) names and the folder lacks, or those it holds, whichever is shorter
  (`src/systems/studioArt/forgeLayers.js` `forgeLayerListing`). The install reads every shipped strip back
  (`forgeLayersListed`), so a strip not shipped is never listed, and no look is drawn without it.
- The deployed site ships the strips as lossless WebP under the same listing: `studioUrl` asks for a strip's `.webp`
  where the build set `FORGE_WEBP` (`src/systems/studioArt/forgeWebp.js`; `Home.md`, Deploy).
- A built site ships each strip's bytes once. Where strips are byte-for-byte the same, the build keeps the first path
  in sorted order and removes the others, with or without the WebP cache (`scripts/forgeWebp.mjs` `stripCopies`). The
  listing names them in `layers.copies`, each kept strip with its copies, and still lists every strip as shipped. The
  install reads the table before it asks for any strip, and `studioUrl` asks for a copy at the kept strip's address
  (`setStripCopies`, `servedStudioPath`). The forge viewer reads it the same way. The dev server's listing has no
  table, so it serves every PNG as it lies in the tree.
- The dev server's watcher passes the forge's renders by (`vite.config.js` `server.watch`): no module imports them.
  The listing made after each ask still finds a changed render.
- `installStudioArt` runs once from `src/scenes/shared.js` `ensureAudio`. It registers every picture on the texture
  door's vendor tier. An archive's first load waits for that registration at most `STUDIO_HOLD_MS` (3 s), so a slow
  network costs the art, never the world. Pictures of archives past TEXTURE.511 are decoded up front for the painted
  doors; Daggerfall's own records decode with their archive's load. No listing served means the game as it was. The
  install never rejects: a listing, or the placed people's rules (`forgeStanding.js`), that will not read answers 0
  and is asked again at the next boot.
- `studioPaints` is one frozen list, made again only when the install changes what the studio paints: every forged
  foe asks it every frame (`forgeMoves.js` `hasForgeMove` reads it by archive and record).

### Where it stands

- On the vendor tier the studio's entry wins whichever registers first, and keeps what it covers
  (`src/systems/textureReplacement.js` `addVendorTextures`). A studio picture that will not load falls back to the
  picture it covers. Over a stand-in it takes the stand-in's size, scale and box, so a billboard stands as big as the
  one it replaces at any resolution.
- So a studio picture draws over the painted ship and hanging stand-ins, over every texture mod (shipped or attached),
  over the mods' art, and on the ground (`src/systems/dfmodTextures.js` `dfmodGroundLayers` lays its records
  into the tile set). It draws with Replace Game Artwork off and on Classic: it is the game's own art.
- A player's own loose texture pack still answers first. The spectral archives take no replacement.
- An artist's picture is worn as drawn; the palette look laid on pictures painted from numbers is not laid on it. The
  sprite forge's renders (`forge/`) are snapped to the palette with no grain (`07-Rendering/Sprite-Forge.md`).
- The forge's folder also carries first-person weapon frames, named by their weapon file (`WEAPON04.CIF_1-2.png`). The
  studio lists them apart from its textures, and the first-person weapon wears them, snapped and dyed
  (`07-Rendering/First-Person-Forge.md`).
- It carries the forge's layers too, named by body, layer and animation (`forge/layers/male/helm_walk.png` and its
  depth, `helm_walk_z.png`). The studio composes the class archives' records from them, a look a class archive
  (`src/systems/studioArt/forgeLayers.js`, `07-Rendering/Sprite-Forge.md`).
- The item forge's renders (`07-Rendering/Sprite-Forge.md`, The item forge): a picture of a thing under
  `forge/<family>/`, named for the record it stands for. Each family's door registers its stand-in, which fetches the
  render (`forgeRender.js` `forgeStandIn`); the studio wears a named one over it as it wears any picture.
- The forge's doll pictures (`forge/doll/`) are the weapons' and armour's doll records in every metal, named as the
  texture door asks by the metal's dye, a leather or chain piece's by its set's name (`_Leather`, `_Chain`), which only
  this folder may carry. An armour picture's grey is dyed as it decodes, as the classic band is
  (`07-Rendering/Forge-Doll.md`).
- The forge's creature frames (`forge/255/` and the others) are worn only while the monster switch is on
  (`src/systems/studioArt/forgeMonsters.js`, `07-Rendering/Beast-Forge.md`). It is off, so a monster keeps
  Daggerfall's sprite; an artist's picture of one is still worn.
- The forge's art of weapons, people, horses and tools is worn unless the player turns it off: the `forge-art` row of
  the features (`src/systems/features.js`, the `forgeArt` pref, on by default), which the settings (Graphics, Textures
  & looks) and the profile card (`src/ui/enhanced/enhancedAccount.js` `artRow`) both show. Off, the install leaves out
  the forge's first-person frames and their layers, its held pictures, its bows, the bodies' layer strips, the doll's
  pictures, the torches, the cart's horse, the hip lantern and the quiver (`studioArt.js` `forgeArtOn`,
  `isForgeCharacterArt`). Each then draws what the game draws without the forge: a weapon its mod's or Daggerfall's
  frames, a person Daggerfall's sprite, the doll Daggerfall's or a mod's record, the hip lantern Daggerfall's picture
  from behind alone, the quiver its painted tube. It is read as the game loads.
- The forge's people stand in only for the art the game ships. A picture the player chose on the Replacements pane, the
  player's loose pack and an attached mod outrank them (`src/systems/studioArt/forgeYields.js`). Where one of these draws
  a placed person's flat, the person keeps it. Where one draws any picture of a class archive, its foes keep the class
  archive: no dress, own moves or forged fall, and none of the class look's composed records. Where one draws a body's
  corpse, the body falls as that corpse. A player drawn as a class follows the same rule, and an Eye of the Beholder
  body picture the player replaced outranks the dress (`07-Rendering/Sprite-Forge.md`).

### The painted doors

| Model | Archive | Door |
|---|---|---|
| Galleon, carrack, large boat | 38131, 38141, 38171 | vendor tier stand-ins (`src/world/ships/galleonArt.js`) |
| Tapestries, banners, rugs | 38202 | vendor tier (`src/world/detStandIns.js`) |
| Wagons, carts, caravan and its room | 38181 | `src/scenes/horseCartPool.js`, `src/scenes/caravanRoom.js`, `src/world/wagonModels.js` |
| Stable, wagon yard, joinery | 38221 | `src/scenes/merchantYardsHost.js` |
| Shipyard, lighthouse | 38231 | `src/scenes/portHost.js` |
| LeFay monument | 38211 | `src/scenes/lefayMonumentHost.js` |

The painted doors upload their own pictures through `wearPainted`, which asks `paintedReplacement` first. Each door asks
in its own row order. A picture that lands after its slot was painted is handed again, and only the newest wear of a slot
takes it. A wagon's paint `i` is its own record, `i` x 100 past the built one, so each paint is its own slot.

### The slots

`src/systems/studioArt/studioSlots.js` `STUDIO_SETS` is the catalogue of the eight painted models: 248 slots, 29 of them
cut-outs (clear texels cut a hole; on a solid slot a clear texel draws black). `studio.html` (`src/tools/studioLab.js`)
shows every slot as painted, the studio's picture beside it, and saves a slot's template.
`node tools/studioArt.mjs templates` writes them all. Daggerfall's own textures are slots too, but they are the player's
data, so nothing draws them as templates.

## Rules

- The studio exists for the team's own 2D art (Mac). The roster holds trashBattery and Redclaw (Mac), maya (the
  owner) and the sprite forge (Mac).
- The studio's pictures are claimed as the port's own, not as a render of game data; Port-Doctrine stands unchanged. By
  committing a picture, an artist says it is their own drawing with no pixel of ARENA2's.
- `test/tooling/doctrine.test.js` reads the folder by the studio's own membership rule: a served picture is ours, and
  anything else in the folder is unexplained.
- No index file is committed. Unlike every other texture pack (third-party archives with tool-made indexes), the studio
  is a folder people paint into, so the listing is made where it is served.

## Code and tests

- `src/systems/studioArt/studioArt.js` - `studioFile`, `installStudioArt`, `paintedReplacement`, `wearPainted`
- `src/systems/studioArt/studioSlots.js` - `STUDIO_SETS`, `studioSlots`
- `scripts/studioArtIndex.mjs` - the folder's rules and the listing (Vite plugin and build)
- `tools/studioArt.mjs` - `check` and `templates`
- `src/tools/studioLab.js` - `studio.html`
- `test/systems/studioArt/studio1_door.test.js` - names, the vendor tier's law, the install, row orders, late pictures,
  every door
- `test/systems/studioArt/studio1_folder.test.js` - the folder as it stands, the rules, the plugin, the check, the slots
- `test/systems/studioArt/auditstudio1.test.js` - the audit's fixes

## Open

- UI pictures (IMG, CIF, RCI: the HUD, windows) have no general door. The studio wears TEXTURE archives, and the
  forge's first-person frames only from its own folder.
- Other painted archives have no slot set: the gate (38101) and its court (38111), the Abyss realm (38151) and remnant
  (38155), the blood atlas (38001). Hand-uploaded mod art (torches, waves) has no door either.
- The horses' coats are re-tinted from one picture (`src/systems/horse/horseCoats.js`) and need slots of their own.
- Maps beyond albedo are registered under their DFU names and drawn only where the pipeline asks; a ship's night window
  reads its emission map.
