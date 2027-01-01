//! The memory chip a dead squadmate drops (#43): what the demo used to call "the DNA".
//!
//! Every squad character-object in the levels carries `<h_0f77963d inventory-drop=..>`, and the
//! item it names is h_f50f94f9 (objecttypes `<inventory>`: function-type 18, group-type 7,
//! h_0a811e94 = 2000, its `<base>` h_1dd3a49d message h_091ce603 "Memory Chip Recovered!",
//! pickup-sound h_ee2c16da, no effects). Its mesh h_10960346 is a 0.375 m cube (one geoset, 36
//! vertices, UVs 0..1 on each face) in material h_f5e6f5c5, a wrapper round h_f8fdcbd7: the
//! self-lit shader h_f539fe8c with the circuit-trace texture h_1e02a5ef (64 x 64 DXT3, two
//! thirds of it alpha 0), tinted by its h_e01baa40 colour (0.36 1 0.67) at its `alpha` (0.7).
//! Its pixel program (pixel shader 0, defined at 0x3ddf80 in default.xbe, set by FUN_0008fd20
//! through FUN_000a4d00) has one combiner stage, texture x constant c0 for both colour and alpha,
//! c0 being the h_e01baa40 colour with `alpha` as its fourth component, and a final combiner
//! that fogs the colour.
//! How the game draws that shader (FUN_0008fd20, the self-lit shader's render-state setup):
//! h_0f5ae13f 2 is not the additive mode (1 is: ONE / ONE); with h_17aba73c set (or `alpha` not
//! 1) and h_1a08f318 0 it blends SRCALPHA / INVSRCALPHA with z-writes off; h_18954f8d 1 turns
//! culling off (medium confidence: the footage shows the far faces through the near ones). Its
//! scroll (FUN_0008fca0) moves the texture by h_fb0bff34 / h_e002ae8e per second only while
//! h_08c2d2ee seconds are left, then stops: a fixed offset of rate x time.
//!
//! In todo/DNA + Weapon Pickups.mp4 (0-12.6 s) and todo/Friendly Fire 2 + Death Cam.mp4 (campaign e34, from
//! 33.1 s, beside Brutus) it's a solid see-through green cube that turns with the view, its far
//! faces visible through it, not spinning or bobbing. Walking into it takes it: it goes, its
//! sound plays and the pickup lines say "Memory Chip Recovered!" (the footage also shows
//! "+ 2000" by the radar: the score isn't kept by the demo). Where it drops, when, and who takes
//! it from how far are measured in todo/43-memory-chip (see CHIP_AHEAD, CHIP_HEIGHT, REACH).
//!
//! Two constants aren't used. `time-scale` (h_01590d7a, 0.4) is mapped to +0x58 by FUN_0008fa50,
//! but none of the shader's own functions read it; scaling the scroll's time step wouldn't move
//! where it stops anyway. The wrapper's h_e59d69a0 (60) goes to the render state at +0x294 of
//! the state cache through FUN_0009e960, which flags the material when it isn't 255: it's
//! STENCILREF, the key of the game's glare (#289, bf_viewer::glare), which the chip doesn't
//! write here yet (see below).
//!
//! Not matched: the footage's chip is fuller and brighter than this material can draw. In
//! todo/43-memory-chip it's a filled box with a darker circuit pattern, (19, 79, 28) over dark
//! sand (10, 8, 6) and (177, 253, 172) with a pale halo over lit rock (75, 70, 58): above the
//! background in every channel, which no SRCALPHA / INVSRCALPHA blend of this colour can be. Far off
//! (Friendly Fire 2, 33.8 s) its inside is green +58 over the background, with red and blue up
//! too; up close in front of a lit wall (DNA + Weapon Pickups, 12.4-12.6 s) it's whitish cyan,
//! red 165 over 60, with a soft halo. The pixel program can't raise red past the background
//! (texture red 45 x 0.36), and the texture's own five mip levels (box averages, alpha about
//! 0.16-0.2 at every level; the chain it's drawn with) don't fill it, so that light comes from
//! something outside this material: the glare (#289, viewer/docs/levels/liquid-surfaces.md "The
//! glare"), which keeps the pixels whose stencil is the chip's 60 and whose luminance is above 60 /
//! 255, blurs them and adds 2.35 times them back: over the dark sand the chip's (19, 79, 28) is
//! under the key and nothing is added; over the lit rock it's above, every channel rises and the
//! halo spreads. The chip doesn't key the demo's glare yet: the glare also multiplies by the frame
//! buffer's alpha, which this blend leaves at a value not worked out.
//!
//! The ALE effect the demo drew before (h_ee11d51f powerup_pill + light_powerup_pill) is the DNA
//! canister's (mesh h_e3e4caad, "Alien Technology Acquired!"), not this.

