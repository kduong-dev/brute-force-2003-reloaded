//! A level's triggers (levels-<lvl>.xmb, #220): every element built on the game's trigger base,
//! read as data. `bf_play` runs them (src/bin/play_triggers.rs, viewer/docs/triggers/README.md).
//!
//! The base (its attribute parser FUN_001fedb0, constructor FUN_001fe080):
//!
//!   <router-trigger name enabled h_137926ff h_1eec0e75 h_f657f799 h_0a82e377 h_f090ebbb iD ...>
//!     <h_031cd9f5>                     the entries, in order
//!       <base Type signal action match-id h_170a9b80 h_f136d22d h_e2da3955/>
//!       <anim command wwit-debugging animation-archetype time-scale ..><base ../></anim>
//!       <calculator value><base ../></calculator>      <script command time-scale><base/></script>
//!     </h_031cd9f5>
//!     <h_e91cf6a8 objects="..."/>       its targets: the triggers it sends to (FUN_001ff0a0)
//!     <h_0884288c objects="..."/>       the editor's back-references, read and dropped
//!     <h_0b6b92ba objects="..."/>       its objects: what it listens to or acts on
//!     <transform>..</transform>         (detectors, spawn-triggers, sound-triggers ...)
//!
//! An element is a trigger when it carries the base's h_137926ff (all 500 of the tutorial's: 58
//! routers, 54 timers, 47 spawn-triggers, 27 plates, 14 proximity detectors ...). Its class is
//! its element's name (`Trigger::tag`); each class has its own vtable (0x395168-0x3967c8, the
//! parser at +0x14, the update at +0x1c, the signal handler at +0x60: code map, "Levels and
//! triggers").

use bevy::math::{Mat4, Vec3};

use super::bxml::{Element, Value};
use super::hash::h;

/// The game's trigger signals, TRIG_SIG_ (the name table 0x3bef5c, read whole for #28): what an
/// event carries (its +4) and what an entry answers.
pub mod sig {
    /// ENTER_DETECTOR: a detector's occupant has been inside 0.1 s (FUN_001f8db0)
    pub const ENTER_DETECTOR: i64 = 0;
    /// EXIT_DETECTOR: an occupant has been out of it 0.2 s
    pub const EXIT_DETECTOR: i64 = 1;
    /// TRUE: a calculator's or a gamevar-trigger's test held
    pub const TRUE: i64 = 2;
    /// FALSE: a calculator's or a gamevar-trigger's test failed
    pub const FALSE: i64 = 3;
    /// ENABLED: a trigger switched on, to its targets (FUN_001ff0f0)
    pub const ENABLED: i64 = 4;
    /// DISABLED: a trigger switched off, to its targets (FUN_001ff0f0, FUN_001feac0)
    pub const DISABLED: i64 = 5;
    /// DESTROYED: an object (a character's death, a spawn copy's) to its listeners
    pub const DESTROYED: i64 = 6;
    /// TIMER_PULSE: a timer ran out (0x2002f0)
    pub const TIMER_PULSE: i64 = 8;
    /// CALCULATOR: a calculator's test held (0x1ff5f0), before its TRUE
    pub const CALCULATOR: i64 = 10;
    /// USER_SIGNAL1: a trigger's USER_SIG1 action, or a cutscene script's "103, 1, <signal>"
    /// (leads §4.1). USER_SIGNAL2 follows it; 3-8 are 32-37 (USER_SIGNAL3)
    pub const USER_SIGNAL1: i64 = 11;
    /// USER_SIGNAL2: a trigger's USER_SIG2 action, or a cutscene script's
    pub const USER_SIGNAL2: i64 = 12;
    /// FIRST_UPDATE: each enabled trigger to itself on its first update (FUN_001fe660)
    pub const FIRST_UPDATE: i64 = 13;
    /// USE_OBJECT: a world button used (its h_eaf8a35b, 14 on every one; 0x163060)
    pub const USE_OBJECT: i64 = 14;
    /// PICKUP_OBJECT: a pickup taken, to its listeners
    pub const PICKUP_OBJECT: i64 = 15;
    /// EVENT_MATCH: an event-trigger's AI event seen (0x202dd0: the AI event passed on as this,
    /// #224)
    pub const EVENT_MATCH: i64 = 16;
    /// BEFORE_USE_OBJECT: a special use under way, to its object's listeners as its user faces the
    /// object (FUN_00120290's phase 2 at 0x1207c4: {iD 0, the user as the subject, data -1}), just
    /// before the start clip (#145: e13's uplink starts its scripted defence on it, m08_b's panel its
    /// clip and sound)
    pub const BEFORE_USE_OBJECT: i64 = 18;
    /// GOAL_FINISHED: a character's scripted goal (an ai-trigger's goal list record) ended by its
    /// timeout or its exit event (FUN_0003abe0 at 0x3ad36-0x3ad77: {iD the record's place in its
    /// list + 1, the character as the subject, data -1}, to the triggers listening to the character).
    /// No trigger in the data answers it (#428)
    pub const GOAL_FINISHED: i64 = 23;
    /// SPAWNED: a spawn copy, to its listeners as it appears (FUN_002096e0)
    pub const SPAWNED: i64 = 24;
    /// FINISHED: a sound-trigger's sound ended (#223), a menu-trigger's menu closed (its update
    /// 0x208430, #224)
    pub const FINISHED: i64 = 25;
    /// ANIM_START: an anim-trigger starts its clip forward (FUN_00204bb0), to its targets (the
    /// door sounds)
    pub const ANIM_START: i64 = 31;
    /// ANIM_BACK_START: an anim-trigger starts its clip backward (FUN_00204bb0), to its targets
    pub const ANIM_BACK_START: i64 = 49;
    /// ABORT_SPECIAL_USE: a special use cancelled during its countdown (FUN_00122870), to its
    /// object's listeners, the user as the subject (#145: e13's switches its ai-triggers back and
    /// stops its loop sound)
    pub const ABORT_SPECIAL_USE: i64 = 48;
    /// USER_SIGNAL3: the first of USER_SIGNAL3-8 (32-37), a trigger's USER_SIG3-8 actions
    pub const USER_SIGNAL3: i64 = 32;
    /// ENTER_DETECTOR_TO_SELF: to a detector's own handler, with each ENTER_DETECTOR it sends
    /// (FUN_001f8db0)
    pub const ENTER_TO_SELF: i64 = 39;
    /// EXIT_DETECTOR_TO_SELF: to a detector's own handler, with each EXIT_DETECTOR it sends
    pub const EXIT_TO_SELF: i64 = 40;
    /// VALUE_CHANGED: a gamevar-trigger's write changed its out operand (0x1fff6c), before its
    /// TRUE / FALSE
    pub const VALUE_CHANGED: i64 = 41;
    /// EMPTIED_DETECTOR: a detector's last occupant gone
    pub const EMPTIED_DETECTOR: i64 = 42;
    /// OPERATED: a spawn-trigger's copy made (FUN_002099e0), a menu-trigger's OPERATE (0x2082d0)
    /// and a message trigger's (0x2078e0)
    pub const OPERATED: i64 = 46;
    /// ENTER_DETECTOR_FIRST: the first occupant of an empty detector, with its ENTER_DETECTOR
    pub const ENTER_FIRST: i64 = 50;
    /// RESERVE_4EVT: an AI event (EVT_, the table 0x3bdb9c) about an object, to the event-triggers
    /// listening to it and to no other class (FUN_001fe440 picks the listeners of kind 0x1a: {iD 0,
    /// the object as the subject, data -1}, the event's number at +0x14)
    pub const AI_EVENT: i64 = 17;
    /// MENU_ACCEPT: a menu-trigger's menu taken with A (its callback's +0, 0x208530), #224
    pub const MENU_ACCEPT: i64 = 51;
    /// MENU_BACK_UP: the same menu's B (the callback's +4, 0x208570)
    pub const MENU_BACK_UP: i64 = 52;
    /// MENU_X_BUTTON: its X (the callback's +8, 0x2085b0)
    pub const MENU_X_BUTTON: i64 = 53;
    /// MENU_Y_BUTTON: its Y (the callback's +0xc, 0x2085f0, which then closes the menu)
    pub const MENU_Y_BUTTON: i64 = 54;

    /// The game's name of a signal (the TRIG_SIG_ table without its prefix: -1 INVALID, the
    /// data's "any"), for logs.
    pub fn name(s: i64) -> String {
        let n = match s {
            -1 => "INVALID", 0 => "ENTER_DETECTOR", 1 => "EXIT_DETECTOR", 2 => "TRUE", 3 => "FALSE", 4 => "ENABLED", 5 => "DISABLED",
            6 => "DESTROYED", 7 => "ALARM", 8 => "TIMER_PULSE", 9 => "DAMAGED", 10 => "CALCULATOR", 11 => "USER_SIGNAL1", 12 => "USER_SIGNAL2",
            13 => "FIRST_UPDATE", 14 => "USE_OBJECT", 15 => "PICKUP_OBJECT", 16 => "EVENT_MATCH", 17 => "RESERVE_4EVT", 18 => "BEFORE_USE_OBJECT",
            19 => "DEBUG_MENU", 20 => "DEBUG_RESERVE1", 21 => "DEBUG_RESERVE2", 22 => "CRASHED",
            23 => "GOAL_FINISHED", 24 => "SPAWNED", 25 => "FINISHED", 26 => "PC_RETICULE_TRACK", 27 => "PC_LOOKING_AT",
            28 => "ELEVATOR_CALL", 29 => "ELEVATOR_UP_FLOOR", 30 => "ELEVATOR_DN_FLOOR", 31 => "ANIM_START", 32 => "USER_SIGNAL3",
            33 => "USER_SIGNAL4", 34 => "USER_SIGNAL5", 35 => "USER_SIGNAL6", 36 => "USER_SIGNAL7", 37 => "USER_SIGNAL8",
            38 => "ANIM_END", 39 => "ENTER_DETECTOR_TO_SELF", 40 => "EXIT_DETECTOR_TO_SELF", 41 => "VALUE_CHANGED",
            42 => "EMPTIED_DETECTOR", 43 => "SPAWN_SQUAD_EXTRA1", 44 => "SPAWN_SQUAD_EXTRA2", 45 => "SPAWN_SQUAD_EXTRA3",
            46 => "OPERATED", 47 => "RECLONE_SQUAD", 48 => "ABORT_SPECIAL_USE", 49 => "ANIM_BACK_START", 50 => "ENTER_DETECTOR_FIRST",
            51 => "MENU_ACCEPT", 52 => "MENU_BACK_UP", 53 => "MENU_X_BUTTON", 54 => "MENU_Y_BUTTON",
            _ => return format!("signal {s}"),
        };
        n.to_string()
    }

    /// A signal by its number or its name (with or without "TRIG_SIG_", any case; "USER1" for
    /// USER_SIGNAL1), for the test hooks.
    pub fn parse(s: &str) -> Option<i64> {
        let s = s.trim();
        if let Ok(n) = s.parse::<i64>() {
            return Some(n);
        }
        let up = s.to_ascii_uppercase();
        let up = up.trim_start_matches("TRIG_SIG_");
        let up = match up.strip_prefix("USER").and_then(|n| n.parse::<i64>().ok()) {
            Some(n) => format!("USER_SIGNAL{n}"),
            None => up.to_string(),
        };
        (-1..64).find(|&k| name(k) == up)
    }
}

