//! Doors and gates the map editor puts down that work (#725, its first part): one placed with the scenery tool
//! (play_testscenery.rs) opens and shuts in play as a level's own does (play.rs `doors`), on its level's own clips, for
//! whoever walks up to it or uses its switch. docs/editor.md ("Doors that work") and docs/maps/doors-and-gates.md have the
//! checks.
//!
//! **How a placed door opens** is its listing's word (`DoorSet`, on `Thing::Scenery`, saved with the map file's scenery
//! entry). The five ways are the product owner's (`Opens`):
//!  - **shut** and **open** (#1001): a piece that stands still, the scenery tool's alone. Nothing here runs for it.
//!  - **automatic**: anyone who walks up opens it, and it shuts behind the last one, as sdm_e34's doors do. A level's
//!    door has a `<plate-detector-trigger>` round its doorway whose ENTER_DETECTOR_FIRST plays the clip forward and
//!    whose EMPTIED_DETECTOR plays it back (todo/door-survey); here the plate is worked out from the door
//!    (`door_rig::DoorRig::plate`, the levels' sizes), and it's the same test of the same bodies
//!    (play_triggers.rs `inside`): in it for ENTER_TIME (0.1 s) opens, out of it for EXIT_TIME (0.2 s) shuts.
//!  - **by a switch**: the green one, for anyone, or the red one, for Hawk alone (play_door_switches.rs hangs them).
//!    The door then stays open a while (OPEN_FOR) and shuts by itself, the product owner's rule: the levels' gates
//!    opened by a panel stay open for good.
//!
//! **One half alone** (`DoorSet::half`): a door whose leaves stand in two halves (`DoorRig::halves`) can open one of
//! them, the other staying shut and blocking. It holds for a door that stays open too.
//!
//! **Open once** (`DoorSet::stays_open`, the product owner's): one that works can stay open once it has started to open, in each of the
//! three ways: it opens all the way, whoever leaves it, and neither its switch's time nor an empty plate shuts it. Its switches
//! are left as they are while any door is open, and can't be used. It stands shut again in edit mode, on a map
//! made anew (a restart) and in a squad deathmatch's next round (`round_reset`).
//!
//! **What moves** (`PlacedDoor`, on the door's root while it works; the scenery tool puts it there and takes it off as the
//! listing changes, `DoorSet::shape`): each leaf along its clip by one clock (`Works`), at the clip's own pace, which the
//! levels' anim-triggers play it at but for a few (todo/door-survey). The leaves stop blocking past OPEN_SHARE of
//! the clip, a level's door's rule (play.rs `DoorState::open`), and block again there as they come back; and unlike a
//! level's, a placed door's leaves block where they stand open too, once it's fully open and nobody stands in them, so
//! the dropship's ramp is walked on and the hut's doors stand in the way, as in a door that stays open (#1001;
//! `Arena::with_door` has a flag for each).
//!
//! **Nobody is caught in it**: a door doesn't start to shut while someone, or a vehicle, stands where its leaves shut
//! (`DoorRig::ways`), and one on its way opens again for them as long as its leaves don't block yet, so the collision
//! never comes back round a body. One whose doorway holds somebody as play starts starts open.
//!
//! **The dead don't hold it**: it shuts through a body that lies in its doorway, which then lies in the leaves, met by
//! none of them, until something throws it out of them or the door opens (`lie_through`, play_ragdoll.rs `Ragdoll::through`).
//! Nor does a hummer's wreck hold it once it has come to rest, which is the map's by then and doesn't move, or a chopper that
//! has burst, whose pieces fly off and leave nothing solid (`Vehicle::blocks`). **On the dropship's ramp**, which goes from
//! under what lies on it, a body and a loose gun or pickup fall as it lifts (`lie_through`, `let_fall`), and a hummer's wreck
//! keeps it down (`About::wrecks`), as nothing would make it fall.
//!
//! **Who opens an automatic door**: every living character, a bot or a squad member as the player (as the levels' plates take
//! "characters"), and the vehicle the player drives, by its hull; its driver's and riders' bodies, which are parked
//! beside it, don't. A vehicle nobody drives opens nothing, but no door shuts on it.
//!
//! **Its sounds** (NOISES) are the ones the levels' sound-triggers play with that door type's clips, heard from the doorway by
//! those triggers' distances, or, for a type no level plays one with, a like door's. The ones the map's libraries lack are
//! read from another level's (DONORS), on a thread as a placed hummer's are (play_placed_vehicles.rs).
//!
//! **In edit mode the doors stand shut and still**, whatever goes on in the world: what is placed, picked and measured against
//! is a door at rest.
//!
//! Where it runs: `PlacedDoorUpdate`, a schedule of its own right after the vehicles' (`VehicleUpdate`), so that it sees
//! the characters and the vehicles where the frame put them and the uses the frame made (play_usables.rs in `Update`,
//! play_special_use.rs in `SpecialUpdate`), and no other schedule gains a system or an ordering (#240).
//! Nothing is done, and nothing made, on a map without a door that works.
//!
//! **Between players over the network**: there's no network play yet (#612). A placed door is part of the one game that runs it.
//!
//! Test hooks: BF_EDITOR_EDIT's `door` and `leaf` (play_editor_select.rs) set a door; BF_DOOR_LOG=1 logs each placed
//! door as it starts to open or shut (and why), as it lets through or blocks, as it's fully open or shut and as it blocks
//! with its open leaves; as it shuts on a body, is clear of one it had shut on, and lets go of a body or a loose thing its
//! leaves held.

use std::collections::HashSet;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Mutex;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bf_viewer::arena::convex_meet;
use bf_viewer::bf::audio::SoundBank;
use bf_viewer::bf::pieces::Piece;
use bf_viewer::bf::triggers::Volume;
use bf_viewer::door_rig::{DoorRig, Side};

use super::door_switches;
use super::editor::{EditorMode, Placements};
use super::triggers::{Actor, ENTER_TIME, EXIT_TIME};
use super::usables::Usables;
use super::vehicles::{Hull, VehicleControl, VehicleUpdate};
use super::*;

/// How long a door opened by its switch stays open once it's fully open (s): by the green one, and by the red one, which
/// only Hawk can use. **Reloaded's own**, proposed in #725: the levels' gates opened by a panel stay open.
pub(super) const OPEN_FOR: [f32; 2] = [10.0, 30.0];
/// The share of a door's clip past which its leaves don't block: a level's door's rule (play.rs `DoorState::open`).
const OPEN_SHARE: f32 = 0.6;

