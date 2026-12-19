//! The Power Blade (#145, Hawk's half; todo/145-hawk-actions spec.md §3, leads.md §3): the item every
//! Hawk keeps in her skill holder and swings with LT from the item box's last entry. Written from
//! default.xbe's code (the addresses are in the comments and in viewer/docs/code-map/) and checked
//! against the takes (take06 swings at the air, take08-10 hits on a frozen Soldier, take11 a kill,
//! take16 the stealth drain, take18 a held LT and a swing on the run).
//!
//!  - **The item** (`carried`): Hawk's skill's +0x134 (0x13cef0) names the PwrBld h_f6b07f87
//!    (game-options' h_1883630e, play_skills.rs `holder_item`); her +0x5c (0x13d2b0) fills her skill holder
//!    (inv+0x1ac) with one (FUN_0014cc90 at 0x13014f). The item box offers it after the last stack as
//!    the pair (10, -2) (FUN_0014d960; play_itembox.rs): its icon h_f00a60c5, "PwrBld", no count.
//!  - **The use** (`use_blade`): LT on it is IOU_SKILL_MELEE_ATTACK (8): FUN_00121170 ->
//!    FUN_00123340, which plays the character type's OMT_MELEE_ATTACK_A (28) overlay, Hawk's
//!    `silent_kill` (1.467 s, blended in over its 0.1 s transition), and takes the overlay's weapon
//!    h_e8f3c573 for char+0x76c, whose Damage the sweeps deal. No target, facing or distance is
//!    tested: it swings at the air. One swing a press (the item box's lock, take18).
//!  - **The swing** (`Swing`, `step`): the clip's events, FUN_00117660's handlers, at its clip times:
//!    0.100 the blade into the hand holder (0x117895); 0.233 its place state 2 (0x1188c2: the item's
//!    event 4, the extend sound h_fefd4d04 and the model's clip, FUN_000cdcb0 mode 0; the item's effect
//!    h_e7af0e22, the glow and its light; the effect object h_1531db8a, the ribbons, FUN_00117580; the
//!    left hand's melee bit on with its timer at 0); 0.333 the bit on, its timer 0 (0x11810c); 1.100 the
//!    bit off (0x118819); 1.233 place state 1 (0x11812c: the item's event 5, the retract sound
//!    h_f36998bc and the model's clip played back, FUN_000cdcb0 mode 3; the ribbons taken,
//!    FUN_00117620; the bit off); 1.333 out of the hand (0x118667), the item out of the world and its
//!    attached effects stopped (the glow). Laid over the upper body on the move (take18: her legs run on through it) and
//!    the whole body standing, as the other overlays.
//!  - **The sweeps** (0x123740, `sweep`): while the bit is on, a sweep each game frame its timer is out,
//!    the timer then 0.2 s; FUN_00123850's five casts from the L Hand node along the aim's flat forward,
//!    the hand and the aim taken at the sweep's game frame; each that meets a
//!    character deals FUN_00123430's hit (`land`): the weapon's 78 x 0.2 x the struck part's factor
//!    x5 from behind x0.3 on the attacker's own squad x5 on a victim that hasn't identified the
//!    attacker, then the victim's difficulty step and POWERBLADE (11) factor (0x22d0b0 -> 0x125600).
//!  - **Stealth** (play_skills.rs `Stealth`): the drain x5 while the blade is in the hand
//!    (FUN_0013d030, `STEALTH_DRAIN`), the kill line 13601f7b (0x13d300), nothing taken for the use
//!    (0x13d340).
//!  - **Silence**: the melee path posts no hearing event (FUN_0004d230 and FUN_0004d490 have no caller
//!    in it, leads §3.6): nothing here posts one. A kill still tells the friends (play_alarm.rs).
//!
//! Test hooks: `BF_TEST_ITEM=PwrBld` selects it, `BF_TEST_ITEM_USE=<s>[,<s>...]` or
//! `BF_TEST_ITEM_INPUT="<s>:lt:<hold s>"` presses LT; `BF_BLADE_LOG=1` logs each swing's events,
//! sweeps and casts (`BF_COMBAT_LOG=1` each hit's factors, play_damage.rs).

use super::*;
use bf_viewer::ale_fx::{AleAssets, AleEffect, Compiled, TakenAway};
use bf_viewer::bf::character_type::CharacterType;
use bf_viewer::level_scene::Animated;

