//! The mover-trigger (#747, one of the classes #236 lists; viewer/docs/triggers/mover-triggers.md): a
//! child of play_triggers.rs, as the level-over and radar classes are. Its MOVE_ actions move its first
//! object along an axis, or turn it about one, from its start-transform over a time; STOP stops it. It
//! raises m02_a's bridge h_f34644ad as the first cell opens (the m02_a_1stcell script's 103 at 16 s: 3 m
//! in 1 s) and m02_c's h_052cb022 for the spy (timer376's TIMER_PULSE: 3 m in 20 s); m04_a's four,
//! m07_c's four (30 m down in 12 s), m14_c's two and m14_d's one move the same way. Written from the
//! code (todo/295-mission-flow/audit.md, gap 2, read again for #747). No footage shows a bridge rise
//! yet, so the timing is the code's.
//!
//! The game's (vtable 0x396320, made by the constructor FUN_001fcc60):
//!  * its parser FUN_002051a0 reads its attributes (`data::MoverTrigger`): move-type, move-axis, the
//!    end h_199862f8, start-amount, h_f4d2bb39 (`move-speed`, which is the travel time in seconds),
//!    amount, state, the start-transform, part-name, h_e6579f99 (running) and h_e0d3580b;
//!  * its link (vtable +0x30, 0x205110), after the base's (FUN_001febb0): its first object
//!    (FUN_001fb020), and a part of that object's model by `part-name` unless the name is the object's
//!    own (FUN_00235d50); then the amount is put on it once (FUN_00205350). On all 16 that is where the
//!    level places the object, so nothing moves (`Mover::new`);
//!  * its handler FUN_002058c0: disabled, the base's (FUN_001ff0f0, FUN_001ff000); enabled, for each
//!    entry that answers, STOP (4) stops it, and MOVE_FORWARD (30), _LOOP (31), _OSCILLATE (32),
//!    MOVE_BACKWARD (33), _LOOP (34) and _OSCILLATE (35) set its mode (+0xa0, the action less 30) and
//!    start it (+0x98), with h_e0d3580b taking the object's transform as the start-transform then; the
//!    entry is counted (FUN_001feac0). Every other action, OPERATE among them, is the base's, and
//!    nothing moves (`Mover::act`): m02_b's mover, m02_c's second and m07_b's spinner have only
//!    OPERATE, so they never move;
//!  * its update FUN_00205b20 (vtable +0x1c): the base's first (its FIRST_UPDATE); then, enabled and
//!    running, its amount steps toward the end (state 0) or start-amount (state 1; modes 3-5 the other
//!    way round) at (end - start-amount) / move-speed a second, or the whole of it a second for a
//!    move-speed of 0 or less (FUN_00205ac0). At a limit, modes 0 and 3 stop, 1 and 4 go back to the
//!    other end, and 2 and 5 turn round (the state turned over). Then the amount is kept between the
//!    two (FUN_00205a70) and put on the object (FUN_00205350, `Mover::pose`), every frame it runs.
//!
//! What it moves (FUN_00205350): a part controller (+0x9c, the part the link found) when there is one;
//! else the object: move-type 0 along a world axis, 1 along its own, 2 and 3 turned about the world's
//! axis or its own. 14 of the 16 name their object as the part, so the link takes the object; m02_b's
//! (never moved) and m14_d's name none. The part path isn't run here: no level is known to need it
//! (m14_d's is the one to check, mover-triggers.md). The pose is put at the end of the triggers'
//! frame (`Triggers::put_movers`), with the object's collision, its model and its scenery record
//! (play_moving.rs `move_placed`, #553), and the sound-triggers on the object follow it
//! (`Triggers::object_moved`), before the characters step: a character on the deck is lifted
//! with it (play.rs's ground loop) and carried along (`Arena::carry`), as on BF_TEST_MOVE_OBJECT's
//! slide.
//!
//! Test hooks: BF_TRIGGER_LOG=1 says when one starts, stops or gets to a limit; BF_MOVING_LOG=1
//! prints each move of its object.

use super::*;

