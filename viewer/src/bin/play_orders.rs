//! Squad commands, the AI's side (#318, the first slice of #33; todo/33-squad-commands leads §1,
//! §3, §5.2-§6): what each squad member does by its brain's command mode (play_brain.rs
//! `Command`, brain+0x58), which the Squad Command menu's orders set (FUN_000c1280; the menu
//! itself is #319, the order lines #320: play_chatter.rs, `order_line` and `hand_over_line`).
//! Every function cited is in viewer/docs/code-map/README.md.
//!
//!  - **The modes.** The squad starts in FOLLOW (the brain's constructor) with combat and cover
//!    allowed. An order changes the mode with FUN_00018040: the allow flags by the mode
//!    (FUN_00018000: WINGMAN sets allow_combat and allow_cover, FOLLOW, GUARD and MOVE_OUT clear
//!    them), the goals dropped and the mode's base goal drawn again from its personality (the
//!    type's `<ai>` names one per mode: the four's follow h_169b2725, guard h_155e52d6, moveout
//!    h_0f69b8b2, the wingman h_ea20a17d their empty wingman ones inherit).
//!    - **Stand Ground** (GUARD): GOAL_IDLE_VARY with the guard personality's only pause,
//!      PAUSE_CROUCH: it kneels where it stands and stays (`guard`).
//!    - **Fire At Will** (WINGMAN) and **Cover Me** (FOLLOW): GOAL_WINGMAN_FOLLOW, at the code's
//!      8, 10, 7, 7, 4 m for WINGMAN against 1.4 times them for FOLLOW (FUN_00020b10): the game's
//!      state machine since #331 (play_follow.rs, from play.rs `squad_ai`; the marines' too, #243),
//!      the formation's lists by the order the mode changes are made in (`test_orders`, the
//!      menu's `give`: the squad list's slot order).
//!    - **Move To** (MOVE_OUT): GOAL_MOVE_OUT walks a route to the point at the dash, and at
//!      its end it's GUARD, with the line e635ecc6 (`move_out`). The route is play_routes.rs's
//!      (#335): over the level's world points, with the AI update's route round a friend in the
//!      way (FUN_00041870) and its 2 s stuck handling (FUN_000426b0), which run on the brain's one
//!      route whatever the goal. Without a level's points (the test map's floor) it's a straight
//!      walk, given up (GUARD, e635ecc6, as a failed walk is, 0x46256) when it stalls.
//!  - **Holding fire.** Without allow_combat the attack check refuses to fire (FUN_00024f80 at
//!    0x250c5, after raising the gun): such a member turns to its target, gun up, and holds fire
//!    (`gate`). An event whose entry in the mode's personality has the quick goal h_f0233972
//!    grants combat for 10 s (play_brain.rs `GRANT_TIME`), each of its own shots starting the
//!    10 s again: being hit (EVT_DAMAGED), shot at (EVT_SHOT_AT), being a hostile brain's target
//!    (EVT_SQUAD_IMA_TARGET, play_brain.rs `tell_targets`), or a squad mate firing within the
//!    member's h_e3d8aeef, 20 m (EVT_SQUAD_MATE_FIRING, `mate_firing`), in FOLLOW, GUARD and
//!    MOVE_OUT alike. So after Cover Me the squad holds fire until an enemy picks one of it out,
//!    it's fired on or one of the squad (the player too) opens up; a fresh squad (combat allowed
//!    from the start) and Fire At Will engage at once.
//!  - **The hand-over** (`hand_over`, FUN_0005cc20, `taken`, FUN_000c8e80, and `released`,
//!    FUN_00018230): handed from a character more than 50 m from the one taken, the one left
//!    stands its ground (GUARD) and the members following it hold too within 5 m of where it is,
//!    else move out to it; the one taken in MOVE_OUT is set to GUARD for when control passes on
//!    again; the one left has its allow flags set by its mode again (in FOLLOW: holding fire).
//!  - **Toggle Ability** (#333: GOAL_TOGGLE_COMBAT_SKILL, 127, which the menu pushes over the
//!    member's goal, `toggle_ability`): it sends the skill's toggle, the command V sends, every
//!    frame until the skill has switched (`toggle_skill`), the member standing meanwhile (Tex and
//!    Flint get up first). The skill then runs under the AI as under the player (play_skills.rs:
//!    its drain, its ends at 0 stamina, at death and its own, its look); no personality switches
//!    it again (#35 leads §5: none uses goal 127), so it stays on till one of those or the next
//!    order. The mode is left as it is.
//!  - **A joined level character** (#643: the tutorial's V-squad marines, `Player::joined`, #265)
//!    takes the orders as the four do. The game makes its brain a squad brain like theirs (the
//!    brain's set-up FUN_00016ff0 sets brain+0x3c4 bit 8 and FOLLOW for any type with
//!    h_e78efbb2, 0x176b1-0x176f8), the menu orders each selected member with a brain
//!    (FUN_000c1280) and the hand-over re-orders each one that follows the one left (FUN_0005cc20),
//!    none of it reading the type. Its level brain keeps its sight, aim and follow (play_brain.rs
//!    `think`); its command mode, its allow flags and their grants are this module's: `update` takes
//!    its events, `gate` holds its fire, and in GUARD and MOVE_OUT its brain runs `order_goal`, the
//!    hold and the walk of the four, in place of its follow.
//!
//! Test hooks: `BF_TEST_ORDER=<member>,<mode>[,<x>,<z>][@<s>][;...]` gives orders without the
//! menu (`test_orders`; Toggle Ability without the menu is play_skills.rs's
//! `BF_TEST_SQUAD_SKILL`); `BF_ORDER_LOG=1` logs the mode changes, grants, arrivals and the Toggle
//! Ability goal's push and end, `=2` also a row of the squad's state ten times a second (the
//! takes' watch logs' columns).

use super::*;
use bf_viewer::bf::personality::{self, EVT_IDLE_VARY_DATA, EVT_SQUAD_MATE_FIRING, GOAL_PAUSE_CROUCH, QG_ALLOW_COMBAT, QG_ALLOW_COVER};
use brain::{Mode, ALLOW_COMBAT, ALLOW_COVER};

/// The test hook and the log run beside play.rs's `update_player`, which runs the modes
/// (`update`, `gate`, `think`, `mate_firing`) and `squad_control` the hand-over's.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, test_orders.after(read_input).before(update_player).run_if(in_state(AppState::Playing)))
        .add_systems(Update, watch.after(update_player).run_if(in_state(AppState::Playing)));
}

/// GUARD's kneel, this long after the mode change (s): a fit. The takes' Hawk began her
/// stand2crouch 0.24 s of game time after Stand Ground (take07) and 0.52 s after arriving at a
/// Move To point (take08), against the follow's kneel after standing still a while
/// (play.rs KNEEL_AFTER). The game draws the guard personality's one pause, PAUSE_CROUCH, as
/// GOAL_IDLE_VARY starts; what the delay is made of (the goal machine's turn, the motion's
/// blend) isn't traced.
const GUARD_KNEEL: f32 = 0.3;
/// MOVE_OUT's point is reached within this (m, across): GOAL_MOVE_OUT's update (FUN_00045fa0)
/// walks the route with FUN_00026d80 at 2.0. Take08: Hawk's first GUARD row (30.85 s) is 2.00 m
/// across from the point (-72.66, -80.21 against -70.78, -79.53), 1.84 m once she settles.
const MOVE_OUT_ARRIVE: f32 = 2.0;
/// The move MOVE_OUT asks for on its route with no contact's sight ray clear: the dash
/// (FUN_00045fa0 passes FUN_0004d970 mode 4; `RUN_MODE` while one is). FUN_0004d840 lowers it near
/// the route's end and at its corners (play_routes.rs `pace_near`): take08's Hawk went from the
/// dash to a run 5.6 m out and to a walk 2.8 m out (FUN_00058590's 6.0 and 3.2 m at the watch's
/// 10 Hz; read as her locomotion's before #344's second fix round).
pub(super) const MOVE_OUT_MODE: i32 = 4;
/// The move Move To asks for while its enemy's sight ray is clear (FUN_0004d970 mode 3, the run),
/// so its gun can come up and it fires as it goes: ATTACK_MOVE_OUT's update FUN_00045990 passes it
/// while the enemy its goal was drawn for has +0x80 bit 3 in its contact entry (and runs the attack
/// check only then), 4 otherwise; MOVE_OUT's FUN_00045fa0 the same for the brain's target, once it
/// has also been seen for over 0.5 s in a row since the goal started (the entry's +0x14:
/// FUN_00054950 adds dt to it while seen and zeroes it while not, 0x23f20 zeroes it at each goal
/// start). The 0.5 s isn't modelled: with an enemy taken as its target the goal that runs is
/// ATTACK_MOVE_OUT. Take08: Hawk, in ATTACK_MOVE_OUT, dashed (MT 8) from t 12.69 to 13.09, her
/// ray bit not set, then ran (MT 34) with her gun up from 13.19 and fired 7 rounds on her way. A
/// guess at why it wasn't: out of reach (the dash ended 37.0-36.6 m from the Shrike).
/// (#924: the squad dashed all the way, which lowers the gun, `can_aim`, so it fired nothing.)
const RUN_MODE: i32 = 3;
/// Without a level's points (the test map's floor, no route to walk) MOVE_OUT's straight walk is
/// given up when it hasn't come this much closer (m) in STALL_TIME s, after STALL_GRACE s in the
/// mode (a kneeling member stands up first: 0.77 s in take08): the demo's, which the game has no
/// counterpart of (its routes go round, and the brain's route has the 2 s stuck handling,
/// play_routes.rs); it ends in GUARD with e635ecc6 as a failed walk does (FUN_00045fa0 at
/// 0x46256).
const STALL_PROGRESS: f32 = 0.1;
const STALL_TIME: f32 = 1.0;
const STALL_GRACE: f32 = 1.0;
/// The hand-over's far case (FUN_0005cc20): the character left and the one taken more than this
/// apart (m; 2500, its square, at 0x3a5348), and a follower of the one left within HOLD_NEAR m
/// (25 at 0x3a5030) of its world point holds there rather than moving out to it.
const HAND_OVER_FAR: f32 = 50.0;
const HOLD_NEAR: f32 = 5.0;
/// The line on reaching the Move To point (GOAL_MOVE_OUT's end, FUN_00045fa0 through the gate
/// FUN_00140a60, play_chatter.rs `say`): e635ecc6, a block in all four chatter files, probability
/// 100, no replay delay, priority 6, a 3 s wait, heard at any distance (todo/36-squad-voice
/// leads.md's tag table). Take08: Hawk's gate call 0.15 s before the watch log shows her GUARD,
/// her sound 0fc11d92 0.3 s after.
const LINE_ARRIVED: u32 = 0xE635_ECC6;
/// The base goal each mode draws (its personality's EVT_BASE: the GOAL_ name table 0x3bcbb0),
/// for the log: GOAL_WINGMAN_FOLLOW 75, GOAL_IDLE_VARY 2, GOAL_MOVE_OUT 72.
fn base_goal(mode: Mode) -> (i64, &'static str) {
    match mode {
        Mode::Guard => (2, "IDLE_VARY"),
        Mode::MoveOut => (72, "MOVE_OUT"),
        _ => (75, "WINGMAN_FOLLOW"),
    }
}