use super::*;
use bevy::math::Affine2;
use bf_viewer::bf::character::Address;
use bf_viewer::bf::texture::Mips;

/// The item a squad character-object drops (its h_0f77963d inventory-drop; 130 of the levels'
/// drops name it, the others are enemies' medkits and ammo).
const MEMORY_CHIP: u32 = 0xF50F_94F9;
/// The self-lit shader's colour constant (and texture slot) h_e01baa40.
const H_GLOW: u32 = 0xE01B_AA40;
/// The self-lit shader's scroll: u and v rates (per second) and how long it scrolls (s); see
/// FUN_0008fca0 in the module comment.
const H_SCROLL_U: u32 = 0xFB0B_FF34;
const H_SCROLL_V: u32 = 0xE002_AE8E;
const H_SCROLL_TIME: u32 = 0x08C2_D2EE;
/// The self-lit shader's blend mode (h_0f5ae13f: 1 additive) and its cull flag (h_18954f8d: 1
/// no culling), see FUN_0008fd20.
const H_BLEND_MODE: u32 = 0x0F5A_E13F;
const H_NO_CULL: u32 = 0x1895_4F8D;
/// How much nearer (m) the chip sorts among see-through things than it is: past the terrain's
/// blended layers (whose chunk middles can be nearer the camera than the chip). The demo's
/// choice. Bevy also hands `depth_bias` to the pipeline as a constant depth bias; at this value
/// that moves the chip's depth by about 1e-4 of itself, so it doesn't show through walls. The
/// cost: it sorts after every other blended thing (gas clouds, blood mist, liquids, see-through
/// materials), so one of those between it and the camera doesn't veil it.
const CHIP_SORT_BIAS: f32 = 1000.0;
/// Where the chip appears, on the death's own frame (todo/43-memory-chip take02: the chip's first
/// frame #163 is the body's first reaction; the chip object exists on the death's game frame):
/// CHIP_AHEAD m in front of the dead character's position along its facing (take01 and take02,
/// read from the game's memory: 0.50 m both times), its middle at the character's CHIP_HEIGHT
/// over its feet, and it stays there (it doesn't follow the falling body). Measured, not found in
/// the code: the drop's spawn code wasn't traced (its <h_0f77963d inventory-drop> is read at
/// 0x156666 of FUN_00156390, every game object's attribute parser, placements included).
const CHIP_AHEAD: f32 = 0.5;
/// The chip's middle over the dead character's feet (m), by CHARACTERS index of its type
/// (`Player::data_slot`: brutus, flint, hawk, tex; a type of its own on the test map, #302, takes
/// Brutus's, OTHER % 4: a guess for a type never measured). Tex 1.098 (take01 standing, take02 kneeling: the same) and Hawk 0.925 (0.92-0.93,
/// two deaths) are read from the game's memory. Brutus and Flint weren't measured: theirs are
/// the depth of their bind pose's lowest vertex under the model's origin (1.016, 1.064), which
/// is Hawk's measured value within 2 mm (0.927) but not Tex's (1.204): a guess. What sets it per
/// character isn't found (not the clips' root-height, not an objecttypes value).
const CHIP_HEIGHT: [f32; 4] = [1.016, 1.064, 0.925, 1.098];
/// Any living squad member takes it whose feet come within this distance (m, 3D) of its middle:
/// sqrt(3). Measured (take03 and staging: Hawk stepped 1 cm at a time from three directions was
/// taken at 1.34 m across every time, 1.732 m in 3D with the chip 1.098 m up; Brutus walking at
/// 1.71-1.73 m). Whether the game tests 3D or across only isn't settled (on flat ground they
/// agree); the test wasn't found in the code.
const REACH: f32 = 1.732_050_8;

/// The chip's model: each geoset's mesh, the material made from the data, and its part's
/// offset; and the item (its message and sound).
#[derive(Resource, Default)]
struct ChipModel {
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Vec3)>,
    message: String,
    sound: u32,
}

/// Whether BF_TEST_CHIP's chip has been dropped on this map (reset as each map starts).
#[derive(Resource, Default)]
struct TestChipDropped(bool);

