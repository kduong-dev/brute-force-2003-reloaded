//! Placed objects that move as the game runs (#553, the first of the vehicles' tickets, #552): a
//! moved object's model, its collision, its level blocker and the faces shots meet go together,
//! and a character standing on it is carried along.
//!
//! The game's world moves no type-2 game object (the hummer's class) by itself: FUN_001590a0 keeps
//! object types 2, 0x1a (OT_PLATFORM) and 0x1f off the world's list of moving objects
//! (viewer/docs/code-map/other.md); a level's mover-trigger sets its object's place or turn itself
//! (FUN_00205350, #747: m02's bridges are type 2, objecttypes-m02_a.xml h_012509b5). Its queries
//! meet every collidable object where it is that frame (the follow camera's wedge,
//! todo/126-follow-camera/answers.md Q8), so what is wanted is "solid where it is drawn", every
//! frame. The arena keeps a moving object's triangles beside its static
//! index and moves them (`Arena::movable`, `Arena::move_object`; viewer/docs/maps/moving-objects.md);
//! `move_placed` moves the object's model (its placed root, `Placed`) and its scenery record
//! (play_scenery.rs `Scenery::moved`: where its hits, blasts and break are measured from) with
//! them; play.rs's ground loop carries whoever stands on it by the game's platform rule
//! (`Arena::carry`, FUN_0011caa0).
//!
//! The levels' mover-triggers move theirs (play_mover_triggers.rs `put_movers`, #747: m02's bridges,
//! m04_a's, m07_c's and m14's pieces), the test hook moves one (BF_TEST_MOVE_OBJECT, `SlideHook`),
//! and the driven hummer (play_driving.rs, #555) moves itself. Test hooks: BF_TEST_MOVE_OBJECT
//! slides one; BF_MOVING_LOG logs each of its moves and what moving its collision cost (a
//! mover-trigger's too); BF_FRAME_TIME_LOG logs each frame's time (#553's
//! frame-time check, with and without a move). Each system is added only when its hook is set, so
//! a run without them keeps the schedule it had (#240).

use std::time::Instant;

use super::*;
use bf_viewer::level_scene::Placed;

/// BF_TEST_MOVE_OBJECT=<object>,<s>,<x>,<z>[,<yaw>[,<start>]] (#553), read: placed object
/// `object` slid from where the level puts it to (x, z) over `seconds`, its height kept, turned
/// `yaw` degrees about the vertical on the way (counter-clockwise seen from above, 0 by default),
/// from `start` seconds into the map (the characters' clock, `Player::sim_time`; 0 by default).
/// `object` is a placement's name (what the level calls it: `fv_hummer_0`, hashed, or `h_` and
/// eight hex digits) or else a type's (the first placed object of that type). The test's own:
/// nothing in the game slides an object so (the mover-triggers that run move theirs straight up or
/// down, module notes).
#[derive(Clone, Debug, PartialEq)]
struct SlideHook {
    object: u32,
    seconds: f32,
    to: Vec2,
    yaw: f32,
    start: f32,
}

impl SlideHook {
    /// The hook from the environment; None when it isn't set or doesn't read (said).
    fn from_env() -> Option<SlideHook> {
        let v = std::env::var("BF_TEST_MOVE_OBJECT").ok()?;
        let hook = SlideHook::parse(&v);
        if hook.is_none() {
            eprintln!("BF_TEST_MOVE_OBJECT={v:?}: wants <object>,<seconds>,<x>,<z>[,<yaw>[,<start>]]: nothing moved");
        }
        hook
    }

    /// `from_env` on a value (the hook's text, so a test can read it without the environment).
    fn parse(v: &str) -> Option<SlideHook> {
        let parts: Vec<&str> = v.split(',').map(str::trim).collect();
        let name = *parts.first()?;
        let object = match name.strip_prefix("h_") {
            Some(x) => u32::from_str_radix(x, 16).ok()?,
            None if !name.is_empty() => bf_viewer::bf::hash::h(name),
            None => return None,
        };
        let num = |i: usize| parts.get(i).map(|x| x.parse::<f32>().ok().filter(|f| f.is_finite()));
        let (Some(Some(seconds)), Some(Some(x)), Some(Some(z))) = (num(1), num(2), num(3)) else { return None };
        let yaw = match num(4) { None => 0.0, Some(y) => y? };
        let start = match num(5) { None => 0.0, Some(s) => s? };
        (seconds >= 0.0 && parts.len() <= 6).then_some(SlideHook { object, seconds, to: Vec2::new(x, z), yaw, start })
    }

