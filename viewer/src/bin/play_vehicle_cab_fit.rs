//! Vehicles (#984, #985, under the vehicles epic #552): how those on a vehicle's chairs fit its interior, for its log. Whoever sits in the
//! hummer's cab has to be clear of the dashboard, the wheel, the doors, the seats, the roof and the windows, and a chopper's pilot of what
//! is round him in the cockpit, and pictures alone don't show a hand 2 cm into a door. With BF_CAB_LOG=1 each one's skin, posed as it is
//! drawn, is held against what the interior's parts take up (play_interior_build.rs `Space`), and what of it comes nearest to each part, or
//! deepest into it, is printed every `EVERY` s.
//!
//! A line: `cab fit t 4.00 Brutus in the driver's seat: head the roof -0.043, ...; hands ...`: for each part of the body (`Part`) the
//! parts of the interior it is in or within `NEAR` of, by how far (m, over 0 into it, under 0 short of it), the worst since the last line.
//! What is always there: the cushion the body sits in, the feet on the floor, the driver's hands on the wheel's rim and the pilot's round
//! his sticks, and the backs of the heavier bodies in the padding of their seat's.
//!
//! **Where it runs**: a system of its own in the cab's schedule (`vehicle_cab::CabUpdate`), and one in the cockpit's
//! (`cockpit::CockpitUpdate`), each added only with the hook, so a run without it has none of it.

use std::hash::Hash;

use bf_viewer::bf::hash::h;

use super::cockpit::Cockpits;
use super::cockpit_design as cockpit;
use super::interior_build::Space;
use super::vehicle_cab::{Cabs, CabUpdate};
use super::vehicle_cab_design::Fitting;
use super::vehicle_riders::{self, Seat};
use super::vehicles::VehicleControl;
use super::*;

/// How often a line is printed (s of the character's own clock), and how near (m) a part of the interior is worth naming.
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
    Tail,
    Trunk,
}

/// The Biped's bones by the part they move; a bone of none of these names (a coat's, a robe's) goes with the first one over it that has one.
/// Of all who are drawn in a seat the hunter lord alone has a tail (the hounds have one too).
const BONES: [(Part, &[&str]); 7] = [
    (Part::Head, &["Bip01 Head", "Bip01 Neck"]),
    (Part::Hands, &["Bip01 L Hand", "Bip01 R Hand"]),
    (Part::Arms, &["Bip01 L Clavicle", "Bip01 R Clavicle", "Bip01 L UpperArm", "Bip01 R UpperArm", "Bip01 L Forearm", "Bip01 R Forearm"]),
    (Part::Legs, &["Bip01 L Thigh", "Bip01 R Thigh", "Bip01 L Calf", "Bip01 R Calf"]),
    (Part::Feet, &["Bip01 L Foot", "Bip01 R Foot", "Bip01 L HorseLink", "Bip01 R HorseLink"]),
    (Part::Tail, &["Bip01 Tail"]),
    (Part::Trunk, &["Bip01", "Bip01 Pelvis", "Bip01 Spine", "Bip01 Spine1", "Bip01 Spine2", "Bip01 Spine3"]),
];

/// The cab's system, in its schedule, with the hook alone (play_vehicle_cab.rs `plugin`).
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

/// What the log has of an interior's sitters, whose parts are `F`s: how deep each part of a body has been in each of them since its last
/// line, and where (its vehicle's frame); and when that line was.
pub(super) struct Told<F> {
    worst: HashMap<(Sitting, Part, F), (f32, Vec3)>,
    at: HashMap<Sitting, f32>,
}

impl<F> Default for Told<F> {
    fn default() -> Told<F> {
        Told { worst: HashMap::new(), at: HashMap::new() }
    }
}

