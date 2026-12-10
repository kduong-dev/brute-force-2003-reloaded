//! Turrets the map editor puts down (#538): the object tool's "turrets" group (play_testtools.rs)
//! places the four turret types, from the levels that define them, on the flat test floor or on a
//! level, and each is a turret as a level's `turret-object` is. docs/play/turrets.md ("Turrets 10")
//! and docs/editor.md have the checks.
//!
//! The tool puts down the model (the type's mesh-name, its parts through their joints, each with
//! its `ModelPart` so the hinges can pose it) and marks it `LateTurret` with the type and the team
//! the tool had chosen (hostile, the level placements' 1, or the player's side, 0). This module makes
//! it a turret in that same frame (the tool runs in `Update`, the turrets' schedule after it; the first
//! turret on the flat floor takes one frame more, for the list of usables, below), as `find_turrets`
//! does a level's (play_turrets.rs) and `scenery::late_scenery` does the breakable objects the tool
//! puts down:
//!  - **Its components**: `Turret` (its team, an object number past the level's objects so nothing
//!    of the level's is taken for it, its breakable number), `TurretHinges` at rest, `TurretAim`,
//!    `TurretWeapon` and `TurretAi` (#480), made as `find_turrets` makes them, and its rig
//!    (`Turrets::ensure_rig`). The turrets' systems (the contact list of #540, the aim capsule
//!    the crosshair locks on, the AI's target selection, the slew and the pose, the take-over, the
//!    gunner, the HUD and the reprogram) see it by those components alone: nothing here is special
//!    to a placed one.
//!  - **Its damage** (`Scenery::add_turret`): the type's hit points, damage factors and debris, the
//!    breaking of a turret (`Breakable::at_once`), its death and its reward paid by `pay_rewards`.
//!  - **Its collision** (`Arena::place_turret`): the model's physics surfaces, as the level's arena
//!    has a placed turret's (`Arena::new`), belonging to its breakable number and its object
//!    number, and its wreck's, which blocks once the turret has broken; so the shots, bolts,
//!    missiles and blasts meet it, the AI's sight rays pass its own, the crosshair is on it and the
//!    squad can't walk through it.
//!  - **Its take-over**: a level's turret is taken from a console beside it (its USE_OBJECT, through
//!    a turret-trigger: #481); a placed one has none, so it is its own usable
//!    (`Usable::of_turret`, play_usables.rs): "Hold [X] to activate Turret.", held 0.3 s within reach
//!    of its pivot, which asks play_turret_control.rs for the turret by its name (`name_of`). The
//!    take-over is the one of #476; A leaves, Y reprograms (#479).
//!
//! **The stand** (#614): e05, e16, m03_b and m08_b stand each human turret on a static base,
//! `bf::turret::HUMAN_TURRET_STAND` (h_1b0b40ec: object-type 2, 3.8 m, 40 hit points, EXPLOSION x10, no
//! debris), placed at the turret's own transform. The object tool's "Turret stand" (`LateStand`) is that base
//! on its own, and its "Human turret on its stand" is the pair put down as one placement: the turret as above,
//! and a stand at the same transform (`StandUnder` names the turret it stands under). `late_stands` makes a
//! stand what a level's is: a breakable object of the scenery's list with the type's hit points, which dies
//! of enough damage and stays (it has no debris list), and its collision in the arena under its own object
//! number (`Arena::place_turret` with no wreck). So the turret's death blast (80 EXPLOSION within 3 m) kills
//! it as it does on e05. The pairing is the demo's own convenience: the game's levels place the two as separate objects.
//!
//! **The editor's selection** (#187, #623; play_editor_select.rs) moves, turns, copies and deletes a placed
//! turret, a pair with its stand, as one: each root keeps its arena object number and where it was put
//! (play_editor.rs `InArena`), so a move takes the collision along (`Arena::movable`, `Arena::move_object`)
//! with the root, the scenery record (`Scenery::moved`) and the use point (`Usables::turret_moved`); the
//! turrets' systems read the root's place each frame, so the aim, the muzzles, the view and the AI's rays
//! go with it. A deletion takes the collision out (`Arena::take_out`), the records off the scenery's list
//! and gone (`Scenery::take_off`, `Arena::set_gone`), the usable off the list (`Usables::remove_turret`)
//! and the roots away; its undo has the object tool make the turret again (a new name, `placed:<n>` with
//! the next n, and new numbers). The tool lists the turret in the editor's `Placements`, from which a
//! map file saves it with the map (#188, play_editor_maps.rs).
//!
//! The two systems (`late_stands`, then `late_turrets`, chained) run in the turrets' schedule
//! (`TurretUpdate`), between `find_turrets` and `pay_rewards`, so a turret or a stand put down in a
//! frame's `Update` is made in that frame. The first turret on the flat floor waits one frame: it makes the empty list of usables
//! (`Usables::empty`) and goes on from the next frame. A level's start waits for its scenery list
//! (`Scenery::is_ready`). Only those systems and `forget_turrets` (a map's end) were added (play_turrets.rs
//! says why: the maps without turrets capture as main does).
//!
//! Test hooks: BF_TEST_PLACE (play_testtools.rs) places one (its seventh value is the team);
//! BF_TEST_TURRET_TAKE=<s>,placed:<n> has the player take the n-th turret placed on the map over
//! (play_turret_control.rs); BF_TURRET_LOG=1 and BF_TOOLS_LOG=1 log each turret made (its type,
//! team, hit points, breakable number, the triangles of its collision and its wreck's) and each
//! stand ("placed stand h_f6dcd7b4 (stand:0): ... 40 hp, object .., breakable .., collision 96 triangles").

