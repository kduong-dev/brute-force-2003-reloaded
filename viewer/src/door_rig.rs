//! What a door or gate needs to work away from its level (#725): the map editor places one
//! (bf_play's play_testscenery.rs) and it opens and shuts there as a level's own does
//! (play_placed_doors.rs), on its own clips. Read with the scenery scan (bf/pieces.rs `pose_doors`),
//! as the archives a placed piece is built from are loaded without their animations.
//!
//! Its leaves are the parts of its model that hang from the root and that a clip of its archetype's
//! animation set moves (`leaves`, the rule `level_scene::open_pose` has had since #1001): each keeps
//! how its clip moves it (`LeafMotion`, as a level's door's leaf), the clip's length and the box round
//! its collision. Its doorway is the box round them all with the door shut, in the door's own frame, and
//! the way through it is across the leaves (`DoorRig::front`). Leaves that stand on both sides of the
//! doorway's middle can work by halves (`Side`): one half opens while the other stays shut, the product
//! owner's wish (#725); the levels' own always open whole.

use bevy::math::Vec3;
use bevy::transform::components::Transform;

use crate::arena::ray_triangle;
use crate::bf::character::Game;
use crate::bf::weapon::{joint_place, parts_on_root, WeaponModel, SLIDING_JOINT};
use crate::level_scene::{animated_parts, LeafMotion, DOOR_TIME};

/// How far from the doorway's middle (as a share of its half width) a leaf's own middle must lie to be
/// of one of its halves (`Side`): Reloaded's own, well under the 0.27 of the iris h_e509629f's nearest
/// segments and over the 0 of the doors whose two leaves part up and down (h_e7fb17bb).
const HALF_FROM: f32 = 0.1;
/// How far before and behind a doorway (m) someone is walking up to it (`DoorRig::plate`): the levels'
/// own plates reach 4.05 m either way from the middle of the doors that open in 1.2 s (sdm_e34's,
/// sdm_e01's, sdm_m03's; mp8's and e10's 5), and 5.6 and 6.1 m from the shutter's (sdm_e10's h_01ea42aa,
/// 3.8 s) and the irises' (m09_c's h_e509629f, 3.3 s): their `<plate-detector-trigger>`s' half-extents.
const PLATE_DOOR: f32 = 4.0;
const PLATE_GATE: f32 = 6.0;
/// A door whose clip is longer than this (s) takes PLATE_GATE: between the hatch's 1.47 and the iris'
/// 3.29.
const SLOW_CLIP: f32 = 2.0;
/// How far past a doorway's sides, its foot and its top (m) its plate reaches: the levels' are 4.1 m
/// across a leaf 3.2 m wide or 3.84 with its edges, and 4 m high about a leaf of 3.5.
const PLATE_EDGE: f32 = 0.5;
/// How high over a leaf that lies flat (m) its doorway goes: whoever stands on the dropship's ramp
/// h_1e50b5e0, or under it, is in it. A tall character's height (Brutus stands about 2 m).
const OVER_FLAT: f32 = 2.0;
/// How far past a doorway's sides (m) its frame is looked for as `finish` asks which way it is gone
/// through: the jambs' depth, 0.5 to 1 m on the slices of the fourteen types.
const FRAME_NEAR: f32 = 1.0;
/// How far from its model's origin (m) a doorway's middle lies on the far side for that side to be its front (`finish`):
/// the dropship's ramp (9.1 m) and the dome's doors (11.8). The rest lie within 0.4 m of it, or on the near side.
/// Reloaded's own.
const FAR_SIDE: f32 = 1.0;