/// BF_ORDER_LOG's level: 0 off, 1 the events, 2 the 10 Hz rows too.
fn log_level() -> u8 {
    std::env::var("BF_ORDER_LOG").ok().map_or(0, |v| v.trim().parse().unwrap_or(1))
}

/// The personality `u`'s brain runs: its type's `<ai>` one for its mode (`TypeAi::personalities`,
/// in the PCMD_ order), 0 for a type with none.
pub fn personality_of(u: &Player, game: &Game) -> u32 {
    game.character_type(u.kind).map_or(0, |t| t.ai.personalities[u.command.mode.index()])
}

/// The personality EVT_TURRET's GOAL_ATTACK_GUARD is drawn from for `u`, as `think` runs the goal (#619), None when `u`
/// answers it with no goal at all:
///  - an AI squad member's is its mode's (`personality_of`), looked up as FUN_00018390 gives a brain's mode its own
///    (#712, `brain::personality_of`): a mode the type names none for, or one personality.xml lacks, takes the type's
///    personality-freewill, else `default`. The four, the squad deathmatch types and the classes name every mode's;
///    a campaign enemy's type put into a slot (the T menu) names its freewill one alone, so it answers a turret by it.
///    That fallback for a slot member is Reloaded's own (only Reloaded puts such a type into a slot: the T menu and the
///    presets' tuned members), and only EVT_TURRET takes it: the member's other events, its low health and its idle
///    look up `personality_of` alone, which has no entry for a mode the type names none for;
///  - a test map NPC that follows (it reaches `think` through `follow::npc_follows`) and is a **dummy** never fires
///    (#364's rule), a turret no exception: None. The turret pass still makes its contact and posts the event;
///  - one set to fight answers by the game's rule (`goals::npc_turret_personality`, the one a standing NPC takes too: a fresh
///    brain runs FOLLOW for a squad type and FREEWILL for any other, FUN_00016ff0, code-map ai.md): a squad type's FOLLOW
///    personality (47 types: the squad's four, the marines, McTavish, the friendly colonists, the multiplayer types, which
///    are the types that name one), any other type's FREEWILL personality, the placement's else the type's
///    (`goals::npc_personality`). 126 of the 128 types have the entry by it.
fn turret_personality(u: &Player, game: &Game) -> Option<u32> {
    let Some(npc) = u.npc else { return Some(brain::personality_of(game, personality_of(u, game), game.character_type(u.kind)).0) };
    npc.fight.then(|| goals::npc_turret_personality(u, game))
}

/// The idle pauses `u` draws in its mode (its personality's EVT_IDLE_VARY_DATA entry, play.rs
/// `squad_ai`): FOLLOW's PAUSE_CROUCH 15 s, PAUSE_CAUTIOUS 12 s and PAUSE 6 s, WINGMAN's first
/// two (the table squad/ai-table.md had for the squad), GUARD's PAUSE_CROUCH alone.
fn pauses(u: &Player, game: &Game) -> Vec<(i64, f32, f32)> {
    game.personality_entry(personality_of(u, game), EVT_IDLE_VARY_DATA).map(|e| e.pauses()).unwrap_or_default()
}

/// One frame of `u`'s command (an AI squad member's, before it thinks: a joined member's too,
/// #643, beside its level brain): the events posted to it since the last one, each through its
/// mode's personality (an entry with a priority over 0: the quick goals QG_ALLOW_COMBAT, a 10 s
/// grant, and QG_ALLOW_COVER; FUN_0003a4a0), then its clocks (`Command::tick`: the grant running
/// out clears allow_combat; GUARD's kneel waits on its time in the mode). `now`: the log's clock.
pub fn update(u: &mut Player, game: &Game, dt: f32, now: f32) {
    let log = log_level() > 0;
    let events = std::mem::take(&mut u.command.events);
    if events != 0 {
        let p = personality_of(u, game);
        for ev in (0..64).filter(|e| events & (1u64 << e) != 0) {
            let Some(e) = game.personality_entry(p, ev).filter(|e| e.priority > 0.0) else { continue };
            if e.has_quick(QG_ALLOW_COMBAT) {
                let was = u.command.may_fire();
                u.command.grant_combat();
                if log && !was {
                    println!("t={now:.2} order {}: {} grants combat for {} s (personality h_{p:08x}, mode {})", unit_name(u), event_name(ev),
                             brain::GRANT_TIME, u.command.mode.name());
                }
            }
            if e.has_quick(QG_ALLOW_COVER) {
                u.command.allow_cover();
            }
        }
    }
    if u.command.tick(dt) && log {
        println!("t={now:.2} order {}: the grant runs out, allow {:x}{}", unit_name(u), u.command.allow,
                 if u.command.may_fire() { "" } else { ": holds fire" });
    }
}

/// An event's name for the log (the EVT_ name table 0x3bdb98).
fn event_name(ev: i64) -> String {
    match ev {
        personality::EVT_DAMAGED => "EVT_DAMAGED".into(),
        personality::EVT_SHOT_AT => "EVT_SHOT_AT".into(),
        personality::EVT_SQUAD_IMA_TARGET => "EVT_SQUAD_IMA_TARGET".into(),
        EVT_SQUAD_MATE_FIRING => "EVT_SQUAD_MATE_FIRING".into(),
        _ => format!("event {ev}"),
    }
}

/// Whether an AI squad member's command mode holds its fire (#318): the attack check's
/// allow_combat test (FUN_00024f80, 0x250c5) refuses without it. A squad member: the four, the
/// test map's, and since #643 a level character that joined the squad (`Player::joined`; a level
/// brain in the squad is always one), whose game brain is a squad brain like theirs
/// (FUN_00016ff0's bit 8 for a type with h_e78efbb2) and the check reads the flag whoever fires.
/// False for anyone else. `gate`'s test; the hummer's cab passenger asks it too, as it leans out of
/// its window only for a shot it may take (#679, play_vehicle_gunners.rs `think_front`).
pub fn holds_fire(u: &Player) -> bool {
    u.in_squad() && !u.command.may_fire()
}

/// The attack check's allow_combat test (FUN_00024f80, 0x250c5) on an AI squad member's `target`
/// (a hostile's chest it would fire at) and `toward` (where it turns with nothing to fire at):
/// without allow_combat (`holds_fire`) it fires at nothing and turns to the target instead, the gun
/// up (the check raises it, FUN_00123ea0 at 0x2509c, before refusing). Anyone else's pass as they
/// are.
pub fn gate(u: &Player, target: Option<Vec3>, toward: Option<Vec3>) -> (Option<Vec3>, Option<Vec3>) {
    if holds_fire(u) {
        (None, target.or(toward))
    } else {
        (target, toward)
    }
}

/// One frame of an AI squad member `m`'s goal in its mode (in place of play.rs `squad_ai`, which
/// is FOLLOW's and WINGMAN's: `leader`, `lead`, `mates`, `slot`, `heading` are its), firing at
/// `target` and turning to `toward` as `gate` left them; or, while the Squad Command menu's Toggle
/// Ability has its goal on top, that goal alone (`toggle_skill`); or, while a heal goal is on top
/// through its toggle path (#329, play_heal.rs `holds`: its use done by `heal::frame` before this),
/// its hold (`hold`); or, while a special use runs or
/// its order's GOAL_SPECIAL is on (#145, play_special_use.rs `think`), that alone; or, while
/// EVT_TURRET's GOAL_ATTACK_GUARD runs on a hostile turret (#540, play_turret_contacts.rs: its 18.5
/// over the mode's goals; Move To's personality has no entry), that alone: a test map NPC that
/// follows (`follow::npc_follows`) runs it only when it is set to fight, by the personality
/// `turret_personality` names (#619); a dummy never fires. In FOLLOW and WINGMAN, a mate on its way to a door of the player's hummer
/// runs there in place of the follow (#678, play_vehicle_boarding.rs `walk`). `graph`: the level's
/// world points, which the follow and Move To walk routes over (play_routes.rs, #335).
#[allow(clippy::too_many_arguments)]
pub fn think(m: &mut Player, leader: &Player, lead: &follow::Lead, mates: &[follow::Mate], slot: usize, heading: f32, dt: f32, target: Option<Vec3>,
             toward: Option<Vec3>, game: &Game, graph: Option<&mut bf_viewer::bf::nav::Graph>) {
    let mut graph = graph;
    if special_use::think(m, dt, graph.as_deref_mut()) {
        return;
    }
    if toggle_skill(m) {
        return;
    }
    // (#329) GOAL_HEAL_SAFE on top through its toggle path, after the toggle: its update does the use (play_heal.rs
    // `machine`, before this), and it neither moves nor fires
    if heal::holds(m) {
        hold(m);
        return;
    }
    if let Some(personality) = turret_personality(m, game) {
        if turret_contacts::squad_goal(m, personality, game, None, dt) {
            return;
        }
    } else {
        // (#619: a dummy that follows runs no goal of EVT_TURRET's; one it ran as a fighter ends)
        turret_contacts::let_go(m);
    }
    // (#569) the attack check's burst gate, FUN_00024950, by the squad's stand-in for the attack goal its mode would run
    // (play_vary.rs `stand_in`, Reloaded's own: Stand Ground fires always, Move To on the type's 3 s / 2 s, Cover Me and Fire
    // At Will in windows drawn from the mode's personality with 2 s pauses); a target it refuses is turned to, not fired at
    let label = unit_name(m);
    let (target, toward) = vary::stand_in(m, game, target, toward, &label, dt);
    match m.command.mode {
        Mode::Guard => guard(m, dt, target, toward),
        Mode::MoveOut => move_out(m, dt, target, toward, graph),
        _ => {
            // (#678: a mate on its way to a door of the player's hummer runs there in place of its follow, play_vehicle_boarding.rs)
            if vehicle_boarding::walk(m, dt, target, toward, graph.as_deref_mut()) {
                return;
            }
            let pauses = pauses(m, game);
            squad_ai(m, leader, lead, mates, slot, heading, dt, target, toward, &pauses, graph);
        }
    }
}

