//! Vehicles (#985, under the vehicles epic #552): the chopper has a cockpit, and a canopy you can see through.
//!
//! **What the real game does: nothing of it.** Nobody flies the game's chopper (play_chopper.rs). Its mesh (h_ed95837f) is an empty shell, its
//! canopy painted with a dark opaque picture. The cockpit is **Reloaded's own design**, approved by the product owner
//! (play_cockpit_design.rs: what stands where, and which of it is the game's props). The hull outside stays as the game has it but for the
//! canopy.
//!
//! **What this does.** On a map with a chopper to fly (`fv_chopper`, play_chopper.rs `CHOPPER`) the props are read, the cockpit made and hung
//! in each of them, in the light of its own hull (play_interior.rs, which all of Reloaded's interiors share), under its model's root, so it
//! flies with the chopper and is gone when the chopper breaks. What it is made of (`plan`), on three nodes (`INSIDE`, `DOOR`, `SEAT`):
//!  - **The cockpit** and the bay behind it: play_cockpit_design.rs `build`, laid into the hull as play_cockpit_hull.rs measures it.
//!  - **The canopy**, taken off the model and drawn as glass, a pane between its frames each (`panes_of`).
//!  - **The side door**: what the hull has inside the design's box for it (play_cockpit_design.rs `DOOR`) is cut out of its geosets
//!    (play_cockpit_hull.rs `split`), and drawn again, in the same materials, on a node of its own with the door's inner side. Shut, as it is
//!    here, it is in the very place the hull had it.
//!  - **The seat**, on a node of its own that stands at its foot.
//!  - **The hull's inner side**: the hull is drawn from outside only (its back faces are culled: none of its materials is two-sided), and
//!    the walls of the design stand 9 cm in from it. At the canopy's edge one sees in between them, and down under the cowl into the nose:
//!    so the triangles that are the shell round the cabin are drawn again facing in (play_cockpit_hull.rs `Hull::shell`).
//!
//! The door and the seat are to move as the pilot gets in and out (the rest of #985): each is all on its own node, by its `Name`, for a system
//! to move.
//!
//! **The pilot** is drawn at his sticks while he flies (`seat_pilot`), as the hummer's driver is at his wheel: his model alone, sat by
//! play_vehicle_seated.rs and play_vehicle_cab_pose.rs, turned and carried with the chopper. He casts no shadow there (`shade_pilot`).
//! His place stays where he got in (play_chopper.rs), but what hits him finds him here (play_vehicles.rs `met`). Getting in and out are as they
//! were: at once.
//!
//! It is only seen: no collision, so a shot and the flight meet the chopper as before. **The scripted choppers** of e01 and e16 are another
//! type with the same mesh, which nobody flies: they stay as the game has them, and their maps read nothing for them.
//!
//! **Where it runs**: `fit`, `seat_pilot` and `shade_pilot`, in that order, in `CockpitUpdate`, a schedule of its own just after the hummer's
//! cab's (`vehicle_cab::CabUpdate`), so no other system's order moves (#240), a chopper drawn, or drawn again, in a frame has its cockpit in
//! that frame, and the pilot is where the frame's flight has taken the chopper. After them comes what both vehicles' windows need for the
//! first-person view (play_interior.rs `look_out`, #1002).
//!
//! **Hooks.** BF_CAB_LOG=1: what was read and from where, what is missing, each chopper fitted (play_interior.rs), and how the pilot fits
//! (play_vehicle_cab_fit.rs). docs/play/vehicles.md, "The chopper's cockpit (#985)", has the recipes.

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bf_viewer::bf::character::Geoset;
use bf_viewer::bf::props::Props;
use bf_viewer::bf::weapon::mesh_geosets;
use bf_viewer::shapes::{Paint, Shapes};

use super::cockpit_design::{self as design, Fitting};
use super::cockpit_hull::{cut_points, panes, split, triangles, Hull};
use super::interior::{Fitter, HullPart, Interior, Left, Node, Plan, Reader};
use super::interior_build::Space;
use super::usables::Usables;
use super::vehicle_cab::CabUpdate;
use super::vehicle_riders::{self, Seat};
use super::vehicles::VehicleControl;
use super::*;

