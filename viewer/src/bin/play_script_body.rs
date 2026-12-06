//! What a cutscene's events do to a character's body (#391, part B of #232; viewer/docs/cutscenes.md
//! "Clips, looks and the end of a script"): the named clip of code 104, the look-at of 113, the aim
//! of 115 and the held trigger of 111, which play_script.rs hands to the character
//! (`Player::body`). Written from the COMPOUND controller's handler 0x171cd0 and the answers of
//! todo/232-campaign-cutscenes/answers.md §2-§3 (the addresses are in viewer/docs/code-map/
//! cutscenes.md and faces.md); the animation system under them (FUN_00234190's attach, the node
//! controller 0x2536f0, the aim controllers FUN_0011f720 makes) is read only as far as its blink
//! and these fields go, and the places it isn't are called guesses below.
//!
//!  - **104, a clip** (0x1721ca): the clip named by the event's hash is attached to the character's
//!    model (FUN_001171d0 -> FUN_0023d240 -> FUN_00234190) with FUN_000ce0e0's block: the clip's own
//!    time runs from 0 at its play rate (the data's second real, 1.0 but for the three slow ones),
//!    the model's nodes take it over the pose they had over the transition time (the first real,
//!    1.0 s in every use), smoothstep-eased (the flag bit 2 FUN_000ce0e0 sets). The player's step
//!    FUN_00233f80 advances the clip's time by dt x the play rate; the int before `ms` picks the
//!    mode FUN_00233d40 acts on at the clip's end (0 plays once and ends, 1 loops, 2 ping-pongs, 3-5
//!    play backwards: the data uses 0 and 1; the hashes' names aren't known); `ms` is never an end.
//!    Nothing in the script ends the clip (the end callback 0x1724f0 does nothing for 104), so it
//!    plays its own length. The demo plays it as a layer of the character's own crossfade stack
//!    (`clip_step`, play.rs `step_player`), in place (the body isn't moved by its root), and drops
//!    it when the character's motion changes (a walk, a jump, a crouch: the motion system's next
//!    request replaces what the nodes play, the demo's reading; one that lands on a character
//!    already moving never starts), or when the clip ends, to the gait's clip again. The same clip
//!    begun again while it plays (a looped script's lap, #443) goes back to its first frame at once,
//!    with no fade: the pose pops. The game's does from the second lap on (the takes show none at
//!    the first), by a bigger jump than the demo's (the arms in, and a drift back over about a
//!    second: not explained, `clip_step`).
//!  - **113, a look** (0x171e2d, FUN_001200d0): the character's look target (char+0x64c) is the
//!    event's second entity, with a point offset (+0x654..: the target's head point less its
//!    position for a character, zero for any other object). Each update FUN_0011fd90 turns it into
//!    the look point: the target's position plus the offset, and a point more than ~123 degrees
//!    behind the face (dot with the facing under -0.55) is put 3 m straight ahead. The point goes
//!    where the player's reticle puts its look point (char+0x674), which the head's aim controller
//!    follows: the motion set's `<aim h_07e97698="3">` (neck bone to the head, set-orientation,
//!    damping 0.5). The target stays until the script stops (the end callback, 0x172556) or another
//!    113 replaces it: the `ms` is not honoured. The demo turns the neck and head toward the point
//!    (`apply_look`), the body untouched.
//!  - **115, an aim** (0x171eeb, FUN_001201b0): the same into the aim target (char+0x684..), which
//!    feeds the guns' aim point (FUN_0011f840): the held character's gun is aimed at it.
//!  - **111, fire** (0x17230c): with its first value set, both guns' fire request (weapon+0x224 bit
//!    2, the bit CT_FIRE_WEAPON sets) is set. The request lives one weapon update (FUN_0022f770
//!    clears it after the fire loop), so holding fire takes it set again every tick: 0x172494, a
//!    method of the controller's second interface that sets both guns' flag for a record of code
//!    111, is that (no caller found: that it is called each tick is inferred), and the fire stops
//!    when the event does. (The weapon update clears the request while the cutscene bit is set,
//!    0x22f003.) Here: the character fires at its aim point until the script stops. Unfilmed (m05_a
//!    only).
//!
//! The end of a script (FUN_00174bd0 -> the engine's stop -> each event's end callback 0x1724f0, in
//! the event list's order: time order, the file's among equal times, as `Script::parse` sorts them
//! and all 179 files are written; play_script.rs `end_pass`): 105 ends the scripted walk where the
//! character stands (`Walk::clear`), 113 and 115 release their target, 100, 104, 119 and the rest
//! do nothing (a 111's held trigger is let go here at once: the demo's AI takes the gun).
//!
//! Test hooks: BF_SCRIPT_LOG=1 prints each clip (started, missing from the model, over or dropped),
//! look and aim (what it looks at, released), 111 and the end pass; BF_BODY_LOG=1 prints, each half
//! second while a character is looking, the head's place, its turn and goal, and the animation's own
//! head direction (and, the first time, the head's forward axis and aim record), and as a clip starts
//! the head's height in it against the idle's; BF_NO_SCRIPT_BODY=1 (play_script.rs)
//! leaves the four codes logged only; BF_SCRIPT_CAM (play_script.rs) puts a camera of the test's own
//! on a character the script's cameras don't show.

