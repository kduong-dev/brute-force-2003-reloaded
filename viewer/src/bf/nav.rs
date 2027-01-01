//! AI navigation over a level's world points (#334, the first slice of #242;
//! viewer/docs/nav/README.md): the graph the AI's routes run on, the route search, a character's
//! own world point (where its routes start), the route's first-entry drop and the walk along a
//! route, as default.xbe's AI does them. Every function cited is in viewer/docs/code-map/ai.md
//! ("AI"); the reading is todo/242-ai-routes/leads.md, with the corrections
//! nav/corrections-to-todo-242.md lists. Nothing here moves a character: a walk gives the point to
//! steer for and the caller steers (bf_play's play_nav.rs runs the waypoint triggers' valid bits,
//! BF_ROUTE_LOG and the BF_TEST_ROUTE walk; bf_level's BF_ROUTE prints a route).
//!
//!  - **The graph** (`Graph`): one node per world point of every kind (`Level::points`, the
//!    world's one list at world+0x110), its links (h_e3439383) one way each, as the data lists
//!    them (FUN_0020d220 adds no reverse), and the run-time flags of its +0x28 (`VALID`, `AVOID`
//!    ...). A waypoint trigger's `set-valid` sets or clears a point's `VALID` (FUN_00202ba0,
//!    `Graph::waypoint`); links never change once a map plays (a deathmatch arena's patch changes
//!    them as it starts, below).
//!  - **The search** (`Graph::search`, FUN_00059000): A* forward from the start along each
//!    point's own links. A binary heap on f; g grows by twice the link's 3D length, truncated to
//!    whole numbers at each step (the game keeps g through `cvttss2si`); h is the 3D distance to
//!    the goal; a neighbour must be `VALID` and not `AVOID`; a closed node is opened again on a
//!    lower g; no node cap; an optional radius round the start (GOAL_ATTACK's approach budget).
//!  - **A route** (`Graph::plan`, FUN_000416a0 -> FUN_0005a440): from a temporary start at the
//!    character's position linked to its own world point, to the destination's point; the path's
//!    first node (the temporary) is dropped, then its first entry too when the 0.8 m corridor
//!    from the character to the second is clear (FUN_00041320 -> FUN_000410a0).
//!  - **The own point** (`OwnPoint`, FUN_0014f860): kept fresh every frame: the nearest of its
//!    point and the valid points one or two links on, a deeper search every 0.25 s when that
//!    changes or the height is off, and beyond 20 m the nearest valid point of all
//!    (FUN_0014f7a0 -> FUN_000ab260).
//!  - **The walk** (`Walker`, FUN_00025730 / FUN_00026d80): the current entry is the target,
//!    reached within the caller's radius across (2 m), less at a corner whose next leg isn't
//!    clear (0.6), the point's own h_e6564e8a when it has one, at most 1 m inside a prism; at a
//!    plain point, the one after is taken at once when the corridor to it is clear. The AI
//!    update's catch-up to the own point (FUN_00041ff0) is `Walker::resync`.
//!  - **A position beside a point** (`Dest::Beside`, #335): FUN_00059d40's temporary goal, linked
//!    both ways to the point and its neighbours, the route ending at the position.
//!  - **The flood** (`Graph::flood`, FUN_000594a0, #335): a link further each pass from a point,
//!    the first point a filter takes and the way to it (the follow's point near the leader, the
//!    way round a friend in the way).
//!  - **The link walk** (`Graph::away`, FUN_0004bbd0 / FUN_0004bb70 / FUN_0004ba00, #383): a route
//!    of the first link at each step that lies within a cone of a direction from where it
//!    started, until the legs add to over a length: the 7 m away from a target that ATTACK_FALLBACK
//!    and MOVE_BACK walk, the 3 m MOVE_LATERAL's strafe.
//!  - **The deathmatch arenas' patch** (`Graph::prune`, `Graph::patch`, #850, Reloaded's own): the
//!    game's AI never walks an mp map's points (there is none in a deathmatch), some of their links
//!    can't be walked, and they leave start points and pieces off the big component. At the map's
//!    start the data's links the caller's test refuses (bf_play's play_nav.rs, on the level's
//!    collision) are left out of the graph, and the points off the big component are linked into it,
//!    each way where the test says a character can walk it, after FUN_00059f70's rule for a
//!    temporary point (the nearest first, up to 6, 25 degrees apart); the pieces that can't reach it
//!    are joined to each other by the same rule. The caller can add points of its own first
//!    (`Graph::push`: Reloaded's walk points on mp2's ramp and mp7's west floor).
//!  - **The teleporter pads** (`Pad`, `Graph::add_pads`, #858, Reloaded's own): on an arena the
//!    caller gives the pads its level's triggers make (a plate whose relay binds who steps on it to
//!    a warp-trigger), after the prune and the patch, which join the pieces on foot alone. A pad's
//!    point is reached only by its pair's warp and its links out are the walk off the plate; every
//!    link into it goes to the pad's entry instead, a node at its place whose one link is the
//!    warp's. A route over a pad goes onto the entry and on from where the warp puts the character
//!    (`Walker::step` takes the entry as reached once it stands there); a character's own point is
//!    never a pad's entry or point (`Graph::pad_node`), nor is a link walk's step an entry.
//!  - **A walk grid** (`walk_grid`, #851, Reloaded's own): where a level's data has no walk graph
//!    (mp4, whose points are start, cover and direction points), a graph made from the ground: points
//!    on a square grid flooded from the start points, each linked to the eight round it where the
//!    caller's test passes, its landings and tests on a few threads with the one-thread flood's
//!    result; the caller puts its points in (`Graph::push`) before the patch links the level's in.
//!
//! The corridor ray (FUN_0004ce30) is the caller's (`Clear`): the world's ray against the
//! terrain, placed geometry and the blockers, which passes through liquids (object type 22,
//! OT_WATERLAVAFLOW, is in its skip mask 0x435a1018). Nothing in the route code sees lava: the
//! graph's layout keeps the routes off it.
//!
//! A map made with the map editor has no world points: its graph is made from its collision
//! (#720, bf/walk_field.rs; viewer/docs/nav/made-maps.md), and keeps the ground it was made from
//! (`Graph::made`). Where the rules above look for the nearest point in a straight line, which on
//! such a map can be on the floor over a character or behind a wall, a made graph has it by the
//! ground under the place: a character's own point (`OwnPoint::update`), the point near a place
//! (`Graph::nearest_valid_where`, `visible_near_where`), the straight way at a route's ends
//! (`Graph::plan`) and the way on past a point (`Graph::way_open`, for the walk's corridor); and its
//! search looks at less of it (`search_to`'s h doubled). No graph of the game's levels is one, and
//! theirs go as before.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::math::{Mat4, Vec2, Vec3, Vec3Swizzles};

use super::hash::h;
use super::walk_field::Made;
use super::level::{CoverPoint, WorldPoint};
use super::triggers::{act, sig, Trigger};

/// +0x28 bit 0: claimed, a point the follow's state 4 picked near the leader (FUN_000225d0); a
/// waypoint trigger's h_06d92de9 sets it (none in the data does).
pub const CLAIMED: u32 = 1 << 0;
/// +0x28 bit 1: some route's destination (FUN_00025730 sets it on a started route's last point,
/// FUN_00026d80 and FUN_0004e8f0 clear it).
pub const DESTINATION: u32 = 1 << 1;
/// +0x28 bit 2: valid, a point the search may expand (FUN_00059000), the own point's walks may
/// step onto (FUN_0004bf30) and FUN_000ab260 may pick; every point starts with it (FUN_00059b60)
/// and the waypoint triggers' set-valid switch it (FUN_00202ba0).
pub const VALID: u32 = WorldPoint::VALID;
/// +0x28 bit 3: avoid, never expanded (FUN_00059000); FUN_00041870 sets it round a squadmate in
/// the way (#335's), FUN_0004e8f0 clears it on a reset route's points.
pub const AVOID: u32 = 1 << 3;
/// +0x28 bit 4: a non-empty h_ed6a7490 (`WorldPoint::NO_SKIP`): the walk's look-ahead skip is
/// never taken from or to such a point (FUN_00026d80).
pub const NO_SKIP: u32 = WorldPoint::NO_SKIP;

/// The kinds of world point, each point's vtable +0x3c: what the route code tells apart. Read
/// from the world point factory FUN_000ee070, which makes each element type with its own
/// constructor, and each constructor's vtable's +0x3c (`mov eax, n; ret`; the plain point's
/// vtable 0x3a3f30 has 0x2bf0a0, `xor eax, eax`). The element names are the data's.
pub mod kind {
    /// `<world-point>` (type h_f95afb93, FUN_00059b60): the plain navigation point.
    pub const WORLD: u8 = 0;
    /// `<start-point>` (h_1bafdc0d, FUN_000ec910).
    pub const START: u8 = 1;
    /// `<hide-point>` (h_1038c10e, FUN_000ebf10).
    pub const HIDE: u8 = 2;
    /// `<sniper-point>` (h_1fc9ee4d, FUN_000ebe90).
    pub const SNIPER: u8 = 5;
    /// `<door-point>` (h_1ff1d816, FUN_000eb730): the walk hands it to FUN_00026820; no corner
    /// rule and no first-entry drop at one.
    pub const DOOR: u8 = 6;
    /// `<alert-point>` (h_0282a91f): where GOAL_ALERT runs to (its start's flood, the kind filter
    /// 0x3a400c with kind 9 at 0x2bdcc; play_alert.rs, #389). e23 has 9, e16 8, e01 and m09_b one each,
    /// the tutorial and e34 none.
    pub const ALERT: u8 = 9;
    /// `<cover-point>` (h_126f47a3, FUN_000ec070): set-valid writes its +0x64 bit 5, not +0x28.
    pub const COVER: u8 = 10;
    /// `<patrol-point>` (h_efd397a1, FUN_000ec180) and `<patrol-first-point>` (h_0eef0757,
    /// FUN_000ec5a0): the walk hands them to FUN_00026940.
    pub const PATROL: u8 = 11;
    pub const PATROL_HEAD: u8 = 12;
    /// `<direction-point>` (h_0cec69df, FUN_000eb470).
    pub const DIRECTION: u8 = 16;
    /// h_16308887 (FUN_000ed0a0): set-valid writes a byte of its own (+0x90), not +0x28.
    pub const FLAGGED: u8 = 0x13;
    /// `<progress-point>` (h_f5c3ac30, FUN_000ec6e0).
    pub const PROGRESS: u8 = 24;
    /// h_f87c8847 (`<h_11d1b897>`, FUN_000ec9f0): a jump's take-off (FUN_00026520 jumps to a
    /// following 0x1b / 0x1c); no corner rule and no first-entry drop at one.
    pub const JUMP: u8 = 0x1a;
    /// h_e22441fa (`<h_e8f50262>`, FUN_000eca80): a landing (FUN_000267b0); as JUMP for the rules.
    pub const LANDING: u8 = 0x1b;
    /// h_085b36d2 (`<h_0ea2850c>`, FUN_000ecb50): a landing JUMP leads to.
    pub const LANDING_2: u8 = 0x1c;
    /// `<save-point>` (h_1815b5c2, FUN_000ec2d0): set-valid goes to the world (its vtable +0x88).
    pub const SAVE: u8 = 0x1d;
}

/// A point element type's kind (`kind`), from FUN_000ee070's switch; None for a type the factory
/// doesn't make (none in the game's 54 levels: every point type there is one of these).
pub fn kind_of(ty: u32) -> Option<u8> {
    Some(match ty {
        0xF95A_FB93 => kind::WORLD,
        0x1BAF_DC0D => kind::START,
        0x1038_C10E => kind::HIDE,
        0x1FC9_EE4D => kind::SNIPER,
        0x1FF1_D816 => kind::DOOR,
        0x1EE1_B020 => 7,
        0x0F79_22F8 => 8,
        0x0282_A91F => kind::ALERT,
        0x126F_47A3 => kind::COVER,
        0xEFD3_97A1 => kind::PATROL,
        0x0EEF_0757 => kind::PATROL_HEAD,
        0x0A60_658A | 0xF49F_ED25 => 13,
        0xEDB1_1148 => 14,
        0xE538_F1B2 => 15,
        0x0CEC_69DF => kind::DIRECTION,
        0x10B3_AC7B => 17,
        0xE3B2_8B0A => 18,
        0x1630_8887 => kind::FLAGGED,
        0xF93E_CBC1 => 20,
        0x00B9_C638 | 0x0375_0EF9 => 21,
        0xF4BD_2EC2 => 22,
        0x1367_7B6D => 23,
        0xF5C3_AC30 => kind::PROGRESS,
        0x1814_0CF6 => 25,
        0xF87C_8847 => kind::JUMP,
        0xE224_41FA => kind::LANDING,
        0x085B_36D2 => kind::LANDING_2,
        0x1815_B5C2 => kind::SAVE,
        _ => return None,
    })
}

/// A door point or a jump's (`kind::DOOR`, `JUMP`, `LANDING`): FUN_00041320 keeps the first entry
/// and FUN_00026d80 skips the corner rule at one (both test 6 and 0x1a-0x1b), as bf_play's holds of
/// a deathmatch bot at a point do (play_routes.rs `hold_corner`, #915, and `hold_to_link`, #920).
pub fn special(kind: u8) -> bool {
    kind == kind::DOOR || (kind::JUMP..=kind::LANDING).contains(&kind)
}

/// The kinds the world's object add (FUN_000daa10, object type 14) keeps off its point list at
/// world+0x110, each on a list of its own only (the switch's jump table 0xdb374 by kind - 2: 8 on
/// world+0x128, 11 and 12 the patrol points on +0x1d0, 15 on +0x194, 17, 18 and 23 on +0x1c4);
/// every other kind goes on world+0x110 (some on a second list too). Of the levels' points only
/// the patrol points are such (the tutorial's 24, e34's 24, e40's 42): they have no links either.
const UNLISTED: [u8; 7] = [8, kind::PATROL, kind::PATROL_HEAD, 15, 17, 18, 23];

/// Whether a point of kind `kind` is on the world's point list world+0x110 (FUN_000daa10, see
/// `UNLISTED`): the list FUN_000ab260 (the own point's far pick), FUN_0004c2e0 (the patrol's first
/// leg), FUN_0004d630 and FUN_00059f70 look through. The search itself walks links, any kind.
pub fn listed(kind: u8) -> bool {
    !UNLISTED.contains(&kind)
}

/// FUN_0004c2e0's reach (m, 3D): its filter FUN_00020100(0, 20.0, FLT_MAX), whose test 0x5e070
/// takes a point within it, its squared distance at most 400.
const VISIBLE_NEAR: f32 = 20.0;
/// FUN_0004c2e0's ray: the distance + 2.0 (0x3a5008) at most.
const VISIBLE_SLACK: f32 = 2.0;

/// The corridor's half-width (m): FUN_00041320 and FUN_00026d80 hand FUN_000410a0 0.8
/// (0x3f4ccccd), and FUN_00026a50 offsets its two rays 0.8.
pub const CORRIDOR: f32 = 0.8;
/// FUN_000410a0 casts its rays the straight length + 0.1 at most.
const CORRIDOR_SLACK: f32 = 0.1;
/// FUN_00026a50's rays: the length + 0.001 at most, both ends 0.08 above the points.
const CORNER_SLACK: f32 = 0.001;
const CORNER_LIFT: f32 = 0.08;
/// FUN_000410a0 casts nothing (and says clear) for a length under 1.42e-14 ([0x3a5150]) or a
/// sideways part under 1.19e-7 (both the game's floats).
const TINY_LENGTH: f32 = 1.421_085_5e-14;
const TINY_SIDE: f32 = 1.192_092_9e-7;

/// The arrival radius every route walk's caller passes FUN_00026d80 (m, across): 2.0 for the
/// follow, MOVE_OUT, PATROL and RETURN_HOME (FUN_0002b490, FUN_00034690, FUN_00045fa0 ...).
pub const ARRIVE: f32 = 2.0;
/// The radius at the corner point (brain+0x9dc): at most 0.6 (0x3f19999a, `minss`).
pub const CORNER_RADIUS: f32 = 0.6;
/// A point's own h_e6564e8a replaces the radius when it's over 0 and the radius over this
/// (0x3a4f74).
const OWN_RADIUS_OVER: f32 = 0.5;
/// Inside one of the level's prisms (brain+0x3c4 bit 10, FUN_0004cb60): at most 1.0.
pub const PRISM_RADIUS: f32 = 1.0;
/// The corner rule runs for a radius over 0.7 (0x3a5154).
const CORNER_OVER: f32 = 0.7;
/// Under this radius (1.0, 0x3a4f78) a point the character passed beside counts as reached
/// (FUN_00025870).
const PASS_UNDER: f32 = 1.0;
/// FUN_00025870 takes no direction for a move under this (0.01 m).
const PASS_STILL: f32 = 0.01;
/// The walk takes a teleporter pad's entry as reached once the character stands within this (m,
/// 3D) of the entry after it, the point the pad's warp puts it at (#858, `Walker::step`): a
/// character warped stands on the floor under the point (play_triggers.rs `warp`), its position
/// (the hips, 1.05 m over its feet) within 1.5 m of the point (the arenas' pads' points stand 0.5
/// to 1.9 m over their plates' floors and 0.4 m across from their middles at most), and the two
/// pads of a pair are 13 m apart at the least (mp7's middle pad and the one on the platform over
/// it). Reloaded's own.
const PAD_ARRIVE: f32 = 3.0;
/// How long (s, on the plate in sum) a walk at a teleporter pad's entry waits for the warp before
/// it steps off the plate (#858's review, `PadWait`, Reloaded's own). A plate that's on warps a
/// character 0.1 s in (bf_play's play_triggers.rs ENTER_TIME, FUN_001f8db0); one the pair's warp
/// turned off keeps whoever is on it silently, and a character it counted in then gets no
/// ENTER_DETECTOR once it's on again (its inside time stays at -1), so only a walk off and back
/// onto it gets that character warped. Ten times the plate's 0.1 s.
pub const PAD_WAIT: f32 = 1.0;
/// ...and how long (s) where the walk comes to the entry with the character standing on the plate already (#944, `PadWait::here`): the pair's warp has just put it
/// there and its way goes back by the same pad, or its route starts there. A plate that's on would have taken it as it came onto it, so this one has to be stepped
/// off of; two and a half times the plate's 0.1 s. Reloaded's own.
pub const PAD_HERE: f32 = 0.25;
/// How long (s, off the plate in sum) the walk stays off before it goes back on (`PadWait`): over
/// the 0.2 s out that takes an occupant off a detector's list (play_triggers.rs EXIT_TIME,
/// FUN_001f8db0), by more than a 15 fps frame. Reloaded's own.
pub const PAD_OFF: f32 = 0.3;
/// How far (m) past a plate's box (`Plate::half`, already grown by the detectors' body radius) the
/// walk has to be to count as off it, and a place it steps off to to count as off the plate
/// (`PadWait`): room for a body a little wider than the detectors' 0.4 m one. Reloaded's own.
pub const PAD_CLEAR: f32 = 0.1;
/// The most (s) one step of the wait counts (`PadWait`): a walk its caller didn't step for a
/// while (a knockdown, an attack's stand) doesn't count the gap whole. Reloaded's own.
const PAD_STEP_MOST: f32 = 0.25;
/// How far (m) past a plate's box the place is that the walk steps off to (`PadWait`, #944): PAD_CLEAR, by which it counts as
/// off it, and a run's frame at 15 a second (0.4 m), so that the walk goes on till it does. Reloaded's own.
const PAD_STEP_OUT: f32 = 0.5;
/// How long (s) the walk tries to step off to one place before it tries the next (`PadWait`, #944): the two metres off a plate's
/// middle take under a second. Reloaded's own.
pub const PAD_STEP_TIME: f32 = 2.0;
/// How long (s) a walk waits at one pad's entry in all, on the plate, stepping off and back, before it gives the pad up (`PadWait`,
/// #944): some three turns of 2.5 s. One is enough for a plate that comes back on as its last occupant leaves. Reloaded's own.
pub const PAD_GIVE_UP: f32 = 8.0;
/// How much (of the move's length) nearer to a plate a move may end and still count as one along its side (`Plate::enters`, #944): a degree's
/// sine. bf_play finds the way along an edge to 0.6 degrees (play.rs `ledge_slide`); on a plate's longest side, 3.8 m, that adds up to under PAD_CLEAR.
/// Reloaded's own.
const PLATE_SIDE: f32 = 0.0175;
/// How far (m) past a plate's box, already grown by a body's radius, the ways round it go (`Graph::round_pads`, #944, and bf_play's play_routes.rs
/// `round_plate`): CORNER_RADIUS, the nearest a walk has to come to a point before it goes on, so one that turns that far short of a corner still clears
/// the plate. Reloaded's own.
pub const PLATE_ROUND: f32 = CORNER_RADIUS;
/// Two points beside a pad are joined round its plate where the way between them on foot is over this many times the way by the pad's
/// point (`Graph::round_pads`, #944). Reloaded's own.
const ROUND_OVER: f32 = 2.0;
/// How far apart (m) a line's places are looked at for a teleporter pad's plate on it
/// (`Plate::crosses`: bf_play's prune and patch test along a link, the plan's first-entry drop, the
/// walk's look-ahead skip and its corner rule along a line from the character): half a body's
/// radius. Reloaded's own.
pub const PLATE_STEP: f32 = 0.2;

/// The own point's upkeep (FUN_0014f860): its point is kept by the walks within 20 m (400, the
/// square, 3D: [0x3a5528]); beyond, FUN_0014f7a0.
const OWN_NEAR: f32 = 20.0;
/// FUN_0014f7a0 keeps a point within 5 m (25, the square: [0x3a5030]).
const OWN_KEEP: f32 = 5.0;
/// The height the own point is compared at: the character's position less 0.25 ([0x3a5028]).
const OWN_DROP: f32 = 0.25;
/// The deeper search waits 0.25 s since the last ([0x3a5028] again: timer +0x258).
const OWN_RECHECK: f32 = 0.25;
/// A point more than 1.5 below that height or 0.5 above it is off ([0x3a4fb4], [0x3a4f7c]).
const OWN_UP: f32 = 1.5;
const OWN_DOWN: f32 = -0.5;
/// After 1 s (timer +0x254, [0x3a4f78]) a point more than 2.5 below or 1.5 above
/// ([0x3a5044], [0x3a52f4]) asks for the widest search.
const OWN_DEEP_AFTER: f32 = 1.0;
const OWN_FAR_UP: f32 = 2.5;
const OWN_FAR_DOWN: f32 = -1.5;
/// The deeper searches' depths (links) and the widest one's sight tries (FUN_0014f5c0's
/// arguments: 6 and 0, or 10 and 6).
const OWN_HOPS: u32 = 6;
const OWN_WIDE_HOPS: u32 = 10;
const OWN_TRIES: usize = 6;
/// With +0x250 bit 6 a refresh is forced once its timer (+0x25c) passes 2 s ([0x3a5008]).
const OWN_FORCE_AFTER: f32 = 2.0;
/// FUN_0014f5c0's sight ray: the distance + 0.1 at most.
const OWN_RAY_SLACK: f32 = 0.1;
/// How far (m) a character's place, its hips, is over its feet (bf_play's play.rs GROUND): a made map's
/// ground (#720, `Graph::made`) is asked at the feet.
const HIPS: f32 = 1.05;
/// How far (m, across) off its ground a character on a made map has its own point looked for
/// (#720, `OwnPoint::on_made`): against a wall or on a crate it's within a step or two of floor
/// it can walk on. Reloaded's own.
const MADE_OFF: f32 = 1.5;
/// ...and how far round a place that isn't a character's (`Graph::nearest_valid_where`): the spot by a
/// vehicle's door, whose ground may be the vehicle's own. Reloaded's own.
const MADE_NEAR: f32 = 4.0;
/// How far (m, across) off its ground a character on a made map looks for a point it can walk to (#720, `OwnPoint::on_made`),
/// past MADE_OFF, and how many in sight it asks of its body, the nearest first: a way of 6 m takes some 0.1 ms. Reloaded's own.
const MADE_REACH: f32 = 6.0;
const MADE_TRIES: usize = 6;
/// ...and how soon (s) one that hasn't come MADE_MOVED m since looks again, where what it found is what there is. Reloaded's own.
const MADE_AGAIN: f32 = 2.0;
const MADE_MOVED: f32 = 0.25;
/// ...and how much nearer (m) than the one it has the nearest point of all must be to take its place. In the middle of a hill's top
/// the points at its foot either side are as near, and with none kept whoever came to one standing there ran from the one side to the
/// other as they changed places, every 2 s. Reloaded's own.
const MADE_NEARER: f32 = 2.0;
/// What a made graph's search counts the straight way left as (`Graph::search_to`, #720): the game's
/// counts a link's length twice and that way once (FUN_00059000's g and h), so it looks at nearly all of
/// a graph with a point every 4 m; counted twice as well, h is a link's own cost. On the ten large maps
/// the way between two bases is as long and the search looks at 1.5 to 5 times fewer points. Reloaded's
/// own.
const MADE_WAY: f64 = 2.0;

/// The world's ray as the route code asks it (FUN_0004ce30 -> FUN_0004cd10): true when the two
/// points are no farther apart than the length given and nothing the corridor query meets
/// (the terrain, placed geometry, the blockers and hinters; not characters, items or liquids:
/// its object-type mask 0x435a1018) lies between them.
pub type Clear<'a> = &'a dyn Fn(Vec3, Vec3, f32) -> bool;

/// Whether a character at a place (its hips) can walk straight to a point, by its body moved along the way as the movement moves it
/// (bf_play's play_nav.rs `body_way`): what `OwnPoint::update` asks on a made map (#720), and on no other.
pub type Walks<'a> = &'a dyn Fn(Vec3, u32) -> bool;

/// One world point in the graph (`Level::points`' element of the same index; a node
/// `Graph::push` adds after the level's, #850's own walk points, has no element there).
#[derive(Clone, Debug)]
pub struct Node {
    pub name: u32,
    /// its vtable +0x3c (`kind`); 0xff for a type the factory doesn't make (none in the data),
    /// which stays out of the graph: no links to it or from it, never valid
    pub kind: u8,
    pub at: Vec3,
    /// +0x24 (`WorldPoint::flags`)
    pub flags: u32,
    /// h_e6564e8a (+0x20): its own arrival radius, -1 none
    pub radius: f32,
    /// the points its h_e3439383 names, by node index, in the data's order
    pub links: Vec<u32>,
    /// +0x28: `CLAIMED`, `DESTINATION`, `VALID`, `AVOID`, `NO_SKIP`
    pub state: u32,
    /// a cover point's +0x64 bit 5 (its constructor FUN_000ec070 sets it, `| 0x33`): what its
    /// set-valid writes (FUN_00202ba0); true for the other kinds, which have none
    pub cover: bool,
    /// a cover point's or hide point's own record (`WorldPoint::cover`: its facing, cone and, for a cover
    /// point, its bits), None for the other kinds (#384; the hide points' since #453)
    pub cover_point: Option<CoverPoint>,
    /// a cover point's +0x64 bit 6: a short dodge was taken from it (ATTACK_COVER's state 7 sets
    /// it, 0x30bf2, and FUN_00047b40 / FUN_00047d40 take no short dodge from it after); never
    /// cleared (#384)
    pub dodged: bool,
}

/// A level's world points as the route code sees them (see the module notes).
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    by_name: HashMap<u32, u32>,
    /// the teleporter pads a deathmatch arena's graph walks through (#858, `Graph::add_pads`);
    /// none on any other map
    pub pads: Vec<Pad>,
    /// the points at the corners of the ways round their plates (#944, `Graph::round_pads`)
    pub corners: Vec<u32>,
    /// what a graph made from a map's collision keeps of it (#720, bf/walk_field.rs `Made`): the ground
    /// under every place and its point. None on every map of the game's, whose searches, picks and
    /// walks are the game's
    pub made: Option<Arc<Made>>,
}

/// A teleporter pad in the graph (#858, Reloaded's own: the game's AI never walks an arena): a
/// plate detector whose relay binds who steps on it to a warp-trigger (play_triggers.rs `warp`,
/// FUN_00200480 through 0x201310), found by bf_play's play_nav.rs `pad_plates`. Whatever walks onto the
/// plate is warped, so the walk graph has two nodes for its point: the point itself, which a
/// character only reaches by the pair's warp and walks off (its links out), and the pad's entry,
/// a node of Reloaded's own at the same place that every link into the point goes to instead,
/// whose one link is the warp's, to the point it puts a character at (`Graph::add_pads`). A route
/// that crosses a pad goes ... -> entry -> the far pad's point -> ..., and the walk takes the
/// entry as reached once the warp has put the character at the next entry (`Walker::step`), and
/// steps off the plate and back when the warp doesn't come (`PadWait`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    /// the data's point inside the plate (a direction point on every arena: the landing of the
    /// pair's warp)
    pub point: u32,
    /// the node walked onto to take the warp (Reloaded's own, pushed after the level's)
    pub entry: u32,
    /// the warp-trigger's world-point: where the warp puts a character
    pub to: u32,
    /// the data has the link from `point` to `to` (mp1, mp2, mp3 and mp6 link their pairs' points
    /// both ways), which the entry's link takes the place of; else the link is Reloaded's own
    pub data: bool,
    /// its plate's box (the walk's wait at the entry, `PadWait`, and the lines kept off the
    /// plates, `Graph::crosses_plate`)
    pub plate: Plate,
}

/// A teleporter pad's plate as the walk sees it (#858): the plate detector's box, by its frame
/// turned back (`inv`: the world to the box's frame) and its half-extents grown by the detectors'
/// body radius (`half`, bf_play's play_nav.rs `pad_plates`: play_triggers.rs `inside` counts a
/// character whose body's axis comes within the radius of the box), so a character whose position
/// is inside stands on the plate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plate {
    pub inv: Mat4,
    pub half: Vec3,
}

impl Plate {
    /// Whether `p` is in the box (`half`).
    pub fn holds(&self, p: Vec3) -> bool {
        self.holds_by(p, 0.0)
    }

    /// Whether `p` is in the box grown by `more` m on each side.
    pub fn holds_by(&self, p: Vec3, more: f32) -> bool {
        let l = self.inv.transform_point3(p);
        l.x.abs() <= self.half.x + more && l.y.abs() <= self.half.y + more && l.z.abs() <= self.half.z + more
    }

    /// Whether the box holds a place on the straight line from `a` to `b`, both ends included,
    /// looked at every PLATE_STEP.
    pub fn crosses(&self, a: Vec3, b: Vec3) -> bool {
        let steps = (a.distance(b) / PLATE_STEP).ceil().max(1.0) as usize;
        (0..=steps).any(|s| self.holds(a.lerp(b, s as f32 / steps as f32)))
    }

    /// How far (m) `p` is outside the box, by the side of it that's farthest behind `p`; 0 or less in it. None where `p` is over
    /// or under the box (#944).
    fn off(&self, p: Vec3) -> Option<f32> {
        let l = self.inv.transform_point3(p);
        (l.y.abs() <= self.half.y).then(|| (l.x.abs() - self.half.x).max(l.z.abs() - self.half.z))
    }

    /// Whether a move from `a` to `b` goes onto the box from beside it (#944): from outside to within PAD_CLEAR of it, and nearer
    /// to it than before by more than a move along its side is (PLATE_SIDE). A move on it or off it doesn't.
    pub fn enters(&self, a: Vec3, b: Vec3) -> bool {
        let side = PLATE_SIDE * a.xz().distance(b.xz());
        self.off(b).is_some_and(|to| to < PAD_CLEAR && self.off(a).is_none_or(|from| from > 0.0 && to < from - side))
    }

    /// Whether the box is in the way between `a` and `b` (#944): a walk along the straight line, from either one, comes to a step onto it (`enters`), looked
    /// at every PLATE_STEP. A line that starts or ends beside the box or on it and doesn't go over it isn't such a one.
    pub fn between(&self, a: Vec3, b: Vec3) -> bool {
        let steps = (a.distance(b) / PLATE_STEP).ceil().max(1.0) as usize;
        let onto = |a: Vec3, b: Vec3| {
            let at = |s: usize| a.lerp(b, s as f32 / steps as f32);
            (1..=steps).any(|s| self.enters(at(s - 1), at(s)))
        };
        onto(a, b) && onto(b, a)
    }

    /// The box's four corners grown by `out` m to each side, in their order round it, half its height up (#944).
    pub fn corners(&self, out: f32) -> [Vec3; 4] {
        let (x, z, at) = (self.half.x + out, self.half.z + out, self.inv.inverse());
        [(x, z), (x, -z), (-x, -z), (-x, z)].map(|(x, z)| at.transform_point3(Vec3::new(x, 0.0, z)))
    }

    /// The ways from `a` to `b` round the box (#944): each the corners it goes by (by their number in `corners` grown by `out`), one to
    /// three in their order round it, either way, and how long (m, across) it is; the shortest first. The straight way isn't one.
    pub fn ways_round(&self, a: Vec3, b: Vec3, out: f32) -> Vec<(f32, Vec<usize>)> {
        let at = self.corners(out);
        let mut ways: Vec<(f32, Vec<usize>)> = (0..4).flat_map(|first| [(1, 1), (2, 1), (2, 3), (3, 1), (3, 3)].map(|(n, turn)| (0..n).map(|k| (first + k * turn) % 4).collect::<Vec<_>>()))
            .map(|way| {
                let places: Vec<Vec2> = std::iter::once(a).chain(way.iter().map(|&k| at[k])).chain([b]).map(|p| p.xz()).collect();
                (places.windows(2).map(|w| w[0].distance(w[1])).sum(), way)
            }).collect();
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        ways
    }
}

/// A teleporter pad as the caller gives it to `Graph::add_pads` (#858): its point (the data's, on
/// the plate), where its warp puts a character (`to`), the name of its entry, whether the data
/// linked the point to `to` before the caller took the link out (`had`), and its plate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewPad {
    pub point: u32,
    pub to: u32,
    pub name: u32,
    pub had: bool,
    pub plate: Plate,
}

