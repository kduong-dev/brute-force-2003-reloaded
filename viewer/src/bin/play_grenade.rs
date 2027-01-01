//! Grenades, every type the loaded levels define, as in the game's data and the xemu recordings
//! (issues #74-#81; the measurements are the reference agents' from the user's recordings).
//!
//! Data (objecttypes-<level>, `inventory-grenade`, read into `WeaponDef`): each type has
//!  - `timer`: the fuse (s), counted from the first contact with the ground (the Frag's 1.5 s:
//!    1.52 s from landing to blast in the recording); 0 goes off on the first contact, without a
//!    bounce (the Sonic);
//!  - h_053c429f: the explosion's weapon definition: `<Damage max min damage-type radius>` and a
//!    bullet whose h_ec23d593 is the effect type played where it goes off (its ALE effects, a
//!    light effect and a sound, see `EffectType`), h_e5618348 an impact sound (the Frag's
//!    fb4b3604, the Light's ignition h_1080aaf1; empty on most) and h_06a27365 a ground decal
//!    (the Frag's scorch h_ff1b711e);
//!  - h_18b6ab72's first slot: the effect type attached to it (its trail: grenade_trail's smoke
//!    and a sound, the Frag's hiss 10318b29; none on the Roller and the Sentry);
//!  - h_e5ec3f1f its HUD icon, stringtable-name its label, mesh-name its model, stack-limit,
//!    function-type (0 thrown, 8 IFSET_PROXIMITY_EXPLOSIVE: Sentry, 13 IFSET_ROLLING_BOMB:
//!    Roller) and h_1ee2f4ed how it's used (3 IOU_THROW_TO_USE, 2 IOU_PLACE_ON_GROUND);
//!  - an object event (state 7, h_fa04e025 = e43166d1): the sound heard as the meter appears.
//!
//! Thrown types: hold the button to charge (the HUD meter, full in 0.625 s), let go to throw (15
//! degrees above the aim, at the charge's push over the type's mass: `throw_velocity`, #161): the
//! count drops at once (one game frame after the button in the recordings), the stance's throw
//! clip takes the grenade in hand at its reach event (its trail and hiss start then: ~0.33 s
//! after the button) and lets go at its release event. It bounces silently and goes off when its
//! fuse ends. Place-on-ground types (Roller, Sentry, Thermo) are set down at the feet with the
//! stance's place_hi clip (no meter, the count drops at the press); the Roller then hops off after
//! enemies (play_roller.rs).
//!
//! The fuse (the grenade update 0x149420) counts only once the grenade is out of the hand, armed
//! by its first contact (`Grenade::landed`), and while no cutscene holds the world (its +0xc50 bit
//! 4, a script's 122 / 123: play_script.rs `in_cutscene`), and goes off when it's out.
//!
//! The blast plays the effect type's ALE effects and light (ale_fx.rs) and sound and the impact
//! sound, leaves the decal, and hurts everyone in its radius (and throws loose pickups) unless
//! it does no damage or deals it over time. Hurt by it, the player's 3D view goes red for a
//! moment (see `TINT_LOW`). An explosion whose effect type has damage areas or shakes of its own
//! (the Molotov's burning cloud, h_1a256542: no squad kit has one yet) has them started too, on
//! the effect object's clock, beside the explosion's Damage (play_effects.rs, #373).
//!
//! The Gas's damage over time is play_gas.rs's (its blast is handed over there, see
//! `fly_grenades`), the Energy's comes with its bolts (play_energy.rs), the Sonic's with its
//! ring (play_sonic.rs). The Light does no damage: its canister stays where it lies while
//! phosphor_grenade and light_phosphor burn (30 s, see `stays`). The Roller's seeking is
//! play_roller.rs's: its proximity rule sets its fuse to 0. The Sentry's trigger (a hostile within
//! 3 m, no friend near; or a shot) is play_sentry.rs's: it sets a mine that's due off at once
//! (`Grenade::set_off`).

use super::*;
use super::damage::{footage_squad_step, Difficulty, Hit};
use bf_viewer::bf::character::EffectType;

/// A throw's impulse at no charge and its charge term (N s): FUN_00122ea0 returns 16 + 7 x for
/// x = p^2 (0x3a4ff4 16, 0x3a501c 7), the release event's push (`throw_velocity`). The AI's 12
/// + 18 x (0x3a5020, 0x3a5024, with char+0x748 bit 2, set only by its grenade goal at 0x353ce) is
/// `AI_IMPULSE`'s (`ai_throw_velocity`, #386).
const THROW_IMPULSE: f32 = 16.0;
const THROW_IMPULSE_CHARGE: f32 = 7.0;
/// The AI's throw impulse at no power and its power term: FUN_00122ea0 with the character's
/// char+0x748 bit 2 on (GOAL_THROW_GRENADE's start sets it, 0x353ce; the release event and the goal's end
/// clear it) returns 12 + 18 x ([0x3a5020], [0x3a5024]).
const AI_IMPULSE: f32 = 12.0;
const AI_IMPULSE_CHARGE: f32 = 18.0;
/// How far above the aim a throw leaves (rad): the release event (FUN_00117660 at 0x117be4)
/// turns (0, sin 15, -cos 15) (0x3e84816f 0.2588, 0xbf774539 -0.9659) by the aim frame
/// (char+0x5bc, FUN_0001f9c0): 15 degrees above the aim's forward, whatever the charge.
const THROW_UP: f32 = 15.0 * std::f32::consts::PI / 180.0;
/// The release moves the grenade this far (m) along (0, sin 15, -cos 15) in the world's axes
/// before the push (0x3ecccccd 0.4): the offset isn't turned by the aim, a quirk of the code
/// (#161's leads), so it goes 0.39 m toward the world's -z and 0.10 m up whichever way it's
/// thrown.
const THROW_NUDGE: f32 = 0.4;
/// The physics world's gravity (m/s^2): FUN_0016a250 makes the Ipion world with (0, -9.81, 0)
/// (0x16a4a7, 0x16a4c7).
const GRENADE_GRAVITY: f32 = 9.81;
pub(super) const GRENADE_RADIUS: f32 = 0.06;
/// bounce: vertical restitution, horizontal speed kept per bounce (the demo's; the friction
/// fitted so a fast throw comes to rest near where it lands, as the recording's does: its trail
/// puffs from about where it came down, frag/a 600-690)
const RESTITUTION: f32 = 0.35;
const GROUND_FRICTION: f32 = 0.3;
/// Under this speed back off the ground (m/s) a bounce ends and the grenade rests there (the
/// demo's, with the two above).
const REST_SPEED: f32 = 0.4;
/// How far (m) a grenade's middle may be under the terrain at its place and still count as over it
/// (`into_terrain`): a grenade at rest is put its radius over the ground, to rounding. The demo's.
const SIDE_SLACK: f32 = 0.01;
/// How far (m) under the top of a thrower's body (BODY_HEIGHT) the ray of `release_point` starts: high, so a low wall the
/// hand goes over isn't met, and inside the body, so under a low roof it doesn't start in the roof. Reloaded's own.
const RELEASE_UNDER_HEAD: f32 = 0.05;
/// A contact this near (m) where the step began has the ball against the face already, so the grenade goes along it
/// (`meet_faces`): Reloaded's own.
const TOUCH: f32 = 1e-3;
/// A grenade that stays within `HELD_RADIUS` (m) of one place for `HELD_TIME` (s) while faster than `HELD_SPEED` (m/s)
/// is caught where it is (`caught`): Reloaded's own. Free flight can't stay so, as turning round takes it under that
/// speed; only one shut in does.
const HELD_RADIUS: f32 = 0.1;
/// See `HELD_RADIUS`.
const HELD_TIME: f32 = 0.25;
/// See `HELD_RADIUS`: below it a grenade is resting or at the top of its arc.
const HELD_SPEED: f32 = 1.0;
/// How far past a step's end, in the ball's radii, `through`'s ray looks, so that a wall or a roof the ball's side reaches
/// in the step counts before its middle gets to it: far enough for one met at a slant of 1 in 10 or more. Reloaded's own.
const FACE_REACH: f32 = 10.0;
/// How far into a wall or a roof, in the ball's radii, a step takes the ball before it counts (`through`): more than the
/// 6 mm the walls' push, which moves it level, leaves it in a wall leaning 25 degrees, so a grenade it holds off a wall
/// isn't met again; and well short of where its middle would get to the face. Reloaded's own.
const FACE_SLACK: f32 = 0.2;
/// h_1ee2f4ed: IOU_PLACE_ON_GROUND (Roller, Sentry, Thermo; the XBE's IOU_ enum)
const USE_PLACE: i64 = 2;
/// A level's item spawn element (h_1d1d4f05: the inventory-objects it puts down, the arena's
/// PICKUP_ITEM; as pickups, or set down live with h_1cb7d5f2: the tutorial's and e16's, e34's and
/// e40's mines, m09_b's Thermo): `load_kits` makes a kit for the grenade and explosive types among
/// them.
const ITEM_SPAWN: u32 = 0x1D1D_4F05;
/// While it rolls, the Roller's object sound (h_19dbc65d) plays again every ROLL_SOUND_EVERY s
/// (the recording: a loop every ~0.97 s), heard fully within ROLL_SOUND_NEAR m and fading to
/// nothing at ROLL_SOUND_FAR m (the sound's own `<Sound falloff=5 h_fd40e332=25>` in
/// sounds-mp1.xml, read as full-volume and silent distances).
const ROLL_SOUND_EVERY: f32 = 0.97;
const ROLL_SOUND_NEAR: f32 = 5.0;
const ROLL_SOUND_FAR: f32 = 25.0;
/// The thrower's own damage from their blast: SELF_DAMAGE x a roll of the explosion's Damage
/// min..max, at any distance within the radius. Measured: the Frag recording's six blasts each
/// took 12.5-13.3 HP of Tex's 115 (~11%, campaign) near or far, with no falloff; 58.5-65 x 0.2
/// fits. The game's rule gives 0.21 (half the roll, h_011cb154 false, x0.7 own side x0.6 the
/// squad's step on STANDARD: todo/drafts/comment-112-blast-rules.md), not in yet (#112). The
/// amount holds STANDARD's step already (`hurt_by_blast` divides it out before the step).
const SELF_DAMAGE: f32 = 0.2;
/// The red damage tint, hurt by a blast (the Frag recording, all six blasts): the 3D picture's
/// green and blue are multiplied by TINT_CURVE's factors, one per game frame (1/30 s; the
/// reference agent's measurement of the recording), red kept, the HUD untouched, as strong
/// near or far; TINT_LOW is the deepest, TINT_TIME how long until it's gone.
const TINT_CURVE: [f32; 9] = [0.20, 0.29, 0.39, 0.51, 0.61, 0.69, 0.78, 0.92, 1.0];
const TINT_LOW: f32 = 0.2;
const TINT_TIME: f32 = 0.27;
/// A blast's damage (and with it the tint) lands this long after it goes off: the recordings'
/// tint starts 3 game frames after the flash (Frag 693 -> 699, Sonic 229-231 -> 235). Measured;
/// the game's reason (the blast's spread, a damage tick) isn't known.
pub(super) const DAMAGE_DELAY: f32 = 0.1;
/// A blast's decal is drawn with its width / height read as half sizes, as the blood decals'
/// are (play_fx.rs DECAL_SCALE, fitted to the blood captures): the Frag's scorch h_ff1b711e
/// (3 x 3) is a 6 m quad, whose soft texture is half dark over ~3.7 m - the recording's scorch
/// is half dark over ~4.1 m (the reference agent's measurement). At the data's size it came out
/// ~1.9 m.
pub(super) const GRENADE_DECAL_SCALE: f32 = 2.0;
/// The decal is laid this long after the blast, once the fireball has gone (the recording's
/// bright part is gone by 0.63 s, and the scorch is first seen under the smoke). The demo's
/// choice: laid at once, the dark decal showed through the added fireball as a hard dark disc.
pub(super) const DECAL_DELAY: f32 = 0.7;
/// How far in front of the camera the tint quad sits (m; inside the near plane's 0.1 is cut).
const TINT_DEPTH: f32 = 0.15;
/// The tint's levels (materials) over TINT_TIME.
const TINT_STEPS: usize = 16;
/// The stored value the tint's factor is exact for (see `tint_factor`).
const TINT_GREY: f32 = 0.4;
/// Blast sounds are this loud at the blast, falling to BLAST_QUIET at BLAST_HEARD m (the demo's).
pub(super) const BLAST_HEARD: f32 = 60.0;
pub(super) const BLAST_QUIET: f32 = 0.3;
/// The squad's grenade definitions, in the game's store order, (category, index): the group-type
/// and h_e5f51266 of each (FUN_00149d30's key; the store and the item box run through it in that
/// order, FUN_0014c230): Frag (2, 0; #75), Gas (2, 1; #76), Sonic (2, 4; #81), Energy (2, 5; #74),
/// Light (2, 32; #77), Sentry (3, 1; #80), Roller (3, 4; #79). The kits are kept in that order
/// (`load_kits` sorts them by it), which is the order the demo's grenade key (T) steps through
/// them and the first one carried the item box shows: e34's Sonic, e16's and e23's Gas.
/// Some labels have several definitions (the Sentry three, the Roller two): these are the ones
/// the recordings show; a level that defines another of a label its squad's placements carry
/// takes that one (`load_kits`: m14_c's and m14_d's Sentry h_f73de83d, (3, 3)). The squad carries
/// only these: the other labelled grenade with an icon, the Molotov (e01's h_f42e0faa), is the
/// mutants' weapon (#78); its definition is read like any other (`Game::weapons`) for an AI
/// thrower to use.
const SQUAD_GRENADES: [u32; 7] = [0x060F_95F7, 0xE8C6_7904, 0xEC0B_F28F, 0x0CC3_C2C8, 0xFD1A_966D, 0xE5F1_F063, 0xFBA7_C475];

/// The charge a throw's power counts from: the player controller's 0.3 (0x3a50b0).
const POWER_FROM: f32 = 0.3;
/// The least power a throw has (0x1348c0-0x134945: the clamp's low end, 0.01).
const POWER_LEAST: f32 = 0.01;

