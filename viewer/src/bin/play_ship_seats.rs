//! The seats of the two large ships, the Atlas (#983) and the Phoenix (#982): sitting down in one, staying in it while the ship flies, getting up, and
//! what one sees from there with his own eyes (#1002). Every chair that stands in either ship is a seat, the library's
//! (`bf_viewer::ship_rooms::seats`: where each is, how one gets to it, and where he stands who gets up); viewer/docs/maps/phoenix.md and
//! troop-ship.md list them.
//!
//! **Nothing of it is the game's**: nobody sits down in it. The rules are Reloaded's own, the product owner's to change:
//!  - **Sitting down** (`offer`): the use button held at a free seat, as at a lying gun, with the use prompt. It is the nearest seat he can get to
//!    (`pick`). One that is taken has no prompt. The pilot's seat gives the controls and is play_ship_flight.rs's (`station`), by the same choice.
//!  - **Getting up**: a press of it. He stands beside the seat, where he sat down from if there is room, and never in a wall or in anybody
//!    (`way_out`). Where there is no room at all he stays, and is told so.
//!  - **In the seat** the player looks round, and nothing else: no seat but the pilot's has any controls or guns.
//!  - **A change of character** leaves the one in the seat sitting there, the pilot too: his ship then hangs in the air where she is, or stays on the
//!    ground (play_ship_flight.rs `hover`), and he has the controls again as soon as the player is him. An order to Move To gets anybody but the
//!    player out of his seat, once the ship is on the ground.
//!  - **Death, a wreck**: whoever dies in a seat falls beside it, and whoever's ship is gone falls from where his seat was, as those who stand aboard
//!    do. Who sits can be hit as they can; who flies can't (play_vehicles.rs `safe_inside`), as before.
//!
//! **How they are drawn** is how all who sit in a vehicle are (play_vehicle_seated.rs, with its chairs' pose, play_vehicle_cab_pose.rs), and what they
//! do there is what its riders do: `play_vehicle_riders.rs` `rides` counts them (`sits`), so the AI, the shots and the HUD have them as riders. No
//! vehicle's ride is behind them, though: who sits where is kept here (`Sitter`), and it is the ship that they go with.
//!
//! **Where it runs**: `offer` in `Update` before the characters step, so that somebody sits down or gets up within one frame: a call from the pilot's
//! seat's system, right after that seat (play_ship_flight.rs `station` says why). `keep` and `view` in the ships' schedule after all that moves a ship
//! (play_ship_flight.rs, play_ship_gear.rs): they put each in his seat where it is now, and the player's picture with him. From his own eyes it turns with
//! the whole ship; from behind him it stays upright and turns with her heading.
//!
//! Test hook: `BF_TEST_SHIP_SIT=<seat>[,<seat>...][@<s>]` (`Seating`).

use std::sync::Mutex;

use bevy::ecs::system::SystemParam;
use bf_viewer::ship_rooms::body::{HEIGHT, RADIUS};
use bf_viewer::ship_rooms::seats::{self as rooms, HIPS, OVER, REACH};

use super::ship_flight::{self, Airborne, Pilot, Station};
use super::ship_kit::Model;
use super::vehicle_ai::{self, SeatPoints};
use super::vehicle_camera::STICK_TURN;
use super::vehicle_eyes::{self, Eyes};
use super::vehicle_riders::{self, Seat};
use super::vehicle_seated::{self, Hull};
use super::*;

/// For how long (s) the player is told how he gets up again, from when he sits down or is given one who sits. Reloaded's own.
const TOLD: f32 = 5.0;
/// What the player is told who can't get up, as there is no room beside his seat. Reloaded's own.
pub(super) const NO_ROOM: &str = "No room to get up.";
/// How far under a ship's ceiling the follow camera's pivot is held for one who sits (m, `pivot`). The camera's wall test looks that far over the pivot where
/// its boom ends (play_camera.rs `wedge`: 5 degrees over the boom, which for Tex is the squad's longest, 3.9 m, and rises 0.9), and the Phoenix's cockpit is
/// 2.1 m high: with the pivot at his head's height the ceiling behind him took the whole boom. Reloaded's own.
const UNDER_CEILING: f32 = 0.45;

/// One who sits in a ship.
#[derive(Clone, Copy, Debug)]
struct Sitter {
    who: Who,
    /// his model's own entity: a new round's body (play_match.rs) is somebody else, who sits nowhere
    body: Option<Entity>,
    /// the ship's entity, which ship it is, and which of its seats (`Model::seats`)
    ship: Entity,
    model: Model,
    seat: usize,
    /// he is the player and flies her (play_ship_flight.rs)
    flies: bool,
    /// where his feet were as he sat down, in the ship's frame; None for one that the hook has put there
    from: Option<Vec3>,
    /// the ship's frame in the world as the last frame left it, and its heading (radians, as a character's)
    frame: Transform,
    heading: f32,
    /// which way he looks who flies her: round from the nose, + to the left, and up (radians). The others' is their camera's (`looks`)
    look: Vec2,
}

/// Who sits in the ships, each in a seat of his own, the one who flies among them.
static SITTERS: Mutex<Vec<Sitter>> = Mutex::new(vec![]);
/// The player, who has just got up, until his camera has taken it up (`got_up`).
static UP: Mutex<Option<Who>> = Mutex::new(None);

impl Sitter {
    /// The seat as the ship has it.
    fn place(&self) -> &'static rooms::Seat {
        &self.model.seats()[self.seat]
    }

    /// The seat as all seats are named.
    fn named(&self) -> Seat {
        Seat::Ship(self.model, self.seat)
    }

    /// Where the deck is under his seat (the world's).
    fn deck(&self) -> Vec3 {
        self.frame.transform_point(self.place().at)
    }

    /// The look `look`, round from the ship's nose and up (radians), held within what his neck lets him who sits here from the way his chair faces
    /// (play_vehicle_eyes.rs `held`).
    fn held(&self, look: Vec2) -> Vec2 {
        let chair = Vec2::X * self.place().facing();
        vehicle_eyes::held(look - chair) + chair
    }

    /// Which way `p`, who sits here, looks (`held`).
    fn looks(&self, p: &Player) -> Vec2 {
        self.held(if self.flies { self.look } else { Vec2::new(p.cam_yaw - self.heading, p.cam_pitch) })
    }

    /// Where the eyes of `p`, who sits here, are in the world with that look.
    fn eye(&self, p: &Player, look: Vec2) -> Option<Vec3> {
        vehicle_eyes::in_ship(p, self.model, self.seat, look.x - self.place().facing()).map(|eye| self.frame.transform_point(eye))
    }
}

