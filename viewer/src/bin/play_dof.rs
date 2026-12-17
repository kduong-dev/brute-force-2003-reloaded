//! The screen's depth of field (#38): shader 0x1e itself, the scope's blur and the low-health blur
//! in one pass (FUN_000702a0's camera block, 0x7173c-0x7188d; the renderer's stage 8,
//! FUN_000e7d40, whose composite FUN_000e5730 draws it; todo/38-depth-of-field/answers.md has the
//! reading, §1-§7).
//!
//! **The camera block** hands the renderer three bytes (cam+0x117 S, +0x118 the focus, +0x119 the
//! bias: the begin-render 0x6c3c0 turns them into R+0x11c / +0x118 / +0x120, and the composite's
//! constants c0 / c1 / c2 are those bytes exactly, FUN_000a4d80):
//!  - **Scoped and alive** (cam+0x4c bit 3): S 255, bias 127 (-1/255), and the focus the aim ray's
//!    hit point's depth along the view (+0x1f8, clamped to the clip planes and eased at 1000 m/s,
//!    taken at once on the first scoped frame) as a depth byte, `trunc(255 z(focus))`, z the
//!    z-buffer's value. Here `reticle::Reticle::depth` is that depth.
//!  - **Low health** (the hit points under half the max, alive and not scoped): `k = 1 - hp / 0.5`
//!    (hp the share of the max: k is 0 at half and 1 at death), S 204 (0.8), bias byte
//!    `trunc(127.5 k)` (bias `-hp / 0.5`: -1 just under half health, 0 at death, so **the blur
//!    grows as health falls**), and the focus the byte of the character's root (the hips) along
//!    the view axis from the live camera (the node's translation, FUN_0010fda0, through the view
//!    matrix, FUN_000621c0; here `missile::root_point`). Nothing eases at low health: the bytes
//!    follow the hit points and the camera frame by frame.
//!  - **A cutscene or script state**: mode 3, a different soft-contrast effect (shader 0x11), not
//!    this.
//!  - **A camera whose target isn't a character** (the turret's view while the player runs one,
//!    play_turret_control.rs, #476): no block at all (0x71335 jumps past it), so no pass, whatever
//!    the body's health.
//!
//! **The pass** (`dof.wgsl`): the picture downsampled twice by 2 x 2 box steps — the half-size
//! copy and the quarter-size one — then one full-screen quad over the frame,
//! `1/4 sharp + 1/2 half + 1/4 quarter`, blended by
//! `alpha = clamp(min(1, 64 (2S - 1) n / 255) + (2 bias_byte - 255) / 255, 0, 1)`, S = S_byte / 255,
//! with `n` the number of byte steps between the pixel's depth and the focus (the `min` is the
//! combiner's stage clamp: the slope term saturates before the negative bias is added, answers.md
//! §11; at low health the whole far field is `2 bias_byte / 255`). **The depth is compared as
//! z-buffer bytes, not metres**: `z(d) = (1 - near / d) far / (far - near)` with the follow
//! camera's own clip planes (0.1 and, by the level, 250 / 100 / 300 / 350 / 800), the pixel's byte
//! the top 8 bits of the 24-bit fixed-point value, `floor(z x 16777215) >> 16`, the sky 255 (the
//! game's cleared depth), the focus byte `trunc(255 z)`. A byte step is a few centimetres wide
//! close to the camera and tens of metres wide at 12-23 m, so the scope's alpha, a quarter a step
//! (`n = 1`: 63/255), makes bands. The two quantisers differ as the game's do: a surface at the
//! focus distance reads a byte deeper than the focus (answers.md §4; play/depth-of-field.md says what
//! that looks like and what isn't settled). The bevy depth texture (reverse-Z: its value is the
//! camera's near / z) is converted to metres and from there to the game's byte. The two copies are
//! sampled where four pixels (and four 2 x 2 blocks) meet, which is the box step without separate
//! targets.
//!
//! The pass runs after the glare (and the Vengar view's pass, which the glare follows; the game draws
//! no depth of field in a vision mode, so it writes no bytes while one is on) and
//! before the brightness pass, the scope view's and the HUD's: FUN_000e81e0 draws the glare (0xe8755)
//! and then stage 8's composite (0xe87ca), so the glow is in the picture the blur takes and the
//! scope's frame and the bars draw over it. (#640: it used to run before the glare, and its
//! picture, with alpha 1 everywhere, wiped the keys the glare reads from the alpha: no lava glow
//! while the hit points were under half.) It draws nothing while S is 0 (neither scoped nor hurt), so
//! there is no component to add or remove. The bytes are made in PostUpdate after the camera shake
//! (`shake::apply_shake`): the game shakes the camera before its effect block, so the focus depths
//! are measured through the same shaken view the depth buffer is drawn from.
//!
//! Test hooks: `BF_DOF_LOG=1` prints each change (on and off, the kind, the focus and its byte,
//! S, the bias byte, the health and the far field's alpha); `BF_DOF=<from>-<to>[:<hp%>],...` holds
//! the low-health pass on over those seconds whatever the health or the scope, as if the hit
//! points were that share of the max (25% by default), so the on and off play in one run;
//! `BF_DOF_VIEW=alpha|depth` draws the blend's alpha or the depth byte as grey instead of the
//! picture (to read the bands off a capture), `BF_DOF_VIEW=off` leaves the pass out (an A / B of
//! the frame); `BF_TEST_HURT` (play_chatter.rs) takes the player's hit points down for the
//! low-health side (`BF_TEST_HEALTH` starts it hurt); the scope's own hooks (play/scope.md) the
//! scope's.

