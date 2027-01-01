//! What lies in one of the large ships goes along with her when she moves (#1043): whoever has died aboard, the guns that the dead have let go and whatever
//! else lies loose in her rooms or on her back, and the blood and the bullet holes on her. Until then all of it stayed in the air where it was: a pilot who was
//! killed in flight was left behind there with his gun, and his ship came down with an empty chair.
//!
//! **Nothing of it is the game's**, which has no ship to walk about in. Those who live go along otherwise: on their feet as they step (play_ship_flight.rs
//! `lift`, `Arena::carry`), in the seats with their seat (play_ship_seats.rs `keep`). What lies in her has no step for that, so it is moved here with her frame,
//! its place and its turn, as if it were a part of her (`Step`). The rest is what it does anywhere: it falls, slides and comes to rest on her deck as in a ship that
//! stands (play_ragdoll.rs, play_pickups.rs `physics`), and what falls out of her is left behind.
//!
//! **Where it runs** (`carry`): in the ships' schedule after all that moves one, in flight, in a fall, as she comes to stand or on her legs, and before the seats,
//! which put out whoever has died in one where the ship is by then. It goes by how far her frame is from where the last frame left it, whatever moved it.
//!
//! When a ship goes (play_ship_wreck.rs) what had come to rest in her falls (`let_go`), as those do who were in her. A memory chip, which falls nowhere, is over the
//! ground under it then.

use super::ship_flight::{self, Station, JUMP_REACH};
use super::ship_kit::Model;
use super::ship_seats::{self, frame_now, heading};
use super::*;

/// What is farther than this from the middle of a ship isn't on her (m), and isn't asked about: the Atlas, the largest, is 26 m from there to her nose, 19 m to the
/// tip of a wing (play_ship_flight.rs `sweep`) and some 15 m high.
const FAR: f32 = 40.0;

/// Where the last frame left the ships' frames, by their entities.
#[derive(Resource, Default)]
pub(super) struct Frames(HashMap<Entity, Transform>);

impl Frames {
    /// The map is left: its ships haven't gone from under anything.
    pub(super) fn forget(&mut self) {
        self.0.clear();
    }
}

/// How a ship's frame has moved in a frame: what was at `from` is at `to`, and all of her is turned by `turn` about there.
#[derive(Clone, Copy, Debug)]
struct Step {
    from: Vec3,
    to: Vec3,
    turn: Quat,
}

impl Step {
    /// The move of a frame that was at `was` and is at `now`.
    fn between(was: &Transform, now: &Transform) -> Step {
        Step { from: was.translation, to: now.translation, turn: (now.rotation * was.rotation.inverse()).normalize() }
    }

    /// Where what was at `p` is with it.
    fn at(&self, p: Vec3) -> Vec3 {
        self.to + self.turn * (p - self.from)
    }

    /// Where something that lay as `t` has it lies with it.
    fn placed(&self, t: &Transform) -> Transform {
        Transform { translation: self.at(t.translation), rotation: (self.turn * t.rotation).normalize(), scale: t.scale }
    }
}

/// Whether what was at `p` as the ship's frame was at `was` goes along with her `step`: in her rooms (`gear::aboard`), however she leans, or else over a floor of
/// hers, no farther than someone in a jump goes along (play_ship_flight.rs `lift`). She is `object` in the arena, which has her where she is now, and a `model` of
/// the two with rooms, or a Shrike.
fn goes_along(a: &world::Arena, object: u32, model: Option<Model>, was: &Transform, step: &Step, p: Vec3) -> bool {
    if p.distance_squared(was.translation) > FAR * FAR {
        return false;
    }
    if model.is_some_and(|m| ships::gear::aboard(m, was.compute_affine().inverse().transform_point3(p))) {
        return true;
    }
    let (p, who) = (step.at(p), world::Mover::Ai);
    a.floor_kind(p.x, p.z, p.y + STEP_UP, who).is_some_and(|f| f.2 == Some(object))
        && a.floor_at(p.x, p.z, p.y + STEP_UP, who).is_some_and(|f| p.y - f.0 <= JUMP_REACH)
}

/// `u`, who lies dead in a ship, goes along with her `step`: his place, his ragdoll and the shoves that it still waits for. Gives back where the root of his model
/// is to be drawn with that, if it is there yet.
fn carry_body(u: &mut Player, step: &Step) -> Option<Transform> {
    let (was, stood) = (u.position, Vec3::new(u.prev_xz.x, u.position.y, u.prev_xz.y));
    (u.position, u.prev_xz) = (step.at(was), step.at(stood).xz());
    u.fall_from += u.position.y - was.y;
    for s in &mut u.shoves {
        (s.point, s.dir) = (step.at(s.point), step.turn * s.dir);
    }
    let body = u.ragdoll.as_mut()?;
    let root = body.carry(step.turn, |p| step.at(p));
    u.body_at = Some(body.root());
    Some(root)
}

