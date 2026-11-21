//! The Seat tab's remaining reads (src/ui/seatTab.js): seatGuide and seatWords, the standings' bars (targetOf), the
//! holder's orders (holdingNode, windowNode), the crown politics (politicsNode), the Works (seatWorks.js
//! drawSeatWorks), a member's gift (drawSeatGifts) and the Chronicle. Each press line pairs the tab's line with the
//! dfo-net seat line its press routes as.

use dfo_net::ui::social::SeatLine as NetLine;
use dfo_seats::seat_law as law;
use dfo_ui::widgets::{ListPick, NumberField};
use dfo_ui_social::seat::SeatLine;

/// Which typed field a stepper press moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Tithe,
    Edict,
}

/// The seat tab's typed fields: the values held, and a stepper press to apply this read (`step_on`, `dir`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Typed {
    pub tithe: Option<i64>,
    pub edict: Option<String>,
    pub step_on: Option<Field>,
    pub dir: i64,
}
use serde_json::Value;

/// `Number(x).toLocaleString('en-US')` for whole numbers.
fn n(x: f64) -> String {
    let s = format!("{}", x.round().abs() as i64);
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if x < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}
fn tier(seat: &Value) -> &'static str {
    if seat["tier"] == "crown" {
        "crown"
    } else {
        "palace"
    }
}
fn pct(x: f64) -> String {
    format!("{}%", (x * 100.0).round())
}

/// `seatGuide(seat)`: the five steps, `[name, words]`.
pub fn seat_guide(seat: &Value) -> Vec<(String, String)> {
    let t = tier(seat);
    let (need, fee) = (law::claim_threshold(t).unwrap_or(0.0), law::claim_fee(t).unwrap_or(0.0));
    vec![
        ("Pledge".into(), format!("In the Muster, a guild's Officers or Guildmaster pledge it to one seat a region, in up to {} regions. Pledges lock at the Reckoning, Friday 18:00 UTC.", law::SEAT_PLEDGE_REGIONS_MAX)),
        ("Earn".into(), format!("Members {} days in the guild earn influence in the seat's region: walking the town (the Watch), closing Dagon's Breaches, a home in the town, Renown and seat writs. The Guildmaster adds Tribute from the treasury. One account counts for at most {} a week at a seat.", n(law::SEAT_MEMBER_WAIT_S / 86400.0), n(law::ACCOUNT_SEAT_WEEK_CAP))),
        ("Claim".into(), format!("At the Turning, Sunday 18:00 UTC, an unheld Charter goes to the strongest guild with at least {} influence whose treasury can pay {} silver. Two guilds within {} of each other meet in a Tourney for it.", n(need), n(fee), pct(law::CONTESTED_MARGIN))),
        ("Siege".into(), format!("A held Charter is challenged by beating the holder's defense with at least {}: the strongest challenger wins a Right of Siege, fought in the holder's battle window. Sign for your side on this tab.", n(need))),
        ("Hold".into(), "The holder sets the Tithe and an Edict and pays upkeep each week. Keeping the town raises its Standing. At a Standing of 0 the town revolts.".into()),
    ]
}

/// `seatWords(seat)`: every name the tab uses, `[word, meaning]`.
pub fn seat_words(seat: &Value) -> Vec<(String, String)> {
    let t = tier(seat);
    let need = law::claim_threshold(t).unwrap_or(0.0);
    let legacy = if law::SEAT_LEGACY_SHARE == 0.1 { "A tenth".to_string() } else { pct(law::SEAT_LEGACY_SHARE) };
    let w = |a: &str, b: String| (a.to_string(), b);
    vec![
        w("Charter", "The right to rule this town. One player guild holds it at a time.".into()),
        w("Influence", format!("A guild's score at this seat for the week, earned by its members and bought with Tribute. {legacy} carries into the next week (none past a Season's end); the rest is cleared at the Turning.")),
        w("Muster, Reckoning, Turning", "The week's three parts. The Muster, Sunday 18:00 to Friday 18:00 UTC: guilds pledge. The Reckoning, to Sunday 18:00: pledges are locked, influence still counts. The Turning, Sunday 18:00: the week is settled.".into()),
        w("Pledge", "A guild's choice of the one seat it fights for in a region this week. Its members' work counts there: the Watch, a home and seat writs in that seat's town; Dagon's Breaches and Renown anywhere in the region.".into()),
        w("Defence", "The holder's strength here this week: its own influence, raised or cut by the town's Standing, its last siege, how many seats it holds and its liege. A challenger must beat it.".into()),
        w("Right of Siege", format!("Won at the Turning by the strongest challenger past the defense (and at least {} influence): a battle with the holder for the Charter, in the holder's battle window.", n(need))),
        w("Tourney", format!("Two guilds that pass the claim's line within {} of each other fight for an unheld Charter in a Tourney.", pct(law::CONTESTED_MARGIN))),
        w("Standing", format!("How the town feels about its holder, from 0 to 100. A new Charter starts at {}. Under {} the town is in Unrest and challengers earn {} more influence. At 0 it revolts.", n(law::STANDING_START), n(law::STANDING_UNREST), pct(law::UNREST_BONUS))),
        w("Tithe", format!("The holder's cut of each sale at the Notice Boards of its part of the region, set once a week (at most {}% here, more with a Market Hall).", n(law::tithe_cap(t).unwrap_or(0.0)))),
        w("Edict", "A law the holder proclaims for the coming week, such as a Market Day, a Curfew or a Festival. Some raise the town's Standing, some lower it.".into()),
        w("Tribute", format!("Silver the Guildmaster pays from the treasury for influence: 1 for every {} silver, at most a fifth of the guild's influence here a week. The silver is spent.", n(law::TRIBUTE_MARKS_PER_INFLUENCE))),
        w("Sellsword", "A player of neither guild in the battle, hired for a fee by one side's Guildmaster to fight on that side.".into()),
        w("The Works", "The seat's own buildings, such as Walls, a Gatehouse, Watchtowers, Barracks and a Market Hall. The holder builds them with silver and the goods in its stockpile. They stay with the seat when the Charter changes hands, and each drops a grade.".into()),
        w("Fealty and Pacts", "A guild holding a palace in a crown's kingdom can swear fealty to the crown's holder. The vassal pays the crown a share of its Tithe and gains half the crown's reach in its defense, and neither can pledge against the other. A Pact of non-aggression stops two guilds pledging against each other's seats for the rest of a Season.".into()),
        w("Season and Tide", "A Season is a run of weeks, and This week shows which week of it this is. A Tide is the week's change of fortune in a land, such as a Harvest, a Blight or a Plague.".into()),
    ]
}

