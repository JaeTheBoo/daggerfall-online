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

## dfo-sheet

`crates/dfo-sheet`: the character sheet rules (attributes, skills, levels, derived stats, effects as shown, the sheet
slice), matched to the JS bit for bit over generated characters by `conformance/sheet.fixture.mjs`. Its fixtures are
written by `node conformance/run-all.mjs` and stay out of git.
It also holds classic Daggerfall's random stream (`dfrandom.rs`, from `src/formats/dfRandom.js`) and the faction
ruler draws that use it; the caller owns the stream.
Every field of a save is read the way the JS reads it (`jsval.rs`): `null`, booleans, odd numbers and old negative
words. `characters-odd.json` checks such saves against the JS; `characters-odd-types.json` (strings, arrays and
objects in number fields) checks that every rule runs on them.

Motor and math: `conformance/math.fixture.mjs` draws V8 Math results; `conformance/motor.fixture.mjs` drives the JS
PlayerMotor the way the game server's shadow does and records its state every frame. `crates/dfo-motor` must match both
bit for bit. For a long random soak: `MOTOR_SOAK=/tmp/soak MOTOR_SOAK_N=400 node conformance/motor.fixture.mjs`, then
`MOTOR_FIXTURES=/tmp/soak cargo test -p dfo-motor --test motor`.

The motor and camera fixtures commit their inputs and one FNV-1a 64 digest of the expected state per frame or row, not
the state itself. The soak commands above still work. With `MOTOR_FIXTURE_FULL=1` the fixture scripts also write the
full expected states to the git-ignored `conformance/fixtures/motor-full/` and `camera-full/` (a soak's to
`<dir>/full.json`), and the tests then name the first field that differs.

## dfo-combat

`crates/dfo-combat`: the combat rules the client shows and predicts (the weapon machine and the swing's clock, the
first-person weapon's view state, spell hands, techniques, two hands, reach and target picking, guns and shafts, blood
timing, combat feel, the terms a blow carries, and the hit and damage chains the JS client still rolls), each held to the
JS bit for bit by a `conformance/combat_*.fixture.mjs`. Its fixtures are seeded, written by `node conformance/run-all.mjs`
and stay out of git. `crates/dfo-combat/README.md` lists the modules and the CLIENT-DECIDES places.
