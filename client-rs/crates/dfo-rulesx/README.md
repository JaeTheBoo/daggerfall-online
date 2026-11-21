# dfo-rulesx

The window rows' rules, third batch: the rules the winrows hosts ask that no crate held. Each is held to the real JS
by `conformance/dfo-rulesx.fixture.mjs` (one Node process per `conformance/dfo-rulesx/<part>.mjs`, each writing
`fixtures/dfo-rulesx/<part>.json`); `cargo test -p dfo-rulesx` checks every case. The rules that live inside a host's
closure (world.js, townTalk.js, harbourHost.js) are read from the source text and run over fakes, so a change to the JS
changes the fixture.

## DONE

- src/world/smallerDungeons.js `dungeonRoomSize`, `builtDungeonSize`: `dungeon_room` (`a_room_anchor`).
- src/scenes/world.js `anchorLanding` (with groundFrameHost.js `scaleOf`): `anchor_landing` (`a_room_anchor`).
- src/scenes/townTalk.js `_toneTaste`, `_toneHeard` and the talk window's `answer` for a legacy row, and
  src/scenes/world.js `legacyTopicRows`' `ctx`: `talk_tone` (`b_talk_tone`). The rows' answers themselves
  (`answerTopic`, `answerDeed`) are dfo-rulesp `legacy::Legacy::answer_row`.
- src/scenes/harbourHost.js `navalHarbourNear` (the ether isle's branch, Arena's branch past the Bay, the ring's port
  towns, the once-a-pixel holder): `harbour_near` (`c_harbour`).
- src/scenes/world.js `timersSource` (the gate, serpent, Super dungeon, stars and Elite rows' source, the seat ask's
  clock, the shared clock's `relayOf`, the serpent's `fellAt`): `timers_source` (`d_timers`).

## PORTED ELSEWHERE

- src/systems/item/itemBound.js `setRealmLocked`: a module-state setter; the locked keys are a list the readers take,
  dfo-rulesc `systems::item::marks::Binds` (`realm_locked`, `is_realm_locked`) and dfo-economy
  `trade_modes::is_realm_locked`. The host keeps the list where the JS keeps `_realmLocked`.
- src/systems/item/itemLaw.js `lawTemplate`: dfo-items `templates::TemplateBook::law` (the client registers every law row,
  so `templateByIndex` answers it; a fraction or a non-number reads none).
- src/systems/item/itemInfo.js `itemLongName`: dfo-items `naming::ItemRules::item_long_name`.

## What stays the host's

- `anchor_landing`: the ground's law (`restandHeight`, dfo-hosts `land::ground_frame::GroundFrame::restand_height`),
  the floating origin and the compensation are handed in.
- `harbour_near`: the lookups (the isles, Arena's ports, the capitals, the Bay's map directory, the world registry) are
  the host's `HarbourLookups`. Each town's footprint (`harbourOf`, dfo-rulesd and dfo-rulesh `harbour_book`) and its keep
  (`harbourKeep`, dfo-sysb `naval::harbour_keep`) are mapped over the list by the host: WIRING.
- `timers_source`: each part's rows (`sdHost.timers()`, `starfall.timerRows()`, `egClient.timers()`, `raidTimerList`)
  arrive made; the gate's `fellAt` and the boards' door are dfo-events `board::timers::TimerHost`'s; the seat list's
  read is the host's call. dfo-events `board::timers::event_timer_rows` makes the rows of the source.

## CLIENT-DECIDES

None: these rules show and predict; none decides an outcome.
