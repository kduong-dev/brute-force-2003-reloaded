//! Vehicles (#985, #973): the body's way in and out of the chopper and the transport: the design's own motions
//! (todo/chopper-interior/anim/rig.py, moves.py; todo/973-transport-interior/anim/), played on a character's skeleton.
//!
//! **What the real game does: nothing like it.** The pilot is put in the chopper's seat at once (#985, play_chopper.rs) and
//! there are no in-between poses to follow, so every frame of these motions is **Reloaded's own design**, approved by the
//! product owner: the attack chopper's climb up its steps on the left side to the pilot's seat (`chop_in`, 3.10 s, and its
//! reverse `chop_out`, 3.60 s) and the transport's climb up its ladder to the pilot's seat (`trans_in`, 5.40 s, `trans_out`,
//! 5.20 s). **Cut to the climbs and the seat** (the product owner's choice): the design's walks to and from the steps,
//! through the aisle and out of the door are left out, so each move is the climb, the sit and the swing alone; the chopper's
//! exit then holds its last pose at the foot of the steps through a closing wait (`close`) while the door shuts and the steps
//! fold away.
//!
//! **The rig** (`Rig`) is the design's procedural rig on the engine's `Character`: the idle grip (`Sc_w1_idle`, the walk clip's
//! where a model lacks it), the design's arm poses (stand, sit, ride) from it, two-bone reach (IK) for feet and hands, and the
//! stand's hip height and ankle height from the skinned model. Every motion piece (`Climb`, `Sit`, `Swing`, `Wait`) gives the
//! skeleton's world transforms in the vehicle's frame for a share `0..1` of its stretch; a `Move` runs them in order with the
//! design's 0.2 s ease out of each piece into the next, and gives, for each moment, the seat's slide and turn and the attack
//! chopper's door and steps' open share.
//!
//! **Hooked into the player** (play_chopper_board.rs): the body is drawn while a move plays (not hidden, not parked), its
//! root placed at the animated root (so the follow camera goes with it), and the pose written on the skeleton after
//! `vehicle_seated::pose`. `T` below is the move's whole length, the game's own countdown ring (`play_special_use.rs`
//! `ring_hud`) shown over it by `play_chopper_board.rs`.
//!
//! **Coordinates.** All positions are in the vehicle's own frame, the one the cockpit design uses (play_cockpit_design.rs):
//! x right, y up, z to the tail (nose at -z), ground at y=0 for the chopper (the transport's origin is 2.27 m over its
//! ground); yaw degrees about +y, 0 facing the nose. The door and seat node formulas are the design's (`chopint.py`).

use bf_viewer::bf::character::{Character, Game};
use bf_viewer::bf::hash::h;

use super::*;

type Local = Vec<(Quat, Vec3)>;

/// The cockpit floor's height in the chopper's frame (play_cockpit_design.rs `FLOOR`).
pub(super) const FL: f32 = 2.5;
/// The seat at the controls, slid back for the pilot to get in, and turned to him (moves.py).
pub(super) const SEAT_Z: f32 = -5.0;
pub(super) const BACK_Z: f32 = -4.45;
pub(super) const TURN: f32 = 115.0;
/// The chopper's steps and door (moves.py, chopint.py): the foot of the steps at `ZZ`, their top on the sill.
pub(super) const ZZ: f32 = -2.2;
pub(super) const STEP_A: [f32; 2] = [-2.02, 2.47];
pub(super) const STEP_B: [f32; 2] = [-2.96, 0.34];
/// The side door's hinge (x, y) along the hull: its arms push it out 0.4 m, then it swings 86 degrees out and up.
const DOOR_HINGE: [f32; 2] = [-1.62, 4.24];
pub(super) const DOOR_OUT: f32 = 0.4;
pub(super) const DOOR_SWING: f32 = -86.0;
/// The transport's cabin: its floor, its ladder's foot and the ladder's rungs' line (973 moves.py).
pub(super) const CF: f32 = -1.9;
pub(super) const LZ: f32 = -3.52;

const UP: Vec3 = Vec3::Y;
const BLEND: f32 = 0.2;

fn rad(d: f32) -> f32 { d.to_radians() }
fn rot(axis: Vec3, deg: f32) -> Quat { Quat::from_axis_angle(axis.normalize(), rad(deg)) }
fn ry(yaw: f32) -> Quat { Quat::from_rotation_y(rad(yaw)) }
fn fwd(yaw: f32) -> Vec3 { let a = rad(yaw); Vec3::new(-a.sin(), 0.0, -a.cos()) }
pub(super) fn ease(s: f32) -> f32 { let s = s.clamp(0.0, 1.0); s * s * (3.0 - 2.0 * s) }
/// Python's round: halves to even (moves.py's ladder holds snap to the rungs).
fn round_even(x: f32) -> f32 {
    let r = x.round();
    if (x - x.trunc()).abs() == 0.5 && r % 2.0 != 0.0 { r - x.signum() } else { r }
}
fn pos(w: &[Mat4], b: usize) -> Vec3 { w[b].w_axis.truncate() }
fn between(a: Vec3, b: Vec3) -> Quat {
    let (a, b) = (a.normalize_or_zero(), b.normalize_or_zero());
    if a.cross(b).length() < 1e-7 { return Quat::IDENTITY; }
    Quat::from_rotation_arc(a, b)
}
fn mix_local(a: &Local, b: &Local, s: f32) -> Local {
    if s <= 0.0 { return a.clone(); }
    if s >= 1.0 { return b.clone(); }
    a.iter().zip(b).map(|(x, y)| (x.0.slerp(y.0, s), x.1.lerp(y.1, s))).collect()
}

