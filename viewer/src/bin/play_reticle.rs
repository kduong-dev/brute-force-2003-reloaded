//! The crosshair's colour (#141): red while the reticle holds a lock on a hostile, else by what is
//! under the crosshair's centre: yellow on anything whose radar-contact is 2 or 4, green on a
//! living character of the player's own team, blue otherwise. Read from default.xbe (every
//! function cited is in docs/code-map/README.md; todo/141-crosshair-colours/spec.md) and checked
//! against the takes in todo/141-crosshair-colours/.
//!
//! Each frame, as the game's target selection (its selector B, vtable 0x39f754, run over the
//! world's living targets by 0xbd110) and the reticle controller (0xc5720) do it:
//!
//!  1. **The lock** (`select`). Every living character but the player is a candidate
//!     (FUN_000bf7a0) when:
//!     - it's hostile: the team table's row of the player's team, the column of theirs
//!       (FUN_000bf6d0 on 0x3ffd80, `damage::hostile`). The squad (team 0) locks teams 1, 7 and
//!       8 only: a neutral (team 2) or a teammate never;
//!     - its aim point is within reach of the gun's muzzle: game-options' 0.7 (`ReticuleOptions::
//!       lock_share`) x the gun's reach (FUN_00232520, `reach`). The aim point is the point of
//!       its aim capsule (`AimCapsule`, the character's vtable +0x134) nearest the crosshair's
//!       ray (FUN_0015b450). With a gun in the second hand (inventory +0x198, FUN_0014d310: Tex's
//!       berserk, `Player::second`) FUN_000bf7a0 keeps the smaller of the two guns' reaches and
//!       measures from that gun's muzzle (0xbf82a-0xbf8aa, `LockGun`); the box stays the gun in
//!       hand's;
//!     - projected on the HUD's 640 x 480 (in front of the camera, at most DEPTH_MAX deep) the aim
//!       point is inside a box round the crosshair's centre (FUN_000beb40): 33.6 x s units each
//!       way, s the gun's `WeaponDef::lock_box`, x KEEP_BOX for last frame's lock (0xbfae9), so a
//!       lock is kept further out than it's taken. While Flint's targeting is on the box is her
//!       skill's: 0.4 of the screen each way at s = 1 (its +0xc4 and +0x100, play_skills.rs
//!       `lock_shares`, `lock_box`), 128 x 96 units;
//!     - a ray from the camera to it (SIGHT_RANGE m) meets that character first, or nothing
//!       (FUN_000becf0). **With the OrgSen on** (vision mode 1, play_vision.rs) and a gun in hand
//!       whose bullet passes through what it hits (the Rail RVR, the Rail CLVR, the Saryl-45:
//!       h_11caf57b), a character within SEE_THROUGH m of the controlled one needs no ray: the lock
//!       sees through walls (FUN_000bf5a0 sets the selector's +0x50, FUN_000bfeb0 is the shortcut
//!       FUN_000bf7a0 takes in the ray's place, 0xbfbf3);
//!     - it's visible enough: its visibility (its skill's +0xe4, `skills::visibility`) at least
//!       LOCK_VISIBILITY, 0.1 (FUN_000bf6d0): a stealthed Hawk on another team isn't locked,
//!       nor under the centre (step 2).
//!
//!     Of the candidates, each has to beat the best "outer" score so far (`box_score`, over a box
//!     OUTER_BOX times as big) and then the best score so far (FUN_000bf7a0); of those the
//!     lowest cost, depth x (0.3 + 0.8 (1 - score)), under COST_MAX takes the lock
//!     (FUN_000bfe40): the most central, the nearer at a tie. They're tried in the squad's order:
//!     the demo's choice. The game walks the world's target list (0xba1c0), whose order isn't
//!     traced, and with the running best scores that order decides between close candidates.
//!
//!     **A turret** (#475, play_turrets.rs) is a candidate too, after the characters (the demo's
//!     order), while it's alive, when the team table's row of the player's team, the column of
//!     the turret's (turret+0x1c0), is set (FUN_000bf6d0's class-0x1d branch, 0xbf6e2-0xbf71f;
//!     a team of -1 never), with no visibility test. Its aim capsule (its vtable +0x134,
//!     0x15a280) is a point, its model's bounding sphere's centre, AIM_RADIUS x 0.75 of the
//!     sphere's radius thick (`TurretTarget`), and its sight ray must meet the turret's own
//!     object first, or nothing: the OrgSen's shortcut is a character's only (FUN_000bfeb0 asks
//!     for class 3). All 49 placements start on team 1, so the squad locks every one: red.
//!  2. **The centre ray** (0xc5720), with no lock: the first body or object on the ray through
//!     the crosshair's centre, within the gun's range (256 m with no gun in hand), decides:
//!     - a hostile (FUN_000bf550; a living turret on a team the player's is hostile to, #475):
//!       locked at once (red) with no gun in hand, in the scope, or when
//!       the gun's lock reach outruns its range (FUN_00232590 > FUN_002324c0: a mesh
//!       projectile's, the Therm Sweeper's 133 m against its 20 m); otherwise blue, whatever its
//!       radar-contact (the radar test is skipped, 0xc5943 -> 0xc5a3e);
//!     - a living character of the player's team, a team not hostile to itself (FUN_0004b960):
//!       green;
//!     - then anything else whose radar-contact is 2 or 4 (0xc59d7; `Player::radar_contact`,
//!       `Placement::radar_contact`): a teammate, a neutral, a placed object: yellow, over green;
//!     - anything else, or nothing: blue.
//!  3. **The tint** (0xc6380, FUN_000bbd70): red with a lock, else as the centre ray said; a
//!     step on the frame it changes (the takes: no fade).
//!  4. **The aim** (0xc5b90 -> FUN_0011e9d0, char+0x804): with the OrgSen on and a target, its
//!     point whatever the world between (0xc5720 copies the selection's point into the aim and
//!     returns before its world ray: `orgsen` in `update_reticle`); else, with a lock, the point the controlled
//!     character's guns aim at (`Reticle::aim`, play.rs `Player::lock_aim`; FUN_0011aa20 gives it
//!     to each gun, FUN_0022e5b0 aims the muzzle at it): the centre ray's point when the ray meets
//!     the locked body or turret (0xc59fe), else the lock's aim point (0xc5330 -> 0xc5170: the
//!     selection's).
//!     So a shot near a hostile in the lock box goes to it; Flint's targeting box is what makes
//!     hers hit: #35 take28, the reticle on the frozen Shrike's body, had 1 hit in 8 off and 7 in
//!     8 on. The demo's check aims 7 degrees off the body instead (0 in 8 off, 8 in 8 on): its
//!     bodies are solid cylinders the centre ray hits, so its shots on the body hit with the skill
//!     off too (play_skills.rs `Targeting`). Without a lock it gives the centre ray's point, which
//!     the demo's shots go to already.
//!
//! The ranges (the centre ray's, the lock's reach) are the gun's in the player's hands
//! (FUN_002324c0 through the skill's +0x54: Flint's rifles x1.25, play_skills.rs
//! `weapon_range`).
//!
//! Not in: the line-of-fire ray (0xc54d0: an obstacle between the gun and the locked target shows
//! its own colour after two frames; not filmed), the alpha's blink (controller
//! +0x94 bit 1: what sets it isn't traced), the scoped lock box (0x11cfb5: once the scope-in's
//! 0.85 s timer, char+0x7c8, is out, FUN_000c5d20 takes the skill's +0x58, 0.2, Flint's 0.8,
//! in place of 1.0: the demo's scope keeps the gun's box), the crosshair moving onto a lock
//! (0xc5a50 and FUN_000c5e20 at the skill's +0xf8 speed: the takes' crosshair stays put) and a
//! moving target's lead (FUN_0022e5b0, for a bullet that isn't instant).
//! The demo's bodies are solid cylinders (`ray_body`), so the centre ray doesn't slip between an
//! arm and the body as the game's does (take04's 2-3 frame blue gaps), and the dead aren't hit
//! by it (the game's ray meets a body and tests its radar-contact). A choice of the demo's
//! (step 1): the candidates are tried in the squad's order.
//!
//! Test hooks:
//!  - BF_RETICLE_LOG=1 prints the tint, the lock and what the centre ray meets when they change
//!    (=2 every frame), with each hostile's aim point on the HUD and the box it's tested against.
//!  - BF_TEST_SWEEP=<deg>|<from>,<to>,<deg/s>[;...] turns the camera, to sweep the crosshair
//!    across a target (`sweep`).
//!  - BF_TEST_RADAR=<object>,<value>[;...] sets a level object's radar-contact by its name
//!    (h_xxxxxxxx) as the map starts (`test_radar`). The crosshair still passes the invisible
//!    blocker round an object that has its contact from here alone (#700), so it turns yellow on
//!    the object's own collision. Test map NPCs: play_testtools.rs's BF_TEST_NPC_RADAR.