/// A memory chip beside a body, and how high its middle is over the floor there (m).
#[derive(Component)]
pub(super) struct Chip(pub(super) f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<TestChipDropped>()
        .add_systems(OnEnter(AppState::Playing), (load_chip.after(setup), |mut d: ResMut<TestChipDropped>| d.0 = false))
        // (the take after the pickups': their take steps the pickup lines' fade (`PickupFeed::tick`), so a chip's line
        // put in before that showed a frame early, and a medkit's press and heal list before the chip's take. Both are
        // the order main's schedule had (dumped from its build and this one, #465 round 5): there the two had no order
        // against the pickups, and #465's systems moved the schedule's own pick. The drop is pinned only after the
        // character's step; the schedule puts it where main's had it, after the missiles' and the bolts' hits (a kill by
        // those drops its chip on its frame) and before the rays, the liquids, the skills, the grenades and the pickups
        // (a kill by those drops it the frame after). A pin on the drop moved other systems in the schedule's pick, so
        // it is left to it. Not as in main: the take now runs after the item pickups and the power-ups, which main ran
        // after it, so a chip taken on the frame of one of those lists its line after theirs)
        .add_systems(Update, (drop_chips, take_chips.after(super::pickups::PickupSystems)).chain().after(update_player).before(play_sounds)
            .run_if(in_state(AppState::Playing)));
}

/// The chip's mesh (the item's archetype) and its material as the self-lit shader draws it.
#[allow(clippy::too_many_arguments)]
fn load_chip(mut commands: Commands, mut game: ResMut<GameData>, mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let mut chip = ChipModel::default();
    let item = game.0.items.get(&MEMORY_CHIP);
    // the item's message (its <base> h_1dd3a49d) and pickup-sound
    chip.message = item.map(|i| i.message).and_then(|m| game.0.strings.get(&m).cloned()).unwrap_or_else(|| "Memory Chip Recovered!".into());
    chip.sound = item.map_or(0, |i| i.sound);
    let log = std::env::var("BF_PICKUP_LOG").is_ok();
    let model = game.0.object_meshes.get(&MEMORY_CHIP).copied()
        .and_then(|arch| bf_viewer::bf::weapon::WeaponModel::load(&game.0, arch).ok());
    let Some(model) = model else {
        warn!("memory chip h_{MEMORY_CHIP:08x}: no model in this level's data");
        commands.insert_resource(chip);
        return;
    };
    for part in &model.parts {
        for g in &part.geosets {
            // (the root part's dummy triangle has no material the levels define: not drawn)
            if !game.0.has_material(g.material) || g.indices.len() < 6 {
                continue;
            }
            let id = g.material;
            let consts = game.0.material_constants.get(&id).cloned().unwrap_or_default();
            let c = |k: u32, i: usize, or: f32| consts.get(&k).and_then(|v| v.get(i).copied()).unwrap_or(or);
            if log {
                println!("memory chip geoset: {} vertices, material h_{id:08x} type h_{:08x} texture {:x?} constants {:x?}",
                         g.positions.len(), game.0.material_type(id), game.0.material_texture(id), consts);
            }
            let mesh = Mesh::new(bevy::render::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, g.positions.clone())
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, g.normals.clone())
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, g.uvs.clone())
                .with_inserted_indices(bevy::render::mesh::Indices::U32(g.indices.clone()));
            // the texture as it is (its alpha is the trace mask), repeating, with the mip levels
            // it ships (`chip_texture`)
            let texture = game.0.material_texture(id).and_then(|t| game.0.texture_mips(t)).map(|mips| images.add(chip_texture(&mips)));
            // the scroll's resting offset: rate x how long it scrolls (FUN_0008fca0). Without
            // h_08c2d2ee the game's time left is FLT_MAX (FUN_0008fb90 sets +0x54), so such a
            // material would scroll for good; the chip's has it (0.12 s), and a material without
            // one isn't drawn by this module, so it's held still here (0).
            let time = c(H_SCROLL_TIME, 0, 0.0);
            let offset = Vec2::new(c(H_SCROLL_U, 0, 0.0) * time, c(H_SCROLL_V, 0, 0.0) * time);
            let additive = c(H_BLEND_MODE, 0, 0.0) == 1.0;
            let material = materials.add(StandardMaterial {
                // the pixel program's one combiner stage: colour = texture x c0, alpha = texture
                // alpha x c0 alpha, where c0 is the shader's h_e01baa40 colour (at +0x70) with
                // its `alpha` (+0x7c) as the fourth component (FUN_0008fa50 maps the names to
                // those offsets; FUN_000a4d80 packs the four into the constant). Nothing else
                // goes in: no vertex colour, no lighting, no second texture.
                base_color: Color::srgba(c(H_GLOW, 0, 1.0), c(H_GLOW, 1, 1.0), c(H_GLOW, 2, 1.0), c(bf_viewer::bf::hash::h("alpha"), 0, 1.0)),
                base_color_texture: texture,
                uv_transform: Affine2::from_translation(offset),
                unlit: true,
                // fogged: the shader's pixel program (pixel shader 0, its definition at 0x3ddf80, set
                // by FUN_000a4d00 from FUN_0008fd20) ends in a final combiner that mixes the colour
                // toward the fog colour by the fog factor
                fog_enabled: true,
                // drawn after the terrain's blended texture layers (the same pass, sorted by their
                // chunk's middle plus their own bias, level_scene.rs): without z-writes the chip
                // was painted over by them on sdm_e34 and all but vanished
                depth_bias: CHIP_SORT_BIAS,
                // SRCALPHA / INVSRCALPHA without z-writes (Bevy's Blend writes no depth either);
                // mode 1 would add
                alpha_mode: if additive { AlphaMode::Add } else { AlphaMode::Blend },
                double_sided: c(H_NO_CULL, 0, 0.0) == 1.0,
                cull_mode: if c(H_NO_CULL, 0, 0.0) == 1.0 { None } else { Some(bevy::render::render_resource::Face::Back) },
                ..default()
            });
            chip.parts.push((meshes.add(mesh), material, part.offset));
        }
    }
    if log {
        println!("memory chip h_{MEMORY_CHIP:08x}: {} geosets drawn, message {:?}, sound h_{:08x}", chip.parts.len(), chip.message, chip.sound);
    }
    commands.insert_resource(chip);
}