/// The bones a move uses, by name (rig.py `B`), the subtrees `turn` turns, and the design's arm poses.
pub(super) struct Rig {
    pub(super) root: usize,
    kids: Vec<Vec<usize>>,
    /// Bind pose with the design's standing arms and the idle grip's fingers.
    pub(super) stand: Local,
    sit: Local,
    ride: Local,
    pub(super) hip: f32,
    pub(super) ank: f32,
    foot_r: [Quat; 2],
    spine: [usize; 3],
    neck: usize,
    thigh: [usize; 2],
    calf: [usize; 2],
    foot: [usize; 2],
    upper: [usize; 2],
    fore: [usize; 2],
    hand: [usize; 2],
}

#[derive(Clone, Copy)]
enum Arms { Stand, Sit, Ride }

impl Rig {
    /// `None` when the model lacks the squad skeleton's bones or its walk clip (the chopper's pilot is always one of the squad's).
    pub(super) fn new(model: &Character, game: &Game) -> Option<Rig> {
        let bone = |name: &str| model.bones.iter().position(|&b| b == h(&format!("Bip01 {name}")));
        let root = model.parent.iter().position(|p| p.is_none())?;
        let side = |name: &str| -> Option<[usize; 2]> { Some([bone(&format!("L {name}"))?, bone(&format!("R {name}"))?]) };
        let spine = [bone("Spine")?, bone("Spine1")?, bone("Spine2")?];
        let neck = bone("Neck")?;
        let (thigh, calf, foot) = (side("Thigh")?, side("Calf")?, side("Foot")?);
        let (upper, fore, hand) = (side("UpperArm")?, side("Forearm")?, side("Hand")?);
        let mut kids: Vec<Vec<usize>> = vec![vec![]; model.bones.len()];
        for b in 0..model.bones.len() {
            let mut k = b;
            kids[k].push(b);
            while let Some(p) = model.parent[k] { k = p; kids[k].push(b); }
        }
        let walk = model.anim_by_name("Sc_w1_walk")?;
        let idle = model.anim_by_name("Sc_w1_idle").unwrap_or(walk);
        let bind = model.bind_local();
        let bind_world = model.world(&bind);
        let mut rig = Rig {
            root, kids, stand: bind.clone(), sit: bind.clone(), ride: bind.clone(),
            hip: 0.0, ank: 0.0, foot_r: [Quat::IDENTITY; 2], spine, neck, thigh, calf, foot, upper, fore, hand,
        };
        let mut stand = rig.arms(model, &bind_world, Arms::Stand);
        let grip = model.pose(game, idle, 0.0, None, 0.0);
        for s in 0..2 {
            for &f in &rig.kids[hand[s]] {
                if f != hand[s] {
                    stand[f].0 = grip[f].0;
                }
            }
        }
        let stand_w = model.world(&stand);
        rig.hip = -super::lowest_vertex(model, &stand_w);
        rig.ank = pos(&stand_w, foot[0]).y + rig.hip;
        let (_, r0, _) = stand_w[foot[0]].to_scale_rotation_translation();
        let (_, r1, _) = stand_w[foot[1]].to_scale_rotation_translation();
        rig.foot_r = [r0, r1];
        rig.stand = stand;
        let mut sit = rig.arms(model, &bind_world, Arms::Sit);
        let mut ride = rig.arms(model, &bind_world, Arms::Ride);
        for l in [&mut sit, &mut ride] {
            for s in 0..2 {
                for &f in &rig.kids[hand[s]] {
                    if f != hand[s] {
                        l[f].0 = grip[f].0;
                    }
                }
            }
        }
        rig.sit = sit;
        rig.ride = ride;
        Some(rig)
    }

