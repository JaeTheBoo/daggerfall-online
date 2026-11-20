//! What a revenant says and the cards that show it (`src/systems/revenant/revenant.js`, its voice and events): the
//! taunt's moment, its lines (a mute kind's body lines), each moment's card - its kicker, name, rank, the line under
//! the name, its mood and portrait - and the HUD lines.

use serde_json::{json, Value};

use super::feud::{adapt_how, flinch_line, rumor_hint, weak_name, weakness_kind};
use super::js::{self, get, i32_of, int, nonempty, obj, str_of, t, truthy, Arg};
use super::kinds::enemy_display_name;
use super::personality::{beast_body, is_personality, personality_for, personality_label, voice_line, VoiceVars};
use super::record::{cap_first, first_word, rank_numeral, revenant_portrait, revenant_speaks};
use super::unquiet::{
    ambition_of, ambition_rumor, craft_flee_words, omen_words, trail_warm, trail_words, trained_how, trained_words,
    wound_words,
};

pub(crate) fn kind_of(r: Option<&Value>) -> Option<&'static str> {
    int(get(r, "mobileType")).and_then(|t| enemy_display_name(t as i64))
}

/// `KICKERS`: each card's kicker.
pub fn kicker(kind: &str) -> &'static str {
    match kind {
        "taunt" => "Revenant",
        "flee" => "Fleeing",
        "cornered" => "Cornered",
        "escape" => "Escaped",
        "slain" => "Revenant slain",
        "rise" => "A revenant rises",
        "yield" => "Yields",
        "executed" => "Executed",
        "spared" => "Sworn to you",
        "slip" => "Slipped away",
        "arrive" | "kill" | "battle" | "warn" => "Companion",
        "dismiss" => "Sent away",
        "downed" => "Companion down",
        "release" => "Released",
        "weakness" => "Weakness",
        "unbroken" => "Unbroken",
        "laststand" => "Last stand",
        "signature" => "Signature",
        "lair" => "Its lair",
        "festered" => "Grows bolder",
        "felled" => "Felled",
        "routed" => "Routed",
        "deserted" => "Oathbreaker",
        "betrayed" => "Betrayed",
        "stole" => "It took",
        "errand" => "Mission",
        "errand_back" => "Returned",
        "art" => "Art",
        "ascended" => "The Dread",
        "omen" => "An omen",
        "trained" => "Trained",
        _ => "Revenant",
    }
}

/// The words of a card: what it says, its body and its HUD line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub speech: Option<String>,
    pub body: Option<String>,
    pub line: String,
}

/// `revenantEvent(kind, src, { speech, body, line, archive })`: a card.
pub fn revenant_event(kind: &str, src: Option<&Value>, w: &Words, archive: Option<&Value>) -> Value {
    let empty = json!({});
    let r = src.unwrap_or(&empty);
    let kind_name = kind_of(Some(r)).unwrap_or("");
    let tr = nonempty(get(Some(r), "trait")).map(cap_first);
    let sub: Vec<String> = [
        Some(kind_name.to_string()).filter(|s| !s.is_empty()),
        tr,
        truthy(get(Some(r), "elite")).then(|| "Elite".to_string()),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mood = str_of(get(Some(r), "personality")).and_then(personality_label).or_else(|| {
        let has = truthy(get(Some(r), "id")) || !js::nullish(get(Some(r), "mobileType"));
        has.then(|| {
            personality_label(personality_for(
                str_of(get(Some(r), "id")).or_else(|| js::nullish(get(Some(r), "id")).then_some("")),
                i32_of(get(Some(r), "mobileType")),
            ))
        })
        .flatten()
    });
    let name = match get(Some(r), "name").filter(|n| truthy(Some(n))) {
        Some(n) => n.clone(),
        None => json!(kind_name),
    };
    let arch = if js::nullish(archive) { get(Some(r), "archive") } else { archive };
    let opt = |s: &Option<String>| s.as_ref().map_or(Value::Null, |x| json!(x));
    obj(vec![
        ("kind", json!(kind)),
        ("kicker", json!(kicker(kind))),
        ("id", get(Some(r), "id").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)),
        ("name", name),
        ("rank", json!(i32_of(get(Some(r), "rank")))),
        ("sub", json!(sub.join(" · "))),
        ("mood", mood.map_or(Value::Null, |m| json!(m))),
        (
            "portrait",
            revenant_portrait(get(Some(r), "mobileType"), get(Some(r), "gender"), arch).unwrap_or(Value::Null),
        ),
        ("speech", opt(&w.speech)),
        ("body", opt(&w.body)),
        ("line", json!(w.line)),
    ])
}