/// One degree in radians as default.xbe has it (0x3a4fe0, 0x3c8efa35). A turn (move-type 2 or 3) is
/// multiplied by it twice: FUN_00205350 takes the amount from degrees to radians and FUN_0020e020,
/// which builds the turn about the axis (FUN_0013e800, FUN_00039380, FUN_0020e080), does it again. A
/// turn of 1800 (m07_b's spinner, which never runs) is 31.4 degrees.
const DEGREE: f32 = f32::from_bits(0x3C8E_FA35);

/// How close (in each of the matrix's numbers) the link's pose must be to the object's placement to
/// count as no move (`Mover::new`). Reloaded's own: on all 16 the two are the same floats.
const SAME_POSE: f32 = 1e-5;

/// A mover-trigger as it runs (see the module notes).
pub(super) struct Mover {
    /// its attributes as they stand (`data::MoverTrigger`): the amount, the state, the start-transform
    /// and whether it runs change as it goes
    pub(super) m: data::MoverTrigger,
    /// +0xa0: what its last MOVE_ action asked, the action less MOVE_FORWARD (0 forward, 1 forward
    /// and back to the start, 2 forward and back, 3-5 the same three backward); 0 from its constructor
    pub(super) mode: i64,
    /// its first object (FUN_001fb020, the first name of its list), as the level places it: its
    /// index in `Level::objects` and its placement. None for none (m02_c's h_0df0803c lists no
    /// object) or a name that isn't a placed object
    pub(super) object: Option<(u32, Mat4)>,
    /// where it last put the object (its placement until then): the object's transform the next pose
    /// is worked out from (FUN_00205350 reads the object's own; nothing else moves these objects in
    /// play)
    pub(super) at: Mat4,
    /// the update (or the link) has a pose for the object that the world doesn't have yet
    /// (`Triggers::put_movers`)
    pub(super) pending: bool,
    /// what the world has of the object, once its first move has found it (`Found`)
    found: Option<Found>,
}

/// A mover's object in the world, found at its first move (`Triggers::put_movers`).
#[derive(Clone, Copy)]
struct Found {
    /// its collision moves with it (`Arena::movable`): not for one with none, whose model alone moves
    solid: bool,
    /// its drawn model's root (`LevelObject`), if it has one
    root: Option<Entity>,
}

/// What a mover's step did at a limit (`Mover::step`), for the log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Limit {
    /// modes 0 and 3: it stopped there
    Stopped,
    /// modes 1 and 4: it went back to the other end, and runs on
    Looped,
    /// modes 2 and 5: it turned round, and runs on
    Turned,
}

impl Mover {
    /// A mover-trigger as the map starts (FUN_001fcc60 and its parser, then its link 0x205110): its
    /// attributes, mode 0, and its first object at its placement. The link puts the amount on the
    /// object once: pending when that moves it (not on any of the 16: `SAME_POSE`).
    pub(super) fn new(m: &data::MoverTrigger, object: Option<(u32, Mat4)>) -> Mover {
        let at = object.map_or(Mat4::IDENTITY, |o| o.1);
        let mut mover = Mover { m: *m, mode: 0, object, at, pending: false, found: None };
        mover.pending = object.is_some() && !mover.pose(at).abs_diff_eq(at, SAME_POSE);
        mover
    }

    /// FUN_002058c0 on one entry's action, the mover enabled: STOP stops it; MOVE_FORWARD to
    /// MOVE_BACKWARD_OSCILLATE set its mode and start it, and with h_e0d3580b the object's transform
    /// (`at`) becomes its start-transform. False for any other action, the base's: nothing moves.
    pub(super) fn act(&mut self, action: i64) -> bool {
        match action {
            act::STOP => self.m.running = false,
            act::MOVE_FORWARD..=act::MOVE_BACKWARD_OSCILLATE => {
                self.mode = action - act::MOVE_FORWARD;
                self.m.running = true;
            }
            _ => return false,
        }
        if self.m.takes_start && self.m.running && self.object.is_some() {
            self.m.start_transform = self.at;
        }
        true
    }

