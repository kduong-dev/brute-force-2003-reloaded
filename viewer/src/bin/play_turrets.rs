//! Turrets 1 (#475): the levels' turret objects, from the game's data and code
//! (todo/233-campaign-turrets/leads2.md and rest_pose.md; the code map's
//! weapons-and-projectiles.md rows from `0x394548` on) and checked against #233's take01-m14 (an
//! m14_a turret by Tex) and take03 (e05's turret seen from its platform, already destroyed: the
//! reference for its wreck, not the live turret). docs/play/turrets.md has the checks.
//!
//! A level places them as `turret-object`s of the four turret types (object-type 29,
//! `bf/turret.rs`): e05 1, e16 1, m03_b 2, m08_b 4, m09_x 3, m09_b 5, m09_c 2, m14_a 13, m14_b 4,
//! m14_c 11, m14_d 3. What one is here:
//!  - **Its model** (level_scene.rs `spawn_level`): the type's mesh-name, a compound whose parts
//!    hang through their joints from the base: the turning top on a yaw hinge, the gun on a pitch
//!    hinge on the top, and the gun's barrels fixed to the gun (the human turret h_ee8ee849's
//!    h_087442f6, the Shrike turret h_0d80116a's h_137d134c). They're placed through the whole
//!    chain (`WeaponModel::load`, FUN_00234f90 per joint, as it places every compound since
//!    #483), their collision too (arena.rs). One level deep, as every other compound was placed,
//!    the barrels hung 1 m below the gun (0.86 m below and 0.26 m behind on the Shrike turret),
//!    inside the base; chained, their tips
//!    are where the gun's two muzzle hardpoints are (h_f9eed613, h_e2e787a9: (+-0.41, 0.97, 1.85)
//!    in the human turret's frame, (+-0.36, 0.97, 2.19) in the Shrike's), either side of the gun.
//!    The game's wreck h_fe4ae5f9, one mesh made from the assembled turret, has the pieces its
//!    blast didn't move (the base, the stalk, the barrels' axle) where the chain puts them, and
//!    #145's take01, from the live turret's own camera, has its dome's top where the rest pose
//!    puts it (todo/233-campaign-turrets/rest_pose.md §5).
//!  - **Its two hinges** (`TurretHinges`): the type's `rotation-object-name` and
//!    `elevation-object-name` parts (h_e9f6788d, h_1975f964), both at 0 (the constructor
//!    FUN_00229720 zeroes the wanted angles, FUN_00235c00 a new joint's value); `pose_turrets` puts
//!    the drawn parts where the hinges say. `slew_turrets` turns them toward the wanted angles
//!    (`TurretAim`) at the type's rates (#477): the player's from play_turret_gun.rs, and with the
//!    turret's own AI on its AI's (#480, play_turret_ai.rs: its target's, else 0 and 0). The
//!    collision stays at rest.
//!  - **Its weapon's state** (`TurretWeapon`): the muzzle its next shot leaves from and its
//!    accuracy, which a session of the player's takes over and gives back (#477).
//!  - **Its team** (`Turret::team`, turret+0x1c0): the placement's `item-alignment` (0x14a0a0),
//!    else the type's `alignment-type` (the create 0x229610). All 49 placements give 1: every
//!    turret starts on the enemies' side.
//!  - **A damage target** (play_scenery.rs): a breakable object like the scenery's (character.rs
//!    `breaks_as_object`): hit points 50 (the human turret), 9999 (m03_b's), 140 (m09's), 130
//!    (m14's), the type's damage factors (BALLISTIC 0.5, BLADED 0.25, SONIC 5 or 4, EXPLOSION 10,
//!    BIOREACTIVE and GAS 0), hit by shots, bolts, missiles, blasts and damage areas through the
//!    scenery's paths.
//!  - **Its death** (the turret's handler 0x22a450 on CBT_DEAD): DESTROYED to its listeners
//!    (FUN_00157260; play_triggers.rs sends it, and the level's property triggers then take its
//!    console's reticule-action away), alive no more (+0x37c bit 0), the kill reward
//!    (FUN_00157070: `pay_rewards`), and its break: the frame after, its three debris entries
//!    together and the turret gone (play_scenery.rs `Breakable::at_once`).
//!  - **A lock for the crosshair** (play_reticle.rs): while alive, its aim capsule (0x15a280:
//!    `Turrets::targets`) is a candidate of the target selection, and the centre ray's hostile
//!    test takes it, when its team is one the player's is hostile to (FUN_000bf6d0's class-0x1d
//!    branch): all 49 can turn the crosshair red.
//!  - **No radar blip**: its radar-contact is 1 (the characters' value), but the radar asks a
//!    contact of type 1 for its sensor (vtable +0xec), and a turret's is the stub 0x2bf0a0; the
//!    demo's radar draws placed objects only for 2, 3 and 7 (play_radar.rs), so it shows none.
//!
//! The systems run in a schedule of their own, `TurretUpdate`, after play_special_use.rs
//! `SpecialUpdate`, and none in `OnEnter`: added to `Update` or to `SpecialUpdate` they reordered
//! those schedules' other systems (bevy orders a schedule from its whole graph), and the maps
//! without turrets no longer captured as main did (the tutorial's first frame without its three
//! placed grenades; testtools/captures.md). The crosshair reads the targets itself
//! (`Turrets::targets`, from its own update).
//!
//! The take-over (#476) is play_turret_control.rs's, in the same schedule after these: it reads
//! muzzle 0's aim (`Turrets::aim`) for the turret's view and gives the turret its team back. The
//! player's aim and fire (#477) are play_turret_gun.rs's, between the take-over and the slew:
//! `find_turrets`, `pay_rewards`, `control`, `gunner`, then the HUD's `update` (#478,
//! play_turret_hud.rs: after the gunner, which writes the stick targets it reads, and before the
//! slew), the reprogram's `banner` (#479, play_turret_reprogram.rs: after the HUD's update, which
//! makes the nodes it hangs under), the turret's own AI's first half (#480, play_turret_ai.rs
//! `drive`: its weapon, its target and wanted angles, the fire request), `slew_turrets`, its second
//! half (`aim_fire`: the aim point and the fire flag), `pose_turrets`, `place_view`.
//!
//! Y's reprogram and self-destruct (#479, play_turret_reprogram.rs) go through the session in
//! play_turret_control.rs; a self-destruct's death pays through `die`, which `pay_rewards` shares.
//!
//! Test hook: BF_TURRET_LOG=1 lists the map's turrets as they're found (type, team, hit points,
//! the hinges' parts and limits, the parts' places at rest, the aim sphere, the muzzles, the
//! weapon's rates, bullet, damage, accuracy and effects, the wanted pitch's range) and logs each death
//! (BF_CASH_LOG shows its reward); the AI's own are play_turret_ai.rs's (BF_TURRET_AI=0, BF_TURRET_LOG=3).
//! BF_TEST_HIT (play_scenery.rs) hits the nearest breakable, a
//! turret among them (BF_TEST_HIT_NEAR=<x>,<z> at the turret).

