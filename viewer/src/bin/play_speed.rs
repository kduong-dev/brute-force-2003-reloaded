//! How fast a squad member covers the ground in the run and the dash (#345).
//!
//! The game doesn't move a running character by its clip's root motion. FUN_0012c6c0 sets its
//! ground speed from the character type's `speeds` (crouch walk, walk, run, dash; `CharacterType::
//! speeds`) by the motion type, plays the run and dash clips at rate 1, and eases the velocity
//! toward the speed (4.5 a second, 7 slowing down). What multiplies the type's speed (char+0x720
//! and the callers' factors) depends on who drives the character:
//!
//!  - **A character with a human player** (FUN_00112800's test, repeated at 0x12cf6a-0x12cf8d in
//!    FUN_0012cd10, the ground step) calls FUN_0012c6c0 directly with char+0x720 = 1 (the movement
//!    reset FUN_0012b560 sets it at 0x12b61a, a player taking the character puts the brain's
//!    speed record back, FUN_00018150 at 0x181d3, and the brain's off update keeps it at 1.0,
//!    0x1a2a5): the type's speed as it stands.
//!    #264 take01 (Tex dashing east on e34, the game's clock): the velocity eases up to 8.45 m/s
//!    (type 8.5); take02 (Brutus) 8.7 (8.7); #129 take34 (a player's deathmatch Soldier, run 6.5
//!    dash 8.5): 6.49 and 8.44.
//!  - **Anyone else** goes through FUN_0012cb40, which multiplies char+0x720 by 0.8 (0x3a5014)
//!    for a type with h_e78efbb2 (type+0x1a8 bit 0: the four and the marines), and by 0.8 again
//!    while the byte char+0x800 is 0 (FUN_001195c0, 0x119b4e: moving backwards or sideways),
//!    around its call (0x12cbb4-0x12cc07). #33 take08 (Hawk's Move To, the game's clock): the
//!    dash levels at 6.84 m/s (type 8.5 x 0.8 = 6.8).
//!  - **The follow's boost**: the follow's update FUN_00020b10 sets the brain's speed record
//!    (brain+0x89c: flag +0x89d, value +0x8a0, timer +0x8a4) to 1.25 and active every update
//!    (0x20ece-0x20edb), and its chase state FUN_00022130 takes it back to 1.0 and off while the
//!    leader is within the follow's second distance (14 m in FOLLOW, 10 m in WINGMAN). The AI
//!    update FUN_0001afe0 hands the record to FUN_00048270 (at 0x1b3cd), which puts the value in
//!    char+0x720 while the pace level (the pace record at brain+0x1a8, +0: 1 stand, 2 walk, 3
//!    run, 4 dash) is above 2, a run or a dash alike, the value is at least 1, the record's timer
//!    has run out and the brain isn't crouched, else 1.0. So a member chasing a leader farther
//!    than that at a run or a dash moves at 0.8 x 1.25 = 1.0 x the type's speed for it, and
//!    inside it at 0.8 x: #242 take01 (Flint, Brutus and Hawk right after the release, the game's
//!    clock) 8.3-8.7 m/s on the first straight (types 8.6, 8.7, 8.5; the leader 48-50 m away);
//!    #33 take04 (the followers of Tex's dash) Brutus and Hawk hold 13.7-14.5 m behind him at 8-9
//!    m/s while farther and slow to 6.3-7.1 inside it. The follow goal's end puts the record back
//!    to 1.0 and off (FUN_00020a10, 0x20a5c and 0x20a62), but a mode change doesn't run it for the
//!    base goal, which is what the follow is in a squad's mode: FUN_00018040 pops the goals above
//!    it (FUN_00039f00 at 0x180cd, their ends run) and then destroys the base goal itself with no
//!    call to its end (FUN_00055b50 on the stack's deque, brain+0x41c, at 0x180d2-0x180d8), so the
//!    follow's 1.25 survives a mode change; a 105's mode 7 (FUN_000182c0) writes the mode only and
//!    touches no goal (#499). A Move To's 0.8 comes from a write of its own to the record,
//!    FUN_000464a0 (0x464b0: the value 1.0, 0x464ba: the flag off), which #499's review reads as
//!    MOVE_OUT's; it is the end slot of goal 77 in the goal table, so which goal a Move To runs it
//!    through isn't traced here.
//!
//! **What isn't here.** The pace level is the routes' (play_routes.rs `Router::cap`, `pace_ramp`):
//! it starts at a stand and steps a notch toward the move asked, up or down, each time its timer
//! runs out (FUN_00058670: every 0.17 s for a squad member in FOLLOW or WINGMAN, 1.0 s otherwise,
//! #344), the routes' stuck detours, the way round a friend, the follow's hold, the feelers and the
//! door step set it down with their timers; a member moves at the lower of it and the move it
//! asks, and the boost is keyed on the level (`record_boost`: 3 or 4). The feelers' hit at a dash
//! (FUN_00018c40, play_avoid.rs) takes the boost off for 1.5 s (the record's timer at brain+0x8a4,
//! `Avoid::boost_off`) and the next drops the level to a run for 1.5 s; a hard turn walks for 1 s
//! (FUN_0001ad50, play_routes.rs `hard_turn`). The follow's states set the record (#331,
//! play_follow.rs): state 5 (FUN_00022790) 1.0 / off (then FUN_0002fba0's value near an arrival,
//! at most 1.0, which only a walk takes: the slow-down on arrival, not done; the demo's walk is
//! the clip's); state 6 (FUN_000210c0) 1.5 / on, entered only with a route point, so in WINGMAN
//! (FUN_00020b10's row: FOLLOW never leaves the states 0-5), isn't run. The members of
//! #242 take01 spent their route on the game's clock: 12-35% of their moving time at the boosted
//! dash (8.4-8.9 m/s), 20-29% at the run without the boost (6.2-6.3 = 0.8 x 7.8 / 7.9), 19-27% in
//! between (the climbs back up the ramp, the dash without the boost, 6.8-7.0) and 26-36% under
//! 5.9 (walks after the turns, corners): a mean over the moving time of 6.1 (Flint), 6.6 (Brutus)
//! and 5.9 (Hawk) m/s. A mean of that kind (the ticket's "6.5-6.9" is of that order) says nothing
//! of the dash on a straight, which is 8.5. `Player::speed_boost` is where the feelers' timer
//! lands.
//!
//! The demo moves the squad by root motion (the clips are looked up by name, the root decides
//! the step), so the run and the dash take the game's speed by scaling the clip's root step: each
//! layer of the crossfade by `target / the clip's own root speed` (`scale`), the animation itself
//! untouched (rate 1, as the game's; one type's run apart, below). Only those two gaits, forward, and only the characters
//! a player controls (any type, #265) and the AI squad's four (`enemies::enemy` ones that nobody
//! controls keep the test hooks' drive, and the level characters their own walks): the walk,
//! the crouch walk, the back and side steps keep their clip's root (the game's walking speed
//! follows the stick; not done here). **A cutscene moves everyone by the clip's
//! root times char+0x720** (FUN_0012cb40's other branch: `cutscene_factor`, #499), not by the
//! type's speeds: 1.25 at a run or a dash for an AI squad member whose follow left its speed
//! record on, 1.0 for the character a player controls and for the types of their own. The ease
//! and the slide to a stop (4.5 and 7 a second) aren't added: the crossfade's 0.2 s ramp stands
//! for them, as before. Some types of their own walk and run on one clip (#935): run on, it goes
//! evenly rather than by its root's steps (`even_step`), and a change between the walk and the run
//! ramps like any other's, the clip fading in over itself (`another_pace`). A player's deathmatch
//! Hunter Lord, one of them, runs on his dash's clip instead, **Reloaded's own** (`dash_run`): played
//! 1.355 times as fast, so that its feet cover the run's 5 m/s, and going evenly in the run and in the dash.
//!
//! **The AI's side and back runs** (#363): an AI squad member's motion is FUN_001195c0's against
//! its own view (play_avoid.rs `pick`), which at a run or a dash steps sideways or backs off with
//! the running motions (MT_MOVE_LEFT / _RIGHT 26 / 30 forward, MT_BACKPEDAL 3 and MT_MOVE_*_BACK 27
//! / 31 backward: running states, FUN_00126a40, so the run's speed in FUN_0012c6c0). Their clips
//! (`f_side_run_*`, `b_side_run_*`, `back_run`) take the run's speed too, x AI_BACK_FACTOR more in the
//! backward case (char+0x800 = 0), so 0.64 x the type's run without the follow's boost. A player's
//! back run keeps its clip's root (the aimed strafe is Reloaded's own, #170), but for the Shadoon's as
//! he fires on the move: that is the game's own pick, FUN_001195c0's, and his back run and back side
//! steps go at the run's speed as the forward ones do (#952, play_arm_aim.rs `picked`), and at their
//! clips' root where he walks them (`side_paces`).
//!
//! Test hooks: `BF_SPEED_LOG=1` prints, every 0.25 s, each running or dashing character's target
//! (the type's speed, who drives it, the boost), the speed it covers and where it is;
//! `BF_ROOT_SPEED=1` moves the run and the dash by their clips' root, as before #345.