    fn arms(&self, model: &Character, bind_world: &[Mat4], which: Arms) -> Local {
        let mut w = bind_world.to_vec();
        for s in 0..2 {
            let (u, fa, t) = (self.upper[s], self.fore[s], self.thigh[s]);
            let d = pos(&w, fa) - pos(&w, u);
            let sd = pos(&w, u).x.signum();
            let ang = (-d.y).atan2(d.x.abs()).to_degrees();
            let base = if matches!(which, Arms::Sit) { 70.0 } else { 76.0 };
            self.turn(&mut w, u, rot(Vec3::Z, -sd * (base - ang)));
            let elbow = match which { Arms::Stand => 12.0, Arms::Sit => 62.0, Arms::Ride => 38.0 };
            self.turn(&mut w, fa, rot(Vec3::X, elbow));
            if matches!(which, Arms::Stand) {
                let d = pos(&w, self.calf[s]) - pos(&w, t);
                self.turn(&mut w, t, rot(Vec3::Z, -sd * d.x.abs().atan2(-d.y).to_degrees() * 0.6));
            } else {
                self.turn(&mut w, t, rot(Vec3::X, 82.0));
                let d = pos(&w, self.calf[s]) - pos(&w, t);
                let now = (sd * d.x).atan2(d.z.abs()).to_degrees();
                let best = if sd * (ry(5.0) * d).x <= sd * (ry(-5.0) * d).x { 1.0 } else { -1.0 };
                self.turn(&mut w, t, rot(Vec3::Y, best * (now - 9.0)));
                self.turn(&mut w, self.calf[s], rot(Vec3::X, -82.0));
            }
        }
        Self::to_local(model, &w)
    }

    fn to_local(model: &Character, world: &[Mat4]) -> Local {
        (0..model.bones.len()).map(|i| {
            let m = match model.parent[i] {
                Some(p) => world[p].inverse() * world[i],
                None => world[i],
            };
            let (_, q, t) = m.to_scale_rotation_translation();
            (q, t)
        }).collect()
    }

    fn turn(&self, w: &mut [Mat4], b: usize, q: Quat) { Self::turn_kids(w, &self.kids, b, q) }
    fn turn_kids(w: &mut [Mat4], kids: &[Vec<usize>], b: usize, q: Quat) {
        let o = w[b].w_axis.truncate();
        let m = Mat4::from_translation(o) * Mat4::from_quat(q) * Mat4::from_translation(-o);
        for &k in &kids[b] {
            w[k] = m * w[k];
        }
    }
    fn set_rot(&self, w: &mut [Mat4], b: usize, target: Quat) {
        let cur = Mat3::from_mat4(w[b]);
        let delta = Mat3::from_quat(target) * cur.transpose();
        self.turn(w, b, Quat::from_mat3(&delta));
    }
    /// Two-bone reach (rig.py): turns `up` and `lo` so the end of the chain comes as near `target` as its lengths allow.
    fn reach(&self, w: &mut [Mat4], up: usize, lo: usize, en: usize, target: Vec3, pole: Vec3) -> f32 {
        let u = pos(w, up);
        let a = (pos(w, lo) - u).length();
        let b = (pos(w, en) - pos(w, lo)).length();
        let v = target - u;
        let d0 = v.length();
        if d0 < 1e-6 {
            return 0.0;
        }
        let v = v / d0;
        let d = d0.clamp((a - b).abs() + 0.05, a + b - 0.004);
        let x = (a * a - b * b + d * d) / (2.0 * d);
        let hh = (a * a - x * x).max(0.0).sqrt();
        let mut q = pole - v * pole.dot(v);
        q = q.normalize_or_zero();
        let k = u + v * x + q * hh;
        self.turn(w, up, between(pos(w, lo) - u, k - u));
        self.turn(w, lo, between(pos(w, en) - pos(w, lo), u + v * d - pos(w, lo)));
        d0 - d
    }
    fn feet(&self, w: &mut [Mat4], targets: [Option<Vec3>; 2], yaw: f32, flat: bool) -> f32 {
        let f = fwd(yaw);
        let mut e = 0.0f32;
        for s in 0..2 {
            let Some(t) = targets[s] else { continue };
            e = e.max(self.reach(w, self.thigh[s], self.calf[s], self.foot[s], t, f + UP * 0.15));
            if flat {
                self.set_rot(w, self.foot[s], ry(yaw) * self.foot_r[s]);
            }
        }
        e
    }
    fn hands(&self, w: &mut [Mat4], targets: [Option<Vec3>; 2], yaw: f32) -> f32 {
        let f = fwd(yaw);
        let rt = f.cross(UP);
        let mut e = 0.0f32;
        for s in 0..2 {
            let Some(t) = targets[s] else { continue };
            let sd = if s == 0 { -1.0 } else { 1.0 };
            e = e.max(self.reach(w, self.upper[s], self.fore[s], self.hand[s], t, -UP * 0.8 + rt * sd * 0.7 - f * 0.3));
        }
        e
    }
    fn pitch(&self, w: &mut [Mat4], deg: f32, yaw: f32) {
        let ax = UP.cross(fwd(yaw));
        for b in self.spine {
            self.turn(w, b, rot(ax, deg / 3.0));
        }
        self.turn(w, self.neck, rot(ax, -deg * 0.5));
    }
    /// The stand pose with its root turned by `yaw` about +y and put at `at` (rig.py `w`).
    fn place(&self, model: &Character, local: &Local, yaw: f32, at: Vec3) -> Vec<Mat4> {
        let m = Mat4::from_translation(at) * Mat4::from_quat(ry(yaw));
        model.world(local).iter().map(|w| m * *w).collect()
    }
}

/// How a climb's hands hold on: the chopper's side rails and door frame, or the transport's ladder's rungs and rails.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Grip { Chopper, Ladder }