/// OMT_MELEE_ATTACK_A (28; the OMT_ name table near 0x3bfc88): the overlay FUN_00123340 plays for an
/// IOU_SKILL_MELEE_ATTACK use. Hawk's `silent_kill` (ms_hawk.xml) is the data's only one.
const OMT_MELEE_ATTACK_A: i64 = 28;
/// The swing clip's events (FUN_00117660's handlers; their times on `Sc_w1/w2_silent_kill`'s channel):
/// 031e98d4 at 0.100 (0x117895): with an item in the skill holder and the pending holder, char+0x7e8 =
/// 1 and the pending holder's item into the hand holder (inv+0x110), place state 1.
const EV_IN_HAND: u32 = 0x031E_98D4;
/// e7e78455 at 0.233 (0x1188c2): place state 2 (the item's event 4), the model's clip h_f2f2305d played
/// (FUN_000cdcb0 mode 0: the world's object-animation queue, todo/145 answers §5), the ribbons' effect
/// object made (FUN_00117580), char+0x77c bit 0 on and the timer +0x774 at 0.
const EV_EXTEND: u32 = 0xE7E7_8455;
/// 1342def2 at 0.333 (0x11810c): bit 0 on, its timer at 0 again.
const EV_MELEE_ON: u32 = 0x1342_DEF2;
/// e3f05d60 at 1.100 (0x118819): bit 0 off.
const EV_MELEE_OFF: u32 = 0xE3F0_5D60;
/// 152e8939 at 1.233 (0x11812c): place state 1 (the item's event 5), the model's clip played back
/// (FUN_000cdcb0 mode 3, 0x1181da), the ribbons' object killed (FUN_00117620), bit 0 off.
const EV_RETRACT: u32 = 0x152E_8939;
/// 1da39f39 at 1.333 (0x118667): with char+0x7e8 set, place state 0 and the hand holder's +0x38 puts
/// the item away; inv+0x1c8 bit 0 (the use under way) cleared; char+0x7e8 = 0.
const EV_PUT_AWAY: u32 = 0x1DA3_9F39;
/// The item's `<event state>` a place-state change plays (FUN_0014a780: 1 -> 2 is event 4, 2 -> 1
/// event 5): the PwrBld's 4 sounds h_fefd4d04 (the extend, wave h_e39b9e35), its 5 h_f36998bc (the
/// retract, wave h_f93dc2fc); both name the model's clip (animation-index 0).
const EVENT_EXTEND: i64 = 4;
const EVENT_RETRACT: i64 = 5;
/// A clip event is taken in the game frame whose span holds it, the frame's end within this (s): the
/// events are written at whole 30 Hz frames (0.233 is 7/30 s), which the frames' f32 sums reach a
/// hair either side of. The demo's.
const EVENT_SLACK: f32 = 1e-4;
/// The sweep timer's reset (s): [0x3c0600] = 0.2, which 0x123740 sets after each sweep (and hands
/// FUN_00123850 as the hits' factor, `SWEEP_FACTOR`).
const SWEEP_TIME: f32 = 0.2;
/// The slack (s) the demo's timer test takes (`Swing::tick`): the demo's choice, to count the frames
/// as the console does.
///
/// The game's rule (0x123740):
/// - its test comes before the count: `fcomp` against 0.0 ([0x3a4f88]), `test ah, 0x41`, the sweep
///   at 0 or under (0x12375d-0x12376e);
/// - a sweep reloads exactly SWEEP_TIME, with nothing of the frame carried (0x123783-0x12378b);
/// - otherwise the timer takes the character update's dt off (0x123793-0x12379d; the dt is
///   FUN_0011caa0's, pushed at 0x11cee8);
/// - so a frame that sweeps doesn't count.
///
/// The extend (0.233) and the second set (0.333) set the bit and the timer to 0 (0x118970 ->
/// 0x1181f3 / 0x118200; 0x11810f / 0x11811d with the handler's EBX 0 from 0x117670), so each sweeps
/// in its own frame. The event at 1.100 clears the bit (0x11881c).
///
/// In single play the dt is the frame's measured time (FUN_00068d20). At the console's steady pace
/// (NTSC, a frame every second 59.94 Hz field: 1001/30000 s, inferred) six frames take the 0.2 to
/// -0.0002, and the next sweep comes on the seventh frame. The sweeps then land at 0.234, 0.334,
/// 0.567, 0.801 and 1.034 s of the clip: five, the fifth before the bit goes off at 1.100. take07's
/// game clock has them within about a frame (234, 334, 552-558, 774-787, 999-1017 ms after the
/// swing's start; a breakpoint run).
///
/// The demo's frames are exactly 1/30 s, where six f32 steps leave +7.45e-9 of the 0.2 (an artefact of
/// that value): with no slack the sweep would come on the eighth frame (0.600, 0.867, and no fifth;
/// fix round 1 tried it). With this slack the demo sweeps at 0.233, 0.333, 0.567, 0.800 and 1.033.
///
/// The hit takes ran slower in xemu, ~35 ms frames, so their sweeps came later in the clip (take08's
/// 254, 354, 598, 845 ms). The same timer at 35 ms frames gives their hits at 1.2 m: 546 + 273, then
/// 546 behind (take08/09); 2 x 109.2 in front (take10). At the console's pace it gives 273 / 546 /
/// 273 and 54.6 / 109.2 / 54.6 (viewer/docs/skills/special-actions.md).
const TIMER_SLACK: f32 = 1e-4;
/// FUN_00123430's factor on each hit: the sweep's 0.2 ([0x3c0600], FUN_00123850's third argument)
/// into the record's +0x4c.
const SWEEP_FACTOR: f32 = 0.2;
/// FUN_00123850's casts (FUN_000ddd10) along the attacker's aim, f: the aim frame's flat forward
/// (char+0x1b4's vtable +0x30, 0x10fbf0: the view frame char+0x5bc's third column negated, flattened
/// and normalised; not the body's yaw char+0x434: todo/145 answers §1.1). The first from 0.4 m
/// (0x3ecccccd) behind the hand, 2.0 m (0x40000000) forward; then from the hand 0.6 m (0x3f19999a)
/// to either side, and 1.2 m (0x3f99999a) along the two forward diagonals (the normalised half-sum
/// of f and a side). The lengths are metres: nothing scales them on the way to the collector's end
/// point (FUN_000ddd10, FUN_000dd8e0, FUN_002b7970). The reach beyond 1.5 m isn't confirmed by the
/// takes (the dry runs at 1.6 and 2.0 m hit nothing where the demo hits twice; their spacing isn't
/// logged: todo/145 answers §1.4).
const CAST_BACK: f32 = 0.4;
const CAST_FORWARD: f32 = 2.0;
const CAST_SIDE: f32 = 0.6;
const CAST_DIAGONAL: f32 = 1.2;
/// The casts' names, in FUN_00123850's order, for the log.
const CAST_NAMES: [&str; 5] = ["forward", "side", "other side", "diagonal", "other diagonal"];
/// FUN_00123430's factors on a character struck: x5 ([0x3a4fd4]) when the dot of the victim's flat
/// facing and the flat way from it to the attacker is under -0.4 ([0x3a5380]): within about 66
/// degrees of straight behind it.
const BEHIND_DOT: f32 = -0.4;
const BEHIND: f32 = 5.0;
/// x0.3 ([0x3a50b0]) when the victim is in the attacker's squad (char+0x59c). The demo's sides stand
/// for the squads, as for FUN_0004b9c0's share (play_damage.rs `friendly`): the same team.
const OWN_SQUAD: f32 = 0.3;
/// x5 when FUN_0010fe20 finds no identified contact for the attacker in the victim's brain (the
/// contact map brain+0x358: kind 1 with +0x80 bit 2; play_brain.rs `Sensor::identified`) and the
/// attacker is hostile to the victim (FUN_000a8520, `damage::hostile`). A stealthed Hawk's contact is
/// forgotten (play_brain.rs), so she always gets it.
const UNAWARE: f32 = 5.0;
/// The node the sweeps cast from: char+0x3f8, the "L Hand" node (0x12fc5d: FUN_0012e870's name from
/// "L Hand", 0x40cb64; the skeleton's bone).
const L_HAND: &str = "Bip01 L Hand";
/// FUN_0013d030's factor ([0x3a4fd4], the fmul at 0x13d07e) on Hawk's stealth drain while the hand
/// holder's item (inv+0x130) is her +0x134's type: the blade in the hand, 0.100 to 1.333 s of each
/// swing (take16: 12.7 a second against 2.53, 15.4 for a swing; play_skills.rs `Stealth`).
pub const STEALTH_DRAIN: f32 = 5.0;
/// The effect object FUN_00117580 makes at the extend and attaches to the hand's item (FUN_000da800,
/// its +0xe0): the type h_1531db8a, its ALE effects `silentribbon` and `silentribbon#1`, whose
/// emitters sit at the blade's two tips (x 0.367 and -0.342); its user parameter 1.0
/// (FUN_0021c380(1.0)).
const RIBBON_TYPE: u32 = 0x1531_DB8A;
const RIBBON_USER: f32 = 1.0;
/// A factor on the ribbons' width (`AleEffect::with_beam_width`): **a fit**, not the data's. Their beam
/// (silentribbon.app, class h_1f55f13e) is h_fba203b8 0.197 m wide at a particle's birth, 0 at its end
/// (0.393 s), over beam_4.tga's soft line (its alpha over half its width); drawn so the ribbons were
/// 10-20 px wide where take06's are 3-4 px at the same place in the frame (fix round 1, the tester's
/// air_zoom.png). How the game's beam draws its width isn't traced.
const RIBBON_WIDTH: f32 = 0.25;
/// The self-lit shader's colour constant and texture parameter (h_e01baa40; bf/character.rs
/// `GLOW_TEXTURE`): the blade plane's colour, 1 1 1 (`self_lit_material`).
const SELF_LIT_COLOUR: u32 = 0xE01B_AA40;

/// Whether BF_BLADE_LOG is set.
fn log_on() -> bool {
    std::env::var("BF_BLADE_LOG").is_ok()
}

/// A Power Blade swing under way (`Player::blade`): the OMT_MELEE_ATTACK_A overlay's time and what its
/// events set (FUN_00117660's handlers): the blade in the hand holder (char+0x7e8), its place state,
/// the left hand's melee bit (char+0x77c bit 0) and its sweep timer (char+0x774). From the use to the
/// clip's end.
#[derive(Clone, Debug)]
pub struct Swing {
    /// seconds into the overlay clip: where the pose is read
    t: f32,
    /// the game frames stepped (GAME_FRAME each): the clip's events and the sweep timer go by them,
    /// as the game runs both in its character update a frame at a time (`tick`)
    frames: u32,
    /// the stance whose clip plays (0 `Sc_w1_`, 1 `Sc_w2_`): the held gun's when it started
    stance: usize,
    /// char+0x7e8: the blade in the hand holder (EV_IN_HAND to EV_PUT_AWAY)
    in_hand: bool,
    /// past EV_PUT_AWAY: inv+0x1c8 bit 0 cleared, the use over for the item box
    put_away: bool,
    /// the item's place state (FUN_0014a880): 1 in the hand, 2 out (EV_EXTEND to EV_RETRACT)
    place: u8,
    /// the clip time the item's event 4 started the model's clip at (the extend); None before it
    extended: Option<f32>,
    /// char+0x77c bit 0: the left hand's sweeps on
    melee: bool,
    /// char+0x774: the sweep timer
    timer: f32,
    /// the sweeps the timer called for that `sweep` hasn't cast yet: the clip time of each one's game
    /// frame (its end), where its hand and aim are taken
    due: Vec<f32>,
    /// the clip time, the L Hand node's place in the world and the aim's yaw as `sweep` last found them
    /// (the frame before), to take a sweep's hand and aim at its own game frame between that frame's and
    /// this one's
    was: Option<(f32, Vec3, f32)>,
    /// sweeps cast so far (for the log)
    sweeps: u32,
    /// set by EV_EXTEND for `blade_look`: the glow and the ribbons start
    lit: bool,
}