/// The record's name as its line prints it (`${r.name}`).
fn name_of(r: &Value) -> String {
    js::js_string(get(Some(r), "name"))
}

fn given_of(r: &Value) -> String {
    js::js_string(get(Some(r), "given"))
}

/// `voiceParts(r, event, playerName, rolls, vars)`: what it says at a moment (a mute kind's body instead).
pub fn voice_parts(
    r: &Value,
    event: &str,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    vars: &VoiceVars,
) -> Words {
    let personality = match str_of(get(Some(r), "personality")).filter(|p| is_personality(p)) {
        Some(p) => p.to_string(),
        None => personality_for(str_of(get(Some(r), "id")), i32_of(get(Some(r), "mobileType"))).to_string(),
    };
    if !revenant_speaks(get(Some(r), "mobileType")) {
        let body = beast_body(&personality, event);
        let line = format!("{} {}", name_of(r), js::low_first(&body));
        return Words { speech: None, body: Some(body), line };
    }
    let mut v = vars.clone();
    v.p = first_word(player_name);
    let speech = voice_line(&personality, event, &v, rolls);
    let line = match &speech {
        Some(s) => format!("{}: \"{s}\"", name_of(r)),
        None => name_of(r),
    };
    Words { speech, body: None, line }
}

const TAUNT_DEEDS: [&str; 5] = ["slew", "fled", "felled", "routed", "festered"];

/// `tauntMoment(r)`: the moment its taunt speaks to, and the blanks it fills. `taken_name` names a piece it took.
pub fn taunt_moment(r: &Value, taken_name: &dyn Fn(&Value) -> String) -> (String, VoiceVars) {
    let hist: Vec<Value> =
        get(Some(r), "history").and_then(Value::as_array).cloned().unwrap_or_default().into_iter().rev().collect();
    let deed = |d: &Value| str_of(get(Some(d), "deed")).map(str::to_string);
    let oath = hist.iter().position(|d| deed(d).as_deref() == Some("spared"));
    let since: &[Value] = match oath {
        Some(i) => &hist[..i],
        None => &hist,
    };
    let last = since.iter().find(|d| deed(d).is_some_and(|x| TAUNT_DEEDS.contains(&x.as_str())));
    let left =
        oath.and_then(|_| since.iter().find(|d| matches!(deed(d).as_deref(), Some("deserted") | Some("betrayed"))));
    let none = VoiceVars::default();
    if last.is_none() {
        if let Some(l) = left {
            return (deed(l).unwrap_or_default(), none);
        }
    }
    if let Some(l) = last {
        match deed(l).as_deref() {
            Some("felled") if truthy(get(Some(l), "ally")) => {
                let ally = js::js_string(get(Some(l), "ally"));
                return ("felled_return".into(), VoiceVars { ally: Some(ally), ..none });
            }
            Some("routed") => return ("routed_return".into(), none),
            Some("festered") => return ("festered".into(), none),
            Some("slew") => {
                if let Some(t) = get(Some(r), "took").and_then(Value::as_array).filter(|a| !a.is_empty()) {
                    let item = taken_name(&t[t.len() - 1]);
                    return ("stole".into(), VoiceVars { item: Some(item), ..none });
                }
            }
            _ => {}
        }
    }
    let learned = get(Some(r), "learned").and_then(Value::as_array);
    let how = learned.and_then(|l| l.last()).and_then(Value::as_str).and_then(adapt_how);
    if let Some(h) = how {
        if i32_of(get(Some(r), "returns")) % 2 == 1 {
            return ("learned".into(), VoiceVars { how: Some(h.into()), ..none });
        }
    }
    let last_sf =
        since.iter().find_map(|d| deed(d).filter(|x| x == "slew" || x == "fled")).unwrap_or_else(|| "slew".into());
    let rank = js::to_number(get(Some(r), "rank"));
    let ev = if rank >= 3.0 && i32_of(get(Some(r), "kills")) >= 2 {
        "taunt_risen"
    } else if last_sf == "fled" {
        "taunt_fled"
    } else {
        "taunt_slew"
    };
    (ev.into(), none)
}