use super::*;
use bevy::{
    asset::weak_handle,
    core_pipeline::{
        core_3d::graph::{Core3d, Node3d},
        fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    },
    ecs::query::QueryItem,
    image::BevyDefault,
    render::{
        camera::CameraUpdateSystem,
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponentPlugin, UniformComponentPlugin},
        render_graph::{NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, ViewNode, ViewNodeRunner},
        render_resource::{
            binding_types::{sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer},
            BindGroupEntries, BindGroupLayout, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites,
            FilterMode, FragmentState, MultisampleState, Operations, PipelineCache, PrimitiveState, RenderPassColorAttachment,
            RenderPassDescriptor, RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderDefVal, ShaderStages,
            TextureFormat, TextureSampleType, TextureUsages,
        },
        renderer::{RenderContext, RenderDevice},
        view::{Msaa, ViewDepthTexture, ViewTarget},
        RenderApp,
    },
    window::PrimaryWindow,
};

/// The pass's shader (src/dof.wgsl).
const PASS_SHADER: Handle<Shader> = weak_handle!("8f3d2c47-1a6e-4b90-9c2d-5e7a1b4f6d23");

/// The share of the max hit points the low-health blur starts under (FUN_000702a0's 0.5, 0x40de1c:
/// `k = 1 - clamp(hp / max, 0, 0.5) / 0.5`, and nothing while k is 0 or less).
const DOF_LOW_HEALTH: f32 = 0.5;
/// The scope's S byte (0xff: FUN_000702a0's scope branch stores S = 1 as +0x117 = 255).
const SCOPE_S: u8 = 255;
/// The scope's bias byte (0x7f, in the scope branch 0x7138e-0x71549: the byte of bias -1/255, "0"
/// within a step: the alpha is `min(1, 64 n / 255) - 1/255`, so n = 0 is sharp, n = 1 is 0.247 and
/// n of 4 or more is 254 / 255).
const SCOPE_BIAS: u8 = 127;
/// Low health's S byte: `trunc(255 x 0.8f)` (0x40de18: 255 x 0.8f is 204.000003), so 2S - 1 is 0.6
/// and a byte step is 38.4 / 255 of alpha.
const LOW_S: u8 = 204;
/// The focus's ease in the scope (m a second): cam+0x1f8, the eased distance in metres, moves toward
/// its target at 1000 (0x40de20; +0x118 is the byte made from it).
const DOF_FOCUS_RATE: f32 = 1000.0;
/// The follow camera's near plane (m; clip-plane-near h_04570f05, 0.1 on every follow camera,
/// answers.md §5), which the game clamps the focus to and builds its z-buffer from.
const DOF_NEAR: f32 = 0.1;
/// The far plane when the map names no follow camera the data has (m; the flat test floor): the
/// `follow_camera` archetype's 250, 35 levels' (`Game::follow_cameras`, `Level::follow_camera`).
const DOF_FAR: f32 = 250.0;
/// The share of the max hit points `BF_DOF`'s window holds the low-health pass at when it names
/// none (a test choice: a quarter, whose bias byte is 63).
const HELD_SHARE: f32 = 0.25;

/// The pass's settings (in a module of their own: the derives' own checks read as unused, as in
/// play_vengar.rs).
mod pass {
    #![allow(dead_code)]
    use bevy::{prelude::*, render::{extract_component::ExtractComponent, render_resource::ShaderType}};

    /// What the pass reads this frame (`dof.wgsl` `Dof`): the camera block's three bytes, the
    /// planes the depth is converted with, the hook's view and the picture's size.
    #[derive(Component, Clone, Copy, Default, Debug, ExtractComponent, ShaderType)]
    pub struct DofPass {
        /// c0: S as a byte (0 when the pass draws nothing)
        pub s_byte: f32,
        /// c1: the focus, a depth byte
        pub focus_byte: f32,
        /// c2: the bias, the byte it's packed in (bias = bias_byte x 2 / 255 - 1)
        pub bias_byte: f32,
        /// the demo camera's near plane (m): the depth texture's value is near / z
        pub cam_near: f32,
        /// the game's follow camera's near plane (m), which its z-buffer is built from
        pub near: f32,
        /// the game's follow camera's far plane (m)
        pub far: f32,
        /// BF_DOF_VIEW: 0 the picture, 1 the alpha as grey, 2 the depth byte as grey
        pub view: f32,
        /// the picture's size in pixels
        pub screen: Vec4,
    }
}
pub use pass::DofPass;

/// The scope's focus (cam+0x1f8, FUN_000702a0, m), whether it has taken one since the scope's first
/// frame (cam+0x1f4 bit 0: taken at once, then followed), and the follow camera's clip planes it is
/// clamped to: the one copy the screen effects share. This module's `update` keeps it; Flint's
/// scope overlay (play_scope_view.rs) reads it for the ring's and the smear's scales (0xb3700), so
/// the two never disagree about whether the scope has taken a focus.
#[derive(Resource)]
pub struct Focus {
    depth: f32,
    taken: bool,
    /// the follow camera's near plane (m): `DOF_NEAR`, what the focus is clamped up to
    near: f32,
    /// the follow camera's far plane (m): the map's, or `DOF_FAR`; set by `update` each frame
    far: f32,
    /// (BF_DOF_LOG: what it printed last, so a still picture prints once)
    logged: String,
}