/// The game's trigger actions, TRIG_ACT_ (the name table 0x3bed0c, read whole for #28): what an
/// entry does.
pub mod act {
    /// OPERATE: the class's own action (a router passes the signal on, a timer starts, a
    /// spawn-trigger spawns, an anim-trigger plays its clip ...)
    pub const OPERATE: i64 = 1;
    /// ENABLE: the base's: on, ENABLED to the targets (FUN_001ff0f0)
    pub const ENABLE: i64 = 2;
    /// DISABLE: the base's: off, its DISABLED lost (FUN_001ff0f0)
    pub const DISABLE: i64 = 3;
    /// STOP: a sound-trigger's stop (0x206450, as STOP_SOUND), a dialog-trigger's (0x206d20, as
    /// STOP_DIALOG), a letterbox-trigger's (the bars out over its hide-duration, 0x207480; #222), a
    /// mover-trigger's (it stands where it is, FUN_002058c0; #747)
    pub const STOP: i64 = 4;
    /// TOGGLE_ENABLE: the base's: ENABLE when off, DISABLE when on (FUN_001ff0f0)
    pub const TOGGLE_ENABLE: i64 = 5;
    /// PLAY_SOUND: a sound-trigger plays its sound (0x206450, as OPERATE)
    pub const PLAY_SOUND: i64 = 6;
    /// STOP_SOUND: a sound-trigger stops it (its voice fading out)
    pub const STOP_SOUND: i64 = 7;
    /// PAUSE_SOUND: a sound-trigger pauses its voice and its clock
    pub const PAUSE_SOUND: i64 = 8;
    /// RESUME_SOUND: a sound-trigger resumes them
    pub const RESUME_SOUND: i64 = 9;
    /// PLAY_DIALOG: a sound-trigger queues its sound on the world's dialog queue; a
    /// dialog-trigger's character says its line (0x206d20, as OPERATE)
    pub const PLAY_DIALOG: i64 = 10;
    /// STOP_DIALOG: a sound-trigger's stop, a dialog-trigger's line stopped
    pub const STOP_DIALOG: i64 = 11;
    /// PAUSE_DIALOG: a dialog-trigger counts it and does nothing (0x206d20's table)
    pub const PAUSE_DIALOG: i64 = 12;
    /// RESUME_DIALOG: the same
    pub const RESUME_DIALOG: i64 = 13;
    /// INC_COUNTER: a calculator's counter + 1 (0x1ff5f0)
    pub const INC_COUNTER: i64 = 14;
    /// DEC_COUNTER: a calculator's counter - 1
    pub const DEC_COUNTER: i64 = 15;
    /// MODIFY_COUNTER: a calculator's counter + the entry's value
    pub const MODIFY_COUNTER: i64 = 16;
    /// SET_COUNTER_FROM_SIG_DATA: a calculator's counter set to the event's data
    pub const SET_COUNTER_FROM_SIG_DATA: i64 = 17;
    /// DISPLAY_TIMER: a timer's (by its name, the countdown shown); counted but doing nothing
    /// here (0x200190)
    pub const DISPLAY_TIMER: i64 = 26;
    /// UNDISPLAY_TIMER: a timer's (by its name, the countdown hidden); counted but doing nothing
    /// here
    pub const UNDISPLAY_TIMER: i64 = 27;
    /// TIMER_FULL_RESET: a timer's: stop and reload (0x200190)
    pub const TIMER_FULL_RESET: i64 = 28;
    /// RESET_COUNTDOWN_TIME: a timer's: reload, running on if it was
    pub const RESET_COUNTDOWN_TIME: i64 = 29;
    /// MOVE_FORWARD: a mover-trigger's mode 0, started (its handler FUN_002058c0: +0xa0 = action
    /// - 30, +0x98 = 1): toward its end once, then it stops. MOVE_FORWARD_LOOP (31) and
    /// MOVE_FORWARD_OSCILLATE (32) follow it; MOVE_BACKWARD (33), _LOOP (34) and _OSCILLATE (35)
    /// are the same three with its state turned over (#747)
    pub const MOVE_FORWARD: i64 = 30;
    /// MOVE_BACKWARD_OSCILLATE: the last of the mover's six (mode 5)
    pub const MOVE_BACKWARD_OSCILLATE: i64 = 35;
    /// SPAWN_RESET: a re-armable spawn-trigger armed again (0x209ac0)
    pub const SPAWN_RESET: i64 = 36;
    /// USER_SIG1: the first of USER_SIG1-8 (37-44): the base's, USER_SIGNAL1-8 to the targets
    pub const USER_SIG1: i64 = 37;
    /// USER_SIG8: the last of USER_SIG1-8
    pub const USER_SIG8: i64 = 44;

    /// The game's name of an action (the TRIG_ACT_ table without its prefix), for logs.
    pub fn name(a: i64) -> String {
        let n = match a {
            1 => "OPERATE", 2 => "ENABLE", 3 => "DISABLE", 4 => "STOP", 5 => "TOGGLE_ENABLE", 6 => "PLAY_SOUND", 7 => "STOP_SOUND",
            8 => "PAUSE_SOUND", 9 => "RESUME_SOUND", 10 => "PLAY_DIALOG", 11 => "STOP_DIALOG", 12 => "PAUSE_DIALOG", 13 => "RESUME_DIALOG",
            14 => "INC_COUNTER", 15 => "DEC_COUNTER", 16 => "MODIFY_COUNTER", 17 => "SET_COUNTER_FROM_SIG_DATA", 18 => "PLAY_MOVIE",
            19 => "STOP_MOVIE", 20 => "PAUSE_MOVIE", 21 => "UNPAUSE_MOVIE", 22 => "TOGGLE_PAUSE_MOVIE", 23 => "UP", 24 => "DOWN", 25 => "CALL",
            26 => "DISPLAY_TIMER", 27 => "UNDISPLAY_TIMER", 28 => "TIMER_FULL_RESET", 29 => "RESET_COUNTDOWN_TIME", 30 => "MOVE_FORWARD",
            31 => "MOVE_FORWARD_LOOP", 32 => "MOVE_FORWARD_OSCILLATE", 33 => "MOVE_BACKWARD", 34 => "MOVE_BACKWARD_LOOP",
            35 => "MOVE_BACKWARD_OSCILLATE", 36 => "SPAWN_RESET", 37 => "USER_SIG1", 38 => "USER_SIG2", 39 => "USER_SIG3", 40 => "USER_SIG4",
            41 => "USER_SIG5", 42 => "USER_SIG6", 43 => "USER_SIG7", 44 => "USER_SIG8", 45 => "RESERVE1", 46 => "RESERVE2", 47 => "LOOP_MOVIE",
            _ => return format!("action {a}"),
        };
        n.to_string()
    }
}

/// An entry's Type (the SH_ table, 0x3bf924): SH_ANIM, an anim-trigger's (its `<anim>`).
pub const SH_ANIM: i64 = 1;
/// An `<anim>` entry's play modes (wwit-debugging, the AM_ table 0x3bd41c): 3-5 play backward
/// (AM_BACKWARD, _LOOP, _OSCILLATE), 0-2 forward.
pub const AM_BACKWARD: i64 = 3;
/// AM_FORWARD (0): forward once; 1 and 2 are its loop and oscillate.
pub const AM_FORWARD: i64 = 0;
/// AM_FORWARD_LOOP (1): the clip plays forward and starts again at its end. The mode table
/// FUN_000cdc40 gives it the wrap 0xef2532de, which the clip player's end handling
/// (FUN_00233d40) restarts at the overshoot modulo the clip's length. 228 entries of the data
/// (the blade doors of m09, the fans and other props of e01, e16, e23, m03 and the tutorial).
pub const AM_FORWARD_LOOP: i64 = 1;
/// AM_BACKWARD_LOOP (4): the same wrap with the backward flag (FUN_000cdc40; 3-5 play backward,
/// FUN_00233f80 samples the clip at its length less the time). One entry in the data (e23's).
pub const AM_BACKWARD_LOOP: i64 = 4;
/// An `<anim>` entry's command AC_PLAY (the AC_ table 0x3bd3c4), one of the two FUN_00204bb0
/// sends ANIM_START / ANIM_BACK_START for.
pub const AC_PLAY: i64 = 0;
/// An `<anim>` entry's command AC_RESUME (the AC_ table 0x3bd3c4), the other.
pub const AC_RESUME: i64 = 3;

/// The trigger base's h_137926ff: present on every trigger element (what `read` finds them by),
/// and when true the trigger disables itself after any entry acts (+0x3d bit 3, FUN_001feac0).
const H_DISABLE_AFTER_ENTRY: u32 = 0x1379_26FF;
/// h_1eec0e75 (+0x3d bit 2): disables itself after its first event (FUN_001ff000).
const H_DISABLE_AFTER_EVENT: u32 = 0x1EEC_0E75;
/// h_f657f799 (+0x3d bit 1): dies after its first event (FUN_001ff000: bit 4 set).
const H_DIE_AFTER_EVENT: u32 = 0xF657_F799;
/// h_f090ebbb (+0x3d bit 4): dead from the start: it neither acts nor sends.
const H_DEAD: u32 = 0xF090_EBBB;
/// A trigger's entries list, h_031cd9f5 (FUN_001fedb0).
pub const H_ENTRIES: u32 = 0x031C_D9F5;
/// A trigger's targets, h_e91cf6a8: the triggers it sends to (FUN_001ff0a0).
pub const H_TARGETS: u32 = 0xE91C_F6A8;
/// A trigger's objects, h_0b6b92ba: what it listens to (FUN_001febb0) or acts on.
pub const H_OBJECTS: u32 = 0x0B6B_92BA;
/// An entry's h_170a9b80 (the parse record's +0x10: 0x18e060; the runtime entry's +0x18:
/// 0x1fb1c0): disable the trigger once spent.
const H_DISABLE_WHEN_SPENT: u32 = 0x170A_9B80;
/// An entry's h_f136d22d (the parse record's +0x14; the runtime entry's +0x10): its use limit.
const H_LIMIT: u32 = 0xF136_D22D;
/// An entry's h_e2da3955 (the parse record's +0x18; the runtime entry's +0x14): its uses.
const H_USED: u32 = 0xE2DA_3955;
/// A router's h_f0d6857f (+0x40, FUN_00208f50): its entries filter what it passes (else it
/// passes everything but FIRST_UPDATE, its entries unread: 0x208fc0).
const H_ROUTER_FILTERS: u32 = 0xF0D6_857F;
/// A timer's h_f92b0b15 (+0x4a, FUN_00200080): at its pulse it stops and reloads (0x2002f0).
const H_TIMER_STOPS: u32 = 0xF92B_0B15;
/// A calculator's test, h_015914ab (+0x48, FUN_001ff560): 0 ==, 1 <, 2 >, 3 <=, 4 >= the target.
const H_CALC_TEST: u32 = 0x0159_14AB;
/// A spawn-trigger's template, h_1299668b (its parser 0x209250: +0xc8).
const H_TEMPLATE: u32 = 0x1299_668B;
/// A spawn-trigger's copy's name, h_14f15a34 (+0xd0).
const H_COPY_NAME: u32 = 0x14F1_5A34;
/// A spawn-trigger's world point for its copy's AI, h_131de144 (+0xd4: FUN_00017b60 makes it the
/// copy's home point, play_brain.rs; not its facing, see `Class::Spawn`).
const H_AI_POINT: u32 = 0x131D_E144;
/// A spawn-trigger's fade-in time, h_eeae96e7 (+0xdc; FUN_00209620 hands it to the copy).
const H_SPAWN_FADE: u32 = 0xEEAE_96E7;
/// A spawn-trigger's delay, h_eab6952f (+0xe0; 0x209b5e).
const H_SPAWN_DELAY: u32 = 0xEAB6_952F;
/// A spawn-trigger's re-armable flag, h_0f95f576 (+0xe4 bit 2; SPAWN_RESET re-arms it). It
/// doesn't leave the trigger unarmed: the constructor arms every one (+0xe4 = (+0xe4 & 0xe8) |
/// 0x28 at 0x1fd6ba-0x1fd6d6) and the parser only sets bit 2 (0x209386-0x20939e).
const H_REARM: u32 = 0x0F95_F576;
/// A spawn-trigger's h_0fa4f510 (+0xe4 bit 5, set by the constructor too, cleared by the data's
/// false): a squad-type character's copy is kept only if its member flag says it's in the
/// squad (FUN_00209900); without it the copy sets that flag (the session's vtable +0xbc).
const H_MEMBER_CHECK: u32 = 0x0FA4_F510;
/// A detector's h_e25d95e3 (+0xf4, FUN_001f8c90): disabled, it still keeps its occupants and
/// enables itself when one leaves (FUN_001f9680, FUN_001f8db0), sending nothing meanwhile.
const H_KEEP_WHEN_DISABLED: u32 = 0xE25D_95E3;
/// A detector's physics phantom, h_051ac63e (+0x104): the plate's box as an Ipion surface of the
/// level's objects-<lvl>.ipn (FUN_001f99a0), the size's box exactly (tutorial: h_e3a770e9 30 x 10
/// x 4 -> +-30 +-10 +-4; the building plates' 1.5 x 2 x 2 -> +-1.5 +-2 +-2).
const H_PHANTOM: u32 = 0x051A_C63E;
/// A `<filter>`'s squad types, h_19656b35 (its parser 0x18b0f0: +0).
const H_SQUAD_TYPES: u32 = 0x1965_6B35;
/// A `<filter>`'s other types (not the squad's), h_1d083f6a (+1).
const H_OTHER_TYPES: u32 = 0x1D08_3F6A;
/// A `<filter>`'s any character, h_115c7b01 (+2).
const H_ANY_CHARACTER: u32 = 0x115C_7B01;
/// A `<filter>`'s a human player's, h_e707ecc1 (+3).
const H_HUMAN: u32 = 0xE707_ECC1;
/// A `<filter>`'s invert, h_ebfd2b20 (+4): every test turned over.
const H_INVERT: u32 = 0xEBFD_2B20;
/// A gamevar-trigger's operation, h_015914ab (+0x50; its parser 0x1ffac0): see `Class::Gamevar`.
const H_GAMEVAR_OP: u32 = 0x0159_14AB;
/// A gamevar-trigger's operands, in the order the trigger keeps them (0x1ffac0 hands each to
/// 0x1ff9d0 with its index: `out` 0, A h_1554ca7a 1, B h_0e5d9bc0 2; +0x40 + 4i the value, +0x4c + i
/// the kind byte).
const H_OPERANDS: [u32; 3] = [0xF39E_8D99, 0x1554_CA7A, 0x0E5D_9BC0];
/// An operand's kind, h_18bbf97f (FUN_0018cbe0, the byte's low 7 bits): see `Operand`.
const H_OPERAND_KIND: u32 = 0x18BB_F97F;
/// An operand's invert, h_1fe1ecd1 (FUN_0018cbe0, the byte's bit 7): the value is 1 - it.
const H_OPERAND_INVERT: u32 = 0x1FE1_ECD1;
/// A score-trigger's key, h_19ca8cf3 (+0x44; FUN_0020b900): the cash record's entry it adds to;
/// the null name (the data's "") is the record's own totals.
const H_SCORE_KEY: u32 = 0x19CA_8CF3;
/// A score-trigger's h_08f457d8 (+0x48 bit 2, set by the constructor 0x20bb73): add under its key
/// (h_19ca8cf3), else under the null name.
const H_SCORE_KEYED: u32 = 0x08F4_57D8;
/// A score-trigger's h_1747360f (+0x48 bit 0, set by the constructor): not read by its handler
/// (0x20ba00); false on five of the data's 75 (e06's two 300s, e16's 1200, e23's 280).
const H_SCORE_FLAG0: u32 = 0x1747_360F;
/// A score-trigger's h_11819686 (+0x48 bit 1, set by the constructor): the amount scaled by
/// 1 + 0.1 x the difficulty (0x20babd-0x20bacd).
const H_SCORE_SCALED: u32 = 0x1181_9686;

