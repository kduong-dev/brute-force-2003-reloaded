//! Turrets 5 (#479): Y on a turret the player runs (play_turret_control.rs). The gunner update
//! (FUN_0022a7c0, case 3: a living turret that isn't being reprogrammed, 0x22ab7d-0x22ac74) reads Y,
//! VB 10, a press edge over 0.5 (a tap, a hold and a button held from before the take-over do what
//! the A button's do: once, on the press), after the aim, the zoom, the fire request and the team
//! flip and before A. Which of its three cases it is hangs on the body (slot+0x18) and the
//! controller's kept team (+0x34, the team the turret goes back to):
//!
//!  - **The body can't bypass** (no body, or its type's System Bypass byte, type+0x295, clear: Tex,
//!    Brutus, Flint; `turret_hud::has_bypass`, the byte the controls widget's line 2 reads too):
//!    **self-destruct**, 0x22ac59-0x22ac6d. FUN_00223160 deals the turret 10 x its hit points
//!    (turret+0x54 x [0x3a4fdc]) of DTYPE_NORMAL from no attacker (the stack's 0, EDI 0) on its own
//!    combat target (ESI = turret+0x48). The turret dies in that call, and the chain to the hand-over
//!    runs in the one frame: its handler 0x22a450 on CBT_DEAD (DESTROYED to the listeners, alive no
//!    more, the kill reward FUN_00157070: the squad's, the pale "another's" popup, there being no
//!    attacker), the controller's release (0x144f32, FUN_0008a560(slot, 0)) and the player back on the
//!    body (take40: all at one `clk`; take41: the picture cuts in one 60 Hz frame, no fade, no wreck
//!    on screen, "+ 900" in the first on-foot frame, the controls widget fully drawn in the last
//!    turret frame: a self-destruct doesn't set its fade-out flag). The console is dead from then on
//!    (the turret's DESTROYED goes to the property trigger that takes its reticule-action away,
//!    play_triggers.rs). The demo does the damage, the payment and the release in the frame of
//!    the press (`self_destruct`, `Scenery::hurt_now`); the DESTROYED the triggers' update sees is
//!    the next frame's, and the break's debris comes then too, as for any kill.
//!  - **The body can bypass** (Hawk), the turret's kept team **not** the body's (its sensor's team,
//!    `Player::team`): **reprogram**, 0x22abc7-0x22ac26. The kept team becomes the body's, the
//!    controller's reprogramming bit is set (+0x40 bit 0), the countdown is 2.8 (0x22abf2:
//!    0x40333333), the banner is started (`Banner`) and the controls widget's fade-out flag is
//!    set (0x22ac26: play_turret_hud.rs `State::fade_out`, which reads the session's bit). From
//!    the next frame on the controller counts down and the controls are dead (play_turret_control.rs
//!    `control`, play_turret_gun.rs `gunner`: A, the sticks, the trigger and Y itself do nothing,
//!    take43 and take44); at under 0 FUN_0008a560(slot, 0) gives the body back and 0x22acf0 puts the
//!    turret on the kept team, the squad's, with its AI on (take38: `team 0 tfl 07`, 2.761 to 2.794 s
//!    of the game's clock after the press in five takes, 84 frames of 33.3 ms: 2.8 s of game time).
//!  - **The body can bypass and the kept team already is the body's** (a turret reprogrammed
//!    before, taken again: line 2 is hidden then): **a plain slow disconnect**, 0x22ac2f-0x22ac50:
//!    the reprogramming bit, the countdown 0.5 (0x22ac37: 0x3f000000) and the fade-out flag, **no
//!    banner**; the turret ends as it was (take45: `cnt 0.500`, released after 0.509 s).
//!
//! Y and A are both tested in the same call, Y first and A after, so a frame with both presses
//! reprograms and then lets go at once, the kept team already the body's (`control` keeps the
//! game's order; not filmed). Case 3's gate is read before Y's effects: the A of Y's own frame is
//! read as well.
//!
//! **The banner** (class 0xfcd4cbce, vtable 0x39f12c; built by FUN_000cb020, updated at 0xcb100: the
//! turret HUD root's second child, +0x3c, beside the controls widget): one HUD text, h_02bc0fd0
//! "REPROGRAMMING TURRET", set by FUN_000bb600 (the HUD text's body font, colour bytes c0 d7 ff =
//! (192, 215, 255), its shadow bit +0x3b 0x10: the hint lines' words) and then put in the heading
//! font at 24 (FUN_000cd9c0 with h_097ecc77), hidden. Y's reprogram starts it (+0x68 t = 0, +0x6c
//! bit 0). Each update then shows it, adds 0.6 dt to t ([0x3a5038]) and puts the text at
//! x = W - trunc(W x t) (W the view's width, 640 here), y = (H - the banner's own height, 0) / 2 =
//! 240 (the text's top: the glyphs' ink then centres on 258), and past t = 2 ([0x3a5008]) it is
//! hidden and stops. The game's picture is 4:3 and its text can't pass the picture's edges (take38:
//! the text comes in clipped at the right edge and goes out clipped at the left); the demo's window is
//! wider, so the text goes in a node the size of the 4:3 screen that clips what lies outside it
//! (`clip_node`), or the strips beside the picture would show "REPROG" on the first frame and "TURRET" on
//! the last. It runs through the HUD root's update, called at the end of the gunner
//! update (0x22acd7), so it moves in the frame of the press too. The countdown (2.8 s) ends at
//! t = 1.68: the text, 425 units of pen (423 of ink: take38's 422.7) from its left edge, has just
//! left the screen. Measured in take38 and take42 (spec479 §2.7): first visible 0.09 s after the
//! press at the right edge, ink 422.7 wide, cap height 20.7 (rows 248.0 to 268.7 on 640 x 480 units),
//! the caps' centre at y 258 on the human and the Shrike turret alike, colour (201, 216, 252) on the
//! video's pixels, 0.587 W a second of video (0.6 of the game's).
//!
//! Not here (blocked or not filmed): a reprogrammed turret killing, and the squad's and the
//! enemies' answer to it (#480 and #540's AI: take48 saw the enemies' goals change with no hit in 17
//! shots); the wreck of a self-destructed turret seen from outside (it is the break of a kill by
//! shots, take24's, `Scenery`); the sounds of Y, the banner and the self-destruct (none identified
//! in the takes). A session through m09_b's console is run since #481 (`BF_TEST_GOTO` to h_1b2a7b46
//! with `BF_CHARACTER=tex` and `BF_TEST_USE`, the opening letterbox hidden by
//! `BF_TRIGGER_FIRE=trigger_letterbox468,11,0.05`): the Y there is the self-destruct, 1400 dealt and
//! + 900, and the console goes dead with its turret (its property trigger h_021c48c9).
//!
//! A self-destruct needs something to hurt (`can_hurt`: a living turret whose breakable the scenery
//! lists, which every turret a level places has): the game's turret always has its combat target, so
//! the case isn't one there; here a turret without one does nothing for Y and the player stays, the
//! press logged (`control`), rather than being let go from a turret that wasn't destroyed.
//!
//! Test hooks: BF_TEST_VB=10,<s> presses Y at that sim time (play_hints.rs) in a session. On e05,
//! Hawk's own-bypass recipe (docs/play/turrets.md) puts him in the turret at 10.80 s: `BF_TEST_VB=10,12.0`
//! reprograms it. The plain disconnect needs the kept team to be the body's: BF_TEST_TURRET_TEAM=0
//! (play_turret_hud.rs) puts the turret on the squad's team as it is taken. The self-destruct
//! needs a body without System Bypass: BF_CHARACTER=tex with BF_TEST_TURRET_TAKE=<s>,h_e6c32f56
//! (play_turret_control.rs: any body can take the turret) on e05, or Hawk with
//! BF_TEST_TURRET_HUD=<rings>,<motion>,0 (play_turret_hud.rs: the bypass byte the HUD's line 2
//! and Y both read). BF_TURRET_LOG=1 logs Y's case and the banner's start and end; =3 adds the
//! watch rows' `ctlkt` (the kept team), `rp` (the reprogramming bit) and `cnt` (the countdown) for
//! the turret a session runs (play_turret_ai.rs).

