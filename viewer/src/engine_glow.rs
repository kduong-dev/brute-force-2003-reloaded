//! The light of an own model's engines (#1022): each nozzle's inside, lit, and the soft green halo round
//! it. The game has nothing like it: it's Reloaded's own, after the Confederation's capital ship in the
//! game's movies, and all of it is made here, by code: no picture, and the model's .glb files are as they
//! were. What the movies show was measured, engine by engine (viewer/docs/own-models.md, "Its engines");
//! at each number here it says what of it is measured and what is by eye.
//!
//!  - **The inside** (`insides`): the disc of light at the nozzle's bottom, pale in the middle and greener
//!    toward its edge, and the bowl from it to the rim, lit green by it. They're drawn in place of the files'
//!    own, a disc that gives off more light than the screen can show, so plain white, and a dark bowl
//!    (own_models.rs `OwnModel::parts`), as a part of the model like any other, near and far: colours in
//!    its corners, that no light changes and fog does.
//!  - **The halo** (`Halo`, engine_glow.wgsl): the light's glare in the camera, which is what it is in the
//!    movies: about as many of the picture's pixels wide on a ship far off as on a near one, in one of them
//!    drawn out into a star along the picture's sides. The shader works it out for each pixel, by how far it
//!    looks past the middle of what's to be seen of the disc. So it's round and has the light in its middle
//!    from wherever it's seen, and there's no card to be seen from the side. Near by it's as wide as on the
//!    movies' nearest ship, to its nozzle, and from far off as wide in the picture as on their farthest
//!    (`SPREAD`). What stands in front of the nozzle hides it, and it's gone when the nozzle faces away. It
//!    stands still, as the ship does: the movies show no plume.
//!
//! The hull takes none of the light. (In the movies it does, next to the nozzles: MB05, MB19.)
//!
//! The halo isn't one of bevy's materials but is drawn by a pipeline of its own (`HaloPipeline`): a new kind of
//! material puts systems into `PreUpdate` and `PostUpdate`, and bevy then sorts both anew (`MaterialPlugin`,
//! tried first, moved 60 of the one's 64 systems and 115 of the other's 154: docs/testtools/captures.md,
//! `BF_SCHEDULE_DUMP`). This has one system, in the render world.

use bevy::asset::weak_handle;
use bevy::core_pipeline::core_3d::Transparent3d;
use bevy::ecs::query::ROQueryItem;
use bevy::ecs::system::{lifetimeless::SRes, SystemParamItem};
use bevy::pbr::{DrawMesh, MeshPipeline, MeshPipelineKey, NotShadowCaster, RenderMeshInstances, SetMeshBindGroup, SetMeshViewBindGroup, ViewKeyCache};
use bevy::prelude::*;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, RenderMesh};
use bevy::render::render_asset::{RenderAssetUsages, RenderAssets};
use bevy::render::render_phase::{AddRenderCommand, DrawFunctions, PhaseItem, PhaseItemExtraIndex, RenderCommand, RenderCommandResult, SetItemPipeline,
                                 TrackedRenderPass, ViewSortedRenderPhases};
use bevy::render::render_resource::binding_types::uniform_buffer;
use bevy::render::render_resource::{BindGroup, BindGroupEntries, BindGroupLayout, BindGroupLayoutEntries, Face, PipelineCache, RenderPipelineDescriptor,
                                    ShaderStages, SpecializedMeshPipeline, SpecializedMeshPipelineError, SpecializedMeshPipelines, UniformBuffer};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::view::{ExtractedView, NoFrustumCulling, RenderVisibleEntities};
use bevy::render::{Render, RenderApp, RenderSet};

use numbers::Numbers;

/// The halo's shader (src/engine_glow.wgsl).
const HALO_SHADER: Handle<Shader> = weak_handle!("e79743ca-9a42-49cd-bcb6-fd2eedae1372");
/// The box every halo is drawn in (`halo`).
const HALO_BOX: Handle<Mesh> = weak_handle!("0b7d6f7e-55c3-4b0e-9a0f-6c3a1d1f2e58");