use bf_viewer::bf::character::{Character, Game};
use bf_viewer::bf::character_type::Aim;
use bf_viewer::bf::face::HEAD_BONE;
use bf_viewer::bf::gscr::ClipPlay;
use bf_viewer::bf::locomotion;

use super::enemies::Scripted;
use super::*;

/// The head's aim controller (the motion set's `<aim h_07e97698="3" h_08f36eec=Neck effector-bone=Head
/// set-orientation damping="0.5">`: Brutus's starts at Neck1; `Aim`) follows its target with the
/// record's damping, 0.5 in all four squad sets. What it means inside the controller isn't read:
/// here it is the share of the remaining turn taken each game frame (`GAME_FRAME`, 1/30 s), a guess;
/// take02 has Tex's head in its final pose within 0.5 s of the 113 (hit v 28.77, the pose seen at v
/// 29.3). This is the value for a model with no record.
const HEAD_DAMPING: f32 = 0.5;
/// The motion set's `<aim>` slot of the head (the squad's four have 0, the right arm's, 2, the left's,
/// and 3, the head's: FUN_0011f720(3) makes the controller the look target feeds).
const HEAD_SLOT: i64 = 3;
/// How far the head turns from the body's facing at most (yaw, both ways) and how far it tips up
/// and down: a human neck's, a guess (the skeleton's own limits aren't read). A look point more than
/// ~123 degrees behind is put straight ahead before this (`BEHIND`), so the limit decides the 75 to
/// 123 degrees between.
const HEAD_YAW_LIMIT: f32 = 75.0 * std::f32::consts::PI / 180.0;
const HEAD_PITCH_UP: f32 = 45.0 * std::f32::consts::PI / 180.0;
const HEAD_PITCH_DOWN: f32 = 50.0 * std::f32::consts::PI / 180.0;
/// FUN_0011fd90: a look point whose direction from the head makes a dot product with the facing
/// under this (-0.55, the comparison at its end; ~123 degrees) is behind the face, and is replaced
/// by the point `AHEAD` m along the facing (its 3.0).
const BEHIND: f32 = -0.55;
const AHEAD: f32 = 3.0;

/// A script's clip playing on a character (code 104; `Body::clip`).
#[derive(Clone, Debug)]
pub struct Clip {
    /// the event's fields (`UserEvent::clip`)
    pub play: ClipPlay,
    /// seconds into it, at its own rate (the player's +0x38 time)
    time: f32,
    /// the layer has been asked for (the clip is found on the model and on the stack)
    started: bool,
}

impl Clip {
    /// A clip to play from its start.
    pub fn new(play: ClipPlay) -> Clip {
        Clip { play, time: 0.0, started: false }
    }
}

/// What a 113 or 115 looks or aims at: the event's second entity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// a character, by the name the level's triggers know it by (`Player::trigger_name`): the look
    /// point is its position plus `offset`, its head's place less its position as it was when the
    /// event ran (FUN_001200d0: +0x654..+0x65c, for a target of object type 3)
    Unit { name: u32, offset: Vec3 },
    /// any other object (a barrel): where it was, with no offset
    At(Vec3),
}