/// `revenantTaunt(r, playerName, rolls)`: its taunt's line.
pub fn revenant_taunt(
    r: &Value,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    taken_name: &dyn Fn(&Value) -> String,
) -> String {
    let (ev, vars) = taunt_moment(r, taken_name);
    voice_parts(r, &ev, player_name, rolls, &vars).line
}

/// `revenantTauntEvent(r, playerName, { rolls, archive })`.
pub fn revenant_taunt_event(
    r: &Value,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
    taken_name: &dyn Fn(&Value) -> String,
) -> Value {
    let (ev, vars) = taunt_moment(r, taken_name);
    let w = voice_parts(r, &ev, player_name, rolls, &vars);
    revenant_event(if ev == "stole" { "stole" } else { "taunt" }, Some(r), &w, archive)
}

/// `revenantFleeLine(entity, base, rolls)`: `name`/`mobile_type`/`personality` are the live foe's.
pub fn revenant_flee_line(
    name: &str,
    mobile_type: Option<&Value>,
    personality: &str,
    rolls: &mut dyn FnMut() -> f64,
) -> String {
    if !revenant_speaks(mobile_type) {
        return format!("{name} breaks and runs!");
    }
    let line = voice_line(personality, "flee", &VoiceVars::of("stranger"), rolls);
    format!("{name} breaks and runs! \"{}\"", line.unwrap_or_else(|| "null".into()))
}

/// `liveSource(entity, base, gender)`'s stand-in for a foe with no record: its name, rank, kind, trait, elite and
/// personality as a record.
pub fn live_source(
    name: &str,
    rank: f64,
    mobile_type: Option<&Value>,
    gender: &str,
    champion: Option<&str>,
    elite: bool,
    personality: &str,
) -> Value {
    obj(vec![
        ("id", Value::Null),
        ("name", json!(name)),
        ("rank", js::num(rank)),
        ("mobileType", mobile_type.cloned().unwrap_or(Value::Null)),
        ("gender", json!(gender)),
        ("trait", champion.map_or(Value::Null, |c| json!(c))),
        ("elite", json!(elite)),
        ("personality", json!(personality)),
    ])
}

/// `revenantFleeEvent(entity, base, opts)`: `src` is its record or [`live_source`]; `craft` its flight's craft.
pub fn revenant_flee_event(
    src: &Value,
    craft: Option<&str>,
    player_name: &str,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
) -> Value {
    let p = if truthy(get(Some(src), "id")) { player_name } else { "" };
    let v = voice_parts(src, "flee", Some(p), rolls, &VoiceVars::default());
    let given = match get(Some(src), "given") {
        Some(g) if !g.is_null() => js::js_string(Some(g)),
        _ => name_of(src),
    };
    if let Some(cw) = craft.and_then(|c| craft_flee_words(c, &given)) {
        let line = match &v.speech {
            Some(s) => format!("{cw} \"{s}\""),
            None => cw.clone(),
        };
        return revenant_event("flee", Some(src), &Words { speech: v.speech, body: Some(cw), line }, archive);
    }
    let w = match &v.speech {
        Some(s) => {
            Words { speech: v.speech.clone(), body: None, line: format!("{} breaks and runs! \"{s}\"", name_of(src)) }
        }
        None => Words { speech: None, body: v.body.clone(), line: v.line.clone() },
    };
    revenant_event("flee", Some(src), &w, archive)
}