/// The gamevar-trigger's operations (h_015914ab; its handler's jump table 0x200010 over 0-10).
pub mod op {
    /// A == B (|A - B| under 1e-5, 0x3a4fd8)
    pub const EQUAL: i64 = 0;
    /// A < B
    pub const LESS: i64 = 1;
    /// A <= B
    pub const LESS_EQUAL: i64 = 2;
    /// A > B
    pub const GREATER: i64 = 3;
    /// A >= B
    pub const GREATER_EQUAL: i64 = 4;
    /// A (the tutorial's objective states: `state` = 1 on completion, 0 at the start)
    pub const ASSIGN: i64 = 5;
    /// the out flag's default (FUN_001fdeb0 on the out operand's record)
    pub const DEFAULT: i64 = 6;
    /// B + A
    pub const ADD: i64 = 7;
    /// A - B
    pub const SUBTRACT: i64 = 8;
    /// B x A
    pub const MULTIPLY: i64 = 9;
    /// A / B (FLT_MAX for B 0)
    pub const DIVIDE: i64 = 10;
}

/// The operand kinds (h_18bbf97f, its value enum read by FUN_001853b0; FUN_001ffb80 evaluates
/// them).
pub mod operand {
    /// a game flag, by its path (`gameflag`): its value as a float (FUN_00077e80); 0 without it
    pub const GAMEFLAG: i64 = 0;
    /// `constant`
    pub const CONSTANT: i64 = 1;
    /// a random float in [0, 1) x `constant` (FUN_00233b90)
    pub const RANDOM: i64 = 2;
    /// the event's data (+0x10, its bits read as a float)
    pub const SIGNAL_DATA: i64 = 3;
    /// a random whole number: floor(random x `constant`)
    pub const RANDOM_INT: i64 = 4;
}

/// A gamevar-trigger's operand (`<h_1554ca7a>` A, `<h_0e5d9bc0>` B, `<out>`; FUN_0018cbe0).
#[derive(Clone, Debug, Default)]
pub struct Operand {
    /// h_18bbf97f: the kind (`operand::`); `out` is written for GAMEFLAG, kept for CONSTANT
    pub kind: i64,
    /// h_1fe1ecd1: 1 - the value (on `out`: 1 - the result, before it's written)
    pub invert: bool,
    /// `gameflag`: the flag's path (missions/m00/h_eaf792f4/state, tex/h_03761692 ...)
    pub path: Vec<u32>,
    /// `constant` (+0x40 + 4i): CONSTANT's value, RANDOM's and RANDOM_INT's scale
    pub constant: f32,
}

/// One entry of a trigger: its `<base>` (0x18e060's record, copied into the runtime entry by its
/// class's vtable +4: 0x1fb1c0 base, 0x1fb320 anim, 0x1fb5e0 calc) with its container's own
/// attributes (`<anim>`'s, `<calculator>`'s, `<script>`'s).
#[derive(Clone, Debug)]
pub struct Entry {
    /// Type: the SH_ enum (0 BASE, 1 ANIM, 3 CALC, 6 SCRIPT)
    pub kind: i64,
    /// signal (+4): the TRIG_SIG_ it answers. The match (FUN_001feb60) is exact: the data's -1
    /// ("any") entries never match an event, and the routers that have them pass everything
    /// without reading their entries (0x208fc0)
    pub signal: i64,
    /// action (+8): the TRIG_ACT_ it takes
    pub action: i64,
    /// match-id (+0xc): the sender's iD it answers (0 on every one, as every trigger's iD is)
    pub match_id: i64,
    /// h_170a9b80 (+0x18): once spent, the trigger sends DISABLED and disables itself
    /// (FUN_001feac0)
    pub disable_when_spent: bool,
    /// h_f136d22d (+0x10): how many times it acts (2147483647: always; 1: once)
    pub limit: i64,
    /// h_e2da3955 (+0x14): how many times it has (0 in the data; enabling the trigger zeroes
    /// it, 0x1fefc0)
    pub used: i64,
    /// its container's attributes (an `<anim>`'s command, wwit-debugging, animation-archetype,
    /// time-scale ...; a `<calculator>`'s value; a `<script>`'s command, time-scale); empty for a
    /// plain `<base>`
    pub extra: Vec<(u32, Value)>,
}

impl Entry {
    /// Its container's attribute `k`, as a whole number.
    fn extra_i64(&self, k: u32) -> Option<i64> {
        self.extra.iter().find(|(n, _)| *n == k).and_then(|(_, v)| v.as_i64())
    }

    /// Its container's attribute `k`, as a float.
    fn extra_f32(&self, k: u32) -> Option<f32> {
        self.extra.iter().find(|(n, _)| *n == k).and_then(|(_, v)| v.as_f32())
    }

    /// An `<anim>` entry's clip (animation-archetype, the anim entry's +0x1c), 0 none.
    pub fn anim_clip(&self) -> u32 {
        self.extra.iter().find(|(n, _)| *n == h("animation-archetype")).and_then(|(_, v)| v.as_hash()).unwrap_or(0)
    }

    /// An `<anim>` entry's command (AC_, the anim entry's +0x24).
    pub fn anim_command(&self) -> i64 {
        self.extra_i64(h("command")).unwrap_or(AC_PLAY)
    }

    /// An `<anim>` entry's play mode (wwit-debugging, AM_, +0x28).
    pub fn anim_mode(&self) -> i64 {
        self.extra_i64(h("wwit-debugging")).unwrap_or(0)
    }

    /// Whether an `<anim>` entry's play mode loops its clip (AM_FORWARD_LOOP, AM_BACKWARD_LOOP:
    /// the modes whose wrap is 0xef2532de, FUN_000cdc40). The oscillating modes (2, 5) aren't
    /// run and no level uses them.
    pub fn anim_loops(&self) -> bool {
        [AM_FORWARD_LOOP, AM_BACKWARD_LOOP].contains(&self.anim_mode())
    }

    /// An `<anim>` entry's time-scale (+0x2c): how fast the clip plays (the tutorial gate's 2.5).
    pub fn time_scale(&self) -> f32 {
        self.extra_f32(h("time-scale")).filter(|s| *s > 0.0).unwrap_or(1.0)
    }

    /// A `<calculator>` entry's value (+0x1c): MODIFY_COUNTER's step.
    pub fn value(&self) -> i64 {
        self.extra_i64(h("value")).unwrap_or(0)
    }

    /// A `<script>` entry's command (the script-trigger entry's +0x1c, FUN_00204ec0's switch): 0
    /// or 1 play the script from its start, 2 pause it, 3 resume it, 4 stop it (#222).
    pub fn script_command(&self) -> i64 {
        self.extra_i64(h("command")).unwrap_or(0)
    }
}

/// A detector's `<filter>` (0x18b0f0; the test FUN_001fb980: every part must pass).
#[derive(Clone, Debug, Default)]
pub struct Filter {
    /// h_19656b35: a character of a squad type (type h_e78efbb2, type+0x1a8 bit 0: FUN_001fb850)
    pub squad_types: bool,
    /// h_1d083f6a: a character of any other type (FUN_001fb810)
    pub other_types: bool,
    /// h_115c7b01: any character (FUN_001fb890)
    pub characters: bool,
    /// h_e707ecc1: a character with a human player (FUN_001fb7d0 -> FUN_00112800)
    pub human: bool,
    /// h_ebfd2b20: each test inverted
    pub invert: bool,
    /// alignment (+8): the object's team, -1 any (FUN_001fb770)
    pub alignment: i64,
    /// `object`: named objects (FUN_001fb8b0); `object-type`: object types (FUN_001fb910)
    pub objects: Vec<u32>,
    pub object_types: Vec<u32>,
}

/// What a damage trigger deals, the damage block FUN_001f8510 is handed ({owner, amount, falloff,
/// damage-type}), for both damage classes. The damage plate (class h_130818c0, `trigger_damage_plate`
/// 0xf7cee13f made by the factory FUN_0020a620 at 0x20acea: a 0x134-byte object, FUN_001fa890,
/// vtable 0x3967c8; its parser FUN_001fa8f0 runs the plate detector's FUN_001f9d40, which reads
/// `size`, and then these three: the block is at this+0x124) is a plate detector that hurts what's
/// in its box. The damage sphere (class h_0adb4e81, `trigger_damage` 0x1e966ec0, 0x20a82f: a
/// 0x12c-byte object, FUN_001fa680, vtable 0x396530; its parser FUN_001fa740 runs the proximity
/// detector's FUN_001fa520, which reads `radius`, and then the same three: the block is at
/// this+0x11c, #488) is a proximity detector that hurts what's in its ball. While one is enabled,
/// its update (the plate's 0x1fa990, the sphere's 0x1fa7e0) hands every occupant to FUN_001f8510,
/// which deals `amount` x the falloff (FUN_001f8420) x dt of `damage_type` a second, from the
/// trigger's place. The tutorial's trigger_damage_plate524: BALLISTIC 20, flat (take15: Tex 115
/// -> 102.7 in its second); m09_b's `trigger_damage614`: BALLISTIC 10, flat (the bug swarm's, #82
/// take01: Brutus 105 -> 92.34, 6 a second). (#228 read the plate as a 5 m sphere, the sphere's
/// shape; #487 corrected it.) The name is the plate's, which came first.
#[derive(Clone, Copy, Debug)]
pub struct PlateDamage {
    /// h_18499bb9 (the plate's +0x128, the sphere's +0x120; 0 by the constructors FUN_001fa890 and
    /// FUN_001fa680): the damage a second; a negative one heals instead (+0x54 raised, at most to
    /// +0x50, FUN_001f8510)
    pub amount: f32,
    /// h_e022d922 (the plate's +0x12c, the sphere's +0x124; 0): the falloff over the distance d
    /// from the trigger to the occupant, against its radius r (vtable +0x64: the plate's 0x1f8830,
    /// the larger of size.x and size.z, the sphere's 0x1f8890, its `radius`; see
    /// `Volume::falloff_radius`), FUN_001f8420's jump table: 0 flat,
    /// 1 (1 - d / r), 2 (1 - d / r)^2, 3 flat to r / 2 then 1 - 2 (d / r - 0.5); 0 beyond r
    pub falloff: i64,
    /// `damage-type` (the plate's +0x130, the sphere's +0x128; 1, DTYPE_BALLISTIC, by the
    /// constructors)
    pub damage_type: i64,
}

/// What a detector watches: a plate's box or a proximity detector's sphere. The damage plate
/// (`H_DAMAGE_PLATE`) watches a box too: it is a plate detector underneath; the damage sphere
/// (`H_DAMAGE_SPHERE`) a sphere, as the proximity detector it is underneath.
#[derive(Clone, Copy, Debug)]
pub enum Volume {
    /// plate-detector: its `size` is the box's half-extents in the trigger's frame (the phantom
    /// surface h_051ac63e is that box: see H_PHANTOM)
    Plate(Vec3),
    /// proximity-detector: a sphere of `radius` (the phantom FUN_001fa330 makes)
    Sphere(f32),
}

impl Volume {
    /// The radius the damage plate's falloff measures against (vtable +0x64): the damage plate's
    /// 0x1f8830 returns the larger of its `size`'s x (+0x118) and z (+0x120), a proximity
    /// detector's (0x1f8890, the damage sphere's too) its +0x118 radius.
    pub fn falloff_radius(&self) -> f32 {
        match self {
            Volume::Plate(s) => s.x.max(s.z),
            Volume::Sphere(r) => *r,
        }
    }
}

