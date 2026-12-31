//! A decoded `Level` as Bevy entities: terrain layers (blended by their masks), the placed
//! objects and the sky. Shared by the level viewer (bf_level) and the playable demo.

use std::collections::{HashMap, HashSet};

use bevy::{
    asset::{weak_handle, RenderAssetUsages},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline, NotShadowCaster},
    prelude::*,
    render::{
        mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues},
        render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderRef, SpecializedMeshPipelineError, TextureFormat},
        storage::ShaderStorageBuffer,
    },
};

use crate::bf::character::{Address, Game, Geoset, H_WRAP_ALPHA};
use crate::bf::hash::h;
use crate::bf::level::{Level, LevelLamp, LevelLight, SkySpin, LU_GEOSET, LU_INDOOR};
use crate::bf::texture::Mips;
use crate::bf::triggers::{act, Class, Trigger, AC_PLAY, AC_RESUME, AM_BACKWARD, AM_BACKWARD_LOOP, AM_FORWARD};
use crate::bf::turret::H_TURRET_OBJECT;
use crate::bf::weapon::{joint_place, part_parents, parts_on_root, PartJoint, WeaponModel, HINGE_JOINT, SLIDING_JOINT, TRANSFORM_JOINT};
use crate::scene::mip_image;

/// A level's material: bevy's standard one, lit also by the level's point lights (light-objects
/// of a point type, `LevelLamp`) as the game lights its scenery: colour x (1 - (distance /
/// range)^2) x N.L (`lamp_attenuation`), per pixel here (the game's lamp pass: per pixel in the
/// attenuation, per vertex in N.L), unshadowed, nothing past the range (src/lamps.wgsl). Bevy's
/// own point lights fall off as 1 / d^2 and couldn't follow that, so the demo's effect lights
/// are drawn by the game's rule too (src/lighting.wgsl, `lamp_light`). It takes the lamps of its
/// light pair only, as the wrapper material's draw gathers a scenery object's (FUN_0009f0b0: the
/// lamps flagged for the pair its light-usage picks), and an indoor one (`Lamps::indoor`) the
/// level's indoor pair in place of bevy's directional lights, which are the outdoor pair
/// (`spawn_lighting`). The terrain takes no lamps here: it's drawn unlit, by its baked light map
/// (`spawn_level`). The game adds lamps to it in a pass of their own per block (FUN_00091070:
/// additive, three a pass) from a list whose filling isn't traced, so which lamps light the
/// ground there, and by which pair if any, is unknown (#181's).
pub type LevelMaterial = ExtendedMaterial<StandardMaterial, Lamps>;

/// The level's lights, for `LevelMaterial`: one buffer shared by all its materials
/// (`light_buffer`: the pairs, then the point lights). A terrain layer's material also carries
/// its colour and detail textures (`terrain_detail`) and its bump map (`terrain_bump`).
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[bind_group_data(LampsKey)]
pub struct Lamps {
    #[storage(100, read_only)]
    pub lamps: Handle<ShaderStorageBuffer>,
    /// A terrain layer's depth-test bias (the pipeline's constant depth bias), where its base
    /// material's `depth_bias` is used to sort it (see TERRAIN_LAYER_SORT): bevy takes both
    /// from that one field.
    pub layer_bias: Option<i32>,
    /// Lit by the level's indoor pair and its lamps (the shader def INDOOR_PAIR), where the others
    /// take the outdoor pair and its lamps: what the game's wrapper material picks by the object's
    /// light-usage (`indoor_lit`).
    pub indoor: bool,
    /// A terrain layer's detail constants, the game's c20 (`terrain_detail`); zero for the
    /// other materials.
    #[uniform(101)]
    pub detail: Vec4,
    /// A terrain layer's colour texture, sampled here in place of the standard material's
    /// (which a terrain layer leaves without one): see `terrain_detail`.
    #[texture(102)]
    #[sampler(103)]
    pub colour: Option<Handle<Image>>,
    /// A terrain layer's detail texture (its colour texture where it names none).
    #[texture(104)]
    #[sampler(105)]
    pub detail_texture: Option<Handle<Image>>,
    /// A terrain layer's bump map (its material's normal map, h_ed0b519d), its normals in R G B
    /// (`Game::bump_mips`): see `terrain_bump`.
    #[texture(106)]
    #[sampler(107)]
    pub bump_texture: Option<Handle<Image>>,
    /// The light a terrain layer's bump map takes (`terrain_bump`); zero for the other materials.
    #[uniform(108)]
    pub bump: TerrainBump,
}

/// What a `Lamps` material's pipeline depends on: the layer's own depth-test bias, if any,
/// whether it takes the indoor pair, whether it mixes in a detail texture (a terrain layer: the
/// shader def TERRAIN_DETAIL) and whether it lights a bump map (TERRAIN_BUMP).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LampsKey {
    layer_bias: Option<i32>,
    indoor: bool,
    detail: bool,
    bump: bool,
}

impl From<&Lamps> for LampsKey {
    fn from(lamps: &Lamps) -> Self {
        LampsKey { layer_bias: lamps.layer_bias, indoor: lamps.indoor, detail: lamps.colour.is_some(), bump: lamps.bump_texture.is_some() }
    }
}

/// The light a terrain layer's bump map takes (`terrain_bump`, src/lamps.wgsl under
/// TERRAIN_BUMP). (In a module of its own: the derive's own checks read as unused.)
mod terrain_bump_params {
    #![allow(dead_code)]
    use bevy::{prelude::*, render::render_resource::ShaderType};

    #[derive(Clone, Copy, Debug, Default, Reflect, ShaderType)]
    pub struct TerrainBump {
        /// Toward the light the bump map takes, as the game hands it to vertex program 0x38 (c16:
        /// the column of the light's transform, not normalised); w the bump map's tiling over the
        /// colour's uv (c20.z, the detail's).
        pub key: Vec4,
        /// That light's colour (pixel shaders 0x1a / 0x1b's c0, see `terrain_bump`).
        pub key_colour: Vec4,
    }
}
pub use terrain_bump_params::TerrainBump;

const LAMP_SHADER: Handle<Shader> = weak_handle!("6b0f6c1e-5a3d-4f0e-9a51-1d2c7e4b8a90");

impl MaterialExtension for Lamps {
    fn fragment_shader() -> ShaderRef {
        LAMP_SHADER.into()
    }

    /// A terrain layer keeps its own depth-test bias (the base material set it from the sort
    /// bias, see TERRAIN_LAYER_SORT), an indoor material takes the indoor pair (INDOOR_PAIR) and a
    /// terrain layer samples its textures as the game's terrain pass does (TERRAIN_DETAIL, see
    /// `terrain_detail`) and lights its bump map (TERRAIN_BUMP, `terrain_bump`).
    fn specialize(_pipeline: &MaterialExtensionPipeline, descriptor: &mut RenderPipelineDescriptor, _layout: &MeshVertexBufferLayoutRef,
                  key: MaterialExtensionKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        if let (Some(bias), Some(depth)) = (key.bind_group_data.layer_bias, descriptor.depth_stencil.as_mut()) {
            depth.bias.constant = bias;
        }
        if let (true, Some(fragment)) = (key.bind_group_data.indoor, descriptor.fragment.as_mut()) {
            fragment.shader_defs.push("INDOOR_PAIR".into());
        }
        if let (true, Some(fragment)) = (key.bind_group_data.detail, descriptor.fragment.as_mut()) {
            fragment.shader_defs.push("TERRAIN_DETAIL".into());
        }
        if let (true, Some(fragment)) = (key.bind_group_data.bump, descriptor.fragment.as_mut()) {
            fragment.shader_defs.push("TERRAIN_BUMP".into());
        }
        Ok(())
    }
}

/// The terrain material class (h_0ec4edf0, factory 0x91330; every terrain layer's material).
const TERRAIN_MATERIAL: u32 = 0x0EC4_EDF0;
/// Its texture slots past `color` and `alpha` (0x90b10): the detail texture (h_17fc684a,
/// "detail" by its hash) and a P8 bump map (h_ed0b519d, TERRAIN_BUMP_TEXTURE). On all 141
/// terrain materials of the game's levels the detail texture is the colour texture.
const TERRAIN_DETAIL_TEXTURE: u32 = 0x17FC_684A;
/// Its constants (the table at 0x90e40) that the detail reads, over the 141 terrain materials of
/// the game's levels: the detail's tiling over the colour's uv (h_08e8e4c3, +0x54; 0-16, 112 of
/// them 3-5, the others 1 (2), 2 (4), 2.4, 2.5 (3), 2.8, 6 (8), 7 (5), 9 (2) and 16 (2); 3.5 / 3
/// / 2.5 on the tutorial's three layers), how far from the eye it reaches (h_fe22cc04, +0x5c, m;
/// 0-35, 117 of them 15-25, two 1 m; the tutorial's 20, 20, 15) and its share at the eye
/// (h_153264c6, +0x50; 0-1, 105 of them 0.8-0.9, 0.4 on three, 0.7 on one). e05's h_fa6eaf30
/// has 0 for all three: no detail. Without them the class's factory defaults (0x90ee0): 0.8, 16
/// and 0 (no detail).
const DETAIL_SCALE: u32 = 0x08E8_E4C3;
const DETAIL_FADE: u32 = 0xFE22_CC04;
const DETAIL_SHARE: u32 = 0x1532_64C6;
const DETAIL_DEFAULTS: (f32, f32, f32) = (0.8, 16.0, 0.0);

/// A terrain layer's detail, as the game draws its terrain (#257): material `id`'s constants
/// as the game's c20, with its detail texture; None for a material of another class, one whose
/// detail has no share (w 0) or with BF_NO_DETAIL=1 (to compare).
///
/// The terrain material's begin (FUN_00090f50) binds its detail texture (else its colour) at
/// stage 2 and sets c20 = (1 / s^2, s^2, k, w) from the constants above: s the fade distance, k
/// the scale, w the share. The terrain's base pass, vertex program 0x38 (0x3d8bf8; it reads c20
/// and c23.w = 1/16, the height scale the begin writes), passes the colour's uv as it is
/// (oT0 = v9), the mask's (oT1 = v10), the detail's and the bump map's at k times it
/// (oT2 = oT3 = v9 x c20.z), and the detail's share in oD1.w = w (1 - d^2 / s^2), d the vertex's
/// distance from c24, 0 past s (c24: the point the draw item's +0x34 points at, FUN_00091070;
/// the eye, by this use). Its pixel shaders 0x1a (a layer: its alpha the mask's) and 0x1b (the
/// ground) mix the two by that share, lerp(t0, t2, v1.a), before lighting it. So within s of the
/// eye the ground shows its texture k times finer, fading to the colour's own tiling at s; the
/// demo drew the colour's tiling everywhere. (The bump map, lit through oD1.rgb: `terrain_bump`.)
/// No code was found that selects 0x38 / 0x1a / 0x1b; the rest of the data and the takes fit
/// them (levels/terrain.md, Terrain layers). Drawn by lamps.wgsl under TERRAIN_DETAIL, per pixel
/// (the console's share is per vertex, 2 m apart).
pub fn terrain_detail(game: &Game, id: u32) -> Option<(Vec4, u32)> {
    if game.material_type(id) != TERRAIN_MATERIAL || std::env::var("BF_NO_DETAIL").is_ok() {
        return None;
    }
    let num = |n: u32, or: f32| game.material_constant(id, n).and_then(|v| v.first().copied()).unwrap_or(or);
    let (k, s, w) = (num(DETAIL_SCALE, DETAIL_DEFAULTS.0), num(DETAIL_FADE, DETAIL_DEFAULTS.1), num(DETAIL_SHARE, DETAIL_DEFAULTS.2));
    let texture = game.material_param_texture(id, TERRAIN_DETAIL_TEXTURE).or_else(|| game.material_texture(id))?;
    // (FUN_00090f50: 1 / s^2 is 0 when s^2 is no more than FLT_EPSILON, 0x3a4ffc)
    let s2 = s * s;
    (w > 0.0).then_some((Vec4::new(if s2 > f32::EPSILON { 1.0 / s2 } else { 0.0 }, s2, k, w), texture))
}

/// The terrain material's bump map: its texture slot h_ed0b519d ("normalmap" by its hash; +0x18
/// of the class's slots, 0x90b10 / 0x90bf0), a P8 texture of normals (`Game::bump_mips`). 140 of
/// the 141 terrain materials of the game's levels name one, all P8: 132 of 256 x 256 (the
/// tutorial's with 9 levels), 5 of 128 x 128 and 3 a flat 2 x 2 (e40's rock h_f5b37660, e05's
/// h_fa6eaf30); mp7's h_1c7f8bd5 names none.
const TERRAIN_BUMP_TEXTURE: u32 = 0xED0B_519D;

/// A terrain layer's bump map, lit as the game's terrain base pass lights it (#271): material
/// `id`'s normal map with the constants its light comes from (`TerrainBump`); None for a material
/// of another class, one without a normal map or with BF_NO_BUMP=1 (to compare). (`spawn_level`
/// draws none either without the normal palette: no default.xbe beside the data.)
///
/// Vertex program 0x38 (0x3d8bf8) lights a terrain vertex by the ambient and slot 1's light of
/// the pair the shaders hold (`Level::slots`: c18 toward it, c19 its colour), oD0.rgb = (c23 +
/// max(0, n . c18) c19 c21) x the vertex's baked light (v12.y, TERRAIN_FRAME), and hands slot 0's
/// light (c16) to the bump map: oD1.rgb = c16 turned into the vertex's tangent frame
/// (`Geoset::frames`), x 0.5 + 0.5, and oD0.w = the baked light where n . c16 >= 0, else 0. Its
/// pixel shaders 0x1a (a layer) and 0x1b (the ground) add (2 t3 - 1) . (2 v1 - 1), the bump map's
/// normal (sampled at oT3 = the colour's uv x c20.z, the detail's tiling, not faded) against that
/// light, clamped at 0 (the combiner's unsigned input), x v0.a x c0 to v0, and light the colour
/// and detail mix with the sum (`terrain_detail`). The demo lights the ground by the baked light
/// alone (`spawn_level`), which already holds that light as a flat normal gives it, so the shader
/// (lamps.wgsl, TERRAIN_BUMP) adds the term's change from the flat one: the ground's light x (1 +
/// c0 (max(0, N . c16) - max(0, n . c16))) where n . c16 >= 0, N the bump map's normal and n the
/// vertex's, in the console's gamma terms. That's the console's own change, the baked light
/// standing for its v0.a; where the bump map is flat the ground is as before. (Taken over the
/// whole vertex light instead, (v0 + c0 max(0, N . c16)) / (v0 + c0 max(0, n . c16)), it blew
/// slopes the key light grazes up to white: the console's v0 there is dark where the demo's baked
/// light isn't, #181. The console's clamp of the sum at 1 is left out.)
///
/// No code was found that selects program 0x38 or pixel shaders 0x1a / 0x1b (levels/terrain.md "The
/// bump map"); they're the only shaders that read the terrain's normal map and its tangent frame,
/// and the takes show the relief they give: e40's sand (todo/49-bower-20 take06), m03_a's (take01)
/// and the tutorial's hillsides (todo/28-tutorial take03). The pair is the outdoor one, the one
/// each view's draw starts with (0xda2aa). c0 (stage 2's C0: pixel constant 0, by the shaders' C0
/// mapping 0xfffff0ff; their own PSConstant0 is 0) is set nowhere for them: taken as slot 0's
/// colour, the light the bump map stands for (a guess, not fitted; levels/terrain.md "The bump map"
/// has what it gives against the takes).
pub fn terrain_bump(game: &Game, level: &Level, id: u32) -> Option<(TerrainBump, u32)> {
    if game.material_type(id) != TERRAIN_MATERIAL || std::env::var("BF_NO_BUMP").is_ok() {
        return None;
    }
    let texture = game.material_param_texture(id, TERRAIN_BUMP_TEXTURE)?;
    let k = game.material_constant(id, DETAIL_SCALE).and_then(|v| v.first().copied()).unwrap_or(DETAIL_DEFAULTS.0);
    // slot 0 of the outdoor pair by FUN_000dcc10's rule on the lights' types (`Level::slots`,
    // #288: the key light whichever the file lists first; the lava's v0 is the same light's,
    // `Level::objects_key`); toward the light is minus `dir`, at the column's length; an empty
    // slot is black (no bump)
    let [key, _] = level.slots(false);
    let bump = TerrainBump {
        key: key.map_or(Vec3::ZERO, |l| -l.dir * l.strength).extend(k),
        key_colour: key.map_or(Vec3::ZERO, |l| Vec3::from(l.color)).extend(1.0),
    };
    Some((bump, texture))
}

/// A terrain layer's colour and detail, mixed by the eye's distance (`terrain_detail`): `m`'s colour
/// texture taken into its extension, sampled by the layer's own shader in place of the standard
/// material's texture, with material `id`'s detail texture and constants; `m` left as it was for a
/// material with no detail. What `spawn_level` does to each terrain layer, and the map editor's paint
/// to the ground textures it lays on (#195, play_editor_paint.rs).
pub fn mix_detail(game: &mut Game, images: &mut Assets<Image>, m: &mut LevelMaterial, id: u32) {
    let Some((c20, detail)) = terrain_detail(game, id) else { return };
    let colour = m.base.base_color_texture.take();
    let same = game.material_texture(id) == Some(detail);
    let detail_image = if same { colour.clone() } else {
        let address = game.texture_address(id, detail);
        game.texture_mips(detail).map(|mips| image_with(images, &mips, address))
    };
    if colour.is_some() && detail_image.is_some() {
        m.extension.detail = c20;
        m.extension.colour = colour;
        m.extension.detail_texture = detail_image;
    } else {
        m.base.base_color_texture = colour;
    }
}

/// Added to a terrain layer's sort distance: bevy sorts transparent meshes back to front by
/// their origin's depth in the view plus the material's `depth_bias`, and a layer's origin is
/// the world's (its mesh is in world coordinates). Where that origin is nearer the camera than
/// an effect, the layer drew after it, painting the ground over explosions, muzzle flashes and
/// decals: take04's cliff blasts in #73 vanished, and their scorch showed only where the rock
/// layer's mask let it through, as straight-edged wedges. A layer is part of the ground, so it
/// sorts before every other transparent thing but the sky's layers (SKY_SORT, drawn before the
/// ground as the game draws them); the layers keep their order among themselves (+10 each, as
/// before). Its depth-test bias stays as it was (`Lamps::layer_bias`). The map editor's painted
/// layers sort the same way (#195, play_editor_paint.rs).
pub const TERRAIN_LAYER_SORT: f32 = -1.0e6;

/// A liquid's surface, drawn as the game's two liquid material classes draw theirs (#4;
/// src/liquid.wgsl): BF_LavaMaterial (h_f124a774: lava, sludge, toxic waste, chloride), whose two
/// blend modes pick one of its pixel shaders (`lava_passes`), and BF_OceanMaterialBase
/// (h_0f8904b9: water), two layers averaged and lit by the level's lights. The extension makes the
/// colour; bevy's standard material carries the rest: the fog, the blending, the depth bias. The
/// code read is todo/146-liquids/leads.md §6 and answer-spec.md Q2, Q3, Q7, Q8, Q10, Q11.
pub type LiquidMaterial = ExtendedMaterial<StandardMaterial, LiquidSurface>;

/// A liquid surface's textures and constants (`LiquidMaterial`, `liquid_materials`).
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[bind_group_data(LiquidKey)]
pub struct LiquidSurface {
    #[uniform(100)]
    pub params: LiquidParams,
    /// `texture-0`'s frames, a layer each (a plain texture is one), as stored (`frames_image`).
    /// None: bevy's white fallback, which is what the console binds for a slot left empty
    /// (FUN_00062280 binds its 1 x 1 opaque white default texture for a null one: the e40 ocean's
    /// texture-0, answer-spec Q2)
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    pub layer0: Option<Handle<Image>>,
    /// `texture-1`'s frames, likewise (the water's shimmer: 34)
    #[texture(103, dimension = "2d_array")]
    #[sampler(104)]
    pub layer1: Option<Handle<Image>>,
    /// the water's alpha ramp (`water_ramp`): 128 x 1, clamped
    #[texture(105)]
    #[sampler(106)]
    pub ramp: Option<Handle<Image>>,
    /// where the material's clock starts (s): BF_LavaMaterial's `lifetime` (+0x38, its clock:
    /// 0x91ba0 adds dt to it), 0 for the water (+0x94 from 0, 0x92f50); see `LiquidClock`
    pub start: f32,
}

/// See src/liquid.wgsl. (In a module of its own: the derive's own checks read as unused.)
mod liquid_params {
    #![allow(dead_code)]
    use bevy::{prelude::*, render::render_resource::ShaderType};

    /// A liquid surface's constants (src/liquid.wgsl `Liquid`). The default has no glare key.
    #[derive(Clone, Copy, Debug, Reflect, ShaderType)]
    pub struct LiquidParams {
        /// the game's pixel shader it draws with (`level_scene`'s PS_*: BF_LavaMaterial's 0x27 -
        /// 0x2c, the water's 0x2f; 0 the BF_LIQUID_DEBUG white)
        pub shader: u32,
        /// how its output is blended (`level_scene`'s BLEND_*), for what it writes as alpha
        pub blend: u32,
        /// pixel shader 0x2c's layer: 0 texture-0, 1 texture-1
        pub layer: u32,
        /// the material's clock (s): `LiquidSurface::start` + the level's `LiquidClock`
        pub clock: f32,
        /// per layer: 1 / its scale (u, v) and its translate (u, v; repeats per second)
        pub coords0: Vec4,
        pub coords1: Vec4,
        /// per layer: its frame count and frame rate (per second), and 1 where its translate is
        /// divided by its scale (the water's vertex program 0x45), else 0
        pub anim0: Vec4,
        pub anim1: Vec4,
        /// the water's `color` and `color-1` (pixel shader 0x2f's c0 and c1); BF_LavaMaterial's v0
        /// in `color0` (pixel shader 0x2b's tint of texture-1)
        pub color0: Vec4,
        pub color1: Vec4,
        /// the glare's key its pixels write (`glare_key`): its wrapper's stencil value / 255, 1
        /// for none
        pub key: f32,
    }

    impl Default for LiquidParams {
        fn default() -> Self {
            LiquidParams { shader: 0, blend: 0, layer: 0, clock: 0.0, coords0: Vec4::ZERO, coords1: Vec4::ZERO, anim0: Vec4::ZERO,
                           anim1: Vec4::ZERO, color0: Vec4::ZERO, color1: Vec4::ZERO, key: 1.0 }
        }
    }
}
pub use liquid_params::LiquidParams;

/// What a liquid's pipeline depends on beyond bevy's own (`LiquidSurface::specialize`): how its
/// output is blended and whether it writes a glare key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LiquidKey {
    blend: u32,
    keyed: bool,
}

impl From<&LiquidSurface> for LiquidKey {
    fn from(surface: &LiquidSurface) -> Self {
        LiquidKey { blend: surface.params.blend, keyed: surface.params.key < 1.0 }
    }
}

