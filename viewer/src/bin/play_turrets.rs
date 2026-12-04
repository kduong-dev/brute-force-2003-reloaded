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
//!    chain (`WeaponModel::chained`, FUN_00234f90 per joint), their collision too (arena.rs).
//!    One level deep, as every other compound is placed, the barrels hung 1 m below the gun
//!    (0.86 m below and 0.26 m behind on the Shrike turret), inside the base; chained, their tips
//!    are where the gun's two muzzle hardpoints are (h_f9eed613, h_e2e787a9: (+-0.41, 0.97, 1.85)
//!    in the human turret's frame, (+-0.36, 0.97, 2.19) in the Shrike's), either side of the gun.
//!    The game's wreck h_fe4ae5f9, one mesh made from the assembled turret, has the pieces its
//!    blast didn't move (the base, the stalk, the barrels' axle) where the chain puts them, and
//!    #145's take01, from the live turret's own camera, has its dome's top where the rest pose
//!    puts it (todo/233-campaign-turrets/rest_pose.md §5).
//!  - **Its two hinges** (`TurretHinges`): the type's `rotation-object-name` and
//!    `elevation-object-name` parts (h_e9f6788d, h_1975f964), both at 0 (the constructor
//!    FUN_00229720 zeroes the wanted angles, FUN_00235c00 a new joint's value); `pose_turrets` puts
//!    the drawn parts where the hinges say. Nothing turns them yet: the player's aim (#477) and the
//!    turret's own AI (#480) will. The collision stays at rest.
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
//! muzzle 0's aim (`Turrets::aim`) for the turret's view and gives the turret its team back.
//!
//! Not here: aim and fire (#477), the HUD (#478), reprogram and self-destruct (#479), the turret's
//! AI (#480).
//!
//! Test hook: BF_TURRET_LOG=1 lists the map's turrets as they're found (type, team, hit points,
//! the hinges' parts and limits, the parts' places at rest, the aim sphere) and logs each death
//! (BF_CASH_LOG shows its reward). BF_TEST_HIT (play_scenery.rs) hits the nearest breakable, a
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
/// dropped: spawn_level drew them), the names of the parts its type's hinges turn, and its first
/// muzzle.
struct Rig {
    /// the model's parts, their joints and spheres (`WeaponModel::load`, no meshes)
    model: WeaponModel,
    /// the yaw hinge's part (`TurretType::yaw_part`)
    yaw: u32,
    /// the pitch hinge's part (`TurretType::pitch_part`)
    pitch: u32,
    /// muzzle 0, the first name of the type's weapon's muzzle list (`WeaponDef::muzzle`: h_f9eed613
    /// on all four types): the part it's on (its index in `model.parts`, by
    /// `weapon::hardpoint_part`; None: the model's own frame) and the hardpoint in that part's
    /// frame. None when the type has no weapon or the model lacks it
    muzzle: Option<(Option<usize>, Hardpoint)>,
}

impl Rig {
    /// The rig of turret type `ty` on its model `arch`.
    fn load(game: &Game, arch: u32, ty: &TurretType) -> Option<Rig> {
        let mut model = WeaponModel::load(game, arch).ok()?;
        for p in &mut model.parts {
            p.geosets = vec![];
        }
        let muzzle = game.weapons.get(&ty.name).map(|d| d.muzzle()).filter(|&m| m != 0).and_then(|m| {
            let hp = *model.hardpoints.get(&m)?;
            let part = weapon::hardpoint_part(game, arch, m).and_then(|p| model.parts.iter().position(|q| q.name == p));
            Some((part, hp))
        });
        Some(Rig { model, yaw: ty.yaw_part, pitch: ty.pitch_part, muzzle })
    }

