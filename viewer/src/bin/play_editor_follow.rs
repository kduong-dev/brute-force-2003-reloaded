//! What follows a level object the map editor's selection moves, turns or deletes (#624; a child of
//! play_editor_select.rs, whose `Things::move_one` calls `Follow::moved`). Demo tooling, as the
//! selection is: the game has no editor. The selection puts the object's root and its collision where
//! it's asked to (#553: `Arena::movable`, `Arena::move_object`). A door's leaves hang under its root and
//! their faces are its collision's, so they slide or swing where it is now and stop blocking there
//! while it's open (`Arena::set_door_open` holds for a moved door's faces too); a deletion puts it
//! PARK_DEPTH m under. Here, what the level keeps for the object elsewhere is put where the move takes
//! it: from where the level puts it, moved as the object is (`by`: the object's new placement times the
//! inverse of its placement in the level, its scale left out), so a turn swings it round the object's
//! origin and many moves add up to no drift:
//!  - **its triggers** (`Triggers::moved_with`), a door's own (`door_own`): the plate and proximity
//!    detectors in its doorway whose signal reaches its anim-triggers, so it opens as someone comes to
//!    its new place and not at its old one; and the sound-triggers its anim-triggers send to that have no
//!    object of their own (its opening and closing sounds, which play at their own place:
//!    `Sound::moved_to`). What it shares with another object an anim-trigger plays is theirs too, and
//!    stays where the level puts it (each one's move would put it at its own place, so it would be
//!    wherever the last one moved took it): a sound that object's anim-triggers send to as well (two
//!    leaves' sound), and a detector whose doorway holds that object's origin too (a plate between two
//!    leaves; none in the data). A doorway's plate that also opens a door farther off goes with its
//!    door (e10's h_f5f5e199, which reaches h_fd12266b 20.4 m away). A sound-trigger whose first object
//!    is the object plays where that object is
//!    (FUN_00205fb0, play_sound_triggers.rs `sound_place`), so it's told where the object is now, as a
//!    script's move tells it (#392, `Triggers::object_moved`): m09's and m14's Shrike doors' sounds, the
//!    tutorial gate's;
//!  - **its use point** (`Usables::level_moved`), a console's or a wall panel's: its button, use point
//!    and facing, and a special use's points (#145), so the prompt, the ring, the reach, the line of
//!    sight and a special use's walk go with it;
//!  - **its lamps** (`LampsOut::move_lamp`): the level's lamps hung on it by a `<parent>` link
//!    (`LevelLamp::parent`: the torches' and sconces' glows, m14_d's capsules'), in the light buffer the
//!    level materials read (`lamp_move`) and for the characters (`LampsOut::moved`, `lamp_light_at`);
//!  - **its effects**: the level's placed effect objects attached to it or sitting at its hardpoint
//!    (`EffectObject::parent`, `holder`: e01's barrel fires, the torches' flames), their entities moved
//!    (ale_fx `spawn_placed_effects` puts each at its placement, a top entity), so their next particles
//!    come from there and their light effects' lamps go with their newest particles.
//!
//! A deleted object takes all of it PARK_DEPTH m under with it, where nothing is in reach: the door's
//! plate meets nobody and its sounds, its lamps and its effects reach nobody; its undo brings them back.
//! A sound another trigger plays beside a door (one a router before its anim-trigger sends to: e34's
//! gate's, sent by its console's router; m08_a's doors') and the triggers that open a door from
//! elsewhere (a level's trip plates, a console) stay where the level puts them. BF_TOOLS_LOG says what
//! followed each move that isn't a drag's frame.

use std::collections::{HashMap, HashSet};

use bevy::ecs::system::SystemParam;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::triggers::{Class, Trigger, Volume};
use bf_viewer::level_scene::LevelLamps;

use super::*;

