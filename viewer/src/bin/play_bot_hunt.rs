//! A deathmatch bot's hunt and roam (#810, viewer/docs/brain/bots.md "The hunt and the roam"): Reloaded's own base goal for a
//! deathmatch bot (`Brain::bot`, play_brain.rs), an add-on to the campaign brain the bot runs (#854), which takes the place of
//! the base goal its personality draws (GOAL_IDLE_VARY for every bot type but the Molotov Mutant, whose is GOAL_IDLE) once the
//! bot has been calm a while. The game's deathmatch has no AI at all (todo/dm-bots/leads.md §1.1), so only the walk is the
//! game's: GOAL_PURSUE's (start 0x2c630, update FUN_0002c730). The rules are the product owner's calls on #810 (2026-12-20, the
//! ticket's eight decisions); the reading is todo/810-bots-on-the-move/leads.md §4.1, its way (b).
//!
//!  - **Its rank** is EVT_BASE's, 1, the lowest of all, so every goal of the brain outranks it as it does the base goal: the
//!    fight (EVT_ENEMY_SEEN, 18), a heard shot's GOAL_INVESTIGATE (13, the hearing rule FUN_0004d230) and the friends' calls
//!    (14.1-14.3, play_alarm.rs), the dodges, the hit reactions and the throws. It runs where play_brain.rs `calm` runs the base
//!    goal: with no contact known (the fight over), and with contacts known but no fight's event queued (the target pick has
//!    given its target up). It makes no contact of its own: the scan sights a hostile on the way and the fight runs, which is
//!    PURSUE's own end (a contact seen 0.1 s) done by the brain. Whatever takes the bot over, the hunt starts again once that is
//!    over, as a base goal's start runs each time a goal above it pops (FUN_000377b0 at 0x37d85): IDLE_VARY's rule, `next_frame`
//!    and `Hunt::last`. The one exception is a look-around (below).
//!  - **When** (decision 2): after HUNT_DELAY s of calm, the frames in a row its update ran, a counted look-around's among them.
//!    Meanwhile the personality's base goal runs: IDLE_VARY's start and its first draw, a pause or a short walk.
//!  - **A look-around** (#913, every bot type's since #937, Reloaded's own): GOAL_INVESTIGATE_GUARD only turns, for a second or
//!    so. Every bot type draws it for a footstep and a friend's death, the Lesser Priest for a heard shot too, and each one would
//!    restart the count: a bot that hears steps, or the Priest the shots of a fight elsewhere every 1-2 s, would hardly ever hunt.
//!    So its frames count as calm (`look`), and the hunt goes on after it, planned again from the bot's own world point (a roam
//!    draws a new start point: the goal's end reset the route). Every other goal over the hunt still sets it aside, a walk to a
//!    noise among them (GOAL_INVESTIGATE, a heard shot's for every other bot type), but for one to the bot's own world point, where
//!    it is already (#951).
//!  - **Whom** (decision 1): the nearest living character hostile to it (`damage::hostile`: in a free-for-all everyone else, the
//!    player too), by the straight distance between their positions; those at one distance in the order of the bot's seeded
//!    draws (`Player::random`, so that a capture repeats, #240). A candidate with no route is struck out and the next one
//!    tried: the bot or the candidate with no world point of its own (a map with no walk graph: none of the arenas since
//!    #851 gave mp4 its walk grid), or no route between their points (mp7's raised floors, #858). Decision 7: the Lesser
//!    Priest, whose personality has no PURSUE (no EVT_USER0, no EVT_TGT_LOST_SIGHT), hunts too.
//!  - **Where** (decision 3): PURSUE's walk, a route to the target's own world point (FUN_000416a0, `routes::plan` with
//!    `Dest::Character`) walked within 2 m (FUN_00026d80, `nav::ARRIVE`), planned again at its end to where the target is now
//!    (PURSUE's update runs its start again there: the game's all-knowing re-plan). A refused plan ends the hunt and the pick
//!    runs again. Within 2 m of the target at a route's end it heads straight at it, as PURSUE's walk does after its start
//!    again finds the one-entry route to the target's place, without asking for that route each frame.
//!  - **A target it can't see from there** (#939, Reloaded's own; todo/939-hunt-wall/leads.md). A route between two characters with
//!    the same own point is one entry, the target's place, and nothing tests that line (FUN_000416a0; FUN_00041320's corridor needs
//!    two entries). The own point is the nearest (FUN_0014f860), whatever stands between, so a bot ran into the wall its target was
//!    behind, or round and round on the floor he was under, and planned the same line again every 2 s, for minutes. The campaign's
//!    chase does the same but is let off: its contact is forgotten after 15 s. So on the last of the way (a leg to a bare place, or
//!    within 2 m of him across) a bot that for HELD s gets no nearer to him, with no fight started, runs to the first world point,
//!    by links, that one could start from (`Search`, `Build::sees`: GOAL_REPOSITION_LOS_TO_TGT's look, FUN_0002a110, taken from one
//!    link to a flood), one within the 15 m the scan identifies him at once from before any farther one (FUN_00054f90), and stands
//!    there facing him: the scan sights him and the fight runs, as ever. With no such point within 30 m of its own, no fight from it, or
//!    the way there lost twice (it is planned again from where the stuck rule ended it, once, #951), he is left out of the pick for 15 s or
//!    until he has moved 2 m (the product owner's call on #939), and the pick runs again: the next hostile, or the roam. As it sets off from
//!    the wall its feelers are off for a moment (OFF_THE_WALL), and #933's count of its hold there is cut back to leave it as long
//!    (`off_the_wall`, #951). Once he has moved 2 m on the way to such a point the hunt is after him as before. For a bot that a
//!    teleporter pad on the straight line at him takes off nothing counts till that route has ended (AWAY; since #944 that line goes
//!    round the pad's plate, play_routes.rs `round_plate`). One that was held on this
//!    same way from where it stands before the hunt began, by its chase mostly (#933, play_routes.rs `walk_held`), looks for the point at
//!    once (`held_before`, #951).
//!  - **How long it stands there** (#951, the product owner's call): as long as its scan sees him and has yet to identify him, wherever
//!    he goes meanwhile (FUN_00054f90, `Sensor::identifying`: from 15 m or more that takes unbroken sight, by his stealth: 0.7 s of most
//!    of a deathmatch's characters as they stand, 4.7 s of Reloaded's marines). Out of its sight, or identified with its shot not clear, he
//!    is given up after VIEW_STAND s of that in all; and after VIEW_LONGEST s there whatever it sees, so that a sight that comes and goes
//!    doesn't keep it there for good.
//!  - **Whoever hurts it** (#951, the product owner's call: a bot that is hit recognises whoever hit it and fights back at once). Its sense
//!    step makes him a contact it has identified and has their pair's lines cast that frame (play_brain.rs `hit_by`), so one in its sight is
//!    its target by the game's own pick, whatever way it faces: a fight, and no hunt. One the pick can't take, a wall between them or he too
//!    far off, the hunt goes after at once (`hit_by`, `turn_on`): the 3 s of calm aren't waited for, whoever it was after is dropped, and a
//!    stand at a point that saw him ends. That is the campaign brain's own answer to a hit from someone it doesn't know: EVT_DAMAGED_NO_ENEMIES
//!    spawns EVT_USER0, GOAL_PURSUE after him at 17 (a grenade's blast does too), a chase Reloaded's brains don't run otherwise. So till the
//!    fight has him, he's dead, or 15 s pass without another hit, the hunt ranks 17 and no noise and no friend's call takes the bot off
//!    (`outrank`). The first of two who hurt it stays the one it goes after. A hit also ends the 15 s it leaves him alone, unless its look for a
//!    point that sees him, made since he first hurt it, has come to nothing and he is where he was then (`Struck::looked`); and a look-around
//!    (play_brain.rs `think`: a friend's death's is over the fight).
//!  - **What it hears of whom it knows of** (#951, Reloaded's own): a shot or a step of the one the hunt is after, or of one it leaves alone,
//!    and a friend's call about him, are passed over (`known`, play_alarm.rs `pass_over`). They'd only send it to his own world point, or turn
//!    it to that, and the hunt goes there too, or has been and found nothing: beside a player it couldn't see who kept shooting, or was shot
//!    at by its friends, a bot stood for as long as that lasted. The campaign's own chase (GOAL_PURSUE at EVT_USER0's 17) isn't taken off by
//!    them either. So are those of one it was held on the straight way to, from where it stands, before the hunt has begun (`held_before`): his
//!    own world point is the bot's. Anyone else's still set the hunt aside.
//!  - **A way that starts behind it** (#951, Reloaded's own): the hunt's and the roam's are come about to at a walk, for the 1.5 s the squad's follow
//!    turns to a new route in (`come_about`, FUN_00058740), and unless it is a leg straight at the target with the feelers off and #933's count of a
//!    hold it is in cut back, as off the wall (`off_the_wall`).
//!  - **The pace** (decision 5): a run, FUN_0004d970's mode 3, held to the pace level and slowed near the way's end (`Move::held`,
//!    as PURSUE asks its dash, mode 4; GOAL_INVESTIGATE's CLOSE runs at 3); the gun raised, as PURSUE's (`go`'s `ready`; `calm`
//!    raises it unless a skill's motion holds the character, as the fight's walks).
//!  - **Its end**: the target dead or out of the world (`follow::Lead::alive`: one waiting to respawn, 6.0 s, [0x414d9c]), its
//!    route refused, or the hunt set aside by a goal over it (the fight once the target or anyone else is sighted, a heard
//!    shot's walk, a call, a hit reaction).
//!  - **The roam** (decision 8): with no one to hunt (everyone else dead or waiting to respawn, or every route refused), a route
//!    to one of the map's start points drawn with the bot's draws (the one it stands on left out, a refused one struck out and
//!    another drawn), walked at a run with the gun down as the scripted GOAL_IDLE walks (play_ai_triggers.rs), another drawn at
//!    its end; the pick is tried again every HUNT_RETRY s meanwhile. With no start point to go to either, the personality's
//!    base goal runs until the next try.
//!  - **No 60 s crouch** (decision 6): IDLE_VARY's lock (0x28660) is off for a bot (play_idle_vary.rs `update`'s `locks`).
//!
//! Test hooks: BF_BRAIN_LOG=1 (the hunt taking over after its delay, each pick with its candidates nearest first, their
//! distances and refusals, the re-plans, the ends: the target dead, the route refused, the hunt set aside and by what; a
//! counted look-around and the hunt going on after it; a target it gets no nearer to, the point that sees him or why he is left
//! alone, and when he is taken up again, #939; the turn on whoever hurt it, #951; the roam's draws, refusals and arrivals: nothing of the wall clock, so that two runs
//! of one recipe give the same lines, #951); BF_GOAL_WATCH names the goal BOT_HUNT or BOT_ROAM, the hunt's target in the target column.

use bf_viewer::bf::nav::{self, Dest, Graph, NoRoute};

use super::goals::Move;
use super::*;

/// The calm (s) before the hunt takes the base goal's place: the product owner's call on #810 (decision 2).
pub const HUNT_DELAY: f32 = 3.0;
/// How long (s) a bot with no one to hunt roams, or runs its base goal, before the pick is tried again: Reloaded's own (#810,
/// decision 8), half the respawn's wait (6.0 s, [0x414d9c], play_slots.rs), so a character killed is hunted again within 3 s of
/// its respawn.
pub const HUNT_RETRY: f32 = 3.0;
/// The hunt's and the roam's pace: FUN_0004d970's mode 3, a run (#810, decision 5; GOAL_PURSUE's own is the dash, mode 4).
const RUN: i32 = 3;
/// How long (s) in a row a bot on the last of its way runs and gets no nearer to its target (HEADWAY) before it looks for a point that sees him
/// (#939): Reloaded's own, a fit. Most bots sight him by running on, sooner than by a way round. On 66 runs of the hunt without the look
/// (three bot types put at 22 places in mp1-4 and mp6-8, a standing player behind something there) this wait has 21 bots look, 6 of which
/// sight him within 2 s anyway; with 1 s it would be 27 and 11, with 0.5 s 44 and 25. With 2 s it would be 17 and 3, but four more of the
/// bots that take over 5 s would never look: the stuck rule ends the route by then (play_routes.rs STUCK_AFTER), and the next can start with
/// a leg to a point.
const HELD: f32 = 1.5;
/// How much nearer (m) to its target a bot's own running brings it for that count to start again (#939): Reloaded's own, as far as #939's
/// runs let a bot move and still count it as walking in place. In HELD s a run goes over ten times as far.
const HEADWAY: f32 = 0.5;
/// How far (m) a bot is from where that count started for it to stand still till the route has ended (#939): Reloaded's own. A teleporter pad
/// on the straight line at him has taken it off, 76 to 91 m on mp6 and mp8 in #939's runs. It runs on straight at him from there, until the
/// stuck rule ends that route 2 s later and it plans one from where it is: held at a wall in those 2 s it would look for a point there, where
/// none sees him, and leave him alone. The bots held at one spot strayed 7.8 m at most. Since #944 the line goes round the pad's plate
/// (play_routes.rs `round_plate`), so this is for a bot that comes onto one some other way, down from a ledge over it say.
const AWAY: f32 = 10.0;
/// How long (s) a bot's feelers are off as it sets off from where it was held (#939), and as it comes about to a world point that lies behind it
/// (#951, `come_about`): the game's own time for them at a shut door (FUN_00026820, brain+0x924 = 0x3fc00000, play_routes.rs
/// DOOR_FEELERS_OFF), used here by Reloaded's own rule. Its new way mostly starts behind it. At a walk
/// the feelers, which still meet the wall (FUN_00018c40), turn it one way and the plain way back the other, a frame each, and the turn's rate
/// starts again at each change (FUN_00019af0): in #939's runs it went on walking at mp1's corner for up to 6.3 s more, until the stuck rule.
/// The feelers are one timer (brain+0x924, `Avoid::feelers_off`), and a dodge's side test asks the same ones (FUN_0003fff0 by FUN_00018c40,
/// play_vary.rs `blocked`): for these 1.5 s a bot that is shot at takes either side as clear and may dodge into the wall it sets off from, as
/// the game's own does for the 1.5 s after a shut door (#951). #933's count of its hold there is cut back to leave it as long, too
/// (`off_the_wall`, #951).
const OFF_THE_WALL: f32 = 1.5;
/// How far (m, 3D) from the bot's own world point it looks for one (#939): the farthest GOAL_ATTACK_COVER's start looks for a cover
/// point (FUN_0002f270 called at 0x2f8e0, play_cover.rs MAX_RADIUS).
const VIEW_WITHIN: f32 = 30.0;
/// The most points the look tests in a frame (#939), so that its cost is bounded: Reloaded's own.
const VIEW_TESTS: usize = 16;
/// How long (s) a bot stands at that point, turned to its target, with nothing to wait for (#939 and #951, the product owner's calls): the time its
/// scan doesn't see him and the time it does with him identified already, when only its gun's line keeps the fight from starting, added up
/// (`Stand::idle`). The longest turn of a look-around (1.3 s, #937's runs) and the longest a calm pair goes between two tests (1.93 s: 1.5 s and
/// the stagger's 0.43, play_pair_table.rs), and a little. The seconds the scan sees him and has yet to identify him aren't counted
/// (`Sensor::identifying`), as they can be more than this: from 15 m or more a bot type of perception 0.5 needs 4.7 s of unbroken sight of a
/// standing character of stealth 2.5 (Reloaded's marines, Gonzales, Stout and Cogburn; the campaign's Tex, whom a match started by the test
/// hooks gives the player), and 0.7 s of one of stealth 0.5 (every other character of a deathmatch; FUN_00054f90).
const VIEW_STAND: f32 = 3.5;
/// The longest that stand lasts in all (s), whatever the scan sees (#951): Reloaded's own. A sight of him that comes and goes starts the
/// identification's clock again each time (the entry's +0xc, FUN_00054950) and could keep a bot there for good. It is long enough to cut no
/// unbroken sight short, whoever he is: the stealthiest type in the game's data, the campaign's Hawk (8.0; a match started by the test hooks can
/// give the player her), takes 17.5 s, crouched on a point that hides her, by a type of perception 0.5 (FUN_00054f90 with FUN_00054ec0's and
/// FUN_00054e00's scores); before that a look-around can have the bot turned from her for 1.3 s (VIEW_STAND), and the first test of the pair can
/// come 1.93 s after it: 20.7 s, and a little. In a deathmatch from the menus the 17.5 are 6.5 at most.
pub(super) const VIEW_LONGEST: f32 = 22.0;
/// The hunt's rank while it goes after whoever hurt the bot (#951, `outrank`): EVT_USER0's priority in `default`, 17, whose GOAL_PURSUE ("pursue
/// contact") EVT_DAMAGED_NO_ENEMIES (30, a hit on a brain that knows no enemy) spawns, as EVT_SHOT_AT_NO_ENEMIES (87) and EVT_GRENADE_EXPLODED (9)
/// do (personality.xml; play_alarm.rs EVT_USER0). It is over the noises the brain hears (13 and 9) and the friends' calls (14.1 to 14.3) and under
/// the fight's (17.4 to 18). The hunt's own rank is EVT_BASE's, 1.
const AFTER_RANK: f32 = 17.0;
/// How far (m) a target has moved when what the hunt found of where he was no longer goes (#939, the product owner's call): the
/// point that saw him there, or that none did (`Struck`).
const MOVED: f32 = 2.0;