impl Default for Focus {
    /// Before a scope's first frame: at the near plane (a share of 0 of the clip range), with the
    /// planes of a map that names no follow camera. The starting depth is a guess, kept from the
    /// scope overlay's old default; the game's cam+0x1f8 before the first scope isn't cited.
    fn default() -> Self {
        Focus { depth: DOF_NEAR, taken: false, near: DOF_NEAR, far: DOF_FAR, logged: String::new() }
    }
}

impl Focus {
    /// The focus distance (m, cam+0x1f8): the last one taken, kept when the scope is left (the
    /// overlay fades out at the scales it had).
    pub fn depth(&self) -> f32 {
        self.depth
    }

    /// The focus's share of the clip range, (focus - near) / (far - near) (0xb38e3-0xb38f9, with
    /// the view's +0x24 and +0x28).
    pub fn share(&self) -> f32 {
        (self.depth - self.near) / (self.far - self.near).max(1e-3)
    }

    /// The far plane the share is measured to (m), for the scope view's log.
    pub fn far(&self) -> f32 {
        self.far
    }
}

/// What the camera block hands the renderer: the bytes of S (cam+0x117), the focus (+0x118) and the
/// bias (+0x119).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Bytes {
    /// S x 255 (+0x117): the combiner's constant 0, `2S - 1` in the alpha's slope
    s: u8,
    /// the focus's depth byte (+0x118): constant 1, what the pixel's depth byte is compared with
    focus: u8,
    /// the bias's byte (+0x119): constant 2, `(bias + 1) / 2 x 255`
    bias: u8,
}

/// The z-buffer's value of a surface `d` metres deep, 0 at the near plane and 1 at the far plane:
/// the projection's (FUN_0006ee30, built by FUN_0006be90 from the view's near +0x24 and far +0x28:
/// m22 = far / (far - near), m23 = -near far / (far - near), m32 = 1), `(1 - near / d) far /
/// (far - near)`, clamped to the planes as FUN_000702a0 clamps the depths it converts (0x71445-
/// 0x71476, 0x7166e-0x7169f).
fn z_buffer(d: f32, near: f32, far: f32) -> f32 {
    if d >= far {
        return 1.0;
    }
    ((1.0 - near / d.max(near)) * far / (far - near)).clamp(0.0, 1.0)
}

/// A depth as the focus byte the camera stores: `_ftol(255 z(d))`, a truncation (FUN_002ebf10 is
/// MSVC's `_ftol2`; 0x7151c-0x71543, answers.md §1).
fn focus_byte(d: f32, near: f32, far: f32) -> u8 {
    (z_buffer(d, near, far) * 255.0) as u8
}

/// The byte the shader reads at a pixel whose surface is `d` metres deep: the top 8 bits of the
/// 24-bit fixed-point z-buffer, `floor(z x 16777215) >> 16` (the D24S8 surface read as A8R8G8B8, so
/// .a is bits 31..24; MinZ 0 and MaxZ 1, answers.md §4). It isn't the focus's quantiser: for a
/// surface at the focus distance it is the focus byte or one more. (`dof.wgsl` does this per pixel;
/// this is its reading for the log and the tests.)
fn depth_byte(d: f32, near: f32, far: f32) -> u8 {
    ((z_buffer(d, near, far) as f64 * 16_777_215.0).floor() as u32 >> 16) as u8
}

/// Shader 0x1e's alpha for a pixel `n` byte steps from the focus (stages 2-7 of the definition at
/// 0x3dfc90, answers.md §2 and §11): `clamp(min(1, 64 (2S - 1) n / 255) + bias, 0, 1)` with S =
/// S_byte / 255 and the bias `bias_byte x 2 / 255 - 1`. The `min` is the stage clamp: stage 6
/// writes the slope term to r0 and every stage's register write is clamped to [-1, 1] (the NV2A's,
/// and xemu's `clamp(..., -1.0, 1.0)` per stage), so the slope saturates at 1 before stage 7 adds the
/// negative bias. At low health that makes the far field (n of 7 or more, 38.4 / 255 a step) `2
/// bias_byte / 255` whatever its depth; in the scope n of 4 or more is 254 / 255.
fn alpha(bytes: Bytes, n: u32) -> f32 {
    let s = bytes.s as f32 / 255.0;
    let slope = (64.0 * (2.0 * s - 1.0) * n as f32 / 255.0).min(1.0);
    (slope + (2.0 * bytes.bias as f32 - 255.0) / 255.0).clamp(0.0, 1.0)
}

/// The scope's bytes for a focus `d` metres deep (FUN_000702a0 0x7138e-0x71549): S 255, the focus's
/// byte, bias 127.
fn scope_bytes(d: f32, near: f32, far: f32) -> Bytes {
    Bytes { s: SCOPE_S, focus: focus_byte(d, near, far), bias: SCOPE_BIAS }
}

/// The bias the low-health block starts from when the archetype's own effect is off (bit 3 clear,
/// every follow camera: 0x7174a loads the immediate -1.0 as B_prev).
const LOW_BIAS_FROM: f32 = -1.0;
/// The bias it eases toward as `k` rises: the float at 0x4a5c18 (read at 0x717fd), which nothing
/// writes, so 0 (answers.md §5). With the two, the bias is `k - 1 = -hp / 0.5`.
const LOW_BIAS_TO: f32 = 0.0;