/// The damage plate's element, h_130818c0 (class `trigger_damage_plate`, vtable 0x3967c8, #228,
/// the box's shape #487; see `PlateDamage`).
pub const H_DAMAGE_PLATE: u32 = 0x1308_18C0;
/// The damage sphere's element, h_0adb4e81 (`damage-proximity-detector`: the name recovered by
/// hashing, todo/m09-axe-doors leads §9; class `trigger_damage` 0x1e966ec0, vtable 0x396530, #488;
/// see `PlateDamage`): 41 in 11 levels (the blade doors of m09_b and m09_c, m02_a's fire pits ...).
pub const H_DAMAGE_SPHERE: u32 = 0x0ADB_4E81;
/// A damage sphere's `radius` without one (m): its constructor FUN_001fa680 stores 5.0
/// (0x40a00000) at +0x118 (0x1fa68d) before the parser runs. All 41 in the data carry one (3 to 18).
const SPHERE_DEFAULT_RADIUS: f32 = 5.0;
/// A plate's `size` without one (half-extents, m): the plate detector's constructor FUN_001f9950
/// sets +0x118..+0x120 to 2 2 2 before the parser (the plain plate's FUN_001f98f0 does the same;
/// todo/m09-axe-doors leads §10). Every plate in the data carries a `size`, so this only stands
/// for the game's default.
const PLATE_DEFAULT_SIZE: f32 = 2.0;
/// The damage trigger's h_18499bb9 (the plate's +0x128, parsed at 0x1fa958 in FUN_001fa8f0; the
/// sphere's +0x120, 0x1fa7a8 in FUN_001fa740): `PlateDamage::amount`.
const H_PLATE_AMOUNT: u32 = 0x1849_9BB9;
/// The damage trigger's h_e022d922 (the plate's +0x12c, parsed at 0x1fa933 in FUN_001fa8f0; the
/// sphere's +0x124, 0x1fa783 in FUN_001fa740): `PlateDamage::falloff`.
const H_PLATE_FALLOFF: u32 = 0xE022_D922;
/// A radar-trigger's h_e2145a6c (+0x44, its parser 0x2071dd): the time (s) its objects' contact
/// blinks for (FUN_0015b310 keeps the larger at the object's +0x10c).
const H_RADAR_TIME: u32 = 0xE214_5A6C;
/// A radar-trigger's h_12b33046 (+0x48, 0x2071fc): queue the radar's sound with a 2 or a 3.
const H_RADAR_CUE: u32 = 0x12B3_3046;

/// A sound-trigger's h_15bc1769 (+0x8d bit 0; parser 0x205e7c): its sound plays only while a
/// player's character is within its max-distance (FUN_00206b50).
const H_SOUND_NEAR: u32 = 0x15BC_1769;
/// A sound-trigger's h_e725a1a5 (+0x8c; 0x205f45), also the dialog-trigger's (+0x48): the
/// squad's chatter is hushed while the line plays (FUN_00141100 on the chatter manager).
const H_SOUND_HUSH: u32 = 0xE725_A1A5;
/// A sound-trigger's h_1f625953 (+0x90; 0x205eb1): its voice's fade-in (s), to the sound
/// system's vtable +0x50 (FUN_002060c0).
const H_SOUND_FADE_IN: u32 = 0x1F62_5953;
/// A sound-trigger's h_05cad875 (+0x94; 0x205ed9): its voice's fade-out (s), the same call.
const H_SOUND_FADE_OUT: u32 = 0x05CA_D875;
/// A sound-trigger's h_0269d394 (+0x9c; 0x205efd): its min distance (the DirectSound buffer's,
/// FUN_0017eb90), -1 its library entry's.
const H_SOUND_MIN_DISTANCE: u32 = 0x0269_D394;

/// A sound-trigger's own attributes (vtable 0x395d50; its parser 0x205d00 after the base's,
/// FUN_001fedb0), with its constructor's values where the data has none (0x1fce50).
#[derive(Clone, Debug)]
pub struct SoundTrigger {
    /// `sound-object` (+0x40): the sound library entry it plays
    pub sound: u32,
    /// `enable-looping` (+0x4c): its voice loops, and it never ends by itself (no FINISHED)
    pub looping: bool,
    /// `Type` (+0x54): 0 heard alike everywhere (2D), 1 at its place (3D: its first object's,
    /// else its transform's), 2-5 the four kinds whose volume follows the players' share of the
    /// listeners (FUN_00206880) and that send no FINISHED (FUN_001fcf00); 4 and 5 at their place too
    pub kind: i64,
    /// `HARDPOINT` (+0x58): empty in the tutorial's; what reads it isn't traced
    pub hardpoint: u32,
    /// h_15bc1769 (+0x8d bit 0, H_SOUND_NEAR)
    pub near: bool,
    /// h_e725a1a5 (+0x8c, H_SOUND_HUSH)
    pub hush: bool,
    /// h_1f625953, h_05cad875 (+0x90, +0x94): its voice's fade-in and fade-out (s)
    pub fade_in: f32,
    pub fade_out: f32,
    /// `max-distance` (+0x98): the voice's max distance, and the range of h_15bc1769's start and
    /// stop; -1 its library entry's
    pub max_distance: f32,
    /// h_0269d394 (+0x9c): the voice's min distance; -1 its library entry's
    pub min_distance: f32,
    /// `volume` (h_eff0deab, +0xa8): 0-100, -1 its library entry's (FUN_00206250)
    pub volume: f32,
    /// `priority` (h_e146dc86, +0xac): -1 on every tutorial one; not read by the paths here
    pub priority: i64,
}

/// The message trigger's element, h_e9b3ae8e (vtable 0x395bf0; #224).
pub const H_MESSAGE_TRIGGER: u32 = 0xE9B3_AE8E;
/// The input trigger's element, h_e2b9c3a2 (vtable 0x3954a8; #224).
pub const H_INPUT_TRIGGER: u32 = 0xE2B9_C3A2;
/// A message trigger's two lines' attributes (its parser FUN_002077b0): shown (+0x40 / +0x50),
/// kind (+0x44 / +0x54), virtual button (+0x48 / +0x58) and string id (+0x4c / +0x5c).
const H_LINE_SHOW: [u32; 2] = [0xF69B_D9C8, 0x172C_4E2C];
const H_LINE_KIND: [u32; 2] = [0x18C6_906A, 0xF39E_6B58];
const H_LINE_VB: [u32; 2] = [0xEF8D_F28A, 0x04D5_09B8];
const H_LINE_TEXT: [u32; 2] = [0x170F_888B, 0x0A22_EAD1];
/// An input trigger's h_fa80f605 (+0x44, FUN_00200760): the pad input the editor bound its
/// virtual button to (15 the left trigger for VB 7, 11 X for VB 6, 19 START for VB 17 ...); its
/// update doesn't read it.
const H_INPUT_PAD: u32 = 0xFA80_F605;
/// An event-trigger's `event-filter` when none is given (its constructor 0x202ee0): h_fe4bc988,
/// under which only the event's number counts (FUN_0004c800).
pub const EVENT_FILTER_NONE: u32 = 0xFE4B_C988;

/// One of a message trigger's two HUD hint lines (#224): what its OPERATE does to the line.
#[derive(Clone, Copy, Debug, Default)]
pub struct HintLine {
    /// shown (else hidden: the line cleared)
    pub show: bool,
    /// 0 the text alone, 1 "Press " and the button's glyph before it, 2 "Hold " and the glyph
    /// (FUN_000ca000)
    pub kind: i64,
    /// the virtual button (VB_) whose pad button's glyph goes before the text; 0 none
    pub vb: i64,
    /// the text's string id
    pub text: u32,
}

/// A trigger's class-specific attributes, for the classes the runtime runs (the rest keep their
/// element, `Trigger::element`, for the steps that run them).
#[derive(Clone, Debug)]
pub enum Class {
    /// router-trigger (parser FUN_00208f50): h_f0d6857f, `out-signal` (+0x44; -1 the same)
    Router { filters: bool, out_signal: i64 },
    /// sound-trigger (vtable 0x395d50, parser 0x205d00): see `SoundTrigger`
    Sound(SoundTrigger),
    /// dialog-trigger (vtable 0x3952a0, parser FUN_00206cb0): `dialog` (+0x40, the line: a sound
    /// library entry) and h_e725a1a5 (+0x48, true unless the data says not: its constructor
    /// 0x1fd430)
    Dialog { dialog: u32, hush: bool },
    /// message trigger h_e9b3ae8e (vtable 0x395bf0, parser FUN_002077b0, handler 0x2078e0, #224):
    /// the HUD's two hint lines as its OPERATE sets them
    Message { lines: [HintLine; 2] },
    /// input trigger h_e2b9c3a2 (vtable 0x3954a8, parser FUN_00200760, update 0x2008a0, #224):
    /// `controller` (+0x40; 4 by its constructor 0x2009b0), h_fa80f605 (+0x44, H_INPUT_PAD) and
    /// `virtual-button` (+0x48), the only one its update reads
    Input { controller: i64, pad_input: i64, vb: i64 },
    /// menu-trigger (vtable 0x396108, parser FUN_00208140, handler 0x2082d0, #224): `menu` (+0x40,
    /// a game-options menu's name), `Title` (+0x44) and `message` (+0x48), string ids the two
    /// special menus 0xf3b06f04 / 0x0ec41ef2 take (FUN_002081d0)
    Menu { menu: u32, title: u32, message: u32 },
    /// event-trigger (vtable 0x395440, parser FUN_00202d60, handler 0x202dd0, #224): `event-id`
    /// (+0x40, an EVT_ number) and `event-filter` (+0x44, EVENT_FILTER_NONE when not given)
    Event { event: i64, filter: u32 },
    /// timer-trigger (FUN_00200080): `enable-timer` (+0x48 running), `enable-looping` (+0x49),
    /// h_f92b0b15 (+0x4a), `initial-value` (+0x40), `current-value` (+0x44)
    Timer { running: bool, looping: bool, stops: bool, initial: f32, current: f32 },
    /// calculator-trigger (FUN_001ff560): `counter` (+0x40), `target` (+0x44), h_015914ab (+0x48)
    Calculator { counter: i64, target: i64, test: i64 },
    /// spawn-trigger (0x209250): see the H_ constants
    Spawn { template: u32, copy_name: u32, ai_point: u32, fade: f32, delay: f32, rearm: bool, member_check: bool },
    /// plate-detector, proximity-detector (FUN_001f8c90 and their own parsers); the damage
    /// plate h_130818c0 (a plate detector, FUN_001fa8f0: its box, and `damage`); and the damage
    /// sphere h_0adb4e81 (a proximity detector, FUN_001fa740: its ball, and `damage`, #488)
    Detector { volume: Volume, filter: Filter, keep_when_disabled: bool, phantom: u32, damage: Option<PlateDamage> },
    /// radar-trigger (vtable 0x395168, parser 0x2071a0, handler 0x207230, #228): OPERATE gives its
    /// objects `radar-contact` (+0x40) with its time h_e2145a6c (+0x44, s) through FUN_0015b310;
    /// with h_12b33046 (+0x48, true by its constructor 0x2073b0) and a 2 or a 3, the game options'
    /// radar sound is queued on the world's dialog queue
    Radar { contact: u8, time: f32, cue: bool },
    /// expression-trigger (vtable 0x396038, parser FUN_00206fe0, handler 0x207030, constructor
    /// 0x207150, #326): `expression` (+0x40, an EFE_ number: BASE, 1, by the constructor; the two in
    /// the data, both e06's, give it, 0 for Brutus and 4 for Hawk's first appearance): OPERATE
    /// puts it on the face of the character its first object's spawn-trigger made (the setter at
    /// 0x207115: `+0x5c = +0x58; +0x58 = expression`), and nothing ever sets it back
    Expression { expression: usize },
    /// anim-trigger (vtable 0x395ef0: the base's attributes only; its entries are `<anim>`)
    Anim,
    /// destroyer-trigger (vtable 0x396170, parser 0x200a10: duration, start, end)
    Destroyer,
    /// gamevar-trigger (vtable 0x3960a0, parser 0x1ffac0, handler 0x1ffc40): OPERATE works out
    /// h_015914ab (`op::`) of A and B, writes it to `out`, sends VALUE_CHANGED when that changed
    /// it, then TRUE (the result not 0) or FALSE. `operands` as the trigger keeps them: out, A, B
    Gamevar { op: i64, operands: [Operand; 3] },
    /// score-trigger (vtable 0x3953d8, parser FUN_0020b900, handler 0x20ba00): OPERATE adds
    /// `amount` (x 1 + 0.1 x the difficulty with h_11819686) to the campaign squad's cash, under
    /// `key` with h_08f457d8 (else the null name)
    Score { amount: f32, key: u32, keyed: bool, flag0: bool, scaled: bool },
    /// level-over-trigger h_1f07be84 (vtable 0x395b20, parser FUN_00207f20, handler 0x207fe0,
    /// update 0x207f70, #226): h_18f66101 (+0x40; 1 by its constructor 0x2080e0, so true when the
    /// data doesn't say): OPERATE with it ends the mission (the game mode's +0x14), without it the
    /// zone (a fade, the checkpoint save, then the zone a zone-trigger named)
    LevelOver { ends_mission: bool },
    /// zone-trigger (vtable 0x395648, parser FUN_00207d80, handler 0x207de0, #226): h_14b0089f
    /// (+0x44, a std::string), the file name of the zone to go to: OPERATE hands it to the session
    /// (its vtable +0x60, +0x64, then +0x5c(name, 0))
    Zone { next: String },
    /// the subject relay H_RELAY (vtable 0x395308, parser FUN_002012c0, handler 0x201310, #278):
    /// its entries unread, each event with a subject binds the subject to its targets (they
    /// listen to it) and passes on; `keep` is its h_f49c30af (+0x40): the binding stays, else
    /// it's undone once the event has passed
    Relay { keep: bool },
    /// the property trigger H_PROPERTY (vtable 0x395780, parser FUN_0020b680, handler 0x20b730,
    /// #262): OPERATE sets its first object's reticule-action (the object's byte +0x79) to
    /// `reticule` (h_e92285dc, +0x40: 0 on all 52 in the data, so the object stops being usable)
    /// and the object's +0x71 bit 6 to `flag` (h_e8ce605a, +0x44: the special use's low variant);
    /// for a 6 (special use) its special action +0x110 (SA_, #145) to `kind` (h_06761f1c, +0x48) and
    /// its time +0x114 to `time` (h_ea199c91, +0x4c)
    Property { reticule: i64, flag: bool, kind: i64, time: f32 },
    /// ai-trigger h_e035e1e6 (vtable 0x395980, parser FUN_00203550, handler 0x204a30, update
    /// 0x204ae0, #428): OPERATE hands each of its objects' brains its goal list (FUN_00203830): see
    /// `AiTrigger`
    Ai(AiTrigger),
    /// mover-trigger (vtable 0x396320, parser FUN_002051a0, handler FUN_002058c0, update
    /// FUN_00205b20, #747): the MOVE_ actions move its first object along an axis or turn it,
    /// STOP stops it: see `MoverTrigger`
    Mover(MoverTrigger),
    /// population trigger H_POPULATION h_f7db632b (vtable 0x395b88, parser FUN_0020b350,
    /// constructor 0x20b620, handler 0x20b3c0): counts the world's living characters, leaving out
    /// the ones in a player-controlled squad when h_e053c159 (+0x44, `skip_squad`; true by the
    /// constructor) is set, and answers OPERATE TRUE when that count is <= h_f8246c0e (+0x40,
    /// `threshold`; 0 by the constructor), else FALSE
    Population { threshold: i64, skip_squad: bool },
    /// every other class: its base actions only, until its step runs it
    Other,
}