use std::collections::HashSet;

use bf_viewer::bf::character_type::CharacterType;

use super::*;

/// The squad types' factor for a character no human drives: FUN_0012cb40 (0x12cbca-0x12cbd6)
/// multiplies char+0x720 by the float at 0x3a5014 when the type has h_e78efbb2.
pub const AI_SQUAD_FACTOR: f32 = 0.8;

/// FUN_0012cb40's second factor for a character no human drives: x0.8 again (the same 0x3a5014,
/// 0x12cbdc-0x12cbf0) while the byte char+0x800 is 0, FUN_001195c0's backward case (play_avoid.rs
/// `pick`: backing off, straight or sideways). Its forward-case side steps keep char+0x800 = 1.
pub const AI_BACK_FACTOR: f32 = 0.8;

/// The follow's speed record while it chases the leader: 1.25 (0x3fa00000, stored at 0x20ed4 by
/// FUN_00020b10 every update), which FUN_00048270 puts in char+0x720 at any pace level above a
/// walk. 0.8 x 1.25 = 1.
pub const FOLLOW_BOOST: f32 = 1.25;

/// FUN_00048270 on the brain's speed record (`Player::speed_boost`) for a member at pace level
/// `level` (the pace record's +0: 1 stand, 2 walk, 3 run, 4 dash, which follows the move it asks
/// up and down, play_routes.rs `pace_ramp`), the record `record` as the follow's states leave it
/// (its value with the flag set, None with it clear: play_follow.rs `Follow::record`, FUN_00020b10
/// sets 1.25 each update and its chase state takes it back to 1.0 and off while the leader is
/// within d1, 14 m in FOLLOW and 10 in WINGMAN, 0x221b6; state 5 does too) and the record's timer
/// `timer` s left (brain+0x8a4, the feelers' `Avoid::boost_off`): the value at a run or a dash with
/// the timer run out, when it's 1 or more (0x4830c-0x4831f), and at a walk when it's 1 or less
/// (0x48324-0x48334: the arrival's slow-down, which the follow's state 5 asks and the demo doesn't
/// make, so no record of the demo's is under 1), else 1.0; a feeler hit at a dash with the factor
/// over 1 starts the timer at 1.5 s (FUN_00018c40, play_avoid.rs). #33 take04: Brutus and Hawk
/// dash after Tex's dash at 13.7-14.5 m, 8-9 m/s while farther than d1 and 6.3-7.1 m/s inside it
/// (0.8 x 8.7 = 6.96). (Not here: the crouch test, brain+0x3cc set gives 1.0, 0x482fa; the AI's run
/// stands the brain up, FUN_0004d970 at 0x4db45.)
pub fn record_boost(level: i32, record: Option<f32>, timer: f32) -> f32 {
    match record {
        Some(v) if level > 2 && timer <= 0.0 && v >= 1.0 => v,
        Some(v) if level == 2 && timer <= 0.0 && v <= 1.0 => v,
        _ => 1.0,
    }
}