/// A throw's power from the charge `c` the button was let go at (the player controller 0x1332a0
/// at 0x1348fd-0x134941): clamp((c - 0.3) / 0.7, 0.01, 1) (0.3 at 0x3a50b0, 1 / 0.7 the double at
/// 0x3a54c8), kept at char+0x7f0 by the item use (FUN_000abf60 -> FUN_00121170). A hold under
/// 0.1875 s throws at 0.01: the meter's bottom 30% throws no farther than a tap.
pub fn throw_power(c: f32) -> f32 {
    ((c - POWER_FROM) / (1.0 - POWER_FROM)).clamp(POWER_LEAST, 1.0)
}

/// A thrown grenade's velocity at the throw clip's release event (FUN_00117660 at 0x117be4): the
/// push J = THROW_IMPULSE + THROW_IMPULSE_CHARGE x p^2 (FUN_00122ea0, p the throw's `power`,
/// `throw_power`) along the aim frame `aim` x (0, sin 15, -cos 15) (THROW_UP), given to the
/// grenade's first body at the hand's point through Ipion's push (FUN_002b3bc0), whose speed
/// changes by J over the body's mass: the item type's `mass` (`WeaponDef::mass`, h_1a19ff7a: the
/// Frag and the Light 0.9, the Energy, the Gas and the Sonic 1.0; FUN_001590a0 builds the body
/// with it). So a Frag leaves at 17.8-25.6 m/s, an Energy at 16.0-23.0. No ray and no crosshair
/// point in it: the game doesn't aim the throw at the crosshair. The off-centre push's spin isn't
/// kept (the demo spins its grenades its own way). Not done: Ipion's speed damping, read as 0.1
/// in FUN_00158f80's body template (-10% of the speed a second; an inference from Ipion's
/// defaults, #161's leads: #119 take01 fits with or without it, 25.1 against 26.3 m).
pub fn throw_velocity(aim: Quat, power: f32, mass: f32) -> Vec3 {
    let impulse = THROW_IMPULSE + THROW_IMPULSE_CHARGE * power * power;
    let dir = aim * Vec3::new(0.0, THROW_UP.sin(), -THROW_UP.cos());
    // (a definition without a mass: 1 kg, `WeaponDef::mass`'s own default)
    dir * impulse / if mass > 0.0 { mass } else { 1.0 }
}

/// An AI thrower's grenade at the release event (FUN_00117660 at 0x117be4 with the character's
/// char+0x748 bit 2 on): the same push as `throw_velocity`'s, 15 degrees above the aim frame's
/// forward (`frame`: the sensor's frame, vtable +0x28, at 0x117d68; the demo's the body's facing),
/// with J = 12 + 18 p^2 (FUN_00122ea0, `AI_IMPULSE`) over the grenade's `mass`. The power is the
/// goal's, the throw's distance x 0.025 at most 1 (play_throw.rs): a Frag (0.9 kg) at 11 m leaves
/// at 14.8 m/s and comes down ~16 m out from the hand 2 m up, at 40 m at 33.3 m/s and ~56 m.
pub fn ai_throw_velocity(frame: Quat, power: f32, mass: f32) -> Vec3 {
    let impulse = AI_IMPULSE + AI_IMPULSE_CHARGE * power * power;
    let dir = frame * Vec3::new(0.0, THROW_UP.sin(), -THROW_UP.cos());
    dir * impulse / if mass > 0.0 { mass } else { 1.0 }
}

/// The release's move of the grenade before its push: THROW_NUDGE along (0, sin 15, -cos 15) in
/// the world's axes (0x117be4-0x117e60, unturned).
pub fn throw_nudge() -> Vec3 {
    Vec3::new(0.0, THROW_UP.sin(), -THROW_UP.cos()) * THROW_NUDGE
}

/// One grenade type: its item definition, its explosion, their effect types and its model.
pub struct GrenadeKit {
    /// the inventory-grenade definition (timer, icon, label, use type ...)
    pub def: WeaponDef,
    /// the explosion's weapon definition (Damage, the bullet's effect type, impact sound, decal)
    pub blast: WeaponDef,
    /// the explosion's effect type and the attached (trail) effect type
    pub blast_fx: EffectType,
    pub trail_fx: EffectType,
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Vec3)>,
    /// the model's bounding sphere (centre in the model's frame, radius; m), from its meshes'
    /// vertices: what a shot has to pass through to strike it (play_sentry.rs)
    pub bounds: (Vec3, f32),
    /// the radius its splash goes by (#5, play_liquids.rs `object_enters`): its mesh archetype's
    /// h_1ab09530 (`Game::archetype_sphere`: the grenades' 0.081 m, the Sentry's 0.33 m; what
    /// FUN_00236670 gives its scene node), else `bounds`' (a compound's isn't in the data: the
    /// demo's)
    pub splash_radius: f32,
}

impl GrenadeKit {
    fn load(game: &mut Game, assets: &mut ModelAssets, def: WeaponDef) -> Self {
        let blast = game.weapons.get(&def.projectile).cloned().unwrap_or_default();
        let fx = |game: &Game, t: u32| game.effect_type_defs.get(&t).cloned().unwrap_or_default();
        let (blast_fx, trail_fx) = (fx(game, blast.blast_effect), fx(game, def.attached_effect));
        let mut parts = vec![];
        match WeaponModel::load(game, def.archetype) {
            Ok(m) => for p in &m.parts {
                for (mesh, mat) in bf_viewer::scene::static_meshes(game, &p.geosets, assets, true) {
                    parts.push((mesh, mat, p.offset));
                }
            },
            Err(e) => warn!("grenade {} model: {e}", def.label),
        }
        if parts.is_empty() {
            let mat = assets.materials.add(StandardMaterial { base_color: Color::srgb(0.35, 0.3, 0.2), ..default() });
            parts.push((assets.meshes.add(Sphere::new(GRENADE_RADIUS).mesh().ico(2).unwrap()), mat, Vec3::ZERO));
        }
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for (mesh, _, offset) in &parts {
            if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(v)) = assets.meshes.get(mesh).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) {
                for p in v {
                    lo = lo.min(Vec3::from(*p) + *offset);
                    hi = hi.max(Vec3::from(*p) + *offset);
                }
            }
        }
        let bounds = if lo.x <= hi.x { ((lo + hi) * 0.5, ((hi - lo) * 0.5).length().max(GRENADE_RADIUS)) } else { (Vec3::ZERO, GRENADE_RADIUS) };
        let sphere = game.archetype_sphere(def.archetype);
        let splash_radius = sphere.map_or(bounds.1, |s| s.1);
        info!("grenade {} (h_{:08x}): timer {}, use {}, function {}, explosion h_{:08x} {}-{} type {} radius {}, effect h_{:08x} {:x?} light {:08x} sounds {:x?}, impact {:08x}, decal {:08x}, trail h_{:08x} {:x?} {:x?}, icon {:08x}, {} parts, bounds {:.2} - {:.2}, archetype h_{:08x} sphere {:?}",
              def.label, def.name, def.fuse, def.use_type, def.function_type, def.projectile, blast.damage_min, blast.damage, blast.damage_type,
              blast.blast_radius, blast.blast_effect, blast_fx.effects, blast_fx.light, blast_fx.sounds, blast.impact_sound, blast.decal,
              def.attached_effect, trail_fx.effects, trail_fx.sounds, def.icon, parts.len(), lo, hi, def.archetype, sphere);
        GrenadeKit { def, blast, blast_fx, trail_fx, parts, bounds, splash_radius }
    }

    /// Goes off on the first contact (timer 0: the Sonic).
    pub fn on_contact(&self) -> bool {
        self.def.fuse <= 0.0
    }

    /// Set down at the feet rather than thrown (IOU_PLACE_ON_GROUND: Roller, Sentry).
    pub fn placed(&self) -> bool {
        self.def.use_type == USE_PLACE
    }

    /// The model under `parent` at `transform`.
    pub fn spawn_model(&self, commands: &mut Commands, transform: Transform, parent: Option<Entity>) -> Entity {
        let e = commands.spawn((transform, Visibility::Inherited, Name::new("grenade"))).id();
        if let Some(p) = parent {
            commands.entity(e).insert(ChildOf(p));
        }
        for (mesh, mat, offset) in &self.parts {
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::from_translation(*offset), ChildOf(e)));
        }
        e
    }
}

/// Every grenade type the loaded levels define (see SQUAD_GRENADES), loaded once per map.
#[derive(Resource, Default)]
pub struct GrenadeKits(pub Vec<GrenadeKit>);

impl GrenadeKits {
    /// The type labelled `label` (any case).
    pub fn find(&self, label: &str) -> Option<usize> {
        self.0.iter().position(|k| k.def.label.eq_ignore_ascii_case(label))
    }
}

/// A grenade out of the hand, until it goes off. (play_sentry.rs reads a mine's type, whether
/// it's down and who set it down, and sets it off; play_roller.rs sets a Roller's fuse to 0.)
#[derive(Component)]
pub(super) struct Grenade {
    pub(super) kind: usize,
    velocity: Vec3,
    pub(super) fuse: f32,
    /// armed by its first contact (+0x1dc bit 1, set by the contact handler 0x149510): the fuse
    /// runs once the grenade has come down
    pub(super) landed: bool,
    /// goes off this frame whatever its fuse and the cutscene bit: a Sentry's own check (0x147620)
    /// calls the grenade's blast (+0x15c) itself, not through the fuse (play_sentry.rs), and the
    /// demo's shot and blast on a mine do the same
    pub(super) set_off: bool,
    spin: Vec3,
    /// the character who threw it (its blast hurts them by SELF_DAMAGE)
    pub(super) thrower: usize,
    /// a Roller: its rolling sound is due again in this many seconds
    roll_sound: f32,
    /// when it left the hand (sim time; BF_GRENADE_LOG prints the flight to the first contact)
    launched: f32,
    /// where it left the hand (BF_GRENADE_LOG measures an AI thrower's flight from it: the controlled
    /// character isn't the thrower then)
    from: Vec3,
    /// in a liquid (its obj+0x104 above 0, play_liquids.rs `object_enters`): it splashes going in
    /// only from out of one
    wet: bool,
    /// the side of the AI thrower's brain that threw it (`Thrown::team`, #386): only characters hostile to it
    /// dive from it; None for the player's and the level's
    team: Option<u8>,
    /// the place it has stayed near, and for how long (s), while fast (`caught`, #917)
    anchor: Vec3,
    held: f32,
}

impl Grenade {
    /// A grenade of type `kind` that's down where the level placed it (an item object with
    /// h_1cb7d5f2, play_sentry.rs: the tutorial's enemy Sentries, m09_b's Thermo), armed (its body
    /// settles on the floor as the level loads: a first contact, todo/82 leads Round 2 Q1), its
    /// fuse the type's (the Sentry's 9999 s: what sets it off is its check; the Thermo's 15 s),
    /// thrown by no one (OTHER: no squad member's own, so no thrower's share of its blast).
    pub(super) fn placed(kind: usize, fuse: f32, now: f32) -> Grenade {
        Grenade { kind, velocity: Vec3::ZERO, fuse, landed: true, set_off: false, spin: Vec3::ZERO, thrower: OTHER, roll_sound: 0.0, launched: now, from: Vec3::ZERO, wet: false, team: None, anchor: Vec3::ZERO, held: 0.0 }
    }
}

/// The red damage tint: seconds since the player was hurt by a blast (TINT_TIME or more: none).
/// (play_energy.rs sets it when a bolt strikes the player.)
#[derive(Resource)]
pub struct ScreenTint(pub f32);

/// The tint's quad in front of the camera (multiplied into the 3D picture).
#[derive(Component)]
struct TintQuad(Vec<Handle<TintMaterial>>);

/// The tint's material: bevy's standard one, multiplied (AlphaMode::Multiply), leaving the
/// picture's alpha as it was (`KeepAlpha`).
type TintMaterial = bevy::pbr::ExtendedMaterial<StandardMaterial, KeepAlpha>;

/// `TintMaterial`'s extension: nothing of its own but its pipeline. The picture's alpha carries
/// the glare's keys until the glare reads them after the 3D picture (bf_viewer::glare, #289);
/// bevy's multiply blend writes the quad's alpha over them (1, over the whole view), which put
/// the glare out wherever the quad is: always, as it stays shown. The console's red damage tint
/// is the view's colour fade, drawn over the finished picture, glare and all.
#[derive(Asset, bevy::render::render_resource::AsBindGroup, Reflect, Debug, Clone, Default)]
struct KeepAlpha {}

impl bevy::pbr::MaterialExtension for KeepAlpha {
    /// The blend's alpha keeps what's there (ZERO / ONE); the colour's is bevy's multiply.
    fn specialize(_pipeline: &bevy::pbr::MaterialExtensionPipeline, descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
                  _layout: &bevy::render::mesh::MeshVertexBufferLayoutRef, _key: bevy::pbr::MaterialExtensionKey<Self>)
                  -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        use bevy::render::render_resource::{BlendComponent, BlendFactor, BlendOperation};
        if let Some(fragment) = descriptor.fragment.as_mut() {
            for blend in fragment.targets.iter_mut().flatten().filter_map(|t| t.blend.as_mut()) {
                blend.alpha = BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
            }
        }
        Ok(())
    }
}

/// A canister left where it went off while its effects burn (see `stays`): seconds left, and its
/// type's label for BF_GRENADE_LOG ("canister gone").
#[derive(Component)]
struct Spent {
    left: f32,
    label: String,
}

/// A grenade in the hand between the throw clip's reach and release events, and its type.
#[derive(Resource, Default)]
struct Held(Option<(Entity, usize)>);

/// Blast sounds waiting for their effect type's delay: (seconds left, sound id, volume); and
/// blast decals waiting for the fireball to clear: (seconds left, decal, where).
#[derive(Resource, Default)]
struct DelayedBlastParts(Vec<(f32, u32, f32)>, Vec<(f32, u32, Vec3)>, Vec<PendingDamage>);

