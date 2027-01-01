//! Weapons: definitions from objecttypes-<level>.xmb, models from objects-<level>.xmb, and the
//! hardpoints that join a weapon to a character's hand.
//!
//!   <h_e275fb80 weapon-type=.. h_e93a46d6=RATE h_e33f08b8="FIRE SOUNDS" ammo-count=..>  weapon
//!     <base ... stringtable-name=LABEL> <base mesh-name=ARCHETYPE> <base name=WEAPON object-type=20/>
//!     <bullet h_113d3e3c=SPEED range=.. effect-name=FLIGHT h_08d28037=HIT> ...
//!     <h_f738f302 h_e41cb542="MUZZLE HARDPOINTS"/>   (a list: a turret names two)
//! A turret's entry (objecttypes `<turret>`, turret.rs) is the same element with the turret's own
//! attributes (alignment-type, the hinges), and its weapon's are on its first `<base>` instead
//! (`<h_e275fb80 alignment-type ..><base weapon-type=2 h_e93a46d6=4 ..>`), the rest as above.
//! SPEED is m/s (1: instant hit); FLIGHT and HIT are effect types (objecttypes <effect>): the
//! shot's tracer or bolt (laser_bolt_s, cuttertrail_ribbon, tracer...) and what it does where it
//! lands (laserhit_s, sminigun_hit...).
//!
//! A weapon archetype is either a plain mesh archetype or a compound (PART list) like the
//! minigun, whose barrel part spins about its joint axis. Both carry HARDPOINTs (point +
//! ORIENTATION quaternion stored w x y z, in the owner's local frame). A held weapon hangs from
//! the trigger hand: the character's TRIGGER_HAND hardpoint lined up with the weapon's
//! TRIGGER_GRIP:
//!   hand-local = hand.point + hand.rot * grip.rot^-1 * (v - grip.point)
//! Checked against the original clips: in the ready-pose clips (Sc_w2_rp_*) every squad weapon
//! then points straight ahead and level (within a few degrees) for every character, and in Tex's
//! carry clips the support hand rests on the gun's FOREGRIP (2.7 cm off on average). A weapon not
//! in hand is stowed the same way, its HOLSTER hardpoint on the character's STOW hardpoint for its
//! inventory slot's place: Tex's ramps (vertical; his stowed gun on the left one, whichever slot
//! it's from), across Brutus's back (diagonal), Flint's and Hawk's sidearms on the hip, barrel
//! down.

use std::collections::HashMap;

use bevy::math::{Quat, Vec3};

use super::bxml::{Element, Value};
use super::character::{read_geoset, Game, Geoset};
use super::hash::h;

const H_WEAPON: u32 = 0xE275_FB80;
const H_HIT_EFFECT: u32 = 0x08D2_8037;
const H_RATE: u32 = 0xE93A_46D6;
const H_FIRE_SOUNDS: u32 = 0xE33F_08B8;
const H_BULLET_SPEED: u32 = 0x113D_3E3C;
/// weapon: the muzzle block (`<h_f738f302>`), which holds the muzzle hardpoints' names
const H_MUZZLE_REF: u32 = 0xF738_F302;
/// the muzzle block's h_e41cb542: a list of hardpoint names (the weapon data's vector at
/// +0x140; see `WeaponDef::muzzles`)
const H_MUZZLE_REF_NAME: u32 = 0xE41C_B542;
/// item base: HUD icon texture (+ its size, h_e2bc2c81 x h_f71189bb: `H_ICON_WIDTH`)
const H_HUD_ICON: u32 = 0xE5EC_3F1F;
/// item base: the HUD icon's width and height in HUD units (FUN_001920d0, the item base's
/// attribute setter, stores them at the item data's +0x19c and +0x1a0 beside the icon): 128 x 64
/// on the rifles and heavy guns, 64 x 64 on the five pistols (weapon-type 0: the Saryl-23, Foley,
/// MNR-7 Bio, LZR-10 and Jax-iP; every level's objecttypes agree) and on the weapon-type 6
/// definitions nobody holds (#64; `WeaponDef::icon_size`)
const H_ICON_WIDTH: u32 = 0xE2BC_2C81;
const H_ICON_HEIGHT: u32 = 0xF711_89BB;
/// object base: the display name, a string id (h_1dd3a49d: `WeaponDef::display`)
const H_DISPLAY_NAME: u32 = 0x1DD3_A49D;
/// object base: the use sound (h_153f90c9, name not recovered; FUN_00157fe0 plays it at the object
/// when a use ends: `WeaponDef::use_sound`). The Sentry's (h_e5f1f063, objecttypes-tutorial.xml)
/// is h_e2bdaee8, its disarm's (#145)
const H_USE_SOUND: u32 = 0x153F_90C9;
/// weapon: the magazine prop's archetype (h_0bfde1e8, name not recovered: `WeaponDef::magazine`)
const H_MAGAZINE: u32 = 0x0BFD_E1E8;
const H_RELOAD_SOUND: u32 = 0x0CBF_5B9C;
/// weapon: the empty-fire sound (named by its use, a guess at the name): played by
/// default.xbe's FUN_002327f0 when the trigger is pulled on an empty clip with nothing to
/// reload (the weapon type's +0x114). Ballistic guns h_f740ecdd, energy guns h_16bbf95c.
const H_EMPTY_SOUND: u32 = 0xE6AC_AFF7;
/// weapon: seconds per round recharged (named by its use, a guess at the name): read by
/// FUN_0022ebc0 from the weapon type's +0x14c; 0 for every gun but the LZR-10 (2), LZR-23
/// (1.25) and LZR-50 (1).
const H_AMMO_REGEN: u32 = 0x1D1E_0E9C;
/// grenade: the weapon definition its explosion uses
const H_PROJECTILE: u32 = 0x053C_429F;
/// object event sound (state 7); for the Frag it is the sound heard as the throw starts charging
const H_EVENT_SOUND: u32 = 0xFA04_E025;
/// bullet: impact sound (a grenade projectile's explosion)
const H_IMPACT_SOUND: u32 = 0xE561_8348;
/// bullet: the effect type it plays where it goes off (an explosion's flash, fireball, light and
/// sound: objecttypes `<effect>`, object-type 17)
const H_BULLET_EFFECT: u32 = 0xEC23_D593;
/// bullet: the ground decal it leaves (objecttypes `<decal>`; the Frag's scorch h_ff1b711e)
const H_BULLET_DECAL: u32 = 0x06A2_7365;
/// item base: how it is used (the XBE's IOU_ enum: 2 IOU_PLACE_ON_GROUND (Roller, Sentry),
/// 3 IOU_THROW_TO_USE (Frag and the other thrown grenades))
const H_USE_TYPE: u32 = 0x1EE2_F4ED;
/// item: a proximity mine's trigger radius (m, an int: 3 on every Sentry definition in every
/// level). default.xbe's range test 0x146cb0 loads it from the item type (+0x178) and squares
/// it against the 3D distance to each character. The Roller's item set reads the same type+0x178
/// as the number of checks between its full target searches (10; FUN_00148720 -> its helper's
/// +0x30): one attribute, two meanings by item set (the item-type handler FUN_001920d0 stores it).
const H_PROXIMITY_RADIUS: u32 = 0x0A81_1E94;
/// item: the Roller's seek radius (m, an int: 50 on both Roller definitions, 0 on every other
/// grenade): the item-type handler FUN_001920d0 stores it, the runtime type carries it at +0x17c,
/// and FUN_00148720 puts it in the seek helper (+0x2c): its target search's reach and how far
/// ahead its first point lies (#79).
const H_SEEK_RADIUS: u32 = 0x1188_4F2E;
/// object base: the effects attached to the object (8 slots of `<h_081398d6 effect-name
/// hardpoint-name>`); a grenade's first is its trail (the Frag's h_10a5508f: grenade_trail and
/// the hiss 10318b29)
const H_ATTACHED_EFFECTS: u32 = 0x18B6_AB72;
/// Damage: h_04ea9251, seconds the damage is dealt over (the Gas's 5.5; 0 for the rest - an
/// inference from the Gas recording's ~5.7 s of steady damage)
const H_DAMAGE_TIME: u32 = 0x04EA_9251;
/// weapon: the crosshair's lock box scale (name not recovered; see `WeaponDef::lock_box`)
const H_LOCK_BOX: u32 = 0xE1E4_1C2D;
/// weapon: `noise-factor` (h_0d3ef82b, the name recovered by hashing): see `WeaponDef::noise_factor`
const H_NOISE_FACTOR: u32 = 0x0D3E_F82B;
/// `mass` (h_1a19ff7a, the name recovered by hashing, #156): on an object base (the element with
/// its mesh-name) the object's mass, on a `<bullet>` the bullet's (`WeaponDef::mass`)
const H_MASS: u32 = 0x1A19_FF7A;
const H_PARTS: u32 = 0xE487_418A;
const H_MESHES: u32 = 0xEA78_3362;
const H_JOINT: u32 = 0x151A_CE78;
/// A joint's limits, `<h_fab3703e min max>` (parser FUN_0023e3a0: the joint record's +0x3c
/// pair). Sliding and hinge joints carry one (sdm_e34's doors -3.4e38..3.4e38, e10's hinged
/// door -2 pi..2 pi).
const H_JOINT_LIMITS: u32 = 0xFAB3_703E;

/// Weapon hardpoints (names are hashes).
pub const TRIGGER_GRIP: u32 = 0x1F34_55A8;
/// where the support hand goes
pub const FOREGRIP: u32 = 0xEA5E_02F2;
pub const MUZZLE: u32 = 0xECC0_AA78;
/// where a stowed weapon is held (every squad weapon has it)
pub const HOLSTER: u32 = 0x10AB_40AC;
/// Character hand hardpoints: the trigger hand (on the +X hand bone) and the support hand.
pub const TRIGGER_HAND: u32 = 0x1D4B_6D69;
pub const SUPPORT_HAND: u32 = 0xF847_4385;
/// Character stow hardpoints: the three places a weapon slot's holder can hang its gun (on the
/// back, or the hip for sidearms), by the holder's place index (its +0x40), which the holder's
/// hardpoint getter (vtable 0x39b318 +0x68, 0x14ba70) turns into the inventory front's +4
/// (0xff4c691b), its +0x48 (0xf4ccf78c) or FUN_0014aa30's 0xe3307376. The front's constructor
/// (0x14c5d0) starts slot 1 on the first and slot 2 on the second, and only Tex's switch moves
/// them (play.rs `StowPlaces`, #297). Only Tex's model has the third (on Bip01 Spine2).
pub const STOW: [u32; 3] = [0xFF4C_691B, 0xF4CC_F78C, 0xE330_7376];
/// Character hardpoint of the second hand's gun (Tex's berserk): the inventory's second-hand
/// holder (+0x178) names it (0x14c7b8, as +0x144's names TRIGGER_HAND at 0x14c791), and both hand
/// holders (vtable 0x39b138) hold a weapon by its TRIGGER_GRIP (+0x6c = 0x14c5b0). Only Tex's
/// model has it, on his left hand's part (h_f1becca5 in objects-common).
pub const SECOND_HAND: u32 = 0x15AB_6D29;

#[derive(Clone, Copy, Debug)]
pub struct Hardpoint {
    pub point: Vec3,
    pub rot: Quat,
}

impl Hardpoint {
    /// Transform taking `child` coordinates to `self`'s owner when `other` (a hardpoint of the
    /// child) is lined up with `self`: (rotation, translation).
    pub fn mount(&self, other: &Hardpoint) -> (Quat, Vec3) {
        let r = self.rot * other.rot.inverse();
        (r, self.point - r * other.point)
    }
}