/// The low-health bytes (FUN_000702a0 0x715b9-0x71833, with bit 3 clear: the follow camera's case)
/// for a character at the share `hp` of its max hit points whose hips are `hips` metres deep along
/// the view; `None` from half health up (the block runs while `k` is above 0). `k = 1 - clamp(hp,
/// 0, 0.5) / 0.5`; S is 0.8's byte, the focus the byte of the hips' depth (clamped to the planes)
/// and the bias byte `trunc((B + 1) 127.5)` (0x3a518c) of `B = B_prev + k (T - B_prev)`, worked in
/// single precision in the game's order.
fn low_health_bytes(hp: f32, hips: f32, near: f32, far: f32) -> Option<Bytes> {
    let k = 1.0 - hp.clamp(0.0, DOF_LOW_HEALTH) / DOF_LOW_HEALTH;
    let bias = LOW_BIAS_FROM + k * (LOW_BIAS_TO - LOW_BIAS_FROM);
    (k > 0.0).then(|| Bytes { s: LOW_S, focus: focus_byte(hips, near, far), bias: ((bias + 1.0) * 127.5) as u8 })
}

pub fn plugin(app: &mut App) {
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    shaders.insert(&PASS_SHADER, Shader::from_wgsl(include_str!("../dof.wgsl"), file!()));
    app.add_plugins((ExtractComponentPlugin::<DofPass>::default(), UniformComponentPlugin::<DofPass>::default(), PassPlugin))
        .init_resource::<Focus>()
        .add_systems(OnEnter(AppState::Playing), |mut commands: Commands| commands.insert_resource(Focus::default()))
        // (after the shake has turned the view: the game shakes the camera before its screen-effect
        // block, so both focus depths are measured through the view the picture is drawn from)
        .add_systems(PostUpdate, update.after(shake::apply_shake).run_if(in_state(AppState::Playing)))
        // (the depth must be bindable as a texture: bevy creates it from the camera's usages,
        // before the render world's extraction and its view targets)
        .add_systems(PostUpdate, depth_usage.before(CameraUpdateSystem));
}

/// `from` moved toward `to` by at most `step`.
fn toward(from: f32, to: f32, step: f32) -> f32 {
    from + (to - from).clamp(-step, step)
}

/// The share of the max hit points `BF_DOF`'s window at `t` holds the pass at, if one is open:
/// `spec` is `<from>-<to>[:<hp%>],...` (seconds; the percentage of the max, `HELD_SHARE` when
/// there is none).
fn held_share(spec: &str, t: f32) -> Option<f32> {
    spec.split(',').find_map(|w| {
        let (range, pct) = w.split_once(':').map_or((w, None), |(r, p)| (r, p.trim().parse::<f32>().ok()));
        let (from, to) = range.split_once('-')?;
        let (from, to) = (from.trim().parse::<f32>().ok()?, to.trim().parse::<f32>().ok()?);
        (from..to).contains(&t).then(|| pct.map_or(HELD_SHARE, |p| p / 100.0))
    })
}

/// BF_DOF_VIEW's picture, as the shader's `view`: `alpha` the blend's alpha as grey (1), `depth` the
/// depth byte as grey (2), `off` no pass at all (`None`: the frame as it is without it, for an A / B),
/// else the frame (0).
fn view_mode() -> Option<f32> {
    match std::env::var("BF_DOF_VIEW").as_deref() {
        Ok("alpha") => Some(1.0),
        Ok("depth") => Some(2.0),
        Ok("off") => None,
        _ => Some(0.0),
    }
}

/// The depth texture as something the pass can read (`Camera3d.depth_texture_usages` gains
/// `TEXTURE_BINDING`; bevy's own depth of field does the same).
fn depth_usage(mut cams: Query<&mut Camera3d, With<MainCamera>>) {
    for mut cam in &mut cams {
        let mut usages = TextureUsages::from(cam.depth_texture_usages);
        if !usages.contains(TextureUsages::TEXTURE_BINDING) {
            usages |= TextureUsages::TEXTURE_BINDING;
            cam.depth_texture_usages = usages.into();
        }
    }
}