impl Swing {
    /// A swing starting with the clip of `stance`.
    fn new(stance: usize) -> Self {
        Swing { t: 0.0, frames: 0, stance, in_hand: false, put_away: false, place: 0, extended: None, melee: false, timer: 0.0, due: vec![], was: None,
                sweeps: 0, lit: false }
    }

    /// What clip event `id` at clip time `at` sets on the swing (its own state; the sounds are
    /// `step`'s). Whether it's one of the blade's.
    fn apply(&mut self, id: u32, at: f32) -> bool {
        match id {
            EV_IN_HAND => {
                self.in_hand = true;
                self.place = 1;
            }
            EV_EXTEND => {
                if self.in_hand {
                    self.place = 2;
                    self.extended = Some(at);
                    self.lit = true;
                }
                self.melee = true;
                self.timer = 0.0;
            }
            EV_MELEE_ON => {
                self.melee = true;
                self.timer = 0.0;
            }
            EV_MELEE_OFF => self.melee = false,
            EV_RETRACT => {
                if self.place == 2 {
                    self.place = 1;
                }
                self.melee = false;
            }
            EV_PUT_AWAY => {
                if self.in_hand {
                    self.in_hand = false;
                    self.place = 0;
                }
                self.put_away = true;
            }
            _ => return false,
        }
        true
    }

    /// The swing run on by `dt` s against its clip's `events`: whole game frames (GAME_FRAME) as the
    /// time reaches them, each taking the events in its span (`apply`), then the sweep timer
    /// (0x123740: with the bit on, a timer at 0 or under calls a sweep and is set to SWEEP_TIME,
    /// else it counts down by the frame). The blade's events taken, with their clip times.
    fn tick(&mut self, events: &[(f32, u32)], dt: f32) -> Vec<(f32, u32)> {
        let mut out = vec![];
        self.t += dt;
        while (self.frames + 1) as f32 * GAME_FRAME <= self.t + EVENT_SLACK {
            let from = self.frames as f32 * GAME_FRAME;
            self.frames += 1;
            let to = self.frames as f32 * GAME_FRAME;
            for &(at, id) in events {
                if at > from + EVENT_SLACK && at <= to + EVENT_SLACK && self.apply(id, at) {
                    out.push((at, id));
                }
            }
            if self.melee {
                // (0x123740's test, at 0 or under: TIMER_SLACK)
                if self.timer <= TIMER_SLACK {
                    self.due.push(to);
                    self.timer = SWEEP_TIME;
                } else {
                    self.timer -= GAME_FRAME;
                }
            }
        }
        out
    }
}

/// A character type's melee overlay (`Loaded::blade_clips`): its OMT_MELEE_ATTACK_A overlay's clips
/// by stance, the weapon it strikes with and its transition.
#[derive(Default)]
pub struct Clips {
    /// `Sc_w1_` + the script and `Sc_w2_` + the script (FUN_001314c0's names for a prefix-type that
    /// isn't 0, else the script alone): Hawk's `Sc_w1/w2_silent_kill`, 1.467 s
    pub clips: [Option<OverlayClip>; 2],
    /// the overlay's `weapon` (FUN_00123340 -> char+0x76c): Hawk's h_e8f3c573
    pub weapon: u32,
    /// the overlay's `transition` (s), what it blends in over: `silent_kill`'s 0.1
    pub blend: f32,
}

/// The melee overlay of a character of type `ty` (`Clips`): its motion set's first overlay of
/// OMT_MELEE_ATTACK_A with a script; empty without one (every type but Hawk's).
pub fn clips(model: &Character, game: &Game, ty: Option<&CharacterType>, feet: [usize; 2]) -> Clips {
    let o = ty.and_then(|t| game.motion_sets.get(&t.motion_set))
        .and_then(|ms| ms.overlays.iter().find(|o| o.motion_type == OMT_MELEE_ATTACK_A && !o.script.trim().is_empty()));
    let Some(o) = o else { return Clips::default() };
    let names = [1, 2].map(|stance| if o.prefix != 0 { format!("Sc_w{stance}_{}", o.script.trim()) } else { o.script.trim().to_string() });
    Clips { clips: names.map(|n| overlay_clip(model, game, &n, feet)), weapon: o.weapon, blend: o.transition }
}

/// Whether `p` carries a Power Blade: Hawk's skill (skill-set 4) with a holder item (her +0x134,
/// play_skills.rs `holder_item`), which every Hawk's skill holder keeps (FUN_0014cc90 at
/// 0x13014f). Other skills have holder items too (Kingman's briefcase, play_kingman.rs), which
/// aren't the blade.
pub fn carried(p: &Player) -> bool {
    p.skill.data.as_ref().is_some_and(|d| d.skill_set == skills::CSKILL_HAWK) && skills::holder_item(p) != 0
}

/// Whether `p`'s blade is in its hand holder (char+0x7e8: 0.100 to 1.333 s of a swing): what the
/// stealth drain's x5 asks (FUN_0013d030, play_skills.rs) and the kill line's test (0x13d300).
pub fn in_hand(p: &Player) -> bool {
    p.blade.as_ref().is_some_and(|s| s.in_hand)
}

/// Whether `p`'s use of the blade is under way for the item box (inv+0x1c8 bit 0: set as the use
/// starts, FUN_00121170; cleared by EV_PUT_AWAY at 0x118667): the shown pair holds till then
/// (play_itembox.rs `settle`).
pub fn in_use(p: &Player) -> bool {
    p.blade.as_ref().is_some_and(|s| !s.put_away)
}

/// `p`'s swing's frame (play.rs `step_player`, at its start): its clip's time, the events it reached
/// with their sounds (the item's place-state events, `EVENT_EXTEND` / `EVENT_RETRACT`, queued on
/// `p`), and the sweeps its timer calls for (cast by `sweep` once the characters have moved). Over at
/// the clip's end.
pub fn step(p: &mut Player, l: &Loaded, game: &Game, dt: f32) {
    let Some(mut s) = p.blade.take() else { return };
    let Some(clip) = l.blade_clips.clips[s.stance].as_ref() else { return };
    let log = log_on();
    let due = s.due.len();
    for (at, id) in s.tick(&clip.events, dt) {
        let sound = match id {
            EV_EXTEND if s.extended == Some(at) => item_sound(p, game, EVENT_EXTEND),
            EV_RETRACT if s.place == 1 && !s.put_away && s.extended.is_some() => item_sound(p, game, EVENT_RETRACT),
            _ => None,
        };
        if let Some(id) = sound {
            p.sound_queue.push((id, 1.0));
        }
        if log {
            let what = match id {
                EV_IN_HAND => "031e98d4: the blade into the hand holder (place state 1)",
                EV_EXTEND => "e7e78455: place state 2 (event 4: the extend), the glow and the ribbons, the left hand's sweeps on (timer 0)",
                EV_MELEE_ON => "1342def2: the sweeps on (timer 0)",
                EV_MELEE_OFF => "e3f05d60: the sweeps off",
                EV_RETRACT => "152e8939: place state 1 (event 5: the retract), the model's clip back, the ribbons taken, the sweeps off",
                _ => "1da39f39: out of the hand, put away (the use over), the glow stopped",
            };
            println!("t {:.3}: {}: blade clip {at:.3} s: {what}{}", p.sim_time, unit_name(p),
                     sound.map_or(String::new(), |id| format!("; sound h_{id:08x} (in the bank: {})", game.sounds.has(id))));
        }
    }
    if log && s.due.len() > due {
        println!("t {:.3}: {}: blade clip {:.3} s (game frame {}): sweep(s) due at {:.3?}", p.sim_time, unit_name(p), s.t, s.frames, &s.due[due..]);
    }
    if s.t < clip.duration {
        p.blade = Some(s);
    } else if log {
        println!("t {:.3}: {}: the swing's clip ends ({:.3} s, {} sweeps)", p.sim_time, unit_name(p), clip.duration, s.sweeps);
    }
}