/// A look or aim target and where it is now (set each frame by `resolve`, None when the target
/// isn't in the world: the head's controller then has nothing to follow).
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub target: Target,
    pub point: Option<Vec3>,
}

/// A character's state from its script's events (`Player::body`).
#[derive(Clone, Debug, Default)]
pub struct Body {
    /// the clip a 104 started, until it ends or the character's motion changes
    pub clip: Option<Clip>,
    /// the look target of a 113 (char+0x64c), until the script stops or another 113 replaces it
    pub look: Option<Seen>,
    /// the aim target of a 115 (char+0x684), the same
    pub aim: Option<Seen>,
    /// both guns' fire request is held (a 111), until the script stops
    pub fire: bool,
    /// how far the head is turned from where the animation holds it, (yaw, pitch) in radians
    turn: Vec2,
    /// the head bone's forward axis in its own frame (the local axis that points most along the
    /// body's facing in the idle pose), found at the first look
    forward: Option<Vec3>,
    /// the log's clock
    logged: f32,
}

/// Where a character's body is: its position, raised by its jump height (what the game's object
/// transform gives, FUN_001200d0's origin of a target's head offset).
fn origin(u: &Player) -> Vec3 {
    u.position + Vec3::Y * u.height
}

/// A character's head in the world (the head bone in the pose last stepped, under the character's
/// own placement): None without a model, a head bone or a pose.
pub fn head_world(u: &Player) -> Option<Vec3> {
    let l = u.loaded.as_ref()?;
    let head = l.model.bones.iter().position(|&b| b == HEAD_BONE)?;
    let root = Mat4::from_rotation_translation(Quat::from_rotation_y(u.yaw), u.position + Vec3::Y * (u.height + u.lift_now));
    Some(root.transform_point3(u.last_world.get(head)?.w_axis.truncate()))
}

/// A target character's head point less its position, as FUN_001200d0 stores it when a 113 or 115
/// names a character (the head's node [target+0x3e8]+0x38.. less the object's position); the
/// follow camera's pivot height when there is no pose yet.
pub fn head_offset(u: &Player) -> Vec3 {
    head_world(u).map_or(Vec3::Y * u.head_height, |h| h - origin(u))
}

/// Each frame, before the characters step: where the look and aim targets are now. A character
/// target is its position plus the offset the event stored; one not in the world has no point (the
/// game's controller follows a released or missing object nowhere). A level object stays where the
/// event found it.
fn resolve(mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    let wants = |u: &Player| u.body.look.is_some() || u.body.aim.is_some();
    if !wants(&player) && !squad.0.iter().any(wants) {
        return;
    }
    let places: Vec<(u32, Vec3)> = std::iter::once(&*player).chain(squad.0.iter())
        .filter(|u| u.trigger_name != 0 && !u.absent && !u.stand_in).map(|u| (u.trigger_name, origin(u))).collect();
    let point = |t: Target| match t {
        Target::Unit { name, offset } => places.iter().find(|p| p.0 == name).map(|p| p.1 + offset),
        Target::At(at) => Some(at),
    };
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        for seen in [&mut u.body.look, &mut u.body.aim].into_iter().flatten() {
            seen.point = point(seen.target);
        }
    }
}

/// The resolving of targets, between the triggers' frame (the script's events) and the characters'
/// step.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, resolve.after(doors).before(update_player).run_if(in_state(AppState::Playing)));
}