/// A climb up a line of hand-and-foot holds: the chopper's steps, or the transport's ladder (moves.py `Climb`).
pub(super) struct Climb {
    st: Vec<Vec3>,
    /// x(height) = x_off + slope * height, at `z` on the vehicle's frame.
    slope: f32,
    x_off: f32,
    z: f32,
    yaw: f32,
    pub(super) t: f32,
    pub(super) rev: bool,
    duck: Option<fn(Vec3) -> f32>,
    off: f32,
    grip: Grip,
}

impl Climb {
    fn new(st: Vec<Vec3>, slope: f32, x_off: f32, z: f32, yaw: f32, t: f32, grip: Grip, duck: Option<fn(Vec3) -> f32>, off: f32) -> Climb {
        Climb { st, slope, x_off, z, yaw, t, rev: false, duck, off, grip }
    }
    fn n(&self) -> f32 { (self.st.len() - 1) as f32 }
    fn at(&self, k: f32) -> Vec3 { self.st[(k.max(0.0) as usize).min(self.st.len() - 1)] }
    fn foot(&self, _rig: &Rig, v: f32, odd: usize) -> Vec3 {
        let b = v.floor();
        let f = v - b;
        let a = self.at(2.0 * b + odd as f32);
        let c = self.at(2.0 * b + 2.0 + odd as f32);
        if f <= 0.5 { return a; }
        let g = ease((f - 0.5) * 2.0);
        let m = a.lerp(c, g);
        m + UP * 0.05 * (std::f32::consts::PI * g).sin() - fwd(self.yaw) * 0.13 * (std::f32::consts::PI * g).sin()
    }
    fn hipy(&self, rig: &Rig, u: f32) -> f32 {
        let n = self.n();
        let i = u.clamp(0.0, n);
        let k = i.floor();
        let g = self.at(k).lerp(self.at(k + 1.0), i - k);
        let m = ease((u / 1.6).min((n + 1.0 - u) / 1.6));
        (g.y + rig.hip - 0.30 * m).min(self.foot(rig, u / 2.0, 0).y.min(self.foot(rig, u / 2.0 - 0.5, 1).y) + rig.ank + 0.84)
    }
    /// The height of a hand: still for half a cycle, then on to the next hold.
    fn hold(&self, rig: &Rig, u: f32, ph: f32, k: f32, snap: bool) -> (f32, f32) {
        let v = (u + ph) / 2.0;
        let b = v.floor();
        let f = v - b;
        let mut hs = [self.hipy(rig, 2.0 * b - ph + 0.5) + k, self.hipy(rig, 2.0 * (b + 1.0) - ph + 0.5) + k];
        if snap {
            for h in &mut hs {
                if *h < 2.45 {
                    *h = -1.6 + 0.3 * round_even((*h + 1.6) / 0.3);
                }
            }
        }
        let g = if f > 0.5 { ease((f - 0.5) * 2.0) } else { 0.0 };
        (hs[0] * (1.0 - g) + hs[1] * g, g)
    }
    fn grips(&self, rig: &Rig, u: f32, p: Vec3) -> [Vec3; 2] {
        let mut o = [Vec3::ZERO; 2];
        for si in 0..2 {
            let (sd, ph) = if si == 0 { (-1.0, 0.0) } else { (1.0, 1.0) };
            match self.grip {
                Grip::Chopper => {
                    let (y, _) = self.hold(rig, u, ph, 0.26, false);
                    let y = y.max(0.95);
                    let my = y.min(2.47);
                    let slope = (STEP_A[0] - STEP_B[0]) / (STEP_A[1] - STEP_B[1]);
                    let rail = Vec3::new(STEP_A[0] + (my - STEP_A[1]) * slope, my, ZZ + sd * 0.28);
                    let fr = Vec3::new((p.x + 0.3).min(-1.6).max(-1.98), y.max(2.9), ZZ + sd * 0.5);
                    o[si] = rail.lerp(fr, ease((y - 2.3) / 0.5));
                }
                Grip::Ladder => {
                    let (y, g) = self.hold(rig, u, ph, 0.46, true);
                    let rung = Vec3::new(sd * 0.16, y.min(2.3), LZ + 0.05 + 0.12 * (std::f32::consts::PI * g).sin());
                    let rail = Vec3::new(sd * 0.58, (FL + 0.95).min(p.y + 0.42), (p.z - 0.16).min(-3.15).max(-3.6));
                    o[si] = rung.lerp(rail, ease((p.y - 2.25) / 0.5));
                }
            }
        }
        o
    }
    pub(super) fn pose(&self, rig: &Rig, model: &Character, _game: &Game, q: f32) -> Vec<Mat4> {
        let q = if self.rev { 1.0 - q } else { q };
        let n = self.n();
        let u = q * (n + 0.999);
        let rt = fwd(self.yaw).cross(UP);
        let t_r = self.foot(rig, u / 2.0, 0) + rt * 0.13 + UP * rig.ank;
        let t_l = self.foot(rig, u / 2.0 - 0.5, 1) - rt * 0.13 + UP * rig.ank;
        let lo = t_l.y.min(t_r.y);
        let i = u.min(n);
        let k = i.floor();
        let g = self.at(k).lerp(self.at(k + 1.0), i - k);
        let m = ease((u / 1.6).min((n + 1.0 - u) / 1.6));
        let y = (g.y + rig.hip - 0.30 * m).min(lo + 0.84);
        let e0 = self.st[0];
        let e1 = *self.st.last().unwrap();
        let mut x = Vec3::new(self.x_off + self.slope * y, 0.0, self.z) - fwd(self.yaw) * self.off;
        if u < 1.3 {
            x = e0.lerp(x, ease(u / 1.3));
        }
        if u > n - 1.0 {
            x = x.lerp(e1, ease((u - (n - 1.0)) / 1.9));
        }
        let mut p = Vec3::new(x.x, y, x.z);
        let kd = self.duck.map_or(0.0, |f| f(p));
        p.y -= 0.33 * kd;
        let mut w = rig.place(model, &rig.stand, self.yaw, p);
        rig.pitch(&mut w, 9.0 * m + 30.0 * kd, self.yaw);
        rig.feet(&mut w, [Some(t_l), Some(t_r)], self.yaw, true);
        let gr = self.grips(rig, u, p);
        let h = ease(((u - 0.45) / 0.9).min((n + 0.35 - u) / 0.9));
        let ht = [Some(pos(&w, rig.hand[0]).lerp(gr[0], h)), Some(pos(&w, rig.hand[1]).lerp(gr[1], h))];
        rig.hands(&mut w, ht, self.yaw);
        w
    }
}