/// The sound of the held item's `<event state>` `state` (the item type's h_fa04e025), if it has one.
fn item_sound(p: &Player, game: &Game, state: i64) -> Option<u32> {
    game.items.get(&skills::holder_item(p)).and_then(|i| i.sounds.iter().find(|s| s.0 == state)).map(|s| s.1).filter(|&id| id != 0)
}

/// The clip `p`'s swing poses it with (play.rs `step_player`, the upper body on the move and the whole
/// body standing, as the other overlays): the clip, the time into it and the blend (in over the
/// overlay's transition, out over the demo's FADE, as the other overlays end).
pub fn posed<'a>(p: &Player, l: &'a Loaded) -> Option<(&'a OverlayClip, f32, (f32, f32))> {
    let s = p.blade.as_ref()?;
    let c = l.blade_clips.clips[s.stance].as_ref()?;
    Some((c, s.t, (l.blade_clips.blend, FADE)))
}

/// The swing on an LT press with the blade selected (play_itembox.rs `item_controls` raises
/// `Player::item_use` on the press, the item box's lock keeps a held LT to one: take18). FUN_00121170's
/// IOU_SKILL_MELEE_ATTACK case -> FUN_00123340: the stance's clip, with no test of a target, a facing
/// or a distance. Not while another use or overlay is under way (FUN_001210c0's "no use or other action
/// under way"; one overlay at a time is the demo's, as for the medkit), dead, nor while
/// the skill says the character isn't free (FUN_00117210, `skills::lets_act`) or its filter refuses
/// the overlay. The item's use skill call (FUN_00121170 -> +0x104): Hawk's takes nothing for it
/// (0x13d340). The swing's clip starts on the next frame's step, as the medkit's does (the game's
/// ~0.1 s from the press to the clip's start, spec §3.2, isn't modelled).
fn use_blade(mut player: ResMut<Player>) {
    let p = &mut *player;
    if !p.item_use || p.item != Some(Item::Blade) || !carried(p) {
        return;
    }
    let log = log_on();
    let Some(l) = p.loaded.as_ref() else { return };
    let stance = stance_of(l, p.weapon);
    let Some(duration) = l.blade_clips.clips[stance].as_ref().map(|c| c.duration) else {
        if log {
            println!("t {:.3}: {}: LT on the Power Blade: its type has no melee overlay clip", p.sim_time, unit_name(p));
        }
        return;
    };
    let busy = p.dead || p.blade.is_some() || p.using.is_some() || p.throwing.is_some() || p.reloading.is_some() || p.switching.is_some()
        || p.gun_use.is_some() || p.skill.toggling.is_some() || p.special.is_some() || skills::overlays_blocked(p)
        || !skills::lets_act(p);
    if busy {
        if log {
            println!("t {:.3}: {}: LT on the Power Blade: busy, no swing", p.sim_time, unit_name(p));
        }
        return;
    }
    p.blade = Some(Swing::new(stance));
    skills::used_item(p, skills::IOU_SKILL_MELEE_ATTACK);
    if log {
        println!("t {:.3}: {}: the Power Blade's swing starts (Sc_w{}_ clip, {duration:.3} s, weapon h_{:08x})", p.sim_time, unit_name(p), stance + 1,
                 p.loaded.as_ref().map_or(0, |l| l.blade_clips.weapon));
    }
}

/// The unit `k` of the characters (0 the controlled one, then the squad's order and the NPCs).
fn unit<'a>(player: &'a mut Player, squad: &'a mut Squad, k: usize) -> &'a mut Player {
    if k == 0 { player } else { &mut squad.0[k - 1] }
}

/// Where `u`'s L Hand node is in the world (the bone's frame as drawn: play_damage.rs `model_root` x
/// play.rs's `last_world`).
fn hand_node(u: &Player) -> Option<Vec3> {
    let l = u.loaded.as_ref()?;
    let bone = l.model.bones.iter().position(|&b| b == bf_viewer::bf::hash::h(L_HAND))?;
    Some(damage::model_root(u).transform_point3(u.last_world.get(bone)?.w_axis.truncate()))
}