/// What `order_goal` ran for a joined member this frame, so that its brain draws the aim's miss
/// (play_brain.rs `aim`, FUN_00024c00) on the shots of the mode's goal alone (#643's review).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum OrderGoal {
    /// nothing: FOLLOW or WINGMAN, whose follow the brain runs (its base goal GOAL_WINGMAN_FOLLOW)
    Follow,
    /// EVT_TURRET's GOAL_ATTACK_GUARD on a hostile turret (play_turret_contacts.rs `squad_goal`),
    /// which sets the point it fires at itself, the turret's sphere centre: the brain leaves it as
    /// it is, as it does after its follow's turret goal, and as the four's `think` does
    Turret,
    /// GUARD's hold (`guard`) or MOVE_OUT's walk to the point (`move_out`), firing at the brain's
    /// target as the burst gate leaves it (play_vary.rs `stand_in`, #569): the brain aims those shots,
    /// as it aims its follow's
    Mode(Option<Vec3>),
}

/// The goal of Stand Ground or Move To for a joined member `m` (#643: the tutorial's marines),
/// which its level brain's follower branch runs in place of its follow (play_brain.rs `think`,
/// after the brain's timers and an ai-trigger's goals): in GUARD the hold (`guard`), in MOVE_OUT
/// the walk to the point (`move_out`), firing at `target` and turning to `toward` as `gate` left
/// them, the route over `graph` as the four's (`OrderGoal::Mode`, with the target the burst gate let it fire at, #569: the
/// brain aims the shots after it). EVT_TURRET's GOAL_ATTACK_GUARD on a hostile turret comes first (`OrderGoal::Turret`), by
/// the mode's personality as `think` draws it (`personality_of`: the guard personality h_155e52d6
/// has the entry, the moveout one h_0f69b8b2 none); `label` the brain's, for its log.
/// `OrderGoal::Follow` in FOLLOW and WINGMAN, whose follow the brain runs as before.
///
/// The game draws the base goal of the brain's mode from the mode's personality (FUN_00018040's
/// FUN_0001a4e0). The brain's set-up gives a squad brain's modes its placement's personalities,
/// the character type's own where the placement names none (FUN_00017b60's squad branch through
/// FUN_00018390). The five marines' placements in the tutorial
/// (decompiled/xml/tutorial/levels-tutorial.xml) name all six modes' personalities, move-out's
/// too (`h_fe3a37b0="h_0f69b8b2"`), and each is the one their squad type's `<ai>` names
/// (objecttypes-tutorial.xml: follow h_169b2725, guard h_155e52d6, wingman h_ebe6044c, moveout
/// h_0f69b8b2): the fallback is never reached for them, and the type's personality that
/// `personality_of` reads is the game's for every mode. (Reloaded's `PlacementAi::personalities`
/// keeps the first five and doesn't read move-out's.)
pub(super) fn order_goal(m: &mut Player, dt: f32, target: Option<Vec3>, toward: Option<Vec3>, game: &Game, label: &str,
                         graph: Option<&mut bf_viewer::bf::nav::Graph>) -> OrderGoal {
    if !matches!(m.command.mode, Mode::Guard | Mode::MoveOut) {
        return OrderGoal::Follow;
    }
    if turret_contacts::squad_goal(m, personality_of(m, game), game, Some(label), dt) {
        return OrderGoal::Turret;
    }
    // (#569: the burst gate by the squad's stand-in, as the four's `think` asks it)
    let (target, toward) = vary::stand_in(m, game, target, toward, label, dt);
    match m.command.mode {
        Mode::Guard => guard(m, dt, target, toward),
        _ => move_out(m, dt, target, toward, graph),
    }
    OrderGoal::Mode(target)
}

/// GUARD (Stand Ground): GOAL_IDLE_VARY where it stands, its one pause PAUSE_CROUCH (the guard
/// personality h_155e52d6's EVT_IDLE_VARY_DATA: 15 s, drawn again): it kneels GUARD_KNEEL after
/// the mode change and stays down (Brutus stands, as in the follow: play.rs `squad_ai`); one
/// kneeling already (in the follow's crouch pause, or the controlled character left crouched in
/// the hand-over's far case) stays down, its pause carried into the crouch, keeping the way it
/// faces. ENEMY_SEEN draws GOAL_ATTACK_GUARD_AND_COVER: it fires from where it is once
/// combat is allowed (`gate`). Its personality takes no dodge (EVT_DAMAGED_BY_PC and
/// EVT_SHOT_BLOCKED_BY_FRIEND have negative priorities there): it doesn't step out of the
/// leader's line of fire nor sidestep his hits.
fn guard(m: &mut Player, dt: f32, target: Option<Vec3>, toward: Option<Vec3>) {
    m.move_input = Vec2::ZERO;
    m.sprint = false;
    m.walk = false;
    m.router.asked = 1;
    m.jump_pressed = false;
    m.dodge_pressed = false;
    m.dodge_request = None;
    m.still_time += dt;
    m.idle_pause = GOAL_PAUSE_CROUCH;
    m.crouch_wanted = m.data_slot() != 0 && (m.crouch_wanted || m.command.since >= GUARD_KNEEL);
    // (its own way: its "camera" along its facing, level)
    m.cam_yaw = m.yaw;
    m.cam_pitch = 0.0;
    m.face_yaw = Some(m.yaw);
    let turned = target.is_none() && toward.is_some_and(|p| face_toward(m, p));
    m.aim = target.is_some() || turned;
    ai_fire(m, target);
    m.switch_pressed = false;
    m.reload_pressed = false;
    m.throw_held = false;
    m.next_surface = false;
}

/// The Squad Command menu's Toggle Ability to `u` (FUN_000c1280's order 5 for a member with a
/// brain, 0xc1591): GOAL_TOGGLE_COMBAT_SKILL (127) pushed by FUN_00024540 in its mode 2, on top of
/// the goal stack and started at once, over whatever the member was doing (#35 take18: Hawk's goal
/// 15 ATTACK_GUARD_AND_COVER, then 127 from the order to the switch, then 15 again). Its start
/// (0x36e80, the goal holder's vtable +0x688, which the goal table FUN_00012b40 gives goal 127)
/// keeps the skill's state (`Command::toggle`: its on flag with an owner, brain+0x3c4 bit 6) and,
/// for a skill whose toggle wants its character standing (its +0x11c, `skills::
/// stands_to_toggle`: Tex's and Flint's), has the brain stand (0x3f0e0 with 0 clears brain+0x3cc,
/// the crouch wanted: `crouch_wanted`). Its other branch, for a skill whose +0x10c says it needs
/// the brain's target (its position kept at skill+0xc, the start refused when 0x34b20 says so
/// within 20 m; read no further), is none of the four skills' (0x20e200) but the effect skills'
/// (`skills::attack_skill`: the Orbital Beam of a Confed Marine in a test map's squad slot, #200):
/// the demo's brain gives no target point for it yet, so the goal is refused for them, as the
/// game's start refuses one without a target (the allies' AI is #26 / #131). No mode change and no
/// lines (FUN_000c1630 is for orders 0-3). The dead, those out of the world and a type without a
/// skill take none (the selection refuses the dead, FUN_000c8470; the four always have one). A
/// second order while one runs keeps the state again. `now`: the log's clock. True when pushed.
pub fn toggle_ability(u: &mut Player, now: f32) -> bool {
    if u.dead || u.absent || !u.in_squad() || u.skill.kind.is_none() {
        return false;
    }
    if skills::attack_skill(u) {
        if log_level() > 0 || std::env::var("BF_SKILL_LOG").is_ok() {
            println!("t={now:.2} order {}: GOAL_TOGGLE_COMBAT_SKILL (127) refused: an attack skill, whose target the demo's AI doesn't give it",
                     unit_name(u));
        }
        return false;
    }
    u.command.toggle = Some(u.skill.on);
    // (its first refusal will be logged: `Skill::told`)
    u.skill.told = false;
    let stands = skills::stands_to_toggle(u);
    if stands {
        u.crouch_wanted = false;
    }
    if log_level() > 0 || std::env::var("BF_SKILL_LOG").is_ok() {
        println!("t={now:.2} order {}: GOAL_TOGGLE_COMBAT_SKILL (127) pushed, the skill {}{}", unit_name(u), if u.skill.on { "on" } else { "off" },
                 if stands { ", standing up first" } else { "" });
    }
    true
}

/// GOAL_TOGGLE_COMBAT_SKILL's update (0x36f60, the goal holder's vtable +0x690), each frame its goal
/// is on top of `m`'s stack (`Command::toggle`): what it decides and sends; the member's standing
/// meanwhile is `toggle_skill`'s, or a test hook's that holds it where it is (play.rs runs this
/// for such a member too: BF_TEST_HOSTILE's Hawk, BF_TEST_TARGET's). True while it runs. In the
/// code's order:
///  - the skill's +0x118 would send the toggle and end it: no for the four (0x20e200);
///  - a skill that wants its character standing (+0x11c, Tex's, Flint's) waits while the character
///    kneels or crouch-walks (char+0x1f8, motion states 6 and 7: `Action::Crouched`), sending
///    nothing, for the stand-up its start asked for;
///  - the skill's state not the one its start kept: done (it returns 2 and the machine pops it;
///    the mode's goal goes on this frame);
///  - else CT_TOGGLE_SPECIAL, the command V sends (the character's vtable +0x15c with 8:
///    `Skill::ordered`), every frame until the skill has switched: a toggle refused (Tex's or
///    Hawk's clip under way, a reload, under 10% to switch on: the member stands until its stamina
///    is back to it) is asked again. No time limit was found (the push's -1.0 at the goal
///    record's +0x8c, read nowhere traced): inferred. So a refusal that lasts holds the member
///    for as long, till an order changes its mode or the player takes it: Tex with no gun in his
///    other weapon slot, or none with rounds after his top-up from the reserve; Flint with the
///    clip in hand empty and nothing to reload it from. The first refusal's reason is logged
///    (`Skill::told`).
///
/// The AI doesn't run while the game is paused, nor this: the menu pushes it as the order is given
/// and its fade-out holds the game 0.3 s more, so the first command comes as the game runs again
/// (#35 take18: goal 127 from 7.09 s, the order at 7.0; Hawk stealthed at 8.30, the fade and her
/// clip's 0.83 s event after it).
pub fn toggle_goal(m: &mut Player) -> bool {
    let Some(kept) = m.command.toggle else { return false };
    if paused() {
        return true;
    }
    let waits = skills::stands_to_toggle(m) && matches!(m.action, Action::Crouched);
    if !waits && m.skill.on != kept {
        m.command.toggle = None;
        if log_level() > 0 || std::env::var("BF_SKILL_LOG").is_ok() {
            println!("t={:.2} order {}: GOAL_TOGGLE_COMBAT_SKILL done, the skill {}", m.sim_time, unit_name(m), if m.skill.on { "on" } else { "off" });
        }
        return false;
    }
    if !waits {
        m.skill.ordered = true;
    }
    true
}

