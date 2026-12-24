//! Vehicles (#984, under the vehicles epic #552): the hummer's cab has an interior, and windows you can see through.
//!
//! **What the real game does: nothing of it.** The game's hummer is a breakable object nobody rides in. Its mesh (h_fbcd676a) is an empty
//! shell: a floor and a roof, no seat, no dashboard, and three window geosets painted with a dark opaque picture. The interior is
//! **Reloaded's own design**, approved by the product owner (play_vehicle_cab_design.rs: what stands where, and which of it is the game's
//! props). The hull outside stays as the game has it but for the windows.
//!
//! **What this does.** On a map with a hummer the props are read, the interior made and hung in each hummer, in the light of its own hull
//! (play_interior.rs, which all of Reloaded's interiors share), under its model's root, so the wheels' cut (play_driving.rs `pose_wheels`,
//! the root's own parts only) never meets it. What it is made of (`plan`):
//!  - **The interior** itself: play_vehicle_cab_design.rs `build`.
//!  - **The windows** (`WINDOWS`), taken off the model and drawn as glass (`GLASS`), a pane each (`panes`).
//!  - **The lining**: the hull is drawn from outside only (its back faces are culled: none of its materials is two-sided), so from
//!    inside there would be nothing between the interior's own panels. The hull's triangles round the cab are drawn again facing in
//!    (`lining`), made at run time from the player's own mesh, each in its own material.
//!
//! It is only seen: no collision, so a shot, a grenade and the ride's camera meet the hummer as before. Where the riders sit in it is
//! play_vehicle_ai.rs `seat_local`, how play_vehicle_seated.rs.
//!
//! **Where it runs**: `fit` in `CabUpdate`, a schedule of its own just after the ride's (`vehicles::VehicleUpdate`), so no other system's
//! order moves (#240) and a hummer drawn, or drawn again, in a frame has its cab in that frame.
//!
//! **Hooks.** BF_CAB_LOG=1: what was read and from where, what is missing, each hummer fitted (play_interior.rs), and each rider's clearance
//! in the cab (play_vehicle_cab_fit.rs). docs/play/vehicles.md, "The hummer's cab", has the recipes.

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bf_viewer::bf::character::Geoset;
use bf_viewer::bf::props::Props;
use bf_viewer::bf::weapon::mesh_geosets;
use bf_viewer::shapes::{Paint, Shapes};

use super::interior::{log, Fitter, HullPart, Interior, Left, Node, Plan, Reader};
use super::interior_build::Space;
use super::usables::Usables;
use super::vehicle_cab_design::{self as design, Fitting};
use super::vehicles::VehicleUpdate;
use super::*;

/// The hummer's mesh (its archetype h_f624d98a's most detailed one, the one Reloaded draws).
pub(super) const HULL: u32 = 0xFBCD_676A;
/// The mesh's three window geosets by material: the rear window, the two side windows (one geoset) and the windscreen's two. (The
/// ticket's h_e3f722a9, h_f07ca6eb and h_ee81061c are their textures: the dark picture of a pane each.)
pub(super) const WINDOWS: [u32; 3] = [0xEFE9_5D2B, 0xF4A4_B7E5, 0xE686_A021];

/// The panes' glass (`Plan::glass`): the design's, the look the product owner approved.
const GLASS: [[f32; 4]; 1] = [[0.12, 0.2, 0.2, 0.22]];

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

/// The cab's props on their way (play.rs `load_map` starts it for a level with a hummer, `fit` for one put down later).
pub(super) static PROPS: Reader = Reader::new("cab", "the hummer's cab", &design::WANTS);

/// The interior every hummer shares, once made, and what it takes up.
#[derive(Resource, Default)]
pub(super) struct Cabs(Option<(Interior, Spaces)>);

/// What the parts of the cab take up (play_vehicle_cab_design.rs `build`).
type Spaces = Vec<(Fitting, Space)>;

impl Cabs {
    /// What the interior takes up, for the clearance log (play_vehicle_cab_fit.rs); nothing before it's made.
    pub(super) fn spaces(&self) -> &[(Fitting, Space)] {
        self.0.as_ref().map_or(&[], |(_, spaces)| spaces)
    }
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
        one.parts.pop().map(|p| p.centred())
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

/// The cab as play_interior.rs makes it: the interior with the props read (play_vehicle_cab_design.rs `build`), and the panes and the lining
/// of the hull as `game` has its mesh. Why not, where the hummer's mesh isn't loaded.
fn plan(props: &Props, game: &Game) -> Result<(Plan, Spaces), String> {
    let hull = mesh_geosets(game, HULL)?.iter().map(|g| HullPart {
        positions: g.positions.clone(),
        left: if WINDOWS.contains(&g.material) { Left::Nothing } else { Left::Whole },
        panes: if WINDOWS.contains(&g.material) { panes(g) } else { vec![] },
        pieces: lining(g).map(|m| (0, m)).into_iter().collect(),
    }).collect();
    let built = design::build(props);
    let nodes = vec![Node { name: "cab interior", at: Vec3::ZERO, shapes: built.shapes }];
    Ok((Plan { nodes, hull, glass: &GLASS, lamplight: design::lamplight }, built.spaces))
}

/// Hangs the cab in each hummer of the map that hasn't one yet (play_interior.rs `Fitter::fit`).
fn fit(mut cabs: ResMut<Cabs>, usables: Option<Res<Usables>>, mut fitter: Fitter) {
    let Some(usables) = usables else { return };
    fitter.fit(usables.vehicles(), &PROPS, &mut cabs.0, plan);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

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