use super::fonts::{record_text, Across, RecordText, HEADING24};
use super::triggers::hints;
use super::turret_control::{Session, TurretControl};
use super::turret_hud::{self, HudUpdate};
use super::turrets::{self, Turret, TurretUpdate};
use super::*;

/// VB_TOGGLE_WEAPON, the Y button: VB 10 over 0.5 in the gunner update (0x22ab7d: `fcomp` against
/// [0x3a4f74], 0.5), a press edge (`Binding::press` in play_hints.rs: mode 1 in game-options'
/// bindings).
pub(super) const VB_Y: i64 = 10;
/// The reprogram's countdown: controller+0x3c = 0x40333333 (0x22abf2), 2.8 s.
pub(super) const REPROGRAM_TIME: f32 = 2.8;
/// The plain disconnect's countdown: controller+0x3c = 0x3f000000 (0x22ac37), 0.5 s.
pub(super) const PLAIN_TIME: f32 = 0.5;
/// The self-destruct's amount over the turret's hit points: [0x3a4fdc], 10.0 (the argument of
/// FUN_00223160 at 0x22ac6d, 0x44af0000 = 1400.0 on the 140 hit point Shrike turret: take40).
pub(super) const SELF_DESTRUCT_FACTOR: f32 = 10.0;
/// The self-destruct's damage type: DTYPE_NORMAL, 0 (the push of 0 before the call at 0x22ac5c; a
/// fall's, FUN_0012b740, is the same). A turret type lists no factor for it, so it takes it whole.
pub(super) const DTYPE_NORMAL: i64 = 0;
/// The banner's text: h_02bc0fd0 "REPROGRAMMING TURRET" (read at 0xcb0b8).
const S_BANNER: u32 = 0x02BC_0FD0;
/// How fast the banner's t rises a second: [0x3a5038], 0.6 (0xcb100).
const BANNER_RATE: f32 = 0.6;
/// The banner's t past which it is hidden and stops: [0x3a5008], 2.0 (0xcb100).
const BANNER_END: f32 = 2.0;
/// The view's width the banner crosses, in units (the view's +0x20 that 0xcb100 reads: 640 here).
const SCREEN_W: i32 = 640;
/// The banner text's top: (the view's height 480 - the banner widget's own height, 0) / 2 (0xcb15f-0xcb16d),
/// the middle of the picture. The heading font's cap rows then lie at 248.0-268.7 (take38's frames:
/// rows 372 to 402 of 1280 x 720, the 4:3 picture's units at 1.5 pixels).
const BANNER_Y: f32 = 240.0;
/// The share of the banner's shadow: the hint words' (FUN_000c99d0: alpha x 128, half), the text
/// widget's shadow bit (+0x3b 0x10) being set by FUN_000bb600 as for the hint lines' text. **A
/// guess of the same kind as theirs**: take38's banner shows a dark edge one unit down and right of
/// the glyphs (the frame at 3.5 s, enlarged 8 times), its alpha was not measured.
const SHADOW_SHARE: f32 = 0.5;
/// The power the console's stored-value blend takes in Bevy's linear one for the shadow (as
/// play_hints.rs `words` and play_turret_hud.rs `SHADOW_POWER`: 2.2).
const SHADOW_POWER: f32 = 2.2;