/// The guns that lie about and every other loose thing, each with its motion once it has one, and the memory chips, which hang over the floor.
type Loose<'w, 's> = Query<'w, 's, (Entity, Option<&'static mut pickups::Body>, Option<&'static dna::Chip>),
                           Or<(With<pickups::Body>, With<pickups::Thrown>, With<weapon_pickups::LyingGun>, With<dna::Chip>)>>;

/// Takes along what lies in each ship that has moved in this frame (see the module notes). The death camera of the player who lies in her goes along with him. In the
/// map editor nothing does: a ship is moved about there, not flown.
#[allow(clippy::too_many_arguments)]
fn carry((mut player, mut squad): (ResMut<Player>, ResMut<Squad>), stations: Query<(Entity, &Station)>, mut loose: Loose, mut marks: Query<(Entity, &mut fx::OnObject)>,
         mut transforms: Query<&mut Transform>, cameras: Query<Entity, With<MainCamera>>, mode: Option<Res<State<editor::EditorMode>>>, mut frames: ResMut<Frames>) {
    if stations.is_empty() && frames.0.is_empty() {
        return;
    }
    let Some(arena) = world::arena() else { return };
    let editing = mode.is_some_and(|m| *m.get() == editor::EditorMode::Edit);
    frames.0.retain(|&ship, was| {
        let there = stations.contains(ship);
        if !there && !editing {
            let_go(was, &mut player, &mut squad, &mut loose, &mut transforms);
        }
        there
    });
    for (ship, station) in &stations {
        let (Some(now), Ok(&root)) = (frame_now(ship, station, &transforms), transforms.get(ship)) else { continue };
        let was = frames.0.insert(ship, now);
        let Some(was) = was.filter(|was| *was != now && !editing && !station.lost(&arena)) else { continue };
        let step = Step::between(&was, &now);
        let with_her = |p: Vec3| goes_along(&arena, station.object(), station.model(), &was, &step, p);
        let in_her = |p: Vec3| now.compute_affine().inverse().transform_point3(p);
        // (who has died in his seat in this very frame is put out of it where she is now: play_ship_seats.rs `keep`)
        let dead = std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter(|u| u.dead && !u.absent && vehicle_riders::in_seat(u).is_none());
        for u in dead {
            if !with_her(u.ragdoll.as_ref().map_or(u.position, |r| r.root())) {
                continue;
            }
            let body = carry_body(u, &step);
            if let Some(mut at) = u.loaded.as_ref().and_then(|l| transforms.get_mut(l.root).ok()) {
                *at = body.unwrap_or_else(|| step.placed(&at));
            }
            if log() {
                println!("ship: {} lies dead in her at {:.2} of her frame", unit_name(u), in_her(u.body_at.unwrap_or(u.position)));
            }
            if u.controlled {
                let turned = heading(now.rotation).zip(heading(was.rotation)).map_or(0.0, |(now, was)| wrap_angle(now - was));
                if let Some(mut view) = cameras.single().ok().and_then(|e| transforms.get_mut(e).ok()) {
                    camera::carry_seat(u, &mut view, &was, &now, turned);
                }
            }
        }
        for (e, body, _) in &mut loose {
            let Some(mut at) = transforms.get_mut(e).ok().filter(|at| with_her(at.translation)) else { continue };
            *at = step.placed(&at);
            if log() {
                println!("ship: {e} lies in her at {:.2} of her frame", in_her(at.translation));
            }
            if let Some(mut body) = body {
                body.carried(step.turn);
            }
        }
        for (e, mut on) in marks.iter_mut().filter(|(_, on)| on.0 == ship) {
            if let Ok(mut at) = transforms.get_mut(e) {
                *at = step.placed(&at);
            }
            // (it is where she is: play_fx.rs `untie_decals` has nothing to do for it until she goes)
            on.1 = root;
        }
    }
}

/// The ship whose frame was at `was` has gone: whoever lies dead where she was, and whatever else, falls, if it had come to rest. What lay under her or beside her
/// settles again where it is.
fn let_go(was: &Transform, player: &mut Player, squad: &mut Squad, loose: &mut Loose, transforms: &mut Query<&mut Transform>) {
    let near = |p: Vec3| p.distance_squared(was.translation) < FAR * FAR;
    for body in std::iter::once(player).chain(squad.0.iter_mut()).filter(|u| u.dead).filter_map(|u| u.ragdoll.as_mut()) {
        if near(body.root()) {
            body.wake();
        }
    }
    for (e, body, chip) in loose {
        let Some(mut at) = transforms.get_mut(e).ok().filter(|at| near(at.translation)) else { continue };
        if let Some(mut body) = body {
            body.let_fall();
        } else if let Some(&dna::Chip(over)) = chip {
            let p = at.translation;
            at.translation.y = floor_y(p.x, p.z, p.y, world::Body::Thing) + over;
        }
    }
}

/// The existing vehicle log covers what lies in the ships as well.
fn log() -> bool {
    std::env::var_os("BF_VEHICLE_LOG").is_some()
}

