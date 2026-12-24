//! Vehicles (#985, under the vehicles epic #552): what the interiors of Reloaded's vehicles have in common, whichever vehicle they are in:
//! the hummer's cab (play_vehicle_cab.rs, #984) so far.
//!
//! **The props on their way** (`Reader`). An interior is furnished with the game's own props out of other levels' archives
//! (`bf_viewer::bf::props`). play.rs `load_map` starts reading them on a thread as soon as it finds the vehicle among the level's objects
//! (`borrow`) and waits for them at its end (`wait`), so an interior is there from the map's first frame; a vehicle put down later on a map
//! without one starts it then, and gets its interior when they're read. Each interior's are read once a session, and a map without its
//! vehicle reads none. What more than one interior wants is unpacked once for them all (`props::Props::read`).
//!
//! **What can't be read** is said in the log and left out; an interior that can't be made at all is said too (`refuse`), once, and its
//! vehicles stay as the game has them.
//!
//! **Hook.** BF_CAB_LOG=1 (`log`): what each interior was read from, how long that took and how much of it was waited for, and what each
//! interior's own module says.

use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Instant;

use bf_viewer::bf::props::{Props, Want};

use super::*;

/// Whether BF_CAB_LOG is set.
pub(super) fn log() -> bool {
    std::env::var("BF_CAB_LOG").is_ok()
}

/// One interior's props on their way from the player's files. Each interior has its own in a static, since a level is loaded on a thread of
/// its own with no world at hand (play.rs `load_map`).
pub(super) struct Reader {
    /// what its lines in the log begin with ("cab")
    tag: &'static str,
    /// whose interior it is, in a warning ("the hummer's cab")
    whose: &'static str,
    wants: &'static [Want],
    reading: Mutex<Reading>,
}

/// Where the reading of an interior's props is.
enum Reading {
    /// no vehicle has wanted them yet this session
    Unasked,
    /// being read, since when
    Thread(JoinHandle<Props>, Instant),
    /// read, not yet made into an interior
    Read(Box<Props>),
    /// made into one (`take`), or the reader failed: nothing more to read
    Done,
}

impl Reader {
    /// The reader of an interior, for its module's static (the fields' own words).
    pub(super) const fn new(tag: &'static str, whose: &'static str, wants: &'static [Want]) -> Reader {
        Reader { tag, whose, wants, reading: Mutex::new(Reading::Unasked) }
    }

    /// Start reading on a thread, `game` giving the data's schemas and common's textures. Nothing once it has started: they're read once a
    /// session.
    pub(super) fn borrow(&self, game: &Game) {
        let Ok(mut reading) = self.reading.lock() else { return };
        if !matches!(*reading, Reading::Unasked) {
            return;
        }
        let (base, dir, wants) = (game.scenery_base(), data_dir(), self.wants);
        *reading = Reading::Thread(std::thread::spawn(move || Props::read(&base, &dir, wants)), Instant::now());
    }

    /// Wait for the reading `borrow` started, if one is on. BF_CAB_LOG says how long the wait was: at the end of `load_map`, all the time
    /// the interior adds to a level's load.
    pub(super) fn wait(&self) {
        self.read(true);
    }

    /// Take the thread's result as it comes in, waiting for it if asked; whether the reading is over. What couldn't be read is warned of,
    /// once.
    fn read(&self, wait: bool) -> bool {
        let Ok(mut reading) = self.reading.lock() else { return true };
        if !matches!(&*reading, Reading::Thread(t, _) if wait || t.is_finished()) {
            return !matches!(*reading, Reading::Unasked | Reading::Thread(..));
        }
        let Reading::Thread(thread, began) = std::mem::replace(&mut *reading, Reading::Done) else { return true };
        let waited = Instant::now();
        match thread.join() {
            Ok(props) => {
                for (thing, why) in &props.missing {
                    warn!("{} goes without {thing}: {why}", self.whose);
                }
                if log() {
                    println!("{}: read {}, {:.0} ms in all, {:.0} ms of them waited for", self.tag, props.summary(), began.elapsed().as_secs_f32() * 1e3,
                             waited.elapsed().as_secs_f32() * 1e3);
                }
                *reading = Reading::Read(Box::new(props));
            }
            Err(_) => self.refuse("its reader panicked"),
        }
        true
    }

    /// The props, to make the interior of, once: their reading started if nothing has yet (`borrow`), None while it's on (a run that must
    /// repeat waits for it, `determinism::on`), and None ever after.
    pub(super) fn take(&self, game: &Game) -> Option<Props> {
        self.borrow(game);
        if !self.read(determinism::on()) {
            return None;
        }
        match std::mem::replace(&mut *self.reading.lock().ok()?, Reading::Done) {
            Reading::Read(props) => Some(*props),
            _ => None,
        }
    }

    /// Say that the interior can't be made, and `why`. (`take` gives its props once, so this is said once a session.)
    pub(super) fn refuse(&self, why: &str) {
        warn!("{} can't be made, it stays as the game has it: {why}", self.whose);
    }
}
