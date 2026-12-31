//! Usable objects (#262, on the wall panels of #125 and #220): the placements with
//! reticule-action 1 (RACT_USE) that the player uses with X, the gate panels (`world-button-object`s)
//! and the campaign's 37 consoles (`game-object`s in 14 zones: e34's two, e23's three, e16's eight,
//! m14's eight ...). Written from default.xbe's code (the addresses are in the comments and in
//! viewer/docs/code-map/README.md) and checked against todo/262-consoles (xemu, e34's two
//! consoles).
//!
//!  - **The target** (the HUD's use tracker, the one a lying gun is found by, play_weapon_pickups.rs;
//!    FUN_000bf1e0 and FUN_000bf2f0): an object whose reticule-action is 1 is a candidate when
//!    the character is on its front side (FUN_000bf1e0: its model's hardpoints h_ee389721 and
//!    h_10f81d34 give it a facing, the horizontal way from the button to the use point,
//!    FUN_0015a580; the character must be on the side it points to), the use point is at most
//!    HEIGHT above or below the character's position and REACH across (the target it has at KEEP
//!    of its distance), and the way to the button lies within 60 degrees of the aim (the dot of
//!    the aim's heading with it, at least FRONT), with a clear line from the use point to the
//!    character (FUN_000de330, the object itself in its skip list). A wall panel's line starts
//!    `PANEL_LINE_CLEARANCE` in front when that first step is blocked (Reloaded's own; e01's
//!    recessed first gate panel h_066a5235). The use point is hardpoint
//!    h_ee389721 (FUN_0015a500), the object's position when the model has none; the ring's point
//!    and the aim's the button, h_10f81d34 (FUN_0015a480). The one most in front wins,
//!    but a lying gun more in front takes the frame (`weapon_pickups::use_target`). e34's console
//!    h_09da26aa: its use point is 1.03 m in front of its origin, so the prompt shows from 3.0 m
//!    off, as take01 has it (3.2 m from the origin at 1.7 s, none at 3.9 m).
//!  - **The prompt**: "Hold [X] to activate %s." (FUN_000aa600's case 1) with the object's display
//!    name, its type's h_1dd3a49d (`ObjectType::display`): "console" on e34's, e23's and e16's
//!    h_08e82f12 / h_070486ec / h_13d18d32, "Shrike console" on m09's and m14's h_efa01b1a (seen
//!    in the game since #481: "Hold X to activate Shrike console." on screen from the first
//!    frame of todo/233-campaign-turrets take39, Tex at m09_b's console h_1b2a7b46; #262's xemu
//!    take on m14_a had none and why wasn't traced), "panel" on the wall panels and
//!    e16's h_036f525a, "control pod" on m02_b's and m04_c's, "Meteor Control Center" on m14_c's
//!    and m14_d's. The ring (blue) sits on the button.
//!  - **The hold**: X held HOLD (0.3 s, the player controller's +0x50, 0x132f0c) on a console,
//!    once for each press (armed by the press, disarmed by the release and by the use). A tap of
//!    0.2 s does nothing (take03). The wall panels keep their 0.5 s (`PANEL_HOLD`). On the keyboard
//!    the press is E's own (#835, `UseKey`): an E the Move To cursor let go while it was still down,
//!    held on, comes back at the OS's key repeat, and that hold is no press until E is let go.
//!  - **The use** (FUN_000a9710 -> the object's vtable +0x140, 0x1581f0: for a reticule-action 1 it
//!    calls +0x138 at once, no animation, no wait): a panel (0x163060) sends its own signal and data
//!    to the triggers listening to it, a console (FUN_00158140: FUN_00157fe0 plays the type's use sound and
//!    effect, h_153f90c9 and h_1f8b39ec, none on any of these types) USE_OBJECT with data -1, the
//!    user as the subject (FUN_001fe3d0). The level's routers, sounds, timers and anim-triggers
//!    take it from there (play_triggers.rs): e34's console h_09da26aa sends router h_14eeda94, which
//!    plays the gate's sound, one leaf's clip at once and a 5 s timer that starts the other
//!    leaf's, with a voice line whose first beeps the take hears 0.4 s after the press.
//!  - **Once**: a console is used once because the level's property trigger h_14cccfaa on its
//!    USE_OBJECT sets its reticule-action to 0 (0x20b730, `Triggers::property`; applied here): the
//!    prompt never comes back and a second hold does nothing (take05, three holds). A trigger's
//!    router can feed it from the other console too: using either of e34's kills both. The ones
//!    with no such trigger on their use (m14's, m09's, three of e16's ...) stay usable, as the code
//!    leaves them (nothing in FUN_00158140 counts a use): a second use sends USE_OBJECT again, and what
//!    its listeners do with one is theirs (the data's entries behind it are once: the score and anim
//!    triggers). The wall panels are one use too, by the demo's own rule (#125, as before the
//!    tracker: used, or the doors their signal reaches unchanged already opening, and no prompt).
//!  - **m09's consoles** (#481; viewer/docs/play/turrets.md, Turrets 9): eight of the type, three
//!    on m09_b, three on m09_x and two on m09_c. Each one's USE_OBJECT goes through a router to a
//!    turret-trigger, whose OPERATE is the take-over of play_turret_control.rs (any controlled
//!    character, no skill), and on to the zone's other triggers: spawn-triggers on the same router
//!    (m09_b's third console has a second router for its script and two more), a sound-trigger, and
//!    on m09_x's first console two timers, which list the console as their own object. The sounds
//!    play on every use; the script and the timers run once (their entries' count is 1 in the
//!    data) and the spawn-triggers spawn once (their arming). Each turret's DESTROYED goes through
//!    a router to a property trigger that sets its console's reticule-action to 0, so the console
//!    goes dead with its turret (run on m09_b's h_1b2a7b46: the prompt and the use stop at the
//!    turret's death). None of it is special code here: the prompt, the hold and the USE_OBJECT
//!    are the ones above.
//!  - **A turret the map editor placed** (#538, play_placed_turrets.rs) has no console beside it, so
//!    the turret is its own usable (`Usable::of_turret`, the demo's, labelled with its type's
//!    display name): the same prompt, ring and 0.3 s hold, the point its view's pivot is at, from
//!    any side. The completed hold doesn't send an event: it asks play_turret_control.rs for the
//!    take-over of that turret (`Usables::take_turrets`), as a turret-trigger's OPERATE does, and
//!    the usable goes with its turret (dead or gone). The line to it is a console's (`ray_hit`: the
//!    level's collision with its blockers) with the turret's own collision passed, since the use point
//!    is inside it (`Arena::ray_past_object`), and ending `TURRET_LINE_SLACK` (1 cm) short of the
//!    character's position (its pelvis), a margin the demo chose that a standing character doesn't need.
//!    A turret on a stand (#614, the editor's "Human turret on its stand") has its use point 1 m over the
//!    stand's foot (`PIVOT_UP` reused through `Usable::of_turret`, the demo's choice: the game takes a
//!    turret over from a console), where a character reaches it (the turret's pivot is 3 m higher), and
//!    its line passes the stand's collision too (`TurretUse::stand`, `Arena::ray_past_objects`).
//!
//!  - **A hummer** (#554, play_vehicles.rs) is a usable of the demo's own, as a placed turret is: "Hold [X] to drive
//!    the hummer." (`vehicles::PROMPT`, English only: the game has no string for a vehicle), the console's 0.3 s hold, the ring
//!    and the reach measured from the nearest point of its hull where it is now (`Usable::of_vehicle`, `in_front`,
//!    `ring_at`): within 2.5 m across the ground and level with it, from any side, whatever the aim (the aim only ranks it against
//!    what else is in reach), with a clear line from the door's point (`Vehicle::sees`), and not with no ground at either door or round
//!    it to come out on (`Vehicle::exit_anywhere`). The completed hold doesn't send an
//!    event: it asks play_vehicles.rs for the ride (`Usables::take_rides`), and the usable goes with a hummer that is destroyed or gone.
//!  - **The switches of a door the map editor placed** (#725, play_door_switches.rs) are a level's own
//!    two panels: the green one a wall panel (`panel`: its prompt, its 0.5 s hold, one use), the red one
//!    m08_b's special use for Hawk. They're out of the candidates while their door is open or on its way
//!    (`Usables::offer`), and usable again once it has shut, where a level's panel is used up.
//!  - **Special uses** (#145, play_special_use.rs): the four placements with reticule-action 6
//!    (RACT_SPECIAL_USE: e05's console and radar target, e13's and m08_b's panels) are candidates as
//!    a console is, with their own prompt and ring colour by who can do the action (FUN_000aa600's
//!    RACT 6 cases, `special_use::case`), and the completed hold starts the controlled character's
//!    use or orders the squad member who has the action to it, instead of sending an event. While
//!    the controlled character's use has the object, the target stays on it whatever the aim.
//!  - **Armed mines** (#145, play_sentry.rs `object`): every armed Sentry is a special-use object
//!    (Tex's disarm, SA_DISARM) and a candidate too, measured to its node (its model has no use
//!    point or button: from any side, `mine_in_front`, `mine_seen`), against the usables by how far
//!    in front. Its target id is its grenade entity's bits, as a lying gun's; the hold starts Tex's
//!    disarm ("Hold [X] to disarm  (Moderate)."); for anyone else, or at the squad's own mine,
//!    nobody can (Tex is never ordered to one): no prompt, the ring red.
//!
//! Test hooks: BF_TEST_USE=<s>[,<hold s>][;<s>[,<hold s>]...] holds use (E) from each time for its
//! hold, a second without one (play.rs); BF_DOOR_LOG=1 lists the panels and consoles with their
//! button, use point and facing, and logs each use target, use and property trigger's change of
//! an object's reticule-action; BF_TRIGGER_LOG=1 shows the USE_OBJECT and what it reaches.