/// In the ships' schedule, between what moves them and the seats (see the module notes).
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Frames>()
        .add_systems(ships::ShipsUpdate, carry.after(ship_flight::fly).after(ships::gear::animate).before(ship_seats::keep).run_if(in_state(AppState::Playing)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A deck 6 m wide and 20 m long, `y` high in the ship's frame, in an arena whose ground is at 0, with the ship moved on from `was` to `now`; and its number.
    fn deck(y: f32, was: &Transform, now: &Transform) -> (world::Arena, u32) {
        let v = |x: f32, z: f32| Vec3::new(x, y, z);
        let tris = [([v(-3.0, -10.0), v(-3.0, 10.0), v(3.0, 10.0)], 0u8), ([v(-3.0, -10.0), v(3.0, 10.0), v(3.0, -10.0)], 0u8)];
        let (a, object) = world::Arena::flat(0.0).with_piece(&tris, was.compute_matrix());
        a.movable(object, was.compute_matrix()).expect("the deck can be moved");
        assert!(a.move_object(object, now.compute_matrix()));
        (a, object)
    }

    /// What lies in a ship's rooms goes along with her, however she leans, and so does what lies on her outside of them, on her back or a ramp; not what is under
    /// her, beside her or well over her, nor, in a ship without rooms, what has no floor of hers under it.
    #[test]
    fn what_lies_in_her_goes_along() {
        let level = Transform::from_xyz(50.0, 20.0, -30.0).with_rotation(Quat::from_rotation_y(0.7));
        let banked = level.with_rotation(level.rotation * Quat::from_rotation_z(1.3));
        for was in [level, banked] {
            let now = Transform::from_translation(was.translation + Vec3::new(0.9, -0.6, 0.4)).with_rotation(Quat::from_rotation_y(0.02) * was.rotation);
            let ((a, ship), step) = (deck(-3.2, &was, &now), Step::between(&was, &now));
            let along = |model, p: Vec3| goes_along(&a, ship, model, &was, &step, was.transform_point(p));
            let phoenix = Some(Model::Phoenix);
            assert!(along(phoenix, Vec3::new(1.0, -3.1, 2.0)) && along(phoenix, Vec3::new(-1.0, -1.2, -8.0)), "in her rooms");
            assert!(!along(phoenix, Vec3::new(9.0, -3.1, 2.0)) && !along(phoenix, Vec3::new(1.0, -6.0, 2.0)), "beside her, under her");
            assert!(!along(phoenix, Vec3::new(0.0, 60.0, 0.0)), "far off");
            if was == level {
                assert!(along(phoenix, Vec3::new(1.0, -3.1, 9.0)) && !along(phoenix, Vec3::new(1.0, 0.0, 9.0)), "on her outside the rooms, and 3.2 m over that");
                assert!(along(None, Vec3::new(1.0, -3.1, 2.0)) && !along(None, Vec3::new(4.0, -3.1, 2.0)), "a ship without rooms");
            }
            let under = was.translation.with_y(0.0);
            assert!(!goes_along(&a, ship, phoenix, &was, &step, under), "on the ground under her");
        }
    }

    /// A dead one goes along with the ship: where he was in her frame he is after her step, with the shove that his ragdoll still waits for on the same side of him.
    /// So is a gun beside him, turned as she is. (His ragdoll: play_ragdoll.rs `a_carried_body_falls_as_in_a_ship_that_stands`; his camera: play_camera.rs
    /// `the_orbit_goes_along_with_a_ship`.)
    #[test]
    fn a_dead_one_goes_along() {
        let was = Transform::from_xyz(-20.0, 30.0, 8.0).with_rotation(Quat::from_rotation_y(0.4));
        let now = Transform::from_xyz(-19.0, 30.4, 7.2).with_rotation(Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.2));
        let (step, lay) = (Step::between(&was, &now), Vec3::new(1.0, -2.0, 3.0));
        let feet = was.transform_point(lay);
        let mut him = Player { dead: true, position: feet, prev_xz: feet.xz(), fall_from: feet.y, ..Player::new(50) };
        ragdoll::death_shoves(&mut him, ragdoll::Target::Root, feet + Vec3::Y * 0.3, Vec3::X, 40.0, 1, 2.0);
        let of = |frame: &Transform, p: Vec3| frame.compute_affine().inverse().transform_point3(p);
        let hit = of(&was, him.shoves[0].point);
        assert!(carry_body(&mut him, &step).is_none(), "no ragdoll yet");
        assert!(of(&now, him.position).distance(lay) < 1e-4 && him.prev_xz.distance(him.position.xz()) < 1e-4, "{}", of(&now, him.position));
        assert!((him.fall_from - him.position.y).abs() < 1e-4 && of(&now, him.shoves[0].point).distance(hit) < 1e-4);
        let gun = Transform::from_translation(feet).with_rotation(Quat::from_rotation_x(0.3)).with_scale(Vec3::splat(2.0));
        let laid = step.placed(&gun);
        assert!(laid.translation.distance(him.position) < 1e-4 && laid.scale == gun.scale);
        assert!((now.rotation.inverse() * laid.rotation).angle_between(was.rotation.inverse() * gun.rotation) < 1e-3, "a gun beside him");
    }
}