/// How far outside a detector's volume (m, across in its frame: a plate's box grown on its x and z, a
/// proximity detector's radius) a door's origin may lie for the detector to be the door's own
/// (`door_own`). The demo's rule, set between the levels' data on each side of it (a survey of the 67
/// detectors in the levels whose signal reaches one door alone, each door's origin taken into the
/// detector's frame as `doorway` takes it): 39 hold their door's origin (sdm_e34's eight plates, sdm_e10's
/// four, mp8's four, the tutorial's 60 x 8 m yard plate h_eefcb023, whose box takes in its gate ...), six
/// miss it by 4.61 m at most, and the rest by 6.2 m to 81 m: the trip plates that open a door as the
/// squad reaches a place, which stay with that place (the nearest, m09_b's h_f3ab8ec9, 6.2 m from
/// h_f1bb0fb0, is a 60 x 20 m plate with twelve targets). The six are m01_a's two plates 5 m in front of
/// its hatch h_fa445160 (2.21 and 2.37 m) and four of the 13 that open a door of type h_e509629f (m09's
/// and m14's doors; the other nine hold their door's origin): m09_c's plate h_08b49656 (0.61 m), m14_b's
/// sphere h_1e415857 (1.46 m), m09_a's plate h_ed74a433 (3.8 m; 6.1 m from h_1081d479) and m09_b's
/// h_1afe1968 (4.61 m; 6.6 m from h_028fb555). 5 m takes in all 13 alike, and nothing more, since nothing
/// lies between 4.61 and 6.2 m; the 3 m of #624's first rounds left m09_a's and m09_b's plates behind (the
/// review's third round). (#624's first survey turned each plate's frame the wrong way and gave other
/// numbers: the review's second round.)
pub(super) const DOORWAY: f32 = 5.0;

/// What follows a level object the selection moves (see the module notes): the level (where each of
/// them is in it), the triggers, the lamps that go out or move (and the light buffer the level
/// materials read them from), and the placed effects started on the map.
#[derive(SystemParam)]
pub(super) struct Follow<'w> {
    map: Res<'w, MapLevel>,
    triggers: Option<ResMut<'w, crate::triggers::Triggers>>,
    lamps: Option<ResMut<'w, crate::lamps::LampsOut>>,
    light: Option<Res<'w, LevelLamps>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
    effects: Option<Res<'w, crate::placed_fx::PlacedEffects>>,
}

impl Follow<'_> {
    /// What follows level object `i` moved by `by` (its new placement times its placement in the
    /// level's inverse, without scale): its triggers, its use point (`usables`, the level's usable
    /// objects), its lamps and its effects (their entities' Transforms in `transforms`), each from
    /// where the level puts it (see the module notes). With `say` (not a drag's frame) and BF_TOOLS_LOG,
    /// a line of what followed.
    pub(super) fn moved(&mut self, i: u32, by: Mat4, transforms: &mut Query<&mut Transform>, usables: Option<&mut crate::usables::Usables>, say: bool) {
        let Some(level) = self.map.0.as_ref() else { return };
        let Some(o) = level.objects.get(i as usize) else { return };
        if o.name == 0 {
            return;
        }
        let mut what: Vec<String> = vec![];
        // its triggers: those bound to it told where it is, a door's own moved with it
        if let Some(tr) = self.triggers.as_mut() {
            tr.object_moved(o.name, by.transform_point3(o.transform.w_axis.truncate()));
            // (an object's origin in the level, by name: the first of that name, as a trigger's name finds it)
            let origin = |name: u32| level.objects.iter().find(|p| p.name == name).map(|p| p.transform.w_axis.truncate());
            let own = door_own(&level.triggers, o.name, o.transform.w_axis.truncate(), origin);
            for &(name, m) in &own {
                tr.moved_with(name, by * m);
            }
            if !own.is_empty() {
                what.push(format!("its triggers {}", own.iter().map(|(n, _)| format!("h_{n:08x}")).collect::<Vec<_>>().join(" ")));
            }
        }
        // its use point
        if usables.is_some_and(|u| u.level_moved(o.name, by)) {
            what.push("its use point".into());
        }
        // its lamps, in the light buffer and for the characters
        let hung: Vec<usize> = level.lamps.iter().enumerate().filter(|(_, l)| l.parent == o.name).map(|(k, _)| k).collect();
        if let (Some(out), false) = (self.lamps.as_mut(), hung.is_empty()) {
            let mut buffer = self.light.as_ref().and_then(|l| self.buffers.get_mut(&l.0));
            let mut put = vec![];
            for &k in &hung {
                let at = by.transform_point3(level.lamps[k].at);
                out.move_lamp(k, at, buffer.as_deref_mut());
                put.push(format!("lamp h_{:08x} at {:.2}, {:.2}, {:.2}", level.lamps[k].name, at.x, at.y, at.z));
            }
            what.push(put.join(", "));
        }
        // its effects
        let mut moved = 0;
        if let Some(fx) = self.effects.as_ref() {
            for e in level.effect_objects.iter().filter(|e| e.parent == o.name || e.holder == o.name) {
                for p in fx.0.iter().filter(|p| p.name == e.name) {
                    for &entity in &p.entities {
                        if let Ok(mut t) = transforms.get_mut(entity) {
                            *t = Transform::from_matrix(by * e.transform);
                            moved += 1;
                        }
                    }
                }
            }
        }
        if moved > 0 {
            what.push(format!("{moved} effect{}", if moved == 1 { "" } else { "s" }));
        }
        if say && !what.is_empty() && std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("selection: with level object {i} (h_{:08x}): {}", o.name, what.join(", "));
        }
    }
}