/// What a cutscene's move is multiplied by: char+0x720, the speed factor FUN_00048270 leaves in the
/// character (`Player::speed_boost`, `record_boost`), taken on the clip's root step, x and z
/// alike (#499). FUN_0012cb40's scripted branch (world+0xc50 bit 4, 0x12cb4e; the branch's body
/// 0x12cc47-0x12cc94) moves a character with its brain on by `root x char+0x720` and calls neither
/// FUN_0012c6c0 nor reads the type's speeds or the squad's 0.8 (`speeds_of`). The AI update
/// FUN_0001afe0 runs FUN_00048270 in every brain mode (0x1b3cd), so a 105 walker in mode 7 has the
/// factor its speed record gives it: for a squad brain the follow's record, left as it was at the
/// 105 (the 105 changes the brain's mode, not its goal, so the follow isn't ended), 1.25 at a run
/// or a dash and 1.0 at a stand, a walk and within 3.2 m of the walk's last point; for a brain that
/// isn't a squad's (the ferals, the colonists) the record's enable byte is 0 and char+0x720 stays at
/// the movement reset's 1.0 (0x12b61a). The game's test is the squad-brain bit (brain+0x3c4 bit 8,
/// set by FUN_00016ff0 for a type with h_e78efbb2); the demo's stand-in is a type of its own
/// (`enemies::enemy`, play_script_walk.rs `speed_factor`), which is wrong for the confed marines of
/// e01, e05, m01_a and the tutorial (h_e78efbb2 true: squad brains in the game). The character a
/// player controls has the record off (FUN_00018150 at 0x181d3 when the player took it, and the
/// brain's off update keeps 1.0, 0x1a2a5), so 1.0.
///
/// m09_x_intro (take03's callbacks, Tex 5.771 s and Flint 8.624 s) and m09_a (the squad's runs at
/// 5.9, 5.4 and 6.1 m/s, Brutus's at 4.5: the clips' roots 4.81, 4.35, 5.03 and 4.55 times 1.25 for
/// the three the AI plays and 1.0 for the one the player does): viewer/docs/nav/script-walks.md.
/// 1.0 outside a cutscene (the type's speeds, `speeds_of`).
pub fn cutscene_factor(p: &Player) -> f32 {
    scripted_factor(script::in_cutscene(), p)
}

/// `cutscene_factor` for a given state of the world's cutscene bit (world+0xc50 bit 4,
/// `script::in_cutscene`), apart from the global bit so that a test can ask both.
fn scripted_factor(in_cutscene: bool, p: &Player) -> f32 {
    if in_cutscene && !p.controlled { p.speed_boost } else { 1.0 }
}

/// A locomotion clip's gait for the ground speed: the type's `speeds[2]` or `speeds[3]`
/// (FUN_0012c6c0: a running motion type, MT_RUN among them; MT_DASH), or a back run (`Back`:
/// MT_BACKPEDAL and the two back side runs, running states too, #363), which the AI's take to the
/// run's speed, and a player's only as the Shadoon's pick plays them (play_arm_aim.rs `picked`, #952).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Run,
    Dash,
    Back,
}

/// The ground speeds (m/s) a character's run and dash move it at now, and its back runs (None: by
/// their clip's root, a player's but for the Shadoon's that his pick plays, #952).
#[derive(Clone, Copy, Debug)]
pub struct Targets {
    pub run: f32,
    pub dash: f32,
    pub back: Option<f32>,
}

impl Targets {
    /// The speed of `kind`, None for a clip that keeps its own.
    pub fn of(&self, kind: Kind) -> Option<f32> {
        match kind {
            Kind::Run => Some(self.run),
            Kind::Dash => Some(self.dash),
            Kind::Back => self.back,
        }
    }
}

/// The ground speed (m/s) of `kind` for a character of type `t`: its `speeds` entry (a back run's
/// is the run's), x1 under a human player (FUN_0012c6c0 called directly), else x AI_SQUAD_FACTOR for
/// a type with h_e78efbb2 (`CharacterType::player_type`), x `boost` (the brain's speed record, at
/// least 1: FUN_00048270 takes it for a run or a dash only from 1.0 up; FOLLOW_BOOST in the
/// follow).
pub fn ground_speed(t: &CharacterType, kind: Kind, human: bool, boost: f32) -> f32 {
    let speed = match kind {
        Kind::Run | Kind::Back => t.speeds[2],
        Kind::Dash => t.speeds[3],
    };
    if human {
        return speed;
    }
    speed * if t.player_type { AI_SQUAD_FACTOR } else { 1.0 } * boost.max(1.0)
}

/// BF_ROOT_SPEED=1 (test hook): the run and the dash move by their clips' root, as before #345,
/// to put a run beside the game's speeds.
fn root_speed() -> bool {
    static ROOT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ROOT.get_or_init(|| std::env::var("BF_ROOT_SPEED").is_ok())
}

/// The run and dash speeds of `p` now, None for a character they don't move (a type of its own that
/// no player controls, whose gait the test hooks' drive and the level's brains set, play_enemies.rs: a
/// player's of any type is moved by its type, `moves_by_type`, #265; a cutscene, which moves
/// everyone by the clip's root times char+0x720, `cutscene_factor`; BF_ROOT_SPEED).
pub fn targets(p: &Player, game: &Game) -> Option<Targets> {
    if root_speed() {
        return None;
    }
    speeds_of(p, game)
}

/// Whether the run and the dash of a character take its type's speeds (`speeds_of`): not in a
/// cutscene (`cutscene_factor`), and not a type of its own (`enemy`) that no player controls
/// (`controlled`: its gait is the hooks' drive or its brain's, by its clips' root); the AI squad's
/// four and any character a player controls do (FUN_0012cd10's human branch reads no type, #265).
fn moves_by_type(enemy: bool, controlled: bool, in_cutscene: bool) -> bool {
    (!enemy || controlled) && !in_cutscene
}

/// `targets` without BF_ROOT_SPEED (for the log). An AI character in FUN_001195c0's backward case
/// (play_avoid.rs `View::backing`, char+0x800 = 0) takes AI_BACK_FACTOR off all of them, whatever
/// clip it plays (FUN_0012cb40 multiplies char+0x720 itself); its back runs go at its run's.
///
/// None for a character of a type of its own (`enemies::enemy`: the test map's NPCs and squad
/// members of another type, the level's characters) that no player controls: its gait is the
/// test hook's drive or its brain's, by its clips' root (play_enemies.rs). A character a player
/// controls takes its type's speeds whatever the type, as the game moves it (FUN_0012cd10's
/// human branch calls FUN_0012c6c0 with the type's `speeds`, and nothing in it reads which type
/// it is: the tutorial's marines run at 7.8 and dash at 8.5 once the d-pad hands one over,
/// #265; a test map's own type in a squad slot (#302) ran by its clips' root before).
fn speeds_of(p: &Player, game: &Game) -> Option<Targets> {
    if !moves_by_type(enemies::enemy(p), p.controlled, script::in_cutscene()) {
        return None;
    }
    let t = game.character_type(p.kind)?;
    // (a human's character is moved by FUN_0012c6c0 from the stick only while its player's controller record
    // has +0x14 bit 1 set, FUN_0012cd10's test; a script that holds the character clears it: the script's
    // start binds every character it names, FUN_00174cd0 sets char+0x834 bit 0 and FUN_00129530 clears the
    // bit at 0x129557, as a 119's hold does (FUN_00129470). FUN_0012cd10 then takes the character through
    // FUN_0012cb40 like any other: x0.8 for a squad type and char+0x720, which a controlled character
    // keeps at 1.0 (`Player::held`). #499, read from the code, unfilmed: it shows only outside scripted
    // play, m09_x_level_over's four walks, since a cutscene returns above)
    let human = p.controlled && !p.held;
    let back = if !human && p.router.avoid.view.is_some_and(|v| v.turned && v.backing) { AI_BACK_FACTOR } else { 1.0 };
    let run = ground_speed(t, Kind::Run, human, p.speed_boost) * back;
    Some(Targets { run, dash: ground_speed(t, Kind::Dash, human, p.speed_boost) * back, back: (!human || arm_aim::picked(p)).then_some(run) })
}

