//! Vehicles (#984, under the vehicles epic #552): how the two in the hummer's cab fit it, for its log. Whoever sits in the driver's or the
//! front passenger's seat has to be clear of the dashboard, the wheel, the doors, the seats, the roof and the windows, and pictures alone
//! don't show a hand 2 cm into a door. With BF_CAB_LOG=1 each one's skin, posed as it is drawn, is held against what the cab's parts take up
//! (play_vehicle_cab_design.rs `Space`), and what of it comes nearest to each part, or deepest into it, is printed every `EVERY` s.
//!
//! A line: `cab fit t 4.00 Brutus in the driver's seat: head the roof -0.043, ...; hands ...`: for each part of the body (`Part`) the
//! parts of the cab it is in or within `NEAR` of, by how far (m, over 0 into it, under 0 short of it), the worst since the last line.
//! What is always there: the cushion the body sits in, the feet on the floor, the driver's hands on the wheel's rim, and the backs of the
//! heavier bodies in the padding of their seat's.
//!
//! **Where it runs**: a system of its own in the cab's schedule (`vehicle_cab::CabUpdate`), added only with the hook, so a run without it
//! has none of it.

use bf_viewer::bf::hash::h;

use super::vehicle_cab::{Cabs, CabUpdate};
use super::vehicle_cab_design::Fitting;
use super::vehicle_riders::{self, Seat};
use super::vehicles::VehicleControl;
use super::*;

/// How often a line is printed (s of the character's own clock), and how near (m) a part of the cab is worth naming.
const EVERY: f32 = 1.0;
const NEAR: f32 = 0.05;
/// How far (m) from the knee's joint the skin of the thigh and the calf counts as the knee.
const KNEE: f32 = 0.13;

/// A part of a body, as the log tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Part {
    Head,
    Hands,
    Arms,
    Knees,
    Legs,
    Feet,
    Trunk,
}

/// The Biped's bones by the part they move; a bone of none of these names (a coat's, a tail's) goes with the first one over it that has one.
const BONES: [(Part, &[&str]); 6] = [
    (Part::Head, &["Bip01 Head", "Bip01 Neck"]),
    (Part::Hands, &["Bip01 L Hand", "Bip01 R Hand"]),
    (Part::Arms, &["Bip01 L Clavicle", "Bip01 R Clavicle", "Bip01 L UpperArm", "Bip01 R UpperArm", "Bip01 L Forearm", "Bip01 R Forearm"]),
    (Part::Legs, &["Bip01 L Thigh", "Bip01 R Thigh", "Bip01 L Calf", "Bip01 R Calf"]),
    (Part::Feet, &["Bip01 L Foot", "Bip01 R Foot", "Bip01 L HorseLink", "Bip01 R HorseLink"]),
    (Part::Trunk, &["Bip01", "Bip01 Pelvis", "Bip01 Spine", "Bip01 Spine1", "Bip01 Spine2", "Bip01 Spine3"]),
];

/// The system, in the cab's schedule, with the hook alone (play_vehicle_cab.rs `plugin`).
pub(super) fn plugin(app: &mut App) {
    app.add_systems(CabUpdate, measure.run_if(in_state(AppState::Playing)));
}

/// The part each of `model`'s bones moves (`BONES`).
fn parts(model: &Character) -> Vec<Part> {
    let named: HashMap<u32, Part> = BONES.iter().flat_map(|(p, names)| names.iter().map(|n| (h(n), *p))).collect();
    (0..model.bones.len()).map(|i| {
        let mut at = Some(i);
        while let Some(k) = at {
            if let Some(&p) = named.get(&model.bones[k]) {
                return p;
            }
            at = model.parent[k];
        }
        Part::Trunk
    }).collect()
}