/// The triggers that go with door `door` (an object an anim-trigger plays, by name) whose origin is
/// at `at`, each with its transform in the level: the sound-triggers its anim-triggers send to with no
/// object of their own (they play at their own place: a door's opening and closing sounds, 42 in the
/// data, none farther than 6 m from its door), and the plate and proximity detectors whose signal
/// reaches one of its anim-triggers (through routers, as the level's doorway plates reach theirs) and
/// whose volume, grown `DOORWAY` across, holds its origin (`doorway`). Not what it shares with another
/// object an anim-trigger plays (#624's review), which would be wherever the last of the two moved took
/// it (`Triggers::moved_with` puts it where it's told), so it stays where the level puts it: a sound
/// that object's anim-triggers send to as well, and a detector that reaches them too and whose doorway
/// holds that object's origin (`origin`: where the level puts an object, by name) as well as this
/// door's, as a plate between two leaves would. A detector in this door's doorway that also opens a
/// door farther off is this door's (the second round of the review: e10's plate h_f5f5e199 holds
/// h_fa29ecfd's origin and reaches h_fd12266b's anim-trigger through a router, 20.4 m away; the first
/// round left it behind). None for an object no anim-trigger plays. The demo's rule for the map editor
/// (#624): the game moves no door.
pub(super) fn door_own(triggers: &[Trigger], door: u32, at: Vec3, origin: impl Fn(u32) -> Option<Vec3>) -> Vec<(u32, Mat4)> {
    let anims: HashSet<u32> = triggers.iter().filter(|t| matches!(t.class, Class::Anim) && t.objects.first() == Some(&door)).map(|t| t.name).collect();
    if anims.is_empty() {
        return vec![];
    }
    // (a name's first trigger, as `Triggers::by_name` keeps it)
    let mut by_name: HashMap<u32, &Trigger> = HashMap::new();
    for t in triggers {
        by_name.entry(t.name).or_insert(t);
    }
    // (the anim-triggers that play another object, with that object: what they share with this door's stays)
    let others: HashMap<u32, u32> = by_name.values()
        .filter(|t| matches!(t.class, Class::Anim))
        .filter_map(|t| t.objects.first().filter(|&&o| o != door).map(|&o| (t.name, o)))
        .collect();
    let shared = |sound: u32| triggers.iter().any(|t| others.contains_key(&t.name) && t.targets.contains(&sound));
    let mut own: Vec<(u32, Mat4)> = vec![];
    let mut add = |name: u32, m: Mat4| {
        if !own.iter().any(|x| x.0 == name) {
            own.push((name, m));
        }
    };
    for t in triggers.iter().filter(|t| anims.contains(&t.name)) {
        for s in t.targets.iter().filter_map(|n| by_name.get(n)) {
            if let (Class::Sound(_), true, Some(m)) = (&s.class, s.objects.is_empty(), s.transform) {
                if !shared(s.name) {
                    add(s.name, m);
                }
            }
        }
    }
    for d in triggers {
        let (Class::Detector { volume, .. }, Some(m)) = (&d.class, d.transform) else { continue };
        if !doorway(*volume, m, at) {
            continue;
        }
        let reached = reached(d, &by_name);
        // (another object it opens whose origin its doorway holds too: theirs as much as this door's)
        let theirs_too = || reached.iter().filter_map(|n| others.get(n)).filter_map(|&o| origin(o)).any(|p| doorway(*volume, m, p));
        if reached.iter().any(|n| anims.contains(n)) && !theirs_too() {
            add(d.name, m);
        }
    }
    own
}