use std::collections::HashSet;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bf_viewer::bf::turret::{TurretType, H_TURRET_OBJECT};
use bf_viewer::level_scene::{ModelPart, Placed};

use super::*;

/// The share of a turret's model sphere its aim capsule is round its centre: 0x15a280 (the
/// turret's vtable +0x134) with no h_10f81d34 hardpoint on the model (none of the four has one)
/// takes the model's sphere (0x158ca0) and x 0.75 its radius (0x3a510c; 0x3a4f74's 0.5 with the
/// hardpoint).
const AIM_RADIUS: f32 = 0.75;

/// A placed turret, on its model's root entity (the `Placed` one, `find_turrets`).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Turret {
    /// its place in `Level::objects` (what the centre ray's `Arena::ray_object` gives)
    pub object: usize,
    /// its breakable number (`Arena::breakable`, play_scenery.rs's list index)
    pub breakable: Option<usize>,
    /// its type (`TurretType::name`)
    pub kind: u32,
    /// its model (the type's mesh-name archetype)
    pub model: u32,
    /// its object's own name (what the level's triggers call it)
    pub name: u32,
    /// its team (turret+0x1c0, the ALIGN_ numbers; -1 none)
    pub team: i64,
    /// alive (+0x37c bit 0 and the object's +0x70 bit 0 clear): cleared at its death
    /// (`pay_rewards`, 0x22a450)
    pub alive: bool,
}

/// A turret's two hinges (radians): the yaw part's angle about its joint's axis (y) and the pitch
/// part's (x), FUN_00234f00's values, which its slew FUN_00229fe0 sets (FUN_00234dc0 keeping each
/// inside its joint's limits). 0 at rest (`Turret`'s notes); #477 and #480 turn them, and
/// `pose_turrets` places the parts.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct TurretHinges {
    /// the yaw part's angle about its joint's axis (the type's `rotation-object-name`)
    pub yaw: f32,
    /// the pitch part's angle about its joint's axis (`elevation-object-name`)
    pub pitch: f32,
}

/// What posing a turret's model needs: the model with its parts' joints and spheres (the meshes
/// dropped: spawn_level drew them), the names of the parts its type's hinges turn, the hinges'
/// limits, and its muzzles.
struct Rig {
    /// the model's parts, their joints and spheres (`WeaponModel::load`, no meshes)
    model: WeaponModel,
    /// the yaw hinge's part (`TurretType::yaw_part`)
    yaw: u32,
    /// the pitch hinge's part (`TurretType::pitch_part`)
    pitch: u32,
    /// the range FUN_00234dc0 holds each hinge to (yaw, pitch: its joint's `PartJoint::limits`; the
    /// whole float range without a joint). The human turret's pitch -0.34558..+0.40718 (19.8
    /// degrees up, 23.33 down: up is negative), its yaw +-6.283, which the wrap never reaches
    limits: [(f32, f32); 2],
    /// the range the gunner's wanted pitch is held to (turret+0x3a4 min, +0x3a0 max): the create
    /// 0x229610 takes the pitch part's joint's limits, -pi..+pi without one (FUN_0022a530)
    pitch_range: (f32, f32),
    /// the muzzles, by the type's weapon's muzzle list (`WeaponDef::muzzles`: h_f9eed613 hp_fire1 and
    /// h_e2e787a9 hp_fire2 on all four types), each the part it's on (its index in `model.parts`, by
    /// `weapon::hardpoint_part`; None: the model's own frame) and the hardpoint in that part's
    /// frame; one the model lacks is left out. Empty when the type has no weapon
    muzzles: Vec<(Option<usize>, Hardpoint)>,
}