/// GOAL_TOGGLE_COMBAT_SKILL in an AI member's frame (`toggle_goal`): the goal machine
/// (FUN_000377b0) runs the top goal alone, and this one neither moves nor fires, so while it runs
/// the member stands where it is (`hold`), kneeling still if it knelt (take18's Hawk: motion state
/// 6 from the order to the switch), its mode's goal waiting under it. True while it runs.
fn toggle_skill(m: &mut Player) -> bool {
    if !toggle_goal(m) {
        return false;
    }
    hold(m);
    true
}

/// A goal that neither moves nor fires (GOAL_TOGGLE_COMBAT_SKILL's, GOAL_SPECIAL's while its use
/// runs: play_special_use.rs, #145): no move, no fire, the posture as it is (`crouch_wanted` left),
/// facing as it faces; the idle pause's clock left where the mode's goal had it.
pub(super) fn hold(m: &mut Player) {
    m.move_input = Vec2::ZERO;
    m.sprint = false;
    m.walk = false;
    m.router.asked = 1;
    m.jump_pressed = false;
    m.dodge_pressed = false;
    m.dodge_request = None;
    m.cam_yaw = m.yaw;
    m.cam_pitch = 0.0;
    m.face_yaw = Some(m.yaw);
    m.aim = false;
    ai_fire(m, None);
    m.switch_pressed = false;
    m.reload_pressed = false;
    m.throw_held = false;
    m.next_surface = false;
}

/// MOVE_OUT (Move To): GOAL_MOVE_OUT's walk to the point (its start 0x45d00, its update
/// FUN_00045fa0), on a route (play_routes.rs `move_out`, #335: over the level's world points to
/// the cursor's point, at 2 m; the route round a friend in the way and the 2 s stuck handling are
/// the AI update's, before this) at the dash (FUN_0004d970 mode 4), or at the run while a contact's
/// sight ray is clear (`RUN_MODE`, #924), slowed near the route's end and
/// at its corners (FUN_0004d840, play_routes.rs `pace_near`), steered through the AI's avoidance
/// (#344, play_avoid.rs). (The game runs
/// instead while brain+0x3c4 bit 10 is set: the character inside one of the level record's +0x114
/// prisms, FUN_0004cb60 / FUN_000e6e00; what those volumes are isn't read, so the demo dashes but
/// under BF_TEST_PRISM. The leads read the bit as "an enemy known": it isn't.) At the route's end
/// it's GUARD (the full mode change) and says e635ecc6. With no route to the point it stands, in
/// MOVE_OUT (the update's empty route: FUN_00045fa0 asks for mode 1, a stand). Not on into a
/// liquid that burns (play_liquids.rs, the routes' safety net, as the follow). ENEMY_SEEN draws
/// GOAL_ATTACK_MOVE_OUT: the same walk, firing once combat is allowed; its view turns to its way,
/// not to the target (FUN_00019ed0, #363), so it runs facing its way with the gun on the target by
/// the upper body (play_avoid.rs `pick`; until #363 it walked facing the target). Without
/// a point (none given) the route is to its own point: it's there, GUARD at once. Without a
/// level's points (the test map) the walk is straight, given up when it stalls (STALL_TIME), and so is what a made map's graph has no
/// way over (#720, `routes::move_out`). The log says it reaches the place only where it does (`routes::is_there`).
fn move_out(m: &mut Player, dt: f32, target: Option<Vec3>, toward: Option<Vec3>, graph: Option<&mut bf_viewer::bf::nav::Graph>) {
    let now = m.sim_time;
    let here = m.position;
    let point = m.command.point;
    let dist = point.map_or(0.0, |p| p.xz().distance(here.xz()));
    let mut graph = graph;
    let routed = graph.as_deref_mut().and_then(|g| routes::move_out(m, g, point));
    let on_route = routed.is_some();
    let way = match routed {
        Some(way) => {
            // (a straight walk after it counts from there)
            (m.command.best, m.command.stalled, m.command.straight) = (f32::MAX, 0.0, m.command.since);
            way
        }
        None => {
            // (the walk's progress: given up after STALL_TIME s without coming closer)
            if dist < m.command.best - STALL_PROGRESS {
                (m.command.best, m.command.stalled) = (dist, 0.0);
            } else if m.command.since - m.command.straight > STALL_GRACE {
                m.command.stalled += dt;
            }
            match point {
                Some(p) if dist >= MOVE_OUT_ARRIVE && m.command.stalled < STALL_TIME => routes::Way::Go { target: p, along: dist },
                Some(_) if dist >= MOVE_OUT_ARRIVE => {
                    arrive(m, now, "stalls short of", dist);
                    guard(m, dt, target, toward);
                    return;
                }
                _ => routes::Way::There,
            }
        }
    };
    let to = match way {
        routes::Way::There => {
            // (on a made map only where it is there: not on the bridge over it, #720)
            let why = point.map_or("has no", |p| if m.router.made.is_none() || routes::is_there(m, p) { "reaches" } else { "stops short of" });
            arrive(m, now, why, dist);
            guard(m, dt, target, toward);
            return;
        }
        routes::Way::Stand => None,
        routes::Way::Go { target, .. } => Some(target),
    };
    // (its pace near its way's end: FUN_0004d840 on the route, `pace_near`; the straight walk's end without one, `pace_to`)
    let g = graph.as_deref().filter(|_| on_route);
    // (its move: the run while a contact is in sight, FUN_00045990 and FUN_00045fa0, so the gun is up for the attack check)
    let mode = if m.sensor.any_ray_clear() { RUN_MODE } else { MOVE_OUT_MODE };
    dash_to(m, to, mode, |m| match (g, point) {
        (Some(g), _) => routes::pace_near(m, g),
        (None, Some(p)) => routes::pace_to(m, p),
        _ => {}
    }, dt, target, toward);
}

/// MOVE_OUT's run (`move_out`, FUN_00045fa0) toward `to` (the steering target: its route's, or the point on the test map's straight walk;
/// None stands) asking for the move `mode` (FUN_0004d970's: `MOVE_OUT_MODE` or `RUN_MODE`), firing at `target` and turning to `toward`
/// as `gate` left them. `near` is the pace near its way's end (FUN_0004d840:
/// `routes::pace_near` on a route, `routes::pace_to` on a straight walk), run only while it has a way to go. Since #678 a squad mate's run to
/// a door of the player's hummer is the same run (play_vehicle_boarding.rs `walk`).
pub(super) fn dash_to(m: &mut Player, to: Option<Vec3>, mode: i32, near: impl FnOnce(&mut Player), dt: f32, target: Option<Vec3>,
                      toward: Option<Vec3>) {
    m.jump_pressed = false;
    m.dodge_pressed = false;
    m.dodge_request = None;
    m.still_time = 0.0;
    m.idle_pause = 0;
    m.idle_left = 0.0;
    m.crouch_wanted = false;
    // its aim: its own view, which turns toward its way (FUN_00019ed0, `view_turn`, #363: its
    // motion is picked against it, play_avoid.rs `pick`), or the target's or a contact's (the gun on
    // it by the upper body as it runs on its way); the step's move is in its "camera"'s frame, so
    // it's made after the fire's turn. Its way: the steering target through the AI's avoidance
    // (#344, play_avoid.rs `steer`, FUN_000255d0 as MOVE_OUT calls it at 0x45cb6); then its pace
    // (FUN_0004d970 as FUN_00045fa0 calls it: `mode` asked, the dash or the run, and with its fifth
    // argument set FUN_0004d840 near the route's end or a corner, `pace_near`); its heading, the last frame's
    // move, turned toward its way at most 200 degrees a second (FUN_00019af0, `move_turn`), sized by
    // the lower of the move asked and the level
    let dir = to.map(|t| avoid::steer(m, t).0);
    m.router.asked = mode;
    if dir.is_some() {
        near(m);
    }
    let asked = m.router.asked;
    let size = avoid::move_size(asked.min(m.router.cap));
    if let Some(d) = dir {
        avoid::view_turn(m, d, size, dt);
    }
    let way = dir.map_or(Vec2::ZERO, |d| avoid::move_turn(m, d, size, dt));
    if let Some(v) = m.router.avoid.view.filter(|v| v.turned) {
        m.cam_yaw = v.yaw;
    }
    m.cam_pitch = 0.0;
    m.face_yaw = Some(m.cam_yaw);
    let turned = target.is_none() && toward.is_some_and(|p| face_toward(m, p));
    m.aim = target.is_some() || turned;
    ai_fire(m, target);
    let held = to.is_none() || routes::shore(m, way, dt);
    if held {
        m.move_input = Vec2::ZERO;
        m.sprint = false;
        m.walk = false;
        m.router.asked = 1;
        // (no move this frame: no direction or move kept for the next one's turn, no view of its
        // own)
        m.router.avoid.stand();
    } else {
        m.move_input = camera_input(m.cam_yaw, way);
        routes::pace(m, asked);
    }
    m.switch_pressed = false;
    m.reload_pressed = false;
    m.throw_held = false;
    m.next_surface = false;
}

/// MOVE_OUT's end (FUN_00045fa0's tail, and its failed walk at 0x46256): the point given up
/// (brain+0x8ac = 0), GUARD by the full mode change, and the line e635ecc6 asked of the chatter
/// gate (play_chatter.rs `say`). `why` and `dist` for the log, which says of one short of its place on a made map how far over or
/// under it it is (#720): the place may be on a roof.
fn arrive(m: &mut Player, now: f32, why: &str, dist: f32) {
    if log_level() > 0 {
        let up = m.command.point.map_or(0.0, |p| p.y - m.position.y - GROUND);
        let high = if why != "stops short of" { String::new() } else { format!(" and {:.1} m {} it", up.abs(), if up > 0.0 { "under" } else { "over" }) };
        println!("t={now:.2} order {}: {why} the Move To point ({dist:.1} m off{high}, at ({:.1}, {:.1})): GUARD, asks e635ecc6", unit_name(m), m.position.x,
                 m.position.z);
    }
    set(m, Mode::Guard, None);
    m.command.point = None;
    chatter::say(m, LINE_ARRIVED);
}