/// The triggers detector `d`'s signal reaches, by name: its targets, and the targets of each router
/// it reaches (`by_name`: a name's first trigger).
fn reached(d: &Trigger, by_name: &HashMap<u32, &Trigger>) -> HashSet<u32> {
    let mut seen: HashSet<u32> = HashSet::new();
    let mut next: Vec<u32> = d.targets.clone();
    while let Some(n) = next.pop() {
        if seen.insert(n) {
            if let Some(r) = by_name.get(&n).filter(|r| matches!(r.class, Class::Router { .. })) {
                next.extend(&r.targets);
            }
        }
    }
    seen
}

/// Whether a detector's volume `volume` at `m`, grown `DOORWAY` across, holds `at` seen from above: a
/// plate's box (half-extents in its frame) on its x and z, a proximity detector's sphere by the distance
/// across from its centre. Its height doesn't count: a doorway's plate lies on the floor at the door's
/// foot, its origin a metre or two above it.
fn doorway(volume: Volume, m: Mat4, at: Vec3) -> bool {
    match volume {
        Volume::Plate(size) => {
            let p = m.inverse().transform_point3(at);
            p.x.abs() <= size.x + DOORWAY && p.z.abs() <= size.z + DOORWAY
        }
        Volume::Sphere(r) => {
            let c = m.w_axis.truncate();
            Vec2::new(at.x - c.x, at.z - c.z).length() <= r + DOORWAY
        }
    }
}