/// A place in a door's own frame: x, how far over the door's floor, z, and the turn in degrees (0 faces
/// the door's +z, 90 its +x).
type Place = [f32; 4];
/// Where a door's switches hang if nobody has moved them (#725), by its archetype: the one before the door
/// (`DoorRig::front`), the one behind it, and what they hang on (`HangsOn`). A switch is a wall panel with no
/// post, h_ee4c83c9 or m08_b's red one, both 1.19 m wide (0.46 to its left, 0.73 to its right), 1.13 to 1.72 m
/// over its origin, facing its own +z. The levels hang one beside the small gate h_f3e9087e (e01), the big
/// gate h_0792d16a (one on each side: sdm_e34, e34, e16) and the door h_e7fb17bb (m08_b's green and red,
/// m08_a's; its frame is too narrow for one, so it's on the wall beside it, which is 0.14 to 0.46 m out):
/// those are theirs, the ones they hang on one side only the same way round on the other. The rest have none
/// in the levels: theirs are **Reloaded's own**, on the frame's own face beside the doorway, found on slices
/// of the models 1.42 m up; the shutter h_01ea42aa and the hatch h_fda9208e, which have no frame, on the wall
/// the levels have there; the dropship's h_1e50b5e0 on its tail strut and on its cabin's wall, whose deck is
/// 2.45 m up; the hut's h_0d8aa8f7 on its side and its back wall inside. The Shrike gate's h_0fb9cdec has a
/// frame that leans back as it goes up, and its levels stand it from 0.29 m out of the ground (m14_c) to
/// 1.6 m in it (m09_c), so at the panel's height its face is 0.3 to 0.5 m further out in the one than in the
/// other: its two places are only where to look for it.
const SWITCHES: [(u32, Place, Place, HangsOn); 14] = [
    (0xF3E9_087E, [4.27, 0.0, 0.53, 0.0], [-4.27, 0.0, -0.53, 180.0], HangsOn::Frame),
    (0x0792_D16A, [-6.47, 0.0, 1.79, 90.0], [6.47, 0.0, -1.79, -90.0], HangsOn::Frame),
    (0xE7FB_17BB, [2.42, 0.0, 0.22, 0.0], [-2.42, 0.0, -0.22, 180.0], HangsOn::Wall),
    (0xE445_003A, [2.42, 0.0, 0.22, 0.0], [-2.42, 0.0, -0.22, 180.0], HangsOn::Wall),
    (0x09F4_2AD8, [2.42, 0.0, 0.22, 0.0], [-2.42, 0.0, -0.22, 180.0], HangsOn::Wall),
    (0xF3E9_57E1, [3.25, 0.0, 0.23, 0.0], [-3.25, 0.0, -0.63, 180.0], HangsOn::Frame),
    (0xE509_629F, [0.84, 0.0, -4.55, 90.0], [-0.86, 0.0, 4.55, -90.0], HangsOn::Frame),
    (0x0FB9_CDEC, [3.6, 0.0, 8.48, 0.0], [-3.6, 0.0, -8.55, 180.0], HangsOn::Leaning),
    (0xF8F6_6FA8, [2.03, 0.0, 0.5, 90.0], [-2.03, 0.0, 0.22, -90.0], HangsOn::Frame),
    (0x01EA_42AA, [0.6, 0.0, -5.2, 90.0], [-0.6, 0.0, 5.2, -90.0], HangsOn::Wall),
    (0xFDA9_208E, [2.35, 0.0, 14.72, 0.0], [-2.35, 0.0, 14.45, 180.0], HangsOn::Wall),
    (0x0D8A_A8F7, [1.2, 0.0, 1.3, 90.0], [-0.6, 0.0, -0.96, 0.0], HangsOn::Frame),
    (0x1E50_B5E0, [0.33, 0.0, -17.08, 180.0], [1.75, 2.45, -3.9, -90.0], HangsOn::Frame),
    (0x0942_805A, [-13.2, 0.0, 1.7, 180.0], [-11.46, 0.0, -3.3, 90.0], HangsOn::Frame),
];
/// Where the switch of a door not in SWITCHES hangs: this far (m) past the right side of its doorway and
/// out from it. Reloaded's own.
const SWITCH_BESIDE: (f32, f32) = (0.55, 0.25);