/// `u`'s mode set to `mode` (`Command::set_mode`, FUN_00018040) and, when it changed, its goals
/// with it: the follow's or the walk's state and the pause under way dropped (the goal stack
/// emptied, the base goal drawn again), so it stands up and goes, but a kneel carries into GUARD's
/// own. True when it changed.
fn set(u: &mut Player, mode: Mode, point: Option<Vec3>) -> bool {
    let kneeling = u.crouch_wanted;
    if !u.command.set_mode(mode, point) {
        return false;
    }
    // (the goal's route goes with it: play_routes.rs, at the next AI update; the follow's goal
    // starts again, play_follow.rs)
    (u.router.stale, u.router.straight) = (true, None);
    u.follow.restart();
    u.still_time = 0.0;
    u.idle_pause = 0;
    u.idle_left = 0.0;
    u.crouch_wanted = kneeling && u.command.mode == Mode::Guard;
    true
}

/// An order to `u` (FUN_000c1280's part for one member with a brain, orders 0-3: Stand Ground
/// GUARD, Fire At Will WINGMAN, Cover Me FOLLOW, Move To MOVE_OUT with its point): the ordering
/// player's character becomes its leader (FUN_0005bda0: in the demo every member follows the
/// controlled character already), then the mode change, skipped for a mode it has (the menu's
/// `!=` tests for 0-2; MOVE_OUT goes through to the new point). A dead member takes none: the
/// selection refuses it (FUN_000c8470: none or dead, char+0x70 bit 0, or held by another player's
/// controller, or not in slots 1-4 of the squad list), and the demo also passes over one out of
/// the world (`Player::absent`). `now`: the log's clock. True when the mode changed.
pub fn order(u: &mut Player, mode: Mode, point: Option<Vec3>, now: f32) -> bool {
    if u.dead || u.absent || !u.in_squad() {
        return false;
    }
    let was = (u.command.mode, u.command.allow);
    let changed = set(u, mode, point);
    if log_level() > 0 {
        let (g, name) = base_goal(u.command.mode);
        match changed {
            true => println!("t={now:.2} order {}: {} -> {} (goal {g} {name}), allow {:x} -> {:x}{}", unit_name(u), was.0.name(), u.command.mode.name(), was.1,
                             u.command.allow, point.map_or(String::new(), |p| format!(", to ({:.1}, {:.1}, {:.1})", p.x, p.y, p.z))),
            false => println!("t={now:.2} order {}: {} already: nothing changes (allow {:x})", unit_name(u), mode.name(), u.command.allow),
        }
    }
    changed
}

/// The squad's EVT_SQUAD_MATE_FIRING (FUN_0022f060 from the weapon's fire, 0x22f403, for a holder
/// of a squad type: FUN_00045530): each squad member, the controlled character among them, that
/// fired a round since the last frame (its `shots_fired` against `Command::rounds`) posts it to
/// every other squad member within that member's h_e3d8aeef (`TypeAi::mate_radius`, 3D). An AI
/// member's own running grant starts again at its shot (`Command::fired`). After the frame's
/// steps (play.rs `update_player`); the events are taken in the next `update`.
pub fn mate_firing(player: &mut Player, squad: &mut [Player], game: &Game) {
    let mut firers = vec![];
    for (k, u) in std::iter::once(&mut *player).chain(squad.iter_mut()).enumerate() {
        if u.shots_fired == u.command.rounds {
            continue;
        }
        u.command.rounds = u.shots_fired;
        if u.dead || !(u.in_squad() || u.brain.as_ref().is_some_and(|b| b.follows())) {
            continue;
        }
        if k > 0 {
            u.command.fired();
        }
        firers.push((u.who(), u.position));
    }
    for (who, at) in firers {
        for u in std::iter::once(&mut *player).chain(squad.iter_mut()) {
            if u.who() == who || u.dead || u.absent || !u.in_squad() {
                continue;
            }
            let r = game.character_type(u.kind).map_or(0.0, |t| t.ai.mate_radius);
            if u.position.distance(at) < r {
                u.command.post(EVT_SQUAD_MATE_FIRING);
            }
        }
    }
}

/// What a hand-over decided (FUN_0005cc20), for the lines it says (play_chatter.rs
/// `hand_over`): whether the one taken is more than HAND_OVER_FAR m from the one left, and the
/// members that case re-ordered, those set to GUARD (`held`) and those sent moving out to the
/// left one's place (`moved`), each in the squad's order (the demo's own: the game's is its
/// squad entries', which isn't read).
#[derive(Clone, Debug, Default)]
pub struct HandedOver {
    pub far: bool,
    pub held: Vec<Who>,
    pub moved: Vec<Who>,
}

/// The hand-over's re-order (FUN_0005cc20, from FUN_000c8f70 at the select widget's countdown):
/// with `old`, the character control leaves, more than HAND_OVER_FAR m from `squad[new]`, the one
/// it goes to, `old` is set to GUARD, and every other living member following it (the demo's AI
/// members all follow the controlled character) in FOLLOW or WINGMAN to GUARD within HOLD_NEAR m
/// of `old`'s world point (char+0x24c), else MOVE_OUT to it. Then they all follow the one taken (FUN_0005cbc0): the demo's AI follows the controlled
/// character anyway. Which members it re-ordered, for the lines (the one left says by its mode,
/// the members it re-ordered answer: play_chatter.rs `hand_over`). The world point is the one
/// left's own (play_routes.rs `Router::own_at`, #335), its place without one. A living character's
/// place is where its body is, in the air too, as the game's nodes are; a dead one's its place
/// (`body_at`). A joined member (#643, the tutorial's marines) is re-ordered as the four are: the
/// loop takes each squad member with a brain (its vtable +0xf4) whose leader is `old`
/// (FUN_0005bca0: the record's own, else the member a controller has, which `old` still is), in
/// mode 1 or 4, whatever its type; it holds or moves out by its mode (`order_goal`), where until
/// #643 its brain followed the one taken anyway.
pub fn hand_over(old: &mut Player, squad: &mut [Player], new: usize) -> HandedOver {
    let Some(taken) = squad.get(new) else { return HandedOver::default() };
    let apart = body_at(old).distance(body_at(taken));
    if apart <= HAND_OVER_FAR {
        return HandedOver::default();
    }
    let (now, at) = (old.sim_time, old.router.own_at.unwrap_or_else(|| body_at(old)));
    if log_level() > 0 {
        println!("t={now:.2} order: the hand-over from {} to {} is {apart:.1} m: over {HAND_OVER_FAR} m, {} stands its ground", unit_name(old),
                 unit_name(taken), unit_name(old));
    }
    order(old, Mode::Guard, None, now);
    let mut out = HandedOver { far: true, ..Default::default() };
    for (j, u) in squad.iter_mut().enumerate() {
        if j == new || u.dead || u.absent || !u.in_squad() || !matches!(u.command.mode, Mode::Follow | Mode::Wingman) {
            continue;
        }
        if u.position.xz().distance(at.xz()) <= HOLD_NEAR {
            order(u, Mode::Guard, None, now);
            out.held.push(u.who());
        } else {
            order(u, Mode::MoveOut, Some(at), now);
            out.moved.push(u.who());
        }
    }
    out
}

/// Where `u`'s body is, for the hand-over (`hand_over`): a living one's place raised by its height in
/// the air. An airborne character's place has the height of the floor under it and its height over
/// that floor apart (play.rs `update_player`), which past the edge of a map made with the map
/// editor's CREATE LEVEL is the void's, 1000 m down (#674, play_editor_edge.rs VOID_FLOOR): measured
/// from its place, a leader switched from as it fell there was the far case's 999 m away. The same
/// as its place on its feet. A dead one's is its place: its height stays as it was at its death (the
/// ground loop leaves the dead out), so one dead in a jump or a fall on a level would be measured
/// from where it died in the air and not from where it lay (#674's review: Tex dead in a 70 m fall on
/// sdm_e34, 68.0 m, the far case, where his place gave the near one). One dead in a fall past a
/// created map's edge has its height in its place already (play_editor_edge.rs `settle_body`).
fn body_at(u: &Player) -> Vec3 {
    match u.dead {
        true => u.position,
        false => u.position + Vec3::Y * u.height.max(0.0),
    }
}

/// The one control has gone to (`u`, the controlled character now): its goals popped
/// (FUN_0008a720 -> FUN_00018150: a Toggle Ability's goal still on goes, the skill as it is), and
/// set from MOVE_OUT to GUARD (FUN_000c8e80, after FUN_0008a720 passes control), so it holds where
/// it's left. A joined member's brain (#265) is parked (`Player::parked`): FUN_0008a720's 0x129430
/// sets char+0x834 bit 3 and FUN_00129530 turns the brain off, so it acts on the character no more
/// until the player lets it go (`released`).
pub fn taken(u: &mut Player) {
    if let Some(b) = u.brain.take() {
        u.parked = Some(b);
    }
    u.command.toggle = None;
    // (#329: a heal goal with them; the heal record stays, play_heal.rs `taken`)
    heal::taken(u);
    // (its goals popped: the route goes too, play_routes.rs, and the follow's claim)
    u.router.stale = true;
    u.follow.restart();
    // (its speed record put back to 1.0 and off, the factor with it: FUN_00018150 at 0x181d3 /
    // 0x181d9 and again for a squad brain at 0x18213 / 0x18219, and the brain's off update keeps
    // char+0x720 at 1.0, 0x1a2a5. The follow's 1.25 it carried as an AI member doesn't go with it
    // into a cutscene walk: #499, play_speed.rs `cutscene_factor`)
    u.follow.record = None;
    u.speed_boost = 1.0;
    if u.command.mode == Mode::MoveOut {
        let now = u.sim_time;
        order(u, Mode::Guard, None, now);
    }
}

/// The one control has left (`u`, an AI member now): its brain released (FUN_0008a720 ->
/// FUN_00018230), its mode kept and its allow flags set by it again (`Command::released`): left in
/// FOLLOW it holds fire until an event allows it (#33 take02). A joined member's brain (#265) is
/// back on (`taken` parked it; FUN_00018230 releases it with the mode kept, and sets the flags by
/// it for a squad brain, which the marines' is: FUN_00016ff0's bit 8), so its brain follows again,
/// or holds and moves out in GUARD and MOVE_OUT (`order_goal`), and since #643 its fire is held by
/// the flags as the four's is (`gate`) until an event's grant (`update`).
pub fn released(u: &mut Player) {
    if let Some(b) = u.parked.take() {
        u.brain = Some(b);
    }
    let was = u.command.allow;
    u.command.released();
    // (#329: no heal goal, no EVT_HEALTH_LOW from before; the heal record stays, play_heal.rs `released`)
    heal::released(u);
    // (a lit bottle isn't left in the hand of a member the AI plays: the press that puts it away,
    // the demo's own for the product owner's Molotov Mutant, #211, play_skills.rs `control_left`)
    skills::control_left(u);
    // (its brain takes up its mode's goal again: the follow from its start, play_follow.rs)
    u.follow.restart();
    if log_level() > 0 && was != u.command.allow {
        println!("t={:.2} order {}: left by the player in {}: allow {was:x} -> {:x}", u.sim_time, unit_name(u), u.command.mode.name(), u.command.allow);
    }
}

