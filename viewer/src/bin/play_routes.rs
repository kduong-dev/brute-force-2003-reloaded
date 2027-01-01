//! The squad's routes (#335, the second slice of #242; viewer/docs/nav/squad-on-routes.md "The
//! squad on routes"): the AI squad's follow and its Move To walk routes over the level's world
//! points (bf/nav.rs: `Graph::plan`, FUN_000416a0; `Walker`, FUN_00025730 / FUN_00026d80), and the
//! AI update's three steps on the brain's route that come before its goal (FUN_0001afe0,
//! 0x1b17f-0x1b18b): the route round a friend in the way (FUN_00041870), the catch-up to the own
//! point (FUN_00041ff0) and the 2 s stuck handling (FUN_000426b0). Every function cited is in
//! viewer/docs/code-map/ai.md ("AI"); the reading is todo/242-ai-routes/leads.md §3-§4 with the
//! corrections nav/corrections-to-todo-242.md lists.
//!
//!  - **One route record.** A brain walks one route, brain+0x930: the goal holder's +0x8f0 (the
//!    holder is brain+0x40) that MOVE_OUT's update FUN_00045fa0, PATROL's FUN_0002b490 and
//!    RETURN_HOME's FUN_00034690 hand FUN_00026d80, and the follow's own (FUN_00022130). So the
//!    stuck handling and the blocker route, which the AI update runs on brain+0x930 whatever the
//!    goal, apply to Move To as to the follow (`Router::walker`).
//!  - **The own points** (FUN_0014f860) of the controlled character (the character update keeps
//!    its point while its brain idles under the player: a route to a character ends there) and
//!    of the AI squad and its followers, every frame (`keep_point`).
//!  - **The follow** (#331, play_follow.rs, from play.rs `squad_ai` in FOLLOW and WINGMAN): the
//!    game's follow states, whose chase walks a route to the leader's own point (state 0) and whose
//!    walk to a cover point near him (state 5) another, both through `plan` and `step` here.
//!  - **Move To** (`move_out`, from play_orders.rs): GOAL_MOVE_OUT's route to the cursor's point
//!    (0x45d00), walked at 2 m to its end (FUN_00045fa0).
//!  - **The liquid guard** (play_liquids.rs `burning_ahead`): a safety net only. The game keeps
//!    out of lava by the graph's layout (no point lies over a harmful liquid, nav/lava.md "Lava"),
//!    and the corridor rays pass through liquids; a member whose next step would still go into one
//!    holds there (`shore`).
//!  - **The pace record** (#344, `Router::cap`, `pace_ramp`): the level the move is held to,
//!    starting at a stand and stepping toward the move asked, up and down, with the drops that set
//!    it down for a while (the stuck detours, the way round a friend, the follow's hold, the hard
//!    turn, the door step, the feelers). The walk's direction is the steering target through the
//!    AI's avoidance (play_avoid.rs, the callers').
//!  - **The door step** (#346, `door_step`, FUN_00026820): at a door point whose next entry is a
//!    door point too, the corridor between them blocked, a half-second stand with the feelers off.
//!  - **A held bot's way out** (#869, #933, `walk_held`; a deathmatch's bots only, Reloaded's own): one
//!    whose walk along a route gets it nowhere for a few seconds, held by play.rs's drop stop, at a
//!    liquid's shore or against a wall or an object, is put at its route's current point, as the stuck
//!    rule's third stuck puts it (FUN_000425b0). Not in a frame its body gets on in by itself, for
//!    PASS_OUT of such frames at the most (#970, `got_on`). And the stuck rule's own put starts its
//!    count of stucks at one own point again (#970, `stuck`), where the game's goes on.
//!  - **The ground under a bot's walk** (#915; a deathmatch's bots only, Reloaded's own; viewer/docs/brain/bots.md,
//!    "Stuck at ledges and deck edges"): where the game's walk goes straight on by a test of the walls alone, a bot's
//!    line is tested on the level's ground too, at the plan's first-entry drop (`keep_first`), the look-ahead's skip
//!    (`keep_skipped`) and a point reached (`hold_corner`); and its own point is picked again off its level
//!    (`relevel`) or where it can't walk to it (`unreachable_own`), at a plan that can't go straight on past it
//!    either (`plan_afoot`) or stuck short of it.
//!  - **The walls beside a bot's walk** (#920; a deathmatch's bots only, Reloaded's own; the same page): where the walk
//!    turns short of a point, off the link that was tested, and walls would hold the bot's body on the way on from there
//!    and not from the point, it goes on to the point (`hold_to_link`).
//!  - **On a made map** (#720, Reloaded's own; viewer/docs/nav/made-maps.md) everyone walks by those bots' rules, the
//!    squad and the NPCs too (`bot`): its graph is made from its collision (play_made_nav.rs) and its links are tested by
//!    the same rules, where a level's are its designers', placed clear of drops, liquids and corners.
//!
//! Test hooks: BF_ROUTE_LOG=1 (each plan and why, each point reached, corner held, skip,
//! catch-up, stuck, detour, re-route, warp, hard turn and blocker step of the AI squad's routes;
//! =2 also their own points' changes and the pace level's steps), BF_TEST_WARP=<s>,<who>,<x>,<z>[,<heading>[,<height>]][;...] (the controlled
//! character, `me`, a member, or `npc<n>`, a deathmatch's bot `n` (#869), put on the floor at x, z at time s,
//! facing the heading in degrees, 0 = -z, on the first floor under the height when one is given: the takes' trainer `tp`), BF_TEST_PRISM=1
//! (every character counts as inside one of the level's prisms,
//! brain+0x3c4 bit 10, which the demo doesn't read: the walk's 1 m radius, the dash a run, and
//! FUN_00041870's route round a friend, which only runs then).

use bf_viewer::bf::level::WorldPoint;
use bf_viewer::bf::nav::{self, Dest, Entry, Graph, NoRoute, OwnChange, OwnPoint, Route, Step, Walker};

use super::*;

/// The BF_TEST_WARP hook, after the frame's input and before the characters' step.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, warp_hook.after(read_input).before(update_player).run_if(in_state(AppState::Playing)));
}

/// FUN_000426b0: the time (s) without the squared distance to the current target falling
/// (route+0x1c over 2.0, 0x4267c) that counts as stuck.
const STUCK_AFTER: f32 = 2.0;
/// The stuck test's progress (FUN_000426b0, 0x42760-0x4278f): the squared distance `d2` to the
/// target under the best `best`, or equal to it, is the new best. The demo's one change: a member
/// asking to move (`pushing`) whose distance is its best's to the bit hasn't moved at all, and is
/// no closer. The game's characters aren't held to the bit: its AI has no ledge refusal (its routes
/// jump between a take-off's and a landing's points, FUN_00026520 / FUN_000267b0) and its physics
/// leaves a body pressed into a wall moving; the demo's AI stop (play.rs) puts a body back exactly
/// where it was every frame for "no floor under it" and "a liquid that burns ahead", and for "a
/// drop ahead" when the move is within 17.5 degrees of the edge's normal (under 0.3 of it along
/// the edge, `LEDGE_SLIDE_MIN`) or its slid step isn't ground to stand on: since #539 any other
/// move at a drop takes back only its part over the edge (`ledge_slide`).
/// (#344's review: the tutorial's lava yard, both marines at the edge of a jump's landing,
/// h_0656d0f4, kind 0x1b, 10 m over the route's next point h_03090779, for good and never stuck:
/// the "no floor under it" hold, #539's tester found, never the drop ahead.) Any movement at all
/// is progress when it comes closer, as the game's; but a deathmatch bot's (`bot`) asking to move has to be HEADWAY nearer
/// (#933).
fn progress(d2: f32, best: f32, pushing: bool, bot: bool) -> bool {
    if bot && pushing {
        return d2.sqrt() < best.sqrt() - HEADWAY;
    }
    d2 < best || (d2 == best && !pushing)
}

/// How much nearer (m) to its route's current target than its best a deathmatch bot has to come for the stuck rule to take
/// it as getting on (`progress`, #933). Reloaded's own: the game's rule has no margin, and a body that shakes or slides
/// along a wall it's pressed into comes a hair nearer again and again, which starts the rule's time again each time. On
/// main (e563e976) it ran out only after 4.6 s for a Feral Outcast at a truss's leg (mp6), 6.6 s after the last one for a
/// Seer Slave in mp4's pocket, and 10.8 s into a Fire Hound's going round and round a corner point at mp1, its turn too
/// wide for the point's 0.6 m. The rule's detour then gets most of them away, where `walk_held` would put them on. The
/// slowest walk (1.1 m/s) makes it in a quarter of a second.
const HEADWAY: f32 = 0.25;

/// FUN_000425b0: the point's position + 0.25 m (0x3e800000) up, where the third stuck in a row at
/// one own point puts the character: the route's current entry's point (EAX at 0x42839-0x42857,
/// todo/344-ai-avoidance leads §7), the one it couldn't reach.
const WARP_LIFT: f32 = 0.25;
/// A deathmatch bot's way out of a hold (#869, #933, `walk_held`): walking a route this long (s, the frames it goes added
/// up) without getting HELD_ROOM away from one spot, it's put at its route's current point as the stuck rule's third stuck
/// puts a character (`put_at`). Reloaded's own rule. The stuck rule alone is slow to get a bot out: it needs three stucks
/// of STUCK_AFTER each in a row at one own point, and its time starts again with each new goal's route and each re-plan
/// (GOAL_ATTACK's every 4 s). A little over STUCK_AFTER, so the stuck rule plans its first detour before. The count isn't
/// begun again for that detour, though, so a bot still at the spot as its stand ends is put 0.2 to 0.7 s later, just as it
/// sets off (8 of the 36 puts in 132 matches; 7 more came in the stand itself, the legs still going:
/// viewer/docs/brain/bots.md, "Held at a wall, a truss or a shore"). Since #970 not in a frame its body gets on in (`got_on`),
/// for PASS_OUT of such frames at the most.
const HELD_OUT: f32 = 2.5;
/// How long (s) one walks on at a spot of a made map before its route is planned again from its own point (#720, Reloaded's own,
/// `walk_held`): longer than it takes to come out of a turn at a corner (0.9 s right round, half of it for a right angle), and
/// time enough left before it is put on at HELD_OUT to get there by itself.
const HELD_AGAIN: f32 = 0.5;
/// How far (m, across) from where a hold began a bot still counts as held there. Reloaded's own: a body pressed into a wall
/// shakes by up to 0.13 m or slides along it at 0.05 to 0.1 m/s (mp4, mp6, mp1), and the slowest walk, Edward Kingman's
/// 1.1 m/s, is out of it in half a second. Not a metre, #869's for the drop stop alone: a bot turning about at a corner can
/// be 2.6 s within that and still get on.
const HELD_ROOM: f32 = 0.5;
/// How near (m, across) the spot where it was held on the straight way to a character a bot is there still (`no_way`,
/// #933). Reloaded's own.
const NO_WAY_ROOM: f32 = 1.0;
/// How far (m) from where that way went the character is when the way to him is another one (`no_way`, #933): as far as one
/// a hunt left alone moves to be taken up again (#939, play_bot_hunt.rs MOVED). Reloaded's own.
const NO_WAY_MOVED: f32 = 2.0;
/// Holds more than this far apart (s) are separate ones: longer than the stand a detour or a re-route makes between
/// them (DETOUR_HOLD, REROUTE_HOLD, and the pace level's step back to a walk). Reloaded's own.
const HELD_GAP: f32 = 2.0;
/// The slowest its legs go (m/s) in a frame a hold counts: a bot standing at a lip drifts over it (0.015 m/s on mp6's
/// bridge) and has the drift undone each frame, which isn't being held, even with its move still asked (a detour's stand,
/// its pace level 1); a walk or a run is far over it. Since #970 also the speed a body gets on at (`got_on`). Reloaded's own.
const HELD_SPEED: f32 = 0.5;
/// How long (s, the frames it goes added up) a bot whose count has come up is passed over at the most while its body gets on
/// (#970, `walk_held`): a body held again meanwhile is put then, and one that goes on turning about within PASS_ROOM of where
/// it was first passed over, when this is up. Reloaded's own: longer than the slowest walker takes to get PASS_ROOM away
/// (Edward Kingman, 0.80 to 0.87 s in replays of #970's match logs, 1.04 s from his slowest start), so he isn't put as he
/// walks off, and short enough that HELD_OUT and this together stay under 4 s.
const PASS_OUT: f32 = 1.25;
/// How far (m, across) from where it was first passed over a bot is due still (#970): past that it has walked off and its count
/// is over. Reloaded's own: the bodies #970's logs found held again were within 0.4 m of there a second later, those that had
/// walked off 1.3 m or more away 0.6 s later.
const PASS_ROOM: f32 = 1.0;
/// How long (s, frames in a row) the stop at an edge (play.rs's ground loop) may take back the whole of a deathmatch bot's
/// moves on its route before the way on is looked at again from where it stands (#943, `leave_edge`). Reloaded's own: a
/// bot turning on the spot to its next point has come 100 degrees round by then (`move_turn`'s 200 degrees a second), so a
/// stop on the way round an ordinary corner is mostly over, and the stuck rule's 2 s and HELD_OUT are far off yet.
const EDGE_OUT: f32 = 0.5;
/// How long (s) a deathmatch bot's walk may hold it at one spot beside a teleporter pad's plate, counted by the place (`Hold::count`) and so whatever holds it there, before its way is
/// planned again from there; that long again, and it takes that pad as its way out (#944, `leave_plate`). Reloaded's own: EDGE_OUT's half a second, so that it's gone well before
/// HELD_OUT's put.
const PLATE_OUT: f32 = 0.5;
/// How long (s) past PLATE_OUT's last time the pad waits for a bot that is still turning to its new way (#944, `leave_plate`). Reloaded's own: a half turn at `move_turn`'s 200 degrees
/// a second.
const PLATE_TURN: f32 = 0.9;
/// How near (m, past its box) a teleporter pad's plate a bot is beside it (#944, `beside`). Reloaded's own: of the places where bots put down behind the arenas' pads were held for 2 s
/// by the plate's side, a pillar of its arch or the rock round it, the farthest is 1.95 m from the plate ((-62.0, 14.4), by mp3's pad at (-59.6, 16.0)).
const PLATE_NEAR: f32 = 2.5;
/// A deathmatch bot's own point is off its level (#915, `level_off`, `relevel`) more than this far (m) under the bot's
/// position less OWN_DROP: the own point upkeep's bound for its widest search (FUN_0014f860, 2.5 at [0x3a5044]; bf/nav.rs
/// `OWN_FAR_UP`), here the bound past which Reloaded's own pick takes over from it...
const LEVEL_BELOW: f32 = 2.5;
/// ...or more than this far (m) over it (FUN_0014f860, -1.5 at [0x3a52f4]; bf/nav.rs `OWN_FAR_DOWN`)...
const LEVEL_ABOVE: f32 = 1.5;
/// ...the position's y less this (m), as the upkeep measures it (FUN_0014f860, [0x3a5028]; bf/nav.rs `OWN_DROP`)...
const OWN_DROP: f32 = 0.25;
/// ...for over this long (s): the upkeep's widest search waits as long on its timer +0x254 (FUN_0014f860, [0x3a4f78];
/// bf/nav.rs `OWN_DEEP_AFTER`), so it has had its turn first.
const LEVEL_AFTER: f32 = 1.0;
/// How long (s) a deathmatch bot may be somewhere off its own point's level with no point it can walk to, on any level, before it's put at its own
/// point (#942, `relevel`, `nowhere_to_walk`). Reloaded's own: three looks, LEVEL_AFTER apart. In mp6's pit bots of db880acb stood up to 25 s, and
/// the stuck rule's three stucks took 10 to 22 s to put one that walked at its side.
const STRANDED_OUT: f32 = 3.0;
/// The reach (m, 3D) of the points a deathmatch bot's own point may be picked again from (#915, `walkable_point`):
/// FUN_0004c2e0's look (bf/nav.rs `Graph::visible_near`), the valid points of the world's list within it by distance, the
/// first its ray reaches: its filter FUN_00020100(0, 20.0, FLT_MAX)...
const WALK_NEAR: f32 = 20.0;
/// ...and its ray's length, the distance + this (m) at most (0x3a5008)...
const WALK_SLACK: f32 = 2.0;
/// ...and of those in sight at most this many asked whether the bot can walk to them (play_nav.rs `body_way`): the own
/// point upkeep's widest search tries the 6 nearest (FUN_0014f5c0's fifth argument, bf/nav.rs `OWN_TRIES`). Reloaded's
/// own bound on the ground tests' cost.
const WALK_TRIES: usize = 6;
/// The points nearest a deathmatch bot, on whatever level and in sight or not, that are asked whether it can walk to them before it counts as having
/// nowhere to go (#942, `nowhere_to_walk`): twice WALK_TRIES, as these are asked at most once a second. Reloaded's own.
const STRANDED_TRIES: usize = 2 * WALK_TRIES;
/// The reach (m, across) of the floors whose points a character on a made map may take for its own's (#720,
/// `walkable_point`): over a block's side (4 m) every way. Reloaded's own.
const MADE_AFOOT: f32 = 6.0;
/// How far (m, across) from a place off a made map's graph the last point of a Move To there may be (#720, `off_graph`), and how far off
/// it whoever goes to it straight away (`straight_to`): a straight way of 40 m takes the exact test 0.8 ms. Reloaded's own.
const LAST_LEG: f32 = 40.0;
/// How soon (s) the straight way to such a place is looked at again (#720, `direct`), and how far (m) it may have gone since the frame
/// before for the last look to hold, further than anyone runs in one. Reloaded's own.
const DIRECT_AGAIN: f32 = 0.5;
const DIRECT_JUMP: f32 = 2.0;
/// How far (m, across) from a made map's ground a character is up on something with no ground of the graph's, and not against a wall or
/// on a crate beside it (#720, `toward`): as far as one looks for its own point first (bf/nav.rs MADE_OFF). Reloaded's own.
const OFF_GROUND: f32 = 1.5;
/// The ways round such a place the nearest point is looked for in, each asked for a straight way to it. Reloaded's own.
const LAST_WAYS: usize = 16;
/// How often a Move To that goes straight looks for its way anew, each time it has come onto another part of the graph (#720,
/// `move_out`): with no end to it one whose place lies between two ledges would go from the one to the other for good. Reloaded's own.
const STRAIGHT_TURNS: u8 = 3;
/// How far (m, across) from a place its Move To is there, at a route's end (nav::ARRIVE) as at a straight walk's (play_orders.rs
/// MOVE_OUT_ARRIVE), with a frame's step to spare; and how much higher or lower it may stand: one on a bridge isn't at a place
/// under it. Reloaded's own.
const THERE: f32 = nav::ARRIVE + 0.1;
const THERE_HIGH: f32 = 2.5;
/// FUN_00042280's grace after a detour (route+0x1c = -20.0, 0xc1a00000) and FUN_00042490's after
/// a re-route (-5.0, 0xc0a00000). As read, FUN_000426b0 sets route+0x1c to 0 on every update the
/// pace level is under 2, and both set it to 1 for a while (below), so the grace is only the
/// level's.
const DETOUR_GRACE: f32 = -20.0;
const REROUTE_GRACE: f32 = -5.0;
/// The pace level ([brain+0x1a8]+0, `Router::cap`: 1 stand, 2 walk, 3 run, 4 dash), which
/// FUN_0004d970's move is held to (`pace`), set down with its timer (+0x28, FUN_000124f0) for
/// this long (s): FUN_00042280's detour 1 for 1.0, FUN_00042490's re-route 1 for 1.5,
/// FUN_00041870's route round a friend at most 3 for 0.5 and its wait 1 for 0.5 (the follow's
/// hold, state 2, is play_follow.rs's HOLD_STAND). The ramp climbs back once the timer runs out
/// (`ai_update`).
const DETOUR_HOLD: f32 = 1.0;
const REROUTE_HOLD: f32 = 1.5;
const BLOCKER_RUN: f32 = 0.5;
/// The pace level's top, the dash (FUN_00058b10's level 4).
pub const NO_CAP: i32 = 4;
/// The pace ramp's step (s, the record's +0x20, FUN_00058670 each AI frame): 0.17 (0x3e2e147b)
/// for a squad brain (brain+0x3c4 bit 8) in FOLLOW or WINGMAN (brain+0x58 1 or 4), or any brain
/// whose alert state brain+0x770 is set (#434, `fast_pace`), 1.0 (0x3f800000) for any other. Run out, its timer lets the level step one
/// notch toward the move asked, up (FUN_000589b0 to 2, FUN_00058a60 to 3, FUN_00058aa0 to 4) or
/// down (FUN_00058b10 to 3, FUN_00058aa0 to 2, FUN_00058a20 to 1), and starts again at the step
/// (PACE_STAND for the step down to 1): a member of the follow climbs from a stand to the dash in
/// 0.34 s, one on a Move To in 2 s.
const PACE_STEP_SQUAD: f32 = 0.17;
const PACE_STEP: f32 = 1.0;
/// The pace record's timer at the brain's init (FUN_00058530: the level 1, the timer 0.3 s,
/// 0x3e99999a, running) and after the step down from a walk to a stand (FUN_00058a20).
const PACE_STAND: f32 = 0.3;
/// The pace record's two distances (m, +0xc and +0x10), which FUN_00058670 sets each AI frame with
/// the step: a squad brain in FOLLOW or WINGMAN, or an alerted one, 2.7 (0x402ccccd) and 4.0 (0x40800000)...
const PACE_WALK_SQUAD: f32 = 2.7;
const PACE_RUN_SQUAD: f32 = 4.0;
/// ...any other 3.2 (0x404ccccd) and 6.0 (0x40c00000), a squad member on a Move To among them
/// (`pace_near`: a walk within the first of the route's end, at most a run within the second).
const PACE_WALK: f32 = 3.2;
const PACE_RUN: f32 = 6.0;
/// FUN_000587d0, the pace at a corner (`corner_pace`): the cosine between the way to the current
/// point and the leg after it under this (0x3a4ff0, about 84 degrees) is a sharp corner, a walk...
const CORNER_SHARP: f32 = 0.1;
/// ...under this (0x3a5280, about 69 degrees) a notch under the move asked...
const CORNER_BENT: f32 = 0.365;
/// ...and a gentler one a walk only while the character's move is off the way to the point (their
/// cosine under this, 0x3a5038, about 53 degrees)...
const CORNER_OFF: f32 = 0.6;
/// ...within this of it (m, 3D: 5.76, 0x3a527c, its square)...
const CORNER_NEAR: f32 = 2.4;
/// ...each with the pace record's timer at this (s, 0x3fc00000), so the ramp climbs back after it.
const CORNER_HOLD: f32 = 1.5;
/// FUN_0004c530 / FUN_0004c480: a direction across shorter than this squared (0x3a4ffc) has none
/// (the corners' pace here; play_follow.rs `turn_check`).
pub(super) const FLAT_MIN: f32 = 1.192_092_9e-7;
/// FUN_0001ad50 (the AI update at 0x1b16b, after the ramp): a route walker at a run or a dash
/// turning faster than this (rad/s, the character's +0x488)...
const HARD_TURN: f32 = 2.5;
/// ...for over this long (s, brain+0x35c counting it) drops to a walk...
const HARD_TURN_TIME: f32 = 1.0;
/// ...with the pace record's timer at this (s, 0x3f800000).
const HARD_TURN_WALK: f32 = 1.0;
/// The door step (FUN_00026820, `door_step`): with the corridor between the two door points
/// blocked the pace level 1 with its timer at this (s, 0x3f000000)...
const DOOR_STAND: f32 = 0.5;
/// ...and the feelers off for this (s, brain+0x924 = 0x3fc00000); a deathmatch bot's as long where they keep it at an edge
/// (#943, `leave_edge`), at each turn of its wait on a teleporter pad and on its way round one's plate (#944, `step`, `round_plate`).
const DOOR_FEELERS_OFF: f32 = 1.5;
/// FUN_00041870: a friend within 8 m (3D, 64 its square), its pace level under 3, whose own point is
/// the member's current point, its own point or its skipped one, and lying the member's way (the
/// x and z of the two unit directions, to it and to the current point, dot over 0.75).
const BLOCKER_NEAR: f32 = 8.0;
const BLOCKER_DOT: f32 = 0.75;
/// FUN_00041870's flood round it: within 15 m (0x41700000 at the filter's +0x110) of the member's
/// own point, to the route's next point (the filter 0x41070 takes only that one; its inner test
/// 0x262a80 returns 1).
const BLOCKER_FLOOD: f32 = 15.0;
/// FUN_00041870: no way round and the friend a human player's (FUN_00112800): the member waits,
/// counting brain+0x370 by the frame's time; at 7 s in MOVE_OUT it's GUARD (the full change) and
/// asks 12d51a1c (0x41fa2: no block in any chatter file, silent).
const BLOCKER_WAIT: f32 = 7.0;
const LINE_BLOCKED: u32 = 0x12D5_1A1C;

/// A character's route state: its own world point and its brain's route (the fields of the brain
/// the route code reads), kept with the character through the hand-over (`Player::router`).
#[derive(Clone, Debug)]
pub struct Router {
    /// char+0x24c, +0x250 and its timers (FUN_0014f860), wanted from the spawn with its walk on
    /// (FUN_00017b60: +0x250 |= 1 | 4)
    pub own: OwnPoint,
    /// the own point's position, for the hand-over's Move To to it (FUN_0005cc20 sends the
    /// members to the one left's world point)
    pub own_at: Option<Vec3>,
    /// the own point has +0x24 bit 13 (h_09aeb0fa, `WorldPoint::BIT_13`), which adds 0.5 to the character's stealth
    /// score (FUN_00054ec0 at 0x54f42-0x54f6e, play_brain.rs `stealth`; #389); kept with the own point (`keep_point`)
    pub own_hides: bool,
    /// brain+0x930 with brain+0x478 (its target) and +0x9dc (its corner point); None while empty
    pub walker: Option<Walker>,
    /// what the route goes to, as planned (a detour or a re-route plans to it again); still there once the route has
    /// ended (`step`)
    pub dest: Option<Dest>,
    /// the budget (m) its route was searched within, GOAL_ATTACK's approach's (`plan_within`; FUN_0002e800's, DAT_004021a8):
    /// a deathmatch bot's own point picked again plans that route again within it (#943, `plan_again`). None for every other
    /// route, the detour's and the re-route's too (the game sets DAT_004021a8 for the approach's one search alone)
    within: Option<f32>,
    /// MOVE_OUT's route was planned for this order (the point as ordered)
    ordered: Option<Vec3>,
    /// MOVE_OUT goes straight on at the place it was ordered to, on a made map whose graph doesn't lead there from here (#720, `move_out`);
    /// None while it goes by a route. An order starts it anew (play_orders.rs `set`)
    pub(super) straight: Option<Straight>,
    /// the place off a made map's graph it goes straight at, and whether its body gets there so (#720, `direct`): the feelers leave the way
    /// there to it (play_avoid.rs `ground_shown`)
    pub(super) direct: Option<Direct>,
    /// where the character was at its last walk step (FUN_00025870's from), which a deathmatch bot's hunt reads to tell a point it ran past
    /// from one that was behind it (play_bot_hunt.rs, #951)
    pub(super) last: Option<Vec3>,
    /// brain+0x9c0 / +0x9c4: the own point at the last stuck, and how many times in a row since (a deathmatch bot's starts
    /// again after the stuck rule's own put, #970: `stuck`)
    stuck_at: Option<u32>,
    stuck_count: u32,
    /// [brain+0x1a8]+0, the pace level its move is held to, and its timer's time left (s,
    /// +0x2c; 0 run out)
    pub cap: i32,
    cap_left: f32,
    /// the move it asked for ([brain+0x1a8]+4: 1 stand, 2 walk, 3 run, 4 dash; `pace` writes it,
    /// the ramp climbs toward it)
    pub asked: i32,
    /// brain+0x370: seconds waiting behind a friend with no way round
    wait: f32,
    /// a mode change dropped its goal (FUN_00018040's goal reset): the route goes at its next
    /// AI update, where the graph is at hand
    pub stale: bool,
    /// the brain's avoidance fields (play_avoid.rs, #344): the feelers-off timer, the speed
    /// record's timer, char+0x720 as it stands, the characters near it
    pub avoid: avoid::Avoid,
    /// brain+0x1b4: a position of the brain's own the pace goes by instead of the route's end
    /// (FUN_0004d840's first branch, `pace_near`): GOAL_ATTACK's and ATTACK_VARY's approach set it
    /// to where they stop short of the target (FUN_0002e9c0 at holder+0x174, FUN_0002d710 at
    /// holder[0x5d]: #336, play_goals.rs) and clear it when the approach ends; None (zero) else
    pub stop: Option<Vec3>,
    /// The pace record's +0x24 (-1, off, from FUN_00058530): when over 0 it is the length of every
    /// notch's timer in the ramp (FUN_000589e0, FUN_00058a60, FUN_00058ad0 take it over the +0x20
    /// step, `pace_ramp`). ATTACK_FALLBACK's update sets it to 0.1 s each frame (0x31899,
    /// `fallback::STEP_TIME`), so a character falling back climbs to its run in tenths of a second;
    /// the pace near a route's end (FUN_00058590) sets it back to -1 when it forces a walk
    /// (0x585bb, 0x585cb: `end_pace`). Nothing else writes it, so it stays after the goal.
    pub step_time: f32,
    /// a deathmatch bot's hold, counted to HELD_OUT, and a second one begun half that time into it (#869, #933, `walk_held`,
    /// `Hold::count`)
    holds: [Option<Hold>; 2],
    /// where a deathmatch bot stood at its last frame of `walk_held` (m, across), and how fast its body came in that frame,
    /// over all that holds it (m/s; #970, `got_on`)
    stood: Option<(Vec2, Vec2)>,
    /// a deathmatch bot whose count has come up, passed over while its body gets on (#970, `walk_held`): None but for that
    passed: Option<Passed>,
    /// a deathmatch bot's walk was stood short of a liquid that burns this frame (`shore`): held with its legs still,
    /// where any other hold has them going (#933, `walk_held`)
    ashore: bool,
    /// where a deathmatch bot was held on its way straight to a character with its own world point (m, across), while it's
    /// still there, and where that way went (#933, `walk_held`): `no_way`
    no_way: Option<(Vec2, Vec3)>,
    /// the stop at an edge took back the whole of a deathmatch bot's move this frame (play.rs's ground loop, #943), for
    /// `walk_held`, which counts such frames...
    pub at_edge: bool,
    /// ...in a row here (s), while its walk on its route goes: `leave_edge` looks at the way on at EDGE_OUT
    edge: f32,
    /// where `leave_edge` last planned a bot's route again (m, across), while it's within NO_WAY_ROOM of it still: once at
    /// a spot
    edge_tried: Option<Vec2>,
    /// how long (s) a deathmatch bot's own point has been off its level, counted to LEVEL_AFTER (#915, `relevel`)
    pub off_level: f32,
    /// ...and with no point it can walk to at each look, counted to STRANDED_OUT (#942); the time its own point is on its level comes off it
    stranded: f32,
    /// why a route it walks is to be planned again to its destination at its next AI update (`ai_update`), where the graph is at hand: its own
    /// point picked again by `relevel` (#915), a teleporter pad given up (#944, `step`), or a hold on a made map (#720, `walk_held`)
    pub replan: Option<&'static str>,
    /// a teleporter pad a deathmatch bot gave up waiting at (#944, `nav::PadTurn::GivesUp`): its entry, and until when (the simulation clock, s) its
    /// plans leave it out (`search`)
    shut: Option<(u32, f32)>,
    /// whether its brain is a deathmatch bot's (`Brain::is_bot`, #915: `bot`), or its graph a made map's (#720), kept by
    /// `keep_point` each frame before the brains think, for the route code their goals call while the brain is out of the
    /// Player (play_brain.rs `think` takes it out for its update)
    pub bot: bool,
    /// the ground its graph was made from on a made map (#720), None on any other: kept by `keep_point` too, for the
    /// feelers (play_avoid.rs `meets`), which know of no graph
    pub made: Option<std::sync::Arc<bf_viewer::bf::walk_field::Made>>,
}

/// Where a Move To on a made map goes straight (`Router::straight`, #720).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Straight {
    /// the place as ordered, and the part of the graph the character was on when it set out straight for it
    to: Vec3,
    part: Option<u32>,
    /// how many times its way was looked for anew since the order, on another part of the graph (STRAIGHT_TURNS)
    turns: u8,
    /// it goes straight now; else by a route found since
    on: bool,
}

/// The straight way to a place off a made map's graph as last looked at (`Router::direct`, #720).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Direct {
    /// the place its walk is steered at now (a character's hips, as they move)
    pub(super) to: Vec3,
    /// when the way was looked at (`Player::sim_time`), and whether the body gets there
    at: f32,
    pub(super) ok: bool,
}

/// A deathmatch bot's hold (`Router::holds`, #869, #933): the spot (m, across) where it began, how long the bot has gone
/// on walking there (s, the frames it went added up), and when it last did (the simulation clock, s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    at: Vec2,
    held: f32,
    last: f32,
    /// how many times PLATE_OUT of it have been acted on (#944, `leave_plate`)
    tries: u32,
}

/// A deathmatch bot passed over while its body gets on (`Router::passed`, #970): where it was in the first such frame (m,
/// across), the time (s) of the passed-over frames so far, when the last was (the simulation clock, s), and how long (s) its
/// walk had held by the first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passed {
    from: Vec2,
    spent: f32,
    last: f32,
    held: f32,
}

impl Hold {
    /// `holds`, the one that is counted to HELD_OUT and a second, with a frame of `dt` s at `at` and `now` added. A hold is
    /// over once the bot is elsewhere (HELD_ROOM) or it was long ago (HELD_GAP). The second is begun half of HELD_OUT into
    /// the first and goes on in its place when that's over (#933): a body pressed into a wall slides along it, mp1's Edward
    /// Kingman half a metre from where he was first counted in 2 s, and with one spot alone his whole time began again there.
    fn count(holds: [Option<Hold>; 2], now: f32, at: Vec2, dt: f32) -> [Option<Hold>; 2] {
        let on = |h: &Hold| now - h.last <= HELD_GAP && h.at.distance(at) <= HELD_ROOM;
        let [first, second] = holds.map(|h| h.filter(on).map(|h| Hold { held: h.held + dt, last: now, ..h }));
        let new = Some(Hold { at, held: dt, last: now, tries: 0 });
        match first {
            Some(h) => [first, second.or(new.filter(|_| h.held >= HELD_OUT / 2.0))],
            None => [second.or(new), None],
        }
    }
}

impl Default for Router {
    /// A spawned character's: its own point wanted, no route, its pace record as the brain's init
    /// makes it (FUN_00058530: the level 1, a stand, its timer at PACE_STAND, +0x24 at -1).
    fn default() -> Self {
        Router { own: OwnPoint::spawned(), own_at: None, own_hides: false, walker: None, dest: None, within: None, ordered: None, straight: None, direct: None, last: None, stuck_at: None,
                 stuck_count: 0, cap: 1, cap_left: PACE_STAND, asked: 1, wait: 0.0, stale: false, avoid: avoid::Avoid::default(), stop: None, step_time: -1.0, holds: [None; 2],
                 stood: None, passed: None, ashore: false, no_way: None, at_edge: false, edge: 0.0, edge_tried: None, off_level: 0.0, stranded: 0.0, replan: None,
                 shut: None, bot: false, made: None }
    }
}

impl Router {
    /// Whether a route is under way (brain+0x934 set and entries in it).
    pub fn walking(&self) -> bool {
        self.walker.as_ref().is_some_and(|w| w.walking())
    }

    /// FUN_0004e8f0 on its route: the destination and avoid bits it set cleared, the entries gone.
    pub fn drop_route(&mut self, g: &mut Graph) {
        if let Some(mut w) = self.walker.take() {
            w.reset(g);
        }
        self.dest = None;
        self.within = None;
        self.ordered = None;
    }

    /// The pace level set down to `cap` with its timer at `time` s ([brain+0x1a8]+0 and
    /// FUN_000124f0 on its +0x28): the drops (DETOUR_HOLD and the others, the hard turn's, the
    /// door step's, the feelers').
    pub fn set_pace(&mut self, cap: i32, time: f32) {
        self.cap = cap;
        self.cap_left = time;
    }
}

/// `u` given another graph than the one it walked, `old` (#720: a made map's graph made again), or none: what it
/// kept of it, whose points are numbers in that one, given up (its cover point and its route,
/// `follow::taken_off`; its own point), so its follow and its goals start again on the new one. Whether it walks by a
/// bot's rules is its brain's again (`Router::bot`): `keep_point`, which says so of everyone on a made graph, isn't run
/// where there is none.
pub fn new_graph(u: &mut Player, old: Option<&mut Graph>) {
    super::follow::taken_off(u, old);
    u.follow.restart();
    let bot = u.brain.as_ref().is_some_and(|b| b.is_bot());
    u.router = Router { avoid: std::mem::take(&mut u.router.avoid), bot, ..Router::default() };
}

/// FUN_0004d970's move for a route walker that asks for `asked` (2 walk, 3 run, 4 dash): the mode
/// asked goes to the pace record's +4, which the level climbs toward (`ai_update`), and it moves
/// at the lower of the two (the fourth argument set, as every route walker's is): `m.walk` at 2,
/// `m.sprint` at 4 (a run in a prism, BF_TEST_PRISM), and at level 1 the stick stopped (the game
/// scales it to 0.01: a stand). True when it moves.
pub fn pace(m: &mut Player, asked: i32) -> bool {
    m.router.asked = asked;
    let at = asked.min(m.router.cap);
    m.walk = at == 2;
    m.sprint = at >= 4 && !in_prism();
    if at <= 1 {
        m.move_input = Vec2::ZERO;
    }
    at > 1
}

/// Whether `m` has the pace record's fast settings (FUN_00058670, 0x58687-0x586be): a squad brain (bit 8) in
/// FOLLOW or WINGMAN (brain+0x58 1 or 4), **or any brain whose alert state brain+0x770 isn't 0** (0x586aa-0x586bc:
/// it has an identified enemy contact, `Sensor::alerted`; #434): the ramp's PACE_STEP_SQUAD and the distances
/// PACE_WALK_SQUAD and PACE_RUN_SQUAD. A test map NPC set to follow has them as a squad member's (#364: it runs
/// the squad's follow in FOLLOW, so it should climb to the dash as the squad does), one set to fight by its alert
/// state as a brain's; the squad's AI keeps its state at 0 (play_brain.rs `glance`). **A 105's walk puts
/// the brain in mode 7** (FUN_000182c0, play_script_walk.rs), so a squad member walking one has the
/// plain record (the 1.0 s step, 3.2 m / 6.0 m; #337) whatever command mode the demo keeps for it.
fn fast_pace(m: &Player) -> bool {
    (((m.in_squad() || m.follow_set()) && matches!(m.command.mode, brain::Mode::Follow | brain::Mode::Wingman)) && m.script_walk.is_empty()) || m.sensor.alerted()
}

/// FUN_0004d840, the pace near the route's points, which FUN_0004d970 runs after it writes the
/// move asked (`asked`, here `Router::asked`) when its fifth argument is set: MOVE_OUT's update
/// (FUN_00045fa0) sets it, and so do the enemies' route goals (RETURN_HOME, PATROL, PURSUE and
/// GOAL_ATTACK's approach, #336: play_goals.rs); the follow's walk (state 0, FUN_00022130) doesn't
/// (0x22377 pushes 0), nor do its states 5, 6 and 10, so the follow isn't slowed by it. With a
/// position of the brain's own at brain+0x1b4 (`Router::stop`: GOAL_ATTACK's approach sets it to
/// where it stops short of its target, #336; the brain's init, FUN_00016ff0, and the follow's state
/// 10 zero it) the pace goes by the distance across to that, FUN_00058610 as at a route's end, and
/// no corner is looked at. Else, with a route:
///  - FUN_00058610 / FUN_00058590: the distance across from the character to the route's last
///    entry (FUN_00040fc0: its point's position, else its own) within the record's walk distance
///    (+0xc: PACE_WALK, PACE_WALK_SQUAD) with the move asked 2 or more: the move asked 2 and the
///    level at most 2 (+0x24 set to -1 too: not read); else within the run distance (+0x10) with
///    the move asked 3 or more: the move asked 3 and the level at most 3. Take08's Hawk on her
///    Move To went from the dash to a run 5.6 m out and to a walk 2.8 m out (#318; at 10 Hz);
///  - with neither, and an entry after the current one (FUN_000233a0 on both), the corner's
///    (`corner_pace`, FUN_000587d0), whose answer FUN_0004d840 drops.
///
/// FUN_0004d970 then moves at the lower of the move asked and the level (`pace`), so the caller
/// reads both after this. BF_ROUTE_LOG=2 says when the end or a corner slows it.
pub fn pace_near(m: &mut Player, g: &Graph) {
    let (walk, run) = pace_distances(m);
    let me = m.position;
    let moving = avoid::moving(m);
    // (brain+0x1b4 set: by the distance to it alone, 0x4d84c-0x4d86f)
    if let Some(stop) = m.router.stop {
        let off = me.xz().distance(stop.xz());
        let was = (m.router.asked, m.router.cap);
        if let Some(why) = end_pace(&mut m.router, off, walk, run) {
            log_pace(m, why, was, off);
        }
        return;
    }
    let Some(w) = m.router.walker.as_ref().filter(|w| w.walking()) else { return };
    let last = w.entry_at(g, w.entries.len() as i32 - 1);
    let corner = w.entry_at(g, w.index).zip(w.entry_at(g, w.index + 1));
    let r = &mut m.router;
    let was = (r.asked, r.cap);
    let off = last.map_or(f32::MAX, |p| me.xz().distance(p.xz()));
    let why = match end_pace(r, off, walk, run) {
        Some(why) => why,
        None => match corner {
            Some((cur, next)) if corner_pace(r, me, moving, cur, next, walk) => "slows at a corner",
            _ => return,
        },
    };
    log_pace(m, why, was, off);
}

/// The pace near the end of a walk without a route, toward `end` (MOVE_OUT's straight walk on a
/// map without points: the demo's, whose game counterpart, FUN_00045fa0 with an empty route,
/// stands): FUN_00058590 by the distance across to it, as FUN_0004d840 takes it to a route's end
/// (`pace_near`).
pub fn pace_to(m: &mut Player, end: Vec3) {
    let off = m.position.xz().distance(end.xz());
    pace_left(m, off);
}

/// `pace_to` by the way left, `off` m, instead of the straight distance to its end: a squad mate's
/// way round a hummer's hull to its door (#678, play_vehicle_boarding.rs), which is longer than the
/// line through the hull.
pub fn pace_left(m: &mut Player, off: f32) {
    let (walk, run) = pace_distances(m);
    let was = (m.router.asked, m.router.cap);
    if let Some(why) = end_pace(&mut m.router, off, walk, run) {
        log_pace(m, why, was, off);
    }
}

/// The pace record's walk and run distances for `m` (+0xc, +0x10: FUN_00058670's, `fast_pace`).
fn pace_distances(m: &Player) -> (f32, f32) {
    if fast_pace(m) { (PACE_WALK_SQUAD, PACE_RUN_SQUAD) } else { (PACE_WALK, PACE_RUN) }
}

/// FUN_00058590 (from FUN_00058610 with the distance across `off` to the end of the way): within
/// `walk` (or at it) with the move asked 2 or more, the move asked 2 and the level at most 2;
/// else within `run` with the move asked 3 or more, the move asked 3 and the level at most 3. What
/// it did, for the log; None when nothing (FUN_0004d840 then looks at the corner).
fn end_pace(r: &mut Router, off: f32, walk: f32, run: f32) -> Option<&'static str> {
    if off <= walk {
        if r.asked < 2 {
            return None;
        }
        (r.asked, r.cap) = (2, r.cap.min(2));
        r.step_time = -1.0;
        return Some("walks near its way's end");
    }
    if off <= run && r.asked >= 3 {
        (r.asked, r.cap) = (3, r.cap.min(3));
        return Some("runs at most near its way's end");
    }
    None
}

/// BF_ROUTE_LOG=2: the pace near the route's points set the level down (`was` the move asked and
/// the level before), `off` m from the way's end. (The goal asks again each frame, so the move
/// asked is lowered every frame near the end; a change of the level is logged once.)
fn log_pace(m: &Player, why: &str, was: (i32, i32), off: f32) {
    if log_level() >= 2 && m.router.cap != was.1 {
        println!("t {:.2}: {}: {why} (FUN_0004d840): the move asked {} -> {}, its pace level {} -> {} ({off:.1} m off its end)", m.sim_time, unit_name(m), was.0,
                 m.router.asked, was.1, m.router.cap);
    }
}

/// FUN_000587d0 (the pace record, the current entry's position `cur`, the next's `next`), for a
/// character at `me` moving `moving` (FUN_0011e680: its move across, unit; None standing): with
/// the level over 1 and `me` within the walk distance `walk` of `cur` (3D, strictly):
///  - `a` the way from `me` to `cur` and `b` the leg from `cur` to `next`, each across and unit
///    (FUN_0004c530, FUN_0004c480; nothing when either is shorter than FLAT_MIN squared);
///  - their cosine under CORNER_SHARP: the timer at CORNER_HOLD, and with the move asked over 2
///    the level 2 (a walk);
///  - under CORNER_BENT: the timer, and the level at most a notch under the move asked (with the
///    move asked 2 or less, the level 2);
///  - else, the move's cosine with `a` under CORNER_OFF and `me` within CORNER_NEAR of `cur`
///    (3D): as a sharp corner; standing, or moving its way, nothing.
///
/// The move asked is left as it is, so once the timer runs out the ramp climbs back a notch a
/// step (`pace_ramp`). True when it acted (the timer set; FUN_0004d840 drops the answer).
fn corner_pace(r: &mut Router, me: Vec3, moving: Option<Vec2>, cur: Vec3, next: Vec3, walk: f32) -> bool {
    if r.cap <= 1 || cur.distance_squared(me) >= walk * walk {
        return false;
    }
    let flat = |v: Vec3| {
        let d = Vec2::new(v.x, v.z);
        (d.length_squared() >= FLAT_MIN).then(|| d.normalize())
    };
    let (Some(a), Some(b)) = (flat(cur - me), flat(next - cur)) else { return false };
    let cos = a.dot(b);
    if (CORNER_SHARP..CORNER_BENT).contains(&cos) {
        r.cap_left = CORNER_HOLD;
        r.cap = if r.asked <= 2 { 2 } else { r.cap.min(r.asked - 1) };
        return true;
    }
    if cos >= CORNER_BENT && !(moving.is_some_and(|v| v.dot(a) < CORNER_OFF) && cur.distance_squared(me) < CORNER_NEAR * CORNER_NEAR) {
        return false;
    }
    r.cap_left = CORNER_HOLD;
    if r.asked > 2 {
        r.cap = 2;
    }
    true
}

/// The least turn (its cosine, 30 degrees) `walk_turn` looks at: a smaller one takes a dash 0.3 m off its line.
/// Reloaded's own.
const TURN_LEAST: f32 = 0.866;
/// How far (m, across) off its ground a place of the turn may be (`walk_turn`): the body that touches a wall there slides
/// along it. A column of the ground's (0.5 m). Reloaded's own.
const TURN_OFF: f32 = 0.5;

/// A turn on a made map wider than the ground there, taken at a walk (#720, Reloaded's own). The AI's move turns at most 200
/// degrees a second (FUN_00019af0), so at a dash it comes round in a circle of 2.5 m and goes on that far beside the line
/// it turned for. The levels' points and corridors were placed for it, and their buildings are prisms, in which the
/// AI runs at most and closes to 1 m of each point (FUN_0004cb60, brain+0x3c4 bit 10); a made map has neither. There a follower
/// that turned for a doorway 2 m short of the point before it came out beside it and ran on along the wall (Temple Bay's D,
/// 15 m and 4 s), and one that turned back for a point inside its circle ran round it, off the trail (Shrike Landing, 5.5 m
/// down a bank).
///
/// So the turn from `m`'s heading to the entry it walks to is gone through ahead at its speed (play_avoid.rs
/// `turn_ahead`), and where it leaves the map's ground (TURN_OFF), or the way straight on from its end does
/// (`Graph::way_open`), or it doesn't end, the pace level drops to a walk for as long as the turn takes, as the game's own
/// rule has a sharp corner taken by the walks that ask it (FUN_000587d0, `corner_pace`; the follow's doesn't). For one on the
/// ground only where the entry can be walked to straight from here, so that the turn alone is in the way; one off it, on a
/// rock's flank say, has no such way and turns back onto it at a walk (Temple Bay: at a dash over the rock and off its other side).
pub(super) fn walk_turn(m: &mut Player, g: &Graph) {
    let (Some(made), Some(w)) = (g.made.as_ref(), m.router.walker.as_ref()) else { return };
    let Some(to) = usize::try_from(w.index).ok().and_then(|i| w.entries.get(i)).copied() else { return };
    let (me, speed) = (m.position, m.last_velocity.xz().length());
    let Some(heading) = avoid::moving(m).filter(|_| m.router.cap > 2 && speed > 0.0) else { return };
    let target = to.point.map_or(to.at, |p| g.nodes[p as usize].at);
    let Some(way) = (target - me).xz().try_normalize().filter(|way| heading.dot(*way) < TURN_LEAST) else { return };
    let ground = |at: Vec3| made.points_round(at, TURN_OFF).first().map(|p| p.1);
    let open = |feet: Vec3| g.way_open(feet - Vec3::Y * GROUND, &to) == Some(true);
    let feet = me + Vec3::Y * GROUND;
    if (made.point_at(feet).is_some() && !open(feet)) || avoid::turn_ahead(m, target, speed, ground).is_some_and(open) {
        return;
    }
    let turn = heading.angle_to(way).abs();
    m.router.set_pace(2, turn / avoid::MOVE_TURN_MAX);
    if log_level() > 0 {
        println!("t {:.2}: {}: its turn of {:.0} degrees to {} at {speed:.1} m/s is wider than the ground: walks it (#720) (at ({:.1}, {:.1}))", m.sim_time, unit_name(m),
                 turn.to_degrees(), if to.point.is_some() { label(g, to.point) } else { "its place".into() }, me.x, me.z);
    }
}

/// BF_ROUTE_LOG's level (2: the own points' changes too), read once.
pub(super) fn log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_ROUTE_LOG").ok().map_or(0, |v| v.trim().parse().unwrap_or(1)))
}

/// BF_TEST_PRISM=1: every character counts as inside one of the level's prisms (brain+0x3c4 bit
/// 10, FUN_0004cb60), whose records (the level record's +0x114) the demo doesn't read. Read once.
pub fn in_prism() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_TEST_PRISM").is_ok_and(|v| v != "0"))
}

/// A point's name and place, for the log (also play_goals.rs's).
pub(super) fn label(g: &Graph, i: Option<u32>) -> String {
    match i {
        Some(i) => {
            let n = &g.nodes[i as usize];
            format!("h_{:08x} ({:.1}, {:.1}, {:.1})", n.name, n.at.x, n.at.y, n.at.z)
        }
        None => "a position".into(),
    }
}

/// A route's entries for the log: each point's name and place, a bare position's place.
fn list_entries(g: &Graph, w: &[Entry]) -> String {
    w.iter().map(|e| match e.point {
        Some(p) => format!("h_{:08x} ({:.1}, {:.1})", g.nodes[p as usize].name, e.at.x, e.at.z),
        None => format!("the place ({:.1}, {:.1})", e.at.x, e.at.z),
    }).collect::<Vec<_>>().join(" ")
}

/// The world's ray as the route code asks it (play_nav.rs `clear`, FUN_0004ce30); play_vehicle_boarding.rs's look for a point near a
/// hummer's door too (#678).
pub(super) fn ray(a: Vec3, b: Vec3, max: f32) -> bool {
    let arena = world::arena();
    super::nav::clear(arena.as_deref(), a, b, max)
}

/// FUN_0014f860 for `u`, a frame of `dt` s: its own point kept from its position (its hips, the
/// game's transform position), while it's alive and in the world. BF_ROUTE_LOG=2 logs a change,
/// and says so when the new point carries h_09aeb0fa (`Router::own_hides`, #850's review).
///
/// On a made map (#720) it's one it can walk to, or none (`OwnPoint::on_made`, `walks`); and a route over another part of the graph
/// than the one it is on now is dropped: whoever fell or was thrown off that has no way back to it.
pub fn keep_point(u: &mut Player, g: &Graph, dt: f32) {
    if u.dead || u.absent {
        return;
    }
    let jumping = matches!(u.action, Action::JumpCrouch | Action::JumpLaunch | Action::JumpFall | Action::JumpLand);
    let grace = u.ledge_grace;
    let change = u.router.own.update(g, u.position, dt, jumping, &ray, &|at, p| walks(g, at, p, grace));
    if g.made.is_some() && u.router.walking() {
        let own = u.router.own.point;
        let on = u.router.walker.as_ref().and_then(|w| w.entries.iter().find_map(|e| e.point));
        u.router.stale |= own.is_none() || (on.is_some() && !g.joined(own, on));
    }
    // (#915) a deathmatch bot's point off its level for over a second: one on its level it can walk to (`relevel`), its
    // route then planned again from it (#720: never on a made map, whose upkeep has the point of the floor it stands on,
    // up to 3 m higher or lower on a slope)
    u.router.bot = u.brain.as_ref().is_some_and(|b| b.is_bot()) || g.made.is_some();
    u.router.made = g.made.clone();
    if bot(u) && !jumping && g.made.is_none() {
        let at = u.position;
        if let Some(done) = relevel(world::arena().as_deref(), u, g, dt) {
            // (only a route under way: its destination outlives one that has ended, `Router::dest`)
            u.router.replan = u.router.walking().then_some("its own point picked again (#915)");
            if log_level() > 0 {
                match done {
                    Relevel::Picked(was, p) => println!("t {:.2}: {}: its own point {} is off its level ({:.1} m from its height): {} it can walk to in its place (#915)", u.sim_time,
                                                        unit_name(u), label(g, Some(was)), at.y - OWN_DROP - g.nodes[was as usize].at.y, label(g, Some(p))),
                    Relevel::Put(p) => println!("t {:.2}: {}: no point it can walk to from ({:.1}, {:.1}, {:.1}) for {STRANDED_OUT} s: put at its own point {} (FUN_000425b0, #942)",
                                                u.sim_time, unit_name(u), at.x, at.y, at.z, label(g, Some(p))),
                }
            }
        }
    }
    u.router.own_at = u.router.own.point.map(|p| g.nodes[p as usize].at);
    u.router.own_hides = u.router.own.point.is_some_and(|p| g.nodes[p as usize].flags & WorldPoint::BIT_13 != 0);
    if let (Some(c), true) = (change, log_level() >= 2) {
        let (how, i) = match c {
            OwnChange::Near(i) => ("the near walk", i),
            OwnChange::Deep(i) => ("the 6-link search", i),
            OwnChange::Wide(i) => ("the 10-link search", i),
            OwnChange::Far(i) => ("the nearest valid point", i),
            OwnChange::Lost => {
                return println!("t {:.2}: {}: no own point: none it can walk to from ({:.1}, {:.1}, {:.1}), the nearest {} (#720)", u.sim_time, unit_name(u),
                                u.position.x, u.position.y + GROUND, u.position.z, label(g, u.router.own.near));
            }
        };
        let hides = if u.router.own_hides { ", which has h_09aeb0fa: 0.5 more stealth (FUN_00054ec0)" } else { "" };
        println!("t {:.2}: {}: own point {} by {how}{hides}", u.sim_time, unit_name(u), label(g, Some(i)));
    }
}

/// Whether the body of a character at `at` (its hips), its ledge grace `grace` m, gets straight to the made map's point `p` (#720): play_nav.rs
/// `body_way`.
pub(super) fn walks(g: &Graph, at: Vec3, p: u32, grace: f32) -> bool {
    world::arena().is_some_and(|a| super::nav::body_way(&a, at.xz(), at.y + GROUND, &g.nodes[p as usize], grace, floor_to(g, p)).is_ok())
}

/// The graph `m`'s goals walk by this frame: `g`, but none for one on a made map that has no point of its own there (#720, Reloaded's
/// own; `OwnPoint::on_made`): on a tower's top, a high rock or a ledge with no way down it has no route to start, and walks straight
/// at where it is going, as on a map without a graph, until it is on the graph's ground again.
pub fn graph_for<'a>(m: &Player, g: Option<&'a mut Graph>) -> Option<&'a mut Graph> {
    g.filter(|g| g.made.is_none() || m.router.own.point.is_some())
}

/// The graph for `m`'s walk to a character at `at` (its hips) whose place on it is `to` (`follow::Lead::point`): `g`, but none on a made
/// map (#720, Reloaded's own) in two cases, when it goes straight at the character, as without a graph, and what it had of a route is
/// dropped:
///  - the graph has no way from the one to the other (`Graph::joined`). A plan there found none each time it was asked, after a
///    look through all of its part, and its goal stood where it was: a follower a dash short of the drop its leader had gone down;
///  - the character is up on something that has no ground of the graph's (OFF_GROUND), a hill steeper than 45 degrees, say, and `m`'s body gets
///    straight to it (`direct`). Its point is at the hill's foot on any side of it, and a follower that went there ran round
///    the hill and on round it, turned off its side by the feelers each time it made for its leader.
pub fn toward<'a>(m: &mut Player, g: Option<&'a mut Graph>, at: Vec3, to: Option<u32>) -> Option<&'a mut Graph> {
    toward_in(world::arena().as_deref(), m, g, at, to)
}

/// `toward` on the map whose arena is `a`.
fn toward_in<'a>(a: Option<&world::Arena>, m: &mut Player, g: Option<&'a mut Graph>, at: Vec3, to: Option<u32>) -> Option<&'a mut Graph> {
    let g = g?;
    let up = g.made.as_ref().is_some_and(|made| made.far_off(at + Vec3::Y * GROUND, OFF_GROUND));
    if !(up && direct(a, m, at)) && g.joined(m.router.own.point, to) {
        return Some(g);
    }
    stop(m, g);
    None
}

/// Whether `m`'s body gets straight to `to` (a floor's place or a character's hips), a place off a made map's graph that its walk is steered
/// at from this frame on (#720): looked at every DIRECT_AGAIN s (`straight_to`), and kept for the feelers (`Router::direct`). `a`: the
/// map's arena.
fn direct(a: Option<&world::Arena>, m: &mut Player, to: Vec3) -> bool {
    let kept = m.router.direct.filter(|d| (0.0..DIRECT_AGAIN).contains(&(m.sim_time - d.at)) && d.to.distance(to) < DIRECT_JUMP);
    let (at, ok) = kept.map_or_else(|| (m.sim_time, a.is_some_and(|a| straight_to(a, m, to))), |d| (d.at, d.ok));
    m.router.direct = Some(Direct { to, at, ok });
    ok
}

/// Whether `m`'s body gets straight from where it stands to the floor under `to`, or a step over it, no more than LAST_LEG m off (#720): play_nav.rs
/// `way_to`, over the ground up to the movement's 65 degrees.
fn straight_to(a: &world::Arena, m: &Player, to: Vec3) -> bool {
    let me = m.position.xz();
    me.distance(to.xz()) <= LAST_LEG && super::nav::way_to(a, me, m.position.y + GROUND, floor_under(a, to), m.ledge_grace).is_ok()
}

/// The floor under the place `to`, or a step over it; the place itself with none.
fn floor_under(a: &world::Arena, to: Vec3) -> Vec3 {
    a.floor_at(to.x, to.z, to.y + STEP_UP, world::Mover::Ai).map_or(to, |f| to.with_y(f.0))
}

/// Whether `m`'s brain is a deathmatch bot's (`Brain::is_bot`: only a deathmatch on an arena has bots, play_bots.rs
/// `give_brain`; the squad deathmatch's bot squads have the game's squad brains), whose routes take Reloaded's own
/// tests of the ground (#915: `keep_skipped`, `plan_within`, `relevel`, `stuck`). The game's AI never walks an arena's
/// points, there being none in its deathmatch; the campaign's characters keep the game's rules. On a made map
/// (#720) everyone's do, whoever steers them. Read from `Router::bot`, which `keep_point` sets from the brain and the graph
/// each frame: the goals plan and walk their routes while play_brain.rs `think` has the brain out of the Player.
pub fn bot(m: &Player) -> bool {
    m.router.bot
}

#[cfg(test)]
thread_local! {
    /// The arena `ground_of` gives the tests on this thread, which load no level (`world::arena`).
    static TEST_GROUND: std::cell::RefCell<Option<Arc<world::Arena>>> = const { std::cell::RefCell::new(None) };
}

/// The level's arena for a deathmatch bot `m`'s own tests of its ways, None for anyone else: their routes keep the game's rules (`bot`).
fn ground_of(m: &Player) -> Option<Arc<world::Arena>> {
    #[cfg(test)]
    if let Some(a) = TEST_GROUND.with(|a| a.borrow().clone()) {
        return Some(a).filter(|_| bot(m));
    }
    world::arena().filter(|_| bot(m))
}

/// Whether the point at `p` is off the level of a character at `at` (its position, the hips) by the own point upkeep's
/// widest search's bounds (#915: LEVEL_BELOW, LEVEL_ABOVE, measured from the position less OWN_DROP, as FUN_0014f860
/// measures it).
fn level_off(at: Vec3, p: Vec3) -> bool {
    let dy = at.y - OWN_DROP - p.y;
    dy > LEVEL_BELOW || dy < -LEVEL_ABOVE
}

/// The points a deathmatch bot at `at` may be given for its own (#915, `walkable_point`, whose doc says why each) with how far off each is, nearest
/// first: the valid points of the world's list within WALK_NEAR (3D) in the graph's big strong component that aren't a teleporter pad's.
fn points_near(g: &Graph, at: Vec3) -> Vec<(u32, f32)> {
    let (strong, _) = g.strong();
    let mut near: Vec<(u32, f32)> = g.nodes.iter().enumerate()
        .filter(|&(i, n)| n.state & nav::VALID != 0 && nav::listed(n.kind) && strong[i] == 0 && !g.pad_node(i as u32))
        .map(|(i, n)| (i as u32, n.at.distance(at))).filter(|&(_, d)| d <= WALK_NEAR).collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near
}

/// Whether a deathmatch bot `m` stands where it can walk to no point (#942, Reloaded's own; `relevel` asks it where `walkable_point` finds none on its
/// level): to none of the STRANDED_TRIES nearest (`points_near`), up or down and whatever is between, by the straight way with its body (play_nav.rs
/// `body_way`). On a slope between two points, up which its own point goes off its level too, one end or the other is such a way; from mp6's pit,
/// 6.6 m down a slide surface, or mp1's ledge 4 m under its west platform, none is, a step up a character can't take or a drop on each.
fn nowhere_to_walk(a: &world::Arena, m: &Player, g: &Graph) -> bool {
    !points_near(g, m.position).into_iter().take(STRANDED_TRIES).any(|(i, _)| body_gets_to(a, m, g, i))
}

/// Whether a deathmatch bot `m`'s body gets the straight way from where it stands to point `i` on the level's ground (#915, Reloaded's own; play_nav.rs `body_way`, along the
/// floors `floor_to` says). `a`: the level's arena.
fn body_gets_to(a: &world::Arena, m: &Player, g: &Graph, i: u32) -> bool {
    super::nav::body_way(a, m.position.xz(), m.position.y + GROUND, &g.nodes[i as usize], m.ledge_grace, floor_to(g, i)).is_ok()
}

/// Whether a deathmatch bot `m`'s body gets onto the plate of the teleporter pad `p` from where it stands, as its walk steers it there with the pad's entry next (#944, Reloaded's own;
/// play_nav.rs `body_onto`). `a`: the level's arena.
fn gets_onto(a: &world::Arena, m: &Player, g: &Graph, p: &nav::Pad) -> bool {
    super::nav::body_onto(a, m.position.xz(), m.position.y + GROUND, &g.nodes[p.entry as usize], &p.plate, m.ledge_grace, floor_to(g, p.entry)).is_ok()
}

/// Whether the plate of a teleporter pad that a deathmatch bot `m`'s route doesn't take lies on the straight way from where it stands to point `i` (#944, Reloaded's own;
/// `nav::Graph::plate_between`). No such point is one it can walk to, whatever the ground on the way: the plate is an edge to it (`plate_ahead`).
fn over_plate(m: &Player, g: &Graph, i: u32) -> bool {
    g.plate_between(m.position, g.nodes[i as usize].at, |p| m.router.takes(p)).is_some()
}

/// The world point a deathmatch bot `m` can walk to from where it stands (#915, Reloaded's own; `relevel` and
/// `unreachable_own` pick its own point again with it): FUN_0004c2e0's look (bf/nav.rs `Graph::visible_near`: the valid
/// points of the world's list within WALK_NEAR m, 3D, nearest first, the first its ray from the bot's position reaches,
/// the distance + WALK_SLACK at most), here among those on its level (not `level_off`) other than `but`, and of those
/// in sight the first of WALK_TRIES whose straight way from the bot is walkable, its body moved along it (play_nav.rs
/// `body_way`); with `stays`, only one the own point upkeep keeps the bot on the level of (`upkeep_stays`). Nor one over a
/// teleporter pad's plate (#944, `over_plate`), which doesn't count as a try: mp6's Hunter Lord, behind the arch of the pad at
/// (11.4, 5.0), was given the nearest point through it, and ran at the plate for it again and again. Never a
/// teleporter pad's point or entry (#858: an own point is never one, `Graph::pad_node`, as the look and the upkeep
/// leave them out), and only one of the graph's big strong component (`Graph::strong`, Reloaded's own): a point the
/// arena's patch left off (its links refused, or a small piece of the graph with no way on) has no route to the rest of
/// the arena. Without that test mp2's h_10ac3707 (-38.4, 41.1, 18.0), 2 m over its floor and left off ("an end in the
/// air"), was given to seed 2's Ugly Mutant at 43.67 s, and every plan from it failed until #869's rule put the bot on
/// at 45.20 s. The pads' warps count as links (#858), so mp7's 71 points that only the pads join to the rest are in the
/// big component; what's outside it is 2 points on mp1, 4 on mp2, 12 on mp3, 2 on mp4, 1 on mp6, 3 on mp7 and 91 on mp8
/// (a piece of 30, the rest alone), no start point among them. None when it finds none. `a`: the level's arena. On a made
/// map (#720) the points of the floors within MADE_AFOOT m of it instead, the nearest floor first: every one of them is
/// joined to a place someone stood on when the graph was made, and none is a floor over or under it.
fn walkable_point(a: &world::Arena, m: &Player, g: &Graph, but: &[u32], stays: bool) -> Option<u32> {
    let at = m.position;
    if let Some(made) = &g.made {
        let near = made.points_round(at + Vec3::Y * GROUND, MADE_AFOOT).into_iter().map(|p| p.0).filter(|p| !but.contains(p) && g.valid(*p));
        return near.filter(|&p| super::nav::clear(Some(a), at, g.nodes[p as usize].at, f32::MAX)).take(WALK_TRIES).find(|&p| body_gets_to(a, m, g, p));
    }
    points_near(g, at).into_iter().filter(|&(i, _)| !but.contains(&i) && !level_off(at, g.nodes[i as usize].at))
        .filter(|&(i, d)| super::nav::clear(Some(a), at, g.nodes[i as usize].at, d + WALK_SLACK) && !over_plate(m, g, i)).take(WALK_TRIES)
        .filter(|&(i, _)| !stays || upkeep_stays(m, g, i))
        .find(|&(i, _)| body_gets_to(a, m, g, i)).map(|(i, _)| i)
}

/// Whether the own point upkeep (FUN_0014f860, `OwnPoint::update`) given the point `q` keeps a deathmatch bot `m` on its
/// level (#915, `relevel`): a copy of `m`'s upkeep with q its point and its searches due (the re-check's and the deep
/// search's timers past their 0.25 and 1 s, its frame count at 0, where the near walk goes two links on and not one), run
/// once where `m` stands, its point after not `level_off`. The upkeep's near walk takes the nearest (3D) of its point and
/// the points one link on, two every eighth frame, so a pick beside a nearer point off the level went back to it within a
/// few frames: on a first build mp2's McTavish, 3.4 m over h_fbb61f7d at the ramp's foot, was given h_fe11b9e6 nine times
/// a second apart (`BF_BOTS_SEED=5`, 91.53-101.13 s), and its route planned again each time.
fn upkeep_stays(m: &Player, g: &Graph, q: u32) -> bool {
    let own = m.router.own;
    let mut trial = OwnPoint { point: Some(q), check: f32::MAX, deep: f32::MAX, flags: own.flags & !OwnPoint::COUNT, ..own };
    trial.update(g, m.position, 0.0, false, &ray, &|at, p| walks(g, at, p, m.ledge_grace));
    trial.point.is_some_and(|r| !level_off(m.position, g.nodes[r as usize].at))
}

/// A deathmatch bot `u`'s own point picked again where it has been off the bot's level (`level_off`) for over
/// LEVEL_AFTER s of `dt`s (#915, Reloaded's own): the point it can walk to that the upkeep keeps it on the level of
/// (`walkable_point`), which its route is then planned again from (`Router::replan`, `ai_update`) and the routes after
/// start from. The own point upkeep (FUN_0014f860, `OwnPoint::update`) searches 10 links from the point it has at most,
/// and the game runs none of it on an arena (mode 0x120785ef), where it has no AI. The game looks once more at a landing
/// (FUN_0012b740): more than 0.1 m off the height it left, up or down, the upkeep's 6-link search at once, more than 1 m
/// its 10-link one (FUN_0014f5c0), and with nothing found +0x250 bit 6 (`OwnPoint::FORCE`), for the nearest valid point of
/// all at the upkeep's forced refresh. Reloaded doesn't have that rule yet, for anyone (viewer/docs/brain/bots.md), and
/// it asks for no way to walk either. After a fall the floor below can be further than ten links: on main (546043a4)
/// mp1's Shadoon dodged off the south-west platform (y 37.7) at 139.53 s and kept a platform point 41 s on the floor 8 m
/// under it (15 to 17 links round by the stairs), its routes going on from over its head (stuck at 171.06 and 178.73 s);
/// seed 1's Ugly Mutant ran 11.5 s under mp1's walkway, its own points on it.
///
/// (#942) Where it finds none and there is no point at all it can walk to (`nowhere_to_walk`), look after look for STRANDED_OUT s, it is put at its
/// own point (`put_at`, as the game's third stuck puts one, FUN_000425b0): the one it has, which after a fall is the one it fell from beside, or the nearest a route
/// goes from where that isn't one (`points_near`). A pit with no point in it has no way out for it: its routes start from over its head, so it stood in
/// it, or walked at its side till the stuck rule's third stuck. Not one on a slide or in the air, which goes where that takes it. In mp6's pit, or on mp1's
/// ledge, it shows as a bot gone from there and back up on the deck. What it did, for the log; None when it keeps its point and its place. `a`:
/// the level's arena.
fn relevel(a: Option<&world::Arena>, u: &mut Player, g: &Graph, dt: f32) -> Option<Relevel> {
    let p = u.router.own.point?;
    if !level_off(u.position, g.nodes[p as usize].at) {
        u.router.off_level = 0.0;
        u.router.stranded = (u.router.stranded - dt).max(0.0);
        return None;
    }
    u.router.off_level += dt;
    if u.router.off_level <= LEVEL_AFTER {
        return None;
    }
    let off = std::mem::take(&mut u.router.off_level);
    let a = a?;
    if let Some(q) = walkable_point(a, u, g, &[p], true) {
        u.router.own.point = Some(q);
        u.router.stranded = 0.0;
        return Some(Relevel::Picked(p, q));
    }
    if u.slide_active || u.action.airborne() {
        return None;
    }
    u.router.stranded = if nowhere_to_walk(a, u, g) { u.router.stranded + off } else { 0.0 };
    if u.router.stranded < STRANDED_OUT {
        return None;
    }
    let routes = |i: u32| g.valid(i) && !g.pad_node(i) && g.strong().0[i as usize] == 0;
    let q = Some(p).filter(|&p| routes(p)).or_else(|| points_near(g, u.position).first().map(|&(i, _)| i))?;
    u.router.stranded = 0.0;
    u.router.own.point = Some(q);
    // (what `walk_held` counted there and its passing over are done, as at its own put: they began where the bot was before this one, and one of less
    // than a metre across, up out of a pit, would leave it due, to be put a second time)
    (u.router.holds, u.router.passed) = ([None; 2], None);
    put_at(u, g, q);
    Some(Relevel::Put(q))
}

/// What `relevel` did for a deathmatch bot whose own point is off its level.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Relevel {
    /// picked it another on its level (#915): the point it had and the one it has now
    Picked(u32, u32),
    /// put it at this one, with nowhere to walk to (#942)
    Put(u32),
}

/// Whether `u` walks routes in the demo: an AI squad member (`Player::in_squad`, no brain), a
/// level character's brain (the tutorial's marines following the leader, play_brain.rs, and since
/// #336 every other one: its walks home, its patrol's first leg, its pursuit and its attack's
/// approach, play_goals.rs) or a test map NPC set to follow (`follow::npc_follows`, #364: its route
/// code runs whichever side it's on; it only has a route while it follows) or to fight (#336: its
/// attack's approach, a straight walk on the test map's floor, play_goals.rs `npc_fight`) or a
/// script's 105 walk (#337: the route is the event's, play_script_walk.rs, whoever walks it). The
/// test map's dummies don't.
pub fn walks_routes(u: &Player) -> bool {
    (u.in_squad() && u.brain.is_none()) || u.brain.is_some() || u.follow_set() || u.npc.is_some_and(|n| n.fight) || !u.script_walk.is_empty()
}

/// A friend as FUN_00041870 looks at it: who, its side, its position, its own point, whether its
/// pace is under 3 (`mates`), whether a human player has it (FUN_00112800) and whether it's in a
/// prism.
#[derive(Clone, Copy, Debug)]
pub struct Mate {
    who: Who,
    team: u8,
    at: Vec3,
    point: Option<u32>,
    slow: bool,
    human: bool,
    prism: bool,
}

/// The characters FUN_00041870 looks through (the world's two character lists): the controlled
/// one and the squad's, alive and in the world. An AI one is slow while its pace level is under 3
/// (a walk or a stand: the level follows the move asked both ways since #344, `pace_ramp`); the
/// controlled one while it walks or stands (its brain idles: the demo's guess).
pub fn mates(player: &Player, squad: &[Player]) -> Vec<Mate> {
    let prism = in_prism();
    std::iter::once(player).chain(squad.iter()).filter(|u| !u.dead && !u.absent).map(|u| {
        let slow = if u.controlled { u.move_input.length() < 0.1 || u.walk } else { u.router.cap < 3 };
        Mate { who: u.who(), team: u.team, at: u.position, point: u.router.own.point, slow, human: u.controlled, prism }
    }).collect()
}

/// The positions of the characters of `mates` (every living one in the world, of any side) near
/// `m`, not itself: the push's look through the world's character lists (play_avoid.rs `push`,
/// the sensor's 0x521c0, which takes them within 1.5 m across; this keeps those within 2 m).
pub fn near(m: &Player, mates: &[Mate]) -> Vec<Vec3> {
    let me = m.who();
    mates.iter().filter(|x| x.who != me && x.at.xz().distance_squared(m.position.xz()) < NEAR * NEAR).map(|x| x.at).collect()
}

/// `near`'s reach (m, across): the push's 1.5 m (brain+0x3bc) with room to spare.
const NEAR: f32 = 2.0;

/// The AI update's pace ramp for `m` (FUN_00058670 at 0x1b119, each AI frame, whether or not it
/// has a route: play.rs runs it for every AI character the routes' goals move, with a level's
/// points or not): the pace record's timer runs, and once it has run out with the level not the
/// move asked, the level steps one notch toward it, up or down (the move asked is the last frame's,
/// as the goal writes it after), and the timer starts again at the step, PACE_STEP_SQUAD or
/// PACE_STEP, or PACE_STAND for the step down to a stand. So a member that stops steps down to 1
/// and climbs again from there when it sets off: walk, run, dash (#33 take04's motion numbers go
/// 47, 34, 8: walk, run, dash). Then the hard turn's drop (`hard_turn`, FUN_0001ad50).
pub fn pace_ramp(m: &mut Player, dt: f32) {
    let step = if fast_pace(m) { PACE_STEP_SQUAD } else { PACE_STEP };
    let r = &mut m.router;
    // (the record's +0x24 over 0 is each notch's timer, in place of the step: FUN_000589e0 / FUN_00058a60)
    let step = if r.step_time > 0.0 { r.step_time } else { step };
    r.cap_left = (r.cap_left - dt).max(0.0);
    if r.cap_left <= 0.0 && r.asked != r.cap {
        if r.asked > r.cap {
            r.cap = (r.cap + 1).min(NO_CAP);
            r.cap_left = step;
        } else {
            r.cap = (r.cap - 1).max(1);
            r.cap_left = if r.cap == 1 { PACE_STAND } else { step };
        }
        if log_level() >= 2 {
            println!("t {:.2}: {}: its pace level steps to {} toward {} (the next in {} s)", m.sim_time, unit_name(m), m.router.cap, m.router.asked, m.router.cap_left);
        }
    }
    hard_turn(m, dt);
}

/// FUN_0001ad50 for `m`, a frame of `dt` s (the AI update at 0x1b16b, right after the ramp):
/// walking a route at a run or a dash (the level over 2) and turning faster than HARD_TURN (its
/// turn over the last frame, the demo's stand-in for the character's +0x488), brain+0x35c counts
/// the time, and over HARD_TURN_TIME the level drops to a walk for HARD_TURN_WALK and the count
/// starts again; anything else zeroes it. What keeps a runner from circling a point it must come
/// within 0.6 m of (a corner hold), where its turn at speed is wider.
fn hard_turn(m: &mut Player, dt: f32) {
    let turned = m.router.avoid.yaw_was.replace(m.yaw).map_or(0.0, |y| wrap_angle(m.yaw - y).abs());
    let r = &mut m.router;
    if !(r.walking() && r.cap > 2 && dt > 0.0 && turned / dt > HARD_TURN) {
        r.avoid.turning = 0.0;
        return;
    }
    r.avoid.turning += dt;
    if r.avoid.turning <= HARD_TURN_TIME {
        return;
    }
    r.avoid.turning = 0.0;
    r.set_pace(2, HARD_TURN_WALK);
    if log_level() > 0 {
        println!("t {:.2}: {}: turning over {HARD_TURN} rad/s for {HARD_TURN_TIME} s: walks for {HARD_TURN_WALK} s (FUN_0001ad50)", m.sim_time, unit_name(m));
    }
}

/// The AI update's route steps for `m` before its goal (FUN_0001afe0, 0x1b17f-0x1b18b), when the
/// character has an own point: a route its goal dropped, the route round a friend in the way
/// (`blocker`, FUN_00041870), the catch-up (`catch_up`, FUN_00041ff0) and the stuck
/// handling (`stuck`, FUN_000426b0). `mates`: this frame's friends (`mates`). The pace ramp before
/// them is `pace_ramp`.
pub fn ai_update(m: &mut Player, mates: &[Mate], g: &mut Graph, dt: f32) {
    let r = &mut m.router;
    if std::mem::take(&mut r.stale) {
        r.drop_route(g);
    }
    if r.own.point.is_none() {
        return;
    }
    // (#915) a deathmatch bot's own point picked again (`relevel`): the route it walks planned again from it, as the
    // re-route plans (FUN_00042490), without the re-route's stand; one that ended or was dropped since stays so (#944: and one
    // whose next teleporter pad it gave up, `step`)
    if let Some((why, dest)) = r.replan.take().filter(|_| r.walking()).zip(r.dest) {
        plan_again(m, g, dest, why);
    }
    // (the level's arena for a deathmatch bot's own rules, None for everyone else)
    let arena = ground_of(m);
    // (#943) a bot held at an edge: its way on tested again from where it stands
    if let Some(a) = arena.as_deref().filter(|_| m.router.edge >= EDGE_OUT) {
        leave_edge(a, m, g);
    }
    // (#944) and one that anything holds beside a teleporter pad's plate
    if let Some(a) = arena.as_deref() {
        leave_plate(a, m, g);
    }
    blocker(m, mates, g, dt);
    catch_up(arena.as_deref(), m, g);
    stuck(arena.as_deref(), m, g, dt);
}

/// The catch-up of `m`'s walk (FUN_00041ff0, `Walker::resync`): with its own point one or two entries past its current one, the walk goes on from
/// there. Not (#944, Reloaded's own) for a deathmatch bot that is still where an edge held it (#943, `Router::edge_tried`), to a point its body can't walk
/// to from there: the upkeep gives it the nearest point in sight again at every frame, which is then the one `leave_edge` has just planned its route
/// round, and the walk was back at that a frame later (its case, mp6's Feral Meancast, 113.07 s). Nor, wherever it is, to one over a teleporter pad's plate
/// (`over_plate`), which the nearest in sight can be. `a`: the level's arena, None for anyone but a deathmatch bot.
fn catch_up(a: Option<&world::Arena>, m: &mut Player, g: &Graph) {
    let own = m.router.own.point;
    let Some(w) = m.router.walker.as_mut() else { return };
    let was = (w.index, w.best, w.skipped);
    if !w.resync(own) {
        return;
    }
    let now = w.index;
    if let Some((a, p)) = a.zip(own) {
        if over_plate(m, g, p) || m.router.edge_tried.is_some() && !body_gets_to(a, m, g, p) {
            if let Some(w) = m.router.walker.as_mut() {
                (w.index, w.best, w.skipped) = was;
            }
            return;
        }
    }
    if log_level() > 0 {
        println!("t {:.2}: {}: catches its route up: its own point {} is entry {now} (was {})", m.sim_time, unit_name(m), label(g, own), was.0);
    }
}

/// A route walk's step for `m` (FUN_00026d80 at `radius`, `last_radius` for the route's last
/// entry: the follow's walk to a cover point passes 1.0 and 0.1, FUN_00022790; at most 1 m in a
/// prism), a deathmatch bot's with the tests of the way on after it (#915, #920, `bot_step`), logged;
/// its position kept for the next step's pass test; on a made map a turn its pace can't make there walked (#720,
/// `walk_turn`).
pub(super) fn step(m: &mut Player, g: &mut Graph, radius: f32, last_radius: f32) -> Step {
    let me = m.position;
    let last = m.router.last.replace(me).unwrap_or(me);
    let grace = m.ledge_grace;
    let who = unit_name(m);
    let now = m.sim_time;
    let bot = bot(m);
    let Some(w) = m.router.walker.as_mut() else { return Step::default() };
    let on_last = usize::try_from(w.index).is_ok_and(|i| i + 1 == w.entries.len());
    let held = w.corner;
    let radius = if on_last { last_radius } else { radius };
    // (#915, #920) a deathmatch bot's skip, and its reach, taken back where it can't walk the way on (`bot_step`)
    let (s, taken) = match world::arena().filter(|_| bot) {
        Some(a) => bot_step(&a, w, g, (me, last), grace, in_prism(), radius, now, &ray),
        None => (w.step(g, me, last, in_prism(), radius, now, &ray), Taken::default()),
    };
    // (BF_ROUTE_LOG=2: the walk's state once a second)
    if log_level() >= 2 && now.floor() != (now - capture_step()).floor() {
        println!("t {now:.2}: {who}: walking entry {} of {} toward ({:.2}, {:.2}) within {:.2} m, {:.2} m off, corner {}, stuck {:.2} s, best {:.2} m, cap {} ({:.1} s), at ({:.2}, {:.2})",
                 w.index, w.entries.len(), s.target.x, s.target.z, s.radius, me.xz().distance(s.target.xz()), label(g, w.corner), w.stuck, w.best.sqrt(), m.router.cap,
                 m.router.cap_left, me.x, me.z);
    }
    if log_level() > 0 {
        let at = format!("at ({:.1}, {:.1})", me.x, me.z);
        if s.corner.is_some() && s.corner != held && !taken.held() {
            println!("t {now:.2}: {who}: held at the corner {}: its next leg is blocked, closes to {} m ({at})", label(g, s.corner), nav::CORNER_RADIUS);
        }
        for line in taken.told(g, held) {
            println!("t {now:.2}: {who}: {line} ({at})");
        }
        if let Some((p, kind)) = s.reached {
            // (#858: a teleporter pad's entry is reached by its warp, not within the radius)
            let how = match p.filter(|&i| g.pad_entry(i).is_some()) {
                Some(_) => warp_how(g, s.ahead),
                None => format!("within {:.1} m", s.radius),
            };
            println!("t {now:.2}: {who}: reached {} (kind {kind}) {how} ({at})", if p.is_some() { label(g, p) } else { "its place".into() });
        }
        if let Some(k) = s.skipped {
            println!("t {now:.2}: {who}: skipped {}: the corridor on is clear", label(g, Some(k)));
        }
        if let Some(turn) = s.pad {
            println!("t {now:.2}: {who}: {} ({at})", pad_turn(turn, label(g, w.current())));
        }
        if !s.walking {
            println!("t {now:.2}: {who}: the route's end ({at})");
        }
    }
    // (#944) beside a teleporter pad its feelers go off for DOOR_FEELERS_OFF, as the game's do at a shut door (brain+0x924, FUN_00026820): at each
    // turn of the wait on it, and as the walk sets out for a corner of a way round a plate (`nav::Graph::corners`) or on from one. Their rays meet
    // the pad's arch beside the plate and turn it away from that: on mp2's plateau, whose way round has 0.6 m of floor past its corner, over the edge,
    // where the stop held a bot for a second. The way has been tested for its body. A pad given up is left out of its plans for PAD_SHUT, and its route planned
    // again without it
    let corner = |p: Option<u32>| p.is_some_and(|p| g.corners.contains(&p));
    if s.reached.is_some_and(|(p, _)| corner(p) || corner(w.current())) {
        m.router.avoid.feelers_off = DOOR_FEELERS_OFF;
    }
    match s.pad {
        Some(nav::PadTurn::GivesUp) => {
            m.router.shut = w.current().map(|entry| (entry, now + PAD_SHUT));
            m.router.replan = Some("a teleporter pad given up (#944)");
        }
        Some(_) => m.router.avoid.feelers_off = DOOR_FEELERS_OFF,
        None => {}
    }
    if !s.walking {
        m.router.walker = None;
    }
    door_step(m, g, &s, &ray);
    walk_turn(m, g);
    s
}

/// What a deathmatch bot's step took back (#915, #920), for the log: the point the walk goes to after all, the one whose
/// way on from where the bot stands isn't walkable, and why (a skip's with the test that refused it, `keep_skipped`).
type Refused = (u32, u32, String);

/// What a deathmatch bot's step took back of the walk's (`bot_step`), for the log.
#[derive(Debug, Default)]
pub(super) struct Taken {
    /// the look-ahead's skip (`keep_skipped`)
    skip: Option<Refused>,
    /// the reach of a point, for the ground of the way on (#915, `hold_corner`)
    ground: Option<Refused>,
    /// the reach of a point, for the bot's body (#920, `hold_to_link`): in the step the hold begins
    body: Option<Refused>,
}

impl Taken {
    /// Whether the step's corner point is one of these holds' and not the corner rule's (FUN_00026a50's corridor).
    pub(super) fn held(&self) -> bool {
        self.ground.is_some() || self.body.is_some()
    }

    /// The log's words for each, `held` the walk's corner point before the step (a hold is told as it begins).
    pub(super) fn told(&self, g: &Graph, held: Option<u32>) -> Vec<String> {
        let mut out = vec![];
        if let Some((p, on, why)) = self.ground.as_ref().filter(|r| held != Some(r.0)) {
            out.push(format!("held at the corner {}: the way on to {} isn't walkable: {why} (#915), closes to {} m", label(g, Some(*p)), label(g, Some(*on)),
                             nav::CORNER_RADIUS));
        }
        if let Some((p, on, why)) = &self.body {
            out.push(format!("goes on to {} itself: the way on from here to {} isn't clear for its body: {why} (#920)", label(g, Some(*p)),
                             label(g, Some(*on))));
        }
        if let Some((k, on, why)) = &self.skip {
            out.push(format!("doesn't skip {}: the corridor on is clear, but the way on to {} {why}", label(g, Some(*k)), label(g, Some(*on))));
        }
        out
    }
}

/// A deathmatch bot's step of its walk (#915, Reloaded's own): `Walker::step` (FUN_00026d80) with the bot at `me` (`last`
/// where it was at its last one), then the straight line it goes on along from there tested on the level's collision: the
/// look-ahead's skip taken back where the way on past the skipped point isn't walkable (`keep_skipped`), and the point it
/// counted as reached held to where the ground of the way on to the next one isn't (`hold_corner`), or where that way isn't
/// clear for the bot's body and the link from the point is (#920, `hold_to_link`). The step, and what was taken back.
/// `a`: the level's arena; `prism`, `radius`, `now` and `clear` as the walker's step takes them. BF_TEST_ROUTE's walk on an
/// arena too (play_nav.rs `test_route`).
#[allow(clippy::too_many_arguments)]
pub(super) fn bot_step(a: &world::Arena, w: &mut Walker, g: &mut Graph, (me, last): (Vec3, Vec3), grace: f32, prism: bool, radius: f32,
                       now: f32, clear: nav::Clear) -> (Step, Taken) {
    let was = (w.best, w.skipped);
    let mut s = w.step(g, me, last, prism, radius, now, clear);
    let skip = keep_skipped(a, w, g, (me, grace), &mut s);
    let ground = hold_corner(a, w, g, (me, grace), was, &mut s);
    let body = hold_to_link(a, w, g, (me, last, grace), was, &mut s);
    (s, Taken { skip, ground, body })
}

/// The walk's look-ahead skip (FUN_00026d80) taken back for a deathmatch bot (#915, Reloaded's own) where the straight
/// way on from where it stands, `me`, to the point after the one skipped isn't walkable on the level's ground (play_nav.rs
/// `ground_way`), or, since #920, its body doesn't get there (`body_on`): `body_way`'s two tests, asked apart so that the
/// why says which refused it. The skip's corridor test (FUN_000410a0 at the reached point's height) looks for walls alone,
/// and on an arena, whose points the game's AI never walks, it took bots over a walkway's edge at its bend and across a
/// slide surface (`ground_way`'s cases). The skipped point is the walk's current entry again, as the step left it before
/// its skip: the step's target is that point's already (the skip leaves it the skipped one's) and +0x18 is FLT_MAX either
/// way, as the friend-in-the-way rule steps a route back (`blocker`, FUN_00040f70). The point kept, the one the skip went
/// on to, and why, for the log; None when the step skipped nothing or the way on is walkable. `a`: the level's arena.
fn keep_skipped(a: &world::Arena, w: &mut Walker, g: &Graph, (me, grace): (Vec3, f32), s: &mut Step) -> Option<Refused> {
    let k = s.skipped?;
    let on = w.current()?;
    let (from, feet, to, whose) = (me.xz(), me.y + GROUND, &g.nodes[on as usize], floor_to(g, on));
    let why = match super::nav::ground_way(a, from, feet, to, grace, whose) {
        Err(why) => format!("isn't walkable: {why} (#915)"),
        Ok(()) => format!("isn't clear for its body: {} (#920)", super::nav::body_on(a, from, feet, to, grace, whose).1.err()?),
    };
    w.index -= 1;
    w.skipped = None;
    s.skipped = None;
    Some((k, on, why))
}

/// The walk's corner rule for the ground under a deathmatch bot (#915's review, Reloaded's own). The game takes a point
/// as reached from the caller's radius off (2.0 m, `nav::ARRIVE`), and pairs that with a rule: at a radius over 0.7,
/// with the corridor from the character to the next point blocked (FUN_00026a50, 0.8 m either side), the point is the
/// brain's corner point (+0x9dc) and the walk closes to 0.6 m of it (`nav::CORNER_RADIUS`) before it goes on
/// (FUN_00026d80, set at 0x26fe8). That corridor meets walls alone, as the skip's and the plan's drop do, so the walk
/// left a point 2 m off along the very line `keep_skipped` or `keep_first` had just refused: on this change's first
/// round 14 of the 97 own points kept first counted as reached in the frame they were kept, seed 2's Ugly Mutant among
/// them, at the edge of mp2's deck by h_03f2206f, its own, which the drop stop then held short of h_0af510f9 at (-19.7,
/// 9.2) from 164.13 s until #869's rule put it on. So where the step counted a point as reached (not a door's or a
/// jump's, `nav::special`, nor a teleporter pad's entry, which its warp reaches) from more than 0.6 m off, and the
/// straight way on to the entry it goes to next isn't walkable on the ground (play_nav.rs `ground_way`), the reach is
/// taken back as the game's rule leaves it: the point is the current entry and the corner point, the walk's +0x18 and
/// +0x24 are as before the step (`was`: the stuck rule goes on counting), and it goes on toward the point. It is asked
/// at every such reach, not only from over 0.7 m: a point's own radius takes the place of the rule's 0.6 (h_e6564e8a,
/// 0.75 or 1.0 at most start points), and the pass test (FUN_00025870, a radius under 1) takes a point behind the
/// character as passed at any distance, so on a first build a bot running off from its own point was let go from it the
/// next frame, 1.6 m off (mp2's Molotov Mutant at h_fe11b9e6, `BF_BOTS_SEED=1`, 58.47 s). Within 0.6 m the bot goes on
/// whatever the ground, so none is held at a point it can come to for good. The point held to, the next one, and why,
/// for the log; None when the step reached nothing, went past the next point (a skip that stands, whose way is
/// walkable) or can go on. `a`: the level's arena.
fn hold_corner(a: &world::Arena, w: &mut Walker, g: &Graph, (me, grace): (Vec3, f32), was: (f32, Option<u32>), s: &mut Step) -> Option<Refused> {
    let (Some(p), kind) = s.reached? else { return None };
    let on = w.current()?;
    let at = g.nodes[p as usize].at;
    if s.skipped.is_some() || nav::special(kind) || g.pad_entry(p).is_some() || me.xz().distance(at.xz()) <= nav::CORNER_RADIUS {
        return None;
    }
    let why = super::nav::ground_way(a, me.xz(), me.y + GROUND, &g.nodes[on as usize], grace, floor_to(g, on)).err()?;
    take_back(w, p, at, was, s);
    Some((p, on, why))
}

/// The step `s`'s reach of point `p` (at `at`) taken back, as the game's corner rule leaves one (FUN_00026d80, 0x26fe8): the
/// point the walk's current entry, its corner point and its target, and +0x18 and +0x24 as before the step (`was`), so the
/// stuck rule goes on counting (`hold_corner`, `hold_to_link`).
fn take_back(w: &mut Walker, p: u32, at: Vec3, was: (f32, Option<u32>), s: &mut Step) {
    w.index -= 1;
    (w.best, w.skipped) = was;
    w.corner = Some(p);
    w.target = at;
    *s = Step { walking: true, target: at, corner: Some(p), radius: s.radius, ..Step::default() };
}

/// How far (m, in all) the walls may hold a bot's body short on a way that counts as clear for it (#920, `hold_to_link`): a
/// corner its middle passes some 0.3 m clear of, 0.1 m of its radius touching. A walk doesn't keep to its line to the
/// centimetre, it turns in an arc and a frame's run at a time: asked only whether the body gets there, the walks that turn at
/// (28, -21.5) for (24, -16) slid round the corner of mp4's object 120 to one side or the other as their frames fell, 6 of 16
/// into its walls at 15 fps. Reloaded's own.
const LINK_TOUCH: f32 = 0.1;

/// The walk's reach of a point held on toward the point itself for a deathmatch bot's body (#920, Reloaded's own). The
/// patch tests a link by moving a body along it from point to point (play_nav.rs `body_walk`), but the walk turns to
/// the next point as soon as it is within the reach of this one (2 m, `nav::ARRIVE`, or 0.6 m of a corner's,
/// `nav::CORNER_RADIUS`: FUN_00026d80), and goes on along a line up to that far off the link, which nothing tested: on
/// mp4 BF_TEST_ROUTE's walks from start_points 1 and 14 to 11 and 13 turned 0.6 m short of the point at (24, -12) and
/// stood in the corner of object 120's walls at (22.9, -12.0) for good, and 10's to 13 turned 2 m short of (28, -20)
/// and stood at (23.5, -18.3). The game's walk has no test of its own there: once within 0.6 m it goes on whatever is
/// in the way, which its AI's feelers (FUN_000255d0) and its stuck rule (FUN_000426b0) are left to get round, and its
/// AI walks no arena's points.
///
/// So where the step counted a point as reached (not a door's or a jump's, `nav::special`, nor a teleporter pad's
/// entry, nor with a skip past the next one that stands, whose way was tested), the bot's body is steered from where it
/// stands to the next entry (play_nav.rs `body_on`). Where walls hold it over LINK_TOUCH short in all on the way,
/// whether it gets there past them or not, and it gets there clear of them from the point (`body_link`: the link as it
/// was tested; one of the data's that isn't walked so gets no hold), the reach is taken back (`take_back`) and the walk
/// goes on to the point: to 0.6 m of it as the corner rule has it, and from there on, asked again at each step, till its
/// way on is clear from where it stands or it comes no nearer to the point than at the step before (`Walker::close`, which
/// a new route keeps), past it or held by something else, when it goes on whatever is in its way. So no bot is held for
/// good at a point it can come to.
///
/// The walls alone: the ground of the way on is `hold_corner`'s, asked just before. Where the body's walk fails for the
/// ground with no wall in its way, the walk itself comes to no harm: at a narrow seam of mp3's walkway by (-10.7, 8.8), the
/// next floor 9.4 m down, which a run crosses, or on the last 0.6 m up a slope of over 40 degrees, which the patch's test
/// counts as short of the floor (viewer/docs/nav/graph.md "Not done"). A build that held for those too did so 11 times in 21
/// matches, and one bot held for the seam overran the point and ran into the wall past it for 2 s.
///
/// Nor does a hold begin where the bot is going from the point, farther off than at its last step, `last`: run past it, or
/// off from its own at a route's start, which the pass test (FUN_00025870) counts as reached at any distance behind it. The
/// point is then the sharpest of corners, which the game takes at a walk for 1.5 s (FUN_000587d0, `corner_pace`), and it
/// would turn back for it: a build that held those let most go a step later, their bots left at a walk, and mp7's Private
/// Cogburn (`BF_BOTS_SEED=4`), 3.1 m past his own point, turned back and stuck at (17.1, 18.4).
///
/// The point held to, the next one, and why, for the log, in the step the hold begins; None otherwise. `was` as
/// `hold_corner` takes it, `a` the level's arena.
fn hold_to_link(a: &world::Arena, w: &mut Walker, g: &Graph, (me, last, grace): (Vec3, Vec3, f32), was: (f32, Option<u32>), s: &mut Step) -> Option<Refused> {
    let (Some(p), kind) = s.reached? else { return None };
    let held = w.close.take().filter(|c| c.0 == p).map(|c| c.1);
    let on = w.current()?;
    if s.skipped.is_some() || nav::special(kind) || g.pad_entry(p).is_some() {
        return None;
    }
    let (point, next) = (&g.nodes[p as usize], &g.nodes[on as usize]);
    let off = |at: Vec3| at.xz().distance(point.at.xz());
    let d = off(me);
    // (one that stands may begin a hold, as at its route's start, where `last` is where it stands, and isn't held on by one)
    if held.map_or(d > off(last), |before| d >= before) {
        return None;
    }
    let whose = floor_to(g, on);
    let (short, there) = super::nav::body_on(a, me.xz(), me.y + GROUND, next, grace, whose);
    if short <= LINK_TOUCH || !super::nav::body_link(a, point, next, grace, whose).is_some_and(|short| short <= LINK_TOUCH) {
        return None;
    }
    w.close = Some((p, d));
    take_back(w, p, point.at, was, s);
    let why = there.err().unwrap_or_else(|| format!("the walls on the way hold it {short:.1} m short"));
    held.is_none().then_some((p, on, why))
}

/// The log's words for how a teleporter pad's entry was reached (#858): by its warp, and with
/// `ahead` (`nav::Step::ahead`, #858's review) before the walk came to it, from the entry it was at.
pub(super) fn warp_how(g: &Graph, ahead: Option<Option<u32>>) -> String {
    match ahead {
        Some(was) => format!("by its warp before the walk came to it, from {} (a teleporter pad's entry, #858's review)", label(g, was)),
        None => "by its warp (a teleporter pad's entry, #858)".to_string(),
    }
}

/// The log's words for what the wait at a teleporter pad's entry did (#858's review, `nav::PadWait`,
/// Reloaded's own), the entry named `entry`.
pub(super) fn pad_turn(turn: nav::PadTurn, entry: String) -> String {
    match turn {
        nav::PadTurn::Off(q, s) => format!("no warp in {s} s on the pad at {entry}: steps off toward ({:.1}, {:.1}) (#858, Reloaded's own)", q.x, q.z),
        nav::PadTurn::Back => format!("off the pad {} s: back onto {entry} (#858, Reloaded's own)", nav::PAD_OFF),
        nav::PadTurn::Stays(s) => format!("no warp in {s} s on the pad at {entry}, and no place to step off to: waits on (#858, Reloaded's own)"),
        nav::PadTurn::GivesUp => format!("no warp in {} s at the pad at {entry}: gives it up (#944, Reloaded's own)", nav::PAD_GIVE_UP),
    }
}

/// How long (s) a deathmatch bot's plans leave out a teleporter pad it gave up waiting at (#944, `Router::shut`): long enough to be well on
/// another way before that one may be the shortest again. Reloaded's own.
const PAD_SHUT: f32 = 10.0;

/// The graph's plan for `m` from its own point `own` to `to` (`nav::Graph::plan`, `within` as `plan_within` takes it), a teleporter pad it gave up a moment ago
/// left out (#944, `Router::shut`): its entry marked `AVOID` for the search, as `blocker` marks a friend's point.
fn search(m: &Player, g: &mut Graph, own: Option<u32>, to: Dest, within: Option<f32>) -> Result<(Route, nav::Found), NoRoute> {
    let shut = m.router.shut.filter(|&(_, until)| m.sim_time < until).map(|(entry, _)| (entry, g.nodes[entry as usize].state));
    if let Some((entry, state)) = shut {
        g.nodes[entry as usize].state = state | nav::AVOID;
    }
    let found = g.plan(m.position, own, to, within, &ray);
    if let Some((entry, state)) = shut {
        g.nodes[entry as usize].state = state;
    }
    found
}

impl Router {
    /// Whether the walk takes teleporter pad `pad` next (#944, `nav::Walker::takes`), so its plate isn't one to keep off.
    fn takes(&self, pad: &nav::Pad) -> bool {
        self.walker.as_ref().is_some_and(|w| w.takes(pad))
    }
}

/// Whether a deathmatch bot `m`'s step from `from` to `to`, its feet at `feet`, goes onto the plate of a teleporter pad its route doesn't take (#944, Reloaded's
/// own; play.rs's ground loop holds it there as at an edge): one that's on is warped off its way 0.1 s in, across the map. Its route's lines have
/// kept off the plates since #858; a wide turn, a dodge, a side step in a fight or a hunt's straight run at someone didn't: of 98 warps in 5 matches of db880acb
/// on mp7 3 were such, and 8 of 40 in 10 on mp2. One already on a plate walks on it and off it as it likes, and one that comes down on a plate from the air isn't held.
pub fn plate_ahead(m: &Player, g: &Graph, from: Vec2, to: Vec2, feet: f32) -> bool {
    let at = |p: Vec2| Vec3::new(p.x, feet - GROUND, p.y);
    g.pads.iter().any(|p| p.plate.enters(at(from), at(to)) && !m.router.takes(p))
}

/// Where a deathmatch bot `m` walking straight at `target` goes (#944, Reloaded's own; play_goals.rs `walk`): to the corner of the shortest way round a teleporter pad's
/// plate that lies on its line and isn't its route's (`nav::Graph::round_plate`), where its body gets there on the ground (play_nav.rs `body_by`); else the target.
/// The lines a route goes by are kept off the plates when it's planned (`nav::Graph::crosses_plate`), but not a walk to its first point, a hunt's last leg
/// straight at whoever it's after, or the way on for a bot that a turn or a fight has taken off its line; `plate_ahead` alone would stand it at the plate's side.
/// Its feelers are off on the way round, as at the corners of a route's (`step`).
pub(super) fn round_plate(m: &mut Player, g: &Graph, target: Vec3) -> Vec3 {
    if g.pads.is_empty() || !bot(m) {
        return target;
    }
    world::arena().map_or(target, |a| go_round(&a, m, g, target))
}

/// `round_plate` on the level's arena `a`.
fn go_round(a: &world::Arena, m: &mut Player, g: &Graph, target: Vec3) -> Vec3 {
    let to = round_on(a, m, g, target);
    if to != target {
        m.router.avoid.feelers_off = DOOR_FEELERS_OFF;
    }
    to
}

/// Whose floor the tests of a deathmatch bot's straight way to point `p` go along (#944, play_nav.rs `Floor`): its own to a corner of a way round a teleporter
/// pad's plate (`nav::Graph::corners`), as the links there were made on it (mp2's plateau has a crack between its two, which only a bot's ledge
/// grace takes it over), and the links' to any other, as before. On #944's first rounds they went along the bot's own everywhere, and the stop at an edge held bots
/// on ways the tests passed, where the grace reaches past a rim: mp6's Hawk (`BF_BOTS_SEED=3`, 25.60 s), over a slope of 62 degrees at the deck's
/// side, was told four times that his way was walkable (`leave_edge`) and put 8 m on by #869's rule, and mp1's Hunter Lord (seed 1, 98.60 s) stood 2.1 s.
fn floor_to(g: &Graph, p: u32) -> super::nav::Floor {
    if g.corners.contains(&p) { super::nav::Floor::Bot } else { super::nav::Floor::Under }
}

/// `round_plate`'s way round for `m` on the level's arena `a`.
fn round_on(a: &world::Arena, m: &Player, g: &Graph, target: Vec3) -> Vec3 {
    let (at, feet) = (m.position.xz(), m.position.y + GROUND);
    g.round_plate(m.position, target, |p| m.router.takes(p), |by| super::nav::body_by(a, at, feet, by, m.ledge_grace)).unwrap_or(target)
}

/// The walk's door step (FUN_00026820, from FUN_00026d80 at 0x27059 on a door point reached;
/// #346): when the point reached in `s` is a door point (kind 6) and the next entry's point is one
/// too (the pair either side of a door), the 0.8 m corridor between the two points at their
/// positions (FUN_000410a0, as the route's other tests) blocked: the pace level 1 with its timer at
/// DOOR_STAND (the ramp climbs again after it) and the feelers off for DOOR_FEELERS_OFF
/// (brain+0x924), so the member stands half a second at the first point and then walks through
/// with nothing turning it off its line. The walk moves on regardless (the step's return is
/// ignored, 0x27059-0x2707f): no wait for the door, no read of its state, no new plan. A door that
/// stays shut is left to the stuck handling (`stuck`). Its first branch, a world button at the
/// point (+0x3c, an OT_WORLDBUTTON: its vtable +0x138 posts TRIG_SIG_USE_OBJECT), never runs: no
/// point in the data has an object (every door point's h_e5851820 is empty and its h_0b6b92ba
/// record attaches nothing, todo/346-route-doors leads §1). `clear` is the world's ray (`ray`);
/// BF_ROUTE_LOG says what it found.
fn door_step(m: &mut Player, g: &Graph, s: &Step, clear: nav::Clear) {
    let Some((Some(p), nav::kind::DOOR)) = s.reached else { return };
    let Some(next) = m.router.walker.as_ref().and_then(|w| w.current()).filter(|&n| g.nodes[n as usize].kind == nav::kind::DOOR) else { return };
    let (a, b) = (g.nodes[p as usize].at, g.nodes[next as usize].at);
    let blocked = nav::corridor_blocked(a, b, nav::CORRIDOR, clear);
    if log_level() > 0 {
        println!("t {:.2}: {}: the door step from {} to {}: the corridor between them {}", m.sim_time, unit_name(m), label(g, Some(p)), label(g, Some(next)),
                 if blocked { format!("blocked: stands {DOOR_STAND} s, its feelers off {DOOR_FEELERS_OFF} s") } else { "clear: on through".into() });
    }
    if blocked {
        m.router.set_pace(1, DOOR_STAND);
        m.router.avoid.feelers_off = DOOR_FEELERS_OFF;
    }
}

/// Plans `m`'s route to `to` (FUN_000416a0 from its own point) and starts it (FUN_00025730 with
/// its third argument 1, as the follow's and MOVE_OUT's starts pass it), logged with `why`; the
/// route it had reset, its corner point kept (brain+0x9dc). The route found, or why none.
pub(super) fn plan(m: &mut Player, g: &mut Graph, to: Dest, why: &str) -> Result<(), NoRoute> {
    plan_within(m, g, to, why, None).map(|_| ())
}

/// `plan` with the search held within `within` m of the start (DAT_004021a8, which GOAL_ATTACK's
/// approach sets for its one search, FUN_0002e800: `Graph::search`'s radius); the route found
/// (its length for the approach's budget, FUN_00023460), or why none.
pub(super) fn plan_within(m: &mut Player, g: &mut Graph, to: Dest, why: &str, within: Option<f32>) -> Result<Route, NoRoute> {
    plan_route(m, g, to, why, within, true)
}

/// `plan_within`; `on`: on a made map the walk may go on to the point it is going to (`go_on`), not for one that is held or stuck
/// on its way there.
fn plan_route(m: &mut Player, g: &mut Graph, to: Dest, why: &str, within: Option<f32>, on: bool) -> Result<Route, NoRoute> {
    let me = m.position;
    let mut own = m.router.own.point;
    let clock = std::time::Instant::now();
    let plan = search(m, g, own, to, within);
    let us = clock.elapsed().as_secs_f64() * 1e6;
    let log = log_level() > 0;
    let dest = match to {
        Dest::Point(p) => label(g, Some(p)),
        Dest::Beside { at, point } => format!("its place ({:.1}, {:.1}) beside {}", at.x, at.z, label(g, Some(point))),
        Dest::Character { point, .. } => format!("a character at {}", label(g, point)),
    };
    match plan {
        Ok((mut route, mut found)) => {
            // (#720: a made map's goes on to the point its walk is going to, which is asked of that walk before it's taken off)
            let on = on && g.made.is_some() && go_on(m, &mut route);
            // (#944: the pads the walk it was on takes are none of this one's, `Router::takes`)
            let was = m.router.walker.take();
            // (#915) a deathmatch bot's own point kept first where the straight way on to the next isn't walkable
            // (`keep_first`), and the route planned from another where it can't walk to that one either (`plan_afoot`)
            // (not of one that goes on, #720)
            let arena = ground_of(m).filter(|_| !on);
            let a = arena.as_deref();
            // (#943: with its body moved along that way too where it was last held at an edge, `leave_edge`)
            let (way, body) = ((me, m.ledge_grace), m.router.edge_tried.is_some());
            let mut own_first = a.and_then(|a| keep_first(a, g, way, body, &mut route));
            // (#944: or where a teleporter pad's plate bars its way to the first entry, and its feelers, which meet the pad's arch beside it, are off for the new one)
            let plate = a.is_some_and(|a| barred(a, g, way, &route.entries).is_some());
            // (#944: or where a wall does, the pad's arch mostly, from a spot beside its plate where it has been held)
            let walled = body && beside(m, g).is_some() && a.zip(route.entries.first()).is_some_and(|(a, e)| !match e.point {
                Some(p) => body_gets_to(a, m, g, p),
                None => super::nav::body_way_to(a, me.xz(), me.y + GROUND, e.at, m.ledge_grace).is_ok(),
            });
            let afoot = a.filter(|_| own_first.is_some() || plate || walled).and_then(|a| plan_afoot(a, m, g, to, within));
            if let Some((p, r, f)) = afoot {
                if log {
                    let why = own_first.as_deref().unwrap_or(if plate { PLATE_ON_WAY } else { WALL_BY_PLATE });
                    let from = match g.pad_entry(p) {
                        Some(_) => format!("with no other to walk to, by the warp of the pad there, {}", label(g, Some(p))),
                        None => format!("{} in its place, which the route is planned from (#915)", label(g, Some(p))),
                    };
                    println!("t {:.2}: {}: can't walk to its own point {}, nor straight on past it ({why}): {from}", m.sim_time, unit_name(m), label(g, own));
                }
                if plate || walled {
                    m.router.avoid.feelers_off = DOOR_FEELERS_OFF;
                }
                (own, route, found) = (Some(p), r, f);
                own_first = a.and_then(|a| keep_first(a, g, way, body, &mut route));
            } else if let Some(most) = within.filter(|_| plate) {
                // (#944: the only way within its budget is over the plate: none, as where the search finds none, and the walk it was on goes on)
                if log {
                    println!("t {:.2}: {}: no route ({why}) from {} to {dest} within {most:.1} m: {PLATE_ON_WAY}", m.sim_time, unit_name(m), label(g, own));
                }
                m.router.walker = was;
                return Err(NoRoute::Unreachable);
            }
            if log {
                println!("t {:.2}: {}: route ({why}) from ({:.1}, {:.1}, {:.1}), own point {}, to {dest}: {} entries{}; the search popped {} and met {} of {} points in {us:.0} us: {}",
                         m.sim_time, unit_name(m), me.x, me.y, me.z, label(g, own), route.entries.len(),
                         route.dropped.map_or(String::new(), |d| format!(", {} {} dropped", if on { "going on: up to" } else { "the own point" }, label(g, Some(d)))), found.popped, found.met, g.nodes.len(),
                         list_entries(g, &route.entries));
                if let Some(why) = &own_first {
                    println!("t {:.2}: {}: keeps its own point {} first: the corridor on to {} is clear, but the way isn't walkable: {why} (#915)", m.sim_time,
                             unit_name(m), label(g, route.entries.first().and_then(|e| e.point)), label(g, route.entries.get(1).and_then(|e| e.point)));
                }
            }
            let (corner, pad, close) = was.map_or((None, None, None), |mut w| {
                let kept = (w.corner, w.pad_kept(), w.close);
                w.reset(g);
                kept
            });
            let mut w = Walker::start(g, &route, true, own);
            // (the corner point is the brain's, brain+0x9dc: a new route keeps it; and the wait at a
            // teleporter pad's entry, #858's review, when it starts there; and the hold to a point for its
            // body, #920: begun anew at every plan, it would hold on to one that something else stops)
            w.corner = corner;
            w.keep_pad(pad);
            w.close = close;
            m.router.walker = Some(w);
            m.router.dest = Some(to);
            m.router.within = within;
            m.router.last = Some(me);
            Ok(route)
        }
        Err(e) => {
            if log {
                let why_not = match e {
                    NoRoute::NoStart => "it has no world point",
                    NoRoute::NoGoal => "the destination has no point",
                    NoRoute::Unreachable => "unreachable (the heap ran dry)",
                };
                println!("t {:.2}: {}: no route ({why}) from {} to {dest}: {why_not} ({us:.0} us)", m.sim_time, unit_name(m), label(g, own));
            }
            Err(e)
        }
    }
}

/// A new `route` of whoever the AI steers on a made map taken up at the point its walk goes to now, where that is among the
/// route's first three (#720, Reloaded's own): what comes before it is dropped. Whether it was.
///
/// The goals plan again as they walk, the follow's chase once a second while its leader runs on, and a route starts at the
/// own point, that of the ground the walker is on, which it has mostly just passed. The plan drops it where the way on from
/// there is clear (FUN_00041320). On a made map's narrow ground a follower that had come a little wide off a corner had no
/// such way and turned right round for the point again, and at a hairpin of a trail it hardly got away from it (Shrike Landing:
/// 7 s at a walk, from 16 m behind to 58). The walk that ran was on its way already; one that is held is not (`plan_route`). A route that
/// comes to that point later has another way round first: the walker has left its ground.
fn go_on(m: &Player, route: &mut Route) -> bool {
    let to = m.router.walker.as_ref().and_then(Walker::current);
    let Some(k) = to.and_then(|to| route.entries.iter().take(3).position(|e| e.point == Some(to))) else { return false };
    if let Some(last) = route.entries.drain(..k).last() {
        route.dropped = last.point;
    }
    true
}

/// The route a deathmatch bot `m` walks planned again to `to` from the own point picked for it (#915, `ai_update`), logged with
/// `why`, within the budget it was found in (#943, Reloaded's own; `Router::within`): the search held to it, and the route it
/// finds shorter than it, as GOAL_ATTACK's approach asks of its own (FUN_0002e800, play_goals.rs `approach_route`). With none
/// so near its route is over, since that one starts from the point it is off the level of; the approach then asks for its own
/// in the same frame, and where that finds none either its target is unreachable for its 2 s. Before, the budget was left out
/// here: mp6's Sgt. Gonzales (`BF_BOTS_SEED=4`, 71.73 s, on #915's first round) was given a route of 28 entries, 157.8 m by
/// the approach's next measure, for a budget of 87.7 m. A route with no budget is planned again as before, and kept where no
/// other is found. On a made map (#720) everyone's is planned again so, one held on its way too, and by its own point, not
/// straight on to where it was held (`plan_route`'s `on`).
fn plan_again(m: &mut Player, g: &mut Graph, to: Dest, why: &str) {
    let within = m.router.within;
    let len = plan_route(m, g, to, why, within, false).ok().map(|r| g.route_length(&r.entries));
    let Some(most) = within.filter(|&r| len.is_none_or(|len| len >= r)) else { return };
    if log_level() > 0 {
        println!("t {:.2}: {}: no way from there within its budget of {most:.1} m{}: its route is over (#943)", m.sim_time, unit_name(m),
                 len.map_or(String::new(), |len| format!(" ({len:.1} m)")));
    }
    stop(m, g);
}

/// A deathmatch bot whose moves on its route the stop at an edge has taken back whole for EDGE_OUT s in a row (#943,
/// Reloaded's own, as the stop is; asked each AI update). The way on was tested where the bot was as it reached its last
/// point (`bot_step`), and a run's turn, a fight's step or a push takes it off that line. So its way is tested again from where it stands
/// (play_nav.rs `body_way_to`: the ground and its body), to what it walks to now:
///  - walkable, and what keeps it over the edge is its steering: its feelers go off for DOOR_FEELERS_OFF, as the game's do
///    at a shut door (brain+0x924, FUN_00026820), and it turns to its point. FUN_00018c40's rays meet something 0.7 to 2.7 m
///    ahead, and its answer turns the bot left and right by frames about a heading with no floor on it; the turn's rate
///    starts again at each change of side (FUN_00019a20), so it never comes round. Before (db880acb) mp2's Supermutant
///    (`BF_BOTS_SEED=2`, from 128.40 s) stood 2 s at (-44.6, 54.0) so, its heading 65 to 81 degrees, its own point the
///    next, 5.7 m off at 160;
///  - not walkable: its route is planned again from there (`plan_again`), which starts from a point it can walk to
///    (`keep_first`, its body asked for too here, and `plan_afoot`), once at a spot, and its feelers go off for that way
///    where it's walkable. mp2's Hunter Lord (`BF_BOTS_SEED=1`, 28.07 s), stepping aside in a fight to a point 12.7 m off (`Graph::away`'s route, which nothing
///    tests), was held 3.3 s at the same place, till #869's rule put it on 8.7 m. On its way to its own point itself that plan would start with
///    it again, so its own point is first the nearest one it can walk to (#944, `unreachable_own`, which the stuck rule asks 2 s later): on #944's
///    first rounds mp6's Feral Meancast (`BF_BOTS_SEED=4`, 112.00 s) stood between its pad's plate and a pillar of the pad's arch, its own point 2.5 m
///    off behind the pillar, and was held till #869's rule put it there. Nor does its walk catch up past the new first point while it is there (`catch_up`).
///
/// Where neither gets it away the stuck rule and `walk_held` go on as they did. `a`: the level's arena.
fn leave_edge(a: &world::Arena, m: &mut Player, g: &mut Graph) {
    m.router.edge = 0.0;
    if !m.router.walking() {
        return;
    }
    let (at, feet, grace) = (m.position.xz(), m.position.y + GROUND, m.ledge_grace);
    let way = |m: &Player, g: &Graph| {
        let (point, to) = m.router.walker.as_ref().and_then(|w| Some((w.current(), w.target_now(g)?))).ok_or_else(String::new)?;
        // (#944: held at a plate in its way, or that its target is on, with no way round it that it can walk: `round_plate`)
        let (me, level) = (m.position, Vec3::new(to.x, m.position.y, to.z));
        let held = |p: &nav::Pad| !m.router.takes(p) && !p.plate.holds(me) && (p.plate.holds(level) || p.plate.between(me, level));
        if round_on(a, m, g, to) == to && g.pads.iter().any(held) {
            return Err(PLATE_ON_WAY.to_string());
        }
        match point.filter(|&p| g.nodes[p as usize].at == to) {
            Some(p) => super::nav::body_way(a, at, feet, &g.nodes[p as usize], grace, floor_to(g, p)),
            None => super::nav::body_way_to(a, at, feet, to, grace),
        }
    };
    let mut on = way(m, g);
    if let (Err(why), None, Some(dest)) = (&on, m.router.edge_tried, m.router.dest) {
        m.router.edge_tried = Some(at);
        if log_level() > 0 {
            println!("t {:.2}: {}: held {EDGE_OUT} s at an edge at ({:.1}, {:.1}): its way on isn't walkable from there: {why} (#943)", m.sim_time, unit_name(m), at.x, at.y);
        }
        // (#944: on its way to its own point itself, from another)
        let own = m.router.own.point.filter(|&p| m.router.walker.as_ref().is_some_and(|w| w.current() == Some(p)));
        if let Some((was, p)) = own.and_then(|p| unreachable_own(a, m, g, p)).filter(|_| log_level() > 0) {
            println!("t {:.2}: {}: can't walk to its own point {}: {} in its place, which the route is planned from (#944)", m.sim_time, unit_name(m), label(g, Some(was)),
                     label(g, Some(p)));
        }
        plan_again(m, g, dest, "held at an edge (#943)");
        on = way(m, g);
    }
    if on.is_ok() {
        m.router.avoid.feelers_off = DOOR_FEELERS_OFF;
        if log_level() > 0 {
            println!("t {:.2}: {}: held {EDGE_OUT} s at an edge at ({:.1}, {:.1}): its way on is walkable: its feelers off {DOOR_FEELERS_OFF} s (#943)", m.sim_time,
                     unit_name(m), at.x, at.y);
        }
    }
}

/// Why a deathmatch bot's way isn't walkable where a teleporter pad's plate is on it (#944), for the log.
const PLATE_ON_WAY: &str = "a teleporter pad's plate on the way (#944)";
/// ...and where a wall beside one keeps its body from its own point.
const WALL_BY_PLATE: &str = "a wall on the way, beside a teleporter pad (#944)";

/// The teleporter pad a deathmatch bot `m` stands beside, or on the plate of (#944, Reloaded's own): the nearest whose plate is within PLATE_NEAR, but for one it goes to
/// for its warp, its walk at that pad's entry (`nav::PadWait`).
fn beside<'g>(m: &Player, g: &'g Graph) -> Option<&'g nav::Pad> {
    let (me, at) = (m.position, m.router.walker.as_ref().and_then(|w| w.current()));
    let off = |p: &nav::Pad| g.nodes[p.point as usize].at.xz().distance_squared(me.xz());
    g.pads.iter().filter(|p| at != Some(p.entry) && p.plate.holds_by(me, PLATE_NEAR)).min_by(|p, q| off(p).total_cmp(&off(q)))
}

/// The entry of the teleporter pad that is a deathmatch bot `m`'s way out where it can walk to no point (#944, Reloaded's own; `plan_afoot`): the pad whose plate bars
/// its way to its own point `own` (`barred`), or where a wall keeps its body from that, the one it stands beside (`beside`). Only one whose plate its body
/// gets onto (`gets_onto`). (One it gave up waiting at a moment ago is no way for `search`.) `a`: the level's arena.
fn way_by_pad(a: &world::Arena, m: &Player, g: &Graph, own: u32) -> Option<u32> {
    let to_own = [Entry { at: g.nodes[own as usize].at, point: Some(own) }];
    let pad = barred(a, g, (m.position, m.ledge_grace), &to_own).or_else(|| beside(m, g).filter(|_| !body_gets_to(a, m, g, own)))?;
    Some(pad).filter(|p| gets_onto(a, m, g, p)).map(|p| p.entry)
}

/// Whether a deathmatch bot `m` that has been held is getting away by now (#944, Reloaded's own; `leave_plate`): its body came at HELD_SPEED or more in the last frame
/// (`Router::stood`, as `got_on` asks), or, with `turns`, its move (`Avoid::moved_was`) was more than 45 degrees off the way its steering wanted it (`Avoid::dir_was`), and so
/// still turning to that.
fn setting_off(m: &Player, turns: bool) -> bool {
    let (want, moved) = (m.router.avoid.dir_was.normalize_or_zero(), m.router.avoid.moved_was.normalize_or_zero());
    let off = want != Vec2::ZERO && moved != Vec2::ZERO && want.dot(moved) < std::f32::consts::FRAC_1_SQRT_2;
    m.router.stood.is_some_and(|(_, v)| v.length() >= HELD_SPEED) || turns && off
}

/// A deathmatch bot whose walk has got it nowhere for PLATE_OUT s beside a teleporter pad's plate (#944, Reloaded's own; asked each AI update), counted by place (`Hold::count`)
/// and so over a change of goal, a new route and whatever holds it: the plate's side, the pillar of the pad's arch beside it, or each in turn. `leave_edge` looks at the plate's
/// side alone, half a second of it in a row, and once at a spot; what a fight has it walk next (`start`) began that over each time.
///  - The first time its route is planned again from there with its body asked for on the way, if it hasn't been yet (`Router::edge_tried`, `plan_within`): from a point
///    it can walk to, else by the pad (`plan_afoot`);
///  - from the second on it takes the pad, whatever there is to walk to, where its body gets onto the plate (`gets_onto`): that warps it, as it does a player who steps on it. Not
///    while it is getting away by its new way (`setting_off`), for PLATE_TURN at the most where it only turns to it: on this rule's first round 64 of the 78 times it took a pad
///    were such. mp6's Hunter Lord, put down at (21.6, -27.2), slid along a pillar for half a second, was 0.3 m along his new way when he was sent by the pad there, and came
///    straight back by its pair.
///
/// Before, with the one he hunted across the plate, Brutus ran at the plate's side or the arch for 2 to 3.8 s behind each of mp6's pads, mp7's top one (-5.8, -5.5) and mp3's at
/// (-59.6, 16.0), till `walk_held` put him on, 3 to 10 m over the plate. `a`: the level's arena.
fn leave_plate(a: &world::Arena, m: &mut Player, g: &mut Graph) {
    let Some(h) = m.router.holds[0].filter(|h| h.held >= (h.tries + 1) as f32 * PLATE_OUT) else { return };
    let Some((pad, dest)) = beside(m, g).copied().zip(m.router.dest).filter(|_| m.router.walking()) else { return };
    if h.tries > 0 && setting_off(m, h.held < h.tries as f32 * PLATE_OUT + PLATE_TURN) {
        return;
    }
    if let Some(h) = m.router.holds[0].as_mut() {
        h.tries += 1;
    }
    let (at, log) = (m.position.xz(), log_level() > 0);
    if log {
        println!("t {:.2}: {}: held {:.2} s in all at ({:.1}, {:.1}), beside a teleporter pad's plate (#944)", m.sim_time, unit_name(m), h.held, at.x, at.y);
    }
    if h.tries == 0 {
        if m.router.edge_tried.is_none() {
            m.router.edge_tried = Some(at);
            plan_again(m, g, dest, "held beside a teleporter pad (#944)");
            m.router.avoid.feelers_off = DOOR_FEELERS_OFF;
        }
        return;
    }
    if !gets_onto(a, m, g, &pad) {
        return;
    }
    if let Ok((route, _)) = search(m, g, Some(pad.entry), dest, None) {
        start(m, g, route.entries, "by the teleporter pad it's held beside (#944)");
        m.router.dest = Some(dest);
        m.router.avoid.feelers_off = DOOR_FEELERS_OFF;
    }
}

/// The teleporter pad whose plate keeps a deathmatch bot at `me` from setting out on a route of `entries` (#944, Reloaded's own): one on its straight way to the first of
/// them that the route doesn't take next (`nav::takes`), with no way round it that its body gets by (`nav::Graph::round_plate`, as the walk asks it each frame, `round_plate`).
/// mp6's pads stand in arches, with a pillar where a corner of the way round would be: from behind the one at (11.4, 5.0) there was no way round to 79 % of the
/// places across it, and behind those at (-45.4, -48.4), (17.7, -25.2) and (-40.4, 42.8) is a corner of floor with no other way out. `a`: the level's arena.
fn barred<'g>(a: &world::Arena, g: &'g Graph, (me, grace): (Vec3, f32), entries: &[Entry]) -> Option<&'g nav::Pad> {
    let first = entries.first()?;
    let to = first.point.map_or(first.at, |p| g.nodes[p as usize].at);
    let taken = |p: &nav::Pad| nav::takes(entries, p);
    let pad = g.plate_between(me, to, taken)?;
    g.round_plate(me, to, taken, |by| super::nav::body_by(a, me.xz(), me.y + GROUND, by, grace)).is_none().then_some(pad)
}

/// The plan's first-entry drop (FUN_00041320, `Graph::plan`) taken back for a deathmatch bot at `me` (#915, Reloaded's
/// own) where the straight way from where it stands to the route's new first entry isn't walkable on the level's
/// ground (play_nav.rs `ground_way`): the drop's corridor test (FUN_000410a0) looks for walls alone, and on an arena it
/// took bots up a step onto a ramp's side (`ground_way`'s case on mp1: on main, 546043a4, the Ugly Mutant ran 15 m along
/// the ramp's foot, 11.5 s off its own point's level, seed 1 from 124.33 s). The dropped point goes back in first, as the
/// search found it, and the walk closes to 0.6 m of it before it goes on (`hold_corner`: a drop is mostly from within the
/// 2 m a point counts as reached from). Why, for the log; None when nothing was dropped or the way is walkable, or when
/// the first entry is a teleporter pad's whose plate the bot stands on (#858: it is there, and its wait on the pad,
/// `nav::PadWait`, goes on with the new route, `Walker::keep_pad`). `a`: the level's arena; `body`: the bot's body has to
/// get there too (play_nav.rs `body_way`), asked where an edge held it (#943, `leave_edge`): on mp2 the Ugly Mutant
/// (`BF_BOTS_SEED=5`, 139.00 s) stood at (-19.7, 9.5), the ground on to h_18fb71d5 walkable and the end of a wall beside it in
/// its body's way, its own point h_03f2206f, 1.9 m off with a clear link there, dropped at each plan. Nor is a way with a
/// teleporter pad's plate on it walkable that the bot can't get round (#944, `barred`): the plan's drop leaves out a line over
/// a plate, not one right beside it, where the stop holds a bot too. On a made map (#720) its body always has to: only the way
/// from its own point is a link that was tested, and one that had run wide of that stood at a kerb of over half a metre, whose
/// lower end the link goes over (Deep Relay).
fn keep_first(a: &world::Arena, g: &Graph, (me, grace): (Vec3, f32), body: bool, route: &mut Route) -> Option<String> {
    let d = route.dropped?;
    let first = route.entries.first().and_then(|e| e.point)?;
    if g.pad_entry(first).is_some_and(|p| p.plate.holds(me)) {
        return None;
    }
    let way = if body || g.made.is_some() { super::nav::body_way } else { super::nav::ground_way };
    let why = match barred(a, g, (me, grace), &route.entries) {
        Some(_) => PLATE_ON_WAY.to_string(),
        None => way(a, me.xz(), me.y + GROUND, &g.nodes[first as usize], grace, floor_to(g, first)).err()?,
    };
    route.entries.insert(0, Entry { at: g.nodes[d as usize].at, point: Some(d) });
    route.dropped = None;
    Some(why)
}

/// A deathmatch bot `m`'s route to `to` planned from a point it can walk to (#915's review, Reloaded's own; `to` and
/// `within` as `plan_within` takes them), asked where the straight way on past its own point isn't walkable
/// (`keep_first`): where its body can't walk to its own point either, that becomes the nearest one it can walk to
/// (`unreachable_own`, which the stuck rule asks 2 s later) and the route starts there. The own point is the nearest in
/// sight (FUN_0014f860), which on an arena can be up on a walkway the bot stands beside: on this change's first round
/// mp1's Hunter Lord (`BF_BOTS_SEED=6`, 86.67 s) stood at (-5.8, 19.8) on the ramp that goes up to the walkway, 1.5 m
/// under its own point h_06c109de on it, its target east along the walkway, and ran down the ramp along the walkway's
/// side, under its route. Held to that point (`hold_corner`) a bot put on the same spot pushed at the walkway's side for
/// the stuck rule's 2 s. The point the route starts from, the route and its search; None, the own point as it was, where
/// the bot can walk to it, can walk to no other in sight or has no route from the other. `a`: the level's arena.
///
/// (#944) Asked too where a teleporter pad's plate bars its way to the route's first entry (`barred`): its own point, the nearest in sight, can be across it, and the route
/// then starts on the bot's own side. Where no point is there to walk to, the way out is the pad itself: the route starts at its entry, the own point left as it is, and the
/// plate warps the bot, as it does a player who steps back on it from there. mp6's Hunter Lord (`BF_BOTS_SEED=1`, 117.93 to 133.60 s, the player standing at the same pad)
/// had his routes start across the plate, with every goal, and ran or dashed at its side, though the floor behind him was open to the east.
fn plan_afoot(a: &world::Arena, m: &mut Player, g: &mut Graph, to: Dest, within: Option<f32>) -> Option<(u32, Route, nav::Found)> {
    let (own, own_at) = (m.router.own.point?, m.router.own_at);
    let p = match unreachable_own(a, m, g, own) {
        Some((_, p)) => p,
        None => way_by_pad(a, m, g, own)?,
    };
    let Ok((route, found)) = search(m, g, Some(p), to, within) else {
        (m.router.own.point, m.router.own_at) = (Some(own), own_at);
        return None;
    };
    Some((p, route, found))
}

/// Starts `m`'s walk of `entries`, a route found some other way than the search (FUN_00025730 with
/// its third argument 1, as FUN_00029a00 calls it after the link walk `Graph::away`: no first-entry
/// drop, FUN_00041320 belongs to the search's plan), logged with `why`; the route it had reset, its
/// corner point kept (brain+0x9dc). A stuck detour or re-route plans to the route's last point.
///
/// A deathmatch bot's way to the first of them can be barred by a teleporter pad's plate (#944, Reloaded's own; `barred`): nothing has tested it, and its own point, which
/// the link walk starts from, can be across the plate. A route to the last of them is then planned in its place, from the bot's own side (`plan_afoot`).
pub(super) fn start(m: &mut Player, g: &mut Graph, entries: Vec<Entry>, why: &str) {
    let over = ground_of(m).is_some_and(|a| barred(&a, g, (m.position, m.ledge_grace), &entries).is_some());
    if let Some(end) = entries.last().and_then(|e| e.point).filter(|_| over) {
        if plan(m, g, Dest::Point(end), why).is_ok() {
            return;
        }
    }
    let (me, own) = (m.position, m.router.own.point);
    let route = Route { entries, dropped: None };
    let (corner, pad, close) = m.router.walker.take().map_or((None, None, None), |mut w| {
        let kept = (w.corner, w.pad_kept(), w.close);
        w.reset(g);
        kept
    });
    let mut w = Walker::start(g, &route, true, own);
    w.corner = corner;
    w.keep_pad(pad);
    w.close = close;
    if log_level() > 0 {
        println!("t {:.2}: {}: route ({why}) from ({:.1}, {:.1}, {:.1}), own point {}: {} entries, {:.1} m between its points, {:.1} m to walk from here: {}", m.sim_time, unit_name(m),
                 me.x, me.y, me.z, label(g, own), route.entries.len(), g.route_length(&route.entries), w.remaining(g, me), list_entries(g, &route.entries));
    }
    m.router.walker = Some(w);
    m.router.dest = route.entries.last().and_then(|e| e.point).map(Dest::Point);
    m.router.within = None;
    // (#943: nothing tested this one: where an edge holds it, it's planned again once, `leave_edge`)
    m.router.edge_tried = None;
    m.router.last = Some(me);
}

/// A 105's route (#337, play_script_walk.rs): the event's points copied into the brain's route as
/// they are (0x17205b -> FUN_000182c0 -> FUN_00012680 -> FUN_00058c50: the list, its index 0, the
/// brain's mode 7), logged with `why`. No search runs, the first entry isn't dropped (FUN_00041320
/// belongs to the search's plan) and FUN_00025730's marks aren't made (the last point's
/// `DESTINATION`, the jump's take-off put first); the route it replaces is reset, its corner point
/// kept (brain+0x9dc), as `plan` and `start` do. The stuck handling's re-plan goes to the last
/// entry's point (`dest`), as FUN_00042280 and FUN_00042490 read it off the route.
pub(super) fn copy(m: &mut Player, g: &mut Graph, entries: Vec<Entry>, why: &str) {
    let (me, own) = (m.position, m.router.own.point);
    let corner = m.router.walker.take().and_then(|mut w| {
        let c = w.corner;
        w.reset(g);
        c
    });
    let target = entries.first().map_or(Vec3::ZERO, |e| e.point.map_or(e.at, |p| g.nodes[p as usize].at));
    m.router.dest = entries.last().and_then(|e| e.point).map(Dest::Point);
    m.router.within = None;
    m.router.last = Some(me);
    if log_level() > 0 {
        println!("t {:.2}: {}: route ({why}) from ({:.1}, {:.1}, {:.1}), own point {}: {} entries, {:.1} m between its points: {}", m.sim_time, unit_name(m),
                 me.x, me.y, me.z, label(g, own), entries.len(), g.route_length(&entries), list_entries(g, &entries));
    }
    let index = if entries.is_empty() { -1 } else { 0 };
    m.router.walker = Some(Walker { entries, index, keep: true, best: f32::MAX, target, corner, ..Default::default() });
}

/// How the follow or Move To goes this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// toward `target` (the route's steering target, brain+0x478), `along` m of the walk left
    Go { target: Vec3, along: f32 },
    /// standing: the follow's holds, no route (the pace level at 1 is the caller's, `pace`)
    Stand,
    /// at the route's end, Move To's point reached
    There,
}

/// FUN_0004e8f0 on `m`'s route, when it has one: the follow's resets (state 0 within d2 of a
/// leader who isn't running and at its route's end, state 5 at its cover point; play_follow.rs).
pub fn stop(m: &mut Player, g: &mut Graph) {
    if m.router.walker.is_some() {
        m.router.drop_route(g);
    }
}

/// GOAL_MOVE_OUT on a route (its start 0x45d00, its update FUN_00045fa0): for each order (the
/// point as ordered, `point`), a route to the point (brain+0x8ac: the cursor's point, the order's
/// position matching it; for another position the valid point nearest it that the cursor would
/// take, bit 14 set and bit 15 clear), or with no point to its own point (FUN_00058b60); then
/// walked at 2 m (FUN_00026d80 at 2.0) to its end, at the pace the caller asks and the level
/// allows (`pace`). `There` at the end (the caller's GUARD and e635ecc6); `Stand` with no route (the update stands facing, its route empty: what the start
/// does when it finds none isn't read).
///
/// **On a made map (#720, Reloaded's own)** it goes to the place itself (`made_dest`), and what the graph has no way over it goes
/// straight, as without one: None, the caller's straight walk (play_orders.rs `move_out`). The graph leaves out floors steeper
/// than 45 degrees, which the movement climbs up to 65: its first build went to the point nearest the place and said it was there,
/// at the foot of a hill 9 to 12 m short of its top, where the straight walk without a graph climbed it. Straight too where its
/// route ends short of the place (held on its last way there, or gone round what holds it). Once it is on another part of the graph
/// on its way, down off a ledge, say, its way is looked for anew from there.
pub fn move_out(m: &mut Player, g: &mut Graph, point: Option<Vec3>) -> Option<Way> {
    if let Some(s) = m.router.straight.filter(|s| s.on && Some(s.to) == point) {
        if s.part == g.part(m.router.own.point) || s.turns >= STRAIGHT_TURNS {
            direct(world::arena().as_deref(), m, s.to);
            return None;
        }
        m.router.straight = Some(Straight { on: false, turns: s.turns + 1, ..s });
        m.router.drop_route(g);
    }
    // (the place on a made map, None on any other)
    let made = point.filter(|_| g.made.is_some());
    if m.router.ordered != point || (m.router.walker.is_none() && m.router.dest.is_none()) {
        m.router.drop_route(g);
        let to = match made {
            Some(p) => made_dest(world::arena().as_deref(), m, g, p),
            None => point.and_then(|p| {
                g.nodes.iter().position(|n| n.at.distance_squared(p) < 1e-6).map(|i| i as u32).or_else(|| {
                    g.nodes.iter().enumerate().filter(|(i, n)| g.valid(*i as u32) && n.flags & WorldPoint::BIT_14 != 0 && n.flags & WorldPoint::BIT_15 == 0)
                        .min_by(|a, b| a.1.at.distance_squared(p).total_cmp(&b.1.at.distance_squared(p))).map(|(i, _)| i as u32)
                })
            }).or(m.router.own.point).map(Dest::Point),
        };
        m.router.ordered = point;
        let planned = to.map(|to| plan(m, g, to, "Move To"));
        match (planned, made) {
            (Some(Ok(())), _) => {}
            (_, Some(p)) => return go_straight(m, g, p),
            (None, None) => return Some(Way::Stand),
            (Some(Err(_)), None) => {
                // (an empty route: it stands, MOVE_OUT kept; `dest` keeps the order planned)
                m.router.dest = to;
                return Some(Way::Stand);
            }
        }
    }
    // (no route: the plan found none, or on a made map it was ended before its walk's end)
    if !m.router.walking() {
        return made.map_or(Some(Way::Stand), |p| arrived(m, g, p));
    }
    // (the last point before a place off the graph is walked up to, as far as a corner: the way on was looked at from there)
    let last = made.is_some_and(|p| matches!(m.router.dest, Some(Dest::Point(q)) if g.nodes[q as usize].at.distance_squared(p) >= 1e-6));
    let s = step(m, g, nav::ARRIVE, if last { nav::CORNER_RADIUS } else { nav::ARRIVE });
    if !s.walking {
        return made.map_or(Some(Way::There), |p| arrived(m, g, p));
    }
    let w = m.router.walker.as_ref().expect("walking");
    Some(Way::Go { target: s.target, along: w.remaining(g, m.position) })
}

/// The end of `m`'s route to `place` on a made map (`move_out`): `There` within THERE of it, else straight on.
fn arrived(m: &mut Player, g: &mut Graph, place: Vec3) -> Option<Way> {
    if is_there(m, place) { Some(Way::There) } else { go_straight(m, g, place) }
}

/// Whether `m` is at the place `place` of its Move To: within THERE m across, and on the floor there, not over it or under it: within
/// THERE_HIGH m of its height, or with a straight way to it, on a hill's side of over 50 degrees.
pub fn is_there(m: &Player, place: Vec3) -> bool {
    m.position.xz().distance(place.xz()) < THERE
        && ((m.position.y + GROUND - place.y).abs() < THERE_HIGH || world::arena().is_some_and(|a| straight_to(&a, m, place)))
}

/// `m`'s Move To to `place` goes straight from here (`move_out`): its route, if it had one, dropped, and its way looked at (`direct`). None,
/// which says so.
fn go_straight(m: &mut Player, g: &mut Graph, place: Vec3) -> Option<Way> {
    let turns = m.router.straight.filter(|s| s.to == place).map_or(0, |s| s.turns);
    m.router.drop_route(g);
    m.router.straight = Some(Straight { to: place, part: g.part(m.router.own.point), turns, on: true });
    direct(world::arena().as_deref(), m, place);
    if log_level() > 0 {
        println!("t {:.2}: {}: Move To: straight from ({:.1}, {:.1}, {:.1}) to ({:.1}, {:.1}, {:.1}), the rest of its way not the graph's (#720)", m.sim_time,
                 unit_name(m), m.position.x, m.position.y + GROUND, m.position.z, place.x, place.y, place.z);
    }
    None
}

/// Where a Move To to `place` goes by the graph of a made map (#720, `move_out`): to the point it is the place of (the cursor's place
/// is one's, and so is the one the hand-over sends to); else to the place itself, beside the point of the ground there; each where a way leads there
/// from `m`'s own point; else to the last point before the place (`off_graph`), from which the rest is straight. None where all of it is.
/// `a`: the map's arena.
fn made_dest(a: Option<&world::Arena>, m: &Player, g: &Graph, place: Vec3) -> Option<Dest> {
    let own = m.router.own.point;
    if let Some(p) = g.nodes.iter().position(|n| n.at.distance_squared(place) < 1e-6).map(|p| p as u32).filter(|&p| g.joined(own, Some(p))) {
        return Some(Dest::Point(p));
    }
    let made = g.made.as_ref()?;
    let floor = made.field.under(place).filter(|&f| made.point_of(f).is_some_and(|p| g.valid(p) && g.joined(own, Some(p))));
    if let Some((f, point)) = floor.and_then(|f| Some((f, made.point_of(f)?))) {
        return Some(Dest::Beside { at: place.with_y(made.field.place(f).y - GROUND), point });
    }
    let a = a?;
    if straight_to(a, m, place) {
        return None;
    }
    off_graph(a, m, g, floor_under(a, place)).map(Dest::Point)
}

/// The last point of `m`'s way to `to`, the floor at a place off the ground of a made map's graph, or off `m`'s part of it, with no straight
/// way there from where `m` stands (#720, `made_dest`): of the points nearest the place each way round it (LAST_WAYS, LAST_LEG), the
/// one from which a body gets there straight (play_nav.rs `way_from`: the ground up to the movement's 65 degrees) that is least out of the way;
/// else the point nearest the place, None of none. `a`: the map's arena.
fn off_graph(a: &world::Arena, m: &Player, g: &Graph, to: Vec3) -> Option<u32> {
    let (me, own) = (m.position.xz(), m.router.own.point);
    let mut round = [None::<(f32, u32)>; LAST_WAYS];
    let mut nearest = None::<(f32, u32)>;
    for (i, n) in g.nodes.iter().enumerate().map(|(i, n)| (i as u32, n)).filter(|&(i, _)| g.valid(i) && g.joined(own, Some(i))) {
        let off = n.at - to;
        let far = (off.length(), i);
        let nearer = |b: Option<(f32, u32)>| b.is_none_or(|b| far.0 < b.0);
        if nearer(nearest) {
            nearest = Some(far);
        }
        if off.xz().length() <= LAST_LEG {
            let way = &mut round[(((off.z.atan2(off.x) / std::f32::consts::TAU + 1.0) * LAST_WAYS as f32) as usize) % LAST_WAYS];
            if nearer(*way) {
                *way = Some(far);
            }
        }
    }
    let long = |p: u32| {
        let at = g.nodes[p as usize].at.xz();
        me.distance(at) + at.distance(to.xz())
    };
    let mut round: Vec<u32> = round.into_iter().flatten().map(|n| n.1).collect();
    round.sort_by(|&p, &q| long(p).total_cmp(&long(q)));
    round.into_iter().find(|&p| super::nav::way_from(a, &g.nodes[p as usize], to, m.ledge_grace).is_ok()).or(nearest.map(|n| n.1))
}

/// The liquid guard on `m`'s way `dir` (xz; the steered direction, play_avoid.rs `steer`)
/// (play_liquids.rs `burning_ahead`): the safety net behind the routes, true when its next step
/// would go into a liquid that burns. BF_LIQUID_LOG says so twice a second.
pub fn shore(m: &mut Player, dir: Vec2, dt: f32) -> bool {
    if dir.length() < 1e-4 {
        return false;
    }
    let held = world::arena().is_some_and(|a| liquids::burning_ahead(&a, m, dir.normalize()));
    if held && std::env::var("BF_LIQUID_LOG").is_ok() && (m.sim_time * 2.0).floor() != ((m.sim_time - dt) * 2.0).floor() {
        println!("t {:.2}: {} waits at a liquid that burns on its route (the routes' safety net), at {:.2}", m.sim_time, unit_name(m), m.position);
    }
    // (#933: held there as one pressed into a wall is, `walk_held`)
    m.router.ashore |= held && bot(m);
    held
}

/// FUN_00041870 for `m` (from the AI update, 0x1b17f): with a route under way, every friend
/// (`mates`: not hostile, alive) within BLOCKER_NEAR whose pace is under 3, whose own point
/// is the member's current point, its own point or the point its look-ahead skipped, and that
/// lies its way (BLOCKER_DOT), is a blocker: its point gets +0x28 bit 3 (`AVOID`) for this step
/// (a point that had it already keeps it). With one, and the member or the first blocker inside
/// one of the level's prisms (brain+0x3c4 bit 10; or the blocker's brain+0x3c8 set, not
/// modelled):
///  - the first blocker's point the route's last: the last entry dropped (FUN_00040f70) and the
///    route done (route+0x20), so the walk ends there;
///  - else the flood from the member's own point to the route's next point round the marked ones
///    (FUN_000594a0, BLOCKER_FLOOD): found, the route becomes the flood's way and the old route's
///    entries after that point (FUN_00041810), started (FUN_00025730) with the cap at most 3 for
///    0.5 s; none and the blocker a human player's (FUN_00112800): the member waits (cap 1,
///    brain+0x370 counting), and after BLOCKER_WAIT in MOVE_OUT it's GUARD with 12d51a1c.
///
/// Outside the prisms nothing but the wait's count reset (brain+0x370 = 0). The marks are cleared
/// at the end: they only steer the flood. The demo reads no prisms, so this runs only with
/// BF_TEST_PRISM=1.
fn blocker(m: &mut Player, mates: &[Mate], g: &mut Graph, dt: f32) {
    let Some(w) = m.router.walker.as_ref().filter(|w| w.walking()) else { return };
    let me = m.position;
    let (current, own, skipped) = (w.current(), m.router.own.point, w.skipped);
    let mut marked: Vec<(u32, bool)> = vec![];
    let mut first: Option<Mate> = None;
    for mate in mates.iter().filter(|x| x.who != m.who() && x.team == m.team) {
        if (me - mate.at).length_squared() >= BLOCKER_NEAR * BLOCKER_NEAR || !mate.slow {
            continue;
        }
        let (Some(op), Some(cur)) = (mate.point, current) else { continue };
        if !(cur == op || own == Some(op) || skipped == Some(op)) {
            continue;
        }
        let to_mate = (mate.at - me).normalize_or_zero();
        let to_cur = (g.nodes[cur as usize].at - me).normalize_or_zero();
        if to_cur.x * to_mate.x + to_cur.z * to_mate.z <= BLOCKER_DOT {
            continue;
        }
        first.get_or_insert(*mate);
        let had = g.nodes[op as usize].state & nav::AVOID != 0;
        g.nodes[op as usize].state |= nav::AVOID;
        marked.push((op, had));
    }
    let Some(b) = first else { return };
    let log = log_level() > 0;
    let (who, now) = (unit_name(m), m.sim_time);
    if !(in_prism() || b.prism) {
        m.router.wait = 0.0;
    } else {
        let w = m.router.walker.as_mut().expect("walking");
        let mut wait = false;
        if Some(marked[0].0) == w.last() {
            // (FUN_00040f70: walking to the last entry it steps back one; the last dropped)
            let n = w.entries.len() as i32;
            if w.index == n - 1 {
                w.index = n - 2;
                w.best = f32::MAX;
                w.skipped = None;
            }
            w.entries.pop();
            w.done = true;
            if log {
                println!("t {now:.2}: {who}: a friend stands on its route's last point {}: the route is done", label(g, Some(marked[0].0)));
            }
        } else {
            let next = w.next();
            let path = own.zip(next).and_then(|(o, nx)| g.flood(o, BLOCKER_FLOOD, |p| p == nx));
            match path {
                Some(path) => {
                    let nx = *path.last().expect("the flood's way ends at the next point");
                    let mut list: Vec<Entry> = path.iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect();
                    if let Some(k) = w.entries.iter().position(|e| e.point == Some(nx)) {
                        list.extend_from_slice(&w.entries[k + 1..]);
                    }
                    if log {
                        println!("t {now:.2}: {who}: a friend in its way at {}: the way round it to {} ({} entries): {}", label(g, b.point), label(g, Some(nx)), list.len(),
                                 list_entries(g, &list));
                    }
                    let corner = w.corner;
                    w.reset(g);
                    let mut nw = Walker::start(g, &Route { entries: list, dropped: None }, true, own);
                    nw.corner = corner;
                    m.router.walker = Some(nw);
                    if m.router.cap >= NO_CAP {
                        m.router.set_pace(3, BLOCKER_RUN);
                    }
                }
                None => wait = b.human,
            }
        }
        if wait {
            let r = &mut m.router;
            r.wait += dt;
            r.set_pace(1, BLOCKER_RUN);
            if log {
                println!("t {now:.2}: {who}: no way round the player in its way at {}: waits ({:.1} s)", label(g, b.point), r.wait);
            }
            if r.wait >= BLOCKER_WAIT && m.command.mode == brain::Mode::MoveOut {
                m.router.drop_route(g);
                m.router.wait = 0.0;
                if log {
                    println!("t {now:.2}: {who}: waited {BLOCKER_WAIT} s in Move To: GUARD, asks 12d51a1c");
                }
                super::orders::order(m, brain::Mode::Guard, None, now);
                chatter::say(m, LINE_BLOCKED);
            }
        }
    }
    for (p, had) in marked {
        if !had {
            g.nodes[p as usize].state &= !nav::AVOID;
        }
    }
}

/// FUN_000425b0: `m` put at the point `p`, WARP_LIFT up, its feet on the floor under that: the stuck rule's third
/// stuck, and `walk_held`'s.
fn put_at(m: &mut Player, g: &Graph, p: u32) {
    let at = g.nodes[p as usize].at + Vec3::Y * WARP_LIFT;
    let feet = floor_y(at.x, at.z, at.y + STEP_UP, world::Mover::Ai.body());
    m.position = Vec3::new(at.x, feet - GROUND, at.z);
    m.prev_xz = at.xz();
    m.fall_from = feet;
    m.vy = 0.0;
    m.height = 0.0;
    m.router.last = Some(m.position);
}

/// Whether the way a character's legs go is its own (#869, `walk_held`): a move it asks for (`Router::asked` 2 or more, as
/// `stuck`'s `pushing`) or a dodge it plays (`Action::Dodge`, or the motion types 15 to 18, play_cover.rs MT_DODGE_LEFT
/// to MT_DODGE_SHORT_RIGHT, as play_brain.rs `quick` takes them). Not a knock-back's (a hit reaction playing,
/// `enemies::reaction_playing`: the move asked stays through it).
fn own_move(m: &Player) -> bool {
    let dodge = |mt: i64| (cover::MT_DODGE_LEFT..=cover::MT_DODGE_SHORT_RIGHT).contains(&mt);
    !enemies::reaction_playing(m)
        && (m.router.asked >= 2
            || matches!(m.action, Action::Dodge { .. })
            || m.enemy.motion.is_some_and(|p| dodge(p.mt))
            || m.enemy.drive.is_some_and(|d| dodge(d.mt)))
}

/// Whether a deathmatch bot's body got on by itself in a frame, its velocity `now` (m/s, across) after `before` in the frame
/// before, so that `walk_held` doesn't put it on in that frame (#970, Reloaded's own): at HELD_SPEED or more, and not back
/// against a move as fast in the frame before (a pinned body's own, near nothing, sets no way to go back along). A body
/// that's held mostly stays, slides along its wall at 0.05 to 0.15 m/s or shakes back and forth, each frame undoing the one
/// before; one that has got free goes on, at its walk (1.1 m/s at the slowest), whichever way that is, a bot that set off
/// again after a detour's stand often back past its spot. But a held one can swing along its wall at 0.6 to 2.7 m/s (mp1,
/// mp6), which by this alone is getting on: `walk_held` bounds what it passes over (PASS_OUT, PASS_ROOM).
fn got_on(before: Vec2, now: Vec2) -> bool {
    let back = before.length() >= HELD_SPEED && now.dot(before) < 0.0;
    now.length() >= HELD_SPEED && !back
}

/// A deathmatch bot `m`'s walk along a route that gets it nowhere (#869 for the drop stop, #933 for whatever else holds
/// it; Reloaded's own), asked each frame of `dt` s once its move and every hold on it are made (play.rs `update_player`).
/// It asks where the body is, not what stops it: the drop stop, a liquid's shore, a wall, a truss's leg, a crate. A frame
/// counts when the bot goes by its own move (`own_move`), its legs at HELD_SPEED or more (`Player::last_velocity`: the
/// step before anything stops it) or its walk stood short of a liquid that burns (`shore`; not in a detour's stand, its
/// pace level 1). Gone on for HELD_OUT at one spot (`Hold::count`), over a change of goal, a new route and a detour's stand,
/// which all start the stuck rule's time again (as the hunt or the roam turns about to a new way this one's is cut back: `set_off`):
///  - it's put at its route's current point (`put_at`);
///  - on its way straight to a character with its own world point there is no such point (FUN_000416a0's one-entry route,
///    a bare position), and its goals would plan the same way again at the route's end for as long as they run (mp1's Tex,
///    his target 3.7 m off behind a wall, ran in place 16.8 s in GOAL_PURSUE): the route is over, and that way is refused
///    it from here (`no_way`).
///
/// On a made map (#720) its route is planned again first, at HELD_AGAIN (`Router::replan`): by its own point where the way on
/// from here isn't clear (`keep_first`), whose links are.
///
/// Neither happens in a frame in which its body got on by itself (`got_on`, #970): the count stands, so a bot that is really
/// held is put in the next one in which it doesn't. Nor does the count end as the body moves on out of its hold's room: once
/// passed over it is due till the body is PASS_ROOM from where that began (it has walked off), and after PASS_OUT of
/// passed-over frames it is put all the same. With no passed-over frame for over HELD_GAP the passing over has lapsed, as a
/// hold does.
///
/// Whether it was put. One in the air or on a slide goes where that takes it, one with no route has nowhere to be put, and
/// a frozen frame (`dt` 0: the pause menu, the item list) counts nothing.
///
/// The frames in a row in which the stop at an edge took such a move back whole (`Router::at_edge`, play.rs's ground loop)
/// are counted here too, in `Router::edge`, for `leave_edge` (#943): one frame that gets it on, along the edge or away from
/// it, starts them again.
pub fn walk_held(m: &mut Player, g: Option<&Graph>, dt: f32) -> bool {
    let (now, at) = (m.sim_time, m.position.xz());
    let ashore = std::mem::take(&mut m.router.ashore) && m.router.cap >= 2;
    let edge = std::mem::take(&mut m.router.at_edge);
    m.router.no_way = m.router.no_way.filter(|(spot, _)| spot.distance(at) <= NO_WAY_ROOM);
    m.router.edge_tried = m.router.edge_tried.filter(|spot| spot.distance(at) <= NO_WAY_ROOM);
    // (a frozen frame moves nothing and counts nothing: the last move stands)
    if dt <= 0.0 {
        return false;
    }
    // (#970: how fast its body came in this frame, over every hold on it, and in the frame before, each by its own frame)
    let (was, before) = m.router.stood.unwrap_or((at, Vec2::ZERO));
    let velocity = (at - was) / dt;
    m.router.stood = Some((at, velocity));
    // (#970: passing it over is done once its body is PASS_ROOM from where that began, or long after)
    m.router.passed = m.router.passed.filter(|p| p.from.distance(at) <= PASS_ROOM && now - p.last <= HELD_GAP);
    let going = ashore || m.last_velocity.xz().length() >= HELD_SPEED;
    // (#720: one of the squad stood at a shore, which only a made map holds one at for long, has no move asked: its follow and
    // its Move To stand there, play.rs `squad_ai`, play_orders.rs, where a bot's goals go on asking)
    let made = g.is_some_and(|g| g.made.is_some());
    let own = own_move(m) || (ashore && made && !enemies::reaction_playing(m));
    let walks = going && m.router.walking() && !m.action.airborne() && !m.slide_active && own;
    // (#943: the frames in a row the stop at an edge has taken the whole of its walk back)
    m.router.edge = if edge && walks { m.router.edge + dt } else { 0.0 };
    if !walks {
        return false;
    }
    m.router.holds = Hold::count(m.router.holds, now, at, dt);
    let count = m.router.holds[0].map_or(0.0, |h| h.held);
    // (#720: on a made map its route planned again first, once a hold)
    if made && (HELD_AGAIN..HELD_AGAIN + dt).contains(&count) {
        m.router.replan = Some("held on its way (#720)");
    }
    // (due: its hold counted out, or passed over already, #970)
    if count < HELD_OUT && m.router.passed.is_none() {
        return false;
    }
    let (on, spent) = (got_on(before, velocity), m.router.passed.map_or(0.0, |p| p.spent));
    let held = m.router.passed.map_or(count, |p| p.held.max(count));
    // (#970: not in a frame it gets on in by itself, for PASS_OUT of such frames at the most; the count stands)
    if on && spent + dt / 2.0 < PASS_OUT {
        let first = m.router.passed.unwrap_or(Passed { from: at, spent: 0.0, last: now, held });
        m.router.passed = Some(Passed { spent: spent + dt, last: now, ..first });
        if log_level() > 0 {
            println!("t {now:.2}: {}: its walk held {held:.1} s at ({:.1}, {:.1}), but its body got on {:.2} m this frame: not put yet (#970)", unit_name(m),
                     at.x, at.y, velocity.length() * dt);
        }
        return false;
    }
    let (Some(g), Some(w)) = (g, m.router.walker.as_mut()) else { return false };
    let (to, aim) = (w.current(), w.target_now(g));
    w.done |= to.is_none();
    (m.router.holds, m.router.passed) = ([None; 2], None);
    if log_level() > 0 {
        let what = match to {
            Some(p) => format!("put at its route's current point {} (FUN_000425b0, #869), {:.1} m on", label(g, Some(p)), g.nodes[p as usize].at.xz().distance(at)),
            None => "no way straight on from here, the route is over (#933)".to_string(),
        };
        // (how its body went in this frame, and how much of the time was passed over)
        let how = if on { ", passed over long enough" } else if velocity.length() >= HELD_SPEED { ", back the way it came" } else { "" };
        let after = if spent > 0.0 { format!(", after {spent:.2} s passed over") } else { String::new() };
        println!("t {now:.2}: {}: its walk held {held:.1} s at ({:.1}, {:.1}){}: {what}; its body moved {:.2} m this frame{how}{after}", unit_name(m),
                 at.x, at.y, if ashore { ", short of a liquid that burns" } else { "" }, velocity.length() * dt);
    }
    match to {
        Some(p) => put_at(m, g, p),
        None => m.router.no_way = aim.map(|aim| (at, aim)),
    }
    to.is_some()
}

/// Whether the way from where a deathmatch bot `m` is to the character `to` is the straight one it was held on here (#933,
/// `walk_held`): the two's own points the same, so a plan has no search to make (FUN_000416a0's one-entry route), the bot
/// within NO_WAY_ROOM of the spot still and the character within NO_WAY_MOVED of where that way went. The goals that run
/// at their target ask it before they plan and take it for no route, which each has its answer to: GOAL_PURSUE ends
/// (play_goals.rs `pursue_start`), the attack goal's approach marks its target unreachable for 2 s (`approach_route`), the
/// close-in goes to a start point (play_bot_close.rs `route`). The hunt starts that way all the same, and at once looks for
/// a point that sees its target (`held_on`, play_bot_hunt.rs `held_there`, #939, #951).
pub fn no_way(m: &Player, to: Dest) -> bool {
    let held = held_on(m, to);
    if held && log_level() > 0 {
        println!("t {:.2}: {}: held on the straight way to its target from here: no route (#933)", m.sim_time, unit_name(m));
    }
    held
}

/// `no_way`'s test with no line in the log: a deathmatch bot's hunt asks it of everyone, each frame (#951, play_bot_hunt.rs `known`).
pub fn held_on(m: &Player, to: Dest) -> bool {
    let Dest::Character { at, point: Some(point) } = to else { return false };
    m.router.own.point == Some(point) && m.router.no_way.is_some_and(|(_, aim)| aim.distance(at) <= NO_WAY_MOVED)
}

/// `m` sets off by another way from where its walk was held: a deathmatch bot whose hunt has looked for a point that sees its target, or whose
/// new way starts behind it (#951, play_bot_hunt.rs `off_the_wall`). The count of its hold (`walk_held`) is cut back to leave `room` s of
/// HELD_OUT, the time its feelers are off for. The hunt's own 1.5 s at the wall and its look, up to 1 s at 15 fps, had used most of it up,
/// and a bot was put on 0.3 to 0.7 s into its turn: at mp1's corner, 6 of the 91 times one of 17 types left a player behind the wall alone,
/// up to 5.2 m on, past the wall and beside him. With nothing in the way each is half a metre off there within 0.8 s. (Not the whole of
/// HELD_OUT again: with that a bot whose new way another one stood in was at mp1's wall for 5.6 s.) Any passing over of it is done too
/// (#970), or it would be put as soon as it stood.
pub fn set_off(m: &mut Player, room: f32) {
    for h in m.router.holds.iter_mut().flatten() {
        h.held = h.held.min(HELD_OUT - room);
    }
    m.router.passed = None;
}

/// `m` held where it stands on its straight way to `aim`, as `walk_held` leaves it, for the tests of the goals that ask
/// `no_way`, and of the hunt (`held_on`).
#[cfg(test)]
pub fn mark_no_way(m: &mut Player, aim: Vec3) {
    m.router.no_way = Some((m.position.xz(), aim));
}

/// `m`'s walk held for `held` s where it stands, as `walk_held` counts it, for the hunt's tests.
#[cfg(test)]
pub fn mark_held(m: &mut Player, held: f32) {
    m.router.holds = [Some(Hold { at: m.position.xz(), held, last: m.sim_time, tries: 0 }), None];
}

/// How long (s) that count says, 0 with none, for the hunt's tests.
#[cfg(test)]
pub fn held_for(m: &Player) -> f32 {
    m.router.holds[0].map_or(0.0, |h| h.held)
}

/// FUN_000426b0 for `m` (from the AI update, 0x1b18b): with a route and the pace level at 2 or
/// more (0x426f7; under 2 the time is 0), the squared distance (3D) from its position to the
/// current target (FUN_000233d0) over the best so far (route+0x18, FLT_MAX at each new target)
/// adds the frame's time to route+0x1c, one under or equal is the best and the time 0 (0x42760-
/// 0x4278f: no margin, #344; `progress`, where a member asking to move that hasn't moved at all is
/// no closer, the demo's, and a deathmatch bot has to come HEADWAY nearer, Reloaded's own, #933).
/// Past STUCK_AFTER (time 0 again; the speed factor char+0x720 at 0.01 or under would be put back to
/// 1 and nothing more: the demo's is never under 1, FUN_00048270; char+0x250 bit 0, the own point
/// wanted, set: the demo's always is):
///  - its own point the same as at the last stuck, the count (brain+0x9c4) over 1: put at the
///    route's current entry's point (FUN_000425b0 with it in EAX, 0x42839-0x42857: vtable +0x48
///    with the point's position + 0.25 m, then FUN_0004c5e0; medium: read as a set-position, here
///    its feet on the floor under that). For a bare position (the follow's one-entry route to a
///    leader whose own point is the member's, FUN_00022d70) FUN_000425b0 does nothing (it tests
///    EAX) and the game's member pushes on until its leader moves d3 off; the demo ends the route
///    there (route+0x20), so the follow's state 0 plans again at once (play_follow.rs): the demo's.
///    A deathmatch bot's count then starts again (#970, Reloaded's own): the game's goes on, so a
///    bot back at the corner would be put at once at its next stuck there;
///  - else the detour (`detour`, FUN_00042280), and when its search finds nothing, for a brain out
///    of the squad (brain+0x3c4 bit 8 clear: the level's enemies, #336) whose target was seen in
///    the last second, GOAL_ATTACK_GUARD pushed for 6 s (FUN_00042620, play_goals.rs
///    `stuck_guard`: the goal it ran ended, the route with it), else the re-route (`reroute`,
///    FUN_00042490). A character walking a cutscene's 105 (brain mode 7, `Player::script_walk`)
///    never takes the guard: the push is a goal, and mode 7's goal goes on (#337); the game's re-route
///    follows. Where the detour finds nothing for one, the demo's stopgap (play_script_walk.rs
///    `straight`, not the game's) walks the rest of its points in straight lines instead.
///
/// `a`: the level's arena, for a deathmatch bot's pick of another own point (`unreachable_own`, #915).
fn stuck(a: Option<&world::Arena>, m: &mut Player, g: &mut Graph, dt: f32) {
    let me = m.position;
    let (cap, pushing, is_bot) = (m.router.cap, m.router.asked >= 2, bot(m));
    let Some(w) = m.router.walker.as_mut().filter(|w| w.walking()) else { return };
    if cap < 2 {
        w.stuck = 0.0;
        return;
    }
    let Some(target) = w.target_now(g) else { return };
    let d2 = target.distance_squared(me);
    if progress(d2, w.best, pushing, is_bot) {
        w.best = d2;
        w.stuck = 0.0;
    } else {
        w.stuck += dt;
    }
    if w.stuck <= STUCK_AFTER {
        return;
    }
    w.stuck = 0.0;
    let short_of = w.current();
    let log = log_level() > 0;
    let who = unit_name(m);
    let r = &mut m.router;
    let own = r.own.point;
    r.stuck_count = if r.stuck_at == own { r.stuck_count + 1 } else { 0 };
    r.stuck_at = own;
    if log {
        println!("t {:.2}: {who}: stuck {STUCK_AFTER} s short of {} at ({:.1}, {:.1}), its own point {} ({} in a row there)", m.sim_time, label(g, short_of), me.x, me.z,
                 label(g, own), r.stuck_count + 1);
    }
    // (#915) a deathmatch bot stuck short of its own point, which it can't walk to: another it can walk to
    // (`unreachable_own`), but at the third stuck in a row, whose put below takes it to the one it has
    let own_short = short_of.filter(|_| short_of == own && m.router.stuck_count <= 1 && bot(m));
    let picked = own_short.zip(a).and_then(|(o, a)| unreachable_own(a, m, g, o));
    if let Some((was, p)) = picked {
        if log {
            println!("t {:.2}: {who}: can't walk to its own point {}: {} in its place, which the detour plans from (#915)", m.sim_time, label(g, Some(was)),
                     label(g, Some(p)));
        }
    }
    let r = &mut m.router;
    if r.stuck_count > 1 {
        match short_of {
            Some(p) => {
                let across = g.nodes[p as usize].at.xz().distance(m.position.xz());
                put_at(m, g, p);
                // (#970) a deathmatch bot's count of stucks in a row at one own point starts again after this put, Reloaded's
                // own: the game keeps it (brain+0x9c4, FUN_000426b0) and puts at once at every stick there after the third.
                // `walk_held`'s puts, Reloaded's own rule's, leave the count as it is
                if bot(m) {
                    (m.router.stuck_at, m.router.stuck_count) = (None, 0);
                    // (and `walk_held`'s passing over is done: it began where the bot was before this put, and a put of less
                    // than PASS_ROOM would leave it due, to be put a second time)
                    m.router.passed = None;
                }
                if log {
                    println!("t {:.2}: {}: put at its route's current point {} (FUN_000425b0), {across:.1} m on", m.sim_time, unit_name(m), label(g, short_of));
                }
            }
            None => {
                // (a bare position: no point to be put at; the demo ends the route, see above)
                if let Some(w) = r.walker.as_mut() {
                    w.done = true;
                }
                if log {
                    println!("t {:.2}: {who}: no point to be put at short of its route's end: the route is done (the demo's)", m.sim_time);
                }
            }
        }
        return;
    }
    if detour(m, g) {
        return;
    }
    // (a 105's walker: the push FUN_00042620 makes is a goal, which a brain in mode 7 doesn't run, so
    // its walk goes on; the game's re-route follows. The demo's stopgap takes its place where the
    // search found nothing round what stops it, the ledge the demo has no pass over: `straight`)
    if !m.script_walk.is_empty() {
        if script_walk::straight(m, g) {
            return;
        }
    } else if goals::stuck_guard(m) {
        m.router.drop_route(g);
        return;
    }
    reroute(m, g);
}

/// A deathmatch bot `m` that has to walk to its own point `own` (#915, Reloaded's own): stuck short of it (`stuck`), or
/// at a plan that can't go straight on past it (`plan_afoot`). Where its body can't walk the straight way to it
/// (play_nav.rs `body_way`), or a teleporter pad's plate is on it (#944, `over_plate`), its own point becomes the nearest point it can walk to (`walkable_point`). A stuck bot's
/// detour then plans from it: its search starts from a temporary point linked to the own point alone (FUN_0005a440) and
/// takes that point first even made invalid for the search (FUN_00042280), so with the point it had it planned the same
/// first leg again, and the stuck rule went round to its third stuck: on main (546043a4) mp2's Corporal Stout
/// (`BF_BOTS_SEED=1`) dashed into a rock's steep slivers at (-43.6, 43.1), its own point h_e0bf4ec7 behind the rock,
/// was stuck there at 113.60, 116.73 and 120.80 s and put on. The count of stucks in a row stays with the point it was
/// stuck at (brain+0x9c0 / +0x9c4), so where the own point upkeep takes that one back (`OwnPoint::update`, the nearest)
/// the third stuck there still puts the bot on (FUN_000425b0). Where the way is walkable, or it finds no other point,
/// the rule goes on as the game's. The point it had and the one it has now. `a`: the level's arena.
fn unreachable_own(a: &world::Arena, m: &mut Player, g: &Graph, own: u32) -> Option<(u32, u32)> {
    if !over_plate(m, g, own) && body_gets_to(a, m, g, own) {
        return None;
    }
    let p = walkable_point(a, m, g, &[own], false)?;
    m.router.own.point = Some(p);
    m.router.own_at = Some(g.nodes[p as usize].at);
    Some((own, p))
}

/// FUN_00042280: the detour. With the current entry and the route's last point (here its last
/// entry: the route's destination, `Router::dest`, is planned to again):
///  - the current entry the last: the route done (route+0x20);
///  - else, the current point valid: it loses +0x28 bit 2 (`VALID`) for one search, the own point
///    too while it has it; the next entry the last: done; the next point valid: it loses it too,
///    and a new route to the destination is planned (FUN_00041660); found, it's started with the
///    pace level at 1 for 1 s and route+0x1c at -20;
///  - the bits given back (FUN_00042240).
///
/// A route done here ends at the follow's next step: its state 0 holds there with the leader
/// within d4, else plans again to his point (FUN_00022130, play_follow.rs). False only when the
/// search found nothing.
fn detour(m: &mut Player, g: &mut Graph) -> bool {
    let log = log_level() > 0;
    let (who, now) = (unit_name(m), m.sim_time);
    let Some(w) = m.router.walker.as_mut() else { return true };
    let n = w.entries.len() as i32;
    let Some(cur) = usize::try_from(w.index).ok().filter(|&i| i < w.entries.len()) else { return true };
    if cur as i32 == n - 1 {
        w.done = true;
        if log {
            println!("t {now:.2}: {who}: the detour: stuck on its route's last entry: the route is done");
        }
        return true;
    }
    let Some(cp) = w.entries[cur].point.filter(|&p| g.valid(p)) else { return true };
    let mut off = vec![cp];
    g.nodes[cp as usize].state &= !nav::VALID;
    if let Some(o) = m.router.own.point.filter(|&o| g.valid(o)) {
        g.nodes[o as usize].state &= !nav::VALID;
        off.push(o);
    }
    let mut found = true;
    if cur as i32 + 1 == n - 1 {
        w.done = true;
        if log {
            println!("t {now:.2}: {who}: the detour: its next entry is the last: the route is done");
        }
    } else if let Some(nx) = w.entries[cur + 1].point.filter(|&p| g.valid(p)) {
        g.nodes[nx as usize].state &= !nav::VALID;
        off.push(nx);
        if log {
            println!("t {now:.2}: {who}: the detour: {} invalid for one search", off.iter().map(|&p| label(g, Some(p))).collect::<Vec<_>>().join(", "));
        }
        let dest = m.router.dest;
        found = dest.is_some_and(|d| plan(m, g, d, "the detour").is_ok());
        if found {
            m.router.set_pace(1, DETOUR_HOLD);
            if let Some(w) = m.router.walker.as_mut() {
                w.stuck = DETOUR_GRACE;
            }
        }
    }
    for p in off {
        g.nodes[p as usize].state |= nav::VALID;
    }
    found
}

/// FUN_00042490: the re-route, a new route to the route's destination (the last entry's point,
/// 0x42497; here `Router::dest`), started with the pace level at 1 for 1.5 s and route+0x1c at -5.
fn reroute(m: &mut Player, g: &mut Graph) -> bool {
    let Some(dest) = m.router.dest else { return false };
    if plan_route(m, g, dest, "the re-route", None, false).is_err() {
        return false;
    }
    m.router.set_pace(1, REROUTE_HOLD);
    if let Some(w) = m.router.walker.as_mut() {
        w.stuck = REROUTE_GRACE;
    }
    true
}

/// One BF_TEST_WARP entry: when (s), who (me or a member by name or slot, `testsquad::slot_named`, or
/// `npc<n>` / `bot<n>`, the character with NPC number n), where (x, z), the heading (degrees), the
/// height the floor is looked for under, and whether it's been done.
#[derive(Clone, Debug)]
struct Warp {
    at: f32,
    who: String,
    x: f32,
    z: f32,
    heading: Option<f32>,
    height: Option<f32>,
    done: bool,
}

/// BF_TEST_WARP=<s>,<who>,<x>,<z>[,<heading>[,<height>]][;...]: at time s (the controlled character's
/// clock) `who` (me, the controlled character, or a member by name or slot, as BF_TEST_ORDER names
/// one; `npc<n>` the character with NPC number n, as BF_TEST_HURT names one, which a deathmatch's bot
/// `n` has, the log's "bot n"; `bot<n>` the same, #869) is put on the floor at (x, z) (the first under
/// 50 m above where it stands, or under the height when one is given: indoors under a roof, as
/// BF_TEST_GOTO's fifth value; #145 puts Hawk in e05's console room so), facing the heading (degrees;
/// 0 faces -z, 90 -x, as the camera's yaw; left empty, as it faced), set as BF_TEST_PUT sets it: the
/// takes' trainer `tp` (todo/242-ai-routes take01: Tex put on the north rim with the squad on the
/// south one). Nothing holds the heading after that: an idle level character keeps it, a following
/// member is turned back the same frame and a bot turns to what its brain picks. The route, walk and
/// velocity it had stay. Each entry once; a bad one is logged and skipped.
fn warp_hook(mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut warps: Local<Option<Vec<Warp>>>) {
    let warps = warps.get_or_insert_with(|| {
        let Ok(v) = std::env::var("BF_TEST_WARP") else { return vec![] };
        v.split(';').map(str::trim).filter(|e| !e.is_empty()).filter_map(|e| {
            let parts: Vec<&str> = e.split(',').map(str::trim).collect();
            let num = |i: usize| parts.get(i).and_then(|x| x.parse::<f32>().ok());
            match (num(0), parts.get(1), num(2), num(3)) {
                (Some(at), Some(who), Some(x), Some(z)) => Some(Warp { at, who: who.to_string(), x, z, heading: num(4), height: num(5), done: false }),
                _ => {
                    println!("BF_TEST_WARP: \"{e}\" isn't <s>,<who>,<x>,<z>[,<heading>[,<height>]]: skipped");
                    None
                }
            }
        }).collect()
    });
    let now = player.sim_time;
    let me = player.character;
    for w in warps.iter_mut().filter(|w| !w.done && now >= w.at) {
        w.done = true;
        let player = &mut *player;
        // (#869: `npc<n>` as the other hooks name one, play_effects.rs `who_named`; a deathmatch's bot is
        // a member of `squad.0` with its slot in the match for its NPC number, play_bots.rs `slot_bot`)
        let who = w.who.to_ascii_lowercase();
        let number = who.strip_prefix("npc").or_else(|| who.strip_prefix("bot")).and_then(|n| n.trim_start_matches(':').parse::<u32>().ok());
        let found = match number {
            Some(id) => std::iter::once(player).chain(squad.0.iter_mut()).find(|u| u.npc.is_some_and(|n| n.id == id)),
            None => {
                let Some(c) = testsquad::slot_named(&w.who, me) else {
                    println!("BF_TEST_WARP: no squad member \"{}\": skipped", w.who);
                    continue;
                };
                std::iter::once(player).chain(squad.0.iter_mut()).find(|u| u.in_squad() && u.character == c)
            }
        };
        let Some(p) = found else {
            if number.is_some() {
                println!("BF_TEST_WARP: no character \"{}\": skipped", w.who);
            }
            continue;
        };
        if p.dead {
            continue;
        }
        let feet = floor_y(w.x, w.z, w.height.unwrap_or(p.position.y + 50.0), world::Mover::of(p.controlled).body());
        p.position = Vec3::new(w.x, feet - GROUND, w.z);
        p.prev_xz = Vec2::new(w.x, w.z);
        p.fall_from = feet;
        p.vy = 0.0;
        p.height = 0.0;
        if let Some(h) = w.heading {
            // (as BF_TEST_PUT: an AI settles to its `face_yaw`, an NPC to its `face`, until something turns it)
            p.yaw = h.to_radians();
            p.cam_yaw = p.yaw;
            p.face_yaw = Some(p.yaw);
            if let Some(n) = p.npc.as_mut() {
                n.face = p.yaw;
            }
        }
        if log_level() > 0 {
            println!("t {now:.2}: BF_TEST_WARP: {} put at ({:.1}, {feet:.1}, {:.1}) facing {:.0} deg", unit_name(p), w.x, w.z, p.yaw.to_degrees());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ledge grace the walk tests are given here: a character's whose type gives no radius (play.rs `ledge_grace_of`).
    const GRACE: f32 = LEDGE_GRACE * BODY_RADIUS;

    /// A plain world point named `name` at (x, 0, z) linking to `links` (by name), valid.
    fn point(name: u32, x: f32, z: f32, links: &[u32]) -> WorldPoint {
        WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, z), flags: 0xffff_4000, radius: -1.0, links: links.to_vec(), state: nav::VALID, cover: None }
    }

    /// The names of a route's points.
    fn names(g: &Graph, w: &Walker) -> Vec<u32> {
        w.entries.iter().filter_map(|e| e.point).map(|p| g.nodes[p as usize].name).collect()
    }

    /// The line 1 - 2 - 3 - 4 - 7 with a way round 2 - 5 - 7.
    fn line() -> Graph {
        Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 3, 5]), point(3, 20.0, 0.0, &[2, 4]), point(4, 30.0, 0.0, &[3, 7]), point(5, 20.0, 10.0, &[2, 7]),
                     point(7, 40.0, 0.0, &[4, 5])])
    }

    /// A member past 2 (its own point) on its way to 3, at the dash, running `frames` stuck tests
    /// of 1/15 s with its x from `x(k)`.
    fn held(m: &mut Player, g: &mut Graph, frames: usize, x: impl Fn(usize) -> f32) {
        for k in 0..frames {
            m.position.x = x(k);
            stuck(None, m, g, 1.0 / 15.0);
        }
    }

    /// On the line, a member past 2 (its own point) on its way to 3 that comes no closer than its
    /// best for 2 s gets the detour (FUN_00042280): 3, its own point 2 and the next, 4, off for one
    /// search, a new route to the destination 7 round them, the pace level at 1, the bits given
    /// back; the third stuck in a row at one own point puts it on the route's current point
    /// (FUN_000425b0).
    #[test]
    fn the_stuck_detour_and_the_warp() {
        let mut g = line();
        let mut m = Player::new(2);
        m.position = Vec3::new(12.0, 0.0, 0.0);
        m.router.own.point = Some(1);
        m.router.cap = NO_CAP;
        plan(&mut m, &mut g, Dest::Point(5), "test").unwrap();
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [3, 4, 7]);
        // standing where it is it isn't stuck: an equal distance is the best again (no margin)
        held(&mut m, &mut g, 40, |_| 12.0);
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [3, 4, 7]);
        // a centimetre back and held there, over its best for over 2 s: the detour
        held(&mut m, &mut g, 32, |_| 11.99);
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [5, 7], "round 3 and 4 by 5");
        assert!((0..g.nodes.len() as u32).all(|i| g.valid(i)), "the bits given back");
        assert_eq!((m.router.cap, m.router.stuck_count), (1, 0));
        // held by the level the time stays 0
        held(&mut m, &mut g, 40, |_| 11.98);
        assert_eq!(m.router.stuck_count, 0);
        // two more stucks at the same own point, the level back up: the second detours again, the
        // third puts it on its route's current point
        for k in 1..=2 {
            plan(&mut m, &mut g, Dest::Point(5), "test").unwrap();
            m.router.cap = NO_CAP;
            m.position.x = 12.0;
            stuck(None, &mut m, &mut g, 1.0 / 15.0);
            for _ in 0..40 {
                m.position.x = 11.99;
                stuck(None, &mut m, &mut g, 1.0 / 15.0);
                if m.router.stuck_count == k {
                    break;
                }
            }
            assert_eq!(m.router.stuck_count, k);
        }
        assert_eq!(m.position.xz(), Vec2::new(20.0, 0.0), "put at its route's current point 3, not its own point 2");
    }

    /// A hold (#869, `Hold::count`): the frames at one spot add up, through a detour's stand and a step inside its room; a
    /// spot further off, or a frame long after, starts again.
    #[test]
    fn a_hold_adds_up_at_one_spot() {
        let (dt, at) = (1.0 / 15.0, Vec2::new(-21.7, 31.3));
        let count = |h: Option<Hold>, now: f32, at: Vec2| Hold::count([h, None], now, at, dt)[0].unwrap();
        let h = (1..15).fold(count(None, 0.0, at), |h, k| count(Some(h), k as f32 * dt, at));
        assert!((h.held - 15.0 * dt).abs() < 1e-4, "{}", h.held);
        let on = count(Some(h), h.last + DETOUR_HOLD + 0.2, at + Vec2::new(0.4, 0.0));
        assert!((on.held - h.held - dt).abs() < 1e-4 && on.at == at, "after the stand, a step on: the same hold");
        assert_eq!(count(Some(h), h.last + dt, at + Vec2::new(HELD_ROOM + 0.1, 0.0)).held, dt, "elsewhere");
        assert_eq!(count(Some(h), h.last + HELD_GAP + 0.1, at).held, dt, "long after");
    }

    /// A body that comes to a wall at a walk and then slides along it, as mp1's Edward Kingman (half a metre at 1.4 m/s, then
    /// on at 0.15 m/s), is out of its hold's room after 1.9 s; the second spot's time goes on (#933, `Hold::count`), so it's
    /// put on half of HELD_OUT later than one that stays, not 1.9 s.
    #[test]
    fn a_bot_that_slides_along_a_wall_doesnt_get_its_whole_time_again() {
        for dt in RATES {
            let mut g = line();
            let mut m = on_the_line(&mut g);
            // (the walk's time at the `k`th frame: the first where a 15 fps run's is, so both rates begin the first hold there)
            let at = |k: usize| {
                let t = FRAME + (k - 1) as f32 * dt;
                (11.46 + (1.4 * t).min(0.54), 0.15 * (t - 0.39).max(0.0))
            };
            let t = put_after(&mut m, &g, dt, at).expect("never put");
            assert!((t - 1.5 * HELD_OUT).abs() < 2.0 * FRAME, "after {t} s at {dt}");
        }
    }

    /// #951: as a bot sets off by another way the counts of both its spots are cut back to leave it the time asked; a shorter one stays as it is.
    #[test]
    fn setting_off_by_another_way_cuts_a_hold_back() {
        let hold = |held: f32| Some(Hold { at: Vec2::ZERO, held, last: 0.0, tries: 0 });
        let most = HELD_OUT - 1.5;
        for (counts, then) in [([hold(2.4), hold(1.15)], [hold(most), hold(most)]), ([hold(1.6), hold(0.35)], [hold(most), hold(0.35)]), ([hold(0.5), None], [hold(0.5), None])] {
            let mut m = Player::new(2);
            m.router.holds = counts;
            set_off(&mut m, 1.5);
            assert_eq!(m.router.holds, then, "{counts:?}");
        }
    }

    /// A deathmatch bot 12 m along the line on its way to 3 and on to 7, its own point 2, running.
    fn on_the_line(g: &mut Graph) -> Player {
        let mut m = Player::new(2);
        m.position = Vec3::new(12.0, 0.0, 0.0);
        m.router.own.point = Some(1);
        (m.router.bot, m.router.cap, m.router.asked) = (true, NO_CAP, 3);
        plan(&mut m, g, Dest::Point(5), "test").unwrap();
        m
    }

    /// A frame of `dt` s for the bot `m` at `at` (x, z), its legs going at `v` m/s: whether `walk_held` put it on.
    fn pressed(m: &mut Player, g: &Graph, dt: f32, at: (f32, f32), v: f32) -> bool {
        m.sim_time += dt;
        (m.position.x, m.position.z) = at;
        m.last_velocity = Vec3::X * v;
        walk_held(m, Some(g), dt)
    }

    /// The tests' frame (s): the captures' 15 fps.
    const FRAME: f32 = 1.0 / 15.0;

    /// The frames (s) `walk_held`'s tests run at: the captures' 15 fps and a game played at 60.
    const RATES: [f32; 2] = [FRAME, 1.0 / 60.0];

    /// The frames of `dt` s in `s` seconds, to the nearest.
    fn frames(s: f32, dt: f32) -> usize {
        (s / dt).round() as usize
    }

    /// The seconds of `pressed` frames of `dt`, at the places `at(k)` for the `k`th, up to the one that puts the bot on; none in 10 s.
    fn put_after(m: &mut Player, g: &Graph, dt: f32, at: impl Fn(usize) -> (f32, f32)) -> Option<f32> {
        (1..=frames(10.0, dt)).find(|&k| pressed(m, g, dt, at(k), 4.5)).map(|k| k as f32 * dt)
    }

    /// `m` held at 12 m for the frames of `dt` up to the one in which its count comes up, which isn't run.
    fn pinned(m: &mut Player, g: &Graph, dt: f32) {
        while held_for(m) + dt < HELD_OUT {
            assert!(!pressed(m, g, dt, (12.0, 0.0), 4.5), "put at {} s", held_for(m));
        }
    }

    /// `walk_held` (#933) asks where the body is, not what holds it: a bot whose legs go while a wall holds its body is put
    /// at its route's current point (FUN_000425b0) after HELD_OUT, whether the body is still, shakes as one pressed
    /// into a wall does or slides along it; one that walks on, at the slowest walk there is, never.
    #[test]
    fn a_bot_held_at_a_wall_is_put_on_along_its_route() {
        let mut g = line();
        // (the places at the `k`th frame of `dt` s)
        let ways: [(&str, fn(usize, f32) -> (f32, f32)); 3] = [("still", |_, _| (12.0, 0.0)), ("shaking", |k, _| (12.0 + 0.12 * (k % 2) as f32, 0.0)),
                                                              ("sliding", |k, dt| (12.0, 0.05 * k as f32 * dt))];
        for dt in RATES {
            for (what, at) in ways {
                let mut m = on_the_line(&mut g);
                let t = put_after(&mut m, &g, dt, |k| at(k, dt)).unwrap_or_else(|| panic!("{what} at {dt}: never put"));
                assert!((t - HELD_OUT).abs() < 2.0 * FRAME, "{what} at {dt}: after {t} s");
                assert_eq!(m.position.xz(), Vec2::new(20.0, 0.0), "{what}: at its route's current point 3");
                let again = put_after(&mut m, &g, dt, |_| (12.0, 0.0)).unwrap();
                assert!((again - HELD_OUT).abs() < 2.0 * FRAME, "{what} at {dt}: counted afresh, {again} s");
            }
            // (Edward Kingman's walk, 1.1 m/s)
            let mut m = on_the_line(&mut g);
            assert_eq!(put_after(&mut m, &g, dt, |k| (12.0 + 1.1 * k as f32 * dt, 0.0)), None, "walking on at {dt}");
        }
    }

    /// #970: a bot that was held until the frame its count comes up in, and gets on by itself in that one, isn't put in it
    /// (`got_on`). The count stands: held again where it got to, it's put in the next; walking on, never. The same goes for a
    /// route with no point to be put at, whose end that frame doesn't refuse (`no_way`).
    #[test]
    fn a_bot_that_gets_on_isnt_put_in_that_frame() {
        for dt in RATES {
            let mut g = line();
            // (a frame's run on, within the hold's room)
            let on = (12.0 + 4.5 * dt, 0.0);
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            assert!(!pressed(&mut m, &g, dt, on, 4.5), "it gets on, at {dt}");
            assert!(held_for(&m) >= HELD_OUT && m.position.xz() == Vec2::from(on), "counted on: {} s", held_for(&m));
            assert!(pressed(&mut m, &g, dt, on, 4.5), "held where it got to: put in the next, at {dt}");
            assert_eq!(m.position.xz(), Vec2::new(20.0, 0.0), "at its route's current point 3");
            // walking on, out of the hold's room
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            assert!((1..frames(2.0, dt)).all(|k| !pressed(&mut m, &g, dt, (12.0 + 4.5 * dt * k as f32, 0.0), 4.5)), "walking on at {dt}");
            // a way straight to a character: not refused it in the frame it gets on in
            let mut m = on_the_line(&mut g);
            plan(&mut m, &mut g, Dest::Character { at: Vec3::new(15.0, 0.0, 0.0), point: Some(1) }, "test").unwrap();
            pinned(&mut m, &g, dt);
            assert!(!pressed(&mut m, &g, dt, on, 4.5) && m.router.no_way.is_none() && m.router.walking(), "got on: no refusal yet, at {dt}");
            assert!(!pressed(&mut m, &g, dt, on, 4.5) && m.router.no_way.is_some(), "held there: the way is refused, at {dt}");
        }
    }

    /// #970: passed over for a body that got on, a bot stays due while it is within PASS_ROOM of where that began: one that got
    /// on 0.6 m, out of its hold's room, and is held there is put at once, where mp6's Supermutant under the deck was held on
    /// for another 3.5 s; one that goes on past that room loses its count; one that turns about inside it, as a body swinging
    /// along a wall does, is put once PASS_OUT of such frames have gone by; and a hunt that sets off by another way (`set_off`)
    /// ends the passing over.
    #[test]
    fn a_bot_held_again_after_getting_on_is_put_at_once() {
        for dt in RATES {
            let mut g = line();
            // its run along z at 4.5 m/s, from the spot it was held at
            let run = |k: usize| (12.0, 4.5 * dt * k as f32);
            let steps = (0.6 / (4.5 * dt)).ceil() as usize;
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            assert!((1..=steps).all(|k| !pressed(&mut m, &g, dt, run(k), 4.5)), "getting on at {dt}");
            assert!(m.router.holds[0].is_some_and(|h| h.held < HELD_OUT), "out of the hold's room: its count is a new one");
            assert!(pressed(&mut m, &g, dt, run(steps), 4.5), "held there: put at once, at {dt}");
            assert_eq!(m.position.xz(), Vec2::new(20.0, 0.0), "at its route's current point 3");
            assert!(m.router.passed.is_none() && m.router.holds[0].is_none(), "over with the put");

            // on past PASS_ROOM of where it was first passed over: walked off, its count gone
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            let steps = (1.5 / (4.5 * dt)).ceil() as usize;
            assert!((1..=steps).all(|k| !pressed(&mut m, &g, dt, run(k), 4.5)), "walking off at {dt}");
            let again = put_after(&mut m, &g, dt, |_| run(steps)).expect("held there: put");
            assert!(again > HELD_OUT - 0.3, "counted anew, after {again} s at {dt}");

            // round a circle of 0.2 m at 1.5 m/s, inside both rooms: passed over for PASS_OUT, then put
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            let round = |k: usize| {
                let a = 1.5 / 0.2 * dt * k as f32;
                (12.0 + 0.2 * a.sin(), 0.2 - 0.2 * a.cos())
            };
            let t = put_after(&mut m, &g, dt, round).expect("passed over for good");
            assert!((t - PASS_OUT - dt).abs() < 1.5 * dt, "after {t} s at {dt}");

            // a hunt's new way: the passing over is done, and it has the new way's time
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            assert!(!pressed(&mut m, &g, dt, run(1), 4.5), "passed over, at {dt}");
            set_off(&mut m, 1.5);
            let t = put_after(&mut m, &g, dt, |_| run(1)).expect("never put");
            assert!((t - 1.5).abs() < 2.0 * dt, "the new way's time, {t} s at {dt}");
        }
    }

    /// #970: a passing over lapses more than HELD_GAP after its last passed-over frame, as a hold does, however near the body
    /// has stayed: held there again, it's put only after a new HELD_OUT.
    #[test]
    fn a_passing_over_lapses_after_a_long_stand() {
        for dt in RATES {
            let mut g = line();
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            let on = (12.0 + 4.5 * dt, 0.0);
            assert!(!pressed(&mut m, &g, dt, on, 4.5), "passed over, at {dt}");
            // (standing there, its legs still, inside PASS_ROOM for longer than HELD_GAP)
            assert!((0..frames(HELD_GAP + 0.5, dt)).all(|_| !pressed(&mut m, &g, dt, on, 0.0)), "standing, at {dt}");
            assert!(m.router.passed.is_none(), "lapsed, at {dt}");
            let t = put_after(&mut m, &g, dt, |_| on).expect("held there: put");
            assert!((t - HELD_OUT).abs() < 2.0 * dt, "counted anew, after {t} s at {dt}");
        }
    }

    /// #970: each move is judged by its own frame's speed: a paused frame moves nothing and keeps the last one, so a shake back
    /// after it is still one; and a long frame's move counts at that frame's length.
    #[test]
    fn the_last_move_is_judged_by_its_own_frame() {
        for dt in RATES {
            let mut g = line();
            let mut m = on_the_line(&mut g);
            pinned(&mut m, &g, dt);
            assert!(!pressed(&mut m, &g, dt, (12.0 + 4.5 * dt, 0.0), 4.5), "gets on, at {dt}");
            assert!(!walk_held(&mut m, Some(&g), 0.0), "paused");
            assert!(pressed(&mut m, &g, dt, (12.0, 0.0), 4.5), "shaking back: put, at {dt}");
            // 0.04 m in a frame of 0.1 s (`frame_dt`'s longest) is 0.4 m/s
            let mut m = on_the_line(&mut g);
            pressed(&mut m, &g, dt, (12.0, 0.0), 4.5);
            pressed(&mut m, &g, 0.1, (12.04, 0.0), 4.5);
            let speed = |m: &Player| m.router.stood.map_or(0.0, |(_, v)| v.x);
            assert!((speed(&m) - 0.4).abs() < 1e-3, "{}", speed(&m));
            walk_held(&mut m, Some(&g), 0.0);
            assert!((speed(&m) - 0.4).abs() < 1e-3, "a paused frame keeps it");
        }
    }

    /// `got_on` (#970): at HELD_SPEED or more, and not back against a move as fast in the frame before. A body that stays
    /// put, slides at 0.15 m/s or shakes back and forth hasn't got on; one walking off at Edward Kingman's 1.1 m/s has,
    /// whichever way it goes, one that walks back past where it was held after a stand among them, and one that pinned a
    /// moment ago drifted the other way. By this alone a held body swinging along its wall has too: `walk_held` bounds how
    /// long it's passed over.
    #[test]
    fn a_body_gets_on_by_going_and_not_shaking() {
        let on = |before: (f32, f32), now: (f32, f32)| got_on(Vec2::from(before), Vec2::from(now));
        assert!(!on((0.0, 0.0), (0.0, 0.0)), "still");
        assert!(!on((1.8, 0.0), (-1.8, 0.0)), "shaking back");
        assert!(!on((-1.8, 0.15), (1.8, -0.15)), "shaking on");
        assert!(!on((0.0, 0.15), (0.0, 0.15)), "sliding along a wall");
        assert!(on((0.0, 0.0), (1.1, 0.0)), "walking off at the slowest walk");
        assert!(on((3.0, 0.0), (3.0, 0.75)), "walking on, turning");
        assert!(on((0.0, 0.0), (-4.5, 0.0)), "setting off back the way it came, after a stand");
        assert!(on((0.015, 0.0), (-0.6, 0.0)), "off a wall it was pinned at: its own drift is no way to go back along");
        assert!(on((1.8, 0.0), (1.9, 1.9)), "swinging along a wall");
    }

    /// #970: the stuck rule's own put ends a deathmatch bot's count of stucks in a row at one own point, so the next stuck
    /// there detours again rather than put it at once. `walk_held`'s put leaves the count, and so does a campaign
    /// character's put, the game's (FUN_000426b0).
    #[test]
    fn the_stuck_rules_own_put_starts_a_bots_count_again() {
        for dt in RATES {
            let mut g = line();
            // frames with it held at 12 m till the stuck rule acts: a detour's new route, or a put
            let stick = |m: &mut Player, g: &mut Graph| {
                let route = names(g, m.router.walker.as_ref().unwrap());
                for _ in 0..frames(40.0 * FRAME, dt) {
                    m.position.x = 12.0;
                    stuck(None, m, g, dt);
                    if m.position.x != 12.0 || names(g, m.router.walker.as_ref().unwrap()) != route {
                        break;
                    }
                }
            };
            for bot in [true, false] {
                let mut m = on_the_line(&mut g);
                m.router.bot = bot;
                // it has stuck twice in a row at its own point, 2: the third stuck puts it at its route's current point 3
                (m.router.stuck_at, m.router.stuck_count) = (m.router.own.point, 1);
                // (with a passing over under way, which a bot's put ends)
                m.router.passed = Some(Passed { from: m.position.xz(), spent: FRAME, last: m.sim_time, held: HELD_OUT });
                stick(&mut m, &mut g);
                assert_eq!(m.position.xz(), Vec2::new(20.0, 0.0), "bot {bot}: put");
                assert!(!bot || m.router.passed.is_none(), "no longer passed over");
                assert_eq!((m.router.stuck_at, m.router.stuck_count), if bot { (None, 0) } else { (Some(1), 2) });
                // back at the corner, stuck at the same own point again
                m.position = Vec3::new(12.0, 0.0, 0.0);
                plan(&mut m, &mut g, Dest::Point(5), "test").unwrap();
                m.router.cap = NO_CAP;
                stick(&mut m, &mut g);
                if bot {
                    assert_eq!(m.position.xz(), Vec2::new(12.0, 0.0), "a detour first");
                    assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [5, 7]);
                } else {
                    assert_eq!(m.position.xz(), Vec2::new(20.0, 0.0), "the game's: put at once");
                }
            }
            // `walk_held`'s put (#933) isn't the stuck rule's: the count stands
            let mut m = on_the_line(&mut g);
            (m.router.stuck_at, m.router.stuck_count) = (m.router.own.point, 2);
            put_after(&mut m, &g, dt, |_| (12.0, 0.0)).expect("never put");
            assert_eq!((m.router.stuck_at, m.router.stuck_count), (Some(1), 2));
        }
    }

    /// Stood short of a liquid that burns (`shore`) a bot is held with its legs still, and put on as one at a wall is (#933);
    /// not in a detour's stand (its pace level 1), and not standing with no shore before it. One of the squad on a made map
    /// (#720), whose follow asks no move of it there, as well; not on a level's graph.
    #[test]
    fn a_bot_held_at_a_burning_shore_is_put_on() {
        let mut g = line();
        for dt in RATES {
            let mut shore = |ashore: bool, cap: i32| {
                let mut m = on_the_line(&mut g);
                m.router.cap = cap;
                (1..=frames(4.0, dt)).find(|_| {
                    m.router.ashore = ashore;
                    pressed(&mut m, &g, dt, (12.0, 0.0), 0.0)
                })
            };
            let k = shore(true, NO_CAP).expect("at the shore: never put");
            assert!((k as f32 * dt - HELD_OUT).abs() < 2.0 * FRAME, "after {k} frames at {dt}");
            assert_eq!(shore(true, 1), None, "in a detour's stand");
            assert_eq!(shore(false, NO_CAP), None, "standing");
            for made in [false, true] {
                let mut m = on_the_line(&mut g);
                let nothing = bf_viewer::bf::walk_field::Ground { faces: &|_, _| vec![], floor: &|_| true, keep_out: &|_| None, walks: &|_, _| Ok(()) };
                g.made = made.then(|| std::sync::Arc::new(bf_viewer::bf::walk_field::make(&nothing, &[], &[]).expect("an empty one").made));
                let put = (1..=frames(4.0, dt)).any(|_| {
                    (m.router.ashore, m.router.asked) = (true, 1);
                    pressed(&mut m, &g, dt, (12.0, 0.0), 0.0)
                });
                assert_eq!(put, made, "a follower's stand there, on a made map's graph {made}, at {dt}");
            }
            g.made = None;
        }
    }

    /// What `walk_held` doesn't count (#869, #933): a move that isn't the bot's own (`own_move`: a push's, a knock-back's),
    /// a lip's drift, a frozen frame, a bot in the air or on a slide, one with no route. A dodge is its own, with no move
    /// asked.
    #[test]
    fn only_a_bots_own_walk_counts_as_held() {
        let mut g = line();
        let playing = |mt| Some(enemies::Playing { mt, clip: 0, once: true, time: 0.0, hold: 1.0, by_root: false, rate: 1.0 });
        for dt in RATES {
            // 4 s against the wall for a bot changed by `with`: whether any of it counted
            let mut counts = |v: f32, with: &dyn Fn(&mut Player)| {
                let mut m = on_the_line(&mut g);
                with(&mut m);
                let put = (0..frames(4.0, dt)).any(|_| pressed(&mut m, &g, dt, (12.0, 0.0), v));
                assert!(put || m.router.holds[0].is_none(), "counted, and not put");
                put
            };
            assert!(counts(4.5, &|_| {}), "its own run, at {dt}");
            assert!(!counts(4.5, &|m| m.router.asked = 1), "pushed, standing");
            assert!(!counts(0.015, &|_| {}), "drifting at a lip");
            for mt in [enemies::MT_KNOCKDOWN, enemies::MT_DIZZY] {
                assert!(!counts(4.5, &|m| m.enemy.motion = playing(mt)), "knocked back, the move asked staying");
            }
            assert!(!counts(4.5, &|m| m.action = Action::JumpFall), "in the air");
            assert!(!counts(4.5, &|m| m.slide_active = true), "on a slide");
            assert!(!counts(4.5, &|m| m.router.walker = None), "no route");
            // (its dodge: `Action::Dodge`, or the motion types 15 to 18, playing or driven)
            assert!(counts(4.5, &|m| (m.router.asked, m.action) = (0, Action::Dodge { left: true })));
            assert!(counts(4.5, &|m| (m.router.asked, m.enemy.motion) = (0, playing(cover::MT_DODGE_LEFT))));
            let driven = enemies::Drive { mt: cover::MT_DODGE_SHORT_RIGHT, goal: None, ready: true, fire: false, back: false };
            assert!(counts(4.5, &|m| (m.router.asked, m.enemy.drive) = (0, Some(driven))));
        }
        // (the pause menu's frames)
        let mut m = on_the_line(&mut g);
        m.last_velocity = Vec3::X * 4.5;
        assert!((0..60).all(|_| !walk_held(&mut m, Some(&g), 0.0)) && m.router.holds[0].is_none(), "frozen");
    }

    /// Held on its way straight to a character with its own world point (FUN_000416a0's one entry, no point to be put at), a
    /// bot's route is over and that way is refused it from there (`no_way`, #933): not to one on another point, nor to one
    /// who has moved over 2 m (round the wall's corner, say), and no longer once it's a metre off.
    #[test]
    fn a_held_straight_way_is_refused() {
        for dt in RATES {
            let mut g = line();
            let mut m = on_the_line(&mut g);
            let foe = |x: f32, point: Option<u32>| Dest::Character { at: Vec3::new(x, 0.0, 0.0), point };
            plan(&mut m, &mut g, foe(15.0, Some(1)), "test").unwrap();
            assert_eq!(m.router.walker.as_ref().and_then(|w| w.current()), None, "a bare position");
            assert!(!no_way(&m, foe(15.0, Some(1))));
            assert_eq!(put_after(&mut m, &g, dt, |_| (12.0, 0.0)), None, "nowhere to be put, at {dt}");
            assert_eq!(m.position.xz(), Vec2::new(12.0, 0.0));
            let s = step(&mut m, &mut g, nav::ARRIVE, nav::ARRIVE);
            assert!(!s.walking && !m.router.walking(), "the route is over");
            assert!(no_way(&m, foe(15.0, Some(1))), "held on that way");
            assert!(!no_way(&m, foe(15.0, Some(2))) && !no_way(&m, foe(15.0, None)), "another point's is another way");
            assert!(no_way(&m, foe(16.9, Some(1))) && !no_way(&m, foe(12.9, Some(1))), "he has moved 1.9 m, 2.1 m");
            // (0.9 m off it's still there, 1.1 m off it isn't)
            pressed(&mut m, &g, dt, (12.9, 0.0), 0.0);
            assert!(no_way(&m, foe(15.0, Some(1))));
            pressed(&mut m, &g, dt, (13.1, 0.0), 0.0);
            assert!(!no_way(&m, foe(15.0, Some(1))));
        }
    }

    /// A deathmatch bot has to come HEADWAY nearer to be getting on (#933, `progress`): one that comes a millimetre nearer a
    /// frame against a wall, or goes round and round the point it's after a hair closer each time (mp1's corner, its turn
    /// too wide for it), gets the stuck rule's detour, where a campaign character, on the game's test, never does. The
    /// slowest walk (1.1 m/s) is getting on for both.
    #[test]
    fn a_bot_gets_on_by_a_quarter_metre_not_a_hair() {
        let mut g = line();
        let mut walk = |bot: bool, at: &dyn Fn(f32) -> (f32, f32)| {
            let mut m = on_the_line(&mut g);
            m.router.bot = bot;
            for k in 0..40 {
                (m.position.x, m.position.z) = at(k as f32 * FRAME);
                stuck(None, &mut m, &mut g, FRAME);
            }
            names(&g, m.router.walker.as_ref().unwrap())
        };
        let creep = |t: f32| (12.0 + 0.015 * t, 0.0f32);
        let round = |t: f32| (20.0 - (0.72 - 0.001 * t) * (3.5 * t).cos(), (0.72 - 0.001 * t) * (3.5 * t).sin());
        for (what, at) in [("against a wall", &creep as &dyn Fn(f32) -> (f32, f32)), ("round a corner point", &round)] {
            assert_eq!(walk(true, at), [5, 7], "a bot {what}: the detour");
            assert_eq!(walk(false, at), [3, 4, 7], "the game's test, {what}: getting on");
        }
        let slow = |t: f32| (12.0 + 1.1 * t, 0.0f32);
        assert_eq!((walk(true, &slow), walk(false, &slow)), (vec![3, 4, 7], vec![3, 4, 7]), "walking");
    }

    /// The stuck test has no margin (FUN_000426b0, 0x42760-0x4278f): a member that jitters by a
    /// centimetre and comes back to its best now and then is never stuck; one that drifts away
    /// a millimetre a frame is, after 2 s.
    #[test]
    fn the_stuck_test_has_no_margin() {
        let start = |g: &mut Graph| {
            let mut m = Player::new(2);
            m.router.own.point = Some(1);
            m.router.cap = NO_CAP;
            m.position = Vec3::new(12.0, 0.0, 0.0);
            plan(&mut m, g, Dest::Point(5), "test").unwrap();
            m
        };
        let mut g = line();
        let mut m = start(&mut g);
        held(&mut m, &mut g, 60, |k| 12.0 - if k % 3 == 0 { 0.0 } else { 0.01 });
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [3, 4, 7], "jitter back to its best: never stuck");
        let mut m = start(&mut g);
        held(&mut m, &mut g, 32, |k| 12.0 - k as f32 * 0.001);
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [5, 7], "drifting away: the detour");
        // asking to move and held exactly where it is (the demo's ledge stop): no closer, the
        // detour; standing by its goal's choice there, the game's test, never stuck
        let mut m = start(&mut g);
        m.router.asked = 4;
        held(&mut m, &mut g, 32, |_| 12.0);
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [5, 7], "pinned to the bit: the detour");
        let mut m = start(&mut g);
        held(&mut m, &mut g, 32, |_| 12.0);
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [3, 4, 7], "standing by choice: never stuck");
    }

    /// A detour stuck on the route's last entry ends the route (route+0x20, FUN_00042280): the
    /// follow's state 0 then holds there with its leader within d4, or plans again (play_follow.rs).
    #[test]
    fn a_detour_on_the_last_entry_ends_the_route() {
        let mut g = line();
        let mut m = Player::new(2);
        m.router.own.point = Some(3);
        m.router.cap = NO_CAP;
        m.position = Vec3::new(31.0, 0.0, 0.0);
        // from 4's side to 7: its own point dropped, the route 7 alone
        plan(&mut m, &mut g, Dest::Point(5), "test").unwrap();
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [7]);
        held(&mut m, &mut g, 1, |_| 31.0);
        assert!(m.router.walker.as_ref().is_some_and(|w| !w.done));
        held(&mut m, &mut g, 32, |_| 30.99);
        assert!(m.router.walker.as_ref().is_some_and(|w| w.done));
    }

    /// A route to a bare position (the follow's one-entry route to a leader whose own point is the
    /// member's, FUN_00022d70) has no point to be put at on the third stuck: the demo ends the route
    /// (FUN_000425b0 does nothing there), as the detour on its last entry ends it the first two times.
    #[test]
    fn a_stuck_bare_position_ends_the_route() {
        let mut g = line();
        let mut m = Player::new(2);
        m.router.own.point = Some(3);
        m.router.cap = NO_CAP;
        m.position = Vec3::new(30.5, 0.0, 0.0);
        // to a character standing on its own point (4): the one-entry route to his position
        plan(&mut m, &mut g, Dest::Character { at: Vec3::new(31.0, 0.0, 3.0), point: Some(3) }, "test").unwrap();
        let bare = |m: &Player| m.router.walker.as_ref().is_some_and(|w| w.current().is_none());
        assert!(bare(&m), "{:?}", m.router.walker.as_ref().map(|w| &w.entries));
        for k in 0..3 {
            if let Some(w) = m.router.walker.as_mut() {
                w.done = false;
            }
            m.position.x = 30.5;
            stuck(None, &mut m, &mut g, 1.0 / 15.0);
            held(&mut m, &mut g, 32, |_| 30.4);
            assert_eq!(m.router.stuck_count, k);
            assert!(m.router.walker.as_ref().is_some_and(|w| w.done));
        }
    }

    /// The pace ramp (FUN_00058670): set down to 1 for 1 s (a detour's drop), a member asking for
    /// the dash stands until the timer runs out, then climbs a notch every 0.17 s in FOLLOW (level
    /// 2 at once, 3 and 4 a step apart) and every 1.0 s on a Move To; it doesn't climb past what
    /// it asks. It moves at the lower of the level and what it asks.
    #[test]
    fn the_pace_ramp() {
        let dt = 1.0 / 60.0;
        let level_at = |mode: brain::Mode, asked: i32, t: f32| {
            let mut m = Player::new(2);
            m.command.mode = mode;
            m.router.asked = asked;
            m.router.set_pace(1, DETOUR_HOLD);
            for _ in 0..(t / dt).round() as i32 {
                pace_ramp(&mut m, dt);
            }
            m.router.cap
        };
        assert_eq!(level_at(brain::Mode::Follow, 4, 0.98), 1, "the drop's timer still running");
        assert_eq!(level_at(brain::Mode::Follow, 4, 1.03), 2);
        assert_eq!(level_at(brain::Mode::Follow, 4, 1.15), 2);
        assert_eq!(level_at(brain::Mode::Follow, 4, 1.22), 3);
        assert_eq!(level_at(brain::Mode::Follow, 4, 1.45), 4);
        assert_eq!(level_at(brain::Mode::Follow, 3, 3.0), 3, "no higher than it asks");
        assert_eq!(level_at(brain::Mode::MoveOut, 4, 1.95), 2);
        assert_eq!(level_at(brain::Mode::MoveOut, 4, 2.08), 3);
        assert_eq!(level_at(brain::Mode::MoveOut, 4, 3.12), 4);
        let mut m = Player::new(2);
        m.router.set_pace(2, DETOUR_HOLD);
        assert!(pace(&mut m, 4) && m.walk && !m.sprint);
        m.router.set_pace(1, DETOUR_HOLD);
        m.move_input = Vec2::Y;
        assert!(!pace(&mut m, 4) && m.move_input == Vec2::ZERO && m.router.asked == 4);
    }

    /// The pace record starts at a stand with its timer at 0.3 s (FUN_00058530), and follows the
    /// move asked down as well as up: from the dash a stand asked steps 4 -> 3 -> 2 a step apart,
    /// then 2 -> 1 with the timer at 0.3 s (FUN_00058b10, FUN_00058aa0, FUN_00058a20); asked to
    /// dash again, it climbs from 1 once that has run out.
    #[test]
    fn the_pace_follows_the_move_asked_down() {
        let dt = 1.0 / 60.0;
        let mut m = Player::new(2);
        m.command.mode = brain::Mode::Follow;
        assert_eq!((m.router.cap, m.router.cap_left), (1, PACE_STAND), "the brain's init");
        let run = |m: &mut Player, t: f32| {
            for _ in 0..(t / dt).round() as i32 {
                pace_ramp(m, dt);
            }
            m.router.cap
        };
        m.router.asked = 4;
        assert_eq!(run(&mut m, 0.25), 1, "the init's 0.3 s first");
        assert_eq!(run(&mut m, 0.07), 2);
        assert_eq!(run(&mut m, 0.35), 4, "0.34 s from a walk to the dash");
        // (its timer runs out at the dash and stays so)
        assert_eq!(run(&mut m, 0.5), 4);
        m.router.asked = 1;
        assert_eq!(run(&mut m, 0.02), 3, "the timer had run out: a notch down at once");
        // (3 -> 2 a step later; then 2 -> 1, its timer at 0.3 s, a few frames of which are gone)
        assert_eq!(run(&mut m, 0.2), 2);
        assert_eq!(run(&mut m, 0.2), 1);
        assert!(m.router.cap_left > 0.2 && m.router.cap_left < PACE_STAND, "the step down to a stand sets 0.3 s: {}", m.router.cap_left);
        m.router.asked = 4;
        assert_eq!(run(&mut m, 0.2), 1, "its 0.3 s still running");
        assert_eq!(run(&mut m, 0.1), 2);
    }

    /// An enemy's ramp, as the Molotov Mutant's runs show it (#431; todo/132-mutants take02, take08 and
    /// take10): a goal that asks the dash (FUN_000370b0: FUN_0004d970(brain, dir, 4, 1, 1)) climbs a notch
    /// every 1.0 s, so a walk (level 2) whose timer has run out goes to a run the frame the dash is asked
    /// and to the dash one notch later, take10's and take02's second runs (RUN 0.8-1.2 s, then DASH) and
    /// take08's second mutant's three climbs. What leaves it at a walk through a throw is the throw's turn
    /// asking mode 2 and nothing after it (0x33e3e, 0x35490: `goals::stand_unasked`): a stand's mode 1 would
    /// have the level fall to 1 (FUN_00058a20, 0.3 s) and the run after the throw start from a walk.
    #[test]
    fn a_walk_held_through_a_throw_runs_at_once_after_it() {
        let dt = 1.0 / 60.0;
        let run = |m: &mut Player, t: f32| {
            for _ in 0..(t / dt).round() as i32 {
                pace_ramp(m, dt);
            }
            m.router.cap
        };
        // (the first run: from level 2 with its timer out, any mode but the follow's)
        let walking = || {
            let mut m = Player::new(2);
            m.command.mode = brain::Mode::MoveOut;
            m.router.cap = 2;
            m.router.cap_left = 0.0;
            m
        };
        let mut m = walking();
        m.router.asked = 2;
        assert_eq!(run(&mut m, 1.5), 2, "a walk asked: the level holds");
        m.router.asked = 4;
        assert_eq!(run(&mut m, dt), 3, "the dash asked again: a run in the first frame");
        assert_eq!(run(&mut m, 0.9), 3, "RUN for a second");
        assert_eq!(run(&mut m, 0.15), 4, "then the dash");
        // (the stand a throw used to leave: the level falls and the run starts from a walk)
        let mut m = walking();
        m.router.asked = 1;
        assert_eq!(run(&mut m, 1.5), 1, "a stand asked: the level falls to a stand");
        m.router.asked = 4;
        assert_eq!(run(&mut m, 0.5), 2, "and the run after it starts at a walk, past the 0.3 s");
        assert_eq!(run(&mut m, 1.2), 3);
    }

    /// A test map NPC set to follow (#364) walks routes and has the squad's pace record as a member
    /// of FOLLOW does (0.17 s a notch, the walk at 2.7 m and the run at 4 m of a route's end); one
    /// that doesn't follow, an enemy on the map, and a member of another mode keep what they had.
    #[test]
    fn a_follower_npc_has_the_squads_pace_record() {
        let npc = |id: u32, follow: bool| {
            let mut m = Player::new(1);
            m.npc = Some(testtools::Npc { id, fight: false, face: 0.0, follow });
            m
        };
        let (a, b) = (npc(1, true), npc(2, false));
        assert!(walks_routes(&a) && fast_pace(&a) && pace_distances(&a) == (PACE_WALK_SQUAD, PACE_RUN_SQUAD));
        assert!(!walks_routes(&b) && !fast_pace(&b) && pace_distances(&b) == (PACE_WALK, PACE_RUN));
        // (an NPC set to follow in a mode the squad's pace isn't: Guard keeps the others')
        let mut guard = npc(3, true);
        guard.command.mode = brain::Mode::Guard;
        assert!(!fast_pace(&guard));
        // (a squad member's, as ever)
        assert!(walks_routes(&Player::new(1)) && fast_pace(&Player::new(1)));
        // (the climb: a notch every 0.17 s, as the ramp's test above has the squad's)
        let mut m = npc(1, true);
        m.router.asked = 4;
        m.router.cap_left = 0.0;
        pace_ramp(&mut m, 1.0 / 60.0);
        assert_eq!((m.router.cap, m.router.cap_left), (2, PACE_STEP_SQUAD));
    }

    /// #434: any brain whose alert state brain+0x770 is set has the fast settings (FUN_00058670 at 0x586aa-0x586be): an
    /// enemy, a test map NPC set to fight, in any mode; with the state 0 the slow ones. The climb then goes a notch every
    /// 0.17 s, and the end's walk and run distances are 2.7 and 4 m.
    #[test]
    fn an_alerted_brain_takes_the_fast_ramp() {
        let mut m = Player::new(1);
        m.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        m.command.mode = brain::Mode::Guard;
        assert!(!fast_pace(&m) && pace_distances(&m) == (PACE_WALK, PACE_RUN), "not alerted: the slow ones");
        m.sensor.set_alert(1);
        assert!(fast_pace(&m) && pace_distances(&m) == (PACE_WALK_SQUAD, PACE_RUN_SQUAD));
        m.router.asked = 4;
        m.router.cap_left = 0.0;
        pace_ramp(&mut m, 1.0 / 60.0);
        assert_eq!((m.router.cap, m.router.cap_left), (2, PACE_STEP_SQUAD));
        m.sensor.set_alert(2);
        assert!(fast_pace(&m), "fired within 5 s: the same for the ramp");
        m.sensor.set_alert(0);
        assert!(!fast_pace(&m));
    }

    /// The door step (FUN_00026820): reaching a door point whose next entry is a door point too,
    /// with the corridor between them blocked, the pace level 1 for 0.5 s and the feelers off for
    /// 1.5 s; clear, nothing; a door point followed by a plain one, nothing.
    #[test]
    fn the_door_step() {
        // 1 (a door point, `<door-point>` h_1ff1d816) -> 2 (one) -> 3 (plain), along x
        let door = |name: u32, x: f32, links: &[u32]| WorldPoint { kind: 0x1FF1_D816, ..point(name, x, 0.0, links) };
        let pts = [door(1, 0.0, &[2]), door(2, 6.0, &[1, 3]), point(3, 12.0, 0.0, &[2])];
        let g = Graph::new(&pts);
        assert_eq!((g.nodes[0].kind, g.nodes[2].kind), (nav::kind::DOOR, nav::kind::WORLD), "the door point's type");
        let walking = |index: i32| {
            let mut m = Player::new(2);
            m.router.cap = NO_CAP;
            let entries = (0..3).map(|i| Entry { at: g.nodes[i].at, point: Some(i as u32) }).collect();
            m.router.walker = Some(Walker { entries, index, best: f32::MAX, ..Default::default() });
            m
        };
        let reached = |p: u32| Step { walking: true, reached: Some((Some(p), g.nodes[p as usize].kind)), ..Default::default() };
        // a shut door across x = 3: the rays between the two door points meet it
        let shut = |a: Vec3, b: Vec3, _: f32| (a.x - 3.0).signum() == (b.x - 3.0).signum();
        let open = |_: Vec3, _: Vec3, _: f32| true;
        let mut m = walking(1);
        door_step(&mut m, &g, &reached(0), &shut);
        assert_eq!((m.router.cap, m.router.cap_left, m.router.avoid.feelers_off), (1, DOOR_STAND, DOOR_FEELERS_OFF), "blocked: a stand, the feelers off");
        let mut m = walking(1);
        door_step(&mut m, &g, &reached(0), &open);
        assert_eq!((m.router.cap, m.router.avoid.feelers_off), (NO_CAP, 0.0), "clear: on through");
        let mut m = walking(2);
        door_step(&mut m, &g, &reached(1), &shut);
        assert_eq!((m.router.cap, m.router.avoid.feelers_off), (NO_CAP, 0.0), "the next is a plain point");
    }

    /// FUN_00058590 by the distance across to the way's end: within the walk distance (or at it) a
    /// walk asked and the level at most 2, within the run distance a run and at most 3, farther
    /// nothing; a walk asked isn't raised to a run, nor a stand to a walk.
    #[test]
    fn the_pace_near_the_end() {
        let at = |asked: i32, cap: i32, off: f32| {
            let mut r = Router { asked, cap, ..Default::default() };
            let did = end_pace(&mut r, off, PACE_WALK, PACE_RUN).is_some();
            (did, r.asked, r.cap)
        };
        assert_eq!(at(4, 4, 7.0), (false, 4, 4), "beyond the run distance");
        assert_eq!(at(4, 4, PACE_RUN), (true, 3, 3), "at the run distance");
        assert_eq!(at(4, 2, 5.0), (true, 3, 2), "the level lower already");
        assert_eq!(at(4, 4, PACE_WALK), (true, 2, 2), "at the walk distance");
        assert_eq!(at(2, 2, 5.0), (false, 2, 2), "a walk asked isn't raised");
        assert_eq!(at(1, 1, 1.0), (false, 1, 1), "nor a stand");
    }

    /// FUN_000587d0 within the walk distance of the current point (3D): a corner sharper than the
    /// cosine 0.1 a walk, under 0.365 a notch under the move asked, a gentler one a walk only while
    /// the move is off the way to the point within 2.4 m; each with the timer at 1.5 s; nothing
    /// farther out or at a stand's level.
    #[test]
    fn the_pace_at_a_corner() {
        // the way to the point (0, 0, 0) is +z from (0, 0, -2); the next leg at `cos` to it
        let leg = |cos: f32| Vec3::new((1.0 - cos * cos).sqrt(), 0.0, cos) * 5.0;
        let at = |cap: i32, asked: i32, me: Vec3, cos: f32, moving: Option<Vec2>| {
            let mut r = Router { asked, cap, cap_left: 0.0, ..Default::default() };
            let did = corner_pace(&mut r, me, moving, Vec3::ZERO, leg(cos), PACE_WALK);
            (did, r.cap, r.cap_left)
        };
        let me = Vec3::new(0.0, 0.0, -2.0);
        let along = Some(Vec2::Y);
        assert_eq!(at(4, 4, me, 0.0, along), (true, 2, CORNER_HOLD), "a square corner: a walk");
        assert_eq!(at(4, 4, me, 0.2, along), (true, 3, CORNER_HOLD), "a bent one: a notch under the dash");
        assert_eq!(at(4, 3, me, 0.2, along), (true, 2, CORNER_HOLD), "a notch under a run");
        assert_eq!(at(3, 2, me, 0.2, along), (true, 2, CORNER_HOLD), "a walk asked: a walk");
        assert_eq!(at(3, 2, me, 0.0, along), (true, 3, CORNER_HOLD), "a square corner, a walk asked: the timer alone");
        assert_eq!(at(4, 4, me, 0.7, along), (false, 4, 0.0), "a gentle one, moving its way");
        assert_eq!(at(4, 4, me, 0.7, Some(Vec2::X)), (true, 2, CORNER_HOLD), "a gentle one, moving off its way");
        assert_eq!(at(4, 4, Vec3::new(0.0, 0.0, -2.5), 0.7, Some(Vec2::X)), (false, 4, 0.0), "off its way beyond 2.4 m");
        assert_eq!(at(4, 4, me, 0.7, None), (false, 4, 0.0), "standing");
        assert_eq!(at(4, 4, Vec3::new(0.0, 0.0, -3.3), 0.0, along), (false, 4, 0.0), "beyond the walk distance");
        assert_eq!(at(4, 4, Vec3::new(0.0, 2.5, -2.0), 0.0, along), (false, 4, 0.0), "3D: 3.2 m off with the height");
        assert_eq!(at(1, 4, me, 0.0, along), (false, 1, 0.0), "at a stand's level");
    }

    /// FUN_0004d840 on a route A (0, 0) -> B (10, 0) -> C (10, 10), a square corner at B: 2 m short
    /// of B at the dash it walks (the corner); 3.5 m short of C it runs at most (the end, before
    /// any corner); a Move To's distances (3.2 / 6.0) against the follow's (2.7 / 4.0).
    #[test]
    fn the_pace_near_a_routes_points() {
        let pts = [point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 3]), point(3, 10.0, 10.0, &[2])];
        let g = Graph::new(&pts);
        let walking = |index: i32, me: Vec3, mode: brain::Mode| {
            let mut m = Player::new(2);
            m.command.mode = mode;
            (m.router.cap, m.router.asked) = (NO_CAP, NO_CAP);
            m.position = me;
            m.last_velocity = Vec3::new(6.0, 0.0, 0.0);
            let entries = (0..3).map(|i| Entry { at: g.nodes[i].at, point: Some(i as u32) }).collect();
            m.router.walker = Some(Walker { entries, index, best: f32::MAX, ..Default::default() });
            m
        };
        let mut m = walking(1, Vec3::new(8.0, 0.0, 0.0), brain::Mode::MoveOut);
        pace_near(&mut m, &g);
        assert_eq!((m.router.asked, m.router.cap, m.router.cap_left), (4, 2, CORNER_HOLD), "the square corner at B: a walk, the dash still asked");
        let mut m = walking(2, Vec3::new(10.0, 0.0, 6.5), brain::Mode::MoveOut);
        pace_near(&mut m, &g);
        assert_eq!((m.router.asked, m.router.cap), (3, 3), "3.5 m short of C: a run");
        let mut m = walking(2, Vec3::new(10.0, 0.0, 5.5), brain::Mode::Follow);
        pace_near(&mut m, &g);
        assert_eq!((m.router.asked, m.router.cap), (NO_CAP, NO_CAP), "the follow's distances: 4.5 m is beyond its 4.0");
        let mut m = walking(2, Vec3::new(10.0, 0.0, 5.5), brain::Mode::MoveOut);
        pace_near(&mut m, &g);
        assert_eq!((m.router.asked, m.router.cap), (3, 3), "a Move To's: within its 6.0");
    }

    /// #915's arena: the map editor's ground on a 1 m grid from -4 to 28 across, at 0 but for a walkway 3.5 m up, an L
    /// `half` m wide either side of its middle, from (0, 0) east to its bend at (10, 0) and north to (10, 10); and its
    /// points 0.5 m over it, 1 at (0, 0), 2 at (5, 0), 3 at the bend and 4 at (10, 10), in a line.
    fn walkway(half: f32) -> (world::Arena, Graph) {
        let grid = bf_viewer::arena::GroundGrid { origin: Vec2::splat(-4.0), spacing: 1.0, cells: 32 };
        let within = |v: f32, lo: f32, hi: f32| (lo - half..=hi + half).contains(&v);
        let on = |x: f32, z: f32| (within(x, 0.0, 10.0) && within(z, 0.0, 0.0)) || (within(x, 10.0, 10.0) && within(z, 0.0, 10.0));
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| {
            let (x, z) = ((k % grid.side()) as f32 - 4.0, (k / grid.side()) as f32 - 4.0);
            if on(x, z) { 3.5 } else { 0.0 }
        }).collect();
        let up = |p: WorldPoint| WorldPoint { at: p.at + Vec3::Y * 4.0, ..p };
        let g = Graph::new(&[up(point(1, 0.0, 0.0, &[2])), up(point(2, 5.0, 0.0, &[1, 3])), up(point(3, 10.0, 0.0, &[2, 4])), up(point(4, 10.0, 10.0, &[3]))]);
        (world::Arena::ending_at_ground(grid, &heights, 0.0), g)
    }

    /// A route of `g`'s points by index, each entry at its point.
    fn route_of(g: &Graph, points: &[u32], dropped: Option<u32>) -> Route {
        Route { entries: points.iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped }
    }

    /// #915: `keep_skipped`, a deathmatch bot's look-ahead skip taken back where the way on isn't walkable. On the walkway,
    /// a bot by point 1 whose walk skipped 2 goes on to the bend 3 along the arm; one whose walk skipped the bend goes back
    /// to it, as the step left it before the skip (the walk's current entry the bend's, no skip), the way straight on to 4
    /// going off the walkway's edge.
    #[test]
    fn a_bot_s_skip_off_a_walkway_s_edge_is_taken_back() {
        let (a, mut g) = walkway(2.0);
        let me = Vec3::new(1.0, 3.5 - GROUND, 0.0);
        let skipped = |w: &mut Walker, g: &Graph, k: u32| {
            // (the step's skip: the index past the skipped entry, the target the skipped point's)
            w.index = 2;
            w.skipped = Some(k);
            Step { walking: true, target: g.nodes[k as usize].at, skipped: Some(k), ..Step::default() }
        };
        let along = route_of(&g, &[0, 1, 2], None);
        let mut w = Walker::start(&mut g, &along, false, Some(0));
        let mut s = skipped(&mut w, &g, 1);
        assert_eq!(keep_skipped(&a, &mut w, &g, (me, GRACE), &mut s), None, "along the arm");
        assert_eq!((w.index, w.skipped, s.skipped), (2, Some(1), Some(1)));
        let across = route_of(&g, &[0, 2, 3], None);
        let mut w = Walker::start(&mut g, &across, false, Some(0));
        let mut s = skipped(&mut w, &g, 2);
        let kept = keep_skipped(&a, &mut w, &g, (me, GRACE), &mut s);
        assert!(kept.as_ref().is_some_and(|(k, on, why)| (*k, *on) == (2, 3) && why.ends_with("(#915)")), "across the bend, for the ground: {kept:?}");
        assert_eq!((w.index, w.skipped, s.skipped, w.current()), (1, None, None, Some(2)), "back to the bend");
    }

    /// #915: `keep_first`, the plan's first-entry drop taken back for a deathmatch bot where the way to the route's new
    /// first entry isn't walkable: by point 1 (its own, dropped), a route on along the arm keeps the drop; one that starts
    /// past the bend gets its own point back first.
    #[test]
    fn a_bot_s_first_entry_drop_off_a_walkway_s_edge_is_taken_back() {
        let (a, g) = walkway(2.0);
        let me = Vec3::new(1.0, 3.5 - GROUND, 0.5);
        let mut on = route_of(&g, &[1, 2, 3], Some(0));
        assert_eq!(keep_first(&a, &g, (me, GRACE), false, &mut on), None, "along the arm");
        assert_eq!((on.entries.len(), on.dropped), (3, Some(0)));
        let mut past = route_of(&g, &[3], Some(0));
        let kept = keep_first(&a, &g, (me, GRACE), false, &mut past);
        assert!(kept.is_some(), "past the bend");
        assert_eq!((past.entries.iter().map(|e| e.point).collect::<Vec<_>>(), past.dropped), (vec![Some(0), Some(3)], None), "its own point back first");
        assert_eq!(past.entries[0].at, g.nodes[0].at);
    }

    /// #720: `go_on`, a new route taken up at the point the walk goes to now: on the line, a member that has passed 2 on its way
    /// to 3 goes on to it, whether the route starts at 2 or before it. Not where the route comes to 3 only by its way round, nor
    /// where it doesn't go by it, nor without a walk.
    #[test]
    fn a_new_route_goes_on_where_the_walk_goes() {
        let g = line();
        let mut m = Player::new(2);
        let on = |m: &Player, points: &[u32]| {
            let mut route = route_of(&g, points, None);
            let on = go_on(m, &mut route);
            (on, route.entries.iter().filter_map(|e| e.point).collect::<Vec<_>>(), route.dropped)
        };
        assert_eq!(on(&m, &[1, 2, 3]), (false, vec![1, 2, 3], None));
        m.router.walker = Some(Walker { entries: route_of(&line(), &[1, 2, 3], None).entries, index: 1, ..Default::default() });
        assert_eq!(on(&m, &[1, 2, 3]), (true, vec![2, 3], Some(1)));
        assert_eq!(on(&m, &[0, 1, 2]), (true, vec![2], Some(1)));
        assert_eq!(on(&m, &[2, 3]), (true, vec![2, 3], None));
        assert_eq!(on(&m, &[4, 5, 3, 2]), (false, vec![4, 5, 3, 2], None));
        assert_eq!(on(&m, &[1, 4]), (false, vec![1, 4], None));
    }

    /// #720: on a made map that drop is taken back too where the body doesn't get straight on (`keep_first`), here for a wall
    /// 5 m long on level ground, which the drop's own test of the ground (`ground_way`) doesn't see; and one held there has
    /// its route planned again half a second on, once a hold (`walk_held`).
    #[test]
    fn one_held_on_a_made_map_sets_off_again_by_its_own_point() {
        let grid = bf_viewer::arena::GroundGrid { origin: Vec2::splat(-16.0), spacing: 1.0, cells: 32 };
        let at = |x: f32, y: f32| Vec3::new(x, y, 0.0);
        let side = [[at(-0.5, 0.0), at(4.5, 3.0), at(4.5, 0.0)], [at(-0.5, 0.0), at(-0.5, 3.0), at(4.5, 3.0)]];
        let wall: Vec<([Vec3; 3], u8)> = side.iter().flat_map(|&[p, q, r]| [([p, q, r], 0), ([p, r, q], 0)]).collect();
        let a = world::Arena::ending_at_ground(grid, &[0.0; 33 * 33], 0.0).with_piece(&wall, Mat4::IDENTITY).0;
        let (mut g, _) = super::super::made_nav::graph_of(&a, &[], &[Vec3::new(0.0, 0.0, -4.0)]).expect("a graph");
        let point = |z: f32| g.made.as_ref().unwrap().point_at(Vec3::new(1.8, 0.0, z)).unwrap();
        let (own, next, me) = (point(-1.0), point(2.0), Vec3::new(1.8, -GROUND, -1.0));
        let (mut level, mut made) = (route_of(&g, &[next], Some(own)), route_of(&g, &[next], Some(own)));
        let mut plain = g.clone();
        plain.made = None;
        assert_eq!(keep_first(&a, &plain, (me, GRACE), false, &mut level), None, "a level's");
        assert!(keep_first(&a, &g, (me, GRACE), false, &mut made).is_some_and(|why| why.contains("the body")));
        assert_eq!(made.entries.iter().map(|e| e.point).collect::<Vec<_>>(), [Some(own), Some(next)]);
        let mut m = Player::new(2);
        (m.position, m.router.own.point, m.router.cap, m.router.asked) = (me, Some(own), NO_CAP, 3);
        m.router.walker = Some(Walker::start(&mut g, &made, true, Some(own)));
        for dt in RATES {
            m.router.holds = [None; 2];
            let again: Vec<usize> = (1..=frames(2.0, dt)).filter(|_| {
                pressed(&mut m, &g, dt, (1.8, -1.0), 4.5);
                m.router.replan.take().is_some()
            }).collect();
            assert_eq!(again.len(), 1, "at {dt}");
            assert!((again[0] as f32 * dt - HELD_AGAIN).abs() < 2.0 * FRAME, "{again:?} at {dt}");
        }
    }

    /// A made map 64 m a side with a hill 5.5 m high on it, its top 10 m a side round (10, 0), its sides rising `steep` m a metre (STEEP: 47
    /// degrees), which the movement climbs and the graph leaves out; and with `walled` a wall 3 m high before its west side, 16 m
    /// long. Its graph for one at (-19, 0), and that one, its own point the graph's there.
    fn steep_hill(walled: bool, steep: f32) -> (world::Arena, Graph, Player) {
        let grid = bf_viewer::arena::GroundGrid { origin: Vec2::splat(-32.0), spacing: 1.0, cells: 64 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| {
            let (x, z) = ((k % grid.side()) as f32 - 32.0, (k / grid.side()) as f32 - 32.0);
            (5.5 - ((x - 10.0).abs().max(z.abs()) - 5.0).max(0.0) * steep).clamp(0.0, 5.5)
        }).collect();
        let at = |z: f32, y: f32| Vec3::new(-8.0, y, z);
        let side = [[at(-8.0, 0.0), at(8.0, 3.0), at(8.0, 0.0)], [at(-8.0, 0.0), at(-8.0, 3.0), at(8.0, 3.0)]];
        let wall: Vec<([Vec3; 3], u8)> = side.iter().filter(|_| walled).flat_map(|&[p, q, r]| [([p, q, r], 0), ([p, r, q], 0)]).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0).with_piece(&wall, Mat4::IDENTITY).0;
        let feet = Vec3::new(-19.0, 0.0, 0.0);
        let (g, _) = super::super::made_nav::graph_of(&a, &[], &[feet]).expect("a graph");
        let mut m = Player::new(2);
        m.position = feet - Vec3::Y * GROUND;
        m.router.own.point = g.made.as_ref().unwrap().point_at(feet);
        m.router.made = g.made.clone();
        assert!(m.router.own.point.is_some());
        (a, g, m)
    }

    /// `steep_hill`'s sides of 47 degrees, a little too steep for the graph.
    const STEEP: f32 = 1.072;

    /// #720: a Move To on a made map to ground its graph leaves out, the top of a hill of 47 degrees: straight from where the member
    /// stands when a body gets there so; with a wall between by the graph to a point past the wall from which one does, the
    /// nearest way; to a place on the graph's ground, that very place. The first build went to the graph's point nearest the
    /// place and was done there, 9 to 12 m short, at the hill's foot.
    #[test]
    fn a_move_to_goes_on_where_the_graph_ends() {
        let top = Vec3::new(10.0, 5.5, 0.0);
        let (a, g, m) = steep_hill(false, STEEP);
        assert!(g.made.as_ref().unwrap().point_at(top).is_none() && g.made.as_ref().unwrap().point_at(Vec3::new(1.5, 1.5, 0.0)).is_none(), "nothing on the hill");
        assert_eq!(made_dest(Some(&a), &m, &g, top), None, "straight up it");
        let (a, g, m) = steep_hill(false, 2.05);
        assert_eq!(made_dest(Some(&a), &m, &g, Vec3::new(3.8, 3.1, 0.0)), None, "straight up onto a side of 64 degrees");
        let (a, g, m) = steep_hill(true, STEEP);
        let Some(Dest::Point(p)) = made_dest(Some(&a), &m, &g, top) else { panic!("by the graph round the wall") };
        let at = g.nodes[p as usize].at;
        assert!(super::super::nav::way_from(&a, &g.nodes[p as usize], top, GRACE).is_ok(), "from {at}");
        assert!(at.x > -8.0 && at.x < 8.0 && at.xz().distance(top.xz()) < 22.0, "past the wall, before the hill: {at}");
        // (a place on the ground there: itself, on its floor; one the graph's own points are at: the point)
        let place = Vec3::new(-14.3, 0.3, 9.1);
        let own = g.made.as_ref().unwrap().point_at(place);
        assert_eq!(made_dest(Some(&a), &m, &g, place), own.map(|point| Dest::Beside { at: place.with_y(-GROUND), point }));
        assert_eq!(made_dest(Some(&a), &m, &g, at), Some(Dest::Point(p)));
    }

    /// #720: a Move To on a made map is done only at its place (`move_out`): where its route is over short of it, held there or with no
    /// more of the graph, the rest is straight (None), and so it stays for that order, whichever way it goes; not under the place
    /// either, nor over it. The first build said it was there at its route's end, wherever that was.
    #[test]
    fn a_move_to_is_done_only_at_its_place() {
        let (_, mut g, mut m) = steep_hill(true, STEEP);
        let place = Vec3::new(-14.3, 0.0, 20.1);
        assert!(matches!(move_out(&mut m, &mut g, Some(place)), Some(Way::Go { .. })), "by a route");
        // (its route over on its way there)
        m.position = Vec3::new(-18.0, -GROUND, 9.0);
        m.router.walker.as_mut().unwrap().done = true;
        assert_eq!(move_out(&mut m, &mut g, Some(place)), None, "straight on");
        assert!(m.router.straight.is_some_and(|s| s.on) && m.router.walker.is_none());
        assert_eq!(move_out(&mut m, &mut g, Some(place)), None, "and no route again");
        // (and at the place)
        m.router.straight = None;
        assert!(matches!(move_out(&mut m, &mut g, Some(place)), Some(Way::Go { .. })), "another order there");
        m.position = place - Vec3::Y * GROUND + Vec3::X;
        m.router.walker.as_mut().unwrap().done = true;
        assert_eq!(move_out(&mut m, &mut g, Some(place)), Some(Way::There));
        for (off, there) in [(Vec3::X * 2.0, true), (Vec3::X * 2.2, false), (Vec3::Y * 2.4, true), (Vec3::Y * 3.0, false), (Vec3::Y * -3.0, false)] {
            m.position = place - Vec3::Y * GROUND + off;
            assert_eq!(is_there(&m, place), there, "{off}");
        }
    }

    /// #720: who has no point of its own on a made map's graph walks by none (`graph_for`), and who has no way on it to where it goes
    /// neither, what it had of a route dropped (`toward`); on a level both have its points, as in the game. A new graph's
    /// characters are bots by their brains again.
    #[test]
    fn one_with_no_way_on_a_made_map_walks_by_no_graph() {
        let tops: Vec<([Vec3; 3], u8)> = [[(10.0, -4.0), (10.0, 4.0), (18.0, 4.0)], [(10.0, -4.0), (18.0, 4.0), (18.0, -4.0)]].iter()
            .map(|t| (t.map(|(x, z)| Vec3::new(x, 9.0, z)), 0)).collect();
        let a = steep_hill(false, STEEP).0.with_piece(&tops, Mat4::from_translation(Vec3::X * -30.0)).0;
        let (ground, top) = (Vec3::new(-28.0, 0.0, 20.0), Vec3::new(-16.0, 9.0, 0.0));
        let (mut g, _) = super::super::made_nav::graph_of(&a, &[], &[ground, top]).expect("a graph");
        let at = |g: &Graph, p: Vec3| g.made.as_ref().unwrap().point_at(p);
        let (low, high, far) = (at(&g, ground), at(&g, top), at(&g, Vec3::new(28.0, 0.0, 20.0)));
        assert!(low.is_some() && high.is_some() && far.is_some());
        let mut m = Player::new(2);
        m.position = ground - Vec3::Y * GROUND;
        assert!(graph_for(&m, Some(&mut g)).is_none(), "no point of its own");
        m.router.own.point = low;
        assert!(graph_for(&m, Some(&mut g)).is_some());
        plan(&mut m, &mut g, Dest::Point(far.unwrap()), "a test").unwrap();
        let by_graph = |m: &mut Player, g: &mut Graph, to: Option<u32>| toward_in(Some(&a), m, Some(g), top - Vec3::Y * GROUND, to).is_some();
        assert!(by_graph(&mut m, &mut g, far) && m.router.walking());
        assert!(!by_graph(&mut m, &mut g, high) && !m.router.walking(), "up on the top");
        assert!(!by_graph(&mut m, &mut g, None));
        g.made = None;
        assert!(by_graph(&mut m, &mut g, high) && by_graph(&mut m, &mut g, None), "a level's");
        m.router.own.point = None;
        assert!(graph_for(&m, Some(&mut g)).is_some());
        m.router.bot = true;
        new_graph(&mut m, Some(&mut g));
        assert!(!bot(&m));
    }

    /// #720: one up on a hill too steep for a made map's graph is gone straight at from where a body gets to it so (`toward`), and the
    /// feelers leave the hill's side to that way, for as long as it is that place the walk is steered at (play_avoid.rs
    /// `ground_shown`): a follower whose leader stood on a hill of 60 degrees ran to his point at its foot, on another side as often
    /// as not, and round and round the hill from there. From behind a wall it's gone to by the graph, and so is one on the graph's
    /// ground. The way is looked at again after half a second.
    #[test]
    fn one_up_on_a_steep_hill_is_gone_straight_at() {
        let (top, ground) = (Vec3::new(10.0, 5.5 - GROUND, 0.0), Vec3::new(-14.0, -GROUND, 12.0));
        let foot = Vec3::new(-0.8, 0.8, 0.0);
        for (walled, to) in [(false, top), (true, top), (false, ground)] {
            let (a, mut g, mut m) = steep_hill(walled, STEEP);
            let point = g.nearest_valid(to);
            let by_graph = toward_in(Some(&a), &mut m, Some(&mut g), to, point).is_some();
            assert_eq!(by_graph, walled || to == ground, "walled {walled}, to {to}");
            assert_eq!(m.router.direct.map(|d| d.ok), (to == top).then_some(!walled));
            let met = |m: &Player, to: Vec3| avoid::meets(&a, avoid::ground_shown(m, to).as_deref(), foot, Vec3::X, 4.0).is_some();
            assert_eq!(met(&m, top), by_graph, "the hill's side");
            assert!(met(&m, top + Vec3::Z), "on the way to another place");
            // (the wall put up or taken away: known half a second later)
            let other = steep_hill(!walled, STEEP).0;
            if to == top {
                m.sim_time += DIRECT_AGAIN - 0.1;
                assert_eq!(direct(Some(&other), &mut m, to), !walled);
                m.sim_time += 0.2;
                assert_eq!(direct(Some(&other), &mut m, to), walled);
            }
        }
    }

    /// A deathmatch bot's walk stepped from place to place (across) on `walkway` (`bot_step` at the routes' radius,
    /// `nav::ARRIVE`, nothing in the way of the game's own rays or its body): each step's current entry after it, whether it
    /// reached a point, and what the ground held it to.
    fn walked(a: &world::Arena, g: &mut Graph, w: &mut Walker, places: &[(f32, f32)]) -> Vec<(i32, bool, Option<(u32, u32)>)> {
        let at = |(x, z): (f32, f32)| Vec3::new(x, 3.5 - GROUND, z);
        let mut last = at(places[0]);
        places.iter().map(|&p| {
            let me = at(p);
            let (s, taken) = bot_step(a, w, g, (me, last), GRACE, false, nav::ARRIVE, 0.0, &|_, _, _| true);
            last = me;
            assert!(s.walking && taken.body.is_none());
            (w.index, s.reached.is_some(), taken.ground.map(|(p, on, _)| (p, on)))
        }).collect()
    }

    /// #915's review: `hold_corner`, the corner rule's hold for the ground under a deathmatch bot. On a walkway 2 m wide a
    /// bot coming to the bend 3 is within the walk's 2 m of it at (8.2, 0), where the game's step takes it as reached, the
    /// way on to 4 clear of walls, and sends the bot over the inner edge. The bot's step holds it to the bend: its corner
    /// point, the walk's target and current entry, closed to within 0.6 m, and then on along the other arm. On one 4 m
    /// wide the way on is walkable from there, and it goes on at once, as the game's.
    #[test]
    fn a_bot_is_held_to_a_walkway_s_bend_until_the_way_on_is_walkable() {
        let (a, mut g) = walkway(1.0);
        let round = route_of(&g, &[2, 3], None);
        let mut w = Walker::start(&mut g, &round, false, Some(1));
        let me = Vec3::new(8.2, 3.5 - GROUND, 0.0);
        let s = w.clone().step(&mut g, me, me, false, nav::ARRIVE, 0.0, &|_, _, _| true);
        assert_eq!(s.reached, Some((Some(2), nav::kind::WORLD)), "the game's rule, walls alone: reached 1.8 m off");
        w.best = 4.0;
        assert_eq!(walked(&a, &mut g, &mut w, &[(8.2, 0.0)]), [(0, false, Some((2, 3)))], "held to the bend");
        assert_eq!((w.corner, w.target, w.best, w.current()), (Some(2), g.nodes[2].at, 4.0, Some(2)));
        // (closing to it as the game's corner point: no reach, so nothing to hold, until within 0.6 m)
        assert_eq!(walked(&a, &mut g, &mut w, &[(8.2, 0.0), (8.8, 0.0), (9.3, 0.0), (9.5, 0.0)]),
                   [(0, false, None), (0, false, None), (0, false, None), (1, true, None)], "within 0.6 m: on to 4");
        assert_eq!((w.corner, w.current()), (None, Some(3)));
        // (the pass test, FUN_00025870, takes the corner point behind a bot running off from it as passed: held to it all
        // the same)
        let mut w = Walker::start(&mut g, &round, false, Some(1));
        assert_eq!(walked(&a, &mut g, &mut w, &[(8.4, 0.0), (8.2, 0.0), (8.0, 0.0)]), [(0, false, Some((2, 3))); 3], "running off from it");
        let (a, mut g) = walkway(2.0);
        let round = route_of(&g, &[2, 3], None);
        let mut w = Walker::start(&mut g, &round, false, Some(1));
        assert_eq!(walked(&a, &mut g, &mut w, &[(8.2, 0.0)]), [(1, true, None)], "walkable from there");
    }

    /// #920's arena: flat ground with points 1 at (0, 0), 2 at (5, 0) and 3 at (5, 5), 0.5 m over it, in a line, and two
    /// boxes 2 m tall in the turn, x 3.2..4.2 by z 2..2.5 and x 4.2..4.4 by z 1..2.5: a body steered at 3 from short of 2
    /// runs into the corner between them, and one that turns on 2 passes by them. Point 4, off 2, is behind the boxes, at
    /// (3.7, 3.5).
    fn pocket() -> (world::Arena, Graph) {
        let up = |p: WorldPoint| WorldPoint { at: p.at + Vec3::Y * 0.5, ..p };
        let g = Graph::new(&[up(point(1, 0.0, 0.0, &[2])), up(point(2, 5.0, 0.0, &[1, 3, 4])), up(point(3, 5.0, 5.0, &[2])), up(point(4, 3.7, 3.5, &[2]))]);
        // (a box's four sides, each facing out)
        let sides = |lo: Vec2, hi: Vec2| {
            let at = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
            (0..4).flat_map(|k| {
                let (p, q) = (at[k], at[(k + 1) % 4]);
                let v = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
                [([v(p, 0.0), v(p, 2.0), v(q, 2.0)], 0u8), ([v(p, 0.0), v(q, 2.0), v(q, 0.0)], 0u8)]
            }).collect::<Vec<_>>()
        };
        let mut tris = sides(Vec2::new(3.2, 2.0), Vec2::new(4.2, 2.5));
        tris.extend(sides(Vec2::new(4.2, 1.0), Vec2::new(4.4, 2.5)));
        (world::Arena::flat(0.0).with_piece(&tris, Mat4::IDENTITY).0, g)
    }

    /// #920: `hold_to_link` and the skip's test of the body. A bot 1.8 m short of point 2, where the game's step takes it as
    /// reached and turns to 3, would run into the corner of the boxes from there, and the link from 2 itself is clear: it's
    /// held on to 2, not let go at the corner rule's 0.6 m but 0.3 m short of it, where its way on is clear. It goes on where
    /// it is once it comes no nearer, is past the point, or runs off from it; one that goes from the point already as it is
    /// reached isn't held at all, 1.8 m short of it or passed 2.1 m back.
    /// From 0.8 m short of 2 its body would get to 3 round the boxes' edge, touching them, and it's held too; from 0.4 m beside
    /// 2 it passes clear of them and isn't. With point 4 next, behind the boxes from 2 too, it isn't held, nor held on by a hold
    /// from another route. A skip past 2, the game's corridor clear, is taken back for the body. A route planned anew on the
    /// way (`plan_within`, `start`) keeps the hold, and one planned where the bot comes no nearer doesn't begin it again.
    #[test]
    fn a_bot_goes_on_to_a_point_its_body_can_t_turn_short_of() {
        let (a, mut g) = pocket();
        let at = |x: f32, z: f32| Vec3::new(x, -GROUND, z);
        let round = route_of(&g, &[1, 2], None);
        let s = Walker::start(&mut g, &round, false, Some(0)).step(&mut g, at(3.2, 0.0), at(3.2, 0.0), false, nav::ARRIVE, 0.0, &|_, _, _| true);
        assert_eq!(s.reached, Some((Some(1), nav::kind::WORLD)), "the game's rule: reached 1.8 m off");
        // (the walk stepped through the places: its current entry after each step, and what it's held to as a hold begins)
        let walked = |g: &mut Graph, places: &[(f32, f32)]| {
            let mut w = Walker::start(g, &round, false, Some(0));
            w.best = 4.0;
            let mut last = at(places[0].0, places[0].1);
            places.iter().map(|&(x, z)| {
                let (s, taken) = bot_step(&a, &mut w, g, (at(x, z), last), GRACE, false, nav::ARRIVE, 0.0, &|_, _, _| true);
                last = at(x, z);
                assert!(s.walking && taken.ground.is_none() && taken.skip.is_none());
                assert_eq!((w.corner, w.best), if w.index == 0 { (Some(1), 4.0) } else { (None, f32::MAX) }, "held as the corner rule holds it");
                assert_eq!(s.target, g.nodes[w.index as usize + 1].at);
                (w.index, taken.body.map(|(p, on, _)| (p, on)))
            }).collect::<Vec<_>>()
        };
        let begun = (0, Some((1, 2)));
        assert_eq!(walked(&mut g, &[(3.2, 0.0), (4.0, 0.0), (4.5, 0.0), (4.7, 0.0)]), [begun, (0, None), (0, None), (1, None)],
                   "on to where its way on is clear");
        assert_eq!(walked(&mut g, &[(3.2, 0.0), (4.5, 0.0), (4.5, 0.0)]), [begun, (0, None), (1, None)], "no nearer");
        assert_eq!(walked(&mut g, &[(3.2, 0.0), (4.6, 0.0), (4.5, -0.1)]), [begun, (0, None), (1, None)], "farther off again");
        assert_eq!(walked(&mut g, &[(3.2, 0.0), (3.1, 0.0)]), [begun, (1, None)], "running off from it");
        for (from, to, corner) in [(3.3, 3.2, None), (3.0, 2.9, Some(1))] {
            let mut w = Walker::start(&mut g, &round, false, Some(0));
            w.corner = corner;
            let (s, taken) = bot_step(&a, &mut w, &mut g, (at(to, 0.0), at(from, 0.0)), GRACE, false, nav::ARRIVE, 0.0, &|_, _, _| true);
            assert!(s.reached.is_some() && !taken.held() && w.index == 1, "going from it at {to}: {taken:?}");
        }
        let short = |x: f32, z: f32| super::super::nav::body_on(&a, Vec2::new(x, z), 0.0, &g.nodes[2], GRACE, floor_to(&g, 2));
        assert!(short(3.2, 0.0).1.is_err() && short(4.2, 0.0).1.is_ok() && short(4.2, 0.0).0 > LINK_TOUCH, "{:?}, {:?}", short(3.2, 0.0), short(4.2, 0.0));
        assert!(matches!(short(4.9, 0.4), (s, Ok(())) if s < 0.01) && super::super::nav::body_link(&a, &g.nodes[1], &g.nodes[2], GRACE, floor_to(&g, 2)).is_some_and(|s| s < 0.01));
        assert_eq!(walked(&mut g, &[(4.2, 0.0)]), [begun], "it would touch the boxes");
        assert_eq!(walked(&mut g, &[(4.9, 0.4)]), [(1, None)], "clear of them");
        let behind = route_of(&g, &[1, 3], None);
        for close in [None, Some((1, 2.0))] {
            let mut w = Walker::start(&mut g, &behind, false, Some(0));
            w.close = close;
            let (_, taken) = bot_step(&a, &mut w, &mut g, (at(3.2, 0.0), at(3.2, 0.0)), GRACE, false, nav::ARRIVE, 0.0, &|_, _, _| true);
            assert!(!taken.held() && w.index == 1 && w.close.is_none(), "{taken:?}");
        }
        let through = route_of(&g, &[0, 1, 2], None);
        let mut w = Walker::start(&mut g, &through, false, Some(0));
        let mut s = Walker::step(&mut w, &mut g, at(2.5, 0.0), at(2.5, 0.0), false, 3.0, 0.0, &|_, _, _| true);
        assert_eq!((s.skipped, w.index), (Some(1), 2), "the game's skip past 2, from 2.5 m past 1");
        let kept = keep_skipped(&a, &mut w, &g, (at(2.5, 0.0), GRACE), &mut s);
        assert!(kept.as_ref().is_some_and(|(k, on, why)| (*k, *on) == (1, 2) && why.ends_with("(#920)")) && w.index == 1, "back to 2, for the body: {kept:?}");
        for planned in [true, false] {
            let mut m = Player::new(2);
            m.router.own.point = Some(0);
            // (each place a new route's start, its own point 1 left out by FUN_00041320, then the first step: the walk's current entry,
            // and what it's held to as a hold begins; the last two within the 0.6 m where the hold is asked again)
            let steps = [3.2, 4.5, 4.5].map(|x| {
                m.position = at(x, 0.0);
                match planned {
                    true => plan(&mut m, &mut g, Dest::Point(2), "test").unwrap(),
                    false => start(&mut m, &mut g, round.entries.clone(), "test"),
                }
                let (me, last) = (m.position, m.router.last.unwrap());
                let w = m.router.walker.as_mut().unwrap();
                assert_eq!(w.entries.iter().map(|e| e.point).collect::<Vec<_>>(), [Some(1), Some(2)]);
                let (_, taken) = bot_step(&a, w, &mut g, (me, last), GRACE, false, nav::ARRIVE, 0.0, &|_, _, _| true);
                (w.index, taken.body.map(|(p, on, _)| (p, on)))
            });
            assert_eq!(steps, [begun, (0, None), (1, None)], "planned {planned}: held on through a new route, and not where it comes no nearer");
        }
    }

    /// #920: the hold is for walls, not for the ground `body_walk` stops at with none in its way. Point 3 stands 4 m up a
    /// 45-degree slope that rises along x: from 2, across it, the body's last steps, from within 0.6 m of 3, rise 0.43 m, and
    /// from where the step counts 2 as reached, 1.9 m short of it and nearer the fall line, 0.54 m, too far under 3's floor
    /// by that test (over STEP_UP). On a made map (#720) that rise is within what the slope brings on what's left of the way:
    /// the ground stops nobody there, and nobody is held there either.
    #[test]
    fn a_bot_isn_t_held_for_the_ground_of_its_way_on() {
        let up = |p: WorldPoint, y: f32| WorldPoint { at: p.at + Vec3::Y * y, ..p };
        let mut g = Graph::new(&[up(point(1, 3.0, -1.0, &[2]), 0.5), up(point(2, 3.0, 3.9, &[1, 3]), 0.5), up(point(3, 8.0, 0.0, &[2]), 4.5)]);
        // (the slope, and the ground before it from x -4)
        let (o, p, q, z) = (Vec3::new(-4.0, 0.0, -4.0), Vec3::new(4.0, 0.0, -4.0), Vec3::new(12.0, 8.0, -4.0), Vec3::Z * 12.0);
        let tris = [([p, q + z, q], 0), ([p, p + z, q + z], 0), ([o, p + z, p], 0), ([o, o + z, p + z], 0)];
        let stage = || world::Arena::flat(0.0).with_piece(&tris, Mat4::IDENTITY).0;
        for (a, made) in [(stage().as_level(), false), (stage(), true)] {
            let (short, there) = super::super::nav::body_on(&a, Vec2::new(3.0, 1.99), 0.0, &g.nodes[2], GRACE, floor_to(&g, 2));
            assert!(short < 0.01 && if made { there.is_ok() } else { there.as_ref().is_err_and(|why| why.contains("under the far end's floor")) }, "{short} {there:?}");
            assert!(super::super::nav::body_link(&a, &g.nodes[1], &g.nodes[2], GRACE, floor_to(&g, 2)).is_some_and(|s| s < 0.01));
            let route = route_of(&g, &[1, 2], None);
            let mut w = Walker::start(&mut g, &route, false, Some(0));
            let me = Vec3::new(3.0, -GROUND, 1.99);
            let (s, taken) = bot_step(&a, &mut w, &mut g, (me, me), GRACE, false, nav::ARRIVE, 0.0, &|_, _, _| true);
            assert!(s.reached == Some((Some(1), nav::kind::WORLD)) && !taken.held() && w.index == 1 && w.close.is_none(), "{taken:?}");
        }
    }

    /// #915's review: a deathmatch bot's own point kept first (`keep_first`) is walked to: 1.1 m from point 1, within the
    /// 2 m the walk counts it as reached from, the bot goes to it before the walk goes on, where the first round's took
    /// the refused line in the same frame.
    #[test]
    fn a_bot_walks_to_its_own_point_kept_first() {
        let (a, mut g) = walkway(2.0);
        let mut route = route_of(&g, &[3], Some(0));
        assert!(keep_first(&a, &g, (Vec3::new(1.0, 3.5 - GROUND, 0.5), GRACE), false, &mut route).is_some());
        let mut w = Walker::start(&mut g, &route, false, Some(0));
        assert_eq!(walked(&a, &mut g, &mut w, &[(1.0, 0.5), (0.8, 0.4), (0.5, 0.3)]), [(0, false, Some((0, 3))), (0, false, None), (1, true, None)]);
    }

    /// #915's review: a point with an own radius (h_e6564e8a), which the corner rule's 0.6 m gives way to, is asked about
    /// again at each step within it, and goes on within 0.6 m whatever the ground, so no bot is held at one for good.
    #[test]
    fn a_bot_is_let_go_within_the_corner_radius_of_a_point_with_its_own() {
        let (a, mut g) = walkway(2.0);
        g.nodes[0].radius = 1.0;
        let route = route_of(&g, &[0, 3], None);
        let mut w = Walker::start(&mut g, &route, false, Some(0));
        w.best = 9.0;
        assert_eq!(walked(&a, &mut g, &mut w, &[(1.2, 0.0), (0.9, 0.0), (0.7, 0.0)]), [(0, false, None), (0, false, Some((0, 3))), (0, false, Some((0, 3)))]);
        assert_eq!(w.best, 9.0, "the stuck rule goes on counting");
        assert_eq!(walked(&a, &mut g, &mut w, &[(0.55, 0.0)]), [(1, true, None)]);
    }

    /// #915's review: `upkeep_stays` asks the own point upkeep with its frame count at 0, where its near walk goes two links
    /// on, as it does every eighth frame: point 1, level with the bot, doesn't stay its own while point 3, two links on and
    /// 2.2 m over it, is nearer, whatever the bot's count is at, and does with 3's link gone.
    #[test]
    fn a_pick_the_upkeep_takes_back_two_links_on_doesn_t_stay() {
        let up = |p: WorldPoint, y: f32| WorldPoint { at: p.at + Vec3::Y * y, ..p };
        let points = |link: &[u32]| Graph::new(&[up(point(1, 5.0, 0.0, &[2]), 0.5), up(point(2, 4.0, 5.0, link), 0.5), up(point(3, 0.0, 0.0, &[2]), 3.0)]);
        let mut m = Player::new(2);
        m.position = Vec3::new(0.0, 1.05, 0.0);
        m.router.own.flags = OwnPoint::WANTED | OwnPoint::WALK | (1 << 3);
        let g = points(&[1, 3]);
        assert!(level_off(m.position, g.nodes[2].at) && !level_off(m.position, g.nodes[0].at));
        assert!(!upkeep_stays(&m, &g, 0), "two links on: 3, off its level");
        assert!(upkeep_stays(&m, &points(&[1]), 0), "no way to 3");
    }

    /// #915's review: `plan_afoot`, a deathmatch bot that can walk neither straight on past its own point nor to it plans
    /// from one it can walk to. On the ground beside the walkway, its own point 1 up on it and its route's next one, 2, too,
    /// it takes point 4 on the ground, whose link joins 1; with 4 out of the search it has none, and keeps its own; up on
    /// the walkway by point 1 it can walk to that one, and keeps it.
    #[test]
    fn a_bot_under_its_own_point_plans_from_one_it_can_walk_to() {
        let (a, _) = walkway(1.0);
        let up = |p: WorldPoint, y: f32| WorldPoint { at: p.at + Vec3::Y * y, ..p };
        let mut g = Graph::new(&[up(point(1, 0.0, 0.0, &[2, 4]), 4.0), up(point(2, 5.0, 0.0, &[1, 3]), 4.0), up(point(3, 10.0, 0.0, &[2]), 4.0),
                                 up(point(4, 2.0, -3.6, &[1]), 0.5)]);
        let points = |r: &Route| r.entries.iter().map(|e| e.point.unwrap()).collect::<Vec<_>>();
        let to = Dest::Point(2);
        let mut m = Player::new(2);
        m.position = Vec3::new(0.5, -GROUND, -2.6);
        m.router.own.point = Some(0);
        let mut route = g.plan(m.position, Some(0), to, None, &|_, _, _| true).unwrap().0;
        assert_eq!((points(&route), route.dropped), (vec![1, 2], Some(0)), "the game's drop: walls alone");
        assert!(keep_first(&a, &g, (m.position, GRACE), false, &mut route).is_some());
        g.nodes[3].state &= !nav::VALID;
        assert!(plan_afoot(&a, &mut m, &mut g, to, None).is_none(), "no point it can walk to");
        assert_eq!(m.router.own.point, Some(0));
        g.nodes[3].state |= nav::VALID;
        let (p, mut route, _) = plan_afoot(&a, &mut m, &mut g, to, None).unwrap();
        assert_eq!((p, m.router.own.point), (3, Some(3)));
        assert!(keep_first(&a, &g, (m.position, GRACE), false, &mut route).is_some(), "the walkway's side");
        assert_eq!(points(&route), [3, 0, 1, 2], "by the ground's point, then up");
        (m.position, m.router.own.point) = (Vec3::new(1.0, 3.5 - GROUND, 0.5), Some(0));
        assert!(plan_afoot(&a, &mut m, &mut g, to, None).is_none(), "beside its own point");
        assert_eq!(m.router.own.point, Some(0));
    }

    /// #915's review: an own point picked again (`Router::replan`) plans the route a character walks again from it, and
    /// none for one whose route has ended, its destination still there (`Router::dest`).
    #[test]
    fn only_a_route_under_way_is_planned_again() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 3]), point(3, 20.0, 0.0, &[2])]);
        let mut m = Player::new(2);
        m.position = Vec3::new(4.0, 1.0, 5.0);
        (m.router.own.point, m.router.dest, m.router.replan) = (Some(0), Some(Dest::Point(2)), Some("test"));
        ai_update(&mut m, &[], &mut g, 0.1);
        assert!(!m.router.walking() && m.router.replan.is_none(), "no route: none planned");
        let was = route_of(&g, &[1, 2], None);
        m.router.walker = Some(Walker::start(&mut g, &was, true, Some(0)));
        m.router.walker.as_mut().unwrap().index = 1;
        m.router.replan = Some("test");
        ai_update(&mut m, &[], &mut g, 0.1);
        let w = m.router.walker.as_ref().unwrap();
        assert_eq!((w.index, names(&g, w).last().copied(), m.router.replan), (0, Some(3), None), "planned again from its start");
    }

    /// #915: `level_off`, a deathmatch bot's own point off its level: more than LEVEL_BELOW under the position less
    /// OWN_DROP, or more than LEVEL_ABOVE over it (FUN_0014f860's bounds).
    #[test]
    fn an_own_point_off_its_level() {
        let at = Vec3::new(0.0, 10.0, 0.0);
        let p = |y: f32| Vec3::new(3.0, y, 0.0);
        assert!(level_off(at, p(7.0)), "2.75 m under");
        assert!(!level_off(at, p(7.5)), "2.25 m under");
        assert!(!level_off(at, p(9.75)), "level");
        assert!(!level_off(at, p(11.0)), "1.25 m over");
        assert!(level_off(at, p(11.5)), "1.75 m over");
    }

    /// `point` on `walkway`'s top, 0.5 m over it.
    fn above(name: u32, x: f32, z: f32, links: &[u32]) -> WorldPoint {
        let p = point(name, x, z, links);
        WorldPoint { at: p.at + Vec3::Y * 4.0, ..p }
    }

    /// The teleporter pad on node `point` of `g` warping to node `to` (#858), its entry named 0xA0, its plate `half` m wide either way of
    /// the point.
    fn pad(g: &Graph, point: u32, to: u32, half: f32) -> nav::NewPad {
        let plate = nav::Plate { inv: Mat4::from_translation(g.nodes[point as usize].at).inverse(), half: Vec3::new(half, 2.4, half) };
        nav::NewPad { point, to, name: 0xA0, had: false, plate }
    }

    /// #943: a deathmatch bot's route planned again from the own point picked for it stays within the budget it was found in (`plan_again`).
    /// From 1 the way to 4 is 20 m; from 3, which it's given, it's 92 m round by 5 and 6. The approach's 60 m reaches all of that way's points,
    /// and it's over them in length: the route is over; so it is at 35 m, which 6 lies past, and nothing is found. Within 100 m the bot walks
    /// it, the budget kept for the next time; a route found with none is planned again however long. Any other plan, start or end of a
    /// route forgets the budget.
    #[test]
    fn a_route_planned_again_keeps_its_budget() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 4]), point(3, 0.0, 8.0, &[5]), point(4, 20.0, 0.0, &[]), point(5, 0.0, 40.0, &[6]),
                                 point(6, 20.0, 40.0, &[4])]);
        for (within, on) in [(Some(60.0), false), (Some(35.0), false), (Some(100.0), true), (None, true)] {
            let mut m = Player::new(2);
            m.position = Vec3::new(1.0, 1.0, 5.0);
            (m.router.bot, m.router.own.point) = (true, Some(0));
            plan_within(&mut m, &mut g, Dest::Point(3), "test", within).unwrap();
            assert_eq!((names(&g, m.router.walker.as_ref().unwrap()), m.router.within), (vec![2, 4], within));
            // (`relevel`'s pick)
            (m.router.own.point, m.router.replan) = (Some(2), Some("test"));
            ai_update(&mut m, &[], &mut g, 0.1);
            assert_eq!(m.router.walking(), on, "within {within:?}");
            assert_eq!(m.router.within, within.filter(|_| on));
            if on {
                assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [5, 6, 4], "within {within:?}");
            }
        }
        let mut m = Player::new(2);
        m.router.own.point = Some(0);
        let mut within = |with: &dyn Fn(&mut Player, &mut Graph)| {
            plan_within(&mut m, &mut g, Dest::Point(3), "test", Some(60.0)).unwrap();
            assert_eq!(m.router.within, Some(60.0));
            with(&mut m, &mut g);
            m.router.within
        };
        let entries = || vec![Entry { at: Vec3::ZERO, point: Some(1) }];
        assert_eq!(within(&|m, g| plan(m, g, Dest::Point(3), "test").unwrap()), None);
        assert_eq!(within(&|m, g| start(m, g, entries(), "test")), None);
        assert_eq!(within(&|m, g| copy(m, g, entries(), "test")), None);
        assert_eq!(within(&|m, g| stop(m, g)), None);
    }

    /// #858, a test #915 left out: a teleporter pad's entry, reached by its warp, isn't held to for the ground (`hold_corner`). The bot, warped
    /// from the pad at (0, 0) to its pair's point 2 by the walkway's bend and pushed back round the inner corner, can't walk straight on to 2
    /// from there; it goes on to it all the same, and not back to the plate it left 8 m behind.
    #[test]
    fn a_bot_warped_by_a_pad_isn_t_held_to_its_entry() {
        let (a, _) = walkway(1.0);
        // (the pads' points direction points, as every arena's are)
        let on_pad = |p: WorldPoint| WorldPoint { kind: 0x0CEC_69DF, ..p };
        let mut g = Graph::new(&[on_pad(above(1, 0.0, 0.0, &[])), on_pad(above(2, 10.0, 2.8, &[3])), above(3, 10.0, 10.0, &[2])]);
        let entry = g.add_pads(&[pad(&g, 0, 1, 1.15)])[0].entry;
        let route = route_of(&g, &[entry, 1, 2], None);
        let mut w = Walker::start(&mut g, &route, false, None);
        let me = Vec3::new(8.0, 3.5 - GROUND, 0.9);
        assert!(super::super::nav::ground_way(&a, me.xz(), 3.5, &g.nodes[1], GRACE, floor_to(&g, 1)).is_err(), "round the inner corner");
        let (s, taken) = bot_step(&a, &mut w, &mut g, (me, me), GRACE, false, nav::ARRIVE, 0.0, &|_, _, _| true);
        assert!(s.reached == Some((Some(entry), nav::kind::DIRECTION)) && !taken.held(), "{taken:?}");
        assert_eq!((w.index, w.current(), s.target), (1, Some(1), g.nodes[1].at));
    }

    /// #858, a test #915 left out: a bot that stands on the plate of its route's first pad doesn't get its own point back before it
    /// (`keep_first`), whatever the ground to the plate's middle: it is there. Off the plate, on the same spot, it does.
    #[test]
    fn a_bot_on_its_pad_s_plate_doesn_t_go_back_to_its_own_point() {
        let (a, _) = walkway(1.0);
        for (half, first) in [(2.4, vec![Some(3), Some(2)]), (1.15, vec![Some(0), Some(3), Some(2)])] {
            let mut g = Graph::new(&[above(1, 5.0, 0.0, &[2]), above(2, 10.0, 2.8, &[]), above(3, 10.0, 10.0, &[])]);
            let entry = g.add_pads(&[pad(&g, 1, 2, half)])[0].entry;
            let mut route = route_of(&g, &[entry, 2], Some(0));
            let kept = keep_first(&a, &g, (Vec3::new(8.0, 3.5 - GROUND, 0.9), GRACE), false, &mut route);
            assert_eq!(route.entries.iter().map(|e| e.point).collect::<Vec<_>>(), first, "a plate {half} m wide: {kept:?}");
        }
    }

    /// #858, a test #915 left out: the own point picked again for a deathmatch bot (`walkable_point`) is never a teleporter pad's point or
    /// entry, though they lie nearest, in sight, on its level and in the graph's one strong component.
    #[test]
    fn a_pad_is_no_point_to_walk_to() {
        let up = |p: WorldPoint| WorldPoint { at: p.at + Vec3::Y * 0.5, ..p };
        let mut g = Graph::new(&[up(point(1, 2.0, 0.0, &[3])), up(point(2, 40.0, 0.0, &[4])), up(point(3, 0.0, 4.0, &[1])), up(point(4, 36.0, 0.0, &[2]))]);
        let a = world::Arena::flat(0.0);
        let mut m = Player::new(2);
        m.position = Vec3::new(0.0, -GROUND, 0.0);
        assert_eq!(walkable_point(&a, &m, &g, &[1, 3], false), Some(0), "with no pads, the nearest");
        let (near, far) = (pad(&g, 0, 1, 1.15), nav::NewPad { name: 0xB0, ..pad(&g, 1, 0, 1.15) });
        g.add_pads(&[near, far]);
        assert_eq!(g.strong().0, [0; 6], "all in one piece, by the warps");
        assert_eq!(walkable_point(&a, &m, &g, &[1, 3], false), Some(2), "beside the pad");
    }

    /// #944: a teleporter pad's plate is an edge to a deathmatch bot whose route doesn't take the pad (`plate_ahead`): a step onto it from beside it,
    /// and none along its side, on it or off it, nor 3 m over it. The pad its route takes next isn't one, and is again once the walk is past it.
    #[test]
    fn a_plate_off_a_bot_s_route_is_an_edge_to_it() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[]), point(2, 60.0, 0.0, &[3]), point(3, 70.0, 0.0, &[])]);
        let entry = g.add_pads(&[pad(&g, 0, 1, 1.15)])[0].entry;
        let mut m = Player::new(2);
        let ahead = |m: &Player, from: (f32, f32), to: (f32, f32), feet: f32| plate_ahead(m, &g, Vec2::from(from), Vec2::from(to), feet);
        assert!(ahead(&m, (-1.5, 0.0), (-1.1, 0.0), 0.0) && ahead(&m, (0.2, 1.4), (0.2, 1.2), -0.3), "onto it");
        for (from, to, what) in [((-1.3, 0.0), (-1.3, 0.4), "along it"), ((-1.0, 0.0), (-0.6, 0.0), "on it"), ((-1.0, 0.0), (-1.4, 0.0), "off it"), ((-3.0, 0.0), (-2.6, 0.0), "well off")] {
            assert!(!ahead(&m, from, to, 0.0), "{what}");
        }
        assert!(!ahead(&m, (-1.5, 0.0), (-1.1, 0.0), 3.0), "over it");
        let route = Route { entries: [entry, 1, 2].iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped: None };
        let mut other = g.clone();
        m.router.walker = Some(Walker::start(&mut other, &route, false, None));
        assert!(!ahead(&m, (-1.5, 0.0), (-1.1, 0.0), 0.0), "its route's");
        m.router.walker.as_mut().unwrap().index = 1;
        assert!(ahead(&m, (-1.5, 0.0), (-1.1, 0.0), 0.0), "its route is past it");
    }

    /// #944: a deathmatch bot walking straight at a place goes round the plate of a teleporter pad on its line (`round_plate`), by the side it can walk: on open ground the shorter
    /// one's corner first; on `walkway`, 3.5 m up, with the plate 1 m off its middle, the side with floor enough past the plate, though the other is
    /// shorter; and straight on, where `plate_ahead` stops it, with none on either side. Nor round the pad its route takes, nor with no pads.
    #[test]
    fn a_bot_walks_round_a_plate_on_its_line() {
        let up = |p: WorldPoint, y: f32| WorldPoint { at: p.at + Vec3::Y * (y + 0.5), ..p };
        // (the pad at (5, `z`) on a floor at `y`, and the bot from (1, `from`) to (9, `from`))
        let round = |a: &world::Arena, y: f32, z: f32, from: f32, takes: bool| {
            let mut g = Graph::new(&[up(point(1, 5.0, z, &[]), y), up(point(2, 60.0, 0.0, &[]), y)]);
            let entry = g.add_pads(&[pad(&g, 0, 1, 1.15)])[0].entry;
            let mut m = Player::new(2);
            m.position = Vec3::new(1.0, y - GROUND, from);
            if takes {
                let route = route_of(&g, &[entry, 1], None);
                m.router.walker = Some(Walker::start(&mut g, &route, false, None));
            }
            let to = Vec3::new(9.0, y - GROUND, from);
            let q = go_round(a, &mut m, &g, to);
            assert_eq!(m.router.avoid.feelers_off, if q == to { 0.0 } else { DOOR_FEELERS_OFF });
            (q != to).then_some((q.x, q.z))
        };
        let out = 1.15 + nav::PLATE_ROUND;
        let flat = world::Arena::flat(0.0);
        assert_eq!(round(&flat, 0.0, 0.0, 0.3, false), Some((5.0 - out, out)));
        assert_eq!(round(&flat, 0.0, 0.0, -0.3, false), Some((5.0 - out, -out)));
        assert_eq!(round(&flat, 0.0, 0.0, 0.3, true), None, "its route's");
        assert_eq!(round(&flat, 0.0, 6.0, 0.3, false), None, "off its line");
        let (deck, _) = walkway(2.0);
        assert_eq!(round(&deck, 3.5, 1.0, 1.3, false), Some((5.0 - out, 1.0 - out)), "the side with floor");
        assert_eq!(round(&flat, 0.0, 1.0, 1.3, false), Some((5.0 - out, 1.0 + out)), "the shorter one, on open ground");
        let (narrow, _) = walkway(1.0);
        assert_eq!(round(&narrow, 3.5, 0.0, 0.3, false), None, "no floor on either side");
        let mut m = Player::new(2);
        m.router.bot = true;
        assert_eq!(round_plate(&mut m, &line(), Vec3::X), Vec3::X, "no pads");
    }

    /// #944: a walk's feelers go off for DOOR_FEELERS_OFF as it sets out for a corner of a way round a pad's plate (`nav::Graph::corners`) and as it goes on from one,
    /// not at a point with no corner beside it.
    #[test]
    fn a_walk_round_a_plate_has_its_feelers_off() {
        // (five in a row between the test floor's pillars, none skipped)
        let mut g = Graph::new(&[1, 2, 3, 4, 5].map(|k| WorldPoint { state: nav::VALID | nav::NO_SKIP, ..point(k, 10.0 * (k - 1) as f32, 4.5, &[k + 1]) }));
        g.corners = vec![2];
        let route = route_of(&g, &[0, 1, 2, 3, 4], None);
        let mut m = Player::new(2);
        m.router.walker = Some(Walker::start(&mut g, &route, false, None));
        let mut off = vec![];
        for x in [0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0] {
            m.position = Vec3::new(x, 1.0, 4.5);
            m.router.avoid.feelers_off = 0.0;
            step(&mut m, &mut g, nav::ARRIVE, nav::ARRIVE);
            off.push(m.router.avoid.feelers_off);
        }
        assert_eq!(off, [0.0, 0.0, DOOR_FEELERS_OFF, 0.0, DOOR_FEELERS_OFF, 0.0, 0.0]);
    }

    /// #944: a deathmatch bot on the plate of its route's pad that doesn't warp it. At each turn of the wait its feelers go off for DOOR_FEELERS_OFF; after PAD_GIVE_UP s
    /// it gives the pad up, and its next AI update plans its route again without it, the 60 m way round; so does any other plan of its for PAD_SHUT s, and
    /// then the pad is the shorter way again. The entry's own state isn't left changed.
    #[test]
    fn a_bot_gives_up_a_pad_and_goes_another_way() {
        let mut g = Graph::new(&[point(1, -5.0, 0.0, &[10, 5]), point(10, 0.0, 0.0, &[1]), point(20, 60.0, 0.0, &[4]), point(4, 60.0, 10.0, &[]), point(5, -5.0, 60.0, &[4])]);
        let entry = g.add_pads(&[pad(&g, 1, 2, 1.15)])[0].entry;
        let mut m = Player::new(2);
        (m.router.bot, m.router.own.point, m.position) = (true, Some(0), Vec3::new(-0.3, 1.0, 0.0));
        let to = Dest::Point(3);
        plan(&mut m, &mut g, to, "test").unwrap();
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [0xA0, 20, 4]);
        let (mut turns, mut frames) = (0, 0);
        while m.router.replan.is_none() && frames < 200 {
            m.router.avoid.feelers_off = 0.0;
            step(&mut m, &mut g, nav::ARRIVE, nav::ARRIVE);
            turns += (m.router.avoid.feelers_off == DOOR_FEELERS_OFF) as i32;
            m.sim_time += 1.0 / 15.0;
            frames += 1;
        }
        let gave_up = frames as f32 / 15.0;
        assert!((nav::PAD_GIVE_UP - 0.1..nav::PAD_GIVE_UP + 0.3).contains(&gave_up), "after {gave_up} s");
        assert!(turns >= 3, "{turns} turns with its feelers off");
        assert!(m.router.shut.is_some_and(|(p, until)| p == entry && until > m.sim_time));
        ai_update(&mut m, &[], &mut g, 0.1);
        assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [5, 4], "by the way round");
        assert!(g.nodes[entry as usize].state & nav::AVOID == 0 && m.router.replan.is_none());
        let mut again = |m: &mut Player, after: f32| {
            m.sim_time += after;
            plan(m, &mut g, to, "test").unwrap();
            names(&g, m.router.walker.as_ref().unwrap())[0]
        };
        assert_eq!(again(&mut m, 5.0), 5, "within {PAD_SHUT} s");
        assert_eq!(again(&mut m, 5.0), 0xA0, "after them");
    }

    /// #915's count of stucks in a row stays with the point the bot was stuck at (`stuck`, brain+0x9c0 / +0x9c4) where its own point is picked
    /// again: on the ground beside `walkway`, its own point 1 up on it, it's given 4 on the ground, and the own point upkeep takes 1 back, the
    /// nearest; so the third stuck there puts it at 1, its own point left as it is, where a count that went with the pick would start again
    /// each time and never put it on.
    #[test]
    fn stucks_in_a_row_are_counted_at_the_point_stuck_at() {
        let (a, _) = walkway(1.0);
        let ground = WorldPoint { at: Vec3::new(2.0, 0.5, -3.6), ..point(4, 0.0, 0.0, &[1]) };
        let mut g = Graph::new(&[above(1, 0.0, 0.0, &[2, 4]), above(2, 5.0, 0.0, &[1, 3]), above(3, 10.0, 0.0, &[2]), ground]);
        let spot = Vec3::new(0.5, -GROUND, -2.6);
        let mut m = Player::new(2);
        m.position = spot;
        (m.router.bot, m.router.asked) = (true, 3);
        for (k, own) in [(0, 3), (1, 3), (2, 0)] {
            // (the upkeep's: 1 again; and its route's first entry, `keep_first`'s)
            m.router.own.point = Some(0);
            let entries = route_of(&g, &[0, 1, 2], None).entries;
            start(&mut m, &mut g, entries, "test");
            m.router.cap = NO_CAP;
            let count = |m: &Player| (m.router.stuck_at, m.router.stuck_count, m.position);
            let before = count(&m);
            assert!((0..40).any(|_| {
                stuck(Some(&a), &mut m, &mut g, FRAME);
                count(&m) != before
            }), "stuck {k}");
            assert_eq!(m.router.own.point, Some(own), "stuck {k}: its own point after it");
            if k < 2 {
                assert_eq!((m.router.stuck_at, m.router.stuck_count, m.position), (Some(0), k, spot), "stuck {k}");
            }
        }
        assert_eq!(m.position.xz(), Vec2::ZERO, "the third: put at 1");
        assert_eq!((m.router.stuck_at, m.router.stuck_count), (None, 0), "counted anew after that put (#970)");
    }

    /// #943: `keep_first` where an edge held the bot asks its body's way too: in `pocket`, at (3.2, 0), the ground on to 3 is walkable and
    /// the boxes in the turn hold its body, so the plan's drop of its own point 2 stands for the ground alone and is taken back for the body.
    #[test]
    fn a_bot_held_at_an_edge_gets_its_own_point_back_for_its_body_too() {
        let (a, g) = pocket();
        for (body, first) in [(false, vec![Some(2)]), (true, vec![Some(1), Some(2)])] {
            let mut route = route_of(&g, &[2], Some(1));
            let kept = keep_first(&a, &g, (Vec3::new(3.2, -GROUND, 0.0), GRACE), body, &mut route);
            assert_eq!((kept.is_some(), route.entries.iter().map(|e| e.point).collect::<Vec<_>>()), (body, first), "{kept:?}");
        }
    }

    /// #943: the frames in a row in which the stop at an edge took a deathmatch bot's own walk back whole are counted (`walk_held`,
    /// `Router::edge`); one that got it on, its legs still or a push's move starts them again.
    #[test]
    fn the_frames_held_at_an_edge_are_counted_in_a_row() {
        for dt in RATES {
            let mut g = line();
            let mut m = on_the_line(&mut g);
            let mut frame = |held: bool, v: f32, asked: i32| {
                (m.router.at_edge, m.router.asked) = (held, asked);
                pressed(&mut m, &g, dt, (12.0, 0.0), v);
                assert!(!m.router.at_edge, "this frame's");
                m.router.edge
            };
            for (what, held, v, asked) in [("got on", false, 4.5, 3), ("its legs still", true, 0.0, 3), ("a push", true, 4.5, 1)] {
                for k in 1..=5 {
                    assert!((frame(true, 4.5, 3) - k as f32 * dt).abs() < 1e-4);
                }
                assert_eq!(frame(held, v, asked), 0.0, "{what}");
            }
        }
    }

    /// #943: `leave_edge`, a deathmatch bot held at an edge on its route. On `walkway`'s first arm, at its side, the bend its current point:
    /// that way is walkable from there, so its feelers go off for DOOR_FEELERS_OFF and its route stays. On a way straight at 4 across the
    /// inner corner (a side step's route, which nothing tests) it's planned again from its own point, 2, round by the bend, and its feelers go
    /// off for that. Held there again, a way that still isn't walkable is planned no more, nor are its feelers off, till it has been
    /// NO_WAY_ROOM away; another side step's is planned again there too. A way to a bare position, a character's, is tested as a
    /// point's is.
    #[test]
    fn a_bot_held_at_an_edge_tests_its_way_again() {
        let (a, mut g) = walkway(1.0);
        let mut m = Player::new(2);
        m.router.own.point = Some(1);
        let on = |m: &Player, g: &Graph| (names(g, m.router.walker.as_ref().unwrap()), m.router.avoid.feelers_off);
        let held = |m: &mut Player, g: &mut Graph, (x, z): (f32, f32)| {
            m.position = Vec3::new(x, 3.5 - GROUND, z);
            (m.router.avoid.feelers_off, m.router.edge) = (0.0, EDGE_OUT);
            leave_edge(&a, m, g);
            assert_eq!(m.router.edge, 0.0, "counted anew");
        };
        let round = route_of(&g, &[2, 3], None).entries;
        start(&mut m, &mut g, round, "test");
        held(&mut m, &mut g, (8.5, 0.95));
        assert_eq!((on(&m, &g), m.router.edge_tried), ((vec![3, 4], DOOR_FEELERS_OFF), None), "along the arm");
        let across = route_of(&g, &[3], None).entries;
        start(&mut m, &mut g, across.clone(), "test");
        held(&mut m, &mut g, (6.0, 0.5));
        assert_eq!((on(&m, &g), m.router.edge_tried), ((vec![3, 4], DOOR_FEELERS_OFF), Some(Vec2::new(6.0, 0.5))), "planned again, round by the bend");
        m.router.walker.as_mut().unwrap().index = 1;
        held(&mut m, &mut g, (6.4, 0.5));
        assert_eq!((on(&m, &g), m.router.walker.as_ref().unwrap().index), ((vec![3, 4], 0.0), 1), "once at a spot");
        start(&mut m, &mut g, across, "test");
        held(&mut m, &mut g, (6.4, 0.5));
        assert_eq!(on(&m, &g), (vec![3, 4], DOOR_FEELERS_OFF), "a new side step's");
        (m.position.x, m.sim_time) = (6.4 + NO_WAY_ROOM + 0.1, 1.0);
        walk_held(&mut m, Some(&g), FRAME);
        assert_eq!(m.router.edge_tried, None, "away from it");
        // (a character by the bend on its own point: the one-entry route to where he stands)
        for (z, off) in [(0.9, DOOR_FEELERS_OFF), (4.0, 0.0)] {
            m.router.own.point = Some(2);
            plan(&mut m, &mut g, Dest::Character { at: Vec3::new(10.0, 3.5 - GROUND, z), point: Some(2) }, "test").unwrap();
            assert_eq!(m.router.walker.as_ref().and_then(|w| w.current()), None, "a bare position");
            held(&mut m, &mut g, (6.4, 0.5));
            assert_eq!(on(&m, &g), (vec![], off), "to (10, {z})");
        }
    }

    /// #944: a deathmatch bot's tests of its way to a corner of a way round a teleporter pad's plate go along its own floor (`floor_to`), over a crack 0.2 m wide that its ledge grace
    /// holds it up over: its walk is let go from the point before 1.5 m off, its route starts with the corner, its own point can be the corner, and held at an edge its way on
    /// is walkable. To any other point they go along the links' floor, into the crack: held to the point, its own point kept first, not one it can walk to, and planned again.
    #[test]
    fn a_bot_s_way_to_a_plate_s_corner_goes_over_a_crack() {
        let grid = bf_viewer::arena::GroundGrid { origin: Vec2::splat(-3.2), spacing: 0.1, cells: 64 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| if ((k % grid.side()) as f32 * 0.1 - 3.2).abs() < 0.15 { -4.0 } else { 0.0 }).collect();
        // (a level's: on a made map the links' test goes over it too, #720)
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0).as_level();
        let up = |p: WorldPoint| WorldPoint { at: p.at + Vec3::Y * 0.5, ..p };
        for corner in [true, false] {
            let mut g = Graph::new(&[up(point(1, -2.0, 0.0, &[2])), up(point(2, 2.0, 0.0, &[1]))]);
            if corner {
                g.corners = vec![1];
            }
            let me = Vec3::new(-0.5, -GROUND, 0.0);
            let route = route_of(&g, &[0, 1], None);
            let mut w = Walker::start(&mut g, &route, false, None);
            w.index = 1;
            let mut s = Step { walking: true, reached: Some((Some(0), nav::kind::WORLD)), radius: nav::ARRIVE, ..Step::default() };
            assert_eq!(hold_corner(&a, &mut w, &g, (me, GRACE), (9.0, None), &mut s).is_none(), corner, "let go from the point before");
            assert_eq!(keep_first(&a, &g, (me, GRACE), true, &mut route_of(&g, &[1], Some(0))).is_none(), corner, "its first entry");
            let mut m = Player::new(2);
            (m.position, m.ledge_grace, m.router.own.point) = (me, GRACE, Some(0));
            assert_eq!(walkable_point(&a, &m, &g, &[0], false), corner.then_some(1), "a point it can walk to");
            let entries = route_of(&g, &[1], None).entries;
            start(&mut m, &mut g, entries, "test");
            m.router.edge = EDGE_OUT;
            leave_edge(&a, &mut m, &mut g);
            assert_eq!(m.router.edge_tried.is_none(), corner, "held at an edge");
        }
    }

    /// #944: a deathmatch bot held at an edge on its way to its own point, which it can't walk to from there, has the nearest one it can walk to for its own before its
    /// route is planned again (`leave_edge`): on `walkway`'s second arm, 2 off its side and the bend, 3, along it. Its own point stays where the way to it is
    /// walkable, and where the point it can't walk to is another.
    #[test]
    fn a_bot_held_short_of_its_own_point_plans_from_another() {
        for ((x, z), to, own, tried) in [((9.5, 4.0), 1, 2, true), ((8.5, 0.95), 1, 1, false), ((9.5, 4.0), 0, 1, true)] {
            let (a, mut g) = walkway(1.0);
            let mut m = Player::new(2);
            m.router.own.point = Some(1);
            let entries = route_of(&g, &[to], None).entries;
            start(&mut m, &mut g, entries, "test");
            (m.position, m.router.edge) = (Vec3::new(x, 3.5 - GROUND, z), EDGE_OUT);
            leave_edge(&a, &mut m, &mut g);
            assert_eq!((m.router.own.point, m.router.edge_tried.is_some()), (Some(own), tried), "from ({x}, {z}) to {to}");
        }
    }

    /// #944: a deathmatch bot that is still where an edge held it doesn't catch its route up to its own point where it can't walk to that from there (`catch_up`): on `walkway`'s
    /// second arm, its route by the bend, 3, and its own point 2 again, across the inner corner. It does where no edge held it, or where the way to the point is walkable, and so does anyone
    /// but a deathmatch bot.
    #[test]
    fn a_bot_an_edge_held_doesn_t_catch_its_route_up_over_it() {
        let (a, mut g) = walkway(1.0);
        for ((x, z), held, bot, index) in [((9.5, 4.0), true, true, 0), ((9.5, 4.0), false, true, 1), ((8.5, 0.95), true, true, 1), ((9.5, 4.0), true, false, 1)] {
            let mut m = Player::new(2);
            let entries = route_of(&g, &[2, 1, 0], None).entries;
            start(&mut m, &mut g, entries, "test");
            m.position = Vec3::new(x, 3.5 - GROUND, z);
            m.router.own.point = Some(1);
            m.router.edge_tried = held.then_some(Vec2::new(x, z));
            m.router.walker.as_mut().unwrap().best = 9.0;
            catch_up(bot.then_some(&a), &mut m, &g);
            let w = m.router.walker.as_ref().unwrap();
            assert_eq!((w.index, w.best), (index, if index == 0 { 9.0 } else { f32::MAX }), "from ({x}, {z}), held: {held}, a bot: {bot}");
        }
    }

    /// #944: a deathmatch bot held at a teleporter pad's plate, right across `walkway` and so with no way round it, plans its route again (`leave_edge`), though
    /// the ground and the walls leave its way open; at one that what it walks to is on too. Not at the plate of the pad its route takes, nor with the plate 6 m
    /// off its way, nor on it itself.
    #[test]
    fn a_bot_held_at_a_plate_plans_its_way_again() {
        let (a, _) = walkway(1.0);
        for (what, x, to, z, takes, tried) in [("across its way", 3.4, 10.0, 0.0, false, true), ("its route's", 3.4, 10.0, 0.0, true, false), ("6 m off its way", 3.4, 10.0, 6.0, false, false),
                                               ("what it walks to on it", 3.4, 5.5, 0.0, false, true), ("both on it", 4.5, 5.5, 0.0, false, false)] {
            let mut g = Graph::new(&[above(1, 0.0, 0.0, &[2]), above(2, to, 0.0, &[1]), above(10, 5.0, z, &[]), above(20, 60.0, 0.0, &[])]);
            let entry = g.add_pads(&[pad(&g, 2, 3, 1.15)])[0].entry;
            let mut m = Player::new(2);
            (m.router.own.point, m.position, m.router.edge) = (Some(0), Vec3::new(x, 3.5 - GROUND, 0.0), EDGE_OUT);
            let way = if takes { vec![1, entry, 3] } else { vec![1] };
            let entries = route_of(&g, &way, None).entries;
            start(&mut m, &mut g, entries, "test");
            leave_edge(&a, &mut m, &mut g);
            assert_eq!(m.router.edge_tried.is_some(), tried, "the plate {what}");
        }
    }

    /// `f` with the arena `a` the level's, for the rules that ask for it themselves (`ground_of`).
    fn on_ground<R>(a: world::Arena, f: impl FnOnce() -> R) -> R {
        TEST_GROUND.with(|t| *t.borrow_mut() = Some(Arc::new(a)));
        let r = f();
        TEST_GROUND.with(|t| *t.borrow_mut() = None);
        r
    }

    /// #944: a point over a teleporter pad's plate isn't one a deathmatch bot can walk to (`over_plate`), though the ground there is flat and open. Its own point, the nearest, is
    /// picked again on its own side of the plate (`walkable_point`, `unreachable_own`), and the WALK_TRIES and more across it that are nearer than that one don't count as tried. They
    /// do as well as any where its route takes that pad next, and with no pad there.
    #[test]
    fn a_point_over_a_plate_isn_t_one_to_walk_to() {
        let up = |p: WorldPoint| WorldPoint { at: p.at + Vec3::Y * 0.5, ..p };
        let (a, across) = (world::Arena::flat(0.0), WALK_TRIES as u32 + 2);
        // (1 to 8 past the plate at (3, 0), 5 to 6.4 m off, 9 behind the bot, 9 m off, all in a ring; 10 and 20 the pads')
        let mut pts: Vec<WorldPoint> = (1..=across).map(|k| up(point(k, 4.8 + 0.2 * k as f32, 0.0, &[k + 1]))).collect();
        pts.extend([up(point(across + 1, -9.0, 0.0, &[1])), up(point(10, 3.0, 0.0, &[])), up(point(20, 60.0, 0.0, &[]))]);
        let (behind, at_pad, far) = (across, across + 1, across + 2);
        for (pads, takes, picks) in [(true, false, behind), (true, true, 0), (false, false, 0)] {
            let mut g = Graph::new(&pts);
            let mut m = Player::new(2);
            (m.position, m.router.own.point) = (Vec3::new(0.0, -GROUND, 0.0), Some(0));
            if pads {
                let entry = g.add_pads(&[pad(&g, at_pad, far, 1.15)])[0].entry;
                let route = route_of(&g, &if takes { vec![0, entry, far] } else { vec![0, 1] }, None);
                m.router.walker = Some(Walker::start(&mut g, &route, false, None));
            }
            let what = format!("a pad: {pads}, its route's: {takes}");
            assert_eq!(walkable_point(&a, &m, &g, &[], false), Some(picks), "{what}");
            assert_eq!(unreachable_own(&a, &mut m, &g, 0), (picks != 0).then_some((0, picks)), "{what}");
            assert_eq!(m.router.own.point, Some(picks), "{what}");
        }
    }

    /// The pad at (5, 0) on `walkway`'s first arm, its plate right across it, and a deathmatch bot on the arm between the plate and the bend, 3, its own point 1 past the
    /// plate. From 1 the way to 2, beside it, is a metre; from 3 it's by 4 and 5, 32 m. `own_side`: 3 and 4 are there; without, the pad's pair at 20, which links to
    /// 2, is the one way there from the bot's side. `y`: the floor's height.
    fn behind_a_plate(y: f32, own_side: bool) -> (Graph, Player, u32) {
        let up = |p: WorldPoint| WorldPoint { at: p.at + Vec3::Y * (y + 0.5), ..p };
        let mut pts = vec![point(1, 1.0, 0.0, &[2]), point(2, 0.0, 0.0, &[1, 5]), point(10, 5.0, 0.0, &[]), point(20, 60.0, 0.0, &[2])];
        if own_side {
            pts.extend([point(3, 10.0, 0.0, &[4]), point(4, 10.0, 10.0, &[3, 5]), point(5, 0.0, 10.0, &[4, 2])]);
        }
        let mut g = Graph::new(&pts.into_iter().map(up).collect::<Vec<_>>());
        let entry = g.add_pads(&[pad(&g, 2, 3, 1.15)])[0].entry;
        let mut m = Player::new(2);
        (m.router.bot, m.router.own.point, m.position) = (true, Some(0), Vec3::new(7.5, y - GROUND, 0.0));
        (g, m, entry)
    }

    /// #944: a deathmatch bot whose way to its route's first entry a teleporter pad's plate bars (`barred`) has the route planned from its own side of it (`plan_afoot`), round by the
    /// far points, its feelers off, though the walk it was on took that pad; and so a link walk's route (`start`), to its last point. On open ground, where it gets round the plate,
    /// the route stays as it was found, as it does for anyone but a deathmatch bot. Within a budget that only the way over the plate is in there's none: its own point and its walk
    /// stay as they were. No route that takes the pad next is barred by its plate, nor one that starts on the bot's side.
    #[test]
    fn a_route_barred_by_a_plate_starts_on_the_bot_s_own_side() {
        let on = |m: &Player, g: &Graph| (names(g, m.router.walker.as_ref().unwrap()), m.router.own.point, m.router.avoid.feelers_off);
        // (a walk over the plate to 1, then by the pad)
        let by_the_pad = |m: &mut Player, g: &mut Graph, entry: u32| {
            let route = route_of(g, &[0, entry, 3], None);
            m.router.walker = Some(Walker::start(g, &route, false, None));
        };
        let (g, m, entry) = behind_a_plate(3.5, true);
        let bars = |by: &[u32]| barred(&walkway(1.0).0, &g, (m.position, GRACE), &route_of(&g, by, None).entries).is_some();
        assert!(bars(&[0, 1]) && bars(&[0]) && !bars(&[0, entry, 3]) && !bars(&[entry, 3]) && !bars(&[4, 5, 6]) && !bars(&[]));
        for (what, y, bot, far) in [("on the deck", 3.5, true, true), ("on open ground", 0.0, true, false), ("not a bot", 3.5, false, false)] {
            let want = if far { (vec![3, 4, 5, 2], Some(4), DOOR_FEELERS_OFF) } else { (vec![1, 2], Some(0), 0.0) };
            on_ground(if y > 0.0 { walkway(1.0).0 } else { world::Arena::flat(0.0) }, || {
                let (mut g, mut m, entry) = behind_a_plate(y, true);
                m.router.bot = bot;
                by_the_pad(&mut m, &mut g, entry);
                plan(&mut m, &mut g, Dest::Point(1), "test").unwrap();
                assert_eq!(on(&m, &g), want, "{what}: planned");
                let (mut g, mut m, _) = behind_a_plate(y, true);
                m.router.bot = bot;
                let entries = route_of(&g, &[0, 1], None).entries;
                start(&mut m, &mut g, entries, "test");
                assert_eq!(on(&m, &g), want, "{what}: a link walk's");
            });
        }
        on_ground(walkway(1.0).0, || {
            for (within, found) in [(9.0, false), (20.0, true)] {
                let (mut g, mut m, entry) = behind_a_plate(3.5, true);
                by_the_pad(&mut m, &mut g, entry);
                assert!(g.search(nav::Start::Temp { at: m.position, link: 0 }, 1, Some(within)).is_some(), "over the plate");
                assert_eq!(plan_within(&mut m, &mut g, Dest::Point(1), "test", Some(within)).is_ok(), found, "within {within} m");
                let want = if found { (vec![3, 4, 5, 2], Some(4)) } else { (vec![1, 0xA0, 20], Some(0)) };
                assert_eq!((names(&g, m.router.walker.as_ref().unwrap()), m.router.own.point), want, "within {within} m");
            }
        });
    }

    /// #944: a deathmatch bot behind a teleporter pad's plate with no way round it and no point to walk to on its own side goes by the pad's warp (`plan_afoot`): its route starts
    /// at the pad's entry, though the corridor from there to the far pad's point is clear, so the plate is its route's to step on (`plate_ahead`); its own point stays. Not
    /// by a pad it gave up waiting at a moment ago (`search`), nor where its body can't get onto the plate.
    #[test]
    fn a_bot_with_no_way_out_but_a_plate_takes_its_pad() {
        let onto = |m: &Player, g: &Graph| !plate_ahead(m, g, Vec2::new(6.3, 0.0), Vec2::new(6.1, 0.0), 3.5);
        on_ground(walkway(1.0).0, || {
            let (mut g, mut m, _) = behind_a_plate(3.5, false);
            assert!(!onto(&m, &g), "with no route");
            plan(&mut m, &mut g, Dest::Point(1), "test").unwrap();
            assert_eq!((names(&g, m.router.walker.as_ref().unwrap()), m.router.own.point), (vec![0xA0, 20, 2], Some(0)));
            assert!(onto(&m, &g) && m.router.avoid.feelers_off == DOOR_FEELERS_OFF);
            let (mut g, mut m, entry) = behind_a_plate(3.5, false);
            m.router.shut = Some((entry, m.sim_time + 1.0));
            plan(&mut m, &mut g, Dest::Point(1), "test").unwrap();
            assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [1, 2], "the pad given up");
        });
        // (a wall across the arm between the bot and the plate, its face toward the bot)
        let (p, q) = (Vec3::new(6.8, 3.5, -1.5), Vec3::new(6.8, 3.5, 1.5));
        let wall = [([p, p + Vec3::Y * 2.5, q + Vec3::Y * 2.5], 0u8), ([p, q + Vec3::Y * 2.5, q], 0u8)];
        on_ground(walkway(1.0).0.with_piece(&wall, Mat4::IDENTITY).0, || {
            let (mut g, mut m, _) = behind_a_plate(3.5, false);
            plan(&mut m, &mut g, Dest::Point(1), "test").unwrap();
            assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), [1, 2], "a wall before the plate");
        });
    }

    /// #944: a deathmatch bot held beside a teleporter pad's plate, a wall between it and its own point, 3, where its route goes, goes by the pad when it's planned again there
    /// (`plan_within`, `way_by_pad`): it can walk to no other, and its body gets onto the plate. So it does on its way straight to a character past the wall whose own point is 3 too,
    /// and where a second wall stands on the plate, which keeps it from the middle alone (`gets_onto`). Not where nothing held it, nor farther than PLATE_NEAR from the plate, nor with
    /// that second wall before the plate, nor by a pad it gave up; and with a point on this side of the wall it's that one.
    #[test]
    fn a_bot_a_wall_holds_beside_a_plate_takes_its_pad() {
        // (across `walkway`'s first arm at `x`, its face toward the bend or away from it)
        let across = |x: f32, back: bool| {
            let (p, q) = (Vec3::new(x, 3.5, if back { 1.5 } else { -1.5 }), Vec3::new(x, 3.5, if back { -1.5 } else { 1.5 }));
            [([p, p + Vec3::Y * 2.5, q + Vec3::Y * 2.5], 0u8), ([p, q + Vec3::Y * 2.5, q], 0u8)]
        };
        for (what, x, held, near, other, shut, want) in [
            ("held", 7.5, true, None, false, false, vec![0xA0, 20, 2, 6, 5, 4, 3]),
            ("not held", 7.5, false, None, false, false, vec![3]),
            ("2.55 m off the plate", 8.7, true, None, false, false, vec![3]),
            ("a wall on the plate", 7.5, true, Some(5.6), false, false, vec![0xA0, 20, 2, 6, 5, 4, 3]),
            ("a wall before the plate", 7.5, true, Some(5.9), false, false, vec![3]),
            ("the pad given up", 7.5, true, None, false, true, vec![3]),
            ("a point on this side", 7.5, true, None, true, false, vec![7, 3]),
        ] {
            let mut a = walkway(1.0).0.with_piece(&across(9.2, true), Mat4::IDENTITY).0;
            if let Some(near) = near {
                a = a.with_piece(&across(near, false), Mat4::IDENTITY).0;
            }
            on_ground(a, || {
                let mut pts = vec![above(2, 0.0, 0.0, &[6]), above(3, 9.8, 0.0, &[4]), above(4, 10.5, 0.5, &[3, 5]), above(5, 10.0, 10.0, &[4, 6]), above(6, 0.0, 10.0, &[5, 2]),
                                   above(10, 5.0, 0.0, &[]), above(20, 60.0, 0.0, &[2])];
                if other {
                    pts.push(above(7, 8.3, 0.0, &[3]));
                    pts[1].links.push(7);
                }
                let mut g = Graph::new(&pts);
                let entry = g.add_pads(&[pad(&g, 5, 6, 1.15)])[0].entry;
                let mut m = Player::new(2);
                (m.router.bot, m.router.own.point, m.position) = (true, Some(1), Vec3::new(x, 3.5 - GROUND, 0.0));
                m.router.edge_tried = held.then_some(Vec2::new(x, 0.0));
                m.router.shut = shut.then_some((entry, m.sim_time + 1.0));
                plan(&mut m, &mut g, Dest::Point(1), "test").unwrap();
                assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), want, "{what}");
                let there = Dest::Character { at: Vec3::new(10.0, 3.5 - GROUND, 0.0), point: Some(1) };
                plan(&mut m, &mut g, there, "test").unwrap();
                // (straight to where it stands, a bare place, where it's let be)
                assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), if want == [3] { vec![] } else { want }, "{what}, to a character");
            });
        }
    }

    /// #944: `leave_plate`, a deathmatch bot whose walk has held it at one spot beside a teleporter pad's plate. PLATE_OUT s on, its route, over the plate, is planned again from its
    /// own side; at twice that it goes by the pad, whoever it's after still its destination, and then, its walk at the pad's entry, no more is done. A route that has been planned
    /// again there already is left the first time. By a pad it gave up waiting at it doesn't go. Nothing before, nor away from the plate, nor with no route. Where a wall keeps its
    /// body from the plate's middle it goes by the pad if it's on the plate before that, and else not, however near the plate it stands.
    #[test]
    fn a_bot_held_beside_a_plate_is_sent_on_by_the_time_it_has_been_there() {
        let (over, side, by_pad) = (vec![1, 2], vec![3, 4, 5, 2], vec![0xA0, 20, 2]);
        let set = |held: f32, x: f32, way: &[u32]| {
            let (mut g, mut m, _) = behind_a_plate(3.5, true);
            let route = route_of(&g, way, None);
            (m.position.x, m.router.dest) = (x, Some(Dest::Character { at: g.nodes[1].at, point: Some(1) }));
            m.router.walker = Some(Walker::start(&mut g, &route, false, None));
            m.router.holds = [Some(Hold { at: m.position.xz(), held, last: m.sim_time, tries: 0 }), None];
            (g, m)
        };
        let (going, slow) = (Some((Vec2::ZERO, Vec2::X * HELD_SPEED)), Some((Vec2::ZERO, Vec2::X * (HELD_SPEED - 0.1))));
        on_ground(walkway(1.0).0, || {
            let a = walkway(1.0).0;
            let did = |g: &Graph, m: &Player| (names(g, m.router.walker.as_ref().unwrap()), m.router.holds[0].unwrap().tries);
            let (mut g, mut m) = set(PLATE_OUT - FRAME, 7.5, &[0, 1]);
            leave_plate(&a, &mut m, &mut g);
            assert_eq!(did(&g, &m), (over.clone(), 0), "before");
            (m.router.holds[0].as_mut().unwrap().held, m.router.stood) = (PLATE_OUT, going);
            leave_plate(&a, &mut m, &mut g);
            assert_eq!((did(&g, &m), m.router.edge_tried, m.router.avoid.feelers_off), ((side.clone(), 1), Some(Vec2::new(7.5, 0.0)), DOOR_FEELERS_OFF), "the first time, whatever its speed");
            m.router.stood = slow;
            m.router.holds[0].as_mut().unwrap().held = 2.0 * PLATE_OUT - FRAME;
            leave_plate(&a, &mut m, &mut g);
            assert_eq!(did(&g, &m), (side.clone(), 1), "between");
            (m.router.holds[0].as_mut().unwrap().held, m.router.avoid.feelers_off) = (2.0 * PLATE_OUT, 0.0);
            leave_plate(&a, &mut m, &mut g);
            assert_eq!(did(&g, &m), (by_pad.clone(), 2), "the second time");
            assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(1), .. })) && m.router.avoid.feelers_off == DOOR_FEELERS_OFF);
            m.router.holds[0].as_mut().unwrap().held = HELD_OUT;
            leave_plate(&a, &mut m, &mut g);
            assert_eq!(did(&g, &m), (by_pad.clone(), 2), "at the pad's entry");
            let (mut g, mut m) = set(PLATE_OUT, 7.5, &[0, 1]);
            m.router.edge_tried = Some(Vec2::new(7.5, 0.0));
            leave_plate(&a, &mut m, &mut g);
            assert_eq!(did(&g, &m), (over.clone(), 1), "planned again there already");
            let (mut g, mut m) = set(HELD_OUT, 8.7, &[0, 1]);
            leave_plate(&a, &mut m, &mut g);
            assert_eq!((did(&g, &m), m.router.edge_tried), ((over.clone(), 0), None), "2.55 m off the plate");
            let (mut g, mut m) = set(HELD_OUT, 7.5, &[0, 1]);
            m.router.shut = Some((g.pads[0].entry, m.sim_time + 1.0));
            for _ in 0..2 {
                leave_plate(&a, &mut m, &mut g);
            }
            assert_eq!(did(&g, &m), (side.clone(), 2), "the pad given up");
            let (mut g, mut m) = set(HELD_OUT, 7.5, &[0, 1]);
            m.router.walker = None;
            leave_plate(&a, &mut m, &mut g);
            assert!(m.router.walker.is_none() && m.router.holds[0].unwrap().tries == 0, "no route");
        });
        // (by the second time it may be getting away: its body came on in the last frame, or its move still turns to the way it's steered, for PLATE_TURN at the most)
        let late = PLATE_OUT + PLATE_TURN;
        for (held, stood, steered, goes) in [(2.0 * PLATE_OUT, going, Vec2::X, false), (HELD_OUT, going, Vec2::X, false), (2.0 * PLATE_OUT, slow, Vec2::X, true),
                                             (2.0 * PLATE_OUT, slow, Vec2::Y, false), (late - FRAME, slow, -Vec2::X, false), (late, slow, -Vec2::X, true),
                                             (2.0 * PLATE_OUT, slow, Vec2::new(0.8, 0.6), true), (2.0 * PLATE_OUT, slow, Vec2::new(0.6, 0.8), false)] {
            on_ground(walkway(1.0).0, || {
                let (mut g, mut m) = set(held, 7.5, &[0, 1]);
                m.router.holds[0].as_mut().unwrap().tries = 1;
                (m.router.stood, m.router.avoid.dir_was, m.router.avoid.moved_was) = (stood, steered, Vec2::X * 0.5);
                leave_plate(&walkway(1.0).0, &mut m, &mut g);
                assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), if goes { by_pad.clone() } else { over.clone() }, "{held} s, {stood:?}, steered {steered}");
            });
        }
        // (a wall across the arm, its face toward the bot: 5.6 m along, its body comes 0.15 m onto the plate before it's held; 5.9 m along, it stays 0.15 m off it)
        for (wall, x, goes) in [(5.6, 7.5, true), (5.6, 6.3, true), (5.9, 7.5, false), (5.9, 6.3, false)] {
            let (p, q) = (Vec3::new(wall, 3.5, -1.5), Vec3::new(wall, 3.5, 1.5));
            let a = walkway(1.0).0.with_piece(&[([p, p + Vec3::Y * 2.5, q + Vec3::Y * 2.5], 0u8), ([p, q + Vec3::Y * 2.5, q], 0u8)], Mat4::IDENTITY).0;
            let (mut g, mut m) = set(2.0 * PLATE_OUT, x, &[0, 1]);
            m.router.holds[0].as_mut().unwrap().tries = 1;
            leave_plate(&a, &mut m, &mut g);
            assert_eq!(names(&g, m.router.walker.as_ref().unwrap()), if goes { by_pad.clone() } else { over.clone() }, "a wall at {wall}, from {x}");
        }
    }

    /// #944: a deathmatch bot's own point goes back first (`keep_first`) where the line on to the next runs right beside a teleporter pad's plate, 7 cm off it, with no way round:
    /// along `walkway`'s first arm, the plate over the rest of it. The plan's drop leaves it out (`nav::Graph::crosses_plate`), and the stop would hold the bot there. Not with no
    /// pad there, nor where the route takes it next.
    #[test]
    fn a_bot_s_own_point_goes_back_first_beside_a_plate() {
        let (a, _) = walkway(1.0);
        let me = Vec3::new(2.0, 3.5 - GROUND, -0.92);
        for (pads, takes) in [(true, false), (true, true), (false, false)] {
            let mut g = Graph::new(&[above(1, 1.0, -0.92, &[2]), above(2, 9.0, -0.92, &[1]), above(10, 5.0, 0.3, &[]), above(20, 60.0, 0.0, &[])]);
            let entry = if pads { g.add_pads(&[pad(&g, 2, 3, 1.15)])[0].entry } else { 0 };
            assert!(!g.crosses_plate(me, g.nodes[1].at, &[]), "the drop's test");
            let mut route = route_of(&g, &if takes { vec![1, entry, 3] } else { vec![1] }, Some(0));
            let kept = keep_first(&a, &g, (me, GRACE), false, &mut route);
            let first = route.entries[0].point;
            assert_eq!((kept.as_deref(), first), if pads && !takes { (Some(PLATE_ON_WAY), Some(0)) } else { (None, Some(1)) }, "a pad: {pads}, its route's: {takes}");
        }
    }

    /// #944: a deathmatch bot's walk doesn't catch up to its own point over a teleporter pad's plate (`catch_up`), on open ground and with no edge having held it: its route by 3, and
    /// its own point 1, the next on it, past the plate. It does where its route takes that pad after 1, and with no pad there.
    #[test]
    fn a_bot_doesn_t_catch_its_route_up_over_a_plate() {
        let a = world::Arena::flat(0.0);
        for (pads, takes, index) in [(true, false, 0), (true, true, 1), (false, false, 1)] {
            let (mut g, mut m, entry) = behind_a_plate(0.0, true);
            let route = route_of(&g, &if takes { vec![4, 0, entry, 3] } else { vec![4, 0, 1] }, None);
            m.router.walker = Some(Walker::start(&mut g, &route, false, None));
            if !pads {
                g.pads.clear();
            }
            catch_up(Some(&a), &mut m, &g);
            assert_eq!(m.router.walker.as_ref().unwrap().index, index, "a pad: {pads}, its route's: {takes}");
        }
    }

    /// #942: a deathmatch bot with nowhere to walk to (`nowhere_to_walk`) is put at its own point after STRANDED_OUT s (`relevel`): on the ground
    /// between `walkway`'s arms, every point on its top, 3.5 m up. With a ramp up to one of them it's left to walk, though its own point is off
    /// its level all the while; with a point on the ground it's given that (#915); on a slide or in the air it goes where that takes it. What
    /// `walk_held` had counted of it down there, and passed over, is over with the put.
    #[test]
    fn a_bot_with_nowhere_to_walk_is_put_at_its_own_point() {
        let (a, _) = walkway(1.0);
        let up = || vec![above(1, 0.0, 0.0, &[2]), above(2, 5.0, 0.0, &[1, 3]), above(3, 10.0, 0.0, &[2])];
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let ramp = [([v(7.0, 0.0, 8.0), v(7.0, 3.5, 1.0), v(3.0, 3.5, 1.0)], 0u8), ([v(7.0, 0.0, 8.0), v(3.0, 3.5, 1.0), v(3.0, 0.0, 8.0)], 0u8)];
        let ground = WorldPoint { at: Vec3::new(8.0, 0.5, 8.0), ..point(4, 0.0, 0.0, &[3]) };
        let mut linked = up();
        linked[2].links.push(4);
        linked.push(ground);
        type Set = fn(&mut Player);
        let (stands, slides, falls): (Set, Set, Set) = (|_| (), |m| m.slide_active = true, |m| m.action = Action::JumpFall);
        let spot = Vec3::new(5.0, -GROUND, 9.0);
        for (what, a, points, set, does) in [("between the arms", walkway(1.0).0, up(), stands, Some(Relevel::Put(1))),
                                             ("by the ramp", a.with_piece(&ramp, Mat4::IDENTITY).0, up(), stands, None),
                                             ("by a point on the ground", walkway(1.0).0, linked, stands, Some(Relevel::Picked(1, 3))),
                                             ("on a slide", walkway(1.0).0, up(), slides, None), ("in the air", walkway(1.0).0, up(), falls, None)] {
            let g = Graph::new(&points);
            let mut m = Player::new(2);
            (m.position, m.router.own.point) = (spot, Some(1));
            m.router.holds = [Some(Hold { at: spot.xz(), held: HELD_OUT - FRAME, last: m.sim_time, tries: 0 }), None];
            m.router.passed = Some(Passed { from: spot.xz(), spent: FRAME, last: m.sim_time, held: HELD_OUT });
            set(&mut m);
            let done = (1..=90).find_map(|k| relevel(Some(&a), &mut m, &g, FRAME).map(|r| (k as f32 * FRAME, r)));
            assert_eq!(done.map(|d| d.1), does, "{what}");
            if let Some((t, Relevel::Put(p))) = done {
                assert!((STRANDED_OUT..STRANDED_OUT + 0.3).contains(&t), "after {t} s");
                assert!(m.router.holds == [None; 2] && m.router.passed.is_none(), "still counted: {:?} {:?}", m.router.holds, m.router.passed);
                assert_eq!((m.position.xz(), m.router.own.point), (g.nodes[p as usize].at.xz(), Some(p)));
            } else {
                assert_eq!(m.position, spot, "{what}: left where it is");
            }
        }
    }

    /// #942: the time a bot has nowhere to walk to is counted over a fall's or a climb's few moments on its own point's level, which come off
    /// it (`Router::stranded`). A bot whose own point has no routes is put at the nearest that has.
    #[test]
    fn a_stranded_bot_s_time_goes_on_past_a_moment_on_its_level() {
        let (a, _) = walkway(1.0);
        let g = Graph::new(&[above(1, 0.0, 0.0, &[2]), above(2, 5.0, 0.0, &[1, 3]), above(3, 10.0, 0.0, &[2]), above(4, 10.0, 9.0, &[])]);
        let mut m = Player::new(2);
        m.router.own.point = Some(0);
        let until = |m: &mut Player, at: Vec3, s: f32| {
            m.position = at;
            (1..=(s / FRAME).round() as i32).find_map(|k| relevel(Some(&a), m, &g, FRAME).map(|r| (k as f32 * FRAME, r)))
        };
        let (under, on) = (Vec3::new(5.0, -GROUND, 9.0), Vec3::new(5.0, 3.5 - GROUND, 0.0));
        assert_eq!(until(&mut m, under, 2.4), None);
        assert_eq!(until(&mut m, on, 1.0), None);
        let (t, done) = until(&mut m, under, 5.0).expect("put");
        assert!(done == Relevel::Put(0) && (1.9..2.4).contains(&t), "{done:?} after {t} s: two looks more, not one, nor three");
        m.router.own.point = Some(3);
        assert_eq!(until(&mut m, under, 5.0).map(|d| d.1), Some(Relevel::Put(1)), "the nearest with a route");
    }
}