/// What a door's switch hangs on where nobody has moved it (SWITCHES, `SwitchPlace`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HangsOn {
    /// the wall round the door, wherever its face is there
    Wall,
    /// the door's own frame, at the very place
    Frame,
    /// the door's own frame, wherever its face is there: one that leans
    Leaning,
}

/// Where a door's switch hangs if nobody has moved it (`DoorRig::switch`): in the door's own frame, its
/// height over the door's floor, its turn (rad; 0 faces the door's +z), and what it hangs on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchPlace {
    pub at: Vec3,
    pub yaw: f32,
    pub on: HangsOn,
}

/// Which half of a doorway a leaf closes (#725), seen from the door's front (`DoorRig::front`), looking through it.
/// Reloaded's own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// One leaf of a door or gate: a part on its model's root that a clip moves.
#[derive(Clone, Debug)]
pub struct RigLeaf {
    /// the part's name (`ObjectPart::name`, the clips' targets)
    pub name: u32,
    /// its place in the door's own frame with the door shut (`joint_place` at rest)
    pub closed: Transform,
    /// how its clip moves it
    pub motion: LeafMotion,
    /// the clip that moves it and how long it takes (s): 1.208 for the doors, 4.96 for the gates
    pub clip: u32,
    pub duration: f32,
    /// the box round its collision: in the door's own frame with the door shut, and in the leaf's own
    /// frame (what goes with it as it moves). Least over greatest for a leaf with none
    pub shut: (Vec3, Vec3),
    pub own: (Vec3, Vec3),
    /// whether it opens when the door works by its left half alone, and by its right (`Side`)
    pub with: [bool; 2],
}

impl RigLeaf {
    /// Its place in the door's own frame `t` s into the opening (as `Leaf::pose`).
    pub fn pose(&self, t: f32) -> Transform {
        self.motion.pose(&self.closed, t, self.duration)
    }

    /// Whether it has collision (`shut` and `own` are boxes).
    fn solid(&self) -> bool {
        self.shut.0.cmple(self.shut.1).all()
    }
}

/// A door or gate's leaves and its doorway, in the door's own frame (see the module's notes).
#[derive(Clone, Debug)]
pub struct DoorRig {
    pub leaves: Vec<RigLeaf>,
    /// the way through the doorway, out of its front: X or Z, the axis its leaves are thin along (the
    /// longer one of a door whose leaves lie flat, whose way through is along them), but the other where
    /// its frame stands across that one; -X or -Z for a doorway on the far side of its model, so that a
    /// ship's or a building's front is outside it (`finish`)
    pub front: Vec3,
    /// from its left half to its right (`Side`): along X or Z. The craft's gate's is `front` itself (its two
    /// halves are the doors in its two sides)
    pub right: Vec3,
    /// whether its leaves lie flat with the door shut: the dropship's ramp h_1e50b5e0, a slab 2.45 m up
    /// that comes down to be walked on
    pub flat: bool,
}

impl DoorRig {
    /// Whether it can work by halves: it has a leaf for each of them alone.
    pub fn halves(&self) -> bool {
        [[true, false], [false, true]].iter().all(|w| self.leaves.iter().any(|l| l.with == *w))
    }

    /// The leaves that open when the door works by its `half` alone; all of them for None, or for a door
    /// that has no halves.
    pub fn working(&self, half: Option<Side>) -> impl Iterator<Item = &RigLeaf> {
        let half = half.filter(|_| self.halves());
        self.leaves.iter().filter(move |l| half.is_none_or(|s| l.with[s as usize]))
    }

    /// How long the leaves that work take to open (s): their longest clip's.
    pub fn duration(&self, half: Option<Side>) -> f32 {
        self.working(half).map(|l| l.duration).fold(0.0, f32::max)
    }