    /// Each part's place in the model's frame with the hinges at `h` (`WeaponModel::chain_pose`;
    /// every other joint at 0).
    fn pose(&self, h: TurretHinges) -> Vec<(Vec3, Quat)> {
        self.model.chain_pose(|n| if n == self.yaw { h.yaw } else if n == self.pitch { h.pitch } else { 0.0 })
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
}

impl Turrets {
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
            let Some(rig) = self.rigs.get(&(t.kind, t.model)) else { continue };
            let Some((c, r)) = rig.model.sphere(&rig.pose(*hinges)) else { continue };
            targets.push(TurretTarget { object: t.object, team: t.team, centre: tr.transform_point(c), radius: r * tr.scale.max_element() * AIM_RADIUS });
        }
        targets.sort_by_key(|t| t.object);
        targets
    }

    /// Muzzle 0's clean aim in the world (unit), turret `t` standing at `tr` with its hinges at
    /// `hinges`: turret+0x274, which the weapon's update (FUN_0022ee30) has FUN_0022e780 take every
    /// frame from the muzzle's hardpoint's world frame, its z column negated (0x22e8a7-0x22e8fb, the
    /// matrix FUN_002338c0 and FUN_0003d6c0 make of the part's node and the hardpoint), before the
    /// accuracy's spread turns the copy at +0x25c (FUN_0022e4c0, ESI at 0x22e542): the hardpoint's
    /// -z, as a hand gun's (play.rs `build_weapon`). Through the chain: the pitch hinge turns it,
    /// the yaw hinge with it. The turret's view is built on it (0x22a610, play_turret_control.rs).
    /// A weapon given an aim point (+0x224 bit 0, FUN_0022dc60) has +0x274 itself turned to that
    /// point first (FUN_0022e5b0 from FUN_0022e4c0): none is given yet (#477). None without a rig
    /// or a muzzle.
    pub(super) fn aim(&self, t: &Turret, hinges: TurretHinges, tr: &Transform) -> Option<Vec3> {
        let rig = self.rigs.get(&(t.kind, t.model))?;
        let (part, hp) = rig.muzzle?;
        let turn = match part {
            Some(k) => rig.pose(hinges).get(k)?.1,
            None => Quat::IDENTITY,
        };
        (tr.rotation * turn * hp.rot * Vec3::NEG_Z).try_normalize()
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

/// The turrets' schedule (`TurretUpdate`) and its systems, chained: the new turrets found, then
/// posed (a sync point between, so a turret is posed in the frame it's found), then the dead paid.
pub fn plugin(app: &mut App) {
    app.init_schedule(TurretUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(special_use::SpecialUpdate, TurretUpdate);
    app.init_resource::<Turrets>()
        .add_systems(TurretUpdate, (find_turrets, pose_turrets, pay_rewards).chain().run_if(in_state(AppState::Playing)));
}

/// The map's turrets as their models are spawned (a map's start, a restart): each `turret-object`
/// placement's model root gets its `Turret` (its team, its breakable number) and its hinges at
/// rest, and each turret type's model its rig. They're found at the end of the map's first frame,
/// so the crosshair can take one from the second.
fn find_turrets(mut commands: Commands, mut turrets: ResMut<Turrets>, game: Res<GameData>, map: Res<MapLevel>, current: Option<Res<CurrentMap>>,
                placed: Query<(Entity, &Placed, &Transform), Without<Turret>>) {
    let Some(level) = map.0.as_ref() else { return };
    if let Some(m) = current.as_ref().filter(|m| m.0 != turrets.map) {
        *turrets = Turrets { map: m.0.clone(), ..default() };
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
        if !turrets.rigs.contains_key(&(o.kind, arch)) {
            if let Some(rig) = Rig::load(&game.0, arch, ty) {
                turrets.rigs.insert((o.kind, arch), rig);
            }
        }
        // (a placement without `item-alignment` reads -1: the type's then, as the create gave it)
        let team = if o.alignment >= 0 { o.alignment } else { ty.alignment };
        let breakable = arena.as_ref().and_then(|a| a.breakable(i));
        commands.entity(e).insert((Turret { object: i, breakable, kind: o.kind, model: arch, name: o.name, team, alive: true }, TurretHinges::default()));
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
                // (muzzle 0, the turret's view's aim: `Turrets::aim`)
                match rig.muzzle {
                    Some((part, hp)) => {
                        let (at, turn) = part.and_then(|k| pose.get(k).copied()).unwrap_or((Vec3::ZERO, Quat::IDENTITY));
                        let name = part.map_or("the model".to_string(), |k| format!("part h_{:08x}", rig.model.parts[k].name));
                        println!("  muzzle 0 on {name}: at {:.3}, aim {:.3} in the turret's frame", at + turn * hp.point, turn * hp.rot * Vec3::NEG_Z);
                    }
                    None => println!("  no muzzle 0 (its view looks along the turret's +z)"),
                }
            }
        }
    }
    if n > 0 {
        println!("{n} turrets");
    }
}

/// The drawn parts of each turret whose hinges have changed, put where the hinges say
/// (`Rig::pose`; spawn_level placed them at rest).
fn pose_turrets(turrets: Res<Turrets>, moved: Query<(&Turret, &TurretHinges, &Children), Changed<TurretHinges>>,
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
/// 0x22a450 clears its alive bit (+0x37c bit 0) and pays its kill reward (FUN_00157070, play_flags.rs
/// `object_award`). Its DESTROYED goes to the level's triggers (play_triggers.rs) and its break to
/// play_scenery.rs; this runs after both, in the frame of the death.
pub(super) fn pay_rewards(mut list: Query<&mut Turret>, mut campaign: ResMut<flags::Campaign>, game: Res<GameData>, player: Res<Player>) {
    let Some(arena) = world::arena() else { return };
    for mut t in &mut list {
        if !t.alive || !t.breakable.is_some_and(|b| arena.is_dead(b)) {
            continue;
        }
        t.alive = false;
        if std::env::var("BF_TURRET_LOG").is_ok() {
            println!("t {:.2}: turret h_{:08x} (type h_{:08x}) destroyed", player.sim_time, t.name, t.kind);
        }
        flags::object_award(&mut campaign, &game.0, t.kind, &format!("turret h_{:08x}", t.name), player.sim_time);
    }
}
