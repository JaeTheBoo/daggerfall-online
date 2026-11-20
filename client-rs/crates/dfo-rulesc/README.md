# dfo-rulesc

The client rules still left outside the scenes, the UI, the world and the drawing. The triage of the 489 files this
crate was given is `/mnt/project-files/rust-client/rulesc-triage.md`: RULE files are ported here, DRAW and SOUND files
belong to the drawing thread, DATA files are read where a rule needs them.

`conformance/rulesc.fixture.mjs` runs each `conformance/rulesc/<part>.mjs` against the real JS and writes
`fixtures/rulesc/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesc` holds every case to it.

## net (src/net)

## systems A (quest, questlines, travel, map, item, spell, card, bounty, settings, roleplayRealismItems)

## systems B and the rest (src/systems, characters, combat, player, ai, formats)