/// A bot's hunt and roam (`Goals::hunt`; see the module notes).
#[derive(Clone, Debug, Default)]
pub struct Hunt {
    /// the time (s) its update has run in a row, which the delay reads
    calm: f32,
    /// what it does past the delay
    now: Now,
    /// the time (s) left before the pick is tried again, while it roams or runs the base goal
    retry: f32,
    /// the route the character walks is the hunt's or the roam's (`plan_to`, `roam`), not the base goal's: one left to the base
    /// goal is stopped first
    planned: bool,
    /// the update ran this frame, and last frame (`next_frame`)
    ran: bool,
    last: bool,
    /// a look-around the calm counts took this frame (`look`), so it isn't a goal that set the hunt aside (`next_frame`)
    looked: bool,
    /// the time (s) of those look-arounds since the update last ran, which the count takes in (`run`)
    looked_for: f32,
    /// the hunt's target and how far it was (m) at its last update (BF_GOAL_WATCH)
    foe: Option<(Who, f32)>,
    /// what it does about a target it gets no nearer to on the last of its way (#939)
    unseen: Unseen,
    /// the targets it leaves alone (#939), kept when the hunt starts afresh (`afresh`)
    struck: Vec<Struck>,
    /// whoever hurt it, till he is its target (#951), kept likewise
    after: Option<After>,
    /// whether someone has hurt it since the last frame (#951, `hit_by`): `hurt`
    hurt: bool,
}

/// Whoever hurt the bot and hasn't been its target since: the hunt goes after him before anyone else (#951, the product owner's call; `hit_by`,
/// `Hunt::turn_on`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct After {
    who: Who,
    /// till when, on the bot's clock (`Player::sim_time`, s): as long after his last hit as the campaign's brain remembers a contact it doesn't see
    /// (`brain::FORGET`, 15 s, FUN_00054950)
    until: f32,
    /// he has hurt it since the hunt last ran
    fresh: bool,
    /// it has looked for a point that sees him since he became the one it's after (`Hunt::seek`): his next hit begins that look no more
    looked: bool,
}

/// What the hunt does about a target it gets no nearer to on the last of its way, and hasn't sighted: the fight would run (#939; the module
/// notes). A new pick clears it.
#[derive(Clone, Debug, Default)]
struct Unseen {
    /// how long (s) in a row it has run and got no nearer to him there, the look-arounds in between left out (`held_there`)
    held: f32,
    /// where it was when that count started
    from: Vec3,
    /// its look for a point that sees him, a few points a frame
    search: Option<Search>,
    /// the point it took: on its way there, or standing at it
    view: Option<View>,
    /// its way there has been lost once, and was planned again (#951)
    lost: bool,
}

/// The look for a world point a fight against the target could start from (#939): the points round the bot's own in the order the
/// flood takes them, fewest links first (`Graph::flood`, FUN_000594a0, as the cover goals look for a cover point), tested VIEW_TESTS a
/// frame.
#[derive(Clone, Debug, Default)]
struct Search {
    points: Vec<u32>,
    /// how many of them are tested
    tested: usize,
    /// the first that would do but for being too far from him for the scan to identify him at once: taken when no nearer one does
    far: Option<u32>,
    /// why the ones refused were, for the log
    refused: Vec<(u32, Blind)>,
    /// the frames it has taken, for the log
    frames: u32,
}

/// What a frame of the look came to (`Search::frame`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    /// points are left for the next frame
    NotYet,
    /// a point (its node) a fight could start from
    Point(u32),
    /// none of them is one
    Nothing,
}

/// A point the hunt goes to because it sees the target (#939).
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    /// its node
    point: u32,
    /// where the target was when it was taken (`follow::Lead::at`)
    at: Vec3,
    /// the bot's stand at it; None on the way
    stood: Option<Stand>,
}

/// A bot's stand at the point that sees its target, turned to him (#939, #951).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Stand {
    /// how long (s) it has stood there, VIEW_LONGEST at most
    all: f32,
    /// how much of that (s) there was nothing to wait for, VIEW_STAND at most: he out of the scan's sight, or in it and identified already
    idle: f32,
}

impl Stand {
    /// It `dt` s later: `waits` when the scan sees him and has yet to identify him now (`Sensor::identifying`), which it waits for (#951, the
    /// product owner's call).
    fn on(self, dt: f32, waits: bool) -> Stand {
        Stand { all: self.all + dt, idle: self.idle + if waits { 0.0 } else { dt } }
    }

    /// The limit (s) that ends it now, if one does.
    fn over(self) -> Option<f32> {
        if self.idle >= VIEW_STAND { Some(VIEW_STAND) } else { (self.all >= VIEW_LONGEST).then_some(VIEW_LONGEST) }
    }
}

/// A target left out of the pick (#939, the product owner's call): with no point that sees him, or no fight from one, he is left alone
/// for the time the campaign's brain remembers a contact it doesn't see (`brain::FORGET`, 15 s, FUN_00054950), or until he has moved
/// MOVED m.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Struck {
    who: Who,
    /// where he was
    at: Vec3,
    /// till when, on the bot's clock (`Player::sim_time`, s)
    until: f32,
    /// the look that came to nothing was made after he had hurt the bot (`After::looked`, #951): another hit from where he was then tells it nothing new
    looked: bool,
}

/// The level as the hunt asks it about the points a target is seen from (#939): the unit tests give their own.
#[derive(Clone, Copy)]
struct Eyes<'a> {
    /// whether the world's sight ray between two places is clear (`brain::line_of_sight`, FUN_0004cfd0: the terrain and the placed
    /// objects; no blocker stops it). Not the route's ray, which the blockers stop (`routes::ray`): mp1's player stood inside one.
    clear: &'a dyn Fn(Vec3, Vec3) -> bool,
    /// the height of the floor under a place, looked for from a step over it
    floor: &'a dyn Fn(Vec3) -> f32,
}

/// Why a fight couldn't start from a place (`Build::sees`, `Search::frame`), for the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Blind {
    /// the sight line is blocked
    Sight,
    /// the gun's lines are
    Gun,
    /// he is farther over or under it than its field of view goes
    Steep,
    /// he is out of the gun's reach there
    Reach,
    /// he is farther off than the bot sees him from
    Distance,
    /// he is too far off to be identified at once, and the look has such a point already
    Far,
    /// the point sees him, but not from where the walk to it can end
    Short,
    /// a teleporter pad's point, or no route to it
    Never,
}

/// How a bot stands and sees, for the points the hunt looks at (#939).
#[derive(Clone, Copy, Debug)]
struct Build {
    /// its head's height (m) over its feet, standing (`Player::head_height`, its idle clip's; this frame's would bob with its run);
    /// a type with no head node sees from its hips (`brain::ray_point`)
    head: f32,
    /// its hips over its feet (m), as it moves now (`missile::root_point`): its own end of the distances to a target, and where its gun's
    /// line is asked from (`sees`)
    hips: f32,
    /// its field of view (degrees either way, `Sensor::fov`; 0: all round)
    fov: f32,
    /// its gun's reach (m, `vary::gun_reach`)
    reach: f32,
    /// how far off (m) its scan sees the target now, eye to hips (FUN_0004d140, `Sensor::reach_fov`): its sight distance, x 1.15 for a contact
    /// or once it is alerted (FUN_000481c0), x his visibility, so that a cloaked Hawk is looked for from near by or not at all (#951)
    sight: f32,
}

impl Build {
    /// `m`'s, looking for `l`.
    fn of(m: &Player, l: &follow::Lead) -> Build {
        let feet = m.position.y + GROUND + m.height;
        let head = if reticle::head_point(m).is_some() { m.head_height } else { brain::ray_point(m).y - feet };
        let sight = m.sensor.reach(ai_range(m)) * m.sensor.engaged(l.who) * l.visibility;
        Build { head, hips: missile::root_point(m).y - feet, fov: m.sensor.fov, reach: vary::gun_reach(m), sight }
    }

    /// Whether it could start the fight with `l` standing with its feet at `feet`, turned to him (#939): what the scan and the target pick
    /// ask before one starts. His hips within its sight (`Build::sight`, FUN_0004d140) and no farther over or under the level than its field
    /// of view goes (the fov test 0x3d300 as `Sensor::reach_fov` has it, from its eye along its facing; 60 degrees for some bot types), the
    /// sight line from head to head clear (FUN_0004cfd0), and the line from the gun to his head or else his hips clear (FUN_00057360: the
    /// pick takes a contact with both, FUN_0004ab70). Whether he would be identified isn't asked: the bot waits for that there (`Stand`).
    /// The gun's line is asked from its hips' height: a gun moves with the pose (over the feet, Brutus's 1.0 to 1.2 m as he runs and 1.8 to
    /// 2.0 m as he stands, the Seer Slave's hand 1.1 to 1.4 m and down to 0.4 m in its prowling idle: #939's runs), and with the lines from
    /// the hips and from the head both clear so are most between. Not `vary::clear_from`, REPOSITION's own test (FUN_0004cbc0): it runs
    /// from hips to hips, and passes points the pillar at mp1's corner blocks the head line from.
    fn sees(&self, feet: Vec3, l: &follow::Lead, eyes: Eyes) -> Result<(), Blind> {
        let to = l.hips - (feet + Vec3::Y * AI_EYE);
        if to.length() >= self.sight {
            return Err(Blind::Distance);
        }
        if self.fov > 0.0 && to.y.abs().atan2(to.xz().length()).to_degrees() > self.fov {
            return Err(Blind::Steep);
        }
        if !(eyes.clear)(feet + Vec3::Y * self.head, l.head) {
            return Err(Blind::Sight);
        }
        let gun = feet + Vec3::Y * self.hips;
        if (eyes.clear)(gun, l.head) || (eyes.clear)(gun, l.hips) { Ok(()) } else { Err(Blind::Gun) }
    }

    /// How far (m) its hips are from `l`'s, its feet at `feet`: what its gun's reach (FUN_00023d00) and the identification
    /// (FUN_00054f90) measure.
    fn apart(&self, feet: Vec3, l: &follow::Lead) -> f32 {
        (feet + Vec3::Y * self.hips).distance(l.hips)
    }
}

/// Where the feet of a bot at `at` are: on the floor under it.
fn feet_at(at: Vec3, eyes: Eyes) -> Vec3 {
    Vec3::new(at.x, (eyes.floor)(at), at.z)
}

/// Where a walk from `from` straight to `to` ends that counts it as reached within `r` m across: that far short of it, or where it
/// starts when that is nearer.
fn short_of(from: Vec3, to: Vec3, r: f32) -> Vec3 {
    let d = from.xz().distance(to.xz());
    if d <= r { from } else { to.lerp(from, r / d) }
}

/// How near (m, across) a character that ran straight from `from` to `to` came to `p`. The walk's own test of a point run past, asked at a radius
/// under 1 m (FUN_00025870, `nav::passed`), measures to the line without its start: a point behind the character counts as reached at any distance
/// (#951).
fn came_within(from: Vec3, to: Vec3, p: Vec3) -> f32 {
    let (from, to, p) = (from.xz(), to.xz(), p.xz());
    let run = to - from;
    let along = if run == Vec2::ZERO { 0.0 } else { ((p - from).dot(run) / run.length_squared()).clamp(0.0, 1.0) };
    (from + run * along).distance(p)
}

impl Search {
    /// The look from `m`'s own world point: the flood's points within VIEW_WITHIN m of it, none tested yet.
    fn start(m: &Player, g: &Graph) -> Search {
        let mut points = vec![];
        if let Some(own) = m.router.own.point {
            g.flood(own, VIEW_WITHIN, |p| {
                points.push(p);
                false
            });
        }
        Search { points, ..Default::default() }
    }

    /// A frame of the look for `m`, built as `b`, against `l`: the next points, VIEW_TESTS at most, up to the first a fight could start
    /// from (`Build::sees`) with him within its gun's reach (FUN_00023d00), not a teleporter pad's own (`Graph::pad_node`). Its route is
    /// planned to see how the walk comes to it, and the lines tested again from where that ends, up to the arrival radius short of it
    /// (`arrival`): at mp1's h_1a9db2ef they are still blocked 0.3 m short. One route a frame; a point that ends in a refusal ends the
    /// frame's part. One nearer than `brain::IDENTIFY_NEAR`, 15 m, comes first: from there the scan identifies him at once, and the
    /// target pick takes no contact that isn't (FUN_0004ab70); beyond it that takes seconds of unbroken sight (FUN_00054f90, VIEW_STAND),
    /// as long from any distance. The first one farther off is taken when there is none so near.
    fn frame(&mut self, m: &Player, g: &Graph, b: &Build, l: &follow::Lead, eyes: Eyes) -> Found {
        for _ in 0..VIEW_TESTS {
            let Some(&p) = self.points.get(self.tested) else { return self.rest() };
            self.tested += 1;
            let at = g.nodes[p as usize].at;
            let feet = feet_at(at, eyes);
            let apart = b.apart(feet, l);
            let here = if g.pad_node(p) {
                Err(Blind::Never)
            } else if apart > b.reach {
                Err(Blind::Reach)
            } else if apart >= brain::IDENTIFY_NEAR && self.far.is_some() {
                Err(Blind::Far)
            } else {
                b.sees(feet, l, eyes)
            };
            if let Err(why) = here {
                self.refused.push((p, why));
                continue;
            }
            let why = match g.plan(m.position, m.router.own.point, Dest::Point(p), None, &routes::ray) {
                Ok((route, _)) => {
                    let from = route.entries.iter().rev().nth(1).map_or(m.position + Vec3::Y * GROUND, |e| e.at);
                    let end = feet_at(short_of(from, at, arrival(g, p)), eyes);
                    if b.sees(end, l, eyes).is_err() {
                        Blind::Short
                    } else if apart.max(b.apart(end, l)) < brain::IDENTIFY_NEAR {
                        return Found::Point(p);
                    } else if self.far.is_none() {
                        self.far = Some(p);
                        return self.rest();
                    } else {
                        Blind::Far
                    }
                }
                Err(_) => Blind::Never,
            };
            self.refused.push((p, why));
            return self.rest();
        }
        self.rest()
    }

    /// What a frame's part comes to that took no point: on with the next ones, or with none left the far one, if there is one.
    fn rest(&self) -> Found {
        if self.tested < self.points.len() { Found::NotYet } else { self.far.map_or(Found::Nothing, Found::Point) }
    }

    /// Why the points refused were, for the log: each reason with how many it took.
    fn refusals(&self) -> String {
        let said = [(Blind::Sight, "with the sight line blocked"), (Blind::Gun, "with the gun's"), (Blind::Reach, "beyond the gun's reach"),
                    (Blind::Distance, "beyond its sight of him"), (Blind::Far, "too far off to identify him at once"), (Blind::Steep, "outside its field of view"),
                    (Blind::Short, "seeing him, but not from where the walk there ends"), (Blind::Never, "no place to go to")];
        said.iter().map(|&(why, what)| (self.refused.iter().filter(|r| r.1 == why).count(), what)).filter(|&(n, _)| n > 0)
            .map(|(n, what)| format!("{n} {what}")).collect::<Vec<_>>().join(", ")
    }
}

/// What the hunt does past its delay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Now {
    /// the base goal's own: the delay running, or no one to hunt and no start point to roam to
    #[default]
    Base,
    /// after a character
    Hunt(Who),
    /// to a start point (its node)
    Roam(u32),
}

/// What the hunt left the frame to (play_brain.rs `calm`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// the base goal runs: the delay, or nothing to hunt and nowhere to roam
    Base,
    /// it walked after its target: the gun raised
    Hunts,
    /// it walked to a start point: the gun down
    Roams,
}

/// A character the pick may hunt: who, where it stands (`follow::Lead::at`, its position), its own world point and its
/// distance (m) from the bot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Candidate {
    who: Who,
    at: Vec3,
    point: Option<u32>,
    d: f32,
}

/// Whether BF_BRAIN_LOG is set (the brains' log, which the hunt's lines go to).
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

/// Why a route was refused, for the log (`Graph::plan`'s errors).
fn says(e: NoRoute) -> &'static str {
    match e {
        NoRoute::NoStart => "the bot has no world point (no walk graph where it stands)",
        NoRoute::NoGoal => "no world point (no walk graph where it stands)",
        NoRoute::Unreachable => "no route (the search ran dry)",
    }
}

/// The pick's candidates for `m` (decision 1): the living characters of `everyone` (the frame's, play.rs `update_player`)
/// hostile to it, itself and the ones it leaves alone (`struck`, #939) left out, each with its straight distance from it.
fn candidates(m: &Player, everyone: &[follow::Lead], struck: &[Struck]) -> Vec<Candidate> {
    let me = m.who();
    everyone.iter().filter(|l| l.alive && l.who != me && damage::hostile(m.team, l.team) && struck.iter().all(|s| s.who != l.who))
        .map(|l| Candidate { who: l.who, at: l.at, point: l.point, d: m.position.distance(l.at) }).collect()
}

/// The pick's order (decision 1): `cands` nearest first; those at one distance in the order `draw` gives them, a Fisher-Yates
/// shuffle of the tie with `draw(n)` a number under n (the bot's `Player::random`). Nothing is drawn where no two are at one
/// distance, so a run's other draws keep their numbers.
fn order(mut cands: Vec<Candidate>, mut draw: impl FnMut(usize) -> usize) -> Vec<Candidate> {
    cands.sort_by(|a, b| a.d.total_cmp(&b.d));
    let mut i = 0;
    while i < cands.len() {
        let j = (i + 1..cands.len()).find(|&j| cands[j].d != cands[i].d).unwrap_or(cands.len());
        for k in (1..j - i).rev() {
            let r = draw(k + 1).min(k);
            cands.swap(i + k, i + r);
        }
        i = j;
    }
    cands
}

/// The first of `order` whose route `plan` finds, and the ones refused before it with why (decision 1: a candidate with no
/// route struck out and the next one tried); None when every one was refused.
fn first(order: &[Candidate], mut plan: impl FnMut(&Candidate) -> Result<(), NoRoute>) -> (Option<Candidate>, Vec<(Candidate, NoRoute)>) {
    let mut refused = vec![];
    for c in order {
        match plan(c) {
            Ok(()) => return (Some(*c), refused),
            Err(e) => refused.push((*c, e)),
        }
    }
    (None, refused)
}

