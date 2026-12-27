//! The invisible walls that come with the pieces the map editor puts down (#1042, of the map creation epic
//! #190): a rope rail, a deck's rail, a plank ramp or a bridge holds people on a made map as it does in the
//! levels, where a wall nobody sees stands along it. Reloaded's own tooling (the game has no editor); the
//! walls are the game's, the levels' blockers (src/arena/piece_walls.rs;
//! viewer/docs/maps/blockers-and-hinters.md).
//!
//!  - **Which pieces have one** (`OwnWall`): those whose archetype names a blocker surface
//!    (`Game::archetype_blocker`), 160 types of the levels' objects. 128 are static scenery, the scenery
//!    tool's pieces (play_testscenery.rs); of those that break the object tool has one, the missile rack
//!    (play_scenery.rs `late_scenery`). The hummer's is put in with its collision
//!    (play_placed_vehicles.rs, #662) and has no switch. A piece of any other type stays as it was.
//!  - **Put in** (`put_in`): at the piece's own place, where the levels have it, under the piece's number in
//!    the arena (`InArena`), so whatever moves the piece's collision, turns it or takes it out does the same
//!    to its wall: the selection's moves, a delete, an undo, the ground sculpted under it. A piece with no
//!    collision of its own gets a number for its wall. The walls of a frame go in together, and those of a
//!    map file's pieces once its last piece is down (`Menu::owes_pieces`): the arena is copied each time,
//!    20 to 50 ms on a large map (#1011).
//!  - **The switch** (`Thing::own_wall`, the selection's `]` and its button): a wall can be switched off,
//!    where a made map wants a way through that the piece's level hasn't. The listing keeps it, so a copy, an
//!    undone deletion and the map file do (`"wall": false`, written only then: a file from before #1042 has
//!    every wall, and saves again as it was). The arena isn't copied for it (`Arena::switch_wall`).
//!  - **Shown** (`show`): in edit mode alone, as the hand-placed ones are (play_editor_walls.rs, #700): a
//!    see-through panel on each face and its outline, faint (GLASS), the selected piece's as strong as a
//!    hand-placed wall's; one switched off by its outline alone. They hang on no piece's root: the selection
//!    measures and picks a thing by what is drawn under its root, which a wall 5 m high round a rail 1 m
//!    high would spoil, so a click passes them.
//!  - **Nobody of the squad starts shut in one** (`let_out`): F5 starts where the pointer is, and with it still
//!    on the piece that was just put down that is between the piece and a wall that goes all round it. They are
//!    put beside it, where nothing else solid stands between: not behind the building the piece leans on.
//!
//! Test hooks: BF_EDITOR_EDIT's `wall[,<on|off>]` (play_editor_select.rs: the selected piece's, the other way
//! or that one). BF_TOOLS_LOG says how many were put in and how long it took, and whom one was found to shut
//! in and where they were put.

use std::collections::HashSet;
use std::hash::{Hash, Hasher};

use bevy::app::MainScheduleOrder;
use bevy::asset::RenderAssetUsages;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::pbr::NotShadowCaster;
use bevy::render::mesh::PrimitiveTopology;

use super::*;
use super::editor::{InArena, PlacedId, Placements};
use super::editor_screen::ToolButton;
use super::editor_select::{SelectUpdate, Selection};
use super::editor_walls::{WallsUpdate, COLOUR, PANEL_ALPHA};
use super::scenery::Scenery;
use super::testtools::Tools;

/// How see-through the panels of the pieces that aren't selected are: fainter than a hand-placed wall's
/// (PANEL_ALPHA), as a large map has hundreds of them (Heartwood 547) and what they stand round is to be seen
/// through them. Reloaded's own.
const GLASS: f32 = 0.09;
/// How strong the outline of those is drawn; the selected piece's is solid. Reloaded's own.
const LINE: f32 = 0.45;
/// How far in front of what lies in the same plane the panels and their outlines are drawn (bevy's
/// `StandardMaterial::depth_bias`): a ramp's or a bridge's wall runs along its planks, and the two flickered.
/// Reloaded's own.
const IN_FRONT: f32 = 16.0;
/// Two faces that meet at less than this (the cosine of the angle between them) make an edge of the outline;
/// the diagonal of a flat side, or a joint of a rounded one, isn't drawn. Reloaded's own (cos 20 degrees).
const FLAT: f32 = 0.94;