/// The camera block's bytes this frame (FUN_000702a0: the scope's, the low-health block's or none),
/// with the planes the depth is read with and the picture's size, to the pass.
pub fn update(time: Res<Time>, player: Res<Player>, reticle: Res<reticle::Reticle>, game: Res<GameData>, map: Res<MapLevel>,
          vengar: Res<super::vengar::VengarView>,
          windows: Query<&Window, With<PrimaryWindow>>, mut focus: ResMut<Focus>, mut commands: Commands, view: Res<first_person::FirstPerson>,
          mut cams: Query<(Entity, Option<&mut DofPass>, &Projection, &Transform), With<MainCamera>>) {
    let dt = frame_dt(&time);
    let hp = (player.health / player.max_health.max(1.0)).clamp(0.0, 1.0);
    // (BF_DOF's window: the low-health pass held on at that share of the max, whatever the scope)
    let held = std::env::var("BF_DOF").ok().and_then(|v| held_share(&v, player.sim_time));
    // the share of the max the block works from: the real one, or the hook's
    let share = held.unwrap_or(hp);
    let scoped = held.is_none() && player.scope_level > 0 && !player.dead;
    let log = std::env::var("BF_DOF_LOG").is_ok();
    let (near, far) = (DOF_NEAR, map.0.as_ref().and_then(|l| game.0.follow_cameras.get(&l.follow_camera)).copied().unwrap_or(DOF_FAR).max(DOF_NEAR + 1e-3));
    (focus.near, focus.far) = (near, far);
    // the default branch clears the scope's "focus taken" flag (+0x1f4 bit 0) whenever it isn't
    // scoped and alive (0x7154b-0x715b2)
    if !scoped {
        focus.taken = false;
    }
    // the live camera as it is drawn, shaken (apply_shake runs first), which both focus depths are
    // measured through (FUN_000621c0 through the view matrix: a point's depth along the view axis,
    // + in front)
    let eye = cams.iter().next().map(|(_, _, _, tr)| (tr.translation, tr.rotation * Vec3::NEG_Z));
    let view_depth = |p: Vec3| eye.map(|(at, forward)| (p - at).dot(forward));
    let mut metres = 0.0;
    // the player on a turret (#476): the view is the turret's camera, whose target isn't a
    // character, and FUN_000702a0 skips the whole block for such a camera (0x71335: [esp+0x28]
    // holds the target only when it's a character, 0x702d9-0x702f4; je 0x71839), so neither the
    // scope's nor the body's low health blurs it. The demo's hummer view (#554, play_vehicles.rs) is
    // a camera on a game object likewise, and is left unblurred the same way (from any seat, #561;
    // not for the player aiming from a passenger's seat with its own follow camera, #679:
    // play_vehicle_gunners.rs `chase_view`)
    let turret = super::turret_control::connected() || super::vehicle_gunners::chase_view(&player);
    // a vision mode (Brutus's Vengar view, the OrgSen's: modes 2 and 1) draws no depth of field: in
    // FUN_000e81e0 0xe877f `test ebx, ebx / jne 0xe8830` skips the composite at 0xe87ca for any
    // mode but 0, and the two modes' own branches (0xe8830-0xe8984, glare at 0xe8917; 0xe8987-0xe8ad6)
    // never call FUN_000e5730 (#640's review). ebx is the drawn camera's mode (0xe81f8): the view's,
    // a script camera's own under a cutscene (#783), not the character's. (Under a script camera with
    // mode 0 the low-health blur still runs here: whether FUN_000702a0 skips it there, as it does for
    // a turret's camera, isn't traced)
    let vision = vengar.on();
    let bytes = if turret || vision {
        None
    } else if scoped {
        // the focus: the centre ray's point's depth (`Reticle::depth` for the unshaken view) within
        // the clip planes, taken at once and then followed
        let target = view_depth(reticle.point).unwrap_or(reticle.depth).clamp(near, far);
        focus.depth = if focus.taken { toward(focus.depth, target, DOF_FOCUS_RATE * dt) } else { target };
        focus.taken = true;
        metres = focus.depth;
        Some(scope_bytes(focus.depth, near, far))
    } else if !player.dead {
        // the hips' depth along the view axis, from the camera as it is now; in the first-person view
        // (#268, demo-own) the eyes are over the hips and that depth is nothing, which would put the
        // whole picture out of focus at the near plane, so the focus is the crosshair's point's, as the
        // scope's (the demo's choice: the game has no such view)
        metres = if view.is_seen() {
            view_depth(reticle.point).unwrap_or(reticle.depth).clamp(near, far)
        } else {
            view_depth(missile::root_point(&player)).unwrap_or(near)
        };
        low_health_bytes(share, metres, near, far)
    } else {
        None
    };
    match bytes {
        None => {
            if focus.logged != "off" {
                focus.logged = "off".into();
                if log {
                    println!("t={:.2} depth of field off (health {:.0}%{})", player.sim_time, hp * 100.0, if turret { ", the view a turret's" } else { "" });
                }
            }
        }
        Some(b) if log => {
            // (a line when the bytes change, with the distance and the health of that frame)
            let key = format!("{} {b:?}", if scoped { "scope" } else { "low health" });
            if key != focus.logged {
                println!("t={:.2} depth of field: {} focus {metres:.2} m deep: byte {} (a surface there reads {}), S byte {}, bias byte {} (bias {:.3}), health {:.1}%{}, the far field and the sky at alpha {:.2}",
                         player.sim_time, if scoped { "scope" } else { "low health" }, b.focus, depth_byte(metres, near, far), b.s, b.bias,
                         b.bias as f32 * 2.0 / 255.0 - 1.0, share * 100.0, if held.is_some() { " (held by BF_DOF)" } else { "" },
                         alpha(b, 255u32.abs_diff(b.focus as u32)));
                focus.logged = key;
            }
        }
        Some(_) => {}
    }
    let screen = windows.single().map(|w| Vec2::new(w.width(), w.height()) * w.scale_factor()).unwrap_or(Vec2::new(1280.0, 720.0));
    let view = view_mode();
    for (e, pass, projection, _) in &mut cams {
        let cam_near = match projection { Projection::Perspective(p) => p.near, _ => DOF_NEAR };
        let b = bytes.filter(|_| view.is_some()).unwrap_or(Bytes { s: 0, focus: 0, bias: 0 });
        let settings = DofPass { s_byte: b.s as f32, focus_byte: b.focus as f32, bias_byte: b.bias as f32, cam_near, near, far,
                                 view: view.unwrap_or(0.0), screen: screen.extend(0.0).extend(0.0) };
        match pass {
            Some(mut p) => *p = settings,
            None => {
                commands.entity(e).insert(settings);
            }
        }
    }
}

/// The pass's plugin (it must be added after `scope_view::plugin` and `video::plugin`: its edges name
/// the scope view's and the brightness pass's labels, play.rs): the node after the glare (FUN_000e81e0's order: the glare 0xe8755, then the
/// depth-of-field composite 0xe87ca; #640), before the brightness pass and the scope view's.
#[derive(Default)]
struct PassPlugin;

impl Plugin for PassPlugin {
    fn build(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.add_render_graph_node::<ViewNodeRunner<DofNode>>(Core3d, DofLabel)
            .add_render_graph_edges(Core3d, (Node3d::Tonemapping, bf_viewer::glare::GlareLabel, DofLabel, super::scope_view::ScopeLabel))
            .add_render_graph_edge(Core3d, DofLabel, super::brightness::BrightnessLabel);
    }

