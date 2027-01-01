//! The arm aim (#952, viewer/docs/play/arm-aim.md): a character who puts his gun on the crosshair with his right arm, swung from the
//! shoulder as one stiff piece, and whose spine stays as the clip has it. The game aims every character so; Reloaded turns the spine
//! instead (play.rs `step_player`), and gives this to the Shadoon alone (`one_clip_stand`), whose hands hang at his sides in the stand
//! he fires from: to bring a hanging hand up, the spine folded his chest 45 degrees back and his head about 60 (the lines to them
//! from the hips).
//!
//! **The game's rule**, from default.xbe:
//! - *When* (FUN_0011e3f0, every frame): the gun is up and its raise is over (the ready timer char+0x7dc at 4.0 or less, so the arm
//!   starts as the first shot may leave), the MOTION playing has `aim="true"`, no overlay plays and nothing is used, and the body
//!   faces the view, to about 104 degrees off it (`BEHIND`).
//! - *Where to* (FUN_0011e9d0, FUN_00232290): the gun along the line from the hand to the aim point, level across, so with no roll;
//!   for a point near his head along the view instead (`direction`).
//! - *How* (FUN_0011f840, FUN_0011f720, FUN_00266bf0): the motion set's `<aim>` record of slot 0 names the chain. Its bones, the upper
//!   arm, the forearm and the hand, take one and the same turn in the world, `Arm::share` of what is left each game frame. So the
//!   elbow and the wrist keep their angles. Nothing limits the turn.
//! - *In and out* (FUN_00280180, FUN_002668e0, FUN_00280100): the arm is faded from the clip to the aim over the ready times' in-time,
//!   then leaves the clip alone, the elbow bent as it was then; the clip is faded in again over the out-time from the arm as it stands.
//! - *The feet* (FUN_00119fa0): a standing body turns to the view's heading, by no gun's yaw, once it is out of a dead zone (`Feet`).
//! - *On the move* (FUN_001195c0): the body faces its move or the exact reverse of it, never the view, and from 45 degrees off the view
//!   it plays a side step, whose clip turns the chest and the head back to the view, so the arm never has far to swing (`pick`). It
//!   goes where its stick points meanwhile, however far the body has still to turn (FUN_0012c6c0; `along`).
//!
//! **What Reloaded does**: `step` runs in the aim's place in `step_player`, over the clips and the overlays, for all his gaits, `feet`
//! in place of the standing body's turn against the gun, and `pick` in place of everyone else's forward run, whichever way the view is.
//! The gun counts as up while Reloaded's own aim has it up: 0.7 s after a shot, where the game's timer runs 4 s (#277), and an AI's at
//! its target before it is raised to fire, so a raise holds back only an arm that isn't up yet. With it down he runs facing his move.
//! One side step's clip is missing from his set, and Reloaded puts it together (`fill_in`). The first-person view's body and a hummer's
//! seat keep the spine's way, and the view the side steps it had, the one put together not among them (`aims_here`).
//! **Not modelled**: the head, which the game turns to the aim by a controller of its own (slot 3, gun up or down, everyone's); the
//! game's step from the arm as drawn, which through the in-time holds its arm about one game frame behind this one; the last 0.01
//! rad, which its solver leaves.
//!
//! Test hook: BF_ARM_AIM_LOG=1 (`log`).

use super::*;
use bf_viewer::bf::character::AnimDef;
use bf_viewer::bf::character_type::MotionSet;
use bf_viewer::bf::hash::h;
use std::collections::HashSet;

/// The right arm's `<aim>` record in a motion set (`Aim::slot`: h_07e97698). FUN_0011f840 makes its controller.
const RIGHT_ARM: i64 = 0;
/// The body faces the view while its forward . the view's is over the first of these with the ready timer running, about 104 degrees,
/// and over the second with it out, about 114; past that the arm is off the aim (FUN_0011e3f0). In the game the second is for the one
/// frame the timer runs out in, before FUN_0011a440 lowers the gun, and for a script's aim target; Reloaded's gun is up with the timer
/// out for as long as an AI aims before its first raise, or after 4 s without a shot.
const BEHIND: (f32, f32) = (-0.25, -0.4);
/// Nearer to the head than the first (m) an aim point gives the arm the view's own direction, from the second on the line from the
/// hand to it, and a blend of the two between (FUN_0011e9d0: 6.25 and 25.0 squared, (d - 2.5) x 0.4).
const NEAR: (f32, f32) = (2.5, 5.0);
/// The hand moves as the arm comes up, and the line from it with it, so the turn is found this many times over, each from where the
/// one before left the hand. **Reloaded's own**, the game taking its next frame from the hand as drawn: three leave under 1 degree
/// for a target 5 m off (computed on his skeleton, todo/952-shadoon-attack leads §B), and the next frame starts from there.
const PASSES: usize = 3;
/// The cosine of the angle off the view from which a standing body turns to it (FUN_00119fa0): a player's with the gun up (20 degrees)
/// and down (35), and an AI's (10), at which any body has arrived.
const PLAYER_UP: f32 = 0.94;
const PLAYER_DOWN: f32 = 0.819;
const ARRIVED: f32 = 0.985;
/// How near to one of FUN_001195c0's two limits `pick` takes a body to be on it (rad, 0.06 degrees), **Reloaded's own**: the limits are
/// the game's, square to the move, where it faces the move (a dot product of 0 up, 0x119a07), and 45 degrees off the view, where it
/// steps aside (it runs while its part across the view is under the part along it, 0x119dac). The keyboard's eight ways put a body on
/// both exactly, and there rounding chose, another way from one frame to the next: with forward and right held he changed between the
/// run and the side step at every frame.
const TIE: f32 = 1e-3;
/// The clip the Shadoon's set lacks (`fill_in`): the step to the right with his body toward it and the gun up, the ready-script of his
/// MT_MOVE_RIGHT and MT_MOVE_RIGHT_SLOW (h_f1bd8f04, in none of the three copies of his animation set). Then the two it is put together
/// from: the same step with the gun down, and the back step to the left, whose body faces the same side.
const LACKING: [&str; 3] = ["Sc_w1_rp_f_side_lev_r", "Sc_w1_f_side_lev_r", "Sc_w1_rp_b_side_lev_l"];

/// The arm that aims, read from the model and the motion set as the character is made (`Loaded::arm_aim`).
pub struct Arm {
    /// the bones the aim turns, the upper arm first and the hand last: from the `<aim>` record's `effector-bone` up to the one below
    /// its first bone, the clavicle, which stays the clip's
    chain: Vec<usize>,
    /// how much of the turn that is left they take in a game frame: 1 / (n + `damping`^2) for n bones (FUN_00266bf0; run outside the
    /// game on three bones 60 degrees off it stepped 18.46, 12.78 and 8.85 degrees). 0.3077 for three and the record's 0.5
    share: f32,
    /// the clips that only MOTIONs with `aim="false"` play (`Motion::aims`): the arm is the clip's through them. `Sc_w1_slide_idle`
    /// is the slide's, which aims, and the slide's end's, which doesn't; Reloaded plays it for the slide
    unaimed: HashSet<usize>,
}

/// Whether the default stand of `ms` names the same clip for the gun down and up, so that raising the gun moves no hand: the types
/// with the arm aim. **Reloaded's own** gate, the game having none: of the 22 motion sets only the Shadoon's is so (`idle_cautious`
/// twice), and every other default stand names a ready pose, whose gun the spine's aim turns by a few degrees (the Shadoon's head
/// names no ready clip, and holds no gun). By the names, as two clips can be equal because one of them is missing.
pub fn one_clip_stand(ms: &MotionSet) -> bool {
    let first = |names: &[String]| names.first().cloned().unwrap_or_default();
    ms.motion(ms.default_motion).is_some_and(|m| !first(&m.scripts).is_empty() && first(&m.scripts) == first(&m.ready_scripts))
}

/// Gives `model` the clip its set lacks (`LACKING`), for a type whose arm aims: the gun-down step's body with the right arm, from the
/// `<aim>` record's first bone (the clavicle) down, of the back step. **Reloaded's own**: the game finds no clip there and leaves the
/// forward run on, with the arm stuck about 50 degrees right of the crosshair (FUN_00150670 at 0x15081c; todo/952 leads, "Hole 1": by
/// the code, no footage). His other side steps' clips differ in the right arm alone between the gun down and up, and all his levitating
/// clips last 1.17 s, so the two parts belong together and keep in step. On the gun-down clip as it is, which Reloaded played before,
/// the arm comes up from hanging and ends beside his head.
pub fn fill_in(model: &mut Character, ms: &MotionSet) {
    let Some(aim) = ms.aims.iter().find(|a| a.slot == RIGHT_ARM).filter(|_| one_clip_stand(ms)) else { return };
    let [None, Some(body), Some(arm)] = LACKING.map(|n| model.anim_by_name(n)) else { return };
    let (body, arm) = (&model.anims[body], &model.anims[arm]);
    let on_arm = |bone: u32| {
        let at = model.bones.iter().position(|&b| b == bone);
        std::iter::successors(at, |&b| model.parent[b]).any(|b| model.bones[b] == aim.bone)
    };
    if (body.duration - arm.duration).abs() > 1e-3 {
        return;
    }
    let targets = body.targets.iter().filter(|t| !on_arm(t.0)).chain(arm.targets.iter().filter(|t| on_arm(t.0))).copied().collect();
    let made = AnimDef {
        name: h(LACKING[0]),
        duration: body.duration,
        targets,
        event_channel: body.event_channel,
        root_height: body.root_height,
        move_speed: body.move_speed,
    };
    model.anims.push(made);
}