/// A blast's damage waiting DAMAGE_DELAY: the grenade type, where it went off, who threw it.
struct PendingDamage {
    left: f32,
    kind: usize,
    at: Vec3,
    thrower: usize,
}

/// The grenades' frame systems (throws, flight, blasts, tint): play_gas.rs's poison runs after
/// them, so a cloud starts on the frame after its blast.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GrenadeSystems;

/// A squad deathmatch's next round (#800, play_match.rs `restart_world`): every grenade out of the
/// hand taken out of the world without going off, thrown, placed or the level's own live mines (the
/// sweep FUN_00088cf0 removes the OT_INVENTORY_GRENADE objects with +0x1bc bit 1, 0x88d39-0x88d4f,
/// which a throw, a placing and the level's item handler 0x14a0a0 set; a disarmed Sentry has it
/// cleared and stays, a pickup), with the one in the hand (its thrower is gone) and the blasts'
/// damage still to come (the world's blast pool, world+0x1fc, emptied: FUN_00088cf0 erases its
/// entries with the list erase FUN_00089f40). Their sounds and scorches still waiting are a blast's
/// that has been, and stay. How many grenades it took (the log's).
pub(super) fn round_sweep(world: &mut World) -> usize {
    let mut live: Vec<Entity> = world.query_filtered::<Entity, With<Grenade>>().iter(world).collect();
    live.extend(world.resource_mut::<Held>().0.take().map(|(e, _)| e));
    for &e in &live {
        let _ = world.try_despawn(e);
    }
    world.resource_mut::<DelayedBlastParts>().2.clear();
    live.len()
}

pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<TintMaterial> { prepass_enabled: false, shadows_enabled: false, ..default() })
        .init_resource::<Held>()
        .init_resource::<DelayedBlastParts>()
        .insert_resource(ScreenTint(TINT_TIME))
        .add_systems(OnEnter(AppState::Playing), load_kits.after(setup))
        .add_systems(Update, (super::inventory::stock, launch_grenades, hold_grenade, super::sentry::trip, super::roller::seek, fly_grenades, super::energy::strike,
                              super::sonic::ring, tint).chain().in_set(GrenadeSystems)
            .after(update_player).before(play_sounds)
            .run_if(in_state(AppState::Playing)));
}

/// The squad's grenade types (SQUAD_GRENADES, those the loaded levels define), then any other
/// grenade or explosive whose label none of those has that the level's squad placements carry (a
/// Sentry defined only as h_f73de83d: m14_c and m14_d) or that the level puts down itself (its
/// item spawns, #82), their ALE effects compiled and their materials' render pipelines built ahead
/// (`ale_fx::warm_up`). The item spawns' rule is general; run on every level that puts down a type
/// outside SQUAD_GRENADES (28: the campaign's and the arenas'), it adds a kit on four: m09_b's
/// Thermo, and the Sentry h_f73de83d on e16, e34 and e40, which those three lay as live mines
/// (h_1cb7d5f2): with its kit made, `place_mines` (play_sentry.rs) now arms them as the level
/// loads (14, 6 and 7), where before #82 they had no kit and weren't placed. The types of the
/// level's live-placed items get their own kit by type hash, not by label (#317): m09_b's and
/// m09_x's Sentry h_f73de83d and e23's h_ecfe0d8c share the label of the squad's h_e5f1f063, which
/// the label rule above kept out; `place_mines` (play_sentry.rs) now sets down 1 more mine on
/// m09_b (its one of h_f73de83d), 3 more on m09_x (4 in all) and 3 on e23 (before: none), and no other level's
/// count changes (`BF_SENTRY_LOG=1` over the 53 maps, before and after).
#[allow(clippy::too_many_arguments)]
fn load_kits(mut commands: Commands, mut game: ResMut<GameData>, mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>,
             mut bindposes: ResMut<Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>>,
             ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>, mut held: ResMut<Held>, mut tint: ResMut<ScreenTint>,
             mut delayed: ResMut<DelayedBlastParts>, spawns: Option<Res<super::triggers::SquadSpawns>>, map: Option<Res<MapLevel>>) {
    held.0 = None;
    tint.0 = TINT_TIME;
    delayed.0.clear();
    delayed.1.clear();
    delayed.2.clear();
    let usable = |d: &WeaponDef| d.projectile != 0 && d.icon != 0 && !d.label.is_empty() && !d.label.starts_with("h_");
    let mut defs: Vec<WeaponDef> = SQUAD_GRENADES.iter().filter_map(|n| game.0.weapons.get(n)).filter(|d| usable(d)).cloned().collect();
    let carried = spawns.iter().flat_map(|s| s.0.iter()).flat_map(|s| s.items.iter().map(|i| i.0));
    // and those the level puts down itself (its item spawns, h_1d1d4f05, as pickups or set down
    // live with h_1cb7d5f2): m09_b's Thermo (h_e04e05e1, the type's only placement, set down, #82)
    // and e16's, e34's and e40's Sentry mines (h_f73de83d), so a level's own mine is armed
    // (`place_mines`) and a picked-up stack has its kit (the pickups that hand them out are #17's)
    let laid: Vec<u32> = map.iter().flat_map(|m| m.0.iter()).flat_map(|l| l.objects.iter()).filter(|o| o.tag == ITEM_SPAWN).map(|o| o.kind).collect();
    // and the grenades the level's other characters carry (their placements' `<inventory>`: e23's Uglys' Frags
    // and its mutants' Molotovs, which only they have), for an AI thrower to use (play_throw.rs, #386)
    let enemies: Vec<u32> = game.0.placements.iter().flat_map(|p| p.items.iter().map(|i| i.0)).collect();
    for n in carried.chain(laid).chain(enemies) {
        let other = game.0.weapons.get(&n).filter(|d| matches!(d.group_type, 2 | 3) && usable(d))
            .filter(|d| !defs.iter().any(|k| k.label.eq_ignore_ascii_case(&d.label)));
        if let Some(d) = other.cloned() {
            defs.push(d);
        }
    }
    // and the types of the level's live-placed items (`Placement::placed`, h_1cb7d5f2: `place_mines`
    // sets them down as the level loads), taken by their own type hash, not by label (#317): two
    // types can share a label (the Sentry has three definitions, h_e5f1f063, h_f73de83d and e23's
    // h_ecfe0d8c, all labelled Sentry), so m09_b's and m09_x's live h_f73de83d and e23's live
    // h_ecfe0d8c got no kit behind the squad's own Sentry h_e5f1f063 and were never put down. The
    // squad's kit keeps its place first (the labels' `GrenadeKits::find` takes the first of a label,
    // and the sort below is stable). A level's own Roller is left to #316, a spawn-trigger's template
    // isn't in the world (`place_mines`'s rules).
    for l in map.iter().filter_map(|m| m.0.as_ref()) {
        let templates = l.spawn_templates();
        for o in l.objects.iter().filter(|o| o.placed && !templates.contains(&o.name)) {
            let own = game.0.weapons.get(&o.kind)
                .filter(|d| matches!(d.group_type, 2 | 3) && usable(d) && d.function_type != super::roller::ROLLING_BOMB)
                .filter(|d| !defs.iter().any(|k| k.name == d.name));
            if let Some(d) = own.cloned() {
                defs.push(d);
            }
        }
    }
    // (BF_TEST_INV's grenade types the level defines but neither SQUAD_GRENADES, its squad nor its
    // item spawns bring in, the first by name. #196's nine-stack pool on e34 (play_inventory.rs)
    // asks for a Sentry, whose kit, h_f73de83d, e34's own mines now bring in above)
    if let Ok(v) = std::env::var("BF_TEST_INV") {
        for label in v.split(',').filter_map(|e| e.split_once(':')).map(|(n, _)| n.trim()) {
            if defs.iter().any(|k| k.label.eq_ignore_ascii_case(label)) {
                continue;
            }
            let mut named: Vec<(&u32, &WeaponDef)> = game.0.weapons.iter()
                .filter(|(_, d)| matches!(d.group_type, 2 | 3) && usable(d) && d.label.eq_ignore_ascii_case(label)).collect();
            named.sort_by_key(|(n, _)| **n);
            if let Some((_, d)) = named.first() {
                defs.push((*d).clone());
            }
        }
    }
    // (in the store's (category, index) order, as SQUAD_GRENADES: an alternate taken above goes in
    // its place)
    defs.sort_by_key(|d| (d.group_type, d.item_index));
    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
    let kits: Vec<GrenadeKit> = defs.into_iter().map(|d| GrenadeKit::load(&mut game.0, &mut assets, d)).collect();
    if let Some(mut ale) = ale {
        for k in &kits {
            for &e in k.blast_fx.effects.iter().chain(&k.trail_fx.effects).chain([&k.blast_fx.light]).filter(|&&e| e != 0) {
                if let Some(fx) = ale.load_recorded(&mut game.0, &mut images, &mut materials, e) {
                    bf_viewer::ale_fx::warm_up(&mut commands, &ale, &fx);
                }
            }
        }
    }
    println!("{} grenade types: {}", kits.len(), kits.iter().map(|k| k.def.label.as_str()).collect::<Vec<_>>().join(", "));
    commands.insert_resource(GrenadeKits(kits));
}

/// A grenade let go this frame (play.rs's throw and place): where, how fast, its type, and
/// whether it's on the ground already, its fuse running (BF_TEST_EXPLOSION's).
pub struct Thrown {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub kind: usize,
    pub landed: bool,
    /// the side of an AI thrower's (play_throw.rs: its brain's goal threw it); None for the controlled
    /// character's own, which `launch_grenades` takes from the `Player` resource. A grenade with a
    /// side hurts everyone but is thrown by "no one" (`OTHER`) and only makes the characters hostile to
    /// that side dive from it
    pub team: Option<u8>,
    /// an AI placer's (#428: a scripted GOAL_ATTACK_SM_GUTTERBALL's Roller, play_ai_triggers.rs): who set it
    /// down and its body's forward, the Roller's owner (item+0x1e4, which its search skips) and the way its
    /// first point lies (FUN_00148720: the placer's horizontal aim, 0x10fbf0); None for the controlled
    /// character's own and the AI's thrown grenades
    pub by: Option<(Who, Vec3)>,
}

/// Test hook: `BF_TEST_EXPLOSION_AT=<s>[,<s>...]` (#109), with BF_TEST_EXPLOSION, drops its
/// grenade only at these times (the demo's sim time, s), not every 1.5 s: one blast to set beside
/// a take, its decal free of the next one's and of the one BF_TEST_EXPLOSION drops at 0 s,
/// before the camera has settled.
const TEST_EXPLOSION_AT: &str = "BF_TEST_EXPLOSION_AT";

/// The times `TEST_EXPLOSION_AT` lists, in order, read once; None without it.
fn test_explosion_times() -> Option<&'static [f32]> {
    static TIMES: std::sync::OnceLock<Option<Vec<f32>>> = std::sync::OnceLock::new();
    TIMES.get_or_init(|| std::env::var(TEST_EXPLOSION_AT).ok().map(|v| {
        let mut times: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        times.sort_by(f32::total_cmp);
        times
    })).as_deref()
}

