//! Two leaks of bevy 0.16.1's renderer, closed from outside (#1058; viewer/docs/testtools/memory.md). Not game
//! behaviour, and nothing drawn changes. Neither settles: each goes on for as long as the game is played.
//!
//! **Material slabs** (`part_textures`). Where the graphics card has binding arrays, bevy binds `StandardMaterial`s
//! many at a time: a *slab*, one bind group and two buffers, takes materials until it holds 2048 textures and samplers
//! (bevy_pbr's material_bind_groups.rs, `MaterialBindlessSlab`; AUTO_BINDLESS_SLAB_RESOURCE_LIMIT). Its count of them
//! goes wrong when one material has the same texture in several slots: going in, every slot counts
//! (`insert_resources`: each that the slab didn't have before the material came), coming out the texture counts
//! once (`free`). A material that changes is taken out and put in again, so each change of such a material leaves its
//! slab looking fuller than it is, until it takes nothing more though it is all but empty. Bevy then makes another
//! slab, and never lets one go.
//! Reloaded has many of those. A character's skin is its own image as the colour and as the specular map
//! (bf_viewer's scene.rs `material`), and as the glow too once a lamp lights it (play.rs `lamp_characters`), which
//! changes the material as the character moves through the light. An empty slot is bevy's stand-in image
//! (`FallbackImage`), so a material with several empty slots does the same whenever its slab had none.
//! Measured on mp1 with three bots: 12 slabs after 2 minutes of one match; with `lamp_characters` left out, one.
//! The cure, in the render world before bevy prepares the materials: no material reaches bevy with a texture twice.
//! Its second slot and those after get the same texture, view and sampler under names of their own (`Names`): bevy
//! tells them apart by its ids, the card has the one texture. And a material with no texture (PLAIN) goes into the
//! first slab before any other and stays, so the stand-in image never leaves it. The main world's materials are left
//! as they are. A card without binding arrays has no slabs, and nothing is done there.
//!
//! **Meshes that are gone** (`living`). Bevy keeps, for each type of material, when each of its meshes last changed
//! (bevy_pbr's material.rs, `EntitySpecializationTicks`), from a list of the frame's changed ones
//! (`EntitiesNeedingSpecialization`). For a type that casts shadows the list also gets every entity that lost its
//! `NotShadowCaster`, those despawned with it included (light.rs, `check_light_entities_needing_specialization`), and of
//! any type of material. The renderer first forgets the frame's despawned meshes and then takes in the list
//! (`extract_entities_needs_specialization`), so each of them is back for good. Measured on mp1: about 1,590
//! entries a map in each of the five types' tables, which double as they fill: 2.7 MB in all at the 10th map of a
//! run, 5.4 at the 19th, 10.9 at the 37th.
//! The cure: the gone taken off the list at the frame's end, before the renderer reads it. Each type of material
//! whose `MaterialPlugin` has its shadows on needs its own (`living`), added beside that plugin.
//!
//! At an upgrade of bevy, look whether `insert_resources` still counts slots and whether
//! `check_light_entities_needing_specialization` still lists the despawned (the test
//! `bevy_lists_a_despawned_mesh` fails once it doesn't): what is mended there can go here.
//! BF_MEM_LOG (play_memory.rs) shows the first: the bind groups rise through a match when it goes wrong.

use bevy::asset::uuid::Uuid;
use bevy::pbr::{EntitiesNeedingSpecialization, MaterialBindGroupAllocator, PreparedMaterial};
use bevy::platform::collections::HashMap;
use bevy::render::render_asset::{prepare_assets, ExtractedAssets, RenderAssets};
use bevy::render::render_resource::{Sampler, TextureView};
use bevy::render::texture::GpuImage;
use bevy::render::{Render, RenderApp, RenderSet};
use bf_viewer::level_scene::{LevelMaterial, LiquidMaterial};

use super::*;

/// The slots a `StandardMaterial` has for textures, with the bevy features Reloaded builds with (`slots`).
const SLOTS: usize = 8;

/// The first of the further names' ids (`Textures::name` counts up from it): a random number, as an asset's fixed
/// id is.
const FIRST_NAME: u128 = 0x5d0c_7a52_9f3e_4b61_8a17_0000_0000_0000;

/// The id, in the render world alone, of the material with no texture that stays in the first slab (see the module
/// notes): a random number.
const PLAIN: AssetId<StandardMaterial> = AssetId::Uuid { uuid: Uuid::from_u128(0x5d0c_7a52_9f3e_4b61_8a16_31c4_90d2_e57b) };

/// An image's further names: its ids for a material's second slot with it, its third and so on.
#[derive(Default)]
struct Names {
    ids: Vec<AssetId<Image>>,
    /// The image itself, held until the graphics card has it: bevy prepares a frame's images and materials in
    /// no set order, and tries a material whose image isn't there again the next frame.
    waiting: Option<Handle<Image>>,
}

/// The images that have further names (`part_textures`).
#[derive(Resource, Default)]
struct Textures {
    named: HashMap<AssetId<Image>, Names>,
    /// How many names have been given out, for the next one's id.
    given: u128,
    /// PLAIN has been put in.
    plain: bool,
}