/// The glare's key a material writes (`crate::glare`): its wrapper's h_e59d69a0 / 255, the
/// stencil value the wrapper's draw sets for what it wraps (0x9ea90 -> FUN_0009e960: the
/// reference STENCILPASS REPLACE writes), which the glare's bright pass reads as a luminance
/// threshold: lava 60 (sdm_e13) or 95 (the tutorial, e40), sludge 200, toxic waste 1, water 255
/// (none). 1 (none) for a material no wrapper names a value for: the world pass's own 255
/// (FUN_000d4180).
pub fn glare_key(game: &Game, id: u32) -> f32 {
    game.material_constant(id, H_WRAP_ALPHA).and_then(|v| v.first().copied()).map_or(1.0, |s| (s / 255.0).clamp(0.0, 1.0))
}

const LIQUID_SHADER_HANDLE: Handle<Shader> = weak_handle!("2c41a7d3-8e5b-4b6f-b0c2-93d1f5e7a604");

impl MaterialExtension for LiquidSurface {
    fn fragment_shader() -> ShaderRef {
        LIQUID_SHADER_HANDLE.into()
    }

    /// Where its pixels' glare key goes (`glare_key`; the picture's alpha carries it, see
    /// `crate::glare`): the game's stencil REPLACE writes the key wherever the surface is drawn,
    /// whatever its blend. Opaque, the shader writes it as its alpha (GLARE_KEY). Added (ONE /
    /// ONE, which reads no alpha), it does too, with the colour added as it is and the alpha
    /// replaced (bevy's own additive blend takes the alpha to make its colour). A blend that needs
    /// the surface's own alpha (SRCALPHA / INVSRCALPHA, ONE / INVSRCALPHA) can't carry another
    /// value in it: a keyed one writes 0 there, the nearest any blend can write (toxic waste's 1 /
    /// 255; m02_a's two-pass lava's 20 / 255), and an unkeyed one (the water) blends it as bevy
    /// does, which keeps 1 over 1.
    fn specialize(_pipeline: &MaterialExtensionPipeline, descriptor: &mut RenderPipelineDescriptor, _layout: &MeshVertexBufferLayoutRef,
                  key: MaterialExtensionKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        use bevy::render::render_resource::{BlendComponent, BlendFactor, BlendOperation, BlendState};
        let LiquidKey { blend, keyed } = key.bind_group_data;
        let Some(fragment) = descriptor.fragment.as_mut() else { return Ok(()) };
        let component = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, operation: BlendOperation::Add };
        match blend {
            BLEND_NONE => fragment.shader_defs.push("GLARE_KEY".into()),
            BLEND_ADD if keyed => {
                fragment.shader_defs.push("GLARE_KEY".into());
                for target in fragment.targets.iter_mut().flatten().filter(|t| t.blend.is_some()) {
                    target.blend = Some(BlendState { color: component(BlendFactor::One, BlendFactor::One), alpha: component(BlendFactor::One, BlendFactor::Zero) });
                }
            }
            BLEND_ALPHA | BLEND_PREMULTIPLIED if keyed => {
                for blend in fragment.targets.iter_mut().flatten().filter_map(|t| t.blend.as_mut()) {
                    blend.alpha = component(BlendFactor::Zero, BlendFactor::Zero);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The game time (s) the level's liquid materials have run for, set to 0 as `spawn_level` makes
/// them: what their clocks count from (`LiquidSurface::start`). The game steps every material's
/// update with the frame's dt from the main tick, skipped while the game is paused (0x1ea830 ->
/// the material library's +0x4c, 0x25cf30: the water's +0x94, the lava's `lifetime`), and the
/// texture library's animators with the same dt (+0x1c, 0x286060: the water's shimmer), so one
/// clock runs both. bf_play runs it on the game's clock (paused under a menu, fixed steps under
/// BF_CAPTURE), bf_level on bevy's.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct LiquidClock(pub f32);

/// The level materials (`LevelMaterial`, `LiquidMaterial`), their shaders, the liquids' clock
/// (`LiquidClock`), and the glare their keys feed (`crate::glare`, run by every camera with
/// `console_look`). Also bevy's lighting module in place of its own (src/lighting.wgsl), so that
/// every bevy point light in the app is a lamp as the game draws one (`lamp_light`).
pub fn plugin(app: &mut App) {
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    shaders.insert(&LAMP_SHADER, Shader::from_wgsl(include_str!("lamps.wgsl"), file!()));
    shaders.insert(&LIQUID_SHADER_HANDLE, Shader::from_wgsl(include_str!("liquid.wgsl"), file!()));
    shaders.insert(&bevy::pbr::PBR_LIGHTING_HANDLE, Shader::from_wgsl(include_str!("lighting.wgsl"), "src/lighting.wgsl"));
    app.add_plugins((MaterialPlugin::<LevelMaterial>::default(), MaterialPlugin::<LiquidMaterial>::default()))
        .init_resource::<LiquidClock>()
        .add_systems(PostUpdate, run_liquid_clocks);
    crate::glare::plugin(app);
}

/// Each liquid material's clock: its start + the level's `LiquidClock`, once the clock has moved.
fn run_liquid_clocks(clock: Res<LiquidClock>, mut liquids: ResMut<Assets<LiquidMaterial>>) {
    if !clock.is_changed() {
        return;
    }
    for (_, m) in liquids.iter_mut() {
        m.extension.params.clock = m.extension.start + clock.0;
    }
}

/// The game's liquid material classes: BF_LavaMaterial (lava, sludge, toxic waste, chloride) and
/// BF_OceanMaterialBase (water). (The e40 surf band's BF_OceanMaterialSurf, h_06591b8a, isn't
/// one of them here: it keeps the level material, out of #4.) Also what the map editor's pools
/// find their levels' liquid surfaces by (bf/liquids.rs, #186).
pub const LIQUID_LAYERS: u32 = 0xF124_A774;
pub const LIQUID_WATER: u32 = 0x0F89_04B9;
/// The water's ramp texture parameter (h_0b85cb09, its stage 2 slot; 0x925e0): the texture
/// 0x92eb0 fills from the ramp's keys (`water_ramp`).
const WATER_RAMP: u32 = 0x0B85_CB09;
/// BF_OceanMaterialBase's six ramp keys (+0x64..+0x78) and six values (+0x7c..+0x90), in the
/// parameter table's order (0x92a70; todo/146-liquids leads §6.3). Unnamed.
const RAMP_KEYS: [u32; 6] = [0x04F8_4A86, 0x0DFF_7A10, 0x16F6_2BAA, 0x1FF1_1B3C, 0xFB95_8E9F, 0xF292_BE09];
const RAMP_VALUES: [u32; 6] = [0x19DF_E035, 0x10D8_D0A3, 0x0BD1_8119, 0x02D6_B18F, 0xE6B2_242C, 0xEFB5_14BA];
/// How many texels 0x92eb0 writes into the water's ramp texture, and the step between their
/// keys (0x3a52e8: 1/127) and their scale (0x3a50e8: 255).
const RAMP_TEXELS: usize = 128;
const RAMP_STEP: f32 = 0.007_874_02;
/// The ramp's mode (FUN_00092df0 sets the `IRampSingle`'s vtable +0x34 to 4): Freelancer's
/// ease-in-out between keys (`ale::ease` 4).
const RAMP_EASE: u8 = 4;
/// Liquid surfaces are drawn as if this much nearer (bevy depth bias), over terrain just under them.
const LIQUID_DEPTH_BIAS: f32 = 1000.0;

/// BF_LavaMaterial's pixel shaders (FUN_00091bc0, FUN_00091e60; the combiners decoded by the
/// analyst, todo/146-liquids leads §6.2), on the texels as stored (t0 texture-0, t1 texture-1),
/// each fogged, none doubling: 0x27 t0 + t1; 0x28 lerp(t0, t1, t1.a), alpha t1.a; 0x29
/// t0 x t0.a + t1, alpha t0.a; 0x2a t0 + t1; 0x2b lerp(t0, t1 x v0, t1.a); 0x2c one layer as it
/// is. And the water's (0x92f70): 0x2f (t0 x color + t1 x color-1) / 2 x v0, alpha the ramp's.
pub const PS_ADD: u32 = 0x27;
pub const PS_OVER: u32 = 0x28;
pub const PS_SEE_THROUGH: u32 = 0x29;
pub const PS_SUM: u32 = 0x2A;
pub const PS_CRUST: u32 = 0x2B;
pub const PS_ONE: u32 = 0x2C;
pub const PS_WATER: u32 = 0x2F;
/// How a liquid's output is blended into the picture (the material's render states): none
/// (opaque), SRCALPHA / INVSRCALPHA, ONE / INVSRCALPHA, ONE / ONE.
pub const BLEND_NONE: u32 = 0;
pub const BLEND_ALPHA: u32 = 1;
pub const BLEND_PREMULTIPLIED: u32 = 2;
pub const BLEND_ADD: u32 = 3;

/// BF_LavaMaterial's passes by its `blend-mode` (+0x24), `blend-mode-1` (+0x34) and which of its
/// textures it has (FUN_00091fe0): (pixel shader, blending, layer) each.
///  - Both textures (FUN_00091bc0): blend-mode-1 2: 0x2c on texture-1, no blend state set; 0 / 0:
///    two passes (FUN_000920a0), texture-0 then texture-1 through 0x2c, each SRCALPHA /
///    INVSRCALPHA, the second at ZFUNC LESSEQUAL (m02_a's h_fa91cd3b); blend-mode 2: 0x2b for
///    blend-mode-1 0 (lava), 0x2a for 1 (sludge), else 0x2c (texture-0), no blend state; blend-mode
///    0: 0x29, ONE / INVSRCALPHA (m09 and m14's toxic waste); otherwise 0x28 (blend-mode-1 0) ONE /
///    INVSRCALPHA, or 0x27 ONE / ONE (m14_c's chloride).
///  - One texture (FUN_00091e60): 0x2c on it, blended by its own layer's mode: 0 SRCALPHA /
///    INVSRCALPHA, 1 ONE / ONE, anything else none (e13's h_eabb45fa, mode 2: opaque, answer-spec
///    Q11).
///  - Neither: nothing drawn (FUN_00091fe0 clears its draw bit).
///
/// "No blend state set" leaves the world pass's own: blending off (the state reset FUN_001ea890),
/// so opaque.
pub fn lava_passes(blend0: i64, blend1: i64, has0: bool, has1: bool) -> Vec<(u32, u32, u32)> {
    let own = |mode: i64| match mode {
        0 => BLEND_ALPHA,
        1 => BLEND_ADD,
        _ => BLEND_NONE,
    };
    match (has0, has1) {
        (false, false) => vec![],
        (true, false) => vec![(PS_ONE, own(blend0), 0)],
        (false, true) => vec![(PS_ONE, own(blend1), 1)],
        (true, true) => match (blend0, blend1) {
            (_, 2) => vec![(PS_ONE, BLEND_NONE, 1)],
            (0, 0) => vec![(PS_ONE, BLEND_ALPHA, 0), (PS_ONE, BLEND_ALPHA, 1)],
            (2, 0) => vec![(PS_CRUST, BLEND_NONE, 0)],
            (2, 1) => vec![(PS_SUM, BLEND_NONE, 0)],
            (2, _) => vec![(PS_ONE, BLEND_NONE, 0)],
            (0, _) => vec![(PS_SEE_THROUGH, BLEND_PREMULTIPLIED, 0)],
            (_, 0) => vec![(PS_OVER, BLEND_PREMULTIPLIED, 0)],
            _ => vec![(PS_ADD, BLEND_ADD, 0)],
        },
    }
}

/// The water's alpha ramp as the game makes it (#4): FUN_00092df0 builds an `IRampSingle` from
/// the material's six key / value pairs (`RAMP_KEYS`, `RAMP_VALUES`) in mode 4 (RAMP_EASE), and
/// 0x92eb0 fills the ramp texture with it, texel i = trunc(ramp(i x RAMP_STEP) x 255),
/// RAMP_TEXELS of them. The ramp past its first and last keys holds their values. Read this way
/// it gives the archives' own baked ramps byte for byte (sdm_e10's pond h_fa12ff06, sdm_e40's
/// pools' h_1efc6e62 and ocean's h_15a80001, A8 128 x 1; a straight line between keys is off by
/// up to 25): the ease-in-out is inferred from that match, the ramp class's evaluation wasn't
/// read.
pub fn water_ramp(keys: [f32; 6], values: [f32; 6]) -> [u8; RAMP_TEXELS] {
    let at = |x: f32| -> f32 {
        if x <= keys[0] {
            return values[0];
        }
        for k in 0..5 {
            if x <= keys[k + 1] {
                let f = if keys[k + 1] > keys[k] { (x - keys[k]) / (keys[k + 1] - keys[k]) } else { 1.0 };
                return values[k] + (values[k + 1] - values[k]) * crate::bf::ale::ease(RAMP_EASE, f);
            }
        }
        values[5]
    };
    let mut out = [0u8; RAMP_TEXELS];
    for (i, texel) in out.iter_mut().enumerate() {
        *texel = (at(i as f32 * RAMP_STEP) * 255.0).clamp(0.0, 255.0) as u8;
    }
    out
}

/// Water material `id`'s ramp (`water_ramp`) from its six key / value pairs (0 where one is
/// missing).
fn material_ramp(game: &Game, id: u32) -> [u8; RAMP_TEXELS] {
    let pairs = |names: [u32; 6]| names.map(|n| game.material_constant(id, n).and_then(|v| v.first().copied()).unwrap_or(0.0));
    water_ramp(pairs(RAMP_KEYS), pairs(RAMP_VALUES))
}

/// A texture's frames as one 2D array image, as stored (Rgba8Unorm: the console's combiners
/// take the texels' bytes as they are, so the shader's sums and products are on those values,
/// src/liquid.wgsl): an animated texture's (`Game::flipbooks`: each frame its own texture,
/// `Flipbook::frame_textures`, the water's shimmer h_e757ea7c) or a plain texture as one frame,
/// each with its mip chain, sampled past its edges as `material` says. With the frame count and
/// the texture's own frame rate (the animated texture's h_e6375a47, 30 on all of the data's; 0
/// for a plain one). None if a frame doesn't decode or the frames' sizes differ.
fn frames_image(game: &mut Game, images: &mut Assets<Image>, material: u32, texture: u32) -> Option<(Handle<Image>, u32, f32)> {
    let (names, fps) = match game.flipbooks.get(&texture) {
        Some(b) if !b.frame_textures.is_empty() => (b.frame_textures.clone(), b.fps),
        _ => (vec![texture], 0.0),
    };
    let frames: Vec<Mips> = names.iter().map(|&t| game.texture_mips(t)).collect::<Option<_>>()?;
    let top = (frames[0].top().w, frames[0].top().h);
    if frames.iter().any(|m| (m.top().w, m.top().h) != top) {
        return None;
    }
    // (every frame's levels that halve as wgpu wants, as `mip_image` keeps them)
    let levels = frames.iter().map(|m| m.levels.iter().enumerate()
        .take_while(|(n, l)| l.w == (top.0 >> n).max(1) && l.h == (top.1 >> n).max(1) && l.px.len() == (l.w * l.h * 4) as usize)
        .count().max(1)).min().unwrap_or(1);
    let mut img = Image::new_uninit(bevy::render::render_resource::Extent3d { width: top.0, height: top.1, depth_or_array_layers: frames.len() as u32 },
                                    bevy::render::render_resource::TextureDimension::D2, TextureFormat::Rgba8Unorm, RenderAssetUsages::default());
    img.texture_descriptor.mip_level_count = levels as u32;
    // (layer by layer, each with its levels: wgpu's layer-major order, bevy's upload)
    img.data = Some(frames.iter().flat_map(|m| m.levels[..levels].iter().flat_map(|l| l.px.iter().copied())).collect());
    img.texture_view_descriptor = Some(bevy::render::render_resource::TextureViewDescriptor {
        dimension: Some(bevy::render::render_resource::TextureViewDimension::D2Array),
        ..default()
    });
    img.sampler = bevy::image::ImageSampler::Descriptor(crate::scene::world_sampler(game.texture_address(material, texture)));
    Some((images.add(img), frames.len() as u32, fps))
}

/// The water's ramp image (`water_ramp`): white, its alpha the ramp, stored as is (linear), clamped
/// past its ends (0x93165: stage 2's ADDRESSU and ADDRESSV CLAMP).
fn ramp_image(images: &mut Assets<Image>, ramp: &[u8; RAMP_TEXELS]) -> Handle<Image> {
    let px: Vec<u8> = ramp.iter().flat_map(|&a| [255, 255, 255, a]).collect();
    images.add(mip_image(&Mips::single(RAMP_TEXELS as u32, 1, px), TextureFormat::Rgba8Unorm, [Address::Clamp; 2]))
}

/// The materials a liquid surface draws with, one per pass (see `LiquidMaterial`), if `id` is a
/// liquid material class's; `opaque_water`: a water surface whose ramp is 1 all over its mesh
/// (`spawn_level`: the ponds and pools, at model height 1), drawn opaque (the game blends it by
/// alpha 1: the same picture, and it writes depth as the game's does); `key` the level's lava v0
/// (`Level::objects_key`'s colour; black without one). Made once per (id, opaque_water)
/// (`cache`).
///
/// Water (BF_OceanMaterialBase, 0x92f70 with vertex program 0x45 and pixel shader 0x2f): its
/// layers at uv x 1 / (`scale-u`, `scale-v`) + frac(clock x (`translate-u`, `translate-v`) /
/// scale), and the same with the `-1` constants (c26, c27; the names and order answer-spec Q8);
/// `texture-1` (and `texture-0`, were it animated) plays at the material's `framerate-1`
/// (`framerate`), FUN_00092d10 giving each animator its rate (0x262680: the loop is frames /
/// rate, 34 frames: sdm_e10's pond 17 fps, 2 s; the pools 25; the ocean 30), looping on the game's
/// clock (answer-spec Q10); colour (t0 x `color` + t1 x `color-1`) / 2 x the vertex light, which
/// the shader takes from the level's lights (src/liquid.wgsl `water_light`); alpha the ramp at the
/// vertex's own height in its mesh (`water_mesh`), SRCALPHA / INVSRCALPHA (0x93165). No
/// reflection: no render target or reflection camera exists (leads §6.3), and take20 of #73
/// mirrors nothing in the e40 sea (spec §1.5).
///
/// BF_LavaMaterial (FUN_00091fe0, vertex program 0x42): each layer at uv x 1 / its
/// `texture-scale` (`-1`) + clock x its `translate-u`, `translate-v` (`-1`) (c25, c26: not divided
/// by the scale), the clock from its `lifetime` (h_0f85824e; parameter table 0x91a10:
/// texture-scale h_06262ee7 +0x18, translate h_fb0bff34 / h_e002ae8e +0x1c / +0x20, blend-mode
/// h_0f5ae13f +0x24, texture-scale-1 h_ff6226e8 +0x28, translate-1 h_0e41af5b / h_0e2b9302 +0x2c /
/// +0x30, blend-mode-1 h_f3c8bfa2 +0x34, lifetime +0x38), its passes by `lava_passes`, unlit
/// (no vertex light: pixel shader 0x2b's v0 is the constant `key`, FUN_00091fe0's slot 24). The
/// wrapper material's h_e59d69a0 (lava 60, sludge 200) is the stencil value its pixels write for
/// the game's glare (answer-spec Q4), not an opacity: written as the glare's key (`glare_key`,
/// `crate::glare`, #289).
///
/// The map editor's pools draw with these too (bf_play's play_editor_pools.rs, #186).
///
/// Test hooks: BF_LIQUID_TEX=<hex> puts one texture on every liquid layer; BF_LIQUID_DEBUG=1 draws
/// every liquid surface solid white; BF_LIQUID_LOG=1 prints each material's constants.
#[allow(clippy::too_many_arguments)]
pub fn liquid_materials(game: &mut Game, images: &mut Assets<Image>, liquids: &mut Assets<LiquidMaterial>,
                    cache: &mut HashMap<(u32, bool), Vec<Handle<LiquidMaterial>>>, id: u32, opaque_water: bool, key: [f32; 3]) -> Option<Vec<Handle<LiquidMaterial>>> {
    let ty = game.material_type(id);
    if ty != LIQUID_LAYERS && ty != LIQUID_WATER {
        return None;
    }
    if let Some(m) = cache.get(&(id, opaque_water)) {
        return Some(m.clone());
    }
    let water = ty == LIQUID_WATER;
    let num = |game: &Game, n: &str, or: f32| game.material_constant(id, h(n)).and_then(|v| v.first().copied()).unwrap_or(or);
    let colour = |game: &Game, n: &str| game.material_constant(id, h(n)).filter(|v| v.len() >= 3).map_or(Vec4::ONE, |v| Vec4::new(v[0], v[1], v[2], 1.0));
    let forced = std::env::var("BF_LIQUID_TEX").ok().and_then(|v| u32::from_str_radix(&v, 16).ok());
    // a layer's frames (`frames_image`), its count and rate; none for an empty slot
    let mut layer = |game: &mut Game, param: &str| game.material_param_texture(id, h(param)).filter(|&t| t != 0 && t != h(""))
        .map(|t| forced.unwrap_or(t)).and_then(|t| frames_image(game, images, id, t));
    let (l0, l1) = (layer(game, "texture-0"), layer(game, "texture-1"));
    let coords = |game: &Game, scale: [&str; 2], translate: [&str; 2]| {
        let inv = |n: &str| { let s = num(game, n, 1.0); if s.abs() > 1e-6 { 1.0 / s } else { 0.0 } };
        Vec4::new(inv(scale[0]), inv(scale[1]), num(game, translate[0], 0.0), num(game, translate[1], 0.0))
    };
    // (frame count, rate: the material's own for the water, FUN_00092d10; else the texture's)
    let anim = |l: &Option<(Handle<Image>, u32, f32)>, rate: Option<f32>, divided: bool|
        Vec4::new(l.as_ref().map_or(1.0, |x| x.1 as f32), rate.or(l.as_ref().map(|x| x.2)).unwrap_or(0.0), if divided { 1.0 } else { 0.0 }, 0.0);
    let mut params = LiquidParams { key: glare_key(game, id), ..default() };
    let (passes, start) = if water {
        params.coords0 = coords(game, ["scale-u", "scale-v"], ["translate-u", "translate-v"]);
        params.coords1 = coords(game, ["scale-u-1", "scale-v-1"], ["translate-u-1", "translate-v-1"]);
        params.anim0 = anim(&l0, Some(num(game, "framerate", 30.0)), true);
        params.anim1 = anim(&l1, Some(num(game, "framerate-1", 30.0)), true);
        params.color0 = colour(game, "color");
        params.color1 = colour(game, "color-1");
        (vec![(PS_WATER, if opaque_water { BLEND_NONE } else { BLEND_ALPHA }, 0)], 0.0)
    } else {
        params.coords0 = coords(game, ["texture-scale", "texture-scale"], ["translate-u", "translate-v"]);
        params.coords1 = coords(game, ["texture-scale-1", "texture-scale-1"], ["translate-u-1", "translate-v-1"]);
        params.anim0 = anim(&l0, None, false);
        params.anim1 = anim(&l1, None, false);
        params.color0 = Vec3::from(key).extend(1.0);
        let modes = (num(game, "blend-mode", 0.0) as i64, num(game, "blend-mode-1", 0.0) as i64);
        (lava_passes(modes.0, modes.1, l0.is_some(), l1.is_some()), num(game, "lifetime", 0.0))
    };
    let ramp = water.then(|| ramp_image(images, &material_ramp(game, id)));
    if std::env::var("BF_LIQUID_LOG").is_ok() {
        eprintln!("liquid material h_{id:08x} ({}): texture-0 {:x?} ({} frames) texture-1 {:x?} ({} frames), clock from {start}, passes {passes:x?} {params:?}",
                  if water { "water" } else { "BF_LavaMaterial" }, game.material_param_texture(id, h("texture-0")), params.anim0.x,
                  game.material_param_texture(id, h("texture-1")), params.anim1.x);
        // (the ramp made from the keys against the archive's own texture in the ramp's slot)
        if let Some(t) = game.material_param_texture(id, WATER_RAMP).filter(|_| water) {
            let made = material_ramp(game, id);
            let stored: Option<Vec<u8>> = game.texture_rgba(t).map(|(_, _, px)| px.chunks_exact(4).map(|p| p[3]).collect());
            let differ = stored.as_ref().map(|a| a.iter().zip(made.iter()).filter(|(x, y)| x != y).count());
            eprintln!("  ramp from its keys {:?}: the archive's h_{t:08x} differs in {differ:?} of {RAMP_TEXELS} texels", made.iter().step_by(8).collect::<Vec<_>>());
        }
    }
    // BF_LIQUID_DEBUG: every liquid surface solid white (where are they drawn?)
    let debug = std::env::var("BF_LIQUID_DEBUG").is_ok();
    let passes = if debug { vec![(0, BLEND_NONE, 0)] } else { passes };
    let made: Vec<Handle<LiquidMaterial>> = passes.iter().enumerate().map(|(k, &(shader, blend, layer))| {
        let surface = LiquidSurface {
            params: LiquidParams { shader, blend, layer, clock: start, ..params },
            layer0: l0.as_ref().map(|x| x.0.clone()),
            layer1: l1.as_ref().map(|x| x.0.clone()),
            ramp: ramp.clone(),
            start,
        };
        let base = StandardMaterial {
            alpha_mode: match blend {
                BLEND_ALPHA => AlphaMode::Blend,
                BLEND_PREMULTIPLIED => AlphaMode::Premultiplied,
                BLEND_ADD => AlphaMode::Add,
                _ => AlphaMode::Opaque,
            },
            // (Singe's lake lies on terrain painted with lava veins, centimetres under it: seen
            // low, the two fought and the terrain's veins showed through the lava; a second pass
            // sorts after the first, FUN_000920a0)
            depth_bias: LIQUID_DEPTH_BIAS + k as f32,
            // one-sided, as the game's CULLMODE is left at its default for them: take03 of #146
            // shows no lava surface from under it (26-41 s, the camera under the lava)
            double_sided: false,
            cull_mode: Some(bevy::render::render_resource::Face::Back),
            ..default()
        };
        liquids.add(LiquidMaterial { base, extension: surface })
    }).collect();
    cache.insert((id, opaque_water), made.clone());
    Some(made)
}

/// A water part's mesh as BF_OceanMaterialBase draws it (#4), from its shared mesh (`mesh_of`:
/// the geoset's own positions) and `node`, the part's world matrix (the object's and the part's):
/// every vertex at the node's world height, as vertex program 0x45 puts slot 28's y in place of
/// the vertex's world y (FUN_00093210 sets it to the draw's world matrix's translation y,
/// [matrix]+0x28), and the vertex's own height in the mesh (its model-space y, the ramp's
/// coordinate: stage 2's u) kept as the second uv. So sdm_e10's pond is drawn at 15.22 (its mesh
/// sits 1 m higher: model height 1), the e40 pools at 27.0-27.1 (the collision tops there), and
/// the e40 ocean at 22.10 while its collision's top is 23.10 (leads §6.3). The positions are put
/// back in the part's frame, so it stays under its object. None for a mesh without float
/// positions or a node that can't be inverted.
fn water_mesh(mesh: &Mesh, node: Mat4) -> Option<Mesh> {
    let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
    if node.determinant().abs() < 1e-9 {
        return None;
    }
    let back = node.inverse();
    let height = node.w_axis.y;
    let flat: Vec<[f32; 3]> = positions.iter().map(|&p| {
        let mut w = node.transform_point3(Vec3::from(p));
        w.y = height;
        back.transform_point3(w).to_array()
    }).collect();
    let own: Vec<[f32; 2]> = positions.iter().map(|p| [p[1], 0.0]).collect();
    let mut m = mesh.clone();
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, flat);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_1, own);
    Some(m)
}

/// Whether a water mesh's ramp is 1 all over it (`water_mesh`'s model heights, the ramp's texels
/// between the lowest and the highest, linearly sampled): the opaque ponds and pools.
fn water_opaque(mesh: &Mesh, ramp: &[u8; RAMP_TEXELS]) -> bool {
    let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return false };
    let (lo, hi) = positions.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
    ramp_full(ramp, lo, hi)
}

/// Whether `ramp` is 1 between model heights `lo` and `hi` (the texels a linear sample there reads):
/// `water_opaque`'s test. False for an empty span.
fn ramp_full(ramp: &[u8; RAMP_TEXELS], lo: f32, hi: f32) -> bool {
    if lo > hi {
        return false;
    }
    // (the texels a linear sample at those heights reads: u x 128 - 0.5, clamped)
    let texel = |u: f32| (u.clamp(0.0, 1.0) * RAMP_TEXELS as f32 - 0.5).clamp(0.0, (RAMP_TEXELS - 1) as f32);
    let (a, b) = (texel(lo).floor() as usize, texel(hi).ceil() as usize);
    ramp[a..=b.min(RAMP_TEXELS - 1)].iter().all(|&t| t == 255)
}

/// Whether water material `id`'s surface is opaque drawn with every vertex at model height `y` (its
/// ramp 1 there, `water_opaque`'s test, `material_ramp`): the map editor's pools (#186), each drawn
/// at its level surface's height in that surface's model (bf/liquids.rs `LiquidKind::model_height`).
pub fn water_opaque_at(game: &Game, id: u32, y: f32) -> bool {
    ramp_full(&material_ramp(game, id), y, y)
}

/// The light of a level's point lights `lamps` (`Level::lamps`) at `p` from every direction (linear
/// colour: each lamp's colour x `lamp_attenuation`), for what isn't a `LevelMaterial` (the
/// characters): the outdoor pair's lamps, as a character's light-usage is LU_OUTDOOR (535 of the 542
/// placed ones; FUN_0009f0b0 takes the lamps of its pair, `LevelLamp`), except those in `off`: the
/// lamps whose object has gone (their indices in `lamps`, #308: `lamp_off` for the materials). A lamp
/// in `moved` is where that says (bf_play's map editor moved the object it hangs on, #624:
/// `lamp_move` for the materials), the others where the level puts them. `others` are lamps that
/// aren't the level's and light the characters alone: those of the ships that stand on the map (#1016,
/// play_ships.rs `Ship::lamps`). What `off` and `moved` say isn't about them.
pub fn lamp_light_at<'a>(lamps: &'a [LevelLamp], off: &HashSet<usize>, moved: &HashMap<usize, Vec3>, others: impl Iterator<Item = &'a LevelLamp>, p: Vec3) -> Vec3 {
    if std::env::var("BF_NO_LAMPS").is_ok() {
        return Vec3::ZERO;
    }
    let own = lamps.iter().enumerate().filter(|(i, l)| l.outdoor && !off.contains(i)).map(|(i, l)| (l, *moved.get(&i).unwrap_or(&l.at)));
    own.chain(others.map(|l| (l, l.at))).filter_map(|(l, at)| {
        let d = at.distance(p);
        (d < l.range).then(|| Vec3::from(l.color.map(|c| Color::srgb(c, c, c).to_linear().red)) * lamp_attenuation(d, l.range))
    }).sum()
}

