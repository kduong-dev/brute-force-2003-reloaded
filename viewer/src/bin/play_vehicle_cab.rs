//! Vehicles (#984, under the vehicles epic #552): the hummer's cab has an interior, and windows you can see through.
//!
//! **What the real game does: nothing of it.** The game's hummer is a breakable object nobody rides in. Its mesh (h_fbcd676a) is an empty
//! shell: a floor and a roof, no seat, no dashboard, and three window geosets painted with a dark opaque picture. The interior is
//! **Reloaded's own design**, approved by the product owner (play_vehicle_cab_design.rs: what stands where, and which of it is the game's
//! props). The hull outside stays as the game has it but for the windows.
//!
//! **What this does.** On a map with a hummer:
//!  - **The props are read** from the four levels' archives that have them (`borrow`, bf/props.rs): play.rs `load_map` starts it on a
//!    thread as soon as it finds a hummer among the level's objects and waits for it at its end (`wait`), by when it's usually done, so
//!    a cab is there from the map's first frame; a hummer put down later on a map without one (the map editor's, #662) starts it then,
//!    and gets its cab when the thread is done (at once in a run that must repeat, `determinism::on`). They're read once a session. A
//!    map with no hummer reads and makes nothing. What couldn't be read is said in the log and left out.
//!  - **The interior is made** once (`make`): one mesh a material, whatever number of hummers shares it.
//!  - **Each hummer is fitted** (`fit`), whoever drew it: a level's, the editor's, one drawn again at a new round (#800). Under its
//!    model's root goes one node (`Cab`) with the interior, the panes and the lining, so the wheels' cut (play_driving.rs `pose_wheels`,
//!    the root's own parts only) never meets it, and it goes with the model when the wreck takes its place (#559).
//!  - **The windows** (`WINDOWS`) are taken off the model and drawn as glass (`glass`), a pane each (`panes`), so that each is sorted
//!    among what is see-through (smoke, sparks) by its own place.
//!  - **The lining**: the hull is drawn from outside only (its back faces are culled: none of its materials is two-sided), so from
//!    inside there would be nothing between the interior's own panels. The hull's triangles round the cab are drawn again facing in
//!    (`lining`), made at run time from the player's own mesh, each in its own material.
//!  - **The light** is the hull's own: the interior's materials take the buffer and the pair (outdoors, or indoors in a hangar) that the
//!    hummer's own parts are drawn by (`Lamps`) as it is fitted. The map editor's light switch (#705) turns a fitted cab with its hummer; one
//!    fitted after the switch keeps that light when the hummer is turned back. As every level mesh, it casts no shadow and the roof throws
//!    none on it.
//!
//! It is only seen: no collision, so a shot, a grenade and the ride's camera meet the hummer as before. Where the riders sit in it is
//! play_vehicle_ai.rs `seat_local`, how play_vehicle_seated.rs.
//!
//! **Where it runs**: `fit` in `CabUpdate`, a schedule of its own just after the ride's (`vehicles::VehicleUpdate`), so no other system's
//! order moves (#240) and a hummer drawn, or drawn again, in a frame has its cab in that frame.
//!
//! **Hooks.** BF_CAB_LOG=1: what was read and from where, what is missing, each hummer fitted, and each rider's clearance in the cab
//! (play_vehicle_cab_fit.rs). docs/play/vehicles.md, "The hummer's cab", has the recipes.

use std::collections::HashMap;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Instant;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::render::mesh::VertexAttributeValues;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::character::Geoset;
use bf_viewer::bf::props::Props;
use bf_viewer::bf::weapon::mesh_geosets;
use bf_viewer::level_scene::{self, Lamps, LevelMaterial};
use bf_viewer::shapes::{Paint, Shapes};

use super::driving::Roots;
use super::usables::Usables;
use super::vehicle_cab_design::{self as design, Fitting, Look, Space};
use super::vehicles::VehicleUpdate;
use super::*;