    /// FUN_00205b20's step over `dt` s, for a mover enabled and running: the amount moved toward the
    /// end or the start at its rate (`advance`); at the limit, what its mode does there; then kept
    /// between the two (`clamp`), and the pose left for the world (`pending`). The limit it got to
    /// and what it did there, if it got to one.
    pub(super) fn step(&mut self, dt: f32) -> Option<(f32, Limit)> {
        let range = self.m.end - self.m.start;
        let rate = if self.m.time > 0.0 { range / self.m.time } else { range };
        // (modes 3-5 run the other way: state 0 toward the start)
        let toward = if self.mode >= 3 { i64::from(self.m.state == 0) } else { self.m.state };
        let reached = match toward {
            0 => advance(&mut self.m.amount, rate * dt, self.m.end).then_some((self.m.end, self.m.start)),
            1 => advance(&mut self.m.amount, -(rate * dt), self.m.start).then_some((self.m.start, self.m.end)),
            _ => None,
        };
        let mut what = None;
        if let Some((limit, other)) = reached {
            // (the jump table at 0x205c3c)
            self.m.amount = limit;
            what = match self.mode {
                0 | 3 => {
                    self.m.running = false;
                    Some((limit, Limit::Stopped))
                }
                1 | 4 => {
                    self.m.amount = other;
                    Some((limit, Limit::Looped))
                }
                2 | 5 => {
                    self.m.state = i64::from(self.m.state == 0);
                    Some((limit, Limit::Turned))
                }
                _ => None,
            };
        }
        self.m.amount = clamp(self.m.amount, self.m.start, self.m.end);
        self.pending = true;
        what
    }

    /// FUN_00205350's object path: where the amount puts the object, from `now` (its transform as it
    /// is). Move-type 0: its position with the move-axis's coordinate the start-transform's plus the
    /// amount, the other two and its turn its own. 1: the start-transform's position plus the amount
    /// along the object's own move-axis (`now`'s: FUN_0001fd10, FUN_0001fc40 and FUN_0001fdd0 take
    /// its transform's columns), its turn its own. 2 and 3: the start-transform's turn turned by the
    /// amount (`DEGREE`, twice) about the world's move-axis (2: the turn times the start's,
    /// FUN_002334b0) or its own (3: the start's times the turn), its position its own (vtable +0x4c).
    /// An axis past 2 or another move-type leaves it as it is (the game sets an unset vector or turn
    /// then; none in the data).
    pub(super) fn pose(&self, now: Mat4) -> Mat4 {
        let start = self.m.start_transform;
        let Some(k) = usize::try_from(self.m.axis).ok().filter(|&k| k < 3) else { return now };
        match self.m.move_type {
            0 => {
                let mut p = now.w_axis;
                p[k] = start.w_axis[k] + self.m.amount;
                Mat4::from_cols(now.x_axis, now.y_axis, now.z_axis, p)
            }
            1 => {
                let p = start.w_axis.truncate() + self.m.amount * now.col(k).truncate();
                Mat4::from_cols(now.x_axis, now.y_axis, now.z_axis, p.extend(1.0))
            }
            2 | 3 => {
                let angle = self.m.amount * DEGREE * DEGREE;
                let turn = match k {
                    0 => Mat3::from_rotation_x(angle),
                    1 => Mat3::from_rotation_y(angle),
                    _ => Mat3::from_rotation_z(angle),
                };
                let s = Mat3::from_mat4(start);
                let r = if self.m.move_type == 2 { turn * s } else { s * turn };
                Mat4::from_cols(r.x_axis.extend(0.0), r.y_axis.extend(0.0), r.z_axis.extend(0.0), now.w_axis)
            }
            _ => now,
        }
    }