impl Arm {
    /// The arm aim of a character of `model` on motion set `ms`; None for the types whose spine aims (`one_clip_stand`), or without
    /// the record's bones.
    pub fn new(model: &Character, ms: &MotionSet) -> Option<Arm> {
        if !one_clip_stand(ms) {
            return None;
        }
        let aim = ms.aims.iter().find(|a| a.slot == RIGHT_ARM)?;
        let first = model.bones.iter().position(|&b| b == aim.bone)?;
        let mut bone = model.bones.iter().position(|&b| b == aim.effector)?;
        let mut chain = vec![];
        while bone != first {
            chain.push(bone);
            bone = model.parent[bone]?;
        }
        chain.reverse();
        // (stance 1's clips: his set has no `Sc_w2_` ones, `enemies::Motions`)
        let has = |c: u32| model.anims.iter().any(|a| a.name == c);
        let clips = |aims: bool| -> HashSet<usize> {
            let slots = ms.motions.iter().filter(|m| m.aims == aims).flat_map(|m| [(0, false), (0, true), (1, false), (1, true)].map(|(v, ready)| m.clip(v, ready, 1, 0, has)));
            slots.flatten().filter_map(|n| model.anim_by_name(&n)).collect()
        };
        let unaimed = &clips(false) - &clips(true);
        (!chain.is_empty()).then(|| Arm { share: 1.0 / (chain.len() as f32 + aim.damping * aim.damping), chain, unaimed })
    }
}

/// A character's arm aim as it runs (`Player::arm_aim`); at its default for one without, and wherever the spine's way is kept.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// how far the arm is given to the aim: 0 the clip's, 1 the aim's alone, linear over the ready times (`ready_times`)
    weight: f32,
    /// the chain's own turns (each in its parent's frame) as the aim has them, in `Arm::chain`'s order
    held: Vec<Quat>,
    /// the standing feet
    feet: Feet,
    /// the pick moves it this frame (`pick`)
    picked: bool,
    /// ...and whether it chose his last gait on the move, until that has faded out (`picked`: how fast it goes as it does)
    was_picked: bool,
    /// it goes along its stick, not its body (`along`)
    along: bool,
}

/// What FUN_00119fa0 keeps of a standing body's turn to its view.
#[derive(Clone, Copy, Debug, Default)]
struct Feet {
    /// it is turning, until it has arrived (char+0x261 bit 4)
    turning: bool,
    /// it has moved since it last came to rest in the dead zone (bit 5): it then stops at the zone's edge
    moved: bool,
    /// the rule ran this frame: Reloaded runs it at a stand with the gun up, the game at every stand
    ran: bool,
    /// the view's heading a frame ago (rad), for the rate it turns at (char+0x5f8, the stick's)
    view: Option<f32>,
}

impl Feet {
    /// The rate (rad/s; 0: it stays) a standing body `off` rad off its view turns at this frame. `player`: a player drives it; `up`:
    /// its ready timer runs; `own`: its type's `turn-rate`; `view`: the rate the view turns at. (FUN_00119fa0)
    fn rate(&mut self, off: f32, player: bool, up: bool, own: f32, view: f32) -> f32 {
        let cos = off.cos();
        let edge = if !player { ARRIVED } else if up { PLAYER_UP } else { PLAYER_DOWN };
        if cos > ARRIVED {
            self.turning = false;
        }
        if cos < edge {
            self.turning = true;
            return if player { own.max(view) * if cos < 0.0 { 4.0 } else { 2.0 } } else { own };
        }
        if !self.turning {
            0.0
        } else if view > 0.0 {
            view
        } else if self.moved {
            (self.turning, self.moved) = (false, false);
            0.0
        } else {
            own
        }
    }
}

/// Whether `p`'s arm does its aiming where it is: a type with the arm aim, on foot and in the third person. In the first-person view
/// (play_first_person.rs) and a hummer's seat (play_vehicle_seated.rs) the body is posed round the spine's aim. The view keeps the side
/// steps he had there too (play.rs `step_player`), to the right on the gun-down clip: with the one put together his raised hand stood in
/// the picture, gun down or up.
pub fn aims_here(p: &Player, l: &Loaded) -> bool {
    l.arm_aim.is_some() && p.fp_body.is_none() && !vehicle_seated::seated(p)
}

/// The share of a turn taken in `dt` s that takes `share` of what is left in each game frame (GAME_FRAME), at any frame rate.
fn over(share: f32, dt: f32) -> f32 {
    1.0 - (1.0 - share).powf(dt / GAME_FRAME)
}

/// The way (unit, in the model's frame) the gun is to point: from the hand at `hand` to the aim point `at`, or along `view` for a
/// point near the head at `head` (`NEAR`), and along `view` too where that way goes back from the body, whose forward is -z
/// (FUN_0011e9d0; the body's own forward, char+0x6c's, at 0x11ef40, not the view's. The game takes the plane from the waist's node where
/// the motion set names one, char+0x408, 0x11ef09-0x11ef3e, as no shipped set does).
fn direction(hand: Vec3, head: Vec3, at: Vec3, view: Vec3) -> Vec3 {
    let k = ((at.distance(head) - NEAR.0) / (NEAR.1 - NEAR.0)).clamp(0.0, 1.0);
    let dir = ((at - hand).normalize_or(view) * k + view * (1.0 - k)).normalize_or(view);
    if dir.z < 0.0 { dir } else { view }
}

/// The turn of a gun that points along `dir` and lies level across it (FUN_00232290: -z along it, x level).
fn level(dir: Vec3) -> Quat {
    Transform::IDENTITY.looking_to(dir, Vec3::Y).rotation
}

/// Turns the arm `held` of a body posed by `pose` `by` (0 to 1) of the way to its aim, about the shoulder: one turn in the world for
/// each of its bones is, in their parents' frames, a turn of the upper arm alone. `gun`: the bone the gun hangs from and its muzzle's
/// turn in that bone's frame; `head`: the head's bone; `at` and `view`: the aim point and the view's direction. All in the model's
/// frame. The turn that was left (rad).
fn swing(model: &Character, pose: &[(Quat, Vec3)], arm: &Arm, held: &mut [Quat], gun: (usize, Quat), head: Option<usize>, at: Vec3, view: Vec3, by: f32) -> f32 {
    let (upper, hand) = (arm.chain[0], arm.chain[arm.chain.len() - 1]);
    let mut aimed = pose.to_vec();
    for (q, &b) in held.iter().zip(&arm.chain) {
        aimed[b].0 = *q;
    }
    for _ in 0..PASSES {
        let world = model.world(&aimed);
        let turn = |b: usize| world[b].to_scale_rotation_translation().1;
        let head = head.map_or(Vec3::ZERO, |h| world[h].w_axis.truncate());
        let missing = level(direction(world[hand].w_axis.truncate(), head, at, view)) * (turn(gun.0) * gun.1).inverse();
        let above = model.parent[upper].map_or(Quat::IDENTITY, turn);
        aimed[upper].0 = (above.inverse() * missing * above * aimed[upper].0).normalize();
    }
    let left = held[0].angle_between(aimed[upper].0);
    held[0] = held[0].slerp(aimed[upper].0, by);
    left
}

/// The gun in `p`'s hand as the arm turns it: the bone it hangs from and its muzzle's turn in that bone's frame. None without one.
fn gun_in_hand(p: &Player, l: &Loaded) -> Option<(usize, Quat)> {
    l.weapons.get(p.weapon).and_then(|w| w.in_hand.map(|(bone, r, _)| (bone, r * w.muzzle.rot)))
}

/// The view's direction (unit) in the frame of `p`'s model.
fn view_of(p: &Player) -> Vec3 {
    Quat::from_rotation_y(-p.yaw) * camera::aim_turn(p) * Vec3::NEG_Z
}

/// The point `p`'s gun is to be on (play.rs `aim_point`, which casts a ray for it), in the frame of its model as it is drawn.
fn point_of(p: &Player) -> Vec3 {
    Quat::from_rotation_y(-p.yaw) * (aim_point(p) - p.position - Vec3::Y * (p.height + p.lift_now))
}

/// The arm's part of `p`'s pose this frame (play.rs `step_player`, in the aim's place), over the clips and the overlays in `pose`.
/// `up`: the gun is up and nothing else has the hands (what the spine's aim asks). Whether `p` aims with its arm, so its spine is to
/// stay as it is.
pub fn step(p: &mut Player, l: &Loaded, pose: &mut [(Quat, Vec3)], up: bool, dt: f32) -> bool {
    let Some(arm) = l.arm_aim.as_ref().filter(|_| aims_here(p, l)) else {
        p.arm_aim = State::default();
        return false;
    };
    let view = view_of(p);
    let unaimed = p.layers.last().is_some_and(|x| arm.unaimed.contains(&x.clip));
    // (an arm that is up already stays up through a raise: Reloaded shows an AI's gun at its target before that)
    let held_back = p.fire_state.raising() && p.arm_aim.weight <= 0.0;
    let behind = if p.fire_state.raised() { BEHIND.0 } else { BEHIND.1 };
    let gun = gun_in_hand(p, l).filter(|_| up && !held_back && !unaimed && -view.z > behind);
    let (into, out) = ready_times(p, l);
    if let Some(gun) = gun {
        let at = point_of(p);
        let State { weight, held, .. } = &mut p.arm_aim;
        let was = *weight;
        if was <= 0.0 {
            *held = arm.chain.iter().map(|&b| pose[b].0).collect();
        }
        *weight = (was + dt / into.max(1e-3)).min(1.0);
        // (the elbow and the wrist are the clip's until the arm is all the aim's, and stay as they are then: eased back onto the
        // clip's for a gun that comes up again on its way down)
        if was < 1.0 {
            for (q, &b) in held.iter_mut().zip(&arm.chain).skip(1) {
                *q = q.slerp(pose[b].0, (*weight - was) / (1.0 - was));
            }
        }
        swing(&l.model, pose, arm, held, gun, l.aim_chain.last().copied(), at, view, over(arm.share, dt));
    } else {
        p.arm_aim.weight = (p.arm_aim.weight - dt / out.max(1e-3)).max(0.0);
    }
    let State { weight, held, .. } = &p.arm_aim;
    if *weight > 0.0 {
        for (q, &b) in held.iter().zip(&arm.chain) {
            pose[b].0 = pose[b].0.slerp(*q, *weight);
        }
    }
    // (what `feet` reads of this frame in the next one)
    let feet = &mut p.arm_aim.feet;
    if !std::mem::take(&mut feet.ran) {
        feet.turning = false;
    }
    // (a crouch at rest is no move, FUN_00119fa0 running in MT_CROUCH as at a stand; its transitions are, MT_TRANSITION)
    feet.moved |= p.gait != Gait::Idle || !matches!(p.action, Action::None | Action::Crouched);
    feet.view = Some(p.cam_yaw);
    true
}