/// One BF_TEST_ORDER entry: who (None: everyone but the controlled character, the menu's
/// "everyone" selection), the mode, MOVE_OUT's point (x, z) and when (s). (As visible as
/// `test_orders`, which play_follow.rs orders its bookkeeping after.)
#[derive(Clone, Debug)]
pub(super) struct TestOrder {
    who: Option<String>,
    mode: Mode,
    point: Option<Vec2>,
    at: f32,
}

/// The mode a hook names: its PCMD_ number (0-5) or a name: `guard` / `stand` (Stand Ground),
/// `wingman` / `fire` (Fire At Will), `follow` / `cover` (Cover Me), `moveout` / `move` (Move
/// To), `freewill`, `formation`.
fn mode_named(s: &str) -> Option<Mode> {
    let s = s.trim().to_ascii_lowercase();
    if let Ok(n) = s.parse::<usize>() {
        return Mode::from_index(n);
    }
    Some(match s.as_str() {
        "guard" | "stand" | "standground" | "stand-ground" => Mode::Guard,
        "wingman" | "fire" | "fireatwill" | "fire-at-will" => Mode::Wingman,
        "follow" | "cover" | "coverme" | "cover-me" => Mode::Follow,
        "moveout" | "move" | "move-out" | "moveto" | "move-to" => Mode::MoveOut,
        "freewill" => Mode::Freewill,
        "formation" => Mode::Formation,
        _ => return None,
    })
}

/// BF_TEST_ORDER's entries (`test_orders`); a bad one is logged and skipped.
fn parse_orders(v: &str) -> Vec<TestOrder> {
    let mut out = vec![];
    for entry in v.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        let (body, at) = match entry.split_once('@') {
            Some((b, t)) => (b, t.trim().parse::<f32>().ok()),
            None => (entry, Some(1.0)),
        };
        let parts: Vec<&str> = body.split(',').map(str::trim).collect();
        let mode = parts.get(1).and_then(|m| mode_named(m));
        let xz: Vec<f32> = parts.iter().skip(2).filter_map(|x| x.parse::<f32>().ok()).collect();
        let point = (xz.len() >= 2).then(|| Vec2::new(xz[0], xz[1]));
        match (parts.first().filter(|w| !w.is_empty()), mode, at) {
            (Some(w), Some(mode), Some(at)) if mode != Mode::MoveOut || point.is_some() => {
                let who = (!w.eq_ignore_ascii_case("all")).then(|| w.to_string());
                out.push(TestOrder { who, mode, point, at });
            }
            _ => println!("BF_TEST_ORDER: \"{entry}\" isn't <member>,<mode>[,<x>,<z>][@<s>] (Move To needs its x, z): skipped"),
        }
    }
    out
}

/// BF_TEST_ORDER=<member>,<mode>[,<x>,<z>][@<s>][;...]: each order given at its time (s of the
/// controlled character's clock; 1 s without one) as the Squad Command menu gives it
/// (FUN_000c1280 through `order`), to `<member>` (0-3 or brutus / flint / hawk / tex as
/// BF_TEST_SELECT names one, `me` the controlled character, `all` every member but the
/// controlled character: a joined level character among them, by the slot it stands in, as the
/// menu's selection reaches it, #643) in `<mode>` (`mode_named`: guard, wingman, follow, moveout or 0-5);
/// Move To's point is x, z on the floor there. E.g. `BF_TEST_ORDER="all,fire@1;all,cover@3"`
/// (take12's Fire At Will, then Cover Me), `BF_TEST_ORDER=hawk,move,-70.8,-79.5@2` (take08's).
/// **This hook says no order line**: the menu's (`play_squad_menu.rs give`, FUN_000c1630, #320)
/// is said only by an order given through the menu, which BF_TEST_COMMAND drives. The follow's
/// walk line (play_brain.rs `Command::start_walk`) is the member's own, not the order's, so a
/// member says it after a Fire At Will given here too. The hook is read once, at the first
/// frame: each order with whether it's been given (a bad entry is logged that once).
pub(super) fn test_orders(mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut orders: Local<Option<Vec<(TestOrder, bool)>>>) {
    let orders = orders.get_or_insert_with(|| {
        std::env::var("BF_TEST_ORDER").map_or(vec![], |v| parse_orders(&v).into_iter().map(|o| (o, false)).collect())
    });
    let now = player.sim_time;
    let me = player.character;
    for (o, done) in orders.iter_mut() {
        if *done || now < o.at {
            continue;
        }
        *done = true;
        let slot = o.who.as_deref().map(|w| testsquad::slot_named(w, me));
        if slot.is_some_and(|s| s.is_none()) {
            println!("BF_TEST_ORDER: no squad member \"{}\": skipped", o.who.as_deref().unwrap_or(""));
            continue;
        }
        // (Move To's point: on the floor under 200 m there)
        let point = o.point.map(|p| Vec3::new(p.x, floor_y(p.x, p.y, 200.0, world::Body::Character), p.y));
        let player = &mut *player;
        let mut picked: Vec<&mut Player> = std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter(|u| {
            u.in_squad() && match slot {
                Some(s) => s == Some(u.character),
                None => u.character != me,
            }
        }).collect();
        // (in the squad list's slot order, as FUN_000c1280 walks its selection: the follow lists
        // take the members in it, play_follow.rs, #331)
        picked.sort_by_key(|u| squad_menu::SLOT_ORDER.iter().position(|&c| c == u.character).unwrap_or(SQUAD));
        for u in picked {
            order(u, o.mode, point, now);
        }
    }
}

/// BF_ORDER_LOG=2: ten times a second a row of the squad's state, as the takes' watch logs have
/// it (todo/33-squad-commands notes.md): each member's mode, base goal and allow flags, where it
/// is, its distance to the controlled character, and what it's doing (fire; dash, run, walk on
/// the move; standing, aim with the gun up and not firing, kneel or stand). `(you)` marks the
/// controlled character; the speed is over the time since the last row.
fn watch(player: Res<Player>, squad: Res<Squad>, mut last: Local<(f32, HashMap<usize, Vec2>)>) {
    if log_level() < 2 || player.sim_time < last.0 + 0.1 - 1e-4 {
        return;
    }
    let dt = (player.sim_time - last.0).max(1e-3);
    last.0 = player.sim_time;
    let mut row = |u: &Player, me: bool| {
        // (EVT_TURRET's GOAL_ATTACK_GUARD over the mode's goal while it runs, #540)
        let (g, name) = turret_contacts::watch_goal(u).unwrap_or_else(|| base_goal(u.command.mode));
        let speed = last.1.insert(u.character, u.position.xz()).map_or(0.0, |p| p.distance(u.position.xz()) / dt);
        let doing = if u.dead { "dead" } else if u.fire { "fire" } else if speed > 0.3 {
            if u.sprint { "dash" } else if u.walk { "walk" } else { "run" }
        } else if u.aim { "aim" } else if u.crouch_wanted { "kneel" } else { "stand" };
        format!("{}{} m{} g{g}{name} a{:x}{} ({:.1},{:.1}) d{:.1} {doing} {speed:.1}m/s", unit_name(u), if me { "(you)" } else { "" }, u.command.mode.index(),
                u.command.allow & (ALLOW_COMBAT | ALLOW_COVER), u.command.grant.map_or(String::new(), |t| format!(" grant {t:.1}")), u.position.x, u.position.z,
                u.position.distance(player.position))
    };
    let mut rows = vec![row(&player, true)];
    rows.extend(squad.0.iter().filter(|u| u.in_squad()).map(|u| row(u, false)));
    println!("t={:.2} watch | {}", player.sim_time, rows.join(" | "));
}

#[cfg(test)]
mod tests {
    use super::*;
    use brain::Command;

    /// A joined member's brain is parked while a player controls it (the game turns the brain off,
    /// FUN_00129530) and comes back when control passes on (#265); a member with none keeps none.
    #[test]
    fn a_joined_members_brain_is_parked_while_controlled() {
        let mut u = Player::new(2);
        u.joined = true;
        u.brain = Some(brain::Brain::bare(true));
        taken(&mut u);
        assert!(u.brain.is_none() && u.parked.is_some(), "parked");
        released(&mut u);
        assert!(u.brain.is_some() && u.parked.is_none(), "back");
        // (the four and the test map's members have none to park)
        let mut hawk = Player::new(2);
        taken(&mut hawk);
        released(&mut hawk);
        assert!(hawk.brain.is_none() && hawk.parked.is_none());
    }

    /// A fresh squad brain is in FOLLOW with combat allowed (the constructor's `| 3`: every take's
    /// fresh start reads a3), and Cover Me to it changes nothing (take11).
    #[test]
    fn a_fresh_member_fights_and_cover_me_changes_nothing() {
        let mut c = Command::default();
        assert_eq!(c.mode, Mode::Follow);
        assert!(c.may_fire());
        assert!(!c.set_mode(Mode::Follow, None));
        assert_eq!(c.allow, ALLOW_COMBAT | ALLOW_COVER);
    }

    /// Fire At Will sets both flags; Cover Me after it clears them (take12's a0), a grant allows
    /// combat for GRANT_TIME, its own shots start it again, and its running out clears it.
    #[test]
    fn cover_me_after_fire_at_will_holds_fire_until_granted() {
        let mut c = Command::default();
        assert!(c.set_mode(Mode::Wingman, None));
        assert_eq!(c.allow, ALLOW_COMBAT | ALLOW_COVER);
        assert!(c.set_mode(Mode::Follow, None));
        assert_eq!(c.allow, 0);
        assert!(!c.may_fire());
        // (a shot of its own with no grant running starts none)
        c.fired();
        assert!(c.grant.is_none());
        c.grant_combat();
        assert!(c.may_fire());
        assert!(!c.tick(6.0));
        c.fired();
        assert_eq!(c.grant, Some(brain::GRANT_TIME));
        assert!(!c.tick(9.9));
        assert!(c.may_fire());
        assert!(c.tick(0.2));
        assert!(!c.may_fire());
        assert!(c.grant.is_none());
    }