/// The engines' green, linear: its red and its blue to a green of 1. Measured where the ship is seen
/// against black space (MB15, both lit engines, five frames: 0.46 to 0.51 and 0.49 to 0.56). In MB05, over
/// the dark hull, it's yellower (0.58 and 0.41), in MB19, over a blue planet, bluer (0.44 and 0.98).
const GREEN: Vec3 = Vec3::new(0.48, 1.0, 0.52);

/// The disc's light in the middle, linear: with the halo's before it, a pale green white, whiter near by than from
/// far off. By eye, for what the movies' come out at: (241, 252, 250) of 255 in MB19, near by, (212, 250, 210)
/// in MB15, far off (and (229, 252, 190) in MB05, (228, 252, 218) in MB03).
const CORE: Vec3 = Vec3::new(0.62, 0.92, 0.54);
/// How far out (a share of the disc's radius) it's that light, from where it falls off to `DISC_EDGE` at the
/// disc's edge. In MB03 and MB19 what's as bright as the middle is 0.43 to 0.46 as wide as the nozzle with
/// its rim, 0.6 to 0.7 of this disc.
const CORE_SHARE: f32 = 0.6;
/// How bright the disc's edge is, of GREEN. By eye.
const DISC_EDGE: f32 = 0.5;
/// How bright the bowl is at the disc and at the rim, of GREEN: with the halo before it, about the lit ring
/// round the core in MB03, (137, 153, 116) of 255. By eye.
const BOWL: (f32, f32) = (0.36, 0.07);

/// How bright the halo is as far out as the disc's edge, to a core of 1, linear. Measured, from how it falls off
/// outside the nozzle: 0.26 in MB15, 0.25 to 0.37 in MB19 and 0.14 to 0.28 in MB05.
const AT_THE_DISC: f32 = 0.27;
/// The disc's radius, in the nozzle's (`Engine::mouth`): the capital ship's side engines' (`disc` / `mouth`; its
/// middle one's is 0.69).
const DISC: f32 = 0.81;
/// How far in from the rim the disc is, in the nozzle's radii: the side engines' too (`depth` / `mouth`). (The middle
/// one's is 0.74 in: with these two numbers its halo is up to 0.8 m off the light's middle, of a disc 18.6 m across.)
const DEPTH: f32 = 0.93;
/// How far (the nozzle's radii) the halo falls to 1 / e in, again and again: it falls off as an exponential does.
/// Measured in MB19: 0.52 and 0.59. (0.29 to 0.45 in MB05.)
const FADE: f32 = 0.55;
/// The least that fall may measure in the picture, a share of the picture's height: from far off the halo is wider
/// than FADE makes it. Measured in MB15, whose ship is the farthest off: 3.8 and 4.0 of the picture's 432 lines,
/// at every distance the ship has in it (1.6 to 1.7 of the nozzle's radii). In the game's picture, 55.4
/// degrees high, it's more than FADE from 620 m off (the ship's side engines) and 780 m (its middle one).
const SPREAD: f32 = 0.009;
/// The bell curves the halo is made up of: how wide each is, in FADEs, and how much of it there is. Their sum is
/// within a fiftieth of an exponential, from the bowl to past where it can be seen (a least squares fit;
/// `the_halo_falls_off_as_measured`), and has no spike in the middle, as that would.
const BELLS: [(f32, f32); 3] = [(0.85, 0.3109), (1.53, 0.2015), (2.525, 0.0407)];
/// How far out (FADEs) the last of the halo is. From half as far on it's taken down to nothing, so that its box has
/// no edge to be seen: by there it's under a thirtieth of the core.
const REACH: f32 = 7.5;
/// The cosines, of the angle between the way a nozzle points and the way from its rim to the eye, at which the
/// halo is gone and at which it's whole: 90 degrees, where the last of the nozzle's inside goes behind the rim, and
/// right behind it. By eye. At MB05's 50 degrees it comes to 0.19 of the core at the disc's edge (`AT_THE_DISC`),
/// for the 0.14 to 0.28 measured there.
const SEEN: (f32, f32) = (0.0, 1.0);

/// How many sides a nozzle's inside has (`insides`). The ship's own have 16 near by and 10 far off.
const SIDES: usize = 32;

/// How far off (m) a corner of the files' may be from where `Engine` has it (`Engine::holds`).
const SLACK: f32 = 0.05;