use super::*;
use super::turrets::{TurretQuery, TurretTarget, Turrets};
use bf_viewer::bf::character::{ReticuleOptions, YELLOW_CONTACTS};
use bf_viewer::bf::hash::h;

/// The crosshair's alpha: 229 / 255, FUN_000c6280's 0.9 (0xc6290) x 255 (0x3a50e8), truncated
/// into the sub-widget's +0x10 (0xc6373); read live at every draw in #141, 10 HP too.
const ALPHA: f32 = 229.0 / 255.0;
/// A fade's share of the alpha is raised to this (the console blends in sRGB values, Bevy's UI
/// in linear light; the skill label's fade and Flint's marker do the same).
const FADE_SRGB: f32 = 2.2;
/// FUN_000bbd70's tints (jump table 0xbbe34; bytes R G B, alpha 255): style 0 blue 50 150 255,
/// 1 red 160 32 32, 5 green 68 220 68, 6 yellow 200 200 0. The weapon's crosshair texture is
/// drawn in them at ALPHA, and the console blends in the stored sRGB values. Bevy's UI blends in
/// linear light, where the same colour at that alpha comes out brighter (the blue's B 243
/// against 232 over the takes' dark ground), so each is drawn as the colour that gives the
/// game's result over take08's ground (14, 16, 26), as `METER_ORANGE` is: (49, 143, 243),
/// (152, 32, 32), (66, 209, 67), (190, 190, 0) (spec 7.1).
pub const BLUE: Color = Color::srgba(49.0 / 255.0, 143.0 / 255.0, 243.0 / 255.0, ALPHA);
/// See BLUE: the game's 160 32 32.
pub const RED: Color = Color::srgba(152.0 / 255.0, 32.0 / 255.0, 32.0 / 255.0, ALPHA);
/// See BLUE: the game's 68 220 68.
pub const GREEN: Color = Color::srgba(66.0 / 255.0, 209.0 / 255.0, 67.0 / 255.0, ALPHA);
/// See BLUE: the game's 200 200 0.
pub const YELLOW: Color = Color::srgba(190.0 / 255.0, 190.0 / 255.0, 0.0, ALPHA);

/// The HUD's screen in units (FUN_000beb40 sizes the box by the view's, the owner's +0x20 /
/// +0x22: 640 x 480 full screen; FUN_000ab390 puts the crosshair's centre at half its width).
const SCREEN: Vec2 = Vec2::new(640.0, 480.0);
/// 0xc50b0: the box's width share is game-options' x 0.75 (0x3a510c, the 4:3 aspect), so the box
/// is square on the screen.
const BOX_ASPECT: f32 = 0.75;
/// FUN_000beb40's outer box: 2.5 x the box (0x3c0554).
const OUTER_BOX: f32 = 2.5;
/// 0xbfae9: the box is 1.2 x (0x3f99999a) for the character locked last frame, 1.0 for another.
const KEEP_BOX: f32 = 1.2;
/// FUN_000bfe40's cost of a candidate, depth x (COST_BASE + COST_OFF x (1 - score)): its share of
/// the depth however central it is, 0.3 (0x3a50b0, at 0xbfe57).
const COST_BASE: f32 = 0.3;
/// FUN_000bfe40: the share of the depth a candidate at the box's edge adds over one at its
/// centre, 0.8 (0x3a5014, at 0xbfe4e).
const COST_OFF: f32 = 0.8;
/// The highest cost that takes the lock (m): selector B's +0x48 (0x439a8000 = 309, set at
/// 0xbcbeb), which FUN_000beae0 starts each frame's best at.
const COST_MAX: f32 = 309.0;
/// FUN_000bf7a0: an aim point deeper than this (m, 0x3a503c) isn't a candidate.
const DEPTH_MAX: f32 = 206.0;
/// The lock's sight ray (m): FUN_000bf7a0 hands FUN_000becf0 256.0 (0x43800000).
const SIGHT_RANGE: f32 = 256.0;
/// How near (m) a character must be to the controlled one to be locked without the sight ray while
/// the OrgSen is on and the gun's bullet passes through (FUN_000bfeb0: the squared distance between
/// their positions under 5625.0 at 0xbfeee, 75 squared).
const SEE_THROUGH: f32 = 75.0;
/// The centre ray's length with no gun in hand (m): 0xc57d9 (256.0, 0x43800000).
const NO_GUN_RANGE: f32 = 256.0;
/// FUN_00232520: a burst of pellets (no delay between its shots, more than one: the Bower 20's
/// six) reaches 0.9 of its range.
const PELLET_REACH: f32 = 0.9;
/// FUN_00232520: a mesh projectile that splits at its apogee (WM_MIRV_ON_APOGEE) adds 0.75 of
/// its range.
const APOGEE_REACH: f32 = 0.75;
/// WM_MIRV_ON_APOGEE (the WM_ name table 0x3be7f4, the bullet's `<mirv>` mode): FUN_00232520
/// adds APOGEE_REACH of the range for it.
const MIRV_ON_APOGEE: i64 = 1;
/// WM_MIRV_ON_EXPLODE (0x3be7f4): FUN_00232520 adds the whole range again for it (the Therm
/// Sweeper's).
const MIRV_ON_EXPLODE: i64 = 2;
/// The bullet-type whose reach FUN_00232520 lengthens: BTYPE_MESH_PROJECTILE (0x3bd63c).
const MESH_PROJECTILE: i64 = 2;
/// 0x121d00, a character's aim capsule (its vtable +0x134): its top end is this share of the way
/// from its "Bip01 Head" node to its root node (0x3ecccccd, 0x121d73).
const CAPSULE_TOP: f32 = 0.4;
/// 0x121d00: the capsule's bottom end is this share of the head-to-root length past the root,
/// below the hips (0x3f000000, 0x121dc8).
const CAPSULE_BELOW: f32 = 0.5;
/// 0x121d00: the capsule's radius, as a share of the head-to-root length (0x3a51e4, 0x121e91).
const CAPSULE_THICK: f32 = 0.15;