/// How much of a lamp's colour a surface `d` m from it takes, before N.L: 1 - (d / range)^2, 0 at
/// `range` and past it. The game's own: the terrain's and the scenery's lamp passes work it out
/// per pixel in pixel shaders 0x38 and 0x37 (vertex programs 0x51 and 0x50 hand them (p - lamp) /
/// (2 range) + 0.5 as a texture coordinate; the first combiner takes the dot product of
/// (2 t - 1) with itself, d^2 / range^2, and the second 1 minus it, clamped), and the skinned
/// meshes' vertex programs 0x1a-0x35 per vertex (1 - (d^2 x 1 / range^2), only where range >= d).
/// No 1 / d^2: a lamp's colour (0-1) is the most it ever adds, at the lamp itself. The light's
/// falloff kind (3 or 4 on every light-object) is not read by any of that code
/// (levels/point-lights.md "Point lights"). FUN_0009f0b0 and the dynamic gatherer 0x9ed80 weigh the
/// lamps for the sort that picks which three go in a pass by (1 - max(0, d - r) / range)^2 (r the
/// object's radius); that picks, it doesn't light.
pub fn lamp_attenuation(d: f32, range: f32) -> f32 {
    if range <= 0.0 || d >= range {
        return 0.0;
    }
    let x = d / range;
    1.0 - x * x
}

/// The level materials' light buffer (`light_buffer`, shared by all of a level's `LevelMaterial`s),
/// kept by `spawn_level` for what puts a lamp out later (`lamp_off`, #308).
#[derive(Resource)]
pub struct LevelLamps(pub Handle<ShaderStorageBuffer>);

/// Puts lamp `lamp` (its index in `Level::lamps`, and in `light_buffer`) out in `buffer`: its
/// colour zeroed, which `lamps.wgsl` then adds nothing for. The materials' bind groups hold the
/// buffer as it was prepared, so they're touched after (`touch_materials`). A lamp past the
/// buffer's end (BF_NO_LAMPS leaves them all out) is left.
pub fn lamp_off(buffer: &mut ShaderStorageBuffer, lamp: usize) {
    let at = LIGHTS_HEADER + LAMP_SIZE * lamp + LAMP_COLOUR;
    if let Some(bytes) = buffer.data.as_mut().and_then(|d| d.get_mut(at..at + 12)) {
        bytes.fill(0);
    }
}

/// Where a lamp's linear colour starts in its `light_buffer` record (lamps.wgsl `Lamp`: its place
/// and range, 16 bytes, then the colour).
const LAMP_COLOUR: usize = 16;

/// Puts lamp `lamp` (its index in `Level::lamps`, and in `light_buffer`) at `at` in `buffer`: its
/// record's place (lamps.wgsl `Lamp`: its first three floats), where bf_play's map editor has moved
/// the object it hangs on (#624, play_editor_follow.rs). The materials' bind groups hold the buffer
/// as it was prepared, so they're touched after, as for `lamp_off`. A lamp past the buffer's end
/// (BF_NO_LAMPS leaves them all out) is left.
pub fn lamp_move(buffer: &mut ShaderStorageBuffer, lamp: usize, at: Vec3) {
    let start = LIGHTS_HEADER + LAMP_SIZE * lamp;
    if let Some(bytes) = buffer.data.as_mut().and_then(|d| d.get_mut(start..start + 12)) {
        for (k, f) in at.to_array().into_iter().enumerate() {
            bytes[4 * k..4 * k + 4].copy_from_slice(&f.to_le_bytes());
        }
    }
}

/// `pair` as `light_buffer` lays out a pair (PAIR_BYTES: the indoor pair at 0, the outdoor one at
/// OUTDOOR_PAIR_AT): each light the way toward it (w 1) and its colour as `spawn_lighting` gives
/// bevy's (sRGB 0-1, x its strength), in linear terms, at most two, an empty slot zeroed. With a
/// level's own pair (`Level::pair`, toward = -`dir`, `LevelLight::lit_color`) the bytes
/// `light_buffer` wrote.
fn pair_bytes(pair: &[(Vec3, [f32; 3])]) -> Vec<u8> {
    let linear = |c: f32| Color::srgb(c, c, c).to_linear().red;
    let mut bytes = Vec::with_capacity(PAIR_BYTES);
    let floats = |b: &mut Vec<u8>, v: [f32; 4]| v.iter().for_each(|f| b.extend(f.to_le_bytes()));
    for k in 0..2 {
        floats(&mut bytes, pair.get(k).map_or([0.0; 4], |(to, _)| [to.x, to.y, to.z, 1.0]));
    }
    for k in 0..2 {
        floats(&mut bytes, pair.get(k).map_or([0.0; 4], |(_, c)| { let [r, g, b] = c.map(linear); [r, g, b, 0.0] }));
    }
    bytes
}

/// A light buffer's pairs and indoor ambient (`light_buffer`'s first LIGHTS_HEADER bytes: the
/// indoor pair, the outdoor one, the indoor ambient): None for a buffer too short to have them.
/// Two buffers made from one level's lights have the same; bf_play's map lighting finds the
/// buffers it puts its pairs in so (#704, #705).
pub fn pairs_of(buffer: &ShaderStorageBuffer) -> Option<&[u8]> {
    buffer.data.as_ref().and_then(|d| d.get(..LIGHTS_HEADER))
}

/// Puts `pair` in `buffer` as its outdoor pair (`pair_bytes`). What bf_play's map lighting does as
/// it changes bevy's directional lights (#704), so the indoor materials still find them (lamps.wgsl
/// `outdoor_light`) and swap them for the indoor pair; and, with the level's own pair, how it puts
/// the bytes back as `light_buffer` made them. The materials' bind groups hold the buffer as it was
/// prepared, so they're touched after (`touch_materials`).
pub fn outdoor_pair_into(buffer: &mut ShaderStorageBuffer, pair: &[(Vec3, [f32; 3])]) {
    let bytes = pair_bytes(pair);
    if let Some(d) = buffer.data.as_mut().and_then(|d| d.get_mut(OUTDOOR_PAIR_AT..OUTDOOR_PAIR_AT + PAIR_BYTES)) {
        d.copy_from_slice(&bytes);
    }
}

/// Puts `pair` in `buffer` as its indoor pair (`pair_bytes`) and `ambient` as its indoor ambient
/// (the linear colour bevy's `AmbientLight` would take for that sRGB colour at a brightness of 1, w
/// 1; None zeroes it: the indoor surfaces take the map's ambient, as the game's do). What bf_play's
/// map editor does with a map's indoor light (#705): the indoor surfaces (`indoor_lit`) swap the
/// outdoor pair for it (lamps.wgsl `indoor_swap`). With the level's own pair and None, the bytes
/// `light_buffer` wrote. Touch the materials after (`touch_materials`).
pub fn indoor_pair_into(buffer: &mut ShaderStorageBuffer, pair: &[(Vec3, [f32; 3])], ambient: Option<[f32; 3]>) {
    let mut bytes = pair_bytes(pair);
    let floats = |b: &mut Vec<u8>, v: [f32; 4]| v.iter().for_each(|f| b.extend(f.to_le_bytes()));
    floats(&mut bytes, ambient.map_or([0.0; 4], |c| { let l = Color::srgb(c[0], c[1], c[2]).to_linear(); [l.red, l.green, l.blue, 1.0] }));
    if let Some(d) = buffer.data.as_mut().and_then(|d| d.get_mut(..PAIR_BYTES)) {
        d.copy_from_slice(&bytes[..PAIR_BYTES]);
    }
    if let Some(d) = buffer.data.as_mut().and_then(|d| d.get_mut(INDOOR_AMBIENT_AT..LIGHTS_HEADER)) {
        d.copy_from_slice(&bytes[PAIR_BYTES..]);
    }
}

/// Marks every level material changed, so their bind groups are made again from the light
/// buffer as it stands (a changed `ShaderStorageBuffer` is sent to the GPU on its own, but the
/// bind groups made before keep the old buffer: with a lamp put out in the buffer alone, the
/// scenery stayed lit by it). Returns how many there are.
pub fn touch_materials(materials: &mut Assets<LevelMaterial>) -> usize {
    materials.iter_mut().count()
}

/// The level materials' lights (`Lamps`): `level`'s pairs and point lights, or none (the flat
/// test floor). What a map's scenery is lit by, the test tools' placed scenery too (#185).
pub fn lamps_of(level: Option<&Level>, buffers: &mut Assets<ShaderStorageBuffer>) -> Lamps {
    let buffer = match level {
        Some(l) => light_buffer(l),
        None => no_lights(),
    };
    Lamps { lamps: buffers.add(buffer), ..default() }
}

/// A light buffer with no lights in it (`light_buffer`'s layout: its pairs and indoor ambient
/// empty, one lamp that reaches nowhere, as a buffer can't be empty). bf_play's map editor gives
/// the flat test map's placed scenery one it keeps the floor's lights in (#705).
pub fn no_lights() -> ShaderStorageBuffer {
    ShaderStorageBuffer::new(&[0u8; LIGHTS_HEADER + LAMP_SIZE], RenderAssetUsages::default())
}

/// A pair in `light_buffer` (lamps.wgsl `Pairs`): its two directions and two colours, a vec4
/// each: 64 bytes.
const PAIR_BYTES: usize = 64;
/// Where the outdoor pair starts in `light_buffer` (after the indoor pair).
const OUTDOOR_PAIR_AT: usize = PAIR_BYTES;
/// Where the indoor ambient starts in `light_buffer` (after the two pairs): a vec4, the linear
/// colour with w 1 where bf_play's map editor set one (#705), zero otherwise. The game has none:
/// its indoor and outdoor surfaces share the view's ambient (c14, set once in FUN_000d9f00 at
/// 0xda19b, which vertex program 0x19 at 0x3cf840 adds to both pairs' light).
const INDOOR_AMBIENT_AT: usize = 2 * PAIR_BYTES;
/// `light_buffer`'s header (lamps.wgsl `Pairs`): the two pairs and the indoor ambient, 144 bytes.
const LIGHTS_HEADER: usize = INDOOR_AMBIENT_AT + 16;
/// A lamp in `light_buffer` (lamps.wgsl `Lamp`): its place and range, its linear colour and
/// falloff kind, its pairs and padding: 48 bytes.
const LAMP_SIZE: usize = 48;
/// A lamp's pairs in `light_buffer`, as the game's light keeps them in its +0x94: bit 1 the
/// indoor pair's (h_e02aba1c), bit 2 the outdoor pair's (h_1f416687).
const LAMP_INDOOR: u32 = 2;
const LAMP_OUTDOOR: u32 = 4;

/// The level's lights for `LevelMaterial`s (lamps.wgsl's `LevelLights`): first the pairs
/// (`Level::pair`), the indoor pair then the outdoor one, each slot the way toward its light (w 1
/// when there's one) then its linear colour (bevy's conversion of the sRGB colour
/// `spawn_lighting` gives it). The outdoor pair are bevy's directional lights: an indoor material
/// finds them by both (a vision light may come from the same way) and swaps them for the indoor
/// pair (lamps.wgsl `indoor_swap`). Then the indoor ambient, zero (the level's surfaces share its
/// ambient: INDOOR_AMBIENT_AT). Then per lamp its place, range, linear colour, falloff kind and
/// pairs (`LAMP_INDOOR`, `LAMP_OUTDOOR`); one lamp that reaches nowhere when there are none (or
/// BF_NO_LAMPS).
pub fn light_buffer(level: &Level) -> ShaderStorageBuffer {
    let linear = |c: f32| Color::srgb(c, c, c).to_linear().red;
    let mut bytes: Vec<u8> = Vec::with_capacity(LIGHTS_HEADER + LAMP_SIZE * level.lamps.len().max(1));
    let floats = |b: &mut Vec<u8>, v: &[f32]| v.iter().for_each(|f| b.extend(f.to_le_bytes()));
    let toward = |l: Option<&&LevelLight>| l.map_or([0.0; 4], |l| { let to = -l.dir; [to.x, to.y, to.z, 1.0] });
    let colour = |l: Option<&&LevelLight>| l.map_or([0.0; 4], |l| { let [r, g, b] = l.lit_color().map(linear); [r, g, b, 0.0] });
    for pair in [level.pair(true), level.pair(false)] {
        for k in 0..2 {
            floats(&mut bytes, &toward(pair.get(k)));
        }
        for k in 0..2 {
            floats(&mut bytes, &colour(pair.get(k)));
        }
    }
    with_lamps(bytes, &level.lamps)
}

/// A light buffer of `lamps` alone (`light_buffer`'s layout), its pairs and indoor ambient empty for
/// `outdoor_pair_into` and `indoor_pair_into` to fill: a ship with rooms has one in bf_play for each of its
/// spaces (#983, play_ships.rs), so that a lamp lights the space it hangs in and not the next.
pub fn lamp_buffer(lamps: &[LevelLamp]) -> ShaderStorageBuffer {
    with_lamps(vec![], lamps)
}

/// The light buffer whose pairs are `bytes` (the indoor ambient, and what else is missing of the header,
/// zero) and whose lamps are `lamps`: each its place, range, linear colour, falloff kind and pairs; one
/// that reaches nowhere when there are none (or BF_NO_LAMPS).
fn with_lamps(mut bytes: Vec<u8>, lamps: &[LevelLamp]) -> ShaderStorageBuffer {
    let linear = |c: f32| Color::srgb(c, c, c).to_linear().red;
    let floats = |b: &mut Vec<u8>, v: &[f32]| v.iter().for_each(|f| b.extend(f.to_le_bytes()));
    bytes.resize(LIGHTS_HEADER, 0);
    let mut n = 0;
    for l in lamps.iter().filter(|_| std::env::var("BF_NO_LAMPS").is_err()) {
        let [r, g, b] = l.color.map(linear);
        floats(&mut bytes, &[l.at.x, l.at.y, l.at.z, l.range, r, g, b, l.falloff as f32]);
        let pairs = (if l.indoor { LAMP_INDOOR } else { 0 }) | (if l.outdoor { LAMP_OUTDOOR } else { 0 });
        bytes.extend(pairs.to_le_bytes());
        bytes.resize(LIGHTS_HEADER + LAMP_SIZE * (n + 1), 0);
        n += 1;
    }
    if n == 0 {
        bytes.resize(LIGHTS_HEADER + LAMP_SIZE, 0);
    }
    ShaderStorageBuffer::new(&bytes, RenderAssetUsages::default())
}

/// Material types that are alpha-tested (grass, fences, grates, signs, cables); the others use
/// the texture's alpha for shine or glow.
pub const CUTOUT_TYPES: [u32; 2] = [0x02DC_A948, 0x1C5F_7AAB];
/// The glow shader: a colour texture (its alpha a shine mask) and a glow texture
/// (h_e01baa40) that lights itself: light strips and panels, lava cracks in rock. All 211 of
/// its materials have one.
const GLOW_SHADER: u32 = 0x0E76_58E4;
const GLOW_TEXTURE: u32 = 0xE01B_AA40;
/// Lit shader with a tinted glow (h_1df292a1, 851 materials): colour texture, glow texture
/// h_e01baa40 tinted by its constant of the same name, added as light. The gate panels' green
/// button (h_f87dca06: glow 0.276 0.914 0.220) is one.
const TINTED_GLOW_SHADER: u32 = 0x1DF2_92A1;
/// Untextured glow material (pickups' glass shells): a colour constant and the wrapper's opacity.
/// The self-lit shader (`self_lit`).
pub const GLOW_SHELL: u32 = 0xF539_FE8C;
/// The self-lit shader's constants that its render-state setup FUN_0008fd20 blends it by (its
/// name table 0x8fa50 gives their places): `blend-mode` h_0f5ae13f (+0x80: 1 adds the colour,
/// ONE / ONE), h_17aba73c (+0x6d: set, it's blended by its `alpha`), h_1a08f318 (+0x6e: set, it
/// isn't), h_18954f8d (+0x6c: set, both faces are drawn) and `alpha` (+0x7c). Every untextured
/// self-lit material of the 53 levels names all five.
const SELF_LIT_BLEND_MODE: u32 = 0x0F5A_E13F;
const SELF_LIT_BLENDED: u32 = 0x17AB_A73C;
const SELF_LIT_UNBLENDED: u32 = 0x1A08_F318;
const SELF_LIT_TWO_SIDED: u32 = ENABLE_TWO_SIDED;