    /// What it does as it runs, for the log: the way it moves its object and how fast.
    pub(super) fn describe(&self) -> String {
        let axis = ["x", "y", "z"].get(self.m.axis as usize).copied().unwrap_or("?");
        let (to, from) = if (self.mode >= 3) == (self.m.state == 0) { (self.m.start, self.m.end) } else { (self.m.end, self.m.start) };
        let way = match self.mode % 3 {
            1 => format!(", then back to {from} and again"),
            2 => format!(", then back toward {from} and on"),
            _ => String::new(),
        };
        let time = if self.m.time > 0.0 { format!("{} s", self.m.time) } else { "1 s (its move-speed is 0)".into() };
        let how = match self.m.move_type {
            0 => format!("along the world's {axis}"),
            1 => format!("along its own {axis}"),
            2 => format!("turned about the world's {axis} (degrees, taken to radians twice)"),
            3 => format!("turned about its own {axis} (degrees, taken to radians twice)"),
            t => format!("by move-type {t} (nothing)"),
        };
        format!("{how} from {} toward {to}{way} (the whole way, {} to {}, in {time})", self.m.amount, self.m.start, self.m.end)
    }
}

/// FUN_00205ac0: `amount` moved by `step`; true when that took it to `limit` or past it, from below or
/// from above. From exactly at it, false: a move that is already at its end runs on there, clamped
/// (FUN_00205b20 never stops it).
fn advance(amount: &mut f32, step: f32, limit: f32) -> bool {
    let old = *amount;
    *amount = old + step;
    (old < limit && *amount >= limit) || (old > limit && *amount <= limit)
}

/// FUN_00205a70: the amount kept between start-amount and the end, whichever way round they are.
fn clamp(amount: f32, start: f32, end: f32) -> f32 {
    amount.max(start.min(end)).min(start.max(end))
}

