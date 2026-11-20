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

Motor and math: `conformance/math.fixture.mjs` draws V8 Math results; `conformance/motor.fixture.mjs` drives the JS
PlayerMotor the way the game server's shadow does and records its state every frame. `crates/dfo-motor` must match both
bit for bit. For a long random soak: `MOTOR_SOAK=/tmp/soak MOTOR_SOAK_N=400 node conformance/motor.fixture.mjs`, then
`MOTOR_FIXTURES=/tmp/soak cargo test -p dfo-motor --test motor`.

The motor and camera fixtures commit their inputs and one FNV-1a 64 digest of the expected state per frame or row, not
the state itself. The soak commands above still work. With `MOTOR_FIXTURE_FULL=1` the fixture scripts also write the
full expected states to the git-ignored `conformance/fixtures/motor-full/` and `camera-full/` (a soak's to
`<dir>/full.json`), and the tests then name the first field that differs.
- `crates/dfo-sea`: the sea's rules - the naval and Come Sail Away wires, a volley's balls, the helm, the sea serpent's
  body, the sea's acts and boards, matched to the JS (`conformance/sea.fixture.mjs`).
