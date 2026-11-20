//! The realm's small laws against the JS: conformance/fixtures/rulesc/net_realm_a.json.

mod common;
mod netkit;

use dfo_rulesc::net::realm::{
    guild_reps as gr, kill_renown as kr, reward_book as rb, site_terms, stock_ask, theft_law as tl,
};
use netkit::{a, b, f, o, st};
use serde_json::{json, Value};

#[test]
fn realm_a() {
    common::check("net_realm_a.json", 5000, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "rewardBookOk" => json!(rb::reward_book_ok(a(args, 0))),
            "rewardBookEmpty" => json!(rb::reward_book_empty(a(args, 0))),
            "rewardBookOf" => rb::reward_book_of(a(args, 0)),
            "storedRewardBook" => rb::stored_reward_book(a(args, 0)),
            "guildRepsOver" => gr::guild_reps_over(a(args, 0), a(args, 1)),
            "allRepsOver" => gr::all_reps_over(a(args, 0), a(args, 1)),
            "heldRepsOver" => gr::held_reps_over(b(args, 0), a(args, 1), a(args, 2)),
            "standingDrift" => gr::standing_drift(a(args, 0), f(args, 1), f(args, 2)).unwrap_or_else(|| o(args, 0)),
            "standingDrifted" => {
                let (mut save, mut held) = (o(args, 1), o(args, 2));
                let moved = gr::standing_drifted(b(args, 0), &mut save, &mut held, f(args, 3));
                json!([moved, save, held])
            }
            "siteTermsOk" => json!(site_terms::site_terms_ok(a(args, 0), a(args, 1))),
            "killRenownOk" => json!(kr::kill_renown_ok(a(args, 0))),
            "killRenownOf" => kr::kill_renown_of(a(args, 0)),
            "killRegionsOk" => json!(kr::kill_regions_ok(a(args, 0), f(args, 1) as usize)),
            "killPartiesOk" => json!(kr::kill_parties_ok(a(args, 0), f(args, 1) as usize)),
            "stockAtOk" => json!(stock_ask::stock_at_ok(a(args, 0))),
            "stockAskOk" => json!(stock_ask::stock_ask_ok(a(args, 0))),
            "theftKindOk" => json!(tl::theft_kind_ok(a(args, 0))),
            "theftFrameOk" => json!(tl::theft_frame_ok(a(args, 0))),
            "theftListOk" => json!(tl::theft_list_ok(st(args, 0), st(args, 1))),
            "readTheftAnswer" => tl::read_theft_answer(a(args, 0)),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