/// An ai-trigger's own attributes (its parser FUN_00203550, the constructor 0x1fc9d0's values
/// where the data gives none) and its goal list (#428). Its OPERATE (the handler 0x204a30 -> the fire
/// FUN_00203830) walks its objects (`h_0b6b92ba`: a spawn-trigger stands for its copy, 0x203897-0x2038a8)
/// and, for each one with a brain, applies the settings below and pushes the list onto the brain's goal
/// stack (play_ai_triggers.rs). 591 in the campaign; e23's give its Supermutant GOAL_ATTACK_SM_GUTTERBALL.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AiTrigger {
    /// `personality` (+0x44, a name; 0 for ""): with one, the fire pops the goal stack to its bottom,
    /// empties it and the event queues (FUN_00039f00, FUN_00055b50, FUN_00015fe0 at 0x2039a6-0x2039c2)
    /// before the list; nothing in the ai-trigger's code hands the name itself to the brain
    pub personality: u32,
    /// `player-command` (+0x40; -1 by the constructor 0x1fca1e): for a squad type's brain (type+0x1a8
    /// bit 0), 0-3 sets its command mode (FUN_00018040 at 0x203a3a)
    pub command: i64,
    /// `alignment` (+0x74; -1): not -1, the character's team set to it when it differs (its object's
    /// vtable +0x9c / +0xa0) and the brain's contacts dropped (FUN_0004e030, 0x203972-0x2039a1)
    pub alignment: i64,
    /// `event` (+0x5c; 0): an AI event posted to the brain about the trigger's world point (0x203a3f-
    /// 0x203b16). 0 on all 591 in the data
    pub event: i64,
    /// `world-point` (+0x60's handle, FUN_000ee560 with h_0fe604ae): the event's point
    pub point: u32,
    /// h_f27d26c9, the `locomotion` of the spawn-triggers (+0x70): not 0, the brain's move mode for a
    /// goal that asks mode 0 (brain+0x460, 0x203949; FUN_0004d970: 1 creeps, 2 walks, 3 runs, 4 dashes)
    pub locomotion: i64,
    /// h_ed64ffe3 (+0x48 bit 0): FUN_00039980 (0x203b28) pops the goal stack down to its bottom goal or
    /// to a scripted goal its exit event unlocked (+0x88 bit 8, which it clears)
    pub pop_unlocked: bool,
    /// h_e4d873b1 (+0x48 bit 1): FUN_00039f00 (0x203b34) pops the goal stack down to its bottom goal
    pub pop_to_bottom: bool,
    /// h_0886701d (+0x48 bit 2; set by the constructor 0x1fca29): the brain's +0x3c4 bit 1 cleared, its
    /// steering's stage that turns aside from characters on (FUN_000255d0); false sets the bit
    /// (0x20394f-0x20396c). False on 2 of the 591
    pub avoid: bool,
    /// h_0366699f (+0x48 bit 3): nothing in the fire reads it (false on all 591)
    pub bit3: bool,
    /// h_074c8d0d (+0x78 bit 0): the update, until the trigger's FIRST_UPDATE has gone (+0x3d bit 5),
    /// empties the objects list to one empty handle (0x204aec-0x204b21), so it acts only on a subject a
    /// relay binds to it (58 of the 591: m02, m04, m07_a)
    pub no_objects: bool,
    /// h_ee4ba31f and h_f6b6639a (+0x80 bits 0 and 1): a squad type's character held by a script
    /// (FUN_00129470) or, with the second, released (FUN_001294c0), 0x2039f8-0x203a27 (false on all 591)
    pub hold: bool,
    pub release: bool,
    /// the goal list `<h_066f7e0f>` (FUN_00203350), in the file's order
    pub goals: Vec<ScriptedGoal>,
}

/// One record of an ai-trigger's goal list (`<h_066f7e0f ...>` inside `<h_066f7e0f>`): FUN_00203350
/// loads each 0x1c-byte data record {+0 h_ebbd515f, +1 h_f1ab4905, +2 h_142eee21, +4 Type, +8 timeout,
/// +0xc world-point, +0x10 exit-event, +0x14 h_e6e48951, +0x18 h_0b6b92ba} into a 0x40-byte runtime
/// record (the two names resolved by FUN_000d6ac0), from which the fire builds a goal record
/// (0x203b9c-0x203ce4) and pushes it (FUN_00055d30). A record whose Type is 0 is skipped (0x203b96).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptedGoal {
    /// `Type`: the goal's id (the GOAL_ table 0x3bcbb4), the record's +0x5c
    pub goal: i64,
    /// `timeout` (s): the record's +0x8c (-1: none), which the goal machine's step counts down for a
    /// scripted goal and ends it at 0 (FUN_0003abe0 at 0x3ac9b-0x3ace8) unless `untimed`
    pub timeout: f32,
    /// `world-point`: the record's point (+0x14 by FUN_00058b60, +0x18 = 1), 0 for none
    pub point: u32,
    /// `exit-event` (+0x98) and h_e6e48951, its filter (+0x9c): while it isn't 0 the step asks
    /// FUN_0004c970 with the filter whether the brain's queue makes the goal end (0x3acea-0x3ad2e)
    pub exit_event: i64,
    pub filter: u32,
    /// h_0b6b92ba: the record's object (+0x58, +0x88 bit 11): the goal's target, a name (0 for none)
    pub object: u32,
    /// h_ebbd515f: the record's +0x88 bit 2 (0x203cc4; its reader not traced). True on 4 of the 803
    pub bit2: bool,
    /// h_f1ab4905: the record's +0x88 bit 1 is cleared (0x203c83-0x203c97), so the step doesn't count
    /// its timeout. True on 170 (the 0.1 s and 0.01 s IDLEs at a point among them). GOAL_ATTACK's,
    /// ATTACK_VARY's and IDLE's walk to a point sets the bit at the route's end (0x2ee8f-0x2eea7 and
    /// FUN_000279d0's state 0), so theirs is counted from the arrival (#655, play_ai_triggers.rs)
    pub untimed: bool,
    /// h_142eee21: the record's +0x88 bit 9 (0x203c9d-0x203caa): its exit event unlocks the goal (bit 8:
    /// events may interrupt it, FUN_00039980 stops at it) instead of ending it. True on 12
    pub unlocks: bool,
}

/// The goal list's element and its records' (h_066f7e0f, "goals" hashed), the record's object
/// (h_0b6b92ba, the objects list's name) and its filter (h_e6e48951).
const H_AI_GOALS: u32 = 0x066F_7E0F;
const H_AI_GOAL_OBJECT: u32 = 0x0B6B_92BA;
const H_AI_GOAL_FILTER: u32 = 0xE6E4_8951;
/// The record's three flags (see `ScriptedGoal`).
const H_AI_GOAL_BIT2: u32 = 0xEBBD_515F;
const H_AI_GOAL_UNTIMED: u32 = 0xF1AB_4905;
const H_AI_GOAL_UNLOCKS: u32 = 0x142E_EE21;
/// The ai-trigger's own flags (see `AiTrigger`): h_ed64ffe3, h_e4d873b1, h_0886701d, h_0366699f,
/// h_074c8d0d, h_ee4ba31f, h_f6b6639a, and h_f27d26c9 (the spawn-triggers' `locomotion`).
const H_AI_POP_UNLOCKED: u32 = 0xED64_FFE3;
const H_AI_POP_TO_BOTTOM: u32 = 0xE4D8_73B1;
const H_AI_AVOID: u32 = 0x0886_701D;
const H_AI_BIT3: u32 = 0x0366_699F;
const H_AI_NO_OBJECTS: u32 = 0x074C_8D0D;
const H_AI_HOLD: u32 = 0xEE4B_A31F;
const H_AI_RELEASE: u32 = 0xF6B6_639A;
const H_AI_LOCOMOTION: u32 = 0xF27D_26C9;

/// An ai-trigger element's `AiTrigger` (FUN_00203550, the constructor 0x1fc9d0's values where the
/// data gives none: -1 for player-command and alignment, h_0886701d on).
fn ai_trigger(e: &Element) -> AiTrigger {
    let goals = e.child(H_AI_GOALS).map(|l| l.children.iter().filter(|c| c.name == H_AI_GOALS).map(|g| ScriptedGoal {
        goal: int(g, h("Type"), 0),
        timeout: float(g, h("timeout"), -1.0),
        point: name_of(g, h("world-point")),
        exit_event: int(g, h("exit-event"), 0),
        filter: g.attr(H_AI_GOAL_FILTER).and_then(|v| v.as_hash()).filter(|&f| f != h("")).unwrap_or(EVENT_FILTER_NONE),
        object: name_of(g, H_AI_GOAL_OBJECT),
        bit2: flag(g, H_AI_GOAL_BIT2),
        untimed: flag(g, H_AI_GOAL_UNTIMED),
        unlocks: flag(g, H_AI_GOAL_UNLOCKS),
    }).collect()).unwrap_or_default();
    AiTrigger {
        personality: name_of(e, h("personality")),
        command: int(e, h("player-command"), -1),
        alignment: int(e, h("alignment"), -1),
        event: int(e, h("event"), 0),
        point: name_of(e, h("world-point")),
        locomotion: int(e, H_AI_LOCOMOTION, 0),
        pop_unlocked: flag(e, H_AI_POP_UNLOCKED),
        pop_to_bottom: flag(e, H_AI_POP_TO_BOTTOM),
        avoid: e.attr(H_AI_AVOID).and_then(|v| v.as_i64()).is_none_or(|v| v != 0),
        bit3: flag(e, H_AI_BIT3),
        no_objects: flag(e, H_AI_NO_OBJECTS),
        hold: flag(e, H_AI_HOLD),
        release: flag(e, H_AI_RELEASE),
        goals,
    }
}