    /// Where the leaves that work stand open, (part name, place in the door's own frame): where their
    /// clips end.
    pub fn open(&self, half: Option<Side>) -> Vec<(u32, Transform)> {
        self.working(half).map(|l| (l.name, l.pose(f32::INFINITY))).collect()
    }

    /// What each of the leaves that work closes of the doorway, in the door's own frame: the box round it
    /// with the door shut, what nobody may stand in as it shuts. One whose leaves lie flat has what is
    /// under them, down to its floor (`lift` under its origin, `Piece::lift`), and who stands on them
    /// (OVER_FLAT).
    pub fn ways(&self, half: Option<Side>, lift: f32) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        let flat = self.flat;
        self.shut_leaves(half).map(move |(lo, hi)| if flat { (Vec3::new(lo.x, lo.y.min(-lift), lo.z), hi + Vec3::Y * OVER_FLAT) } else { (lo, hi) })
    }

    /// The box round the collision of each of the leaves that work, in the door's own frame, with the door
    /// shut: what a body one shuts on is in (play_placed_doors.rs `lie_through`).
    pub fn shut_leaves(&self, half: Option<Side>) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.working(half).filter(|l| l.solid()).map(|l| l.shut)
    }

    /// The doorway of the leaves that work, in the door's own frame: the box round what they close
    /// (`ways`).
    pub fn doorway(&self, half: Option<Side>, lift: f32) -> (Vec3, Vec3) {
        around(self.ways(half, lift))
    }

    /// Where each of the leaves that work stands open, in the door's own frame, with the box round its
    /// collision in its own: what nobody may stand in as the open leaves start to block.
    pub fn open_leaves(&self, half: Option<Side>) -> impl Iterator<Item = (Transform, (Vec3, Vec3))> + '_ {
        self.working(half).filter(|l| l.solid()).map(|l| (l.pose(f32::INFINITY), l.own))
    }

    /// Where someone is walking up to the door, in its own frame (`lift`: its origin's height over its
    /// floor): the whole doorway, whichever half works, with PLATE_EDGE round it and PLATE_DOOR or
    /// PLATE_GATE before and behind it, as the levels' doors have their `<plate-detector-trigger>`s.
    pub fn plate(&self, lift: f32) -> (Vec3, Vec3) {
        let (lo, hi) = self.doorway(None, lift);
        let along = if self.duration(None) > SLOW_CLIP { PLATE_GATE } else { PLATE_DOOR };
        let grow = Vec3::splat(PLATE_EDGE) + self.front.abs() * (along - PLATE_EDGE);
        (Vec3::new(lo.x, lo.y.min(-lift), lo.z) - grow, hi + grow)
    }

    /// Where the switch before the door hangs, or the one behind it (`back`), if nobody has moved it, for a
    /// door of archetype `arch` (SWITCHES; beside the doorway's right, seen from that side, for one not in
    /// it).
    pub fn switch(&self, arch: u32, back: bool) -> SwitchPlace {
        if let Some(&(_, before, behind, on)) = SWITCHES.iter().find(|s| s.0 == arch) {
            let [x, up, z, turn] = if back { behind } else { before };
            return SwitchPlace { at: Vec3::new(x, up, z), yaw: turn.to_radians(), on };
        }
        let out = if back { -self.front } else { self.front };
        let (lo, hi) = around(self.leaves.iter().map(|l| l.shut));
        let (half, middle) = ((hi - lo) * 0.5, (hi + lo) * 0.5);
        let at = middle + out * (half.dot(out.abs()) + SWITCH_BESIDE.1) + right_of(out) * (half.dot(right_of(out).abs()) + SWITCH_BESIDE.0);
        SwitchPlace { at: Vec3::new(at.x, 0.0, at.z), yaw: out.x.atan2(out.z), on: HangsOn::Wall }
    }
}