/// A placed piece's own invisible wall, on its root: its triangles in the piece's frame with their material (one
/// copy for all the pieces of a type), a hash of them, by which they are drawn once for all that have them
/// (`Looks`: an archetype's name is only its level's), and whether the piece has collision of its own, which
/// goes into the arena first and gives the wall its number.
#[derive(Component, Clone)]
pub(super) struct OwnWall {
    shape: u64,
    tris: Arc<Vec<([Vec3; 3], u8)>>,
    solid: bool,
}

/// On the root of a piece whose wall is in the arena (`put_in`). Taken off, the wall is put in again: for a
/// piece whose collision is made anew under another number.
#[derive(Component)]
pub(super) struct WallIn;

/// On the root of a piece whose wall is switched off, as its listing has it (`switch`).
#[derive(Component)]
pub(super) struct WallOff;

impl OwnWall {
    /// The wall of a piece of archetype `archetype`, from the loaded data (the piece's own level's:
    /// play_testscenery.rs has it as it builds one), if its type has one; `solid`: whether the piece has
    /// collision of its own.
    pub(super) fn of(game: &Game, archetype: u32, solid: bool) -> Option<OwnWall> {
        let tris = game.collision(game.archetype_blocker(archetype)?);
        (!tris.is_empty()).then(|| OwnWall::new(tris, solid))
    }

    /// The wall of triangles `tris`, with their hash.
    fn new(tris: Vec<([Vec3; 3], u8)>, solid: bool) -> OwnWall {
        let mut shape = std::hash::DefaultHasher::new();
        tris.iter().flat_map(|t| t.0).flat_map(|v| v.to_array()).for_each(|x| x.to_bits().hash(&mut shape));
        OwnWall { shape: shape.finish(), tris: Arc::new(tris), solid }
    }

    /// How many triangles it has, for the logs.
    pub(super) fn triangles(&self) -> usize {
        self.tris.len()
    }

    /// Its box in the piece's frame: what a hummer that runs into a breakable one meets first
    /// (play_scenery.rs `Rammable`).
    fn bounds(&self) -> (Vec3, Vec3) {
        self.tris.iter().flat_map(|t| t.0).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
    }
}