impl Rig {
    /// The rig of turret type `ty` on its model `arch`.
    fn load(game: &Game, arch: u32, ty: &TurretType) -> Option<Rig> {
        let mut model = WeaponModel::load(game, arch).ok()?;
        for p in &mut model.parts {
            p.geosets = vec![];
        }
        let muzzles = game.weapons.get(&ty.name).map_or(vec![], |d| d.muzzles.iter().filter(|&&m| m != 0).filter_map(|&m| {
            let hp = *model.hardpoints.get(&m)?;
            let part = weapon::hardpoint_part(game, arch, m).and_then(|p| model.parts.iter().position(|q| q.name == p));
            Some((part, hp))
        }).collect());
        let joint = |name: u32| model.parts.iter().find(|p| p.name == name).and_then(|p| p.joint).map(|j| j.limits);
        let whole = (f32::MIN, f32::MAX);
        let limits = [joint(ty.yaw_part).unwrap_or(whole), joint(ty.pitch_part).unwrap_or(whole)];
        let pitch_range = joint(ty.pitch_part).unwrap_or((-std::f32::consts::PI, std::f32::consts::PI));
        Some(Rig { model, yaw: ty.yaw_part, pitch: ty.pitch_part, limits, pitch_range, muzzles })
    }

    /// Each part's place in the model's frame with the hinges at `h` (`WeaponModel::chain_pose`;
    /// every other joint at 0).
    fn pose(&self, h: TurretHinges) -> Vec<(Vec3, Quat)> {
        self.model.chain_pose(|n| if n == self.yaw { h.yaw } else if n == self.pitch { h.pitch } else { 0.0 })
    }
}

/// A turret's wanted angles and who sets them (turret+0x394 the wanted yaw, +0x39c the wanted
/// pitch, +0x37c bit 1 its own AI), which its slew follows (`slew_turrets`, FUN_00229fe0). The
/// constructor FUN_00229720 starts both at 0 with the AI on; the take-over (0x22acf0) turns the AI
/// off and reads the wanted angles from the hinges, so the turret starts where it points; the
/// gunner update (FUN_0022a7c0, play_turret_gun.rs) moves them; leaving the turret turns the AI
/// back on (0x22acf0).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(super) struct TurretAim {
    /// the wanted yaw (+0x394, radians, wrapped to +-pi; FUN_0022a5c0)
    pub yaw: f32,
    /// the wanted pitch (+0x39c, radians, held to the pitch's range; FUN_0022a530): up is negative
    pub pitch: f32,
    /// its own AI (+0x37c bit 1): the slew's dead zone is 1 degree with it, 0.1 with a player
    pub ai: bool,
}

impl Default for TurretAim {
    /// FUN_00229720's: both wanted angles 0, the AI on.
    fn default() -> Self {
        TurretAim { yaw: 0.0, pitch: 0.0, ai: true }
    }
}

/// The accuracy a new weapon object starts with (FUN_0022d330: +0x1dc and its cap +0x1e0 both
/// 0x42a00000 = 80.0). A turret has no holder to set its cap (FUN_00222ac0 is called from the
/// character code only, 0x12422a-0x12428b), so it keeps 80 until a player takes it.
pub(super) const ACCURACY_START: f32 = 80.0;

/// What a turret's weapon object keeps between a player's sessions on it: its muzzle index (+0x1fc)
/// and its accuracy (+0x1dc) with the cap it's held to (+0x1e0). Read and written by the take-over
/// and the end (play_turret_control.rs); the session's own fire loop runs it meanwhile
/// (play_turret_gun.rs).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct TurretWeapon {
    /// the muzzle the next shot leaves from (+0x1fc, an index into the weapon's muzzle list):
    /// FUN_0022d330 starts it at 0 (0x22d501) and only FUN_0022f5e0 moves it, one on per shot. So
    /// a turret that has never fired shoots from hp_fire1 (the gun's right) first. #233's takes had
    /// 1: their memory snapshots read `muz 1 cd -0.002 acc 80` on the turret before anyone took it,
    /// where the constructor zeroes the cooldown too (0x22d407) and only a shot sets one that
    /// FUN_0022ec90 can count below 0. That its own AI had fired once before them is an inference
    /// from that pair; no take shows the shot
    pub muzzle: usize,
    /// the accuracy (+0x1dc) at `at`
    pub accuracy: f32,
    /// the cap it's held to while no player runs the turret (+0x1e0): ACCURACY_START until the first
    /// take-over, then the accuracy record's max (data+8: 90), which leaving puts back (0x22acf0)
    pub cap: f32,
    /// the sim time `accuracy` and `cooldown` were taken at
    pub at: f32,
    /// the cooldown (+0x218) at `at`: 0 for a weapon that has never fired (FUN_0022d330, 0x22d407);
    /// a shot of the turret's own AI (play_turret_ai.rs, #480) sets it, and a player who takes the
    /// turret over finds it running, as the weapon object is the same one
    pub cooldown: f32,
}

impl TurretWeapon {
    /// A new turret's (FUN_0022d330), made at sim time `now`.
    pub(super) fn new(now: f32) -> Self {
        TurretWeapon { muzzle: 0, accuracy: ACCURACY_START, cap: ACCURACY_START, at: now, cooldown: 0.0 }
    }