/// Turns the feet of `p`, standing with its gun up, toward the view's heading as FUN_00119fa0 does (`Feet::rate`, the step at
/// 0x11d7fb), in place of play.rs `step_player`'s turn against the gun's yaw in the pose, which for hands that hang is 24 to 114
/// degrees off the aim. False, and nothing done, for a character whose spine aims.
pub fn feet(p: &mut Player, l: &Loaded, game: &Game, dt: f32) -> bool {
    let Some(t) = game.character_types.get(&p.kind).filter(|_| aims_here(p, l)) else { return false };
    let off = wrap_angle(p.cam_yaw - p.yaw);
    let feet = &mut p.arm_aim.feet;
    let view = feet.view.map_or(0.0, |was| wrap_angle(p.cam_yaw - was).abs() / dt.max(1e-4));
    let rate = feet.rate(off, p.controlled, p.fire_state.raised(), t.turn_rate.to_radians(), view);
    feet.ran = true;
    // (a body its drive turned this frame keeps that turn, as from `step_player`'s own turns: `enemies::State::steered`, #444)
    if !p.enemy.steered {
        p.yaw = wrap_angle(p.yaw + avoid::body_step(off, rate, if p.controlled { 1.0 } else { avoid::turn_factor(t) }, dt));
    }
    true
}

/// How `p`, its gun up, moves along the yaw `moving` (play.rs `step_player`, in place of the run everyone else turns to it):
/// FUN_001195c0's pick against the view (play_avoid.rs `pick`), which the AI's walkers have. The body faces the move, or its exact
/// reverse for one that goes back from the view, and between 75.5 and 104.5 degrees off it whichever it is nearer to; from 45 degrees
/// off the view it steps aside. Running ahead with the view across its path, the arm lay over his neck. With under 30 degrees left to
/// turn the clip is the one for the heading it is turning to, **Reloaded's own**, where the game takes the body as it stands: the heading
/// keeps its angle to the view while the mouse turns the view, and the body, a frame behind, would change its clip 45 degrees off it at
/// every shake.
/// None for the AI, whose own walks have the pick, and for a character whose spine aims: the game's pick is everyone's, gun up or down,
/// and theirs is #968.
pub fn pick(p: &mut Player, l: &Loaded, moving: f32) -> Option<avoid::Pick> {
    if !p.controlled || !aims_here(p, l) {
        return None;
    }
    p.arm_aim.picked = true;
    let at = |body: f32| {
        let (off, to) = (wrap_angle(body - p.cam_yaw), wrap_angle(moving - body));
        let body = if to.cos().abs() < TIE { body + TIE.copysign(to) } else { body };
        avoid::pick(p.cam_yaw - TIE.copysign(off), body, moving, p.fire_state.raised(), false)
    };
    let now = at(p.yaw);
    Some(if wrap_angle(now.body - p.yaw).abs() < avoid::PICK_ON_MOVE { at(now.body) } else { now })
}

/// Whether the back run `p` plays is the pick's (`pick`), or was, as it fades out into a stand or the aim button's gait: it goes at the run's
/// speed then (play_speed.rs `speeds_of`), as FUN_0012c6c0 has every running state of a character a player drives. The aim button's own back
/// run keeps its clip's root, as everyone's does.
pub fn picked(p: &Player) -> bool {
    p.arm_aim.picked || (p.arm_aim.was_picked && speed::gait_kind(p.gait) != Some(speed::Kind::Back))
}

/// Takes the gait off the clips of his side runs in `ground` (play_speed.rs `clip_speeds`; from `enemies::table_clips`): where his arm aims
/// they are all the side steps he has, walked as well as run, so each goes at the speed of the gait that plays it, as any clip of two gaits
/// does (#935). The game's speed goes by the motion type, not the clip (FUN_0012c6c0): a running side step (MT_MOVE_LEFT, _RIGHT and their
/// _BACKs, FUN_00126a40) has the type's run, a slow one (MT_MOVE_*_SLOW, FUN_00126b40) its walk, his 3.75 m/s. Walked, his clips keep their
/// own 3.8 to 3.9, as every walk's does in Reloaded (#350).
pub fn side_paces(ground: &mut HashMap<usize, speed::GaitClip>, slots: &[SlotClips; 2]) {
    for clip in slots.iter().flat_map(|s| s.rp_side_run).flatten() {
        if let Some(g) = ground.get_mut(&clip) {
            (g.kind, g.even) = (None, true);
        }
    }
}

/// The gait whose speed the aim button's side step, across or ahead, goes at where his arm aims: the run's, whose clip it plays, as the
/// deathmatch Shrike Soldier's does (#935). None for one he walks (`walk`), one back and aside, and any in the first-person view, which
/// keep the clip's own pace. Reloaded's own, as the aim button is.
pub fn aimed_side(p: &Player, l: &Loaded, walk: bool) -> Option<speed::Kind> {
    let ahead = matches!(p.action, Action::None) && matches!(p.gait, Gait::Side { back: false, .. });
    (p.aim && !walk && ahead && aims_here(p, l)).then_some(speed::Kind::Run)
}

/// The ground step (world, m) of `p`, moved by the pick, in `dt` s: along its stick, the yaw `moving` (None: at rest), at the `pace` (m/s)
/// of its gait (play_speed.rs), as FUN_0012c6c0 moves every character whatever way its body faces. None where the body carries the step along
/// itself, as everyone's does in Reloaded (play.rs `step_player`): with that, a trigger pulled as he ran toward the camera swung him
/// 0.8 m aside and 0.3 m ahead while his body turned round to back off. So too after the gun comes down, until his body is on its move
/// again, but not into the aim button's gaits, which go where their clips take them, nor down a slide, whose gait is a stand's: its pace
/// of 0 eased the velocity by nothing, and the run's went on under it, for a metre as it let go and into a jump out of it. The velocity
/// is eased over the clips' crossfade (`FADE`), as steps along the body are; the game eases it at 4.5 a second, and at 7 to a lower
/// speed (0x3c05b8, 0x3c05bc).
pub fn along(p: &mut Player, moving: Option<f32>, pace: f32, dt: f32) -> Option<Vec3> {
    let picked = std::mem::take(&mut p.arm_aim.picked);
    if picked || (p.gait != Gait::Idle && p.layers.len() < 2) {
        p.arm_aim.was_picked = picked;
    }
    let stays = p.arm_aim.along && !p.aim;
    let walks = p.controlled && p.gait != Gait::Idle && matches!(p.action, Action::None);
    let way = moving.filter(|&way| walks && (picked || (stays && wrap_angle(way - p.yaw).abs() > TIE)));
    p.arm_aim.along = way.is_some();
    let was = Vec3::new(p.last_velocity.x, 0.0, p.last_velocity.z);
    way.map(|way| was.move_towards(Quat::from_rotation_y(way) * Vec3::NEG_Z * pace, pace * dt / FADE) * dt)
}

/// `off`, the gun's yaw in the pose (rad), which an aimed side step turns `p`'s body against (play.rs `step_player`,
/// `Player::muzzle_off`). As a body whose arm aims starts one, the yaw starts from what the body is off the aim, so the step turns
/// it from its heading to the side clip's, and not to the hanging gun's first (22 degrees the wrong way from the stand).
pub fn side_off(p: &mut Player, l: &Loaded, off: f32) -> f32 {
    if !aims_here(p, l) || matches!(p.gait, Gait::Side { .. } | Gait::SideRun { .. }) {
        return off;
    }
    p.muzzle_off = wrap_angle(p.cam_yaw - p.yaw);
    p.muzzle_off
}