/// Which of Y's three cases a press is (see the module notes): the body's System Bypass byte, the
/// controller's kept team and the body's team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Case {
    /// a body with System Bypass, the kept team not the body's: the kept team becomes the body's, 2.8 s
    /// and the banner (0x22abc7-0x22ac26)
    Reprogram,
    /// a body with System Bypass, the kept team already the body's: 0.5 s, no banner (0x22ac2f-0x22ac50)
    Plain,
    /// a body without System Bypass: the turret is dealt 10 x its hit points (0x22ac59-0x22ac6d)
    SelfDestruct,
}

/// Y's case (0x22ab99-0x22abc5): a body without the skill self-destructs the turret; one with it
/// reprograms it unless the kept team is the body's own team already (the compare at 0x22abc2),
/// where it is the plain disconnect.
pub(super) fn case(bypass: bool, kept_team: i64, body_team: i64) -> Case {
    if !bypass {
        Case::SelfDestruct
    } else if kept_team == body_team {
        Case::Plain
    } else {
        Case::Reprogram
    }
}

/// What Y's reprogram or plain disconnect sets on the controller besides the reprogramming bit
/// (0x22abe3-0x22ac50): the kept team, the countdown and whether the banner starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Started {
    /// controller+0x34 after Y: the body's team for the reprogram (0x22abe3), unchanged for the plain one
    pub kept_team: i64,
    /// controller+0x3c after Y: REPROGRAM_TIME or PLAIN_TIME
    pub countdown: f32,
    /// the banner is started (the reprogram only: 0x22ac0b-0x22ac18)
    pub banner: bool,
}