/// All who sit in the ships.
fn sitters() -> Vec<Sitter> {
    SITTERS.lock().map(|s| s.clone()).unwrap_or_default()
}

/// The seat of `p`, if he sits in a ship.
fn sitter(p: &Player) -> Option<Sitter> {
    let (who, body) = (p.who(), p.loaded.as_ref().map(|l| l.root));
    // (his model is out of his hands while he steps: play.rs `update_player`)
    SITTERS.lock().ok()?.iter().find(|s| s.who == who && (body.is_none() || s.body == body)).copied()
}

/// Changes what is kept of `who`.
fn change(who: Who, f: impl FnOnce(&mut Sitter)) {
    if let Some(s) = SITTERS.lock().unwrap().iter_mut().find(|s| s.who == who) {
        f(s);
    }
}

/// Takes `who` off the list.
fn leave(who: Who) {
    SITTERS.lock().unwrap().retain(|s| s.who != who);
}

/// Whether `p` sits in a ship as a passenger: in any of her seats, her pilot's too where it isn't the player who has it (play_vehicle_riders.rs `rides`).
pub(super) fn sits(p: &Player) -> bool {
    sitter(p).is_some_and(|s| !s.flies)
}

/// Which ship it is that `p` flies, of the two with seats; None for one who flies a Shrike, whom nobody sees at his console.
pub(super) fn flies(p: &Player) -> Option<Model> {
    sitter(p).filter(|s| s.flies).map(|s| s.model)
}

/// The ship of those two that `p` flies and where her frame is since her last move: for the HUD on her windscreen (#1036, play_flight_hud.rs).
pub(super) fn flown(p: &Player) -> Option<(Model, Transform)> {
    sitter(p).filter(|s| s.flies).map(|s| (s.model, s.frame))
}

/// The seat that `p` has as a passenger.
pub(super) fn seat_of(p: &Player) -> Option<Seat> {
    sitter(p).filter(|s| !s.flies).map(|s| s.named())
}

/// Where the AI sees `p` who sits as a passenger in a ship: his body as it is drawn, in the seat where that last was.
pub(super) fn points(p: &Player) -> Option<SeatPoints> {
    let s = sitter(p).filter(|s| !s.flies)?;
    Some(vehicle_seated::points(p, vehicle_ai::seat_points(s.named(), s.frame.compute_matrix(), Vec3::ZERO, Vec3::ZERO, 0.0)))
}

/// Where the deck is under `p` who sits in the ship `ship`, in her frame: who asks where somebody stands aboard goes by this, as his own place is his
/// hips', lower than a standing man's.
pub(super) fn deck_in(p: &Player, ship: Entity) -> Option<Vec3> {
    sitter(p).filter(|s| s.ship == ship).map(|s| s.place().at)
}

/// Where the follow camera of `p`, who sits in a ship, pivots (play_camera.rs `wanted_pivot`): over his seat as high as his head is when he stands
/// there, or under a low ceiling UNDER_CEILING below that. His own place is lower than a standing man's, and from behind that the picture is the back of
/// his chair.
pub(super) fn pivot(p: &Player) -> Option<Vec3> {
    let deck = sitter(p)?.deck().y;
    Some(ships::under_ceiling_by(p.position.with_y(deck + p.head_height), deck + OVER, UNDER_CEILING))
}

/// The follow camera of the player `p`, who has just sat down as a passenger, given the nearest heading to the one it has where its whole boom is clear of the
/// walls and the chairs (play.rs `clear_follow_yaw`, as at a change of character and beside a chopper): many of the seats have a wall at their back or their
/// side, and the camera would hang against his head.
fn turn_clear(p: &mut Player, game: &Game) {
    p.cam_yaw = clear_follow_yaw(p, game, p.cam_yaw);
}

/// From what height up (the world's) the follow camera of `p`, who sits in a ship, looks for a ceiling over him (play_camera.rs `update`): from over his
/// chair, which would be one otherwise.
pub(super) fn over_his_chair(p: &Player) -> Option<f32> {
    sitter(p).map(|s| s.deck().y + OVER)
}

/// Nobody sits anywhere any more: the map is left.
pub(super) fn forget() {
    SITTERS.lock().unwrap().clear();
    *UP.lock().unwrap() = None;
}

/// Whether the player `p` has just got up from a seat in a ship, true once: his first-person view goes on the way he looked from there
/// (play_first_person.rs `step_out`).
pub(super) fn got_up(p: &Player) -> bool {
    UP.lock().unwrap().take_if(|who| *who == p.who()).is_some()
}

/// The heading of a ship whose frame is turned `turn` (radians, as a character's), or None with her nose so far up or down that it has none.
fn heading(turn: Quat) -> Option<f32> {
    /// The sine of 72 degrees.
    const STEEP: f32 = 0.95;
    let nose = turn * Vec3::NEG_Z;
    (nose.y.abs() < STEEP).then(|| (-nose.x).atan2(-nose.z))
}

/// Which seat of the ship `ship`, a `model` with her frame at `frame`, `p` would sit down in from where he stands: the nearest of those that nobody
/// has and that he can get to. The pilot's is offered as far off as it always was (play_ship_flight.rs `near`), the others within an arm's length,
/// with nothing in between (`rooms::Seat::from`, `open`), and to those alone who can be drawn in them (not the hounds or the Shadoon,
/// play_vehicle_seated.rs).
pub(super) fn pick(a: &world::Arena, ship: Entity, model: Model, frame: &Transform, p: &Player) -> Option<usize> {
    let taken: Vec<usize> = sitters().iter().filter(|s| s.ship == ship).map(|s| s.seat).collect();
    let feet = p.position + Vec3::Y * (GROUND + p.height);
    nearest(model.seats(), &taken, frame.compute_affine().inverse().transform_point3(feet), |i, s, at| {
        if i == 0 { return ship_flight::near(feet, frame.transform_point(s.at)); }
        s.from(at, REACH).is_some() && p.loaded.as_ref().is_some_and(|l| l.seated.drawn_in(Seat::Ship(model, i))) && s.open(a, frame, at.xz())
    })
}