/// `model`'s skin in the pose `world` (its bones in the model's frame), each point with the part of the body it's on: that of the bone that
/// moves it most, and the knee's within `KNEE` of a calf's joint.
fn skin(model: &Character, world: &[Mat4]) -> Vec<(Part, Vec3)> {
    let of = parts(model);
    let knees: Vec<Vec3> = ["Bip01 L Calf", "Bip01 R Calf"].iter()
        .filter_map(|n| world.get(model.bones.iter().position(|&b| b == h(n))?).map(|w| w.w_axis.truncate())).collect();
    super::vehicle_cab_pose::corners(model, world).into_iter().map(|(bone, at)| {
        (match of.get(bone).copied().unwrap_or(Part::Trunk) {
            Part::Legs if knees.iter().any(|k| k.distance(at) < KNEE) => Part::Knees,
            p => p,
        }, at)
    }).collect()
}

/// Who sits there, for the log's sums: the character and the type it's of (`Loaded::kind`), so that one changing its type
/// (BF_TEST_SQUAD_SLOT) starts anew.
type Sitting = (Who, u32);

/// The cab's two, held against its parts (see the module notes).
fn measure(ctl: Res<VehicleControl>, cabs: Res<Cabs>, player: Res<Player>, squad: Res<Squad>,
           mut worst: Local<HashMap<(Sitting, Part, Fitting), (f32, Vec3)>>, mut told: Local<HashMap<Sitting, f32>>) {
    let Some(v) = ctl.riding() else { return };
    let into = v.place().inverse();
    for p in std::iter::once(&*player).chain(squad.0.iter()) {
        let Some(seat) = vehicle_riders::in_seat(p).filter(|s| matches!(s, Seat::Driver | Seat::Front)) else { continue };
        let (Some(root), Some(l)) = (vehicle_seated::root(p), p.loaded.as_ref()) else { continue };
        let who = (p.who(), l.kind);
        for (part, at) in skin(&l.model, &p.last_world) {
            let at = into.transform_point3(root.transform_point3(at));
            for (fitting, space) in cabs.spaces() {
                let depth = space.depth(at);
                if depth > -NEAR {
                    let w = worst.entry((who, part, *fitting)).or_insert((depth, at));
                    if depth > w.0 {
                        *w = (depth, at);
                    }
                }
            }
        }
        let since = told.entry(who).or_insert(p.sim_time);
        if p.sim_time - *since < EVERY {
            continue;
        }
        *since = p.sim_time;
        let mut mine: Vec<(Part, Fitting, f32, Vec3)> = worst.iter().filter(|(k, _)| k.0 == who).map(|(k, &(d, at))| (k.1, k.2, d, at)).collect();
        worst.retain(|k, _| k.0 != who);
        mine.sort_by(|a, b| a.0.cmp(&b.0).then(b.2.total_cmp(&a.2)));
        let list: Vec<String> = mine.iter().map(|(part, f, d, at)| format!("{part:?} {} {d:.3} at {at:.2}", f.name())).collect();
        println!("cab fit t {:.2} {} in the {} seat: {}", p.sim_time, unit_name(p), seat.name(), list.join("; "));
    }
}

#[cfg(test)]
mod tests {
    use super::super::vehicle_ai::seat_local;
    use super::super::vehicle_cab_design::{build, WANTS};
    use super::super::vehicle_cab_pose::{idles, Sit, Sitter};
    use super::super::vehicle_seated::{eased, Body, Posture, HANDS_TIME};
    use super::*;
    use bf_viewer::bf::props::Props;

    /// The levels and type archives that have every character type between them (play_testmap.rs `TEST_LEVELS` after the first, and its
    /// `TYPE_ARCHIVES`).
    const LEVELS: [&str; 11] = ["mp_common", "mp1", "mp2", "mp3", "mp4", "mp6", "mp7", "mp8", "m02_a", "m09_a", "sdm_e34"];
    const ARCHIVES: [&str; 31] = [
        "e05", "e06", "e10", "e13", "e16", "e23", "e34", "e40", "m01_a", "m01_b", "m02_b", "m02_c", "m03_a", "m03_b", "m03_c",
        "m04_a", "m05_a", "m05_c", "m05_d", "m05_y", "m07_a", "m07_b", "m07_c", "m08_a", "m08_b", "m09_b", "m09_c",
        "m14_a", "m14_b", "m14_d", "tutorial",
    ];
    /// How often (s) an idle is looked at, and at most how many times; and a medkit's use, which is quicker.
    const STEP: f32 = 0.2;
    const MOST: usize = 60;
    const STEP_OF_USE: f32 = 0.05;