use bf_viewer::bf::hash::h;

use super::editor::InArena;
use super::scenery::Scenery;
use super::turret_ai::TurretAi;
use super::turret_control::PIVOT_UP;
use super::turrets::{find_turrets, pay_rewards, Turret, TurretAim, TurretHinges, TurretUpdate, TurretWeapon, Turrets};
use super::usables::{TurretUse, Usable, Usables};
use super::*;

/// A turret the object tool has put down (play_testtools.rs `place`), waiting to be made a turret
/// (`late_turrets`): its type (the object type's name, `Game::turret_types`) and its team (the
/// ALIGN_ numbers, `Turret::team`: 1 hostile to the squad as all 49 level placements are, 0 the
/// squad's own side).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct LateTurret {
    pub kind: u32,
    pub team: i64,
    /// how far its root is above the foot of the stand it was put on (0 with none, #614; the pair's lift,
    /// 3 m): its usable's use point is 1 m over the stand's foot (`PIVOT_UP` reused through
    /// `Usable::of_turret`, the demo's choice: the game takes a turret over from a console), where a
    /// character can reach it; the turret's pivot is 4 m over the foot (the root is 3 m up)
    pub stand_drop: f32,
}

/// A static object with hit points the object tool has put down (#614), waiting to be made one
/// (`late_stands`): its object type (`HUMAN_TURRET_STAND`), a game object of the loaded data.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct LateStand {
    pub kind: u32,
}

/// On the root of the stand of a "Human turret on its stand" (#614): the turret's root it stands under,
/// which carries the placement's `PlacedId`: the map editor's selection (#187) picks the turret by a click
/// on its stand and outlines the two. For a delete (#623): the link doesn't reach the stand once the turret
/// has broken (`track` marks the placement Gone and this root is despawned, so the stand, which stays,
/// points at nothing): a delete can't find the stand through it then, only while the turret stands.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct StandUnder(pub Entity);

/// The name a turret put down by the editor goes by (`Turret::name`, which a take-over asks for by
/// and the logs print): the hash of `placed:<n>`, for the n-th one put on the map from 0.
/// BF_TEST_TURRET_TAKE's `placed:<n>` names it the same way (play_turret_control.rs).
pub(super) fn name_of(n: usize) -> u32 {
    h(&format!("placed:{n}"))
}