impl<F: Copy + Eq + Hash> Told<F> {
    /// `p` in its `seat`, as it is drawn there, held against what the interior's parts take up (`spaces`, each part by its `name`) in its
    /// vehicle's frame, which `into` leads to; and its line, when it's due.
    fn hold(&mut self, p: &Player, seat: Seat, into: Mat4, spaces: &[(F, Space)], name: fn(F) -> &'static str) {
        let (Some(root), Some(l)) = (vehicle_seated::drawn(p), p.loaded.as_ref()) else { return };
        let who = (p.who(), l.kind);
        for (part, at) in skin(&l.model, &p.last_world) {
            let at = into.transform_point3(root.transform_point3(at));
            for (fitting, space) in spaces {
                let depth = space.depth(at);
                if depth > -NEAR {
                    let w = self.worst.entry((who, part, *fitting)).or_insert((depth, at));
                    if depth > w.0 {
                        *w = (depth, at);
                    }
                }
            }
        }
        let since = self.at.entry(who).or_insert(p.sim_time);
        if p.sim_time - *since < EVERY {
            return;
        }
        *since = p.sim_time;
        let mut mine: Vec<(Part, F, f32, Vec3)> = self.worst.iter().filter(|(k, _)| k.0 == who).map(|(k, &(d, at))| (k.1, k.2, d, at)).collect();
        self.worst.retain(|k, _| k.0 != who);
        mine.sort_by(|a, b| a.0.cmp(&b.0).then(b.2.total_cmp(&a.2)));
        let list: Vec<String> = mine.iter().map(|&(part, f, d, at)| format!("{part:?} {} {d:.3} at {at:.2}", name(f))).collect();
        println!("cab fit t {:.2} {} in the {} seat: {}", p.sim_time, unit_name(p), seat.name(), list.join("; "));
    }
}

/// The cab's two, held against its parts (see the module notes).
fn measure(ctl: Res<VehicleControl>, cabs: Res<Cabs>, player: Res<Player>, squad: Res<Squad>, mut told: Local<Told<Fitting>>) {
    let Some(v) = ctl.riding() else { return };
    let into = v.place().inverse();
    for p in std::iter::once(&*player).chain(squad.0.iter()) {
        if let Some(seat) = vehicle_riders::in_seat(p).filter(|s| matches!(s, Seat::Driver | Seat::Front)) {
            told.hold(p, seat, into, cabs.spaces(), Fitting::name);
        }
    }
}

/// The chopper's pilot, held against the cockpit's parts: in its schedule, with the hook alone (play_cockpit.rs `plugin`).
pub(super) fn measure_pilot(ctl: Res<VehicleControl>, cockpits: Res<Cockpits>, player: Res<Player>, squad: Res<Squad>,
                            mut told: Local<Told<cockpit::Fitting>>) {
    let Some(v) = ctl.piloted() else { return };
    let into = v.place().inverse();
    for p in std::iter::once(&*player).chain(squad.0.iter()).filter(|p| vehicle_riders::in_seat(p) == Some(Seat::Pilot)) {
        told.hold(p, Seat::Pilot, into, cockpits.spaces(), cockpit::Fitting::name);
    }
}

#[cfg(test)]
mod tests {
    use super::super::cockpit::{CANOPY, HULL};
    use super::super::cockpit_hull::Hull;
    use super::super::vehicle_ai::seat_local;
    use super::super::vehicle_cab_design::{build, WANTS};
    use super::super::vehicle_cab_pose::{idles, Chair, Sit, Sitter};
    use super::super::vehicle_seated::{eased, Body, HANDS_TIME};
    use super::*;
    use bf_viewer::bf::props::Props;
    use bf_viewer::bf::weapon::mesh_geosets;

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

    /// A body that can sit on a chair, as the tests hold it against one: its type's name, its model, its idles, its uses of a medkit, and its
    /// measures.
    struct Subject {
        name: String,
        model: Character,
        idles: Vec<usize>,
        uses: Vec<OverlayClip>,
        sitter: Sitter,
    }

    /// The game's data with every character type in it, and where it is (BF_DATA_DIR, else ../Brute Force/data).
    fn everyone() -> (Game, std::path::PathBuf) {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let mut game = Game::load(&dir).expect("the game's data");
        game.load_level(&dir, "sdm_e34").expect("sdm_e34");
        for level in LEVELS {
            game.load_level_data(&dir, level).unwrap_or_else(|e| panic!("{level}: {e}"));
        }
        for (archive, r) in game.load_type_assets(&dir, &ARCHIVES, "en", |_| true) {
            r.unwrap_or_else(|e| panic!("{archive}: {e}"));
        }
        (game, dir)
    }