use super::*;
use super::grenade::{Grenade, GrenadeKits};
use super::weapon_pickups::{HEIGHT, HOLD, KEEP, REACH};
use bevy::input::keyboard::KeyboardInput;
use bf_viewer::bf::level::{Button, Level, SpecialAction};
use bf_viewer::bf::weapon::WeaponModel;

/// The button hardpoint, h_10f81d34 (FUN_0015a480's: the ring's point and the point whose way
/// the aim must follow; FUN_0015a580's second): on the wall panels' archetype h_ee4c83c9 (the
/// green glow quad) and every console's.
pub(super) const BUTTON: u32 = 0x10F8_1D34;
/// The use hardpoint, h_ee389721 (FUN_0015a500's: the point the reach and the line of sight are
/// measured to; FUN_0015a580's first): the panels' 0.55 m in front of the button, e34's console's
/// 0.53 m.
pub(super) const USE_POINT: u32 = 0xEE38_9721;
/// How far in front of the aim the way to a use target's button lies: the dot of the aim's
/// heading with it at least this (FUN_000bf2f0: 0.5 for every target but a pickup).
const FRONT: f32 = 0.5;
/// How long X is held on a wall panel (s): the demo's own 0.5, left as it was before the tracker
/// (#125; hints.md): the code's hold is `HOLD` for every target, but take11's panel (the tutorial's
/// gate) sounds 0.8 s after the press where the consoles' takes have the chirps 0.4 s after it, and
/// the demo's panels are left to that take until it's explained.
const PANEL_HOLD: f32 = 0.5;
/// How far from its use point a wall panel's sight line starts when its first step is blocked (m):
/// e01's first gate panel h_066a5235 has its use point 0.16 m from the blocker of its recess, so
/// the line meets the blocker and the prompt never shows from the side the panel faces. Reloaded's
/// own clearance starts the line past that first step; a panel with a clear use point is unchanged.
const PANEL_LINE_CLEARANCE: f32 = 0.25;
/// How far short of the character's position a placed turret's use line ends (m): a margin the demo
/// chose, not the game's (a console's line, left as it was, runs to the position itself: FUN_000bf2f0
/// measures to the hips). A standing character doesn't need it: the position is its pelvis, `-GROUND`
/// (1.05 m) over the floor it stands on, so the line to it ends about a metre above the ground and never
/// meets it. The margin keeps a line off the ground where its end is on it, which no character's position
/// is: ended exactly there, 7 lines in 100 (1,449 of 20,000 scattered ones in the unit test, the use point
/// 1 m up) met the flat floor's ground by f32 rounding, its hit coming out a hair short of the line's own
/// length.
const TURRET_LINE_SLACK: f32 = 0.01;

/// A usable object as the level places it (`Level::buttons`): see the module notes.
pub(super) struct Usable {
    /// its name, what the level's triggers call it
    name: u32,
    /// a wall panel (world-button-object), else a console (a game-object)
    panel: bool,
    /// what the prompt calls it ("console"): its type's display name
    label: String,
    /// the event its use sends: a panel's own signal and data, a console's USE_OBJECT and -1
    signal: i64,
    data: i64,
    /// the button (FUN_0015a480: hardpoint h_10f81d34, the position without one), world: the ring's
    /// point and the aim's
    button: Vec3,
    /// the use point (FUN_0015a500: h_ee389721, the position without one), world: the reach's and
    /// the sight line's end
    reach: Vec3,
    /// the way it faces (FUN_0015a580: the horizontal way from the button to the use point), unit;
    /// none without both hardpoints
    facing: Option<Vec3>,
    /// its button and use point as the level places them (`button` and `reach` as it starts): where
    /// the map editor's selection moves them from with their object (`Usables::level_moved`, #624)
    home: [Vec3; 2],
    /// its reticule-action now (RACT_): 1 as the level places it; a property trigger sets it
    /// (`Triggers::property`), a 0 takes it out of the use candidates
    action: i64,
    /// the doors its signal reaches unchanged (`Level::button_opens`: indices into `Doors::list`),
    /// for a panel's prompt
    opens: Vec<usize>,
    /// a panel has been used (the demo's one use for a panel, see the module notes)
    used: bool,
    /// how long X is held on it to use it (s): `HOLD` for a console, `PANEL_HOLD` for a panel
    hold: f32,
    /// a special use's object (reticule-action 6, #145: play_special_use.rs): its action, time and
    /// variant with the points its user walks to and faces; None for a plain use
    special: Option<special_use::Object>,
    /// a turret the map editor placed (#538): its use is the take-over (`Usables::take_turrets`), not
    /// an event; the line to it passes its own collision (`sees`); it goes dead with it
    /// (`offered`). None for a level's
    turret: Option<TurretUse>,
    /// a hummer (#554, play_vehicles.rs): its use is getting in (`Usables::take_rides`), not an event; the
    /// reach, the ring and the line are measured from its hull where it is now (`in_front`, `ring_at`,
    /// `sees`); it goes dead with it (`offered`). None for everything else
    vehicle: Option<vehicles::Vehicle>,
    /// what `vehicle` is (#562): a hummer, or a chopper (play_chopper.rs), whose prompt and ride are its own; a hummer's for
    /// everything that isn't a vehicle
    craft: vehicles::Craft,
}

/// What the usable of a turret the map editor placed (#538) knows of the turret: its name
/// (`Turret::name`, what the take-over asks for), its object number (`Turret::object`, which its
/// collision in the arena is by) and its breakable number (`Turret::breakable`, which says it is
/// dead or gone).
#[derive(Clone, Copy, Debug)]
pub(super) struct TurretUse {
    pub name: u32,
    pub object: usize,
    pub breakable: usize,
    /// the object number of the stand it was put on (#614, the editor's "Human turret on its stand"),
    /// whose collision its use line passes too
    pub stand: Option<usize>,
}

impl Usable {
    /// The usable made from a level's placement: its model's hardpoints in the world, its display
    /// name, the doors it opens; BF_DOOR_LOG lists it.
    fn new(b: &Button, level: &Level, game: &Game, doors: &[DoorState], log: bool) -> Usable {
        let model = game.object_meshes.get(&b.kind).and_then(|&a| WeaponModel::load(game, a).ok());
        let point = |k: u32| model.as_ref().and_then(|m| m.hardpoints.get(&k)).map(|h| b.transform.transform_point3(h.point));
        let origin = b.transform.w_axis.truncate();
        let (button, reach) = (point(BUTTON), point(USE_POINT));
        let facing = button.zip(reach).and_then(|(a, u)| Vec3::new(u.x - a.x, 0.0, u.z - a.z).try_normalize());
        let label = game.object_types.get(&b.kind).map(|t| t.display).filter(|&d| d != 0).and_then(|d| game.strings.get(&d)).cloned()
            .unwrap_or_else(|| if b.console { "console" } else { "panel" }.to_string());
        let reached = level.button_opens(b);
        let opens = doors.iter().enumerate().filter(|(_, d)| reached.iter().any(|x| x.0 == d.door.name)).map(|(i, _)| i).collect();
        // (a special use's: its object for the use, the use point the walk's end, #145)
        let special = b.special.as_ref().map(|s| special_use::Object::new(b.name, s, origin, reach, button.unwrap_or(origin), &label));
        let u = Usable { name: b.name, panel: !b.console, label, signal: b.signal, data: b.data, button: button.unwrap_or(origin),
                         reach: reach.unwrap_or(origin), facing, home: [button.unwrap_or(origin), reach.unwrap_or(origin)], action: if special.is_some() { RACT_SPECIAL_USE } else { 1 }, opens, used: false,
                         hold: if b.console { HOLD } else { PANEL_HOLD }, special, turret: None, vehicle: None, craft: default() };
        if log {
            let what = match u.special.as_ref() {
                Some(o) => format!("special use ({:?}, type h_{:08x}, action {}, {} s{})", u.label, b.kind, o.action, o.time, if o.low { ", low" } else { "" }),
                None if u.panel => "panel".to_string(),
                None => format!("console ({:?}, type h_{:08x})", u.label, b.kind),
            };
            println!("{what} h_{:08x} button at {:.1} use point {:.1} facing {} signal {}: opens {:x?}", u.name, u.button, u.reach,
                     u.facing.map_or("none".to_string(), |f| format!("{f:.2}")), u.signal, reached);
        }
        u
    }