/// The switch's word in a hook: `on` or `off`.
pub(super) fn on_word(w: &str) -> Option<bool> {
    match w.trim().to_ascii_lowercase().as_str() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// The selection's button (play_editor_select.rs `buttons`): the selected piece's wall, lit while it's on;
/// `on` None for a piece whose type has none, and with no piece selected.
pub(super) fn button(on: Option<bool>) -> ToolButton {
    let text = match on {
        None => "Own wall (])",
        Some(true) => "Own wall: on (])",
        Some(false) => "Own wall: off (])",
    };
    ToolButton { text: text.into(), on: on == Some(true) }
}

/// The wall of the placed piece whose root is `root` switched on or off in the world, once its listing has it
/// so (`Placements::set_own_wall`): in the arena, where `at` is the piece's number there; on its root, for
/// the view; and for what runs into a breakable one. One not put in yet is put in as its listing has it.
pub(super) fn switch(commands: &mut Commands, scenery: &mut Scenery, root: Entity, wall: &OwnWall, at: Option<InArena>, on: bool) {
    if let (Some(c), Some(a)) = (at, world::arena()) {
        a.switch_wall(c.object, on);
    }
    if on {
        commands.entity(root).remove::<WallOff>();
    } else {
        commands.entity(root).insert(WallOff);
    }
    if let Some(b) = scenery.index_of(root) {
        scenery.walled(b, on.then(|| wall.bounds()));
    }
}

/// The schedule the walls are put in: before the selection's (`SelectUpdate`) and so before the map files',
/// so the frame a piece is placed ends with its wall in, and a map file's load with all of them. Outside
/// `Update`, where a new system would move the order of unrelated ones (play_editor_select.rs `SelectUpdate`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PieceWallsUpdate;

/// The schedule the walls are shown in: after the hand-placed ones' (`WallsUpdate`), and so after all that
/// moves a piece or takes it off the map.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PieceWallsShow;

/// The two schedules and their systems, each frame of a test session. Added after play_editor_select.rs's and
/// play_editor_walls.rs's plugins, whose schedules they go before and after.
pub fn plugin(app: &mut App) {
    app.init_schedule(PieceWallsUpdate).init_schedule(PieceWallsShow);
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_before(SelectUpdate, PieceWallsUpdate);
    order.insert_after(WallsUpdate, PieceWallsShow);
    app.init_resource::<Looks>()
        .add_systems(PieceWallsUpdate, put_in.run_if(super::testtools::active))
        .add_systems(PieceWallsShow, show.run_if(super::testtools::active));
}

/// Puts the walls of the pieces placed since into the arena, all in one go and in the order of the pieces'
/// numbers, each on or off as its piece's listing has it. Not while the scenery tool still has pieces to put
/// down (a map file's come over many frames, a type a frame), nor a wall whose piece's own collision isn't in
/// yet. A piece without collision has its `InArena` from here.
fn put_in(mut commands: Commands, menu: Res<super::testscenery::Menu>, placements: Res<Placements>, mut scenery: ResMut<Scenery>,
          (mut player, mut squad): (ResMut<Player>, ResMut<Squad>),
          pieces: Query<(Entity, &OwnWall, &Transform, Option<&InArena>, &PlacedId), Without<WallIn>>) {
    if pieces.is_empty() || menu.owes_pieces() {
        return;
    }
    let mut found: Vec<_> = pieces.iter().filter(|p| p.3.is_some() || !p.1.solid).collect();
    found.sort_by_key(|p| p.4 .0);
    let walls: Vec<world::PieceWall> = found.iter().map(|&(root, wall, place, collision, id)| world::PieceWall {
        tris: &wall.tris,
        at: collision.map_or_else(|| place.compute_matrix(), |c| c.rest),
        object: collision.map(|c| c.object),
        breakable: scenery.index_of(root),
        off: placements.get(id.0).and_then(|p| p.thing.own_wall()) == Some(false),
    }).collect();
    if walls.is_empty() {
        return;
    }
    let began = std::time::Instant::now();
    let objects = world::Arena::place_piece_walls(&walls, GROUND);
    let took = began.elapsed().as_secs_f32() * 1000.0;
    for ((&(root, wall, _, collision, _), w), &object) in found.iter().zip(&walls).zip(&objects) {
        commands.entity(root).insert(WallIn);
        if collision.is_none() {
            commands.entity(root).insert(InArena { object, rest: w.at });
        }
        if w.off {
            commands.entity(root).insert(WallOff);
        }
        if let Some(b) = w.breakable {
            scenery.walled(b, (!w.off).then(|| wall.bounds()));
        }
    }
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("t {:.2}: piece walls: {} put into the arena in {took:.1} ms ({} switched off, {} of pieces with no collision, {} triangles); arena {} triangles",
                 player.sim_time, walls.len(), walls.iter().filter(|w| w.off).count(), walls.iter().filter(|w| w.object.is_none()).count(),
                 walls.iter().map(|w| w.tris.len()).sum::<usize>(), world::arena().map_or(0, |a| a.stats().0));
    }
    let_out(std::iter::once(&mut *player).chain(&mut squad.0));
}

/// Those of `units` whom a placed piece's wall shuts in on every side, put on their feet beside it
/// (`Arena::out_of_piece_wall`): the squad as play starts (play_editor.rs `fresh_squad`), and as a piece is put
/// down over them in play. An NPC stays where the map has them: a cage's wall is to hold its prisoner.
pub(super) fn let_out<'a>(units: impl Iterator<Item = &'a mut Player>) {
    let Some(a) = world::arena() else { return };
    for u in units.filter(|u| u.npc.is_none() && !u.absent && !u.dead && !super::vehicle_riders::aboard(u)) {
        let feet = u.position.y + GROUND + u.height;
        let at = Vec2::new(u.position.x, u.position.z);
        let Some(out) = a.out_of_piece_wall(at, BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, world::Mover::of(u.controlled)) else { continue };
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("t {:.2}: {} was shut in a piece's own wall at {at:.2}: put beside it, at {:.2}", u.sim_time, unit_name(u), out.at);
        }
        let yaw = u.yaw;
        super::testtools::teleport(u, Vec3::new(out.at.x, out.floor.unwrap_or(feet), out.at.y), yaw);
    }
}

/// How a wall is shown: whether it's switched on (its panels; one that's off has only its outline) and
/// whether its piece is the one selected (drawn stronger).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Look {
    on: bool,
    picked: bool,
}

/// A wall as edit mode shows it: whose it is (its piece's root) and how it's drawn. Its panels and its outline
/// hang under it.
#[derive(Component)]
struct WallView {
    of: Entity,
    look: Look,
}