#[derive(Clone, Debug, Default)]
pub struct WeaponDef {
    pub name: u32,
    pub label: String,
    /// its display name: the inner base's h_1dd3a49d (H_DISPLAY_NAME) text, the label without one.
    /// The use prompt names a lying gun by it ("Hold [X] to swap %s.", FUN_000aa600, #17); the
    /// same as the label on every hand gun but m01's Feral Cutter, "Rusty Cutter"
    pub display: String,
    /// h_0bfde1e8 (H_MAGAZINE): the archetype of the gun's magazine prop (an object-type 19 type
    /// with a mesh and no name; the reload's event drops one, 0x22d820: its data+0x174, inferred
    /// from the data's pattern); 0 for "" (the iKhan-GPL and the built-in weapons). A gun with
    /// none and no ammo-regen is offered with its rounds, "to swap %s. (%d shots)" (FUN_000aa600)
    pub magazine: u32,
    pub weapon_type: i64,
    /// archetype of the model
    pub archetype: u32,
    /// shots per second
    pub rate: f32,
    pub ammo: i64,
    pub fire_sounds: Vec<u32>,
    pub bullet_speed: f32,
    pub range: f32,
    /// the muzzle hardpoints on the model, every name of the muzzle block's list (H_MUZZLE_REF_NAME,
    /// the weapon data's vector at +0x140), in order; MUZZLE when the block has no list. The game
    /// uses each: the muzzle effect is attached at every one (FUN_00232060, an effect object per
    /// muzzle at weapon+0x36c + 8 i), each one's aim is turned every frame (FUN_0022e4c0), and
    /// the fire loop takes turns (`next_muzzle`). Every hand-held gun names one, MUZZLE
    /// (h_ecc0aa78); two, h_f9eed613 and h_e2e787a9, on the four turrets (object-type 29:
    /// h_13e090b2, h_e2bbcbc5, h_f35e1e0e, h_fb6e2a46) in e05, e16, m03_b, m08_b, m09_b/c/x and
    /// m14_a-d, which the demo doesn't have; none ("") on 14 definitions without a model (e01's
    /// h_15889e57, mesh-name "")
    pub muzzles: Vec<u32>,
    /// weapon handling sound (picked up / drawn)
    pub pickup_sound: u32,
    /// the object's use sound (H_USE_SOUND, 0 if none): FUN_00158140 has FUN_00157fe0 play it at the
    /// object as a use ends, the Sentry's h_e2bdaee8 at its disarm's end (#145)
    pub use_sound: u32,
    /// HUD icon texture (0 if none)
    pub icon: u32,
    /// the HUD icon's size (HUD units: H_ICON_WIDTH x H_ICON_HEIGHT; [0, 0] where the data has
    /// none). The game draws the icon at it: #287 take18's MNR-7 icon, 64 x 64, is half the width
    /// of the 128 x 64 slot the demo stretched every gun's into (#64). All five pistols name
    /// 64 x 64; the rifles and heavy guns 128 x 64
    pub icon_size: [f32; 2],
    /// seconds (0 in most definitions: the game times reloads by animation)
    pub reload_time: f32,
    pub reload_sound: u32,
    /// dry fire (H_EMPTY_SOUND; 0 if none)
    pub empty_sound: u32,
    /// seconds per round the clip recharges by itself (H_AMMO_REGEN; 0: it reloads from the
    /// squad's reserve instead)
    pub ammo_regen: f32,
    /// grenades: fuse seconds (attribute `timer`; 0 for guns)
    pub fuse: f32,
    /// the object's mass (kg; H_MASS on its object base, the element with its mesh-name): the
    /// object base parser stores it at base+0xf4 (0x18f2a5), FUN_00154a20 copies it to the type's
    /// +0x138, and FUN_001590a0 builds the item's physics bodies with it (x100 only for object
    /// types 2, 0x1a and 0x1f). A thrown grenade's speed is its push over it (#161): the Frag, the
    /// Light and the Molotov 0.9, the Energy, the Gas and the Sonic 1.0, the Roller 40, the
    /// Sentry 100 (the same on every level). 1.0 when absent
    pub mass: f32,
    /// grenades: definition of the explosion (a weapon with Damage radius and impact sound)
    pub projectile: u32,
    /// grenades: heard when the throw starts charging (pin pulled / gauge)
    pub arm_sound: u32,
    /// HUD crosshair texture (`reticule-prefix`)
    pub reticle: u32,
    /// object sound (sound-name)
    pub object_sound: u32,
    pub impact_sound: u32,
    /// Damage radius
    pub blast_radius: f32,
    /// Damage max (at the centre of a blast) and min (a shot does min..max)
    pub damage: f32,
    pub damage_min: f32,
    /// how far aiming zooms in (h_efce7f77: the field of view is divided by it; 0, no zoom:
    /// MK-ASLT 2, Foley 356 3, L-Shot-50 5, L-Shot-75 10)
    pub zoom: f32,
    /// AMMO_* type (1 ballistic, 2 ballistic high rate, 5 rail, 6 shotgun, 7 cutter, 11 laser ...):
    /// picks the world material's hit sounds and effect
    pub ammo_type: i64,
    /// effect types: the shot in flight (bullet effect-name) and where it lands (h_08d28037)
    pub flight_effect: u32,
    pub hit_effect: u32,
    /// Damage damage-type (the combat-targets' per-type factors: the Frag's 10, the Gas's 4)
    pub damage_type: i64,
    /// Damage h_04ea9251: seconds the damage is spread over (see H_DAMAGE_TIME)
    pub damage_time: f32,
    /// bullet h_ec23d593: effect type played where the bullet goes off (0 if none)
    pub blast_effect: u32,
    /// bullet h_06a27365: ground decal it leaves (0 if none)
    pub decal: u32,
    /// items: function-type (the XBE's IFSET_ enum: 0 none (thrown grenades), 8
    /// IFSET_PROXIMITY_EXPLOSIVE (Sentry), 13 IFSET_ROLLING_BOMB (Roller))
    pub function_type: i64,
    /// items: group-type (2 IG_GRENADE, 3 IG_EXPLOSIVE; 0 for the enemies' grenades)
    pub group_type: i64,
    /// items: h_e5f51266, the item's index in its group ([type+0x198], beside the group at
    /// [type+0x194]): with the group the key of its stack in an inventory (FUN_00149d30). Frag 0,
    /// Gas 1, Sonic 4, Energy 5, Light 32; Sentry 1 (h_e5f1f063) or 3 (h_f73de83d), Roller 4
    /// (todo/196 leads §3.2)
    pub item_index: i64,
    /// items: h_1ee2f4ed, how it's used (see H_USE_TYPE)
    pub use_type: i64,
    /// items: how many fit in the inventory (stack-limit: 10 for the squad's grenades)
    pub stack_limit: i64,
    /// items: pickup-amount, how many one lying in the world gives the walk-over (FUN_0014ce90's
    /// multiplier, the type's +0x190): 1 on every Sentry type, whose disarmed mine is one (#145)
    pub pickup_amount: i64,
    /// the effect type attached to the object (h_18b6ab72's first slot; 0 if none)
    pub attached_effect: u32,
    /// items: a proximity mine's trigger radius (H_PROXIMITY_RADIUS; 0 if none). On the Roller
    /// the same attribute is its checks between full target searches (10)
    pub proximity_radius: f32,
    /// items: the Roller's seek radius (H_SEEK_RADIUS: 50; 0 if none)
    pub seek_radius: f32,
    /// what the fire loop reads besides the above: bursts, accuracy, tracers, muzzle and shell
    /// effects, damage falloff (see `ShotData`)
    pub shots: ShotData,
    /// Damage h_011cb154 (the Damage record's +0x10, weapon type +0x200): how a blast object's
    /// share falls off (FUN_0022c4d0): false, half the blast's roll anywhere inside the radius
    /// (the Therm Sweeper's, the Sweeper V's); true, the whole roll to half the radius, then
    /// (1 - 2 (d / r - 0.5))^2 of it to the edge
    pub blast_core: bool,
    /// a mesh projectile's bullet (bullet-type 2 with a projectile object, `MeshBullet`); None
    /// for every other bullet
    pub mesh_bullet: Option<MeshBullet>,
    /// `<weapon>` h_e1e41c2d (H_LOCK_BOX): the crosshair's lock box scale, s. The weapon-type
    /// handler stores it at type +0x2dc (0x193d7d -> 0x193dbd), the weapon data's +0x134, and
    /// FUN_000c5d20 puts it in the target selection's +0x34: the box round the crosshair is
    /// 33.6 x s HUD units each way (play_reticle.rs). LZR-50 0.85, Jax-iC 0.65, RVG50 Minigun
    /// 0.6 (read live in #141); 0 never locks (the iKhan-GPL)
    pub lock_box: f32,
    /// bullet h_f0a56297 (data+0x58, the bullet block's +0x20; `MeshBullet::after` for a mesh
    /// projectile): FUN_00232520 adds it x the bullet's speed to a mesh projectile's reach (the
    /// Therm Sweeper's 5 s x 30 m/s)
    pub bullet_after: f32,
    /// bullet `<mirv>` h_11f515c5 (data+0xb4, the bullet block's +0x7c, the WM_ enum;
    /// `MeshBullet::mirv_mode`): FUN_00232520 adds the range again to a mesh projectile's reach
    /// for WM_MIRV_ON_EXPLODE (2), 0.75 x it for WM_MIRV_ON_APOGEE (1)
    pub mirv_mode: i64,
    /// The object `<base>`'s h_11e7d864 (base +0x35; FUN_00154a20 copies it to the runtime
    /// type's +0xa8 bit 4): its body leaves the world's gravity. The root body's maker FUN_00158cd0
    /// (game object vtable +0x158, the projectile's too) calls FUN_0016a760 with the flag set
    /// (0x158ec0), which takes the body's core off the Ipion controller of priority 1000 (vtable
    /// 0x38e7f4 +0x14, 0x2b4770): the environment's gravity controller, made beside its default
    /// gravity (0x2b49ff). Of the mesh projectiles' objects only the two steady missiles' have it
    /// (h_e9327576, the Therm Sweeper's, and h_fa69b507, the Sweeper V's); the iKhan-GPL's
    /// h_175a0adf and the breath objects don't (#239, play_missile.rs `falls`)
    pub no_gravity: bool,
    /// bullet h_e39b994b: the weapon's push, the type's +0x234 that FUN_0022c4d0 copies into a
    /// hit's record (+0x54; 2.0 for a blast's hit when it's 0). A ragdoll's shove takes it as its
    /// factor (FUN_00127c60), and a blast pushes a corpse only when it's 1 or more (FUN_00224a90,
    /// #259; todo/280-ragdoll answer §2.5: 2 on 28 bullets, 5 on 17, 4 on the two L-Shots, 0 on 10).
    /// 0 when absent
    pub push: f32,
    /// `<weapon>` `noise-factor` (H_NOISE_FACTOR, an int: the weapon-type handler writes the parse record's
    /// +0x290 at 0x193c52, the type's loader copies it to type +0x2c0 at 0x22b19d, the weapon data's +0xe8):
    /// the radius (m) of the noise each round makes (0x22de10: EVT_SOUND_WEAPON_FIRE through the hearing rule,
    /// FUN_0004d230), and for an explosion the radius of the EVT_GRENADE_EXPLODED it sends (0x149704: a
    /// grenade's explosion type's +0x2c0, FUN_0004d490). 10 to 100 in the data: the Foley 356 Tact 10, the
    /// LZR-10 20, the Saryl-45 and the MK-ASLT 60, the Sweepers 100; every grenade explosion 50
    /// (todo/387-hearing answers §7). 0 when absent: never heard (the test is strict)
    pub noise_factor: f32,
}

