//! The seats' law (src/net/townSeatLaw.js, the client's part) against the JS (conformance/fixtures/seats/seat.json): the
//! registry, the words the town, the map and the Seat tab say, the week, the Chronicle, the Edicts, battles and Seasons.
mod common;

use common::{check, f, num, untag};
use dfo_seats::seat_law as l;
use serde_json::{json, Value};

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn o(v: &Value) -> Option<&Value> {
    (!v.is_null()).then_some(v)
}
fn on(v: Option<f64>) -> Value {
    v.map_or(Value::Null, num)
}
fn os(v: Option<String>) -> Value {
    v.map_or(Value::Null, Value::from)
}
fn pixel(v: &Value) -> Option<[f64; 2]> {
    v.as_array().map(|p| [f(&p[0]), f(&p[1])])
}
fn zero(v: &Value) -> Option<f64> {
    o(v).map(f)
}
fn season_json(x: &l::Season) -> Value {
    json!({ "n": num(x.n), "start": num(x.start), "end": num(x.end) })
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "seatRegion" => {
            let r = f(&a[0]);
            let crown = if r.fract() == 0.0 { l::crown_of_region(r as i64) } else { None };
            json!([l::seat_region_ok(r), crown])
        }
        "seatPlainBanner" => l::seat_plain_banner(&a[0]).unwrap_or(Value::Null),
        "seatsSwitchOf" => l::seats_switch_of(&a[0]).into(),
        "seatKeyOk" => json!(l::seat_key_ok(f(&a[0]))),
        "seatReportOf" => l::seat_report_of(&a[0]).unwrap_or(Value::Null),
        "seatReportText" => l::seat_report_text(&a[0]).into(),
        "parseSeatReport" => l::parse_seat_report(s(&a[0])).unwrap_or(Value::Null),
        "guildWords" => l::guild_words(&a[0]).into(),
        "charterName" => l::charter_name(o(&a[0])).into(),
        "holdingWords" => l::holding_words(&a[0], a[1] == true).into(),
        "holdingTabLine" => l::holding_tab_line(&a[0]).into(),
        "seatArrivalLine" => l::seat_arrival_line(&a[0], o(&a[1]), a[2] == true, f(&a[3])).into(),
        "seatTipOf" => l::seat_tip_of(o(&a[0]), f(&a[1]))
            .map_or(Value::Null, |(title, lines)| json!({ "title": title, "lines": lines })),
        "seatInfoLine" => l::seat_info_line(&a[0], o(&a[1])).into(),
        "seatMapMark" => l::seat_map_mark(&a[0]),
        "seatBannerOf" => l::seat_banner_of(&a[0]).unwrap_or(Value::Null),
        "seatNoStandingsLine" => l::seat_no_standings_line(&a[0]).into(),
        "seatHolderLine" => l::seat_holder_line(o(&a[0])).into(),
        "seatBattleLine" => os(l::seat_battle_line(o(&a[0]))),
        "standingTrend" => {
            let t = l::standing_trend(o(&a[0]));
            json!([on(t), l::standing_trend_words(t)])
        }
        "seatClaimLine" => l::seat_claim_line(&a[0], zero(&a[1])).into(),
        "seatShopFactor" => num(l::seat_shop_factor(o(&a[0]), a[1].as_str())),
        "seatHallOf" => json!(l::seat_hall_of(o(&a[0]), a[1].as_str())),
        "seatHoldingLines" => json!(l::seat_holding_lines(&a[0], o(&a[1]))),
        "seatRuleLine" => os(l::seat_rule_line(&a[0], o(&a[1]))),
        "seatArrivalNews" => os(l::seat_arrival_news(o(&a[0]))),
        "festivalRules" => json!(l::festival_rules(o(&a[0]))),
        "seatTitheCap" => num(l::seat_tithe_cap(o(&a[0]))),
        "hallOfRecordsTitle" => l::hall_of_records_title(o(&a[0])).into(),
        "seatPledgeWords" => os(l::seat_pledge_words(s(&a[0]), &a[1])),
        "seatWeek" => {
            let ms = f(&a[0]);
            let w = l::seat_week_of(ms);
            json!([num(w), num(l::seat_week_start_ms(w)), l::seat_phase_of(ms), l::battle_when_text(ms)])
        }
        "seatMay" => json!(l::seat_may(f(&a[0]), s(&a[1]))),
        "seatSpanWords" => l::seat_span_words(f(&a[0])).into(),
        "seatWeekLine" => l::seat_week_line(s(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])).into(),
        "seatStandingLine" => l::seat_standing_line(&a[0], a[1].as_u64().unwrap() as usize).into(),
        "seatMineLines" => {
            json!(l::seat_mine_lines(&a[0], o(&a[1]), |k| (k.as_f64() == Some(101.0)).then(|| "Anticlere".to_string())))
        }
        "seatTributeLine" => l::seat_tribute_line(f(&a[0])).into(),
        "tributeRoom" => num(l::tribute_room(f(&a[0]), f(&a[1]))),
        "standingModifier" => {
            let x = f(&a[0]);
            let st = json!(x); // NaN reads as null: neither is in unrest
            json!([num(l::standing_modifier(x)), l::seat_in_unrest(Some(&st)), dfo_seats::fort::revolt_due(x)])
        }
        "seatInUnrest" => json!(l::seat_in_unrest(o(&a[0]))),
        "countWords" => l::count_words(f(&a[0])).into(),
        "siegeMinutes" => on(l::siege_minutes(f(&a[0]), f(&a[1]))),
        "marksText" => l::marks_text(f(&a[0])).into(),
        "chronicleWhen" => l::chronicle_when(f(&a[0]), zero(&a[1])).into(),
        "seatSeasonName" => os(l::seat_season_name(f(&a[0]))),
        "seasonZeroOf" => on(l::season_zero_of(&a[0])),
        "seasonOf" => l::season_of(f(&a[0]), zero(&a[1])).as_ref().map_or(Value::Null, season_json),
        "seasonLine" => {
            let season = o(&a[1]).map(|x| l::Season { n: f(&x["n"]), start: f(&x["start"]), end: f(&x["end"]) });
            os(l::season_line(f(&a[0]), season.as_ref()))
        }
        "pactUntil" => num(l::pact_until(f(&a[0]), zero(&a[1]))),
        "chronicleLine" => os(l::chronicle_line(&a[0], &a[1], zero(&a[2]))),
        "hallOfRecordsChapters" => Value::Array(
            l::hall_of_records_chapters(a[0].as_array().unwrap(), &a[1], zero(&a[2]))
                .into_iter()
                .map(|(heading, lines)| json!({ "heading": heading, "lines": lines }))
                .collect(),
        ),
        "seatGlyphsOf" => json!(l::seat_glyphs_of(a[0].as_array().unwrap())),
        "tierNumbers" => {
            let t = s(&a[0]);
            json!([on(l::claim_threshold(t)), on(l::claim_fee(t)), on(l::siege_side_max(t)), on(l::sellswords_max(t))])
        }
        "titheOk" => json!(l::tithe_ok(s(&a[0]), f(&a[1]))),
        "battleLength" => {
            let (k, t) = (s(&a[0]), s(&a[1]));
            json!([
                num(l::battle_length_ms(k, t)),
                num(l::battle_span_ms(k, t)),
                num(l::pass_window_ends(1000.0, k, t))
            ])
        }
        "edictCost" => num(l::edict_cost(s(&a[0]), s(&a[1]), s(&a[2]))),
        "edictLine" => os(l::edict_line(s(&a[0]), s(&a[1]), s(&a[2]), o(&a[3]))),
        "edictWords" => {
            let e = s(&a[0]);
            json!([
                l::edict_ok(e),
                l::edict_words(e),
                l::edict_for_tier(e, "palace"),
                l::edict_for_tier(e, "crown"),
                l::edict_may_follow(e, Some(e)),
                l::edict_may_follow(e, None)
            ])
        }
        "titheOf" => num(l::tithe_of(f(&a[0]), f(&a[1]))),
        "bailiwickOf" => {
            let seats = a[0].as_array().unwrap();
            l::bailiwick_of(seats, f(&a[1]), pixel(&a[2])).map_or(Value::Null, |x| x["key"].clone())
        }
        "boardTithePct" => num(l::board_tithe_pct(a[0].as_array().unwrap(), f(&a[1]), pixel(&a[2]))),
        "bountySite" => {
            let site = s(&a[0]);
            let p = |x: Option<[f64; 2]>| x.map_or(Value::Null, |[a, b]| json!([num(a), num(b)]));
            json!([p(l::bounty_site_pixel(site)), p(l::bounty_den_pixel(site)), p(l::bounty_claim_pixel(site))])
        }
        "bountyDenId" => os(l::bounty_den_id(s(&a[0]), f(&a[1]), f(&a[2]))),
        "siegeWindow" => json!([l::siege_window_ok(f(&a[0]), f(&a[1])), l::siege_window_text(f(&a[0]), f(&a[1]))]),
        "siegeStartMs" => num(l::siege_start_ms(f(&a[0]), f(&a[1]), f(&a[2]))),
        "signOpen" => json!(l::sign_open(f(&a[0]), f(&a[1]))),
        "sellswordFeeOk" => json!(l::sellsword_fee_ok(f(&a[0]))),
        "sideOf" => json!(l::side_of(o(&a[0]), &a[1])),
        "battleAnnouncement" => os(l::battle_announcement(o(&a[0]), s(&a[1]))),
        "sideLine" => l::side_line(s(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])).into(),
        "whys" => {
            let c = s(&a[0]);
            json!([l::sign_why(c), l::siege_why(c), l::royal_why(c), l::fealty_why(c), l::politics_act_words(c)])
        }
        "passOpens" => num(l::pass_opens(f(&a[0]))),
        "royalTourneyLines" => json!(l::royal_tourney_lines(o(&a[0]))),
        "pactBrokenText" => l::pact_broken_text(&a[0], &a[1]).into(),
        "politicsRows" => Value::Array(
            l::politics_rows(o(&a[0]))
                .into_iter()
                .map(|r| {
                    let mut row = json!({ "text": r.text, "act": r.act, "tag": r.tag });
                    if let Some(alt) = r.alt {
                        row["alt"] = alt.into();
                    }
                    row
                })
                .collect(),
        ),
        "seatWeekName" => l::seat_week_name(a.first()).into(),
        other => panic!("no Rust for {other}"),
    }
}

#[test]
fn seats_law_matches_the_js() {
    check("seat.json", 1100, |n, a| run(n, &a.iter().map(untag).collect::<Vec<_>>()));
}
