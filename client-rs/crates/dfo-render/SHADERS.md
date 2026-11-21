# GLSL programs in src/ and their WGSL ports

Every GLSL program the JS client compiles (85 files hold `#version 300 es`), one row a vertex and fragment pair.
A file that builds another file's shaders lists them too, so a few programs show twice. `Ported` names the WGSL
file in `src/shaders/`. Each WGSL file's header names its JS program and what it leaves out.

`frame.wgsl` holds the uniforms the world programs share. `fog.wgsl` ports `src/render/fogGlsl.js` FOG_GLSL (the
linear, exp and exp2 fog); the focus, the haze and the Deep Waters fog are not ported yet.

`sun_shadow.wgsl` ports `src/render/shadowPass.js` SHADOW_GLSL's sun half (the three cascades, the four-tap kernel, the
handover band); the world and flat programs read it at group 3 while `Renderer::set_sun_shadows` is on.

Two chunks wait for the terrain and Enhanced Lighting programs that include them. `wet.wgsl` ports
`src/render/wetGlsl.js` (the wet ground, puddles and ripples; `wet.rs` fills its dials). `ecotone.wgsl` ports
`src/render/ecotoneGlsl.js` (the biome blend; `ecotone.rs` fills its dials and bindings). The classic look's
rewrite (`classic_shadow_lane.rs`) works on WGSL text. The coast and bed chunks (`src/render/groundEdgeGlsl.js`, `src/render/waterBedGlsl.js`) are built in dfo-terrain
`edge_wgsl.rs` from that crate's own tables; `dfo-terrain/tests/portd_edge_wgsl.rs` validates them after `road_edge.wgsl`. Each has no pipeline yet, so `tests/portb_shaders.rs`
parses and validates it with naga.

Every world texture carries a mip chain (made on the CPU as GL's generateMipmap makes it) and is sampled
NEAREST_MIPMAP_NEAREST, as renderer.js uploads TEXTURE.nnn art. The dungeon's light model (`lights.rs`) and the
classic sky's panorama picks (`sky.rs`) are data for these programs, not programs of their own.

The frame's effects (`fx.rs`) add three: `precip.wgsl`, `kill_fx.wgsl` (built twice, its blended and its added
layer) and `screen.wgsl`. The world's extra passes add three more: `flag_cloth.wgsl` (the ship flags, opaque),
`far_ring.wgsl` (the skyline's landmarks at the far plane, before the sky) and `aura_ring.wgsl` (the ground auras,
added after the flats). The spell missiles and their impacts are classic flats and draw with `billboard.wgsl`.

Left out of the ported programs, for later work:

- world (VS + FS): the cloud shadow, the real windows and window light, the third light, the
  automap modes and slice, the mesh alpha, the Deep Waters fog.
- flats (BB_VS + BB_FS): the wind sway, the felled tree's tip, the lamp facing, the
  low-poly trees, the dissolve, the vein cracks, the batch tint and dye, the cloud shadow,
  the window light, the Deep Waters fog.
- sky (SKY_VS + SKY_FS): the dread and brass grades and the jungle haze. The classic sky draws no sun or moon of
  its own (the day frames have the sun painted in).