/// `revenantCorneredEvent(entity, base, opts)`.
pub fn revenant_cornered_event(
    src: &Value,
    player_name: &str,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
) -> Value {
    let p = if truthy(get(Some(src), "id")) { player_name } else { "" };
    let v = voice_parts(src, "cornered", Some(p), rolls, &VoiceVars::default());
    let w = match &v.speech {
        Some(s) => Words {
            speech: v.speech.clone(),
            body: Some("Cornered, it turns to fight.".into()),
            line: format!("{} is cornered and turns to fight! \"{s}\"", name_of(src)),
        },
        None => Words { speech: None, body: v.body.clone(), line: v.line.clone() },
    };
    revenant_event("cornered", Some(src), &w, archive)
}

/// `revenantEscapeLine(r)`.
pub fn revenant_escape_line(r: &Value) -> String {
    t("{given} got away. {name} will remember this.", &[("given", given_of(r).into()), ("name", name_of(r).into())])
}

/// `revenantSlainLine(r)`.
pub fn revenant_slain_line(r: &Value) -> String {
    format!("{} has fallen. Your revenant is no more.", name_of(r))
}

/// `revenantRiseLine(r)`.
pub fn revenant_rise_line(r: &Value) -> String {
    let kind = kind_of(Some(r)).unwrap_or("foe");
    let kills = js::to_number(get(Some(r), "kills"));
    if kills > 1.0 {
        format!("{} has killed you {} times. It grows stronger.", name_of(r), js::num_string(kills))
    } else {
        format!("The {kind} that killed you lives on as {}. It will come for you again.", name_of(r))
    }
}

/// `revenantAscended(r)`: it rose to the Dread on its last deed.
pub fn revenant_ascended(r: &Value) -> bool {
    truthy(get(Some(r), "dread"))
        && get(Some(r), "history")
            .and_then(Value::as_array)
            .and_then(|h| h.last())
            .and_then(|d| str_of(get(Some(d), "deed")))
            == Some("ascended")
}

/// `revenantEscapeTail(r)`: the wound it bears (`new_wound`, the one its last flight left) and its trail.
pub fn revenant_escape_tail(r: &Value, new_wound: Option<&str>, now: f64) -> String {
    let marked = wound_words(new_wound)
        .map(|w| format!(" {}", t("It bears the wound you left: {wound}.", &[("wound", w.name.into())])))
        .unwrap_or_default();
    let last_fled = get(Some(r), "history")
        .and_then(Value::as_array)
        .and_then(|h| h.last())
        .and_then(|d| str_of(get(Some(d), "deed")))
        == Some("fled");
    let trail = if last_fled && trail_warm(Some(r), now) && truthy(get(Some(r), "lair")) {
        format!(" {}", trail_words(&js::js_string(get(get(Some(r), "lair"), "name"))))
    } else {
        String::new()
    };
    format!("{marked}{trail}")
}

/// `revenantEscapeEvent(r, playerName, opts)`.
pub fn revenant_escape_event(
    r: &Value,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
    new_wound: Option<&str>,
    now: f64,
) -> Value {
    let speech = voice_parts(r, "escape", player_name, rolls, &VoiceVars::default()).speech;
    if revenant_ascended(r) {
        let lair = match get(get(Some(r), "lair"), "name") {
            Some(n) if !n.is_null() => js::js_string(Some(n)),
            _ => String::new(),
        };
        let body = t(
            "{given} will run no more. It is the Dread now, and waits for you in {lair}.",
            &[("given", given_of(r).into()), ("lair", lair.into())],
        );
        return revenant_event("ascended", Some(r), &Words { speech, body: Some(body.clone()), line: body }, archive);
    }
    let tail = revenant_escape_tail(r, new_wound, now);
    let rank = js::to_number(get(Some(r), "rank"));
    let head = if rank > 1.0 {
        t(
            "Got away and rose to rank {rank}. It will remember this.",
            &[("rank", rank_numeral(i32_of(get(Some(r), "rank"))).into())],
        )
    } else {
        "Got away. It will remember this.".into()
    };
    revenant_event(
        "escape",
        Some(r),
        &Words { speech, body: Some(format!("{head}{tail}")), line: format!("{}{tail}", revenant_escape_line(r)) },
        archive,
    )
}