/// `m` without its scale: its turn and its place, what a move takes what follows an object by (`by`).
pub(super) fn rigid(m: Mat4) -> Mat4 {
    let (_, turn, at) = m.to_scale_rotation_translation();
    Mat4::from_rotation_translation(turn, at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::triggers::{Filter, SoundTrigger};

    /// A trigger of class `class` named `name`, sending to `targets`, with `objects` and a transform at
    /// `at` (none for None).
    fn trigger(name: u32, class: Class, targets: &[u32], objects: &[u32], at: Option<Vec3>) -> Trigger {
        Trigger { tag: 0, name, enabled: true, disable_after_entry: false, disable_after_event: false, die_after_event: false, dead: false,
                  id: 0, entries: vec![], targets: targets.to_vec(), objects: objects.to_vec(), transform: at.map(Mat4::from_translation),
                  class, element: Default::default() }
    }

    /// A plate-detector of half-extents `size` that lets anyone in.
    fn plate(size: Vec3) -> Class {
        Class::Detector { volume: Volume::Plate(size), filter: Filter::default(), keep_when_disabled: false, phantom: 0, damage: None }
    }

    /// A sound-trigger (what it plays doesn't matter here).
    fn sound() -> Class {
        Class::Sound(SoundTrigger { sound: 0, looping: false, kind: 1, hardpoint: 0, near: false, hush: false, fade_in: 0.0, fade_out: 0.0,
                                    max_distance: -1.0, min_distance: -1.0, volume: -1.0, priority: -1 })
    }

    /// #624: a door's own triggers are its anim-trigger's sounds with no object, and the plates in its
    /// doorway that reach its anim-trigger through routers; a plate that reaches it from farther than
    /// DOORWAY, one in its doorway that reaches another door, a sound with an object of its own and
    /// another door's sound aren't, nor (the review) a sound with no object that it shares with another
    /// door or a plate it shares with another door in the same doorway (a second leaf beside it). A plate
    /// in its doorway that also opens a door 20 m off is its own, as e10's h_f5f5e199 (the review's
    /// second round), and so is one that also opens an object the level doesn't place.
    #[test]
    fn a_doors_own_triggers() {
        let door = 0xd00d;
        let router = |name: u32, targets: &[u32]| trigger(name, Class::Router { filters: false, out_signal: -1 }, targets, &[], None);
        let triggers = vec![
            trigger(1, Class::Anim, &[10, 11, 12, 14], &[door], None),
            router(2, &[1]),
            trigger(10, sound(), &[], &[], Some(Vec3::new(1.0, 2.0, 0.0))),
            trigger(11, sound(), &[], &[door], Some(Vec3::new(1.0, 2.0, 0.0))),
            // (another door's anim-trigger and sound, and a sound the two share)
            trigger(3, Class::Anim, &[13, 14], &[0xbeef], None),
            trigger(13, sound(), &[], &[], Some(Vec3::ZERO)),
            trigger(14, sound(), &[], &[], Some(Vec3::new(1.0, 2.0, 0.0))),
            // (a plate in the doorway that opens both, through a router to each: the other leaf is 1 m off)
            router(4, &[1, 3]),
            trigger(24, plate(Vec3::new(2.0, 2.0, 2.0)), &[4], &[], Some(Vec3::ZERO)),
            // (e10's shape: a plate in the doorway that opens this door and, through a router, a door 20 m
            // off; one that opens this door and an object the level doesn't place)
            trigger(5, Class::Anim, &[], &[0xfa2], None),
            router(6, &[5]),
            trigger(25, plate(Vec3::new(2.0, 2.0, 3.0)), &[1, 6], &[], Some(Vec3::new(0.0, 1.3, 0.5))),
            trigger(7, Class::Anim, &[], &[0xcafe], None),
            trigger(26, plate(Vec3::new(2.0, 2.0, 2.0)), &[1, 7], &[], Some(Vec3::ZERO)),
            // the doorway's plate, through the router; one 2 m outside its door's box, straight to it
            trigger(20, plate(Vec3::new(4.0, 2.0, 2.0)), &[2], &[], Some(Vec3::new(0.5, -2.0, 0.3))),
            trigger(21, plate(Vec3::new(2.0, 2.0, 2.0)), &[1], &[], Some(Vec3::new(0.0, -2.0, 4.0))),
            // a trip plate 10 m off; a plate in the doorway that reaches the other door alone
            trigger(22, plate(Vec3::new(2.0, 2.0, 2.0)), &[2], &[], Some(Vec3::new(0.0, 0.0, 10.0))),
            trigger(23, plate(Vec3::new(2.0, 2.0, 2.0)), &[3], &[], Some(Vec3::ZERO)),
        ];
        let origin = |name: u32| match name {
            0xd00d => Some(Vec3::new(0.0, 1.0, 0.0)),
            0xbeef => Some(Vec3::new(1.0, 1.0, 0.0)),
            0xfa2 => Some(Vec3::new(17.0, 3.0, -11.0)),
            _ => None,
        };
        let own: Vec<u32> = door_own(&triggers, door, Vec3::new(0.0, 1.0, 0.0), origin).into_iter().map(|(n, _)| n).collect();
        assert_eq!(own, vec![10, 25, 26, 20, 21]);
        // (the other leaf 20 m off: the plate they share is this door's again)
        let far = |name: u32| if name == 0xbeef { Some(Vec3::new(20.0, 1.0, 0.0)) } else { origin(name) };
        let own: Vec<u32> = door_own(&triggers, door, Vec3::new(0.0, 1.0, 0.0), far).into_iter().map(|(n, _)| n).collect();
        assert_eq!(own, vec![10, 24, 25, 26, 20, 21]);
        // (a sphere: by its radius and DOORWAY across, whatever the height)
        let triggers = vec![
            trigger(1, Class::Anim, &[], &[door], None),
            trigger(30, Class::Detector { volume: Volume::Sphere(5.0), filter: Filter::default(), keep_when_disabled: false, phantom: 0, damage: None },
                    &[1], &[], Some(Vec3::new(5.0 + DOORWAY - 0.1, 30.0, 0.0))),
            trigger(31, Class::Detector { volume: Volume::Sphere(5.0), filter: Filter::default(), keep_when_disabled: false, phantom: 0, damage: None },
                    &[1], &[], Some(Vec3::new(5.0 + DOORWAY + 0.1, 0.0, 0.0))),
        ];
        assert_eq!(door_own(&triggers, door, Vec3::ZERO, origin).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), vec![30]);
        // (an object no anim-trigger plays has none)
        assert!(door_own(&triggers, 0xbeef, Vec3::ZERO, origin).is_empty());
    }

    /// #624: what follows a move goes by the object's turn and place, not its scale.
    #[test]
    fn the_move_leaves_the_scale_out() {
        let rest = Mat4::from_scale_rotation_translation(Vec3::splat(2.0), Quat::from_rotation_y(0.5), Vec3::new(1.0, 2.0, 3.0));
        let to = Mat4::from_scale_rotation_translation(Vec3::splat(2.0), Quat::from_rotation_y(0.5 + std::f32::consts::FRAC_PI_2), Vec3::new(11.0, 2.0, 3.0));
        let by = rigid(to) * rigid(rest).inverse();
        // (a point 1 m east of the object's origin swings round to 1 m north of its new place: a quarter
        // turn to the left seen from above takes +x to -z)
        let p = by.transform_point3(Vec3::new(2.0, 2.0, 3.0));
        assert!((p - Vec3::new(11.0, 2.0, 2.0)).length() < 1e-5, "{p}");
    }
}