    fn finish(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.init_resource::<DofPipelines>();
    }
}

/// The pass's node label (after the glare, before the brightness pass and the scope view's).
#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct DofLabel;

/// The pass (dof.wgsl): the picture, the depth and the settings.
#[derive(Default)]
struct DofNode;

impl ViewNode for DofNode {
    type ViewQuery = (&'static ViewTarget, &'static DofPass, &'static DynamicUniformIndex<DofPass>,
                      &'static ViewDepthTexture, Option<&'static Msaa>);

    fn run(&self, _graph: &mut RenderGraphContext, context: &mut RenderContext,
           (target, pass, index, depth, msaa): QueryItem<Self::ViewQuery>, world: &World) -> Result<(), NodeRunError> {
        if pass.s_byte <= 0.0 {
            return Ok(());
        }
        let Some(uniforms) = world.resource::<ComponentUniforms<DofPass>>().uniforms().binding() else { return Ok(()) };
        let pipes = world.resource::<DofPipelines>();
        let variant = match msaa {
            Some(m) if *m != Msaa::Off => &pipes.multisampled,
            _ => &pipes.single,
        };
        let Some(pipeline) = world.resource::<PipelineCache>().get_render_pipeline(variant.pipeline) else { return Ok(()) };
        let post = target.post_process_write();
        let bind_group = context.render_device().create_bind_group("dof_pass", &variant.layout,
                                                                   &BindGroupEntries::sequential((post.source, &pipes.sampler, uniforms.clone(), depth.view())));
        let mut draw = context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("dof_pass"),
            color_attachments: &[Some(RenderPassColorAttachment { view: post.destination, resolve_target: None, ops: Operations::default() })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        draw.set_render_pipeline(pipeline);
        draw.set_bind_group(0, &bind_group, &[index.index()]);
        draw.draw(0..3, 0..1);
        Ok(())
    }
}

/// One depth binding's pipeline: the plain depth texture or the multisampled one.
struct Variant {
    layout: BindGroupLayout,
    pipeline: CachedRenderPipelineId,
}

/// The pass's two pipelines (the camera's MSAA picks one, as bevy's depth of field does: the depth
/// texture is multisampled while MSAA is on) and their sampler.
#[derive(Resource)]
struct DofPipelines {
    sampler: Sampler,
    single: Variant,
    multisampled: Variant,
}

impl FromWorld for DofPipelines {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>().clone();
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        });
        let single = variant(world, false);
        let multisampled = variant(world, true);
        DofPipelines { sampler, single, multisampled }
    }
}

