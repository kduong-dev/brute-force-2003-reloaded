//! A held direction on the front end's screens (#882; viewer/docs/menu.md § A held direction): it steps
//! in its press's own frame, then after 0.25 s, each wait 0.025 s shorter, down to 0.05 s for good, on the
//! game's menu repeat timer (FUN_000ffeb0, stepped by 0x100510 / FUN_000fff00), the one OPTIONS has
//! (play_settings_menu.rs `step_timer`). Every page of the game's front end is a menu of one class (vtable
//! 0x39e3d8, built by FUN_000ff7b0, whose update 0x100510 is in no other vtable), so the rules pages'
//! spinners, SELECT MISSION's carousel, the lists and the join page's quadrants (a menu each, on its own
//! pad: FUN_000efa30) repeat on it. A menu is built with its timer at zero (FUN_000ff7b0 zeroes +0x84 and
//! +0x88), so another screen starts it again: a direction held into a screen steps there at once.
//!
//! What a step does is the screen's own, as for a press (its sound, its wrap), except that a list stops at
//! its end in silence on a repeat (`Asked::repeat`), where a press there gives the error sound. A press or a
//! click on a repeat's frame takes it alone, the repeat dropped: most screens take a direction before A or B,
//! which the fast repeats would so swallow (the game's menu gives A to the selected item before it moves,
//! 0x100510; only a spinner's Left / Right goes before it there). OPTIONS and
//! PROFILE OPTIONS aren't here: they step a timer of their own (play_settings_menu.rs `input`). The DEMOS
//! launcher (demos.xbe, not one of these menus) takes the same ramp, Reloaded's own; its list still drops
//! presses while one of its animations runs.
//!
//! A child of play_menu.rs, whose `input` calls `Repeats::add` every frame the menu is up, after the
//! presses and the mouse (no system of its own). No test hook of its own: BF_MENU_PRESS holds a direction
//! (`right@2.0:1.5`).

use std::collections::HashMap;

use super::campaign;
use super::devices::{Device, Frame};
use super::options::{step_timer, Dir, StepTimer};
use super::{Asked, Held, Screen};

/// The front end's repeat timers, kept from frame to frame (play_menu.rs `input`'s `Local`): the screen's,
/// which takes every device's directions together as the screen's one menu does, and one a device for the
/// join page, whose quadrants are menus of their own.
#[derive(Default)]
pub(super) struct Repeats {
    /// the screen they run for: another starts them all again (a new menu's timer is zero)
    screen: Option<Screen>,
    /// the screen's timer
    menu: StepTimer,
    /// the join page's, one for each device that has asked or held there
    quadrants: HashMap<Device, StepTimer>,
}

impl Repeats {
    /// The repeats of the directions `held` on `screen`, added to `asked`, the screen's asks (every device's,
    /// and the mouse's, together), `dt` the frame's time. On the join page each device's asks in `frame` get
    /// their own repeats instead, which `Frame::pressed` reads afterwards. OPTIONS and PROFILE OPTIONS have a
    /// timer of their own, so nothing is added there.
    pub(super) fn add(&mut self, screen: Screen, frame: &mut Frame, asked: &mut Asked, held: Held, dt: f32) {
        if self.screen != Some(screen) {
            *self = Repeats { screen: Some(screen), ..Repeats::default() };
        }
        match screen {
            Screen::Members => {
                for (device, asked, held) in frame.each() {
                    step(self.quadrants.entry(device).or_default(), asked, held, dt);
                }
            }
            Screen::Options | Screen::Campaign(campaign::Step::ProfileOptions) => {}
            _ => step(&mut self.menu, asked, held, dt),
        }
    }
}

