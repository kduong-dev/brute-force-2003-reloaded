//! The NPC tool's see-through copy (#521, the product owner's widening of part 2 of the editor UX epic
//! #519). Demo tooling, not the game, which has no editor.
//!
//!  - With the NPC tool open in edit mode, the type picked stands on the ground under the pointer as a
//!    see-through copy in the object and scenery tools' ghost look (play_testtools.rs `ghost_material`:
//!    GHOST_ALPHA, a faint blue glow, no shadow), in its idle pose and holding its first gun (a
//!    predefined squad's member the guns the squad gives it, play_testsquad.rs `Preset::guns_in`, in
//!    place of its type's own; then the gun the tool's "Gun" button has chosen for the next NPCs, if
//!    one: #629, `Guns::npc`, in slot 0 as `inventory_of` puts it; held in that gun's class's stance),
//!    facing the way the click will spawn it (play_testtools.rs `npc_facing`: toward the controlled
//!    character, turned as the wheel or the tool's Turn buttons turned it, `Tools::npc_turn`). With a
//!    squad picked (the NPC menu's list in the map editor has the predefined squads first:
//!    play_testsquad.rs `Presets`), its four members stand in their places in the squad's formation
//!    round the pointer: the leader (Tex's place, `testsquad::LEADER_PLACE`) where a single NPC
//!    stands, the others at `formation_place`'s spots behind it, as a click spawns them (`npc_tool`,
//!    `Preset::members`).
//!  - It stands where the spawn puts the NPC: the ground point under the pointer (`ground_point` of the
//!    pointer's ray, the spot `npc_tool` spawns at), its model's origin raised as `spawn_unit` raises a
//!    new character's (the character's root is GROUND above the ground, the model's soles are lifted
//!    onto it, `sole_lift`), turned the spawn's way. BF_TOOLS_LOG prints its place as it moves, and the
//!    spawn's line has its facing, so the two can be compared.
//!  - It hides while the pointer is over a panel of the editor's screen (play_editor_screen.rs
//!    `EditorScreen::over`), where a click is the screen's, and goes when the tool closes, another type
//!    or squad is picked (it's made again for that one) or the editor goes back to play.
//!  - The pose is `standing`'s, which the browser's thumbnails of the character types share
//!    (play_thumbs.rs): the clip the new NPC stands in (its first gun's stance's carried idle, else
//!    its idle) at its start, its face at rest (`Sc_base`), skinned on the CPU into plain meshes, as
//!    `lowest_vertex` skins a pose.

use super::*;
use super::testtools::{Panel, Tools};
use bf_viewer::bf::character::Geoset;

/// A character standing as a new NPC stands (`standing`): its skin posed, the gun in its hand, and
/// how far its model's origin is above the ground under it.
pub(super) struct Standing {
    /// each of its geosets skinned into the pose, in the model's frame (its origin the character's
    /// drawn root, its front -Z), as plain geosets (no joints)
    pub(super) geosets: Vec<Geoset>,
    /// its first gun and where it hangs in the model's frame (the hand's bone in the pose, and the
    /// gun's grip on the hand: `build_weapon`'s `in_hand` mount), None without a gun
    pub(super) gun: Option<(WeaponModel, Mat4)>,
    /// the model's origin above the ground (m): the character's root stands -GROUND above it and the
    /// model is lifted `sole_lift` more, as `spawn_unit` lifts a new character (`Player::lift_now`)
    pub(super) above_ground: f32,
}