    /// The accuracy at sim time `now`: regained at `recovery` a second toward the cap since `at`
    /// (FUN_00222b30 every frame of the weapon's update while its cooldown is out). The turret's own
    /// AI runs the weapon's loop each frame and keeps this record as it goes (play_turret_ai.rs
    /// `drive`: `at` is the frame before the take-over's), so the regain here is that frame's alone.
    pub fn accuracy_at(&self, now: f32, recovery: f32) -> f32 {
        (self.accuracy + recovery * (now - self.at).max(0.0)).min(self.cap.max(self.accuracy))
    }
}

/// A living turret as a lock target this frame (`Turrets::targets`): its object, team and aim
/// capsule, a point (0x15a280: the model's bounding sphere's centre in the world, FUN_00236670
/// over its posed parts, `WeaponModel::sphere`) with a radius (AIM_RADIUS of the sphere's).
#[derive(Clone, Copy, Debug)]
pub(super) struct TurretTarget {
    /// its place in `Level::objects` (`Turret::object`)
    pub object: usize,
    /// its team (`Turret::team`)
    pub team: i64,
    /// the aim capsule's point: the model's sphere's centre in the world
    pub centre: Vec3,
    /// the aim capsule's radius: AIM_RADIUS of the sphere's, in the world's scale
    pub radius: f32,
}