    /// Every body of `game` that is drawn on the chair of `seat`, given to `hold`: each model and motion set once, with the clips of the first
    /// of its types. How many there were, and how many of them with a medkit's use.
    fn each(game: &Game, seat: Seat, mut hold: impl FnMut(&Subject)) -> (usize, usize) {
        let mut types: Vec<_> = game.character_types.values().collect();
        types.sort_by_key(|t| (t.archive != "common", t.key));
        let (mut seen, mut sat, mut used) = (std::collections::HashSet::new(), 0, 0);
        for t in types.into_iter().filter(|t| seen.insert((t.mesh, t.motion_set))) {
            let Ok(model) = Character::load_type(game, t, 0) else { continue };
            let mut clips = pick_clips(&model, game);
            enemies::table_clips(&mut clips, &model, &enemies::motions(&model, game, t), game, t);
            let set = game.motion_sets.get(&t.motion_set);
            let body = Body::new(&model, game, clips.loco.idle, clips.slots[0].crouch_idle, set.map(|s| s.name), set.map(|s| s.anim_set));
            let idles = idles(&clips);
            let Some(sitter) = Sitter::new(&model, game, &idles).filter(|_| body.drawn_in(seat)) else { continue };
            let foot = |side: &str| model.bones.iter().position(|&b| b == bf_viewer::bf::hash::h(&format!("Bip01 {side} Foot"))).unwrap_or(0);
            let uses: Vec<OverlayClip> = ["Sc_w1_use_item", "Sc_w2_use_item"].iter()
                .filter_map(|n| overlay_clip(&model, game, n, [foot("L"), foot("R")])).collect();
            sat += 1;
            used += !uses.is_empty() as usize;
            hold(&Subject { name: game.type_label(t.key), model, idles, uses, sitter });
        }
        (sat, used)
    }

    /// `body` in `seat`, its hips at `hips`, through its idles (play_vehicle_cab_pose.rs `idles`; one is looked at every `STEP` s, a long one
    /// `MOST` times, so not what is between two looks) and with `uses` its medkit's (over the first idle, the hands on their way to it and
    /// back as `hands_step` has them), held against `spaces`: its nearest misses printed, and those that are further into a part than `may`
    /// has it given back, with how many poses were looked at.
    #[allow(clippy::too_many_arguments)]
    fn held<F: Copy + Eq + Hash>(game: &Game, body: &Subject, seat: Seat, hips: Vec3, uses: bool, spaces: &[(F, Space)], name: fn(F) -> &'static str,
                                 may: impl Fn(Part, F) -> f32) -> (usize, Vec<String>) {
        let (model, s, idles) = (&body.model, &body.sitter, &body.idles);
        let chair = Chair::of(seat).expect("a chair");
        let mut looked = 0;
        let mut worst: HashMap<(Part, F), (f32, Vec3, usize, f32)> = HashMap::new();
        let mut look = |mut pose: Vec<(Quat, Vec3)>, hands: f32, c: usize, time: f32| {
            s.sit(model, &Sit { chair, hips, hands }, &mut pose);
            let world = model.world(&pose);
            let root = hips + s.hips(&chair) - s.pelvis(&world);
            looked += 1;
            for (part, at) in skin(model, &world) {
                for (fitting, space) in spaces {
                    let depth = space.depth(at + root);
                    if depth > worst.get(&(part, *fitting)).map_or(-NEAR, |w| w.0) {
                        worst.insert((part, *fitting), (depth, at + root, c, time));
                    }
                }
            }
        };
        for &c in idles {
            let n = ((model.anims[c].duration / STEP).ceil() as usize).clamp(1, MOST);
            for time in (0..n).map(|k| model.anims[c].duration * k as f32 / n as f32) {
                look(model.pose(game, c, time, None, 0.0), 1.0, c, time);
            }
        }
        for u in body.uses.iter().filter(|_| uses) {
            for time in (0..).map(|k| k as f32 * STEP_OF_USE).take_while(|&t| t < u.duration + HANDS_TIME) {
                let mut pose = model.pose(game, idles[0], time % model.anims[idles[0]].duration, None, 0.0);
                if time < u.duration {
                    apply_overlay(&mut pose, model, game, u, time, true, false);
                }
                let busy = (time / HANDS_TIME).min((u.duration + HANDS_TIME - time) / HANDS_TIME).min(1.0);
                look(pose, 1.0 - eased(busy), u.clip, time);
            }
        }
        let mut list: Vec<_> = worst.into_iter().map(|((p, f), w)| (p, f, w)).collect();
        list.sort_by(|a, b| b.2.0.total_cmp(&a.2.0));
        let told = |&(part, f, (d, at, c, time)): &(Part, F, (f32, Vec3, usize, f32))| format!("{part:?} {} {d:.3} at {at:.2} (clip {c} at {time:.1})", name(f));
        let who = format!("{} in the {} seat", body.name, seat.name());
        println!("{who}, {} idles, {}: {}", idles.len(), s.told(&chair), list.iter().map(told).collect::<Vec<_>>().join("; "));
        (looked, list.iter().filter(|(part, f, w)| w.0 > may(*part, *f)).map(|w| format!("{who}: {}", told(w))).collect())
    }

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