/// Character type `kind` standing as `spawn_unit` makes a new NPC of it: its model (its type's,
/// else the squad's by name: `Character::load_type` or `Character::load`), its first gun (the
/// inventory `spawn_unit` reads: a predefined squad's `loadout` where it gives its member one
/// (play_testsquad.rs `Preset::guns_in`), else the squad name's starting weapons, else its type's,
/// with the gun the NPC tool has chosen, `chosen` (#629, `Guns::npc`), in its slot 0 as `inventory_of`
/// puts it; the
/// first whose definition and model load is the one in hand, `Player::weapon` 0) held in that gun's
/// stance (`stance_for` by its type's pickup mode) and the stance's carried idle at its start (the
/// standing gait's clip, `update_player`: `lo.idle` of the carried set; the idle if the stance has
/// none; `idles` finds them as `pick_clips` and `table_clips` do), the root's x and z taken out as the
/// animation takes them out (root motion moves the character instead) and the face at rest (its
/// `Sc_base`, the face table's base pose). The browser's thumbnails (play_thumbs.rs) choose none.
pub(super) fn standing(game: &Game, kind: u32, chosen: Option<u32>, loadout: Option<&[u32]>) -> Result<Standing, String> {
    let ty = game.character_types.get(&kind);
    let slot = squad_of(kind);
    let name = CHARACTERS[slot];
    let model = match ty {
        Some(t) => Character::load_type(game, t, 0)?,
        None => Character::load(game, name, 0)?,
    };
    // its first gun: (its inventory slot, its definition, its model)
    let mut inventory = loadout.map(<[u32]>::to_vec).unwrap_or_else(|| game.character_weapons.get(name).cloned().or_else(|| ty.map(|t| t.weapons.clone())).unwrap_or_default());
    // (the chosen gun in slot 0, in place of the one there or the first of none: `inventory_of`)
    if let Some(g) = chosen {
        match inventory.first_mut() {
            Some(first) => *first = g,
            None => inventory.push(g),
        }
    }
    let gun = inventory.iter().enumerate().filter_map(|(k, w)| game.weapons.get(w).map(|d| (k, d)))
        .find_map(|(k, d)| WeaponModel::load(game, d.archetype).ok().map(|m| (k, d.weapon_type, m)));
    let mode = ty.map_or(0, |t| t.pickup_mode);
    let stance = gun.as_ref().map_or(0, |(k, class, _)| stance_for(mode, *class, *k));
    let (idle, loco_idle) = idles(&model, game, ty, slot == OTHER, stance);
    let mut local = match idle {
        Some(c) => model.pose(game, c, 0.0, model.default_face, 0.0),
        None => model.bind_local(),
    };
    if let Some(root) = local.first_mut() {
        root.1.x = 0.0;
        root.1.z = 0.0;
    }
    let world = model.world(&local);
    // the gun in the hand: the hand's hardpoint on its bone, the gun's grip on the hand
    let gun = gun.and_then(|(_, _, wm)| {
        let (&(bone, hand), grip) = model.hardpoints.get(&weapon::TRIGGER_HAND).zip(wm.hardpoints.get(&weapon::TRIGGER_GRIP))?;
        let (r, t) = hand.mount(grip);
        Some((world.get(bone).copied()? * Mat4::from_rotation_translation(r, t), wm))
    }).map(|(m, wm)| (wm, m));
    Ok(Standing { geosets: posed(&model, &world), gun, above_ground: -GROUND + sole_lift(&model, game, loco_idle) })
}

/// The clips a new NPC of `model` stands in, as `pick_clips` (play.rs) picks them and, for a type of
/// no squad (`other`), `enemies::table_clips` over them, without the gaits a standing pose doesn't
/// need: (the carried idle of stance `stance`, the idle). By name, the stance's set's (`Sc_w1_` or
/// `Sc_w2_`, `pick_clips`' two) `idle_general`, else `Sc_w1_idle_general`, else the most upright
/// still clip (`locomotion::pick`, which reads every clip: 3 to 11 ms a model in the thumbnails' log,
/// most of a standing pose's time, so only when the names aren't there); a type of no squad's MOTION
/// table's idle over them (`enemies::table_idle`), the stance's own for the carried one (#888: a
/// feral holding its LZR-50 stands in its `Sc_w2_` idle, as `table_clips` gives its stance set 2) and
/// stance 1's for the idle (the base set's, `clips.loco.idle`, which the soles' lift is measured on). A
/// stance past the two has the idle.
fn idles(model: &Character, game: &Game, ty: Option<&bf_viewer::bf::character_type::CharacterType>, other: bool, stance: usize)
         -> (Option<usize>, Option<usize>) {
    let named = |n: &str| model.anim_by_name(n);
    let motions = match (other, ty) {
        (true, Some(t)) => Some((enemies::motions(model, game, t), t)),
        _ => None,
    };
    let table = |stance: usize| motions.as_ref().and_then(|(m, t)| enemies::table_idle(m, game, t, stance, false));
    let picked = std::cell::OnceCell::new();
    let base = || named("Sc_w1_idle_general").or_else(|| *picked.get_or_init(|| locomotion::pick(&locomotion::stats(model, game)).idle));
    let carried = match ["Sc_w1_", "Sc_w2_"].get(stance) {
        Some(pre) => table(stance).or_else(|| named(&format!("{pre}idle_general"))).or_else(&base),
        None => table(0).or_else(&base),
    };
    (carried, table(0).or_else(&base))
}