impl Textures {
    /// The id of `image`'s n-th further name (from 0), given out now if it has none yet.
    fn name(&mut self, image: &Handle<Image>, n: usize) -> AssetId<Image> {
        let names = self.named.entry(image.id()).or_insert_with(|| Names { waiting: Some(image.clone()), ..default() });
        while names.ids.len() <= n {
            names.ids.push(AssetId::Uuid { uuid: Uuid::from_u128(FIRST_NAME + self.given) });
            self.given += 1;
        }
        names.ids[n]
    }

    /// The further names kept with their images: each stands for what its image is on the card now, and goes
    /// when its image has gone.
    fn follow(&mut self, images: &mut RenderAssets<GpuImage>) {
        self.named.retain(|&id, names| {
            let Some(image) = images.get(id).cloned() else {
                if names.waiting.is_none() {
                    for &name in &names.ids {
                        images.remove(name);
                    }
                }
                return names.waiting.is_some();
            };
            names.waiting = None;
            for &name in &names.ids {
                if images.get(name).is_none_or(|i| i.texture.id() != image.texture.id()) {
                    // (the same view and sampler: only bevy's ids for them are new)
                    let (view, sampler) = (TextureView::from((*image.texture_view).clone()), Sampler::from((*image.sampler).clone()));
                    images.insert(name, GpuImage { texture_view: view, sampler, ..image.clone() });
                }
            }
            true
        });
    }
}

/// A material's slots for textures, in bevy's order.
fn slots(m: &mut StandardMaterial) -> [&mut Option<Handle<Image>>; SLOTS] {
    [&mut m.base_color_texture, &mut m.emissive_texture, &mut m.metallic_roughness_texture, &mut m.occlusion_texture,
     &mut m.normal_map_texture, &mut m.depth_map, &mut m.specular_texture, &mut m.specular_tint_texture]
}

/// Each texture `m` has in several slots put under another name from its second slot on: `name` gives an
/// image's n-th further one (from 0).
fn part(m: &mut StandardMaterial, mut name: impl FnMut(&Handle<Image>, usize) -> AssetId<Image>) {
    let slots = slots(m);
    let held: [Option<AssetId<Image>>; SLOTS] = std::array::from_fn(|i| slots[i].as_ref().map(Handle::id));
    for i in 1..SLOTS {
        let before = held[..i].iter().filter(|h| h.is_some() && **h == held[i]).count();
        if let (true, Some(image)) = (before > 0, slots[i].as_mut()) {
            *image = Handle::Weak(name(image, before - 1));
        }
    }
}

/// The frame's new and changed materials on their way to bevy's slabs, no texture twice in one (see the
/// module notes).
fn part_textures(allocator: Res<MaterialBindGroupAllocator<StandardMaterial>>, mut extracted: ResMut<ExtractedAssets<PreparedMaterial<StandardMaterial>>>,
                 mut images: ResMut<RenderAssets<GpuImage>>, mut textures: ResMut<Textures>) {
    if !matches!(*allocator, MaterialBindGroupAllocator::Bindless(_)) {
        return;
    }
    if !std::mem::replace(&mut textures.plain, true) {
        extracted.extracted.insert(0, (PLAIN, StandardMaterial::default()));
    }
    let given = textures.given;
    for (_, m) in &mut extracted.extracted {
        part(m, |image, n| textures.name(image, n));
    }
    // (only when a name was given out, or an image came, changed or went)
    if textures.given != given || images.is_changed() {
        textures.follow(&mut images);
    }
}

/// The frame's changed meshes of material type `M` (`EntitiesNeedingSpecialization`) without those that are gone or
/// have another type's material (see the module notes).
fn drop_the_gone<M: Material>(mut changed: ResMut<EntitiesNeedingSpecialization<M>>, meshes: Query<(), With<MeshMaterial3d<M>>>) {
    changed.entities.retain(|&e| meshes.contains(e));
}

/// The plugin for a material type whose `MaterialPlugin` has its shadows on (see the module notes): in `Last`, after
/// bevy has made its list (PostUpdate) and before the renderer takes it.
pub fn living<M: Material>(app: &mut App) {
    app.add_systems(Last, drop_the_gone::<M>);
}