/// Down onto the turned seat, or up from it (moves.py `Sit`).
pub(super) struct Sit {
    pub(super) t: f32,
    pub(super) rev: bool,
}

impl Sit {
    pub(super) fn new(t: f32) -> Sit { Sit { t, rev: false } }
    pub(super) fn pose(&self, rig: &Rig, model: &Character, _game: &Game, q: f32) -> Vec<Mat4> {
        let q = ease(if self.rev { 1.0 - q } else { q });
        let f = fwd(TURN);
        let c = Vec3::new(0.0, 0.0, BACK_Z);
        let a = c + f * 0.50;
        let mut p = (a + UP * (FL + rig.hip)).lerp(c + f * 0.05 + UP * (FL + 0.62), q);
        p += f * 0.10 * (std::f32::consts::PI * q).sin();
        let mixed = mix_local(&rig.stand, &rig.ride, q);
        let mut w = rig.place(model, &mixed, TURN, p);
        rig.pitch(&mut w, 30.0 * (std::f32::consts::PI * q).sin(), TURN);
        let rt = f.cross(UP);
        let s_world = rig.place(model, &rig.ride, TURN, c + f * 0.05 + UP * (FL + 0.62));
        let fe = ease(q * 1.4 - 0.4);
        let mut targets = [None, None];
        for si in 0..2 {
            let sd = if si == 0 { -1.0 } else { 1.0 };
            let start = a + rt * (sd * 0.13) + UP * (FL + rig.ank);
            let sf = pos(&s_world, rig.foot[si]);
            let end = Vec3::new(sf.x, 0.0, sf.z) + UP * (FL + rig.ank);
            targets[si] = Some(start.lerp(end, fe));
        }
        rig.feet(&mut w, targets, TURN, true);
        w
    }
}

/// The seat turns to the front and slides to the controls (moves.py `Swing`).
pub(super) struct Swing {
    pub(super) t: f32,
    pub(super) rev: bool,
}

impl Swing {
    pub(super) fn new(t: f32) -> Swing { Swing { t, rev: false } }
    pub(super) fn seat(&self, q: f32) -> (f32, f32) {
        let q = if self.rev { 1.0 - q } else { q };
        (SEAT_Z + (BACK_Z - SEAT_Z) * (1.0 - ease((q - 0.45) / 0.55)), TURN * (1.0 - ease(q / 0.6)))
    }
    pub(super) fn pose(&self, rig: &Rig, model: &Character, _game: &Game, q: f32) -> Vec<Mat4> {
        let (z, a) = self.seat(q);
        let k = if self.rev { 1.0 - q } else { q };
        let mixed = mix_local(&rig.ride, &rig.sit, ease((k - 0.6) / 0.4));
        let mut w = rig.place(model, &mixed, a, Vec3::new(0.0, FL + 0.62, z) + fwd(a) * 0.05);
        let m = if k < 0.6 { (std::f32::consts::PI * (k / 0.6).min(1.0)).sin() } else { 0.0 };
        let ax = UP.cross(fwd(a));
        for s in 0..2 {
            rig.turn(&mut w, rig.calf[s], rot(ax, 14.0 * m));
        }
        w
    }
}

/// Standing at the end of a climb (**Reloaded's own**: the design has no hold here): the exit's last phase, the pose at the foot
/// of the chopper's steps held while the steps fold away and the side door shuts; play_chopper_board.rs `step` eases the body from
/// the foot back to the ground clear of the hull (`rest`) over it.
pub(super) struct Wait {
    pub(super) t: f32,
    of: Climb,
}