/// The turrets' schedule has the editor's turrets made after the level's are found; a map's end
/// (`OnExit(AppState::Playing)`) forgets what the turrets knew of it.
pub fn plugin(app: &mut App) {
    // (the stands first: a turret's usable reads its stand's object number, `Turrets::stand_objects`; made
    // after it, the turret's use line would start inside the stand's collision and be blocked on a level)
    app.add_systems(TurretUpdate, (late_stands, late_turrets).chain().after(find_turrets).before(pay_rewards).run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), forget_turrets);
}

/// A map ends (play.rs `end_play`: Backspace, a level's end, a restart, the test tools' level
/// switch): the turrets' book of it starts afresh, its rigs, the models looked at, its name and how
/// many turrets the editor placed. `late_turrets` and `find_turrets` start a new book when the map's
/// name changes (`Turrets::reset_for`), which left the same map entered again (the editor left by
/// Backspace twice and entered once more, a restart, a switch to the map it is on) numbering on from
/// the last session's count: its first placed turret was `placed:1`, and `BF_TEST_TURRET_TAKE=..,placed:0`
/// found nothing (#538's review).
fn forget_turrets(mut turrets: ResMut<Turrets>) {
    *turrets = Turrets::default();
}

/// The turrets put down this frame (`LateTurret`, by the object tool in `Update`), once the map's
/// breakable objects are in (`Scenery::is_ready`: the number a turret takes is the list's length):
/// each made a turret as the module notes say, in the frame it was put down. The flat floor has no list of usables
/// (`play.rs` `setup`): the first turret makes an empty one, which is there from the next frame, so
/// that one is made a frame later.
#[allow(clippy::too_many_arguments)]
fn late_turrets(mut commands: Commands, mut scenery: ResMut<Scenery>, mut turrets: ResMut<Turrets>, mut game: ResMut<GameData>,
                current: Option<Res<CurrentMap>>, player: Res<Player>, usables: Option<ResMut<Usables>>, placed: Query<(Entity, &LateTurret, &Transform)>,
                (mut meshes, mut materials, mut images, mut bindposes): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>,
                                                                         ResMut<Assets<SkinnedMeshInverseBindposes>>),
                mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>) {
    if placed.is_empty() || !scenery.is_ready() {
        return;
    }
    let Some(mut usables) = usables else {
        commands.insert_resource(Usables::empty());
        return;
    };
    // (the flat floor's turrets start afresh with its map: `find_turrets` does it on a level's)
    if let Some(m) = current.as_ref().filter(|m| !turrets.is_map(&m.0)) {
        turrets.reset_for(&m.0);
    }
    let log = std::env::var("BF_TURRET_LOG").is_ok() || std::env::var("BF_TOOLS_LOG").is_ok();
    let now = player.sim_time;
    for (e, late, &place) in &placed {
        commands.entity(e).remove::<LateTurret>();
        let kind = late.kind;
        let (Some(ty), Some(arch)) = (game.0.turret_types.get(&kind).cloned(), game.0.object_meshes.get(&kind).copied()) else {
            println!("placed turret: type h_{kind:08x} isn't a turret type with a model in the loaded data");
            continue;
        };
        if !turrets.ensure_rig(&game.0, kind, arch, &ty) {
            println!("placed turret: type h_{kind:08x}'s model h_{arch:08x} has no rig");
            continue;
        }
        let n = turrets.placed;
        let name = name_of(n);
        let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
        let Some(b) = scenery.add_turret(&mut commands, &mut game.0, &mut assets, ale.as_deref_mut(), kind, name, place, e) else {
            println!("placed turret: type h_{kind:08x} has no hit points: left as a model");
            continue;
        };
        turrets.placed += 1;
        // its collision and its wreck's, as `Arena::new` takes a level's turret's (the physics
        // surfaces of its model and of the game objects of its debris list)
        let physics = |arch: u32| -> Vec<([Vec3; 3], u8)> { bf_viewer::arena::physics_tris(&game.0, arch).into_iter().map(|(t, _, m)| (t, m)).collect() };
        let tris = physics(arch);
        let remains: Vec<Vec<([Vec3; 3], u8)>> = bf_viewer::arena::remains_of(&game.0, kind).into_iter().map(physics).collect();
        if tris.is_empty() {
            println!("placed turret h_{name:08x}: its model h_{arch:08x} has no collision in the loaded data: shots pass through it");
        }
        // (its object number: the arena's next, past the level's objects and what the editor put down
        // before it, #622)
        let object = world::Arena::place_turret(&tris, &remains, place.compute_matrix(), GROUND, b).1 as usize;
        // (what the editor's selection moves it by: its number and where it was put, #623)
        commands.entity(e).insert(InArena { object: object as u32, rest: place.compute_matrix() });
        let weapon = TurretWeapon::new(now);
        let ai = TurretAi::new(&weapon, game.0.weapons.get(&kind), object, now);
        commands.entity(e).insert((Turret { object, breakable: Some(b), kind, model: arch, name, team: late.team, alive: true }, TurretHinges::default(),
                                   TurretAim::default(), weapon, ai));
        // (what the prompt calls it: the type's display name, as a console's is)
        let label = game.0.object_types.get(&kind).map(|t| t.display).filter(|&d| d != 0).and_then(|d| game.0.strings.get(&d)).cloned()
            .unwrap_or_else(|| "turret".to_string());
        // (on a stand the use point is `PIVOT_UP` (1 m) over the stand's foot, not over the turret's root, so a
        // character can reach it: the demo's choice, `LateTurret::stand_drop`)
        let stand = turrets.stand_objects.get(&e).map(|&o| o as usize);
        usables.add(Usable::of_turret(TurretUse { name, object, breakable: b, stand }, label, place.translation - Vec3::Y * late.stand_drop, PIVOT_UP));
        if log {
            let hp = game.0.object_types.get(&kind).map_or(0.0, |t| t.hitpoints);
            println!("t {now:.2}: placed turret h_{name:08x} (placed:{n}): type h_{kind:08x}, model h_{arch:08x}, at {:.2}, team {}, {hp} hp, object {object}, breakable {b}, \
                      collision {} triangles, wreck {} in {} bodies", place.translation, late.team, tris.len(), remains.iter().map(Vec::len).sum::<usize>(), remains.len());
        }
    }
}