/// What `case` does to a controller whose kept team is `kept_team` and whose body is on `body_team`:
/// the two cases that go through the countdown give their numbers, the self-destruct None (it changes
/// nothing here: `self_destruct`).
pub(super) fn started(case: Case, kept_team: i64, body_team: i64) -> Option<Started> {
    match case {
        Case::Reprogram => Some(Started { kept_team: body_team, countdown: REPROGRAM_TIME, banner: true }),
        Case::Plain => Some(Started { kept_team, countdown: PLAIN_TIME, banner: false }),
        Case::SelfDestruct => None,
    }
}

/// Y's effect on the controller (0x22abe3-0x22ac50) for the two cases that go through the countdown:
/// the reprogramming bit, the countdown and, for the reprogram, the kept team and the banner (`started`).
/// The controls widget's fade-out flag, which both set, is play_turret_hud.rs's own reading of the
/// session's bit.
pub(super) fn start(s: &mut Session, case: Case, body_team: i64) {
    let Some(st) = started(case, s.kept_team, body_team) else { return };
    s.kept_team = st.kept_team;
    s.reprogramming = true;
    s.countdown = st.countdown;
    if st.banner {
        s.banner.start();
    }
}

/// Whether the self-destruct has something to hurt: the turret is alive and its breakable is in the
/// scenery's list (its hit points, which it takes `SELF_DESTRUCT_FACTOR` x of). Every turret a level
/// places is (`find_turrets`), as every game turret has the combat target FUN_00223160 deals to
/// (ESI = turret+0x48); a turret without one is a guard here, not a case of the game's.
pub(super) fn can_hurt(scenery: &super::scenery::Scenery, t: &Turret) -> bool {
    t.alive && t.breakable.is_some_and(|b| scenery.hit_points(b).is_some())
}

/// The self-destruct (0x22ac59-0x22ac6d, and the turret's handler 0x22a450 on the death it
/// causes): the turret takes `SELF_DESTRUCT_FACTOR` x its hit points of `DTYPE_NORMAL` from
/// nobody (`Scenery::hurt_now`, in this frame), and if that kills it (a type's factor of 0 for the
/// damage type would not: none lists one for NORMAL) it is alive no more and pays its kill reward
/// with no attacker (`turrets::die`: the squad's, the pale popup, once). Returns what it dealt, for the
/// log; None for a turret with nothing to hurt (`can_hurt`, which `control` asks first, so the session
/// is not ended by a Y that did nothing).
pub(super) fn self_destruct(scenery: &mut super::scenery::Scenery, campaign: &mut flags::Campaign, game: &Game, player: &Player, t: &mut Turret) -> Option<f32> {
    let b = t.breakable?;
    let amount = scenery.hit_points(b)? * SELF_DESTRUCT_FACTOR;
    scenery.hurt_now(game, b, amount, DTYPE_NORMAL, false, player.sim_time);
    if world::arena().is_some_and(|a| a.is_dead(b)) {
        turrets::die(t, None, campaign, game, player);
    }
    Some(amount)
}

/// The banner's state (the HUD root's second child, +0x3c: t at +0x68, the running bit at +0x6c
/// bit 0), kept in the session (play_turret_control.rs `Session::banner`) and its nodes.
#[derive(Default)]
pub(super) struct Banner {
    /// +0x68: how far across it has gone, 0 at the start, up to `BANNER_END`
    t: f32,
    /// +0x6c bit 0: started by Y and not yet past `BANNER_END`
    running: bool,
    /// the nodes it is drawn with, once they have been made under the HUD's screen: the clip
    /// (`clip_node`) and the text node inside it
    nodes: Option<(Entity, Entity)>,
}

impl Banner {
    /// Y's start (0x22ac0b-0x22ac18): t = 0 and the running bit set.
    pub(super) fn start(&mut self) {
        self.t = 0.0;
        self.running = true;
    }

    /// One update of `dt` s (0xcb100): t gains `BANNER_RATE` x dt, and the text's x is the view's
    /// width less the whole units of width x t; past `BANNER_END` t goes back to 0, the bit is
    /// cleared and the text is hidden. Returns the x it is placed at while it runs (also on the
    /// frame it ends, where the game writes it and hides the text in the same call), None when
    /// it isn't running.
    fn step(&mut self, dt: f32) -> Option<i32> {
        if !self.running {
            return None;
        }
        self.t += dt * BANNER_RATE;
        let x = banner_x(self.t);
        if self.t > BANNER_END {
            self.t = 0.0;
            self.running = false;
        }
        Some(x)
    }
}

/// The banner text's x at `t` (0xcb13d-0xcb15a): the view's width less the truncated width x t.
fn banner_x(t: f32) -> i32 {
    SCREEN_W - (SCREEN_W as f32 * t) as i32
}