- water (WATER_SURFACE_VS + waterSurfaceFs, the classic lane's arm): the frame copy and refraction, the ripple
  field, the aurora, the cloud and sun shadows, the coast's wander, the snow over puddles, the far ring's sea haze,
  the jungle haze, the Deep Waters fog. The classic flat water (WATER_VS + WATER_FS) is not ported.
- banner (BANNER_VS + BANNER_FS): the Deep Waters fog, the jungle haze and the travel focus. Its picture samples
  through the texture store (nearest, mipped), not the JS's premultiplied linear canvas.
- precip (PRECIP_VS + PRECIP_FS): nothing of the classic lane. One departure: a drop under a pixel across is drawn a
  pixel across at its coverage's alpha, as the JS's multisampled canvas shows it. The enhanced lane (LAB_WX, PIXEL_SNOW)
  is not ported.
- kill fx (KILL_FX_VS + KILL_FX_FS): the travel focus and the jungle haze in the fog.
- screen (screenQuad): the rotation and the soft-alpha arm; the weapon's glow outline (GLOW_SPRITE) is its own row.

| File | Program (JS constants or builder) | Draws | Ported |
|---|---|---|---|
| src/render/airPass.js | QUAD_VS + AO_FS | screen-space ambient occlusion | no |
| src/render/airPass.js | QUAD_VS + BOX_FS | box blur of the AO image | no |
| src/render/airPass.js | QUAD_VS + GAUSS_FS | gaussian blur of glow/halo image | no |
| src/render/airPass.js | QUAD_VS + SHAFT_FS | light shafts and cloud-sky haze | no |
| src/render/airPass.js | renderer VS (mesh) + EMIT_MESH_FS | emissive mesh pixels into the glow image | no |
| src/render/airPass.js | renderer BB_VS + EMIT_BB_FS | emissive billboard pixels into the glow image | no |
| src/render/airPass.js | GLARE_VS + GLARE_FS | lantern glare quads at visible flames | no |
| src/render/airPass.js | QUAD_VS + LUM_FS | frame log luminance for eye adaptation | no |
| src/render/airPass.js | QUAD_VS + ADAPT_FS | one eye-adaptation step (1x1 state) | no |
| src/render/airPass.js | QUAD_VS + brightFs(glow) | bloom bright-pass downsample (two variants) | no |
| src/render/airPass.js | QUAD_VS + resolveFs(glow, shafts) | final air resolve onto the frame (four variants) | no |
| src/render/airPass.js | QUAD_VS + VOLBLUR_FS | depth-aware blur of volumetric light | no |
| src/render/airPass.js | QUAD_VS + PUDDLE_PASS_FS / PUDDLE_BLEND_FS | puddle reflection proxy and its blend (FS from puddleProxyGlsl.js) | no |
| src/render/airPass.js | QUAD_VS + volFs(glsl, maxLights, linear) | volumetric point-light glow in the air | no |
| src/render/airPass.js | QUAD_VS + volToneFs(glsl) | tonemap of the linear volumetric glow | no |
| src/render/ambientLifePass.js | VS + FS (AMBIENT_LIFE_PROGRAMS) | birds, bats, butterflies, runners, instanced | no |
| src/render/armoryPass.js | ARMORY_VS + ARMORY_FS via armoryPrograms(piece) (ARMORY_PROGRAMS) | aura armory pieces worn on the body, one program per piece | **yes**: `armory.wgsl`, one pipeline per piece (the Insignia Armlet without a guild crest, in its default colours) |
| src/render/auraPreview.js | VS + FS | shop aura preview stage: floor and stand-in figure | no |
| src/render/auraRing.js | AURA_VS + AURA_FS via auraPrograms(kind) (AURA_PROGRAMS) | ground auras, cloaks, wings; one program per aura look | **yes**: `aura_ring.wgsl` (Dagon's Fire's ground and flame only; the other looks, the cloaks and wings not) |
| src/render/auroraPass.js | VS + AURORA_FS | aurora curtains over the enhanced sky | no |
| src/render/auroraPass.js | VS + AURORA_ADD_FS | aurora curtains, additive variant | no |
| src/render/auroraPass.js | VS + AURORA_DOME_FS | aurora dome map for water reflections | no |
| src/render/bannerPass.js | BANNER_VS + BANNER_FS (BANNER_PROGRAMS) | guild banners, swaying cloth quads | **yes**: `banner.wgsl` (no Deep Waters fog, jungle haze or focus; nearest mips) |
| src/render/characterStage.js | MESH_VS + MESH_FS | profile character stage: lit mesh, burn dissolve | no |
| src/render/characterStage.js | PIC_VS + PIC_FS | profile stage: Morrowind picture or sprite card | no |
| src/render/cloudNoise.js | NOISE_VS + SHAPE_FS | volumetric cloud shape noise texture (GPU) | no |
| src/render/cloudNoise.js | NOISE_VS + DETAIL_FS | volumetric cloud detail noise texture | no |
| src/render/cloudNoise.js | NOISE_VS + SLICE_FS | slice view of the cloud noise | no |
| src/render/comeSailAwayRender.js | WAVE_VS + WAVE_FS (CSA_WAVE_PROGRAMS) | Come Sail Away wave mesh | no |
| src/render/comeSailAwayRender.js | PART_VS + PART_CUT_FS | Come Sail Away particles, cutout | no |
| src/render/comeSailAwayRender.js | PART_VS + PART_PREMUL_FS | Come Sail Away particles, premultiplied | no |
| src/render/comeSailAwayRender.js | CUBE_VS + CUBE_FS | Come Sail Away cube particles | no |
| src/render/courtCrystals.js | CRYSTAL_VS + CRYSTAL_FS | Oblivion crystal clusters in the boss court | no |
| src/render/courtCrystals.js | CRYSTAL_GLOW_VS + CRYSTAL_GLOW_FS | glow around the court crystals | no |
| src/render/deadlands.js | DEAD_SKY_VS + DEAD_SKY_FS | Deadlands sky around the Burning Court | no |
| src/render/deadlands.js | DEAD_SEA_VS + DEAD_SEA_FS | Deadlands lava sea | no |
| src/render/deadlands.js | DEAD_LIFE_VS + DEAD_LIFE_FS | Deadlands embers and ash in the air | no |
| src/render/deepWatersRender.js | FLOOR_VS + FLOOR_FS | Deep Waters seafloor | no |
| src/render/deepWatersRender.js | SURFACE_VS + TOP_FS | Deep Waters sea surface, top | no |
| src/render/deepWatersRender.js | SURFACE_VS + TOP_FAR_FS | Deep Waters sea surface top, far plane | no |
| src/render/deepWatersRender.js | SURFACE_VS + UNDERSIDE_FS | Deep Waters sea surface seen from below | no |
| src/render/deepWatersRender.js | SKY_FOG_VS + SKY_FOG_FS | Deep Waters distance fog over the sky | no |
| src/render/deepWatersRender.js | DECOR_VS + DECOR_FS | Deep Waters underwater decorations | no |
| src/render/deepWatersRender.js | SKY_FOG_VS + UNDER_LOOK_FS | underwater water body and light shafts | no |
| src/render/depthPrepass.js | mesh VS + DEPTH_FIRST_FS (depthFirstPrograms) | dungeon level depth prepass | no |
| src/render/dragon/dragonTelegraph.js | DRAGON_TELEGRAPH_VS + TELEGRAPH_FS (DRAGON_TELEGRAPH_PROGRAMS) | dragon attack telegraphs draped on terrain heights | no |
| src/render/dryFall.js | ASH_VS + ASH_FS (ASH_PROGRAMS) | ash flakes, embers and sand wisps falling | no |
| src/render/duelWall.js | DUEL_WALL_VS + DUEL_WALL_FS (DUEL_WALL_PROGRAMS) | holographic duel ring wall | no |
| src/render/dynamicSkiesRenderer.js | VS + FS (DYNAMIC_SKIES_PROGRAMS) | Dynamic Skies procedural skybox with scattering and moons | no |
| src/render/effectStage.js | CARD_VS + CARD_FS | storefront stage: kill effect and portal cards | no |
| src/render/eliteGates/egLightPass.js | EG_LIGHT_VS + EG_LIGHT_FS (EG_LIGHT_PROGRAMS) | Spire light beams and beacons | no |
| src/render/eliteGates/egLinePass.js | EG_LINE_VS + EG_LINE_FS (EG_LINE_PROGRAMS) | Spire edge lines, rail tracks, gust streamers | no |
| src/render/eliteGates/egMistPass.js | EG_MIST_VS + EG_MIST_FS (EG_MIST_PROGRAMS) | Mist Stair surge mist sheet | no |
| src/render/eliteGates/egMotes.js | EG_MOTES_VS + EG_MOTES_FS (EG_MOTES_PROGRAMS) | Spire air motes per band | no |
| src/render/eliteGates/egSkyMap.js | EG_SKY_PAINT_VS + EG_SKY_PAINT_FS[b] (deadlandsFs, soulCairnFs, evergloamFs, wellheadFs) | paints each Spire band's octahedral sky map | no |
| src/render/eliteGates/egSkyPass.js | EG_SKY_VS + EG_SKY_FS (EG_SKY_PROGRAMS) | Spire band sky void from the sky map | no |
| src/render/eliteGates/egStairPass.js | EG_STAIR_VS + EG_STAIR_FS | Spire stair on the gate veil | no |
| src/render/eliteGates/egStairPass.js | EG_UNDERSIDE_VS + EG_UNDERSIDE_FS | underside of the Spire stair on the veil | no |
| src/render/enhancedLighting.js | EL_MESH_FS (FS only, paired with VS in renderer.js) | lit world meshes, Enhanced Lighting lane | no |
| src/render/enhancedLighting.js | EL_BB_FS (FS only, paired with bbVertexShader in renderer.js) | lit billboard flats, Enhanced Lighting lane | no |
| src/render/enhancedLighting.js | EL_DECAL_FS (FS only, paired with DECAL_VS in renderer.js) | blood decals, Enhanced Lighting lane | no |
| src/render/enhancedLighting.js | EL_TERRAIN_FS (FS only, paired with TERRAIN_VS in renderer.js) | lit terrain, Enhanced Lighting lane | no |
| src/render/enhancedLighting.js | EL_CHAR_FS (FS only, paired with CHAR_SKIN_VS via skinFaceFs in renderer.js) | lit Morrowind character bodies, lane | no |
| src/render/enhancedLighting.js | EL_FAR_RING_FS (FS only, paired in farRing.js) | far province ring, lane lighting | no |
| src/render/enhancedSky.js | VS + FS (ENHANCED_SKY_PROGRAMS) | enhanced procedural sky | no |
| src/render/farRing.js | VS + FS / lane.farRingFs (farRingPrograms) | far province mountains ring beyond the grid | **yes**: `far_ring.wgsl` (the skyline's landmarks only; the relief, sea, canopy and mid ring not) |
| src/render/farTrees.js | VS + FS / TREES_LANE_FS (farTreesPrograms, treesFsFor) | far tree billboard band beyond the grid | no |
| src/render/foeTelegraph.js | VS + FS (FOE_TELEGRAPH_PROGRAMS) | foe attack telegraph on the ground | no |
| src/render/gate/gateFx.js | FX_SPARK_VS + FX_SPARK_FS | gate boss blow-landing sparks | no |
| src/render/gate/gateFx.js | FX_METEOR_VS + FX_METEOR_FS | gate boss meteor falls | no |
| src/render/gate/gatePass.js | MEMBRANE_DRAW_VS + MEMBRANE_DRAW_FS (GATE_PASS_PROGRAMS; base MEMBRANE_VS/FS) | Oblivion gate fire membrane | no |
| src/render/gate/gatePass.js | BEACON_DRAW_VS + BEACON_DRAW_FS (base BEACON_VS/FS) | Oblivion gate beacon column | no |
| src/render/gate/gateTelegraph.js | TELEGRAPH_VS + TELEGRAPH_FS (telegraphPrograms) | world boss attack telegraphs on the court floor | no |
| src/render/gate/gateTelegraph.js | TELEGRAPH_VS_SPIRE + TELEGRAPH_FS_SPIRE (spireTelegraphVs/Fs) | Spire stage telegraphs at fight-floor heights | no |
| src/render/gate/gateVeil.js | GATE_VEIL_VS + GATE_VEIL_FS (GATE_VEIL_PROGRAMS) | Oblivion gate step-through veil | no |
| src/render/heatHaze.js | VS + FS (HEAT_HAZE_PROGRAMS) | heat haze distortion ring | no |
| src/render/ketch/ktGaugePass.js | KT_GAUGE_VS + KT_GAUGE_FS (KT_GAUGE_PROGRAMS) | Sky Ketch ship instruments, instanced | no |
| src/render/killFx.js | KILL_FX_VS + KILL_FX_FS (KILL_FX_PROGRAMS) | kill effect bursts: particles, rings, sigils, rifts | **yes**: `kill_fx.wgsl` (both layers; no focus, no jungle haze) |
| src/render/labGrass.js | labGrassPrograms(stages): LAB_GRASS_HEAD + GAME_GRASS_VS/FS edits | grass blades | no |
| src/render/lightningBolts.js | BOLT_VS + BOLT_FS (BOLT_PROGRAMS) | lightning bolt channels | no |
| src/render/navalRender.js | VS + NAVAL_FS (NAVAL_PROGRAMS) | sea fight smoke, flashes, spray, shots, aim | no |
| src/render/newEraPass.js | NEWERA_SKY_VS + NEWERA_SKY_FS | New Era burning sky | no |
| src/render/newEraPass.js | NEWERA_MESH_VS + NEWERA_MESH_FS | New Era gunship and bombs | no |
| src/render/newEraPass.js | NEWERA_GROUND_VS + NEWERA_GROUND_FS | New Era cracked ground grid | no |
| src/render/newEraPass.js | NEWERA_DOME_VS + NEWERA_DOME_FS | New Era shock domes | no |
| src/render/newEraPass.js | NEWERA_PUFF_VS + NEWERA_PUFF_FS | New Era smoke puffs | no |
| src/render/nodeGlint.js | NODE_MASK_VS (bbVertexShader) + NODE_MASK_FS | gathering node picture mask | no |
| src/render/nodeGlint.js | NODE_GLINT_VS + NODE_GLINT_FS | sparkle glints on gathering nodes | no |
| src/render/nodeGlint.js | NODE_RING_VS + NODE_RING_FS | gathering node outline ring | no |
| src/render/nodeGlow.js | NODE_GLOW_VS + NODE_GLOW_FS (NODE_GLOW_PROGRAMS) | soft profession-coloured glow on gathering nodes | no |
| src/render/npcMarkPass.js | NPC_MARK_VS + NPC_MARK_FS (NPC_MARK_PROGRAMS) | bobbing icons over Morrowind vendor and quest NPCs | no |
| src/render/oceanHolesRender.js | DISC_VS + DISC_FS | ocean hole pit discs | no |
| src/render/oceanHolesRender.js | MIASMA_VS + MIASMA_FS | ocean hole pit miasma | no |
| src/render/partyPingDraw.js | VS + FS | party ping dotted floor route | no |
| src/render/poiGizmoPass.js | POI_LINES_VS + POI_LINES_FS | POI editor gizmo handles, selection box, cursor | no |
| src/render/precipitation.js | PRECIP_VS + PRECIP_FS (precipPrograms) | rain streaks and snow particle volume | **yes**: `precip.wgsl` (the classic lane; see above) |
| src/render/precipitation.js | LAB_WX_VS + LAB_WX_FS | enhanced-lane weather particles | no |
| src/render/precipitation.js | PIXEL_SNOW_VS + PIXEL_SNOW_FS | enhanced-lane pixel snow | no |
| src/render/puddleProxyGlsl.js | PUDDLE_PASS_FS (FS only, paired in airPass.js) | puddle reflection proxy pass | no |
| src/render/puddleProxyGlsl.js | PUDDLE_BLEND_FS (FS only, paired in airPass.js) | puddle upsample blend onto the frame | no |
| src/render/rainCurtains.js | CURTAIN_VS + CURTAIN_FS (CURTAIN_PROGRAMS) | rain curtains seen from the travel view | no |
| src/render/realWindows.js | VIEW_PANE_VS + VIEW_PANE_FS (built in renderer.js) | window pane depth for the view out | no |
| src/render/realWindows.js | VIEW_BG_VS + VIEW_BG_FS (built in renderer.js) | view out behind window glass | no |
| src/render/redMountainFire.js | LAVA_VS + LAVA_FS (FIRE_PROGRAMS) | Red Mountain lava lake and foyada | no |
| src/render/redMountainFire.js | PLUME_VS + PLUME_FS | Red Mountain ash plume | no |
| src/render/renderer.js | VS + FS (world set mesh) | textured world meshes: models, buildings, dungeon blocks | **yes**: `world.wgsl` (core lighting; see above) |
| src/render/renderer.js | bbVertexShader(ext) / BB_VS + BB_FS | billboard flats | **yes**: `billboard.wgsl` (cutout, and the blended phase's spectral and concealed looks; see above) |
| src/render/renderer.js | TERRAIN_VS + TERRAIN_FS | terrain tiles | no |
| src/render/renderer.js | TERRAIN_VS + terrainClipFs(terrainFs) | terrain with carved-sea clip | no |
| src/render/renderer.js | SNOW_VS + snowTerrainFs(terrainFs) | snow surface over terrain | no |
| src/render/renderer.js | DECAL_VS + DECAL_FS | blood decals | no |
| src/render/renderer.js | WATER_VS + WATER_FS | classic flat water | no |
| src/render/renderer.js | WATER_SURFACE_VS + waterSurfaceFs(CLOUD_SHADOW_GLSL[, SHADOW_GLSL]) | enhanced water surface (plain and shadowed lane) | **yes**: `water.wgsl` (plain, classic lane; see above) |
| src/render/renderer.js | CHAR_SKIN_VS + skinFaceFs(CHAR_FS) | Morrowind character bodies, skinned | no |
| src/render/renderer.js | CHAR_VS (VS only, for shadow pass) | character bodies into shadow maps | no |
| src/render/renderer.js | PARTICLE_VS + PARTICLE_FS | particles: Morrowind flames, emissive | no |
| src/render/renderer.js | charQuad vs + fs (_ensureCharQuadProgram) | character sprite quad | no |
| src/render/renderer.js | screenQuad vs + fs (_ensureScreenQuadProgram) | 2D screen quad blit for UI | **yes**: `screen.wgsl` (the first-person sprites and the screen's tints; no rotation, no soft-alpha arm) |
| src/render/renderer.js | screenQuadRun vs + fs (_ensureScreenQuadRunProgram) | instanced screen quads for UI runs | no |
| src/render/renderer.js | overlay vs + fs (_ensureOverlayProgram) | full-screen overlay quad | no |
| src/render/renderer.js | VIEW_PANE_VS + VIEW_PANE_FS (_rwPaneProgram) | real windows pane depth | no |
| src/render/renderer.js | VIEW_BG_VS + VIEW_BG_FS (_rwBgProgram) | real windows view-out background | no |
| src/render/renderer.js | glowMeshVs(CHAR_SKIN_VS) + GLOW_MESH_FS | weapon glow on Morrowind bodies | no |
| src/render/renderer.js | GLOW_SPRITE_VS + GLOW_SPRITE_FS | weapon glow outline on classic sprite | no |
| src/render/renderer.js | GLOW_FIELD_VS + GLOW_FIELD_FS | weapon glow field bake | no |
| src/render/renderer.js | GLOW_WORLD_VS + GLOW_WORLD_FS (glowWorldFs) | weapon glow on world pictures, fogged | no |
| src/render/retroPass.js | RETRO_VS + RETRO_FS | DFU retro mode: small image, LUT, present | no |
| src/render/riteSmoke.js | SMOKE_VS + SMOKE_FS (RITE_SMOKE_PROGRAMS) | rite smoke pillar over the altar | no |
| src/render/rocketPass.js | ROCKET_SKY_VS + ROCKET_SKY_FS | Rocket event brown sky | no |
| src/render/rocketPass.js | ROCKET_MOUND_VS + ROCKET_MOUND_FS | Rocket event rising mounds | no |
| src/render/rocketPass.js | ROCKET_SPRITE_VS + ROCKET_SPRITE_FS | Rocket event poop sprites | no |
| src/render/rocketPass.js | ROCKET_HORSE_VS + ROCKET_HORSE_FS | Rocket event flying horses and clouds | no |
| src/render/serpentRender.js | MESH_VS + MESH_FS | sea serpent body | no |
| src/render/serpentRender.js | FLAT_VS + FLAT_FS | sea serpent marks | no |
| src/render/shadowPass.js | mesh/terrain/char/charSkin VS + DEPTH_FS (shadowDepthPrograms) | shadow map depth, opaque casters | **yes**: `sun_depth.wgsl` + the mesh stage in `sun_shadow.rs` (the sun's three cascades; no cube maps, no bodies' skins) |
| src/render/shadowPass.js | mesh VS + DEPTH_CUT_FS | shadow depth, cutout meshes | **yes**: `sun_depth.wgsl` (one program cuts every mesh at half alpha) |
| src/render/shadowPass.js | bb/mesh/char/charSkin VS + DEPTH_BB_FS | shadow depth, alpha-tested flats and bodies | **yes**: `sun_depth.wgsl` + the flat stage in `sun_shadow.rs` (flats only; no wind sway) |
| src/render/shadowPass.js | mesh VS + DEPTH_GLASS_FS | shadow depth, building window glass cut | no |
| src/render/shadowPass.js | DEPTH_COPY_VS + DEPTH_COPY_FS | shadow cache depth copy | no |
| src/render/shipFlagPass.js | FLAG_VS + FLAG_FS (FLAG_PROGRAMS) | ship flag at the masthead | **yes**: `flag_cloth.wgsl` |
| src/render/skyRenderer.js | SKY_VS + SKY_FS (SKY_PROGRAMS) | classic Daggerfall sky backdrop | **yes**: `sky.wgsl` (no grades; SKY##.DAT day and NITE night panoramas in `sky.rs`) |
| src/render/snowfallGlsl.js | SNOW_VS + snowTerrainFs(fs) (built in renderer.js) | DynamicSnow snow surface over terrain | no |
| src/render/spellImpactFx.js | SPELL_FX_VS + SPELL_FX_FS (SPELL_IMPACT_PROGRAMS) | spell impact effects by element | **yes**: `spell_impact.wgsl` (no focus or jungle haze; the weapon techniques' recipes not ported) |
| src/render/spoilsGlow.js | SPOILS_GLOW_VS + SPOILS_GLOW_FS (SPOILS_GLOW_PROGRAMS) | rarity glow on boss loot | no |
| src/render/starfall/starfallPass.js | BEACON_DRAW_VS + BEACON_DRAW_FS (from gatePass.js) | Starfall star beacon | no |
| src/render/starfall/starfallPass.js | STAR_SKY_VS + STAR_SKY_FS | Starfall star, streak and flash in the sky | no |
| src/render/starfall/starfallPass.js | STAR_RING_VS + STAR_RING_FS | Starfall landing shock ring | no |
| src/render/sunbabySkyRenderer.js | VS + SUNBABY_FS | Sun Baby fullscreen sky | no |
| src/render/superDungeon/sdArenaGlow.js | SD_ARENA_GLOW_VS + SD_ARENA_GLOW_FS | Super Dungeon arena floor glow, clock blows | no |
| src/render/superDungeon/sdBeam.js | SD_BEAM_VS + SD_BEAM_FS | Hour-hand gold beam ribbon | no |
| src/render/superDungeon/sdHalo.js | SD_HALO_VS + SD_HALO_FS (SD_HALO_PROGRAMS) | Shattered Hour bloom halos | no |
| src/render/superDungeon/sdMotes.js | SD_MOTES_VS + SD_MOTES_FS | Shattered Hour air motes | no |
| src/render/superDungeon/sdPillarPass.js | SD_PILLAR_VS + SD_PILLAR_FS | arena clock-tower pillars' watch | no |
| src/render/superDungeon/sdRiftPass.js | SD_WINDOW_VS + SD_WINDOW_FS | rift window | no |
| src/render/superDungeon/sdRiftPass.js | SD_FLOOR_VS + SD_FLOOR_FS | rift light on the floor | no |
| src/render/superDungeon/sdRiftPass.js | SD_WINDOW_VS + SD_BAY_FS | Return's window home | no |
| src/render/superDungeon/sdRiftPass.js | SD_WINDOW_VS + SD_HOLLOW_FS | way-back window | no |
| src/render/superDungeon/sdSky.js | SD_SKY_PAINT_VS + SD_SKY_PAINT_FS | paints the Shattered Hour sky map | no |
| src/render/superDungeon/sdSky.js | SD_SKY_VS + SD_SKY_FS | Shattered Hour sky from the map | no |
| src/render/superDungeon/sdStepsPass.js | sdStepsPassVs(n, slab) + sdStepsPassFs(fogFloor) (sdStepsPrograms) | ghost outlines of gone steps | no |
| src/render/superDungeon/sdStompWall.js | SD_STOMP_WALL_VS + SD_STOMP_WALL_FS | Brass Stomp ring as a wall | no |
| src/render/superDungeon/sdVeil.js | inline VS + SD_VEIL_FS | Shattered Hour step-through veil | no |
| src/render/volumetricClouds.js | VS + MARCH_FS (CLOUD_PROGRAMS) | volumetric cloud ray march | no |
| src/render/volumetricClouds.js | VS + SHADOW_FS | volumetric cloud shadow map | no |
| src/render/volumetricClouds.js | VS + COMPOSITE_FS | volumetric cloud composite onto the frame | no |
| src/render/volumetricClouds.js | VS + SHADOW_VIEW_FS | cloud shadow debug view | no |
| src/render/waterSurface.js | WATER_SURFACE_VS + waterSurfaceFs(...) (built in renderer.js) | enhanced water surface: oceans, rivers, ponds | **yes**: `water.wgsl` (plain, classic lane; see above) |
| src/render/weaponGlowGlsl.js | GLOW_SPRITE_VS + GLOW_SPRITE_FS (built in renderer.js, weaponPiecePreview.js) | weapon glow outline on classic sprite | no |
| src/render/weaponGlowGlsl.js | GLOW_FIELD_VS + GLOW_FIELD_FS (built in renderer.js, weaponPiecePreview.js) | weapon glow field bake | no |
| src/render/weaponGlowGlsl.js | GLOW_WORLD_VS + glowWorldFs(spriteFs, fog) (built in renderer.js) | weapon glow on world pictures | no |
| src/render/weaponGlowGlsl.js | glowMeshVs(charSkinVs) + GLOW_MESH_FS (built in renderer.js) | weapon glow on Morrowind bodies | no |
| src/render/weaponPiecePreview.js | GLOW_SPRITE_VS + BLADE_FS | shop stage longsword piece | no |
| src/render/windWisps.js | WISP_VS + WISP_FS (WISP_PROGRAMS) | wind direction wisps | no |
| src/render/windfallParticles.js | VS + FS (WINDFALL_PARTICLE_PROGRAMS) | Windfall leaves and bough snow particles | no |
| src/tools/depthCopyCheck.js | DEPTH_COPY_VS + FILL_FS | GPU check: fills depth test pattern | no |
| src/tools/depthCopyCheck.js | DEPTH_COPY_VS + DEPTH_COPY_FS (from shadowPass.js) | GPU check: depth copy under test | no |
| src/tools/depthCopyCheck.js | DEPTH_COPY_VS + READ_FS | GPU check: reads back copied depth | no |
| src/ui/ink/inkDungeonGL.js | VS_A + FS_A | ink dungeon map: geometry into G-buffer | no |
| src/ui/ink/inkDungeonGL.js | VS_B + FS_B | ink dungeon map: ink-style composite | no |
| src/ui/intro/introShaders.js | FULLSCREEN + SKY | intro film analytic dawn sky | no |
| src/ui/intro/introShaders.js | CONTINENT_VERTEX + CONTINENT_FRAGMENT | intro continent | no |
| src/ui/intro/introShaders.js | PLANE_VERTEX + OCEAN_FRAGMENT | intro ocean and lake | no |
| src/ui/intro/introShaders.js | GROUND_VERTEX + GROUND_FRAGMENT | intro ground near the city | no |
| src/ui/intro/introShaders.js | LANDMARK_VERTEX + LANDMARK_FRAGMENT | intro Imperial City landmarks | no |
| src/ui/intro/introShaders.js | HOUSE_VERTEX + HOUSE_FRAGMENT | intro houses | no |
| src/ui/intro/introShaders.js | TREE_VERTEX + TREE_FRAGMENT | intro trees | no |
| src/ui/intro/introShaders.js | BIRD_VERTEX + BIRD_FRAGMENT | intro birds | no |
| src/ui/intro/introShaders.js | PLANE_VERTEX + DECK_FRAGMENT | intro deck | no |
| src/ui/intro/introShaders.js | FULLSCREEN + POST_FRAGMENT | intro post-process grade | no |
| src/ui/intro/introShaders.js | LANDMARK_VERTEX / HOUSE_VERTEX + DEPTH_FRAGMENT | intro sun shadow depth | no |