impl WeaponDef {
    /// The first muzzle hardpoint (0: none), the one a gun with a single muzzle fires from: every
    /// gun the demo's characters hold.
    pub fn muzzle(&self) -> u32 {
        self.muzzles.first().copied().unwrap_or(0)
    }

    /// The muzzle after muzzle `i` (an index into `muzzles`): after each shot the fire loop moves
    /// the weapon's muzzle index (+0x1fc) on by one, back to 0 past the last, when it has more than
    /// one (FUN_0022f5e0, called once the shot, FUN_0022f1d0, has left from muzzle +0x1fc). So a
    /// two-muzzle turret fires its barrels in turn. Its answer (true for such a weapon) also has
    /// the fire loop FUN_0022f2a0 set off the muzzle effect after every shot (0x22f4e3, rather
    /// than going straight on to the next round of a zero-delay burst), and that effect
    /// (FUN_0022f170, at 0x22f56d) is the one at the index as moved: the flash shows at the barrel
    /// that fires next, not the one that fired (read from the code; no take of a turret).
    pub fn next_muzzle(&self, i: usize) -> usize {
        if self.muzzles.len() > 1 && i + 1 < self.muzzles.len() { i + 1 } else { 0 }
    }
}

/// The `<bullet>` of a mesh projectile (bullet-type 2, BTYPE_MESH_PROJECTILE: FUN_0022f1d0 case 2
/// launches the bullet's object, FUN_0022fb50). Offsets are the bullet block's (loaders
/// FUN_0018a8d0 / FUN_0018a7a0; the block is at +0x210 of the weapon type), with the projectile
/// flag each sets (FUN_00227dd0 copies them to the projectile's +0x220) and the code that reads
/// it (the projectile's tick FUN_00226cc0, the MIRV split FUN_00227f80). Names not in the
/// string table are read from their use.
#[derive(Clone, Debug, Default)]
pub struct MeshBullet {
    /// bullet mesh-name: the projectile's object type (objecttypes, object-type 21: the Therm
    /// Sweeper's missile h_e9327576, its model, attached effect and sound)
    pub object: u32,
    /// bullet radius (m): its physics body's (0.1 for the Therm Sweeper); its centre is this far
    /// off what it touches, where it goes off
    pub radius: f32,
    /// h_07cdf040 (+0x14, flag 8): after the straight phase it steers to its target (or aim point)
    pub homes: bool,
    /// h_ea5327e6 (+0x18): the straight phase, as a share of its life (projectile +0x230)
    pub straight: f32,
    /// h_f69b7d4c (+0x1c, flag 0x40): it looks for targets (at the split, 30 degrees; a child
    /// every 0.25 s, 60 degrees: FUN_002237c0, FUN_00226b80)
    pub seeks: bool,
    /// h_f0a56297 (+0x20): the second timer (s), run down once its life is out (+0x1d4)
    pub after: f32,
    /// h_0976a9dc (+0x28, flag 0x10): it explodes where it is when both timers are out
    /// (FUN_00227760)
    pub explode_at_end: bool,
    /// h_0b03ece5 (+0x29, flag 4): steered every frame, held to the bullet's speed (FUN_002266d0)
    pub steady: bool,
    /// h_0bafbd6f (+0x91, flag 0x20): the proximity fuse (a hostile within Damage radius x 0.375
    /// that it has passed, checked every 0.25 s)
    pub fuse: bool,
    /// `<mirv>` h_fe04300d (+0x78): how many it splits into (capped at 6 by FUN_00227f80)
    pub mirv_count: i64,
    /// `<mirv>` h_11f515c5 (+0x7c): WM_ enum at 0x3be7f4: 0 WM_NO_MIRV, 1 WM_MIRV_ON_APOGEE, 2
    /// WM_MIRV_ON_EXPLODE
    pub mirv_mode: i64,
    /// `<mirv>` h_e8ebd6e0 (+0x80): the children's object type (0: the bullet's own)
    pub mirv_object: u32,
    /// `<mirv>` spread-min / spread-max (+0x84 / +0x88): the split turns each child by
    /// spread-max x 90 degrees (FUN_00227f80; spread-min isn't read there)
    pub spread: [f32; 2],
}

/// The `<weapon>` attributes the shot code reads (play_shots.rs), with where the loader at
/// 0x193b70 stores them in the weapon data (data+X, the record a weapon object points at from
/// +0x228) and the function that uses them. Names not in the game's string table are the
/// tester's guesses from their use.
#[derive(Clone, Debug, Default)]
pub struct ShotData {
    /// h_019c314a (data+0xd0): shots per second while the holder's +0x7a8 is set (the scope,
    /// medium confidence): FUN_0022f0e0 / FUN_0022dc00 through vtable +0x15c (0x22da30)
    pub scoped_rate: f32,
    /// h_e60e2074 (data+0xd4): the muzzle effect's own rate parameter (FUN_00232060)
    pub effect_rate: f32,
    /// h_e6c60892 (data+0xd8): seconds between the shots of a burst (FUN_0022f0e0)
    pub burst_delay: f32,
    /// h_e4076713 (data+0xdc, int): shots per trigger cycle (FUN_0022f0e0). Bower 6, others 1
    pub burst_count: i64,
    /// h_e704fd69 (data+0x130): degrees each shot after a zero-delay burst's first is turned
    /// by from the one before, about the world's x axis and then its vertical (FUN_0022e1d0)
    pub burst_spread: f32,
    /// h_fd88830d (data+0x12c): muzzle effect type, one per muzzle hardpoint (FUN_00232060),
    /// set off on each shot (FUN_0022f170). 0 if none
    pub muzzle_effect: u32,
    /// h_ea1abbbe (data+0x150 list): shell-eject hardpoint on the weapon model (0 if none)
    pub shell_hardpoint: u32,
    /// h_19b21bf5 (data+0x160): the object type thrown out of it (h_16415157, a casing); 0 if
    /// none (FUN_00231b10 throws nothing then: the Bower has a hardpoint and no casing)
    pub shell_object: u32,
    /// h_fdc93b33 (data+0x164): casings per trigger cycle, added to weapon+0x208 (FUN_0022f2a0)
    pub shell_rate: f32,
    /// h_fb327295 (data+0x4..0x14, loader 0x18a1d0, read as ints): {min, max, h_01af2634 the
    /// cap while scoped, h_10b6f49b lost per shot, h_19707b5c regained per second}
    /// (FUN_00222ac0 / 00222b30 / 00222c10)
    pub accuracy: [f32; 5],
    /// Damage h_fb124e6c (data+0x34, the Damage record's +0x1c; loader 0x18a427): falloff mode
    /// over the range, FUN_00223780 (1 linear, 2 squared, 3 full to half range then linear,
    /// else none). Bower 2, every other gun 0
    pub falloff: i64,
    /// bullet bullet-type (bullet+8): the switch in FUN_0022f1d0. 4 is an instant ray
    /// (FUN_002317e0), whatever the bullet's speed says
    pub bullet_type: i64,
    /// bullet h_eeb9e75a (data+0xa4): shots without the flight effect between two with it
    /// (FUN_002317e0's counter at weapon+0x290). MK 2, Minigun 3, others 0
    pub tracer_gap: i64,
    /// bullet h_1835f15e (bullet +0x2c, data+0x64; FUN_0018a8d0): the hits on objects a shot
    /// goes on after (#238). A bolt's byte +1 (FUN_0022bac0 copies the low byte): with
    /// `pass_through` the objects it passes, else the bounces off them (FUN_00225440); an instant
    /// ray with `pass_through` takes n1 + n2 hits, this the walls' share (FUN_00230860). The
    /// cutters and the Ion Beamer 5, the Rails 1, others 0
    pub object_hits: i64,
    /// bullet h_fe4f3035 (bullet +0x30, data+0x68): the same for characters and, for a bolt's
    /// ricochet, for any hit that isn't an object's (byte +2). The Rails 500, others 0
    pub character_hits: i64,
    /// bullet h_11caf57b (bullet +0x34, data+0x6c, a byte): the shot passes through what it hits
    /// while `object_hits` / `character_hits` last (a bolt's flag 0x20). The Rails, the Ion
    /// Beamer (and the Saryl-45, with no hits to spend), not the cutters
    pub pass_through: bool,
}

/// `ShotData` of a `<weapon>` element and its `<bullet>`.
fn shot_data(w: &Element, bullet: Option<&&Element>) -> ShotData {
    let all = w.walk();
    let num = |e: Option<&Element>, a: u32| e.and_then(|e| e.attr(a)).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
    let hash = |a: u32| w.attr(a).and_then(|v| v.as_hash()).filter(|&x| x != h(""));
    let accuracy = all.iter().find(|e| e.name == 0xFB32_7295).copied();
    let damage = all.iter().find(|e| e.name == h("Damage")).copied();
    let rate = num(Some(w), 0xE93A_46D6).unwrap_or(2.0);
    ShotData {
        scoped_rate: num(Some(w), 0x019C_314A).unwrap_or(rate),
        effect_rate: num(Some(w), 0xE60E_2074).unwrap_or(rate),
        burst_delay: num(Some(w), 0xE6C6_0892).unwrap_or(0.0),
        burst_count: num(Some(w), 0xE407_6713).map_or(1, |v| v as i64).max(1),
        burst_spread: num(Some(w), 0xE704_FD69).unwrap_or(0.0),
        muzzle_effect: hash(0xFD88_830D).unwrap_or(0),
        shell_hardpoint: hash(0xEA1A_BBBE).unwrap_or(0),
        shell_object: hash(0x19B2_1BF5).unwrap_or(0),
        shell_rate: num(Some(w), 0xFDC9_3B33).unwrap_or(1.0),
        accuracy: [h("min"), h("max"), 0x01AF_2634, 0x10B6_F49B, 0x1970_7B5C].map(|a| num(accuracy, a).unwrap_or(0.0)),
        falloff: damage.and_then(|d| d.attr(0xFB12_4E6C)).and_then(|v| v.as_i64().or(v.ints().first().copied())).unwrap_or(0),
        bullet_type: bullet.and_then(|b| b.attr(h("bullet-type"))).and_then(|v| v.as_i64().or(v.ints().first().copied())).unwrap_or(0),
        tracer_gap: num(bullet.copied(), 0xEEB9_E75A).map_or(0, |v| v as i64),
        object_hits: num(bullet.copied(), 0x1835_F15E).map_or(0, |v| v as i64),
        character_hits: num(bullet.copied(), 0xFE4F_3035).map_or(0, |v| v as i64),
        pass_through: bullet.and_then(|b| b.attr(0x11CA_F57B)).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
    }
}

/// Hash values of an attribute stored either as a list or as repeated attributes.
pub fn hashes(e: &Element, name: u32) -> Vec<u32> {
    e.attrs.iter().filter(|(k, _)| *k == name).flat_map(|(_, v)| match v {
        Value::List(l) => l.iter().filter_map(|x| x.as_hash()).collect::<Vec<_>>(),
        other => other.as_hash().into_iter().collect(),
    }).filter(|&x| x != 0).collect()
}