/// `revenantWeaknessEvent(r, { found, archive })`.
pub fn revenant_weakness_event(r: &Value, found: bool, archive: Option<&Value>) -> Value {
    let weak = str_of(get(Some(r), "weak"));
    let name = weak.and_then(weak_name).unwrap_or("Something");
    let body = if found {
        format!("Its weakness laid bare: {name}.")
    } else {
        weak.and_then(flinch_line).unwrap_or("It shies from something.").to_string()
    };
    revenant_event(
        "weakness",
        Some(r),
        &Words { speech: None, body: Some(body.clone()), line: format!("{}: {body}", name_of(r)) },
        archive,
    )
}

/// `revenantUnbrokenEvent(r, playerName, opts)`.
pub fn revenant_unbroken_event(
    r: &Value,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
    new_wound: Option<&str>,
    now: f64,
) -> Value {
    if revenant_ascended(r) {
        return revenant_escape_event(r, player_name, rolls, archive, new_wound, now);
    }
    let tail = revenant_escape_tail(r, new_wound, now);
    let body = format!("{}{tail}", t("{given} staggers into the smoke, unbroken.", &[("given", given_of(r).into())]));
    let speech = voice_parts(r, "escape", player_name, rolls, &VoiceVars::default()).speech;
    revenant_event("unbroken", Some(r), &Words { speech, body: Some(body.clone()), line: body }, archive)
}

/// `revenantSignatureEvent(r, noun, opts)`.
pub fn revenant_signature_event(
    r: &Value,
    noun: Option<&str>,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
) -> Value {
    let body = format!("{} readies {}!", given_of(r), noun.unwrap_or("its signature"));
    let vars = VoiceVars { mv: noun.map(str::to_string), ..Default::default() };
    let v = voice_parts(r, "signature", player_name, rolls, &vars);
    let line = match &v.speech {
        Some(s) => format!("{body} \"{s}\""),
        None => body.clone(),
    };
    revenant_event("signature", Some(r), &Words { speech: v.speech, body: Some(body), line }, archive)
}

/// `revenantMomentEvent(kind, r, playerName, { body, line, rolls, archive, as })`.
#[allow(clippy::too_many_arguments)]
pub fn revenant_moment_event(
    kind: &str,
    r: &Value,
    player_name: Option<&str>,
    body: Option<&str>,
    line: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
    as_kind: Option<&str>,
) -> Value {
    let v = voice_parts(r, kind, player_name, rolls, &VoiceVars::default());
    let join = |a: Option<&str>, b: Option<&str>| {
        [a, b].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    };
    let b = if v.speech.is_some() { body.map(str::to_string) } else { Some(join(v.body.as_deref(), body)) };
    let l = line.map_or_else(|| join(Some(&v.line), body), str::to_string);
    revenant_event(as_kind.unwrap_or(kind), Some(r), &Words { speech: v.speech, body: b, line: l }, archive)
}

/// `revenantSlainEvent(r, playerName, opts)`.
pub fn revenant_slain_event(
    r: &Value,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
) -> Value {
    let speech = voice_parts(r, "slain", player_name, rolls, &VoiceVars::default()).speech;
    revenant_event(
        "slain",
        Some(r),
        &Words { speech, body: Some("Has fallen. Your revenant is no more.".into()), line: revenant_slain_line(r) },
        archive,
    )
}