impl Wait {
    /// A wait of `t` seconds at the end of `climb` climbed the other way (the climb down the steps).
    pub(super) fn after(t: f32, mut climb: Climb) -> Wait {
        climb.rev = true;
        Wait { t, of: climb }
    }
    pub(super) fn pose(&self, rig: &Rig, model: &Character, game: &Game, _q: f32) -> Vec<Mat4> { self.of.pose(rig, model, game, 1.0) }
}

pub(super) enum Seg {
    Climb(Climb),
    Sit(Sit),
    Swing(Swing),
    Wait(Wait),
}

impl Seg {
    pub(super) fn t(&self) -> f32 {
        match self { Seg::Climb(m) => m.t, Seg::Sit(m) => m.t, Seg::Swing(m) => m.t, Seg::Wait(m) => m.t }
    }
    pub(super) fn pose(&self, rig: &Rig, model: &Character, game: &Game, q: f32) -> Vec<Mat4> {
        match self {
            Seg::Climb(m) => m.pose(rig, model, game, q),
            Seg::Sit(m) => m.pose(rig, model, game, q),
            Seg::Swing(m) => m.pose(rig, model, game, q),
            Seg::Wait(m) => m.pose(rig, model, game, q),
        }
    }
    fn rev(self) -> Seg {
        match self {
            Seg::Climb(mut m) => { m.rev = true; Seg::Climb(m) }
            Seg::Sit(mut m) => { m.rev = true; Seg::Sit(m) }
            Seg::Swing(mut m) => { m.rev = true; Seg::Swing(m) }
            other => other,
        }
    }
}

/// Which way in or out of which craft.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind { ChopperIn, ChopperOut, TransportIn, TransportOut }

impl Kind {
    pub(super) fn out(self) -> bool { matches!(self, Kind::ChopperOut | Kind::TransportOut) }
    pub(super) fn transport(self) -> bool { matches!(self, Kind::TransportIn | Kind::TransportOut) }
}

/// One move's pieces in order, with their start times.
pub(super) struct Move {
    pub(super) kind: Kind,
    segs: Vec<(&'static str, Seg)>,
    starts: Vec<f32>,
    pub(super) total: f32,
}

/// A moment of a move: the skeleton's local pose under the vehicle's frame, the animated root in that frame, the seat's
/// slide and turn (moves.py's seat: z and yaw degrees), and the chopper's door and steps' open shares.
pub(super) struct Frame {
    pub(super) local: Local,
    pub(super) root_pos: Vec3,
    pub(super) root_yaw: f32,
    pub(super) seat: (f32, f32),
    pub(super) door_out: f32,
    pub(super) door_swing: f32,
    pub(super) steps: f32,
}

impl Move {
    pub(super) fn new(kind: Kind) -> Move {
        // (moves.py's own numbers)
        let cduck: fn(Vec3) -> f32 = |p| if p.y < 0.6 && p.y > 0.0 { 0.0 } else { ease((p.x + 2.75) / 0.45) * (1.0 - ease((p.x + 1.35) / 0.5)) };
        let csteps_climb = |t: f32| -> Climb {
            let mut st = vec![Vec3::new(-3.25, 0.0, ZZ)];
            for k in (1..=6).rev() {
                let f = k as f32 / 7.0;
                st.push(Vec3::new(STEP_A[0] + (STEP_B[0] - STEP_A[0]) * f, STEP_A[1] + (STEP_B[1] - STEP_A[1]) * f, ZZ));
            }
            st.push(Vec3::new(-1.86, FL, ZZ));
            st.push(Vec3::new(-1.66, FL, ZZ));
            let slope = (STEP_A[0] - STEP_B[0]) / (STEP_A[1] - STEP_B[1]);
            Climb::new(st, slope, STEP_A[0] - STEP_A[1] * slope, ZZ, -90.0, t, Grip::Chopper, Some(cduck), 0.24)
        };
        let csteps = |t: f32| -> Seg { Seg::Climb(csteps_climb(t)) };
        let ladder = |t: f32| -> Seg {
            let mut st = vec![Vec3::new(0.0, CF, LZ + 0.42)];
            for k in 0..14 {
                st.push(Vec3::new(0.0, -1.6 + 0.3 * k as f32, LZ + 0.03));
            }
            st.push(Vec3::new(0.0, FL, LZ - 0.16));
            st.push(Vec3::new(0.0, FL, LZ - 0.24));
            Seg::Climb(Climb::new(st, 0.0, 0.0, LZ, 0.0, t, Grip::Ladder, None, 0.40))
        };
        let (segs, names): (Vec<Seg>, Vec<&'static str>) = match kind {
            Kind::ChopperIn => (vec![csteps(1.7), Seg::Sit(Sit::new(0.55)), Seg::Swing(Swing::new(0.85))], vec!["steps", "sit", "swing"]),
            Kind::ChopperOut => (
                vec![Seg::Swing(Swing::new(0.75)).rev(), Seg::Sit(Sit::new(0.45)).rev(), csteps(1.6).rev(),
                     Seg::Wait(Wait::after(0.8, csteps_climb(1.6)))],
                vec!["swing", "sit", "steps", "close"],
            ),
            Kind::TransportIn => (vec![ladder(4.0), Seg::Sit(Sit::new(0.55)), Seg::Swing(Swing::new(0.85))], vec!["ladder", "sit", "swing"]),
            Kind::TransportOut => (vec![Seg::Swing(Swing::new(0.75)).rev(), Seg::Sit(Sit::new(0.45)).rev(), ladder(4.0).rev()], vec!["swing", "sit", "ladder"]),
        };
        let mut starts = Vec::with_capacity(segs.len());
        let mut t = 0.0;
        for (i, m) in segs.iter().enumerate() {
            starts.push(t);
            t += m.t();
            let _ = i;
        }
        Move { kind, segs: names.into_iter().zip(segs).collect(), starts, total: t }
    }