/// `enable-two-sided` (h_18954f8d, its name recovered by hashing for #686's leads): the material
/// constant by which a material class draws both faces. Each class that reads it keeps it in a
/// byte of its own (the handlers in its constant map) and, when it's set, writes CULLMODE none
/// (0) to the render-state cache's slot [0x4698e0]+0xf0 before it draws. In the levels' materials
/// files it is set on 396 BF_CA (h_02dca948) and 63 BF_CAS (h_1c5f7aab) cut-outs, which are drawn
/// both faces anyway (`CUTOUT_TYPES`), the lit classes `two_sided` reads (#781) and 41 self-lit
/// ones (`SELF_LIT_TWO_SIDED`: the textured h_f8fdcbd7 in 39 levels' files, common's untextured
/// h_160c3f8b and h_17352565). The level path still culls the self-lit ones: `material` reads
/// neither `SelfLit::two_sided` nor a textured one's flag. They belong to #306.
pub const ENABLE_TWO_SIDED: u32 = 0x1895_4F8D;
/// Color-Specular-Bump (`BF_CSB_rtMaterial`, h_eae6073b, the most common scenery class): its
/// constant map keeps `enable-two-sided` in byte +0x58 (0x9dec1); 257 of its 2929 materials have
/// it set, on 40 levels (m01_a's spiral stairwell, sdm_e34's hangar roof).
const CSB_SHADER: u32 = 0xEAE6_073B;
/// Color-Specular (`BF_CS_rtMaterial`, h_e938eea6): `enable-two-sided` in byte +0x59 (0x9c941);
/// 194 of its 2538 materials have it set, on 42 levels and mp_common.
const CS_SHADER: u32 = 0xE938_EEA6;
/// Color (h_0eb77796, `BF_C_rtMaterial` by hashing the class name; its id is written at 0x95582):
/// `enable-two-sided` in byte +0x2c (0x9576d); 47 of its 102 entries in the materials files have it
/// set, all one untextured material, h_f5dacc2e (44 levels' files and three of mp_common's).
const COLOR_SHADER: u32 = 0x0EB7_7796;

/// How a two-sided scenery material lights its far face (`two_sided`). Both are the game's
/// pair-and-ambient light (the vertex programs' oD0 / oB0); the lamps (`lamps.wgsl`) light the far
/// face by the normal Bevy hands the shader, so a `Flipped` far face takes them by the turned
/// normal, where the game's lamp pass (program 0x50, `FUN_0009cc60`) works its lamps out against the
/// stored normal on both faces (and Color has none: its draw FUN_00095a10 returns at once in the
/// lamp pass). Not done: a follow-up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FarFace {
    /// lit as the near face, by the stored normal: Color-Specular-Bump's set-up (0x9dee0) writes
    /// CULLMODE none (0x9df4d) and nothing else, so two-sided lighting stays off and both faces
    /// take the front colours its program 0x18 lights against the stored normal (the program
    /// writes no back colours). Bevy: no culling, `double_sided` off, as the grass is drawn.
    StoredNormal,
    /// lit by the stored normal turned round: Color-Specular's set-up (`FUN_0009c960`, 0x9c9b4) and
    /// Color's (`FUN_00095810`, 0x95872) write CULLMODE none and TWOSIDEDLIGHTING on (the cache's
    /// slot +0x604: Xbox render state 0x8d by the slot table at 0x4069d8), and their vertex
    /// programs (0x19 and 2) light the back colours oB0 against -n. Bevy: no culling,
    /// `double_sided` on, which turns a back face's normal round.
    Flipped,
}

/// Whether scenery material `id` draws both faces, and how it lights the far one (`FarFace`): a
/// Color-Specular-Bump, Color-Specular or Color material with `enable-two-sided` set (#781). A
/// skin wrapper answers for the material it wraps (`Game::add_materials`). The cut-outs, which
/// read the same flag, are drawn both faces by their type (`material`). The self-lit class reads
/// it too (`self_lit_blend`), but the level path still culls those (#306).
pub fn two_sided(game: &Game, id: u32) -> Option<FarFace> {
    let set = game.material_constant(id, ENABLE_TWO_SIDED).and_then(|v| v.first().copied()).is_some_and(|v| v != 0.0);
    match game.material_type(id) {
        CSB_SHADER if set => Some(FarFace::StoredNormal),
        CS_SHADER | COLOR_SHADER if set => Some(FarFace::Flipped),
        _ => None,
    }
}

/// How the game blends an untextured self-lit material (`self_lit`, FUN_0008fd20).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SelfLitBlend {
    /// drawn as it is, z written: `blend-mode` not 1 with h_17aba73c clear and `alpha` 1 (nine of
    /// the levels' thirteen: the Sentry's lights, the medkits' crosses, lamps), or with h_1a08f318
    /// set
    Opaque,
    /// SRCALPHA / INVSRCALPHA by its `alpha`, without z-writes (the other four: common's glass
    /// shells, `alpha` 0.24 and 0.82)
    Alpha(f32),
    /// added, ONE / ONE (`blend-mode` 1: none untextured in the data)
    Add,
}

/// An untextured self-lit material as the game draws it (`self_lit`, #300).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfLit {
    /// its h_e01baa40 constant, as stored (sRGB): the colour drawn (see `self_lit`)
    pub colour: [f32; 3],
    pub blend: SelfLitBlend,
    /// both faces drawn (h_18954f8d)
    pub two_sided: bool,
    /// the glare key its wrapper's stencil value gives (`glare_key`): 50 / 255 on the Sentry's and
    /// the Sentry pickup's lights
    pub key: f32,
}

/// Material `id` as the game draws it, if it's an untextured self-lit one (GLOW_SHELL with no
/// h_e01baa40 texture, behind its wrapper): its render-state setup FUN_0008fd20 binds the default
/// white texture for a texture it hasn't (FUN_00062280) and pixel shader 0, texture x c0, so it's
/// its h_e01baa40 colour lit by nothing, blended by its constants (`SelfLitBlend`). The placed
/// Sentry's tips (h_0a08f6b5 -> h_f9761b6c: 0.757 0 0, the tutorial's takes 20 and 21 show them
/// saturated red) and the Sentry pickup's (h_031724e6 -> h_0ed4a3dd: 0.098 0.342 0.829) are
/// `blend-mode` 2, h_17aba73c 0, `alpha` 1: opaque, at full strength.
pub fn self_lit(game: &Game, id: u32) -> Option<SelfLit> {
    if game.material_texture(id).is_some() || game.material_type(id) != GLOW_SHELL {
        return None;
    }
    let colour = game.material_constant(id, GLOW_TEXTURE).filter(|c| c.len() >= 3).map_or(GLOW_SHELL_DEFAULT, |c| [c[0], c[1], c[2]]);
    let (blend, two_sided) = self_lit_blend(game, id);
    Some(SelfLit { colour, blend, two_sided, key: glare_key(game, id) })
}

/// How the self-lit shader blends material `id` and whether it draws both faces, by its constants as
/// its render-state setup FUN_0008fd20 reads them (`SelfLitBlend`, h_18954f8d): `self_lit`'s reading,
/// which holds for a textured one too (its texture x its h_e01baa40 colour, pixel shader 0). The Power
/// Blade's plane is one (#145, play_power_blade.rs: h_f978ce72, `alpha` 0.5, see-through).
pub fn self_lit_blend(game: &Game, id: u32) -> (SelfLitBlend, bool) {
    let num = |param: u32, or: f32| game.material_constant(id, param).and_then(|v| v.first().copied()).unwrap_or(or);
    let alpha = num(h("alpha"), 1.0);
    let blend = if num(SELF_LIT_BLEND_MODE, 0.0) == 1.0 {
        SelfLitBlend::Add
    } else if (num(SELF_LIT_BLENDED, 0.0) == 0.0 && alpha >= 1.0) || num(SELF_LIT_UNBLENDED, 0.0) != 0.0 {
        SelfLitBlend::Opaque
    } else {
        SelfLitBlend::Alpha(alpha)
    };
    (blend, num(SELF_LIT_TWO_SIDED, 0.0) != 0.0)
}

/// The colour of a self-lit material that names none (the demo's: a pale blue, as level_scene
/// drew one before #300; none of the data's lacks it).
const GLOW_SHELL_DEFAULT: [f32; 3] = [0.1, 0.35, 0.8];
/// A flat untextured glow (the medkit's cross, h_031724e6: a 12-vertex quad on the case's top,
/// wrapper opacity 50) isn't a see-through shell: it's drawn at full strength, as in
/// todo/medkits glow.png where the crosses are bright blue. Flat: thinner than this (m).
const GLOW_DECAL_FLAT: f32 = 0.005;
/// (the full-strength variant of a glow material, in the material cache)
const GLOW_DECAL_KEY: u32 = 0x61D0_DECA;

/// Whether `g` is a flat untextured glow (see GLOW_DECAL_FLAT).
pub fn is_glow_decal(game: &Game, g: &Geoset) -> bool {
    if game.material_texture(g.material).is_some() || game.material_type(g.material) != GLOW_SHELL || g.positions.is_empty() {
        return false;
    }
    let (lo, hi) = g.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(Vec3::from(*p)), h.max(Vec3::from(*p))));
    (hi - lo).min_element() < GLOW_DECAL_FLAT
}

/// A placed level object's root entity: its element (inventory-object, game-object, ...),
/// object type and its own name (what the level's triggers call it; 0 for one put down by the
/// test tools).
#[derive(Component, Clone, Copy)]
pub struct Placed {
    pub tag: u32,
    pub kind: u32,
    pub name: u32,
}

/// A level object's root entity (`spawn_level`): its place in `Level::objects`, the number the
/// arena gives its collision (`Tri::object`). What bf_play's map editor selects a level's own
/// object by (play_editor_select.rs, #187). The test tools' things have none.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelObject(pub u32);

/// A drawn part of a placed turret (#475): the name of the model part it belongs to (`WeaponPart::
/// name`), the part a joint of the turret's poses. The turret's parts are placed through their
/// joint chains at rest, each in the object's frame (not under the part it hangs from, as the
/// nodes of `part_nodes` are); bf_play's play_turrets.rs sets each one's Transform from its
/// turret's two hinges (`WeaponModel::chain_pose`).
#[derive(Component, Clone, Copy, Debug)]
pub struct ModelPart(pub u32);

/// A spawn-trigger's pickup template (an inventory-object or weapon-object its h_1299668b names,
/// #278): out of the world (FUN_000dfe90 takes it out as its trigger links), so hidden; its
/// entity is kept as the model the trigger's copies are made from (bf_play's
/// play_pickup_spawns.rs), placed where the level puts it. The level viewer (bf_level), which runs
/// no triggers, shows it there. The other templates aren't spawned at all (#230).
#[derive(Component)]
pub struct SpawnTemplate;

/// A door or gate, in level object order (the same order as `Arena::doors`): its leaves and how
/// long it takes to open (its archetype's animation: 1.21 s for sdm_e34's doors, 4.96 s for the
/// gate, 3.29 s for m09's Shrike doors). Its sounds are the level's sound-triggers' (bf_play's
/// play_sound_triggers.rs).
pub struct Door {
    /// the object's name (what the level's triggers call it)
    pub name: u32,
    /// the object's place in `Level::objects` (its root's `LevelObject`): what bf_play's map editor
    /// knows a door by (#622, #624)
    pub object: u32,
    pub centre: Vec3,
    pub leaves: Vec<Leaf>,
    pub duration: f32,
    /// the clips that move its leaves, in their order (`DoorClip`): each runs on a clock of its own
    /// (bf_play's play.rs `DoorState`), as each anim entry the level's anim-triggers play on the
    /// object plays one clip. A gate has one clip a leaf, and e34's, e23's and e16's start their two
    /// at different times (#262). Never empty: a door whose leaves no clip names has the one
    /// clip 0, which every entry plays.
    pub clips: Vec<DoorClip>,
}

/// One of a door's clips: its name (the animation archetype an anim entry names; 0 for the leaves
/// no clip names, which any entry moves) and how long it takes (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorClip {
    pub name: u32,
    pub duration: f32,
}

/// A door leaf: its entity, its place with its joint at rest (the door shut, as the level places
/// it: the joint's place in its parent's frame, `joint_place`, where the game's part sits until a
/// clip sets its joint: FUN_00235c00 gives a new joint a zero value) and how its clip moves it.
/// The entity is the leaf's geoset's, or for a part of a nested model (`part_nodes`) the part's
/// node, which the geosets of the part and everything that hangs from it are under.
pub struct Leaf {
    pub entity: Entity,
    pub closed: Transform,
    pub motion: LeafMotion,
    /// the clip that names its part and so moves it (`DoorClip::name`): its channel is that clip's;
    /// 0 when none does
    pub clip: u32,
}

/// How a door leaf moves. Its archetype's animation set (named as the archetype) has a clip per
/// door, or per leaf (the gates), with a target per moving part naming the channel that sets
/// its joint (FUN_00234dc0); FUN_00234f90 places the part from its joint by the joint's type.
#[derive(Clone, Debug)]
pub enum LeafMotion {
    /// A sliding joint (h_fd8f670c): `axis` (object frame) times its float channel, metres a
    /// frame of `interval` s (sdm_e34's doors and gates, the tutorial's); or `travel` m eased
    /// without one.
    Slide { axis: Vec3, travel: f32, curve: Vec<f32>, interval: f32 },
    /// A transform joint or a hinge, moved by its channel (`Animated`): m09's and m14's Shrike
    /// doors, m05's, m08's and e10's doors, m01's hatches, e10's ramp (a hinge).
    Animated(Animated),
}

/// Fallback opening time (s) of a door without an animation.
pub(crate) const DOOR_TIME: f32 = 0.8;

impl LeafMotion {
    /// How far a sliding leaf has slid `t` s into the opening (0 for the others).
    pub fn slide(&self, t: f32, duration: f32) -> f32 {
        let LeafMotion::Slide { travel, curve, interval, .. } = self else { return 0.0 };
        if curve.is_empty() {
            let k = (t / duration).clamp(0.0, 1.0);
            return travel * k * k * (3.0 - 2.0 * k);
        }
        let f = (t / interval.max(1e-3)).max(0.0);
        let i = (f as usize).min(curve.len() - 1);
        let j = (i + 1).min(curve.len() - 1);
        curve[i] + (curve[j] - curve[i]) * (f - i as f32).min(1.0)
    }

    /// Where a leaf that stands at `closed` when shut is in its object `t` s into the opening
    /// (`duration` s long): a sliding leaf slid along its axis, the others where their channel puts
    /// them (`Animated::pose`). A level's door's leaf moves so (`Leaf::pose`), and one's that the map
    /// editor placed (#725, door_rig.rs `RigLeaf::pose`).
    pub fn pose(&self, closed: &Transform, t: f32, duration: f32) -> Transform {
        match self {
            LeafMotion::Slide { axis, .. } => Transform { translation: closed.translation + *axis * self.slide(t, duration), ..*closed },
            LeafMotion::Animated(a) => {
                let (translation, rotation) = a.pose(t);
                Transform { translation, rotation, ..*closed }
            }
        }
    }
}

impl Leaf {
    /// How far a sliding leaf has slid `t` s into the opening (0 for the others).
    pub fn slide(&self, t: f32, duration: f32) -> f32 {
        self.motion.slide(t, duration)
    }

    /// The leaf's place in its object `t` s into the opening (`duration` s long, `LeafMotion::pose`).
    pub fn pose(&self, t: f32, duration: f32) -> Transform {
        self.motion.pose(&self.closed, t, duration)
    }

    /// How far the leaf is from its closed place `t` s into the opening (m) and how far it's
    /// turned (degrees), for the log.
    pub fn moved(&self, t: f32, duration: f32) -> (f32, f32) {
        let p = self.pose(t, duration);
        (p.translation.distance(self.closed.translation), p.rotation.angle_between(self.closed.rotation).to_degrees())
    }
}

/// A part on a transform joint or a hinge that a clip of its archetype moves
/// (`animated_parts`): its joint and the keys of the channel that moves it.
#[derive(Clone, Debug)]
pub struct Animated {
    pub joint: PartJoint,
    pub keys: AnimKeys,
    /// the clip whose channel it is (the first that names the part with one of the joint's kind)
    pub clip: u32,
}

/// A channel's keys, (time s from the clip's start, value), a sampled channel's frames alike
/// (character.rs `channel_xform_keys`, `channel_angle_keys`).
#[derive(Clone, Debug)]
pub enum AnimKeys {
    /// a transform joint's: translation and rotation
    Xform(Vec<(f32, Vec3, Quat)>),
    /// a hinge's: the angle, radians
    Angle(Vec<(f32, f32)>),
}

/// Where `t` falls among `n` keys at `time(k)`: the keys either side and how far from the first
/// to the second, as the channel readers find them (0x291630 keyed, FUN_00291060 sampled): the
/// first key before the first, the last from the last on.
fn key_span(n: usize, time: impl Fn(usize) -> f32, t: f32) -> (usize, usize, f32) {
    if n == 0 || t <= time(0) {
        return (0, 0, 0.0);
    }
    if t >= time(n - 1) {
        return (n - 1, n - 1, 0.0);
    }
    let i = (0..n).take_while(|&k| time(k) <= t).last().unwrap_or(0).min(n - 2);
    let (a, b) = (time(i), time(i + 1));
    (i, i + 1, ((t - a) / (b - a).max(1e-9)).clamp(0.0, 1.0))
}

impl Animated {
    /// The part's place `t` s into the clip (FUN_00234f90, by the joint's type), in its parent
    /// part's frame: the object's frame for a part on the root part, and the node of the part
    /// it hangs from for one on another (`part_nodes`: the parts under it move with it).
    /// - a transform joint (h_f35d5b3c): at its child-point plus the channel's translation,
    ///   turned by the channel's rotation after the joint's ORIENTATION. Between keys the
    ///   translation goes straight and the rotation by a normalised blend (0x2914d0 ->
    ///   FUN_00290720; FUN_00233b10, as glam's `Quat::lerp`).
    /// - a hinge (h_e94eb66a): turned by the channel's angle (between keys the short way round,
    ///   0x292230; then clamped to the joint's limits, FUN_00234dc0) about its axis
    ///   (FUN_0001fc70) after the ORIENTATION, with its child-point on its parent-point.
    pub fn pose(&self, t: f32) -> (Vec3, Quat) {
        let j = &self.joint;
        match &self.keys {
            AnimKeys::Xform(k) => {
                let (a, b, f) = key_span(k.len(), |i| k[i].0, t);
                let Some((ka, kb)) = k.get(a).zip(k.get(b)) else { return (j.child_point, j.orientation) };
                (j.child_point + ka.1.lerp(kb.1, f), ka.2.lerp(kb.2, f) * j.orientation)
            }
            AnimKeys::Angle(k) => {
                let (a, b, f) = key_span(k.len(), |i| k[i].0, t);
                let Some((&(_, va), &(_, vb))) = k.get(a).zip(k.get(b)) else { return (j.parent_point - j.orientation * j.child_point, j.orientation) };
                let d = vb - va;
                let vb = if d < -std::f32::consts::PI { vb + std::f32::consts::TAU } else if d > std::f32::consts::PI { vb - std::f32::consts::TAU } else { vb };
                // (up to the min, then down to the max, as FUN_00234dc0 takes them)
                let angle = (va + (vb - va) * f).max(j.limits.0).min(j.limits.1);
                // (FUN_0001fc70 divides by the axis' length: a hinge without one doesn't turn)
                let turn = j.axis.try_normalize().map_or(Quat::IDENTITY, |axis| Quat::from_axis_angle(axis, angle));
                let rotation = turn * j.orientation;
                (j.parent_point - rotation * j.child_point, rotation)
            }
        }
    }
}

/// The parts of archetype `arch` its clips move on transform joints and hinges, by part name:
/// each part on a joint of either type that a clip of its animation set (named as the archetype)
/// names with a channel of the joint's kind, a transform channel for a transform joint, an angle
/// one for a hinge (FUN_002340f0 plays no other on them), the first such clip's channel. A part
/// on a part that is moved or is itself on a joint (m09_b's AA gun h_0849d1d8: its gun on its
/// turning mount; m08_b's dish h_0f478d1c: its skin and struts h_ec5d3ae0 on the ribs h_e44f5a30
/// that the clip moves) goes with it: the models' parts hang in a tree, each in its parent's
/// frame (`part_nodes`, #483).
pub fn animated_parts(game: &Game, arch: u32) -> HashMap<u32, Animated> {
    let clips = game.anim_sets.get(&arch).map(|a| a.as_slice()).unwrap_or_default();
    let mut out = HashMap::new();
    if clips.is_empty() {
        return out;
    }
    for (name, joint) in WeaponModel::joints(game, arch) {
        let Some(joint) = joint.filter(|j| j.kind == TRANSFORM_JOINT || j.kind == HINGE_JOINT) else { continue };
        let keys = clips.iter().flat_map(|c| c.targets.iter().map(move |t| (c.name, t))).filter(|(_, t)| t.0 == name).find_map(|(clip, t)| match joint.kind {
            TRANSFORM_JOINT => game.channel_xform_keys(t.1).filter(|k| !k.is_empty()).map(|k| (clip, AnimKeys::Xform(k))),
            _ => game.channel_angle_keys(t.1).filter(|k| !k.is_empty()).map(|k| (clip, AnimKeys::Angle(k))),
        });
        let Some((clip, keys)) = keys else { continue };
        out.insert(name, Animated { joint, keys, clip });
    }
    out
}

/// How the level's anim-triggers play its placed objects (FUN_00204bb0: an OPERATE entry with
/// AC_PLAY or AC_RESUME plays its clip on the trigger's first object): the objects played once
/// (AM_FORWARD or AM_BACKWARD: the doors, which open and close) and those looped
/// (AM_FORWARD_LOOP or AM_BACKWARD_LOOP: m09's blade doors, the fans and other props of e01, e16,
/// e23, m03_a and the tutorial; the door survey's 217 looping-only objects). Of those with parts on
/// transform joints or hinges that their clips move (`animated_parts`) the demo plays the clips:
/// the played-once ones as doors, the looped ones as props that turn (#486). The oscillating
/// modes (2, 5) aren't run, and no level uses them.
#[derive(Default)]
pub struct Played {
    /// the objects some anim-trigger plays once
    once: HashSet<u32>,
    /// the objects some anim-trigger loops, with each entry that does
    looped: HashMap<u32, Vec<LoopEntry>>,
}

/// An anim entry that loops an object's clip (`Played::loops`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopEntry {
    /// the anim-trigger's name
    pub trigger: u32,
    /// the clip it plays (its animation-archetype)
    pub clip: u32,
    /// the entry's time-scale (+0x2c): how fast the clip's clock runs
    pub time_scale: f32,
    /// AM_BACKWARD_LOOP: the clip is sampled from its end to its start
    pub backward: bool,
    /// the signal the entry answers: 13 (FIRST_UPDATE) for 34 of the 50 loopers in the data, 0
    /// (ENTER_DETECTOR: e01's five, two of e16's, e23's seven) for 14 and 8 (TIMER_PULSE: two of
    /// m03_a's) for 2; BF_DOOR_LOG prints it
    pub signal: i64,
}