    /// **Every body that can sit in the cab**, in both seats, through its idles and a medkit's use where it has the clip (`each`, `held`):
    /// no head, hand, arm, knee, leg or foot in anything the cab takes up (but as `may` says). Ignored: it needs the game's data; run it with
    /// `cargo test --bin bf_play -- --ignored every_body_clears_the_cab --nocapture` (a minute and a half), which prints each one's nearest
    /// misses.
    #[test]
    #[ignore = "needs the game's data"]
    fn every_body_clears_the_cab() {
        let (game, dir) = everyone();
        let spaces = build(&Props::read(&game, &dir, &WANTS)).spaces;
        let (mut looked, mut bad) = (0, vec![]);
        let (sat, used) = each(&game, Seat::Driver, |body| {
            for (seat, own) in [(Seat::Driver, (Fitting::DriverSeat, Fitting::DriverBack)), (Seat::Front, (Fitting::FrontSeat, Fitting::FrontBack))] {
                // (the hull's box and its doors' middle, as play_vehicle_ai.rs has them for the levels' hummers)
                let hips = seat_local(seat, Vec3::new(-1.72, 0.01, -2.88), Vec3::new(1.73, 2.27, 2.97), -0.42).hips;
                let (n, over) = held(&game, body, seat, hips, true, &spaces, Fitting::name, |p, f| may(p, f, own, body.sitter.robed()));
                looked += n;
                bad.extend(over);
            }
        });
        println!("{sat} bodies, {used} of them with a medkit's use, {looked} poses looked at");
        assert!(sat >= 26 && used >= 4, "{sat} {used}");
        assert!(bad.is_empty(), "{:#?}", bad);
    }

    /// How deep (m) `part` of a pilot may be in `fitting` of the cockpit: as `may` has the cab's, in the one chair. More than there: a thigh in
    /// the cushion, whose front edge is higher over the floor than the hummer's (the heavy ones' slope down through it, up to 3 cm out under
    /// it: it is 0.075 thick); and a cape in the back (the Seer Priest's). His hands may be anywhere in the sticks, half a grip's thickness
    /// (`GRIP_SIZE`): they are round them (`the_pilot_holds_his_sticks`). The hunter lord (`lord`) may be in more (`LORDS`).
    fn may_the_pilots(part: Part, fitting: cockpit::Fitting, robed: bool, lord: bool) -> f32 {
        use cockpit::Fitting::*;
        if let Some(own) = LORDS.iter().find(|l| lord && (l.0, l.1) == (part, fitting)) {
            return own.2;
        }
        match (part, fitting) {
            (Part::Trunk, Seat) => if robed { 0.35 } else { 0.11 },
            (Part::Legs, Seat) => if robed { 0.14 } else { 0.11 },
            (Part::Trunk, SeatBack) => if robed { 0.1 } else { 0.05 },
            (Part::Hands, Sticks) => 0.023,
            (Part::Feet, Floor) => 0.002,
            _ => 0.0,
        }
    }

    /// What the hunter lord alone may be in, and how far (m): his tail, which the pose lays ahead of him and his idles swing, in most of what is
    /// round him and out through the canopy; and the plates of his back in the seat's. He is drawn at the sticks all the same: **the product
    /// owner's decision** (#985, 2026-12-25; play_vehicle_seated.rs `PILOT_SETS`). The numbers are what he is in now, a little over: more of it
    /// is a change to look at.
    const LORDS: [(Part, cockpit::Fitting, f32); 11] = {
        use cockpit::Fitting::*;
        [(Part::Tail, Canopy, 1.05), (Part::Tail, Walls, 0.9), (Part::Tail, Floor, 0.6), (Part::Tail, Seat, 0.45), (Part::Tail, SeatBack, 0.4),
         (Part::Tail, Dashboard, 0.22), (Part::Tail, RightConsole, 0.2), (Part::Tail, LeftConsole, 0.06), (Part::Tail, Frames, 0.03),
         (Part::Tail, Sticks, 0.03), (Part::Trunk, SeatBack, 0.27)]
    };