/// The hummer's mesh (its archetype h_f624d98a's most detailed one, the one Reloaded draws).
pub(super) const HULL: u32 = 0xFBCD_676A;
/// The mesh's three window geosets by material: the rear window, the two side windows (one geoset) and the windscreen's two. (The
/// ticket's h_e3f722a9, h_f07ca6eb and h_ee81061c are their textures: the dark picture of a pane each.)
pub(super) const WINDOWS: [u32; 3] = [0xEFE9_5D2B, 0xF4A4_B7E5, 0xE686_A021];

/// The panes' glass: its colour (linear) and how much of what's behind it it hides: the design's, the look the product owner approved.
const GLASS: [f32; 4] = [0.12, 0.2, 0.2, 0.22];
/// How rough the glass is and how much it reflects (bevy's `reflectance`). **Not the design's 0.1 and 0.5**, whose pictures happen to show
/// no light in the glass: on a level a pane mirrored one of the two outdoor lights as a round white spot as big as a head, a lamp lit in
/// the cab (m08_b, the front passenger's window seen from beside it). With these it is a faint sheen over the pane. A fit, by eye.
const GLASS_ROUGHNESS: f32 = 0.35;
const GLASS_REFLECTANCE: f32 = 0.3;

/// The hull's triangles that line the cab are those whose middle is in this box (m, the hummer's frame): the doors, the window frames,
/// the roof, the firewall under the windscreen and the wall behind the seats, out to the hull's skin and no further forward or back.
const CAB: (Vec3, Vec3) = (Vec3::new(-1.42, 0.66, -1.32), Vec3::new(1.42, 2.42, 0.98));

/// The interiors' schedule, run just after the ride's (see the module notes).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CabUpdate;