/// A door's sound: its id, how far (m) it's heard in full, and from how far it isn't heard.
type Noise = (u32, f32, f32);
/// The sounds a placed door makes as it starts to open and as it starts to shut, by its archetype: what the levels'
/// sound-triggers play as an anim-trigger plays that door's clip forward (ANIM_START) and back (ANIM_BACK_START), with the
/// trigger's own distances; the doors' from sdm_e34 and sdm_e10, the big gate's from sdm_e34, the small one's from e01, the
/// iris' from m09_c, the Shrike gate's from m09_b, the shutter's from sdm_e10, the ramp's from e10 and the palisade gate's from
/// m05_d, whose trigger has none of its own (-1): the sound's in m05_d's library (its `falloff` and h_fd40e332).
/// **Reloaded's own**: the opening sound again for a gate the levels never shut (the big and small
/// gates, the Shrike gate, the palisade); the doors' closing sound for the ramp; and the sound of m01's tree hatch h_fda9208e and
/// of the hut's door h_0d8aa8f7. Those open without one in the levels (m01_a, m01_b, m05_b, m05_y): what goes off with their
/// clips there is speech, music and howls. They have the palisade gate's, the one wooden door among the game's sounds
/// ("wood_door_8"), by its own distances: its creak is loud for 1 s and knocks on softly for 2.4 more, and their clips take 1.47
/// and 0.8 s. The craft's gate h_f8f66fa8 and the dome h_0942805a have none in the levels, and none here.
/// Each is a sound effect by its `Type` (`no_door_speaks`): what a level starts along with a door's clip isn't always the door's.
const NOISES: [(u32, Noise, Noise); 12] = [
    (0xE7FB_17BB, (0x1EDC_357E, 7.0, 15.0), (0xF25B_1597, 7.0, 15.0)),
    (0xE445_003A, (0x1EDC_357E, 3.0, 7.0), (0xF25B_1597, 3.0, 7.0)),
    (0x09F4_2AD8, (0x1EDC_357E, 7.0, 15.0), (0xF25B_1597, 7.0, 15.0)),
    (0x0792_D16A, (0xE1B1_F167, 7.0, 15.0), (0xE1B1_F167, 7.0, 15.0)),
    (0xF3E9_087E, (0x1322_85BF, 5.0, 15.0), (0x1322_85BF, 5.0, 15.0)),
    (0xE509_629F, (0x12C4_F1EE, 10.0, 25.0), (0xEDA9_35F7, 10.0, 25.0)),
    (0x0FB9_CDEC, (0x1206_7378, 10.0, 50.0), (0x1206_7378, 10.0, 50.0)),
    (0x01EA_42AA, (0xF3BF_904B, 10.0, 25.0), (0xEDA9_35F7, 10.0, 25.0)),
    (0xF3E9_57E1, (0xFA7F_5D3F, 10.0, 25.0), (0xFA7F_5D3F, 10.0, 25.0)),
    (0x1E50_B5E0, (0x1EDC_357E, 10.0, 35.0), (0xF25B_1597, 7.0, 15.0)),
    (0xFDA9_208E, (0xFA7F_5D3F, 10.0, 25.0), (0xFA7F_5D3F, 10.0, 25.0)),
    (0x0D8A_A8F7, (0xFA7F_5D3F, 10.0, 25.0), (0xFA7F_5D3F, 10.0, 25.0)),
];
/// Whose libraries a sound is read from where the map's own lack it: a level that has each. Beside it the name its wave has in that
/// level's language bank (`ml-sounds/en/<level>-en.xwb`, by the file record's offset).
const DONORS: [(u32, &str); 10] = [
    (0x1EDC_357E, "sdm_e34"), // metal_door_1a
    (0xF25B_1597, "sdm_e34"), // metal_gate_05_close
    (0xE1B1_F167, "sdm_e34"), // metal_door_5
    (0x1322_85BF, "e16"), // obj_casp_door
    (0x12C4_F1EE, "m09_c"), // metal_gate_05
    (0xEDA9_35F7, "m09_c"), // metal_gate_01
    (0x1206_7378, "m09_c"), // eb_shrike_gate_03
    (0xF3BF_904B, "sdm_e10"), // metal_door_7
    (0xFA7F_5D3F, "m05_d"), // wood_door_8
    (door_switches::COVER_SOUND, "m08_b"), // terminal_08
];

/// How a placed door or gate opens (#725: the product owner's five settings). In the order `DOOR_KEY` goes through them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Opens {
    /// it stays shut: a new door's, as the levels' own start shut
    #[default]
    Shut,
    /// it stays open (#1001)
    Open,
    /// anyone who walks up opens it, and it shuts behind the last one
    Automatic,
    /// a green switch opens it, for anyone (play_door_switches.rs)
    Green,
    /// a red switch opens it, for Hawk alone, and for longer (`OPEN_FOR`)
    Red,
}

impl Opens {
    /// Every one, in the button's order.
    pub(super) const ALL: [Opens; 5] = [Opens::Shut, Opens::Open, Opens::Automatic, Opens::Green, Opens::Red];

    /// The next one, for the button and `DOOR_KEY`: the last goes on to the first.
    pub(super) fn next(self) -> Opens {
        Opens::ALL[(self as usize + 1) % Opens::ALL.len()]
    }

    /// Its word on the door's button and in BF_EDITOR_EDIT's `door`.
    pub(super) fn word(self) -> &'static str {
        ["shut", "open", "auto", "green", "red"][self as usize]
    }

    /// The one of a word (`word`; "automatic" and "closed" too).
    pub(super) fn read(word: &str) -> Option<Opens> {
        match word {
            "automatic" => Some(Opens::Automatic),
            "closed" => Some(Opens::Shut),
            _ => Opens::ALL.into_iter().find(|o| o.word() == word),
        }
    }

    /// What the status bar says of it: "The door ...".
    pub(super) fn says(self) -> &'static str {
        match self {
            Opens::Shut => "stays shut",
            Opens::Open => "stays open",
            Opens::Automatic => "opens when someone walks up",
            Opens::Green => "opens with its green switch",
            Opens::Red => "opens with its red switch (Hawk)",
        }
    }

    /// Whether a door opened so moves in play (`PlacedDoor`).
    pub(super) fn works(self) -> bool {
        !matches!(self, Opens::Shut | Opens::Open)
    }

    /// Whether it's opened with a switch (play_door_switches.rs).
    pub(super) fn manual(self) -> bool {
        matches!(self, Opens::Green | Opens::Red)
    }

    /// How long its switch keeps it open (s, OPEN_FOR); None for one without.
    fn stays(self) -> Option<f32> {
        match self {
            Opens::Green => Some(OPEN_FOR[0]),
            Opens::Red => Some(OPEN_FOR[1]),
            _ => None,
        }
    }
}

/// Where one of a door's switches hangs (#725).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum SwitchAt {
    /// beside the door, where the levels have theirs (`DoorRig::switch`), on the wall found there
    #[default]
    Beside,
    /// where the selection moved it, or the map file says: in the door's own frame, `at` with its height over the door's
    /// floor, turned `yaw` (rad)
    At { at: Vec3, yaw: f32 },
    /// nowhere: deleted
    Off,
}

/// All of a placed door's settings (#725), its listing's (`Thing::Scenery`). The default, every other piece's too, is a door that
/// stays shut.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct DoorSet {
    pub(super) how: Opens,
    /// #999 keeps the axe and damage together. Old maps default to a live blade.
    pub(super) blade_off: bool,
    /// the half of its leaves that opens, the other staying shut (`DoorRig::halves`); None: all of them
    pub(super) half: Option<Side>,
    /// its switches: the one before the door and the one behind it. A door opened with a switch puts both down by itself (the
    /// levels' gates have one on each side, and it shuts by itself); each can be moved, or deleted
    pub(super) switches: [SwitchAt; 2],
    /// whether one that works stays open once it has opened, instead of shutting by itself. It says nothing of a door that only
    /// stands shut or open, and is kept through those ways (`once`)
    pub(super) stays_open: bool,
}

/// What the scenery tool makes of a door for its settings (`DoorSet::shape`): the leaves' places and the kind of collision. It
/// makes the door's anew only when this changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    /// every leaf shut, for good
    Shut,
    /// open for good, by one half if one is named
    Open(Option<Side>),
    /// one that works (`PlacedDoor`)
    Works(Option<Side>),
}

/// A placed blade door (#999). Its root owns both the parts and damage volumes, so
/// despawning or remaking the placement removes or recreates both at once.
#[derive(Component)]
pub(super) struct Blade {
    pub(super) rig: std::sync::Arc<bf_viewer::bf::pieces::BladeRig>,
    pub(super) parts: Vec<Entity>,
    pub(super) phase: f32,
}

/// Check the current listing as well as the entity. Undo can reuse the placement number.
pub(super) fn blade_on(placements: &Placements, id: u32, root: Entity) -> bool {
    placements.get(id).is_some_and(|p| p.now == editor::Now::Here && p.entity == Some(root)
        && p.thing.door().is_some_and(|d| !d.blade_off))
}

/// Sample the source clip on the moving meshes only. Off holds the last pose. The ring
/// and hub plate keep their original collision at every angle, as on the campaign maps.
fn spin(time: Res<Time>, placements: Res<Placements>, mut axes: Query<(Entity, &editor::PlacedId, &mut Blade)>,
        mut parts: Query<&mut Transform, Without<Blade>>) {
    let dt = frame_dt(&time);
    if dt <= 0.0 || editor_freeze::on() { return }
    for (root, id, mut b) in &mut axes {
        if !blade_on(&placements, id.0, root) { continue }
        let next = b.phase + dt * b.rig.rate;
        let duration = b.rig.axe.duration;
        if next >= duration && std::env::var("BF_DOOR_LOG").is_ok() {
            println!("blade {}: turn at x{}, {} moving meshes", id.0, b.rig.rate, b.parts.len());
        }
        b.phase = next.rem_euclid(duration);
        let pose = b.rig.axe.pose(b.phase);
        for &e in &b.parts {
            if let Ok(mut t) = parts.get_mut(e) { *t = pose; }
        }
    }
}