/// Spawn the grenades let go this frame: the one in the hand flies on (its trail with it), or
/// drops at the feet (a placed type). A Roller let go gets its seek helper (the item set's let-go
/// 0x148640 -> FUN_00148720, play_roller.rs): its point 50 m along the thrower's aim.
#[allow(clippy::too_many_arguments)]
fn launch_grenades(mut commands: Commands, mut player: ResMut<Player>, mut squad: ResMut<Squad>, kits: Option<Res<GrenadeKits>>, mut held: ResMut<Held>,
                   mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>, mut next_test: Local<f32>, mut tests_done: Local<usize>) {
    let Some(kits) = kits else { return };
    let mut throws = std::mem::take(&mut player.thrown);
    // the AI throwers' (play_throw.rs: a level character's brain's GOAL_THROW_GRENADE; `update_player`
    // keeps only the grenades its release gave a side, `Thrown::team`)
    throws.extend(squad.0.iter_mut().flat_map(|m| std::mem::take(&mut m.thrown)));
    // test hook: BF_TEST_EXPLOSION=1 drops the selected type 6 m ahead every 1.5 s, going off at
    // once; =enemy (#471) makes it an enemy's (an AI thrower's, side 1): thrown by no one, `OTHER`, so a
    // squad member it hurts names no attacker (play_squad_hit.rs `character_behind`); with
    // BF_TEST_EXPLOSION_AT only at the times it lists (`TEST_EXPLOSION_AT`)
    let test = std::env::var("BF_TEST_EXPLOSION").is_ok();
    let by_enemy = std::env::var("BF_TEST_EXPLOSION").is_ok_and(|v| v.eq_ignore_ascii_case("enemy"));
    let selected = match player.item { Some(Item::Grenade(k)) => k, _ => 0 };
    let due = match test_explosion_times() {
        Some(times) => times.get(*tests_done).is_some_and(|&at| player.sim_time >= at),
        None => player.sim_time >= *next_test,
    };
    if test && due && !kits.0.is_empty() {
        *next_test = player.sim_time + 1.5;
        *tests_done += 1;
        let (x, z) = (player.position.x, player.position.z - 6.0);
        throws.push(Thrown { pos: Vec3::new(x, floor_y(x, z, player.position.y + GROUND + 1.0, world::Body::Thing) + GRENADE_RADIUS, z), velocity: Vec3::ZERO,
                             kind: selected.min(kits.0.len() - 1), landed: true, team: by_enemy.then_some(1), by: None });
    }
    for t in throws {
        let Some(kit) = kits.0.get(t.kind) else { continue };
        let e = match held.0.take() {
            // the one in the player's hand, with its trail (not an AI thrower's)
            Some((e, kind)) if kind == t.kind && !t.landed && t.team.is_none() => {
                commands.entity(e).remove::<ChildOf>().insert(Transform::from_translation(t.pos));
                e
            }
            other => {
                held.0 = other;
                let e = kit.spawn_model(&mut commands, Transform::from_translation(t.pos), None);
                if !test {
                    // (heard as far as the blast is, `BLAST_HEARD`: an AI thrower's hiss starts at its release)
                    let volume = if t.team.is_some() { (1.0 - t.pos.distance(player.position) / BLAST_HEARD).clamp(BLAST_QUIET, 1.0) } else { 1.0 };
                    trail(&mut commands, &mut player, kit, e, volume, throw_salt(&t), ale.as_deref_mut());
                }
                e
            }
        };
        // (the placer's horizontal aim: its aim frame's forward flattened, 0x10fbf0; the demo's aim
        // frame is the camera's turn, `camera::aim_turn`; an AI placer's its body's forward, its side and
        // itself the owner, #428)
        if kit.def.function_type == super::roller::ROLLING_BOMB && !t.landed {
            let (aim, team, owner) = match t.by {
                Some((who, forward)) => (forward, t.team.unwrap_or(player.team), who),
                None => (super::camera::aim_turn(&player) * Vec3::NEG_Z, player.team, player.who()),
            };
            let roller = super::roller::Roller::let_go(kit, t.pos, Some(aim), Vec3::Z, team, Some(owner), player.sim_time);
            if std::env::var("BF_ROLLER_LOG").is_ok() {
                println!("t {:.2}: Roller let go at {:.2}, its point {:.2} ({:.1} degrees, the logs' atan2(dz, dx))", player.sim_time, t.pos, roller.point,
                         (roller.point.z - t.pos.z).atan2(roller.point.x - t.pos.x).to_degrees());
            }
            commands.entity(e).insert(roller);
        }
        let spin = if kit.placed() { Vec3::ZERO } else { t.velocity.cross(Vec3::Y).normalize_or(Vec3::X) * -12.0 };
        let fuse = if t.landed { 0.0 } else { kit.def.fuse.max(0.0) };
        if std::env::var("BF_GRENADE_LOG").is_ok() && !t.landed {
            let v = t.velocity;
            // (the floor at the thrower's feet: the controlled character's for his own throws, under the hand for an
            // AI thrower's, who stands somewhere else, maybe on a ledge)
            let at = if t.team.is_some() { t.pos } else { player.position };
            let feet = floor_y(at.x, at.z, if t.team.is_some() { t.pos.y } else { player.position.y + GROUND + 1.0 }, world::Body::Player);
            println!("t {:.2}: {} leaves the hand {:.2} m over the floor at the thrower's feet at {:.1} m/s, {:.1} degrees up (mass {:.1}), from {:.2}", player.sim_time,
                     kit.def.label, t.pos.y - feet, v.length(), v.y.atan2(Vec2::new(v.x, v.z).length()).to_degrees(), kit.def.mass, t.pos);
        }
        // (an AI thrower's is thrown by "no one", OTHER: no squad member's own, so no thrower's share of its blast)
        commands.entity(e).insert(Grenade { kind: t.kind, velocity: t.velocity, fuse, landed: t.landed, set_off: false, spin,
                                            thrower: if t.team.is_some() { OTHER } else { player.character },
                                            roll_sound: 0.0, launched: player.sim_time, from: t.pos, wet: false, team: t.team, anchor: t.pos, held: 0.0 });
    }
}

/// Show the grenade in the throwing hand while the throw has it; its trail and hiss start then.
fn hold_grenade(mut commands: Commands, mut player: ResMut<Player>, kits: Option<Res<GrenadeKits>>, mut held: ResMut<Held>,
                mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>) {
    let Some(kits) = kits else { return };
    let want = player.throwing.as_ref().filter(|t| t.grabbed && !t.released).map(|t| t.kind);
    let hand = player.loaded.as_ref().and_then(|l| l.throw_hand.map(|(bone, point)| (l.joints[bone], point)));
    match (want, held.0, hand) {
        (Some(kind), None, Some((joint, point))) => {
            let Some(kit) = kits.0.get(kind) else { return };
            let e = kit.spawn_model(&mut commands, Transform::from_translation(point), Some(joint));
            let salt = (kind as u32).wrapping_mul(0x85EB_CA6B) ^ (player.character as u32).wrapping_mul(0xC2B2_AE35);
            trail(&mut commands, &mut player, kit, e, 1.0, salt, ale.as_deref_mut());
            held.0 = Some((e, kind));
        }
        (None, Some((e, _)), _) => {
            commands.entity(e).despawn();
            held.0 = None;
        }
        _ => {}
    }
}

/// A number of one throw's own for its trail's seed (`trail`): where it was let go, how fast, its
/// type and whose it is, so two grenades let go in one step (two AI throwers') don't play one trail.
fn throw_salt(t: &Thrown) -> u32 {
    let bits = |v: Vec3| v.x.to_bits() ^ v.y.to_bits().rotate_left(11) ^ v.z.to_bits().rotate_left(22);
    bits(t.pos).wrapping_mul(0x85EB_CA6B) ^ bits(t.velocity).wrapping_mul(0xC2B2_AE35) ^ (t.kind as u32).wrapping_mul(0x27D4_EB2F)
        ^ t.team.map_or(0, |side| (side as u32 + 1).wrapping_mul(0x1656_67B1))
}

/// The attached effect type on grenade `e`: its ALE effects (grenade_trail's smoke) riding on it
/// and its sounds (the Frag's hiss 10318b29), `volume` of their usual loudness (the player's own are
/// at 1; an AI thrower's by its distance). Their particles' seed is the simulation's time and the
/// throw's own `salt` (`throw_salt`), not the entity's index (the ids a run hands out differ from
/// the next run's, and with them the trail's particles, #240).
fn trail(commands: &mut Commands, player: &mut Player, kit: &GrenadeKit, e: Entity, volume: f32, salt: u32, ale: Option<&mut bf_viewer::ale_fx::AleAssets>) {
    if let Some(ale) = ale {
        for (i, &effect) in kit.trail_fx.effects.iter().enumerate() {
            if let Some(fx) = ale.cached_recorded(effect) {
                commands.spawn((Transform::default(), Visibility::default(),
                                bf_viewer::ale_fx::AleEffect::new(fx, 0.0, 0x7A11_0000 ^ player.sim_time.to_bits().wrapping_mul(0x9E37_79B9) ^ salt ^ i as u32), ChildOf(e)));
            }
        }
    }
    for &(id, _, _, _) in &kit.trail_fx.sounds {
        player.sound_queue.push((id, 0.8 * volume));
    }
}

