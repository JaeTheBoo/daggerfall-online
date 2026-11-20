# client-rs: the DFO Online client in Rust

A native desktop client drawn with wgpu (Vulkan, Metal, DirectX 12). It speaks the same wires as the JS client in
`src/`, which stays the source of truth: the relay, the game server and the account service import it.

The server decides, the client displays: this client sends intents and shows the server's answers.

## Layout

- `crates/dfo-wire`: relay, game server and account frames.
- `crates/dfo-motor`: the player motor, matched to the JS bit for bit.
- `conformance/`: Node scripts that run the JS rules and write fixtures; the Rust tests read them.

## Run

    cd client-rs
    node conformance/run-all.mjs   # writes conformance/fixtures from the JS
    cargo test

## ARENA2 readers and the renderer (second track)

- `crates/dfo-assets`: ARENA2 readers ported from `src/formats`. `conformance/assets.fixture.mjs` runs each
  `conformance/assets/*.mjs` part against real ARENA2 data (`sh tools/fetch-data.sh`, or set `ARENA2_PATH`) and writes
  `fixtures/assets/*.json` (names, sizes and hashes only; not committed, as they come from the game's data). The Rust
  tests skip without ARENA2.
- `crates/dfo-render`: the wgpu renderer. Tests render offscreen; in a container without a GPU install lavapipe
  (`apt-get install mesa-vulkan-drivers`).
- `crates/dfo-scene`: ARENA2 blocks laid out as `src/world` lays them out (RDB dungeon blocks, RMB town blocks, whole
  towns), handed to dfo-render as `SceneData`. `conformance/assets/scene.mjs` records the JS layout; its tests match it.
- `crates/dfo-app`: the desktop window. `--block NAME.RDB|NAME.RMB` or `--town Region/Location` shows that block or
  town from ARENA2 instead of the demo; `--pose x,y,z,yaw,pitch` moves the camera's start; `--snapshot out.png`
  renders one frame and exits.
- `crates/dfo-scene`: a block or town from ARENA2 as renderer scene data (`dfo-app --block S0000999.RDB`,
  `--town Daggerfall/Arkbridge`).
- `crates/dfo-terrain`: exterior ground meshes per map pixel. `crates/dfo-mobiles`: monster and NPC sprite picks.
- `crates/dfo-hosts`: the scene hosts' display duties (`src/scenes`): the street's light by the clock and the
  weather, the sky's pick, what falls, corpse, blood, candle and pile looks, banner anchors. `dfo-app` lights its
  exteriors with `street::street_look` (the weather word and the season come on `WorldView`), and draws each
  coastal pixel's water bed and sheet from dfo-terrain's `bed.rs`, with the murk under the sea. See
  `crates/dfo-hosts/HOSTS.md`.
- `crates/dfo-ui`: the 2D layer: classic fonts, text layout, HUD. `crates/dfo-audio`: sound effects, the FM music
  synth and the mixer (`device` feature for real output; needs libasound2-dev on Linux).
- `crates/dfo-mw`: Morrowind-format assets from `src/formats/morrowind`: BSA, ESM, NIF, DDS, skinning, particles and
  spell effects, cloak and face fits, the first-person arm and the item map, as display data. `conformance/assets/mw*.mjs`
  run the JS on `test/fixtures/mw` (and on `MW_DATA_PATH` when set). `cargo run -p dfo-mw --example render_nif --
  <file.nif> <out.png>` draws a mesh offscreen.
- `crates/dfo-intent`: the seam between the window and the world: `WorldSource`, `Intent` and the plain world types.
- `crates/dfo-intent`: the seam the network crates fill: `WorldSource`, `Intent` (requests only), `Place` keyed by
  world pixel (TAMRIEL-WIDE). `dfo-app` flags: `--place`, `--dungeon` (`Region/Location` in the Bay or `px,py`),
  `--block`, `--town`, `--snapshot <png>`, `--no-intro`, `--screen <name>` (with `--snapshot`: title, menu, pause,
  inventory, charsheet, travelmap, automap, journal, notebook, spellbook, book or talk over the place). In the window
  the classic screens open on the JS's default keys (Escape pause, F5 sheet, F6 inventory, Backspace spellbook, L and
  N journal, M automap, V travel map); a screen takes the input while it is up and sends its requests as intents.
  `--place px,py` past the Bay stands the town the world host rolls there (a capital's slice, an Arena place, a
  countryside town) on its pixel's ground, off the places bake (`~/.cache/dfo/places.json`, or `DFO_PLACES`; `node
  conformance/run-all.mjs` writes it). Without the bake such a pixel is its bare ground. `cargo run -p dfo-scene
  --example snap -- place PX,PY OUT.png` shots the town alone, with no ground.
  The port's own blocks (the Imperial City, the capitals' landmarks, the town walls) come from a second bake,
  `~/.cache/dfo/own.json` and `own.bin` (or `DFO_OWN` for the index; the `.bin` sits beside it), which the same run
  writes. dfo-app reads it once. Without it those cells stand nothing.
- `crates/dfo-fpview`: the first-person weapon view: the swing machine's frame clock (`src/characters/weaponStates.js`),
  the item's animation set and metal dye (`src/combat/fpsWeapon.js`), the sprite through dfo-render's `fp_weapon`,
  Weapon Widget's sheathe, bob and inertia, and the Morrowind arm's pace tables (`src/combat/fpArm.js`).
  `conformance/assets/fpview.mjs` traces the JS. `cargo run -p dfo-fpview --example snap -- <dir>` shoots every
  weapon type mid-swing.