impl Triggers {
    /// FUN_002058c0: a mover-trigger (see the module notes).
    pub(super) fn mover(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let action = self.live[i].t.entries[j].action;
            let ClassState::Mover(m) = &mut self.live[i].state else { return };
            if !m.act(action) {
                self.base_and_after(i, &ev);
                continue;
            }
            if self.log {
                let ClassState::Mover(m) = &self.live[i].state else { return };
                let name = self.live[i].t.objects.first().map_or("nothing (it lists no object)".to_string(), |&o| self.label(o));
                let object = match m.object {
                    Some((o, _)) => format!("{name} (object {o})"),
                    None => format!("{name}, not a placed object,"),
                };
                let what = if m.m.running { format!("moves {object} {}", m.describe()) } else { format!("stops {object} at {}", m.m.amount) };
                println!("t {:.2}: {} {} on {}: {what}", self.log_clock, self.who(i), act::name(action), sig::name(ev.signal));
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// FUN_00205b20: a mover-trigger's update (see the module notes): the base's, then, enabled and
    /// running, its step (`Mover::step`).
    pub(super) fn mover_update(&mut self, i: usize, dt: f32) {
        self.base_update(i);
        if !self.live[i].enabled {
            return;
        }
        let ClassState::Mover(m) = &mut self.live[i].state else { return };
        if !m.m.running {
            return;
        }
        let Some((at, limit)) = m.step(dt) else { return };
        if self.log {
            let ClassState::Mover(m) = &self.live[i].state else { return };
            let what = match limit {
                Limit::Stopped => "it stops there".to_string(),
                Limit::Looped => format!("back to {}, on again", m.m.amount),
                Limit::Turned => "it turns round".to_string(),
            };
            println!("t {:.2}: {} has got to {at}: {what}", self.log_clock, self.who(i));
        }
    }

    /// The poses the mover-triggers' updates (and links) left this frame, put on their objects (the
    /// game's FUN_00205350 sets them in the update; here at the end of `run`, before the characters
    /// step, as BF_TEST_MOVE_OBJECT's slide puts its object before them): each object's collision made
    /// movable at its placement at its first move (`Arena::movable`) and moved with its model and its
    /// scenery record (play_moving.rs `move_placed`); the sound-triggers on it told where it is
    /// (`Triggers::object_moved`, FUN_00205fb0). They wait while the scenery's list isn't made
    /// (`Scenery::is_ready`: it finds a breakable's model by where it stands, and the 16 objects have
    /// hit points). A pose where the object is moves nothing. BF_MOVING_LOG prints each move.
    pub(super) fn put_movers(&mut self, roots: &Query<(Entity, &LevelObject)>, transforms: &mut Query<&mut Transform>,
                             scenery: &mut crate::scenery::Scenery) {
        if self.movers.is_empty() || !scenery.is_ready() {
            return;
        }
        let Some(arena) = bf_viewer::arena::arena() else { return };
        let log = std::env::var("BF_MOVING_LOG").is_ok();
        for k in 0..self.movers.len() {
            let i = self.movers[k];
            let ClassState::Mover(m) = &mut self.live[i].state else { continue };
            if !std::mem::take(&mut m.pending) {
                continue;
            }
            let Some((object, placement)) = m.object else { continue };
            let to = m.pose(m.at);
            if to == m.at {
                continue;
            }
            m.at = to;
            let first = m.found.is_none();
            let found = *m.found.get_or_insert_with(|| Found {
                solid: arena.movable(object, placement).is_ok(),
                root: roots.iter().find(|(_, l)| l.0 == object).map(|(e, _)| e),
            });
            // (an arena put in since, without it: made movable again)
            if found.solid && arena.moving_place(object).is_none() {
                let _ = arena.movable(object, placement);
            }
            let cost = crate::moving::move_placed(&arena, object, Transform::from_matrix(to), found.root, transforms, scenery);
            // a sound-trigger whose first object this is plays where the object is now, and its voice
            // follows it (FUN_00205fb0), as on an object a script moves: m07_c's h_133f6a6c,
            // h_09d28b3b and h_ee50cfe8 on h_01635c74, which trigger_mover307 sinks 30 m
            if let Some(&name) = self.live[i].t.objects.first() {
                self.object_moved(name, to.w_axis.truncate());
            }
            if log {
                let who = self.who(i);
                if first {
                    println!("t {:.3}: {who} moves object {object}{}{}", self.log_clock,
                             if found.solid { "" } else { ": it has no collision, only its model moves" }, if found.root.is_none() { ", no model" } else { "" });
                }
                println!("t {:.3}: {who}: object {object} at {:.3}: its collision moved in {cost:.1} us", self.log_clock, to.w_axis.truncate());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::live as tests_live;

    /// m02_a's trigger_mover516 (h_12c9d741) as the level has it: up (move-type 0, axis y) to 3 in 1 s
    /// from its start-transform, which is the bridge h_f34644ad's placement (levels-m02_a.xml 2059, 6821).
    fn bridge() -> (data::MoverTrigger, Mat4) {
        let place = bf_viewer::bf::level::transform(&[0.78279, 0.149721, -0.604006, -0.167766, 0.985461, 0.026852, 0.599244, 0.080313, 0.796527,
                                                      -46.50946, 14.25171, -103.5335]).unwrap();
        let m = data::MoverTrigger { move_type: 0, axis: 1, end: 3.0, start: 0.0, time: 1.0, amount: 0.0, state: 0, start_transform: place, part: 0xF346_44AD,
                                     running: false, takes_start: false };
        (m, place)
    }

    /// Steps `m` `n` frames of `dt` s while it runs: what it did at each limit it got to, in order.
    fn run(m: &mut Mover, n: usize, dt: f32) -> Vec<Limit> {
        (0..n).filter_map(|_| if m.m.running { m.step(dt).map(|(_, l)| l) } else { None }).collect()
    }

    /// The link puts the amount where the level places the object (nothing pending), and MOVE_FORWARD
    /// takes m02_a's bridge up 3 m in 1 s, 0.2 m a frame at 15 fps, and stops it there: only its
    /// height changes, from its start-transform's, its x, z and turn its own.
    #[test]
    fn the_bridge_rises_3_m_in_1_s() {
        let (data, place) = bridge();
        let mut m = Mover::new(&data, Some((7, place)));
        assert!(!m.pending, "the link moves nothing");
        assert!(!m.m.running);
        assert!(m.act(act::MOVE_FORWARD));
        assert!(m.m.running && m.mode == 0);
        assert_eq!(m.step(1.0 / 15.0), None);
        assert!((m.m.amount - 0.2).abs() < 1e-6);
        let p = m.pose(m.at);
        assert!((p.w_axis.y - (14.25171 + 0.2)).abs() < 1e-5);
        assert_eq!((p.w_axis.x, p.w_axis.z), (place.w_axis.x, place.w_axis.z));
        assert_eq!((p.x_axis, p.y_axis, p.z_axis), (place.x_axis, place.y_axis, place.z_axis));
        assert_eq!(run(&mut m, 14, 1.0 / 15.0), vec![Limit::Stopped], "at 3 by the 15th frame");
        assert_eq!(m.m.amount, 3.0);
        assert!(!m.m.running);
        assert!((m.pose(m.at).w_axis.y - 17.25171).abs() < 1e-5);
    }

    /// STOP stops it where it is; the next MOVE_FORWARD goes on from there. A MOVE_FORWARD at its end
    /// runs on there without stopping (FUN_00205ac0 is false from exactly at the limit), clamped.
    #[test]
    fn stop_stops_it_and_a_move_goes_on_from_there() {
        let (data, place) = bridge();
        let mut m = Mover::new(&data, Some((7, place)));
        m.act(act::MOVE_FORWARD);
        run(&mut m, 5, 0.1);
        assert!(m.act(act::STOP));
        assert!(!m.m.running);
        assert!((m.m.amount - 1.5).abs() < 1e-5);
        assert!(run(&mut m, 5, 0.1).is_empty());
        assert!((m.m.amount - 1.5).abs() < 1e-5, "stopped");
        m.act(act::MOVE_FORWARD);
        assert_eq!(run(&mut m, 6, 0.1), vec![Limit::Stopped]);
        assert_eq!(m.m.amount, 3.0);
        m.act(act::MOVE_FORWARD);
        assert_eq!(run(&mut m, 10, 0.1), vec![], "at its end it runs on");
        assert!(m.m.running);
        assert_eq!(m.m.amount, 3.0, "clamped");
    }

    /// MOVE_FORWARD_LOOP goes back to the start at the end and runs on; MOVE_FORWARD_OSCILLATE turns
    /// round there (its state turned over) and again at the start.
    #[test]
    fn a_loop_starts_again_and_an_oscillation_turns_round() {
        let (data, place) = bridge();
        let mut m = Mover::new(&data, Some((7, place)));
        m.act(act::MOVE_FORWARD + 1);
        assert_eq!(m.mode, 1);
        assert_eq!(run(&mut m, 10, 0.25), vec![Limit::Looped, Limit::Looped]);
        assert!(m.m.running);
        assert!((m.m.amount - 1.5).abs() < 1e-5, "4 frames a lap, two laps and half of the third: {}", m.m.amount);
        let mut m = Mover::new(&data, Some((7, place)));
        m.act(act::MOVE_FORWARD + 2);
        assert_eq!(run(&mut m, 4, 0.25), vec![Limit::Turned]);
        assert_eq!((m.m.amount, m.m.state), (3.0, 1));
        assert_eq!(run(&mut m, 2, 0.25), vec![]);
        assert!((m.m.amount - 1.5).abs() < 1e-5, "on its way back: {}", m.m.amount);
        assert_eq!(run(&mut m, 2, 0.25), vec![Limit::Turned]);
        assert_eq!((m.m.amount, m.m.state), (0.0, 0));
        assert!(m.m.running);
    }

    /// MOVE_BACKWARD runs toward the start at state 0 (m14_d's USER_SIGNAL2 after its forward), and
    /// stops there; its loop and oscillation go the same way round. From the start it stays there,
    /// clamped.
    #[test]
    fn backward_runs_toward_the_start() {
        let (mut data, place) = bridge();
        data.amount = 3.0;
        let mut m = Mover::new(&data, Some((7, place)));
        assert!(m.pending, "the link lifts it to its amount");
        m.act(act::MOVE_FORWARD + 3);
        assert_eq!(m.mode, 3);
        assert_eq!(run(&mut m, 3, 0.5), vec![Limit::Stopped]);
        assert_eq!((m.m.amount, m.m.running), (0.0, false));
        m.act(act::MOVE_FORWARD + 3);
        assert_eq!(run(&mut m, 3, 0.5), vec![]);
        assert_eq!(m.m.amount, 0.0, "clamped at the start");
        let mut m = Mover::new(&data, Some((7, place)));
        m.act(act::MOVE_BACKWARD_OSCILLATE);
        assert_eq!(m.mode, 5);
        assert_eq!(run(&mut m, 2, 0.5), vec![Limit::Turned]);
        assert_eq!((m.m.amount, m.m.state), (0.0, 1));
        assert_eq!(run(&mut m, 1, 0.5), vec![]);
        assert_eq!(m.m.amount, 1.5, "state 1 in a backward mode: toward the end");
    }

    /// A move-speed of 0 (or less) takes the whole way in one second.
    #[test]
    fn a_move_speed_of_0_takes_a_second() {
        let (mut data, place) = bridge();
        data.time = 0.0;
        data.end = 6.0;
        let mut m = Mover::new(&data, Some((7, place)));
        m.act(act::MOVE_FORWARD);
        m.step(0.5);
        assert_eq!(m.m.amount, 3.0);
        assert_eq!(m.step(0.5), Some((6.0, Limit::Stopped)));
        data.time = -2.0;
        let mut m = Mover::new(&data, Some((7, place)));
        m.act(act::MOVE_FORWARD);
        m.step(0.25);
        assert_eq!(m.m.amount, 1.5);
    }

    /// Move-type 1 moves from the start-transform's position along the object's own axis (its
    /// transform's column): the bridge's tilted y.
    #[test]
    fn move_type_1_goes_along_its_own_axis() {
        let (mut data, place) = bridge();
        data.move_type = 1;
        data.amount = 2.0;
        let m = Mover::new(&data, Some((7, place)));
        let p = m.pose(place);
        let want = place.w_axis.truncate() + 2.0 * Vec3::new(0.149721, 0.985461, 0.080313);
        assert!(p.w_axis.truncate().distance(want) < 1e-5, "{:?}", p.w_axis);
        assert_eq!((p.x_axis, p.y_axis, p.z_axis), (place.x_axis, place.y_axis, place.z_axis));
        data.axis = 3;
        assert_eq!(Mover::new(&data, Some((7, place))).pose(place), place, "an axis past z moves nothing");
    }

    /// Move-types 2 and 3 turn the start-transform's turn by the amount, in degrees taken to radians
    /// twice (1800 is 31.4 degrees): 2 about the world's axis, 3 about the object's own; the position
    /// stays the object's.
    #[test]
    fn move_types_2_and_3_turn_it() {
        let start = Mat4::from_rotation_translation(Quat::from_rotation_x(0.5), Vec3::new(1.0, 2.0, 3.0));
        let data = data::MoverTrigger { move_type: 2, axis: 1, end: 1800.0, start: 0.0, time: 10.0, amount: 1800.0, state: 0, start_transform: start,
                                        part: 0, running: false, takes_start: false };
        let angle = 1800.0 * DEGREE * DEGREE;
        assert!((angle.to_degrees() - 31.416).abs() < 1e-3, "{}", angle.to_degrees());
        let now = Mat4::from_translation(Vec3::new(5.0, 6.0, 7.0));
        let world = Mover::new(&data, None).pose(now);
        assert!(world.abs_diff_eq(Mat4::from_translation(Vec3::new(5.0, 6.0, 7.0)) * Mat4::from_rotation_y(angle) * Mat4::from_rotation_x(0.5), 1e-5));
        let own = Mover::new(&data::MoverTrigger { move_type: 3, ..data }, None).pose(now);
        assert!(own.abs_diff_eq(Mat4::from_translation(Vec3::new(5.0, 6.0, 7.0)) * Mat4::from_rotation_x(0.5) * Mat4::from_rotation_y(angle), 1e-5));
        assert!(!world.abs_diff_eq(own, 1e-3), "the two turns differ when the start is turned");
        assert_eq!(Mover::new(&data::MoverTrigger { move_type: 4, ..data }, None).pose(now), now, "another move-type moves nothing");
    }

    /// h_e0d3580b: a MOVE_ action takes the object's transform as it is as the start-transform (a STOP
    /// doesn't), so the amount is measured from where it stands.
    #[test]
    fn h_e0d3580b_takes_the_start_from_the_object() {
        let (mut data, place) = bridge();
        data.takes_start = true;
        data.start_transform = Mat4::IDENTITY;
        let mut m = Mover::new(&data, Some((7, place)));
        assert!(m.pending, "the link puts it at y = 0 + 0");
        m.at = place;
        m.act(act::STOP);
        assert_eq!(m.m.start_transform, Mat4::IDENTITY);
        m.act(act::MOVE_FORWARD);
        assert_eq!(m.m.start_transform, place);
        m.step(0.5);
        assert!((m.pose(m.at).w_axis.y - (14.25171 + 1.5)).abs() < 1e-5);
    }

    /// FUN_00205ac0 is true once the amount gets to its limit or past it, from either side, and false
    /// from exactly at it; FUN_00205a70 keeps it between the two ends either way round.
    #[test]
    fn the_step_and_the_clamp() {
        let mut a = 2.9;
        assert!(advance(&mut a, 0.2, 3.0));
        assert!((a - 3.1).abs() < 1e-6);
        let mut a = 3.0;
        assert!(!advance(&mut a, 0.2, 3.0), "from the limit itself");
        let mut a = 0.1;
        assert!(advance(&mut a, -0.1, 0.0));
        let mut a = -29.0;
        assert!(advance(&mut a, -2.5, -30.0), "m07_c's 30 m down");
        assert_eq!(clamp(3.2, 0.0, 3.0), 3.0);
        assert_eq!(clamp(-0.5, 0.0, 3.0), 0.0);
        assert_eq!(clamp(-31.0, 0.0, -30.0), -30.0);
        assert_eq!(clamp(1.0, 0.0, -30.0), 0.0);
        assert_eq!(clamp(-12.0, 0.0, -30.0), -12.0);
    }

    /// Through the handler: OPERATE (m07_b's spinner's only action) goes to the base and moves
    /// nothing, uncounted; MOVE_FORWARD starts it and counts the entry; disabled, it runs only the
    /// base's actions; its update steps it while it's enabled and running, and leaves the pose for
    /// the world.
    #[test]
    fn operate_moves_nothing_and_move_forward_starts_it() {
        let (data, place) = bridge();
        let mover = 0x12C9_D741;
        let mut tr = Triggers::default();
        tr.live.push(tests_live(h("mover-trigger"), mover, Class::Mover(data), ClassState::Mover(Box::new(Mover::new(&data, Some((7, place))))),
                                &[(sig::ENTER_DETECTOR, act::OPERATE), (sig::TIMER_PULSE, act::MOVE_FORWARD)], &[]));
        tr.by_name.insert(mover, 0);
        tr.movers.push(0);
        let state = |tr: &Triggers| match &tr.live[0].state { ClassState::Mover(m) => (m.m.running, m.m.amount, m.pending), _ => unreachable!() };
        tr.deliver(0, Ev::new(sig::ENTER_DETECTOR, 0));
        tr.update(0, 0.5, &[]);
        assert_eq!(state(&tr), (false, 0.0, false), "OPERATE moves nothing");
        assert_eq!(tr.live[0].t.entries[0].used, 0, "the base's: not counted");
        tr.live[0].enabled = false;
        tr.deliver(0, Ev::new(sig::TIMER_PULSE, 0));
        assert_eq!(state(&tr), (false, 0.0, false), "disabled: the base's actions only");
        tr.live[0].enabled = true;
        tr.deliver(0, Ev::new(sig::TIMER_PULSE, 0));
        assert_eq!(tr.live[0].t.entries[1].used, 1);
        tr.update(0, 0.5, &[]);
        assert_eq!(state(&tr), (true, 1.5, true));
        tr.live[0].enabled = false;
        tr.update(0, 0.5, &[]);
        assert_eq!(state(&tr).1, 1.5, "a disabled mover stands");
    }
}