    /// Whether the character at `at` (its position, the hips) with the aim heading `look` (across,
    /// unit) has it in reach and in front, and how far in front (the dot of the heading with the
    /// way to the button; the tracker keeps the one with the most): FUN_000bf1e0's facing test and
    /// FUN_000bf2f0's height, reach (x KEEP for the target it has, `held`) and aim tests, without
    /// the sight line (`sees`).
    fn in_front(&self, at: Vec3, look: Vec2, held: bool) -> Option<f32> {
        // (a hummer, #554, the demo's own: in reach of its hull from any side, whatever the aim, which only ranks it
        // against what else is in reach: the dot with the way to the point of its hull the ring sits on. Not offered with no ground at
        // either door or round it to come out on, on the water if not dry (`Vehicle::exit_anywhere`, #650, #635): nobody gets in who can't get
        // out (a chopper hanging clear of the ground, #824, is let in: `Vehicle::hanging`); nor while it rolls, #555
        // (`Vehicle::rolling`); a flooded one isn't `offered` at all (`Vehicle::usable`))
        if let Some(v) = &self.vehicle {
            if v.rolling() {
                return None;
            }
            let chopper = self.craft == vehicles::Craft::Chopper;
            let transport = chopper && v.arch == super::chopper::TRANSPORT;
            // (#973: the transport's ladder, in its cabin at the ladder's foot: the prompt is offered there, and the transport
            // must be down; the doorways are open to walk through, so the climb needs no door open)
            let button = if transport {
                if super::chopper::aloft(v.object as u32) {
                    return None;
                }
                // (behind the doorway's middle: the door's own hold keeps its place at the doorway)
                let local = v.place().inverse().transform_point3(at);
                let b = super::chopper_board::ladder_foot(v);
                let to = Vec2::new(b.x - at.x, b.z - at.z);
                if local.z > super::chopper_board::LADDER_ZONE_Z || (b.y - at.y).abs() > HEIGHT
                    || to.length() * if held { KEEP } else { 1.0 } > super::chopper_board::LADDER_REACH {
                    return None;
                }
                b
            } else if chopper && !v.hanging() {
                // The attack chopper's deployed steps take the normal E / X hold, even from a standstill.
                let place = v.place();
                if !super::chopper_board::at_steps(place, at + Vec3::Y * GROUND) {
                    return None;
                }
                v.exit_anywhere()?;
                super::chopper_board::step_ring(place)
            } else {
                let b = v.reach(v.place(), at, held)?;
                if !chopper {
                    v.exit_anywhere()?;
                }
                b
            };
            let to = Vec2::new(button.x - at.x, button.z - at.z);
            return Some(if to.length() > 1e-4 { to.normalize().dot(look) } else { 1.0 });
        }
        // (the character must be on the side the object faces: FUN_000bf1e0, the dot with the
        // way from the button to the character not above 0 out)
        if self.facing.is_some_and(|f| (at - self.button).dot(f) <= 0.0) {
            return None;
        }
        let across = Vec2::new(self.reach.x - at.x, self.reach.z - at.z).length() * if held { KEEP } else { 1.0 };
        if (self.reach.y - at.y).abs() > HEIGHT || across > REACH {
            return None;
        }
        let to = Vec2::new(self.button.x - at.x, self.button.z - at.z);
        let dot = if to.length() > 1e-4 { to.normalize().dot(look) } else { 1.0 };
        (dot >= FRONT).then_some(dot)
    }

    /// Whether the line between the use point and the character at `at` is clear: FUN_000bf2f0 calls
    /// FUN_000de330 with FUN_0015a500's point as the start (ECX) and the character's position as the
    /// end (EAX), the candidate in the filter's skip list, and it is clear when nothing is met short
    /// of the end. The demo's ray is the level's collision alone (`ray_hit`: its blockers stop it), which
    /// has no console in it. A placed turret's (#538's review) is the same ray, from the use point,
    /// which is inside the turret, so the turret's own collision is passed (`ray_hit_past`, by its
    /// object number): the blockers, the other objects' collision and the flat floor's pillars still
    /// stop it, as they do a console's. A wall panel's line starts `PANEL_LINE_CLEARANCE` in front
    /// when that first step is blocked (`panel_sight_clear`): Reloaded's own, for a panel set a few
    /// centimetres into its surround; a clear use point is unchanged. It ends `TURRET_LINE_SLACK`
    /// short of the character, a margin the demo chose that a standing character doesn't need (`at`
    /// is its pelvis, a metre over the floor).
    fn sees(&self, at: Vec3) -> bool {
        // (a hummer's line starts at its hull's door point and passes its own collision: `Vehicle::sees`)
        if let Some(v) = &self.vehicle {
            // (the transport's ladder prompt: from beside its open door, not through the hull's own line test)
            if self.craft == vehicles::Craft::Chopper && v.arch == super::chopper::TRANSPORT {
                return true;
            }
            return v.sees(at);
        }
        let (dir, length, own) = self.use_line(at);
        // (a wall panel can sit a few centimetres into its surround: e01's first gate panel
        // h_066a5235 has its use point 0.16 m from the recess's blocker, so the line meets it and
        // the prompt never shows from the side the panel faces. Reloaded's own clearance starts a
        // panel's line past that first step; a panel with a clear use point is unchanged.)
        if self.panel {
            return Self::panel_sight_clear(self.reach, dir, length, |origin, dir, max| ray_hit_past(origin, dir, max, &own));
        }
        ray_hit_past(self.reach, dir, length, &own).is_none()
    }

    /// Whether a wall panel's line is clear: when its first `PANEL_LINE_CLEARANCE` is blocked, cast
    /// from there on, so a panel set a few centimetres into its surround can be used from the side it
    /// faces (Reloaded's own; e01's h_066a5235). A clear first step casts the full line.
    fn panel_sight_clear(reach: Vec3, dir: Vec3, length: f32, ray: impl Fn(Vec3, Vec3, f32) -> Option<f32>) -> bool {
        if length > PANEL_LINE_CLEARANCE && ray(reach, dir, PANEL_LINE_CLEARANCE).is_some() {
            let start = reach + dir * PANEL_LINE_CLEARANCE;
            return ray(start, dir, length - PANEL_LINE_CLEARANCE).is_none();
        }
        ray(reach, dir, length).is_none()
    }

    /// Where the target ring goes for the character at `at`: the button, or for a hummer (#554) the point of its hull nearest the
    /// character at the door's height, where it is now (`Vehicle::approach`).
    fn ring_at(&self, at: Vec3) -> Vec3 {
        match &self.vehicle {
            Some(v) if self.craft == vehicles::Craft::Chopper && v.arch != super::chopper::TRANSPORT && !v.hanging() =>
                super::chopper_board::step_ring(v.place()),
            Some(v) => v.approach(v.place(), at).0,
            None => self.button,
        }
    }

    /// The line `sees` casts from the use point to the character at `at`: its direction and length,
    /// and the placed objects whose collision it passes (a placed turret's own, and its stand's). A console's runs to
    /// the position itself; a placed turret's ends `TURRET_LINE_SLACK` short of it.
    fn use_line(&self, at: Vec3) -> (Vec3, f32, Vec<u32>) {
        let to = at - self.reach;
        match self.turret {
            Some(t) => (to.normalize_or_zero(), (to.length() - TURRET_LINE_SLACK).max(0.0), [Some(t.object), t.stand].into_iter().flatten().map(|o| o as u32).collect()),
            None => (to.normalize_or_zero(), to.length(), vec![]),
        }
    }

    /// The usable of a turret the map editor placed (#538), standing at `origin`: the demo's own,
    /// as the game puts a turret's take-over on a console beside it (play_turret_control.rs): the
    /// prompt "Hold [X] to activate Turret." of any usable object (its display name, the type's
    /// h_1dd3a49d: `label`) with the ring and the use point PIVOT_UP over its root (the point its
    /// own view's pivot is at, 0x22a610: `place_view`), reachable from any side (no facing), held
    /// `HOLD` as a console is; the completed hold asks for the take-over of the turret `name` (its
    /// `Turret::name`), `object` being its `Turret::object` and `breakable` its `Turret::breakable`.
    pub(super) fn of_turret(turret: TurretUse, label: String, origin: Vec3, pivot_up: f32) -> Usable {
        let point = origin + Vec3::Y * pivot_up;
        Usable { name: turret.name, panel: false, label, signal: 0, data: 0, button: point, reach: point, facing: None, home: [point; 2], action: 1, opens: vec![], used: false,
                 hold: HOLD, special: None, turret: Some(turret), vehicle: None, craft: default() }
    }

    /// The usable of a hummer (#554, play_vehicles.rs), the demo's own as a placed turret's is: the prompt `vehicles::PROMPT` after "Hold [X]", the
    /// 0.3 s hold of a console, the ring and the reach measured from the hull where it is now (`in_front`, `ring_at`), reachable from any side
    /// (no facing); the completed hold asks for the ride (`Usables::take_rides`, play_vehicles.rs `control`).
    pub(super) fn of_vehicle(v: vehicles::Vehicle) -> Usable {
        let at = v.rest.w_axis.truncate() + Vec3::Y * vehicles::DOOR_UP;
        Usable { name: v.name, panel: false, label: vehicles::LABEL.to_string(), signal: 0, data: 0, button: at, reach: at, facing: None, home: [at; 2], action: 1, opens: vec![],
                 used: false, hold: HOLD, special: None, turret: None, vehicle: Some(v), craft: vehicles::Craft::Hummer }
    }

    /// The usable of a chopper (#562, play_chopper.rs): the console's hold at the ladder (the hull when hanging), its
    /// prompt `chopper::PROMPT` ("Hold [X] to fly the chopper.") and its label `chopper::LABEL`, Reloaded's own English.
    pub(super) fn of_chopper(v: vehicles::Vehicle) -> Usable {
        Usable { label: super::chopper::LABEL.to_string(), craft: vehicles::Craft::Chopper, ..Usable::of_vehicle(v) }
    }

    /// The usable of a switch beside a door the map editor placed (#725, play_door_switches.rs), which goes by
    /// `name` and is called `label` in its prompt, its button and its use point where the switch hangs: as a
    /// level makes them of its own (`Usable::new`), a wall panel (`special` None: held PANEL_HOLD, its
    /// USE_OBJECT the door's to take) or a special use's object (m08_b's red panel: its special action,
    /// held HOLD).
    pub(super) fn of_switch(name: u32, label: &str, special: Option<&SpecialAction>, button: Vec3, reach: Vec3) -> Usable {
        let object = special.map(|s| special_use::Object::new(name, s, reach, Some(reach), button, label));
        Usable { name, panel: special.is_none(), label: label.to_string(), signal: bf_viewer::bf::triggers::sig::USE_OBJECT, data: -1, button, reach,
                 facing: Vec3::new(reach.x - button.x, 0.0, reach.z - button.z).try_normalize(), home: [button, reach],
                 action: if special.is_some() { RACT_SPECIAL_USE } else { 1 }, opens: vec![], used: false,
                 hold: if special.is_some() { HOLD } else { PANEL_HOLD }, special: object, turret: None, vehicle: None, craft: default() }
    }