impl Played {
    /// What the level's anim-triggers play: each trigger's OPERATE entries with AC_PLAY or
    /// AC_RESUME (the two commands FUN_00204bb0 plays a clip for here), on its first object.
    pub fn of(level: &Level) -> Played {
        Played::of_triggers(&level.triggers)
    }

    /// `of` from a level file's triggers alone (`triggers::read`): the scenery scan has them and no
    /// `Level` (#1001, bf/pieces.rs).
    pub fn of_triggers(triggers: &[Trigger]) -> Played {
        let mut played = Played::default();
        for t in triggers.iter().filter(|t| matches!(t.class, Class::Anim)) {
            let Some(&object) = t.objects.first() else { continue };
            for e in t.entries.iter().filter(|e| e.action == act::OPERATE && [AC_PLAY, AC_RESUME].contains(&e.anim_command())) {
                if [AM_FORWARD, AM_BACKWARD].contains(&e.anim_mode()) {
                    played.once.insert(object);
                } else if e.anim_loops() {
                    let entry = LoopEntry { trigger: t.name, clip: e.anim_clip(), time_scale: e.time_scale(), backward: e.anim_mode() == AM_BACKWARD_LOOP, signal: e.signal };
                    played.looped.entry(object).or_default().push(entry);
                }
            }
        }
        played
    }

    /// The entries that loop object `name`'s clips, in the level's order.
    pub fn loops(&self, name: u32) -> &[LoopEntry] {
        self.looped.get(&name).map_or(&[], |v| v.as_slice())
    }

    /// Whether an anim-trigger plays object `name` once (it opens and closes: a door).
    pub fn is_played_once(&self, name: u32) -> bool {
        self.once.contains(&name)
    }

    /// Whether object `name`'s clips are only looped, never played once: a prop that turns, not a
    /// door. Its parts keep the collision they have as placed (its moving part's solid shape
    /// isn't one that opens: `Arena::new`).
    pub fn only_loops(&self, name: u32) -> bool {
        !self.is_played_once(name) && !self.loops(name).is_empty()
    }
}

/// Whether a placed object named `name` is a door, or a looping prop, by its transform and hinge
/// parts (`moving`: its archetype's `animated_parts`): it has some, and an anim-trigger plays it,
/// once or looped (`played`). `spawn_level` and `Arena::new` both number the doors by this and by
/// the sliding parts, so their lists line up (a looping prop is in both lists: the arena's flag
/// for it is never read, `Played::only_loops`).
pub fn animates(moving: &HashMap<u32, Animated>, played: &Played, name: u32) -> bool {
    !moving.is_empty() && (played.is_played_once(name) || !played.loops(name).is_empty())
}

/// Where archetype `arch`'s moving parts stand with its door open (#1001): for each part on its
/// root that a clip of its animation set moves, the part's place in the object's frame at the end of
/// that clip (where a level's door rests once its anim-trigger has played the clip forward,
/// FUN_00204bb0): a sliding leaf its float channel's last value along its joint's axis (as
/// `Leaf::pose`), a part on a transform joint or a hinge its channel's last key (`Animated::pose`).
/// Those parts and how they get there are door_rig.rs's (`door_rig::leaves`, #725). Empty for a model no
/// clip moves a root part of.
pub fn open_pose(game: &Game, arch: u32) -> Vec<(u32, Transform)> {
    crate::door_rig::leaves(game, arch).iter().map(|l| (l.name, l.pose(f32::INFINITY))).collect()
}

/// A sky layer: where the sky sits with the camera at the map's centre (its `<position>`), how
/// the sky turns (`SkySpin`) and its clock (s of game time since it was put up). The sky moves
/// along with the camera across the map (so its mountains stay on the horizon), not up and down;
/// the game's stays at its `<position>` (FUN_00177d50), a few degrees of horizon parallax across a
/// map. Its layers are drawn in order before everything else see-through (SKY_SORT).
#[derive(Component)]
pub struct SkyLayer {
    /// the sky's origin, its `<position>`
    pub at: Vec3,
    /// how the sky turns
    pub spin: SkySpin,
    /// s of game time on the sky's clock (`run`)
    pub time: f64,
}

impl SkyLayer {
    /// Its clock run by `dt` s of game time: the game turns the sky in the world step with the
    /// step's dt (FUN_00177ba0 from FUN_000d9a20), so it stops while the game's clock does.
    pub fn run(&mut self, dt: f32) {
        self.time += dt as f64;
    }
}

/// Keep the sky around the camera and turned by its clock (see `SkyLayer`, `SkySpin`); add it
/// to a level app's PostUpdate, before the transforms propagate. The whole model turns about the
/// sky's origin (FUN_00177ba0 sets the instance's frame, FUN_00177d50 draws it at its position):
/// every layer's mesh is in the model's frame at that origin, so the layers stay together as the
/// sky tumbles (m09, m14, mp3).
///
/// The sky is centred on this frame's camera (#485): the camera's `Transform`, which the cameras
/// set in Update or, the turret's view, in `TurretUpdate` (both before PostUpdate), is its place now;
/// its `GlobalTransform` is the frame before's until the propagation after this system, so the frame after a cut drew the sky around the old camera
/// (86 m away on #476's turret cut; no take shows the clouds jumping). The play app has a second
/// `Camera3d`, a child of the main one at the same place (the order the two come in varies), so a
/// camera without a parent is the one read, by its local place; a camera with a parent has no usable
/// local place, so one alone is read by its global. A camera drawing off screen (the editor's
/// thumbnails, `crate::scene::OffscreenView`, #521) is never read.
pub fn follow_sky(camera: Query<(&Transform, &GlobalTransform, Option<&ChildOf>), (With<Camera3d>, Without<crate::scene::OffscreenView>)>,
                  mut sky: Query<(&SkyLayer, &mut Transform), Without<Camera3d>>) {
    let root = camera.iter().find(|c| c.2.is_none()).map(|c| c.0.translation);
    let Some(eye) = root.or_else(|| camera.iter().next().map(|c| c.1.translation())) else { return };
    for (s, mut tr) in &mut sky {
        tr.translation = s.at + Vec3::new(eye.x, 0.0, eye.z);
        tr.rotation = s.spin.rotation(s.time);
    }
}

/// The camera's look, as the console drew it: no tone mapping, an exposure at which a light of
/// 1.0 (a white directional light of PI lux, or ambient brightness 1) shows a texture as it is
/// (Bevy scales light by 1 / (1.2 x 2^ev100)), and the glare over the keyed surfaces
/// (`crate::glare`, #289).
pub fn console_look() -> (bevy::core_pipeline::tonemapping::Tonemapping, bevy::render::camera::Exposure, crate::glare::Glare) {
    (bevy::core_pipeline::tonemapping::Tonemapping::None, bevy::render::camera::Exposure { ev100: (1.0f32 / 1.2).log2() },
     crate::glare::Glare::default())
}

/// A lamp's luminous power as a bevy point light: 4 pi lumens, so that its colour times its
/// intensity over 4 pi (what bevy hands the shader as the light's colour) is the lamp's colour
/// itself, which src/lighting.wgsl takes as `colour x lamp_attenuation x N.L`.
pub const LAMP_LUMENS: f32 = 4.0 * std::f32::consts::PI;
/// The shortest range a lamp is given (m): the game lights a light effect's lamp only while its
/// range is above 0.1 (FUN_0021d270, `lamp_lit`), and bevy wants a range above 0.
pub const LAMP_MIN_RANGE: f32 = 0.1;
/// The least the squared length of a light effect's colour may be for its lamp to be lit
/// (0x3a54f0, FUN_0021d270): 0.000361, a colour of length 0.019.
pub const LAMP_MIN_COLOUR_SQUARED: f32 = 0.000361;

/// Whether the game lights a light effect's lamp at this range and colour (FUN_0021d270, after
/// it takes the appearance's values into the light-object: the range above 0.1 (0x3a4ff0) and the
/// colour's squared length above 0.000361 (0x3a54f0); also the world's load measure under 1,
/// which the demo takes as 0 everywhere). An unlit lamp adds nothing.
pub fn lamp_lit(range: f32, colour: [f32; 3]) -> bool {
    range > LAMP_MIN_RANGE && colour.iter().map(|c| c * c).sum::<f32>() > LAMP_MIN_COLOUR_SQUARED
}

/// A lamp as a bevy point light, for the effects' lights: `colour` (0-1 a channel, the values the
/// game keeps, taken to linear light as the level's lamps' are in `light_buffer`) and `range` m.
/// Bevy's lighting module is replaced by src/lighting.wgsl (`plugin`), whose point light is the
/// game's lamp (colour x `lamp_attenuation` x N.L, diffuse only), not a physical one; the
/// intensity (`LAMP_LUMENS`) makes the light's colour the lamp's. Before #272 these were physical
/// lights (30000 lumens per unit of colour x alpha x size, scaled for the exposure) falling off as
/// 1 / d^2, which burnt whatever stood near them out to a flat disc (e01's barrel fire).
pub fn lamp_light(colour: [f32; 3], range: f32) -> PointLight {
    let [r, g, b] = colour.map(|c| c.clamp(0.0, 1.0));
    PointLight { color: Color::srgb(r, g, b), intensity: LAMP_LUMENS, range: range.max(LAMP_MIN_RANGE), radius: 0.0, shadows_enabled: false, ..default() }
}

/// The lamp a bevy point light stands for (`lamp_light`): its linear colour, the light's colour
/// times its intensity over 4 pi.
pub fn lamp_colour(light: &PointLight) -> Vec3 {
    let c = light.color.to_linear();
    Vec3::new(c.red, c.green, c.blue) * (light.intensity / LAMP_LUMENS)
}

/// A sky layer's sort distance (its material's `depth_bias`, +10 for each layer after the
/// first; its depth-test bias stays 0, `Lamps::layer_bias`): bevy draws the see-through meshes
/// back to front by their origin's depth in the view plus that bias, and this puts the sky's
/// first of all of them, before the terrain's layers (TERRAIN_LAYER_SORT), in the mesh's order
/// whatever the camera's pitch. The game draws the sky first in a camera's render (FUN_000d9f00
/// runs FUN_00177d50 before the terrain, FUN_001f5600, and the object lists), so the world drawn
/// after it lies over it everywhere. The demo used to sort the layers by their origins alone,
/// stacked 1000 m apart straight above the camera: with the camera level or looking down those
/// lay on the view's plane or behind it, so a blended layer was drawn after every see-through
/// thing in front of the camera and painted over it wherever no solid surface stood behind it.
/// sdm_e13's embers (slava-fuzz, #290) showed only where the ground or the lava lay behind
/// them, cut off along the skyline, and came back with the camera pitched up; the layers' own
/// order turned over with the pitch too.
const SKY_SORT: f32 = -2.0e6;

/// The level's own lighting (instead of a made-up sun): the outdoor pair (`Level::pair`) as
/// directional lights, and the object ambient. The game lights each surface texture x (ambient
/// + one light's colour x N.L + the other's) in gamma space (vertex program 0x19: oD0 = the
/// material's ambient x c14 + (max(0, n.c16) c17 + max(0, n.c18) c19) x its colour, with oB0 the
/// same for the back face), so the colours (x the lights' strength, `LevelLight::lit_color`) are
/// given as sRGB (Bevy works in linear light) at an illuminance of PI (see `console_look`). The
/// outdoor pair lights characters (LU_OUTDOOR) and the scenery placed outdoors; the scenery
/// placed indoors takes the indoor pair in its own shader (`Lamps::indoor`). The game's lights
/// cast no shadow; here the brightest of the pair (by its colour's luma) casts the characters'
/// (`shadow_light`). A level with no directional light at all gets a made-up sun; one with no
/// outdoor pair (mp2: both its lights are indoor) none.
pub fn spawn_lighting(commands: &mut Commands, level: &Level) {
    let pair = level.pair(false);
    let shadow = shadow_light(&pair);
    for (i, l) in pair.iter().enumerate() {
        let [r, g, b] = l.lit_color();
        let at = Transform::default().looking_to(l.dir.normalize_or(Vec3::NEG_Y), Vec3::Y);
        commands.spawn((DirectionalLight { illuminance: std::f32::consts::PI, color: Color::srgb(r, g, b), shadows_enabled: shadow == Some(i), ..default() },
                        at, Name::new(format!("outdoor light h_{:08x}", l.name))));
    }
    if level.lights.is_empty() {
        commands.spawn((DirectionalLight { illuminance: std::f32::consts::PI, color: Color::srgb(0.85, 0.85, 0.8), shadows_enabled: true, ..default() },
                        Transform::default().looking_to(Vec3::new(-0.45, -0.75, -0.35), Vec3::Y)));
    }
    let [r, g, b] = level.ambient;
    commands.insert_resource(AmbientLight { color: Color::srgb(r, g, b), brightness: 1.0, ..default() });
    if std::env::var("BF_LIGHT_LOG").is_ok() {
        log_lights(level, shadow.and_then(|i| pair.get(i)).map(|l| l.name));
    }
    // (the point lights are the level materials' own: see `LevelMaterial`)
}

/// Which light of a level's outdoor pair (`Level::pair`) casts the characters' shadows, by its
/// index (`spawn_lighting`; bf_play's map lighting gives it back with the level's own lighting,
/// #704): the brightest, by `luma` of its colour (the last of equals). The game's own lights cast
/// none (FUN_000dcc10 hands the shaders a direction and a colour, nothing else): the demo keeps
/// one for the characters, a choice.
pub fn shadow_light(pair: &[&LevelLight]) -> Option<usize> {
    pair.iter().enumerate().max_by(|a, b| luma(a.1.lit_color()).total_cmp(&luma(b.1.lit_color()))).map(|(i, _)| i)
}

/// A colour's luma (Rec. 601, as the game's glare measures a picture's, FUN_000e5f60): how
/// `shadow_light` weighs the pair's lights.
fn luma(c: [f32; 3]) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

/// BF_LIGHT_LOG: every light-object of the level with its type and kind, the two pairs, the
/// ambients, and the light-objects that aren't drawn.
fn log_lights(level: &Level, shadow: Option<u32>) {
    let flags = |indoor: bool, outdoor: bool| match (indoor, outdoor) {
        (true, true) => "indoor+outdoor",
        (true, false) => "indoor",
        (false, true) => "outdoor",
        (false, false) => "no pair",
    };
    eprintln!("lights: {} directional, {} point, {} not drawn", level.lights.len(), level.lamps.len(), level.other_lights.len());
    for l in &level.lights {
        let to = -l.dir;
        eprintln!("  directional h_{:08x} type h_{:08x}  {:14}  colour {:.2} {:.2} {:.2} x {:.3}  toward {:5.2} {:5.2} {:5.2}{}", l.name, l.kind,
                  flags(l.indoor, l.outdoor), l.color[0], l.color[1], l.color[2], l.strength, to.x, to.y, to.z,
                  if shadow == Some(l.name) { "  (casts the characters' shadow)" } else { "" });
    }
    for l in &level.lamps {
        eprintln!("  point h_{:08x} type h_{:08x}  {:14}  at {:7.1} {:6.1} {:7.1}  colour {:.2} {:.2} {:.2}  range {:4.1}  falloff {}",
                  l.name, l.kind, flags(l.indoor, l.outdoor), l.at.x, l.at.y, l.at.z, l.color[0], l.color[1], l.color[2], l.range, l.falloff);
    }
    for l in &level.other_lights {
        eprintln!("  not drawn h_{:08x} type h_{:08x}: {}", l.name, l.kind, l.why);
    }
    let names = |indoor: bool| level.pair(indoor).iter().map(|l| format!("h_{:08x}", l.name)).collect::<Vec<_>>().join(" ");
    eprintln!("  outdoor pair: [{}]  indoor pair: [{}]", names(false), names(true));
    let slots = |indoor: bool| level.slots(indoor).map(|l| l.map_or("-".to_string(), |l| format!("h_{:08x}", l.name))).join(" / ");
    eprintln!("  slots 0 / 1 (FUN_000dcc10): outdoor {}, indoor {} (the outdoor slot 0 lights the terrain's bump map and is the lava's v0)",
              slots(false), slots(true));
    let [o, c, t] = [level.ambient, level.character_ambient, level.terrain_ambient];
    eprintln!("  ambient: object {:.3} {:.3} {:.3}, character {:.3} {:.3} {:.3} (not drawn: characters take the object's), terrain {:.3} {:.3} {:.3}",
              o[0], o[1], o[2], c[0], c[1], c[2], t[0], t[1], t[2]);
}

/// How the baked terrain light map lies on the grid (see `Level::baked_light`): blocks row by
/// row, cells row by row, x and z increasing; found by correlating it with the terrain's own
/// slope lighting (sdm_e34 0.26, sdm_m03 0.39; every other orientation near 0).
const TERRAIN_LIGHT_ORIENTATION: u8 = 0;

/// How much dimmer the terrain's lights are than the objects' (per channel, at most 1), for a
/// terrain without a baked light map (none of the game's 54 levels): its materials are tinted by
/// it, as bevy's directional lights light everything. Read as before #143: the terrain's light is
/// the brightest of the lights marked h_e02aba1c, the objects' the brightest of the outdoor pair
/// (the code shows h_e02aba1c is the indoor pair's mark; what lights the terrain is #181's).
fn terrain_tint(level: &Level) -> Color {
    let brightest = |l: &mut dyn Iterator<Item = &LevelLight>| l.max_by(|a, b| luma(a.color).total_cmp(&luma(b.color))).map(|l| l.color);
    match (brightest(&mut level.lights.iter().filter(|l| l.indoor)), brightest(&mut level.pair(false).into_iter())) {
        (Some(t), Some(o)) => Color::srgb((t[0] / o[0].max(0.01)).min(1.0), (t[1] / o[1].max(0.01)).min(1.0), (t[2] / o[2].max(0.01)).min(1.0)),
        _ => Color::WHITE,
    }
}

/// The colour of the lights marked h_e02aba1c with the terrain's ambient (read as the terrain's
/// own lights before #143; the code shows they're the indoor pair, and the terrain's light is
/// #181's), scaled to unit brightness and given in linear terms: the baked light map says how
/// bright the ground is; these lights give it their hue. (Bulgar's are blue-grey: 0.44 0.57
/// 0.65, ambient 0.13 0.16 0.24 - the captures' ground is grey, not sand-brown.) Kept as it was
/// calibrated (TERRAIN_HUE).
fn terrain_hue(level: &Level) -> [f32; 3] {
    let mut c = level.terrain_ambient;
    for l in level.lights.iter().filter(|l| l.indoor) {
        for k in 0..3 {
            c[k] += l.color[k];
        }
    }
    let lum = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    if lum < 1e-3 {
        return [1.0; 3];
    }
    c.map(|v| (1.0 + TERRAIN_HUE * (v / lum - 1.0)).powf(2.2))
}

/// How much of the terrain lights' hue the ground takes (1: all). Calibrated on a capture of
/// Bulgar's gate: its ground measures 73 81 79 where the untinted sand was 79 74 64.
const TERRAIN_HUE: f32 = 0.6;

/// Whether a geoset is drawn: placeholder meshes (power-ups' cube) name a material no level
/// defines; the game draws nothing for them.
pub fn visible(game: &Game, g: &Geoset) -> bool {
    game.has_material(g.material)
}

/// A texture repeating past its edges, with its mip levels (`scene::mip_image`).
fn image(images: &mut Assets<Image>, mips: &Mips) -> Handle<Image> {
    image_with(images, mips, [Address::Wrap; 2])
}

/// A texture sampled past its edges as its material says (`Game::texture_address`), with its
/// mip levels (`scene::mip_image`).
fn image_with(images: &mut Assets<Image>, mips: &Mips, address: [Address; 2]) -> Handle<Image> {
    images.add(mip_image(mips, TextureFormat::Rgba8UnormSrgb, address))
}

/// A level material: its colour texture; for the cut-out types (and `cutout`) the texture's
/// alpha, or its "alpha" texture's, cuts it out (a terrain layer's "alpha" is its blend mask).
/// Back faces are culled, but for the cut-outs, and for a lit class's material that has
/// `enable-two-sided` (`two_sided`, #781). The map editor's paint makes its ground textures' with
/// it too (#195, play_editor_paint.rs).
pub fn material(game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<LevelMaterial>, lamps: &Lamps,
            cache: &mut HashMap<u32, Handle<LevelMaterial>>, id: u32, unlit: bool, cutout: bool) -> Handle<LevelMaterial> {
    if let Some(m) = cache.get(&id) {
        return m.clone();
    }
    let mut mat = StandardMaterial { base_color: Color::srgb(0.6, 0.6, 0.6), perceptual_roughness: 0.9, reflectance: 0.2,
                                     unlit, fog_enabled: !unlit, ..default() };
    // untextured glow shells (pickups' glass): their glow colour, see-through by the wrapper's
    // opacity, added to the picture. (Not the game's rule, `self_lit`, which the models' materials
    // follow since #300: the wrapper's value is the glare key, and nine of the thirteen such
    // materials are opaque, the Sentry pickup's lights among them, but also big planes on e01,
    // m01_a, m01_b, m02_b, mp6, mp7 and sdm_e01 that no take shows yet)
    if let Some(s) = self_lit(game, id) {
        let a = game.material_constant(id, H_WRAP_ALPHA).and_then(|a| a.first().copied()).unwrap_or(255.0) / 255.0;
        mat.base_color = Color::srgba(s.colour[0], s.colour[1], s.colour[2], a);
        mat.alpha_mode = AlphaMode::Add;
        mat.unlit = true;
    }
    let kind = game.material_type(id);
    if kind == GLOW_SHADER || kind == TINTED_GLOW_SHADER {
        if let Some(t) = game.material_param_texture(id, GLOW_TEXTURE) {
            let address = game.texture_address(id, t);
            let tint = match kind {
                TINTED_GLOW_SHADER => game.material_constant(id, GLOW_TEXTURE).filter(|c| c.len() >= 3)
                    .map_or(LinearRgba::WHITE, |c| Color::srgb(c[0], c[1], c[2]).into()),
                _ => LinearRgba::WHITE,
            };
            if let Some(mips) = game.texture_mips(t) {
                mat.emissive = tint;
                mat.emissive_texture = Some(image_with(images, &mips, address));
            }
        }
    }
    if std::env::var("BF_MAT_LOG").is_ok() {
        let tex = game.material_texture(id);
        let avg = tex.and_then(|t| game.texture_rgba(t)).map(|(w, h, px)| {
            let n = (w * h) as f32;
            let s = px.chunks_exact(4).fold([0f32; 4], |a, p| [a[0] + p[0] as f32, a[1] + p[1] as f32, a[2] + p[2] as f32, a[3] + p[3] as f32]);
            (w, h, s.map(|v| (v / n) as u8))
        });
        // (#781: `enable-two-sided` as the material has it, and how it's drawn, `two_sided`: None
        // culls back faces unless it's a cut-out; a self-lit one with the flag is still culled
        // here, #306)
        eprintln!("material h_{id:08x} type h_{:08x} texture {:x?} alpha {:x?} {:?} glow {:?} wrap alpha {:?} two-sided {:?} {:?}", game.material_type(id), tex,
                  game.material_alpha_texture(id), avg, game.material_constant(id, GLOW_TEXTURE), game.material_constant(id, H_WRAP_ALPHA),
                  game.material_constant(id, ENABLE_TWO_SIDED), two_sided(game, id));
    }
    let address = game.material_texture(id).map_or_else(Default::default, |t| game.texture_address(id, t));
    if let Some(mut mips) = game.material_texture(id).and_then(|t| game.texture_mips(t)) {
        if cutout && CUTOUT_TYPES.contains(&game.material_type(id)) {
            if let Some(alpha) = game.material_alpha_texture(id).and_then(|a| game.texture_mips(a)) {
                mips.take_alpha(&alpha);
            }
            mat.alpha_mode = AlphaMode::Mask(0.5);
            mat.double_sided = true;
            mat.cull_mode = None;
        } else {
            mips.map_texels(|p| p[3] = 255);
        }
        mat.base_color = Color::WHITE;
        mat.base_color_texture = Some(image_with(images, &mips, address));
        // a self-lit shell with a picture (its h_e01baa40): added to the scene, like the
        // untextured ones
        if game.material_type(id) == GLOW_SHELL {
            let a = game.material_constant(id, H_WRAP_ALPHA).and_then(|a| a.first().copied()).unwrap_or(255.0) / 255.0;
            mat.base_color = Color::srgba(1.0, 1.0, 1.0, a);
            mat.alpha_mode = AlphaMode::Add;
            mat.unlit = true;
        }
    }
    // both faces of a lit class's material with `enable-two-sided` (#781: m01_a's stairwell
    // platforms, whose stored normals point down, were culled seen from above), the far one lit
    // as its class lights it (`FarFace`)
    if let Some(far) = two_sided(game, id) {
        mat.cull_mode = None;
        mat.double_sided = far == FarFace::Flipped;
    }
    let h = materials.add(LevelMaterial { base: mat, extension: lamps.clone() });
    cache.insert(id, h.clone());
    h
}