/// The node the banner's text goes in: the whole 4:3 screen of the HUD (absolute, 100% x 100% of
/// `State::screen`), clipping what its children draw outside it (`Overflow::clip`). The text starts at
/// the screen's right edge and leaves past its left one, and the game's picture ends there; the demo's
/// window is wider than 4:3 (every `BF_CAPTURE` is 16:9), so without the clip the glyphs would draw in the
/// strips beside the picture. The record text's own node (play_fonts.rs `record_text`) keeps what
/// overflows it visible, so the clip is its parent.
fn clip_node() -> Node {
    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0),
           overflow: Overflow::clip(), ..default() }
}

/// The banner's system, in the turrets' schedule after the HUD's update, which makes the nodes it
/// hangs under (the game's HUD root updates its two children in the one call, 0x22acd7), and before the
/// turrets' own AI (play_turret_ai.rs `drive`, also after the HUD's update and before the slew, which
/// reads the session too): the order is pinned, not left to the scheduler.
pub fn plugin(app: &mut App) {
    app.add_systems(TurretUpdate, banner.after(HudUpdate).before(super::turret_ai::AiUpdate).before(turrets::slew_turrets)
        .run_if(in_state(AppState::Playing)));
}

/// The banner's update (0xcb100): its t stepped by the frame's time (0 under a pause), the text made
/// (in its clip, `clip_node`) under the HUD's screen when it starts to show, placed at its x, and taken
/// away when it stops (or the session ends: the HUD's root goes with its children, and the nodes with it).
fn banner(mut commands: Commands, time: Res<Time>, mut ctl: ResMut<TurretControl>, game: Res<GameData>, player: Res<Player>,
          mut texts: Query<&mut RecordText>) {
    let Some(s) = ctl.session.as_mut() else { return };
    let Some(x) = s.banner.step(frame_dt(&time)) else { return };
    let log = std::env::var("BF_TURRET_LOG").is_ok();
    if s.banner.nodes.is_none() {
        // (under the HUD's screen, once the HUD has its nodes: the controls widget's sibling)
        if let Some(screen) = s.hud.screen() {
            let text = game.0.strings.get(&S_BANNER).cloned().unwrap_or_default();
            let colour = Color::srgb_u8(hints::TEXT_COLOUR[0], hints::TEXT_COLOUR[1], hints::TEXT_COLOUR[2]);
            let shadow = Color::srgba_u8(hints::SHADOW_COLOUR[0], hints::SHADOW_COLOUR[1], hints::SHADOW_COLOUR[2], 255)
                .with_alpha(1.0 - (1.0 - SHADOW_SHARE).powf(SHADOW_POWER));
            let clip = commands.spawn((Name::new("turret banner clip"), clip_node(), ChildOf(screen))).id();
            let e = commands.spawn((Name::new("turret banner"), ChildOf(clip),
                                    record_text(&text, x as f32, BANNER_Y, &HEADING24, vec![colour], Some(shadow), Across::Left))).id();
            s.banner.nodes = Some((clip, e));
            if log {
                println!("t {:.2}: turret h_{:08x} banner starts: {text:?}, x {x}", player.sim_time, s.name);
            }
        }
    }
    if let Some(Ok(mut t)) = s.banner.nodes.map(|(_, e)| texts.get_mut(e)) {
        let want = x as f32;
        if t.x != want {
            t.x = want;
        }
    }
    if !s.banner.running {
        // (the frame it ends on: written and hidden in the one call)
        if let Some((clip, _)) = s.banner.nodes.take() {
            commands.entity(clip).despawn();
        }
        if log {
            println!("t {:.2}: turret h_{:08x} banner ends", player.sim_time, s.name);
        }
    }
}

/// What the Y branch adds to `BF_TURRET_LOG`'s watch row of the session's turret (`ctlkt`, `rp`,
/// `cnt`: the names of #233's watch logs, take38's csv): the controller's kept team, its
/// reprogramming bit and its countdown. Empty for a turret no session runs.
pub(super) fn watch_columns(ctl: &TurretControl, name: u32) -> String {
    ctl.session.as_ref().filter(|s| s.name == name)
        .map_or_else(String::new, |s| format!(" ctlkt {} rp {} cnt {:.3}", s.kept_team, s.reprogramming as u8, s.countdown))
}