/// A mover-trigger's own attributes (#747), as its parser FUN_002051a0 stores them, the
/// constructor FUN_001fcc60's values where the data gives none (every field 0, the start-transform
/// the identity at the origin). 16 in the campaign: m02_a's and m02_c's bridges (up 3 m), m04_a's
/// four, m07_c's four (down 30 m), m14_c's two and m14_d's one; m02_b's, m02_c's second and m07_b's
/// spinner have only OPERATE, which the handler passes to the base (nothing moves).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoverTrigger {
    /// `move-type` (+0x40): 0 along a world axis, 1 along the object's own axis, 2 and 3 turned
    /// about one (FUN_00205350)
    pub move_type: i64,
    /// `move-axis` (+0x44): 0 x, 1 y, 2 z
    pub axis: i64,
    /// h_199862f8 (+0x48): the amount it moves toward (metres, or degrees for a turn; its name
    /// isn't recovered): 3 on m02's bridges, -30 on m07_c's, 1800 on m07_b's spinner
    pub end: f32,
    /// `start-amount` (+0x4c): the amount it moves back toward (0 on all 16)
    pub start: f32,
    /// h_f4d2bb39 (+0x50), which hashes to `move-speed` (recovered for #747's draft) and is the
    /// travel time in seconds: the update steps (end - start-amount) / it a second, a second when
    /// it's 0 or less (FUN_00205b20). 1 on m02_a's bridge, 20 on m02_c's
    pub time: f32,
    /// `amount` (+0x5c): where it is between the two now (0 on all 16)
    pub amount: f32,
    /// `state` (+0x60): 0 moving toward the end, 1 toward the start (0 on all 16)
    pub state: i64,
    /// `<start-transform>` (+0x64, FUN_0003d730): the transform the amount is measured from (the
    /// object's placement on m02's bridges; the identity at the origin where the editor left it)
    pub start_transform: Mat4,
    /// `part-name` (+0x94): a part of the object's model to move instead (the link 0x205110
    /// looks one up unless it's the object's own name); 0 for none
    pub part: u32,
    /// h_e6579f99 (+0x98): running from the start (false on all 16)
    pub running: bool,
    /// h_e0d3580b (+0x99): a MOVE_ action takes the object's transform then as the start-transform
    /// (FUN_002058c0; false on all 16)
    pub takes_start: bool,
}

/// A mover-trigger's h_e6579f99 (+0x98, FUN_002051a0): running.
const H_MOVER_RUNNING: u32 = 0xE657_9F99;
/// A mover-trigger's h_e0d3580b (+0x99): take the object's transform as the start at a move.
const H_MOVER_TAKES_START: u32 = 0xE0D3_580B;
/// A mover-trigger's h_199862f8 (+0x48): the end amount.
const H_MOVER_END: u32 = 0x1998_62F8;

/// A mover-trigger element's `MoverTrigger` (FUN_002051a0; the constructor FUN_001fcc60's zeros and
/// identity where the element gives none).
fn mover(e: &Element) -> MoverTrigger {
    MoverTrigger {
        move_type: int(e, h("move-type"), 0),
        axis: int(e, h("move-axis"), 0),
        end: float(e, H_MOVER_END, 0.0),
        start: float(e, h("start-amount"), 0.0),
        time: float(e, h("move-speed"), 0.0),
        amount: float(e, h("amount"), 0.0),
        state: int(e, h("state"), 0),
        start_transform: super::level::transform(&floats(e.child(h("start-transform")))).unwrap_or(Mat4::IDENTITY),
        part: name_of(e, h("part-name")),
        running: flag(e, H_MOVER_RUNNING),
        takes_start: flag(e, H_MOVER_TAKES_START),
    }
}

/// A level trigger (see the module notes).
#[derive(Clone, Debug)]
pub struct Trigger {
    /// its element's name hash: the class (h("router-trigger") ...)
    pub tag: u32,
    /// its own name (what targets, scripts and other triggers call it)
    pub name: u32,
    /// `enabled` (+0x3d bit 0)
    pub enabled: bool,
    /// h_137926ff, h_1eec0e75, h_f657f799, h_f090ebbb (see their H_ constants)
    pub disable_after_entry: bool,
    pub disable_after_event: bool,
    pub die_after_event: bool,
    pub dead: bool,
    /// `iD` (+0x3c): what its events carry as their sender (+8), matched by entries' match-id
    pub id: i64,
    pub entries: Vec<Entry>,
    /// h_e91cf6a8: the triggers it sends to
    pub targets: Vec<u32>,
    /// h_0b6b92ba: its objects (a router's buttons, an anim-trigger's door, a calculator's spawn
    /// triggers whose copies it counts, a destroyer's ...)
    pub objects: Vec<u32>,
    /// its `<transform>` (detectors, spawn-triggers, sound-triggers ...)
    pub transform: Option<Mat4>,
    pub class: Class,
    /// the element itself, for the classes later steps run (their own attributes)
    pub element: Element,
}

/// An element's text as numbers (a `<transform>`, a `<size>`), none without one.
fn floats(e: Option<&Element>) -> Vec<f32> {
    e.and_then(|e| e.text.as_ref()).map(|t| t.floats()).unwrap_or_default()
}

/// A true / false attribute (true as any non-zero number); false when it isn't given.
fn flag(e: &Element, k: u32) -> bool {
    e.attr(k).and_then(|v| v.as_i64()).is_some_and(|v| v != 0)
}

/// A whole-number attribute, `or` when it isn't given.
fn int(e: &Element, k: u32, or: i64) -> i64 {
    e.attr(k).and_then(|v| v.as_i64()).unwrap_or(or)
}

/// A number attribute, `or` when it isn't given.
fn float(e: &Element, k: u32, or: f32) -> f32 {
    e.attr(k).and_then(|v| v.as_f32()).unwrap_or(or)
}

/// A name attribute's hash, 0 when it's empty or not given.
fn name_of(e: &Element, k: u32) -> u32 {
    e.attr(k).and_then(|v| v.as_hash()).filter(|&n| n != h("")).unwrap_or(0)
}

/// The names in a list attribute (`objects="h_.. h_.."`, `object-type="tex"`): one List value or
/// the attribute repeated.
fn names(e: &Element, k: u32) -> Vec<u32> {
    e.attrs.iter().filter(|(n, _)| *n == k).flat_map(|(_, v)| match v {
        Value::List(v) => v.iter().filter_map(|x| x.as_hash()).collect(),
        v => v.as_hash().into_iter().collect::<Vec<_>>(),
    }).filter(|&x| x != 0 && x != h("")).collect()
}

/// A trigger's object list (`<h_e91cf6a8 objects=..>`, `<h_0b6b92ba objects=..>`).
pub fn object_list(e: &Element, list: u32) -> Vec<u32> {
    e.child(list).map(|l| names(l, h("objects"))).unwrap_or_default()
}

/// A level <transform>: see `level::transform`.
fn transform_of(e: &Element) -> Option<Mat4> {
    super::level::transform(&floats(e.child(h("transform"))))
}

/// The entries of a trigger element, in order: each `<base>` with its container's attributes.
fn entries(e: &Element) -> Vec<Entry> {
    let Some(list) = e.child(H_ENTRIES) else { return vec![] };
    list.children.iter().filter_map(|c| {
        let (base, extra) = if c.name == h("base") { (c, vec![]) } else { (c.child(h("base"))?, c.attrs.clone()) };
        Some(Entry {
            kind: int(base, h("Type"), 0),
            signal: int(base, h("signal"), -1),
            action: int(base, h("action"), act::OPERATE),
            match_id: int(base, h("match-id"), 0),
            disable_when_spent: flag(base, H_DISABLE_WHEN_SPENT),
            limit: int(base, H_LIMIT, i64::from(i32::MAX)),
            used: int(base, H_USED, 0),
            extra,
        })
    }).collect()
}

/// A detector's `<filter>` (see `Filter`); without one it admits anything, any team.
fn filter(e: &Element) -> Filter {
    let Some(f) = e.child(h("filter")) else { return Filter { alignment: -1, ..Default::default() } };
    Filter {
        squad_types: flag(f, H_SQUAD_TYPES),
        other_types: flag(f, H_OTHER_TYPES),
        characters: flag(f, H_ANY_CHARACTER),
        human: flag(f, H_HUMAN),
        invert: flag(f, H_INVERT),
        alignment: int(f, h("alignment"), -1),
        objects: names(f, h("object")),
        object_types: names(f, h("object-type")),
    }
}

/// The class-specific attributes of a trigger element (see `Class`).
fn class(e: &Element) -> Class {
    let tag = e.name;
    if tag == h("router-trigger") {
        Class::Router { filters: flag(e, H_ROUTER_FILTERS), out_signal: int(e, h("out-signal"), -1) }
    } else if tag == h("sound-trigger") {
        // (the constructor 0x1fce50: volume, priority and both distances -1, the rest 0)
        Class::Sound(SoundTrigger {
            sound: name_of(e, h("sound-object")),
            looping: flag(e, h("enable-looping")),
            kind: int(e, h("Type"), 0),
            hardpoint: name_of(e, h("HARDPOINT")),
            near: flag(e, H_SOUND_NEAR),
            hush: flag(e, H_SOUND_HUSH),
            fade_in: float(e, H_SOUND_FADE_IN, 0.0),
            fade_out: float(e, H_SOUND_FADE_OUT, 0.0),
            max_distance: float(e, h("max-distance"), -1.0),
            min_distance: float(e, H_SOUND_MIN_DISTANCE, -1.0),
            volume: float(e, h("volume"), -1.0),
            priority: int(e, h("priority"), -1),
        })
    } else if tag == h("dialog-trigger") {
        Class::Dialog { dialog: name_of(e, h("dialog")), hush: e.attr(H_SOUND_HUSH).and_then(|v| v.as_i64()).is_none_or(|v| v != 0) }
    } else if tag == H_MESSAGE_TRIGGER {
        // (the constructor leaves every field 0)
        let line = |n: usize| HintLine { show: flag(e, H_LINE_SHOW[n]), kind: int(e, H_LINE_KIND[n], 0), vb: int(e, H_LINE_VB[n], 0),
                                         text: name_of(e, H_LINE_TEXT[n]) };
        Class::Message { lines: [line(0), line(1)] }
    } else if tag == H_INPUT_TRIGGER {
        Class::Input { controller: int(e, h("controller"), 4), pad_input: int(e, H_INPUT_PAD, 0), vb: int(e, h("virtual-button"), 0) }
    } else if tag == h("menu-trigger") {
        Class::Menu { menu: name_of(e, h("menu")), title: name_of(e, h("Title")), message: name_of(e, h("message")) }
    } else if tag == h("event-trigger") {
        let filter = e.attr(h("event-filter")).and_then(|v| v.as_hash()).filter(|&f| f != h("")).unwrap_or(EVENT_FILTER_NONE);
        Class::Event { event: int(e, h("event-id"), 0), filter }
    } else if tag == h("timer-trigger") {
        Class::Timer { running: flag(e, h("enable-timer")), looping: flag(e, h("enable-looping")), stops: flag(e, H_TIMER_STOPS),
                       initial: float(e, h("initial-value"), 0.0), current: float(e, h("current-value"), 0.0) }
    } else if tag == h("calculator-trigger") {
        Class::Calculator { counter: int(e, h("counter"), 0), target: int(e, h("target"), 0), test: int(e, H_CALC_TEST, 0) }
    } else if tag == h("spawn-trigger") {
        // (the constructor's spawn fade, +0xdc = 2.0 when the attribute isn't given: 0x1fd6e7)
        Class::Spawn { template: name_of(e, H_TEMPLATE), copy_name: name_of(e, H_COPY_NAME), ai_point: name_of(e, H_AI_POINT),
                       fade: float(e, H_SPAWN_FADE, 2.0), delay: float(e, H_SPAWN_DELAY, 0.0), rearm: flag(e, H_REARM),
                       member_check: e.attr(H_MEMBER_CHECK).and_then(|v| v.as_i64()).is_none_or(|v| v != 0) }
    } else if tag == h("plate-detector") || tag == h("proximity-detector") || tag == H_DAMAGE_PLATE || tag == H_DAMAGE_SPHERE {
        let volume = if tag == h("plate-detector") {
            let s = floats(e.child(h("size")));
            // (the constructor FUN_001f98f0 sets 2 2 2 before the parser; every plate in the data has a size)
            Volume::Plate(if s.len() >= 3 { Vec3::new(s[0], s[1], s[2]) } else { Vec3::splat(PLATE_DEFAULT_SIZE) })
        } else if tag == H_DAMAGE_PLATE {
            // (a plate detector underneath, FUN_001fa8f0 -> FUN_001f9d40: its `size` is the box's
            // half-extents, no `radius` anywhere in the 19 plates)
            let s = floats(e.child(h("size")));
            Volume::Plate(if s.len() >= 3 { Vec3::new(s[0], s[1], s[2]) } else { Vec3::splat(PLATE_DEFAULT_SIZE) })
        } else if tag == H_DAMAGE_SPHERE {
            // (a proximity detector underneath, FUN_001fa740 -> FUN_001fa520: its `radius` (h_1d05c4b2),
            // the constructor FUN_001fa680's 5 when the data gives none; no `size` anywhere in the 41)
            Volume::Sphere(float(e, h("radius"), SPHERE_DEFAULT_RADIUS))
        } else {
            Volume::Sphere(float(e, h("radius"), 1.0))
        };
        // (the two damage classes read the same three attributes into their damage block: the
        // plate's FUN_001fa8f0, the sphere's FUN_001fa740; their constructors give 0, 0 and 1)
        let damage = (tag == H_DAMAGE_PLATE || tag == H_DAMAGE_SPHERE).then(|| PlateDamage {
            amount: float(e, H_PLATE_AMOUNT, 0.0),
            falloff: int(e, H_PLATE_FALLOFF, 0),
            damage_type: int(e, h("damage-type"), 1),
        });
        Class::Detector { volume, filter: filter(e), keep_when_disabled: flag(e, H_KEEP_WHEN_DISABLED), phantom: name_of(e, H_PHANTOM), damage }
    } else if tag == h("radar-trigger") {
        // (the constructor 0x2073b0: +0x40 0, +0x44 0, +0x48 1)
        Class::Radar { contact: int(e, h("radar-contact"), 0).clamp(0, 255) as u8, time: float(e, H_RADAR_TIME, 0.0),
                       cue: e.attr(H_RADAR_CUE).and_then(|v| v.as_i64()).is_none_or(|v| v != 0) }
    } else if tag == h("expression-trigger") {
        // (the constructor 0x207150 sets +0x40 to 1, BASE, before the parser; the game stores
        // whatever number the data gives, and the face reads 0..6)
        Class::Expression { expression: int(e, h("expression"), 1).clamp(0, 6) as usize }
    } else if tag == h("anim-trigger") {
        Class::Anim
    } else if tag == h("destroyer-trigger") {
        Class::Destroyer
    } else if tag == h("gamevar-trigger") {
        let read = |k: u32| e.child(k).map(|o| Operand {
            kind: int(o, H_OPERAND_KIND, operand::GAMEFLAG),
            invert: flag(o, H_OPERAND_INVERT),
            path: names(o, h("gameflag")),
            constant: float(o, h("constant"), 0.0),
        }).unwrap_or_default();
        Class::Gamevar { op: int(e, H_GAMEVAR_OP, op::EQUAL), operands: H_OPERANDS.map(read) }
    } else if tag == h("score-trigger") {
        // (the constructor 0x20bb30: +0x40 0, +0x44 the null name, +0x48 |= 7: every flag on
        // when the data doesn't say)
        let on = |k: u32| e.attr(k).and_then(|v| v.as_i64()).is_none_or(|v| v != 0);
        Class::Score { amount: float(e, h("amount"), 0.0), key: name_of(e, H_SCORE_KEY), keyed: on(H_SCORE_KEYED), flag0: on(H_SCORE_FLAG0),
                       scaled: on(H_SCORE_SCALED) }
    } else if tag == H_LEVEL_OVER_TRIGGER {
        Class::LevelOver { ends_mission: e.attr(H_ENDS_MISSION).and_then(|v| v.as_i64()).is_none_or(|v| v != 0) }
    } else if tag == h("zone-trigger") {
        Class::Zone { next: e.attr(H_NEXT_ZONE).and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase() }
    } else if tag == H_RELAY {
        Class::Relay { keep: flag(e, H_RELAY_KEEP) }
    } else if tag == H_PROPERTY {
        Class::Property { reticule: int(e, H_PROPERTY_RETICULE, 0), flag: flag(e, H_PROPERTY_FLAG), kind: int(e, H_PROPERTY_KIND, 0),
                          time: float(e, H_PROPERTY_TIME, 0.0) }
    } else if tag == h("ai-trigger") {
        Class::Ai(ai_trigger(e))
    } else if tag == h("mover-trigger") {
        Class::Mover(mover(e))
    } else if tag == H_POPULATION {
        // (constructor 0x20b620: +0x40 threshold 0, +0x44 skip squad true)
        Class::Population { threshold: int(e, H_POPULATION_THRESHOLD, 0),
                            skip_squad: e.attr(H_POPULATION_SKIP_SQUAD).and_then(|v| v.as_i64()).is_none_or(|v| v != 0) }
    } else {
        Class::Other
    }
}