/// Weapon definitions of an objecttypes document.
pub fn parse_weapons(root: &Element, strings: &HashMap<u32, String>) -> Vec<WeaponDef> {
    let mut out = vec![];
    for w in root.walk().into_iter().filter(|e| e.name == H_WEAPON) {
        // (the element with the weapon's own attributes: the entry, or a turret's first `<base>`,
        // the one with a weapon-type: #477, the turret's rates and muzzle effect; only the eleven
        // `<turret>` entries in the data are so)
        let w = std::iter::once(w).chain(w.children.iter()).find(|e| e.attr(h("weapon-type")).is_some()).unwrap_or(w);
        let all = w.walk();
        let find = |attr: u32| all.iter().find_map(|e| e.attr(attr));
        let Some(name) = all.iter().find(|e| e.attr(h("object-type")).is_some()).and_then(|e| e.attr(h("name"))).and_then(|v| v.as_hash())
            else { continue };
        let bullet = all.iter().find(|e| e.name == h("bullet"));
        let f32_of = |e: Option<&&Element>, a: u32, d: f32| e.and_then(|e| e.attr(a)).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(d);
        let label = find(h("stringtable-name")).and_then(|v| v.as_hash()).and_then(|s| strings.get(&s).cloned())
            .unwrap_or_else(|| format!("h_{name:08x}"));
        let display = find(H_DISPLAY_NAME).and_then(|v| v.as_hash()).and_then(|s| strings.get(&s).cloned()).unwrap_or_else(|| label.clone());
        out.push(WeaponDef {
            name,
            label,
            display,
            magazine: w.attr(H_MAGAZINE).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0),
            weapon_type: w.attr(h("weapon-type")).and_then(|v| v.as_i64()).unwrap_or(0),
            archetype: find(h("mesh-name")).and_then(|v| v.as_hash()).unwrap_or(0),
            rate: f32_of(Some(&w), H_RATE, 2.0),
            ammo: w.attr(h("ammo-count")).and_then(|v| v.as_i64()).unwrap_or(0),
            fire_sounds: hashes(w, H_FIRE_SOUNDS),
            bullet_speed: f32_of(bullet, H_BULLET_SPEED, 120.0),
            range: f32_of(bullet, h("range"), 75.0),
            muzzles: match all.iter().find(|e| e.name == H_MUZZLE_REF).filter(|e| e.attr(H_MUZZLE_REF_NAME).is_some()) {
                Some(e) => hashes(e, H_MUZZLE_REF_NAME),
                None => vec![MUZZLE],
            },
            pickup_sound: find(h("pickup-sound")).and_then(|v| v.as_hash()).unwrap_or(0),
            use_sound: find(H_USE_SOUND).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0),
            icon: find(H_HUD_ICON).and_then(|v| v.as_hash()).unwrap_or(0),
            icon_size: all.iter().find(|e| e.attr(H_HUD_ICON).is_some())
                .map_or([0.0; 2], |e| [f32_of(Some(e), H_ICON_WIDTH, 0.0), f32_of(Some(e), H_ICON_HEIGHT, 0.0)]),
            reload_time: f32_of(Some(&w), h("reload-time"), 0.0),
            reload_sound: hashes(w, H_RELOAD_SOUND).first().copied().unwrap_or(0),
            empty_sound: hashes(w, H_EMPTY_SOUND).first().copied().filter(|&x| x != h("")).unwrap_or(0),
            ammo_regen: f32_of(Some(&w), H_AMMO_REGEN, 0.0),
            fuse: f32_of(Some(&w), h("timer"), 0.0),
            mass: f32_of(all.iter().find(|e| e.name != h("bullet") && e.attr(h("mesh-name")).is_some() && e.attr(H_MASS).is_some()), H_MASS, 1.0),
            projectile: w.attr(H_PROJECTILE).and_then(|v| v.as_hash()).unwrap_or(0),
            reticle: w.attr(h("reticule-prefix")).and_then(|v| v.as_hash()).unwrap_or(0),
            arm_sound: find(H_EVENT_SOUND).and_then(|v| v.as_hash()).unwrap_or(0),
            object_sound: find(h("sound-name")).and_then(|v| v.as_hash()).unwrap_or(0),
            impact_sound: bullet.and_then(|b| b.attr(H_IMPACT_SOUND)).and_then(|v| v.as_hash()).unwrap_or(0),
            blast_radius: f32_of(all.iter().find(|e| e.name == h("Damage")), h("radius"), 0.0),
            damage: f32_of(all.iter().find(|e| e.name == h("Damage")), h("max"), 0.0),
            damage_min: f32_of(all.iter().find(|e| e.name == h("Damage")), h("min"), 0.0),
            zoom: f32_of(Some(&w), 0xEFCE_7F77, 0.0),
            ammo_type: w.attr(h("ammo-type")).and_then(|v| v.as_i64()).unwrap_or(1),
            flight_effect: bullet.and_then(|b| b.attr(h("effect-name"))).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0),
            hit_effect: bullet.and_then(|b| b.attr(H_HIT_EFFECT)).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0),
            damage_type: all.iter().find(|e| e.name == h("Damage")).and_then(|e| e.attr(h("damage-type"))).and_then(|v| v.ints().first().copied()).unwrap_or(0),
            damage_time: f32_of(all.iter().find(|e| e.name == h("Damage")), H_DAMAGE_TIME, 0.0),
            blast_effect: bullet.and_then(|b| b.attr(H_BULLET_EFFECT)).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0),
            decal: bullet.and_then(|b| b.attr(H_BULLET_DECAL)).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0),
            function_type: find(h("function-type")).and_then(|v| v.ints().first().copied()).unwrap_or(0),
            group_type: find(h("group-type")).and_then(|v| v.ints().first().copied()).unwrap_or(0),
            item_index: find(0xE5F5_1266).and_then(|v| v.ints().first().copied()).unwrap_or(0),
            use_type: find(H_USE_TYPE).and_then(|v| v.ints().first().copied()).unwrap_or(0),
            stack_limit: find(h("stack-limit")).and_then(|v| v.ints().first().copied()).unwrap_or(0),
            pickup_amount: find(h("pickup-amount")).and_then(|v| v.ints().first().copied()).unwrap_or(0),
            attached_effect: all.iter().find(|e| e.name == H_ATTACHED_EFFECTS)
                .and_then(|a| a.children.first()).and_then(|e| e.attr(h("effect-name"))).and_then(|v| v.as_hash())
                .filter(|&x| x != h("")).unwrap_or(0),
            proximity_radius: find(H_PROXIMITY_RADIUS).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(0.0),
            seek_radius: find(H_SEEK_RADIUS).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(0.0),
            shots: shot_data(w, bullet),
            blast_core: all.iter().find(|e| e.name == h("Damage")).and_then(|e| e.attr(0x011C_B154)).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
            mesh_bullet: bullet.and_then(|b| mesh_bullet(b)),
            lock_box: f32_of(Some(&w), H_LOCK_BOX, 0.0),
            bullet_after: f32_of(bullet, 0xF0A5_6297, 0.0),
            mirv_mode: bullet.and_then(|b| b.children.iter().find(|c| c.name == h("mirv"))).and_then(|m| m.attr(0x11F5_15C5))
                .and_then(|v| v.as_i64().or(v.as_f32().map(|f| f as i64))).unwrap_or(0),
            no_gravity: find(0x11E7_D864).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
            push: f32_of(bullet, 0xE39B_994B, 0.0),
            noise_factor: f32_of(Some(&w), H_NOISE_FACTOR, 0.0),
        });
    }
    out
}

/// `MeshBullet` of a `<bullet>`: bullet-type 2 with a projectile object (mesh-name), else None.
fn mesh_bullet(b: &Element) -> Option<MeshBullet> {
    if b.attr(h("bullet-type")).and_then(|v| v.as_i64().or(v.ints().first().copied())) != Some(2) {
        return None;
    }
    let object = b.attr(h("mesh-name")).and_then(|v| v.as_hash()).filter(|&x| x != 0 && x != h(""))?;
    let num = |e: &Element, a: u32| e.attr(a).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(0.0);
    let flag = |a: u32| b.attr(a).and_then(|v| v.as_i64()).is_some_and(|v| v != 0);
    let mirv = b.children.iter().find(|c| c.name == h("mirv"));
    Some(MeshBullet {
        object,
        radius: num(b, h("radius")),
        homes: flag(0x07CD_F040),
        straight: num(b, 0xEA53_27E6),
        seeks: flag(0xF69B_7D4C),
        after: num(b, 0xF0A5_6297),
        explode_at_end: flag(0x0976_A9DC),
        steady: flag(0x0B03_ECE5),
        fuse: flag(0x0BAF_BD6F),
        mirv_count: mirv.map_or(0, |m| num(m, 0xFE04_300D) as i64),
        mirv_mode: mirv.map_or(0, |m| num(m, 0x11F5_15C5) as i64),
        mirv_object: mirv.and_then(|m| m.attr(0xE8EB_D6E0)).and_then(|v| v.as_hash()).filter(|&x| x != h("")).unwrap_or(0),
        spread: mirv.map_or([0.0; 2], |m| [num(m, h("spread-min")), num(m, h("spread-max"))]),
    })
}

/// HARDPOINT children of an archetype.
pub fn parse_hardpoints(arch: &Element) -> HashMap<u32, Hardpoint> {
    let mut out = HashMap::new();
    for hp in arch.walk().into_iter().filter(|e| e.name == h("HARDPOINT")) {
        let Some(name) = hp.attr(h("name")).and_then(|v| v.as_hash()) else { continue };
        let floats = |n: &str| hp.child(h(n)).and_then(|e| e.text.as_ref()).map(|t| t.floats()).unwrap_or_default();
        let (p, q) = (floats("point"), floats("ORIENTATION"));
        if p.len() < 3 || q.len() < 4 {
            continue;
        }
        out.entry(name).or_insert(Hardpoint {
            point: Vec3::new(p[0], p[1], p[2]),
            rot: Quat::from_xyzw(q[1], q[2], q[3], q[0]).normalize(),     // stored w x y z
        });
    }
    out
}

pub struct WeaponPart {
    /// part-name (0 for a single-part model); animation targets name parts
    pub name: u32,
    /// its collision surface (Game::collision), in the part's frame
    pub physics: Option<u32>,
    pub geosets: Vec<Geoset>,
    /// position and orientation in the weapon's (or compound object's) frame, the part placed
    /// through its whole chain of joints with every joint at rest (`WeaponModel::chained`, which
    /// `WeaponModel::load` applies: FUN_00234f90 per joint, parents first, FUN_002368d0)
    pub offset: Vec3,
    pub rotation: Quat,
    /// spinning parts (minigun barrel): axis in the part's frame
    pub spin_axis: Option<Vec3>,
    /// sliding parts (door leaves: joint type h_fd8f670c): the direction they open, in the
    /// compound's frame
    pub slide_axis: Option<Vec3>,
    /// its joint to the part it hangs from, as the archetype gives it (None for the root part and
    /// a model of one part)
    pub joint: Option<PartJoint>,
    /// its archetype's own bounding sphere in the part's frame (centre, radius: `Game::
    /// archetype_sphere`, the h_e99750a9 point and the h_1ab09530 radius), None without a radius:
    /// the mesh bound FUN_00236670 starts the part's scene node from (`WeaponModel::sphere`)
    pub sphere: Option<(Vec3, f32)>,
}

/// A part's joint: `<h_151ace78 parent-part child-part><h_002cbac5 Type>` with its
/// `parent-point`, `child-point`, `ORIENTATION` (w x y z), `axis` and limits (the joint record's
/// +0, +4, +0x10, +0x1c, +0x2c and its +0x3c pair: parsers FUN_0023e3e0 and FUN_0023e3a0).
/// FUN_00234f90 places the part from these by the joint's type and the joint's value, which a
/// clip's channel sets (FUN_00234dc0); level_scene.rs `Leaf` moves door leaves so.
#[derive(Clone, Copy, Debug)]
pub struct PartJoint {
    /// the joint type: SLIDING_JOINT, TRANSFORM_JOINT, HINGE_JOINT, the fixed h_0fb850ce ...
    pub kind: u32,
    /// the part it hangs from (h("root") for the compound's root part)
    pub parent: u32,
    pub parent_point: Vec3,
    pub child_point: Vec3,
    pub orientation: Quat,
    /// as written (a sliding or hinge joint's direction, in the parent part's frame)
    pub axis: Vec3,
    /// the range FUN_00234dc0 clamps a sliding or hinge joint's value to; the whole float range
    /// for a joint without `<h_fab3703e>`
    pub limits: (f32, f32),
}