/// `revenantRiseEvent(r, playerName, opts)`.
pub fn revenant_rise_event(r: &Value, player_name: Option<&str>, rolls: &mut dyn FnMut() -> f64) -> Value {
    let kind = kind_of(Some(r)).unwrap_or("foe");
    let kills = js::to_number(get(Some(r), "kills"));
    let speech = voice_parts(r, "rise", player_name, rolls, &VoiceVars::default()).speech;
    let body = if kills > 1.0 {
        format!("Has killed you {} times. It grows stronger.", js::num_string(kills))
    } else {
        format!("The {kind} that killed you lives on. It will come for you again.")
    };
    revenant_event("rise", Some(r), &Words { speech, body: Some(body), line: revenant_rise_line(r) }, None)
}

fn rank_clause(r: &Value) -> String {
    if js::to_number(get(Some(r), "rank")) > 1.0 {
        format!("It is rank {} now, and", rank_numeral(i32_of(get(Some(r), "rank"))))
    } else {
        "It".into()
    }
}

/// `revenantFelledEvent(r, ally, opts)`.
pub fn revenant_felled_event(r: &Value, ally: Option<&Value>, archive: Option<&Value>) -> Value {
    let who = super::record::ally_name(ally).unwrap_or_else(|| "your companion".into());
    let body = format!("{} felled {who}. {} will remember this.", given_of(r), rank_clause(r));
    revenant_event(
        "felled",
        Some(r),
        &Words { speech: None, body: Some(body), line: format!("{} felled {who}.", name_of(r)) },
        archive,
    )
}

/// `revenantRoutedEvent(r, opts)`.
pub fn revenant_routed_event(r: &Value, archive: Option<&Value>) -> Value {
    let body = format!("You ran from {}. {} will remember this.", given_of(r), rank_clause(r));
    revenant_event(
        "routed",
        Some(r),
        &Words { speech: None, body: Some(body), line: format!("You ran from {}. It will remember this.", name_of(r)) },
        archive,
    )
}

/// `revenantLastStandEvent(r, playerName, opts)`.
pub fn revenant_last_stand_event(
    r: &Value,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
) -> Value {
    let body = format!("{} rises again for its last stand.", given_of(r));
    let speech = voice_parts(r, "laststand", player_name, rolls, &VoiceVars::default()).speech;
    revenant_event("laststand", Some(r), &Words { speech, body: Some(body.clone()), line: body }, archive)
}

/// `revenantBetrayEvent(r, opts)`.
pub fn revenant_betray_event(
    r: &Value,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
) -> Value {
    let body = format!("{} turns on you!", given_of(r));
    let speech = voice_parts(r, "betrayed", player_name, rolls, &VoiceVars::default()).speech;
    revenant_event(
        "betrayed",
        Some(r),
        &Words { speech, body: Some(body), line: format!("{} turns on you!", name_of(r)) },
        archive,
    )
}

/// `revenantDesertEvent(r, opts)`: `kept` names the pieces it kept, `back` how many it left (the desertion's words).
pub fn revenant_desert_event(
    r: &Value,
    kept: &[String],
    back: usize,
    player_name: Option<&str>,
    rolls: &mut dyn FnMut() -> f64,
    archive: Option<&Value>,
) -> Value {
    let kept_s = match kept {
        [] => String::new(),
        [one] => format!(" It kept your {one}."),
        [most @ .., last] => format!(" It kept your {} and {last}.", most.join(", ")),
    };
    let back_s = if back > 0 { " It left the rest of its pack to you." } else { "" };
    let body = format!("{} broke its oath and left you.{kept_s}{back_s}", given_of(r));
    let speech = voice_parts(r, "deserted", player_name, rolls, &VoiceVars::default()).speech;
    revenant_event(
        "deserted",
        Some(r),
        &Words { speech, body: Some(body.clone()), line: format!("{}: {body}", name_of(r)) },
        archive,
    )
}

/// `revenantFesterEvent(r, opts)`.
pub fn revenant_fester_event(r: &Value, archive: Option<&Value>) -> Value {
    let body = if ambition_of(str_of(get(Some(r), "personality"))) == "mastery" {
        t("{given} grows bolder. It has been training.", &[("given", given_of(r).into())])
    } else {
        format!("{} grows bolder. It has waited too long.", given_of(r))
    };
    revenant_event("festered", Some(r), &Words { speech: None, body: Some(body.clone()), line: body }, archive)
}