    /// **Every body that can sit at the chopper's sticks**, through its idles (`each`, `held`; a pilot uses no medkit): no head, hand, arm,
    /// knee, leg or foot in anything the cockpit takes up (but as `may_the_pilots` says). Ignored: it needs the game's data; run it with
    /// `cargo test --bin bf_play -- --ignored every_body_clears_the_cockpit --nocapture`, which prints each one's nearest misses.
    #[test]
    #[ignore = "needs the game's data"]
    fn every_body_clears_the_cockpit() {
        let (game, dir) = everyone();
        let mut level = game.scenery_base();
        level.load_scenery(&dir, "e10").expect("a level with a chopper");
        let hull = Hull::new(&mesh_geosets(&level, HULL).expect("the chopper's mesh"), CANOPY);
        let spaces = cockpit::build(&Props::read(&game, &dir, &cockpit::WANTS), &hull).inside.spaces;
        let (mut looked, mut lords, mut bad) = (0, 0, vec![]);
        let (sat, _) = each(&game, Seat::Pilot, |body| {
            // (the one body with a tail)
            let lord = parts(&body.model).contains(&Part::Tail);
            let may = |p, f| may_the_pilots(p, f, body.sitter.robed(), lord);
            let (n, over) = held(&game, body, Seat::Pilot, cockpit::HIPS, false, &spaces, cockpit::Fitting::name, may);
            looked += n;
            lords += lord as usize;
            bad.extend(over);
        });
        println!("{sat} bodies, {lords} of them the hunter lord's, {looked} poses looked at");
        assert!(sat >= 28 && lords > 0, "{sat} {lords}");
        assert!(bad.is_empty(), "{:#?}", bad);
    }

    /// How much of a 16:9 picture seen from `eye` turned `turn` (play.rs `FOV_Y`, the near plane play_first_person.rs `NEAR`) has any of the
    /// triangles `tris` in it (0 to 1), and how high up it the highest of them is (0 its bottom, 1 its top): looked at in 160 by 90 cells.
    fn covered(tris: &[[Vec3; 3]], eye: Vec3, turn: Quat) -> (f32, f32) {
        const CELLS: (usize, usize) = (160, 90);
        let (into, tall, near) = (turn.inverse(), (FOV_Y * 0.5).tan(), first_person::NEAR);
        let mut on = vec![false; CELLS.0 * CELLS.1];
        for t in tris {
            let v = t.map(|p| into * (p - eye));
            // (what is ahead of the near plane, on the picture: its cells across and up from the bottom left)
            let mut ring: Vec<Vec2> = vec![];
            for i in 0..3 {
                let (a, b) = (v[i], v[(i + 1) % 3]);
                let shown = |p: Vec3| Vec2::new((p.x / -p.z / (tall * 16.0 / 9.0) * 0.5 + 0.5) * CELLS.0 as f32, (p.y / -p.z / tall * 0.5 + 0.5) * CELLS.1 as f32);
                if a.z <= -near {
                    ring.push(shown(a));
                }
                if (a.z <= -near) != (b.z <= -near) {
                    ring.push(shown(a.lerp(b, (-near - a.z) / (b.z - a.z))));
                }
            }
            let Some(lo) = ring.iter().copied().reduce(Vec2::min) else { continue };
            let hi = ring.iter().copied().fold(lo, Vec2::max);
            let cells = |lo: f32, hi: f32, n: usize| (lo.floor().max(0.0) as usize)..(hi.ceil().clamp(0.0, n as f32) as usize);
            for y in cells(lo.y, hi.y, CELLS.1) {
                for x in cells(lo.x, hi.x, CELLS.0) {
                    let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let side = |i: usize| (ring[(i + 1) % ring.len()] - ring[i]).perp_dot(c - ring[i]);
                    if (0..ring.len()).all(|i| side(i) >= 0.0) || (0..ring.len()).all(|i| side(i) <= 0.0) {
                        on[y * CELLS.0 + x] = true;
                    }
                }
            }
        }
        let top = (0..on.len()).rev().find(|&i| on[i]).map_or(0.0, |i| (i / CELLS.0 + 1) as f32 / CELLS.1 as f32);
        (on.iter().filter(|c| **c).count() as f32 / on.len() as f32, top)
    }

