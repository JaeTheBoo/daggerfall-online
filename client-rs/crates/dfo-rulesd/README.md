# dfo-rulesd

The rule files dfo-rulesc did not reach: the 131 files of the rulesc triage
(`/mnt/project-files/rust-client/rulesc-triage.md`) marked RULE that no crate named, and the JS dfo-rulesc waited on
(its README, "Waiting on JS").

`conformance/rulesd.fixture.mjs` runs each `conformance/rulesd/<part>.mjs` against the real JS and writes
`fixtures/rulesd/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesd` holds every case to it.