/// Joint type of a sliding (prismatic) joint: door and gate leaves.
pub const SLIDING_JOINT: u32 = 0xFD8F_670C;
/// Joint type of a transform joint: a clip's transform channel (DT_XFORM) sets the part's
/// translation and rotation (FUN_00234f90's 0xf35d5b3c; FUN_002340f0 lets only that data type
/// play on it). The Shrike doors' segments, m05's and m08's doors, m01's hatches.
pub const TRANSFORM_JOINT: u32 = 0xF35D_5B3C;
/// Joint type of a hinge: a clip's angle channel (character.rs `DT_ANGLE`, radians) turns the
/// part about the joint's axis at its parent-point (FUN_00234f90's 0xe94eb66a). e10's door
/// h_1e50b5e0, the fans of e05 and e40; the turrets' turning top and gun (#475).
pub const HINGE_JOINT: u32 = 0xE94E_B66A;
/// Joint type of a fixed joint (FUN_00234f90's 0x0fb850ce): the part sits at its child-point in
/// its parent part's frame, turned by the joint's ORIENTATION after the parent's turn; the
/// parent-point isn't read (0x235302-0x235392: the ORIENTATION's matrix after the parent's, then
/// FUN_00234cd0 on the child-point at +0x10). A turret's barrels on its gun.
pub const FIXED_JOINT: u32 = 0x0FB8_50CE;
/// Joint type of a quaternion joint (FUN_00234f90's 0x1b0dc6c7, branch 0x2350b9): a ball joint
/// whose value is a rotation, taken after the ORIENTATION, with the part at its parent-point in
/// the parent's frame (the tail's point is joint+4, 0x2352fa: the child-point isn't read). The 31
/// skeleton compounds of the levels' data hang their parts so (1529 of the 2469 joints of the 225
/// compounds the levels' object files define, counted once each): the character types' own
/// archetypes (brutus's h_1f1ff7c1, flint's h_160a1622, hawk's h_1d5f6584, the enemies') of 25 to
/// 127 parts, none of which has a mesh, so nothing of them is drawn where a level places a
/// `<character-object>` of the type.
pub const QUATERNION_JOINT: u32 = 0x1B0D_C6C7;
/// Joint type of a vector joint (FUN_00234f90's 0xe3be168e, branch 0x234ff3): the ORIENTATION
/// with the part at its child-point plus the joint's value, a vector, in the parent's frame
/// (0x23508f-0x2350b4: [+0x48..] + [+0x10..], then the tail's FUN_00234cd0). 75 joints of five of
/// the same skeleton compounds.
pub const VECTOR_JOINT: u32 = 0xE3BE_168E;

pub struct WeaponModel {
    pub parts: Vec<WeaponPart>,
    pub hardpoints: HashMap<u32, Hardpoint>,
}

impl WeaponModel {
    /// A model's parts, each placed through its whole chain of joints with every joint at rest
    /// (`chained`). Every part hangs from the part its joint names, as the game builds a compound
    /// (FUN_0025f3b0 makes a scene node per part and FUN_00236420 joins a joint's child node to
    /// its parent's), so a part on a part that is itself on a joint sits where its parent puts it:
    /// the human turret's barrels on its gun on its turning top (#475), m09_b's AA gun's body and
    /// its gun on its turning mount, m08_b's dish's skin and struts on its ribs (#483).
    pub fn load(game: &Game, archetype: u32) -> Result<Self, String> {
        let (arch, _) = game.archetype(archetype).ok_or_else(|| format!("weapon archetype h_{archetype:08x} not found"))?;
        let mut hardpoints = parse_hardpoints(arch);
        let mut parts = vec![];
        let part_list = part_list(arch);
        if part_list.is_empty() {
            parts.push(WeaponPart { name: 0, physics: game.archetype_physics(archetype), geosets: meshes(game, arch)?, offset: Vec3::ZERO, rotation: Quat::IDENTITY, spin_axis: None,
                                    slide_axis: None, joint: None, sphere: game.archetype_sphere(archetype) });
        } else {
            for (part, part_arch) in part_list {
                let Some((pa, _)) = game.archetype(part_arch) else { continue };
                for (k, v) in parse_hardpoints(pa) {
                    hardpoints.entry(k).or_insert(v);
                }
                // the joint to the parent part; the part's place is the chain's (below)
                let joint = part_joint(arch, part);
                let (spin_axis, slide_axis) = match &joint {
                    Some(j) if j.axis.length_squared() > 0.5 => {
                        if j.kind == SLIDING_JOINT { (None, Some(j.orientation * j.axis.normalize())) } else { (Some(j.axis.normalize()), None) }
                    }
                    _ => (None, None),
                };
                parts.push(WeaponPart { name: part, physics: game.archetype_physics(part_arch), geosets: meshes(game, pa)?, offset: Vec3::ZERO, rotation: Quat::IDENTITY,
                                        spin_axis, slide_axis, joint, sphere: game.archetype_sphere(part_arch) });
            }
        }
        Ok(WeaponModel { parts, hardpoints }.chained())
    }

    /// The model with each part placed through its whole chain of joints at rest (`chain_pose`
    /// with every joint's value 0: FUN_00235c00 gives a new joint a zero value). `load` does it
    /// to every model it reads.
    ///
    /// `load` used to place each part one level deep, at its joint's parent-point + child-point
    /// in the model's frame whatever the part it hung from. That is the chain's answer where the
    /// joint hangs from the root part, as every joint of the 225 compounds the levels' object
    /// files define does but those of 35 of them (a fixed or a transform joint's parent-point is
    /// 0, a hinge's child-point is 0 and its limits take in 0, a sliding joint's child-point is
    /// 0), so the doors, gates, building sets and weapons are placed as they were. The 35 are the
    /// 31 skeletons (quaternion and vector joints, no meshes: nothing to see move) and four
    /// others, which moved:
    /// - the human turret h_ee8ee849 (#475) hangs its twin barrels h_087442f6 from its gun
    ///   h_1975f964 (a fixed joint, child-point 0 -1 0) and the gun from its turning top (a hinge,
    ///   parent-point 0 1 0), so they were put 1 m low, inside the base; the Shrike turret
    ///   h_0d80116a's barrels h_137d134c 0.86 m low and 0.26 m back. Chained, their tips are at the
    ///   gun's two muzzle hardpoints;
    /// - m09_b's AA gun h_0849d1d8 (#483) hangs its body h_087442f6 (a fixed joint at 0 0
    ///   -5.36) and its gun h_e93910c4 (a transform joint at 0.006 38.36 -9.09) from its turning
    ///   mount h_035d0477 (a hinge at 0 0 5.36 on the base), so both were put 5.36 m too far along
    ///   -z: the body, whose mesh is made at the model's origin, is there chained;
    /// - m08_b's dish h_0f478d1c (#483) hangs its skin and struts h_ec5d3ae0 from its ribs
    ///   h_e44f5a30 (a transform joint at 0 17.03 0 on the root; the skin's fixed joint has the
    ///   child-point 0 -17.03 0), so the skin and struts were put 17 m low.
    pub fn chained(mut self) -> Self {
        let pose = self.chain_pose(|_| 0.0);
        for (p, (offset, rotation)) in self.parts.iter_mut().zip(pose) {
            p.offset = offset;
            p.rotation = rotation;
        }
        self
    }

    /// Each part's parent part, as an index into `parts` (`part_parents`): None for the root part
    /// (no joint) and for a part whose parent isn't in the model, which hang from the model's
    /// frame.
    pub fn parents(&self) -> Vec<Option<usize>> {
        part_parents(&self.parts.iter().map(|p| (p.name, p.joint)).collect::<Vec<_>>())
    }

    /// Whether each part hangs from the model's frame (`parts_on_root`, in `parts`' order).
    pub fn on_root(&self) -> Vec<bool> {
        parts_on_root(&self.parts.iter().map(|p| (p.name, p.joint)).collect::<Vec<_>>())
    }

    /// Each part's place in its parent part's frame (in `parts`' order; in the model's frame for
    /// a part `parents` gives none) with its joint set to `value` of its part's name: `joint_place`
    /// of its joint, the identity for a part without one.
    pub fn local_poses(&self, value: impl Fn(u32) -> f32) -> Vec<(Vec3, Quat)> {
        self.parts.iter().map(|p| p.joint.map_or((Vec3::ZERO, Quat::IDENTITY), |j| joint_place(&j, value(p.name)))).collect()
    }

    /// Each part's place in the model's frame (in `parts`' order) with its joint set to `value`
    /// of its part's name: its place in its parent's frame (`local_poses`, FUN_00234f90 by the
    /// joint's type) taken up the chain of parents to the root part, each parent's place before
    /// its child's as FUN_002368d0 updates the tree (`parents`).
    pub fn chain_pose(&self, value: impl Fn(u32) -> f32) -> Vec<(Vec3, Quat)> {
        let local = self.local_poses(value);
        let parent = self.parents();
        (0..self.parts.len()).map(|i| {
            // (up the chain, a part's own place first; `parents` has no loops)
            let (mut t, mut r) = local[i];
            let mut at = parent[i];
            while let Some(k) = at {
                let (pt, pr) = local[k];
                t = pt + pr * t;
                r = pr * r;
                at = parent[k];
            }
            (t, r)
        }).collect()
    }

    /// The model's bounding sphere (centre in the model's frame, radius) with its parts at
    /// `pose` (`chain_pose`): FUN_00236670 over the model's scene nodes, each node's sphere its
    /// part's own (`WeaponPart::sphere`) grown by FUN_002364a0 (character.rs `sphere_union`) round
    /// each of its child parts' spheres in turn. Children are taken in the parts' order (the
    /// node's child list +0x4c..+0x50 is in the order they were attached, not traced; the
    /// turrets' trees come out the same in the joints' order). A part without a sphere adds none
    /// of its own. None when no part has one. The turret's lock aim point is its centre
    /// (0x15a280, play_reticle.rs).
    pub fn sphere(&self, pose: &[(Vec3, Quat)]) -> Option<(Vec3, f32)> {
        let root = self.parts.iter().position(|p| p.joint.is_none())?;
        self.node_sphere(root, pose, 0)
    }

    /// Part `i`'s scene node's sphere in the model's frame (see `sphere`); `depth` stops a loop.
    fn node_sphere(&self, i: usize, pose: &[(Vec3, Quat)], depth: usize) -> Option<(Vec3, f32)> {
        let p = &self.parts[i];
        let &(t, r) = pose.get(i)?;
        let mut acc = p.sphere.map(|(c, radius)| (t + r * c, radius));
        if depth > self.parts.len() {
            return acc;
        }
        for (k, child) in self.parts.iter().enumerate() {
            if k == i || child.joint.is_none_or(|j| j.parent != p.name) {
                continue;
            }
            if let Some(s) = self.node_sphere(k, pose, depth + 1) {
                acc = Some(acc.map_or(s, |a| super::character::sphere_union(a, s)));
            }
        }
        acc
    }