/// The clip a script's 104 asked for, as the layer stack's next request (play.rs `step_player`
/// takes it in place of an enemy's own motion): None when there is none, when the model has no
/// clip by that name (logged once, dropped), when the character's motion has changed (it walks,
/// jumps, crouches: dropped; a clip that lands on a character already doing so never starts), or
/// when it ends (a clip that isn't a loop runs its own length, `ms` being no end). `dt` is the
/// frame's.
pub fn clip_step(p: &mut Player, l: &Loaded, game: &Game, dt: f32) -> Option<Scripted> {
    let name = unit_name(p);
    let log = std::env::var("BF_SCRIPT_LOG").is_ok();
    // (the stick or an action: the motion system's next request replaces what the nodes play)
    let moves = p.move_input.length() > 0.1 || !matches!(p.action, Action::None);
    let now = p.sim_time;
    let c = p.body.clip.as_mut()?;
    let Some(index) = l.model.anims.iter().position(|a| a.name == c.play.hash) else {
        if log {
            println!("t {now:.2}: {name}: the clip {} isn't in its animation set: skipped", c.play.name);
        }
        p.body.clip = None;
        return None;
    };
    // (a 104 that lands on a character already on the move is dropped before it starts a layer, not
    // after one frame of it: its next motion request would have replaced it at once)
    if moves {
        if log {
            println!("t {now:.2}: {name}: the clip {} {}: its motion changed", c.play.name, if c.started { "ends" } else { "is not played" });
        }
        p.body.clip = None;
        return None;
    }
    let length = l.model.anims[index].duration;
    // (FUN_00233d40, the player's end: the mode 0xef2532de, the data's 1 (and 4), loops; 0xf9d40e62, 0
    // (and 3), plays once and ends; 0x0ea20ad9, 2 (and 5), ping-pongs, and 3-5 play from the end
    // backwards (FUN_00233f80): the data has 0 and 1, the rest play as once)
    let looping = c.play.mode % 3 == 1;
    if c.started {
        c.time += dt * c.play.rate;
    }
    if !looping && c.time >= length {
        if log {
            println!("t {now:.2}: {name}: the clip {} ends ({length:.3} s at rate {})", c.play.name, c.play.rate);
        }
        p.body.clip = None;
        return None;
    }
    let (first, rate, ease) = (!c.started, c.play.rate, c.play.ease);
    if first {
        c.started = true;
        if log {
            println!("t {now:.2}: {name}: plays {} ({length:.3} s, rate {rate}, eased in over {ease} s{})", c.play.name, if looping { ", looping" } else { "" });
        }
        // (a clip begun again while it is the one playing starts afresh. A script's own layer of it goes
        // back to its first frame in place, with no fade: #443's takes of m01_brutus_idle, looped, show
        // the pose popping at every lap from the second (23 of 23 over take01 and take02; none at the
        // first), no blend over the ease. The demo's pop is the milder one: the game's is a big jump of
        // the arms in with a drift back over about a second, which going back to the first frame doesn't
        // give (the tester's measure; not explained). Why the game doesn't fade isn't traced: a guess is
        // that the attach, 0x1721ca -> FUN_00234190, resets the animation record the model already has for
        // that clip (found by its hash, FUN_0023c4e0) and has no second animation to fade from. Any other
        // layer of that clip, the gait's own, gets a new one that fades in as before)
        match p.layers.last_mut() {
            Some(top) if top.clip == index && top.script => top.time = 0.0,
            Some(top) if top.clip == index => p.enemy.restart = true,
            _ => {}
        }
        if std::env::var("BF_BODY_LOG").is_ok() {
            log_head_heights(p, l, game, index);
        }
    }
    Some(Scripted { clip: index, once: !looping, rate, by_root: false, ease: Some(ease) })
}

/// BF_BODY_LOG, as a clip starts: the head's height in the model's frame over the clip's length, a
/// row of its own seconds, against the standing idle's at its start: the stoop of e34's Brutus as a
/// number (the pose the nodes end at once the ease is done, and what the take shows by then).
fn log_head_heights(p: &Player, l: &Loaded, game: &Game, index: usize) {
    let Some(head) = l.model.bones.iter().position(|&b| b == HEAD_BONE) else { return };
    let at = |clip: usize, t: f32| l.model.world(&l.model.pose(game, clip, t, None, 0.0))[head].w_axis.y;
    let length = l.model.anims[index].duration;
    let row: Vec<String> = [0.0, 1.0, 2.0, 3.0, 5.0, 8.0].into_iter().filter(|&t| t < length).map(|t| format!("{t:.0} s {:.3}", at(index, t))).collect();
    println!("{}: the head's height in its model's frame in the clip: {}; the standing idle's, at its start: {}", unit_name(p), row.join(", "),
             l.clips.loco.idle.map_or("none".to_string(), |i| format!("{:.3}", at(i, 0.0))));
}

/// The smoothstep the transition's weight is eased by (0x280330: w x w x (3 - 2 w)).
pub fn smoothstep(w: f32) -> f32 {
    let w = w.clamp(0.0, 1.0);
    w * w * (3.0 - 2.0 * w)
}

