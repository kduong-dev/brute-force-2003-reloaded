//! Brightness (Settings 4, #509; the Video tab's last row, viewer/docs/settings.md "Video"): a pass over
//! the 3D view that lightens or darkens it, after the world's own passes and before the scope's frame
//! and the HUD, so only the 3D view changes (the HUD and the menus are drawn after it, bevy_ui's pass
//! runs after `EndMainPassPostProcessing`).
//!
//! **Why a pass of its own.** The demo draws without bevy's tone mapping (`Tonemapping::None`,
//! `level_scene::console_look`, as the console's pictures are the frame buffer's values as they are),
//! and bevy's `ColorGrading` is part of that tone mapping pass, which does nothing for a camera without
//! one: its exposure and gamma would change nothing here. So this is a render graph node in the manner of
//! the glare's (src/glare.rs) and the scope's.
//!
//! **The curve.** The console's one picture control is its gamma ramp, which the game sets to the identity
//! at start-up (`FUN_00067d90` with 1.0, called at 0x68497; it is called with 1.27 under a condition not
//! read, the code-map's front-end-movies-and-text.md): a 256-entry table the video output applies to the
//! frame buffer's stored values, so the pass does the same: each colour channel's stored (sRGB) value
//! `s` goes to `s ^ (1 / gamma)`, which keeps black and white where they are and moves the middle
//! (`src/brightness.wgsl`). The row's `brightness` setting (0 to 2, 1 as drawn) maps to a gamma of
//! `GAMMA_BASE ^ (brightness - 1)` (`gamma`): 1 at the default, 1.7 at the right end (twice as bright
//! as drawn: 100% to 200%), 0.59 at the left. The base is a fit by eye, not the game's (it has no such
//! control); 1.27, the console's PAL gamma, is 145%. Nothing is added to the graph at 1: a camera has
//! the pass only while the setting is something else (`follow`), so the default picture is the one the
//! demo drew before this ticket, to the pixel (the captures of the default run repeat).
//!
//! **Not brightened**: what is drawn after the pass (the HUD, the menus, the scope's frame and its smear),
//! and the heat camera's figures of the Vengar view (a second camera that draws over the first's picture,
//! play_vengar.rs): a limit of this first version, which the Vengar view's own look hides.
//!
//! Test hook: `BF_BRIGHTNESS=<0 to 2>` is the setting's hook (play_settings.rs): a capture run can show
//! the pass from its first frame without a settings file.

use bevy::{
    asset::weak_handle,
    core_pipeline::{
        core_3d::graph::Core3d,
        fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    },
    ecs::query::QueryItem,
    image::BevyDefault,
    prelude::*,
    render::{
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponentPlugin, UniformComponentPlugin},
        render_graph::{NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, ViewNode, ViewNodeRunner},
        render_resource::{
            binding_types::{texture_2d, uniform_buffer}, BindGroupEntries, BindGroupLayout, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState,
            ColorWrites, FragmentState, MultisampleState, Operations, PipelineCache, PrimitiveState, RenderPassColorAttachment, RenderPassDescriptor,
            RenderPipelineDescriptor, ShaderStages, TextureFormat, TextureSampleType,
        },
        renderer::{RenderContext, RenderDevice},
        view::ViewTarget,
        RenderApp,
    },
};

use super::settings::Settings;
use super::MainCamera;

/// The pass's shader (src/brightness.wgsl).
const PASS_SHADER: Handle<Shader> = weak_handle!("6a1c9e53-2d7b-4f08-b3a4-9e5d1c7f2b86");

/// The base of the curve: gamma = `GAMMA_BASE` to the power (brightness - 1). A fit by eye (see the module
/// notes): 1.7 makes the ends of the row a visible step on either side of the default (100% and 200%
/// show a 0.5 grey as 0.66, 0% as 0.31) while black and white stay put, so no setting leaves a
/// screen the player can't read, whatever the file says in its 0 to 2.
pub const GAMMA_BASE: f32 = 1.7;

/// The gamma a brightness setting means (the module notes): 1 at 1.
pub fn gamma(brightness: f32) -> f32 {
    GAMMA_BASE.powf(brightness - 1.0)
}

/// The exponent the pass raises a stored value to, 1 / gamma: below 1 brightens, above darkens.
pub fn exponent(brightness: f32) -> f32 {
    1.0 / gamma(brightness)
}

/// The camera's setting for the pass (src/brightness.wgsl `Brightness`). (In a module of its own: the
/// derive's own checks read as unused.)
mod pass {
    #![allow(dead_code)]
    use bevy::{prelude::*, render::{extract_component::ExtractComponent, render_resource::ShaderType}};

    /// A camera that runs the brightness pass, and what it does.
    #[derive(Component, Clone, Copy, Default, Debug, PartialEq, ExtractComponent, ShaderType)]
    pub struct Brightness {
        /// x: the exponent the picture's stored values are raised to (`exponent`)
        pub curve: Vec4,
    }
}
use pass::Brightness;