    /// Whether it's offered at all: its reticule-action is 1, or 6 with a special use's fields (#145),
    /// and a panel not used and not already opening what it opens (the demo's rule for the panels);
    /// a placed turret's (#538) while the turret is neither dead nor gone, as a console goes dead
    /// with its turret (a level's property trigger sets its reticule-action to 0 at the turret's
    /// DESTROYED: the module notes).
    fn offered(&self, doors: Option<&Doors>) -> bool {
        (self.action == 1 || (self.action == RACT_SPECIAL_USE && self.special.is_some()))
            && !(self.panel && (self.used || (!self.opens.is_empty() && doors.is_some_and(|d| self.opens.iter().all(|&i| d.list[i].opening())))))
            && self.turret.is_none_or(|t| world::arena().is_some_and(|a| !a.is_dead(t.breakable) && !a.is_gone(t.breakable)))
            && self.vehicle.as_ref().is_none_or(|v| v.usable())
    }

    /// Its special use's object while its reticule-action is still 6 (#145).
    fn special(&self) -> Option<&special_use::Object> {
        self.special.as_ref().filter(|_| self.action == RACT_SPECIAL_USE)
    }
}

/// RACT_SPECIAL_USE (the RACT_ table 0x3beb64): a special use's reticule-action (#145).
const RACT_SPECIAL_USE: i64 = 6;

/// The level's usable objects and the use key's hold on the one in reach (`UsePanel` has the
/// prompt, the ring and the target they draw): made by play.rs `setup`, none on the test floor.
#[derive(Resource, Default)]
pub(super) struct Usables {
    list: Vec<Usable>,
    /// X is armed: pressed, and not yet released or used (the player controller's +0xa0 bit 4)
    armed: bool,
    /// X was down last frame
    was_down: bool,
    /// how long X has been held on the target (s)
    held: f32,
    /// the target it had last frame (its place in `list`): kept to KEEP of its distance
    target: Option<usize>,
    /// BF_DOOR_LOG is set
    log: bool,
    /// the placed turrets' take-overs the holds completed since last taken (`take_turrets`), by the
    /// turret's name (#538)
    takes: Vec<u32>,
    /// the hummers the holds completed on since last taken (`take_rides`), by the placement's name (#554)
    rides: Vec<u32>,
    /// the armed mine that is the target (#145: its grenade entity and its special-use object,
    /// play_sentry.rs `object`), for the hold (`activate`); last frame's is the one kept at KEEP
    mine: Option<(Entity, special_use::Object)>,
}

impl Usables {
    /// An empty list: what the flat floor gets when the first turret is put on it (the level's
    /// list is made by `new`), BF_DOOR_LOG logging as `new`'s does.
    pub(super) fn empty() -> Usables {
        Usables { log: std::env::var("BF_DOOR_LOG").is_ok(), ..default() }
    }

    /// X this frame (`down`: the use key held, the character free to act) into the hold's arming (`activate`): its press (down
    /// now, not last frame) arms the hold unless the controlled character's special use runs (`busy`); its release, or a use
    /// running, disarms it.
    fn button(&mut self, down: bool, busy: bool) {
        if down && !self.was_down && !busy {
            self.armed = true;
            self.held = 0.0;
        }
        if !down || busy {
            self.armed = false;
            self.held = 0.0;
        }
        self.was_down = down;
    }

    /// A ride or a turret's session ended this frame (#826, play_vehicles.rs `control`, play_turret_control.rs `control`): X counts
    /// as down last frame, so the use key held now, the E that got the player out among them, arms no hold until it is let go.
    /// Without it the ride's frames, the use key not read (play.rs `read_input`: the parked body takes no press), left X up, and the
    /// E held on past the use's hold (HOLD, 0.3 s) got the player straight back into the hummer whose prompt stands beside him, or
    /// took the placed turret over again. Reloaded's own rule, as the get-out by E is (the game gets out by A, which uses nothing).
    pub(super) fn hold_over(&mut self) {
        (self.was_down, self.armed, self.held) = (true, false, 0.0);
    }

    /// The usable `x` joins the list (a turret the map editor placed, `Usable::of_turret`, #538; a hummer or a chopper it placed,
    /// `Usable::of_vehicle` and `Usable::of_chopper`, #662, #824); BF_DOOR_LOG lists it. A level's list is made by `new`; the flat floor has none until a turret
    /// or a vehicle is put on it (`placed_turrets::late_turrets` and `placed_vehicles::late_vehicles` make an `empty` one).
    pub(super) fn add(&mut self, x: Usable) {
        if self.log {
            let what = match (x.vehicle.is_some(), x.craft) {
                (true, vehicles::Craft::Chopper) => "a placed chopper",
                (true, vehicles::Craft::Hummer) => "a placed hummer",
                _ if x.turret.is_some() => "a placed turret",
                _ => "a placed door's switch",
            };
            println!("usable h_{:08x} ({:?}): {what}, use point at {:.1}", x.name, x.label, x.reach);
        }
        self.list.push(x);
    }

    /// The usable of the hummer the map editor placed whose collision is the arena's object `object` (`Vehicle::object`) taken off
    /// the list (#662: the editor's selection deleted it; its undo has the object tool make a new one, with a usable of its own, as
    /// `remove_turret` has a turret's). The tracker's target and hold start afresh, as the places in the list after it have moved. A
    /// level's hummer is never taken off: its deletion parks it under the map (play_editor_select.rs `delete`).
    pub(super) fn remove_vehicle(&mut self, object: usize) {
        let had = self.list.len();
        self.list.retain(|u| u.vehicle.as_ref().is_none_or(|v| v.object != object));
        if self.list.len() < had {
            self.target = None;
            self.held = 0.0;
        }
    }

    /// The switch `x` of a door the map editor placed (`Usable::of_switch`, #725) joins the list, or takes the
    /// place of the one that goes by its name: where it hangs has changed (the editor moved it or its door).
    pub(super) fn set_switch(&mut self, x: Usable) {
        match self.list.iter_mut().find(|u| u.name == x.name) {
            Some(u) => *u = Usable { action: u.action, used: u.used, ..x },
            None => self.add(x),
        }
    }

    /// Whether the switch `name` of a placed door (#725) can be used: its door is shut and still. Its
    /// reticule-action goes to 0 while it can't, as a level's property trigger puts out a console, and back
    /// with it, the panel usable again.
    pub(super) fn offer(&mut self, name: u32, on: bool) {
        for u in self.list.iter_mut().filter(|u| u.name == name && (u.action != 0) != on) {
            u.action = if !on { 0 } else if u.special.is_some() { RACT_SPECIAL_USE } else { 1 };
            u.used = false;
        }
    }

    /// The switch `name` of a placed door (#725) taken off the list: its door isn't opened by it any more, or
    /// is gone. The tracker's target and hold start afresh, as with a turret's (`remove_turret`).
    pub(super) fn remove_switch(&mut self, name: u32) {
        let had = self.list.len();
        self.list.retain(|u| u.name != name);
        if self.list.len() < had {
            self.target = None;
            self.held = 0.0;
        }
    }

    /// The use point of the turret the map editor placed as `name` (`Turret::name`) moved by `by` with
    /// the turret's root (#623: the editor's selection moves or turns it; a turn leaves the point, on the
    /// vertical through the root, where it is): its ring and its reach go with it, so it's taken over
    /// where it now stands.
    pub(super) fn turret_moved(&mut self, name: u32, by: Vec3) {
        for u in self.list.iter_mut().filter(|u| u.turret.is_some_and(|t| t.name == name)) {
            u.button += by;
            u.reach += by;
        }
    }

    /// The usable of the turret the map editor placed as `name` taken off the list (#623: the editor's
    /// selection deleted the turret; its undo has the object tool make a new one, with a usable of its
    /// own). The tracker's target and hold start afresh, as the places in the list after it have moved.
    pub(super) fn remove_turret(&mut self, name: u32) {
        let had = self.list.len();
        self.list.retain(|u| u.turret.is_none_or(|t| t.name != name));
        if self.list.len() < had {
            self.target = None;
            self.held = 0.0;
        }
    }