/// The box round boxes; least over greatest for none.
fn around(boxes: impl IntoIterator<Item = (Vec3, Vec3)>) -> (Vec3, Vec3) {
    boxes.into_iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), b| (lo.min(b.0), hi.max(b.1)))
}

/// The leaves of archetype `arch` of `game` (#725, `RigLeaf`; `level_scene::open_pose` is where they
/// end, #1001): for each part on its root that a clip of its animation set moves, where it stands shut
/// and its motion. A sliding leaf has its float channel along its joint's axis, a part on a transform
/// joint or a hinge its own channel's keys (`animated_parts`). Their boxes and halves are `rig`'s to
/// find. Empty for a model no clip moves a root part of.
pub fn leaves(game: &Game, arch: u32) -> Vec<RigLeaf> {
    let joints = WeaponModel::joints(game, arch);
    let clips = game.anim_sets.get(&arch).map(|a| a.as_slice()).unwrap_or_default();
    let moving = animated_parts(game, arch);
    // (a leaf no clip's length is known of takes the longest, as `spawn_level`'s doors do)
    let longest = clips.iter().map(|c| c.duration).fold(0.0, f32::max);
    let length = |clip: u32| clips.iter().find(|c| c.name == clip).map(|c| c.duration).filter(|&d| d > 0.0)
        .unwrap_or(if longest > 0.0 { longest } else { DOOR_TIME });
    let mut out = vec![];
    // (only the parts on the root, as a door's leaves are: a clip places a part in its parent's frame)
    for ((name, joint), on_root) in joints.iter().zip(parts_on_root(&joints)) {
        let Some(j) = joint.filter(|_| on_root) else { continue };
        let found = if j.kind == SLIDING_JOINT {
            clips.iter().find_map(|c| c.targets.iter().find(|t| t.0 == *name).map(|t| (c.name, t.1)))
                .and_then(|(clip, channel)| Some((clip, game.channel_floats(channel)?)))
                .filter(|_| j.axis.length_squared() > 0.5)
                .map(|(clip, (interval, curve))| (clip, LeafMotion::Slide { axis: j.orientation * j.axis.normalize(), travel: 0.0, curve, interval }))
        } else {
            // (`animated_parts` has the transform joints and hinges a clip moves)
            moving.get(name).map(|a| (a.clip, LeafMotion::Animated(a.clone())))
        };
        let Some((clip, motion)) = found else { continue };
        let (at, turn) = joint_place(&j, 0.0);
        let closed = Transform::from_translation(at).with_rotation(turn);
        out.push(RigLeaf { name: *name, closed, motion, clip, duration: length(clip), shut: around([]), own: around([]), with: [true; 2] });
    }
    out
}

/// The rig of archetype `arch` of `game` (#725): its leaves (`leaves`) with their boxes, the way through
/// it and which half each leaf opens with. None for a model with no leaf, or whose leaves have no
/// collision (it can stand open, but there's no doorway to open for anyone).
pub fn rig(game: &Game, arch: u32) -> Option<DoorRig> {
    let mut leaves = leaves(game, arch);
    let model = WeaponModel::load_bare(game, arch).ok()?;
    let mut frame = vec![];
    // (no part hangs from a leaf: every part of the fourteen types is on its model's root)
    for p in &model.parts {
        let place = Transform::from_translation(p.offset).with_rotation(p.rotation);
        let tris = p.physics.into_iter().flat_map(|s| game.collision(s)).map(|(t, _)| t.map(|v| place.transform_point(v)));
        let Some(leaf) = leaves.iter_mut().find(|l| l.name == p.name) else {
            frame.extend(tris);
            continue;
        };
        let back = leaf.closed.compute_affine().inverse();
        for v in tris.flatten() {
            let own = back.transform_point3(v);
            leaf.shut = (leaf.shut.0.min(v), leaf.shut.1.max(v));
            leaf.own = (leaf.own.0.min(own), leaf.own.1.max(own));
        }
    }
    finish(leaves, &frame)
}