    /// **What every body sees of itself, and how much room its eyes have** (#1002), on the hummer's two chairs and at the chopper's sticks,
    /// with its head cut out as the view cuts it: looking ahead, down over the dashboard, and to either side. The eyes are clear of all the
    /// interior takes up whichever way they look, by more than the near plane's corners are off (0.05 m at 21:9), and the body never fills
    /// the picture ahead. Ignored: it needs the game's data; run it with `cargo test --bin bf_play -- --ignored
    /// every_body_sees_out_of_its_seat --nocapture`, which prints each one's eyes and shares.
    #[test]
    #[ignore = "needs the game's data"]
    fn every_body_sees_out_of_its_seat() {
        let (game, dir) = everyone();
        let cab: Vec<Space> = build(&Props::read(&game, &dir, &WANTS)).spaces.into_iter().map(|(_, s)| s).collect();
        let mut level = game.scenery_base();
        level.load_scenery(&dir, "e10").expect("a level with a chopper");
        let hull = Hull::new(&mesh_geosets(&level, HULL).expect("the chopper's mesh"), CANOPY);
        let cockpit: Vec<Space> = cockpit::build(&Props::read(&game, &dir, &cockpit::WANTS), &hull).inside.spaces.into_iter().map(|(_, s)| s).collect();
        let looks = [("ahead", 0.0, 0.0), ("down", 0.0, -0.4), ("lap", 0.0, -1.1), ("left", 1.2, 0.0), ("right", -1.2, 0.0), ("left 100", 1.75, 0.0), ("right 100", -1.75, 0.0)];
        let mut bad = vec![];
        for (seat, spaces) in [(Seat::Driver, &cab), (Seat::Front, &cab), (Seat::Pilot, &cockpit)] {
            let hips = seat_local(seat, Vec3::new(-1.72, 0.01, -2.88), Vec3::new(1.73, 2.27, 2.97), -0.42).hips;
            let chair = Chair::of(seat).expect("a chair");
            let (sat, _) = each(&game, seat, |body| {
                let (model, s) = (&body.model, &body.sitter);
                let own = hips + s.hips(&chair) + s.eyes();
                let eye = |turn: f32| super::super::vehicle_eyes::placed((hips + s.hips(&chair), s.eyes()), seat, None, 0.0, turn);
                let room = (-32..=32).map(|k| eye(k as f32 * 0.1)).flat_map(|at| spaces.iter().map(move |s| -s.depth(at))).fold(f32::MAX, f32::min);
                let mut seen = looks.map(|_| (0.0f32, 0.0f32));
                for &c in &body.idles {
                    for k in 0..3 {
                        let mut pose = model.pose(&game, c, model.anims[c].duration * k as f32 / 3.0, None, 0.0);
                        s.sit(model, &Sit { chair, hips, hands: 1.0 }, &mut pose);
                        let world = model.world(&pose);
                        let root = hips + s.hips(&chair) - s.pelvis(&world);
                        let tris = first_person::beheaded(model, &world).into_iter().map(|t| t.map(|p| p + root)).collect::<Vec<_>>();
                        for (seen, (_, yaw, pitch)) in seen.iter_mut().zip(looks) {
                            let (share, top) = covered(&tris, eye(yaw), Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0));
                            *seen = (seen.0.max(share), seen.1.max(top));
                        }
                    }
                }
                let shares: Vec<String> = looks.iter().zip(seen).filter(|(_, s)| s.0 > 0.0).map(|((name, ..), (share, top))| format!("{name} {:.1}% to {top:.2}", share * 100.0)).collect();
                println!("{} in the {} seat: its eyes {own:.3}, moved to {:.3}, {room:.3} m clear; {}", body.name, seat.name(), eye(0.0), shares.join(", "));
                if room < 0.06 || seen[0].0 > 0.12 {
                    bad.push(format!("{} in the {} seat: {room:.3} m clear, {:.1}% of the picture", body.name, seat.name(), seen[0].0 * 100.0));
                }
            });
            assert!(sat >= 26, "{sat}");
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