/// The population trigger's element, h_f7db632b (vtable 0x395b88; the class's name isn't in the
/// data): 15 on m03_c, the "Lonesome Death of Edward Kingman" mission, whose chain checks the
/// living enemies' count after Kingman's death. See `Class::Population`.
pub const H_POPULATION: u32 = 0xF7DB_632B;
/// A population trigger's h_f8246c0e (+0x40, FUN_0020b350): the count at or under which OPERATE
/// sends TRUE (50 on ten of m03_c's, 0 on its five others).
const H_POPULATION_THRESHOLD: u32 = 0xF824_6C0E;
/// A population trigger's h_e053c159 (+0x44, FUN_0020b350): leave the characters in a
/// player-controlled squad out of the count (true by its constructor 0x20b620; true on all 15 of
/// m03_c's).
const H_POPULATION_SKIP_SQUAD: u32 = 0xE053_C159;
/// The level-over-trigger's element name: h_1f07be84, which "level-over-trigger" hashes to.
pub const H_LEVEL_OVER_TRIGGER: u32 = 0x1F07_BE84;
/// A level-over-trigger's h_18f66101 (+0x40, FUN_00207f20): the mission ends (else the zone).
const H_ENDS_MISSION: u32 = 0x18F6_6101;
/// A zone-trigger's h_14b0089f (+0x44, FUN_00207d80): the next zone's file name ("m01_b").
const H_NEXT_ZONE: u32 = 0x14B0_089F;
/// The subject relay's element, h_0cb602d0 (vtable 0x395308; its parser FUN_002012c0 reads
/// h_f49c30af, its handler is 0x201310; the class's name isn't in the data): 122 in the campaign
/// (the teleporter pads' plate -> relay -> warp) and 39-77 per multiplayer map, where each pickup
/// spawn-trigger's OPERATED goes through one to the timer that respawns the pickup (sdm_e34's
/// h_f106c777 -> h_0021e47f, #278). See `Class::Relay`.
pub const H_RELAY: u32 = 0x0CB6_02D0;
/// A subject relay's h_f49c30af (+0x40, FUN_002012c0): the binding stays after the event has
/// passed (0x201310 undoes it with FUN_001fea10 only when it's false). True on every pickup relay
/// of the multiplayer maps (sdm_e34's 54); false on some of the campaign's (m04_c's).
const H_RELAY_KEEP: u32 = 0xF49C_30AF;
/// The property trigger's element, h_14cccfaa (vtable 0x395780; the class's name isn't in the
/// data): 52 over the game's levels (the campaign's, the tutorial's and sdm_e34's). See
/// `Class::Property`.
pub const H_PROPERTY: u32 = 0x14CC_CFAA;
/// A property trigger's h_e92285dc (+0x40, FUN_0020b680): the reticule-action it sets on its
/// object (RACT_: 0 none, 1 use, 2 pickup, 3 lock, 6 special use; the name table 0x3beb64). The
/// handler stores its low byte at the object's +0x79 (0x20b826) and, for a non-zero one on an
/// object not yet in the world's update list, puts it there (0x20b842, FUN_000e0350).
const H_PROPERTY_RETICULE: u32 = 0xE922_85DC;
/// A property trigger's h_e8ce605a (+0x44): bit 0 goes to the object's +0x71 bit 6 (0x20b854).
const H_PROPERTY_FLAG: u32 = 0xE8CE_605A;
/// A property trigger's h_06761f1c (+0x48): the special action (SA_, the table 0x3bec64) it gives an
/// object it makes a special use (a 6: 0x20b868-0x20b87a stores it at the object's +0x110, the field a
/// placement's h_0b8f1337 fills: `level::SpecialAction`, #145).
const H_PROPERTY_KIND: u32 = 0x0676_1F1C;
/// A property trigger's h_ea199c91 (+0x4c): that action's time in seconds, +0x114 (a placement's
/// h_ed287bc6; 0.34 on two of e16's, whose triggers set reticule-action 0, so it's never used).
const H_PROPERTY_TIME: u32 = 0xEA19_9C91;

/// Every trigger of a level file's elements (`all`, its walk), in the file's order.
pub fn read(all: &[&Element]) -> Vec<Trigger> {
    all.iter().filter(|e| e.attr(H_DISABLE_AFTER_ENTRY).is_some()).map(|e| Trigger {
        tag: e.name,
        name: name_of(e, h("name")),
        enabled: flag(e, h("enabled")),
        disable_after_entry: flag(e, H_DISABLE_AFTER_ENTRY),
        disable_after_event: flag(e, H_DISABLE_AFTER_EVENT),
        die_after_event: flag(e, H_DIE_AFTER_EVENT),
        dead: flag(e, H_DEAD),
        id: int(e, h("iD"), 0),
        entries: entries(e),
        targets: object_list(e, H_TARGETS),
        objects: object_list(e, H_OBJECTS),
        transform: transform_of(e),
        class: class(e),
        element: (*e).clone(),
    }).collect()
}

