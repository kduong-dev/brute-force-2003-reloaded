//! A held direction on the front end's screens (#882; viewer/docs/menu.md § A held direction): it steps
//! in its press's own frame, then after 0.25 s, each wait 0.025 s shorter, down to 0.05 s for good, on the
//! game's menu repeat timer (FUN_000fff00 and FUN_000ffeb0), the one OPTIONS has (play_settings_menu.rs
//! `step_timer`). Every page of the game's front end is a menu of one class (vtable 0x39e3d8, built by
//! FUN_000ff7b0), whose input 0x100510 (its vtable +0x40, called by its update 0x1006f0, +0x3c) runs that
//! timer and is in no other vtable, so the rules pages' spinners, SELECT MISSION's carousel, the lists and
//! the join page's quadrants (a menu each, on its own pad: FUN_000efa30) repeat on it. So does the pause menu
//! over a frozen game, a menu of that class too: `HeldRows` is its timer (#950). The end screen and the match's
//! results screen have nothing a direction does: the first takes no Up or Down (0x106f04), the second has one
//! item alone.
//!
//! The game's rules, read from its code (no footage shows a held key on these screens):
//! * what a step does is the screen's own, as for a press (its sound, its wrap): a repeat too goes round at a
//!   list's ends with the move sound (`step_pick`, #950) and stops at a listbox's in silence (`step_listbox`, #797);
//! * a menu is built with its timer at zero (FUN_000ff7b0 zeroes +0x84 and +0x88), so another screen, or
//!   on the join page another page of a device's quadrant, starts it again: a direction held into it steps
//!   there at once;
//! * a menu whose input doesn't run keeps its timer as it is (#950): 0x100510 returns before it counts it down
//!   where another menu has taken the frame's input (the menu system's +0x6c, 0x2e3eb0, a flag that a menu's
//!   update sets when its input took a press and a menu's opening too, cleared as the next frame's update
//!   begins) and where the menu isn't active (its +0x28 bit 1: under a box, or a page opened after it). The pause
//!   menu's stands so under a box (`HeldRows::step`).
//!
//! Reloaded's own rules:
//! * a page come back to with B starts its timer again, as any other screen (`Repeats::screen`), where the game's
//!   was kept open under the later ones and goes on from where its timer stood: a direction held through B
//!   steps there up to one wait (0.25 s) sooner than in the game;
//! * the join page's devices each have a timer that runs every frame, where the game's quadrants skip a frame
//!   that another one's input took;
//! * a direction counts as held only once the menu has seen it pressed as a direction (`Repeats::arm`), a
//!   device at a time: a key already down when the menu had no say (the letter that ended a typed name, the
//!   key that skipped a movie or the credits, one held through a map) doesn't repeat until it is let go and
//!   pressed again. The game's menus read the pad alone and type no letters with it;
//! * a direction pressed while another is held passes at once and starts the ramp again, where the game's
//!   one timer for the four directions (and OPTIONS') keeps its time and takes the two as a diagonal;
//! * a press or a click on a repeat's frame takes it alone, the repeat dropped (the ramp keeps its time), so
//!   that a fast repeat doesn't swallow it on the screens that take a direction before A or B. The game gives
//!   the direction the frame on a spinner (a button tries its buddies before A, 0x1096f0 at
//!   0x109710-0x109733) and on the carousel (0x1038e0 steps and returns before it looks at A), and A on a
//!   list (0x100510 gives the selected item the buttons before its own 0x100250 moves the focus).
//!
//! OPTIONS and PROFILE OPTIONS step a timer of their own (play_settings_menu.rs `input`), from the holds
//! `arm` leaves. The DEMOS launcher (demos.xbe, not one of these menus) takes the same ramp, Reloaded's own;
//! its list still drops presses while one of its animations runs.
//!
//! A child of play_menu.rs, whose `input` calls `Repeats::arm` as it reads the devices, `Repeats::screen`
//! after the mouse, then `Repeats::add_join` on the join page, or `Repeats::add` once the keys the screen
//! doesn't take are dropped (no system of its own); play_pause_menu.rs keeps a `HeldRows` with its open menu. No
//! test hook of its own: BF_MENU_PRESS holds a direction (`right@2.0:1.5`), its press seen as a direction in its
//! first frame, and BF_TEST_PAUSE one on the pause menu (`down@4:1.5`).