/// The flat facing of a character turned `yaw` (play.rs's: -z at 0).
fn flat_facing(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

/// FUN_00123850's five casts from `hand` along the aim's flat forward `f` (CAST_FORWARD), in its order:
/// (origin, unit direction, length).
fn casts(hand: Vec3, f: Vec3) -> [(Vec3, Vec3, f32); 5] {
    let side = Vec3::new(-f.z, 0.0, f.x);
    let other = Vec3::new(f.z, 0.0, -f.x);
    [(hand - f * CAST_BACK, f, CAST_FORWARD), (hand, side, CAST_SIDE), (hand, other, CAST_SIDE),
     (hand, (f * 0.5 + side * 0.5).normalize_or(f), CAST_DIAGONAL), (hand, (f * 0.5 + other * 0.5).normalize_or(f), CAST_DIAGONAL)]
}

/// FUN_00123430's factor on a hit (the hit part's aside): the sweep's 0.2, x5 with the attacker
/// `from` behind a victim `at` turned `yaw` (the dot of its flat facing and the flat way to the
/// attacker under -0.4), x0.3 on its own squad, x5 on a victim `unaware` of it. With the dot.
fn melee_factor(yaw: f32, at: Vec3, from: Vec3, own: bool, unaware: bool) -> (f32, f32) {
    let way = Vec3::new(from.x - at.x, 0.0, from.z - at.z).normalize_or_zero();
    let dot = flat_facing(yaw).dot(way);
    let k = SWEEP_FACTOR * if dot < BEHIND_DOT { BEHIND } else { 1.0 } * if own { OWN_SQUAD } else { 1.0 } * if unaware { UNAWARE } else { 1.0 };
    (k, dot)
}

/// The sweeps the swings called for this frame (0x123740 from each character's update): each one
/// FUN_00123850's five casts (`sweep_once`) from the L Hand and along the aim (the character's view
/// yaw, `Player::cam_yaw`) as they were at its own game frame: between where the last frame left them
/// and where this one has them, by the sweep's clip time: the demo steps two game frames a frame at
/// 15 fps, and a sweep on the first of them would otherwise take the second's pose. The game frames
/// are the timer's (TIMER_SLACK): 0.233, 0.333, 0.567, 0.800 and 1.033 s of the clip. A character dead
/// has its swing ended (no sweep, the blade gone).
fn sweep(mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, difficulty: Res<damage::Difficulty>) {
    let log = log_on();
    let arena = world::arena();
    for k in 0..=squad.0.len() {
        let (due, now) = {
            let a = unit(&mut player, &mut squad, k);
            if a.dead {
                a.blade = None;
            }
            let hand = hand_node(a);
            let aim = a.cam_yaw;
            let Some(s) = a.blade.as_mut() else { continue };
            (std::mem::take(&mut s.due), hand.map(|h| (s.t, h, aim)))
        };
        let was = unit(&mut player, &mut squad, k).blade.as_ref().and_then(|s| s.was);
        for at in due {
            // (the hand and the aim at the sweep's frame: this frame's, or between the last and this)
            let taken = match (was, now) {
                (Some((t0, h0, a0)), Some((t1, h1, a1))) if t1 > t0 => {
                    let f = ((at - t0) / (t1 - t0)).clamp(0.0, 1.0);
                    Some((h0.lerp(h1, f), wrap_angle(a0 + wrap_angle(a1 - a0) * f)))
                }
                _ => now.map(|(_, h, a)| (h, a)),
            };
            sweep_once(&mut player, &mut squad, k, at, taken, &game.0, &difficulty, arena.as_deref(), log);
        }
        if let Some(s) = unit(&mut player, &mut squad, k).blade.as_mut() {
            s.was = now;
        }
    }
}

/// One sweep of character `k` at clip time `at` (FUN_00123850), its L Hand node's place and its aim's yaw
/// then `taken` (none without the node: no casts): its five casts from the hand along the aim's flat
/// forward, each ending at the first placed object it meets (`Arena::ray_melee`: the filter's objects;
/// the ground isn't met), each landing on the nearest living character's hit part it meets before
/// that (`damage::ray_parts`; the attacker's own body skipped), in turn. No list of the struck: a
/// victim takes every cast that meets it. A corpse isn't met (the demo's: the game's casts meet its
/// bones and its damage handler takes nothing more).
#[allow(clippy::too_many_arguments)]
fn sweep_once(player: &mut Player, squad: &mut Squad, k: usize, at: f32, taken: Option<(Vec3, f32)>, game: &Game, difficulty: &damage::Difficulty,
              arena: Option<&world::Arena>, log: bool) {
    let (hand, f, n, name) = {
        let a = unit(player, squad, k);
        let Some(s) = a.blade.as_mut() else { return };
        s.sweeps += 1;
        let n = s.sweeps;
        let Some((hand, aim)) = taken else {
            if log {
                println!("t {:.3}: {}: sweep {n}: no {L_HAND} node, no casts", a.sim_time, unit_name(a));
            }
            return;
        };
        (hand, flat_facing(aim), n, unit_name(a))
    };
    let now = unit(player, squad, k).sim_time;
    if log {
        println!("t {now:.3}: {name}: sweep {n} at blade clip {at:.3} s from the L Hand at ({:.2}, {:.2}, {:.2}) along the aim ({:.3}, {:.3})", hand.x, hand.y, hand.z,
                 f.x, f.z);
    }
    for (i, (o, d, len)) in casts(hand, f).into_iter().enumerate() {
        let reach = arena.and_then(|w| w.ray_melee(o, d, len)).unwrap_or(len);
        let met = std::iter::once(&*player).chain(squad.0.iter()).enumerate()
            .filter(|&(j, v)| j != k && !v.dead && !v.absent && !v.stand_in)
            .filter_map(|(j, v)| damage::ray_parts(v, game, o, d, reach).map(|(t, bone)| (j, t, bone)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        match met {
            Some((j, t, bone)) => land(player, squad, k, j, (o, d, t), bone, game, difficulty, log, CAST_NAMES[i]),
            None if log => println!("   cast {} ({}, {len} m): nothing{}", i + 1, CAST_NAMES[i],
                                     if reach < len { format!(" (a placed object at {reach:.2} m)") } else { String::new() }),
            None => {}
        }
    }
}

/// A cast of character `k` meets character `j`'s hit part `bone` `cast.2` m along (`cast.0` + t x
/// `cast.1`): FUN_00123430's hit, through the weapon's damage handler (0x22d0b0 -> FUN_0022c4d0: a roll
/// of its Damage (min = max = 78, no draw) x the attacker's skill's and modifiers' factors x the struck
/// part's FUN_001259b0 x the melee factor (`melee_factor`) x0.7 on the own side; then 0x125600's
/// difficulty step and the POWERBLADE vulnerability) as a shot's lands (play.rs `land_player_shot`):
/// the hurt with its blood by the weapon's ammo type (13; its hit effect and sound play, the record's
/// +0x58 bits 0, 2 and 3 leaving them on), a kill's shoves, the victim told of the attacker. No dodge
/// (the demo's: what EVT_DAMAGED_BY_PC does on a melee hit isn't traced; the takes' victims are frozen).
#[allow(clippy::too_many_arguments)]
fn land(player: &mut Player, squad: &mut Squad, k: usize, j: usize, cast: (Vec3, Vec3, f32), bone: u32, game: &Game, difficulty: &damage::Difficulty,
        log: bool, what: &str) {
    let (o, d, t) = cast;
    // (and whether the player's slot swings it: FUN_00123430's +0x38 on the record, #214)
    let (weapon, who, team, from, now, slot) = {
        let a = unit(player, squad, k);
        (a.loaded.as_ref().map_or(0, |l| l.blade_clips.weapon), a.who(), a.team, a.position, a.sim_time, a.controlled && !a.stand_in)
    };
    let Some(def) = game.weapons.get(&weapon) else {
        if log {
            println!("   cast ({what}): no melee weapon h_{weapon:08x} in the weapon table: no hit");
        }
        return;
    };
    let (skill, power, roll) = {
        let a = unit(player, squad, k);
        let roll = if def.damage_min != def.damage { missile::damage_roll(def, a.random(1000) as f32 / 1000.0) } else { def.damage };
        (skills::roll_factor(a), powerups::roll_factor(a), roll)
    };
    let v = unit(player, squad, j);
    // (its own squad: the same side, or in a deathmatch of slots the same colour, a No Allegiance
    // player alone, #852)
    let own = damage::same_squad(who, team, v.who(), v.team);
    let unaware = !v.sensor.identified(who) && damage::hostile(team, v.team);
    let (factor, dot) = melee_factor(v.yaw, v.position, from, own, unaware);
    let mut hit = damage::Hit::new(roll, "roll", def.damage_type).skill(skill).power(power).by(who, team, v)
        .struck(v, game, Some(damage::Struck { bone, found: damage::Found::Surface })).push(def.push).melee(factor).from_slot(slot);
    if log {
        println!("   cast ({what}): meets {} at {t:.2} m: behind {} (dot {dot:.2}), own squad {own}, unaware {unaware}: factor {factor:.2}", unit_name(v),
                 dot < BEHIND_DOT);
    }
    let amount = hit.land(v, game, difficulty, now);
    let at = o + d * t;
    let bled = v.blood.len();
    let alive = !v.dead;
    hurt(v, game, amount, chatter::Cause::hit(&hit), Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::Z) * 4.0 + Vec3::Y * 1.5, at, def.ammo_type);
    // (a kill's own shoves on the body: the CBT_DEAD handler's, play_ragdoll.rs `death_shoves`)
    if alive && v.dead {
        ragdoll::death_shoves(v, hit.bone().into(), at, d, amount, hit.damage_type, hit.push);
    }
    if let Some(b) = v.blood.get_mut(bled) {
        b.record = Some(hit.record());
    }
    if let Some(by) = hit.by.filter(|_| hit.friendly >= 1.0 && !super::vehicles::safe_inside(v)) {
        brain::attacked(v, by, true);
    }
    if log {
        println!("   {}: {amount:.1} dealt, {:.1} hp left{}", unit_name(v), v.health, if alive && v.dead { ": dead" } else { "" });
    }
}

/// The blade's model and effects (`load_blade`): the item's archetype (`Game::object_meshes`: the
/// PwrBld's h_1ca3fd4f) as its parts, where the hand holds it, and the effects its events start.
#[derive(Resource, Default)]
struct BladeLook {
    /// the model's parts
    parts: Vec<LookPart>,
    /// where the hand holder holds it (the model's FOREGRIP, the holder's hardpoint name at +0x110's
    /// vtable +0x6c, 0x13da00): it's mounted by it on the character's SUPPORT_HAND, as the molotov
    /// bottle is; None without one (its origin at the hand)
    grip: Option<Hardpoint>,
    /// the item type's attached effect (its `<h_18b6ab72>` first, h_e7af0e22): its ALE effects (the glow,
    /// `silentkill`) and its light effect (`light_silentkill`), compiled with the game's count and shapes
    /// (`AleAssets::load_recorded_facing`), its user parameter and bounding sphere
    glow: Vec<Arc<Compiled>>,
    light: Option<Arc<Compiled>>,
    glow_user: f32,
    glow_bounds: Option<(Vec3, f32)>,
    /// RIBBON_TYPE's ALE effects and bounding sphere
    ribbon: Vec<Arc<Compiled>>,
    ribbon_bounds: Option<(Vec3, f32)>,
}

/// One part of the blade's model.
struct LookPart {
    /// its meshes and materials, in the part's frame
    meshes: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
    /// where it sits in the model's frame (`WeaponPart`'s offset and rotation)
    rest: Transform,
    /// for a part on a transform joint the model's clip moves (`level_scene::animated_parts`: the six
    /// segments the clip h_f2f2305d slides out along x by 0.1 s, 0.149, 0.294 / 0.298 and 0.443 m
    /// either way), its keys
    moving: Option<Animated>,
}

impl LookPart {
    /// Its place in the model's frame `t` s into the model's clip.
    fn at(&self, t: f32) -> Transform {
        match &self.moving {
            Some(a) => {
                let (p, q) = a.pose(t);
                Transform::from_translation(p).with_rotation(q)
            }
            None => self.rest,
        }
    }
}

/// The blade of the character `Who`, on its hand's joint.
#[derive(Component)]
struct BladeOf(Who);

/// A part of a blade the model's clip moves: whose blade, and the part (`BladeLook::parts`).
#[derive(Component)]
struct SegmentOf {
    who: Who,
    part: usize,
}

/// One of the effects a swing's extend starts on the blade: whose, and which. Its frame is the world's
/// (`blade_look`).
#[derive(Component)]
struct BladeFx {
    who: Who,
    kind: FxKind,
}

/// Which of the blade's effects a `BladeFx` is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FxKind {
    /// the item's attached effect's ALE effects (`silentkill`)
    Glow,
    /// its light effect (`light_silentkill`): the lamp
    Light,
    /// the ribbons' effect object's (RIBBON_TYPE)
    Ribbon,
}

/// The blade's model and effects (`BladeLook`), loaded the first frame of a map on which a character has
/// the Power Blade selected or swings it: the item's archetype as its parts (`WeaponModel::load`) with
/// the meshes made as the molotov bottle's are, the parts the model's clip moves
/// (`level_scene::animated_parts`), its FOREGRIP, and the effects compiled and drawn once out of sight
/// (`ale_fx::warm_up`). Not at the map's start: the warm-up quads are entities, which would shift the
/// entity ids of every map with a Hawk (play_molotov_mutant.rs `plugin`); a map whose blade is never
/// selected makes none. One it can't find is said and the blade is left unseen.
#[allow(clippy::too_many_arguments)]
fn load_blade(mut commands: Commands, mut game: ResMut<GameData>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
              mut images: ResMut<Assets<Image>>, mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>, mut ale: Option<ResMut<AleAssets>>,
              map: Option<Res<CurrentMap>>, player: Res<Player>, squad: Res<Squad>, mut loaded_for: Local<Option<(String, u32)>>) {
    let name = map.map(|m| m.0.clone()).unwrap_or_default();
    let wants = |u: &Player| u.item == Some(Item::Blade) || u.blade.is_some();
    let Some(item) = std::iter::once(&*player).chain(squad.0.iter()).find(|u| wants(u)).map(skills::holder_item).filter(|&i| i != 0) else { return };
    if loaded_for.as_ref().is_some_and(|(m, i)| *m == name && *i == item) {
        return;
    }
    *loaded_for = Some((name, item));
    let mut look = BladeLook::default();
    match game.0.object_meshes.get(&item).copied() {
        None => warn!("power blade: the item h_{item:08x} has no model"),
        Some(arch) => match WeaponModel::load(&game.0, arch) {
            Ok(m) => {
                let mut moving = bf_viewer::level_scene::animated_parts(&game.0, arch);
                let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
                for p in &m.parts {
                    let made = bf_viewer::scene::static_meshes(&mut game.0, &p.geosets, &mut assets, true);
                    // (the blade's plane drawn as the self-lit shader draws it, not as a lit skin)
                    let made = made.into_iter().zip(&p.geosets)
                        .map(|((mesh, mat), g)| (mesh, self_lit_material(&mut game.0, assets.images, assets.materials, g.material).unwrap_or(mat)))
                        .collect();
                    look.parts.push(LookPart { meshes: made, rest: Transform::from_translation(p.offset).with_rotation(p.rotation), moving: moving.remove(&p.name) });
                }
                look.grip = m.hardpoints.get(&weapon::FOREGRIP).copied();
            }
            Err(e) => warn!("power blade: the model h_{arch:08x}: {e}"),
        },
    }
    let effects = game.0.items.get(&item).map(|i| i.effects.clone()).unwrap_or_default();
    if let Some(fx) = effects.first().and_then(|e| game.0.effect_type_defs.get(e)).cloned() {
        look.glow_user = fx.user;
        look.glow_bounds = fx.bounds;
        if let Some(ale) = ale.as_deref_mut() {
            for &e in fx.effects.iter().chain([&fx.light]).filter(|&&e| e != 0) {
                if let Some(c) = ale.load_recorded_facing(&mut game.0, &mut images, &mut materials, e) {
                    bf_viewer::ale_fx::warm_up(&mut commands, ale, &c);
                    if e == fx.light {
                        look.light = Some(c);
                    } else {
                        look.glow.push(c);
                    }
                }
            }
        }
    }
    if let Some(fx) = game.0.effect_type_defs.get(&RIBBON_TYPE).cloned() {
        look.ribbon_bounds = fx.bounds;
        if let Some(ale) = ale.as_deref_mut() {
            for &e in fx.effects.iter().chain([&fx.light]).filter(|&&e| e != 0) {
                if let Some(c) = ale.load_recorded_facing(&mut game.0, &mut images, &mut materials, e) {
                    bf_viewer::ale_fx::warm_up(&mut commands, ale, &c);
                    look.ribbon.push(c);
                }
            }
        }
    }
    info!("power blade h_{item:08x}: {} parts ({} moving), grip {}, glow effects {} and light {} (user {}), ribbon effects {}", look.parts.len(),
          look.parts.iter().filter(|p| p.moving.is_some()).count(), look.grip.is_some(), look.glow.len(), look.light.is_some(), look.glow_user,
          look.ribbon.len());
    commands.insert_resource(look);
}

/// A textured self-lit material (the self-lit shader h_f539fe8c with a texture, `level_scene::GLOW_SHELL`)
/// as the game draws it, None for any other: its texture x its colour (SELF_LIT_COLOUR) lit by nothing,
/// blended and culled as its constants say (`level_scene::self_lit_blend`, FUN_0008fd20). The blade's
/// plane is one: the root part's second geoset, a flat 1 m x 0.21 m crescent (25 vertices) whose wrapper
/// h_0c30c545 (glare key 75) wraps h_f978ce72, the electric-blue texture h_173b5f89 (64 x 64, opaque)
/// at colour 1 1 1 and `alpha` 0.5, blend-mode 2, one face: see-through, half and half, as take06's
/// faint bluish blade (6.30-6.53 s). The shared `scene::material` draws a textured material as a lit,
/// opaque skin, which made it a solid dark scythe. (Its glare, the bloom key 75 gives its bright
/// streaks on the console, isn't drawn: a bevy standard material writes no key, `crate::glare`.)
fn self_lit_material(game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>, id: u32)
                     -> Option<Handle<StandardMaterial>> {
    use bevy::render::render_resource::TextureFormat;
    use bf_viewer::level_scene::{self_lit_blend, SelfLitBlend, GLOW_SHELL};
    if game.material_type(id) != GLOW_SHELL {
        return None;
    }
    let texture = game.material_texture(id)?;
    let mips = game.texture_mips(texture)?;
    let address = game.texture_address(id, texture);
    let [r, g, b] = game.material_constant(id, SELF_LIT_COLOUR).filter(|c| c.len() >= 3).map_or([1.0; 3], |c| [c[0], c[1], c[2]]);
    let (blend, two_sided) = self_lit_blend(game, id);
    let (alpha, alpha_mode) = match blend {
        SelfLitBlend::Opaque => (1.0, AlphaMode::Opaque),
        SelfLitBlend::Alpha(a) => (a, AlphaMode::Blend),
        SelfLitBlend::Add => (1.0, AlphaMode::Add),
    };
    let base = images.add(bf_viewer::scene::mip_image(&mips, TextureFormat::Rgba8UnormSrgb, address));
    let mut mat = StandardMaterial { base_color: Color::srgba(r, g, b, alpha), base_color_texture: Some(base), unlit: true, alpha_mode, ..default() };
    if two_sided {
        mat.double_sided = true;
        mat.cull_mode = None;
    }
    Some(materials.add(mat))
}

/// The seed of a blade effect: from the character, the simulation's time the swing lit it at and the
/// effect's place in its list (the demo's mixing, as play_molotov_mutant.rs `flame_seed`: not an
/// entity's id, which differs from run to run, #240).
fn fx_seed(who: u32, now: f32, i: usize) -> u32 {
    0x5B1A_DE00 ^ who.wrapping_mul(0x9E37_79B9) ^ now.to_bits().wrapping_mul(0x85EB_CA6B) ^ i as u32
}

/// Where a character's blade is mounted: its hand's joint entity, and the blade's frame on the joint
/// (the character model's SUPPORT_HAND hardpoint, the hand holder's, with the blade's FOREGRIP on it:
/// `Hardpoint::mount`) and on the bone.
fn mount(u: &Player, look: &BladeLook) -> Option<(Entity, usize, Quat, Vec3)> {
    let l = u.loaded.as_ref()?;
    let &(bone, hp) = l.model.hardpoints.get(&weapon::SUPPORT_HAND)?;
    let (rotation, translation) = look.grip.map_or((hp.rot, hp.point), |g| hp.mount(&g));
    Some((*l.joints.get(bone)?, bone, rotation, translation))
}

/// Each character's blade as its swing has it, once the characters have moved: the model on its hand's
/// joint while it's in the hand holder (EV_IN_HAND to EV_PUT_AWAY), its segments where the model's clip
/// has them (closed until the extend, then out by its 0.1 s: the item's event 4 plays it; event 5's
/// play of it at the retract isn't modelled, the blade being put away 0.1 s later); and at the extend
/// the item's glow and light and the ribbons' effects on the blade, its frame the world's written each
/// frame (an effect without a parent is placed from its global transform before the transforms
/// propagate: ale_fx.rs). At the retract the ribbons are taken with everything they made (FUN_00117620
/// kills the object: `TakenAway`); the glow makes particles while the blade is in the hand, to the
/// put-away, where the item leaves the world and its attached effects are stopped (FUN_001586a0 ->
/// FUN_0015a1d0 -> FUN_0021c700 with AL 1: no more particles, those out live on; the retract's
/// FUN_000cdcb0 mode 3 is the model's clip played back, the world's object-animation queue, not the glow:
/// todo/145 answers §5, round 1). The glow's effect goes when the swing does, at its clip's end or cut,
/// and its light with it, its particles living out in the world. That end is a fit to take06, where the light the swing casts on the ground (the
/// red over the frame's lower ground, R - (G + B) / 2 up from 4.7 to 14-21 while lit) falls back to 4.9
/// between 7.6 and 7.7 s: clip 1.50-1.60 s by the watch's clock (the extend sound at 6.345 s is the
/// glow's start at clk 5.727), after the clip's end (1.467) and 0.2 s after the put-away (1.333), where
/// the light's own particle (2.23 s, light_silentkill.emt) still had ~0.9 s to live; the code has the
/// item leave the world at the put-away and its attached effects stopped then (FUN_001586a0 ->
/// FUN_0015a1d0 -> FUN_0021c700: todo/145 answers §2.7), the light with them by #308's rule (inferred).
///
/// The light: light_silentkill's one particle (InitialParticles 1, its life h_0a635880 2.229 s) is born
/// where its emitter's transform puts it, (0, -0.0015, -1.2117) in the effect's frame, the blade's, and
/// stays there (speed 0.004 m/s, not attached); its lamp's colour (0.910, 0.255, 0.090) fades to 0 over
/// the particle's whole life and its range (the Size curve) rises from 0 to 5.40 m at 18.5 % of it (0.41
/// s) and falls back to 0 (ale_fx.rs `EffectLamps`). The node's own life, 0.4 s, is the emitter's, not
/// the light's (todo/145 spec §3.3 has it as the light's fade). **A guess:** the effect starts at the
/// extend (0.233 s) with the glow; the code starts the item's attached effect as the item object enters
/// the world (FUN_00158440 -> FUN_0015b000), inferred to be at the hand-holder event (0.100 s), from the
/// item's frame then (todo/145 answers §2.2, §2.6: not read live).
///
/// In the first-person view (#465, the demo's own) the glow and the ribbons of the character seen from
/// its eyes aren't drawn (`fx_hidden`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn blade_look(mut commands: Commands, look: Option<Res<BladeLook>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
              view: Res<first_person::FirstPerson>, shown: Query<(Entity, &BladeOf)>,
              mut segments: Query<(&SegmentOf, &mut Transform), (Without<BladeFx>, Without<BladeOf>)>,
              mut effects: Query<(Entity, &mut BladeFx, &mut AleEffect, &mut Transform, &mut GlobalTransform), (Without<SegmentOf>, Without<BladeOf>)>) {
    let Some(look) = look else { return };
    /// One character's blade this frame.
    struct State {
        who: Who,
        /// its mount (joint, bone, the blade's turn and place on it) while the blade is in the hand
        held: Option<(Entity, Quat, Vec3)>,
        /// the blade's frame in the world while in the hand
        frame: Option<Mat4>,
        /// the model's clip's time
        clip: f32,
        /// the extend this frame, and the blade out (place state 2)
        lit: bool,
        out: bool,
        /// the simulation's time (the effects' seeds)
        now: f32,
        /// the swing's clip still plays
        swinging: bool,
        /// seen from its own eyes (`fx_hidden`): its glow and ribbons not drawn
        hidden: bool,
    }
    let mut states: Vec<State> = vec![];
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let lit = u.blade.as_mut().is_some_and(|s| std::mem::take(&mut s.lit));
        let held = (in_hand(u) && !u.dead).then(|| mount(u, &look)).flatten();
        // (on the hand as drawn: the first-person view's arms are moved up into the picture, #484)
        let frame = held.and_then(|(_, bone, q, p)| Some(damage::model_root(u) * *first_person::drawn_world(u).get(bone)? * Mat4::from_rotation_translation(q, p)));
        let s = u.blade.as_ref();
        states.push(State { who: u.who(), held: held.map(|(e, _, q, p)| (e, q, p)), frame, clip: s.and_then(|s| s.extended.map(|e| (s.t - e).max(0.0))).unwrap_or(0.0),
                            lit, out: s.is_some_and(|s| s.place == 2) && held.is_some(), now: u.sim_time, swinging: s.is_some() && !u.dead,
                            hidden: fx_hidden(u, &view) });
    }
    let state = |who: Who| states.iter().find(|s| s.who == who);
    // the model: gone from the hands that no longer hold it, put in those that do
    for (e, of) in &shown {
        if state(of.0).is_none_or(|s| s.held.is_none()) {
            commands.entity(e).despawn();
        }
    }
    for s in &states {
        let Some((joint, rotation, translation)) = s.held else { continue };
        if shown.iter().any(|(_, of)| of.0 == s.who) {
            continue;
        }
        let e = commands.spawn((Transform::from_translation(translation).with_rotation(rotation), Visibility::Inherited, Name::new("power blade"),
                                BladeOf(s.who), ChildOf(joint))).id();
        for (i, part) in look.parts.iter().enumerate() {
            let pe = commands.spawn((part.at(s.clip), Visibility::Inherited, ChildOf(e))).id();
            if part.moving.is_some() {
                commands.entity(pe).insert(SegmentOf { who: s.who, part: i });
            }
            for (mesh, mat) in &part.meshes {
                commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::IDENTITY, ChildOf(pe)));
            }
        }
    }
    for (seg, mut tr) in &mut segments {
        if let (Some(s), Some(part)) = (state(seg.who), look.parts.get(seg.part)) {
            *tr = part.at(s.clip);
        }
    }
    // the effects: on at the extend, on the blade while it's out
    for s in states.iter().filter(|s| s.lit) {
        let Some(frame) = s.frame else { continue };
        let at = Transform::from_matrix(frame);
        // (the seeds by the effect's place in the item's list, its light last, then the ribbons' from 16:
        // as they were with the light among the glow's)
        let glow = look.glow.iter().enumerate().filter(|_| !s.hidden).map(|(i, c)| (c, i, FxKind::Glow));
        let light = look.light.iter().map(|c| (c, look.glow.len(), FxKind::Light));
        for (c, i, kind) in glow.chain(light) {
            let run = AleEffect::new(c.clone(), look.glow_user, fx_seed(s.who.seed(), s.now, i)).with_lod_sphere(look.glow_bounds);
            let name = if kind == FxKind::Light { "power blade light" } else { "power blade glow" };
            commands.spawn((at, GlobalTransform::from(at), Visibility::default(), run, BladeFx { who: s.who, kind }, Name::new(name)));
        }
        for (i, c) in look.ribbon.iter().enumerate().filter(|_| !s.hidden) {
            let run = AleEffect::new(c.clone(), RIBBON_USER, fx_seed(s.who.seed(), s.now, 16 + i)).with_lod_sphere(look.ribbon_bounds)
                .with_beam_width(RIBBON_WIDTH);
            commands.spawn((at, GlobalTransform::from(at), Visibility::default(), run, BladeFx { who: s.who, kind: FxKind::Ribbon },
                            Name::new("power blade ribbon")));
        }
    }
    for (e, fx, mut run, mut at, mut global) in &mut effects {
        let s = state(fx.who);
        if let Some(frame) = s.and_then(|s| s.frame) {
            *at = Transform::from_matrix(frame);
            *global = GlobalTransform::from(*at);
        }
        // (the view gone to the swinger's eyes mid-swing: its glow and ribbons go with all they made)
        if fx.kind != FxKind::Light && s.is_some_and(|s| s.hidden) {
            commands.entity(e).insert(TakenAway);
            continue;
        }
        // (the ribbons while the blade is out, the glow and its light while it's in the hand)
        if s.is_some_and(|s| if fx.kind == FxKind::Ribbon { s.out } else { s.held.is_some() }) {
            continue;
        }
        if fx.kind == FxKind::Ribbon {
            commands.entity(e).insert(TakenAway);
        } else if s.is_some_and(|s| s.swinging) {
            // put away: stopped with the item's other attached effects, no more particles
            run.active = false;
        } else {
            // the swing over (its clip's end, or cut): the effect goes, and its light with it; its
            // particles live out in the world (ale_fx.rs)
            commands.entity(e).despawn();
        }
    }
}