/// FUN_000bf6d0: a character less visible than this (its combat target's slot 0, the skill's
/// +0xe4: `skills::visibility`) isn't a candidate, for the selection nor the lock under the
/// centre (FUN_000bf550 asks it too): 0.1 at 0x3a4ff0. A stealthed Hawk drops under it 0.9 s
/// into her fade, and a shot puts her over it for about 0.22 s (her factor back from 0 at 4 a
/// second).
const LOCK_VISIBILITY: f32 = 0.1;

/// The crosshair's tint this frame: the reticle sub-widget's style (+0x30), set by 0xc6380.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Tint {
    /// style 0: no lock, nothing of note under the centre
    #[default]
    Blue,
    /// style 1: a lock
    Red,
    /// style 5: the reticle widget's state 1, a teammate under the centre (0xc59c4)
    Green,
    /// style 6: its state 2, a radar-contact 2 or 4 under the centre (0xc59e4)
    Yellow,
}

impl Tint {
    /// The colour the HUD draws it in (BLUE, RED, GREEN, YELLOW).
    pub fn color(self) -> Color {
        match self {
            Tint::Blue => BLUE,
            Tint::Red => RED,
            Tint::Green => GREEN,
            Tint::Yellow => YELLOW,
        }
    }
}

/// What the reticle can lock (the selector's +8, the controller's +0x9c): a character, or a
/// turret (#475: its `Level::objects` index).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
    Character(Who),
    Turret(usize),
}

/// The reticle this frame: its tint and lock (the controller's +0x9c, copied from the
/// selection's by 0xc52c0 or taken under the centre ray), the aim point it gives the controlled
/// character's guns with the lock (step 4), and the selection's lock of last frame (FUN_000beae0
/// keeps it at the selector's +8), whose box is KEEP_BOX bigger.
#[derive(Resource)]
pub struct Reticle {
    pub tint: Tint,
    /// the lock on a character
    pub lock: Option<Who>,
    /// the lock on a turret (#475: its `Level::objects` index), as `lock` is on a character. The
    /// tint and the guns' aim follow it; Flint's targeting marker and the effect skills read the
    /// lock on a character only
    pub turret: Option<usize>,
    pub aim: Option<Vec3>,
    /// the crosshair's alpha (FUN_000c6280: ALPHA through the skill's +0xfc; Flint's targeting
    /// fades it as its marker fills, play_targeting.rs)
    pub alpha: f32,
    /// how deep along the view the centre ray's point lies (m): the controller's +0xb8, what the
    /// ray meets or else the point at its full range (FUN_000becf0). The follow camera focuses
    /// the scope on its depth (FUN_000702a0's cam+0x1f8, through FUN_000621c0), which sizes
    /// Flint's scope overlay (play_scope_view.rs)
    pub depth: f32,
    /// the centre ray's point itself (the controller's +0xb8): what the ray meets, else the point
    /// at its full range. The Move To cursor snaps to the world point nearest it (#319,
    /// play_squad_menu.rs: the cursor is a reticle controller too, FUN_000bd860 over
    /// FUN_000c4f60, whose update runs this ray, 0xc5720)
    pub point: Vec3,
    /// where the camera was as this frame's centre ray left it (the view's eye): an effect skill's
    /// target point casts its ray from here toward `point` (0x13df70: the view's camera, +0x10, its
    /// +0x48 sub-object's vtable +0xc; play_effect_skills.rs)
    pub eye: Vec3,
    /// the camera as this frame drew it (`View`), for what's projected onto the HUD: the cursor's
    /// "inside the screen" test (0xbdef0)
    pub(super) view: Option<View>,
    kept: Option<Target>,
    /// the tint, lock and what's under the centre that BF_RETICLE_LOG printed last
    logged: String,
}

impl Default for Reticle {
    fn default() -> Self {
        Reticle { tint: Tint::Blue, lock: None, turret: None, aim: None, alpha: ALPHA, depth: 0.0, point: Vec3::ZERO, eye: Vec3::ZERO, view: None,
                  kept: None, logged: String::new() }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Reticle>()
        .add_systems(OnEnter(AppState::Playing), ((|mut commands: Commands| commands.insert_resource(Reticle::default())), test_radar).after(setup))
        .add_systems(Update, sweep.after(read_input).before(squad_control).run_if(in_state(AppState::Playing)))
        // (once the characters have moved and the camera is where it's drawn; before the HUD)
        .add_systems(Update, update_reticle.after(follow_camera).before(update_weapons).run_if(in_state(AppState::Playing)));
}

/// The crosshair's centre on the HUD (FUN_000ab390: 0.4 of the height, game-options'
/// h_1a504c05, the middle in the scope), as play_hud.rs draws it: (320, 192), (320, 240) scoped.
pub(super) fn crosshair_centre(p: &Player) -> Vec2 {
    Vec2::new(SCREEN.x * 0.5, SCREEN.y * 0.5 * (1.0 - CROSSHAIR_UP * (1.0 - p.scope)))
}

/// The camera as drawn: where it is, its turn, the tangent of half its vertical field of view
/// and its near plane. The HUD's 640 x 480 is 4:3 centred in the window at its height, so a unit
/// is the same across and down: 240 units are that tangent at unit depth.
#[derive(Clone, Copy)]
pub(super) struct View {
    at: Vec3,
    turn: Quat,
    tan: f32,
    near: f32,
}

impl View {
    /// The main camera's view.
    pub(super) fn of(tr: &Transform, pp: &PerspectiveProjection) -> View {
        View { at: tr.translation, turn: tr.rotation, tan: (pp.fov * 0.5).tan(), near: pp.near }
    }

    /// The tangent of half its field of view across the HUD's 4:3 screen (320 units at unit
    /// depth).
    pub(super) fn tan_across(&self) -> f32 {
        self.tan * SCREEN.x / SCREEN.y
    }

    /// The world direction through a HUD point, with unit depth along the view (FUN_0006dfc0's
    /// ray, divided by the near plane as FUN_000bf7a0 does).
    fn through(&self, hud: Vec2) -> Vec3 {
        self.turn * Vec3::new((hud.x - 320.0) / 240.0 * self.tan, (240.0 - hud.y) / 240.0 * self.tan, -1.0)
    }

