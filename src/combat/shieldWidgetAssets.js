// @ts-check
// SW1: SHIELD WIDGET'S SPRITES. Four archives (112360 Buckler, 112361 Round, 112362 Kite, 112363 Tower), thirty records
// each (a material group and a wear tier), five frames each: the slots, the sizes and the frames the widget plays are
// the mod's, the pictures the forge's (combat/heldForge.js shieldSprites). This door holds what the widget measures
// before any picture is had: each sprite's size.

import { SHIELD_TEXTURE_COUNT, shieldTextureName } from './shieldWidget.js';

export const SHIELD_WIDGET_MOD = Object.freeze({
  guid: 'e59d8114-e9a2-4e8e-84e8-4666475dbb9f',
  title: 'Shield Widget',
  version: '1.6',
  author: 'RedRoryOTheGlen',
});

/** TextureReplacement's own spelling, which is what the files are named. */
export function shieldTextureFileName(index) {
  const { archive, record, frame } = shieldTextureName(index);
  return `${archive}_${record}-${frame}`;
}

// ---- the registry ----------------------------------------------------

/** Every sprite's size, by archive: the widget's rect maths measures a
 *  sprite BEFORE any texture is uploaded - a shield with no measured size
 *  draws nothing. The mod's own sizes, which the forge's shields take. */
export const SHIELD_ARCHIVE_SIZES = Object.freeze({
  112360: Object.freeze({ width: 134, height: 131 }), // Buckler
  112361: Object.freeze({ width: 157, height: 132 }), // Round
  112362: Object.freeze({ width: 157, height: 125 }), // Kite
  112363: Object.freeze({ width: 196, height: 146 }), // Tower
});

/** The sprite's size. Known up front for every one of the 600. */
export function shieldWidgetSize(index) {
  if (!(index >= 0 && index < SHIELD_TEXTURE_COUNT)) return null;
  return SHIELD_ARCHIVE_SIZES[shieldTextureName(index).archive] ?? null;
}

/** The widget's `textures` dep. */
export const shieldWidgetTextures = Object.freeze({ size: shieldWidgetSize });

/** The four archives, for a probe or a pin. */
export const SHIELD_ARCHIVES = Object.freeze(Object.keys(SHIELD_ARCHIVE_SIZES).map(Number));