/// The stands put down this frame (`LateStand`, by the object tool in `Update`), once the map's breakable
/// objects are in: each joins the scenery's list as a level's static object with hit points does
/// (`Scenery::add_turret` takes any `Game::shootable` type: the base has 40 hit points and no debris, so
/// it dies and stays) and puts its collision in the arena (`Arena::place_turret`, no wreck) under its own
/// object number. No turret components, no usable: it is scenery that shots, blasts and damage areas
/// hurt.
#[allow(clippy::too_many_arguments)]
fn late_stands(mut commands: Commands, mut scenery: ResMut<Scenery>, mut turrets: ResMut<Turrets>, mut game: ResMut<GameData>,
               current: Option<Res<CurrentMap>>, placed: Query<(Entity, &LateStand, &Transform, Option<&StandUnder>)>,
               (mut meshes, mut materials, mut images, mut bindposes): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>,
                                                                        ResMut<Assets<SkinnedMeshInverseBindposes>>),
               mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>) {
    if placed.is_empty() || !scenery.is_ready() {
        return;
    }
    if let Some(m) = current.as_ref().filter(|m| !turrets.is_map(&m.0)) {
        turrets.reset_for(&m.0);
    }
    let log = std::env::var("BF_TURRET_LOG").is_ok() || std::env::var("BF_TOOLS_LOG").is_ok();
    for (e, late, &place, under) in &placed {
        commands.entity(e).remove::<LateStand>();
        let kind = late.kind;
        let Some(arch) = game.0.object_meshes.get(&kind).copied() else {
            println!("placed stand: type h_{kind:08x} has no model in the loaded data");
            continue;
        };
        let n = turrets.stands;
        let name = stand_name(n);
        let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
        let Some(b) = scenery.add_turret(&mut commands, &mut game.0, &mut assets, ale.as_deref_mut(), kind, name, place, e) else {
            println!("placed stand: type h_{kind:08x} has no hit points: left as a model");
            continue;
        };
        turrets.stands += 1;
        let tris: Vec<([Vec3; 3], u8)> = bf_viewer::arena::physics_tris(&game.0, arch).into_iter().map(|(t, _, m)| (t, m)).collect();
        if tris.is_empty() {
            println!("placed stand h_{name:08x}: its model h_{arch:08x} has no collision in the loaded data: shots pass through it");
        }
        let object = world::Arena::place_turret(&tris, &[], place.compute_matrix(), GROUND, b).1;
        commands.entity(e).insert(InArena { object, rest: place.compute_matrix() });
        // (a stand under a turret: the turret's usable passes its collision, `late_turrets`)
        if let Some(&StandUnder(turret)) = under {
            turrets.stand_objects.insert(turret, object);
        }
        if log {
            let hp = game.0.object_types.get(&kind).map_or(0.0, |t| t.hitpoints);
            println!("placed stand h_{name:08x} (stand:{n}): type h_{kind:08x}, model h_{arch:08x}, at {:.2}, {hp} hp, object {object}, breakable {b}, collision {} triangles",
                     place.translation, tris.len());
        }
    }
}