    /// In WINGMAN the grant's timer is stopped and running out never clears combat (FUN_0001afe0
    /// skips mode 4); FREEWILL becomes WINGMAN for a squad brain (FUN_00018040).
    #[test]
    fn wingman_keeps_combat_and_freewill_becomes_wingman() {
        let mut c = Command::default();
        c.set_mode(Mode::Guard, None);
        c.grant_combat();
        assert!(c.set_mode(Mode::Freewill, None));
        assert_eq!(c.mode, Mode::Wingman);
        assert!(c.grant.is_none());
        assert!(!c.tick(30.0));
        assert!(c.may_fire());
    }

    /// GUARD and MOVE_OUT clear the flags; MOVE_OUT is set again for each new point.
    #[test]
    fn move_out_takes_each_new_point() {
        let mut c = Command::default();
        let (a, b) = (Vec3::new(1.0, 0.0, 2.0), Vec3::new(5.0, 0.0, 6.0));
        assert!(c.set_mode(Mode::MoveOut, Some(a)));
        assert_eq!(c.allow, 0);
        assert!(c.set_mode(Mode::MoveOut, Some(b)));
        assert_eq!(c.point, Some(b));
        assert!(c.set_mode(Mode::Guard, None));
        assert!(!c.set_mode(Mode::Guard, None));
    }

    /// #924: Move To dashes while no contact's sight ray is clear and runs while one is (FUN_00045990 and FUN_00045fa0 ask FUN_0004d970
    /// for mode 4 or 3), so that a member's gun can come up at the run (`can_aim`) and it fires on its way, as take08's Hawk did.
    #[test]
    fn move_out_runs_while_a_contact_is_in_sight() {
        let mut m = Player::new(3);
        (m.command.mode, m.command.point) = (Mode::MoveOut, Some(Vec3::new(0.0, 0.0, -30.0)));
        let who = Who::Npc(0, 0);
        assert!(m.sensor.remember(who, Vec3::new(0.0, 1.0, -20.0)));
        for (clear, mode) in [(false, MOVE_OUT_MODE), (true, RUN_MODE), (false, MOVE_OUT_MODE)] {
            m.sensor.set_lines(who, clear, false);
            move_out(&mut m, 1.0 / 30.0, None, None, None);
            assert_eq!(m.router.asked, mode, "the contact's ray clear: {clear}");
        }
    }

    /// Events are queued by number for the next update.
    #[test]
    fn events_are_queued() {
        let mut c = Command::default();
        c.post(personality::EVT_DAMAGED);
        c.post(EVT_SQUAD_MATE_FIRING);
        c.post(99);
        assert_eq!(c.events, (1 << 13) | (1 << 44));
    }

    /// BF_TEST_ORDER's entries: a member or `all`, a mode by name or number, Move To's point, the
    /// time (1 s without one); Move To without its point is skipped.
    #[test]
    fn test_orders_parse() {
        let o = parse_orders("all,fire@4.5; hawk,move,-70.8,-79.5@25.5 ;flint,3;brutus,move@2;x");
        assert_eq!(o.len(), 3);
        assert!(o[0].who.is_none() && o[0].mode == Mode::Wingman && o[0].at == 4.5);
        assert_eq!(o[1].who.as_deref(), Some("hawk"));
        assert_eq!((o[1].mode, o[1].point, o[1].at), (Mode::MoveOut, Some(Vec2::new(-70.8, -79.5)), 25.5));
        assert_eq!((o[2].mode, o[2].at), (Mode::Guard, 1.0));
        assert_eq!(mode_named("cover"), Some(Mode::Follow));
        assert_eq!(mode_named("Stand"), Some(Mode::Guard));
        assert_eq!(mode_named("7"), None);
    }

    /// A member kneeling when it's set to GUARD stays down (no stand-up and kneel again); one
    /// standing kneels GUARD_KNEEL after the order; Brutus stays on his feet.
    #[test]
    fn stand_ground_keeps_a_kneel() {
        let dt = 1.0 / 15.0;
        let mut kneeling = Player::new(2);
        kneeling.crouch_wanted = true;
        assert!(set(&mut kneeling, Mode::Guard, None));
        guard(&mut kneeling, dt, None, None);
        assert!(kneeling.crouch_wanted);
        let mut standing = Player::new(2);
        assert!(set(&mut standing, Mode::Guard, None));
        guard(&mut standing, dt, None, None);
        assert!(!standing.crouch_wanted);
        standing.command.tick(GUARD_KNEEL);
        guard(&mut standing, dt, None, None);
        assert!(standing.crouch_wanted);
        let mut brutus = Player::new(0);
        brutus.crouch_wanted = true;
        set(&mut brutus, Mode::Guard, None);
        brutus.command.tick(GUARD_KNEEL);
        guard(&mut brutus, dt, None, None);
        assert!(!brutus.crouch_wanted);
    }

    /// The character the player leaves has its allow flags set by its mode again (FUN_00018230):
    /// FOLLOW's a3 goes a0 (take02), WINGMAN keeps both.
    #[test]
    fn a_member_left_by_the_player_has_its_flags_set_by_its_mode() {
        let mut c = Command::default();
        assert!(c.may_fire());
        c.released();
        assert_eq!(c.allow, 0);
        c.set_mode(Mode::Wingman, None);
        c.released();
        assert_eq!(c.allow, ALLOW_COMBAT | ALLOW_COVER);
    }

    /// The walk line is Fire At Will's alone and said once per order (FUN_00021b70's bit 0, state 9
    /// of the wingman follow, which FOLLOW's FUN_00020b10 can't reach: #343): a fresh brain, in
    /// FOLLOW, says nothing; Fire At Will (FUN_00018040, FUN_00018000) clears the bit, the control
    /// passing on from a member in WINGMAN does too (FUN_00018230), Cover Me and Stand Ground leave
    /// it.
    #[test]
    fn the_walk_line_is_said_once_per_fire_at_will() {
        let mut c = Command::default();
        assert!(!c.start_walk());
        c.set_mode(Mode::Guard, None);
        assert!(!c.start_walk());
        c.set_mode(Mode::Follow, None);
        assert!(!c.start_walk());
        c.set_mode(Mode::Wingman, None);
        assert!(c.start_walk());
        assert!(!c.start_walk());
        // (Fire At Will to one already in it changes nothing)
        assert!(!c.set_mode(Mode::Wingman, None));
        assert!(!c.start_walk());
        c.released();
        assert!(c.start_walk());
        assert!(!c.start_walk());
        // (Cover Me after it: no line, and the bit stays as it was)
        c.set_mode(Mode::Follow, None);
        assert!(!c.start_walk());
    }

    /// A squad member `character` with the skill of `skill_set` (CSKILL_: 1 Brutus, 2 Flint, 3 Tex,
    /// 4 Hawk), the campaign's rates.
    fn with_skill(character: usize, skill_set: i64) -> Player {
        let mut u = Player::new(character);
        let data = bf_viewer::bf::character::SkillData { skill_set, max_stamina: 100.0, cost: 2.0, recovery: 1.2, stamina_update: true, ..Default::default() };
        u.skill = skills::Skill::new(Some(&data), &bf_viewer::bf::character::CombatSkills::default());
        u
    }

    /// Toggle Ability (#333): the goal keeps the skill's state and sends the toggle every frame
    /// until it has switched, standing the member meanwhile; then it's done and the mode goes on,
    /// unchanged. A dead member or one without a skill takes none.
    #[test]
    fn toggle_ability_sends_until_the_skill_switches() {
        let mut brutus = with_skill(0, 1);
        brutus.move_input = Vec2::ONE;
        assert!(toggle_ability(&mut brutus, 0.0));
        assert_eq!(brutus.command.toggle, Some(false));
        for _ in 0..3 {
            assert!(toggle_skill(&mut brutus));
            assert!(std::mem::take(&mut brutus.skill.ordered), "the toggle sent every frame till it switches");
            assert_eq!(brutus.move_input, Vec2::ZERO);
        }
        // (play_skills.rs's step carries it out: on)
        brutus.skill.on = true;
        assert!(!toggle_skill(&mut brutus));
        assert!(!brutus.skill.ordered && brutus.command.toggle.is_none());
        assert_eq!(brutus.command.mode, Mode::Follow);
        // off again the same way, the state kept on
        assert!(toggle_ability(&mut brutus, 0.0));
        assert_eq!(brutus.command.toggle, Some(true));
        let mut dead = with_skill(2, 4);
        dead.dead = true;
        assert!(!toggle_ability(&mut dead, 0.0));
        let mut none = Player::new(1);
        assert!(!toggle_ability(&mut none, 0.0));
    }

    /// Tex's and Flint's skills want them standing (their +0x11c): the goal's start stands them up
    /// and its update sends nothing while they kneel; Brutus's and Hawk's leave the posture (take18's
    /// Hawk kneeling from the order to the switch).
    #[test]
    fn toggle_ability_stands_tex_and_flint_up_first() {
        for (character, skill_set, stands) in [(3, 3, true), (1, 2, true), (2, 4, false), (0, 1, false)] {
            let mut u = with_skill(character, skill_set);
            u.crouch_wanted = true;
            u.action = Action::Crouched;
            assert!(toggle_ability(&mut u, 0.0));
            assert_eq!(u.crouch_wanted, !stands, "{character}: the posture");
            assert!(toggle_skill(&mut u));
            assert_eq!(u.skill.ordered, !stands, "{character}: a command while kneeling");
            u.skill.ordered = false;
            u.action = Action::None;
            assert!(toggle_skill(&mut u));
            assert!(u.skill.ordered, "{character}: standing, the command");
        }
    }

    /// A member a test hook holds in place (play.rs: BF_TEST_HOSTILE's Hawk) runs the goal's
    /// command too, its standing left to the hook (#333's review); a new goal clears the told
    /// refusal.
    #[test]
    fn a_held_member_still_sends_the_goals_command() {
        let mut hawk = with_skill(2, 4);
        hawk.move_input = Vec2::ONE;
        hawk.skill.told = true;
        assert!(toggle_ability(&mut hawk, 0.0));
        assert!(!hawk.skill.told);
        assert!(toggle_goal(&mut hawk));
        assert!(hawk.skill.ordered);
        assert_eq!(hawk.move_input, Vec2::ONE, "the hook's hold, not the goal's");
    }