/// Test hook: BF_ARM_AIM_LOG=1 prints, each frame, how the controlled character and every other whose arm aims stand to the aim, in
/// the pose drawn (`world`, in the model's frame): how far the chest (the bone the gun arm's collar bone hangs from) and the head are
/// back from upright along the aim (degrees, + back; first the line to each from the foot of the spine, then the bone's own tilt from
/// its bind), the feet's heading off the aim's, the gun's turn off its goal (`level`), the barrel's yaw and pitch against the line it
/// is to point along, the elbow's bend, the muzzle's height over the feet, the arm's weight with the clip under it, the ready timer's
/// time left (s, over 4 through a raise), how near the forearm and the hand come to the neck (m, from its joint to the lines from the
/// elbow to the wrist and on to the muzzle), and the chest's and the head's own headings off the view (degrees, + left). A spine aim's
/// numbers can be read beside it.
pub fn log(p: &Player, l: &Loaded, world: &[Mat4]) {
    if !(p.controlled || l.arm_aim.is_some()) || std::env::var("BF_ARM_AIM_LOG").is_err() {
        return;
    }
    let turn = |b: usize| world[b].to_scale_rotation_translation().1;
    let place = |b: usize| world[b].w_axis.truncate();
    let (at, view) = (point_of(p), view_of(p));
    let ahead = Vec3::new(view.x, 0.0, view.z).normalize_or_zero();
    let back = |up: Vec3| (-up.dot(ahead)).atan2(up.y).to_degrees();
    let foot = l.arm_chain.first().map_or(Vec3::ZERO, |&b| place(b));
    // (the bone's own: its way up as it was bound, turned as it is now)
    let lean = |b: Option<&usize>| b.map_or("none".to_string(), |&b| {
        format!("{:+.1}/{:+.1}", back(place(b) - foot), back(world[b].transform_vector3(l.model.inverse_bind[b].transform_vector3(Vec3::Y))))
    });
    let yaw = |d: Vec3| (-d.x).atan2(-d.z);
    // (where the way ahead of its bind points now)
    let heading = |b: Option<&usize>| b.map_or("none".to_string(), |&b| {
        format!("{:+.0}", wrap_angle(yaw(world[b].transform_vector3(l.model.inverse_bind[b].transform_vector3(Vec3::NEG_Z))) - yaw(view)).to_degrees())
    });
    let (mut arm, mut clear) = (String::new(), f32::NAN);
    if let (Some((bone, r)), Some(w)) = (gun_in_hand(p, l), l.weapons.get(p.weapon)) {
        let dir = direction(place(bone), l.aim_chain.last().map_or(Vec3::ZERO, |&h| place(h)), at, view);
        let (barrel, off) = (turn(bone) * r * Vec3::NEG_Z, level(dir).angle_between(turn(bone) * r).to_degrees());
        let elbow = l.model.parent[bone].and_then(|f| l.model.parent[f].map(|u| (place(f) - place(u)).angle_between(place(bone) - place(f)).to_degrees()));
        let tip = w.in_hand.map_or(place(bone), |(b, r, t)| world[b].transform_point3(r * w.muzzle.point + t));
        let muzzle = tip.y + p.lift_now - GROUND;
        if let (Some(neck), Some(f)) = (l.aim_chain.last().and_then(|&h| l.model.parent[h]), l.model.parent[bone]) {
            let to = |a: Vec3, b: Vec3| {
                let (at, along) = (place(neck) - a, b - a);
                at.distance(along * (at.dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0))
            };
            clear = to(place(f), place(bone)).min(to(place(bone), tip));
        }
        arm = format!(" gun {off:.1} off its goal (yaw {:+.1} pitch {:+.1}) elbow {:.1} muzzle {muzzle:.2} m", wrap_angle(yaw(barrel) - yaw(dir)).to_degrees(),
                      (barrel.y.asin() - dir.y.asin()).to_degrees(), elbow.unwrap_or(f32::NAN));
    }
    println!("t {:.3} {} aim: chest {} head {} feet {:+.1}{arm} arm {:.2} clip {} ready {:.2} neck {clear:.2} m facing {}/{}", p.sim_time, unit_name(p),
             lean(l.arm_chain.last()), lean(l.aim_chain.last()), wrap_angle(p.yaw - p.cam_yaw).to_degrees(), p.arm_aim.weight,
             p.layers.last().map_or(0, |x| x.clip), p.fire_state.ready_left(), heading(l.arm_chain.last()), heading(l.aim_chain.last()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character::{Channel, DT_XFORM};
    use bf_viewer::bf::character_type::{Aim, CharacterType, Motion};

    /// The test skeleton's bones: the hips, the chest, the head, and the right arm from its clavicle to its hand.
    const CHEST: usize = 1;
    const HEAD: usize = 2;
    const UPPER: usize = 4;
    const HAND: usize = 6;

    /// A body with no game data: hips, a chest with a head on it, and an arm that hangs from its clavicle, the elbow bent 30 degrees.
    /// Its clips move nothing: 0 the stand, 1 a dodge, 2 the slide.
    fn model() -> Character {
        let n = 7;
        let clip = |name: &str| AnimDef { name: h(name), duration: 1.0, targets: vec![], event_channel: 0, root_height: None, move_speed: None };
        Character {
            bones: (1..=n as u32).collect(), parent: vec![None, Some(0), Some(1), Some(1), Some(3), Some(4), Some(5)],
            // (the forearm bent forward at the elbow: rows, so the turn's transpose)
            bind_rows: (0..n).map(|b| if b < 5 { Mat3::IDENTITY } else { Mat3::from_rotation_x(30f32.to_radians()).transpose() }).collect(),
            bind_pos: vec![Vec3::ZERO; n],
            parent_point: vec![Vec3::ZERO, Vec3::Y * 0.4, Vec3::Y * 0.6, Vec3::new(0.05, 0.4, 0.0), Vec3::X * 0.15, Vec3::NEG_Y * 0.4, Vec3::NEG_Y * 0.35],
            child_point: vec![Vec3::ZERO; n], inverse_bind: vec![Mat4::IDENTITY; n], geosets: vec![],
            anims: vec![clip("Sc_w1_idle"), clip("Sc_w1_dodge"), clip("Sc_w1_slide")], face_anims: vec![], default_face: None, face: None,
            hardpoints: Default::default(), part_collision: vec![vec![]; n].into(), part_mass_centre: vec![None; n], part_spheres: vec![None; n], bounds: None,
        }
    }

    /// A motion set whose default stand names the clip `up` for the gun up: with a dodge that doesn't aim, a slide that does and its
    /// end, on the same clip, that doesn't, and the right arm's `<aim>` record as the data has it.
    fn set(up: &str) -> MotionSet {
        let motion = |name: u32, script: &str, ready: &str, aims: bool| Motion { name, scripts: vec![script.into()], ready_scripts: vec![ready.into()], prefix: 1, aims, ..Default::default() };
        MotionSet {
            default_motion: 10,
            motions: vec![motion(9, "slide", "slide", true), motion(10, "idle", up, true), motion(11, "dodge", "dodge", false), motion(12, "slide", "slide", false)],
            aims: vec![Aim { slot: 3, bone: 2, effector: 3, damping: 0.5, ..Default::default() }, Aim { slot: 0, bone: 4, effector: 7, damping: 0.5, ..Default::default() }],
            ..Default::default()
        }
    }

    /// The gun in the hand: its muzzle points out of the hanging hand's fingertips, turned a quarter round.
    fn gun() -> (usize, Quat) {
        (HAND, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
    }

    /// The bone `b`'s turn in the model's frame.
    fn turn(model: &Character, pose: &[(Quat, Vec3)], b: usize) -> Quat {
        model.world(pose)[b].to_scale_rotation_translation().1
    }

    /// The types it covers: a default stand with one name in both its slots, not one with a ready pose of its own or with none, and
    /// not one whose clips come out the same without the names saying so. Its chain runs from below the record's first bone to the
    /// hand and takes 1 / (3 + 0.25) of what is left; the arm leaves the aim for the dodge, not for the clip an aiming MOTION shares.
    #[test]
    fn the_arm_of_a_one_clip_stand() {
        let model = model();
        assert!(one_clip_stand(&set("idle")) && !one_clip_stand(&set("rp_idle")) && !one_clip_stand(&set("")));
        assert!(!one_clip_stand(&MotionSet::default()), "no motions");
        // (`rp_idle` has no clip here, so both slots play the stand's: still no arm aim)
        assert!(Arm::new(&model, &set("rp_idle")).is_none());
        let arm = Arm::new(&model, &set("idle")).unwrap();
        assert_eq!(arm.chain, [UPPER, 5, HAND]);
        assert!((arm.share - 0.3077).abs() < 1e-4);
        assert_eq!(arm.unaimed, HashSet::from([1]));
        let mut other = set("idle");
        other.aims.retain(|a| a.slot != RIGHT_ARM);
        assert!(Arm::new(&model, &other).is_none(), "no record for the arm");
    }

    /// The game's solver as it was run on a three-bone arm 60 degrees off (FUN_00266bf0): 18.46, 12.78 and 8.85 degrees a frame, and
    /// the same place after the same time at any frame rate.
    #[test]
    fn the_share_of_each_frame() {
        let mut left = 60.0f32;
        for step in [18.46, 12.78, 8.85] {
            let took = left * over(1.0 / 3.25, GAME_FRAME);
            assert!((took - step).abs() < 0.01, "{took} for {step}");
            left -= took;
        }
        for fps in [15, 60, 144, 240] {
            let left = (0..fps / 3).fold(1.0f32, |left, _| left * (1.0 - over(1.0 / 3.25, 1.0 / fps as f32)));
            assert!((left - (1.0f32 - 1.0 / 3.25).powi(10)).abs() < 1e-3, "{fps} fps: {left} after a third of a second");
        }
    }

    /// FUN_0011e9d0's way for the gun: from the hand to the point 5 m from the head and more, the view's within 2.5 m, between them
    /// at 3.75 m; and the view's for a point behind the hand.
    #[test]
    fn the_way_to_the_aim_point() {
        let (head, hand, view) = (Vec3::Y, Vec3::new(1.0, 1.0, 0.0), Vec3::NEG_Z);
        let at = |m: f32| direction(hand, head, Vec3::new(0.0, 1.0, -m), view);
        assert!(at(5.0).distance(Vec3::new(-1.0, 0.0, -5.0).normalize()) < 1e-5);
        assert!(at(2.5).distance(view) < 1e-5 && at(1.0).distance(view) < 1e-5);
        assert!(at(3.75).distance((Vec3::new(-1.0, 0.0, -3.75).normalize() + view).normalize()) < 1e-5);
        assert_eq!(direction(hand, head, Vec3::new(0.0, 1.0, 9.0), view), view, "behind");
        // (the plane is the body's, not the view's: with the view 100 degrees round to the right, a point ahead of the body to the
        // left is pointed at, though the view faces away from it, and one behind the body to the right isn't, though it faces it)
        let side = Quat::from_rotation_y(-100f32.to_radians()) * Vec3::NEG_Z;
        let (ahead, behind) = (Vec3::new(-6.0, 1.0, -4.0), Vec3::new(8.0, 1.0, 1.0));
        assert!((ahead - hand).dot(side) < 0.0 && (behind - hand).dot(side) > 0.0);
        assert!(direction(hand, head, ahead, side).distance((ahead - hand).normalize()) < 1e-5, "ahead of the body");
        assert_eq!(direction(hand, head, behind, side), side, "behind the body");
        // (level across, whatever its pitch)
        let up = level(Vec3::new(0.3, 0.6, -1.0).normalize());
        assert!((up * Vec3::X).y.abs() < 1e-5 && (up * Vec3::NEG_Z).distance(Vec3::new(0.3, 0.6, -1.0).normalize()) < 1e-5);
    }

    /// The arm comes up in one piece: the elbow and the wrist keep their turns, the gun ends on its point and level, and what is left
    /// of the turn after a time is the same at 15, 30 and 60 fps, about the game's 0.6923 a game frame.
    #[test]
    fn the_arm_swings_from_the_shoulder() {
        let model = model();
        let arm = Arm::new(&model, &set("idle")).unwrap();
        let pose = model.bind_local();
        let (at, view) = (Vec3::new(0.0, 3.0, -8.0), Vec3::new(0.0, 0.3, -1.0).normalize());
        let clip: Vec<Quat> = arm.chain.iter().map(|&b| pose[b].0).collect();
        let whole = swing(&model, &pose, &arm, &mut clip.clone(), gun(), Some(HEAD), at, view, 0.0);
        assert!(whole > 1.5, "the hanging hand has {whole} rad to go");
        for fps in [15, 30, 60] {
            let mut held = clip.clone();
            let mut run = |frames: usize| (0..frames).fold(0.0, |_, _| swing(&model, &pose, &arm, &mut held, gun(), Some(HEAD), at, view, over(arm.share, 1.0 / fps as f32)));
            run(fps / 5);
            let left = run(1);
            assert!((left / whole - 0.6923f32.powi(6)).abs() < 0.01, "{fps} fps: {left} of {whole} left after 0.2 s");
            run(2 * fps);
            let mut aimed = pose.clone();
            held.iter().zip(&arm.chain).for_each(|(q, &b)| aimed[b].0 = *q);
            assert!(held[1] == clip[1] && held[2] == clip[2], "the elbow and the wrist");
            let muzzle = turn(&model, &aimed, HAND) * gun().1;
            let hand = model.world(&aimed)[HAND].w_axis.truncate();
            assert!((muzzle * Vec3::NEG_Z).angle_between(at - hand) < 0.01, "on its point");
            assert!((muzzle * Vec3::X).y.abs() < 0.01, "level");
        }
    }

    /// FUN_00119fa0's dead zones and rates: a player's body stands to 20 degrees off its view with the gun up, 35 with it down, and
    /// an AI's to 10; past them a player's turns at twice the greater of its type's rate and the view's, four times facing away, an
    /// AI's at its type's; and it turns on inside until it is within 10, unless it had moved.
    #[test]
    fn the_feets_dead_zone() {
        let rate = |feet: &mut Feet, off: f32, player: bool, up: bool, view: f32| feet.rate(off.to_radians(), player, up, 90.0, view);
        let fresh = Feet::default;
        assert_eq!(rate(&mut fresh(), 19.0, true, true, 0.0), 0.0);
        assert_eq!(rate(&mut fresh(), -21.0, true, true, 0.0), 180.0);
        assert_eq!(rate(&mut fresh(), 34.0, true, false, 0.0), 0.0);
        assert_eq!(rate(&mut fresh(), 36.0, true, false, 0.0), 180.0);
        assert_eq!(rate(&mut fresh(), 120.0, true, true, 0.0), 360.0);
        assert_eq!(rate(&mut fresh(), 40.0, true, true, 200.0), 400.0);
        assert_eq!(rate(&mut fresh(), 9.0, false, true, 0.0), 0.0);
        assert_eq!(rate(&mut fresh(), 11.0, false, true, 500.0), 90.0);
        let mut feet = fresh();
        assert_eq!([30.0, 15.0, 9.0, 15.0].map(|off| rate(&mut feet, off, true, true, 0.0)), [180.0, 90.0, 0.0, 0.0], "on to 10 degrees, then at rest");
        let mut feet = Feet { moved: true, ..fresh() };
        assert_eq!([30.0, 15.0, 30.0, 15.0].map(|off| rate(&mut feet, off, true, true, 0.0)), [180.0, 0.0, 180.0, 90.0], "once at the edge after a move");
    }

    /// The body `step_player` is run on: the skeleton above with the gun in its hand, standing on clip 0 with the gun down and up.
    fn loaded(game: &Game) -> Loaded {
        let model = model();
        let idle = || Locomotion { idle: Some(0), ..Default::default() };
        let slots = || SlotClips { carry: idle(), rp: idle(), ..Default::default() };
        let (bone, r) = gun();
        let held = HeldWeapon {
            def: Default::default(), stance: 0, entity: Entity::PLACEHOLDER, spinners: vec![], light: Entity::PLACEHOLDER, data_light: false,
            flash: Entity::PLACEHOLDER, muzzle: Hardpoint { point: Vec3::ZERO, rot: Quat::IDENTITY }, shell: None, fire_dir: Vec3::NEG_Z, grip: Vec3::ZERO,
            foregrip: None, left: false, in_hand: Some((bone, r, Vec3::ZERO)), stow: [None; 3], second_hand: None, empty: false,
        };
        Loaded {
            index: 0, kind: 0, flesh: 0, root: Entity::PLACEHOLDER, joints: vec![], clips: Clips { slots: [slots(), slots()], ..Default::default() },
            aim_chain: vec![CHEST, HEAD], arm_chain: vec![CHEST], arm_aim: Arm::new(&model, &set("idle")), mirror_arm: None, holsters: None, reach: None,
            feet: [0, 0], lift: 0.0, weapon_dropped: false, crouch_lift: HashMap::new(), foot_rest: [0.0; 2], foot_range: HashMap::new(), footstep_type: 0,
            jump_sound: 0, ready_pc: (0.1, 0.2), ready_npc: (0.2, 0.2), weapons: vec![held], switch_clips: [None, None], reload_clips: [None, None],
            use_clips: [None, None], face_clips: [None, None], throw_clips: [None, None], place_clips: [None, None], alert_clips: [None, None],
            throw_hand: None, skill_clips: Default::default(), pose_clips: [None, None], eat_clips: [None, None, None], special_clips: Default::default(),
            blade_clips: Default::default(), motions: Default::default(), seated: vehicle_seated::Body::new(&model, game, None, None, None, None), model,
        }
    }

    /// `step_player` itself, for a player and an AI at 15 and 60 fps, aiming 35 degrees up and 15 across: the chest and the head stay
    /// the clip's all through, the feet stay in the dead zone whatever way the hanging gun points, the gun gets to its point, and after
    /// the release the arm is the clip's again, no frame of it turning further than the ramps let it.
    #[test]
    fn the_spine_stays_and_the_arm_comes_up_and_down() {
        let mut game = Game::empty(Default::default());
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        let l = loaded(&game);
        let (still, (_, r)) = (l.model.bind_local(), gun());
        for (player, fps) in [(true, 15), (true, 60), (false, 15), (false, 60)] {
            let mut p = Player::new(3);
            game.character_types.insert(p.kind, CharacterType { turn_rate: 90.0, ..Default::default() });
            p.controlled = player;
            // (15 degrees to the left: in a player's dead zone, not in an AI's)
            let ahead = Quat::from_rotation_y(15f32.to_radians()) * Vec3::NEG_Z;
            (p.cam_yaw, p.cam_pitch) = (15f32.to_radians(), 35f32.to_radians());
            p.ai_target = Some(p.position + ahead * 10.0 + Vec3::Y * 8.0);
            let mut step = |p: &mut Player| step_player(p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
            let (mut was, mut widest) = (l.model.world(&still)[UPPER].to_scale_rotation_translation().1, 0.0f32);
            for frame in 0..3 * fps {
                // (a second and a half on the aim, then the release)
                let up = frame < 3 * fps / 2;
                p.aim = up;
                step(&mut p);
                let turn = |b: usize| p.last_world[b].to_scale_rotation_translation().1;
                for b in [CHEST, HEAD, 3] {
                    assert!(turn(b).angle_between(Quat::IDENTITY) < 1e-3, "{fps} fps, frame {frame}: bone {b} turned");
                }
                let elbow = turn(UPPER).inverse() * turn(5);
                assert!(elbow.angle_between(still[5].0) < 1e-2, "the elbow's bend");
                widest = widest.max(turn(UPPER).angle_between(was) * fps as f32);
                was = turn(UPPER);
                if frame == 3 * fps / 2 - 1 {
                    let hand = p.last_world[HAND].w_axis.truncate();
                    let to = Quat::from_rotation_y(-p.yaw) * (p.ai_target.unwrap() - p.position) - hand;
                    let off = (turn(HAND) * r * Vec3::NEG_Z).angle_between(to).to_degrees();
                    assert!(off < 1.0, "player {player}, {fps} fps: the gun is {off} degrees off its point");
                }
            }
            assert!(p.arm_aim.weight == 0.0 && was.angle_between(Quat::IDENTITY) < 1e-3, "the arm is the clip's again");
            // (2.4 rad to go: at most a sixth of a turn a game frame, never a jump)
            assert!(widest < 30.0, "{widest} rad a second at the most");
            // (an AI's body turns at 0.72 x its type's 90 degrees a second until it is 9.9 off its view: a frame's step past 5.1)
            let heading = p.yaw.to_degrees();
            assert!(if player { heading == 0.0 } else { (5.0..5.1 + 64.8 / fps as f32).contains(&heading) }, "player {player}, {fps} fps: heading {heading}");
        }
        // (an aimed side step starts from the body's heading, 0.3 off the aim, and then turns against its clip's gun)
        let mut p = Player::new(3);
        (p.cam_yaw, p.yaw, p.muzzle_off) = (0.5, 0.2, 1.0);
        assert!((side_off(&mut p, &l, 1.0) - 0.3).abs() < 1e-6 && (p.muzzle_off - 0.3).abs() < 1e-6);
        p.gait = Gait::Side { left: true, back: false };
        assert_eq!(side_off(&mut p, &l, 1.2), 1.2);
    }

    /// An AI's gun raised to fire (play.rs `raise`, the ready timer to 4 s + the in-time) while its arm is on the aim already, shown up at
    /// its target with the timer out: the arm stays up through the raise, at 15 and 60 fps. A gun raised from rest, a player's or an
    /// AI's, leaves the arm to the clip until the raise is over.
    #[test]
    fn a_raise_leaves_an_arm_that_is_up() {
        let mut game = Game::empty(Default::default());
        game.character_types.insert(Player::new(3).kind, CharacterType { turn_rate: 90.0, ..Default::default() });
        let l = loaded(&game);
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        // (aiming at a point 10 m ahead)
        let fresh = |player: bool| {
            let mut p = Player::new(3);
            (p.controlled, p.aim) = (player, true);
            p.ai_target = Some(p.position + Vec3::new(0.0, 1.0, -10.0));
            p
        };
        for fps in [15, 60] {
            let mut step = |p: &mut Player| step_player(p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
            let mut p = fresh(false);
            (0..fps).for_each(|_| step(&mut p));
            assert!(p.arm_aim.weight == 1.0 && !p.fire_state.raised(), "{fps} fps: up at its target, the timer out");
            let hand = p.last_world[HAND];
            raise(&mut p, l.ready_npc.0);
            assert!(p.fire_state.raising());
            for frame in 0..fps {
                step(&mut p);
                assert_eq!(p.arm_aim.weight, 1.0, "{fps} fps, {frame} frames into the raise");
                assert!(p.last_world[HAND].abs_diff_eq(hand, 1e-3), "{fps} fps, {frame} frames into the raise: the hand moved");
            }
            for player in [true, false] {
                let mut p = fresh(player);
                raise(&mut p, if player { l.ready_pc.0 } else { l.ready_npc.0 });
                let mut waited = 0;
                loop {
                    step(&mut p);
                    if !p.fire_state.raising() {
                        break;
                    }
                    assert_eq!(p.arm_aim.weight, 0.0, "player {player}, {fps} fps: from rest, before the raise is over");
                    waited += 1;
                    assert!(waited < fps, "the raise ends");
                }
                assert!(waited > 0 && p.arm_aim.weight > 0.0, "player {player}, {fps} fps: comes up as it ends, after {waited} frames");
            }
        }
    }

    /// Twenty frames of `step` alone on a body with its gun up, at 30 fps.
    fn hold(p: &mut Player, l: &Loaded) {
        (0..20).for_each(|_| assert!(step(p, l, &mut l.model.bind_local(), true, 1.0 / 30.0)));
    }

    /// Where the arm leaves the aim for a body that faces away from the view (FUN_0011e3f0): past 104 degrees with the ready timer
    /// running, 114 with it out.
    #[test]
    fn the_limit_off_the_view() {
        let l = loaded(&Game::empty(Default::default()));
        for (off, timer, on) in [(100.0f32, true, true), (109.0, true, false), (109.0, false, true), (118.0, false, false)] {
            let mut p = Player::new(3);
            p.cam_yaw = off.to_radians();
            p.ai_target = Some(p.position + Quat::from_rotation_y(p.cam_yaw) * Vec3::NEG_Z * 10.0);
            if timer {
                p.fire_state.keep_raised();
            }
            hold(&mut p, &l);
            assert_eq!(p.arm_aim.weight, if on { 1.0 } else { 0.0 }, "{off} degrees off, the timer running: {timer}");
        }
    }

    /// What the feet count as a move (FUN_00119fa0): the gaits and the actions, a crouch's transitions among them, but not a crouch at
    /// rest.
    #[test]
    fn a_crouch_at_rest_is_no_move() {
        let l = loaded(&Game::empty(Default::default()));
        for (gait, action, moved) in [
            (Gait::Idle, Action::None, false), (Gait::Idle, Action::Crouched, false), (Gait::Walk, Action::Crouched, true), (Gait::Idle, Action::Crouching, true),
            (Gait::Idle, Action::Rising, true), (Gait::Run, Action::None, true), (Gait::Idle, Action::Dodge { left: true }, true),
        ] {
            let mut p = Player::new(3);
            (p.gait, p.action) = (gait, action);
            hold(&mut p, &l);
            assert_eq!(p.arm_aim.feet.moved, moved, "{gait:?}, {action:?}");
        }
    }

    /// The test body with a clip for each of his gaits, whose roots go along the body at 4 m/s: 3 the run, 4 the back run, 5 to 8 the side
    /// steps (`side_index`'s order, two ahead and two back), which a walk and a run play alike. `arm`: whether his arm does the aiming.
    fn mover(game: &mut Game, arm: bool) -> Loaded {
        let mut l = loaded(game);
        for (name, z) in [(3, -4.0f32), (4, 4.0), (5, -4.0), (6, -4.0), (7, 4.0), (8, 4.0)] {
            // (its first and last key: a place of three f32 and a turn of three i16, none)
            let blob: Vec<u8> = [0.0, z].iter().flat_map(|z| [0.0, 0.0, *z].into_iter().flat_map(f32::to_le_bytes).chain([0; 6])).collect();
            let channel = Channel { data_type: DT_XFORM, keyed: false, interval: 1.0, frames: 2, offset: 0, size: blob.len(), blob: std::sync::Arc::new(blob) };
            game.channels.insert(name, channel);
            l.model.anims.push(AnimDef { name, duration: 1.0, targets: vec![(1, name)], event_channel: 0, root_height: None, move_speed: None });
        }
        for slot in &mut l.clips.slots {
            slot.rp = Locomotion { idle: Some(0), walk: Some(3), run: Some(3), walk_back: Some(4), run_back: Some(4), ..Default::default() };
            (slot.carry.walk, slot.carry.run, slot.carry.sprint) = (Some(3), Some(3), Some(3));
            (slot.rp_side, slot.rp_side_run) = ([5, 6, 7, 8].map(Some), [5, 6, 7, 8].map(Some));
        }
        if !arm {
            l.arm_aim = None;
        }
        l
    }

    /// Fire held on the move (FUN_001195c0, `pick`), a player's and at 15 and 60 fps: the body goes to the move or its reverse, whichever
    /// is within 104.5 degrees of the view, and for a move straight across to the one it leans to (the move, standing square), on a side
    /// step from 45 degrees off the view, backing off with its face to the aim; and the arm, up as he sets off, never leaves it. With the
    /// gun down, in a dash, and for a character whose spine aims, the body faces its move on the run, as before.
    #[test]
    fn fire_held_on_the_move() {
        let mut game = Game::empty(Default::default());
        game.character_types.insert(Player::new(3).kind, CharacterType { turn_rate: 90.0, ..Default::default() });
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        let (his, spine) = (mover(&mut game, true), mover(&mut game, false));
        // (a second on the way `input`, across and ahead, from a stand turned `lean` degrees off the view, + left; the view is at 70)
        let mut go = |l: &Loaded, input: Vec2, lean: f32, fps: usize, gun: bool, ask: Gait| {
            let mut p = Player::new(3);
            (p.controlled, p.cam_yaw) = (true, 70f32.to_radians());
            p.yaw = p.cam_yaw + lean.to_radians();
            p.ai_target = Some(p.position + Quat::from_rotation_y(p.cam_yaw) * Vec3::NEG_Z * 50.0);
            for frame in 0..2 * fps {
                if gun {
                    p.aim_hold = 1.0;
                    p.fire_state.keep_raised();
                }
                if frame >= fps {
                    p.move_input = input.normalize();
                    (p.walk, p.sprint) = (ask == Gait::Walk, ask == Gait::Sprint);
                }
                step_player(&mut p, l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
                if gun && l.arm_aim.is_some() && ask != Gait::Sprint && frame >= fps - 1 {
                    assert_eq!(p.arm_aim.weight, 1.0, "{input} from {lean}, {fps} fps, frame {frame}: the arm left the aim");
                }
            }
            (p.gait, wrap_angle(p.yaw - p.cam_yaw).to_degrees())
        };
        let (right, left) = (Vec2::X, Vec2::NEG_X);
        let side = |left: bool, back: bool| Gait::SideRun { left, back };
        for fps in [15, 60] {
            for (input, lean, gait, body) in [
                // (straight across: to the move if it leans that way or stands square, else to its reverse)
                (right, -15.0, side(false, false), -90.0), (right, 0.0, side(false, false), -90.0), (right, 15.0, side(false, true), 90.0),
                (left, 15.0, side(true, false), 90.0), (left, 0.0, side(true, false), 90.0), (left, -15.0, side(true, true), -90.0),
                // (ahead of across and behind it, whatever the lean)
                (Vec2::new(1.0, 0.5), 15.0, side(false, false), -63.4), (Vec2::new(-1.0, 0.5), -15.0, side(true, false), 63.4),
                (Vec2::new(1.0, -0.5), -15.0, side(false, true), 63.4), (Vec2::new(-1.0, -0.5), 15.0, side(true, true), -63.4),
                // (under 45 degrees off the view, ahead and back)
                (Vec2::new(0.5, 1.0), 15.0, Gait::Run, -26.6), (Vec2::Y, 15.0, Gait::Run, 0.0), (Vec2::NEG_Y, 15.0, Gait::RunBack, 0.0),
                (Vec2::new(0.5, -1.0), -15.0, Gait::RunBack, 26.6), (Vec2::new(-0.5, -1.0), 15.0, Gait::RunBack, -26.6),
            ] {
                let (did, off) = go(&his, input, lean, fps, true, Gait::Run);
                assert_eq!(did, gait, "{input} from {lean}, {fps} fps, {off} degrees off the view");
                assert!((off - body).abs() < 0.1, "{input} from {lean}, {fps} fps: the body {off} degrees off the view, not {body}");
            }
            // (walked, the walking side step)
            assert_eq!(go(&his, right, 15.0, fps, true, Gait::Walk).0, Gait::Side { left: false, back: true });
            // (the run everyone has: the gun down, a dash, a spine that aims; toward the camera too)
            for (l, gun, ask) in [(&his, false, Gait::Run), (&his, true, Gait::Sprint), (&spine, true, Gait::Run)] {
                for (input, body) in [(right, -90.0), (Vec2::new(1.0, -1.0), -135.0)] {
                    let (did, off) = go(l, input, 15.0, fps, gun, ask);
                    assert!(did == ask && (off - body).abs() < 0.1, "{input}, gun up {gun}, {ask:?}: {did:?}, {off} degrees off the view");
                }
            }
        }
    }

    /// The keyboard's diagonals, which leave the body 45 degrees off the view to the last bit, with a mouse that shakes the view 3 degrees
    /// either way at every frame: he keeps the side step he took, ahead and back (0x119dac gives it the tie). Rounding changed his clip
    /// between the run and the side step frame by frame, with the view at rest too.
    #[test]
    fn the_keyboards_diagonals_hold_their_clip() {
        let mut game = Game::empty(Default::default());
        game.character_types.insert(Player::new(3).kind, CharacterType { turn_rate: 90.0, ..Default::default() });
        let l = mover(&mut game, true);
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        for fps in [15, 60, 144] {
            for (input, gait) in [
                (Vec2::new(1.0, 1.0), Gait::SideRun { left: false, back: false }), (Vec2::new(-1.0, 1.0), Gait::SideRun { left: true, back: false }),
                (Vec2::new(1.0, -1.0), Gait::SideRun { left: false, back: true }), (Vec2::new(-1.0, -1.0), Gait::SideRun { left: true, back: true }),
            ] {
                for shake in [0.0, 3.0f32] {
                    let mut p = Player::new(3);
                    (p.controlled, p.move_input) = (true, input.normalize());
                    let mut noise = 1u32;
                    for frame in 0..2 * fps {
                        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        p.cam_yaw = 1.2 + 0.01 * frame as f32 + (shake * ((noise >> 16) as f32 / 32768.0 - 1.0)).to_radians();
                        p.aim_hold = 1.0;
                        p.fire_state.keep_raised();
                        step_player(&mut p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
                        assert!(frame < fps / 2 || p.gait == gait, "{input}, {fps} fps, shaken by {shake}, frame {frame}: {:?}", p.gait);
                    }
                }
            }
        }
    }

    /// Where he goes (FUN_0012c6c0, `along`): along his stick at his pace, whatever way his body has still to turn. Running toward the
    /// camera he pulls the trigger and backs off, lets it go and turns to run again, and never leaves his line nor slows, where the step
    /// along the body swung him aside; and straight to the right from a stand that leans left, he sets off to the right.
    /// A slide down steep ground carries him itself, his stick held or not: nothing of the run goes on under it.
    #[test]
    fn he_goes_where_his_stick_points() {
        let mut game = Game::empty(Default::default());
        game.character_types.insert(Player::new(3).kind, CharacterType { turn_rate: 90.0, ..Default::default() });
        let mut l = mover(&mut game, true);
        // (its slide's clip, whose root stays)
        l.clips.slide = Some(2);
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        for fps in [15, 60] {
            for input in [Vec2::NEG_Y, Vec2::X, Vec2::new(-1.0, -1.0).normalize()] {
                let mut p = Player::new(3);
                (p.controlled, p.cam_yaw) = (true, 70f32.to_radians());
                p.yaw = p.cam_yaw + 15f32.to_radians();
                let way = Quat::from_rotation_y(p.cam_yaw) * Vec3::new(input.x, 0.0, -input.y);
                let (mut most, mut gaits) = (0.0f32, vec![]);
                // (the gun up from 1 to 2 s; the first run also with it up at the start)
                for first in [true, false] {
                    for frame in 0..3 * fps {
                        let up = (fps..2 * fps).contains(&frame) || (first && frame < fps);
                        p.aim_hold = if up { 1.0 } else { 0.0 };
                        if up {
                            p.fire_state.keep_raised();
                        }
                        p.move_input = input;
                        let was = p.yaw;
                        step_player(&mut p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
                        most = most.max(wrap_angle(p.yaw - was).abs());
                        let v = p.last_velocity;
                        assert!(v.normalize_or(way).dot(way) > 0.9999, "{input}, {fps} fps, frame {frame}, gun up {up}: he goes {v}, not along {way}");
                        assert!((first && frame <= fps / 5) || (v.length() - 4.0).abs() < 0.01, "{input}, {fps} fps, frame {frame}, gun up {up}: {} m/s", v.length());
                        gaits.push(p.gait);
                    }
                }
                // (the aim button takes over while the body has its back to the move: a gait of its own, along the body)
                p.fire_state.keep_raised();
                for aim in [false, true] {
                    (p.aim_hold, p.aim) = (1.0, aim);
                    step_player(&mut p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
                    assert_eq!(p.arm_aim.along, !aim, "{input}");
                }
                // (two seconds of it, his body turned and one clip left, then a slide downhill to his left: from its first frame he goes by
                // his clips alone, the run's root fading out along the body and the slide's still one in. At the slide's pace of 0 the
                // run's 4 m/s went on through it, and into a jump)
                (p.aim, p.slide_yaw) = (false, p.cam_yaw + 1.0);
                for frame in 0..3 * fps {
                    p.aim_hold = 1.0;
                    p.fire_state.keep_raised();
                    p.sliding = if frame < 2 * fps { 0.0 } else { 1.0 };
                    assert!(frame != 2 * fps || p.layers.len() == 1, "{input}, {fps} fps: still turning");
                    step_player(&mut p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
                    assert_eq!(p.arm_aim.along, frame < 2 * fps, "{input}, {fps} fps, frame {frame}");
                    let (v, fading) = (p.last_velocity, 1.0 - p.layers.last().unwrap().weight);
                    let along_body = (Quat::from_rotation_y(p.yaw) * Vec3::NEG_Z).dot(v).abs();
                    let own = (v.length() - 4.0 * fading).abs() < 0.01 && (v.length() - along_body).abs() < 0.01;
                    assert!(frame < 2 * fps || own, "{input}, {fps} fps, frame {frame}: {v}, {fading} of the run left");
                }
                assert!(p.slide_on && p.last_velocity.length() < 0.01, "{input}, {fps} fps: {} m/s in the slide", p.last_velocity);
                gaits.dedup();
                assert!(gaits.contains(&Gait::Run) && gaits.iter().any(|g| matches!(g, Gait::RunBack | Gait::SideRun { back: true, .. })), "{gaits:?}");
                assert!(most > 0.9 * TURN_RATE / fps as f32, "and his body did turn");
            }
        }
    }

    /// The first-person view steps aside as it did: on the walking side steps, whatever his pace, whose right one is the gun-down clip, where
    /// the third person has the running ones and the clip put together, the aim button's step too.
    #[test]
    fn the_first_person_view_keeps_its_side_steps() {
        let mut game = Game::empty(Default::default());
        game.character_types.insert(Player::new(3).kind, CharacterType { turn_rate: 90.0, ..Default::default() });
        let mut l = mover(&mut game, true);
        // (as `enemies::table_clips` has them: 9 the clip put together, 6 the gun-down one)
        l.model.anims.push(AnimDef { duration: 1.0, targets: l.model.anims[6].targets.clone(), name: 9, event_channel: 0, root_height: None, move_speed: None });
        l.clips.slots.iter_mut().for_each(|s| s.rp_side_run[1] = Some(9));
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        // (across, ahead of it and behind it, right and left: the way he steps and the clip he steps on, in the view and out of it)
        let steps = [(1.0, 0.0, false, false, 6, 9), (1.0, 1.0, false, false, 6, 9), (1.0, -1.0, false, true, 8, 8), (-1.0, 0.0, true, false, 5, 5), (-1.0, -1.0, true, true, 7, 7)];
        for (x, y, left, back, inside, outside) in steps {
            for (view, up, aim) in [(true, false, false), (true, true, false), (true, true, true), (false, true, false), (false, true, true)] {
                let mut p = Player::new(3);
                (p.controlled, p.aim, p.move_input) = (true, aim, Vec2::new(x, y).normalize());
                p.fp_body = view.then(first_person::Raise::default);
                for _ in 0..30 {
                    if up {
                        p.aim_hold = 1.0;
                        p.fire_state.keep_raised();
                    }
                    step_player(&mut p, &l, &game, &[], 1.0 / 60.0, &mut state.get_mut(&mut world));
                }
                let gait = if view || aim { Gait::Side { left, back } } else { Gait::SideRun { left, back } };
                assert_eq!((p.gait, p.layers.last().unwrap().clip), (gait, if view { inside } else { outside }), "({x}, {y}), in the view {view}, up {up}, aim {aim}");
            }
        }
    }

    /// How fast he goes (play_speed.rs, #935), at 15 and 60 fps, his clips' own speed 4 m/s and his type's run 5.5. Fire held, at the run's
    /// speed every way, the pick's back run and back side steps too (`picked`); aimed, the side steps ahead at it (`aimed_side`), the walk
    /// ahead and the back steps at the clips' own, as the first-person view's side and back steps go. Walked, every way at the clips' own, the
    /// side steps too (`side_paces`; the clip being a side run's, they went at the run's). From the one to the other, as the aim button goes
    /// down and to a stand he eases, a frame at a time, never away from the speed he is to have.
    #[test]
    fn how_fast_he_goes() {
        const RUN: f32 = 5.5;
        let mut game = Game::empty(Default::default());
        game.character_types.insert(Player::new(3).kind, CharacterType { turn_rate: 90.0, speeds: [0.0, 2.0, RUN, 8.0], ..Default::default() });
        let mut l = mover(&mut game, true);
        l.clips.ground = speed::clip_speeds(&l.model, &game, &l.clips.slots);
        side_paces(&mut l.clips.ground, &l.clips.slots);
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        // (how long (s), whether he moves, whether he walks, whether the aim button goes down: the walk's key pressed on the way and let go;
        // held from the start, let go with the stick; and the aim button pressed on the way. The gun is up all along)
        let courses: [&[(usize, bool, bool, bool)]; 3] = [
            &[(2, true, false, false), (1, true, true, false), (1, true, false, false), (1, false, false, false)],
            &[(2, true, true, false), (1, false, false, false)],
            &[(2, true, false, false), (1, true, false, true), (1, false, false, false)],
        ];
        for fps in [15, 60] {
            for (x, y) in [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (1.0, -1.0), (0.0, -1.0), (-1.0, -1.0), (-1.0, 0.0), (-1.0, 1.0)] {
                for (view, aim) in [(false, false), (false, true), (true, false), (true, true)] {
                    // (aimed straight ahead he walks, everywhere)
                    let (ahead, back) = (x == 0.0 && y > 0.0, y < 0.0);
                    let at_the_run = |aim: bool| match (view, aim) {
                        (false, false) => true,
                        (false, true) => !ahead && !back,
                        (true, aim) => ahead && !aim,
                    };
                    for course in courses {
                        let mut p = Player::new(3);
                        (p.controlled, p.aim) = (true, aim);
                        p.fp_body = view.then(first_person::Raise::default);
                        let (mut v, mut faster) = (0.0f32, 0.0f32);
                        for (part, &(seconds, moves, walk, press)) in course.iter().enumerate() {
                            (p.move_input, p.walk, p.aim) = (if moves { Vec2::new(x, y).normalize() } else { Vec2::ZERO }, walk, p.aim || press);
                            let pace = if !moves { 0.0 } else if at_the_run(p.aim) && !walk { RUN } else { 4.0 };
                            faster = faster.max(pace);
                            for frame in 0..seconds * fps {
                                p.aim_hold = 1.0;
                                p.fire_state.keep_raised();
                                step_player(&mut p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
                                let was = std::mem::replace(&mut v, p.last_velocity.length());
                                let what = format!("({x}, {y}), {fps} fps, in the view {view}, aim {}, part {part} walked {walk}, frame {frame}, {:?}", p.aim, p.gait);
                                // (his body has turned by half-way)
                                assert!(2 * frame < seconds * fps || (v - pace).abs() < 0.03, "{what}: {v} m/s, not {pace}");
                                let eased = (v - was).abs() < faster / (fps as f32 * FADE) + 0.05 && (v - pace).abs() < (was - pace).abs() + 0.01;
                                assert!(part == 0 || eased, "{what}: from {was} to {v} m/s");
                            }
                        }
                    }
                }
            }
        }
    }

    /// The side step his set lacks (`fill_in`): the gun-down step with the back step's channels from the clavicle down, of the step's
    /// length, height, speed and events. Not for a type whose spine aims, nor a second time, nor without its two parts in step.
    #[test]
    fn the_side_step_his_set_lacks() {
        let with = |clips: &[(&str, f32)]| {
            let mut m = model();
            for (k, &(name, duration)) in (1u32..).zip(clips) {
                let targets = m.bones.iter().map(|&b| (b, 100 * k + b)).collect();
                m.anims.push(AnimDef { name: h(name), duration, targets, event_channel: k, root_height: Some(k as f32), move_speed: Some(k as f32) });
            }
            m
        };
        let [made, step, back] = LACKING;
        let mut m = with(&[(step, 1.17), (back, 1.17)]);
        let n = m.anims.len();
        fill_in(&mut m, &set("idle"));
        let a = &m.anims[m.anim_by_name(made).expect("the clip")];
        let mut targets = a.targets.clone();
        targets.sort();
        assert_eq!(targets, [(1, 101), (2, 102), (3, 103), (4, 204), (5, 205), (6, 206), (7, 207)], "bones 4 to 7 are the arm");
        assert_eq!((a.duration, a.event_channel, a.root_height, a.move_speed), (1.17, 1, Some(1.0), Some(1.0)));
        fill_in(&mut m, &set("idle"));
        assert_eq!(m.anims.len(), n + 1, "once");
        for (clips, up) in [(vec![(step, 1.17), (back, 1.17)], "rp_idle"), (vec![(step, 1.17), (back, 1.5)], "idle"), (vec![(step, 1.17)], "idle")] {
            let mut m = with(&clips);
            let n = m.anims.len();
            fill_in(&mut m, &set(up));
            assert_eq!(m.anims.len(), n, "{clips:?}, {up}");
        }
    }

    /// His running side steps are his MOTION table's (`enemies::table_clips`: MT_MOVE_LEFT, _RIGHT and their _BACKs), the one his set lacks
    /// among them; a type whose spine aims gets none from it, its own named as the squad's or missing, as before. His walking ones, the
    /// first-person view's, have the gun-down clip in that one's place, as anyone's whose ready clip is missing.
    #[test]
    fn his_running_side_steps_come_from_his_table() {
        for (up, his) in [("idle", true), ("rp_idle", false)] {
            let (mut game, mut model, mut ms) = (Game::empty(Default::default()), model(), set(up));
            let steps = [(26, 29, "f_side_lev_l"), (30, 33, "f_side_lev_r"), (27, 28, "b_side_lev_l"), (31, 32, "b_side_lev_r")];
            for (run, walk, script) in steps {
                for motion_type in [run, walk] {
                    let (scripts, ready_scripts) = (vec![script.into()], vec![format!("rp_{script}")]);
                    ms.motions.push(Motion { motion_type, scripts, ready_scripts, prefix: 1, aims: true, ..Default::default() });
                }
                for name in [format!("Sc_w1_{script}"), format!("Sc_w1_rp_{script}")].iter().filter(|n| *n != LACKING[0]) {
                    model.anims.push(AnimDef { name: h(name), duration: 1.17, targets: vec![], event_channel: 0, root_height: None, move_speed: None });
                }
            }
            fill_in(&mut model, &ms);
            let t = CharacterType { motion_set: 5, ..Default::default() };
            game.motion_sets.insert(5, ms);
            let mut clips = pick_clips(&model, &game);
            enemies::table_clips(&mut clips, &model, &enemies::motions(&model, &game, &t), &game, &t);
            for (k, (_, _, script)) in steps.iter().enumerate() {
                let [own, down] = ["rp_", ""].map(|ready| model.anim_by_name(&format!("Sc_w1_{ready}{script}")));
                assert_eq!(clips.slots[0].rp_side_run[k], if his { own } else { None }, "{up}: {script}");
                assert_eq!(clips.slots[0].rp_side[k], if k == 1 { down } else { own }, "{up}: {script}, walked");
                assert!((!his || own.is_some()) && down.is_some(), "{script}");
            }
        }
    }

    /// The types with the arm aim, read from the game's data with every motion set loaded: the four on ms_shadoon (the deathmatch and
    /// squad deathmatch Shadoon and m07_c's two), no other. Ignored: it needs the game's data (BF_DATA_DIR, else ../Brute Force/data);
    /// run it with `cargo test --bin bf_play -- --ignored only_the_shadoon --nocapture`.
    #[test]
    #[ignore = "needs the game's data"]
    fn only_the_shadoon_has_it_in_the_data() {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let mut game = bf_viewer::bf::character::Game::load(&dir).expect("the game's data");
        for level in ["sdm_e34", "mp_common", "mp1", "m02_a", "m09_a"] {
            game.load_level_data(&dir, level).unwrap_or_else(|e| panic!("{level}: {e}"));
        }
        let archives = ["e05", "e06", "e10", "e13", "e16", "e23", "e34", "e40", "m01_a", "m02_c", "m03_a", "m04_a", "m05_a", "m07_a", "m07_b", "m07_c", "m08_a", "m14_a", "tutorial"];
        for (archive, r) in game.load_type_assets(&dir, &archives, "en", |_| true) {
            r.unwrap_or_else(|e| panic!("{archive}: {e}"));
        }
        let sets: Vec<&str> = game.motion_sets.values().filter(|ms| one_clip_stand(ms)).map(|ms| ms.file.as_str()).collect();
        println!("{} motion sets loaded, with the arm aim: {sets:?}", game.motion_sets.len());
        assert_eq!(sets, ["ms_shadoon"]);
        let mut types: Vec<u32> = game.character_types.values().filter(|t| game.motion_sets.get(&t.motion_set).is_some_and(one_clip_stand)).map(|t| t.key).collect();
        types.sort();
        println!("types with it: {}", types.iter().map(|k| format!("h_{k:08x}")).collect::<Vec<_>>().join(" "));
        assert_eq!(types, [0x1eabe1bd, 0xe904cfa4, 0xf1dead6f, 0xfcc10a43]);
        for &k in &types {
            let t = game.character_types[&k].clone();
            let mut model = Character::load_type(&mut game, &t, 0).expect("the model");
            let ms = &game.motion_sets[&t.motion_set];
            assert!(model.anim_by_name(LACKING[0]).is_none(), "the clip his set lacks");
            fill_in(&mut model, ms);
            let arm = Arm::new(&model, ms).expect("his arm");
            let named = |n: &str| model.bones.iter().position(|&b| b == h(n)).unwrap();
            assert_eq!(arm.chain, ["Bip01 R UpperArm", "Bip01 R Forearm", "Bip01 R Hand"].map(named));
            assert!((arm.share - 0.3077).abs() < 1e-4 && t.turn_rate == 90.0);
            // (the clip put together: the back step's right arm on the step's body, through the whole of it)
            let [made, step, back] = LACKING.map(|n| model.anim_by_name(n).expect(n));
            let shoulder = named("Bip01 R Clavicle");
            for k in 0..8 {
                let pose = |c: usize| model.pose(&game, c, model.anims[c].duration * k as f32 / 8.0, None, 0.0);
                let (a, body, side) = (pose(made), pose(step), pose(back));
                for b in 0..model.bones.len() {
                    let on_arm = std::iter::successors(Some(b), |&b| model.parent[b]).any(|b| b == shoulder);
                    assert_eq!(a[b], if on_arm { side[b] } else { body[b] }, "bone {b}, {k} eighths in");
                }
            }
            let mut clips = pick_clips(&model, &game);
            enemies::table_clips(&mut clips, &model, &enemies::motions(&model, &game, &t), &game, &t);
            // (the arm that aims has the clip put together, the first-person view the gun-down step)
            let steps = |right: &str| ["Sc_w1_rp_f_side_lev_l", right, "Sc_w1_rp_b_side_lev_l", "Sc_w1_rp_b_side_lev_r"].map(|n| Some(model.anim_by_name(n).expect(n)));
            let (runs, walks) = (steps(LACKING[0]), steps(LACKING[1]));
            assert!(clips.slots.iter().all(|s| s.rp_side_run == runs && s.rp_side == walks), "{runs:?} {walks:?}");
            // (none of them a side run's alone, `side_paces`: walked they go at their own 3.8 to 3.9 m/s, near his type's walk)
            for g in runs.iter().flatten().map(|clip| clips.ground[clip]) {
                assert!(g.kind.is_none() && g.even && (g.own / t.speeds[1] - 1.0).abs() < 0.05, "{g:?} {:?}", t.speeds);
            }
            println!("h_{k:08x}: {} clips off the aim", arm.unaimed.len());
        }
    }
}