/// Two points beside a teleporter pad that only its plate joined, and the way round it that joins them again (#944, `Graph::round_pads`), for the log.
#[derive(Clone, Debug, PartialEq)]
pub struct Round {
    /// the pad's entry
    pub pad: u32,
    /// the two points, from and to: one way, as the links are
    pub from: u32,
    pub to: u32,
    /// how long (m) the way on foot between them was, None with none
    pub was: Option<f32>,
    /// the points the new way goes by between the two (none where the straight way passes the plate), or None where no way round it can be walked
    pub by: Option<Vec<u32>>,
}

/// Where a search starts (FUN_0005a440's from side): a point, or a temporary point at a position
/// with one link, to a point (a character's place: FUN_00059b60 on the stack, linked by
/// FUN_00038440 to its char+0x24c).
#[derive(Clone, Copy, Debug)]
pub enum Start {
    Point(u32),
    Temp { at: Vec3, link: u32 },
}

/// What a route goes to (the to-place of FUN_000416a0): a point (FUN_00058b60's place, bit 0
/// clear), or a character (FUN_0011dfa0's place: its position and its own world point, bit 0
/// set): a character is routed to its point, not its position (FUN_0005a440); or a position
/// beside a point (a place with bits 0 and 1 set): FUN_0005a440 searches to FUN_00059d40's
/// temporary point at the position, linked both ways to the point and to each of the point's
/// neighbours, and the route ends at the position itself (FUN_00042880 drops the temporary,
/// FUN_00022d70 + FUN_00038320 append the position). Who sets bit 1 in the game isn't found
/// (leads §1.1); the demo's follow uses it for its formation place (play_routes.rs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dest {
    Point(u32),
    Character { at: Vec3, point: Option<u32> },
    Beside { at: Vec3, point: u32 },
}

/// Where a search ends (FUN_0005a440's goal node): a point, or FUN_00059d40's temporary at a
/// position, linked both ways to `point` and to each of `point`'s neighbours (its own +0x30 list:
/// the points it links to); the temporary is valid (FUN_00059b60 starts +0x28 at 4).
#[derive(Clone, Copy, Debug)]
pub enum Goal {
    Point(u32),
    Beside { at: Vec3, point: u32 },
}

/// One entry of a route (the 0x18-byte place, FUN_00058c50): a point, or a bare position (the
/// one-entry route to a character whose point the walker already has, FUN_00022d70).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub at: Vec3,
    pub point: Option<u32>,
}

/// The place a link walk starts from (`Graph::away`; the 0x18-byte record FUN_00058b60 makes, and
/// FUN_0011dfa0 makes of a character): a point, and with `own` (the record's flag byte +0x10, bit
/// 0, set for a character's place) a position of its own, the character's.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// the position (the record's +0..+8), a character's transform's: its hips
    pub at: Vec3,
    /// the world point (+0xc): a character's own point, char+0x24c
    pub point: Option<u32>,
    /// the position is the place's own (bit 0): the walk measures its cone from it and takes the
    /// point itself as the route's first entry if it lies in the cone; without it the cone is
    /// measured from the point's position and the point isn't an entry
    pub own: bool,
}

impl Place {
    /// A character's place (FUN_0011dfa0): its position and its own world point.
    pub fn character(at: Vec3, point: Option<u32>) -> Place {
        Place { at, point, own: true }
    }
}

/// A route found (`Graph::plan`): its entries, start to end, and the entry FUN_00041320 dropped
/// (the character's own point, when it could go straight to the second), for the log.
#[derive(Clone, Debug, Default)]
pub struct Route {
    pub entries: Vec<Entry>,
    pub dropped: Option<u32>,
}

/// Why `Graph::plan` found no route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoRoute {
    /// the character has no world point: the game links a temporary to up to 6 visible points
    /// within 20 m (FUN_00059f70), not done here (its per-kind radius and height limits, vtable
    /// +0x44 / +0x4c, aren't read)
    NoStart,
    /// the destination has no point: FUN_00059f70's temporary has links out only, which the
    /// forward search can't reach (leads §6, inferred)
    NoGoal,
    /// the heap ran dry (FUN_00059000 returns 0): every way there blocked by invalid or avoided
    /// points, or one-way links; on a made map (#720) told without a search where the two are on parts of the graph with no
    /// link between them (`Graph::joined`)
    Unreachable,
}

/// A search's record of a point (FUN_00058e10's 0x18 bytes in DAT_004a5900: parent, g, h, f,
/// open, closed), made the first time the point is met.
#[derive(Clone, Copy, Debug, Default)]
struct Record {
    parent: Option<u32>,
    g: f32,
    h: f32,
    f: f32,
    open: bool,
    closed: bool,
    made: bool,
}

/// A search's result (`Graph::search`): the path, start to goal, and how many points it opened
/// and popped (for BF_ROUTE_LOG's cost).
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub path: Vec<u32>,
    pub popped: usize,
    pub met: usize,
}

impl Graph {
    /// The graph of `points` (`Level::points`): a node each, in the same order (a point's index
    /// is its node's), the links by name (a name that isn't a point, or a point of no kind, is
    /// dropped: none in the data). The first of two points with one name takes it (none in the
    /// data either).
    pub fn new(points: &[WorldPoint]) -> Graph {
        let mut by_name = HashMap::new();
        for (i, p) in points.iter().enumerate() {
            if kind_of(p.kind).is_some() {
                by_name.entry(p.name).or_insert(i as u32);
            }
        }
        let nodes = points.iter().map(|p| {
            let kind = kind_of(p.kind);
            Node {
                name: p.name,
                kind: kind.unwrap_or(0xff),
                at: p.at,
                flags: p.flags,
                radius: p.radius,
                links: if kind.is_some() { p.links.iter().filter_map(|n| by_name.get(n).copied()).collect() } else { vec![] },
                state: if kind.is_some() { p.state } else { 0 },
                cover: true,
                cover_point: p.cover.filter(|_| matches!(kind, Some(kind::COVER | kind::HIDE))),
                dodged: false,
            }
        }).collect();
        Graph { nodes, by_name, pads: vec![], corners: vec![], made: None }
    }

    /// A point added to the graph after the level's (#850: Reloaded's own walk points on a
    /// deathmatch arena, play_nav.rs `OWN_POINTS`), made as `new` makes the level's (a cover or a
    /// hide point keeps its record; the own walk points are plain world points, with none): its
    /// links by name to the points the graph has. Its node, past the level's points: no
    /// `Level::points` element has its index.
    pub fn push(&mut self, p: &WorldPoint) -> u32 {
        let i = self.nodes.len() as u32;
        let kind = kind_of(p.kind);
        if kind.is_some() {
            self.by_name.entry(p.name).or_insert(i);
        }
        let links = if kind.is_some() { p.links.iter().filter_map(|n| self.by_name.get(n).copied()).collect() } else { vec![] };
        self.nodes.push(Node {
            name: p.name,
            kind: kind.unwrap_or(0xff),
            at: p.at,
            flags: p.flags,
            radius: p.radius,
            links,
            state: if kind.is_some() { p.state } else { 0 },
            cover: true,
            cover_point: p.cover.filter(|_| matches!(kind, Some(kind::COVER | kind::HIDE))),
            dodged: false,
        });
        i
    }

    /// The node of the point named `name`.
    pub fn find(&self, name: u32) -> Option<u32> {
        self.by_name.get(&name).copied()
    }

    /// Whether point `i` has `VALID`.
    pub fn valid(&self, i: u32) -> bool {
        self.nodes.get(i as usize).is_some_and(|n| n.state & VALID != 0)
    }

    /// The pad whose entry node is `i` (#858, `Pad`), if any.
    pub fn pad_entry(&self, i: u32) -> Option<&Pad> {
        self.pads.iter().find(|p| p.entry == i)
    }

    /// The pad whose own point is `i` (#858, `Pad`): a point a character reaches only by the
    /// pair's warp.
    pub fn pad_point(&self, i: u32) -> Option<&Pad> {
        self.pads.iter().find(|p| p.point == i)
    }

    /// Whether node `i` is a teleporter pad's own (#858, `Pad`), its point or its entry: no place
    /// for a character's own point. Its entry is the way onto the plate, which warps whoever stands
    /// there, and its point is reached by the pair's warp alone, so a route to a character whose
    /// own point it was (the hunt's and the attack's, to the character's point) would go round by
    /// the far pad. The own point's walks and picks pass over both (`nearest_valid_where`,
    /// `visible_near_where`, `nearest_near`, `nearest_marked`): one standing on a pad takes a point
    /// beside it.
    pub fn pad_node(&self, i: u32) -> bool {
        self.pads.iter().any(|p| p.entry == i || p.point == i)
    }

    /// Whether the straight line from `a` to `b` passes over a teleporter pad's plate (#858's
    /// review, Reloaded's own): one that holds a place on it (`Plate::crosses`) and holds neither
    /// end (a walk onto a pad or off it starts or ends on its plate). A walk across the plate would
    /// be warped off its route, so the plan's first-entry drop, the walk's look-ahead skip and its
    /// corner rule never take such a line (`plan`, `Walker::step`), as bf_play's prune and patch
    /// never link one. A pad whose entry is in `next`, the entries the walk comes to after `b`
    /// (`next_two`), doesn't count: its warp is the route's own, taken early, and the walk takes
    /// it as its pad's warp (`Walker::step`'s window). False on a graph with no pads.
    pub fn crosses_plate(&self, a: Vec3, b: Vec3, next: &[Entry]) -> bool {
        self.pads.iter().any(|p| next.iter().all(|e| e.point != Some(p.entry)) && !p.plate.holds(a) && !p.plate.holds(b) && p.plate.crosses(a, b))
    }

    /// The teleporter pad whose plate lies on the straight way from `me` to `to` (`Plate::between`; #944, Reloaded's own), looked at level with `me`, as a walk goes. A
    /// pad `taken`, whose warp is the walk's own, isn't in the way, nor is one whose plate either end is on.
    pub fn plate_between(&self, me: Vec3, to: Vec3, taken: impl Fn(&Pad) -> bool) -> Option<&Pad> {
        let to = Vec3::new(to.x, me.y, to.z);
        self.pads.iter().find(|p| !taken(p) && p.plate.between(me, to))
    }

    /// Where a walk from `me` straight to `to` goes first to keep off a teleporter pad's plate in its way (`plate_between`, `taken` as it takes it; #944, Reloaded's own):
    /// the first corner of the shortest way round its box (`Plate::ways_round`, PLATE_ROUND out) whose legs keep off it too and that `walked` says can be walked, from
    /// `me` by the corners it is given. None with no plate in the way, or no such way.
    pub fn round_plate(&self, me: Vec3, to: Vec3, taken: impl Fn(&Pad) -> bool, mut walked: impl FnMut(&[Vec3]) -> bool) -> Option<Vec3> {
        let plate = &self.plate_between(me, to, taken)?.plate;
        let to = Vec3::new(to.x, me.y, to.z);
        let at = plate.corners(PLATE_ROUND);
        plate.ways_round(me, to, PLATE_ROUND).into_iter().map(|(_, way)| way.into_iter().map(|k| at[k]).collect::<Vec<_>>())
            .find(|by| !plate.between(me, by[0]) && !plate.between(by[by.len() - 1], to) && walked(by)).map(|by| by[0])
    }

    /// The teleporter pads put in the graph (#858, Reloaded's own; `Pad`): each `NewPad` a pad's own
    /// point, where its warp puts a character, the name of its entry, whether the data linked the
    /// point to `to` before the caller took the link out (bf_play's play_nav.rs takes it out before
    /// the prune: no walk), and its plate. For each, the link from the point to where it warps is
    /// taken out if it's still there (the point is where the pair's warp lands, on a plate disabled
    /// by then: a character standing there isn't warped back; one still there is the caller's, the
    /// patch's, not the data's), and the entry is pushed: a copy of the point's node (its kind,
    /// place, flags, radius and state) with the one link, the warp's. Then every link into a pad's
    /// point but the entries' is made a link into its entry, as walking to that place is walking
    /// onto the plate. What was a link out of the point stays one: the walk off the pad after the
    /// warp. bf_play puts them in after the prune and the patch, which join the pieces on foot as
    /// they did before #858, so the patch's links are its own and the pads only add their warps. A
    /// pad whose point or destination isn't a node of the graph, or that names a point another pad
    /// has, is left out. The pads put in, in the order given.
    pub fn add_pads(&mut self, pads: &[NewPad]) -> Vec<Pad> {
        let n = self.nodes.len() as u32;
        let mut added: Vec<Pad> = vec![];
        for &NewPad { point, to, name, had, plate } in pads {
            if point >= n || to >= n || point == to || added.iter().any(|p| p.point == point) {
                continue;
            }
            self.nodes[point as usize].links.retain(|&k| k != to);
            let mut entry = self.nodes[point as usize].clone();
            entry.name = name;
            entry.links = vec![to];
            entry.cover_point = None;
            let i = self.nodes.len() as u32;
            self.by_name.entry(name).or_insert(i);
            self.nodes.push(entry);
            added.push(Pad { point, entry: i, to, data: had, plate });
        }
        let into: HashMap<u32, u32> = added.iter().map(|p| (p.point, p.entry)).collect();
        // (every pad's entry keeps its warp's link, those of pads put in before too)
        let entries: HashSet<u32> = self.pads.iter().chain(&added).map(|p| p.entry).collect();
        for (i, node) in self.nodes.iter_mut().enumerate() {
            if entries.contains(&(i as u32)) || !node.links.iter().any(|k| into.contains_key(k)) {
                continue;
            }
            let mut links: Vec<u32> = Vec::with_capacity(node.links.len());
            for &k in &node.links {
                let k = into.get(&k).copied().unwrap_or(k);
                if !links.contains(&k) {
                    links.push(k);
                }
            }
            node.links = links;
        }
        self.pads.extend(added.iter().copied());
        added
    }

    /// How long (m) the shortest way by the links from point `from` to point `to` is on foot, by no teleporter pad (#944): the search (FUN_00059000) with
    /// every pad's entry marked `AVOID` for it. None with no way.
    fn afoot(&mut self, from: u32, to: u32) -> Option<f32> {
        let entries: Vec<(u32, u32)> = self.pads.iter().map(|p| (p.entry, self.nodes[p.entry as usize].state)).collect();
        for &(i, _) in &entries {
            self.nodes[i as usize].state |= AVOID;
        }
        let found = self.search(Start::Point(from), to, None);
        for (i, state) in entries {
            self.nodes[i as usize].state = state;
        }
        let at = |i: u32| self.nodes[i as usize].at;
        found.map(|f| f.path.windows(2).map(|w| at(w[0]).distance(at(w[1]))).sum())
    }

    /// The points on two sides of a teleporter pad joined again on foot, round its plate (#944, Reloaded's own), after `add_pads`. The data's links lead
    /// over the plates, by the pads' points, and `add_pads` makes each link into such a point one into the pad's entry, so two points that only a pad's
    /// point joined were left with the way down the pad and back up by its pair: on mp2 the plateau's two ends, 8 m apart, were 146.6 m by that way, and
    /// its bots took it (viewer/docs/nav/graph.md).
    ///
    /// For each pad, each point with a link onto it and each its point has a link off to: where the way between the two on foot (`afoot`) is missing, or
    /// over ROUND_OVER times the one by the pad's point, the shortest way past the plate whose every link `test` passes: straight on, or by the corners of
    /// its box PLATE_ROUND out (`Plate::ways_round`). Its links are added, one way (the way back is another pair's), and the corners it goes by as points of the
    /// graph, named by `name` in the order they're made, from 1. `corner` gives the point at a corner, None where there is no ground for one; `test` whether a link
    /// can be walked, and why not (bf_play's play_nav.rs `patch_arena`: the patch's own test). Every pair it looked for a way for, in the pads' order.
    pub fn round_pads(&mut self, mut corner: impl FnMut(&Pad, Vec3) -> Option<Node>, name: impl Fn(usize) -> u32, mut test: impl FnMut(&Node, &Node) -> Result<(), String>) -> Vec<Round> {
        let (mut out, mut made) = (vec![], 0);
        for pad in self.pads.clone() {
            let beside = |i: u32| !self.pad_node(i) && self.nodes[i as usize].state & VALID != 0;
            let onto: Vec<u32> = (0..self.nodes.len() as u32).filter(|&i| self.nodes[i as usize].links.contains(&pad.entry) && beside(i)).collect();
            let off: Vec<u32> = self.nodes[pad.point as usize].links.iter().copied().filter(|&i| beside(i)).collect();
            let middle = self.nodes[pad.point as usize].at;
            // (its corners: each one's point, and its node once a way goes by it; and the links tested, by their ends, a corner
            // counted down from u32::MAX)
            let corners = pad.plate.corners(PLATE_ROUND).map(|at| corner(&pad, at));
            let mut placed: [Option<u32>; 4] = [None; 4];
            let mut tested: HashMap<(u32, u32), bool> = HashMap::new();
            for (from, to) in onto.iter().flat_map(|&a| off.iter().map(move |&b| (a, b))).filter(|(a, b)| a != b) {
                let (a, b) = (self.nodes[from as usize].at, self.nodes[to as usize].at);
                let was = self.afoot(from, to);
                if was.is_some_and(|d| d <= ROUND_OVER * (a.distance(middle) + middle.distance(b))) {
                    continue;
                }
                let mut ways = std::iter::once(vec![]).chain(pad.plate.ways_round(a, b, PLATE_ROUND).into_iter().map(|w| w.1));
                let way = ways.find(|way| {
                    let Some(by) = way.iter().map(|&k| Some((u32::MAX - k as u32, corners[k].as_ref()?))).collect::<Option<Vec<_>>>() else { return false };
                    let points: Vec<(u32, &Node)> = std::iter::once((from, &self.nodes[from as usize])).chain(by).chain([(to, &self.nodes[to as usize])]).collect();
                    points.windows(2).all(|w| *tested.entry((w[0].0, w[1].0)).or_insert_with(|| test(w[0].1, w[1].1).is_ok()))
                });
                let by = way.map(|way| {
                    let by: Vec<u32> = way.into_iter().map(|k| *placed[k].get_or_insert_with(|| {
                        made += 1;
                        let i = self.nodes.len() as u32;
                        self.by_name.entry(name(made)).or_insert(i);
                        self.nodes.push(Node { name: name(made), ..corners[k].clone().expect("a way by it") });
                        self.corners.push(i);
                        i
                    })).collect();
                    for w in std::iter::once(from).chain(by.iter().copied()).chain([to]).collect::<Vec<_>>().windows(2) {
                        if !self.nodes[w[0] as usize].links.contains(&w[1]) {
                            self.nodes[w[0] as usize].links.push(w[1]);
                        }
                    }
                    by
                });
                out.push(Round { pad: pad.entry, from, to, was, by });
            }
        }
        out
    }

    /// FUN_00202ba0, a waypoint trigger's OPERATE on its point `i`: `claim` (its h_06d92de9) not -1
    /// sets `CLAIMED` to it; `valid` (its set-valid) not -1 sets, by the point's kind, a cover
    /// point's +0x64 bit 5 (`Node::cover`), kind 0x13's byte +0x90 (not kept), a save point's
    /// world call (vtable +0x88, not read), or else `VALID`. What it did, for the log.
    pub fn waypoint(&mut self, i: u32, valid: i64, claim: i64) -> Waypoint {
        let Some(n) = self.nodes.get_mut(i as usize) else { return Waypoint::None };
        if claim != -1 {
            n.state = if claim != 0 { n.state | CLAIMED } else { n.state & !CLAIMED };
        }
        if valid == -1 {
            return if claim != -1 { Waypoint::Claim } else { Waypoint::None };
        }
        let on = valid != 0;
        match n.kind {
            kind::COVER => {
                n.cover = on;
                Waypoint::Cover(on)
            }
            kind::FLAGGED => Waypoint::Other(n.kind),
            kind::SAVE => Waypoint::Other(n.kind),
            _ => {
                n.state = if on { n.state | VALID } else { n.state & !VALID };
                Waypoint::Valid(on)
            }
        }
    }

    /// FUN_000ab260: the valid point nearest `at` (3D) of the world's point list (world+0x110, which
    /// FUN_0014f7a0 hands it at 0x14f83a / 0x14f84e: every kind but the patrol points and the few
    /// others of `UNLISTED`, `listed`); the first in the list's order of two as near. FUN_0014f7a0's
    /// pick for a character beyond its point. (Until #336 the patrol points were candidates too: a
    /// patroller standing by its chain could get one, a point with no links, and no route from it.)
    pub fn nearest_valid(&self, at: Vec3) -> Option<u32> {
        self.nearest_valid_where(at, |_| true)
    }

    /// `nearest_valid` among the points `keep` takes: bf_play's play_vehicle_boarding.rs (#678)
    /// leaves out the points under a hummer, which a squad mate running to its door can't reach.
    /// A teleporter pad's point and entry (#858, `pad_node`) are never taken: one standing on a pad
    /// gets the nearest point beside it.
    /// On a made map (#720) the point of the floor under `at`, a character's place (its hips) there, or
    /// of the nearest floor round it (`made_near`), before the nearest of all.
    pub fn nearest_valid_where(&self, at: Vec3, keep: impl Fn(u32) -> bool) -> Option<u32> {
        if let Some(p) = self.made_near(at, MADE_NEAR, &keep) {
            return Some(p);
        }
        let mut best = (None, f32::MAX);
        for (i, n) in self.nodes.iter().enumerate() {
            let d = n.at.distance_squared(at);
            if n.state & VALID != 0 && listed(n.kind) && d < best.1 && keep(i as u32) && !self.pad_node(i as u32) {
                best = (Some(i as u32), d);
            }
        }
        best.0
    }

    /// FUN_0004c2e0 `(world, &position)`: a valid point near `at` that it can see. FUN_0004d5c0
    /// gathers the points of the world's list (world+0x110, `listed`) that are valid (+0x28 bit 2)
    /// and that the filter FUN_00020100(0, 20.0, FLT_MAX) takes (its test 0x5e070: within
    /// VISIBLE_NEAR in 3D, any height), with their distances; FUN_0004e150 sorts them by distance
    /// (the demo keeps the list's order between two as near); the first whose ray from `at` is clear
    /// (FUN_0004ce30, `clear`, the distance + VISIBLE_SLACK at most) is the one. GOAL_PATROL's start
    /// (0x2b33e) asks it at the chain's current patrol point for its first leg.
    pub fn visible_near(&self, at: Vec3, clear: Clear) -> Option<u32> {
        self.visible_near_where(at, clear, |_| true)
    }

    /// `visible_near` among the points `keep` takes (`nearest_valid_where`'s, #678); never a
    /// teleporter pad's point or entry (#858, `pad_node`, as `nearest_valid_where`). On a made map
    /// (#720) the floor's round `at` first, as there.
    pub fn visible_near_where(&self, at: Vec3, clear: Clear, keep: impl Fn(u32) -> bool) -> Option<u32> {
        let sees = |p: u32| {
            let to = self.nodes[p as usize].at;
            keep(p) && clear(at, to, to.distance(at) + VISIBLE_SLACK)
        };
        if let Some(p) = self.made_near(at, MADE_NEAR, &sees) {
            return Some(p);
        }
        let mut near: Vec<(u32, f32)> = self.nodes.iter().enumerate()
            .filter(|(i, n)| n.state & VALID != 0 && listed(n.kind) && n.at.distance_squared(at) <= VISIBLE_NEAR * VISIBLE_NEAR && keep(*i as u32)
                && !self.pad_node(*i as u32))
            .map(|(i, n)| (i as u32, n.at.distance(at))).collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        near.into_iter().find(|&(i, d)| clear(at, self.nodes[i as usize].at, d + VISIBLE_SLACK)).map(|(i, _)| i)
    }

    /// On a made map (#720) the first valid point `keep` takes of the floors round `at`, a character's
    /// place (its hips, HIPS over its feet): the floor under it, then the nearest across within `reach`
    /// m (`Made::points_round`: none a floor over or far under it). None on another map, or with none.
    fn made_near(&self, at: Vec3, reach: f32, keep: &dyn Fn(u32) -> bool) -> Option<u32> {
        let made = self.made.as_ref()?;
        let ok = |&p: &u32| self.valid(p) && keep(p);
        let feet = at - Vec3::Y * HIPS;
        made.point_at(feet).filter(ok).or_else(|| made.points_round(feet, reach).into_iter().map(|p| p.0).find(ok))
    }

    /// Whether a way leads from the point `from` to `to` as far as the graph's links go: on a made map (#720), whose links all go both
    /// ways, whether both are of one part of it (`strong`), not where either is none. On any other yes, as the game takes it: there
    /// the search finds out.
    pub fn joined(&self, from: Option<u32>, to: Option<u32>) -> bool {
        self.made.is_none() || self.part(from).is_some_and(|p| self.part(to) == Some(p))
    }

    /// The part of a made map's graph (#720) the point `p` is of, by its number in `strong`; None on any other map, or with no point.
    pub fn part(&self, p: Option<u32>) -> Option<u32> {
        self.made.as_ref()?.strong.0.get(p? as usize).copied()
    }

    /// Whether a character at `at` (its hips) can walk straight to the place `to` (hips too), as far as the
    /// graph knows: on a made map by its ground (#720, `Made::line`: the steps a floor goes on over from
    /// one to the other); on any other yes, as the game takes it.
    fn straight(&self, at: Vec3, to: Vec3) -> bool {
        self.made.as_ref().is_none_or(|m| m.line(at - Vec3::Y * HIPS, to - Vec3::Y * HIPS))
    }

    /// Whether the way from a character at `me` (its hips) on to the entry `to` is open on a made map: by its
    /// ground (`straight`), what the plan and the walk ask there (#720, Reloaded's own) before they leave a point
    /// out or turn for the next one, in place of the game's corridor (FUN_000410a0, FUN_00026a50): rays 0.8 m
    /// either side of the way. The levels' points were placed with that much room; a made map's links have the
    /// body's own 0.4 m, so along a wall or on a trail 2 to 3 m wide nearly every point held its walker till within
    /// 0.6 m of it, at a dash that turns in 2.5 m (Shrike Landing: 51 to 73 holds a squad member on 1.1 km, 14 to 22 s
    /// of them, where sdm_e34 had 10 on 0.5 km, 2 to 3 s). None on any other map: the corridor says.
    pub fn way_open(&self, me: Vec3, to: &Entry) -> Option<bool> {
        self.made.is_some().then(|| self.straight(me, to.point.map_or(to.at, |p| self.nodes[p as usize].at + Vec3::Y * HIPS)))
    }

    /// FUN_00023460 `(route)`: a route's length (m), the 3D distances between each entry and the
    /// next summed (each entry's point's position, else its own: the live ones), from its first
    /// entry: the character's way to that one isn't counted. GOAL_ATTACK's approach (FUN_0002e800)
    /// takes a route only when this is under its budget.
    pub fn route_length(&self, entries: &[Entry]) -> f32 {
        let at = |e: &Entry| e.point.map_or(e.at, |p| self.nodes[p as usize].at);
        entries.windows(2).map(|w| at(&w[0]).distance(at(&w[1]))).sum()
    }

    /// FUN_0004bf30 without marks (FUN_0014f860's walk): the nearest to `at` (3D, squared) of
    /// point `i` and, `hops` deep, its valid neighbours, not stepping straight back to `parent`.
    /// A teleporter pad's entry and point (#858, `pad_node`) are walked through, never taken: a
    /// character's own point is never one (the walk goes on through the warp's link and off the
    /// far pad, so one just warped can find a point beside it).
    fn nearest_near(&self, at: Vec3, i: u32, parent: Option<u32>, hops: u32, best: &mut (Option<u32>, f32)) {
        let n = &self.nodes[i as usize];
        let d = n.at.distance_squared(at);
        if d < best.1 && !self.pad_node(i) {
            *best = (Some(i), d);
        }
        if hops == 0 {
            return;
        }
        for &k in &n.links {
            if self.nodes[k as usize].state & VALID != 0 && Some(k) != parent {
                self.nearest_near(at, k, Some(i), hops - 1, best);
            }
        }
    }

    /// FUN_0004bf30 with marks (FUN_0014f5c0's): depth first from point `i`, each point once (the
    /// first time it's met, whatever the depth: its record marks it), `hops` deep through valid
    /// neighbours not straight back to `parent`; every point met into `met` with its squared
    /// distance to `at`, and the nearest into `best`. A teleporter pad's entry and point (#858) are
    /// walked through and never taken, as in `nearest_near`.
    fn nearest_marked(&self, at: Vec3, i: u32, parent: Option<u32>, hops: u32, best: &mut (Option<u32>, f32), seen: &mut [bool],
                      met: &mut Vec<(u32, f32)>) {
        if seen[i as usize] {
            return;
        }
        let n = &self.nodes[i as usize];
        let d = n.at.distance_squared(at);
        let pad = self.pad_node(i);
        if d < best.1 && !pad {
            *best = (Some(i), d);
        }
        if hops == 0 {
            return;
        }
        seen[i as usize] = true;
        if !pad {
            met.push((i, d));
        }
        for &k in &n.links {
            if self.nodes[k as usize].state & VALID != 0 && Some(k) != parent {
                self.nearest_marked(at, k, Some(i), hops - 1, best, seen, met);
            }
        }
    }

    /// FUN_0014f5c0 `(slot, character, current, hops, tries)`: from point `from`, `hops` deep
    /// (`nearest_marked`, from the character's position `at`): with `tries` 0 the nearest point
    /// met; else the points met nearest first (FUN_0004e150 sorts their squared distances), the
    /// first of `tries` the sight ray from (x, y - 0.25, z) reaches (`clear`, the distance + 0.1
    /// at most). None when it finds none.
    fn deeper(&self, at: Vec3, from: u32, hops: u32, tries: usize, clear: Clear) -> Option<u32> {
        let mut seen = vec![false; self.nodes.len()];
        let mut met = vec![];
        let mut best = (None, f32::MAX);
        self.nearest_marked(at, from, None, hops, &mut best, &mut seen, &mut met);
        if tries == 0 {
            return best.0;
        }
        met.sort_by(|a, b| a.1.total_cmp(&b.1));
        let eye = at - Vec3::Y * OWN_DROP;
        met.iter().take(tries).map(|&(i, _)| i).find(|&i| {
            let p = self.nodes[i as usize].at;
            clear(eye, p, p.distance(eye) + OWN_RAY_SLACK)
        })
    }

    /// The position of a search node: a point's, the temporary start's (`Start::Temp`, the node
    /// after the last point) or the temporary goal's (`Goal::Beside`, the one after that).
    fn pos(&self, i: u32, start: &Start, goal: &Goal) -> Vec3 {
        let n = self.nodes.len();
        match (start, goal, i as usize) {
            (Start::Temp { at, .. }, _, k) if k == n => *at,
            (_, Goal::Beside { at, .. }, k) if k == n + 1 => *at,
            _ => self.nodes[i as usize].at,
        }
    }

    /// FUN_00059000 `(start, goal, &list)`: the A* (see the module notes). `within`: the radius
    /// round the start a neighbour must lie in (DAT_004021a8, -1.0 in the binary: None; GOAL_ATTACK's
    /// approach sets it for one search, FUN_0002e800). The path, start to goal (a temporary start
    /// is the node after the last point), or None when the heap runs dry.
    ///
    /// As the game's: g is truncated to a whole number at each step (0x591e1, `cvttss2si`, and
    /// `fild` back), so a link under 0.5 m costs nothing; f = h + g with h the straight 3D
    /// distance (FUN_00058ef0) and each link 2 x its 3D length (FUN_00058f50, whose 0.25 x for
    /// h_09aeb0fa points is behind the debug byte 0x4021b4, 0: off); a neighbour needs `VALID`
    /// unless the records still hold only the start (the start's first neighbours met before any
    /// passes are let through without it: a character whose own point is invalid still gets
    /// out), and never `AVOID`; a point open or closed is taken again only for a strictly lower
    /// g, a closed one opened again, but an open one isn't moved in the heap (its f changes in
    /// place, FUN_00059920 isn't called for it). The heap is the game's STL one (`push_heap`,
    /// `pop_heap`), so equal f's come off in its order.
    pub fn search(&self, start: Start, goal: u32, within: Option<f32>) -> Option<Found> {
        self.search_to(start, Goal::Point(goal), within)
    }