/// Grass: see-through cards (a cut-out material) standing upright with their normals lying
/// flat (Bulgar's clumps: every normal's y is 0). Lit by those, the cards caught almost none of
/// the high key light and their backs none at all: black. Like most games' grass they're lit as
/// the ground under them is, by normals pointing up (`upright_normals`).
fn is_grass(game: &Game, g: &Geoset) -> bool {
    CUTOUT_TYPES.contains(&game.material_type(g.material)) && !g.normals.is_empty()
        && g.normals.iter().all(|n| n[1].abs() < GRASS_FLAT)
}

/// How far from flat a grass card's normals may lean (|y|), see `is_grass`.
const GRASS_FLAT: f32 = 0.1;
/// (the grass variant of a material, in the material cache)
const GRASS_KEY: u32 = 0x6752_A55E;

fn upright_normals(g: &Geoset) -> Geoset {
    Geoset { normals: vec![[0.0, 1.0, 0.0]; g.normals.len()], positions: g.positions.clone(), uvs: g.uvs.clone(), joints: g.joints.clone(),
             weights: g.weights.clone(), indices: g.indices.clone(), material: g.material, indoor: g.indoor, frames: g.frames.clone() }
}

/// `flip`: reverse the winding (terrain triangles face the other way from objects'). Otherwise
/// each triangle is wound to face along its vertices' normals: mirrored meshes (same index order,
/// mirrored positions) would otherwise be culled from the front.
fn mesh_of(g: &Geoset, colors: Option<Vec<[f32; 4]>>, lift: f32, flip: bool) -> Mesh {
    let positions: Vec<[f32; 3]> = g.positions.iter().map(|p| [p[0], p[1] + lift, p[2]]).collect();
    let mut indices = g.indices.clone();
    if flip {
        indices.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    } else if g.normals.len() == g.positions.len() {
        for t in indices.chunks_exact_mut(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(g.positions[i as usize]));
            let n: Vec3 = [t[0], t[1], t[2]].iter().map(|&i| Vec3::from(g.normals[i as usize])).sum();
            if (b - a).cross(c - a).dot(n) < 0.0 {
                t.swap(1, 2);
            }
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, g.normals.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, g.uvs.clone())
        .with_inserted_indices(Indices::U32(indices));
    if let Some(c) = colors {
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
    }
    m
}

/// A terrain geoset's tangents for its bump map (`terrain_bump`): each vertex's tangent frame
/// (`Geoset::frames`, world to tangent) taken back to the world, its x axis (the way the colour's
/// u grows) with w 1, as bevy keeps a tangent: the frame's y axis is the normal x that axis (a
/// quaternion's frame is never mirrored), the way v falls. The shader makes it perpendicular to
/// the vertex normal, which the frame's z axis is within 8 degrees of on most vertices
/// (TERRAIN_FRAME).
fn terrain_tangents(g: &Geoset) -> Vec<[f32; 4]> {
    g.frames.iter().map(|q| (Quat::from_array(*q).inverse() * Vec3::X).extend(1.0).to_array()).collect()
}

/// A terrain layer's mask at world (x, z), bilinear: one mask over the whole terrain (`half` m
/// either side of the origin).
fn mask_at(mask: &(u32, u32, Vec<u8>), x: f32, z: f32, half: f32) -> f32 {
    let (w, h, px) = mask;
    let u = (x + half) / (2.0 * half) * *w as f32 - 0.5;
    let v = (1.0 - (z + half) / (2.0 * half)) * *h as f32 - 0.5;
    let at = |i: i32, j: i32| {
        let (i, j) = (i.clamp(0, *w as i32 - 1) as u32, j.clamp(0, *h as i32 - 1) as u32);
        px[((j * w + i) * 4 + 3) as usize] as f32 / 255.0
    };
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let (fu, fv) = (u - u.floor(), v - v.floor());
    let top = at(i, j) * (1.0 - fu) + at(i + 1, j) * fu;
    let bottom = at(i, j + 1) * (1.0 - fu) + at(i + 1, j + 1) * fu;
    top * (1.0 - fv) + bottom * fv
}

/// One drawn geoset of a placed object, made ready as `spawn_level` draws a level's objects: its
/// mesh and material, its part's placement in the object, the part's slide (a door leaf's axis
/// and travel), the part's name (what animation targets name), the geoset's material id and its
/// indoor flag (`Geoset::indoor`).
#[derive(Clone)]
pub struct ObjectPart {
    pub mesh: Handle<Mesh>,
    pub material: Handle<LevelMaterial>,
    pub at: Transform,
    pub slide: Option<(Vec3, f32)>,
    pub name: u32,
    pub material_id: u32,
    pub indoor: bool,
}

/// Whether a placed object's geoset is lit by the level's indoor pair: the wrapper material's
/// draw 0x9f3c0 picks the pair by the object's light-usage (its +0x44, 0x9f3ff-0x9f42f): LU_INDOOR
/// the indoor one, LU_OUTDOOR the outdoor one, LU_GEOSET the geoset's own flag (`indoor`). An
/// object without one (LU_NONE: 294 of m09_a's placements, 165 of m09_x's, 20 of m14_b's) uploads
/// no pair and keeps the last one drawn's; here the outdoor pair, the one a view's draw starts
/// with (FUN_000dcc10(0, ..) at 0xda2aa).
pub fn indoor_lit(light_usage: u8, indoor: bool) -> bool {
    match light_usage {
        LU_INDOOR => true,
        LU_GEOSET => indoor,
        _ => false,
    }
}

/// The indoor-lit variant of a level material (`Lamps::indoor`), made once per material
/// (`cache`, by the material's asset id). `spawn_level` makes a placed object's; bf_play's
/// vehicle wreck (play_vehicle_wreck.rs, #559) makes the burnt hummer's the same way, so it's lit
/// as the hummer it replaces was.
pub fn indoor_material(materials: &mut Assets<LevelMaterial>, cache: &mut HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>>,
                   material: &Handle<LevelMaterial>) -> Handle<LevelMaterial> {
    if let Some(m) = cache.get(&material.id()) {
        return m.clone();
    }
    let Some(mut m) = materials.get(material).cloned() else { return material.clone() };
    m.extension.indoor = true;
    let h = materials.add(m);
    cache.insert(material.id(), h.clone());
    h
}

/// An archetype's drawn geosets, each part's most detailed mesh, as a level draws its placed
/// objects (`spawn_level`; the test tools' scenery from any level, #185): the materials no level
/// defines left out (`visible`), cut-outs and glows by their material type, grass lit from above,
/// flat glow decals at full strength. `cache` keeps the materials made, by id (and the grass and
/// glow-decal variants), across archetypes of one `game`. Each part is placed in the object's
/// frame through its whole chain of joints at rest (`WeaponModel::load`, #483).
pub fn object_parts(game: &mut Game, arch: u32, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>, images: &mut Assets<Image>,
                    lamps: &Lamps, cache: &mut HashMap<u32, Handle<LevelMaterial>>) -> Vec<ObjectPart> {
    let Ok(m) = WeaponModel::load(game, arch) else { return vec![] };
    model_parts(game, &m, meshes, materials, images, lamps, cache)
}

/// `object_parts` of a model already loaded, its parts placed as `m` has them.
fn model_parts(game: &mut Game, m: &WeaponModel, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>, images: &mut Assets<Image>,
               lamps: &Lamps, cache: &mut HashMap<u32, Handle<LevelMaterial>>) -> Vec<ObjectPart> {
    let mut parts = vec![];
    for p in &m.parts {
        // a sliding leaf travels its own length along its axis (fully clear)
        let slide = p.slide_axis.map(|axis| {
            let along = p.geosets.iter().flat_map(|g| &g.positions).map(|v| (p.rotation * Vec3::from(*v)).dot(axis));
            let (lo, hi) = along.fold((f32::MAX, f32::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)));
            (axis, (hi - lo).max(0.0) + 0.1)
        });
        let shown: Vec<&Geoset> = p.geosets.iter().filter(|g| visible(game, g)).collect();
        for g in shown {
            let mut mat = material(game, images, materials, lamps, cache, g.material, false, true);
            let grass = is_grass(game, g);
            if grass {
                // both faces drawn, both lit from above (a double-sided material turns a back
                // face's normal down)
                let key = g.material ^ GRASS_KEY;
                mat = match cache.get(&key) {
                    Some(m) => m.clone(),
                    None => {
                        let mut m = materials.get(&mat).cloned().unwrap_or_default();
                        m.base.double_sided = false;
                        m.base.cull_mode = None;
                        let m = materials.add(m);
                        cache.insert(key, m.clone());
                        m
                    }
                };
            }
            if is_glow_decal(game, g) {
                let key = g.material ^ GLOW_DECAL_KEY;
                mat = match cache.get(&key) {
                    Some(m) => m.clone(),
                    None => {
                        let mut m = materials.get(&mat).cloned().unwrap_or_default();
                        m.base.base_color.set_alpha(1.0);
                        m.base.depth_bias = 1.0;
                        let m = materials.add(m);
                        cache.insert(key, m.clone());
                        m
                    }
                };
            }
            let mesh = if grass { mesh_of(&upright_normals(g), None, 0.0, false) } else { mesh_of(g, None, 0.0, false) };
            parts.push(ObjectPart { mesh: meshes.add(mesh), material: mat, at: Transform::from_translation(p.offset).with_rotation(p.rotation),
                                    slide, name: p.name, material_id: g.material, indoor: g.indoor });
        }
    }
    parts
}

/// One node of a nested compound's tree of parts (`part_nodes`): the entity `spawn_level` makes
/// for a part on a joint, with the part's geosets and the parts that hang from it under it, so
/// that a clip that moves the part carries them (the game's scene nodes: FUN_0025f3b0 makes one
/// per part and FUN_00236420 joins a joint's child node to its parent's, each node's transform in
/// its parent's frame, FUN_00234f90).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartNode {
    /// the part's name (`ObjectPart::name`; the clips' targets)
    pub name: u32,
    /// the part it hangs from, None for the object's frame itself (a part without a joint)
    pub parent: Option<u32>,
    /// its place in its parent's frame with its joint at rest (`joint_place`; a clip's channel
    /// replaces it, `Animated::pose`)
    pub rest: Transform,
}

/// The tree of parts a nested compound is drawn as (#483): a node for each part on a joint that
/// has a geoset (`drawn`, the names of the parts `object_parts` made geosets for) or has a part
/// under it that does, parents before their children. Empty when no drawn part hangs from
/// another part on a joint (a flat model, which `spawn_level` draws as it always did, each geoset
/// under the object itself in the object's frame: the doors, the weapons and the turrets, which
/// play_turrets.rs poses from the chain; the 31 skeleton compounds have no geoset at all) and
/// for a model with a sliding part, whose axis is in the object's frame (none of the data's
/// nested models slides: the 10 sliding joints all hang from the root). `joints` are the
/// compound's parts with their joints (`WeaponModel::joints`).
pub fn part_nodes(joints: &[(u32, Option<PartJoint>)], drawn: &HashSet<u32>) -> Vec<PartNode> {
    let parent = part_parents(joints);
    // (a part without a joint, the root part, is the object's frame: what hangs from it hangs from the object)
    let on_joint = |i: usize| joints[i].1.is_some();
    // how many parts on joints the part's chain has, itself included (0 for the object's frame)
    let depth: Vec<usize> = (0..joints.len()).map(|mut i| {
        let mut d = 0;
        while on_joint(i) {
            d += 1;
            match parent[i] {
                Some(k) => i = k,
                None => break,
            }
        }
        d
    }).collect();
    if !(0..joints.len()).any(|i| depth[i] > 1 && drawn.contains(&joints[i].0)) {
        return vec![];
    }
    // the parts that need a node: the drawn ones on joints and what they hang from
    let mut needed = vec![false; joints.len()];
    for i in (0..joints.len()).filter(|&i| on_joint(i) && drawn.contains(&joints[i].0)) {
        let mut at = Some(i);
        while let Some(k) = at.filter(|&k| on_joint(k) && !needed[k]) {
            needed[k] = true;
            at = parent[k];
        }
    }
    if (0..joints.len()).any(|i| needed[i] && joints[i].1.is_some_and(|j| j.kind == SLIDING_JOINT)) {
        return vec![];
    }
    let mut order: Vec<usize> = (0..joints.len()).filter(|&i| needed[i]).collect();
    order.sort_by_key(|&i| (depth[i], i));
    order.into_iter().filter_map(|i| {
        let joint = joints[i].1?;
        let (t, r) = joint_place(&joint, 0.0);
        Some(PartNode { name: joints[i].0, parent: parent[i].filter(|&k| on_joint(k)).map(|k| joints[k].0), rest: Transform::from_translation(t).with_rotation(r) })
    }).collect()
}

/// Spawns `parts` (`object_parts`) under `root`, each with its own material or `material` in its
/// place (a see-through copy's), and gives their entities back in `parts`' order (#1001: a door
/// moves them to open and shut it). The scenery casts no shadow: the game lights it per vertex by
/// the level's lights (all `enable-static`), unshadowed, so building interiors are lit like the
/// walls outside (a shadow-casting roof made them black) and a jungle canopy doesn't shade the
/// whole floor; characters still cast theirs.
pub fn spawn_object_parts(commands: &mut Commands, parts: &[ObjectPart], root: Entity, mut material: impl FnMut(&ObjectPart) -> Handle<LevelMaterial>)
                          -> Vec<Entity> {
    parts.iter().map(|p| commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(material(p)), p.at, NotShadowCaster, ChildOf(root))).id()).collect()
}

