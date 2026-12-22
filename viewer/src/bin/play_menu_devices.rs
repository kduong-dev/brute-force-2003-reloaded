//! The front end's input devices (#787; viewer/docs/menu.md § MULTIPLAYER, the join pages' Devices): the keyboard and
//! the mouse together (one player's), each pad, and BF_MENU_PRESS's own devices (a press with `p2:` ..
//! `p4:` before it is device 2 .. 4's, one without device 1's), each read on its own every frame. The
//! screens before the match's join page take every device's presses together, as they did before; the
//! join page (play_multiplayer_menu.rs) gives each device a quadrant of its own, as the game gives each
//! pad one (FUN_000efa30: the quadrant menus' input objects 0x11 .. 0x14 are pads 0 .. 3). A child of
//! play_menu.rs, which reads the devices (`read_from`) into a `Frame`.

use bevy::prelude::*;

use super::{Asked, Held};

/// A device of the front end. The game's are its four pads; Reloaded's are the keyboard and the mouse
/// (one device: a player on the keyboard points and clicks with the mouse), each pad Bevy sees (by its
/// entity, which stays the pad's when it is unplugged and plugged in again: bevy_input removes its
/// `Gamepad` and keeps the entity), and BF_MENU_PRESS's simulated devices 1 .. 4, which stand for
/// devices a run can't plug in (#787's test hook).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(super) enum Device {
    /// the keyboard and the mouse
    Keys,
    /// a pad
    Pad(Entity),
    /// BF_MENU_PRESS's device n (1 .. 4)
    Hook(u8),
}

impl Device {
    /// How a log line names it: "keyboard", "pad <entity>", "p<n>".
    pub(super) fn describe(self) -> String {
        match self {
            Device::Keys => "keyboard".to_string(),
            Device::Pad(e) => format!("pad {e}"),
            Device::Hook(n) => format!("p{n}"),
        }
    }
}

/// BF_MENU_PRESS's devices a press can name: `p1:` .. `p4:`, as many as the join page has quadrants
/// (the Xbox's four pad ports: quadrant n is pad n's, FUN_000efa30).
pub(super) const HOOK_DEVICES: u8 = 4;

/// The frame's presses, device by device (the keyboard first, then the pads, then the hook's devices):
/// what each asked this frame and the directions each holds down.
#[derive(Default)]
pub(super) struct Frame {
    asks: Vec<(Device, (Asked, Held))>,
}

impl Frame {
    /// The device's asks this frame, empty at its first.
    pub(super) fn of(&mut self, d: Device) -> &mut (Asked, Held) {
        let at = match self.asks.iter().position(|a| a.0 == d) {
            Some(at) => at,
            None => {
                self.asks.push((d, (Asked::default(), Held::default())));
                self.asks.len() - 1
            }
        };
        &mut self.asks[at].1
    }

    /// Every device's asks together, as the screens before the join page take them: a key asked on any
    /// device is asked, a direction held on any is held, the letters typed in the devices' order; the
    /// asks' device is the first device that asked something (`Asked::device`).
    pub(super) fn merged(&self) -> (Asked, Held) {
        let mut asked = Asked::default();
        let mut held = Held::default();
        for (d, (a, h)) in &self.asks {
            if !a.is_empty() && asked.device.is_none() {
                asked.device = Some(*d);
            }
            asked.add(a);
            held.up |= h.up;
            held.down |= h.down;
            held.left |= h.left;
            held.right |= h.right;
        }
        (asked, held)
    }

    /// Each device's asks and holds this frame (#882, play_menu_repeat.rs): its holds kept only where the menu
    /// has seen them pressed as directions (`Repeats::arm`), and on the join page its repeats added to its
    /// asks (`Repeats::add_join`, a timer a device).
    pub(super) fn each(&mut self) -> impl Iterator<Item = (Device, &mut Asked, &mut Held)> {
        self.asks.iter_mut().map(|(d, (a, h))| (*d, a, h))
    }