/// `model`'s geosets skinned into a pose given as world matrices (each vertex by its joints' world
/// matrices and inverse binds, weighted, as the GPU skins it and as `lowest_vertex` does; its normal
/// turned the same way), as plain geosets: no joints, the rest as they were.
pub(super) fn posed(model: &Character, world: &[Mat4]) -> Vec<Geoset> {
    let skin: Vec<Mat4> = world.iter().zip(&model.inverse_bind).map(|(w, ib)| *w * *ib).collect();
    model.geosets.iter().map(|g| {
        let mut positions = Vec::with_capacity(g.positions.len());
        let mut normals = Vec::with_capacity(g.positions.len());
        for (k, v) in g.positions.iter().enumerate() {
            let (p, n) = (Vec3::from(*v), g.normals.get(k).map_or(Vec3::Y, |n| Vec3::from(*n)));
            let (at, to) = match (g.joints.get(k), g.weights.get(k)) {
                (Some(j), Some(w)) => (0..4).filter(|&i| w[i] > 0.0).filter_map(|i| skin.get(j[i] as usize).map(|m| (m, w[i])))
                    .fold((Vec3::ZERO, Vec3::ZERO), |(a, b), (m, w)| (a + m.transform_point3(p) * w, b + m.transform_vector3(n) * w)),
                _ => (p, n),
            };
            positions.push(at.to_array());
            normals.push(to.normalize_or(Vec3::Y).to_array());
        }
        Geoset { positions, normals, uvs: g.uvs.clone(), joints: vec![], weights: vec![], indices: g.indices.clone(), material: g.material,
                 indoor: g.indoor, frames: vec![] }
    }).collect()
}

/// One copy shown: its root, its character type, the formation place it stands at round the leader
/// (None: the leader itself, or the single NPC, at the pointer's ground point) and how far its
/// model's origin stands above the ground (`Standing::above_ground`).
struct Part {
    root: Entity,
    kind: u32,
    place: Option<usize>,
    above_ground: f32,
}

/// The copies (a map's: `start_map`): what they show (`kinds`: each copy's character type, its
/// formation place and its guns in place of its type's own (`Preset::guns_in`), as `Preset::members`'
/// pairs give them: one for a type, four for a squad; None: none wanted)
/// and the gun the NPC tool had chosen when they were made (#629; made again when either changes),
/// and their place and facing as last logged (BF_TOOLS_LOG).
#[derive(Resource, Default)]
struct NpcGhost {
    parts: Vec<Part>,
    kinds: Option<Vec<(u32, Option<usize>, Option<&'static [u32]>)>>,
    gun: Option<u32>,
    logged: Option<(Vec3, f32)>,
}

/// Marks the copy's root.
#[derive(Component)]
struct NpcGhostRoot;

/// What making the copy takes.
#[derive(bevy::ecs::system::SystemParam)]
struct GhostAssets<'w> {
    game: ResMut<'w, GameData>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    bindposes: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
}

/// The copy's state anew with each map, and its system after the NPC tool's (which takes the wheel's
/// turn and spawns), before the squad is driven.
pub fn plugin(app: &mut App) {
    app.init_resource::<NpcGhost>()
        .add_systems(OnEnter(AppState::Playing), start_map.after(setup).run_if(resource_exists::<super::testmap::TestMap>))
        .add_systems(Update, show.after(super::testtools::npc_tool).before(squad_control).run_if(super::testtools::active));
}

/// A map starts: no copy (the last map's went with it).
fn start_map(mut ghost: ResMut<NpcGhost>) {
    *ghost = NpcGhost::default();
}