/// The pipeline for a depth texture of one kind.
fn variant(world: &mut World, multisampled: bool) -> Variant {
    let device = world.resource::<RenderDevice>().clone();
    let depth = if multisampled { texture_depth_2d_multisampled() } else { texture_depth_2d() };
    let layout = device.create_bind_group_layout("dof_pass_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
        texture_2d(TextureSampleType::Float { filterable: true }),
        sampler(SamplerBindingType::Filtering),
        uniform_buffer::<DofPass>(true),
        depth,
    )));
    let shader_defs = if multisampled { vec![ShaderDefVal::Bool("MULTISAMPLED".into(), true)] } else { vec![] };
    let pipeline = world.resource_mut::<PipelineCache>().queue_render_pipeline(RenderPipelineDescriptor {
        label: Some(if multisampled { "dof_pass_msaa" } else { "dof_pass" }.into()),
        layout: vec![layout.clone()],
        vertex: fullscreen_shader_vertex_state(),
        fragment: Some(FragmentState {
            shader: PASS_SHADER,
            shader_defs,
            entry_point: "fragment".into(),
            targets: vec![Some(ColorTargetState { format: TextureFormat::bevy_default(), blend: None, write_mask: ColorWrites::ALL })],
        }),
        primitive: PrimitiveState::default(),
        depth_stencil: None,
        multisample: MultisampleState::default(),
        push_constant_ranges: vec![],
        zero_initialize_workgroup_memory: false,
    });
    Variant { layout, pipeline }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The depth byte is the top 8 bits of the 24-bit z-buffer: the table of answers.md §4 (near
    /// 0.1, far 250), each band tried a little inside its two ends; the sky and the far plane are
    /// 255, a surface in the near plane 0.
    #[test]
    fn the_depth_byte_is_the_z_buffers_top_byte() {
        let at = |d: f32| depth_byte(d, 0.1, 250.0);
        for (byte, from, to) in [(255, 23.3, 250.0), (254, 12.2, 23.2), (253, 8.3, 12.1), (252, 6.3, 8.2), (251, 5.05, 6.2),
                                 (250, 4.25, 4.95), (249, 3.65, 4.15), (248, 3.2, 3.55), (247, 2.85, 3.1), (246, 2.6, 2.75)] {
            assert_eq!((at(from), at(to)), (byte, byte), "{from}-{to} m");
        }
        // the clamps: past the far plane, and nearer than the near plane
        assert_eq!((at(1000.0), at(0.05), at(0.1)), (255, 0, 0));
        // the other planes move the bands by a few percent (far 350, m02: byte 255 from 23.9 m; far 100,
        // e06 and the others: from 20.4 m)
        assert_eq!((depth_byte(23.5, 0.1, 350.0), depth_byte(24.0, 0.1, 350.0)), (254, 255));
        assert_eq!((depth_byte(20.0, 0.1, 100.0), depth_byte(20.5, 0.1, 100.0)), (254, 255));
    }

    /// The focus byte is `trunc(255 z)`, not the texel's `floor(z x 16777215) >> 16`: a surface at
    /// the focus distance reads a byte deeper (answers.md §4), and only a ray that hits nothing
    /// (the far clamp) reaches 255.
    #[test]
    fn the_focus_byte_truncates_and_the_two_quantisers_differ() {
        assert_eq!((focus_byte(50.0, 0.1, 250.0), depth_byte(50.0, 0.1, 250.0)), (254, 255));
        assert_eq!((focus_byte(5.2, 0.1, 250.0), depth_byte(5.2, 0.1, 250.0)), (250, 251));
        assert_eq!(focus_byte(250.0, 0.1, 250.0), 255);
        assert_eq!(focus_byte(249.0, 0.1, 250.0), 254);
        // a focus nearer than the near plane is the near plane's: byte 0
        assert_eq!(focus_byte(0.0, 0.1, 250.0), 0);
        // the aim points of answers.md §4's table, the bands' edges
        assert_eq!((focus_byte(23.1, 0.1, 250.0), focus_byte(23.2, 0.1, 250.0)), (253, 254));
        assert_eq!((focus_byte(12.1, 0.1, 250.0), focus_byte(12.2, 0.1, 250.0)), (252, 253));
        assert_eq!((focus_byte(4.9, 0.1, 250.0), focus_byte(5.1, 0.1, 250.0)), (249, 250));
    }

    /// Shader 0x1e's alpha in byte steps, with the combiner's stage clamp (answers.md §11): the scope's
    /// (S 255, bias 127) 0, 0.247, 0.498, 0.749 for n = 0..3 and 254 / 255 from n = 4 (the slope
    /// saturates at 1 before the bias of -1/255 is added); low health's (S 204) 38.4 / 255 a step
    /// against its bias, saturating at n = 7, so every n from 7 is the same alpha, `2 bias_byte / 255`.
    #[test]
    fn the_alpha_is_the_games_formula() {
        let scope = Bytes { s: SCOPE_S, focus: 254, bias: SCOPE_BIAS };
        let steps: Vec<f32> = (0..8).map(|n| alpha(scope, n)).collect();
        for (got, want) in steps.iter().zip([0.0, 63.0 / 255.0, 127.0 / 255.0, 191.0 / 255.0, 254.0 / 255.0, 254.0 / 255.0, 254.0 / 255.0, 254.0 / 255.0]) {
            assert!((got - want).abs() < 1e-6, "{steps:?}");
        }
        // low health at a quarter (bias byte 63, bias -0.506): sharp for n <= 3 (3 x 38.4 + 126 - 255
        // is under 0), 0.096, 0.247 and 0.398 at n = 4, 5 and 6 (the slope still under 1), and 126 / 255
        // = 0.494 for every n from 7 (the unclamped sum was 0.548 at 7, 0.699 at 8 and 1 from 10)
        let low = Bytes { s: LOW_S, focus: 247, bias: 63 };
        assert_eq!((alpha(low, 0), alpha(low, 3)), (0.0, 0.0));
        for (n, want) in [(4u32, 0.096), (5, 0.247), (6, 0.398)] {
            assert!((alpha(low, n) - want).abs() < 1e-3, "n {n}");
            assert!((alpha(low, n) - (38.4 * n as f32 + 126.0 - 255.0) / 255.0).abs() < 1e-5, "n {n}");
        }
        for n in [7, 8, 9, 10, 20, 100, 255] {
            assert!((alpha(low, n) - 126.0 / 255.0).abs() < 1e-6, "n {n}");
        }
    }

    /// The scope aimed far (focus 254, a wall at 50 m): answers.md §1's bands. The pixel's alpha is
    /// by its depth byte against the focus byte: fully blurred (254 / 255) under 5 m, 75% from
    /// 5.0-6.2 m, 50% to 8.2 m, 25% to 12.2 m, sharp from 12.2-23.2 m, and 25% for the far field and
    /// the sky.
    #[test]
    fn the_scope_aimed_far_makes_bands() {
        let focus = scope_bytes(50.0, 0.1, 250.0);
        assert_eq!(focus, Bytes { s: 255, focus: 254, bias: 127 });
        let alpha_at = |d: f32| alpha(focus, focus.focus.abs_diff(depth_byte(d, 0.1, 250.0)) as u32);
        assert!((alpha_at(2.0) - 254.0 / 255.0).abs() < 1e-6);
        assert!((alpha_at(4.9) - 254.0 / 255.0).abs() < 1e-6);
        assert!((alpha_at(5.5) - (3.0 * 64.0 - 1.0) / 255.0).abs() < 1e-6);
        assert!((alpha_at(7.0) - (2.0 * 64.0 - 1.0) / 255.0).abs() < 1e-6);
        assert!((alpha_at(10.0) - (64.0 - 1.0) / 255.0).abs() < 1e-6);
        assert_eq!((alpha_at(15.0), alpha_at(23.0)), (0.0, 0.0));
        assert!((alpha_at(30.0) - 63.0 / 255.0).abs() < 1e-6);
        assert!((alpha_at(250.0) - 63.0 / 255.0).abs() < 1e-6);
    }

    /// The low-health bias byte by hit points (answers.md §8's predictions): 0 / 6 / 25 / 63 / 102 at
    /// 49.9 / 47.6 / 40 / 25 / 10%, and the rest of §8's table. 30% is a knife edge: 127.5 x 0.4 is
    /// 51.0 in the real numbers and 50.99999 in single precision, the game's, so the byte is 50 there
    /// and 51 a little under (29.9%). S 204; the focus the hips' byte (Hawk 246, Flint and Brutus
    /// 247, Tex 248 at their camera booms).
    #[test]
    fn low_health_bytes_follow_the_hit_points() {
        for (hp, bias) in [(0.499, 0), (0.476, 6), (0.45, 12), (0.40, 25), (0.35, 38), (0.30, 50), (0.299, 51), (0.25, 63), (0.20, 76),
                           (0.14, 91), (0.10, 102), (0.05, 114), (0.03, 119), (0.01, 124), (0.0, 127)] {
            let b = low_health_bytes(hp, 3.2, 0.1, 250.0).expect("under half");
            assert_eq!((b.s, b.bias), (LOW_S, bias), "hp {hp}");
        }
        // from half up there's nothing (k <= 0, 0x7162b), at any health
        assert_eq!((low_health_bytes(0.5, 3.2, 0.1, 250.0), low_health_bytes(1.0, 3.2, 0.1, 250.0)), (None, None));
        // the focus byte by the hips' depth
        for (metres, byte) in [(2.9, 246), (3.2, 247), (3.4, 247), (3.9, 248)] {
            assert_eq!(low_health_bytes(0.2, metres, 0.1, 250.0).map(|b| b.focus), Some(byte), "{metres} m");
        }
    }

    /// The blur grows as the hit points fall (bias -hp / 0.5, not hp / 0.5 - 1), and with the stage
    /// clamp (answers.md §8, §11.3) **the far field, 7 or more byte steps from the focus (the 255
    /// band: everything past 23 m and the sky), is `2 bias_byte / 255` for every character**, its focus
    /// byte only placing the nearer bands: 0, 0.196, 0.494, 0.80 and 0.894 at 49.9, 40, 25, 10 and 5%
    /// for Hawk (focus 246, n = 9), Brutus (247, n = 8) and Tex (248, n = 7) alike. The effect starts
    /// from nothing at half health and never quite reaches 1 (0.996 at death).
    #[test]
    fn the_blur_grows_as_health_falls() {
        for (hp, want) in [(0.499, 0.0), (0.476, 0.047), (0.40, 0.196), (0.25, 0.494), (0.10, 0.80), (0.05, 0.894), (0.01, 0.973), (0.0, 0.996)] {
            for hips in [2.9, 3.4, 3.9] {
                let b = low_health_bytes(hp, hips, 0.1, 250.0).unwrap();
                let got = alpha(b, 255 - b.focus as u32);
                assert!((got - want).abs() < 0.0015, "hp {hp}, hips {hips} m (focus {}): {got}", b.focus);
            }
        }
        // it grows as health falls
        let far: Vec<f32> = [0.499, 0.45, 0.35, 0.25, 0.14, 0.05, 0.0].iter()
            .map(|&hp| { let b = low_health_bytes(hp, 3.9, 0.1, 250.0).unwrap(); alpha(b, 255 - b.focus as u32) }).collect();
        assert!(far.windows(2).all(|w| w[0] < w[1]), "{far:?}");
        // the nearer bands start at their own health (answers.md §11.3's rows): n = 6 below 45%, 5 below
        // 37.5%, 4 below 30%, 3 below 22.5%, 2 below 14.7%, 1 below 7.3%; each cell is (hp, n, alpha)
        for (hp, n, want) in [(0.45, 6, 0.0), (0.40, 6, 0.100), (0.25, 6, 0.398), (0.10, 6, 0.704), (0.35, 5, 0.051), (0.25, 5, 0.247),
                              (0.25, 4, 0.096), (0.10, 4, 0.402), (0.20, 3, 0.048), (0.20, 2, 0.0), (0.14, 2, 0.015), (0.10, 1, 0.0),
                              (0.05, 1, 0.045)] {
            let b = low_health_bytes(hp, 3.9, 0.1, 250.0).unwrap();
            assert!((alpha(b, n) - want).abs() < 0.0015, "hp {hp}, n {n}: {}", alpha(b, n));
        }
        // the character's own band (n = 0) never blurs, and the one next to it (n = 1) is sharp to 7.3%
        for hp in [0.499, 0.4, 0.25, 0.1, 0.08, 0.01, 0.0] {
            assert_eq!(alpha(low_health_bytes(hp, 3.9, 0.1, 250.0).unwrap(), 0), 0.0, "hp {hp}");
        }
        for hp in [0.499, 0.4, 0.25, 0.1, 0.08] {
            assert_eq!(alpha(low_health_bytes(hp, 3.9, 0.1, 250.0).unwrap(), 1), 0.0, "hp {hp}");
        }
    }

    /// `BF_DOF`'s windows: seconds, then an optional `:<hp%>` (a quarter without one).
    #[test]
    fn the_hook_windows_are_read() {
        assert_eq!(held_share("1.0-2.0", 1.5), Some(HELD_SHARE));
        assert_eq!(held_share("1.0-2.0", 2.0), None);
        assert_eq!(held_share("1.0-2.0:10,3-4:40", 3.5), Some(0.4));
        assert_eq!(held_share("1.0-2.0:10,3-4:40", 1.0), Some(0.1));
        assert_eq!(held_share("garbage", 1.0), None);
    }

    /// The focus takes its first value at once, then follows at DOF_FOCUS_RATE (cam+0x1f4 bit 0 and
    /// 0x40de20).
    #[test]
    fn the_focus_is_taken_at_once_and_then_followed() {
        let mut focus = Focus::default();
        assert!(!focus.taken);
        focus.depth = toward(3.2, 40.0, DOF_FOCUS_RATE / 30.0);
        assert!((focus.depth - (3.2 + 1000.0 / 30.0)).abs() < 1e-3);
    }
}
