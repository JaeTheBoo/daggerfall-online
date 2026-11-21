//! The Stable page's acts online, run on the character's save (dfo-net inbound_acct_stable.rs) each frame, with the
//! Horse Cart and Cargo switch read from the mod settings (holdingsPages.js `on()`, modSetting's `Enabled`).

use dfo_net::ui::inbound_acct_stable::{stable_act, StableIn};

/// `modSetting('horse-cart-and-cargo', 'Enabled') === true`: the stored value, else the mod's default.
pub fn hcc_on(store: &crate::store::Store, online: bool) -> bool {
    let raw = store.get(dfo_realm::settings::mods::STORE_KEY, "").to_string();
    let (mods, _) = dfo_realm::settings::mods::ModStore::load(Some(&raw));
    let page = dfo_realm::settings::mods::Page { online, room_roll: 0 };
    mods.get(dfo_trades::horse::law::HCC_VENDOR, "Enabled", page) == Ok(serde_json::Value::Bool(true))
}

/// The Stable's asks kept by the account book, run on the driver's save; the word goes to the page and the HUD.
pub fn step(o: &mut crate::online::OnlineWorld, at: StableIn) {
    o.world.acct.hcc = at.hcc;
    for ask in std::mem::take(&mut o.world.acct.stable_asked) {
        let Some(save) = o.driver.entity.as_mut() else { continue };
        let (ok, text) = stable_act(&ask.verb, &ask.args, save, at);
        o.world.acct.said.push(text.clone());
        o.world.acct.stable_said = Some((text, ok));
    }
}
