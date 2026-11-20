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