    /// `search` to a `Goal`: a point, or FUN_00059d40's temporary beside one (the node after the
    /// temporary start, `nodes.len() + 1`, in the path), whose links in are the point's and its
    /// neighbours' (FUN_000e1910 pushes the temporary at the end of each of their lists, so it's
    /// met after their own links). On a made map (#720, Reloaded's own) h counts double (`MADE_WAY`), and
    /// the temporary goal's links in are those of the points with a straight way to it (`straight`):
    /// there a neighbour's is as often through a wall.
    pub fn search_to(&self, start: Start, goal: Goal, within: Option<f32>) -> Option<Found> {
        let n = self.nodes.len();
        let (goal_node, beside) = match goal {
            Goal::Point(g) if (g as usize) < n => (g, None),
            Goal::Beside { point, .. } if (point as usize) < n => (n as u32 + 1, Some(point)),
            _ => return None,
        };
        let first = match start {
            Start::Point(i) if (i as usize) < n => i,
            Start::Temp { link, .. } if (link as usize) < n => n as u32,
            _ => return None,
        };
        let temp_links = match start {
            Start::Temp { link, .. } => vec![link],
            _ => vec![],
        };
        // (the points linked to the temporary goal: its point and the point's neighbours, each
        // with its own links and then the temporary)
        let mut into_goal: Vec<u32> = beside.map_or(vec![], |p| std::iter::once(p).chain(self.nodes[p as usize].links.iter().copied()).collect());
        if let (Some(p), Goal::Beside { at, .. }) = (beside, goal) {
            into_goal.retain(|&k| k == p || self.straight(self.nodes[k as usize].at + Vec3::Y * HIPS, at));
        }
        let with_goal: HashMap<u32, Vec<u32>> = into_goal.iter().map(|&k| (k, self.nodes[k as usize].links.iter().copied().chain(std::iter::once(goal_node)).collect())).collect();
        let none: [u32; 0] = [];
        let links = |i: u32| -> &[u32] {
            if i as usize == n {
                &temp_links[..]
            } else if i as usize > n {
                &none[..]
            } else {
                with_goal.get(&i).map_or(&self.nodes[i as usize].links[..], |l| &l[..])
            }
        };
        let start_at = self.pos(first, &start, &goal);
        let goal_at = self.pos(goal_node, &start, &goal);
        let limit = within.filter(|r| *r > 0.0).map(|r| r * r);
        let mut rec = vec![Record::default(); n + 2];
        let mut made = 1usize;
        let left = |at: Vec3| at.as_dvec3().distance(goal_at.as_dvec3()) * if self.made.is_some() { MADE_WAY } else { 1.0 };
        let h0 = left(start_at);
        rec[first as usize] = Record { parent: None, g: 0.0, h: h0 as f32, f: h0 as f32, open: true, closed: false, made: true };
        let mut heap: Vec<u32> = vec![];
        push_heap(&mut heap, first, |i| rec[i as usize].f);
        let mut found = Found::default();
        while let Some(&top) = heap.first() {
            pop_heap(&mut heap, |i| rec[i as usize].f);
            found.popped += 1;
            rec[top as usize].open = false;
            if top == goal_node {
                let mut path = vec![goal_node];
                let mut at = goal_node;
                while let Some(p) = rec[at as usize].parent {
                    path.push(p);
                    at = p;
                    if path.len() > n + 2 {
                        break;
                    }
                }
                path.reverse();
                found.path = path;
                found.met = made;
                return Some(found);
            }
            let here = self.pos(top, &start, &goal);
            for &k in links(top) {
                // (the temporary goal: valid, never avoided, FUN_00059b60's 4)
                let (state, at) = if k as usize > n { (VALID, goal_at) } else { (self.nodes[k as usize].state, self.nodes[k as usize].at) };
                if state & AVOID != 0 || (state & VALID == 0 && made != 1) {
                    continue;
                }
                if limit.is_some_and(|r2| at.distance_squared(start_at) > r2) {
                    continue;
                }
                if !rec[k as usize].made {
                    rec[k as usize].made = true;
                    made += 1;
                }
                let cost = 2.0 * here.as_dvec3().distance(at.as_dvec3());
                let g = ((cost + rec[top as usize].g as f64) as f32) as i32 as f32;
                let r = rec[k as usize];
                if (r.open || r.closed) && g >= r.g {
                    continue;
                }
                let h = left(at);
                let r = &mut rec[k as usize];
                r.parent = Some(top);
                r.g = g;
                r.h = h as f32;
                r.f = (h + g as f64) as f32;
                r.closed = false;
                if !r.open {
                    r.open = true;
                    push_heap(&mut heap, k, |i| rec[i as usize].f);
                }
            }
            rec[top as usize].closed = true;
        }
        None
    }

    /// FUN_000416a0 `(to, from, brain; route)` with FUN_0005a440: a route from a character at
    /// `at` whose own world point is `own` (char+0x24c) to `to`, or why there's none.
    ///  1. the same point on both sides (both none too, as the game compares them): the
    ///     one-entry route to `to` (the point, or a position place's position: a character's or
    ///     one beside a point); on a made map (#720, Reloaded's own) by that point first where the
    ///     straight way to the position isn't the ground's (`straight`: the point stands for a 4 m
    ///     block's floor, which can bend round a wall's end);
    ///  2. (FUN_000413f0, a bit-15 destination linked to the nearest valid point within 40 m of
    ///     it: with its filter as read that's the destination itself whenever it's valid, and an
    ///     invalid one stays unexpandable, so nothing changes; not done);
    ///  3. the search from a temporary start at `at` linked to `own` to the destination's point,
    ///     or for a position beside a point to FUN_00059d40's temporary there (`search_to`, `within`
    ///     as there), the temporary start dropped (FUN_0005a690): an entry per point, and the
    ///     temporary goal's a bare position (FUN_00042880, FUN_00022d70);
    ///  4. FUN_00041320: with two entries or more and the first point not a door or a jump's,
    ///     the first dropped when the corridor (`corridor_blocked`) from the character, at that
    ///     point's height, to the second is clear: it goes straight to the second; since #858's
    ///     review not when that line passes over a teleporter pad's plate (`crosses_plate`,
    ///     Reloaded's own: the game's AI never walks an arena), which would warp it off the route,
    ///     unless the route takes that pad next. Nor is a pad's entry dropped (#944, a route from behind
    ///     its plate: bf_play's play_routes.rs `plan_afoot`): its warp is the way to the second. On a made
    ///     map (#720) its ground says whether that way is open, not the corridor (`way_open`), and one to
    ///     another part of its graph isn't looked for (`joined`).
    pub fn plan(&self, at: Vec3, own: Option<u32>, to: Dest, within: Option<f32>, clear: Clear) -> Result<(Route, Found), NoRoute> {
        let goal = match to {
            Dest::Point(p) => Some(p),
            Dest::Character { point, .. } => point,
            Dest::Beside { point, .. } => Some(point),
        };
        if own == goal {
            let entry = match to {
                Dest::Point(p) => Entry { at: self.nodes[p as usize].at, point: Some(p) },
                Dest::Character { at, .. } | Dest::Beside { at, .. } => Entry { at, point: None },
            };
            let first = own.filter(|_| entry.point.is_none() && !self.straight(at, entry.at)).map(|p| Entry { at: self.nodes[p as usize].at, point: Some(p) });
            return Ok((Route { entries: first.into_iter().chain(std::iter::once(entry)).collect(), dropped: None }, Found::default()));
        }
        let own = own.ok_or(NoRoute::NoStart)?;
        let goal = goal.ok_or(NoRoute::NoGoal)?;
        if !self.joined(Some(own), Some(goal)) {
            return Err(NoRoute::Unreachable);
        }
        let target = match to {
            Dest::Beside { at, point } => Goal::Beside { at, point },
            _ => Goal::Point(goal),
        };
        let found = self.search_to(Start::Temp { at, link: own }, target, within).ok_or(NoRoute::Unreachable)?;
        let n = self.nodes.len();
        let mut entries: Vec<Entry> = found.path.iter().skip(1).map(|&i| match (i as usize > n, to) {
            (true, Dest::Beside { at, .. }) => Entry { at, point: None },
            _ => Entry { at: self.nodes[i as usize].at, point: Some(i) },
        }).collect();
        let mut dropped = None;
        if entries.len() >= 2 && entries[0].point.is_none_or(|p| !special(self.nodes[p as usize].kind) && self.pad_entry(p).is_none()) {
            let from = Vec3::new(at.x, entries[0].at.y, at.z);
            let open = self.way_open(at, &entries[1]).unwrap_or_else(|| !corridor_blocked(from, entries[1].at, CORRIDOR, clear));
            if open && !self.crosses_plate(from, entries[1].at, next_two(&entries, 1)) {
                dropped = entries[0].point;
                entries.remove(0);
            }
        }
        Ok((Route { entries, dropped }, found))
    }

    /// FUN_000594a0 `(from, filter, route)`: a flood from point `from` through its links, the
    /// first point `accept` takes (the filter's vtable +0) and the way to it, `from` first. The
    /// search's records (FUN_00058e10's vector, DAT_004a5900) start with `from`'s; each pass goes
    /// back from the vector's last record to the first one already examined, so the points are
    /// taken a link further each pass (the points first met on the last pass, the last met
    /// first): each is offered to `accept` (`from` itself first), and when refused its links are
    /// met: a point with +0x28 bit 3 (`AVOID`) clear and bit 2 (`VALID`) set, within `within` m
    /// (3D, the filter's +0x110) of `from`, gets a record at the end the first time, the point
    /// that met it its parent (only then: 0x5960a). None when a pass ends with nothing new. The
    /// follow's point near the leader (FUN_000225d0, 12 m), the blocker's way round
    /// (FUN_00041870, 15 m) and the cover goals use it (code map).
    pub fn flood(&self, from: u32, within: f32, mut accept: impl FnMut(u32) -> bool) -> Option<Vec<u32>> {
        let n = self.nodes.len();
        if from as usize >= n {
            return None;
        }
        let origin = self.nodes[from as usize].at;
        let r2 = within * within;
        let mut recs = vec![from];
        let mut closed = vec![false];
        let mut parent: Vec<Option<u32>> = vec![None; n];
        let mut has = vec![false; n];
        has[from as usize] = true;
        loop {
            let len = recs.len();
            if closed[len - 1] {
                return None;
            }
            let mut i = len;
            while i > 0 {
                i -= 1;
                if closed[i] {
                    break;
                }
                let p = recs[i];
                if accept(p) {
                    let mut path = vec![p];
                    let mut at = p;
                    while let Some(q) = parent[at as usize] {
                        path.push(q);
                        at = q;
                        if path.len() > n {
                            break;
                        }
                    }
                    path.reverse();
                    return Some(path);
                }
                for &k in &self.nodes[p as usize].links {
                    let node = &self.nodes[k as usize];
                    if node.state & AVOID == 0 && node.state & VALID != 0 && node.at.distance_squared(origin) <= r2 && !has[k as usize] {
                        has[k as usize] = true;
                        parent[k as usize] = Some(p);
                        recs.push(k);
                        closed.push(false);
                    }
                }
                closed[i] = true;
            }
        }
    }

    /// FUN_0004bbd0 `(place in EAX, dir, cos, length, route, filter)`, FUN_0004bb70 and FUN_0004ba00:
    /// the link walk. A route (its entries, the game's brain+0x930 emptied first) of the first link
    /// at each step that lies in a cone round `dir`, until the legs added up pass `length`:
    ///  - the place has no point: no route (returns before the route is reset);
    ///  - with the place's own position (`Place::own`, a character's) the walk's origin is that
    ///    position, and the place's point is the first entry if it passes the test below (a point
    ///    off the cone isn't an entry, but its links are still walked); without it the origin is
    ///    the point's position and the point isn't an entry;
    ///  - at each step the current point's links are looked through in their order
    ///    (FUN_0004bb70: the point's +0x2c list) for the first that passes: the origin never moves,
    ///    so the whole route is held to the cone from where it started, not from each point;
    ///  - the leg is the 3D distance between the two points, and the walk is over when the total is
    ///    **over** `length` (the last leg may carry it past): so the first leg from the character
    ///    to the first point isn't counted, and a route is at least `length` long point to point;
    ///  - none passes at some step: no route (the route reset).
    ///
    /// A link passes (FUN_0004ba00) when the point isn't one of the route's already (the same point
    /// or the same position, each coordinate's square within 1e-10: FUN_00058bc0), the `filter`
    /// (none in any caller) takes it, it is valid (+0x28 bit 2) and not avoided (bit 3), its
    /// direction from the origin across (x, z) is longer than 0 and the unit vector of it dotted
    /// with `dir` (x and z of it only: `dir.y` is multiplied by 0, and `dir` is not normalised, so
    /// a `dir` shorter than 1 narrows the cone and a longer one widens it) is over `cos`.
    /// ATTACK_FALLBACK passes `dir` = me - target (so the cone is cos^-1 (0.6 / its length across)
    /// round the way away: 53 degrees at 1 m, wider farther), MOVE_BACK a unit vector behind the
    /// character, MOVE_LATERAL one across, each with 0.6 and the length 7 (the brain's +0x4f4
    /// default; MOVE_LATERAL's draw sets it to 3). The global the game checks first (0x3bc930) is 1
    /// in the binary and nothing writes it.
    pub fn away(&self, place: Place, dir: Vec3, cos: f32, length: f32, filter: Option<&dyn Fn(u32) -> bool>) -> Option<Vec<Entry>> {
        let start = place.point.filter(|&p| (p as usize) < self.nodes.len())?;
        let origin = if place.own { place.at } else { self.nodes[start as usize].at };
        let mut route: Vec<u32> = vec![];
        if place.own && self.away_passes(start, origin, dir, cos, &route, filter) {
            route.push(start);
        }
        let (mut here, mut total) = (start, 0.0f32);
        loop {
            let next = self.nodes[here as usize].links.iter().copied().find(|&k| self.away_passes(k, origin, dir, cos, &route, filter))?;
            route.push(next);
            total += self.nodes[next as usize].at.distance(self.nodes[here as usize].at);
            here = next;
            if total > length {
                return Some(route.iter().map(|&p| Entry { at: self.nodes[p as usize].at, point: Some(p) }).collect());
            }
        }
    }

    /// FUN_0004ba00: whether point `k` may be the link walk's next entry from `origin` (see
    /// `away`). Never a pad's entry (#858, Reloaded's own: a walk back or to the side keeps off
    /// a teleporter pad, which would warp it across the map).
    fn away_passes(&self, k: u32, origin: Vec3, dir: Vec3, cos: f32, route: &[u32], filter: Option<&dyn Fn(u32) -> bool>) -> bool {
        let n = &self.nodes[k as usize];
        // (FUN_00058bc0: the same point, or a place within 1e-10 on every coordinate squared)
        let on_route = |&p: &u32| p == k || {
            let d = self.nodes[p as usize].at - n.at;
            d.x * d.x <= SAME_PLACE && d.y * d.y <= SAME_PLACE && d.z * d.z <= SAME_PLACE
        };
        if route.iter().any(on_route) || !filter.is_none_or(|f| f(k)) || n.state & VALID == 0 || n.state & AVOID != 0 || self.pad_entry(k).is_some() {
            return false;
        }
        let across = Vec2::new(n.at.x - origin.x, n.at.z - origin.z);
        let l2 = across.length_squared();
        l2 > 0.0 && (across.x * dir.x + across.y * dir.z) / l2.sqrt() > cos
    }
}

/// FUN_00058bc0's tolerance ([0x3a519c], 1e-10): two places are the same when each coordinate's
/// squared difference is within it.
const SAME_PLACE: f32 = 1e-10;

/// A waypoint trigger (`<h_10ecb459>`, vtable 0x395e20) as its parser 0x202af0 reads it after the
/// base's: `world-point` (h_0fe604ae, through FUN_000ee560: the point's handle +0x40, the point
/// +0x44), `set-valid` (h_e77cb64e, +0x48) and h_06d92de9 (+0x4c). -1 is "leave it"; a trigger
/// without a number keeps -1 (the constructor's isn't read; every one in the data has both).
/// The tutorial has 62, 31 of them with a world-point; sdm_e34 16; e34 21. Its OPERATE (the
/// handler 0x202c50) is `Graph::waypoint`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaypointTrigger {
    pub point: u32,
    pub valid: i64,
    pub claim: i64,
}

impl WaypointTrigger {
    /// The class's element.
    pub const TAG: u32 = 0x10EC_B459;

    /// Trigger `t`'s, if it's a waypoint trigger.
    pub fn of(t: &Trigger) -> Option<WaypointTrigger> {
        if t.tag != Self::TAG {
            return None;
        }
        let e = &t.element;
        let int = |k: u32| e.attr(k).and_then(|v| v.as_i64().or(v.as_f32().map(|f| f as i64))).unwrap_or(-1);
        Some(WaypointTrigger {
            point: e.attr(h("world-point")).and_then(|v| v.as_hash()).filter(|&n| n != h("")).unwrap_or(0),
            valid: int(h("set-valid")),
            claim: int(0x06D9_2DE9),
        })
    }
}

impl Graph {
    /// The waypoint triggers that act as the level starts, applied as bf_play's trigger runtime
    /// applies them in its first frame: each enabled one's entries on its own FIRST_UPDATE (signal
    /// 13 with its iD, FUN_001fe660) whose action is OPERATE. For bf_level's route dump, which
    /// runs no triggers. The points they changed, and how.
    pub fn level_start(&mut self, triggers: &[Trigger]) -> Vec<(u32, Waypoint)> {
        let mut out = vec![];
        for t in triggers.iter().filter(|t| t.enabled && !t.dead) {
            let Some(w) = WaypointTrigger::of(t) else { continue };
            let acts = t.entries.iter().any(|e| e.signal == sig::FIRST_UPDATE && e.match_id == t.id && e.limit > 0 && e.action == act::OPERATE);
            if let (true, Some(i)) = (acts, self.find(w.point)) {
                let did = self.waypoint(i, w.valid, w.claim);
                if did != Waypoint::None {
                    out.push((i, did));
                }
            }
        }
        out
    }
}

/// What a waypoint trigger's OPERATE did (`Graph::waypoint`), for the log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Waypoint {
    None,
    Claim,
    /// `VALID` set (true) or cleared
    Valid(bool),
    /// a cover point's +0x64 bit 5 (not the graph's)
    Cover(bool),
    /// kind 0x13's byte or a save point's world call: not kept
    Other(u8),
}

/// The patch's reach (m, 3D): the longest link it adds (#850). FUN_00059f70's radius for a place
/// with no point (its callers pass 20 m): the game's own reach into the graph from a place it has
/// to join, which is what a start point off the graph is. (The levels' own links are shorter, 90%
/// of them under 5.4-12.2 m by level, #720's survey; at 12.2 m mp7's start_point4, 12.6 m from its
/// nearest point, stayed off.)
pub const PATCH_REACH: f32 = 20.0;
/// The most links the patch makes from one point: FUN_00059f70's 6, the game's own way into the
/// graph for a place with no point (a temporary linked to the first 6 points by distance within
/// 20 m, each in sight). The game's looks at those 6 alone; the patch looks on past a refused one
/// until it has made 6 or has none left within reach (Reloaded's own: a point by a wall would
/// otherwise get none).
pub const PATCH_LINKS: usize = 6;
/// The least angle (degrees, 3D) between two links the patch makes from one point: FUN_00059f70
/// passes over a point within 25 degrees (FUN_0005a6e0's angle) of a link its temporary has made.
pub const PATCH_SPREAD: f32 = 25.0;

/// A link the patch added (#850): the point it was made from (off the big component then), the
/// point it goes to (on it, or with `pieces` in another piece off it), the length (m, 3D), the round
/// that made it (1: into the big component as the prune left it; after it, into a piece the round
/// before joined to it, or one of the second step's), which ways it added: `from` -> `to` (`out`),
/// `to` -> `from` (`back`), each where the test passed it and the graph hadn't it; and whether the
/// second step made it, between two pieces off the big component (`pieces`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatchLink {
    pub from: u32,
    pub to: u32,
    pub length: f32,
    pub round: u32,
    pub out: bool,
    pub back: bool,
    pub pieces: bool,
}

/// A point the patch left off the big component (#850): the nearest point of the big component as
/// the patch left it (its node, its distance, 3D; None when it has no listed point), and the
/// nearest of the links into it the test refused the point, with why and whether it was the way
/// into the point (None: no point of it ever came within `PATCH_REACH`).
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    pub point: u32,
    pub nearest: Option<(u32, f32)>,
    pub refused: Option<(u32, f32, String, bool)>,
}

/// What the patch did (`Graph::patch`, #850), for BF_ROUTE_LOG.
#[derive(Clone, Debug, Default)]
pub struct Patch {
    /// the weak components' sizes before it, the largest first (`Graph::components`, as #850's
    /// leads count them)
    pub before: Vec<usize>,
    /// the big component's size before it: the largest strong one (`Graph::strong`), which it
    /// joins the other points to
    pub big: usize,
    /// the big component has no plain world point: no walk graph to join, nothing done (mp4's data;
    /// bf_play gives it a walk grid first since #851, `walk_grid`)
    pub skipped: bool,
    /// the links added, in the order made
    pub links: Vec<PatchLink>,
    /// every link the test refused: from, to, the length (m, 3D) and why (BF_ROUTE_LOG=2)
    pub refusals: Vec<(u32, u32, f32, String)>,
    /// the points still off the big component at the end
    pub left: Vec<Left>,
    /// the rounds run (the last joined nothing)
    pub rounds: u32,
}

/// One of the data's links the arenas' patch leaves out (#850, `Graph::prune`): the point it goes
/// from and the one it goes to (one way, as the data stores it), its length (m, 3D) and why the test
/// refused it.
#[derive(Clone, Debug, PartialEq)]
pub struct Dropped {
    pub from: u32,
    pub to: u32,
    pub length: f32,
    pub why: String,
}

/// Whether a point takes part in the arenas' patch (#850, `Graph::prune`, `Graph::patch`): a listed
/// point (`listed`: not a patrol point, which has no links and is walked as a chain) of a kind the
/// factory makes.
pub fn joins(node: &Node) -> bool {
    node.kind != 0xff && listed(node.kind)
}

impl Graph {
    /// The graph's weak components (its links taken both ways, as #850's leads count them): each
    /// node's component, numbered by size (0 the largest; of two as large, the one whose first node
    /// comes first), and the sizes in that order. A point with no link in or out is one of its own.
    pub fn components(&self) -> (Vec<u32>, Vec<usize>) {
        let n = self.nodes.len();
        // (a union-find whose root is always the set's lowest node)
        fn root(up: &mut [u32], mut i: u32) -> u32 {
            while up[i as usize] != i {
                up[i as usize] = up[up[i as usize] as usize];
                i = up[i as usize];
            }
            i
        }
        let mut up: Vec<u32> = (0..n as u32).collect();
        for (i, node) in self.nodes.iter().enumerate() {
            for &k in &node.links {
                let (a, b) = (root(&mut up, i as u32), root(&mut up, k));
                if a != b {
                    up[a.max(b) as usize] = a.min(b);
                }
            }
        }
        let roots: Vec<u32> = (0..n as u32).map(|i| root(&mut up, i)).collect();
        let mut size = vec![0usize; n];
        for &r in &roots {
            size[r as usize] += 1;
        }
        let mut order: Vec<u32> = (0..n as u32).filter(|&i| roots[i as usize] == i).collect();
        order.sort_by(|&a, &b| size[b as usize].cmp(&size[a as usize]).then(a.cmp(&b)));
        let mut number = vec![0u32; n];
        for (k, &r) in order.iter().enumerate() {
            number[r as usize] = k as u32;
        }
        (roots.iter().map(|&r| number[r as usize]).collect(), order.iter().map(|&r| size[r as usize]).collect())
    }

    /// The graph's strong components (its links as stored, one way, as the search follows them): each
    /// node's component, numbered by size (0 the largest; of two as large, the one whose lowest node
    /// comes first), and the sizes in that order. Two points are in one when a route goes from each
    /// to the other; mp2's data has 19 points (the ground round start_point6) that its eleven one-way
    /// links leave off the largest: 18 with routes out and none in, one the other way round.
    /// A made graph's (#720) were worked out as it was made.
    pub fn strong(&self) -> (Vec<u32>, Vec<usize>) {
        match &self.made {
            Some(m) => m.strong.clone(),
            None => strong_of(self.nodes.len(), |v| &self.nodes[v].links),
        }
    }

    /// Whether the graph has a walk graph for the arenas' patch to work on (#850): its big component,
    /// the largest strong one (`strong`), has a plain world point (kind 0). mp4's 25 points are
    /// start, cover and direction points, and it has none: bf_play makes it one from the ground
    /// (#851, `walk_grid`).
    pub fn walk_graph(&self) -> bool {
        let (strong, _) = self.strong();
        self.nodes.iter().zip(&strong).any(|(node, &c)| c == 0 && node.kind == kind::WORLD)
    }

    /// The deathmatch arenas' first step (#850, Reloaded's own): the data's links between two points
    /// that take part (`joins`) and that `test` refuses, left out of the graph, one way at a time as
    /// the data stores them (the level's data isn't changed, only this graph built from it); what it
    /// left out, in the nodes' order and each node's links' order. The game never walks an arena's
    /// points, and some of their links can't be walked: they run off a ledge, meet a rock, or end in
    /// the air (mp8's grids over its two pits; viewer/docs/nav/graph.md). A route over one falls or
    /// stalls. `patch` then joins what this cuts off. (Before #858 the data's links between two
    /// teleporter pads' points were tested here as walks across a gap and left out; since, bf_play
    /// takes them out first and they come back as the pads' warps, `add_pads`.)
    pub fn prune(&mut self, mut test: impl FnMut(&Node, &Node) -> Result<(), String>) -> Vec<Dropped> {
        let mut out = vec![];
        for i in 0..self.nodes.len() {
            if !joins(&self.nodes[i]) {
                continue;
            }
            let mut keep = Vec::with_capacity(self.nodes[i].links.len());
            for &k in &self.nodes[i].links {
                let (from, to) = (&self.nodes[i], &self.nodes[k as usize]);
                match joins(to).then(|| test(from, to)) {
                    Some(Err(why)) => out.push(Dropped { from: i as u32, to: k, length: from.at.distance(to.at), why }),
                    _ => keep.push(k),
                }
            }
            self.nodes[i].links = keep;
        }
        out
    }

    /// The deathmatch arenas' patch (#850, Reloaded's own: the game never walks their points, there
    /// being no AI in a deathmatch, and they leave start points and whole pieces off the big
    /// component; viewer/docs/nav/graph.md): the points off the big component linked into it where
    /// `test` says a character can walk the link (bf_play's play_nav.rs `walkable`, on the level's
    /// own collision: nothing of it is in the data), each way on its own, as the test walks a link
    /// one way and the search follows links one way. The big component is the largest strong one
    /// (`strong`'s 0: the points a route reaches from any of them and back), so a piece the data's
    /// one-way links only lead out of is joined too.
    ///
    /// It runs in rounds. Each point off the big component, in the nodes' order, takes the points
    /// the round links to (the big component's in the first round; after it, those the round before
    /// brought into it) within PATCH_REACH, nearest first (of two as near, the first node), and
    /// links to each, and from each, as far as `test` passes the link (a way the graph has already,
    /// or one tested before, isn't tested), up to PATCH_LINKS points from it in all and none within
    /// PATCH_SPREAD of one it linked: FUN_00059f70's rule for a temporary point, which takes a place
    /// with no point into the graph. After a round the big component is found again, so a piece
    /// that only reaches another piece joins through it. When a round brings in nothing, the second
    /// step (Reloaded's own) takes the pieces still off it: each point of them links by the same rule
    /// to the points of the other pieces off it, so a start point joins the ground round it where
    /// that ground has no way into the big component, and two pieces that each have a way one way
    /// only, one in and one out, join it through each other. What that brings in, the first step
    /// takes on from; it all ends when neither adds a link. Only listed points take part (`listed`:
    /// no patrol points, which have no links and are walked as chains). A graph whose big component
    /// has no plain world point (kind 0) has no walk graph to join: nothing is done
    /// (`Patch::skipped`; mp4's data, which bf_play gives a walk grid first since #851, `walk_grid`).
    pub fn patch(&mut self, mut test: impl FnMut(&Node, &Node) -> Result<(), String>) -> Patch {
        let before = self.components().1;
        let n = self.nodes.len();
        let mut out = Patch { before, ..Default::default() };
        let (strong, sizes) = self.strong();
        out.big = sizes.first().copied().unwrap_or(0);
        let Some(root) = (0..n).find(|&i| strong[i] == 0) else { return out };
        let mut main: Vec<bool> = strong.iter().map(|&c| c == 0).collect();
        if !self.nodes.iter().zip(&main).any(|(node, &m)| m && node.kind == kind::WORLD) {
            out.skipped = true;
            return out;
        }
        let ends = |main: &[bool], nodes: &[Node]| -> Vec<u32> { (0..n as u32).filter(|&i| main[i as usize] && joins(&nodes[i as usize])).collect() };
        let mut fresh = ends(&main, &self.nodes);
        // (the points each point has linked, as directions, for the spread; the nearest refusal;
        // the ways tested, from and to)
        let mut made: Vec<Vec<Vec3>> = vec![vec![]; n];
        let mut refused: Vec<Option<(u32, f32, String, bool)>> = vec![None; n];
        let mut tested: HashSet<(u32, u32)> = HashSet::new();
        // (the candidates within reach of point p, nearest first)
        let within = |nodes: &[Node], p: usize, of: &mut dyn Iterator<Item = u32>| -> Vec<(f32, u32)> {
            let at = nodes[p].at;
            let mut near: Vec<(f32, u32)> = of.map(|q| (nodes[q as usize].at.distance(at), q)).filter(|&(d, _)| d <= PATCH_REACH).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            near
        };
        loop {
            // (the first step: into the big component, a round at a time)
            while !fresh.is_empty() {
                out.rounds += 1;
                for p in 0..n {
                    if main[p] || !joins(&self.nodes[p]) {
                        continue;
                    }
                    let near = within(&self.nodes, p, &mut fresh.iter().copied());
                    self.link_from(p, &near, false, (&mut made[p], &mut refused[p]), &mut tested, &mut out, &mut test);
                }
                // (the big component found again: the one the first's points are in)
                let (strong, _) = self.strong();
                let now: Vec<bool> = strong.iter().map(|&c| c == strong[root]).collect();
                fresh = (0..n as u32).filter(|&i| now[i as usize] && !main[i as usize] && joins(&self.nodes[i as usize])).collect();
                main = now;
            }
            // (the second step: the pieces off it, each point to the points of the others)
            let (strong, _) = self.strong();
            let off: Vec<u32> = (0..n as u32).filter(|&i| !main[i as usize] && joins(&self.nodes[i as usize])).collect();
            let links = out.links.len();
            out.rounds += 1;
            for &p in &off {
                let p = p as usize;
                let near = within(&self.nodes, p, &mut off.iter().copied().filter(|&q| strong[q as usize] != strong[p]));
                self.link_from(p, &near, true, (&mut made[p], &mut refused[p]), &mut tested, &mut out, &mut test);
            }
            if out.links.len() == links {
                out.rounds -= 1;
                break;
            }
            let (strong, _) = self.strong();
            let now: Vec<bool> = strong.iter().map(|&c| c == strong[root]).collect();
            fresh = (0..n as u32).filter(|&i| now[i as usize] && !main[i as usize] && joins(&self.nodes[i as usize])).collect();
            main = now;
        }
        let ends = ends(&main, &self.nodes);
        for p in (0..n).filter(|&p| !main[p] && joins(&self.nodes[p])) {
            let at = self.nodes[p].at;
            let nearest = ends.iter().map(|&q| (q, self.nodes[q as usize].at.distance(at))).min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
            out.left.push(Left { point: p as u32, nearest, refused: refused[p].take() });
        }
        out
    }

    /// One point's links in the patch (#850, `patch`): from point `p` to the candidates `near`
    /// (distance, node; nearest first), FUN_00059f70's rule: each way the graph hasn't, and that
    /// wasn't tested before (`tested`, from and to), tested on its own and added where `test` passes
    /// it, a candidate taken when a way of it is added; up to PATCH_LINKS points in all (`made`, the
    /// directions linked), none within PATCH_SPREAD of one linked. The nearest refusal into the big
    /// component is kept for the point (`refused`: the point, the distance, why, whether it was the
    /// way into `p`; the second step's, between pieces off it, aren't why it's off it), and every
    /// refusal and link goes to `out` (`pieces`: the second step's).
    #[allow(clippy::too_many_arguments)]
    fn link_from(&mut self, p: usize, near: &[(f32, u32)], pieces: bool, (made, refused): (&mut Vec<Vec3>, &mut Option<(u32, f32, String, bool)>),
                 tested: &mut HashSet<(u32, u32)>, out: &mut Patch, test: &mut impl FnMut(&Node, &Node) -> Result<(), String>) {
        let (at, spread) = (self.nodes[p].at, PATCH_SPREAD.to_radians());
        for &(d, q) in near {
            if made.len() >= PATCH_LINKS {
                break;
            }
            let dir = self.nodes[q as usize].at - at;
            if made.iter().any(|m| m.angle_between(dir) < spread) {
                continue;
            }
            // (each way the graph hasn't, tested on its own; a link of the data's kept as it is)
            let mut added = [false; 2];
            for (k, (a, b)) in [(p, q as usize), (q as usize, p)].into_iter().enumerate() {
                if self.nodes[a].links.contains(&(b as u32)) || !tested.insert((a as u32, b as u32)) {
                    continue;
                }
                match test(&self.nodes[a], &self.nodes[b]) {
                    Ok(()) => {
                        self.nodes[a].links.push(b as u32);
                        added[k] = true;
                    }
                    Err(why) => {
                        if !pieces && refused.as_ref().is_none_or(|r| d < r.1) {
                            *refused = Some((q, d, why.clone(), k == 1));
                        }
                        out.refusals.push((a as u32, b as u32, d, why));
                    }
                }
            }
            if added.contains(&true) {
                made.push(dir);
                out.links.push(PatchLink { from: p as u32, to: q, length: d, round: out.rounds, out: added[0], back: added[1], pieces });
            }
        }
    }

}

/// The strong components of `n` nodes whose links (one way, by node) `links` gives (`Graph::strong`'s,
/// and since #851 a walk grid's, `walk_grid`): each node's component, numbered by size (0 the
/// largest; of two as large, the one whose lowest node comes first), and the sizes in that order.
pub(super) fn strong_of<'a>(n: usize, links: impl Fn(usize) -> &'a [u32]) -> (Vec<u32>, Vec<usize>) {
    // (Kosaraju's: the order each node is finished in along the links, then the components
    // along the links reversed, latest finished first)
    let mut order = Vec::with_capacity(n);
    let mut seen = vec![false; n];
    for s in 0..n {
        if seen[s] {
            continue;
        }
        seen[s] = true;
        let mut stack = vec![(s, 0usize)];
        while let Some(top) = stack.last_mut() {
            let (v, k) = *top;
            if let Some(&w) = links(v).get(k) {
                top.1 += 1;
                if !seen[w as usize] {
                    seen[w as usize] = true;
                    stack.push((w as usize, 0));
                }
            } else {
                order.push(v);
                stack.pop();
            }
        }
    }
    let mut back = vec![vec![]; n];
    for v in 0..n {
        for &w in links(v) {
            back[w as usize].push(v);
        }
    }
    let mut raw = vec![u32::MAX; n];
    let mut found: Vec<(usize, usize)> = vec![];
    for &s in order.iter().rev() {
        if raw[s] != u32::MAX {
            continue;
        }
        let c = found.len() as u32;
        raw[s] = c;
        let (mut stack, mut size, mut low) = (vec![s], 0, s);
        while let Some(v) = stack.pop() {
            size += 1;
            low = low.min(v);
            for &w in &back[v] {
                if raw[w] == u32::MAX {
                    raw[w] = c;
                    stack.push(w);
                }
            }
        }
        found.push((size, low));
    }
    let mut by: Vec<u32> = (0..found.len() as u32).collect();
    by.sort_by(|&a, &b| found[b as usize].0.cmp(&found[a as usize].0).then(found[a as usize].1.cmp(&found[b as usize].1)));
    let mut number = vec![0u32; found.len()];
    for (k, &c) in by.iter().enumerate() {
        number[c as usize] = k as u32;
    }
    (raw.iter().map(|&c| number[c as usize]).collect(), by.iter().map(|&c| found[c as usize].0).collect())
}