/// Gives the main camera the pass while the setting isn't 1, and takes it away at 1 (and a camera made
/// later, a new level's, the same frame: the pass runs from its first picture). Runs every frame and
/// writes nothing at the default.
fn follow(settings: Res<Settings>, mut commands: Commands, cameras: Query<(Entity, Option<&Brightness>), With<MainCamera>>) {
    let want = (settings.brightness != 1.0).then(|| Brightness { curve: Vec4::new(exponent(settings.brightness), 0.0, 0.0, 0.0) });
    for (camera, now) in &cameras {
        match (want, now) {
            (Some(w), Some(n)) if *n == w => {}
            (Some(w), _) => {
                commands.entity(camera).insert(w);
            }
            (None, Some(_)) => {
                commands.entity(camera).remove::<Brightness>();
            }
            (None, None) => {}
        }
    }
}

/// Adds the pass: its component and uniform, `follow`, and the node, after the glare and the Vengar view's
/// pass and before the scope's frame (so after `scope_view::plugin` and `vengar::plugin`, whose labels
/// the edges name).
pub fn plugin(app: &mut App) {
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    shaders.insert(&PASS_SHADER, Shader::from_wgsl(include_str!("../brightness.wgsl"), file!()));
    app.add_plugins((ExtractComponentPlugin::<Brightness>::default(), UniformComponentPlugin::<Brightness>::default(), PassPlugin))
        .add_systems(Update, follow);
}

/// The node in the render graph.
struct PassPlugin;

impl Plugin for PassPlugin {
    fn build(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.add_render_graph_node::<ViewNodeRunner<BrightnessNode>>(Core3d, BrightnessLabel)
            .add_render_graph_edges(Core3d, (bf_viewer::glare::GlareLabel, BrightnessLabel, super::scope_view::ScopeLabel))
            .add_render_graph_edges(Core3d, (super::vengar::VengarLabel, BrightnessLabel));
    }

    fn finish(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.init_resource::<BrightnessPipeline>();
    }
}

/// The node's label.
#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
pub(super) struct BrightnessLabel;

/// The pass (src/brightness.wgsl): the view's picture into its next one, each channel's stored value to the
/// exponent.
#[derive(Default)]
struct BrightnessNode;

impl ViewNode for BrightnessNode {
    type ViewQuery = (&'static ViewTarget, &'static Brightness, &'static DynamicUniformIndex<Brightness>);

    fn run(&self, _graph: &mut RenderGraphContext, context: &mut RenderContext, (target, _pass, index): QueryItem<Self::ViewQuery>, world: &World)
           -> Result<(), NodeRunError> {
        let pipe = world.resource::<BrightnessPipeline>();
        // (the pipeline still compiling, or no uniform yet: the picture goes on as it is)
        let Some(pipeline) = world.resource::<PipelineCache>().get_render_pipeline(pipe.pipeline) else { return Ok(()) };
        let Some(uniforms) = world.resource::<ComponentUniforms<Brightness>>().uniforms().binding() else { return Ok(()) };
        let post = target.post_process_write();
        let bind_group = context.render_device().create_bind_group("brightness_pass", &pipe.layout, &BindGroupEntries::sequential((post.source, uniforms.clone())));
        let mut draw = context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("brightness_pass"),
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

/// The pass's pipeline: the picture (read by texel) and the setting, into a picture of the view's own format.
#[derive(Resource)]
struct BrightnessPipeline {
    layout: BindGroupLayout,
    pipeline: CachedRenderPipelineId,
}

impl FromWorld for BrightnessPipeline {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>().clone();
        let layout = device.create_bind_group_layout("brightness_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
            texture_2d(TextureSampleType::Float { filterable: true }),
            uniform_buffer::<Brightness>(true),
        )));
        let pipeline = world.resource::<PipelineCache>().queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("brightness_pass".into()),
            layout: vec![layout.clone()],
            vertex: fullscreen_shader_vertex_state(),
            fragment: Some(FragmentState {
                shader: PASS_SHADER,
                shader_defs: vec![],
                entry_point: "fragment".into(),
                targets: vec![Some(ColorTargetState { format: TextureFormat::bevy_default(), blend: None, write_mask: ColorWrites::ALL })],
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            push_constant_ranges: vec![],
            zero_initialize_workgroup_memory: false,
        });
        BrightnessPipeline { layout, pipeline }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1 is as drawn (gamma 1, exponent 1, so the pass isn't added); more is brighter (an exponent below 1:
    /// a 0.5 grey goes up), less darker; the ends of the setting's range are a clear step either way and
    /// black and white never move.
    #[test]
    fn brightness_is_a_gamma_curve_about_one() {
        assert_eq!((gamma(1.0), exponent(1.0)), (1.0, 1.0));
        let grey = |b: f32| 0.5f32.powf(exponent(b));
        assert!(grey(2.0) > 0.65 && grey(2.0) < 0.67, "{}", grey(2.0));
        assert!(grey(0.0) > 0.30 && grey(0.0) < 0.32, "{}", grey(0.0));
        assert!((0..20).map(|i| i as f32 / 10.0).map(grey).collect::<Vec<_>>().windows(2).all(|w| w[1] > w[0]), "brighter with every step");
        for b in [0.0, 0.5, 1.0, 1.5, 2.0] {
            assert_eq!((0.0f32.powf(exponent(b)), 1.0f32.powf(exponent(b))), (0.0, 1.0), "black and white stay at {b}");
        }
        // the console's PAL gamma, 1.27 (FUN_00067d90's second call), is 145% on this curve
        assert!((gamma(1.45) - 1.27).abs() < 0.01, "{}", gamma(1.45));
    }
}