    /// How deep (m) `part` of a body in the seat `own` (its cushion and its back) may be in `fitting`: a trunk and its thighs in the cushion,
    /// which is 0.10 thick and on the seat's box, and a trunk in the padding of the back; what the hands hold and the feet stand on; and the
    /// Seers' robes and capes, which go through the seat they lie on, down in its box to the mat, and into the console's side
    /// (docs/play/vehicles.md, "The hummer's cab (#984)"). Nothing of anything else.
    fn may(part: Part, fitting: Fitting, own: (Fitting, Fitting), robed: bool) -> f32 {
        match (part, fitting) {
            (Part::Trunk, f) if f == own.0 => if robed { 0.35 } else { 0.11 },
            (Part::Legs, f) if f == own.0 => if robed { 0.14 } else { 0.07 },
            (Part::Trunk, f) if f == own.1 => 0.05,
            (Part::Hands, Fitting::Steering) if own.0 == Fitting::DriverSeat => 0.022,
            (Part::Feet, Fitting::Floor) => 0.002,
            (Part::Trunk, Fitting::Console) if robed => 0.13,
            (Part::Trunk, Fitting::Steering) if robed => 0.035,
            (Part::Trunk, Fitting::Floor) if robed => 0.01,
            _ => 0.0,
        }
    }