/// Spawn the level's terrain, placed objects and sky; returns the doors (closed).
pub fn spawn_level(commands: &mut Commands, game: &mut Game, level: &Level, meshes: &mut Assets<Mesh>,
                   materials: &mut Assets<LevelMaterial>, liquids: &mut Assets<LiquidMaterial>, buffers: &mut Assets<ShaderStorageBuffer>,
                   images: &mut Assets<Image>) -> Vec<Door> {
    let mut doors = vec![];
    let mut cache = HashMap::new();
    let mut liquid_cache = HashMap::new();
    // the liquids' clock starts with their materials (`LiquidClock`), and BF_LavaMaterial's v0 is
    // the level's key light's colour (`Level::objects_key`; black without one)
    commands.insert_resource(LiquidClock(0.0));
    let lava_key = level.objects_key().map_or([0.0; 3], |l| l.color);
    let lamps = Lamps { lamps: buffers.add(light_buffer(level)), ..default() };
    commands.insert_resource(LevelLamps(lamps.lamps.clone()));
    // (the placed objects' indoor-lit materials, `indoor_material`)
    let mut indoor_cache = HashMap::new();
    let mut indoor_parts = 0;
    // terrain: the ground, then each layer blended over it by its mask (baked into vertex alpha)
    for (k, (g, mask)) in level.terrain.iter().enumerate() {
        let base = material(game, images, materials, &lamps, &mut cache, g.material, false, false);
        // lit by its baked light map (texture x light, in gamma space: the vertex colour is that
        // light in linear terms); without one, by the level's lights tinted for the terrain
        let baked = level.terrain_light.is_some();
        // its bump map (`terrain_bump`): the normal map, linear (normals, not colours), with the
        // vertices' tangent frames; only over the baked light, which it takes up or down
        let bump = terrain_bump(game, level, g.material).filter(|_| baked && g.frames.len() == g.positions.len()).and_then(|(b, t)| {
            let address = game.texture_address(g.material, t);
            game.bump_mips(t).map(|mips| (b, images.add(mip_image(&mips, TextureFormat::Rgba8Unorm, address))))
        });
        let base = match materials.get(&base).cloned() {
            Some(mut m) => {
                if baked {
                    m.base.unlit = true;
                    m.base.fog_enabled = true;
                } else {
                    m.base.base_color = terrain_tint(level);
                }
                // its colour and its detail, mixed by the eye's distance (`mix_detail`)
                mix_detail(game, images, &mut m, g.material);
                if let Some((b, image)) = &bump {
                    m.extension.bump = *b;
                    m.extension.bump_texture = Some(image.clone());
                }
                materials.add(m)
            }
            None => base,
        };
        let hue = terrain_hue(level);
        let light = |p: &[f32; 3]| -> f32 {
            if !baked {
                return 1.0;
            }
            // the cells around the vertex
            let c = level.terrain_light.as_ref().map_or(2.0, |t| t.1) * 0.5;
            let near = [(-c, -c), (c, -c), (-c, c), (c, c)].into_iter().filter_map(|(dx, dz)| level.baked_light(p[0] + dx, p[2] + dz, TERRAIN_LIGHT_ORIENTATION));
            let (sum, n) = near.fold((0.0, 0), |(s, n), v| (s + v, n + 1));
            let v = if n > 0 { sum / n as f32 } else { 0.8 };
            v.powf(2.2)
        };
        let (mut mesh, mat) = match mask.and_then(|m| game.texture_rgba(m)) {
            Some(m) => {
                let colors = g.positions.iter().map(|p| { let l = light(p); [l * hue[0], l * hue[1], l * hue[2], mask_at(&m, p[0], p[2], level.terrain_half)] }).collect();
                let mut layer = materials.get(&base).cloned().unwrap_or_default();
                layer.base.alpha_mode = AlphaMode::Blend;
                // drawn over the ground and the layers under it (depth-test bias 10 each), sorted
                // before every other transparent thing (see TERRAIN_LAYER_SORT)
                layer.base.depth_bias = TERRAIN_LAYER_SORT + 10.0 * k as f32;
                layer.extension.layer_bias = Some(10 * k as i32);
                (mesh_of(g, Some(colors), 0.02 * k as f32, true), materials.add(layer))
            }
            None => {
                let colors = baked.then(|| g.positions.iter().map(|p| { let l = light(p); [l * hue[0], l * hue[1], l * hue[2], 1.0] }).collect());
                (mesh_of(g, colors, 0.0, true), base)
            }
        };
        if bump.is_some() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, terrain_tangents(g));
        }
        // it casts no shadow, as the scenery doesn't (`spawn_object_parts`): the game's lights
        // cast none, so its characters are lit by the outdoor pair wherever they stand, on ground
        // the baked light map has in shade too (todo/73 take17: Tex lit on e40's dark beach, where
        // the terrain's shadow drew him black)
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(mat), Transform::default(), NotShadowCaster, Name::new(format!("terrain layer {k}"))));
    }
    // placed objects
    // per archetype: its geosets with their part placement, and the part's slide (axis, travel);
    // and its parts on transform joints and hinges that its clips move
    let mut models: HashMap<u32, Vec<ObjectPart>> = HashMap::new();
    let mut animated: HashMap<u32, HashMap<u32, Animated>> = HashMap::new();
    // and a nested model's tree of parts (`part_nodes`; empty for a flat one), and the names of
    // its parts that hang from a part that is itself on a joint (`parts_on_root`)
    let mut trees: HashMap<u32, Vec<PartNode>> = HashMap::new();
    let mut deep: HashMap<u32, HashSet<u32>> = HashMap::new();
    // (the objects the level's anim-triggers play, once or looped: those of them with animated
    // parts are doors or props that turn, see `Played`)
    let played = Played::of(level);
    // (the spawn-triggers' templates aren't in the world: FUN_000dfe90 takes each out as the
    // level links, and a trigger's copy is made at the trigger (FUN_000dfd90), so they aren't
    // drawn where they're placed, as `Arena::new` leaves out their collision: #230, the
    // tutorial's h_e5ab44a9 at (50.3, 25.6, 80.6) stood there as a walk-through ghost. A
    // pickup's is spawned hidden (`SpawnTemplate`): its copies are made from it, #278; every
    // pickup of the multiplayer maps is one, sdm_e34's 54)
    let templates = level.spawn_templates();
    let pickup = |tag: u32| tag == h("inventory-object") || tag == h("weapon-object");
    for (index, o) in level.objects.iter().enumerate() {
        let Some(arch) = o.archetype else { continue };
        let template = templates.contains(&o.name);
        if template && !pickup(o.tag) {
            continue;
        }
        // (every model's parts are placed through their joint chains at rest: a turret's barrels
        // and gun hang from parts that hang from its base, #475, and m09_b's AA gun's from its
        // mount, m08_b's dish's skin and struts from its ribs, #483; `WeaponModel::load`)
        let turret = o.tag == H_TURRET_OBJECT;
        if !models.contains_key(&arch) {
            let parts = object_parts(game, arch, meshes, materials, images, &lamps, &mut cache);
            let drawn: HashSet<u32> = parts.iter().map(|p| p.name).collect();
            let joints = WeaponModel::joints(game, arch);
            trees.insert(arch, part_nodes(&joints, &drawn));
            deep.insert(arch, joints.iter().zip(parts_on_root(&joints)).filter(|(_, on_root)| !on_root).map(|(j, _)| j.0).collect());
            models.insert(arch, parts);
            animated.insert(arch, animated_parts(game, arch));
        }
        // (a nested model's parts hang under their parents' nodes, so that a clip that moves a
        // part carries the parts on it; the turrets' stay in the object's frame, each posed from
        // the whole chain by play_turrets.rs, `ModelPart`)
        let tree: &[PartNode] = if turret { &[] } else { &trees[&arch] };
        if std::env::var("BF_LIQUID_LOG").is_ok() && o.tag == crate::bf::character::H_LIQUID_OBJECT {
            if let Ok(m) = WeaponModel::load(game, arch) {
                for (p, g) in m.parts.iter().flat_map(|p| p.geosets.iter().map(move |g| (p, g))) {
                    let id = g.material;
                    let world: Vec<Vec3> = g.positions.iter().map(|v| o.transform.transform_point3(p.offset + p.rotation * Vec3::from(*v))).collect();
                    let (lo, hi) = world.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
                    let (ulo, uhi) = g.uvs.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), v| (a.min(Vec2::from(*v)), b.max(Vec2::from(*v))));
                    eprintln!("  surface world bounds {lo:.2} .. {hi:.2}  uv {ulo:.2} .. {uhi:.2}");
                    let consts = game.material_constants.get(&id).map(|c| c.iter().map(|(k, v)| format!("{k:08x}={v:?}")).collect::<Vec<_>>().join(" "));
                    eprintln!("liquid h_{:08x} at {:.1}: material h_{id:08x} type h_{:08x} textures {:x?} consts {:?} ({} vertices)",
                              o.kind, o.transform.w_axis.truncate(), game.material_type(id), game.materials.get(&id), consts, g.positions.len());
                }
            }
        }
        let e = commands.spawn((Transform::from_matrix(o.transform), Visibility::default(), Name::new(format!("h_{:08x}", o.kind)),
                                Placed { tag: o.tag, kind: o.kind, name: o.name }, LevelObject(index as u32))).id();
        if template {
            commands.entity(e).insert((SpawnTemplate, Visibility::Hidden));
        }
        // the archetype's animation (archetype-set of the same name) moves the leaves: a
        // channel per part
        // a liquid's surfaces, and any other part whose material is of a liquid material class
        // (the class draws it, whatever the object): the game's liquid materials
        // (`liquid_materials`), a water part's mesh flattened to its node's height with its own
        // heights kept for the ramp (`water_mesh`), opaque where the ramp is 1 all over it
        // (`water_opaque`)
        let liquid = o.tag == crate::bf::character::H_LIQUID_OBJECT;
        let surfaces: Vec<Option<(Handle<Mesh>, Vec<Handle<LiquidMaterial>>)>> = models[&arch].iter().map(|p| {
            if ![LIQUID_LAYERS, LIQUID_WATER].contains(&game.material_type(p.material_id)) {
                return None;
            }
            if !liquid && std::env::var("BF_LIQUID_LOG").is_ok() {
                eprintln!("liquid material h_{:08x} on a placed object that isn't a liquid: h_{:08x} (arch h_{arch:08x}) at {:.1}", p.material_id, o.kind,
                          o.transform.w_axis.truncate());
            }
            let (mesh, opaque) = if game.material_type(p.material_id) == LIQUID_WATER {
                let shared = meshes.get(&p.mesh).cloned();
                let opaque = shared.as_ref().is_some_and(|m| water_opaque(m, &material_ramp(game, p.material_id)));
                let flat = shared.and_then(|m| water_mesh(&m, o.transform * p.at.compute_matrix()));
                (flat.map_or_else(|| p.mesh.clone(), |m| meshes.add(m)), opaque)
            } else {
                (p.mesh.clone(), false)
            };
            liquid_materials(game, images, liquids, &mut liquid_cache, p.material_id, opaque, lava_key).map(|m| (mesh, m))
        }).collect();
        // (the gate's set has a clip per leaf: h_10d3fde3 moves one, h_0a48ec76 the other)
        let clips = game.anim_sets.get(&arch).map(|a| a.as_slice()).unwrap_or_default();
        // its transform and hinge parts are leaves when an anim-trigger plays it, once or looped
        // (the same test `Arena::new` numbers the doors by: `animates`)
        let moving = &animated[&arch];
        let animate = animates(moving, &played, o.name);
        let mut leaves = vec![];
        if std::env::var("BF_LIGHT_LOG").is_ok() {
            let n = models[&arch].iter().filter(|p| indoor_lit(o.light_usage, p.indoor)).count();
            if n > 0 {
                let at = o.transform.w_axis;
                eprintln!("lights: h_{:08x} (arch h_{arch:08x}, light-usage {}) at {:.1} {:.1} {:.1}: {n} of {} parts lit by the indoor pair",
                          o.kind, o.light_usage, at.x, at.y, at.z, models[&arch].len());
            }
        }
        // (a nested model's part nodes, parents first: each under the node of the part it hangs
        // from or the object itself, at its place with its joint at rest; `part_nodes`)
        let mut node_of: HashMap<u32, Entity> = HashMap::new();
        for n in tree {
            let under = n.parent.and_then(|p| node_of.get(&p)).copied().unwrap_or(e);
            let node = commands.spawn((n.rest, Visibility::default(), Name::new(format!("part h_{:08x}", n.name)), ChildOf(under))).id();
            node_of.insert(n.name, node);
        }
        for (p, surface) in models[&arch].iter().zip(surfaces) {
            // (a part with a node has its geosets under it, in its own frame; the others in the
            // object's, where the chain puts them)
            let node = node_of.get(&p.name).copied();
            let (at, under) = match node {
                Some(n) => (Transform::IDENTITY, n),
                None => (p.at, e),
            };
            // (a liquid material that has nothing to draw, no texture at all: FUN_00091fe0
            // clears its draw bit)
            if surface.as_ref().is_some_and(|(_, passes)| passes.is_empty()) {
                continue;
            }
            // (the scenery casts no shadow: see `spawn_object_parts`)
            let mesh = surface.as_ref().map_or_else(|| p.mesh.clone(), |(m, _)| m.clone());
            let part = commands.spawn((Mesh3d(mesh.clone()), at, NotShadowCaster, ChildOf(under))).id();
            if turret {
                commands.entity(part).insert(ModelPart(p.name));
            }
            match surface {
                Some((_, passes)) => {
                    commands.entity(part).insert(MeshMaterial3d(passes[0].clone()));
                    // (BF_LavaMaterial's second pass, FUN_000920a0: the same mesh again)
                    for l in &passes[1..] {
                        commands.spawn((Mesh3d(mesh.clone()), at, NotShadowCaster, MeshMaterial3d(l.clone()), ChildOf(under)));
                    }
                }
                // (lit by the pair its light-usage picks: `indoor_lit`)
                None if indoor_lit(o.light_usage, p.indoor) => {
                    indoor_parts += 1;
                    commands.entity(part).insert(MeshMaterial3d(indoor_material(materials, &mut indoor_cache, &p.material)));
                }
                None => { commands.entity(part).insert(MeshMaterial3d(p.material.clone())); }
            }
            // (the leaf of a part with a node is its node, below: one for the part, not one a geoset)
            if node.is_some() {
                continue;
            }
            // (this flat spawn has every geoset under the object, in the object's frame, but a
            // clip's place and a slide's axis are in the parent part's frame: a part on a part that
            // is itself on a joint gets no leaf here, as the arena's `leaf_parts` gives it none.
            // None of the data reaches this: a nested model that draws one has its tree, above,
            // and no clip names a turret's parts, which stay flat)
            if deep[&arch].contains(&p.name) {
                continue;
            }
            if let Some((axis, travel)) = p.slide {
                // (the first clip that names the part: its channel and its clock)
                let named = clips.iter().find_map(|c| c.targets.iter().find(|t| t.0 == p.name).map(|t| (c.name, t.1)));
                let channel = named.and_then(|(_, ch)| game.channel_floats(ch));
                let (interval, curve) = channel.unwrap_or((1.0, vec![]));
                leaves.push(Leaf { entity: part, closed: at, motion: LeafMotion::Slide { axis, travel, curve, interval }, clip: named.map_or(0, |n| n.0) });
            } else if let Some(a) = moving.get(&p.name).filter(|_| animate) {
                leaves.push(Leaf { entity: part, closed: at, motion: LeafMotion::Animated(a.clone()), clip: a.clip });
            }
        }
        // (a nested model's moving parts: each one's node, which carries the parts under it)
        for n in tree {
            if let Some(a) = moving.get(&n.name).filter(|_| animate) {
                leaves.push(Leaf { entity: node_of[&n.name], closed: n.rest, motion: LeafMotion::Animated(a.clone()), clip: a.clip });
            }
        }
        // (an animated door is one even if none of its moving parts draws, so that the door
        // lists line up)
        if !leaves.is_empty() || animate {
            let centre = o.transform.w_axis.truncate();
            if std::env::var("BF_DOOR_LOG").is_ok() {
                // (an animated door's leaves: how many on transform joints, how many on hinges)
                let count = |hinge: bool| leaves.iter().filter(|l| matches!(&l.motion, LeafMotion::Animated(a) if matches!(a.keys, AnimKeys::Angle(_)) == hinge)).count();
                let kinds = if animate { format!(" ({} on transform joints, {} on hinges)", count(false), count(true)) } else { String::new() };
                // (a looped object, #486: its name, each entry that loops it with its clip's length
                // and the period they make, the length over the time-scale, as the door clock runs it)
                let loops: String = played.loops(o.name).iter().map(|l| {
                    let length = clips.iter().find(|c| c.name == l.clip).map(|c| c.duration);
                    format!("; object h_{:08x} loops by h_{:08x} on signal {}: clip h_{:08x}{} x{}{}, {}", o.name, l.trigger, l.signal, l.clip,
                            length.map_or(String::new(), |d| format!(" ({d:.3} s)")), l.time_scale,
                            length.map_or(String::new(), |d| format!(", one loop every {:.4} s", d / l.time_scale)), if l.backward { "backward" } else { "forward" })
                }).collect();
                println!("door {} type h_{:08x} arch h_{arch:08x} at {:.1} leaves {}{kinds}{loops}", doors.len(), o.kind, centre, leaves.len());
            }
            let duration = clips.iter().map(|c| c.duration).reduce(f32::max).unwrap_or(DOOR_TIME);
            // (a clip a leaf takes its channel from, each once, in the leaves' order; clip 0 for
            // a leaf no clip names, and for a door with no leaf at all)
            let mut door_clips: Vec<DoorClip> = vec![];
            for l in &leaves {
                if !door_clips.iter().any(|c| c.name == l.clip) {
                    let duration = clips.iter().find(|c| c.name == l.clip).map_or(duration, |c| c.duration);
                    door_clips.push(DoorClip { name: l.clip, duration });
                }
            }
            if door_clips.is_empty() {
                door_clips.push(DoorClip { name: 0, duration });
            }
            doors.push(Door { name: o.name, object: index as u32, centre, leaves, duration, clips: door_clips });
        }
    }
    // BF_OVERLAP_LOG: large objects whose boxes overlap much (buildings through each other)
    if std::env::var("BF_OVERLAP_LOG").is_ok() {
        let mut boxes: Vec<(u32, u32, Vec3, Vec3)> = vec![];
        for o in &level.objects {
            let Some(arch) = o.archetype else { continue };
            let Ok(m) = WeaponModel::load(game, arch) else { continue };
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for p in &m.parts {
                for g in &p.geosets {
                    for v in &g.positions {
                        let w = o.transform.transform_point3(p.offset + p.rotation * Vec3::from(*v));
                        (lo, hi) = (lo.min(w), hi.max(w));
                    }
                }
            }
            let size = hi - lo;
            if size.x * size.y * size.z > 40.0 {
                boxes.push((o.kind, arch, lo, hi));
            }
        }
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                let (lo, hi) = (a.2.max(b.2), a.3.min(b.3));
                let d = (hi - lo).max(Vec3::ZERO);
                let both = d.x * d.y * d.z;
                let vol = |x: &(u32, u32, Vec3, Vec3)| { let s = x.3 - x.2; s.x * s.y * s.z };
                let share = both / vol(a).min(vol(b));
                if share > 0.25 {
                    println!("overlap {:3.0}%: h_{:08x} (arch h_{:08x}, {:.0} m3, centre {:.1}) and h_{:08x} (arch h_{:08x}, {:.0} m3, centre {:.1})",
                             share * 100.0, a.0, a.1, vol(a), (a.2 + a.3) * 0.5, b.0, b.1, vol(b), (b.2 + b.3) * 0.5);
                }
            }
        }
    }
    if std::env::var("BF_LIGHT_LOG").is_ok() {
        eprintln!("lights: {indoor_parts} placed parts lit by the indoor pair ({} indoor materials)", indoor_cache.len());
    }
    let layers = make_sky(game, &level.sky, level.sky_at, level.sky_spin, meshes, materials, images, &lamps, &mut cache);
    spawn_sky(commands, &layers);
    doors
}

/// A sky's layers made ready to draw (`sky_layers`): each one's mesh and material (`make_sky`);
/// where the sky sits and how it turns (`Level::sky_of`).
#[derive(Clone)]
pub struct SkyLayers {
    /// each layer's mesh and material, in the mesh's order
    pub layers: Vec<(Handle<Mesh>, Handle<LevelMaterial>)>,
    /// the sky's origin, its `<position>`
    pub at: Vec3,
    /// how it turns
    pub spin: SkySpin,
}

/// A level's sky (`Level::sky_of`: its layers, where they sit and how they turn) made ready to
/// draw on any map, e.g. another level's sky over the test map (play_testworld.rs); `game` holds
/// that level's meshes and textures. Self-lit, so no lamps.
#[allow(clippy::too_many_arguments)]
pub fn sky_layers(game: &mut Game, sky: &[Geoset], at: Vec3, spin: SkySpin, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>,
                  buffers: &mut Assets<ShaderStorageBuffer>, images: &mut Assets<Image>) -> SkyLayers {
    let lamps = Lamps { lamps: buffers.add(no_lights()), ..default() };
    make_sky(game, sky, at, spin, meshes, materials, images, &lamps, &mut HashMap::new())
}

/// Whether a sky layer's texture has see-through texels (an alpha under 250 anywhere in its top
/// level): such a layer is blended over the ones before it, the others are drawn opaque
/// (`make_sky`).
pub fn sky_see_through(mips: &Mips) -> bool {
    mips.top().px.chunks_exact(4).any(|p| p[3] < 250)
}

/// The sky's layers in the mesh's order (sdm_e34: the flat top, the panorama of mountains and
/// clouds, the moon, a cloud swirl), self-lit (shader h_f539fe8c), the see-through ones blended
/// (`sky_see_through`). Each layer has a material of its own, which sorts it among the
/// see-through meshes: first of all, in this order (SKY_SORT).
#[allow(clippy::too_many_arguments)]
fn make_sky(game: &mut Game, sky: &[Geoset], at: Vec3, spin: SkySpin, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>,
            images: &mut Assets<Image>, lamps: &Lamps, cache: &mut HashMap<u32, Handle<LevelMaterial>>) -> SkyLayers {
    let mut out = vec![];
    for (i, g) in sky.iter().enumerate() {
        let shared = material(game, images, materials, lamps, cache, g.material ^ 0x5A5A_5A5A, true, false);
        let mut layer = materials.get(&shared).cloned().unwrap_or_default();
        let mips = game.material_texture(g.material).and_then(|t| game.texture_mips(t)).unwrap_or_else(|| Mips::single(1, 1, vec![160, 170, 180, 255]));
        let m = &mut layer.base;
        m.double_sided = true;
        m.cull_mode = None;
        m.fog_enabled = false;
        m.alpha_mode = if sky_see_through(&mips) { AlphaMode::Blend } else { AlphaMode::Opaque };
        m.base_color = Color::WHITE;
        m.base_color_texture = Some(image(images, &mips));
        // drawn before every other see-through thing, in the layers' order (see SKY_SORT), with
        // no depth-test bias
        m.depth_bias = SKY_SORT + 10.0 * i as f32;
        layer.extension.layer_bias = Some(0);
        out.push((meshes.add(mesh_of(g, None, 0.0, false)), materials.add(layer)));
    }
    SkyLayers { layers: out, at, spin }
}