/// The schedule, put after the ride's (whose plugin is added before this one: play.rs), and its system; the clearance log's only with its
/// hook.
pub fn plugin(app: &mut App) {
    app.init_schedule(CabUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(VehicleUpdate, CabUpdate);
    app.init_resource::<Cabs>().add_systems(CabUpdate, fit.run_if(in_state(AppState::Playing)));
    if log() {
        super::vehicle_cab_fit::plugin(app);
    }
}

/// Where the reading of the props is (`borrow`, `wait`, `read`): a static, since a level is loaded on a thread of its own with no world
/// at hand (play.rs `load_map`).
static READING: Mutex<Reading> = Mutex::new(Reading::Unasked);

/// See `READING`.
enum Reading {
    /// no hummer yet this session
    Unasked,
    /// being read, since when
    Thread(JoinHandle<Props>, Instant),
    /// read, not yet made into an interior
    Read(Box<Props>),
    /// made into one (`make`), or the reader failed: nothing more to read
    Done,
}

/// Start reading the cab's props on a thread (play.rs `load_map`, for a level with a hummer; `fit`, for one put down later), `game` giving
/// the data's schemas and common's textures. Nothing once it has started: they're read once a session.
pub fn borrow(game: &Game) {
    let Ok(mut reading) = READING.lock() else { return };
    if !matches!(*reading, Reading::Unasked) {
        return;
    }
    let (base, dir) = (game.scenery_base(), data_dir());
    *reading = Reading::Thread(std::thread::spawn(move || Props::read(&base, &dir, &design::WANTS)), Instant::now());
}

/// Wait for the reading `borrow` started, if one is on (play.rs `load_map`, at its end: the level's other work has run beside it).
/// BF_CAB_LOG says how long the wait was. That isn't all the cab costs: the thread has shared the machine with that work, and the interior
/// is made after, in the map's first frame (`fit`).
pub fn wait() {
    read(true);
}

/// Take the reading's result as it comes in, waiting for it if asked; whether the reading is over. What couldn't be read is warned of,
/// once.
fn read(wait: bool) -> bool {
    let Ok(mut reading) = READING.lock() else { return true };
    if !matches!(&*reading, Reading::Thread(t, _) if wait || t.is_finished()) {
        return !matches!(*reading, Reading::Unasked | Reading::Thread(..));
    }
    let Reading::Thread(thread, began) = std::mem::replace(&mut *reading, Reading::Done) else { return true };
    let waited = Instant::now();
    match thread.join() {
        Ok(props) => {
            for (thing, why) in &props.missing {
                warn!("the hummer's cab goes without {thing}: {why}");
            }
            if log() {
                println!("cab: read {}, {:.0} ms in all, {:.0} ms of them waited for", props.summary(), began.elapsed().as_secs_f32() * 1e3,
                         waited.elapsed().as_secs_f32() * 1e3);
            }
            *reading = Reading::Read(Box::new(props));
        }
        Err(_) => warn!("the hummer's cab: its reader panicked, the windows stay as the game has them"),
    }
    true
}

/// Whether BF_CAB_LOG is set.
pub(super) fn log() -> bool {
    std::env::var("BF_CAB_LOG").is_ok()
}

/// The interior every hummer shares, once made.
#[derive(Resource, Default)]
pub(super) struct Cabs {
    made: Option<Made>,
}

impl Cabs {
    /// What the interior takes up, for the clearance log (play_vehicle_cab_fit.rs); nothing before it's made.
    pub(super) fn spaces(&self) -> &[(Fitting, Space)] {
        self.made.as_ref().map_or(&[], |m| &m.spaces)
    }
}

/// See `Cabs`.
struct Made {
    /// the interior's meshes, one a look
    parts: Vec<(Look, Handle<Mesh>)>,
    /// each look's material as it is drawn by no particular light, and the glass's
    looks: HashMap<Look, StandardMaterial>,
    glass: StandardMaterial,
    spaces: Vec<(Fitting, Space)>,
    /// the hull's geosets as the lining and the panes are made from them
    hull: Vec<HullPart>,
    /// the interior's materials as the last hummers fitted take them, by light: a level's lamps and which pair of them
    lit: Vec<((AssetId<ShaderStorageBuffer>, bool), Lit)>,
}

/// A geoset of the hummer's mesh: its corners, by which the model's part that draws it is known (`fit`), and what the cab makes of it.
struct HullPart {
    positions: Vec<[f32; 3]>,
    /// a window's panes, each with its middle (`panes`); empty for the rest of the hull
    panes: Vec<(Vec3, Handle<Mesh>)>,
    /// its triangles round the cab, facing in (`lining`), if it has any
    lining: Option<Handle<Mesh>>,
}

/// The interior's materials for one light (`Made::lit`): one for each of `Made::parts`, and the glass.
#[derive(Clone)]
struct Lit {
    parts: Vec<Handle<LevelMaterial>>,
    glass: Handle<LevelMaterial>,
}

/// On the node a hummer's interior hangs from, under its model's root.
#[derive(Component)]
pub(super) struct Cab;

/// On a hummer's model root whose cab is fitted (`fit`).
#[derive(Component)]
pub(super) struct Fitted;

/// The glass of a window (`GLASS`), drawn from both sides.
fn glass() -> StandardMaterial {
    StandardMaterial { base_color: Color::linear_rgba(GLASS[0], GLASS[1], GLASS[2], GLASS[3]), perceptual_roughness: GLASS_ROUGHNESS,
                       reflectance: GLASS_REFLECTANCE, alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..default() }
}

/// Which pane of a window a triangle is in: 0 on the driver's side of the middle line, 1 on the passenger's; the rear window, which
/// crosses it, is one pane. (The windscreen's two halves meet at the bar in its middle, and the two side windows are one geoset.)
fn pane_of(material: u32, t: &[Vec3; 3]) -> usize {
    (material != WINDOWS[0] && t.iter().map(|p| p.x).sum::<f32>() > 0.0) as usize
}

/// A window geoset's panes (`pane_of`), each as its middle and its mesh about it.
fn panes(g: &Geoset) -> Vec<(Vec3, Mesh)> {
    (0..2).filter_map(|n| {
        let mut one = Shapes::default();
        one.place(Paint::plain(()), g, |t| pane_of(g.material, t) == n, Mat4::IDENTITY, false);
        let (lo, hi) = one.bounds()?;
        let middle = (lo + hi) / 2.0;
        let mut part = one.parts.pop()?;
        part.positions.iter_mut().for_each(|p| *p = (Vec3::from(*p) - middle).to_array());
        Some((middle, part.mesh()))
    }).collect()
}

/// Whether hull triangle `t` is round the cab (`CAB`).
pub(super) fn round_the_cab(t: &[Vec3; 3]) -> bool {
    let middle = (t[0] + t[1] + t[2]) / 3.0;
    middle.cmpge(CAB.0).all() && middle.cmple(CAB.1).all()
}

/// A hull geoset's triangles round the cab, turned to face in; None for one with none there, and for the windows, which are glass.
fn lining(g: &Geoset) -> Option<Mesh> {
    if WINDOWS.contains(&g.material) {
        return None;
    }
    let mut s = Shapes::default();
    s.place(Paint::plain(()), g, round_the_cab, Mat4::IDENTITY, true);
    s.parts.pop().map(|p| p.mesh())
}

/// The interior made from the props read (play_vehicle_cab_design.rs `build`), its looks (the game's materials as `level_scene::material`
/// makes a level's), the panes and the lining of the hull as `game` has its mesh. Why not, where the hummer's mesh isn't loaded.
fn make(mut props: Props, game: &Game, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>, images: &mut Assets<Image>) -> Result<Made, String> {
    let began = Instant::now();
    let hull = mesh_geosets(game, HULL)?;
    let built = design::build(&props);
    let mut cache = HashMap::new();
    let mut looks = HashMap::new();
    for part in &built.shapes.parts {
        let plain = StandardMaterial { perceptual_roughness: 0.9, reflectance: 0.2, ..default() };
        let look = match part.look {
            Look::Game(id) | Look::Dull(id) | Look::Lamplit(id) => {
                let made = level_scene::material(&mut props.materials, images, materials, &Lamps::default(), &mut cache, id, false, true);
                let mut look = materials.get(&made).map_or(plain, |m| m.base.clone());
                match part.look {
                    Look::Dull(_) => (look.emissive, look.emissive_texture) = (LinearRgba::BLACK, None),
                    Look::Lamplit(id) => (look.emissive, look.emissive_texture) = (LinearRgba::gray(design::lamplight(id)), look.base_color_texture.clone()),
                    _ => {}
                }
                look
            }
            Look::Plain => plain,
            Look::Screen => {
                let picture = props.materials.texture_mips(design::SCREEN_PICTURE).map(|mips| {
                    images.add(bf_viewer::scene::mip_image(&mips, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, default()))
                });
                StandardMaterial { base_color_texture: picture, unlit: true, ..default() }
            }
            Look::Lit => StandardMaterial { unlit: true, ..default() },
        };
        looks.insert(part.look, look);
    }
    let triangles: usize = built.shapes.parts.iter().map(|p| p.indices.len() / 3).sum();
    let hull: Vec<HullPart> = hull.iter().map(|g| HullPart {
        positions: g.positions.clone(),
        panes: if WINDOWS.contains(&g.material) { panes(g).into_iter().map(|(at, m)| (at, meshes.add(m))).collect() } else { vec![] },
        lining: lining(g).map(|m| meshes.add(m)),
    }).collect();
    if log() {
        println!("cab: made of {} parts, {triangles} triangles, lined with {} of the hull's parts, {} panes, in {:.0} ms", built.shapes.parts.len(),
                 hull.iter().filter(|h| h.lining.is_some()).count(), hull.iter().map(|h| h.panes.len()).sum::<usize>(), began.elapsed().as_secs_f32() * 1e3);
    }
    let parts = built.shapes.parts.iter().map(|p| (p.look, meshes.add(p.mesh()))).collect();
    Ok(Made { parts, looks, glass: glass(), spaces: built.spaces, hull, lit: vec![] })
}

impl Made {
    /// The materials for a hummer drawn by `lamps` (its own parts' light), made the first time a light is asked for. A new level's lamps
    /// let the last one's go.
    fn lit_by(&mut self, lamps: &Lamps, materials: &mut Assets<LevelMaterial>) -> Lit {
        let key = (lamps.lamps.id(), lamps.indoor);
        if let Some((_, lit)) = self.lit.iter().find(|(k, _)| *k == key) {
            return lit.clone();
        }
        self.lit.retain(|(k, _)| k.0 == key.0);
        let mut add = |base: &StandardMaterial| {
            materials.add(LevelMaterial { base: base.clone(), extension: Lamps { lamps: lamps.lamps.clone(), indoor: lamps.indoor, ..default() } })
        };
        let lit = Lit { parts: self.parts.iter().map(|(look, _)| add(self.looks.get(look).unwrap_or(&self.glass))).collect(), glass: add(&self.glass) };
        self.lit.push((key, lit.clone()));
        lit
    }
}

/// Fits the cab to each hummer of the map whose model hasn't one yet (see the module notes): its windows' parts taken off and drawn as
/// panes of glass, the lining and the interior hung under its root. Nothing on a map without a hummer, and nothing once each has its
/// own. A hummer waits for its interior while the props are read (`borrow`), its windows as the game has them till then.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn fit(mut commands: Commands, mut cabs: ResMut<Cabs>, usables: Option<Res<Usables>>, game: Res<GameData>, roots: Roots<(Option<&Children>, Has<Fitted>)>,
       parts: Query<(&Mesh3d, &MeshMaterial3d<LevelMaterial>)>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<LevelMaterial>>,
       mut images: ResMut<Assets<Image>>) {
    let Some(usables) = usables else { return };
    for v in usables.vehicles() {
        let object = v.object as u32;
        let Some((root, _, _, (Some(children), false))) = roots.iter().find(|(_, l, p, _)| super::driving::draws(*l, *p, object)) else { continue };
        if cabs.made.is_none() {
            borrow(&game.0);
            if !read(determinism::on()) {
                return;
            }
            let props = READING.lock().ok().map(|mut r| std::mem::replace(&mut *r, Reading::Done));
            let Some(Reading::Read(props)) = props else { return };
            // (once a session, as the props are read once and spent here: if it can't be made, no hummer gets a cab from then on, a later
            // map's neither)
            cabs.made = make(*props, &game.0, &mut meshes, &mut materials, &mut images)
                .map_err(|why| warn!("the hummer's cab can't be made, it stays as the game has it: {why}")).ok();
        }
        let Some(made) = cabs.made.as_mut() else { return };
        // (the model's part that draws each geoset of the hull: the one with its corners. The wheels' cut leaves the hull's parts whole)
        let drawn = |m: &Mesh, h: &HullPart| {
            matches!(m.attribute(Mesh::ATTRIBUTE_POSITION), Some(VertexAttributeValues::Float32x3(p)) if *p == h.positions)
        };
        let of_hull: Vec<(usize, Entity, Handle<LevelMaterial>)> = children.iter().filter_map(|c| {
            let (mesh, material) = parts.get(c).ok()?;
            let mesh = meshes.get(&mesh.0)?;
            Some((made.hull.iter().position(|h| drawn(mesh, h))?, c, material.0.clone()))
        }).collect();
        let Some(lamps) = of_hull.first().and_then(|(_, _, m)| materials.get(m)).map(|m| m.extension.clone()) else { continue };
        let lit = made.lit_by(&lamps, &mut materials);
        let cab = commands.spawn((Cab, Transform::default(), Visibility::default(), Name::new("cab interior"), ChildOf(root))).id();
        let mut hang = |mesh: &Handle<Mesh>, material: &Handle<LevelMaterial>, at: Vec3| {
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Transform::from_translation(at), NotShadowCaster, ChildOf(cab)));
        };
        for ((_, mesh), material) in made.parts.iter().zip(&lit.parts) {
            hang(mesh, material, Vec3::ZERO);
        }
        let mut windows = vec![];
        for (i, part, own) in &of_hull {
            let h = &made.hull[*i];
            if let Some(lining) = &h.lining {
                hang(lining, own, Vec3::ZERO);
            }
            for (at, pane) in &h.panes {
                hang(pane, &lit.glass, *at);
            }
            if !h.panes.is_empty() {
                windows.push(*part);
            }
        }
        if log() {
            println!("cab: {} fitted, {} of its model's parts found, {} windows made glass, lit {}", super::vehicles::name_of(v.name), of_hull.len(),
                     windows.len(), if lamps.indoor { "indoors" } else { "outdoors" });
        }
        for w in windows {
            commands.entity(w).despawn();
        }
        commands.entity(root).insert(Fitted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A geoset with one triangle at each of `at`, 0.2 m high and wide, facing along `normal`.
    fn geoset(material: u32, at: &[Vec3], normal: Vec3) -> Geoset {
        let (up, across) = (Vec3::Y * 0.1, normal.cross(Vec3::Y).normalize_or(Vec3::X) * 0.1);
        let positions: Vec<[f32; 3]> = at.iter().flat_map(|&a| [a - up - across, a - up + across, a + up]).map(|p| p.to_array()).collect();
        let n = positions.len();
        Geoset { positions, normals: vec![normal.to_array(); n], uvs: vec![[0.0; 2]; n], joints: vec![], weights: vec![],
                 indices: (0..n as u32).collect(), material, indoor: false, frames: vec![] }
    }

    /// A mesh's corners.
    fn corners(m: &Mesh) -> Vec<Vec3> {
        match m.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.iter().map(|p| Vec3::from(*p)).collect(),
            _ => vec![],
        }
    }

    /// The windows' panes (`panes`): the side windows' one geoset gives one each side, the rear window across the middle line one alone;
    /// each pane's mesh is about its own middle, where it hangs.
    #[test]
    fn a_window_is_a_pane_a_side() {
        let sides = panes(&geoset(WINDOWS[1], &[Vec3::new(-1.3, 2.0, -0.4), Vec3::new(1.3, 2.0, -0.4)], Vec3::X));
        assert_eq!(sides.len(), 2);
        for ((at, mesh), x) in sides.iter().zip([-1.3, 1.3]) {
            assert!(at.abs_diff_eq(Vec3::new(x, 2.0, -0.4), 1e-5), "{at}");
            assert!(corners(mesh).len() == 3 && corners(mesh).iter().all(|p| p.length() < 0.2));
        }
        let rear = panes(&geoset(WINDOWS[0], &[Vec3::new(-0.2, 2.0, 0.7), Vec3::new(0.2, 2.0, 0.7)], Vec3::Z));
        assert_eq!(rear.iter().map(|(_, m)| corners(m).len()).collect::<Vec<_>>(), [6]);
    }

    /// The lining (`lining`): the hull's triangles round the cab alone, turned to face in; none of a window's.
    #[test]
    fn the_lining_faces_in() {
        let door = Vec3::new(1.35, 1.2, -0.4);
        let bonnet = Vec3::new(1.35, 1.2, -2.4);
        let mesh = lining(&geoset(1, &[door, bonnet], Vec3::X)).expect("the door's");
        let p = corners(&mesh);
        assert!(p.len() == 3 && p.iter().all(|c| c.distance(door) < 0.2), "{p:?}");
        let order: Vec<usize> = mesh.indices().map(|i| i.iter().collect()).unwrap_or_default();
        let faces = (p[order[1]] - p[order[0]]).cross(p[order[2]] - p[order[0]]).normalize();
        assert!(faces.abs_diff_eq(Vec3::NEG_X, 1e-4), "{faces}");
        assert!(lining(&geoset(1, &[bonnet], Vec3::X)).is_none() && lining(&geoset(WINDOWS[2], &[door], Vec3::X)).is_none());
    }
}