    /// The placed turrets' take-overs since last taken: the names of the turrets whose usable was
    /// held `HOLD` s (`activate`). play_turret_control.rs `control` makes them
    /// `TurretTake`s, as it does a turret-trigger's.
    pub(super) fn take_turrets(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.takes)
    }

    /// The hummers' rides since last taken: the placement names of the hummers whose usable was held `HOLD` s
    /// (`activate`). play_vehicles.rs `control` takes them over (#554).
    pub(super) fn take_rides(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.rides)
    }

    /// The map's hummers, in the level's order (#554), then those the map editor put down, in the order they were made (#662). Not its
    /// choppers (#562, `choppers`): what reads this is the hummers' own (their damage, wreck and liquids, the editor's selection, the log).
    pub(super) fn vehicles(&self) -> impl Iterator<Item = &vehicles::Vehicle> {
        self.list.iter().filter(|u| u.craft == vehicles::Craft::Hummer).filter_map(|u| u.vehicle.as_ref())
    }

    /// The map's choppers (#562), in the level's order: what gets a cockpit (#985, play_cockpit.rs).
    pub(super) fn choppers(&self) -> impl Iterator<Item = &vehicles::Vehicle> {
        self.list.iter().filter(|u| u.craft == vehicles::Craft::Chopper).filter_map(|u| u.vehicle.as_ref())
    }

    /// The map's vehicles of every craft: its hummers (`vehicles`) and its choppers (#562). What stands in a placed
    /// door's way, or drives up to it (#725, play_placed_doors.rs).
    pub(super) fn crafts(&self) -> impl Iterator<Item = &vehicles::Vehicle> {
        self.list.iter().filter_map(|u| u.vehicle.as_ref())
    }

    /// The hummer placed under `name` (#554).
    pub(super) fn vehicle(&self, name: u32) -> Option<&vehicles::Vehicle> {
        self.vehicles().find(|v| v.name == name)
    }

    /// The vehicle of any craft placed under `name` and what it is (#562): what a completed hold, or BF_TEST_VEHICLE_ENTER with a name, gets
    /// into (play_vehicles.rs `control`).
    pub(super) fn ride(&self, name: u32) -> Option<(&vehicles::Vehicle, vehicles::Craft)> {
        self.list.iter().find_map(|u| u.vehicle.as_ref().filter(|v| v.name == name).map(|v| (v, u.craft)))
    }

    /// The level's console or wall panel `name` (its level object's name, 0 for none) where the map editor's
    /// selection has put its object (#624, play_editor_follow.rs): `by` is the object's move (its placement now
    /// times the inverse of its placement in the level, without scale), and its button and use point are where
    /// the level put them moved by it (`Usable::home`), its facing and a special use's points (#145) with them, so
    /// the prompt, the ring, the reach, the line of sight and a special use's walk go with the object; a deleted
    /// one's are 1000 m under, out of every reach. False when no usable of the level's goes by that name: a placed
    /// turret's moves with `turret_moved`, and a hummer's (#554) is measured from where the hummer is now
    /// (`Vehicle::place`), so the editor's move of a hummer takes its prompt along by itself.
    pub(super) fn level_moved(&mut self, name: u32, by: Mat4) -> bool {
        let mut any = false;
        for u in self.list.iter_mut().filter(|u| name != 0 && u.name == name && u.turret.is_none() && u.vehicle.is_none()) {
            let [button, reach] = u.home.map(|p| by.transform_point3(p));
            (u.button, u.reach) = (button, reach);
            u.facing = u.facing.and_then(|_| Vec3::new(reach.x - button.x, 0.0, reach.z - button.z).try_normalize());
            if let Some(s) = u.special.as_mut() {
                (s.point, s.button) = (reach, button);
            }
            any = true;
        }
        any
    }

    /// The level's usable objects, in the file's order (`Level::buttons`), listed by BF_DOOR_LOG, then its
    /// hummers (`vehicles::of_level`, #554) and its choppers (`chopper::of_level`, #562); `doors` are the level's, for the doors each
    /// one's signal reaches.
    pub(super) fn new(level: &Level, game: &Game, doors: &[DoorState]) -> Usables {
        let log = std::env::var("BF_DOOR_LOG").is_ok();
        let mut list: Vec<Usable> = level.buttons.iter().map(|b| Usable::new(b, level, game, doors, log)).collect();
        list.extend(vehicles::of_level(level, game).into_iter().map(Usable::of_vehicle));
        list.extend(super::chopper::of_level(level, game).into_iter().map(Usable::of_chopper));
        Usables { list, log, ..default() }
    }

    /// The candidate the tracker keeps for a character at `at` (its position, the hips) with the aim
    /// heading `look`: of those offered (`Usable::offered`) in reach and in front (`Usable::in_front`,
    /// the target it has at KEEP) with a clear line (`sees`), the one most in front (FUN_000bf2f0's
    /// caller 0xbf110 keeps the lowest 1 - dot): its place in `list` and its dot. The first of two
    /// as far in front wins.
    fn pick(&self, at: Vec3, look: Vec2, doors: Option<&Doors>, sees: impl Fn(&Usable) -> bool) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, x) in self.list.iter().enumerate() {
            if !x.offered(doors) {
                continue;
            }
            let Some(dot) = x.in_front(at, look, self.target == Some(i)) else { continue };
            if best.is_some_and(|b| b.1 >= dot) || !sees(x) {
                continue;
            }
            best = Some((i, dot));
        }
        best
    }
}

/// The keyboard's use key (#262): E, the game's X (play.rs `read_input` reads it held, as the use's hold).
/// Reloaded's own: the game has no keyboard.
pub(super) const USE_KEY: KeyCode = KeyCode::KeyE;

/// The use key held (`USE_KEY`, E) for play.rs `read_input` (#835): down, and its hold begun by a press of the
/// key itself, not by the OS's key repeat (`repeat_hold`). Squad Command's Move To cursor takes its E and lets it
/// go while it is still down (play_squad_menu.rs `read_buttons`), and bevy 0.16 takes the OS's next repeat of a
/// key let go so for a press (play_vehicles.rs `repeated`), so the E that accepted an order, held on, came back
/// down about half a second later and the use's press edge (`Usables::button`, play_weapon_pickups.rs
/// `Guns::button`) armed a hold the player never pressed for: a console, a hummer's ride or a placed turret taken
/// 0.3 s on, or a gun lying in front swapped. A hold the repeat began is no use key until E is let go, and a press
/// after that is one. The player controller arms X only while it reads up (0x1332a0 at 0x134b4e), and an E kept
/// down since the cursor's accept never went up; the get-out reads E's press by the same rule (play_vehicles.rs
/// `GetOut::key`, #826's review). A lost window focus lets go of every key the same way (bevy_winit releases
/// them, and one still down comes back at the OS's repeat), so an E held across an alt-tab is no use key either
/// until let go. A hook's press straight into `ButtonInput` (BF_TEST_KEYS) has no event and counts as a press;
/// BF_TEST_USE is read apart (play.rs). Read once a frame, at the top of `read_input`, before it returns
/// anywhere: its reader takes the frame's events, and a frame left unread would hand them to the next.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct UseKey<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    /// the frame's key events, for their `repeat` (play_vehicles.rs `repeated`)
    events: EventReader<'w, 's, KeyboardInput>,
    /// E is down by the OS's key repeat alone: from the frame a repeat pressed it until it is let go (`repeat_hold`)
    by_repeat: Local<'s, bool>,
}

impl UseKey<'_, '_> {
    /// Whether the use key is held this frame by a press of its own (see `UseKey`).
    pub(super) fn held(&mut self) -> bool {
        let repeat = super::vehicles::repeated(self.events.read(), USE_KEY);
        let down = self.keys.pressed(USE_KEY);
        *self.by_repeat = repeat_hold(*self.by_repeat, down, self.keys.just_pressed(USE_KEY), repeat);
        down && !*self.by_repeat
    }
}

/// Whether a key's hold is the OS's key repeat's (`UseKey`, #835), from last frame's answer (`was`), whether the key is
/// down this frame (`down`), went down this frame (`pressed`: `ButtonInput::just_pressed`) and was pressed by a repeat
/// alone in its frame's events (`repeat`: play_vehicles.rs `repeated`). Let go, it is no longer; gone down by a repeat
/// alone, it is; gone down by a press of its own or a hook's, it isn't; held on, it stays what it was.
fn repeat_hold(was: bool, down: bool, pressed: bool, repeat: bool) -> bool {
    down && if pressed { repeat } else { was }
}

/// The use tracker's frame for the panels and consoles, then the hold: the target (and with it the
/// prompt, the ring's point and the ring's colour) before the lying guns' (`use_target`, which a
/// gun more in front takes the frame from), the hold after it.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, target.after(doors).before(super::weapon_pickups::use_target).before(update_player).run_if(in_state(AppState::Playing)))
        .add_systems(Update, activate.after(super::weapon_pickups::use_target).before(update_player).run_if(in_state(AppState::Playing)));
}

/// Whether an armed mine whose special-use object is `o` is in reach and in front of the character at
/// `at` with the aim heading `look`, and how far in front (#145: FUN_000bf2f0 on a mine, whose model
/// h_075885e5 has no use point or button, so everything is measured to its node, `o.point`): within
/// HEIGHT up or down and REACH across (the target it has at KEEP of its distance, `held`), from any
/// side (FUN_000bf1e0's facing test needs both hardpoints), the flat way to it within 60 degrees of
/// the aim's flat heading (the dot at least FRONT; no looser dot for the target it has:
/// todo/145-tex-disarm answers Q4), without the sight line (`mine_seen`).
fn mine_in_front(o: &special_use::Object, at: Vec3, look: Vec2, held: bool) -> Option<f32> {
    let to = Vec2::new(o.point.x - at.x, o.point.z - at.z);
    if (o.point.y - at.y).abs() > HEIGHT || to.length() * if held { KEEP } else { 1.0 } > REACH {
        return None;
    }
    let dot = if to.length() > 1e-4 { to.normalize().dot(look) } else { 1.0 };
    (dot >= FRONT).then_some(dot)
}

/// Whether the line from a mine's node `point` to the character at `at` is clear (FUN_000de330 from
/// FUN_0015a500's point, as `Usable::sees`): the level's collision alone.
fn mine_seen(point: Vec3, at: Vec3) -> bool {
    let to = at - point;
    ray_hit(point, to.normalize_or_zero(), to.length()).is_none()
}