/// The gait of the clip `p.gait` plays: Run for a run and an AI's forward side run, Dash for a
/// sprint (the demo's name for the game's dash), Back for a back run and a back side run, None for
/// the rest (the walks keep their clip's root; an aimed side step goes by its clip's kind, `scale`, and
/// the Shadoon's by play_arm_aim.rs `aimed_side`, #952).
pub fn gait_kind(gait: Gait) -> Option<Kind> {
    match gait {
        Gait::Run | Gait::SideRun { back: false, .. } => Some(Kind::Run),
        Gait::Sprint => Some(Kind::Dash),
        Gait::RunBack | Gait::SideRun { back: true, .. } => Some(Kind::Back),
        _ => None,
    }
}

/// A run, dash or back run clip of a character's sets (`clip_speeds`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GaitClip {
    /// the gait it's played for, whose speed it goes at whatever plays it; None for a clip that gaits
    /// of two speeds play (a walk or a dash besides the run), which goes at the newest gait's (`scale`)
    pub kind: Option<Kind>,
    /// its own ground speed, root displacement over the cycle (m/s)
    pub own: f32,
    /// it goes evenly where it's scaled (`even_step`): a clip a walk plays too, and the Hunter Lord's dash
    /// clip, which a player's runs on (`dash_run`)
    pub even: bool,
}

/// Each run and dash clip of the slots' sets (carried and ready) with its gait and its own ground
/// speed, root displacement over the cycle (m/s, over `MIN_OWN` or left out). The same speed as
/// the clip's `AnimDef::move_speed` (h_f9628571) within 1%. Since #363 also the side runs (forward:
/// Run; back: Back) and the back runs (Back), which an AI member's pick plays at a run or a dash
/// (play_avoid.rs `pick`); a player's back run keeps its root (`Targets::back` None), but for the
/// Shadoon's as he fires on the move (play_arm_aim.rs `picked`, #952).
///
/// The slots are those of the clips the character will play: a type of its own's MOTION table's
/// over the by-name pick's (`enemies::table_clips` calls this again, #935). A clip that a walk, back
/// step or crouch walk of the sets plays too, or a run and a dash, has no gait of its own, so it's
/// scaled by the gait that plays it (`scale`): the game's speed goes by the motion type, not the clip
/// (FUN_0012c6c0), and some types of their own play one clip for two (the Seer Priests' and the
/// Shadoon's hover is their MT_WALK and MT_RUN, the deathmatch Hunter Lord's MT_RUN is its walk, the
/// deathmatch hounds' and Shrike Heavy's MT_BACKPEDAL their back walk, the deathmatch Shrike Soldier's
/// MT_BACKSTEP its back run; the campaign's Hunter Lord, with no MT_RUN, runs on its dash's). The aimed
/// side steps aren't counted among those: the deathmatch Shrike Soldier's (ms_dm_lf) are its side runs'
/// clips, and go at the run's speed as before #935. The Shadoon's side steps, walked, aimed and run, are
/// all on his side runs' clips where his arm aims (#952), and these are then taken for clips of two gaits
/// (play_arm_aim.rs `side_paces`): aimed ahead they go at the run's speed too (`aimed_side`), walked at
/// their own.
pub fn clip_speeds(model: &Character, game: &Game, slots: &[SlotClips; 2]) -> HashMap<usize, GaitClip> {
    let walks: HashSet<usize> = slots.iter().flat_map(|s| {
        [s.carry.walk, s.carry.walk_back, s.rp.walk, s.rp.walk_back, s.cr_walk, s.cr_back_walk]
    }).flatten().collect();
    let mut out: HashMap<usize, GaitClip> = HashMap::new();
    for s in slots {
        let runs = [&s.carry, &s.rp].into_iter().flat_map(|set| [(set.run, Kind::Run), (set.sprint, Kind::Dash), (set.run_back, Kind::Back)]);
        let sides = s.side_run.iter().chain(&s.rp_side_run).enumerate().map(|(k, &c)| (c, if k % 4 < 2 { Kind::Run } else { Kind::Back }));
        for (clip, kind) in runs.chain(sides) {
            let Some(c) = clip else { continue };
            let d = model.anims[c].duration.max(1e-3);
            let root = locomotion::root_delta(model, game, c, 0.0, d - 1e-3);
            let own = Vec2::new(root.x, root.z).length() / d;
            if own >= MIN_OWN {
                let even = walks.contains(&c);
                let kind = Some(kind).filter(|_| !even);
                let g = out.entry(c).or_insert(GaitClip { kind, own, even });
                if g.kind != kind {
                    g.kind = None;
                }
            }
        }
    }
    out
}

/// A clip with less ground speed of its own than this (m/s) isn't scaled (a stand-in's: dividing
/// by nothing).
const MIN_OWN: f32 = 0.5;

/// The factor on a layer's root step: the clip's ground speed taken to the game's. `top` is the
/// gait of the newest layer (`gait_kind`), which sets its own kind (a sprint with the gun up plays
/// the ready run, `Gait::Sprint => lo.sprint.or(lo.run)`: the dash's speed); the layers fading out
/// keep their clip's, and one of a clip that two gaits play, which has none (`clip_speeds`), that of
/// the gait it was last the newest layer for, `was` (`Layer::kind`): a hover's run that stops or breaks
/// into a dash eases from the run's speed, not from its root's (#935). 1 for any other clip, for a kind
/// the character keeps its root in (a player's back run, `Targets::back`), and for a clip a walk plays too while walked.
pub fn scale(ground: &HashMap<usize, GaitClip>, t: Targets, clip: usize, top: Option<Kind>, was: Option<Kind>) -> f32 {
    match ground.get(&clip) {
        Some(g) => top.or(g.kind).or(was).and_then(|k| t.of(k)).map_or(1.0, |s| s / g.own),
        None => 1.0,
    }
}