    /// A compound archetype's parts as `load` lists them, each with its joint, without reading
    /// their meshes: what moves when its clips play (level_scene.rs `animated_parts`). Empty for
    /// a model of one part.
    pub fn joints(game: &Game, archetype: u32) -> Vec<(u32, Option<PartJoint>)> {
        let Some((arch, _)) = game.archetype(archetype) else { return vec![] };
        part_list(arch).into_iter().filter(|&(_, pa)| game.archetype(pa).is_some()).map(|(part, _)| (part, part_joint(arch, part))).collect()
    }
}

/// Each part's parent part, as an index into `parts` (name, joint: `WeaponModel::joints` lists
/// them so): the part the part's joint names (FUN_00236420 joins the joint's child node to its
/// parent's). None for a part without a joint (the root part), for one whose parent isn't among
/// `parts` ("root" is the first part's own name) and for one that names itself. A loop of joints,
/// which none of the data has, would put a part under itself: the first part of a loop in the
/// list is cut from its parent, so the others stay under it and every chain ends.
pub fn part_parents(parts: &[(u32, Option<PartJoint>)]) -> Vec<Option<usize>> {
    let mut parent: Vec<Option<usize>> = parts.iter().enumerate()
        .map(|(i, (_, j))| j.and_then(|j| parts.iter().position(|(name, _)| *name == j.parent)).filter(|&k| k != i)).collect();
    for i in 0..parts.len() {
        let mut at = parent[i];
        // (a chain longer than the list that doesn't come back to `i` runs into another loop, cut
        // when the walk gets to one of its parts)
        for _ in 0..parts.len() {
            match at {
                Some(k) if k == i => {
                    parent[i] = None;
                    break;
                }
                Some(k) => at = parent[k],
                None => break,
            }
        }
    }
    parent
}

/// Whether each part hangs from the model's frame, in `parts`' order (name, joint: `part_parents`'
/// input): it is the root part (the one without a joint), or its parent is, or its parent isn't
/// among `parts`. The others hang from a part that is itself on a joint: m09_b's AA gun's body and
/// gun on its mount, m08_b's dish's skin and struts on its ribs (#483). A clip's channel places a
/// part in its parent's frame (`Animated::pose`, and a sliding part's axis is in it too), which is
/// the model's frame for the first kind only: a door's leaves are among those (arena.rs
/// `leaf_parts`, level_scene.rs `spawn_level`'s flat spawn). The AA gun's gun, whose clip
/// m09_b's anim-trigger plays, hangs from the mount: a part a clip moves that isn't on the root.
pub fn parts_on_root(parts: &[(u32, Option<PartJoint>)]) -> Vec<bool> {
    part_parents(parts).iter().map(|p| p.map_or(true, |k| parts[k].1.is_none())).collect()
}

/// Where joint `j` puts its part in its parent part's frame with the joint's value `v`
/// (`WeaponModel::local_poses`, FUN_00234f90 by the joint's type; a clip's channel sets the value,
/// `Animated::pose`):
/// - a hinge (`HINGE_JOINT`): turned by the value (radians, clamped to the joint's limits as
///   FUN_00234dc0 keeps it) about its axis after its ORIENTATION, its child-point on its
///   parent-point;
/// - a fixed joint (`FIXED_JOINT`): at its child-point, turned by its ORIENTATION;
/// - a transform joint (`TRANSFORM_JOINT`) and a vector joint (`VECTOR_JOINT`) at rest, their
///   value a zero translation: at their child-point, turned by their ORIENTATION (the channel's
///   translation and rotation add to both);
/// - a quaternion joint (`QUATERNION_JOINT`) at rest, its value the identity: at its parent-point,
///   turned by its ORIENTATION;
/// - a sliding joint (`SLIDING_JOINT`): its child-point on its parent-point, turned by its
///   ORIENTATION, at its zero value (FUN_00234f90 adds the value along the axis: nothing here
///   slides a joint through this, the doors slide their leaves through `Leaf`);
/// - any other type: the demo's fallback, parent-point + child-point (as `load` once placed every
///   part). FUN_00234f90 doesn't place such a node: it returns 0 at 0x235626 without writing the
///   node's place. None of the data's joints is of another type.
pub fn joint_place(j: &PartJoint, v: f32) -> (Vec3, Quat) {
    match j.kind {
        HINGE_JOINT => {
            // (up to the min, then down to the max, as FUN_00234dc0 takes them; FUN_0001fc70
            // divides by the axis' length: a hinge without one doesn't turn)
            let angle = v.max(j.limits.0).min(j.limits.1);
            let turn = j.axis.try_normalize().map_or(Quat::IDENTITY, |axis| Quat::from_axis_angle(axis, angle));
            let rotation = turn * j.orientation;
            (j.parent_point - rotation * j.child_point, rotation)
        }
        FIXED_JOINT | TRANSFORM_JOINT | VECTOR_JOINT => (j.child_point, j.orientation),
        QUATERNION_JOINT => (j.parent_point, j.orientation),
        SLIDING_JOINT => (j.parent_point - j.orientation * j.child_point, j.orientation),
        // (the demo's fallback: the game leaves the node unplaced)
        _ => (j.parent_point + j.child_point, j.orientation),
    }
}

/// The names of every hardpoint in an object's model: the archetype's own and, for a compound, its
/// parts' (`WeaponModel::load` gathers them so). A placed object's `<parent Type="2">` link finds
/// its `<HARDPOINT name>` among these (FUN_00236e00 over the model's node table, from
/// FUN_0015ed30; #327). None when the archetype isn't in the game's object libraries.
pub fn hardpoint_names(game: &Game, archetype: u32) -> Option<std::collections::HashSet<u32>> {
    let (arch, _) = game.archetype(archetype)?;
    let mut names: std::collections::HashSet<u32> = parse_hardpoints(arch).into_keys().collect();
    for (_, part_arch) in part_list(arch) {
        if let Some((pa, _)) = game.archetype(part_arch) {
            names.extend(parse_hardpoints(pa).into_keys());
        }
    }
    Some(names)
}

/// The part of compound `archetype` whose own archetype has the hardpoint `name` (its part name):
/// `WeaponModel::load` keeps a part's hardpoints in that part's frame, the compound's own first
/// and then the parts' in order, and this finds the same one. None for a hardpoint of the
/// compound's own archetype (the model's frame), or one the model hasn't got. A turret's muzzles
/// are its gun's (the human turret's h_f9eed613 and h_e2e787a9 on part h_1975f964, archetype
/// h_063d3f59: `objects-e05.xml`), which turns on the pitch hinge (#476, play_turrets.rs).
pub fn hardpoint_part(game: &Game, archetype: u32, name: u32) -> Option<u32> {
    let (arch, _) = game.archetype(archetype)?;
    if parse_hardpoints(arch).contains_key(&name) {
        return None;
    }
    part_list(arch).into_iter().find(|&(_, pa)| game.archetype(pa).is_some_and(|(e, _)| parse_hardpoints(e).contains_key(&name))).map(|(part, _)| part)
}

/// A compound archetype's parts (`<h_e487418a><PART part-name archetype-name>`): (part name,
/// its archetype). Empty for a model of one part.
fn part_list(arch: &Element) -> Vec<(u32, u32)> {
    arch.child(H_PARTS).map(|p| p.children_named(h("PART"))
        .map(|e| (e.attr(h("part-name")).map(part_hash).unwrap_or(0), e.attr(h("archetype-name")).and_then(|v| v.as_hash()).unwrap_or(0)))
        .collect()).unwrap_or_default()
}

/// Part `part`'s joint in compound `arch` (`PartJoint`; the joint whose child-part it is), None
/// without one (the root part) or with an empty one.
fn part_joint(arch: &Element, part: u32) -> Option<PartJoint> {
    let joint = arch.walk().into_iter().filter(|e| e.name == H_JOINT).find(|j| j.attr(h("child-part")).map(part_hash) == Some(part))?;
    let d = joint.children.first()?;
    let v = |n: &str| d.child(h(n)).and_then(|e| e.text.as_ref()).map(|t| t.floats())
        .filter(|f| f.len() >= 3).map(|f| Vec3::new(f[0], f[1], f[2])).unwrap_or(Vec3::ZERO);
    let orientation = d.child(h("ORIENTATION")).and_then(|e| e.text.as_ref()).map(|t| t.floats()).filter(|q| q.len() >= 4)
        .map_or(Quat::IDENTITY, |q| Quat::from_xyzw(q[1], q[2], q[3], q[0]).normalize());
    let num = |l: &Element, k: &str| l.attr(h(k)).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
    let limits = d.child(H_JOINT_LIMITS).map_or((f32::MIN, f32::MAX), |l| (num(l, "min").unwrap_or(f32::MIN), num(l, "max").unwrap_or(f32::MAX)));
    Some(PartJoint {
        kind: d.attr(h("Type")).and_then(|t| t.as_hash()).unwrap_or(0),
        parent: joint.attr(h("parent-part")).map(part_hash).unwrap_or(0),
        parent_point: v("parent-point"),
        child_point: v("child-point"),
        orientation,
        axis: v("axis"),
        limits,
    })
}

/// part-name values are hashes, except the literal "root"
fn part_hash(v: &Value) -> u32 {
    v.as_hash().or_else(|| v.as_str().map(h)).unwrap_or(0)
}

/// Geosets of the mesh the game draws of an archetype up close (`close_up_mesh`).
fn meshes(game: &Game, arch: &Element) -> Result<Vec<Geoset>, String> {
    let Some(best) = arch.child(H_MESHES).and_then(close_up_mesh) else { return Ok(vec![]) };
    mesh_geosets(game, best)
}

/// The mesh of an archetype's `<mesh>` list (h_ea783362) that the game draws up close: the first in
/// file order whose `lod-switch` (a float at +8 of the 12-byte mesh entry, parsed at 0x23f770) is at
/// or below 1. That is what FUN_00157e10 picks on every node of a model for its LOD value, which is 1
/// up close (FUN_00156050, from the level's `level-of-detail`; characters have their own copy,
/// 0x116a00). Most lists are 0.5 then 0, or 1 then 0, the detailed mesh first; three have two at 0
/// (the Sonic and Light grenades and m07_c's h_163fba02), so neither the lowest nor the highest switch
/// is the rule (#994: Reloaded took the least, cut to a whole number, so a list starting at 1 gave its
/// far-away mesh up close). A mesh without a switch counts as 0. None when the first such mesh has no
/// name or none is at or below 1 (the game then draws none; no list of the data is like that).
fn close_up_mesh(list: &Element) -> Option<u32> {
    let mesh = list.children_named(h("mesh")).find(|m| m.attr(h("lod-switch")).and_then(|v| v.as_f32()).unwrap_or(0.0) <= 1.0)?;
    mesh.attr(h("mesh-name")).and_then(|v| v.as_hash())
}

/// A `<geoset>`'s h_f89cd77d (its handler 0x23ef60, the record's +0x28): `Geoset::indoor`.
const H_GEOSET_INDOOR: u32 = 0xF89C_D77D;