    /// How deep a world point is along the view (m).
    fn depth(&self, p: Vec3) -> f32 {
        -(self.turn.inverse() * (p - self.at)).z
    }

    /// A world point on the HUD and its depth, if it's in front of the near plane (FUN_0006e270).
    pub(super) fn project(&self, p: Vec3) -> Option<(Vec2, f32)> {
        let v = self.turn.inverse() * (p - self.at);
        let depth = -v.z;
        (depth > self.near).then(|| (Vec2::new(320.0 + v.x / depth / self.tan * 240.0, 240.0 - v.y / depth / self.tan * 240.0), depth))
    }
}

/// A character's aim capsule (0x121d00, the character's vtable +0x134): a segment from `top`
/// to `bottom`, `radius` thick. FUN_000bf7a0 takes its point nearest the crosshair's ray as the
/// character's aim point.
struct AimCapsule {
    top: Vec3,
    bottom: Vec3,
    radius: f32,
}

impl AimCapsule {
    /// `u`'s: with d = its root node (`missile::root_point`, the hips) less its "Bip01 Head"
    /// node, from the head + CAPSULE_TOP x d to the root + CAPSULE_BELOW x d, CAPSULE_THICK x |d|
    /// thick; with no head node a point at the root (0x121ea6).
    fn of(u: &Player) -> AimCapsule {
        let root = missile::root_point(u);
        let Some(head) = head_point(u) else { return AimCapsule { top: root, bottom: root, radius: 0.0 } };
        let d = root - head;
        AimCapsule { top: head + d * CAPSULE_TOP, bottom: root + d * CAPSULE_BELOW, radius: d.length() * CAPSULE_THICK }
    }

    /// A turret's (0x15a280 with no h_10f81d34 hardpoint on its model): a point at its model's
    /// sphere's centre, `TurretTarget::radius` thick.
    fn of_turret(t: &TurretTarget) -> AimCapsule {
        AimCapsule { top: t.centre, bottom: t.centre, radius: t.radius }
    }

    fn middle(&self) -> Vec3 {
        (self.top + self.bottom) * 0.5
    }