    /// Where the object is `k` of the way through the slide (0 to 1) from `from`, its placement.
    fn place(&self, from: Transform, k: f32) -> Transform {
        let to = Vec3::new(self.to.x, from.translation.y, self.to.y);
        Transform { translation: from.translation.lerp(to, k), rotation: Quat::from_rotation_y(self.yaw.to_radians() * k) * from.rotation, scale: from.scale }
    }

    /// How far through the slide (0 to 1) it is at `now` (`Player::sim_time`).
    fn progress(&self, now: f32) -> f32 {
        if self.seconds > 0.0 {
            ((now - self.start) / self.seconds).clamp(0.0, 1.0)
        } else if now >= self.start {
            1.0
        } else {
            0.0
        }
    }
}

/// The object BF_TEST_MOVE_OBJECT slides, once found on the map.
#[derive(Clone, Copy)]
struct Sliding {
    /// its index in `Level::objects` (the arena's `Tri::object`)
    object: u32,
    /// its placement in the level, where the slide starts
    from: Transform,
    /// its drawn model's root (`Placed`), if it has one
    root: Option<Entity>,
    /// whether its collision moves (`Arena::movable`: not for one with none; a liquid's volume does,
    /// #625)
    solid: bool,
}

/// The hook's state on the current map (`slide`).
#[derive(Resource)]
struct Slide {
    hook: SlideHook,
    /// the object, once found (`Sliding`)
    sliding: Option<Sliding>,
    /// nothing more to do on this map: the hook names nothing here, or its object has broken (it
    /// stays where it broke, `Arena::move_object`); said once
    done: bool,
    /// how far through the slide the last move put it (0 to 1): a frame that changes nothing
    /// moves nothing
    last: f32,
    /// what each move of its collision cost (µs, `Arena::move_object`), for the log's summary
    costs: Vec<f32>,
}

impl Slide {
    /// The hook's state as a map starts: nothing found yet.
    fn new(hook: SlideHook) -> Slide {
        Slide { hook, sliding: None, done: false, last: 0.0, costs: vec![] }
    }
}

/// BF_FRAME_TIME_LOG=1 (#553): each frame's time, printed as `frame <n>: main <ms> ms, whole <ms>
/// ms` while playing: the main schedules' (from `First`'s start to `Last`'s end: the game's
/// systems, the arena queries among them) and the whole frame's (from one frame's `First` to the
/// next's: drawing and a capture's PNG too). For comparing runs with and without a moving object
/// (same hooks otherwise): BF_CAPTURE's fixed step makes both do the same work.
#[derive(Resource, Default)]
struct FrameClock {
    began: Option<Instant>,
    frame: u32,
    whole: Option<f32>,
}

pub fn plugin(app: &mut App) {
    if let Some(hook) = SlideHook::from_env() {
        app.insert_resource(Slide::new(hook.clone()))
            .add_systems(OnEnter(AppState::Playing), (move |mut commands: Commands| commands.insert_resource(Slide::new(hook.clone()))).after(setup))
            // (before the characters step: they meet it where it is this frame and are carried by
            // this frame's move, `Arena::carry`, as the game's character update finds its platform
            // moved; after the doors, which set the arena's other moving parts)
            .add_systems(Update, slide.after(doors).before(update_player).run_if(in_state(AppState::Playing)));
    }
    if std::env::var("BF_FRAME_TIME_LOG").is_ok() {
        app.init_resource::<FrameClock>()
            .add_systems(First, frame_began)
            .add_systems(Last, frame_ended);
    }
}

