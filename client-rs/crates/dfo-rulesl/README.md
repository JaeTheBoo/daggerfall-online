# dfo-rulesl

The rules the scene hosts handed back in the hosts3 round. `conformance/dfo-rulesl.fixture.mjs` runs each
`conformance/dfo-rulesl/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesl/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesl` holds every case to it.

## DONE

| Module | Ports | Conformance part |
|---|---|---|
| `wind_model` | src/systems/wind/wind.js createWindModel, frontFactor, gustEnvelope, VIOLENCE: the sky's wind and gust that `wind_drive` takes | `a_wind` |

## PORTED ELSEWHERE

- src/systems/wind/windDrive.js windDrive: `dfo_hosts::wind_drive::wind_drive` (its fixture conformance/assets/winddrive.mjs).
  What the app lacked was its input, the sky's wind: `wind_model::WindModel::vector` and `gust`.

## CLIENT-DECIDES

None of the ported rules decide an outcome. The spots below stay deciders on the client today; they are not ported as
deciders here. Each names what the server would need.