/// The nearest of `seats` to one whose feet are at `feet` in the ship's frame, of those that aren't `taken` and that he can get to (`within`, by its
/// number); of two as near the first.
fn nearest(seats: &[rooms::Seat], taken: &[usize], feet: Vec3, within: impl Fn(usize, &rooms::Seat, Vec3) -> bool) -> Option<usize> {
    let far = |s: &rooms::Seat| s.at.xz().distance(feet.xz());
    let free = seats.iter().enumerate().filter(|&(i, s)| !taken.contains(&i) && within(i, s, feet));
    free.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(i, _)| i)
}

/// Puts `p` in seat `seat` of the ship `ship`, a `model` with her frame at `frame`, from where his feet are in it, `from`: as a passenger, or to fly her.
/// He is drawn there from his next step on. With the first-person view on (`own_eyes`) he looks the way his chair faces.
pub(super) fn sit(p: &mut Player, (ship, model): (Entity, Model), seat: usize, frame: Transform, from: Option<Vec3>, flies: bool, own_eyes: bool) {
    vehicle_seated::boarded(p);
    p.cancel_throw();
    p.leave_scope();
    p.use_held = false;
    let s = Sitter { who: p.who(), body: p.loaded.as_ref().map(|l| l.root), ship, model, seat, flies, from, frame, heading: heading(frame.rotation).unwrap_or(p.yaw),
                     look: Vec2::ZERO };
    let faces = s.heading + s.place().facing();
    hold(p, hips(&s, &frame) + Vec3::Y * GROUND, faces);
    if own_eyes {
        (p.cam_yaw, p.cam_pitch) = (faces, 0.0);
    }
    camera::cut_walled(p);
    if log() {
        println!("t {:.2}: {} sits down in the {}'s seat {seat}, {}{}, {}", p.sim_time, unit_name(p), model.name(), s.place().name,
                 if flies { ", and has the controls" } else { "" }, vehicle_seated::drawn_as(p, s.named()));
    }
    leave(s.who);
    SITTERS.lock().unwrap().push(s);
}

/// Where the hips are of who sits in `s` (the world's), with the ship's frame at `frame`: where his place is before his body has been posed.
fn hips(s: &Sitter, frame: &Transform) -> Vec3 {
    frame.transform_point(s.place().place().transform_point(Vec3::Y * HIPS.0))
}

/// `p` held in a seat with his feet at `feet` (`Player::position` is `GROUND` over them), facing `yaw`, his look and his camera as they are.
fn hold(p: &mut Player, feet: Vec3, yaw: f32) {
    let (look, cut) = (p.cam_yaw, p.rig.cut);
    testtools::teleport(p, feet, yaw);
    (p.cam_yaw, p.rig.cut) = (look, cut);
}

/// Takes `p` out of his seat in a ship: he stands with his feet at `feet` and faces `yaw`, and looks on as he did. Before his step, which has him on his
/// feet in the same frame; after it `put_out` does the rest. `plays`: he is the player, whose camera is told of it (`got_up`); of a mate it isn't, as the
/// player may have got up in the same frame.
fn stand(p: &mut Player, feet: Vec3, yaw: f32, plays: bool) {
    leave(p.who());
    hold(p, feet, yaw);
    camera::cut_walled(p);
    if plays {
        *UP.lock().unwrap() = Some(p.who());
    }
}

/// The player and everybody else.
fn everybody<'a>(player: &'a Player, squad: &'a Squad) -> impl Iterator<Item = &'a Player> {
    std::iter::once(player).chain(&squad.0)
}

/// What `who` must keep clear of who gets up, of `all` there are: each place that one of them takes up (his hips', play_vehicle_riders.rs `takes_up`), and
/// whether he is dead. Who sits in anything is in nobody's way.
fn around<'a>(who: Who, all: impl Iterator<Item = &'a Player>) -> Vec<(Vec3, bool)> {
    let others = all.filter(|m| m.who() != who && !vehicle_riders::aboard(m));
    others.flat_map(|m| vehicle_riders::takes_up(m).into_iter().map(move |at| (at, m.dead))).collect()
}

/// Where he stands who sits in seat `s` and gets up (his feet, the world's), his ship `object` in the arena and her frame at `frame`: beside the seat
/// (`rooms::Seat::beside`), and in none of `others` (`around`), or if there is no other place, in none of them who lives. None with no room.
fn room(a: &world::Arena, s: &Sitter, object: u32, frame: &Transform, others: &[(Vec3, bool)]) -> Option<Vec3> {
    let meets = |feet: Vec3, at: Vec3| at.xz().distance(feet.xz()) < 2.0 * RADIUS && (at.y + GROUND - feet.y).abs() < HEIGHT;
    let clear_of = |dead: bool| s.place().beside(a, object, frame, s.from, |feet| others.iter().any(|&(at, is_dead)| (dead || !is_dead) && meets(feet, at)));
    clear_of(true).or_else(|| clear_of(false))
}

/// `room` for `who`, who has the controls and leaves them (play_ship_flight.rs `station`), in his ship as she will be for it, level, with her frame at
/// `frame`: who stands aboard goes with her there from where she has him now, with it at `now`.
pub(super) fn way_out(a: &world::Arena, who: Who, object: u32, frame: &Transform, now: &Transform, player: &Player, squad: &Squad) -> Option<Vec3> {
    let s = sitters().into_iter().find(|s| s.who == who)?;
    let turn = frame.compute_affine() * now.compute_affine().inverse();
    let gone_with = |at: Vec3| turn.transform_point3(at + Vec3::Y * GROUND) - Vec3::Y * GROUND;
    let others: Vec<_> = around(who, everybody(player, squad)).into_iter().map(|(at, dead)| (gone_with(at), dead)).collect();
    room(a, &s, object, frame, &others)
}

/// `p`, who flies, gets up: with his feet at `place` (`way_out`), or without one, his ship gone, from where he had her deck under him. He looks ahead,
/// as the view from behind her, which was his, has shown him nothing of where he looked. `plays` as `stand` has it: the player may be somebody else by then.
pub(super) fn leave_the_controls(p: &mut Player, place: Option<Vec3>, plays: bool) {
    let Some(s) = sitter(p) else { return };
    let (feet, ahead) = (place.unwrap_or(s.deck()), s.heading + s.place().facing());
    stand(p, feet, ahead, plays);
    p.cam_yaw = ahead;
}

/// The player is no longer the one who flies (a change of character): that one is a passenger now, in the pilot's seat. Whether he is there to be one.
pub(super) fn relieve(squad: &Squad) -> bool {
    let Some(pilot) = sitters().into_iter().find(|s| s.flies) else { return false };
    let there = squad.0.iter().any(|m| m.who() == pilot.who && !m.dead && !m.absent);
    change(pilot.who, |s| s.flies &= !there);
    there
}