/// Moves placed object `object` (its index in `Level::objects`) to `place`: its collision, when
/// it has some (`Arena::move_object`, made movable by `Arena::movable`), its model (`root`, its
/// placed root's Transform: its parts hang under it) and, for one with hit points, its scenery
/// record (`Scenery::moved`). What moving the collision took (µs), for the log. The driven hummer
/// is put where it has driven to by it too (play_driving.rs `drive`, #555), and a mover-trigger's
/// object where its update puts it (play_mover_triggers.rs `put_movers`, #747).
pub(super) fn move_placed(arena: &world::Arena, object: u32, place: Transform, root: Option<Entity>, transforms: &mut Query<&mut Transform>,
               scenery: &mut super::scenery::Scenery) -> f32 {
    let began = Instant::now();
    arena.move_object(object, place.compute_matrix());
    let cost = began.elapsed().as_secs_f32() * 1e6;
    if let Some(mut tr) = root.and_then(|e| transforms.get_mut(e).ok()) {
        *tr = place;
    }
    if let Some(b) = arena.breakable(object as usize) {
        scenery.moved(b, place);
    }
    cost
}

/// BF_TEST_MOVE_OBJECT's slide (`SlideHook`), a step each frame: the object found on the map and
/// made movable once the scenery has its models (`Scenery::is_ready`: it finds a breakable's model
/// by where it stands, so the object waits there until then), then put where the slide has it
/// now (`move_placed`). Once it has broken it stays where it broke, its model and scenery record
/// with what it leaves behind (`Arena::move_object`), where its remains and debris are made
/// (play_scenery.rs `break_scenery`, from its record). BF_MOVING_LOG prints each move with its
/// cost, and a summary at the end.
fn slide(mut slide: ResMut<Slide>, player: Res<Player>, map: Res<MapLevel>, placed: Query<(Entity, &Placed)>,
         mut transforms: Query<&mut Transform>, mut scenery: ResMut<super::scenery::Scenery>) {
    if slide.done || !scenery.is_ready() {
        return;
    }
    let (Some(level), Some(arena)) = (map.0.as_ref(), world::arena()) else { return };
    let log = std::env::var("BF_MOVING_LOG").is_ok();
    // (an arena put in since without it, a new map's: found again)
    if slide.sliding.is_some_and(|s| s.solid && arena.moving_place(s.object).is_none()) {
        let hook = slide.hook.clone();
        *slide = Slide::new(hook);
    }
    if slide.sliding.is_none() {
        let name = slide.hook.object;
        let Some(i) = level.objects.iter().position(|o| o.name == name).or_else(|| level.objects.iter().position(|o| o.kind == name)) else {
            eprintln!("BF_TEST_MOVE_OBJECT: no placed object named h_{name:08x} or of that type on this map: nothing moved");
            slide.done = true;
            return;
        };
        let o = &level.objects[i];
        let from = Transform::from_matrix(o.transform);
        let movable = arena.movable(i as u32, o.transform);
        let root = placed.iter().filter(|(_, p)| p.kind == o.kind)
            .find(|(e, _)| transforms.get(*e).is_ok_and(|t| t.translation.distance(from.translation) < 0.01)).map(|(e, _)| e);
        if log || movable.is_err() {
            let why = match movable {
                Ok(()) => "",
                Err(world::Unmovable::NoCollision) => ": it has no collision, only its model moves",
            };
            println!("BF_TEST_MOVE_OBJECT: object {i} (h_{:08x}, type h_{:08x}) at {:.2}{why}{}", o.name, o.kind, from.translation,
                     if root.is_none() { ", no model" } else { "" });
        }
        slide.sliding = Some(Sliding { object: i as u32, from, root, solid: movable.is_ok() });
    }
    let Some(s) = slide.sliding else { return };
    if arena.breakable(s.object as usize).is_some_and(|b| arena.is_broken(b)) {
        if log {
            println!("t {:.3}: object {} has broken: it stays where it broke", player.sim_time, s.object);
            summary(&slide, s.object);
        }
        slide.done = true;
        return;
    }
    let k = slide.hook.progress(player.sim_time);
    if k == slide.last {
        return;
    }
    slide.last = k;
    let place = slide.hook.place(s.from, k);
    let cost = move_placed(&arena, s.object, place, s.root, &mut transforms, &mut scenery);
    slide.costs.push(cost);
    if log {
        println!("t {:.3}: object {} at {:.3}, turned {:.1} deg: its collision moved in {cost:.1} us", player.sim_time, s.object, place.translation,
                 slide.hook.yaw * k);
        if k >= 1.0 {
            summary(&slide, s.object);
        }
    }
}