/// Geosets of a mesh (objects `<mesh name=...>`), e.g. a level's terrain or sky.
pub fn mesh_geosets(game: &Game, best: u32) -> Result<Vec<Geoset>, String> {
    let (mesh, ivd) = game.mesh(best).ok_or_else(|| format!("mesh h_{best:08x} not found"))?;
    let mut out = vec![];
    for g in mesh.walk().into_iter().filter(|e| e.name == h("geoset")) {
        let material = g.attr(h("material-name")).and_then(|v| v.as_hash()).unwrap_or(0);
        // lit by the indoor pair under LU_GEOSET (`Geoset::indoor`)
        let indoor = g.attr(H_GEOSET_INDOOR).and_then(|v| v.as_i64()).is_some_and(|v| v != 0);
        // one or more draw records; records over the same vertex buffer (terrain patches) are
        // merged: each uses the buffer's first `n` vertices
        let mut merged: Option<(i64, Geoset)> = None;
        for rec in g.walk().into_iter().filter(|e| e.name == 0xFDE5_0E9F) {
            let vb = rec.attr(0x0CDF_FA25).and_then(|v| v.as_i64()).unwrap_or(-1);
            let mut part = read_geoset(rec, ivd, &[], material)?.0;
            part.indoor = indoor;
            match merged.as_mut() {
                Some((at, m)) if *at == vb => {
                    let new = std::mem::take(&mut part.indices);
                    if part.positions.len() > m.positions.len() {
                        part.indices = std::mem::take(&mut m.indices);
                        *m = part;
                    }
                    m.indices.extend(new);
                }
                _ => {
                    if let Some((_, m)) = merged.take() {
                        out.push(m);
                    }
                    merged = Some((vb, part));
                }
            }
        }
        out.extend(merged.map(|(_, m)| m));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `<weapon>` named `name` whose muzzle block is `muzzle` (None: no block).
    fn weapon(name: u32, muzzle: Option<Value>) -> Element {
        let base = Element { name: h("base"), attrs: vec![(h("name"), Value::Hash(name)), (h("object-type"), Value::Int(20))], children: vec![], text: None };
        let mut children = vec![base];
        if let Some(m) = muzzle {
            children.push(Element { name: H_MUZZLE_REF, attrs: vec![(H_MUZZLE_REF_NAME, m)], children: vec![], text: None });
        }
        Element { name: H_WEAPON, attrs: vec![], children, text: None }
    }

    /// Every name of the list is kept (#246: the turrets' second was dropped), "" is none, a
    /// weapon without the block has MUZZLE; the fire loop takes the muzzles in turn
    /// (FUN_0022f5e0) and a single one stays put.
    #[test]
    fn muzzles_in_turn() {
        let (a, b) = (0xF9EE_D613, 0xE2E7_87A9);
        let root = Element { name: 0, attrs: vec![], children: vec![
            weapon(1, Some(Value::List(vec![Value::Hash(a), Value::Hash(b)]))),
            weapon(2, Some(Value::Hash(MUZZLE))),
            weapon(3, Some(Value::Hash(0))),
            weapon(4, None),
        ], text: None };
        let defs = parse_weapons(&root, &HashMap::new());
        let of = |n: u32| defs.iter().find(|d| d.name == n).unwrap();
        assert_eq!(of(1).muzzles, vec![a, b]);
        assert_eq!(of(1).muzzle(), a);
        assert_eq!((of(1).next_muzzle(0), of(1).next_muzzle(1)), (1, 0));
        assert_eq!(of(2).muzzles, vec![MUZZLE]);
        assert_eq!(of(2).next_muzzle(0), 0);
        assert!(of(3).muzzles.is_empty());
        assert_eq!(of(3).muzzle(), 0);
        assert_eq!(of(4).muzzles, vec![MUZZLE]);
    }

    /// A turret's entry (e05's h_13e090b2, objecttypes `<turret>`) has its weapon's own attributes
    /// on its first `<base>`: the rate 4, the scoped rate 12, the effect rate 4 and the muzzle
    /// effect h_fa4e6419 come from there (#477; read off the entry they fell to the defaults, 2 a
    /// second and no effect), the accuracy and the bullet from below it as for any weapon.
    #[test]
    fn a_turret_weapon_reads_its_own_base() {
        let el = |name: u32, attrs: Vec<(u32, Value)>, children: Vec<Element>| Element { name, attrs, children, text: None };
        let named = el(h("base"), vec![(h("name"), Value::Hash(0x13E0_90B2)), (h("object-type"), Value::Int(29))], vec![]);
        let accuracy = el(0xFB32_7295, vec![(h("min"), Value::Int(0)), (h("max"), Value::Int(90)), (0x01AF_2634, Value::Int(100))], vec![]);
        let bullet = el(h("bullet"), vec![(H_BULLET_SPEED, Value::Int(100)), (h("range"), Value::Int(100))], vec![]);
        let own = el(h("base"), vec![(h("weapon-type"), Value::Int(2)), (H_RATE, Value::Int(4)), (0x019C_314A, Value::Int(12)),
                                     (0xE60E_2074, Value::Int(4)), (h("ammo-count"), Value::Int(-1)), (0xFD88_830D, Value::Hash(0xFA4E_6419))],
                     vec![el(h("base"), vec![], vec![named]), accuracy, bullet]);
        let entry = el(H_WEAPON, vec![(h("alignment-type"), Value::Int(1))], vec![own]);
        let root = el(0, vec![], vec![el(h("turret"), vec![], vec![entry])]);
        let defs = parse_weapons(&root, &HashMap::new());
        assert_eq!(defs.len(), 1);
        let d = &defs[0];
        assert_eq!((d.name, d.weapon_type, d.ammo, d.rate), (0x13E0_90B2, 2, -1, 4.0));
        assert_eq!((d.shots.scoped_rate, d.shots.effect_rate, d.shots.muzzle_effect), (12.0, 4.0, 0xFA4E_6419));
        assert_eq!((d.shots.accuracy[1], d.shots.accuracy[2], d.bullet_speed, d.range), (90.0, 100.0, 100.0, 100.0));
    }

    /// The human turret h_ee8ee849's joints as objects-e05 has them (#475): its turning top
    /// h_e9f6788d on a hinge about y on the root, its gun h_1975f964 on a hinge about x at 0 1 0
    /// on the top (limits -0.34558..0.40718), its barrels h_087442f6 on a fixed joint at 0 -1 0 on
    /// the gun; each part's own sphere as its archetype gives it.
    fn human_turret() -> WeaponModel {
        let joint = |kind, parent, parent_point: Vec3, child_point: Vec3, axis: Vec3, limits| PartJoint {
            kind, parent, parent_point, child_point, orientation: Quat::IDENTITY, axis, limits,
        };
        let part = |name, joint, sphere| WeaponPart { name, physics: None, geosets: vec![], offset: Vec3::ZERO, rotation: Quat::IDENTITY,
                                                     spin_axis: None, slide_axis: None, joint, sphere: Some(sphere) };
        let tau = std::f32::consts::TAU;
        WeaponModel { parts: vec![
            part(h("root"), None, (Vec3::new(0.0, 0.097609, 0.0), 0.678247)),
            part(0xE9F6_788D, Some(joint(HINGE_JOINT, h("root"), Vec3::ZERO, Vec3::ZERO, Vec3::Y, (-tau, tau))),
                 (Vec3::new(0.00609, 0.922423, -0.065968), 0.738179)),
            part(0x1975_F964, Some(joint(HINGE_JOINT, 0xE9F6_788D, Vec3::Y, Vec3::ZERO, Vec3::X, (-0.34558, 0.40718))),
                 (Vec3::new(-0.002014, 0.151006, 0.069774), 0.677356)),
            part(0x0874_42F6, Some(joint(FIXED_JOINT, 0x1975_F964, Vec3::ZERO, Vec3::new(0.0, -1.0, 0.0), Vec3::ZERO, (f32::MIN, f32::MAX))),
                 (Vec3::new(0.001295, 1.032925, 0.751089), 1.226611)),
        ], hardpoints: HashMap::new() }
    }

    /// FUN_00234f90 down the chain: at rest the barrels sit at the model's origin (where their
    /// mesh, made in the model's frame, belongs: one level deep it hung 1 m low), the gun at its
    /// pivot 1 m up; the gun's pitch turns the barrels about that pivot, the top's yaw both about
    /// y, and a pitch past the hinge's limit stops at it (FUN_00234dc0).
    #[test]
    fn a_turret_hangs_its_barrels_from_its_gun() {
        let m = human_turret().chained();
        let at = |i: usize| m.parts[i].offset;
        assert!(at(3).length() < 1e-6, "{:?}", at(3));
        assert!(at(2).distance(Vec3::Y) < 1e-6, "{:?}", at(2));
        let (yaw, pitch) = (std::f32::consts::FRAC_PI_2, 0.3f32);
        let pose = m.chain_pose(|n| match n { 0xE9F6_788D => yaw, 0x1975_F964 => pitch, _ => 0.0 });
        // the barrels' origin, turned 0.3 about x round the pivot and then a quarter turn about y
        let want = Quat::from_rotation_y(yaw) * (Vec3::Y + Quat::from_rotation_x(pitch) * Vec3::NEG_Y);
        assert!(pose[3].0.distance(want) < 1e-5, "{:?} {want:?}", pose[3].0);
        // (the same turn: f32's acos near 1 is too coarse for `angle_between` at this tolerance)
        let same = |a: Quat, b: Quat| a.dot(b).abs() > 1.0 - 1e-6;
        assert!(same(pose[3].1, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch)), "{:?}", pose[3].1);
        let stopped = m.chain_pose(|n| if n == 0x1975_F964 { 1.0 } else { 0.0 });
        assert!(same(stopped[2].1, Quat::from_rotation_x(0.40718)), "{:?}", stopped[2].1);
    }

    /// A part on `joint` of `parent` (the test models' joints: `kind` as the data names it, the
    /// ORIENTATION the identity unless given).
    fn on(kind: u32, parent: u32, parent_point: Vec3, child_point: Vec3, axis: Vec3, limits: (f32, f32)) -> PartJoint {
        PartJoint { kind, parent, parent_point, child_point, orientation: Quat::IDENTITY, axis, limits }
    }

    /// A model of parts `(name, joint)`, no meshes.
    fn model_of(parts: Vec<(u32, Option<PartJoint>)>) -> WeaponModel {
        let parts = parts.into_iter().map(|(name, joint)| WeaponPart { name, physics: None, geosets: vec![], offset: Vec3::ZERO, rotation: Quat::IDENTITY,
                                                                       spin_axis: None, slide_axis: None, joint, sphere: None }).collect();
        WeaponModel { parts, hardpoints: HashMap::new() }
    }

    /// m09_b's AA gun h_0849d1d8 as `objects-m09_b.xml` has it (#483): its turning mount
    /// h_035d0477 on a hinge about y at 0 0 5.358569 on the base (limits +-2 pi), its body
    /// h_087442f6 fixed at 0 0 -5.358569 on the mount and its gun h_e93910c4 on a transform joint
    /// at 0.006061 38.35849 -9.089235 on the mount.
    fn aa_gun() -> WeaponModel {
        let tau = std::f32::consts::TAU;
        model_of(vec![
            (h("root"), None),
            (0x035D_0477, Some(on(HINGE_JOINT, h("root"), Vec3::new(0.0, 0.0, 5.358569), Vec3::ZERO, Vec3::Y, (-tau, tau)))),
            (0xE939_10C4, Some(on(TRANSFORM_JOINT, 0x035D_0477, Vec3::ZERO, Vec3::new(0.006061, 38.35849, -9.089235), Vec3::ZERO, (f32::MIN, f32::MAX)))),
            (0x0874_42F6, Some(on(FIXED_JOINT, 0x035D_0477, Vec3::ZERO, Vec3::new(0.0, 0.0, -5.358569), Vec3::ZERO, (f32::MIN, f32::MAX)))),
        ])
    }

    /// m09_b's AA gun, placed through its chain (#483): the mount where its hinge puts it, the
    /// body back at the model's origin (where its mesh is made: the mount's child-point undoes
    /// the hinge's parent-point) and the gun 5.36 m in front of where one level deep put it; the
    /// mount's yaw turns the body and the gun about y round the hinge's point.
    #[test]
    fn an_aa_gun_hangs_its_body_and_gun_from_its_mount() {
        let m = aa_gun().chained();
        let at = |i: usize| m.parts[i].offset;
        assert!(at(1).distance(Vec3::new(0.0, 0.0, 5.358569)) < 1e-6, "{:?}", at(1));
        assert!(at(3).length() < 1e-5, "{:?}", at(3));
        assert!(at(2).distance(Vec3::new(0.006061, 38.35849, -3.730666)) < 1e-4, "{:?}", at(2));
        let yaw = 0.7f32;
        let pose = m.chain_pose(|n| if n == 0x035D_0477 { yaw } else { 0.0 });
        let turn = Quat::from_rotation_y(yaw);
        assert!(pose[3].0.distance(Vec3::new(0.0, 0.0, 5.358569) + turn * Vec3::new(0.0, 0.0, -5.358569)) < 1e-5, "{:?}", pose[3].0);
        assert!(pose[2].0.distance(Vec3::new(0.0, 0.0, 5.358569) + turn * Vec3::new(0.006061, 38.35849, -9.089235)) < 1e-4, "{:?}", pose[2].0);
        assert!(pose[2].1.dot(turn).abs() > 1.0 - 1e-6, "{:?}", pose[2].1);
    }

    /// m08_b's dish h_0f478d1c (#483): its ribs h_e44f5a30 on a transform joint at 0 17.03 0 on
    /// the root, its skin and struts h_ec5d3ae0 fixed at 0 -17.03 0 on them, which are back at the
    /// model's origin chained (they were 17 m low one level deep); a part on the root alone stays
    /// where its joint puts it.
    #[test]
    fn a_dishs_skin_hangs_from_its_ribs() {
        let any = (f32::MIN, f32::MAX);
        let m = model_of(vec![
            (h("root"), None),
            (0xE44F_5A30, Some(on(TRANSFORM_JOINT, h("root"), Vec3::ZERO, Vec3::new(0.0, 17.03, 0.0), Vec3::ZERO, any))),
            (0xEC5D_3AE0, Some(on(FIXED_JOINT, 0xE44F_5A30, Vec3::ZERO, Vec3::new(0.0, -17.03, 0.0), Vec3::ZERO, any))),
            (0x1B32_5A20, Some(on(FIXED_JOINT, h("root"), Vec3::ZERO, Vec3::new(0.0, 4.48, 0.0), Vec3::ZERO, any))),
        ]).chained();
        assert!(m.parts[1].offset.distance(Vec3::new(0.0, 17.03, 0.0)) < 1e-6);
        assert!(m.parts[2].offset.length() < 1e-5, "{:?}", m.parts[2].offset);
        assert!(m.parts[3].offset.distance(Vec3::new(0.0, 4.48, 0.0)) < 1e-6);
        assert_eq!(m.parents(), vec![None, Some(0), Some(1), Some(0)]);
    }

    /// A part hangs from the model's frame when it is the root part or its parent is
    /// (`parts_on_root`): the AA gun's mount is on the root part, its gun and body on the mount,
    /// which is on a joint (#483); a part whose parent isn't in the model hangs from the frame too.
    #[test]
    fn only_the_parts_on_the_root_part_hang_from_the_models_frame() {
        assert_eq!(aa_gun().on_root(), vec![true, true, false, false]);
        let mut orphan = aa_gun();
        orphan.parts.remove(0);
        // (no root part: the mount's parent isn't in the model, the gun and body are on the mount)
        assert_eq!(orphan.on_root(), vec![true, false, false]);
    }

    /// Where a joint hangs from the root part the chain's place is what `load` once gave it,
    /// parent-point + child-point turned by the ORIENTATION, for every joint of the data that does
    /// (the scan of the 225 compounds: a fixed or transform joint's parent-point is 0, a hinge's
    /// child-point 0 and its limits take in 0, a sliding joint's child-point 0), so the
    /// doors, gates and weapons weren't moved when `load` took up the chain (#483).
    #[test]
    fn a_joint_on_the_root_is_where_it_always_was() {
        let any = (f32::MIN, f32::MAX);
        let orientation = Quat::from_xyzw(0.0, 0.866025, 0.0, 0.5).normalize();
        let joints = [
            PartJoint { kind: FIXED_JOINT, parent: h("root"), parent_point: Vec3::ZERO, child_point: Vec3::new(29.0, 0.0, 1.0), orientation, axis: Vec3::ZERO, limits: any },
            PartJoint { kind: TRANSFORM_JOINT, parent: h("root"), parent_point: Vec3::ZERO, child_point: Vec3::new(0.0, 17.0, 0.0), orientation, axis: Vec3::ZERO, limits: any },
            PartJoint { kind: HINGE_JOINT, parent: h("root"), parent_point: Vec3::new(0.0, 0.5, 2.0), child_point: Vec3::ZERO, orientation, axis: Vec3::Y, limits: (-1.0, 1.0) },
            PartJoint { kind: SLIDING_JOINT, parent: h("root"), parent_point: Vec3::new(2.0, 0.0, 0.0), child_point: Vec3::ZERO, orientation, axis: Vec3::X, limits: (0.0, 4.0) },
        ];
        for j in joints {
            let m = model_of(vec![(h("root"), None), (7, Some(j))]).chained();
            let (offset, rotation) = (j.parent_point + j.child_point, j.orientation);
            assert!(m.parts[1].offset.distance(offset) < 1e-6 && m.parts[1].rotation.dot(rotation).abs() > 1.0 - 1e-6, "kind {:08x}: {:?}", j.kind, m.parts[1].offset);
        }
    }

    /// The quaternion joint (a skeleton's ball joint) at rest puts its part at its parent-point and
    /// the vector joint at its child-point, each turned by its ORIENTATION and under its parent's
    /// place (FUN_00234f90's 0x1b0dc6c7 and 0xe3be168e, #483).
    #[test]
    fn a_skeleton_hangs_its_parts_through_their_joints() {
        let any = (f32::MIN, f32::MAX);
        let m = model_of(vec![
            (h("root"), None),
            (1, Some(on(QUATERNION_JOINT, h("root"), Vec3::new(0.0, 1.0, 0.0), Vec3::new(9.0, 9.0, 9.0), Vec3::ZERO, any))),
            (2, Some(on(QUATERNION_JOINT, 1, Vec3::new(0.0, 0.5, 0.0), Vec3::new(9.0, 9.0, 9.0), Vec3::ZERO, any))),
            (3, Some(on(VECTOR_JOINT, 2, Vec3::new(9.0, 9.0, 9.0), Vec3::new(0.25, 0.0, 0.0), Vec3::ZERO, any))),
        ]).chained();
        assert!(m.parts[1].offset.distance(Vec3::new(0.0, 1.0, 0.0)) < 1e-6);
        assert!(m.parts[2].offset.distance(Vec3::new(0.0, 1.5, 0.0)) < 1e-6);
        assert!(m.parts[3].offset.distance(Vec3::new(0.25, 1.5, 0.0)) < 1e-6);
    }

    /// A loop of joints (none in the data) ends: the first part of it in the list hangs from the
    /// model's frame and the others under it; so does a part that names itself, and a part whose
    /// parent isn't in the model.
    #[test]
    fn a_loop_of_joints_is_cut() {
        let any = (f32::MIN, f32::MAX);
        let j = |parent| Some(on(FIXED_JOINT, parent, Vec3::ZERO, Vec3::X, Vec3::ZERO, any));
        let parts = vec![(h("root"), None), (1, j(2)), (2, j(3)), (3, j(1)), (4, j(4)), (5, j(99)), (6, j(2))];
        assert_eq!(part_parents(&parts), vec![None, None, Some(3), Some(1), None, None, Some(2)]);
        // (the chain's places finish: part 1 is 1 m out along x, part 3 under it 2 m, part 2 under that 3 m, part 6 4 m)
        let m = model_of(parts).chained();
        for (i, x) in [(1, 1.0), (3, 2.0), (2, 3.0), (6, 4.0)] {
            assert!(m.parts[i].offset.distance(Vec3::new(x, 0.0, 0.0)) < 1e-6, "part {i}: {:?}", m.parts[i].offset);
        }
    }

    /// FUN_00236670's sphere is grown up the tree, a node's own sphere round its children's in
    /// turn (FUN_002364a0): at rest the barrels' (1.23 m round a point 0.75 m in front) holds the
    /// gun's, and the top's and the base's spheres grow it.
    #[test]
    fn a_turret_sphere_is_the_union_up_its_tree() {
        let m = human_turret().chained();
        let pose: Vec<(Vec3, Quat)> = m.parts.iter().map(|p| (p.offset, p.rotation)).collect();
        let (c, r) = m.sphere(&pose).unwrap();
        let s = |i: usize| { let p = &m.parts[i]; let (c, r) = p.sphere.unwrap(); (p.offset + p.rotation * c, r) };
        use crate::bf::character::sphere_union;
        let want = sphere_union(s(0), sphere_union(s(1), sphere_union(s(2), s(3))));
        assert!(c.distance(want.0) < 1e-5 && (r - want.1).abs() < 1e-5, "{c:?} {r} {want:?}");
        // it holds every part's sphere
        for i in 0..4 {
            assert!(c.distance(s(i).0) + s(i).1 <= r + 1e-4, "part {i}");
        }
    }

    /// An archetype's `<mesh>` list: (mesh name, lod-switch; None: no attribute), in file order.
    fn mesh_list(meshes: &[(u32, Option<Value>)]) -> Element {
        let children = meshes.iter().map(|(name, switch)| {
            let mut attrs = vec![(h("mesh-name"), Value::Hash(*name))];
            attrs.extend(switch.clone().map(|s| (h("lod-switch"), s)));
            Element { name: h("mesh"), attrs, children: vec![], text: None }
        }).collect();
        Element { name: H_MESHES, attrs: vec![], children, text: None }
    }

    /// Up close the game draws the first mesh of a list at or below 1 (FUN_00157e10 for the value 1),
    /// not the least or the most switch: the lists of the data (1 then 0, 0.5 then 0, 0.99 0.75 0.01 0)
    /// and the three with two at 0 (their real mesh names, #994) all give the first; a mesh above 1 is
    /// passed over, one without a switch counts as 0, and none at or below 1 is none.
    #[test]
    fn close_up_mesh_is_the_first_at_or_below_1() {
        let num = |v: f64| Some(Value::Float(v));
        let (one, zero) = (Some(Value::Int(1)), Some(Value::Int(0)));
        assert_eq!(close_up_mesh(&mesh_list(&[(1, one.clone()), (2, zero.clone())])), Some(1));
        assert_eq!(close_up_mesh(&mesh_list(&[(1, num(0.5)), (2, zero.clone())])), Some(1));
        assert_eq!(close_up_mesh(&mesh_list(&[(1, num(0.99)), (2, num(0.75)), (3, num(0.01)), (4, zero.clone())])), Some(1));
        // (h_e212cd3e, h_f303a9dc and h_163fba02: two at 0, the detailed one first)
        for (first, second) in [(0x19A9_C799, 0x10AE_F70F), (0xEDE7_F2A2, 0xE4E0_C234), (0x0A18_A56B, 0x031F_95FD)] {
            assert_eq!(close_up_mesh(&mesh_list(&[(first, zero.clone()), (second, zero.clone())])), Some(first));
        }
        assert_eq!(close_up_mesh(&mesh_list(&[(1, num(2.0)), (2, one.clone()), (3, zero.clone())])), Some(2));
        assert_eq!(close_up_mesh(&mesh_list(&[(1, None), (2, zero.clone())])), Some(1));
        assert_eq!(close_up_mesh(&mesh_list(&[(1, num(1.5))])), None);
        assert_eq!(close_up_mesh(&mesh_list(&[])), None);
    }
}