/// What the walls are drawn with: each shape's panels and outline (`OwnWall::shape`), made the first time one is
/// shown, and the panels' and the outlines' materials, faint and for the selected piece.
#[derive(Resource, Default)]
struct Looks {
    shapes: HashMap<u64, (Handle<Mesh>, Handle<Mesh>)>,
    glass: Option<[Handle<StandardMaterial>; 2]>,
    line: Option<[Handle<StandardMaterial>; 2]>,
}

/// The walls shown in edit mode (see the module's notes): one view for each piece's wall that is in, at its
/// piece's place, drawn again where its look has changed, gone with its piece; none in play.
#[allow(clippy::type_complexity)]
fn show(mut commands: Commands, tools: Res<Tools>, selection: Res<Selection>, mut looks: ResMut<Looks>, mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>, walls: Query<(Entity, &OwnWall, &Transform, Has<WallOff>, &PlacedId), (With<WallIn>, Without<WallView>)>,
        mut views: Query<(Entity, &WallView, &mut Transform)>) {
    if !tools.edit {
        for (e, ..) in &views {
            commands.entity(e).despawn();
        }
        return;
    }
    let picked = selection.placed();
    let look = |off: bool, id: u32| Look { on: !off, picked: picked == Some(id) };
    let mut shown: HashSet<Entity> = HashSet::new();
    for (e, view, mut at) in &mut views {
        match walls.get(view.of) {
            Ok((_, _, place, off, id)) if view.look == look(off, id.0) => {
                shown.insert(view.of);
                if *at != *place {
                    *at = *place;
                }
            }
            _ => commands.entity(e).despawn(),
        }
    }
    for (root, wall, place, off, id) in walls.iter().filter(|w| !shown.contains(&w.0)) {
        let look = look(off, id.0);
        let (panels, outline) = looks.shapes.entry(wall.shape).or_insert_with(|| {
            let faces = faces(&wall.tris);
            (meshes.add(panel_mesh(&faces)), meshes.add(line_mesh(&edges(&faces))))
        }).clone();
        let mut made = |of: &mut Option<[Handle<StandardMaterial>; 2]>, alphas: [f32; 2]| {
            let [r, g, b] = COLOUR;
            of.get_or_insert_with(|| alphas.map(|a| materials.add(StandardMaterial {
                base_color: Color::srgba(r, g, b, a), unlit: true, cull_mode: None, alpha_mode: AlphaMode::Blend, depth_bias: IN_FRONT, ..default()
            })))[usize::from(look.picked)].clone()
        };
        let (glass, line) = (made(&mut looks.glass, [GLASS, PANEL_ALPHA]), made(&mut looks.line, [LINE, 1.0]));
        let view = commands.spawn((Name::new("a piece's own wall"), WallView { of: root, look }, *place, Visibility::default())).id();
        if look.on {
            commands.spawn((Name::new("own wall panels"), Mesh3d(panels), MeshMaterial3d(glass), NotShadowCaster, ChildOf(view)));
        }
        commands.spawn((Name::new("own wall outline"), Mesh3d(outline), MeshMaterial3d(line), NotShadowCaster, ChildOf(view)));
    }
}

/// A corner to the millimetre, which two faces that share it have the same.
fn corner(v: Vec3) -> IVec3 {
    (v * 1000.0).round().as_ivec3()
}

/// A wall's faces to draw: each of its triangles once (most surfaces have each face twice, one for either
/// side, and the panels are drawn from both), without those of no area.
fn faces(tris: &[([Vec3; 3], u8)]) -> Vec<[Vec3; 3]> {
    let mut seen: HashSet<[[i32; 3]; 3]> = HashSet::new();
    tris.iter().map(|t| t.0).filter(|t| {
        let mut key = t.map(|v| corner(v).to_array());
        key.sort();
        (t[1] - t[0]).cross(t[2] - t[0]).length_squared() > 1e-10 && seen.insert(key)
    }).collect()
}

