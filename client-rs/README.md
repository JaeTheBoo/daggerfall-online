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