/// Whether the newest layer, of a clip that two gaits play (`clip_speeds`) and for one of kind `was` so far, goes at another
/// speed for one of kind `now`: a walk that breaks into a run on it, or the other way. `step_player` then fades the clip in
/// over itself, from where it is, so that the speed eases over the crossfade as it does between any other type's clips for
/// the two (#935). A clip of one gait takes the newest gait's speed at once, as ever.
pub fn another_pace(ground: &HashMap<usize, GaitClip>, t: Targets, clip: usize, was: Option<Kind>, now: Option<Kind>) -> bool {
    ground.get(&clip).is_some_and(|g| g.kind.is_none()) && scale(ground, t, clip, was, None) != scale(ground, t, clip, now, None)
}

/// The root step over `dt` of a looping layer of a clip that goes evenly (`GaitClip::even`) at another speed than its own
/// (`k`, `scale`'s, not 1): the clip's own ground speed times `k` along its cycle's displacement, in place of its root's
/// step. Such a clip is one a walk plays too, run on, or the Hunter Lord's dash clip, which a player's runs and dashes on
/// (`dash_run`). The game gives the character a velocity (FUN_0012c6c0), not the clip's root, and his walk clip, whose root
/// swells and stalls (0.3 to 3 m/s), run on at 3.4 times its own speed would surge from 1 to 10 m/s in every stride (#935).
/// None for any other clip, and for a walk: the root's own step, as ever.
pub fn even_step(model: &Character, game: &Game, ground: &HashMap<usize, GaitClip>, clip: usize, dt: f32, k: f32) -> Option<Vec3> {
    let g = ground.get(&clip).filter(|g| g.even && k != 1.0)?;
    let cycle = locomotion::root_delta(model, game, clip, 0.0, model.anims[clip].duration.max(1e-3) - 1e-3);
    Some(Vec3::new(cycle.x, 0.0, cycle.z).normalize_or_zero() * (g.own * k * dt))
}

/// The clip a character of type `t` runs on under a player with its gun down, in place of its MT_RUN's, and how fast it plays
/// (`Clips::dash_run`): **Reloaded's own**, the product owner's choice (#935), for the deathmatch Hunter Lord (ms_dm_hunter_lord)
/// alone. The game runs him at his type's 5 m/s on his walk's clip (his MT_RUN) at rate 1 (FUN_0012c6c0), whose feet cover 1.47 m
/// a second, so they skate. His dash's cover 3.69: played 1.355 times as fast they cover the 5 and hold. The clip is then two
/// gaits' in `ground` (`scale`, `another_pace`) and moves him evenly in both (`even_step`), its root's sway left in the pose
/// (`sway`).
pub fn dash_run(ground: &mut HashMap<usize, GaitClip>, slots: &[SlotClips; 2], t: &CharacterType) -> Option<(usize, f32)> {
    let clip = slots[0].carry.sprint.filter(|_| t.motion_set == bf_viewer::bf::hash::h("ms_dm_hunter_lord"))?;
    let g = ground.get_mut(&clip)?;
    (g.kind, g.even) = (None, true);
    Some((clip, t.speeds[2] / g.own))
}

/// How far (m) the root of clip `clip` is at `time` from where its cycle's even pace would have it: a stride's sway, which the
/// pose keeps while the body goes evenly (`even_step`) on a clip whose feet cover the ground (`dash_run`), so that a planted foot
/// stays where it is.
pub fn sway(model: &Character, game: &Game, clip: usize, time: f32) -> Vec3 {
    let d = model.anims[clip].duration.max(1e-3);
    let at = |t: f32| locomotion::root_delta(model, game, clip, 0.0, t);
    let v = at(time) - at(d) * (time / d);
    Vec3::new(v.x, 0.0, v.z)
}

/// The speed plugin: the log, after the characters' step.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, log.after(update_player).run_if(in_state(AppState::Playing)));
}

/// One character's run of a gait for the log: the path it covered and the time it took, counted
/// from LOG_SKIP s into the gait (past the crossfade's ramp), every frame.
#[derive(Default)]
struct Track {
    kind: Option<Kind>,
    since: f32,
    last: Vec2,
    last_t: f32,
    path: f32,
    time: f32,
}

/// The ramp the log leaves out of a gait's mean speed (s): the crossfade's FADE and a little.
const LOG_SKIP: f32 = 0.5;

/// BF_SPEED_LOG: each frame the path every running or dashing character covers is counted (from
/// LOG_SKIP s into the gait); every 0.25 s of the controlled character's clock each prints who
/// drives it, the type's speed, the factor and the target, the speed it covers this frame
/// (`last_velocity`, the step over its time), where it is, and the mean speed of its gait so far.
fn log(player: Res<Player>, squad: Res<Squad>, game: Res<GameData>, mut last: Local<f32>, mut tracks: Local<HashMap<Who, Track>>) {
    if std::env::var("BF_SPEED_LOG").is_err() {
        return;
    }
    let t = player.sim_time;
    let print = (t * 4.0).floor() > (*last * 4.0).floor();
    *last = t;
    for u in std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.dead && u.loaded.is_some()) {
        let Some(kind) = gait_kind(u.gait) else {
            tracks.remove(&u.who());
            continue;
        };
        let (Some(ty), Some(g)) = (game.0.character_type(u.kind), speeds_of(u, &game.0)) else { continue };
        let here = Vec2::new(u.position.x, u.position.z);
        let k = tracks.entry(u.who()).or_default();
        if k.kind != Some(kind) {
            *k = Track { kind: Some(kind), since: u.sim_time, last: here, last_t: u.sim_time, ..Default::default() };
        }
        if u.sim_time > k.last_t {
            if u.sim_time - k.since > LOG_SKIP {
                k.path += (here - k.last).length();
                k.time += u.sim_time - k.last_t;
            }
            k.last = here;
            k.last_t = u.sim_time;
        }
        if print {
            let speed = kind_speed(ty, kind);
            // (a kind the character keeps its clip's root in: the type's speed, x1)
            let target = g.of(kind).unwrap_or(speed);
            println!("t={t:.2} {} ({}): {} {speed:.2} m/s x {:.2} -> {target:.2}, covers {:.2} m/s at ({:.2}, {:.2}), mean {:.2} m/s over {:.2} s", unit_name(u),
                     if u.controlled { "player" } else { "AI" }, match kind { Kind::Run => "run", Kind::Dash => "dash", Kind::Back => "back run" },
                     target / speed.max(1e-3), Vec2::new(u.last_velocity.x, u.last_velocity.z).length(), u.position.x, u.position.z,
                     if k.time > 0.0 { k.path / k.time } else { 0.0 }, k.time);
        }
    }
}