use std::collections::HashMap;
use std::time::Duration;

use super::devices::{Device, Frame};
use super::multiplayer::{JoinPage, Teams};
use super::options::{step_timer, Dir, StepTimer};
use super::{Asked, Held, Screen};

/// The front end's repeat timers and what they read, kept from frame to frame (play_menu.rs `input`'s
/// `Local`): the screen's timer, which takes every device's directions together as the screen's one menu
/// does; one a device for the join page, whose quadrants are menus of their own; and each device's armed
/// directions.
#[derive(Default)]
pub(super) struct Repeats {
    /// the screen they run for: another starts them all again (a new menu's timer is zero)
    screen: Option<Screen>,
    /// the screen's timer
    menu: StepTimer,
    /// the join page's, one for each device there, with its quadrant and the quadrant's page when it last
    /// stepped (each page is a menu of its own: another starts the device's timer again)
    quadrants: HashMap<Device, (Option<(usize, JoinPage)>, StepTimer)>,
    /// each device's directions armed (`arm`): pressed as directions in a frame the menu's input read, and
    /// held since
    armed: HashMap<Device, Held>,
    /// the frame's time (`Time::elapsed`) when the menu's input last ran: a frame it didn't run in (a movie,
    /// the credits, a map) may have let a key go and pressed it again unseen, so nothing stays armed across one
    seen: Option<Duration>,
}

impl Repeats {
    /// Each device's holds in `frame` kept only where they are armed (see the module notes), before anything
    /// reads them: a direction is armed by its press in a frame the menu's input reads (`Asked::up` ..., while
    /// a name is typed the arrows' and the d-pad's alone: play_menu.rs `read_from`) and stays armed while it
    /// is held. `now` and `dt` are the frame's time and its step (`Time::elapsed`, `Time::delta`): a frame
    /// whose time less its step isn't when the input last ran comes after one it didn't run in, and finds
    /// nothing armed.
    pub(super) fn arm(&mut self, frame: &mut Frame, now: Duration, dt: Duration) {
        let was = if self.seen == now.checked_sub(dt) { std::mem::take(&mut self.armed) } else { HashMap::new() };
        self.armed.clear();
        self.seen = Some(now);
        for (device, asked, held) in frame.each() {
            let before = was.get(&device).copied().unwrap_or_default();
            *held = Held {
                up: held.up && (before.up || asked.up),
                down: held.down && (before.down || asked.down),
                left: held.left && (before.left || asked.left),
                right: held.right && (before.right || asked.right),
            };
            if *held != Held::default() {
                self.armed.insert(device, *held);
            }
        }
    }

    /// The screen shown, after the mouse (which may have changed it): another than the last starts every
    /// timer again, as a page opens as a new menu with its timer at zero (FUN_000ff7b0 zeroes +0x84 and +0x88).
    /// OPTIONS and PROFILE OPTIONS count, though they step their own timer: leaving one is another screen too.
    pub(super) fn screen(&mut self, screen: Screen) {
        if self.screen != Some(screen) {
            (self.screen, self.menu) = (Some(screen), StepTimer::default());
            self.quadrants.clear();
        }
    }

    /// The repeats of the directions `held` on the screen, added to `asked`, the screen's asks (every device's
    /// and the mouse's together, without the keys the screen doesn't take: play_menu.rs `input`), `dt` the
    /// frame's time. Not for OPTIONS, PROFILE OPTIONS or the join page.
    pub(super) fn add(&mut self, asked: &mut Asked, held: Held, dt: f32) {
        let busy = !asked.is_empty();
        step(&mut self.menu, asked, held, dt, busy);
    }