    fn start_of(&self, name: &str) -> f32 {
        self.segs.iter().position(|(n, _)| *n == name).map_or(0.0, |i| self.starts[i])
    }

    /// The exit's closing wait: when it starts in the move and how long it lasts (None for a move without one).
    pub(super) fn closing(&self) -> Option<(f32, f32)> {
        self.segs.iter().position(|(n, _)| *n == "close").map(|i| (self.starts[i], self.segs[i].1.t()))
    }

    /// The move at time `t` seconds into it (clamped).
    pub(super) fn frame(&self, rig: &Rig, model: &Character, game: &Game, t: f32) -> Frame {
        let total = self.total;
        let t = t.clamp(0.0, total);
        let mut i = 0;
        for (j, &s) in self.starts.iter().enumerate() {
            if s <= t {
                i = j;
            }
        }
        let (name, seg) = &self.segs[i];
        let q = ((t - self.starts[i]) / seg.t().max(1e-6)).clamp(0.0, 1.0);
        let mut w = seg.pose(rig, model, game, q);
        if i > 0 && t - self.starts[i] < BLEND {
            let pv = self.segs[i - 1].1.pose(rig, model, game, 1.0);
            let s = ease((t - self.starts[i]) / BLEND);
            let p = pos(&pv, rig.root).lerp(pos(&w, rig.root), s);
            let la = Rig::to_local(model, &pv);
            let lb = Rig::to_local(model, &w);
            let mut lm = mix_local(&la, &lb, s);
            lm[rig.root].1 = p;
            w = model.world(&lm);
        }
        // (the seat slid back and turned ready for the pilot, the swing moves it to the controls or back from them)
        let seat = if *name == "swing" {
            match seg { Seg::Swing(m) => m.seat(q), _ => (SEAT_Z, 0.0) }
        } else {
            (BACK_Z, TURN)
        };
        let (d, e) = self.door(t, name);
        let (door_out, door_swing) = (DOOR_OUT * ease(d / 0.3), DOOR_SWING * ease((d - 0.2) / 0.8));
        let steps = ease(e).max(0.02);
        let world = Rig::to_local(model, &w);
        let (_, rq, rt) = w[rig.root].to_scale_rotation_translation();
        let facing = rq * Vec3::NEG_Z;
        let root_yaw = (-facing.x).atan2(-facing.z).to_degrees();
        let mut local = world;
        local[rig.root] = (Quat::IDENTITY, Vec3::ZERO);
        Frame { local, root_pos: rt, root_yaw, seat, door_out, door_swing, steps }
    }