/// One menu's frame: a direction pressed is passed as it is and starts the ramp again (the press's own frame
/// is its first step: `StepTimer::pressed`); with none pressed, those held down step on the ramp
/// (`step_timer`, which gives nothing while nothing is held or two ways are at once) and are marked as a
/// repeat (`Asked::repeat`), unless the frame asks something else, which then goes alone (the ramp keeps its
/// time).
fn step(timer: &mut StepTimer, asked: &mut Asked, held: Held, dt: f32) {
    if asked.up || asked.down || asked.left || asked.right {
        *timer = StepTimer::pressed();
        return;
    }
    let x = held.right as i32 - held.left as i32;
    let y = held.down as i32 - held.up as i32;
    let Some(dir) = step_timer(timer, x, y, dt) else { return };
    if !asked.is_empty() {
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

    /// A frame taken as `input` takes it on a screen but the join page: the devices merged, the repeats added.
    fn take(repeats: &mut Repeats, screen: Screen, mut frame: Frame) -> Asked {
        let (mut asked, held) = frame.merged();
        repeats.add(screen, &mut frame, &mut asked, held, DT);
        asked
    }

    /// The frames (of `n`) on which `screen` steps right, each with whether it's a repeat: device 1 presses
    /// Right on frame 0 and holds it on.
    fn steps(repeats: &mut Repeats, screen: Screen, n: usize) -> Vec<(usize, bool)> {
        (0..n).filter_map(|f| {
            let asked = take(repeats, screen, frame(&[(Device::Hook(1), "right", f == 0)]));
            asked.right.then_some((f, asked.repeat))
        }).collect()
    }

    /// A held direction on a front-end screen steps as OPTIONS' does (#882): the press's frame, then 8, 7,
    /// 6, 6, 5, 4, 3, 3 frames and 2 for good at 30 a second (0.25 s down to 0.05), the repeats marked; let
    /// go, the next press steps at once and starts the ramp again.
    #[test]
    fn a_held_direction_steps_on_the_menus_ramp() {
        let mut repeats = Repeats::default();
        let got = steps(&mut repeats, Screen::Setup, 80);
        assert_eq!(got[0], (0, false), "the press's own frame");
        assert!(got[1..].iter().all(|s| s.1), "then repeats");
        let gaps: Vec<usize> = got.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert_eq!(gaps[..11], [8, 7, 6, 6, 5, 4, 3, 3, 2, 2, 2], "{got:?}");
        assert_eq!(take(&mut repeats, Screen::Setup, Frame::default()), Asked::default(), "let go");
        let again = steps(&mut repeats, Screen::Setup, 9);
        assert_eq!(again, [(0, false), (8, true)]);
    }

    /// Another screen's timer is zero (a menu is built with it, FUN_000ff7b0): a direction held into it
    /// steps there at once, a repeat, then waits the full 0.25 s. OPTIONS and PROFILE OPTIONS step their own,
    /// so nothing is added on them.
    #[test]
    fn a_screen_starts_the_timer_again() {
        let mut repeats = Repeats::default();
        steps(&mut repeats, Screen::Setup, 40);
        let held = |repeats: &mut Repeats, screen, n: usize| -> Vec<usize> {
            (0..n).filter(|_| take(repeats, screen, frame(&[(Device::Hook(1), "right", false)])).right).collect()
        };
        assert_eq!(held(&mut repeats, Screen::Missions, 9), [0, 8]);
        assert_eq!(held(&mut repeats, Screen::Options, 40), Vec::<usize>::new());
        assert_eq!(held(&mut repeats, Screen::Campaign(campaign::Step::ProfileOptions), 40), Vec::<usize>::new());
    }

    /// The join page's quadrants are menus of their own, each on its pad: the devices step apart, each from
    /// its own press, and their repeats are in their own asks (`Frame::pressed`).
    #[test]
    fn the_join_pages_devices_step_apart() {
        let mut repeats = Repeats::default();
        let (mut one, mut two) = (vec![], vec![]);
        for f in 0..30 {
            let mut holds = vec![(Device::Hook(1), "right", f == 0)];
            if f >= 3 {
                holds.push((Device::Hook(2), "left", f == 3));
            }
            let mut fr = frame(&holds);
            let (mut asked, held) = fr.merged();
            repeats.add(Screen::Members, &mut fr, &mut asked, held, DT);
            for (device, asked) in fr.pressed() {
                match device {
                    Device::Hook(1) if asked.right && !asked.left => one.push(f),
                    Device::Hook(2) if asked.left && !asked.right => two.push(f),
                    other => panic!("frame {f}: {other:?} asked {asked:?}"),
                }
            }
        }
        assert_eq!((one, two), (vec![0, 8, 15, 21, 27], vec![3, 11, 18, 24]));
    }

    /// A press passes as it is while another direction is held, and two ways held at once step neither (the
    /// menu's one timer for all four: `step_timer`).
    #[test]
    fn a_press_passes_while_another_is_held() {
        let mut repeats = Repeats::default();
        for f in 0..10 {
            take(&mut repeats, Screen::Setup, frame(&[(Device::Keys, "down", f == 0)]));
        }
        let asked = take(&mut repeats, Screen::Setup, frame(&[(Device::Keys, "down", false), (Device::Keys, "right", true)]));
        assert!(asked.right && !asked.down && !asked.repeat, "{asked:?}");
        for _ in 0..30 {
            let asked = take(&mut repeats, Screen::Setup, frame(&[(Device::Keys, "down", false), (Device::Keys, "right", false)]));
            assert_eq!(asked, Asked::default());
        }
    }

    /// A press on a repeat's frame goes alone (A here, which the screens take after a direction), and the
    /// ramp keeps its time: the step after comes when the next wait is up.
    #[test]
    fn a_press_takes_a_repeats_frame() {
        let mut repeats = Repeats::default();
        let got: Vec<(usize, bool, bool)> = (0..20).filter_map(|f| {
            let mut fr = frame(&[(Device::Keys, "right", f == 0)]);
            fr.of(Device::Keys).0.select = f == 8;
            let asked = take(&mut repeats, Screen::Setup, fr);
            (asked.right || asked.select).then_some((f, asked.right, asked.select))
        }).collect();
        assert_eq!(got, [(0, true, false), (8, false, true), (15, true, false)]);
    }
}
