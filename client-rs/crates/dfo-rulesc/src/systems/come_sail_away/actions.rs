//! `src/systems/comeSailAway/comeSailAwayActions.js`: the boat's key actions' names, as the bindings know them.

/// (the JS's key, the binding's action name) for each boat action (`BOAT_ACTIONS`).
pub const BOAT_ACTIONS: [(&str, &str); 11] = [
    ("disembark", "BoatDisembark"),
    ("toggleLight", "BoatToggleLight"),
    ("toggleSail", "BoatToggleSail"),
    ("trimRight", "BoatTrimRight"),
    ("trimLeft", "BoatTrimLeft"),
    ("trimModifier", "BoatTrimModifier"),
    ("timeScaleUp", "BoatTimeScaleUp"),
    ("timeScaleDown", "BoatTimeScaleDown"),
    ("timeScaleReset", "BoatTimeScaleReset"),
    ("sailUp", "BoatSailUp"),
    ("sailDown", "BoatSailDown"),
];