    /// The join page's repeats (#787: each device's quadrant is a menu of its own, read on its pad,
    /// FUN_000efa30), added to each device's asks in `frame`, which `Frame::pressed` reads afterwards. A
    /// device's timer starts again when its quadrant, or the quadrant's page, isn't what it was (`teams`'
    /// seats: each page, Select Profile h_eff8bf10, Select Team h_fa2e32b7, Select Character h_ebad668d and
    /// the ready line h_e3cb03c9, is a menu of the quadrant's, built with its timer at zero). The page takes
    /// the directions, A, START and B (play_multiplayer_menu.rs `seat_press`), and the mouse's `clicked` is the
    /// keyboard's press (`click_press`): either takes the device's repeat's frame alone.
    pub(super) fn add_join(&mut self, frame: &mut Frame, teams: &Teams, clicked: bool, dt: f32) {
        let mut kept = HashMap::new();
        for (device, asked, held) in frame.each() {
            let page = teams.quadrant_page(device);
            let (was, mut timer) = self.quadrants.remove(&device).unwrap_or((page, StepTimer::default()));
            if was != page {
                timer = StepTimer::default();
            }
            let busy = asked.select || asked.start || asked.back || (clicked && device == Device::Keys);
            step(&mut timer, asked, *held, dt, busy);
            kept.insert(device, (page, timer));
        }
        // (a device not in the frame holds nothing, which sets its timer back: `step_timer`)
        self.quadrants = kept;
    }
}

/// Up and Down as the pause menu has them in a frame: pressed in it, held down in it, or stepped by the hold
/// (`HeldRows`).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct UpDown {
    pub up: bool,
    pub down: bool,
}

/// The pause menu's held Up or Down (#950; play_pause_menu.rs): its menu h_fdcd29b4 is of the front end's class,
/// so its rows step on the same timer, by the rules above. Kept with the open menu: each opening is a new menu,
/// its timer at zero.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct HeldRows {
    timer: StepTimer,
    /// the directions that count as held (`arm`)
    armed: UpDown,
}

impl HeldRows {
    /// The directions `held` down kept only where they are armed, as the front end's (`Repeats::arm`; Reloaded's
    /// own rule): each by its press in a frame the menu is up, under a box or the settings screen too, and for as
    /// long as it is held. So W or S held from walking as Esc opens the menu doesn't step it until it is let go
    /// and pressed again; the game's new menu, its timer at zero, would step at once under a stick still held (its
    /// code; not filmed). Every frame the menu is up.
    pub(crate) fn arm(&mut self, pressed: UpDown, held: UpDown) {
        self.armed = UpDown { up: held.up && (self.armed.up || pressed.up), down: held.down && (self.armed.down || pressed.down) };
    }

    /// The step a direction held makes in this frame, `dt` its time, as `step`: none in the frame of a press of Up or
    /// Down, which starts the ramp again, nor with both held. Only in a frame the menu itself reads: under a box or
    /// the settings screen the timer stands, as the game's does while its menu isn't active.
    pub(crate) fn step(&mut self, pressed: UpDown, dt: f32) -> UpDown {
        if pressed.up || pressed.down {
            self.timer = StepTimer::pressed();
            return UpDown::default();
        }
        let dir = step_timer(&mut self.timer, 0, self.armed.down as i32 - self.armed.up as i32, dt);
        UpDown { up: dir == Some(Dir::Up), down: dir == Some(Dir::Down) }
    }
}