/// The way a face looks, one way or the other.
fn normal(t: &[Vec3; 3]) -> Vec3 {
    (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero()
}

/// The edges of a wall's outline: those that belong to one face alone (an open end), and those whose faces
/// meet at an angle (FLAT). In the faces' order, so a run repeats.
fn edges(faces: &[[Vec3; 3]]) -> Vec<[Vec3; 2]> {
    let mut found: Vec<([Vec3; 2], Vec<Vec3>)> = vec![];
    let mut at: HashMap<[[i32; 3]; 2], usize> = HashMap::new();
    for f in faces {
        for k in 0..3 {
            let ends = [f[k], f[(k + 1) % 3]];
            let mut key = ends.map(|v| corner(v).to_array());
            key.sort();
            let i = *at.entry(key).or_insert_with(|| {
                found.push((ends, vec![]));
                found.len() - 1
            });
            found[i].1.push(normal(f));
        }
    }
    found.into_iter().filter(|(_, n)| n.len() == 1 || n.iter().any(|m| m.dot(n[0]).abs() < FLAT)).map(|e| e.0).collect()
}

/// The faces as a mesh of triangles. (Their normals are only for the material's shader, which takes a mesh
/// with them; the panels are unlit.)
fn panel_mesh(faces: &[[Vec3; 3]]) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, faces.iter().flatten().map(Vec3::to_array).collect::<Vec<[f32; 3]>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, faces.iter().flat_map(|f| [normal(f).to_array(); 3]).collect::<Vec<[f32; 3]>>())
}

/// The edges as a mesh of lines (its normals as `panel_mesh`'s are).
fn line_mesh(edges: &[[Vec3; 2]]) -> Mesh {
    Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, edges.iter().flatten().map(Vec3::to_array).collect::<Vec<[f32; 3]>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; edges.len() * 2])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box's twelve triangles from the origin to `size`, each twice, once for either side, as a level's
    /// blocker surface has its faces.
    fn boxed(size: Vec3) -> Vec<([Vec3; 3], u8)> {
        let c = |k: u8| size * Vec3::new((k & 1) as f32, ((k >> 1) & 1) as f32, ((k >> 2) & 1) as f32);
        [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]].into_iter()
            .flat_map(|[a, b, d, e]| [[a, b, d], [a, d, e]]).flat_map(|[a, b, d]| [[a, b, d], [a, d, b]])
            .map(|t| (t.map(c), 0)).collect()
    }

    /// A wall's panels are its faces once each, and its outline the edges where two meet at an angle: a box's
    /// twelve faces of twenty-four and its twelve edges, no side's diagonal. An open sheet's outline is its
    /// rim. A face of no area is neither.
    #[test]
    fn a_wall_is_drawn_by_its_faces_and_its_outline() {
        let size = Vec3::new(7.0, 4.8, 0.24);
        let once = faces(&boxed(size));
        assert_eq!((boxed(size).len(), once.len()), (24, 12));
        let found = edges(&once);
        assert_eq!(found.len(), 12);
        assert!(found.iter().all(|[a, b]| (*a - *b).to_array().iter().filter(|d| d.abs() > 1e-4).count() == 1), "{found:?}");
        // (one side of it, two triangles: four edges round it)
        let sheet: Vec<([Vec3; 3], u8)> = boxed(size).into_iter().filter(|t| t.0.iter().all(|v| v.z == 0.0)).collect();
        assert_eq!((faces(&sheet).len(), edges(&faces(&sheet)).len()), (2, 4));
        let flat = [([Vec3::ZERO, Vec3::X, Vec3::X * 2.0], 0)];
        assert!(faces(&flat).is_empty() && edges(&faces(&flat)).is_empty());
        let mesh = panel_mesh(&once);
        assert_eq!((mesh.count_vertices(), line_mesh(&found).count_vertices()), (36, 24));
        let wall = OwnWall::new(boxed(size), false);
        assert_eq!((wall.bounds(), wall.triangles()), ((Vec3::ZERO, size), 24));
        // (drawn once for all of its shape, and another's shape is its own)
        assert!(wall.shape == OwnWall::new(boxed(size), true).shape && wall.shape != OwnWall::new(boxed(size * 1.01), false).shape);
    }

    /// The switch's words, and the button: lit while the wall is on, the same name with nothing to switch, each
    /// naming its key.
    #[test]
    fn the_switch_says_its_state() {
        assert_eq!((on_word(" On "), on_word("off"), on_word("maybe"), on_word("")), (Some(true), Some(false), None, None));
        let of = |on| (button(on).text, button(on).on);
        assert_eq!(of(None), ("Own wall (])".into(), false));
        assert_eq!(of(Some(true)), ("Own wall: on (])".into(), true));
        assert_eq!(of(Some(false)), ("Own wall: off (])".into(), false));
    }
}