/// The chip's texture, repeating, sRGB, with the mip levels its archive ships (five: 64 x 64
/// down to 4 x 4, 5456 bytes; box averages, mean alpha 39, 49, 52, 43, 40 of 255). Without them
/// the 64 x 64 traces, a pixel or two wide, break up into scattered lines once the chip is a few
/// metres off; the console samples mip levels, and the footage's distant chip (todo/Friendly
/// Fire 2 + Death Cam.mp4, 33.3 s) is an even soft green. (Before #257 the format reader decoded
/// the top level only and this module rebuilt the chain by box averages, to 1 x 1.)
fn chip_texture(mips: &Mips) -> Image {
    bf_viewer::scene::mip_image(mips, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, [Address::Wrap; 2])
}

/// Whether a death on `map` leaves a memory chip (#315): not on a multiplayer map (the deathmatch
/// arenas mp* and the squad deathmatch maps sdm_*: `damage::multiplayer_map`). The chip is a
/// campaign placement's `<h_0f77963d inventory-drop="h_f50f94f9">` (FUN_00156390 at 0x156666) on
/// each squad character-object, and no multiplayer level has such an attribute (its squads are
/// made by the match, with no character-objects: sdm_e13, sdm_e34, sdm_e40 and mp1 carry none,
/// where the campaign levels e40 and m09_a carry it); the item h_f50f94f9 is defined only in the
/// campaign levels' objecttypes (e40, m09_a). take09 and take10 of #18 (sdm_e13) show none.
/// The test map and the missions keep them.
fn drops_chips(game: &Game, map: &str) -> bool {
    !super::damage::multiplayer_map(game, map)
}