/// Grenade flight: gravity, bounces off the ground, the pillars and the map's objects (a Roller
/// hops toward its drive and stops at walls, play_roller.rs), the blast when the fuse ends (or at
/// the first contact, timer 0), or when something sets it off (`Grenade::set_off`).
#[allow(clippy::too_many_arguments)]
fn fly_grenades(
    mut commands: Commands,
    time: Res<Time>,
    mut player: ResMut<Player>,
    mut squad: ResMut<Squad>,
    mut game: ResMut<GameData>,
    kits: Option<Res<GrenadeKits>>,
    mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>,
    (mut images, mut materials): (ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
    mut grenades: Query<(Entity, &mut Grenade, &mut Transform, Option<&super::roller::Roller>)>,
    (mut blasts, mut decals, mut delayed, mut tint, mut gas, mut bolts, mut rings, mut objects, mut effects): (ResMut<super::pickups::Blasts>, ResMut<super::fx::DecalRequests>,
                                                               ResMut<DelayedBlastParts>, ResMut<ScreenTint>, ResMut<super::gas::GasClouds>,
                                                               ResMut<super::energy::BoltRequests>, ResMut<super::sonic::RingRequests>,
                                                               ResMut<super::scenery::ObjectBlasts>, ResMut<super::effects::EffectSpawns>),
    test: Option<Res<super::testmap::TestMap>>,
    (mut detonated, mut seals): (Local<bool>, Local<u32>),
    mut trails: Query<(&ChildOf, &mut bf_viewer::ale_fx::AleEffect)>,
    mut spent: Query<(Entity, &mut Spent)>,
    difficulty: Res<Difficulty>,
) {
    let dt = frame_dt(&time);
    let p = &mut *player;
    // canisters left burning (see `stays`) go once their effects have run
    for (e, mut s) in &mut spent {
        s.left -= dt;
        if s.left <= 0.0 {
            commands.entity(e).despawn();
            if std::env::var("BF_GRENADE_LOG").is_ok() {
                println!("t {:.2}: {} canister gone", p.sim_time, s.label);
            }
        }
    }
    // blast sounds and decals whose delay is up
    delayed.0.retain_mut(|(left, id, volume)| {
        *left -= dt;
        if *left <= 0.0 {
            p.sound_queue.push((*id, *volume));
        }
        *left > 0.0
    });
    delayed.1.retain_mut(|(left, decal, at)| {
        *left -= dt;
        if *left <= 0.0 {
            decals.0.push((*decal, *at, GRENADE_DECAL_SCALE));
        }
        *left > 0.0
    });
    let Some(kits) = kits else { return };
    // blasts' damage whose delay is up: everyone in range is hurt. Damage max at the centre,
    // nothing at the radius; the thrower takes SELF_DAMAGE of a roll of min..max anywhere inside
    // it (the test map's instant kill: the squad dies to any blast that reaches them)
    let instant = test.as_ref().is_some_and(|t| t.instant_kill);
    let mut due = vec![];
    delayed.2.retain_mut(|d| {
        d.left -= dt;
        if d.left <= 0.0 {
            due.push((d.kind, d.at, d.thrower));
        }
        d.left > 0.0
    });
    for (kind, at, thrower) in due {
        let Some(kit) = kits.0.get(kind) else { continue };
        let (max, min) = (kit.blast.damage, kit.blast.damage_min.min(kit.blast.damage));
        let roll = p.random(1000) as f32 / 1000.0;
        let own = SELF_DAMAGE * (min + (max - min) * roll);
        let now = p.sim_time;
        if hurt_by_blast(p, &game.0, kit, at, own, thrower, false, &difficulty, now).is_some() {
            tint.0 = 0.0;
        }
        for u in squad.0.iter_mut() {
            hurt_by_blast(u, &game.0, kit, at, own, thrower, instant, &difficulty, now);
        }
    }
    // test hook: BF_TEST_DETONATE=<s> sets off every grenade out at that time (a Sentry with
    // nobody hostile about, a Roller before its fuse)
    let detonate = std::env::var("BF_TEST_DETONATE").ok().and_then(|v| v.parse::<f32>().ok())
        .is_some_and(|at| p.sim_time >= at && !*detonated);
    *detonated |= detonate;
    // (the world's cutscene bit, world+0xc50 bit 4: a script's 122 sets it, its 123 clears it)
    let cutscene = super::script::in_cutscene();
    // (#692) the map editor's ground has lost its last hole since the last frame: what fell through it goes (below)
    let sealed = if super::editor_edge::sealed(&mut seals) { world::arena() } else { None };
    for (e, mut g, mut tr, roller) in &mut grenades {
        let Some(kit) = kits.0.get(g.kind) else { continue };
        // (#674) one fallen out of the world past the edge of a map that ends at its ground: taken out, with no blast
        // (play_editor_edge.rs `fallen_out`); and one down where it fell through a hole in the editor's ground when its last
        // hole went (#692): with no hole left the flat floor's height would put it back up on the ground (`buried`)
        let buried = sealed.as_ref().is_some_and(|a| super::editor_edge::buried(a, tr.translation));
        if buried || super::editor_edge::fallen_out(tr.translation) {
            let how = if buried { "was under the ground as its last hole went" } else { "fell out of the world" };
            super::editor_edge::log(Some(p.sim_time), &format!("{} {how} at {:.2}: taken out", kit.def.label, tr.translation));
            commands.entity(e).despawn();
            continue;
        }
        if detonate {
            g.fuse = 0.0;
            g.landed = true;
        }
        // the fuse (the grenade update 0x149420): it counts, and ends in the blast, only once the
        // grenade is out of the hand (+0x1bc bit 1, 0x149454: it's a Grenade once let go), armed by
        // a contact (+0x1dc bit 1, 0x1494b3: `landed`) and with no cutscene (0x1494be returns before
        // the subtraction while the world's cutscene bit is set: m09_b's Thermo waits out its
        // startup cinematic, todo/82 leads Round 2 Q1). A Sentry's own check sets it off directly
        let counts = g.landed && !cutscene;
        if counts {
            g.fuse -= dt;
        }
        if g.set_off || (counts && g.fuse <= 0.0) {
            let at = tr.translation;
            // (#387) its EVT_GRENADE_EXPLODED within the explosion's noise-factor (0x149704 -> FUN_0004d490), which a
            // brain hostile to the thrower re-posts as its gunfire at 80 m (play_hearing.rs `blast`): the controlled
            // character's own grenades, the thrower a grenade with a side doesn't name (`Thrown::team`)
            if g.team.is_none() && g.thrower == p.character {
                super::hearing::blast(p, &mut squad.0, at, kit.blast.noise_factor, &kit.def.label);
            }
            let burn = blast(&mut commands, &mut game.0, ale.as_deref_mut(), &mut images, &mut materials, kit, at, p, &mut delayed);
            // the explosion's effect type's own damage areas and shakes, the effect object's work
            // (play_effects.rs, #373: the Molotov's cloud h_1a256542, 78 FLAME a second for 1 s),
            // beside the explosion's own Damage below; its look is the blast's, above. By the
            // game's rules (`Rules::Game`): FUN_000d9a20 makes the weapon blast (0x22bfc0, at
            // 0xd9cdc) and the explosion's effect (0x22cea0, at 0xd9cf3) in the same pass, and the
            // effect ticks from its spawn; the blast object's delay (+0x2c, FUN_00225220) gates the
            // blast's own gather and deal alone (DAMAGE_DELAY below), not the effect. It has no owner,
            // as in the game: the blast takes the whole hit, its thrower and his slot included, the
            // effect only its type and its place, so what the cloud kills is nobody's kill (#916)
            if !kit.blast_fx.damage.is_empty() || !kit.blast_fx.shakes.is_empty() {
                effects.0.push(super::effects::EffectSpawn::new(kit.blast.blast_effect, at).without_look());
            }
            // its damage, DAMAGE_DELAY later. None from a blast without damage (the Light), whose
            // canister stays where it lies while its effects burn (see `stays`); one whose damage
            // is dealt over time (h_04ea9251 > 0: the Gas, whose recording shows no damage at
            // once) leaves its poison cloud instead (play_gas.rs)
            let (radius, max) = (kit.blast.blast_radius, kit.blast.damage);
            if stays(kit) {
                commands.entity(e).remove::<Grenade>().insert(Spent { left: burn, label: kit.def.label.clone() });
                for (parent, mut fx) in &mut trails {
                    if parent.parent() == e {
                        fx.active = false;
                    }
                }
                continue;
            }
            commands.entity(e).despawn();
            if max <= 0.0 || radius <= 0.0 {
                continue;
            }
            if kit.blast.damage_time > 0.0 {
                gas.release(g.kind, at, g.thrower, p.sim_time);
                continue;
            }
            // loose pickups are thrown by blasts that hurt, and breakable scenery takes their
            // damage DAMAGE_DELAY later (play_scenery.rs; the Energy's and the Sonic's too, as a
            // plain blast: a simplification)
            blasts.0.push((at, radius));
            // (dealt by the thrower, grenade+0x1e4: 0x149520's hit +0x34; none for one thrown by
            // no one, `OTHER`: what an object it kills keeps, #492; with the player's slot for his
            // own throw, grenade+0x1ec, #214)
            objects.0.push(super::scenery::ObjectBlast { left: DAMAGE_DELAY, at, radius, damage: max, damage_type: kit.blast.damage_type,
                                                        label: kit.def.label.clone(), flat: false,
                                                        by: (g.thrower < OTHER).then_some(Who::Squad(g.thrower)), slot: g.thrower < OTHER });
            // the Energy's damage comes with its bolts (play_energy.rs)
            if super::energy::releases_bolts(kit) {
                // (from where it went off in the void, past the edge of a map that ends at its ground, over a hole
                // in the editor's ground or deep under that ground, as its blast: `blast`, #674, #692)
                let past = world::arena().is_some_and(|a| super::editor_edge::in_void(&a, at.x, at.z, at.y + 0.5));
                let floor = if past { at.y } else { floor_y(at.x, at.z, at.y + 0.5, world::Body::Thing) };
                bolts.0.push((g.kind, Vec3::new(at.x, floor, at.z), g.thrower));
                continue;
            }
            // the Sonic's comes with its ring (play_sonic.rs)
            if super::sonic::carries_damage(kit) {
                rings.0.push((g.kind, at, g.thrower));
                continue;
            }
            delayed.2.push(PendingDamage { left: DAMAGE_DELAY, kind: g.kind, at, thrower: g.thrower });
            continue;
        }
        // (a Roller rests on the ground and meets walls by its own ball's radius, its archetype's
        // sphere: 0.19 m; the others by GRENADE_RADIUS)
        let radius = roller.map_or(GRENADE_RADIUS, |r| r.radius_m);
        // (a wall stops a Roller with no bounce: take17 / take18 stop it within 0.05 s at the gate's
        // panel, it settles back 0.15 m at most and stays against it, pressed toward its point)
        let rebound = if roller.is_some() { 0.0 } else { 0.5 };
        g.velocity.y -= GRENADE_GRAVITY * dt;
        // (as the step begins: a face the step goes through turns it from these, `through`, #917)
        let (v0, spin0) = (g.velocity, g.spin);
        let speed = g.velocity.length();
        let mut pos = tr.translation + g.velocity * dt;
        let floor = floor_y(pos.x, pos.z, tr.translation.y, world::Body::Thing) + radius;
        let mut hit = false;
        // (where a floor or a side stopped it this step: its first contact there counts only if the step went through no
        // face on the way, `through`, below)
        let mut met = None;
        // (a step into the terrain's side, which the floor under its height doesn't find: #194's
        // sculpted ground, `into_terrain`; a cave's wall or ceiling, #714's volume ground, `into_rock`)
        let side = into_terrain(tr.translation, pos, radius).or_else(|| into_rock(tr.translation, pos, radius));
        if let Some((at, _)) = side {
            pos = at;
        }
        // (#917) a floor found there can be an underside seen from below (`underside`): not met
        let under = side.is_none() && pos.y < floor && world::arena().is_some_and(|a| underside(&a, tr.translation, pos, floor, radius));
        if side.is_some() || (pos.y < floor && !under) {
            if side.is_none() {
                pos.y = floor;
            }
            hit = true;
            met = Some(pos);
            if let Some(r) = roller {
                // a Roller hops off again, its way along the ground taken toward its drive
                // (play_roller.rs `hop`: the takes' ball flies straight between ground contacts)
                let before = Vec2::new(g.velocity.x, g.velocity.z).length();
                let normal = side.map_or_else(|| super::roller::ground_normal(pos.x, pos.z, tr.translation.y), |(_, n)| n);
                if super::roller::hop(&mut g.velocity, r.drive, normal) && std::env::var("BF_ROLLER_LOG").is_ok() {
                    println!("t {:.2}: Roller contact at {pos:.2}: {before:.2} -> {:.2} m/s along the ground, drive {:.2} m/s", p.sim_time,
                             Vec2::new(g.velocity.x, g.velocity.z).length(), r.drive.length());
                }
            } else if let Some((_, n)) = side {
                off_face(&mut g, n);
            } else if g.velocity.y < 0.0 {
                g.velocity.y = -g.velocity.y * RESTITUTION;
                g.velocity.x *= GROUND_FRICTION;
                g.velocity.z *= GROUND_FRICTION;
                g.spin *= GROUND_FRICTION;
                if g.velocity.y < REST_SPEED {
                    g.velocity.y = 0.0;              // resting: roll to a stop
                }
            }
        }
        if let Some(r) = roller {
            // its rolling sound, again and again once it's down, fading with distance; and its
            // turn as it rolls, with its drive (the game's ball spins with its push)
            g.spin = super::roller::spin(r);
            if g.landed || met.is_some() {
                g.roll_sound -= dt;
                if g.roll_sound <= 0.0 && kit.def.object_sound != 0 {
                    g.roll_sound = ROLL_SOUND_EVERY;
                    let d = pos.distance(p.position);
                    let volume = 0.8 * (1.0 - (d - ROLL_SOUND_NEAR) / (ROLL_SOUND_FAR - ROLL_SOUND_NEAR)).clamp(0.0, 1.0);
                    if volume > 0.0 {
                        p.sound_queue.push((kit.def.object_sound, volume));
                    }
                }
            }
        }
        for c in pillars() {
            let half = 0.3 + radius;
            let d = pos - c;
            if d.x.abs() < half && d.z.abs() < half && pos.y < c.y + 1.5 {
                // push out along the shallower axis and reflect
                hit = true;
                if half - d.x.abs() < half - d.z.abs() {
                    pos.x = c.x + half * d.x.signum();
                    g.velocity.x = -g.velocity.x * rebound;
                } else {
                    pos.z = c.z + half * d.z.signum();
                    g.velocity.z = -g.velocity.z * rebound;
                }
            }
        }
        // a Roller's move along the ground is swept for walls first: pushed out after the move, a
        // ball whose middle went past the middle of a thin wall (e34's gate panel, take17 / take18)
        // came out on the far side
        if let (Some(_), Some(a)) = (roller, world::arena()) {
            let from = tr.translation;
            let step = Vec3::new(pos.x - from.x, 0.0, pos.z - from.z);
            let len = step.length();
            if len > 1e-4 {
                let dir = step / len;
                if let Some((t, n)) = a.ray_normal(from, dir, len + radius).filter(|(_, n)| n.y.abs() < super::roller::WALL_NORMAL) {
                    hit = true;
                    let back = (t - radius).clamp(0.0, len);
                    pos.x = from.x + dir.x * back;
                    pos.z = from.z + dir.z * back;
                    let n = Vec2::new(n.x, n.z).normalize_or_zero();
                    let v = Vec2::new(g.velocity.x, g.velocity.z);
                    let vn = v.dot(n);
                    if vn < 0.0 {
                        let v = v - n * vn;
                        g.velocity.x = v.x;
                        g.velocity.z = v.y;
                    }
                }
            }
        }
        // the map's objects: push out and bounce off
        if let Some(a) = world::arena() {
            let at = Vec2::new(pos.x, pos.z);
            let q = a.push_out(at, radius, pos.y - radius, pos.y + radius, 0.0, world::Body::Thing);
            if q != at {
                hit = true;
                off_wall(&mut g.velocity, (q - at).normalize_or_zero(), rebound);
                pos.x = q.x;
                pos.z = q.y;
            }
        }
        // (#917) the rules above look at where the step ends, so a fast grenade can have gone through a wall, a ledge or a
        // roof to a place past it: it's met where it went through (`meet_faces`); what stopped it above is past what it
        // went through, so no contact was made with it
        if let Some((at, contact)) = world::arena().and_then(|a| meet_faces(&a, &mut g, tr.translation, pos, radius, rebound, roller.map(|r| r.drive), (v0, spin0), dt)) {
            pos = at;
            hit = true;
            met = contact;
        }
        // (#917) one that goes nowhere at speed is caught there: at rest, armed (`caught`)
        if caught(&mut g, pos, dt) {
            (g.velocity, g.spin) = (Vec3::ZERO, Vec3::ZERO);
            hit = true;
            met = Some(pos);
        }
        // the first contact, where it ended: it arms the fuse and the squad dives from it
        if let Some(at) = met {
            first_contact(&mut g, at, kit, p, &mut squad);
        }
        // timer 0: off at the first contact, where it is (no bounce)
        if hit && kit.on_contact() {
            g.landed = true;
            g.fuse = 0.0;
        }
        // into a liquid (#5): its splash, by its mesh's radius (play_liquids.rs; the liquids aren't
        // solid, so it goes on down to the bed)
        if let Some(a) = world::arena() {
            if let Some((t, at, slot)) = super::liquids::object_enters(&a, &mut g.wet, tr.translation, pos, radius, kit.splash_radius, speed) {
                super::liquids::splash(p, &t, slot, at);
                if std::env::var("BF_GRENADE_LOG").is_ok() || std::env::var("BF_LIQUID_LOG").is_ok() {
                    println!("t {:.2}: {} into a liquid (type {}) at {speed:.1} m/s: a {} splash at {at:.2} (r {:.3}): effect h_{:08x}, sound {:08x}",
                             p.sim_time, kit.def.label, t.kind, if slot == bf_viewer::bf::character::LIQUID_BIG_SPLASH { "big" } else { "small" }, kit.splash_radius,
                             t.effects[slot], t.sounds[slot]);
                }
            }
        }
        tr.translation = pos;
        let spin = g.spin * dt;
        if spin.length_squared() > 1e-8 {
            tr.rotation = Quat::from_scaled_axis(spin) * tr.rotation;
        }
    }
}

/// A grenade's first contact, at `pos` (the contact handler 0x149510: it arms the fuse, +0x1dc bit 1): its line in
/// BF_GRENADE_LOG and the squadmates' dive; nothing on the contacts after.
fn first_contact(g: &mut Grenade, pos: Vec3, kit: &GrenadeKit, p: &Player, squad: &mut Squad) {
    if !g.landed {
        if std::env::var("BF_GRENADE_LOG").is_ok() {
            // (from the controlled character for his own throws; an AI thrower's from where it left the hand: the
            // controlled character isn't the thrower, and the thrower moves on)
            let (origin, from) = if g.team.is_some() { (g.from, "the hand it left") } else { (p.position, "the thrower") };
            println!("t {:.2}: {} down {:.2} s after leaving the hand, {:.1} m from {from}", p.sim_time, kit.def.label,
                     p.sim_time - g.launched, Vec2::new(pos.x - origin.x, pos.z - origin.z).length());
        }
        // squadmates close by dive away from a thrown one (EVT_GRENADE_NEAR ->
        // GOAL_DIVE); not from one set down (a Roller, a Sentry). The test map's NPCs set
        // to fight dive too; its dummies stand where they were put
        // (an AI thrower's only for those hostile to its side: EVT_GRENADE_NEAR's scan takes
        // a hostile's grenade within 10 m, a friend's within 7, FUN_00043f00; the friends'
        // dive isn't in the demo, #386)
        if !kit.placed() {
            let side = g.team;
            for m in squad.0.iter_mut().filter(|m| !m.dead && m.npc.is_none_or(|n| n.fight) && m.position.distance(pos) < DIVE_RADIUS
                                                   && side.is_none_or(|t| damage::hostile(t, m.team))) {
                m.dive_from = Some(pos);
            }
        }
    }
    g.landed = true;
}

/// Off a face of normal `n` (facing the side the grenade meets it from) by the floor's rule along its normal:
/// RESTITUTION of the speed into it back out, GROUND_FRICTION of the speed along it and of the spin kept, none back out
/// under the floor's resting speed; nothing for one leaving it.
fn off_face(g: &mut Grenade, n: Vec3) {
    let into = g.velocity.dot(n);
    if into < 0.0 {
        let along = g.velocity - n * into;
        let out = -into * RESTITUTION;
        g.velocity = along * GROUND_FRICTION + if out < REST_SPEED { Vec3::ZERO } else { n * out };
        g.spin *= GROUND_FRICTION;
    }
}

/// Off a wall as the walls' push turns a grenade: the speed into it along the ground (`n` the wall's way out on the
/// ground, x and z) taken out, and `rebound` of it back out.
fn off_wall(velocity: &mut Vec3, n: Vec2, rebound: f32) {
    let v = Vec2::new(velocity.x, velocity.z);
    let vn = v.dot(n);
    if vn < 0.0 {
        let v = v - n * vn * (1.0 + rebound);
        velocity.x = v.x;
        velocity.z = v.y;
    }
}

/// (#917) Off a face too steep to stand on that a grenade's step went through (`through`), `n` its normal toward the side it
/// came from: off a wall (`off_wall`), then what is still into the face taken out along its whole normal, so it slides down.
/// A wall's turn alone keeps the fall speed, which goes into a leaning face (65 to 90 degrees): every step went into it
/// again, was put back where it began, and the grenade hung beside the face, unarmed, its fall speed growing (1018 of 10656
/// throws from round m09_a's start hung over a second, 379 of them never armed). Reloaded's own, as `through`.
fn off_steep(velocity: &mut Vec3, n: Vec3, rebound: f32) {
    off_wall(velocity, Vec2::new(n.x, n.z).normalize_or_zero(), rebound);
    let into = velocity.dot(n);
    if into < 0.0 {
        *velocity -= n * into;
    }
}

/// (#917) Whether the floor under a step's `end`, at height `floor`, is an underside seen from below: the way from `from` to
/// that height goes through a face where the flight's own, to `end`, goes through none. A slanted roof is such: under the
/// new place it's lower than the grenade was, so the floor rule put the step's end over it, and the grenade hung under it,
/// its speed growing, on a climbing throw's way up under an overhang (the one that hung longest on mp2 hung 3.9 s).
fn underside(a: &world::Arena, from: Vec3, end: Vec3, floor: f32, radius: f32) -> bool {
    through(a, from, Vec3::new(end.x, floor, end.z), radius).is_some() && through(a, from, end, radius).is_none()
}

/// (#917) The faces a grenade's step from `from` to `end` (where the flight's rules left it) meets (`through`): None where
/// it meets none, else where it is now and where it was met by a floor, a roof or two faces at once (armed by it as by a
/// floor), from the velocity and the spin the step began with (`began`), a step of `dt` s. It's put at the face and turned
/// off it: a steep face (a wall by the 65-degree rule) as a wall turns it, then slid down (`off_steep`), anything else by
/// the floor's rule along the normal (a Roller, `drive` its drive, hops). With the ball against the face where the step
/// began (`TOUCH`) there is no putting it back along the step, so it goes along the face instead, by the flight's own step
/// (the walls' push is no motion: taken along a face it lifted a grenade metres up a crack); with a second face in that way
/// too (a crack, a corner), along the line they meet in, or nowhere. Without this, a grenade within its radius of a face it
/// was going into was put back where it began step after step, and hung there, its speed growing: 6 of 267 random throws on
/// five maps froze in mid-air, one never going off. Reloaded's own, as `through`.
#[allow(clippy::too_many_arguments)]
fn meet_faces(a: &world::Arena, g: &mut Grenade, from: Vec3, end: Vec3, radius: f32, rebound: f32, drive: Option<Vec2>, began: (Vec3, Vec3), dt: f32) -> Option<(Vec3, Option<Vec3>)> {
    let (at, n) = through(a, from, end, radius)?;
    (g.velocity, g.spin) = began;
    let mut contact = None;
    if n.y.abs() < world::FLOOR_NORMAL {
        off_steep(&mut g.velocity, n, rebound);
    } else {
        contact = Some(at);
        match drive {
            Some(drive) => {
                super::roller::hop(&mut g.velocity, drive, n);
            }
            None => off_face(g, n),
        }
    }
    let mut pos = at;
    if at.distance(from) < TOUCH {
        let step = began.0 * dt;
        let slid = from + step - n * step.dot(n).min(0.0);
        match through(a, from, slid, radius) {
            None => pos = slid,
            Some((_, m)) => {
                // (between two faces: along where they meet, or stopped between them; armed by it, as the game's grenade
                // by any contact)
                let crease = n.cross(m).normalize_or_zero();
                let along = from + crease * step.dot(crease);
                if through(a, from, along, radius).is_none() {
                    pos = along;
                    g.velocity = crease * g.velocity.dot(crease);
                } else {
                    (g.velocity, g.spin) = (Vec3::ZERO, Vec3::ZERO);
                }
                contact = Some(pos);
            }
        }
    }
    Some((pos, contact))
}

/// (#917) The last resort against a grenade that goes nowhere: whether, at `pos` after a step of `dt` s, it has stayed
/// within `HELD_RADIUS` of one place for `HELD_TIME` while faster than `HELD_SPEED`. Faces that meet (a crevice, a roof
/// over a floor) or the walls' pushes can hold it between them, turning its speed to and fro without letting it move;
/// its speed then only grows. It rests where it is (the caller stops it and arms it), rather than hang there.
/// Reloaded's own.
fn caught(g: &mut Grenade, pos: Vec3, dt: f32) -> bool {
    if pos.distance(g.anchor) > HELD_RADIUS || g.velocity.length() < HELD_SPEED {
        (g.anchor, g.held) = (pos, 0.0);
        return false;
    }
    g.held += dt;
    g.held >= HELD_TIME
}

/// (#917) Where a grenade's step from `from` to `to` (its middle, `radius` its ball's), `to` where the flight's rules
/// left it, met a face of the world: the first face the step's ray meets (`Arena::ray_normal`, the shots' ray: the
/// terrain, the objects and the flat floor, neither the blockers nor the liquids, `Body::Thing`'s), a floor if the middle
/// gets to it by `to`, a wall or a roof if the ball goes `FACE_SLACK` into it; the grenade put where its ball meets it, its middle `radius` off
/// the face back along the step (so one that went through a floor at a wall's foot isn't left on the wall's plane and let
/// through it, as one grazing throw in 2088 at 60 fps was), with the face's normal, facing back along the step. None where
/// it meets nothing: a floor the rules put it on is under `to`, and a wall they pushed it off is short of the way. A wall
/// counts when the ball gets there (`FACE_REACH`): counting only those the middle crossed, a grenade wedged in a narrow
/// place crept in a millimetre at a time until a step began within the ray's own millimetre of a face and went through it.
/// A floor is left to the floor's rule, which keeps the ball on it. Without this the floor's
/// check looked under `to`'s own place alone and the walls' push met a wall within the ball's radius of `to`, so a
/// grenade at 25 m/s (0.4 m a step at 60 fps, 1.7 m at a capture's 15) went through a thin wall, a ledge or a roof and
/// flew on where nothing was: on mp1 a Frag thrown steeply down beside start_point1 passed the parapet at z 21.2 and fell
/// 18 m into the chasm. Reloaded's own, as `into_terrain`: the game's grenade is an Ipion body (FUN_0016a250's world),
/// which meets every face.
fn through(a: &world::Arena, from: Vec3, to: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let step = to - from;
    let len = step.length();
    if len < 1e-4 {
        return None;
    }
    let dir = step / len;
    let (t, n) = a.ray_normal(from, dir, len + radius * FACE_REACH)?;
    let back = t - radius / dir.dot(n).abs().max(1e-3);
    let reached = if n.y >= world::FLOOR_NORMAL { t < len } else { back < len - radius * FACE_SLACK };
    reached.then(|| (from + dir * back.max(0.0), n))
}

/// Where a grenade let go at `pos` by a character whose feet are at `feet` starts: on his side of any face between his axis
/// and the hand (the hand through a wall he's up against, or the throw's move along the world's axes, `throw_nudge`, taking
/// it over one), where without it the flight began past the wall (#917). The ray starts inside his body's cylinder,
/// `RELEASE_UNDER_HEAD` under its top: the hand is about 2 m up, over it, and a ray from the hand's height started in a low
/// roof and met none.
pub fn release_point(feet: Vec3, pos: Vec3) -> Vec3 {
    let from = feet + Vec3::Y * (super::BODY_HEIGHT - RELEASE_UNDER_HEAD);
    world::arena().and_then(|a| through(&a, from, pos, GRENADE_RADIUS)).map_or(pos, |(at, _)| at)
}

/// Whether a grenade's canister stays where it lies after it goes off, until its effects have
/// burnt out: one whose explosion does no damage (the Light, Damage 0-0: the recording's flares
/// lie under their beams, lg 1062-1085). The data has no flag for it (the Light's definition
/// differs from the Frag's only in names, its item kind h_e5f51266 and its hitpoints); the
/// other types' recordings show nothing left after the blast. An inference.
fn stays(kit: &GrenadeKit) -> bool {
    kit.blast.damage <= 0.0
}

/// A blast of `kit` at `at` on the corpse `u`: the damage handler's shove request and the
/// explosion's own push of the root body (FUN_00224a90, its Damage max as the blast's damage:
/// play_ragdoll.rs `blast_corpse`, #259, #307), the request's magnitude what the blast deals a
/// living body at the root's distance (`hurt_by_blast`'s rule and factors). With no cover test, as
/// the grenades' blasts hurt the living here (their rule is the demo's until #112 gives them the
/// game's: its ray from the blast to the body). The request's factor is 0 and its type the
/// blast's: an explosion's (10) is raised to 3 by FUN_00127c60 and throws every body (take10's
/// Frag), the Energy's (6) isn't and lifts the root alone (#366's take06: 3.3 m/s). The Energy's
/// bolts call it too (play_energy.rs).
pub(super) fn blast_on_corpse(u: &mut Player, game: &Game, kit: &GrenadeKit, at: Vec3, thrower: usize, difficulty: &Difficulty) {
    let (radius, max) = (kit.blast.blast_radius, kit.blast.damage);
    let root = u.body_at.unwrap_or(u.position);
    let k = (1.0 - root.distance(at) / radius).max(0.0);
    let mut hit = Hit::new(max * k, "Damage max x (1 - d / r)", kit.blast.damage_type).source(Who::Squad(thrower));
    let damage = hit.on(u, game, difficulty);
    ragdoll::blast_corpse(u, at, radius, max, kit.blast.push, damage, kit.blast.damage_type, |_| true);
}

/// One character hurt by a blast of `kit` at `at`, if they're alive and within its radius:
/// Damage max falling to nothing at the radius, the thrower `own` anywhere inside it (the
/// test map's instant kill, `kill`, kills anyone else), times the character's difficulty step
/// and factor for the explosion's damage-type (play_damage.rs: a blast reaches a character's
/// handler 0x125600 as every hit does); thrown back and up by as much. `own` is an amount
/// measured on the takes' squad (STANDARD), which holds their step already: it's divided by it
/// (`damage::footage_squad_step`) and comes out as measured there. A corpse isn't hurt: its
/// ragdoll takes the blast's push (`ragdoll::blast_corpse`). Returns the damage dealt (None if
/// none: out of reach, dead, or no damage).
#[allow(clippy::too_many_arguments)]
pub(super) fn hurt_by_blast(u: &mut Player, game: &Game, kit: &GrenadeKit, at: Vec3, own: f32, thrower: usize, kill: bool,
                            difficulty: &Difficulty, now: f32) -> Option<f32> {
    let (radius, max) = (kit.blast.blast_radius, kit.blast.damage);
    if u.dead {
        blast_on_corpse(u, game, kit, at, thrower, difficulty);
        return None;
    }
    let d = u.position.distance(at);
    if d >= radius {
        return None;
    }
    let k = 1.0 - d / radius;
    let away = Vec3::new(u.position.x - at.x, 0.0, u.position.z - at.z).normalize_or(Vec3::X);
    // (the thrower is the squad's: a test map NPC of their character isn't them)
    let own_blast = u.who() == Who::Squad(thrower);
    // (the player's slot on its record: his own throw's, the grenade's +0x1ec set at the throw; the
    // thrower is a squad member only for the player's throws, OTHER for an AI's and a level's, #214)
    let mut hit = if own_blast {
        Hit::new(own / footage_squad_step(game), "the thrower's share", kit.blast.damage_type)
    } else {
        Hit::new(max * k, "Damage max x (1 - d / r)", kit.blast.damage_type)
    }.source(Who::Squad(thrower)).from_slot(thrower < OTHER);
    let dealt = hit.on(u, game, difficulty);
    let dealt = if kill && !own_blast { enemies::lethal(u).max(dealt) } else { dealt };
    if dealt <= 0.0 {
        return None;
    }
    hit.report(u, game, now);
    hurt(u, game, dealt, chatter::Cause::hit(&hit), (away * 6.0 + Vec3::Y * 4.0) * k, u.position + Vec3::Y * 1.0, -1);
    // (a kill's own shoves on the body, play_ragdoll.rs `death_shoves`: the blast's record has no
    // part, FUN_00224a90 gives it the character's root as the body struck and the root's place
    // as the point, the way from the blast's centre to it (take06 at the feet: up and away,
    // take07 2.5 m off: away), and a push of 2 when its weapon's is 0, FUN_0022c4d0)
    if u.dead {
        let push = if kit.blast.push > 0.0 { kit.blast.push } else { 2.0 };
        let root = super::missile::root_point(u);
        ragdoll::death_shoves(u, ragdoll::Target::Root, root, (root - at).normalize_or(Vec3::Y), dealt, kit.blast.damage_type, push);
    }
    if std::env::var("BF_COMBAT_LOG").is_ok() {
        println!("{} blast at {d:.1} m: {} takes {dealt:.1} -> {:.1} / {:.0}", kit.def.label, unit_name(u), u.health, u.max_health);
    }
    Some(dealt)
}

/// Where a grenade's step from `from` to `to` (its middle, `radius` its ball's) went into the side
/// of the terrain, and the terrain's normal there, facing back along the step (#194). The floor's
/// check (`floor_y` under `from`'s height) finds the terrain at `to` only when it's no higher than
/// `from`; a slope steeper than the grenade's flight (the map editor's sculpted hills, up to the
/// floors' 65 degrees and past them) rises over it in one step, and the grenade went on inside the
/// hill. This takes the step from over the terrain at `from`'s place to under it at `to`'s, the
/// terrain there higher than `from`: the grenade is put where the step meets the terrain first
/// (`Arena::ray_normal`, the shots' ray: the terrain or a placed object's face before it), its
/// radius off it along the normal. None where the floor's check takes it, where `from` was under
/// the terrain already (a level's tunnel under its terrain), or with no terrain at either place, so
/// a grenade that never meets the terrain's side flies as before. The demo's own: the game's grenade
/// is an Ipion body (FUN_0016a250's world), which meets the terrain from any side.
fn into_terrain(from: Vec3, to: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let a = world::arena()?;
    let (before, after) = (a.ground(from.x, from.z)?, a.ground(to.x, to.z)?);
    if after <= from.y || to.y - radius >= after || from.y - radius < before - SIDE_SLACK {
        return None;
    }
    let step = to - from;
    let len = step.length();
    if len < 1e-6 {
        return None;
    }
    let dir = step / len;
    // (a step from over the terrain to under it crosses it: with no face met on the way, to
    // rounding, it flies on as before)
    let (t, n) = a.ray_normal(from, dir, len + radius)?;
    Some((from + dir * t + n * radius, n))
}

/// Where a grenade's step from `from` to `to` (its middle, `radius` its ball's) met a face of the map
/// editor's volume ground from the air's side (#714, `Arena::ray_rock`: a wall, a ceiling, an
/// overhang's underside or a floor), and that face's normal: the grenade put its radius off it, to
/// bounce as off `into_terrain`'s slope (on a level face the floor's rule). In a cave `into_terrain`
/// finds nothing (the terrain's top is the rock's over it), the floor's check looks for a floor under
/// the grenade's height alone and the walls' push (`Arena::push_out`) leaves out ceilings and floors,
/// so a grenade thrown up in one went on into the rock over it, and one that came down a chamber's
/// wall rolled on into its bowl's rising side (#714's check: its blast 0.9 m into the rock). None
/// with no volume ground (`Arena::has_volume`: a map with none pays nothing more), and where the step
/// meets none of it. The demo's own, as `into_terrain`.
fn into_rock(from: Vec3, to: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let a = world::arena().filter(|a| a.has_volume())?;
    let step = to - from;
    let len = step.length();
    if len < 1e-6 {
        return None;
    }
    let dir = step / len;
    let (t, n) = a.ray_rock(from, dir, len + radius)?;
    Some((from + dir * t + n * radius, n))
}

/// A blast at `at`: the explosion's effect type (its ALE effects and light effect, run once on
/// the ground below, and its sounds, after their delay) and the bullet's impact sound; its
/// decal on the ground. Returns how long its effects run (s; the Light's phosphor_grenade: its
/// 30 s emitters and their last particles' 2 s).
#[allow(clippy::too_many_arguments)]
fn blast(commands: &mut Commands, game: &mut Game, ale: Option<&mut bf_viewer::ale_fx::AleAssets>, images: &mut Assets<Image>,
         materials: &mut Assets<StandardMaterial>, kit: &GrenadeKit, at: Vec3, p: &mut Player, delayed: &mut DelayedBlastParts) -> f32 {
    // (where it is, when a level has no floor under it: a grenade over a rock's face too steep to
    // be a floor found none, and its blast went to the flat floor's height, -1.05 m: a Roller on
    // e34's rock, #79. So too in the void, past the edge of a map that ends at its ground, #674, or over
    // a hole in the editor's ground or deep under that ground, #692: one that rolled off it, or into the
    // hole, goes off in the air there, not on the void's floor far down)
    let floor = match world::arena().filter(|a| !a.is_flat() || super::editor_edge::in_void(a, at.x, at.z, at.y + 0.5)) {
        Some(a) => a.floor_below(at.x, at.z, at.y + 0.5, world::Body::Thing).map_or(at.y, |f| f.0),
        None => floor_y(at.x, at.z, at.y + 0.5, world::Body::Thing),
    };
    let ground = Vec3::new(at.x, floor, at.z);
    let mut burn: f32 = 0.0;
    if let Some(ale) = ale {
        for &effect in kit.blast_fx.effects.iter().chain([&kit.blast_fx.light]).filter(|&&e| e != 0) {
            if let Some(fx) = ale.load_recorded(game, images, materials, effect) {
                let life = fx.duration();
                burn = burn.max(life);
                let seed = (ground.x * 977.0 + ground.z * 131.0) as u32;
                commands.spawn((Transform::from_translation(ground), Visibility::default(),
                                bf_viewer::ale_fx::AleEffect::once(fx, 0.0, seed), AleExpire(life)));
            }
        }
    }
    let volume = (1.0 - at.distance(p.position) / BLAST_HEARD).clamp(BLAST_QUIET, 1.0);
    for &(id, delay, _, _) in &kit.blast_fx.sounds {
        if delay > 0.0 {
            delayed.0.push((delay, id, volume));
        } else {
            p.sound_queue.push((id, volume));
        }
    }
    if kit.blast.impact_sound != 0 {
        p.sound_queue.push((kit.blast.impact_sound, volume));
    }
    if kit.blast.decal != 0 {
        delayed.1.push((DECAL_DELAY, kit.blast.decal, ground));
    }
    if std::env::var("BF_GRENADE_LOG").is_ok() {
        println!("t {:.2}: {} blast at {ground:.2}, {} effects + light {:08x}, sounds {:x?} + {:08x}, decal {:08x}, effects run {burn:.1} s", p.sim_time,
                 kit.def.label, kit.blast_fx.effects.len(), kit.blast_fx.light, kit.blast_fx.sounds, kit.blast.impact_sound, kit.blast.decal);
    }
    burn
}

/// sRGB stored value -> linear light.
fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// The linear-light factor that scales a picture's stored (sRGB) values by `s`: exact for a
/// stored value of TINT_GREY (the captures' ground is ~0.35-0.45), close round it. (The picture
/// is blended in linear light; the console scaled the stored values.)
fn tint_factor(s: f32) -> f32 {
    srgb_to_linear(TINT_GREY * s) / srgb_to_linear(TINT_GREY)
}

/// The red damage tint: a quad just in front of the camera, multiplied into the 3D picture (the
/// HUD is drawn after it), its green and blue TINT_LOW of the picture's stored values right after
/// the hurt, back to 1 over TINT_TIME. (The picture blends in linear light: a stored-value factor
/// s is the linear factor srgb(s), what `Color::srgb` gives.) One material per TINT_STEPS level,
/// swapped in (a material's new colour reaches the screen a frame late, a swap at once); the
/// quad stays shown, white when there's no tint (shown on the hurt, it came a frame late too),
/// leaving the picture's alpha (the glare's keys) alone (`TintMaterial`).
fn tint(mut commands: Commands, time: Res<Time>, mut tint: ResMut<ScreenTint>, mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<TintMaterial>>,
        mut quads: Query<(&TintQuad, &mut MeshMaterial3d<TintMaterial>)>,
        camera: Query<Entity, With<MainCamera>>) {
    // the recording's factor at this time (linear between its game frames)
    let f = tint.0 * 30.0;
    let i = (f as usize).min(TINT_CURVE.len() - 1);
    let s = TINT_CURVE[i] + (TINT_CURVE[(i + 1).min(TINT_CURVE.len() - 1)] - TINT_CURVE[i]) * f.fract().min(1.0);
    let k = ((s - TINT_LOW) / (1.0 - TINT_LOW)).clamp(0.0, 1.0);
    tint.0 += frame_dt(&time);
    // (the level now: a quad made for a new camera, e.g. a new map, starts at it, not the deepest)
    let now = ((k * TINT_STEPS as f32).round() as usize).min(TINT_STEPS);
    let Ok((quad, mut mat)) = quads.single_mut() else {
        if let Ok(cam) = camera.single() {
            let steps = (0..=TINT_STEPS).map(|i| {
                let s = tint_factor(TINT_LOW + (1.0 - TINT_LOW) * i as f32 / TINT_STEPS as f32);
                materials.add(TintMaterial {
                    base: StandardMaterial { base_color: Color::linear_rgb(1.0, s, s), unlit: true, fog_enabled: false,
                                             alpha_mode: AlphaMode::Multiply, cull_mode: None, ..default() },
                    extension: KeepAlpha {},
                })
            }).collect::<Vec<_>>();
            commands.spawn((Mesh3d(meshes.add(Rectangle::new(4.0, 4.0))), MeshMaterial3d(steps[now].clone()), TintQuad(steps),
                            NotShadowCaster, Transform::from_xyz(0.0, 0.0, -TINT_DEPTH), Visibility::Inherited, ChildOf(cam)));
        }
        return;
    };
    let step = &quad.0[now];
    if mat.0 != *step {
        mat.0 = step.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A quad's two triangles from corner `a` along `u` and `v`, of material 0, for `Arena::with_piece`.
    fn quad(a: Vec3, u: Vec3, v: Vec3) -> [([Vec3; 3], u8); 2] {
        [([a, a + u, a + u + v], 0), ([a, a + u + v, a + v], 0)]
    }

    /// #917: a step that meets a face ends at it, `radius` off it: a capture's 1.7 m step through a thin wall, through a
    /// ledge it passes the edge of on the way down (where the floor's check, under the end's own place, finds only the floor
    /// far below), and up through a roof, and one whose ball gets there though its middle doesn't; a step short of a face is
    /// left alone.
    #[test]
    fn a_step_through_a_face_is_met_there() {
        let (up, across) = (Vec3::Y * 3.0, Vec3::Z * 4.0);
        let tris: Vec<_> = [
            // a thin wall across x = 2, a ledge at y = 2 over x 6 to 8, a roof at y = 5 over x 10 to 12
            quad(Vec3::new(2.0, 0.0, -2.0), up, across),
            quad(Vec3::new(6.0, 2.0, -2.0), Vec3::X * 2.0, across),
            quad(Vec3::new(10.0, 5.0, -2.0), Vec3::X * 2.0, across),
        ].concat();
        let a = world::Arena::flat(0.0).with_piece(&tris, Mat4::IDENTITY).0;
        let met = |from: Vec3, to: Vec3| through(&a, from, to, GRENADE_RADIUS);
        // the wall: met 6 cm short of it, its normal back along the step
        let (at, n) = met(Vec3::new(1.0, 1.0, 0.0), Vec3::new(2.7, 1.0, 0.0)).unwrap();
        assert!((at.x - (2.0 - GRENADE_RADIUS)).abs() < 1e-4 && (n + Vec3::X).length() < 1e-4, "{at} {n}");
        assert!(met(Vec3::new(1.0, 1.0, 0.0), Vec3::new(1.9, 1.0, 0.0)).is_none(), "short of it");
        // its side gets there with its middle 3 cm short: met all the same
        let (at, _) = met(Vec3::new(1.0, 1.0, 0.0), Vec3::new(1.97, 1.0, 0.0)).unwrap();
        assert!((at.x - (2.0 - GRENADE_RADIUS)).abs() < 1e-4, "{at}");
        // the ledge: down past its edge at x = 8 to below it, the end over the floor far down
        let (at, n) = met(Vec3::new(7.0, 3.0, 0.0), Vec3::new(8.4, 1.2, 0.0)).unwrap();
        assert!((at.y - (2.0 + GRENADE_RADIUS)).abs() < 1e-4 && (n - Vec3::Y).length() < 1e-4, "{at} {n}");
        assert!(met(Vec3::new(7.0, 3.0, 0.0), Vec3::new(8.6, 2.1, 0.0)).is_none(), "over it");
        // the roof, met from below
        let (at, n) = met(Vec3::new(11.0, 4.0, 0.0), Vec3::new(11.0, 5.5, 0.0)).unwrap();
        assert!((at.y - (5.0 - GRENADE_RADIUS)).abs() < 1e-4 && (n + Vec3::Y).length() < 1e-4, "{at} {n}");
        // the flat floor under everything, met from above
        let (at, n) = met(Vec3::new(20.0, 0.5, 0.0), Vec3::new(20.0, -0.5, 0.0)).unwrap();
        assert!((at.y - GRENADE_RADIUS).abs() < 1e-4 && (n - Vec3::Y).length() < 1e-4, "{at} {n}");
        // a floor ending just past a wall that stands a little over it (mp1's parapet's foot): a step under the wall and
        // through the floor past its plane is left before the wall, not on it
        let corner: Vec<_> = [quad(Vec3::new(0.0, 0.0, -2.0), Vec3::X * 2.01, across), quad(Vec3::new(2.0, 0.002, -2.0), up, across)].concat();
        let b = world::Arena::flat(-10.0).with_piece(&corner, Mat4::IDENTITY).0;
        let (at, n) = through(&b, Vec3::new(1.9005, 0.1, 0.0), Vec3::new(2.1, -0.0995, 0.0), GRENADE_RADIUS).unwrap();
        assert!(at.x < 2.0 - 0.05 && (n - Vec3::Y).length() < 1e-4, "{at} {n}");
    }

    /// #1018, #997: a grenade's step stops at a thin closed door. A slab 0.24 m thick (e16's gate h_06676419 is 0.36 m), a
    /// hard throw's steps at 15, 30 and 60 fps (1.7, 0.85 and 0.43 m), straight and 35 degrees off square, from starts 5 cm
    /// apart over one step: each that gets the ball to the near face is put there, the rest are left. A step passing 10 cm
    /// beside its end is left alone. And a door in a cell of the arena's index the step only clips is met too (#997: the ray
    /// never looked in it, and the grenade flew through).
    #[test]
    fn a_grenade_stops_at_a_thin_door() {
        let (up, across) = (Vec3::Y * 3.0, Vec3::Z * 4.0);
        let slab: Vec<_> = [quad(Vec3::new(2.0, 0.0, -2.0), up, across), quad(Vec3::new(2.24, 0.0, -2.0), up, across)].concat();
        let a = world::Arena::flat(0.0).with_piece(&slab, Mat4::IDENTITY).0;
        let slant = 35f32.to_radians();
        for len in [1.7f32, 0.85, 0.43] {
            for way in [Vec3::X, Vec3::new(slant.cos(), 0.0, slant.sin())] {
                for k in 0..=(len / 0.05) as u32 {
                    let away = k as f32 * 0.05;
                    let from = Vec3::new(2.0 - GRENADE_RADIUS - away, 1.0, -0.5);
                    // (how far along the step the ball touches the face)
                    let touch = away / way.x;
                    let met = through(&a, from, from + way * len, GRENADE_RADIUS);
                    if touch < len - GRENADE_RADIUS * FACE_SLACK {
                        let (at, n) = met.unwrap_or_else(|| panic!("through it: {len} {way} {k}"));
                        assert!((at.x - (2.0 - GRENADE_RADIUS)).abs() < 1e-3 && (n + Vec3::X).length() < 1e-4, "{len} {way} {k}: {at} {n}");
                    } else {
                        assert!(met.is_none(), "short of it: {len} {way} {k}");
                    }
                }
            }
            let beside = Vec3::new(2.0 - len * 0.5, 1.0, 2.1);
            assert!(through(&a, beside, beside + Vec3::X * len, GRENADE_RADIUS).is_none(), "beside it: {len}");
        }
        // a thin door all in cell (1, 0), in the plane x + z = 4: a step from (1.2, 1, 1) towards +x +z meets it 1.27 m along,
        // in a stretch of that cell 0.28 m long
        let door = [([Vec3::new(2.02, 0.5, 1.98), Vec3::new(2.18, 0.5, 1.82), Vec3::new(2.10, 1.6, 1.90)], 0)];
        let b = world::Arena::flat(0.0).with_piece(&door, Mat4::IDENTITY).0;
        let (from, way) = (Vec3::new(1.2, 1.0, 1.0), Vec3::new(1.0, 0.0, 1.0).normalize());
        let (at, n) = through(&b, from, from + way * 1.7, GRENADE_RADIUS).expect("the door is met");
        let face = from + way * (1.8 / std::f32::consts::SQRT_2 - GRENADE_RADIUS);
        assert!((at - face).length() < 1e-3 && (n + way).length() < 1e-4, "{at} {n}");
    }

    /// #917: a wall's turn takes the speed into it out and `rebound` of it back out, along the ground; a face's the
    /// floor's rule along its normal; a steep face's leaves only the speed along it.
    #[test]
    fn a_face_turns_a_grenade_as_the_walls_and_the_floor_do() {
        let mut v = Vec3::new(4.0, -2.0, 3.0);
        off_wall(&mut v, -Vec2::X, 0.5);
        assert!((v - Vec3::new(-2.0, -2.0, 3.0)).length() < 1e-5, "{v}");
        off_wall(&mut v, -Vec2::X, 0.5);
        assert!((v - Vec3::new(-2.0, -2.0, 3.0)).length() < 1e-5, "leaving it: {v}");
        let mut g = Grenade::placed(0, 1.0, 0.0);
        (g.velocity, g.spin) = (Vec3::new(3.0, -10.0, 1.0), Vec3::ONE);
        off_face(&mut g, Vec3::Y);
        assert!((g.velocity - Vec3::new(0.9, 3.5, 0.3)).length() < 1e-5, "{}", g.velocity);
        // beside a face leaning 70 degrees, a fall keeps only its speed along the face (`off_steep`, #917)
        let n = Vec3::new(70f32.to_radians().sin(), 70f32.to_radians().cos(), 0.0);
        let mut v = Vec3::new(0.0, -10.0, 0.0);
        off_steep(&mut v, n, 0.5);
        assert!(v.dot(n).abs() < 1e-4 && v.y < -8.0, "{v}");
        assert!((g.spin - Vec3::splat(GROUND_FRICTION)).length() < 1e-5);
    }

    /// A grenade flown on `a` from `from` at `velocity` as `fly_grenades` flies one near a wall or a face: gravity, the floor's
    /// rule (`underside` and `off_face`, its bounce), the walls' push, `meet_faces` and `caught`, at steps of `dt` for 8 s;
    /// where it ended, its speed there, whether it met a floor (or was caught) and whether it was caught.
    fn flown(a: &world::Arena, from: Vec3, velocity: Vec3, dt: f32) -> (Vec3, f32, bool, bool) {
        let mut g = Grenade::placed(0, 1.0, 0.0);
        (g.velocity, g.spin, g.anchor) = (velocity, Vec3::ZERO, from);
        let (mut pos, mut met, mut held) = (from, false, false);
        for _ in 0..(8.0 / dt) as u32 {
            g.velocity.y -= GRENADE_GRAVITY * dt;
            let began = (g.velocity, g.spin);
            let mut to = pos + g.velocity * dt;
            let floor = a.floor_below(to.x, to.z, pos.y, world::Body::Thing).map_or(f32::MIN, |f| f.0) + GRENADE_RADIUS;
            if to.y < floor && !underside(a, pos, to, floor, GRENADE_RADIUS) {
                to.y = floor;
                met = true;
                off_face(&mut g, Vec3::Y);
            }
            let q = a.push_out(Vec2::new(to.x, to.z), GRENADE_RADIUS, to.y - GRENADE_RADIUS, to.y + GRENADE_RADIUS, 0.0, world::Body::Thing);
            if q != Vec2::new(to.x, to.z) {
                off_wall(&mut g.velocity, (q - Vec2::new(to.x, to.z)).normalize_or_zero(), 0.5);
                (to.x, to.z) = (q.x, q.y);
            }
            if let Some((at, contact)) = meet_faces(a, &mut g, pos, to, GRENADE_RADIUS, 0.5, None, began, dt) {
                to = at;
                met |= contact.is_some();
            }
            if caught(&mut g, to, dt) {
                (g.velocity, g.spin) = (Vec3::ZERO, Vec3::ZERO);
                (met, held) = (true, true);
            }
            pos = to;
        }
        (pos, g.velocity.length(), met, held)
    }

    /// #917: beside a face leaning 70 degrees (a wall by the 65-degree rule) a grenade thrown into it slides down to the
    /// floor, without being caught on the way. With a wall's turn alone its fall speed stayed in, each step put it back
    /// where it began, and it hung there; at 15, 60 and 240 fps.
    #[test]
    fn a_grenade_slides_down_a_steep_face() {
        // from the floor at y -40 up to 0, the top leaning back from the side it faces (+x)
        let out = 40.0 / 70f32.to_radians().tan();
        let face = quad(Vec3::new(out, -40.0, -2.0), Vec3::new(-out, 40.0, 0.0), Vec3::Z * 4.0);
        let a = world::Arena::flat(-40.0).with_piece(&face, Mat4::IDENTITY).0;
        for dt in [1.0f32 / 15.0, 1.0 / 60.0, 1.0 / 240.0] {
            let (pos, speed, met, held) = flown(&a, Vec3::new(8.0, -10.0, 0.0), Vec3::new(-10.0, 0.0, 0.0), dt);
            assert!(pos.y < -39.9 && speed < 1.0 && met && !held, "{pos} {speed} caught {held} (dt {dt})");
        }
    }

    /// #917: one dropped between two steep faces that meet (a V, open above) comes to rest at their foot and is armed,
    /// where with each face's turn alone it hung, its speed growing (the catch may end its jitter between them).
    #[test]
    fn a_grenade_wedged_between_two_faces_rests_armed() {
        // two faces 15 degrees from upright, meeting at y -10 over a floor far below
        let (up, along) = (10.5, 10.5 * 15f32.to_radians().tan());
        let faces = [quad(Vec3::new(-0.01, -10.5, -2.0), Vec3::new(along, up, 0.0), Vec3::Z * 4.0),
                     quad(Vec3::new(0.01, -10.5, -2.0), Vec3::new(-along, up, 0.0), Vec3::Z * 4.0)].concat();
        let a = world::Arena::flat(-40.0).with_piece(&faces, Mat4::IDENTITY).0;
        for dt in [1.0f32 / 15.0, 1.0 / 60.0, 1.0 / 240.0] {
            let (pos, speed, met, held) = flown(&a, Vec3::new(0.3, -2.0, 0.0), Vec3::ZERO, dt);
            assert!(pos.y > -10.5 && pos.y < -10.0 && speed < 4.0 && met, "{pos} {speed} caught {held} (dt {dt})");
        }
    }

    /// #917: one thrown up into a crack that narrows upward (a roof to it, two faces steep enough to be walls) comes back
    /// down to the floor, where with each face's turn alone it hung there, going up (the catch may end a jitter in the
    /// slot too narrow for it).
    #[test]
    fn a_grenade_thrown_into_a_narrowing_crack_comes_down() {
        // two faces leaning 76 degrees, their tops meeting at y 0, their feet 5 m apart at y -10, the floor at y -20
        let faces = [quad(Vec3::new(-2.5, -10.0, -2.0), Vec3::new(2.5, 10.0, 0.0), Vec3::Z * 4.0),
                     quad(Vec3::new(2.5, -10.0, -2.0), Vec3::new(-2.5, 10.0, 0.0), Vec3::Z * 4.0)].concat();
        let a = world::Arena::flat(-20.0).with_piece(&faces, Mat4::IDENTITY).0;
        for dt in [1.0f32 / 15.0, 1.0 / 60.0, 1.0 / 240.0] {
            let (pos, speed, met, held) = flown(&a, Vec3::new(0.1, -8.0, 0.0), Vec3::new(0.0, 15.0, 0.0), dt);
            assert!(pos.y < -19.5 && speed < 1.0 && met, "{pos} {speed} caught {held} (dt {dt})");
        }
    }

    /// #917: the floor rule's way up to a slanted roof seen from below goes through it, where the flight doesn't: not a
    /// floor. A fall onto a floor and a rest on one are floors.
    #[test]
    fn an_underside_is_no_floor() {
        // a roof rising with x, 4 m high at x 0 and 4.5 at x 1, over a floor at 0
        let roof = quad(Vec3::new(-4.0, 2.0, -2.0), Vec3::new(8.0, 4.0, 0.0), Vec3::Z * 4.0);
        let a = world::Arena::flat(0.0).with_piece(&roof, Mat4::IDENTITY).0;
        let r = GRENADE_RADIUS;
        // under the roof at x 1, falling toward -x: at the end's place (x 0) the roof is below the height it fell from
        assert!(underside(&a, Vec3::new(1.0, 4.2, 0.0), Vec3::new(0.0, 3.9, 0.0), 4.0 + r, r));
        // onto the floor from above, and resting on it
        assert!(!underside(&a, Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, -0.5, 0.0), r, r));
        assert!(!underside(&a, Vec3::new(0.0, r, 0.0), Vec3::new(0.0, r - 0.04, 0.0), r, r));
    }

    /// #917: a grenade that goes nowhere at speed is caught after `HELD_TIME`; one that moves on, or is slow, is not.
    #[test]
    fn a_grenade_that_goes_nowhere_is_caught() {
        let mut g = Grenade::placed(0, 1.0, 0.0);
        g.velocity = Vec3::Y * -5.0;
        g.anchor = Vec3::ZERO;
        let dt = 0.1;
        assert!(!caught(&mut g, Vec3::X * 0.01, dt) && !caught(&mut g, Vec3::ZERO, dt), "held 0.2 s");
        assert!(caught(&mut g, Vec3::X * 0.01, dt), "held 0.3 s");
        assert!(!caught(&mut g, Vec3::X, dt), "moved on");
        g.velocity = Vec3::Y * -0.5;
        assert!((0..10).all(|_| !caught(&mut g, Vec3::X, dt)), "slow");
    }

    /// #240: a throw's trail seed is its own: the same throw gets the same one every run, and two
    /// let go in one step from another place, with another speed, of another type or by another side
    /// (the AI throwers' of #386) get another.
    #[test]
    fn a_throws_trail_seed_is_its_own() {
        let throw = |x: f32, vz: f32, kind: usize, team: Option<u8>| Thrown { pos: Vec3::new(x, 1.5, -4.0), velocity: Vec3::new(3.0, 5.0, vz), kind, landed: false, team, by: None };
        let base = throw_salt(&throw(2.0, -12.0, 0, Some(1)));
        assert_eq!(base, throw_salt(&throw(2.0, -12.0, 0, Some(1))));
        assert_ne!(base, throw_salt(&throw(2.5, -12.0, 0, Some(1))));
        assert_ne!(base, throw_salt(&throw(2.0, -11.0, 0, Some(1))));
        assert_ne!(base, throw_salt(&throw(2.0, -12.0, 1, Some(1))));
        assert_ne!(base, throw_salt(&throw(2.0, -12.0, 0, Some(2))));
        assert_ne!(throw_salt(&throw(2.0, -12.0, 0, Some(0))), throw_salt(&throw(2.0, -12.0, 0, None)));
    }

    /// #161: the power by the charge (0x1348fd-0x134941): 0.01 for any charge up to 0.3 (a hold
    /// under 0.19 s at 1.6 a second), 1 at the full meter, linear between.
    #[test]
    fn a_throws_power_counts_from_three_tenths_of_the_charge() {
        assert_eq!(throw_power(0.0), POWER_LEAST);
        assert_eq!(throw_power(0.3), POWER_LEAST);
        assert!((throw_power(0.64) - 0.4857).abs() < 1e-3);
        assert!((throw_power(1.0) - 1.0).abs() < 1e-6);
    }

    /// #161: a full Frag (0.9 kg) leaves at 25.6 m/s and a tap at 17.8, an Energy (1 kg) full at
    /// 23.0, each 15 degrees above the aim: level aim, 15 up; aimed 9 degrees down, 6 up; turned
    /// with the aim's yaw.
    #[test]
    fn a_throw_leaves_fifteen_degrees_above_the_aim_at_its_push_over_its_mass() {
        let up = |v: Vec3| v.y.atan2(Vec2::new(v.x, v.z).length()).to_degrees();
        let level = throw_velocity(Quat::IDENTITY, 1.0, 0.9);
        assert!((level.length() - 25.556).abs() < 0.01, "{}", level.length());
        assert!((up(level) - 15.0).abs() < 1e-3 && level.z < 0.0 && level.x.abs() < 1e-5);
        assert!((throw_velocity(Quat::IDENTITY, 0.01, 0.9).length() - 17.778).abs() < 0.01);
        assert!((throw_velocity(Quat::IDENTITY, 1.0, 1.0).length() - 23.0).abs() < 1e-3);
        let down = throw_velocity(Quat::from_euler(EulerRot::YXZ, 0.0, -9f32.to_radians(), 0.0), 1.0, 0.9);
        assert!((up(down) - 6.0).abs() < 1e-3);
        let turned = throw_velocity(Quat::from_euler(EulerRot::YXZ, std::f32::consts::FRAC_PI_2, 0.0, 0.0), 1.0, 0.9);
        assert!(turned.x < -24.0 && turned.z.abs() < 1e-4, "{turned}");
        // (no mass in the definition: 1 kg)
        assert!((throw_velocity(Quat::IDENTITY, 1.0, 0.0).length() - 23.0).abs() < 1e-3);
    }
}