    /// The chopper's door and steps' open share (chopint.py `craft`): opening as the pilot climbs in, shut and folded once he is in;
    /// opening as he gets up from the seat, shut and folded again over the exit's last 0.8 s (`close`); zero for the transport (its
    /// doors are its own parts).
    fn door(&self, t: f32, name: &str) -> (f32, f32) {
        match self.kind {
            Kind::ChopperIn => {
                let (d, e) = if name == "steps" {
                    ((t - 0.25) / 0.8, (t - 0.25) / 0.6)
                } else {
                    let sit0 = self.start_of("sit");
                    (1.0 - (t - sit0) / 0.8, 1.0 - (t - sit0 - 0.2) / 0.6)
                };
                (d.clamp(0.0, 1.0), e.clamp(0.0, 1.0))
            }
            Kind::ChopperOut => {
                let (d, e) = if name != "close" {
                    ((t - 0.1) / 0.8, (t - 0.1) / 0.6)
                } else {
                    let k = 1.0 - (t - self.start_of("close")) / 0.8;
                    (k, k)
                };
                (d.clamp(0.0, 1.0), e.clamp(0.0, 1.0))
            }
            _ => (0.0, 0.0),
        }
    }
}

/// The chopper's side door node's transform in the vehicle's frame as it opens (`out`, m, and swing, degrees).
pub(super) fn door_transform(out: f32, swing: f32) -> Mat4 {
    let h = Vec3::new(DOOR_HINGE[0], DOOR_HINGE[1], 0.0);
    Mat4::from_translation(Vec3::new(-out, 0.0, 0.0))
        * Mat4::from_translation(h)
        * Mat4::from_quat(rot(Vec3::Z, swing))
        * Mat4::from_translation(-h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cut_moves_have_their_times() {
        // (the climbs and the seat alone: the walks are cut; the chopper's exit ends with its closing wait)
        for (kind, total, names) in [
            (Kind::ChopperIn, 3.10, vec!["steps", "sit", "swing"]),
            (Kind::ChopperOut, 3.60, vec!["swing", "sit", "steps", "close"]),
            (Kind::TransportIn, 5.40, vec!["ladder", "sit", "swing"]),
            (Kind::TransportOut, 5.20, vec!["swing", "sit", "ladder"]),
        ] {
            let m = Move::new(kind);
            assert!((m.total - total).abs() < 0.01, "{kind:?}: {} not {total}", m.total);
            assert_eq!(m.segs.iter().map(|(n, _)| *n).collect::<Vec<_>>(), names);
        }
    }

    #[test]
    fn the_door_opens_and_closes_over_the_chopper_moves() {
        let m = Move::new(Kind::ChopperIn);
        let (d, e) = m.door(0.0, "steps");
        assert_eq!((d, e), (0.0, 0.0));
        // (open 1.05 s into the climb, the steps out at 0.85 s; both still before the sit at 1.7 s)
        assert!((m.door(1.05, "steps").0 - 1.0).abs() < 1e-6);
        assert_eq!(m.door(1.2, "steps").1, 1.0);
        let sit0 = m.start_of("sit");
        assert_eq!(m.door(sit0, "sit"), (1.0, 1.0));
        // (shut and folded 0.8 s later, before the swing to the controls ends)
        let (d, e) = m.door(sit0 + 0.8, "sit");
        assert!(d < 1e-4 && e < 1e-4, "{d} {e}");
        let (d, e) = m.door(m.start_of("swing") + 0.4, "swing");
        assert!(d < 1e-4 && e < 1e-4, "{d} {e}");
        let o = Move::new(Kind::ChopperOut);
        // (open and out before the climb down starts, at 1.2 s)
        assert_eq!((o.door(0.0, "swing").0, o.door(0.0, "swing").1), (0.0, 0.0));
        let steps0 = o.start_of("steps");
        assert_eq!(o.door(steps0, "steps"), (1.0, 1.0));
        // (shut and folded over the last 0.8 s: at the move's end both at nought)
        let close0 = o.start_of("close");
        assert!((close0 + 0.8 - o.total).abs() < 1e-5);
        assert_eq!(o.door(close0, "close"), (1.0, 1.0));
        let (d, e) = o.door(close0 + 0.4, "close");
        assert!((d - 0.5).abs() < 1e-5 && (e - 0.5).abs() < 1e-5, "{d} {e}");
        let (d, e) = o.door(o.total, "close");
        assert!(d < 1e-5 && e < 1e-5, "{d} {e}");
        // (the closing wait the body eases back over: the exit's last 0.8 s, and only the chopper's exit has one)
        let (s, t) = o.closing().expect("the chopper's exit closes");
        assert!((s - close0).abs() < 1e-6 && (t - 0.8).abs() < 1e-6, "{s} {t}");
        for kind in [Kind::ChopperIn, Kind::TransportIn, Kind::TransportOut] {
            assert!(Move::new(kind).closing().is_none(), "{kind:?}");
        }
    }

    #[test]
    fn the_seat_turns_and_slides_as_designed() {
        let s = Swing::new(0.85);
        assert_eq!(s.seat(0.0), (BACK_Z, TURN));
        let (z, a) = s.seat(1.0);
        assert!((z - SEAT_Z).abs() < 1e-5 && a.abs() < 1e-4, "{z} {a}");
        let (z, a) = s.seat(0.6);
        assert!(a.abs() < 1e-3, "{a}");
        assert!(z > SEAT_Z && z < BACK_Z, "{z}");
    }

    #[test]
    fn the_door_swings_out_and_up_about_its_hinge() {
        let shut = door_transform(0.0, 0.0);
        assert!(shut.abs_diff_eq(Mat4::IDENTITY, 1e-5));
        // (a point on the sill, in the shut door: x -2.04, y 2.52; open, it is out and up from the hull)
        let p = Vec3::new(-2.04, 2.52, -2.2);
        let open = door_transform(DOOR_OUT, DOOR_SWING).transform_point3(p);
        assert!(open.x < -3.6 && open.y > 4.4, "{open}");
        assert!((open.z + 2.2).abs() < 1e-5);
        // (the hinge line itself only moves out on the arms)
        let hinge = Vec3::new(DOOR_HINGE[0], DOOR_HINGE[1], -1.0);
        let moved = door_transform(DOOR_OUT, DOOR_SWING).transform_point3(hinge);
        assert!((moved.x - (DOOR_HINGE[0] - DOOR_OUT)).abs() < 1e-4 && (moved.y - DOOR_HINGE[1]).abs() < 1e-4, "{moved}");
    }
}