impl DoorSet {
    /// What a door of `piece` is made as for these settings: shut for a piece that can't stand open, and a whole door for one
    /// that has no halves, whatever they say (a map file written by hand).
    pub(super) fn shape(&self, piece: &Piece) -> Shape {
        let half = self.half.filter(|_| piece.rig.as_ref().is_some_and(|r| r.halves()));
        match self.how {
            Opens::Shut => Shape::Shut,
            Opens::Open if piece.open.is_some() => Shape::Open(half),
            Opens::Automatic | Opens::Green | Opens::Red if piece.rig.is_some() => Shape::Works(half),
            _ => Shape::Shut,
        }
    }

    /// These settings with it opened as `how` says. A door given a switch that has none left (both were deleted) gets
    /// both back.
    pub(super) fn opened(self, how: Opens) -> DoorSet {
        let none = self.switches == [SwitchAt::Off; 2];
        DoorSet { how, switches: if how.manual() && none { default() } else { self.switches }, ..self }
    }

    /// These settings for a new door of `piece` (or any piece): the way of opening, the half and the staying open it can't have left
    /// out (`shape`).
    pub(super) fn fit(self, piece: &Piece) -> DoorSet {
        let how = if self.shape(piece) == Shape::Shut { Opens::Shut } else { self.how };
        DoorSet { how, blade_off: self.blade_off && piece.blade.is_some(), half: self.half.filter(|_| piece.rig.as_ref().is_some_and(|r| r.halves())), switches: default(),
                  stays_open: self.stays_open && piece.rig.is_some() }
    }

    /// Switch a blade door between a stopped safe ring and the source level's hazard.
    pub(super) fn toggle_blade(self) -> (DoorSet, &'static str) {
        let to = DoorSet { blade_off: !self.blade_off, ..self };
        (to, if to.blade_off { "blades off" } else { "blades on" })
    }

    /// Whether its button is lit: it doesn't stay shut.
    pub(super) fn shows(&self) -> bool {
        self.how != Opens::Shut
    }

    /// Whether it stays open once it has opened (true) or shuts again (`stays_open`); None for a door that doesn't work, which
    /// has nothing to shut again from.
    pub(super) fn once(&self) -> Option<bool> {
        self.how.works().then_some(self.stays_open)
    }

    /// What the status bar says of how it opens: "The door ...".
    pub(super) fn says(&self) -> String {
        format!("{}{}", self.how.says(), if self.once() == Some(true) { " and stays open" } else { "" })
    }

    /// These settings with it staying open once it has opened, or not, for the button and `Alt` with `DOOR_KEY` (None: the other
    /// way); or why that says nothing of this door, for the status bar (which has room for some 75 characters): "The door ...".
    pub(super) fn set_once(self, to: Option<bool>) -> Result<DoorSet, String> {
        match self.once() {
            Some(now) => Ok(DoorSet { stays_open: to.unwrap_or(!now), ..self }),
            None => Err(format!("{}: set how it opens first (C)", self.how.says())),
        }
    }

    /// What the status bar says of that: "The door ...".
    pub(super) fn once_says(&self) -> &'static str {
        if self.stays_open { "stays open once it has opened" } else { "shuts again by itself" }
    }

    /// What the status bar says of its halves: "The door ...".
    pub(super) fn half_says(&self) -> &'static str {
        match self.half {
            None => "opens both its halves",
            Some(Side::Left) => "opens only its left half",
            Some(Side::Right) => "opens only its right half",
        }
    }

    /// The next leaf setting, for the button and `Shift` with `DOOR_KEY`: both, the left alone, the right alone.
    pub(super) fn next_half(self) -> DoorSet {
        let half = match self.half {
            None => Some(Side::Left),
            Some(Side::Left) => Some(Side::Right),
            Some(Side::Right) => None,
        };
        DoorSet { half, ..self }
    }

    /// Its words after a listing's others, for the logs and the selection's name line: nothing for a door that stays shut.
    pub(super) fn words(&self) -> String {
        let how = match self.how {
            Opens::Shut => return String::new(),
            Opens::Open => ", open",
            Opens::Automatic => ", automatic",
            Opens::Green => ", green switch",
            Opens::Red => ", red switch",
        };
        let once = if self.once() == Some(true) { ", stays open" } else { "" };
        format!("{how}{once}{}", if self.half.is_some() { format!(", {} half", half_word(self.half)) } else { String::new() })
    }
}

/// A half's word on the leaf's button and in the hooks: "both", "left" or "right".
pub(super) fn half_word(half: Option<Side>) -> &'static str {
    match half {
        None => "both",
        Some(Side::Left) => "left",
        Some(Side::Right) => "right",
    }
}

/// The half of a word (`half_word`): Some(None) for both.
pub(super) fn read_half(word: &str) -> Option<Option<Side>> {
    [None, Some(Side::Left), Some(Side::Right)].into_iter().find(|&h| half_word(h) == word)
}

/// What a door that works sees in a frame (`work`): whether someone is on its plate (an automatic one's), whether
/// someone is where its leaves shut, and where they stand open, and whether its switch was used.
#[derive(Clone, Copy, Debug, Default)]
struct Sees {
    near: bool,
    in_way: bool,
    on_leaves: bool,
    used: bool,
}

/// Where a door that works is: its clock and its timers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Works {
    /// seconds into its clips: 0 shut, their length open
    t: f32,
    opening: bool,
    /// how long someone has been on its plate (s, from 0 in the first frame, as a detector's occupant's); None: nobody
    near: Option<f32>,
    /// how long nobody has been on its plate, and nobody in its way (s)
    away: f32,
    free: f32,
    /// how long its switch still keeps it open (s), counted from when it's fully open
    left: f32,
    /// whether its open leaves block
    solid: bool,
}

impl Works {
    /// One that stands open: a door somebody stands in as play starts.
    fn open(duration: f32) -> Works {
        Works { t: duration, opening: true, ..default() }
    }

    /// Whether its shut leaves let through (OPEN_SHARE of its clips, `duration` s long).
    fn lets_through(&self, duration: f32) -> bool {
        self.t > OPEN_SHARE * duration
    }

    /// What of the door blocks: its shut leaves, and its open ones where they stand open (its flags', `PlacedDoor::flags`).
    fn blocks(&self, duration: f32) -> [bool; 2] {
        [!self.lets_through(duration), self.solid]
    }

    /// Whether the next step, of `dt` s, can bring the open leaves to block: they don't yet, and the door can be fully open by its end.
    /// So `on_leaves` has to be known for it. A door that has only just started to shut is one: opened again in that step, it's fully
    /// open at once.
    fn may_block(&self, dt: f32, duration: f32) -> bool {
        !self.solid && self.t + dt >= duration
    }

    /// The door's next `dt` s, opened as `set` says, seeing `sees`: Some(true) as it starts to open, Some(false) as it starts to shut
    /// (see the module's notes).
    fn step(&mut self, set: &DoorSet, sees: Sees, dt: f32, duration: f32) -> Option<bool> {
        let was = self.opening;
        self.near = sees.near.then(|| self.near.map_or(0.0, |t| t + dt));
        self.away = if sees.near { 0.0 } else { self.away + dt };
        self.free = if sees.in_way { 0.0 } else { self.free + dt };
        match set.how.stays() {
            // (one that stays open: nothing shuts it from here on)
            _ if set.stays_open && self.opening => {}
            None if self.near.is_some_and(|t| t >= ENTER_TIME) => self.opening = true,
            None if self.away >= EXIT_TIME => self.opening = false,
            None => {}
            Some(stays) if sees.used => (self.opening, self.left) = (true, stays),
            Some(_) if self.opening && self.t >= duration => {
                self.left -= dt;
                if self.left <= 0.0 && self.free >= EXIT_TIME {
                    self.opening = false;
                }
            }
            Some(_) => {}
        }
        // (asked before the clock moves: the leaves are never let block with someone in them)
        if sees.in_way && self.lets_through(duration) {
            self.opening = true;
        }
        self.t = if self.opening { (self.t + dt).min(duration) } else { (self.t - dt).max(0.0) };
        self.solid = self.opening && self.t >= duration && (self.solid || !sees.on_leaves);
        (self.opening != was).then_some(self.opening)
    }
}