/// The name a stand put down by the editor goes by (its entry in the scenery's list, the logs): the
/// hash of `stand:<n>`, for the n-th one put on the map from 0.
pub(super) fn stand_name(n: usize) -> u32 {
    h(&format!("stand:{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A placed turret's name is the hash of `placed:<n>` (what BF_TEST_TURRET_TAKE's `placed:<n>`
    /// asks for), each number its own. (Its object number is the arena's, past the level's objects
    /// and what was put down before it: arena.rs `a_placed_piece_moves_and_goes`, #622.)
    #[test]
    fn a_placed_turret_has_its_own_name() {
        assert_eq!(name_of(0), h("placed:0"));
        assert_ne!(name_of(0), name_of(1));
    }

    /// #614: a stand's name and a turret's are different hashes.
    #[test]
    fn a_stand_has_its_own_name() {
        assert_ne!(stand_name(0), name_of(0));
        assert_eq!(stand_name(0), h("stand:0"));
    }

    /// #538's review: leaving the map (`OnExit(AppState::Playing)`) forgets the turrets' book of it, so
    /// the same map entered again numbers its first placed turret `placed:0` (what the log prints and
    /// `BF_TEST_TURRET_TAKE=<s>,placed:0` asks for), not the one after the last session's count; the map's
    /// name is forgotten too, so `late_turrets` and `find_turrets` start the new book (`reset_for`).
    #[test]
    fn the_turret_numbers_start_again_with_the_same_map() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin)).insert_state(AppState::Playing).add_plugins(plugin);
        let mut turrets = Turrets::default();
        turrets.reset_for("flat");
        turrets.placed = 2;
        app.insert_resource(turrets);
        app.update();
        let kept = app.world().resource::<Turrets>();
        assert_eq!((kept.placed, kept.is_map("flat")), (2, true), "kept while the map is played");
        app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Menu);
        app.update();
        let gone = app.world().resource::<Turrets>();
        assert_eq!(gone.placed, 0, "the count starts again");
        assert!(!gone.is_map("flat"), "and the map's book is begun afresh");
        assert_eq!(name_of(gone.placed), h("placed:0"));
    }
}