/// Spawns a sky's layers (`SkyLayers`), each following the camera and turning (`SkyLayer`),
/// from the sky's start (its `<rotation>`). Test hook: `BF_SKY_TIME=<s>` starts the sky's clock
/// that far into the level instead, to set it as a take made that long after the level's start
/// shows it.
pub fn spawn_sky(commands: &mut Commands, sky: &SkyLayers) -> Vec<Entity> {
    let time = std::env::var("BF_SKY_TIME").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    sky.layers.iter().map(|(mesh, mat)| {
        let layer = SkyLayer { at: sky.at, spin: sky.spin, time };
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), NotShadowCaster,
                        Transform::from_translation(sky.at).with_rotation(sky.spin.rotation(time)), layer)).id()
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::weapon::FIXED_JOINT;

    /// The sky follows the camera's place of this frame, not of the frame before (#485): a camera
    /// moved after the last propagation (its `GlobalTransform` still at the old place) puts the
    /// sky around the new place.
    #[test]
    fn the_sky_follows_this_frames_camera() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let layer = world.spawn((Transform::default(), SkyLayer { at: Vec3::new(1.0, -2.0, 3.0), spin: SkySpin { start: Vec3::ZERO, speed: Vec3::ZERO }, time: 0.0 })).id();
        // the play app's second camera, a child of the main one, with the frame before's global place:
        // spawned first, so it comes first in the query. Alone, its global place is the one read
        let parent = world.spawn_empty().id();
        let child = world.spawn((Camera3d::default(), Transform::default(), GlobalTransform::from(Transform::from_xyz(-86.0, 5.0, 2.0)), ChildOf(parent))).id();
        world.run_system_once(follow_sky).unwrap();
        assert_eq!(world.get::<Transform>(layer).unwrap().translation, Vec3::new(-85.0, -2.0, 5.0));
        // the root camera, moved after the last propagation (its global place is the old one): its
        // local place is the one read, though the child comes first
        world.spawn((Camera3d::default(), Transform::from_xyz(100.0, 5.0, -40.0), GlobalTransform::from(Transform::from_xyz(-86.0, 5.0, 2.0))));
        assert_eq!(world.query_filtered::<Entity, With<Camera3d>>().iter(&world).next(), Some(child), "the child is first in the query");
        world.run_system_once(follow_sky).unwrap();
        assert_eq!(world.get::<Transform>(layer).unwrap().translation, Vec3::new(101.0, -2.0, -37.0));
        // the root alone: the same
        world.despawn(child);
        world.run_system_once(follow_sky).unwrap();
        assert_eq!(world.get::<Transform>(layer).unwrap().translation, Vec3::new(101.0, -2.0, -37.0));
    }

    /// A terrain vertex's tangent comes back to the world as its frame's x axis: a frame that
    /// turns the world's +y (the flat ground's normal) to +z and keeps +x gives +x, the way the
    /// colour's u grows on e40's flat ground (TERRAIN_FRAME).
    #[test]
    fn a_flat_frame_gives_the_u_axis() {
        let q = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        assert!((q * Vec3::Y - Vec3::Z).length() < 1e-5);
        let g = Geoset { positions: vec![[0.0; 3]], normals: vec![[0.0, 1.0, 0.0]], uvs: vec![[0.0; 2]], joints: vec![[0; 4]],
                         weights: vec![[1.0, 0.0, 0.0, 0.0]], indices: vec![], material: 0, indoor: false, frames: vec![q.to_array()] };
        let t = terrain_tangents(&g)[0];
        assert!((Vec3::new(t[0], t[1], t[2]) - Vec3::X).length() < 1e-5 && t[3] == 1.0);
    }

    /// The water's ramp from its keys (`water_ramp`) is the archive's baked ramp texture byte for
    /// byte: the e40 / sdm_e40 ocean's h_15a80001 (keys 0 .22 .36 .56 .8 1 -> 0 0 .67 1 1 1) and
    /// sdm_e10's pond's h_fa12ff06 (0 .2 .4 .6 .8 1 -> 0 .25 .5 .6 .8 1), A8 128 x 1 in sdm_e40's
    /// and sdm_e10's textures-*.tex.
    #[test]
    fn the_water_ramp_is_the_archives() {
        const OCEAN: [u8; 128] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 6, 13, 22, 33, 46,
            59, 73, 87, 102, 116, 129, 141, 151, 160, 166, 170, 170, 171, 172, 174, 177, 180, 183, 187, 191, 196, 201, 205, 210, 215, 220, 225,
            230, 234, 238, 242, 246, 249, 251, 253, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
        const POND: [u8; 128] = [0, 0, 1, 2, 4, 6, 8, 11, 14, 18, 21, 25, 29, 33, 36, 40, 44, 47, 50, 53, 56, 58, 60, 62, 63, 63, 63, 64, 65,
            67, 69, 71, 74, 77, 80, 84, 87, 91, 95, 99, 102, 106, 109, 113, 116, 119, 121, 123, 125, 126, 127, 127, 127, 128, 128, 129, 130,
            131, 132, 133, 135, 136, 138, 139, 141, 142, 143, 145, 146, 148, 149, 150, 151, 151, 152, 152, 152, 153, 153, 154, 156, 157, 159,
            162, 164, 167, 169, 172, 175, 178, 181, 184, 187, 190, 193, 195, 197, 199, 201, 202, 203, 203, 204, 204, 205, 206, 208, 209, 212,
            214, 217, 219, 222, 225, 228, 231, 234, 237, 240, 243, 245, 247, 249, 251, 253, 254, 254, 255];
        assert_eq!(water_ramp([0.0, 0.22, 0.36, 0.56, 0.8, 1.0], [0.0, 0.0, 0.67, 1.0, 1.0, 1.0]), OCEAN);
        assert_eq!(water_ramp([0.0, 0.2, 0.4, 0.6, 0.8, 1.0], [0.0, 0.25, 0.5, 0.6, 0.8, 1.0]), POND);
    }

    /// BF_LavaMaterial's passes by its blend modes (FUN_00091bc0, FUN_00091e60): the data's lava
    /// 2 / 0, sludge 2 / 1, toxic waste 0 / 1, chloride 1 / 1, m02_a's two passes 0 / 0 and e13's
    /// one-texture h_eabb45fa (mode 2).
    #[test]
    fn the_lava_shaders_by_blend_mode() {
        assert_eq!(lava_passes(2, 0, true, true), vec![(PS_CRUST, BLEND_NONE, 0)]);
        assert_eq!(lava_passes(2, 1, true, true), vec![(PS_SUM, BLEND_NONE, 0)]);
        assert_eq!(lava_passes(0, 1, true, true), vec![(PS_SEE_THROUGH, BLEND_PREMULTIPLIED, 0)]);
        assert_eq!(lava_passes(1, 1, true, true), vec![(PS_ADD, BLEND_ADD, 0)]);
        assert_eq!(lava_passes(1, 0, true, true), vec![(PS_OVER, BLEND_PREMULTIPLIED, 0)]);
        assert_eq!(lava_passes(0, 0, true, true), vec![(PS_ONE, BLEND_ALPHA, 0), (PS_ONE, BLEND_ALPHA, 1)]);
        assert_eq!(lava_passes(2, 2, true, true), vec![(PS_ONE, BLEND_NONE, 1)]);
        assert_eq!(lava_passes(2, 1, true, false), vec![(PS_ONE, BLEND_NONE, 0)]);
        assert_eq!(lava_passes(0, 0, false, false), vec![]);
    }

    /// A materials file's `<Material>`: its name, type, texture parameters (param-id, texture
    /// name) and constants (param-id, values), as the levels' files hold them.
    fn material_element(name: u32, ty: u32, textures: &[(u32, &str)], constants: &[(&str, &[f32])]) -> crate::bf::bxml::Element {
        use crate::bf::bxml::{Element, Value};
        let el = |name: &str, attrs: Vec<(u32, Value)>| Element { name: h(name), attrs, children: vec![], text: None };
        let param = |p: &str| u32::from_str_radix(p.trim_start_matches("h_"), 16).map_or(Value::Str(p.into()), Value::Hash);
        let mut children: Vec<Element> = textures.iter().map(|&(p, t)| el("texture", vec![(h("param-id"), Value::Hash(p)), (h("texture-name"), Value::Str(t.into()))])).collect();
        children.extend(constants.iter().map(|&(p, v)| el("constant", vec![(h("param-id"), param(p)),
                                                                           (h("value"), Value::List(v.iter().map(|&x| Value::Float(x as f64)).collect()))])));
        let mut m = el("Material", vec![(h("name"), Value::Hash(name)), (h("Type"), Value::Hash(ty))]);
        m.children = vec![el("h_060d1a30", vec![])];
        m.children[0].children = children;
        m
    }

    /// #781: `enable-two-sided` by class, on the data's materials. m01_a's stairwell platform
    /// h_1a446afe wraps the Color-Specular-Bump h_1bdaef15 (flag 1): both faces, lit by the stored
    /// normal; its floor h_13de86b7 wraps h_1ac60655 (flag 0): culled. m01_a's Color-Specular
    /// h_fd8ea1eb (flag 1) and the Color material h_f5dacc2e (flag 1, untextured, in 44 levels'
    /// files) turn the far face's normal round. A cut-out with the flag isn't `two_sided`'s (it's
    /// drawn both faces by its type), nor is a Color-Specular without the constant.
    #[test]
    fn two_sided_materials_by_class() {
        use crate::bf::bxml::{Element, SchemaSet};
        let mut game = Game::empty(SchemaSet::default());
        // (the Color-Specular-Bump constants as m01_a's file has them, the flag 1 or 0; the Color
        // material's)
        let shine = |two: &'static [f32]| -> [(&'static str, &'static [f32]); 8] {
            [("ambient", &[1.0, 1.0, 1.0]), ("color", &[1.0, 1.0, 1.0]), ("h_16e7f952", &[1.0, 1.0, 1.0]), ("h_e1664805", &[0.2]),
             ("h_e7604658", &[0.8]), ("alpha", &[1.0]), ("h_18954f8d", two), ("h_eef8ff1c", &[0.0])]
        };
        let (on, off) = (shine(&[1.0]), shine(&[0.0]));
        let colour: &[(&str, &[f32])] = &[("ambient", &[1.0, 1.0, 1.0]), ("color", &[1.0, 1.0, 1.0]), ("alpha", &[1.0]), ("h_18954f8d", &[1.0])];
        let no_flag: &[(&str, &[f32])] = &[("ambient", &[1.0, 1.0, 1.0]), ("color", &[1.0, 1.0, 1.0]), ("alpha", &[1.0])];
        let wrapper = |name: u32| material_element(name, 0xEB58_AB52, &[], &[("h_edca4b16", &[1.0]), ("h_e59d69a0", &[255.0])]);
        let root = Element { name: h("materials"), attrs: vec![], children: vec![
            wrapper(0x1A44_6AFE), material_element(0x1BDA_EF15, CSB_SHADER, &[(h("color"), "h_068dcad1"), (0xED0B_519D, "h_0393898e")], &on),
            wrapper(0x13DE_86B7), material_element(0x1AC6_0655, CSB_SHADER, &[(h("color"), "h_fabf2ecc"), (0xED0B_519D, "h_0393898e")], &off),
            material_element(0xFD8E_A1EB, CS_SHADER, &[(h("color"), "h_f8f66907")], &on),
            material_element(0xF5DA_CC2E, COLOR_SHADER, &[(h("color"), "")], colour),
            material_element(0x0000_0001, CUTOUT_TYPES[0], &[(h("color"), "h_f94c4ea8")], colour),
            material_element(0x0000_0002, CS_SHADER, &[(h("color"), "h_f8f66907")], no_flag),
        ], text: None };
        game.add_materials(&root, |_| true);
        assert_eq!(two_sided(&game, 0x1A44_6AFE), Some(FarFace::StoredNormal));
        assert_eq!(two_sided(&game, 0x1BDA_EF15), Some(FarFace::StoredNormal));
        assert_eq!(two_sided(&game, 0x13DE_86B7), None);
        assert_eq!(two_sided(&game, 0xFD8E_A1EB), Some(FarFace::Flipped));
        assert_eq!(two_sided(&game, 0xF5DA_CC2E), Some(FarFace::Flipped));
        assert_eq!(two_sided(&game, 0x0000_0001), None);
        assert_eq!(two_sided(&game, 0x0000_0002), None);
        assert_eq!(h("enable-two-sided"), ENABLE_TWO_SIDED);
    }

    /// #300: the self-lit rule (FUN_0008fd20) on the data's materials. The placed Sentry's lights
    /// (the wrapper h_0a08f6b5, stencil 50, round h_f9761b6c: 0.757 0 0, `blend-mode` 2,
    /// h_17aba73c 0, `alpha` 1, as sdm_e34's materials file has them) are opaque red with the key
    /// 50 / 255; common's glass shell h_0fae6153 (`blend-mode` 0, `alpha` 0.243) is blended by its
    /// alpha; `blend-mode` 1 adds; a textured self-lit material isn't one.
    #[test]
    fn the_sentrys_lights_are_opaque_red() {
        use crate::bf::bxml::{Element, SchemaSet};
        let mut game = Game::empty(SchemaSet::default());
        let lights: &[(&str, &[f32])] = &[("h_e01baa40", &[0.757, 0.0, 0.0]), ("alpha", &[1.0]), ("h_0f5ae13f", &[2.0]), ("h_17aba73c", &[0.0]),
                                          ("h_1a08f318", &[0.0]), ("h_18954f8d", &[0.0])];
        let shell: &[(&str, &[f32])] = &[("h_e01baa40", &[0.149, 0.263, 0.584]), ("alpha", &[0.243]), ("h_0f5ae13f", &[0.0]),
                                         ("h_17aba73c", &[0.0]), ("h_1a08f318", &[0.0]), ("h_18954f8d", &[0.0])];
        let added: &[(&str, &[f32])] = &[("h_e01baa40", &[1.0, 0.5, 0.25]), ("alpha", &[1.0]), ("h_0f5ae13f", &[1.0])];
        let wrapper = |name: u32, stencil: f32| material_element(name, 0xEB58_AB52, &[], &[("h_edca4b16", &[1.0]), ("h_e59d69a0", &[stencil])]);
        let root = Element { name: h("materials"), attrs: vec![], children: vec![
            wrapper(0x0A08_F6B5, 50.0), material_element(0xF976_1B6C, GLOW_SHELL, &[(GLOW_TEXTURE, "")], lights),
            wrapper(0xF003_E4C8, 255.0), material_element(0x0FAE_6153, GLOW_SHELL, &[(GLOW_TEXTURE, "")], shell),
            material_element(0x0000_0001, GLOW_SHELL, &[(GLOW_TEXTURE, "")], added),
            material_element(0x0000_0002, GLOW_SHELL, &[(GLOW_TEXTURE, "h_10b2c8c9")], lights),
        ], text: None };
        game.add_materials(&root, |_| true);
        // (`alpha` by its name's hash, the one 0x8fa50 compares for +0x7c)
        assert_eq!(h("alpha"), 0xFABC_2B77);
        assert_eq!(self_lit(&game, 0x0A08_F6B5), Some(SelfLit { colour: [0.757, 0.0, 0.0], blend: SelfLitBlend::Opaque, two_sided: false, key: 50.0 / 255.0 }));
        assert_eq!(self_lit(&game, 0x0FAE_6153).map(|s| s.blend), Some(SelfLitBlend::Alpha(0.243)));
        assert_eq!(self_lit(&game, 0xF003_E4C8).map(|s| (s.blend, s.key)), Some((SelfLitBlend::Alpha(0.243), 1.0)));
        assert_eq!(self_lit(&game, 0x0000_0001).map(|s| s.blend), Some(SelfLitBlend::Add));
        assert_eq!(self_lit(&game, 0x0000_0002), None);
    }

    /// #308: a lamp put out loses its colour in the light buffer, and only that: its place, range,
    /// falloff and pairs, and every other lamp's record, stay as they were; a lamp the buffer
    /// doesn't hold (BF_NO_LAMPS leaves them all out) is left alone.
    #[test]
    fn a_lamp_put_out_loses_only_its_colour() {
        let mut bytes = vec![0u8; LIGHTS_HEADER + 3 * LAMP_SIZE];
        for (i, b) in bytes.iter_mut().enumerate().skip(LIGHTS_HEADER) {
            *b = (i % 250) as u8 + 1;
        }
        let mut buffer = ShaderStorageBuffer::new(&bytes, RenderAssetUsages::default());
        lamp_off(&mut buffer, 1);
        let mut expect = bytes.clone();
        let colour = LIGHTS_HEADER + LAMP_SIZE + LAMP_COLOUR;
        expect[colour..colour + 12].fill(0);
        assert_eq!(buffer.data.as_deref(), Some(&expect[..]));
        let mut buffer = ShaderStorageBuffer::new(&bytes, RenderAssetUsages::default());
        lamp_off(&mut buffer, 3);
        assert_eq!(buffer.data.as_deref(), Some(&bytes[..]));
    }

    /// #624: a lamp moved takes its new place in the light buffer, and only that: its range, colour,
    /// falloff and pairs, and every other lamp's record, stay as they were; a lamp the buffer doesn't
    /// hold is left alone.
    #[test]
    fn a_lamp_moved_changes_only_its_place() {
        let mut bytes = vec![0u8; LIGHTS_HEADER + 3 * LAMP_SIZE];
        for (i, b) in bytes.iter_mut().enumerate().skip(LIGHTS_HEADER) {
            *b = (i % 250) as u8 + 1;
        }
        let mut buffer = ShaderStorageBuffer::new(&bytes, RenderAssetUsages::default());
        lamp_move(&mut buffer, 2, Vec3::new(1.5, -2.0, 300.25));
        let mut expect = bytes.clone();
        let at = LIGHTS_HEADER + 2 * LAMP_SIZE;
        for (k, f) in [1.5f32, -2.0, 300.25].into_iter().enumerate() {
            expect[at + 4 * k..at + 4 * k + 4].copy_from_slice(&f.to_le_bytes());
        }
        assert_eq!(buffer.data.as_deref(), Some(&expect[..]));
        let mut buffer = ShaderStorageBuffer::new(&bytes, RenderAssetUsages::default());
        lamp_move(&mut buffer, 3, Vec3::ONE);
        assert_eq!(buffer.data.as_deref(), Some(&bytes[..]));
    }

    /// #704: an outdoor pair put in a light buffer takes its bytes 64-128 and only those: each light
    /// the way toward it with w 1, then each colour in linear terms (w 0), a missing second light
    /// zeroed; the indoor pair, the indoor ambient and the lamps stay as they were, and `pairs_of`
    /// reads both pairs and the ambient.
    #[test]
    fn an_outdoor_pair_takes_only_its_bytes() {
        let mut bytes = vec![0u8; LIGHTS_HEADER + 2 * LAMP_SIZE];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = (i % 250) as u8 + 1;
        }
        let mut buffer = ShaderStorageBuffer::new(&bytes, RenderAssetUsages::default());
        let pair = [(Vec3::new(0.0, 0.6, 0.8), [1.0, 0.5, 0.0])];
        outdoor_pair_into(&mut buffer, &pair);
        let data = buffer.data.clone().expect("data");
        assert_eq!(data[..OUTDOOR_PAIR_AT], bytes[..OUTDOOR_PAIR_AT]);
        assert_eq!(data[OUTDOOR_PAIR_AT + PAIR_BYTES..], bytes[OUTDOOR_PAIR_AT + PAIR_BYTES..]);
        let float = |k: usize| f32::from_le_bytes(data[OUTDOOR_PAIR_AT + 4 * k..OUTDOOR_PAIR_AT + 4 * k + 4].try_into().expect("4 bytes"));
        assert_eq!([float(0), float(1), float(2), float(3)], [0.0, 0.6, 0.8, 1.0]);
        assert_eq!([float(4), float(5), float(6), float(7)], [0.0; 4]);
        assert_eq!(float(8), 1.0);
        assert!((float(9) - Color::srgb(0.5, 0.5, 0.5).to_linear().red).abs() < 1e-7 && float(10) == 0.0 && float(11) == 0.0);
        assert_eq!([float(12), float(13), float(14), float(15)], [0.0; 4]);
        assert_eq!(pairs_of(&buffer).map(|p| p[OUTDOOR_PAIR_AT..OUTDOOR_PAIR_AT + PAIR_BYTES].to_vec()), Some(pair_bytes(&pair)));
        assert_eq!(pairs_of(&buffer).map(|p| p[..OUTDOOR_PAIR_AT].to_vec()), Some(bytes[..OUTDOOR_PAIR_AT].to_vec()));
        assert_eq!(pairs_of(&buffer).map(<[u8]>::len), Some(LIGHTS_HEADER));
    }

    /// #705: an indoor pair put in a light buffer takes its bytes 0-64 and its ambient the indoor
    /// ambient's 128-144 (the linear colour, w 1; None zeroes it), and only those: the outdoor pair
    /// and the lamps stay as they were. The lamps start after the 144-byte header, as lamps.wgsl's
    /// `LevelLights` reads them (a 16-byte aligned array after `Pairs`).
    #[test]
    fn an_indoor_pair_takes_only_its_bytes() {
        let mut bytes = vec![0u8; LIGHTS_HEADER + 2 * LAMP_SIZE];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = (i % 250) as u8 + 1;
        }
        let mut buffer = ShaderStorageBuffer::new(&bytes, RenderAssetUsages::default());
        let pair = [(Vec3::new(0.0, 0.6, 0.8), [1.0, 0.5, 0.0]), (Vec3::Y, [0.2, 0.2, 0.2])];
        indoor_pair_into(&mut buffer, &pair, Some([0.5, 0.0, 1.0]));
        let data = buffer.data.clone().expect("data");
        assert_eq!(data[..PAIR_BYTES], pair_bytes(&pair)[..]);
        assert_eq!(data[OUTDOOR_PAIR_AT..INDOOR_AMBIENT_AT], bytes[OUTDOOR_PAIR_AT..INDOOR_AMBIENT_AT]);
        assert_eq!(data[LIGHTS_HEADER..], bytes[LIGHTS_HEADER..]);
        let float = |k: usize| f32::from_le_bytes(data[INDOOR_AMBIENT_AT + 4 * k..INDOOR_AMBIENT_AT + 4 * k + 4].try_into().expect("4 bytes"));
        assert!((float(0) - Color::srgb(0.5, 0.5, 0.5).to_linear().red).abs() < 1e-7);
        assert_eq!([float(1), float(2), float(3)], [0.0, 1.0, 1.0]);
        indoor_pair_into(&mut buffer, &[], None);
        let data = buffer.data.clone().expect("data");
        assert!(data[..PAIR_BYTES].iter().chain(&data[INDOOR_AMBIENT_AT..LIGHTS_HEADER]).all(|&b| b == 0));
        assert_eq!(LIGHTS_HEADER % 16, 0);
        assert_eq!(no_lights().data.map(|d| d.len()), Some(LIGHTS_HEADER + LAMP_SIZE));
    }

    /// #272: a lamp's share of its colour is 1 - (d / range)^2 (pixel shader 0x37's first
    /// combiners): the whole colour at the lamp, three quarters at half the range, none at the range
    /// or past it, and it never exceeds 1 however near the surface is (no 1 / d^2).
    #[test]
    fn a_lamp_adds_one_minus_the_squared_share_of_its_range() {
        assert_eq!(lamp_attenuation(0.0, 4.7), 1.0);
        assert!((lamp_attenuation(2.0, 4.0) - 0.75).abs() < 1e-6);
        assert!((lamp_attenuation(1.0, 5.0) - 0.96).abs() < 1e-6);
        assert_eq!(lamp_attenuation(4.0, 4.0), 0.0);
        assert_eq!(lamp_attenuation(9.0, 4.0), 0.0);
        assert_eq!(lamp_attenuation(1.0, 0.0), 0.0);
        assert!((0..1000).all(|i| lamp_attenuation(i as f32 * 1e-3, 4.7) <= 1.0));
    }

    /// #272: the game lights a light effect's lamp only above range 0.1 and a colour of squared
    /// length 0.000361 (FUN_0021d270).
    #[test]
    fn a_lamp_is_lit_by_its_range_and_colour() {
        assert!(lamp_lit(4.7, [0.69, 0.6, 0.26]));
        assert!(!lamp_lit(0.1, [0.69, 0.6, 0.26]), "a range of 0.1 is not above 0.1");
        assert!(lamp_lit(0.11, [0.69, 0.6, 0.26]));
        assert!(!lamp_lit(4.7, [0.0, 0.0, 0.0]));
        assert!(!lamp_lit(4.7, [0.018, 0.0, 0.0]));
        assert!(lamp_lit(4.7, [0.02, 0.0, 0.0]));
    }

    /// What lights the characters: the outdoor pair's lamps of the level, each where it is now, but for those that are out; and the lamps of
    /// the ships besides (#1016), which have no place in the level's list, so nothing that is said of those by their number is about them.
    #[test]
    fn the_ships_lamps_light_a_body_beside_the_levels() {
        let lamp = |x: f32, outdoor: bool| LevelLamp { kind: 0, name: 0, at: Vec3::X * x, color: [1.0, 0.0, 0.0], range: 10.0, falloff: 3, indoor: !outdoor, outdoor, parent: 0 };
        let (level, ships) = ([lamp(0.0, true), lamp(0.0, false)], [lamp(5.0, true), lamp(20.0, true)]);
        let light = |off: &[usize], moved: &[(usize, Vec3)], ships: &[LevelLamp]| {
            lamp_light_at(&level, &off.iter().copied().collect(), &moved.iter().copied().collect(), ships.iter(), Vec3::ZERO).to_array()
        };
        assert_eq!([light(&[], &[], &[]), light(&[], &[], &ships), light(&[0], &[], &ships)], [1.0, 1.75, 0.75].map(|red| [red, 0.0, 0.0]));
        assert_eq!(light(&[0, 2], &[(2, Vec3::ZERO), (3, Vec3::ZERO)], &ships), [0.75, 0.0, 0.0], "a number past the level's lamps is no ship's");
        assert_eq!(light(&[], &[(0, Vec3::X * 5.0)], &ships), [1.5, 0.0, 0.0]);
    }

    /// #272: a lamp's bevy light carries the lamp's colour through the shader's colour x intensity
    /// / 4 pi (the sRGB values the game keeps, taken to linear light), reaches its range, and has
    /// no source size or shadow.
    #[test]
    fn a_lamp_light_carries_the_lamps_colour() {
        let l = lamp_light([0.69, 0.60, 0.26], 4.71);
        let want = Color::srgb(0.69, 0.60, 0.26).to_linear();
        let got = lamp_colour(&l);
        assert!((got - Vec3::new(want.red, want.green, want.blue)).length() < 1e-5, "{got}");
        assert_eq!(l.range, 4.71);
        assert!(!l.shadows_enabled && l.radius == 0.0);
        assert_eq!(lamp_light([1.0; 3], 0.0).range, LAMP_MIN_RANGE);
        // (a channel past 1 is held there: the game's pixel constants clamp 0-1)
        assert!((lamp_colour(&lamp_light([3.0, 0.0, 0.0], 1.0)).x - 1.0).abs() < 1e-6);
    }

    /// A part on `joint` of `parent`, its ORIENTATION the identity.
    fn on(kind: u32, parent: u32, parent_point: Vec3, child_point: Vec3) -> Option<PartJoint> {
        Some(PartJoint { kind, parent, parent_point, child_point, orientation: Quat::IDENTITY, axis: Vec3::Y, limits: (f32::MIN, f32::MAX) })
    }

    /// m09_b's AA gun's tree (#483): the root part is the object's frame, the mount a node on it at
    /// 0 0 5.358569 (its hinge's parent-point), the gun and the body nodes under the mount's,
    /// each at its fixed or transform joint's child-point in the mount's frame; the parts come
    /// parents first however the part list orders them.
    #[test]
    fn an_aa_guns_parts_hang_in_a_tree() {
        let joints = vec![
            (0x0874_42F6, on(FIXED_JOINT, 0x035D_0477, Vec3::ZERO, Vec3::new(0.0, 0.0, -5.358569))),
            (h("root"), None),
            (0xE939_10C4, on(TRANSFORM_JOINT, 0x035D_0477, Vec3::ZERO, Vec3::new(0.006061, 38.35849, -9.089235))),
            (0x035D_0477, on(HINGE_JOINT, h("root"), Vec3::new(0.0, 0.0, 5.358569), Vec3::ZERO)),
        ];
        let drawn: HashSet<u32> = [h("root"), 0x035D_0477, 0xE939_10C4, 0x0874_42F6].into_iter().collect();
        let nodes = part_nodes(&joints, &drawn);
        let names: Vec<u32> = nodes.iter().map(|n| n.name).collect();
        assert_eq!(names, vec![0x035D_0477, 0x0874_42F6, 0xE939_10C4]);
        assert_eq!(nodes[0].parent, None);
        assert_eq!((nodes[1].parent, nodes[2].parent), (Some(0x035D_0477), Some(0x035D_0477)));
        assert_eq!(nodes[0].rest.translation, Vec3::new(0.0, 0.0, 5.358569));
        assert_eq!(nodes[1].rest.translation, Vec3::new(0.0, 0.0, -5.358569));
        assert_eq!(nodes[2].rest.translation, Vec3::new(0.006061, 38.35849, -9.089235));
        // (the same tree, the mount's clip's channel at the joint's rest, places the gun where the model's chain does)
        let world = nodes[0].rest.compute_matrix() * nodes[2].rest.compute_matrix();
        assert!(world.w_axis.truncate().distance(Vec3::new(0.006061, 38.35849, -3.730666)) < 1e-4, "{:?}", world.w_axis);
    }

    /// A part that is only drawn on the root part, or in a model none of whose drawn parts hang
    /// from another part on a joint, needs no node: the doors, the weapons and the skeletons
    /// (which have no geoset at all) are spawned as they always were. A part with nothing drawn on
    /// it or under it has none either; one that carries a drawn part has one though it draws
    /// nothing itself, and a sliding part makes the model flat.
    #[test]
    fn only_a_nested_model_has_nodes() {
        let root = (h("root"), None);
        let fixed = |name, parent| (name, on(FIXED_JOINT, parent, Vec3::ZERO, Vec3::X));
        let flat = vec![root, fixed(1, h("root")), fixed(2, h("root"))];
        assert!(part_nodes(&flat, &[1, 2].into_iter().collect()).is_empty());
        let nested = vec![root, fixed(1, h("root")), fixed(2, 1), fixed(3, h("root"))];
        // (only the root part and a part on it are drawn: flat)
        assert!(part_nodes(&nested, &[h("root"), 1].into_iter().collect()).is_empty());
        // (nothing drawn at all, as the skeletons: no node)
        assert!(part_nodes(&nested, &HashSet::new()).is_empty());
        // (a part under a part on a joint is drawn: nodes for it and what it hangs from, none for part 3)
        let nodes = part_nodes(&nested, &[h("root"), 2].into_iter().collect());
        assert_eq!(nodes.iter().map(|n| (n.name, n.parent)).collect::<Vec<_>>(), vec![(1, None), (2, Some(1))]);
        // (a sliding part in the model keeps it flat)
        let sliding = vec![root, fixed(1, h("root")), fixed(2, 1), (3, on(SLIDING_JOINT, h("root"), Vec3::ZERO, Vec3::ZERO))];
        assert!(part_nodes(&sliding, &[1, 2, 3].into_iter().collect()).is_empty());
    }
}