/// A placed door that works, on its root (the scenery tool makes it, play_testscenery.rs): its listing's number, its rig
/// and archetype, the half that works, its drawn parts that move, each with its leaf's place in the rig, and its two
/// flags in the arena (`Arena::with_door`).
#[derive(Component)]
pub(super) struct PlacedDoor {
    pub(super) id: u32,
    pub(super) rig: Arc<DoorRig>,
    pub(super) arch: u32,
    half: Option<Side>,
    leaves: Vec<(Entity, usize)>,
    flags: [usize; 2],
    works: Works,
    /// whether it worked last frame: in play, not in edit mode, nor, for one that stays open, before a new round (`round_reset`)
    on: bool,
    /// its switch was used this frame (play_door_switches.rs `uses`)
    pub(super) used: bool,
}

impl PlacedDoor {
    /// The door of listing `id` built from `piece`, working by `half`; `parts` its drawn parts by name.
    pub(super) fn new(id: u32, piece: &Piece, half: Option<Side>, parts: impl Iterator<Item = (Entity, u32)>, flags: [usize; 2]) -> Option<PlacedDoor> {
        let rig = piece.rig.clone()?;
        let works = |name: u32| rig.working(half).any(|l| l.name == name);
        let leaves = parts.filter(|p| works(p.1)).filter_map(|(e, name)| Some((e, rig.leaves.iter().position(|l| l.name == name)?))).collect();
        Some(PlacedDoor { id, arch: piece.archetype, half, leaves, flags, works: Works::default(), on: false, used: false, rig })
    }

    /// Whether it stands shut and still: when its switches can be used.
    pub(super) fn at_rest(&self) -> bool {
        self.works.t == 0.0 && !self.works.opening
    }
}

/// The schedule of the placed doors that work, right after the vehicles' (see the module's notes).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlacedDoorUpdate;