/// The yaw (about +Y, left positive) of a direction in the model's frame, which faces -Z.
fn yaw_of(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}

/// The pitch (up positive) of a direction.
fn pitch_of(d: Vec3) -> f32 {
    d.y.clamp(-1.0, 1.0).asin()
}

/// The bones the head's aim controller turns, the lowest first: from the record's first bone (Bip01
/// Neck, Brutus's Neck1) down the skeleton to its effector, the head (FUN_00266540 takes at most four);
/// for a model with no head record, the head and the bone it hangs from (a guess: the game makes no
/// controller there). Empty for a model without a head bone.
fn head_chain(model: &Character, aim: Option<&Aim>) -> Vec<usize> {
    let effector = aim.map_or(HEAD_BONE, |a| a.effector);
    let Some(head) = model.bones.iter().position(|&b| b == effector) else { return vec![] };
    let mut chain = vec![head];
    let mut at = head;
    while chain.len() < MAX_CHAIN {
        // (not the root: a bone hung straight from it has no neck to share the turn)
        let Some(up) = model.parent[at].filter(|&p| model.parent[p].is_some()) else { break };
        chain.push(up);
        if aim.is_none_or(|a| model.bones[up] == a.bone) {
            break;
        }
        at = up;
    }
    chain.reverse();
    chain
}

/// FUN_00266540 refuses a chain of more than four bones (`4 < count`: it returns false).
const MAX_CHAIN: usize = 4;

/// The head bone's local axis that points most along the body's facing (-Z) in `pose`: the "front"
/// of the head, found from the standing idle (the animator's head looks ahead there).
fn head_forward(model: &Character, pose: &[(Quat, Vec3)], head: usize) -> Vec3 {
    let world = model.world(pose);
    let r = Mat3::from_mat4(world[head]);
    let along = |a: &Vec3| (r * *a).normalize_or_zero().dot(Vec3::NEG_Z);
    [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z]
        .into_iter().max_by(|a, b| along(a).total_cmp(&along(b))).unwrap_or(Vec3::NEG_Z)
}