/// `revenantTrainedEvent(r, opts)`.
pub fn revenant_trained_event(r: &Value, archive: Option<&Value>) -> Option<Value> {
    let last = get(Some(r), "learned").and_then(Value::as_array).and_then(|l| l.last()).and_then(Value::as_str);
    let how = trained_how(last)?;
    let body = trained_words(&given_of(r), how);
    Some(revenant_event("trained", Some(r), &Words { speech: None, body: Some(body.clone()), line: body }, archive))
}

/// `revenantOmenEvent(r, opts)`.
pub fn revenant_omen_event(r: &Value, archive: Option<&Value>) -> Value {
    let body = omen_words(ambition_of(str_of(get(Some(r), "personality"))), &given_of(r));
    revenant_event("omen", Some(r), &Words { speech: None, body: Some(body.clone()), line: body }, archive)
}

/// `revenantWakeEvent(r, opts)`.
pub fn revenant_wake_event(r: &Value, archive: Option<&Value>) -> Value {
    let body = format!("You wake to {} standing over you.", given_of(r));
    revenant_event("lair", Some(r), &Words { speech: None, body: Some(body.clone()), line: body }, archive)
}

/// `revenantWarnEvent(r, playerName, opts)`: a devoted one's warning.
pub fn revenant_warn_event(r: &Value, player_name: Option<&str>, rolls: &mut dyn FnMut() -> f64) -> Value {
    let p = cap_first(&first_word(player_name));
    let v = voice_parts(r, "devoted_warn", Some(&p), rolls, &VoiceVars::default());
    revenant_event("warn", Some(r), &v, None)
}

/// `revenantRumor`'s words for a revenant near `here` (`dx`, `dy` its lair's offset), the weakness part chosen by
/// `weak_roll` (`None` for no weakness told; `Some(named)` told, named or hinted). `distance_word` and
/// `compass_word` are the bounty board's.
pub fn rumor_words(r: &Value, dx: f64, dy: f64, weak: Option<bool>) -> String {
    let lair = get(Some(r), "lair");
    let lair_name = js::js_string(get(lair, "name"));
    let d = dx.abs().max(dy.abs());
    let kind = kind_of(Some(r)).unwrap_or("creature").to_lowercase();
    let scarred = get(Some(r), "scars").and_then(Value::as_array).is_some_and(|s| !s.is_empty());
    let what = if scarred {
        format!("a scarred {kind}")
    } else {
        let an = kind.starts_with(['a', 'e', 'i', 'o', 'u']);
        format!("{} {kind}", if an { "an" } else { "a" })
    };
    let where_ = if d == 0.0 {
        format!("in {lair_name}, close by")
    } else {
        format!("near {lair_name}, {} to the {}", distance_word(d), compass_word(dx, dy))
    };
    let mut words = if truthy(get(Some(r), "dread")) {
        t(
            "They say {name} has gone to ground in {lair}, and that nobody who goes in comes out.",
            &[("name", name_of(r).into()), ("lair", lair_name.clone().into())],
        )
    } else {
        format!(
            "They say {what} called {} has been seen {where_}. {}",
            name_of(r),
            ambition_rumor(ambition_of(str_of(get(Some(r), "personality"))))
        )
        .trim_matches(crate::decor::val::is_js_space)
        .to_string()
    };
    if let Some(named) = weak {
        let w = str_of(get(Some(r), "weak")).unwrap_or("");
        if named {
            let n = weak_name(w).map_or_else(|| js::js_string(get(Some(r), "weak")), str::to_string);
            words += &format!(" Folk say it can't abide {}.", n.to_lowercase());
        } else {
            let h = weakness_kind(w).and_then(rumor_hint).unwrap_or("something hurts it more than the rest");
            words += &format!(" Folk say {h}.");
        }
    }
    words
}

/// The bounty board's `distanceWord(d)` (`src/systems/bounty/bountyBoard.js`).
pub fn distance_word(d: f64) -> &'static str {
    if d <= 3.0 {
        "a short walk"
    } else if d <= 5.0 {
        "half a day's walk"
    } else if d <= 7.0 {
        "a long walk"
    } else {
        "a day's ride"
    }
}