/// The rig of `leaves` whose boxes are known (`rig`), in a frame of the triangles `frame` (what of the
/// model stays put). The axis the leaves are thin along together is the way through (m01_a's craft gate
/// h_f8f66fa8 is two side doors, each thin along x, 3 m apart), unless the frame stands across it there
/// and leaves the other free: the Shrike gate h_0fb9cdec's leaf is a plug 4.3 m wide and 11.8 m long, in
/// a passage that goes along it. Its front is the axis' own way, but the other for a doorway on the far side
/// of its model (FAR_SIDE), whose near side is indoors. The axis their middles are spread along is the one
/// its halves lie along. Its halves stand beside each other: leaves over each other (the shutter
/// h_01ea42aa's eight, which lean out as they go down) make none. None if no leaf has a box.
fn finish(mut leaves: Vec<RigLeaf>, frame: &[[Vec3; 3]]) -> Option<DoorRig> {
    let has = |l: &RigLeaf| l.solid();
    let (lo, hi) = around(leaves.iter().map(|l| l.shut));
    if lo.cmpgt(hi).any() {
        return None;
    }
    let size = leaves.iter().filter(|l| has(l)).map(|l| l.shut.1 - l.shut.0).sum::<Vec3>();
    let flat = size.y < size.x.min(size.z);
    let centre = (lo + hi) * 0.5;
    let across = |axis: Vec3| {
        let reach = (hi - lo).dot(axis) * 0.5 + FRAME_NEAR;
        [axis, -axis].iter().any(|&d| frame.iter().any(|t| ray_triangle(t, centre, d).is_some_and(|k| k > 0.0 && k < reach)))
    };
    let (thin, long) = if (size.x < size.z) != flat { (Vec3::X, Vec3::Z) } else { (Vec3::Z, Vec3::X) };
    let front = if !flat && across(thin) && !across(long) { long } else { thin };
    let front = if centre.dot(front) < -FAR_SIDE { -front } else { front };
    let middle = |l: &RigLeaf| (l.shut.0 + l.shut.1) * 0.5;
    let (near, far) = around(leaves.iter().filter(|l| has(l)).map(|l| (middle(l), middle(l))));
    let spread = far - near;
    // (seen from the side it lies across: +z's right is x, +x's is -z)
    let along = if spread.x == spread.z { right_of(front) } else if spread.x > spread.z { Vec3::X } else { Vec3::NEG_Z };
    let right = if along.dot(right_of(front)) < 0.0 { -along } else { along };
    let half = (hi - lo).dot(right.abs()) * 0.5;
    for l in leaves.iter_mut().filter(|l| has(l)) {
        let off = (middle(l) - centre).dot(right);
        l.with = if off.abs() >= half * HALF_FROM {
            [off < 0.0, off > 0.0]
        } else {
            // (one across the middle: at the doorway's foot it opens with either half, so that what is
            // open is walked through at the floor; over it, with neither: the iris h_e509629f's two)
            [middle(l).y < centre.y; 2]
        };
    }
    let rig = DoorRig { leaves, front, right, flat };
    let beside = || {
        let [(a, b), (c, d)] = [Side::Left, Side::Right].map(|s| around(rig.working(Some(s)).map(|l| l.shut))).map(|b| (b.0.y, b.1.y));
        b.min(d) - a.max(c) > 0.5 * (b - a).min(d - c)
    };
    if rig.halves() && beside() {
        return Some(rig);
    }
    let leaves = rig.leaves.into_iter().map(|l| RigLeaf { with: [true; 2], ..l }).collect();
    Some(DoorRig { leaves, right: right_of(front), ..rig })
}

/// What is on the right of someone in front of a door, looking through it (`front`: the way out of its
/// front): forward x up.
pub fn right_of(front: Vec3) -> Vec3 {
    (-front).cross(Vec3::Y)
}