/// A 113's look (FUN_0011fd90 -> the head's aim controller) on the character's pose: the neck and
/// head turned toward the look point, `Body::turn` easing there at the controller's damping
/// (`HEAD_DAMPING`) and back to the animation's head once the target is released. Run after the
/// body's own aim, before the face. `pose` is the model's local pose this frame.
pub fn apply_look(p: &mut Player, l: &Loaded, game: &Game, pose: &mut [(Quat, Vec3)], dt: f32) {
    let looking = p.body.look.and_then(|s| s.point);
    if looking.is_none() && p.body.turn == Vec2::ZERO {
        return;
    }
    // (the head's aim record of its type's motion set: the bones it turns and its damping)
    let aim = game.character_type(p.kind).and_then(|t| game.motion_sets.get(&t.motion_set)).and_then(|m| m.aims.iter().find(|a| a.slot == HEAD_SLOT));
    let chain = head_chain(&l.model, aim);
    let Some(&head) = chain.last() else { return };
    if p.body.forward.is_none() {
        p.body.forward = Some(match l.clips.loco.idle {
            Some(idle) => head_forward(&l.model, &l.model.pose(game, idle, 0.0, None, 0.0), head),
            None => Vec3::NEG_Z,
        });
        if std::env::var("BF_BODY_LOG").is_ok() {
            let r = Mat3::from_mat4(l.model.world(&l.model.pose(game, l.clips.loco.idle.unwrap_or(0), 0.0, None, 0.0))[head]);
            println!("{}: the head's forward axis {:?} (the idle's head axes in the model: x {:.2} y {:.2} z {:.2}); its aim record {}, the chain {:?}", unit_name(p),
                     p.body.forward, r.x_axis, r.y_axis, r.z_axis,
                     aim.map_or("none: the head and its parent".to_string(), |a| format!("slot {} h_{:08x} to h_{:08x}, damping {}", a.slot, a.bone, a.effector, a.damping)),
                     chain.iter().map(|&b| format!("h_{:08x}", l.model.bones[b])).collect::<Vec<_>>());
        }
    }
    let forward = p.body.forward.unwrap_or(Vec3::NEG_Z);
    let world = l.model.world(pose);
    let head_at = world[head].w_axis.truncate();
    let now = world[head].transform_vector3(forward).normalize_or(Vec3::NEG_Z);
    let mut goal = Vec2::ZERO;
    if let Some(point) = looking {
        // the model's frame: the root where the character stands, turned by its heading
        let root = Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.position + Vec3::Y * (p.height + p.lift_now));
        let mut at = root.inverse().transform_point3(point);
        // FUN_0011fd90: a point behind the face is put 3 m straight ahead
        let facing = Vec3::NEG_Z;
        if (at - head_at).normalize_or_zero().dot(facing) < BEHIND {
            at = head_at + facing * AHEAD;
        }
        let want = (at - head_at).normalize_or(facing);
        let (yaw, pitch) = (yaw_of(now), pitch_of(now));
        // (the head's final direction stays inside the neck's range)
        let yaw_to = (yaw + wrap_angle(yaw_of(want) - yaw)).clamp(-HEAD_YAW_LIMIT, HEAD_YAW_LIMIT);
        let pitch_to = pitch_of(want).clamp(-HEAD_PITCH_DOWN, HEAD_PITCH_UP);
        goal = Vec2::new(wrap_angle(yaw_to - yaw), pitch_to - pitch);
    }
    let k = 1.0 - aim.map_or(HEAD_DAMPING, |a| a.damping).clamp(0.0, 1.0).powf(dt / GAME_FRAME);
    p.body.turn += (goal - p.body.turn) * k;
    if looking.is_none() && p.body.turn.length() < 1e-3 {
        p.body.turn = Vec2::ZERO;
        return;
    }
    let heading = yaw_of(now) + p.body.turn.x;
    locomotion::turn(&l.model, pose, &chain, Vec3::Y, p.body.turn.x);
    locomotion::turn(&l.model, pose, &chain, Vec3::new(heading.cos(), 0.0, -heading.sin()), p.body.turn.y);
    if std::env::var("BF_BODY_LOG").is_ok() && p.sim_time - p.body.logged >= 0.5 {
        p.body.logged = p.sim_time;
        let at = Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.position + Vec3::Y * (p.height + p.lift_now)).transform_point3(head_at);
        println!("t {:.2}: {}: the head at ({:.2}, {:.2}, {:.2}) is turned {:+.1} deg across and {:+.1} up (goal {:+.1}, {:+.1}) from the animation's, which looks {:+.1} across and {:+.1} up; the body faces {:+.1}",
                 p.sim_time, unit_name(p), at.x, at.y, at.z, p.body.turn.x.to_degrees(), p.body.turn.y.to_degrees(), goal.x.to_degrees(), goal.y.to_degrees(),
                 yaw_of(now).to_degrees(), pitch_of(now).to_degrees(), p.yaw.to_degrees());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The transition's easing: 0 at 0, 1 at 1, and flat at both ends (0x280330's w x w x (3 - 2 w)).
    #[test]
    fn smoothstep_is_the_transitions_ease() {
        assert_eq!((smoothstep(0.0), smoothstep(1.0), smoothstep(0.5)), (0.0, 1.0, 0.5));
        assert!(smoothstep(0.1) < 0.1 && smoothstep(0.9) > 0.9);
        assert_eq!(smoothstep(2.0), 1.0);
    }

    /// The yaw and pitch of a direction in the model's frame: -Z is 0, left (-X) is positive, up is
    /// positive.
    #[test]
    fn yaw_and_pitch_of_a_direction() {
        assert!(yaw_of(Vec3::NEG_Z).abs() < 1e-6);
        assert!((yaw_of(Vec3::NEG_X) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((pitch_of(Vec3::Y) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    /// A new clip starts at its own time 0, not yet on the layer stack.
    #[test]
    fn a_new_clip_is_unstarted() {
        let play = bf_viewer::bf::gscr::UserEvent::parse("104, 5, 0, <Sc_w1_idle_cautious>, 1, 0.5, 0, 11633, 0, 0, 1, 0").clip().unwrap();
        let c = Clip::new(play);
        assert_eq!((c.time, c.started, c.play.rate), (0.0, false, 0.5));
    }
}