/// GOAL_PURSUE's start (0x2c630) for the hunt after `c`: a route from `m`'s own world point to `c`'s (FUN_000416a0,
/// `routes::plan` with `Dest::Character`), started (FUN_00025730), the approach's stop point let go as a chase's start lets
/// it go (play_goals.rs `draw_lost`). Refused when either has no world point (the game links a temporary point there,
/// FUN_00059f70, which isn't done: the map has no walk graph where they stand) or the search finds no way. PURSUE's leash
/// test (FUN_00023630) isn't made: a bot's leash is unbounded (play_brain.rs `bot`).
fn plan_to(m: &mut Player, g: &mut Graph, c: &Candidate) -> Result<(), NoRoute> {
    if m.router.own.point.is_none() {
        return Err(NoRoute::NoStart);
    }
    if c.point.is_none() {
        return Err(NoRoute::NoGoal);
    }
    routes::plan(m, g, Dest::Character { at: c.at, point: c.point }, "BOT_HUNT (#810)")?;
    m.router.stop = None;
    Ok(())
}

/// `m` comes about to the route the hunt or the roam has just started when that begins behind it (#951, Reloaded's own), as a target's mostly does that is
/// taken up again as the roam takes the bot off from him: at a walk if it runs, the game's own turn to a new route in the squad's follow (FUN_00058740,
/// play_follow.rs `turn_check`), and on a leg to a world point with its feelers off for as long (`off_the_wall`, the same 1.5 s), so that a wall near by
/// doesn't turn it the long way round. Without, the turn could outlast the stuck rule's 2 s, which doesn't wait for one (play_routes.rs STUCK_AFTER), and it
/// was sent on a way of 30 to 41 entries for one of 3 to 20. On a leg straight at the target the feelers stay on: that line is no way of the graph's and can
/// end at a wall, along which they take the bot to where it sees him (off there too, 22 of #939's 66 placed runs fought later, one by 9 s).
fn come_about(m: &mut Player, g: &Graph) {
    if follow::starts_behind(m, g) {
        if m.router.cap > 2 {
            m.router.set_pace(2, follow::TURN_WALK);
        }
        if m.router.walker.as_ref().is_some_and(|w| w.current().is_some()) {
            off_the_wall(m);
        }
    }
}

/// `m` turns about to a new way, off the wall it was held at or one near by: its feelers are off for OFF_THE_WALL s, and #933's count of its hold, if it is
/// in one, is cut back to leave it as long (`routes::set_off`, #951). As it stood, that count put a bot on in the middle of its turn.
fn off_the_wall(m: &mut Player) {
    m.router.avoid.feelers_off = OFF_THE_WALL;
    routes::set_off(m, OFF_THE_WALL);
}

/// A start point for the log (play_nav.rs `point_label`: its name and place); the roam draws only start points, so no names
/// of Reloaded's own points are given (#851: the walk grid's, mp4's). A bot's close-in names the one it walks to (#914).
pub(super) fn start_label(g: &Graph, p: u32) -> String {
    super::nav::point_label(g, p, &Default::default())
}

/// The route `m` walks for the log: its entries and the metres left to walk.
fn route_said(m: &Player, g: &Graph) -> String {
    m.router.walker.as_ref().map_or("no route".to_string(), |w| format!("a route of {} entries, {:.1} m to walk", w.entries.len(), w.remaining(g, m.position)))
}

/// The radius (m, across) the route walk counts point `p` reached within, as its last entry: FUN_00026d80's 2 m (`nav::ARRIVE`),
/// or the point's own h_e6564e8a when it has one (over 0; it replaces any radius over 0.5, `nav::Walker::step`).
fn arrival(g: &Graph, p: u32) -> f32 {
    let own = g.nodes[p as usize].radius;
    if own > 0.0 { own } else { nav::ARRIVE }
}

/// The start points the roam draws from and what came of the draw (`draw_start`).
pub(super) struct Drawn {
    /// the start point taken, None when every one was refused (or there was none)
    pub got: Option<u32>,
    /// how many there were to draw from
    pub of: usize,
    /// the ones refused before it, with why
    pub refused: Vec<(u32, NoRoute)>,
}

impl Drawn {
    /// The refused start points for the log: each one's name and place, and why (`says`).
    pub fn refusals(&self, g: &Graph) -> String {
        self.refused.iter().map(|&(p, e)| format!("{} ({})", start_label(g, p), says(e))).collect::<Vec<_>>().join(", ")
    }
}

/// The roam's draw (decision 8): one of the map's start points (the graph's valid `<start-point>` nodes, kind 1), the ones `m`
/// stands within the arrival radius of left out (`arrival`: a route there would end at once), drawn with its draws
/// (`Player::random`); one `plan` refuses is struck out and another drawn, and with no world point of its own (`NoStart`) none
/// will do. `plan` starts the route (the roam's, `roam`) or only tests it (a bot's close-in, which ends its attack goal only once
/// it knows there's a walk: play_bot_close.rs, #914). Not logged: the callers say what came of it.
pub(super) fn draw_start(m: &mut Player, g: &mut Graph, mut plan: impl FnMut(&mut Player, &mut Graph, u32) -> Result<(), NoRoute>) -> Drawn {
    let here = m.position;
    let mut left: Vec<u32> = (0..g.nodes.len() as u32)
        .filter(|&i| g.nodes[i as usize].kind == nav::kind::START && g.valid(i) && g.nodes[i as usize].at.xz().distance(here.xz()) > arrival(g, i)).collect();
    let of = left.len();
    let mut refused = vec![];
    while !left.is_empty() {
        let p = left.remove(m.random(left.len()));
        match plan(m, g, p) {
            Ok(()) => return Drawn { got: Some(p), of, refused },
            Err(e) => {
                refused.push((p, e));
                if e == NoRoute::NoStart {
                    break;
                }
            }
        }
    }
    Drawn { got: None, of, refused }
}

/// The roam's draw (decision 8, logged): a start point drawn (`draw_start`) and the route to it started (`routes::plan`), the
/// approach's stop point let go. Its node; None when none is left.
pub(super) fn roam(m: &mut Player, g: &mut Graph, label: &str) -> Option<u32> {
    let drawn = draw_start(m, g, |m, g, p| routes::plan(m, g, Dest::Point(p), "BOT_ROAM (#810)"));
    let (n, refused) = (drawn.of, &drawn.refused);
    if let Some(p) = drawn.got {
        m.router.stop = None;
        come_about(m, g);
        if log_on() {
            println!("t={:.2} brain {label}: BOT_ROAM to {} (drawn of {n} start points{}): {}", m.sim_time, start_label(g, p),
                     if refused.is_empty() { String::new() } else { format!(", {} refused first", refused.len()) }, route_said(m, g));
        }
        return Some(p);
    }
    if log_on() {
        let why = drawn.refusals(g);
        println!("t={:.2} brain {label}: BOT_ROAM finds no start point to go to ({n} away from it{}): its base goal's own for {HUNT_RETRY} s", m.sim_time,
                 if why.is_empty() { String::new() } else { format!("; refused: {why}") });
    }
    None
}

/// A new frame for bot `m` (play_brain.rs `sense` calls it for a bot's brain each frame, before any goal, as it does
/// `IdleVary::next_frame`): whether the update ran in the last frame decides whether its start is due. One that ran the frame
/// before and not the last was set aside by a goal over it, which the log says, with that goal and whether its target is a
/// contact now (sighted). A frame a look-around took (`look`) counts as neither: the run of frames goes on through it.
/// `label` names it in the log.
pub fn next_frame(m: &mut Player, label: &str) {
    let h = &mut m.goals.hunt;
    if std::mem::take(&mut h.looked) {
        return;
    }
    let aside = h.last && !h.ran;
    let was = h.now;
    h.last = std::mem::take(&mut h.ran);
    if !aside || !log_on() {
        return;
    }
    let by = match m.goals.now_name() {
        "-" => "a goal over it",
        n => n,
    };
    match was {
        Now::Hunt(who) => println!("t={:.2} brain {label}: BOT_HUNT after {who:?} set aside by {by}{}", m.sim_time,
                                   if m.sensor.knows(who) { " (its target sighted: a contact now)" } else { "" }),
        Now::Roam(_) => println!("t={:.2} brain {label}: BOT_ROAM set aside by {by}", m.sim_time),
        Now::Base => {}
    }
}

/// One frame of the alarm's goal over bot `m`'s hunt: play_brain.rs `think` calls it for a bot wherever that goal takes the
/// frame (#913, every bot type's since #937; Reloaded's own). Only a look-around counts, the goal that runs being
/// GOAL_INVESTIGATE_GUARD (`State::looks_around`): the turn on the spot every bot type draws for a footstep
/// (EVT_SOUND_QUIET_UNIDENTIFIED, 52) and a friend's death (EVT_USER9, 77), and the Lesser Priest for a heard shot too
/// (EVT_SOUND_WEAPON_FIRE, 48). Nothing is done for GOAL_INVESTIGATE, the others' for a shot, which walks to the noise after its
/// turn: it sets the hunt aside (`next_frame`), but for one to the bot's own world point, which has no walk to make (#951). The
/// goal stays the game's own, turning as it does; only the hunt's count goes on through it: the frame is no set-aside and its
/// time counts as calm (`run`), so steps and the shots of a fight elsewhere, each a turn of 0.1 to 1.3 s (#937's runs), don't
/// keep the hunt from ever starting. After it the hunt goes on at once, its route planned again from the bot's own world point
/// (`router.own`, which can be a way behind where it stands), a roam drawing a new start point: the goal's end reset the route. A
/// look-around right after another goal (the fight, a walk) starts the count with its own first frame, as that goal set the hunt
/// aside. `dt` the frame's time (s), `label` for the log.
pub fn look(m: &mut Player, label: &str, dt: f32) {
    if !m.goals.alarm.looks_around(m.router.own.point) {
        return;
    }
    let what = m.goals.alarm.name().unwrap_or("?");
    let h = &mut m.goals.hunt;
    if !h.last {
        h.afresh();
        h.last = true;
    }
    if h.looked_for == 0.0 && log_on() {
        println!("t={:.2} brain {label}: a look-around ({what}) over the hunt: its calm count goes on from {:.1} s (#913)", m.sim_time, h.calm);
    }
    h.looked = true;
    h.looked_for += dt;
}

/// Who hurt bot `m` since the last frame, `by`, each a contact it has identified by now, once the target pick has run and left it `target`
/// (#951, the product owner's call; play_brain.rs `sense`, each frame for a bot). Each hit ends the 15 s its hunt leaves him alone (`Struck`, #939), seen or
/// not, but for one the hunt has looked for a point to see from since he hurt it (`Struck::looked`), while he is within MOVED of where he was then and isn't
/// the target: his next hit changes nothing, or it would send the bot back to the same wall each time (#951's review). One who isn't the target is whom the
/// hunt goes after (`Hunt::after`), the first of two, so that hits from two sides don't turn it to and fro, till he is its target, dead or out of the world
/// (`sight`), or hasn't hurt it for `brain::FORGET` s. `label` for the log.
pub(super) fn hit_by(m: &mut Player, by: &[Who], target: Option<Who>, sight: &[Seen], label: &str) {
    let now = m.sim_time;
    let h = &mut m.goals.hunt;
    h.hurt = !by.is_empty();
    for &who in by {
        let at = sight.iter().find(|s| s.who == who).map(|s| s.feet.xz());
        let settled = |s: &Struck| s.who == who && s.looked && at.is_some_and(|at| at.distance(s.at.xz()) <= MOVED);
        if target != Some(who) && h.struck.iter().any(settled) {
            continue;
        }
        if h.struck.iter().any(|s| s.who == who) {
            h.struck.retain(|s| s.who != who);
            if log_on() {
                println!("t={now:.2} brain {label}: BOT_HUNT no longer leaves {who:?} alone: he has hurt it (#951)");
            }
        }
        if h.after.is_none_or(|a| a.who == who || now >= a.until) {
            h.after = Some(After { who, until: now + brain::FORGET, fresh: true, looked: h.after.is_some_and(|a| a.who == who && a.looked) });
        }
    }
    h.after = h.after.filter(|a| target != Some(a.who) && now < a.until && sight.iter().any(|s| s.who == a.who && s.alive));
}

/// The target pick has let `who` go, a line to him cut too soon after he hurt bot `m` (#951, play_brain.rs `sense`, after `hit_by`): the hunt goes after him as
/// if he had hurt it now, but he hasn't, so a look-around it is in goes on (`hurt`).
pub(super) fn let_go(m: &mut Player, who: Who, sight: &[Seen], label: &str) {
    let hurt = m.goals.hunt.hurt;
    hit_by(m, &[who], None, sight, label);
    m.goals.hunt.hurt = hurt;
}

/// Whom bot `m`'s hunt knows of already, so that a noise or a friend's call about them tells it nothing new and is passed over (#951, Reloaded's own:
/// play_brain.rs `think`, play_alarm.rs `pass_over`): the one it is after, those it leaves alone (`Struck`, #939), and, in the hunt's delay too, one
/// of `everyone` it was held on the straight way to, from where it stands (`held_before`). The goal such an event draws
/// goes to his own world point, where the hunt goes too, or has been and found nothing: taken, a player who shoots or steps about behind a wall, or
/// a friend's shots at him, held a bot beside that point for as long as they lasted (in one of #951's runs from 13 s to its end at 91 s: 70 s of that
/// in those goals and in the calm that each one starts again, 9 s hunting, none fighting). The campaign's own chase goes on through them likewise:
/// GOAL_PURSUE's 17 (EVT_USER0) is over a shot's 13, a footstep's 9 and the calls' 14.1 to 14.3. With the last of the three it is at that point already:
/// a friend's shots at one behind mp1's wall had a Hunter Lord, its chase just over there, turn by small steps against the wall for 3.5 s. What a bot
/// hears of anyone else still sets its hunt aside.
pub(super) fn known(m: &Player, everyone: &[follow::Lead]) -> Vec<Who> {
    let h = &m.goals.hunt;
    let after = match h.now {
        Now::Hunt(who) if h.last => Some(who),
        _ => None,
    };
    let held = everyone.iter().filter(|l| l.who != m.who() && held_before(m, l)).map(|l| l.who);
    after.into_iter().chain(h.struck.iter().map(|s| s.who)).chain(held).collect()
}

/// Whether `m` was held on the straight way to `l` from where it stands (#933, play_routes.rs `walk_held`, `held_on`): its walk got nowhere for 2.5 s, by
/// its chase mostly, which ends there then. Their own world points are the same, and `l` is within 2 m of where that way went.
fn held_before(m: &Player, l: &follow::Lead) -> bool {
    routes::held_on(m, Dest::Character { at: l.at, point: l.point })
}

/// Whether someone has hurt bot `m` since the last frame (`hit_by`): its look-around, if it is in one, ends then (#951, play_brain.rs `think`).
pub(super) fn hurt(m: &Player) -> bool {
    m.goals.hunt.hurt
}

/// The rank of bot `m`'s hunt over what it hears and its friends' calls (play_brain.rs `think`: `alarm::run` takes no event and goes on with no goal
/// under it): AFTER_RANK while it goes after whoever hurt it (#951), else 0, as every one of them outranks the hunt.
pub(super) fn outrank(m: &Player) -> f32 {
    if m.goals.hunt.after.is_some() { AFTER_RANK } else { 0.0 }
}

/// The hunt's update for bot `m` this frame (play_brain.rs `calm`, where the base goal runs; `g` the level's points, `everyone` the
/// frame's characters, `label` its name for the log): its start when it didn't run in the last frame, the delay, then the pick,
/// the hunt's walk or the roam's (see the module notes). What it left the frame to.
pub fn update(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str, dt: f32) -> Out {
    // (the floor a character put at a point stands on, as play_routes.rs `put_at` finds it)
    let floor = |p: Vec3| floor_y(p.x, p.z, p.y + STEP_UP, world::Mover::Ai.body());
    update_by(m, g, everyone, label, dt, Eyes { clear: &brain::line_of_sight, floor: &floor })
}

/// `update` with the level's lines and floors as `eyes` has them (#939).
fn update_by(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str, dt: f32, eyes: Eyes) -> Out {
    // (taken out of the character for the frame: the walks ask the rest of it)
    let mut s = std::mem::take(&mut m.goals.hunt);
    let out = s.run(m, g, everyone, label, dt, eyes);
    m.goals.hunt = s;
    out
}

