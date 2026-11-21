# dfo-rulesj

The land and road rules the drawing trace handed back (worker item rules3). `conformance/dfo-rulesj.fixture.mjs` runs
each `conformance/dfo-rulesj/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesj/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesj` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `red_mountain` | src/world/tamriel/redMountain.js: the frame (`RedMountainFrame::stand` off heartsAnchor and the fit), dirOf, coneProfile, coneGrade, the crown, redMountainGround, redMountainLand, the smooth cone (smooth, lift_at, node_lift, top_near), reaches, lavaBed, lavaIn | `a_red_mountain` |
| `ghostfence` | src/world/tamriel/ghostfence.js: ghostfenceRadius, sampleToPixel, the frame (band, open, byPixel, runsBy), inside, on, shuts, roadBlocks, pylonsIn, panel, curtainPoint, runCuts, near, beside | `a_red_mountain` |