/// One of a model's engines: its nozzle, which points straight aft (-x), in the model's .glb files' frame (m).
#[derive(Debug)]
pub struct Engine {
    /// the middle of its rim
    pub rim: Vec3,
    /// the bowl's radius at the rim: the nozzle's, which its halo is measured in
    pub mouth: f32,
    /// the disc of light's radius, the bowl's at its bottom
    pub disc: f32,
    /// how far in from the rim the disc is
    pub depth: f32,
}

impl Engine {
    /// Whether triangle `t` of the model's file (its corners in the file's frame) is of this nozzle's inside,
    /// which `insides` draws in its place: every corner is on the disc's edge or in its middle, or on
    /// the bowl's edge at the rim.
    pub fn holds(&self, t: [Vec3; 3]) -> bool {
        t.iter().all(|p| {
            let (deep, out) = (p.x - self.rim.x, (p.yz() - self.rim.yz()).length());
            let is = |at: f32, radius: f32| (deep - at).abs() < SLACK && (out - radius).abs() < SLACK;
            is(0.0, self.mouth) || is(self.depth, self.disc) || is(self.depth, 0.0)
        })
    }

    /// Where its halo goes, in the file's frame: the middle of its rim, its x axis pointing out of the nozzle,
    /// its size the nozzle's radius (engine_glow.wgsl).
    pub fn halo(&self) -> Transform {
        Transform { translation: self.rim, rotation: Quat::from_rotation_y(std::f32::consts::PI), scale: Vec3::splat(self.mouth) }
    }
}