impl Hunt {
    /// Its name while it ran this frame past its delay: BOT_HUNT or BOT_ROAM (play_goals.rs `Goals::now_name`, the brains' log
    /// and BF_GOAL_WATCH); None during the delay, while the base goal's own runs, and once set aside.
    pub fn name(&self) -> Option<&'static str> {
        match self.now {
            Now::Hunt(_) if self.ran => Some("BOT_HUNT"),
            Now::Roam(_) if self.ran => Some("BOT_ROAM"),
            _ => None,
        }
    }

    /// The hunt's target and how far it was (m) at this frame's update, while it hunts (BF_GOAL_WATCH's target column).
    pub fn watch(&self) -> Option<(Who, f32)> {
        self.foe.filter(|_| self.ran && matches!(self.now, Now::Hunt(_)))
    }

    /// The hunt started afresh: its calm from 0, no target and no way, but the targets it leaves alone (#939) and whoever hurt it (#951) kept:
    /// neither a goal over the hunt nor a look-around after one brings the first back or lets the other go.
    fn afresh(&mut self) {
        *self = Hunt { struck: std::mem::take(&mut self.struck), after: self.after, ..Hunt::default() };
    }

    /// One frame of the hunt for `m` (`update`).
    fn run(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str, dt: f32, eyes: Eyes) -> Out {
        if !self.last {
            // (its start, at the base goal's push and again after every goal over it: the calm counted from 0)
            self.afresh();
        }
        self.ran = true;
        // (#939: one it left alone and may hunt again: the pick at once, unless it is after someone)
        if self.lift(m, everyone, label) {
            self.retry = 0.0;
        }
        // (#951: whoever hurt it, at once: whatever is left of the delay, whoever it is after, and from a stand he hurt it at)
        if let Some(a) = self.after {
            let stands = a.fresh && !a.looked && self.unseen.view.is_some_and(|v| v.stood.is_some());
            self.after = Some(After { fresh: false, ..a });
            if self.now != Now::Hunt(a.who) || stands {
                self.turn_on(m, g, everyone, a, label);
            }
        }
        // (the look-arounds since it last ran count too, #913)
        let looked = std::mem::take(&mut self.looked_for);
        let before = self.calm;
        self.calm += dt + looked;
        if self.calm < HUNT_DELAY {
            return Out::Base;
        }
        if before < HUNT_DELAY {
            if log_on() {
                println!("t={:.2} brain {label}: {HUNT_DELAY} s of calm: BOT_HUNT takes its base goal's place (#810, Reloaded's own)", m.sim_time);
            }
            self.choose(m, g, everyone, label);
        } else {
            if looked > 0.0 && self.now != Now::Base && log_on() {
                println!("t={:.2} brain {label}: the hunt goes on after its look-around ({looked:.1} s): its route was reset by it", m.sim_time);
            }
            self.news(m, g, everyone, label, dt + looked);
        }
        // (a walk that ends and picks again walks its new way this frame; a second end in one frame leaves it to the base goal)
        for _ in 0..2 {
            let walked = match self.now {
                Now::Base => return Out::Base,
                Now::Hunt(who) => self.hunt_walk(m, g, everyone, who, label, (dt, looked), eyes),
                Now::Roam(p) => self.roam_walk(m, g, p, label, dt),
            };
            if let Some(out) = walked {
                return out;
            }
        }
        Out::Base
    }

    /// After `a`, who hurt it (#951, logged: just now, or before a goal that was over the hunt since): the hunt's delay over and a route to him
    /// started, as the pick starts one (`plan_to`). With none he is let go, and the hunt goes on as it was.
    fn turn_on(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], a: After, label: &str) {
        let who = a.who;
        let found = everyone.iter().find(|l| l.who == who && l.alive).map(|l| Candidate { who, at: l.at, point: l.point, d: m.position.distance(l.at) });
        let Some(c) = found else {
            self.after = None;
            return;
        };
        let way = plan_to(m, g, &c);
        if log_on() {
            let what = match way {
                Ok(()) => format!("BOT_HUNT {}, his own point {}: {}", if a.fresh { "turns on him at once" } else { "goes on after him" },
                                  routes::label(g, c.point), route_said(m, g)),
                Err(e) => format!("BOT_HUNT can't go after him: {}", says(e)),
            };
            let when = if a.fresh { "" } else { "no longer held by another goal, and " };
            println!("t={:.2} brain {label}: {when}hurt by {who:?}, {:.1} m off and not its target: {what} (#951, Reloaded's own)", m.sim_time, c.d);
        }
        if way.is_err() {
            self.after = None;
            return;
        }
        come_about(m, g);
        self.unseen = Unseen::default();
        self.now = Now::Hunt(who);
        self.planned = true;
        self.foe = Some((who, c.d));
        self.calm = self.calm.max(HUNT_DELAY);
    }

    /// The frame's news before the walk: a target dead or out of the world ends the hunt and the pick runs again; roaming or
    /// running the base goal, the pick runs again once the retry time is out.
    fn news(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str, dt: f32) {
        match self.now {
            Now::Hunt(who) => {
                if !everyone.iter().any(|l| l.who == who && l.alive) {
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_HUNT after {who:?} ends: its target is dead or out of the world", m.sim_time);
                    }
                    self.foe = None;
                    self.choose(m, g, everyone, label);
                }
            }
            Now::Roam(_) | Now::Base => {
                self.retry -= dt;
                if self.retry <= 0.0 {
                    self.choose(m, g, everyone, label);
                }
            }
        }
    }

    /// The targets left alone (`Struck`, #939) taken up again: whose time is out, who has moved over MOVED m, or who has died since.
    /// Whether one of them can be hunted now.
    fn lift(&mut self, m: &Player, everyone: &[follow::Lead], label: &str) -> bool {
        let mut back = false;
        self.struck.retain(|s| {
            let at = everyone.iter().find(|l| l.who == s.who && l.alive).map(|l| l.at);
            let why = match at {
                None => "he is dead or out of the world".to_string(),
                Some(at) if at.distance(s.at) > MOVED => format!("he has moved {:.1} m", at.distance(s.at)),
                Some(_) if m.sim_time >= s.until => format!("the {} s are over", brain::FORGET),
                Some(_) => return true,
            };
            back |= at.is_some();
            if log_on() {
                println!("t={:.2} brain {label}: BOT_HUNT no longer leaves {:?} alone: {why} (#939)", m.sim_time, s.who);
            }
            false
        });
        back
    }

    /// `l` left alone (`Struck`, #939), `why` for the log, and the pick run again without him: the next hostile, or the roam.
    fn leave(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], l: &follow::Lead, label: &str, why: &str) {
        if log_on() {
            println!("t={:.2} brain {label}: BOT_HUNT leaves {:?} alone for {} s, or until he has moved {MOVED} m: {why} (#939, Reloaded's own)", m.sim_time,
                     l.who, brain::FORGET);
        }
        let looked = self.after.is_some_and(|a| a.who == l.who && a.looked);
        self.struck.push(Struck { who: l.who, at: l.at, until: m.sim_time + brain::FORGET, looked });
        self.after = self.after.filter(|a| a.who != l.who);
        self.foe = None;
        self.choose(m, g, everyone, label);
    }

    /// The pick (`pick`), else the roam: a roam on its way goes on, else a start point is drawn (`roam`); with neither, the base
    /// goal's own until the retry time is out, a route of the hunt's or the roam's stopped first.
    fn choose(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str) {
        self.unseen = Unseen::default();
        if let Some(who) = self.pick(m, g, everyone, label) {
            self.now = Now::Hunt(who);
            self.planned = true;
            return;
        }
        self.retry = HUNT_RETRY;
        if matches!(self.now, Now::Roam(_)) && self.planned && m.router.walking() {
            return;
        }
        match roam(m, g, label) {
            Some(p) => {
                self.now = Now::Roam(p);
                self.planned = true;
            }
            None => {
                if self.planned {
                    routes::stop(m, g);
                    self.planned = false;
                }
                self.now = Now::Base;
            }
        }
    }

    /// The hunt's pick (decision 1, logged): the candidates (`candidates`) in their order (`order`, a tie by `m`'s draws), the
    /// first whose route `plan_to` finds, that route started. None when there's no one, or every one was refused.
    fn pick(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str) -> Option<Who> {
        let cands = candidates(m, everyone, &self.struck);
        let ordered = order(cands, |n| m.random(n));
        let (got, refused) = first(&ordered, |c| plan_to(m, g, c));
        if log_on() {
            let list = ordered.iter().map(|c| {
                let why = refused.iter().find(|(r, _)| r.who == c.who).map_or(String::new(), |&(_, e)| format!(" (refused: {})", says(e)));
                format!("{:?} {:.1} m{why}", c.who, c.d)
            }).collect::<Vec<_>>().join(", ");
            match got {
                Some(c) => println!("t={:.2} brain {label}: BOT_HUNT picks {:?}, {:.1} m off, its own point {} (of {} hostile alive, nearest first: {list}): {}",
                                    m.sim_time, c.who, c.d, routes::label(g, c.point), ordered.len(), route_said(m, g)),
                None if ordered.is_empty() && !self.struck.is_empty() => {
                    let alone = self.struck.iter().map(|s| format!("{:?} for {:.1} s more", s.who, s.until - m.sim_time)).collect::<Vec<_>>().join(", ");
                    println!("t={:.2} brain {label}: BOT_HUNT's pick finds no one: it leaves every hostile alive alone ({alone}) (#939)", m.sim_time);
                }
                None if ordered.is_empty() => println!("t={:.2} brain {label}: BOT_HUNT's pick finds no one: no hostile alive", m.sim_time),
                None => println!("t={:.2} brain {label}: BOT_HUNT's pick finds no one: every one of {} hostile alive refused ({list})", m.sim_time, ordered.len()),
            }
        }
        got.map(|c| {
            self.foe = Some((c.who, c.d));
            come_about(m, g);
            c.who
        })
    }

    /// The hunt's walk after `who` this frame (GOAL_PURSUE's update, FUN_0002c730, at a run): the route walked within 2 m; at its
    /// end planned again to where the target is now (its start again, 0x2c630), which refused ends the hunt and runs the pick
    /// again (None: the walk of what it chose is the caller's); within 2 m of the target there, straight at it. Moved at a run
    /// with the gun raised. Getting no nearer to the target on the last of it, the way to a point that sees him (#939: `held_there`,
    /// `view_walk`). `dt` the frame's time, and the time of the look-arounds since the last one (`looked_for`; s).
    #[allow(clippy::too_many_arguments)]
    fn hunt_walk(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], who: Who, label: &str, dt: (f32, f32), eyes: Eyes) -> Option<Out> {
        let l = everyone.iter().find(|l| l.who == who).copied()?;
        let c = Candidate { who, at: l.at, point: l.point, d: m.position.distance(l.at) };
        if let Some(v) = self.unseen.view {
            let moved = l.at.distance(v.at);
            // (standing there with him in sight and not identified yet it stays, wherever he goes: #951)
            if moved <= MOVED || v.stood.is_some() && m.sensor.identifying(who) {
                return self.view_walk(m, g, everyone, &l, v, label, dt, eyes);
            }
            if log_on() {
                println!("t={:.2} brain {label}: BOT_HUNT is after {who:?} again: he has moved {moved:.1} m since it took {} to see him from (#939)", m.sim_time,
                         routes::label(g, Some(v.point)));
            }
            self.unseen = Unseen::default();
            routes::stop(m, g);
        }
        let mut s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
        // (#939: the route a teleporter pad took it off on has ended: it counts from here, `held_there`)
        if !s.walking && self.unseen.from.distance(m.position) > AWAY {
            self.unseen = Unseen::default();
        }
        if !s.walking && m.position.xz().distance(l.at.xz()) > nav::ARRIVE {
            match plan_to(m, g, &c) {
                Ok(()) => {
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_HUNT re-plans at its route's end (PURSUE's start again, 0x2c630): {who:?} now {:.1} m off, its own point {}: {}",
                                 m.sim_time, c.d, routes::label(g, c.point), route_said(m, g));
                    }
                    s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
                }
                Err(e) => {
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_HUNT after {who:?} ends: refused at its route's end, {} m off: {}", m.sim_time, c.d.round(), says(e));
                    }
                    self.planned = false;
                    self.foe = None;
                    self.choose(m, g, everyone, label);
                    return None;
                }
            }
        }
        // (#939: the last of the way, and it gets no nearer to him there)
        if self.held_there(m, &l, dt.0, label) {
            let found = self.seek(m, g, &l, label, eyes);
            if found != Found::NotYet {
                off_the_wall(m);
            }
            match found {
                Found::NotYet => {}
                Found::Point(p) => return self.view_walk(m, g, everyone, &l, View { point: p, at: l.at, stood: None }, label, dt, eyes),
                Found::Nothing => {
                    self.leave(m, g, everyone, &l, label, "no point round it sees him");
                    return None;
                }
            }
        }
        // (the route's end with the target within 2 m of it: straight at it, the way PURSUE's one-entry route goes)
        let target = if s.walking { s.target } else { l.at };
        self.foe = Some((who, c.d));
        goals::go(m, Some(&*g), target, Move::held(RUN), true, dt.0);
        Some(Out::Hunts)
    }

    /// Whether `m` is on the last of its way to `l`, a leg to a bare place or none left (within 2 m of him across), and HELD s in a row
    /// there have brought it no more than HEADWAY m nearer to where he is now (#939). By its own running: after a target that runs from it a
    /// bot gets on, and one held at a wall doesn't though he comes nearer. Whether it has a line to him from there isn't asked. With one the
    /// scan can use, it sights him within 1.93 s (the longest wait between two tests of a calm pair, play_pair_table.rs) and the fight runs.
    /// A clear line alone is no sign of that: a hound put at mp1's corner facing away ran backwards against the wall for 40 s, he behind its
    /// back, with its bobbing head's line to him clear now and then. Only the bot's own frames count (`dt`): a look-around neither adds its time
    /// nor starts the count again (#951). A bot that turned to a noise as it ran freely has to come about before it gets on, and with the turn
    /// counted it could begin the look first. (With him running to and fro at mp1's corner the look-arounds took two thirds and more of some
    /// hunts' frames for seconds on end: left out, they have the look begin 1.0 s later on average, 2.5 s at the most.) A bot that a teleporter
    /// pad has taken off (AWAY) isn't held on the rest of the route from the pad's other side. A look that has begun goes on to its end, unless
    /// the bot gets nearer after all: at 15 fps the stuck rule ends the route half a second into it (play_routes.rs STUCK_AFTER), and the next
    /// one can start with a leg to a point (#951; of #939's 706 looks one took over half a second, 9 frames). A bot that was held on that same way
    /// from there before the hunt (`held_before`, #951, logged) has had its time at the wall and is held from the first frame: of #933's staged
    /// hunts that began so (15 on main) none sighted him by running at it for HELD s more.
    fn held_there(&mut self, m: &Player, l: &follow::Lead, dt: f32, label: &str) -> bool {
        let u = &mut self.unseen;
        if u.search.is_none() && m.router.walker.as_ref().is_some_and(|w| w.current().is_some()) {
            *u = Unseen::default();
            return false;
        }
        if u.held > 0.0 && u.from.distance(m.position) > AWAY {
            return false;
        }
        let nearer = u.from.distance(l.at) - m.position.distance(l.at);
        if u.held > 0.0 && nearer <= HEADWAY {
            u.held += dt;
        } else {
            let before = held_before(m, l);
            if before && log_on() {
                println!("t={:.2} brain {label}: BOT_HUNT was held on the straight way to {:?} from here before (#933): it looks for a point that sees him at once (#951)",
                         m.sim_time, l.who);
            }
            *u = Unseen { held: if before { HELD } else { dt }, from: m.position, ..Unseen::default() };
        }
        u.held >= HELD
    }

    /// A frame of the look for a point that sees `l` (#939, logged; `Search`), started when it isn't yet. With one, the route to it is
    /// started (`routes::plan`), the approach's stop point let go.
    fn seek(&mut self, m: &mut Player, g: &mut Graph, l: &follow::Lead, label: &str, eyes: Eyes) -> Found {
        let b = Build::of(m, l);
        let look = self.unseen.search.get_or_insert_with(|| Search::start(m, g));
        let mut found = look.frame(m, g, &b, l, eyes);
        look.frames += 1;
        if let Found::Point(p) = found {
            match routes::plan(m, g, Dest::Point(p), "BOT_HUNT: a point that sees its target (#939)") {
                Ok(()) => m.router.stop = None,
                Err(_) => {
                    // (found a way to it when it was tested, and none now: the bot's own point is another since)
                    look.far = look.far.filter(|&f| f != p);
                    found = look.rest();
                }
            }
        }
        if let Some(a) = self.after.as_mut().filter(|a| a.who == l.who && found != Found::NotYet) {
            a.looked = true;
        }
        if found != Found::NotYet && log_on() {
            let built = format!("its head {:.2} m and its hips {:.2} m over its feet, its gun reaching {:.0} m and its sight of him {:.0} m", b.head, b.hips, b.reach,
                                b.sight);
            let took = format!("{} of the {} points within {VIEW_WITHIN} m of its own point {} tested in {} frames; refused: {}; {built}", look.tested,
                               look.points.len(), routes::label(g, m.router.own.point), look.frames, look.refusals());
            let what = match found {
                Found::Point(p) => {
                    let apart = b.apart(feet_at(g.nodes[p as usize].at, eyes), l);
                    let far = if look.far == Some(p) { format!(", none within {} m of him doing", brain::IDENTIFY_NEAR) } else { String::new() };
                    format!("goes to {}, which sees him, {apart:.1} m from him{far} ({took}): {}", routes::label(g, Some(p)), route_said(m, g))
                }
                _ => format!("finds no point that sees him ({took})"),
            };
            println!("t={:.2} brain {label}: BOT_HUNT gets no nearer to {:?}, {:.1} m off, from ({:.1}, {:.1}, {:.1}) for {HELD} s: it {what} (#939, Reloaded's own)",
                     m.sim_time, l.who, m.position.distance(l.at), m.position.x, m.position.y, m.position.z);
        }
        found
    }

    /// One frame of the way to `v`, the point that sees the target `l`, and of the stand there (#939): the route walked at the hunt's
    /// run, the gun up, till it is within 2 m of the point (`nav::ARRIVE`) with the lines clear from where it is, else within
    /// 0.6 m (`nav::CORNER_RADIUS`, as a walk closes to a corner); planned again when a look-around has reset it (`dt`, as in
    /// `hunt_walk`), or when the step counts the point as reached though the bot never came so near it (`came_within`, #951: at 0.6 m, or
    /// at a start point's own 0.75, the walk asks FUN_00025870 too), or once when it is lost short of the point (#951: the stuck rule ends a way
    /// at a corner beside the bot's own point, and from where it has got to by then the way is mostly another: `Unseen::lost`). Then it stands,
    /// turned to him, as long as its scan sees him and has yet to identify him, the rest of the time VIEW_STAND s at most, VIEW_LONGEST in
    /// all (`Stand`, #951), a look-around's time counted. The fight takes it over once the target pick has him. The stand over, or the way
    /// lost a second time, he is left alone (`leave`; None: the walk of what it chose is the caller's).
    #[allow(clippy::too_many_arguments)]
    fn view_walk(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], l: &follow::Lead, mut v: View, label: &str, dt: (f32, f32),
                 eyes: Eyes) -> Option<Out> {
        self.foe = Some((l.who, m.position.distance(l.at)));
        if v.stood.is_none() {
            let b = Build::of(m, l);
            let within = if b.sees(feet_at(m.position + Vec3::Y * GROUND, eyes), l, eyes).is_ok() { nav::ARRIVE } else { nav::CORNER_RADIUS };
            let was = m.router.last.unwrap_or(m.position);
            let mut s = routes::step(m, g, nav::ARRIVE, within);
            let mut there = s.reached.is_some() && came_within(was, m.position, g.nodes[v.point as usize].at) <= s.radius;
            let lost = s.reached.is_none() && dt.1 == 0.0;
            if !s.walking && !there && !(lost && self.unseen.lost) {
                let to = routes::label(g, Some(v.point));
                let (why, said) = if lost {
                    self.unseen.lost = true;
                    ("BOT_HUNT: again, its way lost (#951)",
                     Some(format!("way to {to} is lost at ({:.1}, {:.1}): planned again from there, once", m.position.x, m.position.z)))
                } else if s.reached.is_some() {
                    let past = m.position.xz().distance(g.nodes[v.point as usize].at.xz());
                    ("BOT_HUNT: again, the point behind it (#951)",
                     Some(format!("walk counts {to} as reached {past:.1} m past it, which it never came within {:.1} m of: its way there planned again", s.radius)))
                } else {
                    ("BOT_HUNT: again after a look-around (#939)", None)
                };
                if let Some(said) = said.filter(|_| log_on()) {
                    println!("t={:.2} brain {label}: BOT_HUNT's {said} (#951)", m.sim_time);
                }
                // (a step right after a plan is no run past anything: it only asks how far off the point is)
                s = if routes::plan(m, g, Dest::Point(v.point), why).is_ok() { routes::step(m, g, nav::ARRIVE, within) } else { nav::Step::default() };
                there = s.reached.is_some();
            }
            if s.walking {
                self.unseen.view = Some(v);
                goals::go(m, Some(&*g), s.target, Move::held(RUN), true, dt.0);
                return Some(Out::Hunts);
            }
            if !there {
                self.leave(m, g, everyone, l, label, &format!("its way to {} is lost at ({:.1}, {:.1})", routes::label(g, Some(v.point)), m.position.x, m.position.z));
                return None;
            }
            if log_on() {
                println!("t={:.2} brain {label}: BOT_HUNT stands at {}, turned to {:?} {:.1} m off, till it has identified him: {VIEW_STAND} s at most of him out of its \
                          sight, or identified and its shot not clear, {VIEW_LONGEST} s in all (#939, #951)", m.sim_time, routes::label(g, Some(v.point)), l.who,
                         m.position.distance(l.at));
            }
        }
        let waits = m.sensor.identifying(l.who);
        let stood = v.stood.map_or(Stand::default(), |s| s.on(dt.0 + dt.1, waits));
        if let Some(limit) = stood.over() {
            let him = match m.sensor.unseen(l.who) {
                Some(0.0) if waits => "in its sight and not identified yet",
                Some(0.0) => "in its sight and identified, its shot not clear",
                _ => "out of its sight",
            };
            self.leave(m, g, everyone, l, label, &format!("{limit} s at {} and no fight: he is {him}, {:.1} s after it came there", routes::label(g, Some(v.point)),
                                                          stood.all));
            return None;
        }
        v.stood = Some(stood);
        self.unseen.view = Some(v);
        goals::stand(m);
        face_toward(m, l.head);
        Some(Out::Hunts)
    }

    /// The roam's walk to start point `p` this frame: the route walked within 2 m at a run, the gun down; at its end (the point
    /// reached, or the route lost short of it) another start point is drawn (None: the caller walks it), or with none left the
    /// base goal runs.
    fn roam_walk(&mut self, m: &mut Player, g: &mut Graph, p: u32, label: &str, dt: f32) -> Option<Out> {
        let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
        if s.walking {
            self.foe = None;
            goals::go(m, Some(&*g), s.target, Move::held(RUN), false, dt);
            return Some(Out::Roams);
        }
        if log_on() {
            println!("t={:.2} brain {label}: BOT_ROAM {} {}: draws again", m.sim_time,
                     if s.reached.is_some() { "reaches" } else { "loses its route short of" }, start_label(g, p));
        }
        self.planned = false;
        match roam(m, g, label) {
            Some(q) => {
                self.now = Now::Roam(q);
                self.planned = true;
                None
            }
            None => {
                self.now = Now::Base;
                Some(Out::Base)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::level::WorldPoint;

    /// A candidate `who` (an NPC number) at `d` m.
    fn cand(who: u32, d: f32) -> Candidate {
        Candidate { who: Who::Npc(who, 0), at: Vec3::new(d, 0.0, 0.0), point: Some(0), d }
    }

    /// The order's NPC numbers.
    fn ids(cs: &[Candidate]) -> Vec<u32> {
        cs.iter().map(|c| match c.who {
            Who::Npc(n, _) => n,
            Who::Squad(c) => 100 + c as u32,
        }).collect()
    }

    /// Decision 1: the pick goes nearest first, and draws nothing where no two are at one distance.
    #[test]
    fn the_pick_goes_nearest_first() {
        let mut draws = 0;
        let o = order(vec![cand(1, 20.0), cand(2, 5.0), cand(3, 12.5), cand(4, 40.0)], |_| {
            draws += 1;
            0
        });
        assert_eq!(ids(&o), vec![2, 3, 1, 4]);
        assert_eq!(draws, 0, "no tie: no draw");
    }

    /// Decision 1: candidates at one distance go in the order of the bot's seeded draws (`Player::random`): the same seed gives
    /// the same order every time, other seeds other orders; the nearer one before the tie and the farther after it stay put, and
    /// a tie of three takes two draws.
    #[test]
    fn a_tie_goes_by_the_seeded_draw() {
        let tie = || vec![cand(1, 10.0), cand(2, 10.0), cand(3, 10.0), cand(4, 3.0), cand(5, 30.0)];
        let by_seed = |seed: u32| {
            let mut m = Player::new(OTHER);
            m.rng = seed;
            let mut draws = 0;
            let o = order(tie(), |n| {
                draws += 1;
                m.random(n)
            });
            (ids(&o), draws)
        };
        let (a, draws) = by_seed(0x1234_5678);
        assert_eq!(draws, 2, "a Fisher-Yates shuffle of three");
        assert_eq!((a[0], a[4]), (4, 5), "the nearer and the farther stay put");
        assert_eq!(by_seed(0x1234_5678).0, a, "the same seed: the same order");
        let orders: std::collections::HashSet<Vec<u32>> = (1..200u32).map(|s| by_seed(s.wrapping_mul(0x9E37_79B9) | 1).0).collect();
        assert_eq!(orders.len(), 6, "every order of the three comes from some seed: {orders:?}");
    }

    /// Decision 1: a candidate whose route is refused is struck out and the next one tried; none taken when every one is.
    #[test]
    fn a_refused_candidate_is_struck_out() {
        let o = order(vec![cand(1, 5.0), cand(2, 8.0), cand(3, 9.0)], |_| 0);
        let (got, refused) = first(&o, |c| if c.who == Who::Npc(1, 0) { Err(NoRoute::Unreachable) } else { Ok(()) });
        assert_eq!(got.map(|c| c.who), Some(Who::Npc(2, 0)), "the next one");
        assert_eq!(refused.iter().map(|&(c, e)| (c.who, e)).collect::<Vec<_>>(), vec![(Who::Npc(1, 0), NoRoute::Unreachable)]);
        let (got, refused) = first(&o, |_| Err(NoRoute::NoGoal));
        assert!(got.is_none() && refused.len() == 3, "all refused: no one");
    }

    /// A plain world point named `name` at (x, 0, z) linking to `links` (by name); a start point with `start`.
    fn point(name: u32, x: f32, z: f32, links: &[u32], start: bool) -> WorldPoint {
        WorldPoint { name, kind: if start { 0x1BAF_DC0D } else { 0xF95A_FB93 }, at: Vec3::new(x, 0.0, z), flags: 0xffff_4000, radius: -1.0,
                     links: links.to_vec(), state: nav::VALID, cover: None }
    }

    /// A line of points 10 m apart along x, linked both ways: 0 and 4 start points, a point off by itself (5) at the far end.
    fn line() -> Graph {
        Graph::new(&[point(1, 0.0, 0.0, &[2], true), point(2, 10.0, 0.0, &[1, 3], false), point(3, 20.0, 0.0, &[2, 4], false),
                     point(4, 30.0, 0.0, &[3, 5], false), point(5, 40.0, 0.0, &[4], true), point(6, 40.0, 30.0, &[], false)])
    }

    /// A bot on No Allegiance on point 0, with the sight distance of most bot types, 50 m.
    fn a_bot() -> Player {
        let mut m = Player::new(OTHER);
        m.position = Vec3::new(0.5, 0.0, 0.0);
        m.team = 7;
        m.sensor.vision = 50.0;
        m.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        m.router.own.point = Some(0);
        m
    }

    /// A character on No Allegiance at node `at` of `line` (its own point that node), alive or not.
    fn someone(g: &Graph, id: u32, at: u32, alive: bool) -> follow::Lead {
        let p = g.nodes[at as usize].at;
        follow::Lead { who: Who::Npc(id, 0), at: p, point: Some(at), class: 1, head: p, hips: p, human: false, team: 7, alive, visibility: 1.0 }
    }

    /// The capture's step (s).
    const DT: f32 = 1.0 / 15.0;

    /// One frame of the bot's: the sense step's `next_frame`, then the calm step's update.
    fn frame(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead]) -> Out {
        next_frame(m, "test");
        update(m, g, everyone, "test", DT)
    }

    /// The frames of DT it takes an f32 count up from 0 to reach `t`, summed as the update sums them (45 make a hair under 3 s
    /// in f32, as 90 make a hair under 6: play_slots.rs).
    fn frames_up_to(t: f32) -> usize {
        let (mut s, mut n) = (0.0f32, 0);
        while s < t {
            s += DT;
            n += 1;
        }
        n
    }

    /// The frames of DT it takes an f32 count down from `t` to reach 0 or under.
    fn frames_down_from(t: f32) -> usize {
        let (mut s, mut n) = (t, 0);
        loop {
            s -= DT;
            n += 1;
            if s <= 0.0 {
                return n;
            }
        }
    }

    /// Decision 2: the hunt waits out its 3 s of calm (the base goal runs), then plans a route after the one hostile alive; a frame
    /// it didn't run (a goal over it) starts the count again.
    #[test]
    fn the_hunt_waits_out_its_delay() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        let frames = frames_up_to(HUNT_DELAY);
        for k in 0..frames - 1 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "frame {k}: the base goal's");
            assert!(m.router.walker.is_none(), "no route yet");
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "3 s of calm: the hunt");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "a route to its target's point: {:?}", m.router.dest);
        assert_eq!(m.goals.hunt.name(), Some("BOT_HUNT"));
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(Who::Npc(2, 0)));
        assert_eq!(m.router.asked, RUN, "at a run");
        // (a frame a goal over it ran: the hunt set aside, its start due)
        next_frame(&mut m, "test");
        assert_eq!(m.goals.hunt.name(), None, "not run this frame");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the calm counted from 0 again");
    }

    /// `frames` frames with `goal` as the alarm's over the hunt: the sense step's `next_frame`, then `think`'s call of `look`.
    fn under(m: &mut Player, goal: alarm::State, frames: usize) {
        m.goals.alarm = goal;
        for _ in 0..frames {
            next_frame(m, "test");
            look(m, "test", DT);
        }
    }

    /// `frames` frames of a look-around over the hunt: a turn on the spot, INVESTIGATE_GUARD.
    fn looks(m: &mut Player, frames: usize) {
        under(m, alarm::State::guarding(), frames);
    }

    /// #913: a look-around's frames count as calm and are no set-aside: the delay runs through them, past it the hunt goes on
    /// after its target at once, planned again (the look-around reset its route), and one right after another goal starts the
    /// count with its own first frame. Any other goal over the hunt still sets it aside.
    #[test]
    fn a_look_around_counts_as_calm() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        let frames = frames_up_to(HUNT_DELAY);
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the delay's first frame");
        looks(&mut m, frames);
        assert!(m.router.walker.is_none(), "the look-around plans nothing");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "the look-around's time counted: the hunt");
        // (past the delay: a look-around's end resets the route, play_alarm.rs `run`)
        looks(&mut m, 3);
        routes::stop(&mut m, &mut g);
        assert_eq!(m.goals.hunt.name(), None, "not run this frame");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "on again at once, no new 3 s");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "planned again: {:?}", m.router.dest);
        // (a goal that isn't a look-around: set aside)
        next_frame(&mut m, "test");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the count from 0 again");
        // (a look-around right after another goal, nothing run before it: its first frame counts too)
        let mut m = a_bot();
        next_frame(&mut m, "test");
        looks(&mut m, frames);
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "counted from the look-around's first frame");
    }

    /// #913: a frame of another goal after a look-around sets the hunt aside as ever, and the look-around's time goes with it:
    /// neither the update that follows (`Hunt::run`'s reset) nor another look-around (`look`'s) counts it.
    #[test]
    fn an_interrupted_look_arounds_time_is_dropped() {
        let mut g = line();
        let frames = frames_up_to(HUNT_DELAY);
        // (a look-around long enough for the whole delay, one frame of another goal, then the update: counted from 0)
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        frame(&mut m, &mut g, &everyone);
        looks(&mut m, frames);
        // (another goal's frame: neither the update nor a look-around)
        next_frame(&mut m, "test");
        for k in 0..frames - 1 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "frame {k}: the first look-around's time dropped");
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "a whole delay of its own");
        // (the same with another look-around after that goal: the count starts with its first frame, the first one's gone)
        let mut m = a_bot();
        frame(&mut m, &mut g, &everyone);
        looks(&mut m, frames);
        next_frame(&mut m, "test");
        looks(&mut m, 1);
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the second look-around's one frame alone counts");
    }

    /// #937: only the turn on the spot counts, whoever the bot is (`look` asks no personality): a walk to a noise,
    /// GOAL_INVESTIGATE, is no look-around in its turn (the phase that looks the same as INVESTIGATE_GUARD's) or its run to the
    /// point, and sets the hunt aside, its count starting again from 0. One to the bot's own point counts all through (#951): it
    /// is there already, and shot upon shot from beside it would keep the count at 0.
    #[test]
    fn a_walk_to_a_noise_starts_the_count_again() {
        let mut g = line();
        let frames = frames_up_to(HUNT_DELAY);
        for walking in [false, true] {
            let mut m = a_bot();
            let own = m.router.own.point.expect("a point of its own");
            let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
            frame(&mut m, &mut g, &everyone);
            under(&mut m, alarm::State::investigating(walking, own + 1), frames);
            for k in 0..frames - 1 {
                assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "walking {walking}, frame {k}: counted from 0 again");
            }
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "walking {walking}: a whole delay of its own");
            let mut m = a_bot();
            frame(&mut m, &mut g, &everyone);
            under(&mut m, alarm::State::investigating(walking, own), frames);
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "walking {walking}, to its own point: the time counted");
        }
    }

    /// Decision 1's refusals and decision 8: with no one to hunt (the only hostile dead) the bot roams to a start point drawn at
    /// random (not the one it stands on), and the pick runs again HUNT_RETRY s later: one alive by then is hunted. With no world
    /// point of its own (no walk graph where it stands) neither the hunt nor the roam takes, and the base goal runs.
    #[test]
    fn with_no_one_to_hunt_it_roams() {
        let mut g = line();
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), someone(&g, 2, 3, false)];
        let frames = frames_up_to(HUNT_DELAY);
        for _ in 0..frames - 1 {
            frame(&mut m, &mut g, &everyone);
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Roams, "no one alive: the roam");
        assert!(matches!(m.router.dest, Some(Dest::Point(4))), "to the other start point: {:?}", m.router.dest);
        assert_eq!(m.goals.hunt.name(), Some("BOT_ROAM"));
        everyone[1].alive = true;
        let retry = frames_down_from(HUNT_RETRY);
        for _ in 0..retry - 1 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Roams, "still roaming till the retry");
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "the pick again: it hunts");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })));
        // (a target off the graph's way, point 5 linked to nothing: refused, the roam)
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 5, true)];
        for _ in 0..frames - 1 {
            frame(&mut m, &mut g, &everyone);
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Roams, "its only target unreachable: the roam");
        // (no world point of its own: nothing takes)
        let mut m = a_bot();
        m.router.own.point = None;
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        for _ in 0..frames + 5 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "no world point: the base goal's own");
        }
        assert!(m.router.walker.is_none());
    }

    /// A target that dies ends the hunt; the next nearest is picked at once.
    #[test]
    fn a_dead_target_ends_the_hunt() {
        let mut g = line();
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), someone(&g, 2, 2, true), someone(&g, 3, 4, true)];
        let frames = frames_up_to(HUNT_DELAY);
        for _ in 0..frames {
            frame(&mut m, &mut g, &everyone);
        }
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(Who::Npc(2, 0)), "the nearer one first");
        everyone[1].alive = false;
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts);
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(Who::Npc(3, 0)), "the next one at once");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(4), .. })));
    }

    /// A character `id` at `at` whose own point is `own`, alive: one the bot can share a point with (#939).
    fn at_place(id: u32, at: Vec3, own: u32) -> follow::Lead {
        follow::Lead { who: Who::Npc(id, 0), at, point: Some(own), class: 1, head: at, hips: at, human: false, team: 7, alive: true, visibility: 1.0 }
    }

    /// The flat floor of `line`'s points for #939's tests: a character's feet GROUND under its place there, as `a_bot`'s are.
    fn flat(_: Vec3) -> f32 {
        GROUND
    }

    /// One frame of the bot's as `frame`'s, on its clock, with the level's lines as `clear` has them (#939).
    fn frame_seeing(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], clear: &dyn Fn(Vec3, Vec3) -> bool) -> Out {
        m.sim_time += DT;
        next_frame(m, "test");
        update_by(m, g, everyone, "test", DT, Eyes { clear, floor: &flat })
    }

    /// The bot's hunt after `everyone` through its delay and HELD s on the last of its way, held where it is (no physics here), which its first
    /// frame counts: the frame they are up, whose look is done in it, `line` having fewer points than a frame tests (#939).
    fn held(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], clear: &dyn Fn(Vec3, Vec3) -> bool) -> Out {
        for _ in 0..frames_up_to(HUNT_DELAY) + frames_up_to(HELD) - 2 {
            frame_seeing(m, g, everyone, clear);
        }
        assert!(matches!(m.router.dest, Some(Dest::Character { .. })), "after its target till then: {:?}", m.router.dest);
        frame_seeing(m, g, everyone, clear)
    }

    /// The point the hunt is on its way to, or at, to see its target from (#939).
    fn view(m: &Player) -> Option<u32> {
        m.goals.hunt.unseen.view.map(|v| v.point)
    }

    /// #951: a way that starts behind the bot is come about to with its feelers off, and at a walk if it was running, by the follow's own test and time
    /// (FUN_00058740); one that doesn't is run as ever. So the way to the pick's target, the roam's and the one to whoever hurt it. On a leg straight at the
    /// target, one with the bot's own point, the feelers stay on. Where they are off, #933's count of a hold it is in leaves it as long.
    #[test]
    fn it_comes_about_to_a_way_that_starts_behind_it() {
        use std::f32::consts::FRAC_PI_2;
        // (facing along the points or away from them, and its pace level; the feelers' time off and the level then)
        for (yaw, level, off, then) in [(-FRAC_PI_2, 3, 0.0, 3), (FRAC_PI_2, 3, OFF_THE_WALL, 2), (FRAC_PI_2, 1, OFF_THE_WALL, 1)] {
            for way in ["the pick's", "the roam's", "to whoever hurt it", "straight at him"] {
                let mut g = line();
                let mut m = a_bot();
                (m.yaw, m.router.cap) = (yaw, level);
                routes::mark_held(&mut m, 2.4);
                let straight = way == "straight at him";
                let him = if straight { at_place(2, Vec3::new(6.0, 0.0, 0.0), 0) } else { someone(&g, 2, 3, true) };
                let everyone = [follow::Lead::of(&m), him];
                let mut h = Hunt::default();
                match way {
                    "the roam's" => assert_eq!(roam(&mut m, &mut g, "test"), Some(4)),
                    "to whoever hurt it" => h.turn_on(&mut m, &mut g, &everyone, After { who: everyone[1].who, until: 15.0, fresh: true, looked: false }, "test"),
                    _ => h.choose(&mut m, &mut g, &everyone, "test"),
                }
                assert!(m.router.walking(), "{way}: a route");
                let off = if straight { 0.0 } else { off };
                assert_eq!((m.router.avoid.feelers_off, m.router.cap), (off, then), "{way}, facing {yaw}, at level {level}");
                // (2.5 s: play_routes.rs HELD_OUT)
                assert_eq!(routes::held_for(&m), if off > 0.0 { 2.5 - OFF_THE_WALL } else { 2.4 }, "{way}, facing {yaw}, at level {level}: the hold");
            }
        }
    }

    /// #939: a target with the bot's own point is a route of one entry, his place. Held short of him, with no fight started, the bot pushes on
    /// for HELD s, then goes to the first point, by links, that sees him, its feelers off as it sets off: here the first past a wall at x 15, or
    /// its own with nothing between them, to stand there turned to him.
    #[test]
    fn a_target_behind_a_wall_is_gone_round_to_a_point_that_sees_him() {
        for (wall, sees) in [(15.0, 2), (-1.0, 0)] {
            let mut g = line();
            let mut m = a_bot();
            // (facing him: no turn to his way)
            m.yaw = -std::f32::consts::FRAC_PI_2;
            let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
            let clear = |a: Vec3, _: Vec3| a.x > wall;
            for _ in 0..frames_up_to(HUNT_DELAY) {
                frame_seeing(&mut m, &mut g, &everyone, &clear);
            }
            let w = m.router.walker.as_ref().unwrap();
            assert_eq!((w.entries.len(), w.current(), m.router.asked), (1, None, RUN), "the one-entry route, at a run");
            assert_eq!(m.router.avoid.feelers_off, 0.0, "its feelers on");
            let mut m = a_bot();
            assert_eq!(held(&mut m, &mut g, &everyone, &clear), Out::Hunts);
            assert!(matches!(m.router.dest, Some(Dest::Point(p)) if p == sees), "a wall at {wall}: {:?}", m.router.dest);
            assert_eq!(view(&m), Some(sees));
            assert_eq!(m.router.asked, if sees == 0 { 1 } else { RUN }, "at a run, or there");
            assert_eq!(m.router.avoid.feelers_off, OFF_THE_WALL);
            assert_eq!((m.goals.hunt.name(), m.goals.hunt.watch().map(|w| w.0)), (Some("BOT_HUNT"), Some(Who::Npc(2, 0))), "still the hunt after him");
        }
    }

    /// #939: a walk from point to point starts no look, however long the bot is held on it (the stuck rule's business): only the last of the
    /// way counts, from its start.
    #[test]
    fn a_leg_to_a_point_starts_no_look() {
        let mut g = line();
        let everyone = [follow::Lead::of(&a_bot()), at_place(2, Vec3::new(30.0, 0.0, 6.0), 3)];
        let mut m = a_bot();
        for _ in 0..frames_up_to(HUNT_DELAY) + 10 * frames_up_to(HELD) {
            frame_seeing(&mut m, &mut g, &everyone, &|_, _| false);
        }
        assert_eq!((view(&m), m.goals.hunt.unseen.held, m.goals.hunt.struck.len()), (None, 0.0, 0));
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "{:?}", m.router.dest);
        while m.router.walker.as_ref().unwrap().current().is_some() {
            on_entry(&mut m);
            frame_seeing(&mut m, &mut g, &everyone, &|_, _| false);
        }
        for k in 1..frames_up_to(HELD) {
            assert!(m.goals.hunt.struck.is_empty(), "frame {k} of the last leg: {:?}", m.goals.hunt.unseen);
            frame_seeing(&mut m, &mut g, &everyone, &|_, _| false);
        }
        assert_eq!(m.goals.hunt.struck.len(), 1, "{:?}", m.goals.hunt.unseen);
    }

    /// #939: a bot that still gets nearer to its target, by over HEADWAY m in each HELD s, looks for no point: it sights him sooner by running
    /// on. Once it is held it does. Its own running counts, against where he is now: after one who runs from it as fast it gets on, and held
    /// while he comes nearer it doesn't.
    #[test]
    fn a_bot_that_gets_nearer_runs_on() {
        let blind = |_: Vec3, _: Vec3| false;
        // (m a frame along x: its and his; whether it looks)
        for (its, his, looks) in [(0.04, 0.0, false), (0.02, 0.0, true), (0.2, 0.2, false), (0.0, -0.1, true)] {
            let mut g = line();
            let mut m = a_bot();
            let mut everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(8.0, 0.0, 0.0), 0)];
            for _ in 0..frames_up_to(HUNT_DELAY) - 1 {
                frame_seeing(&mut m, &mut g, &everyone, &blind);
            }
            let mut looked = None;
            for k in 1..=2 * frames_up_to(HELD) {
                frame_seeing(&mut m, &mut g, &everyone, &blind);
                if !m.goals.hunt.struck.is_empty() {
                    looked = Some(k);
                    break;
                }
                m.position.x += its;
                everyone[1].at.x += his;
            }
            assert_eq!(looked, looks.then_some(frames_up_to(HELD)), "{its} m a frame, he {his}");
            // (and then held)
            if !looks {
                let mut frames = 0;
                while m.goals.hunt.struck.is_empty() {
                    frame_seeing(&mut m, &mut g, &everyone, &blind);
                    frames += 1;
                    assert!(frames <= frames_up_to(HELD), "held, {its} m a frame before: {:?}", m.goals.hunt.unseen);
                }
            }
        }
    }

    /// #939: a teleporter pad on the line at him takes the bot over AWAY m off: however long it is held there on the rest of that route, it isn't
    /// counted. Once the route has ended, by the stuck rule or within 2 m of him on another storey, it counts from the start. One that strays less
    /// is held as before.
    #[test]
    fn a_bot_a_pad_takes_off_counts_from_its_next_way() {
        let blind = |_: Vec3, _: Vec3| false;
        for (off, taken, ends) in [(Vec3::X * -(AWAY + 1.0), true, false), (Vec3::new(7.5, AWAY + 1.0, 0.0), true, true), (Vec3::X * -(AWAY - 1.0), false, false)] {
            let mut g = line();
            let mut m = a_bot();
            let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(8.0, 0.0, 0.0), 0)];
            for _ in 0..frames_up_to(HUNT_DELAY) + frames_up_to(HELD) - 2 {
                frame_seeing(&mut m, &mut g, &everyone, &blind);
            }
            m.position += off;
            if !ends {
                for _ in 0..3 * frames_up_to(HELD) {
                    frame_seeing(&mut m, &mut g, &everyone, &blind);
                }
                assert_eq!(m.goals.hunt.struck.is_empty(), taken, "{off} off, on the same route");
                routes::stop(&mut m, &mut g);
            }
            if taken {
                for k in 1..frames_up_to(HELD) {
                    frame_seeing(&mut m, &mut g, &everyone, &blind);
                    assert!(m.goals.hunt.struck.is_empty(), "{off} off, frame {k} from its end");
                }
                frame_seeing(&mut m, &mut g, &everyone, &blind);
                assert_eq!(m.goals.hunt.struck.len(), 1, "{off} off, held there");
            }
        }
    }

    /// The point a whole look of `m`'s takes, built as `b`, against `l` with the level's lines as `clear` has them (#939).
    fn takes(g: &Graph, m: &Player, b: Build, l: &follow::Lead, clear: &dyn Fn(Vec3, Vec3) -> bool) -> Option<u32> {
        let mut look = Search::start(m, g);
        loop {
            match look.frame(m, g, &b, l, Eyes { clear, floor: &flat }) {
                Found::NotYet => {}
                Found::Point(p) => return Some(p),
                Found::Nothing => return None,
            }
        }
    }

    /// A bot for `takes`: its head 1.7 m over its feet, its hips where `a_bot`'s are, a view of 90 degrees, a gun that reaches 60 m (#939) and a
    /// sight that goes farther (#951).
    const BUILD: Build = Build { head: 1.7, hips: -GROUND, fov: 90.0, reach: 60.0, sight: 80.0 };

    /// #939: a point that sees him itself, but not from 2 m short of it on the way there, where the walk can end, is passed over for the
    /// next (mp1's h_1a9db2ef); so is one with the head's line clear and the gun's blocked, one out of the gun's reach, and for a view of
    /// 60 degrees one he is too far under. The gun's line may end at his head or his hips.
    #[test]
    fn a_point_that_sees_him_only_from_itself_is_passed_over() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
        assert_eq!(held(&mut m, &mut g, &everyone, &|a, _| a.x > 19.0), Out::Hunts);
        assert_eq!(view(&m), None, "point 2 refused, and its route the frame's one");
        assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &|a, _| a.x > 19.0), Out::Hunts);
        assert_eq!(view(&m), Some(3), "the next");
        // (the look alone)
        let b = BUILD;
        let mut l = at_place(2, Vec3::new(6.0, 0.0, 0.0), 0);
        l.head.y += 0.8;
        // (its gun's line starts from its hips, here at height 0)
        let gun = |a: Vec3| a.y.abs() < 1e-3;
        assert_eq!(takes(&g, &m, b, &l, &|a, _| a.x > 15.0), Some(2));
        assert_eq!(takes(&g, &m, b, &l, &|a, _| a.x > if gun(a) { 25.0 } else { 15.0 }), Some(3), "the gun's line blocked at point 2");
        assert_eq!(takes(&g, &m, b, &l, &|a, to| a.x > 15.0 && (!gun(a) || to.y < 0.5)), Some(2), "the gun's to his hips");
        assert_eq!(takes(&g, &m, b, &l, &|a, to| a.x > 15.0 && (!gun(a) || to.y > 0.5)), Some(2), "or to his head");
        assert_eq!(takes(&g, &m, Build { reach: 10.0, ..b }, &l, &|a, _| a.x > 15.0), None, "14 m off, and more");
        // (30 m under it: 65 degrees down from point 2, 51 from point 3)
        let under = at_place(2, Vec3::new(6.0, -30.0, 0.0), 0);
        assert_eq!(takes(&g, &m, b, &under, &|a, _| a.x > 15.0), Some(2));
        assert_eq!(takes(&g, &m, Build { fov: 60.0, ..b }, &under, &|a, _| a.x > 15.0), Some(3), "too steep for a view of 60 degrees");
        // (a teleporter pad's own point: never)
        g.pads.push(nav::Pad { point: 2, entry: 5, to: 5, data: false, plate: nav::Plate { inv: Mat4::IDENTITY, half: Vec3::ZERO } });
        assert_eq!(takes(&g, &m, b, &l, &|a, _| a.x > 15.0), Some(3), "a pad's point");
    }

    /// #939: the scan identifies a target under 15 m off at once, and one farther off only after seconds of looking at him, longer than the
    /// stand (FUN_00054f90). So the look goes past the points that see him from farther off to one within 15 m, from where the walk to it
    /// ends too, and takes the first of the others when there is none.
    #[test]
    fn a_point_near_enough_to_identify_him_comes_first() {
        let g = line();
        let m = a_bot();
        let on = at_place(2, Vec3::new(38.0, 0.0, 0.0), 4);
        assert_eq!(takes(&g, &m, BUILD, &on, &|_, _| true), Some(3), "8 m off him; points 0, 1 and 2 are 38, 28 and 18 m off");
        assert_eq!(takes(&g, &m, BUILD, &on, &|a, _| (5.0..25.0).contains(&a.x)), Some(1), "none so near: the first that sees him");
        assert_eq!(takes(&g, &m, BUILD, &on, &|_, _| false), None);
        // (24 m on: point 1 is 14 m off him, but the walk to it can end 2 m short, 16 m off)
        assert_eq!(takes(&g, &m, BUILD, &at_place(2, Vec3::new(24.0, 0.0, 0.0), 2), &|_, _| true), Some(2));
    }

    /// #951: a point he is farther from than the bot sees him is passed over (FUN_0004d140): its sight distance, 1.15 times it for one it knows
    /// (FUN_000481c0), and less of either as a Hawk cloaks, to none when she is out of sight altogether.
    #[test]
    fn a_point_too_far_off_to_see_him_from_is_passed_over() {
        let g = line();
        let mut m = a_bot();
        let mut l = at_place(2, Vec3::new(6.0, 0.0, 0.0), 0);
        let past = |a: Vec3, _: Vec3| a.x > 15.0;
        assert_eq!(takes(&g, &m, Build { sight: 14.5, ..BUILD }, &l, &past), Some(2), "14 m off him");
        assert_eq!(takes(&g, &m, Build { sight: 13.5, ..BUILD }, &l, &past), None, "farther than it sees him, as the rest are");
        // (its own build)
        assert_eq!(Build::of(&m, &l).sight, 50.0);
        l.visibility = 0.25;
        assert_eq!(Build::of(&m, &l).sight, 12.5, "she cloaks");
        m.sensor.remember(l.who, l.hips);
        assert!((Build::of(&m, &l).sight - 50.0 * 1.15 * 0.25).abs() < 1e-3, "and is a contact");
        l.visibility = 0.0;
        assert_eq!(takes(&g, &m, Build { sight: Build::of(&m, &l).sight, ..BUILD }, &l, &|_, _| true), None, "cloaked altogether");
    }

    /// #939: with no point that sees him he is left alone, and the next hostile hunted, the feelers off as the bot sets off; with no other it
    /// roams. The pick leaves him out for 15 s, but takes him up at once when he has moved over 2 m.
    #[test]
    fn a_target_no_point_sees_is_left_alone() {
        let mut g = line();
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0), someone(&g, 3, 3, true)];
        assert_eq!(held(&mut m, &mut g, &everyone, &|_, _| false), Out::Hunts);
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(Who::Npc(3, 0)), "the farther one, whom the pick would have next");
        assert_eq!(m.router.avoid.feelers_off, OFF_THE_WALL);
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "{:?}", m.router.dest);
        // (alone with him: the roam, for the 15 s from there, then after him again)
        let mut m = a_bot();
        everyone[2].alive = false;
        assert_eq!(held(&mut m, &mut g, &everyone, &|_, _| false), Out::Roams);
        let left = m.sim_time;
        while m.sim_time - left < brain::FORGET - 1.5 * DT {
            assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &|_, _| false), Out::Roams, "{:.2} s after", m.sim_time - left);
        }
        let mut frames = 0;
        while frame_seeing(&mut m, &mut g, &everyone, &|_, _| false) == Out::Roams {
            frames += 1;
            assert!(frames < 3, "taken up again once the time is out, not at the next retry");
        }
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(0), .. })), "{:?}", m.router.dest);
        // (left alone again; 1.9 m on he still is, 2.1 m on he isn't)
        for _ in 0..frames_up_to(HELD) - 1 {
            frame_seeing(&mut m, &mut g, &everyone, &|_, _| false);
        }
        assert_eq!(m.goals.hunt.name(), Some("BOT_ROAM"));
        everyone[1].at.x += 1.9;
        assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &|_, _| false), Out::Roams, "1.9 m");
        everyone[1].at.x += 0.2;
        assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &|_, _| false), Out::Hunts, "2.1 m: at once");
        assert!(m.goals.hunt.struck.is_empty());
    }

    /// #951: as a held bot sets off, to the point that sees him or, with none, away from him, #933's count of its hold (play_routes.rs `walk_held`) is cut
    /// back: one that gets nowhere on the new way is put on OFF_THE_WALL s after it set off, not HELD_OUT after it came to the wall, 1 s after that here.
    #[test]
    fn a_held_bots_new_way_has_time_to_start() {
        for wall in [15.0, 1000.0] {
            let mut g = line();
            let mut m = a_bot();
            let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
            // (past the wall he is in sight; its body stays where it is, its legs going)
            let clear = move |a: Vec3, _: Vec3| a.x > wall;
            let (mut set_off, mut frames) = (None, 0);
            let put = loop {
                frame_seeing(&mut m, &mut g, &everyone, &clear);
                if set_off.is_none() && (view(&m).is_some() || !m.goals.hunt.struck.is_empty()) {
                    set_off = Some(m.sim_time);
                }
                m.last_velocity = Vec3::X * 3.0;
                if routes::walk_held(&mut m, Some(&g), DT) {
                    break m.sim_time;
                }
                frames += 1;
                assert!(frames < 200, "the wall at {wall}: never put");
            };
            let set_off = set_off.expect("it sets off first");
            assert!((put - set_off - OFF_THE_WALL).abs() < 2.0 * DT, "the wall at {wall}: set off at {set_off:.2}, put at {put:.2}");
        }
    }

    /// Walks `m` to the point that sees its target, entry by entry (`on_entry`): the frame it stops there (#939).
    fn walks_to_view(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], clear: &dyn Fn(Vec3, Vec3) -> bool) -> Out {
        for _ in 0..20 {
            on_entry(m);
            let out = frame_seeing(m, g, everyone, clear);
            if m.goals.hunt.unseen.view.is_none_or(|v| v.stood.is_some()) {
                return out;
            }
        }
        panic!("never there: {:?}", m.goals.hunt.unseen);
    }

    /// #939: at the point the bot stands turned to him with its gun up; he sighted, the fight runs over the hunt. With no fight in VIEW_STAND
    /// s he is left alone.
    #[test]
    fn at_the_point_it_stands_and_faces_him() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
        let clear = |a: Vec3, _: Vec3| a.x > 15.0;
        held(&mut m, &mut g, &everyone, &clear);
        assert_eq!(walks_to_view(&mut m, &mut g, &everyone, &clear), Out::Hunts);
        assert_eq!((view(&m), m.position.x), (Some(2), 20.0));
        let there = m.sim_time;
        while m.sim_time - there < VIEW_STAND - 1.5 * DT {
            m.face_yaw = None;
            assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &clear), Out::Hunts, "{:.2} s", m.sim_time - there);
            assert_eq!(m.router.asked, 1, "a stand");
            // (he is down -x of it, which is a yaw of 90 degrees)
            assert!((m.face_yaw.expect("turned") - std::f32::consts::FRAC_PI_2).abs() < 1e-3, "{:?}", m.face_yaw);
        }
        let mut frames = 0;
        while frame_seeing(&mut m, &mut g, &everyone, &clear) == Out::Hunts {
            frames += 1;
            assert!(frames < 4, "left alone after {VIEW_STAND} s");
        }
        assert_eq!(m.goals.hunt.name(), Some("BOT_ROAM"));
        assert_eq!(m.goals.hunt.struck.iter().map(|s| s.who).collect::<Vec<_>>(), vec![Who::Npc(2, 0)]);
    }

    /// The bot standing at point 2 of `line`, past a wall at x 15, that sees its target 14 m off (#939): it, the graph, the frame's characters.
    fn at_view() -> (Player, Graph, [follow::Lead; 2]) {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
        held(&mut m, &mut g, &everyone, &past_the_wall);
        walks_to_view(&mut m, &mut g, &everyone, &past_the_wall);
        assert_eq!((view(&m), m.goals.hunt.unseen.view.and_then(|v| v.stood)), (Some(2), Some(Stand::default())), "its first frame there");
        (m, g, everyone)
    }

    /// The lines of `at_view`: clear from past its wall alone.
    fn past_the_wall(a: Vec3, _: Vec3) -> bool {
        a.x > 15.0
    }

    /// #951, the product owner's call: at the point the bot stands on as long as its scan sees him and has yet to identify him, here 10 s, wherever
    /// he goes meanwhile. Out of its sight, or identified with no fight (its shot not clear), he has what is left of VIEW_STAND after the time
    /// it stood there before it first saw him.
    #[test]
    fn it_stands_there_till_the_target_it_sees_is_identified() {
        for identified in [false, true] {
            let (mut m, mut g, mut everyone) = at_view();
            let who = everyone[1].who;
            let first = frames_up_to(1.0);
            for _ in 0..first {
                assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &past_the_wall), Out::Hunts, "not sighted yet");
            }
            m.sensor.remember(who, everyone[1].hips);
            assert!(m.sensor.identifying(who), "seen now and not identified");
            for k in 0..frames_up_to(10.0) {
                // (from 5 s on 6 m away from where the point was taken for)
                everyone[1].at.z = if k < frames_up_to(5.0) { 0.0 } else { 6.0 };
                assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &past_the_wall), Out::Hunts, "frame {k} in its sight");
                assert_eq!((view(&m), m.router.asked), (Some(2), 1), "frame {k}: a stand");
            }
            everyone[1].at.z = 0.0;
            m.sensor.set_seen(who, if identified { 0.0 } else { DT }, identified);
            let mut frames = 1;
            while frame_seeing(&mut m, &mut g, &everyone, &past_the_wall) == Out::Hunts {
                frames += 1;
                assert!(frames < 200, "given up in the end (identified {identified})");
            }
            assert!((frames + first).abs_diff(frames_up_to(VIEW_STAND)) <= 1, "identified {identified}: {first} frames before, {frames} after");
            assert_eq!(m.goals.hunt.struck.iter().map(|s| s.who).collect::<Vec<_>>(), vec![who], "left alone");
        }
    }

    /// #951: no stand lasts for good. One whose scan sees him all the time and never identifies him, or loses him for a frame in every second, ends
    /// after VIEW_LONGEST s; one that sees him half the time after VIEW_STAND s without. The time of the look-arounds in it counts: one that looks
    /// round two frames of three, at each footstep it hears, lasts no longer by the clock.
    #[test]
    fn no_stand_lasts_for_good() {
        // (the frames in a row he is in sight, and out of it; those of a look-around before each frame of its own; how long it stands, s)
        for (seen, unseen, turns, lasts) in [(1, 0, 0, VIEW_LONGEST), (14, 1, 0, VIEW_LONGEST), (5, 5, 0, 2.0 * VIEW_STAND), (1, 0, 2, VIEW_LONGEST), (0, 1, 2, VIEW_STAND)] {
            let (mut m, mut g, everyone) = at_view();
            let who = everyone[1].who;
            m.sensor.remember(who, everyone[1].hips);
            let what = format!("{seen} frames in sight, {unseen} out of it, {turns} of a look-around");
            let (mut own, mut frames) = (0, 0);
            loop {
                m.sensor.set_seen(who, if own % (seen + unseen) < seen { 0.0 } else { DT }, false);
                looks(&mut m, turns);
                own += 1;
                frames += turns + 1;
                if frame_seeing(&mut m, &mut g, &everyone, &past_the_wall) != Out::Hunts {
                    break;
                }
                assert!(frames < 1000, "{what}");
            }
            assert!((frames as f32 * DT - lasts).abs() < 6.0 * DT, "{what}: {:.2} s", frames as f32 * DT);
            assert_eq!(m.goals.hunt.struck.len(), 1, "{what}");
        }
    }

    /// #939: he moves over 2 m while the bot is on its way to the point that saw him where he was, in its sight by now or not, or stands at it with
    /// him out of its sight: after him again, by a route to his own point as before.
    #[test]
    fn a_target_that_moves_on_is_hunted_as_before() {
        for (stands, sees) in [(false, false), (false, true), (true, false)] {
            let mut g = line();
            let mut m = a_bot();
            let mut everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
            held(&mut m, &mut g, &everyone, &past_the_wall);
            if stands {
                walks_to_view(&mut m, &mut g, &everyone, &past_the_wall);
            }
            if sees {
                m.sensor.remember(everyone[1].who, everyone[1].hips);
            }
            everyone[1].at.z += 1.9;
            assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &past_the_wall), Out::Hunts);
            assert_eq!(view(&m), Some(2), "1.9 m: on with it (stands {stands}, sees him {sees})");
            everyone[1] = at_place(2, Vec3::new(6.0, 0.0, 2.1), 4);
            assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &past_the_wall), Out::Hunts);
            assert_eq!(view(&m), None, "2.1 m (stands {stands}, sees him {sees})");
            assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(4), .. })), "to his point now (stands {stands}, sees him {sees}): {:?}", m.router.dest);
            assert!(m.goals.hunt.struck.is_empty(), "not left alone");
        }
    }

    /// #939: a target within 2 m across but a storey under the bot (mp6's deck) leaves no route, and the bot went on straight at him, round and
    /// round over him, here 1.8 to 0.2 m from him across: no nearer to him, as the height is most of the way. It goes to a point that sees him: past
    /// the floor between them, or, with a hole there, where he isn't too steeply under it for its view.
    #[test]
    fn a_target_a_storey_under_it_is_gone_round_to() {
        for (blocked, fov, sees) in [(true, 90.0, 1), (false, 60.0, 1), (false, 90.0, 0)] {
            let mut g = line();
            let mut m = a_bot();
            m.sensor.fov = fov;
            let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(1.5, -9.6, 0.0), 0)];
            let clear = |a: Vec3, _: Vec3| !blocked || a.x > 5.0;
            // (5 frames far, 5 near, the hunt's first frame far)
            let first = frames_up_to(HUNT_DELAY) - 1;
            for k in 0..first + frames_up_to(HELD) {
                assert!(view(&m).is_none() && m.router.walker.is_none(), "frame {k}: straight at him, no route");
                m.position.x = 1.5 + if (k + 10 - first % 10) % 10 < 5 { -1.8 } else { 0.2 };
                frame_seeing(&mut m, &mut g, &everyone, &clear);
            }
            assert_eq!(view(&m), Some(sees), "blocked {blocked}, a view of {fov} degrees: {:?}", m.goals.hunt.unseen);
        }
    }

    /// #939: one left alone stays so when a goal sets the hunt aside, whether its update starts afresh after it or a look-around does
    /// (`afresh`), and through a look-around of its own.
    #[test]
    fn one_left_alone_stays_so_over_other_goals() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
        assert_eq!(held(&mut m, &mut g, &everyone, &|_, _| false), Out::Roams);
        let struck = m.goals.hunt.struck.clone();
        assert_eq!(struck.len(), 1);
        looks(&mut m, 3);
        frame_seeing(&mut m, &mut g, &everyone, &|_, _| false);
        assert_eq!((m.goals.hunt.name(), &m.goals.hunt.struck), (Some("BOT_ROAM"), &struck), "through a look-around");
        // (a frame of another goal, then the update)
        next_frame(&mut m, "test");
        for _ in 0..frames_up_to(HUNT_DELAY) - 1 {
            assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &|_, _| false), Out::Base, "its delay again");
        }
        assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &|_, _| false), Out::Roams, "he is still left alone");
        assert_eq!(m.goals.hunt.struck, struck);
        // (a frame of another goal, then a look-around)
        next_frame(&mut m, "test");
        looks(&mut m, frames_up_to(HUNT_DELAY));
        assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &|_, _| false), Out::Roams, "and after a look-around");
        assert_eq!(m.goals.hunt.struck, struck);
    }

    /// `everyone` as the sense step's sight list has them (what `hit_by` reads of it: who, and alive).
    fn in_sight(everyone: &[follow::Lead]) -> Vec<Seen> {
        everyone.iter().map(|l| Seen { who: l.who, team: l.team, hips: l.hips, head: l.head, feet: l.at, parts: default(), solid: true, quick: false, raising: false, target: l.alive, alive: l.alive,
                                       visibility: 1.0, stealth: 0.5 }).collect()
    }

    /// One frame of the bot's as `frame_seeing`'s, its lines `past_the_wall`'s, in which `by` hurt it, its target `target` (none: the pick can't have
    /// them): the sense step's `next_frame` and `hit_by`, then the calm step's update.
    fn hurt(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], by: &[Who], target: Option<Who>) -> Out {
        hurt_seeing(m, g, everyone, by, target, &past_the_wall)
    }

    /// `hurt`, the level's lines as `clear` has them.
    fn hurt_seeing(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], by: &[Who], target: Option<Who>, clear: &dyn Fn(Vec3, Vec3) -> bool) -> Out {
        m.sim_time += DT;
        next_frame(m, "test");
        hit_by(m, by, target, &in_sight(everyone), "test");
        update_by(m, g, everyone, "test", DT, Eyes { clear, floor: &flat })
    }

    /// #951, the product owner's call: whoever hurts the bot and can't be its target, behind a wall say, is the one it goes after, at once: in its first
    /// frame of calm, past a nearer enemy, off the way to another; and it's under no noise nor friend's call meanwhile (`outrank`). The first of two
    /// who hurt it stays the one.
    #[test]
    fn whoever_hurts_it_is_gone_after_at_once() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true), someone(&g, 3, 1, true)];
        let (far, near) = (everyone[1].who, everyone[2].who);
        let after = |m: &Player| match m.router.dest {
            Some(Dest::Character { point, .. }) => point,
            _ => None,
        };
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[], None), Out::Base, "its delay");
        assert_eq!(outrank(&m), 0.0);
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[far], None), Out::Hunts, "no 3 s of calm first");
        assert_eq!((m.goals.hunt.watch().map(|w| w.0), after(&m), outrank(&m)), (Some(far), Some(3), AFTER_RANK));
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[near], None), Out::Hunts);
        assert_eq!((m.goals.hunt.watch().map(|w| w.0), after(&m)), (Some(far), Some(3)), "the first of the two");
        // (on its way to the nearer one, hurt by the other)
        let mut m = a_bot();
        while hurt(&mut m, &mut g, &everyone, &[], None) == Out::Base {}
        assert_eq!((m.goals.hunt.watch().map(|w| w.0), after(&m)), (Some(near), Some(1)), "the nearest first");
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[far], None), Out::Hunts);
        assert_eq!((m.goals.hunt.watch().map(|w| w.0), after(&m)), (Some(far), Some(3)), "off that way");
    }

    /// #951: the hunt is done with whoever hurt the bot when he's its target (the fight has him), dead, out of the world, or 15 s after his last
    /// hit, and a goal over it doesn't make it forget him: it is after him at once when that is over. One no way leads to is let go.
    #[test]
    fn whoever_hurt_it_is_hunted_till_the_fight_has_him() {
        let mut g = line();
        let everyone = [follow::Lead::of(&a_bot()), someone(&g, 2, 3, true)];
        let who = everyone[1].who;
        let start = |g: &mut Graph| {
            let mut m = a_bot();
            assert_eq!(hurt(&mut m, g, &everyone, &[who], None), Out::Hunts);
            m
        };
        let mut m = start(&mut g);
        hit_by(&mut m, &[who], Some(who), &in_sight(&everyone), "test");
        assert_eq!(outrank(&m), 0.0, "its target: the fight's");
        let mut m = start(&mut g);
        let dead = [everyone[0].clone(), someone(&g, 2, 3, false)];
        hit_by(&mut m, &[], None, &in_sight(&dead), "test");
        assert_eq!(outrank(&m), 0.0, "dead");
        let mut m = start(&mut g);
        hit_by(&mut m, &[], None, &in_sight(&everyone[..1]), "test");
        assert_eq!(outrank(&m), 0.0, "out of the world");
        // (hurt again 10 s after the first)
        let mut m = start(&mut g);
        m.sim_time += 10.0;
        hit_by(&mut m, &[who], None, &in_sight(&everyone), "test");
        m.sim_time += brain::FORGET - 0.1;
        hit_by(&mut m, &[], None, &in_sight(&everyone), "test");
        assert_eq!(outrank(&m), AFTER_RANK, "14.9 s after his last");
        m.sim_time += 0.2;
        hit_by(&mut m, &[], None, &in_sight(&everyone), "test");
        assert_eq!(outrank(&m), 0.0, "15.1 s after it");
        // (a frame of another goal: the hunt set aside, and on after him without its 3 s)
        let mut m = start(&mut g);
        next_frame(&mut m, "test");
        assert_eq!(m.goals.hunt.name(), None);
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[], None), Out::Hunts, "at once again");
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(who));
        // (on the point off by itself)
        let everyone = [everyone[0].clone(), someone(&g, 2, 5, true)];
        let mut m = a_bot();
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[who], None), Out::Base, "no way to him");
        assert_eq!(outrank(&m), 0.0);
    }

    /// #951: a hit ends the 15 s the hunt leaves a target alone (#939), his alone; and it ends the stand at a point that saw him, from where the
    /// fight can't have him, a walk to such a point not.
    #[test]
    fn a_hit_lifts_him_and_ends_a_stand() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
        let who = everyone[1].who;
        assert_eq!(held(&mut m, &mut g, &everyone, &|_, _| false), Out::Roams);
        let (one, other) = (m.goals.hunt.struck[0], someone(&g, 9, 4, true));
        m.goals.hunt.struck.push(Struck { who: other.who, at: other.at, ..one });
        let three = [everyone[0].clone(), everyone[1].clone(), other.clone()];
        assert_eq!(hurt(&mut m, &mut g, &three, &[who], None), Out::Hunts, "after him again");
        assert_eq!(m.goals.hunt.struck.iter().map(|s| s.who).collect::<Vec<_>>(), vec![other.who]);
        // (hurt on the way to the point, then on it)
        let mut m = a_bot();
        held(&mut m, &mut g, &everyone, &past_the_wall);
        assert_eq!(view(&m), Some(2));
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[who], None), Out::Hunts);
        assert_eq!(view(&m), Some(2), "on to the point");
        let (mut m, mut g, everyone) = at_view();
        for older in [None, Some(After { who, until: m.sim_time + 10.0, fresh: false, looked: false })] {
            m.goals.hunt.after = older;
            assert_eq!(hurt(&mut m, &mut g, &everyone, &[], None), Out::Hunts);
            assert_eq!(view(&m), Some(2), "it stands there, after him for an older hit or not");
        }
        assert_eq!(hurt(&mut m, &mut g, &everyone, &[who], None), Out::Hunts);
        assert_eq!(view(&m), None, "off after him");
        assert!(matches!(m.router.dest, Some(Dest::Character { .. })), "{:?}", m.router.dest);
    }

    /// #951: a hit has the bot look for a point that sees him once. That look having come to nothing, with no such point or no fight from the one it
    /// took, another hit from where he is tells it nothing new: he stays left alone, and the stand at the point goes on till its own end (each hit
    /// ended the 15 s before, and sent it back to the wall it had just come from). Once he is over 2 m from there, or its target, a hit lifts him.
    #[test]
    fn his_next_hit_after_the_look_failed_changes_nothing() {
        let blind = |_: Vec3, _: Vec3| false;
        let mut g = line();
        let everyone = [follow::Lead::of(&a_bot()), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
        let who = everyone[1].who;
        // (left alone after a hit, by no point that sees him and by the end of the stand at one, in which he hurt it again)
        let leaves = |g: &mut Graph, clear: &dyn Fn(Vec3, Vec3) -> bool| {
            let mut m = a_bot();
            assert_eq!(hurt_seeing(&mut m, g, &everyone, &[who], None, clear), Out::Hunts, "after him");
            for _ in 0..frames_up_to(HELD) - 1 {
                frame_seeing(&mut m, g, &everyone, clear);
            }
            if view(&m).is_some() {
                walks_to_view(&mut m, g, &everyone, clear);
                assert_eq!(hurt_seeing(&mut m, g, &everyone, &[who], None, clear), Out::Hunts);
                assert_eq!(view(&m), Some(2), "it stands there: that look came after his hit");
                for _ in 0..frames_up_to(VIEW_STAND) {
                    frame_seeing(&mut m, g, &everyone, clear);
                }
            }
            assert_eq!((m.goals.hunt.struck.len(), m.goals.hunt.name()), (1, Some("BOT_ROAM")), "left alone");
            m
        };
        for clear in [&blind as &dyn Fn(Vec3, Vec3) -> bool, &past_the_wall] {
            let mut m = leaves(&mut g, clear);
            for x in [0.0, 1.9] {
                let mut there = everyone;
                there[1].at.x += x;
                assert_eq!(hurt_seeing(&mut m, &mut g, &there, &[who], None, clear), Out::Roams, "a hit {x} m from there");
                assert_eq!((m.goals.hunt.struck.len(), outrank(&m)), (1, 0.0));
            }
            let mut there = everyone;
            there[1].at.x += 2.1;
            hit_by(&mut m, &[who], None, &in_sight(&there), "test");
            assert_eq!((m.goals.hunt.struck.len(), outrank(&m)), (0, AFTER_RANK), "a hit 2.1 m from there");
            let mut m = leaves(&mut g, clear);
            hit_by(&mut m, &[who], Some(who), &in_sight(&everyone), "test");
            assert_eq!((m.goals.hunt.struck.len(), outrank(&m)), (0, 0.0), "its target: the fight's");
        }
    }

    /// #939: a look-around on the way to the point (its end resets the route) and the way goes on to the same point. One lost short of it with no
    /// look-around (the stuck rule ends the route) is planned again from where the bot is, once (#951); lost again, he is left alone, so that a way the
    /// bot can't walk isn't tried again and again.
    #[test]
    fn the_way_to_the_point_goes_on_after_a_look_around_and_ends_when_lost() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
        let clear = |a: Vec3, _: Vec3| a.x > 15.0;
        held(&mut m, &mut g, &everyone, &clear);
        looks(&mut m, 3);
        routes::stop(&mut m, &mut g);
        assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &clear), Out::Hunts);
        for lost in [false, true] {
            assert!(m.router.walking() && matches!(m.router.dest, Some(Dest::Point(2))) && view(&m) == Some(2), "on to it: {:?}", m.router.dest);
            m.router.walker.as_mut().unwrap().done = true;
            assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &clear), if lost { Out::Roams } else { Out::Hunts }, "lost before: {lost}");
        }
        assert_eq!((view(&m), m.goals.hunt.struck.len()), (None, 1));
    }

    /// #951: whom the hunt knows of already, so that a noise about them is passed over (play_alarm.rs `pass_over`): nobody in its delay, the one it is after
    /// from then on, through a look-around too, and whom it leaves alone as long as it does, whatever it does meanwhile. A goal over the hunt sets the
    /// one it was after aside with it.
    #[test]
    fn it_knows_of_whom_it_is_after_and_whom_it_leaves_alone() {
        let blind = |_: Vec3, _: Vec3| false;
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(8.0, 0.0, 0.0), 0)];
        let him = vec![everyone[1].who];
        // (whom it knows of as the brain asks: after the sense step's `next_frame`, before the frame's own goal, which a `run` frame's is the hunt's)
        let ask = |m: &mut Player, g: &mut Graph, run: bool| {
            m.sim_time += DT;
            next_frame(m, "test");
            let who = known(m, &everyone);
            if run {
                update_by(m, g, &everyone, "test", DT, Eyes { clear: &blind, floor: &flat });
            }
            who
        };
        let delay = frames_up_to(HUNT_DELAY);
        for k in 0..delay {
            assert_eq!(ask(&mut m, &mut g, true), vec![], "the delay, frame {k}");
        }
        assert_eq!(ask(&mut m, &mut g, true), him, "it is after him");
        looks(&mut m, 3);
        assert_eq!(ask(&mut m, &mut g, false), him, "after a look-around");
        assert_eq!(ask(&mut m, &mut g, false), vec![], "a goal over the hunt had the last frame");
        // (after him again, and with no point that sees him he is left alone)
        for _ in 0..delay + frames_up_to(HELD) {
            ask(&mut m, &mut g, true);
        }
        assert_eq!((m.goals.hunt.struck.len(), m.goals.hunt.now), (1, Now::Roam(4)), "left alone");
        assert_eq!(ask(&mut m, &mut g, false), him, "it roams");
        assert_eq!(ask(&mut m, &mut g, false), him, "a goal over the roam");
    }

    /// #951: a bot that was held on the straight way to him from where it stands (#933, play_routes.rs `walk_held`) knows of him in the hunt's delay too,
    /// and in the hunt's first frame looks for a point that sees him, where another runs at the wall for HELD s. Not once he is over 2 m from where that
    /// way went, nor with his own world point another than the bot's.
    #[test]
    fn held_on_the_way_to_him_before_it_looks_at_once() {
        // (the wall is at x 5: from point 1, at x 10, and beyond he is in sight)
        let clear = |a: Vec3, _: Vec3| a.x > 5.0;
        // (where he is along x, the bot at 0.5; his own point; where the way it was held on went, or none; whether it is that way: the last ends within
        // 2 m of the bot too)
        for (x, own, aim, held) in [(6.0, 0, None, false), (6.0, 0, Some(6.0), true), (6.0, 0, Some(4.1), true), (6.0, 0, Some(3.9), false),
                                    (6.0, 1, Some(6.0), false), (4.3, 0, Some(2.4), true)] {
            let mut g = line();
            let mut m = a_bot();
            let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(x, 0.0, 0.0), own)];
            if let Some(aim) = aim {
                routes::mark_no_way(&mut m, Vec3::new(aim, 0.0, 0.0));
            }
            let whom = if held { vec![everyone[1].who] } else { vec![] };
            for k in 0..frames_up_to(HUNT_DELAY) {
                next_frame(&mut m, "test");
                assert_eq!(known(&m, &everyone), whom, "at {x}, own point {own}, held on the way to {aim:?}: the delay, frame {k}");
                update_by(&mut m, &mut g, &everyone, "test", DT, Eyes { clear: &clear, floor: &flat });
            }
            assert_eq!(view(&m), held.then_some(1), "at {x}, own point {own}, held on the way to {aim:?}: the hunt's first frame");
        }
    }

    /// #951: only the bot's own running counts toward HELD. A look-around neither adds its time, so that one that turned to a noise as it ran freely
    /// gets going again and runs on, nor starts the count again, so that one held at a wall comes to its look however often it turns.
    #[test]
    fn a_look_arounds_time_isnt_counted_as_held() {
        let blind = |_: Vec3, _: Vec3| false;
        // (m a frame it gets nearer to him; the frames of a look-around after every so many of its own; whether it looks for a point)
        for (its, turns, own, looks_for) in [(0.0, frames_up_to(HELD), 1000, true), (0.1, frames_up_to(HELD), 1000, false), (0.0, 5, 3, true)] {
            let mut g = line();
            let mut m = a_bot();
            let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(8.0, 0.0, 0.0), 0)];
            for _ in 0..frames_up_to(HUNT_DELAY) - 1 {
                frame_seeing(&mut m, &mut g, &everyone, &blind);
            }
            looks(&mut m, 20);
            frame_seeing(&mut m, &mut g, &everyone, &blind);
            assert!(m.goals.hunt.struck.is_empty() && m.goals.hunt.unseen.held < 1.5 * DT, "the first frame held, whatever came before it");
            // (its own frames since the count's first, that one among them)
            let mut ran = 1;
            looks(&mut m, turns);
            while m.goals.hunt.struck.is_empty() && ran < 2 * frames_up_to(HELD) {
                m.position.x += its;
                frame_seeing(&mut m, &mut g, &everyone, &blind);
                ran += 1;
                if ran % own == 0 && m.goals.hunt.struck.is_empty() {
                    looks(&mut m, turns);
                }
            }
            assert_eq!(m.goals.hunt.struck.len(), usize::from(looks_for), "{its} m a frame, {turns} frames of a turn");
            if looks_for {
                assert_eq!(ran, frames_up_to(HELD), "after HELD s of its own running, {turns} frames of a turn");
            }
        }
    }

    /// #951: a look that has begun goes on to its end, though the stuck rule ends the route in the midst of it (at 15 fps half a second after its
    /// start) and the next route, to a target whose own point is another by then, starts with a leg to a point.
    #[test]
    fn a_look_that_has_begun_goes_on_over_a_new_route() {
        // (more points than three frames test, half a metre apart)
        let n = 3 * VIEW_TESTS as u32 + 5;
        let mut g = Graph::new(&(0..n).map(|i| {
            let links: Vec<u32> = [i, i + 2].into_iter().filter(|&k| k >= 1 && k <= n).collect();
            point(i + 1, i as f32 * 0.5, 0.0, &links, false)
        }).collect::<Vec<_>>());
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(8.0, 0.0, 0.0), 0)];
        let blind = |_: Vec3, _: Vec3| false;
        held(&mut m, &mut g, &everyone, &blind);
        let tested = |m: &Player| m.goals.hunt.unseen.search.as_ref().map(|s| s.tested);
        assert_eq!(tested(&m), Some(VIEW_TESTS), "its first frame");
        m.router.walker.as_mut().unwrap().done = true;
        everyone[1].point = Some(40);
        for k in 2..=3 {
            frame_seeing(&mut m, &mut g, &everyone, &blind);
            assert!(m.router.walker.as_ref().is_some_and(|w| w.current().is_some()), "frame {k}: on a leg to a point: {:?}", m.router.dest);
            assert_eq!(tested(&m), Some(k * VIEW_TESTS), "frame {k}");
        }
        assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &blind), Out::Base, "the last five, and none sees him: left alone (no start point to roam to)");
        assert_eq!(m.goals.hunt.struck.len(), 1);
    }

    /// #951: the walk's test of a point run past (FUN_00025870, asked at the 0.6 m it closes to while the lines aren't clear from where the bot is)
    /// counts one behind the bot as reached at any distance. Such a bot isn't there: its way is planned again, and it walks on. One it did run past
    /// is reached.
    #[test]
    fn a_point_behind_the_bot_isnt_reached() {
        // (from and to where it runs in the frame, along x; point 2 is at 20: whether it is there)
        for (from, to, there) in [(13.0, 12.0, false), (19.0, 20.9, true)] {
            let mut g = line();
            let mut m = a_bot();
            let everyone = [follow::Lead::of(&m), at_place(2, Vec3::new(6.0, 0.0, 0.0), 0)];
            held(&mut m, &mut g, &everyone, &past_the_wall);
            // (on to the route's last leg)
            while m.router.walker.as_ref().is_some_and(|w| w.index as usize + 1 < w.entries.len()) {
                on_entry(&mut m);
                frame_seeing(&mut m, &mut g, &everyone, &past_the_wall);
            }
            assert_eq!(m.router.walker.as_ref().and_then(|w| w.current()), Some(2));
            // (he is hidden from it now, so it closes to 0.6 m)
            let blind = |_: Vec3, _: Vec3| false;
            m.router.last = Some(Vec3::new(from, 0.0, 0.0));
            m.position.x = to;
            assert_eq!(frame_seeing(&mut m, &mut g, &everyone, &blind), Out::Hunts);
            let stands = m.goals.hunt.unseen.view.map(|v| v.stood.is_some());
            assert_eq!((view(&m), stands), (Some(2), Some(there)), "from {from} to {to}");
            assert_eq!(m.router.walking(), !there, "from {from} to {to}: on its way still");
            assert_eq!(m.router.asked, if there { 1 } else { RUN });
        }
        // (the geometry: before it, past it, beside the run and with no run at all)
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        for (from, to, p, near) in [(at(0.0, 0.0), at(2.0, 0.0), at(5.0, 0.0), 3.0), (at(0.0, 0.0), at(2.0, 0.0), at(-4.0, 0.0), 4.0),
                                    (at(0.0, 0.0), at(2.0, 0.0), at(1.0, 0.5), 0.5), (at(1.0, 0.0), at(1.0, 0.0), at(1.0, 2.0), 2.0)] {
            assert!((came_within(from, to, p) - near).abs() < 1e-6, "{from} to {to}, {p}: {}", came_within(from, to, p));
        }
    }

    /// #939: the look's cost is bounded: VIEW_TESTS points a frame at most, over as many frames as it takes, and it tests each once.
    #[test]
    fn the_look_for_a_point_is_spread_over_frames() {
        let n = 3 * VIEW_TESTS as u32 + 5;
        let points: Vec<WorldPoint> = (0..n).map(|i| {
            let links: Vec<u32> = [i, i + 2].into_iter().filter(|&k| k >= 1 && k <= n).collect();
            point(i + 1, i as f32 * 0.5, 0.0, &links, false)
        }).collect();
        let g = Graph::new(&points);
        let m = a_bot();
        let l = at_place(2, Vec3::new(6.0, 0.0, 0.0), 0);
        let mut look = Search::start(&m, &g);
        assert_eq!(look.points.len(), n as usize, "all within {VIEW_WITHIN} m");
        let b = BUILD;
        for k in 1..=4 {
            let asked = std::cell::Cell::new(0);
            let floor = |_: Vec3| {
                asked.set(asked.get() + 1);
                GROUND
            };
            let found = look.frame(&m, &g, &b, &l, Eyes { clear: &|_, _| false, floor: &floor });
            assert_eq!((found, asked.get()), if k < 4 { (Found::NotYet, VIEW_TESTS) } else { (Found::Nothing, 5) }, "frame {k}");
        }
    }

    /// Puts `m` on its route's current entry, its own point that entry's: the walk the frames would make (no physics here).
    fn on_entry(m: &mut Player) {
        let Some(e) = m.router.walker.as_ref().and_then(|w| usize::try_from(w.index).ok().and_then(|i| w.entries.get(i)).copied()) else { return };
        m.position = e.at;
        m.router.own.point = e.point.or(m.router.own.point);
    }

    /// Decision 3: at its route's end the hunt plans again to where its target is now (PURSUE's start again, 0x2c630); a
    /// re-plan refused (its target gone where no link goes) ends the hunt, and with the pick refused too the bot roams.
    #[test]
    fn the_hunt_plans_again_at_its_routes_end() {
        let mut g = line();
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), someone(&g, 2, 2, true)];
        for _ in 0..frames_up_to(HUNT_DELAY) {
            frame(&mut m, &mut g, &everyone);
        }
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(2), .. })), "after point 2: {:?}", m.router.dest);
        // (the target gone on to point 3: the route walked to point 2, then planned again to point 3)
        everyone[1] = someone(&g, 2, 3, true);
        let mut again = false;
        for _ in 0..20 {
            on_entry(&mut m);
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts);
            if matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })) {
                again = true;
                break;
            }
        }
        assert!(again, "planned again to point 3: {:?}", m.router.dest);
        // (gone on to point 5, which nothing links to: at the route's end the re-plan is refused, the pick too, so the roam)
        everyone[1] = someone(&g, 2, 5, true);
        let mut roams = false;
        for _ in 0..20 {
            on_entry(&mut m);
            if frame(&mut m, &mut g, &everyone) == Out::Roams {
                roams = true;
                break;
            }
        }
        assert!(roams, "the roam once the re-plan and the pick are refused");
        assert!(matches!(m.router.dest, Some(Dest::Point(0 | 4))), "to a start point: {:?}", m.router.dest);
        assert_eq!(m.goals.hunt.name(), Some("BOT_ROAM"));
    }
}