    /// The devices that asked something this frame, each with its asks (the join page takes them a
    /// device at a time).
    pub(super) fn pressed(&self) -> Vec<(Device, Asked)> {
        self.asks.iter().filter(|(_, (a, _))| !a.is_empty()).map(|(d, (a, _))| (*d, a.clone())).collect()
    }
}

impl Asked {
    /// Another device's asks added to these: each key asked on either, the wheel's turns summed, the
    /// letters typed after these (the device stays these asks'), a repeat if either's is.
    fn add(&mut self, o: &Asked) {
        self.up |= o.up;
        self.down |= o.down;
        self.left |= o.left;
        self.right |= o.right;
        self.wheel += o.wheel;
        self.select |= o.select;
        self.back |= o.back;
        self.start |= o.start;
        self.x |= o.x;
        self.tab_prev |= o.tab_prev;
        self.tab_next |= o.tab_next;
        self.y |= o.y;
        self.n |= o.n;
        self.delete |= o.delete;
        self.erase |= o.erase;
        self.done |= o.done;
        self.typed.push_str(&o.typed);
        self.repeat |= o.repeat;
    }
}

/// The devices there to join with, for which the join page lights its free quadrants (FUN_000f37d0
/// enables a free quadrant's items only for a pad that is plugged in): under BF_MENU_PRESS (`hook`, the
/// devices it presses with) the hook's own, so that its runs come out the same on any PC whatever is
/// plugged in; else the keyboard and mouse and each pad plugged in.
pub(super) fn present(hook: Option<&[u8]>, pads: &[Entity]) -> Vec<Device> {
    match hook {
        Some(devices) => devices.iter().map(|&n| Device::Hook(n)).collect(),
        None => std::iter::once(Device::Keys).chain(pads.iter().map(|&e| Device::Pad(e))).collect(),
    }
}

/// The device the menus came through when the join page opens without a press (BF_MENU_SCREEN's jump,
/// BF_MENU_GO's walk): BF_MENU_PRESS's device 1 under the hook, else the keyboard and mouse.
pub(super) fn menus_device(hooked: bool) -> Device {
    if hooked { Device::Hook(1) } else { Device::Keys }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each device's asks are its own; together they are what the screens before the join page took
    /// before #787 (any device's key, the typed letters in order), with the first device that asked.
    #[test]
    fn a_frames_devices_ask_apart_and_together() {
        let mut frame = Frame::default();
        frame.of(Device::Keys).0.typed = "ab".into();
        frame.of(Device::Hook(2)).0.select = true;
        frame.of(Device::Hook(2)).1.left = true;
        frame.of(Device::Hook(3));
        frame.of(Device::Hook(1)).0 = Asked { back: true, typed: "c".into(), ..default() };
        let (asked, held) = frame.merged();
        assert!(asked.select && asked.back && held.left && !held.right);
        assert_eq!((asked.typed.as_str(), asked.device), ("abc", Some(Device::Keys)));
        let pressed: Vec<Device> = frame.pressed().into_iter().map(|p| p.0).collect();
        assert_eq!(pressed, [Device::Keys, Device::Hook(2), Device::Hook(1)], "device 3 asked nothing");
        assert_eq!(Frame::default().merged().0, Asked::default());
    }

    /// The devices to join with: the hook's alone under BF_MENU_PRESS, else the keyboard and the pads.
    #[test]
    fn the_devices_there() {
        let pad = Entity::from_raw(7);
        assert_eq!(present(Some(&[1, 3]), &[pad]), [Device::Hook(1), Device::Hook(3)]);
        assert_eq!(present(None, &[pad]), [Device::Keys, Device::Pad(pad)]);
        assert_eq!((menus_device(true), menus_device(false)), (Device::Hook(1), Device::Keys));
        assert_eq!((Device::Hook(2).describe(), Device::Keys.describe()), ("p2".to_string(), "keyboard".to_string()));
    }
}