/// The insides of `engines`' nozzles as one mesh, in the model's file's frame: each its disc and its bowl, with
/// the light they give in their corners' colours. For a material that no light changes (`unlit`). It's
/// round where the files' nozzles have corners, and just so much wider that its flats touch their corners:
/// what of it is past the rim's edge is behind the rim.
pub fn insides(engines: &[Engine]) -> Mesh {
    let (mut places, mut normals, mut colours, mut indices) = (vec![], vec![], vec![], vec![]);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let wider = 1.0 / (std::f32::consts::PI / SIDES as f32).cos();
    for e in engines {
        let slant = Vec2::new(e.mouth - e.disc, e.depth).normalize();
        // its rings, from the disc's middle to its edge and up the bowl: how far aft of the disc, the radius, the
        // way it faces (aft, and in to the axis) and the light
        let disc = [0.0, CORE_SHARE, (1.0 + CORE_SHARE) / 2.0, 1.0].map(|out: f32| {
            let light = CORE.lerp(GREEN * DISC_EDGE, smooth(((out - CORE_SHARE) / (1.0 - CORE_SHARE)).clamp(0.0, 1.0)));
            (0.0, e.disc * out, Vec2::X, light)
        });
        let bowl = [0.0, 0.25, 0.5, 0.75, 1.0].map(|up: f32| {
            let light = GREEN * (BOWL.1 + (BOWL.0 - BOWL.1) * (1.0 - up) * (1.0 - up));
            (e.depth * up, e.disc + (e.mouth - e.disc) * up, slant, light)
        });
        for rings in [&disc[..], &bowl[..]] {
            for (k, &(aft, radius, faces, light)) in rings.iter().enumerate() {
                let first = places.len() as u32;
                for i in 0..SIDES {
                    let (s, c) = (std::f32::consts::TAU * i as f32 / SIDES as f32).sin_cos();
                    places.push((e.rim + Vec3::new(e.depth - aft, radius * wider * c, radius * wider * s)).to_array());
                    normals.push([-faces.x, -faces.y * c, -faces.y * s]);
                    colours.push([light.x, light.y, light.z, 1.0]);
                }
                if k == 0 {
                    continue;
                }
                for i in 0..SIDES as u32 {
                    let next = (i + 1) % SIDES as u32;
                    let (inner, outer) = (first - SIDES as u32, first);
                    indices.extend([inner + i, outer + next, outer + i]);
                    // (the disc's middle is one point)
                    if rings[k - 1].1 > 0.0 {
                        indices.extend([inner + i, inner + next, outer + next]);
                    }
                }
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}

/// What the shader takes (engine_glow.wgsl `Halo`), the same for every halo: what's an engine's own is its
/// entity's place, turn and size. (In a module of its own: the derive's own checks read as unused.)
mod numbers {
    #![allow(dead_code)]
    use bevy::{prelude::*, render::render_resource::ShaderType};

    /// The constants above, as the shader has them.
    #[derive(Clone, Copy, ShaderType)]
    pub struct Numbers {
        /// rgb its light at the disc's edge, w how far out that is (FADEs)
        pub light: Vec4,
        /// xyz how wide its three bell curves are, w how far out the last of it is (the nozzle's radii)
        pub widths: Vec4,
        /// xyz how much of each there is, w SPREAD, by half the picture's height and in FADEs
        pub shares: Vec4,
        /// SEEN's two, DEPTH, DISC
        pub shape: Vec4,
    }
}

impl Default for Numbers {
    fn default() -> Numbers {
        let [a, b, c] = BELLS;
        Numbers { light: (GREEN * AT_THE_DISC).extend(DISC / FADE), widths: Vec4::new(a.0, b.0, c.0, REACH) * FADE,
                  shares: Vec4::new(a.1, b.1, c.1, 2.0 * SPREAD / FADE), shape: Vec4::new(SEEN.0, SEEN.1, DEPTH, DISC) }
    }
}

/// An engine's halo (`halo`).
#[derive(Component, Clone, Copy, ExtractComponent)]
pub struct Halo;

/// A halo to spawn at `at` (`Engine::halo`, in its parent's frame). It's drawn in a box, which the shader puts round
/// the light's middle and makes as large as the halo reaches; the box is put in the store with the first of them, so
/// a map without one has nothing of it. It has no bounds to be left out of a view by (`NoFrustumCulling`): the map
/// editor takes a thing's size from its parts' bounds, and points at what has them.
pub fn halo(meshes: &mut Assets<Mesh>, at: Transform) -> impl Bundle + use<> {
    if !meshes.contains(&HALO_BOX) {
        meshes.insert(&HALO_BOX, Cuboid::new(2.0, 2.0, 2.0).mesh().build());
    }
    (Halo, Mesh3d(HALO_BOX), at, NoFrustumCulling, NotShadowCaster, Name::new("engine halo"))
}

/// The halos' shader and their drawing.
pub fn plugin(app: &mut App) {
    app.world_mut().resource_mut::<Assets<Shader>>().insert(&HALO_SHADER, Shader::from_wgsl(include_str!("engine_glow.wgsl"), file!()));
    app.add_plugins((ExtractComponentPlugin::<Halo>::default(), DrawPlugin));
}

/// The halos' drawing, in the render world.
struct DrawPlugin;

impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.add_render_command::<Transparent3d, DrawHalo>()
            .init_resource::<SpecializedMeshPipelines<HaloPipeline>>()
            .add_systems(Render, queue_halos.in_set(RenderSet::QueueMeshes));
    }

    fn finish(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.init_resource::<HaloPipeline>();
    }
}

/// How a halo is drawn: as bevy draws any mesh, but by its own shader, which takes `Numbers` (group 2).
#[derive(Resource)]
struct HaloPipeline {
    mesh: MeshPipeline,
    layout: BindGroupLayout,
    numbers: BindGroup,
}

impl FromWorld for HaloPipeline {
    fn from_world(world: &mut World) -> HaloPipeline {
        let (device, queue) = (world.resource::<RenderDevice>(), world.resource::<RenderQueue>());
        let layout = device.create_bind_group_layout("engine_halo", &BindGroupLayoutEntries::single(ShaderStages::VERTEX_FRAGMENT, uniform_buffer::<Numbers>(false)));
        let mut buffer = UniformBuffer::from(Numbers::default());
        buffer.write_buffer(device, queue);
        let numbers = device.create_bind_group("engine_halo", &layout, &BindGroupEntries::single(&buffer));
        HaloPipeline { mesh: world.resource::<MeshPipeline>().clone(), layout, numbers }
    }
}

impl SpecializedMeshPipeline for HaloPipeline {
    type Key = MeshPipelineKey;

    /// Bevy's own for a see-through mesh with its colours multiplied out: the shader gives an alpha of 0, by which
    /// it's added to the picture and the picture's alpha (the glare's keys, glare.rs) is left as it is; it
    /// writes no depth. Only the far sides of its box are drawn, so each pixel has it once wherever the eye is, inside
    /// it too.
    fn specialize(&self, key: MeshPipelineKey, layout: &MeshVertexBufferLayoutRef) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {
        let mut pipeline = self.mesh.specialize(key | MeshPipelineKey::BLEND_PREMULTIPLIED_ALPHA, layout)?;
        pipeline.label = Some("engine_halo".into());
        pipeline.vertex.shader = HALO_SHADER;
        if let Some(fragment) = pipeline.fragment.as_mut() {
            fragment.shader = HALO_SHADER;
        }
        pipeline.layout.push(self.layout.clone());
        pipeline.primitive.cull_mode = Some(Face::Front);
        Ok(pipeline)
    }
}

/// A halo's draw: bevy's for a mesh, with `Numbers` where a material's group is.
type DrawHalo = (SetItemPipeline, SetMeshViewBindGroup<0>, SetMeshBindGroup<1>, SetNumbers<2>, DrawMesh);

/// Binds `Numbers`, as group `I`.
struct SetNumbers<const I: usize>;

impl<P: PhaseItem, const I: usize> RenderCommand<P> for SetNumbers<I> {
    type Param = SRes<HaloPipeline>;
    type ViewQuery = ();
    type ItemQuery = ();

    fn render<'w>(_item: &P, _view: ROQueryItem<'w, ()>, _entity: Option<ROQueryItem<'w, ()>>, pipeline: SystemParamItem<'w, '_, Self::Param>,
                  pass: &mut TrackedRenderPass<'w>) -> RenderCommandResult {
        pass.set_bind_group(I, &pipeline.into_inner().numbers, &[]);
        RenderCommandResult::Success
    }
}

