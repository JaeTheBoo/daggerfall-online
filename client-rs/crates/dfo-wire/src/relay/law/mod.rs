//! The wire's per-kind laws, ported from the JS one function at a time. Each law takes the JSON the JS function takes
//! and returns what it returns (`null` for a refusal), so `tests/relay_laws.rs` can hold every port to its
//! `fixtures/relay/laws.json` cases by name.

use serde_json::Value;

pub mod core;
pub mod directed;
pub mod events;
pub mod hub;
pub mod peers;
pub mod realms;
pub mod tables;

/// A law: the JS function's argument in, its answer out.
pub type Law = fn(&Value) -> Value;

/// The port of the JS law of this name.
pub fn by_name(name: &str) -> Option<Law> {
    Some(match name {
        "validTradeData" => directed::valid_trade_data,
        "validCastData" => directed::valid_cast_data,
        "validCardData" => directed::valid_card_data,
        "validPageData" => directed::valid_page_data,
        "validDuelData" => directed::valid_duel_data,
        "validDuelRefOut" => directed::valid_duel_ref_out,
        "validWedData" => directed::valid_wed_data,
        "validWildData" => directed::valid_wild_data,
        "wildDirected" => directed::wild_directed,
        "validWildOut" => directed::valid_wild_out,
        "validWildRefOut" => directed::valid_wild_ref_out,
        "validVitIn" => directed::valid_vit_in,
        "validVitOut" => directed::valid_vit_out,
        "validWdunIn" => directed::valid_wdun_in,
        "validWdunOut" => directed::valid_wdun_out,
        "validParkData" => directed::valid_park_data,
        "validParkYeet" => directed::valid_park_yeet,
        "validCaravanData" => directed::valid_caravan_data,
        "validGateIn" => events::valid_gate_in,
        "validGateOut" => events::valid_gate_out,
        "validSiegeIn" => events::valid_siege_in,
        "validSiegeOut" => events::valid_siege_out,
        "validRaidIn" => events::valid_raid_in,
        "validRaidOut" => events::valid_raid_out,
        "validRaidTownsIn" => events::valid_raid_towns_in,
        "validRiteIn" => events::valid_rite_in,
        "validRiteOut" => events::valid_rite_out,
        "validStarIn" => events::valid_star_in,
        "validStarOut" => events::valid_star_out,
        "validSerpentIn" => events::valid_serpent_in,
        "validSerpentOut" => events::valid_serpent_out,
        "validDragonIn" => events::valid_dragon_in,
        "validDragonOut" => events::valid_dragon_out,
        "validOwIn" => events::valid_ow_in,
        "validOwOut" => events::valid_ow_out,
        "validDelveIn" => realms::valid_delve_in,
        "validDelveOut" => realms::valid_delve_out,
        "validKetchIn" => realms::valid_ketch_in,
        "validKetchOut" => realms::valid_ketch_out,
        "validEgIn" => realms::valid_eg_in,
        "validEgOut" => realms::valid_eg_out,
        "validSdIn" => realms::valid_sd_in,
        "validSdOut" => realms::valid_sd_out,
        "validHoldemIn" => tables::valid_holdem_in,
        "validHoldemOut" => tables::valid_holdem_out,
        "validIliacIn" => tables::valid_iliac_in,
        "validIliacOut" => tables::valid_iliac_out,
        "validGambitIn" => tables::valid_gambit_in,
        "validGambitOut" => tables::valid_gambit_out,
        "validArenaIn" => tables::valid_arena_in,
        "readArenaOut" => tables::read_arena_out,
        "validSocialAct" => hub::valid_social_act,
        "validSocialFrame" => hub::valid_social_frame,
        "validPartyPose" => hub::valid_party_pose,
        "validPartyFrame" => hub::valid_party_frame,
        "amapBody" => hub::amap_body,
        "validAmapFrame" => hub::valid_amap_frame,
        "validQuestFrame" => hub::valid_quest_frame,
        "validTravellerMark" => hub::valid_traveller_mark,
        "validTravWords" => hub::valid_trav_words,
        "validTravellerFrame" => hub::valid_traveller_frame,
        "validHomeFrame" => hub::valid_home_frame,
        "validYardFrame" => hub::valid_yard_frame,
        "hubHopOf" => hub::hub_hop_of,
        "validStaffEventIn" => hub::valid_staff_event_in,
        "validStaffEventOut" => hub::valid_staff_event_out,
        "validStaffTeleportIn" => hub::valid_staff_teleport_in,
        "validStaffTeleportOut" => hub::valid_staff_teleport_out,
        "validFollowOut" => hub::valid_follow_out,
        "validRelayCfgIn" => hub::valid_relay_cfg_in,
        "validRelayCfgOut" => hub::valid_relay_cfg_out,
        "validGrantOut" => hub::valid_grant_out,
        "readWatchReceipt" => hub::read_watch_receipt,
        "readMaulProof" => hub::read_maul_proof,
        "gsPassOf" => hub::gs_pass_of,
        "validPose" => core::valid_pose,
        "validLook" => core::valid_look,
        "sanitizeName" => core::sanitize_name,
        "sanitizeChat" => core::sanitize_chat,
        "visibleText" => core::visible_text,
        "nameAllowed" => core::name_allowed,
        "maskText" => core::mask_text,
        "textCaught" => core::text_caught,
        "validChatItems" => peers::valid_chat_items,
        "validRoll" => peers::valid_roll,
        "validLiveEvent" => peers::valid_live_event,
        "mutedUntilOf" => peers::muted_until_of,
        "readBadge" => peers::read_badge,
        "readAura" => peers::read_aura,
        "readArmory" => peers::read_armory,
        "readEffects" => peers::read_effects,
        "readIcon" => peers::read_icon,
        "readRibbon" => peers::read_ribbon,
        "readRenown" => peers::read_renown,
        "readGuildTag" => peers::read_guild_tag,
        "readHouse" => peers::read_house,
        "subOf" => peers::sub_of,
        _ => return None,
    })
}

/// A number as `JSON.stringify` would write it, read back: a whole number is an integer (`-0` is `0`), a fraction
/// a float, and anything not finite `null`. Every law answers numbers through this, so they compare equal to the
/// JS's answer read from JSON.
pub fn num(f: f64) -> Value {
    if !f.is_finite() {
        Value::Null
    } else if f.fract() == 0.0 && (0.0..1.844_674_407_370_955_2e19).contains(&f) {
        Value::from(f as u64) // JSON.stringify writes digits; serde_json reads them back as an integer when one fits
    } else if f.fract() == 0.0 && (-9.223_372_036_854_776e18..0.0).contains(&f) {
        Value::from(f as i64)
    } else {
        Value::from(f)
    }
}

#[cfg(test)]
mod tests {
    use super::num;
    use serde_json::json;

    #[test]
    fn numbers_read_as_the_js_writes_them() {
        assert_eq!(num(1.0), json!(1));
        assert_eq!(num(-0.0), json!(0));
        assert_eq!(num(1.5), json!(1.5));
        assert_eq!(num(f64::NAN), json!(null));
        assert_eq!(
            num(1e17),
            serde_json::from_str::<serde_json::Value>("100000000000000000").unwrap()
        );
    }
}