    /// FUN_0015b450: the point of the capsule nearest `p`: the segment's nearest point, moved the
    /// radius toward `p`.
    fn nearest(&self, p: Vec3) -> Vec3 {
        let ab = self.bottom - self.top;
        let (t, len2) = (ab.dot(p - self.top), ab.length_squared());
        let on = if t <= 0.0 { self.top } else if t >= len2 { self.bottom } else { self.top + ab * (t / len2) };
        let to = p - on;
        let d = to.length();
        if d > 1e-6 { on + to * (self.radius / d) } else { on }
    }
}

/// Where `u`'s "Bip01 Head" node is (char+0x3e8, found at 0x12f95d): its bone in the pose as
/// drawn (play_damage.rs's `model_root` x `last_world`), or in its ragdoll when it is dead (or
/// lies limp, thrown out of a hummer that rolled over: #668, play_vehicle_seated.rs). The aim capsule (0x121d00) reads the node's place at +0x38 and the AI's sight ray
/// (FUN_0004cea0, play_brain.rs `ray_point`) reads the same three floats. The game's node name is
/// built by FUN_0012e870 (the call at 0x12f8be): the type's prefix (type+0x320, "Bip01" by default,
/// 0x40cb9c), a space and "Head" (0x40cb84). The demo looks up "Bip01 Head" only, the default
/// prefix: whether any type in the data sets another isn't checked. A character without the node
/// has char+0x3e8 0, and its readers fall back (the capsule and the sight ray to the root node, the
/// fov test to the character's position and facing).
pub(super) fn head_point(u: &Player) -> Option<Vec3> {
    let l = u.loaded.as_ref()?;
    let i = l.model.bones.iter().position(|&b| b == h("Bip01 Head"))?;
    // (or in the ragdoll of one lying limp, thrown out of a hummer, #668: play_vehicle_seated.rs `ragdoll`)
    if let Some(r) = u.ragdoll.as_ref().or(super::vehicle_seated::ragdoll(u).filter(|_| super::vehicle_seated::lying(u))) {
        return r.bone_world(i);
    }
    // (the model's root as drawn, `damage::model_root`: a rider seated in a hummer's, #668, where its seat put it)
    Some(damage::model_root(u).transform_point3(u.last_world.get(i)?.w_axis.truncate()))
}

/// A held gun's muzzle (FUN_00232180): its hardpoint on the hand as posed, as play.rs's shots
/// leave from it, the gun held at `mount` (its `in_hand`, or its `second_hand` in Tex's berserk);
/// None while it isn't held there. The hand as drawn: in the first-person view the arms are moved
/// up into the picture, where the shots leave the muzzle (`first_person::drawn_world`, #484), and
/// on the model as drawn, its root's lift included (`damage::model_root`, the root `head_point`
/// reads its bone through): the game's muzzle and head are frames of the same drawn model's nodes
/// (FUN_0022e780 composes the muzzle part's node frame with the hardpoint's, the head node's
/// +0x38..+0x40 is the three floats FUN_00057360 reads at 0x57470), so whatever lifts the
/// model lifts both (#548). The lift is the stance's or the crouch clip's own (`Player::lift_now`).
/// It is negative where the model's soles stand nearer its root than the demo's GROUND does (an
/// Ugly's -0.117 m, the clip's `root-height` agreeing: `BF_LIFT_LOG`), so such a model's corridor
/// starts lower than it did before #548.
fn muzzle(p: &Player, w: &HeldWeapon, mount: Option<(usize, Quat, Vec3)>) -> Option<Vec3> {
    let (hb, r, t) = mount?;
    Some((damage::model_root(p) * *first_person::drawn_world(p).get(hb)?).transform_point3(r * w.muzzle.point + t))
}

/// The muzzle of the gun `p` holds in its hand: where an AI's muzzle corridor starts (FUN_00057360
/// asks the weapon in hand for muzzle 0's world position, FUN_00232180: play_brain.rs `Gun`), the
/// same point `muzzle` gives the reticle and the point the demo's shots leave from (play.rs
/// `step_player`, whose root has the same lift since #548). None without a gun in the hand, and
/// before the character's first pose (`Player::last_world`).
pub(super) fn gun_muzzle(p: &Player) -> Option<Vec3> {
    let w = p.loaded.as_ref()?.weapons.get(p.weapon)?;
    muzzle(p, w, w.in_hand)
}

/// What FUN_000bf7a0 measures a candidate by: the lock box's scale (the gun in hand's
/// `WeaponDef::lock_box`: the reticle's own, FUN_000c5d20), and the lock's reach (game-options'
/// share x FUN_00232520) with the muzzle it's measured from (FUN_000bff40 at 0xbfb14, from
/// FUN_00232180). The reach is the gun in hand's, or the second hand's when one is drawn and
/// reaches less (0xbf82a-0xbf8aa: the smaller reach and its gun are kept): in Tex's berserk with
/// the LZR-50 in hand and the Jax-iC second, the Jax-iC's.
#[derive(Clone, Copy)]
struct LockGun {
    lock_box: f32,
    reach: f32,
    muzzle: Vec3,
}

/// FUN_00232520: how far a gun reaches for the lock in `u`'s hands, before game-options' share.
/// Its range (FUN_002324c0: the bullet's `range` through the holder's skill, play_skills.rs
/// `weapon_range`: Flint's rifles x1.25), x PELLET_REACH for a burst of pellets; a mesh
/// projectile's adds its second timer x its speed, and its range again (MIRV_ON_EXPLODE) or
/// APOGEE_REACH of it (MIRV_ON_APOGEE). The Therm Sweeper: 20 + 20 + 5 x 30 = 190 m (read live in
/// #141), its lock 133 m. The attack goals' stand-off reads it too (FUN_00023e40, FUN_00023da0:
/// play_goals.rs, #336).
pub(super) fn reach(u: &Player, def: &WeaponDef) -> f32 {
    let range = skills::weapon_range(u, def);
    if def.shots.bullet_type != MESH_PROJECTILE {
        return if def.shots.burst_delay == 0.0 && def.shots.burst_count > 1 { range * PELLET_REACH } else { range };
    }
    let flight = def.bullet_after * def.bullet_speed;
    match def.mirv_mode {
        MIRV_ON_EXPLODE => range + range + flight,
        MIRV_ON_APOGEE => range * APOGEE_REACH + range + flight,
        _ => range + flight,
    }
}

/// FUN_000beb40: how central the HUD point `at` is in the box of half-size `half` round the
/// crosshair's centre: (score, outer). Each is a smoothstep, (3 - 2w) w², of w = the square root
/// of (1 - dx / x)(1 - dy / y): the score over the box itself (0 outside it), the outer one over
/// a box OUTER_BOX times as big (0 outside that).
fn box_score(at: Vec2, centre: Vec2, half: Vec2) -> (f32, f32) {
    let d = (at - centre).abs();
    let outer = half * OUTER_BOX;
    if half.x <= 0.0 || half.y <= 0.0 || d.x >= outer.x || d.y >= outer.y {
        return (0.0, 0.0);
    }
    let smooth = |w: f32| (3.0 - 2.0 * w) * w * w;
    let wide = smooth(((1.0 - d.x / outer.x) * (1.0 - d.y / outer.y)).sqrt());
    let score = if d.x < half.x && d.y < half.y { smooth(((1.0 - d.x / half.x) * (1.0 - d.y / half.y)).sqrt()) } else { 0.0 };
    (score, wide)
}

/// FUN_000bfeb0: whether a character `distance` m from the controlled one needs no sight ray:
/// the selector's flag (`see_through`: the OrgSen on and the gun's bullet passing through,
/// FUN_000bf5a0) and its squared distance under 5625.0, 75 m.
fn sees_through(see_through: bool, distance: f32) -> bool {
    see_through && distance * distance < SEE_THROUGH * SEE_THROUGH
}

/// FUN_000becf0 from FUN_000bf7a0: whether the ray from the camera through `point`
/// (SIGHT_RANGE m) meets `target`'s body before anything else, or meets nothing. The world or
/// another body first hides it; a blocker doesn't, save the one close round an object the crosshair
/// can turn yellow over (`crosshair_ray`).
fn in_sight(from: Vec3, point: Vec3, target: Who, squad: &Squad) -> bool {
    let dir = (point - from).normalize_or_zero();
    let wall = crosshair_ray(from, dir, SIGHT_RANGE, &[]);
    let body = squad.0.iter().filter(|u| !u.dead).filter_map(|u| ray_body(from, dir, u, SIGHT_RANGE).map(|t| (t, u.who())))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match (body, wall) {
        (Some((t, who)), Some(w)) => t <= w && who == target,
        (Some((_, who)), None) => who == target,
        (None, wall) => wall.is_none(),
    }
}

/// FUN_000becf0 from FUN_000bf7a0 for a turret: whether the ray from the camera through `point`
/// (SIGHT_RANGE m) meets the level object `object` (the turret's collision) before anything
/// else, or meets nothing.
fn object_in_sight(from: Vec3, point: Vec3, object: usize, squad: &Squad) -> bool {
    let dir = (point - from).normalize_or_zero();
    let Some(arena) = world::arena() else { return false };
    let hit = arena.ray_object(from, dir, SIGHT_RANGE);
    let body = squad.0.iter().filter(|u| !u.dead).filter_map(|u| ray_body(from, dir, u, SIGHT_RANGE)).min_by(|a, b| a.total_cmp(b));
    match hit {
        Some((t, o)) => o == Some(object) && body.is_none_or(|b| b > t),
        None => body.is_none(),
    }
}

/// Whether the player's team `team` locks a turret on team `other` (FUN_000bf6d0's class-0x1d
/// branch, 0xbf6e2-0xbf71f): the team table's row `team`, column `other`, set
/// (`damage::hostile`); either team -1, never.
fn hostile_turret(team: u8, other: i64) -> bool {
    u8::try_from(other).is_ok_and(|o| damage::hostile(team, o))
}

/// What the crosshair's centre ray meets first (0xc5720's FUN_000becf0): a living character (a
/// `Squad` index) or a level's placed object (its `Level::objects` index; None for the terrain,
/// the flat floor and anything that isn't one).
#[derive(Clone, Copy, Debug)]
enum Under {
    Body(usize),
    Object(Option<usize>),
}

/// The first body or object on the ray from `from` along `dir`, within `range` (m), and how far, leaving out the placed objects
/// `own` (`Tri::object`): the hummer the player rides and what stands in its hull (play_vehicle_camera.rs `ridden_objects`, #630),
/// as the ray on foot passes the player's own body. The view hangs outside the hull, over its roof, and the ray (6 degrees over
/// the view's axis, `CROSSHAIR_Y`) meets the roof whenever the view looks far enough down; with the hull left out it meets what
/// the view points at. **The demo's own rule: the game has no vehicle and no footage shows an order from one.** Empty on foot and
/// whenever the ride's view isn't the picture (`update_reticle`): the same calls as before. Nor does the ray meet a body in the
/// player's hummer (#561, play_vehicle_riders.rs `aboard`: the riders in their seats and the driver's body parked beside it after a
/// hand-over to a rider): the driver's body is hidden, and the riders, drawn in their seats since #668, ride in the hull the ray
/// passes, as part of the ride (the crosshair's ray from the ride's view would meet the bed's two whenever it looks down over them).
fn under_ray(from: Vec3, dir: Vec3, range: f32, squad: &Squad, own: &[u32]) -> Option<(f32, Under)> {
    // (the flat floor's, with or without the test tools' scenery, #185: no level objects, but the
    // turrets the editor placed there, which its arena holds by object: #538)
    let world = match world::arena().filter(|a| !a.is_flat()) {
        Some(a) => a.ray_object_past(from, dir, range, own).map(|(t, o)| (t, Under::Object(o))),
        None => crosshair_ray(from, dir, range, own).map(|t| (t, Under::Object(placed_object(from, dir, range, t, own)))),
    };
    let body = squad.0.iter().enumerate().filter(|(_, u)| !u.dead && !super::vehicle_riders::aboard(u))
        .filter_map(|(i, u)| ray_body(from, dir, u, range).map(|t| (t, Under::Body(i))))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match (body, world) {
        (Some(b), Some(w)) => Some(if b.0 <= w.0 { b } else { w }),
        (b, w) => b.or(w),
    }
}

/// The turret the editor placed on the flat floor (#538) that the flat floor's ray, which met the
/// world `t` m along (`crosshair_ray`), met at that point, if it did: its object number (`Turret::object`).
/// The flat floor's arena holds a placed turret's collision by object (`Arena::place_turret`), as a
/// level's arena holds its objects', and `crosshair_ray` stops at it as at the ground, a pillar or a
/// box; `range` is the ray's length and `own` the objects the ray leaves out (`under_ray`).
fn placed_object(from: Vec3, dir: Vec3, range: f32, t: f32, own: &[u32]) -> Option<usize> {
    let arena = world::arena().filter(|a| a.is_flat() && a.has_objects())?;
    arena.ray_object_past(from, dir, range, own).filter(|&(x, _)| (x - t).abs() < PLACED_SLACK).and_then(|(_, o)| o)
}

/// How near (m) the arena's object may be to the flat floor's ray's hit for the ray to count as
/// on it (`placed_object`): both come from the arena's triangles when it is one, so they agree to
/// rounding. The demo's.
const PLACED_SLACK: f32 = 1e-3;

/// A character's name for the log.
fn name(u: &Player) -> String {
    format!("{}{}", unit_name(u), u.npc.map_or(String::new(), |n| format!(" (NPC {})", n.id)))
}

/// What FUN_000bf7a0 measures each candidate against: the camera, the crosshair's centre and the
/// direction through it, the lock box's half-size, and the gun's reach and muzzle (`LockGun`).
struct Pick<'a> {
    view: &'a View,
    centre: Vec2,
    along: Vec3,
    half: Vec2,
    reach: f32,
    muzzle: Vec3,
}