/// The chopper's mesh (its type h_f96a4b05's most detailed one, the one Reloaded draws: 14 geosets).
pub(super) const HULL: u32 = 0xED95_837F;
/// The canopy's geoset by material (16 triangles; its dark picture is the texture h_fa1b42ff).
pub(super) const CANOPY: u32 = 0xEF9C_AA6C;

/// What the cockpit hangs from, each by its place in `Plan::nodes`: the chopper's own frame for all that stands still in it; the same for the
/// side door, so that shut it is where the hull had it to the last bit; and the seat's foot for the seat.
const INSIDE: usize = 0;
const DOOR: usize = 1;
const SEAT: usize = 2;

/// The cockpit's schedule, run just after the hummer's cab's (see the module notes).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CockpitUpdate;

/// The schedule, put after the cab's (whose plugin is added before this one: play.rs), and its systems.
pub fn plugin(app: &mut App) {
    app.init_schedule(CockpitUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(CabUpdate, CockpitUpdate);
    app.init_resource::<Cockpits>()
        .add_systems(CockpitUpdate, (fit, seat_pilot, shade_pilot, super::interior::look_out).chain().run_if(in_state(AppState::Playing)));
    if super::interior::log() {
        app.add_systems(CockpitUpdate, super::vehicle_cab_fit::measure_pilot.after(seat_pilot).run_if(in_state(AppState::Playing)));
    }
}

/// The cockpit's props on their way (play.rs `load_map` starts it for a level with a chopper to fly).
pub(super) static PROPS: Reader = Reader::new("cockpit", "the chopper's cockpit", &design::WANTS);

/// The cockpit every chopper shares, once made, and what it takes up.
#[derive(Resource, Default)]
pub(super) struct Cockpits(Option<(Interior, Spaces)>);

/// What the parts of the cockpit take up (play_cockpit_design.rs `build`).
type Spaces = Vec<(Fitting, Space)>;

impl Cockpits {
    /// What the cockpit's parts take up, for its clearance log (play_vehicle_cab_fit.rs); nothing before it is made.
    pub(super) fn spaces(&self) -> &[(Fitting, Space)] {
        self.0.as_ref().map_or(&[], |c| &c.1)
    }
}

/// The bars of the canopy's frames, of all a cockpit's parts take up (`spaces`): each one's middle, its axes, the last of them along it, and half
/// its size along each. The light of the pilot's HUD ends at them (play_flight_hud.rs `front_pane`).
pub(super) fn bars(spaces: &[(Fitting, Space)]) -> impl Iterator<Item = (Vec3, [Vec3; 3], Vec3)> + '_ {
    spaces.iter().filter_map(|part| match *part {
        (Fitting::Frames, Space::Block { middle, axes, half }) => Some((middle, axes, half)),
        _ => None,
    })
}

/// The triangles of hull geoset `g` that `keep` passes, as a mesh drawn from outside, or with `inside` from within; None with none.
fn mesh_of(g: &Geoset, keep: impl Fn(&[Vec3; 3]) -> bool, inside: bool) -> Option<Mesh> {
    let mut s = Shapes::default();
    s.place(Paint::plain(()), g, keep, Mat4::IDENTITY, inside);
    s.parts.pop().map(|p| p.mesh())
}

/// The canopy's panes (play_cockpit_hull.rs `panes`), each as its middle and its mesh about it.
fn panes_of(canopy: &Geoset) -> Vec<(Vec3, Mesh)> {
    panes(&triangles(canopy)).iter().filter_map(|pane| {
        let mut one = Shapes::default();
        one.place(Paint::plain(()), canopy, |t| pane.contains(t), Mat4::IDENTITY, false);
        one.parts.pop().map(|p| p.centred())
    }).collect()
}