/// A chip in front of each squad member as they die (`dna_done`: once per death). On the death's
/// frame for shots (`update_player`, which this runs after); a grenade's or gas's kill (their
/// systems call `hurt` and aren't ordered before this) shows it a frame later.
/// Test hook: BF_TEST_CHIP=<x>,<z>[,<s>] also drops one at (x, z) at that time (default 0.5 s;
/// on the floor there below 2 m over the player's middle), to look at it and walk into it (with
/// BF_TEST_GOTO) without a death.
fn drop_chips(mut commands: Commands, chip: Option<Res<ChipModel>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
              mut test_dropped: ResMut<TestChipDropped>, game: Res<GameData>, current: Res<CurrentMap>) {
    let Some(chip) = chip else { return };
    // (a multiplayer map's deaths leave none: #315, `drops_chips`)
    let deaths_drop = drops_chips(&game.0, &current.0);
    let test = std::env::var("BF_TEST_CHIP").ok()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|v| v.len() >= 2);
    if let Some(t) = test.filter(|t| !test_dropped.0 && player.sim_time >= t.get(2).copied().unwrap_or(0.5)) {
        test_dropped.0 = true;
        let over = CHIP_HEIGHT[player.data_slot() % 4];
        let at = Vec3::new(t[0], floor_y(t[0], t[1], player.position.y + 2.0, world::Body::Thing) + over, t[1]);
        spawn_chip(&mut commands, &chip, at, over);
        if std::env::var("BF_PICKUP_LOG").is_ok() {
            println!("BF_TEST_CHIP: a memory chip at {at:.2}, t {:.2}", player.sim_time);
        }
    }
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        // (a test map NPC drops none: it isn't one of the squad)
        if !u.dead || u.dna_done || !u.in_squad() {
            continue;
        }
        u.dna_done = true;
        // (a level character that joined the squad leaves what its placement's inventory-drop lists:
        // the V-squad marines' is empty, #265; the four's own placements all name the chip)
        if !deaths_drop || u.enemy.drops.as_ref().is_some_and(|d| !d.contains(&MEMORY_CHIP)) {
            continue;
        }
        // where they stood as they died, along the way they faced (forward is -z turned by yaw)
        let ahead = Vec3::new(-u.yaw.sin(), 0.0, -u.yaw.cos()) * CHIP_AHEAD;
        let feet = floor_y(u.position.x, u.position.z, u.position.y + GROUND + 1.0, world::Body::Thing);
        let over = CHIP_HEIGHT[u.data_slot() % 4];
        let at = Vec3::new(u.position.x + ahead.x, feet + over, u.position.z + ahead.z);
        spawn_chip(&mut commands, &chip, at, over);
        if std::env::var("BF_PICKUP_LOG").is_ok() {
            println!("{} dropped a memory chip at {at:.2} (t {:.2}): body at {:.2}, feet {feet:.2}, yaw {:.2}",
                     unit_name(u), u.sim_time, u.position, u.yaw);
        }
    }
}

/// A chip at `at` (its middle), unturned, `over` the floor by so much.
fn spawn_chip(commands: &mut Commands, chip: &ChipModel, at: Vec3, over: f32) {
    let e = commands.spawn((Transform::from_translation(at), Visibility::Inherited, Chip(over), Name::new("memory chip"))).id();
    for (mesh, material, offset) in &chip.parts {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Transform::from_translation(*offset),
                        bevy::pbr::NotShadowCaster, ChildOf(e)));
    }
}

/// A living squad member (the player or any other) whose feet come within REACH of a chip takes
/// it: it goes on that frame, its pickup sound plays and the pickup lines show the item's
/// message (take03: the chip's last frame #476, the message and "+ 2000" on #477).
fn take_chips(mut commands: Commands, chip: Option<Res<ChipModel>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
              mut feed: ResMut<super::pickups::PickupFeed>, chips: Query<(Entity, &Transform), With<Chip>>) {
    let Some(chip) = chip else { return };
    // (index 0 the player, then the squad; test map NPCs never take one)
    let feet: Vec<(usize, String, Vec3)> = std::iter::once(&*player).chain(squad.0.iter()).enumerate()
        .filter(|(_, u)| !u.dead && u.in_squad())
        .map(|(i, u)| (i, unit_name(u), u.position + Vec3::Y * GROUND)).collect();
    for (e, t) in &chips {
        let at = t.translation;
        let Some((i, who, f)) = feet.iter().find(|(_, _, f)| f.distance(at) < REACH).cloned() else { continue };
        commands.entity(e).despawn();
        // the sound is the taker's: play_sounds makes a squadmate's quieter with distance
        if chip.sound != 0 {
            let queue = if i == 0 { &mut player.sound_queue } else { &mut squad.0[i - 1].sound_queue };
            queue.push((chip.sound, 1.0));
        }
        // a line of its own, without a count (n 0, see play_hud.rs)
        feed.message(chip.message.clone());
        if std::env::var("BF_PICKUP_LOG").is_ok() {
            println!("{who} took a memory chip at {at:.2} (t {:.2}) from {:.2} m across, {:.2} m 3D: {:?}", player.sim_time,
                     Vec2::new(at.x - f.x, at.z - f.z).length(), f.distance(at), chip.message);
        }
    }
}