/// FUN_000bf7a0's running best over the candidates (the selector's): the outer score, the score
/// and the cost (from COST_MAX, FUN_000beae0), and the lock so far with its aim point.
struct Best {
    wide: f32,
    score: f32,
    cost: f32,
    lock: Option<(Target, Vec3)>,
}

/// FUN_000bf7a0's tests on one candidate whose aim capsule is `capsule` (see the module's notes,
/// step 1): its aim point within the gun's reach, in front and not too deep, inside the box
/// (KEEP_BOX bigger for last frame's lock: `kept`), in sight (`sight` on the aim point), then
/// better than the best so far. With `notes` (BF_RETICLE_LOG) a note on it under `label`, made
/// only then.
#[allow(clippy::too_many_arguments)]
fn consider(best: &mut Best, pick: &Pick, target: Target, capsule: &AimCapsule, kept: bool, sight: &dyn Fn(Vec3) -> bool, label: &dyn Fn() -> String,
            mut notes: Option<&mut Vec<String>>) {
    let Pick { view, centre, along, half, reach, muzzle } = *pick;
    // the crosshair's ray at the depth of the capsule's middle (FUN_000a0c60)
    let aim = capsule.nearest(view.at + along * view.depth(capsule.middle()));
    let f = if kept { KEEP_BOX } else { 1.0 };
    // (the log's note, its text made only when the log is on)
    let mut note = |why: &dyn Fn() -> String| if let Some(n) = notes.as_deref_mut() { n.push(format!("{} {}", label(), why())) };
    if muzzle.distance(aim) > reach {
        note(&|| format!("out of reach: {:.1} m from the muzzle, reach {reach:.1}", muzzle.distance(aim)));
        return;
    }
    let Some((at, depth)) = view.project(aim).filter(|&(_, d)| d <= DEPTH_MAX) else {
        note(&|| "behind the camera or too deep".into());
        return;
    };
    let (score, wide) = box_score(at, centre, half * f);
    let place = || {
        let off = at - centre;
        format!("at ({:+.1}, {:+.1}) units, box {:.1}{}", off.x, off.y, half.x * f, if f > 1.0 { " (kept)" } else { "" })
    };
    if wide <= best.wide {
        note(&|| format!("{}: outside, or not first", place()));
        return;
    }
    if !sight(aim) {
        note(&|| format!("{}: hidden", place()));
        return;
    }
    best.wide = wide;
    if score <= best.score {
        note(&|| format!("{}: outside the box", place()));
        return;
    }
    best.score = score;
    let cost = depth * (COST_BASE + COST_OFF * (1.0 - score));
    if cost < best.cost {
        best.cost = cost;
        best.lock = Some((target, aim));
        note(&|| format!("{}: locks (score {score:.2}, {depth:.1} m deep)", place()));
    }
}

/// The selection's lock this frame and its aim point (see the module's notes, step 1): the
/// characters, then the living turrets (`turrets`, #475); with `notes` (BF_RETICLE_LOG) a note on
/// each hostile for the log, made only then.
#[allow(clippy::too_many_arguments)]
fn select(player: &Player, squad: &Squad, turrets: &[TurretTarget], view: &View, centre: Vec2, gun: Option<LockGun>, see_through: bool,
          options: &ReticuleOptions, kept: Option<Target>, mut notes: Option<&mut Vec<String>>) -> Option<(Target, Vec3)> {
    // (FUN_000bf7a0 needs a gun in hand)
    let LockGun { lock_box, reach, muzzle } = gun?;
    // the box's shares of the screen: the reticle's own (0xc50b0), or the skill's while it puts
    // its own in the selection (Flint's targeting's +0xc4, 0x13cd30)
    let shares = skills::lock_shares(player).unwrap_or([options.box_share * BOX_ASPECT, options.box_share]);
    let half = Vec2::new(SCREEN.x * shares[0], SCREEN.y * shares[1]) * 0.5 * lock_box;
    let pick = Pick { view, centre, along: view.through(centre), half, reach, muzzle };
    let mut best = Best { wide: 0.0, score: 0.0, cost: COST_MAX, lock: None };
    for u in squad.0.iter().filter(|u| !u.dead && damage::hostile(player.team, u.team)) {
        if skills::visibility(u) < LOCK_VISIBILITY {
            if let Some(n) = notes.as_deref_mut() {
                n.push(format!("{} unseen: visibility {:.2}", name(u), skills::visibility(u)));
            }
            continue;
        }
        let target = Target::Character(u.who());
        // (FUN_000bfeb0: with the OrgSen on and a pass-through gun, a character within SEE_THROUGH m
        // of the controlled one is seen whatever stands between)
        let sight = |aim: Vec3| sees_through(see_through, player.position.distance(u.position)) || in_sight(view.at, aim, u.who(), squad);
        consider(&mut best, &pick, target, &AimCapsule::of(u), kept == Some(target), &sight, &|| name(u), notes.as_deref_mut());
    }
    // the living turrets on a team the player's is hostile to (FUN_000bf6d0's class-0x1d branch:
    // no visibility test; FUN_000bfeb0's shortcut is a character's only)
    for t in turrets.iter().filter(|t| hostile_turret(player.team, t.team)) {
        let target = Target::Turret(t.object);
        let sight = |aim: Vec3| object_in_sight(view.at, aim, t.object, squad);
        let label = || format!("turret {}", t.object);
        consider(&mut best, &pick, target, &AimCapsule::of_turret(t), kept == Some(target), &sight, &label, notes.as_deref_mut());
    }
    best.lock
}