/// What the cockpit makes of geoset `g` of the `hull` (see the module notes): panes of the canopy's; of any other what is left with the door
/// cut out of it, the door's piece, and the inner side of what is left. `cut_at`: the corners of the door's cut in all of the hull
/// (play_cockpit_hull.rs `cut_points`).
fn hull_part(g: &Geoset, hull: &Hull, cut_at: &[Vec3]) -> HullPart<Mesh> {
    let positions = g.positions.clone();
    if g.material == CANOPY {
        return HullPart { positions, left: Left::Nothing, panes: panes_of(g), pieces: vec![] };
    }
    let cut = split(g, design::DOOR, cut_at);
    let inner = mesh_of(cut.as_ref().map_or(g, |c| &c.0), |t| hull.shell(t, design::BACK), true);
    let door = cut.as_ref().and_then(|c| mesh_of(&c.1, |_| true, false));
    let left = cut.map_or(Left::Whole, |c| mesh_of(&c.0, |_| true, false).map_or(Left::Nothing, Left::Cut));
    HullPart { positions, left, panes: vec![], pieces: inner.map(|m| (INSIDE, m)).into_iter().chain(door.map(|m| (DOOR, m))).collect() }
}

/// The cockpit as play_interior.rs makes it: the interior with the props read (play_cockpit_design.rs `build`), and what becomes of the hull
/// as `game` has its mesh. Why not, where the chopper's mesh isn't loaded.
fn plan(props: &Props, game: &Game) -> Result<(Plan, Spaces), String> {
    let geosets = mesh_geosets(game, HULL)?;
    let hull = Hull::new(&geosets, CANOPY);
    let cut_at = cut_points(&geosets, design::DOOR);
    let built = design::build(props, &hull);
    let mut nodes = vec![Node { name: "cockpit", at: Vec3::ZERO, shapes: built.inside.shapes }];
    nodes.insert(DOOR, Node { name: "cockpit door", at: Vec3::ZERO, shapes: built.door });
    nodes.insert(SEAT, Node { name: "cockpit seat", at: design::SEAT, shapes: built.seat });
    let hull = geosets.iter().map(|g| hull_part(g, &hull, &cut_at)).collect();
    Ok((Plan { nodes, hull, glass: &design::GLASS, lamplight: design::lamplight }, built.inside.spaces))
}

/// Hangs the cockpit in each chopper of the map that hasn't one yet (play_interior.rs `Fitter::fit`).
pub(super) fn fit(mut cockpits: ResMut<Cockpits>, usables: Option<Res<Usables>>, mut fitter: Fitter) {
    let Some(usables) = usables else { return };
    fitter.fit(usables.choppers(), &PROPS, &mut cockpits.0, plan);
}

/// Draws the pilot of the player's chopper in its seat, where the frame's flight has taken it (play_vehicle_riders.rs `at_controls`): from
/// his first step there, the frame after he got in, until his ride ends (play_vehicles.rs `control` puts him back on his feet).
fn seat_pilot(ctl: Res<VehicleControl>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut bodies: Query<&mut Visibility>,
              mut transforms: Query<&mut Transform>) {
    if let Some(v) = ctl.piloted() {
        vehicle_riders::at_controls(v, Seat::Pilot, &mut player, &mut squad, &mut bodies, &mut transforms);
    }
}

/// A part of the pilot's model that casts a shadow, but for now is kept from it (`keep_shadow`).
#[derive(Component)]
struct ShadowKept;