/// The ship at whose controls `p` sits without flying her: one the player has just become.
pub(super) fn at_the_controls(p: &Player) -> Option<Entity> {
    sitter(p).filter(|s| !s.flies && s.seat == 0).map(|s| s.ship)
}

/// `p`, who sits at her controls, flies her from now on.
pub(super) fn take_over(p: &Player) {
    change(p.who(), |s| (s.flies, s.look) = (true, Vec2::ZERO));
}

/// Whether somebody sits at the controls of the ship `ship`.
pub(super) fn manned(ship: Entity) -> bool {
    sitters().iter().any(|s| s.ship == ship && s.seat == 0)
}

/// What the player sees with his own eyes from his seat in a ship, where the last frame has left her: where they are, the ship's heading, and which way
/// he looks (the world's yaw and pitch; play_first_person.rs `begin_seat`). None where he sits in none. The look of a passenger, which is his
/// camera's, is held within what his neck lets him.
pub(super) fn seen(p: &mut Player) -> Option<(Vec3, f32, Vec2)> {
    let s = sitter(p)?;
    let look = s.looks(p);
    let eye = s.eye(p, look)?;
    let world = look + Vec2::X * s.heading;
    if !s.flies {
        (p.cam_yaw, p.cam_pitch) = (world.x, world.y);
    }
    Some((eye, s.heading, world))
}

/// How long the use button has been held, and at which seat: the ship and the seat's number.
#[derive(Default)]
struct Hold {
    at: Option<(Entity, usize)>,
    time: f32,
    /// this press of the button has done something already, and must end before another begins
    spent: bool,
    /// whom the player has had in a seat, and since when (`Player::sim_time`): for what he is told there (`TOLD`)
    sat: Option<(Who, f32)>,
}

impl Hold {
    /// A frame of `dt` s at `at`, or at no seat, with the button `down`: whether it has now been held there for as long as a use takes
    /// (play_weapon_pickups.rs `HOLD`).
    fn step(&mut self, at: Option<(Entity, usize)>, down: bool, dt: f32) -> bool {
        self.spent &= down;
        if at != self.at || at.is_none() || !down || self.spent {
            (self.at, self.time) = (at, 0.0);
            // (the press goes on from one seat to the next, and has to last from there)
            if at.is_none() || !down || self.spent {
                return false;
            }
        }
        self.time += dt;
        let full = self.time >= weapon_pickups::HOLD;
        if full {
            self.spend();
        }
        full
    }

    /// The press has done something.
    fn spend(&mut self) {
        (self.time, self.spent) = (0.0, true);
    }

    /// Whether the player, who sits as `who` at `now`, is still told how to get up.
    fn told(&mut self, who: Who, now: f32) -> bool {
        // (a new session's clock begins anew)
        let since = self.sat.filter(|s| s.0 == who && s.1 <= now).map_or(now, |s| s.1);
        self.sat = Some((who, since));
        now - since < TOLD
    }
}

/// The use button in the frame: what `offer` reads of it.
#[derive(SystemParam)]
struct Button<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    triggers: Option<Res<'w, triggers::Triggers>>,
    out: vehicles::GetOut<'w, 's>,
    /// BF_TEST_USE had it down last frame
    hook: Local<'s, bool>,
}

impl Button<'_, '_> {
    /// Whether it is down, and whether it was pressed this frame to get up: as the vehicles' get-out is (play_vehicles.rs `GetOut`), and the
    /// controller's X but under Squad Command's cursor; BF_TEST_USE's (`hook`) too.
    fn read(&mut self, hook: bool) -> (bool, bool) {
        let pressed = self.out.key(paused()) || (!self.out.cursor_up() && self.triggers.as_ref().is_some_and(|t| t.pad_press(vehicles::VB_X)));
        let was = std::mem::replace(&mut *self.hook, hook);
        (hook || self.keys.pressed(KeyCode::KeyE) || self.triggers.as_ref().is_some_and(|t| t.button(vehicles::VB_X)), pressed || (hook && !was))
    }
}

/// What takes up the use button after a use: none of it begins with the press that has got him up (`hold_over`).
type Uses<'w> = (Option<ResMut<'w, usables::Usables>>, Option<ResMut<'w, weapon_pickups::Guns>>);

