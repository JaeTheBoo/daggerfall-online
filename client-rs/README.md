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
- `crates/dfo-travel`: time, travel and survival rules: the calendar, the day turn, the shared, sky and held clocks;
  map pixels and places across Tamriel; fast travel's time, fare and journey ask; the speed dials; needs, food and the
  waterskin; rest's rates and nights; foraging's baskets; the weather table and the zones' shared sky; wagons and
  horses. Held to the JS by `conformance/travel.fixture.mjs` (`fixtures/travel/cases.json`, no ARENA2 data).

Motor and math: `conformance/math.fixture.mjs` draws V8 Math results; `conformance/motor.fixture.mjs` drives the JS
PlayerMotor the way the game server's shadow does and records its state every frame. `crates/dfo-motor` must match both
bit for bit. For a long random soak: `MOTOR_SOAK=/tmp/soak MOTOR_SOAK_N=400 node conformance/motor.fixture.mjs`, then
`MOTOR_FIXTURES=/tmp/soak cargo test -p dfo-motor --test motor`.

The motor and camera fixtures commit their inputs and one FNV-1a 64 digest of the expected state per frame or row, not
the state itself. The soak commands above still work. With `MOTOR_FIXTURE_FULL=1` the fixture scripts also write the
full expected states to the git-ignored `conformance/fixtures/motor-full/` and `camera-full/` (a soak's to
`<dir>/full.json`), and the tests then name the first field that differs.
## dfo-sheet
`crates/dfo-sheet`: the character sheet rules (attributes, skills, levels, derived stats, effects as shown, the sheet
slice), matched to the JS bit for bit over generated characters by `conformance/sheet.fixture.mjs`. Its fixtures are
written by `node conformance/run-all.mjs` and stay out of git.
It also holds classic Daggerfall's random stream (`dfrandom.rs`, from `src/formats/dfRandom.js`) and the faction
ruler draws that use it; the caller owns the stream.
Every field of a save is read the way the JS reads it (`jsval.rs`): `null`, booleans, odd numbers and old negative
words. `characters-odd.json` checks such saves against the JS; `characters-odd-types.json` (strings, arrays and
objects in number fields) checks that every rule runs on them.
- `crates/dfo-items`: the item rules the client shows and predicts with (templates, materials, worth, stacks,
  weights, equip slots, the card's words, the powers' lines, the piece book's print), held to the JS by
  `conformance/items.fixture.mjs`. `data/templates.json` and `data/powers.json` are that fixture's
  `templates.json` and `powers.json`: after the JS changes them, copy them over (a test fails until they match).
## The game server's wire (`dfo_wire::gs`)
`conformance/gs.fixture.mjs` writes `fixtures/gs/`: `kinds.json` lists every frame kind between the client and the
game server (direction, sender and reader with file:line, whether the game reaches the sender, the closes, and the
frames where the page tells an outcome), and `cases.json` holds the JS samples and their mutants with the JS's verdict
on each. `cargo test --test gs` holds the Rust readers to every verdict.
A claim's room word is read whole (`gs::room`), its pieces judged by an `ItemLaw`: the game's item law is not in this
crate yet, so `read_up` takes every piece as an item and the tests pass the JS law's verdicts (`fixtures/gs/items.json`)
through `read_up_with`. A stand's grant (`gs::grant::stand_grant`) and an act's records (`gs::up::act_record`) are
held to the JS on every case too.
## The item law, names and sigils (`dfo-items`)
- `conformance/itemlaw.fixture.mjs` writes the item law's tables (`data/law.json`) and its answers on a few thousand
  honest and forged items. `dfo_items::law::WireLaw` answers the gs wire's `room::ItemLaw` with that law, and the gs
  claim cases get the JS verdicts through it. A book's file price reads the file through `law::ArenaData`.
- `conformance/itemnames.fixture.mjs` writes the name filter's Unicode tables and the names' data (`data/names.json`),
  and the JS's answers on texts, items and painting draws. Names are the default locale's (English).
- `conformance/sigils.fixture.mjs` writes the sigil stages and the sets' words at each stage (`data/sigils.json`), and
  the JS's answers on sigils and worn sets.
- The DFRandom draws (`dfo_items::dfrandom`, `dfo_items::painting`) are bit-exact with `formats/dfRandom.js`. A
  painting's PAINT.DAT records and TEXT.RSC variant counts come through `painting::PaintSource`.
After the JS changes a table, copy the fixture's file over the crate's `data/` copy: a test fails until they match.
- Item names in other languages: `dfo_items::locale::LocaleText` holds a locale's string tables (loaded from DFU-format
  CSV) and MAGIC.DEF's names. `fixtures/itemnames/locales.json` holds the JS's names for every locale in `locales/`.
