//! The map editor's Shade brush (#705, with the pieces' indoor light, play_editor_indoor.rs): the
//! ground tool's Shade row paints darkness on the editor's ground, from none to full shade, where a
//! tunnel or a room over it keeps the sun off; Erase takes it off with the textures' paint (on
//! purpose: Erase is back to the floor). The editor's stand-in for a level's baked terrain light. Demo
//! tooling, not the game (which has no editor): the brush, the row and the file's member are the
//! demo's; what the shade does to the ground is the game's baked light's.
//!
//!  - **What the game does**: a level's terrain is drawn by its baked light map alone (level.rs
//!    `Level::baked_light`, H_BAKED_LIGHT): each vertex's texture x its light in the console's gamma
//!    terms, which level_scene.rs `spawn_level` draws as the texture x the light to the power 2.2 (the
//!    vertex colour, unlit). The levels' maps go from 0 to 255 and many reach 0 in their deepest shadow
//!    (typically the 1st percentile is 10 to 60 of 255 and the 95th 230 to 255; counted over the 54
//!    levels-*.xml's terrain-light blocks), so full shade, black, is within the game's own range. No
//!    lamp reaches the terrain (its pass, vertex program 0x38 at 0x3d8bf8, takes its ambient and the
//!    pair, no point light: level_scene.rs `terrain_bump`), and the baked light lights no character: a
//!    character takes a pair (the game the indoor one on ground flagged indoor, FUN_0011caa0 at
//!    0x11daf6; the demo the outdoor one wherever it stands, #143) and the lamps, so the shade leaves
//!    one standing on it as it was.
//!  - **The layer** (`shade_key`): a layer of the ground's paint (play_editor_ground.rs `Layer`) of no
//!    level's texture, kept after the textures' layers, so it's drawn over them all (play_editor_paint.rs
//!    `draw_paint`, its look `shade_material`). Its weight at a vertex is the shade there, 0 to 1: the
//!    Shade row's brush adds it as a texture's brush adds paint (the paint's strength a second at the
//!    brush's full weight), but at a vertex no more than the most weight the stroke's brush has had
//!    there (play_editor_ground.rs `stroke_paint`), so the brush's falloff is the shade's edge, soft as
//!    a level's baked light (the product owner's, in #705's review: shade added up to all of it, as
//!    paint is, filled the radius to its rim and left a hard step one cell wide on the ground's grid);
//!    a stroke along a path, or a brush held nearer, shades more. It leaves the textures alone, a texture's brush leaves it alone, and Erase takes it off as
//!    it takes off the textures (Erase is back to the floor; no brush takes off the shade alone, a
//!    follow-up if one's wanted). It's no texture of the MAX_LAYERS (8) the ground takes.
//!  - **The look** (`shade_alpha`): black, blended over the ground at 1 - (1 - shade)^2.2, so what's
//!    under it is darkened to its light x (1 - shade)^2.2 in linear terms: the baked light of (1 -
//!    shade), as spawn_level draws one. Whatever lights the ground under it is darkened alike, the light
//!    tool's lamps too: they're added inside the ground's and the paint's own materials (bf_viewer's
//!    lamps.wgsl), under the shade, which is drawn over them unlit. The game's terrain takes no lamp,
//!    so paint less shade where a lamp's light falls; keeping the lamps over the shade would take the
//!    shade into those materials, before their lamps, and isn't done (a follow-up). The fog comes over
//!    it as over the ground.
//!  - **Saved** with the ground (play_editor_maps.rs `ground_json`: a member of its own, `shade`, its
//!    weights by rows, where the ground has any), so an older map file, which has none, loads with no
//!    shade.
//!
//! Test hooks: BF_EDITOR_GROUND's `shade` (the Shade row picked; `stroke`, `hold` and `strength` then
//! paint it as they paint a texture) and `erase` (play_editor_ground.rs).

use bf_viewer::level_scene::{Lamps, LevelMaterial};

use super::*;
use super::editor_ground::PaintKey;

/// The shade layer's "level" (`PaintKey::zone`): no level of the list is called so (their zones are
/// the archives' names, play_testworld.rs `level_list`). The demo's.
const SHADE_ZONE: &str = "shade";

/// The power the game's baked terrain light is drawn to (level_scene.rs `spawn_level`: the vertex
/// colour is the light to the power 2.2, the texture x the light in the console's gamma terms).
const GAMMA: f32 = 2.2;

/// The shade layer's key: SHADE_ZONE, material 0.
pub(super) fn shade_key() -> PaintKey {
    PaintKey { zone: SHADE_ZONE.into(), material: 0 }
}

/// Whether `key` is the shade layer's (`shade_key`).
pub(super) fn is_shade(key: &PaintKey) -> bool {
    key.zone == SHADE_ZONE
}

/// A vertex's alpha in the shade's mesh for a shade of `w` (0 to 1): 1 - (1 - w)^GAMMA, so black
/// blended over the ground at it leaves the ground's light x (1 - w)^GAMMA, the baked light of 1 - w as
/// spawn_level draws one (see the module's notes).
pub(super) fn shade_alpha(w: f32) -> f32 {
    1.0 - (1.0 - w.clamp(0.0, 1.0)).powf(GAMMA)
}

/// The shade's material (`Look` in play_editor_paint.rs, which sorts and biases it as its place in the
/// layers' order wants): black and unlit, as the game's terrain is drawn by its baked light alone, the
/// fog over it (spawn_level's baked ground: `unlit`, `fog_enabled`), by `lamps` (none reach an unlit
/// surface; the paint's lights, as its other looks have).
pub(super) fn shade_material(lamps: &Lamps) -> LevelMaterial {
    LevelMaterial {
        base: StandardMaterial { base_color: Color::BLACK, unlit: true, fog_enabled: true, perceptual_roughness: 1.0, ..default() },
        extension: lamps.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No shade leaves the ground as it is and full shade takes it to black; between, the light left
    /// is the baked light of 1 - w (linear: (1 - w)^2.2), so a half shade halves the ground's gamma
    /// value.
    #[test]
    fn the_shade_darkens_as_baked_light_does() {
        assert_eq!(shade_alpha(0.0), 0.0);
        assert_eq!(shade_alpha(1.0), 1.0);
        let left = 1.0 - shade_alpha(0.5);
        assert!((left.powf(1.0 / GAMMA) - 0.5).abs() < 1e-6);
        assert_eq!(shade_alpha(-1.0), 0.0);
        assert_eq!(shade_alpha(2.0), 1.0);
        assert!(is_shade(&shade_key()) && !is_shade(&PaintKey { zone: "sdm_e34".into(), material: 0 }));
    }
}