/// Each view's halos, put among its see-through things as bevy puts a mesh of a see-through material
/// (bevy_pbr's `queue_material_meshes`).
fn queue_halos(halos: Query<(), With<Halo>>, views: Query<(&ExtractedView, &RenderVisibleEntities)>, keys: Res<ViewKeyCache>,
               (meshes, instances): (Res<RenderAssets<RenderMesh>>, Res<RenderMeshInstances>), draws: Res<DrawFunctions<Transparent3d>>,
               pipeline: Res<HaloPipeline>, mut pipelines: ResMut<SpecializedMeshPipelines<HaloPipeline>>, cache: Res<PipelineCache>,
               mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>) {
    if halos.is_empty() {
        return;
    }
    let Some(mesh) = meshes.get(&HALO_BOX) else { return };
    let draw_function = draws.read().id::<DrawHalo>();
    for (view, seen) in &views {
        let (Some(phase), Some(&key)) = (phases.get_mut(&view.retained_view_entity), keys.get(&view.retained_view_entity)) else { continue };
        let key = key | MeshPipelineKey::from_bits_retain(mesh.key_bits.bits());
        let pipeline = match pipelines.specialize(&cache, &pipeline, key, &mesh.layout) {
            Ok(id) => id,
            Err(e) => {
                error!("the engines' halos can't be drawn: {e}");
                return;
            }
        };
        let far = view.rangefinder3d();
        for &(entity, main) in seen.iter::<Mesh3d>().filter(|(entity, _)| halos.contains(*entity)) {
            let Some(instance) = instances.render_mesh_queue_data(main) else { continue };
            phase.add(Transparent3d { entity: (entity, main), pipeline, draw_function, distance: far.distance_translation(&instance.translation), batch_range: 0..1,
                                      extra_index: PhaseItemExtraIndex::None, indexed: true });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    /// Near by the halo falls off as measured: to 1 / e every FADE, within a fiftieth, from the disc's edge on; and
    /// from where it's taken down to nothing it's under a thirtieth of the core.
    #[test]
    fn the_halo_falls_off_as_measured() {
        let h = Numbers::default();
        let at = |r: f32| (0..3).map(|i| h.light.y * h.light.w.exp() * h.shares[i] * (-0.5 * (r / h.widths[i]).powi(2)).exp()).sum::<f32>();
        assert!((at(DISC) / AT_THE_DISC - 1.0).abs() < 0.02, "{}", at(DISC));
        for r in (7..=35).map(|r| r as f32 / 10.0) {
            let wanted = AT_THE_DISC * ((DISC - r) / FADE).exp();
            assert!((at(r) / wanted - 1.0).abs() < 0.02, "{r}: {} for {wanted}", at(r));
        }
        assert!(at(REACH * FADE * 0.5) < 0.03);
    }

    /// A nozzle's inside faces out of it, back and in to its axis, and nothing of it is outside; its light is a
    /// green white in the middle, and goes down from there to the rim, green all the way.
    #[test]
    fn a_nozzles_inside_faces_out_of_it() {
        let e = Engine { rim: Vec3::new(-300.0, 6.0, 60.0), mouth: 10.0, disc: 8.0, depth: 9.0 };
        let mesh = insides(std::slice::from_ref(&e));
        let three = |a| match mesh.attribute(a) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|&p| Vec3::from(p)).collect::<Vec<_>>(),
            _ => panic!("not there"),
        };
        let (places, normals) = (three(Mesh::ATTRIBUTE_POSITION), three(Mesh::ATTRIBUTE_NORMAL));
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("no colours") };
        let corners: Vec<usize> = mesh.indices().unwrap().iter().collect();
        assert_eq!(corners.len() / 3, SIDES * (1 + 2 * 2 + 4 * 2));
        for t in corners.chunks_exact(3) {
            let [a, b, c] = [places[t[0]], places[t[1]], places[t[2]]];
            let front = (b - a).cross(c - a).normalize();
            assert!(front.x < -0.1, "{a} {b} {c} faces the bow: {front}");
            assert!(front.dot(normals[t[0]]) > 0.99, "{front} for {}", normals[t[0]]);
            let mid = (a + b + c) / 3.0 - e.rim;
            assert!(front.yz().dot(mid.yz()) < 1e-3, "{a} {b} {c} faces out from the axis");
        }
        for (p, c) in places.iter().zip(colours) {
            let (deep, out) = (p.x - e.rim.x, (p.yz() - e.rim.yz()).length());
            assert!((-1e-3..=e.depth + 1e-3).contains(&deep) && out <= e.mouth * 1.01);
            assert!(c[1] > c[0] && c[1] > c[2]);
        }
        let green: Vec<f32> = colours.chunks_exact(SIDES).map(|ring| ring[0][1]).collect();
        assert!(green.windows(2).all(|w| w[1] <= w[0]), "{green:?}");
        assert!(green[0] > 0.9 && green[green.len() - 1] < 0.1);
    }

    /// What's taken out of a model's file for it is the disc, whose triangles meet in its middle, and the bowl's
    /// wall, not the rim's flat face round it.
    #[test]
    fn a_nozzle_knows_its_own_triangles() {
        let e = Engine { rim: Vec3::new(-300.0, 6.0, 60.0), mouth: 10.0, disc: 8.0, depth: 9.0 };
        let at = |deep: f32, radius: f32, turn: f32| e.rim + Vec3::new(deep, radius * turn.cos(), radius * turn.sin());
        assert!(e.holds([at(9.0, 0.0, 0.0), at(9.0, 8.0, 0.0), at(9.0, 8.0, 0.4)]));
        assert!(e.holds([at(9.0, 8.0, 0.0), at(0.0, 10.0, 0.0), at(0.0, 10.0, 0.4)]));
        assert!(!e.holds([at(0.0, 10.0, 0.0), at(0.0, 13.0, 0.0), at(0.0, 13.0, 0.4)]));
        assert!(!e.holds([at(0.0, 10.0, 0.0), at(0.0, 10.0, 0.4), at(0.0, 13.0, 0.4)]));
    }

    /// Its halo stands on the rim, points aft and is as large as the nozzle.
    #[test]
    fn a_halo_points_out_of_its_nozzle() {
        let e = Engine { rim: Vec3::new(-300.0, 6.0, 60.0), mouth: 10.0, disc: 8.0, depth: 9.0 };
        let at = e.halo();
        assert!((at.transform_point(Vec3::X) - Vec3::new(-310.0, 6.0, 60.0)).length() < 1e-3);
        assert_eq!(at.transform_point(Vec3::ZERO), e.rim);
    }
}