/// What the seats read and change before the characters step (`offer`), and the test hook there (`seat_them`).
#[derive(SystemParam)]
pub(super) struct Offer<'w, 's> {
    player: ResMut<'w, Player>,
    squad: ResMut<'w, Squad>,
    panel: ResMut<'w, UsePanel>,
    time: Res<'w, Time>,
    stations: Query<'w, 's, (Entity, &'static Station)>,
    frames: Query<'w, 's, &'static GlobalTransform>,
    button: Button<'w, 's>,
    uses: Uses<'w>,
    pads: Query<'w, 's, &'static Gamepad>,
    pad: ResMut<'w, turret_gun::Pad>,
    input: flight_aim::Input<'w, 's>,
    blocks: driving::Blocks<'w>,
    ctl: Res<'w, vehicles::VehicleControl>,
    first: Res<'w, first_person::FirstPerson>,
    game: Res<'w, GameData>,
    pilot: ResMut<'w, Pilot>,
    hold: Local<'s, Hold>,
    /// BF_TEST_SHIP_SIT, where it is set
    hook: Option<ResMut<'w, Seating>>,
}

/// The player at a seat and in one (see the module notes): the prompt and the hold that sit him down; and in his seat the look round and the press that
/// gets him up. After the pilot's own (play_ship_flight.rs `station`, which calls it), whose prompts go first, and before the characters step.
pub(super) fn offer(o: Offer) {
    let Offer { mut player, squad, mut panel, time, stations, frames, mut button, mut uses, pads, mut pad, input, blocks, ctl, first, game, mut pilot, mut hold,
                hook: _ } = o;
    if stations.is_empty() {
        return;
    }
    let (down, pressed) = button.read(ship_flight::test_use(player.sim_time));
    let dt = frame_dt(&time);
    let free = dt > 0.0 && blocks.held() == driving::Held::None && !player.dead && !player.absent;
    let Some(arena) = world::arena() else { return };
    if let Some(s) = sitter(&player) {
        hold.step(None, down, dt);
        if s.flies || !free {
            return;
        }
        let now = player.sim_time;
        look_round(&mut player, input.look(&mut pad, &button.keys, &pads, now), &input.settings, dt);
        if hold.told(s.who, now) {
            panel.prompt = Some(Prompt::Press("to get up."));
        }
        let Some((_, station)) = stations.get(s.ship).ok().filter(|_| pressed) else { return };
        let Some(frame) = frames.get(station.frame()).ok().map(GlobalTransform::compute_transform) else { return };
        match room(&arena, &s, station.object(), &frame, &around(s.who, everybody(&player, &squad))) {
            Some(feet) => {
                stand(&mut player, feet, s.heading + s.place().facing(), true);
                // (the press ends before it can begin anything else)
                pilot.spend();
                hold.spend();
                if let Some(u) = uses.0.as_mut() { u.hold_over(); }
                if let Some(g) = uses.1.as_mut() { g.hold_over(); }
                if log() {
                    println!("t {:.2}: {} gets up from the {}'s seat {}, {}, and stands at {feet:.2}", player.sim_time, unit_name(&player), s.model.name(), s.seat, s.place().name);
                }
            }
            None => panel.message = Some((NO_ROOM.into(), 2.0)),
        }
        return;
    }
    hold.sat = None;
    if pilot.spent() {
        hold.spend();
    }
    let free = free && player.loaded.is_some() && !script::blocks_input(&player) && player.scope < 0.5 && player.special.is_none() && ctl.driver().is_none()
        && !score_board::is_open() && skills::lets_act(&player) && panel.prompt.is_none() && panel.target.is_none();
    let found = free.then(|| stations.iter().find_map(|(root, station)| {
        let (model, frame) = (station.model()?, frames.get(station.frame()).ok()?.compute_transform());
        // (the pilot's is his own: `station`)
        let seat = pick(&arena, root, model, &frame, &player).filter(|&i| i != 0)?;
        (!station.lost(&arena)).then_some((root, model, seat, frame))
    })).flatten();
    let full = hold.step(found.map(|f| (f.0, f.2)), down && player.use_held, dt);
    let Some((root, model, seat, frame)) = found else { return };
    if full {
        let feet = player.position + Vec3::Y * (GROUND + player.height);
        sit(&mut player, (root, model), seat, frame, Some(frame.compute_affine().inverse().transform_point3(feet)), false, first.is_on());
        if !first.is_on() {
            turn_clear(&mut player, &game.0);
        }
        return;
    }
    panel.prompt = Some(Prompt::Special { glyph: true, text: "to sit down.".into() });
    panel.target = Some(frame.transform_point(model.seats()[seat].at) + Vec3::Y * 0.8);
    panel.target_id = root.to_bits().rotate_left(8) + seat as u64;
    panel.ring.colour = RingColour::Usable;
    panel.held = hold.time;
}

/// The passenger `p` looks round for a frame of `dt` s: the right stick and the mouse, as in the vehicles (play_vehicle_camera.rs, play_flight_aim.rs),
/// but that the look stays where he leaves it, as on foot.
fn look_round(p: &mut Player, (stick, mouse): (Vec2, Vec2), settings: &Settings, dt: f32) {
    let by = stick * stick * stick * (STICK_TURN * settings.pad_look() * dt) + mouse * settings.mouse_turn();
    let (down, up) = camera::pitch_limits(p);
    p.cam_yaw -= by.x;
    p.cam_pitch = pause_menu::pitched(p.cam_pitch, by.y, pause_menu::AimInvert(settings.profile.aim_invert)).clamp(down, up);
}

/// The ship's frame in the world as her entities have it now (`Station::frame` is the ship's own, or one right under it).
fn frame_now(ship: Entity, station: &Station, transforms: &Query<&mut Transform>) -> Option<Transform> {
    let root = *transforms.get(ship).ok()?;
    if station.frame() == ship { Some(root) } else { Some(root.mul_transform(*transforms.get(station.frame()).ok()?)) }
}

/// Keeps each in his seat where the frame has taken it: a passenger's place, his model, and the player's camera with him; of the one who flies the
/// model alone, as his place is play_ship_flight.rs `fly`'s. And puts out of it who has died there, is gone, is a script's now or is to move out
/// (play_vehicle_riders.rs `out_reason`), and whose ship is gone.
#[allow(clippy::too_many_arguments)]
pub(super) fn keep((mut player, mut squad): (ResMut<Player>, ResMut<Squad>), game: Res<GameData>, stations: Query<(&Station, Has<Airborne>)>, mut transforms: Query<&mut Transform>,
        mut bodies: Query<&mut Visibility>, cameras: Query<Entity, With<MainCamera>>, first: Res<first_person::FirstPerson>,
        mode: Option<Res<State<editor::EditorMode>>>) {
    let list = sitters();
    if list.is_empty() {
        return;
    }
    let Some(arena) = world::arena() else { return };
    let editing = mode.is_some_and(|m| *m.get() == editor::EditorMode::Edit);
    for s in list {
        let station = stations.get(s.ship).ok().filter(|(station, _)| !station.lost(&arena));
        let frame = station.and_then(|(station, _)| frame_now(s.ship, station, &transforms));
        let Some((m, controlled)) = unit_mut(&mut player, &mut squad, s.who).filter(|(m, _)| m.loaded.as_ref().map(|l| l.root) == s.body) else {
            leave(s.who);
            continue;
        };
        // (#674: over the edge of a map that ends at its ground he dies as those aboard do, play_editor_edge.rs)
        if frame.is_some_and(|f| !m.dead && !m.absent && editor_edge::gone_over(&arena, f.compute_matrix())) {
            editor_edge::fell_to_death(&arena, m, &game.0);
        }
        let up = station.is_some_and(|(_, airborne)| airborne);
        // (nobody gets out to go somewhere while she is in the air; and she who is flown is left by play_ship_flight.rs `station`)
        let why = if editing { Some("the map is edited") }
            else if s.flies { if m.dead { Some("dead") } else if m.absent { Some("taken out of the world") } else { None } }
            else if frame.is_none() { Some("the ship is gone") }
            else { vehicle_riders::out_reason(m, controlled || up, false) };
        if let Some(why) = why {
            let others = around(s.who, everybody(&player, &squad));
            let feet = frame.zip(station).and_then(|(f, (station, _))| room(&arena, &s, station.object(), &f, &others)).unwrap_or_else(|| s.deck());
            put_out(&s, feet, why, &arena, &mut player, &mut squad, &mut bodies, &mut transforms);
            continue;
        }
        let Some(frame) = frame else { continue };
        let heading = heading(frame.rotation).unwrap_or(s.heading);
        change(s.who, |s| (s.frame, s.heading) = (frame, heading));
        let spot = vehicle_seated::place(m, Hull::default(), s.named(), frame.compute_matrix());
        if let Some(spot) = spot {
            vehicle_riders::root_at(m, spot.root, &mut transforms);
        }
        if !s.flies {
            let (feet, yaw) = spot.map_or_else(|| (hips(&s, &frame) + Vec3::Y * GROUND, heading + s.place().facing()), |spot| (spot.feet, spot.yaw));
            hold(m, feet, yaw);
            if controlled && frame != s.frame {
                let turned = wrap_angle(heading - s.heading);
                m.cam_yaw += turned;
                if let Some(mut view) = cameras.single().ok().and_then(|e| transforms.get_mut(e).ok()) {
                    camera::carry_seat(m, &mut view, &s.frame, &frame, turned);
                }
            }
        }
        // (of the one who flies `hides_body` knows only while he is seen from his own eyes: the view from behind the ship isn't his follow camera's)
        let hidden = controlled && (!s.flies || first.in_seat().is_some()) && first.hides_body(m);
        let want = if spot.is_none() || hidden { Visibility::Hidden } else { Visibility::Inherited };
        if let Some(mut is) = m.loaded.as_ref().and_then(|l| bodies.get_mut(l.root).ok()) {
            if *is != want {
                *is = want;
            }
        }
    }
}

/// Puts who sits in `s` out of it, for `why`, his feet at `feet`, after his step: on his feet in the same frame, or dead, to fall from them
/// (play_vehicle_seated.rs `stand_up`).
#[allow(clippy::too_many_arguments)]
fn put_out(s: &Sitter, feet: Vec3, why: &str, arena: &world::Arena, player: &mut Player, squad: &mut Squad, bodies: &mut Query<&mut Visibility>,
           transforms: &mut Query<&mut Transform>) {
    leave(s.who);
    let Some((m, controlled)) = unit_mut(player, squad, s.who) else { return };
    if log() {
        println!("t {:.2}: {} is out of the {}'s seat {}, {}: {why}; at {feet:.2}", m.sim_time, unit_name(m), s.model.name(), s.seat, s.place().name);
    }
    if m.absent {
        vehicle_seated::stand_up(m, bodies, transforms);
        return;
    }
    stand(m, feet, s.heading + s.place().facing(), controlled);
    vehicle_seated::stand_up(m, bodies, transforms);
    vehicle_riders::place_root(m, transforms);
    if let Some(mut is) = m.loaded.as_ref().and_then(|l| bodies.get_mut(l.root).ok()) {
        *is = Visibility::Inherited;
    }
    if m.dead {
        camera::dead_moved(m);
    }
    editor_edge::let_go(arena, m);
}

/// The picture of the player who sits in a ship, after she has moved: with his own eyes (#1002) from where they are now, turned with her and as he
/// looks round. He who flies her looks round as he holds the free look (play_flight_aim.rs), or with Classic Flight, which has none, as in a chopper.
#[allow(clippy::too_many_arguments)]
pub(super) fn view(time: Res<Time>, mut player: ResMut<Player>, mut pilot: ResMut<Pilot>, first: Res<first_person::FirstPerson>,
        mut cameras: Query<(&mut Transform, &mut Projection), With<MainCamera>>, blocks: driving::Blocks, keys: Res<ButtonInput<KeyCode>>,
        pads: Query<&Gamepad>, mut pad: ResMut<turret_gun::Pad>, input: flight_aim::Input, mut round: Local<Eyes>) {
    let Some(s) = sitter(&player) else { return };
    let (dt, seen) = (frame_dt(&time), first.in_seat().is_some());
    if s.flies {
        let look = if !seen || !input.settings.classic_flight {
            round.rest();
            if seen {
                pilot.hold_look(|look| s.held(look));
            }
            pilot.look()
        } else {
            let held = blocks.held() != driving::Held::None;
            let (stick, mouse) = if held || dt <= 0.0 { default() } else { input.look(&mut pad, &keys, &pads, player.sim_time) };
            // (`swing` cubes the stick)
            let stick = stick * input.settings.pad_look().cbrt();
            round.swing(s.named(), stick, mouse, held, dt, input.settings.mouse_turn(), pause_menu::AimInvert(input.settings.profile.aim_invert).sign());
            round.look()
        };
        change(s.who, |s| s.look = look);
    }
    if blocks.flying() || script::in_cutscene() {
        return;
    }
    let (Some(s), Ok((mut view, mut projection))) = (sitter(&player), cameras.single_mut()) else { return };
    if s.flies {
        // (the rest of his camera, which the follow camera leaves alone: play_vehicle_gunners.rs `chase_view`)
        let (near, fov) = (first.near(), fov_at(1.0));
        if let Projection::Perspective(p) = projection.as_mut() {
            if (p.near, p.fov) != (near, fov) {
                (p.near, p.fov) = (near, fov);
            }
        }
    }
    if !seen {
        return;
    }
    let look = s.looks(&player);
    let Some(eye) = s.eye(&player, look) else { return };
    let turn = s.frame.rotation * Quat::from_euler(EulerRot::YXZ, look.x, look.y, 0.0);
    // (a view of its own, BF_VIEW_AT's, stays: the follow camera has put it there, play_camera.rs `drawn`)
    if s.flies || view.translation == player.rig.at {
        *view = Transform::from_translation(eye + turn * first.out()).with_rotation(turn);
    }
    // (P, and getting up, are cuts: the camera doesn't come out of his head)
    camera::cut_walled(&mut player);
}

/// BF_TEST_SHIP_SIT=<seat>[,<seat>...][@<s>]: `s` seconds after the start (1 without it) the player sits down in the first of these seats of the first ship
/// there is, wherever he is, and each of the others who is free to in the next, in the squad's order; by the numbers of the ships' pages, 0 the pilot's.
/// A `-` for a seat leaves that one standing. Who sits at the controls and is the player flies her.
#[derive(Resource, Clone, Debug, PartialEq)]
struct Seating {
    seats: Vec<Option<usize>>,
    after: f32,
    done: bool,
}

impl Seating {
    /// The hook from the environment; None when it isn't set or doesn't read (said).
    fn from_env() -> Option<Seating> {
        let v = std::env::var("BF_TEST_SHIP_SIT").ok()?;
        let seating = Seating::parse(&v);
        if seating.is_none() {
            eprintln!("BF_TEST_SHIP_SIT={v:?}: wants <seat>[,<seat>...][@<s>], a seat a number or -: nobody sits down");
        }
        seating
    }