/// The copies each frame (see the module notes): made for the squad or the type picked while the NPC
/// tool is open in edit mode (again when the pick or the tool's gun changes; gone when the tool closes),
/// and put where a click would spawn them, turned its way, or hidden while the pointer is over a panel
/// or meets no ground.
#[allow(clippy::too_many_arguments)]
fn show(mut commands: Commands, tools: Res<Tools>, player: Res<Player>, npcs: Res<super::testtools::NpcList>,
        presets: Res<super::testsquad::Presets>, screen: Res<super::editor_screen::EditorScreen>, guns: Res<super::gun_choice::Guns>,
        mut ghost: ResMut<NpcGhost>, mut make: GhostAssets, mut roots: Query<(&mut Transform, &mut Visibility), With<NpcGhostRoot>>) {
    // in the map editor the NPC menu's list has the predefined squads before the types: a squad's
    // four members in their places, or the one type picked
    let want: Option<Vec<(u32, Option<usize>, Option<&'static [u32]>)>> = if tools.edit && tools.panel == Panel::Npcs {
        match tools.npc_picked(presets.0.len(), npcs.0.len()) {
            Some(super::testsquad::Row::Squad(i)) => presets.0.get(i).map(|p| p.members().into_iter().map(|(k, place)| (k, place, p.guns_in(place))).collect()),
            Some(super::testsquad::Row::Type(t)) => npcs.0.get(t).map(|n| vec![(n.1, None, None)]),
            None => None,
        }
    } else {
        None
    };
    // (the gun the tool's "Gun" button chose: copies shown are made again when it changes, #629)
    let gun = guns.npc;
    if ghost.kinds != want || (want.is_some() && ghost.gun != gun) {
        for part in ghost.parts.drain(..) {
            commands.entity(part.root).try_despawn();
        }
        ghost.kinds = want.clone();
        ghost.gun = gun;
        ghost.logged = None;
        for &(kind, place, loadout) in want.iter().flatten() {
            match standing(&make.game.0, kind, gun, loadout) {
                Ok(s) => ghost.parts.push(Part { root: spawn(&mut commands, &mut make, &s), kind, place, above_ground: s.above_ground }),
                Err(e) => println!("test tools: no NPC copy for h_{kind:08x}: {e}"),
            }
        }
    }
    if ghost.parts.is_empty() {
        return;
    }
    let (origin, dir) = super::testtools::crosshair(&player, &tools);
    let ground = if screen.over { None } else { super::testtools::ground_point(origin, dir, world::Body::Character) };
    let Some(g) = ground else {
        for part in &ghost.parts {
            if let Ok((_, mut v)) = roots.get_mut(part.root) {
                if *v != Visibility::Hidden {
                    *v = Visibility::Hidden;
                }
            }
        }
        return;
    };
    let yaw = super::testtools::npc_facing(&player, g, tools.npc_turn);
    let mut spots = Vec::with_capacity(ghost.parts.len());
    let mut placed = true;
    for part in &ghost.parts {
        // (a formation place's feet GROUND over `formation_place`'s position, as `place_in_formation` puts them)
        let feet = match part.place {
            None => g,
            Some(place) => {
                let at = super::formation_place(Some((g, yaw)), place);
                Vec3::new(at.x, at.y + GROUND, at.z)
            }
        };
        spots.push(feet);
        let p = Vec3::new(feet.x, feet.y + part.above_ground, feet.z);
        match roots.get_mut(part.root) {
            Ok((mut t, mut v)) => {
                *t = Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw));
                if *v != Visibility::Inherited {
                    *v = Visibility::Inherited;
                }
            }
            // (made this frame: its commands come after this system)
            Err(_) => placed = false,
        }
    }
    if placed && std::env::var("BF_TOOLS_LOG").is_ok() && ghost.logged.is_none_or(|(p, y)| p.distance(g) > 0.005 || (y - yaw).abs() > 0.005) {
        ghost.logged = Some((g, yaw));
        for (part, feet) in ghost.parts.iter().zip(&spots) {
            let name = format!("h_{:08x}", part.kind);
            println!("t {:.2}: NPC copy {name} at {feet:.2} facing {:.0} deg", player.sim_time, yaw.to_degrees());
        }
    }
}

/// Spawns the copy of a standing character (hidden until `show` places it): its posed skin and its
/// gun's parts, in see-through copies of their materials, casting no shadow.
fn spawn(commands: &mut Commands, make: &mut GhostAssets, s: &Standing) -> Entity {
    let root = commands.spawn((Transform::default(), Visibility::Hidden, NpcGhostRoot, Name::new("NPC ghost"))).id();
    let GhostAssets { game, meshes, materials, images, bindposes } = make;
    let mut assets = ModelAssets { meshes, materials, images, bindposes };
    let mut put = |commands: &mut Commands, assets: &mut ModelAssets, geosets: &[Geoset], at: Transform| {
        for (mesh, mat) in bf_viewer::scene::static_meshes(&mut game.0, geosets, assets, true) {
            let see_through = super::testtools::ghost_material(assets, mat);
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(see_through), at, NotShadowCaster, ChildOf(root)));
        }
    };
    put(commands, &mut assets, &s.geosets, Transform::default());
    if let Some((gun, at)) = &s.gun {
        for part in &gun.parts {
            let m = *at * Mat4::from_rotation_translation(part.rotation, part.offset);
            put(commands, &mut assets, &part.geosets, Transform::from_matrix(m));
        }
    }
    root
}