/// The eight nodes round a walk grid's node that its points link to (#851, `walk_grid`), in turn
/// round from +x: the four along the axes, one spacing off, and the four on the diagonals.
const GRID_NEIGHBOURS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// A point of a walk grid (#851, `walk_grid`; Reloaded's own): its grid node (i, j), its place on the
/// ground's plane, (x, z) = (i, j) x the grid's spacing, and the floor's height there. A node has a
/// point for each floor reached on it (two where one floor lies over another, more than the grid's
/// `same` apart). `seed`: a start point's landing made it, or came to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridPoint {
    pub node: (i32, i32),
    pub at: Vec2,
    pub floor: f32,
    pub seed: bool,
}

/// A walk grid made from the ground (#851, `walk_grid`): its points and their links, one way each as
/// the search follows links (indices into `points`, in the order made), and what making it did: the
/// ground followed to a node (`landings`) and how often that found no way there (`no_way`), the links
/// tested (`tests`) and each one refused (`refusals`: from and to, each its place and floor, (x, the
/// floor, z), and why), how many points it left out (in no piece it keeps) and whether it stopped at
/// the most points it may make (`full`).
#[derive(Clone, Debug, Default)]
pub struct WalkGrid {
    pub points: Vec<GridPoint>,
    pub links: Vec<(u32, u32)>,
    pub landings: usize,
    pub no_way: usize,
    pub tests: usize,
    pub refusals: Vec<(Vec3, Vec3, String)>,
    pub left_out: usize,
    pub full: bool,
}

/// The most threads a walk grid's tests run on (#851, `walk_grid`), and the parts of a made map's graph
/// (#720, walk_field.rs): mp4's 8,000 tests take 1.7 s on one (bf_play's play_nav.rs `walkable` with
/// the body's walk, a debug build with optimisations, on this machine's i5-13600KF), and the machine
/// runs other work beside it. Reloaded's own.
const GRID_THREADS: usize = 8;
/// A wave of fewer tests than this is tested on the caller's thread (#851, `each`), and so are fewer of
/// a made map's links (#720): a thread costs more than a few tests do. Reloaded's own.
pub(super) const GRID_ALONE: usize = 64;

/// A walk graph made from the ground, where a level's data has none (#851: mp4, The Bush, whose 25
/// points are start, cover and direction points with 6 links among them; Reloaded's own, the game
/// making no points while a level runs). Points on a square grid of `spacing` m on the ground's plane
/// (x, z) within `bounds`, flooded from `seeds` (places on the ground and their floors: the start
/// points'): each seed lands on the four nodes round it, the nearest first (`land`: where the ground
/// followed from the seed to the node puts the feet, None for no way there), and each point made links
/// to the points of the eight nodes round its own (`GRID_NEIGHBOURS`): the ground followed there
/// (`land`), the point of that node on a floor within `same` of where it lands taken (its own floor),
/// or a new one made at the landing, and the link tested one way (`test`: from a place and its floor to
/// another), made where the test passes, the new point kept only then; a point is linked out once,
/// first made first linked, so each way between two points is tested once, from its own end. The flood
/// ends when nothing new is reached, or at `most` points (`full`).
///
/// It goes a wave at a time, the points the last wave made: their landings and tests on up to
/// GRID_THREADS threads (`each`), each against the points made before the wave, then taken in the
/// order a flood on one thread takes them (each point in turn, its neighbours in turn), a point the
/// wave made since being taken where that flood would take it (its link tested again on its floor
/// where the landing's differs): the grid is that flood's, whatever the threads do.
///
/// What it keeps are the pieces a route can use (the strong components, `strong_of`: the points a
/// route reaches from any of them and back): the largest, and any other of two points or more with a
/// seed's point in it (a start point's ground that the largest only reaches one way, which the arenas'
/// patch then joins as it joins a level's pieces, `Graph::patch`). The rest are left out: points with
/// a way in and none back out (down a drop the test passes one way), where a character's own point
/// (FUN_0014f860: the nearest valid point of all, beyond 20 m, FUN_000ab260) would be a dead end, and
/// a seed's lone point no link leaves (a node the body can't stand on).
pub fn walk_grid(spacing: f32, (lo, hi): (Vec2, Vec2), seeds: &[(Vec2, f32)], same: f32, most: usize,
                 land: impl Fn((Vec2, f32), Vec2) -> Option<f32> + Sync,
                 test: impl Fn((Vec2, f32), (Vec2, f32)) -> Result<(), String> + Sync) -> WalkGrid {
    let place = |(i, j): (i32, i32)| Vec2::new(i as f32 * spacing, j as f32 * spacing);
    let inside = |p: Vec2| p.cmpge(lo).all() && p.cmple(hi).all();
    let mut out = WalkGrid::default();
    let mut on: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    // (node n's point on a floor within `same` of f)
    let found = |points: &[GridPoint], on: &HashMap<(i32, i32), Vec<u32>>, n: (i32, i32), f: f32| {
        on.get(&n).and_then(|ks| ks.iter().copied().find(|&k| (points[k as usize].floor - f).abs() <= same))
    };
    // (a new point, linked out in the next wave; none past `most`)
    let add = |out: &mut WalkGrid, on: &mut HashMap<(i32, i32), Vec<u32>>, node: (i32, i32), floor: f32, seed: bool| {
        if out.points.len() >= most {
            out.full = true;
            return None;
        }
        let k = out.points.len() as u32;
        out.points.push(GridPoint { node, at: place(node), floor, seed });
        on.entry(node).or_default().push(k);
        Some(k)
    };
    for &(p, f) in seeds {
        let (i, j) = ((p.x / spacing).floor() as i32, (p.y / spacing).floor() as i32);
        let mut round = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
        round.sort_by(|a, b| place(*a).distance(p).total_cmp(&place(*b).distance(p)));
        for n in round.into_iter().filter(|&n| inside(place(n))) {
            out.landings += 1;
            let Some(fl) = land((p, f), place(n)) else {
                out.no_way += 1;
                continue;
            };
            match found(&out.points, &on, n, fl) {
                Some(k) => out.points[k as usize].seed = true,
                None => {
                    add(&mut out, &mut on, n, fl, true);
                }
            }
        }
    }
    let mut first = 0;
    while first < out.points.len() {
        let wave = first..out.points.len();
        first = out.points.len();
        let jobs: Vec<(u32, (i32, i32))> = wave.flat_map(|k| {
            let node = out.points[k].node;
            GRID_NEIGHBOURS.iter().map(move |&(di, dj)| (k as u32, (node.0 + di, node.1 + dj)))
        }).filter(|&(_, n)| inside(place(n))).collect();
        // (each job's landing, and its test against the points made before the wave)
        let done = {
            let (points, on) = (&out.points, &on);
            each(jobs.len(), GRID_ALONE, |j| {
                let (k, n) = jobs[j];
                let p = points[k as usize];
                let fl = land((p.at, p.floor), place(n))?;
                let floor = found(points, on, n, fl).map_or(fl, |q| points[q as usize].floor);
                Some((fl, floor, test((p.at, p.floor), (place(n), floor))))
            })
        };
        // (taken as one thread's flood takes them)
        for (&(k, n), job) in jobs.iter().zip(done) {
            out.landings += 1;
            let Some((fl, tested, verdict)) = job else {
                out.no_way += 1;
                continue;
            };
            let p = out.points[k as usize];
            let q = found(&out.points, &on, n, fl);
            let floor = q.map_or(fl, |q| out.points[q as usize].floor);
            let verdict = if floor.to_bits() == tested.to_bits() { verdict } else { test((p.at, p.floor), (place(n), floor)) };
            out.tests += 1;
            if let Err(why) = verdict {
                out.refusals.push((Vec3::new(p.at.x, p.floor, p.at.y), Vec3::new(place(n).x, floor, place(n).y), why));
                continue;
            }
            if let Some(q) = q.or_else(|| add(&mut out, &mut on, n, floor, false)) {
                out.links.push((k, q));
            }
        }
    }
    // (the pieces kept: the largest, and the others of two or more with a seed's point)
    let n = out.points.len();
    let mut from: Vec<Vec<u32>> = vec![vec![]; n];
    for &(a, b) in &out.links {
        from[a as usize].push(b);
    }
    let (piece, sizes) = strong_of(n, |v| &from[v]);
    let mut keep: Vec<bool> = (0..sizes.len()).map(|c| c == 0).collect();
    for (k, p) in out.points.iter().enumerate() {
        let c = piece[k] as usize;
        if p.seed && sizes[c] >= 2 {
            keep[c] = true;
        }
    }
    let mut index = vec![u32::MAX; n];
    let mut kept = Vec::with_capacity(n);
    for (k, p) in out.points.iter().enumerate() {
        if keep[piece[k] as usize] {
            index[k] = kept.len() as u32;
            kept.push(*p);
        }
    }
    out.left_out = n - kept.len();
    out.points = kept;
    out.links = out.links.iter().map(|&(a, b)| (index[a as usize], index[b as usize])).filter(|&(a, b)| a != u32::MAX && b != u32::MAX).collect();
    out
}

/// `work` done for each of 0..n, its results in that order (#851, `walk_grid`'s waves; #720, the parts
/// of a made map's graph): on up to GRID_THREADS threads, each taking the next, when there are `least`
/// or more, else here; the same either way, as `work` reads only what it's given (play_editor_volume.rs
/// `each` does its chunks so). `least` is the caller's to say, by what one of them takes: a link's test
/// is quick (GRID_ALONE), a made map's tile is worth a thread of its own (walk_field.rs TILES_LEAST).
pub(super) fn each<T: Send>(n: usize, least: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let threads = std::thread::available_parallelism().map_or(4, |t| t.get()).clamp(1, GRID_THREADS).min(n);
    if n < least || threads <= 1 {
        return (0..n).map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let mut out: Vec<Option<T>> = (0..n).map(|_| None).collect();
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut mine = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                mine.push((i, work(i)));
            }
            mine
        })).collect();
        for w in workers {
            // (a worker that stopped stops this, as the work would have here)
            for (i, r) in w.join().unwrap_or_else(|e| std::panic::resume_unwind(e)) {
                out[i] = Some(r);
            }
        }
    });
    out.into_iter().map(|r| r.expect("every job taken by a worker")).collect()
}

/// Whether a walk that reaches point `at` on its way on to point `next` is held there for good
/// (#850, the patch's test): at a point whose own radius is over CORNER_OVER (h_e6564e8a; the mp
/// maps' start points mostly have 0.75 or 1), FUN_00026d80 takes that radius after the corner's 0.6,
/// so the corner rule runs at every update and holds the walk at the point while FUN_00026a50's
/// corridor on (`corner_blocked`, 0.8 m either side, from the point) is blocked, which by the level
/// it always is. A point without one closes to 0.6 m and goes on.
pub fn held_for_good(at: &Node, next: &Node, clear: Clear) -> bool {
    at.radius > CORNER_OVER && !special(at.kind) && corner_blocked(at.at, Some(at.at), Some(next.at), clear)
}

/// FUN_001611d0 then FUN_00059920: `v` onto the end of the heap and up while its parent's f is
/// over its own (the STL's push_heap with a "greater" compare: a min-heap on f).
fn push_heap(heap: &mut Vec<u32>, v: u32, f: impl Fn(u32) -> f32) {
    heap.push(v);
    let mut hole = heap.len() - 1;
    while hole > 0 {
        let parent = (hole - 1) / 2;
        if f(heap[parent]) <= f(v) {
            break;
        }
        heap[hole] = heap[parent];
        hole = parent;
    }
    heap[hole] = v;
}

/// FUN_00059850: the root off the heap, as the STL's pop_heap: the last element held, the root
/// moved to the end, the hole sifted down to a leaf by the smaller child (FUN_000599b0: the left
/// one only when its f is strictly under the right's), the held one pushed up from there
/// (FUN_00059920), the end dropped.
fn pop_heap(heap: &mut Vec<u32>, f: impl Fn(u32) -> f32) {
    let len = heap.len();
    if len > 1 {
        let value = heap[len - 1];
        heap[len - 1] = heap[0];
        let n = len - 1;
        let mut hole = 0;
        let mut child = 2;
        while child < n {
            if f(heap[child - 1]) < f(heap[child]) {
                child -= 1;
            }
            heap[hole] = heap[child];
            hole = child;
            child = 2 * child + 2;
        }
        if child == n {
            heap[hole] = heap[n - 1];
            hole = n - 1;
        }
        while hole > 0 {
            let parent = (hole - 1) / 2;
            if f(heap[parent]) <= f(value) {
                break;
            }
            heap[hole] = heap[parent];
            hole = parent;
        }
        heap[hole] = value;
    }
    heap.pop();
}

/// FUN_000410a0 `(half-width; EDX from, ECX to)`: whether the corridor from `a` to `b` is blocked:
/// two rays (`clear`) offset `half` either side across (in x and z), each the straight length +
/// 0.1 at most; blocked when either meets something. A length under 1.42e-14, or a way that's
/// all but straight up, casts nothing: clear. (The game's sideways offset comes out `half` long
/// whatever its first normalisation, which takes the reciprocal square root of the length, not
/// of its square: only that last test feels it.)
pub fn corridor_blocked(a: Vec3, b: Vec3, half: f32, clear: Clear) -> bool {
    let d = b - a;
    let len = d.length();
    if len <= TINY_LENGTH {
        return false;
    }
    let side = Vec2::new(d.z, -d.x);
    if side.length_squared() / len <= TINY_SIDE {
        return false;
    }
    let off = side.normalize() * half;
    let off = Vec3::new(off.x, 0.0, off.y);
    let max = len + CORRIDOR_SLACK;
    !clear(a + off, b + off, max) || !clear(a - off, b - off, max)
}

/// Whether a walk that goes on by `entries` takes teleporter pad `pad` next (#944): its entry the first of them or one of the two after it, the window `Walker::step`
/// takes a pad's warp in.
pub fn takes(entries: &[Entry], pad: &Pad) -> bool {
    entries.iter().take(3).any(|e| e.point == Some(pad.entry))
}

/// The entries a walk comes to after entry `j` of `entries`, the next two at most (#858's review:
/// `Graph::crosses_plate`'s `next`, the window `Walker::step` takes a pad's entry in).
fn next_two(entries: &[Entry], j: usize) -> &[Entry] {
    let n = entries.len();
    &entries[(j + 1).min(n)..(j + 3).min(n)]
}

/// FUN_00026a50 `(brain, point, next)`: the corner rule's test, whether the corridor from the
/// character (at `point`'s height) to `next` is blocked: two rays offset 0.8 m across, both ends
/// 0.08 m above their points, each the length + 0.001 at most. Clear without a point or a next.
fn corner_blocked(me: Vec3, point: Option<Vec3>, next: Option<Vec3>, clear: Clear) -> bool {
    let (Some(p), Some(n)) = (point, next) else { return false };
    let a = Vec3::new(me.x, p.y + CORNER_LIFT, me.z);
    let b = n + Vec3::Y * CORNER_LIFT;
    let side = Vec2::new(b.z - a.z, -(b.x - a.x));
    if side.length_squared() <= 0.0 {
        return false;
    }
    let off = side.normalize() * CORRIDOR;
    let off = Vec3::new(off.x, 0.0, off.y);
    let max = a.distance(b) + CORNER_SLACK;
    !clear(a + off, b + off, max) || !clear(a - off, b - off, max)
}

/// FUN_00025870 `(radius; EAX from, ESI to, ECX the target)`: whether the target, across, lies
/// within `r` of the line the character moved along from `from` to `to`, short of `to`'s end
/// (the projection under the move's length; behind `from` counts too, as the game has no lower
/// bound). `from` is the character's vtable +0x10 position, read as where it was at its last
/// update (inferred). ATTACK_COVER's walk back to its point passes 0.2 (bf_play's play_cover.rs).
pub fn passed(from: Vec2, to: Vec2, target: Vec2, r: f32) -> bool {
    let d = to - from;
    let len = d.length();
    let dir = if len <= PASS_STILL { Vec2::ZERO } else { d / len };
    let v = target - from;
    let along = v.dot(dir);
    if along >= len {
        return false;
    }
    let side = v.length_squared() - along * along;
    side >= 0.0 && side < r * r
}

/// A character's own world point (char+0x24c), its flags (+0x250) and timers (+0x254 the deep
/// search's, +0x258 the re-check's, +0x25c the forced refresh's), kept by `update` (FUN_0014f860):
/// a route's start, and a character destination's point.
#[derive(Clone, Copy, Debug, Default)]
pub struct OwnPoint {
    pub point: Option<u32>,
    pub flags: u32,
    pub deep: f32,
    pub check: f32,
    pub forced: f32,
    /// on a made map (#720) the graph's point nearest a character that has none of its own (`on_made`), None with one: where
    /// whoever goes to it goes, and no start for it itself, which can't walk there
    pub near: Option<u32>,
    /// where it last looked for one off the made map's ground, None on it
    pub looked: Option<Vec3>,
}

/// What `OwnPoint::update` did, for the log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OwnChange {
    /// the point picked by the near walk (one or two links on)
    Near(u32),
    /// the deeper search's (6 links), or the widest one's (10 links, the first of 6 in sight)
    Deep(u32),
    Wide(u32),
    /// FUN_0014f7a0's: the nearest valid point of all
    Far(u32),
    /// none any more: on a made map (#720) there is no point it can walk to from where it is
    Lost,
}

impl OwnPoint {
    /// +0x250 bit 0: the point is wanted (FUN_0011dfa0, the first time a place of the character
    /// is made; FUN_00017b60 at a spawn; FUN_00025730 at a route's start): only then is it kept.
    pub const WANTED: u32 = 1 << 0;
    /// +0x250 bits 1-2: the near walk runs (bit 2 set at a spawn by FUN_00017b60; bit 1 a
    /// one-frame ask, cleared at each update's end).
    pub const ASKED: u32 = 1 << 1;
    pub const WALK: u32 = 1 << 2;
    /// +0x250 bits 3-5: a frame count; the near walk goes two links on when it's 0, one else.
    pub const COUNT: u32 = 0x38;
    /// +0x250 bit 6: refresh at once once +0x25c passes 2 s (FUN_0014f7a0's pick).
    pub const FORCE: u32 = 1 << 6;

    /// A spawned character's (FUN_00017b60: +0x250 |= 1 | 4), its point not picked yet.
    pub fn spawned() -> OwnPoint {
        OwnPoint { flags: Self::WANTED | Self::WALK, ..Default::default() }
    }

    /// FUN_0014f860, one frame (`dt` s) of a living character with a brain at `at` (its position:
    /// the skeleton's origin, the hips, as the game's vtable +0x40 transform), `jumping` while
    /// its motion state is a jump's (FUN_00126a90: MT_JUMP_CROUCH, _FALL, _LAND, _LAUNCH, 20-22
    /// and 24). Not wanted: nothing. Its timers run; with no point, a forced refresh due, or its
    /// point over 20 m away (3D), FUN_0014f7a0 (`keep_near`). Else, with the walk on and not
    /// jumping: the nearest to `at` of its point and the valid points one link on (two every
    /// eighth frame, the +0x250 count at 0); when that's another point, or its height off (more
    /// than 1.5 below `at` - 0.25 or 0.5 above), and 0.25 s have passed since the last deeper
    /// search: that search instead (6 links deep from the current point, the nearest; after 1 s,
    /// and the height off by over 2.5 / 1.5: 10 links deep, the first of the 6 nearest in sight),
    /// which keeps the point when it finds none; within the 0.25 s the near walk's point is
    /// taken as it is. The count moves on and the one-frame ask clears every frame. (The game
    /// skips it all on a deathmatch arena, mode 0x120785ef: the caller's.) On a made map (#720) the
    /// point is the ground's under the feet instead (`on_made`, which alone asks `walks`).
    pub fn update(&mut self, graph: &Graph, at: Vec3, dt: f32, jumping: bool, clear: Clear, walks: Walks) -> Option<OwnChange> {
        if self.flags & Self::WANTED == 0 {
            return None;
        }
        self.deep += dt;
        self.check += dt;
        self.forced += dt;
        let mut forced = false;
        if self.flags & Self::FORCE != 0 && self.forced > OWN_FORCE_AFTER {
            self.flags &= !Self::FORCE;
            self.forced = 0.0;
            forced = true;
        }
        if let Some(made) = &graph.made {
            self.flags &= !Self::ASKED;
            return self.on_made(graph, made, at, forced, jumping, clear, walks);
        }
        let near = self.point.filter(|&p| !forced && graph.nodes[p as usize].at.distance_squared(at) <= OWN_NEAR * OWN_NEAR);
        let change = match near {
            None => self.keep_near(graph, at),
            Some(current) if self.flags & (Self::ASKED | Self::WALK) != 0 && !jumping => {
                let hops = if self.flags & Self::COUNT == 0 { 2 } else { 1 };
                let mut best = (None, f32::MAX);
                graph.nearest_near(at, current, None, hops, &mut best);
                best.0.and_then(|found| {
                    let dy = at.y - OWN_DROP - graph.nodes[found as usize].at.y;
                    let mut pick = Some(found);
                    let mut how = OwnChange::Near(found);
                    if self.check > OWN_RECHECK && (found != current || dy > OWN_UP || dy < OWN_DOWN) {
                        self.check = 0.0;
                        let wide = self.deep > OWN_DEEP_AFTER && (dy > OWN_FAR_UP || dy < OWN_FAR_DOWN);
                        if wide {
                            self.deep = 0.0;
                        }
                        let (hops, tries) = if wide { (OWN_WIDE_HOPS, OWN_TRIES) } else { (OWN_HOPS, 0) };
                        pick = graph.deeper(at, current, hops, tries, clear);
                        how = match pick {
                            Some(p) if wide => OwnChange::Wide(p),
                            Some(p) => OwnChange::Deep(p),
                            None => how,
                        };
                    }
                    let p = pick?;
                    let was = self.point;
                    self.point = Some(p);
                    (was != Some(p)).then_some(how)
                })
            }
            Some(_) => None,
        };
        // (0x14fa91: bit 1 cleared, bits 3-5 one more, the rest kept)
        let f = self.flags & !Self::ASKED;
        self.flags = ((((f & !7) + 8) ^ f) & Self::COUNT) ^ f;
        change
    }

    /// The own point on a made map (#720, Reloaded's own): the point of the floor under the feet
    /// (`Made::point_at`), which the character has a straight way to, each frame, where the game's
    /// rule above takes the nearest in 3D, there as often one behind the wall or on the next floor.
    ///
    /// Off that ground (against a wall, on a crate, on a bank too steep for a route) it is looked for again every
    /// OWN_RECHECK s, by one that stands still every MADE_AGAIN s: a point its ray meets nothing to, of the nearest floor within
    /// MADE_OFF; the one it has, within OWN_KEEP m; one in sight round it (MADE_REACH); the nearest of all, or the one it has where
    /// that is hardly farther (MADE_NEARER), within OWN_NEAR m. **Each only where it can walk there** (`walks`; one a step or two off
    /// its own part of the graph is taken for that by its ray): its routes start there, and one held on its way is put on them
    /// (bf_play's play_routes.rs `walk_held`). The first build took the nearest of all, however far off and with no way there: a
    /// hound on the ground 90 m from a tower, whose top was the only ground with points, ran for that and was put up there. With
    /// none it has no point of its own, and walks straight as on a map without a graph; what is nearest is kept for whoever
    /// comes to it (`near`). In the air of a jump it has the one it had, however far that is, till it's down again.
    #[allow(clippy::too_many_arguments)]
    fn on_made(&mut self, graph: &Graph, made: &Made, at: Vec3, forced: bool, jumping: bool, clear: Clear, walks: Walks) -> Option<OwnChange> {
        let feet = at - Vec3::Y * HIPS;
        let was = self.point;
        let aloft = jumping && was.is_some();
        if let Some(p) = made.point_at(feet).filter(|&p| graph.valid(p) && !aloft) {
            (self.point, self.near, self.looked) = (Some(p), None, None);
            return (was != Some(p)).then_some(OwnChange::Near(p));
        }
        let wait = match self.looked {
            Some(l) => self.check <= if l.distance(at) < MADE_MOVED { MADE_AGAIN } else { OWN_RECHECK },
            None => was.is_some() && self.check <= OWN_RECHECK,
        };
        if aloft || (wait && !forced) {
            return None;
        }
        (self.check, self.looked) = (0.0, Some(at));
        let off = |p: u32| graph.nodes[p as usize].at.distance(at);
        let seen = |p: u32| clear(at, graph.nodes[p as usize].at, off(p) + OWN_RAY_SLACK);
        let had = was.or(self.near);
        let mut near = None;
        self.point = graph.made_near(at, MADE_OFF, &|p| seen(p) && ((was.is_some() && graph.joined(was, Some(p))) || walks(at, p)))
            .or_else(|| was.filter(|&p| graph.valid(p) && off(p) < OWN_KEEP && walks(at, p)))
            .or_else(|| {
                let round = made.points_round(feet, MADE_REACH).into_iter().map(|p| p.0).filter(|&p| graph.valid(p) && seen(p));
                round.take(MADE_TRIES).find(|&p| walks(at, p))
            })
            .or_else(|| {
                let nearest = graph.nearest_valid(at)?;
                let had = had.filter(|&p| graph.valid(p) && off(p) < off(nearest) + MADE_NEARER);
                near = had.or(Some(nearest));
                had.into_iter().chain([nearest]).find(|&p| off(p) <= OWN_NEAR && walks(at, p))
            });
        self.near = near.filter(|_| self.point.is_none());
        (was != self.point).then(|| self.point.map_or(OwnChange::Lost, OwnChange::Near))
    }

    /// FUN_0014f7a0 (EAX the position, EBX the slot): wanted, the point is kept within 5 m of
    /// `at` (3D), else replaced by the nearest valid point of all (FUN_000ab260).
    pub fn keep_near(&mut self, graph: &Graph, at: Vec3) -> Option<OwnChange> {
        if self.flags & Self::WANTED == 0 {
            return None;
        }
        if self.point.is_some_and(|p| graph.nodes[p as usize].at.distance_squared(at) < OWN_KEEP * OWN_KEEP) {
            return None;
        }
        let was = self.point;
        self.point = graph.nearest_valid(at);
        self.point.filter(|&p| was != Some(p)).map(OwnChange::Far)
    }
}

/// A route walked (the route record, `route+0x..`, with the brain's two fields it uses: the
/// steering target brain+0x478 and the corner point brain+0x9dc), started by `Walker::start`
/// (FUN_00025730) and stepped by `Walker::step` (FUN_00026d80).
#[derive(Clone, Debug, Default)]
pub struct Walker {
    /// the entries (+4..+0xc)
    pub entries: Vec<Entry>,
    /// the current entry (+0x10), -1 none
    pub index: i32,
    /// +0x14: FUN_00025730's third argument 0 clears it (a route's end then looks round 20 m, not
    /// done)
    pub keep: bool,
    /// +0x18: the best squared distance to the current target so far (FLT_MAX at each advance;
    /// the follow's stuck handling reads it, #335)
    pub best: f32,
    /// +0x1c: seconds without progress (the follow's, #335)
    pub stuck: f32,
    /// +0x20: done (the stuck handling's: the next step resets and ends)
    pub done: bool,
    /// +0x24: the point the look-ahead skipped
    pub skipped: Option<u32>,
    /// brain+0x9dc: the point the corner rule holds the character to 0.6 m of
    pub corner: Option<u32>,
    /// brain+0x478: the steering target
    pub target: Vec3,
    /// a patrol chain's walk (GOAL_PATROL's brain+0x958, #336): what its last patrol point does
    /// (FUN_00026940); None for a route, which ends there
    pub chain: Option<ChainEnd>,
    /// the wait at a teleporter pad's entry (#858's review, Reloaded's own), for the entry it
    /// names
    pub pad: Option<PadWait>,
    /// the point the walk is held on to for the walker's body, and how far the walker was from it (m,
    /// across) at the last step it was held (#920, Reloaded's own: bf_play's play_routes.rs
    /// `hold_to_link` sets it, `step` never does; a new route keeps it, as the corner point)
    pub close: Option<(u32, f32)>,
}

/// The wait at a teleporter pad's entry (#858's review, Reloaded's own; `Walker::step`). A walk at
/// a pad's entry stands on the plate till the warp takes it (the entry's place is the plate's
/// middle), and a plate that doesn't would hold it there for good: one the pair's warp turned off
/// keeps whoever stands on it silently and stays off till one of them leaves, and once on again
/// sends a character it counted in while off no ENTER_DETECTOR (bf_play's
/// play_triggers.rs `occupancy`, FUN_001f8db0). Nothing else moves the walk: a new plan starts at
/// the entry again (the own point before it dropped, the corridor to the entry clear); the stuck
/// rule counts standing still at its target as progress for a character not asked to move
/// (play_routes.rs `progress`), and for one that is, its detour and re-route plan the same way.
/// So once it has stood PAD_WAIT s on the plate (in sum) without the warp, the walk steps off: its
/// target becomes a place PAD_STEP_OUT past the plate's box on the way to the entry before's point, else
/// to the nearest of the pad's point's links out (the walk off the plate after a warp; a character on
/// the plate has its own point among them or beside them), whichever is neither a pad's node nor on
/// the plate; once it has been off PAD_OFF s (in sum, PAD_CLEAR past the box), its target is the entry again, and
/// a plate that's on by then warps it as it comes back on. (#944: it went for the point itself, 5 to 8 m off, and turned
/// back at a run some 3 m out, where the AI's feelers met the pad's arch and took it round in a wide arc: on mp7's top pad
/// Brutus was off the plate at 4.60 s and still not back on it when the stuck rule took him at 6.80. One that isn't off in
/// PAD_STEP_TIME tries the next such point, one at a time round them; and after PAD_GIVE_UP s in all, on the plate, stepping off and
/// back, the walk gives the pad up: it's over, `PadTurn::GivesUp`. And one that comes to the entry standing on the plate waits
/// PAD_HERE s the first time, `here`.) The stuck rule's best distance starts
/// again at each turn (FLT_MAX), and its target is the place stepped off to while off
/// (`Walker::target_now`). With no such place it waits on. The step off is what turns the plate on:
/// one it counted in while off that is out of it 0.2 s turns it on (`occupancy`), the walker as
/// much as the one the warp put there, who may stand on it still (#858's stage C: 6.93 s), so the
/// walker comes back as one the plate hasn't counted and is warped 0.1 s in. A plate still off by
/// then (the walker's body not out of it) has it wait and step off again. A new walk at the same
/// entry takes the wait over (`Walker::pad_kept`, `keep_pad`; bf_play's play_routes.rs `plan_within`
/// and `start`), so a goal that plans again more often than PAD_WAIT (a hunt's, a fight's) still
/// steps off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadWait {
    /// the walk's entry it is for (`Walker::index`): at another entry it starts again
    pub index: i32,
    /// the caller's clock at its last step
    pub at: f32,
    /// seconds on the plate since the walk came to the entry, or back to it
    pub on: f32,
    /// stepping off: the place, and the seconds off the plate so far
    pub off: Option<(Vec3, f32)>,
    /// seconds since it set out for that place without being off the plate (#944)
    pub going: f32,
    /// seconds in all since it first stood on the plate (#944)
    pub all: f32,
    /// how many places it has stepped off to, or tried to (#944)
    pub tries: usize,
    /// the character stood on the plate at the wait's first step, and hasn't stepped off it since (#944): it waits PAD_HERE s, not PAD_WAIT
    pub here: bool,
}

/// What the wait at a teleporter pad's entry did in a step (`PadWait`, `Step::pad`), for the log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PadTurn {
    /// so many s on the plate without the warp (PAD_WAIT, PAD_HERE where it stood there from the first, or PAD_STEP_TIME on its way off): steps off toward this place
    Off(Vec3, f32),
    /// PAD_OFF s off it: back onto the plate
    Back,
    /// so many s there without the warp and no place to step off to: waits on
    Stays(f32),
    /// PAD_GIVE_UP s in all without the warp: the walk is over (#944)
    GivesUp,
}

/// What a patrol chain's walk does at its last entry, a patrol point (FUN_00026940, from
/// FUN_00026d80's step for kinds 11 and 12): a point without a forward or a backward link turns
/// the chain round (FUN_00023320: the entries reversed, the index 0), a point with both (the chain
/// a loop back to its head) goes on from its start (FUN_00012650's index 0); either way the walk's
/// own index + 1 follows, so the next target is the second entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainEnd {
    TurnRound,
    Loop,
}

/// One step of a walk (`Walker::step`): its return value and what happened, for the caller and
/// the log.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    /// FUN_00026d80's 1: the walk goes on toward `target`; 0: it's over (the end, or done)
    pub walking: bool,
    pub target: Vec3,
    /// the point reached this step and its kind (the game hands kinds 6, 11 / 12, 0x1a, 0x1b to
    /// FUN_00026820, FUN_00026940, FUN_00026520, FUN_000267b0: the caller's), and whether the
    /// entry was a bare position
    pub reached: Option<(Option<u32>, u8)>,
    /// the corner rule held the character at this point (its next leg blocked)
    pub corner: Option<u32>,
    /// the look-ahead skipped this point
    pub skipped: Option<u32>,
    /// the radius the current entry was tested with
    pub radius: f32,
    /// a patrol chain's last point reached this step: how it went on (FUN_00026940)
    pub turned: Option<ChainEnd>,
    /// the wait at a teleporter pad's entry stepped off the plate or back this step (`PadWait`)
    pub pad: Option<PadTurn>,
    /// a pad's plate the walk hadn't come to warped the character (#858's review): the point of
    /// the entry the walk was at, the pad's entry after it reached by its warp this step
    pub ahead: Option<Option<u32>>,
}