/// The reticle each frame (see the module's notes).
#[allow(clippy::too_many_arguments)]
pub(super) fn update_reticle(player: Res<Player>, squad: Res<Squad>, game: Res<GameData>, map: Res<MapLevel>,
                  camera: Query<(&Transform, &Projection), With<MainCamera>>, mut reticle: ResMut<Reticle>, marker: Res<targeting::Marker>,
                  menu: Res<super::squad_menu::SquadMenu>, turrets: Res<Turrets>, turret_list: TurretQuery, ride: Res<super::vehicles::VehicleControl>) {
    // the alpha (FUN_000c6280): 0.9 through the skill's +0xfc, here the share it leaves of the
    // marker's last fill (Flint's targeting: 1 - the fill), times FUN_000c17c0's share under the
    // Squad Command menu (gone as it fades in, none while the Move To cursor is up: #319), raised
    // to the sRGB look of a fade as the marker's (a fade's share of the game's 229)
    let share = skills::crosshair_alpha(&player, 1.0, marker.fill) * menu.hud_share();
    reticle.alpha = ALPHA * share.clamp(0.0, 1.0).powf(FADE_SRGB);
    let Ok((tr, Projection::Perspective(pp))) = camera.single() else { return };
    if player.dead || player.loaded.is_none() {
        reticle.tint = Tint::Blue;
        reticle.lock = None;
        reticle.turret = None;
        reticle.aim = None;
        reticle.kept = None;
        return;
    }
    let view = View::of(tr, pp);
    let centre = crosshair_centre(&player);
    let held = player.loaded.as_ref().and_then(|l| l.weapons.get(player.weapon)).filter(|_| player.holding);
    let options = game.0.reticule;
    // the lock's reach and muzzle: the gun in hand's, or the second hand's when it reaches less
    // (Tex's berserk, 0xbf82a-0xbf8aa); the box stays the gun in hand's (`LockGun`), its scale
    // through the skill's +0x100 (FUN_000c5d20: Flint's targeting's 1.0)
    let second = player.second.and_then(|s| player.loaded.as_ref()?.weapons.get(s.weapon))
        .and_then(|w| muzzle(&player, w, w.second_hand).map(|m| (options.lock_share * reach(&player, &w.def), m)));
    let gun = held.and_then(|w| muzzle(&player, w, w.in_hand).map(|m| {
        let own = options.lock_share * reach(&player, &w.def);
        let (r, at) = second.filter(|&(r, _)| r < own).unwrap_or((own, m));
        LockGun { lock_box: skills::lock_box(&player, w.def.lock_box), reach: r, muzzle: at }
    }));
    // (BF_RETICLE_LOG: the notes on each hostile, made only for the log)
    let log = std::env::var("BF_RETICLE_LOG").ok();
    let mut notes = log.as_ref().map(|_| vec![]);
    // FUN_000bf5a0: the OrgSen on (vision mode 1) and the gun in hand's bullet passing through
    let orgsen = vision::mode(&player) == 1;
    let see_through = orgsen && held.is_some_and(|w| w.def.shots.pass_through);
    // the living turrets as lock targets (#475), read each frame
    let turret_targets = turrets.targets(&turret_list);
    let selected = select(&player, &squad, &turret_targets, &view, centre, gun, see_through, &options, reticle.kept, notes.as_mut());
    let chosen = selected.map(|s| s.0);
    // the centre ray (0xc5720), cut at the gun's range in her hands (FUN_002324c0) or 256 m with
    // none
    let range = held.map_or(NO_GUN_RANGE, |w| skills::weapon_range(&player, &w.def));
    let ray = view.through(centre).normalize();
    // (aboard a hummer, with its view the picture, the ray passes the hummer: the demo's own rule, no footage of an order from one. Only
    // while the controlled character is the body parked in it: a hand-over's first frames and a ride's blend in have the body's, or
    // another's, camera; in a passenger's seat too, #561; the player aiming from a passenger's seat with its own view passes the
    // hummer it rides whatever the ride's view does, #679: play_vehicle_gunners.rs `ride_past`)
    let gunner = super::vehicle_gunners::gunner(&player).then(|| super::vehicle_gunners::ride_past(&player));
    let own = match &gunner {
        Some(objects) => &objects[..],
        None if super::vehicle_riders::aboard(&player) => super::vehicle_camera::ridden_objects(&ride),
        None => &[],
    };
    let under = under_ray(view.at, ray, range, &squad, own);
    // its point's depth (+0xb8: what it meets, else the full range's end)
    reticle.point = view.at + ray * under.map_or(range, |(t, _)| t);
    reticle.eye = view.at;
    reticle.depth = view.depth(reticle.point);
    reticle.view = Some(view);
    let level = map.0.as_ref();
    let mut state = Tint::Blue;
    let mut direct = None;
    if chosen.is_none() {
        // a hostile under the centre (FUN_000bf550) is locked with no gun, in the scope (char+0x7a8)
        // or when the lock's reach is past the gun's range (FUN_00232590 > FUN_002324c0)
        let takes = || held.is_none_or(|w| player.scope > 0.5 || options.lock_share * reach(&player, &w.def) > skills::weapon_range(&player, &w.def));
        match under {
            Some((_, Under::Body(i))) => {
                let u = &squad.0[i];
                if damage::hostile(player.team, u.team) {
                    // (FUN_000bf550 holds: visible enough, it asks FUN_000bf6d0)
                    let seen = skills::visibility(u) >= LOCK_VISIBILITY;
                    if seen && takes() {
                        direct = Some(Target::Character(u.who()));
                    }
                } else {
                    // FUN_0004b960: the same team, not one hostile to itself; then 0xc59d7
                    if u.team == player.team && !damage::hostile(u.team, u.team) {
                        state = Tint::Green;
                    }
                    if YELLOW_CONTACTS.contains(&u.radar_contact) {
                        state = Tint::Yellow;
                    }
                }
            }
            Some((_, Under::Object(Some(i)))) => {
                // a living turret on a team hostile to the player's (FUN_000bf550 through
                // FUN_000bf6d0's class-0x1d branch: no visibility test), #475; as a hostile
                // character, blue when it isn't locked, whatever its radar-contact
                if turret_targets.iter().find(|t| t.object == i).is_some_and(|t| hostile_turret(player.team, t.team)) {
                    if takes() {
                        direct = Some(Target::Turret(i));
                    }
                } else if level.and_then(|l| l.objects.get(i)).is_some_and(|o| YELLOW_CONTACTS.contains(&o.radar_contact)) {
                    state = Tint::Yellow;
                }
            }
            _ => {}
        }
    }
    reticle.kept = chosen;
    let lock = chosen.or(direct);
    reticle.lock = match lock {
        Some(Target::Character(who)) => Some(who),
        _ => None,
    };
    reticle.turret = match lock {
        Some(Target::Turret(i)) => Some(i),
        _ => None,
    };
    reticle.tint = if lock.is_some() { Tint::Red } else { state };
    // the aim point the guns take with a lock (0xc5b90): the centre ray's point when it meets the
    // locked body or turret (0xc59fe; a lock under the centre always), else the selection's
    let on_lock = match under {
        Some((t, Under::Body(i))) if lock == Some(Target::Character(squad.0[i].who())) => Some(view.at + ray * t),
        Some((t, Under::Object(Some(i)))) if lock == Some(Target::Turret(i)) => Some(view.at + ray * t),
        _ => None,
    };
    // (0xc5720 in vision mode 1 with a target: the selection's point, no world ray)
    reticle.aim = if orgsen { selected.map(|s| s.1).or(on_lock) } else { on_lock.or(selected.map(|s| s.1)) };
    // BF_RETICLE_LOG: on a change of the tint, the lock or what the centre ray is on (2: every
    // frame)
    let (Some(log), Some(notes)) = (log, notes) else { return };
    let on = match under {
        Some((_, Under::Body(i))) => format!("{:?}", squad.0[i].who()),
        Some((_, Under::Object(o))) => format!("{o:?}"),
        None => String::new(),
    };
    let key = format!("{:?} {:?} {on}", reticle.tint, lock);
    if log != "2" && key == reticle.logged {
        return;
    }
    reticle.logged = key;
    let how = if direct.is_some() { " (under the centre)" } else { "" };
    let locked = match lock {
        Some(Target::Character(who)) => squad.0.iter().find(|u| u.who() == who).map_or("none".to_string(), |u| format!("{}{how}", name(u))),
        Some(Target::Turret(i)) => level.and_then(|l| l.objects.get(i)).map_or(format!("turret {i}{how}"), |o| {
            format!("turret {i} h_{:08x} (type h_{:08x}){how}", o.name, o.kind)
        }),
        None => "none".to_string(),
    };
    let what = match under {
        Some((t, Under::Body(i))) => {
            let u = &squad.0[i];
            format!("{} at {t:.1} m, team {}, radar-contact {}", name(u), u.team, u.radar_contact)
        }
        Some((t, Under::Object(Some(i)))) => level.and_then(|l| l.objects.get(i)).map_or(format!("object {i}"), |o| {
            format!("object h_{:08x} (type h_{:08x}) at {t:.1} m, radar-contact {}", o.name, o.kind, o.radar_contact)
        }),
        Some((t, Under::Object(None))) => format!("the world at {t:.1} m"),
        None => format!("nothing within {range:.0} m"),
    };
    println!("t {:.2}: reticle {:?}: lock {locked}; centre on {what}; {}; camera at {:.2}, its ray heading {:.1} pitch {:.1} degrees",
             player.sim_time, reticle.tint, if notes.is_empty() { "no hostile".into() } else { notes.join("; ") }, view.at,
             (-ray.x).atan2(-ray.z).to_degrees(), ray.y.asin().to_degrees());
}