    /// **Every body that can sit in the cab** (each model and motion set once, with the clips of the first of its types), through its idles
    /// (play_vehicle_cab_pose.rs `idles`) and a medkit's use where it has the clip (over the first idle, the hands on their way to it and back
    /// as `hands_step` has them), in both seats, held against all the cab takes up: no head, hand, arm, knee, leg or foot in anything (but as
    /// `may` says). An idle is looked at every `STEP` s, a long one `MOST` times, so not what is between two looks. Ignored: it needs the game's
    /// data (BF_DATA_DIR, else ../Brute Force/data); run it with `cargo test --bin bf_play -- --ignored every_body_clears_the_cab --nocapture`
    /// (a minute and a half), which prints each one's nearest misses.
    #[test]
    #[ignore = "needs the game's data"]
    fn every_body_clears_the_cab() {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let mut game = Game::load(&dir).expect("the game's data");
        game.load_level(&dir, "sdm_e34").expect("sdm_e34");
        for level in LEVELS {
            game.load_level_data(&dir, level).unwrap_or_else(|e| panic!("{level}: {e}"));
        }
        for (archive, r) in game.load_type_assets(&dir, &ARCHIVES, "en", |_| true) {
            r.unwrap_or_else(|e| panic!("{archive}: {e}"));
        }
        let spaces = build(&Props::read(&game, &dir, &WANTS)).spaces;
        let mut types: Vec<_> = game.character_types.values().collect();
        types.sort_by_key(|t| (t.archive != "common", t.key));
        let (mut seen, mut sat, mut used, mut looked, mut bad) = (std::collections::HashSet::new(), 0, 0, 0, vec![]);
        for t in types.into_iter().filter(|t| seen.insert((t.mesh, t.motion_set))) {
            let Ok(model) = Character::load_type(&game, t, 0) else { continue };
            let mut clips = pick_clips(&model, &game);
            enemies::table_clips(&mut clips, &model, &enemies::motions(&model, &game, t), &game, t);
            let set = game.motion_sets.get(&t.motion_set);
            let body = Body::new(&model, &game, clips.loco.idle, clips.slots[0].crouch_idle, set.map(|s| s.name), set.map(|s| s.anim_set));
            let drawn = body.posture != Posture::Hidden;
            let idles = idles(&clips);
            let Some(s) = Sitter::new(&model, &game, &idles).filter(|_| drawn) else { continue };
            sat += 1;
            let foot = |side: &str| model.bones.iter().position(|&b| b == bf_viewer::bf::hash::h(&format!("Bip01 {side} Foot"))).unwrap_or(0);
            let uses: Vec<OverlayClip> = ["Sc_w1_use_item", "Sc_w2_use_item"].iter()
                .filter_map(|n| overlay_clip(&model, &game, n, [foot("L"), foot("R")])).collect();
            used += !uses.is_empty() as usize;
            for (seat, own) in [(Seat::Driver, (Fitting::DriverSeat, Fitting::DriverBack)), (Seat::Front, (Fitting::FrontSeat, Fitting::FrontBack))] {
                // (the hull's box and its doors' middle, as play_vehicle_ai.rs has them for the levels' hummers)
                let hips = seat_local(seat, Vec3::new(-1.72, 0.01, -2.88), Vec3::new(1.73, 2.27, 2.97), -0.42).hips;
                let mut worst: HashMap<(Part, Fitting), (f32, Vec3, usize, f32)> = HashMap::new();
                let mut look = |mut pose: Vec<(Quat, Vec3)>, hands: f32, c: usize, time: f32| {
                    s.sit(&model, &Sit { driver: seat == Seat::Driver, hips, hands }, &mut pose);
                    let world = model.world(&pose);
                    let root = hips + s.hips() - s.pelvis(&world);
                    looked += 1;
                    for (part, at) in skin(&model, &world) {
                        for (fitting, space) in &spaces {
                            let depth = space.depth(at + root);
                            if depth > worst.get(&(part, *fitting)).map_or(-NEAR, |w| w.0) {
                                worst.insert((part, *fitting), (depth, at + root, c, time));
                            }
                        }
                    }
                };
                for &c in &idles {
                    let n = ((model.anims[c].duration / STEP).ceil() as usize).clamp(1, MOST);
                    for time in (0..n).map(|k| model.anims[c].duration * k as f32 / n as f32) {
                        look(model.pose(&game, c, time, None, 0.0), 1.0, c, time);
                    }
                }
                for u in &uses {
                    for time in (0..).map(|k| k as f32 * STEP_OF_USE).take_while(|&t| t < u.duration + HANDS_TIME) {
                        let mut pose = model.pose(&game, idles[0], time % model.anims[idles[0]].duration, None, 0.0);
                        if time < u.duration {
                            apply_overlay(&mut pose, &model, &game, u, time, true, false);
                        }
                        let busy = (time / HANDS_TIME).min((u.duration + HANDS_TIME - time) / HANDS_TIME).min(1.0);
                        look(pose, 1.0 - eased(busy), u.clip, time);
                    }
                }
                let mut list: Vec<_> = worst.into_iter().map(|((p, f), w)| (p, f, w)).collect();
                list.sort_by(|a, b| b.2.0.total_cmp(&a.2.0));
                let told = |&(part, f, (d, at, c, time)): &(Part, Fitting, (f32, Vec3, usize, f32))| {
                    format!("{part:?} {} {d:.3} at {at:.2} (clip {c} at {time:.1})", f.name())
                };
                let name = format!("{} in the {} seat", game.type_label(t.key), seat.name());
                println!("{name}, {} idles, {}: {}", idles.len(), s.told(), list.iter().map(told).collect::<Vec<_>>().join("; "));
                bad.extend(list.iter().filter(|(part, f, w)| w.0 > may(*part, *f, own, s.robed())).map(|w| format!("{name}: {}", told(w))));
            }
        }
        println!("{sat} bodies, {used} of them with a medkit's use, {looked} poses looked at");
        assert!(sat >= 26 && used >= 4, "{sat} {used}");
        assert!(bad.is_empty(), "{:#?}", bad);
    }
}
