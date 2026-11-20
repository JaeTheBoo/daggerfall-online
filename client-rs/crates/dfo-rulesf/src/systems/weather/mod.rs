//! Ports of `src/systems/weather/`. Nothing here is a rule the client decides or sends:
//! `src/systems/weather/nightFog.js` is the night air's light and fog colour (drawing), and
//! `src/systems/weather/airGround.js` builds the weather's ground samplers over the streamed terrain (bayReader,
//! lawAirGround: the drawing track's terrain); its metresOfUnits is dfo-travel `air`.