/// A short name of a trigger class for logs: the element's name without "-trigger", or what the
/// unnamed classes do (leads §5).
pub fn class_name(tag: u32) -> String {
    /// The class elements named in the data (their names hash to the tags).
    const NAMED: [&str; 27] = ["router-trigger", "timer-trigger", "calculator-trigger", "spawn-trigger", "plate-detector", "proximity-detector",
        "anim-trigger", "destroyer-trigger", "sound-trigger", "dialog-trigger", "script-trigger", "letterbox-trigger", "warp-trigger",
        "radar-trigger", "menu-trigger", "gamevar-trigger", "score-trigger", "evaluate-trigger", "event-trigger", "camera-trigger",
        "effect-trigger", "ai-trigger", "level-over-trigger", "zone-trigger", "turret-trigger", "expression-trigger", "mover-trigger"];
    if let Some(n) = NAMED.iter().find(|n| h(n) == tag) {
        return n.trim_end_matches("-trigger").to_string();
    }
    match tag {
        0xE9B3_AE8E => "message".into(),
        0xE2B9_C3A2 => "input".into(),
        0x10EC_B459 => "waypoint".into(),
        H_PROPERTY => "property".into(),
        H_DAMAGE_PLATE => "damage-plate".into(),
        H_DAMAGE_SPHERE => "damage-sphere".into(),
        H_RELAY => "relay".into(),
        H_POPULATION => "population".into(),
        t => format!("h_{t:08x}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An element named `name` with `attrs` and `children`.
    fn el(name: u32, attrs: Vec<(u32, Value)>, children: Vec<Element>) -> Element {
        Element { name, attrs, children, text: None }
    }

    /// The names the damage classes are told by hash to the game's own: the element names recovered
    /// by hashing (todo/m09-axe-doors leads §9) and the attribute hashes FUN_001fa520 / FUN_001fa740
    /// compare in default.xbe (`radius` 0x1d05c4b2, `damage-type` 0x147dc0d0, h_e022d922,
    /// h_18499bb9), and the factory's two type hashes (0x1e966ec0 `trigger_damage`, 0xf7cee13f
    /// `trigger_damage_plate`).
    #[test]
    fn the_damage_classes_are_told_by_their_hashes() {
        assert_eq!(h("damage-proximity-detector"), H_DAMAGE_SPHERE);
        assert_eq!(h("damage-plate-detector"), H_DAMAGE_PLATE);
        assert_eq!(h("radius"), 0x1d05_c4b2);
        assert_eq!(h("damage-type"), 0x147d_c0d0);
        assert_eq!(h("damage-falloff"), H_PLATE_FALLOFF);
        assert_eq!(h("damage-per-second"), H_PLATE_AMOUNT);
        assert_eq!(h("trigger_damage"), 0x1e96_6ec0);
        assert_eq!(h("trigger_damage_plate"), 0xf7ce_e13f);
    }

    /// m09_b's B2 damage spheres as the level file has them (`trigger_damage622`, h_09c72dc7: radius 5,
    /// BLADED 20, flat, squad types, at (3.70, 10.68, -326.41)): read as the proximity detector's ball
    /// with the damage block, the filter kept; and a sphere with no `radius` or damage attributes
    /// takes its constructor's values (FUN_001fa680: radius 5, amount 0, falloff 0, BALLISTIC).
    #[test]
    fn a_damage_sphere_is_a_ball_that_hurts() {
        let sphere = |attrs: Vec<(u32, Value)>| {
            let mut a = vec![(h("name"), Value::Hash(0x09C7_2DC7)), (h("enabled"), Value::Bool(true)), (H_DISABLE_AFTER_ENTRY, Value::Bool(false))];
            a.extend(attrs);
            el(H_DAMAGE_SPHERE, a, vec![el(h("filter"), vec![(H_SQUAD_TYPES, Value::Bool(true)), (h("alignment"), Value::Int(-1))], vec![])])
        };
        let e = sphere(vec![(h("radius"), Value::Int(5)), (h("damage-type"), Value::Int(2)), (H_PLATE_FALLOFF, Value::Int(0)), (H_PLATE_AMOUNT, Value::Int(20))]);
        let t = &read(&[&e])[0];
        let Class::Detector { volume, filter, damage, .. } = &t.class else { panic!("not read as a detector: {:?}", t.class) };
        assert!(matches!(volume, Volume::Sphere(r) if *r == 5.0), "{volume:?}");
        assert_eq!(volume.falloff_radius(), 5.0);
        assert!(filter.squad_types && !filter.characters);
        let d = damage.expect("a damage sphere has its damage block");
        assert_eq!((d.amount, d.falloff, d.damage_type), (20.0, 0, 2));
        assert_eq!(class_name(t.tag), "damage-sphere");
        // (nothing given: the constructor's values)
        let bare = sphere(vec![]);
        let t = &read(&[&bare])[0];
        let Class::Detector { volume, damage, .. } = &t.class else { panic!("not read as a detector: {:?}", t.class) };
        assert!(matches!(volume, Volume::Sphere(r) if *r == SPHERE_DEFAULT_RADIUS));
        let d = damage.expect("a damage sphere has its damage block");
        assert_eq!((d.amount, d.falloff, d.damage_type), (0.0, 0, 1));
        // (a plain proximity detector hurts nobody)
        let plain = el(h("proximity-detector"), vec![(h("enabled"), Value::Bool(true)), (H_DISABLE_AFTER_ENTRY, Value::Bool(false)), (h("radius"), Value::Int(8))], vec![]);
        let Class::Detector { volume, damage, .. } = &read(&[&plain])[0].class else { panic!("not a detector") };
        assert!(matches!(volume, Volume::Sphere(r) if *r == 8.0) && damage.is_none());
    }

    /// e23's first GUTTERBALL ai-trigger as the level file has it (h_0fdbd8ac): its flags, its settings
    /// and its list, a GOAL_ATTACK_SM_GUTTERBALL with no timeout and five unused records of Type 0; the
    /// constructor's values (0x1fc9d0) where the element gives none (`player-command` -1, h_0886701d on).
    #[test]
    fn an_ai_triggers_goal_list_is_read() {
        let record = |goal: i64| el(H_AI_GOALS, vec![
            (H_AI_GOAL_BIT2, Value::Bool(false)), (H_AI_GOAL_UNTIMED, Value::Bool(false)), (H_AI_GOAL_UNLOCKS, Value::Bool(false)),
            (h("Type"), Value::Int(goal)), (h("timeout"), Value::Int(-1)), (h("world-point"), Value::Str(String::new())),
            (h("exit-event"), Value::Int(0)), (H_AI_GOAL_FILTER, Value::Hash(EVENT_FILTER_NONE)), (H_AI_GOAL_OBJECT, Value::Str(String::new())),
        ], vec![]);
        let mut list = vec![record(115)];
        list.extend((0..5).map(|_| record(0)));
        let e = el(h("ai-trigger"), vec![
            (h("name"), Value::Hash(0x0FDB_D8AC)), (h("enabled"), Value::Bool(true)), (H_DISABLE_AFTER_ENTRY, Value::Bool(false)),
            (H_AI_NO_OBJECTS, Value::Bool(false)), (H_AI_POP_UNLOCKED, Value::Bool(false)), (H_AI_POP_TO_BOTTOM, Value::Bool(false)),
            (h("personality"), Value::Str(String::new())), (h("alignment"), Value::Int(1)), (h("event"), Value::Int(0)),
            (H_AI_LOCOMOTION, Value::Int(0)),
        ], vec![
            el(H_OBJECTS, vec![(h("objects"), Value::List(vec![Value::Hash(0xF8B2_6376)]))], vec![]),
            el(H_AI_GOALS, vec![], list),
        ]);
        let t = &read(&[&e])[0];
        assert_eq!(t.objects, vec![0xF8B2_6376]);
        let Class::Ai(ai) = &t.class else { panic!("not read as an ai-trigger: {:?}", t.class) };
        assert_eq!((ai.personality, ai.command, ai.alignment, ai.event, ai.locomotion), (0, -1, 1, 0, 0));
        assert!(ai.avoid && !ai.pop_unlocked && !ai.pop_to_bottom && !ai.no_objects);
        assert_eq!(ai.goals.len(), 6);
        assert_eq!((ai.goals[0].goal, ai.goals[0].timeout, ai.goals[0].point, ai.goals[0].object), (115, -1.0, 0, 0));
        assert_eq!(ai.goals[0].filter, EVENT_FILTER_NONE);
        assert!(ai.goals[1..].iter().all(|g| g.goal == 0));
    }

    /// The names the mover-trigger's parser FUN_002051a0 compares, by hash (#747): `move-speed` is
    /// h_f4d2bb39 (recovered for the draft), the rest as the decoder shows them; m02_a's
    /// trigger_mover516 (h_12c9d741, levels-m02_a.xml line 6821) read as the file has it: up (move-type
    /// 0, axis 1) to 3 m in 1 s from its start-transform, the bridge's own placement; and one that
    /// gives nothing takes the constructor FUN_001fcc60's zeros and the identity.
    #[test]
    fn a_mover_trigger_is_read() {
        assert_eq!(h("move-speed"), 0xF4D2_BB39);
        assert_eq!(h("move-type"), 0x1048_FBD6);
        assert_eq!(h("move-axis"), 0x110B_6663);
        assert_eq!(h("state"), 0x0F80_84C9);
        assert_eq!(h("amount"), 0xE01A_523C);
        assert_eq!(h("start-amount"), 0xF878_1A79);
        assert_eq!(h("part-name"), 0x10DB_0F04);
        assert_eq!(h("start-transform"), 0x0AFC_91C1);
        assert_eq!(h("trigger_mover516"), 0x12C9_D741);
        let start = "0.78279 0.149721 -0.604006 -0.167766 0.985461 0.026852 0.599244 0.080313 0.796527 -46.50946 14.25171 -103.5335";
        let e = el(h("mover-trigger"), vec![
            (h("name"), Value::Hash(0x12C9_D741)), (h("enabled"), Value::Bool(true)), (H_DISABLE_AFTER_ENTRY, Value::Bool(false)),
            (H_MOVER_RUNNING, Value::Bool(false)), (H_MOVER_TAKES_START, Value::Bool(false)), (h("move-type"), Value::Int(0)),
            (h("state"), Value::Int(0)), (h("move-axis"), Value::Int(1)), (h("move-speed"), Value::Int(1)), (H_MOVER_END, Value::Int(3)),
            (h("amount"), Value::Int(0)), (h("start-amount"), Value::Int(0)), (h("part-name"), Value::Hash(0xF346_44AD)),
        ], vec![
            el(H_ENTRIES, vec![], vec![el(h("base"), vec![(h("Type"), Value::Int(0)), (h("signal"), Value::Int(0)), (h("action"), Value::Int(30)),
                                                           (h("match-id"), Value::Int(0)), (H_LIMIT, Value::Int(2147483647))], vec![])]),
            el(H_OBJECTS, vec![(h("objects"), Value::List(vec![Value::Hash(0xF346_44AD)]))], vec![]),
            Element { name: h("start-transform"), attrs: vec![], children: vec![],
                      text: Some(Value::List(start.split(' ').map(|f| Value::Float(f.parse().unwrap())).collect())) },
        ]);
        let t = &read(&[&e])[0];
        assert_eq!(class_name(t.tag), "mover");
        assert_eq!(t.objects, vec![0xF346_44AD]);
        assert_eq!((t.entries[0].signal, t.entries[0].action), (sig::ENTER_DETECTOR, act::MOVE_FORWARD));
        let Class::Mover(m) = &t.class else { panic!("not read as a mover: {:?}", t.class) };
        assert_eq!((m.move_type, m.axis, m.end, m.start, m.time, m.amount, m.state), (0, 1, 3.0, 0.0, 1.0, 0.0, 0));
        assert_eq!((m.part, m.running, m.takes_start), (0xF346_44AD, false, false));
        assert!(m.start_transform.w_axis.truncate().distance(Vec3::new(-46.50946, 14.25171, -103.5335)) < 1e-4);
        // (the rotation read as a level <transform> is: columns are the object's axes)
        assert!((m.start_transform.y_axis.truncate() - Vec3::new(0.149721, 0.985461, 0.080313)).length() < 1e-5);
        let bare = el(h("mover-trigger"), vec![(h("enabled"), Value::Bool(true)), (H_DISABLE_AFTER_ENTRY, Value::Bool(false))], vec![]);
        let Class::Mover(m) = read(&[&bare])[0].class else { panic!("not read as a mover") };
        assert_eq!(m, MoverTrigger { move_type: 0, axis: 0, end: 0.0, start: 0.0, time: 0.0, amount: 0.0, state: 0, start_transform: Mat4::IDENTITY, part: 0,
                                     running: false, takes_start: false });
    }

    /// e06's two expression-triggers as the level file has them (levels-e06.xml 13791-13806):
    /// Brutus's `trigger_expression_brutus` (h_fafcb2d3) with `expression="0"` (ANGRY) and the first
    /// Hawk's `trigger_expression_hawk_1` (h_edd6fdd4) with `expression="4"` (HAPPY), each with the
    /// one spawn-trigger it works on among its objects; one that gives none takes the constructor's
    /// BASE (0x207150 stores 1 at +0x40 before the parser). The names are the game's, by hashing.
    #[test]
    fn an_expression_trigger_keeps_its_expression() {
        assert_eq!(h("expression-trigger"), 0xF767_5C42);
        assert_eq!(h("expression"), 0xF556_D7B6);
        assert_eq!(h("trigger_expression_brutus"), 0xFAFC_B2D3);
        assert_eq!(h("trigger_expression_hawk_1"), 0xEDD6_FDD4);
        let trigger = |name: u32, expression: Option<i64>, object: u32| {
            let mut a = vec![(h("name"), Value::Hash(name)), (h("enabled"), Value::Bool(true)), (H_DISABLE_AFTER_ENTRY, Value::Bool(false))];
            a.extend(expression.map(|x| (h("expression"), Value::Int(x))));
            el(h("expression-trigger"), a, vec![el(H_OBJECTS, vec![(h("objects"), Value::List(vec![Value::Hash(object)]))], vec![])])
        };
        let (brutus, hawk, bare) = (trigger(0xFAFC_B2D3, Some(0), 0x1464_0A2E), trigger(0xEDD6_FDD4, Some(4), 0x18DA_3153), trigger(1, None, 2));
        let read = read(&[&brutus, &hawk, &bare]);
        let kinds: Vec<usize> = read.iter().map(|t| match t.class { Class::Expression { expression } => expression, ref c => panic!("not read as an expression-trigger: {c:?}") }).collect();
        assert_eq!(kinds, vec![0, 4, 1]);
        assert_eq!(read[0].objects, vec![0x1464_0A2E]);
        assert_eq!(read[1].objects, vec![0x18DA_3153]);
        assert_eq!(class_name(read[0].tag), "expression");
    }

    /// m03_c's population triggers h_f7db632b: h_f8246c0e (+0x40) is the count threshold, 50 on
    /// ten and 0 on five, and h_e053c159 (+0x44) leaves the player-controlled squad out, true on
    /// all 15; the constructor 0x20b620 gives 0 and true where the data gives none.
    #[test]
    fn a_population_trigger_keeps_its_threshold_and_squad_skip() {
        assert_eq!(H_POPULATION, 0xF7DB_632B);
        let trigger = |attrs: Vec<(u32, Value)>| {
            let mut a = vec![(h("name"), Value::Hash(0x00B3_2F46)), (h("enabled"), Value::Bool(true)), (H_DISABLE_AFTER_ENTRY, Value::Bool(false))];
            a.extend(attrs);
            el(H_POPULATION, a, vec![])
        };
        let fifty = trigger(vec![(H_POPULATION_THRESHOLD, Value::Int(50)), (H_POPULATION_SKIP_SQUAD, Value::Bool(true))]);
        let none = trigger(vec![(H_POPULATION_THRESHOLD, Value::Int(0)), (H_POPULATION_SKIP_SQUAD, Value::Bool(true))]);
        let bare = trigger(vec![]);
        let skip_off = trigger(vec![(H_POPULATION_SKIP_SQUAD, Value::Bool(false))]);
        let read = read(&[&fifty, &none, &bare, &skip_off]);
        let got: Vec<(i64, bool)> = read.iter().map(|t| match t.class {
            Class::Population { threshold, skip_squad } => (threshold, skip_squad),
            ref c => panic!("not read as a population trigger: {c:?}"),
        }).collect();
        assert_eq!(got, vec![(50, true), (0, true), (0, true), (0, false)]);
        assert_eq!(class_name(H_POPULATION), "population");
    }
}