/// One menu's frame (see the module notes): a direction pressed passes as it is and starts the ramp again
/// (the press's own frame is its first step: `StepTimer::pressed`), one pressed while another is held too;
/// with none pressed, those held down step on the ramp (`step_timer`, which gives nothing while nothing is
/// held or two ways are at once) and are marked as a repeat (`Asked::repeat`), unless `busy`, the frame
/// asking something else the screen takes, which then goes alone (the ramp keeps its time).
fn step(timer: &mut StepTimer, asked: &mut Asked, held: Held, dt: f32, busy: bool) {
    if asked.up || asked.down || asked.left || asked.right {
        *timer = StepTimer::pressed();
        return;
    }
    let x = held.right as i32 - held.left as i32;
    let y = held.down as i32 - held.up as i32;
    let Some(dir) = step_timer(timer, x, y, dt) else { return };
    if busy {
        return;
    }
    match dir {
        Dir::Up => asked.up = true,
        Dir::Down => asked.down = true,
        Dir::Left => asked.left = true,
        Dir::Right => asked.right = true,
    }
    asked.repeat = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::campaign;
    use super::super::multiplayer::Seat;
    use bevy::input::ButtonInput;
    use bevy::prelude::KeyCode;

    /// A frame at the console's 29.97 a second.
    const DT: f32 = 1001.0 / 30000.0;

    /// A frame where each device given holds the direction `dir` of its (`up`, `down`, `left`, `right`),
    /// and presses it too where `press` says.
    fn frame(holds: &[(Device, &str, bool)]) -> Frame {
        let mut f = Frame::default();
        for &(d, dir, press) in holds {
            let (asked, held) = f.of(d);
            let (a, h) = match dir {
                "up" => (&mut asked.up, &mut held.up),
                "down" => (&mut asked.down, &mut held.down),
                "left" => (&mut asked.left, &mut held.left),
                _ => (&mut asked.right, &mut held.right),
            };
            (*a, *h) = (press, true);
        }
        f
    }

    /// The menu's frames as `input` takes them, one `DT` apart: the repeats and the frame's time.
    #[derive(Default)]
    struct Run {
        repeats: Repeats,
        now: Duration,
    }

    impl Run {
        /// The next frame's time and step (a gap of `frames` the input didn't run in before it).
        fn tick(&mut self, frames: u32) -> (Duration, Duration) {
            let dt = Duration::from_secs_f32(DT);
            self.now += dt * (frames + 1);
            (self.now, dt)
        }

        /// A frame on a screen but the join page: the holds armed, the screen seen, the devices merged and
        /// the repeats added (none on OPTIONS or PROFILE OPTIONS, which step their own).
        fn take(&mut self, screen: Screen, mut frame: Frame) -> Asked {
            let (now, dt) = self.tick(0);
            self.repeats.arm(&mut frame, now, dt);
            self.repeats.screen(screen);
            let (mut asked, held) = frame.merged();
            if !matches!(screen, Screen::Options | Screen::Campaign(campaign::Step::ProfileOptions)) {
                self.repeats.add(&mut asked, held, DT);
            }
            asked
        }

        /// A frame on the join page with `teams`' quadrants: each device's asks with its repeats.
        fn join(&mut self, mut frame: Frame, teams: &Teams, clicked: bool) -> Vec<(Device, Asked)> {
            let (now, dt) = self.tick(0);
            self.repeats.arm(&mut frame, now, dt);
            self.repeats.screen(Screen::Members);
            self.repeats.add_join(&mut frame, teams, clicked, DT);
            frame.pressed()
        }

        /// The frames (of `n`) on which `screen` steps right, each with whether it's a repeat: device 1
        /// presses Right on frame 0 and holds it on.
        fn steps(&mut self, screen: Screen, n: usize) -> Vec<(usize, bool)> {
            (0..n).filter_map(|f| {
                let asked = self.take(screen, frame(&[(Device::Hook(1), "right", f == 0)]));
                asked.right.then_some((f, asked.repeat))
            }).collect()
        }

        /// The frames (of `n`) on which `screen` steps right while device 1 holds Right without pressing it.
        fn held(&mut self, screen: Screen, n: usize) -> Vec<usize> {
            (0..n).filter(|_| self.take(screen, frame(&[(Device::Hook(1), "right", false)])).right).collect()
        }
    }

    /// A held direction on a front-end screen steps as OPTIONS' does (#882): the press's frame, then 8, 7,
    /// 6, 6, 5, 4, 3, 3 frames and 2 for good at the console's 29.97 a second (0.25 s down to 0.05; a
    /// capture's 30 a second gives 8, 7, 7, 6 ...), the repeats marked; let go, the next press steps at once
    /// and starts the ramp again.
    #[test]
    fn a_held_direction_steps_on_the_menus_ramp() {
        let mut run = Run::default();
        let got = run.steps(Screen::Setup, 80);
        assert_eq!(got[0], (0, false), "the press's own frame");
        assert!(got[1..].iter().all(|s| s.1), "then repeats");
        let gaps: Vec<usize> = got.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert_eq!(gaps[..11], [8, 7, 6, 6, 5, 4, 3, 3, 2, 2, 2], "{got:?}");
        assert_eq!(run.take(Screen::Setup, Frame::default()), Asked::default(), "let go");
        let again = run.steps(Screen::Setup, 9);
        assert_eq!(again, [(0, false), (8, true)]);
    }

    /// Another screen's timer is zero (a menu is built with it, FUN_000ff7b0): a direction pressed on one
    /// screen and held into the next steps there at once, a repeat, then waits the full 0.25 s. OPTIONS and
    /// PROFILE OPTIONS step their own; coming back from one is another screen again.
    #[test]
    fn a_screen_starts_the_timer_again() {
        let mut run = Run::default();
        run.steps(Screen::Setup, 40);
        assert_eq!(run.held(Screen::Missions, 9), [0, 8]);
        assert_eq!(run.held(Screen::Options, 40), Vec::<usize>::new());
        assert_eq!(run.held(Screen::Campaign(campaign::Step::ProfileOptions), 40), Vec::<usize>::new());
        assert_eq!(run.held(Screen::Main, 9), [0, 8], "back from PROFILE OPTIONS");
    }

    /// A direction held but never pressed while the menu read it (#882's review: the key that skipped a
    /// movie or the credits, held as the menu opens) doesn't step, on any screen; let go and pressed again, it
    /// steps and repeats. A press the menu saw stays armed through screens until it is let go.
    #[test]
    fn a_key_down_before_the_menu_saw_it_doesnt_repeat() {
        let mut run = Run::default();
        assert_eq!(run.held(Screen::Main, 30), Vec::<usize>::new(), "W held from the credits' skip");
        assert_eq!(run.held(Screen::Title, 30), Vec::<usize>::new());
        run.take(Screen::Title, Frame::default());
        assert_eq!(run.steps(Screen::Title, 9), [(0, false), (8, true)], "pressed again");
        assert_eq!(run.held(Screen::Main, 9), [0, 8], "then held into the main menu");
    }

    /// A frame the menu's input didn't run in (a movie, a map) drops every arm: a key down after it is held
    /// only from its next press, whatever was pressed before it.
    #[test]
    fn a_frame_unseen_drops_the_arms() {
        let mut run = Run::default();
        run.steps(Screen::Setup, 20);
        run.tick(120);
        assert_eq!(run.held(Screen::Missions, 30), Vec::<usize>::new(), "D held through a map");
        assert_eq!(run.held(Screen::Setup, 30), Vec::<usize>::new());
    }

    /// The keyboard's letters while a name is typed aren't directions (play_menu.rs `read_from`): D typed on
    /// SESSION NAME and still down as Enter opens SELECT MISSION doesn't step its carousel (#882's review);
    /// the arrow pressed while typing is a direction, and steps at once on the screen it is held into.
    #[test]
    fn a_letter_typed_isnt_a_held_direction() {
        let mut run = Run::default();
        let mut keys = ButtonInput::<KeyCode>::default();
        let read = |run: &mut Run, keys: &mut ButtonInput<KeyCode>, typing: bool, screen: Screen| -> Asked {
            let mut f = Frame::default();
            *f.of(Device::Keys) = super::super::read_from(Some(&*keys), &[], typing, typing);
            keys.clear();
            run.take(screen, f)
        };
        let name = Screen::Host(super::super::host::Page::Name);
        keys.press(KeyCode::KeyD);
        assert_eq!(read(&mut run, &mut keys, true, name), Asked::default(), "D typed, not Right");
        let carousel: Vec<usize> = (0..30).filter(|_| read(&mut run, &mut keys, false, Screen::Missions).right).collect();
        assert_eq!(carousel, Vec::<usize>::new(), "D still down on SELECT MISSION");
        keys.release(KeyCode::KeyD);
        read(&mut run, &mut keys, false, Screen::Missions);
        keys.press(KeyCode::KeyD);
        let carousel: Vec<usize> = (0..9).filter(|_| read(&mut run, &mut keys, false, Screen::Missions).right).collect();
        assert_eq!(carousel, [0, 8], "pressed again on SELECT MISSION");
        keys.release(KeyCode::KeyD);
        read(&mut run, &mut keys, false, Screen::Missions);
        keys.press(KeyCode::ArrowRight);
        assert!(read(&mut run, &mut keys, true, name).right, "the arrow, a direction while typing");
        let carousel: Vec<usize> = (0..9).filter(|_| read(&mut run, &mut keys, false, Screen::Missions).right).collect();
        assert_eq!(carousel, [0, 8], "the arrow held into SELECT MISSION");
    }

    /// The join page's quadrants are menus of their own, each on its pad: the devices step apart, each from
    /// its own press, and their repeats are in their own asks (`Frame::pressed`).
    #[test]
    fn the_join_pages_devices_step_apart() {
        let mut run = Run::default();
        let teams = Teams::default();
        let (mut one, mut two) = (vec![], vec![]);
        for f in 0..30 {
            let mut holds = vec![(Device::Hook(1), "right", f == 0)];
            if f >= 3 {
                holds.push((Device::Hook(2), "left", f == 3));
            }
            for (device, asked) in run.join(frame(&holds), &teams, false) {
                match device {
                    Device::Hook(1) if asked.right && !asked.left => one.push(f),
                    Device::Hook(2) if asked.left && !asked.right => two.push(f),
                    other => panic!("frame {f}: {other:?} asked {asked:?}"),
                }
            }
        }
        assert_eq!((one, two), (vec![0, 8, 15, 21, 27], vec![3, 11, 18, 24]));
    }

    /// A device's quadrant going on to another page (each a menu, its timer at zero) starts the device's
    /// timer again, and the other device's runs on; the mouse's click is the keyboard's press, which takes
    /// the keyboard's repeat's frame alone.
    #[test]
    fn a_quadrants_page_starts_its_timer_again() {
        let mut run = Run::default();
        let mut teams = Teams::default();
        teams.seats[0] = Seat { device: Some(Device::Hook(1)), page: JoinPage::Profile, ..Seat::ASLEEP };
        teams.seats[1] = Seat { device: Some(Device::Keys), page: JoinPage::Profile, ..Seat::ASLEEP };
        let (mut one, mut keys) = (vec![], vec![]);
        for f in 0..20 {
            if f == 10 {
                teams.seats[0].page = JoinPage::Team;
            }
            let holds = [(Device::Hook(1), "right", f == 0), (Device::Keys, "left", f == 0)];
            for (device, asked) in run.join(frame(&holds), &teams, f == 8) {
                match device {
                    Device::Hook(1) if asked.right => one.push(f),
                    Device::Keys if asked.left => keys.push(f),
                    _ => {}
                }
            }
        }
        assert_eq!(one, [0, 8, 10, 18], "its page changed at frame 10");
        assert_eq!(keys, [0, 15], "the click on frame 8 took its repeat's frame");
    }

    /// A press passes as it is while another direction is held (Reloaded's own: the game's one timer would
    /// take the two as a diagonal), and two ways held at once step neither (`step_timer`).
    #[test]
    fn a_press_passes_while_another_is_held() {
        let mut run = Run::default();
        for f in 0..10 {
            run.take(Screen::Setup, frame(&[(Device::Keys, "down", f == 0)]));
        }
        let asked = run.take(Screen::Setup, frame(&[(Device::Keys, "down", false), (Device::Keys, "right", true)]));
        assert!(asked.right && !asked.down && !asked.repeat, "{asked:?}");
        for _ in 0..30 {
            let asked = run.take(Screen::Setup, frame(&[(Device::Keys, "down", false), (Device::Keys, "right", false)]));
            assert_eq!(asked, Asked::default());
        }
    }

    /// A press on a repeat's frame goes alone (A here, which the screens take after a direction; Reloaded's
    /// own), and the ramp keeps its time: the step after comes when the next wait is up.
    #[test]
    fn a_press_takes_a_repeats_frame() {
        let mut run = Run::default();
        let got: Vec<(usize, bool, bool)> = (0..20).filter_map(|f| {
            let mut fr = frame(&[(Device::Keys, "right", f == 0)]);
            fr.of(Device::Keys).0.select = f == 8;
            let asked = run.take(Screen::Setup, fr);
            (asked.right || asked.select).then_some((f, asked.right, asked.select))
        }).collect();
        assert_eq!(got, [(0, true, false), (8, false, true), (15, true, false)]);
    }
}