impl Walker {
    /// FUN_00025730 `(route, ?, keep)` (EAX the brain): index 0 (-1 for an empty route), best
    /// FLT_MAX, no skip, not done; the steering target the first entry's position; +0x14 cleared
    /// unless `keep`; the last point marked `DESTINATION`; and a character standing on a jump's
    /// take-off (its own point `own` of kind 0x1a) whose route starts at a landing (0x1b / 0x1c)
    /// gets its own point put first, so the jump is made.
    pub fn start(graph: &mut Graph, route: &Route, keep: bool, own: Option<u32>) -> Walker {
        let mut entries = route.entries.clone();
        if let (Some(o), Some(Some(first))) = (own, entries.first().map(|e| e.point)) {
            let k = graph.nodes[first as usize].kind;
            if graph.nodes[o as usize].kind == kind::JUMP && (k == kind::LANDING || k == kind::LANDING_2) {
                entries.insert(0, Entry { at: graph.nodes[o as usize].at, point: Some(o) });
            }
        }
        if let Some(Some(last)) = entries.last().map(|e| e.point) {
            graph.nodes[last as usize].state |= DESTINATION;
        }
        let target = entries.first().map_or(Vec3::ZERO, |e| Self::position(graph, e));
        Walker { index: if entries.is_empty() { -1 } else { 0 }, entries, keep, best: f32::MAX, target, ..Default::default() }
    }

    /// FUN_000233d0: an entry's position: its point's (live), else its own.
    fn position(graph: &Graph, e: &Entry) -> Vec3 {
        e.point.map_or(e.at, |p| graph.nodes[p as usize].at)
    }

    /// FUN_00040fc0: entry `i`'s position (its point's, else its own), when there's such an entry
    /// (FUN_000233a0: `i` 0 or more and under the count). The AI's pace near the route's points
    /// reads its last, current and next ones (play_routes.rs `pace_near`, FUN_0004d840).
    pub fn entry_at(&self, graph: &Graph, i: i32) -> Option<Vec3> {
        usize::try_from(i).ok().and_then(|i| self.entries.get(i)).map(|e| Self::position(graph, e))
    }

    /// The current entry's point (FUN_00026d80 reads +0x14 of entry +0x10).
    pub fn current(&self) -> Option<u32> {
        usize::try_from(self.index).ok().and_then(|i| self.entries.get(i)).and_then(|e| e.point)
    }

    /// FUN_00023420: the point of the entry after the current one (none past the end, or for a
    /// bare position).
    pub fn next(&self) -> Option<u32> {
        usize::try_from(self.index + 1).ok().and_then(|i| self.entries.get(i)).and_then(|e| e.point)
    }

    /// The last entry's point (the route's +8 less 4: what the stuck handling re-plans to,
    /// FUN_00042280 / FUN_00042490); none for a route that ends at a bare position.
    pub fn last(&self) -> Option<u32> {
        self.entries.last().and_then(|e| e.point)
    }

    /// Whether it has entries (the follow's and the AI update's "a route": +4 set and +8 - +4
    /// not 0).
    pub fn walking(&self) -> bool {
        !self.entries.is_empty()
    }

    /// FUN_00041ff0 (from the AI update, 0x1b184, before the goal's walk): when the character's
    /// own point `own` is the point of the entry after the current one or of the one after that
    /// (index + 1 and + 2, within the route; the loop runs from min(index + 1, n) to below
    /// min(index + 3, n)), the index moves there, the later of the two when both are (each
    /// match overwrites), with +0x18 FLT_MAX and +0x24 cleared: a character whose own point has
    /// gone past its target catches its route up. True when it moved.
    pub fn resync(&mut self, own: Option<u32>) -> bool {
        let Some(own) = own else { return false };
        let n = self.entries.len() as i32;
        if n == 0 {
            return false;
        }
        let (from, to) = ((self.index + 1).min(n), (self.index + 3).min(n));
        let mut moved = false;
        for k in from.max(0)..to {
            if self.entries[k as usize].point == Some(own) && self.index != k {
                self.index = k;
                self.best = f32::MAX;
                self.skipped = None;
                moved = true;
            }
        }
        moved
    }

    /// What's left of the walk from `me` (m, across): to the current entry, then along the
    /// rest. The demo's follow paces by it (play_routes.rs: its formation dashes far behind and
    /// walks the last bit, the distances measured along the way it goes).
    pub fn remaining(&self, graph: &Graph, me: Vec3) -> f32 {
        let Some(i) = usize::try_from(self.index).ok().filter(|&i| i < self.entries.len()) else { return 0.0 };
        let mut at = Self::position(graph, &self.entries[i]);
        let mut d = me.xz().distance(at.xz());
        for e in &self.entries[i + 1..] {
            let p = Self::position(graph, e);
            d += at.xz().distance(p.xz());
            at = p;
        }
        d
    }

    /// The current entry's position (FUN_000233d0: its point's live one, else its own): the
    /// stuck handling's target (FUN_000426b0). Stepping off a teleporter pad's plate (#858's
    /// review, `PadWait`), the place it steps off to.
    pub fn target_now(&self, graph: &Graph) -> Option<Vec3> {
        if let Some((q, _)) = self.pad.filter(|w| w.index == self.index).and_then(|w| w.off) {
            return Some(q);
        }
        usize::try_from(self.index).ok().and_then(|i| self.entries.get(i)).map(|e| Self::position(graph, e))
    }

    /// The wait at a teleporter pad's entry this walk is in (#858's review, `PadWait`): the entry and
    /// its wait, for the character's next route to keep (`keep_pad`; bf_play's play_routes.rs
    /// `plan_within` and `start`, as they keep the corner point), so a goal that plans again while
    /// its character stands on the plate doesn't start the wait over. None when it isn't at one.
    pub fn pad_kept(&self) -> Option<(u32, PadWait)> {
        let w = self.pad.filter(|w| w.index == self.index)?;
        Some((self.current()?, w))
    }

    /// Takes over the wait `kept` (`pad_kept`) when this walk's current entry is the pad's entry it
    /// was at.
    pub fn keep_pad(&mut self, kept: Option<(u32, PadWait)>) {
        if let Some((_, w)) = kept.filter(|&(entry, _)| self.current() == Some(entry)) {
            self.pad = Some(PadWait { index: self.index, ..w });
        }
    }

    /// Whether entry `k` of the walk is a teleporter pad's entry with an entry after it whose place
    /// the character at `me` stands within PAD_ARRIVE of (3D, as `step` tests the current entry):
    /// the pad's warp put it there, the pair's point being reached by that warp alone (#858's
    /// review).
    fn warped_to(&self, graph: &Graph, k: usize, me: Vec3) -> bool {
        self.entries[k].point.is_some_and(|p| graph.pad_entry(p).is_some())
            && self.entries.get(k + 1).is_some_and(|n| me.distance(Self::position(graph, n)) < PAD_ARRIVE)
    }

    /// Whether the walk takes teleporter pad `pad` next (#944, the function of that name): from its current entry on. Its plate is then the walk's to step on; any
    /// other is kept off (bf_play's play_routes.rs `plate_ahead`, `round_plate`).
    pub fn takes(&self, pad: &Pad) -> bool {
        usize::try_from(self.index).ok().and_then(|i| self.entries.get(i..)).is_some_and(|on| takes(on, pad))
    }

    /// One step of the wait at a teleporter pad's entry (`PadWait`), entry `i` of the walk, the
    /// character at `me` at `now` (the caller's clock, s): the time on the plate or off it counted
    /// (each step at most PAD_STEP_MOST), the walk turned off the plate or back onto it, and its
    /// target the place it steps off to while off; given up after PAD_GIVE_UP (#944).
    fn pad_wait(&mut self, graph: &Graph, i: usize, me: Vec3, now: f32, out: &mut Step) {
        let Some(pad) = self.entries[i].point.and_then(|p| graph.pad_entry(p)).copied() else { return };
        let on = pad.plate.holds(me);
        let fresh = PadWait { index: self.index, at: now, on: 0.0, off: None, going: 0.0, all: 0.0, tries: 0, here: on };
        let mut w = self.pad.filter(|w| w.index == self.index).unwrap_or(fresh);
        let dt = (now - w.at).clamp(0.0, PAD_STEP_MOST);
        w.at = now;
        if w.all > 0.0 || on {
            w.all += dt;
        }
        if w.all >= PAD_GIVE_UP {
            out.pad = Some(PadTurn::GivesUp);
            self.done = true;
            return;
        }
        // (off, toward the next of the places it can step off to)
        let steps_off = |w: &mut PadWait| {
            let q = self.off_place(graph, i, &pad, me, w.tries)?;
            w.off = Some((q, 0.0));
            w.tries += 1;
            w.going = 0.0;
            Some(q)
        };
        let mut turned = false;
        match w.off {
            None => {
                if on {
                    w.on += dt;
                }
                let most = if w.here { PAD_HERE } else { PAD_WAIT };
                if w.on >= most {
                    (w.on, w.here) = (0.0, false);
                    let q = steps_off(&mut w);
                    out.pad = Some(q.map_or(PadTurn::Stays(most), |q| PadTurn::Off(q, most)));
                    turned = q.is_some();
                }
            }
            Some((q, off)) => {
                let clear = !pad.plate.holds_by(me, PAD_CLEAR);
                let off = if clear { off + dt } else { off };
                if off >= PAD_OFF {
                    w.off = None;
                    out.pad = Some(PadTurn::Back);
                    turned = true;
                } else {
                    w.off = Some((q, off));
                    w.going = if clear { 0.0 } else { w.going + dt };
                    if w.going >= PAD_STEP_TIME {
                        out.pad = steps_off(&mut w).map(|q| PadTurn::Off(q, PAD_STEP_TIME));
                        turned = true;
                    }
                }
            }
        }
        if turned {
            self.best = f32::MAX;
        }
        if let Some((q, _)) = w.off {
            self.target = q;
            out.target = q;
        }
        self.pad = Some(w);
    }

    /// Where a walk waiting at pad `pad`'s entry (its entry `i`) steps off to (`PadWait`), the `tries` tries before gone by: PAD_STEP_OUT past the plate
    /// on the way from the pad's point (#944) to the entry before's point, or to one of the pad's point's links out, the nearest to `me` first, whichever is neither
    /// a pad's node nor on the plate (PAD_CLEAR past its box): a way the graph's links have, so there is ground on it. None: no such place.
    fn off_place(&self, graph: &Graph, i: usize, pad: &Pad, me: Vec3, tries: usize) -> Option<Vec3> {
        let at = |q: u32| graph.nodes[q as usize].at;
        let off = |q: u32| !graph.pad_node(q) && !pad.plate.holds_by(at(q), PAD_CLEAR);
        let mut to: Vec<u32> = graph.nodes[pad.point as usize].links.iter().copied().filter(|&q| off(q)).collect();
        to.sort_by(|&a, &b| at(a).distance_squared(me).total_cmp(&at(b).distance_squared(me)));
        if let Some(before) = i.checked_sub(1).and_then(|k| self.entries[k].point).filter(|&q| off(q)) {
            to.retain(|&q| q != before);
            to.insert(0, before);
        }
        let (from, to) = (at(pad.point), at(*to.get(tries % to.len().max(1))?));
        let steps = (from.distance(to) / PLATE_STEP).ceil().max(1.0) as usize;
        (1..=steps).map(|s| from.lerp(to, s as f32 / steps as f32)).find(|&p| !pad.plate.holds_by(p, PAD_STEP_OUT)).or(Some(to))
    }

    /// FUN_0004e8f0: the reset: the last point's `DESTINATION` and every entry's `AVOID` cleared,
    /// no current entry, the entries gone, not done.
    pub fn reset(&mut self, graph: &mut Graph) {
        if let Some(Some(last)) = self.entries.last().map(|e| e.point) {
            graph.nodes[last as usize].state &= !DESTINATION;
        }
        for e in &self.entries {
            if let Some(p) = e.point {
                graph.nodes[p as usize].state &= !AVOID;
            }
        }
        self.index = -1;
        self.best = f32::MAX;
        self.skipped = None;
        self.entries.clear();
        self.done = false;
    }