/// Each frame after `doors` (which clears the prompt): the property triggers' OPERATEs since last
/// frame taken (an object whose reticule-action they set to 0 is no longer a candidate), then the
/// candidate most in front of the controlled character (see the module notes) is its target, with
/// the prompt "Hold [X] to activate %s." and the ring on its button. Not scoped, in a cutscene,
/// dead, or while a gun's pickup is under way (FUN_000a9910: the character using something). A
/// special use's object has its own prompt and ring colour (`special_use::case`, #145), and while the
/// controlled character's own special use has it, it stays the target (take01 3.0 s: the ring on the
/// console while she turns away from it, no prompt until the countdown's cancel line). The armed
/// mines are special-use objects too (#145, play_sentry.rs `object`: `mine_in_front`, `mine_seen`),
/// against the usables by how far in front (0xbf110 keeps the lowest 1 - dot; a usable wins a tie).
#[allow(clippy::too_many_arguments)]
fn target(usables: Option<ResMut<Usables>>, mut tr: ResMut<triggers::Triggers>, player: Res<Player>, squad: Res<Squad>, game: Res<GameData>,
          doors: Option<Res<Doors>>, mut use_panel: ResMut<UsePanel>, kits: Option<Res<GrenadeKits>>,
          mines: Query<(Entity, &Grenade, &sentry::Mine, &Transform)>) {
    let Some(mut usables) = usables else { return };
    let u = &mut *usables;
    for r in tr.take_reticules() {
        if let Some(x) = u.list.iter_mut().find(|x| x.name == r.object) {
            if u.log {
                println!("t {:.2}: {} h_{:08x}'s reticule-action {} -> {} (property trigger h_{:08x})", player.sim_time, if x.panel { "panel" } else { "console" }, x.name,
                         x.action, r.action, r.trigger);
            }
            x.action = r.action;
        }
    }
    let offered = !player.dead && player.loaded.is_some() && !script::blocks_input(&player) && player.scope < 0.5
        && player.gun_use.as_ref().is_none_or(|g| !g.using());
    // (the controlled character's own special use: its object, as long as the use has it, #145; a
    // mine's by its grenade)
    let own = player.special.as_ref().filter(|s| s.linked() && !player.dead).map(|s| &s.object);
    let using = own.filter(|o| o.item.is_none()).and_then(|o| u.list.iter().position(|x| x.name == o.name));
    let using_mine = own.and_then(|o| o.item).map(|i| i.0);
    let (at, look) = (player.position, Vec2::new(-player.cam_yaw.sin(), -player.cam_yaw.cos()));
    let best = match using {
        Some(i) => Some((i, 1.0)),
        // (from the end clip on the tracker is free again: take04 7.900, the prompt back 0.05 s into it)
        None if offered && using_mine.is_none() => u.pick(at, look, doors.as_deref(), |x| x.sees(at)),
        None => None,
    };
    // the armed mines (#145): the one the use has, else the one most in front
    let held = u.mine.as_ref().map(|m| m.0);
    let object = |(e, g, m, t): (Entity, &Grenade, &sentry::Mine, &Transform)| kits.as_deref().and_then(|k| sentry::object(e, g, m, t, k));
    let mine = match using_mine {
        Some(e) => mines.get(e).ok().and_then(&object).map(|o| (e, o, 1.0)),
        None if using.is_none() && offered => mines.iter().filter_map(|q| Some((q.0, object(q)?)))
            .filter_map(|(e, o)| Some((e, mine_in_front(&o, at, look, held == Some(e))?, o)))
            .fold(None, |best: Option<(Entity, special_use::Object, f32)>, (e, dot, o)| {
                if best.as_ref().is_some_and(|b| b.2 >= dot) || !mine_seen(o.point, at) { best } else { Some((e, o, dot)) }
            }),
        None => None,
    };
    let (best, mine) = match (best, mine) {
        (Some(b), Some(m)) if m.2 > b.1 => (None, Some(m)),
        (b, m) => (b, if b.is_some() { None } else { m }),
    };
    if u.log && (best.map(|b| b.0), mine.as_ref().map(|m| m.0)) != (u.target, held) {
        match (best, mine.as_ref()) {
            (Some((i, dot)), _) => println!("t {:.2}: use target {} h_{:08x} ({:?}) at {:.2}, dot {dot:.2}", player.sim_time,
                                            if u.list[i].panel { "panel" } else { "console" }, u.list[i].name, u.list[i].label, u.list[i].button),
            (None, Some((e, o, dot))) => println!("t {:.2}: use target mine {e} h_{:08x} ({:?}) at {:.2}, dot {dot:.2}", player.sim_time, o.name, o.label, o.point),
            (None, None) => println!("t {:.2}: no use target", player.sim_time),
        }
    }
    u.target = best.map(|b| b.0);
    u.mine = mine.as_ref().map(|m| (m.0, m.1.clone()));
    if let Some((e, o, _)) = mine {
        // (a mine's: by who can disarm it, FUN_000aa600's RACT 6 cases and the ring's update 0xa9bf0;
        // the ring on its node)
        let case = special_use::case(&player, &squad.0, &o);
        use_panel.prompt = special_use::prompt(case, &o, &squad.0, &game.0);
        use_panel.ring.colour = special_use::ring_colour(case);
        use_panel.target = Some(o.button);
        use_panel.target_id = e.to_bits();
    }
    if let Some((i, _)) = best {
        let x = &u.list[i];
        match x.special() {
            // (a special use's: by who can do its action, FUN_000aa600's RACT 6 cases and the ring's
            // update 0xa9bf0)
            Some(o) => {
                let case = special_use::case(&player, &squad.0, o);
                use_panel.prompt = special_use::prompt(case, o, &squad.0, &game.0);
                use_panel.ring.colour = special_use::ring_colour(case);
            }
            // (a hummer's: "Hold [X] to drive the hummer.", Reloaded's own words, #554; a chopper's "Hold [X] to fly the chopper.", #562)
            None if x.vehicle.is_some() => {
                let text = if x.craft == vehicles::Craft::Chopper {
                    // (#973: the transport's ladder: "Hold [X] to climb."; the chopper's own: "to fly the chopper.")
                    if x.vehicle.as_ref().is_some_and(|v| v.arch == super::chopper::TRANSPORT) { super::chopper::CLIMB } else { super::chopper::PROMPT }
                } else { vehicles::PROMPT };
                use_panel.prompt = Some(Prompt::Special { glyph: true, text: text.to_string() });
                use_panel.ring.colour = RingColour::Usable;
            }
            None => {
                use_panel.prompt = Some(Prompt::Activate(x.label.clone()));
                use_panel.ring.colour = RingColour::Usable;
            }
        }
        use_panel.target = Some(x.ring_at(at));
        use_panel.target_id = i as u64 + 1;
    }
}