/// BF_TEST_SWEEP=<deg>|<from>,<to>,<deg/s>[;...]: turns the camera, so the crosshair sweeps across
/// what's in front: an entry of one number turns it that far (degrees, + to the left), one of
/// three turns it at that rate between those times (s, the controlled character's clock). With
/// BF_TEST_GOTO, from the heading from its start to its goal (down -z when they're the same), so
/// the camera doesn't follow the character's drift from the start (the autopilot aims it from
/// where the character is: with the goal 0.5 m away, a kneel's few centimetres turned it 2.6
/// degrees); else from the camera's heading as the run started.
fn sweep(mut player: ResMut<Player>, mut applied: Local<f32>) {
    let Ok(v) = std::env::var("BF_TEST_SWEEP") else { return };
    let t = player.sim_time;
    let turn = v.split(';').map(|e| {
        let n: Vec<f32> = e.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        match n.as_slice() {
            [deg] => *deg,
            [from, to, rate] => rate * (t.min(*to) - from).max(0.0),
            _ => 0.0,
        }
    }).sum::<f32>().to_radians();
    match test_goto() {
        Some(g) => {
            // (with the turn a scope's re-aim has given the aim: play_camera.rs `Rig::hook_turn`)
            let base = if g[0] == g[2] && g[1] == g[3] { 0.0 } else { (-(g[2] - g[0])).atan2(-(g[3] - g[1])) };
            player.cam_yaw = wrap_angle(base + turn + player.rig.hook_turn.x);
        }
        None => player.cam_yaw = wrap_angle(player.cam_yaw + turn - *applied),
    }
    *applied = turn;
}

/// BF_TEST_RADAR=<object>,<value>[;...]: as the map starts, the level's objects of that name
/// (h_xxxxxxxx) take that radar-contact (to see the yellow on a map whose level gives none, e.g.
/// sdm_e34's missile rack h_128f3de2). A contact from here leaves the object's blocker passed: which
/// blockers count as their object to the crosshair is set as the map loads, from the level's own
/// contacts and radar-triggers (`Arena::colour_blockers`, #700), so an object the level never colours
/// is yellow on its own collision only. With BF_RETICLE_LOG, the map's objects that turn the crosshair
/// yellow are listed.
fn test_radar(mut map: ResMut<MapLevel>) {
    let Some(level) = map.0.as_mut() else { return };
    if let Ok(v) = std::env::var("BF_TEST_RADAR") {
        for e in v.split(';') {
            let mut it = e.split(',').map(|x| x.trim());
            let name = it.next().and_then(|n| u32::from_str_radix(n.trim_start_matches("h_").trim_start_matches("0x"), 16).ok());
            let value = it.next().and_then(|x| x.parse::<u8>().ok());
            let (Some(name), Some(value)) = (name, value) else {
                warn!("BF_TEST_RADAR: {e} isn't <object>,<value>");
                continue;
            };
            let mut n = 0;
            for o in level.objects.iter_mut().filter(|o| o.name == name) {
                o.radar_contact = value;
                n += 1;
            }
            println!("BF_TEST_RADAR: h_{name:08x} radar-contact {value} ({n} objects)");
        }
    }
    if std::env::var("BF_RETICLE_LOG").is_ok() {
        for o in level.objects.iter().filter(|o| YELLOW_CONTACTS.contains(&o.radar_contact)) {
            println!("radar-contact {}: h_{:08x} (type h_{:08x}) at {:.2}", o.radar_contact, o.name, o.kind, o.transform.w_axis.truncate());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_000bfeb0: with the OrgSen on and a pass-through gun, a character is seen through the
    /// world when its squared distance from the controlled one is under 5625 (75 m, not 75.0
    /// itself); without either condition the sight ray decides.
    #[test]
    fn the_orgsen_sees_through_within_75_m() {
        assert!(sees_through(true, 10.0));
        assert!(sees_through(true, 74.9));
        assert!(!sees_through(true, 75.0));
        assert!(!sees_through(true, 120.0));
        assert!(!sees_through(false, 10.0));
    }
}