    /// `from_env` on a value, so that a test can read it without the environment.
    fn parse(v: &str) -> Option<Seating> {
        let (seats, after) = v.split_once('@').map_or((v, Some(1.0)), |(seats, s)| (seats, s.trim().parse().ok()));
        let seats = seats.split(',').map(|n| if n.trim() == "-" { Some(None) } else { n.trim().parse().ok().map(Some) }).collect::<Option<Vec<Option<usize>>>>()?;
        Some(Seating { seats, after: after.filter(|s: &f32| s.is_finite() && *s >= 0.0)?, done: false })
    }
}

/// Seats them, once (`Seating`); with no hook it does nothing. Before the pilot's seat's turn, which gives the player in that one the controls.
pub(super) fn seat_them(o: &mut Offer) {
    let Some(hook) = o.hook.as_deref_mut() else { return };
    let (player, squad, stations, frames, first, game) = (&mut *o.player, &mut *o.squad, &o.stations, &o.frames, &o.first, &o.game);
    if player.sim_time < hook.after {
        hook.done = false;
    }
    if hook.done || player.sim_time < hook.after || player.loaded.is_none() {
        return;
    }
    let Some((ship, model, frame)) = stations.iter().find_map(|(e, s)| Some((e, s.model()?, frames.get(s.frame()).ok()?.compute_transform()))) else { return };
    hook.done = true;
    let mut free = std::iter::once(player).chain(squad.0.iter_mut()).filter(|m| m.loaded.is_some() && vehicle_riders::free(m));
    for &seat in &hook.seats {
        let (somebody, Some(seat)) = (free.next(), seat) else { continue };
        match (model.seats().get(seat), somebody) {
            (Some(_), Some(m)) => {
                let own_eyes = m.controlled && first.is_on();
                sit(m, (ship, model), seat, frame, None, false, own_eyes);
                if m.controlled && !own_eyes {
                    turn_clear(m, &game.0);
                }
            }
            (None, _) => eprintln!("BF_TEST_SHIP_SIT: the {} has no seat {seat}", model.name()),
            (_, None) => eprintln!("BF_TEST_SHIP_SIT: nobody is left for seat {seat}"),
        }
    }
}

/// The existing vehicle log covers the seats as well.
fn log() -> bool {
    std::env::var_os("BF_VEHICLE_LOG").is_some()
}

/// What runs in the ships' schedule, and the test hook. `offer` and the hook's `seat_them` are called by play_ship_flight.rs `station`.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(ships::ShipsUpdate, (keep, view).chain().after(ship_flight::fly).run_if(in_state(AppState::Playing)));
    if let Some(seating) = Seating::from_env() {
        app.insert_resource(seating);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The seats for one test, with nobody in them, until it drops this. Who sits and who has got up (SITTERS, UP) are the process's, and the tests run side
    /// by side: each that changes them has this first (`alone`). Other modules' tests ask after both without it (`vehicle_riders::rides`,
    /// play_first_person.rs `step_out`), by who somebody is, so nobody here has a character number of theirs: 31 and up are these tests' own.
    struct Alone {
        _one: std::sync::MutexGuard<'static, ()>,
    }

    impl Drop for Alone {
        fn drop(&mut self) {
            forget();
        }
    }

    /// See `Alone`.
    fn alone() -> Alone {
        static ONE: Mutex<()> = Mutex::new(());
        let one = Alone { _one: ONE.lock().unwrap_or_else(|e| e.into_inner()) };
        forget();
        one
    }

    /// The hold sits him down once it has lasted, in whatever frames that is; let go it begins again, and so it does at another seat; the press that has
    /// sat him down, or got him up, does nothing more until it ends.
    #[test]
    fn a_seat_is_taken_by_a_hold_and_each_press_counts_once() {
        let at = |n: usize| Some((Entity::PLACEHOLDER, n));
        for fps in [15.0, 60.0, 144.0] {
            let (dt, mut hold) = (1.0 / fps, Hold::default());
            let frames = (weapon_pickups::HOLD * fps).ceil() as usize;
            let mut push = |at, down, n: usize| (0..n).filter(|_| hold.step(at, down, dt)).count();
            assert_eq!(push(at(3), true, frames - 1), 0, "{fps}: too soon");
            assert_eq!(push(at(3), false, 1) + push(at(3), true, frames - 1), 0, "{fps}: let go");
            assert_eq!(push(at(4), true, frames - 1), 0, "{fps}: another seat");
            assert_eq!(push(at(4), true, 3), 1, "{fps}");
            assert_eq!(push(at(4), true, 10 * frames), 0, "{fps}: the same press");
            assert_eq!(push(None, true, 2) + push(at(3), true, 10 * frames), 0, "{fps}: still the same");
            assert_eq!(push(at(3), false, 1) + push(at(3), true, frames + 1), 1, "{fps}: the next");
            hold.spend();
            assert!((0..10 * frames).all(|_| !hold.step(at(3), true, dt)), "{fps}: the press that has got him up");
        }
    }

    /// The player is told how to get up for a while from when he sits down, and again when he is given another who sits.
    #[test]
    fn he_is_told_how_to_get_up() {
        let (mut hold, one, other) = (Hold::default(), Who::Squad(31), Who::Squad(32));
        assert!(hold.told(one, 10.0) && hold.told(one, 10.0 + TOLD - 0.1) && !hold.told(one, 10.0 + TOLD));
        assert!(hold.told(other, 30.0) && !hold.told(other, 30.0 + TOLD) && hold.told(other, 1.0), "a new session");
    }

    /// Of the seats one can get to, the nearest is his that nobody has; of two as near, the first. In the Phoenix, who stands behind the pilots in the
    /// middle has the pilot's, a step to the right the copilot's, and with that taken, the pilot's again.
    #[test]
    fn the_nearest_free_seat_is_his() {
        let seats = Model::Phoenix.seats();
        let at = |x: f32, taken: &[usize]| nearest(seats, taken, Vec3::new(x, -2.6, -7.7), |i, s, feet| s.from(feet, if i == 0 { 1.9 } else { REACH }).is_some());
        assert_eq!((at(0.0, &[]), at(0.6, &[]), at(0.6, &[1]), at(-0.9, &[0])), (Some(0), Some(1), Some(0), None));
        assert_eq!(nearest(seats, &[], Vec3::new(0.0, -2.6, -8.7), |i, _, _| i < 2), Some(0), "both as near");
        assert_eq!(nearest(seats, &[], Vec3::ZERO, |_, _, _| false), None);
    }

    /// A body that isn't drawn, for what goes by who it is alone.
    fn somebody(character: usize) -> Player {
        Player::new(character)
    }

    /// Who sits is a passenger in his seat, and who flies isn't one; once the player is somebody else that one is a passenger at the controls, until the player
    /// is him again; and nobody is anything once he has got up.
    #[test]
    fn a_pilot_left_in_his_seat_is_a_passenger() {
        let _seats = alone();
        let ship = Entity::PLACEHOLDER;
        let (mut pilot, mut other) = (somebody(31), somebody(32));
        sit(&mut pilot, (ship, Model::Phoenix), 0, Transform::IDENTITY, None, true, false);
        sit(&mut other, (ship, Model::Phoenix), 1, Transform::IDENTITY, Some(Vec3::ZERO), false, false);
        assert!(!sits(&pilot) && flies(&pilot) == Some(Model::Phoenix) && seat_of(&pilot).is_none() && points(&pilot).is_none());
        assert!(sits(&other) && flies(&other).is_none() && seat_of(&other) == Some(Seat::Ship(Model::Phoenix, 1)) && points(&other).is_some());
        assert!(manned(ship) && at_the_controls(&pilot).is_none() && at_the_controls(&other).is_none());
        let (who, mut squad) = (pilot.who(), Squad(vec![pilot]));
        assert!(relieve(&squad) && !relieve(&squad), "once");
        let pilot = squad.0.pop().unwrap();
        assert!(pilot.who() == who && sits(&pilot) && at_the_controls(&pilot) == Some(ship));
        take_over(&pilot);
        assert!(flies(&pilot).is_some() && !sits(&pilot));
        leave(who);
        leave(other.who());
        assert!(!sits(&other) && flies(&pilot).is_none() && !manned(ship));
    }

    /// Who sits has his place at the seat's hips, in a ship that is anywhere and turned; who gets up stands where he is put and looks on as he did, and
    /// his camera is told of it once, whoever else gets up in the same frame. Another body with his name, a new round's, sits nowhere.
    #[test]
    fn his_place_is_the_seats() {
        let _seats = alone();
        let frame = Transform::from_xyz(40.0, 12.0, -7.0).with_rotation(Quat::from_rotation_y(1.0));
        let (mut p, mut mate) = (Player { cam_yaw: 2.0, ..somebody(33) }, somebody(34));
        sit(&mut p, (Entity::PLACEHOLDER, Model::Atlas), 6, frame, None, false, false);
        let hips = frame.compute_affine().inverse().transform_point3(p.position);
        // (the left wall's front seat in the gunner's room, which faces across the ship)
        let seat = Model::Atlas.seats()[6].at;
        assert!(hips.distance(seat + Vec3::new(HIPS.1, HIPS.0, 0.0)) < 1e-3, "{hips} at {seat}");
        assert!(wrap_angle(p.yaw - (1.0 - std::f32::consts::FRAC_PI_2)).abs() < 1e-4 && p.cam_yaw == 2.0);
        assert!(deck_in(&p, Entity::PLACEHOLDER) == Some(seat));
        change(p.who(), |s| s.body = Some(Entity::from_raw(7)));
        assert!(sits(&p), "his model is in another's hands");
        sit(&mut mate, (Entity::PLACEHOLDER, Model::Atlas), 7, frame, None, false, false);
        stand(&mut p, Vec3::new(1.0, 2.0, 3.0), 0.5, true);
        assert!(!sits(&p) && p.position == Vec3::new(1.0, 2.0 - GROUND, 3.0) && (p.yaw, p.cam_yaw) == (0.5, 2.0));
        stand(&mut mate, Vec3::new(4.0, 2.0, 3.0), 0.5, false);
        assert!(!sits(&mate) && !got_up(&mate) && got_up(&p) && !got_up(&p));
    }

    /// A pilot who gets up in a ship that leans is set down in her as she will be, level, and clear of who stands aboard where she will have him then.
    #[test]
    fn he_gets_up_in_the_ship_as_she_will_be() {
        let _seats = alone();
        // (a deck and nothing else, under the pilot's seat, with room all round the chair; she leans as far as she does in a turn, play_ship_flight.rs `vtol`)
        let seat = Model::Phoenix.seats()[0].at;
        let corner = |x: f32, z: f32| seat + Vec3::new(x, 0.0, z);
        let deck = [([corner(-4.0, -4.0), corner(-4.0, 4.0), corner(4.0, 4.0)], 2u8), ([corner(-4.0, -4.0), corner(4.0, 4.0), corner(4.0, -4.0)], 2u8)];
        let level = Transform::from_xyz(20.0, 30.0, 5.0);
        let leans = level.with_rotation(Quat::from_rotation_z(-0.45));
        let (a, ship) = world::Arena::flat(0.0).with_piece(&deck, leans.compute_matrix());
        assert_eq!(a.movable(ship, leans.compute_matrix()), Ok(()));
        let mut pilot = somebody(35);
        let who = pilot.who();
        sit(&mut pilot, (Entity::PLACEHOLDER, Model::Phoenix), 0, leans, None, true, false);
        let place = |others: Vec<Player>| {
            a.with_object_at(ship, level.compute_matrix(), || way_out(&a, who, ship, &level, &leans, &pilot, &Squad(others)))
        };
        let free = place(vec![]).expect("room on a level deck");
        assert!((free.y - level.transform_point(seat).y).abs() < 1e-3, "on the deck as it is when level: {free}");
        // (somebody is in the way where the deck will have taken him, and not where he is now)
        let here = |feet: Vec3| Player { position: feet - Vec3::Y * GROUND, ..somebody(36) };
        let now = leans.transform_point(level.compute_affine().inverse().transform_point3(free));
        assert!(now.distance(free) > 1.0);
        assert!(place(vec![here(now)]).is_some_and(|feet| feet.distance(free) > 1.0), "he will stand there");
        assert_eq!(place(vec![here(free)]), Some(free));
    }

    /// The hook reads as its doc says; a value that doesn't read is none.
    #[test]
    fn the_hook_names_seats() {
        let of = |v: &str| Seating::parse(v).map(|s| (s.seats, s.after));
        assert_eq!((of("2"), of("0, -,1@2.5")), (Some((vec![Some(2)], 1.0)), Some((vec![Some(0), None, Some(1)], 2.5))));
        for bad in ["", "a", "1,", "1@", "1@-2", "-1"] {
            assert_eq!(of(bad), None, "{bad:?}");
        }
    }
}