/// The parts that cast a shadow; and those kept from it, each with its mesh.
type Casting<'w, 's> = Query<'w, 's, (), (With<Mesh3d>, Without<NotShadowCaster>)>;
type Kept<'w, 's> = Query<'w, 's, (Entity, &'static Mesh3d), With<ShadowKept>>;

/// Keeps the pilot's shadow back as long as he is at the sticks. A character casts one (level_scene.rs `spawn_lighting`) and the chopper, as
/// every level mesh, none: his alone fell through the shut hull, and with the chopper on its gear it was a hard black patch on the left skid
/// and the gun beside it (sdm_e10, e05). **Reloaded's own**, as the characters' shadows are.
fn shade_pilot(mut commands: Commands, player: Res<Player>, squad: Res<Squad>, children: Query<&Children>, casting: Casting, kept: Kept) {
    let pilot = std::iter::once(&*player).chain(squad.0.iter()).find(|u| vehicle_riders::in_seat(u) == Some(Seat::Pilot));
    keep_shadow(&mut commands, pilot.and_then(|u| u.loaded.as_ref()).map(|l| l.root), &children, &casting, &kept);
}

/// Keeps every part under `root` from casting a shadow, or with None gives those that are kept from it theirs back: each with its mesh put on
/// it again, as bevy looks at whether a mesh casts one only when something else of it changes (play_first_person.rs `apply` has where).
fn keep_shadow(commands: &mut Commands, root: Option<Entity>, children: &Query<&Children>, casting: &Casting, kept: &Kept) {
    if let Some(root) = root {
        for part in children.iter_descendants(root).filter(|&e| casting.contains(e)) {
            commands.entity(part).try_insert((NotShadowCaster, ShadowKept));
        }
        return;
    }
    for (part, mesh) in kept {
        commands.entity(part).try_remove::<(NotShadowCaster, ShadowKept)>().try_insert(mesh.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::super::cockpit_hull::{middle, open_sides};
    use super::super::interior_build::{met, testing, Look};
    use super::*;
    use bevy::ecs::system::SystemState;
    use bevy::render::mesh::VertexAttributeValues;

    /// A mesh's triangles, by their corners as they are wound.
    fn faces(m: &Mesh) -> Vec<[Vec3; 3]> {
        let Some(VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { return vec![] };
        let i: Vec<usize> = m.indices().map(|i| i.iter().collect()).unwrap_or_default();
        i.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from(p[i]))).collect()
    }

    /// The cockpit as `plan` has it of the player's files, and the chopper's own geosets; None without the files.
    fn made() -> Option<(Plan, Vec<Geoset>)> {
        let (base, dir) = testing::data()?;
        let props = testing::read(&base, &dir, &design::WANTS);
        let mut level = base.scenery_base();
        level.load_scenery(&dir, "e10").expect("a level with a chopper");
        let geosets = mesh_geosets(&level, HULL).expect("the chopper's mesh");
        Some((plan(&props, &level).expect("a cockpit").0, geosets))
    }

    /// The pilot's shadow at the sticks (`keep_shadow`): every part of his model that casts one is kept from it, wherever it hangs, and gets it
    /// back after; one that never cast any is left as it is.
    #[test]
    fn a_pilot_at_the_sticks_casts_no_shadow() {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let joint = world.spawn(ChildOf(root)).id();
        let parts = [root, joint, joint].map(|under| world.spawn((Mesh3d(Handle::default()), ChildOf(under))).id());
        world.entity_mut(parts[2]).insert(NotShadowCaster);
        let mut state = SystemState::<(Commands, Query<&Children>, Casting, Kept)>::new(&mut world);
        for (aboard, casts) in [(true, [false; 3]), (true, [false; 3]), (false, [true, true, false])] {
            {
                let (mut commands, children, casting, kept) = state.get_mut(&mut world);
                keep_shadow(&mut commands, aboard.then_some(root), &children, &casting, &kept);
            }
            state.apply(&mut world);
            assert_eq!(parts.map(|e| !world.entity(e).contains::<NotShadowCaster>()), casts);
        }
        assert!(parts.iter().all(|&e| !world.entity(e).contains::<ShadowKept>()));
    }

    /// The game's `g` as it is drawn, wound to face outward.
    fn whole(g: &Geoset) -> Vec<[Vec3; 3]> {
        mesh_of(g, |_| true, false).map_or(vec![], |m| faces(&m))
    }

    /// The hull as `plan` has it drawn from outside, the shut door's piece in it, its canopy as the game has it.
    fn outside(plan: &Plan, geosets: &[Geoset]) -> Vec<[Vec3; 3]> {
        geosets.iter().zip(&plan.hull).flat_map(|(g, h)| {
            let mut all = match &h.left { Left::Cut(m) => faces(m), _ => whole(g) };
            all.extend(h.pieces.iter().filter(|p| p.0 == DOOR).flat_map(|p| faces(&p.1)));
            all
        }).collect()
    }

    /// With the player's files, **the shut door leaves no crack**: the hull as it is drawn from outside, the door's piece in it, is open along
    /// the sides the game's mesh is open along and no other (play_cockpit_hull.rs `open_sides`).
    #[test]
    fn the_shut_door_leaves_no_crack() {
        let Some((plan, geosets)) = made() else { return };
        let own: Vec<[Vec3; 3]> = geosets.iter().flat_map(whole).collect();
        let drawn = outside(&plan, &geosets);
        let (now, before) = (open_sides(&drawn), open_sides(&own));
        println!("{} triangles of the hull drawn as {}, {} open sides before, {} now", own.len(), drawn.len(), before.len(), now.len());
        assert!(drawn.len() > own.len() && now == before, "{} sides are open that weren't", now.difference(&before).count());
    }

    /// `n` ways out all round, evenly (a golden spiral).
    fn all_round(n: usize) -> impl Iterator<Item = Vec3> {
        (0..n).map(move |k| {
            let (y, a) = (1.0 - 2.0 * (k as f32 + 0.5) / n as f32, k as f32 * 2.399_963);
            let r = (1.0 - y * y).sqrt();
            Vec3::new(r * a.cos(), y, r * a.sin())
        })
    }

    /// The cockpit as it is drawn, all but its glass, each surface wound to face its own side.
    fn within(plan: &Plan) -> Vec<[Vec3; 3]> {
        let own = plan.nodes.iter().flat_map(|n| n.shapes.parts.iter().filter(|p| !matches!(p.look, Look::Glass(_))).map(|p| (n.at, p.mesh())));
        let hulls = plan.hull.iter().flat_map(|h| &h.pieces).filter(|p| p.0 == INSIDE).map(|p| (Vec3::ZERO, p.1.clone()));
        own.chain(hulls).flat_map(|(at, m)| faces(&m).into_iter().map(move |t| t.map(|c| c + at))).collect()
    }

    /// The pictures of the chopper `picture` makes: how far apart (m) their places are, how many there are to a side, and what is in their
    /// middle. All of the cockpit is in them: it goes 4.2 m from there at most.
    const CELL: f32 = 0.02;
    const SIDE: usize = 440;
    const SHOWN: Vec3 = Vec3::new(0.0, 3.2, -4.7);

    /// The triangles `t` as they are seen from far off, `from` that way, each on the side it is wound to face alone: how near the nearest is
    /// (m toward there from `SHOWN`) at each place of the picture, whose sides go along `right` and `up`.
    fn picture(t: &[[Vec3; 3]], [right, up, from]: [Vec3; 3]) -> Vec<f32> {
        let mut near = vec![f32::MIN; SIDE * SIDE];
        for t in t.iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).dot(from) > 0.0) {
            let at = t.map(|p| Vec2::new((p - SHOWN).dot(right), (p - SHOWN).dot(up)) / CELL + SIDE as f32 / 2.0);
            let far = t.map(|p| (p - SHOWN).dot(from));
            let (b, c) = (at[1] - at[0], at[2] - at[0]);
            let ends = |a: usize| {
                let [low, high] = at.iter().fold([f32::MAX, 0.0], |[low, high]: [f32; 2], p| [low.min(p[a]), high.max(p[a])]);
                (low.ceil().max(0.0) as usize, high as usize)
            };
            let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
            for (x, y) in (y0..=y1.min(SIDE - 1)).flat_map(|y| (x0..=x1.min(SIDE - 1)).map(move |x| (x, y))) {
                let p = Vec2::new(x as f32, y as f32) - at[0];
                let (u, v) = (p.perp_dot(c) / b.perp_dot(c), b.perp_dot(p) / b.perp_dot(c));
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                    let place = &mut near[y * SIDE + x];
                    *place = place.max(far[0] + u * (far[1] - far[0]) + v * (far[2] - far[0]));
                }
            }
        }
        near
    }

    /// With the player's files, **nothing of the cockpit is through the hull**: no corner of it, and no flat piece between corners that are
    /// within. And **from outside it is seen through the canopy alone**: in pictures of the chopper from 200 ways all round, where the cockpit
    /// is nearer than all the hull a pane is nearer still.
    #[test]
    fn nothing_of_the_cockpit_is_seen_past_the_hull() {
        let Some((plan, geosets)) = made() else { return };
        let hull: Vec<[Vec3; 3]> = geosets.iter().flat_map(triangles).collect();
        assert_eq!((hull.len(), plan.hull.iter().map(|h| h.panes.len()).sum::<usize>()), (2088, 9));
        let mut out = vec![];
        for node in &plan.nodes {
            let mut shapes = node.shapes.clone();
            shapes.parts.iter_mut().flat_map(|p| &mut p.positions).for_each(|p| *p = (Vec3::from(*p) + node.at).to_array());
            let ((corners, looked), pieces) = (testing::through(&shapes, &hull, |p| middle(p.z)), testing::crossing(&shapes, &hull));
            println!("{}: {looked} corners, {} through the hull; {} triangles cross it", node.name, corners.len(), pieces.len());
            out.extend(corners.into_iter().chain(pieces));
        }
        let (inside, hull) = (within(&plan), outside(&plan, &geosets));
        let mut seen = vec![];
        for from in all_round(200) {
            let (right, up) = from.any_orthonormal_pair();
            let [inside, hull] = [&inside, &hull].map(|t| picture(t, [right, up, from]));
            let places: Vec<usize> = (0..SIDE * SIDE).filter(|&i| inside[i] > hull[i] + 0.001).collect();
            if let Some(&i) = places.first() {
                let across = |n: usize| (n as f32 - SIDE as f32 / 2.0) * CELL;
                let at = SHOWN + right * across(i % SIDE) + up * across(i / SIDE) + from * inside[i];
                seen.push(format!("from {from:.2}: {} places, one at {at:.2}", places.len()));
            }
        }
        println!("{} triangles of the cockpit, seen past the hull from {} of 200 ways", inside.len(), seen.len());
        let some = |v: &[String]| v.iter().step_by(v.len() / 20 + 1).cloned().collect::<Vec<_>>();
        assert!(out.is_empty() && seen.is_empty(), "{} through the hull: {:#?}\nseen from {} ways: {:#?}", out.len(), some(&out), seen.len(),
                some(&seen));
    }

    /// With the player's files, **from inside the outside is seen through the canopy alone**: whichever way one looks from the pilot's place,
    /// from the bay and from the nose, and in through any of the panes, there is something drawn before the way leaves the hull, or it leaves
    /// it through the canopy.
    #[test]
    fn the_outside_is_seen_through_the_canopy_alone() {
        let Some((plan, geosets)) = made() else { return };
        let hull: Vec<[Vec3; 3]> = geosets.iter().flat_map(triangles).collect();
        // (the hull drawn from outside may come in through it, as the guns' mounts do, and is seen there)
        let mut drawn = within(&plan);
        let door = plan.hull.iter().flat_map(|h| &h.pieces).filter(|p| p.0 == DOOR).map(|p| &p.1);
        let cut = plan.hull.iter().filter_map(|h| match &h.left { Left::Cut(m) => Some(m), _ => None });
        drawn.extend(door.chain(cut).flat_map(faces));
        let canopy: Vec<[Vec3; 3]> = geosets.iter().filter(|g| g.material == CANOPY).flat_map(triangles).collect();
        let inside = [Vec3::new(0.0, 3.93, -5.05), Vec3::new(0.5, 3.4, -4.6), Vec3::new(0.0, 3.6, -2.6), Vec3::new(-0.9, 3.0, -2.2), Vec3::new(0.3, 2.95, -6.9)];
        let mut places: Vec<(Vec3, usize)> = inside.into_iter().map(|at| (at, 6000)).collect();
        for t in &canopy {
            for share in [Vec3::splat(1.0 / 3.0), Vec3::new(0.9, 0.05, 0.05), Vec3::new(0.05, 0.9, 0.05), Vec3::new(0.05, 0.05, 0.9)] {
                let at = t[0] * share.x + t[1] * share.y + t[2] * share.z;
                places.push((at + (middle(at.z) - at).normalize() * 0.01, 1500));
            }
        }
        let (mut looked, mut holes) = (0, vec![]);
        for (at, ways) in places {
            for way in all_round(ways) {
                let to = at + way;
                looked += 1;
                let blocked = drawn.iter().any(|t| (t[1] - t[0]).cross(t[2] - t[0]).dot(way) < 0.0 && met(at, to, t).is_some());
                if !blocked && !canopy.iter().any(|t| met(at, to, t).is_some()) {
                    let left = hull.iter().filter_map(|t| met(at, to, t)).reduce(f32::max).unwrap_or(0.0);
                    holes.push(format!("from {at:.2} along {way:.2}: out at {:.2}", at + way * left));
                }
            }
        }
        println!("{} of {looked} ways lead out through a hole", holes.len());
        assert!(holes.is_empty(), "{} of {looked}: {:#?}", holes.len(), holes.iter().step_by(holes.len() / 40 + 1).collect::<Vec<_>>());
    }
}