/// Whether `u`'s glow and ribbons go undrawn (`blade_look`): in the first-person view (#465,
/// play_first_person.rs), for the character seen from its eyes, those started before the view came in
/// taken away; its light still lights. The demo's choice (the game has no such view): the swing brings the
/// blade past the eyes, and the glow's flare and the ribbons filled the picture (fix round 1, the tester's
/// fp_swing_a.png: a white flare over the right half at 5.00 s, the ribbons' streaks across it at 5.20).
fn fx_hidden(u: &Player, view: &first_person::FirstPerson) -> bool {
    u.controlled && view.is_seen()
}

/// The systems, after the characters' step (in play_special_use.rs `SpecialUpdate`, which keeps `Update`'s
/// order as main has it): the use on the press, the sweeps, and the look (`load_blade` before it). None
/// is an `OnEnter` system (play_molotov_mutant.rs `plugin`: one there reorders its neighbours and moves
/// entity ids). A swing's sounds are queued by the characters' step (`step`), so the use's place after
/// `play_sounds` delays none.
pub fn plugin(app: &mut App) {
    app.add_systems(special_use::SpecialUpdate, (use_blade, sweep, load_blade, blade_look).chain().run_if(in_state(AppState::Playing)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `silent_kill`'s events (Sc_w1_silent_kill's channel), the clip's start and end among them.
    fn events() -> Vec<(f32, u32)> {
        vec![(0.0, 0xFAEA_99C9), (0.1, EV_IN_HAND), (0.233_333, EV_EXTEND), (0.333_333, EV_MELEE_ON), (1.1, EV_MELEE_OFF), (1.233_333, EV_RETRACT),
             (1.333_333, EV_PUT_AWAY), (1.466_667, 0x0367_0002)]
    }

    /// The game frames of the sweeps a swing calls for at a frame rate of `fps`, from the clip times
    /// they're due at: the game frames' (the timer runs on them whatever the demo's rate), so the same
    /// five at any rate.
    fn sweeps(fps: f32) -> Vec<u32> {
        let mut s = Swing::new(0);
        let mut out = vec![];
        while s.t < 1.467 {
            s.tick(&events(), 1.0 / fps);
            for at in std::mem::take(&mut s.due) {
                out.push((at / GAME_FRAME).round() as u32);
            }
        }
        out
    }

    /// 0x123740's timer at the game's frames, counted as the console does (TIMER_SLACK): five sweeps,
    /// at its 7th, 10th, 17th, 24th and 31st frames (0.233, 0.333, 0.567, 0.800, 1.033 s), the bit off
    /// at 1.100 before a sixth. The demo's 15 fps capture and 60 fps play call for them at the same
    /// frames' times; at 15 fps, a sweep on the first of a demo frame's two game frames takes its hand
    /// and aim from between the two poses (`sweep`).
    #[test]
    fn five_sweeps_on_the_games_frames() {
        assert_eq!(sweeps(30.0), vec![7, 10, 17, 24, 31]);
        assert_eq!(sweeps(15.0), vec![7, 10, 17, 24, 31]);
        assert_eq!(sweeps(60.0), vec![7, 10, 17, 24, 31]);
    }

    /// The blade is in the hand from 0.100 to 1.333 s and out (place state 2) from 0.233 to 1.233 s.
    #[test]
    fn the_blade_is_held_and_out_by_the_events() {
        let mut s = Swing::new(0);
        let mut held = vec![];
        let mut out = vec![];
        while s.t < 1.467 {
            s.tick(&events(), 1.0 / 30.0);
            held.push(s.in_hand);
            out.push(s.place == 2);
        }
        let first = |v: &[bool]| v.iter().position(|&x| x).map(|i| i + 1);
        let last = |v: &[bool]| v.iter().rposition(|&x| x).map(|i| i + 1);
        assert_eq!((first(&held), last(&held)), (Some(3), Some(39)));
        assert_eq!((first(&out), last(&out)), (Some(7), Some(36)));
        assert!(s.put_away);
    }

    /// FUN_00123850's casts: forward 2 m from 0.4 m behind the hand, 0.6 m to each side, 1.2 m along
    /// the forward diagonals.
    #[test]
    fn the_casts_are_the_games() {
        let f = flat_facing(0.0);
        let c = casts(Vec3::ZERO, f);
        assert!((c[0].0 - Vec3::new(0.0, 0.0, 0.4)).length() < 1e-6 && (c[0].1 - f).length() < 1e-6 && c[0].2 == 2.0);
        assert!(c[1].1.dot(f).abs() < 1e-6 && c[2].1.dot(f).abs() < 1e-6 && (c[1].1 + c[2].1).length() < 1e-6 && c[1].2 == 0.6);
        for d in [c[3], c[4]] {
            assert!((d.1.dot(f) - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5 && d.2 == 1.2 && d.0 == Vec3::ZERO);
        }
    }

    /// FUN_00123430's factor: 5.0 from behind on an unaware victim (546 a hit with 78 and STANDARD's
    /// x1.4, take08/09), 1.0 in front of one (109.2, take10), 0.2 in front of a victim that knows the
    /// attacker, x0.3 on the own squad.
    #[test]
    fn the_melee_factor() {
        // (a victim at the origin facing -z: the attacker at +z is behind it, at -z in front)
        let behind = Vec3::new(0.0, 0.0, 1.2);
        let front = Vec3::new(0.0, 0.0, -1.2);
        assert!((melee_factor(0.0, Vec3::ZERO, behind, false, true).0 - 5.0).abs() < 1e-6);
        assert!((melee_factor(0.0, Vec3::ZERO, front, false, true).0 - 1.0).abs() < 1e-6);
        assert!((melee_factor(0.0, Vec3::ZERO, front, false, false).0 - 0.2).abs() < 1e-6);
        assert!((melee_factor(0.0, Vec3::ZERO, behind, true, false).0 - 0.3).abs() < 1e-6);
        // (66 degrees off straight behind is still behind; 67 isn't)
        let off = |deg: f32| Vec3::new(deg.to_radians().sin(), 0.0, deg.to_radians().cos());
        assert!(melee_factor(0.0, Vec3::ZERO, off(66.0), false, false).1 < BEHIND_DOT);
        assert!(melee_factor(0.0, Vec3::ZERO, off(67.0), false, false).1 > BEHIND_DOT);
    }
}