/// Each frame after the guns' target: X's press arms the hold, its release or a use disarms it;
/// held HOLD s on a target that's still a usable's (a gun more in front took the frame, else) the
/// object is used: a panel's signal and data, or a console's USE_OBJECT and -1, go to the
/// triggers listening to it, the character as the subject (play_triggers.rs `run` delivers them
/// next frame). A panel is then used up for the demo's rule. A special use's object (#145) starts
/// the controlled character's use when it has the action, else orders the member who has it, else
/// nothing (no message: spec §1 line 1); while the controlled character's special use runs X is
/// the use's (its cancel, play_special_use.rs `step`) and arms nothing here.
fn activate(usables: Option<ResMut<Usables>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, time: Res<Time>, mut use_panel: ResMut<UsePanel>,
            mut events: ResMut<triggers::TriggerEvents>) {
    let Some(mut usables) = usables else { return };
    let u = &mut *usables;
    // (the demo's simplification, #208: with the skill saying the character isn't free to act,
    // `skills::lets_act`, the Wrath of Garner on or Flint's targeting, no hold arms. The game
    // doesn't gate the hold: the use update FUN_00120290 asks FUN_00117210 at 0x1207b9 only after
    // the hold has completed, and a refused use stays pending while char+0x620 is above 0, else it
    // is cancelled (0x12094c-0x12098c): it defers or cancels the completed use. Not filmed: #200's
    // shot S1)
    let down = player.use_held && super::skills::lets_act(&player);
    // (the player controller's use branch takes X while a use runs, 0x134236: no press arms then, and
    // X held through the use's end arms nothing after it; #145. The demo's: the end clip counts as
    // the use, so a hold during it does nothing, unfilmed)
    let busy = player.special.is_some();
    u.button(down, busy);
    // (the target id is a panel's or console's place + 1; a gun's and a mine's is its entity's bits)
    let id = use_panel.target_id;
    let mine = u.mine.as_ref().filter(|m| m.0.to_bits() == id).map(|m| m.1.clone());
    let usable = (id >= 1 && id <= u.list.len() as u64).then(|| id as usize - 1);
    if mine.is_none() && usable.is_none() {
        u.held = 0.0;
        return;
    }
    if !u.armed {
        return;
    }
    u.held += frame_dt(&time);
    use_panel.held = u.held;
    if u.held < usable.map_or(HOLD, |i| u.list[i].hold) {
        return;
    }
    (u.armed, u.held, use_panel.held) = (false, 0.0, 0.0);
    // an armed mine (#145): the disarm, as a special use's object's (Tex alone; nobody is ordered to
    // one, `special_use::case`)
    if let Some(o) = mine {
        let case = special_use::case(&player, &squad.0, &o);
        if u.log {
            println!("t {:.2}: mine h_{:08x} ({:?}) held: {case:?}", player.sim_time, o.name, o.label);
        }
        match case {
            special_use::Case::Own => special_use::start(&mut player, o, true),
            special_use::Case::Order(k) => special_use::order(&mut player, &mut squad.0[k], o),
            _ => {}
        }
        return;
    }
    let Some(i) = usable else { return };
    let x = &mut u.list[i];
    // a special use's object: the use or the order (FUN_000a9710 -> the object's +0x140 with the
    // action, else GOAL_SPECIAL on the member who has it; #145)
    if let Some(o) = x.special() {
        let case = special_use::case(&player, &squad.0, o);
        if u.log {
            println!("t {:.2}: special use h_{:08x} ({:?}) held: {case:?}", player.sim_time, x.name, x.label);
        }
        match case {
            special_use::Case::Own => special_use::start(&mut player, o.clone(), true),
            special_use::Case::Order(k) => special_use::order(&mut player, &mut squad.0[k], o.clone()),
            _ => {}
        }
        return;
    }
    // a turret the map editor placed (#538): the take-over, asked of play_turret_control.rs as a
    // turret-trigger's OPERATE asks it (the demo's: the game's turrets are taken from a console)
    if let Some(t) = x.turret {
        u.takes.push(t.name);
        if u.log {
            println!("t {:.2}: placed turret h_{:08x} ({:?}) held: the player takes it over", player.sim_time, t.name, x.label);
        }
        return;
    }
    // a hummer (#554): the ride, asked of play_vehicles.rs as the placed turret's take-over is (the demo's own: the game has no vehicle)
    if x.vehicle.is_some() {
        u.rides.push(x.name);
        if u.log {
            println!("t {:.2}: {} h_{:08x} held: the player gets in", player.sim_time, x.craft.word(), x.name);
        }
        return;
    }
    // its event to its listeners (0x163060 for a panel: its signal and data; FUN_00158140 for a
    // console: USE_OBJECT, -1), the user as the subject
    events.0.push(triggers::ObjectEvent { from: x.name, signal: x.signal, subject: player.trigger_name, data: x.data });
    if x.panel {
        x.used = true;
    }
    if u.log {
        println!("t {:.2}: {} h_{:08x} ({:?}) used: {} {} to its listeners", player.sim_time, if x.panel { "panel" } else { "console" }, x.name, x.label,
                 bf_viewer::bf::triggers::sig::name(x.signal), if x.data == -1 { String::new() } else { format!("[data {}]", x.data) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// e34's console h_09da26aa as the level places it (decompiled/xml/e34/levels-e34.xml): its
    /// transform, and its archetype h_08e82f12's hardpoints (objects-e34.xml): the button at
    /// (-0.497, 1.223, 0), the use point at (-1.027, 1.252, 0.0002), in front of it (its -x).
    fn e34_console() -> Usable {
        let m = bf_viewer::bf::level::transform(&[-0.409923, 0.0, -0.912121, 0.0, 1.0, 0.0, 0.912121, 0.0, -0.409923, -34.49934, 33.61102, 28.17535]).unwrap();
        let (button, reach) = (m.transform_point3(Vec3::new(-0.497337, 1.223195, 0.0)), m.transform_point3(Vec3::new(-1.027083, 1.252068, 0.000182)));
        Usable { name: 1, panel: false, label: "console".into(), signal: 14, data: -1, button, reach,
                 facing: Vec3::new(reach.x - button.x, 0.0, reach.z - button.z).try_normalize(), home: [button, reach], action: 1, opens: vec![], used: false,
                 hold: HOLD, special: None, turret: None, vehicle: None, craft: default() }
    }

    /// The aim heading of a camera yaw (play.rs `doors`' own: -sin, -cos across).
    fn look(yaw: f32) -> Vec2 {
        Vec2::new(-yaw.sin(), -yaw.cos())
    }

    /// take01 and take04: Tex walks up to e34's console from (-33.3, 23.7) toward it (bearing 105
    /// degrees: the camera looks +z, yaw pi), the prompt shows from video 1.70 s at (-33.68,
    /// 25.18), 3.2 m from the console's origin, and not at z 24.4 (3.9 m). The use point (the
    /// hardpoint 1.03 m in front of the origin) is 2.1 m and 2.84 m away across: REACH 2.5 splits
    /// them. The hips are 1.05 m over the floor (the demo's `GROUND`).
    #[test]
    fn the_prompt_shows_from_three_metres_off() {
        let c = e34_console();
        let hips = |x: f32, z: f32| Vec3::new(x, 33.62 + 1.05, z);
        let aim = look(std::f32::consts::PI);
        assert!(c.in_front(hips(-33.68, 25.18), aim, false).is_some());
        assert!(c.in_front(hips(-33.30, 24.40), aim, false).is_none());
        // the target it has is kept a while longer (KEEP: out to 2.5 / 0.7 = 3.6 m across)
        assert!(c.in_front(hips(-33.30, 24.40), aim, true).is_some());
        // 2 m from it (take05: the whole time Tex stands there, z 26.9-28.0)
        assert!(c.in_front(hips(-33.28, 26.9), aim, false).is_some());
    }

    /// The object faces its -x: from behind it (the other side of the console) it's no target,
    /// nor with the aim turned away (the way to the button under 60 degrees off the heading) or
    /// from a floor 2 m up.
    #[test]
    fn it_is_used_from_in_front_looking_at_it() {
        let c = e34_console();
        let aim = look(std::f32::consts::PI);
        // (behind: through the console to z 30.5)
        assert!(c.in_front(Vec3::new(-35.0, 34.7, 30.5), look(0.0), false).is_none());
        // looking 90 degrees to the side
        assert!(c.in_front(Vec3::new(-33.68, 34.67, 25.6), look(std::f32::consts::FRAC_PI_2), false).is_none());
        // 1 m off the heading is 25 degrees: still a target
        assert!(c.in_front(Vec3::new(-33.0, 34.67, 25.6), aim, false).is_some());
        // on a floor 2 m up
        assert!(c.in_front(Vec3::new(-33.68, 36.7, 25.6), aim, false).is_none());
    }

    /// Of two usables in reach the one more in front is the target (the tracker keeps the lowest
    /// 1 - dot), a dead one (reticule-action 0) is passed over, a blocked line passes one over,
    /// and the target it has is kept to 3.6 m across.
    #[test]
    fn the_one_most_in_front_wins() {
        let a = e34_console();
        // (the same console 1.5 m along x: the character stands 2 m in front of both)
        let mut b = e34_console();
        (b.name, b.button.x, b.reach.x) = (2, b.button.x + 1.5, b.reach.x + 1.5);
        let list = vec![a, b];
        let mut usables = Usables { list, ..default() };
        let at = Vec3::new(-33.2, 34.67, 25.6);
        let towards = |u: &Usable| Vec2::new(u.button.x - at.x, u.button.z - at.z).normalize();
        let (aim_a, aim_b) = (towards(&usables.list[0]), towards(&usables.list[1]));
        assert_eq!(usables.pick(at, aim_a, None, |_| true).map(|p| p.0), Some(0));
        assert_eq!(usables.pick(at, aim_b, None, |_| true).map(|p| p.0), Some(1));
        // a dead one is passed over, a blocked one too
        usables.list[0].action = 0;
        assert_eq!(usables.pick(at, aim_a, None, |_| true).map(|p| p.0), Some(1));
        usables.list[0].action = 1;
        assert_eq!(usables.pick(at, aim_a, None, |u| u.name != 1).map(|p| p.0), Some(1));
        // nothing in front of an aim turned away
        assert_eq!(usables.pick(at, -aim_a, None, |_| true), None);
    }

    /// A console whose reticule-action a property trigger set to 0 isn't offered; a panel used, or
    /// whose doors are all opening, isn't either (the demo's rule).
    #[test]
    fn a_console_is_offered_until_its_reticule_action_goes() {
        let mut c = e34_console();
        assert!(c.offered(None));
        c.action = 0;
        assert!(!c.offered(None));
        let mut p = e34_console();
        p.panel = true;
        assert!(p.offered(None));
        p.used = true;
        assert!(!p.offered(None));
    }

    /// #538's review: a placed turret's use line on the flat floor. It runs from the use point, 1 m over
    /// the turret's root and inside its collision, to the character's position: its pelvis, `-GROUND`
    /// (1.05 m) over the floor it stands on, a metre above the ground. 20,000 turrets and standing characters
    /// at scattered places (`ray_past_object` on a flat arena with nothing else in it): no line meets
    /// anything, which needs no margin. The margin (`TURRET_LINE_SLACK`, the demo's own) is guarded at ground
    /// level, by the same places with the position put on the ground itself, which no character's is: ended
    /// exactly there, 1,449 of the 20,000 lines met the ground by rounding (about 7 in 100); with the margin none
    /// do. A console's line is as it was: to the position, passing no object.
    #[test]
    fn a_placed_turrets_use_line_keeps_clear_of_the_flat_floor() {
        // the flat floor's ground (`GROUND`: play.rs `floor_y` gives it where there is no other floor): the
        // turrets' roots and a character's feet are on it
        let floor = GROUND;
        let arena = world::Arena::flat(floor);
        let mut seed = 12345u32;
        let mut next = |lo: f32, hi: f32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            lo + (hi - lo) * (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        let (mut standing, mut on_ground) = (0, 0);
        for _ in 0..20_000 {
            let root = Vec3::new(next(-3.0, 3.0), floor, next(-40.0, 40.0));
            let turret = Usable::of_turret(TurretUse { name: 1, object: 3, breakable: 0, stand: None }, "Turret".into(), root, 1.0);
            let (x, z) = (next(-3.0, 3.0), next(-40.0, 40.0));
            // the same place twice: the pelvis of a character standing on the floor there (the feet's height
            // less GROUND, as play.rs sets `position`), and the ground itself
            for (y, blocked) in [(floor - GROUND, &mut standing), (floor, &mut on_ground)] {
                let (dir, length, own) = turret.use_line(Vec3::new(x, y, z));
                assert_eq!(own, [3]);
                *blocked += arena.ray_past_object(turret.reach, dir, length, 3).is_some() as u32;
            }
        }
        assert_eq!(standing, 0, "lines to a standing character that the floor stopped");
        assert_eq!(on_ground, 0, "lines to a point on the ground that the floor stopped");
        let (c, at) = (e34_console(), Vec3::new(-33.2, 34.67, 25.6));
        let (_, length, own) = c.use_line(at);
        assert_eq!((own, length), (vec![], (at - c.reach).length()));
    }

    /// #623: the editor's selection moves a placed turret 20 m: its usable's ring and use point go with it,
    /// and no other usable moves (a console, another turret). Deleted, its usable leaves the list and the
    /// tracker's target and hold start afresh; a name no turret has changes nothing.
    #[test]
    fn a_placed_turrets_usable_moves_and_goes_with_it() {
        let root = Vec3::new(0.0, GROUND, -6.0);
        let turret = |name: u32| Usable::of_turret(TurretUse { name, object: name as usize, breakable: 0, stand: None }, "Turret".into(), root, 1.0);
        let mut usables = Usables { list: vec![e34_console(), turret(7), turret(8)], target: Some(2), held: 0.2, ..default() };
        let console = usables.list[0].reach;
        usables.turret_moved(7, Vec3::new(20.0, 0.0, 0.0));
        assert_eq!((usables.list[1].reach, usables.list[1].button), (root + Vec3::new(20.0, 1.0, 0.0), root + Vec3::new(20.0, 1.0, 0.0)));
        assert_eq!((usables.list[0].reach, usables.list[2].reach), (console, root + Vec3::Y));
        usables.remove_turret(9);
        assert_eq!((usables.list.len(), usables.target), (3, Some(2)));
        usables.remove_turret(7);
        assert_eq!(usables.list.iter().map(|u| u.name).collect::<Vec<_>>(), [1, 8]);
        assert_eq!((usables.target, usables.held), (None, 0.0));
    }

    /// #624: a level's console moved by the map editor's selection (6 m east and a quarter turn to the left)
    /// has its button and use point where the level put them moved so, its facing turned with them, a special
    /// use's points with them; a second move goes from the level's places, not the last move's; a placed
    /// turret's usable and a name no console has don't move.
    #[test]
    fn a_level_consoles_use_point_moves_with_it() {
        let root = Vec3::new(0.0, GROUND, -6.0);
        let turret = Usable::of_turret(TurretUse { name: 1, object: 1, breakable: 0, stand: None }, "Turret".into(), root, 1.0);
        let mut usables = Usables { list: vec![e34_console(), turret], ..default() };
        let special = bf_viewer::bf::level::SpecialAction { action: 1, time: 5.0, low: false };
        let (button, reach) = (usables.list[0].button, usables.list[0].reach);
        usables.list[0].special = Some(special_use::Object::new(1, &special, Vec3::ZERO, Some(reach), button, "console"));
        let facing = usables.list[0].facing.unwrap();
        // (about the console's origin: its placement's position)
        let origin = Vec3::new(-34.49934, 33.61102, 28.17535);
        let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let to = |x: f32| Mat4::from_rotation_translation(turn, origin + Vec3::X * x) * Mat4::from_translation(-origin);
        assert!(usables.level_moved(1, to(3.0)));
        assert!(usables.level_moved(1, to(6.0)));
        let c = &usables.list[0];
        let (b, r) = (origin + Vec3::X * 6.0 + turn * (button - origin), origin + Vec3::X * 6.0 + turn * (reach - origin));
        assert!(c.button.distance(b) < 1e-4 && c.reach.distance(r) < 1e-4, "{} {}", c.button, c.reach);
        assert!(c.facing.unwrap().distance(turn * facing) < 1e-5);
        let s = c.special.as_ref().unwrap();
        assert_eq!((s.point, s.button), (c.reach, c.button));
        let now = (c.button, c.reach);
        assert_eq!((usables.list[1].button, usables.list[1].reach), (root + Vec3::Y, root + Vec3::Y));
        assert!(!usables.level_moved(9, to(1.0)) && !usables.level_moved(0, to(1.0)));
        assert_eq!((usables.list[0].button, usables.list[0].reach), now);
    }

    /// e01's first gate panel h_066a5235: its use point is 0.16 m from the blocker of its recess.
    /// Reloaded's own clearance starts the line past a blocker in its first 0.25 m; a blocker
    /// farther along still stops it, and a clear line is the full cast.
    #[test]
    fn a_panels_first_step_into_its_surround_is_passed() {
        let (reach, dir) = (Vec3::ZERO, Vec3::X);
        let blocker = |x: f32| move |origin: Vec3, _: Vec3, max: f32| {
            let along = x - origin.x;
            (along > 0.0 && along <= max).then_some(along)
        };
        assert!(Usable::panel_sight_clear(reach, dir, 1.0, blocker(0.16)));
        assert!(!Usable::panel_sight_clear(reach, dir, 1.0, blocker(0.5)));
        assert!(Usable::panel_sight_clear(reach, dir, 1.0, |_, _, _| None));
    }

    /// X's press arms the hold, its release disarms it, a special use running arms nothing; and after a ride or a turret's
    /// session (#826, `hold_over`) the use key held through its end arms nothing until it is let go and pressed again: the E that
    /// got the player out doesn't put him back in.
    #[test]
    fn the_use_key_held_out_of_a_ride_arms_nothing() {
        let mut u = Usables::default();
        u.button(true, false);
        assert!(u.armed, "a press arms");
        u.button(true, false);
        assert!(u.armed, "held: still armed");
        u.button(false, false);
        assert!(!u.armed, "let go: disarmed");
        u.button(true, true);
        assert!(!u.armed, "a special use running: nothing");
        u.button(false, false);
        // (the ride: the parked body's frames read no use key, so X is up; then the E that gets out is held on)
        u.button(false, false);
        u.hold_over();
        for _ in 0..30 {
            u.button(true, false);
            assert!(!u.armed, "held on out of the ride: nothing");
        }
        u.button(false, false);
        u.button(true, false);
        assert!(u.armed, "let go and pressed again: a press");
        // (without the hold-over the same frames arm at once: the trap it closes)
        let mut v = Usables::default();
        v.button(false, false);
        v.button(true, false);
        assert!(v.armed);
    }

    /// E's hold is the use key only when a press of the key began it (#835, `UseKey`). The Move To cursor takes the E that
    /// accepts an order and lets it go while it is still down (play_squad_menu.rs `read_buttons`), and bevy's keyboard system
    /// takes the OS's next repeat for a press: held on, that E arms no use however long it is held, and let go and pressed
    /// again it does. Held from a press of its own its repeats change nothing; an E held across a lost focus (bevy_winit
    /// releases it, the OS repeats it) is the cursor's case; a hook's press straight into `ButtonInput` (BF_TEST_KEYS, no
    /// event) holds it.
    #[test]
    fn the_move_to_cursors_e_held_on_starts_no_use() {
        use bevy::input::{keyboard::Key, ButtonState};
        #[derive(Resource, Default)]
        struct Out(Vec<bool>);
        // (the frame's stand-ins: the cursor up, taking E and letting it go as `read_buttons` does; a hook pressing it)
        #[derive(Resource, Default)]
        struct Stage {
            cursor: bool,
            hook: bool,
        }
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin).init_resource::<Out>().init_resource::<Stage>()
            .add_systems(PreUpdate, (|mut keys: ResMut<ButtonInput<KeyCode>>, s: Res<Stage>| if s.cursor {
                keys.clear_just_pressed(USE_KEY);
                keys.release(USE_KEY);
            }).after(bevy::input::InputSystem))
            .add_systems(Update, ((|mut keys: ResMut<ButtonInput<KeyCode>>, s: Res<Stage>| if s.hook {
                keys.press(USE_KEY);
            }), |mut key: UseKey, mut out: ResMut<Out>| out.0.push(key.held())).chain());
        // (a frame: its stand-ins, E's event if any, then the use key's answer fed to the hold's arming as play.rs and
        // `activate` feed it)
        let frame = |app: &mut App, u: &mut Usables, event: Option<(ButtonState, bool)>, stage: Stage| -> bool {
            *app.world_mut().resource_mut::<Stage>() = stage;
            if let Some((state, repeat)) = event {
                app.world_mut().send_event(KeyboardInput { key_code: USE_KEY, logical_key: Key::Character("e".into()), state, text: None,
                                                           repeat, window: Entity::PLACEHOLDER });
            }
            app.update();
            let held = *app.world().resource::<Out>().0.last().expect("a frame");
            u.button(held, false);
            held
        };
        let (press, repeat, release) = (Some((ButtonState::Pressed, false)), Some((ButtonState::Pressed, true)), Some((ButtonState::Released, false)));
        let mut u = Usables::default();
        assert!(frame(&mut app, &mut u, press, Stage::default()) && u.armed, "a press holds it and arms the use's hold");
        assert!(frame(&mut app, &mut u, repeat, Stage::default()) && u.armed, "held: its repeats change nothing");
        assert!(!frame(&mut app, &mut u, release, Stage::default()) && !u.armed);
        assert!(!frame(&mut app, &mut u, press, Stage { cursor: true, ..default() }), "the cursor's accept: its E");
        // (the cursor has closed; E is still down: the OS's delay, then its repeats, two a frame at 15 fps)
        assert!(!frame(&mut app, &mut u, None, Stage::default()));
        assert!(!frame(&mut app, &mut u, repeat, Stage::default()), "the repeat after the cursor let E go holds no use");
        assert!(app.world().resource::<ButtonInput<KeyCode>>().just_pressed(USE_KEY), "(bevy took that repeat for a press: the trap)");
        for _ in 0..30 {
            assert!(!frame(&mut app, &mut u, repeat, Stage::default()) && !u.armed, "held on: no use's hold, however long");
        }
        assert!(!frame(&mut app, &mut u, release, Stage::default()));
        assert!(frame(&mut app, &mut u, press, Stage::default()) && u.armed, "let go and pressed again: a use's hold");
        // (a lost focus: bevy_winit lets E go; back, the OS repeats it)
        assert!(!frame(&mut app, &mut u, release, Stage::default()));
        assert!(!frame(&mut app, &mut u, repeat, Stage::default()), "an E held across a lost focus");
        assert!(!frame(&mut app, &mut u, release, Stage::default()));
        assert!(frame(&mut app, &mut u, None, Stage { hook: true, ..default() }), "a hook's press: no event, no repeat");
    }

    /// The hold's rule (`repeat_hold`, #835): a press of its own, a hook's included, isn't the repeat's; a repeat's
    /// press is, until the key is let go; held on, a hold stays what it began as.
    #[test]
    fn a_hold_the_repeat_began_is_the_repeats_until_let_go() {
        assert!(!repeat_hold(false, true, true, false), "a press of its own");
        assert!(repeat_hold(false, true, true, true), "a repeat's press");
        assert!(repeat_hold(true, true, false, true) && repeat_hold(true, true, false, false), "held on: the repeat's");
        assert!(!repeat_hold(false, true, false, true), "held on from a press: its repeats are nothing");
        assert!(!repeat_hold(true, false, false, false), "let go");
        assert!(!repeat_hold(true, true, true, false), "let go and pressed again in one frame");
    }
}