/// BF_MOVING_LOG's summary of a slide (`Slide::costs`): how many moves, and what moving the
/// collision took on average and at most.
fn summary(slide: &Slide, object: u32) {
    let n = slide.costs.len().max(1) as f32;
    let (mean, most) = (slide.costs.iter().sum::<f32>() / n, slide.costs.iter().copied().fold(0.0, f32::max));
    println!("object {object}: {} moves, its collision's move {mean:.1} us on average, {most:.1} us at most", slide.costs.len());
}

/// BF_FRAME_TIME_LOG: a frame starts (`FrameClock`); the whole of the last one is measured here.
fn frame_began(mut clock: ResMut<FrameClock>) {
    let now = Instant::now();
    clock.whole = clock.began.map(|b| (now - b).as_secs_f32() * 1e3);
    clock.began = Some(now);
}

/// BF_FRAME_TIME_LOG: a frame's main schedules end (`FrameClock`); its line is printed while
/// playing.
fn frame_ended(mut clock: ResMut<FrameClock>, state: Option<Res<State<AppState>>>) {
    let Some(began) = clock.began else { return };
    if !state.is_some_and(|s| *s.get() == AppState::Playing) {
        return;
    }
    clock.frame += 1;
    let main = began.elapsed().as_secs_f32() * 1e3;
    println!("frame {}: main {main:.3} ms, whole {} ms", clock.frame, clock.whole.map_or("-".to_string(), |w| format!("{w:.3}")));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hook reads a name, a hashed name or a type, the slide's time and end, and the optional
    /// turn and start; a value that doesn't read is None.
    #[test]
    fn the_hook_reads() {
        let h = SlideHook::parse("fv_hummer_0,4,57.6,-31.5").unwrap();
        assert_eq!(h, SlideHook { object: bf_viewer::bf::hash::h("fv_hummer_0"), seconds: 4.0, to: Vec2::new(57.6, -31.5), yaw: 0.0, start: 0.0 });
        let h = SlideHook::parse("h_e48c8f5d, 2, 1, 2, 90, 3.5").unwrap();
        assert_eq!((h.object, h.seconds, h.to, h.yaw, h.start), (0xe48c8f5d, 2.0, Vec2::new(1.0, 2.0), 90.0, 3.5));
        for bad in ["", "fv_hummer_0", "fv_hummer_0,4,1", "fv_hummer_0,x,1,2", "h_zz,4,1,2", "a,-1,1,2", "a,4,1,2,90,1,7", "a,4,1,2,nan"] {
            assert!(SlideHook::parse(bad).is_none(), "{bad:?}");
        }
    }

    /// The slide goes from the placement to (x, z) at its height, turning as it goes, on the
    /// characters' clock from its start: nothing before, all of it after.
    #[test]
    fn the_slide_goes_from_the_placement_to_the_end() {
        let h = SlideHook::parse("a,4,57.6,-31.5,90,1").unwrap();
        let from = Transform::from_xyz(47.6, 16.9, -31.5);
        assert_eq!(h.progress(0.5), 0.0);
        assert_eq!(h.progress(3.0), 0.5);
        assert_eq!(h.progress(9.0), 1.0);
        let mid = h.place(from, 0.5);
        assert!(mid.translation.distance(Vec3::new(52.6, 16.9, -31.5)) < 1e-4, "{mid:?}");
        assert!((mid.rotation * Vec3::X).distance(Vec3::new(1.0, 0.0, -1.0).normalize()) < 1e-5);
        assert!(h.place(from, 1.0).translation.distance(Vec3::new(57.6, 16.9, -31.5)) < 1e-4);
        let now = SlideHook::parse("a,0,1,2").unwrap();
        assert_eq!((now.progress(0.0), now.progress(-1.0)), (1.0, 0.0));
    }
}