/// The bounty board's `compassWord(dx, dy)`.
pub fn compass_word(dx: f64, dy: f64) -> &'static str {
    if dx == 0.0 && dy == 0.0 {
        return "nearby";
    }
    let a = (dfo_motor::jsmath::atan2(-dy, dx) * 180.0) / std::f64::consts::PI;
    let words = ["east", "north-east", "north", "north-west", "west", "south-west", "south", "south-east"];
    let i = (js::round(a / 45.0) % 8.0 + 8.0) % 8.0;
    // a NaN offset reads past the table, and the JS template prints `undefined`
    if i.is_nan() {
        return "undefined";
    }
    words[i as usize]
}

/// `revenantHuntEntries`' one entry: the hunt's quest log page for a revenant whose lair is known.
pub fn hunt_entry(r: &Value, here_px: Option<f64>, here_py: Option<f64>, now: f64, hunt_prefix: &str) -> Value {
    let lair = get(Some(r), "lair");
    let dx = here_px.map_or(0.0, |x| js::to_number(get(lair, "px")) - x);
    let dy = here_py.map_or(0.0, |y| js::to_number(get(lair, "py")) - y);
    let way = if dx != 0.0 || dy != 0.0 {
        format!(", {} to the {}", distance_word(dx.abs().max(dy.abs())), compass_word(dx, dy))
    } else {
        String::new()
    };
    let kind = kind_of(Some(r)).unwrap_or("Revenant");
    let mut lines = vec![
        format!("{kind}, rank {}.", rank_numeral(i32_of(get(Some(r), "rank")))),
        format!("Its lair: {}{way}, marked on your map with a red circle.", js::js_string(get(lair, "name"))),
        if truthy(get(Some(r), "dread")) {
            "The Dread will not come to you again. Go to it.".into()
        } else {
            "Find it there before it finds you.".into()
        },
    ];
    if trail_warm(Some(r), now) {
        lines.push(t(
            "Weakened, it went to ground here to recover. It will be whole again in {hours, plural, one {# hour} other {# hours}}.",
            &[("hours", Arg::N(super::unquiet::trail_hours(Some(r), now)))],
        ));
    }
    let msg: Vec<Value> = lines.into_iter().map(|text| json!({ "formatting": "text", "text": text })).collect();
    obj(vec![
        ("id", json!(format!("{hunt_prefix}{}", js::js_string(get(Some(r), "id"))))),
        ("name", json!(format!("Hunt: {}", name_of(r)))),
        ("questName", json!("HUNT")),
        ("hunt", json!(true)),
        ("clockSeconds", Value::Null),
        ("messages", json!([msg])),
    ])
}

/// `revenantMapMarks`' one mark: a red ring on its lair.
pub fn map_mark(r: &Value) -> Value {
    let lair = get(Some(r), "lair");
    let label = match get(Some(r), "given") {
        Some(g) if !g.is_null() => g.clone(),
        _ => get(Some(r), "name").cloned().unwrap_or(Value::Null),
    };
    obj(vec![
        ("cx", js::num(js::to_number(get(lair, "px")) + 0.5)),
        ("cy", js::num(js::to_number(get(lair, "py")) + 0.5)),
        ("r", js::num(super::feud::LAIR_RING_R)),
        ("label", label),
        ("id", get(Some(r), "id").cloned().unwrap_or(Value::Null)),
    ])
}

/// `tookHomeLine(r, item)`: a piece it could not keep, back in the pack. `item_name` is `takenName(item)`.
pub fn took_home_line(r: Option<&Value>, item_name: &str) -> String {
    let name = match get(r, "name") {
        Some(n) if !n.is_null() => js::js_string(Some(n)),
        _ => String::new(),
    };
    t(
        "{name} could not keep your {item}. It is back in your pack.",
        &[("name", name.into()), ("item", item_name.into())],
    )
}