/// What the lock targets are read from (`Turrets::targets`): each turret, its hinges and its
/// model root's place.
pub(super) type TurretQuery<'w, 's> = Query<'w, 's, (&'static Turret, &'static TurretHinges, &'static Transform)>;

/// The turrets' rigs, and the placed models already looked at, for the map they were made on.
#[derive(Resource, Default)]
pub(super) struct Turrets {
    /// the map (`CurrentMap`): another one starts afresh, its types and models its own
    map: String,
    /// the rigs by turret type and model
    rigs: HashMap<(u32, u32), Rig>,
    /// the turret models `find_turrets` has looked at, a turret or not (so one it can't make a
    /// turret of is said once)
    seen: HashSet<Entity>,
    /// how many turrets the map editor has placed on this map (#538, play_placed_turrets.rs): each
    /// is numbered by it, its name and object number made from the number
    pub(super) placed: usize,
    /// how many turret stands the editor has placed on this map (#614, play_placed_turrets.rs): the
    /// object numbers the turrets and stands take are counted past the level's together, so no two
    /// placed objects share one (the turrets' names, `placed:<n>`, count the turrets alone)
    pub(super) stands: usize,
    /// the object numbers of the stands put down under a turret (#614: the turret's root entity, the
    /// stand's object number), which the turret's usable reads (`late_turrets`) so its use line passes
    /// the stand's collision too
    pub(super) stand_objects: HashMap<Entity, u32>,
}

impl Turrets {
    /// A new map: the map's own rigs and models, none seen, no turret placed. `Turrets::map`
    /// is `map` ("flat", a level's name; `CurrentMap`).
    pub(super) fn reset_for(&mut self, map: &str) {
        *self = Turrets { map: map.to_string(), ..default() };
    }

    /// Whether this is the map `map` (`CurrentMap`) the rigs were made on.
    pub(super) fn is_map(&self, map: &str) -> bool {
        self.map == map
    }

    /// The rig of turret type `kind` (`ty`) on model `arch`, made if it isn't (`Rig::load`): whether
    /// the turret has one. A level's turrets (`find_turrets`) and the editor's placed ones
    /// (play_placed_turrets.rs) have theirs made here.
    pub(super) fn ensure_rig(&mut self, game: &Game, kind: u32, arch: u32, ty: &TurretType) -> bool {
        if !self.rigs.contains_key(&(kind, arch)) {
            if let Some(rig) = Rig::load(game, arch, ty) {
                self.rigs.insert((kind, arch), rig);
            }
        }
        self.rigs.contains_key(&(kind, arch))
    }

    /// The living turrets as lock targets (`TurretTarget`), in level object order, as the
    /// crosshair's update asks for them each frame (play_reticle.rs): one dead (its hit points out,
    /// `Arena::is_dead`) or taken out of the world (a destroyer-trigger's `Arena::is_gone`) is
    /// none.
    pub(super) fn targets(&self, list: &TurretQuery) -> Vec<TurretTarget> {
        let arena = world::arena();
        let mut targets = vec![];
        for (t, hinges, tr) in list {
            let out = t.breakable.zip(arena.as_ref()).is_some_and(|(b, a)| a.is_dead(b) || a.is_gone(b));
            if !t.alive || out {
                continue;
            }
            let Some((centre, r)) = self.sphere(t, *hinges, tr) else { continue };
            targets.push(TurretTarget { object: t.object, team: t.team, centre, radius: r * AIM_RADIUS });
        }
        targets.sort_by_key(|t| t.object);
        targets
    }

    /// Turret `t`'s bounding sphere in the world, standing at `tr` with its hinges at `hinges`: its centre and
    /// radius (FUN_00022bc0 through the turret's vtable +0xac, 0x158ca0: the model's sphere over its posed parts,
    /// FUN_00236670, `WeaponModel::sphere`), the radius in the world's scale. The lock's aim capsule is made of it
    /// (`targets`), and the AI aims at its centre (FUN_00024f80 for a target that isn't a character, 0x253e5-0x25447,
    /// #540). None without a rig or a sphere.
    pub(super) fn sphere(&self, t: &Turret, hinges: TurretHinges, tr: &Transform) -> Option<(Vec3, f32)> {
        let rig = self.rigs.get(&(t.kind, t.model))?;
        let (c, r) = rig.model.sphere(&rig.pose(hinges))?;
        Some((tr.transform_point(c), r * tr.scale.max_element()))
    }

    /// Muzzle 0's clean aim in the world (unit), turret `t` standing at `tr` with its hinges at
    /// `hinges`: turret+0x274, which the weapon's update (FUN_0022ee30) has FUN_0022e780 take every
    /// frame from the muzzle's hardpoint's world frame, its z column negated (0x22e8a7-0x22e8fb, the
    /// matrix FUN_002338c0 and FUN_0003d6c0 make of the part's node and the hardpoint), before the
    /// accuracy's spread turns the copy at +0x25c (FUN_0022e4c0, ESI at 0x22e542): the hardpoint's
    /// -z, as a hand gun's (play.rs `build_weapon`). Through the chain: the pitch hinge turns it,
    /// the yaw hinge with it. The turret's view is built on it (0x22a610, play_turret_control.rs).
    /// A weapon given an aim point (+0x224 bit 0, FUN_0022dc60) has +0x274 itself turned to that
    /// point first (FUN_0022e5b0 from FUN_0022e4c0): the turret's update gives one only to its own
    /// AI with a target (0x22a1f0; #480), and clears it with a player (0x22a2e8): a player's shots
    /// leave along the barrels. None without a rig or a muzzle.
    pub(super) fn aim(&self, t: &Turret, hinges: TurretHinges, tr: &Transform) -> Option<Vec3> {
        self.muzzle(t, hinges, tr, 0).map(|m| m.1)
    }

    /// Muzzle `k`'s place and clean aim in the world, turret `t` standing at `tr` with its hinges at
    /// `hinges` (FUN_0022e780's per muzzle, as `aim` takes muzzle 0's), and the part it's on (its
    /// name, for the muzzle effect that rides it). None without a rig or a muzzle `k`.
    pub(super) fn muzzle(&self, t: &Turret, hinges: TurretHinges, tr: &Transform, k: usize) -> Option<(Vec3, Vec3, Option<u32>)> {
        let rig = self.rigs.get(&(t.kind, t.model))?;
        let &(part, hp) = rig.muzzles.get(k)?;
        let (at, turn) = match part {
            Some(i) => *rig.pose(hinges).get(i)?,
            None => (Vec3::ZERO, Quat::IDENTITY),
        };
        let dir = (tr.rotation * turn * hp.rot * Vec3::NEG_Z).try_normalize()?;
        Some((tr.transform_point(at + turn * hp.point), dir, part.map(|i| rig.model.parts[i].name)))
    }

    /// Muzzle `k`'s hardpoint in the frame of the part it's on (`muzzle`'s part): where its effect
    /// is attached (FUN_00232060, the effect object at the hardpoint).
    pub(super) fn muzzle_mount(&self, t: &Turret, k: usize) -> Option<Hardpoint> {
        self.rigs.get(&(t.kind, t.model)).and_then(|r| r.muzzles.get(k)).map(|m| m.1)
    }

    /// The range turret `t`'s gunner holds its wanted pitch to (`Rig::pitch_range`, FUN_0022a530).
    pub(super) fn pitch_range(&self, t: &Turret) -> Option<(f32, f32)> {
        self.rigs.get(&(t.kind, t.model)).map(|r| r.pitch_range)
    }
}

/// The schedule the turrets' systems run in: right after play_special_use.rs `SpecialUpdate` and
/// before `PostUpdate` (bevy's `MainScheduleOrder`), so after the characters' and the scenery's
/// step. Bevy sorts a schedule from its whole graph, and new systems change the order it walks it
/// in (`BF_SCHEDULE_DUMP`, play_determinism.rs): in `Update` they reordered its other systems and
/// the maps without turrets no longer captured as main did (the tutorial's three placed grenades
/// a frame late; testtools/captures.md); in `SpecialUpdate`, unordered or chained after the Power
/// Blade's `blade_look`, they moved its `load_blade` and its sync point from before
/// `special_use::send` and `ring_hud` to after them. In a schedule of their own every other
/// schedule's order is main's to the system.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TurretUpdate;

/// The turrets' schedule (`TurretUpdate`) and its systems, chained: the new turrets found, the dead
/// paid, the hinges slewed, then posed (a sync point after the find, so a turret is posed in the
/// frame it's found). play_turret_control.rs's take-over and play_turret_gun.rs's gunner run
/// between the pay and the slew (the gunner update before the turret's own, as #233's take28 has
/// the shot a frame after the trigger), play_turret_hud.rs's `update` after the gunner (it reads
/// the sticks' targets the gunner wrote, as the game's HUD update follows the gunner's: 0x22acbd
/// then 0x22acd7) and before the slew, and the view after the pose.
pub fn plugin(app: &mut App) {
    app.init_schedule(TurretUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(special_use::SpecialUpdate, TurretUpdate);
    app.init_resource::<Turrets>()
        .add_systems(TurretUpdate, (find_turrets, pay_rewards, slew_turrets, pose_turrets).chain().run_if(in_state(AppState::Playing)));
}

/// The map's turrets as their models are spawned (a map's start, a restart): each `turret-object`
/// placement's model root gets its `Turret` (its team, its breakable number) and its hinges at
/// rest, and each turret type's model its rig. They're found at the end of the map's first frame,
/// so the crosshair can take one from the second.
pub(super) fn find_turrets(mut commands: Commands, mut turrets: ResMut<Turrets>, game: Res<GameData>, map: Res<MapLevel>, current: Option<Res<CurrentMap>>,
                           placed: Query<(Entity, &Placed, &Transform), Without<Turret>>, player: Res<Player>) {
    let Some(level) = map.0.as_ref() else { return };
    let now = player.sim_time;
    if let Some(m) = current.as_ref().filter(|m| !turrets.is_map(&m.0)) {
        turrets.reset_for(&m.0);
    }
    // the new turret models, by their level objects: the placement of that type and name where
    // the model stands
    let mut found = vec![];
    for (e, p, tr) in placed.iter().filter(|(_, p, _)| p.tag == H_TURRET_OBJECT) {
        if !turrets.seen.insert(e) {
            continue;
        }
        let object = level.objects.iter().position(|o| {
            o.tag == p.tag && o.kind == p.kind && o.name == p.name && o.transform.w_axis.truncate().distance(tr.translation) < 0.01
        });
        match object {
            Some(i) => found.push((i, e)),
            None => println!("turret h_{:08x} (type h_{:08x}) at {:.2}: no level object", p.name, p.kind, tr.translation),
        }
    }
    if found.is_empty() {
        return;
    }
    found.sort_by_key(|f| f.0);
    let log = std::env::var("BF_TURRET_LOG").is_ok();
    let arena = world::arena();
    let mut n = 0;
    for (i, e) in found {
        let o = &level.objects[i];
        let at = o.transform.w_axis.truncate();
        let (Some(ty), Some(arch)) = (game.0.turret_types.get(&o.kind), o.archetype) else {
            println!("turret h_{:08x}: type h_{:08x} isn't a turret type", o.name, o.kind);
            continue;
        };
        turrets.ensure_rig(&game.0, o.kind, arch, ty);
        // (a placement without `item-alignment` reads -1: the type's then, as the create gave it)
        let team = if o.alignment >= 0 { o.alignment } else { ty.alignment };
        let breakable = arena.as_ref().and_then(|a| a.breakable(i));
        let weapon = TurretWeapon::new(now);
        let ai = super::turret_ai::TurretAi::new(&weapon, game.0.weapons.get(&o.kind), i, now);
        commands.entity(e).insert((Turret { object: i, breakable, kind: o.kind, model: arch, name: o.name, team, alive: true }, TurretHinges::default(),
                                   TurretAim::default(), weapon, ai));
        n += 1;
        if log {
            let hp = game.0.object_types.get(&o.kind).map_or(0.0, |t| t.hitpoints);
            println!("turret h_{:08x}: type h_{:08x}, model h_{arch:08x}, at {at:.2}, team {team}, {hp} hp, breakable {breakable:?}", o.name, o.kind);
            if let Some(rig) = turrets.rigs.get(&(o.kind, arch)) {
                let pose = rig.pose(TurretHinges::default());
                for (p, (t, _)) in rig.model.parts.iter().zip(&pose) {
                    let hinge = if p.name == rig.yaw { " (yaw)" } else if p.name == rig.pitch { " (pitch)" } else { "" };
                    let limits = p.joint.filter(|_| !hinge.is_empty()).map_or(String::new(), |j| format!(", limits {:.4}..{:.4}", j.limits.0, j.limits.1));
                    println!("  part h_{:08x}{hinge} at {t:.3}{limits}", p.name);
                }
                if let Some((c, r)) = rig.model.sphere(&pose) {
                    println!("  sphere {c:.3} r {r:.3}; aim point {:.2}, radius {:.3}", o.transform.transform_point3(c), r * AIM_RADIUS);
                }
                // (its muzzles: 0 is the turret's view's aim, `Turrets::aim`)
                for (k, &(part, hp)) in rig.muzzles.iter().enumerate() {
                    let (at, turn) = part.and_then(|k| pose.get(k).copied()).unwrap_or((Vec3::ZERO, Quat::IDENTITY));
                    let name = part.map_or("the model".to_string(), |k| format!("part h_{:08x}", rig.model.parts[k].name));
                    println!("  muzzle {k} on {name}: at {:.3}, aim {:.3} in the turret's frame", at + turn * hp.point, turn * hp.rot * Vec3::NEG_Z);
                }
                if rig.muzzles.is_empty() {
                    println!("  no muzzle (its view looks along the turret's +z)");
                }
                if let Some(d) = game.0.weapons.get(&o.kind) {
                    let a = d.shots.accuracy;
                    println!("  weapon: rate {} (scoped {}, effect {}), bullet {} m/s over {} m, damage {}..{} type {}, accuracy {}..{} (scoped cap {}) -{} a shot +{} a second, \
                              muzzle effect h_{:08x}, flight h_{:08x}, hit h_{:08x}; wanted pitch {:.5}..{:.5}, auto zoom {}",
                             d.rate, d.shots.scoped_rate, d.shots.effect_rate, d.bullet_speed, d.range, d.damage_min, d.damage, d.damage_type, a[0], a[1], a[2], a[3], a[4],
                             d.shots.muzzle_effect, d.flight_effect, d.hit_effect, rig.pitch_range.0, rig.pitch_range.1, ty.auto_zoom);
                }
            }
        }
    }
    if n > 0 {
        println!("{n} turrets");
    }
}

/// The slew's dead zone with the turret's own AI on (FUN_00229fe0: 1.0 degree, x 0.017453292).
const AI_DEAD_ZONE: f32 = 1.0 * 0.017_453_292;
/// The slew's dead zone with a player on it (FUN_00229fe0: 0.1 degree with +0x37c bit 1 clear).
const PLAYER_DEAD_ZONE: f32 = 0.1 * 0.017_453_292;

/// An angle brought back into +-pi by one turn (FUN_0001fb30: a turn off above pi, a turn on below
/// -pi; one step, as the game's).
pub(super) fn wrap(a: f32) -> f32 {
    if a > std::f32::consts::PI {
        a - std::f32::consts::TAU
    } else if a < -std::f32::consts::PI {
        a + std::f32::consts::TAU
    } else {
        a
    }
}

/// One hinge's slew over `dt` (FUN_00229fe0, for the yaw and then the pitch): the error, the
/// wanted angle less the hinge's (unwrapped), past the dead zone `dead` moves the hinge by the
/// wrapped error held to +-`rate` x `dt`, the result wrapped and held to the joint's `limits`
/// (FUN_00234dc0: up to the min, then down to the max, as `WeaponModel::chain_pose` takes them).
/// Within the dead zone it stays. (Held with max then min, not `f32::clamp`, which panics on a
/// min over the max: a joint's limits and a type's rate are the data's.)
pub(super) fn slew(angle: f32, wanted: f32, rate: f32, dt: f32, dead: f32, limits: (f32, f32)) -> f32 {
    let err = wanted - angle;
    if err.abs() <= dead {
        return angle;
    }
    let cap = rate * dt;
    let step = wrap(err).max(-cap).min(cap);
    wrap(step + angle).max(limits.0).min(limits.1)
}

/// Each living turret's hinges after the frame's slew (the turret's update 0x22a1f0 runs
/// FUN_00229fe0 every frame, manned or not; a dead one runs its weapon's update only): toward its
/// wanted angles (`TurretAim`) at its type's rates, past the dead zone of whoever aims it
/// (PLAYER_DEAD_ZONE with a player, AI_DEAD_ZONE with its own AI). The wanted angles are the player's
/// (play_turret_gun.rs) or, with the turret's own AI on, its AI's (play_turret_ai.rs, #480: its
/// target's, or 0 and 0 with none, so a turret the player has left turns back to rest, #233's
/// take18: -4.3 degrees to 0 in 0.1 s, short of it by up to a degree). The hinges are written only
/// when they move.
pub(super) fn slew_turrets(turrets: Res<Turrets>, game: Res<GameData>, time: Res<Time>, mut list: Query<(&Turret, &TurretAim, &mut TurretHinges)>) {
    let dt = frame_dt(&time);
    for (t, aim, mut hinges) in &mut list {
        if !t.alive {
            continue;
        }
        let (Some(rig), Some(ty)) = (turrets.rigs.get(&(t.kind, t.model)), game.0.turret_types.get(&t.kind)) else { continue };
        let dead = if aim.ai { AI_DEAD_ZONE } else { PLAYER_DEAD_ZONE };
        let next = TurretHinges {
            yaw: slew(hinges.yaw, aim.yaw, ty.yaw_rate, dt, dead, rig.limits[0]),
            pitch: slew(hinges.pitch, aim.pitch, ty.pitch_rate, dt, dead, rig.limits[1]),
        };
        if next != *hinges {
            *hinges = next;
        }
    }
}

/// The drawn parts of each turret whose hinges have changed, put where the hinges say
/// (`Rig::pose`; spawn_level placed them at rest).
pub(super) fn pose_turrets(turrets: Res<Turrets>, moved: Query<(&Turret, &TurretHinges, &Children), Changed<TurretHinges>>,
                mut parts: Query<(&ModelPart, &mut Transform)>) {
    for (t, hinges, children) in &moved {
        let Some(rig) = turrets.rigs.get(&(t.kind, t.model)) else { continue };
        let pose = rig.pose(*hinges);
        for c in children.iter() {
            let Ok((part, mut tr)) = parts.get_mut(c) else { continue };
            let Some(&(at, turn)) = rig.model.parts.iter().position(|p| p.name == part.0).and_then(|k| pose.get(k)) else { continue };
            if tr.translation != at || tr.rotation != turn {
                tr.translation = at;
                tr.rotation = turn;
            }
        }
    }
}

/// A turret whose hit points have run out (play_scenery.rs `damage`: `Arena::is_dead`) is dead:
/// 0x22a450 clears its alive bit (+0x37c bit 0), keeps the killing hit's attacker (the handles at
/// +0xd8 and +0xe0, 0x22a4a5-0x22a4e0: play_scenery.rs `Scenery::killer`, #492) and pays its kill
/// reward with that record (FUN_00157070 at 0x22a4e9, play_flags.rs `object_award`: the player's
/// own when his character killed it). Its DESTROYED goes to the level's triggers
/// (play_triggers.rs) and its break to play_scenery.rs; this runs after both, in the frame of the
/// death.
pub(super) fn pay_rewards(mut list: Query<&mut Turret>, mut campaign: ResMut<flags::Campaign>, game: Res<GameData>, player: Res<Player>,
                          scenery: Res<super::scenery::Scenery>) {
    let Some(arena) = world::arena() else { return };
    for mut t in &mut list {
        if !t.alive || !t.breakable.is_some_and(|b| arena.is_dead(b)) {
            continue;
        }
        let killer = t.breakable.and_then(|b| scenery.killer(b));
        die(&mut t, killer, &mut campaign, &game.0, &player);
    }
}

/// A turret's death, once: it is alive no more (+0x37c bit 0 cleared), and the call that cleared it
/// is told so. A turret already dead isn't (`die` pays only the call that killed it, so the
/// shots' death and the self-destruct's can't both pay).
fn mark_dead(t: &mut Turret) -> bool {
    std::mem::replace(&mut t.alive, false)
}

/// What 0x22a450 does to a turret on CBT_DEAD (`pay_rewards` says what): it is alive no more
/// (+0x37c bit 0) and its kill reward is paid, with the attacker `killer` picking the popup's
/// colour. The turret's self-destruct (play_turret_reprogram.rs) runs it in the frame of Y, the
/// game's whole chain being one frame, where `pay_rewards` finds the shots' and blasts' deaths at
/// the end of theirs. Only the call that clears the alive bit pays (`mark_dead`): a turret the
/// self-destruct killed isn't paid again by `pay_rewards` (which skips what isn't alive), nor one a
/// shot killed by a later self-destruct.
pub(super) fn die(t: &mut Turret, killer: Option<Who>, campaign: &mut flags::Campaign, game: &Game, player: &Player) {
    if !mark_dead(t) {
        return;
    }
    if std::env::var("BF_TURRET_LOG").is_ok() {
        println!("t {:.2}: turret h_{:08x} (type h_{:08x}) destroyed by {}", player.sim_time, t.name, t.kind,
                 killer.map_or_else(|| "nobody".to_string(), |w| who_name(w, game)));
    }
    flags::object_award(campaign, game, t.kind, killer, player.who(), &format!("turret h_{:08x}", t.name), player.sim_time);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The human turret's yaw cap (45 degrees a second, `rotation-rate-degrees`) at the game's 30 Hz:
    /// #233's take18, a turret left at -4.316 degrees, is back at 0 in three frames (0.1 s), the last
    /// step the rest of the error; within AI_DEAD_ZONE of 0 it would stay.
    #[test]
    fn a_left_turret_slews_back_to_rest() {
        let (rate, dt, open) = (45f32.to_radians(), 1.0 / 30.0, (-10.0, 10.0));
        let mut a = (-4.316f32).to_radians();
        let mut steps = vec![];
        for _ in 0..4 {
            a = slew(a, 0.0, rate, dt, AI_DEAD_ZONE, open);
            steps.push(a.to_degrees());
        }
        assert!((steps[0] + 2.816).abs() < 1e-3 && (steps[1] + 1.316).abs() < 1e-3, "{steps:?}");
        assert_eq!((steps[2], steps[3]), (0.0, 0.0));
        let near = (-0.9f32).to_radians();
        assert_eq!(slew(near, 0.0, rate, dt, AI_DEAD_ZONE, open), near);
        // (a player's dead zone is a tenth of a degree: the same 0.9 moves)
        assert_eq!(slew(near, 0.0, rate, dt, PLAYER_DEAD_ZONE, open), 0.0);
    }

    /// A turret dies once: the call that clears its alive bit is told so and pays, a second (the
    /// self-destruct after a shot's kill, or the other way round) isn't and doesn't.
    #[test]
    fn a_turret_dies_once() {
        let mut t = Turret { object: 0, breakable: Some(0), kind: 0, model: 0, name: 0, team: 1, alive: true };
        assert!(mark_dead(&mut t));
        assert!(!t.alive);
        assert!(!mark_dead(&mut t));
        assert!(!t.alive);
    }

    /// The yaw goes the short way round (#233's take37: the wanted yaw across the back): from 170 to
    /// -170 degrees is 20 degrees on, through 180, not 340 back; the result is wrapped into +-180.
    #[test]
    fn the_yaw_slews_the_short_way_round() {
        let (rate, dt, open) = (45f32.to_radians(), 1.0 / 30.0, (-10.0, 10.0));
        let a = slew(170f32.to_radians(), (-170f32).to_radians(), rate, dt, PLAYER_DEAD_ZONE, open);
        assert!((a.to_degrees() - 171.5).abs() < 1e-3, "{}", a.to_degrees());
        let b = slew(179f32.to_radians(), (-170f32).to_radians(), rate, dt, PLAYER_DEAD_ZONE, open);
        assert!((b.to_degrees() + 179.5).abs() < 1e-3, "{}", b.to_degrees());
        // (a joint's limits hold it: the pitch's)
        let up = slew(0.0, 1.0, 90f32.to_radians(), 1.0, PLAYER_DEAD_ZONE, (-0.35, 0.4));
        assert_eq!(up, 0.4);
        assert_eq!(wrap(3.5), 3.5 - std::f32::consts::TAU);
    }
}