/// Y's case with the body's System Bypass byte (`turret_hud::has_bypass`: the one the HUD's line 2 reads)
/// and the body's team (`Player::team`), for the controller's update.
pub(super) fn case_of(player: &Player, kept_team: i64) -> Case {
    case(turret_hud::has_bypass(player), kept_team, player.team as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0x22ab99-0x22abc5: no System Bypass is the self-destruct whatever the teams are; with it the
    /// kept team decides, reprogram when it isn't the body's and the plain disconnect when it is.
    #[test]
    fn y_has_three_cases() {
        assert_eq!(case(false, 1, 0), Case::SelfDestruct);
        assert_eq!(case(false, 0, 0), Case::SelfDestruct);
        assert_eq!(case(true, 1, 0), Case::Reprogram);
        assert_eq!(case(true, 0, 0), Case::Plain);
    }

    /// The countdowns (0x22abf2 and 0x22ac37) and the self-destruct's factor: take38's 2.8 s, take45's
    /// 0.5 s, take40's 1400.0 on a 140 hit point turret.
    #[test]
    fn the_numbers_are_the_takes() {
        assert_eq!(REPROGRAM_TIME.to_bits(), 0x4033_3333);
        assert_eq!(PLAIN_TIME.to_bits(), 0x3f00_0000);
        assert_eq!((140.0 * SELF_DESTRUCT_FACTOR).to_bits(), 0x44af_0000);
    }

    /// The banner: t gains 0.6 dt, x = 640 less the truncated 640 x t; at the release (2.8 s of game
    /// time) t is 1.68 and the text, 425 units of pen from its left edge, has left the screen; it
    /// stops past t = 2 (3.33 s).
    #[test]
    fn the_banner_crosses_in_under_the_countdown() {
        let mut b = Banner::default();
        assert_eq!(b.step(1.0 / 30.0), None);
        b.start();
        assert!(b.running);
        // (the press's own frame: 0.02, 12 units in)
        assert_eq!(b.step(1.0 / 30.0), Some(628));
        // (a second of the game's time, 30 frames in: 0.6 W, 384 units, 0.587 W of the take's video second)
        let mut x = 0;
        for _ in 0..29 {
            x = b.step(1.0 / 30.0).unwrap();
        }
        assert!((x - (640 - 384)).abs() <= 1, "{x}");
        // (the countdown's end, 84 frames after the press's: the text's right edge, 425 along, is off)
        for _ in 0..54 {
            b.step(1.0 / 30.0);
        }
        let end = banner_x(b.t);
        assert!(end + HEADING24.measure("REPROGRAMMING TURRET") as i32 <= 0, "{end}");
        // (it runs to t = 2 and is hidden then)
        let mut last = None;
        while b.running {
            last = b.step(1.0 / 30.0);
        }
        assert!(last.is_some() && !b.running);
        assert_eq!(b.step(1.0 / 30.0), None);
        // (a paused frame doesn't move it)
        b.start();
        assert_eq!(b.step(0.0), Some(640));
    }

    /// The banner's text in the heading font at 24: 425 units of pen, 423 of ink (take38 and take42
    /// measure 422.7 and 422 of ink).
    #[test]
    fn the_banner_is_as_wide_as_the_takes() {
        assert_eq!(HEADING24.measure("REPROGRAMMING TURRET"), 425.0);
    }

    /// Y's two countdown cases (0x22abe3-0x22ac50): the reprogram takes the body's team, 2.8 s and the
    /// banner; the plain disconnect keeps the team (the body's already), 0.5 s and none; the
    /// self-destruct sets nothing here.
    #[test]
    fn the_reprogram_takes_the_bodys_team_and_the_plain_one_keeps_it() {
        assert_eq!(started(Case::Reprogram, 1, 0), Some(Started { kept_team: 0, countdown: REPROGRAM_TIME, banner: true }));
        assert_eq!(started(Case::Plain, 0, 0), Some(Started { kept_team: 0, countdown: PLAIN_TIME, banner: false }));
        assert_eq!(started(Case::SelfDestruct, 1, 0), None);
    }

    /// The banner's text is cut at the 4:3 screen's edges (take38; the demo's window is wider): its
    /// parent is a node the whole size of the screen that clips both ways.
    #[test]
    fn the_banner_is_clipped_to_the_screen() {
        let n = clip_node();
        assert_eq!(n.overflow, Overflow::clip());
        assert_eq!((n.width, n.height), (Val::Percent(100.0), Val::Percent(100.0)));
        assert_eq!(n.position_type, PositionType::Absolute);
    }
}