    /// FUN_00026d80 `(brain, route, &target, ?, radius)`, one update of a character at `me` (its
    /// position; `last` where it was at its previous update), `prism` while it stands in one of
    /// the level's prisms (brain+0x3c4 bit 10), with the caller's `radius` (`ARRIVE`), at `now`
    /// (the caller's clock, s: the wait at a pad's entry alone reads it):
    ///  1. done: reset, over;
    ///  2. the target is the current entry's position; the radius at most 0.6 at the corner
    ///     point, the point's own when it has one over 0 (and the radius over 0.5), at most 1 in a
    ///     prism;
    ///  3. reached: within the radius across (strictly), or, for a radius under 1, the target
    ///     passed beside (`passed`); not reached, on toward it. A teleporter pad's entry (#858,
    ///     `Pad`, Reloaded's own) with an entry after it is reached once the character stands
    ///     within PAD_ARRIVE of that entry's place, where the plate's warp put it, and not before:
    ///     it walks onto the plate, its middle the target, till it is warped, stepping off and back
    ///     when the warp doesn't come (#858's review, `PadWait`). A pad's entry that is the next
    ///     entry or the one after (the catch-up's window, FUN_00041ff0's) is taken the same way
    ///     before the current entry is (#858's review, Reloaded's own: a plate the walk hadn't come
    ///     to warped the character, as when the catch-up moves the walk to the point before the
    ///     pad's entry with the character on the plate), so the walk goes on from the pad's far
    ///     side and not toward an entry left behind it;
    ///  4. the corner rule: at a point that isn't a door's or a jump's, with a radius over 0.7,
    ///     the corridor from the character to the next point (`corner_blocked`) blocked: this is
    ///     the corner point, on toward it (the next step closes to 0.6 m); never at a pad's entry
    ///     reached by its warp; since #858's review the line to the next point over a pad's plate
    ///     (`Graph::crosses_plate`, Reloaded's own) holds it too; on a made map (#720) its ground says
    ///     whether the way to the next entry is open, not the corridor (`Graph::way_open`), and once it is
    ///     from where the character has come to, the point is reached: at a run, which turns in 2 m, one that had
    ///     to close to 0.6 m missed it as often as not and ran a circle for it, off the trail's edge at worst;
    ///  5. the point is reached (its kind's handler: the caller's, but for a patrol chain's last
    ///     patrol point, FUN_00026940's end: `ChainEnd`, the walk's index back to 0);
    ///  6. the next entry: with one, the target it; at a plain point (kind 0) without `NO_SKIP`
    ///     followed by a point without it, the corridor from the character (at the reached
    ///     point's height) to the one after clear (`corridor_blocked`): that one is taken at once,
    ///     the skipped point kept (+0x24) and this step's target left the skipped one's; a pad's
    ///     entry (#858) is never skipped, the warp being the way to the one after, nor (#858's
    ///     review) is a point when the line to the one after passes over a pad's plate; on a made map
    ///     its ground says whether that line is open, as in 4;
    ///  7. past the end: the last point's `DESTINATION` cleared, reset, over.
    pub fn step(&mut self, graph: &mut Graph, me: Vec3, last: Vec3, prism: bool, radius: f32, now: f32, clear: Clear) -> Step {
        let mut out = Step { radius, ..Default::default() };
        let Some(mut i) = usize::try_from(self.index).ok().filter(|&i| i < self.entries.len() && !self.done) else {
            self.reset(graph);
            return out;
        };
        // (#858's review: warped by a pad's plate the walk hadn't come to, its entry the next or the
        // one after: on as from that entry)
        if let Some(k) = (i + 1..(i + 3).min(self.entries.len())).find(|&k| self.warped_to(graph, k, me)) {
            out.ahead = Some(self.entries[i].point);
            self.index = k as i32;
            i = k;
        }
        let e = self.entries[i];
        let target = Self::position(graph, &e);
        self.target = target;
        out.target = target;
        let mut r = radius;
        if let Some(p) = e.point {
            // (#720: on a made map the corner holds it only till the ground goes on straight to the next entry from where it is)
            let on = || self.entries.get(i + 1).and_then(|n| graph.way_open(me, n)).unwrap_or(false);
            if Some(p) == self.corner && !on() {
                r = r.min(CORNER_RADIUS);
            }
            let own = graph.nodes[p as usize].radius;
            if own > 0.0 && r > OWN_RADIUS_OVER {
                r = own;
            }
        }
        if prism {
            r = r.min(PRISM_RADIUS);
        }
        out.radius = r;
        // (#858: a teleporter pad's entry with an entry after it, the point its warp puts the
        // character at, is reached when the warp has put it there, not by the distance to the
        // plate: walked onto, the plate warps it 0.1 s in)
        let warp_to = e.point.filter(|&p| graph.pad_entry(p).is_some()).and(self.entries.get(i + 1)).map(|n| Self::position(graph, n));
        let mut reached = match warp_to {
            Some(to) => me.distance(to) < PAD_ARRIVE,
            None => {
                let (dx, dz) = (me.x - target.x, me.z - target.z);
                dx * dx + dz * dz < r * r
            }
        };
        if r < PASS_UNDER && !reached && warp_to.is_none() {
            reached = passed(last.xz(), me.xz(), target.xz(), r);
        }
        if !reached {
            out.walking = true;
            if warp_to.is_some() {
                self.pad_wait(graph, i, me, now, &mut out);
            }
            return out;
        }
        let kind = e.point.map_or(0, |p| graph.nodes[p as usize].kind);
        if !special(kind) && r > CORNER_OVER && warp_to.is_none() {
            let next = self.entries.get(i + 1).and_then(|n| n.point).map(|n| graph.nodes[n as usize].at);
            let at = e.point.map(|p| graph.nodes[p as usize].at);
            // (#858's review: the line on over a pad's plate holds it to the point too)
            let over = at.zip(next).is_some_and(|(p, n)| graph.crosses_plate(Vec3::new(me.x, p.y, me.z), n, next_two(&self.entries, i + 1)));
            // (#720: on a made map by its ground, on to a place that isn't a point too)
            let shut = self.entries.get(i + 1).and_then(|n| graph.way_open(me, n)).map_or_else(|| corner_blocked(me, at, next, clear), |open| !open);
            if over || shut {
                self.corner = e.point;
                out.corner = e.point;
                out.walking = true;
                return out;
            }
        }
        self.corner = None;
        out.reached = Some((e.point, kind));
        // (FUN_00026940 at a chain's last patrol point: turned round, or a loop back to its start;
        // then the index + 1 as at any point, 0x2707f)
        let mut i = i;
        let patrol = kind == kind::PATROL || kind == kind::PATROL_HEAD;
        if let Some(end) = self.chain.filter(|_| patrol && i + 1 == self.entries.len()) {
            if end == ChainEnd::TurnRound {
                self.entries.reverse();
            }
            i = 0;
            out.turned = Some(end);
        }
        self.index = i as i32 + 1;
        self.best = f32::MAX;
        self.skipped = None;
        let i = i + 1;
        if let Some(n) = self.entries.get(i).copied() {
            let target = Self::position(graph, &n);
            self.target = target;
            out.target = target;
            let plain = n.point.filter(|&c| graph.nodes[c as usize].state & NO_SKIP == 0 && graph.nodes[c as usize].kind == kind::WORLD
                && graph.pad_entry(c).is_none());
            let after = self.entries.get(i + 1).and_then(|a| a.point).filter(|&a| graph.nodes[a as usize].state & NO_SKIP == 0);
            if let (Some(c), Some(a)) = (plain, after) {
                let height = e.point.map_or(me.y, |p| graph.nodes[p as usize].at.y);
                let (from, to) = (Vec3::new(me.x, height, me.z), graph.nodes[a as usize].at);
                // (#858's review: never over a pad's plate)
                let open = graph.way_open(me, &self.entries[i + 1]).unwrap_or_else(|| !corridor_blocked(from, to, CORRIDOR, clear));
                if open && !graph.crosses_plate(from, to, next_two(&self.entries, i + 1)) {
                    self.index += 1;
                    self.best = f32::MAX;
                    self.skipped = Some(c);
                    out.skipped = Some(c);
                }
            }
            out.walking = true;
            return out;
        }
        if let Some(p) = e.point {
            graph.nodes[p as usize].state &= !DESTINATION;
        }
        self.reset(graph);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plain world point named `name` at (x, 0, z) linking to `links` (by name).
    fn point(name: u32, x: f32, z: f32, links: &[u32]) -> WorldPoint {
        WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, z), flags: 0xffff_4000, radius: -1.0, links: links.to_vec(), state: VALID, cover: None }
    }

    /// Nothing in the way.
    fn open(_: Vec3, _: Vec3, _: f32) -> bool {
        true
    }

    /// The names of a path's nodes.
    fn names(g: &Graph, path: &[u32]) -> Vec<u32> {
        path.iter().map(|&i| g.nodes[i as usize].name).collect()
    }

    /// The links are one way, as stored: 1 -> 2 -> 3 and 3 -> 1 only. From 1 the search reaches 3
    /// through 2; from 3 it reaches 2 only through 1 (no link 3 -> 2, though 2 -> 3 exists).
    #[test]
    fn links_are_one_way() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[3]), point(3, 20.0, 0.0, &[1])]);
        let found = g.search(Start::Point(0), 2, None).unwrap();
        assert_eq!(names(&g, &found.path), [1, 2, 3]);
        let found = g.search(Start::Point(2), 1, None).unwrap();
        assert_eq!(names(&g, &found.path), [3, 1, 2]);
        // a point nothing links to can't be reached
        let g = Graph::new(&[point(1, 0.0, 0.0, &[]), point(2, 10.0, 0.0, &[1])]);
        assert!(g.search(Start::Point(0), 1, None).is_none());
    }

    /// A search from a temporary start just beside point `i` (as `Graph::plan` starts one).
    fn beside(g: &Graph, i: u32) -> Start {
        Start::Temp { at: g.nodes[i as usize].at + Vec3::new(-0.5, 0.0, 0.0), link: i }
    }

    /// An invalid point isn't expanded: the way round is taken; with the only ways through
    /// invalid or avoided points there's no route.
    #[test]
    fn invalid_and_avoided_points_are_gone_round() {
        // 1 - 2 - 4 straight (2 x 10 m), 1 - 3 - 4 round (2 x 14.1 m)
        let pts = [point(1, 0.0, 0.0, &[2, 3]), point(2, 10.0, 0.0, &[1, 4]), point(3, 10.0, 10.0, &[1, 4]), point(4, 20.0, 0.0, &[2, 3])];
        let mut g = Graph::new(&pts);
        assert_eq!(names(&g, &g.search(beside(&g, 0), 3, None).unwrap().path[1..]), [1, 2, 4]);
        assert_eq!(g.waypoint(1, 0, -1), Waypoint::Valid(false));
        assert_eq!(names(&g, &g.search(beside(&g, 0), 3, None).unwrap().path[1..]), [1, 3, 4]);
        g.nodes[2].state |= AVOID;
        assert!(g.search(beside(&g, 0), 3, None).is_none());
        assert_eq!(g.waypoint(1, 1, -1), Waypoint::Valid(true));
        assert_eq!(names(&g, &g.search(beside(&g, 0), 3, None).unwrap().path[1..]), [1, 2, 4]);
    }

    /// The start's first neighbours met before any passes go through without `VALID` (the records
    /// hold only the start): a character whose own point is invalid still gets out of it, and a
    /// search from a point takes its first neighbour invalid or not; a later invalid neighbour
    /// isn't taken.
    #[test]
    fn the_start_gets_out_of_an_invalid_point() {
        let pts = [point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 3]), point(3, 20.0, 0.0, &[2])];
        let mut g = Graph::new(&pts);
        g.nodes[0].state &= !VALID;
        assert_eq!(names(&g, &g.search(beside(&g, 0), 2, None).unwrap().path[1..]), [1, 2, 3]);
        g.nodes[1].state &= !VALID;
        assert!(g.search(beside(&g, 0), 2, None).is_none());
        // from point 1 itself its first neighbour, 2, passes though it's invalid
        assert_eq!(names(&g, &g.search(Start::Point(0), 2, None).unwrap().path), [1, 2, 3]);
    }

    /// A closed point is opened again when a lower g reaches it later. S -> X directly costs 20
    /// (10 m); a chain of links under 0.5 m (each trunc(0.89) = 0) leaves S away from the goal G,
    /// turns 11.2 m out and comes back to X. X comes off the heap (f 20 + 90) before the chain's
    /// far end (0 + 111) and is closed; the chain reaches it with g 0, opens it again, and the
    /// route to G goes the chain's way.
    #[test]
    fn closed_points_are_opened_again() {
        let (s, x, goal) = (1, 2, 3);
        let mut chain = vec![];
        for k in 1..=28 {
            chain.push(Vec3::new(-0.4 * k as f32, 0.0, 0.2));
        }
        for k in 0..=52 {
            chain.push(Vec3::new(-11.2 + 0.4 * k as f32, 0.0, -0.2));
        }
        let mut pts = vec![point(s, 0.0, 0.0, &[x, 100]), point(x, 10.0, 0.0, &[goal]), point(goal, 100.0, 0.0, &[])];
        for (k, c) in chain.iter().enumerate() {
            let next = if k + 1 < chain.len() { 101 + k as u32 } else { x };
            pts.push(WorldPoint { at: *c, ..point(100 + k as u32, 0.0, 0.0, &[next]) });
        }
        let g = Graph::new(&pts);
        let found = g.search(Start::Point(0), 2, None).unwrap();
        assert_eq!(found.path.len(), 1 + chain.len() + 2);
        assert_eq!(names(&g, &found.path[found.path.len() - 2..]), [x, goal]);
        // every point off the heap once but X, twice: closed, opened again, closed
        assert_eq!(found.popped, 1 + chain.len() + 3);
    }

    /// g is truncated to a whole number at each step: S -> G straight, 4.6 m, costs trunc(9.2) =
    /// 9; S -> A -> G, two links of 2.49 m, trunc(4.98) = 4 each: 8. The longer way wins (it
    /// wouldn't untruncated: 9.96 against 9.2).
    #[test]
    fn g_is_whole_numbers() {
        let z = (2.49f32 * 2.49 - 2.3 * 2.3).sqrt();
        let pts = [point(1, 0.0, 0.0, &[3, 2]), point(2, 2.3, z, &[3]), point(3, 4.6, 0.0, &[])];
        let g = Graph::new(&pts);
        assert_eq!(names(&g, &g.search(Start::Point(0), 2, None).unwrap().path), [1, 2, 3]);
    }

    /// The radius limit round the start (DAT_004021a8): a point outside it isn't taken.
    #[test]
    fn the_radius_limit() {
        let pts = [point(1, 0.0, 0.0, &[2, 3]), point(2, 30.0, 0.0, &[4]), point(3, 5.0, 8.0, &[4]), point(4, 10.0, 0.0, &[])];
        let g = Graph::new(&pts);
        assert_eq!(names(&g, &g.search(Start::Point(0), 3, None).unwrap().path), [1, 3, 4]);
        assert_eq!(names(&g, &g.search(Start::Point(0), 3, Some(12.0)).unwrap().path), [1, 3, 4]);
        assert!(g.search(Start::Point(0), 3, Some(9.0)).is_none());
    }

    /// A link walk's route as the names of its points.
    fn away_names(g: &Graph, route: Option<Vec<Entry>>) -> Option<Vec<u32>> {
        route.map(|r| r.iter().map(|e| g.nodes[e.point.unwrap() as usize].name).collect())
    }

    /// FUN_0004bbd0: from a character's place the walk takes the first link in the cone at each
    /// step and stops once the legs from the place's point add to **over** the length: the own
    /// point behind the character isn't an entry, but the first leg is measured from it; the legs
    /// 4 + 4 pass 7, and 4 alone doesn't.
    #[test]
    fn the_link_walk_ends_over_its_length() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1, 3]), point(3, 8.0, 0.0, &[2, 4]), point(4, 12.0, 0.0, &[3])]);
        let east = Vec3::X;
        // the character at (0.5, 0) just past its own point 1: that point is behind it, not an entry
        let me = Place::character(Vec3::new(0.5, 0.0, 0.0), Some(0));
        assert_eq!(away_names(&g, g.away(me, east, 0.6, 7.0, None)), Some(vec![2, 3]));
        // a length of exactly the two legs (8) is not passed: on to the third
        assert_eq!(away_names(&g, g.away(me, east, 0.6, 8.0, None)), Some(vec![2, 3, 4]));
        // a shorter one: the first leg alone (4 m) is over 3.9
        assert_eq!(away_names(&g, g.away(me, east, 0.6, 3.9, None)), Some(vec![2]));
        // the walk runs out of links: no route
        assert_eq!(g.away(me, east, 0.6, 20.0, None), None);
    }

    /// The character's own point is the first entry when it lies in the cone from the character; a
    /// place without its own position (a point's) measures from the point and never takes it.
    #[test]
    fn the_own_point_is_the_first_entry_in_the_cone() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1, 3]), point(3, 8.0, 0.0, &[2])]);
        let ahead = Place::character(Vec3::new(-1.0, 0.0, 0.0), Some(0));
        assert_eq!(away_names(&g, g.away(ahead, Vec3::X, 0.6, 7.0, None)), Some(vec![1, 2, 3]));
        let of_a_point = Place { at: Vec3::new(-1.0, 0.0, 0.0), point: Some(0), own: false };
        assert_eq!(away_names(&g, g.away(of_a_point, Vec3::X, 0.6, 3.0, None)), Some(vec![2]));
        // no point to start from: no route
        assert_eq!(g.away(Place::character(Vec3::ZERO, None), Vec3::X, 0.6, 7.0, None), None);
    }

    /// The cone is measured from where the walk started, not from each point: 3 is taken by a step
    /// straight across (90 degrees off the way) because it's still 38 degrees off the start's bearing;
    /// 4 isn't, 58 degrees off the start.
    #[test]
    fn the_cone_is_from_the_start() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[3]), point(3, 10.0, 8.0, &[4]), point(4, 10.0, 16.0, &[])]);
        let me = Place::character(Vec3::new(-0.1, 0.0, 0.0), Some(0));
        assert_eq!(away_names(&g, g.away(me, Vec3::X, 0.6, 12.0, None)), Some(vec![1, 2, 3]));
        assert_eq!(g.away(me, Vec3::X, 0.6, 20.0, None), None);
    }

    /// The direction is not normalised: only its x and z count, times the unit bearing, over `cos`.
    /// A target 0.5 m off gives a dot under 0.6 whatever way: nothing passes; one 3 m off takes
    /// links 70 degrees round (3 x cos 70 = 1.03 over 0.6, where a unit direction would need 53).
    #[test]
    fn the_direction_is_not_normalised() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 1.0, 2.7, &[3]), point(3, 2.0, 5.4, &[])]);
        let me = Place::character(Vec3::new(0.0, 0.0, 0.0), Some(0));
        assert_eq!(g.away(me, Vec3::X * 0.5, 0.6, 3.0, None), None, "a 0.5 m direction can't pass 0.6");
        assert_eq!(g.away(me, Vec3::X, 0.6, 3.0, None), None, "a unit direction: 69.7 degrees is past 53");
        assert_eq!(away_names(&g, g.away(me, Vec3::X * 3.0, 0.6, 3.0, None)), Some(vec![2, 3]));
        // the height of the direction counts for nothing
        assert_eq!(away_names(&g, g.away(me, Vec3::new(3.0, 50.0, 0.0), 0.6, 3.0, None)), Some(vec![2, 3]));
    }

    /// The first link in the list's order that passes is taken, not the best: 1 links 2 (40 degrees
    /// off) before 3 (straight ahead); and a point already on the route, an invalid or avoided one
    /// isn't taken, nor one at the same place as an entry, nor one the filter refuses.
    #[test]
    fn the_first_passing_link_is_taken() {
        let pts = [point(1, 0.0, 0.0, &[2, 3]), point(2, 5.0, 5.0, &[1, 4]), point(3, 8.0, 0.0, &[1]), point(4, 12.0, 5.0, &[2])];
        let mut g = Graph::new(&pts);
        let me = Place::character(Vec3::new(-1.0, 0.0, 0.0), Some(0));
        // 1 (the first entry), then 2 over 3 (both pass; 7.07 m, not over 7.5), 4 (over)
        assert_eq!(away_names(&g, g.away(me, Vec3::X, 0.6, 7.5, None)), Some(vec![1, 2, 4]));
        // 2 invalid: 3 instead (8 m, over 7.5)
        g.nodes[1].state &= !VALID;
        assert_eq!(away_names(&g, g.away(me, Vec3::X, 0.6, 7.5, None)), Some(vec![1, 3]));
        // 2 avoided: the same
        g.nodes[1].state = VALID | AVOID;
        assert_eq!(away_names(&g, g.away(me, Vec3::X, 0.6, 7.5, None)), Some(vec![1, 3]));
        // 5 sits exactly on 1 and is linked first: not taken again; 2 and 3 are
        let pts = [point(1, 0.0, 0.0, &[5, 2]), point(2, 4.0, 0.0, &[3]), point(3, 8.0, 0.0, &[]), point(5, 0.0, 0.0, &[])];
        let g = Graph::new(&pts);
        assert_eq!(away_names(&g, g.away(me, Vec3::X, 0.6, 7.0, None)), Some(vec![1, 2, 3]));
        // the filter (none in the game's callers) is asked of each candidate: without 2, no way on
        let not_two = |p: u32| p != 1;
        assert_eq!(g.away(me, Vec3::X, 0.6, 7.0, Some(&not_two)), None);
    }

    /// FUN_000416a0's plan: the temporary start dropped, the character's own point dropped too
    /// when the corridor to the second entry is clear, kept when it isn't; the same point on both
    /// sides gives the one entry.
    #[test]
    fn plan_drops_the_first_entry_when_clear() {
        let pts = [point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 3]), point(3, 20.0, 0.0, &[2])];
        let g = Graph::new(&pts);
        let at = Vec3::new(1.0, 0.0, 1.0);
        let (route, _) = g.plan(at, Some(0), Dest::Point(2), None, &open).unwrap();
        assert_eq!(route.entries.iter().map(|e| e.point).collect::<Vec<_>>(), [Some(1), Some(2)]);
        assert_eq!(route.dropped, Some(0));
        let wall = |_: Vec3, _: Vec3, _: f32| false;
        let (route, _) = g.plan(at, Some(0), Dest::Point(2), None, &wall).unwrap();
        assert_eq!(route.entries.iter().map(|e| e.point).collect::<Vec<_>>(), [Some(0), Some(1), Some(2)]);
        let (route, _) = g.plan(at, Some(2), Dest::Point(2), None, &open).unwrap();
        assert_eq!(route.entries, [Entry { at: pts[2].at, point: Some(2) }]);
        assert_eq!(g.plan(at, None, Dest::Point(2), None, &open).unwrap_err(), NoRoute::NoStart);
    }

    /// The walk: each point reached within 2 m across, the look-ahead skipping a plain point
    /// whose next leg is clear, none through a NO_SKIP point, the corner rule holding the
    /// character to 0.6 m where the next leg is blocked, the end resetting the route.
    #[test]
    fn walking_a_route() {
        let mut pts = vec![point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[3]), point(3, 20.0, 0.0, &[4]), point(4, 30.0, 0.0, &[])];
        let mut g = Graph::new(&pts);
        let route = Route { entries: (0..4).map(|i| Entry { at: g.nodes[i].at, point: Some(i as u32) }).collect(), dropped: None };
        let mut w = Walker::start(&mut g, &route, false, None);
        assert!(g.nodes[3].state & DESTINATION != 0);
        // far from the first: on toward it
        let s = w.step(&mut g, Vec3::new(-5.0, 0.0, 0.0), Vec3::new(-5.1, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert!(s.walking && s.reached.is_none() && s.target == pts[0].at);
        // within 2 m of it: reached; the next (2, plain) skipped as the leg to 3 is clear
        let s = w.step(&mut g, Vec3::new(-1.5, 0.0, 0.0), Vec3::new(-1.6, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.reached, s.skipped), (Some((Some(0), 0)), Some(1)));
        assert_eq!(w.index, 2);
        // the end: 3 then 4 (no skip past the last), and the reset
        let s = w.step(&mut g, Vec3::new(19.0, 0.0, 0.0), Vec3::new(18.9, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.reached, s.skipped), (Some((Some(2), 0)), None));
        let s = w.step(&mut g, Vec3::new(29.0, 0.0, 0.0), Vec3::new(28.9, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert!(!s.walking && s.reached == Some((Some(3), 0)));
        assert!(g.nodes[3].state & DESTINATION == 0 && w.index == -1 && w.entries.is_empty());
        // NO_SKIP on point 2: no skip
        pts[1].state |= NO_SKIP;
        let mut g = Graph::new(&pts);
        let mut w = Walker::start(&mut g, &route, false, None);
        let s = w.step(&mut g, Vec3::new(-1.5, 0.0, 0.0), Vec3::new(-1.6, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.reached, s.skipped, w.index), (Some((Some(0), 0)), None, 1));
        // the corner rule: the leg on from point 2 blocked; within 2 m of it the character is
        // held to 0.6 m, then it's reached
        let wall = |_: Vec3, _: Vec3, _: f32| false;
        let s = w.step(&mut g, Vec3::new(8.5, 0.0, 1.0), Vec3::new(8.4, 0.0, 1.0), false, ARRIVE, 0.0, &wall);
        assert_eq!((s.corner, s.reached), (Some(1), None));
        let s = w.step(&mut g, Vec3::new(9.0, 0.0, 0.5), Vec3::new(8.9, 0.0, 0.5), false, ARRIVE, 0.0, &wall);
        assert!(s.radius == CORNER_RADIUS && s.reached.is_none());
        let s = w.step(&mut g, Vec3::new(9.6, 0.0, 0.2), Vec3::new(9.5, 0.0, 0.2), false, ARRIVE, 0.0, &wall);
        assert_eq!(s.reached, Some((Some(1), 0)));
    }

    /// The pass test (FUN_00025870): a target the move went past within the radius, short of the
    /// move's end, counts; one ahead of it doesn't.
    #[test]
    fn passing_beside_a_point() {
        assert!(passed(Vec2::new(0.0, 0.0), Vec2::new(2.0, 0.0), Vec2::new(1.0, 0.4), 0.6));
        assert!(!passed(Vec2::new(0.0, 0.0), Vec2::new(2.0, 0.0), Vec2::new(1.0, 0.7), 0.6));
        assert!(!passed(Vec2::new(0.0, 0.0), Vec2::new(2.0, 0.0), Vec2::new(3.0, 0.0), 0.6));
    }

    /// The own point: the nearest valid point of all at first (FUN_0014f7a0), then the near walk
    /// along the links as the character moves; beyond 20 m the nearest of all again.
    #[test]
    fn the_own_point_follows_the_character() {
        let pts = [point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 3]), point(3, 20.0, 0.0, &[2]), point(4, 60.0, 0.0, &[])];
        let g = Graph::new(&pts);
        let mut own = OwnPoint::spawned();
        assert_eq!(own.update(&g, Vec3::new(1.0, 0.25, 0.0), 0.1, false, &open, &|_, _| true), Some(OwnChange::Far(0)));
        // moved to 2's side: the near walk (one link on) sees 2, another point, and the re-check's
        // 0.25 s have passed (0.1 + 0.2): the deeper search (6 links) decides, and picks it
        let c = own.update(&g, Vec3::new(9.0, 0.25, 0.0), 0.2, false, &open, &|_, _| true);
        assert_eq!(c, Some(OwnChange::Deep(1)));
        // within 0.25 s of that, the near walk's pick is taken as it is
        let c = own.update(&g, Vec3::new(19.0, 0.25, 0.0), 0.1, false, &open, &|_, _| true);
        assert_eq!(c, Some(OwnChange::Near(2)));
        // far from every point but 4: FUN_0014f7a0
        let c = own.update(&g, Vec3::new(58.0, 0.25, 0.0), 0.1, false, &open, &|_, _| true);
        assert_eq!(c, Some(OwnChange::Far(3)));
    }

    /// A route to a position beside a point (FUN_00059d40's temporary, linked both ways to the
    /// point and to each of its neighbours): it ends at the position itself, through whichever of
    /// them is on the way; from the point itself it's the position alone (FUN_000416a0's same
    /// point on both sides, a position place's position).
    #[test]
    fn a_route_to_a_position_beside_a_point() {
        // 1 (0, 0) -> 2 (10, 0) -> 3 (20, 0) <-> 4 (20, 10); the position (12, 3) beside 3, whose
        // neighbours are 2 and 4: through 2 it's 2 x 3.6 m from 2, through 3 a 10 m leg more
        let pts = [point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[1, 3]), point(3, 20.0, 0.0, &[2, 4]), point(4, 20.0, 10.0, &[3])];
        let g = Graph::new(&pts);
        let place = Vec3::new(12.0, 0.0, 3.0);
        let wall = |_: Vec3, _: Vec3, _: f32| false;
        let (route, _) = g.plan(Vec3::new(-1.0, 0.0, 0.0), Some(0), Dest::Beside { at: place, point: 2 }, None, &wall).unwrap();
        assert_eq!(route.entries, [Entry { at: pts[0].at, point: Some(0) }, Entry { at: pts[1].at, point: Some(1) }, Entry { at: place, point: None }]);
        // from 4 the way in is 4 -> T (a neighbour of 3's) rather than 4 -> 3 -> T
        let (route, _) = g.plan(Vec3::new(20.0, 0.0, 11.0), Some(3), Dest::Beside { at: Vec3::new(20.0, 0.0, 4.0), point: 2 }, None, &wall).unwrap();
        assert_eq!(route.entries.iter().map(|e| e.point).collect::<Vec<_>>(), [Some(3), None]);
        // standing on its point: the position alone
        let (route, _) = g.plan(Vec3::new(20.0, 0.0, 0.5), Some(2), Dest::Beside { at: place, point: 2 }, None, &open).unwrap();
        assert_eq!(route.entries, [Entry { at: place, point: None }]);
    }

    /// FUN_000594a0's flood: the start offered first, then a link further each pass, the points
    /// met last on a pass taken first on the next, each point's parent the first that met it; no
    /// way through an avoided or invalid point or beyond the radius.
    #[test]
    fn the_flood_goes_a_link_further_each_pass() {
        // 1 -> 2, 3; 2 -> 4; 3 -> 4, 5; 5 -> 6
        let pts = [point(1, 0.0, 0.0, &[2, 3]), point(2, 5.0, 2.0, &[4]), point(3, 5.0, -2.0, &[4, 5]), point(4, 10.0, 0.0, &[]), point(5, 10.0, -5.0, &[6]),
                   point(6, 15.0, -5.0, &[])];
        let mut g = Graph::new(&pts);
        // (3 is examined before 2, so 4's parent is 3)
        let mut seen = vec![];
        let path = g.flood(0, 50.0, |p| { seen.push(p); p == 3 }).unwrap();
        assert_eq!(names(&g, &path), [1, 3, 4]);
        assert_eq!(names(&g, &seen), [1, 3, 2, 5, 4]);
        assert!(g.flood(0, 50.0, |p| p == 0).is_some_and(|p| p == [0]));
        // beyond the radius, or only through an avoided point: none
        assert!(g.flood(0, 12.0, |p| p == 5).is_none());
        g.nodes[2].state |= AVOID;
        assert_eq!(names(&g, &g.flood(0, 50.0, |p| p == 3).unwrap()), [1, 2, 4]);
        assert!(g.flood(0, 50.0, |p| p == 5).is_none());
    }

    /// FUN_00041ff0: the character's own point one or two entries on moves the index there.
    #[test]
    fn the_route_catches_up_with_its_own_point() {
        let pts = [point(1, 0.0, 0.0, &[2]), point(2, 10.0, 0.0, &[3]), point(3, 20.0, 0.0, &[4]), point(4, 30.0, 0.0, &[])];
        let mut g = Graph::new(&pts);
        let route = Route { entries: (0..4).map(|i| Entry { at: g.nodes[i].at, point: Some(i as u32) }).collect(), dropped: None };
        let mut w = Walker::start(&mut g, &route, true, None);
        assert!(!w.resync(Some(3)), "three on is too far");
        assert!(w.resync(Some(2)) && w.index == 2 && w.best == f32::MAX);
        assert!(!w.resync(Some(2)), "already there");
        assert!(w.resync(Some(3)) && w.index == 3);
        assert_eq!((w.next(), w.last()), (None, Some(3)));
    }

    /// The heap is the STL's: after pushes and pops in any order the pops come off by f, lowest
    /// first.
    #[test]
    fn the_heap_pops_lowest_f_first() {
        let f = [5.0f32, 3.0, 9.0, 1.0, 7.0, 3.0, 0.5, 8.0];
        let mut heap = vec![];
        for i in 0..f.len() as u32 {
            push_heap(&mut heap, i, |k| f[k as usize]);
        }
        let mut out = vec![];
        while let Some(&top) = heap.first() {
            pop_heap(&mut heap, |k| f[k as usize]);
            out.push(f[top as usize]);
        }
        assert_eq!(out, [0.5, 1.0, 3.0, 3.0, 5.0, 7.0, 8.0, 9.0]);
    }

    /// A patrol point (`<patrol-point>`, h_efd397a1) named `name` at (x, 0, z), no links (as every
    /// one in the data).
    fn patrol_point(name: u32, x: f32, z: f32) -> WorldPoint {
        WorldPoint { kind: 0xEFD3_97A1, ..point(name, x, z, &[]) }
    }

    /// #336: the patrol points aren't on the world's list world+0x110 (FUN_000daa10 keeps kinds 11
    /// and 12 on world+0x1d0 alone), so FUN_000ab260 never picks one, however near: the own point of
    /// a character by its chain is a world point it can route from.
    #[test]
    fn the_own_points_far_pick_leaves_patrol_points_out() {
        let g = Graph::new(&[point(1, 10.0, 0.0, &[]), patrol_point(2, 0.5, 0.0)]);
        assert_eq!(g.nodes[1].kind, kind::PATROL);
        assert!(!listed(kind::PATROL) && !listed(kind::PATROL_HEAD) && listed(kind::WORLD) && listed(kind::COVER) && listed(kind::DOOR));
        assert_eq!(g.nearest_valid(Vec3::ZERO), Some(0), "the world point 10 m off, not the patrol point at 0.5 m");
    }

    /// FUN_0004c2e0: the nearest valid listed point within 20 m (3D) whose ray from the position is
    /// clear; a nearer one behind a wall, an invalid one and a patrol point are passed over, and
    /// none beyond 20 m.
    #[test]
    fn the_visible_point_near_a_patrol_point() {
        // a patrol point at the origin, a world point 3 m off behind a wall (x = 2), an invalid one
        // at 4 m, a visible one at 6 m, one at 21 m
        let mut g = Graph::new(&[patrol_point(1, 0.0, 0.0), point(2, 3.0, 0.0, &[]), point(3, 0.0, 4.0, &[]), point(4, 0.0, -6.0, &[]), point(5, -21.0, 0.0, &[])]);
        g.waypoint(2, 0, -1);
        let wall = |a: Vec3, b: Vec3, _: f32| (a.x - 2.0).signum() == (b.x - 2.0).signum();
        assert_eq!(g.visible_near(Vec3::ZERO, &wall), Some(3), "the visible one at 6 m");
        assert_eq!(g.visible_near(Vec3::ZERO, &open), Some(1), "with no wall, the one at 3 m");
        let far = Graph::new(&[patrol_point(1, 0.0, 0.0), point(5, -21.0, 0.0, &[])]);
        assert_eq!(far.visible_near(Vec3::ZERO, &open), None, "nothing within 20 m");
        // (the ray may be the distance + 2 long: a clear that refuses longer rays still passes)
        let short = |a: Vec3, b: Vec3, max: f32| a.distance(b) <= max && max <= a.distance(b) + 2.0 + 1e-4;
        assert_eq!(g.visible_near(Vec3::ZERO, &short), Some(1));
    }

    /// FUN_00023460: a route's length is the 3D distances between its entries, from the first (the
    /// way to it not counted).
    #[test]
    fn a_routes_length() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 3.0, 0.0, &[3]), point(3, 3.0, 4.0, &[])]);
        let entries: Vec<Entry> = (0..3).map(|i| Entry { at: g.nodes[i].at, point: Some(i as u32) }).collect();
        assert!((g.route_length(&entries) - 7.0).abs() < 1e-5);
        assert_eq!(g.route_length(&entries[2..]), 0.0, "one entry");
        let bare = [entries[0], Entry { at: Vec3::new(0.0, 0.0, 2.0), point: None }];
        assert!((g.route_length(&bare) - 2.0).abs() < 1e-5, "a bare position's own place");
    }

    /// FUN_00026940 on a chain's walk: at its last patrol point an open chain is turned round and
    /// walked back from its second entry; a loop goes on from its second entry; before the last,
    /// nothing but the next.
    #[test]
    fn a_patrol_chains_ends() {
        let mut g = Graph::new(&[patrol_point(1, 0.0, 0.0), patrol_point(2, 10.0, 0.0), patrol_point(3, 20.0, 0.0)]);
        let chain = |end: ChainEnd, index: i32| Walker {
            entries: (0..3).map(|i| Entry { at: Vec3::new(10.0 * i as f32, 0.0, 0.0), point: Some(i as u32) }).collect(),
            index, best: f32::MAX, chain: Some(end), ..Default::default()
        };
        let names = |g: &Graph, w: &Walker| w.entries.iter().map(|e| g.nodes[e.point.unwrap() as usize].name).collect::<Vec<_>>();
        let mut w = chain(ChainEnd::TurnRound, 1);
        let s = w.step(&mut g, Vec3::new(10.5, 0.0, 0.0), Vec3::new(9.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert!(s.walking && s.turned.is_none() && w.index == 2, "the middle point: on to the last");
        let s = w.step(&mut g, Vec3::new(19.5, 0.0, 0.0), Vec3::new(18.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.walking, s.turned, w.index), (true, Some(ChainEnd::TurnRound), 1));
        assert_eq!(names(&g, &w), [3, 2, 1], "turned round");
        assert_eq!(s.target, Vec3::new(10.0, 0.0, 0.0), "back to the middle point");
        let mut w = chain(ChainEnd::Loop, 2);
        let s = w.step(&mut g, Vec3::new(19.5, 0.0, 0.0), Vec3::new(18.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.walking, s.turned, w.index), (true, Some(ChainEnd::Loop), 1));
        assert_eq!(names(&g, &w), [1, 2, 3], "a loop isn't turned");
        // (a route, not a chain, ends there)
        let mut w = Walker { chain: None, ..chain(ChainEnd::Loop, 2) };
        assert!(!w.step(&mut g, Vec3::new(19.5, 0.0, 0.0), Vec3::new(18.0, 0.0, 0.0), false, ARRIVE, 0.0, &open).walking);
    }

    /// A start point (`<start-point>`, h_1bafdc0d) named `name` at (x, 0, z), with no links (as on
    /// mp2, mp3 and mp7).
    fn start_point(name: u32, x: f32, z: f32) -> WorldPoint {
        WorldPoint { kind: 0x1BAF_DC0D, ..point(name, x, z, &[]) }
    }

    /// Every link walkable.
    fn walkable(_: &Node, _: &Node) -> Result<(), String> {
        Ok(())
    }

    /// #850: the components take the links both ways (a one-way link joins its two points), the
    /// largest first, a point alone its own.
    #[test]
    fn the_components_take_links_both_ways() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[]), point(3, 50.0, 0.0, &[]), point(4, 0.0, 9.0, &[5]),
                             point(5, 4.0, 9.0, &[4, 6]), point(6, 8.0, 9.0, &[5])]);
        let (comp, sizes) = g.components();
        assert_eq!(sizes, [3, 2, 1]);
        assert_eq!(comp, [1, 1, 2, 0, 0, 0]);
    }

    /// #850: a start point off the graph is linked both ways to the nearest points first, each at
    /// least 25 degrees from the links it has made (FUN_00059f70's rule): the third point is passed
    /// over, 16 degrees from the second's link.
    #[test]
    fn the_patch_links_a_start_point_both_ways() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1, 3]), point(3, 8.0, 0.0, &[2, 4]), point(4, 12.0, 0.0, &[3]),
                                 start_point(5, 4.0, 3.0)]);
        let p = g.patch(walkable);
        assert!(!p.skipped);
        assert_eq!(p.before, [4, 1]);
        let to: Vec<u32> = p.links.iter().map(|l| g.nodes[l.to as usize].name).collect();
        assert_eq!(to, [2, 1, 3], "the nearest (3 m), then the two at 5 m; the one at 8.5 m within 25 degrees of 3's");
        assert!(p.links.iter().all(|l| l.from == 4 && l.round == 1));
        assert_eq!(g.nodes[4].links, [1, 0, 2]);
        assert!([0, 1, 2].iter().all(|&i| g.nodes[i].links.contains(&4)), "both ways");
        assert!(p.left.is_empty());
        assert_eq!(g.components().1, [5]);
        // (so a route reaches it, and leaves it)
        assert!(g.search(Start::Point(0), 4, None).is_some() && g.search(Start::Point(4), 3, None).is_some());
    }

    /// #850: at most 6 links from a point, the nearest first (of two as near, the first node), each
    /// 25 degrees from those made: a ring of twelve points all 5 m off, 16 or 37 degrees apart.
    #[test]
    fn the_patch_makes_six_links_at_most() {
        let ring = [(5.0, 0.0), (4.0, 3.0), (3.0, 4.0), (0.0, 5.0), (-3.0, 4.0), (-4.0, 3.0), (-5.0, 0.0), (-4.0, -3.0), (-3.0, -4.0), (0.0, -5.0),
                    (3.0, -4.0), (4.0, -3.0)];
        let mut pts: Vec<WorldPoint> = ring.iter().enumerate().map(|(k, &(x, z))| point(10 + k as u32, x, z, &[10 + (k as u32 + 1) % 12])).collect();
        pts.push(start_point(1, 0.0, 0.0));
        let mut g = Graph::new(&pts);
        let p = g.patch(walkable);
        assert_eq!(p.links.len(), PATCH_LINKS);
        assert_eq!(p.links.iter().map(|l| l.to).collect::<Vec<_>>(), [0, 1, 3, 4, 6, 7], "(3, 4) and (-4, 3) are 16 degrees from a link made");
    }

    /// #850: a piece out of reach of the big component joins through a piece that joins it first,
    /// in the next round.
    #[test]
    fn a_piece_joins_through_another() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1, 3]), point(3, 8.0, 0.0, &[2]),
                                 point(4, 26.0, 0.0, &[5]), point(5, 30.0, 0.0, &[4]), point(6, 48.0, 0.0, &[7]), point(7, 52.0, 0.0, &[6])]);
        let p = g.patch(walkable);
        let made: Vec<(u32, u32, u32)> = p.links.iter().map(|l| (g.nodes[l.from as usize].name, g.nodes[l.to as usize].name, l.round)).collect();
        assert_eq!(made, [(4, 3, 1), (6, 5, 2)], "4 is 18 m from 3 (5 is 22 m); 6 is 40 m from the big component, 18 m from 5");
        assert_eq!(p.rounds, 3, "the third joins nothing");
        assert!(p.left.is_empty());
        assert_eq!(g.components().1, [7]);
    }

    /// #850: a link the test refuses isn't made, and a point it leaves off is listed with its
    /// nearest refusal; one out of reach with none.
    #[test]
    fn the_patch_lists_what_it_cant_join() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1]), start_point(3, 0.0, 5.0), start_point(4, 0.0, -30.0)]);
        let p = g.patch(|a: &Node, b: &Node| if a.at.z.max(b.at.z) > 0.0 { Err("blocked".into()) } else { Ok(()) });
        assert!(p.links.is_empty());
        assert_eq!(p.left, [Left { point: 2, nearest: Some((0, 5.0)), refused: Some((0, 5.0, "blocked".into(), false)) },
                            Left { point: 3, nearest: Some((0, 30.0)), refused: None }]);
        assert_eq!(p.refusals.len(), 4, "both points of the big component, each way, within reach of the first start point");
        assert_eq!(g.components().1, [2, 1, 1], "the graph as it was");
    }

    /// #850: the patch tests each way on its own and adds the ones that pass: a start point 2 m up
    /// whose test refuses a climb of more than half a metre links down to the two points below it,
    /// one way, and both ways to the one at its own height, through which a route comes back up.
    #[test]
    fn the_patch_links_each_way_on_its_own() {
        let high = |name: u32, x: f32, z: f32, links: &[u32]| WorldPoint { at: Vec3::new(x, 2.0, z), ..point(name, x, z, links) };
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2, 4]), point(2, 4.0, 0.0, &[1]), WorldPoint { kind: 0x1BAF_DC0D, ..high(3, 2.0, 3.0, &[]) },
                                 high(4, 2.0, 9.0, &[1])]);
        let p = g.patch(|a: &Node, b: &Node| if b.at.y > a.at.y + 0.5 { Err("a step".into()) } else { Ok(()) });
        let made: Vec<(u32, bool, bool)> = p.links.iter().map(|l| (g.nodes[l.to as usize].name, l.out, l.back)).collect();
        assert_eq!(made, [(1, true, false), (2, true, false), (4, true, true)], "down to the two below, one way; both ways at its height");
        assert!(!g.nodes[0].links.contains(&2) && !g.nodes[1].links.contains(&2), "no way up from below");
        assert_eq!(p.refusals.len(), 2);
        assert!(p.left.is_empty());
        assert_eq!(g.strong().1, [4]);
        assert!(g.search(Start::Point(1), 2, None).is_some(), "up by the point at its height");
    }

    /// #850: the strong components follow the links one way: a piece a one-way link only leaves is
    /// one of its own, though the weak components count it in.
    #[test]
    fn the_strong_components_follow_the_links_one_way() {
        let g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1, 3]), point(3, 8.0, 0.0, &[2, 4]), point(4, 12.0, 0.0, &[5]),
                             point(5, 16.0, 0.0, &[4]), point(6, 40.0, 0.0, &[])]);
        assert_eq!(g.components().1, [5, 1]);
        let (comp, sizes) = g.strong();
        assert_eq!(sizes, [3, 2, 1]);
        assert_eq!(comp, [0, 0, 0, 1, 1, 2]);
    }

    /// #850: a piece the data's one-way links only lead out of (as the ground round mp2's
    /// start_point6 is) is off the big component, and the patch links it both ways, keeping the
    /// data's link as it is.
    #[test]
    fn the_patch_joins_a_piece_its_links_only_leave() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1, 3]), point(3, 8.0, 0.0, &[2]), point(4, 12.0, 0.0, &[3, 5]),
                                 point(5, 16.0, 0.0, &[4])]);
        let p = g.patch(walkable);
        assert_eq!((p.before.as_slice(), p.big), ([5].as_slice(), 3));
        assert_eq!(g.nodes[3].links, [2, 4], "4's link to 3 not made twice");
        assert!(g.nodes[2].links.contains(&3), "3 -> 4 added");
        assert_eq!(g.strong().1, [5]);
        assert!(g.search(Start::Point(0), 4, None).is_some());
    }

    /// #850: a walk is held for good at a point with its own radius over 0.7 whose corner corridor
    /// on is blocked; not at one without, nor with the corridor clear.
    #[test]
    fn a_wide_point_with_its_way_blocked_holds_for_good() {
        let wide = WorldPoint { radius: 0.75, ..start_point(1, 0.0, 0.0) };
        let g = Graph::new(&[wide.clone(), start_point(2, 0.0, 0.0), point(3, 5.0, 0.0, &[])]);
        // (a wall on one side of the way along x: the ray 0.8 m to +z meets it)
        let wall = |a: Vec3, _: Vec3, _: f32| a.z < 0.5;
        assert!(held_for_good(&g.nodes[0], &g.nodes[2], &wall));
        assert!(!held_for_good(&g.nodes[1], &g.nodes[2], &wall), "no radius of its own: it closes to 0.6 m and goes on");
        assert!(!held_for_good(&g.nodes[0], &g.nodes[2], &open));
    }

    /// #850: a graph whose big component has no plain world point (mp4: start, cover and direction
    /// points) has no walk graph to join: the patch does nothing.
    #[test]
    fn no_walk_graph_no_patch() {
        let cover = |name: u32, x: f32, links: &[u32]| WorldPoint { kind: 0x126F_47A3, ..point(name, x, 0.0, links) };
        let mut g = Graph::new(&[cover(1, 0.0, &[2]), cover(2, 4.0, &[1]), start_point(3, 2.0, 2.0)]);
        let p = g.patch(walkable);
        assert!(p.skipped && p.links.is_empty() && p.left.is_empty());
        assert!(g.nodes[2].links.is_empty());
    }

    /// #850: the patch's second step joins the pieces off the big component to each other: a start
    /// point 30 m from the big component, 3 m from a piece 30 m from it too, joins that piece, both
    /// off it, and the two left off are listed.
    #[test]
    fn the_second_step_joins_pieces_off_it_to_each_other() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1]), point(3, 34.0, 0.0, &[4]), point(4, 38.0, 0.0, &[3]),
                                 start_point(5, 34.0, 3.0)]);
        let p = g.patch(walkable);
        let made: Vec<(u32, u32, bool, bool, bool)> = p.links.iter().map(|l| (g.nodes[l.from as usize].name, g.nodes[l.to as usize].name, l.out, l.back, l.pieces)).collect();
        assert_eq!(made, [(3, 5, true, true, true), (4, 5, true, true, true)], "the piece's points, the earlier nodes, link to the start \
                   point, which then finds both ways of each made");
        assert_eq!(p.rounds, 2, "the first step's round, the second step's");
        assert_eq!(g.strong().1, [3, 2]);
        assert_eq!(p.left.iter().map(|l| g.nodes[l.point as usize].name).collect::<Vec<_>>(), [3, 4, 5]);
        assert!(g.search(Start::Point(4), 2, None).is_some(), "from the start point into the piece");
    }

    /// #850: two pieces that each have a way one way only, one into the big component and one out of
    /// it, join it through each other in the second step: a way up refused into the first and out of
    /// the second (the test), the two linked to each other both ways.
    #[test]
    fn two_one_way_pieces_join_it_through_each_other() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1]), point(3, 15.0, 0.0, &[]), point(4, 15.0, 10.0, &[])]);
        let p = g.patch(|a: &Node, b: &Node| {
            let (into_3, out_of_4) = (b.name == 3 && a.at.x < 10.0, a.name == 4 && b.at.x < 10.0);
            if into_3 || out_of_4 { Err("a step".into()) } else { Ok(()) }
        });
        let made: Vec<(u32, u32, bool, bool, bool)> = p.links.iter().map(|l| (g.nodes[l.from as usize].name, g.nodes[l.to as usize].name, l.out, l.back, l.pieces)).collect();
        assert_eq!(made, [(3, 2, true, false, false), (4, 2, false, true, false), (3, 4, true, true, true)],
                   "the first step: one way out of 3, one way into 4 (1 within 25 degrees of 2 from each); the second: 3 and 4 both ways");
        assert!(p.left.is_empty());
        assert_eq!(g.strong().1, [4]);
    }

    /// #850: a point pushed after the level's (Reloaded's own walk points) is a node like the
    /// level's, found by its name, its links by name to the points the graph has; a cover point
    /// keeps its record as `new` keeps one, a world point has none (#850's review).
    #[test]
    fn a_point_pushed_is_a_node_like_the_levels() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1])]);
        let i = g.push(&point(9, 8.0, 0.0, &[2, 77]));
        assert_eq!((i, g.find(9)), (2, Some(2)));
        assert_eq!(g.nodes[2].links, [1], "its link to 2; none to a point the graph hasn't");
        assert!(g.valid(2) && g.nodes[2].kind == kind::WORLD && g.nodes[2].cover_point.is_none());
        assert_eq!(g.strong().1, [2, 1]);
        let record = CoverPoint { orientation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], fov: 60.0, fov_distance: 300.0, flags: 0x33 };
        let cover = WorldPoint { kind: 0x126F_47A3, cover: Some(record), ..point(10, 8.0, 4.0, &[9]) };
        let j = g.push(&cover);
        assert_eq!((j, g.nodes[3].kind, g.nodes[3].links.as_slice()), (3, kind::COVER, [2].as_slice()));
        assert_eq!(g.nodes[3].cover_point, Some(record), "kept as `new` keeps a cover point's");
        let mut level = vec![point(1, 0.0, 0.0, &[2]), point(2, 4.0, 0.0, &[1]), point(9, 8.0, 0.0, &[2, 77])];
        level.push(cover);
        assert_eq!(Graph::new(&level).nodes[3].cover_point, g.nodes[3].cover_point, "the same as `new` makes it");
    }

    /// A walk grid as a graph (#851, as bf_play's play_nav.rs `push_grid` puts one in): a plain point
    /// a grid point, named by its index from 1, at its floor, the grid's links by index.
    fn grid_graph(grid: &WalkGrid) -> Graph {
        let mut g = Graph::default();
        for (k, p) in grid.points.iter().enumerate() {
            g.push(&WorldPoint { at: Vec3::new(p.at.x, p.floor, p.at.y), ..point(k as u32 + 1, 0.0, 0.0, &[]) });
        }
        for &(a, b) in &grid.links {
            g.nodes[a as usize].links.push(b);
        }
        g
    }

    /// Flat ground everywhere (#851's tests): every node lands at the floor it came from.
    fn flat((_, f): (Vec2, f32), _: Vec2) -> Option<f32> {
        Some(f)
    }

    /// A link a character walks (#851's tests): no climb or drop over half a metre.
    fn level((_, fa): (Vec2, f32), (_, fb): (Vec2, f32)) -> Result<(), String> {
        if (fa - fb).abs() > 0.5 { Err("a step".into()) } else { Ok(()) }
    }

    /// The node of a walk grid's point at (x, z) on floor `f`, if it has one.
    fn grid_point(grid: &WalkGrid, x: f32, z: f32, f: f32) -> Option<usize> {
        grid.points.iter().position(|p| p.at == Vec2::new(x, z) && p.floor == f)
    }

    /// #851: the walk grid floods open ground from a seed: a point on every node within the bounds
    /// (6 x 6 nodes every 4 m), each linked both ways to the eight round it, the four nodes round the
    /// seed its landings; one piece, a route from corner to corner.
    #[test]
    fn the_walk_grid_floods_open_ground_from_its_seed() {
        let grid = walk_grid(4.0, (Vec2::ZERO, Vec2::splat(20.0)), &[(Vec2::new(2.0, 1.0), 0.0)], 0.5, 4096, flat, level);
        assert_eq!(grid.points.len(), 36);
        assert_eq!(grid.links.len(), 2 * (30 + 30 + 50), "the rows' 30 pairs, the columns' 30, the diagonals' 50, both ways");
        assert_eq!(grid.points.iter().filter(|p| p.seed).map(|p| p.at).collect::<Vec<_>>(),
                   [Vec2::new(0.0, 0.0), Vec2::new(4.0, 0.0), Vec2::new(0.0, 4.0), Vec2::new(4.0, 4.0)], "the nearest first");
        assert!(grid.refusals.is_empty() && grid.left_out == 0 && !grid.full);
        assert_eq!(grid.tests, grid.links.len(), "each way tested once");
        let g = grid_graph(&grid);
        assert_eq!(g.strong().1, [36]);
        let (a, b) = (grid_point(&grid, 0.0, 0.0, 0.0).unwrap(), grid_point(&grid, 20.0, 20.0, 0.0).unwrap());
        assert_eq!(g.search(Start::Point(a as u32), b as u32, None).unwrap().path.len(), 6, "the diagonal");
    }

    /// #851: a wall the test refuses links across (x 10, from z 0 to 14) is gone round: the grid
    /// reaches the far side through the gap past its end, and a route goes round.
    #[test]
    fn the_walk_grid_goes_round_a_wall() {
        let wall = |(a, fa): (Vec2, f32), (b, fb): (Vec2, f32)| {
            let crosses = (a.x - 10.0) * (b.x - 10.0) < 0.0 && a.y.min(b.y) < 14.0;
            if crosses { Err("the corridor is blocked".into()) } else { level((a, fa), (b, fb)) }
        };
        let grid = walk_grid(4.0, (Vec2::ZERO, Vec2::splat(20.0)), &[(Vec2::new(2.0, 2.0), 0.0)], 0.5, 4096, flat, wall);
        assert_eq!(grid.points.len(), 36, "the far side too");
        assert_eq!(grid.refusals.len(), 2 * 12, "the links across x 10 under z 14, each way: 4 along the rows, 8 on the diagonals");
        let g = grid_graph(&grid);
        assert_eq!(g.strong().1, [36]);
        let (a, b) = (grid_point(&grid, 8.0, 0.0, 0.0).unwrap(), grid_point(&grid, 12.0, 0.0, 0.0).unwrap());
        let path = g.search(Start::Point(a as u32), b as u32, None).unwrap().path;
        assert!(path.iter().any(|&k| g.nodes[k as usize].at.z >= 14.0), "round the wall's end");
    }

    /// #851: ground the seeds have no way on to gets no points (a plateau whose sides the ground's
    /// walk refuses), and a seed's landings that the ground refuses are counted.
    #[test]
    fn ground_with_no_way_on_to_it_gets_no_points() {
        let plateau = |(_, f): (Vec2, f32), to: Vec2| if to.x >= 12.0 { None } else { Some(f) };
        let grid = walk_grid(4.0, (Vec2::ZERO, Vec2::splat(20.0)), &[(Vec2::new(2.0, 2.0), 0.0)], 0.5, 4096, plateau, level);
        assert_eq!(grid.points.len(), 18, "x 0 to 8, all six rows");
        assert!(grid.points.iter().all(|p| p.at.x < 12.0));
        assert_eq!(grid.no_way, 6 * 3 - 2, "from each point at x 8 to the three nodes at x 12, the corners' two");
        assert_eq!(grid.landings, 4 + grid.tests + grid.no_way);
    }

    /// #851: ground a link goes down into and none comes back out of (a pit, x 16 and over: the test
    /// refuses a way out of it) is in no piece with a seed's point: its points are left out, and the
    /// links into them; the seed's piece is kept.
    #[test]
    fn a_pit_with_no_way_out_is_left_out() {
        let pit = |(a, fa): (Vec2, f32), (b, fb): (Vec2, f32)| if a.x >= 16.0 && b.x < 16.0 { Err("a step".into()) } else { level((a, fa), (b, fb)) };
        let grid = walk_grid(4.0, (Vec2::ZERO, Vec2::splat(20.0)), &[(Vec2::new(2.0, 2.0), 0.0)], 0.5, 4096, flat, pit);
        assert_eq!(grid.left_out, 12, "the pit's two columns");
        assert_eq!(grid.points.len(), 24);
        assert!(grid.points.iter().all(|p| p.at.x < 16.0));
        assert!(grid.links.iter().all(|&(a, b)| (a as usize) < grid.points.len() && (b as usize) < grid.points.len()));
        assert_eq!(grid_graph(&grid).strong().1, [24]);
    }

    /// #851: a floor over another (a deck 3 m up along z 8) gets points of its own on the nodes it
    /// covers, the ground under it its own: the deck's from a seed on it, linked along it; its piece,
    /// with a seed's point, kept beside the ground's.
    #[test]
    fn a_floor_over_another_gets_its_own_points() {
        let deck = |(_, f): (Vec2, f32), to: Vec2| Some(if f > 1.0 && to.y == 8.0 { 3.0 } else { 0.0 });
        let seeds = [(Vec2::new(2.0, 2.0), 0.0), (Vec2::new(9.0, 8.0), 3.0)];
        let grid = walk_grid(4.0, (Vec2::ZERO, Vec2::splat(20.0)), &seeds, 0.5, 4096, deck, level);
        assert_eq!(grid.points.len(), 36 + 6, "the ground's 36 and the deck's 6");
        for x in [0.0, 4.0, 8.0, 12.0, 16.0, 20.0] {
            assert!(grid_point(&grid, x, 8.0, 0.0).is_some() && grid_point(&grid, x, 8.0, 3.0).is_some(), "two floors at x {x}");
        }
        let g = grid_graph(&grid);
        assert_eq!(g.strong().1, [36, 6]);
        let on_deck = |k: u32| grid.points[k as usize].floor == 3.0;
        assert!(grid.links.iter().all(|&(a, b)| on_deck(a) == on_deck(b)), "no link between the deck and the ground");
    }

    /// #851's review: a link tested in a wave toward a node no point stood on before it, where an
    /// earlier job of the same wave has since made a point on another floor within `same`, is tested
    /// again on that point's floor as the waves are taken in order, and that verdict is the one kept.
    /// Seeds on the row's two end nodes (x 0 at floor 0, x 8 at 0.3; a test that refuses a step over
    /// 0.25 m): the first wave tests both ways into x 4 on their own floors and passes them, x 0's
    /// makes the point at 0, and x 8's is tested again at 0 and refused; x 8, no way to it or from it,
    /// is left out.
    #[test]
    fn a_link_into_a_point_the_same_wave_made_is_tested_again_on_its_floor() {
        let calls = std::sync::Mutex::new(vec![]);
        let test = |(a, fa): (Vec2, f32), (b, fb): (Vec2, f32)| {
            calls.lock().unwrap().push((a.x, fa, b.x, fb));
            if (fa - fb).abs() > 0.25 { Err("a step".to_string()) } else { Ok(()) }
        };
        let seeds = [(Vec2::new(-0.1, 0.0), 0.0), (Vec2::new(8.0, 0.0), 0.3)];
        let grid = walk_grid(4.0, (Vec2::ZERO, Vec2::new(8.0, 0.0)), &seeds, 0.5, 4096, flat, test);
        assert_eq!(*calls.lock().unwrap(), [(0.0, 0.0, 4.0, 0.0), (8.0, 0.3, 4.0, 0.3), (8.0, 0.3, 4.0, 0.0), (4.0, 0.0, 8.0, 0.3), (4.0, 0.0, 0.0, 0.0)],
                   "the first wave's two, x 8's again at the floor x 0's made, then the second wave's from x 4 (+x first)");
        assert_eq!(grid.tests, 4, "the re-test is the same link's");
        assert_eq!(grid.refusals.iter().map(|r| (r.0, r.1)).collect::<Vec<_>>(),
                   [(Vec3::new(8.0, 0.3, 0.0), Vec3::new(4.0, 0.0, 0.0)), (Vec3::new(4.0, 0.0, 0.0), Vec3::new(8.0, 0.3, 0.0))]);
        assert_eq!(grid.points.iter().map(|p| (p.at.x, p.floor)).collect::<Vec<_>>(), [(0.0, 0.0), (4.0, 0.0)]);
        assert_eq!((grid.links.as_slice(), grid.left_out), ([(0, 1), (1, 0)].as_slice(), 1));
    }

    /// #851: the grid stops at its most points (`full`).
    #[test]
    fn the_walk_grid_stops_at_its_most_points() {
        let grid = walk_grid(4.0, (Vec2::ZERO, Vec2::splat(20.0)), &[(Vec2::new(2.0, 2.0), 0.0)], 0.5, 10, flat, level);
        assert!(grid.full);
        assert_eq!(grid.points.len(), 10);
    }

    /// `each` goes to threads from the count its caller asks for on (#720's review: a made map's tiles from two on, a wave of
    /// tests from GRID_ALONE), and gives the results in order either way.
    #[test]
    fn work_goes_to_threads_from_the_callers_count_on() {
        let here = std::thread::current().id();
        let one_core = std::thread::available_parallelism().is_ok_and(|n| n.get() == 1);
        for (n, least) in [(0, 2), (1, 2), (2, 2), (49, 2), (49, GRID_ALONE), (GRID_ALONE, GRID_ALONE), (500, 2)] {
            let out = each(n, least, |k| (k, std::thread::current().id()));
            assert!(out.iter().map(|o| o.0).eq(0..n), "{n} in order");
            assert!(out.iter().all(|o| (o.1 == here) == (n < least || one_core)), "{n} on threads from {least}");
        }
    }

    /// #850: the prune leaves out the links the test refuses, one way at a time as the data stores
    /// them, and keeps the others: a gap past x 10, which every link to or from the third point
    /// crosses.
    #[test]
    fn the_prune_leaves_out_the_links_the_test_refuses() {
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2, 3]), point(2, 4.0, 0.0, &[1, 3]), point(3, 30.0, 0.0, &[1, 2])]);
        let dropped = g.prune(|a: &Node, b: &Node| if a.at.x.max(b.at.x) > 10.0 { Err("a gap".into()) } else { Ok(()) });
        let pairs: Vec<(u32, u32)> = dropped.iter().map(|d| (g.nodes[d.from as usize].name, g.nodes[d.to as usize].name)).collect();
        assert_eq!(pairs, [(1, 3), (2, 3), (3, 1), (3, 2)]);
        assert_eq!(dropped[0], Dropped { from: 0, to: 2, length: 30.0, why: "a gap".into() });
        assert_eq!((g.nodes[0].links.as_slice(), g.nodes[1].links.as_slice()), ([1].as_slice(), [0].as_slice()));
        assert!(g.nodes[2].links.is_empty());
        assert_eq!(g.components().1, [2, 1]);
    }

    /// A direction point (the kind every arena's pad points are) named `name` at (x, 0, z) linking
    /// to `links`.
    fn direction(name: u32, x: f32, z: f32, links: &[u32]) -> WorldPoint {
        WorldPoint { kind: 0x0CEC_69DF, ..point(name, x, z, links) }
    }

    /// A plate round `at` as the walk sees it: mp1's box (half-extents 0.75 x 2 x 0.75, level) grown
    /// by the detectors' 0.4 m body radius.
    fn plate_round(at: Vec3) -> Plate {
        Plate { inv: Mat4::from_translation(at).inverse(), half: Vec3::new(1.15, 2.4, 1.15) }
    }

    /// The pad on node `point` of `g` warping to node `to`, its entry named `name`, the data's link
    /// between them `had` (as bf_play takes it out before the prune), its plate round the point.
    fn pad(g: &Graph, point: u32, to: u32, name: u32, had: bool) -> NewPad {
        NewPad { point, to, name, had, plate: plate_round(g.nodes[point as usize].at) }
    }

    /// Two pads 60 m apart, A (point 10 at x 0) and B (point 20 at x 60), the data linking their
    /// points both ways as mp1's does; a walk point either side of each: 1 -> A's point, A's point
    /// -> 2, 3 -> B's point, B's point -> 4; and from 1 a long walk round to 3, by 100 (100 m off).
    fn two_pads() -> Graph {
        Graph::new(&[point(1, -5.0, 0.0, &[10, 100]), direction(10, 0.0, 0.0, &[20, 2]), point(2, 5.0, 0.0, &[]), point(100, 30.0, 100.0, &[3]),
                     point(3, 55.0, 0.0, &[20, 4]), direction(20, 60.0, 0.0, &[10, 4]), point(4, 65.0, 0.0, &[])])
    }

    /// #858: a pad's split: the data's link between the pads' points goes, each pad gets an entry
    /// at its point's place whose one link is its warp's, and every link into a point but the
    /// entries' goes to its entry; the points' links out stay (the walk off the pad).
    #[test]
    fn a_pad_s_point_is_reached_by_its_pair_s_warp_alone() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        // (the data's link between them still in: bf_play takes it out before the prune)
        let pads = g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        let (ea, eb) = (g.find(0xA0).unwrap(), g.find(0xB0).unwrap());
        let (pa, pb) = (plate_round(Vec3::ZERO), plate_round(Vec3::new(60.0, 0.0, 0.0)));
        assert_eq!(pads, [Pad { point: a, entry: ea, to: b, data: true, plate: pa }, Pad { point: b, entry: eb, to: a, data: true, plate: pb }]);
        assert_eq!((g.nodes[ea as usize].at, g.nodes[ea as usize].kind, g.nodes[ea as usize].links.as_slice()), (g.nodes[a as usize].at, kind::DIRECTION, [b].as_slice()));
        assert_eq!(g.nodes[eb as usize].links, [a], "B's entry warps to A's point");
        assert_eq!(names(&g, &g.nodes[a as usize].links), [2], "A's point: the data's link to B's gone, its walk off kept");
        assert_eq!(names(&g, &g.nodes[g.find(1).unwrap() as usize].links), [0xA0, 100], "the walk onto A goes to its entry");
        assert_eq!(names(&g, &g.nodes[g.find(3).unwrap() as usize].links), [0xB0, 4]);
        // (no link but the entries' into a point)
        for (i, n) in g.nodes.iter().enumerate() {
            for &k in &n.links {
                if g.pad_point(k).is_some() {
                    assert!(g.pad_entry(i as u32).is_some(), "{} links into a pad's point", n.name);
                }
            }
        }
        // (the way from 1 to 4: onto A, warped to B, off B; the long walk round costs more, 437 to
        // the warp's 140)
        let found = g.search(beside(&g, 0), g.find(4).unwrap(), None).unwrap();
        assert_eq!(names(&g, &found.path[1..]), [1, 0xA0, 20, 4]);
        // (#944: a route that starts at A's entry keeps it, though the corridor from beside A to B's point is clear and misses A's plate: the warp is the way there)
        let (route, _) = g.plan(Vec3::new(5.0, 0.0, 0.0), Some(ea), Dest::Point(g.find(4).unwrap()), None, &open).unwrap();
        assert_eq!((names(&g, &route.entries.iter().filter_map(|e| e.point).collect::<Vec<_>>()), route.dropped), (vec![0xA0, 20, 4], None));
        // (a pad named twice, or whose point is its destination, is left out)
        let mut g = two_pads();
        assert_eq!(g.add_pads(&[pad(&g, a, b, 0xA0, false), pad(&g, a, b, 0xC0, false), pad(&g, b, b, 0xD0, false)]).len(), 1);
        assert_eq!(g.find(0xC0), None);
        // (no data link between the two: the entry's is Reloaded's own; one the caller took out
        // before the prune, the data's)
        let mut g = Graph::new(&[direction(10, 0.0, 0.0, &[]), direction(20, 60.0, 0.0, &[])]);
        assert!(!g.add_pads(&[pad(&g, 0, 1, 0xA0, false)])[0].data);
        assert!(g.add_pads(&[pad(&g, 1, 0, 0xB0, true)])[0].data);
        // (#858's review: a link between them the caller didn't have from the data, the patch's, is
        // taken out as the data's would be, and the entry's link is Reloaded's own)
        let mut g = Graph::new(&[direction(10, 0.0, 0.0, &[20]), direction(20, 60.0, 0.0, &[])]);
        let p = g.add_pads(&[pad(&g, 0, 1, 0xA0, false)])[0];
        assert!(!p.data && g.nodes[0].links.is_empty());
    }

    /// #858: a character's own point is never a teleporter pad's entry or point (`Graph::pad_node`),
    /// though they lie nearest and the entry is linked from where it stands: the near walk, the
    /// deeper searches and the nearest valid point take a point beside the pad. The walks go through
    /// both, so one just warped finds a point beside the far pad.
    #[test]
    fn an_own_point_is_never_a_pad_s_node() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        let ea = g.find(0xA0).unwrap();
        assert!(g.pad_node(a) && g.pad_node(ea) && g.pad_node(b) && !g.pad_node(g.find(1).unwrap()));
        let at = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(g.nearest_valid(at), g.find(1), "on A's plate: 1 beside it (2 as near, later in the list)");
        assert_eq!(g.visible_near(at, &open), g.find(1));
        let mut best = (None, f32::MAX);
        g.nearest_near(at, g.find(1).unwrap(), None, 1, &mut best);
        assert_eq!(best.0, g.find(1), "1's one link on is A's entry, never taken");
        assert_eq!(g.deeper(at, g.find(1).unwrap(), 6, 0, &open), g.find(1), "the walk round onto B and back by its warp meets A's point, not taken");
        // (warped to B: from 1, through A's entry and B's point, and round by 100: 3 beside B)
        let mut best = (None, f32::MAX);
        g.nearest_near(Vec3::new(60.0, 0.0, 0.0), g.find(1).unwrap(), None, 2, &mut best);
        assert_eq!(best.0, g.find(3));
        assert_eq!(g.nearest_valid(Vec3::new(60.0, 1.0, 0.0)), g.find(3));
        // (the link walk never steps onto a pad's entry: east from 1 only A's entry lies in the
        // cone, so there's no route)
        assert_eq!(g.away(Place::character(Vec3::new(-5.0, 0.0, 0.0), g.find(1)), Vec3::X, 0.6, 7.0, None), None);
    }

    /// #858: the walk onto a pad isn't over at the plate: its entry is the target until the warp
    /// has put the character at the next entry, however near the entry it stands (2 m across
    /// would do for any other point), and then it goes on from there; mp7's middle pad, its pair
    /// on the platform 13 m over it, isn't taken as reached by the 2D distance either.
    #[test]
    fn a_pad_s_entry_is_reached_by_its_warp() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        let route = g.plan(Vec3::new(-6.0, 0.0, 0.0), g.find(1), Dest::Point(g.find(4).unwrap()), None, &open).unwrap().0;
        assert_eq!(route.entries.iter().map(|e| g.nodes[e.point.unwrap() as usize].name).collect::<Vec<_>>(), [0xA0, 20, 4], "1 dropped, the way to the entry clear");
        let own = g.find(1);
        let mut w = Walker::start(&mut g, &route, false, own);
        // (on the plate, 0.3 m from its middle: not reached, its middle still the target)
        let s = w.step(&mut g, Vec3::new(-0.3, 0.0, 0.0), Vec3::new(-0.5, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert!(s.walking && s.reached.is_none() && s.corner.is_none());
        assert_eq!((w.index, s.target), (0, Vec3::ZERO));
        // (warped: at B's point, the entry reached and B's point the target, then reached in turn)
        let s = w.step(&mut g, Vec3::new(60.2, 1.0, 0.0), Vec3::new(-0.3, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.reached, w.index), (Some((Some(g.find(0xA0).unwrap()), kind::DIRECTION)), 1));
        let s = w.step(&mut g, Vec3::new(60.2, 1.0, 0.0), Vec3::new(60.2, 1.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.reached, w.index), (Some((Some(b), kind::DIRECTION)), 2));
        // (a pad with its pair straight over it: under it, not reached)
        let mut g = Graph::new(&[point(1, -5.0, 0.0, &[10]), direction(10, 0.0, 0.0, &[]), WorldPoint { at: Vec3::new(0.0, 13.3, 0.0), ..direction(20, 0.0, 0.0, &[2]) },
                                 WorldPoint { at: Vec3::new(5.0, 13.3, 0.0), ..point(2, 0.0, 0.0, &[]) }]);
        g.add_pads(&[pad(&g, 1, 2, 0xA0, false), pad(&g, 2, 1, 0xB0, false)]);
        let route = Route { entries: [g.find(0xA0).unwrap(), 2, 3].iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped: None };
        let mut w = Walker::start(&mut g, &route, false, None);
        let s = w.step(&mut g, Vec3::new(0.1, 1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), false, ARRIVE, 0.0, &open);
        assert!(s.walking && s.reached.is_none(), "13 m under the point it warps to");
        let s = w.step(&mut g, Vec3::new(0.1, 14.3, 0.0), Vec3::new(0.1, 1.0, 0.0), false, ARRIVE, 0.0, &open);
        assert!(s.reached.is_some() && w.index == 1);
    }

    /// #858: the pads go in after the patch, as bf_play puts them: the patch joins what it can on
    /// foot and leaves B's pad and the point beside it off the big component (a piece of their own,
    /// 55 m from the rest); the pads' warps join them, the patch's way onto B's point made one onto
    /// its entry and its way off kept.
    #[test]
    fn the_pads_join_what_the_patch_leaves_off() {
        // (the big component 1-2-3 round A's pad, B's pad off it with a point 5 beside it)
        let mut g = Graph::new(&[point(1, 0.0, 0.0, &[2, 10]), point(2, 5.0, 0.0, &[1, 3]), point(3, 5.0, 5.0, &[2, 1]), direction(10, 0.0, 5.0, &[1, 3]),
                                 direction(20, 60.0, 0.0, &[]), point(5, 63.0, 0.0, &[])]);
        let (a, b, five) = (g.find(10).unwrap(), g.find(20).unwrap(), g.find(5).unwrap());
        let p = g.patch(|_: &Node, _: &Node| Ok(()));
        assert_eq!(p.left.iter().map(|l| l.point).collect::<Vec<_>>(), [b, five], "B's pad and 5, joined to each other alone");
        assert!(g.nodes[five as usize].links.contains(&b) && g.nodes[b as usize].links.contains(&five));
        g.add_pads(&[pad(&g, a, b, 0xA0, false), pad(&g, b, a, 0xB0, false)]);
        let (ea, eb) = (g.find(0xA0).unwrap(), g.find(0xB0).unwrap());
        assert_eq!(g.nodes[ea as usize].links, [b], "an entry keeps its warp's link alone");
        assert_eq!(g.nodes[eb as usize].links, [a]);
        assert!(g.nodes[five as usize].links.contains(&eb) && !g.nodes[five as usize].links.contains(&b), "the way onto B goes to its entry");
        assert!(g.nodes[b as usize].links.contains(&five), "the way off B from its point");
        for (i, n) in g.nodes.iter().enumerate() {
            assert!(!n.links.iter().any(|&k| g.pad_point(k).is_some() && g.pad_entry(i as u32).is_none()), "{} links into a pad's point", n.name);
        }
        assert_eq!(g.strong().1, [g.nodes.len()], "one strong component, by the warps");
    }

    /// #858's review: the wait at a pad's entry is bounded (`PadWait`). Walking up to the plate
    /// counts nothing; PAD_WAIT s on the plate without the warp, the walk steps off (here toward the
    /// nearest of the pad's point's links out, 2, the route having nothing before the entry; since #944 no
    /// farther than PAD_STEP_OUT past the plate), its
    /// target and the stuck rule's that place and its best distance started again; once PAD_OFF s
    /// off the plate it goes back on, and the warp ends the wait. With an entry before the pad's,
    /// it steps off toward that one.
    #[test]
    fn a_walk_the_pad_doesn_t_warp_steps_off_and_back() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        // (the first place PLATE_STEP apart on the way to 2 that is PAD_STEP_OUT past the plate, 1.65 m from its middle)
        let (ea, two) = (g.find(0xA0).unwrap(), Vec3::new(1.8, 0.0, 0.0));
        let route = g.plan(Vec3::new(-6.0, 0.0, 0.0), g.find(1), Dest::Point(g.find(4).unwrap()), None, &open).unwrap().0;
        let own = g.find(1);
        let mut w = Walker::start(&mut g, &route, false, own);
        // (a step every 0.1 s, standing at `me`)
        let mut clock = 0.0;
        let mut at = |w: &mut Walker, g: &mut Graph, me: Vec3| {
            clock += 0.1;
            (clock, w.step(g, me, me, false, ARRIVE, clock, &open))
        };
        // (2 s 3 m off the plate, walking up to it: no wait)
        let mut on = 0.0;
        for _ in 0..20 {
            let (now, s) = at(&mut w, &mut g, Vec3::new(-3.0, 0.0, 0.0));
            assert!(s.walking && s.pad.is_none() && s.target == Vec3::ZERO);
            on = now;
        }
        // (on it, not warped: off after PAD_WAIT, toward 2)
        let (off, s) = loop {
            let (now, s) = at(&mut w, &mut g, Vec3::new(-0.3, 0.0, 0.0));
            if s.pad.is_some() || now > on + 2.0 {
                break (now, s);
            }
            assert_eq!(s.target, Vec3::ZERO);
        };
        assert!((off - on - PAD_WAIT).abs() < 0.15, "{} s on the plate", off - on);
        let Some(PadTurn::Off(q, waited)) = s.pad else { panic!("{:?}", s.pad) };
        assert!(q.distance(two) < 1e-3 && waited == PAD_WAIT, "{q:?}, after {waited} s");
        let two = q;
        assert_eq!((s.target, w.target_now(&g), w.best, w.index), (two, Some(two), f32::MAX, 0));
        // (still on the plate on the way off: nothing counted; then PAD_OFF off it, back on)
        let (left, s) = at(&mut w, &mut g, Vec3::new(0.8, 0.0, 0.0));
        assert_eq!((s.pad, s.target), (None, two));
        let (back, s) = loop {
            let (now, s) = at(&mut w, &mut g, Vec3::new(2.0, 0.0, 0.0));
            if s.pad.is_some() || now > left + 2.0 {
                break (now, s);
            }
            assert_eq!(s.target, two);
        };
        assert!((back - left - PAD_OFF).abs() < 0.15, "{} s off the plate", back - left);
        assert_eq!((s.pad, s.target, w.target_now(&g), w.best), (Some(PadTurn::Back), Vec3::ZERO, Some(Vec3::ZERO), f32::MAX));
        // (back on it and warped: the entry reached, the wait over)
        let (_, s) = at(&mut w, &mut g, Vec3::new(60.2, 1.0, 0.0));
        assert_eq!((s.reached, w.index), (Some((Some(ea), kind::DIRECTION)), 1));
        // (an entry before the pad's: it steps off to that one, 1)
        let route = Route { entries: [g.find(1).unwrap(), ea, b].iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped: None };
        let mut w = Walker::start(&mut g, &route, false, own);
        let s = w.step(&mut g, Vec3::new(-5.0, 0.0, 0.0), Vec3::new(-5.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.reached.map(|r| r.0), w.index), (Some(g.find(1)), 1));
        let turns: Vec<PadTurn> = (1..=15).filter_map(|k| w.step(&mut g, Vec3::new(-0.3, 0.0, 0.0), Vec3::ZERO, false, ARRIVE, k as f32 * 0.1, &open).pad).collect();
        assert!(matches!(turns[..], [PadTurn::Off(q, _)] if q.distance(Vec3::new(-1.8, 0.0, 0.0)) < 1e-3), "{turns:?}");
    }

    /// #944: the wait at a pad's entry has an end. A walk that can't get off the plate toward one place in PAD_STEP_TIME tries the next of the pad's points'
    /// ways off, the entry before's first and then the nearest, round and round; one that gets off and back and is never warped, or stands on the plate all the time, gives
    /// the pad up PAD_GIVE_UP s after it first stood on it, and is over. The time it walks up to the plate isn't in it. At each turn the stuck rule's best distance
    /// (`Walker::best`) starts again: the place it goes to is another.
    #[test]
    fn a_walk_gives_up_a_pad_that_doesn_t_warp_it() {
        // (1 before the pad on the route, and 2 and 5 off it, 5 the nearer to one on the plate's near side)
        let mut g = Graph::new(&[point(1, -5.0, 0.0, &[10]), direction(10, 0.0, 0.0, &[1, 2, 5]), point(2, 6.0, 0.0, &[]), point(5, 0.0, 5.0, &[]), direction(20, 60.0, 0.0, &[])]);
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        g.add_pads(&[pad(&g, a, b, 0xA0, false), pad(&g, b, a, 0xB0, false)]);
        let route = Route { entries: [g.find(1).unwrap(), g.find(0xA0).unwrap(), b].iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped: None };
        let run = |g: &mut Graph, me: &dyn Fn(f32) -> Vec3| {
            let mut w = Walker::start(g, &route, false, None);
            w.step(g, Vec3::new(-5.0, 0.0, 0.0), Vec3::new(-5.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
            let turns: Vec<(f32, PadTurn)> = (1..=150).filter_map(|k| {
                let t = k as f32 * 0.1;
                Some((t, w.step(g, me(t), me(t), false, ARRIVE, t, &open).pad?))
            }).collect();
            (turns, w.walking())
        };
        // (held on the plate, from 3 s on: off at 4, the next place 2 s later and so on, 1's, then 2's and 5's by how near they are, and up at 11)
        let (turns, walking) = run(&mut g, &|t| if t < 3.0 { Vec3::new(-3.0, 0.0, 0.0) } else { Vec3::new(-0.3, 0.0, 0.2) });
        let (one, two, five) = (Vec3::new(-1.8, 0.0, 0.0), Vec3::new(1.8, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.8));
        let near = |p: Vec3, q: Vec3| p.distance(q) < 0.1;
        let (places, waited): (Vec<Vec3>, Vec<f32>) = turns.iter().filter_map(|t| match t.1 { PadTurn::Off(q, s) => Some((q, s)), _ => None }).unzip();
        assert!(places.len() == 4 && near(places[0], one) && near(places[1], five) && near(places[2], two) && near(places[3], one), "{turns:?}");
        assert_eq!(waited, [PAD_WAIT, PAD_STEP_TIME, PAD_STEP_TIME, PAD_STEP_TIME], "what each says it waited");
        assert!((turns[0].0 - 4.0).abs() < 0.15 && (turns[1].0 - turns[0].0 - PAD_STEP_TIME).abs() < 0.15, "{turns:?}");
        let last = turns.last().unwrap();
        assert!(last.1 == PadTurn::GivesUp && (last.0 - 3.0 - PAD_GIVE_UP).abs() < 0.15 && !walking, "{turns:?}");
        // (off and back on at each turn, the plate never on: the same end)
        let off = std::cell::Cell::new(false);
        let mut w = Walker::start(&mut g, &route, false, None);
        w.step(&mut g, Vec3::new(-5.0, 0.0, 0.0), Vec3::new(-5.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        let mut turns: Vec<(i32, PadTurn)> = vec![];
        for k in 1..=100 {
            let me = Vec3::new(if off.get() { -1.8 } else { -0.3 }, 0.0, 0.0);
            w.best = 1.0;
            let turn = w.step(&mut g, me, me, false, ARRIVE, k as f32 * 0.1, &open).pad;
            let over = turns.last().is_some_and(|t| t.1 == PadTurn::GivesUp);
            assert!(over || w.best == if matches!(turn, Some(PadTurn::Off(..) | PadTurn::Back)) { f32::MAX } else { 1.0 }, "at {k}, {turn:?}: {}", w.best);
            match turn {
                Some(turn) => {
                    off.set(matches!(turn, PadTurn::Off(..)));
                    turns.push((k, turn));
                }
                None => {}
            }
        }
        assert!(turns.iter().filter(|t| t.1 == PadTurn::Back).count() >= 4, "{turns:?}");
        assert!(turns.last().is_some_and(|&(k, t)| t == PadTurn::GivesUp && (k as f32 * 0.1 - PAD_GIVE_UP).abs() < 0.25), "{turns:?}");
    }

    /// #944: a walk that comes to a pad's entry with the character on the plate already, as after the pair's warp, steps off it PAD_HERE s later (`PadWait::here`) and back
    /// on; on the plate again it waits PAD_WAIT, and so does one that walks onto it, from the first.
    #[test]
    fn a_walk_that_starts_on_a_plate_steps_off_it_soon() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        let route = Route { entries: [g.find(0xA0).unwrap(), b].iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped: None };
        for (x, first) in [(-0.3, PAD_HERE), (-3.0, PAD_WAIT)] {
            let mut w = Walker::start(&mut g, &route, false, None);
            w.step(&mut g, Vec3::new(x, 0.0, 0.0), Vec3::ZERO, false, ARRIVE, 0.0, &open);
            // (on the plate, or off it once it has stepped off: the times it does either, from when it's on, and how long it says it waited on it)
            let mut turns: Vec<(Option<f32>, f32)> = vec![];
            for k in 1..=60 {
                let off = turns.last().is_some_and(|t| t.0.is_some());
                let me = Vec3::new(if off { -2.0 } else { -0.3 }, 0.0, 0.0);
                if let Some(turn) = w.step(&mut g, me, me, false, ARRIVE, k as f32 * 0.05, &open).pad {
                    turns.push((match turn { PadTurn::Off(_, s) => Some(s), _ => None }, k as f32 * 0.05));
                }
            }
            let [(Some(says), out), (None, back), (Some(then), again)] = turns[..3] else { panic!("from {x}: {turns:?}") };
            assert!((out - first).abs() < 0.11 && (back - out - PAD_OFF).abs() < 0.11 && (again - back - PAD_WAIT).abs() < 0.11, "from {x}: {turns:?}");
            assert_eq!((says, then), (first, PAD_WAIT), "from {x}: what it says it waited");
        }
    }

    /// #944: whether the walk takes a pad next (`Walker::takes`): its entry the one it goes to or one of the two after it, as `step` takes its warp.
    #[test]
    fn a_walk_takes_the_pads_of_its_next_entries() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        let pads = g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        let route = |g: &Graph, names: &[u32]| Route { entries: names.iter().map(|&n| g.find(n).unwrap()).map(|p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(),
                                                       dropped: None };
        for (names, takes) in [(vec![0xA0, 20], true), (vec![1, 2, 0xA0, 20], true), (vec![3, 1, 2, 0xA0, 20], false), (vec![20, 4], false)] {
            let r = route(&g, &names);
            let w = Walker::start(&mut g, &r, false, None);
            assert_eq!((w.takes(&pads[0]), w.takes(&pads[1])), (takes, false), "{names:?}");
        }
        // (one gone by isn't: the warp's landing the current entry)
        let r = route(&g, &[1, 0xA0, 20, 4]);
        let mut w = Walker::start(&mut g, &r, false, None);
        w.index = 2;
        assert!(!w.takes(&pads[0]));
    }

    /// #944: a move onto a plate from beside it (`Plate::enters`): to within PAD_CLEAR of its box, nearer than it was, or down onto it from over its height; not
    /// one along its side, a hair nearer or not, one away from it or on it, or one that stays over its height.
    #[test]
    fn a_move_onto_a_plate_is_told_from_one_past_it() {
        let turned = Mat4::from_rotation_translation(bevy::math::Quat::from_rotation_y(0.6), Vec3::new(3.0, 0.0, -2.0));
        for at in [Mat4::IDENTITY, turned] {
            let plate = Plate { inv: at.inverse(), half: Vec3::new(1.15, 2.4, 1.15) };
            let enters = |a: (f32, f32), b: (f32, f32)| plate.enters(at.transform_point3(Vec3::new(a.0, 0.0, a.1)), at.transform_point3(Vec3::new(b.0, 0.0, b.1)));
            assert!(enters((-1.5, 0.0), (-1.1, 0.0)) && enters((-1.5, 0.0), (-1.2, 0.0)) && enters((-1.3, -1.3), (-1.1, -1.1)), "onto it, or to its very side");
            assert!(!enters((-1.5, 0.0), (-1.3, 0.0)), "up to it");
            assert!(!enters((-1.2, 0.0), (-1.2, 0.4)) && !enters((-1.2, 0.0), (-1.196, 0.4)), "along its side");
            assert!(enters((-1.2, 0.0), (-1.19, 0.2)), "along it and nearer by over a degree");
            assert!(!enters((-1.2, 0.0), (-1.6, 0.0)) && !enters((-1.0, 0.0), (-0.5, 0.0)) && !enters((-1.0, 0.0), (-1.2, 0.0)), "away from it, on it and off it");
            let over = |x: f32, y: f32| at.transform_point3(Vec3::new(x, y, 0.0));
            assert!(!plate.enters(over(-1.5, 3.0), over(-1.0, 3.0)), "over it");
            assert!(plate.enters(over(-1.0, 3.0), over(-1.0, 2.0)) && plate.enters(over(-1.5, 3.0), over(-1.0, 2.0)), "down onto it");
        }
    }

    /// #944: a plate in the way of a walk (`Plate::between`): over it, or within PAD_CLEAR of it on the way, whichever end the walk starts from; not one farther
    /// off, nor for a line that starts or ends beside it, or on it, and goes from there away from it or along its side.
    #[test]
    fn a_plate_is_between_two_places() {
        let plate = plate_round(Vec3::ZERO);
        for (a, b, between, what) in [((-5.0, 0.4), (5.0, 0.4), true, "over it"), ((-5.0, 1.2), (5.0, 1.2), true, "5 cm beside it"), ((-5.0, 1.3), (5.0, 1.3), false, "15 cm beside it"),
                                      ((-5.0, 1.6), (0.0, 1.2), false, "to its side"),
                                      ((-5.0, 0.4), (1.75, 1.75), true, "2 cm past its corner"), ((-5.0, 0.8), (1.75, 1.75), false, "0.2 m past it"),
                                      ((-1.2, 0.0), (-5.0, 0.0), false, "from beside it away"), ((-1.2, 0.0), (5.0, 0.0), true, "from beside it over it"),
                                      ((-1.2, 0.0), (-1.2, 5.0), false, "from beside it along it"), ((0.0, 0.0), (5.0, 0.0), false, "from on it")] {
            let [a, b] = [a, b].map(|(x, z): (f32, f32)| Vec3::new(x, 0.0, z));
            assert_eq!((plate.between(a, b), plate.between(b, a)), (between, between), "{what}");
        }
    }

    /// #944: a walk's straight line over a pad's plate goes by the corner of the shortest way round it (`Graph::round_plate`), the other way round where that one
    /// can't be walked; nowhere else for a line that misses the plate, that starts or ends on it, or over a pad the walk takes, or with no way round.
    #[test]
    fn a_walk_s_line_over_a_plate_goes_round_it() {
        let mut g = Graph::new(&[direction(10, 0.0, 0.0, &[]), direction(20, 60.0, 0.0, &[])]);
        g.add_pads(&[pad(&g, 0, 1, 0xA0, false), pad(&g, 1, 0, 0xB0, false)]);
        let (me, to) = (Vec3::new(-5.0, 0.0, 0.4), Vec3::new(5.0, 0.0, 0.4));
        let out = 1.15 + PLATE_ROUND;
        let round = |g: &Graph, me: Vec3, to: Vec3, walked: &dyn Fn(&[Vec3]) -> bool| g.round_plate(me, to, |_| false, |by| walked(by)).map(|p| (p.x, p.z));
        assert_eq!(round(&g, me, to, &|_| true), Some((-out, out)), "by its nearer side");
        assert_eq!(round(&g, me, to, &|by| by.iter().all(|p| p.z < 0.0)), Some((-out, -out)), "by the other");
        assert_eq!(round(&g, me, to, &|by| by.len() == 1), None, "no single corner has the whole way clear");
        assert_eq!(round(&g, me, to, &|_| false), None);
        // (past the first corner the way on is the next one's, and once clear of the plate straight)
        assert_eq!(round(&g, Vec3::new(-out, 0.0, out), to, &|_| true), Some((out, out)));
        assert_eq!(round(&g, Vec3::new(out, 0.0, out), to, &|_| true), None);
        assert_eq!(round(&g, me, Vec3::new(5.0, 0.0, 6.0), &|_| true), None, "the line misses it");
        assert_eq!((round(&g, me, Vec3::new(0.5, 0.0, 0.0), &|_| true), round(&g, Vec3::new(0.5, 0.0, 0.0), to, &|_| true)), (None, None), "to it and from it");
        assert_eq!(g.round_plate(me, to, |p| p.point == 0, |_| true), None, "the walk's own pad");
        assert_eq!((g.plate_between(me, to, |_| false).map(|p| p.point), g.plate_between(me, to, |p| p.point == 0).map(|p| p.point)), (Some(0), None), "the plate itself");
        // (a target up on a deck: the line is looked at level with the walker)
        assert!(round(&g, me, Vec3::new(5.0, 8.0, 0.4), &|_| true).is_some());
    }

    /// #944: the points on two sides of a pad are joined round its plate (`Graph::round_pads`): 1 and 2, whose one way on foot was over the pad's point, by two corners on the
    /// side that has ground, each way with its own links; 3, beside 1, has a short way to it already and is left as it is. A corner no way goes by isn't put in
    /// the graph, and a way the test refuses isn't taken. Two that see each other past the plate are linked straight.
    #[test]
    fn the_points_beside_a_pad_are_joined_round_its_plate() {
        let graph = || {
            let mut g = Graph::new(&[point(1, -5.0, 0.0, &[10, 3]), direction(10, 0.0, 0.0, &[1, 2, 3]), point(2, 5.0, 0.0, &[10]), point(3, -5.0, 1.0, &[10, 1]), direction(20, 60.0, 0.0, &[])]);
            g.add_pads(&[pad(&g, 1, 4, 0xA0, false), pad(&g, 4, 1, 0xB0, false)]);
            g
        };
        let plate = plate_round(Vec3::ZERO);
        let corner = |ground: &'static dyn Fn(Vec3) -> bool| move |_: &Pad, at: Vec3| ground(at).then(|| Node { at, links: vec![], ..Graph::new(&[point(9, 0.0, 0.0, &[])]).nodes[0].clone() });
        let past = |a: &Node, b: &Node| if plate.crosses(a.at, b.at) { Err("over the plate".to_string()) } else { Ok(()) };
        let mut g = graph();
        let (one, two, three) = (g.find(1).unwrap(), g.find(2).unwrap(), g.find(3).unwrap());
        assert!(g.search(Start::Point(one), two, None).is_none(), "cut off by the plate");
        let rounds = g.round_pads(corner(&|p| p.z < 0.0), |n| 0xC0 + n as u32, past);
        let (c, d) = (g.find(0xC1).unwrap(), g.find(0xC2).unwrap());
        let near = |i: u32, x: f32| (g.nodes[i as usize].at - Vec3::new(x, 0.0, -1.75)).length() < 1e-3;
        assert!(near(c, -1.75) && near(d, 1.75), "{:?} {:?}", g.nodes[c as usize].at, g.nodes[d as usize].at);
        assert_eq!(g.corners, [c, d]);
        let path = |g: &Graph, a: u32, b: u32| g.search(Start::Point(a), b, None).map(|f| f.path);
        assert_eq!((path(&g, one, two), path(&g, two, one)), (Some(vec![one, c, d, two]), Some(vec![two, d, c, one])));
        assert_eq!(g.nodes.len(), 9, "the two corners alone: {:?}", g.nodes.iter().map(|n| n.name).collect::<Vec<_>>());
        assert!(!rounds.iter().any(|r| (r.from, r.to) == (one, three) || (r.from, r.to) == (three, one)), "1 and 3 have their way: {rounds:?}");
        assert!(rounds.iter().all(|r| r.by.as_ref().is_some_and(|by| !by.is_empty())) && rounds[0].was.is_none(), "{rounds:?}");
        assert!(g.round_pads(corner(&|p| p.z < 0.0), |n| 0xD0 + n as u32, past).is_empty(), "done once");
        // (the ways the test refuses: the leg between those corners, so none; and with ground at all four, the other side's)
        let held = |a: &Node, b: &Node| if a.at.z < 0.0 && b.at.z < 0.0 { Err("held".to_string()) } else { past(a, b) };
        let mut g = graph();
        assert!(g.round_pads(corner(&|p| p.z < 0.0), |n| 0xC0 + n as u32, held).iter().all(|r| r.by.is_none()));
        assert!(g.nodes.len() == 7 && path(&g, one, two).is_none());
        let mut g = graph();
        g.round_pads(corner(&|_| true), |n| 0xC0 + n as u32, held);
        assert!(path(&g, one, two).is_some_and(|p| p.len() == 4 && p[1..3].iter().all(|&i| g.nodes[i as usize].at.z > 0.0)));
        // (with ground to walk on beside the pair's plate too: the way down the pad and back up by its pair isn't one on foot)
        let mut g = Graph::new(&[point(1, -5.0, 0.0, &[10]), direction(10, 0.0, 0.0, &[1, 2]), point(2, 5.0, 0.0, &[10]), direction(20, 60.0, 0.0, &[4]), point(4, 65.0, 0.0, &[20])]);
        g.add_pads(&[pad(&g, 1, 3, 0xA0, false), pad(&g, 3, 1, 0xB0, false)]);
        let (one, two) = (g.find(1).unwrap(), g.find(2).unwrap());
        assert_eq!((path(&g, one, two).is_some(), g.afoot(one, two)), (true, None));
        // (2 at the plate's side, in sight of 1 past it: the straight link)
        let mut g = graph();
        g.nodes[two as usize].at = Vec3::new(0.0, 0.0, -5.0);
        g.round_pads(corner(&|_| true), |n| 0xC0 + n as u32, past);
        assert_eq!((path(&g, one, two), g.nodes.len()), (Some(vec![one, two]), 7));
    }

    /// #858's review: a goal that plans again while its character waits on a pad's plate keeps the
    /// wait (`Walker::pad_kept`, `keep_pad`, as bf_play's play_routes.rs `plan_within` and `start`
    /// use them): a new walk at the same entry steps off PAD_WAIT after the first walk came onto the
    /// plate, one without the kept wait PAD_HERE after its own first step (#944); a walk at another entry
    /// doesn't take it.
    #[test]
    fn a_new_walk_at_the_pad_s_entry_keeps_its_wait() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        let ea = g.find(0xA0).unwrap();
        let route = g.plan(Vec3::new(-6.0, 0.0, 0.0), g.find(1), Dest::Point(g.find(4).unwrap()), None, &open).unwrap().0;
        let own = g.find(1);
        let on = Vec3::new(-0.3, 0.0, 0.0);
        // (the first walk comes up to the plate and is on it from 0.1 s to 0.5 s, a step every 0.1 s)
        let mut w = Walker::start(&mut g, &route, false, own);
        w.step(&mut g, Vec3::new(-3.0, 0.0, 0.0), on, false, ARRIVE, 0.0, &open);
        for k in 1..=5 {
            assert_eq!(w.step(&mut g, on, on, false, ARRIVE, k as f32 * 0.1, &open).pad, None);
        }
        let kept = w.pad_kept();
        assert_eq!(kept.map(|(entry, w)| (entry, w.off)), Some((ea, None)));
        // (when a new walk steps off, stepping on from 0.6 s)
        let off = |w: &mut Walker, g: &mut Graph| {
            (6..=30).find(|&k| w.step(g, on, on, false, ARRIVE, k as f32 * 0.1, &open).pad.is_some()).map(|k| k as f32 * 0.1)
        };
        let mut again = Walker::start(&mut g, &route, false, own);
        again.keep_pad(kept);
        let t = off(&mut again, &mut g).unwrap();
        assert!((t - 0.1 - PAD_WAIT).abs() < 0.15, "kept: off at {t} s");
        let mut fresh = Walker::start(&mut g, &route, false, own);
        let t = off(&mut fresh, &mut g).unwrap();
        assert!((t - 0.6 - PAD_HERE).abs() < 0.15, "not kept: off at {t} s");
        // (a walk whose entry is another, 1 before the pad's: the wait isn't its)
        let other = Route { entries: [g.find(1).unwrap(), ea, b].iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped: None };
        let mut elsewhere = Walker::start(&mut g, &other, false, own);
        elsewhere.keep_pad(kept);
        assert_eq!(elsewhere.pad, None);
    }

    /// #858's review: a plate the walk hadn't come to warps the character (the walk at 1, before
    /// the pad's entry, as stage C's catch-up left it): the pad's entry is reached by its warp at
    /// once and the walk goes on from the pair's point, not back toward 1; a character that
    /// wasn't warped walks on to 1; a pad's entry two entries on is taken too.
    #[test]
    fn a_warp_before_the_walk_came_to_the_pad_is_its_warp() {
        let mut g = two_pads();
        let (a, b) = (g.find(10).unwrap(), g.find(20).unwrap());
        g.add_pads(&[pad(&g, a, b, 0xA0, true), pad(&g, b, a, 0xB0, true)]);
        let (one, two, four, ea) = (g.find(1).unwrap(), g.find(2).unwrap(), g.find(4).unwrap(), g.find(0xA0).unwrap());
        let route = |names: &[u32]| Route { entries: names.iter().map(|&p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(), dropped: None };
        let (over, short) = (route(&[one, ea, b, four]), route(&[two, one, ea, b, four]));
        let warped = Vec3::new(60.2, 1.0, 0.0);
        let mut w = Walker::start(&mut g, &over, false, None);
        let s = w.step(&mut g, Vec3::new(-3.0, 0.0, 0.0), Vec3::new(-3.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
        assert_eq!((s.ahead, s.reached, w.index), (None, None, 0));
        let s = w.step(&mut g, warped, warped, false, ARRIVE, 0.1, &open);
        assert_eq!((s.ahead, s.reached, w.index, s.target), (Some(Some(one)), Some((Some(ea), kind::DIRECTION)), 2, Vec3::new(60.0, 0.0, 0.0)));
        let mut w = Walker::start(&mut g, &short, false, None);
        let s = w.step(&mut g, warped, warped, false, ARRIVE, 0.0, &open);
        assert_eq!((s.ahead, s.reached, w.index), (Some(Some(two)), Some((Some(ea), kind::DIRECTION)), 3));
    }

    /// #858's review: the walk's own lines from the character keep off a pad's plate
    /// (`Graph::crosses_plate`): with a plate in the corner of 1 -> 3 -> 2 (none of the links over
    /// it), the plan doesn't drop 1 for a straight line to 3 over it, the walk doesn't skip 3 for
    /// one to 2, and the corner rule holds it to 3 when the line on to 2 cuts over it. Without the
    /// pad all three go straight, and so does the skip over the plate of the pad the route takes
    /// next (`next_two`).
    #[test]
    fn the_walk_keeps_its_lines_off_the_pads_plates() {
        let corner = |pads: bool| {
            let mut g = Graph::new(&[point(1, -6.0, 0.0, &[3]), point(3, 0.0, 0.0, &[2]), point(2, 0.0, -6.0, &[]), direction(10, -2.5, -2.5, &[]),
                                     direction(20, 60.0, 0.0, &[])]);
            if pads {
                g.add_pads(&[pad(&g, 3, 4, 0xA0, false), pad(&g, 4, 3, 0xB0, false)]);
            }
            g
        };
        let route = |g: &Graph, names: &[u32]| Route { entries: names.iter().map(|&n| g.find(n).unwrap()).map(|p| Entry { at: g.nodes[p as usize].at, point: Some(p) }).collect(),
                                                       dropped: None };
        for pads in [true, false] {
            let mut g = corner(pads);
            assert_eq!(g.crosses_plate(Vec3::new(-4.0, 0.0, -4.0), Vec3::ZERO, &[]), pads);
            assert!(!g.crosses_plate(Vec3::new(-6.0, 0.0, 0.0), Vec3::ZERO, &[]) && !g.crosses_plate(Vec3::ZERO, Vec3::new(0.0, 0.0, -6.0), &[]), "the links miss it");
            assert!(!g.crosses_plate(Vec3::new(-2.5, 0.0, -2.5), Vec3::new(-4.0, 0.0, 2.0), &[]), "a line from the plate, the walk off it, isn't over it");
            // (the drop: from south-west of the plate, the line to 3 over it)
            let planned = g.plan(Vec3::new(-4.0, 0.0, -4.0), g.find(1), Dest::Point(g.find(2).unwrap()), None, &open).unwrap().0;
            assert_eq!((names(&g, &planned.entries.iter().map(|e| e.point.unwrap()).collect::<Vec<_>>()), planned.dropped.is_some()),
                       if pads { (vec![1, 3, 2], false) } else { (vec![3, 2], true) });
            // (the skip: at 1, the line on to 2 over it)
            let r = route(&g, &[1, 3, 2]);
            let mut w = Walker::start(&mut g, &r, false, None);
            let s = w.step(&mut g, Vec3::new(-6.0, 0.0, 0.0), Vec3::new(-6.1, 0.0, 0.0), false, ARRIVE, 0.0, &open);
            assert_eq!((s.skipped.is_some(), w.index), if pads { (false, 1) } else { (true, 2) });
            // (the corner: 1.9 m short of 3, the line on to 2 cuts over it: held to 0.6 m)
            let r = route(&g, &[3, 2]);
            let mut w = Walker::start(&mut g, &r, false, None);
            let s = w.step(&mut g, Vec3::new(-1.9, 0.0, 0.0), Vec3::new(-2.0, 0.0, 0.0), false, ARRIVE, 0.0, &open);
            assert_eq!((s.corner.is_some(), w.index), if pads { (true, 0) } else { (false, 1) });
            if pads {
                let s = w.step(&mut g, Vec3::new(-0.5, 0.0, 0.0), Vec3::new(-1.9, 0.0, 0.0), false, ARRIVE, 0.0, &open);
                assert_eq!((s.reached.map(|r| r.0), w.index), (Some(g.find(3)), 1));
                // (the pad the walk takes next, its entry after the line's end, doesn't count: the
                // skip at 1 over its plate is taken, its warp the route's own)
                let ea = g.find(0xA0).unwrap();
                assert!(!g.crosses_plate(Vec3::new(-4.0, 0.0, -4.0), Vec3::ZERO, &[Entry { at: g.nodes[ea as usize].at, point: Some(ea) }]));
                let r = route(&g, &[1, 3, 2, 0xA0, 20]);
                let mut w = Walker::start(&mut g, &r, false, None);
                let s = w.step(&mut g, Vec3::new(-6.0, 0.0, 0.0), Vec3::new(-6.1, 0.0, 0.0), false, ARRIVE, 0.0, &open);
                assert_eq!((s.skipped.is_some(), w.index), (true, 2));
            }
        }
    }

    /// The walk graph of a map made with the map editor (#720, bf/walk_field.rs) with the collision `a`, for one
    /// at `seed`: a point 0.45 m over each of the generator's (bf_play's play_nav.rs `made_point`), its links and
    /// its ground.
    fn made_graph(a: &crate::arena::Arena, seed: Vec3) -> Graph {
        let m = crate::bf::walk_field::tests::make_of(a, &[seed]);
        let mut g = Graph::default();
        for (k, p) in m.points.iter().enumerate() {
            g.push(&WorldPoint { at: p.at + Vec3::Y * 0.45, ..point(k as u32 + 1, 0.0, 0.0, &[]) });
        }
        for (n, to) in g.nodes.iter_mut().zip(m.links) {
            n.links = to;
        }
        g.made = Some(Arc::new(m.made));
        g
    }

    /// The map editor's ground, flat, from -16 to 16 m along x and z, with `boxes` 3 m high on it, each from its
    /// least corner (x, z) to its greatest.
    fn flat_with(boxes: &[(Vec2, Vec2)]) -> crate::arena::Arena {
        let grid = crate::arena::GroundGrid { origin: Vec2::splat(-16.0), spacing: 1.0, cells: 32 };
        let sides: Vec<([Vec3; 3], u8)> = boxes.iter().flat_map(|&(lo, hi)| {
            let c = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
            (0..4).flat_map(move |k| {
                let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
                let (a, b) = (c[k], c[(k + 1) % 4]);
                [([at(a, 0.0), at(b, 3.0), at(b, 0.0)], 0), ([at(a, 0.0), at(a, 3.0), at(b, 3.0)], 0)]
            })
        }).collect();
        crate::arena::Arena::ending_at_ground(grid, &vec![0.0; grid.side().pow(2)], 0.0).with_piece(&sides, bevy::math::Mat4::IDENTITY).0
    }

    /// Flat ground with a pillar 0.4 m thick at (2, 0.9): in the middle of a block's south side, off the block's
    /// point.
    fn by_a_pillar() -> crate::arena::Arena {
        flat_with(&[(Vec2::new(1.8, 0.7), Vec2::new(2.2, 1.1))])
    }

    /// The walk's way on past a point on a made map (#720, `way_open`): along an alley with pillars on both sides, 1.5 m
    /// between them, nothing holds it at a point, where the game's corridor, 0.8 m either side, holds it again and
    /// again; at the alley's end, where the way turns off round the wall, the corner holds it till the next point is
    /// straight ahead.
    #[test]
    fn on_a_made_map_the_way_on_is_the_ground_s() {
        let v = Vec2::new;
        let pillars = (0..14).flat_map(|k| [0.75, -1.25].map(|z| v(-13.3 + 2.0 * k as f32, z))).filter(|p| p.y > 0.0 || p.x < 5.0).map(|p| (p, p + 0.5));
        let a = flat_with(&pillars.chain([(v(-14.0, 1.25), v(14.0, 1.5)), (v(-14.0, -1.5), v(5.2, -1.25))]).collect::<Vec<_>>());
        let ray = |p: Vec3, q: Vec3, most: f32| p.distance(q) <= most && a.ray(p, (q - p).normalize(), p.distance(q)).is_none();
        let mut g = made_graph(&a, Vec3::new(-12.0, 0.0, 0.0));
        let made = g.made.clone();
        let ground = made.clone().unwrap();
        let (from, to) = (ground.point_at(Vec3::new(-12.0, 0.0, 0.0)).unwrap(), ground.point_at(Vec3::new(6.0, 0.0, -8.0)).unwrap());
        let start = g.nodes[from as usize].at.with_y(HIPS);
        let (route, _) = g.plan(start, Some(from), Dest::Point(to), None, &ray).unwrap();
        // (0.4 m a step straight at the walk's target: the points it was held at, and each place it left a point from with the
        // next one's)
        let mut walk = |by_the_ground: bool| {
            g.made = made.clone().filter(|_| by_the_ground);
            let mut w = Walker::start(&mut g, &route, false, None);
            let (mut held, mut left, mut me, mut last) = (HashSet::new(), vec![], start, start);
            for _ in 0..200 {
                let s = w.step(&mut g, me, last, false, ARRIVE, 0.0, &ray);
                held.extend(s.corner.map(|p| (p, g.nodes[p as usize].at.xz().round().as_ivec2())));
                if !w.walking() {
                    return (held, left);
                }
                if let (Some(_), Some(on)) = (s.reached, w.current()) {
                    left.push((me, g.nodes[on as usize].at));
                }
                last = me;
                me += (s.target.with_y(HIPS) - me).clamp_length_max(0.4);
            }
            panic!("never there: at {me}");
        };
        let (held, left) = walk(true);
        assert!(held.len() == 1 && held.iter().all(|h| h.1.x > 4 && h.1.y == 0), "held at the alley's end alone: {held:?}");
        assert!(left.len() > 2 && left.iter().all(|&(me, on)| ground.line(me - Vec3::Y * HIPS, on)), "straight on from each: {left:?}");
        let (held, _) = walk(false);
        assert!(held.len() >= 4, "the game's corridor holds it at {held:?}");
    }

    /// The own point on a made map (#720) is the one of the floor under the feet, wherever the character stands, one it
    /// has a straight way to on that floor; a jump keeps the one it left the ground by. Off the ground the nearest floor's
    /// in sight is taken, looked for at once and then every 0.25 s, the one it has kept between.
    #[test]
    fn on_a_made_map_the_own_point_is_the_floor_s() {
        let g = made_graph(&crate::bf::walk_field::tests::two_floors(), Vec3::new(-10.0, 0.0, 0.0));
        let made = g.made.as_ref().unwrap();
        let hips = |x: f32, y: f32, z: f32| Vec3::new(x, y + HIPS, z);
        let mut own = OwnPoint::spawned();
        let mut stood = 0;
        for k in 0..20 * 20 * 2 {
            let (x, z, y) = ((k % 20) as f32 * 0.7 - 6.9, (k / 20 % 20) as f32 * 0.7 - 6.9, (k / 400) as f32 * 3.0);
            let Some(p) = made.point_at(Vec3::new(x, y, z)) else { continue };
            own.update(&g, hips(x, y, z), 0.01, false, &open, &|_, _| true);
            assert_eq!(own.point, Some(p), "at ({x}, {y}, {z})");
            assert!(g.straight(hips(x, y, z), g.nodes[p as usize].at + Vec3::Y * HIPS), "a straight way to it");
            assert_eq!(g.nearest_valid(hips(x, y, z)), Some(p), "the nearest to a place there too");
            stood += 1;
        }
        assert!(stood > 300, "{stood}");
        let (low, high) = (made.point_at(Vec3::new(-6.0, 0.0, 0.0)), made.point_at(Vec3::new(0.0, 3.0, 0.0)));
        // (up from the ground onto the plate: its point once it stands there, not in the jump)
        own.update(&g, hips(-6.0, 0.0, 0.0), 0.01, false, &open, &|_, _| true);
        assert_eq!(own.update(&g, hips(0.0, 3.0, 0.0), 0.01, true, &open, &|_, _| true), None);
        assert_eq!(own.point, low);
        own.update(&g, hips(0.0, 3.0, 0.0), 0.01, false, &open, &|_, _| true);
        assert_eq!(own.point, high);
        // (off the map's edge by a metre, where the ground's nearest point is the edge's)
        let edge = made.point_at(Vec3::new(15.7, 0.0, 0.3));
        own.update(&g, hips(16.8, 0.0, 0.3), 0.01, false, &open, &|_, _| true);
        assert_eq!(own.point, edge, "looked for at once, the last look long ago");
        own.point = low;
        assert_eq!(own.update(&g, hips(16.8, 0.0, 0.6), 0.01, false, &open, &|_, _| true), None, "and again only after 0.25 s");
        assert_eq!(own.point, low);
        own.update(&g, hips(16.8, 0.0, 0.6), 0.3, false, &open, &|_, _| true);
        assert_eq!(own.point, edge);
        own.point = low;
        own.update(&g, hips(16.8, 0.0, 0.6), 1.0, false, &open, &|_, _| true);
        assert_eq!(own.point, low, "standing still only after 2 s");
        own.update(&g, hips(16.8, 0.0, 0.6), 1.1, false, &open, &|_, _| true);
        assert_eq!(own.point, edge);
    }

    /// The own point on a made map is one the character can walk to (#720): on a tower's top that has no points, 8 m over the ground, it
    /// has none, and the ground's point nearest it is known for whoever comes to it; on the ground off its edge it has the
    /// edge's, as far as a body gets there. Between the parts of a graph nothing leads (`joined`): no route is looked for.
    #[test]
    fn on_a_made_map_the_own_point_is_one_it_can_walk_to() {
        let top = |high: f32| crate::bf::walk_field::tests::plate(Vec3::new(-2.0, high, -2.0), Vec3::new(2.0, high, 2.0));
        let tower = flat_with(&[]).with_piece(&top(8.0), bevy::math::Mat4::IDENTITY).0;
        let g = made_graph(&tower, Vec3::new(-10.0, 0.0, 0.0));
        let (up, down) = (Vec3::new(0.3, 8.0 + HIPS, 0.3), Vec3::new(16.8, HIPS, 0.3));
        let under = g.nearest_valid(up);
        assert!(under.is_some() && g.nodes.iter().all(|n| n.at.y < 1.0), "no point on the top");
        // (asked for each point it looks at, and there is none; then of one it had before it was put up there)
        let mut own = OwnPoint::spawned();
        assert_eq!(own.update(&g, up, 0.01, false, &open, &|_, _| false), None);
        assert_eq!((own.point, own.near), (None, under));
        own = OwnPoint { point: under, ..OwnPoint::spawned() };
        assert_eq!(own.update(&g, up, 0.3, false, &open, &|_, _| false), Some(OwnChange::Lost));
        assert_eq!((own.point, own.near), (None, under));
        // (and with a way there)
        assert_eq!(own.update(&g, up, 2.1, false, &open, &|_, p| Some(p) == under), under.map(OwnChange::Near));
        assert_eq!((own.point, own.near), (under, None));
        own = OwnPoint::spawned();
        own.update(&g, down, 0.01, false, &open, &|_, _| false);
        assert_eq!(own.point, None);
        own.update(&g, down, 2.1, false, &open, &|_, _| true);
        assert_eq!(own.point, g.made.as_ref().unwrap().point_at(Vec3::new(15.7, 0.0, 0.3)));
        // (as near to two points, it keeps the one it has until another is 2 m nearer)
        let sides = [0.0, 1.0].map(|x| g.nearest_valid(Vec3::new(x * 4.0 - 2.0, 8.0 + HIPS, 0.3)).unwrap());
        assert_ne!(sides[0], sides[1]);
        for had in sides {
            own = OwnPoint { point: None, near: Some(had), ..OwnPoint::spawned() };
            own.update(&g, up, 0.01, false, &open, &|_, _| false);
            assert_eq!((own.point, own.near), (None, Some(had)), "no way to it");
            own = OwnPoint { point: Some(had), ..OwnPoint::spawned() };
            own.update(&g, up, 0.3, false, &open, &|_, _| true);
            assert_eq!(own.point, Some(had));
        }
        // (one with a part of its own on the top: the two are apart)
        let on = crate::bf::walk_field::tests::make_of(&tower, &[Vec3::new(-10.0, 0.0, 0.0), Vec3::new(0.0, 8.0, 0.0)]);
        let mut g = Graph::default();
        for (k, (p, to)) in on.points.iter().zip(&on.links).enumerate() {
            g.push(&WorldPoint { at: p.at + Vec3::Y * 0.45, ..point(k as u32 + 1, 0.0, 0.0, &[]) });
            g.nodes[k].links.clone_from(to);
        }
        g.made = Some(Arc::new(on.made));
        let at = |x: f32, y: f32| g.made.as_ref().unwrap().point_at(Vec3::new(x, y, 0.3));
        let (low, far, high) = (at(-10.0, 0.0), at(10.0, 0.0), at(0.3, 8.0));
        assert!(g.joined(low, far) && !g.joined(low, high) && !g.joined(low, None) && !g.joined(None, None));
        assert_eq!(g.plan(down, low, Dest::Point(high.unwrap()), None, &open).err(), Some(NoRoute::Unreachable));
        assert!(g.plan(down, low, Dest::Point(far.unwrap()), None, &open).is_ok());
        g.made = None;
        assert!(g.joined(low, high) && g.joined(None, None), "a level's: the search says");
    }

    /// From a character's place to a position by the same point (#720): straight there where the made map's ground is
    /// straight, by the point first where something stands between. A level's graph always goes straight, as the
    /// game's does.
    #[test]
    fn on_a_made_map_a_position_by_the_same_point_may_be_round_a_pillar() {
        let mut g = made_graph(&by_a_pillar(), Vec3::ZERO);
        let hips = |x: f32, z: f32| Vec3::new(x, HIPS, z);
        let own = |g: &Graph, at: Vec3| g.made.as_ref().unwrap().point_at(at - Vec3::Y * HIPS);
        let (from, behind, beside) = (hips(0.75, 0.75), hips(3.25, 0.75), hips(0.75, 2.75));
        let p = own(&g, from).unwrap();
        assert!(own(&g, behind) == Some(p) && own(&g, beside) == Some(p), "one block's point");
        let ends = |g: &Graph, to: Vec3| g.plan(from, Some(p), Dest::Character { at: to, point: Some(p) }, None, &open).unwrap().0.entries.iter().map(|e| (e.point, e.at)).collect::<Vec<_>>();
        assert_eq!(ends(&g, beside), [(None, beside)]);
        assert_eq!(ends(&g, behind), [(Some(p), g.nodes[p as usize].at), (None, behind)]);
        g.made = None;
        assert_eq!(ends(&g, behind), [(None, behind)]);
    }

    /// A made graph's search (#720) finds as short a way as the game's rule does on it, from corner to corner of 64
    /// points, and looks at fewer of them.
    #[test]
    fn a_made_graph_s_search_looks_at_less_of_it() {
        let mut g = made_graph(&by_a_pillar(), Vec3::ZERO);
        let at = |x: f32, z: f32| g.made.as_ref().unwrap().point_at(Vec3::new(x, 0.0, z)).unwrap();
        let (from, to) = (at(-14.0, -14.0), at(14.0, 6.0));
        let look = |g: &Graph| {
            let found = g.search(Start::Point(from), to, None).unwrap();
            (found.path.windows(2).map(|w| g.nodes[w[0] as usize].at.distance(g.nodes[w[1] as usize].at)).sum::<f32>(), found.popped)
        };
        let (made, made_popped) = look(&g);
        g.made = None;
        let (game, game_popped) = look(&g);
        assert!(made <= game * 1.02 && made_popped * 2 < game_popped, "{made} m over {made_popped} points, {game} m over {game_popped}");
    }
}