/// Both cures: the slabs' in the render world, and the gone taken off the lists of bevy's own material and the
/// levels' two (level_scene.rs `plugin`); the two other types with shadows add theirs themselves (play_stealth.rs,
/// play_vengar.rs).
pub fn plugin(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.init_resource::<Textures>()
            .add_systems(Render, part_textures.in_set(RenderSet::PrepareAssets).before(prepare_assets::<PreparedMaterial<StandardMaterial>>));
    }
    app.add_plugins((living::<StandardMaterial>, living::<LevelMaterial>, living::<LiquidMaterial>));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An image's handle, by a number of the test's.
    fn image(n: u128) -> Handle<Image> {
        Handle::Weak(AssetId::Uuid { uuid: Uuid::from_u128(n) })
    }

    /// A character's skin under a lamp, its image the colour, the glow and the specular map: three names, the first
    /// the image's own; the roughness map, which is another image, and the empty slots are left alone.
    #[test]
    fn a_texture_in_three_slots_gets_three_names() {
        let (skin, rough) = (image(1), image(2));
        let mut m = StandardMaterial { base_color_texture: Some(skin.clone()), emissive_texture: Some(skin.clone()), specular_texture: Some(skin.clone()),
                                       metallic_roughness_texture: Some(rough.clone()), ..default() };
        let mut textures = Textures::default();
        part(&mut m, |i, n| textures.name(i, n));
        let [colour, glow, roughness, occlusion, normal, depth, specular, tint] = slots(&mut m).map(|s| s.as_ref().map(Handle::id));
        assert_eq!((colour, roughness), (Some(skin.id()), Some(rough.id())));
        assert_eq!([occlusion, normal, depth, tint], [None; 4]);
        assert!(glow.is_some() && specular.is_some() && glow != specular && glow != colour && specular != colour);
        assert_eq!(textures.named.len(), 1, "only the skin has further names");
        assert_eq!(textures.named[&skin.id()].ids, [glow.unwrap(), specular.unwrap()]);
    }

    /// The same material prepared again, and another with the same image twice, get the names it has: none is given
    /// out a second time.
    #[test]
    fn names_are_kept() {
        let skin = image(1);
        let made = || StandardMaterial { base_color_texture: Some(skin.clone()), specular_texture: Some(skin.clone()), ..default() };
        let mut textures = Textures::default();
        let (mut a, mut b) = (made(), made());
        part(&mut a, |i, n| textures.name(i, n));
        part(&mut b, |i, n| textures.name(i, n));
        assert_eq!(a.specular_texture, b.specular_texture);
        assert_eq!(textures.given, 1);
        // (another image's are its own)
        let other = image(2);
        let mut c = StandardMaterial { base_color_texture: Some(other.clone()), specular_texture: Some(other), ..default() };
        part(&mut c, |i, n| textures.name(i, n));
        assert_ne!(c.specular_texture, a.specular_texture);
    }

    /// A material with no texture twice is left as it is, one with none included.
    #[test]
    fn a_material_with_no_texture_twice_is_left_alone() {
        let mut textures = Textures::default();
        for mut m in [StandardMaterial::default(),
                      StandardMaterial { base_color_texture: Some(image(1)), ..default() },
                      StandardMaterial { base_color_texture: Some(image(1)), emissive_texture: Some(image(2)), specular_tint_texture: Some(image(3)), ..default() }] {
            let before = slots(&mut m).map(|s| s.clone());
            part(&mut m, |i, n| textures.name(i, n));
            assert_eq!(slots(&mut m).map(|s| s.clone()), before);
        }
        assert!(textures.named.is_empty());
    }

    /// An app with bevy's list for its own material and the system that puts in it what lost its `NotShadowCaster`
    /// (PostUpdate, as `MaterialPlugin` has it), and two meshes without shadows in it, one of bevy's material and one
    /// of the levels'. The list as it stands after `change` and a frame, `living` in it or not.
    fn listed(cured: bool, change: impl Fn(&mut World, [Entity; 2])) -> (Vec<Entity>, [Entity; 2]) {
        let mut app = App::new();
        app.init_resource::<EntitiesNeedingSpecialization<StandardMaterial>>()
            .add_systems(PostUpdate, bevy::pbr::check_light_entities_needing_specialization::<StandardMaterial>);
        if cured {
            app.add_plugins(living::<StandardMaterial>);
        }
        let ours = app.world_mut().spawn((MeshMaterial3d::<StandardMaterial>::default(), bevy::pbr::NotShadowCaster)).id();
        let level = app.world_mut().spawn((MeshMaterial3d::<LevelMaterial>::default(), bevy::pbr::NotShadowCaster)).id();
        app.update();
        app.world_mut().resource_mut::<EntitiesNeedingSpecialization<StandardMaterial>>().clear();
        change(app.world_mut(), [ours, level]);
        app.update();
        (app.world().resource::<EntitiesNeedingSpecialization<StandardMaterial>>().entities.clone(), [ours, level])
    }

    /// What `living` is for: bevy lists a despawned mesh, and one of another type of material. When this fails after
    /// an upgrade, bevy no longer does and `living` can go.
    #[test]
    fn bevy_lists_a_despawned_mesh() {
        let (list, both) = listed(false, |w, both| both.into_iter().for_each(|e| { w.despawn(e); }));
        assert_eq!(list, both);
    }

    /// With `living` neither is listed, and a mesh that lives on and casts a shadow from now on still is.
    #[test]
    fn only_the_living_are_listed() {
        let (list, _) = listed(true, |w, both| both.into_iter().for_each(|e| { w.despawn(e); }));
        assert!(list.is_empty(), "{list:?}");
        let (list, [ours, _]) = listed(true, |w, both| both.into_iter().for_each(|e| { w.entity_mut(e).remove::<bevy::pbr::NotShadowCaster>(); }));
        assert_eq!(list, [ours]);
    }
}