/// The schedule, put after the vehicles' (whose plugin is added before this one: play.rs), and its systems: the uses of the
/// switches, the doors, then the switches as the doors leave them.
pub fn plugin(app: &mut App) {
    app.init_schedule(PlacedDoorUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(VehicleUpdate, PlacedDoorUpdate);
    app.add_systems(PlacedDoorUpdate, spin.run_if(in_state(AppState::Playing)));
    app.add_systems(PlacedDoorUpdate, (ready, door_switches::uses, work, door_switches::hang, door_switches::show, sounds).chain()
        .run_if(in_state(AppState::Playing)));
}

/// The placed doors that stay open at a squad deathmatch's next round (play_match.rs `restart_world`): each starts it as it does when play
/// starts (`work`), shut, without a sound, but for one with somebody in its doorway. **Reloaded's own** (the product owner's), as nobody
/// could shut it any more. The ones that shut again stay as the round left them, as the level's own doors do in the game.
pub(super) fn round_reset(world: &mut World) {
    let Some(placements) = world.get_resource::<Placements>() else { return };
    let once: HashSet<u32> = placements.list.iter().filter(|p| p.thing.door().is_some_and(|d| d.once() == Some(true))).map(|p| p.id).collect();
    for mut door in world.query::<&mut PlacedDoor>().iter_mut(world) {
        door.on &= !once.contains(&door.id);
    }
}

/// The map's book of the doors that work: the sounds asked of other levels' libraries (`sounds`) and the switches' models
/// (play_door_switches.rs). A component of an entity of its own that goes with the map, as `placed_vehicles`' is.
#[derive(Component, Default)]
pub(super) struct Book {
    asked: HashSet<u32>,
    reading: Vec<Mutex<Receiver<Borrowed>>>,
    pub(super) models: door_switches::Models,
    /// whose turn it is among the switches to look for its wall again (`door_switches::hang`)
    pub(super) turn: usize,
}

/// What a thread of `sounds` sends back: its bank and what it read from where.
struct Borrowed {
    bank: SoundBank,
    found: Vec<(u32, String)>,
}

/// Makes what the first door that works needs on a map: the map's book and, on the flat floor, which has no list of usables
/// (play.rs `setup`), an empty one for the switches.
fn ready(mut commands: Commands, doors: Query<(), With<PlacedDoor>>, books: Query<(), With<Book>>, usables: Option<Res<Usables>>) {
    if doors.is_empty() {
        return;
    }
    if books.is_empty() {
        commands.spawn((Book::default(), Name::new("placed doors")));
    }
    if usables.is_none() {
        commands.insert_resource(Usables::empty());
    }
}

/// How near a leaf (m, round the box of its collision) a body or a loose thing that rests against it lies. **Reloaded's own**:
/// twice the margin a ragdoll's contacts have (play_ragdoll.rs CONTACT_MARGIN).
const RESTS: f32 = 0.1;

/// Whether `u` is somebody the doors look out for: on foot, and alive or dead only since this frame. Its body falls in the next
/// (play.rs `update_player` builds its ragdoll), and until then leaves that came on round it would throw it about, as only a
/// ragdoll can lie through them (`lie_through`).
fn stands(u: &Player) -> bool {
    let falls_next = u.dead && u.ragdoll.is_none() && !u.vaporised && !u.last_world.is_empty() && !u.absent;
    (triggers::in_the_world(u) || falls_next) && !vehicle_riders::aboard(u)
}

/// Who and what is about in a frame, for the doors: the characters on foot, and the vehicles' hulls (their corners in the world),
/// each with whether the player drives it.
struct About {
    bodies: Vec<Actor>,
    hulls: Vec<([Vec3; 8], bool)>,
    /// the box each hummer's wreck that has come to rest lies in, its corners in the world (`Wrecks::boxes`)
    wrecks: Vec<[Vec3; 8]>,
}

impl About {
    /// Whether a character is in the box `b` of the frame `at`, or a vehicle; `driven`: only the one the player drives.
    fn any_in(&self, at: &Mat4, b: (Vec3, Vec3), driven: bool) -> bool {
        let middle = *at * Mat4::from_translation((b.0 + b.1) * 0.5);
        let inv = middle.inverse();
        self.bodies.iter().any(|a| triggers::inside(Volume::Plate((b.1 - b.0) * 0.5), &middle, &inv, a)) || {
            let corners = Hull { lo: b.0, hi: b.1 }.corners_at(at);
            self.hulls.iter().any(|(hull, mine)| (*mine || !driven) && convex_meet(hull, &corners))
        }
    }

    /// Whether a hummer's wreck lies in the box `b` of the frame `at`, all of it or a part.
    fn wreck_in(&self, at: &Mat4, b: (Vec3, Vec3)) -> bool {
        let corners = Hull { lo: b.0, hi: b.1 }.corners_at(at);
        self.wrecks.iter().any(|w| convex_meet(w, &corners))
    }
}

/// Whether the world's point `p` is in the box `b` of the frame `at`, or within `near` m of it along its axes.
fn in_box(at: &Mat4, b: (Vec3, Vec3), p: Vec3, near: f32) -> bool {
    let p = at.inverse().transform_point3(p);
    p.cmpge(b.0 - near).all() && p.cmple(b.1 + near).all()
}

/// Each placed door that works, each frame (see the module's notes): what it sees, its clock, its leaves where that puts
/// them, what of it blocks, and its sounds. At rest in edit mode.
#[allow(clippy::too_many_arguments)]
fn work(time: Res<Time>, mode: Res<State<EditorMode>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, placements: Res<Placements>,
        control: Res<VehicleControl>, usables: Option<Res<Usables>>, wrecks: Query<&vehicle_wreck::Wrecks>, cutscenes: Res<script::Cutscenes>,
        mut doors: Query<(&mut PlacedDoor, &Transform)>, mut parts: Query<&mut Transform, (Without<PlacedDoor>, Without<pickups::Body>)>,
        mut loose: Query<(&mut pickups::Body, &Transform), Without<PlacedDoor>>) {
    if doors.is_empty() {
        return;
    }
    let dt = frame_dt(&time);
    let playing = *mode.get() == EditorMode::Play;
    let log = std::env::var("BF_DOOR_LOG").is_ok();
    let arena = world::arena();
    let ride = control.riding().or(control.piloted()).map(|v| v.name);
    let about = About {
        bodies: std::iter::once(&*player).chain(squad.0.iter()).filter(|u| stands(u)).map(|u| triggers::actor(u, false, &game.0)).collect(),
        hulls: usables.iter().flat_map(|u| u.crafts()).filter(|v| v.blocks()).map(|v| {
            (v.hull.corners_at(&v.place()), ride == Some(v.name))
        }).collect(),
        wrecks: wrecks.iter().flat_map(|w| w.boxes()).collect(),
    };
    // (where the sounds are heard from: play.rs `play_sounds`')
    let ears = cutscenes.camera_at().or_else(turret_control::listener).or_else(vehicles::listener)
        .unwrap_or(player.position + Vec3::Y * (GROUND + player.height.max(0.0)));
    let now = player.sim_time;
    for (mut door, place) in &mut doors {
        let door = &mut *door;
        let listed = placements.get(door.id);
        let set = listed.and_then(|p| p.thing.door()).unwrap_or_default();
        let how = set.how;
        let stands = listed.map_or(0.0, |p| p.stands());
        let duration = door.rig.duration(door.half);
        let was = door.works;
        let mut turned = None;
        let used = std::mem::take(&mut door.used);
        let mut in_way = false;
        if playing && how.works() {
            let at = place.compute_matrix();
            in_way = door.rig.ways(door.half, stands).any(|b| about.any_in(&at, b, false) || door.rig.flat && about.wreck_in(&at, b));
            if !door.on {
                door.works = if in_way { Works::open(duration) } else { Works::default() };
            }
            let near = how == Opens::Automatic && about.any_in(&at, door.rig.plate(stands), true);
            // (asked only as it's about to matter)
            let on_leaves = door.works.may_block(dt, duration)
                && door.rig.open_leaves(door.half).any(|(leaf, b)| about.any_in(&(at * leaf.compute_matrix()), b, false));
            turned = door.works.step(&set, Sees { near, in_way, on_leaves, used }, dt, duration);
            door.on = true;
        } else {
            (door.works, door.on) = (Works::default(), false);
        }
        let works = door.works;
        if works.t != was.t {
            for &(e, leaf) in &door.leaves {
                if let Ok(mut tr) = parts.get_mut(e) {
                    *tr = door.rig.leaves[leaf].pose(works.t);
                }
            }
        }
        if let Some(a) = &arena {
            a.set_door_open(door.flags[0], works.lets_through(duration));
            a.set_door_open(door.flags[1], !works.solid);
        }
        let (blocked, blocks) = (was.blocks(duration), works.blocks(duration));
        lie_through(door, &place.compute_matrix(), blocked, blocks, &mut player, &mut squad, log);
        if blocked[0] && !blocks[0] || blocked[1] && !blocks[1] {
            let_fall(door, &place.compute_matrix(), blocked, blocks, &mut loose, now, log);
        }
        if let Some(opens) = turned {
            let (lo, hi) = door.rig.doorway(door.half, stands);
            let from = place.transform_point((lo + hi) * 0.5);
            let noise = NOISES.iter().find(|n| n.0 == door.arch).map(|&(_, open, shut)| if opens { open } else { shut });
            if let Some((id, full, silent)) = noise.filter(|n| game.0.sounds.has(n.0)) {
                let volume = game.0.sounds.params(id).map_or(1.0, |p| p.volume) * triggers::sounds::distance_gain(ears.distance(from), full, silent);
                if volume > 0.0 {
                    player.sound_queue.push((id, volume));
                }
            }
            if log {
                let why = match (opens, used) {
                    (true, true) => "its switch was used",
                    (true, false) if how == Opens::Automatic && !(in_way && was.t > 0.0) => "someone has walked up to it",
                    (true, false) => "someone is in its way",
                    (false, _) if how == Opens::Automatic => "nobody is left at it",
                    (false, _) => "its time is up and its way is clear",
                };
                println!("t {now:.2}: placed door {} h_{:08x} starts to {} at {:.2} of {duration:.2} s: {why}", door.id, door.arch,
                         if opens { "open" } else { "shut" }, was.t);
            }
        }
        if log {
            let says = |what: &str| println!("t {now:.2}: placed door {} h_{:08x} {what}", door.id, door.arch);
            if works.lets_through(duration) != was.lets_through(duration) {
                says(if works.lets_through(duration) { "lets through" } else { "blocks" });
            }
            if works.t != was.t && works.t >= duration {
                says("is open");
            }
            if works.solid && !was.solid {
                says("blocks with its open leaves");
            }
            if works.t != was.t && works.t == 0.0 {
                says("is shut");
            }
        }
    }
}

/// The bodies round door `door`, which stands at `at`, as its shut leaves and its open ones blocked before this frame's step (`was`)
/// and do now (`blocks`): one that leaves come on round lies through them from then on (`Ragdoll::through`), till it's out of them or they
/// don't block any more, and one that lies against leaves that go is awake, to fall if they held it. By the box round each leaf's
/// collision, as the living are looked for (`About::any_in`). A rider thrown out of a hummer who lies limp is a body too
/// (`vehicle_seated::limp`).
fn lie_through(door: &PlacedDoor, at: &Mat4, was: [bool; 2], blocks: [bool; 2], player: &mut Player, squad: &mut Squad, log: bool) {
    let now = player.sim_time;
    for u in std::iter::once(player).chain(squad.0.iter_mut()) {
        let Some(body) = (if u.dead { u.ragdoll.as_mut() } else { vehicle_seated::limp(u) }) else { continue };
        for (k, flag) in door.flags.into_iter().enumerate() {
            let lay = body.lies_through(flag);
            let (goes, asked) = (was[k] && !blocks[k], blocks[k] && (!was[k] || lay));
            // (nothing about it changes, as in all but a few frames)
            if !goes && !asked {
                continue;
            }
            let near = Vec3::splat(if goes { RESTS } else { 0.0 });
            let met = match k {
                0 => door.rig.shut_leaves(door.half).any(|(lo, hi)| body.is_in(at, (lo - near, hi + near))),
                _ => door.rig.open_leaves(door.half).any(|(leaf, (lo, hi))| body.is_in(&(*at * leaf.compute_matrix()), (lo - near, hi + near))),
            };
            let lies = asked && met;
            if goes && met {
                body.wake();
            }
            if lies != lay {
                body.set_through(flag, lies);
            }
            if log && (lies != lay || goes && met) {
                println!("t {now:.2}: placed door {} h_{:08x} {} the body at {:.2}", door.id, door.arch,
                         if lies { "has shut on" } else if goes { "lets go of" } else { "is clear of" }, body.root());
            }
        }
    }
}

/// The loose things (a gun, a pickup) that lie at rest on leaves of door `door`, at `at`, that go this frame (`was` and `blocks` as
/// `lie_through`'s): they fall, as nothing holds them any more: at rest they'd stay in the air (play_pickups.rs `Body`).
fn let_fall(door: &PlacedDoor, at: &Mat4, was: [bool; 2], blocks: [bool; 2], loose: &mut Query<(&mut pickups::Body, &Transform), Without<PlacedDoor>>, now: f32,
            log: bool) {
    for (mut body, tr) in loose {
        let Some(base) = body.resting_base(tr) else { continue };
        let on = tr.translation.with_y(base);
        let lies = was[0] && !blocks[0] && door.rig.shut_leaves(door.half).any(|b| in_box(at, b, on, RESTS))
            || was[1] && !blocks[1] && door.rig.open_leaves(door.half).any(|(leaf, b)| in_box(&(*at * leaf.compute_matrix()), b, on, RESTS));
        if lies {
            body.let_fall();
            if log {
                println!("t {now:.2}: placed door {} h_{:08x} lets go of what lies at {on:.2}", door.id, door.arch);
            }
        }
    }
}

/// The sounds the map's doors make that its libraries lack, read from other levels' (DONORS; `Game::load_sounds_from`), each asked for
/// once a map: on a thread, as they open whole archives, and merged when it's done, as a placed hummer's are
/// (play_placed_vehicles.rs `take_sounds`). A run made to repeat (`determinism::on`) reads them at once.
fn sounds(mut books: Query<&mut Book>, doors: Query<&PlacedDoor>, placements: Res<Placements>, mut game: ResMut<GameData>,
          mut cache: ResMut<SoundCache>, player: Res<Player>) {
    let Ok(mut book) = books.single_mut() else { return };
    let book = &mut *book;
    let log = std::env::var("BF_SOUND_LOG").is_ok();
    let mut wanted: Vec<u32> = vec![];
    for d in &doors {
        wanted.extend(NOISES.iter().filter(|n| n.0 == d.arch).flat_map(|n| [n.1.0, n.2.0]));
        if placements.get(d.id).and_then(|p| p.thing.door()).is_some_and(|s| s.how == Opens::Red) {
            wanted.push(door_switches::COVER_SOUND);
        }
    }
    wanted.retain(|&id| book.asked.insert(id) && !game.0.sounds.has(id));
    if !wanted.is_empty() {
        let mut own = Game::empty(game.0.schemas.clone());
        let read = move || {
            let mut found = vec![];
            for id in wanted {
                let donors: Vec<&str> = DONORS.iter().filter(|d| d.0 == id).map(|d| d.1).collect();
                found.extend(own.load_sounds_from(&data_dir(), &donors, vehicle_sound::LANG, &[id]));
            }
            Borrowed { bank: own.sounds, found }
        };
        let (tx, rx) = std::sync::mpsc::channel();
        if determinism::on() {
            let _ = tx.send(read());
        } else {
            std::thread::spawn(move || {
                let _ = tx.send(read());
            });
        }
        book.reading.push(Mutex::new(rx));
    }
    book.reading.retain(|rx| {
        let Borrowed { bank, found } = match rx.lock().map(|r| r.try_recv()) {
            Ok(Ok(b)) => b,
            Ok(Err(TryRecvError::Empty)) => return true,
            // (a thread that ended with nothing: the doors stay silent)
            _ => {
                eprintln!("placed doors: the borrowing of their sounds stopped: those the map lacks stay silent");
                return false;
            }
        };
        let ids: HashSet<u32> = found.iter().map(|f| f.0).collect();
        game.0.sounds.merge(&bank, &ids);
        game.0.borrowed_sounds.extend(found.iter().cloned());
        cache.0.retain(|id, handle| handle.is_some() || !ids.contains(id));
        if log {
            println!("t {:.2}: placed doors: {} sounds borrowed for them ({})", player.sim_time, found.len(),
                     found.iter().map(|(id, from)| format!("{id:08x} from {from}")).collect::<Vec<_>>().join(", "));
        }
        false
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of the captures' (s), and the doors' and the gates' clips.
    const DT: f32 = 1.0 / 15.0;
    const DOOR: f32 = 1.208;
    const GATE: f32 = 4.958;

    /// A door that opens as `how` says, and shuts again.
    fn set(how: Opens) -> DoorSet {
        DoorSet { how, ..default() }
    }

    /// Runs `w` for `secs` with `sees` and gives back when (s from now) it first started to open or shut and which.
    fn run(w: &mut Works, how: Opens, sees: Sees, secs: f32, duration: f32) -> Option<(f32, bool)> {
        run_set(w, &set(how), sees, secs, duration)
    }

    /// `run`, of a door set as `set` says.
    fn run_set(w: &mut Works, set: &DoorSet, sees: Sees, secs: f32, duration: f32) -> Option<(f32, bool)> {
        let mut first = None;
        for i in 0..(secs / DT).round() as usize {
            if let Some(opens) = w.step(set, sees, DT, duration) {
                first.get_or_insert((i as f32 * DT, opens));
            }
        }
        first
    }

    /// An automatic door opens 0.1 s after someone comes on its plate, is open its clip's length later, stays open while they
    /// are there and starts to shut 0.2 s after the last one has left, as sdm_e34's (its plate's ENTER_DETECTOR_FIRST and
    /// EMPTIED_DETECTOR).
    #[test]
    fn an_automatic_door_opens_and_shuts_behind_the_last_one() {
        let mut w = Works::default();
        let there = Sees { near: true, ..default() };
        assert_eq!(run(&mut w, Opens::Automatic, Sees::default(), 5.0, DOOR), None);
        let (at, opens) = run(&mut w, Opens::Automatic, there, 1.5, DOOR).unwrap();
        assert!(opens && (0.1..0.1 + 2.0 * DT).contains(&at), "{at}");
        assert_eq!((w.t, w.lets_through(DOOR), w.solid), (DOOR, true, true));
        assert_eq!(run(&mut w, Opens::Automatic, there, 60.0, DOOR), None);
        let (at, opens) = run(&mut w, Opens::Automatic, Sees::default(), 1.0, DOOR).unwrap();
        assert!(!opens && (0.2 - DT..0.2 + DT).contains(&at), "{at}");
        run(&mut w, Opens::Automatic, Sees::default(), 1.0, DOOR);
        assert_eq!((w.t, w.opening, w.lets_through(DOOR), w.solid), (0.0, false, false, false));
        // (one who comes back while it shuts opens it from where it is)
        run(&mut w, Opens::Automatic, there, 3.0, DOOR);
        run(&mut w, Opens::Automatic, Sees::default(), 0.7, DOOR);
        let half = w.t;
        assert!(half > 0.0 && half < DOOR);
        run(&mut w, Opens::Automatic, there, 0.2, DOOR);
        assert!(w.opening && w.t > half - 0.2, "{w:?}");
    }

    /// The leaves let through past 0.6 of the clip, opening and shutting, and the open ones block only once the door is fully
    /// open with nobody in them, until it starts to shut.
    #[test]
    fn its_leaves_block_where_a_level_s_do() {
        let mut w = Works::default();
        w.step(&set(Opens::Green), Sees { used: true, ..default() }, DT, GATE);
        let mut through = None;
        while w.t < GATE {
            assert!(!w.solid);
            w.step(&set(Opens::Green), Sees::default(), DT, GATE);
            if w.lets_through(GATE) {
                through.get_or_insert(w.t);
            }
        }
        assert!((through.unwrap() - 0.6 * GATE).abs() <= DT, "{through:?}");
        assert!(w.solid);
        let mut w = Works { t: GATE - 0.01, opening: true, left: 10.0, ..default() };
        run(&mut w, Opens::Green, Sees { on_leaves: true, ..default() }, 1.0, GATE);
        assert!(!w.solid && w.t == GATE);
        w.step(&set(Opens::Green), Sees::default(), DT, GATE);
        assert!(w.solid);
        // (somebody who leans on them then changes nothing)
        w.step(&set(Opens::Green), Sees { on_leaves: true, ..default() }, DT, GATE);
        assert!(w.solid);
    }

    /// The dead hold a door only for the frame they die in, before their body falls (`stands`); a body taken out of the world and a
    /// character that was never drawn don't.
    #[test]
    fn the_dead_hold_it_only_till_they_fall() {
        let mut u = Player::new(0);
        assert!(stands(&u));
        u.dead = true;
        assert!(!stands(&u));
        u.last_world = vec![Mat4::IDENTITY];
        assert!(stands(&u));
        u.vaporised = true;
        assert!(!stands(&u));
    }

    /// A hummer's wreck keeps a ramp down by the box it lies in (`Wrecks::boxes`), whole or a part of it, wherever the middle of that
    /// is: one with its nose alone over the ramp is found, one beside it isn't, both as they lie, turned on their side.
    #[test]
    fn a_wreck_is_found_by_its_box() {
        let at = Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(10.0, 1.0, 0.0));
        // (the ramp's way: under it and over it; and a hummer's box, longest along its z)
        let way = (Vec3::new(-1.5, -1.0, -13.5), Vec3::new(1.5, 2.0, -4.8));
        let hummer = Hull { lo: Vec3::new(-1.7, 0.0, -3.0), hi: Vec3::new(1.7, 2.3, 3.0) };
        let found = |x: f32, z: f32| {
            let lies = Mat4::from_rotation_translation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Vec3::new(x, 1.7, z));
            About { bodies: vec![], hulls: vec![], wrecks: vec![hummer.corners_at(&lies)] }.wreck_in(&at, way)
        };
        // (the ramp comes down at z 4.8 to 13.5, x 8.5 to 11.5; the wreck, on its side, reaches 3 m either way along z and from its
        // origin 2.3 m to -x)
        assert!(found(10.0, 9.0) && found(10.0, 2.0) && found(10.0, 16.4) && found(13.7, 9.0));
        assert!(!found(10.0, 1.7) && !found(10.0, 16.6) && !found(13.9, 9.0) && !found(8.4, 9.0));
        assert!(!About { bodies: vec![], hulls: vec![], wrecks: vec![] }.wreck_in(&at, way));
    }

    /// A point is in a box by the box's own frame, turned and moved as it is, and near it by its axes.
    #[test]
    fn a_point_is_in_a_turned_box() {
        let at = Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), Vec3::new(10.0, 1.0, 0.0));
        // (its long side, along its x, lies along the world's -z)
        let b = (Vec3::new(0.0, 0.0, -0.5), Vec3::new(4.0, 1.0, 0.5));
        assert!(in_box(&at, b, Vec3::new(10.0, 1.5, -3.5), 0.0));
        assert!(!in_box(&at, b, Vec3::new(10.0, 1.5, 3.5), 0.0) && !in_box(&at, b, Vec3::new(13.5, 1.5, 0.0), 0.0));
        let above = Vec3::new(10.0, 2.05, -3.5);
        assert!(!in_box(&at, b, above, 0.0) && in_box(&at, b, above, RESTS));
    }

    /// The open leaves never start to block with somebody in them, who is looked for only as a step may bring that (`may_block`): not
    /// either when a door that has only just started to shut is opened again, by somebody who steps in its way or uses its switch.
    #[test]
    fn its_open_leaves_ask_before_they_block() {
        for sees in [Sees { in_way: true, ..default() }, Sees { used: true, ..default() }] {
            let mut w = Works { t: GATE, opening: true, solid: true, free: 10.0, ..default() };
            // (somebody stands where the leaves are from now on, and is seen there only when it's asked)
            let step = |w: &mut Works, sees: Sees| {
                let on_leaves = w.may_block(DT, GATE);
                w.step(&set(Opens::Green), Sees { on_leaves, ..sees }, DT, GATE)
            };
            assert_eq!(step(&mut w, Sees::default()), Some(false));
            assert!(!w.solid && w.t < GATE);
            assert_eq!(step(&mut w, sees), Some(true));
            for _ in 0..150 {
                assert!(w.t == GATE && w.opening && !w.solid, "{w:?}");
                step(&mut w, Sees { in_way: true, ..default() });
            }
        }
        // (and it isn't looked for all the time)
        assert!([0.0, 0.5 * GATE].iter().all(|&t| !Works { t, opening: true, ..default() }.may_block(DT, GATE)));
        assert!(!Works { t: GATE, opening: true, solid: true, ..default() }.may_block(DT, GATE));
    }

    /// A door opened by its switch stays open 10 s (green) or 30 s (red) once it's fully open, then shuts.
    #[test]
    fn a_switch_keeps_it_open_for_its_time() {
        for (how, stays) in [(Opens::Green, 10.0), (Opens::Red, 30.0)] {
            let mut w = Works::default();
            assert_eq!(run(&mut w, how, Sees { near: true, ..default() }, 5.0, GATE), None, "a plate opens it");
            assert_eq!(w.step(&set(how), Sees { used: true, ..default() }, DT, GATE), Some(true));
            let (at, opens) = run(&mut w, how, Sees::default(), 60.0, GATE).unwrap();
            assert!(!opens && (at - GATE - stays).abs() < 0.2, "{how:?}: {at}");
            assert_eq!((w.t, w.opening), (0.0, false));
        }
    }

    /// One set to stay open opens all the way, though whoever set it off has gone at once, and starts nothing more from then on: neither
    /// with nobody there for an hour, nor as somebody comes by, stands in it or its switch is used. The same door without it shuts.
    #[test]
    fn one_that_stays_open_never_shuts() {
        for how in [Opens::Automatic, Opens::Green, Opens::Red] {
            for (stays_open, shuts) in [(true, false), (false, true)] {
                let (set, mut w) = (DoorSet { stays_open, ..set(how) }, Works::default());
                assert_eq!(run_set(&mut w, &set, Sees::default(), 60.0, GATE), None, "{how:?}: it waits shut");
                // (three frames on its plate, and its switch used in the last)
                let sets_off = |used: bool| Sees { near: true, used, ..default() };
                w.step(&set, sets_off(false), DT, GATE);
                w.step(&set, sets_off(false), DT, GATE);
                w.step(&set, sets_off(how.manual()), DT, GATE);
                assert!(w.opening, "{how:?}");
                let first = run_set(&mut w, &set, Sees::default(), 3600.0, GATE);
                assert_eq!(first.map(|f| f.1), shuts.then_some(false), "{how:?}");
                assert_eq!((w.t, w.solid), if stays_open { (GATE, true) } else { (0.0, false) }, "{how:?}");
                if stays_open {
                    for sees in [Sees { near: true, ..default() }, Sees { in_way: true, on_leaves: true, ..default() }, Sees { used: true, ..default() }] {
                        assert_eq!((run_set(&mut w, &set, sees, 5.0, GATE), run_set(&mut w, &set, Sees::default(), 60.0, GATE)), (None, None), "{how:?}");
                    }
                }
            }
        }
        // (a door that starts open round somebody, as play starts, stays so too)
        let mut w = Works::open(DOOR);
        assert_eq!(run_set(&mut w, &DoorSet { stays_open: true, ..set(Opens::Automatic) }, Sees::default(), 60.0, DOOR), None);
        assert_eq!((w.t, w.opening), (DOOR, true));
    }

    /// No door shuts on someone in it: one whose time is up waits, one on its way opens again while it lets through, and the way
    /// is never blocked in a frame that has someone in it. One that already blocks goes on shutting: nobody can be in it.
    #[test]
    fn nobody_is_shut_in() {
        let there = Sees { in_way: true, ..default() };
        let mut w = Works::open(GATE);
        assert_eq!(run(&mut w, Opens::Green, there, 60.0, GATE), None);
        let (at, opens) = run(&mut w, Opens::Green, Sees::default(), 1.0, GATE).unwrap();
        assert!(!opens && at < 0.3, "{at}");
        assert!(w.lets_through(GATE));
        assert_eq!(w.step(&set(Opens::Green), there, DT, GATE), Some(true));
        for how in [Opens::Automatic, Opens::Green, Opens::Red] {
            // (however they come and go: every seventh frame, and four in a row)
            for pattern in [7, 4] {
                let mut w = Works::open(DOOR);
                for i in 0..2000 {
                    let in_way = if pattern == 7 { i % 7 == 0 } else { i / 4 % 3 == 0 };
                    let through = w.lets_through(DOOR);
                    w.step(&set(how), Sees { in_way, ..default() }, DT, DOOR);
                    assert!(!(through && in_way) || w.lets_through(DOOR), "{how:?}: blocked with someone in it at frame {i}: {w:?}");
                }
            }
        }
        let mut w = Works { t: 0.5 * GATE, ..default() };
        assert_eq!(w.step(&set(Opens::Green), there, DT, GATE), None);
        assert!(!w.opening);
    }

    /// Nothing moves while the clock stands (a menu, the editor's freeze).
    #[test]
    fn it_stands_with_the_clock() {
        let mut w = Works { t: 2.0, opening: true, left: 10.0, ..default() };
        w.step(&set(Opens::Green), Sees::default(), 0.0, GATE);
        assert_eq!((w.t, w.left), (2.0, 10.0));
    }

    /// The settings the button goes through and their words, which the hooks read back; the leaf's three.
    #[test]
    fn the_settings_go_round() {
        let mut how = Opens::Shut;
        for want in ["open", "auto", "green", "red", "shut"] {
            how = how.next();
            assert_eq!((how.word(), Opens::read(want)), (want, Some(how)));
        }
        assert_eq!((Opens::read("automatic"), Opens::read("closed"), Opens::read("ajar")), (Some(Opens::Automatic), Some(Opens::Shut), None));
        let mut set = DoorSet::default();
        for want in ["left", "right", "both"] {
            set = set.next_half();
            assert_eq!((half_word(set.half), read_half(want)), (want, Some(set.half)));
        }
        assert_eq!(read_half("middle"), None);
        assert_eq!(DoorSet::default().words(), "");
        assert_eq!(DoorSet { how: Opens::Red, half: Some(Side::Left), ..default() }.words(), ", red switch, left half");
    }

    /// Staying open once it has opened is set, and said, of a door that works alone: turned over or set to what is asked. One that only
    /// stands shut or open says why it can't be, and keeps what was set for when it works again, as it goes through the ways.
    #[test]
    fn staying_open_is_for_a_door_that_works() {
        let mut door = DoorSet { half: Some(Side::Right), ..set(Opens::Green) };
        assert_eq!((door.once(), door.once_says(), door.says().as_str()), (Some(false), "shuts again by itself", "opens with its green switch"));
        door = door.set_once(None).unwrap();
        assert_eq!((door.once(), door.once_says(), door.says().as_str()),
                   (Some(true), "stays open once it has opened", "opens with its green switch and stays open"));
        assert_eq!(door.words(), ", green switch, stays open, right half");
        assert_eq!((door.set_once(Some(true)), door.set_once(None).map(|d| d.stays_open)), (Ok(door), Ok(false)));
        for (says, words) in [("opens with its red switch (Hawk) and stays open", ", red switch, stays open, right half"), ("stays shut", ""),
                              ("stays open", ", open, right half"), ("opens when someone walks up and stays open", ", automatic, stays open, right half")] {
            door = door.opened(door.how.next());
            assert_eq!((door.says().as_str(), door.words().as_str(), door.stays_open), (says, words, true));
            assert_eq!(door.once().is_some(), door.how.works());
            if !door.how.works() {
                for to in [None, Some(true), Some(false)] {
                    assert!(door.set_once(to).is_err_and(|why| why.starts_with(says) && why.contains("first")));
                }
            }
        }
    }

    /// Switching a blade affects just its own listing. A replacement with the same id
    /// must not reactivate a deleted ring while the despawn is pending.
    #[test]
    fn blades_follow_their_placement() {
        let mut world = World::new();
        let mut placements = Placements::default();
        let root = world.spawn_empty().id();
        let copy = world.spawn_empty().id();
        let thing = editor::Thing::Scenery { zone: "m09_c".into(), kind: 0x0841_63ac, archetype: 1, light: default(),
                                              door: default(), lift: Some(4.2), wall: true };
        placements.add_as(1, thing.clone(), Vec3::ZERO, 0.0, false, Some(root));
        placements.add_as(2, thing.clone(), Vec3::X, 0.0, false, Some(copy));
        let (off, _) = DoorSet::default().toggle_blade();
        assert!(placements.set_door(1, off));
        assert!(!blade_on(&placements, 1, root));
        assert!(blade_on(&placements, 2, copy));
        assert!(placements.set_door(1, off.toggle_blade().0));
        assert!(blade_on(&placements, 1, root));
        placements.take(1).unwrap();
        assert!(!blade_on(&placements, 1, root));
        let replacement = world.spawn_empty().id();
        placements.add_as(1, thing, Vec3::Z, 1.0, false, Some(replacement));
        assert!(!blade_on(&placements, 1, root));
        assert!(blade_on(&placements, 1, replacement));
    }

    /// A new round puts back the doors set to stay open, for `work` to start them shut, and leaves the others as they are.
    #[test]
    fn a_new_round_shuts_the_ones_that_stay_open() {
        let mut world = World::new();
        round_reset(&mut world);
        let mut placements = Placements::default();
        let rig = Arc::new(DoorRig { leaves: vec![], front: Vec3::Z, right: Vec3::X, flat: false });
        let doors = [(Opens::Automatic, true), (Opens::Red, true), (Opens::Automatic, false), (Opens::Green, false)];
        for (id, (how, stays_open)) in (1..).zip(doors) {
            let thing = super::super::editor::Thing::Scenery { zone: "e16".into(), kind: 1, archetype: 1, light: default(), door: DoorSet { stays_open, ..set(how) },
                                                               lift: None };
            placements.add_as(id, thing, Vec3::ZERO, 0.0, false, None);
            world.spawn(PlacedDoor { id, rig: rig.clone(), arch: 1, half: None, leaves: vec![], flags: [0, 0], works: Works::open(DOOR), on: true, used: false });
        }
        world.insert_resource(placements);
        round_reset(&mut world);
        let mut on: Vec<(u32, bool)> = world.query::<&PlacedDoor>().iter(&world).map(|d| (d.id, d.on)).collect();
        on.sort();
        assert_eq!(on, [(1, false), (2, false), (3, true), (4, true)]);
    }

    /// A door given a switch after both were deleted gets both back; one moved stays where it is, whatever the door goes through.
    #[test]
    fn a_switch_moved_is_kept() {
        let moved = SwitchAt::At { at: Vec3::X, yaw: 1.0 };
        let set = DoorSet { how: Opens::Red, switches: [moved, SwitchAt::Off], ..default() };
        assert_eq!(set.opened(Opens::Automatic).opened(Opens::Green).switches, [moved, SwitchAt::Off]);
        let none = DoorSet { switches: [SwitchAt::Off; 2], ..default() };
        assert_eq!((none.opened(Opens::Open).switches, none.opened(Opens::Green).switches), ([SwitchAt::Off; 2], [SwitchAt::Beside; 2]));
    }

    /// Every sound a door or its switch makes has a level to read it from, and no level is named for a sound none makes.
    #[test]
    fn every_sound_has_a_donor() {
        let made: HashSet<u32> = NOISES.iter().flat_map(|n| [n.1.0, n.2.0]).chain([door_switches::COVER_SOUND]).collect();
        for id in &made {
            assert_eq!(DONORS.iter().filter(|d| d.0 == *id).count(), 1, "{id:08x}");
        }
        assert_eq!(DONORS.len(), made.len());
    }

    /// No door or switch speaks: each of their sounds is an effect by its library entry's `Type`, which is how the game tells speech
    /// (FUN_0017aa00, `voice_class`), without the lip-sync a line of speech has, and heard from a place, as the speech over the radio
    /// isn't. The check is one of the entries: Bratton's m01013, which the tree hatch once played (what m01_a starts along with that
    /// hatch's clip), fails it on all three. On the game's data (BF_DATA_DIR, else ../Brute Force/data); passed over without it.
    #[test]
    fn no_door_speaks() {
        use bf_viewer::bf::{archive::Archive, bxml::SchemaSet};
        use std::path::PathBuf;
        let dir = std::env::var_os("BF_DATA_DIR").map_or_else(|| PathBuf::from("../Brute Force/data"), PathBuf::from);
        let Ok(common) = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")) else { return };
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n).unwrap()).unwrap();
        }
        let mut game = Game::empty(schemas);
        let (line, levels) = ((0x1E3F_5B34, "m01_a"), DONORS.iter().map(|d| d.1).collect::<HashSet<_>>());
        for level in levels.into_iter().chain([line.1]) {
            let ids: Vec<u32> = DONORS.iter().chain([&line]).filter(|d| d.1 == level).map(|d| d.0).collect();
            assert_eq!(game.load_sounds_from(&dir, &[level], vehicle_sound::LANG, &ids).len(), ids.len(), "{level} has them all");
        }
        let effect = |id: u32| [sound_classes::voice_class(&game.sounds, id) == sound_classes::SoundClass::Sfx, game.sounds.visemes(id).is_none(),
                                game.sounds.params(id).is_some_and(|p| p.min_distance > 0.0)];
        for (id, level) in DONORS {
            assert_eq!(effect(id), [true; 3], "{id:08x} of {level} is a sound effect, has no lip-sync and is heard from a place");
        }
        assert_eq!(effect(line.0), [false; 3]);
    }
}