/// The type's own speed of `kind`, for the log (a back run's is the run's).
fn kind_speed(t: &CharacterType, kind: Kind) -> f32 {
    match kind {
        Kind::Run | Kind::Back => t.speeds[2],
        Kind::Dash => t.speeds[3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tex's type (objecttypes-common): speeds 3 3.6 7.8 8.5, h_e78efbb2.
    fn tex() -> CharacterType {
        CharacterType { speeds: [3.0, 3.6, 7.8, 8.5], player_type: true, ..Default::default() }
    }

    /// A type of its own keeps its clips' root until a player controls it (#265: the tutorial's
    /// marines when the d-pad hands one over, a test map's own type in a squad slot, #302); the
    /// four and a cutscene as before.
    #[test]
    fn a_controlled_character_of_any_type_takes_the_types_speeds() {
        // (enemy, controlled, in a cutscene)
        assert!(moves_by_type(false, false, false), "the AI squad's four");
        assert!(moves_by_type(false, true, false), "the player's Tex");
        assert!(!moves_by_type(true, false, false), "a marine, a test map NPC: the root");
        assert!(moves_by_type(true, true, false), "a marine a player controls");
        assert!(!moves_by_type(true, true, true) && !moves_by_type(false, true, true), "a cutscene moves everyone by the root");
    }

    #[test]
    fn a_human_moves_at_the_types_speed() {
        assert_eq!(ground_speed(&tex(), Kind::Run, true, 1.0), 7.8);
        assert_eq!(ground_speed(&tex(), Kind::Dash, true, 1.0), 8.5);
        // (nothing of the brain's reaches a character a human drives)
        assert_eq!(ground_speed(&tex(), Kind::Dash, true, FOLLOW_BOOST), 8.5);
    }

    #[test]
    fn an_ai_squad_member_moves_at_four_fifths() {
        // #33 take08: Hawk's Move To dash levels at 6.84 (8.5 x 0.8 = 6.8)
        assert!((ground_speed(&tex(), Kind::Dash, false, 1.0) - 6.8).abs() < 1e-4);
        // #242 take01: Brutus and Hawk run at 6.2-6.3 (7.8 and 7.9 x 0.8)
        assert!((ground_speed(&tex(), Kind::Run, false, 1.0) - 6.24).abs() < 1e-4);
    }

    #[test]
    fn the_follows_dash_is_the_types() {
        // #242 take01 and #33 take04: the followers' dash on a straight is the type's 8.5-8.7
        assert!((ground_speed(&tex(), Kind::Dash, false, FOLLOW_BOOST) - 8.5).abs() < 1e-4);
        // (a record under 1 is not taken for a run or a dash)
        assert!((ground_speed(&tex(), Kind::Dash, false, 0.5) - 6.8).abs() < 1e-4);
    }

    #[test]
    fn the_follows_boost_is_at_a_run_or_a_dash_with_the_record_on() {
        // FUN_00048270 takes the record at a pace level over 2: a run as well as a dash
        assert_eq!(record_boost(4, Some(FOLLOW_BOOST), 0.0), FOLLOW_BOOST);
        assert_eq!(record_boost(3, Some(FOLLOW_BOOST), 0.0), FOLLOW_BOOST);
        // a walk or a stand takes none
        assert_eq!(record_boost(2, Some(FOLLOW_BOOST), 0.0), 1.0);
        assert_eq!(record_boost(1, Some(FOLLOW_BOOST), 0.0), 1.0);
        // the record off (FUN_00022130 within d1, state 5) or under 1: none
        assert_eq!(record_boost(4, None, 0.0), 1.0);
        assert_eq!(record_boost(4, Some(0.9), 0.0), 1.0);
        // so a run beyond d1 moves at the type's own run speed: 0.8 x 1.25 x 7.8
        assert!((ground_speed(&tex(), Kind::Run, false, record_boost(3, Some(FOLLOW_BOOST), 0.0)) - 7.8).abs() < 1e-4);
        // while the record's timer runs (a feeler's hit at a dash, #344) the boost is off
        assert_eq!(record_boost(4, Some(FOLLOW_BOOST), 1.2), 1.0);
    }

    /// FUN_00048270's walk level (0x48324-0x48334): a walk takes a record of 1.0 or under (the arrival's
    /// slow-down the follow's state 5 asks), not the follow's 1.25 (#499).
    #[test]
    fn a_walk_takes_only_a_record_of_one_or_less() {
        assert_eq!(record_boost(2, Some(0.8), 0.0), 0.8);
        assert_eq!(record_boost(2, Some(1.0), 0.0), 1.0);
        assert_eq!(record_boost(2, Some(FOLLOW_BOOST), 0.0), 1.0);
        // (a run takes only 1 or more, and the feelers' timer holds either off)
        assert_eq!(record_boost(3, Some(0.8), 0.0), 1.0);
        assert_eq!(record_boost(2, Some(0.8), 1.0), 1.0);
        assert_eq!(record_boost(2, None, 0.0), 1.0);
    }

    /// A cutscene's move is multiplied by the AI character's char+0x720 (FUN_0012cb40's scripted branch),
    /// by 1.0 for the one a player controls, and by 1.0 outside a cutscene (#499).
    #[test]
    fn a_cutscene_moves_an_ai_character_by_its_factor() {
        let mut ai = Player::new(0);
        ai.speed_boost = FOLLOW_BOOST;
        assert_eq!(scripted_factor(true, &ai), FOLLOW_BOOST);
        assert_eq!(scripted_factor(false, &ai), 1.0, "outside a cutscene the type's speeds move it");
        ai.controlled = true;
        assert_eq!(scripted_factor(true, &ai), 1.0, "the controlled character's record is off");
    }

    #[test]
    fn a_type_without_the_bit_has_no_factor() {
        let hound = CharacterType { speeds: [0.0, 2.0, 5.5, 11.42], player_type: false, ..Default::default() };
        assert_eq!(ground_speed(&hound, Kind::Dash, false, 1.0), 11.42);
    }

    #[test]
    fn a_layer_is_scaled_by_its_clips_own_speed() {
        let clip = |kind, own| GaitClip { kind: Some(kind), own, even: false };
        let ground = HashMap::from([(7, clip(Kind::Run, 4.8)), (9, clip(Kind::Dash, 8.0))]);
        let t = Targets { run: 7.8, dash: 8.5, back: None };
        assert!((scale(&ground, t, 7, None, None) - 7.8 / 4.8).abs() < 1e-5);
        assert!((scale(&ground, t, 9, None, None) - 8.5 / 8.0).abs() < 1e-5);
        // the newest layer of a sprint that plays the ready run moves at the dash's speed
        assert!((scale(&ground, t, 7, Some(Kind::Dash), Some(Kind::Dash)) - 8.5 / 4.8).abs() < 1e-5);
        // and fades out at its clip's: the kind it was is for a clip with none of its own
        assert!((scale(&ground, t, 7, None, Some(Kind::Dash)) - 7.8 / 4.8).abs() < 1e-5);
        // any other clip keeps its root
        assert_eq!(scale(&ground, t, 3, None, Some(Kind::Run)), 1.0);
    }

    /// #363: a back run (MT_BACKPEDAL, the back side runs) goes at the run's speed for the AI, x0.8
    /// more in the backward case (char+0x800 = 0): 0.64 x the type's run without the boost; a
    /// player's keeps its clip's root.
    #[test]
    fn an_ai_backs_off_at_the_runs_speed_less_a_fifth() {
        let ground = HashMap::from([(5, GaitClip { kind: Some(Kind::Back), own: 3.84, even: false })]);
        let run = ground_speed(&tex(), Kind::Run, false, 1.0) * AI_BACK_FACTOR;
        assert!((run - 7.8 * 0.64).abs() < 1e-4, "0.8 x 0.8 x 7.8: {run}");
        let ai = Targets { run, dash: 6.8 * AI_BACK_FACTOR, back: Some(run) };
        assert!((scale(&ground, ai, 5, Some(Kind::Back), None) - run / 3.84).abs() < 1e-5);
        let player = Targets { run: 7.8, dash: 8.5, back: None };
        assert_eq!(scale(&ground, player, 5, Some(Kind::Back), None), 1.0);
        // the gaits' kinds: a forward side run runs, a back one and the backpedal back off
        assert_eq!(gait_kind(Gait::SideRun { left: true, back: false }), Some(Kind::Run));
        assert_eq!(gait_kind(Gait::SideRun { left: false, back: true }), Some(Kind::Back));
        assert_eq!(gait_kind(Gait::RunBack), Some(Kind::Back));
        assert_eq!(gait_kind(Gait::Side { left: true, back: false }), None, "the side walks keep their root");
    }

    /// A body of one bone, its root, and the game's data for its `clips`: each 1 s long, the root going
    /// forward at the speed after its name (m/s): 11 keys, a place of three f32 and a turn of three i16
    /// (none); a walk's odd keys 0.05 m on, so that its root's steps swell and stall.
    fn body<const N: usize>(clips: [(&str, f32); N]) -> (Character, Game) {
        use bf_viewer::bf::character::{AnimDef, Channel, DT_XFORM};
        use bf_viewer::bf::hash::h;
        const ROOT: u32 = 1;
        let mut game = Game::empty(Default::default());
        let anims = clips.map(|(name, speed)| {
            let mut blob = vec![];
            let swell = if name == "Sc_w1_walk" { 0.05 } else { 0.0 };
            for k in 0..=10 {
                let z = -(speed * k as f32 / 10.0 + if k % 2 == 1 { swell } else { 0.0 });
                [0.0, 0.0, z].iter().for_each(|c: &f32| blob.extend_from_slice(&c.to_le_bytes()));
                blob.extend_from_slice(&[0; 6]);
            }
            let channel = Channel { data_type: DT_XFORM, keyed: false, interval: 0.1, frames: 11, offset: 0, size: blob.len(), blob: std::sync::Arc::new(blob) };
            game.channels.insert(h(name), channel);
            AnimDef { name: h(name), duration: 1.0, targets: vec![(ROOT, h(name))], event_channel: 0, root_height: None, move_speed: None }
        });
        let model = Character {
            bones: vec![ROOT], parent: vec![None], bind_rows: vec![Mat3::IDENTITY], bind_pos: vec![Vec3::ZERO], parent_point: vec![Vec3::ZERO],
            child_point: vec![Vec3::ZERO], inverse_bind: vec![Mat4::IDENTITY], geosets: vec![], anims: anims.into(), face_anims: vec![], default_face: None,
            face: None, hardpoints: Default::default(), part_collision: vec![vec![]].into(), part_mass_centre: vec![None], part_spheres: vec![None], bounds: None,
        };
        (model, game)
    }

    /// #935: a type of its own's ground speeds are built from the clips its MOTION table gives it. A
    /// body with the walk, run and dash of the squad's names and a second dash that the table takes
    /// (as the Filthy Mutant's `dash2`), whose run MOTION is its walk clip (as the Hunter Lord's): the
    /// by-name pick's map held neither clip, so both moved by their roots. The walk, playing the same
    /// clip as the run, keeps its root; run on, it moves evenly though the walk's root doesn't
    /// (`even_step`).
    #[test]
    fn a_type_of_its_own_scales_the_clips_its_table_gives_it() {
        use bf_viewer::bf::character_type::{Motion, MotionSet};
        use bf_viewer::bf::hash::h;
        let (model, mut game) = body([("Sc_w1_walk", 1.5), ("Sc_w1_run", 4.5), ("Sc_w1_dash", 8.0), ("Sc_w1_dash2", 7.0)]);
        let motion = |motion_type, script: &str| Motion { motion_type, scripts: vec![script.into()], prefix: 2, ..Default::default() };
        let set = h("ms_test");
        let motions = vec![motion(enemies::MT_WALK, "walk"), motion(enemies::MT_RUN, "walk"), motion(enemies::MT_DASH, "dash2")];
        game.motion_sets.insert(set, MotionSet { motions, ..Default::default() });
        let ty = CharacterType { motion_set: set, speeds: [0.0, 1.5, 5.0, 9.0], ..Default::default() };
        let mut clips = pick_clips(&model, &game);
        enemies::table_clips(&mut clips, &model, &enemies::motions(&model, &game, &ty), &game, &ty);
        let at = |name: &str| model.anim_by_name(name).unwrap();
        let carry = &clips.slots[0].carry;
        assert_eq!((carry.walk, carry.run, carry.sprint), (Some(at("Sc_w1_walk")), Some(at("Sc_w1_walk")), Some(at("Sc_w1_dash2"))));
        // what the newest layer covers (m/s) with the clip, for a gait of kind `top` (None: a walk's)
        let t = Targets { run: 5.0, dash: 9.0, back: None };
        let covers = |name: &str, own: f32, top: Option<Kind>| scale(&clips.ground, t, at(name), top, None) * own;
        assert!((covers("Sc_w1_dash2", 7.0, Some(Kind::Dash)) - 9.0).abs() < 0.02, "the table's dash at the type's dash");
        assert!((covers("Sc_w1_walk", 1.5, Some(Kind::Run)) - 5.0).abs() < 0.02, "running on the walk clip, at the type's run");
        assert_eq!(covers("Sc_w1_walk", 1.5, None), 1.5, "walking on it, its own root");
        assert!(!clips.ground.contains_key(&at("Sc_w1_dash")), "the by-name dash, which the body no longer plays");
        // (run on, the walk clip moves 5 m/s in every step, whatever its root's: not walked, and no other clip)
        let even = |name: &str, k: f32| even_step(&model, &game, &clips.ground, at(name), 0.1, k);
        let k = scale(&clips.ground, t, at("Sc_w1_walk"), Some(Kind::Run), None);
        let step = even("Sc_w1_walk", k).expect("a walk's clip run on");
        assert!((step.length() - 5.0 * 0.1).abs() < 1e-3 && step.z < 0.0, "{step}");
        let root = locomotion::root_delta(&model, &game, at("Sc_w1_walk"), 0.0, 0.1).z * k;
        assert!((root + 0.5).abs() > 0.1, "the root's step, swollen: {root}");
        assert_eq!(even("Sc_w1_walk", 1.0), None, "walked: its root");
        assert_eq!(even("Sc_w1_dash2", 9.0 / 7.0), None, "a dash of its own keeps its root's steps");
    }

    /// #935: the deathmatch Hunter Lord's set (ms_dm_hunter_lord) alone runs a player's character on its
    /// dash's clip, at the rate whose own ground speed is the type's run speed, not the campaign's
    /// (ms_hunter_lord) nor the types that hover on their walk's clip; the clip is then two gaits', and
    /// goes evenly.
    #[test]
    fn the_deathmatch_hunter_lord_alone_runs_on_its_dashs_clip() {
        use bf_viewer::bf::character_type::{Motion, MotionSet};
        use bf_viewer::bf::hash::h;
        let (model, mut game) = body([("Sc_w1_walk", 1.5), ("Sc_w1_dash", 4.0)]);
        let (walk, dash) = (0, 1);
        for (set, runs) in [("ms_dm_hunter_lord", true), ("ms_hunter_lord", false), ("ms_priest", false), ("ms_shadoon", false)] {
            let motion = |motion_type, script: &str| Motion { motion_type, scripts: vec![script.into()], prefix: 2, ..Default::default() };
            let motions = vec![motion(enemies::MT_WALK, "walk"), motion(enemies::MT_RUN, "walk"), motion(enemies::MT_DASH, "dash")];
            game.motion_sets.insert(h(set), MotionSet { motions, ..Default::default() });
            let ty = CharacterType { motion_set: h(set), speeds: [0.0, 3.0, 5.0, 7.2], ..Default::default() };
            let mut clips = pick_clips(&model, &game);
            enemies::table_clips(&mut clips, &model, &enemies::motions(&model, &game, &ty), &game, &ty);
            assert_eq!((clips.slots[0].carry.run, clips.slots[0].carry.sprint), (Some(walk), Some(dash)), "{set}");
            assert_eq!(clips.dash_run.map(|r| r.0), runs.then_some(dash), "{set}");
            assert!(clips.dash_run.is_none_or(|r| (r.1 - 5.0 / 4.0).abs() < 0.01), "{set}: {:?}", clips.dash_run);
            let g = clips.ground[&dash];
            assert_eq!((g.kind, g.even), (Some(Kind::Dash).filter(|_| !runs), runs), "{set}");
        }
    }

    /// #935's review: an aimed side step on its side run's clip goes at the run's speed, as it did before
    /// #935 (the deathmatch Shrike Soldier's, ms_dm_lf, 6.5 m/s; its gait is a side step's, of no kind, so
    /// the clip's own counts), stood or crouched: counted as a walk's clip, it had none and fell to its
    /// root's 5.3.
    #[test]
    fn a_side_step_goes_at_the_speed_of_the_side_run_whose_clip_it_plays() {
        let (model, game) = body([("left", 5.3), ("right", 5.4), ("back left", 4.7), ("back right", 4.8), ("walk", 1.5)]);
        let sides = [Some(0), Some(1), Some(2), Some(3)];
        let t = Targets { run: 6.5, dash: 8.5, back: None };
        let own = [5.3, 5.4, 4.7, 4.8];
        for crouched in [false, true] {
            let mut slot = SlotClips { rp_side_run: sides, ..Default::default() };
            slot.rp.walk = Some(4);
            *if crouched { &mut slot.cr_side } else { &mut slot.rp_side } = sides;
            let ground = clip_speeds(&model, &game, &[slot, SlotClips::default()]);
            let covers = |clip: usize| scale(&ground, t, clip, gait_kind(Gait::Side { left: clip % 2 == 0, back: clip > 1 }), None) * own[clip];
            for clip in 0..4 {
                // (a player's back run keeps its clip's root, so its back side steps do)
                let speed = if clip < 2 { 6.5 } else { own[clip] };
                assert!((covers(clip) - speed).abs() < 0.02, "crouched {crouched}, clip {clip}: {} m/s", covers(clip));
            }
        }
    }

    /// #935: a clip that a run and a dash play (the campaign Hunter Lord's dash: ms_hunter_lord has no MT_RUN;
    /// 1.43 and 3.57 m/s) has no gait of its own either: it goes at the newest gait's speed and fades out at
    /// that of the gait it was played for, where it had the dash's for both and a run that stopped burst to
    /// 3.6 m/s. It keeps its root's steps, as before: no walk plays it.
    #[test]
    fn a_clip_run_and_dashed_on_fades_out_at_the_speed_it_went() {
        let (model, game) = body([("dash", 3.7)]);
        let mut slot = SlotClips::default();
        (slot.carry.run, slot.carry.sprint) = (Some(0), Some(0));
        let ground = clip_speeds(&model, &game, &[slot, SlotClips::default()]);
        let t = Targets { run: 1.43, dash: 3.57, back: None };
        for (kind, speed) in [(Kind::Run, 1.43), (Kind::Dash, 3.57)] {
            for top in [Some(kind), None] {
                let k = scale(&ground, t, 0, top, Some(kind));
                assert!((k * 3.7 - speed).abs() < 0.02, "{kind:?}, newest {}: {} m/s", top.is_some(), k * 3.7);
                assert_eq!(even_step(&model, &game, &ground, 0, 0.1, k), None);
            }
        }
        // (and the change between the two eases, as between two clips)
        assert!(another_pace(&ground, t, 0, Some(Kind::Run), Some(Kind::Dash)) && another_pace(&ground, t, 0, Some(Kind::Dash), Some(Kind::Run)));
        assert!(!another_pace(&ground, t, 0, Some(Kind::Run), Some(Kind::Run)));
    }
}