/// `targetOf`: what a challenger's influence must reach this week.
pub fn target_of(seat: &Value, data: &Value) -> f64 {
    let need = law::claim_threshold(tier(seat)).unwrap_or(0.0);
    data["defence"].as_f64().map_or(need, |d| need.max(d + 1.0))
}

/// standingsNode's bar: a challenger's share of the target (None for the holder, whose influence is its defence).
pub fn bar_share(seat: &Value, data: &Value, row: &Value) -> Option<f64> {
    let holder = &data["holder"]["guild"]["id"];
    if !holder.is_null() && &row["guild"]["id"] == holder {
        return None;
    }
    Some((row["influence"].as_f64().unwrap_or(0.0) / target_of(seat, data)).clamp(0.0, 1.0))
}

fn line(text: String, button: Option<&str>) -> SeatLine {
    SeatLine { text, button: button.map(|b| (b.to_string(), true)), step: None }
}

/// The holder's orders, the politics, the Works and the gift, each line with its press. Drafts the presses read
/// (the Tithe, the Edict) are set to what the line shows.
// CLIENT-DECIDES: the politics are listed with the holder's orders (each line's press needs its own list). The Tithe's
// number box (dfo-ui NumberField, 0..cap) starts at its present value and the Edict's select (dfo-ui ListPick over
// the allowed edicts) at the one proclaimed, else the first; both step on their line.
// shortcut: the battle window's day and hour, the Bounty's set-aside, a gift's counts and the Stores are not offered;
// upgrade the same way (a stepper on the line).
pub fn orders(
    seat: &Value,
    data: &Value,
    forts: Option<&Value>,
    gifts: Option<&Value>,
    draft: &mut serde_json::Map<String, Value>,
    typed: &mut Typed,
) -> Vec<(SeatLine, NetLine)> {
    let mut out = Vec::new();
    let mine = &data["mine"];
    let rank = mine["rank"].as_f64().unwrap_or(f64::NAN);
    let lever = law::SEAT_LEVER_RANKS.contains(&rank);
    // politicsNode
    if mine["politics"].is_object() {
        for r in law::politics_rows(Some(&mine["politics"])) {
            let tag = r.tag.as_str().unwrap_or("").to_string();
            match r.act.filter(|_| lever) {
                Some(act) => {
                    out.push((
                        line(r.text.clone(), law::politics_act_words(act)),
                        NetLine::Politics { act: act.into(), tag: tag.clone() },
                    ));
                    if let Some(alt) = r.alt {
                        out.push((
                            line(String::new(), law::politics_act_words(alt)),
                            NetLine::Politics { act: alt.into(), tag },
                        ));
                    }
                }
                None => out.push((line(r.text, None), NetLine::Window)),
            }
        }
    }
    let holder = &data["holder"]["guild"];
    let ruling = holder.is_object() && mine["guild"] == holder["id"] && lever;
    let h = &data["holding"];
    if h.is_object() && lever {
        let cap = law::seat_tithe_cap(Some(seat));
        if h["titheWeek"] != data["week"] {
            let now = h["tithe"].as_f64().unwrap_or(0.0).clamp(0.0, cap);
            let mut f = NumberField::new(typed.tithe.unwrap_or(now as i64), 0, cap.floor() as i64, 1);
            if typed.step_on == Some(Field::Tithe) {
                f.nudge(typed.dir);
            }
            typed.tithe = Some(f.value);
            draft.insert("tithe".into(), f.value.into());
            let mut l = line(format!("The Tithe: {}% now (at most {}%).", n(now), n(cap)), Some("Set the Tithe"));
            l.step = Some(format!("{}%", f.value));
            out.push((l, NetLine::Tithe));
        } else {
            out.push((line("The Tithe has been set this week.".into(), None), NetLine::Window));
        }
        let t = seat["tier"].as_str().unwrap_or("palace");
        let last = h["edict"].as_str();
        let allowed: Vec<&str> = law::EDICTS
            .iter()
            .map(|e| e.id)
            .filter(|k| law::edict_for_tier(k, t) && law::edict_may_follow(k, last))
            .collect();
        let first = typed.edict.as_deref().or(h["next"].as_str());
        let mut pick = ListPick::new(allowed.iter().map(|s| s.to_string()).collect(), allowed.len().max(1), false);
        pick.selected = first.and_then(|k| allowed.iter().position(|a| *a == k)).unwrap_or(0);
        if typed.step_on == Some(Field::Edict) {
            pick.key(if typed.dir < 0 { "ArrowUp" } else { "ArrowDown" });
        }
        let chosen = allowed.get(pick.selected).copied();
        typed.edict = chosen.map(str::to_string);
        if let Some(c) = chosen {
            draft.insert("edict".into(), c.into());
            let tide = data["tides"]["next"].as_str().unwrap_or("calm");
            let words = law::edict_line(c, t, tide, Some(seat)).unwrap_or_default();
            let mut l = line(words, Some("Proclaim for next week"));
            l.step = law::EDICTS.iter().find(|e| e.id == c).map(|e| e.name.to_string());
            out.push((l, NetLine::Edict));
        }
        if h["next"].is_string() {
            out.push((line(String::new(), Some("Take it back")), NetLine::EdictBack));
        }
    }
    if ruling {
        out.push((line("The battle window.".into(), Some("Set the window")), NetLine::Window));
    }
    // drawSeatWorks
    if let (true, Some(f)) = (holder.is_object(), forts) {
        let works = &f["works"];
        let walls = works["walls"]["tier"].as_f64().unwrap_or(0.0);
        let port = seat["port"].as_bool().unwrap_or(false);
        let st = seat["tier"].as_str();
        for w in dfo_seats::fort::FORT_WORKS.iter() {
            let row = &works[w.id];
            let tier_now = row["tier"].as_f64().unwrap_or(0.0);
            let building = row["building"].as_f64();
            let may = dfo_seats::fort::fort_may_raise(w.id, st, port, walls);
            if tier_now == 0.0 && building.is_none() && !may {
                continue;
            }
            let pairs = |k: &str| -> Vec<(String, f64)> {
                row[k]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|p| Some((p[0].as_str()?.to_string(), p[1].as_f64()?)))
                    .collect()
            };
            let wr = dfo_seats::fort::WorkRow {
                tier: tier_now,
                building,
                stands_at: row["standsAt"].as_f64(),
                needs: pairs("needs"),
                held: pairs("held"),
            };
            let text = dfo_seats::fort::fort_work_line(w.id, &wr, |k, _| k.to_string(), |ms| format!("{ms}"), st);
            let next = tier_now + 1.0;
            let raise = ruling && building.is_none() && next as usize <= dfo_seats::fort::fort_max_tier(w.id) && may;
            match dfo_seats::fort::fort_tier_row(w.id, next).filter(|_| raise) {
                Some(t) => {
                    let b = dfo_ui_marks::seat_works::fort_lever_text(w.name, next as u32, t.marks as i64);
                    out.push((line(text, Some(&b)), NetLine::Works { work: w.id.into(), port }));
                }
                None => out.push((line(text, None), NetLine::Window)),
            }
        }
    }
    // drawSeatGifts: where the guild gives here
    if let Some(g) = gifts.filter(|g| g["place"].is_string() && g["key"] == seat["key"]) {
        let camp = g["place"] == "camp";
        let place = if camp {
            dfo_ui_marks::seat_works::GiftPlace::Camp
        } else {
            dfo_ui_marks::seat_works::GiftPlace::Stockpile
        };
        let rule = dfo_ui_marks::seat_works::gift_rule_line(place);
        let place = if camp {
            dfo_ui_marks::seat_works::GiftPlace::Camp
        } else {
            dfo_ui_marks::seat_works::GiftPlace::Stockpile
        };
        out.push((line(rule.into(), Some(dfo_ui_marks::seat_works::gift_head(place))), NetLine::Gift));
    }
    out
}

/// The Chronicle's lines, newest first (`chronicleLine`).
pub fn chronicle(seat: &Value, data: &Value) -> Vec<String> {
    data["chronicle"].as_array().into_iter().flatten().filter_map(|r| law::chronicle_line(r, seat, None)).collect()
}