    /// The goal goes with the goal stack: a mode change (FUN_00039f00) or the player taking the
    /// member (FUN_00018150); an order to the mode it has keeps it (no change, no reset).
    #[test]
    fn toggle_ability_ends_with_the_goal_stack() {
        let mut u = with_skill(2, 4);
        toggle_ability(&mut u, 0.0);
        assert!(!set(&mut u, Mode::Follow, None));
        assert!(u.command.toggle.is_some());
        assert!(set(&mut u, Mode::Guard, None));
        assert!(u.command.toggle.is_none());
        toggle_ability(&mut u, 0.0);
        taken(&mut u);
        assert!(u.command.toggle.is_none());
    }

    /// #619: the personality EVT_TURRET's goal is drawn from. A squad member's is its mode's; a test map NPC that follows is
    /// None for a dummy (#364: it never fires) and, set to fight, answers by its type's FOLLOW personality when it is a squad
    /// type (the game's rule, FUN_00016ff0), else by its FREEWILL one: the placement's, else the type's.
    #[test]
    fn a_following_npc_answers_a_turret_by_follow_else_freewill_and_a_dummy_never() {
        use bf_viewer::bf::character_type::{CharacterType, TypeAi};
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let (freewill, follow, placed) = (0x1111_1111, 0x2222_2222, 0x3333_3333);
        // (a squad type, which names both, as the squad's four and the marines do, and one that isn't, with FREEWILL alone, as most
        // enemies' types: the game's brain runs FOLLOW for the first and FREEWILL for the second, FUN_00016ff0)
        let (both, alone) = (0x0abc_def0, 0x0abc_def1);
        let ai = |squad: bool, personalities: [u32; 6]| CharacterType { player_type: squad, ai: TypeAi { personalities, ..Default::default() }, ..Default::default() };
        game.character_types.insert(both, ai(true, [freewill, follow, 0, 0, 0, 0]));
        game.character_types.insert(alone, ai(false, [freewill, 0, 0, 0, 0, 0]));
        // (personality.xml has all three: FUN_00018390 looks a mode's up in it)
        for p in [freewill, follow, placed] {
            game.personalities.insert(p, Default::default());
        }
        let mut u = Player::new(0);
        u.kind = both;
        assert_eq!(turret_personality(&u, &game), Some(follow), "a squad member: its mode's, FOLLOW");
        u.command.mode = Mode::Wingman;
        assert_eq!(turret_personality(&u, &game), Some(freewill), "a member in a mode the type names nothing for: the type's FREEWILL (#712)");
        u.kind = alone;
        u.command.mode = Mode::Follow;
        assert_eq!(turret_personality(&u, &game), Some(freewill), "a campaign enemy's type in a slot, no FOLLOW: its FREEWILL (#712)");
        game.personalities.remove(&freewill);
        assert_eq!(turret_personality(&u, &game), Some(brain::DEFAULT_PERSONALITY), "a FREEWILL personality.xml lacks: `default`");
        game.personalities.insert(freewill, Default::default());
        u.kind = both;
        u.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: true });
        assert_eq!(turret_personality(&u, &game), Some(follow), "a follower set to fight, a squad type: FOLLOW's");
        u.enemy.personality = placed;
        assert_eq!(turret_personality(&u, &game), Some(follow), "a squad type's FOLLOW before a placement's FREEWILL");
        u.enemy.personality = 0;
        u.kind = alone;
        assert_eq!(turret_personality(&u, &game), Some(freewill), "not a squad type: its FREEWILL");
        u.enemy.personality = placed;
        assert_eq!(turret_personality(&u, &game), Some(placed), "the placement's FREEWILL before the type's");
        u.npc = Some(testtools::Npc { id: 1, fight: false, face: 0.0, follow: true });
        assert_eq!(turret_personality(&u, &game), None, "a dummy that follows: no goal");
        u.kind = both;
        assert_eq!(turret_personality(&u, &game), None, "whatever its type");
    }

    /// The hand-over measures where the two bodies are (`body_at`, #674): a living leader falling
    /// past the edge of a map made with CREATE LEVEL (control switched from it in the fall) has its
    /// place at the void floor's height (1000 m down, play_editor_edge.rs VOID_FLOOR), its height over
    /// it apart. 20 m under the floor and 20.6 m from the one taken, that's the near case, which
    /// re-orders no one (measured from its place it was 999 m: the far case's GUARD and MOVE_OUT to
    /// the void). 72.8 m off it's the far case.
    #[test]
    fn the_hand_over_measures_where_the_bodies_are() {
        let mut old = Player::new(2);
        old.position = Vec3::new(0.0, editor_edge::VOID_FLOOR - GROUND, -10.0);
        // (its feet 20 m under the floor's height, GROUND)
        old.height = (GROUND - 20.0) - old.position.y - GROUND;
        let mut squad = vec![Player::new(0)];
        squad[0].position = Vec3::new(0.0, 0.0, -5.0);
        let near = hand_over(&mut old, &mut squad, 0);
        assert!(!near.far && near.held.is_empty() && near.moved.is_empty(), "20.6 m between the bodies: the near case");
        assert_eq!(old.command.mode, Mode::Follow, "the one left keeps its mode");
        squad[0].position = Vec3::new(0.0, 0.0, 60.0);
        assert!(hand_over(&mut old, &mut squad, 0).far, "72.8 m between the bodies: the far case");
        assert_eq!(old.command.mode, Mode::Guard, "the one left stands its ground");
    }

    /// A dead leader's is its place (`body_at`, #674's review): its height stays as it was at its
    /// death, so one dead 33.4 m up in a fall on a level, 40 m from the one taken, is the near case
    /// (from where it died in the air it would be 52.1 m, the far case main never had). Over 50 m,
    /// the followers sent moving out go to its place, not to the air it died in.
    #[test]
    fn a_dead_leader_is_measured_from_its_place() {
        let mut old = Player::new(2);
        old.position = Vec3::new(0.0, 0.0, 0.0);
        old.height = 33.4;
        old.dead = true;
        let mut squad = vec![Player::new(0), Player::new(1)];
        squad[0].position = Vec3::new(0.0, 0.0, -40.0);
        squad[1].position = Vec3::new(20.0, 0.0, 0.0);
        let near = hand_over(&mut old, &mut squad, 0);
        assert!(!near.far && near.moved.is_empty(), "40 m from its place: the near case");
        assert_eq!(squad[1].command.mode, Mode::Follow, "the follower left as it was");
        squad[0].position = Vec3::new(0.0, 0.0, -60.0);
        let far = hand_over(&mut old, &mut squad, 0);
        assert!(far.far && far.moved == vec![squad[1].who()], "60 m: the far case, the follower 20 m off sent moving out");
        assert_eq!((squad[1].command.mode, squad[1].command.point), (Mode::MoveOut, Some(Vec3::ZERO)), "to the dead one's place");
    }

    /// A joined member (a level brain in the squad, #265's marines) as one of the four (#643).
    /// `brain`: whether its brain is on.
    fn marine(character: usize, brain: bool) -> Player {
        let mut u = Player::new(character);
        u.joined = true;
        u.brain = brain.then(|| brain::Brain::bare(true));
        u
    }

    /// #643: the far hand-over re-orders a joined member as it does the four (FUN_0005cc20 takes each
    /// member with a brain following the one left, whatever its type): one within 5 m of the one
    /// left holds there (GUARD), one farther moves out to it; one already in GUARD is left as it is.
    #[test]
    fn the_far_hand_over_reorders_a_joined_member() {
        let mut old = Player::new(3);
        let mut squad = vec![Player::new(1), marine(2, true), marine(0, true)];
        squad[0].position = Vec3::new(0.0, 0.0, 60.0);
        squad[1].position = Vec3::new(3.0, 0.0, 0.0);
        squad[2].position = Vec3::new(20.0, 0.0, 0.0);
        let far = hand_over(&mut old, &mut squad, 0);
        assert!(far.far);
        assert_eq!(far.held, vec![squad[1].who()], "the marine 3 m off holds");
        assert_eq!(far.moved, vec![squad[2].who()], "the marine 20 m off moves out");
        assert_eq!((squad[1].command.mode, squad[2].command.mode), (Mode::Guard, Mode::MoveOut));
        assert_eq!(squad[2].command.point, Some(Vec3::ZERO), "to the one left's place");
        let again = hand_over(&mut old, &mut squad, 0);
        assert!(again.held.is_empty() && again.moved.is_empty(), "GUARD and MOVE_OUT aren't followers: left as they are");
    }

    /// #643: a joined member holds its fire by its command's flags as the four do (FUN_00024f80's
    /// allow_combat test reads no type), where a level character outside the squad never does; left
    /// by the player in FOLLOW its brain is back and it holds fire (FUN_00018230's flags by the mode),
    /// until a grant.
    #[test]
    fn a_joined_member_holds_fire_by_its_command() {
        let mut u = marine(2, true);
        assert!(!holds_fire(&u), "fresh: FOLLOW with combat allowed (FUN_00016ff0's | 3)");
        taken(&mut u);
        released(&mut u);
        assert!(u.brain.is_some() && u.command.mode == Mode::Follow);
        assert!(holds_fire(&u), "left in FOLLOW: allow_combat cleared");
        let hips = Vec3::new(1.0, 1.0, 1.0);
        assert_eq!(gate(&u, Some(hips), None), (None, Some(hips)), "turned to the target, not firing");
        u.command.grant_combat();
        assert!(!holds_fire(&u), "a grant: it fires");
        // (a level character outside the squad keeps its own rule whatever its command says)
        let mut enemy = marine(2, true);
        enemy.joined = false;
        enemy.npc = Some(testtools::Npc { id: 0, fight: true, face: 0.0, follow: false });
        enemy.command.allow = 0;
        assert!(!holds_fire(&enemy));
    }

    /// #643: BF_TEST_ORDER's `all` reaches a joined member as the menu's selection does: everyone in
    /// the squad but the controlled character, in the squad list's order.
    #[test]
    fn test_orders_reach_a_joined_member() {
        let mut app = App::new();
        // (the hook is read from the environment at the system's first run; no other test sets it)
        std::env::set_var("BF_TEST_ORDER", "all,guard@0");
        app.insert_resource(Player::new(3)).insert_resource(Squad(vec![Player::new(1), marine(2, true), marine(0, true)]))
            .add_systems(Update, test_orders);
        app.update();
        std::env::remove_var("BF_TEST_ORDER");
        let modes: Vec<Mode> = app.world().resource::<Squad>().0.iter().map(|u| u.command.mode).collect();
        assert_eq!(modes, vec![Mode::Guard; 3]);
        assert_eq!(app.world().resource::<Player>().command.mode, Mode::Follow, "not the controlled character");
    }
}
